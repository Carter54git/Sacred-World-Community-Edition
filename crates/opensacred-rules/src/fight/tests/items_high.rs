//! Tests of [`Combat::striking_with`], [`Combat::struck_with`], [`is_marked`] and [`item_effect`] (docs/re/items.md, "The slots against a class of opponents (`0x568D70`)", "The bonus effects that the code reads").

use super::*;

#[test]
fn striking_with_and_struck_with_keep_fractional_at_unity_and_use_pre_multiplier_base() {
    // 1. At combined factor 1.0, fractional A and D are kept without truncation (`0x568D70`).
    let unity = Combat {
        attack: 26.5,
        defence: 28.4,
        attack_base: 26.5,
        defence_base: 28.4,
        damage: [[10.0, 20.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        resistance: [10.0, 0.0, 0.0, 0.0],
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
    };
    let ends_only = AgainstClass {
        ends: [3.96, 0.0, 0.0, 0.0],
        ..AgainstClass::default()
    };
    assert_eq!(unity.striking_with(&ends_only).attack, 26.5);
    assert_eq!(unity.struck_with(&ends_only).defence, 28.4);

    // 2. From `combat_with` with a non-unity factor (1.5 -> truncated A/D), adding +0.5 applies
    //    total factor 2.0 to the exact pre-multiplier base (not truncated / 1.5), and adding -0.5
    //    returns to unity without truncation.
    let base = Base {
        id: 1,
        ..Base::default()
    };
    let mut bonus_item = ItemValues {
        attack: 26.5,
        defence: 28.4,
        ..ItemValues::default()
    };
    bonus_item.bonuses[0] = Bonus {
        condition: 0,
        effect: 809,
        value: 50,
    };
    bonus_item.bonuses[1] = Bonus {
        condition: 0,
        effect: 810,
        value: 50,
    };
    let holds = Holds {
        items: vec![bonus_item],
        ..Holds::default()
    };
    let rules = Rules::default();
    let computed = combat_with(&base, 1, holds, &[], &[], &rules);
    assert!((computed.attack_factor - 1.5).abs() < 1e-6);
    assert!((computed.defence_factor - 1.5).abs() < 1e-6);
    // Pre-multiplier base has fractional part (26.5 + attribute part, 28.4 + attribute part).
    let expected_a_2x = (f64::from(computed.attack_base) * 2.0).trunc();
    let expected_d_2x = (f64::from(computed.defence_base) * 2.0).trunc();
    let plus_half = AgainstClass {
        attack_factor: 0.5,
        defence_factor: 0.5,
        ..AgainstClass::default()
    };
    assert_eq!(
        f64::from(computed.striking_with(&plus_half).attack),
        expected_a_2x
    );
    assert_eq!(
        f64::from(computed.struck_with(&plus_half).defence),
        expected_d_2x
    );
    // Adding -0.5 brings combined factor back to 1.0, returning un-truncated `attack_base`/`defence_base`.
    let minus_half = AgainstClass {
        attack_factor: -0.5,
        defence_factor: -0.5,
        ..AgainstClass::default()
    };
    assert_eq!(
        computed.striking_with(&minus_half).attack,
        computed.attack_base
    );
    assert_eq!(
        computed.struck_with(&minus_half).defence,
        computed.defence_base
    );

    // 3. Base factor 0.0 with positive opponent-class factor still applies to `attack_base`/`defence_base`,
    //    and negative combined factor clamps to 0.0.
    let zero_factor = Combat {
        attack: 0.0,
        defence: 0.0,
        attack_factor: 0.0,
        defence_factor: 0.0,
        ..unity
    };
    assert_eq!(zero_factor.striking_with(&plus_half).attack, 13.0);
    assert_eq!(zero_factor.struck_with(&plus_half).defence, 14.0);
    assert_eq!(zero_factor.striking_with(&minus_half).attack, 0.0);
    assert_eq!(zero_factor.struck_with(&minus_half).defence, 0.0);

    // 4. `disarmed` scales `attack_base` and `defence_base` alongside `attack` and `defence`.
    let stripped = disarmed(unity);
    assert!((stripped.attack_base - 26.5 * 0.2).abs() < 1e-4);
    assert!((stripped.defence_base - 28.4 * 0.333_333_34).abs() < 1e-4);
}

#[test]
fn item_effect_enforces_is_marked_with_bonus_holds() {
    let mut alchemy = ItemValues::default();
    alchemy.bonuses[0] = Bonus {
        condition: 0,
        effect: ALCHEMY,
        value: 20,
    };
    // Unmarked alchemy alone returns 0.0.
    assert!(!is_marked(&[alchemy], 1));
    assert_eq!(item_effect(&[alchemy], 1, ALCHEMY, [0.0; 6], None), 0.0);

    // Opponent-classed marking slot (`condition = 5`, Undead) fails `Bonus::holds`, staying unmarked.
    let mut opp_mark = alchemy;
    opp_mark.bonuses[1] = Bonus {
        condition: 5,
        effect: LUCK,
        value: 10,
    };
    assert!(!is_marked(&[opp_mark], 1));
    assert_eq!(item_effect(&[opp_mark], 1, ALCHEMY, [0.0; 6], None), 0.0);

    // Wrong-class marking slot (`condition = 0x0200`, Gladiator on Seraphim `1`) fails `Bonus::holds`.
    let mut wrong_class = alchemy;
    wrong_class.bonuses[1] = Bonus {
        condition: 0x0200,
        effect: LUCK,
        value: 10,
    };
    assert!(!is_marked(&[wrong_class], 1));
    assert_eq!(item_effect(&[wrong_class], 1, ALCHEMY, [0.0; 6], None), 0.0);

    // Same slot on matching Gladiator (`holder = 2`) marks and returns alchemy value 20.0.
    assert!(is_marked(&[wrong_class], 2));
    assert_eq!(
        item_effect(&[wrong_class], 2, ALCHEMY, [0.0; 6], None),
        20.0
    );
}

#[test]
fn foes_of_animals_clock_rates_sight_bonus_and_concentration_enforce_holder_and_scaling() {
    let mut restricted = ItemValues::default();
    restricted.bonuses[0] = Bonus {
        condition: 0x0300,
        effect: ANIMALS_FOE,
        value: 1,
    };
    restricted.bonuses[1] = Bonus {
        condition: 0x0300,
        effect: DAY_SLOWER | 1 << 16,
        value: 5,
    };
    restricted.bonuses[2] = Bonus {
        condition: 0x0300,
        effect: NIGHT_SLOWER,
        value: 4,
    };
    restricted.bonuses[3] = Bonus {
        condition: 0x0300,
        effect: 853 | 4 << 16,
        value: 10,
    };
    assert!(!foes_of_animals(&[restricted], 2));
    assert!(foes_of_animals(&[restricted], 3));

    let attrs = [80.0, 0.0, 0.0, 120.0, 0.0, 0.0];
    assert_eq!(clock_rates(&[restricted], 2, attrs), [1.0, 1.0]);
    let rates = clock_rates(&[restricted], 3, attrs);
    assert!(
        (rates[0] - 0.6).abs() < 1e-6 && (rates[1] - 0.6).abs() < 1e-6,
        "{rates:?}"
    );

    let worn = crate::set_bonuses::Worn::of((0..3).map(|i| (7200 + i, 29)));
    let holds = Holds {
        items: vec![restricted],
        sets: crate::set_bonuses::stats(&worn, Difficulty::Bronze, false),
        ..Holds::default()
    };
    assert_eq!(sight_bonus(&holds, 2, attrs), 50.0);
    assert!((sight_bonus(&holds, 3, attrs) - 146.0).abs() < f32::EPSILON);

    let base = Base {
        id: 2,
        attributes: [20, 20, 20, 20, 20, 20],
        extras: [30, 0, 0, 0, 0, 0],
        ..Base::default()
    };
    assert_eq!(
        grown_attributes(&base, 2),
        [52.0, 22.0, 22.0, 22.0, 22.0, 22.0]
    );
    let mut conc = ItemValues::default();
    conc.bonuses[0] = Bonus {
        condition: 0,
        effect: CONCENTRATION,
        value: 10,
    };
    conc.bonuses[1] = Bonus {
        condition: 0,
        effect: CONCENTRATION,
        value: -5,
    };
    conc.bonuses[2] = Bonus {
        condition: 0,
        effect: CONCENTRATION,
        value: 200,
    };
    conc.bonuses[3] = Bonus {
        condition: 0,
        effect: CONCENTRATION,
        value: 100,
    };
    conc.bonuses[4] = Bonus {
        condition: 0x0300,
        effect: CONCENTRATION,
        value: 7,
    };
    let conc_holds = Holds {
        items: vec![conc],
        ..Holds::default()
    };
    assert_eq!(concentration(&base, 2, &conc_holds), vec![10, 200, 100]);
    let holder3 = Base { id: 3, ..base };
    assert_eq!(
        concentration(&holder3, 2, &conc_holds),
        vec![10, 200, 100, 7]
    );
}

#[test]
fn open_wounds_sums_raw_857_without_scaling_condition_or_marks() {
    // Item 1779-style 857 slot: attribute byte 1 (`a0`), wrong holder (`0x0200`) and opponent
    // class (`0x09`) so `is_marked` is false, yet raw `open_wounds` still sums `+10.0`.
    let mut item_1779 = ItemValues::default();
    item_1779.bonuses[0] = Bonus {
        condition: 0x0209,
        effect: OPEN_WOUNDS | 1 << 16,
        value: 10,
    };
    assert!(!is_marked(&[item_1779], 1));
    assert_eq!(open_wounds(&[item_1779]), 10.0);

    // Additional 857 slot adds raw value while non-857 slots (`LUCK`) are ignored.
    let mut second = ItemValues::default();
    second.bonuses[0] = Bonus {
        condition: 0,
        effect: OPEN_WOUNDS,
        value: 5,
    };
    second.bonuses[1] = Bonus {
        condition: 0,
        effect: LUCK,
        value: 99,
    };
    assert_eq!(open_wounds(&[item_1779, second]), 15.0);
}

#[test]
fn rules_read_min_level_factor_and_longevity_combat_factor_from_balance() {
    use opensacred_data::tables::{Balance, BalanceValue, BalanceVariable};

    let default_rules = Rules::default();
    assert_eq!(default_rules.min_level_factor(), 0.8);
    assert_eq!(default_rules.longevity_combat(), 0.5);

    let mut balance = Balance::default();
    balance.variables.push(BalanceVariable {
        name: "MinLevelFactor".into(),
        offset: 0,
        value: BalanceValue::F32(0.5),
    });
    balance.variables.push(BalanceVariable {
        name: "LongivityCombatFactor".into(),
        offset: 0,
        value: BalanceValue::F32(1.0),
    });
    let custom = Rules::of(Some(&balance));
    assert_eq!(custom.min_level_factor(), 0.5);
    assert_eq!(custom.longevity_combat(), 1.0);

    // Non-positive `MinLevelFactor` keeps default `0.8`.
    for bad in [0.0_f32, -0.5] {
        let mut b = Balance::default();
        b.variables.push(BalanceVariable {
            name: "MinLevelFactor".into(),
            offset: 0,
            value: BalanceValue::F32(bad),
        });
        assert_eq!(Rules::of(Some(&b)).min_level_factor(), 0.8);
    }

    assert!((survival_share(121, 10.0, default_rules.longevity_combat()) - 35.0).abs() < 1e-9);
    assert!((survival_raise(121, 10.0, default_rules.longevity_combat()) - 1.35).abs() < 1e-9);
    assert!((survival_share(121, 10.0, custom.longevity_combat()) - 60.0).abs() < 1e-9);
    assert!((survival_raise(121, 10.0, custom.longevity_combat()) - 1.60).abs() < 1e-9);
}

#[test]
fn combat_with_truncates_attack_speed_811_per_bonus_slot() {
    let rules = Rules::default();
    let base = Base {
        id: 1,                           // base attack speed 140
        attributes: [20, 0, 0, 0, 0, 0], // a0 = 20 at level 1
        ..Base::default()
    };

    // Two attribute-scaled 811 slots giving +1.6 each (`value = 8`, `a0 = 20` -> `8 * 20 / 100 = 1.6`):
    // per-slot truncation gives `(140 + 1.6).trunc() = 141`, then `(141 + 1.6).trunc() = 142` (not 143).
    let mut pos_item = ItemValues::default();
    pos_item.bonuses[0] = Bonus {
        condition: 0,
        effect: 811 | (1 << 16),
        value: 8,
    };
    pos_item.bonuses[1] = Bonus {
        condition: 0,
        effect: 811 | (1 << 16),
        value: 8,
    };
    let pos_holds = Holds {
        items: vec![pos_item],
        ..Default::default()
    };
    assert_eq!(
        combat_with(&base, 1, pos_holds, &[], &[], &rules).speed,
        142.0
    );

    // Two `-1.4` slots (`value = -7`, `a0 = 20` -> `-1.4`):
    // `(140 - 1.4).trunc() = 138`, then `(138 - 1.4).trunc() = 136` (not 137 or 138).
    let mut neg_item = ItemValues::default();
    neg_item.bonuses[0] = Bonus {
        condition: 0,
        effect: 811 | (1 << 16),
        value: -7,
    };
    neg_item.bonuses[1] = Bonus {
        condition: 0,
        effect: 811 | (1 << 16),
        value: -7,
    };
    let neg_holds = Holds {
        items: vec![neg_item],
        ..Default::default()
    };
    assert_eq!(
        combat_with(&base, 1, neg_holds, &[], &[], &rules).speed,
        136.0
    );

    // `Special::RangedCurves` raises `attack` and `speed` only when `holds.ranged` is true.
    let mut ranged_sets = crate::set_bonuses::Stats::default();
    ranged_sets
        .specials
        .push(crate::set_bonuses::Special::RangedCurves);
    let melee_rc = combat_with(
        &base,
        30,
        Holds {
            ranged: false,
            sets: ranged_sets.clone(),
            ..Default::default()
        },
        &[],
        &[],
        &rules,
    );
    let ranged_rc = combat_with(
        &base,
        30,
        Holds {
            ranged: true,
            sets: ranged_sets,
            ..Default::default()
        },
        &[],
        &[],
        &rules,
    );
    assert_eq!(melee_rc.speed, 140.0);
    assert_eq!(ranged_rc.speed, 140.0 + ranged_curves(&rules, 30).1);
    assert!(ranged_rc.attack > melee_rc.attack);

    // `effects::SLOWS` subtracts `whole` from `speed`, `pace`, and `cast`.
    let base_c = combat_with(&base, 1, Holds::default(), &[], &[], &rules);
    let slow = Effect {
        id: effects::SLOWS,
        whole: 10,
        value: 0.0,
        art: 0,
        level: 0,
    };
    let slowed = combat_with(&base, 1, Holds::default(), &[], &[slow], &rules);
    assert_eq!(slowed.speed, base_c.speed - 10.0);
    assert_eq!(slowed.pace, base_c.pace - 10.0);
    assert_eq!(slowed.cast, base_c.cast - 10.0);
}

#[test]
fn against_class_applies_creature_pak_opponent_class_bonuses() {
    let attrs = [10.0, 20.0, 30.0, 40.0, 50.0, 60.0];
    let level = 70_u32;
    let one_hundredth = f64::from(0.01_f32);
    let ten_thousandth = f64::from(0.0001_f32);
    let base_with = |slots: &[(u8, u8, u8, u8)]| -> Base {
        let mut base = Base::default();
        for (i, &(class, kind, target, val)) in slots.iter().enumerate() {
            base.bonus_class[i] = class;
            base.bonus[i] = [kind, target];
            base.bonus_value[i] = val;
        }
        base
    };

    let pct = |v: f64| -> f32 { stored(v * one_hundredth) };
    let seeded = AgainstClass {
        multipliers: [0.5; 4],
        resistance_factors: [0.5; 4],
        ..AgainstClass::default()
    };
    // 1. Strict `bonus_class` equality (`0` is NOT a wildcard) and `(0, 0)` / kinds `1..=7` no-op.
    let strict = base_with(&[(0, 0, 1, 50), (5, 0, 2, 25), (5, 0, 0, 99), (5, 1, 1, 80)]);
    let vs_0 = seeded.with_creature_bonuses(&strict, (attrs, level, false), 0);
    assert_eq!(vs_0.multipliers, [0.5 + pct(50.0), 0.5, 0.5, 0.5]);
    let vs_5 = seeded.with_creature_bonuses(&strict, (attrs, level, false), 5);
    assert_eq!(vs_5.multipliers, [0.5, 0.5 + pct(25.0), 0.5, 0.5]);
    let vs_1 = seeded.with_creature_bonuses(&strict, (attrs, level, false), 1);
    assert_eq!(vs_1, seeded);

    // 2. Kind 0: targets 1..=4 add multipliers, 5..=8 add resistances, 9..=12 sub multipliers,
    // 13..=16 sub resistances; target 17 ignored.
    let k0_add = base_with(&[
        (2, 0, 1, 10),
        (2, 0, 4, 40),
        (2, 0, 5, 50),
        (2, 0, 8, 80),
        (2, 0, 17, 90),
    ]);
    let r_add = seeded.with_creature_bonuses(&k0_add, (attrs, level, false), 2);
    assert_eq!(
        r_add.multipliers,
        [0.5 + pct(10.0), 0.5, 0.5, 0.5 + pct(40.0)]
    );
    assert_eq!(
        r_add.resistance_factors,
        [0.5 + pct(50.0), 0.5, 0.5, 0.5 + pct(80.0)]
    );

    let k0_sub = base_with(&[
        (2, 0, 9, 15),
        (2, 0, 12, 35),
        (2, 0, 13, 25),
        (2, 0, 16, 45),
    ]);
    let r_sub = seeded.with_creature_bonuses(&k0_sub, (attrs, level, true), 2);
    assert_eq!(
        r_sub.multipliers,
        [0.5 - pct(15.0), 0.5, 0.5, 0.5 - pct(35.0)]
    );
    assert_eq!(
        r_sub.resistance_factors,
        [0.5 - pct(25.0), 0.5, 0.5, 0.5 - pct(45.0)]
    );

    // 3. Kinds 8..=14 (`!ranged` only): exact stat order [a0, a1, a3, a4, a2, a5, level] on
    // targets 1..=4 (multipliers) and 5..=8 (resistances); target 9 ignored; ranged ignored.
    let expected_stats = [10.0, 20.0, 40.0, 50.0, 30.0, 60.0, 70.0];
    for (offset, &stat_val) in expected_stats.iter().enumerate() {
        let kind = 8 + u8::try_from(offset).unwrap();
        let target_dmg = u8::try_from(offset % 4 + 1).unwrap();
        let target_res = u8::try_from(offset % 4 + 5).unwrap();
        let b = base_with(&[
            (3, kind, target_dmg, 20),
            (3, kind, target_res, 30),
            (3, kind, 9, 50),
        ]);
        let melee = seeded.with_creature_bonuses(&b, (attrs, level, false), 3);
        let ranged = seeded.with_creature_bonuses(&b, (attrs, level, true), 3);
        assert_eq!(ranged, seeded, "kind={kind}");
        let exp_dmg = stored(0.5 + 20.0 * stat_val * ten_thousandth);
        let exp_res = stored(0.5 + 30.0 * stat_val * ten_thousandth);
        assert!(
            (melee.multipliers[usize::from(target_dmg - 1)] - exp_dmg).abs() < 1e-6,
            "kind={kind} melee={:?} exp={exp_dmg}",
            melee.multipliers
        );
        assert!(
            (melee.resistance_factors[usize::from(target_res - 5)] - exp_res).abs() < 1e-6,
            "kind={kind} melee={:?} exp={exp_res}",
            melee.resistance_factors
        );
    }

    // 4. Kind 15 (`ranged` only): ignores target, adds val * 0.01 to all 4 multipliers only.
    let k15 = base_with(&[(4, 15, 0, 35)]);
    assert_eq!(
        seeded.with_creature_bonuses(&k15, (attrs, level, false), 4),
        seeded
    );
    let r15 = seeded.with_creature_bonuses(&k15, (attrs, level, true), 4);
    let exp_15 = stored(0.5 + 35.0 * one_hundredth);
    assert_eq!(r15.multipliers, [exp_15; 4]);
    assert_eq!(r15.resistance_factors, [0.5; 4]);

    // 5. Kinds 16..=22 (`ranged` only): exact stat order on targets 1..=4 only; target 5 and 0
    // ignored; melee ignored.
    for (offset, &stat_val) in expected_stats.iter().enumerate() {
        let kind = 16 + u8::try_from(offset).unwrap();
        let target_dmg = u8::try_from(offset % 4 + 1).unwrap();
        let b = base_with(&[
            (6, kind, target_dmg, 25),
            (6, kind, 5, 40),
            (6, kind, 0, 40),
        ]);
        assert_eq!(
            seeded.with_creature_bonuses(&b, (attrs, level, false), 6),
            seeded,
            "kind={kind}"
        );
        let ranged = seeded.with_creature_bonuses(&b, (attrs, level, true), 6);
        let exp_dmg = stored(0.5 + 25.0 * stat_val * ten_thousandth);
        assert!(
            (ranged.multipliers[usize::from(target_dmg - 1)] - exp_dmg).abs() < 1e-6,
            "kind={kind} ranged={:?} exp={exp_dmg}",
            ranged.multipliers
        );
        assert_eq!(ranged.resistance_factors, [0.5; 4]);
    }
}
