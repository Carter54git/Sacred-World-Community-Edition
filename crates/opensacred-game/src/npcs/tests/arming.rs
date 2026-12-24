//! Tests of how a creature is armed by the `MakeGroup` rules and by the general maker (docs/re/spawning.md, "`MakeGroup`"), and by a spawn's items.

use super::*;

/// `wea.bin`'s lists replace the scripts' pools, each the whole of its pool, an empty one
/// emptying it; a pool past them stays the scripts' (#2651).
#[test]
fn the_weapon_groups_replace_the_scripts_pools() {
    let scripts = HashMap::from([
        (0, vec![10, 11]),
        (1, vec![20]),
        (2, vec![30]),
        (200, vec![1773]),
    ]);
    assert_eq!(with_groups(scripts.clone(), None), scripts);
    let mut groups = vec![Vec::new(); 3];
    groups[0] = vec![10, 11];
    groups[2] = vec![31, 31];
    let pools = with_groups(scripts.clone(), Some(&groups));
    assert_eq!(
        pools,
        HashMap::from([(0, vec![10, 11]), (2, vec![31, 31]), (200, vec![1773])])
    );
    // The installation's: pool 200 of the Schädelreißer's first item, 1833 for the scripts'
    // 1773, and the 256 lists.
    groups.resize(256, Vec::new());
    groups[200] = vec![1833];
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
    let mut placement = Placement::default();
    let held = arm_by_rules(
        &mut placement,
        (&rules, 313),
        (&pools, &gear, &makers.switches, &HashMap::new()),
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
        (&pools, &gear, &makers.switches, &HashMap::new()),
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
            (&pools, &gear, &makers.switches, &slots),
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

/// A `CreateNPC`'s creature armed by the rules makes its first item in a hand anew at its level
/// on bronze's scale and keeps its second and its worn piece at the items' level; what the rules
/// gave none of keeps its own level (#4901).
#[test]
fn a_create_npc_armed_by_the_rules_makes_its_first_item_on_bronze_and_the_rest_at_the_items_level()
{
    let items = spawning::CREATE_NPC_ITEMS_LEVEL;
    let ruled = RuledItems {
        held: true,
        worn: true,
    };
    assert_eq!(ruled.held_level(0, (40, 25)), 25);
    assert_eq!(ruled.held_level(1, (40, 25)), items);
    assert_eq!(ruled.worn_level(40), items);
    let own = RuledItems::default();
    assert_eq!(own.held_level(0, (40, 25)), 40);
    assert_eq!(own.held_level(1, (40, 25)), 40);
    assert_eq!(own.worn_level(40), 40);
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
                (&HashMap::new(), &HashMap::new(), &makers.switches, &slots),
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
    // `1E`'s key and a `16`'s names too, the last tag of a record its name.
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
                group(vec![
                    op(0x02, Value::I32(260)),
                    op(0x1D, Value::I32(17557)),
                    op(0x1E, Value::Str("R25_DRACHENGARDE_MAG".into())),
                ]),
                group(vec![
                    op(0x02, Value::I32(261)),
                    op(0x16, Value::Str("R25_DRACHENGARDE".into())),
                ]),
            ],
        }],
        quests: Vec::new(),
        regions: Vec::new(),
    };
    let rules = rules(&tree);
    let rules = &rules[&(10, 49)];
    let hash = |key: &str| opensacred_data::text::sacred_hash(key.as_bytes());
    assert_eq!(called_of(rules, 146), Some(hash("17769")));
    // A later rule of no name leaves the earlier's.
    assert_eq!(called_of(rules, 140), Some(hash("17768")));
    assert_eq!(called_of(rules, 260), Some(hash("R25_DRACHENGARDE_MAG")));
    assert_eq!(called_of(rules, 261), Some(hash("R25_DRACHENGARDE")));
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
            &mut slots,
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
