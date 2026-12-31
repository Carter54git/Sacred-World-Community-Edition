//! Tests of `script_clips` defending cutoff, slot 172 `1.8×` rate, unblended fallback, and
//! `0.05 s` stand-back blend (`#6023`), carried clip 175 unblended cut-in (`#6024`),
//! `SetTriggerState` registered-trigger gating (`#6071`), and NPC queued walk dropping to
//! `mind.speed` after its first path re-search while the hero stays at run (`#6073`).

use bevy::animation::transition::advance_transitions;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::{AssetApp, AssetPlugin, MinimalPlugins};

use super::*;

#[test]
fn script_clips_defending_cutoff_slot_172_rate_unblended_carried_and_50ms_stand_back() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        bevy::animation::AnimationPlugin,
    ))
    .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        Duration::ZERO,
    ))
    .init_asset::<Gltf>()
    .init_resource::<hero::GameSpeed>()
    .init_resource::<crate::motions::Factors>()
    .init_resource::<WorldTick>()
    .init_resource::<crowd::Nearest>()
    .add_message::<ArtHit>()
    .add_systems(Update, script_clips);

    // Build two clips: defending slot 55 (2.0 s) and pickup slot 172 (2.0 s), plus carried 175.
    let mut clip_asset = AnimationClip::default();
    clip_asset.set_duration(2.0);
    let h_idle = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(clip_asset.clone());
    let h_55 = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(clip_asset.clone());
    let h_172 = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(clip_asset.clone());
    let h_175 = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(clip_asset);

    let mut graph = AnimationGraph::new();
    let root = graph.root;
    let n_idle = graph.add_clip(h_idle, 1.0, root);
    let n_idle_again = graph.add_clip(Handle::default(), 1.0, root);
    let n_55 = graph.add_clip(h_55.clone(), 1.0, root);
    let n_172 = graph.add_clip(h_172.clone(), 1.0, root);
    let n_175 = graph.add_clip(h_175.clone(), 1.0, root);
    let graph_handle = app
        .world_mut()
        .resource_mut::<Assets<AnimationGraph>>()
        .add(graph);

    let mut npcs = bare_npcs();
    npcs.slots.insert(
        "m.glb".into(),
        motions::Slots::of([(55, "def55"), (172, "pick172"), (175, "hang175")]),
    );
    app.insert_resource(npcs);

    let make_npc = |world: &mut bevy::prelude::World,
                    slot: u16,
                    node: AnimationNodeIndex,
                    handle: Handle<AnimationClip>,
                    clip: ScriptClip,
                    attack_speed: f32| {
        let mut player = AnimationPlayer::default();
        let mut transitions = AnimationTransitions::new();
        transitions
            .play(&mut player, n_idle, Duration::ZERO)
            .repeat();
        let player_ent = world
            .spawn((
                player,
                transitions,
                AnimationGraphHandle(graph_handle.clone()),
            ))
            .id();
        let mut scripted = HashMap::new();
        scripted.insert(slot, (node, handle, false));
        let clips = Clips {
            graph: graph_handle.clone(),
            idle: n_idle,
            walk: None,
            run: None,
            fly: None,
            stance: None,
            idle_again: n_idle_again,
            stance_again: None,
            talk: None,
            fun: [None; 4],
            attacks: Vec::new(),
            dying: Vec::new(),
            scripted,
            layered: None,
        };
        let combat = fight::Combat(opensacred_rules::fight::Combat {
            attack: 10.0,
            defence: 10.0,
            damage: [[1.0, 2.0], [0.0; 2], [0.0; 2], [0.0; 2]],
            resistance: [0.0; 4],
            damping: [0; 4],
            speed: attack_speed,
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
        let npc_ent = world
            .spawn((
                Npc {
                    gltf: Handle::default(),
                    model: "m.glb".into(),
                    names: ClipNames::default(),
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
                },
                combat,
                clip,
            ))
            .id();
        (npc_ent, player_ent)
    };

    // (1) Defending slot 55 at `attack_speed = 200.0` (rate 2.0): cutoff is `2.0 - 0.2 * 2.0 = 1.6 s`
    // (NOT `1.8 s`).
    let (def_npc, def_player) = make_npc(
        app.world_mut(),
        55,
        n_55,
        h_55,
        ScriptClip::played(55, 1),
        200.0,
    );
    // (2) Slot 172 at `attack_speed = 150.0`: plays at `1.8 * 1.5 = 2.7`.
    let (pick_npc, pick_player) = make_npc(
        app.world_mut(),
        172,
        n_172,
        h_172,
        ScriptClip::played(172, 1),
        150.0,
    );
    // (3) Carried slot 175: cuts in with `Duration::ZERO` (immediate full weight 1.0).
    let (_car_npc, car_player) = make_npc(
        app.world_mut(),
        175,
        n_175,
        h_175,
        ScriptClip::carried(175),
        100.0,
    );

    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();

    let pick_speed = app
        .world()
        .get::<AnimationPlayer>(pick_player)
        .unwrap()
        .animation(n_172)
        .unwrap()
        .speed();
    assert!(
        (pick_speed - 2.7).abs() < 1e-4,
        "slot 172 speed {pick_speed}"
    );

    // Carried slot 175 cut in unblended (`weight == 1.0` immediately).
    let car_weight = app
        .world()
        .get::<AnimationPlayer>(car_player)
        .unwrap()
        .animation(n_175)
        .unwrap()
        .weight();
    assert!(
        (car_weight - 1.0).abs() < 1e-4,
        "carried weight {car_weight}"
    );

    // Defending slot 55 at seek 1.55 s (< 1.6 s) still plays; at seek 1.65 s (>= 1.6 s) ends
    // WITHOUT inserting `ClipEnded` (so `stance` blends back over 0.15 s).
    app.world_mut()
        .get_mut::<AnimationPlayer>(def_player)
        .unwrap()
        .animation_mut(n_55)
        .unwrap()
        .seek_to(1.55);
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    assert!(app.world().get::<ScriptClip>(def_npc).is_some());

    app.world_mut()
        .get_mut::<AnimationPlayer>(def_player)
        .unwrap()
        .animation_mut(n_55)
        .unwrap()
        .seek_to(1.65);
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    assert!(app.world().get::<ScriptClip>(def_npc).is_none());
    assert!(app.world().get::<ClipEnded>(def_npc).is_none());

    // Non-defending slot 172 finished -> inserts `ClipEnded` so `stance` blends over 0.05 s.
    // `Time<Virtual>` clamps each step to 0.25 s; 5 steps of 0.2 s = 1.0 s (> 2.0 / 2.7 s).
    app.world_mut()
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_millis(200),
        ));
    for _ in 0..5 {
        app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
        app.update();
    }
    app.world_mut()
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::ZERO,
        ));
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    assert!(app.world().get::<ScriptClip>(pick_npc).is_none());
    assert!(app.world().get::<ClipEnded>(pick_npc).is_some());

    // Run `stance` and advance 25 ms: weight of idle is `0.025 / 0.05 = 0.5` (not `0.025 / 0.15`).
    app.world_mut().run_system_once(stance).ok();
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(25));
    app.world_mut().run_system_once(advance_transitions).ok();
    let idle_weight = app
        .world()
        .get::<AnimationPlayer>(pick_player)
        .unwrap()
        .animation(n_idle)
        .unwrap()
        .weight();
    assert!(
        (idle_weight - 0.5).abs() < 1e-3,
        "expected 0.05 s stand-back blend (0.5 at 25 ms), got {idle_weight}"
    );
    assert!(app.world().get::<ClipEnded>(pick_npc).is_none());
}

#[test]
fn set_trigger_state_ignores_unregistered_and_updates_patchless_and_obj_triggers() {
    let op = |tag, value| Operand { tag, value };
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<Heights>()
        .init_resource::<crate::scripts::ObjStates>()
        .add_message::<crate::forge_elements::Signal>()
        .add_message::<sfx::Play>()
        .insert_resource(bare_npcs())
        .add_systems(Update, script_states);

    // 1. Unregistered trigger: `SetTriggerState` changes neither `locked` nor `opened`.
    app.world_mut()
        .resource_mut::<crate::scripts::ObjStates>()
        .0
        .push(crate::scripts::ObjState {
            name: "unregistered_tr".into(),
            barred: Some(true),
            open: Some(true),
            signal: false,
            trigger: true,
        });
    app.update();
    let npcs = app.world().resource::<Npcs>();
    assert!(!npcs.locked.contains("unregistered_tr"));
    assert!(!npcs.opened.contains("unregistered_tr"));

    // 2. Patchless `CreateTrigger` registers in `Npcs.registered`; `CreateObj` with `_09` also
    // registers; subsequent `SetTriggerState` updates both.
    let create_tr = Record {
        kind: CREATE_TRIGGER,
        body: Body::Operands(vec![op(0x01, Value::Str("patchless_tr".into()))]),
    };
    let create_obj = Record {
        kind: CREATE_OBJ,
        body: Body::Operands(vec![
            op(0x01, Value::Str("door_obj".into())),
            op(0x02, Value::I32(100)),
            op(0x04, Value::I32x3([10, 10, 0])),
            op(TRIGGER, Value::Str("obj_tr".into())),
        ]),
    };
    app.world_mut()
        .resource_mut::<Npcs>()
        .add_triggers(&[&create_tr], 64);
    app.world_mut()
        .resource_mut::<Npcs>()
        .registered
        .insert("obj_tr".into());
    let _ = create_obj;

    app.world_mut()
        .resource_mut::<crate::scripts::ObjStates>()
        .0
        .extend([
            crate::scripts::ObjState {
                name: "patchless_tr".into(),
                barred: Some(true),
                open: Some(true),
                signal: false,
                trigger: true,
            },
            crate::scripts::ObjState {
                name: "obj_tr".into(),
                barred: Some(true),
                open: Some(true),
                signal: false,
                trigger: true,
            },
        ]);
    app.update();
    let npcs = app.world().resource::<Npcs>();
    assert!(npcs.locked.contains("patchless_tr") && npcs.opened.contains("patchless_tr"));
    assert!(npcs.locked.contains("obj_tr") && npcs.opened.contains("obj_tr"));
}

#[test]
fn npc_queued_walk_drops_to_walk_speed_after_first_research_while_hero_keeps_running() {
    let mut tick = WorldTick::default();
    tick.gather(0.2);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(tick)
        .insert_resource(Heights::house())
        .insert_resource(hero::Hero::new(
            String::new(),
            [String::new(), String::new(), String::new()],
            Vec3::ZERO,
        ))
        .add_message::<sfx::Play>()
        .add_systems(Update, (take_steps, take_hero_steps));

    let target = Vec3::new(2000.0, 0.0, 0.0);
    let npc = app
        .world_mut()
        .spawn((
            Transform::default(),
            ai::Mind::new(Vec3::ZERO, 0x1, (false, true), None, [70.0, 180.0], (76, 3)),
            ScriptQueue(
                [Queued::Walk {
                    to: target,
                    onto: None,
                    orders: 0,
                    noted: Vec3::ZERO,
                    strolls: false,
                }]
                .into(),
            ),
        ))
        .id();
    let hero_ent = app
        .world_mut()
        .spawn((
            hero::Body::standing(),
            Transform::default(),
            ScriptQueue(
                [Queued::Walk {
                    to: target,
                    onto: None,
                    orders: 0,
                    noted: Vec3::ZERO,
                    strolls: false,
                }]
                .into(),
            ),
        ))
        .id();

    // Tick 1: NPC starts running at `mind.run` (180.0), hero starts running (`Gait::Run`).
    app.update();
    let w1 = app.world().get::<Walk>(npc).unwrap();
    assert!(w1.runs() && (w1.speed - 180.0).abs() < 1e-4);
    assert_eq!(app.world().resource::<hero::Hero>().gait, hero::Gait::Run);

    // Tick 2 before any re-search: NPC still runs.
    app.update();
    let w2 = app.world().get::<Walk>(npc).unwrap();
    assert!(w2.runs() && (w2.speed - 180.0).abs() < 1e-4);

    // First path re-search happens (`mark_searched()`): next tick drops NPC to walk (`!runs`,
    // `speed == mind.speed` 70.0) while hero stays at `Gait::Run`.
    app.world_mut()
        .get_mut::<Walk>(npc)
        .unwrap()
        .mark_searched();
    app.update();
    let w3 = app.world().get::<Walk>(npc).unwrap();
    assert!(!w3.runs() && (w3.speed - 70.0).abs() < 1e-4);
    assert_eq!(app.world().resource::<hero::Hero>().gait, hero::Gait::Run);
    assert!(app.world().get::<ScriptQueue>(hero_ent).is_some());
}

#[test]
fn script_states_plays_container_open_and_close_sounds_and_obeys_low_sound() {
    let mut npcs = bare_npcs();
    npcs.registered.insert("chest_tr".into());
    npcs.named.insert("chest_obj".into(), "chest_tr".into());

    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<Heights>()
        .init_resource::<crate::scripts::ObjStates>()
        .add_message::<crate::forge_elements::Signal>()
        .add_message::<sfx::Play>()
        .insert_resource(npcs)
        .add_systems(Update, script_states);
    let chest = app
        .world_mut()
        .spawn(crate::containers::Container::new(
            5200,
            Handle::default(),
            (None, Some("chest_tr".into())),
            0,
            false,
        ))
        .id();

    // `SetObjState` open -> profile 605 group `OPEN`, then `SetTriggerState` close -> group `CLOSE`.
    app.world_mut()
        .resource_mut::<crate::scripts::ObjStates>()
        .0
        .extend([
            crate::scripts::ObjState {
                name: "chest_obj".into(),
                barred: None,
                open: Some(true),
                signal: false,
                trigger: false,
            },
            crate::scripts::ObjState {
                name: "chest_tr".into(),
                barred: None,
                open: Some(false),
                signal: false,
                trigger: true,
            },
        ]);
    app.update();
    let played: Vec<_> = app
        .world_mut()
        .resource_mut::<bevy::prelude::Messages<sfx::Play>>()
        .drain()
        .map(|p| (p.sound, p.at, p.rate))
        .collect();
    assert_eq!(
        played,
        vec![
            (
                sfx::Of::Profile(605, sfx::OPEN),
                Some(chest),
                (0.45, sfx::Roll::Tenths),
            ),
            (
                sfx::Of::Profile(605, sfx::CLOSE),
                Some(chest),
                (0.45, sfx::Roll::Tenths),
            ),
        ]
    );

    // At `SOUNDQUALITY == 0` (`low_sound`), no sound plays (`0x695865`).
    let mut settings = crate::settings::Settings::default();
    settings.sound.quality = 0;
    app.insert_resource(settings);
    app.world_mut()
        .resource_mut::<crate::scripts::ObjStates>()
        .0
        .push(crate::scripts::ObjState {
            name: "chest_tr".into(),
            barred: None,
            open: Some(true),
            signal: false,
            trigger: true,
        });
    app.update();
    assert!(
        app.world_mut()
            .resource_mut::<bevy::prelude::Messages<sfx::Play>>()
            .drain()
            .next()
            .is_none()
    );
}

#[test]
fn slot_clip_and_hero_script_clip_resolve_stand_ins_and_174_to_173() {
    // `0x4118B0` and `0x593320` (#6766, #6764): lacking `79..=153` resolves `89 -> 84 -> 79`
    // as a stand-in (suppressing `motions::Factors`), and lacking `174` resolves `173` as a
    // normal non-stand-in (keeping `motions::Factors`).
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        bevy::animation::AnimationPlugin,
    ))
    .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        Duration::ZERO,
    ))
    .init_asset::<Gltf>()
    .init_resource::<hero::GameSpeed>()
    .init_resource::<crate::motions::Factors>()
    .init_resource::<WorldTick>()
    .init_resource::<crowd::Nearest>()
    .add_message::<ArtHit>()
    .add_systems(Update, script_clips);

    let mut anim = AnimationClip::default();
    anim.set_duration(2.0);
    let h_idle = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(anim.clone());
    let h_84 = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(anim.clone());
    let h_173 = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(anim);
    app.world_mut()
        .resource_mut::<crate::motions::Factors>()
        .insert_for_test(h_84.id(), 1.5);
    app.world_mut()
        .resource_mut::<crate::motions::Factors>()
        .insert_for_test(h_173.id(), 1.5);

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
        animations: vec![h_84.clone(), h_173.clone()],
        named_animations: [
            ("ATK_1H".into(), h_84.clone()),
            ("DIE_A".into(), h_173.clone()),
        ]
        .into_iter()
        .collect(),
        source: None,
    });

    let mut npcs = bare_npcs();
    npcs.slots.insert(
        "m.glb".into(),
        motions::Slots::of([(84, "ATK_1H"), (173, "DIE_A")]),
    );
    app.insert_resource(npcs);

    // Check `hero::Clips::script_clip` directly on lacking `104` (stand-in `84`) and `174` (`173`).
    let mut hero_graph = AnimationGraph::new();
    let hero_idle = hero_graph.add_clip(h_idle.clone(), 1.0, hero_graph.root);
    let hero_graph = app
        .world_mut()
        .resource_mut::<Assets<AnimationGraph>>()
        .add(hero_graph);
    let mut hero_clips =
        hero::Clips::played_by(Entity::PLACEHOLDER).with_graph(hero_graph, hero_idle);
    app.world_mut()
        .resource_scope(|world, gltfs: bevy::prelude::Mut<Assets<Gltf>>| {
            world.resource_scope(
                |world, mut graphs: bevy::prelude::Mut<Assets<AnimationGraph>>| {
                    let data = world.resource::<Npcs>();
                    let (_, clip_104, stand_in_104) = hero_clips
                        .script_clip(104, "m.glb", &gltf, data, (&gltfs, &mut graphs))
                        .expect("slot 104 resolves to stand-in 84");
                    assert_eq!(clip_104, h_84);
                    assert!(stand_in_104);
                    let (_, clip_174, stand_in_174) = hero_clips
                        .script_clip(174, "m.glb", &gltf, data, (&gltfs, &mut graphs))
                        .expect("slot 174 resolves to 173");
                    assert_eq!(clip_174, h_173);
                    assert!(!stand_in_174);
                },
            );
        });

    // Check NPC `script_clips`: lacking slot `104` suppresses `1.5` factor (`1.0`); lacking `174`
    // falls back to `173` (non-stand-in) and applies `1.5`.
    let spawn_npc = |world: &mut bevy::prelude::World, slot: u16| {
        let mut graph = AnimationGraph::new();
        let root = graph.root;
        let idle = graph.add_clip(h_idle.clone(), 1.0, root);
        let idle_again = graph.add_clip(h_idle.clone(), 1.0, root);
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
            attacks: Vec::new(),
            dying: Vec::new(),
            scripted: HashMap::new(),
            layered: None,
        };
        let npc_ent = world
            .spawn((
                Npc {
                    gltf: gltf.clone(),
                    model: "m.glb".into(),
                    names: ClipNames::default(),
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
                },
                ScriptClip::played(slot, 1),
            ))
            .id();
        (npc_ent, player_ent)
    };
    let (npc_104, player_104) = spawn_npc(app.world_mut(), 104);
    let (npc_174, player_174) = spawn_npc(app.world_mut(), 174);

    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();

    let speed_of = |app: &App, npc_ent: Entity, player_ent: Entity| {
        let (node, _) = app
            .world()
            .get::<ScriptClip>(npc_ent)
            .unwrap()
            .playing
            .clone()
            .unwrap();
        app.world()
            .get::<AnimationPlayer>(player_ent)
            .unwrap()
            .animation(node)
            .unwrap()
            .speed()
    };
    assert!((speed_of(&app, npc_104, player_104) - 1.0).abs() < 1e-4);
    assert!((speed_of(&app, npc_174, player_174) - 1.5).abs() < 1e-4);
}

#[test]
fn dying_with_pending_cast_parry_or_fidget_plays_dying_clip_not_script_clip() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        bevy::animation::AnimationPlugin,
    ))
    .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        Duration::from_millis(50),
    ))
    .init_asset::<Gltf>()
    .init_resource::<hero::GameSpeed>()
    .init_resource::<DyingDice>()
    .init_resource::<crate::motions::Factors>()
    .init_resource::<WorldTick>()
    .init_resource::<crowd::Nearest>()
    .add_message::<ArtHit>()
    .add_systems(Update, (die, script_clips, stance).chain());

    let mut clip_asset = AnimationClip::default();
    clip_asset.set_duration(1.5);
    let h_idle = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(clip_asset.clone());
    let h_die = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(clip_asset.clone());
    let h_flat = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(clip_asset.clone());
    let h_cast = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(clip_asset.clone());
    let h_parry = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(clip_asset.clone());
    let h_fidget = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(clip_asset.clone());
    let h_shaddar = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(clip_asset);

    let mut graph = AnimationGraph::new();
    let root = graph.root;
    let n_idle = graph.add_clip(h_idle, 1.0, root);
    let n_idle_again = graph.add_clip(Handle::default(), 1.0, root);
    let n_die = graph.add_clip(h_die, 1.0, root);
    let n_flat = graph.add_clip(h_flat.clone(), 1.0, root);
    let n_cast = graph.add_clip(h_cast.clone(), 1.0, root);
    let n_parry = graph.add_clip(h_parry.clone(), 1.0, root);
    let n_fidget = graph.add_clip(h_fidget.clone(), 1.0, root);
    let n_shaddar = graph.add_clip(h_shaddar.clone(), 1.0, root);
    let graph_handle = app
        .world_mut()
        .resource_mut::<Assets<AnimationGraph>>()
        .add(graph);

    let mut npcs = bare_npcs();
    npcs.slots.insert(
        "gob.glb".into(),
        motions::Slots::of([
            (84, "GBWR_ATTACK_1H_A"),
            (54, "DEF_1H"),
            (180, "FUN_BH"),
            (173, "GBWR_DYING_A"),
            (228, "GBWR_DYING_C"),
            (163, "SHAD_HELD"),
        ]),
    );
    app.insert_resource(npcs);

    let spawn = |world: &mut bevy::prelude::World,
                 creature: u32,
                 initial_main: AnimationNodeIndex,
                 dies: Dies,
                 clip: ScriptClip| {
        let mut player = AnimationPlayer::default();
        let mut transitions = AnimationTransitions::new();
        transitions
            .play(&mut player, initial_main, Duration::ZERO)
            .repeat();
        let player_ent = world
            .spawn((
                player,
                transitions,
                AnimationGraphHandle(graph_handle.clone()),
            ))
            .id();
        let scripted = HashMap::from([
            (84, (n_cast, h_cast.clone(), false)),
            (54, (n_parry, h_parry.clone(), false)),
            (180, (n_fidget, h_fidget.clone(), false)),
            (228, (n_flat, h_flat.clone(), false)),
            (163, (n_shaddar, h_shaddar.clone(), false)),
        ]);
        let clips = Clips {
            graph: graph_handle.clone(),
            idle: n_idle,
            walk: None,
            run: None,
            fly: None,
            stance: None,
            idle_again: n_idle_again,
            stance_again: None,
            talk: None,
            fun: [None; 4],
            attacks: Vec::new(),
            dying: vec![(173, n_die)],
            scripted,
            layered: None,
        };
        let mind = ai::Mind::new(
            Vec3::ZERO,
            0x1,
            (false, false),
            None,
            [70.0, 180.0],
            (creature, 8),
        );
        let npc_ent = world
            .spawn((
                Npc {
                    gltf: Handle::default(),
                    model: "gob.glb".into(),
                    names: ClipNames::default(),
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
                },
                mind,
                crowd::InTheWay::of(0, 0, None),
                dies,
                clip,
            ))
            .id();
        (npc_ent, player_ent)
    };

    // 1. Goblin Shaman (127) dies with an unstarted cast clip (slot 84) + Casting.
    let (shaman, shaman_player) = spawn(
        app.world_mut(),
        127,
        n_idle,
        Dies::default(),
        ScriptClip::casting(84, 0.5, 1.0),
    );
    app.world_mut()
        .entity_mut(shaman)
        .insert(crate::creature_casts::Casting::new(
            53,
            0,
            Entity::PLACEHOLDER,
            Vec3::ZERO,
        ));

    // 2. NPC dies with a pending parry clip (ticks: true, playing: None).
    let (parrier, parrier_player) = spawn(
        app.world_mut(),
        76,
        n_idle,
        Dies::default(),
        ScriptClip::parry(54),
    );

    // 3. NPC dies with a pending fidget clip (ticks: true, playing: None).
    let (fidgeter, fidgeter_player) = spawn(
        app.world_mut(),
        76,
        n_idle,
        Dies::default(),
        ScriptClip::fidget(180),
    );

    // 4. NPC dies while already playing a dying clip (slot 228): keeps slot 228.
    let mut falling_clip = ScriptClip::fall(228);
    falling_clip.playing = Some((n_flat, h_flat.clone()));
    let (falling, falling_player) =
        spawn(app.world_mut(), 127, n_flat, Dies::default(), falling_clip);

    // 5. Already-played corpse receiving a stray unstarted cast clip: never overwrites dying clip.
    let (stray, stray_player) = spawn(
        app.world_mut(),
        127,
        n_die,
        Dies {
            played: true,
            ..Dies::default()
        },
        ScriptClip::casting(84, 0.5, 1.0),
    );

    // 6. Already-played dead Shaddar receiving script `PlayAnim 163`: still plays slot 163.
    let (_shaddar, shaddar_player) = spawn(
        app.world_mut(),
        SHADDAR,
        n_die,
        Dies {
            played: true,
            ..Dies::default()
        },
        ScriptClip::played(163, 1),
    );

    // 7. NPC dies mid-art (`playing: Some`, `hits: Some(vec![0.1])`, `Makes`): emits no ArtHit.
    let mut art_clip = ScriptClip::art(84, false, Some(1.0));
    art_clip.playing = Some((n_cast, h_cast.clone()));
    art_clip.hits = Some(vec![0.1]);
    let (artist, artist_player) = spawn(app.world_mut(), 127, n_cast, Dies::default(), art_clip);
    app.world_mut()
        .entity_mut(artist)
        .insert(crate::creature_arts::Makes::for_test(
            1059,
            Entity::PLACEHOLDER,
            false,
        ));

    // 8. Already-played corpse with a fading cast/art clip still attached (`playing: Some` while
    // `n_die` is active): `script_clips` emits neither `ClipActs` nor `ArtHit`.
    let mut fading_clip = ScriptClip::casting(84, 0.0, 1.0);
    fading_clip.playing = Some((n_cast, h_cast.clone()));
    fading_clip.hits = Some(vec![0.0]);
    let (fading, _fading_player) = spawn(
        app.world_mut(),
        127,
        n_die,
        Dies {
            played: true,
            ..Dies::default()
        },
        fading_clip,
    );

    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.15);
    app.update();
    app.update();

    let main_of = |app: &App, player: Entity| {
        app.world()
            .get::<AnimationTransitions>(player)
            .and_then(AnimationTransitions::get_main_animation)
    };
    assert_eq!(main_of(&app, shaman_player), Some(n_die));
    assert!(app.world().get::<ScriptClip>(shaman).is_none());
    assert!(
        app.world()
            .get::<crate::creature_casts::Casting>(shaman)
            .is_none()
    );
    assert!(app.world().get::<ClipActs>(shaman).is_none());

    assert_eq!(main_of(&app, parrier_player), Some(n_die));
    assert!(app.world().get::<ScriptClip>(parrier).is_none());

    assert_eq!(main_of(&app, fidgeter_player), Some(n_die));
    assert!(app.world().get::<ScriptClip>(fidgeter).is_none());

    assert_eq!(main_of(&app, falling_player), Some(n_flat));
    assert!(app.world().get::<Dies>(falling).unwrap().clipless);

    assert_eq!(main_of(&app, stray_player), Some(n_die));
    assert!(app.world().get::<ScriptClip>(stray).is_none());
    assert!(app.world().get::<ClipActs>(stray).is_none());

    assert_eq!(main_of(&app, shaddar_player), Some(n_shaddar));

    assert_eq!(main_of(&app, artist_player), Some(n_die));
    assert!(
        app.world()
            .get::<crate::creature_arts::Makes>(artist)
            .is_none()
    );
    assert!(app.world().get::<ScriptClip>(artist).is_none());
    assert!(app.world().get::<ClipActs>(fading).is_none());
    let hits: Vec<_> = app
        .world()
        .resource::<bevy::prelude::Messages<ArtHit>>()
        .iter_current_update_messages()
        .collect();
    assert!(hits.is_empty(), "dead NPC emitted ArtHit: {hits:?}");
}
