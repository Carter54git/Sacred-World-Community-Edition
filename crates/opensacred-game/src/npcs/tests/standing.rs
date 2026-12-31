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
    // computed `clip_blend` (`blended_in`, here `clip_blend(0.2, 1.0) = 0.2 s`) before inserting
    // `ClipActs`, even once `seek_time` has passed its share.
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
    let mut script_clip = ScriptClip::casting(155, 0.05, 1.0);
    script_clip.blended_in = opensacred_rules::arts::clip_blend(script_clip.blend, 1.0);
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
    // 0.15 s elapsed at Update 5 (first update has dt = 0; AnimationPlugin advances elapsed in
    // PostUpdate, so script_clips sees elapsed = 0.0, 0.05, 0.10, 0.15 on updates 1..=4, then
    // 0.20 on update 5): seek_time = 0.15 >= 0.05 at update 4, but elapsed = 0.15 < blended_in
    // (0.2 s), so no ClipActs yet.
    for _ in 0..4 {
        app.update();
    }
    assert!(
        !app.world().entity(creature).contains::<ClipActs>(),
        "before blended_in elapsed"
    );
    // Update 5 (`script_clips` sees elapsed = 0.15 -> PostUpdate advances to 0.20), Update 6
    // (`script_clips` sees elapsed = 0.20 >= blended_in): ClipActs inserted.
    app.update();
    assert!(
        !app.world().entity(creature).contains::<ClipActs>(),
        "at 0.15 s before PostUpdate reaches 0.20 s"
    );
    app.update();
    assert!(
        app.world().entity(creature).contains::<ClipActs>(),
        "once blended_in elapsed"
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

#[test]
fn creature_spell_casts_use_cast_speed_and_blend_while_state_9_pseudo_spells_use_rate_one() {
    // `0x521C14` & `0x4E3464`: real creature spells (`1..=72`) play at cast speed
    // (`+0x3E / 100`) blended over `clip_blend(0.2, rate)`, whereas state-9 coming-on
    // pseudo-spells (`SPIDER_SHOT`, `DRAGON_FIRE`, `GHOUL_FIREBALL`, `SPIT`) play at rate `1.0`
    // and `clip_blend(0.25, 1.0)`.
    use bevy::asset::AssetApp;
    use bevy::time::TimeUpdateStrategy;
    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        bevy::animation::AnimationPlugin,
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        40,
    )))
    .init_asset::<Gltf>()
    .init_resource::<WorldTick>()
    .init_resource::<crate::fight::Rules>()
    .init_resource::<crate::motions::Factors>()
    .insert_resource(hero::GameSpeed(1.25))
    .add_message::<crate::events::Made>()
    .add_message::<crate::cast_sights::CreatureCast>()
    .add_message::<crate::sfx::Play>()
    .add_message::<crate::voices::Speak>()
    .add_message::<ArtHit>()
    .add_systems(Update, (crate::creature_casts::begin, script_clips).chain());

    let mut idle_clip = AnimationClip::default();
    idle_clip.set_duration(2.0);
    let mut cast_clip = AnimationClip::default();
    cast_clip.set_duration(2.0);
    let (idle_handle, cast_handle) = {
        let mut clips = app.world_mut().resource_mut::<Assets<AnimationClip>>();
        (clips.add(idle_clip), clips.add(cast_clip))
    };
    let mut named = bevy::platform::collections::HashMap::default();
    named.insert(Box::from("CAST_A"), cast_handle.clone());
    let gltf_handle = app.world_mut().resource_mut::<Assets<Gltf>>().add(Gltf {
        scenes: Vec::new(),
        named_scenes: Default::default(),
        meshes: Vec::new(),
        named_meshes: Default::default(),
        materials: Vec::new(),
        named_materials: Default::default(),
        nodes: Vec::new(),
        named_nodes: Default::default(),
        skins: Vec::new(),
        named_skins: Default::default(),
        default_scene: None,
        animations: vec![cast_handle.clone()],
        named_animations: named,
        source: None,
    });
    let mut npcs = bare_npcs();
    let cast_slot = opensacred_rules::casts::clip(opensacred_rules::spells::FIREBALL, 48, false);
    npcs.slots.insert(
        "caster".into(),
        crate::motions::Slots::of([(cast_slot, "CAST_A"), (79, "CAST_A")]),
    );
    app.insert_resource(npcs);

    let spawn_caster = |app: &mut App, spell: u16, creature: u32| {
        let mut graph = AnimationGraph::new();
        let idle_node = graph.add_clip(idle_handle.clone(), 1.0, graph.root);
        let graph_handle = app
            .world_mut()
            .resource_mut::<Assets<AnimationGraph>>()
            .add(graph);
        let mut anim_player = AnimationPlayer::default();
        let mut transitions = AnimationTransitions::new();
        transitions
            .play(&mut anim_player, idle_node, Duration::ZERO)
            .repeat()
            .set_speed(1.0);
        let player = app
            .world_mut()
            .spawn((
                anim_player,
                transitions,
                AnimationGraphHandle(graph_handle.clone()),
            ))
            .id();
        let combat = fight::Combat(opensacred_rules::fight::Combat {
            attack: 10.0,
            defence: 10.0,
            damage: [[1.0, 2.0], [0.0; 2], [0.0; 2], [0.0; 2]],
            resistance: [0.0; 4],
            damping: [0; 4],
            speed: 140.0,
            pace: 100.0,
            multipliers: [1.0; 4],
            resistance_factors: [1.0; 4],
            spells: [1.0; 4],
            cast: 120.0,
            attributes: [0.0; 6],
            attribute_blue: 0,
            attack_factor: 1.0,
            defence_factor: 1.0,
            attack_base: 10.0,
            defence_base: 10.0,
        });
        let entity = app
            .world_mut()
            .spawn((
                Transform::default(),
                crate::ai::Mind::new(
                    Vec3::ZERO,
                    0,
                    (true, false),
                    None,
                    [70.0, 180.0],
                    (creature, 1),
                ),
                combat,
                crate::creature_casts::Casting::new(spell, 0, Entity::PLACEHOLDER, Vec3::X * 100.0),
                Npc {
                    gltf: gltf_handle.clone(),
                    model: "caster".into(),
                    names: ClipNames::default(),
                    graph: Some(Clips {
                        graph: graph_handle,
                        idle: idle_node,
                        walk: None,
                        run: None,
                        fly: None,
                        stance: None,
                        idle_again: idle_node,
                        stance_again: None,
                        talk: None,
                        fun: [None; 4],
                        attacks: Vec::new(),
                        dying: Vec::new(),
                        scripted: Default::default(),
                        layered: None,
                    }),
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
            ))
            .id();
        (entity, player)
    };

    let (mage, mage_player) = spawn_caster(&mut app, opensacred_rules::spells::FIREBALL, 48);
    let (spider, spider_player) = spawn_caster(&mut app, opensacred_rules::casts::SPIDER_SHOT, 16);

    // Update 1 (`dt = 0`): `begin` inserts `ScriptClip`, `script_clips` starts playback.
    app.update();
    let mage_clip = app.world().get::<ScriptClip>(mage).unwrap();
    assert_eq!(mage_clip.rate(), Some(1.2));
    assert!(
        (mage_clip.blended_in - opensacred_rules::arts::clip_blend(0.2, 1.2)).abs() < 1e-6,
        "got {}",
        mage_clip.blended_in
    );
    let mage_node = mage_clip.playing.as_ref().unwrap().0;
    let mage_speed = app
        .world()
        .get::<AnimationPlayer>(mage_player)
        .unwrap()
        .animation(mage_node)
        .unwrap()
        .speed();
    assert!(
        (mage_speed - 1.25 * 1.2).abs() < 1e-5,
        "expected 1.5, got {mage_speed}"
    );

    let spider_clip = app.world().get::<ScriptClip>(spider).unwrap();
    assert_eq!(spider_clip.rate(), Some(1.0));
    assert!(
        (spider_clip.blended_in - opensacred_rules::arts::clip_blend(0.25, 1.0)).abs() < 1e-6,
        "got {}",
        spider_clip.blended_in
    );
    let spider_node = spider_clip.playing.as_ref().unwrap().0;
    let spider_speed = app
        .world()
        .get::<AnimationPlayer>(spider_player)
        .unwrap()
        .animation(spider_node)
        .unwrap()
        .speed();
    assert!(
        (spider_speed - 1.25).abs() < 1e-5,
        "expected 1.25, got {spider_speed}"
    );

    // Two 40 ms steps (`0.08 s`): mage weight = 0.08 / (0.2 / 1.2) = 0.48 (not 0.32 from 0.25 s);
    // spider weight = 0.08 / 0.2 = 0.40 (not 0.32 from 0.25 s).
    app.update();
    app.update();
    let mage_weight = app
        .world()
        .get::<AnimationPlayer>(mage_player)
        .unwrap()
        .animation(mage_node)
        .unwrap()
        .weight();
    assert!(
        (mage_weight - 0.48).abs() < 0.03,
        "expected ~0.48 weight over 0.1667 s blend, got {mage_weight}"
    );
    let spider_weight = app
        .world()
        .get::<AnimationPlayer>(spider_player)
        .unwrap()
        .animation(spider_node)
        .unwrap()
        .weight();
    assert!(
        (spider_weight - 0.40).abs() < 0.03,
        "expected ~0.40 weight over 0.2 s blend, got {spider_weight}"
    );
}

#[test]
fn script_clips_and_hero_script_clips_use_clip_blend_and_gate_art_hits_on_blend_in() {
    // `0x593320` & `0x51D472`: `script_clips` and `hero_script_clips` blend over
    // `clip_blend(0.25, raw_rate)` (`0.125 s` at rate `2.0`), and `ArtHit` does not fire until
    // `active.elapsed() >= blended_in`.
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
    .init_resource::<WorldTick>()
    .insert_resource(hero::GameSpeed(1.0))
    .init_resource::<crate::motions::Factors>()
    .add_message::<ArtHit>()
    .add_systems(Update, (script_clips, hero_script_clips));

    let mut idle_clip = AnimationClip::default();
    idle_clip.set_duration(2.0);
    let mut art_clip = AnimationClip::default();
    art_clip.set_duration(1.0);
    let (idle_handle, art_handle) = {
        let mut clips = app.world_mut().resource_mut::<Assets<AnimationClip>>();
        (clips.add(idle_clip), clips.add(art_clip))
    };
    let mut named = bevy::platform::collections::HashMap::default();
    named.insert(Box::from("ART_A"), art_handle.clone());
    let gltf_handle = app.world_mut().resource_mut::<Assets<Gltf>>().add(Gltf {
        scenes: Vec::new(),
        named_scenes: Default::default(),
        meshes: Vec::new(),
        named_meshes: Default::default(),
        materials: Vec::new(),
        named_materials: Default::default(),
        nodes: Vec::new(),
        named_nodes: Default::default(),
        skins: Vec::new(),
        named_skins: Default::default(),
        default_scene: None,
        animations: vec![art_handle.clone()],
        named_animations: named,
        source: None,
    });
    let mut npcs = bare_npcs();
    npcs.slots.insert(
        "fighter".into(),
        crate::motions::Slots::of([(145, "ART_A")]),
    );
    npcs.points.insert("ART_A".into(), vec![0.05]);
    app.insert_resource(npcs);

    // NPC with prior idle playing starts an art at `rate = 2.0`: `clip_blend(0.25, 2.0) = 0.125 s`.
    let mut npc_graph = AnimationGraph::new();
    let npc_idle = npc_graph.add_clip(idle_handle.clone(), 1.0, npc_graph.root);
    let npc_graph_handle = app
        .world_mut()
        .resource_mut::<Assets<AnimationGraph>>()
        .add(npc_graph);
    let mut npc_player = AnimationPlayer::default();
    let mut npc_transitions = AnimationTransitions::new();
    npc_transitions
        .play(&mut npc_player, npc_idle, Duration::ZERO)
        .repeat()
        .set_speed(1.0);
    let npc_player_entity = app
        .world_mut()
        .spawn((
            npc_player,
            npc_transitions,
            AnimationGraphHandle(npc_graph_handle.clone()),
        ))
        .id();
    let npc = app
        .world_mut()
        .spawn((
            Npc {
                gltf: gltf_handle.clone(),
                model: "fighter".into(),
                names: ClipNames::default(),
                graph: Some(Clips {
                    graph: npc_graph_handle,
                    idle: npc_idle,
                    walk: None,
                    run: None,
                    fly: None,
                    stance: None,
                    idle_again: npc_idle,
                    stance_again: None,
                    talk: None,
                    fun: [None; 4],
                    attacks: Vec::new(),
                    dying: Vec::new(),
                    scripted: Default::default(),
                    layered: None,
                }),
                player: Some(npc_player_entity),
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
            ScriptClip::art(145, false, Some(2.0)),
        ))
        .id();

    // Hero with prior idle playing starts a `ScriptClip` at `rate = 2.0`: blend `0.125 s`.
    let mut hero_graph = AnimationGraph::new();
    let hero_idle = hero_graph.add_clip(idle_handle, 1.0, hero_graph.root);
    let hero_graph_handle = app
        .world_mut()
        .resource_mut::<Assets<AnimationGraph>>()
        .add(hero_graph);
    let mut hero_player = AnimationPlayer::default();
    let mut hero_transitions = AnimationTransitions::new();
    hero_transitions
        .play(&mut hero_player, hero_idle, Duration::ZERO)
        .repeat()
        .set_speed(1.0);
    let hero_player_entity = app
        .world_mut()
        .spawn((
            hero_player,
            hero_transitions,
            AnimationGraphHandle(hero_graph_handle.clone()),
        ))
        .id();
    let mut hero_res = hero::Hero::new("fighter".into(), Default::default(), Vec3::ZERO);
    hero_res.set_gltf(gltf_handle);
    app.insert_resource(hero_res);
    app.insert_resource(
        hero::Clips::played_by(hero_player_entity).with_graph(hero_graph_handle, hero_idle),
    );
    let mut hero_clip = ScriptClip::new(145, 1);
    hero_clip.rate = Some(2.0);
    let hero_entity = app
        .world_mut()
        .spawn((hero::Body::standing(), hero_clip))
        .id();

    // Update 1 (`dt = 0`): starts both clips (`blended_in = 0.125 s`).
    app.update();
    let npc_node = app
        .world()
        .get::<ScriptClip>(npc)
        .unwrap()
        .playing
        .as_ref()
        .unwrap()
        .0;
    let hero_node = app
        .world()
        .get::<ScriptClip>(hero_entity)
        .unwrap()
        .playing
        .as_ref()
        .unwrap()
        .0;
    // Update 2 (`elapsed = 0.05 s`, `seek_time = 0.10 >= 0.05`): still mid-blend (`< 0.125 s`),
    // so NO `ArtHit` yet, and transition weight is `0.05 / 0.125 = 0.40` (not `0.20`).
    app.update();
    // Update 3 (`elapsed = 0.10 s`, still `< 0.125 s`): still NO `ArtHit`, weight `0.80` (not `0.40`).
    app.update();
    let hits_before = app
        .world()
        .resource::<bevy::ecs::message::Messages<ArtHit>>()
        .len();
    assert_eq!(hits_before, 0, "ArtHit must not fire before blend-in ends");
    let npc_w = app
        .world()
        .get::<AnimationPlayer>(npc_player_entity)
        .unwrap()
        .animation(npc_node)
        .unwrap()
        .weight();
    assert!(
        (npc_w - 0.80).abs() < 0.03,
        "expected ~0.80 NPC weight at 0.10 s / 0.125 s, got {npc_w}"
    );
    let hero_w = app
        .world()
        .get::<AnimationPlayer>(hero_player_entity)
        .unwrap()
        .animation(hero_node)
        .unwrap()
        .weight();
    assert!(
        (hero_w - 0.80).abs() < 0.03,
        "expected ~0.80 hero weight at 0.10 s / 0.125 s, got {hero_w}"
    );
    // Update 4: `script_clips` sees `elapsed = 0.10 s < 0.125 s` (still no `ArtHit`), then
    // `PostUpdate` advances `elapsed` to `0.15 s`; Update 5 sees `0.15 s >= 0.125 s` -> `ArtHit`!
    app.update();
    assert_eq!(
        app.world()
            .resource::<bevy::ecs::message::Messages<ArtHit>>()
            .len(),
        0,
        "still before PostUpdate reaches 0.15 s"
    );
    app.update();
    let hits_after = app
        .world()
        .resource::<bevy::ecs::message::Messages<ArtHit>>()
        .len();
    assert_eq!(hits_after, 1, "ArtHit should fire once blend-in finishes");
}

#[test]
fn hero_talk_clip_blends_over_capped_0_2_seconds() {
    // `0x593320` & `0x52AB70`: hero talk slot 177 asks `TALK_BLEND = 0.25 s`, which `0x593320`
    // caps to `clip_blend(0.25, 1.0) = 0.2 s`.
    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        bevy::animation::AnimationPlugin,
    ))
    .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        Duration::from_millis(50),
    ))
    .insert_resource(hero::Hero::new(
        String::new(),
        Default::default(),
        Vec3::ZERO,
    ))
    .insert_resource(Heights::house())
    .init_resource::<crate::crowd::Crowd>()
    .init_resource::<crate::crowd::Nearest>()
    .insert_resource(hero::GameSpeed(1.0))
    .init_resource::<crate::doors::ClosedDoors>()
    .init_resource::<WorldTick>()
    .init_resource::<crate::motions::Factors>()
    .add_systems(Update, hero::run);

    let mut idle_clip = AnimationClip::default();
    idle_clip.set_duration(2.0);
    let mut talk_clip = AnimationClip::default();
    talk_clip.set_duration(2.0);
    let (idle_handle, talk_handle) = {
        let mut clips = app.world_mut().resource_mut::<Assets<AnimationClip>>();
        (clips.add(idle_clip), clips.add(talk_clip))
    };
    let mut graph = AnimationGraph::new();
    let root = graph.root;
    let idle_node = graph.add_clip(idle_handle, 1.0, root);
    let talk_node = graph.add_clip(talk_handle.clone(), 1.0, root);
    let graph_handle = app
        .world_mut()
        .resource_mut::<Assets<AnimationGraph>>()
        .add(graph);
    let mut anim_player = AnimationPlayer::default();
    let mut transitions = AnimationTransitions::new();
    transitions
        .play(&mut anim_player, idle_node, Duration::ZERO)
        .repeat()
        .set_speed(1.0);
    let player = app
        .world_mut()
        .spawn((
            anim_player,
            transitions,
            AnimationGraphHandle(graph_handle.clone()),
        ))
        .id();
    let mut clips = hero::Clips::played_by(player).with_graph(graph_handle, idle_node);
    clips.talk = Some((talk_node, talk_handle));
    app.insert_resource(clips);

    let listener = app.world_mut().spawn_empty().id();
    app.world_mut().spawn((
        Transform::from_translation(crate::iso::ground(5.5, 9.5)),
        hero::Body::standing(),
        crate::talk::Talking::with(listener, true),
    ));

    // Update 1 (`dt = 0`): starts talk blend over `0.2 s`.
    app.update();
    // Updates 2 & 3 (`+0.10 s`): weight = `0.10 / 0.20 = 0.50` (not `0.10 / 0.25 = 0.40`).
    app.update();
    app.update();
    let talk_weight = app
        .world()
        .get::<AnimationPlayer>(player)
        .and_then(|p| p.animation(talk_node))
        .map(bevy::animation::ActiveAnimation::weight)
        .unwrap_or_default();
    assert!(
        (talk_weight - 0.50).abs() < 0.03,
        "expected ~0.50 talk weight at 0.10 s / 0.20 s blend, got {talk_weight}"
    );
}

#[test]
fn standing_bat_and_descending_flyer_play_fly_loop_while_hornet_stands_idle() {
    // `0x5467A0` plays slot 179 whenever `+0x1F4` bit `0x200000` (`mind.flying`) is set for
    // non-hornets (including bats on the ground without `Aloft`), and `0x598F44` keeps slot 179
    // while a descending flyer still carries `Aloft` with `mind.flying == false` (#6760).
    let node = AnimationNodeIndex::new;
    let (idle, fly) = (node(0), node(1));
    let mut world = bevy::ecs::world::World::new();
    world.insert_resource(Time::<()>::default());
    world.insert_resource(crowd::Nearest::default());
    world.insert_resource(hero::GameSpeed::default());
    let spawn = |world: &mut bevy::ecs::world::World, creature: u32, flying: bool, aloft: bool| {
        let mut player = AnimationPlayer::default();
        let mut transitions = AnimationTransitions::new();
        transitions.play(&mut player, idle, Duration::ZERO).repeat();
        let player = world.spawn((player, transitions)).id();
        let clips = Clips {
            graph: Handle::default(),
            idle,
            walk: None,
            run: None,
            fly: Some(fly),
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
        let mut mind = crate::ai::Mind::new(
            Vec3::ZERO,
            0,
            (true, false),
            None,
            [70.0, 180.0],
            (creature, 0),
        );
        mind.flying = flying;
        let mut entity = world.spawn((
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
            mind,
        ));
        if aloft {
            entity.insert(crate::flight::Aloft { height: 40.0 });
        }
        player
    };
    let bat = spawn(&mut world, 514, true, false);
    let descending = spawn(&mut world, 60, false, true);
    let hornet = spawn(&mut world, opensacred_rules::casts::HORNET, true, false);
    world.run_system_once(stance).ok();
    let main = |player| {
        world
            .get::<AnimationTransitions>(player)
            .and_then(AnimationTransitions::get_main_animation)
    };
    assert_eq!(main(bat), Some(fly));
    assert_eq!(main(descending), Some(fly));
    assert_eq!(main(hornet), Some(idle));
}

#[test]
fn mounted_parry_slot_169_plays_to_completion_without_defending_early_cutoff() {
    // `0x545204`'s 0.2 s early cutoff applies only to defending slots 53..=65; mounted parry
    // slot 169 bypasses it and plays to completion (`0x544F06`, #6755).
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
    .insert_resource(hero::GameSpeed(1.0))
    .init_asset::<Gltf>()
    .insert_resource(bare_npcs())
    .init_resource::<WorldTick>()
    .init_resource::<crate::motions::Factors>()
    .add_message::<ArtHit>()
    .add_systems(Update, script_clips);
    let mut anim = AnimationClip::default();
    anim.set_duration(1.0);
    let handle = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(anim);
    let mut graph = AnimationGraph::new();
    let root = graph.root;
    let [idle, idle_again, ride_node, def_node] =
        [(); 4].map(|()| graph.add_clip(handle.clone(), 1.0, root));
    let graph = app
        .world_mut()
        .resource_mut::<Assets<AnimationGraph>>()
        .add(graph);
    let spawn_parry = |app: &mut App, slot: u16, node: AnimationNodeIndex| {
        let mut player = AnimationPlayer::default();
        let mut transitions = AnimationTransitions::new();
        transitions.play(&mut player, node, Duration::ZERO);
        let player = app
            .world_mut()
            .spawn((player, transitions, AnimationGraphHandle(graph.clone())))
            .id();
        let mut clip = ScriptClip::parry(slot);
        clip.playing = Some((node, handle.clone()));
        clip.played_rate = 1.0;
        let clips = Clips {
            graph: graph.clone(),
            idle,
            walk: None,
            run: None,
            fly: None,
            stance: None,
            idle_again,
            stance_again: None,
            talk: None,
            fun: [None; 4],
            attacks: Vec::new(),
            dying: Vec::new(),
            scripted: HashMap::from([(slot, (node, handle.clone(), false))]),
            layered: None,
        };
        app.world_mut()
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
                clip,
            ))
            .id()
    };
    let mounted = spawn_parry(&mut app, RIDE_IDLE, ride_node);
    let on_foot = spawn_parry(&mut app, 54, def_node);
    // Advance 0.85 s seen in `Update` (`0.15 s < 0.2 s` remaining): slot 54 cuts off early,
    // while slot 169 stays.
    for _ in 0..19 {
        app.world_mut().resource_mut::<WorldTick>().gather(0.2);
        app.update();
    }
    assert!(app.world().get::<ScriptClip>(on_foot).is_none());
    assert!(app.world().get::<ScriptClip>(mounted).is_some());
    // Advance another 0.25 s past full 1.0 s duration: slot 169 completes and clears.
    for _ in 0..5 {
        app.world_mut().resource_mut::<WorldTick>().gather(0.2);
        app.update();
    }
    assert!(app.world().get::<ScriptClip>(mounted).is_none());
}

#[test]
fn ended_plain_and_bolt_shots_blend_standing_clip_over_shot_end_blend() {
    // `0x4DCB80` sub-state 2 blends the standing clip over `minds::SHOT_END_BLEND` (`0.2 s`)
    // when any NPC shot ends — plain bow/crossbow/gun and `BoltClip::Plays` alike (#6759).
    use bevy::asset::AssetApp;
    use bevy::time::TimeUpdateStrategy;

    let run = |bolt: Option<opensacred_rules::arts::Bolt>| -> (f32, bool) {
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
        .init_resource::<crowd::Nearest>()
        .insert_resource(hero::GameSpeed(1.0))
        .init_resource::<crate::motions::Factors>()
        .init_resource::<crate::motions::Releases>()
        .add_message::<fight::Hit>()
        .add_message::<arrows::Loose>()
        .add_message::<crate::bolts::Fire>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<crate::sfx::Gunfire>()
        .add_message::<crate::voices::Speak>()
        .add_systems(Update, (strike, stance).chain());

        let mut anim = AnimationClip::default();
        anim.set_duration(2.0);
        let handle = app
            .world_mut()
            .resource_mut::<Assets<AnimationClip>>()
            .add(anim);
        let mut graph = AnimationGraph::new();
        let root = graph.root;
        let [idle, idle_again, shot_node] =
            [(); 3].map(|()| graph.add_clip(handle.clone(), 1.0, root));
        let graph_handle = app
            .world_mut()
            .resource_mut::<Assets<AnimationGraph>>()
            .add(graph);

        let mut anim_player = AnimationPlayer::default();
        let mut transitions = AnimationTransitions::new();
        transitions.play(&mut anim_player, shot_node, Duration::ZERO);
        let player = app
            .world_mut()
            .spawn((
                anim_player,
                transitions,
                AnimationGraphHandle(graph_handle.clone()),
            ))
            .id();
        let clips = Clips {
            graph: graph_handle,
            idle,
            walk: None,
            run: None,
            fly: None,
            stance: None,
            idle_again,
            stance_again: None,
            talk: None,
            fun: [None; 4],
            attacks: vec![(shot_node, handle, [0.5, 0.0])],
            dying: Vec::new(),
            scripted: HashMap::new(),
            layered: None,
        };
        let target = app.world_mut().spawn(GlobalTransform::default()).id();
        let mut strikes = Strikes::shot(target, 0, 1.0);
        strikes.bolt = bolt;
        strikes.fires = bolt;
        strikes.playing = Some((shot_node, 2.0, [0.5, 0.0]));
        strikes.struck = 1;
        strikes.loosed = true;
        strikes.after = bolt.map_or(opensacred_rules::minds::SHOT_ENDS_AFTER - 1, |b| {
            b.ends_after() - 1
        });
        let npc = app
            .world_mut()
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
                strikes,
                GlobalTransform::default(),
            ))
            .id();

        // Update 1 (`dt = 0`): `strike` ends the shot and inserts `ShotClipEnded`, then chained
        // `stance` flushes commands, consumes `ShotClipEnded`, and starts blending `idle` over
        // `0.2 s`.
        app.world_mut().resource_mut::<WorldTick>().gather(0.2);
        app.update();
        assert!(app.world().get::<Strikes>(npc).is_none());
        assert!(app.world().get::<ShotClipEnded>(npc).is_none());
        assert_eq!(
            app.world()
                .get::<AnimationTransitions>(player)
                .and_then(AnimationTransitions::get_main_animation),
            Some(idle)
        );
        // Updates 2 & 3 (`+0.10 s` total into the `0.20 s` blend -> weight `0.50`, not `0.667`).
        app.update();
        app.update();
        let weight = app
            .world()
            .get::<AnimationPlayer>(player)
            .and_then(|p| p.animation(idle))
            .map(ActiveAnimation::weight)
            .unwrap_or_default();
        (weight, app.world().get::<ShotClipEnded>(npc).is_some())
    };

    for bolt in [None, Some(opensacred_rules::arts::Bolt::Bfg)] {
        let (weight, kept) = run(bolt);
        assert!(
            (weight - 0.5).abs() < 0.03,
            "bolt={bolt:?}: expected ~0.50 weight over 0.2 s SHOT_END_BLEND, got {weight}"
        );
        assert!(!kept);
    }
}

#[test]
fn dying_and_stand_in_strikes_respect_motions_factors() {
    // `0x413610` (#6764): NPC dying clip scales by `motions::Factors`, while stand-in melee
    // attacks (`names.stand_in`) and `BoltClip::Plays` stand-ins suppress `Factors` (`1.0`).
    use bevy::asset::AssetApp;
    use bevy::time::TimeUpdateStrategy;

    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        bevy::animation::AnimationPlugin,
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO))
    .init_asset::<Gltf>()
    .insert_resource(hero::GameSpeed(1.25))
    .init_resource::<WorldTick>()
    .init_resource::<crowd::Nearest>()
    .init_resource::<crate::motions::Factors>()
    .init_resource::<crate::motions::Releases>()
    .init_resource::<DyingDice>()
    .add_message::<fight::Hit>()
    .add_message::<arrows::Loose>()
    .add_message::<crate::bolts::Fire>()
    .add_message::<crate::sfx::Blow>()
    .add_message::<crate::sfx::Gunfire>()
    .add_message::<crate::voices::Speak>()
    .add_systems(Update, (dying::die, strike));

    let mut anim = AnimationClip::default();
    anim.set_duration(2.0);
    let h_die = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(anim.clone());
    let h_atk = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(anim);
    app.world_mut()
        .resource_mut::<crate::motions::Factors>()
        .insert_for_test(h_die.id(), 1.5);
    app.world_mut()
        .resource_mut::<crate::motions::Factors>()
        .insert_for_test(h_atk.id(), 2.0);

    let gltf = app.world_mut().resource_mut::<Assets<Gltf>>().add(Gltf {
        scenes: Vec::new(),
        named_scenes: Default::default(),
        meshes: Vec::new(),
        named_meshes: Default::default(),
        materials: Vec::new(),
        named_materials: Default::default(),
        nodes: Vec::new(),
        named_nodes: Default::default(),
        skins: Vec::new(),
        named_skins: Default::default(),
        default_scene: None,
        animations: vec![h_atk.clone()],
        named_animations: [("ATK_1H".into(), h_atk.clone())].into_iter().collect(),
        source: None,
    });
    let mut npcs = bare_npcs();
    npcs.slots
        .insert("m.glb".into(), motions::Slots::of([(84, "ATK_1H")]));
    app.insert_resource(npcs);

    let spawn_with_graph = |world: &mut bevy::prelude::World, stand_in: bool| {
        let mut graph = AnimationGraph::new();
        let root = graph.root;
        let idle = graph.add_clip(h_atk.clone(), 1.0, root);
        let idle_again = graph.add_clip(h_atk.clone(), 1.0, root);
        let die_node = graph.add_clip(h_die.clone(), 1.0, root);
        let atk_node = graph.add_clip(h_atk.clone(), 1.0, root);
        let graph_handle = world.resource_mut::<Assets<AnimationGraph>>().add(graph);
        let mut player = AnimationPlayer::default();
        let mut transitions = AnimationTransitions::new();
        transitions.play(&mut player, idle, Duration::ZERO).repeat();
        let player_ent = world
            .spawn((
                player,
                transitions,
                AnimationGraphHandle(graph_handle.clone()),
            ))
            .id();
        let clips = Clips {
            graph: graph_handle,
            idle,
            walk: None,
            run: None,
            fly: None,
            stance: None,
            idle_again,
            stance_again: None,
            talk: None,
            fun: [None; 4],
            attacks: vec![(atk_node, h_atk.clone(), [0.5, 0.0])],
            dying: vec![(opensacred_rules::undead::DYING_A, die_node)],
            scripted: HashMap::new(),
            layered: None,
        };
        let names = ClipNames {
            stand_in,
            ..ClipNames::default()
        };
        let npc = Npc {
            gltf: gltf.clone(),
            model: "m.glb".into(),
            names,
            graph: Some(clips),
            player: Some(player_ent),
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
        (npc, player_ent, die_node, atk_node)
    };

    let target = app.world_mut().spawn(GlobalTransform::default()).id();
    // 1. Dying NPC gets `GameSpeed * 1.5`.
    let (die_npc, die_player, die_node, _) = spawn_with_graph(app.world_mut(), false);
    app.world_mut().spawn((die_npc, Dies::default()));
    // 2. Stand-in melee strike suppresses `2.0` -> `GameSpeed * 1.0`.
    let (melee_npc, melee_player, _, melee_node) = spawn_with_graph(app.world_mut(), true);
    app.world_mut().spawn((
        melee_npc,
        Strikes::at(target, 0),
        GlobalTransform::default(),
    ));
    // 3. `BoltClip::Plays` stand-in (lacking slot `145` -> stand-in `84`) suppresses `2.0`.
    let (bolt_npc, bolt_player, _, _) = spawn_with_graph(app.world_mut(), false);
    let mut bolt_strike = Strikes::shot(target, 0, 1.0);
    bolt_strike.bolt = Some(opensacred_rules::arts::Bolt::Bfg);
    bolt_strike.fires = Some(opensacred_rules::arts::Bolt::Bfg);
    let bolt_ent = app
        .world_mut()
        .spawn((bolt_npc, bolt_strike, GlobalTransform::default()))
        .id();

    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();

    let die_speed = app
        .world()
        .get::<AnimationPlayer>(die_player)
        .unwrap()
        .animation(die_node)
        .unwrap()
        .speed();
    assert!(
        (die_speed - 1.25 * 1.5).abs() < 1e-4,
        "dying speed {die_speed}"
    );
    let melee_speed = app
        .world()
        .get::<AnimationPlayer>(melee_player)
        .unwrap()
        .animation(melee_node)
        .unwrap()
        .speed();
    assert!(
        (melee_speed - 1.25).abs() < 1e-4,
        "stand-in melee speed {melee_speed}"
    );
    let (bolt_node, ..) = app
        .world()
        .get::<Strikes>(bolt_ent)
        .unwrap()
        .playing
        .unwrap();
    let bolt_speed = app
        .world()
        .get::<AnimationPlayer>(bolt_player)
        .unwrap()
        .animation(bolt_node)
        .unwrap()
        .speed();
    let expected_bolt = 1.25 * opensacred_rules::arts::Bolt::Bfg.rate(1.0);
    assert!(
        (bolt_speed - expected_bolt).abs() < 1e-4,
        "stand-in bolt speed {bolt_speed} vs {expected_bolt}"
    );
}

#[test]
fn slowed_npc_includes_time_factor_in_strike_and_script_clip_blend() {
    // `0x593320` (#6767): `clip_blend` divides by `rate * npc.time` (`+0x2C9`), so an NPC slowed
    // to `time = 0.5` at `rate = 2.0` blends over `0.2 s` (`clip_blend(0.2, 2.0 * 0.5)`), not
    // `0.1 s`, in both `striking::strike` and `script_clips`.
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
    .insert_resource(hero::GameSpeed(1.0))
    .init_resource::<WorldTick>()
    .init_resource::<crowd::Nearest>()
    .init_resource::<crate::motions::Factors>()
    .init_resource::<crate::motions::Releases>()
    .add_message::<ArtHit>()
    .add_message::<fight::Hit>()
    .add_message::<arrows::Loose>()
    .add_message::<crate::bolts::Fire>()
    .add_message::<crate::sfx::Blow>()
    .add_message::<crate::sfx::Gunfire>()
    .add_message::<crate::voices::Speak>()
    .add_systems(Update, (strike, script_clips));

    let mut anim = AnimationClip::default();
    anim.set_duration(2.0);
    let handle = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(anim);
    let mut graph = AnimationGraph::new();
    let root = graph.root;
    let [idle, idle_again, atk_node, def_node] =
        [(); 4].map(|()| graph.add_clip(handle.clone(), 1.0, root));
    let graph_handle = app
        .world_mut()
        .resource_mut::<Assets<AnimationGraph>>()
        .add(graph);

    let spawn_player = |world: &mut bevy::prelude::World| {
        let mut player = AnimationPlayer::default();
        let mut transitions = AnimationTransitions::new();
        transitions.play(&mut player, idle, Duration::ZERO).repeat();
        world
            .spawn((
                player,
                transitions,
                AnimationGraphHandle(graph_handle.clone()),
            ))
            .id()
    };
    let combat = fight::Combat(opensacred_rules::fight::Combat {
        attack: 10.0,
        defence: 10.0,
        damage: [[1.0, 2.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 200.0,
        pace: 100.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 10.0,
        defence_base: 10.0,
    });
    let target = app.world_mut().spawn(GlobalTransform::default()).id();
    let strike_player = spawn_player(app.world_mut());
    let script_player = spawn_player(app.world_mut());
    app.world_mut().spawn((
        Npc {
            gltf: Handle::default(),
            model: String::new(),
            names: ClipNames::default(),
            graph: Some(Clips {
                graph: graph_handle.clone(),
                idle,
                walk: None,
                run: None,
                fly: None,
                stance: None,
                idle_again,
                stance_again: None,
                talk: None,
                fun: [None; 4],
                attacks: vec![(atk_node, handle.clone(), [0.5, 0.0])],
                dying: Vec::new(),
                scripted: HashMap::new(),
                layered: None,
            }),
            player: Some(strike_player),
            hands_empty: true,
            instrument: None,
            hits: Hits {
                class: 0,
                share: 1.0,
            },
            pace: 1.0,
            time: 0.5,
            stilled: None,
        },
        combat,
        Strikes::at(target, 0),
        GlobalTransform::default(),
    ));
    app.world_mut().spawn((
        Npc {
            gltf: Handle::default(),
            model: String::new(),
            names: ClipNames::default(),
            graph: Some(Clips {
                graph: graph_handle,
                idle,
                walk: None,
                run: None,
                fly: None,
                stance: None,
                idle_again,
                stance_again: None,
                talk: None,
                fun: [None; 4],
                attacks: Vec::new(),
                dying: Vec::new(),
                scripted: HashMap::from([(55, (def_node, handle, false))]),
                layered: None,
            }),
            player: Some(script_player),
            hands_empty: true,
            instrument: None,
            hits: Hits {
                class: 0,
                share: 1.0,
            },
            pace: 1.0,
            time: 0.5,
            stilled: None,
        },
        combat,
        ScriptClip::played(55, 1),
    ));

    // Update 1 (`dt = 0`): starts both blends over `0.2 s`.
    app.world_mut().resource_mut::<WorldTick>().gather(0.2);
    app.update();
    // Updates 2 & 3 (`+0.10 s` total into `0.20 s` blend -> weight ~0.50, not ~1.0 / ~0.80).
    app.update();
    app.update();

    let strike_weight = app
        .world()
        .get::<AnimationPlayer>(strike_player)
        .unwrap()
        .animation(atk_node)
        .map(ActiveAnimation::weight)
        .unwrap_or_default();
    let script_weight = app
        .world()
        .get::<AnimationPlayer>(script_player)
        .unwrap()
        .animation(def_node)
        .map(ActiveAnimation::weight)
        .unwrap_or_default();
    assert!(
        (strike_weight - 0.50).abs() < 0.03,
        "expected ~0.50 strike weight over 0.2 s slowed blend, got {strike_weight}"
    );
    assert!(
        (script_weight - 0.50).abs() < 0.03,
        "expected ~0.50 script weight over 0.2 s slowed blend, got {script_weight}"
    );
}
