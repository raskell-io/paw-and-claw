use bevy::prelude::*;
use bevy::ecs::system::SystemParam;
use std::collections::{HashMap, HashSet};

use super::{
    Faction, FactionMember, Unit, UnitType, GridPosition, GameMap, Tile, Terrain,
    TurnState, TurnPhase, FactionFunds, AttackEvent, CaptureEvent, GameResult,
    calculate_movement_range, estimate_damage, spawn_unit, CoBonuses,
    Commanders, PowerActivatedEvent, Weather, WeatherType, SpriteAssetsParam,
    UnitAnimation, effective_movement, GameData, BattleConfig, EndTurnRequest, TurnBanner,
    find_path, route_waypoints,
};

#[cfg(test)]
mod tests;
mod navigation;
mod transport;
use navigation::MovementRoutes;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct AiSet;

#[derive(SystemParam)]
struct AiEvents<'w> {
    attacks: MessageWriter<'w, AttackEvent>,
    captures: MessageWriter<'w, CaptureEvent>,
    powers: MessageWriter<'w, PowerActivatedEvent>,
    end_turn: MessageWriter<'w, EndTurnRequest>,
    loads: MessageWriter<'w, super::LoadEvent>,
    unloads: MessageWriter<'w, super::UnloadEvent>,
}

/// Bundled AI-related resources to stay under Bevy's system parameter limit
#[derive(SystemParam)]
struct AiResources<'w> {
    ai_state: ResMut<'w, AiState>,
    turn_plan: ResMut<'w, AiTurnPlan>,
    memory: ResMut<'w, AiMemory>,
    game_data: Res<'w, GameData>,
    battle_config: Res<'w, BattleConfig>,
    weather: Res<'w, Weather>,
    banner: Res<'w, TurnBanner>,
    battle_scene: Res<'w, super::BattleScene>,
    fog: Res<'w, super::FogOfWar>,
}

pub struct AiPlugin;

impl Plugin for AiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AiState>()
            .init_resource::<AiTurnPlan>()
            .init_resource::<AiMemory>()
            .add_systems(Update, ai_turn_system.in_set(AiSet).before(super::CombatSet).before(super::pass_turn));
    }
}

// ============================================================================
// AI CONFIGURATION & TYPES
// ============================================================================

/// AI personality types - affects HOW the AI plays (risk tolerance, aggression)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum AiPersonality {
    #[default]
    Aggressive,  // High risk tolerance, always pushes forward
    Cautious,    // Calculates trades carefully, avoids bad engagements
    Reckless,    // Will sacrifice units for objectives
    Methodical,  // Slow, deliberate, prefers good positions
}

/// AI strategy types - affects WHAT the AI prioritizes (objectives, goals)
// Only Balanced/Annihilation are selected today; the rest have production
// logic ready for when strategy selection is exposed
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AiStrategy {
    #[default]
    Balanced,      // Adapt to situation, no strong preference
    Annihilation,  // Kill all enemy units, ignore economy - "leave no survivors"
    Domination,    // Capture all properties, starve enemy of income
    Blitz,         // Rush enemy HQ, ignore everything else
    Attrition,     // Trade efficiently, wear down enemy over time
    Swarm,         // Mass cheap units, overwhelm with numbers
    Fortress,      // Defend key positions, counter-attack only
}

/// AI configuration combining personality and strategy
#[derive(Resource, Clone)]
pub struct AiConfig {
    pub personality: AiPersonality,
    pub strategy: AiStrategy,
    /// How hard to go for the enemy HQ this turn (0-1): rises when we're
    /// clearly stronger and as the battle drags on, so games end
    pub push_hq: f32,
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            personality: AiPersonality::Aggressive,
            strategy: AiStrategy::Balanced,
            push_hq: 0.0,
        }
    }
}

impl AiConfig {
    /// Get risk tolerance multiplier (how much the AI discounts danger)
    pub fn risk_tolerance(&self) -> f32 {
        match self.personality {
            AiPersonality::Aggressive => 0.5,  // Ignores half the risk
            AiPersonality::Cautious => 1.5,    // Amplifies risk perception
            AiPersonality::Reckless => 0.2,    // Nearly ignores risk
            AiPersonality::Methodical => 1.0,  // Normal risk assessment
        }
    }

    /// Get attack preference multiplier
    pub fn attack_preference(&self) -> f32 {
        match self.personality {
            AiPersonality::Aggressive => 1.5,
            AiPersonality::Cautious => 0.8,
            AiPersonality::Reckless => 2.0,
            AiPersonality::Methodical => 1.0,
        }
    }

    /// Get position value multiplier (how much AI values good terrain)
    pub fn position_value(&self) -> f32 {
        match self.personality {
            AiPersonality::Aggressive => 0.5,   // Doesn't care much about position
            AiPersonality::Cautious => 1.5,     // Values good positions highly
            AiPersonality::Reckless => 0.3,     // Ignores terrain advantages
            AiPersonality::Methodical => 2.0,   // Very focused on positioning
        }
    }
}

#[derive(Resource)]
pub struct AiState {
    pub enabled: bool,
    pub action_delay: Timer,
    pub phase: AiTurnPhase,
    pub config: AiConfig,
    /// Presentation follows the unit performing this order, subject to viewer fog.
    pub(super) focus: Option<Entity>,
}

impl Default for AiState {
    fn default() -> Self {
        Self {
            enabled: true,
            action_delay: Timer::from_seconds(0.2, TimerMode::Once),
            phase: AiTurnPhase::Waiting,
            config: AiConfig::default(),
            focus: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AiTurnPhase {
    #[default]
    Waiting,
    Planning,
    ExecutingActions,
    WaitingForAnimation,
    Production,
    EndingTurn,
}

/// Memory of past turns for opponent modeling
#[derive(Resource, Default)]
pub struct AiMemory {
    /// Track where player units were last turn
    player_last_positions: HashMap<Entity, (i32, i32)>,
    /// Track player's aggressive tendency (how often they attack vs defend)
    player_aggression: f32,
    /// Track which of our units the player tends to target
    targeted_unit_types: HashMap<UnitType, u32>,
    /// Turns since game start
    turn_count: u32,
}

/// Forget everything the AI planned and remembered (new battle)
pub fn reset_ai(commands: &mut Commands, enabled: bool) {
    commands.insert_resource(AiState { enabled, ..default() });
    commands.insert_resource(AiMemory::default());
    commands.insert_resource(AiTurnPlan::default());
}

#[derive(Resource, Default)]
struct AiTurnPlan {
    actions: Vec<PlannedAction>,
    current_index: usize,
    pending_transport: Option<(Entity, AiAction)>,
}

#[derive(Debug, Clone)]
struct PlannedAction {
    unit: Entity,
    action: AiAction,
    priority: f32,
}

#[derive(Debug, Clone)]
enum AiAction {
    Attack { move_to: (i32, i32), target: Entity },
    Capture { move_to: (i32, i32), tile: Entity },
    Move { move_to: (i32, i32) },
    Board { move_to: (i32, i32), transport: Entity },
    Unload { move_to: (i32, i32), drops: Vec<(usize, (i32, i32))> },
    Wait,
}

// ============================================================================
// INFLUENCE MAPS - Core of spatial reasoning
// ============================================================================

/// Influence map containing multiple layers of spatial information
struct InfluenceMaps {
    /// Our military control (positive = we control, negative = enemy controls)
    territory: HashMap<(i32, i32), f32>,
    /// Threat level from enemy units
    enemy_threat: HashMap<(i32, i32), f32>,
    /// Our defensive coverage
    friendly_support: HashMap<(i32, i32), f32>,
    /// Strategic value of positions (bases, chokepoints, high ground)
    strategic_value: HashMap<(i32, i32), f32>,
    /// Tension zones (where our influence meets enemy influence)
    frontline: HashMap<(i32, i32), f32>,
    /// Safe retreat paths
    retreat_value: HashMap<(i32, i32), f32>,
}

impl InfluenceMaps {
    fn new() -> Self {
        Self {
            territory: HashMap::new(),
            enemy_threat: HashMap::new(),
            friendly_support: HashMap::new(),
            strategic_value: HashMap::new(),
            frontline: HashMap::new(),
            retreat_value: HashMap::new(),
        }
    }

    fn get_territory(&self, x: i32, y: i32) -> f32 {
        *self.territory.get(&(x, y)).unwrap_or(&0.0)
    }

    fn get_threat(&self, x: i32, y: i32) -> f32 {
        *self.enemy_threat.get(&(x, y)).unwrap_or(&0.0)
    }

    fn get_support(&self, x: i32, y: i32) -> f32 {
        *self.friendly_support.get(&(x, y)).unwrap_or(&0.0)
    }

    fn get_strategic(&self, x: i32, y: i32) -> f32 {
        *self.strategic_value.get(&(x, y)).unwrap_or(&0.0)
    }

    fn get_frontline(&self, x: i32, y: i32) -> f32 {
        *self.frontline.get(&(x, y)).unwrap_or(&0.0)
    }

    fn is_behind_lines(&self, x: i32, y: i32) -> bool {
        self.get_territory(x, y) > 0.3 && self.get_threat(x, y) < 20.0
    }
}

fn build_influence_maps(
    analysis: &GameAnalysis,
    map: &GameMap,
    tiles: &[(Entity, Tile)],
    game_data: &GameData,
    ai_faction: Faction,
) -> InfluenceMaps {
    let mut maps = InfluenceMaps::new();

    // === TERRITORY INFLUENCE ===
    // Each unit projects influence that decays with distance
    for unit in &analysis.ai_units {
        let strength = get_unit_strength(unit, game_data) * unit.hp_percent;
        project_influence(&mut maps.territory, unit.pos.x, unit.pos.y, strength, 5, map);
    }
    for unit in &analysis.enemy_units {
        let strength = get_unit_strength(unit, game_data) * unit.hp_percent;
        project_influence(&mut maps.territory, unit.pos.x, unit.pos.y, -strength, 5, map);
    }

    // === ENEMY THREAT MAP ===
    // Project threat based on attack range and damage potential
    for enemy in &analysis.enemy_units {
        let stats = game_data.unit_stats(enemy.unit.unit_type);
        if stats.attack == 0 {
            continue;
        }

        let actual_movement = effective_movement(stats.movement, enemy.unit.stamina);
        let (moves, _) = super::calculate_movement_range_with_rules(&enemy.pos, actual_movement,
            map, &analysis.blockers_for_enemies(), stats.class, enemy.co.mods.flat_terrain_cost, game_data);
        let (min_r, max_r) = stats.attack_range;
        let max_r = if min_r > 1 { (max_r as i32 + enemy.co.range(enemy.unit_type, game_data)).max(min_r as i32) as u32 } else { max_r };
        let armed = UnitType::all().iter().any(|&kind| game_data.weapon_vs(enemy.unit_type, enemy.unit.ammo, kind, false).is_some());
        if !armed { continue; }
        let mut threatened = HashSet::new();
        for (mx, my) in moves {
            if min_r > 1 && (mx, my) != (enemy.pos.x, enemy.pos.y) { continue; }
            for dx in -(max_r as i32)..=(max_r as i32) {
                for dy in -(max_r as i32)..=(max_r as i32) {
                    let dist = (dx.abs() + dy.abs()) as u32;
                    let tile = (mx + dx, my + dy);
                    if dist >= min_r && dist <= max_r && map.get(tile.0, tile.1).is_some() { threatened.insert(tile); }
                }
            }
        }
        // A unit can attack a tile once, however many routes reach it.
        for tile in threatened {
            *maps.enemy_threat.entry(tile).or_insert(0.0) += stats.attack as f32 * enemy.hp_percent;
        }
    }

    // === FRIENDLY SUPPORT MAP ===
    // How much backup each position has
    for unit in &analysis.ai_units {
        let stats = game_data.unit_stats(unit.unit.unit_type);
        if stats.attack > 0 {
            let support = stats.attack as f32 * unit.hp_percent * 0.5;
            project_influence(&mut maps.friendly_support, unit.pos.x, unit.pos.y, support, 3, map);
        }
    }

    // === STRATEGIC VALUE MAP ===
    // Bases, outposts, terrain chokepoints
    for (_entity, tile) in tiles {
        let x = tile.position.x;
        let y = tile.position.y;

        // Capturable properties are valuable
        if game_data.terrain_capturable(tile.terrain) {
            // Income is in funds, while tactical scores use hundreds of
            // funds. Raw income made sitting on a property worth hundreds
            // more points than advancing or attacking, so armies camped.
            let base_value = game_data.terrain_income(tile.terrain) as f32 / 100.0 * 2.0;
            let ownership_bonus = match tile.owner {
                Some(f) if f == ai_faction => 5.0,  // Defend our stuff
                Some(_) => 15.0,                     // Enemy property = high value target
                None => 10.0,                        // Neutral = capture opportunity
            };
            *maps.strategic_value.entry((x, y)).or_insert(0.0) += base_value + ownership_bonus;

            // Bases and workshops are extra valuable (production!)
            if game_data.terrain_produces(tile.terrain) {
                *maps.strategic_value.entry((x, y)).or_insert(0.0) += 30.0;
            }
        }

        // Defensive terrain is strategically valuable
        let defense = map.get(x, y).map(|t| game_data.terrain_defense(t) as i32).unwrap_or(0);
        if defense >= 2 {
            *maps.strategic_value.entry((x, y)).or_insert(0.0) += defense as f32 * 3.0;
        }
    }

    // === FRONTLINE DETECTION ===
    // Where territory control is contested
    for x in 0..map.width as i32 {
        for y in 0..map.height as i32 {
            let territory = maps.get_territory(x, y);
            // Frontline is where control is close to zero (contested)
            let frontline_intensity = 1.0 - territory.abs().min(1.0);
            if frontline_intensity > 0.3 {
                maps.frontline.insert((x, y), frontline_intensity);
            }
        }
    }

    // === RETREAT VALUE ===
    // Paths back to our bases
    for (_entity, tile) in tiles {
        if tile.terrain == Terrain::Base && tile.owner == Some(ai_faction) {
            project_influence(
                &mut maps.retreat_value,
                tile.position.x,
                tile.position.y,
                50.0,
                10,
                map,
            );
        }
    }

    maps
}

/// Project influence from a point with distance decay
fn project_influence(
    map_layer: &mut HashMap<(i32, i32), f32>,
    cx: i32,
    cy: i32,
    strength: f32,
    radius: i32,
    game_map: &GameMap,
) {
    for dx in -radius..=radius {
        for dy in -radius..=radius {
            let x = cx + dx;
            let y = cy + dy;
            if x >= 0 && x < game_map.width as i32 && y >= 0 && y < game_map.height as i32 {
                let dist = (dx.abs() + dy.abs()) as f32;
                if dist <= radius as f32 {
                    // Exponential decay with distance
                    let decay = (-dist * 0.5).exp();
                    *map_layer.entry((x, y)).or_insert(0.0) += strength * decay;
                }
            }
        }
    }
}

fn get_unit_strength(unit: &UnitInfo, game_data: &GameData) -> f32 {
    let stats = game_data.unit_stats(unit.unit.unit_type);
    (stats.attack as f32 + stats.defense as f32 * 0.5) * (unit.value as f32 / 50.0)
}

// ============================================================================
// STRATEGIC LAYER - High-level goal selection
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq)]
enum StrategicGoal {
    /// Aggressive push - attack enemy units and territory
    Attack { priority: f32 },
    /// Defend key positions
    Defend { priority: f32 },
    /// Expand economy by capturing properties
    Expand { priority: f32 },
    /// Consolidate - pull back and regroup
    Consolidate { priority: f32 },
}

fn determine_strategic_goals(
    analysis: &GameAnalysis,
    _influence: &InfluenceMaps,
    memory: &AiMemory,
    config: &AiConfig,
    game_data: &GameData,
) -> Vec<StrategicGoal> {
    let mut goals = Vec::new();

    // Calculate strategic situation
    let our_strength: f32 = analysis.ai_units.iter()
        .map(|u| get_unit_strength(u, game_data) * u.hp_percent)
        .sum();
    let enemy_strength: f32 = analysis.enemy_units.iter()
        .map(|u| get_unit_strength(u, game_data) * u.hp_percent)
        .sum();

    let strength_ratio = if enemy_strength > 0.0 {
        our_strength / enemy_strength
    } else {
        2.0 // We're winning hard
    };

    let our_income = analysis.our_properties.len() as f32;
    let enemy_income = analysis.enemy_properties.len() as f32;
    let neutral_properties = analysis.capturable_tiles.iter()
        .filter(|t| t.owner.is_none())
        .count() as f32;

    // Count damaged units and unit counts
    let damaged_units = analysis.ai_units.iter()
        .filter(|u| u.hp_percent < 0.5)
        .count();
    let total_units = analysis.ai_units.len();
    let enemy_units = analysis.enemy_units.len();

    // Check for enemy HQ
    let enemy_hq = analysis.enemy_properties.iter()
        .find(|t| t.terrain == Terrain::Base);

    // =========================================================================
    // STRATEGY-BASED GOAL PRIORITIES
    // Strategy determines the BASE priorities, personality modifies them
    // =========================================================================

    let (mut attack_priority, mut defend_priority, mut expand_priority, mut consolidate_priority): (f32, f32, f32, f32) =
        match config.strategy {
            AiStrategy::Balanced => {
                // Adapt to situation
                let attack = if strength_ratio > 1.0 { 50.0 } else { 30.0 };
                let defend = if strength_ratio < 0.8 { 40.0 } else { 20.0 };
                let expand = if neutral_properties > 0.0 { 35.0 } else { 10.0 };
                let consolidate = 0.0;
                (attack, defend, expand, consolidate)
            }
            AiStrategy::Annihilation => {
                // Kill everything - attacks are always top priority
                // "The only good enemy is a dead enemy"
                let attack = 80.0 + (enemy_units as f32 * 5.0); // More enemies = more to kill
                let defend = 10.0; // Minimal defense
                let expand = 5.0;  // Ignore economy
                let consolidate = 0.0; // Never retreat
                (attack, defend, expand, consolidate)
            }
            AiStrategy::Domination => {
                // Capture everything, strangle enemy economy
                let expand = 70.0 + (neutral_properties * 10.0);
                let attack = 30.0; // Attack to clear capturers
                let defend = 40.0; // Defend captured properties
                let consolidate = 0.0;
                (attack, defend, expand, consolidate)
            }
            AiStrategy::Blitz => {
                // Rush enemy HQ, ignore everything else
                let attack = if enemy_hq.is_some() { 90.0 } else { 50.0 };
                let expand = 60.0; // Capture HQ specifically
                let defend = 5.0;  // Don't defend, keep pushing
                let consolidate = 0.0;
                (attack, defend, expand, consolidate)
            }
            AiStrategy::Attrition => {
                // Trade efficiently, wear them down
                // Only attack when we have advantage
                let attack = if strength_ratio > 1.2 { 60.0 } else { 20.0 };
                let defend = 50.0; // Strong defense
                let expand = 40.0; // Build economy
                let consolidate = if strength_ratio < 0.8 { 30.0 } else { 0.0 };
                (attack, defend, expand, consolidate)
            }
            AiStrategy::Swarm => {
                // Overwhelm with numbers
                let attack = 50.0 + (total_units as f32 * 3.0); // More units = more aggressive
                let expand = 60.0; // Need income for units
                let defend = 20.0;
                let consolidate = 0.0;
                (attack, defend, expand, consolidate)
            }
            AiStrategy::Fortress => {
                // Defend, only counter-attack
                let defend = 70.0;
                let attack = if strength_ratio > 1.5 { 40.0 } else { 15.0 }; // Counter-attack when strong
                let expand = 30.0;
                let consolidate = if damaged_units > 0 { 20.0 } else { 0.0 };
                (attack, defend, expand, consolidate)
            }
        };

    // =========================================================================
    // PERSONALITY MODIFIERS
    // Personality adjusts the strategy-based priorities
    // =========================================================================

    match config.personality {
        AiPersonality::Aggressive => {
            attack_priority *= 1.3;
            defend_priority *= 0.7;
            consolidate_priority *= 0.3;
        }
        AiPersonality::Cautious => {
            attack_priority *= 0.8;
            defend_priority *= 1.2;
            // More likely to consolidate when hurt
            if total_units > 0 && damaged_units as f32 / total_units as f32 > 0.4 {
                consolidate_priority += 15.0;
            }
        }
        AiPersonality::Reckless => {
            attack_priority *= 1.5;
            defend_priority *= 0.5;
            consolidate_priority = 0.0; // Never retreat
        }
        AiPersonality::Methodical => {
            // Values position, doesn't rush
            defend_priority *= 1.1;
            expand_priority *= 1.2;
        }
    }

    // =========================================================================
    // SITUATIONAL ADJUSTMENTS
    // =========================================================================

    // Strength advantage encourages attacking
    if strength_ratio > 1.3 {
        attack_priority += 20.0;
    }

    // Strength disadvantage (except for reckless/annihilation)
    if strength_ratio < 0.6 && config.strategy != AiStrategy::Annihilation {
        defend_priority += 20.0;
        if config.personality != AiPersonality::Reckless {
            consolidate_priority += 15.0;
        }
    }

    // React to player aggression
    if memory.player_aggression > 0.7 {
        defend_priority += 15.0;
    } else if memory.player_aggression < 0.3 {
        attack_priority += 10.0;
    }

    // Early game expansion bonus
    if memory.turn_count < 5 && config.strategy != AiStrategy::Annihilation {
        expand_priority += 15.0;
    }

    // Economic disadvantage
    if enemy_income > our_income + 1.0 && config.strategy != AiStrategy::Annihilation {
        expand_priority += (enemy_income - our_income) * 8.0;
    }

    goals.push(StrategicGoal::Attack { priority: attack_priority.max(0.0) });
    goals.push(StrategicGoal::Defend { priority: defend_priority.max(0.0) });
    goals.push(StrategicGoal::Expand { priority: expand_priority.max(0.0) });
    goals.push(StrategicGoal::Consolidate { priority: consolidate_priority.max(0.0) });

    // Sort by priority
    goals.sort_by(|a, b| {
        let pa = match a {
            StrategicGoal::Attack { priority } => *priority,
            StrategicGoal::Defend { priority } => *priority,
            StrategicGoal::Expand { priority } => *priority,
            StrategicGoal::Consolidate { priority } => *priority,
        };
        let pb = match b {
            StrategicGoal::Attack { priority } => *priority,
            StrategicGoal::Defend { priority } => *priority,
            StrategicGoal::Expand { priority } => *priority,
            StrategicGoal::Consolidate { priority } => *priority,
        };
        pb.partial_cmp(&pa).unwrap_or(std::cmp::Ordering::Equal)
    });

    goals
}

// ============================================================================
// UTILITY CURVES - Non-linear scoring functions
// ============================================================================

/// Attempt to model diminishing returns and thresholds
struct UtilityCurves;

impl UtilityCurves {
    /// Damage utility - killing is much better than wounding
    fn damage_utility(damage: i32, target_hp: i32, target_value: u32) -> f32 {
        let damage_ratio = (damage as f32 / target_hp as f32).min(1.0);

        if damage >= target_hp {
            // Kill! Very high utility - should almost always be worth it
            target_value as f32 * 5.0 + 50.0
        } else if damage_ratio > 0.7 {
            // Nearly kill - good but not as good as kill
            target_value as f32 * 3.0 * damage_ratio
        } else if damage_ratio > 0.4 {
            // Significant damage
            target_value as f32 * 2.0 * damage_ratio
        } else {
            // Minor damage - still worthwhile
            target_value as f32 * damage_ratio
        }
    }

    /// Risk utility - exponential penalty for high risk
    fn risk_utility(potential_damage: i32, our_hp: i32, our_value: u32) -> f32 {
        let damage_ratio = potential_damage as f32 / our_hp as f32;

        if potential_damage >= our_hp {
            // We die - very bad
            -(our_value as f32 * 2.0)
        } else if damage_ratio > 0.7 {
            // Critically wounded
            -(our_value as f32 * damage_ratio * 1.5)
        } else if damage_ratio > 0.3 {
            // Moderate damage
            -(our_value as f32 * damage_ratio * 0.8)
        } else {
            // Light damage - acceptable
            -(our_value as f32 * damage_ratio * 0.3)
        }
    }

    /// Position safety utility with threshold
    /// Note: These penalties are intentionally moderate - combat is inherently risky
    fn position_safety(threat: f32, our_hp: i32) -> f32 {
        let danger_ratio = threat / our_hp as f32;

        if danger_ratio > 1.5 {
            -25.0  // Dangerous but sometimes worth it
        } else if danger_ratio > 1.0 {
            -15.0  // Risky
        } else if danger_ratio > 0.5 {
            -5.0 * danger_ratio  // Slightly risky
        } else {
            0.0  // Acceptable risk
        }
    }

    /// Capture utility - almost capturing is much better than starting
    fn capture_utility(progress: i32, required: i32, income: u32, is_base: bool) -> f32 {
        let completion_ratio = progress as f32 / required as f32;

        let base_value = income as f32 * 3.0 + if is_base { 50.0 } else { 0.0 };

        if completion_ratio >= 1.0 {
            base_value * 2.0  // Complete capture this turn
        } else if completion_ratio > 0.5 {
            base_value * (1.0 + completion_ratio)  // Significant progress
        } else if completion_ratio > 0.0 {
            base_value * (0.5 + completion_ratio)  // Some progress
        } else {
            base_value * 0.5  // Starting fresh
        }
    }

    /// Support utility - being near allies is good, but diminishing returns
    fn support_utility(nearby_allies: usize) -> f32 {
        match nearby_allies {
            0 => -10.0,  // Isolated - bad
            1 => 5.0,
            2 => 12.0,
            3 => 16.0,
            _ => 18.0,   // Diminishing returns after 3
        }
    }
}

// ============================================================================
// OPPONENT MODELING - Predict player behavior
// ============================================================================

fn predict_enemy_actions(
    analysis: &GameAnalysis,
    _influence: &InfluenceMaps,
    memory: &AiMemory,
    map: &GameMap,
    game_data: &GameData,
) -> Vec<PredictedAction> {
    let mut predictions = Vec::new();

    for enemy in &analysis.enemy_units {
        let stats = game_data.unit_stats(enemy.unit.unit_type);

        // Calculate possible moves (limited by stamina)
        let actual_movement = effective_movement(stats.movement, enemy.unit.stamina);
        let moves = calculate_movement_range(
            &enemy.pos,
            actual_movement,
            map,
            &analysis.blockers_for_enemies(),
            stats.class,
            game_data,
        );

        // Find best predicted action for this enemy
        let mut best_score = f32::NEG_INFINITY;
        let mut best_action = PredictedAction {
            unit: enemy.entity,
            likely_position: (enemy.pos.x, enemy.pos.y),
            likely_target: None,
            confidence: 0.5,
        };

        // Check if enemy has ammo (if they need it)
        let can_attack = stats.attack > 0;

        let mut moves: Vec<_> = moves.into_iter().collect();
        moves.sort_unstable_by_key(|&(x, y)| (y, x));
        for (mx, my) in &moves {
            let mut score = 0.0;

            // Check if they can attack one of our units from here
            if can_attack {
                for ai_unit in &analysis.ai_units {
                    let dist = ((mx - ai_unit.pos.x).abs() + (my - ai_unit.pos.y).abs()) as u32;
                    let (min_r, max_r) = stats.attack_range;
                    let max_r = if min_r > 1 { (max_r as i32 + enemy.co.range(enemy.unit_type, game_data)).max(min_r as i32) as u32 } else { max_r };
                    if min_r > 1 && (*mx, *my) != (enemy.pos.x, enemy.pos.y) { continue; }
                    if game_data.weapon_vs(enemy.unit_type, enemy.unit.ammo, ai_unit.unit_type, ai_unit.unit.submerged).is_none() { continue; }

                    if dist >= min_r && dist <= max_r {
                        // Estimate with both commanders' actual strengths.
                        let clear_weather = Weather::new(WeatherType::Clear);
                        let damage = expected_damage(&enemy.unit, map.get(*mx, *my).unwrap_or(Terrain::Grass), &ai_unit.unit,
                            map.get(ai_unit.pos.x, ai_unit.pos.y).unwrap_or(Terrain::Grass),
                            &enemy.co, &ai_unit.co, &clear_weather, game_data);

                        // Players tend to go for kills
                        if damage >= ai_unit.unit.hp {
                            score += 100.0;
                        } else {
                            score += damage as f32;
                        }

                        // Players target high-value units
                        score += ai_unit.value as f32 * 0.5;

                        // Check player's targeting history
                        if let Some(&count) = memory.targeted_unit_types.get(&ai_unit.unit_type) {
                            score += count as f32 * 5.0;
                        }

                        if score > best_score {
                            best_score = score;
                            best_action = PredictedAction {
                                unit: enemy.entity,
                                likely_position: (*mx, *my),
                                likely_target: Some(ai_unit.entity),
                                confidence: 0.7,
                            };
                        }
                    }
                }
            }

            // Check if they might capture
            if stats.can_capture {
                for tile in &analysis.our_properties {
                    if tile.pos.x == *mx && tile.pos.y == *my {
                        score = 80.0; // High priority to predict captures
                        if score > best_score {
                            best_score = score;
                            best_action = PredictedAction {
                                unit: enemy.entity,
                                likely_position: (*mx, *my),
                                likely_target: None,
                                confidence: 0.6,
                            };
                        }
                    }
                }
            }

            // Movement toward our base
            let dist_to_our_base = analysis.our_properties.iter()
                .filter(|t| t.terrain == Terrain::Base)
                .map(|t| ((mx - t.pos.x).abs() + (my - t.pos.y).abs()) as f32)
                .min_by(|a, b| a.partial_cmp(b).unwrap())
                .unwrap_or(100.0);

            let advance_score = 30.0 - dist_to_our_base;
            if advance_score > best_score && best_action.likely_target.is_none() {
                best_score = advance_score;
                best_action = PredictedAction {
                    unit: enemy.entity,
                    likely_position: (*mx, *my),
                    likely_target: None,
                    confidence: 0.4,
                };
            }
        }

        predictions.push(best_action);
    }

    predictions
}

#[derive(Clone)]
struct PredictedAction {
    unit: Entity,
    likely_position: (i32, i32),
    likely_target: Option<Entity>,
    confidence: f32,
}

// ============================================================================
// GAME STATE ANALYSIS
// ============================================================================

struct GameAnalysis {
    ai_units: Vec<UnitInfo>,
    enemy_units: Vec<UnitInfo>,
    capturable_tiles: Vec<TileInfo>,
    our_properties: Vec<TileInfo>,
    enemy_properties: Vec<TileInfo>,
    unit_positions: HashMap<(i32, i32), Entity>,
}

#[derive(Clone)]
struct UnitInfo {
    entity: Entity,
    pos: GridPosition,
    unit: Unit,
    unit_type: UnitType,
    hp_percent: f32,
    value: u32,
    is_indirect: bool,
    co: CoBonuses,
}

#[derive(Clone)]
struct TileInfo {
    entity: Entity,
    pos: GridPosition,
    terrain: Terrain,
    owner: Option<Faction>,
    capture_progress: i32,
    capturing_faction: Option<Faction>,
}

impl GameAnalysis {
    /// Tiles our units can't pass: every unit not in our army
    fn blockers_for_us(&self) -> HashMap<(i32, i32), Entity> {
        let ours: HashSet<Entity> = self.ai_units.iter().map(|u| u.entity).collect();
        self.unit_positions.iter().filter(|(_, e)| !ours.contains(e)).map(|(p, e)| (*p, *e)).collect()
    }

    /// Tiles enemy units can't pass when predicting their moves: ours
    fn blockers_for_enemies(&self) -> HashMap<(i32, i32), Entity> {
        self.ai_units.iter().map(|u| ((u.pos.x, u.pos.y), u.entity)).collect()
    }
}

fn analyze_game_state(
    units: &[(Entity, GridPosition, FactionMember, Unit)],
    tiles: &[(Entity, Tile)],
    ai_faction: Faction,
    battle_config: &BattleConfig,
    game_data: &GameData,
    commanders: &Commanders,
    vision: &super::FogOfWar,
) -> GameAnalysis {
    let mut ai_units = Vec::new();
    let mut enemy_units = Vec::new();
    let mut unit_positions = HashMap::new();

    for (entity, pos, faction, unit) in units {
        if !battle_config.allied(faction.faction, ai_faction) && !vision.is_visible(pos.x, pos.y) {
            continue;
        }
        unit_positions.insert((pos.x, pos.y), *entity);

        let stats = game_data.unit_stats(unit.unit_type);
        let info = UnitInfo {
            entity: *entity,
            pos: pos.clone(),
            unit: unit.clone(),
            unit_type: unit.unit_type,
            hp_percent: unit.hp_percentage(game_data),
            value: unit_value(unit.unit_type, game_data),
            is_indirect: stats.attack_range.0 > 1,
            co: commanders.get_bonuses(faction.faction, game_data),
        };

        if faction.faction == ai_faction {
            ai_units.push(info);
        } else if !battle_config.allied(faction.faction, ai_faction) {
            enemy_units.push(info);
        }
    }

    let mut capturable_tiles = Vec::new();
    let mut our_properties = Vec::new();
    let mut enemy_properties = Vec::new();

    for (entity, tile) in tiles {
        let info = TileInfo {
            entity: *entity,
            pos: GridPosition::new(tile.position.x, tile.position.y),
            terrain: tile.terrain,
            owner: tile.owner,
            capture_progress: tile.capture_progress,
            capturing_faction: tile.capturing_faction,
        };

        if game_data.terrain_capturable(tile.terrain) {
            if tile.owner == Some(ai_faction) {
                our_properties.push(info.clone());
            } else if tile.owner.is_some_and(|owner| battle_config.allied(owner, ai_faction)) {
                // An ally's property: neither ours nor to take
            } else if tile.owner.is_some() && tile.owner != Some(ai_faction) {
                enemy_properties.push(info.clone());
                capturable_tiles.push(info);
            } else {
                capturable_tiles.push(info);
            }
        }
    }

    ai_units.sort_by_key(|u| (u.pos.y, u.pos.x));
    enemy_units.sort_by_key(|u| (u.pos.y, u.pos.x));
    for properties in [&mut capturable_tiles, &mut our_properties, &mut enemy_properties] {
        properties.sort_by_key(|t| (t.pos.y, t.pos.x));
    }
    GameAnalysis {
        ai_units,
        enemy_units,
        capturable_tiles,
        our_properties,
        enemy_properties,
        unit_positions,
    }
}

/// How much the AI values a unit, scaled down from its production cost
fn unit_value(unit_type: UnitType, game_data: &GameData) -> u32 {
    game_data.unit_stats(unit_type).cost / 100
}

// ============================================================================
// ADVANCED SCORING WITH ALL SYSTEMS
// ============================================================================

/// Expected damage is a planning estimate; only actual combat rolls luck.
#[allow(clippy::too_many_arguments)]
fn expected_damage(attacker: &Unit, attacker_terrain: Terrain, defender: &Unit, defender_terrain: Terrain,
    attacker_co: &CoBonuses, defender_co: &CoBonuses, weather: &Weather, data: &GameData) -> i32 {
    let (low, high) = estimate_damage(attacker, attacker_terrain, defender, defender_terrain,
        attacker_co, defender_co, weather, data);
    (low + high) / 2
}

fn score_action(
    unit: &UnitInfo,
    action: &AiAction,
    analysis: &GameAnalysis,
    influence: &InfluenceMaps,
    goals: &[StrategicGoal],
    predictions: &[PredictedAction],
    map: &GameMap,
    config: &AiConfig,
    game_data: &GameData,
    ai_faction: Faction,
    routes: &MovementRoutes,
) -> f32 {
    let primary_goal = goals.first().cloned().unwrap_or(StrategicGoal::Attack { priority: 50.0 });

    match action {
        AiAction::Attack { move_to, target } => {
            score_attack_action(unit, *move_to, *target, analysis, influence, &primary_goal, predictions, map, config, game_data)
        }
        AiAction::Capture { move_to, tile } => {
            score_capture_action(unit, *move_to, *tile, analysis, influence, &primary_goal, predictions, map, config, ai_faction, game_data)
        }
        AiAction::Move { move_to } => {
            score_move_action(unit, *move_to, analysis, influence, &primary_goal, predictions, map, config, game_data, routes)
        }
        AiAction::Wait => {
            score_wait_action(unit, influence, config)
        }
        AiAction::Board { .. } | AiAction::Unload { .. } => unreachable!("transport orders have coordinated priorities"),
    }
}

fn score_attack_action(
    attacker: &UnitInfo,
    move_to: (i32, i32),
    target: Entity,
    analysis: &GameAnalysis,
    influence: &InfluenceMaps,
    goal: &StrategicGoal,
    predictions: &[PredictedAction],
    map: &GameMap,
    config: &AiConfig,
    game_data: &GameData,
) -> f32 {
    let target_unit = match analysis.enemy_units.iter().find(|u| u.entity == target) {
        Some(u) => u,
        None => return -1000.0,
    };

    if game_data.weapon_vs(attacker.unit_type, attacker.unit.ammo, target_unit.unit_type, target_unit.unit.submerged).is_none() {
        return -1000.0;
    }
    let clear_weather = Weather::new(WeatherType::Clear);

    let defender_terrain = map.get(target_unit.pos.x, target_unit.pos.y).unwrap_or(Terrain::Grass);
    let attacker_terrain = map.get(move_to.0, move_to.1).unwrap_or(Terrain::Grass);
    let damage = expected_damage(&attacker.unit, attacker_terrain, &target_unit.unit, defender_terrain, &attacker.co, &target_unit.co, &clear_weather, game_data);

    // === BASE DAMAGE UTILITY ===
    // Apply personality attack preference
    let mut score = UtilityCurves::damage_utility(damage, target_unit.unit.hp, target_unit.value)
        * config.attack_preference();

    // Base attack bonus - attacking is generally good in a tactics game
    score += 20.0 * config.attack_preference();

    // === COUNTER-ATTACK RISK ===
    // Apply personality risk tolerance (lower = ignores risk more)
    let distance = target_unit.pos.distance_to(&GridPosition::new(move_to.0, move_to.1));
    let counter = if super::can_counterattack(&target_unit.unit, &attacker.unit, distance, game_data)
        && (target_unit.co.mods.counter_first || target_unit.unit.hp > damage)
    {
        let mut temp_target = target_unit.unit.clone();
        if !target_unit.co.mods.counter_first {
            temp_target.hp -= damage;
        }
        (expected_damage(&temp_target, defender_terrain, &attacker.unit, attacker_terrain, &target_unit.co, &attacker.co, &clear_weather, game_data) as f32
            * target_unit.co.counter()).floor() as i32
    } else { 0 };
    score += UtilityCurves::risk_utility(counter, attacker.unit.hp, attacker.value)
        * config.risk_tolerance();

    // === FOCUS FIRE BONUS ===
    // If another unit is also attacking this target, big bonus (coordinated attack)
    if target_unit.hp_percent < 0.6 {
        score += 35.0; // Target is already damaged, focus fire!
    }

    // === PREEMPTIVE STRIKE ===
    // If this enemy is predicted to attack us, bonus for hitting them first
    for pred in predictions {
        if pred.unit == target && pred.likely_target.is_some() && pred.confidence > 0.5 {
            score += 25.0; // Preemptive strike!
        }
    }

    // === STRATEGY-SPECIFIC BONUSES ===
    match config.strategy {
        AiStrategy::Annihilation => {
            // Massive bonus for any attack, extra for kills
            score += 30.0;
            if damage >= target_unit.unit.hp {
                score += 50.0; // Kill bonus
            }
        }
        AiStrategy::Attrition => {
            // Bonus for favorable trades
            if damage > counter * 2 {
                score += 25.0; // Good trade
            }
        }
        AiStrategy::Blitz => {
            // Bonus for attacking units blocking path to HQ
            let dist_to_enemy_hq = analysis.enemy_properties.iter()
                .filter(|t| t.terrain == Terrain::Base)
                .map(|t| ((target_unit.pos.x - t.pos.x).abs() + (target_unit.pos.y - t.pos.y).abs()) as f32)
                .min_by(|a, b| a.partial_cmp(b).unwrap())
                .unwrap_or(100.0);
            if dist_to_enemy_hq < 5.0 {
                score += 30.0; // Clearing path to HQ
            }
        }
        _ => {}
    }

    // === STRATEGIC GOAL ALIGNMENT ===
    match goal {
        StrategicGoal::Attack { priority } => {
            score += priority * 0.5;
        }
        StrategicGoal::Defend { .. } => {
            // Defensive attacks on threats to our territory
            if influence.get_territory(target_unit.pos.x, target_unit.pos.y) > 0.0 {
                score += 20.0; // Attacking invader
            }
        }
        _ => {}
    }

    // === POSITION AFTER ATTACK ===
    // Apply risk tolerance to position safety
    let threat_after = influence.get_threat(move_to.0, move_to.1);
    let estimated_hp_after = attacker.unit.hp - counter;
    score += UtilityCurves::position_safety(threat_after, estimated_hp_after)
        * config.risk_tolerance();

    // === INFLUENCE MAP BONUSES ===
    // Attacking in contested territory is good
    let frontline = influence.get_frontline(target_unit.pos.x, target_unit.pos.y);
    score += frontline * 15.0;

    // Attacking high-strategic-value positions
    score += influence.get_strategic(target_unit.pos.x, target_unit.pos.y) * 0.3;

    score
}

fn score_capture_action(
    unit: &UnitInfo,
    move_to: (i32, i32),
    tile_entity: Entity,
    analysis: &GameAnalysis,
    influence: &InfluenceMaps,
    goal: &StrategicGoal,
    predictions: &[PredictedAction],
    _map: &GameMap,
    config: &AiConfig,
    ai_faction: Faction,
    game_data: &GameData,
) -> f32 {
    let tile = match analysis.capturable_tiles.iter().find(|t| t.entity == tile_entity) {
        Some(t) => t,
        None => return -1000.0,
    };

    // Progress toward capture (displayed HP = capture power)
    let progress = if tile.capturing_faction == Some(ai_faction) {
        tile.capture_progress
    } else {
        0
    };
    let total_progress = progress + unit.unit.display_hp();
    let required = game_data.terrain_capture_points(tile.terrain) as i32;

    let is_base = game_data.terrain_produces(tile.terrain);
    // The HQ (which builds nothing) is the win condition
    let is_hq = tile.terrain == Terrain::Base;
    let income = game_data.terrain_income(tile.terrain);

    // === BASE CAPTURE UTILITY ===
    let mut score = UtilityCurves::capture_utility(total_progress, required, income, is_base);

    // === STRATEGY-SPECIFIC BONUSES ===
    match config.strategy {
        AiStrategy::Domination => {
            // Huge bonus for capturing
            score *= 1.5;
            if tile.owner.is_none() {
                score += 30.0; // Extra for neutral properties
            }
        }
        AiStrategy::Blitz => {
            // Only care about enemy HQ
            if is_hq && tile.owner.is_some() && tile.owner != Some(ai_faction) {
                score += 200.0; // This is the win condition!
            } else {
                score *= 0.3; // Ignore other captures
            }
        }
        AiStrategy::Annihilation => {
            // Don't really care about capturing
            score *= 0.3;
        }
        AiStrategy::Swarm => {
            // Need income for swarm
            score *= 1.3;
        }
        _ => {}
    }

    // === ENEMY HQ = VICTORY CONDITION ===
    if is_hq && tile.owner.is_some() && tile.owner != Some(ai_faction) {
        score += 150.0 + 150.0 * config.push_hq;
    }

    // === RISK ASSESSMENT ===
    let threat = influence.get_threat(move_to.0, move_to.1);
    score += UtilityCurves::position_safety(threat, unit.unit.hp) * config.risk_tolerance();

    // If enemies are predicted to attack this position, risky
    for pred in predictions {
        if pred.likely_position == move_to {
            score -= 30.0 * pred.confidence * config.risk_tolerance();
        }
    }

    // === STRATEGIC GOAL ALIGNMENT ===
    match goal {
        StrategicGoal::Expand { priority } => {
            score += priority * 0.8;
        }
        StrategicGoal::Defend { priority } => {
            // Capturing to deny enemy
            if tile.capturing_faction.is_some() && tile.capturing_faction != Some(ai_faction) {
                score += priority * 0.5;
            }
        }
        _ => {}
    }

    // === INFLUENCE MAP ===
    // Capturing behind enemy lines is risky (but personality affects this)
    if influence.get_territory(move_to.0, move_to.1) < -0.3 {
        score -= 20.0 * config.risk_tolerance();
    }

    // Capturing in safe territory is better
    if influence.is_behind_lines(move_to.0, move_to.1) {
        score += 15.0;
    }

    score
}

fn score_move_action(
    unit: &UnitInfo,
    move_to: (i32, i32),
    analysis: &GameAnalysis,
    influence: &InfluenceMaps,
    goal: &StrategicGoal,
    predictions: &[PredictedAction],
    map: &GameMap,
    config: &AiConfig,
    game_data: &GameData,
    routes: &MovementRoutes,
) -> f32 {
    let mut score = 0.0;
    let from = (unit.pos.x, unit.pos.y);

    let terrain = map.get(move_to.0, move_to.1).unwrap_or(Terrain::Grass);
    let defense_bonus = game_data.terrain_defense(terrain) as i32;

    // === TERRAIN DEFENSE ===
    // Personality affects how much we value defensive terrain
    score += defense_bonus as f32 * 4.0 * config.position_value();

    // === THREAT AVOIDANCE ===
    let threat = influence.get_threat(move_to.0, move_to.1);
    score += UtilityCurves::position_safety(threat, unit.unit.hp) * config.risk_tolerance();

    // === SUPPORT FROM ALLIES ===
    let nearby_allies = analysis.ai_units.iter()
        .filter(|u| {
            let dist = (u.pos.x - move_to.0).abs() + (u.pos.y - move_to.1).abs();
            dist <= 3 && u.entity != unit.entity
        })
        .count();
    score += UtilityCurves::support_utility(nearby_allies);

    let stats = game_data.unit_stats(unit.unit_type);
    // An escort or idle carrier must leave capture tiles for infantry.
    // Attacks are scored separately, so clearing a defender is still allowed.
    if !stats.can_capture && analysis.capturable_tiles.iter()
        .any(|t| (t.pos.x, t.pos.y) == move_to) {
        score -= 80.0;
    }

    // A supply trip is a different objective, not a small bonus competing
    // with the pull toward the enemy HQ. Otherwise low-fuel ferries camp at
    // an enemy roost instead of returning to a roost that can refuel them.
    let low_stamina = unit.unit.stamina <= stats.max_stamina / 3;
    let low_ammo = stats.max_ammo > 0 && unit.unit.ammo <= stats.max_ammo / 3;
    if (low_stamina || low_ammo) && routes.can_resupply_from(from) {
        let urgency = if low_stamina && low_ammo { 2.0 } else { 1.0 };
        score += routes.supply_progress(from, move_to) * 12.0 * urgency;
        if routes.at_supply(move_to) { score += 50.0 * urgency; }
        return score;
    }

    // Reward progress along legal terrain routes. Using progress rather than
    // absolute distance keeps far-away objectives worth travelling toward.
    match config.strategy {
        AiStrategy::Blitz => score += routes.hq_progress(from, move_to) * 6.0,
        AiStrategy::Fortress if routes.near_home(move_to) => score += 20.0,
        AiStrategy::Annihilation => score += routes.enemy_progress(from, move_to) * 4.0,
        _ => {}
    }

    // === KEEP FACTORIES FREE ===
    // A unit parked on our own workshop, dock or roost stops it building
    // (property defense made every unit want to sit on one)
    let stats = game_data.unit_stats(unit.unit.unit_type);
    let on_factory = analysis.our_properties.iter()
        .any(|t| (t.pos.x, t.pos.y) == move_to && !game_data.terrain(t.terrain).builds.is_empty());
    let needs_supplies = unit.unit.stamina <= stats.max_stamina / 3
        || (stats.max_ammo > 0 && unit.unit.ammo <= stats.max_ammo / 3)
        || unit.unit.hp <= stats.max_hp / 2;
    if on_factory && !needs_supplies {
        score -= 45.0;
    }

    // Routes end at an attack position or a reachable objective, so a naval
    // gunner can approach a coast without trying to walk onto a land HQ.
    if stats.attack > 0 {
        score += routes.enemy_progress(from, move_to) * 6.0;
    }
    if config.push_hq > 0.0 {
        let pull = if stats.can_capture { 8.0 } else { 4.0 };
        score += routes.hq_progress(from, move_to) * pull * config.push_hq;
    }

    // === STRATEGIC GOAL ALIGNMENT ===
    match goal {
        StrategicGoal::Attack { priority } => {
            score += routes.enemy_progress(from, move_to) * 4.0 * (priority / 100.0);

            // Move toward frontline
            let frontline = influence.get_frontline(move_to.0, move_to.1);
            score += frontline * priority * 0.3;
        }
        StrategicGoal::Defend { priority } => {
            score += routes.defense_progress(from, move_to) * 2.0 * (priority / 100.0);

            // Interpose between enemies and our base
            for pred in predictions {
                if pred.likely_target.is_some() {
                    let dist_to_threat = ((move_to.0 - pred.likely_position.0).abs() +
                        (move_to.1 - pred.likely_position.1).abs()) as f32;
                    if dist_to_threat <= 2.0 {
                        score += 20.0 * pred.confidence;
                    }
                }
            }
        }
        StrategicGoal::Expand { priority } => {
            if stats.can_capture {
                score += routes.capture_progress(from, move_to) * 8.0 * (priority / 100.0);
            }
        }
        StrategicGoal::Consolidate { priority } => {
            // Move toward safe positions but don't flee too aggressively
            let retreat = influence.retreat_value.get(&move_to).copied().unwrap_or(0.0);
            score += retreat * 0.2 * (priority / 100.0);

            // Slight preference for distance from enemies, but don't run away
            let dist_to_enemy = analysis.enemy_units.iter()
                .map(|e| ((move_to.0 - e.pos.x).abs() + (move_to.1 - e.pos.y).abs()) as f32)
                .min_by(|a, b| a.partial_cmp(b).unwrap())
                .unwrap_or(100.0);
            score += dist_to_enemy * 0.2 * (priority / 100.0);
        }
    }

    // === STRATEGIC VALUE OF POSITION ===
    score += influence.get_strategic(move_to.0, move_to.1) * 0.2 * config.position_value();

    // === ARTILLERY POSITIONING ===
    if unit.is_indirect {
        // Stay back but in range
        let can_hit_enemy = analysis.enemy_units.iter().any(|e| {
            let dist = ((move_to.0 - e.pos.x).abs() + (move_to.1 - e.pos.y).abs()) as u32;
            let stats = game_data.unit_stats(unit.unit.unit_type);
            let max_range = (stats.attack_range.1 as i32 + unit.co.range(unit.unit_type, game_data))
                .max(stats.attack_range.0 as i32) as u32;
            dist >= stats.attack_range.0 && dist <= max_range
                && game_data.weapon_vs(unit.unit_type, unit.unit.ammo, e.unit_type, e.unit.submerged).is_some()
        });
        if can_hit_enemy {
            score += 25.0;
        }
        // Extra safety for artillery
        score += UtilityCurves::position_safety(threat, unit.unit.hp) * 0.5 * config.risk_tolerance();
        // Next to an enemy it can't fire at all (minimum range), so keep a gap
        let adjacent_enemy = analysis.enemy_units.iter()
            .any(|e| (move_to.0 - e.pos.x).abs() + (move_to.1 - e.pos.y).abs() <= 1);
        if adjacent_enemy {
            score -= 30.0;
        }
    }

    score
}

fn score_wait_action(unit: &UnitInfo, influence: &InfluenceMaps, config: &AiConfig) -> f32 {
    // Waiting is usually bad, but okay if in a good defensive position
    let threat = influence.get_threat(unit.pos.x, unit.pos.y);
    let support = influence.get_support(unit.pos.x, unit.pos.y);

    // Aggressive personalities hate waiting
    let wait_penalty = match config.personality {
        AiPersonality::Aggressive => -30.0,
        AiPersonality::Reckless => -50.0,
        AiPersonality::Cautious => -10.0,
        AiPersonality::Methodical => -15.0,
    };

    if threat < 10.0 && support > 20.0 {
        wait_penalty + 10.0 // Okay to wait in safe supported position
    } else {
        wait_penalty // Generally want to do something
    }
}

// ============================================================================
// TURN PLANNING
// ============================================================================

fn plan_turn_advanced(
    analysis: &GameAnalysis,
    influence: &InfluenceMaps,
    goals: &[StrategicGoal],
    predictions: &[PredictedAction],
    map: &GameMap,
    config: &AiConfig,
    game_data: &GameData,
    ai_faction: Faction,
    co: &CoBonuses,
    weather: &Weather,
) -> Vec<PlannedAction> {
    let transport_actions = transport::plan(analysis, influence, map, co, weather, game_data);
    let mut actions: Vec<PlannedAction> = Vec::new();
    let mut planned_positions: HashSet<(i32, i32)> = HashSet::new();
    let mut assigned_units: HashSet<Entity> = HashSet::new();
    for plan in &transport_actions {
        assigned_units.insert(plan.unit);
        match &plan.action {
            AiAction::Board { move_to, transport } => {
                assigned_units.insert(*transport);
                planned_positions.insert(*move_to);
            }
            AiAction::Unload { move_to, drops } => {
                planned_positions.insert(*move_to);
                planned_positions.extend(drops.iter().map(|(_, p)| *p));
            }
            AiAction::Move { move_to } => { planned_positions.insert(*move_to); }
            _ => {}
        }
    }

    // Collect all possible actions with scores
    let mut all_possible: Vec<(Entity, AiAction, f32)> = Vec::new();
    let blockers = analysis.blockers_for_us();
    let mut route_cache = HashMap::new();

    for ai_unit in &analysis.ai_units {
        if ai_unit.unit.moved || ai_unit.unit.exhausted || assigned_units.contains(&ai_unit.entity) {
            continue;
        }

        let stats = game_data.unit_stats(ai_unit.unit.unit_type);
        // Terrain and targets are shared by units of a type; ammunition only
        // changes whether their primary weapon is available.
        let routes = route_cache.entry((ai_unit.unit_type, ai_unit.unit.ammo > 0))
            .or_insert_with(|| MovementRoutes::new(ai_unit, analysis, map, co, game_data));
        // Same movement as a player's unit: CO bonus, weather, limited by stamina
        let actual_movement = effective_movement(co.total_movement(ai_unit.unit.unit_type, weather, game_data), ai_unit.unit.stamina);
        // Units pass through their own army, as a player's do; only other
        // armies' units block the way (no tile can be shared at the end)
        let (moves, _) = super::calculate_movement_range_with_rules(
            &ai_unit.pos, actual_movement, map, &blockers, stats.class,
            co.mods.flat_terrain_cost, game_data,
        );
        // Our workshops, docks and roosts stay free to build, unless the unit
        // needs the repair and supplies they give
        let needs_supplies = ai_unit.unit.stamina <= stats.max_stamina / 3
            || (stats.max_ammo > 0 && ai_unit.unit.ammo <= stats.max_ammo / 3)
            || ai_unit.unit.hp <= stats.max_hp / 2;
        let factory = |x: i32, y: i32| !needs_supplies && analysis.our_properties.iter()
            .any(|t| (t.pos.x, t.pos.y) == (x, y) && !game_data.terrain(t.terrain).builds.is_empty());

        let mut moves: Vec<_> = moves.into_iter().collect();
        moves.sort_unstable_by_key(|&(x, y)| (y, x));
        for (mx, my) in &moves {
            if analysis.unit_positions.contains_key(&(*mx, *my))
                && (*mx, *my) != (ai_unit.pos.x, ai_unit.pos.y) {
                continue;
            }

            let move_pos = GridPosition::new(*mx, *my);

            // Evaluate attacks
            if stats.attack > 0 {
                for enemy in &analysis.enemy_units {
                    let dist = move_pos.distance_to(&enemy.pos);
                    let (min_r, max_r) = stats.attack_range;
                    let max_r = if min_r > 1 { (max_r as i32 + co.range(ai_unit.unit_type, game_data)).max(min_r as i32) as u32 } else { max_r };
                    // Indirect units fire only from where they start the turn
                    let moves = (*mx, *my) != (ai_unit.pos.x, ai_unit.pos.y);
                    if min_r > 1 && moves {
                        continue;
                    }
                    // Needs a weapon that hits this target (primary with ammo, or a machine gun)
                    if game_data.weapon_vs(ai_unit.unit.unit_type, ai_unit.unit.ammo, enemy.unit_type, enemy.unit.submerged).is_none() {
                        continue;
                    }

                    if dist >= min_r && dist <= max_r {
                        let action = AiAction::Attack {
                            move_to: (*mx, *my),
                            target: enemy.entity,
                        };
                        let mut score = score_action(ai_unit, &action, analysis, influence, goals, predictions, map, config, game_data, ai_faction, routes);
                        // A unit holding its HQ blocks the capture that wins the game:
                        // when pushing, everything that can reach it hits it
                        let on_enemy_hq = analysis.enemy_properties.iter()
                            .any(|t| t.terrain == Terrain::Base && t.pos.x == enemy.pos.x && t.pos.y == enemy.pos.y);
                        if on_enemy_hq {
                            score += 70.0 * config.push_hq;
                        }
                        all_possible.push((ai_unit.entity, action, score));
                    }
                }
            }

            // Evaluate captures
            if stats.can_capture {
                for tile in &analysis.capturable_tiles {
                    if tile.pos.x == *mx && tile.pos.y == *my {
                        let action = AiAction::Capture {
                            move_to: (*mx, *my),
                            tile: tile.entity,
                        };
                        let score = score_action(ai_unit, &action, analysis, influence, goals, predictions, map, config, game_data, ai_faction, routes);
                        all_possible.push((ai_unit.entity, action, score));
                    }
                }
            }

            // Evaluate moves (never to park on a free factory)
            if factory(*mx, *my) {
                continue;
            }
            let action = AiAction::Move { move_to: (*mx, *my) };
            let score = score_action(ai_unit, &action, analysis, influence, goals, predictions, map, config, game_data, ai_faction, routes);
            all_possible.push((ai_unit.entity, action, score));
        }

        // Wait action (staying on a factory only when nothing else is possible)
        let wait = AiAction::Wait;
        let mut score = score_action(ai_unit, &wait, analysis, influence, goals, predictions, map, config, game_data, ai_faction, routes);
        if factory(ai_unit.pos.x, ai_unit.pos.y) {
            score -= 200.0;
        }
        all_possible.push((ai_unit.entity, wait, score));
    }

    // Sort by score
    all_possible.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));

    // Assign greedily
    for (unit_entity, action, priority) in all_possible {
        if assigned_units.contains(&unit_entity) {
            continue;
        }

        let move_pos = match &action {
            AiAction::Attack { move_to, .. } => Some(*move_to),
            AiAction::Capture { move_to, .. } => Some(*move_to),
            AiAction::Move { move_to } => Some(*move_to),
            AiAction::Wait => None,
            AiAction::Board { move_to, .. } | AiAction::Unload { move_to, .. } => Some(*move_to),
        };

        if let Some(pos) = move_pos {
            if planned_positions.contains(&pos) {
                continue;
            }
            planned_positions.insert(pos);
        }

        assigned_units.insert(unit_entity);
        actions.push(PlannedAction {
            unit: unit_entity,
            action,
            priority,
        });
    }

    // Sort by priority for execution
    actions.sort_by(|a, b| b.priority.partial_cmp(&a.priority).unwrap_or(std::cmp::Ordering::Equal));

    transport_actions.into_iter().chain(actions).collect()
}

// ============================================================================
// SMART PRODUCTION
// ============================================================================

fn smart_production(
    config: &AiConfig,
    funds: &mut ResMut<FactionFunds>,
    faction: Faction,
    analysis: &GameAnalysis,
    tiles: &[(Entity, Tile)],
    commands: &mut Commands,
    map: &GameMap,
    sprite_param: &mut SpriteAssetsParam,
    goals: &[StrategicGoal],
    co: &CoBonuses,
    occupied: &HashSet<(i32, i32)>,
    game_data: &GameData,
    weather: &Weather,
) {
    let empty_bases: Vec<_> = tiles.iter()
        .filter(|(_, t)| {
            super::builds_here(t.terrain, co, game_data)
                && t.owner == Some(faction)
                && !occupied.contains(&(t.position.x, t.position.y))
        })
        .map(|(_, t)| (t.position.x, t.position.y, t.terrain))
        .collect();

    if empty_bases.is_empty() {
        return;
    }

    // Analyze needs
    let owned_types: Vec<_> = analysis.ai_units.iter().flat_map(|u|
        std::iter::once(u.unit_type).chain(u.unit.cargo.iter().map(|c| c.unit_type))).collect();
    let our_scouts = owned_types.iter().filter(|&&u| u == UnitType::Scout).count();
    let _our_combat = analysis.ai_units.iter().filter(|u| u.unit_type != UnitType::Scout).count();
    let enemy_tanks = analysis.enemy_units.iter().filter(|u| u.unit_type == UnitType::Ironclad).count();
    // Siege engines (not foot archers) are what fast raiders are for
    let enemy_artillery = analysis.enemy_units.iter()
        .filter(|u| u.is_indirect && !matches!(game_data.unit_class(u.unit_type), super::UnitClass::Foot | super::UnitClass::Mech))
        .count();

    let primary_goal = goals.first();

    // (unit type, priority)
    let mut build_list: Vec<(UnitType, f32)> = Vec::new();

    // === STRATEGY-BASED PRODUCTION ===
    match config.strategy {
        AiStrategy::Annihilation => {
            // Build heavy combat units
            build_list.push((UnitType::Ironclad, 90.0));
            build_list.push((UnitType::Shocktrooper, 80.0));
            build_list.push((UnitType::Siege, 70.0));
            // Minimal scouts
            if our_scouts < 1 {
                build_list.push((UnitType::Scout, 50.0));
            }
        }
        AiStrategy::Domination => {
            // Lots of scouts for capturing
            build_list.push((UnitType::Scout, 95.0));
            build_list.push((UnitType::Scout, 90.0)); // Want multiple scouts
            build_list.push((UnitType::Recon, 60.0)); // Fast capture support
            build_list.push((UnitType::Shocktrooper, 50.0));
        }
        AiStrategy::Blitz => {
            // Fast, mobile units
            build_list.push((UnitType::Recon, 85.0));
            build_list.push((UnitType::Scout, 80.0)); // For capturing HQ
            build_list.push((UnitType::Ironclad, 70.0));
        }
        AiStrategy::Attrition => {
            // Balanced, cost-effective units
            build_list.push((UnitType::Shocktrooper, 80.0));
            build_list.push((UnitType::Siege, 75.0)); // Artillery for safe damage
            build_list.push((UnitType::Archer, 72.0)); // Cheap ranged support
            if our_scouts < 2 {
                build_list.push((UnitType::Scout, 70.0));
            }
        }
        AiStrategy::Swarm => {
            // Cheap units, lots of them
            build_list.push((UnitType::Scout, 95.0));
            build_list.push((UnitType::Scout, 90.0));
            build_list.push((UnitType::Shocktrooper, 85.0));
            build_list.push((UnitType::Archer, 82.0));
        }
        AiStrategy::Fortress => {
            // Defensive units
            build_list.push((UnitType::Siege, 85.0)); // Artillery
            build_list.push((UnitType::Ironclad, 80.0)); // Tanks to hold ground
            build_list.push((UnitType::Archer, 75.0)); // Volleys from behind the line
            build_list.push((UnitType::Shocktrooper, 70.0));
            if our_scouts < 1 {
                build_list.push((UnitType::Scout, 60.0));
            }
        }
        AiStrategy::Balanced => {
            // Standard production based on goals
            if our_scouts < 2 {
                build_list.push((UnitType::Scout, 85.0));
            }

            match primary_goal {
                Some(StrategicGoal::Attack { .. }) => {
                    build_list.push((UnitType::Ironclad, 70.0));
                    build_list.push((UnitType::Shocktrooper, 65.0));
                }
                Some(StrategicGoal::Defend { .. }) => {
                    build_list.push((UnitType::Siege, 70.0));
                    build_list.push((UnitType::Archer, 66.0));
                    build_list.push((UnitType::Shocktrooper, 65.0));
                }
                Some(StrategicGoal::Expand { .. }) => {
                    build_list.push((UnitType::Scout, 90.0));
                    build_list.push((UnitType::Recon, 60.0));
                }
                _ => {
                    build_list.push((UnitType::Shocktrooper, 60.0));
                }
            }
        }
    }

    // Counter enemy composition (applies to all strategies): soldiers in the
    // open are what arrows are for
    let enemy_foot = analysis.enemy_units.iter()
        .filter(|u| matches!(game_data.unit_class(u.unit_type), super::UnitClass::Foot | super::UnitClass::Mech))
        .count();
    if enemy_foot > 3 {
        build_list.push((UnitType::Archer, (60.0 + enemy_foot as f32 * 4.0).min(85.0)));
    }
    if enemy_tanks > 1 {
        build_list.push((UnitType::Shocktrooper, 75.0 + enemy_tanks as f32 * 10.0));
    }
    if enemy_artillery > 1 {
        build_list.push((UnitType::Recon, (70.0 + enemy_artillery as f32 * 15.0).min(95.0)));
    }

    // Personality adjustments
    match config.personality {
        AiPersonality::Aggressive | AiPersonality::Reckless => {
            // Prefer offensive units
            for (unit_type, priority) in build_list.iter_mut() {
                if *unit_type == UnitType::Ironclad || *unit_type == UnitType::Shocktrooper {
                    *priority += 10.0;
                }
            }
        }
        AiPersonality::Cautious | AiPersonality::Methodical => {
            // Prefer defensive units
            for (unit_type, priority) in build_list.iter_mut() {
                if matches!(unit_type, UnitType::Siege | UnitType::Archer) {
                    *priority += 10.0;
                }
            }
        }
    }

    // Pushing for the HQ needs units that can capture it
    let capturers = owned_types.iter().filter(|&&u| game_data.unit_stats(u).can_capture).count();
    if config.push_hq > 0.3 && capturers < 3 {
        build_list.push((UnitType::Scout, 92.0));
        build_list.push((UnitType::Shocktrooper, 88.0));
    }

    // A mixed army: each unit of a type we already field makes another less
    // wanted (a single favourite used to take over the whole production)
    for (unit_type, priority) in build_list.iter_mut() {
        let owned = owned_types.iter().filter(|&&u| u == *unit_type).count();
        *priority -= owned as f32 * 9.0;
    }
    build_list.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    let mut built = HashMap::new();
    let mut transport_routes = transport::Routes::new(analysis, map, co, weather, game_data);
    for (x, y, terrain) in empty_bases {
        let building = if terrain == Terrain::Storehouse && co.mods.build_on_cities { Terrain::Workshop } else { terrain };
        let mut priorities = build_list.clone();
        priorities.extend(transport_routes.recruitment(building, (x, y), &built));
        let picks = production_candidates(building, &priorities, analysis, co, &built, game_data);
        for unit_type in picks {
            let cost = game_data.production_cost(unit_type, co.cost());
            if funds.spend(faction, cost) {
                spawn_unit(commands, map, &mut sprite_param.meshes, &mut sprite_param.materials, &sprite_param.assets, &sprite_param.images, game_data, faction, unit_type, x, y);
                *built.entry(unit_type).or_insert(0usize) += 1;
                info!("AI ({:?}/{:?}) built {:?} at ({}, {})", config.strategy, config.personality, unit_type, x, y);
                break;
            }
        }
    }
}

/// Rank every combat unit a building can make. Specialist counters must not
/// disappear because a strategy's short shopping list only names ground troops.
fn production_candidates(terrain: Terrain, priorities: &[(UnitType, f32)], analysis: &GameAnalysis,
    co: &CoBonuses, built: &HashMap<UnitType, usize>, data: &GameData) -> Vec<UnitType> {
    let mut choices: Vec<_> = data.buildable_units(terrain).into_iter().filter_map(|kind| {
        let stats = data.unit_stats(kind);
        if stats.attack == 0 {
            return priorities.iter().find(|(u, s)| *u == kind && *s > 0.0 && stats.capacity > 0)
                .map(|(_, score)| (kind, *score));
        }
        let candidate = Unit::new(kind, data);
        let mut score = priorities.iter().filter(|(u, _)| *u == kind).map(|(_, s)| *s)
            .reduce(f32::max).unwrap_or(35.0);
        let owned = analysis.ai_units.iter().map(|u| usize::from(u.unit_type == kind)
            + u.unit.cargo.iter().filter(|c| c.unit_type == kind).count()).sum::<usize>();
        if !priorities.iter().any(|(u, _)| *u == kind) { score -= owned as f32 * 9.0; }
        score -= built.get(&kind).copied().unwrap_or(0) as f32 * 18.0;
        score += (co.attack(kind, Terrain::Grass, data) - 1.0) * 35.0;
        let mut best_counter = 0.0_f32;
        let mut can_hit = false;
        for enemy in &analysis.enemy_units {
            let (damage, _) = estimate_damage(&candidate, Terrain::Grass, &enemy.unit, Terrain::Grass,
                co, &enemy.co, &Weather::default(), data);
            if damage == 0 { continue; }
            can_hit = true;
            // A threat with no effective answer deserves a specialist purchase.
            let covered = analysis.ai_units.iter().filter(|ours| {
                data.weapon_vs(ours.unit_type, ours.unit.ammo, enemy.unit_type, enemy.unit.submerged)
                    .is_some_and(|(base, _)| base >= 50)
            }).count();
            let value = (data.unit_stats(enemy.unit_type).cost as f32 / stats.cost.max(1) as f32).sqrt().min(2.0);
            best_counter = best_counter.max((damage as f32 * value * 0.65).min(90.0) / (1.0 + covered as f32));
        }
        score += best_counter;
        if !analysis.enemy_units.is_empty() && !can_hit && !stats.can_capture { score -= 80.0; }
        // With no known air targets, ground-capable fliers make a useful patrol.
        if analysis.enemy_units.is_empty() && kind == UnitType::Raptor { score -= 25.0; }
        Some((kind, score))
    }).collect();
    choices.sort_by(|a, b| b.1.total_cmp(&a.1));
    choices.into_iter().map(|(kind, _)| kind).collect()
}

// ============================================================================
// AI CO POWER DECISION
// ============================================================================

/// Which power the AI uses this turn, if any: the Super CO Power as soon as
/// it's charged; the CO Power when it's charged and the super is still far off
/// (at least as far again), so the meter isn't spent just short of the super.
/// Powers are worth using only with units on the board.
fn ai_power_choice(
    commanders: &Commanders,
    units: &Query<(Entity, &mut GridPosition, &Transform, &FactionMember, &mut Unit)>,
    faction: Faction,
    game_data: &GameData,
) -> Option<super::PowerLevel> {
    use super::PowerLevel;
    if !units.iter().any(|(_, _, _, f, _)| f.faction == faction) {
        return None;
    }
    if commanders.can_activate(faction, PowerLevel::Super, game_data) {
        return Some(PowerLevel::Super);
    }
    let charge = commanders.get_charge(faction);
    let power = commanders.power_cost(faction, PowerLevel::Power, game_data)?;
    let full = commanders.power_cost(faction, PowerLevel::Super, game_data)?;
    (commanders.can_activate(faction, PowerLevel::Power, game_data) && full.saturating_sub(charge) >= power)
        .then_some(PowerLevel::Power)
}

// ============================================================================
// AI TURN SYSTEM
// ============================================================================

fn ai_turn_system(
    mut ai_res: AiResources,
    turn_state: Res<TurnState>,
    mut funds: ResMut<FactionFunds>,
    time: Res<Time>,
    mut commands: Commands,
    map: Res<GameMap>,
    mut units: Query<(Entity, &mut GridPosition, &Transform, &FactionMember, &mut Unit)>,
    tiles: Query<(Entity, &Tile)>,
    mut events: AiEvents,
    game_result: Res<GameResult>,
    mut commanders: ResMut<Commanders>,
    mut sprite_param: SpriteAssetsParam,
    animations_query: Query<(), With<UnitAnimation>>,
) {
    if game_result.game_over {
        return;
    }

    // The AI plays whichever computer army's turn it is
    let ai_faction = turn_state.current_faction;

    if !ai_res.ai_state.enabled || !ai_res.battle_config.is_ai_faction(ai_faction) {
        ai_res.ai_state.phase = AiTurnPhase::Waiting;
        return;
    }

    // Let the turn's "Day N" banner play out first
    // ...and any battle scene too, so each attack plays out before the next
    if turn_state.phase == TurnPhase::Action || ai_res.banner.playing() || ai_res.battle_scene.busy() {
        return;
    }

    ai_res.ai_state.action_delay.tick(time.delta());
    if !ai_res.ai_state.action_delay.is_finished() {
        return;
    }

    let game_data: &GameData = &ai_res.game_data;

    let all_units: Vec<_> = units.iter().map(|(e, p, _, f, u)| (e, *p, f.clone(), u.clone())).collect();
    let all_tiles: Vec<_> = tiles.iter().map(|(e, t)| (e, t.clone())).collect();
    let mut vision = super::FogOfWar::default();
    vision.enabled = ai_res.fog.enabled;
    vision.update_for(ai_faction, &map, &ai_res.battle_config, &commanders, &ai_res.weather, game_data,
        all_units.iter().map(|(_, p, f, u)| (p, u, f)), all_tiles.iter().map(|(_, t)| t));

    // Get AI config from CO personality
    let co = game_data.commander(commanders.get_active(ai_faction));
    // Go for the HQ when well ahead (army value), or more and more after day 12
    let value = |mine: bool| -> f32 {
        units.iter()
            .filter(|(_, _, _, f, _)| if mine { f.faction == ai_faction } else { !ai_res.battle_config.allied(f.faction, ai_faction) })
            .filter(|(_, p, _, f, _)| f.faction == ai_faction || vision.is_visible(p.x, p.y))
            .map(|(_, _, _, _, u)| game_data.unit_stats(u.unit_type).cost as f32 * u.display_hp() as f32 / 10.0)
            .sum()
    };
    let (ours, theirs) = (value(true), value(false));
    let ahead = if theirs > 0.0 { ((ours / theirs - 1.1) / 0.5).clamp(0.0, 1.0) } else { 1.0 };
    let late = ((turn_state.turn_number as f32 - 12.0) / 12.0).clamp(0.0, 1.0);
    let config = AiConfig {
        personality: co.personality,
        strategy: ai_res.ai_state.config.strategy, // Keep strategy from state
        push_hq: ahead.max(late),
    };

    match ai_res.ai_state.phase {
        AiTurnPhase::Waiting => {
            ai_res.ai_state.focus = None;
            // Update memory with player positions from last turn
            update_memory(&mut ai_res.memory, &units, ai_faction);
            ai_res.memory.turn_count += 1;
            ai_res.ai_state.phase = AiTurnPhase::Planning;
            // Income/resupply for this turn was already triggered by the
            // TurnStartEvent sent when the previous faction ended its turn

            // Log AI configuration at start of turn
            info!("AI Turn ({}) - Strategy: {:?}, Personality: {:?}",
                co.name, config.strategy, config.personality);
        }

        AiTurnPhase::Planning => {
            // Use a CO power before moving, as a player would
            if let Some(level) = ai_power_choice(&commanders, &units, ai_faction, game_data) {
                if let Some(effects) = commanders.activate_power(ai_faction, level, game_data) {
                    events.powers.write(PowerActivatedEvent { faction: ai_faction, level, effects });
                    // Reinforcements and extra moves change the board. Their
                    // deferred effects must land before we plan any orders.
                    ai_res.ai_state.action_delay.reset();
                    return;
                }
            }

            // Full analysis pipeline
            let analysis = analyze_game_state(&all_units, &all_tiles, ai_faction, &ai_res.battle_config, game_data, &commanders, &vision);
            let influence = build_influence_maps(&analysis, &map, &all_tiles, game_data, ai_faction);
            let goals = determine_strategic_goals(&analysis, &influence, &ai_res.memory, &config, game_data);
            let predictions = predict_enemy_actions(&analysis, &influence, &ai_res.memory, &map, game_data);

            info!("AI Strategic Goals: {:?}", goals.iter().take(2).collect::<Vec<_>>());

            // Plan with all systems
            let co = commanders.get_bonuses(ai_faction, game_data);
            let actions = plan_turn_advanced(&analysis, &influence, &goals, &predictions, &map, &config, game_data,
                ai_faction, &co, &ai_res.weather);

            ai_res.turn_plan.actions = actions;
            ai_res.turn_plan.current_index = 0;

            ai_res.ai_state.phase = AiTurnPhase::ExecutingActions;
            ai_res.ai_state.action_delay.reset();
        }

        AiTurnPhase::ExecutingActions => {
            if ai_res.turn_plan.current_index >= ai_res.turn_plan.actions.len() {
                ai_res.ai_state.phase = AiTurnPhase::Production;
                ai_res.ai_state.action_delay.reset();
                return;
            }

            let planned = ai_res.turn_plan.actions[ai_res.turn_plan.current_index].clone();
            let completed = execute_action(
                &mut commands,
                planned.action.clone(),
                planned.unit,
                &mut units,
                &map,
                &ai_res.game_data,
                &commanders.get_bonuses(ai_faction, &ai_res.game_data),
                &ai_res.weather,
                &vision,
                &mut events.attacks,
                &mut events.captures,
                &mut ai_res.turn_plan.pending_transport,
            );

            if !completed {
                // A previous strike removed a target or exposed a blocker.
                // Replan the remaining ready units on the current board.
                ai_res.ai_state.phase = AiTurnPhase::Planning;
                return;
            }
            ai_res.turn_plan.current_index += 1;
            if !matches!(planned.action, AiAction::Wait) {
                ai_res.ai_state.focus = Some(planned.unit);
            }
            // Wait for animation to complete before next action
            ai_res.ai_state.phase = AiTurnPhase::WaitingForAnimation;
            ai_res.ai_state.action_delay.reset();
        }

        AiTurnPhase::WaitingForAnimation => {
            // Wait until all unit animations have completed
            if animations_query.is_empty() {
                ai_res.ai_state.phase = if let Some((entity, action)) = ai_res.turn_plan.pending_transport.take() {
                    transport::finish(entity, action, &mut commands, &units, &map, game_data, &mut events);
                    AiTurnPhase::Planning
                } else { AiTurnPhase::ExecutingActions };
                ai_res.ai_state.action_delay.reset();
            }
        }

        AiTurnPhase::Production => {
            let analysis = analyze_game_state(&all_units, &all_tiles, ai_faction, &ai_res.battle_config, game_data, &commanders, &vision);
            let influence = build_influence_maps(&analysis, &map, &all_tiles, game_data, ai_faction);
            let goals = determine_strategic_goals(&analysis, &influence, &ai_res.memory, &config, game_data);

            let co_bonuses = commanders.get_bonuses(ai_faction, game_data);
            smart_production(
                &config,
                &mut funds,
                ai_faction,
                &analysis,
                &all_tiles,
                &mut commands,
                &map,
                &mut sprite_param,
                &goals,
                &co_bonuses,
                &all_units.iter().map(|(_, p, _, _)| (p.x, p.y)).collect(),
                game_data,
                &ai_res.weather,
            );

            ai_res.ai_state.phase = AiTurnPhase::EndingTurn;
            ai_res.ai_state.action_delay.reset();
        }

        AiTurnPhase::EndingTurn => {
            // Turn handover happens in pass_turn, which runs right after this system
            ai_res.ai_state.phase = AiTurnPhase::Waiting;
            events.end_turn.write(EndTurnRequest);
            info!("AI ended its turn on day {}", turn_state.turn_number);
        }
    }
}

fn update_memory(
    memory: &mut AiMemory,
    units: &Query<(Entity, &mut GridPosition, &Transform, &FactionMember, &mut Unit)>,
    ai_faction: Faction,
) {
    // Track player unit movements for aggression calculation
    let attacks_detected = 0; // TODO: Track actual attacks in future
    let mut total_moves = 0;

    for (entity, pos, _, faction, _) in units.iter() {
        if faction.faction != ai_faction {
            if let Some(&(old_x, old_y)) = memory.player_last_positions.get(&entity) {
                let moved = (pos.x != old_x) || (pos.y != old_y);
                if moved {
                    total_moves += 1;
                    // If they moved closer to our units, that's aggressive
                    // (simplified - just count moves for now)
                }
            }
            memory.player_last_positions.insert(entity, (pos.x, pos.y));
        }
    }

    // Update aggression estimate (exponential moving average)
    if total_moves > 0 {
        let new_aggression = attacks_detected as f32 / total_moves as f32;
        memory.player_aggression = memory.player_aggression * 0.7 + new_aggression * 0.3;
    }
}

#[allow(clippy::too_many_arguments)]
fn execute_action(
    commands: &mut Commands,
    action: AiAction,
    entity: Entity,
    units: &mut Query<(Entity, &mut GridPosition, &Transform, &FactionMember, &mut Unit)>,
    map: &GameMap,
    game_data: &GameData,
    co: &CoBonuses,
    weather: &Weather,
    vision: &super::FogOfWar,
    attack_events: &mut MessageWriter<AttackEvent>,
    capture_events: &mut MessageWriter<CaptureEvent>,
    pending_transport: &mut Option<(Entity, AiAction)>,
) -> bool {
    let Ok((_, start, transform, faction, unit)) = units.get(entity) else { return true };
    if unit.exhausted { return true; }
    let start = *start;
    let faction = faction.faction;
    let unit = unit.clone();
    let height = transform.translation.y;
    let to = match &action {
        AiAction::Attack { move_to, target } => {
            let Ok((_, pos, _, member, defender)) = units.get(*target) else { return false };
            if !vision.is_visible(pos.x, pos.y) || !super::can_attack(&unit, &GridPosition::new(move_to.0, move_to.1),
                &FactionMember { faction }, defender, pos, member, co.range(unit.unit_type, game_data), game_data) {
                return false;
            }
            *move_to
        }
        AiAction::Board { move_to, transport } => {
            let Ok((_, p, _, f, carrier)) = units.get(*transport) else { return false };
            if f.faction != faction || (p.x, p.y) != *move_to || !unit.cargo.is_empty()
                || !carrier.can_carry(unit.unit_type, game_data) { return false; }
            *move_to
        }
        AiAction::Capture { move_to, .. } | AiAction::Move { move_to } | AiAction::Unload { move_to, .. } => *move_to,
        AiAction::Wait => (start.x, start.y),
    };
    let occupied: HashMap<_, _> = units.iter().filter(|(e, ..)| *e != entity)
        .map(|(_, p, _, f, _)| ((p.x, p.y), f.faction)).collect();
    if !matches!(action, AiAction::Board { .. }) && occupied.get(&to).is_some_and(|&f| f == faction || vision.is_visible(to.0, to.1)) {
        return false;
    }
    let known_blockers = occupied.iter()
        .filter(|(p, f)| **f != faction && vision.is_visible(p.0, p.1)).map(|(p, _)| *p).collect();
    let class = game_data.unit_class(unit.unit_type);
    let Some(mut route) = find_path(IVec2::new(start.x, start.y), IVec2::from(to), map, &known_blockers,
        class, co.mods.flat_terrain_cost, game_data) else { return false };
    // Unknown enemies spring the same trap as on a human turn. Stop before
    // their tile, pay only the travelled route, and spend this unit's action.
    let hidden = occupied.iter().filter(|(p, f)| **f != faction && !vision.is_visible(p.0, p.1))
        .map(|(p, _)| *p).collect();
    let friends = occupied.iter().filter(|(_, f)| **f == faction).map(|(p, _)| *p).collect();
    let trapped = super::movement::spring_trap(&mut route, &hidden, &friends);
    let cost: u32 = route.iter().skip(1).map(|p| game_data.step_cost(map.get(p.x, p.y).unwrap(), class, co.mods.flat_terrain_cost)).sum();
    let budget = effective_movement(co.total_movement(unit.unit_type, weather, game_data), unit.stamina);
    if cost > budget { return false; }
    let goal = *route.last().unwrap();
    let travelled = route;
    if travelled.len() > 1 {
        commands.entity(entity).insert(UnitAnimation::from_path(route_waypoints(Some(travelled),
            IVec2::new(start.x, start.y), goal, height, map)));
    }
    if let Ok((_, mut pos, _, _, mut unit)) = units.get_mut(entity) {
        // Keep the passenger's tile reserved while it walks aboard. The load
        // resolves after travel, so logical units never share a board tile.
        if trapped || !matches!(action, AiAction::Board { .. }) {
            pos.x = goal.x;
            pos.y = goal.y;
        }
        unit.stamina -= cost;
        unit.moved = true;
        unit.exhausted = true;
        unit.attacked = !trapped && matches!(action, AiAction::Attack { .. } | AiAction::Capture { .. });
        let dive = game_data.unit_stats(unit.unit_type).dive_stamina;
        if dive > 0 { unit.submerged = unit.stamina > dive * 4; }
    }
    if !trapped {
        if matches!(action, AiAction::Board { .. } | AiAction::Unload { .. }) {
            *pending_transport = Some((entity, action));
            return true;
        }
        match action {
            AiAction::Attack { target, .. } => { attack_events.write(AttackEvent { attacker: entity, defender: target }); }
            AiAction::Capture { tile, .. } => { capture_events.write(CaptureEvent { unit: entity, tile }); }
            _ => {}
        }
    }
    true
}
