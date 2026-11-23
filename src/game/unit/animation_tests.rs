use super::*;
use std::time::Duration;

fn tick(app: &mut App, seconds: f32) {
    app.world_mut().resource_mut::<Time>().advance_by(Duration::from_secs_f32(seconds));
    app.update();
}

#[test]
fn walking_swaps_textures_and_restarts_without_disturbing_idle_or_team_tint() {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<super::super::MovementHighlights>()
        .init_resource::<Assets<StandardMaterial>>()
        .add_systems(Update, animate_unit_sprites);
    let mut images = Assets::<Image>::default();
    let idle = images.add(Image::default());
    let walk = images.add(Image::default());
    let tint = Color::srgb(0.5, 0.5, 0.5);
    let material = app.world_mut().resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial {
        base_color: tint,
        base_color_texture: Some(idle.clone()),
        uv_transform: frame_uv(0, 2),
        ..default()
    });
    let entity = app.world_mut().spawn((
        Unit::new(UnitType::Scout, &GameData::load_defaults()),
        UnitVisuals { base_color: Color::WHITE, material_handle: material.clone() },
        SpriteFrames { count: 2, shown: 0, idle: idle.clone(), walk: Some((walk.clone(), 8)),
            directional_walk: default(), canvas_scale: 1.0, direction: None, walking: false, walk_elapsed: 0.0 },
    )).id();
    // Selecting a unit must not make it start walking in place.
    app.world_mut().resource_mut::<super::super::MovementHighlights>().selected_unit = Some(entity);
    tick(&mut app, 0.25);
    assert_eq!(app.world().resource::<Assets<StandardMaterial>>().get(&material).unwrap().base_color_texture, Some(idle.clone()));

    for _ in 0..2 {
        app.world_mut().entity_mut(entity).insert(UnitAnimation::from_path(vec![Vec3::ZERO, Vec3::X]));
        tick(&mut app, 0.25);
        let mat = app.world().resource::<Assets<StandardMaterial>>().get(&material).unwrap();
        assert_eq!(mat.base_color_texture, Some(walk.clone()));
        assert_eq!(mat.uv_transform, frame_uv(0, 8));
        tick(&mut app, 0.125);
        assert_eq!(app.world().resource::<Assets<StandardMaterial>>().get(&material).unwrap().uv_transform, frame_uv(1, 8));
        app.world_mut().entity_mut(entity).remove::<UnitAnimation>();
        tick(&mut app, 0.125);
        let mat = app.world().resource::<Assets<StandardMaterial>>().get(&material).unwrap();
        assert_eq!(mat.base_color_texture, Some(idle.clone()));
        assert_eq!(mat.base_color, tint);
        assert!(!app.world().get::<SpriteFrames>(entity).unwrap().walking);
    }

    // A roster with no authored walk keeps its existing two-frame animation.
    app.world_mut().get_mut::<SpriteFrames>(entity).unwrap().walk = None;
    app.world_mut().entity_mut(entity).insert(UnitAnimation::from_path(vec![Vec3::ZERO, Vec3::X]));
    tick(&mut app, 0.125);
    let mat = app.world().resource::<Assets<StandardMaterial>>().get(&material).unwrap();
    assert_eq!(mat.base_color_texture, Some(idle));
    assert_eq!(mat.uv_transform.matrix2.x_axis.x, 0.5);
}

#[test]
fn every_corner_changes_the_view_without_restarting_the_stride_or_mirroring_the_enemy() {
    let mut app = App::new();
    app.init_resource::<Time>().init_resource::<super::super::MovementHighlights>()
        .init_resource::<Assets<StandardMaterial>>()
        .insert_resource(super::super::BattleConfig::new(Faction::Western, Faction::Northern))
        .add_systems(Update, (animate_unit_movement, orient_unit_sprites, animate_unit_sprites).chain());
    let mut images = Assets::<Image>::default();
    let idle = images.add(Image::default());
    let directional = WalkDirection::ALL.map(|_| images.add(Image::default()));
    let material = app.world_mut().resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial::default());
    let unit = app.world_mut().spawn((UnitSprite, Transform::default(),
        super::super::FactionMember { faction: Faction::Northern },
        Unit::new(UnitType::Scout, &GameData::load_defaults()),
        UnitVisuals { base_color: Color::WHITE, material_handle: material.clone() },
        SpriteFrames { count: 2, shown: 0, idle: idle.clone(), walk: None,
            directional_walk: directional.clone().map(|h| Some((h, 8, 44.0 / 32.0))), canvas_scale: 1.0, direction: None,
            walking: false, walk_elapsed: 0.0 },
        UnitAnimation::from_path(vec![Vec3::ZERO, Vec3::X, Vec3::X + Vec3::Z, Vec3::Z, Vec3::ZERO]),
    )).id();
    app.world_mut().get_mut::<UnitAnimation>(unit).unwrap().speed = 1.0;
    app.world_mut().entity_mut(unit).insert(AutoExhaust);
    for (i, direction) in [WalkDirection::East, WalkDirection::South, WalkDirection::West, WalkDirection::North].into_iter().enumerate() {
        // Cross tile boundaries through the real movement system. The extra
        // eighth-second advances the gait one frame past a complete cycle.
        tick(&mut app, if i == 0 { 0.0 } else { 1.125 });
        let mat = app.world().resource::<Assets<StandardMaterial>>().get(&material).unwrap();
        assert_eq!(mat.base_color_texture, Some(directional[direction.index()].clone()));
        assert_eq!(mat.uv_transform, frame_uv(i as u32, 8), "keep the gait across corners");
        assert_eq!(app.world().get::<Transform>(unit).unwrap().scale.x, 1.0, "authored views must not be mirrored");
        assert_eq!(app.world().get::<SpriteFrames>(unit).unwrap().canvas_scale, 44.0 / 32.0);
    }
    tick(&mut app, 0.625);
    assert!(app.world().get::<UnitAnimation>(unit).is_none());
    assert!(app.world().get::<Unit>(unit).unwrap().exhausted);
    assert_eq!(app.world().get::<Transform>(unit).unwrap().translation, Vec3::ZERO);
    assert_eq!(app.world().get::<Transform>(unit).unwrap().scale.x, -1.0);
    assert_eq!(app.world().get::<SpriteFrames>(unit).unwrap().canvas_scale, 1.0);
    assert_eq!(app.world().resource::<Assets<StandardMaterial>>().get(&material).unwrap().base_color_texture, Some(idle));
}
