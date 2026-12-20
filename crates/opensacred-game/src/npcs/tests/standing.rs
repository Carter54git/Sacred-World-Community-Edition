//! Tests of how an NPC stands again (`stance`).

use bevy::animation::transition::advance_transitions;
use bevy::ecs::system::RunSystemOnce;

use super::*;

/// The weight of the idle 0.1 s after an NPC walking stands, its walk stopped by a far shot
/// ([`Halted`]) or not, and whether it is still marked so.
fn idle_after_a_tenth(halted: bool) -> (Option<f32>, bool) {
    let node = AnimationNodeIndex::new;
    let (idle, walk) = (node(0), node(1));
    let mut world = bevy::ecs::world::World::new();
    world.insert_resource(Time::<()>::default());
    world.insert_resource(crowd::Nearest::default());
    world.insert_resource(hero::GameSpeed::default());
    let mut player = AnimationPlayer::default();
    let mut transitions = AnimationTransitions::new();
    transitions.play(&mut player, walk, Duration::ZERO).repeat();
    let player = world.spawn((player, transitions)).id();
    let clips = Clips {
        graph: Handle::default(),
        idle,
        walk: Some(walk),
        run: None,
        fly: None,
        stance: None,
        idle_again: node(2),
        stance_again: None,
        talk: None,
        fun: [None; 4],
        attacks: Vec::new(),
        dying: Vec::new(),
        scripted: HashMap::new(),
        layered: None,
    };
    let npc = world
        .spawn(Npc {
            gltf: Handle::default(),
            model: String::new(),
            names: ClipNames::default(),
            graph: Some(clips),
            player: Some(player),
            hands_empty: true,
            instrument: None,
            hits: Hits {
                class: 0,
                share: 1.0,
            },
            pace: 1.0,
            stilled: None,
        })
        .id();
    if halted {
        world.entity_mut(npc).insert(Halted);
    }
    world.run_system_once(stance).ok();
    world
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(100));
    world.run_system_once(advance_transitions).ok();
    let weight = world
        .get::<AnimationPlayer>(player)
        .and_then(|player| player.animation(idle))
        .map(ActiveAnimation::weight);
    (weight, world.get::<Halted>(npc).is_some())
}

#[test]
fn a_walk_a_far_shot_stopped_blends_into_standing_over_the_stops_blend() {
    let near = |weight: Option<f32>, expected: f32| {
        weight.is_some_and(|weight| (weight - expected).abs() < 1e-4)
    };
    // Over 0.15 s as any stand, over 0.2 s where a far shot stopped the walk.
    let (weight, _) = idle_after_a_tenth(false);
    assert!(near(weight, 0.1 / 0.15), "{weight:?}");
    let (weight, kept) = idle_after_a_tenth(true);
    assert!(near(weight, 0.1 / 0.2), "{weight:?}");
    assert!(!kept);
}

#[test]
fn a_knocked_creature_takes_its_standing_clip_at_once_and_keeps_one_in_play() {
    // docs/re/arts.md, "The kicks" (#5370): the stop lays the standing slot with no blend
    // (`0x54E778`), and the standing action is refused while the knock holds (`0x5448CA`).
    use bevy::time::TimeUpdateStrategy;
    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        bevy::animation::AnimationPlugin,
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        50,
    )))
    .insert_resource(hero::GameSpeed(1.0))
    .init_resource::<crate::crowd::Nearest>()
    .add_systems(Update, stance);
    // No foe near: an NPC standing so stands idle.
    app.world_mut()
        .resource_mut::<crate::crowd::Nearest>()
        .distance = 10_000.0;
    let mut long = AnimationClip::default();
    long.set_duration(10.0);
    let clip = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(long);
    let mut graph = AnimationGraph::new();
    let root = graph.root;
    let [idle, stance_node, art, idle_again, stance_again] =
        [(); 5].map(|()| graph.add_clip(clip.clone(), 1.0, root));
    let graph = app
        .world_mut()
        .resource_mut::<Assets<AnimationGraph>>()
        .add(graph);
    let creature = |app: &mut App, playing: AnimationNodeIndex| {
        let mut player = AnimationPlayer::default();
        let mut transitions = AnimationTransitions::new();
        transitions
            .play(&mut player, playing, Duration::ZERO)
            .repeat();
        let player = app
            .world_mut()
            .spawn((player, transitions, AnimationGraphHandle(graph.clone())))
            .id();
        let clips = Clips {
            graph: graph.clone(),
            idle,
            walk: None,
            run: None,
            fly: None,
            stance: Some(stance_node),
            idle_again,
            stance_again: Some(stance_again),
            talk: None,
            fun: [None; 4],
            attacks: Vec::new(),
            dying: Vec::new(),
            scripted: HashMap::new(),
            layered: None,
        };
        let npc = Npc {
            gltf: Handle::default(),
            model: String::new(),
            names: ClipNames::default(),
            graph: Some(clips),
            player: Some(player),
            hands_empty: true,
            instrument: None,
            hits: Hits {
                class: 0,
                share: 1.0,
            },
            pace: 1.0,
            stilled: None,
        };
        let knock = crate::making::Knocked {
            by: player,
            left: 200.0,
            held: 0.0,
            throw: None,
            unheld: false,
        };
        (app.world_mut().spawn((npc, knock)).id(), player)
    };
    // Its art's clip in play, ended by the stop: its standing clip at once, the art's gone in the
    // frame; in its fight stance, kept, though no foe is near.
    let (_, struck) = creature(&mut app, art);
    let (_, standing) = creature(&mut app, stance_node);
    app.update();
    app.update();
    let playing = |app: &App, entity, node| {
        app.world()
            .get::<AnimationPlayer>(entity)
            .is_some_and(|player| player.animation(node).is_some())
    };
    let main = |app: &App, entity| {
        app.world()
            .get::<AnimationTransitions>(entity)
            .and_then(AnimationTransitions::get_main_animation)
    };
    assert_eq!(main(&app, struck), Some(idle));
    assert!(!playing(&app, struck, art));
    assert_eq!(main(&app, standing), Some(stance_node));
}

#[test]
fn a_held_creatures_walk_stands_till_its_first_step_and_one_underway_walks_on() {
    // docs/re/ai.md, "A held creature": held, its moving action takes no step (`0x4F479E`), so a
    // walk ordered in the hold waits standing in its sub-state 0 until the timer fires, and one
    // that had stepped stays in its walk, the sub-state 1.
    let node = AnimationNodeIndex::new;
    let (idle, walk_clip) = (node(0), node(1));
    let mut world = bevy::ecs::world::World::new();
    world.insert_resource(Time::<()>::default());
    world.insert_resource(crowd::Nearest::default());
    world.insert_resource(hero::GameSpeed::default());
    let mut player = AnimationPlayer::default();
    let mut transitions = AnimationTransitions::new();
    transitions.play(&mut player, idle, Duration::ZERO).repeat();
    let player = world.spawn((player, transitions)).id();
    let clips = Clips {
        graph: Handle::default(),
        idle,
        walk: Some(walk_clip),
        run: None,
        fly: None,
        stance: None,
        idle_again: node(2),
        stance_again: None,
        talk: None,
        fun: [None; 4],
        attacks: Vec::new(),
        dying: Vec::new(),
        scripted: HashMap::new(),
        layered: None,
    };
    let mut mind = crate::ai::Mind::new(Vec3::ZERO, 0, (true, false), None, [70.0, 180.0], (76, 8));
    mind.held_at_least(3.0);
    assert!(mind.held());
    let npc = world
        .spawn((
            Npc {
                gltf: Handle::default(),
                model: String::new(),
                names: ClipNames::default(),
                graph: Some(clips),
                player: Some(player),
                hands_empty: true,
                instrument: None,
                hits: Hits {
                    class: 0,
                    share: 1.0,
                },
                pace: 1.0,
                stilled: None,
            },
            Walk::to(Vec3::new(500.0, 0.0, 0.0), None, 70.0),
            mind,
        ))
        .id();
    let main = |world: &bevy::ecs::world::World| {
        world
            .get::<AnimationTransitions>(player)
            .and_then(AnimationTransitions::get_main_animation)
    };
    // Ordered in the hold, it stands.
    world.run_system_once(stance).ok();
    assert_eq!(main(&world), Some(idle));
    // Its first step, once the hold has ended, takes its walk's clip, which a hold coming then
    // leaves in play.
    let Some(mut walk) = world.get_mut::<Walk>(npc) else {
        panic!("the goblin has no walk");
    };
    walk.moved = true;
    world.run_system_once(stance).ok();
    assert_eq!(main(&world), Some(walk_clip));
}
