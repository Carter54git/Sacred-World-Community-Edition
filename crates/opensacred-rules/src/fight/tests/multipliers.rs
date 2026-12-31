//! Tests of the fight's four arrays of multipliers and the factors of `A` and `D` (docs/re/fight.md, "The multipliers' arithmetic").

use super::*;

#[test]
fn the_items_attributes_count_once_in_the_multipliers_attributes_parts() {
    let rules = Rules::default();
    let wolf = a_wolf();
    let with = |bonus: Option<(u32, i16)>| {
        let mut item = ItemValues::default();
        if let Some((effect, value)) = bonus {
            item.bonuses[0] = Bonus {
                condition: 0,
                effect,
                value,
            };
        }
        let holds = Holds {
            items: vec![item],
            ..Holds::default()
        };
        combat_with(&wolf, 10, holds, &[], &[], &rules)
    };
    let plain = with(None);
    // An item's endurance of 6 (817): every resistance's factor by 6 over its divisor, and the
    // poison's damage by 6 over its own.
    let enduring = with(Some((817, 6)));
    for kind in 0..KINDS {
        let raised = enduring.resistance_factors[kind] - plain.resistance_factors[kind];
        assert!((raised - 6.0 / rules.resistance_divisors[kind]).abs() < 1e-5);
    }
    let poison = enduring.multipliers[3] - plain.multipliers[3];
    assert!((poison - 6.0 / rules.damage_divisors[3]).abs() < 1e-5);
    assert!((enduring.multipliers[0] - plain.multipliers[0]).abs() < 1e-6);
}

#[test]
fn a_visions_mark_raises_its_magic_multiplier_and_turns_its_resistances_factors() {
    // `0x57B68D`–`0x57B6DE` (#4550): `P_2` half a unit more, the factors of the physical, the
    // fire and the poison doubled and the magic one halved, before the resistance skill's part.
    let rules = Rules::default();
    let wolf = a_wolf();
    let vision = Base {
        vision: true,
        ..wolf
    };
    let values = |base: &Base, skills: &[(u8, u32)]| {
        combat_with(base, 10, Holds::default(), skills, &[], &rules)
    };
    let (plain, seen) = (values(&wolf, &[]), values(&vision, &[]));
    let close = |a: f32, b: f32| (a - b).abs() < 1e-5;
    assert!(close(seen.multipliers[2], plain.multipliers[2] + 0.5));
    for kind in [0, 1, 3] {
        assert!(close(seen.multipliers[kind], plain.multipliers[kind]));
    }
    let times = [2.0, 2.0, 0.5, 2.0];
    for kind in 0..KINDS {
        let factor = plain.resistance_factors[kind] * times[kind];
        assert!(close(seen.resistance_factors[kind], factor), "{kind}");
    }
    // The resistance skill's part after it, not turned.
    let skilled = [(11, 10)];
    let (plain_skilled, seen_skilled) = (values(&wolf, &skilled), values(&vision, &skilled));
    for kind in 0..KINDS {
        let part = plain_skilled.resistance_factors[kind] - plain.resistance_factors[kind];
        assert!(part > 0.0);
        let factor = plain.resistance_factors[kind] * times[kind] + part;
        assert!(
            close(seen_skilled.resistance_factors[kind], factor),
            "{kind}"
        );
    }
}

#[test]
fn the_multiplier_bonuses_of_the_bits_14_and_15_go_to_the_weapon_and_the_resistances() {
    // The bonuses 805 to 808 by the first of the condition's bits 15, 14 and 13 that they
    // hold (`0x57A683`): the resistance's factor, the weapon's multiplier, the spells'.
    let mage = Base {
        id: 3,
        attributes: [16, 15, 20, 14, 30, 10],
        ..Base::default()
    };
    let staff = |bonuses: &[(u16, u32, i16)]| {
        let mut staff = ItemValues {
            damage: [[0.0; 2], [0.0; 2], [14.0, 16.0], [0.0; 2]],
            ..ItemValues::default()
        };
        for (slot, &(condition, effect, value)) in staff.bonuses.iter_mut().zip(bonuses) {
            *slot = Bonus {
                condition,
                effect,
                value,
            };
        }
        Holds {
            weapon: true,
            items: vec![staff],
            ..Holds::default()
        }
    };
    let rules = Rules::default();
    let plain = combat(&mage, 1, staff(&[]), &[], &rules);
    let held = combat(
        &mage,
        1,
        staff(&[(0x4000, 805, 20), (0x8000, 807, 30), (0xC000, 808, 10)]),
        &[],
        &rules,
    );
    let close = |a: f32, b: f32| (a - b).abs() < 1e-5;
    assert!(close(held.multipliers[0], plain.multipliers[0] + 0.2));
    assert!(close(
        held.resistance_factors[2],
        plain.resistance_factors[2] + 0.3
    ));
    // The bit 15 before the bit 14.
    assert!(close(
        held.resistance_factors[3],
        plain.resistance_factors[3] + 0.1
    ));
    assert!(close(held.multipliers[3], plain.multipliers[3]));
    // The spells take none of them.
    assert_eq!(held.spells, plain.spells);
}

#[test]
fn the_effects_847_and_860_raise_every_kinds_resistance_factor_and_damage_multiplier() {
    // `0x57AAF7` and `0x57AC29`: a hundredth of each slot's value to all four kinds.
    let mage = Base {
        id: 3,
        attributes: [16, 15, 20, 14, 30, 10],
        ..Base::default()
    };
    let ring = |bonuses: &[(u32, i16)]| {
        let mut ring = ItemValues::default();
        for (slot, &(effect, value)) in ring.bonuses.iter_mut().zip(bonuses) {
            *slot = Bonus {
                condition: 0,
                effect,
                value,
            };
        }
        Holds {
            items: vec![ring],
            ..Holds::default()
        }
    };
    let rules = Rules::default();
    let plain = combat(&mage, 1, ring(&[]), &[], &rules);
    let resisting = combat(&mage, 1, ring(&[(RESISTANCES, 20)]), &[], &rules);
    let damaging = combat(&mage, 1, ring(&[(DAMAGES, 20), (DAMAGES, 5)]), &[], &rules);
    let close = |a: f32, b: f32| (a - b).abs() < 1e-5;
    for k in 0..KINDS {
        assert!(close(
            resisting.resistance_factors[k],
            plain.resistance_factors[k] + 0.2
        ));
        assert!(close(resisting.multipliers[k], plain.multipliers[k]));
        assert!(close(damaging.multipliers[k], plain.multipliers[k] + 0.25));
        assert!(close(
            damaging.resistance_factors[k],
            plain.resistance_factors[k]
        ));
        assert!(close(damaging.spells[k], plain.spells[k] + 0.25));
    }
}

#[test]
fn a_creature_keeps_the_multipliers_that_scale_its_damage() {
    // A wolf of level 1 armed: `F` 29.87, each kind's 1 plus `F` times its base attributes'
    // tenth over its divisor, `b0` 8, `b0 + b2` 26, `b4` 0 and `b1 + b5` 11.
    let sword = ItemValues {
        damage: [[10.0; 2], [0.0; 2], [4.0; 2], [0.0; 2]],
        ..ItemValues::default()
    };
    let holds = Holds {
        weapon: true,
        items: vec![sword],
        ..Holds::default()
    };
    let armed = combat(&a_wolf(), 1, holds, &[], &Rules::default());
    let close = |a: f32, b: f32| (a - b).abs() < 1e-4;
    let multipliers = [1.108_63, 1.176_53, 1.0, 1.074_68];
    assert!(
        armed
            .multipliers
            .iter()
            .zip(multipliers)
            .all(|(&a, b)| close(a, b)),
        "{:?}",
        armed.multipliers
    );
    assert!(close(armed.damage[0][1], 10.0 * armed.multipliers[0]));
    assert!(close(armed.damage[2][0], 4.0));
}

#[test]
fn a_and_d_take_their_multipliers_as_the_originals_world_at_53_bits() {
    let rules = Rules::default();
    let curves = &rules.curves;
    // The multipliers as the original's driver read them exactly (#589): the skill 8 at
    // level 10 gives 1.43 (1.4299999475) and 1.7767797, where single precision gives
    // 1.4300001 and 1.7767799; at level 8 1.3598245 and 1.6507018; the skills 9, then 8, at
    // level 26 `D`'s 4.2599998, single precision 4.26.
    let times = |triples: &[[f32; 3]], at: u32| {
        triples
            .iter()
            .fold(1.0, |times, &triple| raised(times, curve(triple, at)))
    };
    for (triples, at, expected) in [
        (&[curves.attack][..], 10, 1.43_f32),
        (&[curves.defence][..], 10, 1.776_779_7),
        (&[curves.attack][..], 8, 1.359_824_5),
        (&[curves.defence][..], 8, 1.650_701_8),
        (&[curves.attack][..], 26, 1.856_666_6),
        (&[curves.parry, curves.defence][..], 26, 4.259_999_8),
    ] {
        assert_eq!(times(triples, at).to_bits(), expected.to_bits(), "{at}");
    }
    // And so `A` and `D`, the products truncated as they are (#593): the type 200 at level
    // 31 (its skills 2, 11 and 8 at level 10) `A` 100 times 1.43, 142, not 143, and `D` 177;
    // the type 51 at level 78 (11, 2, 9 and 8 at 26) `A` 239 times 1.8566666, 443, and `D`
    // 200 times 4.2599998, 851, not 852; the goblin 76 at level 25 84 and 114.
    let base = |id: u32, attributes: [u8; 6], skills: [u8; 4]| Base {
        id,
        attributes,
        skills: slots([skills[0], skills[1], skills[2], skills[3], 0, 0, 0, 0]),
        ..Base::default()
    };
    for (base, level, attack, defence) in [
        (
            base(200, [25, 20, 25, 16, 10, 15], [2, 11, 8, 24]),
            31,
            142.0,
            177.0,
        ),
        (
            base(51, [35, 25, 20, 43, 10, 12], [11, 2, 9, 8]),
            78,
            443.0,
            851.0,
        ),
        (
            base(76, [15, 20, 22, 12, 0, 4], [8, 2, 0, 0]),
            25,
            84.0,
            114.0,
        ),
    ] {
        let values = combat(
            &base,
            level,
            Holds::default(),
            &skills(&base, level, false),
            &rules,
        );
        assert_eq!(
            (values.attack, values.defence),
            (attack, defence),
            "{}",
            base.id
        );
    }
}

#[test]
fn agility_raises_both_multipliers_and_concentration_every_weapon_art() {
    let rules = Rules::default();
    let dwarf = Base {
        id: 8,
        attributes: [26, 18, 25, 24, 0, 8],
        ..Base::default()
    };
    let bonus = |effect: u32, value: i16| Bonus {
        condition: 0,
        effect,
        value,
    };
    let holding = |bonuses: &[(u32, i16)]| {
        let mut item = ItemValues::default();
        for (slot, &(effect, value)) in bonuses.iter().enumerate() {
            item.bonuses[slot] = bonus(effect, value);
        }
        Holds {
            items: vec![item],
            ..Holds::default()
        }
    };
    // The Dwarf's ring of 848 at 6 (#2370): a hundredth of it to `A`'s and `D`'s
    // multipliers each, as 809 and 810 at 6 together give it.
    let agile = holding(&[(AGILITY, 6)]);
    let pair = holding(&[(809, 6), (810, 6)]);
    let values = |holds: &Holds| {
        let skills = hero_skills(&dwarf, 29, holds);
        let c = combat(&dwarf, 29, holds.clone(), &skills, &rules);
        (c.attack, c.defence)
    };
    assert_eq!(values(&agile), values(&pair));
    assert!(values(&agile).0 > values(&Holds::default()).0);
    // His helmet's 845 at 1: every weapon art's bonus, which no other effect gives.
    let focused = holding(&[(CONCENTRATION, 1), (AGILITY, 6)]);
    assert_eq!(concentration(&dwarf, 29, &focused), vec![1]);
    assert!(concentration(&dwarf, 29, &agile).is_empty());
}

#[test]
fn the_daemons_forms_raise_a_second_multiplier_by_their_level() {
    let rules = Rules::default();
    // The form's resistance, the one effect keyed by it, its whole value its level.
    let form = |art, id, whole| Effect {
        whole,
        art,
        ..Effect::new(id, 210.0)
    };
    // The fire form raises the fire's, the poison form the poison's, the energy form the
    // magic's, by `DaemonDamageBonus` (2) times 0.01 times the level.
    let rise = |art, id, whole| form_rise(&form(art, id, whole), &rules);
    assert_eq!(rise(1098, 8, 10).map(|(kind, _)| kind), Some(1));
    assert_eq!(rise(1099, 10, 10).map(|(kind, _)| kind), Some(3));
    assert_eq!(rise(1100, 9, 10).map(|(kind, _)| kind), Some(2));
    let by = |art, id, whole| rise(art, id, whole).map_or(0.0, |(_, by)| by);
    assert!((by(1100, 9, 10) - 0.2).abs() < 1e-6);
    assert!((by(1098, 8, 1) - 0.02).abs() < 1e-6);
    // Another form's resistance, another kind's, or another effect of the form raises none.
    assert_eq!(rise(1097, 7, 10), None);
    assert_eq!(rise(1101, 8, 10), None);
    assert_eq!(rise(1098, 9, 10), None);
    let turns = Effect {
        whole: 10,
        art: crate::arts::DAEMON_FORM,
        level: 0x200,
        ..Effect::new(effects::TURNS, 0.871)
    };
    assert_eq!(form_rise(&turns, &rules), None);
    // In the recompute the energy form of the level 10 raises the magic's multiplier by 0.2,
    // as #4096's measures in the original, and no other; a resistance not the form's, none.
    let wolf = a_wolf();
    let with = |effects: &[Effect]| combat_with(&wolf, 10, Holds::default(), &[], effects, &rules);
    let plain = with(&[turns, form(0, 9, 10)]);
    let energy = with(&[turns, form(1100, 9, 10)]);
    assert!((energy.multipliers[2] - plain.multipliers[2] - 0.2).abs() < 1e-5);
    assert!((energy.multipliers[3] - plain.multipliers[3]).abs() < 1e-6);
    assert!((energy.multipliers[1] - plain.multipliers[1]).abs() < 1e-6);
    // The fire form raises the fire's, where the original's raises the poison's.
    let fire = with(&[turns, form(1098, 8, 10), form(0, 9, 10)]);
    let resisting = with(&[turns, form(0, 8, 10), form(0, 9, 10)]);
    assert!((fire.multipliers[1] - resisting.multipliers[1] - 0.2).abs() < 1e-5);
    assert!((fire.multipliers[3] - resisting.multipliers[3]).abs() < 1e-6);
}

#[test]
fn the_multipliers_are_the_originals_four_arrays_built_step_by_step() {
    // docs/re/fight.md, "The multipliers' arithmetic": a Seraphim of level 10 with spent points,
    // an item of a slot to each array, one of a bonus to each attribute, and the skills 2, 11
    // and 14.
    let rules = Rules::default();
    let seraphim = Base {
        id: 1,
        attributes: [20, 15, 15, 15, 15, 20],
        extras: [2, 1, 4, 0, 3, 5],
        ..Base::default()
    };
    let item = |slots: &[(u32, u16, i16)]| {
        let mut item = ItemValues::default();
        for (slot, &(effect, condition, value)) in slots.iter().enumerate() {
            item.bonuses[slot] = Bonus {
                condition,
                effect,
                value,
            };
        }
        item
    };
    let arrays = item(&[
        (805, 0, 12),
        (806, 0x4000, 7),
        (807, 0x2000, 9),
        (808, 0x8000, 11),
    ]);
    // 815 to 820 to `a0`, `a2`, `a1`, `a3`, `a4` and `a5`.
    let attributes = item(&[
        (815, 0, 3),
        (816, 0, 4),
        (817, 0, 2),
        (819, 0, 6),
        (820, 0, 7),
    ]);
    let holds = Holds {
        items: vec![arrays, attributes],
        ..Holds::default()
    };
    let skills = [(2, 5), (11, 4), (14, 6)];
    let values = combat(&seraphim, 10, holds.clone(), &skills, &rules);
    // The steps, each on the unit at 53 bits and stored as a float.
    let off = f64::from(rules.stat_offset);
    let f = (156.0 - off) * 10.0 * f64::from(1.0_f32 / 156.0) + off + 9.0;
    let t = f64::from(0.1_f32);
    let b = [20.0, 15.0, 15.0, 15.0, 15.0, 20.0];
    let e = [2.0, 1.0, 4.0, 0.0, 3.0, 5.0];
    let g = [3.0, 2.0, 4.0, 0.0, 6.0, 7.0];
    let by = rules.damage_divisors.map(f64::from);
    let p = [raised(0.0, 12.0) + 1.0, 1.0, 1.0, 1.0];
    let mut w = [0.0, raised(0.0, 7.0), 0.0, 0.0];
    w[0] = stored(f64::from(w[0]) + (b[0] * f * t + e[0]) / by[0]);
    let fire = f64::from(w[1]) + ((b[0] + b[2]) * f * t + 2.0 * (e[0] + e[2])) / by[1];
    let magic = (b[4] * f * t + e[4]) / by[2];
    w[2] = stored(magic);
    w[3] = stored(((b[1] + b[5]) * f * t + 2.0 * (e[1] + e[5])) / by[3]);
    w[0] = stored(f64::from(w[0]) + g[0] / by[0]);
    w[2] = stored(f64::from(w[2]) + g[4] / by[2]);
    w[3] = stored(f64::from(w[3]) + (g[1] + g[5]) / by[3]);
    w[1] = stored(fire + (g[0] + g[2]) / by[1]);
    let w = w.map(|times| raised(times, curve(rules.curves.damage, 5)));
    // The spells' magic part without `g4`.
    let s = [0.0, 0.0, raised(0.0, 9.0), 0.0].map(|times| {
        raised(
            stored(f64::from(times) + magic),
            curve(rules.curves.magic, 6),
        )
    });
    let resisting = b[1] * f * t + g[1] + e[1];
    let r: [f32; KINDS] = std::array::from_fn(|k| {
        let items = if k == 3 { raised(0.0, 11.0) } else { 0.0 };
        let factor =
            stored(resisting / f64::from(rules.resistance_divisors[k]) + f64::from(items) + 1.0);
        raised(factor, curve(rules.curves.resistances[k], 4))
    });
    let sums = |second: [f32; KINDS]| std::array::from_fn(|k| p[k] + second[k]);
    assert_eq!(values.multipliers, sums(w));
    assert_eq!(values.spells, sums(s));
    assert_eq!(values.resistance_factors, r);
    // A set's attribute raises the attribute and no multiplier: `g` is the items' alone.
    let mut with_set = holds;
    with_set.sets.attributes[0] = 5.0;
    let set = combat(&seraphim, 10, with_set, &skills, &rules);
    assert_eq!(set.attributes[0], values.attributes[0] + 5.0);
    assert_eq!(set.multipliers, values.multipliers);
    assert_eq!(set.resistance_factors, values.resistance_factors);
}

#[test]
fn the_balance_leaves_the_values_to_the_strike() {
    let seraphim = Base {
        id: 1,
        attributes: [20, 15, 15, 15, 15, 20],
        ..Base::default()
    };
    let plain = combat(&seraphim, 10, Holds::default(), &[], &Rules::default());
    let rules = Rules {
        balance: [2.0, 0.5],
        ..Rules::default()
    };
    let balanced = combat(&seraphim, 10, Holds::default(), &[], &rules);
    assert_eq!(balanced.damage, plain.damage);
    assert_eq!(balanced.resistance, plain.resistance);
    // The strike between them carries the factors, whichever side is the hero's or fixed.
    for side in [Some(Side::Attacker), Some(Side::Defender), None] {
        for fixed in [false, true] {
            let (.., blow) = weighed(balanced, plain, (side, fixed), (1, 1), &rules);
            assert_eq!(blow.balance, [2.0, 0.5]);
        }
    }
}

#[test]
fn the_sets_adds_join_the_first_second_and_spells_multipliers() {
    let rules = Rules::default();
    let seraphim = Base {
        id: 1,
        attributes: [20, 15, 15, 15, 15, 20],
        ..Base::default()
    };
    let plain = combat(&seraphim, 10, Holds::default(), &[], &rules);
    let mut holds = Holds::default();
    holds.sets.damage[0] = 0.25;
    holds.sets.weapon[1] = 0.5;
    holds.sets.spells[3] = 0.15;
    let set = combat(&seraphim, 10, holds, &[], &rules);
    assert_eq!(set.multipliers[0], plain.multipliers[0] + 0.25);
    assert_eq!(set.multipliers[1], plain.multipliers[1] + 0.5);
    assert_eq!(set.multipliers[2..], plain.multipliers[2..]);
    // The first multipliers' 0.25 joins the spells' too, and the spells' own 0.15 them alone,
    // each at its own step.
    let raised_by = |kind: usize| set.spells[kind] - plain.spells[kind];
    assert!((raised_by(0) - 0.25).abs() < 1e-6);
    assert_eq!(set.spells[1..3], plain.spells[1..3]);
    assert!((raised_by(3) - 0.15).abs() < 1e-6);
}
