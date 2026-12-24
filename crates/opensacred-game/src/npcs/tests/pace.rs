//! Tests of NPC pace, horse-class pace, effect 15 time factor, dismount speed restoration, and
//! `arms::rearm` effect preservation (`repace`, `refit`, `dismount_ridden`, `rearm`).

use super::*;

#[test]
fn effect_15_time_factor_scales_npc_walk_clip_once_not_squared() {
    use bevy::time::TimeUpdateStrategy;
    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        bevy::animation::AnimationPlugin,
        crate::npc_time::NpcTimePlugin,
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        100,
    )))
    .init_resource::<crowd::Nearest>()
    .insert_resource(hero::GameSpeed(1.25))
    .add_systems(Update, stance);

    let mut clip = AnimationClip::default();
    clip.set_duration(100.0);
    let clip = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(clip);
    let mut graph = AnimationGraph::new();
    let idle = graph.add_clip(clip.clone(), 1.0, graph.root);
    let walk = graph.add_clip(clip, 1.0, graph.root);
    let graph_handle = app
        .world_mut()
        .resource_mut::<Assets<AnimationGraph>>()
        .add(graph);
    let mut player = AnimationPlayer::default();
    let mut transitions = AnimationTransitions::new();
    transitions.play(&mut player, idle, Duration::ZERO).repeat();
    let player_entity = app
        .world_mut()
        .spawn((
            player,
            transitions,
            AnimationGraphHandle(graph_handle.clone()),
        ))
        .id();

    let clips = Clips {
        graph: graph_handle,
        idle,
        walk: Some(walk),
        run: None,
        fly: None,
        stance: None,
        idle_again: idle,
        stance_again: None,
        talk: None,
        fun: [None; 4],
        attacks: Vec::new(),
        dying: Vec::new(),
        scripted: HashMap::new(),
        layered: None,
    };
    let mut mind = ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (1, 0));
    mind.fly = 90.0;
    let mut npc = Npc {
        graph: Some(clips),
        ..Npc::with_player(player_entity)
    };
    let arms = Arms {
        base: fight::Base::default(),
        plain: false,
        model: String::new(),
        holding: Vec::new(),
        worn: Vec::new(),
        mounted: false,
        horse_pace: None,
    };
    let rules = fight::Rules::default();
    let mut combat = arms.fight(1, &rules).0;
    let time_effect = Effect::new(opensacred_rules::fight::TIME, 0.5);
    refit(
        &arms,
        1,
        &rules,
        &[time_effect],
        (&mut mind, &mut combat, &mut npc),
    );
    // World speeds scale by pace (1.30) * time_factor (0.5) = 0.65, while npc.pace stays 1.30.
    assert!((npc.pace() - 1.30).abs() < 1e-6);
    assert!((npc.time() - 0.5).abs() < 1e-6);
    assert!((mind.speed - 70.0 * 1.30 * 0.5).abs() < 1e-3);

    let mut effects = crate::effects::Effects::default();
    effects.add(time_effect, 60.0);
    let mut walking = Walk::to(Vec3::new(100.0, 0.0, 0.0), None, 70.0);
    walking.moved = true;
    app.world_mut().spawn((npc, mind, effects, walking));

    // Frame 1 transitions to walk; frames 2-3 measure elapsed advance over 0.1 s.
    app.update();
    app.update();
    let before = app
        .world()
        .get::<AnimationPlayer>(player_entity)
        .and_then(|p| p.animation(walk))
        .expect("walk clip playing")
        .seek_time();
    app.update();
    let after = app
        .world()
        .get::<AnimationPlayer>(player_entity)
        .and_then(|p| p.animation(walk))
        .expect("walk clip playing")
        .seek_time();
    // 1.25 * 1.30 * 0.5 = 0.8125 (0.08125 s per 0.1 s tick), NOT 1.25 * 1.30 * 0.25 = 0.40625.
    let rate = (after - before) / 0.1;
    assert!(
        (rate - 1.25 * 1.30 * 0.5).abs() < 1e-3,
        "expected clip rate 0.8125, got {rate}"
    );
}

#[test]
fn horse_spawn_and_refit_keep_balance_horse_class_pace() {
    use bevy::asset::AssetApp;
    use bevy::ecs::system::SystemState;
    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
    ))
    .init_asset::<Gltf>()
    .init_asset::<GltfNode>()
    .init_asset::<WorldAsset>()
    .init_asset::<Image>();
    let placement = Placement {
        class: HORSES_CLASS,
        horse_class: 3,
        speed: [80.0, 200.0],
        ..Placement::default()
    };
    let horses = vec![(3_u32, [160_u32, 0, 0, 0, 0, 0, 0])];
    let rules = fight::Rules::default();
    let templates = fight::Templates::default();
    let heights = Heights::default();
    let states = buildings::Buildings::default();
    let world = app.world_mut();
    let mut state = SystemState::<(Commands, Res<AssetServer>)>::new(world);
    let (mut commands, assets) = state.get_mut(world).expect("spawn state");
    let horse = spawn(
        &mut commands,
        &placement,
        &heights,
        &states,
        &assets,
        (1, &rules, &templates, &horses),
    );
    state.apply(world);

    let npc = world.get::<Npc>(horse).expect("horse npc");
    let mind = world.get::<ai::Mind>(horse).expect("horse mind");
    assert!((npc.pace() - 1.60).abs() < 1e-6);
    assert!((mind.speed - 80.0 * 1.60).abs() < 1e-3);
    assert!((mind.run - 200.0 * 1.60).abs() < 1e-3);

    // levels::refit must preserve horse-class pace (1.60) rather than resetting to 1.30.
    let arms = world.get::<Arms>(horse).expect("horse arms").clone();
    let mut mind = mind.clone();
    let mut combat = *world.get::<fight::Combat>(horse).expect("horse combat");
    let mut npc = Npc {
        pace: npc.pace(),
        time: npc.time(),
        ..Npc::with_player(Entity::PLACEHOLDER)
    };
    refit(&arms, 1, &rules, &[], (&mut mind, &mut combat, &mut npc));
    assert!((npc.pace() - 1.60).abs() < 1e-6);
    assert!((mind.speed - 80.0 * 1.60).abs() < 1e-3);
    assert!((mind.run - 200.0 * 1.60).abs() < 1e-3);
}

#[test]
fn dismount_preserves_pace_and_rearm_preserves_effect_15_time_factor() {
    // 1. dismount_ridden scales own creature speeds by npc.pace * npc.time.
    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
    ));
    let mut npcs = Npcs::bare(&[]);
    npcs.makers.speeds.insert(42, [70, 180]);
    app.insert_resource(npcs)
        .insert_resource(fight::Rules::default());
    let horse = app
        .world_mut()
        .spawn((Transform::default(), crate::riding::Horse { class: 1 }))
        .id();
    let mut rider_mind =
        ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [200.0, 400.0], (42, 0));
    rider_mind.thinks.rides = true;
    let rider = app
        .world_mut()
        .spawn((
            Transform::default(),
            rider_mind,
            Npc {
                pace: 1.30,
                time: 0.5,
                ..Npc::with_player(Entity::PLACEHOLDER)
            },
            crate::riding::Seat::Riding {
                horse,
                speeds: [100.0, 200.0],
                offset: Vec3::ZERO,
            },
        ))
        .id();
    app.world_mut()
        .entity_mut(horse)
        .insert(crate::riding::Ridden::by(rider, None));
    dismount_ridden(app.world_mut(), horse);
    let mind = app.world().get::<ai::Mind>(rider).expect("rider mind");
    assert!(!mind.thinks.rides);
    assert!((mind.thinks.speed - 70.0 * 1.30 * 0.5).abs() < 1e-3);
    assert!((mind.thinks.run - 180.0 * 1.30 * 0.5).abs() < 1e-3);

    // 2. arms::rearm applies active effects including effect 15 time_factor.
    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        bevy::world_serialization::WorldSerializationPlugin,
    ))
    .insert_resource(Npcs::bare(&[]))
    .insert_resource(fight::Rules::default())
    .add_systems(Update, rearm);

    let mut mind = ai::Mind::new(
        Vec3::ZERO,
        0,
        (false, false),
        None,
        [70.0 * 1.30, 180.0 * 1.30],
        (1, 0),
    );
    mind.fly = 90.0 * 1.30;
    let arms = Arms {
        base: fight::Base::default(),
        plain: false,
        model: String::new(),
        holding: Vec::new(),
        worn: Vec::new(),
        mounted: false,
        horse_pace: None,
    };
    let initial = arms.fight(1, &fight::Rules::default()).0;
    let mut effects = crate::effects::Effects::default();
    effects.add(Effect::new(opensacred_rules::fight::TIME, 0.5), 60.0);
    let npc_entity = app
        .world_mut()
        .spawn((
            Rearms {
                away: Vec::new(),
                takes: Vec::new(),
                wears: Vec::new(),
                disarmed: false,
            },
            arms,
            Npc {
                pace: 1.30,
                time: 1.0,
                ..Npc::with_player(Entity::PLACEHOLDER)
            },
            mind,
            initial,
            effects,
            Transform::default(),
        ))
        .id();

    app.update();
    let npc = app.world().get::<Npc>(npc_entity).expect("rearmed npc");
    let mind = app
        .world()
        .get::<ai::Mind>(npc_entity)
        .expect("rearmed mind");
    assert!((npc.pace() - 1.30).abs() < 1e-6);
    assert!((npc.time() - 0.5).abs() < 1e-6);
    assert!((mind.speed - 70.0 * 1.30 * 0.5).abs() < 1e-3);
}
