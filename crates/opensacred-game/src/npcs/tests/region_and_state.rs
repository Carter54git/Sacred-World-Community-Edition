//! Tests of `EquipNPC` stripping & `0x54B0E0` admission (`#6039`), `FillRegion` parsing &
//! clipping (`#6047`), `RegionChange` on followers, unplaced creatures & objects (`#6048`),
//! `SetNPCState` follower sides, tag `0x67` spell & post-state `refit` (`#6051`), and
//! `spread_cell` building-cell exclusion (`#6061`).

use bevy::asset::AssetApp as _;
use bevy::ecs::system::RunSystemOnce as _;

use super::*;

fn streamer_with_area(at: (u32, u32), area: u8) -> Streamer {
    Streamer::empty(std::sync::Arc::new(crate::sectors::Shared {
        assets: std::path::PathBuf::new(),
        world: opensacred_data::world::World {
            sectors: vec![opensacred_data::world::SectorEntry {
                x: at.0,
                y: at.1,
                id: 0,
                file: String::new(),
                music: 0,
                area,
                dungeon: false,
                weather: Vec::new(),
                nature: 0,
                reach: None,
            }],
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

fn test_item(slot: u32, name: &str, cat: u8) -> Item {
    Item {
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
    }
}

#[test]
fn equip_npc_empty_strips_items_and_0x54b0e0_filters_non_equippable_and_jewellery() {
    let (mut makers, _) = soldiers();
    for (slot, name, cat, kind) in [
        (1729, "sword.grn", WEAPON, Some(1)),
        (1726, "sword_2handed.grn", WEAPON, Some(2)),
        (1200, "shield.grn", SHIELD, None),
        (5138, "potion.grn", 1, None),
        (3001, "amulet1.grn", 20, None),
        (3002, "amulet2.grn", 20, None),
        (3003, "amulet3.grn", 20, None),
        (3101, "ring1.grn", 8, None),
        (3102, "ring2.grn", 8, None),
        (3103, "ring3.grn", 8, None),
        (3104, "ring4.grn", 8, None),
        (3105, "ring5.grn", 8, None),
        (3200, "bridle.grn", crate::riding::BRIDLES, None),
    ] {
        makers.items.insert(slot, test_item(slot, name, cat));
        if let Some(kind) = kind {
            makers.kinds.insert(slot, kind);
        }
    }
    // Empty `EquipNPC` strips all items (`0x54CCC0(1)`).
    assert!(makers.equipped(&[1729, 1200], &[]).is_empty());
    // Non-equippable item (potion cat 1) or unknown id is rejected without stripping hands.
    assert_eq!(makers.equipped(&[1726], &[5138, 9999]), [1726]);
    // Torches `0x1600`/`0x1601` and bridles are admitted (`0x54ACC0`).
    assert_eq!(makers.equipped(&[], &[0x1600, 3200]), [0x1600, 3200]);
    // Amulet (max 2) and ring (max 4) slot capacity enforced (`0x54ACC0`).
    assert_eq!(makers.equipped(&[], &[3001, 3002, 3003]), [3001, 3002]);
    assert_eq!(
        makers.equipped(&[], &[3101, 3102, 3103, 3104, 3105]),
        [3101, 3102, 3103, 3104]
    );
}

#[test]
fn fill_region_parses_clips_and_enforces_weight_sum_gate() {
    let op = |tag, value| Operand { tag, value };
    // `Region20Init` record: box (4869..=4957, 1441..=1502) spans 4 sectors, total weight 29.
    let region20 = [
        op(0x0C, Value::I32x3([4957, 1502, 0])),
        op(0x0D, Value::I32x3([4869, 1441, 0])),
        op(0x35, Value::I32x3([1, 1, 200])),
        op(0x33, Value::I32x2([1, 3])),
        op(0x19, Value::I32x3([32, 20, 0])),
        op(0x19, Value::I32x3([48, 4, 0])),
        op(0x19, Value::I32x3([33, 5, 0])),
        op(0x08, Value::Marker),
        op(0x12, Value::Marker),
    ];
    let parsed = fill_region_of(&region20, &Places::default()).expect("Region20Init parsed");
    assert_eq!(parsed.origin, (4869, 1441));
    assert_eq!(parsed.size, (89, 62));
    assert_eq!(parsed.levels, Some((1, 3)));
    assert_eq!(parsed.fill.word, 0x1);
    assert!(parsed.fill.hostile);
    let slices = clip_region_fill(&parsed);
    let sectors: Vec<(u32, u32)> = slices.iter().map(|&(s, _)| s).collect();
    assert_eq!(sectors, [(76, 22), (77, 22), (76, 23), (77, 23)]);
    let total_cells: u32 = slices.iter().map(|(_, s)| s.size.0 * s.size.1).sum();
    assert_eq!(total_cells, 89 * 62);

    // `ZurWaldfeste54` record: single `0x19` with weight 1 -> `sum(weights) == 1 <= 1` -> None.
    let mut places = Places::default();
    places.define("p1", &[1743, 3371]);
    places.define("p2", &[1798, 3444]);
    let waldfeste = [
        op(0x0C, Value::Str("p1".into())),
        op(0x0D, Value::Str("p2".into())),
        op(0x35, Value::I32x3([1, 2, 500])),
        op(0x19, Value::I32x3([275, 1, 0])),
        op(0x08, Value::Marker),
    ];
    assert!(fill_region_of(&waldfeste, &places).is_none());

    // `0x34` sector shorthand and runtime `Npcs::add` routing to `pending_fills` vs `region_fills`.
    let by_sector = [
        op(0x34, Value::I32x2([2, 3])),
        op(0x35, Value::I32x3([1, 1, 4096])),
        op(0x19, Value::I32x3([32, 10, 1])),
    ];
    let mut npcs = bare_npcs();
    npcs.spawned.insert((2, 3));
    npcs.add(
        &[
            Record {
                kind: FILL_REGION,
                body: Body::Operands(by_sector.to_vec()),
            },
            Record {
                kind: FILL_REGION,
                body: Body::Operands(region20.to_vec()),
            },
        ],
        |_| None,
    )
    .unwrap();
    assert_eq!(npcs.pending_fills.len(), 1);
    assert_eq!(npcs.pending_fills[0].0, (2, 3));
    assert_eq!(npcs.pending_fills[0].1.origin, (128, 192));
    assert_eq!(npcs.pending_fills[0].1.size, (64, 64));
    assert_eq!(npcs.region_fills.len(), 4);
}

#[test]
fn region_change_retypes_followers_unplaced_creatures_and_objects() {
    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
    ))
    .init_asset::<Gltf>()
    .init_asset::<GltfNode>()
    .init_asset::<WorldAsset>()
    .init_asset::<Image>()
    .init_resource::<Heights>()
    .init_resource::<buildings::Buildings>()
    .init_resource::<AreaChanges>();

    let (makers, slots) = soldiers();
    let mut npcs = bare_npcs();
    npcs.makers = makers;
    npcs.slots = slots;
    // Register soldier (279) and renegade (276) in `types` so unplaced creatures resolve.
    for (id, model) in [(279, "models/soldier.glb"), (276, "models/renegade.glb")] {
        npcs.types.insert(
            id,
            Kind {
                model: model.to_owned(),
                texture: None,
                size: 1.0,
                speed: [100.0, 200.0],
                class: 1,
                base: fight::Base::default(),
                flags: 0,
                casts: true,
                woman: false,
            },
        );
    }
    // Non-creature object placement (type 279 -> 276) is now eligible for `RegionChange`.
    let obj_placement = Placement {
        object: true,
        creature: (279, 0, 0),
        model: "models/soldier.glb".into(),
        cell: (10, 10),
        name: Some("banner_1".into()),
        ..Placement::default()
    };
    assert!(obj_placement.changes());
    npcs.placements.push(obj_placement);

    let streamer = streamer_with_area((0, 0), 4);
    let pos = iso::ground(10.5, 10.5);
    let master = app.world_mut().spawn_empty().id();
    // Follower creature (unplaced, carries `Follower` + `Hired`).
    let follower_ent = app
        .world_mut()
        .spawn((
            Transform::from_translation(pos),
            crowd::InTheWay::of(0, 0, None),
            fight::Health {
                current: 50,
                most: 100,
                level: 3,
            },
            ai::Mind::new(pos, 0, (false, true), None, [100.0, 200.0], (279, 1)),
            crate::followers::Follower::of(master),
            crate::followers::Hired(crate::followers::Hire::Fights),
        ))
        .id();
    // Unplaced non-follower creature (e.g. console-spawned).
    let unplaced_ent = app
        .world_mut()
        .spawn((
            Transform::from_translation(pos),
            crowd::InTheWay::of(0, 0, None),
            fight::Health {
                current: 80,
                most: 100,
                level: 4,
            },
            ai::Mind::new(pos, 0, (false, true), None, [100.0, 200.0], (279, 1)),
        ))
        .id();
    // Placed non-creature object.
    let obj_ent = app
        .world_mut()
        .spawn((
            Transform::from_translation(pos),
            Object {
                at: pos,
                level: None,
            },
            Named(Id::Placed(0)),
            ObjectName("banner_1".into()),
        ))
        .id();

    app.insert_resource(npcs);
    app.insert_resource(streamer);
    app.world_mut()
        .resource_mut::<AreaChanges>()
        .0
        .push(quests::AreaChange {
            area: 4,
            types: vec![279, 276],
            word: quests::region_change_word([0x08, 0x12]),
            hostile: Some(true),
        });

    app.world_mut().run_system_once(region_changes).unwrap();
    // All three old entities were stripped to lingering looks (`models::linger`).
    assert!(app.world().get::<ai::Mind>(follower_ent).is_none());
    assert!(app.world().get::<ai::Mind>(unplaced_ent).is_none());
    assert!(app.world().get::<Object>(obj_ent).is_none());
    // Two new creatures of type 276 were spawned (one preserving `Hired` + `Follower`), and
    // object placement 0 was remade at type 276 with `ObjectName` kept.
    let mut new_creatures = app.world_mut().query::<(
        &ai::Mind,
        Option<&crate::followers::Hired>,
        Option<&crate::followers::Follower>,
    )>();
    let created: Vec<(u32, bool, bool)> = new_creatures
        .iter(app.world())
        .map(|(m, h, f)| {
            (
                m.creature,
                h.is_some(),
                f.is_some_and(|f| f.master == master),
            )
        })
        .collect();
    assert_eq!(created.len(), 2);
    assert!(created.iter().all(|&(c, _, _)| c == 276));
    assert!(created.iter().any(|&(_, hired, follows)| hired && follows));
    let mut new_objects = app.world_mut().query::<(&Object, &ObjectName)>();
    let objs: Vec<&str> = new_objects
        .iter(app.world())
        .map(|(_, name)| name.0.as_str())
        .collect();
    assert_eq!(objs, ["banner_1"]);
    assert_eq!(app.world().resource::<Npcs>().placements[0].creature.0, 276);
}

#[test]
fn set_npc_state_updates_follower_sides_spell_0x67_and_refits_stats() {
    // Tag `0x67` parsing (`0x461F23`–`0x461F83`): `ECS_NOSPELL` -> `Unmarked`, even spell kept,
    // odd spell zeroed by `val & 1` guard (`0x461F72`).
    let op = |tag, value| Operand { tag, value };
    let meteor = State::of(&[op(ART, Value::Str("ECS_METEOR".into()))], &[]);
    assert_eq!(meteor.spell, Some(Given::Spell(26)));
    assert!(meteor.restates());
    let firestrike = State::of(&[op(ART, Value::Str("ECS_FIRESTRIKE".into()))], &[]);
    assert_eq!(firestrike.spell, Some(Given::Spell(0)));
    let nospell = State::of(&[op(ART, Value::Str("ECS_NOSPELL".into()))], &[]);
    assert_eq!(nospell.spell, Some(Given::Unmarked));

    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
    ))
    .init_asset::<Gltf>()
    .init_asset::<Image>()
    .init_resource::<Heights>()
    .insert_resource(streamer_with_area((0, 0), 0))
    .init_resource::<AreaChanges>()
    .init_resource::<Morphs>()
    .init_resource::<ScriptAttacks>()
    .init_resource::<crate::creature_casts::PendingCasts>()
    .init_resource::<fight::Experience>()
    .init_resource::<crate::scripts::WorldRecords>()
    .add_message::<crate::scripts::ScriptLine>()
    .add_message::<crate::scripts::Partikel>()
    .add_message::<crate::pickup::Taken>()
    .insert_resource(bare_npcs());

    let pos = iso::ground(10.5, 10.5);
    let mut base = fight::Base::default();
    base.0.attributes = [20; 6];
    let arms = Arms {
        base,
        plain: false,
        model: "test.glb".into(),
        holding: Vec::new(),
        worn: Vec::new(),
        mounted: false,
        horse_pace: None,
    };
    let npc = Npc {
        gltf: Handle::default(),
        model: "test.glb".into(),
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
    };
    let mut stale_combat = arms.fight(1, &fight::Rules::default()).0;
    stale_combat.0.attack = 0.0;
    let leader = app
        .world_mut()
        .spawn((
            ScriptName("boss_1".into()),
            Transform::from_translation(pos),
            ai::Mind::new(pos, 0, (false, true), None, [100.0, 200.0], (279, 1)),
            fight::Health {
                current: 100,
                most: 100,
                level: 5,
            },
            // Intentionally stale zero combat values to prove post-state `refit_entity` runs.
            stale_combat,
            arms,
            npc,
        ))
        .id();
    let mut f1_mind = ai::Mind::new(pos, 0, (false, true), None, [100.0, 200.0], (279, 1));
    f1_mind.side = 3;
    let f1 = app
        .world_mut()
        .spawn((
            Transform::from_translation(pos),
            f1_mind,
            crate::followers::Follower::of(leader),
        ))
        .id();
    let mut f2_mind = ai::Mind::new(pos, 0x4000, (false, true), None, [100.0, 200.0], (279, 1));
    f2_mind.side = 2;
    let f2 = app
        .world_mut()
        .spawn((
            Transform::from_translation(pos),
            f2_mind,
            crate::followers::Follower::of(leader),
        ))
        .id();
    // Second-hop follower of `f1`: must NOT be touched (no recursion, `0x461BCC`).
    let mut f_nested_mind = ai::Mind::new(pos, 0, (false, true), None, [100.0, 200.0], (279, 1));
    f_nested_mind.side = 8;
    let f_nested = app
        .world_mut()
        .spawn((
            Transform::from_translation(pos),
            f_nested_mind,
            crate::followers::Follower::of(f1),
        ))
        .id();

    // `0x08` (hostile) + `0x67` (`ECS_METEOR`): leader gets spell 26 & refit combat; followers get
    // side 2; nested follower stays side 8.
    app.world_mut()
        .resource_mut::<crate::scripts::WorldRecords>()
        .0
        .push(Record {
            kind: SET_NPC_STATE,
            body: Body::Operands(vec![
                op(0x01, Value::Str("boss_1".into())),
                op(0x08, Value::Marker),
                op(ART, Value::Str("ECS_METEOR".into())),
            ]),
        });
    app.world_mut().run_system_once(script_records).unwrap();
    assert_eq!(app.world().get::<ai::Mind>(leader).unwrap().spell, 26);
    assert_eq!(app.world().get::<ai::Mind>(f1).unwrap().side, 2);
    assert_eq!(app.world().get::<ai::Mind>(f2).unwrap().side, 2);
    assert_eq!(app.world().get::<ai::Mind>(f_nested).unwrap().side, 8);
    assert!(app.world().get::<fight::Combat>(leader).unwrap().0.attack > 0.0);

    // `0x0E` (peaceful): follower without `0x4000` / side 7 becomes 3; follower with `0x4000`
    // becomes 7 (`0x461BCC`–`0x461CD5`).
    app.world_mut()
        .resource_mut::<crate::scripts::WorldRecords>()
        .0
        .push(Record {
            kind: SET_NPC_STATE,
            body: Body::Operands(vec![
                op(0x01, Value::Str("boss_1".into())),
                op(0x0E, Value::Marker),
            ]),
        });
    app.world_mut().run_system_once(script_records).unwrap();
    assert_eq!(app.world().get::<ai::Mind>(f1).unwrap().side, 3);
    assert_eq!(app.world().get::<ai::Mind>(f2).unwrap().side, 7);
    assert_eq!(app.world().get::<ai::Mind>(f_nested).unwrap().side, 8);
}

#[test]
fn spread_cell_refuses_building_cells() {
    // In `Heights::house()`, row 7 columns 4..=6 are walkable ground cells with `flags = 0x1`
    // (`BUILDING_CELL`), while row 8 is plain walkable grass (`flags = 0`).
    let heights = Heights::house();
    assert!(heights.walkable_on((5, 7), None));
    assert!(heights.is_building_cell((5, 7)));
    assert!(!heights.is_building_cell((5, 8)));

    let placement = Placement {
        cell: (5, 7),
        spread: 1,
        layer: 0,
        ..Placement::default()
    };
    let drawn = HashSet::new();
    for index in 0..32 {
        let cell = spread_cell(&placement, index, (&heights, None), &drawn).unwrap();
        assert!(
            !heights.is_building_cell(cell),
            "spread_cell returned building cell {cell:?} for index {index}"
        );
        assert_eq!(
            cell.1, 8,
            "only row 8 is non-building walkable around (5,7)"
        );
    }
}
