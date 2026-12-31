//! Tests of combat scaling, weapon modifiers, and difficulty rules.

use super::*;

#[test]
fn a_flying_bosss_health_and_the_dampings_go_by_the_difficulty() {
    for (difficulty, flyer, damping) in [
        (Difficulty::Bronze, 1.8, 15),
        (Difficulty::Silver, 2.8, 30),
        (Difficulty::Gold, 4.0, 45),
        (Difficulty::Platinum, 4.0, 60),
        (Difficulty::Niobium, 4.0, 75),
    ] {
        let rules = Rules::at(None, difficulty);
        let boss = Rank::Boss.health(54, 10, &rules);
        assert!((boss - 2.5 * flyer).abs() < 1e-5, "{difficulty:?}: {boss}");
        // The types 701, 137 and 53 thrice, whatever the difficulty; another class alone.
        assert!((Rank::Champion.health(53, 9, &rules) - 6.0).abs() < 1e-5);
        assert!((Rank::Boss.health(76, 4, &rules) - 2.5).abs() < 1e-5);
        assert!((Rank::Common.health(54, 10, &rules) - 1.0).abs() < 1e-5);
        let base = Base {
            damping: [[0; 5], [15, 30, 45, 60, 75], [0; 5], [10, 20, 30, 40, 50]],
            ..Base::default()
        };
        let combat = combat(&base, 1, Holds::default(), &[], &rules);
        assert_eq!(
            combat.damping,
            [0, damping, 0, damping * 2 / 3],
            "{difficulty:?}"
        );
    }
}

#[test]
fn a_follower_takes_the_heros_level_held_by_its_own_sector() {
    let rules = Rules::default();
    let start = SpawnValues {
        density: 0,
        lowest: 1,
        highest: 4,
    };
    let deep = SpawnValues {
        highest: 40,
        ..start
    };
    let common = (Rank::Common, 679, false);
    // A hero of level 15 hires at the start: its sector's 4, as seen; deeper the hero's.
    assert_eq!(follower_level(15, common, Some(&start), &rules), 4);
    assert_eq!(follower_level(15, common, Some(&deep), &rules), 15);
    // The type 701 at most 300; a boss two above its sector's highest.
    assert_eq!(
        follower_level(90, (Rank::Common, 701, false), Some(&start), &rules),
        90
    );
    assert_eq!(
        follower_level(15, (Rank::Boss, 679, false), Some(&start), &rules),
        6
    );
    // On bronze the scale keeps the hero's level.
    assert_eq!(scaled_level(15, &rules), 15);
    assert_eq!(scaled_level(0, &rules), 1);
}

#[test]
fn a_high_heros_kills_earn_less_by_the_cap_the_decay_and_the_fade() {
    let rules = Rules::default();
    let worth = [52, 48];
    // Up to level 50 the whole; at 60 by (50/60)².
    assert_eq!(experience_of(worth, 1, 1, &rules), 100);
    let at_60 = experience_of(worth, 60, 60, &rules);
    assert!(
        (to_f32(at_60) - 2_932.0 * 2_500.0 / 3_600.0).abs() <= 1.0,
        "{at_60}"
    );
    // At 80 also by the fade of bronze, (101 − 80)/31.
    let at_80 = experience_of(worth, 80, 80, &rules);
    let expected = 3_892.0 * 2_500.0 / 6_400.0 * 21.0 / 31.0;
    assert!((to_f32(at_80) - expected).abs() <= 1.0, "{at_80}");
    // From 101 on bronze, 1 a kill.
    assert_eq!(experience_of(worth, 101, 101, &rules), 1);
    assert!((decay(110) - 0.985_f32.powi(11)).abs() < 1e-5);
    assert!((decay(99) - 1.0).abs() < f32::EPSILON);
}

#[test]
fn an_item_of_no_template_keeps_its_records_values_and_one_of_a_template_is_made() {
    // docs/re/items.md, "The item maker `0x5D5080`": the maker leaves the record of an item of
    // no template as it is, as an NPC's 1833.
    let record = |id| opensacred_data::tables::Weapon {
        id,
        parent: 0,
        name: String::new(),
        floats_00: [0.0; 5],
        bytes_14: [0; 4],
        float_18: 0.0,
        bytes_1c: [0; 8],
        words_84: blade(),
    };
    let templates = Templates::new(&[dagger_template()], &[record(1833), record(1712)]);
    let mut rng = Rng::of(51, 39, 0);
    let kept = templates.make_or_kept(1833, 38, (Difficulty::Bronze, 0), &mut rng);
    assert_eq!(kept, Some(ItemValues::of_record(&blade())));
    assert_eq!(
        templates.make(1833, 38, (Difficulty::Bronze, 0), &mut rng),
        None
    );
    // One of a template is made by it, not kept; one of no record has none.
    let made = templates.make_or_kept(1712, 1, (Difficulty::Bronze, 0), &mut rng);
    assert!(made.is_some_and(|made| made.scale != 0 && made != ItemValues::of_record(&blade())));
    assert_eq!(
        templates.make_or_kept(4321, 1, (Difficulty::Bronze, 0), &mut rng),
        None
    );
}

#[test]
fn a_goblins_dagger_of_level_1_does_12_to_15_by_its_template() {
    let templates = Templates::new(&[dagger_template()], &[]);
    let mut rng = Rng::of(51, 39, 0);
    let made: Vec<ItemValues> = (0..400)
        .filter_map(|_| templates.make(1712, 1, (Difficulty::Bronze, 0), &mut rng))
        .collect();
    assert_eq!(made.len(), 400);
    // Physical alone in most: 12 to 15; with an element, its most and the physical's sum
    // to 14 or 15.
    let alone = made
        .iter()
        .filter(|v| v.damage[1..].iter().all(|ends| ends[1] == 0.0))
        .count();
    assert!((300..380).contains(&alone), "{alone}");
    for values in &made {
        let most: f32 = values.damage.iter().map(|ends| ends[1]).sum();
        if values.damage[1..].iter().all(|ends| ends[1] == 0.0) {
            assert_eq!(values.damage[0], [12.0, 15.0]);
        } else {
            assert!((13.0..=16.0).contains(&most), "{values:?}");
        }
        assert!((5.0..=21.0).contains(&values.attack) && values.defence == 0.0);
    }
    // At level 5, 17 to 20.
    let level_5 = (0..50)
        .filter_map(|_| templates.make(1712, 5, (Difficulty::Bronze, 0), &mut rng))
        .find(|v| v.damage[1..].iter().all(|ends| ends[1] == 0.0));
    assert_eq!(level_5.map(|v| v.damage[0]), Some([17.0, 20.0]));
    // No template, no values.
    assert_eq!(
        templates.make(9999, 1, (Difficulty::Bronze, 0), &mut rng),
        None
    );
}

#[test]
fn the_difficulty_moves_a_made_items_damage_toward_magic_and_its_triples_class_it() {
    // Magic always at 50 % of the budget, physical always, and two triples: the Mage's class
    // (14) and the skill 11 at the level over 5.
    let mut template = dagger_template();
    template.words[8] = 100;
    template.words[11] = 0;
    template.words[14..17].copy_from_slice(&[100, 50, 50]);
    template.words[17] = 0;
    template.words[41..44].copy_from_slice(&[100, 0, 0]);
    template.words[44..47].copy_from_slice(&[100, 5, 5]);
    template.words[50..52].copy_from_slice(&[14, 111]);
    let templates = Templates::new(&[template], &[]);
    let mut rng = Rng::of(51, 39, 0);
    let share = |difficulty| {
        let values = templates
            .make(1712, 20, (difficulty, 0), &mut Rng::of(51, 39, 0))
            .unwrap();
        let sum: f32 = values.damage.iter().map(|ends| ends[1]).sum();
        values.damage[2][1] / sum
    };
    // Niobium's term 1.34 lifts the magic's share and takes its part from the physical.
    assert!(share(Difficulty::Niobium) > share(Difficulty::Bronze) + 0.1);
    let values = templates
        .make(1712, 20, (Difficulty::Bronze, 0), &mut rng)
        .unwrap();
    assert_eq!((values.classes, values.skill), (0x4, [11, 4]));
    // The difficulty it was made on, plus one, as the maker's flags' top byte (#2807).
    assert_eq!(values.difficulty, 1);
    let gold = templates
        .make(1712, 20, (Difficulty::Gold, 0), &mut rng)
        .unwrap();
    assert_eq!(gold.difficulty, 3);
}

/// The arts' speeds by the attributes `MagicRegen` (4) and `PhysicalRegen` (3), grown by the
/// level and raised by the items, the items' bonuses 813 and 814, set bonuses, and skill 12
/// (Meditation).
#[test]
fn the_arts_speeds_follow_the_regeneration_attributes_and_the_items() {
    let rules = Rules::default();
    let base = Base {
        id: 1,
        attributes: [10, 10, 10, 50, 20, 10],
        ..Base::default()
    };
    assert_eq!(
        arts_speeds(&base, 1, &Holds::default(), &[], &rules),
        arts::Speeds {
            spells: 1.2,
            weapon_arts: 1.5
        }
    );
    // At level 11 the attributes grow by their tenth each level: 40 and 100.
    assert_eq!(
        arts_speeds(&base, 11, &Holds::default(), &[], &rules),
        arts::Speeds {
            spells: 1.4,
            weapon_arts: 2.0
        }
    );
    let mut bonuses = [Bonus::default(); BONUSES];
    for (slot, effect, value) in [(0, 813, 10), (1, 814, 20), (2, 818, 10)] {
        bonuses[slot] = Bonus {
            condition: 0,
            effect,
            value,
        };
    }
    let mut holds = Holds {
        items: vec![ItemValues {
            bonuses,
            ..ItemValues::default()
        }],
        ..Holds::default()
    };
    holds.sets.arts_speed = 0.2;
    // The spells' `(1.0 + 0.1 + 0.2) * 1.2`, the weapon arts' `1.2 * 1.6` (`PhysicalRegen` 60).
    let speeds = arts_speeds(&base, 1, &holds, &[], &rules);
    assert!((speeds.spells - 1.56).abs() < 1e-6, "{speeds:?}");
    assert!((speeds.weapon_arts - 1.92).abs() < 1e-6, "{speeds:?}");
}

/// Skill 12 (Meditation, `0x566070` case `0xC`) adds `curve(Medoff, L) * 0.01f` to the spells'
/// regeneration speed before multiplying by `1 + MagicRegen * 0.01f`, leaves weapon arts' speed
/// alone, sums across slots, obeys balance overrides, and is overwritten by the Dwarf's copy of
/// weapon arts' speed.
#[test]
fn meditation_raises_spell_regeneration_speed_before_magic_regen() {
    let rules = Rules::default();
    let mage = Base {
        id: 3,
        attributes: [10, 10, 10, 50, 20, 10],
        ..Base::default()
    };
    let plain = arts_speeds(&mage, 1, &Holds::default(), &[], &rules);
    // Level 0 or another skill changes nothing.
    assert_eq!(
        arts_speeds(
            &mage,
            1,
            &Holds::default(),
            &[(MEDITATION, 0), (14, 20)],
            &rules
        ),
        plain
    );
    // Level 1: `Medoff = 12%` -> `(1.0 + 0.12) * 1.2 = 1.344`; weapon arts stay `1.5`.
    let at_1 = arts_speeds(&mage, 1, &Holds::default(), &[(MEDITATION, 1)], &rules);
    assert!((at_1.spells - 1.344).abs() < 1e-6, "{at_1:?}");
    assert_eq!(at_1.weapon_arts, plain.weapon_arts);
    // Level 51 (`Med__s + 1`): `Med__w = 300%` -> `(1.0 + 3.0) * 1.2 = 4.8`.
    let at_51 = arts_speeds(&mage, 1, &Holds::default(), &[(MEDITATION, 51)], &rules);
    assert!((at_51.spells - 4.8).abs() < 1e-6, "{at_51:?}");
    assert_eq!(at_51.weapon_arts, plain.weapon_arts);
    // Multiple Meditation slots each add to the spells' speed (`0x566070` slot loop).
    let twice = arts_speeds(
        &mage,
        1,
        &Holds::default(),
        &[(MEDITATION, 1), (MEDITATION, 1)],
        &rules,
    );
    assert!((twice.spells - 1.24 * 1.2).abs() < 1e-5, "{twice:?}");
    // Combines additively with item 813, set `arts_speed` and effect 11 before `MagicRegen`.
    let mut bonuses = [Bonus::default(); BONUSES];
    bonuses[0] = Bonus {
        condition: 0,
        effect: 813,
        value: 10,
    };
    let mut holds = Holds {
        items: vec![ItemValues {
            bonuses,
            ..ItemValues::default()
        }],
        ..Holds::default()
    };
    holds.sets.arts_speed = 0.2;
    let combined = arts_speeds_with(
        &mage,
        1,
        &holds,
        &[(MEDITATION, 1)],
        &[Effect::new(effects::ARTS_SPEED, 0.3)],
        &rules,
    );
    // `(1.0 + 0.1 + 0.2 + 0.3 + 0.12) * 1.2 = 2.064`; weapon arts `(1.0 + 0.3) * 1.5 = 1.95`.
    assert!((combined.spells - 2.064).abs() < 1e-5, "{combined:?}");
    assert!((combined.weapon_arts - 1.95).abs() < 1e-5, "{combined:?}");
    // Balance keys `Medoff`, `Med__s`, `Med__w` override the curve.
    let balance = Balance {
        variables: [("Medoff", 50.0_f32), ("Med__s", 10.0), ("Med__w", 200.0)]
            .into_iter()
            .map(|(name, value)| opensacred_data::tables::BalanceVariable {
                name: name.to_owned(),
                offset: 0,
                value: opensacred_data::tables::BalanceValue::F32(value),
            })
            .collect(),
        ..Balance::default()
    };
    let custom = Rules::of(Some(&balance));
    let at_custom_1 = arts_speeds(&mage, 1, &Holds::default(), &[(MEDITATION, 1)], &custom);
    assert!(
        (at_custom_1.spells - 1.5 * 1.2).abs() < 1e-5,
        "{at_custom_1:?}"
    );
    // At level `Med__s + 1 = 11`, curve reaches `Med__w = 200%` -> `(1.0 + 2.0) * 1.2 = 3.6`.
    let at_custom_11 = arts_speeds(&mage, 1, &Holds::default(), &[(MEDITATION, 11)], &custom);
    assert!(
        (at_custom_11.spells - 3.0 * 1.2).abs() < 1e-5,
        "{at_custom_11:?}"
    );
    // Dwarf (type 8) copies `weapon_arts` over `spells` after `0x566070`.
    let dwarf = Base { id: 8, ..mage };
    let dwarf_speeds = arts_speeds(&dwarf, 1, &Holds::default(), &[(MEDITATION, 51)], &rules);
    assert_eq!(dwarf_speeds.spells, dwarf_speeds.weapon_arts);
}

#[test]
fn a_records_words_give_the_items_values() {
    let mut bonuses = [Bonus::default(); BONUSES];
    bonuses[0] = Bonus {
        condition: 0,
        effect: 811,
        value: 14,
    };
    bonuses[1] = Bonus {
        condition: 0,
        effect: 812,
        value: 2,
    };
    assert_eq!(
        ItemValues::of_record(&blade()),
        ItemValues {
            damage: [[21.0, 23.0], [0.0; 2], [0.0; 2], [0.0; 2]],
            resistance: [0.0, 0.0, 0.0, 12.0],
            attack: 5.0,
            defence: 2.0,
            bonuses,
            class: 0,
            scale: 0,
            family: 0,
            sockets: [1, 3, 0, 0, 0, 0, 0, 0],
            classes: 0,
            skill: [0; 2],
            quality: 0,
            difficulty: 0,
        }
    );
    assert_eq!(ItemValues::of_record(&[]), ItemValues::default());
    // A record's quality and difficulty, the flags' bits 16 to 19 and 24 to 27.
    let mut made = blade();
    made[1] = 0x1302;
    let values = ItemValues::of_record(&made);
    assert_eq!((values.quality, values.difficulty), (2, 3));
}

#[test]
fn the_heros_bonuses_are_summed_by_condition_and_effect_and_sorted() {
    let bonus = |condition, effect, value| Bonus {
        condition,
        effect,
        value,
    };
    let mut sword = ItemValues::default();
    sword.bonuses[0] = bonus(0, 1071, 1);
    sword.bonuses[1] = bonus(0x2000, 801, 10);
    sword.bonuses[2] = bonus(0, 816, 3);
    // Class-restricted slot for Gladiator (2), inactive for Seraphim (1).
    sword.bonuses[3] = bonus(0x0200, 1012, 5);
    // Class-restricted slot for Seraphim (1), active for Seraphim (1).
    sword.bonuses[4] = bonus(0x0100, 15, 3);
    let mut ring = ItemValues::default();
    ring.bonuses[0] = bonus(0, 816, 2);
    ring.bonuses[1] = bonus(0, 801, 5);
    ring.bonuses[2] = bonus(0, 650, 4);
    let zero = [0.0; 6];
    let listed: Vec<(u16, u32, f32)> = listed_bonuses(&[sword, ring], 1, zero, zero)
        .iter()
        .map(|l| (l.condition, l.effect, l.value))
        .collect();
    // The 801s alike without the bit 13, the 816s summed; 800 to 999, then the arts, then
    // 600 to 799, then spells (< 200); Gladiator-only 1012 omitted for Seraphim (1).
    assert_eq!(
        listed,
        [
            (0, 801, 15.0),
            (0, 816, 5.0),
            (0, 1071, 1.0),
            (0, 650, 4.0),
            (0x0100, 15, 3.0),
        ]
    );
    // For Gladiator (2), 1012 is included and Seraphim-only 15 is omitted.
    let glad: Vec<(u16, u32, f32)> = listed_bonuses(&[sword], 2, zero, zero)
        .iter()
        .map(|l| (l.condition, l.effect, l.value))
        .collect();
    assert_eq!(
        glad,
        [
            (0, 801, 10.0),
            (0, 816, 3.0),
            (0x0200, 1012, 5.0),
            (0, 1071, 1.0),
        ]
    );
    // Vampiress night (7) admits Vampiress day (6) slots.
    let mut vamp = ItemValues::default();
    vamp.bonuses[0] = bonus(0x0600, 1022, 3);
    assert_eq!(listed_bonuses(&[vamp], 7, zero, zero).len(), 1);
    assert!(listed_bonuses(&[vamp], 3, zero, zero).is_empty());

    // Attribute-scaled slots evaluate via grown (combat_with) or combat (item_effect/opponent)
    // attributes and merge into the base effect id; integer stats truncate per slot.
    let mut scaled = ItemValues::default();
    // 815 scaled by Strength (a0 = 40 grown -> 25*40/100 = 10, truncated from 10.5 at a0=42).
    scaled.bonuses[0] = bonus(0, 815 | (1 << 16), 25);
    // 805 scaled by Dexterity (a2 = 50 grown -> 35*50/100 = 17.5).
    scaled.bonuses[1] = bonus(0, 805 | (2 << 16), 35);
    // 840 scaled by Strength uses post-item combat a0 = 100 -> 1*100/100 = 1.0, and marks hero.
    scaled.bonuses[2] = bonus(0, 840 | (1 << 16), 1);
    // Opponent-classed 841 strips opponent byte and merges with unclassed 841.
    scaled.bonuses[3] = bonus(5, 841, 5);
    scaled.bonuses[4] = bonus(0, 841, 3);
    // Opponent-classed 859 keeps its opponent byte.
    scaled.bonuses[5] = bonus(0xA, 859, 4);
    // Opponent-classed 847 and 860 are dropped (`counts_against_class`).
    scaled.bonuses[6] = bonus(7, 847, 35);
    // ANIMALS_FOE (864) with value 0 is retained.
    scaled.bonuses[7] = bonus(0, ANIMALS_FOE, 0);
    let grown = [42.0, 0.0, 50.0, 0.0, 0.0, 0.0];
    let combat_attrs = [100.0, 0.0, 80.0, 0.0, 0.0, 0.0];
    let got: Vec<(u16, u32, f32)> = listed_bonuses(&[scaled], 1, grown, combat_attrs)
        .iter()
        .map(|l| (l.condition, l.effect, l.value))
        .collect();
    assert_eq!(
        got,
        [
            (0, 805, 17.5),
            (0, 815, 10.0),
            (0, 840, 1.0),
            (0, 841, 8.0),
            (0xA, 859, 4.0),
            (0, ANIMALS_FOE, 0.0),
        ]
    );
    // Opponent-conditioned 805 uses combat attributes (a2 = 80 -> 10*80/100 = 8.0, not grown 5.0).
    let mut opp_scaled = ItemValues::default();
    opp_scaled.bonuses[0] = bonus(5, 805 | (2 << 16), 10);
    assert_eq!(
        listed_bonuses(&[opp_scaled], 1, grown, combat_attrs)[0].value,
        8.0
    );
    // Unmarked item_effect slots (868 or opponent-classed 859/843 alone) are omitted.
    let mut unmarked = ItemValues::default();
    unmarked.bonuses[0] = bonus(0, 868, 5);
    unmarked.bonuses[1] = bonus(0xA, 859, 3);
    unmarked.bonuses[2] = bonus(0xA, 843, 10);
    assert!(listed_bonuses(&[unmarked], 1, grown, combat_attrs).is_empty());
    // Zero-summing non-864 slots are omitted.
    let mut zeroed = ItemValues::default();
    zeroed.bonuses[0] = bonus(0, 815 | (1 << 16), 25);
    assert!(listed_bonuses(&[zeroed], 1, zero, zero).is_empty());
}

#[test]
fn the_sets_bonuses_count_in_the_values() {
    let rules = Rules::default();
    let seraphim = Base {
        id: 1,
        ..a_goblin()
    };
    let plain = combat(&seraphim, 1, Holds::default(), &[], &rules);
    // Set 22 at 5 and set 7 at 3 on bronze (#1727): the fire resistance +30 and its factor
    // +1, the attack speed +20, and set 51's pace times 1.15 at 4.
    let worn = crate::set_bonuses::Worn::of(
        (0..5)
            .map(|i| (7000 + i, 22))
            .chain((0..3).map(|i| (7100 + i, 7)))
            .chain((0..4).map(|i| (7200 + i, 51))),
    );
    let held = Holds {
        sets: crate::set_bonuses::stats(&worn, Difficulty::Bronze, false),
        ..Holds::default()
    };
    let wearing = combat(&seraphim, 1, held, &[], &rules);
    assert!((wearing.resistance_factors[1] - plain.resistance_factors[1] - 1.0).abs() < 1e-5);
    assert!(wearing.resistance[1] > plain.resistance[1] + 30.0);
    assert_eq!(wearing.speed, plain.speed + 20.0);
    assert_eq!(wearing.pace, (plain.pace * 1.15).trunc());
}

#[test]
fn a_creatures_pace_is_130_raised_by_its_items_and_its_skill_11() {
    let rules = Rules::default();
    let held = |items| Holds {
        weapon: true,
        shield: false,
        ranged: false,
        gun: false,
        items,
        ..Holds::default()
    };
    let nothing = Holds::default;
    // A townsperson 655 at 130: its walk of 60 at `GameSpeed` 1.25 times 1.3, 97.5 units a
    // second (the original's about 102, #599).
    let townsperson = Base {
        id: 655,
        skills: [0; SLOTS],
        ..a_wolf()
    };
    let walker = combat(&townsperson, 1, nothing(), &[], &rules);
    assert_eq!(walker.pace, 130.0);
    assert!((60.0 * 1.25 * walker.pace_factor() - 97.5).abs() < 1e-3);
    // The Seraphim's blade's +2 (and +14 to its attack speed): 132, her run of 180 at 297
    // units a second (the original's 294, and the driver's 154 and 132).
    let seraphim = Base {
        id: 1,
        ..a_goblin()
    };
    let runner = combat(
        &seraphim,
        1,
        held(vec![ItemValues::of_record(&blade())]),
        &[],
        &rules,
    );
    assert_eq!((runner.pace, runner.speed), (132.0, 154.0));
    assert!((180.0 * 1.25 * runner.pace_factor() - 297.0).abs() < 1e-3);
    // The Wood Elf's 120.
    let wood_elf = Base {
        id: 5,
        ..a_goblin()
    };
    assert_eq!(combat(&wood_elf, 1, nothing(), &[], &rules).pace, 120.0);
    // The skill 11 by its curve `RoffSP`, `R_s_SP`, `R_w_SP`: 1 at level 1, 2 at level 4.
    assert_eq!(
        combat(&townsperson, 3, nothing(), &[(11, 1)], &rules).pace,
        131.0
    );
    assert_eq!(
        combat(&townsperson, 12, nothing(), &[(11, 4)], &rules).pace,
        132.0
    );
}

#[test]
fn the_items_bonus_slots_count_in_the_values() {
    let rules = Rules::default();
    let held = |items: Vec<ItemValues>| Holds {
        weapon: true,
        shield: false,
        ranged: false,
        gun: false,
        items,
        ..Holds::default()
    };
    let plain = ItemValues {
        bonuses: [Bonus::default(); BONUSES],
        ..ItemValues::of_record(&blade())
    };
    let (with, without) = (
        combat(
            &a_goblin(),
            1,
            held(vec![ItemValues::of_record(&blade())]),
            &[],
            &rules,
        ),
        combat(&a_goblin(), 1, held(vec![plain]), &[], &rules),
    );
    // 811 raises the attack speed by its value, as the Seraphim's 154 in the original (#490).
    assert!(near(with.speed, without.speed + 14.0));
    assert_eq!(with.attack, without.attack);
    // 801 scaled by `a0` (byte 2 of 1) adds 11 times `a0` over 100 to the physical ends; 809
    // and 810 a hundredth of theirs to the multipliers of `A` and `D`; 816 raises `a2`,
    // and with it `A` by half and `D` by 0.8.
    let mut slots = [Bonus::default(); BONUSES];
    slots[0] = Bonus {
        condition: 0,
        effect: 0x1_0321,
        value: 11,
    };
    slots[1] = Bonus {
        condition: 0,
        effect: 816,
        value: 5,
    };
    let sword = ItemValues {
        bonuses: slots,
        ..plain
    };
    let goblin = combat(&a_goblin(), 1, held(vec![sword]), &[], &rules);
    let a0 = f32::from(a_goblin().attributes[0]);
    let factor = without.damage[0][0] / 21.0;
    assert!(near(
        goblin.damage[0][0],
        (21.0 + (11.0 * a0).trunc() * 0.01) * factor
    ));
    assert!(near(goblin.attack, without.attack + 2.5));
    assert!(near(goblin.defence, without.defence + 4.0));
    // A bonus against an opponent's class or for another hero's type does not count.
    let mut slots = [Bonus::default(); BONUSES];
    slots[0] = Bonus {
        condition: 0x0205,
        effect: 811,
        value: 14,
    };
    let other = ItemValues {
        bonuses: slots,
        ..plain
    };
    assert_eq!(
        combat(&a_goblin(), 1, held(vec![other]), &[], &rules).speed,
        without.speed
    );
}

#[test]
fn a_hurled_items_damages_take_its_own_slots_by_the_throwers_attributes() {
    let slot = |condition, effect, value| Bonus {
        condition,
        effect,
        value,
    };
    // The 7900 seen in the original (#3372): 22 to 28 physical, its slot 0 an 801 of the bit
    // 14 scaled by `a0`, 11; at `a0` 56 it adds 6.16 to both ends.
    let mut bonuses = [Bonus::default(); BONUSES];
    bonuses[0] = slot(0x4000, 0x1_0321, 11);
    let sword = ItemValues {
        damage: [[22.0, 28.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        bonuses,
        ..ItemValues::default()
    };
    let attributes = [56.0, 30.0, 20.0, 40.0, 10.0, 5.0];
    let [physical, fire, ..] = sword.hurled_damage(attributes, None);
    assert!(near(physical[0], 28.16) && near(physical[1], 34.16));
    assert_eq!(fire, [0.0, 0.0]);
    // A fire 802 of a class 13 adds its plain value; an 806 of the bit 14 then raises the
    // fire by its 50 per cent, scaled by `a2` (byte 2 of 2) to 10.
    bonuses[1] = slot(0x000D, 802, 4);
    bonuses[2] = slot(0x4000, 0x2_0326, 50);
    let fiery = ItemValues {
        damage: [[22.0, 28.0], [2.0, 6.0], [0.0; 2], [0.0; 2]],
        bonuses,
        ..sword
    };
    let [_, fire, magic, poison] = fiery.hurled_damage(attributes, None);
    assert!(near(fire[0], 6.6) && near(fire[1], 11.0));
    assert_eq!((magic, poison), ([0.0, 0.0], [0.0, 0.0]));
    // Without a struck creature none counts against an opponent's class, nor an 801 of the
    // bit 15 (a resistance), nor an 805 without the bit 14, nor another effect.
    for skipped in [
        slot(0x0005, 801, 9),
        slot(0x8000, 804, 9),
        slot(0x2000, 805, 90),
        slot(0x0000, 808, 90),
        slot(0x4000, 809, 90),
        slot(0x0000, 800, 9),
    ] {
        let mut bonuses = [Bonus::default(); BONUSES];
        bonuses[0] = skipped;
        let item = ItemValues {
            damage: [[1.0, 2.0]; KINDS],
            bonuses,
            ..ItemValues::default()
        };
        assert_eq!(
            item.hurled_damage(attributes, None),
            [[1.0, 2.0]; KINDS],
            "{skipped:?}"
        );
    }
    // 804 adds to the poison and 808 multiplies it, the slots in order.
    let mut bonuses = [Bonus::default(); BONUSES];
    bonuses[0] = slot(0, 804, 2);
    bonuses[1] = slot(0x4000, 808, 100);
    let item = ItemValues {
        damage: [[1.0, 2.0]; KINDS],
        bonuses,
        ..ItemValues::default()
    };
    assert_eq!(item.hurled_damage(attributes, None)[3], [6.0, 8.0]);
}

#[test]
fn the_slots_against_a_class_raise_the_strikes_records() {
    let slot = |condition, effect, value| Bonus {
        condition,
        effect,
        value,
    };
    let mut bonuses = [Bonus::default(); BONUSES];
    // Against the side 9: 801 to the ends, 802 of the bit 15 to the fire's resistance, 806 of
    // no bit and 807 of the bit 14 to the multipliers, 808 of the bit 15 to the poison's
    // factor, 805 of the bit 13 to none, 809 and 810 to A's and D's.
    bonuses[0] = slot(0x0009, 801, 5);
    bonuses[1] = slot(0x8009, 802, 6);
    bonuses[2] = slot(0x0009, 806, 50);
    bonuses[3] = slot(0x4009, 807, 20);
    bonuses[4] = slot(0x8009, 808, 10);
    bonuses[5] = slot(0x2009, 805, 90);
    bonuses[6] = slot(0x0009, 809, 25);
    bonuses[7] = slot(0x0009, 810, 40);
    let item = ItemValues {
        bonuses,
        ..ItemValues::default()
    };
    let demon = HurledAt {
        thrower: 2,
        side: 9,
        ranged: false,
        mounted: false,
    };
    let add = against_class(std::slice::from_ref(&item), [0.0; 6], demon);
    assert_eq!(add.ends, [5.0, 0.0, 0.0, 0.0]);
    assert_eq!(add.resistance, [0.0, 6.0, 0.0, 0.0]);
    assert!(near(add.multipliers[1], 0.5) && near(add.multipliers[2], 0.2));
    assert!(near(add.resistance_factors[3], 0.1) && near(add.multipliers[0], 0.0));
    assert!(near(add.attack_factor, 0.25) && near(add.defence_factor, 0.4));
    // Another side, or a slot of no class, adds nothing.
    let other = HurledAt { side: 5, ..demon };
    assert_eq!(
        against_class(std::slice::from_ref(&item), [0.0; 6], other),
        AgainstClass::default()
    );
    let mut plain = [Bonus::default(); BONUSES];
    plain[0] = slot(0x0000, 801, 5);
    plain[1] = slot(0x000D, 809, 5);
    let plain = ItemValues {
        bonuses: plain,
        ..ItemValues::default()
    };
    assert_eq!(
        against_class(&[plain], [0.0; 6], demon),
        AgainstClass::default()
    );
    // A slot of the class 0 or 13 is the recomputation's, whatever the opponent's side.
    for class in [0x0000, 0x000D] {
        let mut own = [Bonus::default(); BONUSES];
        own[0] = slot(class, 801, 5);
        let own = ItemValues {
            bonuses: own,
            ..ItemValues::default()
        };
        let side = HurledAt {
            side: u8::try_from(class).unwrap_or(0),
            ..demon
        };
        assert_eq!(
            against_class(&[own], [0.0; 6], side),
            AgainstClass::default()
        );
    }
    // The records: the physical's ends 10 and 20 at a multiplier of 2 (its own 5 and 10), the
    // fire's 4 and 6 at 1, the magic's of a multiplier of 0, A of 100 at 1.25, D of 50 at 1.25.
    let combat = Combat {
        attack: 100.0,
        defence: 50.0,
        damage: [[10.0, 20.0], [4.0, 6.0], [0.0; 2], [0.0; 2]],
        resistance: [0.0, 30.0, 0.0, 10.0],
        damping: [0; KINDS],
        speed: 100.0,
        pace: 100.0,
        multipliers: [2.0, 1.0, 0.0, 1.0],
        resistance_factors: [1.0, 1.5, 0.0, 1.0],
        spells: [1.0; KINDS],
        cast: CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.25,
        defence_factor: 1.25,
        attack_base: 80.0,
        defence_base: 40.0,
    };
    let add = AgainstClass {
        ends: [5.0, 0.0, 3.0, 0.0],
        resistance: [0.0, 6.0, 2.0, 0.0],
        multipliers: [0.0, 0.5, 0.5, 0.0],
        resistance_factors: [0.0, 0.0, 0.5, 0.5],
        attack_factor: 0.25,
        defence_factor: 0.5,
        lowered: None,
    };
    let striking = combat.striking_with(&add);
    // (5 + 5)·2 and (10 + 5)·2; the fire's 4·1.5 and 6·1.5; the magic's, of no multiplier, 0
    // of its own and 3 more by 0.5; A 80·1.5.
    assert!(near(striking.damage[0][0], 20.0) && near(striking.damage[0][1], 30.0));
    assert!(near(striking.damage[1][0], 6.0) && near(striking.damage[1][1], 9.0));
    assert_eq!(striking.damage[2], [1.5, 1.5]);
    assert!(near(striking.attack, 120.0));
    assert_eq!(striking.resistance, combat.resistance);
    let struck = combat.struck_with(&add);
    // The fire's resistance (30/1.5 + 6)·1.5, the magic's of no factor 0 of its own and 2 more
    // by 0.5, the poison's 10·1.5; D 40·1.75.
    assert!(near(struck.resistance[1], 39.0) && near(struck.resistance[3], 15.0));
    assert_eq!(struck.resistance[2], 1.0);
    assert!(near(struck.defence, 70.0));
    assert_eq!(struck.damage, combat.damage);
    // Base factor 0.0 with positive opponent-class factor still applies to pre-multiplier A and D.
    let unmultiplied = Combat {
        attack: 0.0,
        defence: 0.0,
        attack_factor: 0.0,
        defence_factor: 0.0,
        ..combat
    };
    assert_eq!(unmultiplied.striking_with(&add).attack, 20.0);
    assert_eq!(unmultiplied.struck_with(&add).defence, 20.0);
    // Nothing to add leaves them as they are.
    assert_eq!(combat.striking_with(&AgainstClass::default()), combat);
    assert_eq!(combat.struck_with(&AgainstClass::default()), combat);
    // The purple potion of 0.8 against an undead: each multiplier and factor 0.8 more, so
    // the physical's 5·2.8 and 10·2.8, the fire's 4·1.8 and 6·1.8, the fire's resistance
    // 30/1.5·2.3.
    let bearer = AgainstClass::default().with_potions(&[0.8], true, &[], false);
    assert_eq!(bearer.multipliers, [0.8; KINDS]);
    assert_eq!(bearer.resistance_factors, [0.8; KINDS]);
    assert_eq!(bearer.lowered, None);
    let striking = combat.striking_with(&bearer);
    assert!(near(striking.damage[0][0], 14.0) && near(striking.damage[0][1], 28.0));
    assert!(near(striking.damage[1][0], 7.2) && near(striking.damage[1][1], 10.8));
    assert!(near(combat.struck_with(&bearer).resistance[1], 46.0));
    // None against no undead, or bearing none.
    let none = AgainstClass::default();
    assert_eq!(none.with_potions(&[0.8], false, &[], false), none);
    assert_eq!(none.with_potions(&[], true, &[], false), none);
    // An undead against a bearer of two potions: its multipliers and factors times 0.8·0.5,
    // the physical's 10·0.4 and 20·0.4, the fire's resistance 30·0.4, the poison's 10·0.4.
    let undead = none.with_potions(&[], false, &[0.8, 0.5], true);
    assert_eq!(undead.lowered, Some(0.4));
    let striking = combat.striking_with(&undead);
    assert!(near(striking.damage[0][0], 4.0) && near(striking.damage[0][1], 8.0));
    let struck = combat.struck_with(&undead);
    assert!(near(struck.resistance[1], 12.0) && near(struck.resistance[3], 4.0));
    assert_eq!((striking.attack, struck.defence), (100.0, 50.0));
    // None for a holder that is no undead, or against one that bears none.
    assert_eq!(none.with_potions(&[], false, &[0.8], false), none);
    assert_eq!(none.with_potions(&[], false, &[], true), none);
}

#[test]
fn a_hurled_items_slots_against_a_class_count_against_a_struck_creature_of_it() {
    let slot = |condition, value| Bonus {
        condition,
        effect: 801,
        value,
    };
    let item = |bonus| {
        let mut bonuses = [Bonus::default(); BONUSES];
        bonuses[0] = bonus;
        ItemValues {
            damage: [[10.0, 20.0], [0.0; 2], [0.0; 2], [0.0; 2]],
            bonuses,
            ..ItemValues::default()
        }
    };
    let attributes = [0.0; 6];
    let physical = |bonus, at| item(bonus).hurled_damage(attributes, at)[0];
    // The Gladiator (2) strikes a demon of the side 9, which holds a bow and rides.
    let demon = HurledAt {
        thrower: 2,
        side: 9,
        ranged: true,
        mounted: true,
    };
    // A slot against its side counts, one against another side not.
    assert_eq!(physical(slot(0x0009, 5), Some(demon)), [15.0, 25.0]);
    assert_eq!(physical(slot(0x0005, 5), Some(demon)), [10.0, 20.0]);
    // Nor without a struck creature, the tooltip's case.
    assert_eq!(physical(slot(0x0009, 5), None), [10.0, 20.0]);
    // The classes 0x80 and 0x81, one ranged and one mounted.
    assert_eq!(physical(slot(0x0080, 3), Some(demon)), [13.0, 23.0]);
    assert_eq!(physical(slot(0x0081, 4), Some(demon)), [14.0, 24.0]);
    let afoot = HurledAt {
        ranged: false,
        mounted: false,
        ..demon
    };
    assert_eq!(physical(slot(0x0080, 3), Some(afoot)), [10.0, 20.0]);
    assert_eq!(physical(slot(0x0081, 4), Some(afoot)), [10.0, 20.0]);
    // Its bits 8 to 11 admit the Gladiator, 0 or 7, or not another hero's type.
    assert_eq!(physical(slot(0x0209, 5), Some(demon)), [15.0, 25.0]);
    assert_eq!(physical(slot(0x0709, 5), Some(demon)), [15.0, 25.0]);
    assert_eq!(physical(slot(0x0309, 5), Some(demon)), [10.0, 20.0]);
    // A slot of no class or of the class 13 counts whatever the type's bits.
    assert_eq!(physical(slot(0x0300, 5), Some(demon)), [15.0, 25.0]);
    assert_eq!(physical(slot(0x030D, 5), None), [15.0, 25.0]);
}

#[test]
fn a_slot_holds_of_no_opponents_class_or_of_the_class_13_for_the_holders_it_admits() {
    let slot = |condition| Bonus {
        condition,
        effect: 811,
        value: 1,
    };
    // Of any holder: no class or the class 13 counts, an opponent's class not.
    assert!(slot(0x0000).holds(588) && slot(0x000D).holds(588));
    assert!(slot(0x0700).holds(588) && slot(0x070D).holds(588));
    assert!(!slot(0x0005).holds(588) && !slot(0x000C).holds(588));
    // Of a hero's type alone.
    assert!(slot(0x0300).holds(3) && !slot(0x0300).holds(2));
}

#[test]
fn a_bonus_against_the_undead_marks_them_for_any_holder_it_admits() {
    let item = |condition| {
        let mut bonuses = [Bonus::default(); BONUSES];
        bonuses[3] = Bonus {
            condition,
            effect: 801,
            value: 4,
        };
        ItemValues {
            bonuses,
            ..ItemValues::default()
        }
    };
    let plain = ItemValues::default();
    // A slot against the class 5 of any holder (#3385), whatever its effect.
    assert!(marks_undead(&[plain, item(0x0005)], 2));
    assert!(marks_undead(&[item(0x0705)], 588));
    // Of a hero's type: the Gladiator's (2) alone, and the Vampiress's both 6 and 7.
    assert!(marks_undead(&[item(0x0205)], 2));
    assert!(!marks_undead(&[item(0x0205)], 3));
    assert!(marks_undead(&[item(0x0605)], 7));
    assert!(!marks_undead(&[item(0x0305)], 7));
    // Against another class, or none.
    assert!(!marks_undead(&[item(0x0004)], 2));
    assert!(!marks_undead(&[item(0x0000), plain], 2));
    assert!(!marks_undead(&[], 2));
    // `bonuses_mark_undead` directly matches a bonus slice.
    assert!(bonuses_mark_undead(&item(0x0005).bonuses, 1));
    assert!(!bonuses_mark_undead(&item(0x0205).bonuses, 1));
    assert!(!bonuses_mark_undead(&plain.bonuses, 1));
}

#[test]
fn item_values_has_combat_values_checks_every_stat_and_bonus_field() {
    assert!(!ItemValues::default().has_combat_values());
    assert!(
        ItemValues {
            attack: 1.0,
            ..ItemValues::default()
        }
        .has_combat_values()
    );
    assert!(
        ItemValues {
            defence: 1.0,
            ..ItemValues::default()
        }
        .has_combat_values()
    );
    assert!(
        ItemValues {
            damage: [[1.0, 0.0], [0.0; 2], [0.0; 2], [0.0; 2]],
            ..ItemValues::default()
        }
        .has_combat_values()
    );
    assert!(
        ItemValues {
            damage: [[0.0, 2.0], [0.0; 2], [0.0; 2], [0.0; 2]],
            ..ItemValues::default()
        }
        .has_combat_values()
    );
    assert!(
        ItemValues {
            resistance: [0.0, 5.0, 0.0, 0.0],
            ..ItemValues::default()
        }
        .has_combat_values()
    );
    let mut high_only = ItemValues::default();
    high_only.bonuses[0] = Bonus {
        condition: 0,
        effect: 1 << 16,
        value: 5,
    };
    assert!(!high_only.has_combat_values());
    let mut with_bonus = ItemValues::default();
    with_bonus.bonuses[0] = Bonus {
        condition: 0,
        effect: 801,
        value: 5,
    };
    assert!(with_bonus.has_combat_values());
}

#[test]
fn an_armed_creature_takes_its_weapons_damage_for_its_bonuses() {
    let rules = Rules::default();
    let dagger = ItemValues {
        damage: [[12.0, 15.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        attack: 10.0,
        ..ItemValues::default()
    };
    let held = Holds {
        weapon: true,
        shield: false,
        ranged: false,
        gun: false,
        items: vec![dagger],
        ..Holds::default()
    };
    let goblin = combat(&a_goblin(), 1, held.clone(), &[], &rules);
    // With a ranged weapon the physical multiplier takes `b2` for `b0` (#492): the goblin's
    // `b2` of 22 for its `b0` of 15.
    let archer = combat(
        &a_goblin(),
        1,
        Holds {
            ranged: true,
            ..held.clone()
        },
        &[],
        &rules,
    );
    let part = |b: f32| {
        let f = (156.0 - rules.stat_offset) / 156.0 + rules.stat_offset + 9.0;
        f * b / 10.0 / rules.damage_divisors[0]
    };
    let [b0, _, b2, ..] = a_goblin().attributes.map(f32::from);
    assert!(near(
        archer.damage[0][1] / goblin.damage[0][1],
        (1.0 + part(b2)) / (1.0 + part(b0))
    ));
    // 12 to 15 times the goblin's multiplier, 1.204; its attack 18.5 + 10.
    assert!(near(goblin.damage[0][0], 12.0 * 1.2037) && near(goblin.damage[0][1], 15.0 * 1.2037));
    assert!(near(goblin.attack, 28.5));
}

#[test]
fn the_fills_make_bosses_and_champions_by_type_and_by_chance() {
    let rules = Rules::default();
    let mut rng = Rng::of(50, 39, 0);
    assert_eq!(Rank::of_fill(203, false, &mut rng, &rules), Rank::Champion);
    let coins: Vec<Rank> = (0..100)
        .map(|_| Rank::of_fill(48, false, &mut rng, &rules))
        .collect();
    assert!(coins.contains(&Rank::Boss) && coins.contains(&Rank::Champion));
    assert!(!coins.contains(&Rank::Common));
    // About 2 % of the hostile creatures, none of the peaceful.
    let champions = (0..10_000)
        .filter(|_| Rank::of_fill(76, true, &mut rng, &rules) == Rank::Champion)
        .count();
    assert!((120..290).contains(&champions), "{champions}");
    assert!((0..1000).all(|_| Rank::of_fill(76, false, &mut rng, &rules) == Rank::Common));
}

#[test]
fn a_fills_343_and_212_take_a_champions_levelling_alone() {
    // `FillSector` makes them at the marker level 1 with `+0xB0` bit `0x400` and no mark,
    // hostile or not (#621).
    let rules = Rules::default();
    let mut rng = Rng::of(50, 39, 0);
    for (creature, hostile) in [(343, true), (343, false), (212, true), (212, false)] {
        assert_eq!(
            Rank::of_fill(creature, hostile, &mut rng, &rules),
            Rank::Levelled
        );
    }
    // The strike levels it as a champion; the mark's factors stay a common creature's.
    let values = SpawnValues {
        density: 50,
        lowest: 4,
        highest: 7,
    };
    assert_eq!(
        Rank::Levelled.level(1, (5, Played::default()), &values, false, &rules),
        Rank::Champion.level(1, (5, Played::default()), &values, false, &rules)
    );
    assert_eq!(Rank::Levelled.health(343, 2, &rules), 1.0);
    assert_eq!(Rank::Levelled.fight(&rules), [1.0, 1.0]);
    assert_eq!(Rank::Levelled.experience(), 1.0);
    // Its strikes at the hero skip the factor of its level, as a champion's do (#615).
    assert_eq!(
        weapons_factor(Some(Side::Defender), 1, Rank::Levelled, &rules),
        1.0
    );
    assert!(weapons_factor(Some(Side::Defender), 1, Rank::Common, &rules) < 1.0);
}

#[test]
fn a_boss_or_champion_takes_the_heros_level_plus_two_within_its_sectors() {
    let rules = Rules::default();
    let values = SpawnValues {
        density: 50,
        lowest: 4,
        highest: 7,
    };
    assert_eq!(
        Rank::Boss.level(5, (1, Played::default()), &values, false, &rules),
        4
    );
    assert_eq!(
        Rank::Champion.level(5, (6, Played::default()), &values, false, &rules),
        8
    );
    // At most the sector's highest plus two, but for a big type.
    assert_eq!(
        Rank::Boss.level(5, (20, Played::default()), &values, false, &rules),
        9
    );
    assert_eq!(
        Rank::Boss.level(5, (20, Played::default()), &values, true, &rules),
        22
    );
    // In a sector without its record of levels, no top holds it.
    let unbounded = SpawnValues::default();
    assert_eq!(
        Rank::Boss.level(5, (20, Played::default()), &unbounded, false, &rules),
        22
    );
    assert_eq!(
        Rank::Champion.level(5, (20, Played::default()), &unbounded, false, &rules),
        22
    );
    // Then by the survival counter (`0x5510C5`): 121 minutes give 5 %, six pieces of set 28 on
    // niobium 2 more; 42 to 44 and 45.
    let played = |minutes, sets| Played { minutes, sets };
    assert_eq!(played(14, 0).per_cent(), 0);
    assert_eq!(played(15, 0).per_cent(), 1);
    assert_eq!(
        Rank::Boss.level(5, (40, played(121, 0)), &values, true, &rules),
        44
    );
    assert_eq!(
        Rank::Boss.level(5, (40, played(121, 2)), &values, true, &rules),
        45
    );
    assert_eq!(
        Rank::Common.level(5, (20, Played::default()), &values, false, &rules),
        5
    );
    // Its factors.
    assert!((Rank::Boss.health(76, 8, &rules) - 2.5).abs() < 1e-6);
    assert!((Rank::Champion.health(137, 8, &rules) - 6.0).abs() < 1e-6);
    assert_eq!(Rank::Boss.fight(&rules), [1.5, 2.0]);
    assert!((Rank::Champion.experience() - 1.5).abs() < 1e-6);
    let rules = Rules::default();
    let earned = |rank| experience_with([20, 5], 1, 1, &rules, (0.0, 0.0), rank);
    assert_eq!(earned(Rank::Champion), 37);
    assert_eq!(earned(Rank::Boss), 50);
    assert_eq!((earned(Rank::Common), earned(Rank::Levelled)), (25, 25));
    // The factor comes before the whole: a champion's base of 12.7 earns 19, not 18 (#4392).
    let less = Rules {
        experience: [0.508, 0.85, 1.0, 1.1],
        ..Rules::default()
    };
    let earned = |rank| experience_with([20, 5], 1, 1, &less, (0.0, 0.0), rank);
    assert_eq!((earned(Rank::Common), earned(Rank::Champion)), (12, 19));
}

#[test]
fn a_creature_takes_on_a_hero_from_whom_it_is_worth_experience() {
    let balance = (0.85, 1.0);
    // A hero of level 1 is taken on by every creature; of level 5, by those of 3 and up; of
    // level 20, by those of 16 and up.
    assert!((1..50).all(|level| takes_on(level, 1, balance)));
    assert!(!takes_on(2, 5, balance) && takes_on(3, 5, balance));
    assert!(!takes_on(15, 20, balance) && takes_on(16, 20, balance));
}

#[test]
fn the_rare_effects_raise_a_strikes_damage_as_the_originals() {
    struct Rolls(Vec<u32>);
    impl Dice for Rolls {
        fn below(&mut self, n: u32) -> u32 {
            let roll = self.0.remove(0);
            assert!(roll < n, "{roll} below {n}");
            roll
        }
    }
    // 859's chance at a value of 10 of (100, 100, 98): 100·10/110 + 0.5, the rolls 0 to 9.
    let parameters = [100.0, 100.0, 98.0];
    assert!((rare_chance(10.0, parameters) - 9.590_909).abs() < 1e-5);
    assert!((rare_chance(1e6, parameters) - 98.0).abs() < 1e-9);
    assert!(rare_chance(0.0, parameters).abs() < f64::EPSILON);
    // A roll of 9 holds, then `m` 15 + 7: 40 becomes ⌊22·40/10⌋ = 88; a roll of 10 fails.
    let mut dice = Rolls(vec![9, 7]);
    assert_eq!(critical(40, 10.0, (parameters, false), &mut dice), Some(88));
    let mut dice = Rolls(vec![10]);
    assert_eq!(critical(40, 10.0, (parameters, false), &mut dice), None);
    // No value, no roll.
    assert_eq!(
        critical(40, 0.0, (parameters, false), &mut Rolls(Vec::new())),
        None
    );
    // 867: half the health lost and 50 % make 100 into 125 (the float `x` 0.25); 20 % make
    // it 109, `x` the float below 0.1; unhurt, as it was.
    let rules = Rules::default();
    assert_eq!(wounded(100, 50.0, (50, 100), &rules), 125);
    assert_eq!(wounded(100, 20.0, (50, 100), &rules), 109);
    assert_eq!(wounded(100, 20.0, (100, 100), &rules), 100);
    // 842 of 15 adds ⌊⌊57·15·0.01⌋·100·0.01⌋ to a strike of 57: 8, then 7, the float 0.01 a
    // little below a hundredth (800 of it is 7.9999998), so that the second truncation
    // takes 1 off a whole raise; its attacker keeps at least 1; none of no value.
    assert_eq!(painkiller(57, 15.0, &rules), 7);
    assert_eq!(painkiller(57, 2.0, &rules), 0);
    assert_eq!(painkiller(57, 0.0, &rules), 0);
    assert_eq!(painkiller_paid(30, 8), 22);
    assert_eq!(painkiller_paid(5, 8), 1);
    // 841 of 10 on bronze takes back 10 % of a strike of 80 against a health of 200, times
    // 1300/(50 + 1300) at a distance of 50: 7.7; against a health of 40, of 40 alone; at
    // the share 0.5 of niobium, half.
    let near = 1_300.0 / 1_350.0;
    assert!((leech((80, 200), (10.0, 1.0), 50.0, &rules) - 8.0 * near).abs() < 1e-4);
    assert!((leech((80, 40), (10.0, 1.0), 50.0, &rules) - 4.0 * near).abs() < 1e-4);
    assert!((leech((80, 200), (10.0, 0.5), 50.0, &rules) - 4.0 * near).abs() < 1e-4);
    // At 130,000 away its factor 0.00990 falls below 0.01: nothing; nothing of no value.
    assert_eq!(leech((80, 200), (10.0, 1.0), 130_000.0, &rules), 0.0);
    assert_eq!(leech((80, 200), (0.0, 1.0), 50.0, &rules), 0.0);
    // The leech raises the health, at most to its most, truncated.
    assert_eq!(leeched((50, 100), 7.7), 57);
    assert_eq!(leeched((98, 100), 7.7), 100);
    // The items' 859 against an opponent: a slot of no class counts, one of another side not.
    let mut bonuses = [Bonus::default(); BONUSES];
    bonuses[0] = Bonus {
        condition: 0,
        effect: CRITICAL,
        value: 12,
    };
    bonuses[1] = Bonus {
        condition: 7,
        effect: CRITICAL,
        value: 30,
    };
    let items = [ItemValues {
        bonuses,
        ..ItemValues::default()
    }];
    let side = |side| {
        Some(HurledAt {
            side,
            ..HurledAt::default()
        })
    };
    let none = [0.0; 6];
    assert!((item_effect(&items, 1, CRITICAL, none, side(3)) - 12.0).abs() < f32::EPSILON);
    assert!((item_effect(&items, 1, CRITICAL, none, side(7)) - 42.0).abs() < f32::EPSILON);
    assert!((item_effect(&items, 1, CRITICAL, none, None) - 42.0).abs() < f32::EPSILON);
    // Against a class of `0x80`, one ranged; of `0x81`, one mounted; no holder's type tested.
    bonuses[1].condition = 0x0380;
    bonuses[2] = Bonus {
        condition: 0x0281,
        effect: CRITICAL,
        value: 5,
    };
    let items = [ItemValues {
        bonuses,
        ..ItemValues::default()
    }];
    let at = |ranged, mounted| {
        Some(HurledAt {
            thrower: 1,
            side: 2,
            ranged,
            mounted,
        })
    };
    let effect = |at| item_effect(&items, 1, CRITICAL, none, at);
    assert!((effect(at(false, false)) - 12.0).abs() < f32::EPSILON);
    assert!((effect(at(true, false)) - 42.0).abs() < f32::EPSILON);
    assert!((effect(at(false, true)) - 17.0).abs() < f32::EPSILON);
    assert!((effect(at(true, true)) - 47.0).abs() < f32::EPSILON);
    // Each value by the attribute its effect's byte 2 names: 840 by `a0`, 853 by `a3`.
    let mut bonuses = [Bonus::default(); BONUSES];
    bonuses[0] = Bonus {
        condition: 0,
        effect: LUCK | 1 << 16,
        value: 20,
    };
    bonuses[1] = Bonus {
        condition: 0,
        effect: 853 | 4 << 16,
        value: 10,
    };
    let items = [ItemValues {
        bonuses,
        ..ItemValues::default()
    }];
    let attributes = [50.0, 0.0, 0.0, 120.0, 0.0, 0.0];
    assert!((item_effect(&items, 1, LUCK, attributes, None) - 10.0).abs() < f32::EPSILON);
    assert!((item_effect(&items, 1, 853, attributes, None) - 12.0).abs() < f32::EPSILON);
    assert!((items_luck(&items, 1, attributes) - 110.0).abs() < f32::EPSILON);
}

#[test]
fn a_slot_against_a_class_counts_where_the_record_or_the_getter_reads_it() {
    // Of no class, every effect.
    for condition in [0, 13, 0x0300, 0x030D] {
        assert!(counts_against_class(condition, 811));
        assert!(counts_against_class(condition, 4));
    }
    // Against a class: the record's and `item_effect`'s, not the spells' 805 to 808 alone nor
    // `0x5796A0`-only effects (845, 847-851, 860, 864) that require `of_no_opponents`.
    for effect in [
        801,
        804,
        809,
        810,
        840,
        841,
        843,
        852,
        859,
        868,
        805 | 1 << 16,
    ] {
        assert!(counts_against_class(5, effect), "{effect}");
    }
    for effect in [
        800, 811, 812, 816, 839, 844, 845, 847, 848, 849, 850, 851, 854, 857, 860, 864, 869, 870,
        4, 1002,
    ] {
        assert!(!counts_against_class(5, effect), "{effect}");
    }
    assert!(counts_against_class(0x0005, 806));
    assert!(counts_against_class(0x4005, 806));
    assert!(counts_against_class(0x8005, 806));
    assert!(counts_against_class(0xA005, 806));
    assert!(!counts_against_class(0x2005, 806));
    assert!(counts_against_class(0x6005, 806));
    assert!(!counts_against_class(0x2080, 808));

    // `reads_against_opponent` is true only for 801..=810 and 859 (CRITICAL).
    for effect in [801, 805, 810, 859, 859 | (1 << 16)] {
        assert!(reads_against_opponent(effect), "{effect}");
    }
    for effect in [800, 811, 840, 841, 843, 852, 858, 860, 868] {
        assert!(!reads_against_opponent(effect), "{effect}");
    }

    // `clock_extension_percent` and `Bonus::scaled_value`.
    assert_eq!(clock_extension_percent(1.0), None);
    assert_eq!(clock_extension_percent(clock_rate(1.0 - 0.1 * 17.0)), None);
    assert!(clock_extension_percent(1.0 + f32::EPSILON).is_some());
    assert!((clock_extension_percent(0.5).unwrap() - 100.0).abs() < 1e-6);
    assert!((clock_extension_percent(2.0).unwrap() - (-50.0)).abs() < 1e-6);
    let b = Bonus {
        condition: 0,
        effect: 815 | (1 << 16),
        value: 25,
    };
    assert!((b.scaled_value([40.0, 0.0, 0.0, 0.0, 0.0, 0.0]) - 10.0).abs() < 1e-6);
}

#[test]
fn an_item_of_the_bonus_864_makes_its_bearer_a_foe_of_the_animals() {
    let item = |condition: u16, effect: u32| {
        let mut bonuses = [Bonus::default(); BONUSES];
        bonuses[2] = Bonus {
            condition,
            effect,
            value: 3,
        };
        ItemValues {
            bonuses,
            ..ItemValues::default()
        }
    };
    assert!(!foes_of_animals(&[], 1));
    assert!(foes_of_animals(&[item(0, LUCK), item(0, ANIMALS_FOE)], 1));
    assert!(foes_of_animals(&[item(13, ANIMALS_FOE | 1 << 16)], 1));
    // A slot against a class of opponents counts in no recomputation.
    assert!(!foes_of_animals(&[item(6, ANIMALS_FOE)], 1));
    assert!(!foes_of_animals(&[item(0, ANIMALS_FOE + 1)], 1));
}

#[test]
fn the_items_luck_and_experience_are_their_effects_840_and_843() {
    // An item of the effect in two slots, the second against an opponent's side.
    let item = |effect, values: [i16; 2]| {
        let mut bonuses = [Bonus::default(); BONUSES];
        for (slot, value) in values.into_iter().enumerate() {
            bonuses[slot] = Bonus {
                condition: if slot == 1 { 7 } else { 0 },
                effect,
                value,
            };
        }
        ItemValues {
            bonuses,
            ..ItemValues::default()
        }
    };
    // 100 plus every slot's 840, an opponent's too.
    assert_eq!(items_luck(&[], 1, [0.0; 6]), 100.0);
    assert_eq!(items_luck(&[item(LUCK, [12, 5])], 1, [0.0; 6]), 117.0);
    assert_eq!(
        items_luck(
            &[item(LUCK, [-3, 0]), item(EXPERIENCE, [9, 0])],
            1,
            [0.0; 6]
        ),
        97.0
    );
    // A hundredth of the 843s.
    assert_eq!(items_experience(&[], 1, [0.0; 6]), 0.0);
    let share = items_experience(
        &[item(EXPERIENCE, [12, 5]), item(LUCK, [40, 0])],
        1,
        [0.0; 6],
    );
    assert!((share - 0.17).abs() < 1e-6, "{share}");
}

#[test]
fn the_items_effects_850_and_851_slow_the_clocks_night_and_day() {
    let item = |slots: &[(u32, u16, i16)]| {
        let mut bonuses = [Bonus::default(); BONUSES];
        for (slot, &(effect, condition, value)) in slots.iter().enumerate() {
            bonuses[slot] = Bonus {
                condition,
                effect,
                value,
            };
        }
        ItemValues {
            bonuses,
            ..ItemValues::default()
        }
    };
    assert_eq!(clock_rates(&[], 1, [0.0; 6]), [1.0, 1.0]);
    // A tenth of 851's 3 off the day's, of 850's 5 off the night's.
    let rates = clock_rates(
        &[item(&[(DAY_SLOWER, 0, 3)]), item(&[(NIGHT_SLOWER, 13, 5)])],
        1,
        [0.0; 6],
    );
    assert!(
        (rates[0] - 0.7).abs() < 1e-6 && (rates[1] - 0.5).abs() < 1e-6,
        "{rates:?}"
    );
    // A slot against a class of opponents counts not; another effect none.
    assert_eq!(
        clock_rates(&[item(&[(DAY_SLOWER, 7, 3), (LUCK, 0, 9)])], 1, [0.0; 6]),
        [1.0, 1.0]
    );
    // Each slot through the setter: 9 makes 0.1, which it makes 1.0, and the next 3 then 0.7;
    // a negative value speeds it, up to 5.0.
    let rates = clock_rates(
        &[item(&[(DAY_SLOWER, 0, 9), (DAY_SLOWER, 0, 3)])],
        1,
        [0.0; 6],
    );
    assert!((rates[0] - 0.7).abs() < 1e-6, "{rates:?}");
    let rates = clock_rates(&[item(&[(NIGHT_SLOWER, 0, -20)])], 1, [0.0; 6]);
    assert!((rates[1] - 3.0).abs() < 1e-6, "{rates:?}");
    assert_eq!(
        clock_rates(&[item(&[(NIGHT_SLOWER, 0, -41)])], 1, [0.0; 6]),
        [1.0, 1.0]
    );
    // The setter's bounds.
    assert_eq!(clock_rate(0.2), 0.2);
    assert_eq!(clock_rate(5.0), 5.0);
    assert_eq!(clock_rate(0.19), 1.0);
    assert_eq!(clock_rate(5.01), 1.0);
}

#[test]
fn a_health_rings_colour_size_alpha_and_fill() {
    let rules = Rules::default();
    // Of the hero's level 1: its own level 1 yellow, 3 red, a hero of level 20 against 15
    // grey, against 19 green to yellow (`q` (28/29 − 0.85)/0.15).
    assert_eq!(ring_colour(1, 1, &rules), [220, 240, 15]);
    assert_eq!(ring_colour(3, 1, &rules), [255, 0, 0]);
    assert_eq!(ring_colour(15, 20, &rules), [128, 128, 128]);
    let q = (28.0_f32 / 29.0 - 0.85) / 0.15;
    let byte = |v: f32| u8::try_from(whole_part(v)).unwrap_or(0);
    assert_eq!(
        ring_colour(19, 20, &rules),
        [
            byte(43.0 + 177.0 * q),
            byte(221.0 + 19.0 * q),
            byte(15.0 + 23.0 * (1.0 - q))
        ]
    );
    // Half the size, a third of the reach where that is 50, the hero's times 3/2.
    assert_eq!(ring_half_side(50, false), 25);
    assert_eq!(ring_half_side(24, false), 12);
    assert_eq!(ring_half_side(100, false), 33);
    assert_eq!(ring_half_side(50, true), 37);
    // Whole from half a second, `⌊512·t⌋` below it.
    assert_eq!([1.0, 0.5, 0.25, 0.0].map(ring_alpha), [255, 255, 128, 0]);
    // The fill: none of no health, a quarter to `(r, 0)`, the whole square at full health.
    let r = 10.0;
    assert_eq!(ring_pie(0.0, r), [[0.0, 0.0], [0.0, r], [0.0, r]]);
    let quarter = ring_pie(0.25, r);
    assert_eq!(quarter.len(), 5);
    let [x, y] = quarter[4];
    assert!((x - r).abs() < 1e-4 && y.abs() < 1e-4, "{x} {y}");
    let whole = ring_pie(1.0, r);
    assert_eq!(whole.len(), 10);
    let [x, y] = whole[9];
    assert!(x.abs() < 1e-3 && (y - r).abs() < 1e-3, "{x} {y}");
}

#[test]
fn a_rank_symbol_turns_once_in_16_s_and_spans_its_creatures_size() {
    assert_eq!(symbol_turn(0), 0.0);
    assert!((symbol_turn(4096) - std::f32::consts::FRAC_PI_2).abs() < 1e-5);
    assert!((symbol_turn(16_384) - std::f32::consts::TAU).abs() < 1e-4);
    // The counter's low 16 bits: at 65.536 s it starts again.
    assert_eq!(symbol_turn(65_536 + 4096), symbol_turn(4096));
    assert_eq!([50, 75, 130].map(symbol_half_side), [50, 74, 130]);
}

#[test]
fn a_fire_smoke_burns_any_creature_through_its_resistances() {
    // The variants 5 and 6, the fire smokes 813 and 876, and the geyser's 7; the others none.
    assert_eq!(scald(5), Some([10.0, 10.0, 0.0, 0.0]));
    assert_eq!(scald(6), Some([20.0, 20.0, 0.0, 0.0]));
    assert_eq!(scald(7), Some([100.0, 100.0, 0.0, 0.0]));
    assert_eq!(scald(4), None);
    assert_eq!(scald(12), None);
    // Seen 2026-11-10: the Daemon of level 1, her physical resistance 2.170 and her fire's
    // 1.584, took 17 a second from 813 (16.85), unweighed by the difficulty.
    let daemon = Combat {
        attack: 30.0,
        defence: 25.0,
        damage: [[0.0; 2]; 4],
        resistance: [2.170, 1.584, 3.0, 3.0],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: CAST_SPEED,
        attributes: [20.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 30.0,
        defence_base: 25.0,
    };
    let rules = Rules::default();
    let mut rng = Rng::of(1, 2, 2518);
    let smoke = scald(5).expect("813 strikes");
    assert_eq!(nobodys_strike(daemon, smoke, &rules, &mut rng).damage, 17);
    // A creature's too: nobody's strike takes none of the difficulty's factors (#4435).
    let landed = nobodys_strike(daemon, smoke, &rules, &mut rng);
    assert_eq!(landed.damage, 17);
    assert!(poisons(&landed, &mut rng).is_none());
    // A ghost's 200 of each kind poisons: its poison passes the resistance by more than 99.
    let landed = nobodys_strike(daemon, crate::script_traps::GHOST_DAMAGES, &rules, &mut rng);
    assert!(landed.damage > 17);
    assert!(poisons(&landed, &mut rng).is_some());
}

#[test]
fn the_steps_small_fire_burns_by_the_casters_strength_and_dexterity() {
    // Strength 100, dexterity 80, the multipliers 1: 20 physical, 16 fire, no more than 1000
    // and 200.
    assert_eq!(
        small_fire_damages(100.0, 80.0, [1.0, 1.0]),
        [20.0, 16.0, 0.0, 0.0]
    );
    assert_eq!(
        small_fire_damages(9000.0, 9000.0, [1.0, 1.0]),
        [1000.0, 200.0, 0.0, 0.0]
    );
    // Its burnt ground: the frames 4 to 0 over 0.3 s, 0 to 8 s, 0 to 15 over the ninth.
    use crate::particles::ground_frame;
    assert_eq!(
        [0.0, 0.1, 0.3, 4.0, 8.0].map(ground_frame),
        [Some(4), Some(3), Some(0), Some(0), Some(0)]
    );
    assert_eq!(
        [8.01, 8.5, 8.99, 9.5].map(ground_frame),
        [Some(0), Some(8), Some(15), None]
    );
}

#[test]
fn the_magic_defence_turns_aside_by_the_casters_level() {
    // Set 41's 15 at bronze: 60 % against a caster of level 10 without the magic lore, 43 %
    // of level 20, 31 % of level 20 with a lore of 50 % (`X` 30); none at 0, and no roll.
    let ward = |level, lore| magic_ward(15.0, level, lore).expect("a ward");
    assert!((ward(10, 0.0) - 0.6).abs() < 1e-6);
    assert!((ward(20, 0.0) - 15.0 / 35.0).abs() < 1e-6);
    assert!((ward(20, 50.0) - 15.0 / 45.0).abs() < 1e-6);
    assert_eq!(magic_ward(0.0, 10, 0.0), None);
    assert!(warded(0.5, 49) && !warded(0.5, 50));
    // The float 0.6 is a little above it, as the original's stored share: 61 rolls hold.
    assert!(warded(0.6, 60) && !warded(0.6, 61));
    // A share not whole holds on `⌈100·w⌉` rolls: 43 of 100 for 0.4286.
    let share = ward(20, 0.0);
    assert_eq!(
        (0..MAGIC_DEFENCE_FACES)
            .filter(|&roll| warded(share, roll))
            .count(),
        43
    );
}

#[test]
fn the_items_light_grows_the_light_by_its_per_cent() {
    // 1000 at 15 %: 1149.99… on the float 0.01, truncated to 1149; 700 at 7 %: 748.99…, 748.
    assert_eq!(lit_radius(1000.0, 15.0), 1149.0);
    assert_eq!(lit_radius(700.0, 7.0), 748.0);
    assert_eq!(lit_radius(200.0, 0.0), 200.0);
    // A value taken below −100 % puts the light out.
    assert_eq!(lit_radius(300.0, -150.0), 0.0);
}

#[test]
fn a_stonewall_refuses_a_knock_back_below_its_chance() {
    // 861 of (100, 100, 98) (`0x55DB4D`–`0x55DBD9`): a value of 50 holds below
    // 100·50/150 + 0.5 = 33.8, the rolls 0 to 33; at most 98; no roll at a value of 0 nor of
    // `2⁻²³`, a roll of 0 just above it.
    let params = [100.0, 100.0, 98.0];
    assert!(stands_firm(50.0, params, || 33) && !stands_firm(50.0, params, || 34));
    assert!(stands_firm(1e6, params, || 97) && !stands_firm(1e6, params, || 98));
    let least = 2f32.powi(-23);
    let no_roll = || -> u32 { panic!("no roll at a value of 2⁻²³ or less") };
    assert!(!stands_firm(0.0, params, no_roll) && !stands_firm(least, params, no_roll));
    assert!(stands_firm(least.next_up(), params, || 0));
}

#[test]
fn a_strike_stuns_below_its_chance() {
    // A value of 10 of (300, 301, 75): (1 − 300/311)·100 + 0.5 = 4.04, the rolls 0 to 4.
    let params = [300.0, 301.0, 75.0];
    assert!(stuns(10.0, params, 4) && !stuns(10.0, params, 5));
    assert!(!stuns(0.0, params, 0));
    assert!(stuns(1e6, params, 74) && !stuns(1e6, params, 75));
    // The odds that the list tells: 5 of 100 for 4.04; 10 of 101 for 859's 9.59.
    assert!((rare_odds(10.0, params, STUN_FACES) - 5.0).abs() < 1e-9);
    assert!((rare_odds(10.0, [100.0, 100.0, 90.0], CRITICAL_FACES) - 1000.0 / 101.0).abs() < 1e-9);
    assert!(rare_odds(0.0, params, STUN_FACES).abs() < f64::EPSILON);
    assert!((rare_odds(1e6, params, STUN_FACES) - 75.0).abs() < 1e-9);
    // The roll comes before the gold for the health's, drawn at a value of 0 too.
    struct Rolls(Vec<u32>);
    impl Dice for Rolls {
        fn below(&mut self, n: u32) -> u32 {
            let roll = self.0.remove(0);
            assert!(roll < n, "{roll} below {n}");
            roll
        }
    }
    let blow = |value| Blow {
        stun: Some((value, params)),
        gold: Some((20.0, 100)),
        ..Blow::default()
    };
    assert_eq!(
        taken(30.0, blow(10.0), &mut Rolls(vec![4, 50])),
        (30, 0, true)
    );
    assert_eq!(
        taken(30.0, blow(0.0), &mut Rolls(vec![0, 0])),
        (0, 30, false)
    );
    assert_eq!(
        taken(30.0, Blow::default(), &mut Rolls(Vec::new())),
        (30, 0, false)
    );
}

#[test]
fn a_strike_wounds_by_the_struck_ones_items_and_by_the_attackers_sets() {
    struct Rolls(Vec<u32>);
    impl Dice for Rolls {
        fn below(&mut self, n: u32) -> u32 {
            let roll = self.0.remove(0);
            assert!(roll < n, "{roll} below {n}");
            roll
        }
    }
    // The items' 857 of 20: a roll of 19 wounds for 10 s, of 20 not.
    assert_eq!(
        open_wound((20.0, true), ([None; 2], 1.0), false, &mut Rolls(vec![19])),
        Wounding {
            seconds: Some(10.0),
            fountains: 1
        }
    );
    assert_eq!(
        open_wound((20.0, true), ([None; 2], 1.0), false, &mut Rolls(vec![20])),
        Wounding::default()
    );
    // Not the hero's strike: no roll of the items.
    assert_eq!(
        open_wound(
            (20.0, false),
            ([None; 2], 1.0),
            false,
            &mut Rolls(Vec::new())
        ),
        Wounding::default()
    );
    // Set 31's block on silver: ⌊13.4⌋ = 13, a roll of 13 wounds for 13.4 s with a fountain;
    // then set 40's block rolls as well, ⌊8.04⌋ = 8, and 0 calls a second fountain but
    // wounds no more.
    let mut dice = Rolls(vec![13, 0]);
    let wound = open_wound(
        (0.0, true),
        ([Some(10.0), Some(6.0)], 1.34),
        false,
        &mut dice,
    );
    assert!(
        wound
            .seconds
            .is_some_and(|seconds| (seconds - 13.4).abs() < 1e-4)
    );
    assert_eq!(wound.fountains, 2);
    assert!(dice.0.is_empty());
    // A set's roll of 14 above 13 holds not: no fountain.
    assert_eq!(
        open_wound(
            (0.0, true),
            ([Some(10.0), None], 1.34),
            false,
            &mut Rolls(vec![14])
        ),
        Wounding::default()
    );
    // Bleeding already: the rolls drawn, no wound; the items' roll calls no fountain, the
    // set's calls one.
    assert_eq!(
        open_wound(
            (20.0, true),
            ([Some(10.0), None], 1.0),
            true,
            &mut Rolls(vec![0, 0])
        ),
        Wounding {
            seconds: None,
            fountains: 1
        }
    );
    assert!((wound_chance(10.0, 1.0) - 11.0 / 101.0).abs() < 1e-6);
    assert!((wound_chance(6.0, 2.34) - 15.0 / 101.0).abs() < 1e-6);
    assert!((wound_value(47) - 4.0).abs() < f32::EPSILON);
}

#[test]
fn the_gold_pays_a_strike_and_a_hit_drops_a_pile_as_the_originals() {
    struct Rolls(Vec<u32>);
    impl Dice for Rolls {
        fn below(&mut self, n: u32) -> u32 {
            let roll = self.0.remove(0);
            assert!(roll < n, "{roll} below {n}");
            roll
        }
    }
    // 866 at 20: the rolls 0 to 19 of 101 hold. The gold that holds the damage pays its
    // truncation and the damage is 0; less gold pays all of it and the rest is taken.
    assert_eq!(
        gold_for_health(37.8, (20.0, 100), &mut Rolls(vec![19])),
        (0.0, 37)
    );
    assert_eq!(
        gold_for_health(37.8, (20.0, 10), &mut Rolls(vec![0])),
        (stored(27.8), 10)
    );
    assert_eq!(
        gold_for_health(37.8, (20.0, 100), &mut Rolls(vec![20])),
        (37.8, 0)
    );
    // The roll is drawn with no gold too; at no value, none.
    let mut dice = Rolls(vec![3]);
    assert_eq!(gold_for_health(37.8, (20.0, 0), &mut dice), (37.8, 0));
    assert!(dice.0.is_empty());
    assert_eq!(
        gold_for_health(37.8, (0.0, 100), &mut Rolls(Vec::new())),
        (37.8, 0)
    );
    assert!((gold_for_health_cap(Difficulty::Bronze) - 40.0).abs() < f32::EPSILON);
    assert!((gold_for_health_cap(Difficulty::Niobium) - 80.0).abs() < f32::EPSILON);
    // 856 at 10: a roll of 9 holds; the coins 0, 1 make 5133; the pile at most the damage
    // and the health before the hit.
    assert_eq!(
        gold_pile(10.0, 50, 30, &mut Rolls(vec![9, 0, 1])),
        Some((5133, 30))
    );
    assert_eq!(
        gold_pile(10.0, 50, 300, &mut Rolls(vec![0, 1])),
        Some((5132, 50))
    );
    assert_eq!(
        gold_pile(10.0, 50, 300, &mut Rolls(vec![0, 0, 0, 0])),
        Some((5135, 50))
    );
    assert_eq!(gold_pile(10.0, 50, 300, &mut Rolls(vec![10])), None);
    assert_eq!(gold_pile(0.0, 50, 300, &mut Rolls(Vec::new())), None);
}

#[test]
fn a_fills_run_takes_one_level_the_heros_raised_to_its_sectors_lowest_and_jittered() {
    /// Rolls that give the values they hold, in order.
    struct Rolls(Vec<u32>);
    impl Dice for Rolls {
        fn below(&mut self, n: u32) -> u32 {
            let roll = self.0.remove(0);
            assert!(roll < n, "{roll} below {n}");
            roll
        }
    }
    fn fill(values: &SpawnValues, hero: u32, minutes: u32, rolls: &[u32]) -> u32 {
        let mut dice = Rolls(rolls.to_vec());
        let played = Played { minutes, sets: 0 };
        let level = fill_level(values, hero, played, &Rules::default(), &mut dice);
        assert!(dice.0.is_empty(), "rolls left: {:?}", dice.0);
        level
    }
    let values = |lowest, highest| SpawnValues {
        density: 50,
        lowest,
        highest,
    };
    // A hero of level 1 in 48,39 (25 to 38): from 25, by `(r % 4 + r % 4)/2 − 1`, 25 in 7
    // cases of 16, as the original's fills come out (#582).
    let west = values(25, 38);
    assert_eq!(fill(&west, 1, 0, &[0, 1]), 24);
    assert_eq!(fill(&west, 1, 0, &[1, 2]), 25);
    assert_eq!(fill(&west, 1, 0, &[3, 2]), 26);
    assert_eq!(fill(&west, 1, 0, &[3, 3]), 27);
    let at_25 = (0..4)
        .flat_map(|a| (0..4).map(move |b| [a, b]))
        .filter(|rolls| fill(&west, 1, 0, rolls) == 25)
        .count();
    assert_eq!(at_25, 7);
    // The start (1 to 4): 1 or 2 by one roll.
    assert_eq!(fill(&values(1, 4), 1, 0, &[0]), 1);
    assert_eq!(fill(&values(1, 4), 1, 0, &[1]), 2);
    // A hero above the highest keeps its level and its band here: 40 by −2 to 3.
    assert_eq!(fill(&west, 40, 0, &[0, 0]), 38);
    assert_eq!(fill(&west, 40, 0, &[5, 5]), 43);
    // A lowest not below the highest gives the highest.
    assert_eq!(fill(&values(10, 8), 1, 0, &[1, 1]), 8);
    // From 90 by −3 to 6, none from 250; the survival counter as `CreateNPC`'s, at most 300.
    assert_eq!(fill(&values(1, 300), 100, 0, &[9, 9]), 106);
    assert_eq!(fill(&values(1, 300), 290, 0, &[]), 290);
    assert_eq!(fill(&values(1, 300), 290, 121, &[]), 300);
    assert_eq!(fill(&values(1, 100), 50, 121, &[2, 3]), 52);
}

#[test]
fn a_fills_creature_takes_its_runs_level_one_or_two_more_in_a_dungeon_held_at_the_highest() {
    let rules = Rules::default();
    let west = SpawnValues {
        density: 50,
        lowest: 25,
        highest: 38,
    };
    let mut rng = Rng::of(48, 39, 0);
    let wolf = (568, false);
    assert_eq!(
        filled_level(25, false, Some(&west), wolf, &rules, &mut rng),
        25
    );
    // Held at the highest by the level's setter (#562), but a horse.
    assert_eq!(
        filled_level(43, false, Some(&west), wolf, &rules, &mut rng),
        38
    );
    assert_eq!(
        filled_level(43, false, Some(&west), (554, true), &rules, &mut rng),
        43
    );
    // In a dungeon one or two more, a roll each (#570), held there too.
    let dungeon: Vec<u32> = (0..100)
        .map(|_| filled_level(25, true, Some(&west), wolf, &rules, &mut rng))
        .collect();
    assert!(dungeon.contains(&26) && dungeon.contains(&27));
    assert!(dungeon.iter().all(|level| (26..=27).contains(level)));
    assert_eq!(
        filled_level(38, true, Some(&west), wolf, &rules, &mut rng),
        38
    );
}

#[test]
fn a_scripts_creature_takes_the_heros_level_within_its_sectors_at_most_their_highest() {
    /// A roll below 2 that always gives the value it holds.
    struct Roll(u32);
    impl Dice for Roll {
        fn below(&mut self, n: u32) -> u32 {
            assert_eq!(n, 2);
            self.0
        }
    }
    let values = |lowest, highest| SpawnValues {
        density: 50,
        lowest,
        highest,
    };
    // The blacksmith 688, a creature that is no horse.
    fn npc(values: Option<&SpawnValues>, hero: u32, raise: Raise, roll: u32) -> u32 {
        scripted_level(values, hero, raise, 688, &Rules::default(), &mut Roll(roll))
    }
    let start = Raise::Played(Played::default());
    // The blacksmith's plateau of 50,44 (4 to 7) and the trader of 64,41 (29 to 45) for a hero
    // of level 1, read in the original (#530); the start (1 to 4), within its levels.
    let smith = values(4, 7);
    assert_eq!(npc(Some(&smith), 1, start, 1), 4);
    assert_eq!(npc(Some(&values(29, 45)), 1, start, 1), 29);
    assert_eq!(npc(Some(&values(1, 4)), 1, start, 0), 1);
    assert_eq!(npc(Some(&values(1, 4)), 1, start, 1), 2);
    // Above its highest the highest; at it, one more held back at the highest by the
    // level's setter (#562).
    assert_eq!(npc(Some(&smith), 9, start, 1), 7);
    assert_eq!(npc(Some(&smith), 7, start, 1), 7);
    // A sector without its levels holds none and rolls none, and the setter holds its
    // creature at bronze's `LevelKap`, 0 (#2870); one with a lowest of 0 rolls none.
    assert_eq!(npc(None, 3, start, 1), 0);
    assert_eq!(npc(Some(&values(0, 7)), 1, start, 1), 1);
    assert_eq!(npc(Some(&values(0, 7)), 9, start, 1), 7);
    // A horse by an eighth of the hero's riding, without the survival counter, and not held at
    // the sector's highest.
    let horse = |riding| Raise::Horse { riding };
    assert_eq!(npc(Some(&smith), 1, horse(7), 1), 4);
    assert_eq!(npc(Some(&smith), 1, horse(17), 1), 6);
    assert_eq!(npc(Some(&smith), 7, horse(17), 1), 10);
    // The survival counter: no more below 15 minutes, a per cent from 15, five from 121
    // minutes, up to the sector's highest.
    let played = |minutes| Raise::Played(Played { minutes, sets: 0 });
    let high = values(40, 250);
    assert_eq!(npc(Some(&high), 100, played(14), 0), 100);
    assert_eq!(npc(Some(&high), 100, played(15), 0), 101);
    assert_eq!(npc(Some(&high), 50, played(120), 0), 52);
    // 50 × 1.05 + 0.5 by the original's 0.01 of a float lies just below 53.
    assert_eq!(npc(Some(&high), 50, played(121), 0), 52);
    assert_eq!(npc(Some(&high), 60, played(121), 0), 63);
    assert_eq!(npc(Some(&smith), 4, played(100_000), 0), 4);
    assert_eq!(npc(Some(&values(40, 100)), 100, played(121), 0), 100);
}

#[test]
fn the_level_setter_holds_a_creature_at_its_sectors_highest_but_a_horse() {
    let rules = Rules::default();
    let start = SpawnValues {
        density: 50,
        lowest: 1,
        highest: 4,
    };
    assert_eq!(held_level(3, Some(&start), 295, false, &rules), 3);
    assert_eq!(held_level(5, Some(&start), 295, false, &rules), 4);
    // Without a highest, at bronze's `LevelKap` alone, 0, as the original leaves it (#2870).
    assert_eq!(held_level(5, None, 295, false, &rules), 0);
    // The type 701 at 300 wherever it stands; a horse at 250.
    assert_eq!(held_level(280, Some(&start), 701, false, &rules), 280);
    assert_eq!(held_level(400, Some(&start), 701, false, &rules), 300);
    assert_eq!(held_level(30, Some(&start), 554, true, &rules), 30);
    assert_eq!(held_level(300, None, 554, true, &rules), 250);
}

#[test]
fn a_creatures_kills_raise_its_level_past_its_levels_end_as_the_setter_holds_it() {
    // The setter starts a creature at its level's start, so that one of level 13 needs 30,600
    // more for its level 14 (docs/re/fight.md, "A strike's resolution").
    assert_eq!(level_start(1), 0);
    assert_eq!(level_start(2), 300);
    assert_eq!(level_start(13), 113_700);
    assert_eq!(level_end(13) - level_start(13), 30_600);
    let mut points = level_start(13);
    assert_eq!(creature_earns(&mut points, 13, 116), None);
    assert_eq!(points, 113_816);
    assert_eq!(creature_earns(&mut points, 13, 30_484), Some(14));
    // Two levels at once; the top level's end holds the points.
    let mut points = level_start(2);
    assert_eq!(creature_earns(&mut points, 2, 5_600), Some(5));
    let mut points = level_start(216);
    assert_eq!(creature_earns(&mut points, 216, u64::from(u32::MAX)), None);
    assert_eq!(points, level_end(216) - 1);
    // The setter holds the level reached at the sector's highest, a boss's and a champion's
    // `LevelUpBoss` and `LevelUpChamp` above it, a big one's not at all.
    let rules = Rules::default();
    let start = SpawnValues {
        density: 50,
        lowest: 1,
        highest: 4,
    };
    let [boss, champion] = rules.ranks.level_up;
    assert_eq!(Rank::Common.held(5, Some(&start), 295, false, &rules), 4);
    assert_eq!(Rank::Levelled.held(5, Some(&start), 343, false, &rules), 4);
    assert_eq!(Rank::Common.held(400, None, 701, false, &rules), 300);
    assert_eq!(
        Rank::Boss.held(14, Some(&start), 689, false, &rules),
        4 + boss
    );
    assert_eq!(
        Rank::Champion.held(14, Some(&start), 76, false, &rules),
        4 + champion
    );
    assert_eq!(Rank::Boss.held(14, Some(&start), 689, true, &rules), 14);
    assert_eq!(Rank::Boss.held(3, Some(&start), 689, false, &rules), 3);
}

#[test]
fn a_scripts_level_tag_gives_a_boss_or_its_level_within_its_sectors_highest() {
    let rules = Rules::default();
    let values = |lowest, highest| SpawnValues {
        density: 50,
        lowest,
        highest,
    };
    let start = values(1, 4);
    // 1000: a boss of the marker level 1, which then takes the hero's level plus two within
    // its sector's, as a fill's boss.
    assert_eq!(Rank::of_tag(BOSS_TAG), Rank::Boss);
    assert_eq!(
        tagged_level(BOSS_TAG, Some(&start), 577, false, &rules),
        Some(1)
    );
    assert_eq!(
        Rank::Boss.level(1, (1, Played::default()), &start, false, &rules),
        3
    );
    // Any other: that level, with no hero's level, lowest or survival counter in it, at most
    // its sector's highest: the goodie 692 of 60,75 (6 to 10) at 6, the guards of the start
    // script's garrison in 52,39 (1 to 4) of the tag 5 at 4.
    assert_eq!(Rank::of_tag(6), Rank::Common);
    assert_eq!(
        tagged_level(6, Some(&values(6, 10)), 692, false, &rules),
        Some(6)
    );
    assert_eq!(
        tagged_level(1, Some(&values(6, 10)), 692, false, &rules),
        Some(1)
    );
    assert_eq!(tagged_level(5, Some(&start), 295, false, &rules), Some(4));
    // A horse at most 250, wherever it stands; the type 701 at most 300.
    assert_eq!(
        tagged_level(128, Some(&start), 554, true, &rules),
        Some(128)
    );
    assert_eq!(
        tagged_level(300, Some(&start), 554, true, &rules),
        Some(250)
    );
    assert_eq!(
        tagged_level(400, Some(&start), 701, false, &rules),
        Some(300)
    );
    // A sector without levels holds it at bronze's `LevelKap`, 0 (#2870).
    assert_eq!(tagged_level(5, None, 295, false, &rules), Some(0));
    // 0 or none: the rule of the records without one.
    assert_eq!(Rank::of_tag(0), Rank::Common);
    assert_eq!(tagged_level(0, Some(&start), 295, false, &rules), None);
}

#[test]
fn the_effect_53_turns_a_part_of_the_physical_damage_into_fire() {
    // The Daemon's 1098 as the original's driver showed it: 16.84 to 20.84 physical became
    // 14.84 to 17.84 and a fire damage of 2 to 3.
    let mut damage = [[16.84, 20.84], [0.0, 0.0], [0.0, 0.0], [0.0, 0.0]];
    let turns = Effect {
        whole: 1,
        level: 0x100,
        ..Effect::new(effects::TURNS, 0.871)
    };
    turn_damage(&mut damage, &turns);
    assert!((damage[0][0] - 14.84).abs() < 1e-4 && (damage[0][1] - 17.84).abs() < 1e-4);
    assert_eq!(damage[1], [2.0, 3.0]);
    // A kind beyond the four changes nothing.
    let mut same = [[10.0, 20.0]; KINDS];
    turn_damage(
        &mut same,
        &Effect {
            level: 0x500,
            ..turns
        },
    );
    assert_eq!(same, [[10.0, 20.0]; KINDS]);
}

#[test]
fn the_effect_53_of_the_forms_level_10_turns_three_quarters() {
    // The original's fire form at the level 10: 30.7 to 34.7 physical became 7.7 to 8.7 and
    // 23 to 26 fire (#4096).
    let mut damage = [[30.7, 34.7], [0.0, 0.0], [0.0, 0.0], [0.0, 0.0]];
    let turns = Effect {
        whole: 10,
        level: 0x100,
        ..Effect::new(effects::TURNS, 0.871)
    };
    assert!((turned(&turns) - 0.7487).abs() < 1e-4);
    turn_damage(&mut damage, &turns);
    assert_eq!(damage[1], [23.0, 26.0]);
    assert!((damage[0][0] - 7.7).abs() < 1e-4 && (damage[0][1] - 8.7).abs() < 1e-4);
    // The value is held between 0 and 1.
    assert_eq!(
        turned(&Effect {
            value: 1.5,
            ..turns
        }),
        0.0
    );
    assert_eq!(
        turned(&Effect {
            value: -0.5,
            ..turns
        }),
        1.0
    );
}

#[test]
fn a_much_stronger_attacker_knocks_the_hero_down_twice_at_most() {
    // Above by more than 4 and the roll: 10 against 5 with the roll 0, not with 1.
    assert!(knocks_down((10, 5), 0, (100, 100), 0));
    assert!(!knocks_down((10, 5), 1, (100, 100), 0));
    assert!(knocks_down((11, 5), 1, (100, 100), 1));
    // A blow below the health, or a third knock-down, does not.
    assert!(!knocks_down((30, 5), 0, (99, 100), 0));
    assert!(!knocks_down((30, 5), 0, (100, 100), 2));
}

#[test]
fn a_restocked_horse_takes_the_heros_level_within_the_sectors() {
    let rules = Rules::default();
    let values = SpawnValues {
        lowest: 4,
        highest: 8,
        ..SpawnValues::default()
    };
    // Bronze adds nothing: below the lowest, above the highest, within with the roll.
    assert_eq!(rules.restock_level(1, Some(&values), 1), 4);
    assert_eq!(rules.restock_level(30, Some(&values), 1), 8);
    assert_eq!(rules.restock_level(6, Some(&values), 1), 7);
    assert_eq!(rules.restock_level(6, Some(&values), 0), 6);
    // A sector of no levels: the hero's.
    assert_eq!(rules.restock_level(6, None, 1), 6);
}

#[test]
fn a_knocked_down_hero_keeps_a_ninth_of_its_health() {
    assert_eq!(knocked_damage(900), 800);
    assert_eq!(knocked_damage(100), 89);
    // Below 9 it keeps 1, and of 1 it keeps none.
    assert_eq!(knocked_damage(8), 7);
    assert_eq!(knocked_damage(1), 1);
}

#[test]
fn a_carried_hero_counts_its_learnt_skills_in_its_next_levels_points() {
    // The installation's Dwarf: level 29, five skills held, one to learn, nine points.
    let mut dwarf = Experience::carried((1_800_000, 29), (0, 9, 1), 5);
    assert_eq!(
        (dwarf.level, dwarf.skill_points, dwarf.to_learn()),
        (29, 9, 1)
    );
    // Level 30 counts his five slots, the one to learn and the one it opens: four points.
    let mut kept = dwarf;
    assert!(dwarf.add(level_end(29) - 1_800_000, &Rules::default()));
    assert_eq!(
        (
            dwarf.level,
            dwarf.attribute_points,
            dwarf.skill_points,
            dwarf.to_learn()
        ),
        (30, 1, 13, 2)
    );
    // Under the original's table, whose new hero holds two, his five count all the same.
    let original = hero::Hero {
        skills: hero::Skills {
            held: hero::HELD,
            to_learn: 0,
            ..hero::Skills::default()
        },
    };
    assert!(kept.add(
        level_end(29) - 1_800_000,
        &Rules::default().with_hero(&original)
    ));
    assert_eq!(kept.skill_points, dwarf.skill_points);
}

#[test]
fn a_guns_shot_plays_at_its_types_factor_and_no_chain() {
    // Seen: the Dwarf at the attack speed 143 shot the musket 1849 at 1.144, 1.43 · 0.8, and the
    // pistol 1855 at 1.43 (docs/re/fight.md, "The archers", #4357).
    let near = |a: f32, b: f32| (a - b).abs() < 1e-6;
    assert!(near(shot_rate(1.43, 1.3, Some(1849)), 1.144));
    assert!(near(shot_rate(1.43, 1.3, Some(1855)), 1.43));
    for kind in SLOWER_GUNS {
        assert!(near(shot_rate(1.0, 1.3, Some(kind)), SLOWER_GUN), "{kind}");
    }
    assert!(near(shot_rate(1.0, 1.3, Some(SLOW_GUN_TYPE)), 0.9));
    // A gun of no known type takes no chain; a bow takes its chain.
    assert!(near(shot_rate(1.43, 1.3, Some(0)), 1.43));
    assert!(near(shot_rate(1.43, 1.3, None), 1.43 * 1.3));
}

#[test]
fn a_defender_in_its_defending_clip_doubles_its_defence_and_a_hero_more() {
    let combat = Combat {
        attack: 80.0,
        defence: 50.0,
        damage: [[10.0, 20.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        resistance: [3.0, 30.0, 0.0, 10.0],
        damping: [0; KINDS],
        speed: 100.0,
        pace: 100.0,
        multipliers: [1.0; KINDS],
        resistance_factors: [1.0; KINDS],
        spells: [1.0; KINDS],
        cast: CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 80.0,
        defence_base: 50.0,
    };
    // A creature's: D twice, its resistances as they are.
    let creature = combat.defending(false);
    assert_eq!(creature.defence, 100.0);
    assert_eq!(creature.resistance, combat.resistance);
    assert_eq!(creature.attack, combat.attack);
    // A hero's: D eight times, each resistance twice.
    let hero = combat.defending(true);
    assert_eq!(hero.defence, 400.0);
    assert_eq!(hero.resistance, [6.0, 60.0, 0.0, 20.0]);
    assert_eq!(hero.damage, combat.damage);
}

#[test]
fn the_multi_shot_lowers_a_strikes_factor_by_multipfeil_to_its_whole_value() {
    let rules = Rules::default();
    let cubed = rules.multi_shot * rules.multi_shot * rules.multi_shot;
    // A factor of 0 or 1 taken as 1; another lowered with it; 1 for a value of 1 or less.
    assert!((rules.multi_shot_share(0.0, 3) - cubed).abs() < 1e-6);
    assert!((rules.multi_shot_share(1.0, 3) - cubed).abs() < 1e-6);
    assert!((rules.multi_shot_share(0.5, 3) - 0.5 * cubed).abs() < 1e-6);
    assert_eq!(rules.multi_shot_share(0.5, 1), 0.5);
    assert_eq!(rules.multi_shot_share(0.0, 0), 1.0);
}

#[test]
fn a_creature_whose_effect_54_names_a_weapon_takes_that_weapons_strikes_alone() {
    // `0x56C30A`–`0x56C4AE`: quest 9011's priest takes its weapon's strikes and drops the rest.
    assert!(takes_strike(None, []));
    assert!(takes_strike(None, ["17684"]));
    assert!(takes_strike(Some("17684"), ["17684"]));
    assert!(takes_strike(Some("17684"), ["other", "17684"]));
    assert!(!takes_strike(Some("17684"), ["sam3_waffe"]));
    assert!(!takes_strike(Some("17684"), []));
}

#[test]
fn the_balance_scales_the_damage_let_through() {
    let rules = Rules::default();
    let mut attacker = combat(&a_wolf(), 1, Holds::default(), &[], &rules);
    attacker.damage = [[10.0; 2], [0.0; 2], [0.0; 2], [0.0; 2]];
    let mut defender = combat(&a_goblin(), 1, Holds::default(), &[], &rules);
    defender.resistance = [10.0, 0.0, 0.0, 0.0];
    defender.damping = [0; KINDS];
    let through = |balance, sets| {
        let blow = Blow {
            balance,
            kinds: [sets; KINDS],
            ..Blow::default()
        };
        sure_landed(&attacker, &defender, blow, &mut Rng::of(50, 39, 0)).through[0]
    };
    // 10 against 10 lets `10²/20`, 5, through, times each factor: scaled before, the 20 against
    // 40 of `BalanceDmg` 2 and `BalanceRes` 4 would let `20²/60` through.
    assert_eq!(through([1.0, 1.0], 1.0), 5.0);
    assert_eq!(through([2.0, 4.0], 1.0), 40.0);
    assert_eq!(through([2.0, 1.0], 1.0), 10.0);
    // The sets' factor multiplies with them.
    assert_eq!(through([2.0, 4.0], 2.0), 80.0);
}

#[test]
fn the_type_94_strikes_with_half_its_damage_words() {
    // `0x56C386`: 50 times the float 0.01, a hair below a half; any other type keeps its words.
    assert_eq!(words_factor(53), 1.0);
    assert!((words_factor(HALVED_WORDS_TYPE) - 0.5).abs() < 1e-7);
    let rules = Rules::default();
    let mut attacker = combat(&a_wolf(), 1, Holds::default(), &[], &rules);
    attacker.damage = [[20.0; 2], [0.0; 2], [8.0; 2], [0.0; 2]];
    let mut defender = combat(&a_goblin(), 1, Holds::default(), &[], &rules);
    defender.resistance = [10.0, 0.0, 0.0, 0.0];
    defender.damping = [0; KINDS];
    let halved = Blow {
        words: words_factor(HALVED_WORDS_TYPE),
        ..Blow::default()
    };
    let mut rng = Rng::of(50, 39, 0);
    let landed = sure_landed(&attacker, &defender, halved, &mut rng);
    assert_eq!(landed.rolled, [10.0, 0.0, 4.0, 0.0]);
    // 10 against 10: `10²/20`, 5 let through; the magic 4 against none, `x/y` taken as 10,000.
    assert!((landed.through[0] - 5.0).abs() < 1e-4, "{landed:?}");
    assert!(
        (landed.through[2] - 4.0 * 10_000.0 / 10_001.0).abs() < 1e-4,
        "{landed:?}"
    );
    let whole = sure_landed(&attacker, &defender, Blow::default(), &mut rng);
    assert_eq!(whole.rolled, [20.0, 0.0, 8.0, 0.0]);
}

#[test]
fn a_knocked_out_attacker_s_words_take_a_per_cent_by_the_struck_one_s_effect_31() {
    use crate::spawning::Script;
    let of = |whole| Effect {
        whole,
        ..Effect::new(effects::KNOCKOUT, 0.0)
    };
    // `0x56C3F4`: the struck one's first effect 31's whole value, held to 1 to 120; 0 without.
    assert_eq!(knockout_value(None), 0);
    assert_eq!(knockout_value(Some(&of(0))), 1);
    assert_eq!(knockout_value(Some(&of(50))), 50);
    assert_eq!(knockout_value(Some(&of(500))), 120);
    let rules = Rules::default();
    let mut attacker = combat(&a_wolf(), 1, Holds::default(), &[], &rules);
    attacker.damage = [[20.0; 2], [0.0; 2], [8.0; 2], [50.0; 2]];
    let defender = combat(&a_goblin(), 1, Holds::default(), &[], &rules);
    let knocked = |value| Blow {
        knockout: Some(value),
        ..Blow::default()
    };
    // Against none, every word comes to 0.
    let landed = sure_landed(&attacker, &defender, knocked(0), &mut Script::new(vec![]));
    assert_eq!(landed.rolled, [0.0; KINDS]);
    // Against the whole value 10, a roll a word in 5 to 20 per cent.
    let mut rolls = Script::new(vec![0, 15, 3, 15]);
    let landed = sure_landed(&attacker, &defender, knocked(10), &mut rolls);
    let share = |per_cent: f64| per_cent * HUNDREDTH;
    assert_eq!(
        landed.rolled,
        [
            stored(20.0 * share(5.0)),
            0.0,
            stored(8.0 * share(8.0)),
            stored(50.0 * share(20.0)),
        ]
    );
    assert_eq!(rolls.taken(), 4);
}

#[test]
fn the_effect_31_moves_its_whole_value_toward_its_art_at_each_pass() {
    // `0x562E84`: one toward the art, the art one less, 0.005 s left while the whole value is 1
    // or more.
    let mut effect = Effect {
        art: 500,
        ..Effect::new(effects::KNOCKOUT, 0.0)
    };
    assert_eq!(knockout_pass(&mut effect), KNOCKOUT_PASS_SECONDS);
    assert_eq!((effect.whole, effect.art), (1, 499));
    assert_eq!(knockout_pass(&mut effect), KNOCKOUT_PASS_SECONDS);
    assert_eq!((effect.whole, effect.art), (2, 498));
    // Above its art it comes down, and again where it is still above the art so lowered; of no
    // art it stays at 0 and ends.
    effect.whole = 600;
    assert_eq!(knockout_pass(&mut effect), KNOCKOUT_PASS_SECONDS);
    assert_eq!((effect.whole, effect.art), (598, 497));
    let mut none = Effect::new(effects::KNOCKOUT, 0.0);
    assert_eq!(knockout_pass(&mut none), 0.0);
    assert_eq!((none.whole, none.art), (0, 0));
}

#[test]
fn the_effect_31_of_the_art_0_or_1_glows_at_its_one_pass_and_one_of_more_does_not() {
    // `0x562E84`–`0x562F0B`, as the original showed for these arts: the whole value and the art
    // the pass leaves, the seconds it holds, and whether it makes the poison's glow.
    for (art, whole, left, seconds, glows) in [
        (1, 0, 0, KNOCKOUT_PASS_SECONDS, true),
        (500, 1, 499, KNOCKOUT_PASS_SECONDS, false),
        (0, 0, 0, 0.0, true),
        (2, 1, 1, KNOCKOUT_PASS_SECONDS, false),
    ] {
        let mut effect = Effect {
            art,
            ..Effect::new(effects::KNOCKOUT, 0.0)
        };
        assert_eq!(knockout_pass(&mut effect), seconds, "the art {art}");
        assert_eq!((effect.whole, effect.art), (whole, left), "the art {art}");
        assert_eq!(knockout_glows(&effect), glows, "the art {art}");
    }
    // Every multiple of 10 glows, a signed remainder's too; another whole value does not.
    for (whole, glows) in [
        (20, true),
        (-10, true),
        (15, false),
        (1, false),
        (-3, false),
    ] {
        let effect = Effect {
            whole,
            ..Effect::new(effects::KNOCKOUT, 0.0)
        };
        assert_eq!(knockout_glows(&effect), glows, "the whole value {whole}");
    }
}

#[test]
fn a_scald_reaches_within_fifty_and_the_creatures_size_and_cools_by_the_frames() {
    assert!(scalds(99.9, 50.0) && !scalds(100.0, 50.0));
    assert!(scalds(69.9, 20.0) && !scalds(70.0, 20.0));
    assert!((scald_cooled(SCALD_PERIOD, 0.25) - 0.75).abs() < 1e-6);
    assert_eq!(scald_cooled(0.1, 0.25), 0.0);
    assert_eq!(scald_cooled(0.0, 0.25), 0.0);
}

#[test]
fn the_adder_holds_some_ids_alone_renewed_or_refused() {
    // docs/re/arts.md, "The effects": the adder's one-alone cases.
    for id in [TIME, 32, effects::KEPT, 50] {
        assert_eq!(alone(id), Some(Alone::Renewed), "{id}");
    }
    for id in [effects::SPEEDS, 37, 61] {
        assert_eq!(alone(id), Some(Alone::Refused), "{id}");
    }
    assert_eq!(alone(effects::DEFENCE), None);
    // A first 40 of less than a second refused, one of a second taken; any other id taken.
    assert!(refused_first(effects::KEPT, 0.99));
    assert!(!refused_first(effects::KEPT, 1.0));
    assert!(!refused_first(TIME, 0.5));
}

#[test]
fn daemon_battle_form_brakes_movement_pace_after_bounded_and_truncates() {
    // `0x585070` (`0x585181`-`0x5851CD`, #6176): Kampfdaemonbremse scales and truncates the
    // Daemon's bounded pace under Battle Form 1097 (`0x449`) without clamping back up to 100.
    let mut rules = Rules {
        daemon_brake: 0.75,
        ..Rules::default()
    };
    let form = Effect {
        art: u32::from(crate::arts::BATTLE_FORM),
        ..Effect::new(50, 0.0)
    };
    let other_art = Effect {
        art: 1094,
        ..Effect::new(50, 0.0)
    };
    let daemon = Combat {
        pace: 130.0,
        ..combat(&a_wolf(), 1, Holds::default(), &[], &rules)
    };
    // 130 * 0.75 = 97.5 -> trunc 97.0 -> 0.97 (below 100, not clamped back up).
    assert!((daemon.pace_factor_for(9, &[form], &rules) - 0.97).abs() < 1e-6);
    // Non-integer truncation check with brake = 0.5 on odd pace 131: 131 * 0.5 = 65.5 -> 0.65.
    rules.daemon_brake = 0.5;
    let odd = Combat {
        pace: 131.0,
        ..daemon
    };
    assert!((odd.pace_factor_for(9, &[form], &rules) - 0.65).abs() < 1e-6);
    // Without Battle Form 1097, or for another hero class, pace stays unbraked.
    assert!((daemon.pace_factor_for(9, &[], &rules) - 1.30).abs() < 1e-6);
    assert!((daemon.pace_factor_for(9, &[other_art], &rules) - 1.30).abs() < 1e-6);
    assert!((daemon.pace_factor_for(1, &[form], &rules) - 1.30).abs() < 1e-6);
}

#[test]
fn slowing_helpers_match_combat_shortfall_and_armour_bounds() {
    assert!(slows_hands(5));
    assert!(slows_hands(27));
    assert!(!slows_hands(6));
    assert!(!slows_hands(0));

    assert_eq!(shortfall(0, 0, 0), None);
    assert_eq!(shortfall(10, 6, 4), None);
    let q = shortfall(21, 5, 6).expect("21 > 11");
    let expected_q = (20.0_f64 / 30.0_f64).powi(2);
    assert!((q - expected_q).abs() < 1e-12);

    assert_eq!(armour_slowing(21, 0, 5, 6), None);
    assert_eq!(armour_slowing(21, 1000, 5, 6), None);
    assert_eq!(armour_slowing(11, 50, 5, 6), None);
    let low_scale = armour_slowing(21, 1, 5, 6).expect("scale 1 slows");
    let high_scale = armour_slowing(21, 999, 5, 6).expect("scale 999 slows");
    assert!((f64::from(low_scale) - (1.0 - (1.0 - expected_q) * 0.01)).abs() < 1e-6);
    assert!((f64::from(high_scale) - (1.0 - (1.0 - expected_q) * 9.99)).abs() < 1e-5);
}

#[test]
fn leech_reads_all_three_columns_of_leechfactor_row() {
    let balance = Balance {
        variables: vec![BalanceVariable {
            name: "Leechfactor".to_owned(),
            offset: 0,
            value: BalanceValue::F32s(vec![2_000.0, 500.0, 0.5]),
        }],
        ..Balance::default()
    };
    let rules = Rules::of(Some(&balance));
    // At distance 500: factor = 2000 / (500 + 500) = 2.0 >= 0.5 -> taken 100 * 10% = 10 -> 20.0.
    assert!((leech((100, 100), (10.0, 1.0), 500.0, &rules) - 20.0).abs() < 1e-5);
    // At distance 3500: factor = 2000 / (3500 + 500) = 0.5 == least -> kept (`factor < least` is false).
    assert!((leech((100, 100), (10.0, 1.0), 3_500.0, &rules) - 5.0).abs() < 1e-5);
    // At distance 4000: factor = 2000 / 4500 = 0.444 < 0.5 -> clamped to 0.0.
    assert_eq!(leech((100, 100), (10.0, 1.0), 4_000.0, &rules), 0.0);
}
