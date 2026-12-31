//! Tests of dead-member `SetGroupState` (`#6040`), `CreateNPC`/`CreateObj` duplicate-name
//! handling, creature 86 layer-2 hostility clearing and `Enter` `DETAILLEVEL` gating (`#6050`),
//! queued artless `Attack` stop and all-spell `cast_by` (`#6055`), and unqueued / start-time
//! `NPC_Goto` run-by-default vs `0x66` walk (`#6060`).

use std::collections::VecDeque;

use bevy::asset::AssetApp;

use super::*;

fn script_app(npcs: Npcs) -> App {
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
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
        .add_message::<sfx::Play>()
        .insert_resource(Streamer::empty(std::sync::Arc::new(
            crate::sectors::Shared {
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
            },
        )))
        .insert_resource(npcs)
        .add_systems(Update, script_records);
    app
}

fn test_item(slot: u32, kind: u8, name: &str) -> Item {
    Item {
        slot,
        kind,
        class: 0,
        subclass: 0,
        name: name.to_owned(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0; 8],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0; 10],
    }
}

#[test]
fn set_group_state_outside_0x51_updates_dead_in_world_members() {
    let op = |tag, value| Operand { tag, value };
    let mut npcs = bare_npcs();
    npcs.dialogues = vec![String::new(), "dlg_after".into()];
    let mut app = script_app(npcs);

    let mut mind = ai::Mind::new(
        Vec3::ZERO,
        0,
        (false, true),
        Some(SCRIPT_GROUP | 77),
        [70.0, 180.0],
        (76, 3),
    );
    mind.side = 3;
    let dead = app
        .world_mut()
        .spawn((
            Transform::from_translation(iso::ground(10.5, 10.5)),
            Dies {
                played: true,
                ..Dies::default()
            },
            Stashed {
                mind,
                way: crowd::InTheWay::of(0, 0, None),
                lain: 1.0,
            },
            Corpse {
                creature: 76,
                class: 3,
                dialogue: false,
                level: None,
                hostile: false,
                flags: 0,
                spell: 0,
            },
        ))
        .id();

    app.world_mut()
        .resource_mut::<crate::scripts::WorldRecords>()
        .0
        .push(Record {
            kind: SET_GROUP_STATE,
            body: Body::Operands(vec![
                op(GROUP, Value::I32(77)),
                op(0x08, Value::Marker),
                op(DIALOGUE, Value::Str("dlg_after".into())),
                op(ON_DEATH, Value::Str("tot_dead".into())),
                op(RISES, Value::I32(1)),
                op(0x01, Value::Str("res:19999".into())),
            ]),
        });
    app.update();

    let world = app.world();
    let stashed = world.get::<Stashed>(dead).unwrap();
    assert!(stashed.mind.hostile());
    assert!(stashed.mind.dialogue);
    let corpse = world.get::<Corpse>(dead).unwrap();
    assert!(corpse.hostile);
    assert!(corpse.dialogue);
    assert_eq!(
        world.get::<Talk>(dead).map(|t| t.0.as_str()),
        Some("dlg_after")
    );
    assert!(world.get::<RisesAgain>(dead).is_some());
    assert_eq!(world.get::<Called>(dead).map(|c| c.0), Some(19999));
    let mut expected = DeathFunctions::default();
    expected.add("tot_dead");
    assert_eq!(world.get::<OnDeath>(dead).map(|d| &d.0), Some(&expected));
}

#[test]
fn create_npc_duplicate_teleports_and_create_obj_keeps_same_name_objects() {
    let op = |tag, value| Operand { tag, value };
    let mut npcs = bare_npcs();
    npcs.makers.items.insert(76, test_item(76, 2, "NPC"));
    npcs.makers.items.insert(500, test_item(500, 34, "BOX"));
    npcs.makers
        .models
        .insert("NPC".to_owned(), "npc.glb".to_owned());
    npcs.makers
        .models
        .insert("BOX".to_owned(), "box.glb".to_owned());
    npcs.slots
        .insert("npc.glb".to_owned(), motions::Slots::default());
    npcs.slots
        .insert("box.glb".to_owned(), motions::Slots::default());
    npcs.spawned.insert((0, 0));
    let mut app = script_app(npcs);

    let existing_npc = app
        .world_mut()
        .spawn((
            ScriptName("giver".into()),
            Transform::from_translation(iso::ground(5.5, 5.5)),
            ai::Mind::new(Vec3::ZERO, 0x1, (false, true), None, [70.0, 180.0], (76, 3)),
        ))
        .id();
    let older_obj = app
        .world_mut()
        .spawn((
            ObjectName("barriere_dem_tut".into()),
            Transform::from_translation(iso::ground(6.5, 6.5)),
        ))
        .id();

    app.world_mut()
        .resource_mut::<crate::scripts::WorldRecords>()
        .0
        .extend([
            Record {
                kind: CREATE_NPC,
                body: Body::Operands(vec![
                    op(0x01, Value::Str("giver".into())),
                    op(0x02, Value::I32(76)),
                    op(0x04, Value::I32x3([30, 40, 0])),
                ]),
            },
            Record {
                kind: CREATE_OBJ,
                body: Body::Operands(vec![
                    op(0x01, Value::Str("barriere_dem_tut".into())),
                    op(0x02, Value::I32(500)),
                    op(0x04, Value::I32x3([35, 45, 0])),
                ]),
            },
            Record {
                kind: CREATE_OBJ,
                body: Body::Operands(vec![
                    op(0x01, Value::Str("barriere_dem_tut".into())),
                    op(0x02, Value::I32(500)),
                    op(0x04, Value::I32x3([36, 45, 0])),
                ]),
            },
        ]);
    app.update();

    let world = app.world();
    let pos = world.get::<Transform>(existing_npc).unwrap().translation;
    assert_eq!(crate::paths::cell_of(pos.x, pos.z), (30, 40));
    // Older in-world object stays intact, and both same-name `CreateObj` records place
    // separately (`0x485ED3`–`0x4860E7`: `barriere_dem_tut`, `gitter3_10`, `barriere_11103_e`).
    assert!(world.get_entity(older_obj).is_ok());
    let npcs = world.resource::<Npcs>();
    assert_eq!(npcs.placements.len(), 2);
    assert!(npcs.placements.iter().all(|p| p.object && !p.ended));
    assert_eq!(npcs.placements[0].cell, (35, 45));
    assert_eq!(npcs.placements[1].cell, (36, 45));
}

#[test]
fn non_unique_and_hero_names_are_treated_as_unnamed_and_never_deduplicated() {
    let op = |tag, value| Operand { tag, value };
    let mut npcs = bare_npcs();
    npcs.makers.items.insert(76, test_item(76, 2, "NPC"));
    npcs.makers.items.insert(500, test_item(500, 34, "BOX"));
    npcs.makers
        .models
        .insert("NPC".to_owned(), "npc.glb".to_owned());
    npcs.makers
        .models
        .insert("BOX".to_owned(), "box.glb".to_owned());
    npcs.slots
        .insert("npc.glb".to_owned(), motions::Slots::default());
    npcs.slots
        .insert("box.glb".to_owned(), motions::Slots::default());
    npcs.spawned.insert((0, 0));

    let records = vec![
        Record {
            kind: CREATE_NPC,
            body: Body::Operands(vec![
                op(0x01, Value::Str("NON_UNIQUE".into())),
                op(0x02, Value::I32(76)),
                op(0x04, Value::I32x3([10, 10, 0])),
            ]),
        },
        Record {
            kind: CREATE_NPC,
            body: Body::Operands(vec![
                op(0x01, Value::Str("non_unique".into())),
                op(0x02, Value::I32(76)),
                op(0x04, Value::I32x3([20, 20, 0])),
            ]),
        },
        Record {
            kind: CREATE_NPC,
            body: Body::Operands(vec![
                op(0x01, Value::Str("HERO".into())),
                op(0x02, Value::I32(76)),
                op(0x04, Value::I32x3([25, 25, 0])),
            ]),
        },
        Record {
            kind: CREATE_OBJ,
            body: Body::Operands(vec![
                op(0x01, Value::Str("NON_UNIQUE".into())),
                op(0x02, Value::I32(500)),
                op(0x04, Value::I32x3([30, 30, 0])),
            ]),
        },
        Record {
            kind: CREATE_OBJ,
            body: Body::Operands(vec![
                op(0x01, Value::Str("NON_UNIQUE".into())),
                op(0x02, Value::I32(500)),
                op(0x04, Value::I32x3([31, 30, 0])),
            ]),
        },
    ];
    let added = npcs.add(&records, |_| None).unwrap();
    assert_eq!(added.placed, 5);
    assert!(added.teleported.is_empty());
    assert_eq!(npcs.placements.len(), 5);
    assert!(npcs.placements.iter().all(|p| p.name.is_none() && !p.ended));
    assert_eq!(npcs.placements[0].cell, (10, 10));
    assert_eq!(npcs.placements[1].cell, (20, 20));
    assert_eq!(npcs.placements[2].cell, (25, 25));
}

#[test]
fn read_placements_skips_sector_init_reuse_and_keeps_non_unique_and_objects() {
    use opensacred_data::netscript::{Function, Tree};

    let op = |tag, value| Operand { tag, value };
    let npc = |name: &str, x: i32, y: i32| Record {
        kind: CREATE_NPC,
        body: Body::Operands(vec![
            op(0x01, Value::Str(name.into())),
            op(0x02, Value::I32(76)),
            op(0x04, Value::I32x3([x, y, 0])),
        ]),
    };
    let obj = |name: &str, x: i32, y: i32| Record {
        kind: CREATE_OBJ,
        body: Body::Operands(vec![
            op(0x01, Value::Str(name.into())),
            op(0x02, Value::I32(500)),
            op(0x04, Value::I32x3([x, y, 0])),
        ]),
    };

    let tree = Tree {
        start: vec![
            // Duplicate named `CreateNPC` in `StartCode` (`+0x13 == 0`) teleports existing.
            npc("res:17571", 10, 10),
            npc("res:17571", 12, 14),
            // Same-name `CreateObj` records keep all objects.
            obj("NON_UNIQUE", 20, 20),
            obj("NON_UNIQUE", 21, 20),
        ],
        quest: Vec::new(),
        functions: vec![
            Function {
                name: "Sector14074Init".into(),
                quest: -1,
                region: 0,
                records: vec![
                    // `Sector*Init` (`+0x13 != 0`, `0x4830EC`) skips duplicate reuse for named NPCs
                    // like `Res:R25_DRACHENGARDE` and keeps `NON_UNIQUE` unnamed.
                    npc("Res:R25_DRACHENGARDE", 951, 4750),
                    npc("Res:R25_DRACHENGARDE", 915, 4788),
                    npc("NON_UNIQUE", 100, 200),
                    npc("NON_UNIQUE", 105, 205),
                ],
            },
            Function {
                name: "Region25Init".into(),
                quest: -1,
                region: 0,
                records: vec![
                    // `Region*Init` runs with `+0x13 == 0` (`0x4830EC`), so duplicate named
                    // `CreateNPC`s teleport the existing placement.
                    npc("res:99999", 500, 600),
                    npc("res:99999", 505, 605),
                ],
            },
            Function {
                name: "Sector50040Enter".into(),
                quest: -1,
                region: 0,
                records: vec![
                    // `NON_UNIQUE` in `Sector*Enter` becomes `name: None` (so `detail == 0` skips
                    // non-hostile entries, `0x482D9D`, `0x482DF0`).
                    npc("NON_UNIQUE", 3200, 2560),
                ],
            },
        ],
        quests: Vec::new(),
        regions: Vec::new(),
    };

    let mut npcs = bare_npcs();
    npcs.makers.items.insert(76, test_item(76, 2, "NPC"));
    npcs.makers.items.insert(500, test_item(500, 34, "BOX"));
    npcs.makers
        .models
        .insert("NPC".to_owned(), "npc.glb".to_owned());
    npcs.makers
        .models
        .insert("BOX".to_owned(), "box.glb".to_owned());
    npcs.slots
        .insert("npc.glb".to_owned(), motions::Slots::default());
    npcs.slots
        .insert("box.glb".to_owned(), motions::Slots::default());

    let records = start_records(&tree);
    let (placements, _) = reading::read_placements(
        &tree,
        &records,
        (&Places::default(), &HashMap::new()),
        &npcs.makers,
        (&mut npcs.slots, &mut npcs.headings),
    )
    .unwrap();

    // 1 teleported `res:17571` + 2 `NON_UNIQUE` objects + 2 `Res:R25_DRACHENGARDE` +
    // 2 `NON_UNIQUE` Sector*Init NPCs + 1 teleported `Region25Init` `res:99999` +
    // 1 `NON_UNIQUE` Sector*Enter NPC = 9 placements.
    assert_eq!(placements.len(), 9);
    assert_eq!(placements[0].name.as_deref(), Some("res:17571"));
    assert_eq!(placements[0].cell, (12, 14));
    assert!(placements[1].object && placements[1].name.is_none());
    assert!(placements[2].object && placements[2].name.is_none());
    assert_eq!(placements[3].name.as_deref(), Some("res:r25_drachengarde"));
    assert_eq!(placements[3].cell, (951, 4750));
    assert_eq!(placements[4].name.as_deref(), Some("res:r25_drachengarde"));
    assert_eq!(placements[4].cell, (915, 4788));
    assert!(placements[5].name.is_none() && placements[5].cell == (100, 200));
    assert!(placements[6].name.is_none() && placements[6].cell == (105, 205));
    assert_eq!(placements[7].name.as_deref(), Some("res:99999"));
    assert_eq!(placements[7].cell, (505, 605));
    assert!(placements[8].name.is_none() && placements[8].made == (true, true));
}

#[test]
fn create_npc_clears_hostility_on_creature_86_at_3275_4108_layer_2() {
    let op = |tag, value| Operand { tag, value };
    let mut npcs = bare_npcs();
    npcs.makers.items.insert(86, test_item(86, 2, "GUARD86"));
    npcs.makers
        .models
        .insert("GUARD86".to_owned(), "g86.glb".to_owned());
    npcs.makers.classes.insert(86, 3);
    npcs.slots
        .insert("g86.glb".to_owned(), motions::Slots::default());

    let mut make = |cell: [i32; 3]| {
        let rec = Record {
            kind: CREATE_NPC,
            body: Body::Operands(vec![
                op(0x02, Value::I32(86)),
                op(0x04, Value::I32x3(cell)),
                op(0x08, Value::Marker),
            ]),
        };
        let Body::Operands(ops) = &rec.body else {
            unreachable!();
        };
        npcs.makers
            .placement(
                &rec,
                ops,
                Origin::default(),
                (&Places::default(), &HashMap::new()),
                (&mut npcs.slots, &mut npcs.headings),
            )
            .unwrap()
            .unwrap()
    };
    let cleared = make([3275, 4108, 2]);
    assert!(!minds::hostile_to_heroes(cleared.side, 86));
    let other_layer = make([3275, 4108, 0]);
    assert!(minds::hostile_to_heroes(other_layer.side, 86));
}

#[test]
fn enter_unnamed_non_hostile_creature_skipped_at_detail_zero() {
    let make_npcs = || {
        let mut npcs = bare_npcs();
        npcs.placements.push(Placement {
            creature: (76, 0, 0x1),
            side: 3, // peaceful
            made: (true, true),
            name: None,
            cell: (10, 10),
            ..Placement::default()
        });
        npcs.placements.push(Placement {
            creature: (76, 0, 0x1),
            side: 2, // hostile
            made: (true, true),
            name: None,
            cell: (11, 10),
            ..Placement::default()
        });
        npcs.placements.push(Placement {
            creature: (76, 0, 0x1),
            side: 3, // peaceful, named
            made: (true, true),
            name: Some("named_enter".into()),
            cell: (12, 10),
            ..Placement::default()
        });
        npcs.pending = vec![0, 1, 2];
        npcs.mark_spawned((0, 0));
        npcs
    };

    let run = |detail: u8| -> usize {
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<Gltf>()
        .init_asset::<AnimationClip>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_resource::<Heights>()
        .init_resource::<buildings::Buildings>()
        .init_resource::<daynight::Dungeons>()
        .init_resource::<fight::Experience>()
        .init_resource::<drops::Survival>()
        .insert_resource({
            let mut settings = crate::settings::Settings::default();
            settings.graphics.detail = detail;
            settings
        })
        .insert_resource({
            let mut streamer = Streamer::empty(std::sync::Arc::new(crate::sectors::Shared {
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
            streamer.mark_loaded((0, 0));
            streamer
        })
        .insert_resource(make_npcs())
        .add_systems(Update, place);
        app.update();
        app.world_mut()
            .query::<&PlacementIndex>()
            .iter(app.world())
            .count()
    };
    assert_eq!(run(0), 2);
    assert_eq!(run(2), 3);
}

#[test]
fn queued_artless_attack_stops_creature_and_cast_by_accepts_all_spells() {
    let op = |tag, value| Operand { tag, value };
    let places = Places::default();
    assert_eq!(
        cast_by(
            &[
                op(0x01, Value::Str("res:10".into())),
                op(ART, Value::Str("ECS_ICEBULLETS".into())),
            ],
            &places,
        ),
        Some(("res:10".into(), 34, CastAt::Hero))
    );
    assert_eq!(
        cast_by(
            &[
                op(0x01, Value::Str("res:10".into())),
                op(ART, Value::Str("ECS_BIGSUMMON 76".into())),
            ],
            &places,
        ),
        Some(("res:10".into(), 3, CastAt::Hero))
    );
    assert_eq!(
        cast_by(
            &[
                op(0x01, Value::Str("res:10".into())),
                op(ART, Value::Str("ECS_TELEPORT".into())),
            ],
            &places,
        ),
        None
    );

    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .init_resource::<WorldTick>()
        .init_resource::<Heights>()
        .add_message::<sfx::Play>()
        .add_message::<crate::scripts::Partikel>()
        .add_message::<crate::cast_sights::ScriptSights>()
        .add_systems(Update, take_steps);
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.05);

    let mut mind = ai::Mind::new(Vec3::ZERO, 0x1, (false, true), None, [70.0, 180.0], (76, 2));
    assert!(mind.send_at_hero());
    assert!(mind.fighting());
    let fighter = app
        .world_mut()
        .spawn((
            Transform::from_translation(Vec3::ZERO),
            mind,
            Walk::run(Vec3::new(100.0, 0.0, 0.0), None, 180.0),
            ScriptQueue(VecDeque::from([Queued::Other(ATTACK)])),
        ))
        .id();
    app.update();

    let world = app.world();
    assert!(world.get::<Walk>(fighter).is_none());
    assert!(!world.get::<ai::Mind>(fighter).unwrap().fighting());
    assert!(world.get::<ScriptQueue>(fighter).is_none());
}

#[test]
fn unqueued_and_start_npc_goto_run_by_default_and_walk_with_0x66() {
    let op = |tag, value| Operand { tag, value };
    let run_rec = Record {
        kind: NPC_GOTO,
        body: Body::Operands(vec![
            op(0x01, Value::Str("runner".into())),
            op(0x04, Value::I32x3([20, 20, 0])),
        ]),
    };
    let stroll_rec = Record {
        kind: NPC_GOTO,
        body: Body::Operands(vec![
            op(0x01, Value::Str("walker".into())),
            op(0x04, Value::I32x3([20, 20, 0])),
            op(STROLLS, Value::Marker),
        ]),
    };
    let targets = goto_targets(&[&run_rec, &stroll_rec]);
    assert_eq!(targets["runner"], ((20, 20, 0), false));
    assert_eq!(targets["walker"], ((20, 20, 0), true));

    let mut app = script_app(bare_npcs());
    let runner = app
        .world_mut()
        .spawn((
            ScriptName("runner".into()),
            Transform::from_translation(iso::ground(1.5, 1.5)),
            ai::Mind::new(Vec3::ZERO, 0x1, (false, true), None, [70.0, 180.0], (76, 3)),
        ))
        .id();
    let walker = app
        .world_mut()
        .spawn((
            ScriptName("walker".into()),
            Transform::from_translation(iso::ground(1.5, 1.5)),
            ai::Mind::new(Vec3::ZERO, 0x1, (false, true), None, [70.0, 180.0], (76, 3)),
        ))
        .id();
    app.world_mut()
        .resource_mut::<crate::scripts::WorldRecords>()
        .0
        .extend([run_rec, stroll_rec]);
    app.update();

    let world = app.world();
    let run_walk = world.get::<Walk>(runner).unwrap();
    assert!(run_walk.runs);
    assert!((run_walk.speed - 180.0).abs() < 1e-3);
    let stroll_walk = world.get::<Walk>(walker).unwrap();
    assert!(!stroll_walk.runs);
    assert!((stroll_walk.speed - 70.0).abs() < 1e-3);
}

#[test]
fn raw_world_0x20_coordinates_work_for_npc_goto_teleport_and_attack() {
    let op = |tag, value| Operand { tag, value };
    let places = Places::default();
    let world_op = op(WORLD_POSITION, Value::I32x3([5367, 10733, 1]));

    // `goto_targets` accepts `0x20`.
    let goto_rec = Record {
        kind: NPC_GOTO,
        body: Body::Operands(vec![op(0x01, Value::Str("mover".into())), world_op.clone()]),
    };
    let targets = goto_targets(&[&goto_rec]);
    assert_eq!(targets["mover"], ((100, 200, 1), false));

    // `Npcs::moves` accepts `0x20` for both `NPC_Goto` and `Teleport`.
    let tp_rec = Record {
        kind: TELEPORT,
        body: Body::Operands(vec![op(0x01, Value::Str("mover".into())), world_op.clone()]),
    };
    let mut npcs = bare_npcs();
    let moved = npcs.moves(&[goto_rec, tp_rec], 0.0);
    assert_eq!(moved.len(), 2);
    assert!(matches!(
        moved[0].act,
        Act::Go {
            whither: Whither::Cell((100, 200, 1)),
            walks: true,
            ..
        }
    ));
    assert!(matches!(
        moved[1].act,
        Act::Go {
            whither: Whither::Cell((100, 200, 1)),
            walks: false,
            ..
        }
    ));

    // `Attack` (`phased` and `cast_by`) accept `0x20`.
    let phase_ops = vec![
        op(0x01, Value::Str("mage".into())),
        op(ART, Value::Str("ECS_TELEPORT".into())),
        world_op.clone(),
    ];
    assert_eq!(
        phased(&phase_ops, &places),
        Some(("mage".into(), Whither::Cell((100, 200, 1))))
    );

    let cast_ops = vec![
        op(0x01, Value::Str("mage".into())),
        op(ART, Value::Str("ECS_METEOR".into())),
        world_op,
    ];
    assert_eq!(
        cast_by(&cast_ops, &places),
        Some((
            "mage".into(),
            26,
            CastAt::Place(Whither::Cell((100, 200, 1)))
        ))
    );
}

#[test]
fn entities_spawn_lifts_non_fx_objects_and_skips_fx_range_and_bit3_cells() {
    // docs/re/movement.md, "Changing layers" (`0x5FCCB0`): ground building-mass lift applies to
    // objects outside FX types `0x300..=0x39C`, lifts door-flagged mass cells, and ignores bit-3
    // non-mass cells.
    use bevy::ecs::system::SystemState;
    use opensacred_data::world::{Building, Cell, Layer, LayerCell, Sector};
    let cell = |ground, flags, offsets| Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets,
        flags,
        ground,
    };
    let mut cells = vec![cell(0x40, 0, [0, 0]); SIDE * SIDE];
    // Building anchored at (4, 4) with floor 1 over (4..=6, 4..=5):
    // (4, 4): bit 3 + nibble 0 (not mass -> no lift)
    // (5, 4): bit 2 + nibble 1 (mass -> lifts)
    // (5, 5): nibble 1 ordinary mass -> lifts
    cells[4 * SIDE + 4] = cell(0xD0, 0x1 | 0x8, [0, 0]);
    cells[4 * SIDE + 5] = cell(0xD1, 0x1 | 0x4, [-1, 0]);
    cells[5 * SIDE + 5] = cell(0xD1, 0x1, [-1, -1]);
    let mut heights = Heights::default();
    heights.add(&Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: vec![Layer {
            x: 4,
            y: 4,
            width: 3,
            height: 2,
            cells: vec![
                LayerCell {
                    heights2: [0; 4],
                    offsets: [0; 2],
                    flags: 0,
                    ground: 0xD0,
                };
                6
            ],
        }],
        buildings: vec![Building {
            cell: u16::try_from(4 * SIDE + 4).unwrap(),
            floors: vec![1],
            heights: vec![0],
            open: false,
        }],
    });
    let floor1 = Some((0, 0, 1));
    let mut app = App::new();
    app.add_plugins((bevy::MinimalPlugins, bevy::asset::AssetPlugin::default()));
    let world = app.world_mut();
    let (rules, templates) = (fight::Rules::default(), fight::Templates::default());
    let spawn_one = |world: &mut bevy::prelude::World, placement: &Placement| {
        let mut state = SystemState::<(Commands, Res<AssetServer>)>::new(world);
        let (mut commands, assets) = state.get_mut(world).expect("the spawn's state");
        let made = spawn(
            &mut commands,
            placement,
            &heights,
            &buildings::Buildings::default(),
            &assets,
            (
                1,
                &rules,
                (&templates, &opensacred_rules::drops::Sockets::default()),
                &[],
            ),
        );
        state.apply(world);
        made
    };
    // Non-FX object (chest 5200) on building mass (5, 5) lifts onto floor 1.
    let chest = spawn_one(
        world,
        &Placement {
            cell: (5, 5),
            object: true,
            creature: (5200, 0, 0),
            ..Placement::default()
        },
    );
    assert_eq!(world.get::<Object>(chest).map(|o| o.level), Some(floor1));
    assert_eq!(
        world.get::<buildings::Layered>(chest).map(|l| l.layer),
        Some(1)
    );
    // FX object inside `0x300..=0x39C` (800) on building mass (5, 5) stays on ground.
    let fx = spawn_one(
        world,
        &Placement {
            cell: (5, 5),
            object: true,
            creature: (0x320, 0, 0),
            ..Placement::default()
        },
    );
    assert_eq!(world.get::<Object>(fx).map(|o| o.level), Some(None));
    assert_eq!(
        world.get::<buildings::Layered>(fx).map(|l| l.layer),
        Some(0)
    );
    // Creature on bit-3 nibble-0 building cell (4, 4) stays on ground; on bit-2 nibble-1 (5, 4)
    // lifts onto floor 1.
    let bit3 = spawn_one(
        world,
        &Placement {
            cell: (4, 4),
            creature: (76, 0, 0),
            ..Placement::default()
        },
    );
    assert_eq!(
        world.get::<crowd::InTheWay>(bit3).map(|w| w.level),
        Some(None)
    );
    let door_mass = spawn_one(
        world,
        &Placement {
            cell: (5, 4),
            creature: (76, 0, 0),
            ..Placement::default()
        },
    );
    assert_eq!(
        world.get::<crowd::InTheWay>(door_mass).map(|w| w.level),
        Some(floor1)
    );
}

#[test]
fn spot_levels_includes_static_door_floor_one_for_floor_zero_patches() {
    let heights = Heights::built_house();
    let floor1 = Some((0, 0, 1));
    // Floor-1 cell (5, 6) has static door flag bit 2 (flags: 4); (5, 5) has flags: 0.
    assert_eq!(
        spot_levels(&heights, (5, 6, 0)),
        vec![((5, 6), None), ((5, 6), floor1)]
    );
    assert_eq!(spot_levels(&heights, (5, 5, 0)), vec![((5, 5), None)]);
}

#[test]
fn pre_opened_trigger_on_nibble_two_cell_becomes_walkable_on_sector_entry() {
    use bevy::ecs::system::RunSystemOnce;
    let heights = Heights::row(&[0x40, 0x42, 0x42]);
    assert!(!heights.walkable_on((1, 0), None));
    assert!(!heights.walkable_on((2, 0), None));
    let mut npcs = Npcs::bare(&[]);
    npcs.closed.insert(
        (0, 0),
        vec![
            ("opened_gate".into(), (1, 0, 0)),
            ("closed_gate".into(), (2, 0, 0)),
        ],
    );
    npcs.opened.insert("opened_gate".into());
    let shared = std::sync::Arc::new(crate::sectors::Shared {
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
        tables: crate::tables::Tables::new(std::path::Path::new("")),
        shadows: None,
    });
    let mut streamer = crate::sectors::Streamer::empty(shared);
    streamer.mark_loaded((0, 0));
    let mut app = App::new();
    app.add_plugins(bevy::asset::AssetPlugin::default());
    let dummy = app.world_mut().spawn_empty().id();
    {
        let mut commands = app.world_mut().commands();
        streamer.adopt(&mut commands, (0, 0), dummy);
    }
    app.world_mut().flush();
    app.insert_resource(npcs)
        .insert_resource(streamer)
        .insert_resource(heights)
        .init_resource::<buildings::Buildings>()
        .init_resource::<daynight::Dungeons>()
        .init_resource::<fight::Experience>()
        .init_resource::<drops::Survival>();
    app.world_mut().run_system_once(place).unwrap();
    let heights = app.world().resource::<Heights>();
    assert!(heights.walkable_on((1, 0), None));
    assert!(!heights.walkable_on((2, 0), None));
}

/// Any floor-0 placement outside [`entities::FX_NO_LIFT`] on a building's mass whose floor 1 is
/// walkable lifts onto floor 1 and hides while the building's state is outside; excluded FX
/// boundary types, negative layers, doors on entrances, non-building cells and unwalkable floor-1
/// cells stay on layer 0.
#[test]
fn non_fx_objects_on_a_buildings_mass_lift_onto_floor_1_and_hide_outside() {
    use bevy::prelude::Visibility;

    let mut app = App::new();
    app.add_plugins((
        bevy::app::TaskPoolPlugin::default(),
        bevy::asset::AssetPlugin::default(),
    ))
    .init_asset::<Gltf>()
    .init_asset::<WorldAsset>()
    .init_asset::<Image>();
    let assets = app.world().resource::<AssetServer>().clone();
    let heights = Heights::built_house();
    let outside = buildings::Buildings::default();
    let inside = buildings::Buildings::inside((4, 4), 1);
    let floor1 = Some((0, 0, 1));
    let rules = fight::Rules::default();
    let templates = fight::Templates::default();
    let base_kind = Kind {
        model: "models/chest.glb".to_owned(),
        texture: None,
        size: 130.0,
        speed: [70.0, 180.0],
        class: 0,
        base: fight::Base::default(),
        flags: 0,
        casts: true,
        woman: false,
        still: false,
    };
    let make_placement = |cell: (u32, u32), object: bool, type_id: u32, door: bool| {
        let mut placement = template(type_id, &base_kind, &motions::Slots::default());
        placement.cell = cell;
        placement.layer = 0;
        placement.object = object;
        placement.blocks = object && !door;
        placement.door = door;
        placement
    };
    let spawn_with =
        |world: &mut bevy::prelude::World, placement: &Placement, states: &buildings::Buildings| {
            let mut queue = bevy::ecs::world::CommandQueue::default();
            let mut commands = Commands::new(&mut queue, world);
            let entity = spawn(
                &mut commands,
                placement,
                &heights,
                states,
                &assets,
                (
                    1,
                    &rules,
                    (&templates, &opensacred_rules::drops::Sockets::default()),
                    &[],
                ),
            );
            queue.apply(world);
            entity
        };

    // Chest (type 5201) on building mass (5, 5): lifts onto floor 1, hidden outside, shown inside.
    let chest = make_placement((5, 5), true, 5201, false);
    let chest_out = spawn_with(app.world_mut(), &chest, &outside);
    let chest_in = spawn_with(app.world_mut(), &chest, &inside);
    assert_eq!(app.world().get::<Object>(chest_out).unwrap().level, floor1);
    assert_eq!(
        app.world().get::<crowd::InTheWay>(chest_out).unwrap().level,
        floor1
    );
    assert_eq!(
        app.world().get::<buildings::Layered>(chest_out),
        Some(&buildings::Layered {
            building: Some((4, 4)),
            layer: 1,
            open: false,
        })
    );
    assert_eq!(
        app.world().get::<Visibility>(chest_out),
        Some(&Visibility::Hidden)
    );
    assert_eq!(
        app.world().get::<Visibility>(chest_in),
        Some(&Visibility::Inherited)
    );

    // Boundary types just outside [`entities::FX_NO_LIFT`] lift onto floor 1 and hide outside.
    for type_id in [0x2FF, 0x39D] {
        let placement = make_placement((5, 5), true, type_id, false);
        let entity = spawn_with(app.world_mut(), &placement, &outside);
        assert_eq!(
            app.world().get::<Object>(entity).unwrap().level,
            floor1,
            "type {type_id:#x} should lift"
        );
        assert_eq!(
            app.world().get::<Visibility>(entity),
            Some(&Visibility::Hidden)
        );
    }

    // FX boundary types inside [`entities::FX_NO_LIFT`] stay on layer 0 even on building mass.
    for type_id in [0x300, 886, 0x39C] {
        let placement = make_placement((5, 5), true, type_id, false);
        let entity = spawn_with(app.world_mut(), &placement, &outside);
        assert_eq!(
            app.world().get::<Object>(entity).unwrap().level,
            None,
            "FX type {type_id:#x} must stay on ground"
        );
        assert_eq!(
            app.world().get::<Visibility>(entity),
            Some(&Visibility::Inherited)
        );
    }

    // Door on entrance cell (5, 6, nibble 9), chest on non-building cell (7, 5) under floor 1,
    // and chest on mass cell (4, 4) whose floor 1 is unwalkable all stay on layer 0.
    for placement in [
        make_placement((5, 6), true, 5650, true),
        make_placement((7, 5), true, 5201, false),
        make_placement((4, 4), true, 5201, false),
    ] {
        let entity = spawn_with(app.world_mut(), &placement, &outside);
        assert_eq!(
            app.world().get::<Object>(entity).unwrap().level,
            None,
            "placement at {:?} should stay on ground",
            placement.cell
        );
        assert_eq!(
            app.world().get::<Visibility>(entity),
            Some(&Visibility::Inherited)
        );
    }
}

#[test]
fn a_models_heading_is_read_back_from_its_rotation() {
    // Each heading as the turned model faces it, within (−180, 180].
    for turned in [0.0_f32, 20.0, 45.0, 135.0, 200.0, 330.0] {
        let rotation = hero::facing(heading(turned));
        let back = heading_of(rotation);
        let apart = (back - turned).rem_euclid(360.0);
        assert!(apart.min(360.0 - apart) < 1e-3, "{turned}: {back}");
        assert!(back > -180.0 && back <= 180.0, "{turned}: {back}");
    }
}

#[test]
fn a_creature_comes_back_facing_as_it_faced() {
    let centre = paths::centre((5617, 2258));
    let at =
        Transform::from_xyz(centre.x, 0.0, centre.y).with_rotation(hero::facing(heading(200.0)));
    let health = fight::Health {
        current: 40,
        most: 72,
        level: 3,
    };
    let stood = stood_of((&at, None), Some(&health), (false, false), None).unwrap();
    assert!((stood.heading - -160.0).abs() < 1e-3, "{}", stood.heading);
}

#[test]
fn an_object_without_a_heading_faces_its_items_angle() {
    let mut rng = spawning::Rng::of(0, 0, 0x48_2510);
    // `chest.grn`'s −30: without a heading, or with 0, which `CreateObj` leaves alone.
    assert_eq!(facing_degrees(true, None, -30.0, &mut rng), -30.0);
    assert_eq!(facing_degrees(true, Some(0.0), -30.0, &mut rng), -30.0);
    assert_eq!(facing_degrees(true, Some(20.0), -30.0, &mut rng), 20.0);
    // An NPC keeps its explicit heading, and without one draws a random heading in [0, 360)
    // (`0x482510`; docs/re/drawing.md, "The models' turn").
    assert_eq!(facing_degrees(false, Some(45.0), 90.0, &mut rng), 45.0);
    let mut seen = Vec::new();
    for _ in 0..8 {
        let drawn = facing_degrees(false, None, 90.0, &mut rng);
        assert!(
            (0.0..360.0).contains(&drawn),
            "expected random heading in [0, 360), got {drawn}"
        );
        seen.push(drawn);
    }
    assert!(
        seen.iter().any(|&h| (h - seen[0]).abs() > 1e-3),
        "random headings should vary: {seen:?}"
    );
}
