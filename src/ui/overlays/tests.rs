use super::*;
use bevy::ecs::system::RunSystemOnce;
use crate::game::{
    Commanders, Faction, GridPosition, Tile, Terrain,
    TurnPlugin, UnitDefeated, UnitType,
};

#[test]
fn a_finished_battle_cannot_win_again_during_setup_or_in_the_next_mission() {
    for victory in [VictoryType::Elimination, VictoryType::HQCapture] {
        let data = GameData::load_defaults();
        let scout = Unit::new(UnitType::Scout, &data);
        let mut app = App::new();
        app.insert_resource(data)
            .init_resource::<Commanders>()
            .init_resource::<Time>()
            .init_resource::<FogOfWar>()
            .init_resource::<Dialogue>()
            .init_resource::<GridCursor>()
            .init_resource::<MovementHighlights>()
            .init_resource::<BattleScene>()
            .add_message::<UnitDefeated>()
            .add_plugins(TurnPlugin)
            .insert_resource(BattleConfig::new(Faction::Western, Faction::Nether));
        let mut enemy = Entity::PLACEHOLDER;
        let mut enemy_hq = Entity::PLACEHOLDER;
        for (x, faction) in [(0, Faction::Western), (3, Faction::Nether)] {
            let unit = app.world_mut().spawn((scout.clone(), FactionMember { faction }, GridPosition::new(x, 1))).id();
            let hq = app.world_mut().spawn(Tile {
                terrain: Terrain::Base, position: IVec2::new(x, 0), owner: Some(faction),
                capture_progress: 0, capturing_faction: None,
            }).id();
            if faction == Faction::Nether {
                enemy = unit;
                enemy_hq = hq;
            }
        }
        app.update();
        assert!(!app.world().resource::<GameResult>().game_over);

        // Exercise the real victory system, which marks the losing army defeated.
        if victory == VictoryType::Elimination {
            app.world_mut().despawn(enemy);
        } else {
            app.world_mut().get_mut::<Tile>(enemy_hq).unwrap().owner = Some(Faction::Western);
        }
        app.update();
        let result = app.world().resource::<GameResult>();
        assert!(result.game_over);
        assert_eq!((result.winner, result.victory_type), (Some(Faction::Western), victory));
        assert!(app.world().resource::<BattleConfig>().army(Faction::Nether).unwrap().defeated);

        // A hot-seat cover must not refer to an army after the roster is cleared.
        app.world_mut().resource_mut::<HandOver>().faction = Some(Faction::Western);
        app.world_mut().resource_mut::<TurnBanner>().faction = Some(Faction::Western);
        app.world_mut().run_system_once(|mut commands: Commands, entities: Query<Entity, With<BattleEntity>>| {
            reset_battle(&mut commands, &entities, false, true);
        }).unwrap();
        // There can be several Update frames between the result screen and setup.
        for _ in 0..3 {
            app.update();
            let result = app.world().resource::<GameResult>();
            assert!(!result.game_over, "{victory:?}: the old result returned during setup");
            assert_eq!(result.winner, None);
        }
        assert_eq!(app.world_mut().query_filtered::<Entity, With<BattleEntity>>().iter(app.world()).count(), 0);
        assert!(app.world().resource::<HandOver>().faction.is_none());
        assert!(!app.world().resource::<TurnBanner>().playing());

        app.insert_resource(BattleConfig::new(Faction::Western, Faction::Nether));
        for (x, faction) in [(0, Faction::Western), (3, Faction::Nether)] {
            app.world_mut().spawn((scout.clone(), FactionMember { faction }, GridPosition::new(x, 1)));
        }
        app.update();
        let result = app.world().resource::<GameResult>();
        assert!(!result.game_over, "{victory:?}: the new mission must start without a winner");
        assert_eq!(result.fielded.len(), 2);
        assert!(result.had_hq.is_empty(), "the previous map's HQ history must be forgotten");
        assert_eq!(app.world().resource::<BattleConfig>().alive().count(), 2);
    }
}
