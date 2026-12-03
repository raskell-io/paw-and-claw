use super::*;

/// Replayable long matches. PAW_AUDIT_SEED selects the luck stream, while
/// PAW_AUDIT_MAP / PAW_AUDIT_FOG restrict cases. Outcomes are observations,
/// not win-rate estimates. Live play still uses fresh random luck.
#[test]
#[ignore = "long land/naval matches; run explicitly for Skirmish reviews"]
fn skirmish_long_match_audit() {
    let only_map = std::env::var("PAW_AUDIT_MAP").ok();
    let seed: u64 = std::env::var("PAW_AUDIT_SEED").map(|s| s.parse().expect("PAW_AUDIT_SEED must be a u64")).unwrap_or(20261203);
    let only_fog: Option<bool> = std::env::var("PAW_AUDIT_FOG").ok().map(|s| s.parse().expect("PAW_AUDIT_FOG must be true or false"));
    let mut cases = 0;
    let evidence = std::env::var_os("PAW_AUDIT_DIR").map(std::path::PathBuf::from);
    if let Some(dir) = &evidence { std::fs::create_dir_all(dir).unwrap(); }
    for id in [MapId::SpannIsland, MapId::TwinBases, MapId::RiverCrossing, MapId::MountainPass,
        MapId::IslandChain, MapId::SoleHarbor, MapId::PointStormy, MapId::ToilFerry] {
        if only_map.as_ref().is_some_and(|name| *name != format!("{id:?}")) { continue; }
        for fog in [false, true] {
            if only_fog.is_some_and(|f| f != fog) { continue; }
            cases += 1;
            let mut app = match_app(id, &[CommanderId::Dusty, CommanderId::Dusty], fog);
            app.insert_resource(crate::game::combat::CombatLuck::seeded(seed));
            app.world_mut().resource_mut::<BattleConfig>().day_limit = Some(60);
            let mut previous: HashMap<Entity, i32> = HashMap::new();
            let mut last_combat_day = 0;
            let mut losses = 0;
            let mut peak_units = 0;
            let mut loads = bevy::ecs::message::MessageCursor::<LoadEvent>::default();
            let mut unloads = bevy::ecs::message::MessageCursor::<UnloadEvent>::default();
            let (mut boardings, mut landings) = (0, 0);
            let mut slowest_update = Duration::ZERO;
            let mut recorded = (0, Faction::Western);
            let mut orders = Vec::new();
            for _ in 0..120000 {
                let turn = app.world().resource::<TurnState>();
                let stamp = (turn.turn_number, turn.current_faction);
                if evidence.is_some() && stamp != recorded {
                    if let Some(dir) = &evidence {
                        let path = dir.join(format!("{id:?}-fog-{fog}-day-{}-{:?}.json", stamp.0, stamp.1));
                        std::fs::write(path, serde_json::to_string(&audit_snapshot(&mut app)).unwrap()).unwrap();
                    }
                    recorded = stamp;
                }
                let order = if evidence.is_some() && app.world().resource::<AiState>().phase == AiTurnPhase::ExecutingActions {
                    let plan = app.world().resource::<AiTurnPlan>();
                    plan.actions.get(plan.current_index).map(|order| {
                        serde_json::json!({"day":stamp.0,"faction":stamp.1,"entity":order.unit.to_bits(),
                            "kind":app.world().get::<Unit>(order.unit).map(|u| u.unit_type),
                            "from":app.world().get::<GridPosition>(order.unit).map(|p| (p.x,p.y)),
                            "order":format!("{:?}",order.action),"priority":order.priority})
                    })
                } else { None };
                app.world_mut().resource_mut::<Time>().advance_by(Duration::from_millis(250));
                let started = std::time::Instant::now();
                app.update();
                if let Some(order) = order {
                    if app.world().resource::<AiState>().phase == AiTurnPhase::WaitingForAnimation { orders.push(order); }
                }
                slowest_update = slowest_update.max(started.elapsed());
                let boarded: HashSet<_> = loads.read(app.world().resource::<Messages<LoadEvent>>()).map(|e| e.passenger).collect();
                boardings += boarded.len();
                landings += unloads.read(app.world().resource::<Messages<UnloadEvent>>()).count();
                let day = app.world().resource::<TurnState>().turn_number;
                let mut current = HashMap::new();
                let mut occupied = HashSet::new();
                for (entity, pos, unit) in app.world_mut().query::<(Entity, &GridPosition, &Unit)>().iter(app.world()) {
                    assert!(occupied.insert((pos.x, pos.y)), "overlap on {id:?} day {day}");
                    assert!(unit.hp > 0 && unit.hp <= 100, "invalid HP on {id:?} day {day}");
                    if previous.get(&entity).is_some_and(|hp| unit.hp < *hp) { last_combat_day = day; }
                    current.insert(entity, unit.hp);
                }
                losses += previous.keys().filter(|entity| !current.contains_key(entity) && !boarded.contains(entity)).count();
                peak_units = peak_units.max(current.len());
                previous = current;
                if app.world().resource::<GameResult>().game_over { break; }
            }
            if let Some(dir) = &evidence {
                std::fs::write(dir.join(format!("{id:?}-fog-{fog}-orders.json")), serde_json::to_string(&orders).unwrap()).unwrap();
                std::fs::write(dir.join(format!("{id:?}-fog-{fog}-final.json")), serde_json::to_string(&audit_snapshot(&mut app)).unwrap()).unwrap();
            }
            let result = app.world().resource::<GameResult>();
            if let Some(dir) = &evidence {
                let summary = serde_json::json!({"seed":seed,"map":format!("{id:?}"),"fog":fog,
                    "day":app.world().resource::<TurnState>().turn_number,"winner":result.winner,
                    "reason":format!("{:?}",result.victory_type),"last_combat_day":last_combat_day,"losses":losses,
                    "peak_units":peak_units,"boardings":boardings,"landings":landings});
                std::fs::write(dir.join(format!("{id:?}-fog-{fog}-summary.json")), serde_json::to_string_pretty(&summary).unwrap()).unwrap();
            }
            assert!(result.game_over, "long match stopped progressing on {id:?}, fog={fog}");
            eprintln!("LONG seed={seed} {:?} fog={} day={} winner={:?} reason={:?} last_combat={} losses={} peak_units={} boardings={} landings={} slowest_update_ms={:.1}",
                id, fog, app.world().resource::<TurnState>().turn_number, result.winner,
                result.victory_type, last_combat_day, losses, peak_units, boardings, landings, slowest_update.as_secs_f64() * 1000.0);
        }
    }
    assert!(cases > 0, "PAW_AUDIT_MAP did not match any audit map");
}

fn audit_snapshot(app: &mut App) -> serde_json::Value {
    let world = app.world_mut();
    let units: Vec<_> = world.query::<(Entity, &GridPosition, &FactionMember, &Unit)>().iter(world)
        .map(|(e,p,f,u)| serde_json::json!({"entity":e.to_bits(),"kind":u.unit_type,"pos":[p.x,p.y],"faction":f.faction,
            "hp":u.hp,"ammo":u.ammo,"stamina":u.stamina,"cargo":u.cargo.iter().map(|c|
                serde_json::json!({"kind":c.unit_type,"hp":c.hp,"ammo":c.ammo,"stamina":c.stamina})).collect::<Vec<_>>()})).collect();
    let properties: Vec<_> = world.query::<&Tile>().iter(world).filter(|t| world.resource::<GameData>().terrain_capture_points(t.terrain)>0)
        .map(|t| serde_json::json!({"pos":[t.position.x,t.position.y],"terrain":t.terrain,"owner":t.owner,"capture":t.capture_progress})).collect();
    serde_json::json!({"units":units,"properties":properties,"terrain":world.resource::<GameMap>().tiles})
}
