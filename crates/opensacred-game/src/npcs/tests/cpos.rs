//! Tests of `CPOS:<name>` resolution across record kinds, position tags (`0x04`, `0x0C`,
//! `0x0D`, `0x3C`), and non-creature objects (`ObjectName`, `#6035`).

use super::*;

#[test]
fn locate_resolves_cpos_across_record_kinds_tags_and_objects() {
    let op = |tag, value| Operand { tag, value };
    let mut wide = [
        Record {
            kind: NPC_GOTO,
            body: Body::Operands(vec![
                op(0x01, Value::Str("res:1".into())),
                op(0x04, Value::Str("CPOS:pillar_obj".into())),
            ]),
        },
        Record {
            kind: 4, // SetBaseTrigger
            body: Body::Operands(vec![
                op(0x0C, Value::Str("CPOS:HERO".into())),
                op(0x0D, Value::Name("CPOS:pillar_obj".into())),
            ]),
        },
        Record {
            kind: 28, // SetObjState
            body: Body::Operands(vec![op(0x3C, Value::Name("CPOS:pillar_obj".into()))]),
        },
    ];
    locate(&mut wide, |name| match name {
        None => Some((100, 200, 0)),
        Some("pillar_obj") => Some((300, 400, 2)),
        Some(_) => None,
    });
    fn ops_of(record: &Record) -> &[Operand] {
        match &record.body {
            Body::Operands(ops) => ops.as_slice(),
            _ => unreachable!(),
        }
    }
    assert_eq!(ops_of(&wide[0])[1].value, Value::I32x3([300, 400, 2]));
    assert_eq!(ops_of(&wide[1])[0].value, Value::I32x3([100, 200, 0]));
    assert_eq!(ops_of(&wide[1])[1].value, Value::I32x3([300, 400, 2]));
    assert_eq!(ops_of(&wide[2])[0].value, Value::I32x3([300, 400, 2]));
}

#[test]
fn script_records_resolves_cpos_for_non_creature_objects() {
    let op = |tag, value| Operand { tag, value };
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
        .insert_resource(bare_npcs())
        .add_systems(Update, script_records);

    let npc = app
        .world_mut()
        .spawn((
            ScriptName("mover".into()),
            Transform::from_translation(iso::ground(10.5, 10.5)),
            ai::Mind::new(Vec3::ZERO, 0x1, (false, true), None, [70.0, 180.0], (76, 3)),
        ))
        .id();
    app.world_mut().spawn((
        ObjectName("pillar_obj".into()),
        Transform::from_translation(iso::ground(45.5, 55.5)),
        crate::buildings::Layered {
            building: None,
            layer: 0,
            open: false,
        },
    ));
    app.world_mut()
        .resource_mut::<crate::scripts::WorldRecords>()
        .0
        .push(Record {
            kind: TELEPORT,
            body: Body::Operands(vec![
                op(0x01, Value::Str("mover".into())),
                op(0x04, Value::Name("CPOS:pillar_obj".into())),
            ]),
        });
    app.update();
    let pos = app.world().get::<Transform>(npc).unwrap().translation;
    assert_eq!(crate::paths::cell_of(pos.x, pos.z), (45, 55));
}
