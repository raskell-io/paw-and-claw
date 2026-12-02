use super::*;

fn island_map() -> GameMap {
    let mut map = GameMap { width: 14, height: 5, tiles: vec![vec![Terrain::Grass; 14]; 5], ..default() };
    for row in &mut map.tiles { row[4] = Terrain::Shore; row[5..9].fill(Terrain::Pond); row[9] = Terrain::Shore; }
    map
}

fn property(id: u32, x: i32, y: i32, terrain: Terrain, owner: Option<Faction>) -> (Entity, Tile) {
    (Entity::from_raw_u32(id).unwrap(), Tile { position: IVec2::new(x, y), terrain, owner,
        capture_progress: 0, capturing_faction: None })
}

fn analysis(units: &[(Entity, GridPosition, FactionMember, Unit)], tiles: &[(Entity, Tile)], data: &GameData) -> GameAnalysis {
    analyze_game_state(units, tiles, Faction::Western, &BattleConfig::new(Faction::Western, Faction::Northern),
        data, &Commanders::default(), &FogOfWar::default())
}

fn plan(analysis: &GameAnalysis, map: &GameMap, data: &GameData) -> Vec<PlannedAction> {
    plan_turn_advanced(analysis, &InfluenceMaps::new(), &[], &[], map, &AiConfig::default(), data,
        Faction::Western, &CoBonuses::none(), &Weather::default())
}

#[test]
fn pickup_reserves_a_shore_rendezvous_and_respects_cargo_rules() {
    let data = GameData::load_defaults();
    let map = island_map();
    let tiles = [property(20, 13, 2, Terrain::Base, Some(Faction::Northern))];
    let mut units = vec![sample(UnitType::Barge, Faction::Western, 4, 2, &data, 1),
        sample(UnitType::Scout, Faction::Western, 2, 2, &data, 2)];
    let board = |units: &[_]| plan(&analysis(units, &tiles, &data), &map, &data).iter()
        .any(|p| matches!(p.action, AiAction::Board { .. }));
    assert!(board(&units));
    units[1].3.exhausted = true;
    assert!(!board(&units));
    units[1].3.exhausted = false;
    units[0].2.faction = Faction::Northern;
    assert!(!board(&units), "cannot use another army's transport");
    units[0].2.faction = Faction::Western;
    units[1].3 = Unit::new(UnitType::Carrier, &data);
    units[1].3.cargo.push(CargoUnit::from_unit(&Unit::new(UnitType::Scout, &data)));
    assert!(!board(&units), "never lose nested cargo");
    units[1].3 = Unit::new(UnitType::Scout, &data);
    units[0].3.cargo = vec![CargoUnit::from_unit(&units[1].3); 2];
    assert!(!board(&units), "full raft cannot board another passenger");
    units[0].3.cargo.clear();
    let tiles = [property(20, 2, 2, Terrain::Storehouse, None), tiles[0].clone()];
    assert!(!plan(&analysis(&units, &tiles, &data), &map, &data).iter()
        .any(|p| matches!(p.action, AiAction::Board { .. })), "finish an available capture first");
}

#[test]
fn caravans_help_long_journeys_and_leave_short_walks_alone() {
    let data = GameData::load_defaults();
    let map = GameMap { width: 28, height: 3, tiles: vec![vec![Terrain::Grass; 28]; 3], ..default() };
    let units = vec![sample(UnitType::Carrier, Faction::Western, 2, 1, &data, 1),
        sample(UnitType::Scout, Faction::Western, 1, 1, &data, 2)];
    for (target, ride) in [(5, false), (27, true)] {
        let tiles = [property(20, target, 1, Terrain::Base, Some(Faction::Northern))];
        assert_eq!(plan(&analysis(&units, &tiles, &data), &map, &data).iter()
            .any(|p| matches!(p.action, AiAction::Board { .. })), ride);
    }
}

#[test]
fn production_requires_a_useful_route_and_unserved_passengers() {
    let data = GameData::load_defaults();
    let mut map = island_map();
    map.tiles[2][4] = Terrain::Dock;
    map.tiles[0][0] = Terrain::Dock;
    let tiles = [property(20, 13, 2, Terrain::Base, Some(Faction::Northern))];
    let mut units = vec![sample(UnitType::Scout, Faction::Western, 2, 2, &data, 1)];
    let demand = |units: &[_], building, pos| super::super::transport::Routes::new(
        &analysis(units, &tiles, &data), &map, &CoBonuses::none(), &Weather::default(), &data).recruitment(building, pos, &HashMap::new());
    assert!(demand(&units, Terrain::Dock, (4, 2)).iter().any(|(u, _)| *u == UnitType::Barge));
    assert!(demand(&units, Terrain::Roost, (0, 0)).iter().any(|(u, _)| *u == UnitType::Ferrier));
    assert!(demand(&units, Terrain::Workshop, (0, 0)).is_empty(), "a caravan cannot bridge the sea");
    assert!(demand(&units, Terrain::Dock, (0, 0)).is_empty(), "a landlocked dock cannot reach the island");
    units.push(sample(UnitType::Barge, Faction::Western, 4, 1, &data, 2));
    assert!(demand(&units, Terrain::Dock, (4, 2)).is_empty(), "use the existing berths first");
    units.push(sample(UnitType::Scout, Faction::Western, 11, 1, &data, 3));
    units.push(sample(UnitType::Scout, Faction::Western, 12, 3, &data, 4));
    assert!(demand(&units, Terrain::Dock, (4, 2)).is_empty(),
        "troops already a short walk from their objective must not inflate transport demand");
}

fn landing_app(kind: UnitType, cargo: usize) -> (App, Entity) {
    let mut app = match_app(MapId::SpannIsland, &[CommanderId::Dusty, CommanderId::Dusty], false);
    let entities: Vec<_> = app.world_mut().query_filtered::<Entity, Or<(With<Unit>, With<Tile>)>>().iter(app.world()).collect();
    for entity in entities { app.world_mut().despawn(entity); }
    let mut map = if kind == UnitType::Carrier {
        GameMap { width: 28, height: 5, tiles: vec![vec![Terrain::Grass; 28]; 5], ..default() }
    } else { island_map() };
    let end = map.width as i32 - 1;
    for (_, tile) in [property(20, 0, 2, Terrain::Base, Some(Faction::Western)),
        property(21, end, 2, Terrain::Base, Some(Faction::Northern))] {
        map.tiles[tile.position.y as usize][tile.position.x as usize] = tile.terrain;
        let material = app.world_mut().resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial::default());
        app.world_mut().spawn((tile, MeshMaterial3d(material)));
    }
    let data = GameData::load_defaults();
    let mut transport = Unit::new(kind, &data);
    for i in 0..cargo {
        let mut passenger = Unit::new(if i == 0 { UnitType::Scout } else { UnitType::Shocktrooper }, &data);
        passenger.hp = 70 + i as i32 * 10;
        transport.cargo.push(CargoUnit::from_unit(&passenger));
    }
    let carrier = app.world_mut().spawn((transport, GridPosition::new(4, 1), Transform::default(),
        FactionMember { faction: Faction::Western })).id();
    if cargo == 0 {
        app.world_mut().spawn((Unit::new(UnitType::Scout, &data), GridPosition::new(2, 2), Transform::default(),
            FactionMember { faction: Faction::Western }));
    }
    app.world_mut().spawn((Unit::new(UnitType::Supplier, &data), GridPosition::new(end, 4), Transform::default(),
        FactionMember { faction: Faction::Northern }));
    app.insert_resource(map);
    app.world_mut().resource_mut::<BattleConfig>().armies[1].ai = false;
    (app, carrier)
}

fn step(app: &mut App) {
    if app.world().resource::<TurnState>().current_faction == Faction::Northern {
        app.world_mut().write_message(EndTurnRequest);
    }
    app.world_mut().resource_mut::<Time>().advance_by(Duration::from_millis(250));
    app.update();
    let mut occupied = HashSet::new();
    for (pos, unit) in app.world_mut().query::<(&GridPosition, &Unit)>().iter(app.world()) {
        assert!(occupied.insert((pos.x, pos.y)), "units overlap at {pos:?}");
        assert!(unit.cargo.len() <= app.world().resource::<GameData>().unit_stats(unit.unit_type).capacity as usize);
    }
}

#[test]
fn low_fuel_carriers_finish_a_useful_landing_before_returning_for_supplies() {
    for kind in [UnitType::Carrier, UnitType::Barge, UnitType::Ferrier] {
        let (mut app, carrier) = landing_app(kind, 1);
        let x = if kind == UnitType::Carrier { 24 } else { 9 };
        *app.world_mut().get_mut::<GridPosition>(carrier).unwrap() = GridPosition::new(x, 1);
        app.world_mut().get_mut::<Unit>(carrier).unwrap().stamina = 10;
        for _ in 0..100 {
            step(&mut app);
            if app.world().get::<Unit>(carrier).is_some_and(|u| u.cargo.is_empty()) { break; }
        }
        assert!(app.world().get::<Unit>(carrier).unwrap().cargo.is_empty(), "{kind:?} kept its passengers aboard");
        let (unit, pos) = app.world_mut().query::<(&Unit, &GridPosition)>().iter(app.world())
            .find(|(u, _)| u.unit_type == UnitType::Scout).unwrap();
        assert_eq!(unit.hp, 70);
        assert!(unit.exhausted, "passengers still lose their landing turn");
        assert!(pos.x >= x, "land toward the objective");
        assert_eq!(*app.world().get::<GridPosition>(carrier).unwrap(), GridPosition::new(x, 1), "unload before leaving for supplies");
    }
}

#[test]
fn all_three_transports_board_deliver_and_enable_a_real_hq_capture() {
    for kind in [UnitType::Barge, UnitType::Ferrier, UnitType::Carrier] {
        let (mut app, carrier) = landing_app(kind, 0);
        let mut boarded = false;
        let mut landed = false;
        for _ in 0..1800 {
            step(&mut app);
            if let Some((passenger, AiAction::Board { .. })) = app.world().resource::<AiTurnPlan>().pending_transport.as_ref() {
                assert!(app.world().get::<Unit>(*passenger).is_some(), "passenger remains visible while walking");
                assert!(app.world().get::<UnitAnimation>(*passenger).is_some(), "boarding waits for actual travel");
                assert!(app.world().get::<Unit>(carrier).unwrap().cargo.is_empty(), "no boarding before the walk finishes");
            }
            let cargo = app.world().get::<Unit>(carrier).map_or(0, |u| u.cargo.len());
            boarded |= cargo > 0;
            if boarded && cargo == 0 && !landed {
                let passengers: Vec<_> = app.world_mut().query::<(&Unit, &GridPosition, &FactionMember)>().iter(app.world())
                    .filter(|(u, _, f)| f.faction == Faction::Western && u.unit_type == UnitType::Scout).collect();
                assert_eq!(passengers.len(), 1);
                assert!(passengers[0].0.exhausted && passengers[0].0.moved, "landing spends passenger's turn");
                assert!(passengers[0].1.x >= if kind == UnitType::Carrier { 20 } else { 9 }, "finish the useful part of the ride");
                landed = true;
            }
            if app.world().resource::<GameResult>().game_over { break; }
        }
        assert!(boarded && landed, "{kind:?} must actually board and deliver");
        let result = app.world().resource::<GameResult>();
        assert_eq!(result.winner, Some(Faction::Western), "{kind:?}: day {}", app.world().resource::<TurnState>().turn_number);
        assert_eq!(result.victory_type, VictoryType::HQCapture);
    }
}

#[test]
fn raft_lands_two_distinct_passengers_without_losing_their_state() {
    let (mut app, carrier) = landing_app(UnitType::Barge, 2);
    for _ in 0..600 {
        step(&mut app);
        if app.world().get::<Unit>(carrier).unwrap().cargo.is_empty() {
            let units: Vec<_> = app.world_mut().query::<(&Unit, &GridPosition)>().iter(app.world())
                .filter(|(u, _)| matches!(u.unit_type, UnitType::Scout | UnitType::Shocktrooper)).collect();
            assert_eq!(units.len(), 2);
            assert!(units.iter().all(|(u, p)| u.exhausted && p.x >= 9));
            assert!(units.iter().any(|(u, _)| u.unit_type == UnitType::Scout && u.hp == 70));
            assert!(units.iter().any(|(u, _)| u.unit_type == UnitType::Shocktrooper && u.hp == 80));
            return;
        }
    }
    panic!("raft failed to unload both berths");
}

#[test]
fn empty_raft_returns_for_another_crossing() {
    let (mut app, carrier) = landing_app(UnitType::Barge, 0);
    let mut aboard = false;
    let mut deliveries = 0;
    for _ in 0..1800 {
        step(&mut app);
        let cargo = app.world().get::<Unit>(carrier).unwrap().cargo.len();
        if cargo > 0 { aboard = true; }
        if aboard && cargo == 0 {
            deliveries += 1;
            if deliveries == 2 { return; }
            aboard = false;
            // The landed force leaves this assignment; a fresh force needs a ride.
            let landed: Vec<_> = app.world_mut().query::<(Entity, &Unit)>().iter(app.world())
                .filter(|(_, u)| u.unit_type == UnitType::Scout).map(|(e, _)| e).collect();
            for entity in landed { app.world_mut().despawn(entity); }
            let scout = Unit::new(UnitType::Scout, app.world().resource::<GameData>());
            app.world_mut().spawn((scout, GridPosition::new(2, 2), Transform::default(), FactionMember { faction: Faction::Western }));
        }
    }
    panic!("empty raft did not return for a second delivery");
}

#[test]
fn a_boarding_order_cannot_teleport_through_a_hidden_blocker() {
    let data = GameData::load_defaults();
    let mut world = World::new();
    let passenger = world.spawn((Unit::new(UnitType::Scout, &data), GridPosition::new(0, 0),
        Transform::default(), FactionMember { faction: Faction::Western })).id();
    let carrier = world.spawn((Unit::new(UnitType::Carrier, &data), GridPosition::new(3, 0),
        Transform::default(), FactionMember { faction: Faction::Western })).id();
    world.spawn((Unit::new(UnitType::Scout, &data), GridPosition::new(2, 0),
        Transform::default(), FactionMember { faction: Faction::Northern }));
    let stamina = world.get::<Unit>(passenger).unwrap().stamina;
    world.insert_resource(data);
    world.insert_resource(GameMap { width: 4, height: 1, tiles: vec![vec![Terrain::Grass; 4]], ..default() });
    world.init_resource::<Messages<AttackEvent>>();
    world.init_resource::<Messages<CaptureEvent>>();
    world.run_system_once(move |mut commands: Commands,
        mut units: Query<(Entity, &mut GridPosition, &Transform, &FactionMember, &mut Unit)>,
        map: Res<GameMap>, data: Res<GameData>, mut attacks: MessageWriter<AttackEvent>, mut captures: MessageWriter<CaptureEvent>| {
        let mut pending = None;
        let mut vision = FogOfWar::default();
        vision.enabled = true;
        assert!(execute_action(&mut commands, AiAction::Board { move_to: (3, 0), transport: carrier }, passenger,
            &mut units, &map, &data, &CoBonuses::none(), &Weather::default(), &vision, &mut attacks, &mut captures, &mut pending));
        assert!(pending.is_none());
    }).unwrap();
    assert_eq!(world.get::<GridPosition>(passenger).unwrap().x, 1);
    assert_eq!(world.get::<Unit>(passenger).unwrap().stamina, stamina - 1);
    assert!(world.get::<Unit>(carrier).unwrap().cargo.is_empty());
}

#[test]
fn a_lost_carrier_leaves_its_walking_passenger_on_a_safe_tile() {
    let (mut app, carrier) = landing_app(UnitType::Barge, 0);
    for _ in 0..100 {
        step(&mut app);
        if let Some((passenger, AiAction::Board { .. })) = app.world().resource::<AiTurnPlan>().pending_transport.clone() {
            let origin = *app.world().get::<GridPosition>(passenger).unwrap();
            app.world_mut().despawn(carrier);
            step(&mut app);
            let unit = app.world().get::<Unit>(passenger).unwrap();
            assert!(unit.exhausted);
            assert_eq!(app.world().get::<GridPosition>(passenger).unwrap().x, origin.x);
            assert_eq!(app.world().get::<GridPosition>(passenger).unwrap().y, origin.y);
            return;
        }
    }
    panic!("no boarding order");
}

#[test]
fn unloading_rejects_occupied_remote_and_duplicate_tiles() {
    let (mut app, carrier) = landing_app(UnitType::Barge, 2);
    app.world_mut().resource_mut::<AiState>().enabled = false;
    app.world_mut().get_mut::<GridPosition>(carrier).unwrap().x = 9;
    // One legal landing, followed by the same tile and a nonadjacent tile.
    for (cargo_index, position) in [(1, (10, 1)), (0, (10, 1)), (0, (13, 1))] {
        app.world_mut().write_message(UnloadEvent { transport: carrier, cargo_index, position });
    }
    step(&mut app);
    assert_eq!(app.world().get::<Unit>(carrier).unwrap().cargo.len(), 1);
    app.world_mut().write_message(UnloadEvent { transport: carrier, cargo_index: 0, position: (10, 1) });
    step(&mut app);
    assert_eq!(app.world().get::<Unit>(carrier).unwrap().cargo.len(), 1, "occupied landing must keep its cargo aboard");
}

#[test]
fn reinforcements_are_present_before_the_ai_plans_its_moves() {
    let (mut app, _) = landing_app(UnitType::Barge, 0);
    let faction = Faction::Western;
    app.world_mut().resource_mut::<Commanders>().set_commander(faction, CommanderId::Sensei);
    let data = GameData::load_defaults();
    let cost = app.world().resource::<Commanders>().power_cost(faction, PowerLevel::Super, &data).unwrap();
    app.world_mut().resource_mut::<Commanders>().power_meter.insert(faction, cost);
    app.world_mut().resource_mut::<GameMap>().tiles[2][3] = Terrain::Storehouse;
    let material = app.world_mut().resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial::default());
    app.world_mut().spawn((property(30, 3, 2, Terrain::Storehouse, Some(faction)).1, MeshMaterial3d(material)));
    let mut summoned = false;
    for _ in 0..120 {
        step(&mut app);
        summoned |= app.world_mut().query::<&Unit>().iter(app.world()).any(|u| u.unit_type == UnitType::Shocktrooper && u.hp == 90);
        if app.world().resource::<AiState>().phase == AiTurnPhase::Planning && summoned {
            assert!(app.world().resource::<AiTurnPlan>().actions.is_empty(), "power effects precede the first plan");
            return;
        }
    }
    panic!("reinforcements were not applied before planning");
}
