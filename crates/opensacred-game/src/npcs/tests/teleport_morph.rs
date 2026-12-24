//! Tests of `Teleport` `0x03` heading (`#6013`), `SetNPCState` `0x85` side precedence and
//! `Bloodlined` save round-trip (`#6019`), `SetNPCState`/`GroupState` tag precedence (`#6020`),
//! and dead-creature deferred `CreateObj`, dead `Morph`, and deferred `0x79` sparks (`#6021`).

use bevy::prelude::{AssetApp, AssetPlugin, Messages, MinimalPlugins};

use super::*;

fn empty_streamer() -> Streamer {
    Streamer::empty(std::sync::Arc::new(crate::sectors::Shared {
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
    }))
}

fn close_rotation(actual: Quat, expected: Quat) -> bool {
    actual.dot(expected).abs() > 0.999
}

#[test]
fn teleport_0x03_sets_heading_on_immediate_put_away_queued_put_and_queued_land() {
    let op = |tag, value| Operand { tag, value };
    let expected = hero::facing(heading(135.0));

    // 1. `Npcs::put_away` updates both `placement.heading` and `stood.heading` (#6013).
    let mut npcs = bare_npcs();
    npcs.placements.push(Placement {
        name: Some("scout".into()),
        started: true,
        cell: (100, 100),
        heading: 10.0,
        ..Placement::default()
    });
    npcs.kept.went.insert(
        0,
        Some(kept::Stood {
            cell: (100, 100),
            layer: 0,
            heading: 10.0,
            health: fight::Health {
                current: 50,
                most: 50,
                level: 1,
            },
            marked: false,
        }),
    );
    assert!(npcs.put_away("scout", (200, 300), 0, Some(135)));
    assert_eq!(npcs.placements[0].heading, 135.0);
    assert_eq!(
        npcs.kept.went.get(&0).and_then(|s| s.map(|s| s.heading)),
        Some(135.0)
    );

    // 2. Immediate NPC teleport (`script_records`) sets `transform.rotation`.
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_resource::<Heights>()
        .init_resource::<AreaChanges>()
        .init_resource::<Morphs>()
        .init_resource::<ScriptAttacks>()
        .init_resource::<crate::creature_casts::PendingCasts>()
        .init_resource::<fight::Experience>()
        .init_resource::<crate::scripts::WorldRecords>()
        .init_resource::<WorldTick>()
        .add_message::<crate::scripts::ScriptLine>()
        .add_message::<crate::scripts::Partikel>()
        .add_message::<crate::cast_sights::ScriptSights>()
        .add_message::<crate::pickup::Taken>()
        .add_message::<sfx::Play>()
        .insert_resource(empty_streamer())
        .insert_resource(bare_npcs())
        .add_systems(
            Update,
            (
                script_records,
                take_steps.after(script_records),
                take_hero_steps.after(script_records),
            ),
        );

    let immediate_npc = app
        .world_mut()
        .spawn((
            ScriptName("imm".into()),
            Transform::default(),
            ai::Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (76, 3)),
        ))
        .id();
    let queued_npc = app
        .world_mut()
        .spawn((
            ScriptName("qnpc".into()),
            Transform::default(),
            ai::Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (76, 3)),
        ))
        .id();
    let hero_ent = app
        .world_mut()
        .spawn((hero::Body::standing(), Transform::default()))
        .id();

    app.world_mut()
        .resource_mut::<crate::scripts::WorldRecords>()
        .0 = vec![
        Record {
            kind: TELEPORT,
            body: Body::Operands(vec![
                op(0x01, Value::Str("imm".into())),
                op(0x04, Value::I32x3([20, 30, 0])),
                op(0x03, Value::U16(135)),
            ]),
        },
        Record {
            kind: SET_ANIM_MODE,
            body: Body::Operands(Vec::new()),
        },
        Record {
            kind: TELEPORT,
            body: Body::Operands(vec![
                op(0x01, Value::Str("qnpc".into())),
                op(0x04, Value::I32x3([25, 35, 0])),
                op(0x03, Value::U16(135)),
            ]),
        },
        Record {
            kind: TELEPORT,
            body: Body::Operands(vec![
                op(0x01, Value::Str("HERO".into())),
                op(0x04, Value::I32x3([40, 50, 0])),
                op(0x03, Value::U16(135)),
            ]),
        },
        Record {
            kind: SET_PLAY_MODE,
            body: Body::Operands(Vec::new()),
        },
    ];
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    // Immediate NPC rotated on the first update.
    let imm_rot = app
        .world()
        .get::<Transform>(immediate_npc)
        .unwrap()
        .rotation;
    assert!(
        close_rotation(imm_rot, expected),
        "immediate NPC rotation {imm_rot:?} != {expected:?}"
    );
    // Second update runs the newly inserted `ScriptQueue` steps (`Queued::Put`, `Queued::Land`).
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    let qnpc_rot = app.world().get::<Transform>(queued_npc).unwrap().rotation;
    assert!(
        close_rotation(qnpc_rot, expected),
        "queued NPC rotation {qnpc_rot:?} != {expected:?}"
    );
    let hero_rot = app.world().get::<Transform>(hero_ent).unwrap().rotation;
    assert!(
        close_rotation(hero_rot, expected),
        "queued hero rotation {hero_rot:?} != {expected:?}"
    );
}

#[test]
fn set_npc_state_0x85_sets_side_2_before_0x0e_and_bloodlined_round_trips_in_doing() {
    let op = |tag, value| Operand { tag, value };

    // 1. Placement: `0x85` alone -> side 2; `0x85` + `0x0E` -> peaceful side 3.
    let mut alone = Placement {
        creature: (76, 0, 0),
        side: 3,
        ..Placement::default()
    };
    State::of(&[op(0x85, Value::Marker)], &[]).restate_flags(&mut alone);
    assert_eq!(alone.side, 2);
    assert_ne!(alone.creature.2 & crate::followers::RAISED, 0);

    let mut peaceful = Placement {
        creature: (76, 0, 0),
        side: 3,
        ..Placement::default()
    };
    State::of(&[op(0x85, Value::Marker), op(0x0E, Value::Marker)], &[])
        .restate_flags(&mut peaceful);
    assert_eq!(peaceful.side, 3);
    assert_ne!(peaceful.creature.2 & crate::followers::RAISED, 0);

    // 2. Live creature: `SetNPCState` with `0x85` + `0x0E` stays peaceful even after
    // `skins::bloodlines` runs, and `Doing` preserves `Bloodlined` across save/load without
    // re-spawning pentagram 866.
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_resource::<Heights>()
        .init_resource::<AreaChanges>()
        .init_resource::<Morphs>()
        .init_resource::<ScriptAttacks>()
        .init_resource::<crate::creature_casts::PendingCasts>()
        .init_resource::<fight::Experience>()
        .init_resource::<crate::scripts::WorldRecords>()
        .add_message::<crate::scripts::ScriptLine>()
        .add_message::<crate::scripts::Partikel>()
        .add_message::<crate::cast_sights::ScriptSights>()
        .add_message::<crate::pickup::Taken>()
        .insert_resource(empty_streamer())
        .insert_resource(bare_npcs())
        .add_systems(Update, script_records);

    let npc = app
        .world_mut()
        .spawn((
            ScriptName("raised_peaceful".into()),
            Transform::default(),
            GlobalTransform::default(),
            ai::Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (76, 3)),
        ))
        .id();
    app.world_mut()
        .resource_mut::<crate::scripts::WorldRecords>()
        .0 = vec![Record {
        kind: SET_NPC_STATE,
        body: Body::Operands(vec![
            op(0x01, Value::Str("raised_peaceful".into())),
            op(0x85, Value::Marker),
            op(0x0E, Value::Marker),
        ]),
    }];
    app.update();
    assert_eq!(app.world().get::<ai::Mind>(npc).unwrap().side, 3);
    assert_ne!(
        app.world().get::<ai::Mind>(npc).unwrap().flags & crate::followers::RAISED,
        0
    );

    // Save/load round-trip of `Bloodlined` via `Doing`.
    app.world_mut()
        .entity_mut(npc)
        .insert(crate::skins::Bloodlined);
    let doing = crate::doings::Doing::of(app.world(), npc).expect("has doing");
    let ron_str = ron::to_string(&doing).expect("serializes");
    let back: crate::doings::Doing = ron::from_str(&ron_str).expect("deserializes");
    let loaded = app
        .world_mut()
        .spawn((Transform::default(), GlobalTransform::default()))
        .id();
    back.give(app.world_mut(), loaded);
    assert!(
        app.world()
            .get::<crate::skins::Bloodlined>(loaded)
            .is_some()
    );
    assert_eq!(app.world().get::<ai::Mind>(loaded).unwrap().side, 3);
}

#[test]
fn set_npc_state_and_group_state_rises_last_wins_and_0x05_precedes_0x60() {
    let op = |tag, value| Operand { tag, value };

    // #6020: `0x6B` last wins; `-1` is the default no-op sentinel (`None`).
    assert_eq!(
        State::of(&[op(RISES, Value::I32(1)), op(RISES, Value::I32(0))], &[]).rises,
        Some(false)
    );
    assert_eq!(State::of(&[op(RISES, Value::I32(-1))], &[]).rises, None);
    assert_eq!(
        State::of(&[op(RISES, Value::I32(0)), op(RISES, Value::I32(2))], &[]).rises,
        Some(true)
    );
    assert_eq!(
        GroupState::of(&[op(RISES, Value::I32(1)), op(RISES, Value::I32(0))], &[]).rises,
        Some(false)
    );
    assert_eq!(
        GroupState::of(&[op(RISES, Value::I32(-1))], &[]).rises,
        None
    );

    // #6020: `[0x60 "s", 0x05 "d"]` applies `0x05` before `0x60`, keeping `See:s` and `SIGHT`.
    let state = State::of(
        &[
            op(ON_SIGHT, Value::Str("s".into())),
            op(ON_DEATH, Value::Str("d".into())),
        ],
        &[],
    );
    let mut placement = Placement::default();
    state.apply(&mut placement);
    assert_eq!(placement.on_death.sight(), Some("s"));
    assert_eq!(placement.on_death.take().as_deref(), Some("d"));
    assert_ne!(placement.creature.2 & minds::SIGHT, 0);
}

#[test]
fn deferred_create_obj_on_dead_creature_creates_once_and_fires_0x79_sparks_at_turn() {
    let op = |tag, value| Operand { tag, value };
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_resource::<Heights>()
        .init_resource::<AreaChanges>()
        .init_resource::<Morphs>()
        .init_resource::<ScriptAttacks>()
        .init_resource::<crate::creature_casts::PendingCasts>()
        .init_resource::<fight::Experience>()
        .init_resource::<crate::scripts::WorldRecords>()
        .init_resource::<WorldTick>()
        .add_message::<crate::scripts::ScriptLine>()
        .add_message::<crate::scripts::Partikel>()
        .add_message::<crate::cast_sights::ScriptSights>()
        .add_message::<crate::pickup::Taken>()
        .add_message::<sfx::Play>()
        .insert_resource(empty_streamer())
        .insert_resource(bare_npcs())
        .add_systems(Update, (script_records, take_steps.after(script_records)));

    // Spawn a dead named creature (`With<Dies>`).
    let dead_actor = app
        .world_mut()
        .spawn((
            ScriptName("dead_actor".into()),
            Transform::default(),
            Dies::fallen(),
        ))
        .id();

    let obj_rec = Record {
        kind: CREATE_OBJ,
        body: Body::Operands(vec![
            op(0x01, Value::Str("obj_once".into())),
            op(0x01, Value::Str("dead_actor".into())),
            op(0x02, Value::I32(6001)),
            op(0x04, Value::I32x3([120, 220, 0])),
            op(0x54, Value::I32(0)),
            op(0x79, Value::I32x2([0x00FF00, 1])),
        ]),
    };

    app.world_mut()
        .resource_mut::<crate::scripts::WorldRecords>()
        .0 = vec![
        Record {
            kind: SET_ANIM_MODE,
            body: Body::Operands(Vec::new()),
        },
        obj_rec,
        Record {
            kind: SET_PLAY_MODE,
            body: Body::Operands(Vec::new()),
        },
    ];
    // First update with `WorldTick.seconds == None` runs `script_records` without advancing queues.
    app.world_mut().resource_mut::<WorldTick>().seconds = None;
    app.update();

    // Deferred onto `dead_actor`'s queue: not created immediately and no sparks emitted yet.
    assert!(app.world().resource::<Npcs>().placements.is_empty());
    let sparks_early: Vec<_> = app
        .world_mut()
        .resource_mut::<Messages<crate::scripts::Partikel>>()
        .drain()
        .collect();
    assert!(sparks_early.is_empty());
    let q = app
        .world()
        .get::<ScriptQueue>(dead_actor)
        .expect("queued onto dead_actor");
    assert_eq!(q.0.len(), 2, "expected Queued::Make + Queued::Partikel");
    assert!(matches!(q.0[0], Queued::Make(_)));
    assert!(matches!(q.0[1], Queued::Partikel { .. }));

    // Next tick pops `Queued::Make` into `WorldRecords`; sparks still wait for the next step.
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    assert_eq!(
        app.world()
            .resource::<crate::scripts::WorldRecords>()
            .0
            .len(),
        1
    );
    assert!(
        app.world_mut()
            .resource_mut::<Messages<crate::scripts::Partikel>>()
            .drain()
            .next()
            .is_none()
    );
    // Following tick runs the popped `CreateObj` (now outside anim mode) and pops `Queued::Partikel`.
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    let sparks_at_turn: Vec<_> = app
        .world_mut()
        .resource_mut::<Messages<crate::scripts::Partikel>>()
        .drain()
        .collect();
    assert_eq!(sparks_at_turn.len(), 1);
    assert_eq!(sparks_at_turn[0].cell, Some((120, 220)));
    assert_eq!(sparks_at_turn[0].variant, 1);
    assert_eq!(sparks_at_turn[0].colour, 0xFF00_FF00);
}

#[test]
fn morph_on_dead_creature_remakes_it_dead_in_slot_173() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Gltf>()
        .init_asset::<GltfNode>()
        .init_asset::<WorldAsset>()
        .init_asset::<Image>()
        .init_asset::<AnimationGraph>()
        .init_resource::<Heights>()
        .init_resource::<buildings::Buildings>()
        .init_resource::<fight::Experience>()
        .init_resource::<drops::Survival>()
        .init_resource::<Morphs>()
        .insert_resource(empty_streamer());

    let (makers, slots) = soldiers();
    let mut npcs = bare_npcs();
    npcs.makers = makers;
    npcs.slots = slots;
    let placement = Placement {
        name: Some("fallen_one".into()),
        model: "models/soldier.glb".into(),
        creature: (279, 0, 0),
        class: 3,
        cell: (3200, 2500),
        ..Placement::default()
    };
    npcs.placements.push(placement.clone());
    app.insert_resource(npcs);
    app.add_systems(Update, morph);

    let dead = app
        .world_mut()
        .spawn((
            ScriptName("fallen_one".into()),
            Transform::from_translation(iso::ground(3200.5, 2500.5)),
            fight::Health {
                current: 0,
                most: 100,
                level: 5,
            },
            Dies {
                choice: 2,
                lain: 3.5,
                ..Dies::fallen()
            },
            Stashed {
                mind: ai::Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (279, 3)),
                way: crowd::InTheWay::of(0, 0, None),
                lain: 3.5,
            },
            Corpse {
                creature: 279,
                class: 3,
                dialogue: false,
                level: None,
                hostile: false,
                flags: 0,
                spell: 0,
            },
            Remakes(Box::new(placement)),
        ))
        .id();

    app.world_mut().resource_mut::<Morphs>().0.push(Morph {
        name: "fallen_one".into(),
        creature: 276,
        level: Morphed::Reset,
        stated: Vec::new(),
    });
    app.update();

    // Old dead entity was stripped to its look (`models::linger`); new entity spawned with type
    // 276, `Dies` in slot 173 (`choice = 0`, `fallen = true`, `lain` kept), and `health.current == 0`.
    assert!(app.world().get::<ScriptName>(dead).is_none());
    assert!(app.world().get::<Dies>(dead).is_none());
    let mut query = app
        .world_mut()
        .query::<(Entity, &ScriptName, &Dies, &fight::Health, &ai::Mind)>();
    let found: Vec<_> = query.iter(app.world()).collect();
    assert_eq!(found.len(), 1);
    let (made, name, dies, health, mind) = found[0];
    assert_ne!(made, dead);
    assert_eq!(name.0, "fallen_one");
    assert_eq!(mind.creature, 276);
    assert!(dies.fallen);
    assert_eq!(dies.choice, 0);
    assert!((dies.lain - 3.5).abs() < f32::EPSILON);
    assert_eq!(health.current, 0);
}
