//! Tests of `Npcs::living_groups` raised-dead filtering, `SetCV` / `EquipNPC` preservation and
//! ordering, pending `SetObjState` states before play-time `CreateObj`, and `State::restates` /
//! `State::apply` coverage (`#6012`, `#6014`, `#6016`, `#6018`).

use super::*;

#[test]
fn living_groups_excludes_raised_away_placements() {
    let mut npcs = bare_npcs();
    npcs.placements.push(Placement {
        group: Some(10),
        started: true,
        creature: (76, 0, crate::followers::RAISED),
        ..Placement::default()
    });
    npcs.placements.push(Placement {
        group: Some(20),
        started: true,
        creature: (76, 0, 0x1),
        ..Placement::default()
    });
    let living = npcs.living_groups();
    assert!(!living.contains(&10));
    assert!(living.contains(&20));
}

#[test]
fn equip_npc_preserves_set_cv_base_attributes_on_same_type() {
    let mut npcs = bare_npcs();
    let item = |slot: u32, name: &str, cat: u8| Item {
        slot,
        kind: 2,
        class: 0,
        subclass: 0,
        name: name.to_owned(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0, 0, 0, 0, 0, 0, u32::from(cat) << 16, 0],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0; 10],
    };
    npcs.makers.items.insert(50, item(50, "TROLL", 0));
    npcs.makers.items.insert(51, item(51, "ORC", 0));
    npcs.makers.items.insert(300, item(300, "SWORD", WEAPON));
    npcs.makers
        .models
        .insert("TROLL".to_owned(), "troll.glb".to_owned());
    npcs.makers
        .models
        .insert("ORC".to_owned(), "orc.glb".to_owned());
    npcs.makers
        .models
        .insert("SWORD".to_owned(), "sword.glb".to_owned());
    npcs.slots
        .insert("troll.glb".to_owned(), motions::Slots::default());
    npcs.slots
        .insert("orc.glb".to_owned(), motions::Slots::default());
    let mut troll_base = fight::Base::default();
    troll_base.0.attributes = [30, 31, 32, 33, 34, 35];
    let mut orc_base = fight::Base::default();
    orc_base.0.attributes = [10, 11, 12, 13, 14, 15];
    npcs.makers.bases.insert(50, troll_base);
    npcs.makers.bases.insert(51, orc_base);

    let op = |tag, value| Operand { tag, value };
    let record = |kind, ops| Record {
        kind,
        body: Body::Operands(ops),
    };
    // Same-batch `CreateNPC` -> `SetCV(b0=5)` -> `EquipNPC` keeps `b0 == 5`.
    let batch = vec![
        record(
            CREATE_NPC,
            vec![
                op(0x01, Value::Str("res:17310".into())),
                op(0x02, Value::I32(50)),
                op(0x04, Value::I32x3([10, 10, 0])),
            ],
        ),
        record(
            SET_CV,
            vec![
                op(0x01, Value::Str("res:17310".into())),
                op(0x0B, Value::I32(0)),
                op(0x0B, Value::I32(5)),
            ],
        ),
        record(
            EQUIP_NPC,
            vec![
                op(0x01, Value::Str("res:17310".into())),
                op(0x02, Value::I32(300)),
            ],
        ),
    ];
    npcs.add(&batch, |_| None).unwrap();
    assert_eq!(npcs.placements[0].base.0.attributes[0], 5);
    assert_eq!(npcs.placements[0].items, vec![300]);

    // A later batch's `EquipNPC` (`equip_made`) also preserves `b0 == 5`.
    let later = vec![record(
        EQUIP_NPC,
        vec![
            op(0x01, Value::Str("res:17310".into())),
            op(0x02, Value::I32(300)),
        ],
    )];
    npcs.add(&later, |_| None).unwrap();
    assert_eq!(npcs.placements[0].base.0.attributes[0], 5);

    // Remaking into a different creature type takes the new type's defaults.
    let changed = npcs
        .makers
        .remade(&npcs.placements[0], 51, &[], &mut npcs.slots)
        .unwrap()
        .unwrap();
    assert_eq!(changed.base.0.attributes, [10, 11, 12, 13, 14, 15]);
}

#[test]
fn set_cv_before_same_name_create_npc_updates_existing_only() {
    let op = |tag, value| Operand { tag, value };
    let record = |kind, ops| Record {
        kind,
        body: Body::Operands(ops),
    };
    let mut existing = Placement {
        name: Some("x".into()),
        ..Placement::default()
    };
    existing.base.0.attributes = [20; 6];
    let mut created = Placement {
        name: Some("x".into()),
        ..Placement::default()
    };
    created.base.0.attributes = [40; 6];
    let mut placements = vec![existing, created];
    let records = [
        record(
            SET_CV,
            vec![
                op(0x01, Value::Str("x".into())),
                op(0x0B, Value::I32(0)),
                op(0x0B, Value::I32(5)),
            ],
        ),
        record(
            CREATE_NPC,
            vec![op(0x01, Value::Str("x".into())), op(0x02, Value::I32(50))],
        ),
        // After the same-name `CreateNPC`, `set_states` handles the new one and `revalued` skips it.
        record(
            SET_CV,
            vec![
                op(0x01, Value::Str("x".into())),
                op(0x0B, Value::I32(1)),
                op(0x0B, Value::I32(9)),
            ],
        ),
    ];
    let values = revalued(&records, &[(1, 1)], &mut placements);
    assert_eq!(values, vec![("x".to_owned(), 0, 5)]);
    assert_eq!(placements[0].base.0.attributes, [5, 20, 20, 20, 20, 20]);
    assert_eq!(placements[1].base.0.attributes, [40; 6]);
}

#[test]
fn set_obj_state_before_play_time_create_obj_applies_first_state() {
    let mut npcs = bare_npcs();
    npcs.locked.insert("tr_x".to_owned());
    npcs.triggers.insert("tr_x".to_owned(), vec![(10, 10, 0)]);
    let door_item = Item {
        slot: 5700,
        kind: 2,
        class: 0,
        subclass: 0,
        name: "DOOR".to_owned(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0, 0, 0, 0, 0, 0, u32::from_le_bytes([0, 0, 10, 0]), 0],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0; 10],
    };
    npcs.makers.items.insert(5700, door_item);
    npcs.makers
        .models
        .insert("DOOR".to_owned(), "door.glb".to_owned());

    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .add_message::<crate::forge_elements::Signal>()
        .insert_resource(npcs)
        .insert_resource(Heights::default())
        .insert_resource(crate::scripts::ObjStates(vec![
            crate::scripts::ObjState {
                name: "door_x".to_owned(),
                barred: Some(false),
                open: Some(true),
                signal: false,
                trigger: false,
            },
            // Second state before creation is dropped (`0x48AE90`: first kept).
            crate::scripts::ObjState {
                name: "door_x".to_owned(),
                barred: Some(true),
                open: Some(false),
                signal: false,
                trigger: false,
            },
        ]))
        .add_message::<sfx::Play>()
        .add_systems(Update, script_states);
    app.update();

    // Still locked before `CreateObj` registers `"door_x" -> "tr_x"`.
    {
        let npcs = app.world().resource::<Npcs>();
        assert!(npcs.locked.contains("tr_x"));
        assert!(!npcs.opened.contains("tr_x"));
        assert_eq!(
            npcs.pending_obj_states.get("door_x"),
            Some(&(Some(false), Some(true)))
        );
    }

    // Play-time `CreateObj("door_x", trigger="tr_x")` pops and applies the first pending state.
    let op = |tag, value| Operand { tag, value };
    let create = vec![Record {
        kind: CREATE_OBJ,
        body: Body::Operands(vec![
            op(0x01, Value::Str("door_x".into())),
            op(0x02, Value::I32(5700)),
            op(0x04, Value::I32x3([10, 10, 0])),
            op(TRIGGER, Value::Str("tr_x".into())),
        ]),
    }];
    let added = app
        .world_mut()
        .resource_mut::<Npcs>()
        .add(&create, |_| None)
        .unwrap();
    let npcs = app.world().resource::<Npcs>();
    assert!(!npcs.locked.contains("tr_x"));
    assert!(npcs.opened.contains("tr_x"));
    assert!(npcs.pending_obj_states.is_empty());
    assert!(added.triggers.contains(&("tr_x".to_owned(), true)));
}

#[test]
fn state_restates_and_applies_level_home_trades_butterflies_and_releases() {
    let op = |tag, value| Operand { tag, value };
    let record = |kind, ops| Record {
        kind,
        body: Body::Operands(ops),
    };
    let level = State::of(&[op(LEVEL, Value::I32(1000))], &[]);
    assert!(level.restates());
    let home = State::of(&[op(HOME, Value::I32x3([120, 240, 2]))], &[]);
    assert!(home.restates());
    assert_eq!(home.home, Some((120, 240, 2)));
    let merchant = State::of(&[op(0x24, Value::Marker)], &[]);
    assert!(merchant.restates());
    let stamped = State::of(&[op(STAMPED, Value::Marker)], &[]);
    assert!(stamped.restates());

    // Play-time `restate` updates placement level, home (+ floor), trades and stamped dialogue,
    // and applies before a same-name `CreateNPC` to pre-existing placements alone.
    let mut npcs = bare_npcs();
    npcs.placements.push(Placement {
        name: Some("npc_a".into()),
        ..Placement::default()
    });
    npcs.placements.push(Placement {
        name: Some("npc_a".into()),
        ..Placement::default()
    });
    let batch = [
        record(
            SET_NPC_STATE,
            vec![
                op(0x01, Value::Str("npc_a".into())),
                op(LEVEL, Value::I32(1000)),
                op(HOME, Value::I32x3([300, 400, 3])),
                op(0x24, Value::Marker),
                op(STAMPED, Value::Marker),
            ],
        ),
        record(
            CREATE_NPC,
            vec![
                op(0x01, Value::Str("npc_a".into())),
                op(0x02, Value::I32(76)),
            ],
        ),
    ];
    let stated = npcs.restate(&batch, &[(1, 1)]);
    assert_eq!(stated.len(), 1);
    assert_eq!(npcs.placements[0].tag, 1000);
    assert_eq!(npcs.placements[0].rank, fight::Rank::Boss);
    assert_eq!(npcs.placements[0].home, Some((300, 400)));
    assert_eq!(npcs.placements[0].home_layer, 3);
    assert_eq!(npcs.placements[0].trades, quests::MERCHANT | quests::TRADER);
    assert!(npcs.placements[0].dialogue);
    // The newly born placement (index 1) was untouched by `restate`.
    assert_eq!(npcs.placements[1].tag, 0);
    assert_eq!(npcs.placements[1].home, None);
    assert_eq!(npcs.placements[1].trades, 0);

    // Same-batch `CreateNPC` + `SetNPCState(0x80)` clears `LIES_ON` and `talk`/`dialogue`;
    // same-batch `CreateNPC` + `SetNPCState(0x7F 20)` stores butterflies on the placement.
    let mut lying = Placement {
        name: Some("body".into()),
        creature: (76, 0, opensacred_rules::undead::LIES_ON),
        dialogue: true,
        talk: Some("dlg".into()),
        ..Placement::default()
    };
    State::of(&[op(RELEASES, Value::Marker)], &[]).apply(&mut lying);
    assert_eq!(lying.creature.2 & opensacred_rules::undead::LIES_ON, 0);
    assert!(!lying.dialogue);
    assert!(lying.talk.is_none());

    let mut winged = Placement {
        name: Some("winged".into()),
        ..Placement::default()
    };
    State::of(&[op(BUTTERFLIES, Value::I32(20))], &[]).apply(&mut winged);
    assert_eq!(winged.butterflies, Some(20));
}

#[test]
fn script_records_applies_play_time_level_home_and_trades_to_in_world_entity() {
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
        .add_message::<crate::scripts::ScriptLine>()
        .add_message::<crate::pickup::Taken>()
        .add_message::<crate::effects::ScriptBleeding>()
        .add_message::<crate::knockouts::KnockOut>()
        .insert_resource(bare_npcs())
        .insert_resource(Heights::default())
        .insert_resource(streamer)
        .insert_resource(AreaChanges::default())
        .insert_resource(Morphs::default())
        .insert_resource(ScriptAttacks::default())
        .insert_resource(crate::creature_casts::PendingCasts::default())
        .insert_resource(fight::Experience::default())
        .insert_resource(crate::scripts::WorldRecords::default())
        .add_systems(Update, script_records);

    let mind = ai::Mind::new(Vec3::ZERO, 0x1, (false, true), None, [70.0, 140.0], (76, 2));
    let entity = app
        .world_mut()
        .spawn((
            ScriptName("res:17001".into()),
            Transform::default(),
            mind,
            fight::Health {
                current: 100,
                most: 100,
                level: 1,
            },
            fight::Combat(opensacred_rules::fight::Combat {
                attack: 10.0,
                defence: 10.0,
                damage: [[1.0, 2.0], [0.0; 2], [0.0; 2], [0.0; 2]],
                resistance: [0.0; 4],
                damping: [0; 4],
                speed: 100.0,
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
            }),
            fight::Ranked(fight::Rank::Common),
            Arms {
                base: fight::Base::default(),
                plain: false,
                model: String::new(),
                holding: Vec::new(),
                worn: Vec::new(),
                mounted: false,
            },
            Npc {
                gltf: Handle::default(),
                model: String::new(),
                names: ClipNames::default(),
                graph: None,
                player: None,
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

    let op = |tag, value| Operand { tag, value };
    app.world_mut()
        .resource_mut::<crate::scripts::WorldRecords>()
        .0
        .push(Record {
            kind: SET_NPC_STATE,
            body: Body::Operands(vec![
                op(0x01, Value::Str("res:17001".into())),
                op(LEVEL, Value::I32(1000)),
                op(HOME, Value::I32x3([50, 60, 1])),
                op(0x24, Value::Marker),
                op(STAMPED, Value::Marker),
            ]),
        });
    app.update();

    let mind = app.world().get::<ai::Mind>(entity).unwrap();
    let expected = iso::ground(50.5, 60.5);
    assert_eq!(mind.home, minds::Spot::new(expected.x, expected.z));
    assert!(mind.trader);
    assert!(mind.dialogue);
    assert_eq!(
        app.world().get::<Trades>(entity).map(|t| t.0),
        Some(quests::MERCHANT | quests::TRADER)
    );
    assert_eq!(
        app.world().get::<fight::Ranked>(entity).map(|r| r.0),
        Some(fight::Rank::Boss)
    );
}

#[test]
fn state_level_clears_fled_remakes_hostile_boss_items_and_honours_rank_big_and_missing_values() {
    let make_modifier = |slot: u32, dmg: u32, res: u32| {
        let mut words = vec![0_u32; 53];
        words[0] = slot;
        words[5] = 1;
        words[6] = 50;
        words[8..11].copy_from_slice(&[100, dmg, dmg]);
        words[20..23].copy_from_slice(&[100, res, res]);
        opensacred_data::tables::WeaponModifier {
            id: 0,
            words,
            entries: Vec::new(),
        }
    };
    let sword = 1729_u32;
    let armour = 1400_u32;
    let templates = fight::Templates::new(
        &[make_modifier(sword, 30, 0), make_modifier(armour, 0, 20)],
        &[],
    );
    let mut rng = spawning::Rng::of(1, 2, 3);
    let sword_l1 = templates.make_or_kept(
        sword,
        1,
        (opensacred_rules::drops::Difficulty::Bronze, 0),
        &mut rng,
    );
    let armour_l1 = templates.make_or_kept(
        armour,
        1,
        (opensacred_rules::drops::Difficulty::Bronze, 0),
        &mut rng,
    );

    let mut npcs = bare_npcs();
    npcs.items = templates;
    npcs.values.insert(
        (0, 0),
        spawning::SpawnValues {
            density: 50,
            lowest: 1,
            highest: 10,
        },
    );

    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .insert_resource(npcs)
        .init_resource::<fight::Experience>()
        .insert_resource(drops::Survival::default());
    app.world_mut().resource_mut::<fight::Experience>().level = 20;

    let spawn_npc = |world: &mut bevy::prelude::World,
                     pos: Vec3,
                     side: u8,
                     rank: fight::Rank,
                     big: bool,
                     fled: bool,
                     with_items: bool| {
        let mut mind = ai::Mind::new(pos, 0x1, (false, true), None, [70.0, 140.0], (76, 2));
        mind.side = side;
        mind.big = big;
        if fled {
            mind.levelled();
        }
        let arms = Arms {
            base: fight::Base::default(),
            plain: false,
            model: String::new(),
            holding: if with_items {
                vec![(
                    InHand {
                        item: sword,
                        category: WEAPON,
                        kind: Some(1),
                        hand: Hand::Right,
                    },
                    sword_l1,
                )]
            } else {
                Vec::new()
            },
            worn: if with_items {
                vec![(armour, 6, armour_l1)]
            } else {
                Vec::new()
            },
            mounted: false,
        };
        world
            .spawn((
                Transform::from_translation(pos),
                mind,
                fight::Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
                fight::Combat(opensacred_rules::fight::Combat {
                    attack: 10.0,
                    defence: 10.0,
                    damage: [[1.0, 2.0], [0.0; 2], [0.0; 2], [0.0; 2]],
                    resistance: [0.0; 4],
                    damping: [0; 4],
                    speed: 100.0,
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
                }),
                fight::Ranked(rank),
                arms,
                Npc::for_test(),
            ))
            .id()
    };

    // 1. Peaceful `SetNPCState(1000)` clears `mind.fled` and marks `Unfought`.
    let peaceful = spawn_npc(
        app.world_mut(),
        iso::ground(10.5, 10.5),
        0,
        fight::Rank::Common,
        false,
        true,
        false,
    );
    state_level(app.world_mut(), peaceful, fight::BOSS_TAG);
    assert!(!app.world().get::<ai::Mind>(peaceful).unwrap().fled());
    assert_eq!(app.world().get::<fight::Health>(peaceful).unwrap().level, 1);
    assert!(app.world().get::<fight::Unfought>(peaceful).is_some());

    // 2. Hostile `SetNPCState(1000)` levels immediately (sector cap 10 + LevelUpBoss 2 = 12) and
    // remakes held and worn items at the new grade.
    let hostile = spawn_npc(
        app.world_mut(),
        iso::ground(10.5, 10.5),
        2,
        fight::Rank::Common,
        false,
        false,
        true,
    );
    state_level(app.world_mut(), hostile, fight::BOSS_TAG);
    assert!(app.world().get::<ai::Mind>(hostile).unwrap().fled());
    assert_eq!(app.world().get::<fight::Health>(hostile).unwrap().level, 12);
    assert!(app.world().get::<fight::Unfought>(hostile).is_none());
    let remade_arms = app.world().get::<Arms>(hostile).unwrap();
    assert!(remade_arms.holding[0].1.unwrap().damage[0][1] > sword_l1.unwrap().damage[0][1]);
    assert!(remade_arms.worn[0].2.unwrap().resistance[0] > armour_l1.unwrap().resistance[0]);

    // 3. Non-1000 `SetNPCState` on an existing `Rank::Boss`: non-big caps at `10 + LevelUpBoss`,
    // big is uncapped; and on Silver, tag `1` keeps `1` for a boss.
    let boss_capped = spawn_npc(
        app.world_mut(),
        iso::ground(10.5, 10.5),
        2,
        fight::Rank::Boss,
        false,
        false,
        false,
    );
    let boss_big = spawn_npc(
        app.world_mut(),
        iso::ground(10.5, 10.5),
        2,
        fight::Rank::Boss,
        true,
        false,
        false,
    );
    state_level(app.world_mut(), boss_capped, 20);
    state_level(app.world_mut(), boss_big, 20);
    assert_eq!(
        app.world().get::<fight::Health>(boss_capped).unwrap().level,
        12
    );
    assert_eq!(
        app.world().get::<fight::Health>(boss_big).unwrap().level,
        20
    );

    // Switch to Silver (`cap = 50, scale = [1, 9]`) and check both boss tag 1 and missing sector.
    {
        let row = |name: &str, values: [i32; 6]| opensacred_data::tables::BalanceVariable {
            name: name.to_owned(),
            offset: 0,
            value: opensacred_data::tables::BalanceValue::I32s(values.to_vec()),
        };
        let balance = opensacred_data::tables::Balance {
            variables: vec![
                row("BaseOffLevel", [1, 3, 5, 8, 0, 0]),
                row("OffLevelProz", [9, 14, 19, 25, 0, 0]),
                row("LevelKap", [50, 120, 190, 250, 0, 0]),
                row("OffLevel", [0, 35, 70, 128, 0, 0]),
            ],
            ..opensacred_data::tables::Balance::default()
        };
        let mut npcs = app.world_mut().resource_mut::<Npcs>();
        npcs.fight = fight::Rules(opensacred_rules::fight::Rules::at(
            Some(&balance),
            opensacred_rules::drops::Difficulty::Silver,
        ));
    }
    state_level(app.world_mut(), boss_capped, 1);
    assert_eq!(
        app.world().get::<fight::Health>(boss_capped).unwrap().level,
        1
    );
    // Sector `(5, 5)` is absent from `npcs.values`: no overflow, capped at Silver `LevelKap` (50).
    let away = spawn_npc(
        app.world_mut(),
        iso::ground(330.5, 330.5),
        2,
        fight::Rank::Common,
        false,
        false,
        false,
    );
    state_level(app.world_mut(), away, 80);
    assert_eq!(app.world().get::<fight::Health>(away).unwrap().level, 50);
}

#[test]
fn raised_level_clamps_grade_to_most_level() {
    let mut world = bevy::prelude::World::new();
    world.insert_resource(bare_npcs());
    let entity = world
        .spawn((
            ai::Mind::new(
                Vec3::ZERO,
                0x1,
                (false, false),
                None,
                [70.0, 140.0],
                (76, 2),
            ),
            fight::Health {
                current: 50,
                most: 100,
                level: 1,
            },
            fight::Combat(opensacred_rules::fight::Combat {
                attack: 10.0,
                defence: 10.0,
                damage: [[1.0, 2.0], [0.0; 2], [0.0; 2], [0.0; 2]],
                resistance: [0.0; 4],
                damping: [0; 4],
                speed: 100.0,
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
            }),
            Arms {
                base: fight::Base::default(),
                plain: false,
                model: String::new(),
                holding: Vec::new(),
                worn: Vec::new(),
                mounted: false,
            },
            Npc::for_test(),
        ))
        .id();

    raised_level(&mut world, entity, 300);
    assert_eq!(
        world.get::<fight::Health>(entity).unwrap().level,
        opensacred_rules::fight::MOST_LEVEL
    );
    assert_eq!(
        world.get::<ai::Mind>(entity).unwrap().level,
        opensacred_rules::fight::MOST_LEVEL
    );

    raised_level(&mut world, entity, 20);
    assert_eq!(world.get::<fight::Health>(entity).unwrap().level, 20);
    assert_eq!(world.get::<ai::Mind>(entity).unwrap().level, 20);
}

#[test]
fn hero_teleport_to_6300_1425_spawns_or_moves_shaddar_and_appends_gamefinalwin81() {
    let mut world = bevy::prelude::World::new();
    let mut npcs = bare_npcs();
    npcs.templates.insert(
        SHADDAR,
        Placement {
            cell: (100, 100),
            creature: (SHADDAR, 0, crowd::HOSTILE),
            class: 1,
            side: 2,
            speed: [70.0, 140.0],
            ..Placement::default()
        },
    );
    world.insert_resource(npcs);
    world.insert_resource(Heights::default());
    world.insert_resource(buildings::Buildings::default());

    let hero = world
        .spawn((Transform::default(), hero::Body::standing()))
        .id();
    let target = iso::ground(6300.5, 1425.5);

    // 1. No `res:17548` exists yet: hero teleport to (6300, 1425) spawns type 700 at (6287, 1437)
    //    floor 0 with `ScriptName("res:17548")` and `OnDeath` holding `"GAMEFINALWIN81"`.
    {
        let mut entity = world.entity_mut(hero);
        let mut transform = *entity.get::<Transform>().unwrap();
        let mut body = entity.get_mut::<hero::Body>().unwrap();
        body.put(&mut transform, target, hero::Arrival::On(Some(0)));
        *entity.get_mut::<Transform>().unwrap() = transform;
    }
    finale_shaddar(&mut world);

    let shaddars: Vec<(Entity, Transform, ScriptName, OnDeath, u32)> = world
        .query::<(Entity, &Transform, &ScriptName, &OnDeath, &ai::Mind)>()
        .iter(&world)
        .filter(|(_, _, name, _, _)| name.0 == FINALE_SHADDAR_NAME)
        .map(|(e, t, n, d, m)| (e, *t, n.clone(), d.clone(), m.creature))
        .collect();
    assert_eq!(shaddars.len(), 1);
    let (shaddar, transform, _, mut on_death, creature_id) = shaddars[0].clone();
    assert_eq!(creature_id, SHADDAR);
    assert_eq!(
        paths::cell_of(transform.translation.x, transform.translation.z),
        (
            i32::try_from(FINALE_SHADDAR_CELL.0).unwrap(),
            i32::try_from(FINALE_SHADDAR_CELL.1).unwrap()
        )
    );
    assert_eq!(on_death.0.take().as_deref(), Some(FINALE_SHADDAR_DEATH));
    let hero_pos = world.get::<Transform>(hero).unwrap().translation;
    assert_eq!(paths::cell_of(hero_pos.x, hero_pos.z), (6300, 1425));

    // 2. Existing `res:17548` elsewhere with a prior death function: no duplicate is spawned,
    //    existing creature moves to (6287, 1437) floor 0, and `GAMEFINALWIN81` is appended.
    world.get_mut::<Transform>(shaddar).unwrap().translation = iso::ground(500.5, 500.5);
    let mut prior = DeathFunctions::default();
    prior.add("PRIOR_DEATH");
    world.get_mut::<OnDeath>(shaddar).unwrap().0 = prior;
    {
        let mut entity = world.entity_mut(hero);
        let mut transform = *entity.get::<Transform>().unwrap();
        let mut body = entity.get_mut::<hero::Body>().unwrap();
        body.put(&mut transform, target, hero::Arrival::On(Some(0)));
        *entity.get_mut::<Transform>().unwrap() = transform;
    }
    finale_shaddar(&mut world);

    let count = world
        .query::<&ScriptName>()
        .iter(&world)
        .filter(|name| name.0 == FINALE_SHADDAR_NAME)
        .count();
    assert_eq!(count, 1);
    let moved = world.get::<Transform>(shaddar).unwrap().translation;
    assert_eq!(
        paths::cell_of(moved.x, moved.z),
        (
            i32::try_from(FINALE_SHADDAR_CELL.0).unwrap(),
            i32::try_from(FINALE_SHADDAR_CELL.1).unwrap()
        )
    );
    let mut updated = world.get::<OnDeath>(shaddar).unwrap().0.clone();
    // `DeathFunctions::add` preserves the prior entry first and appends `GAMEFINALWIN81`.
    assert!(updated.holds());
    let first = updated.take();
    assert_eq!(first.as_deref(), Some("PRIOR_DEATH"));
    // Check that `GAMEFINALWIN81` was actually present in the list before `take()` cleared it.
    let mut list = world.get::<OnDeath>(shaddar).unwrap().0.clone();
    let json = serde_json::to_string(&list).unwrap();
    assert!(
        json.contains("PRIOR_DEATH") && json.contains(FINALE_SHADDAR_DEATH),
        "{json}"
    );
    let _ = list.take();
}
