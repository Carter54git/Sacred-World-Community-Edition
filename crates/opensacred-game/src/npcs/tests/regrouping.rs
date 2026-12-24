//! Tests of the scripts' changes of a group's creatures and their removals by name
//! (`GroupState`, `deleted`).

use opensacred_data::netscript::Operand;

use super::*;

#[test]
fn a_set_group_state_names_its_nameless_members_and_lets_them_rise() {
    let op = |tag, value| Operand { tag, value };
    // A key (`0x01` as a `Value::Str("res:...")` string, the real scripts' shape) and the rising
    // again given, as `RegionEnter`'s and quest 6001's records do.
    let state = GroupState::of(
        &[
            op(GROUP, Value::I32(5003)),
            op(0x01, Value::Str("res:17190".into())),
            op(RISES, Value::I32(1)),
        ],
        &[],
    );
    assert_eq!((state.key, state.rises), (Some(17_190), Some(true)));
    let mut nameless = Placement::default();
    state.apply(&mut nameless);
    assert_eq!(nameless.called, Some(17_190));
    assert!(nameless.rises);
    // Creature type 7 (`items.pak +0x20 == 6 != 7`, `0x49F0F7`) is skipped.
    let mut type_seven = Placement {
        creature: (7, 0, 0),
        ..Placement::default()
    };
    state.apply(&mut type_seven);
    assert_eq!(type_seven.called, None);
    // A member of a name of its own keeps it.
    let mut named = Placement {
        name: Some("schmied".into()),
        ..Placement::default()
    };
    state.apply(&mut named);
    assert_eq!(named.called, None);
    let mut called = Placement {
        called: Some(5),
        ..Placement::default()
    };
    state.apply(&mut called);
    assert_eq!(called.called, Some(5));
    // A `0x6B` of 0 takes the rising away; none leaves it.
    let takes = GroupState::of(
        &[op(GROUP, Value::I32(6001)), op(RISES, Value::I32(0))],
        &[],
    );
    assert_eq!((takes.key, takes.rises), (None, Some(false)));
    takes.apply(&mut nameless);
    assert!(!nameless.rises);
    let leaves = GroupState::of(&[op(GROUP, Value::I32(6001))], &[]);
    assert_eq!(leaves.rises, None);
    nameless.rises = true;
    leaves.apply(&mut nameless);
    assert!(nameless.rises);
}

#[test]
fn a_set_group_state_changes_its_members_or_removes_them() {
    let op = |tag, value| Operand { tag, value };
    let dialogues = [
        "first".to_owned(),
        "first".to_owned(),
        "Priester".to_owned(),
    ];
    // Quest 1101's priests made hostile, awake, with a death's function and no dialogue.
    let state = GroupState::of(
        &[
            op(ON_DEATH, Value::Str("Priesterweg1101".into())),
            op(0x08, Value::Marker),
            op(GROUP, Value::I32(11012)),
            op(0x12, Value::Marker),
        ],
        &dialogues,
    );
    assert_eq!(state.group, Some(SCRIPT_GROUP | 11012));
    assert!(!state.removes && !state.dialogue);
    let mut priest = Placement {
        dialogue: true,
        side: 3,
        creature: (677, 0, 0x8_0400),
        ..Placement::default()
    };
    state.apply(&mut priest);
    assert_eq!(priest.creature.2, 0x8_0001);
    assert_eq!(priest.side, 2);
    assert!(!priest.dialogue);
    assert_eq!(
        priest.on_death.clone().take().as_deref(),
        Some("Priesterweg1101")
    );
    // A dialogue found gives one; a removal is only that.
    let talks = GroupState::of(
        &[
            op(GROUP, Value::I32(5)),
            op(DIALOGUE, Value::Str("priester".into())),
        ],
        &dialogues,
    );
    assert!(talks.dialogue);
    let removes = GroupState::of(
        &[op(GROUP, Value::I32(10)), op(REMOVES, Value::Marker)],
        &[],
    );
    assert!(removes.removes);
}

#[test]
fn a_del_npc_of_the_tag_0x51_bursts_its_name() {
    let op = |tag, value| Operand { tag, value };
    let name = || op(0x01, Value::Str("QNPC_TBAUR".into()));
    // Quest 11110's `KillBaur`, `51 01 QNPC_TBAUR`, as its record reads and as its call gives
    // it back, its marker after its name.
    for ops in [
        [op(REMOVES, Value::Marker), name()],
        [name(), op(REMOVES, Value::Marker)],
    ] {
        assert_eq!(deleted(&ops), Some(("qnpc_tbaur".to_owned(), true)));
    }
    // Without the tag the name is removed plainly; without a name nothing is.
    assert_eq!(deleted(&[name()]), Some(("qnpc_tbaur".to_owned(), false)));
    assert_eq!(deleted(&[op(REMOVES, Value::Marker)]), None);
}

#[test]
fn set_group_state_0x51_keeps_away_lying_corpses_while_del_npc_removes_them() {
    use opensacred_data::netscript::{Body, Record};
    let op = |tag, value| Operand { tag, value };
    let mut npcs = bare_npcs();
    let group = Some(SCRIPT_GROUP | 55);
    npcs.placements.push(Placement {
        name: Some("dead_member".into()),
        group,
        cell: (100, 100),
        started: true,
        ..Placement::default()
    });
    npcs.placements.push(Placement {
        name: Some("live_member".into()),
        group,
        cell: (102, 100),
        started: true,
        ..Placement::default()
    });
    let lying = kept::Stood {
        cell: (100, 100),
        layer: 0,
        heading: 0.0,
        health: fight::Health {
            current: 0,
            most: 100,
            level: 1,
        },
        marked: false,
    };
    let alive = kept::Stood {
        cell: (102, 100),
        layer: 0,
        heading: 0.0,
        health: fight::Health {
            current: 80,
            most: 100,
            level: 1,
        },
        marked: false,
    };
    npcs.kept.went.insert(0, Some(lying));
    npcs.kept.went.insert(1, Some(alive));
    // `SetGroupState 0x51` removes the away living member but keeps the away lying corpse.
    npcs.regroup(
        &[Record {
            kind: SET_GROUP_STATE,
            body: Body::Operands(vec![op(GROUP, Value::I32(55)), op(REMOVES, Value::Marker)]),
        }],
        &[],
    );
    assert!(npcs.kept.lies(0).is_some());
    assert_eq!(npcs.kept.went.get(&1), Some(&None));
    // `DelNPC` removes the away lying corpse too.
    npcs.regroup(
        &[Record {
            kind: DEL_NPC,
            body: Body::Operands(vec![op(0x01, Value::Str("dead_member".into()))]),
        }],
        &[],
    );
    assert_eq!(npcs.kept.went.get(&0), Some(&None));
}

#[test]
fn del_npc_plain_and_burst_remove_dead_in_world_creatures() {
    use opensacred_data::netscript::{Body, Record};
    let op = |tag, value| Operand { tag, value };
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
        .add_message::<crate::body_parts::Burst>()
        .add_systems(Update, script_records);
    let plain = app
        .world_mut()
        .spawn((
            ScriptName("dead_plain".into()),
            Transform::default(),
            Dies::default(),
            Corpse {
                creature: 76,
                class: 2,
                dialogue: false,
                level: None,
                hostile: false,
                flags: 0,
                spell: 0,
            },
        ))
        .id();
    let burst = app
        .world_mut()
        .spawn((
            ScriptName("dead_burst".into()),
            Transform::from_xyz(10.0, 0.0, 20.0),
            Dies::default(),
            Corpse {
                creature: 76,
                class: 2,
                dialogue: false,
                level: None,
                hostile: false,
                flags: 0,
                spell: 0,
            },
        ))
        .id();
    app.world_mut()
        .insert_resource(crate::scripts::WorldRecords(vec![
            Record {
                kind: DEL_NPC,
                body: Body::Operands(vec![op(0x01, Value::Str("dead_plain".into()))]),
            },
            Record {
                kind: DEL_NPC,
                body: Body::Operands(vec![
                    op(REMOVES, Value::Marker),
                    op(0x01, Value::Str("dead_burst".into())),
                ]),
            },
        ]));
    app.update();
    assert!(app.world().get_entity(plain).is_err());
    assert!(app.world().get_entity(burst).is_err());
    let mut reader = app
        .world_mut()
        .resource_mut::<bevy::ecs::message::Messages<crate::body_parts::Burst>>();
    assert_eq!(reader.drain().count(), 1);
}
