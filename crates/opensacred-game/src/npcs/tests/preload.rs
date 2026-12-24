//! Tests of load-time preloading of dialogues and `TriggerPatch` cells from all `StartCode` +
//! `FunkCode` records and `DefPos` position resolution (`#6011`).

use super::*;

#[test]
fn dialogues_from_index_and_all_records_include_unexecuted_functions() {
    let entries = vec![("start_dlg".to_owned(), 2), ("unexec_dlg".to_owned(), 9)];
    let (names, icons) = dialogues_from_index(&entries);
    assert_eq!(names, vec!["", "start_dlg", "unexec_dlg"]);
    assert_eq!(icons, vec![2, 2, 9]);

    let tree = Tree {
        start: vec![Record {
            kind: 40,
            body: Body::Dialog {
                name: "start_dlg".into(),
                values: [-1, 2],
            },
        }],
        quest: Vec::new(),
        functions: vec![Function {
            name: "QIS_OnEnter99".into(),
            quest: 99,
            region: 0,
            records: vec![Record {
                kind: 40,
                body: Body::Dialog {
                    name: "unexec_dlg".into(),
                    values: [-1, 9],
                },
            }],
        }],
        quests: Vec::new(),
        regions: Vec::new(),
    };
    let all = all_records(&tree);
    let (names, icons) = dialogue_table(&all);
    assert_eq!(names, vec!["", "start_dlg", "unexec_dlg"]);
    assert_eq!(icons, vec![2, 2, 9]);
}

#[test]
fn preloaded_trigger_patches_attach_when_trigger_is_created() {
    let mut npcs = bare_npcs();
    npcs.loaded_patches
        .insert("tr_late".to_owned(), vec![(128, 192, 0)]);
    let op = |tag, value| Operand { tag, value };
    let create = Record {
        kind: CREATE_TRIGGER,
        body: Body::Operands(vec![
            op(0x01, Value::Str("tr_late".into())),
            op(CLOSED, Value::Marker),
        ]),
    };
    let added = npcs.add_triggers(&[&create], 64);
    assert_eq!(added, vec![("tr_late".to_owned(), false)]);
    assert_eq!(npcs.triggers.get("tr_late"), Some(&vec![(128, 192, 0)]));
    assert_eq!(
        npcs.closed.get(&(2, 3)),
        Some(&vec![("tr_late".to_owned(), (128, 192, 0))])
    );
}

#[test]
fn positions_skip_minus_one_copy_two_names_and_fold_unicode_case() {
    let op = |tag, value| Operand { tag, value };
    let records = [
        Record {
            kind: DEF_POS,
            body: Body::Operands(vec![
                op(0x01, Value::Str("a".into())),
                op(0x0B, Value::I32(10)),
                op(0x0B, Value::I32(-1)),
                op(0x0B, Value::I32(20)),
            ]),
        },
        Record {
            kind: DEF_POS,
            body: Body::Operands(vec![
                op(0x01, Value::Str("b".into())),
                op(0x01, Value::Str("a".into())),
            ]),
        },
        Record {
            kind: DEF_POS,
            body: Body::Operands(vec![
                op(0x01, Value::Str("Tür_Nord".into())),
                op(0x0B, Value::I32(300)),
                op(0x0B, Value::I32(400)),
                op(0x0B, Value::I32(0)),
                op(0x0B, Value::I32(1)),
            ]),
        },
    ];
    let named = positions(&records);
    assert_eq!(
        position(&[op(0x04, Value::Name("a".into()))], &named),
        Some(((10, 20, 0), 0))
    );
    // Two-name `DefPos` copies the first three numbers, filling missing radius/level with `-1`.
    assert_eq!(
        position(&[op(0x04, Value::Name("b".into()))], &named),
        Some(((10, 20, 0), -1))
    );
    assert_eq!(
        position(&[op(0x04, Value::Name("TÜR_NORD".into()))], &named),
        Some(((300, 400, 1), 0))
    );
    assert_eq!(
        whither(&[op(0x04, Value::Name("TÜR_NORD".into()))], 0x04, &named),
        Some(Whither::Cell((300, 400, 1)))
    );
}
