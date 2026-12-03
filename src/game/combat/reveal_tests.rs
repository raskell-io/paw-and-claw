//! Exercise the actual resolve/scene/commit pipeline with a manually advanced clock.
use super::*;
use crate::game::*;
use std::time::Duration;

#[derive(Resource, Default)]
struct SaveAllowed(bool);

fn probe_save(snapshot: BattleSnapshot, mut allowed: ResMut<SaveAllowed>) {
    allowed.0 = snapshot.can_save();
}

fn battle(mode: BattleAnimation, hp: (i32, i32)) -> (App, Entity, Entity) {
    let data = GameData::load_defaults();
    let mut app = App::new();
    app.add_message::<AttackEvent>()
        .add_message::<UnitDefeated>()
        .add_message::<PlaySfx>()
        .add_message::<EndTurnRequest>()
        .add_message::<TurnStartEvent>()
        .init_resource::<Time>()
        .init_resource::<BattleScene>().init_resource::<CombatLuck>()
        .init_resource::<Commanders>()
        .init_resource::<FactionFunds>()
        .init_resource::<Weather>()
        .init_resource::<GameResult>()
        .init_resource::<MovementHighlights>()
        .init_resource::<BattleMap>()
        .init_resource::<FogOfWar>()
        .init_resource::<AiState>()
        .init_resource::<TurnBanner>()
        .init_resource::<PendingAction>()
        .init_resource::<SaveAllowed>()
        .insert_resource(TurnState { current_faction: Faction::Western, turn_number: 1, phase: TurnPhase::Select })
        .insert_resource(BattleConfig::new(Faction::Western, Faction::Northern))
        .insert_resource(DisplaySettings { battle: mode })
        .insert_resource(GameMap { width: 4, height: 1, tiles: vec![vec![Terrain::Grass; 4]], ..default() })
        .add_systems(Update, (
            (process_attacks, tick_battle_scene, apply_combat_outcome).chain().in_set(CombatSet),
            (crate::game::turn::check_victory_condition, pass_turn, probe_save).chain().after(CombatSet),
        ));
    let mut spawn = |x, faction, hp| {
        let mut unit = Unit::new(UnitType::Ironclad, &data);
        unit.hp = hp;
        app.world_mut().spawn((unit, GridPosition::new(x, 0), FactionMember { faction })).id()
    };
    let attacker = spawn(0, Faction::Western, hp.0);
    let defender = spawn(1, Faction::Northern, hp.1);
    app.insert_resource(data);
    step(&mut app, 0.0); // Record both armies before either can be routed.
    app.world_mut().write_message(AttackEvent { attacker, defender });
    (app, attacker, defender)
}

fn step(app: &mut App, seconds: f32) {
    app.world_mut().resource_mut::<Time>().advance_by(Duration::from_secs_f32(seconds));
    app.update();
}

fn hp_ammo(app: &App, entity: Entity) -> (i32, u32) {
    let unit = app.world().get::<Unit>(entity).unwrap();
    (unit.hp, unit.ammo)
}

#[test]
fn battle_scenery_uses_each_units_destination_tile() {
    let (mut app, attacker, defender) = battle(BattleAnimation::Full, (100, 100));
    // The attacker has just walked onto a property. Use its destination, not
    // the tile it started on; each side keeps its own ground for the scene.
    app.world_mut().get_mut::<GridPosition>(attacker).unwrap().x = 2;
    app.world_mut().get_mut::<GridPosition>(defender).unwrap().x = 3;
    app.world_mut().resource_mut::<GameMap>().tiles[0] = vec![Terrain::Grass, Terrain::Grass, Terrain::Base, Terrain::Thicket];
    step(&mut app, 0.1);
    let report = &app.world().resource::<BattleScene>().current.as_ref().unwrap().0;
    assert_eq!(report.attacker.terrain, Terrain::Base);
    assert_eq!(report.defender.terrain, Terrain::Thicket);
}

#[test]
fn melee_sound_lands_with_damage_not_before_contact() {
    let (mut app, _, _) = battle(BattleAnimation::Full, (100, 100));
    step(&mut app, 0.0);
    app.world_mut().resource_mut::<Messages<PlaySfx>>().clear(); // Opening cue.
    step(&mut app, INTRO + WINDUP - 0.01);
    assert_eq!(app.world().resource::<Messages<PlaySfx>>().len(), 0);
    let (report, t) = app.world().resource::<BattleScene>().current.as_ref().unwrap();
    assert_eq!(report.hp_at(*t).1, 100.0);
    step(&mut app, 0.02);
    let sounds: Vec<_> = app.world_mut().resource_mut::<Messages<PlaySfx>>().drain().map(|s| s.0).collect();
    assert_eq!(sounds, vec!["hit"]);
    let (report, t) = app.world().resource::<BattleScene>().current.as_ref().unwrap();
    assert!(report.hp_at(*t).1 < 100.0);
}

#[test]
fn indirect_exchanges_never_counter_even_with_counter_break() {
    for kind in [UnitType::Archer, UnitType::Siege, UnitType::Barrage] {
        for counter_first in [false, true] {
            let (mut app, attacker, defender) = battle(BattleAnimation::Full, (100, 100));
            for entity in [attacker, defender] {
                let unit = Unit::new(kind, app.world().resource::<GameData>());
                app.world_mut().entity_mut(entity).insert(unit);
            }
            let distance = app.world().resource::<GameData>().unit_stats(kind).attack_range.0;
            app.world_mut().get_mut::<GridPosition>(defender).unwrap().x = distance as i32;
            if counter_first {
                let mut co = app.world_mut().resource_mut::<Commanders>();
                co.set_commander(Faction::Northern, CommanderId::Tanuki);
                co.power_active.insert(Faction::Northern, PowerLevel::Super);
            }
            let before = (hp_ammo(&app, attacker), hp_ammo(&app, defender));
            step(&mut app, 0.0);
            let report = &app.world().resource::<BattleScene>().current.as_ref().unwrap().0;
            assert_eq!(report.strikes.len(), 1, "{kind:?}, counter-first {counter_first}");
            assert!(report.strikes[0].by_attacker);
            assert!(report.strikes[0].target_hp_after < 100);
            // The board stays private until the scene finishes.
            assert_eq!((hp_ammo(&app, attacker), hp_ammo(&app, defender)), before);
            app.world_mut().resource_mut::<BattleScene>().skip = true;
            step(&mut app, 0.0);
            assert_eq!(hp_ammo(&app, attacker), (100, before.0.1 - 1));
            assert_eq!(hp_ammo(&app, defender).1, before.1.1, "defender never spends ammo");
        }
    }
}

#[test]
fn each_side_uses_its_own_weapon_animation_including_first_strikes() {
    for ranged_type in [UnitType::Recon, UnitType::Flak] {
        for bow_attacker in [true, false] {
            for counter_first in [false, true] {
                let (mut app, attacker, defender) = battle(BattleAnimation::Full, (100, 100));
                for (entity, bow) in [(attacker, bow_attacker), (defender, !bow_attacker)] {
                    // Armor survives the slinger's anti-infantry damage so both
                    // sides can exercise the counterattack path.
                    let melee_type = if ranged_type == UnitType::Flak { UnitType::Ironclad } else { UnitType::Scout };
                    let unit_type = if bow { ranged_type } else { melee_type };
                    let unit = Unit::new(unit_type, app.world().resource::<GameData>());
                    app.world_mut().entity_mut(entity).insert(unit);
                }
                if counter_first {
                    let mut co = app.world_mut().resource_mut::<Commanders>();
                    co.set_commander(Faction::Northern, CommanderId::Tanuki);
                    co.power_active.insert(Faction::Northern, PowerLevel::Super);
                }
                step(&mut app, 0.0);
                let report = &app.world().resource::<BattleScene>().current.as_ref().unwrap().0;
                assert_eq!(report.strikes.len(), 2, "a cosmetic projectile still permits an adjacent counterattack");
                assert_eq!(report.strikes[0].by_attacker, !counter_first);
                for strike in &report.strikes {
                    assert_eq!(strike.ranged, strike.by_attacker == bow_attacker);
                }
                assert_eq!(hp_ammo(&app, attacker).0, 100);
                assert_eq!(hp_ammo(&app, defender).0, 100);
            }
        }
    }
}

#[test]
fn bows_and_slings_release_before_impact_without_revealing_board_damage() {
    for ranged_type in [UnitType::Recon, UnitType::Flak] {
        let (mut app, attacker, defender) = battle(BattleAnimation::Full, (100, 100));
        let bow = Unit::new(ranged_type, app.world().resource::<GameData>());
        app.world_mut().entity_mut(attacker).insert(bow);
        let before = (hp_ammo(&app, attacker), hp_ammo(&app, defender));
        step(&mut app, 0.0);
        app.world_mut().resource_mut::<Messages<PlaySfx>>().clear();
        step(&mut app, INTRO + PROJECTILE_RELEASE - 0.01);
        assert_eq!(app.world().resource::<Messages<PlaySfx>>().len(), 0);
        step(&mut app, 0.02);
        let sounds: Vec<_> = app.world_mut().resource_mut::<Messages<PlaySfx>>().drain().map(|s| s.0).collect();
        assert_eq!(sounds, vec!["shot"]); // A mounted bow is not a siege-engine boom.
        let (report, t) = app.world().resource::<BattleScene>().current.as_ref().unwrap();
        assert_eq!(report.hp_at(*t).1, 100.0);
        step(&mut app, WINDUP - PROJECTILE_RELEASE);
        let sounds: Vec<_> = app.world_mut().resource_mut::<Messages<PlaySfx>>().drain().map(|s| s.0).collect();
        assert_eq!(sounds, vec!["hit"]);
        let (report, t) = app.world().resource::<BattleScene>().current.as_ref().unwrap();
        assert!(report.hp_at(*t).1 < 100.0);
        assert_eq!((hp_ammo(&app, attacker), hp_ammo(&app, defender)), before);
    }
}

#[test]
fn walking_intro_and_impacts_keep_board_and_meters_private() {
    for mode in [BattleAnimation::Full, BattleAnimation::Quick] {
        let (mut app, attacker, defender) = battle(mode, (100, 100));
        let before = (hp_ammo(&app, attacker), hp_ammo(&app, defender));
        app.world_mut().entity_mut(attacker).insert(UnitAnimation::from_path(vec![Vec3::ZERO, Vec3::X]));
        step(&mut app, 0.1);
        assert!(app.world().resource::<BattleScene>().busy());
        assert!(app.world().resource::<BattleScene>().current.is_none());
        assert!(!app.world().resource::<SaveAllowed>().0);
        assert_eq!((hp_ammo(&app, attacker), hp_ammo(&app, defender)), before);
        app.world_mut().entity_mut(attacker).remove::<UnitAnimation>();
        step(&mut app, 0.1);
        let outcome = app.world().resource::<BattleScene>().pending.as_ref().unwrap();
        assert_eq!(outcome.report.strikes.len(), 2, "includes the surviving defender's counter");
        let expected = outcome.units.clone();
        step(&mut app, 0.8); // At least the first impact is underway, even at Full speed.
        assert_eq!((hp_ammo(&app, attacker), hp_ammo(&app, defender)), before);
        assert_eq!(app.world().resource::<Commanders>().get_charge(Faction::Northern), 0);
        assert_eq!(app.world().resource::<Messages<UnitDefeated>>().len(), 0);
        assert!(!app.world().resource::<SaveAllowed>().0);
        step(&mut app, 4.0);
        for (entity, result) in &expected {
            assert_eq!(hp_ammo(&app, *entity), (result.hp, result.ammo));
        }
        assert!(!app.world().resource::<BattleScene>().busy());
        assert!(app.world().resource::<SaveAllowed>().0);
        let charge = app.world().resource::<Commanders>().get_charge(Faction::Northern);
        assert!(charge > 0);
        step(&mut app, 4.0);
        assert_eq!(app.world().resource::<Commanders>().get_charge(Faction::Northern), charge, "commit once");
    }
}

#[test]
fn casualties_and_victory_wait_for_completion_or_skip() {
    for skip in [false, true] {
        let (mut app, attacker, defender) = battle(BattleAnimation::Full, (100, 1));
        step(&mut app, 0.1);
        assert_eq!(app.world().resource::<BattleScene>().current.as_ref().unwrap().0.strikes.len(), 1);
        assert_eq!(hp_ammo(&app, defender).0, 1);
        assert!(!app.world().resource::<GameResult>().game_over);
        // An End turn request cannot change the turn while this result is private.
        app.world_mut().write_message(EndTurnRequest);
        step(&mut app, 0.1);
        assert_eq!(app.world().resource::<TurnState>().current_faction, Faction::Western);
        app.world_mut().resource_mut::<BattleScene>().skip = skip;
        step(&mut app, if skip { 0.1 } else { 3.0 });
        assert!(app.world().get::<Unit>(attacker).is_some());
        assert!(app.world().get::<Unit>(defender).is_none());
        assert_eq!(app.world().resource::<GameResult>().winner, Some(Faction::Western));
        let losses: Vec<_> = app.world_mut().resource_mut::<Messages<UnitDefeated>>().drain().collect();
        assert_eq!(losses.len(), 1);
        assert!(losses[0].silent, "do not repeat the scene's defeat sound on the board");
        step(&mut app, 3.0);
        assert_eq!(app.world().resource::<Messages<UnitDefeated>>().len(), 0);
    }
}

#[test]
fn off_and_disabling_a_scene_commit_the_same_roll() {
    for start in [BattleAnimation::Off, BattleAnimation::Full] {
        let (mut app, attacker, defender) = battle(start, (100, 100));
        step(&mut app, 0.1);
        if start == BattleAnimation::Full {
            let expected = app.world().resource::<BattleScene>().pending.as_ref().unwrap().units.clone();
            app.world_mut().resource_mut::<DisplaySettings>().battle = BattleAnimation::Off;
            step(&mut app, 0.1);
            for (entity, result) in expected {
                assert_eq!(hp_ammo(&app, entity), (result.hp, result.ammo));
            }
        }
        assert!(!app.world().resource::<BattleScene>().busy());
        assert!(hp_ammo(&app, attacker).0 < 100 && hp_ammo(&app, defender).0 < 100);
    }
    let (mut app, _, defender) = battle(BattleAnimation::Off, (100, 1));
    step(&mut app, 0.1);
    assert!(app.world().get::<Unit>(defender).is_none());
    assert!(!app.world_mut().resource_mut::<Messages<UnitDefeated>>().drain().next().unwrap().silent);
}

#[test]
fn counter_first_can_destroy_attacker_without_spoiling_or_firing_its_shot() {
    let (mut app, attacker, defender) = battle(BattleAnimation::Full, (1, 100));
    let ammo = hp_ammo(&app, attacker).1;
    {
        let mut co = app.world_mut().resource_mut::<Commanders>();
        co.set_commander(Faction::Northern, CommanderId::Tanuki);
        co.power_active.insert(Faction::Northern, PowerLevel::Super);
    }
    step(&mut app, 0.1);
    let outcome = app.world().resource::<BattleScene>().pending.as_ref().unwrap();
    assert_eq!(outcome.report.strikes.len(), 1);
    assert!(!outcome.report.strikes[0].by_attacker);
    assert_eq!(outcome.units[0].1.ammo, ammo);
    assert_eq!(hp_ammo(&app, attacker).0, 1);
    assert!(!app.world().resource::<GameResult>().game_over);
    step(&mut app, 3.0);
    assert!(app.world().get::<Unit>(attacker).is_none());
    assert_eq!(hp_ammo(&app, defender).0, 100);
    assert_eq!(app.world().resource::<GameResult>().winner, Some(Faction::Northern));
}

#[test]
fn war_bonds_pay_once_after_the_scene() {
    let (mut app, _, _) = battle(BattleAnimation::Full, (100, 100));
    {
        let mut co = app.world_mut().resource_mut::<Commanders>();
        co.set_commander(Faction::Western, CommanderId::Sable);
        co.power_active.insert(Faction::Western, PowerLevel::Super);
    }
    step(&mut app, 0.1);
    assert_eq!(app.world().resource::<FactionFunds>().get(Faction::Western), 0);
    let amount: u32 = app.world().resource::<BattleScene>().pending.as_ref().unwrap().rewards.iter()
        .filter(|r| r.faction == Faction::Western).map(|r| r.funds).sum();
    assert!(amount > 0);
    app.world_mut().resource_mut::<BattleScene>().skip = true;
    step(&mut app, 0.1);
    assert_eq!(app.world().resource::<FactionFunds>().get(Faction::Western), amount);
    step(&mut app, 4.0);
    assert_eq!(app.world().resource::<FactionFunds>().get(Faction::Western), amount);
}

#[test]
fn queued_attacks_use_committed_hp_and_ignore_destroyed_targets() {
    for defender_hp in [1, 100] {
        let (mut app, attacker, defender) = battle(BattleAnimation::Full, (100, defender_hp));
        app.world_mut().write_message(AttackEvent { attacker, defender });
        step(&mut app, 0.1);
        let remaining = app.world().resource::<BattleScene>().pending.as_ref().unwrap().units[1].1.hp;
        step(&mut app, 4.0);
        assert!(app.world().resource::<BattleScene>().busy(), "queued request keeps input and saving locked");
        assert!(!app.world().resource::<SaveAllowed>().0);
        step(&mut app, 0.1);
        let scene = app.world().resource::<BattleScene>();
        if remaining > 0 {
            assert_eq!(scene.current.as_ref().unwrap().0.defender.hp, remaining);
        } else {
            assert!(!scene.busy(), "stale request is discarded after the target dies");
        }
    }
}
