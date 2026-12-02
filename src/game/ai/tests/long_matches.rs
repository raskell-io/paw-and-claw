use super::*;

/// Longer flow audit with the same commander on both sides. Live combat luck
/// remains enabled, so these outcomes are observations, not seeded win rates.
#[test]
#[ignore = "long land/naval matches; run explicitly for Skirmish reviews"]
fn skirmish_long_match_audit() {
    for id in [MapId::SpannIsland, MapId::TwinBases, MapId::RiverCrossing, MapId::MountainPass,
        MapId::IslandChain, MapId::SoleHarbor, MapId::PointStormy, MapId::ToilFerry] {
        for fog in [false, true] {
            let mut app = match_app(id, &[CommanderId::Dusty, CommanderId::Dusty], fog);
            app.world_mut().resource_mut::<BattleConfig>().day_limit = Some(60);
            let mut previous: HashMap<Entity, i32> = HashMap::new();
            let mut last_combat_day = 0;
            let mut losses = 0;
            let mut peak_units = 0;
            let mut loads = bevy::ecs::message::MessageCursor::<LoadEvent>::default();
            let mut unloads = bevy::ecs::message::MessageCursor::<UnloadEvent>::default();
            let (mut boardings, mut landings) = (0, 0);
            let mut slowest_update = Duration::ZERO;
            for _ in 0..120000 {
                app.world_mut().resource_mut::<Time>().advance_by(Duration::from_millis(250));
                let started = std::time::Instant::now();
                app.update();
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
            let result = app.world().resource::<GameResult>();
            assert!(result.game_over, "long match stopped progressing on {id:?}, fog={fog}");
            eprintln!("LONG {:?} fog={} day={} winner={:?} reason={:?} last_combat={} losses={} peak_units={} boardings={} landings={} slowest_update_ms={:.1}",
                id, fog, app.world().resource::<TurnState>().turn_number, result.winner,
                result.victory_type, last_combat_day, losses, peak_units, boardings, landings, slowest_update.as_secs_f64() * 1000.0);
        }
    }
}
