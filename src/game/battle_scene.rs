//! Advance Wars battle scenes: each attack is replayed as a short side-view
//! clash. Combat (`combat::process_attacks`) rolls damage once on copies,
//! keeping the outcome private until the scene ends. Requests queue here and
//! play one at a time; while one plays the board and the AI wait. The UI
//! draws the scene from `BattleScene::current` (`ui/battle_scene.rs`).
//!
//! The player picks Full, Quick or Off (map menu Options); any button skips.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

use super::{Faction, PlaySfx, Terrain, UnitAnimation, UnitType};

pub struct BattleScenePlugin;

impl Plugin for BattleScenePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BattleScene>()
            .init_resource::<DisplaySettings>()
            .add_systems(Update, save_display_settings);
    }
}

/// One side of a battle as it started
#[derive(Clone, Debug)]
pub struct Combatant {
    pub faction: Faction,
    pub unit_type: UnitType,
    pub terrain: Terrain,
    /// Internal HP (0-100) before the battle
    pub hp: i32,
}

/// One blow: who struck, the target's HP afterwards, and how it was dealt
#[derive(Clone, Debug)]
pub struct Strike {
    pub by_attacker: bool,
    pub target_hp_after: i32,
    /// Shows a projectile and an early release. Presentation only: adjacent
    /// mounted bow shots still obey the same direct-attack/counterattack rules.
    pub ranged: bool,
}

/// A resolved attack, for the battle scene to replay
#[derive(Clone, Debug)]
pub struct BattleReport {
    pub attacker: Combatant,
    pub defender: Combatant,
    pub strikes: Vec<Strike>,
}

/// How battles are shown
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum BattleAnimation {
    #[default]
    Full,
    /// Twice as fast
    Quick,
    Off,
}

impl BattleAnimation {
    pub fn name(self) -> &'static str {
        match self {
            BattleAnimation::Full => "Full",
            BattleAnimation::Quick => "Quick",
            BattleAnimation::Off => "Off",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            BattleAnimation::Full => BattleAnimation::Quick,
            BattleAnimation::Quick => BattleAnimation::Off,
            BattleAnimation::Off => BattleAnimation::Full,
        }
    }

    fn speed(self) -> f32 {
        if self == BattleAnimation::Quick { 2.0 } else { 1.0 }
    }
}

/// Display options, saved with the other settings
#[derive(Resource, Clone, Debug, Serialize, Deserialize)]
pub struct DisplaySettings {
    pub battle: BattleAnimation,
}

impl Default for DisplaySettings {
    fn default() -> Self {
        super::read_setting("display")
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or(Self { battle: BattleAnimation::Full })
    }
}

fn save_display_settings(settings: Res<DisplaySettings>) {
    if settings.is_changed() && !settings.is_added() {
        if let Ok(json) = serde_json::to_string(&*settings) {
            let _ = super::write_setting("display", &json);
        }
    }
}

// ============================================================================
// TIMING (seconds at Full speed)
// ============================================================================

/// The two sides slide in
pub const INTRO: f32 = 0.5;
/// One strike: wind-up, impact (HP counts down), a beat after
pub const WINDUP: f32 = 0.4;
/// Ranged weapons release before contact, leaving time for the projectile to fly.
pub const PROJECTILE_RELEASE: f32 = WINDUP * 0.5;
pub const IMPACT: f32 = 0.6;
pub const BEAT: f32 = 0.2;
pub const STRIKE: f32 = WINDUP + IMPACT + BEAT;
/// The scene fades out
pub const OUTRO: f32 = 0.5;

impl BattleReport {
    /// A defeat is revealed only after that strike's HP countdown reaches zero.
    /// Keep the fighter visible for a short retreat/fade instead of popping away.
    pub fn defeat_progress(&self, t: f32, attacker: bool) -> Option<f32> {
        self.strikes.iter().enumerate().find_map(|(i, strike)| {
            let at = INTRO + i as f32 * STRIKE + WINDUP + IMPACT;
            (strike.by_attacker != attacker && strike.target_hp_after <= 0 && t >= at)
                .then(|| ((t - at) / 0.38).clamp(0.0, 1.0))
        })
    }

    pub fn duration(&self) -> f32 {
        INTRO + self.strikes.len() as f32 * STRIKE + OUTRO
    }

    /// Each side's HP at `t` seconds into the scene, counting down during impacts
    pub fn hp_at(&self, t: f32) -> (f32, f32) {
        let mut hp = (self.attacker.hp as f32, self.defender.hp as f32);
        for (i, strike) in self.strikes.iter().enumerate() {
            let start = INTRO + i as f32 * STRIKE + WINDUP;
            let k = ((t - start) / IMPACT).clamp(0.0, 1.0);
            let target = if strike.by_attacker { &mut hp.1 } else { &mut hp.0 };
            *target += (strike.target_hp_after as f32 - *target) * k;
        }
        hp
    }

    /// The strike in progress at `t` and how far through it is (0-1), if any
    pub fn strike_at(&self, t: f32) -> Option<(&Strike, f32)> {
        let i = ((t - INTRO) / STRIKE).floor();
        if i < 0.0 {
            return None;
        }
        self.strikes.get(i as usize).map(|s| (s, (t - INTRO - i * STRIKE) / STRIKE))
    }

    /// Play a strike once. The middle frame is melee contact or ranged release;
    /// projectiles then fly before HP falls. The final beat uses the idle sprite.
    pub fn attack_frame(&self, t: f32, by_attacker: bool, frames: u32) -> Option<u32> {
        if frames < 2 { return None; }
        let (strike, _) = self.strike_at(t)?;
        let start = INTRO + ((t - INTRO) / STRIKE).floor() * STRIKE;
        let contact_time = start + WINDUP;
        if strike.by_attacker != by_attacker || t >= contact_time + IMPACT {
            return None;
        }
        let contact = frames / 2;
        let windup = if strike.ranged { PROJECTILE_RELEASE } else { WINDUP };
        let action_time = start + windup;
        let recovery = WINDUP + IMPACT - windup;
        let frame = if t < action_time {
            ((t - start) / windup * contact as f32) as u32
        } else {
            contact + ((t - action_time) / recovery * (frames - contact) as f32) as u32
        };
        Some(frame.min(frames - 1))
    }

    /// Recoil only when damage lands, then recover before the next strike.
    /// A lethal blow holds the recoil pose through the existing defeat fade.
    pub fn hit_frame(&self, t: f32, attacker: bool, frames: u32) -> Option<u32> {
        if frames < 2 { return None; }
        let mut hp = if attacker { self.attacker.hp } else { self.defender.hp };
        for (i, strike) in self.strikes.iter().enumerate() {
            if strike.by_attacker == attacker { continue; }
            let damaged = strike.target_hp_after < hp;
            hp = strike.target_hp_after;
            let contact = INTRO + i as f32 * STRIKE + WINDUP;
            if damaged && t >= contact && (hp <= 0 || t < contact + IMPACT) {
                let frame = ((t - contact) / IMPACT * frames as f32) as u32;
                let last = if hp <= 0 { frames / 2 - 1 } else { frames - 1 };
                return Some(frame.min(last));
            }
        }
        None
    }
}

/// Battles waiting to be shown, and the one on screen
#[derive(Resource, Default)]
pub struct BattleScene {
    pub(super) attacks: VecDeque<super::AttackEvent>,
    pub(super) pending: Option<super::combat::CombatOutcome>,
    pub(super) finished: bool,
    /// The scene playing and its time in seconds (at Full speed)
    pub current: Option<(BattleReport, f32)>,
    /// Ask to end the current scene (any button)
    pub skip: bool,
}

impl BattleScene {
    /// A battle is on screen or about to be: the board and the AI wait
    pub fn busy(&self) -> bool {
        self.pending.is_some() || !self.attacks.is_empty() || self.current.is_some()
    }
}

fn airborne_drop(game_data: &super::GameData, faction: Faction, unit_type: UnitType) -> bool {
    matches!(game_data.unit_class(unit_type), super::UnitClass::Air | super::UnitClass::AirTransport)
        && matches!(game_data.projectile_style(faction, unit_type),
            Some(super::ProjectileStyle::Firepot | super::ProjectileStyle::Boulder | super::ProjectileStyle::Stone))
}

/// Weapon release sound; dropped ammunition makes its impact sound on arrival.
pub fn strike_sound(game_data: &super::GameData, faction: Faction, unit_type: UnitType, projectile: bool) -> &'static str {
    if projectile && airborne_drop(game_data, faction, unit_type) {
        return "whoosh";
    }
    let (min_range, _) = game_data.unit_stats(unit_type).attack_range;
    match (projectile, min_range > 1, game_data.unit_class(unit_type)) {
        (true, true, super::UnitClass::Treads | super::UnitClass::Wheels) => "boom",
        (true, _, _) => "shot",
        _ => "hit",
    }
}

fn projectile_impact_sound(game_data: &super::GameData, faction: Faction, unit_type: UnitType) -> &'static str {
    if game_data.projectile_style(faction, unit_type) == Some(super::ProjectileStyle::Firepot) { "boom" } else { "hit" }
}

pub(super) fn tick_battle_scene(
    time: Res<Time>,
    mut scene: ResMut<BattleScene>,
    settings: Res<DisplaySettings>,
    walking: Query<(), With<UnitAnimation>>,
    game_data: Res<super::GameData>,
    mut play: MessageWriter<PlaySfx>,
) {
    let Some(pending) = scene.pending.as_ref() else { return };
    if settings.battle == BattleAnimation::Off {
        if scene.current.is_none() {
            let attacker = &pending.report.attacker;
            let sound = if airborne_drop(&game_data, attacker.faction, attacker.unit_type) {
                projectile_impact_sound(&game_data, attacker.faction, attacker.unit_type)
            } else {
                strike_sound(&game_data, attacker.faction, attacker.unit_type,
                    game_data.projectile_attack(attacker.faction, attacker.unit_type))
            };
            play.write(PlaySfx(sound));
        }
        scene.finished = true;
        return;
    }
    // A scene starts once the attacker has walked to its spot
    if scene.current.is_none() {
        if !walking.is_empty() {
            return;
        }
        let report = pending.report.clone();
        debug!("Battle scene: {:?} attacks {:?}", report.attacker.unit_type, report.defender.unit_type);
        scene.current = Some((report, 0.0));
        scene.skip = false;
        play.write(PlaySfx("select"));
    }
    let skip = std::mem::take(&mut scene.skip);
    let Some((report, t)) = scene.current.as_mut() else { return };
    let before = *t;
    *t += time.delta_secs() * settings.battle.speed();
    let now = *t;

    // Sounds at the moment each strike lands, and when a side is wiped out
    for (i, strike) in report.strikes.iter().enumerate() {
        let start = INTRO + i as f32 * STRIKE;
        let shooter = if strike.by_attacker { &report.attacker } else { &report.defender };
        let sound_at = start + if strike.ranged { PROJECTILE_RELEASE } else { WINDUP };
        if before < sound_at && now >= sound_at {
            play.write(PlaySfx(strike_sound(&game_data, shooter.faction, shooter.unit_type, strike.ranged)));
        }
        if strike.ranged && before < start + WINDUP && now >= start + WINDUP {
            play.write(PlaySfx(projectile_impact_sound(&game_data, shooter.faction, shooter.unit_type)));
        }
        if before < start + WINDUP + IMPACT && now >= start + WINDUP + IMPACT && strike.target_hp_after <= 0 {
            play.write(PlaySfx("defeat"));
        }
    }
    if skip || now >= report.duration() {
        scene.finished = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report() -> BattleReport {
        let side = |hp| Combatant { faction: Faction::Western, unit_type: UnitType::Scout, terrain: Terrain::Grass, hp };
        BattleReport {
            attacker: side(100),
            defender: side(80),
            strikes: vec![
                Strike { by_attacker: true, target_hp_after: 30, ranged: false },
                Strike { by_attacker: false, target_hp_after: 85, ranged: false },
            ],
        }
    }

    #[test]
    fn bombers_release_quietly_and_explode_only_at_impact() {
        let data = super::super::GameData::load_defaults();
        for &faction in Faction::all() {
            assert_eq!(strike_sound(&data, faction, UnitType::Talon, true), "whoosh");
            assert_eq!(projectile_impact_sound(&data, faction, UnitType::Talon),
                if faction == Faction::Northern { "hit" } else { "boom" });
        }
        assert_eq!(strike_sound(&data, Faction::Western, UnitType::Skywing, true), "shot");
        assert_eq!(strike_sound(&data, Faction::Western, UnitType::Siege, true), "boom");
        assert_eq!(strike_sound(&data, Faction::Eastern, UnitType::Raptor, false), "hit");
    }

    #[test]
    fn defeat_is_revealed_only_after_the_lethal_strike_finishes() {
        let mut r = report();
        r.strikes[0].target_hp_after = 0;
        r.strikes.truncate(1);
        let at = INTRO + WINDUP + IMPACT;
        assert_eq!(r.defeat_progress(at - 0.01, false), None);
        assert_eq!(r.defeat_progress(at, false), Some(0.0));
        assert!(r.defeat_progress(at + 0.19, false).unwrap() > 0.4);
        assert_eq!(r.defeat_progress(r.duration(), false), Some(1.0));
        assert_eq!(r.defeat_progress(r.duration(), true), None);
    }

    #[test]
    fn hp_counts_down_during_each_impact() {
        let r = report();
        assert_eq!(r.hp_at(0.0), (100.0, 80.0));
        // Halfway through the first impact the defender is halfway down
        let mid = INTRO + WINDUP + IMPACT / 2.0;
        assert!((r.hp_at(mid).1 - 55.0).abs() < 0.01);
        // After both strikes
        assert_eq!(r.hp_at(r.duration()), (85.0, 30.0));
        assert!(r.strike_at(INTRO + STRIKE + 0.1).is_some_and(|(s, _)| !s.by_attacker));
    }

    #[test]
    fn authored_attacks_land_with_damage_and_restart_for_the_counterattack() {
        let r = report();
        assert_eq!(r.attack_frame(INTRO - 0.01, true, 8), None);
        for (index, by_attacker) in [(0, true), (1, false)] {
            let start = INTRO + index as f32 * STRIKE;
            assert_eq!(r.attack_frame(start, by_attacker, 8), Some(0));
            assert_eq!(r.attack_frame(start + WINDUP - 0.01, by_attacker, 8), Some(3));
            assert_eq!(r.attack_frame(start + WINDUP, by_attacker, 8), Some(4));
            assert_eq!(r.attack_frame(start + WINDUP + IMPACT - 0.01, by_attacker, 8), Some(7));
            assert_eq!(r.attack_frame(start + WINDUP + IMPACT, by_attacker, 8), None);
            assert_eq!(r.attack_frame(start + WINDUP, !by_attacker, 8), None);
        }
        assert_eq!(r.attack_frame(r.duration(), true, 8), None);
        assert_eq!(r.attack_frame(INTRO, true, 1), None);
    }

    #[test]
    fn hit_reactions_wait_for_contact_and_recover_before_the_counterattack() {
        for ranged in [false, true] {
            let mut r = report();
            for strike in &mut r.strikes { strike.ranged = ranged; }
            for (i, target) in [(0, false), (1, true)] {
                let start = INTRO + i as f32 * STRIKE;
                let contact = start + WINDUP;
                assert_eq!(r.hit_frame(start + PROJECTILE_RELEASE, target, 8), None);
                assert_eq!(r.hit_frame(contact - 0.001, target, 8), None);
                assert_eq!(r.hit_frame(contact, target, 8), Some(0));
                assert_eq!(r.hit_frame(contact + IMPACT - 0.01, target, 8), Some(7));
                assert_eq!(r.hit_frame(contact + IMPACT, target, 8), None);
                assert_eq!(r.hit_frame(start + STRIKE, target, 8), None);
                assert_eq!(r.hit_frame(contact, !target, 8), None);
            }
        }
    }

    #[test]
    fn hit_reactions_follow_strike_order_and_ignore_zero_damage() {
        let mut r = report();
        // Counter Break strikes first; either side can be the first hit target.
        r.strikes.reverse();
        assert_eq!(r.hit_frame(INTRO + WINDUP, true, 8), Some(0));
        assert_eq!(r.hit_frame(INTRO + WINDUP, false, 8), None);
        r.strikes = vec![
            Strike { by_attacker: true, target_hp_after: 30, ranged: false },
            Strike { by_attacker: true, target_hp_after: 30, ranged: false },
        ];
        assert_eq!(r.hit_frame(INTRO + STRIKE + WINDUP, false, 8), None);
        assert_eq!(r.hit_frame(INTRO + WINDUP, false, 1), None);
    }

    #[test]
    fn lethal_hits_hold_recoil_instead_of_recovering_during_defeat() {
        let mut r = report();
        r.strikes.truncate(1);
        r.strikes[0].target_hp_after = 0;
        let contact = INTRO + WINDUP;
        assert_eq!(r.hit_frame(contact - 0.01, false, 8), None);
        assert_eq!(r.hit_frame(contact, false, 8), Some(0));
        for t in [contact + IMPACT * 0.5, contact + IMPACT, r.duration()] {
            assert_eq!(r.hit_frame(t, false, 8), Some(3));
        }
    }

    #[test]
    fn ranged_animation_releases_before_damage_and_recovers_through_impact() {
        let mut r = report();
        for strike in &mut r.strikes { strike.ranged = true; }
        for (index, by_attacker) in [(0, true), (1, false)] {
            let start = INTRO + index as f32 * STRIKE;
            let release = start + PROJECTILE_RELEASE;
            assert_eq!(r.attack_frame(release - 0.01, by_attacker, 8), Some(3));
            assert_eq!(r.attack_frame(release, by_attacker, 8), Some(4));
            assert_eq!(r.hp_at(release), r.hp_at(start));
            assert_eq!(r.hp_at(start + WINDUP), r.hp_at(start));
            let during_impact = r.hp_at(start + WINDUP + IMPACT * 0.5);
            assert_ne!(during_impact, r.hp_at(start));
            assert_eq!(r.attack_frame(release, !by_attacker, 8), None);
            assert_eq!(r.attack_frame(start + WINDUP + IMPACT - 0.01, by_attacker, 8), Some(7));
            assert_eq!(r.attack_frame(start + WINDUP + IMPACT, by_attacker, 8), None);
        }
    }
}
