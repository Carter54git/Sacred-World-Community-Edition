//! Tests of NPC pace, horse-class pace, effect 15 time factor, dismount speed restoration, and
//! `arms::rearm` effect preservation (`repace`, `refit`, `dismount_ridden`, `rearm`).

use super::*;

#[test]
fn effect_15_time_factor_scales_npc_walk_clip_once_not_squared() {
    use bevy::time::TimeUpdateStrategy;
    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        bevy::animation::AnimationPlugin,
        crate::npc_time::NpcTimePlugin,
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        100,
    )))
    .init_resource::<crowd::Nearest>()
    .insert_resource(hero::GameSpeed(1.25))
    .add_systems(Update, stance);

    let mut clip = AnimationClip::default();
    clip.set_duration(100.0);
    let clip = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(clip);
    let mut graph = AnimationGraph::new();
    let idle = graph.add_clip(clip.clone(), 1.0, graph.root);
    let walk = graph.add_clip(clip, 1.0, graph.root);
    let graph_handle = app
        .world_mut()
        .resource_mut::<Assets<AnimationGraph>>()
        .add(graph);
    let mut player = AnimationPlayer::default();
    let mut transitions = AnimationTransitions::new();
    transitions.play(&mut player, idle, Duration::ZERO).repeat();
    let player_entity = app
        .world_mut()
        .spawn((
            player,
            transitions,
            AnimationGraphHandle(graph_handle.clone()),
        ))
        .id();

    let clips = Clips {
        graph: graph_handle,
        idle,
        walk: Some(walk),
        run: None,
        fly: None,
        stance: None,
        idle_again: idle,
        stance_again: None,
        talk: None,
        fun: [None; 4],
        attacks: Vec::new(),
        dying: Vec::new(),
        scripted: HashMap::new(),
        layered: None,
    };
    let mut mind = ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (1, 0));
    mind.fly = 90.0;
    let mut npc = Npc {
        graph: Some(clips),
        ..Npc::with_player(player_entity)
    };
    let arms = Arms {
        base: fight::Base::default(),
        plain: false,
        model: String::new(),
        holding: Vec::new(),
        worn: Vec::new(),
        mounted: false,
    };
    let rules = fight::Rules::default();
    let mut combat = arms.fight(1, &rules).0;
    let time_effect = Effect::new(opensacred_rules::fight::TIME, 0.5);
    refit(
        &arms,
        1,
        &rules,
        &[time_effect],
        (&mut mind, &mut combat, &mut npc),
    );
    // World speeds scale by pace (1.30) * time_factor (0.5) = 0.65, while npc.pace stays 1.30.
    assert!((npc.pace() - 1.30).abs() < 1e-6);
    assert!((npc.time() - 0.5).abs() < 1e-6);
    assert!((mind.speed - 70.0 * 1.30 * 0.5).abs() < 1e-3);

    let mut effects = crate::effects::Effects::default();
    effects.add(time_effect, 60.0);
    let mut walking = Walk::to(Vec3::new(100.0, 0.0, 0.0), None, 70.0);
    walking.moved = true;
    app.world_mut().spawn((npc, mind, effects, walking));

    // Frame 1 transitions to walk; frames 2-3 measure elapsed advance over 0.1 s.
    app.update();
    app.update();
    let before = app
        .world()
        .get::<AnimationPlayer>(player_entity)
        .and_then(|p| p.animation(walk))
        .expect("walk clip playing")
        .seek_time();
    app.update();
    let after = app
        .world()
        .get::<AnimationPlayer>(player_entity)
        .and_then(|p| p.animation(walk))
        .expect("walk clip playing")
        .seek_time();
    // 1.25 * 1.30 * 0.5 = 0.8125 (0.08125 s per 0.1 s tick), NOT 1.25 * 1.30 * 0.25 = 0.40625.
    let rate = (after - before) / 0.1;
    assert!(
        (rate - 1.25 * 1.30 * 0.5).abs() < 1e-3,
        "expected clip rate 0.8125, got {rate}"
    );
}

#[test]
fn horse_spawn_and_refit_keep_balance_horse_class_pace() {
    use bevy::asset::AssetApp;
    use bevy::ecs::system::SystemState;
    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
    ))
    .init_asset::<Gltf>()
    .init_asset::<GltfNode>()
    .init_asset::<WorldAsset>()
    .init_asset::<Image>();
    let placement = Placement {
        class: HORSES_CLASS,
        horse_class: 3,
        speed: [80.0, 200.0],
        ..Placement::default()
    };
    let horses = vec![(3_u32, [160_u32, 0, 0, 0, 0, 0, 0])];
    let rules = fight::Rules::default();
    let templates = fight::Templates::default();
    let heights = Heights::default();
    let states = buildings::Buildings::default();
    let world = app.world_mut();
    let mut state = SystemState::<(Commands, Res<AssetServer>)>::new(world);
    let (mut commands, assets) = state.get_mut(world).expect("spawn state");
    let horse = spawn(
        &mut commands,
        &placement,
        &heights,
        &states,
        &assets,
        (
            1,
            &rules,
            (&templates, &opensacred_rules::drops::Sockets::default()),
            &horses,
        ),
    );
    state.apply(world);

    let npc = world.get::<Npc>(horse).expect("horse npc");
    let mind = world.get::<ai::Mind>(horse).expect("horse mind");
    assert!((npc.pace() - 1.60).abs() < 1e-6);
    assert!((mind.speed - 80.0 * 1.60).abs() < 1e-3);
    assert!((mind.run - 200.0 * 1.60).abs() < 1e-3);

    // levels::refit must preserve horse-class pace (1.60) rather than resetting to 1.30.
    let arms = world.get::<Arms>(horse).expect("horse arms").clone();
    let mut mind = mind.clone();
    let mut combat = *world.get::<fight::Combat>(horse).expect("horse combat");
    let mut npc = Npc {
        pace: npc.pace(),
        time: npc.time(),
        ..Npc::with_player(Entity::PLACEHOLDER)
    };
    refit(&arms, 1, &rules, &[], (&mut mind, &mut combat, &mut npc));
    assert!((npc.pace() - 1.60).abs() < 1e-6);
    assert!((mind.speed - 80.0 * 1.60).abs() < 1e-3);
    assert!((mind.run - 200.0 * 1.60).abs() < 1e-3);

    // Slow effect subtracts from the horse's `w0` pace rather than being overwritten.
    let slow = [Effect {
        id: opensacred_rules::fight::effects::SLOWS,
        whole: 30,
        value: 0.0,
        art: 0,
        level: 0,
    }];
    refit(&arms, 1, &rules, &slow, (&mut mind, &mut combat, &mut npc));
    assert!((combat.0.pace - 130.0).abs() < 1e-6);
    assert!((npc.pace() - 1.30).abs() < 1e-6);
    assert!((mind.speed - 80.0 * 1.30).abs() < 1e-3);
    assert!((mind.run - 200.0 * 1.30).abs() < 1e-3);
}

#[test]
fn dismount_preserves_pace_and_rearm_preserves_effect_15_time_factor() {
    // 1. dismount_ridden scales own creature speeds by npc.pace * npc.time.
    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
    ));
    let mut npcs = Npcs::bare(&[]);
    npcs.makers.speeds.insert(42, [70, 180]);
    app.insert_resource(npcs)
        .insert_resource(fight::Rules::default());
    let horse = app
        .world_mut()
        .spawn((Transform::default(), crate::riding::Horse { class: 1 }))
        .id();
    let mut rider_mind =
        ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [200.0, 400.0], (42, 0));
    rider_mind.thinks.rides = true;
    let rider = app
        .world_mut()
        .spawn((
            Transform::default(),
            rider_mind,
            Npc {
                pace: 1.30,
                time: 0.5,
                ..Npc::with_player(Entity::PLACEHOLDER)
            },
            crate::riding::Seat::Riding {
                horse,
                speeds: [100.0, 200.0],
                offset: Vec3::ZERO,
            },
        ))
        .id();
    app.world_mut()
        .entity_mut(horse)
        .insert(crate::riding::Ridden::by(rider, None));
    dismount_ridden(app.world_mut(), horse);
    let mind = app.world().get::<ai::Mind>(rider).expect("rider mind");
    assert!(!mind.thinks.rides);
    assert!((mind.thinks.speed - 70.0 * 1.30 * 0.5).abs() < 1e-3);
    assert!((mind.thinks.run - 180.0 * 1.30 * 0.5).abs() < 1e-3);

    // 2. arms::rearm applies active effects including effect 15 time_factor.
    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        bevy::world_serialization::WorldSerializationPlugin,
    ))
    .insert_resource(Npcs::bare(&[]))
    .insert_resource(fight::Rules::default())
    .add_systems(Update, rearm);

    let mut mind = ai::Mind::new(
        Vec3::ZERO,
        0,
        (false, false),
        None,
        [70.0 * 1.30, 180.0 * 1.30],
        (1, 0),
    );
    mind.fly = 90.0 * 1.30;
    let arms = Arms {
        base: fight::Base::default(),
        plain: false,
        model: String::new(),
        holding: Vec::new(),
        worn: Vec::new(),
        mounted: false,
    };
    let initial = arms.fight(1, &fight::Rules::default()).0;
    let mut effects = crate::effects::Effects::default();
    effects.add(Effect::new(opensacred_rules::fight::TIME, 0.5), 60.0);
    let npc_entity = app
        .world_mut()
        .spawn((
            Rearms {
                away: Vec::new(),
                takes: Vec::new(),
                wears: Vec::new(),
                disarmed: false,
                damage_kind: 0,
            },
            arms,
            Npc {
                pace: 1.30,
                time: 1.0,
                ..Npc::with_player(Entity::PLACEHOLDER)
            },
            mind,
            initial,
            effects,
            Transform::default(),
        ))
        .id();

    app.update();
    let npc = app.world().get::<Npc>(npc_entity).expect("rearmed npc");
    let mind = app
        .world()
        .get::<ai::Mind>(npc_entity)
        .expect("rearmed mind");
    assert!((npc.pace() - 1.30).abs() < 1e-6);
    assert!((npc.time() - 0.5).abs() < 1e-6);
    assert!((mind.speed - 70.0 * 1.30 * 0.5).abs() < 1e-3);
}

#[test]
fn minimummy_dagger_rearm_collapses_most_damage_into_chosen_kind() {
    let mut words = vec![0_u32; 53];
    words[0] = opensacred_rules::casts::DAGGER;
    words[5] = 1;
    words[6] = 50;
    words[8..11].copy_from_slice(&[100, 30, 30]);
    words[11..14].copy_from_slice(&[100, 20, 20]);
    words[14..17].copy_from_slice(&[100, 25, 25]);
    words[17..20].copy_from_slice(&[100, 25, 25]);
    let mut npcs = Npcs::bare(&[]);
    npcs.items = fight::Templates::new(
        &[opensacred_data::tables::WeaponModifier {
            id: 0,
            words,
            entries: Vec::new(),
        }],
        &[],
    );
    npcs.gear.insert(
        opensacred_rules::casts::DAGGER,
        Gear {
            category: WEAPON,
            kind: Some(1),
            parent: 0,
            model: None,
            texture: None,
            counts: true,
            sound: 0,
            size: 50.0,
            group: 0,
            ogre: false,
        },
    );
    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        bevy::world_serialization::WorldSerializationPlugin,
    ))
    .insert_resource(npcs)
    .insert_resource(fight::Rules::default())
    .add_systems(Update, rearm);

    let mut mind = ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (1, 0));
    mind.level = 20;
    let arms = Arms {
        base: fight::Base::default(),
        plain: false,
        model: String::new(),
        holding: Vec::new(),
        worn: Vec::new(),
        mounted: false,
    };
    let initial = arms.fight(20, &fight::Rules::default()).0;
    let npc_entity = app
        .world_mut()
        .spawn((
            Rearms::dagger(2),
            arms,
            Npc::with_player(Entity::PLACEHOLDER),
            mind,
            initial,
            crate::effects::Effects::default(),
            Transform::default(),
        ))
        .id();

    app.update();
    let (_, values) = app
        .world()
        .get::<Arms>(npc_entity)
        .and_then(Arms::right)
        .expect("rearmed dagger in right hand");
    let values = values.expect("made dagger values");
    // Fire (`damage_kind = 2`, index 1) holds the entire most-damage sum; other mosts are 0.
    assert!(values.damage[1][1] > 0.0, "{:?}", values.damage);
    assert_eq!(values.damage[0][1], 0.0);
    assert_eq!(values.damage[2][1], 0.0);
    assert_eq!(values.damage[3][1], 0.0);
}

#[test]
fn fill_sector_items_use_shared_level_capped_at_300_not_per_creature_grade() {
    let mut weapon_words = vec![0_u32; 53];
    weapon_words[0] = 1712;
    weapon_words[5] = 1;
    weapon_words[6] = 50;
    weapon_words[8..11].copy_from_slice(&[100, 100, 100]);
    let mut armour_words = vec![0_u32; 53];
    armour_words[0] = 4053;
    armour_words[5] = 1;
    armour_words[6] = 50;
    armour_words[20..23].copy_from_slice(&[100, 100, 100]);
    let templates = fight::Templates::new(
        &[
            opensacred_data::tables::WeaponModifier {
                id: 0,
                words: weapon_words,
                entries: Vec::new(),
            },
            opensacred_data::tables::WeaponModifier {
                id: 1,
                words: armour_words,
                entries: Vec::new(),
            },
        ],
        &[],
    );
    let spawn_with = |fill_items_level: Option<u32>, grade: u32| -> (f32, f32) {
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            bevy::world_serialization::WorldSerializationPlugin,
        ));
        let heights = Heights::default();
        let states = crate::buildings::Buildings::default();
        let rules = fight::Rules::default();
        let assets = app.world().resource::<AssetServer>().clone();
        let placement = Placement {
            creature: (76, 0, 0),
            cell: (10, 10),
            holding: vec![InHand {
                item: 1712,
                category: WEAPON,
                kind: Some(1),
                hand: Hand::Right,
            }],
            worn: vec![(4053, 6)],
            fill_items_level,
            ..Placement::default()
        };
        let entity = {
            let mut commands = app.world_mut().commands();
            entities::spawn(
                &mut commands,
                &placement,
                &heights,
                &states,
                &assets,
                (
                    grade,
                    &rules,
                    (&templates, &opensacred_rules::drops::Sockets::default()),
                    &[],
                ),
            )
        };
        app.world_mut().flush();
        let arms = app.world().get::<Arms>(entity).expect("spawned arms");
        let held_dmg = arms.right().and_then(|(_, v)| v).unwrap().damage[0][1];
        let worn_res = arms.worn[0].2.unwrap().resistance[0];
        (held_dmg, worn_res)
    };
    // Fill creature with shared level 10 spawned at dungeon/clamped grade 40 makes items at 10.
    let at_10 = spawn_with(None, 10);
    let fill_10_at_40 = spawn_with(Some(10), 40);
    let at_40 = spawn_with(None, 40);
    assert_eq!(fill_10_at_40, at_10);
    assert!(at_40.0 > at_10.0 && at_40.1 > at_10.1);
    // Shared level above 300 is capped at 300.
    assert_eq!(spawn_with(Some(350), 40), spawn_with(None, 300));
}

#[test]
fn create_npc_remakes_only_category_5_weapons_with_quality_pass_unless_tag_0x7b() {
    use opensacred_data::tables::{
        Balance, BalanceList, BalanceValue, BalanceVariable, Weapon, WeaponModifier,
    };

    let mut balance = Balance::default();
    balance.variables.push(BalanceVariable {
        name: "SlotFeasibility".into(),
        offset: 0,
        value: BalanceValue::I32(1000),
    });
    balance.variables.push(BalanceVariable {
        name: "SlotFeasibility2".into(),
        offset: 0,
        value: BalanceValue::I32(0),
    });
    balance.item_families.push(BalanceList {
        key: 0,
        records: vec![[u32::MAX, u32::MAX, 2], [809, 809, 100]],
    });
    balance
        .effect_norms
        .push(opensacred_data::tables::EffectNorm {
            slot: 9,
            values: [0.0, 0.0, 20.0, 10.0, 1.0, 1.0],
        });
    let sockets = opensacred_rules::drops::Sockets::of(Some(&balance));

    let mut weapon_words = vec![0_u32; 53];
    weapon_words[0] = 1712;
    weapon_words[5] = 1;
    weapon_words[6] = 50;
    weapon_words[8..11].copy_from_slice(&[100, 100, 100]);
    weapon_words[38] = 0;
    let mut armour_words = vec![0_u32; 53];
    armour_words[0] = 4053;
    armour_words[5] = 1;
    armour_words[6] = 50;
    armour_words[20..23].copy_from_slice(&[100, 100, 100]);
    armour_words[38] = 0;

    // Distinct static `Weapon.pak` records for both weapon (1712) and armour (4053).
    let mut static_weapon = vec![0_u16; 65];
    static_weapon[12] = 7; // damage[0][0]
    static_weapon[16] = 9; // damage[0][1]
    let mut static_armour = vec![0_u16; 65];
    static_armour[23] = 33; // resistance[0]
    let templates = fight::Templates::new(
        &[
            WeaponModifier {
                id: 0,
                words: weapon_words,
                entries: Vec::new(),
            },
            WeaponModifier {
                id: 1,
                words: armour_words,
                entries: Vec::new(),
            },
        ],
        &[
            Weapon {
                id: 1712,
                parent: 0,
                name: String::new(),
                floats_00: [0.0; 5],
                bytes_14: [0; 4],
                float_18: 0.0,
                bytes_1c: [0; 8],
                words_84: static_weapon,
            },
            Weapon {
                id: 4053,
                parent: 0,
                name: String::new(),
                floats_00: [0.0; 5],
                bytes_14: [0; 4],
                float_18: 0.0,
                bytes_1c: [0; 8],
                words_84: static_armour,
            },
        ],
    )
    .with_balance(Some(&balance));

    let spawn_npc = |keep_items: bool| -> (
        opensacred_rules::fight::ItemValues,
        opensacred_rules::fight::ItemValues,
    ) {
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            bevy::world_serialization::WorldSerializationPlugin,
        ));
        let heights = Heights::default();
        let states = crate::buildings::Buildings::default();
        let rules = fight::Rules::default();
        let assets = app.world().resource::<AssetServer>().clone();
        let placement = Placement {
            creature: (76, 0, 0),
            cell: (10, 10),
            made: (false, true),
            keep_items,
            holding: vec![InHand {
                item: 1712,
                category: WEAPON,
                kind: Some(1),
                hand: Hand::Right,
            }],
            worn: vec![(4053, 6)],
            ..Placement::default()
        };
        let entity = {
            let mut commands = app.world_mut().commands();
            entities::spawn(
                &mut commands,
                &placement,
                &heights,
                &states,
                &assets,
                (20, &rules, (&templates, &sockets), &[]),
            )
        };
        app.world_mut().flush();
        let arms = app.world().get::<Arms>(entity).expect("spawned arms");
        (
            arms.right().and_then(|(_, v)| v).unwrap(),
            arms.worn[0].2.unwrap(),
        )
    };

    // Without tag 0x7B: category-5 weapon is remade at level 20 with sockets/quality pass;
    // category-6 armour stays at its static `Weapon.pak` record (33 resistance, no sockets).
    let (weapon, armour) = spawn_npc(false);
    assert_ne!(weapon.damage[0][1], 9.0);
    assert_ne!(weapon.sockets[0], 0);
    assert_eq!(armour.resistance[0], 33.0);
    assert_eq!(armour.sockets, [0; 8]);

    // With tag 0x7B (`keep_items = true`): weapon is kept at its static record too.
    let (kept_weapon, kept_armour) = spawn_npc(true);
    assert_eq!(kept_weapon.damage[0], [7.0, 9.0]);
    assert_eq!(kept_weapon.sockets, [0; 8]);
    assert_eq!(kept_armour.resistance[0], 33.0);
}

#[test]
fn gait_fallback_speeds_apply_on_spawn_rearm_and_dismount_and_spare_small_spider() {
    // `#6757`: `0x5467A0` walk->run (`40..=42`) and run->walk (`27..=29`) fallbacks overwrite
    // `+0x1F8` gait speeds on spawn, rearm, and dismount, while creature 71 keeps `[30, 200]`.
    let spawn_speeds = |creature: u32, slots: motions::Slots, speed: [f32; 2]| -> [f32; 2] {
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            bevy::world_serialization::WorldSerializationPlugin,
        ));
        let heights = Heights::default();
        let states = crate::buildings::Buildings::default();
        let rules = fight::Rules::default();
        let templates = fight::Templates::default();
        let sockets = opensacred_rules::drops::Sockets::of(None);
        let assets = app.world().resource::<AssetServer>().clone();
        let placement = Placement {
            creature: (creature, 0, 0),
            speed,
            clips: ClipNames::of(&slots, 0),
            ..Placement::default()
        };
        let entity = {
            let mut commands = app.world_mut().commands();
            entities::spawn(
                &mut commands,
                &placement,
                &heights,
                &states,
                &assets,
                (1, &rules, (&templates, &sockets), &[]),
            )
        };
        app.world_mut().flush();
        let npc = app.world().get::<Npc>(entity).unwrap();
        let mind = app.world().get::<ai::Mind>(entity).unwrap();
        [mind.speed / npc.pace(), mind.run / npc.pace()]
    };

    let assert_near = |got: [f32; 2], want: [f32; 2]| {
        assert!(
            (got[0] - want[0]).abs() < 1e-3 && (got[1] - want[1]).abs() < 1e-3,
            "got={got:?} want={want:?}"
        );
    };

    let run_only = motions::Slots::of([(1, "IDLE"), (40, "RUN")]);
    assert_near(spawn_speeds(76, run_only, [70.0, 180.0]), [180.0, 180.0]);

    let walk_only = motions::Slots::of([(1, "IDLE"), (27, "WALK")]);
    assert_near(
        spawn_speeds(76, walk_only.clone(), [70.0, 180.0]),
        [70.0, 70.0],
    );
    assert_near(
        spawn_speeds(SMALL_SPIDER, walk_only, [30.0, 200.0]),
        [30.0, 200.0],
    );

    // Rearm: class 3 has own walk `30` (and falls back to run `40`), while class 1 has no
    // `27..=29` walk slot so walk falls back to run `40` (`walk_runs = true`).
    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        bevy::world_serialization::WorldSerializationPlugin,
    ));
    let model = "models/test_rearm.glb".to_owned();
    let mut npcs = Npcs::bare(&[]);
    npcs.makers.speeds.insert(42, [70, 180]);
    npcs.slots.insert(
        model.clone(),
        motions::Slots::of([(1, "IDLE"), (30, "WALK_3"), (40, "RUN_0")]),
    );
    npcs.gear.insert(
        1729,
        Gear {
            category: WEAPON,
            kind: Some(1),
            parent: 0,
            model: None,
            texture: None,
            counts: true,
            sound: 0,
            size: 50.0,
            group: 0,
            ogre: false,
        },
    );
    app.insert_resource(npcs)
        .insert_resource(fight::Rules::default())
        .add_systems(Update, rearm);

    let mind = ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (42, 0));
    let arms = Arms {
        base: fight::Base::default(),
        plain: false,
        model: model.clone(),
        holding: vec![(
            InHand {
                item: 1730,
                category: WEAPON,
                kind: Some(3),
                hand: Hand::Right,
            },
            None,
        )],
        worn: Vec::new(),
        mounted: false,
    };
    let initial = arms.fight(1, &fight::Rules::default()).0;
    let entity = app
        .world_mut()
        .spawn((
            Rearms {
                away: vec![Hand::Right],
                takes: vec![(1729, Hand::Right, None)],
                wears: Vec::new(),
                disarmed: false,
                damage_kind: 0,
            },
            arms,
            Npc::with_player(Entity::PLACEHOLDER),
            mind,
            initial,
            Transform::default(),
        ))
        .id();
    app.update();
    let npc = app.world().get::<Npc>(entity).unwrap();
    let mind = app.world().get::<ai::Mind>(entity).unwrap();
    assert!((mind.speed - 180.0 * npc.pace()).abs() < 1e-3);
    assert!((mind.run - 180.0 * npc.pace()).abs() < 1e-3);

    // Dismount: walk-only slots (`27`, no `40`) substitute `run -> walk` (`70`).
    let mut world = bevy::prelude::World::new();
    let mut npcs = Npcs::bare(&[]);
    npcs.makers.speeds.insert(42, [70, 180]);
    npcs.slots.insert(
        model.clone(),
        motions::Slots::of([(1, "IDLE"), (27, "WALK_0")]),
    );
    world.insert_resource(npcs);
    let horse = world
        .spawn((Transform::default(), crate::riding::Horse { class: 1 }))
        .id();
    let mut rider_mind =
        ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [200.0, 400.0], (42, 0));
    rider_mind.thinks.rides = true;
    let rider = world
        .spawn((
            Transform::default(),
            rider_mind,
            Arms {
                base: fight::Base::default(),
                plain: false,
                model,
                holding: Vec::new(),
                worn: Vec::new(),
                mounted: true,
            },
            Npc {
                pace: 1.0,
                time: 1.0,
                ..Npc::with_player(Entity::PLACEHOLDER)
            },
            crate::riding::Seat::Riding {
                horse,
                speeds: [100.0, 200.0],
                offset: Vec3::ZERO,
            },
        ))
        .id();
    world
        .entity_mut(horse)
        .insert(crate::riding::Ridden::by(rider, None));
    dismount_ridden(&mut world, horse);
    let mind = world.get::<ai::Mind>(rider).unwrap();
    assert!((mind.speed - 70.0).abs() < 1e-3);
    assert!((mind.run - 70.0).abs() < 1e-3);
}
