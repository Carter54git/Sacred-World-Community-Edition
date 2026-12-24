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
            time: 1.0,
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
            time: 1.0,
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
                time: 1.0,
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

#[test]
fn a_creatures_cast_acts_only_once_its_clip_has_blended_in() {
    // docs/re/arts.md, "The spells' cast" (`0x51D472`): a creature's cast waits for its clip's
    // blend (`CLIP_IN`) before inserting `ClipActs`, even once `seek_time` has passed its share.
    use bevy::asset::AssetApp;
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
    .init_asset::<Gltf>()
    .insert_resource(bare_npcs())
    .init_resource::<WorldTick>()
    .insert_resource(hero::GameSpeed(1.0))
    .init_resource::<crate::motions::Factors>()
    .add_message::<ArtHit>()
    .add_systems(Update, script_clips);
    let mut clip_asset = AnimationClip::default();
    clip_asset.set_duration(1.0);
    let handle = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(clip_asset);
    let mut graph = AnimationGraph::new();
    let node = graph.add_clip(handle.clone(), 1.0, graph.root);
    let graph = app
        .world_mut()
        .resource_mut::<Assets<AnimationGraph>>()
        .add(graph);
    let mut anim_player = AnimationPlayer::default();
    let mut transitions = AnimationTransitions::new();
    transitions
        .play(&mut anim_player, node, Duration::ZERO)
        .set_speed(1.0);
    let player = app
        .world_mut()
        .spawn((anim_player, transitions, AnimationGraphHandle(graph)))
        .id();
    let mut script_clip = ScriptClip::casting(155, 0.05);
    script_clip.playing = Some((node, handle));
    let creature = app
        .world_mut()
        .spawn((
            Npc {
                gltf: Handle::default(),
                model: String::new(),
                names: ClipNames::default(),
                graph: None,
                player: Some(player),
                hands_empty: true,
                instrument: None,
                hits: Hits {
                    class: 0,
                    share: 1.0,
                },
                pace: 1.0,
                time: 1.0,
                stilled: None,
            },
            script_clip,
        ))
        .id();
    // 0.1 s elapsed (3 updates at 50 ms; first update has dt = 0): seek_time = 0.1 >= 0.05, but
    // elapsed = 0.1 < CLIP_IN (0.25 s), so no ClipActs yet.
    for _ in 0..3 {
        app.update();
    }
    assert!(
        !app.world().entity(creature).contains::<ClipActs>(),
        "before CLIP_IN elapsed"
    );
    // 4 more updates (+0.2 s -> elapsed = 0.3 >= CLIP_IN): ClipActs inserted.
    for _ in 0..4 {
        app.update();
    }
    assert!(
        app.world().entity(creature).contains::<ClipActs>(),
        "once CLIP_IN elapsed"
    );
}

#[test]
fn a_dormant_creature_woken_by_setnpcstate_bit_0_is_awake_at_once() {
    // docs/re/ai.md, "Dormant and awake" (#5504): `SetNPCState` writing bit 0 calls `sdk_WAKE`
    // (`0x59F5AC`–`0x59F5CF`), waking a dormant creature (`Mind::awake`) and setting its timer
    // count to its period alongside inserting `Woken`.
    use opensacred_data::netscript::{Body, Operand, Record, Value};
    let streamer = Streamer::empty(std::sync::Arc::new(crate::sectors::Shared {
        assets: std::path::PathBuf::new(),
        world: opensacred_data::world::World {
            sectors: Vec::new(),
            sheets: Vec::new(),
            atlases: Vec::new(),
            assembled_from: Vec::new(),
        },
        sprites: opensacred_data::world::Sprites {
            sprites: Vec::new(),
        },
        tables: crate::tables::Tables::new(&std::path::PathBuf::new()),
        shadows: None,
    }));
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .insert_resource(bare_npcs())
        .init_resource::<Heights>()
        .insert_resource(streamer)
        .init_resource::<AreaChanges>()
        .init_resource::<Morphs>()
        .init_resource::<ScriptAttacks>()
        .init_resource::<crate::creature_casts::PendingCasts>()
        .init_resource::<fight::Experience>()
        .add_message::<crate::scripts::ScriptLine>()
        .add_message::<crate::pickup::Taken>()
        .add_systems(Update, script_records);
    let mind = ai::Mind::new(
        Vec3::ZERO,
        0x0,
        (false, false),
        None,
        [70.0, 180.0],
        (76, 2),
    );
    assert!(!mind.awake());
    let goblin = app
        .world_mut()
        .spawn((ScriptName("wake_target".into()), Transform::default(), mind))
        .id();
    app.world_mut()
        .insert_resource(crate::scripts::WorldRecords(vec![Record {
            kind: SET_NPC_STATE,
            body: Body::Operands(vec![
                Operand {
                    tag: 0x01,
                    value: Value::Str("wake_target".into()),
                },
                Operand {
                    tag: 0x12,
                    value: Value::Marker,
                },
            ]),
        }]));
    app.update();
    assert!(app.world().get::<ai::Mind>(goblin).unwrap().awake());
    assert!(app.world().get::<ai::Woken>(goblin).is_some());
}

#[test]
fn set_npc_state_0x45_and_0x80_leaves_lies_on_and_talk_clear_on_living_and_placement() {
    use opensacred_data::netscript::{Body, Operand, Record, Value};
    use opensacred_rules::undead::LIES_ON;
    let op = |tag, value| Operand { tag, value };
    let ops = [
        op(0x01, Value::Str("valor".into())),
        op(0x45, Value::Marker),
        op(0x80, Value::Marker),
    ];
    let state = State::of(&ops, &[]);
    let mut placement = Placement {
        creature: (727, 0, LIES_ON),
        dialogue: true,
        talk: Some("Dlg".into()),
        ..Placement::default()
    };
    state.restate_placement(&mut placement);
    assert_eq!(placement.creature.2 & LIES_ON, 0);
    assert!(!placement.dialogue);
    assert_eq!(placement.talk, None);

    let streamer = Streamer::empty(std::sync::Arc::new(crate::sectors::Shared {
        assets: std::path::PathBuf::new(),
        world: opensacred_data::world::World {
            sectors: Vec::new(),
            sheets: Vec::new(),
            atlases: Vec::new(),
            assembled_from: Vec::new(),
        },
        sprites: opensacred_data::world::Sprites {
            sprites: Vec::new(),
        },
        tables: crate::tables::Tables::new(&std::path::PathBuf::new()),
        shadows: None,
    }));
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .insert_resource(bare_npcs())
        .init_resource::<Heights>()
        .insert_resource(streamer)
        .init_resource::<AreaChanges>()
        .init_resource::<Morphs>()
        .init_resource::<ScriptAttacks>()
        .init_resource::<crate::creature_casts::PendingCasts>()
        .init_resource::<fight::Experience>()
        .add_message::<crate::scripts::ScriptLine>()
        .add_message::<crate::pickup::Taken>()
        .add_systems(Update, script_records);
    let mut mind = ai::Mind::new(
        Vec3::ZERO,
        LIES_ON,
        (false, false),
        None,
        [70.0, 180.0],
        (727, 2),
    );
    mind.dialogue = true;
    let valor = app
        .world_mut()
        .spawn((
            ScriptName("valor".into()),
            Transform::default(),
            mind,
            Talk("Dlg".into()),
        ))
        .id();
    app.world_mut()
        .insert_resource(crate::scripts::WorldRecords(vec![Record {
            kind: SET_NPC_STATE,
            body: Body::Operands(ops.to_vec()),
        }]));
    app.update();
    let mind = app.world().get::<ai::Mind>(valor).unwrap();
    assert_eq!(mind.flags & LIES_ON, 0);
    assert!(!mind.dialogue);
    assert!(app.world().get::<Talk>(valor).is_none());
}

#[test]
fn dead_shaddar_keeps_dies_on_unqueued_play_anim_and_leaps_across_multi_loop_span() {
    use bevy::asset::AssetApp;
    use bevy::time::TimeUpdateStrategy;
    use opensacred_data::netscript::{Body, Operand, Record, Value};

    // Part (a): dead Shaddar receiving unqueued `PlayAnim 163` (`0x108`) keeps `Dies` (does not
    // re-enter combat via `lift()`) while taking `ScriptClip` of slot 163.
    let streamer = Streamer::empty(std::sync::Arc::new(crate::sectors::Shared {
        assets: std::path::PathBuf::new(),
        world: opensacred_data::world::World {
            sectors: Vec::new(),
            sheets: Vec::new(),
            atlases: Vec::new(),
            assembled_from: Vec::new(),
        },
        sprites: opensacred_data::world::Sprites {
            sprites: Vec::new(),
        },
        tables: crate::tables::Tables::new(&std::path::PathBuf::new()),
        shadows: None,
    }));
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .insert_resource(bare_npcs())
        .init_resource::<Heights>()
        .insert_resource(streamer)
        .init_resource::<AreaChanges>()
        .init_resource::<Morphs>()
        .init_resource::<ScriptAttacks>()
        .init_resource::<crate::creature_casts::PendingCasts>()
        .init_resource::<fight::Experience>()
        .add_message::<crate::scripts::ScriptLine>()
        .add_message::<crate::pickup::Taken>()
        .add_systems(Update, script_records);
    let mind = ai::Mind::new(
        Vec3::ZERO,
        0x1,
        (false, false),
        None,
        [70.0, 180.0],
        (SHADDAR, 2),
    );
    let shaddar = app
        .world_mut()
        .spawn((
            ScriptName("shaddar".into()),
            Transform::default(),
            Dies::default(),
            Corpse {
                creature: SHADDAR,
                class: 2,
                dialogue: false,
                level: None,
                hostile: true,
                flags: 0,
                spell: 0,
            },
            Stashed {
                mind,
                way: crowd::InTheWay::of(0, 0, None),
                lain: 0.0,
            },
        ))
        .id();
    app.world_mut()
        .insert_resource(crate::scripts::WorldRecords(vec![Record {
            kind: PLAY_ANIM,
            body: Body::Operands(vec![
                Operand {
                    tag: 0x01,
                    value: Value::Str("shaddar".into()),
                },
                Operand {
                    tag: 0x0B,
                    value: Value::I32(i32::from(opensacred_rules::shaddar::HELD_SLOT)),
                },
                Operand {
                    tag: 0x0B,
                    value: Value::I32(2),
                },
            ]),
        }]));
    app.update();
    assert!(app.world().get::<Dies>(shaddar).is_some());
    assert!(app.world().get::<ai::Mind>(shaddar).is_none());
    let played = app.world().get::<ScriptClip>(shaddar).unwrap();
    assert_eq!(played.slot, opensacred_rules::shaddar::HELD_SLOT);
    assert_eq!(played.loops, 2);

    // Part (b): `script_clips` on dead Shaddar (`Dies` + `Corpse`) with `loops = 2`, `length = 4.0`
    // (total span = 8.0) leaps at blend completion (< 0.25 s when unblended) to `span / 2.0 = 4.0`
    // (`seek_time = 0.0`, `held_shift = 4.0`), plays across the 0.35..=0.85 window without leaping,
    // and leaps back to 4.0 once `left < 0.35` (`pos > 5.2`).
    let mut anim_app = App::new();
    anim_app
        .add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            bevy::animation::AnimationPlugin,
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .init_asset::<Gltf>()
        .insert_resource(bare_npcs())
        .init_resource::<WorldTick>()
        .insert_resource(hero::GameSpeed(1.0))
        .init_resource::<crate::motions::Factors>()
        .add_message::<ArtHit>()
        .add_systems(Update, script_clips);
    let mut clip_asset = AnimationClip::default();
    clip_asset.set_duration(4.0);
    let handle = anim_app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(clip_asset);
    let mut graph = AnimationGraph::new();
    let node = graph.add_clip(handle.clone(), 1.0, graph.root);
    let graph = anim_app
        .world_mut()
        .resource_mut::<Assets<AnimationGraph>>()
        .add(graph);
    let mut anim_player = AnimationPlayer::default();
    let mut transitions = AnimationTransitions::new();
    transitions
        .play(&mut anim_player, node, Duration::ZERO)
        .set_repeat(bevy::animation::RepeatAnimation::Forever)
        .set_speed(1.0);
    let player = anim_app
        .world_mut()
        .spawn((anim_player, transitions, AnimationGraphHandle(graph)))
        .id();
    let mut clip = ScriptClip::played(opensacred_rules::shaddar::HELD_SLOT, 2);
    clip.playing = Some((node, handle));
    let dead_shaddar = anim_app
        .world_mut()
        .spawn((
            Npc {
                gltf: Handle::default(),
                model: String::new(),
                names: ClipNames::default(),
                graph: None,
                player: Some(player),
                hands_empty: true,
                instrument: None,
                hits: Hits {
                    class: 0,
                    share: 1.0,
                },
                pace: 1.0,
                time: 1.0,
                stilled: None,
            },
            Dies::default(),
            Corpse {
                creature: SHADDAR,
                class: 2,
                dialogue: false,
                level: None,
                hostile: true,
                flags: 0,
                spell: 0,
            },
            clip,
        ))
        .id();
    // First update (`dt = 0.0`, unblended weight == 1.0): `left = 8.0 / 8.0 = 1.0 > 0.85` ->
    // leaps immediately to half of the 2-loop span (`4.0`, `seek_time = 0.0`, `held_shift = 4.0`)
    // without waiting 0.25 s.
    anim_app.world_mut().resource_mut::<WorldTick>().gather(0.2);
    anim_app.update();
    let seek = anim_app
        .world()
        .get::<AnimationPlayer>(player)
        .unwrap()
        .animation(node)
        .unwrap()
        .seek_time();
    assert!(
        seek.abs() < 1e-3,
        "expected leap to 4.0 % 4.0 == 0.0, got {seek}"
    );
    let shift = anim_app
        .world()
        .get::<ScriptClip>(dead_shaddar)
        .unwrap()
        .held_shift;
    assert!(
        (shift - 4.0).abs() < 1e-3,
        "expected held_shift == 4.0, got {shift}"
    );
    // Advance +0.8 s (`pos = 4.8`, `left = 3.2 / 8.0 = 0.40` in `0.35..=0.85`): no leap!
    for _ in 0..8 {
        anim_app.world_mut().resource_mut::<WorldTick>().gather(0.2);
        anim_app.update();
    }
    let mid_seek = anim_app
        .world()
        .get::<AnimationPlayer>(player)
        .unwrap()
        .animation(node)
        .unwrap()
        .seek_time();
    assert!(
        (mid_seek - 0.8).abs() < 0.05,
        "should stay at ~0.8 without leaping, got {mid_seek}"
    );
    // Advance +0.6 s more (at `pos = 5.3`, `left = 2.7 / 8.0 = 0.3375 < 0.35`): leaps back to 4.0
    // (`seek_time == 0.0`, advancing +0.1 in PostUpdate)!
    for _ in 0..6 {
        anim_app.world_mut().resource_mut::<WorldTick>().gather(0.2);
        anim_app.update();
    }
    let after_leap = anim_app
        .world()
        .get::<AnimationPlayer>(player)
        .unwrap()
        .animation(node)
        .unwrap()
        .seek_time();
    assert!(
        after_leap < 0.25,
        "expected leap back to 4.0 % 4.0 == 0.0, got {after_leap}"
    );
}
