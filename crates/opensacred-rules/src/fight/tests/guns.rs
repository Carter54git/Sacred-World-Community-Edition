//! Tests of the guns' fall-off of a strike's sum by its distance (docs/re/fight.md, "A strike's resolution").

use opensacred_data::tables::{BalanceValue, BalanceVariable};

use super::*;

/// The values of a weapon of the family `family`.
fn of_family(family: u8) -> Option<ItemValues> {
    Some(ItemValues {
        family,
        ..ItemValues::default()
    })
}

#[test]
fn a_guns_shot_falls_off_beyond_its_range_as_the_originals_did() {
    let rules = Rules::default();
    let musket = [None, of_family(MUSKETS_FAMILY)];
    let pistol = [None, of_family(PISTOLS_FAMILY)];
    let near = |[right, left]: [f64; 2], factor: f64| (right - factor).abs() < 1e-4 && left == 1.0;
    // The Dwarf's musket struck whole from 143 and within `RifleRange`, from 675 for 0.5714 of
    // his sum and from 805 for 0.458 of it; the pistol from 675 for 0.2857 (docs/re/fight.md,
    // "A strike's resolution").
    assert_eq!(rules.gun_falloff(&musket, 143.0), [1.0; 2]);
    assert_eq!(rules.gun_falloff(&musket, 450.0), [1.0; 2]);
    assert!(near(rules.gun_falloff(&musket, 675.0), 0.5714));
    assert!(near(rules.gun_falloff(&musket, 805.0), 0.4580));
    assert!(near(rules.gun_falloff(&musket, 1_500.0), 0.2222));
    assert_eq!(rules.gun_falloff(&pistol, 300.0), [1.0; 2]);
    assert!(near(rules.gun_falloff(&pistol, 450.0), 0.5));
    assert!(near(rules.gun_falloff(&pistol, 675.0), 0.2857));
    // The distance rounded to the nearest whole first.
    assert_eq!(rules.gun_falloff(&musket, 450.4), [1.0; 2]);
    assert!(near(rules.gun_falloff(&musket, 450.6), 450.0 / 451.5));
    // The right hand's factor, then the left's; any other family's, or an empty hand's, 1.
    let both = rules.gun_falloff(
        &[of_family(MUSKETS_FAMILY), of_family(PISTOLS_FAMILY)],
        675.0,
    );
    assert!((both[0] - 300.0 / 1_050.0).abs() < 1e-9 && (both[1] - 450.0 / 787.5).abs() < 1e-9);
    for family in [0, 29, 32] {
        assert_eq!(
            rules.gun_falloff(&[of_family(family), of_family(family)], 1_500.0),
            [1.0; 2]
        );
    }
    assert_eq!(rules.gun_falloff(&[None, None], 1_500.0), [1.0; 2]);
}

#[test]
fn the_guns_fall_off_weighs_a_shot_and_a_rundum_a_hardhit_or_an_attacke() {
    assert!(falls_off(None, true));
    assert!(!falls_off(None, false));
    // The Dwarf's `Rundum`, `Hardhit` and `Attacke`, the generic ones, another class's `Hardhit`.
    for art in [1078, 1079, 1080, 1000, 1001, 1002, 1091] {
        assert!(falls_off(Some(art), false), "{art}");
    }
    // A kick, the Dwarf's cannon, the Gladiator's jump and the arts beside the generic ones: none,
    // whether the strike is a shot or not.
    for art in [1093, 1087, 1003, 999, 1009] {
        assert!(!falls_off(Some(art), true), "{art}");
    }
}

#[test]
fn the_guns_ranges_and_fall_offs_are_the_balances() {
    let variables = [
        ("HandGunRange", 100.0),
        ("HandGunFalloff", 1.0),
        ("RifleRange", 200.0),
        ("RifleFalloff", 3.0),
    ]
    .map(|(name, value)| BalanceVariable {
        name: name.to_owned(),
        offset: 0,
        value: BalanceValue::F32(value),
    });
    let balance = Balance {
        variables: variables.to_vec(),
        ..Balance::default()
    };
    let rules = Rules::at(Some(&balance), Difficulty::Bronze);
    assert_eq!(rules.gun_range_falloff(PISTOLS_FAMILY), Some((100.0, 1.0)));
    assert_eq!(rules.gun_range_falloff(MUSKETS_FAMILY), Some((200.0, 3.0)));
    assert_eq!(rules.gun_range_falloff(0), None);
    // 100/(100·1 + 100) and 200/(0·3 + 200) at 200; 200/(100·3 + 200) at 300.
    assert_eq!(
        rules.gun_falloff(
            &[of_family(MUSKETS_FAMILY), of_family(PISTOLS_FAMILY)],
            200.0
        ),
        [0.5, 1.0]
    );
    assert_eq!(
        rules.gun_falloff(&[None, of_family(MUSKETS_FAMILY)], 300.0),
        [0.4, 1.0]
    );
}

#[test]
fn the_guns_fall_off_takes_the_sum_after_the_doom_and_the_hold_at_1() {
    struct NoRoll;
    impl Dice for NoRoll {
        fn below(&mut self, _: u32) -> u32 {
            unreachable!("a blow of no gold and no stun rolls nothing")
        }
    }
    let fallen = |sum, doom, falloff| {
        let blow = Blow {
            doom,
            falloff,
            ..Blow::default()
        };
        taken(sum, blow, &mut NoRoll).0
    };
    // The Dwarf's musket from 675: 10.46 times 450/787.5, 5.98, struck for 6.
    assert_eq!(fallen(10.46, 1.0, [450.0 / 787.5, 1.0]), 6);
    // After the doom: 10.4 times 2, then a half: 10.4, rounded 10.
    assert_eq!(fallen(10.4, 2.0, [0.5, 1.0]), 10);
    // Both hands' factors: 10 times a half twice, 2.5, rounded a half up.
    assert_eq!(fallen(10.0, 1.0, [0.5, 0.5]), 3);
    // Below the hold at 1 again: 0.5 held at 1, then a quarter, rounded down to nothing.
    assert_eq!(fallen(0.5, 1.0, [0.25, 1.0]), 0);
    // A factor of 1 changes nothing.
    assert_eq!(fallen(10.4, 1.0, [1.0, 1.0]), 10);
}
