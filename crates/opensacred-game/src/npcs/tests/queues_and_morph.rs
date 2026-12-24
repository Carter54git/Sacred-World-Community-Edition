//! Tests of queued walk strike/attack waits and hero `Wait`/`PlayAnim`/`CallFunktion` queues
//! (`#6053`), dead-creature queue steps (`#6056`), immediate `Morph` rider dismount (`#6057`),
//! deferred `CreateObj` `0x79` floor preservation (`#6058`), and queued `Teleport` kind-9
//! building-interior wait and follower/mount sync (`#6059`).

use bevy::prelude::{AssetApp, AssetPlugin, MinimalPlugins};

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

#[test]
fn queued_walks_wait_on_strikes_and_hero_queue_steps_wait_play_anim_and_call_funktion() {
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
        .init_resource::<crate::scripts::Due>()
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

    let mut fighter_mind = ai::Mind::new(
        Vec3::ZERO,
        0x1,
        (false, false),
        None,
        [70.0, 180.0],
        (76, 2),
    );
    assert!(fighter_mind.send_at_hero());
    let fighter = app
        .world_mut()
        .spawn((
            ScriptName("fighter".into()),
            Transform::default(),
            fighter_mind,
            fight::Health {
                current: 50,
                most: 50,
                level: 1,
            },
        ))
        .id();
    let striker = app
        .world_mut()
        .spawn((
            ScriptName("striker".into()),
            Transform::default(),
            ai::Mind::new(Vec3::ZERO, 0x1, (false, true), None, [70.0, 180.0], (76, 3)),
            Strikes::at(fighter, 0),
        ))
        .id();
    let hero_ent = app
        .world_mut()
        .spawn((
            hero::Body::standing(),
            Transform::default(),
            crate::attack::Attack::ordered(fighter),
            ScriptQueue(
                [Queued::Walk {
                    to: iso::ground(20.5, 20.5),
                    onto: Some(None),
                    orders: 0,
                    noted: Vec3::ZERO,
                    strolls: false,
                }]
                .into(),
            ),
        ))
        .id();

    // Queue a walk onto `striker`, plus `Wait`, `PlayAnim`, `PlayAnim` and `CallFunktion` onto
    // `HERO`.
    app.world_mut()
        .resource_mut::<crate::scripts::WorldRecords>()
        .0 = vec![
        Record {
            kind: SET_ANIM_MODE,
            body: Body::Operands(Vec::new()),
        },
        Record {
            kind: NPC_GOTO,
            body: Body::Operands(vec![
                op(0x01, Value::Str("striker".into())),
                op(0x04, Value::I32x3([20, 20, 0])),
            ]),
        },
        Record {
            kind: WAIT,
            body: Body::Operands(vec![
                op(0x01, Value::Str("HERO".into())),
                op(0x01, Value::Str("fighter".into())),
                op(0x59, Value::Marker),
            ]),
        },
        Record {
            kind: PLAY_ANIM,
            body: Body::Operands(vec![
                op(0x01, Value::Str("HERO".into())),
                op(0x0B, Value::I32(53)),
            ]),
        },
        Record {
            kind: PLAY_ANIM,
            body: Body::Operands(vec![
                op(0x01, Value::Str("HERO".into())),
                op(0x0B, Value::I32(54)),
            ]),
        },
        Record {
            kind: crate::scripts::CALL_FUNCTION,
            body: Body::Operands(vec![
                op(0x01, Value::Str("hero_after".into())),
                op(0x01, Value::Str("HERO".into())),
            ]),
        },
        Record {
            kind: SET_PLAY_MODE,
            body: Body::Operands(Vec::new()),
        },
    ];

    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    // Both `striker` (carrying `Strikes`) and `hero_ent` (carrying `Attack`) waited without
    // issuing their walk orders (`0x59A885`).
    assert!(app.world().get::<Walk>(striker).is_none());
    assert!(!app.world().get::<hero::Body>(hero_ent).unwrap().ordered());

    // Clear `Strikes` on NPC and `Attack` on hero: NPC starts walking; move hero onto the walk's
    // target so the hero advances into `Queued::Wait` against `fighter`.
    app.world_mut().entity_mut(striker).remove::<Strikes>();
    app.world_mut()
        .entity_mut(hero_ent)
        .remove::<crate::attack::Attack>();
    app.world_mut()
        .get_mut::<Transform>(hero_ent)
        .unwrap()
        .translation = iso::ground(20.5, 20.5);
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    assert!(app.world().get::<Walk>(striker).is_some());
    // Hero popped `Queued::Walk` on arrival; next tick tests `Queued::Wait` while `fighter`
    // fights.
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    assert!(app.world().get::<ScriptClip>(hero_ent).is_none());
    assert!(app.world().resource::<crate::scripts::Due>().0.is_empty());

    // Stop `fighter`: `Wait` finishes, then `PlayAnim 53` inserts `ScriptClip(53)`.
    app.world_mut().get_mut::<ai::Mind>(fighter).unwrap().stop();
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    assert_eq!(
        app.world()
            .get::<ScriptClip>(hero_ent)
            .map(ScriptClip::slot),
        Some(53)
    );
    // Second `PlayAnim 54` waits while `ScriptClip(53)` is still active (`0x59E151`).
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    assert_eq!(
        app.world()
            .get::<ScriptClip>(hero_ent)
            .map(ScriptClip::slot),
        Some(53)
    );
    assert!(app.world().resource::<crate::scripts::Due>().0.is_empty());

    // Once clip 53 finishes, clip 54 starts, then `CallFunktion` pushes `"hero_after"` to `Due`.
    app.world_mut().entity_mut(hero_ent).remove::<ScriptClip>();
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    assert_eq!(
        app.world()
            .get::<ScriptClip>(hero_ent)
            .map(ScriptClip::slot),
        Some(54)
    );
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    assert_eq!(
        app.world().resource::<crate::scripts::Due>().0,
        ["hero_after"]
    );
    assert!(app.world().get::<ScriptQueue>(hero_ent).is_none());
}

#[test]
fn dead_creatures_queue_and_step_walk_cast_phase_carry_and_teleport() {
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

    let dead = app
        .world_mut()
        .spawn((
            ScriptName("dead_actor".into()),
            Transform::from_translation(Vec3::ZERO),
            Dies::fallen(),
            Stashed {
                mind: ai::Mind::new(Vec3::ZERO, 0x1, (false, true), None, [70.0, 180.0], (76, 2)),
                way: crowd::InTheWay::of(0, 0, None),
                lain: 0.0,
            },
        ))
        .id();
    let prop = app
        .world_mut()
        .spawn((ScriptName("carried_prop".into()), Transform::default()))
        .id();

    app.world_mut()
        .resource_mut::<crate::scripts::WorldRecords>()
        .0 = vec![
        Record {
            kind: SET_ANIM_MODE,
            body: Body::Operands(Vec::new()),
        },
        Record {
            kind: NPC_GOTO,
            body: Body::Operands(vec![
                op(0x01, Value::Str("dead_actor".into())),
                op(0x04, Value::I32x3([30, 30, 0])),
            ]),
        },
        Record {
            kind: ATTACK,
            body: Body::Operands(vec![
                op(0x01, Value::Str("dead_actor".into())),
                op(0x04, Value::I32x3([32, 32, 0])),
                op(ART, Value::Str("ECS_TELEPORT".into())),
            ]),
        },
        Record {
            kind: ATTACK,
            body: Body::Operands(vec![
                op(0x01, Value::Str("dead_actor".into())),
                op(0x04, Value::I32x3([35, 35, 0])),
                op(ART, Value::Str("ECS_METEOR".into())),
            ]),
        },
        Record {
            kind: PLAY_ANIM,
            body: Body::Operands(vec![
                op(0x01, Value::Str("dead_actor".into())),
                op(0x01, Value::Str("carried_prop".into())),
                op(0x0B, Value::I32(255)),
            ]),
        },
        Record {
            kind: TELEPORT,
            body: Body::Operands(vec![
                op(0x01, Value::Str("dead_actor".into())),
                op(0x04, Value::I32x3([40, 45, 0])),
            ]),
        },
        Record {
            kind: SET_PLAY_MODE,
            body: Body::Operands(Vec::new()),
        },
    ];

    app.world_mut().resource_mut::<WorldTick>().seconds = None;
    app.update();
    let q = app
        .world()
        .get::<ScriptQueue>(dead)
        .expect("all 5 steps queued onto dead_actor");
    assert_eq!(q.0.len(), 5);
    assert!(matches!(q.0[0], Queued::Walk { .. }));
    assert!(matches!(q.0[1], Queued::Phase { .. }));
    assert!(matches!(q.0[2], Queued::Cast { .. }));
    assert!(matches!(q.0[3], Queued::Carry { .. }));
    assert!(matches!(q.0[4], Queued::Put { .. }));

    // Dead `Walk` counts `QUEUED_ORDERS` (5) ticks without inserting `Walk`, dropping on tick 6.
    for tick in 1..=5 {
        app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
        app.update();
        assert!(app.world().get::<Walk>(dead).is_none());
        assert!(
            matches!(
                app.world().get::<ScriptQueue>(dead).unwrap().0.front(),
                Some(Queued::Walk { .. })
            ),
            "walk dropped prematurely at tick {tick}"
        );
    }
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    assert!(matches!(
        app.world().get::<ScriptQueue>(dead).unwrap().0.front(),
        Some(Queued::Phase { .. })
    ));

    // Dead `Phase` takes 1 tick without inserting `Phase` (`begun` set on tick 1, popped on tick 2).
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    assert!(
        app.world()
            .get::<crate::script_attacks::Phase>(dead)
            .is_none()
    );
    assert!(matches!(
        app.world().get::<ScriptQueue>(dead).unwrap().0.front(),
        Some(Queued::Phase { begun: true, .. })
    ));
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    assert!(matches!(
        app.world().get::<ScriptQueue>(dead).unwrap().0.front(),
        Some(Queued::Cast { .. })
    ));

    // Dead `Cast` takes 1 tick without inserting `ScriptCast`.
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    assert!(
        app.world()
            .get::<crate::creature_casts::ScriptCast>(dead)
            .is_none()
    );
    assert!(matches!(
        app.world().get::<ScriptQueue>(dead).unwrap().0.front(),
        Some(Queued::Cast { begun: true, .. })
    ));
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    assert!(matches!(
        app.world().get::<ScriptQueue>(dead).unwrap().0.front(),
        Some(Queued::Carry { .. })
    ));

    // `Carry` runs at its turn, then `Teleport` moves `dead_actor` to (40, 45).
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    let _ = prop;
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    assert!(app.world().get::<ScriptQueue>(dead).is_none());
    let at = app.world().get::<Transform>(dead).unwrap().translation;
    assert_eq!(paths::cell_of(at.x, at.z), (40, 45));
}

#[test]
fn morph_dismounts_ridden_horse_at_once_both_queued_and_immediate() {
    let op = |tag, value| Operand { tag, value };
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Gltf>()
        .init_asset::<GltfNode>()
        .init_asset::<WorldAsset>()
        .init_asset::<Image>()
        .init_asset::<AnimationGraph>()
        .init_resource::<Heights>()
        .init_resource::<buildings::Buildings>()
        .init_resource::<AreaChanges>()
        .init_resource::<Morphs>()
        .init_resource::<ScriptAttacks>()
        .init_resource::<crate::creature_casts::PendingCasts>()
        .init_resource::<fight::Experience>()
        .init_resource::<drops::Survival>()
        .init_resource::<crate::scripts::WorldRecords>()
        .init_resource::<WorldTick>()
        .add_message::<crate::scripts::ScriptLine>()
        .add_message::<crate::scripts::Partikel>()
        .add_message::<crate::cast_sights::ScriptSights>()
        .add_message::<crate::pickup::Taken>()
        .insert_resource(empty_streamer());

    let (makers, slots) = soldiers();
    let mut npcs = bare_npcs();
    npcs.makers = makers;
    npcs.slots = slots;
    app.insert_resource(npcs);
    app.add_systems(Update, (script_records, morph.after(script_records)));

    // 1. Queued `Morph` under anim mode dismounts a hero rider and an NPC rider immediately on
    // record run (`0x4A15A0`), while the `Morph` itself waits in `ScriptQueue`.
    let hero_ent = app
        .world_mut()
        .spawn((hero::Body::standing(), Transform::default()))
        .id();
    let hero_horse = app
        .world_mut()
        .spawn((
            ScriptName("hero_horse".into()),
            Transform::from_translation(Vec3::new(100.0, 0.0, 100.0)),
            crate::riding::Horse { class: 1 },
            crate::riding::Ridden::by(hero_ent, Some(crowd::InTheWay::of(0, 0, None))),
            Steered(None),
        ))
        .id();
    app.world_mut()
        .entity_mut(hero_ent)
        .insert(crate::riding::Seat::Riding {
            horse: hero_horse,
            speeds: [70.0, 180.0],
            offset: Vec3::ZERO,
        });

    let mut npc_rider_mind = ai::Mind::new(
        Vec3::ZERO,
        0x1,
        (false, true),
        None,
        [70.0, 180.0],
        (279, 2),
    );
    npc_rider_mind.thinks.rides = true;
    let npc_rider = app
        .world_mut()
        .spawn((Transform::default(), npc_rider_mind))
        .id();
    let npc_horse = app
        .world_mut()
        .spawn((
            ScriptName("npc_horse".into()),
            Transform::from_translation(Vec3::new(200.0, 0.0, 200.0)),
            crate::riding::Horse { class: 1 },
            crate::riding::Ridden::by(npc_rider, Some(crowd::InTheWay::of(0, 0, None))),
            Steered(None),
        ))
        .id();
    app.world_mut()
        .entity_mut(npc_rider)
        .insert(crate::riding::Seat::Riding {
            horse: npc_horse,
            speeds: [70.0, 180.0],
            offset: Vec3::ZERO,
        });

    app.world_mut()
        .resource_mut::<crate::scripts::WorldRecords>()
        .0 = vec![
        Record {
            kind: SET_ANIM_MODE,
            body: Body::Operands(Vec::new()),
        },
        Record {
            kind: MORPH,
            body: Body::Operands(vec![
                op(0x01, Value::Str("hero_horse".into())),
                op(0x02, Value::I32(276)),
            ]),
        },
        Record {
            kind: MORPH,
            body: Body::Operands(vec![
                op(0x01, Value::Str("npc_horse".into())),
                op(0x02, Value::I32(276)),
            ]),
        },
        Record {
            kind: SET_PLAY_MODE,
            body: Body::Operands(Vec::new()),
        },
    ];
    app.update();

    // Both riders were thrown off immediately, `InTheWay` restored on both horses, and both
    // horses still hold their queued `Morph` step.
    assert!(app.world().get::<crate::riding::Seat>(hero_ent).is_none());
    assert!(
        app.world()
            .get::<crate::riding::Ridden>(hero_horse)
            .is_none()
    );
    assert!(app.world().get::<crowd::InTheWay>(hero_horse).is_some());
    assert!(app.world().get::<ScriptQueue>(hero_horse).is_some());

    assert!(app.world().get::<crate::riding::Seat>(npc_rider).is_none());
    assert!(!app.world().get::<ai::Mind>(npc_rider).unwrap().thinks.rides);
    assert!(
        app.world()
            .get::<crate::riding::Ridden>(npc_horse)
            .is_none()
    );
    assert!(app.world().get::<crowd::InTheWay>(npc_horse).is_some());
    assert!(app.world().get::<ScriptQueue>(npc_horse).is_some());
}

#[test]
fn deferred_create_obj_0x79_preserves_spot_floor() {
    let op = |tag, value| Operand { tag, value };
    let rec = Record {
        kind: CREATE_OBJ,
        body: Body::Operands(vec![
            op(0x01, Value::Str("obj".into())),
            op(0x01, Value::Str("actor".into())),
            op(0x04, Value::I32x3([15, 15, 2])),
            op(0x54, Value::I32(0)),
            op(0x79, Value::I32x2([0x00FF00, 4])),
        ]),
    };
    let (at, numbers) = made_partikel(&rec, &Places::default()).expect("sparks payload");
    assert_eq!(at, "");
    assert_eq!(numbers, vec![15, 15, 0x00FF00, 4, 2]);
    let partikel = crate::scripts::Partikel::of(&[&at], &numbers).expect("parsed Partikel");
    assert_eq!(partikel.cell, Some((15, 15)));
    assert_eq!(partikel.floor, 2);
}

#[test]
fn queued_teleport_waits_for_unloaded_building_floor_and_syncs_followers_and_mount() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Heights::built_house())
        .init_resource::<WorldTick>()
        .add_message::<sfx::Play>()
        .add_systems(Update, (take_steps, take_hero_steps));

    // 1. Hero queued `Teleport` on floor 2 of `Heights::house()` (which only has floor 1 at
    // (5, 5)): building cell is present (`is_building_cell`), floor 2 is missing -> waits
    // unpopped (`0x59F094`, `0x59F0B4`).
    let hero_ent = app
        .world_mut()
        .spawn((
            hero::Body::standing(),
            Transform::default(),
            ScriptQueue(
                [Queued::Land {
                    to: iso::ground(5.5, 5.5),
                    arrival: hero::Arrival::On(Some(2)),
                    heading: None,
                }]
                .into(),
            ),
        ))
        .id();
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    assert!(app.world().get::<ScriptQueue>(hero_ent).is_some());

    // Switch arrival to floor 1 (which `Heights::house()` holds): pops cleanly.
    app.world_mut().get_mut::<ScriptQueue>(hero_ent).unwrap().0[0] = Queued::Land {
        to: iso::ground(5.5, 5.5),
        arrival: hero::Arrival::On(Some(1)),
        heading: None,
    };
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    assert!(app.world().get::<ScriptQueue>(hero_ent).is_none());

    // 2. NPC queued `Teleport` (`Queued::Put`) syncs its follower, its ridden mount, and the
    // mount's follower, while skipping a horse follower when landing in a dungeon (`0x63D180`).
    let dest = iso::ground(30.5, 30.5);
    let mount = app
        .world_mut()
        .spawn((
            Transform::from_translation(Vec3::ZERO),
            crate::riding::Horse { class: 1 },
            crowd::InTheWay::of(0, 0, None),
        ))
        .id();
    let leader = app
        .world_mut()
        .spawn((
            Transform::from_translation(Vec3::ZERO),
            crowd::InTheWay::of(0, 0, None),
            crate::riding::Seat::Riding {
                horse: mount,
                speeds: [70.0, 180.0],
                offset: Vec3::ZERO,
            },
            ScriptQueue(
                [Queued::Put {
                    to: dest,
                    level: None,
                    heading: Some(90),
                }]
                .into(),
            ),
        ))
        .id();
    let follower = app
        .world_mut()
        .spawn((
            Transform::from_translation(Vec3::ZERO),
            crowd::InTheWay::of(0, 0, None),
            ai::Mind::new(Vec3::ZERO, 0x1, (false, true), None, [70.0, 180.0], (76, 3)),
        ))
        .id();
    crate::followers::rehire(app.world_mut(), follower, leader, (false, true));
    let mount_follower = app
        .world_mut()
        .spawn((
            Transform::from_translation(Vec3::ZERO),
            crowd::InTheWay::of(0, 0, None),
            ai::Mind::new(Vec3::ZERO, 0x1, (false, true), None, [70.0, 180.0], (76, 3)),
        ))
        .id();
    crate::followers::rehire(app.world_mut(), mount_follower, mount, (false, false));

    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();

    assert_eq!(
        paths::cell_of(
            app.world().get::<Transform>(leader).unwrap().translation.x,
            app.world().get::<Transform>(leader).unwrap().translation.z,
        ),
        (30, 30)
    );
    assert_eq!(
        paths::cell_of(
            app.world().get::<Transform>(mount).unwrap().translation.x,
            app.world().get::<Transform>(mount).unwrap().translation.z,
        ),
        (30, 30)
    );
    let f_at = app.world().get::<Transform>(follower).unwrap().translation;
    assert!(
        (f_at - dest).xz().length() < 600.0,
        "follower did not move near teleported leader: {f_at:?}"
    );
    let mf_at = app
        .world()
        .get::<Transform>(mount_follower)
        .unwrap()
        .translation;
    assert!(
        (mf_at - dest).xz().length() < 600.0,
        "mount follower did not move near teleported mount: {mf_at:?}"
    );
}
