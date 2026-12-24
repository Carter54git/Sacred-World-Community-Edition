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
                attack_factor: 1.0,
                defence_factor: 1.0,
            }),
            fight::Ranked(fight::Rank::Common),
            Arms {
                base: fight::Base::default(),
                plain: false,
                model: String::new(),
                holding: Vec::new(),
                worn: Vec::new(),
                mounted: false,
                horse_pace: None,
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
