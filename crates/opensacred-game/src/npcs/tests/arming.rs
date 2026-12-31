//! Tests of how a creature is armed by the `MakeGroup` rules and by the general maker (docs/re/spawning.md, "`MakeGroup`"), and by a spawn's items.

use super::*;

/// `wea.bin`'s lists replace the scripts' pools, each the whole of its pool, an empty one
/// emptying it; a pool past them stays the scripts' (#2651).
#[test]
fn the_weapon_groups_replace_the_scripts_pools() {
    use opensacred_data::tables::WeaponGroup;
    let scripts = HashMap::from([
        (0, vec![10, 11]),
        (1, vec![20]),
        (2, vec![30]),
        (200, vec![1773]),
    ]);
    assert_eq!(with_groups(scripts.clone(), None), scripts);
    let mut groups = vec![
        WeaponGroup {
            id: 0,
            items: vec![10, 11],
        },
        WeaponGroup {
            id: 1,
            items: Vec::new(),
        },
        WeaponGroup {
            id: 2,
            items: vec![31, 31],
        },
    ];
    let pools = with_groups(scripts.clone(), Some(&groups));
    assert_eq!(
        pools,
        HashMap::from([(0, vec![10, 11]), (2, vec![31, 31]), (200, vec![1773])])
    );
    // Pool 200 addressed directly by `WeaponGroup::id` without padding intermediate pools.
    groups.push(WeaponGroup {
        id: 200,
        items: vec![1833],
    });
    assert_eq!(with_groups(scripts, Some(&groups))[&200], [1833]);
}

#[test]
fn a_create_npc_of_the_operand_54_is_armed_by_the_rules_and_by_its_hands() {
    // `Kopfgeldauswahl`'s targets carry `54` 0 (#3072); a negative one, or none, arms by no
    // rule, the last `54` counting.
    let op = |value| Operand {
        tag: BY_RULES,
        value: Value::I32(value),
    };
    assert!(by_rules(&[op(0)]));
    assert!(by_rules(&[op(-1), op(3)]));
    assert!(!by_rules(&[op(-1)]));
    assert!(!by_rules(&[op(0), op(-1)]));
    assert!(!by_rules(&[]));
    // Armed by its type's rule: a sword in its right hand, its clips by it.
    let (makers, _) = soldiers();
    let item = |slot, category: u8| Item {
        slot,
        kind: 2,
        class: 0,
        subclass: 0,
        name: "sword.grn".into(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0, 0, 0, 0, 0, 0, u32::from(category) << 16, 0],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0; 10],
    };
    let models = HashMap::from([("SWORD.GRN".to_owned(), "models/sword.glb".to_owned())]);
    let sword = item(1729, WEAPON);
    let gear = gear_table(
        &HashMap::from([(1729, &sword)]),
        &[],
        &HashMap::from([(1729, 1)]),
        &[],
        (&models, &HashMap::new()),
        [1729].iter(),
    );
    let pools = HashMap::from([(5, vec![1729])]);
    let rules = [Rule {
        types: vec![313],
        items: [(5, 100), (0, 0), (-1, 0)],
        spells: Vec::new(),
        name: None,
    }];
    let mut placement = Placement {
        made: (false, true),
        ..Placement::default()
    };
    let held = arm_by_rules(
        &mut placement,
        (&rules, 313),
        (
            &pools,
            &gear,
            &makers.switches,
            &HashMap::new(),
            &HashMap::new(),
        ),
        (
            false,
            |_, _: &mut spawning::Rng| None,
            |_: &mut spawning::Rng| None,
        ),
        (300, 1),
        &mut spawning::Rng::of(0, 0, 0),
    );
    assert_eq!(held, [1729]);
    assert_eq!(placement.holding.len(), 1);
    assert_eq!(placement.equipment[0].item, 1729);
    assert_eq!(
        placement.ruled,
        RuledItems {
            held: true,
            worn: false
        }
    );
    // A type of no rule, whose model has none of the general maker's slots and whose type
    // has no list of its own, takes nothing (#3185).
    let mut bare = Placement::default();
    let none = arm_by_rules(
        &mut bare,
        (&rules, 43),
        (
            &pools,
            &gear,
            &makers.switches,
            &HashMap::new(),
            &HashMap::new(),
        ),
        (
            false,
            |_, _: &mut spawning::Rng| None,
            |_: &mut spawning::Rng| None,
        ),
        (300, 1),
        &mut spawning::Rng::of(0, 0, 0),
    );
    assert!(none.is_empty() && bare.equipment.is_empty());
    assert_eq!(bare.ruled, RuledItems::default());
    // A type of no rule whose model strikes two weapons (`0x77`) takes them by the general
    // maker at an odd draw: a weapon of the kind 1 asked; at an even one nothing.
    let slots = HashMap::from([(
        "bandit.glb".to_owned(),
        motions::Slots::of([(spawning::GENERAL_TWO_WEAPONS, "attack")]),
    )]);
    let (mut armed, mut unarmed, mut asked) = (0, 0, Vec::new());
    for seed in 0..40 {
        let mut general = Placement {
            model: "bandit.glb".to_owned(),
            ..Placement::default()
        };
        let held = arm_by_rules(
            &mut general,
            (&rules, 43),
            (&pools, &gear, &makers.switches, &slots, &HashMap::new()),
            (
                true,
                |kind, _: &mut spawning::Rng| {
                    asked.push(kind);
                    Some(1729)
                },
                |_: &mut spawning::Rng| None,
            ),
            (300, 1),
            &mut spawning::Rng::of(0, 0, seed),
        );
        if held.is_empty() {
            unarmed += 1;
        } else {
            armed += 1;
            assert_eq!(held[0], 1729);
        }
    }
    assert!(armed > 0 && unarmed > 0, "{armed} {unarmed}");
    assert!(asked.iter().all(|&kind| kind == spawning::BLADE));
}

/// Fills armed via `arm_by_rules` make all held and worn items at `fill_items_level` (never
/// overridden by `RuledItems`), and hostile `CreateNPC` bosses levelled at spawn remake all held
/// and worn items at `grade` with quality key 0 (`0x550E50`).
#[test]
fn fills_use_fill_items_level_and_hostile_ruled_bosses_remake_all_items_at_grade() {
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
    let (sword, shield, shirt) = (1729_u32, 1200_u32, 1400_u32);
    let templates = fight::Templates::new(
        &[
            make_modifier(sword, 30, 0),
            make_modifier(shield, 0, 15),
            make_modifier(shirt, 0, 20),
        ],
        &[],
    );
    let item = |slot, category: u8, name: &str| Item {
        slot,
        kind: 2,
        class: 0,
        subclass: 0,
        name: name.into(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0, 0, 0, 0, 0, 0, u32::from(category) << 16, 0],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0; 10],
    };
    let sword_item = item(sword, WEAPON, "sword.grn");
    let shield_item = item(shield, SHIELD, "shield.grn");
    let shirt_item = item(shirt, 6, "shirt.grn");
    let gear = gear_table(
        &HashMap::from([
            (sword, &sword_item),
            (shield, &shield_item),
            (shirt, &shirt_item),
        ]),
        &[],
        &HashMap::from([(sword, 1)]),
        &[],
        (&HashMap::new(), &HashMap::new()),
        [sword, shield, shirt].iter(),
    );
    let pools = HashMap::from([(1, vec![sword]), (2, vec![shield]), (3, vec![shirt])]);
    let rules_vec = [Rule {
        types: vec![313],
        items: [(1, 100), (2, 100), (3, 100)],
        spells: Vec::new(),
        name: None,
    }];
    // Silver difficulty (`BaseOffLevel = 1, OffLevelProz = 9`) so `on_bronze(grade) != grade`.
    let balance = opensacred_data::tables::Balance {
        variables: vec![
            opensacred_data::tables::BalanceVariable {
                name: "BaseOffLevel".into(),
                offset: 0,
                value: opensacred_data::tables::BalanceValue::I32s(vec![1, 3, 5, 8, 0, 0]),
            },
            opensacred_data::tables::BalanceVariable {
                name: "OffLevelProz".into(),
                offset: 0,
                value: opensacred_data::tables::BalanceValue::I32s(vec![9, 14, 19, 25, 0, 0]),
            },
        ],
        ..opensacred_data::tables::Balance::default()
    };
    let silver = fight::Rules(opensacred_rules::fight::Rules::at(
        Some(&balance),
        opensacred_rules::drops::Difficulty::Silver,
    ));

    // 1. Fill placement (`made = (true, false)`) armed via `arm_by_rules` on Silver: `ruled` stays
    // false, and sword, shield, and shirt are all made at `fill_items_level = 40` (not `on_bronze`
    // or level 0).
    let mut fill_p = Placement {
        creature: (313, 0, 0),
        cell: (10, 10),
        made: (true, false),
        fill_items_level: Some(40),
        ..Placement::default()
    };
    arm_by_rules(
        &mut fill_p,
        (&rules_vec, 313),
        (&pools, &gear, &[], &HashMap::new(), &HashMap::new()),
        (
            false,
            |_, _: &mut spawning::Rng| None,
            |_: &mut spawning::Rng| None,
        ),
        (40, 40),
        &mut spawning::Rng::of(0, 0, 0),
    );
    assert_eq!(fill_p.ruled, RuledItems::default());
    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
    ));
    let heights = Heights::default();
    let states = crate::buildings::Buildings::default();
    let assets = app.world().resource::<AssetServer>().clone();
    let sockets = opensacred_rules::drops::Sockets::default();
    let fill_entity = {
        let mut commands = app.world_mut().commands();
        entities::spawn(
            &mut commands,
            &fill_p,
            &heights,
            &states,
            &assets,
            (40, &silver, (&templates, &sockets), &[]),
        )
    };
    // 2. Hostile `BY_RULES` `CreateNPC` boss (`made = (false, true)`, `side = 2`) levelled at
    // spawn at `grade = 30` on Silver: all three items are made at level 30 with quality key 0.
    let boss_p = Placement {
        creature: (313, 0, 0x1),
        cell: (10, 10),
        made: (false, true),
        side: 2,
        rank: fight::Rank::Boss,
        ruled: RuledItems {
            held: true,
            worn: true,
        },
        holding: fill_p.holding.clone(),
        worn: fill_p.worn.clone(),
        ..Placement::default()
    };
    let boss_entity = {
        let mut commands = app.world_mut().commands();
        entities::spawn(
            &mut commands,
            &boss_p,
            &heights,
            &states,
            &assets,
            (30, &silver, (&templates, &sockets), &[]),
        )
    };
    app.world_mut().flush();

    let mut expected_fill_dice = spawning::Rng::of(10, 10, 313);
    let exp_fill_sword = templates.make_or_kept(
        sword,
        40,
        (opensacred_rules::drops::Difficulty::Silver, 0),
        &mut expected_fill_dice,
    );
    let exp_fill_shield = templates.make_or_kept(
        shield,
        40,
        (opensacred_rules::drops::Difficulty::Silver, 0),
        &mut expected_fill_dice,
    );
    let exp_fill_shirt = templates.make_or_kept(
        shirt,
        40,
        (opensacred_rules::drops::Difficulty::Silver, 0),
        &mut expected_fill_dice,
    );
    let fill_arms = app.world().get::<Arms>(fill_entity).unwrap();
    assert_eq!(fill_arms.holding[0].1, exp_fill_sword);
    assert_eq!(fill_arms.holding[1].1, exp_fill_shield);
    assert_eq!(fill_arms.worn[0].2, exp_fill_shirt);

    let mut expected_boss_dice = spawning::Rng::of(10, 10, 313);
    let exp_boss_sword = templates.make_or_kept(
        sword,
        30,
        (opensacred_rules::drops::Difficulty::Silver, 0),
        &mut expected_boss_dice,
    );
    let exp_boss_shield = templates.make_or_kept(
        shield,
        30,
        (opensacred_rules::drops::Difficulty::Silver, 0),
        &mut expected_boss_dice,
    );
    let exp_boss_shirt = templates.make_or_kept(
        shirt,
        30,
        (opensacred_rules::drops::Difficulty::Silver, 0),
        &mut expected_boss_dice,
    );
    let boss_arms = app.world().get::<Arms>(boss_entity).unwrap();
    assert_eq!(boss_arms.holding[0].1, exp_boss_sword);
    assert_eq!(boss_arms.holding[1].1, exp_boss_shield);
    assert_eq!(boss_arms.worn[0].2, exp_boss_shirt);
}

#[test]
fn a_general_blade_takes_a_shield_more_often_where_its_items_level_is_below_the_heros() {
    // A type of no rule whose model strikes one-handed (`0x54`) asks a blade by the general
    // maker, and a shield with it one time in four at a fill's level above the hero's, five in
    // eight at `CreateNPC`'s, below it (#4799).
    let (makers, _) = soldiers();
    let slots = HashMap::from([(
        "soldier.glb".to_owned(),
        motions::Slots::of([(spawning::GENERAL_ONE_HANDED, "attack")]),
    )]);
    let share = |levels: (u32, u32)| {
        let (mut blades, mut shields) = (0_u32, 0_u32);
        for seed in 0..2000 {
            let mut general = Placement {
                model: "soldier.glb".to_owned(),
                ..Placement::default()
            };
            arm_by_rules(
                &mut general,
                (&[], 43),
                (
                    &HashMap::new(),
                    &HashMap::new(),
                    &makers.switches,
                    &slots,
                    &HashMap::new(),
                ),
                (
                    true,
                    |_, _: &mut spawning::Rng| {
                        blades += 1;
                        Some(1729)
                    },
                    |_: &mut spawning::Rng| {
                        shields += 1;
                        None
                    },
                ),
                levels,
                &mut spawning::Rng::of(0, 0, seed),
            );
        }
        f64::from(shields) / f64::from(blades)
    };
    let filled = share((300, 40));
    let created = share((spawning::CREATE_NPC_ITEMS_LEVEL, 40));
    assert!((0.2..0.3).contains(&filled), "{filled}");
    assert!((0.57..0.68).contains(&created), "{created}");
}

#[test]
fn a_filled_creature_is_called_by_the_last_named_rule_of_its_type() {
    // 10,49's ice elf champion 146 and its 140, each named by its rule's `1D` (#3071); a
    // `1E` resolves only when present in `global.res` (`0x672740`), and `16`, `1D(0)`, or an
    // unresolved `1E` yields `None` and clears any earlier name tag in the same record
    // (`0x4AB940`, `0x472BC0`).
    let op = |tag, value| Operand { tag, value };
    let group = |ops: Vec<Operand>| Record {
        kind: MAKE_GROUP,
        body: Body::Operands(ops),
    };
    let tree = Tree {
        start: Vec::new(),
        quest: Vec::new(),
        functions: vec![opensacred_data::netscript::Function {
            name: "Sector10049Enter".into(),
            quest: -1,
            region: 0,
            records: vec![
                group(vec![op(0x02, Value::I32(146)), op(0x1D, Value::I32(17769))]),
                group(vec![op(0x02, Value::I32(140)), op(0x1D, Value::I32(17768))]),
                group(vec![op(0x02, Value::I32(140))]),
                // Unresolved `1E` in a later rule leaves earlier `140` intact.
                group(vec![
                    op(0x02, Value::I32(140)),
                    op(0x1E, Value::Str("MISSING_KEY".into())),
                ]),
                group(vec![
                    op(0x02, Value::I32(260)),
                    op(0x1D, Value::I32(17557)),
                    op(0x1E, Value::Str("R25_DRACHENGARDE_MAG".into())),
                ]),
                // Tag `16` resolves to `None` and clears an earlier `1D` in the same record.
                group(vec![
                    op(0x02, Value::I32(261)),
                    op(0x1D, Value::I32(17769)),
                    op(0x16, Value::Str("R25_DRACHENGARDE".into())),
                ]),
                // `1D(0)` resolves to `None` and clears an earlier `1E` in the same record.
                group(vec![
                    op(0x02, Value::I32(262)),
                    op(0x1E, Value::Str("R25_DRACHENGARDE_MAG".into())),
                    op(0x1D, Value::I32(0)),
                ]),
                // Unresolved `1E` after `1D` in the same record clears `+0x74` to `None`.
                group(vec![
                    op(0x02, Value::I32(263)),
                    op(0x1D, Value::I32(17769)),
                    op(0x1E, Value::Str("MISSING_KEY".into())),
                ]),
            ],
        }],
        quests: Vec::new(),
        regions: Vec::new(),
    };
    let hash = |key: &str| opensacred_data::text::sacred_hash(key.as_bytes());
    let known = HashSet::from([hash("R25_DRACHENGARDE_MAG")]);
    let rules = rules(&tree, |id| known.contains(&id));
    let rules = &rules[&(10, 49)];
    assert_eq!(called_of(rules, 146), Some(hash("17769")));
    // A later rule of no name (or unresolved `1E`) leaves the earlier's.
    assert_eq!(called_of(rules, 140), Some(hash("17768")));
    assert_eq!(called_of(rules, 260), Some(hash("R25_DRACHENGARDE_MAG")));
    assert_eq!(called_of(rules, 261), None);
    assert_eq!(called_of(rules, 262), None);
    assert_eq!(called_of(rules, 263), None);
    assert_eq!(called_of(rules, 258), None);
    // A later named rule calls it by its own.
    let mut later = rules.clone();
    later.push(Rule {
        types: vec![146],
        items: [(-1, 0), (0, 0), (-1, 0)],
        spells: Vec::new(),
        name: Some(7),
    });
    assert_eq!(called_of(&later, 146), Some(7));
}

#[test]
fn a_spawn_of_items_holds_them_as_a_create_npc_of_them_does() {
    let (makers, mut slots) = soldiers();
    let op = |tag, value| Operand { tag, value };
    let ops = vec![
        op(0x01, Value::Str("NON_UNIQUE".into())),
        op(0x02, Value::I32(279)),
        op(0x02, Value::I32(1211)),
        op(0x04, Value::I32x3([3200, 2500, 0])),
    ];
    let record = Record {
        kind: CREATE_NPC,
        body: Body::Operands(ops.clone()),
    };
    let created = makers
        .placement(
            &record,
            &ops,
            Origin::default(),
            (&Places::default(), &HashMap::new()),
            (&mut slots, &mut spawning::Rng::of(0, 0, 0x48_2510)),
        )
        .expect("made")
        .expect("placed");
    let mut npcs = bare_npcs();
    npcs.makers = makers;
    npcs.slots = slots;
    npcs.templates.insert(
        279,
        Placement {
            model: "models/soldier.glb".into(),
            class: 3,
            ..Placement::default()
        },
    );
    let request = |items| Spawn {
        creature: 279,
        cells: vec![(3200, 2500)],
        floor: 0,
        level: None,
        rank: fight::Rank::Common,
        hostile: Some(false),
        immortal: false,
        roams: true,
        heading: None,
        items,
    };
    let assets = std::path::Path::new("no assets");
    let held = npcs
        .requested(&request(vec![1211]), assets)
        .expect("placed");
    assert_eq!(held.items, created.items);
    assert_eq!(held.equipment[0].model, "models/shield_a.glb");
    assert_eq!(
        (held.held, &held.holding, &held.clips),
        (created.held, &created.holding, &created.clips)
    );
    // None asked: its template's hands, empty.
    let bare = npcs
        .requested(&request(Vec::new()), assets)
        .expect("placed");
    assert!(bare.items.is_empty() && bare.equipment.is_empty());
    // A type of no model holds nothing.
    npcs.templates.insert(9999, Placement::default());
    let none = npcs.requested(
        &Spawn {
            creature: 9999,
            ..request(vec![1211])
        },
        assets,
    );
    assert_eq!(none.err().as_deref(), Some("type 9999 has no model"));
}

#[test]
fn general_maker_detects_elves_by_type_name_substring_elve() {
    let slots = HashMap::from([(
        "elf.glb".to_owned(),
        motions::Slots::of([(spawning::GENERAL_BOW, "shoot")]),
    )]);
    let type_names = HashMap::from([
        (999_u32, "MODDED_ELVE_SCOUT".to_owned()),
        (138_u32, "RENAMED_HUMAN".to_owned()),
    ]);
    let (mut elf_bows, mut non_elf_bows) = (0_u32, 0_u32);
    for seed in 0..2000 {
        let mut elf = Placement {
            model: "elf.glb".to_owned(),
            ..Placement::default()
        };
        arm_by_rules(
            &mut elf,
            (&[], 999),
            (&HashMap::new(), &HashMap::new(), &[], &slots, &type_names),
            (
                true,
                |kind, _: &mut spawning::Rng| {
                    assert_eq!(kind, spawning::BOW);
                    elf_bows += 1;
                    None
                },
                |_: &mut spawning::Rng| None,
            ),
            (300, 1),
            &mut spawning::Rng::of(0, 0, seed),
        );
        let mut human = Placement {
            model: "elf.glb".to_owned(),
            ..Placement::default()
        };
        arm_by_rules(
            &mut human,
            (&[], 138),
            (&HashMap::new(), &HashMap::new(), &[], &slots, &type_names),
            (
                true,
                |kind, _: &mut spawning::Rng| {
                    assert_eq!(kind, spawning::BOW);
                    non_elf_bows += 1;
                    None
                },
                |_: &mut spawning::Rng| None,
            ),
            (300, 1),
            &mut spawning::Rng::of(0, 0, seed),
        );
    }
    let elf_rate = f64::from(elf_bows) / 2000.0;
    let non_elf_rate = f64::from(non_elf_bows) / 2000.0;
    assert!((0.50..0.64).contains(&elf_rate), "elf_rate={elf_rate}");
    assert!(
        (0.10..0.19).contains(&non_elf_rate),
        "non_elf_rate={non_elf_rate}"
    );
}

#[test]
fn recordless_defaults_zero_speeds_and_still_category_apply_to_any_creature_type() {
    let make_item = |slot: u32, category: u8, name: &str| Item {
        slot,
        kind: 0,
        class: 0,
        subclass: 0,
        name: name.into(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0, 0, 0, 0, 0, 0, u32::from(category) << 16, 0],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0; 10],
    };
    let mut makers = Makers {
        assets: std::path::PathBuf::from("no assets"),
        switches: Vec::new(),
        items: HashMap::from([
            (8, make_item(8, 0, "hero8.grn")),
            (777, make_item(777, minds::STILL_CATEGORY, "modfish.grn")),
            (778, make_item(778, 0, "zerospeed.grn")),
        ]),
        kinds: HashMap::new(),
        parents: HashMap::new(),
        resolved: None,
        models: HashMap::from([
            ("HERO8.GRN".into(), "models/hero8.glb".into()),
            ("MODFISH.GRN".into(), "models/modfish.glb".into()),
            ("ZEROSPEED.GRN".into(), "models/zerospeed.glb".into()),
        ]),
        textures: HashMap::new(),
        speeds: HashMap::from([(778, [0, 320])]),
        classes: HashMap::from([(778, 4)]),
        bases: HashMap::new(),
        record_flags: HashMap::new(),
        shadowless: HashSet::new(),
    };
    let mut slots = HashMap::from([
        ("models/hero8.glb".into(), motions::Slots::default()),
        ("models/modfish.glb".into(), motions::Slots::default()),
        ("models/zerospeed.glb".into(), motions::Slots::default()),
    ]);
    let create = |id: i32| {
        let ops = vec![
            Operand {
                tag: 0x02,
                value: Value::I32(id),
            },
            Operand {
                tag: 0x04,
                value: Value::I32x3([100, 100, 0]),
            },
        ];
        (
            Record {
                kind: CREATE_NPC,
                body: Body::Operands(ops.clone()),
            },
            ops,
        )
    };
    let (r8, ops8) = create(8);
    let p8 = makers
        .placement(
            &r8,
            &ops8,
            Origin::default(),
            (&Places::default(), &HashMap::new()),
            (&mut slots, &mut spawning::Rng::of(0, 0, 1)),
        )
        .unwrap()
        .unwrap();
    assert_eq!(p8.class, 1);
    assert_eq!(p8.speed, [100.0, 200.0]);
    assert_eq!(p8.base.attributes, opensacred_rules::fight::RECORDLESS_BASE);
    assert!(!p8.still);

    let (r777, ops777) = create(777);
    let p777 = makers
        .placement(
            &r777,
            &ops777,
            Origin::default(),
            (&Places::default(), &HashMap::new()),
            (&mut slots, &mut spawning::Rng::of(0, 0, 2)),
        )
        .unwrap()
        .unwrap();
    assert_eq!(p777.class, 0);
    assert_eq!(p777.speed, [100.0, 200.0]);
    assert_eq!(
        p777.base.attributes,
        opensacred_rules::fight::RECORDLESS_BASE
    );
    assert!(p777.still);

    // Zero walk speed in `Creature.pak` falls back to `DEFAULT_SPEEDS[0]` (100), keeping run 320.
    let (r778, ops778) = create(778);
    let p778 = makers
        .placement(
            &r778,
            &ops778,
            Origin::default(),
            (&Places::default(), &HashMap::new()),
            (&mut slots, &mut spawning::Rng::of(0, 0, 3)),
        )
        .unwrap()
        .unwrap();
    assert_eq!(p778.class, 4);
    assert_eq!(p778.speed, [100.0, 320.0]);
    assert!(!p778.still);

    // `remade` to a category-0x20 type updates `still` and recordless defaults, and `speeds_of`
    // also applies `effective_speeds`.
    let remade = makers.remade(&p778, 777, &[], &mut slots).unwrap().unwrap();
    assert!(remade.still);
    assert_eq!(remade.class, 0);
    assert_eq!(remade.speed, [100.0, 200.0]);
    makers.speeds.insert(779, [90, 0]);
    let mut npcs = bare_npcs();
    npcs.makers = makers;
    assert_eq!(npcs.speeds_of(777), [100, 200]);
    assert_eq!(npcs.speeds_of(778), [100, 320]);
    assert_eq!(npcs.speeds_of(779), [90, 200]);
}

#[test]
fn npc_armour_switch_resolves_groups_from_armour_switches_and_walks_fixed_parents() {
    let item = |slot, name: &str| Item {
        slot,
        kind: 2,
        class: 0,
        subclass: 0,
        name: name.into(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0, 0, 0, 0, 0, 0, 6_u32 << 16, 0],
        bytes_34: [0; 3],
        byte_57: 0,
        // `items.pak` leaves `+0x74` (`words_58[7]`) at 0; groups come from `armour_switches.ron`.
        words_58: [0; 10],
    };
    let weapon = |id, parent| opensacred_data::tables::Weapon {
        id,
        parent,
        name: String::new(),
        floats_00: [0.0; 5],
        bytes_14: [0; 4],
        float_18: 0.0,
        bytes_1c: [0; 8],
        words_84: Vec::new(),
    };
    let (v4201, v4202) = (item(4201, "armour_314.grn"), item(4202, "armour_38.grn"));
    let items_map = HashMap::from([(4201, &v4201), (4202, &v4202)]);
    let weapons = [weapon(2100, 4202), weapon(4201, 0), weapon(4202, 0)];
    let switches = vec![
        opensacred_data::tables::ArmourSwitch {
            group: 0,
            variants: vec![],
        },
        opensacred_data::tables::ArmourSwitch {
            group: 1,
            variants: vec![[314, 4201], [38, 4202]],
        },
    ];
    let gear = gear_table(
        &items_map,
        &weapons,
        &HashMap::new(),
        &switches,
        (&HashMap::new(), &HashMap::new()),
        &[2100, 4201, 4202],
    );
    assert_eq!(gear[&4202].group, 1);
    assert_eq!(gear[&4201].group, 1);
    // Creature 305 folds to switch type 314 -> switches fixed item 2100 (parent 4202) to 4201.
    assert_eq!(
        switched(2100, 305, &gear, &switches).map(|(id, _)| id),
        Some(4201)
    );
    // Creature 999 is absent from group 1 -> `Switched::Nothing` drops the piece.
    assert!(switched(2100, 999, &gear, &switches).is_none());

    let (mut makers, _) = soldiers();
    makers.switches = switches;
    makers.items.insert(4201, v4201);
    makers.items.insert(4202, v4202);
    makers.parents.insert(2100, 4202);
    let arming = makers.arming(&[2100], 305);
    assert_eq!(arming.worn, vec![(4201, 6)]);
    assert!(makers.arming(&[2100], 999).worn.is_empty());
}

#[test]
fn items_go_in_the_hands_the_client_gives_them() {
    use Hand::{Left, Right};
    // A soldier's sword and shield, a crossbow, a dark elf's two blades, a third blade.
    assert_eq!(
        hands(&[(1729, WEAPON, Some(1)), (1200, SHIELD, Some(0))]),
        [Some(Right), Some(Left)]
    );
    assert_eq!(hands(&[(1736, WEAPON, Some(CROSSBOW))]), [Some(Left)]);
    assert_eq!(
        hands(&[(1732, WEAPON, Some(BOW)), (1729, WEAPON, Some(1))]),
        [Some(Left), Some(Right)]
    );
    assert_eq!(
        hands(&[
            (1724, WEAPON, Some(0)),
            (1725, WEAPON, None),
            (1862, WEAPON, Some(10)),
        ]),
        [Some(Right), Some(Left), None]
    );
    // A second shield finds its hand taken; a ring goes in no hand.
    assert_eq!(
        hands(&[(1200, SHIELD, None), (1201, SHIELD, None), (900, 8, None)]),
        [Some(Left), None, None]
    );
    // Torches 5632 and 5633 take the left hand before weapon-kind tests and never fall back right.
    for torch in opensacred_rules::equipment::TORCHES {
        assert_eq!(hands(&[(torch, WEAPON, Some(0))]), [Some(Left)]);
        assert_eq!(
            hands(&[(torch, WEAPON, Some(0)), (1729, WEAPON, Some(1))]),
            [Some(Left), Some(Right)]
        );
        assert_eq!(
            hands(&[(1200, SHIELD, None), (torch, WEAPON, Some(0))]),
            [Some(Left), None]
        );
    }
}

#[test]
fn a_bow_a_crossbow_or_a_musket_in_a_hand_is_a_ranged_weapon() {
    assert!(ranged(&[(1732, WEAPON, Some(BOW))]));
    assert!(ranged(&[
        (1729, WEAPON, Some(1)),
        (1736, WEAPON, Some(CROSSBOW)),
    ]));
    assert!(ranged(&[(1853, WEAPON, Some(14))]));
    // A sword and a shield; a bow whose hand a shield or torch took; arrows are no weapon.
    assert!(!ranged(&[(1729, WEAPON, Some(1)), (1200, SHIELD, Some(0))]));
    assert!(!ranged(&[(1200, SHIELD, None), (1732, WEAPON, Some(BOW))]));
    assert!(!ranged(&[
        (5632, WEAPON, Some(1)),
        (1732, WEAPON, Some(BOW)),
    ]));
    assert!(!ranged(&[(3074, 27, Some(BOW))]));
}

#[test]
fn amulets_wear_on_skeleton_and_wings_mount_on_back_across_npcs_and_rearms() {
    let make_item = |slot: u32, category: u8, name: &str| Item {
        slot,
        kind: 2,
        class: 0,
        subclass: 0,
        name: name.into(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0, 0, 0, 0, 0, 0, u32::from(category) << 16, 0],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0; 10],
    };
    let (mut makers, _) = soldiers();
    for (slot, cat, file, glb) in [
        (3219, 17, "cowl.grn", "models/cowl.glb"),
        (4776, 20, "brooch.grn", "models/brooch.glb"),
        (4006, 25, "wings.grn", "models/wings.glb"),
        (1001, 8, "ring.grn", "models/ring.glb"),
    ] {
        makers.items.insert(slot, make_item(slot, cat, file));
        makers
            .models
            .insert(file.to_ascii_uppercase(), glb.to_owned());
    }
    let cowl = makers
        .worn_model(3219, &makers.items[&3219])
        .expect("helmet");
    let brooch = makers
        .worn_model(4776, &makers.items[&4776])
        .expect("amulet");
    let wings = makers
        .worn_model(4006, &makers.items[&4006])
        .expect("wings");
    assert_eq!((cowl.mount, cowl.slot), (Mount::Worn, Some(0)));
    assert_eq!((brooch.mount, brooch.slot), (Mount::Worn, Some(6)));
    assert_eq!((wings.mount, wings.slot), (Mount::Back, Some(17)));
    assert!(makers.worn_model(1001, &makers.items[&1001]).is_none());

    // `fills::arm_by_rules` wears amulets on skeleton, mounts wings on back, and drops rings.
    let gear_of = |category: u8, model: &str| Gear {
        category,
        kind: None,
        parent: 0,
        model: Some(model.to_owned()),
        texture: None,
        counts: true,
        sound: 0,
        size: 50.0,
        group: 0,
        ogre: false,
    };
    let gear = HashMap::from([
        (4776, gear_of(20, "models/brooch.glb")),
        (4006, gear_of(25, "models/wings.glb")),
        (1001, gear_of(8, "models/ring.glb")),
    ]);
    for (item, expected) in [
        (4776, Some((Mount::Worn, Some(6)))),
        (4006, Some((Mount::Back, Some(17)))),
        (1001, None),
    ] {
        let mut placement = Placement::default();
        let rule = Rule {
            types: vec![1],
            items: [(0, 0), (0, 0), (1, 100)],
            spells: Vec::new(),
            name: None,
        };
        let pools = HashMap::from([(1, vec![item])]);
        arm_by_rules(
            &mut placement,
            (&[rule], 1),
            (&pools, &gear, &[], &HashMap::new(), &HashMap::new()),
            (false, |_, _| None, |_| None),
            (1, 1),
            &mut spawning::Rng::of(1, 2, 3),
        );
        let got = placement
            .equipment
            .first()
            .map(|held| (held.mount, held.slot));
        assert_eq!(got, expected, "item={item}");
    }

    // `Rearms::equipping` preserves `Mount::Back` models.
    let arming = makers.arming(&[4776, 4006], 1);
    let rearms = Rearms::equipping(&arming, &[]);
    assert_eq!(
        rearms
            .wears
            .iter()
            .map(|(id, cat, held, _)| (*id, *cat, held.as_ref().map(|h| h.mount)))
            .collect::<Vec<_>>(),
        [(4776, 20, Some(Mount::Worn)), (4006, 25, Some(Mount::Back)),]
    );

    // `KeptItems::of` retains and `strip` despawns a spawned `Shouldered` wings entity.
    let mut world = bevy::prelude::World::new();
    let npc = world
        .spawn(Arms {
            base: fight::Base::default(),
            plain: false,
            model: String::new(),
            holding: Vec::new(),
            worn: vec![(4006, 25, None)],
            mounted: false,
        })
        .id();
    let wings_entity = world
        .spawn((Shouldered, models::OrderedWith(npc), wings.piece()))
        .id();
    let kept = KeptItems::of(&mut world, npc);
    assert_eq!(kept.worn.len(), 1);
    assert_eq!(
        kept.worn[0]
            .2
            .as_ref()
            .map(|h| (h.item, h.mount, h.model.as_str())),
        Some((4006, Mount::Back, "models/wings.glb"))
    );
    strip(&mut world, npc);
    assert!(world.get_entity(wings_entity).is_err());
    assert!(world.get::<Arms>(npc).unwrap().worn.is_empty());
}

#[test]
fn gear_table_and_makers_record_follow_0x4257a0_load_order_copy() {
    let make_item = |slot: u32, category: u8, name: &str| Item {
        slot,
        kind: 2,
        class: 0,
        subclass: 0,
        name: name.into(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0, 0, 0, 0, 0, 0, u32::from(category) << 16, 0],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0; 10],
    };
    let weapon = |id, parent| opensacred_data::tables::Weapon {
        id,
        parent,
        name: String::new(),
        floats_00: [0.0; 5],
        bytes_14: [0; 4],
        float_18: 0.0,
        bytes_1c: [0; 8],
        words_84: Vec::new(),
    };
    let table = opensacred_rules::drops::TABLE;
    let base_items = [
        make_item(10, WEAPON, "parent.grn"),
        make_item(20, SHIELD, "child_own.grn"),
        make_item(21, SHIELD, "cleared_own.grn"),
        make_item(1773, WEAPON, "root.grn"),
        make_item(30, WEAPON, "kept_own.grn"),
    ];
    let items_map: HashMap<u32, &Item> = base_items.iter().map(|i| (i.slot, i)).collect();
    let weapons = [
        // Child 20 with own slot overwritten by parent 10.
        weapon(20, 10),
        // Child 21 with missing parent 99 cleared.
        weapon(21, 99),
        // Multi-hop in file order succeeds; forward ref clears.
        weapon(7803, 1773),
        weapon(7908, 7803),
        weapon(7910, 7804),
        weapon(7804, 1773),
        // Bounds >= TABLE skipped.
        weapon(table, 10),
        weapon(30, table),
        weapon(0, 10),
    ];
    let models = HashMap::from([
        ("PARENT.GRN".to_owned(), "models/parent.glb".to_owned()),
        ("ROOT.GRN".to_owned(), "models/root.glb".to_owned()),
        ("KEPT_OWN.GRN".to_owned(), "models/kept_own.glb".to_owned()),
    ]);
    let gear = gear_table(
        &items_map,
        &weapons,
        &HashMap::new(),
        &[],
        (&models, &HashMap::new()),
        &[10, 20, 21, 7908, 7910, table, 30, 0],
    );
    assert_eq!(gear[&20].category, WEAPON);
    assert_eq!(gear[&20].model.as_deref(), Some("models/parent.glb"));
    assert!(!gear.contains_key(&21));
    assert_eq!(gear[&7908].model.as_deref(), Some("models/root.glb"));
    assert!(!gear.contains_key(&7910));
    assert!(!gear.contains_key(&table));
    assert_eq!(gear[&30].model.as_deref(), Some("models/kept_own.glb"));
    assert!(!gear.contains_key(&0));

    let (mut makers, _) = soldiers();
    makers.items = base_items.into_iter().map(|i| (i.slot, i)).collect();
    makers.resolved = Some(opensacred_rules::drops::resolve_item_slots(
        makers.items.keys().copied(),
        &weapons,
    ));
    assert_eq!(
        makers.record(20).map(|i| i.name.as_str()),
        Some("parent.grn")
    );
    assert!(makers.record(21).is_none());
    assert_eq!(
        makers.record(7908).map(|i| i.name.as_str()),
        Some("root.grn")
    );
    assert!(makers.record(7910).is_none());
    assert!(makers.record(table).is_none());
    assert_eq!(
        makers.record(30).map(|i| i.name.as_str()),
        Some("kept_own.grn")
    );
}

#[test]
fn build_gear_includes_recordless_items_and_0x43ced0_ogre_fallback() {
    let make_item = |slot: u32, category: u8, name: &str| Item {
        slot,
        kind: 2,
        class: 0,
        subclass: 0,
        name: name.into(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0, 0, 0, 0, 0, 0, u32::from(category) << 16, 0],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0; 10],
    };
    let table = opensacred_rules::drops::TABLE;
    let records = [
        make_item(9001, WEAPON, "sword.grn"),
        make_item(9002, WEAPON, "test_OGRE.grn"),
        make_item(9003, WEAPON, "test_OGRE.bin"),
        make_item(9004, WEAPON, "test_OGRE.grn"),
        make_item(9005, WEAPON, "test_OGRE.GRN"),
        make_item(table, WEAPON, "test_OGRE.grn"),
        make_item(9006, 8, "ring.grn"),
    ];
    let items_map: HashMap<u32, &Item> = records.iter().map(|i| (i.slot, i)).collect();
    let type_names = HashMap::from([(9004, "TYPE_WEAPON_PLAIN".to_owned())]);
    let gear = reading::build_gear(
        &items_map,
        &[],
        &HashMap::new(),
        &[],
        (&HashMap::new(), &HashMap::new()),
        &type_names,
        &[],
    );
    let bone_of = |item: u32| {
        let g = gear.get(&item);
        right_bone(
            item,
            g.map(|entry| entry.category),
            g.is_some_and(|entry| entry.ogre),
            Some(202),
        )
    };
    assert_eq!(bone_of(9001), Some(RightBone::Own));
    assert_eq!(bone_of(9002), Some(RightBone::Hand));
    assert_eq!(bone_of(9003), Some(RightBone::Own));
    assert_eq!(bone_of(9004), Some(RightBone::Own));
    assert_eq!(bone_of(9005), Some(RightBone::Hand));
    assert_eq!(bone_of(table), Some(RightBone::Own));
    assert_eq!(bone_of(9006), None);
}

fn equip_test_app() -> App {
    use bevy::asset::AssetApp;
    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
    ))
    .init_asset::<Gltf>()
    .init_asset::<GltfNode>()
    .init_asset::<WorldAsset>()
    .init_asset::<Image>()
    .add_systems(Update, equip);
    app
}

fn test_gltf(
    app: &mut App,
    node_names: &[&str],
    loaded_world: bool,
) -> (Handle<Gltf>, Handle<WorldAsset>) {
    let scene = if loaded_world {
        app.world_mut()
            .resource_mut::<Assets<WorldAsset>>()
            .add(WorldAsset::new(bevy::prelude::World::new()))
    } else {
        app.world()
            .resource::<Assets<WorldAsset>>()
            .reserve_handle()
    };
    let nodes: Vec<Handle<GltfNode>> = node_names
        .iter()
        .enumerate()
        .map(|(index, name)| {
            app.world_mut()
                .resource_mut::<Assets<GltfNode>>()
                .add(GltfNode {
                    index,
                    name: (*name).to_owned(),
                    children: Vec::new(),
                    mesh: None,
                    skin: None,
                    transform: Transform::IDENTITY,
                    is_animation_root: false,
                    extras: None,
                })
        })
        .collect();
    let gltf = app.world_mut().resource_mut::<Assets<Gltf>>().add(Gltf {
        scenes: vec![scene.clone()],
        named_scenes: Default::default(),
        meshes: Vec::new(),
        named_meshes: Default::default(),
        materials: Vec::new(),
        named_materials: Default::default(),
        nodes,
        named_nodes: Default::default(),
        skins: Vec::new(),
        named_skins: Default::default(),
        default_scene: Some(scene.clone()),
        animations: Vec::new(),
        named_animations: Default::default(),
        source: None,
    });
    (gltf, scene)
}

fn spawn_skeleton(
    world: &mut bevy::prelude::World,
    holder: Entity,
    bone_names: &[&str],
) -> HashMap<String, Entity> {
    let mut bones = HashMap::new();
    for &name in bone_names {
        let bone = world
            .spawn((Name::new(name.to_owned()), ChildOf(holder)))
            .id();
        bones.insert(name.to_owned(), bone);
    }
    bones
}

fn ready_equip(piece: Piece, gltf: Handle<Gltf>) -> Equip {
    Equip {
        piece,
        gltf,
        texture: None,
        ready: true,
        waits: 0,
    }
}

fn test_gear(category: u8, kind: Option<u8>, parent: u32, ogre: bool) -> Gear {
    Gear {
        category,
        kind,
        parent,
        model: Some("models/item.glb".to_owned()),
        texture: None,
        counts: true,
        sound: 0,
        size: 1.0,
        group: 0,
        ogre,
    }
}

/// Moving a socketless non-ranged left-hand weapon into an empty right hand waits until the item's
/// `WorldAsset` is loaded and then updates `Arms::holding` to match `Wielded(Hand::Right)` (#6730).
#[test]
fn equip_move_right_updates_arms_holding_after_world_is_ready() {
    let mut app = equip_test_app();
    let mut npcs = bare_npcs();
    npcs.gear.insert(1711, test_gear(WEAPON, Some(1), 0, false));
    app.insert_resource(npcs);

    let (gltf, scene) = test_gltf(&mut app, &["Bone_weapon_01", ROOT_BONE], false);
    let piece = Piece {
        item: 1711,
        model: "models/dwarf_warhammer.glb".into(),
        texture: None,
        hand: Hand::Left,
        mount: Mount::Hand,
    };
    let npc = app
        .world_mut()
        .spawn((
            Arms {
                base: fight::Base::default(),
                plain: false,
                model: String::new(),
                holding: vec![(
                    InHand {
                        item: 1711,
                        category: WEAPON,
                        kind: Some(1),
                        hand: Hand::Left,
                    },
                    None,
                )],
                worn: Vec::new(),
                mounted: false,
            },
            Equipment(vec![ready_equip(piece, gltf)]),
        ))
        .id();
    let skel = spawn_skeleton(app.world_mut(), npc, &["Bip01 R Hand", ROOT_BONE]);

    // Before `WorldAsset` is loaded, neither `Equipment` nor `Arms` is mutated.
    app.update();
    assert_eq!(
        app.world().get::<Equipment>(npc).unwrap().0[0].piece.hand,
        Hand::Left
    );
    assert_eq!(app.world().get::<Arms>(npc).unwrap().left(), Some(1711));
    assert_eq!(app.world().get::<Arms>(npc).unwrap().right(), None);

    // Once `WorldAsset` loads, `equip` moves both `Wielded` and `Arms::holding` to `Hand::Right`.
    app.world_mut()
        .resource_mut::<Assets<WorldAsset>>()
        .insert(&scene, WorldAsset::new(bevy::prelude::World::new()))
        .unwrap();
    app.update();

    let mut q = app
        .world_mut()
        .query::<(Entity, &Wielded, &ChildOf, &models::OrderedWith)>();
    let spawned: Vec<_> = q
        .iter(app.world())
        .filter(|(_, _, _, by)| by.0 == npc)
        .map(|(e, w, c, _)| (e, w.0, c.parent()))
        .collect();
    assert_eq!(spawned.len(), 1);
    assert_eq!(spawned[0].1, Hand::Right);
    assert_eq!(spawned[0].2, skel["Bip01 R Hand"]);
    assert_eq!(app.world().get::<Arms>(npc).unwrap().left(), None);
    assert_eq!(
        app.world().get::<Arms>(npc).unwrap().right(),
        Some((1711, None))
    );

    // Unequipping the right hand despawns the moved model and clears `Arms::holding`.
    unwield(app.world_mut(), npc, equipment::RIGHT_HAND);
    assert!(app.world().get_entity(spawned[0].0).is_err());
    assert_eq!(app.world().get::<Arms>(npc).unwrap().left(), None);
    assert_eq!(app.world().get::<Arms>(npc).unwrap().right(), None);
}

/// Dwarf (creature 8) attaches left-hand shields to `Shildbone` (falling back to `Bip01 L Forearm`
/// and `Bip01 L ForeArm`), while left-hand weapons still attach to `Bone_weapon_02`, on heroes
/// carrying `hero::Body` + `ItemType(8)` without `ai::Mind` (#6732).
#[test]
fn dwarf_shields_attach_to_shildbone_and_fall_back_to_left_forearm() {
    assert_eq!(
        bones(Hand::Left, Mount::Forearm, None, Some(8)),
        Some(("Bone_weapon_02", Some("Shildbone"), "Bip01 L Forearm"))
    );
    assert_eq!(
        bones(Hand::Left, Mount::Forearm, None, Some(1)),
        Some(("Bone_weapon_02", None, "Bip01 L Forearm"))
    );

    let mut app = equip_test_app();
    let (shield_gltf, _) = test_gltf(&mut app, &["Bone_weapon_02"], true);
    let (weapon_gltf, _) = test_gltf(&mut app, &["Bone_weapon_02"], true);
    let shield_piece = Piece {
        item: 1200,
        model: "models/shield.glb".into(),
        texture: None,
        hand: Hand::Left,
        mount: Mount::Forearm,
    };
    let weapon_piece = Piece {
        item: 1848,
        model: "models/hammer.glb".into(),
        texture: None,
        hand: Hand::Left,
        mount: Mount::Hand,
    };

    // Dwarf hero with `Shildbone`, `Bip01 L Forearm`, and `Bone_weapon_02`.
    let dwarf = app
        .world_mut()
        .spawn((
            crate::hero::Body::standing(),
            crate::model_effects::ItemType(8),
            Equipment(vec![
                ready_equip(shield_piece.clone(), shield_gltf.clone()),
                ready_equip(weapon_piece, weapon_gltf),
            ]),
        ))
        .id();
    let dwarf_bones = spawn_skeleton(
        app.world_mut(),
        dwarf,
        &[
            "Bip01 L Forearm",
            "Shildbone",
            "Bone_weapon_02",
            "Bip01 L Hand",
        ],
    );

    // Dwarf hero lacking `Shildbone`: falls back to `Bip01 L Forearm`.
    let fallback = app
        .world_mut()
        .spawn((
            crate::hero::Body::standing(),
            crate::model_effects::ItemType(8),
            Equipment(vec![ready_equip(shield_piece.clone(), shield_gltf.clone())]),
        ))
        .id();
    let fallback_bones = spawn_skeleton(app.world_mut(), fallback, &["Bip01 L Forearm"]);

    // Spelling fallback: `Bip01 L ForeArm` (`0x44C670`) when `Bip01 L Forearm` is absent.
    let alt = app
        .world_mut()
        .spawn((
            crate::hero::Body::standing(),
            crate::model_effects::ItemType(8),
            Equipment(vec![ready_equip(shield_piece, shield_gltf)]),
        ))
        .id();
    let alt_bones = spawn_skeleton(app.world_mut(), alt, &["Bip01 L ForeArm"]);

    app.update();

    let mut q = app
        .world_mut()
        .query::<(&Piece, &ChildOf, &models::OrderedWith)>();
    let attached: HashMap<(Entity, u32), Entity> = q
        .iter(app.world())
        .map(|(p, c, by)| ((by.0, p.item), c.parent()))
        .collect();
    assert_eq!(attached[&(dwarf, 1200)], dwarf_bones["Shildbone"]);
    assert_eq!(attached[&(dwarf, 1848)], dwarf_bones["Bone_weapon_02"]);
    assert_eq!(
        attached[&(fallback, 1200)],
        fallback_bones["Bip01 L Forearm"]
    );
    assert_eq!(attached[&(alt, 1200)], alt_bones["Bip01 L ForeArm"]);
}

/// Fist weapons (`4067..=4072` and their derived types, `0x43EE30`) mount as `Mount::HandWorn`,
/// skip `moves_right`, stay counted in `showcase`'s weapon class with `slot: None`, spawn with
/// both `WornBy` and `Wielded`, and despawn cleanly on `unwield` and `strip` (#6733).
#[test]
fn fist_weapons_wear_on_skeleton_keep_wielded_and_skip_move_right() {
    let mut npcs = bare_npcs();
    npcs.gear.insert(4067, test_gear(WEAPON, Some(0), 0, false));
    npcs.gear.insert(4072, test_gear(WEAPON, Some(0), 0, false));
    npcs.gear
        .insert(2885, test_gear(WEAPON, Some(0), 4067, false));
    npcs.gear.insert(1777, test_gear(WEAPON, Some(0), 0, false));
    npcs.gear.insert(1729, test_gear(WEAPON, Some(1), 0, false));

    // `moves_right` skips fist weapons (direct and derived) while admitting non-fist kind-0 1777.
    assert!(!npcs.moves_right(4067));
    assert!(!npcs.moves_right(4072));
    assert!(!npcs.moves_right(2885));
    assert!(npcs.moves_right(1777));

    // `hero_gear`: fist weapons mount as `Mount::HandWorn`, non-fist 1777 as `Mount::Hand`.
    let worn_of = |item| {
        [Worn {
            id: 1,
            item,
            words: Vec::new(),
            socketed: Vec::new(),
            name: 0,
            half: None,
        }]
    };
    for fist in [4067, 4072, 2885] {
        let (_, held) = npcs.hero_gear(&worn_of(fist));
        assert_eq!(held.len(), 1, "{fist}");
        assert_eq!(held[0].mount, Mount::HandWorn, "{fist}");
    }
    let (_, non_fist) = npcs.hero_gear(&worn_of(1777));
    assert_eq!(non_fist[0].mount, Mount::Hand);

    // `Makers::arming`: fist weapons 4067, 4072 and derived 2885 mount as `Mount::HandWorn`.
    let (mut makers, _) = soldiers();
    let weapon_item = |slot| Item {
        slot,
        kind: 2,
        class: 0,
        subclass: 0,
        name: "fist.grn".into(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0, 0, 0, 0, 0, 0, u32::from(WEAPON) << 16, 0],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0; 10],
    };
    makers
        .models
        .insert("FIST.GRN".into(), "models/fist.glb".into());
    makers.items.insert(4067, weapon_item(4067));
    makers.items.insert(4072, weapon_item(4072));
    makers.items.insert(1777, weapon_item(1777));
    makers.parents.insert(2885, 4067);
    for fist in [4067, 4072, 2885] {
        let arming = makers.arming(&[fist], 1);
        assert_eq!(arming.equipment.len(), 1, "{fist}");
        assert_eq!(arming.equipment[0].mount, Mount::HandWorn, "{fist}");
    }
    assert_eq!(makers.arming(&[1777], 1).equipment[0].mount, Mount::Hand);

    // `showcase`: fist weapon 4067 in slot 13 paired with sword 1729 in slot 12 yields class 8,
    // `Mount::HandWorn`, and `slot == None`.
    let (class, shown) = showcase(&npcs.gear, &[(RIGHT_HAND, 4067), (LEFT_HAND, 1729)]);
    assert_eq!(class, 8);
    let fist_shown = shown.iter().find(|h| h.item == 4067).unwrap();
    assert_eq!(fist_shown.mount, Mount::HandWorn);
    assert_eq!(fist_shown.slot, None);
    let (_, shown_derived) = showcase(&npcs.gear, &[(RIGHT_HAND, 2885)]);
    assert_eq!(shown_derived[0].mount, Mount::HandWorn);
    assert_eq!(shown_derived[0].slot, None);

    // `equip` spawns `Mount::HandWorn` with `WornBy(npc)` + `Wielded(hand)` under `ChildOf(npc)`;
    // `KeptItems::of` keeps it in `held` (not `worn`), and `unwield` / `strip` despawn it cleanly.
    let mut app = equip_test_app();
    let (gltf, _) = test_gltf(&mut app, &[], true);
    let fist_piece = Piece {
        item: 4067,
        model: "models/fist.glb".into(),
        texture: None,
        hand: Hand::Right,
        mount: Mount::HandWorn,
    };
    let npc = app
        .world_mut()
        .spawn((
            Arms {
                base: fight::Base::default(),
                plain: false,
                model: String::new(),
                holding: vec![(
                    InHand {
                        item: 4067,
                        category: WEAPON,
                        kind: Some(0),
                        hand: Hand::Right,
                    },
                    None,
                )],
                worn: Vec::new(),
                mounted: false,
            },
            Equipment(vec![ready_equip(fist_piece.clone(), gltf.clone())]),
        ))
        .id();
    app.update();
    let mut q = app
        .world_mut()
        .query::<(Entity, &WornBy, &Wielded, &ChildOf)>();
    let spawned: Vec<_> = q
        .iter(app.world())
        .filter(|(_, by, _, _)| by.0 == npc)
        .map(|(e, _, w, c)| (e, w.0, c.parent()))
        .collect();
    assert_eq!(spawned.len(), 1);
    assert_eq!(spawned[0].1, Hand::Right);
    assert_eq!(spawned[0].2, npc);

    let kept = KeptItems::of(app.world_mut(), npc);
    assert!(kept.worn.is_empty());
    assert_eq!(kept.held.len(), 1);
    assert_eq!(kept.held[0].0, 4067);

    unwield(app.world_mut(), npc, equipment::RIGHT_HAND);
    assert!(app.world().get_entity(spawned[0].0).is_err());
    assert!(app.world().get::<Arms>(npc).unwrap().holding.is_empty());

    // `strip` deduplicates entities carrying both `Wielded` and `WornBy`.
    let npc2 = app
        .world_mut()
        .spawn(Equipment(vec![ready_equip(fist_piece, gltf)]))
        .id();
    app.update();
    let fist2 = app
        .world_mut()
        .query::<(Entity, &WornBy, &Wielded)>()
        .iter(app.world())
        .find(|(_, by, _)| by.0 == npc2)
        .map(|(e, ..)| e)
        .unwrap();
    strip(app.world_mut(), npc2);
    assert!(app.world().get_entity(fist2).is_err());
}

/// Choice and export figures (`Showcase`) attach by `cUI_NetGranny` (`0x6F3E90`) rules instead of
/// `0x555300` world rules (#6736).
#[test]
fn showcase_figures_attach_by_cui_netgranny_0x6f3e90_rules() {
    let mut app = equip_test_app();
    let mut npcs = bare_npcs();
    npcs.gear.insert(1711, test_gear(WEAPON, Some(1), 0, false));
    npcs.gear.insert(1800, test_gear(WEAPON, Some(1), 0, true));
    npcs.gear.insert(3651, test_gear(WEAPON, Some(1), 0, false));
    npcs.gear
        .insert(1743, test_gear(WEAPON, Some(BOW), 0, false));
    npcs.gear.insert(3096, test_gear(SHIELD, None, 0, false));
    app.insert_resource(npcs);

    let (both_sockets, _) = test_gltf(
        &mut app,
        &["Bone_weapon_01", "Bone_weapon_02", ROOT_BONE],
        true,
    );
    let (socketless_left, _) = test_gltf(&mut app, &["Bone_weapon_01", ROOT_BONE], true);
    let piece = |item, hand, mount| Piece {
        item,
        model: format!("models/{item}.glb"),
        texture: None,
        hand,
        mount,
    };

    // Figure 1: full Dwarf skeleton with `Shildbone`, `Bone_weapon_02`, `Bone_weapon_01`, hands,
    // forearm, and `__Root`.
    let fig1 = app
        .world_mut()
        .spawn((
            Showcase,
            crate::model_effects::ItemType(8),
            Equipment(vec![
                ready_equip(piece(1743, Hand::Left, Mount::Hand), both_sockets.clone()),
                ready_equip(
                    piece(3096, Hand::Left, Mount::Forearm),
                    both_sockets.clone(),
                ),
                ready_equip(piece(1800, Hand::Right, Mount::Hand), both_sockets.clone()),
            ]),
        ))
        .id();
    let skel1 = spawn_skeleton(
        app.world_mut(),
        fig1,
        &[
            "Bip01 L Hand",
            "Bone_weapon_02",
            "Bip01 L Forearm",
            "Shildbone",
            "Bip01 R Hand",
            "Bone_weapon_01",
            ROOT_BONE,
        ],
    );

    // Figure 2: Dwarf shield with `Bip01 L ForeArm` spelling fallback (no `Bip01 L Forearm`).
    let fig2 = app
        .world_mut()
        .spawn((
            Showcase,
            crate::model_effects::ItemType(8),
            Equipment(vec![ready_equip(
                piece(3096, Hand::Left, Mount::Forearm),
                both_sockets.clone(),
            )]),
        ))
        .id();
    let skel2 = spawn_skeleton(
        app.world_mut(),
        fig2,
        &["Bip01 L ForeArm", "Shildbone", ROOT_BONE],
    );

    // Figure 3: socketless left-hand 1711 with an empty right hand (not moved right, skipped) and
    // missing target forearm bone for 3096 (skipped instead of `__Root`).
    let fig3 = app
        .world_mut()
        .spawn((
            Showcase,
            Equipment(vec![
                ready_equip(piece(1711, Hand::Left, Mount::Hand), socketless_left),
                ready_equip(
                    piece(3096, Hand::Left, Mount::Forearm),
                    both_sockets.clone(),
                ),
            ]),
        ))
        .id();
    spawn_skeleton(
        app.world_mut(),
        fig3,
        &["Bip01 L Hand", "Bip01 R Hand", "Bone_weapon_01", ROOT_BONE],
    );

    // Figure 4: right-hand 3651 (`GUARDS_WEAPONS`) without `Bone_weapon_01` attaches to
    // `Bip01 R Hand` (not `__Root`).
    let fig4 = app
        .world_mut()
        .spawn((
            Showcase,
            Equipment(vec![ready_equip(
                piece(3651, Hand::Right, Mount::Hand),
                both_sockets,
            )]),
        ))
        .id();
    let skel4 = spawn_skeleton(app.world_mut(), fig4, &["Bip01 R Hand", ROOT_BONE]);

    app.update();

    let mut q = app
        .world_mut()
        .query::<(&Piece, &Wielded, &ChildOf, &models::OrderedWith)>();
    let attached: HashMap<(Entity, u32), (Hand, Entity)> = q
        .iter(app.world())
        .map(|(p, w, c, by)| ((by.0, p.item), (w.0, c.parent())))
        .collect();

    // 1. Left-hand weapon attaches to `Bip01 L Hand` (not `Bone_weapon_02`).
    assert_eq!(attached[&(fig1, 1743)], (Hand::Left, skel1["Bip01 L Hand"]));
    // 2. Dwarf shield attaches to `Bip01 L Forearm` (not `Shildbone`), and falls back to `Bip01 L ForeArm`.
    assert_eq!(
        attached[&(fig1, 3096)],
        (Hand::Left, skel1["Bip01 L Forearm"])
    );
    assert_eq!(
        attached[&(fig2, 3096)],
        (Hand::Left, skel2["Bip01 L ForeArm"])
    );
    // 3. Socketless 1711 is not moved right and is skipped; missing target bone for 3096 is skipped.
    assert!(!attached.contains_key(&(fig3, 1711)));
    assert!(!attached.contains_key(&(fig3, 3096)));
    // 4. Right-hand `_OGRE` 1800 attaches to `Bone_weapon_01`; right-hand `GUARDS_WEAPONS` 3651
    //    without `Bone_weapon_01` attaches to `Bip01 R Hand` (not `__Root`).
    assert_eq!(
        attached[&(fig1, 1800)],
        (Hand::Right, skel1["Bone_weapon_01"])
    );
    assert_eq!(
        attached[&(fig4, 3651)],
        (Hand::Right, skel4["Bip01 R Hand"])
    );
}
