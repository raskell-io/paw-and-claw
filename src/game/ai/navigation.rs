use super::*;
use crate::game::UnitClass;
use std::{cmp::Reverse, collections::BinaryHeap};

/// Strategic distances follow terrain, not straight lines through rivers.
/// Occupants are deliberately omitted here: this is a long-term route, while
/// the ordinary movement range and execution still enforce blockers and fog.
pub(super) struct DistanceField {
    width: usize,
    height: usize,
    costs: Vec<u32>,
}

impl DistanceField {
    pub(super) fn new(goals: impl IntoIterator<Item = (i32, i32)>, map: &GameMap,
        class: UnitClass, flat: bool, data: &GameData) -> Self {
        Self::weighted(goals.into_iter().map(|p| (p, 0)), map, class, flat, data, 1)
    }

    pub(super) fn weighted(goals: impl IntoIterator<Item = ((i32, i32), u32)>, map: &GameMap,
        class: UnitClass, flat: bool, data: &GameData, step_weight: u32) -> Self {
        Self::search(goals, map, class, flat, data, step_weight, true)
    }

    pub(super) fn from_start(start: (i32, i32), map: &GameMap,
        class: UnitClass, flat: bool, data: &GameData) -> Self {
        Self::search([(start, 0)], map, class, flat, data, 1, false)
    }

    fn search(goals: impl IntoIterator<Item = ((i32, i32), u32)>, map: &GameMap,
        class: UnitClass, flat: bool, data: &GameData, step_weight: u32, reverse: bool) -> Self {
        let mut field = Self { width: map.width as usize, height: map.height as usize,
            costs: vec![u32::MAX; (map.width * map.height) as usize] };
        let mut open = BinaryHeap::new();
        for ((x, y), cost) in goals {
            if !map.get(x, y).is_some_and(|t| data.is_passable(t, class)) { continue; }
            let index = field.index(x, y).unwrap();
            if field.costs[index] <= cost { continue; }
            field.costs[index] = cost;
            open.push(Reverse((cost, x, y)));
        }
        while let Some(Reverse((cost, x, y))) = open.pop() {
            if cost != field.costs[field.index(x, y).unwrap()] { continue; }
            // Reverse search: a predecessor pays to enter THIS tile, not itself.
            for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                let (nx, ny) = (x + dx, y + dy);
                if !map.get(nx, ny).is_some_and(|t| data.is_passable(t, class)) { continue; }
                let entered = if reverse { (x, y) } else { (nx, ny) };
                let next_cost = cost + data.step_cost(map.get(entered.0, entered.1).unwrap(), class, flat) * step_weight;
                let index = field.index(nx, ny).unwrap();
                if next_cost < field.costs[index] {
                    field.costs[index] = next_cost;
                    open.push(Reverse((next_cost, nx, ny)));
                }
            }
        }
        field
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height)
            .then(|| y as usize * self.width + x as usize)
    }

    pub(super) fn distance(&self, pos: (i32, i32)) -> Option<u32> {
        self.index(pos.0, pos.1).map(|i| self.costs[i]).filter(|&cost| cost != u32::MAX)
    }

    fn progress(&self, from: (i32, i32), to: (i32, i32)) -> f32 {
        self.distance(from).zip(self.distance(to))
            .map_or(0.0, |(before, after)| before as f32 - after as f32)
    }
}

pub(super) struct MovementRoutes {
    enemy: DistanceField,
    captures: DistanceField,
    hq: DistanceField,
    home: DistanceField,
    properties: DistanceField,
    supply: DistanceField,
}

impl MovementRoutes {
    pub(super) fn into_objectives(self, can_capture: bool) -> DistanceField {
        if can_capture && self.captures.costs.iter().any(|&cost| cost != u32::MAX) { self.captures } else { self.enemy }
    }
    pub(super) fn new(unit: &UnitInfo, analysis: &GameAnalysis, map: &GameMap,
        co: &CoBonuses, data: &GameData) -> Self {
        let stats = data.unit_stats(unit.unit_type);
        let (min_range, max_range) = stats.attack_range;
        let max_range = if min_range > 1 {
            (max_range as i32 + co.range(unit.unit_type, data)).max(min_range as i32) as u32
        } else { max_range };
        let firing_tiles = |x: i32, y: i32| {
            let mut tiles = Vec::new();
            for dx in -(max_range as i32)..=max_range as i32 {
                for dy in -(max_range as i32)..=max_range as i32 {
                    let distance = (dx.abs() + dy.abs()) as u32;
                    if distance >= min_range && distance <= max_range { tiles.push((x + dx, y + dy)); }
                }
            }
            tiles
        };
        // Non-capturers escort from a legal firing tile. A ship need not reach
        // dry land to bombard it; an air-only fighter cannot contest a city.
        let approach = |tile: &TileInfo| {
            if stats.can_capture { vec![(tile.pos.x, tile.pos.y)] }
            else if stats.attack > 0 && data.weapon_vs(unit.unit_type, unit.unit.ammo, UnitType::Scout, false).is_some() {
                firing_tiles(tile.pos.x, tile.pos.y)
            } else { Vec::new() }
        };
        let mut enemies: Vec<_> = analysis.enemy_units.iter()
            .filter(|enemy| stats.attack > 0 && data.weapon_vs(unit.unit_type, unit.unit.ammo,
                enemy.unit_type, enemy.unit.submerged).is_some())
            .flat_map(|enemy| firing_tiles(enemy.pos.x, enemy.pos.y)).collect();
        enemies.extend(analysis.enemy_properties.iter().flat_map(approach));
        let field = |goals: Vec<_>| DistanceField::new(goals, map, stats.class, co.mods.flat_terrain_cost, data);
        Self {
            enemy: field(enemies),
            captures: field(analysis.capturable_tiles.iter().map(|t| (t.pos.x, t.pos.y)).collect()),
            hq: field(analysis.enemy_properties.iter().filter(|t| t.terrain == Terrain::Base).flat_map(approach).collect()),
            home: field(analysis.our_properties.iter().filter(|t| t.terrain == Terrain::Base).map(|t| (t.pos.x, t.pos.y)).collect()),
            properties: field(analysis.our_properties.iter().map(|t| (t.pos.x, t.pos.y)).collect()),
            supply: field(analysis.our_properties.iter().filter(|t| data.terrain_resupplies(t.terrain, unit.unit_type))
                .map(|t| (t.pos.x, t.pos.y)).collect()),
        }
    }

    pub(super) fn enemy_progress(&self, from: (i32, i32), to: (i32, i32)) -> f32 { self.enemy.progress(from, to) }
    pub(super) fn capture_progress(&self, from: (i32, i32), to: (i32, i32)) -> f32 { self.captures.progress(from, to) }
    pub(super) fn hq_progress(&self, from: (i32, i32), to: (i32, i32)) -> f32 { self.hq.progress(from, to) }
    pub(super) fn defense_progress(&self, from: (i32, i32), to: (i32, i32)) -> f32 { self.properties.progress(from, to) }
    pub(super) fn supply_progress(&self, from: (i32, i32), to: (i32, i32)) -> f32 { self.supply.progress(from, to) }
    pub(super) fn at_supply(&self, pos: (i32, i32)) -> bool { self.supply.distance(pos) == Some(0) }
    pub(super) fn can_resupply_from(&self, pos: (i32, i32)) -> bool { self.supply.distance(pos).is_some() }
    pub(super) fn near_home(&self, pos: (i32, i32)) -> bool { self.home.distance(pos).is_some_and(|d| d < 4) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::tests::{analyze, sample};
    use crate::game::CommanderId;

    #[test]
    fn route_costs_match_forward_paths_and_commander_terrain_rules() {
        let data = GameData::load_defaults();
        let map = GameMap { width: 4, height: 2, tiles: vec![
            vec![Terrain::Grass, Terrain::Thicket, Terrain::Grass, Terrain::Storehouse],
            vec![Terrain::Log; 4]], ..default() };
        for class in [UnitClass::Wheels, UnitClass::Treads] {
            for flat in [false, true] {
                let distances = DistanceField::new([(3, 0)], &map, class, flat, &data);
                for y in 0..2 { for x in 0..4 {
                    let route = find_path(IVec2::new(x, y), IVec2::new(3, 0), &map, &HashSet::new(), class, flat, &data).unwrap();
                    let cost: u32 = route.iter().skip(1).map(|p| data.step_cost(map.get(p.x, p.y).unwrap(), class, flat)).sum();
                    assert_eq!(distances.distance((x, y)), Some(cost));
                    assert_eq!(DistanceField::from_start((x, y), &map, class, flat, &data).distance((3, 0)), Some(cost));
                    assert_eq!(DistanceField::weighted([((3, 0), 60)], &map, class, flat, &data, 10)
                        .distance((x, y)), Some(60 + cost * 10));
                }}
                assert_eq!(distances.distance((-1, 0)), None);
                assert_eq!(distances.distance((0, -1)), None);
            }
        }
    }

    #[test]
    fn naval_gunners_route_to_water_in_range_of_land_targets() {
        let data = GameData::load_defaults();
        let mut map = GameMap { width: 12, height: 5, tiles: vec![vec![Terrain::Pond; 12]; 5], ..default() };
        for row in &mut map.tiles { row[11] = Terrain::Grass; }
        let units = vec![sample(UnitType::Dreadnought, Faction::Western, 0, 2, &data, 1),
            sample(UnitType::Scout, Faction::Northern, 11, 2, &data, 2)];
        let analysis = analyze(&units, &data, &Commanders::default());
        let routes = MovementRoutes::new(&analysis.ai_units[0], &analysis, &map, &CoBonuses::none(), &data);
        let max_range = data.unit_stats(UnitType::Dreadnought).attack_range.1 as i32;
        assert!(routes.enemy_progress((0, 2), (3, 2)) > 0.0);
        assert_eq!(routes.enemy.distance((11 - max_range, 2)), Some(0));
        assert_eq!(routes.enemy.distance((11, 2)), None, "no land movement for a ship");
        assert!(routes.enemy.distance((10, 2)).unwrap() > 0, "retain the minimum firing range");
        let mut commanders = Commanders::default();
        commanders.set_commander(Faction::Western, CommanderId::Grimjaw);
        let analysis = analyze(&units, &data, &commanders);
        let co = commanders.get_bonuses(Faction::Western, &data);
        assert!(co.range(UnitType::Dreadnought, &data) > 0);
        let routes = MovementRoutes::new(&analysis.ai_units[0], &analysis, &map, &co, &data);
        assert_eq!(routes.enemy.distance((11 - max_range - co.range(UnitType::Dreadnought, &data), 2)), Some(0));
    }

    #[test]
    fn routes_ignore_targets_the_unit_cannot_hit_and_hidden_enemies() {
        let data = GameData::load_defaults();
        let map = GameMap { width: 9, height: 3, tiles: vec![vec![Terrain::Grass; 9]; 3], ..default() };
        let units = vec![sample(UnitType::Siege, Faction::Western, 0, 1, &data, 1),
            sample(UnitType::Raptor, Faction::Northern, 8, 1, &data, 2)];
        let analysis = analyze(&units, &data, &Commanders::default());
        let routes = MovementRoutes::new(&analysis.ai_units[0], &analysis, &map, &CoBonuses::none(), &data);
        assert_eq!(routes.enemy.distance((0, 1)), None, "a catapult cannot chase an airborne target");
        let mut units = units;
        units[1].3 = Unit::new(UnitType::Scout, &data);
        let mut fog = crate::game::FogOfWar::default();
        fog.enabled = true;
        let analysis = analyze_game_state(&units, &[], Faction::Western,
            &BattleConfig::new(Faction::Western, Faction::Northern), &data, &Commanders::default(), &fog);
        let routes = MovementRoutes::new(&analysis.ai_units[0], &analysis, &map, &CoBonuses::none(), &data);
        assert_eq!(routes.enemy.distance((0, 1)), None, "routes must not reveal hidden troops");
    }
}
