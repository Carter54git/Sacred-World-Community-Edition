//! Tests of the fixed amounts that a creature earns of a kill: a player's hero's, and the Underworld's hunted ones' (docs/re/fight.md, "The hero's levels").

use super::*;

/// A class-10 killer of `level` that passes the gates, of no flag, on `difficulty`.
fn paid(level: u32, difficulty: Difficulty) -> u32 {
    hero_killers_experience((HERO_KILLERS_CLASS, level, 0), (false, true), difficulty)
}

#[test]
fn a_killer_of_the_class_10_earns_a_third_of_its_levels_span_by_the_difficulty_and_500() {
    // Seen: a flying lizard of level 4 earned 1,466 of the Seraphim on bronze,
    // `⌊(5,900 − 3,000)/3⌋ + 500`.
    assert_eq!(paid(4, Difficulty::Bronze), 1_466);
    assert_eq!(paid(4, Difficulty::Silver), 966 * 2 + 500);
    assert_eq!(paid(4, Difficulty::Niobium), 966 * 5 + 500);
    // At level 1 the level before ends at 0.
    assert_eq!(paid(1, Difficulty::Bronze), 100 + 500);
    assert_eq!(paid(2, Difficulty::Gold), 300 * 3 + 500);
    // Its marks but those of the gates pay in full: a boss's `0x80000`.
    assert_eq!(
        hero_killers_experience((10, 4, 0x8_0000), (false, true), Difficulty::Bronze),
        1_466
    );
}

#[test]
fn a_killer_of_another_class_earns_nothing_and_one_that_fails_a_gate_earns_1() {
    assert_eq!(
        hero_killers_experience((9, 4, 0), (false, true), Difficulty::Bronze),
        0
    );
    assert_eq!(
        hero_killers_experience((11, 4, 0), (false, true), Difficulty::Bronze),
        0
    );
    for flags in [
        crate::casts::RAISED,
        crate::minds::FOLLOWS,
        crate::minds::ESCORTED,
    ] {
        assert_eq!(
            hero_killers_experience((10, 4, flags), (false, true), Difficulty::Bronze),
            1,
            "{flags:#x}"
        );
    }
    assert_eq!(
        hero_killers_experience((10, 4, 0), (true, true), Difficulty::Bronze),
        1
    );
    assert_eq!(
        hero_killers_experience((10, 4, 0), (false, false), Difficulty::Bronze),
        1
    );
}

/// What a hunter of `killer` of `level`, of no flag, earns of a victim of `victim` on bronze.
fn hunt(killer: u32, level: u32, victim: u32) -> Option<u32> {
    hunters_experience(
        (killer, level, 0, false),
        (victim, 0, false),
        true,
        Difficulty::Bronze,
    )
}

#[test]
fn an_underworld_hunter_earns_a_quarter_of_its_levels_span_of_its_hunted_one() {
    // `⌊(5,900 − 3,000)/4⌋ + 500` at level 4.
    for killer in crate::minds::UNDERWORLD_HUNTERS {
        for victim in crate::minds::UNDERWORLD_HUNTED {
            assert_eq!(hunt(killer, 4, victim), Some(725 + 500));
        }
    }
    assert_eq!(hunt(189, 1, 188), Some(75 + 500));
    assert_eq!(
        hunters_experience(
            (334, 4, 0x8_0000, false),
            (245, 0, false),
            true,
            Difficulty::Niobium
        ),
        Some(725 * 5 + 500)
    );
    // Another pair, or the pair the other way about, takes the kill's reckoning.
    assert_eq!(hunt(188, 4, 189), None);
    assert_eq!(hunt(189, 4, 190), None);
    assert_eq!(hunt(190, 4, 188), None);
}

#[test]
fn a_hunter_or_its_hunted_one_that_fails_a_gate_takes_the_kills_reckoning() {
    let gated = |(flags, follows), (victim_flags, victim_follows), foe| {
        hunters_experience(
            (189, 4, flags, follows),
            (188, victim_flags, victim_follows),
            foe,
            Difficulty::Bronze,
        )
    };
    for flags in [
        crate::casts::RAISED,
        crate::minds::FOLLOWS,
        crate::minds::ESCORTED,
    ] {
        assert_eq!(gated((flags, false), (0, false), true), None, "{flags:#x}");
        assert_eq!(gated((0, false), (flags, false), true), None, "{flags:#x}");
    }
    assert_eq!(gated((0, true), (0, false), true), None);
    assert_eq!(gated((0, false), (0, true), true), None);
    assert_eq!(gated((0, false), (0, false), false), None);
}
