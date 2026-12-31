use opensacred_data::tables::{BalanceValue, BalanceVariable};

use super::*;
use crate::spawning::Rng;

mod guns;
mod hero_kills;
mod items_high;
mod multipliers;
mod templates;

/// The skill slots `first`, the rest empty.
fn slots<const N: usize>(first: [u8; N]) -> [u8; SLOTS] {
    let mut slots = [0; SLOTS];
    slots[..N].copy_from_slice(&first);
    slots
}

#[test]
fn a_traps_factor_takes_the_skills_2_and_26_and_the_third_attribute_with_its_points() {
    let rules = Rules::default();
    // The skill 26's curve, `BA…`: 6 at its first level, on toward 2·100 − 6.
    assert_eq!(rules.lore_curve(26, 1), Some(6.0));
    assert!(
        rules
            .lore_curve(26, 50)
            .is_some_and(|at| at > 6.0 && at < 194.0)
    );
    assert_eq!(rules.lore_curve(27, 1), None);
    let near = |a: f32, b: f32| (a - b).abs() < 1e-5;
    // No skill: `1 + (e2 + a2)/200`, the spent points added again.
    assert!(near(rules.trap_factor(&[], (30.0, 0)), 1.15));
    assert!(near(rules.trap_factor(&[], (30.0, 5)), 1.175));
    // The skills 2 and 26 at their first levels: `(12 + 6)·0.01`.
    assert!(near(
        rules.trap_factor(&[(2, 1), (26, 1)], (30.0, 5)),
        1.355
    ));
    assert!(near(rules.trap_factor(&[(26, 1)], (0.0, 0)), 1.06));
    assert!(near(rules.trap_factor(&[(2, 1)], (0.0, 0)), 1.12));
    // The balance's `BAoff`, read in place of the original's 6.
    let balance = Balance {
        variables: vec![BalanceVariable {
            name: "BAoff".to_owned(),
            offset: 0,
            value: BalanceValue::F32(9.0),
        }],
        ..Balance::default()
    };
    let read = Rules::at(Some(&balance), Difficulty::Bronze);
    assert_eq!(read.lore_curve(26, 1), Some(9.0));
}

#[test]
fn two_weapons_strike_each_hit_at_half_the_share() {
    // Two hits of a half, the damage of both weapons once a strike (`0x4EA3F0`, #2748).
    let two = Holds {
        class: TWO_WEAPONS_CLASS,
        two: true,
        ..Holds::default()
    };
    assert!((two.share() - 0.5).abs() < f32::EPSILON);
    assert!((Holds::default().share() - 1.0).abs() < f32::EPSILON);
}

#[test]
fn a_disarmed_creature_keeps_a_fifth_of_its_attack_and_its_terror_rolls_by_the_levels() {
    let combat = Combat {
        attack: 100.0,
        defence: 90.0,
        damage: [[0.0; 2]; 4],
        resistance: [50.0, 10.0, 10.0, 10.0],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: CAST_SPEED,
        attributes: [41.0, 20.0, 30.0, 33.0, 10.0, 10.0],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 100.0,
        defence_base: 90.0,
    };
    let kept = disarmed(combat);
    assert!((kept.attack - 20.0).abs() < 1e-4 && (kept.defence - 30.0).abs() < 1e-4);
    assert!((kept.resistance[0] - 10.0).abs() < 1e-4 && kept.resistance[1] == 10.0);
    assert_eq!(kept.attributes, [20.0, 20.0, 30.0, 16.0, 10.0, 10.0]);
    // A hero of level 20 disarms one of level 15 where the roll falls below 5.
    assert!(terror_disarms(20, 15, 4) && !terror_disarms(20, 15, 5));
    assert!(!terror_disarms(10, 15, 0));
}

#[test]
fn the_terror_kills_by_a_share_of_the_heros_level_on_bronzes_scale() {
    let bronze = Rules::at(None, Difficulty::Bronze);
    let niobium = Rules::at(None, Difficulty::Niobium);
    // Without the effect, none; of 10 on bronze at level 20, ⌊25 + 10 + 0.5⌋ = 35 per cent of
    // 20, rounded, the float 0.01 just below a hundredth: 7.
    assert_eq!(bronze.terror_threshold(0.0, 200), 0);
    assert_eq!(bronze.terror_threshold(10.0, 20), 7);
    assert_eq!(bronze.terror_threshold(10.0, 200), 70);
    assert_eq!(bronze.terror_threshold(10.0, 400), 100);
    // On niobium ⌊25/2.34 + 10.5⌋ = 21 per cent.
    assert_eq!(niobium.terror_threshold(10.0, 20), 4);
    // The base that the list of the bonuses tells (#3100): 25 on bronze, 25/2.34 rounded,
    // 11, on niobium.
    assert_eq!(bronze.terror_base(), 25);
    assert_eq!(niobium.terror_base(), 11);
    // Within 800, within 400 walking; the bronze level at most the threshold; none of the big,
    // the bosses and champions, or those a script holds.
    assert!(terrifies(
        7,
        7,
        (799.0, false, false),
        (false, Rank::Common, false)
    ));
    assert!(!terrifies(
        7,
        8,
        (100.0, false, false),
        (false, Rank::Common, false)
    ));
    assert!(!terrifies(
        7,
        1,
        (800.0, false, false),
        (false, Rank::Common, false)
    ));
    assert!(!terrifies(
        7,
        1,
        (401.0, true, false),
        (false, Rank::Common, false)
    ));
    assert!(terrifies(
        7,
        1,
        (400.0, true, false),
        (false, Rank::Common, false)
    ));
    assert!(!terrifies(
        7,
        1,
        (100.0, false, false),
        (true, Rank::Common, false)
    ));
    assert!(!terrifies(
        7,
        1,
        (100.0, false, false),
        (false, Rank::Champion, false)
    ));
    assert!(!terrifies(
        7,
        1,
        (100.0, false, false),
        (false, Rank::Common, true)
    ));
    assert!(!terrifies(
        0,
        1,
        (100.0, false, false),
        (false, Rank::Common, false)
    ));
    // A boss too; a champion's levelling alone is no champion's mark (#4508).
    assert!(!terrifies(
        7,
        1,
        (100.0, false, false),
        (false, Rank::Boss, false)
    ));
    assert!(terrifies(
        7,
        1,
        (100.0, false, false),
        (false, Rank::Levelled, false)
    ));
    // None while the hero lies knocked down (#3079).
    assert!(!terrifies(
        7,
        1,
        (100.0, false, true),
        (false, Rank::Common, false)
    ));
}

#[test]
fn a_dragons_fire_on_the_ground_burns_by_its_level_and_its_skill_2() {
    let rules = Rules::default();
    // The level 10 without the skill 2: 2 and 2.5 times 19, truncated.
    assert_eq!(rules.ground_fire_damages(10, 0), [38.0, 47.0, 0.0, 0.0]);
    let skilled = rules.ground_fire_damages(10, 5);
    assert!(skilled[0] > 38.0 && skilled[1] > 47.0, "{skilled:?}");
}

#[test]
fn a_spit_strikes_by_its_spitters_level_dexterity_and_skill_2() {
    let rules = Rules::default();
    // A giant spider of level 20, its dexterity 100 and no skill 2: 1·20·1.5 physical and
    // 5·20·1.5 poison.
    assert_eq!(
        rules.spit_damages(55, 20, (100.0, 0)),
        [30.0, 0.0, 0.0, 150.0]
    );
    // The eiterblume's times 0.8, its spinneling's times 0.5, truncated.
    assert_eq!(rules.spit_damages(186, 7, (0.0, 0)), [5.0, 0.0, 0.0, 28.0]);
    assert_eq!(rules.spit_damages(333, 7, (0.0, 0)), [3.0, 0.0, 0.0, 17.0]);
    // The weapon lore raises it by its curve, 12 % at its level 1, the float 0.01 making the
    // poison's 56 fall just short.
    assert_eq!(rules.spit_damages(55, 10, (0.0, 1)), [11.0, 0.0, 0.0, 55.0]);
}

#[test]
fn a_dryad_ghost_strikes_by_its_dummys_skill_2_at_the_level_0() {
    let rules = Rules::default();
    // 2 and 2.5 times 9, truncated.
    assert_eq!(rules.dryad_ghost_damages(0), [18.0, 22.0, 0.0, 0.0]);
    let skilled = rules.dryad_ghost_damages(5);
    assert!(skilled[0] > 18.0 && skilled[1] > 22.0, "{skilled:?}");
}

#[test]
fn the_exchange_costs_nothing_below_two_runes_and_the_balances_price_above() {
    // `lotto2` to `lotto4` of GOG 2.28's balance (seen: 100 and 2,000 taken).
    let rules = Rules::default();
    assert_eq!(
        [0, 1, 2, 3, 4, 5].map(|n| rules.exchange_price(n)),
        [0, 0, 100, 500, 2_000, 0]
    );
}

#[test]
fn a_held_heros_foe_stands_off_by_the_balances_chance() {
    // 20 in 1,000 of GOG 2.28's balance, read from its `SleepIdleSetIdleChance`.
    assert_eq!(Rules::default().stands_off(), 20);
    let balance = Balance {
        variables: vec![BalanceVariable {
            name: "SleepIdleSetIdleChance".to_owned(),
            offset: 0,
            value: BalanceValue::I32(35),
        }],
        ..Balance::default()
    };
    let read = Rules::at(Some(&balance), Difficulty::Bronze);
    assert_eq!(read.stands_off(), 35);
}

#[test]
fn a_type_of_the_heroes_class_takes_its_two_skills_alone() {
    let mut creature = recordless(1);
    creature.skills = [3, 4];
    creature.skills_extra[..6].copy_from_slice(&[5; 6]);
    assert_eq!(Base::of(&creature).skills, slots([3, 4, 5, 5, 5, 5, 5, 5]));
    creature.class = crate::minds::HEROES;
    assert_eq!(Base::of(&creature).skills, slots([3, 4, 0, 0, 0, 0, 0, 0]));
}

#[test]
fn a_type_without_a_record_is_made_as_the_originals_crab() {
    let crab = recordless(163);
    assert_eq!((crab.class, crab.flags, crab.speed), (0, 0, [100, 200]));
    let base = Base::of(&crab);
    assert_eq!(base.attributes, [25, 15, 20, 20, 10, 5]);
    assert_eq!(base.skills, [0; SLOTS]);
    // Seen in the original (#603): at level 1, without a skill, `A` 22.5 and `D` 21 times 1,
    // its attack speed 140, its physical damage 8.375 to 11 and its resistances 1.59, 1.18,
    // 0.59 and 0.8 before their multipliers, 1.3395, 1.1600, 1.1600, 1.1400 and 1.1723.
    let values = combat(&base, 1, Holds::default(), &[], &Rules::default());
    assert_eq!(
        (values.attack, values.defence, values.speed),
        (22.5, 21.0, 140.0)
    );
    let near = |a: f32, b: f32| (a - b).abs() < 0.001;
    assert!(near(values.damage[0][0], 8.375 * 1.339_452_2), "{values:?}");
    assert!(near(values.damage[0][1], 11.0 * 1.339_452_2), "{values:?}");
    assert!(
        near(values.resistance[0], 1.590_909_1 * 1.160_027_5),
        "{values:?}"
    );
    assert!(near(values.resistance[3], 0.8 * 1.172_337_3), "{values:?}");
}

/// A creature's base of the bytes `attributes`, unhardened.
fn bytes(attributes: [u8; 6]) -> Base {
    Base {
        attributes,
        ..Base::default()
    }
}

#[test]
fn a_hostile_creatures_most_health_takes_its_hardened_toughness() {
    // The goblin warrior 76 (b0 15, b3 12), hostile, before the skill, the rank and the factors:
    // `b3` 18 on platinum and 24 on niobium, which `S` and `g` take (`0x579B5B`, `0x579C04`,
    // `0x5658F0`; #4446).
    let rules = Rules::default();
    let goblin = |hardened| Base {
        attributes: [15, 0, 0, 12, 0, 0],
        hardened,
        ..Base::default()
    };
    let hardenings = [Hardened::No, Hardened::Platinum, Hardened::Niobium];
    for (level, most) in [
        (1, [69, 89, 106]),
        (10, [191, 245, 288]),
        (30, [631, 788, 911]),
    ] {
        let got =
            hardenings.map(|hardened| most_health(&goblin(hardened), (level, 0), &[], 1.0, &rules));
        assert_eq!(got, most, "at level {level}");
        // Held, without items, the same: the hardened `a3` over the hardened grown `b3` adds
        // nothing.
        let held = hardenings.map(|hardened| {
            most_health_held(
                &goblin(hardened),
                (level, 0),
                &Holds::default(),
                &[],
                1.0,
                &rules,
            )
        });
        assert_eq!(held, most, "held at level {level}");
    }
}

#[test]
fn the_most_health_grows_with_the_level_by_the_originals_formula() {
    let rules = Rules::default();
    // b0 20, b3 15: S = 35, g = 1.5 + G · 25, about 1.6; ⌊35^g · 10/31⌋.
    let base = [20, 0, 10, 15, 0, 0];
    let g = 1.5 + f64::from(HEALTH_EXPONENT) * 25.0;
    let expected = (35.0_f64.powf(g) * 10.0 / 31.0).floor();
    assert_eq!(
        f64::from(most_health(&bytes(base), (1, 0), &[], 1.0, &rules)),
        expected
    );
    assert!(
        most_health(&bytes(base), (10, 0), &[], 1.0, &rules)
            > most_health(&bytes(base), (1, 0), &[], 1.0, &rules)
    );
    // The wolf's base, as a hero's type, at the levels 1, 10 and 100, as the original's
    // `0x5658F0` gives them (the oracle's vectors, #363, #408).
    let wolf = [8, 10, 18, 13, 0, 1];
    assert_eq!(hero_health(wolf, 1, &[], &Rules::default()), 49);
    assert_eq!(hero_health(wolf, 10, &[], &Rules::default()), 139);
    assert_eq!(hero_health(wolf, 100, &[], &Rules::default()), 2588);
    // A base that gives nothing gives 100.
    assert_eq!(most_health(&bytes([0; 6]), (1, 0), &[], 1.0, &rules), 100);
    // A most of 1 that a level's factor of 0.75 takes below 1 is 0, as the original's (#417).
    let weak = Rules {
        points: vec![(1.0, 0.75), (4.0, 0.8)],
        ..Rules::default()
    };
    assert_eq!(hero_health([1; 6], 1, &[], &Rules::default()), 1);
    // The skill 10 at level 1 raises it by `HPoffVW`, 4 %, taken whole: the Dwarf's 133 to
    // the original's 138 (#492).
    let dwarf = [26, 18, 25, 24, 0, 8];
    let rules = Rules::default();
    assert_eq!(hero_health(dwarf, 1, &[], &rules), 133);
    assert_eq!(hero_health(dwarf, 1, &[(10, 1), (3, 1)], &rules), 138);
    // An NPC's too, before the factors of a creature not a hero (#498): a horse's skill 10 of
    // level 3 at level 9 raises its most by 13.7 %.
    let horse = [30, 0, 20, 30, 0, 0];
    let (with, without) = (
        most_health(&bytes(horse), (9, 0), &[(10, 3)], 1.0, &rules),
        most_health(&bytes(horse), (9, 0), &[], 1.0, &rules),
    );
    let raise = 1.0 + f64::from(curve(rules.curves.health, 3)) / 100.0;
    assert!(near(curve(rules.curves.health, 3), 13.692));
    assert!(f64::from(with) > f64::from(without) * (raise - 0.01));
    assert!(f64::from(with) < f64::from(without) * (raise + 0.01));
    assert_eq!(most_health(&bytes([1; 6]), (1, 0), &[], 1.0, &weak), 0);
}

#[test]
fn the_skill_10_raises_the_most_health_at_53_bits_by_the_float_hundredth() {
    // The type 557 (base 10 and 20) at level 82: the most 2,850, its skill 10 of level 27 a
    // per cent of 90.2105…, which raises it to exactly 5,421 in real numbers; the original
    // keeps the per cent on the x87 unit and multiplies by the float 0.01, a little below a
    // hundredth, so 5,420.99994 and 5,420, where a float's sum 1 + v/100 gave 5,421 (#598).
    let rules = Rules::default();
    let base = [10, 20, 15, 20, 0, 10];
    assert_eq!(hero_health(base, 82, &[], &rules), 2850);
    assert_eq!(hero_health(base, 82, &[(10, 27)], &rules), 5420);
    // Of its first slot of the skill 10 alone.
    assert_eq!(hero_health(base, 82, &[(10, 27), (10, 3)], &rules), 5420);
}

#[test]
fn a_bosss_factor_comes_before_the_levels_each_taken_whole() {
    // The boss 577 of 55,39 at level 3 (base 19 and 10): the curve gives 98, the boss's 2.5
    // makes 245 and the level's 0.8 on bronze 196, the original's; the level's factor first
    // would give 78 and then 195 (#579).
    let rules = Rules {
        points: vec![
            (1.0, 0.75),
            (4.0, 0.8),
            (10.0, 0.9),
            (20.0, 1.0),
            (35.0, 1.1),
        ],
        ..Rules::default()
    };
    let boss = [19, 20, 20, 10, 0, 15];
    assert_eq!(most_health(&bytes(boss), (3, 0), &[], 1.0, &rules), 78);
    assert_eq!(most_health(&bytes(boss), (3, 0), &[], 2.5, &rules), 196);
    // A factor that takes the most to 0 gives 100 before the level's factor, as 0 does.
    assert_eq!(most_health(&bytes([0; 6]), (3, 0), &[], 2.5, &rules), 80);
}

#[test]
fn an_npc_of_the_heroes_class_takes_neither_the_levels_factor_nor_the_difficultys() {
    // A creature of a hero's type, of the class 1 (`0x426650`), at level 30 on silver: as a
    // hero's, by its rank alone (#4394); another class's takes the level's 1.1 and `ProzHP`.
    let rules = Rules {
        points: vec![(1.0, 0.75), (20.0, 1.0), (30.0, 1.1), (35.0, 1.1)],
        factor: 1.1,
        ..Rules::default()
    };
    let base = [20, 15, 20, 25, 10, 10];
    let hero = hero_health(base, 30, &[], &rules);
    let class = crate::minds::HEROES_CLASS;
    assert_eq!(
        most_health(&bytes(base), (30, class), &[], 1.0, &rules),
        hero
    );
    assert_eq!(
        most_health_held(
            &bytes(base),
            (30, class),
            &Holds::default(),
            &[],
            1.0,
            &rules
        ),
        hero
    );
    assert_eq!(
        most_health(&bytes(base), (30, class), &[], 2.5, &rules),
        hero * 5 / 2
    );
    let factor = f64::from(rules.level_factor(30.0)) * f64::from(rules.factor);
    assert!(factor > 1.2, "{factor}");
    let other = most_health(&bytes(base), (30, 0), &[], 1.0, &rules);
    assert_eq!(f64::from(other), (f64::from(hero) * factor).floor());
}

#[test]
fn the_getters_take_the_difficulty_s_and_the_rank_s_factors() {
    // docs/re/questbook.md, the record of a kill: `ProzAW` and the boss's or champion's factors
    // (#4389).
    let rules = Rules::default();
    let aw = rules.creatures_aw();
    assert_eq!(rules.getters(Rank::Common), [aw, aw]);
    assert_eq!(rules.getters(Rank::Levelled), [aw, aw]);
    let [attack, defence] = Rank::Boss.fight(&rules);
    assert_eq!(rules.getters(Rank::Boss), [aw * attack, aw * defence]);
    assert_ne!(attack, defence);
    let [attack, defence] = Rank::Champion.fight(&rules);
    assert_eq!(rules.getters(Rank::Champion), [aw * attack, aw * defence]);
}

#[test]
fn an_attack_at_range_weakens_with_the_distance() {
    let rules = Rules::default();
    assert_eq!(range_factor(0.0, &rules), 1.0);
    assert_eq!(range_factor(250.0, &rules), 1.0);
    assert!((range_factor(625.0, &rules) - 0.875).abs() < 1e-6);
    assert!((range_factor(999.0, &rules) - 0.750_333).abs() < 1e-5);
    // From 1,000 a quarter, a jump from three quarters.
    assert_eq!(range_factor(1000.0, &rules), 0.25);
    assert_eq!(range_factor(1500.0, &rules), 0.25);
    // A dragon's or a flyer's damage share takes the factor too, another's not (#4385).
    let factor = range_factor(600.0, &rules);
    assert_eq!(share_at_range(0.8, factor, 10), 0.8 * factor);
    assert_eq!(share_at_range(0.8, factor, 2), 0.8);
    // From a horse it is divided by the skills 7 and 22: ⌊3/2⌋ + 0 = 1 by 3, 1 + 3 = 4 by 2,
    // 2 + 5 = 7 by 1.6, 0 + 8 by 1.
    assert_eq!(mounted_range_divisor(3, 0), 3.0);
    assert_eq!(mounted_range_divisor(3, 3), 2.0);
    assert_eq!(mounted_range_divisor(4, 5), 1.6);
    assert_eq!(mounted_range_divisor(0, 8), 1.0);
}

#[test]
fn the_level_factor_takes_the_level_whole_between_its_points() {
    let rules = Rules {
        points: vec![
            (1.0, 0.75),
            (4.0, 0.8),
            (10.0, 0.9),
            (20.0, 1.0),
            (35.0, 1.1),
        ],
        ..Rules::default()
    };
    // Between 1 and 4: 0.75 + L · 0.05/3, the level whole.
    assert!((rules.level_factor(1.0) - (0.75 + 0.05 / 3.0)).abs() < 1e-6);
    assert!((rules.level_factor(20.0) - (0.9 + 20.0 * 0.1 / 10.0)).abs() < 1e-6);
    // Above the last point, the last segment's line goes on: 1.0 + L · 0.1/15, as the
    // original's (the oracle's vectors, #363, #418): 1.4 at level 60, 2.44 at 216.
    assert!((rules.level_factor(40.0) - (1.0 + 40.0 * 0.1 / 15.0)).abs() < 1e-6);
    assert!((rules.level_factor(60.0) - 1.4).abs() < 1e-6);
    assert!((rules.level_factor(216.0) - 2.44).abs() < 1e-5);
    // Without two points, 1.
    assert_eq!(Rules::default().level_factor(60.0), 1.0);
}

#[test]
fn a_mount_weighs_the_attack_by_the_riding_skill() {
    let rules = Rules::default();
    let wolf = a_wolf();
    let with = |mounted: bool, skills: &[(u8, u32)]| {
        let holds = Holds {
            mounted,
            ..Holds::default()
        };
        combat_with(&wolf, 10, holds, skills, &[], &rules)
    };
    let plain = with(false, &[]);
    let whole = |value: f64| to_f32(whole_f64(value));
    // Without the skill 67.5 hundredths, at 30 a hundred and a half.
    let factor = |riding: u32| stored((per_cent(rules.riding, riding + 1) + 0.5) * HUNDREDTH);
    assert!((factor(0) - 0.675).abs() < 1e-6 && (factor(30) - 1.005).abs() < 1e-6);
    assert_eq!(
        with(true, &[]).attack,
        whole(f64::from(plain.attack) * f64::from(factor(0)))
    );
    assert_eq!(
        with(true, &[(RIDING, 30)]).attack,
        whole(f64::from(plain.attack) * f64::from(factor(30)))
    );
    // On foot the skill weighs nothing; the defence never.
    assert_eq!(with(false, &[(RIDING, 30)]).attack, plain.attack);
    assert_eq!(with(true, &[]).defence, plain.defence);
}

/// A wolf (512) and a goblin warrior (76) of `Creature.pak`, as far as their fight goes.
#[test]
fn the_effects_change_the_stats_after_the_items_and_before_the_skills() {
    let rules = Rules::default();
    let wolf = a_wolf();
    let with = |effects: &[Effect], skills: &[(u8, u32)]| {
        combat_with(&wolf, 10, Holds::default(), skills, effects, &rules)
    };
    let plain = with(&[], &[]);
    let whole = |value: f64| to_f32(whole_f64(value));
    // `A`'s multiplier plus 0.25, then the skill 8's per cent on it.
    let raised_attack = with(&[Effect::new(effects::ATTACK, 0.25)], &[]);
    assert_eq!(raised_attack.attack, whole(f64::from(plain.attack) * 1.25));
    let trained = with(&[Effect::new(effects::ATTACK, 0.25)], &[(8, 1)]);
    let times = raised(1.25, curve(rules.curves.attack, 1));
    assert_eq!(
        trained.attack,
        whole(f64::from(plain.attack) * f64::from(times))
    );
    // `D`'s multiplier held at 0.01, and times 100 over a value.
    let low = with(&[Effect::new(effects::DEFENCE, -5.0)], &[]);
    assert_eq!(
        low.defence,
        whole(f64::from(plain.defence) * f64::from(0.01_f32))
    );
    // Set 43's kept boon to both multipliers; another set's effect 40, set 32's marker, nothing.
    let kept = with(
        &[Effect {
            art: crate::set_bonuses::KEPT_ART,
            ..Effect::new(effects::KEPT, 0.5)
        }],
        &[],
    );
    assert_eq!(kept.attack, whole(f64::from(plain.attack) * 1.5));
    assert_eq!(kept.defence, whole(f64::from(plain.defence) * 1.5));
    let marked = with(
        &[Effect {
            art: crate::set_bonuses::SPRING,
            ..Effect::new(effects::KEPT, 0.5)
        }],
        &[],
    );
    assert_eq!(marked, plain);
    let shielded = with(&[Effect::new(effects::SHIELDS, 50.0)], &[]);
    assert_eq!(shielded.defence, whole(f64::from(plain.defence) * 2.0));
    assert_eq!(with(&[Effect::new(effects::SHIELDS, 0.0)], &[]), plain);
    // A kind's damage multiplier, by its id or by the whole value of 33; the others' stay.
    let fiercer = with(&[Effect::new(4, 0.5)], &[]);
    let by_whole = with(
        &[Effect {
            whole: 1,
            ..Effect::new(effects::DAMAGE_OF, 0.5)
        }],
        &[],
    );
    assert_eq!(fiercer, by_whole);
    assert_eq!(fiercer.damage[0], plain.damage[0]);
    assert!(fiercer.damage[1][1] >= plain.damage[1][1]);
    // A resistance plus its value before its multiplier.
    let resisting = with(&[Effect::new(effects::RESISTANCE, 10.0)], &[]);
    assert!(resisting.resistance[0] > plain.resistance[0] + 10.0);
    assert_eq!(resisting.resistance[1..], plain.resistance[1..]);
    // The fire damage's ends plus the whole value: a wolf's 0 to some.
    let burning = with(
        &[Effect {
            whole: 5,
            ..Effect::new(effects::FIRE, 0.0)
        }],
        &[],
    );
    assert_eq!(plain.damage[1], [0.0, 0.0]);
    assert!(burning.damage[1][0] > 5.0 && burning.damage[1][0] == burning.damage[1][1]);
    // The attack speed and the pace times a value, truncated, both held at 220; less a whole
    // value.
    assert_eq!((plain.speed, plain.pace), (140.0, 130.0));
    let quick = with(&[Effect::new(effects::QUICKENS, 1.5)], &[]);
    assert_eq!((quick.speed, quick.pace), (210.0, 195.0));
    let quicker = with(
        &[
            Effect::new(effects::SPEEDS, 1.5),
            Effect::new(effects::QUICKENS, 1.5),
        ],
        &[],
    );
    assert_eq!((quicker.speed, quicker.pace), (220.0, 220.0));
    let slow = with(
        &[Effect {
            whole: 20,
            ..Effect::new(effects::SLOWS, 0.0)
        }],
        &[],
    );
    assert_eq!((slow.speed, slow.pace), (120.0, 110.0));
    // The items' attack speed (811) is in the speed that the effects change.
    let mut bonuses = [Bonus::default(); BONUSES];
    bonuses[0] = Bonus {
        condition: 0,
        effect: 811,
        value: 10,
    };
    let quick_blade = Holds {
        items: vec![ItemValues {
            bonuses,
            ..ItemValues::default()
        }],
        ..Holds::default()
    };
    let slowed = |effects: &[Effect]| {
        combat_with(&wolf, 10, quick_blade.clone(), &[], effects, &rules).speed
    };
    assert_eq!(slowed(&[]), 150.0);
    assert_eq!(
        slowed(&[Effect {
            whole: 20,
            ..Effect::new(effects::SLOWS, 0.0)
        }]),
        130.0
    );
    // The ids the recomputation does not follow change nothing.
    assert_eq!(
        with(&[Effect::new(34, 9.0), Effect::new(40, 1.0)], &[]),
        plain
    );
}

#[test]
fn the_effects_raise_the_regeneration_and_the_arts_speeds() {
    let rules = Rules::default();
    let base = Base {
        attributes: [0, 0, 0, 22, 0, 0],
        ..Base::default()
    };
    // 44 times 1.5, then the skill 10's per cent on it.
    let effect = [Effect::new(effects::REGENERATION, 0.5)];
    assert_eq!(regeneration_with(&base, 1, &[], &effect, &rules), 66.0);
    assert_eq!(
        regeneration_with(&base, 1, &[(10, 1)], &effect, &rules),
        69.0
    );
    // Both arts' speeds plus 0.2 before the attributes' factors.
    let plain = arts_speeds(&base, 1, &Holds::default(), &[], &rules);
    let faster = arts_speeds_with(
        &base,
        1,
        &Holds::default(),
        &[],
        &[Effect::new(effects::ARTS_SPEED, 0.2)],
        &rules,
    );
    assert!(
        (faster.spells - plain.spells * 1.2).abs() < 1e-5,
        "{faster:?}"
    );
    assert!((faster.weapon_arts - plain.weapon_arts * 1.2).abs() < 1e-5);
}

#[test]
fn the_night_form_takes_fifteen_off_the_speeds() {
    let rules = Rules::of(None);
    let day = Base {
        skills: [0; SLOTS],
        ..a_wolf()
    };
    let night = Base { night: true, ..day };
    let [by_day, by_night] =
        [day, night].map(|base| combat(&base, 1, Holds::default(), &[], &rules));
    assert_eq!(by_night.speed, by_day.speed - NIGHT_SLOWS);
    assert_eq!(by_night.pace, by_day.pace - NIGHT_SLOWS);
    assert_eq!(by_night.cast, by_day.cast - NIGHT_SLOWS);
    // Before the limits: 100 at least.
    let quick = combat_with(
        &night,
        1,
        Holds::default(),
        &[],
        &[Effect {
            whole: 40,
            ..Effect::new(effects::SLOWS, 0.0)
        }],
        &rules,
    );
    assert_eq!(quick.speed, 100.0);
}

fn a_wolf() -> Base {
    Base {
        id: 512,
        attributes: [8, 10, 18, 13, 0, 1],
        bonus: [[1, 1], [2, 5], [0, 0], [0, 0], [0, 0], [0, 0]],
        bonus_value: [50, 30, 0, 0, 0, 0],
        skills: slots([2, 11, 0, 0, 0, 0, 0, 0]),
        ..Base::default()
    }
}

fn a_goblin() -> Base {
    Base {
        id: 76,
        attributes: [15, 20, 22, 12, 0, 4],
        bonus: [[1, 1], [2, 5], [2, 6], [0, 0], [0, 0], [0, 0]],
        bonus_value: [120, 20, 20, 0, 0, 0],
        ..Base::default()
    }
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn an_npcs_attack_defence_damage_and_resistance_follow_the_originals_examples() {
    let rules = Rules::default();
    // docs/re/fight.md, "An NPC's attack, defence and damage": level 1, unarmed.
    let wolf = combat(&a_wolf(), 1, Holds::default(), &[], &rules);
    assert!(near(wolf.attack, 13.0) && near(wolf.defence, 16.0));
    assert!(near(wolf.damage[0][0], 3.33) && near(wolf.damage[0][1], 4.43));
    assert_eq!(wolf.damage[1..], [[0.0; 2]; 3]);
    assert!(near(wolf.resistance[0], 4.48));
    let goblin = combat(&a_goblin(), 1, Holds::default(), &[], &rules);
    assert!(near(goblin.attack, 18.5) && near(goblin.defence, 20.6));
    assert!(near(goblin.damage[0][0], 12.04) && near(goblin.damage[0][1], 21.67));
    assert!(near(goblin.resistance[0], 6.62));
    // Armed with no item of a physical most, neither the damage bonus nor the default holds: no
    // physical damage, so the flat 15 at the attack record.
    let armed = combat(
        &a_goblin(),
        1,
        Holds {
            weapon: true,
            ..Holds::default()
        },
        &[],
        &rules,
    );
    assert_eq!(armed.damage, [[0.0; 2]; KINDS]);
    assert!(near(armed.resistance[0], goblin.resistance[0]));
    let mut rng = Rng::of(50, 39, 0);
    assert_eq!(roll_damage(&armed.damage, 1.0, &mut rng)[0], 15.0);
    // Unarmed, a worn item's physical damage leaves the default out; with none it holds.
    let worn = |damage| ItemValues {
        damage: [damage, [0.0; 2], [0.0; 2], [0.0; 2]],
        ..ItemValues::default()
    };
    let wearing = |damage| {
        combat(
            &a_goblin(),
            1,
            Holds {
                items: vec![worn(damage)],
                ..Holds::default()
            },
            &[],
            &rules,
        )
    };
    let factor = goblin.damage[0][1] / 18.0;
    assert!(near(
        wearing([1.0, 2.0]).damage[0][1],
        (18.0 + 2.0) * factor
    ));
    assert!(near(wearing([0.0; 2]).damage[0][1], goblin.damage[0][1]));
    // The level raises the attributes by a tenth each: a level-10 wolf's are 15, 19, 34, 24.
    let older = combat(&a_wolf(), 10, Holds::default(), &[], &rules);
    assert!(near(older.attack, 24.5) && near(older.defence, 30.2));
}

#[test]
fn a_poison_passing_its_resistance_by_more_than_99_poisons_at_once() {
    let landed = |p, q, through| Landed {
        damage: 1,
        paid: 0,
        poison: [p, q, through],
        ..Landed::default()
    };
    let mut rng = Rng::of(50, 39, 0);
    // 150 against 40: by 110, no roll; the share 3.75, slowing by 18 for 3.75 s, its value a
    // tenth of the 81.8 let through, 3 gathered at the start.
    let poison = poisons(&landed(150.0, 40.0, 81.8), &mut rng).expect("poisons");
    assert_eq!(poison.whole, 18);
    assert!((poison.value - 8.18).abs() < 1e-5);
    assert!((poison.seconds - 3.75).abs() < 1e-6);
    assert_eq!(poison.gathered, 3);
    // None at or below the resistance, nor against none.
    assert_eq!(poisons(&landed(40.0, 40.0, 20.0), &mut rng), None);
    assert_eq!(poisons(&landed(10.0, 40.0, 2.0), &mut rng), None);
    assert_eq!(poisons(&landed(10.0, 0.0, 10.0), &mut rng), None);
}

#[test]
fn the_heros_comments_name_the_kind_its_armour_or_its_weapon_failed() {
    let landed = |rolled: [f32; 4], resistance: [f32; 4], through: [f32; 4]| Landed {
        rolled,
        resistance,
        through,
        ..Landed::default()
    };
    // A physical strike through a resistance it beats: the armour's normal comment.
    let physical = landed([30.0, 0.0, 0.0, 0.0], [5.0; 4], [25.0, 0.0, 0.0, 0.0]);
    assert_eq!(armour_comment(&physical, 20), Some(1));
    assert_eq!(armour_comment(&physical, 0), None);
    // Mostly fire: the physical's share too small, the fire's twice above it.
    let fire = landed([10.0, 40.0, 0.0, 0.0], [5.0; 4], [6.0, 30.0, 0.0, 0.0]);
    assert_eq!(armour_comment(&fire, 30), Some(2));
    // The magic's and the poison's tests weigh their own shares (#1739), where the
    // original's weighs the fire's: a strike of magic or of poison alone names its kind, and
    // a little magic beside the fire is not named.
    let magic = landed([0.0, 0.0, 50.0, 0.0], [5.0; 4], [0.0, 0.0, 40.0, 0.0]);
    assert_eq!(armour_comment(&magic, 30), Some(3));
    let poison = landed([0.0, 0.0, 0.0, 50.0], [5.0; 4], [0.0, 0.0, 0.0, 40.0]);
    assert_eq!(armour_comment(&poison, 30), Some(4));
    let little = landed([4.0, 20.0, 6.0, 0.0], [5.0; 4], [10.0, 4.0, 1.0, 0.0]);
    assert_eq!(armour_comment(&little, 15), None);
    // The weapon's: a weak strike, below an eighth of the most health, rolled below the
    // resistance; the other kinds at it count too.
    let weak = landed([4.0, 0.0, 0.0, 0.0], [10.0; 4], [2.0, 0.0, 0.0, 0.0]);
    assert_eq!(weapon_comment(&weak, 2, 100), Some(1));
    assert_eq!(weapon_comment(&weak, 20, 100), None);
    let equal = landed([0.0, 10.0, 0.0, 0.0], [10.0; 4], [0.0, 5.0, 0.0, 0.0]);
    assert_eq!(weapon_comment(&equal, 3, 100), Some(2));
    assert_eq!(armour_comment(&equal, 3), Some(2));
}

#[test]
fn a_poison_passing_its_resistance_a_little_poisons_by_a_roll() {
    let landed = Landed {
        damage: 1,
        paid: 0,
        poison: [60.0, 10.0, 51.0],
        ..Landed::default()
    };
    // By 50: poisoned where a roll of 1 to 100 falls below 50, about half the strikes.
    let mut rng = Rng::of(50, 39, 0);
    let poisoned = (0..2000)
        .filter(|_| poisons(&landed, &mut rng).is_some())
        .count();
    assert!((900..1060).contains(&poisoned), "{poisoned}");
}

#[test]
fn a_poison_passing_its_resistance_by_50_poisons_where_its_roll_of_1_to_100_falls_below_50() {
    /// A roll below 100 that always gives the value it holds.
    struct Roll(u32);
    impl Dice for Roll {
        fn below(&mut self, n: u32) -> u32 {
            assert_eq!(n, 100);
            self.0
        }
    }
    let landed = Landed {
        damage: 1,
        paid: 0,
        poison: [60.0, 10.0, 51.0],
        ..Landed::default()
    };
    // The roll of 1 to 100 is the dice's 0 to 99 and 1: 10 lets 50 through, 50 does not.
    assert!(poisons(&landed, &mut Roll(9)).is_some());
    assert_eq!(poisons(&landed, &mut Roll(49)), None);
    assert_eq!(poisons(&landed, &mut Roll(99)), None);
}

#[test]
fn a_second_poison_spreads_both_doses_over_the_longer_time() {
    // 2 for 3 s and 4 for 6 s: 6 + 24 over 6 s, 5.
    assert_eq!(poison_added((2.0, 3.0), (4.0, 6.0)), (5.0, 6.0));
    // 4 for 6 s and 2 for 3 s: 24 over 6 s plus 6 over 6 s.
    assert_eq!(poison_added((4.0, 6.0), (2.0, 3.0)), (5.0, 6.0));
    assert!(poison_outweighs((2.0, 3.0), (4.0, 6.0)));
    assert!(!poison_outweighs((4.0, 6.0), (2.0, 3.0)));
}

#[test]
fn a_poison_strikes_once_it_has_gathered_a_hundred() {
    // The value 8 gathers 240 in 0.3 s, not above 99·8; at 960 it strikes for 9, 60 kept:
    // about once a second, for about its value.
    assert_eq!(poison_tick(0, 8.0, 0.3), (240, None));
    assert_eq!(poison_tick(720, 8.0, 0.3), (60, Some(9)));
    // The value 2 gathers 60 a step: none at 60, 120 and 180, which are not above 99·2;
    // then 240, a strike of 2, 40 kept.
    assert_eq!(poison_tick(0, 2.0, 0.3), (60, None));
    assert_eq!(poison_tick(60, 2.0, 0.3), (120, None));
    assert_eq!(poison_tick(180, 2.0, 0.3), (40, Some(2)));
    // A value of 2 that has gathered 150 at once from its key: above 99·2? No, 198 is not.
    assert_eq!(poison_tick(150, 2.0, 0.0), (150, None));
    // 198 gathered is 99·2, not above it: no strike yet.
    assert_eq!(poison_tick(198, 2.0, 0.0), (198, None));
    assert_eq!(poison_tick(199, 2.0, 0.0), (99, Some(1)));
}

#[test]
fn a_strike_that_lands_tells_its_poison() {
    let rules = Rules::default();
    let mut attacker = combat(&a_wolf(), 1, Holds::default(), &[], &rules);
    attacker.damage = [[0.0, 0.0], [0.0, 0.0], [0.0, 0.0], [30.0, 30.0]];
    attacker.attack = 1000.0;
    let mut defender = combat(&a_goblin(), 1, Holds::default(), &[], &rules);
    defender.resistance = [0.0, 0.0, 0.0, 10.0];
    defender.damping = [0; KINDS];
    let mut rng = Rng::of(50, 39, 0);
    let landed = sure_landed(&attacker, &defender, Blow::default(), &mut rng);
    // 30 rolled against 10: 30²/40 = 22.5 let through.
    assert_eq!(landed.poison, [30.0, 10.0, 22.5]);
    assert_eq!(landed.damage, 23);
}

#[test]
fn a_strike_hits_by_the_chance_of_attack_against_defence() {
    let rules = Rules::default();
    let (wolf, goblin) = (
        combat(&a_wolf(), 1, Holds::default(), &[], &rules),
        combat(&a_goblin(), 1, Holds::default(), &[], &rules),
    );
    let mut rng = Rng::of(50, 39, 0);
    let hits = (0..10_000)
        .filter(|_| strike(&goblin, &wolf, Blow::default(), &mut rng).is_some())
        .count();
    // A/(A + D) = 18.5/34.5 = 0.536.
    assert!((5_100..5_650).contains(&hits), "{hits}");
    // Against no defence the chance is 0.9999: the roll of 1,000 of the 1,001 misses.
    let open = Combat {
        defence: 0.0,
        ..wolf
    };
    let misses = (0..10_010)
        .filter(|_| strike(&wolf, &open, Blow::default(), &mut rng).is_none())
        .count();
    assert!((1..40).contains(&misses), "{misses}");
}

#[test]
fn the_weight_takes_ten_thousand_for_a_divisor_of_nearly_nothing() {
    // The values of `0x43EEE0` that `opensacred-oracle` recorded (#363, #406).
    let close = |a: f32, b: f64| (f64::from(a) - b).abs() <= 1e-6 * b.abs().max(1.0);
    assert!(close(hit_chance(0.0, 0.0), 0.9999));
    assert!(close(hit_chance(0.0, 0.0005), 0.9999));
    assert!(close(hit_chance(5000.0, 0.0005), 0.9999));
    // The float 0.001 lies above the double bound: it divides.
    assert!(close(hit_chance(0.5, 0.001), 0.998_004));
    assert!(close(hit_chance(0.0, 0.001), 0.0));
    assert!(close(hit_chance(13.0, 16.0), 13.0 / 29.0));
    assert!(close(dealt(15.0, 0.0, 1.0), 14.998_500_149_985));
    assert!(close(dealt(15.0, 0.0005, 1.0), 14.998_500_149_985));
    assert!(close(dealt(15.0, 0.001, 1.0), 14.999_000_066_597));
    assert!(close(dealt(15.0, 1.0, 1.0), 14.0625));
    assert!(close(dealt(4.43, 0.0, 1.0), 4.429_556_872_651));
    // A larger exponent takes the difference away: 15 at 50 levels above.
    assert!(close(dealt(15.0, 0.0, exponent(50)), 15.0));
    assert!(close(dealt(0.0, 0.0, 1.0), 0.0));
}

#[test]
fn a_hits_damage_is_less_by_the_resistance_and_the_damping() {
    let mut rng = Rng::of(50, 39, 0);
    let attacker = Combat {
        attack: 10.0,
        defence: 0.0,
        damage: [[10.0, 10.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; KINDS],
        resistance_factors: [1.0; KINDS],
        spells: [1.0; KINDS],
        cast: CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 10.0,
        defence_base: 0.0,
    };
    let defender = Combat {
        resistance: [10.0, 0.0, 0.0, 0.0],
        ..attacker
    };
    // 10²/(10 + 10) = 5; with a damping of 40 per cent, 3; half a strike, 2.5, rounded up to
    // 3 (#1134).
    assert_eq!(
        strike(&attacker, &defender, Blow::default(), &mut rng),
        Some(5)
    );
    let damped = Combat {
        damping: [40, 0, 0, 0],
        ..defender
    };
    assert_eq!(
        strike(&attacker, &damped, Blow::default(), &mut rng),
        Some(3)
    );
    assert_eq!(
        strike(
            &attacker,
            &defender,
            Blow {
                share: 0.5,
                ..Blow::default()
            },
            &mut rng
        ),
        Some(3)
    );
    // Every kind below 1: 15 physical, of which a resistance of 0 lets 0.9999 through, 14.9985
    // rounded to 15.
    let weak = Combat {
        damage: [[0.5, 0.9], [0.0; 2], [0.0; 2], [0.0; 2]],
        ..attacker
    };
    assert_eq!(
        strike(&weak, &attacker, Blow::default(), &mut rng),
        Some(15)
    );
    assert_eq!(strike(&weak, &defender, Blow::default(), &mut rng), Some(9));
}

/// A combat art's strike (#508): the attack `A · (1.3 + 0.125·L)` in its chance, as the
/// original's Seraphim's 1071 took `28.5` into 40.61 at level 1 and 47.74 at level 3, and its
/// damage times its factor; any landed strike deals 1 at least.
#[test]
fn an_arts_strike_takes_its_attack_and_its_factor() {
    assert_eq!(art_attack(28.5, 1), 40.6125);
    assert_eq!(art_attack(28.5, 3), 47.7375);
    assert_eq!(art_attack(10.0, 0), 13.0);
    // The factor scales between 0 and 500 but at 1; 0 scales nothing.
    assert_eq!(
        [0.0, 0.8, 1.0, 499.0, 500.0].map(|factor| scaled(10.0, factor)),
        [10.0, 8.0, 10.0, 4990.0, 10.0]
    );
    let attacker = Combat {
        attack: 10.0,
        defence: 0.0,
        damage: [[10.0, 10.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; KINDS],
        resistance_factors: [1.0; KINDS],
        spells: [1.0; KINDS],
        cast: CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 10.0,
        defence_base: 0.0,
    };
    let defender = Combat {
        defence: 20.0,
        resistance: [10.0, 0.0, 0.0, 0.0],
        ..attacker
    };
    // 10²/(10 + 10) = 5, times 0.8 = 4; at level 1 the art's chance is 14.25/34.25.
    let landed = |art: bool, rng: &mut Rng| {
        (0..1000)
            .filter_map(|_| {
                if art {
                    art_strike(
                        &attacker,
                        &defender,
                        Blow {
                            share: 0.8,
                            ..Blow::default()
                        },
                        1,
                        rng,
                    )
                } else {
                    strike(&attacker, &defender, Blow::default(), rng)
                }
            })
            .collect::<Vec<_>>()
    };
    let mut rng = Rng::of(50, 39, 0);
    let plain = landed(false, &mut rng);
    let art = landed(true, &mut rng);
    assert!(plain.iter().all(|&d| d == 5) && art.iter().all(|&d| d == 4));
    // About 333 and 416 strikes of the thousand land.
    assert!((300..370).contains(&plain.len()), "{}", plain.len());
    assert!((380..450).contains(&art.len()), "{}", art.len());
    // A strike that lets less than 1 through deals 1.
    let armoured = Combat {
        resistance: [100_000.0, 0.0, 0.0, 0.0],
        defence: 0.0,
        ..defender
    };
    assert_eq!(
        strike(&attacker, &armoured, Blow::default(), &mut rng),
        Some(1)
    );
}

#[test]
fn a_damage_is_rolled_between_its_ends_in_steps_by_its_size() {
    let mut rng = Rng::of(50, 39, 0);
    let damage = [[3.33, 4.43], [0.0; 2], [0.0; 2], [0.0; 2]];
    let rolls: Vec<f32> = (0..1000)
        .map(|_| roll_damage(&damage, 1.0, &mut rng)[0])
        .collect();
    // The float 3.33 is 3.3299999…, whose hundredths truncate to 332 (#620).
    assert!(rolls.iter().all(|&d| (3.32..=4.43).contains(&d)));
    // Hundredths below 100.
    assert!(rolls.iter().any(|&d| (d * 10.0).fract() > 0.01));
    // Tenths from 100.
    let large = [[150.0, 160.0], [0.0; 2], [0.0; 2], [0.0; 2]];
    assert!((0..100).all(|_| {
        let d = roll_damage(&large, 1.0, &mut rng)[0] * 10.0;
        (d - d.round()).abs() < 1e-3
    }));
}

#[test]
fn a_creatures_rolled_damage_takes_proz_dmg_after_the_record_at_53_bits() {
    let mut rng = Rng::of(50, 39, 0);
    let one = |d: f32| [[d, d], [0.0; 2], [0.0; 2], [0.0; 2]];
    // The goblin warrior's strikes at the Seraphim that the original's trace read (#620): the
    // rolls 2163, 1930 and 1962 hundredths, each times the float 0.01 stored as a float, then
    // times 0.9 at 53 bits and stored.
    for (end, expected) in [
        (21.635, 19.467_f32),
        (19.305, 17.369_999),
        (19.625, 17.657_999),
    ] {
        assert_eq!(roll_damage(&one(end), 0.9, &mut rng)[0], expected, "{end}");
    }
    // The rule of 15 takes the rolled damage before the factor: 1.05 stays itself, about
    // 0.94 after it, where the ends scaled first made every kind below 1 and so 15.
    let kept = roll_damage(&one(1.055), 0.9, &mut rng)[0];
    assert!((0.94..0.95).contains(&kept), "{kept}");
    assert_eq!(roll_damage(&one(0.95), 0.9, &mut rng)[0], 13.5);
    // The step goes by the most before the factor: 105 rolls in tenths.
    let tenths = roll_damage(
        &[[100.0, 109.9], [0.0; 2], [0.0; 2], [0.0; 2]],
        1.0,
        &mut rng,
    );
    assert!(((tenths[0] * 10.0) - (tenths[0] * 10.0).round()).abs() < 1e-3);
    // From 10,000 the least plus whole hundredths of the span.
    let huge = [[10_000.0, 20_000.0], [0.0; 2], [0.0; 2], [0.0; 2]];
    assert!((0..100).all(|_| {
        let d = roll_damage(&huge, 1.0, &mut rng)[0];
        (10_000.0..=20_000.0).contains(&d) && (d % 100.0).abs() < 1e-3
    }));
    // A least below 0 is 0, a most below 0 is 1: a roll of 0 to 1 hundredth.
    let negative = roll_damage(&[[-5.0, -1.0], [0.0; 2], [0.0; 2], [0.0; 2]], 1.0, &mut rng);
    assert_eq!(negative[0], 15.0);
}

#[test]
fn an_npc_counts_its_first_skills_by_its_level_at_a_third_of_it() {
    let wolf = a_wolf();
    assert!(skills(&wolf, 1, false).is_empty());
    assert_eq!(skills(&wolf, 4, false), [(2, 1)]);
    assert_eq!(skills(&wolf, 10, false), [(2, 3), (11, 3)]);
    // A hero its two slots at level 1.
    assert_eq!(skills(&wolf, 10, true), [(2, 1), (11, 1)]);
    // The statistics window lists every slot that holds a skill, those not raised at 0.
    assert_eq!(listed_skills(&wolf, 4), [(2, 1), (11, 0)]);
    assert_eq!(listed_skills(&wolf, 1), [(2, 0), (11, 0)]);
    let experience = Experience::of_creature(level_start(10), 10);
    assert_eq!((experience.attribute_points, experience.to_learn()), (0, 0));
}

#[test]
fn a_skills_curve_runs_from_its_offset_to_its_value_at_s_plus_one() {
    let triple = [12.0, 50.0, 200.0];
    assert!((curve(triple, 1) - 12.0).abs() < 1e-4);
    assert!((curve(triple, 51) - 200.0).abs() < 1e-3);
    assert!((curve(triple, 3) - (12.0 + 376.0 * (1.0 - 1.0 / 1.04))).abs() < 1e-3);
    assert!(curve(triple, 0).abs() < f32::EPSILON);
}

#[test]
fn the_skills_raise_a_level_ten_wolfs_damage_and_resistance_as_the_originals() {
    let rules = Rules::default();
    let wolf = a_wolf();
    // docs/re/fight.md: the skills 2 and 11 at level 3.
    let older = combat(
        &wolf,
        10,
        Holds::default(),
        &skills(&wolf, 10, false),
        &rules,
    );
    assert!(near(older.damage[0][0], 6.66) && near(older.damage[0][1], 10.51));
    assert!((older.resistance[0] - 11.0).abs() < 0.02);
    assert!(near(older.attack, 24.5) && near(older.defence, 30.2));
    // The skill 8 raises the attack and the defence, truncated: 24.5 · 1.07 and 30.2 · 1.13.
    let trained = combat(&wolf, 10, Holds::default(), &[(8, 1)], &rules);
    assert!(near(trained.attack, 26.0) && near(trained.defence, 34.0));
    // The skill 10 the regeneration: 44 · 1.06, 46.64 taken whole (#616).
    let base = Base {
        attributes: [0, 0, 0, 22, 0, 0],
        ..Base::default()
    };
    assert!((regeneration(&base, 1, &[(10, 1)], &rules) - 46.0).abs() < 1e-3);
}

#[test]
fn the_skill_10_raises_the_regeneration_slot_by_slot_at_53_bits() {
    let rules = Rules::default();
    let base = Base {
        attributes: [0, 0, 0, 125, 0, 0],
        ..Base::default()
    };
    assert_eq!(curve(rules.curves.regeneration, 1), 6.0);
    // 250 · 6 · 0.0099999998 + 250 is a little below 265: 264, where 250 · 1.06 in floats is 265.
    assert_eq!(regeneration(&base, 1, &[(10, 1)], &rules), 264.0);
    // A second slot raises the first's 264: 264 · 6 · 0.0099999998 + 264, 279.84 taken whole.
    assert_eq!(regeneration(&base, 1, &[(10, 1), (10, 1)], &rules), 279.0);
    // Another skill's slot raises nothing.
    assert_eq!(regeneration(&base, 1, &[(9, 1)], &rules), 250.0);
}

#[test]
fn a_sure_strike_lands_where_the_chance_would_miss() {
    let mut rng = Rng::of(50, 39, 0);
    let weak = Combat {
        attack: 0.0,
        defence: 0.0,
        damage: [[0.0; 2], [0.0; 2], [12.0; 2], [0.0; 2]],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; KINDS],
        resistance_factors: [1.0; KINDS],
        spells: [1.0; KINDS],
        cast: CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 0.0,
        defence_base: 20.0,
    };
    let armoured = Combat {
        defence: 1000.0,
        ..weak
    };
    // No attack against a defence of 1,000: a plain strike lands only on the roll of 0, a
    // sure one always, 12²/(12 + 0) just under 12, rounded.
    let landed = (0..100)
        .filter(|_| strike(&weak, &armoured, Blow::default(), &mut rng).is_some())
        .count();
    assert!(landed < 3, "{landed}");
    let dealt: Vec<u32> = (0..100)
        .map(|_| sure_strike(&weak, &armoured, Blow::default(), &mut rng))
        .collect();
    assert!(dealt.iter().all(|&d| d == 12), "{dealt:?}");
}

#[test]
fn an_item_asks_a_level_by_its_values_and_its_templates_scale() {
    let rules = Rules::default();
    // The Seraphim's 3809 of 1018: 35 to 42 physical and 8 to 15 magic, its template's scale
    // 113: 50 · 100/113 = 44.25, less 25, times 100/250, 7.7, rounded to 8 (seen).
    let staff = ItemValues {
        damage: [[35.0, 42.0], [0.0; 2], [8.0, 15.0], [0.0; 2]],
        class: 5,
        scale: 113,
        ..ItemValues::default()
    };
    assert_eq!(item_level(&staff, &rules), 8);
    // Without a template, the worth itself; without values, 1; at most 255.
    assert_eq!(item_level(&ItemValues { scale: 0, ..staff }, &rules), 10);
    assert_eq!(item_level(&ItemValues::default(), &rules), 1);
    let huge = ItemValues {
        damage: [[0.0, 9000.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        ..ItemValues::default()
    };
    assert_eq!(item_level(&huge, &rules), 255);
    // Its family 21 asks the skill 3 of the class 5's holder.
    let wielded = |right: Option<u8>, weapons: &[(u8, u8)]| Wielded {
        right,
        weapons: weapons.to_vec(),
    };
    assert_eq!(weapon_skill(5, &wielded(Some(21), &[(21, 0)])), 3);
    assert_eq!(weapon_skill(8, &wielded(None, &[(1, 0), (1, 0)])), 6);
    assert_eq!(weapon_skill(0, &wielded(None, &[])), 24);
    assert_eq!(weapon_skill(2, &wielded(Some(10), &[(10, 0)])), 13);
    assert_eq!(weapon_skill(2, &wielded(Some(2), &[(2, 0)])), 4);
    assert_eq!(weapon_skill(3, &wielded(Some(6), &[(6, 0)])), 5);
    assert_eq!(weapon_skill(7, &wielded(None, &[(15, 7)])), 7);
    assert_eq!(weapon_skill(4, &wielded(Some(30), &[(30, 0)])), 0);
}

#[test]
fn an_item_above_its_holders_level_lowers_its_speeds() {
    let rules = Rules::default();
    let staff = ItemValues {
        damage: [[35.0, 42.0], [0.0; 2], [8.0, 15.0], [0.0; 2]],
        class: 5,
        scale: 113,
        ..ItemValues::default()
    };
    // A staff of the family 21, which asks the skill 3.
    let holding = |items: Vec<ItemValues>| Holds {
        weapon: true,
        items,
        class: 5,
        wielded: Wielded {
            right: Some(21),
            weapons: vec![(21, 0)],
        },
        ..Holds::default()
    };
    // At level 1 without the skill 3: 140 · (10/17)² = 48, held at 100 (seen).
    let seraphim = Base {
        id: 1,
        attributes: [18, 15, 21, 15, 10, 15],
        ..Base::default()
    };
    let low = combat(&seraphim, 1, holding(vec![staff]), &[], &rules);
    assert_eq!(low.speed, 100.0);
    // At level 8 it asks nothing; at level 5 with the skill 3 at 2, which adds its 9 first,
    // 149 · (16/17)², 131.
    let high = combat(&seraphim, 8, holding(vec![staff]), &[], &rules);
    assert_eq!(high.speed, 140.0);
    let trained = combat(&seraphim, 5, holding(vec![staff]), &[(3, 2)], &rules);
    assert_eq!(trained.speed, 131.0);
    // An armour of resistance 25 by the scale 50, of level 10, at level 1: its factor
    // 1 − (1 − (10/19)²)·50/100, 0.6385, the pace 130 to 83, held at 100.
    let armour = ItemValues {
        resistance: [25.0, 0.0, 0.0, 0.0],
        class: 6,
        scale: 50,
        ..ItemValues::default()
    };
    assert_eq!(item_level(&armour, &rules), 10);
    let worn = combat(&seraphim, 1, holding(vec![armour]), &[], &rules);
    assert_eq!(worn.pace, 100.0);
    // The skill 11 at 9 makes up the shortfall.
    let skilled = combat(&seraphim, 1, holding(vec![armour]), &[(11, 9)], &rules);
    assert!(skilled.pace > 129.0, "{}", skilled.pace);
    // The level the game knows, the tooltip's of a socket's item's 20, in place of the one
    // the values work out (#3080): the staff at level 8 asks it, 140 · (16/21)², 81 held at
    // 100; a level of 0 and one past the items' end work it out, as before.
    let known = |levels: Vec<u32>| Holds {
        levels,
        ..holding(vec![staff, armour])
    };
    assert_eq!(
        combat(&seraphim, 8, known(vec![20, 0]), &[], &rules).speed,
        100.0
    );
    assert_eq!(
        combat(&seraphim, 8, known(vec![0, 0]), &[], &rules).speed,
        140.0
    );
    assert_eq!(
        combat(&seraphim, 8, known(Vec::new()), &[], &rules).speed,
        140.0
    );
    // The armour's pace at level 1 by its known level 1, which asks nothing, and by its own.
    assert_eq!(
        combat(&seraphim, 1, known(vec![0, 1]), &[], &rules).pace,
        130.0
    );
    assert_eq!(
        combat(&seraphim, 1, known(vec![0, 0]), &[], &rules).pace,
        100.0
    );
    // The Wood Elf with the staff at level 1: 100 · (10/17)², 34, held at 80 (seen 82 with an
    // item asking the level 8); her pace and casts' rate as they start.
    let elf = Base {
        id: 5,
        attributes: [15, 18, 15, 15, 21, 15],
        ..Base::default()
    };
    let low = combat(&elf, 1, holding(vec![staff]), &[], &rules);
    assert_eq!((low.speed, low.pace, low.cast), (80.0, 120.0, 100.0));
}

#[test]
fn the_three_speeds_are_held_within_220_or_260_and_above_80_or_100() {
    // docs/re/fight.md, "The speeds' bounds".
    assert_eq!(bounded(34.0, 5, (false, false)), SPEED_LEAST_WOOD_ELF);
    assert_eq!(bounded(34.0, 1, (false, false)), SPEED_LEAST);
    assert_eq!(bounded(15.0, 1, (false, true)), SPEED_LEAST);
    assert_eq!(bounded(90.0, 5, (false, true)), 90.0);
    assert_eq!(bounded(150.0, 1, (true, true)), 150.0);
    // The caps, a pace above 220 raised to 260 with the set's flag.
    assert_eq!(bounded(230.0, 1, (false, true)), SPEED_MOST);
    assert_eq!(bounded(230.0, 1, (true, true)), SPEED_MOST_FASTER);
    assert_eq!(bounded(220.0, 1, (true, true)), SPEED_MOST);
    assert_eq!(bounded(300.0, 1, (true, true)), SPEED_MOST_FASTER);
    assert_eq!(bounded(240.0, 1, (true, false)), 240.0);
    assert_eq!(bounded(300.0, 1, (true, false)), SPEED_MOST_FASTER);
    assert_eq!(bounded(240.0, 1, (false, false)), SPEED_MOST);
    let rules = Rules::default();
    let seraphim = Base {
        id: 1,
        attributes: [18, 15, 21, 15, 10, 15],
        ..Base::default()
    };
    // The set 51 at six pieces: the speeds doubled, the casts' rate 240 stays, the pace 260
    // stays, the attack speed as its getter reads it 220; without the flag all 220.
    let quick = [Effect {
        id: effects::SPEEDS,
        whole: 0,
        value: 2.0,
        art: 0,
        level: 0,
    }];
    let worn = |flags| Holds {
        sets: crate::set_bonuses::Stats {
            flags,
            ..crate::set_bonuses::Stats::default()
        },
        ..Holds::default()
    };
    let set = combat_with(
        &seraphim,
        1,
        worn(crate::set_bonuses::FASTER),
        &[],
        &quick,
        &rules,
    );
    let plain = combat_with(&seraphim, 1, worn(0), &[], &quick, &rules);
    assert_eq!(
        (set.speed, set.cast, set.pace),
        (SPEED_MOST, 240.0, SPEED_MOST_FASTER)
    );
    assert_eq!(
        (plain.speed, plain.cast, plain.pace),
        (SPEED_MOST, SPEED_MOST, SPEED_MOST)
    );
    // The Dwarf burrowed: his pace 0.
    let burrowed = [Effect {
        id: crate::spells::BURROWED,
        whole: 0,
        value: 0.0,
        art: 0,
        level: 0,
    }];
    let dwarf = Base { id: 8, ..seraphim };
    assert_eq!(
        combat_with(&dwarf, 1, Holds::default(), &[], &burrowed, &rules).pace,
        0.0
    );
}

#[test]
fn an_arts_skill_raises_its_selected_arts_casts_rate_by_the_ranged_speed_curve() {
    // docs/re/arts.md, "The regeneration": the skill 1 at 10 raises the casts' rate of an art of
    // its list in the bar's right selected slot by the ranged combat's speed curve, 34.
    let rules = Rules::default();
    let seraphim = Base {
        id: 1,
        attributes: [18, 15, 21, 15, 10, 15],
        ..Base::default()
    };
    let cast = |art, skills: &[(u8, u32)]| {
        let holds = Holds {
            art,
            ..Holds::default()
        };
        combat_with(&seraphim, 1, holds, skills, &[], &rules).cast
    };
    let plain = cast(None, &[(1, 10)]);
    assert_eq!(cast(Some(13), &[(1, 10)]), plain + 34.0);
    assert_eq!(cast(Some(1000), &[(1, 10)]), plain);
    // The skill 20, of no flag 1, raises nothing; nor does the skill at 0.
    assert_eq!(cast(Some(1023), &[(20, 10)]), plain);
    assert_eq!(cast(Some(13), &[(1, 0)]), plain);
}

#[test]
fn the_mages_spells_take_his_magic_part_his_lore_and_his_staffs_fire() {
    // The Mage of a new game, as the original's driver read him (#672): `+0x96` 1 and
    // `+0xB6` 0.5273427, 0.92734265, 0.5273427 and 0.5273427, his attributes' magic part
    // 0.40734267 and his magic lore at level 1 0.12 for every kind, and his staff's bonus 806
    // of 40 with the condition's bit 13 for the fire; his casts' speed 120.
    let mage = Base {
        id: 3,
        attributes: [16, 15, 20, 14, 30, 10],
        skills: slots([14, 12, 0, 0, 0, 0, 0, 0]),
        ..Base::default()
    };
    let mut staff = ItemValues {
        damage: [[0.0; 2], [0.0; 2], [14.0, 16.0], [0.0; 2]],
        ..ItemValues::default()
    };
    staff.bonuses[0] = Bonus {
        condition: 0x2000,
        effect: 806,
        value: 40,
    };
    let holds = Holds {
        weapon: true,
        items: vec![staff],
        ..Holds::default()
    };
    let rules = Rules::default();
    let values = combat(&mage, 1, holds, &skills(&mage, 1, true), &rules);
    let close = |a: f32, b: f32| (a - b).abs() < 1e-5;
    // `+0x96` is 1, so the spells' multipliers are 1 plus the original's `+0xB6` to the bit.
    let seen: [f32; 4] = [0.527_342_7, 0.927_342_65, 0.527_342_7, 0.527_342_7];
    assert_eq!(values.spells, seen.map(|s| 1.0 + s), "{:?}", values.spells);
    // The weapon's multipliers take neither the lore nor the bonus of the bit 13.
    assert!(
        close(values.multipliers[1], 1.244_405_6),
        "{:?}",
        values.multipliers
    );
    assert_eq!(values.cast, CAST_SPEED);
    // The fireball's 30 fire and 15 magic at level 1 are the 57 and 22 that the original's
    // goblin took before its resistances.
    assert_eq!(
        (
            (30.0 * values.spells[1]).trunc(),
            (15.0 * values.spells[2]).trunc()
        ),
        (57.0, 22.0)
    );
}

#[test]
fn a_kinds_dominance_adds_to_its_resistance_factor_not_times_the_difficulty() {
    let seraphim = Base {
        id: 1,
        attributes: [20, 15, 15, 15, 15, 20],
        ..Base::default()
    };
    let rules = Rules::default();
    let plain = combat(&seraphim, 10, Holds::default(), &[], &rules);
    let mut holds = Holds::default();
    holds.sets.dominance = [true, false, false, true];
    let dominant = combat(&seraphim, 10, holds, &[], &rules);
    let gained: Vec<f32> = (0..KINDS)
        .map(|k| dominant.resistance_factors[k] - plain.resistance_factors[k])
        .collect();
    for (k, expected) in [0.15, 0.0, 0.0, 0.15].into_iter().enumerate() {
        assert!((gained[k] - expected).abs() < 1e-6, "{gained:?}");
    }
}

#[test]
fn the_fist_fight_raises_an_unarmed_creatures_attack_and_attack_speed() {
    let rules = Rules::default();
    // The skeleton warrior (type 32) of the skills 2 and 24, as the original's at the levels
    // 10 and 40 (#588): `A` 47 and 180, the attack speed 153 and 182.
    let skeleton = Base {
        id: 32,
        attributes: [25, 35, 15, 15, 0, 50],
        skills: slots([2, 24, 11, 4, 0, 0, 0, 0]),
        ..Base::default()
    };
    for (level, attack, speed) in [(10, 47.0, 153.0), (40, 180.0, 182.0)] {
        let unarmed = combat(
            &skeleton,
            level,
            Holds::default(),
            &skills(&skeleton, level, false),
            &rules,
        );
        assert!(near(unarmed.attack, attack), "{level}: {}", unarmed.attack);
        assert!(near(unarmed.speed, speed), "{level}: {}", unarmed.speed);
    }
    // Armed, of a class not 0, the skill does nothing.
    let armed = Holds {
        weapon: true,
        class: 1,
        ..Holds::default()
    };
    let with = combat(&skeleton, 10, armed, &[(24, 3)], &rules);
    assert!(near(with.attack, 37.5) && near(with.speed, 140.0));
}

#[test]
fn each_weapon_skill_takes_its_own_test_of_what_is_held() {
    // docs/re/fight.md, "The weapon skills" (#4356).
    let holds = |class: u8, right: Option<u8>, weapons: &[(u8, u8)]| Holds {
        weapon: true,
        class,
        wielded: Wielded {
            right,
            weapons: weapons.to_vec(),
        },
        ..Holds::default()
    };
    let trained = |holds: &Holds| {
        WEAPON_SKILLS
            .into_iter()
            .filter(|&skill| holds.trains(skill))
            .collect::<Vec<_>>()
    };
    // A sword, a shield beside it or not: 4. Two swords: 6, not 4.
    assert_eq!(trained(&holds(1, Some(0), &[(0, 1)])), [4]);
    assert_eq!(trained(&holds(8, Some(0), &[(0, 1), (0, 1)])), [6]);
    // The families of 3 and 5, alone.
    assert_eq!(trained(&holds(5, Some(23), &[(23, 5)])), [3]);
    assert_eq!(trained(&holds(3, Some(22), &[(22, 3)])), [5]);
    // A bow: 7, and 6 too with a weapon in the other hand.
    assert_eq!(trained(&holds(7, None, &[(15, 7)])), [7]);
    assert_eq!(trained(&holds(8, Some(0), &[(15, 7), (0, 1)])), [6, 7]);
    // A staff of the family 10: 4 and 13; two weapons, the right of the family 10: 6 and 13.
    assert_eq!(trained(&holds(10, Some(10), &[(10, 10)])), [4, 13]);
    assert_eq!(trained(&holds(8, Some(10), &[(0, 1), (10, 1)])), [6, 13]);
    // The class 0: 24, and 6 too with an item in the right hand, here of no family of 3 to 5.
    assert_eq!(trained(&holds(0, None, &[])), [24]);
    assert_eq!(trained(&holds(0, Some(30), &[(30, 0)])), [6, 24]);
    // The family 5 is the skill 5's, not 4's.
    assert_eq!(trained(&holds(3, Some(5), &[(5, 3)])), [5]);
    // The single choice of the shortfall: the family 5's 5; the class 10's 13 whatever it holds.
    assert_eq!(holds(3, Some(5), &[(5, 3)]).skill(), 5);
    assert_eq!(holds(STAFF_CLASS, Some(2), &[(2, 10)]).skill(), 13);
    assert_eq!(holds(1, Some(2), &[(2, 1)]).skill(), 4);
}

#[test]
fn set_48_takes_the_ranged_combat_curves_at_a_third_of_the_level() {
    // Set 48's bonus: the skill 7's curves at a third of the level, at least 1 (#4356).
    let rules = Rules::default();
    let [attack, speed] = rules.curves.weapons[4];
    let (share, pace) = ranged_curves(&rules, 9);
    assert_eq!(share, curve(attack, 3) / 100.0);
    assert_eq!(pace, curve(speed, 3).trunc());
    assert!(share > 0.0 && share < 1.0);
    assert_ne!(
        ranged_curves(&rules, 9),
        ranged_curves(&rules, 2),
        "a level of 2 takes the curves at level 1"
    );
    assert_eq!(ranged_curves(&rules, 2), ranged_curves(&rules, 3));
    assert_ne!(ranged_curves(&rules, 9).1, curve(speed, 27).trunc());
}

#[test]
fn the_weapon_skills_raise_the_attack_and_the_attack_speed_as_the_gladiators_did() {
    // Seen: the Gladiator of level 1 (docs/re/evidence/fight.md, "The weapon skills: the
    // Gladiator's sword, two swords, a staff and a bow", #4356).
    let rules = Rules::default();
    let gladiator = Base {
        id: 3,
        ..Base::default()
    };
    let wielding = |class: u8, right: Option<u8>, weapons: &[(u8, u8)]| Holds {
        weapon: true,
        class,
        wielded: Wielded {
            right,
            weapons: weapons.to_vec(),
        },
        ..Holds::default()
    };
    let seen = |holds: &Holds, skills: &[(u8, u32)]| {
        let combat = combat(&gladiator, 1, holds.clone(), skills, &rules);
        (combat.attack_factor, combat.speed)
    };
    let sword = wielding(1, Some(0), &[(0, 1)]);
    assert_eq!(seen(&sword, &[]), (1.0, 140.0));
    assert_eq!(seen(&sword, &[(4, 1)]), (1.09, 146.0));
    assert_eq!(seen(&sword, &[(4, 10)]), (1.520_169_5, 174.0));
    // Two swords: the skill 4 adds nothing, the skill 6 its parts, the speed held at 220.
    let two = wielding(8, Some(0), &[(0, 1), (0, 1)]);
    assert_eq!(seen(&two, &[(4, 10)]), (1.0, 140.0));
    assert_eq!(seen(&two, &[(4, 10), (6, 1)]), (1.12, 146.0));
    assert_eq!(seen(&two, &[(6, 10)]).1, 174.0);
    assert_eq!(seen(&two, &[(6, 60)]).1, 220.0);
    // A staff of the family 10 and a shield: 4 and 13 both.
    let staff = wielding(10, Some(10), &[(10, 10)]);
    for (level, times) in [(1, 1.610_169_5), (5, 1.819_058_4), (20, 2.386_691_3)] {
        assert_eq!(seen(&staff, &[(4, 10), (13, level)]).0, times, "{level}");
    }
    // A bow and a shield: 7, whatever the other hand holds.
    let bow = wielding(7, None, &[(15, 7)]);
    assert_eq!(seen(&bow, &[(7, 1)]), (1.09, 146.0));
}

#[test]
fn the_hero_and_the_creatures_strike_each_other_by_bronzes_factors() {
    let rules = Rules::default();
    let (wolf, goblin) = (
        combat(&a_wolf(), 1, Holds::default(), &[], &rules),
        combat(&a_goblin(), 1, Holds::default(), &[], &rules),
    );
    // A creature striking the hero: its attack times 0.65, its rolled damage times 0.9, its
    // damage's ends as they are (#620).
    let (a, d, blow) = weighed(wolf, goblin, (Some(Side::Defender), false), (1, 1), &rules);
    assert!(near(a.attack, 13.0 * 0.65) && a.damage == wolf.damage);
    assert_eq!(d, goblin);
    assert!((blow.k - 1.0).abs() < 1e-6 && near(blow.rolled, 0.9));
    // Ten levels above the hero's: `p` 0.55, `k = −log₂ 0.45`.
    let (.., blow) = weighed(wolf, goblin, (Some(Side::Defender), false), (11, 1), &rules);
    assert!((blow.k - -(0.45_f32).log2()).abs() < 1e-5);
    // The hero striking a creature: its defence times 0.65.
    let (a, d, blow) = weighed(goblin, wolf, (Some(Side::Attacker), false), (1, 11), &rules);
    assert_eq!(a, goblin);
    assert!(near(d.defence, 16.0 * 0.65) && near(d.resistance[0], 4.48));
    assert_eq!(blow, Blow::default());
    // Between creatures, the exponent of the attacker's levels above its defender's (#630):
    // `p` 0.54 for 8 above, none for one below; the defender of level 1 weighed by the levels
    // against the attacker of 9, 0.04 (#2495).
    let (a, d, blow) = weighed(wolf, goblin, (None, false), (9, 1), &rules);
    assert_eq!(a, wolf);
    assert!(near(d.defence, goblin.defence * 0.04));
    assert!(near(d.resistance[0], goblin.resistance[0] * 0.08));
    assert!((blow.k - -(0.46_f32).log2()).abs() < 1e-5 && near(blow.rolled, 1.0));
    assert_eq!(
        weighed(wolf, goblin, (None, false), (1, 2), &rules),
        (wolf, goblin, Blow::default())
    );
}

#[test]
fn a_strike_of_fixed_damages_takes_none_of_the_difficultys_factors() {
    // Seen on silver and on bronze (docs/re/fight.md, "A strike's resolution", #4435).
    // Bronze's `ProzDmg` 0.9 is the default's; silver's `ProzRes` 2.5 is set.
    let (bronze, silver) = (
        Rules::at(None, Difficulty::Bronze),
        Rules {
            difficulty: [1.0, 1.0, 2.5],
            ..Rules::at(None, Difficulty::Silver)
        },
    );
    let mut rng = Rng::of(1, 2, 4435);
    let base = combat(&a_goblin(), 1, Holds::default(), &[], &bronze);
    let of = |damage: [f32; KINDS], resistance: [f32; KINDS]| Combat {
        damage: damage.map(|damage| [damage; 2]),
        resistance,
        damping: [0; KINDS],
        ..base
    };
    let through = |side, fixed, (attacker, defender), rules: &Rules, rng: &mut Rng| {
        let (attacker, defender, blow) = weighed(attacker, defender, (side, fixed), (1, 1), rules);
        sure_landed(&attacker, &defender, blow, rng).through
    };
    // The hero's fixed 50 magic at a creature of magic resistance 20 on silver: its plain
    // resistance, `50²/70`, where a plain strike meets it times `ProzRes` 2.5, `50²/100`.
    let magic = (
        of([0.0, 0.0, 50.0, 0.0], [0.0; KINDS]),
        of([0.0; KINDS], [0.0, 0.0, 20.0, 0.0]),
    );
    let hero = Some(Side::Attacker);
    let fixed = through(hero, true, magic, &silver, &mut rng);
    assert!((fixed[2] - 2500.0 / 70.0).abs() < 1e-3, "{fixed:?}");
    let plain = through(hero, false, magic, &silver, &mut rng);
    assert!((plain[2] - 25.0).abs() < 1e-3, "{plain:?}");
    // A creature's fixed 10 fire at the hero's fire resistance 5 on bronze: `10²/15`, where its
    // plain strike's rolled 10 is times `ProzDmg` 0.9, `9²/14`.
    let fire = (
        of([0.0, 10.0, 0.0, 0.0], [0.0; KINDS]),
        of([0.0; KINDS], [0.0, 5.0, 0.0, 0.0]),
    );
    let struck = Some(Side::Defender);
    let fixed = through(struck, true, fire, &bronze, &mut rng);
    assert!((fixed[1] - 100.0 / 15.0).abs() < 1e-3, "{fixed:?}");
    let plain = through(struck, false, fire, &bronze, &mut rng);
    assert!((plain[1] - 81.0 / 14.0).abs() < 1e-3, "{plain:?}");
    // The attack and the defence of a fixed strike keep their values too.
    let (a, d, blow) = weighed(fire.0, fire.1, (struck, true), (1, 1), &bronze);
    assert_eq!((a, d), fire);
    assert!(near(blow.rolled, 1.0) && blow.cap.is_some());
    let (a, d, _) = weighed(magic.0, magic.1, (hero, true), (1, 1), &silver);
    assert_eq!((a, d), magic);
    // Nobody's 50 magic at the same creature on silver: `50²/70` too.
    let smoke = nobodys_strike(magic.1, [0.0, 0.0, 50.0, 0.0], &silver, &mut rng);
    assert!((smoke.through[2] - 2500.0 / 70.0).abs() < 1e-3, "{smoke:?}");
}

#[test]
fn a_weaker_creature_struck_by_one_above_level_6_is_weighed_by_the_levels() {
    let rules = Rules::default();
    // Levels 20 against 18: `r` 27/29 above `UnterExpAnteil`'s 0.85, `(r − 0.85)/(1 − 0.85)`.
    let f = levels_weighing((20, 18), &rules).expect("weighed");
    assert!((f - (27.0 / 29.0 - 0.85) / 0.15).abs() < 1e-5, "{f}");
    // 20 against 15: `r` 24/29 not above 0.85, 0.04; up to level 10 the threshold
    // `(H + 6)/(H + 9)`: 9 against 8, 17/18 above 15/18.
    assert_eq!(levels_weighing((20, 15), &rules), Some(0.04));
    let f = levels_weighing((9, 8), &rules).expect("weighed");
    assert!((f - (17.0 / 18.0 - 15.0 / 18.0) / (1.0 - 15.0 / 18.0)).abs() < 1e-5);
    // None at level 6 or below, nor for a defender not below its attacker.
    assert_eq!(levels_weighing((6, 1), &rules), None);
    assert_eq!(levels_weighing((20, 20), &rules), None);
    assert_eq!(levels_weighing((20, 25), &rules), None);
    // The hero struck is never weighed; a creature that the hero strikes is: its defence times
    // `f`, its resistances times `2f` below 1.
    let goblin = combat(&a_goblin(), 1, Holds::default(), &[], &rules);
    assert_eq!(
        weighed(
            goblin,
            goblin,
            (Some(Side::Defender), false),
            (20, 18),
            &rules
        )
        .1,
        goblin
    );
    let f = levels_weighing((20, 18), &rules).expect("weighed");
    let (_, d, _) = weighed(
        goblin,
        goblin,
        (Some(Side::Attacker), false),
        (20, 18),
        &rules,
    );
    let [aw, _, res] = rules.difficulty;
    assert!((d.defence - goblin.defence * f * aw).abs() < 1e-3);
    assert!((d.resistance[0] - goblin.resistance[0] * 2.0 * f * res).abs() < 1e-3);
}

#[test]
fn the_spent_points_add_to_the_attribute_that_a_bonus_grows_by() {
    // The hero's spent points `e_i` (#1522) on its attribute grown by the level: `a0` 20 + 2
    // at level 2, and 30 spent, 52; a tenth of it, 5, to the skills, the arts and the weapon
    // arts' concentration alike.
    let mut base = Base::of(&recordless(1));
    base.skills = slots([14, 2, 0, 0, 0, 0, 0, 0]);
    base.attributes = [20, 20, 20, 20, 20, 20];
    base.extras = [30, 0, 0, 0, 0, 0];
    let by_a0 = |effect: u32| {
        let mut item = ItemValues::default();
        item.bonuses[0] = Bonus {
            condition: 0,
            effect: effect | 1 << 16,
            value: 10,
        };
        Holds {
            items: vec![item],
            ..Holds::default()
        }
    };
    assert_eq!(skill_bonuses(&base, 2, &by_a0(601))[1], 5);
    assert_eq!(
        art_bonuses(&base, 2, &by_a0(1001)),
        vec![arts::ArtBonus::Single(1001, 5)]
    );
    assert_eq!(concentration(&base, 2, &by_a0(CONCENTRATION)), vec![5]);
    // The regeneration of `a3` with 10 spent on it is that of 10 more.
    let rules = Rules::default();
    let spent = Base {
        attributes: [0, 0, 0, 22, 0, 0],
        extras: [0, 0, 0, 10, 0, 0],
        ..Base::default()
    };
    let more = Base {
        attributes: [0, 0, 0, 32, 0, 0],
        ..Base::default()
    };
    assert_eq!(
        regeneration_with(&spent, 1, &[], &[], &rules),
        regeneration_with(&more, 1, &[], &[], &rules)
    );
}

#[test]
fn a_creature_at_level_0_has_its_attributes_and_health_a_tenth_less_truncated() {
    // Seen in the original (#2870): the bandits of 83,54 at level 0, their attributes
    // `b + (L − 1)·b/10` truncated toward 0, and their most health of them.
    assert_eq!(
        [15, 20, 21, 10, 0, 8].map(|b| grown_by(b, 0)),
        [14, 18, 19, 9, 0, 8]
    );
    assert_eq!(
        [28, 35, 19, 25, 5, 14].map(|b| grown_by(b, 0)),
        [26, 32, 18, 23, 5, 13]
    );
    assert_eq!(grown_by(20, 3), 24);
    assert_eq!(grown_by(21, 1), 21);
    assert_eq!(health_of([15, 20, 21, 10, 0, 8], 0, None, 1.0, 1.0), 55);
    assert_eq!(health_of([16, 20, 22, 10, 0, 8], 0, None, 1.0, 1.0), 58);
    assert_eq!(health_of([28, 35, 19, 25, 5, 14], 0, None, 1.0, 1.0), 123);
    assert_eq!(health_of([15, 20, 21, 10, 0, 8], 1, None, 1.0, 1.0), 63);
}

#[test]
fn the_bars_damage_icons_take_each_kinds_share_of_255() {
    // Least and most, whole: 6 physical and 2 fire of 8, so 191 and 63, truncated.
    let damage = [[2.0, 4.9], [1.0, 1.0], [0.0, 0.0], [0.0, 0.0]];
    assert_eq!(damage_shares(&damage), [191, 63, 0, 0]);
    assert_eq!(damage_shares(&[[0.0; 2]; KINDS]), [0; KINDS]);
    assert_eq!(damage_shares(&[[0.0, 3.0]; KINDS]), [63; KINDS]);
    // Two halves' shares summed as bytes, wrapping past 255.
    assert_eq!(
        set_shares([200, 0, 9, 0], [100, 0, 1, 255]),
        [44, 0, 10, 255]
    );
}

#[test]
fn a_creatures_strike_at_the_hero_is_times_the_factor_of_its_band_of_levels() {
    let rules = Rules::default();
    let at = |level| weapons_factor(Some(Side::Defender), level, Rank::Common, &rules);
    // The step over the level's distance from its band's start, not interpolated.
    let close = |a: f64, b: f64| (a - b).abs() < 1e-6;
    for (level, factor) in [
        (1, 0.65),
        (2, 0.625),
        (4, 0.6125),
        (5, 0.75),
        (6, 0.7),
        (10, 0.65 + 0.1 / 6.0),
        (11, 0.85),
        (20, 0.76),
        (21, 0.95),
        (35, 0.85 + 0.1 / 15.0),
        (40, 0.855),
        (216, 0.85 + 0.1 / 196.0),
    ] {
        assert!(close(at(level), factor), "level {level}: {}", at(level));
    }
    // A step of 0 divided by zero is no number, which the unit's test finds not above 0.
    let flat = Bands {
        levels: [0, 4, 10, 20, 35],
        factors: [0.6, 0.6, 0.75, 0.85, 0.95],
    };
    assert_eq!(flat.factor(0), 1.0);
    // A factor of 0 exactly is not above 0, and so 1.
    let none = Bands {
        levels: [0, 4, 10, 20, 35],
        factors: [0.0, 0.0, 0.75, 0.85, 0.95],
    };
    assert_eq!(none.factor(2), 1.0);
    // On the x87 unit at 53 bits: at level 1 the float 0.65 exactly.
    assert_eq!(at(1), f64::from(0.65_f32));
    // The level 0 divides the rising step by zero: infinite, as the original's unit makes
    // it, which the player's cap then holds (#2870).
    assert_eq!(at(0), f64::INFINITY);
    // Not a boss's nor a champion's, not the hero's, not between creatures.
    for rank in [Rank::Boss, Rank::Champion] {
        assert_eq!(weapons_factor(Some(Side::Defender), 1, rank, &rules), 1.0);
    }
    assert_eq!(
        weapons_factor(Some(Side::Attacker), 1, Rank::Common, &rules),
        1.0
    );
    assert_eq!(weapons_factor(None, 1, Rank::Common, &rules), 1.0);
}

#[test]
fn the_difficulty_takes_its_column_of_the_rows_and_scales_the_levels() {
    let frow = |name: &str, values: &[f32]| BalanceVariable {
        name: name.to_owned(),
        offset: 0,
        value: BalanceValue::F32s(values.to_vec()),
    };
    let irow = |name: &str, values: &[i32]| BalanceVariable {
        name: name.to_owned(),
        offset: 0,
        value: BalanceValue::I32s(values.to_vec()),
    };
    // `ProzAW` for silver to niobium, then bronze, as the original orders a row of six.
    let balance = Balance {
        variables: vec![
            frow("ProzAW", &[0.8, 0.9, 1.0, 1.1, 0.0, 0.65]),
            irow("BaseOffLevel", &[10, 20, 30, 40, 0, 0]),
            irow("OffLevelProz", &[25, 50, 75, 100, 0, 0]),
            irow("LevelKap", &[50, 120, 190, 0, 0, 0]),
            irow("OffLevel", &[0, 35, 70, 128, 0, 0]),
        ],
        ..Balance::default()
    };
    let bronze = Rules::at(Some(&balance), Difficulty::Bronze);
    let gold = Rules::at(Some(&balance), Difficulty::Gold);
    assert_eq!(bronze.difficulty[0], 0.65);
    assert_eq!(gold.difficulty[0], 0.9);
    // The cap of the experience by the difficulty itself, none above gold.
    assert_eq!(bronze.level_cap, 50.0);
    assert_eq!(gold.level_cap, 190.0);
    assert_eq!(
        Rules::at(Some(&balance), Difficulty::Platinum).level_cap,
        0.0
    );
    // Gold makes a level 10 creature of `⌊10·1.5 + 20 + 0.5⌋` 35, and brings it back to 10.
    assert_eq!(played_level(10, Played::default(), &bronze), 10);
    assert_eq!(played_level(10, Played::default(), &gold), 35);
    assert_eq!(gold.on_bronze(35), 10);
    assert_eq!(gold.on_bronze(20), 1);
    assert_eq!(bronze.on_bronze(35), 35);
    // A sector's levels raised by gold's `OffLevel` and `LevelKap`, a bound of 0 kept.
    let values = SpawnValues {
        density: 50,
        lowest: 2,
        highest: 6,
    };
    assert_eq!(bronze.raised(&values), values);
    let raised = gold.raised(&values);
    assert_eq!((raised.lowest, raised.highest), (37, 126));
    let none = SpawnValues {
        lowest: 0,
        highest: 0,
        ..values
    };
    assert_eq!(gold.raised(&none), none);
    // A script's item at the hero's level within the sector's levels: on gold, the lowest
    // `37 + ⌊37·50/100⌋` 55 and the highest `126 + ⌊126·50/100⌋` 189.
    assert_eq!(gold.script_level(0, Some(&values)), 55);
    assert_eq!(gold.script_level(10, Some(&values)), 55);
    assert_eq!(gold.script_level(100, Some(&values)), 100);
    assert_eq!(gold.script_level(200, Some(&values)), 189);
    assert_eq!(bronze.script_level(0, Some(&values)), 2);
    assert_eq!(bronze.script_level(1, Some(&values)), 2);
    assert_eq!(bronze.script_level(4, Some(&values)), 4);
    assert_eq!(bronze.script_level(30, Some(&values)), 6);
    // No levels, or a highest of 0, hold nothing.
    assert_eq!(gold.script_level(10, None), 10);
    assert_eq!(gold.script_level(10, Some(&none)), 10);
    // A container's item: a roll of `H` to `⌊1.05·H⌋` held at most at the raised lowest, the
    // greater of it and the least of 1 and the raised highest.
    struct Rolls(Vec<u32>);
    impl Dice for Rolls {
        fn below(&mut self, n: u32) -> u32 {
            let roll = self.0.remove(0);
            assert!(roll < n, "{roll} below {n}");
            roll
        }
    }
    let contained = |rules: &Rules, hero, values, rolls: Vec<u32>| -> u32 {
        let mut dice = Rolls(rolls);
        let level = rules.contained_level(hero, values, &mut dice);
        assert!(dice.0.is_empty(), "{:?} left", dice.0);
        level
    };
    // A hero of level 30 in the sector of 2 to 6: `R(30, 31)`, held at 2 on bronze; 1 to 4,
    // as the start's chest, at 1; on gold the lowest 55.
    assert_eq!(contained(&bronze, 30, Some(&values), vec![1]), 2);
    let start = SpawnValues {
        density: 50,
        lowest: 1,
        highest: 4,
    };
    assert_eq!(contained(&bronze, 30, Some(&start), vec![0]), 1);
    assert_eq!(contained(&gold, 30, Some(&values), vec![1]), 31);
    assert_eq!(contained(&gold, 60, Some(&values), vec![2]), 55);
    // A lowest of 0 the bound 1; a hero below the bound keeps its roll, the float a little
    // below 1.05 giving 20 at 20 (no roll), 41 at 40.
    let low = SpawnValues {
        lowest: 0,
        ..values
    };
    assert_eq!(contained(&bronze, 30, Some(&low), vec![0]), 1);
    assert_eq!(contained(&bronze, 20, Some(&none), vec![]), 20);
    assert_eq!(contained(&bronze, 1, Some(&values), vec![]), 1);
    // No levels: the bound a roll of its own, drawn first.
    assert_eq!(contained(&bronze, 40, None, vec![0, 1]), 40);
    assert_eq!(contained(&bronze, 40, None, vec![1, 1]), 41);
    // A reward's item: the container's bound, or 1 without levels, scaled by the difficulty
    // with a survival counter of 0, over the roll of `H` to `⌊1.05·H⌋` (#2872).
    let reward = |rules: &Rules, hero, values, rolls: Vec<u32>| -> u32 {
        let mut dice = Rolls(rolls);
        let level = rules.reward_level(hero, values, &mut dice);
        assert!(dice.0.is_empty(), "{:?} left", dice.0);
        level
    };
    assert_eq!(reward(&bronze, 30, Some(&values), vec![1]), 2);
    assert_eq!(reward(&bronze, 30, Some(&start), vec![0]), 1);
    assert_eq!(reward(&bronze, 40, None, vec![1]), 1);
    assert_eq!(reward(&bronze, 1, None, vec![]), 1);
    // On gold the lowest 55 scaled to `⌊55·1.5 + 20 + 0.5⌋`, 102 by the float 0.01 a little
    // below a hundredth, and 1 to 21 so.
    assert_eq!(reward(&gold, 60, Some(&values), vec![2]), 62);
    assert_eq!(reward(&gold, 200, Some(&values), vec![0]), 102);
    assert_eq!(reward(&gold, 30, None, vec![0]), 21);
    assert_eq!(reward(&gold, 30, Some(&none), vec![0]), 21);
    // A container's gold: the hero's level held at the highest plus `LevelKap`, unscaled.
    assert_eq!(bronze.gold_level(30, Some(&values)), 6);
    assert_eq!(bronze.gold_level(3, Some(&values)), 3);
    assert_eq!(gold.gold_level(200, Some(&values)), 126);
    assert_eq!(gold.gold_level(200, Some(&none)), 200);
    assert_eq!(gold.gold_level(200, None), 200);
}

#[test]
fn the_bands_of_the_levels_are_the_balances_rows() {
    let balance = Balance {
        variables: vec![
            BalanceVariable {
                name: "WaffenAll".to_owned(),
                offset: 0,
                value: BalanceValue::F32s(vec![0.5, 0.7, 0.8, 0.9, 1.0]),
            },
            BalanceVariable {
                name: "AllOverLv".to_owned(),
                offset: 0,
                value: BalanceValue::I32s(vec![0, 2, 10, 20, 35]),
            },
        ],
        ..Balance::default()
    };
    let rules = Rules::of(Some(&balance));
    let at = |level| weapons_factor(Some(Side::Defender), level, Rank::Common, &rules);
    assert!((at(1) - f64::from(0.7_f32)).abs() < 1e-9);
    // The second band, from the level 2: a step of 0.1 over one level.
    assert!((at(3) - 0.8).abs() < 1e-6);
    // A factor of 0 or below is 1.
    let mut negative = rules.clone();
    negative.bands.factors = [-1.0, -0.5, 0.75, 0.85, 0.95];
    assert_eq!(negative.bands.factor(1), 1.0);
}

/// [`taken`] of a blow of the factor `factor`, the level's factor `weapons` and the cap
/// `cap`, of no gold.
fn plain(sum: f32, factor: f32, weapons: f64, cap: Option<f64>) -> u32 {
    struct NoRoll;
    impl Dice for NoRoll {
        fn below(&mut self, _: u32) -> u32 {
            unreachable!("a blow of no gold rolls nothing")
        }
    }
    let blow = Blow {
        share: factor,
        weapons,
        cap,
        ..Blow::default()
    };
    taken(sum, blow, &mut NoRoll).0
}

#[test]
fn the_call_of_death_multiplies_the_sum_held_at_1_before_the_cap_and_the_rounding() {
    struct NoRoll;
    impl Dice for NoRoll {
        fn below(&mut self, _: u32) -> u32 {
            unreachable!("a blow of no gold and no stun rolls nothing")
        }
    }
    let doomed = |sum, doom, cap| {
        let blow = Blow {
            doom,
            cap,
            ..Blow::default()
        };
        taken(sum, blow, &mut NoRoll).0
    };
    // 10.4 times 1.5, 15.6, rounded: 16, not 15 of the rounded 10 times 1.5.
    assert_eq!(doomed(10.4, 1.5, None), 16);
    // 0.5 held at 1, then 1.5, rounded a half up: 2.
    assert_eq!(doomed(0.5, 1.5, None), 2);
    // The doom 1 or below changes nothing.
    assert_eq!(doomed(10.4, 1.0, None), 10);
    assert_eq!(doomed(10.4, 0.5, None), 10);
    // The cap holds the product.
    assert_eq!(doomed(10.4, 1.5, Some(12.0)), 12);
}

#[test]
fn a_goblins_strikes_at_the_seraphim_take_what_the_originals_took() {
    // The original's strikes of a goblin warrior (76) of level 1 at the Seraphim of level 1
    // (#615): its rolled physical damages after `ProzDmg` and her physical resistance, as
    // `0x43EEE0` took them, and the health she lost, 11, 10 and 10.
    let rules = Rules::default();
    let factor = weapons_factor(Some(Side::Defender), 1, Rank::Common, &rules);
    let resistance = 2.241_398;
    let lost = [
        (19.467, 17.457_025, 11),
        (17.369_999, 15.384_771, 10),
        (17.657_999, 15.669_065, 10),
    ];
    for (rolled, through, health) in lost {
        let sum = dealt(rolled, resistance, 1.0);
        assert!((sum - through).abs() < 1e-4, "{rolled}: {sum}");
        assert_eq!(plain(sum, 1.0, factor, None), health, "{rolled}");
        // Without the factor, the 17, 15 and 15 the game took before.
        assert!(plain(sum, 1.0, 1.0, None) >= 15);
    }
    // Half a strike, and at least 1.
    assert_eq!(plain(15.384_771, 0.5, factor, None), 5);
    assert_eq!(plain(0.4, 1.0, factor, None), 1);
}

#[test]
fn a_creatures_damage_to_the_hero_is_held_by_its_level_and_the_difficulty() {
    let bronze = Rules::default();
    // Level 1 on bronze: (6·10)^1.5 · 0.32258 · 0.5, about 74.96.
    let cap = bronze.player_cap(1);
    assert!((cap - 74.957).abs() < 1e-2, "{cap}");
    // Twice that on niobium, the share 1.
    let niobium = Rules {
        cap: CAPS[4],
        ..Rules::default()
    };
    assert!((niobium.player_cap(1) - 2.0 * cap).abs() < 1e-6);
    // A strike above the cap takes the cap, rounded, one below it is kept, and none is held
    // without it.
    assert_eq!(plain(500.0, 1.0, 1.0, Some(cap)), 75);
    assert_eq!(plain(60.0, 1.0, 1.0, Some(cap)), 60);
    assert_eq!(plain(500.0, 1.0, 1.0, None), 500);
    // The hero struck by a creature carries the cap; a creature struck by the hero none.
    let combat = combat(&a_wolf(), 1, Holds::default(), &[], &bronze);
    let (_, _, blow) = weighed(
        combat,
        combat,
        (Some(Side::Defender), false),
        (1, 1),
        &bronze,
    );
    assert_eq!(blow.cap, Some(cap));
    let (_, _, blow) = weighed(
        combat,
        combat,
        (Some(Side::Attacker), false),
        (1, 1),
        &bronze,
    );
    assert_eq!(blow.cap, None);
}

#[test]
fn the_share_of_the_exponent_is_held_at_099_only_from_1_up() {
    let close = |a: f32, b: f64| (f64::from(a) - b).abs() <= 1e-5 * b.abs().max(1.0);
    assert!(close(exponent(0), 1.0));
    assert!(close(exponent(98), -(0.01_f64).log2()));
    // 99 levels above, the share 0.995 stays (#407).
    assert!(close(exponent(99), -(0.005_f64).log2()));
    assert!(close(exponent(100), -(0.01_f64).log2()));
    assert!(close(exponent(150), -(0.01_f64).log2()));
    // The values of `0x43EEE0` that `opensacred-oracle` recorded 99 levels above (#363).
    assert!(close(
        dealt(1.0, 1000.0, exponent(99)),
        0.007_610_927_548_607
    ));
    assert!(close(dealt(15.0, 30.0, exponent(99)), 14.323_800_614_878));
    assert!(close(dealt(4.43, 4.48, exponent(99)), 4.406_881_828_101));
}

#[test]
fn a_larger_exponent_takes_more_of_the_damage_through_the_resistance() {
    let mut rng = Rng::of(50, 39, 0);
    let attacker = Combat {
        attack: 10.0,
        defence: 0.0,
        damage: [[10.0, 10.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; KINDS],
        resistance_factors: [1.0; KINDS],
        spells: [1.0; KINDS],
        cast: CAST_SPEED,
        attributes: [0.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 10.0,
        defence_base: 1000.0,
    };
    let defender = Combat {
        resistance: [10.0, 0.0, 0.0, 0.0],
        ..attacker
    };
    // `10·(1 − 1/2²)` = 7.5 for `k` 2, rounded up to 8.
    assert_eq!(
        strike(
            &attacker,
            &defender,
            Blow {
                k: 2.0,
                ..Blow::default()
            },
            &mut rng
        ),
        Some(8)
    );
}

#[test]
fn the_heros_health_has_no_factor_of_a_creature() {
    let rules = Rules {
        factor: 2.0,
        ..Rules::default()
    };
    let base = [22, 19, 25, 22, 22, 17];
    assert_eq!(
        most_health(&bytes(base), (1, 0), &[], 1.0, &rules),
        2 * hero_health(base, 1, &[], &Rules::default())
    );
    assert_eq!(
        hero_health(base, 1, &[], &Rules::default()),
        health_of(base, 1, None, 1.0, 1.0)
    );
}

#[test]
fn a_hostile_creature_is_hardened_on_platinum_and_niobium() {
    let wolf = a_wolf();
    // Only a hostile creature, on platinum and niobium alone.
    assert_eq!(
        Rules::at(None, Difficulty::Platinum).hardened(true),
        Hardened::Platinum
    );
    assert_eq!(
        Rules::at(None, Difficulty::Platinum).hardened(false),
        Hardened::No
    );
    assert_eq!(
        Rules::at(None, Difficulty::Gold).hardened(true),
        Hardened::No
    );
    let rules = Rules::default();
    let grown = |b: u32| b + b * 9 / 10;
    let b3 = u32::from(wolf.attributes[3]);
    for (hardened, speed, pace, regeneration) in [
        (Hardened::No, 140.0, 130.0, 2 * grown(b3)),
        (Hardened::Platinum, 170.0, 160.0, 3 * grown(b3 * 3 / 2) / 2),
        (Hardened::Niobium, 200.0, 190.0, grown(2 * b3)),
    ] {
        let base = Base { hardened, ..wolf };
        let values = combat(&base, 10, Holds::default(), &[], &rules);
        assert_eq!((values.speed, values.pace), (speed, pace), "{hardened:?}");
        assert_eq!(
            fight_regeneration(&base, &rules),
            to_f32(regeneration),
            "{hardened:?}"
        );
    }
}

/// A creature of `base`'s regeneration value at level 10, with no skills.
fn fight_regeneration(base: &Base, rules: &Rules) -> f32 {
    regeneration(base, 10, &[], rules)
}

#[test]
fn regeneration_gives_one_health_for_each_4096_gathered() {
    // `2·a3`: a base of 22 at level 1, 44; at level 11, 2·(22 + 22) = 88.
    let base = Base {
        attributes: [0, 0, 0, 22, 0, 0],
        ..Base::default()
    };
    assert!((regeneration(&base, 1, &[], &Rules::default()) - 44.0).abs() < 1e-6);
    assert!((regeneration(&base, 11, &[], &Rules::default()) - 88.0).abs() < 1e-6);
    let mut regenerates = Regenerates::new(44.0);
    // 44 · 128 a second: 5,632 after one, a health and 5,632 − 4,096 = 1,536 kept as its
    // low ten bits, 512.
    assert_eq!(regenerates.gather(128.0, 0.5, false), 0);
    assert_eq!(regenerates.gather(128.0, 0.5, false), 1);
    assert_eq!(regenerates.kept, 512);
    // At its most it keeps nothing.
    assert_eq!(regenerates.gather(128.0, 0.5, true), 0);
    assert_eq!(regenerates.kept, 0);
}

#[test]
fn the_ticks_mask_takes_the_overshoot_of_a_fast_regeneration() {
    // The Seraphim of level 30 alone (#616): 170 · 128 = 21,760 a second, on ticks of 6 and 7
    // frames, 0.1 and 0.1167 s. Each tick adds 2,176 or 2,538 and each 4,096 crossed keeps
    // only its overshoot's low ten bits: about 4.6 a second where 5.31 would be gathered, as
    // the original's 4.55 measured.
    let mut regenerates = Regenerates::new(170.0);
    let (mut seconds, mut gained) = (0.0, 0);
    for tick in 0..200 {
        let step = if tick % 2 == 0 { 0.1 } else { 0.116_666_67 };
        seconds += step;
        gained += regenerates.gather(128.0, step, false);
    }
    let rate = f64::from(gained) / f64::from(seconds);
    assert!((4.4..4.8).contains(&rate), "{rate}");
    // The Seraphim of level 1 (44) adds below 1,024 a tick and loses only the fractions.
    let mut regenerates = Regenerates::new(44.0);
    let gained: u32 = (0..200)
        .map(|tick| {
            regenerates.gather(128.0, if tick % 2 == 0 { 0.1 } else { 0.116_666_67 }, false)
        })
        .sum();
    assert_eq!(gained, 29);
}

#[test]
fn the_hero_regenerates_by_its_fight_and_the_hostiles_near() {
    let rules = Rules::default();
    let rate = |hero, hostile| rules.regeneration_rate(hero, hostile, false);
    // An NPC at `RegInFight` always, the hero in the fight, a hostile within 350 (#474).
    assert!((rate(false, None) - 36.0).abs() < f32::EPSILON);
    assert!((rate(true, Some(349.0)) - 36.0).abs() < f32::EPSILON);
    // Else `RegEnemyNear` with a hostile within 1,000, `RegNoEnemy` without.
    assert!((rate(true, Some(350.0)) - 48.0).abs() < f32::EPSILON);
    assert!((rate(true, Some(1_000.0)) - 48.0).abs() < f32::EPSILON);
    assert!((rate(true, Some(1_001.0)) - 128.0).abs() < f32::EPSILON);
    assert!((rate(true, None) - 128.0).abs() < f32::EPSILON);
    // With a bow or a crossbow, in the fight within 1,000 (#2914).
    let shooting = |hostile| rules.regeneration_rate(true, hostile, true);
    assert!((shooting(Some(600.0)) - 36.0).abs() < f32::EPSILON);
    assert!((shooting(Some(999.0)) - 36.0).abs() < f32::EPSILON);
    assert!((shooting(Some(1_000.0)) - 48.0).abs() < f32::EPSILON);
    assert!((in_fight_within(false) - 350.0).abs() < f32::EPSILON);
    assert!((in_fight_within(true) - 1_000.0).abs() < f32::EPSILON);
}

#[test]
fn a_kill_earns_the_creatures_experience_by_the_levels() {
    let rules = Rules::default();
    let worth = [20, 5];
    // Of the hero's level, or one above, the whole `a + E·b`.
    assert_eq!(experience_of(worth, 1, 1, &rules), 25);
    assert_eq!(experience_of(worth, 2, 1, &rules), 30);
    // Above `ObereEXPVoll`, less by `ObereEXPVoll/r`: 35 · 1.1/1.2.
    assert_eq!(experience_of(worth, 3, 1, &rules), 32);
    // Below the hero's: at the threshold 0.04, above it `(r − t)/(1 − t)`.
    assert_eq!(experience_of(worth, 2, 5, &rules), 1);
    assert_eq!(experience_of(worth, 3, 5, &rules), 11);
    // Bronze's `ProzExp` and the balance's values.
    let more = Rules {
        experience: [2.0, 0.85, 1.0, 1.1],
        ..Rules::default()
    };
    assert_eq!(experience_of(worth, 1, 1, &more), 50);
    // A blue potion's 0.5 adds half the base before the weighing: 25 · 1.5, then 35 · 1.5
    // times 1.1/1.2.
    assert_eq!(
        experience_with(worth, 1, 1, &rules, (0.5, 0.0), Rank::Common),
        37
    );
    assert_eq!(
        experience_with(worth, 3, 1, &rules, (0.5, 0.0), Rank::Common),
        48
    );
    assert_eq!(
        experience_with(worth, 3, 1, &rules, (0.0, 0.0), Rank::Common),
        32
    );
}

#[test]
fn a_hero_from_level_92_weighs_by_a_threshold_of_its_own() {
    // The original's factors (`opensacred-oracle`'s vectors of `0x551530`, #1454): from level
    // 92 the threshold is `(H − 6)/(H + 9)`, 86/101 at 92, so that a creature of level 80
    // weighs `(89 − 86)/(101 − 86)`, not by `UnterExpAnteil`'s 0.85.
    let levels = (0.85, 1.0, 1.1);
    let near = |level, hero, original: f32| {
        let ours = weighing(level, hero, levels);
        assert!(
            (ours - original).abs() < 1e-6,
            "{level} against {hero}: {ours}, the original's {original}"
        );
    };
    near(80, 92, 0.2);
    near(91, 92, 0.933_333_35);
    near(92, 93, 0.933_333_1);
    near(50, 92, 0.04);
    // Above `ObereEXPVoll`, `ObereEXPVoll/r`.
    near(150, 92, 0.698_742_15);
}

#[test]
fn every_creature_strikes_at_140_per_cent_but_the_wood_elf() {
    assert!((attack_speed(76) - 140.0).abs() < f32::EPSILON);
    assert!((attack_speed(5) - 100.0).abs() < f32::EPSILON);
    let goblin = combat(&a_goblin(), 1, Holds::default(), &[], &Rules::default());
    assert!((goblin.clip_speed() - 1.4).abs() < 1e-6);
}

#[test]
fn every_creature_casts_at_120_per_cent_but_the_wood_elf_at_100() {
    assert!((cast_speed(76) - 120.0).abs() < f32::EPSILON);
    assert!((cast_speed(5) - 100.0).abs() < f32::EPSILON);
    let goblin = combat(&a_goblin(), 1, Holds::default(), &[], &Rules::default());
    assert!((goblin.cast - 120.0).abs() < f32::EPSILON);
    let elf = Base {
        id: 5,
        ..a_goblin()
    };
    let elf = combat(&elf, 1, Holds::default(), &[], &Rules::default());
    assert!((elf.cast - 100.0).abs() < f32::EPSILON);
}

#[test]
fn the_levels_end_at_the_originals_experience() {
    assert_eq!(
        [1, 2, 3, 4, 5, 9, 10].map(level_end),
        [300, 1_200, 3_000, 5_900, 10_200, 49_500, 66_900]
    );
    // The top level's end, one above the original's cap of the experience.
    assert_eq!(level_end(TOP_LEVEL), 2_586_931_600);
    assert_eq!(level_of(299, 1), 1);
    assert_eq!(level_of(300, 1), 2);
    assert_eq!(level_of(1_199, 1), 2);
    assert_eq!(level_of(1_200, 2), 3);
    assert_eq!(level_of(49_500, 3), 10);
    assert_eq!(level_of(u64::MAX, 1), TOP_LEVEL);
}

#[test]
fn a_level_gives_an_attribute_point_and_skill_points_by_the_slots() {
    let rules = Rules::default();
    // A hero of the original's start: its record's two skills held.
    let mut experience = Experience::starting(&hero::Skills {
        held: hero::HELD,
        to_learn: 0,
        ..hero::Skills::default()
    });
    assert!(!experience.add(299, &rules));
    // Level 2: one attribute point, one skill point.
    assert!(experience.add(1, &rules));
    assert_eq!(
        (
            experience.level,
            experience.attribute_points,
            experience.skill_points
        ),
        (2, 1, 1)
    );
    // Level 3: another attribute point, two skill points, a third skill to learn.
    assert!(experience.add(900, &rules));
    assert_eq!(
        (
            experience.level,
            experience.attribute_points,
            experience.skill_points
        ),
        (3, 2, 3)
    );
    assert_eq!(experience.to_learn, 1);
}

#[test]
fn an_attribute_point_spent_raises_the_attribute_and_its_parts() {
    let rules = Rules::default();
    let mut experience = Experience {
        attribute_points: 2,
        ..Experience::default()
    };
    let mut base = Base::of(&recordless(163));
    let before = combat(&base, 1, Holds::default(), &[], &rules);
    assert!(base.raise_attribute(0, &mut experience));
    assert!(base.raise_attribute(0, &mut experience));
    assert!(!base.raise_attribute(0, &mut experience));
    assert_eq!(
        (base.extras, experience.attribute_points),
        ([2, 0, 0, 0, 0, 0], 0)
    );
    // `a0` 27: `A = (a0 + a2)/2` by 1 more, `D = 0.2·a0 + 0.8·a2` by 0.4.
    let after = combat(&base, 1, Holds::default(), &[], &rules);
    assert!(
        (after.attack - before.attack - 1.0).abs() < 1e-4,
        "{after:?}"
    );
    assert!(
        (after.defence - before.defence - 0.4).abs() < 1e-4,
        "{after:?}"
    );
    // The physical multiplier by `e0/BalCharPD`, the most health by `a0 + a3` over `S`: the
    // Dwarf's 133 at level 1 becomes ⌊S^g·52/50·10/31⌋, 138, with a point on each of `a0`
    // and `a3`.
    assert!(after.damage[0][1] > before.damage[0][1]);
    let dwarf = Base {
        attributes: [26, 18, 25, 24, 0, 8],
        ..Base::default()
    };
    let held = Holds::default();
    assert_eq!(hero_health_held(&dwarf, 1, &held, &[], &rules), 133);
    let spent = Base {
        extras: [1, 0, 0, 1, 0, 0],
        ..dwarf
    };
    assert_eq!(hero_health_held(&spent, 1, &held, &[], &rules), 138);
}

#[test]
fn the_items_bonuses_to_the_attributes_raise_the_most_health() {
    let rules = Rules::default();
    // The Dwarf at level 1, `S` 50: an item of 2 to `a0` (815) and 1 to `a3` (818), the
    // most `⌊S^g·53/50·10/31⌋` where the bare base's is 133; one to `a1` (817) changes
    // nothing, and a set's 1 to `a3` adds as an item's does.
    let dwarf = Base {
        attributes: [26, 18, 25, 24, 0, 8],
        ..Base::default()
    };
    let bonus = |effect: u32, value: i16| Bonus {
        condition: 0,
        effect,
        value,
    };
    let mut item = ItemValues::default();
    item.bonuses[0] = bonus(815, 2);
    item.bonuses[1] = bonus(818, 1);
    item.bonuses[2] = bonus(817, 5);
    let held = Holds {
        items: vec![item],
        ..Holds::default()
    };
    let bare = hero_health_held(&dwarf, 1, &Holds::default(), &[], &rules);
    let with = hero_health_held(&dwarf, 1, &held, &[], &rules);
    let s: f64 = 50.0;
    let g = 1.5 + f64::from(HEALTH_EXPONENT) * 10.0;
    assert_eq!(bare, 133);
    assert_eq!(
        f64::from(with),
        (s.powf(g) * 53.0 / 50.0 * 10.0 / 31.0).trunc()
    );
    let mut sets = held.clone();
    sets.sets.attributes[3] = 1.0;
    assert!(hero_health_held(&dwarf, 1, &sets, &[], &rules) > with);
    // A bonus taking an attribute below 0 holds it at 0.
    let mut drain = ItemValues::default();
    drain.bonuses[0] = bonus(815, -100);
    let drained = Holds {
        items: vec![drain],
        ..Holds::default()
    };
    let low = hero_health_held(&dwarf, 1, &drained, &[], &rules);
    assert_eq!(
        f64::from(low),
        (s.powf(g) * 24.0 / 50.0 * 10.0 / 31.0).trunc()
    );
    // A creature's most health takes them as well.
    assert!(
        most_health_held(&dwarf, (1, 0), &held, &[], 1.0, &rules)
            > most_health_held(&dwarf, (1, 0), &Holds::default(), &[], 1.0, &rules)
    );
}

#[test]
fn a_skill_point_raises_a_held_skill_below_the_heros_level() {
    let mut experience = Experience {
        skill_points: 3,
        ..Experience::default()
    };
    let mut base = Base::of(&recordless(163));
    base.skills = slots([12, 25, 0, 0, 0, 0, 0, 0]);
    assert_eq!(skills(&base, 1, true), [(12, 1), (25, 1)]);
    // At level 1 the base is at the hero's level; an empty slot has no skill.
    assert!(!base.raise_skill(0, 1, &mut experience));
    assert!(!base.raise_skill(2, 5, &mut experience));
    assert!(base.raise_skill(0, 3, &mut experience));
    assert!(base.raise_skill(0, 3, &mut experience));
    assert!(!base.raise_skill(0, 3, &mut experience));
    assert_eq!(experience.skill_points, 1);
    assert_eq!(skills(&base, 3, true), [(12, 3), (25, 1)]);
}

#[test]
fn a_skills_effects_list_its_curves_at_its_level() {
    let rules = Rules::default();
    let value = |names: &[&str], value: &str| {
        EffectLine::Value(
            names.iter().map(|&n| n.to_owned()).collect(),
            value.to_owned(),
        )
    };
    // The Seraphim's Magic Lore at 5 and at 6, as the original's window shows them (seen).
    assert_eq!(
        skill_effects(14, 5, 14, false, &rules),
        [
            value(&["1080", "1078"], "+39%"),
            value(&["1080", "1080"], "+39%"),
            value(&["1080", "1079"], "+39%"),
            value(&["1080", "1081"], "+39%"),
        ]
    );
    assert_eq!(
        skill_effects(14, 6, 14, false, &rules)[0],
        value(&["1080", "1078"], "+46%")
    );
    // The parry's by the shield, unsigned; an art's skill and the bow's speed after it.
    assert_eq!(
        skill_effects(9, 1, 1, true, &rules),
        [value(&["1075"], "25%")]
    );
    assert_eq!(
        skill_effects(15, 1, 1, false, &rules),
        [
            value(&["1107", "9414"], "+6%"),
            value(&["tooltip-cast-speed", "9414"], "+6%"),
        ]
    );
    assert_eq!(
        skill_effects(25, 1, 1, false, &rules),
        [value(&["1107", "1147"], "+12%")]
    );
    // Mod-balance factors for Painkiller (842) and Wounds (867).
    assert!((rules.painkiller_factor() - 1.0).abs() < f32::EPSILON);
    assert!((rules.tollwut_factor() - 1.0).abs() < f32::EPSILON);
    let modded = Balance {
        variables: vec![
            BalanceVariable {
                name: "Painkiller".to_owned(),
                offset: 0,
                value: BalanceValue::F32(50.0),
            },
            BalanceVariable {
                name: "TollwutFactor".to_owned(),
                offset: 0,
                value: BalanceValue::F32(1.5),
            },
        ],
        ..Balance::default()
    };
    let modded_rules = Rules::of(Some(&modded));
    assert!((modded_rules.painkiller_factor() - 0.5).abs() < f32::EPSILON);
    assert!((modded_rules.tollwut_factor() - 1.5).abs() < f32::EPSILON);
    // None at level 0 nor of the skill 30.
    assert!(skill_effects(14, 0, 14, false, &rules).is_empty());
    assert!(skill_effects(30, 5, 14, false, &rules).is_empty());
    // The smithing's lines: its item's level, the next's and the cost, 125 % of the smith's
    // price at the level 1, as the price takes it (#1740), where the original prints 1.25 %.
    assert_eq!(
        skill_effects(33, 1, 10, false, &rules)[1..],
        [
            EffectLine::Colon("UI_TOOLTIP_SCHMIEDEN_ITEM".into(), "10".into()),
            EffectLine::Colon("UI_TOOLTIP_SCHMIEDEN_NEXT".into(), "20".into()),
            EffectLine::Colon("UI_TOOLTIP_SCHMIEDEN_COST".into(), "125.00%".into()),
        ]
    );
}

#[test]
fn a_skill_learnt_takes_the_first_empty_slot_and_keeps_the_points_count() {
    let rules = Rules::default();
    let mut base = Base::of(&recordless(163));
    base.skills = slots([12, 25, 0, 0, 0, 0, 0, 0]);
    let mut experience = Experience::default().holding(&base);
    base.learnable = [12, 25, 1, 3, 4, 10, 9, 22, 7, 8, 0, 0, 0, 0, 0, 0];
    // The list less the skills held, the first eight.
    assert_eq!(
        base.learnable_now(rules.offered()),
        [1, 3, 4, 10, 9, 22, 7, 8]
    );
    assert!(!base.learn(1, &mut experience));
    // Level 3 opens a slot.
    assert!(experience.add(1200, &rules));
    assert_eq!(
        (
            experience.level,
            experience.to_learn(),
            experience.skill_points
        ),
        (3, 1, 3)
    );
    let mut unlearnt = experience;
    assert!(base.learn(4, &mut experience));
    assert!(!base.learn(3, &mut experience));
    assert_eq!(base.skills, slots([12, 25, 4, 0, 0, 0, 0, 0]));
    assert_eq!(skills(&base, 3, true), [(12, 1), (25, 1), (4, 1)]);
    assert_eq!(base.learnable_now(rules.offered()), [1, 3, 10, 9, 22, 7, 8]);
    // Level 4 counts the learnt slot as it did the open one: ⌈3/2⌉ more either way.
    assert!(experience.add(level_end(3) - experience.points, &rules));
    assert!(unlearnt.add(level_end(3) - unlearnt.points, &rules));
    assert_eq!((experience.skill_points, unlearnt.skill_points), (5, 5));
}

#[test]
fn the_slots_are_saved_to_the_last_held_and_read_at_any_count_up_to_their_most() {
    let mut base = Base::of(&recordless(1));
    base.skills = slots([12, 25, 0, 4]);
    base.levels = slots([3]);
    let saved = serde_json::to_value(base).unwrap();
    assert_eq!(saved["skills"], serde_json::json!([12, 25, 0, 4]));
    assert_eq!(saved["levels"], serde_json::json!([3]));
    assert_eq!(serde_json::from_value::<Base>(saved.clone()).unwrap(), base);
    // A save of the original's eight slots reads into the first eight.
    let mut eight = saved.clone();
    eight["skills"] = serde_json::json!([12, 25, 0, 4, 0, 0, 0, 7]);
    assert_eq!(
        serde_json::from_value::<Base>(eight).unwrap().skills,
        slots([12, 25, 0, 4, 0, 0, 0, 7])
    );
    // Every slot, and none.
    let mut all = saved.clone();
    all["skills"] = serde_json::json!(vec![1; SLOTS]);
    assert_eq!(
        serde_json::from_value::<Base>(all).unwrap().skills,
        [1; SLOTS]
    );
    let mut none = saved.clone();
    none["levels"] = serde_json::json!([]);
    assert_eq!(
        serde_json::from_value::<Base>(none).unwrap().levels,
        [0; SLOTS]
    );
    assert_eq!(
        serde_json::to_value(Base::default()).unwrap()["skills"],
        serde_json::json!([])
    );
    // One past them is refused.
    let mut more = saved;
    more["skills"] = serde_json::json!(vec![1; SLOTS + 1]);
    let error = serde_json::from_value::<Base>(more)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("invalid length 19, expected at most 18 skill slots"),
        "{error}"
    );
}

#[test]
fn a_skill_given_takes_no_points_and_counts_as_learnt() {
    let rules = Rules::default();
    let mut base = Base::of(&recordless(163));
    base.skills = slots([2, 10, 0, 0, 0, 0, 0, 0]);
    let mut experience = Experience::default().holding(&base);
    // The Dwarf's smithing at 5, Constitution raised to 3, at level 1 with no points.
    assert!(base.give_skill(33, 5, &mut experience));
    assert!(base.give_skill(10, 3, &mut experience));
    assert!(!base.give_skill(0, 1, &mut experience));
    assert_eq!(base.skills, slots([2, 10, 33, 0, 0, 0, 0, 0]));
    assert_eq!(skills(&base, 1, true), [(2, 1), (10, 3), (33, 5)]);
    assert_eq!((experience.skill_points, experience.to_learn()), (0, 0));
    // A base asked below the slot's keeps it.
    assert!(base.give_skill(33, 2, &mut experience));
    assert_eq!(skills(&base, 1, true)[2], (33, 5));
    // The given slot counts in the points as a learnt one: ⌈3/2⌉ at level 2.
    assert!(experience.add(level_end(1), &rules));
    assert_eq!(experience.skill_points, 2);
    // Every slot held, none is given.
    base.skills = std::array::from_fn(|slot| u8::try_from(slot + 1).unwrap());
    assert!(!base.give_skill(30, 1, &mut experience));
}

#[test]
fn the_items_bonuses_raise_the_skills_they_name_and_849_every_one() {
    // The Seraphim's Magic Lore (14) and Weapon Lore (2).
    let mut base = Base::of(&recordless(1));
    base.skills = slots([14, 2, 0, 0, 0, 0, 0, 0]);
    base.attributes = [20, 20, 20, 20, 20, 20];
    let item = |bonuses: &[(u16, u32, i16)]| {
        let mut values = ItemValues::default();
        for (slot, &(condition, effect, value)) in values.bonuses.iter_mut().zip(bonuses) {
            *slot = Bonus {
                condition,
                effect,
                value,
            };
        }
        values
    };
    let items = [
        // Magic Lore +2, a skill not held, and every skill +1.
        item(&[(0, 613, 2), (0, 620, 5), (0, 849, 1)]),
        // Weapon Lore +3 for another class does not hold.
        item(&[(0x0200, 601, 3)]),
        // Weapon Lore by 10 % of the attribute 1 (`a0` grown to 20 + 2 at level 2): 2.
        item(&[(0, 601 | 1 << 16, 10)]),
    ];
    let holding = |items: &[ItemValues]| Holds {
        items: items.to_vec(),
        ..Holds::default()
    };
    let mut bonuses = [1; SLOTS];
    bonuses[..2].copy_from_slice(&[3, 3]);
    assert_eq!(skill_bonuses(&base, 2, &holding(&items)), bonuses);
    assert_eq!(hero_skills(&base, 2, &holding(&items)), [(14, 4), (2, 4)]);
    // A loss is held at 0.
    let cursed = [item(&[(0, 613, -5)])];
    assert_eq!(hero_skills(&base, 2, &holding(&cursed)), [(14, 1), (2, 1)]);
    // A set's skill goes to the slot that holds it, as the items' do (#1727).
    let set = Holds {
        sets: crate::set_bonuses::Stats {
            skills: vec![(2, 3), (20, 5)],
            ..crate::set_bonuses::Stats::default()
        },
        ..holding(&items)
    };
    assert_eq!(hero_skills(&base, 2, &set), [(14, 4), (2, 7)]);
}

#[test]
fn each_difficulty_fades_its_own_outgrown_heros_kills() {
    let row = |i: usize| START_LEVELS[i];
    assert_eq!(start_levels(Difficulty::Bronze, row), Some([60.0, 100.0]));
    assert_eq!(start_levels(Difficulty::Silver, row), Some([100.0, 140.0]));
    assert_eq!(start_levels(Difficulty::Gold, row), Some([140.0, 180.0]));
    assert_eq!(
        start_levels(Difficulty::Platinum, row),
        Some([180.0, 206.0])
    );
    assert_eq!(start_levels(Difficulty::Niobium, row), None);
    let near = |a: f32, b: f32| (a - b).abs() < 1e-6;
    // Silver: whole up to 110, then (141 − H)/31.
    let silver = Rules::at(None, Difficulty::Silver).start_levels;
    assert!(near(fade(110.0, silver), 1.0));
    assert!(near(fade(120.0, silver), 21.0 / 31.0));
    // Gold: (181 − H)/31 above 150.
    let gold = Rules::at(None, Difficulty::Gold).start_levels;
    assert!(near(fade(150.0, gold), 1.0));
    assert!(near(fade(160.0, gold), 21.0 / 31.0));
    // Platinum: (207 − H)/17 above 190, nothing from 207.
    let platinum = Rules::at(None, Difficulty::Platinum).start_levels;
    assert!(near(fade(190.0, platinum), 1.0));
    assert!(near(fade(200.0, platinum), 7.0 / 17.0));
    assert!(near(fade(210.0, platinum), 0.0));
    // Niobium: no fade.
    assert!(near(
        fade(216.0, Rules::at(None, Difficulty::Niobium).start_levels),
        1.0
    ));
    // A silver hero of 80 earns its whole, where a bronze one's fades.
    let worth = [52, 48];
    assert!(
        experience_of(worth, 80, 80, &Rules::at(None, Difficulty::Silver))
            > experience_of(worth, 80, 80, &Rules::default())
    );
}

/// The template 29 of `wpmod.bin`, of the daggers 1712 and others (docs/re/items.md).
fn dagger_template() -> WeaponModifier {
    let mut words = vec![
        1764, 1728, 1774, 1712, 0, 4, 50, 10, 100, 64, 77, 8, 23, 36, 8, 23, 36, 0, 23, 36, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 100, 20, 80, 0, 15, 25, 1, 0,
    ];
    words.resize(53, 0);
    WeaponModifier {
        id: 29,
        words,
        entries: Vec::new(),
    }
}

/// The words from `+4` of the Seraphim's weapon of her template, the record 7901 (docs/02 §9):
/// physical damage 21 to 23 (`+0x1C`, `+0x24`), `A` 5 and `D` 2 (`+0x2C`, `+0x2E`), the
/// effects 811 and 812 of the values 14 and 2 in its first two bonus slots (`+0x4A`, `+0x6A`);
/// a poison resistance of 12 too.
fn blade() -> Vec<u16> {
    let mut words = vec![0; 63];
    for (offset, value) in [
        // A bronze socket and a gold one.
        (0x0C, 0x0301),
        (0x1C, 21),
        (0x24, 23),
        (0x2C, 5),
        (0x2E, 2),
        (0x38, 12),
        (0x4A, 811),
        (0x4E, 812),
        (0x6A, 14),
        (0x6C, 2),
    ] {
        words[(offset - 4) / 2] = value;
    }
    words
}

mod scaling;
