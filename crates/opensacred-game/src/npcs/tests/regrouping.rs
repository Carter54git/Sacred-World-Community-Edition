//! Tests of the scripts' changes of a group's creatures and their removals by name
//! (`GroupState`, `deleted`).

use opensacred_data::netscript::Operand;

use super::*;

#[test]
fn a_set_group_state_names_its_nameless_members_and_lets_them_rise() {
    let op = |tag, value| Operand { tag, value };
    // A key and the rising again given, as `RegionEnter`'s and quest 6001's records do.
    let state = GroupState::of(
        &[
            op(GROUP, Value::I32(5003)),
            op(0x01, Value::I32(17_190)),
            op(RISES, Value::I32(1)),
        ],
        &[],
    );
    assert_eq!((state.key, state.rises), (Some(17_190), Some(true)));
    let mut nameless = Placement::default();
    state.apply(&mut nameless);
    assert_eq!(nameless.called, Some(17_190));
    assert!(nameless.rises);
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
