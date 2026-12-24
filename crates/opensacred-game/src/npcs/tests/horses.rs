//! Tests of an owned horse loaded from a save and guarded from restabling (`mount_again`,
//! `script_records`).

use bevy::asset::AssetApp;
use opensacred_data::netscript::Operand;

use super::*;

#[test]
fn a_loaded_own_horse_is_not_stabled_and_script_records_do_not_restable_it() {
    let mut app = App::new();
    app.add_plugins((
        bevy::app::TaskPoolPlugin::default(),
        bevy::asset::AssetPlugin::default(),
    ))
    .init_asset::<Gltf>()
    .init_asset::<GltfNode>()
    .init_asset::<WorldAsset>()
    .init_asset::<Image>()
    .init_resource::<Heights>()
    .init_resource::<buildings::Buildings>()
    .init_resource::<AreaChanges>()
    .init_resource::<Time<bevy::time::Real>>()
    .init_resource::<Morphs>()
    .init_resource::<ScriptAttacks>()
    .init_resource::<crate::creature_casts::PendingCasts>()
    .init_resource::<fight::Experience>()
    .init_resource::<crate::scripts::WorldRecords>()
    .add_message::<crate::scripts::ScriptLine>()
    .add_message::<crate::pickup::Taken>()
    .insert_resource(Npcs::bare(&[]));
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
        tables: crate::tables::Tables::new(&std::path::PathBuf::new()),
        shadows: None,
    });
    app.insert_resource(Streamer::empty(std::sync::Arc::clone(&shared)));
    app.insert_resource(crate::game::Data(shared));

    // A purchased stable horse's placement still carries `stock`; loading it via `mount_again`
    // must leave it with `OwnHorse` and without `Stabled`.
    let health = fight::Health {
        current: 150,
        most: 150,
        level: 4,
    };
    let placement = Placement {
        model: "horse".into(),
        name: Some("own_horse".into()),
        class: HORSES_CLASS,
        horse_class: 1,
        stock: Some("res:17321".into()),
        ..Placement::default()
    };
    let saved_horse = Following {
        made: Made::Filled((50, 50), Box::new(placement)),
        stood: Stood {
            marked: false,
            cell: (3200, 3200),
            layer: 0,
            heading: 0.0,
            health,
        },
        flags: 0,
        side: 0,
        stands: ways::InTheWay {
            stops: true,
            hostile: false,
            creature: true,
        },
        escorted: false,
        listed: false,
        hands: Vec::new(),
        given: None,
        own: None,
        effects: None,
        rises: false,
        lain: None,
        queue: SavedQueue::default(),
        talk: SavedTalk::default(),
    };
    let own_horse = mount_again(app.world_mut(), saved_horse).expect("the own horse spawns");
    assert!(
        app.world()
            .get::<crate::riding::OwnHorse>(own_horse)
            .is_some()
    );
    assert!(
        app.world()
            .get::<crate::stables::Stabled>(own_horse)
            .is_none()
    );

    // A second, unowned horse named `stable_horse` still takes `Stabled` from `SetNPCState` 0x63,
    // while `own_horse` does not.
    let unowned_horse = app
        .world_mut()
        .spawn((
            ScriptName("stable_horse".into()),
            Transform::default(),
            ai::Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (551, 4)),
            crate::riding::Horse { class: 1 },
        ))
        .id();
    let set_stock = |name: &str| Record {
        kind: SET_NPC_STATE,
        body: Body::Operands(vec![
            Operand {
                tag: 0x01,
                value: Value::Str(name.into()),
            },
            Operand {
                tag: 0x63,
                value: Value::Str("res:17321".into()),
            },
        ]),
    };
    app.world_mut()
        .resource_mut::<crate::scripts::WorldRecords>()
        .0 = vec![set_stock("own_horse"), set_stock("stable_horse")];
    app.add_systems(Update, script_records);
    app.update();
    assert!(
        app.world()
            .get::<crate::stables::Stabled>(own_horse)
            .is_none()
    );
    assert_eq!(
        app.world().get::<crate::stables::Stabled>(unowned_horse),
        Some(&crate::stables::Stabled {
            trader: "res:17321".into(),
        })
    );
}
