use super::*;
use crate::game::*;
use std::time::Duration;
use bevy::ecs::system::RunSystemOnce;

mod long_matches;
mod transport;

#[test]
fn escorts_leave_uncaptured_properties_for_nearby_infantry() {
    let data = GameData::load_defaults();
    for kind in [UnitType::Carrier, UnitType::Archer, UnitType::Ironclad, UnitType::Ferrier] {
        for terrain in [Terrain::Storehouse, Terrain::Workshop, Terrain::Base] {
            let mut map = GameMap { width: 8, height: 3, tiles: vec![vec![Terrain::Grass; 8]; 3], ..default() };
            map.tiles[1][4] = terrain;
            let tiles = [(Entity::from_raw_u32(20).unwrap(), Tile { position: IVec2::new(4, 1), terrain,
                owner: Some(Faction::Northern), capture_progress: 0, capturing_faction: None })];
            let mut units = vec![sample(kind, Faction::Western, 4, 1, &data, 1),
                sample(UnitType::Scout, Faction::Western, 2, 1, &data, 2)];
            let mut captured = false;
            for _ in 0..3 {
                let analysis = analyze_game_state(&units, &tiles, Faction::Western,
                    &BattleConfig::new(Faction::Western, Faction::Northern), &data, &Commanders::default(), &FogOfWar::default());
                let influence = build_influence_maps(&analysis, &map, &tiles, &data, Faction::Western);
                let orders = plan_turn_advanced(&analysis, &influence, &[StrategicGoal::Expand { priority: 80.0 }], &[],
                    &map, &AiConfig { push_hq: 1.0, ..default() }, &data, Faction::Western, &CoBonuses::none(), &Weather::default());
                for order in orders {
                    match order.action {
                        AiAction::Move { move_to } => units.iter_mut().find(|u| u.0 == order.unit).unwrap().1 = GridPosition::new(move_to.0, move_to.1),
                        AiAction::Capture { move_to: (4, 1), .. } => captured = true,
                        _ => {}
                    }
                }
                if captured { break; }
            }
            assert!(captured, "{kind:?} blocked infantry from {terrain:?}");
        }
    }
}

#[test]
fn low_fuel_ferries_return_to_a_friendly_roost_despite_hq_pressure() {
    let data = GameData::load_defaults();
    let mut map = GameMap { width: 14, height: 3, tiles: vec![vec![Terrain::Grass; 14]; 3], ..default() };
    let tiles: Vec<_> = [(0, Terrain::Roost, Faction::Western), (12, Terrain::Roost, Faction::Northern),
        (13, Terrain::Base, Faction::Northern)].into_iter().enumerate().map(|(i, (x, terrain, faction))| {
        map.tiles[1][x] = terrain;
        (Entity::from_raw_u32(20 + i as u32).unwrap(), Tile { position: IVec2::new(x as i32, 1), terrain,
            owner: Some(faction), capture_progress: 0, capturing_faction: None })
    }).collect();
    let mut units = vec![sample(UnitType::Ferrier, Faction::Western, 12, 1, &data, 1)];
    units[0].3.stamina = 20;
    for _ in 0..3 {
        let analysis = analyze_game_state(&units, &tiles, Faction::Western,
            &BattleConfig::new(Faction::Western, Faction::Northern), &data, &Commanders::default(), &FogOfWar::default());
        let influence = build_influence_maps(&analysis, &map, &tiles, &data, Faction::Western);
        let orders = plan_turn_advanced(&analysis, &influence, &[StrategicGoal::Attack { priority: 100.0 }], &[],
            &map, &AiConfig { push_hq: 1.0, strategy: AiStrategy::Blitz, ..default() }, &data,
            Faction::Western, &CoBonuses::none(), &Weather::default());
        let AiAction::Move { move_to } = orders[0].action else { panic!("ferry did not refuel: {:?}", orders[0]); };
        assert!(move_to.0 < units[0].1.x, "fuel takes priority over the HQ push");
        units[0].1 = GridPosition::new(move_to.0, move_to.1);
        if move_to == (0, 1) { return; }
    }
    panic!("ferry never reached its friendly roost");
}

#[test]
fn a_hidden_blocker_stops_the_computer_without_overlap_or_free_travel() {
    for friend in [false, true] {
        let data = GameData::load_defaults();
        let mut world = World::new();
        let mover = world.spawn((Unit::new(UnitType::Ironclad, &data), GridPosition::new(0, 0),
            Transform::default(), FactionMember { faction: Faction::Western })).id();
        world.spawn((Unit::new(UnitType::Scout, &data), GridPosition::new(2, 0),
            Transform::default(), FactionMember { faction: Faction::Northern }));
        if friend {
            world.spawn((Unit::new(UnitType::Scout, &data), GridPosition::new(1, 0),
                Transform::default(), FactionMember { faction: Faction::Western }));
        }
        let fuel = world.get::<Unit>(mover).unwrap().stamina;
        world.insert_resource(GameMap { width: 4, height: 1, tiles: vec![vec![Terrain::Grass; 4]], ..default() });
        world.insert_resource(data);
        world.init_resource::<Messages<AttackEvent>>();
        world.init_resource::<Messages<CaptureEvent>>();
        let completed = world.run_system_once(move |mut commands: Commands,
            mut units: Query<(Entity, &mut GridPosition, &Transform, &FactionMember, &mut Unit)>,
            map: Res<GameMap>, data: Res<GameData>, mut attacks: MessageWriter<AttackEvent>, mut captures: MessageWriter<CaptureEvent>| {
            let mut vision = FogOfWar::default();
            vision.enabled = true;
            execute_action(&mut commands, AiAction::Move { move_to: (3, 0) }, mover, &mut units,
                &map, &data, &CoBonuses::none(), &Weather::default(), &vision, &mut attacks, &mut captures, &mut None)
        }).unwrap();
        assert!(completed);
        assert_eq!(world.get::<GridPosition>(mover).unwrap().x, if friend { 0 } else { 1 });
        let unit = world.get::<Unit>(mover).unwrap();
        assert_eq!(unit.stamina, fuel - if friend { 0 } else { 1 });
        assert!(unit.exhausted && !unit.attacked);
        assert!(world.resource::<Messages<AttackEvent>>().is_empty());
    }
}

pub(super) fn sample(kind: UnitType, faction: Faction, x: i32, y: i32, data: &GameData, id: u32) -> (Entity, GridPosition, FactionMember, Unit) {
    (Entity::from_raw_u32(id).unwrap(), GridPosition::new(x, y), FactionMember { faction }, Unit::new(kind, data))
}

pub(super) fn analyze(units: &[(Entity, GridPosition, FactionMember, Unit)], data: &GameData, co: &Commanders) -> GameAnalysis {
    analyze_game_state(units, &[], Faction::Western, &BattleConfig::new(Faction::Western, Faction::Northern),
        data, co, &FogOfWar::default())
}

#[test]
fn recruitment_answers_air_threats_and_does_not_build_useless_fighters() {
    let data = GameData::load_defaults();
    let co = CoBonuses::none();
    let units = vec![sample(UnitType::Talon, Faction::Northern, 5, 0, &data, 1)];
    let analysis = analyze(&units, &data, &Commanders::default());
    let picks = production_candidates(Terrain::Workshop, &[(UnitType::Ironclad, 80.0)], &analysis, &co, &HashMap::new(), &data);
    assert!(matches!(picks[0], UnitType::Flak | UnitType::Stinger), "buy an effective anti-air counter before more ground-only troops");
    let units = vec![sample(UnitType::Ironclad, Faction::Northern, 5, 0, &data, 1)];
    let analysis = analyze(&units, &data, &Commanders::default());
    let picks = production_candidates(Terrain::Roost, &[], &analysis, &co, &HashMap::new(), &data);
    assert_ne!(picks[0], UnitType::Raptor, "air superiority is not a counter to a ground army");
}

#[test]
fn depleted_primary_ammo_still_allows_a_secondary_attack() {
    let data = GameData::load_defaults();
    let mut units = vec![sample(UnitType::Ironclad, Faction::Western, 0, 0, &data, 1),
        sample(UnitType::Scout, Faction::Northern, 1, 0, &data, 2)];
    units[0].3.ammo = 0;
    let analysis = analyze(&units, &data, &Commanders::default());
    let map = GameMap { width: 2, height: 1, tiles: vec![vec![Terrain::Grass; 2]], ..default() };
    let score = score_attack_action(&analysis.ai_units[0], (0, 0), units[1].0, &analysis,
        &InfluenceMaps::new(), &StrategicGoal::Attack { priority: 50.0 }, &[], &map, &AiConfig::default(), &data);
    assert!(score > 0.0, "usable secondary weapon should be considered: {score}");
}

#[test]
fn computer_sight_uses_its_own_scouts_and_hidden_terrain() {
    let data = GameData::load_defaults();
    let mut units = vec![sample(UnitType::Recon, Faction::Western, 0, 0, &data, 1),
        sample(UnitType::Ironclad, Faction::Northern, 3, 0, &data, 2),
        sample(UnitType::Scout, Faction::Northern, 7, 0, &data, 3)];
    let map = GameMap { width: 8, height: 1,
        tiles: vec![vec![Terrain::Grass, Terrain::Grass, Terrain::Grass, Terrain::Thicket, Terrain::Grass, Terrain::Grass, Terrain::Grass, Terrain::Grass]], ..default() };
    let config = BattleConfig::new(Faction::Western, Faction::Northern);
    let commanders = Commanders::default();
    let mut vision = FogOfWar::default();
    vision.enabled = true;
    vision.update_for(Faction::Western, &map, &config, &commanders, &Weather::default(), &data,
        units.iter().map(|(_, p, f, u)| (p, u, f)), std::iter::empty());
    let analysis = analyze_game_state(&units, &[], Faction::Western, &config, &data, &commanders, &vision);
    assert!(analysis.enemy_units.is_empty());
    units[0].1.x = 2;
    vision.update_for(Faction::Western, &map, &config, &commanders, &Weather::default(), &data,
        units.iter().map(|(_, p, f, u)| (p, u, f)), std::iter::empty());
    assert!(vision.is_visible(3, 0), "adjacency reveals the hidden defender");
}

#[test]
fn commander_range_and_exhaustion_are_respected_by_planning() {
    let data = GameData::load_defaults();
    let mut commanders = Commanders::default();
    // Grimjaw is the long-range specialist (Grit).
    commanders.set_commander(Faction::Western, CommanderId::Grimjaw);
    let mut units = vec![sample(UnitType::Siege, Faction::Western, 0, 0, &data, 1),
        sample(UnitType::Ironclad, Faction::Northern, 4, 0, &data, 2)];
    let map = GameMap { width: 5, height: 1, tiles: vec![vec![Terrain::Grass; 5]], ..default() };
    let plan = |units: &[_]| {
        let analysis = analyze(units, &data, &commanders);
        plan_turn_advanced(&analysis, &InfluenceMaps::new(), &[StrategicGoal::Attack { priority: 80.0 }],
            &[], &map, &AiConfig::default(), &data, Faction::Western,
            &commanders.get_bonuses(Faction::Western, &data), &Weather::default())
    };
    assert!(plan(&units).iter().any(|p| matches!(p.action, AiAction::Attack { .. })));
    units[0].3.exhausted = true;
    assert!(plan(&units).is_empty(), "paralyzed and already acted units must not act again");
}

#[test]
fn an_army_advances_from_its_property_when_fog_hides_enemy_units() {
    let data = GameData::load_defaults();
    let mut commanders = Commanders::default();
    commanders.set_commander(Faction::Western, CommanderId::Dusty);
    let config = BattleConfig::new(Faction::Western, Faction::Northern);
    let units = vec![sample(UnitType::Ironclad, Faction::Western, 0, 0, &data, 1)];
    let tiles: Vec<_> = [(0, Faction::Western), (5, Faction::Northern)].into_iter().enumerate().map(|(i, (x, owner))|
        (Entity::from_raw_u32(10 + i as u32).unwrap(), Tile { position: IVec2::new(x, 0), terrain: Terrain::Base,
            owner: Some(owner), capture_progress: 0, capturing_faction: None })).collect();
    let map = GameMap { width: 6, height: 1,
        tiles: vec![vec![Terrain::Base, Terrain::Grass, Terrain::Grass, Terrain::Grass, Terrain::Grass, Terrain::Base]], ..default() };
    let analysis = analyze_game_state(&units, &tiles, Faction::Western, &config, &data, &commanders, &FogOfWar::default());
    let influence = build_influence_maps(&analysis, &map, &tiles, &data, Faction::Western);
    let plan = plan_turn_advanced(&analysis, &influence, &[StrategicGoal::Attack { priority: 100.0 }], &[],
        &map, &AiConfig::default(), &data, Faction::Western, &CoBonuses::none(), &Weather::default());
    assert!(matches!(plan[0].action, AiAction::Move { move_to: (x, _) } if x > 0), "scout ahead instead of camping: {:?}", plan[0]);
}

#[test]
fn one_enemy_is_counted_once_per_threatened_tile() {
    let data = GameData::load_defaults();
    let units = vec![sample(UnitType::Scout, Faction::Western, 0, 0, &data, 1),
        sample(UnitType::Ironclad, Faction::Northern, 4, 0, &data, 2)];
    let analysis = analyze(&units, &data, &Commanders::default());
    let map = GameMap { width: 8, height: 3, tiles: vec![vec![Terrain::Grass; 8]; 3], ..default() };
    let influence = build_influence_maps(&analysis, &map, &[], &data, Faction::Western);
    assert!(influence.get_threat(3, 1) > 0.0);
    assert!(influence.enemy_threat.values().all(|&v| v <= data.unit_stats(UnitType::Ironclad).attack as f32));
}

#[test]
fn capturers_take_the_bridge_detour_instead_of_camping_at_the_river() {
    let data = GameData::load_defaults();
    let mut map = GameMap { width: 9, height: 11, tiles: vec![vec![Terrain::Grass; 9]; 11], ..default() };
    for row in map.tiles.iter_mut().skip(1) { row[4] = Terrain::Pond; }
    map.tiles[0][4] = Terrain::Log;
    map.tiles[8][7] = Terrain::Base;
    let tiles = vec![(Entity::from_raw_u32(10).unwrap(), Tile {
        position: IVec2::new(7, 8), terrain: Terrain::Base, owner: Some(Faction::Northern),
        capture_progress: 0, capturing_faction: None,
    })];
    let mut units = vec![sample(UnitType::Scout, Faction::Western, 3, 8, &data, 1)];
    let config = AiConfig { push_hq: 1.0, ..default() };
    for turn in 0..12 {
        let analysis = analyze_game_state(&units, &tiles, Faction::Western,
            &BattleConfig::new(Faction::Western, Faction::Northern), &data,
            &Commanders::default(), &FogOfWar::default());
        let influence = build_influence_maps(&analysis, &map, &tiles, &data, Faction::Western);
        let plan = plan_turn_advanced(&analysis, &influence, &[StrategicGoal::Attack { priority: 80.0 }],
            &[], &map, &config, &data, Faction::Western, &CoBonuses::none(), &Weather::default());
        match plan[0].action {
            AiAction::Move { move_to } => {
                if turn == 0 { assert!(move_to.1 < 8, "head for the bridge even though it initially leads away from the HQ: {:?}", plan[0]); }
                assert_ne!(move_to, (units[0].1.x, units[0].1.y), "do not spend turns walking in place");
                units[0].1 = GridPosition::new(move_to.0, move_to.1);
            }
            AiAction::Capture { move_to: (7, 8), .. } => return,
            ref action => panic!("detour stalled at turn {turn}: {action:?}"),
        }
    }
    panic!("never reached the HQ by the bridge");
}

#[test]
fn capturers_ignore_properties_on_unreachable_islands() {
    let data = GameData::load_defaults();
    let mut map = GameMap { width: 7, height: 7, tiles: vec![vec![Terrain::Grass; 7]; 7], ..default() };
    for row in &mut map.tiles { row[4] = Terrain::Pond; }
    let tiles: Vec<_> = [(5, 3), (0, 0)].into_iter().enumerate().map(|(i, (x, y))| {
        map.tiles[y][x] = Terrain::Storehouse;
        (Entity::from_raw_u32(10 + i as u32).unwrap(), Tile { position: IVec2::new(x as i32, y as i32),
            terrain: Terrain::Storehouse, owner: None, capture_progress: 0, capturing_faction: None })
    }).collect();
    let units = vec![sample(UnitType::Scout, Faction::Western, 3, 3, &data, 1)];
    let analysis = analyze_game_state(&units, &tiles, Faction::Western,
        &BattleConfig::new(Faction::Western, Faction::Northern), &data,
        &Commanders::default(), &FogOfWar::default());
    let plan = plan_turn_advanced(&analysis, &InfluenceMaps::new(), &[StrategicGoal::Expand { priority: 100.0 }],
        &[], &map, &AiConfig::default(), &data, Faction::Western, &CoBonuses::none(), &Weather::default());
    assert!(matches!(plan[0].action, AiAction::Move { move_to: (x, y) } if x + y < 6), "advance toward the reachable property: {:?}", plan[0]);
}

#[test]
fn empty_galleys_follow_the_channel_back_to_a_dock() {
    let data = GameData::load_defaults();
    let mut map = GameMap { width: 9, height: 11, tiles: vec![vec![Terrain::Pond; 9]; 11], ..default() };
    for row in map.tiles.iter_mut().skip(1) { row[4] = Terrain::Grass; }
    let tiles: Vec<_> = [(7, 8, Terrain::Dock), (2, 8, Terrain::Base)].into_iter().enumerate().map(|(i, (x, y, terrain))| {
        map.tiles[y][x] = terrain;
        (Entity::from_raw_u32(10 + i as u32).unwrap(), Tile { position: IVec2::new(x as i32, y as i32),
            terrain, owner: Some(Faction::Western), capture_progress: 0, capturing_faction: None })
    }).collect();
    let mut units = vec![sample(UnitType::Frigate, Faction::Western, 3, 8, &data, 1)];
    units[0].3.ammo = 0;
    for turn in 0..8 {
        let analysis = analyze_game_state(&units, &tiles, Faction::Western,
            &BattleConfig::new(Faction::Western, Faction::Northern), &data,
            &Commanders::default(), &FogOfWar::default());
        let plan = plan_turn_advanced(&analysis, &InfluenceMaps::new(), &[StrategicGoal::Attack { priority: 80.0 }],
            &[], &map, &AiConfig::default(), &data, Faction::Western, &CoBonuses::none(), &Weather::default());
        let AiAction::Move { move_to } = plan[0].action else { panic!("empty galley stalled: {:?}", plan[0]); };
        if turn == 0 { assert!(move_to.1 < 8, "take the channel around the headland"); }
        assert_ne!(move_to, (units[0].1.x, units[0].1.y));
        if move_to == (7, 8) { return; }
        units[0].1 = GridPosition::new(move_to.0, move_to.1);
    }
    panic!("galley never reached the dock");
}

/// No renderer and no altered game outcomes: only visual travel is completed
/// instantly. Production, captures, powers, damage, upkeep and victory run normally.
fn match_app(id: MapId, commanders: &[CommanderId], fog: bool) -> App {
    let data = GameData::load_defaults();
    let factions = [Faction::Western, Faction::Northern, Faction::Southern, Faction::Nether];
    let map = get_builtin_map(id).with_armies(&factions[..commanders.len()]);
    let mut config = BattleConfig::from_armies(factions[..commanders.len()].iter().enumerate().map(|(i, &faction)| Army {
        faction, ai: true, team: i as u8, defeated: false, facing_left: i % 2 == 1,
    }).collect());
    config.day_limit = Some(30);
    let mut app = App::new();
    app.init_resource::<Time>().init_resource::<Assets<Mesh>>().init_resource::<Assets<StandardMaterial>>()
        .init_resource::<Assets<Image>>().init_resource::<SpriteAssets>().init_resource::<Weather>()
        .init_resource::<FogOfWar>().init_resource::<MovementHighlights>().init_resource::<PendingAction>()
        .init_resource::<GridCursor>().init_resource::<Dialogue>().init_resource::<BattleScene>()
        .insert_resource(DisplaySettings { battle: BattleAnimation::Off })
        .add_message::<UnitDefeated>().add_message::<PlaySfx>().add_message::<PlayEffect>()
        .add_plugins((TurnPlugin, CombatPlugin, CommanderPlugin, AiPlugin))
        .insert_resource(config)
        .insert_resource(TurnState { current_faction: factions[0], turn_number: 1, phase: TurnPhase::Select })
        .insert_resource(GameMap { width: map.width, height: map.height, tiles: map.terrain.clone(), homeworld: map.homeworld, ..default() })
        .add_systems(First, finish_travel);
    app.world_mut().resource_mut::<FogOfWar>().enabled = fog;
    for (i, &co) in commanders.iter().enumerate() { app.world_mut().resource_mut::<Commanders>().set_commander(factions[i], co); }
    for y in 0..map.height as i32 {
        for x in 0..map.width as i32 {
            let material = app.world_mut().resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial::default());
            app.world_mut().spawn((Tile { position: IVec2::new(x, y), terrain: map.get_terrain(x, y).unwrap(),
                owner: map.properties.iter().find(|p| p.x == x && p.y == y).map(|p| p.owner),
                capture_progress: 0, capturing_faction: None }, MeshMaterial3d(material)));
        }
    }
    for u in &map.units {
        app.world_mut().spawn((Unit::new(u.unit_type, &data), GridPosition::new(u.x, u.y),
            FactionMember { faction: u.faction }, Transform::default()));
    }
    app.insert_resource(data);
    app.world_mut().write_message(TurnStartEvent { faction: factions[0] });
    app
}

fn finish_travel(mut commands: Commands, units: Query<Entity, With<UnitAnimation>>) {
    for entity in &units { commands.entity(entity).remove::<UnitAnimation>(); }
}

#[test]
fn a_complete_computer_skirmish_recruits_captures_and_finishes() {
    let mut app = match_app(MapId::SpannIsland, &[CommanderId::Bandit, CommanderId::Grimjaw], false);
    let starting = app.world_mut().query::<&Unit>().iter(app.world()).count();
    let initial_owned = app.world_mut().query::<&Tile>().iter(app.world()).filter(|t| t.owner.is_some()).count();
    let mut max_owned = initial_owned;
    let mut max_units = starting;
    for _ in 0..12000 {
        app.world_mut().resource_mut::<Time>().advance_by(Duration::from_millis(250));
        app.update();
        let mut positions = HashSet::new();
        for (pos, unit) in app.world_mut().query::<(&GridPosition, &Unit)>().iter(app.world()) {
            assert!(positions.insert((pos.x, pos.y)), "units must never overlap");
            assert!(unit.hp > 0 && unit.hp <= 100);
        }
        max_units = max_units.max(positions.len());
        max_owned = max_owned.max(app.world_mut().query::<&Tile>().iter(app.world()).filter(|t| t.owner.is_some()).count());
        if app.world().resource::<GameResult>().game_over { break; }
    }
    let result = app.world().resource::<GameResult>();
    assert!(result.game_over && result.winner.is_some(), "a complete match must finish");
    assert!(max_units > starting, "production must actually happen");
    assert!(max_owned > initial_owned, "neutral properties must actually be captured");
    eprintln!("Skirmish finished: day {} {:?} {:?}; max units {}", app.world().resource::<TurnState>().turn_number,
        result.winner, result.victory_type, max_units);
}

/// Opt-in sweep: complete games on all 24 layouts with alternating fog and
/// every commander represented. These are flow checks, not human win rates.
#[test]
#[ignore = "complete map/commander sweep; run explicitly for balance reviews"]
fn skirmish_catalog_audit() {
    let data = GameData::load_defaults();
    for id in MapId::all_builtin() {
        let map = get_builtin_map(id);
        eprintln!("OPENING {:?} {:?}", id, map.opening_resources(map.army_count(), &data));
    }
    let mut serial = 0;
    for id in MapId::all_builtin() {
        let map = get_builtin_map(id);
        for reverse in [false, true] {
            let mut cos: Vec<_> = (0..map.army_count()).map(|_| {
                let co = CommanderId::all()[serial % CommanderId::all().len()];
                serial += 1;
                co
            }).collect();
            if reverse { cos.reverse(); }
            let mut app = match_app(id, &cos, reverse);
            let mut damaged = false;
            let mut max_units = 0;
            for _ in 0..20000 {
                app.world_mut().resource_mut::<Time>().advance_by(Duration::from_millis(250));
                app.update();
                let mut occupied = HashSet::new();
                for (pos, unit) in app.world_mut().query::<(&GridPosition, &Unit)>().iter(app.world()) {
                    assert!(occupied.insert((pos.x, pos.y)), "overlap on {id:?} day {} army {:?} phase {:?} at {:?}: {:?}",
                        app.world().resource::<TurnState>().turn_number, app.world().resource::<TurnState>().current_faction,
                        app.world().resource::<AiState>().phase, pos, unit);
                    assert!(unit.hp > 0 && unit.hp <= 100, "invalid HP on {id:?}");
                    damaged |= unit.hp < 100;
                }
                max_units = max_units.max(occupied.len());
                if app.world().resource::<GameResult>().game_over { break; }
            }
            let result = app.world().resource::<GameResult>();
            assert!(result.game_over, "stuck on {id:?} with {cos:?}");
            eprintln!("AUDIT {:?} fog={} cos={:?} day={} winner={:?} reason={:?} combat={} max_units={} opening={:?}",
                id, reverse, cos, app.world().resource::<TurnState>().turn_number, result.winner,
                result.victory_type, damaged, max_units, map.opening_resources(map.army_count(), &data));
        }
    }
}
