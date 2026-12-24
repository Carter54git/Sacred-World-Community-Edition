use std::collections::HashSet;

use super::*;

mod dodging;

#[test]
fn melee_substate_2_or_3_tracks_stepped_and_in_flight_while_fighting() {
    let mut mind = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (76, 2));
    assert!(!mind.melee_substate_2_or_3());
    mind.stepped = true;
    assert!(!mind.melee_substate_2_or_3());
    mind.fighting = true;
    assert!(mind.melee_substate_2_or_3());
    mind.stepped = false;
    assert!(!mind.melee_substate_2_or_3());
    mind.in_flight = true;
    assert!(mind.melee_substate_2_or_3());
    mind.fighting = false;
    assert!(!mind.melee_substate_2_or_3());
}

#[test]
fn a_heros_attack_is_its_first_four_times_in_five() {
    // One clip or none, no roll.
    for count in [0, 1] {
        assert_eq!(hero_attack(count, 0.0, || panic!("no second roll")), 0);
    }
    // Above 0.2 the first, without the second roll.
    assert_eq!(hero_attack(5, 0.21, || panic!("no second roll")), 0);
    assert_eq!(hero_attack(5, 1.0, || panic!("no second roll")), 0);
    // At most 0.2 one of the others by the second roll, the last held at its end.
    assert_eq!(hero_attack(5, 0.2, || 0.0), 1);
    assert_eq!(hero_attack(5, 0.0, || 0.249), 1);
    assert_eq!(hero_attack(5, 0.1, || 0.25), 2);
    assert_eq!(hero_attack(5, 0.1, || 0.999), 4);
    assert_eq!(hero_attack(5, 0.1, || 1.0), 4);
    assert_eq!(hero_attack(2, 0.1, || 0.999), 1);
    assert_eq!(hero_attack(3, 0.1, || 0.5), 2);
}

#[test]
fn some_types_strike_by_a_fixed_slot() {
    for kind in [315, 689, 690] {
        assert_eq!(fixed_attack_slot(kind, 0), Some(84));
        assert_eq!(fixed_attack_slot(kind, 4), Some(84));
        assert_eq!(fixed_attack_slot(kind, 1), None);
        assert_eq!(fixed_attack_slot(kind, 3), None);
    }
    for kind in [52, 74, 88, 100, 103] {
        assert_eq!(fixed_attack_slot(kind, 2), Some(80));
    }
    assert_eq!(fixed_attack_slot(73, 1), Some(79));
    for kind in [51, 53, 72, 99, 104, 314, 316, 688, 691] {
        assert_eq!(fixed_attack_slot(kind, 0), None, "{kind}");
    }
    for slot in [84, 80, 79] {
        assert!(FIXED_ATTACK_SLOTS.contains(&slot));
    }
}

#[test]
fn a_knock_passes_a_casters_deadline_and_the_roar_writes_its_slide_there() {
    // docs/re/ai.md, "The casters' deadline", "The field's other uses".
    let mut caster = Mind::new(Spot::default(), 0x1, (true, false), None, SPEEDS, (76, 2));
    // Made with its deadline passed, in the run's first second too.
    assert_eq!(caster.cast_deadline, casts::NO_DEADLINE);
    assert!(casts::deadline_passed(caster.cast_deadline, 0.5));
    // Knocked back, held or not, its deadline ahead is passed.
    caster.cast_deadline = 500.0;
    caster.knocked(0.0);
    assert_eq!(caster.cast_deadline, casts::NO_DEADLINE);
    caster.cast_deadline = 500.0;
    caster.knocked_unheld();
    assert_eq!(caster.cast_deadline, casts::NO_DEADLINE);
    // The roar of the level 1, 52 + 4, not knocking it: it waits until the clock passes 56 itself.
    caster.roared(56);
    assert!(!casts::deadline_passed(caster.cast_deadline, 56.9));
    assert!(casts::deadline_passed(caster.cast_deadline, 57.0));
}

#[test]
fn a_minds_deadline_moves_with_the_real_clock_and_a_save_keeps_it() {
    let mut mind = Mind::new(
        Spot::new(10.0, 20.0),
        0x1,
        (false, true),
        None,
        [70.0, 180.0],
        (76, 2),
    );
    mind.cast_deadline = 130.5;
    // A save keeps it from the save's time, 100 s, and a load at 7 s puts it 30.5 s ahead.
    mind.rebase(-100.0);
    assert!((mind.cast_deadline - 30.5).abs() < 1e-9);
    let bytes = serde_json::to_vec(&mind).unwrap();
    let mut back: Mind = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(back, mind);
    back.rebase(7.0);
    assert!((back.cast_deadline - 37.5).abs() < 1e-9);
}

#[test]
fn a_riders_mind_is_saved_as_the_older_saves_hold_it_and_read_from_them() {
    let mut rider = Mind::new(
        Spot::default(),
        1,
        (false, false),
        None,
        [70.0, 180.0],
        (BLACK_RIDER, 5),
    );
    rider.rides = true;
    let mut saved = serde_json::to_value(&rider).unwrap();
    // The `Option<bool>` of the saves before it: some for a rider, its boolean read by nothing.
    assert_eq!(saved["rides"], serde_json::json!(false));
    assert_eq!(
        serde_json::from_value::<Mind>(saved.clone()).unwrap(),
        rider
    );
    saved["rides"] = serde_json::json!(true);
    assert!(serde_json::from_value::<Mind>(saved.clone()).unwrap().rides);
    saved["rides"] = serde_json::Value::Null;
    assert!(!serde_json::from_value::<Mind>(saved).unwrap().rides);
}

#[test]
fn the_dwarfs_sword_strike_opens_at_its_share_of_the_rate() {
    assert!((strike_clip_share(8, 2, true) - 0.65).abs() < f32::EPSILON);
    // Chained, of another class or another type, at the whole rate.
    assert!((strike_clip_share(8, 2, false) - 1.0).abs() < f32::EPSILON);
    assert!((strike_clip_share(8, 1, true) - 1.0).abs() < f32::EPSILON);
    assert!((strike_clip_share(2, 2, true) - 1.0).abs() < f32::EPSILON);
}

#[test]
fn a_strikes_and_a_shots_clips_blend_over_their_blend_over_the_rate() {
    // docs/re/fight.md, "The strikes' blends" and "At range: the AI's state 8".
    use crate::arts::{Bolt, clip_blend};
    let near = |seconds: f32, expected: f32| (seconds - expected).abs() < 1e-3;
    // A goblin's strike at 1.0 over 0.2 s, the skeleton warrior's at 1.4 over 0.179 s and its
    // chained ones over 0.143 s, the Seraphim's first at 1.54 over 0.162 s, the Dwarf's
    // two-handed at 0.65 over 0.2 s.
    assert!(near(clip_blend(strike_blend(true), 1.0), 0.2));
    assert!(near(clip_blend(strike_blend(true), 1.4), 0.179));
    assert!(near(clip_blend(strike_blend(false), 1.4), 0.143));
    assert!(near(clip_blend(strike_blend(true), 1.54), 0.162));
    assert!(near(clip_blend(strike_blend(true), 0.65), 0.2));
    // A shot at 2.8 over 0.089 s, at 1.4 over 0.179 s; the railgun's at 1.0 over 0.1 s, the
    // BFG's as a plain shot's.
    assert!(near(clip_blend(shot_blend(None, false, false), 2.8), 0.089));
    assert!(near(clip_blend(shot_blend(None, false, false), 1.4), 0.179));
    assert!(near(
        clip_blend(shot_blend(Some(Bolt::Railgun), false, false), 1.0),
        0.1
    ));
    assert!(near(shot_blend(Some(Bolt::Bfg), false, false), 0.25));
    // A gun's in its shooter's stance as a plain shot's, out of it none; a bolt's whatever.
    assert!(near(shot_blend(None, true, true), 0.25));
    assert!(shot_blend(None, true, false).abs() < f32::EPSILON);
    assert!(near(shot_blend(Some(Bolt::Railgun), true, false), 0.1));
}
use crate::spawning::Rng;
use crate::ways::{CRITTER, HOSTILE, constructed};

#[test]
fn a_creature_sees_the_hero_near_it_and_before_it_on_the_screen() {
    // The original's orc champion of quest 43, probed as its sight ran (#2475): about 19.5°
    // between its heading and the hero on the screen's plane.
    let here = Spot::new(154_154.0, 170_807.0);
    let heading = Spot::new(0.0, -124.0);
    assert!(sees(here, heading, Spot::new(154_261.0, 170_629.0)));
    // Behind it, and beyond the box along x or y.
    assert!(!sees(here, heading, Spot::new(154_154.0, 171_000.0)));
    assert!(!sees(
        here,
        heading,
        Spot::new(154_154.0 + 600.0, 170_807.0)
    ));
    assert!(!sees(
        here,
        heading,
        Spot::new(154_154.0, 170_807.0 - 400.0)
    ));
    // Just within the angle, either way round.
    let east = Spot::new(1.0, -1.0);
    assert!(sees(Spot::default(), east, Spot::new(100.0, -100.0)));
    assert!(!sees(Spot::default(), east, Spot::new(-100.0, 100.0)));
    assert!(sees(Spot::default(), east, Spot::new(100.0, 40.0)));
    assert!(!sees(Spot::default(), east, Spot::new(100.0, 70.0)));
}

#[test]
fn the_heros_look_wakes_for_its_sight_the_hostile_of_bit_0_near_and_the_peaceful() {
    // A hostile creature of the bit 0 through the look's gate, not fighting.
    assert!(look_wakes(true, (0x1, false), 799.0, (false, false, true)));
    assert!(!look_wakes(true, (0x1, false), 800.0, (false, false, true)));
    assert!(look_wakes(true, (0x1, false), 400.0, (true, false, true)));
    assert!(!look_wakes(true, (0x1, false), 401.0, (true, false, true)));
    assert!(!look_wakes(
        true,
        (0x4000, false),
        100.0,
        (false, false, true)
    ));
    assert!(!look_wakes(true, (0x1, true), 100.0, (false, false, true)));
    assert!(!look_wakes(true, (0x1, false), 100.0, (false, true, true)));
    // One not hostile within the look's range, the hero held or not, while the hero's AI's
    // state is 0; the hostile one's gate asks it not.
    assert!(look_wakes(
        false,
        (0, false),
        RANGE - 1.0,
        (true, true, true)
    ));
    assert!(!look_wakes(false, (0, false), RANGE, (false, false, true)));
    assert!(!look_wakes(false, (0, false), 500.0, (false, false, false)));
    assert!(look_wakes(true, (0x1, false), 500.0, (false, false, false)));
}

#[test]
fn the_heros_look_wakes_a_peaceful_creature_only_while_the_heros_ai_state_is_0() {
    // docs/re/ai.md, "Dormant and awake": a townsperson 600 off, the look passing over it while
    // the hero's AI's state is not 0, its wake giving it its timer's period.
    let mut rng = Rng::of(48, 38, 4);
    let mut think = |mind: &mut Mind, hero_idle| {
        let senses = Senses {
            hero_idle,
            ..sensing(600.0, 0.0, (true, false, false))
        };
        mind.think(&senses, |_| true, || false, |_| true, &mut rng)
    };
    let townsperson = Mind::new(
        Spot::default(),
        TOWNSFOLK,
        (false, false),
        None,
        SPEEDS,
        (100, 3),
    );
    let mut passed = townsperson.clone();
    assert!((0..50).all(|_| think(&mut passed, false) == Thought::default()));
    assert!(passed.dormant(false));
    let mut woken = townsperson;
    think(&mut woken, true);
    assert!(!woken.dormant(false) && woken.clock == woken.period);
    // A hostile thief of bit 0 within the gate is woken to its take-up whatever the hero does.
    let mut thief = Mind::new(Spot::default(), 0x1, (false, false), None, SPEEDS, (640, 3));
    assert!(think(&mut thief, false).attacks);
}

#[test]
fn the_looks_gate_takes_the_rounded_distance_below_800_standing_and_up_to_400_walking() {
    // docs/re/ai.md, "Dormant and awake": seen passing at 798 and failing at 801 with the hero
    // standing, passing at 400 and failing at 404 with her walking.
    assert!(passes_gate(798.0, false, false));
    assert!(passes_gate(799.4, false, false));
    assert!(!passes_gate(799.6, false, false));
    assert!(!passes_gate(801.0, false, false));
    assert!(passes_gate(400.0, true, false));
    assert!(passes_gate(400.4, true, false));
    assert!(!passes_gate(400.6, true, false));
    assert!(!passes_gate(404.0, true, false));
    // Walking, the hero passes none from 401 to 800 that it passes standing.
    assert!(passes_gate(600.0, false, false) && !passes_gate(600.0, true, false));
    // Held, none at all.
    assert!(!passes_gate(100.0, false, true));
    assert!(!passes_gate(100.0, true, true));
}

const SPEEDS: [f32; 2] = [70.0, 140.0];
/// The goblin warrior's type, of the default size.
const GOBLIN: u32 = 76;

#[test]
fn a_riding_black_rider_charges_through_the_hero_and_rides_away() {
    let mut mind = Mind::new(
        Spot::default(),
        1,
        (false, false),
        None,
        SPEEDS,
        (BLACK_RIDER, 5),
    );
    mind.rides = true;
    let mut dice = Rng::of(1, 2, 2288);
    let (hero, far, near) = (
        Spot::new(0.0, 0.0),
        Spot::new(500.0, 0.0),
        Spot::new(100.0, 0.0),
    );
    // Standing, it charges in one case of eleven, sooner or later; moving, never.
    assert_eq!(mind.charges((far, hero), true, 130.0, &mut dice), None);
    let started = (0..200)
        .find_map(|_| mind.charges((far, hero), false, 130.0, &mut dice))
        .expect("a charge");
    assert_eq!(
        started,
        Pursues::Charges {
            to: hero,
            again: false
        }
    );
    // Far, it runs on at the hero; within the reach less 15, it strikes in passing and rides
    // 400 beyond the hero.
    assert!(matches!(
        mind.charges((far, hero), true, 130.0, &mut dice),
        Some(Pursues::Charges { .. })
    ));
    let Some(Pursues::Passes { to }) = mind.charges((near, hero), true, 130.0, &mut dice) else {
        panic!("a strike in passing");
    };
    assert!((to.length() - 400.0).abs() < 0.1 && to.x < 0.0, "{to:?}");
    // Riding away within 300 it rides on; stopped there, another leg.
    assert_eq!(mind.charges((near, hero), true, 130.0, &mut dice), None);
    assert!(matches!(
        mind.charges((near, hero), false, 130.0, &mut dice),
        Some(Pursues::RidesAway { .. })
    ));
    // Its last leg ridden, its charge ends, the step's counter `+0x12B` that keeps its counts
    // at 0 (#4583).
    mind.charge = Charge::Away(CHARGE_LEGS);
    mind.mirrors = 3;
    assert_eq!(mind.charges((near, hero), false, 130.0, &mut dice), None);
    assert_eq!((mind.charge, mind.mirrors), (Charge::None, 0));
}

#[test]
fn a_creature_goes_home_only_far_from_it_and_from_the_hero_in_another_sector() {
    let thief = |level| {
        let mut mind = Mind::new(at(0.0, 0.0), 0x1, (true, true), None, SPEEDS, (313, 14));
        assert!(mind.sent_at());
        mind.level = level;
        mind
    };
    let full = Some((42, 42));
    // Of the hero's level, 3,000 from home: never; 6,000: it goes, the hero 600 off.
    assert!(!thief(1).leash(at(3_000.0, 0.0), (600.0, 1), (true, true), full));
    assert!(thief(1).leash(at(6_000.0, 0.0), (600.0, 1), (true, true), full));
    // Not in melee, nor in its home's sector, nor wounded.
    assert!(!thief(1).leash(at(6_000.0, 0.0), (200.0, 1), (true, true), full));
    assert!(!thief(1).leash(at(6_000.0, 0.0), (600.0, 1), (false, true), full));
    assert!(!thief(1).leash(at(6_000.0, 0.0), (600.0, 1), (true, true), Some((30, 42))));
    // Nor one of a master, whatever its flags (`+0x251`).
    assert!(!thief(1).leash(at(6_000.0, 0.0), (600.0, 1), (true, false), full));
    // More than 3 levels above the hero, 3,000 from home: it goes; 3 above, not.
    assert!(thief(5).leash(at(3_000.0, 0.0), (600.0, 1), (true, true), full));
    assert!(!thief(4).leash(at(3_000.0, 0.0), (600.0, 1), (true, true), full));
    // Farther than 2,500 and 5,000: at either, it stays.
    assert!(!thief(5).leash(at(2_500.0, 0.0), (600.0, 1), (true, true), full));
    assert!(!thief(1).leash(at(5_000.0, 0.0), (600.0, 1), (true, true), full));
    // Gone, it fights no more.
    let mut gone = thief(1);
    assert!(gone.leash(at(6_000.0, 0.0), (600.0, 1), (true, true), full));
    assert!(!gone.fighting());
    // At range the leash holds none: it gives up beyond 2,000 of its target alone (#4377).
    let mut archer = thief(5);
    archer.ranged = true;
    assert!(!archer.leash(at(6_000.0, 0.0), (600.0, 1), (true, true), full));
    assert!(archer.fighting());
}

#[test]
fn a_creature_comes_on_and_steps_back_at_a_run_in_29_cases_of_33_one_of_class_5_in_7_of_11() {
    let mut rng = Rng::of(1, 2, 2489);
    let share = |runs: &mut dyn FnMut(&mut Rng) -> bool, rng: &mut Rng| {
        let runs = (0..20_000).filter(|_| runs(rng)).count();
        runs as f64 / 20_000.0
    };
    let thief = Mind::new(at(0.0, 0.0), 0x1, (true, true), None, SPEEDS, (313, 14));
    let undead = Mind::new(at(0.0, 0.0), 0x1, (true, true), None, SPEEDS, (32, 5));
    for mind in [&thief, &undead] {
        let expected = if mind.class == 5 {
            7.0 / 11.0
        } else {
            29.0 / 33.0
        };
        let comes_on = share(&mut |rng: &mut Rng| mind.comes_on_runs(rng), &mut rng);
        assert!((comes_on - expected).abs() < 0.015, "{comes_on}");
        // Its step back keeps the come-on's gait (#4421).
        let steps_back = share(&mut |rng: &mut Rng| mind.steps_back_runs(rng), &mut rng);
        assert!((steps_back - expected).abs() < 0.015, "{steps_back}");
    }
    // Its band near the target at a run but for class 5.
    assert!(thief.keeps_band_runs(200.0, &mut rng));
    assert!(!undead.keeps_band_runs(200.0, &mut rng));
    // From the band's near edge on, as it comes on: here at a walk, its rolls 0 and 0.
    assert!(!thief.keeps_band_runs(casts::BAND_NEAR, &mut Rolls(vec![0, 0])));
}

#[test]
fn a_creature_of_either_standing_flag_stands_by_its_flags() {
    let of = |flags| Mind::new(at(0.0, 0.0), flags, (true, true), None, SPEEDS, (313, 14));
    assert!(of(0x800).stands_by_flags());
    assert!(of(0x1000).stands_by_flags());
    assert!(!of(0x400).stands_by_flags());
}

/// An archer of the heroes' class decides as any, and then shoots from wherever it stands,
/// walking or not, with no line, near or beyond 2,000 (`0x4DC5FC`, #4403).
#[test]
fn an_archer_of_the_heroes_class_shoots_from_anywhere_after_its_decision() {
    let mut rng = Rng::of(34, 3, 1);
    let hero_kind = || {
        let mut archer = archer();
        archer.class = HEROES_CLASS;
        archer
    };
    let mut deciding = hero_kind();
    assert_eq!(
        deciding.pursue(&at_range(705.0, None), || false, &mut rng),
        None
    );
    let walking = Some(Walking {
        target: at(-900.0, 0.0),
        next: at(-900.0, 0.0),
        comes_on: true,
        runs: true,
    });
    for (d, walk) in [
        (705.0, None),
        (120.0, None),
        (120.0, walking),
        (1080.0, None),
        (2500.0, None),
    ] {
        let mut archer = hero_kind();
        archer.deciding = false;
        let next = archer.pursue(&at_range(d, walk), || false, &mut rng);
        assert!(
            matches!(next, Some(Pursues::Shoots { .. })),
            "{d}: {next:?}"
        );
    }
    // While its shot plays it waits.
    let mut archer = hero_kind();
    archer.deciding = false;
    let striking = Pursuit {
        striking: true,
        ..at_range(705.0, None)
    };
    assert_eq!(archer.pursue(&striking, || false, &mut rng), None);
}

#[test]
fn a_riding_archer_decides_as_any_and_shoots_nearer_than_800_whatever_its_walk_and_line() {
    let mut rng = Rng::of(48, 22, 1);
    let riding = || {
        let mut rider = archer();
        rider.creature = BLACK_RIDER;
        rider.rides = true;
        rider
    };
    // Deciding from 250 to 650 it shoots at once; elsewhere it orders nothing in that tick.
    for d in [250.0, 593.0, 650.0] {
        let mut rider = riding();
        assert!(matches!(
            rider.pursue(&at_range(d, None), || false, &mut rng),
            Some(Pursues::Shoots { .. })
        ));
    }
    let mut rider = riding();
    assert_eq!(
        rider.pursue(&at_range(705.0, None), || false, &mut rng),
        None
    );
    // At the next tick nearer than 800 it shoots, walking or not, with no line, and never
    // backs off nor goes round.
    let walking = Some(Walking {
        target: at(-900.0, 0.0),
        next: at(-900.0, 0.0),
        comes_on: true,
        runs: true,
    });
    for (d, walk) in [
        (705.0, None),
        (705.0, walking),
        (120.0, None),
        (799.0, None),
    ] {
        let mut rider = riding();
        rider.deciding = false;
        let next = rider.pursue(&at_range(d, walk), || false, &mut rng);
        assert!(
            matches!(next, Some(Pursues::Shoots { .. })),
            "{d}: {next:?}"
        );
    }
    // At 800 it takes any archer's moves: without a line, the going round.
    let mut rider = riding();
    rider.deciding = false;
    assert!(matches!(
        rider.pursue(&at_range(800.0, None), || false, &mut rng),
        Some(Pursues::GoesRound { .. })
    ));
    // Beyond 800 it comes on at a run; beyond 2,000 it gives up.
    let mut rider = riding();
    rider.deciding = false;
    assert_eq!(
        rider.pursue(&at_range(1080.0, None), || true, &mut rng),
        Some(Pursues::ComesOn {
            runs: true,
            within: COMES_WITHIN
        })
    );
    let mut rider = riding();
    rider.deciding = false;
    assert_eq!(
        rider.pursue(&at_range(2001.0, None), || true, &mut rng),
        Some(Pursues::GivesUp)
    );
    // After a shot it decides again, as any archer: no ride round the hero.
    let mut rider = riding();
    rider.pursue(&at_range(593.0, None), || true, &mut rng);
    assert!(matches!(
        rider.pursue(&at_range(593.0, None), || true, &mut rng),
        Some(Pursues::Shoots { .. })
    ));
    // Attacked from near it goes to melee as any archer, in one case of two as it decides.
    let switched = (0..200)
        .filter(|_| {
            let mut rider = riding();
            matches!(
                rider.pursue(&attacked(190.0), || true, &mut rng),
                Some(Pursues::ToMelee(Some(_)))
            )
        })
        .count();
    assert!((60..140).contains(&switched), "{switched}");
}

#[test]
fn the_animals_flags_are_their_two_bits() {
    assert_eq!(WILDS, WILD | WILD_TOO);
    assert_eq!(FARMS, FARM | FARM_LOOSE);
}

#[test]
fn the_animals_write_their_doings_as_they_decide_standing() {
    use crate::spawning::Script;
    let fear = Some(at(50.0, 0.0));
    // A farm animal (class 5): its step away 22, its stroll 23, nothing else changes it.
    let mut cow = Mind::new(at(0.0, 0.0), FARM, (true, true), None, SPEEDS, (524, 5));
    cow.behaves(
        at(0.0, 0.0),
        fear,
        (false, None, true),
        &mut Script::new(vec![1]),
    );
    assert_eq!(cow.activity, activity::STEPS_AWAY);
    assert_eq!(activity_icon(&cow), Some(0x50));
    cow.behaves(
        at(0.0, 0.0),
        None,
        (false, None, true),
        &mut Script::new(vec![0]),
    );
    assert_eq!(cow.activity, activity::FARM_STROLLS);
    cow.behaves(
        at(0.0, 0.0),
        None,
        (false, None, true),
        &mut Script::new(vec![1]),
    );
    assert_eq!(cow.activity, activity::FARM_STROLLS);
    // Walking, it decides nothing and keeps its doing.
    cow.behaves(
        at(0.0, 0.0),
        fear,
        (false, Some(at(9.0, 9.0)), true),
        &mut Script::new(vec![1]),
    );
    assert_eq!(cow.activity, activity::FARM_STROLLS);
    // A wild animal: its flight 24, its stroll 25, and 0 where it does none.
    let mut deer = Mind::new(at(0.0, 0.0), WILD, (true, true), None, SPEEDS, (500, 5));
    deer.behaves(
        at(0.0, 0.0),
        fear,
        (false, None, true),
        &mut Script::new(vec![1]),
    );
    assert_eq!(deer.activity, activity::FLEES);
    deer.behaves(
        at(0.0, 0.0),
        None,
        (false, None, true),
        &mut Script::new(vec![0]),
    );
    assert_eq!(deer.activity, activity::WILD_WALKS);
    deer.behaves(
        at(0.0, 0.0),
        None,
        (false, None, true),
        &mut Script::new(vec![1]),
    );
    assert_eq!(deer.activity, activity::NONE);
    // Far from home it walks back, 25 too.
    deer.behaves(
        at(900.0, 0.0),
        None,
        (false, None, true),
        &mut Script::new(vec![1]),
    );
    assert_eq!(deer.activity, activity::WILD_WALKS);
    // A guard's stroll writes no animal's doing.
    let mut guard = Mind::new(at(0.0, 0.0), GUARD, (true, true), None, SPEEDS, (300, 1));
    guard.activity = activity::GUARDS;
    let stroll = guard.behaves(
        at(0.0, 0.0),
        None,
        (false, None, true),
        &mut Script::new(vec![0]),
    );
    assert!(matches!(stroll, Some((_, Why::Strolls))));
    assert_eq!(guard.activity, activity::GUARDS);
}

#[test]
fn a_townsperson_walks_off_within_250_of_itself() {
    use crate::spawning::Script;
    let to = walks_off(at(100.0, 100.0), &mut Script::new(vec![0, 500]));
    assert_eq!(to, at(-150.0, 350.0));
}

#[test]
fn a_townsperson_shows_its_doing_while_alt_is_held() {
    let mut folk = Mind::new(at(0.0, 0.0), TOWNSFOLK, (true, true), None, SPEEDS, (1, 0));
    assert_eq!(activity_icon(&folk), None);
    folk.activity = activity::GOES_HOME;
    assert_eq!(activity_icon(&folk), Some(0x55));
    folk.activity = activity::TRADER;
    assert_eq!(activity_icon(&folk), Some(0x21));
    folk.activity = activity::TOPICS + 6;
    assert_eq!(activity_icon(&folk), Some(0x47));
    // Past the table, none.
    folk.activity = 40;
    assert_eq!(activity_icon(&folk), None);
    // An animal, and a creature of none of the flags, show none.
    let mut cow = Mind::new(at(0.0, 0.0), TOWNSFOLK, (true, true), None, SPEEDS, (1, 6));
    cow.activity = activity::GOES_HOME;
    assert_eq!(activity_icon(&cow), None);
    let mut foe = Mind::new(at(0.0, 0.0), 0x1, (true, true), None, SPEEDS, (76, 2));
    foe.activity = activity::GOES_HOME;
    assert_eq!(activity_icon(&foe), None);
    // A talker's doing: its talk or a topic.
    let mut dice = Rng::of(1, 2, 3);
    assert!((0..20).all(|_| {
        let doing = folk.talks_of(&mut dice);
        doing == activity::TALKS || (activity::TOPICS..activity::TOPICS + 7).contains(&doing)
    }));
}

#[test]
fn a_magic_skeleton_casts_its_fireball_in_its_band_and_then_stands() {
    use crate::spawning::Script;
    let mut skeleton = Mind::new(at(0.0, 0.0), 0x1, (true, false), None, SPEEDS, (48, 5));
    skeleton.level = 10;
    assert!(skeleton.sent_at());
    let sight = |distance: f32| Pursuit {
        here: at(0.0, 0.0),
        hero: at(distance, 0.0),
        walk: None,
        striking: false,
        health: None,
        target_makes: false,
        listed: None,
        targeted: false,
        hero_size: SIZE,
        outdoors: true,
        fly_slot: false,
        ghost: false,
        ground: true,
        strikes_down: false,
        levels_meet: true,
        way: false,
        held: None,
        hired: false,
        boss: false,
        target_level: 1,
        time: 1.0,
    };
    let cast = CastSight {
        ranged_target: false,
        now: 100.4,
        at_hero: true,
        target_level: 3,
        held: false,
        uncaged: false,
        elite: false,
        hostiles: 0,
        crowded: false,
        nearest: true,
        scripted: 0,
        hero_low: false,
        followers: 0,
        friends: (false, false),
        id: 0,
        hornets: (0, false),
        hornet_lives: false,
        listed: 0,
        difficulty: Difficulty::Bronze,
        fetzer: false,
        stare: None,
        group_strike: None,
        striker: None,
        group_non_striker: false,
        armed: false,
        leap: None,
        group: GroupSight::default(),
        target_led: false,
        target_idle: false,
    };
    // In its band: no stone (its roll 0), its casting path (1), its cast (2), its deadline's
    // roll (0): five seconds from the clock's whole second.
    let mut rolls = Script::new(vec![0, 1, 2, 0]);
    assert_eq!(
        skeleton.cast(&sight(270.0), &cast, || true, &mut rolls),
        Some(Pursues::Casts {
            spell: crate::spells::FIREBALL,
            variant: 1
        })
    );
    assert_eq!(skeleton.cast_deadline, 105.0);
    // Its decision set its stands, which the cast's end clears (`cast_ends`, below);
    // while its order is given, it stands facing its target for its ten decisions.
    let mut none = Script::new(Vec::new());
    for _ in 0..casts::STANDS {
        assert_eq!(
            skeleton.cast(&sight(270.0), &cast, || true, &mut none),
            Some(Pursues::Faces)
        );
    }
    // Nearer than 240 with its order given, it walks back to 270 from its target; slowed to
    // 0.1 or less, it does not (`0x4D54FD`–`0x4D5543`).
    let slowed = Pursuit {
        time: casts::SLOWED_TO,
        ..sight(200.0)
    };
    let mut rolls = Script::new(vec![0, 1]);
    assert_ne!(
        skeleton.clone().cast(&slowed, &cast, || true, &mut rolls),
        Some(Pursues::KeepsBand(at(-70.0, 0.0)))
    );
    let mut rolls = Script::new(vec![0, 1]);
    assert_eq!(
        skeleton.cast(&sight(200.0), &cast, || true, &mut rolls),
        Some(Pursues::KeepsBand(at(-70.0, 0.0)))
    );
    // Walking into its band, it decides nothing until it stands.
    let walking = Pursuit {
        walk: Some(Walking {
            target: at(-70.0, 0.0),
            next: at(-70.0, 0.0),
            comes_on: false,
            runs: false,
        }),
        ..sight(200.0)
    };
    assert_eq!(
        skeleton.cast(&walking, &cast, || true, &mut none),
        Some(Pursues::Faces)
    );
    // That decision of no cast set its stands again.
    assert_eq!(skeleton.stands, casts::STANDS);
    // Coming on to its target, it decides none of its casts, its stands kept.
    skeleton.cast_ends();
    skeleton.stands = 3;
    let coming = Pursuit {
        walk: Some(Walking {
            target: at(200.0, 0.0),
            next: at(200.0, 0.0),
            comes_on: true,
            runs: true,
        }),
        ..sight(500.0)
    };
    assert_eq!(skeleton.cast(&coming, &cast, || true, &mut none), None);
    assert_eq!(skeleton.stands, 3);
    // Its cast over, it takes its melee up from its start: near, it keeps no band, and its
    // deadline still running, it stands.
    skeleton.cast_ends();
    let mut rolls = Script::new(vec![0, 1, 2, 2]);
    assert_eq!(
        skeleton.cast(&sight(200.0), &cast, || true, &mut rolls),
        Some(Pursues::Faces)
    );
    // Off its casting path it fights hand to hand; another type never casts.
    skeleton.stands = 0;
    let mut rolls = Script::new(vec![0, 0]);
    assert_eq!(
        skeleton.cast(&sight(270.0), &cast, || true, &mut rolls),
        None
    );
    let mut goblin = Mind::new(at(0.0, 0.0), 0x1, (true, false), None, SPEEDS, (76, 2));
    assert!(goblin.sent_at());
    assert_eq!(goblin.cast(&sight(270.0), &cast, || true, &mut rolls), None);
}

#[test]
fn a_caster_of_the_mark_1_runs_about_its_target_at_a_walk_whatever_its_class() {
    use crate::spawning::Script;
    // docs/re/ai.md, "The creatures' spells": the mark 1's run goes at the gait 1 for every type
    // (`0x4D58B4`, `0x4D58DB`): a mummy of the class 5 and an orc shaman of another.
    for (creature, class) in [(44, 5), (67, 2)] {
        let mut caster = Mind::new(
            at(0.0, 0.0),
            0x1,
            (true, false),
            None,
            SPEEDS,
            (creature, class),
        );
        caster.fighting = true;
        assert_eq!(caster.mark(), 1);
        // In its band: no stone, its casting path, no cast, its run by a roll of 2, its
        // deadline's roll, the angle 90.
        let mut rolls = Script::new(vec![0, 0, 0, 2, 0, 90]);
        let run = caster.cast(
            &hornets_sight(270.0, false),
            &hornets_cast(0, (0, false), false),
            || true,
            &mut rolls,
        );
        let Some(Pursues::Strolls(to, false)) = run else {
            panic!("{creature}: {run:?}");
        };
        assert!((to - at(270.0, casts::STROLL)).length() < 0.01, "{to:?}");
        assert_eq!(caster.stands, casts::STANDS);
    }
}

#[test]
fn a_raised_creature_keeps_of_its_mark_the_0xf000_bits_alone() {
    let mut raised = Mind::new(at(0.0, 0.0), 0x1, (false, false), None, SPEEDS, (76, 2));
    raised.phase = Some(0x9284);
    raised.raised();
    assert_eq!(raised.mark(), 0x9000);
    assert!(!raised.swoops());
    // A mark of none of those bits is cleared whole.
    let mut plain = Mind::new(at(0.0, 0.0), 0x1, (false, false), None, SPEEDS, (76, 2));
    plain.phase = Some(0x0284);
    plain.raised();
    assert_eq!(plain.mark(), 0);
}

#[test]
fn a_struck_creature_turns_on_its_attacker_unless_busy_or_striking() {
    // A dormant goblin of no bit 0 struck: it takes the bit and the state 4, deciding (#3470).
    let mut goblin = Mind::new(at(0.0, 0.0), 0x4000, (false, false), None, SPEEDS, (76, 2));
    assert!(!goblin.fighting);
    assert!(goblin.turns_on(false, false, false));
    assert!(goblin.fighting && goblin.deciding && !goblin.active);
    assert_eq!(goblin.flags & 0x1, 0x1);
    // Busy, in its own strike or in a throw's flight, it keeps what it does, the bit taken all
    // the same.
    for (busy, striking, flying) in [
        (true, false, false),
        (false, true, false),
        (false, false, true),
    ] {
        let mut other = Mind::new(at(0.0, 0.0), 0x4000, (false, false), None, SPEEDS, (76, 2));
        assert!(!other.turns_on(busy, striking, flying));
        assert!(!other.fighting && other.flags & 0x1 == 0x1);
    }
    // Held, it waits for its timer, its hold as it was (#3622).
    let mut stunned = Mind::new(at(0.0, 0.0), 0x4000, (false, false), None, SPEEDS, (76, 2));
    stunned.stunned(5.0);
    let clock = stunned.clock;
    assert!(!stunned.turns_on(false, false, false));
    assert!(!stunned.fighting && stunned.held() && stunned.flags & 0x1 == 0x1);
    assert_eq!(stunned.clock, clock);
    // At range already, past its decision and backing off: it takes its attacker alone, its
    // sub-state and its back-offs kept (`0x535C89`–`0x535CD7`).
    let mut archer = Mind::new(at(0.0, 0.0), 0x4001, (false, false), None, SPEEDS, (76, 2));
    archer.ranged = true;
    assert!(archer.turns_on(false, false, false));
    archer.deciding = false;
    archer.mirrors = 4;
    assert!(archer.turns_on(false, false, false));
    assert!(archer.fighting && !archer.deciding && archer.mirrors == 4);
}

#[test]
fn a_creature_struck_by_one_it_is_not_hostile_to_takes_bit_0_alone() {
    let mut goblin = Mind::new(at(0.0, 0.0), 0x4000, (false, false), None, SPEEDS, (76, 2));
    goblin.struck();
    assert!(goblin.flags == 0x4001 && !goblin.fighting);
}

#[test]
fn a_turned_creature_and_one_of_its_kin_hate_each_other() {
    // Two goblins of one side are friends, until either's sides are turned over by the effect 14
    // (`0x423580` at `0x4238C6`); both turned, the answer turns over once.
    let goblin = || Mind::new(at(0.0, 0.0), 0x4000, (false, false), None, SPEEDS, (76, 2));
    let (plain, mut turned) = (goblin(), goblin());
    turned.turned = true;
    assert!(!plain.hostile_to(&turned) && !plain.hates(&goblin()));
    assert!(plain.hates(&turned) && turned.hates(&plain) && turned.hates(&turned));
    // Of the sides 2 and 3, foes by their sides, they are friends while either is turned.
    let mut foe = Mind::new(at(0.0, 0.0), 0x4000, (false, false), None, SPEEDS, (76, 3));
    assert!(plain.hates(&foe) && !turned.hates(&foe));
    foe.turned = true;
    assert!(!plain.hates(&foe));
}

#[test]
fn a_dragon_casts_its_meteors_from_beyond_its_reach() {
    use crate::spawning::Script;
    let mut dragon = Mind::new(at(0.0, 0.0), 0x1, (true, false), None, SPEEDS, (52, 10));
    dragon.level = 30;
    assert!(dragon.sent_at());
    let sight = |distance: f32| Pursuit {
        here: at(0.0, 0.0),
        hero: at(distance, 0.0),
        walk: None,
        striking: false,
        health: None,
        target_makes: false,
        listed: None,
        targeted: false,
        hero_size: SIZE,
        outdoors: true,
        fly_slot: false,
        ghost: false,
        ground: true,
        strikes_down: false,
        levels_meet: true,
        way: false,
        held: None,
        hired: false,
        boss: false,
        target_level: 1,
        time: 1.0,
    };
    let cast = CastSight {
        ranged_target: false,
        now: 0.0,
        at_hero: true,
        target_level: 3,
        held: false,
        uncaged: false,
        elite: false,
        hostiles: 0,
        crowded: false,
        nearest: true,
        scripted: 0,
        hero_low: false,
        followers: 0,
        friends: (false, false),
        id: 0,
        hornets: (0, false),
        hornet_lives: false,
        listed: 0,
        difficulty: Difficulty::Bronze,
        fetzer: false,
        stare: None,
        group_strike: None,
        striker: None,
        group_non_striker: false,
        armed: false,
        leap: None,
        group: GroupSight::default(),
        target_led: false,
        target_idle: false,
    };
    let far = reach_f32(dragon.size(), SIZE) + casts::DRAGON_BEYOND + 1.0;
    // Far, by its roll of 0: its meteors, with no deadline and no test of the way.
    let mut rolls = Script::new(vec![0]);
    assert_eq!(
        dragon.cast(&sight(far), &cast, || false, &mut rolls),
        Some(Pursues::Casts {
            spell: casts::METEORS,
            variant: 0
        })
    );
    // It orders no stand: it takes its melee up from its start at the cast's end.
    assert_eq!(dragon.stands, 0);
    // By its roll of 1, or nearer, it fights hand to hand.
    let mut rolls = Script::new(vec![1, 0]);
    assert_eq!(dragon.cast(&sight(far), &cast, || true, &mut rolls), None);
    assert_eq!(
        dragon.cast(&sight(far - 2.0), &cast, || true, &mut rolls),
        None
    );
    // Standing off its target within its reach and 400 more, it breathes in two decisions of
    // three, and in the third at a ranged target (#3263); the fire ghoul shoots so.
    let reach = reach_f32(dragon.size(), SIZE);
    for (roll, ranged, breathes) in [
        (1, false, true),
        (2, false, true),
        (0, false, false),
        (0, true, true),
    ] {
        let mut rolls = Script::new(vec![roll]);
        let sighted = CastSight {
            ranged_target: ranged,
            ..cast
        };
        let decided = dragon.cast(&sight(reach + 200.0), &sighted, || true, &mut rolls);
        let breath = Pursues::Casts {
            spell: casts::DRAGON_FIRE,
            variant: 0,
        };
        assert_eq!(decided, breathes.then_some(breath), "{roll} {ranged}");
    }
    let mut none = Script::new(Vec::new());
    assert_eq!(dragon.cast(&sight(reach), &cast, || true, &mut none), None);
    let mut ghoul = Mind::new(at(0.0, 0.0), 0x1, (true, false), None, SPEEDS, (73, 2));
    ghoul.level = 10;
    assert!(ghoul.sent_at());
    let reach = reach_f32(ghoul.size(), SIZE);
    let mut rolls = Script::new(vec![1]);
    assert_eq!(
        ghoul.cast(&sight(reach + 100.0), &cast, || true, &mut rolls),
        Some(Pursues::Casts {
            spell: casts::GHOUL_FIREBALL,
            variant: 0
        })
    );
    let mut rolls = Script::new(vec![0]);
    assert_eq!(
        ghoul.cast(&sight(reach + 100.0), &cast, || true, &mut rolls),
        None
    );
}

#[test]
fn the_medium_spider_shoots_at_each_decision_of_its_melee() {
    use crate::spawning::Script;
    let sight = |comes_on: bool| Pursuit {
        here: at(0.0, 0.0),
        hero: at(100.0, 0.0),
        walk: comes_on.then_some(Walking {
            target: at(100.0, 0.0),
            next: at(100.0, 0.0),
            comes_on: true,
            runs: true,
        }),
        striking: false,
        health: None,
        target_makes: false,
        listed: None,
        targeted: false,
        hero_size: SIZE,
        outdoors: true,
        fly_slot: false,
        ghost: false,
        ground: true,
        strikes_down: false,
        levels_meet: true,
        way: false,
        held: None,
        hired: false,
        boss: false,
        target_level: 1,
        time: 1.0,
    };
    let cast = CastSight {
        ranged_target: false,
        now: 0.0,
        at_hero: true,
        target_level: 3,
        held: false,
        uncaged: false,
        elite: false,
        hostiles: 0,
        crowded: false,
        nearest: true,
        scripted: 0,
        hero_low: false,
        followers: 0,
        friends: (false, false),
        id: 0,
        hornets: (0, false),
        hornet_lives: false,
        listed: 0,
        difficulty: Difficulty::Bronze,
        fetzer: false,
        stare: None,
        group_strike: None,
        striker: None,
        group_non_striker: false,
        armed: false,
        leap: None,
        group: GroupSight::default(),
        target_led: false,
        target_idle: false,
    };
    let shot = Some(Pursues::Casts {
        spell: casts::SPIDER_SHOT,
        variant: 0,
    });
    let spider = |group| {
        let mut spider = Mind::new(
            at(0.0, 0.0),
            0x1,
            (true, false),
            group,
            SPEEDS,
            (crate::undead::MEDIUM_SPIDER, 0),
        );
        assert!(spider.sent_at());
        spider
    };
    // Of no group, a fill's: at every decision beside its target, whatever the dice.
    let mut lone = spider(None);
    for _ in 0..3 {
        assert_eq!(
            lone.cast(&sight(false), &cast, || true, &mut Script::new(vec![0])),
            shot
        );
    }
    // Of a group: in one decision of three, by a roll of 2 of `0..3`.
    let mut grouped = spider(Some(7));
    assert_eq!(
        grouped.cast(&sight(false), &cast, || true, &mut Script::new(vec![2])),
        shot
    );
    assert_eq!(
        grouped.cast(&sight(false), &cast, || true, &mut Script::new(vec![1])),
        None
    );
    // Coming on, by the approach's roll alone.
    assert_eq!(
        lone.cast(&sight(true), &cast, || true, &mut Script::new(vec![50])),
        None
    );
}

#[test]
fn the_giant_spider_and_the_crab_queen_spit_at_their_melee_decisions() {
    use crate::spawning::Script;
    let sight = |distance: f32| Pursuit {
        here: at(0.0, 0.0),
        hero: at(distance, 0.0),
        walk: None,
        striking: false,
        health: None,
        target_makes: false,
        listed: None,
        targeted: false,
        hero_size: SIZE,
        outdoors: true,
        fly_slot: false,
        ghost: false,
        ground: true,
        strikes_down: false,
        levels_meet: true,
        way: false,
        held: None,
        hired: false,
        boss: false,
        target_level: 1,
        time: 1.0,
    };
    let cast = |ranged_target| CastSight {
        ranged_target,
        now: 0.0,
        at_hero: true,
        target_level: 3,
        held: false,
        uncaged: false,
        elite: false,
        hostiles: 0,
        crowded: false,
        nearest: true,
        scripted: 0,
        hero_low: false,
        followers: 0,
        friends: (false, false),
        id: 0,
        hornets: (0, false),
        hornet_lives: false,
        listed: 0,
        difficulty: Difficulty::Bronze,
        fetzer: false,
        stare: None,
        group_strike: None,
        striker: None,
        group_non_striker: false,
        armed: false,
        leap: None,
        group: GroupSight::default(),
        target_led: false,
        target_idle: false,
    };
    let spit = Some(Pursues::Casts {
        spell: casts::SPIT,
        variant: 0,
    });
    for creature in [casts::GIANT_SPIDER, casts::CRAB_QUEEN] {
        let mut spitter = Mind::new(
            at(0.0, 0.0),
            0x1,
            (true, false),
            None,
            SPEEDS,
            (creature, 0),
        );
        assert!(spitter.sent_at());
        let reach = reach_f32(spitter.size(), SIZE);
        let mut decide = |distance: f32, ranged, rolls: Vec<u32>| {
            spitter.cast(
                &sight(distance),
                &cast(ranged),
                || true,
                &mut Script::new(rolls),
            )
        };
        // By the roll of 2, at any distance, within its reach too.
        assert_eq!(decide(1.0, false, vec![2]), spit);
        // Else within its special's band, in two decisions of three, or at an archer.
        assert_eq!(decide(reach + 100.0, false, vec![0, 1]), spit);
        assert_eq!(decide(reach + 100.0, false, vec![0, 0]), None);
        assert_eq!(decide(reach + 100.0, true, vec![0, 0]), spit);
        // Else hand to hand: within its reach, or beyond the band.
        assert_eq!(decide(1.0, false, vec![0, 1]), None);
        assert_eq!(decide(reach + 500.0, false, vec![0, 1]), None);
        // The second of the hero's list beside the first takes its place about the hero instead,
        // by the roll of 2 and within the band alike; the fifth spits.
        let listed = |index, first: Spot| Pursuit {
            listed: Some((index, first)),
            ..sight(reach + 100.0)
        };
        let mut decide = |sight: Pursuit, rolls: Vec<u32>| {
            spitter.cast(&sight, &cast(false), || true, &mut Script::new(rolls))
        };
        assert_eq!(decide(listed(1, at(10.0, 0.0)), vec![2]), None);
        assert_eq!(decide(listed(1, at(10.0, 0.0)), vec![0, 1]), None);
        assert_eq!(decide(listed(4, at(10.0, 0.0)), vec![2]), spit);
        // Far from the first, it spits.
        assert_eq!(decide(listed(1, at(0.0, reach)), vec![2]), spit);
    }
    // The medium spider's shot alike.
    let mut spider = Mind::new(
        at(0.0, 0.0),
        0x1,
        (true, false),
        None,
        SPEEDS,
        (crate::undead::MEDIUM_SPIDER, 0),
    );
    assert!(spider.sent_at());
    let second = Pursuit {
        listed: Some((1, at(10.0, 0.0))),
        ..sight(60.0)
    };
    assert_eq!(
        spider.cast(&second, &cast(false), || true, &mut Script::new(vec![0])),
        None
    );
}

/// A creature of a mark-4 type whose own mark word is 0, a raised or a scripted elite's, neither
/// casts nor shoots as it comes on, nor spits at its decisions (docs/re/ai.md, "The creatures'
/// spells", `0x4E1F5C`, `0x4D51D8`–`0x4D51E0`).
#[test]
fn an_unmarked_creature_of_a_mark_4_type_neither_casts_nor_shoots_coming_on_nor_spits() {
    use crate::spawning::Script;
    let coming = |distance| Pursuit {
        walk: Some(Walking {
            target: at(distance, 0.0),
            next: at(distance, 0.0),
            comes_on: true,
            runs: true,
        }),
        ..hornets_sight(distance, false)
    };
    let cast = CastSight {
        elite: true,
        ..hornets_cast(0, (0, false), false)
    };
    // The demon, the giant spider and the medium spider coming on from 600, and the giant spider
    // standing at 300; every roll 2: below 5 of 101, the spit's 2 of 3.
    for (creature, sight) in [
        (53, coming(600.0)),
        (55, coming(600.0)),
        (75, coming(600.0)),
        (55, hornets_sight(300.0, false)),
    ] {
        let mut marked = fighting(creature);
        let answer = marked.cast(&sight, &cast, || true, &mut Script::new(vec![2; 8]));
        assert!(
            matches!(answer, Some(Pursues::Casts { .. })),
            "{creature} {answer:?}"
        );
        let mut unmarked = fighting(creature);
        unmarked.phase = Some(0);
        let answer = unmarked.cast(&sight, &cast, || true, &mut Script::new(vec![2; 8]));
        assert!(
            !matches!(answer, Some(Pursues::Casts { .. })),
            "{creature} {answer:?}"
        );
    }
}

#[test]
fn a_big_demon_casts_coming_on_and_standing_and_walks_about_without_a_way() {
    use crate::spawning::Script;
    let mut demon = Mind::new(at(0.0, 0.0), 0x1, (true, false), None, SPEEDS, (53, 2));
    demon.level = 40;
    assert!(demon.sent_at());
    let sight = |distance: f32, comes_on: bool| Pursuit {
        here: at(0.0, 0.0),
        hero: at(distance, 0.0),
        walk: comes_on.then_some(Walking {
            target: at(distance, 0.0),
            next: at(distance, 0.0),
            comes_on: true,
            runs: true,
        }),
        striking: false,
        health: None,
        target_makes: false,
        listed: None,
        targeted: false,
        hero_size: SIZE,
        outdoors: true,
        fly_slot: false,
        ghost: false,
        ground: true,
        strikes_down: false,
        levels_meet: true,
        way: false,
        held: None,
        hired: false,
        boss: false,
        target_level: 1,
        time: 1.0,
    };
    let cast = CastSight {
        ranged_target: false,
        now: 0.0,
        at_hero: true,
        target_level: 3,
        held: false,
        uncaged: false,
        elite: false,
        hostiles: 0,
        crowded: false,
        nearest: true,
        scripted: 0,
        hero_low: false,
        followers: 0,
        friends: (false, false),
        id: 0,
        hornets: (0, false),
        hornet_lives: false,
        listed: 0,
        difficulty: Difficulty::Bronze,
        fetzer: false,
        stare: None,
        group_strike: None,
        striker: None,
        group_non_striker: false,
        armed: false,
        leap: None,
        group: GroupSight::default(),
        target_led: false,
        target_idle: false,
    };
    // Coming on from 600, by its roll below 5: the eye lasers.
    let mut rolls = Script::new(vec![4, 0]);
    assert_eq!(
        demon.cast(&sight(600.0, true), &cast, || true, &mut rolls),
        Some(Pursues::Casts {
            spell: casts::EYE_LASERS,
            variant: 0
        })
    );
    // Standing, in its decision of three with a way: the fire by its choice of 0.
    let mut rolls = Script::new(vec![0, 0]);
    assert_eq!(
        demon.cast(&sight(200.0, false), &cast, || true, &mut rolls),
        Some(Pursues::Casts {
            spell: casts::DEMON_FIRE,
            variant: 0
        })
    );
    // Without a way it fights hand to hand at once, its walk about its target turned at it by
    // the melee's decision, and stands at no decision after.
    for _ in 0..3 {
        let mut rolls = Script::new(vec![0, 0]);
        assert_eq!(
            demon.cast(&sight(200.0, false), &cast, || false, &mut rolls),
            None
        );
        assert_eq!(demon.stands, 0);
    }
    // Its other decisions it fights hand to hand.
    let mut rolls = Script::new(vec![1]);
    assert_eq!(
        demon.cast(&sight(200.0, false), &cast, || true, &mut rolls),
        None
    );
}

/// A sight of the hero `distance` along `x` from a creature at the origin, of the tests of the
/// Underworld's hornets and larvae (#2562).
fn hornets_sight(distance: f32, targeted: bool) -> Pursuit {
    Pursuit {
        here: at(0.0, 0.0),
        hero: at(distance, 0.0),
        walk: None,
        striking: false,
        health: None,
        target_makes: false,
        listed: None,
        targeted,
        hero_size: SIZE,
        outdoors: true,
        fly_slot: false,
        ghost: false,
        ground: true,
        strikes_down: false,
        levels_meet: true,
        way: false,
        held: None,
        hired: false,
        boss: false,
        target_level: 1,
        time: 1.0,
    }
}

fn hornets_cast(id: u32, hornets: (u32, bool), hornet_lives: bool) -> CastSight {
    CastSight {
        ranged_target: false,
        now: 50.0,
        at_hero: true,
        target_level: 3,
        held: false,
        uncaged: false,
        elite: false,
        hostiles: 0,
        crowded: true,
        nearest: false,
        scripted: 0,
        hero_low: false,
        followers: 0,
        friends: (false, false),
        id,
        hornets,
        hornet_lives,
        listed: 0,
        difficulty: Difficulty::Bronze,
        fetzer: false,
        stare: None,
        group_strike: None,
        striker: None,
        group_non_striker: false,
        armed: false,
        leap: None,
        group: GroupSight::default(),
        target_led: false,
        target_idle: false,
    }
}

fn fighting(creature: u32) -> Mind {
    let mut mind = Mind::new(
        at(0.0, 0.0),
        0x1,
        (true, false),
        None,
        SPEEDS,
        (creature, 2),
    );
    mind.fighting = true;
    mind
}

#[test]
fn the_ice_druid_and_the_guards_hold_the_hero_and_set_52_turns_the_cage() {
    use crate::spawning::Script;
    let decide = |creature: u32, uncaged: bool, rolls: Vec<u32>| {
        let mut mind = Mind::new(
            at(0.0, 0.0),
            0x1,
            (true, false),
            None,
            SPEEDS,
            (creature, 2),
        );
        mind.fighting = true;
        mind.level = 10;
        let cast = CastSight {
            uncaged,
            ..hornets_cast(0, (0, false), false)
        };
        mind.cast(
            &hornets_sight(600.0, false),
            &cast,
            || true,
            &mut Script::new(rolls),
        )
    };
    let casts = |spell| Some(Pursues::Casts { spell, variant: 0 });
    // A roll of 2 of 4 holds the hero, the deadline's roll after it: the ice druid's and the
    // prince's guards' cage, Anducar's guards' fire.
    assert_eq!(decide(141, false, vec![2, 0]), casts(casts::CAGE));
    assert_eq!(decide(205, false, vec![2, 0]), casts(casts::CAGE));
    assert_eq!(decide(184, false, vec![2, 0, 1]), casts(casts::GUARDS_FIRE));
    // At a hero of set 52 a roll of 0 of 3 turns the cage, an odd coin onto the caster, an
    // even one onto the hero's nearest hostile; a roll of 1 leaves it; the fire never turns.
    let turned = |onto| {
        Some(Pursues::HoldsTurned {
            spell: casts::CAGE,
            onto,
        })
    };
    assert_eq!(
        decide(141, true, vec![2, 0, 0, 1]),
        turned(casts::Turned::Caster)
    );
    assert_eq!(
        decide(205, true, vec![2, 0, 0, 0]),
        turned(casts::Turned::Nearest)
    );
    assert_eq!(decide(141, true, vec![2, 0, 1]), casts(casts::CAGE));
    assert_eq!(decide(184, true, vec![2, 0, 1]), casts(casts::GUARDS_FIRE));
}

/// Anducar's guard of a group or none, fighting, of level 10.
fn anducars_guard(group: Option<u32>) -> Mind {
    let mut guard = Mind::new(at(0.0, 0.0), 0x1, (true, false), group, SPEEDS, (184, 2));
    guard.fighting = true;
    guard.level = 10;
    guard
}

/// Whether `decided` is a walk to `to`, within a hundredth, at a run or not.
fn strolls_to(decided: Option<Pursues>, to: Spot, runs: bool) -> bool {
    matches!(decided, Some(Pursues::Strolls(point, run))
        if (point - to).length() < 0.01 && run == runs)
}

#[test]
fn anducars_guard_casts_its_fire_by_a_roll_or_by_a_second_where_its_target_fights_it() {
    use crate::spawning::Script;
    let plain = hornets_cast(0, (0, false), false);
    let decide = |guard: &mut Mind, targeted: bool, cast: &CastSight, rolls: Vec<u32>| {
        guard.cast(
            &hornets_sight(600.0, targeted),
            cast,
            || true,
            &mut Script::new(rolls),
        )
    };
    let fire = Some(Pursues::Casts {
        spell: casts::GUARDS_FIRE,
        variant: 0,
    });
    // No hold (a roll of 0 of 4), then a roll of 1 of 3 with its way: its fire, the deadline's
    // roll after it, then its last roll of 5 of 11.
    let mut guard = anducars_guard(None);
    assert_eq!(decide(&mut guard, false, &plain, vec![0, 1, 0, 5]), fire);
    assert!(!guard.turns_to_hero());
    // Its target fighting it, a second roll of 0 of 3 casts it too (#4619).
    let mut guard = anducars_guard(None);
    assert_eq!(decide(&mut guard, true, &plain, vec![0, 0, 0, 0, 5]), fire);
    // At a follower of the hero, it takes the hero for its target as its cast ends, once.
    let led = CastSight {
        target_led: true,
        ..plain
    };
    let mut guard = anducars_guard(None);
    assert_eq!(decide(&mut guard, false, &led, vec![0, 1, 0, 5]), fire);
    assert!(guard.turns_to_hero() && !guard.turns_to_hero());
    // The last roll of 0 drops its fire: it stands two ticks more beyond its band, its deadline
    // renewed, and takes the hero at once.
    let mut guard = anducars_guard(None);
    assert_eq!(
        decide(&mut guard, false, &led, vec![0, 1, 0, 0]),
        Some(Pursues::Faces)
    );
    assert_eq!(guard.band_waits, 2);
    assert!(guard.cast_ordered() && guard.cast_deadline > 50.0 && guard.turns_to_hero());
}

#[test]
fn anducars_guard_runs_about_its_target_by_its_index_and_clears_its_groups_marks() {
    use crate::spawning::Script;
    let plain = hornets_cast(0, (0, false), false);
    let decide = |guard: &mut Mind, targeted: bool, cast: &CastSight, rolls: Vec<u32>| {
        guard.cast(
            &hornets_sight(600.0, targeted),
            cast,
            || true,
            &mut Script::new(rolls),
        )
    };
    // Not casting, a roll of 0 of 2 stays: it turns to its target.
    let mut guard = anducars_guard(None);
    assert_eq!(
        decide(&mut guard, false, &plain, vec![0, 0, 0, 5]),
        Some(Pursues::Faces)
    );
    // A roll of 1 runs 300 about its target at the angle of its roll, to stand 3 decisions.
    let mut guard = anducars_guard(None);
    let run = decide(&mut guard, false, &plain, vec![0, 0, 1, 90, 5]);
    assert!(strolls_to(run, at(600.0, 300.0), true), "{run:?}");
    assert_eq!(guard.stands, casts::MAGE_RUN_STANDS);
    // The second of its group's list, at 120° whatever its roll.
    let listed = CastSight {
        group: GroupSight {
            index: Some(1),
            members: 3,
            ..GroupSight::default()
        },
        ..plain
    };
    let mut guard = anducars_guard(Some(7));
    let run = decide(&mut guard, false, &listed, vec![0, 0, 1, 90, 5]);
    assert!(strolls_to(run, at(450.0, 259.808), true), "{run:?}");
    // The last roll of 0 beyond the band's far bound takes the band's walk instead.
    let mut guard = anducars_guard(None);
    assert_eq!(
        decide(&mut guard, false, &plain, vec![0, 0, 1, 90, 0]),
        Some(Pursues::KeepsBand(at(330.0, 0.0)))
    );
    // Beyond 600 its band's entry walks it back; slowed to 0.1 or less, not (`0x4D61F8`–`0x4D622E`).
    let far = |time: f32| Pursuit {
        time,
        ..hornets_sight(650.0, false)
    };
    let band = Some(Pursues::KeepsBand(at(650.0 - casts::BAND_POINT, 0.0)));
    let mut rolls = Script::new(vec![1; 8]);
    assert_eq!(
        anducars_guard(None).cast(&far(1.0), &plain, || true, &mut rolls),
        band
    );
    let mut rolls = Script::new(vec![1; 8]);
    let slowed = far(casts::SLOWED_TO);
    assert_ne!(
        anducars_guard(None).cast(&slowed, &plain, || true, &mut rolls),
        band
    );
    // Its target fighting it and no cast (a second roll of 1), a third roll of 2: its group's
    // marks set to 0 and the band's walk, with no last roll; with no group, the walk alone.
    let mut guard = anducars_guard(Some(7));
    assert_eq!(
        decide(&mut guard, true, &plain, vec![0, 0, 1, 2]),
        Some(Pursues::KeepsBand(at(330.0, 0.0)))
    );
    assert_eq!(guard.takes_call(), Some(Call::Unmarks));
    assert_eq!(guard.takes_call(), None);
    let mut guard = anducars_guard(None);
    decide(&mut guard, true, &plain, vec![0, 0, 1, 2]);
    assert_eq!(guard.takes_call(), None);
    // A mark set to 0 runs no specials: it fights hand to hand.
    let mut guard = anducars_guard(Some(7));
    guard.unmark();
    assert_eq!(guard.mark(), 0);
    assert_eq!(decide(&mut guard, false, &plain, vec![0, 1, 0, 5]), None);
}

#[test]
fn the_demon_prince_calls_its_group_and_runs_about_its_target_where_a_member_is_near() {
    use crate::spawning::Script;
    let prince = |group| {
        let mut prince = Mind::new(at(0.0, 0.0), 0x1, (true, false), group, SPEEDS, (185, 2));
        prince.fighting = true;
        prince.level = 10;
        prince
    };
    let reach = reach_f32(prince(None).size(), SIZE);
    let counted = |near| CastSight {
        group: GroupSight {
            near,
            ..GroupSight::default()
        },
        ..hornets_cast(0, (0, false), false)
    };
    let decide = |prince: &mut Mind, d: f32, near: u32, rolls: Vec<u32>| {
        prince.cast(
            &hornets_sight(d, false),
            &counted(near),
            || true,
            &mut Script::new(rolls),
        )
    };
    let fan = Some(Pursues::Casts {
        spell: casts::FAN_OF_FLAMES,
        variant: 0,
    });
    // Beyond its reach and 30: its fan by a coin of 0, calling its group's members.
    let far = reach + 31.0;
    let mut grouped = prince(Some(3));
    assert_eq!(decide(&mut grouped, far, 1, vec![0]), fan);
    assert_eq!(grouped.takes_call(), Some(Call::Members));
    // A coin of 1: it stands without turning where it counted a member, and fights hand to hand
    // where none (#5584).
    assert_eq!(
        decide(&mut prince(Some(3)), far, 1, vec![1]),
        Some(Pursues::Stays)
    );
    let mut alone = prince(None);
    assert_eq!(decide(&mut alone, far, 0, vec![1]), None);
    assert_eq!(alone.takes_call(), None);
    // Within them, none counted, hand to hand; one counted, a run 280 about its target, to stand
    // 3 decisions.
    assert_eq!(decide(&mut prince(None), reach, 0, vec![]), None);
    let mut grouped = prince(Some(3));
    let run = decide(&mut grouped, reach, 2, vec![180]);
    assert!(strolls_to(run, at(reach - 280.0, 0.0), true), "{run:?}");
    assert_eq!(grouped.stands, casts::PRINCE_RUN_STANDS);
}

#[test]
fn the_princes_guards_leave_far_off_and_take_their_place_by_the_first_member() {
    use crate::spawning::Script;
    let guard = || {
        let mut guard = Mind::new(at(0.0, 0.0), 0x1, (true, false), Some(4), SPEEDS, (205, 2));
        guard.fighting = true;
        guard.level = 10;
        guard
    };
    let reach = reach_f32(guard().size(), SIZE);
    let plain = hornets_cast(0, (0, false), false);
    let decide = |guard: &mut Mind, sight: Pursuit, cast: &CastSight| {
        guard.cast(&sight, cast, || true, &mut Script::new(vec![0]))
    };
    // Beyond seven reaches from a target that fights nothing, more than nine tenths whole, it
    // leaves its fight; whole to nine tenths, or its target fighting, it fights on.
    let far = |health| Pursuit {
        health: Some(health),
        ..hornets_sight(7.0 * reach + 1.0, false)
    };
    let idle = CastSight {
        target_idle: true,
        ..plain
    };
    let mut leaving = guard();
    assert_eq!(
        decide(&mut leaving, far((95, 100)), &idle),
        Some(Pursues::GivesUp)
    );
    assert!(!leaving.fighting);
    assert_eq!(decide(&mut guard(), far((90, 100)), &idle), None);
    assert_eq!(decide(&mut guard(), far((95, 100)), &plain), None);
    // Farther than twice its reach, the third of its group's list: to its place by the first
    // member at that member's gait, and at its next decision to that place again, no stand
    // between.
    let first = Member {
        at: at(-500.0, 0.0),
        facing: at(1.0, 0.0),
        runs: false,
    };
    let placed = |index| CastSight {
        group: GroupSight {
            index,
            members: 3,
            first: Some(first),
            near: 0,
        },
        ..plain
    };
    let place = casts::princes_guard_place(first.at, first.facing, 2, guard().size());
    let beyond = 2.0 * reach + 1.0;
    let mut walking = guard();
    assert_eq!(
        decide(&mut walking, hornets_sight(beyond, false), &placed(Some(2))),
        Some(Pursues::Strolls(place, false))
    );
    assert_eq!(walking.stands, 0);
    assert_eq!(
        decide(&mut walking, hornets_sight(beyond, false), &placed(Some(2))),
        Some(Pursues::Strolls(place, false))
    );
    // At its place it turns as that member faces, and at its next decision takes that facing
    // again rather than its target's.
    let there = Pursuit {
        here: place,
        hero: place + at(beyond, 0.0),
        ..hornets_sight(beyond, false)
    };
    let mut turning = guard();
    assert_eq!(
        decide(&mut turning, there, &placed(Some(2))),
        Some(Pursues::TurnsAs(first.facing))
    );
    assert_eq!(turning.stands, 0);
    assert_eq!(
        decide(&mut turning, there, &placed(Some(2))),
        Some(Pursues::TurnsAs(first.facing))
    );
    // Not in its list, the first itself, alone, or within twice its reach: hand to hand.
    assert_eq!(
        decide(&mut guard(), hornets_sight(beyond, false), &placed(None)),
        None
    );
    assert_eq!(
        decide(&mut guard(), hornets_sight(beyond, false), &plain),
        None
    );
    assert_eq!(
        decide(
            &mut guard(),
            hornets_sight(2.0 * reach, false),
            &placed(Some(2))
        ),
        None
    );
}

#[test]
fn the_dryad_druid_blinks_about_its_target_and_decides_again_two_seconds_after() {
    use crate::spawning::Script;
    let cast = CastSight {
        now: 50.4,
        ..hornets_cast(0, (0, false), false)
    };
    let mut druid = fighting(casts::DRYAD_DRUID);
    let decided = druid.cast(
        &hornets_sight(300.0, true),
        &cast,
        || true,
        &mut Script::new(vec![]),
    );
    assert!(
        matches!(decided, Some(Pursues::DruidBlinks { .. })),
        "{decided:?}"
    );
    // Only once the blink moved it, the deadline's whole second, then two.
    assert_eq!(druid.cast_deadline, casts::NO_DEADLINE);
    druid.druid_blinked(cast.now);
    assert_eq!(druid.cast_deadline, 50.0 + casts::DRUID_DEADLINE);
}

#[test]
fn the_ice_druid_keeps_its_band_orders_itself_and_strolls_about_its_target() {
    use crate::spawning::Script;
    let cast = CastSight {
        ranged_target: false,
        at_hero: false,
        ..hornets_cast(0, (0, false), false)
    };
    // A hero of the size by which the two's reach is 100, five times it within 600.
    let druids = fighting(141).size();
    assert!(druids < 200);
    let sight = |distance: f32| Pursuit {
        hero_size: 200 - druids,
        ..hornets_sight(distance, false)
    };
    let decide = |mind: &mut Mind, sight: &Pursuit, rolls: Vec<u32>| {
        mind.stands = 0;
        mind.cast(sight, &cast, || true, &mut Script::new(rolls))
    };
    // Within five times its reach by 0 of 3: the blades about itself by 1 or 2 of 3.
    let mut druid = fighting(141);
    assert_eq!(
        decide(&mut druid, &sight(300.0), vec![0, 1]),
        Some(Pursues::Casts {
            spell: casts::BLADES,
            variant: 0,
        })
    );
    assert!(druid.cast_ordered() && druid.stands == 0);
    // Else the BFG by 1 to 5 of 6, the energy bolts by 0.
    let art = |art| Some(Pursues::MakesArt { art });
    let mut druid = fighting(141);
    assert_eq!(
        decide(&mut druid, &sight(499.0), vec![0, 0, 5]),
        art(casts::ICE_DRUIDS_BFG)
    );
    assert!(!druid.cast_ordered() && druid.stands == 0);
    assert_eq!(
        decide(&mut fighting(141), &sight(300.0), vec![0, 0, 0]),
        art(casts::ICE_DRUIDS_BOLTS)
    );
    // Else a run to 280 about its target at a whole degree, standing 3 after.
    let mut druid = fighting(141);
    let Some(Pursues::Strolls(to, true)) = decide(&mut druid, &sight(300.0), vec![2, 90]) else {
        panic!("the druid strolls");
    };
    assert!((to - at(300.0, casts::STROLL)).length() < 0.01, "{to:?}");
    assert_eq!(druid.stands, casts::ICE_DRUID_STROLL_STANDS);
    assert!(!druid.cast_ordered());
    // From five times its reach it strolls without the order's roll.
    let Some(Pursues::Strolls(to, true)) = decide(&mut fighting(141), &sight(500.0), vec![0])
    else {
        panic!("the druid strolls from afar");
    };
    assert!(
        (to - at(500.0 + casts::STROLL, 0.0)).length() < 0.01,
        "{to:?}"
    );
    // Ordered before, nearer than its band, it walks to its band's point.
    let mut ordered = fighting(141);
    ordered.mirrors = ORDER_GIVEN;
    assert_eq!(
        decide(&mut ordered, &sight(100.0), vec![]),
        Some(Pursues::KeepsBand(at(100.0 - casts::BAND_POINT, 0.0)))
    );
    assert!(ordered.banding);
    // Its band by the distance between the two, wherever they stand.
    let aside = Pursuit {
        here: at(1000.0, 0.0),
        hero: at(1300.0, 0.0),
        ..sight(300.0)
    };
    assert!(matches!(
        decide(&mut fighting(141), &aside, vec![2, 0]),
        Some(Pursues::Strolls(_, true))
    ));
    // Beyond 600 too, facing its target while it walks.
    let walking = Pursuit {
        walk: Some(Walking {
            target: at(700.0, 0.0),
            next: at(700.0, 0.0),
            comes_on: false,
            runs: true,
        }),
        ..sight(700.0)
    };
    assert_eq!(
        decide(&mut fighting(141), &walking, vec![]),
        Some(Pursues::Faces)
    );
}

#[test]
fn a_hornet_flanks_the_hero_while_another_of_its_mark_is_listed() {
    use crate::spawning::Script;
    let mut hornet = fighting(casts::HORNET);
    let sight = hornets_sight(300.0, false);
    // Alone, it fights in melee.
    let mut rolls = Script::new(vec![0]);
    assert_eq!(
        hornet.cast(
            &sight,
            &hornets_cast(0, (0, false), false),
            || true,
            &mut rolls
        ),
        None
    );
    // Another that strikes: at once, 400 off for an even id of the low bits 0, the line from
    // the hero to it turned the even way.
    let mut rolls = Script::new(vec![]);
    let Some(Pursues::Strolls(to, true)) = hornet.cast(
        &sight,
        &hornets_cast(0, (1, true), true),
        || true,
        &mut rolls,
    ) else {
        panic!("no flank");
    };
    assert!(((to - at(300.0, 0.0)).length() - 400.0).abs() < 1e-3);
    assert_eq!(to, at(300.0, 0.0) + (at(-1.0, 0.0) * 400.0).turned(-45.0));
    // 550 for the low bits 3, turned the odd way.
    let mut rolls = Script::new(vec![]);
    let Some(Pursues::Strolls(to, true)) = hornet.cast(
        &sight,
        &hornets_cast(7, (1, true), true),
        || true,
        &mut rolls,
    ) else {
        panic!("no flank");
    };
    assert_eq!(to, at(300.0, 0.0) + (at(-1.0, 0.0) * 550.0).turned(45.0));
    // Two that do not strike: a roll of three each, the first 0 flanks.
    let mut rolls = Script::new(vec![2, 0]);
    assert!(matches!(
        hornet.cast(
            &sight,
            &hornets_cast(1, (2, false), true),
            || true,
            &mut rolls
        ),
        Some(Pursues::Strolls(_, true))
    ));
    let mut rolls = Script::new(vec![1, 2]);
    assert_eq!(
        hornet.cast(
            &sight,
            &hornets_cast(1, (2, false), true),
            || true,
            &mut rolls
        ),
        None
    );
}

#[test]
fn the_queen_circles_the_hero_while_another_hornet_lives() {
    use crate::spawning::Script;
    let mut queen = fighting(casts::QUEEN);
    let sight = hornets_sight(300.0, false);
    let mut rolls = Script::new(vec![]);
    let alone = hornets_cast(0, (0, false), false);
    assert_eq!(queen.cast(&sight, &alone, || true, &mut rolls), None);
    // Another lives: 480 off, its angle turned one way for an odd id, the other for an even.
    let turn = casts::QUEEN_TURN.to_degrees();
    let away = at(-1.0, 0.0) * casts::QUEEN_CIRCLE;
    let odd = hornets_cast(1, (0, false), true);
    assert_eq!(
        queen.cast(&sight, &odd, || true, &mut rolls),
        Some(Pursues::Strolls(at(300.0, 0.0) + away.turned(turn), true))
    );
    // It stands none after its run, deciding again at its next tick (#4661).
    assert_eq!(queen.stands, 0);
    let even = hornets_cast(4, (0, false), true);
    assert_eq!(
        queen.cast(&sight, &even, || true, &mut rolls),
        Some(Pursues::Strolls(at(300.0, 0.0) + away.turned(-turn), true))
    );
    // On its way, 100 or more from its point, it walks on; nearer, it decides anew.
    let walking = |target| Pursuit {
        here: at(50.0, 50.0),
        walk: Some(Walking {
            target,
            next: target,
            comes_on: false,
            runs: true,
        }),
        ..sight
    };
    let none = hornets_cast(1, (0, false), false);
    assert_eq!(
        queen.cast(&walking(at(50.0, 200.0)), &none, || true, &mut rolls),
        Some(Pursues::Faces)
    );
    assert_eq!(queen.stands, 0);
    assert_eq!(
        queen.cast(&walking(at(50.0, 100.0)), &none, || true, &mut rolls),
        None
    );
}

#[test]
fn a_larva_dithers_and_hides_from_the_hero_near_it() {
    use crate::spawning::Script;
    let mut larva = fighting(191);
    let cast = hornets_cast(0, (0, false), false);
    let near = hornets_sight(100.0, false);
    // A roll of 0 of 3: it stands that tick without turning, and decides again at the next
    // (#4662, #5584).
    let mut rolls = Script::new(vec![0]);
    assert_eq!(
        larva.cast(&near, &cast, || true, &mut rolls),
        Some(Pursues::Stays)
    );
    assert_eq!(larva.stands, 0);
    // No straight line to the hero: it leaves its fight (#4663).
    let mut rolls = Script::new(vec![1]);
    assert_eq!(
        larva.cast(&near, &cast, || false, &mut rolls),
        Some(Pursues::GivesUp)
    );
    assert!(!larva.fighting());
    larva.fighting = true;
    // From twice its reach on it fights in melee; within it, it may hide.
    let reach = reach_f32(larva.size(), SIZE);
    let mut rolls = Script::new(vec![1]);
    let far = hornets_sight(2.0 * reach, false);
    assert_eq!(larva.cast(&far, &cast, || true, &mut rolls), None);
    let mut rolls = Script::new(vec![1, 1, 0]);
    let within = hornets_sight(1.5 * reach, false);
    assert!(matches!(
        larva.cast(&within, &cast, || true, &mut rolls),
        Some(Pursues::Hides { .. })
    ));
    // Hiding, it stands none either.
    assert_eq!(larva.stands, 0);
    // Near, by its coin, or attacked whatever the coin, it hides from an angle at random.
    let mut rolls = Script::new(vec![1, 1, 90]);
    assert_eq!(
        larva.cast(&near, &cast, || true, &mut rolls),
        Some(Pursues::Hides { from: 90 })
    );
    let mut rolls = Script::new(vec![1, 0, 30]);
    let attacked = hornets_sight(100.0, true);
    assert_eq!(
        larva.cast(&attacked, &cast, || true, &mut rolls),
        Some(Pursues::Hides { from: 30 })
    );
    let mut rolls = Script::new(vec![1, 0]);
    assert_eq!(larva.cast(&near, &cast, || true, &mut rolls), None);
    // Its points: 800 from it, 20° apart from the angle, onward.
    let points: Vec<Spot> = hiding_points(at(0.0, 0.0), 90).collect();
    assert_eq!(points.len(), 18);
    assert!((points[0] - at(0.0, 800.0)).length() < 1e-2);
    let second = 110f32.to_radians();
    assert!((points[1] - at(second.cos(), second.sin()) * 800.0).length() < 1e-2);
}

#[test]
fn the_hornet_hunter_charges_in_one_decision_of_three() {
    use crate::spawning::Script;
    let sight = hornets_sight(300.0, false);
    let not_charging = |mind: &mut Mind, rolls: Vec<u32>| {
        !matches!(
            mind.pursue(&sight, || true, &mut Script::new(rolls)),
            Some(Pursues::Charges { .. })
        )
    };
    // Not the roll of 2 of 3: it decides as any other.
    assert!(not_charging(
        &mut fighting(casts::HUNTER),
        vec![1, 0, 0, 0, 0, 0]
    ));
    let mut hunter = fighting(casts::HUNTER);
    assert_eq!(
        hunter.pursue(&sight, || true, &mut Script::new(vec![2])),
        Some(Pursues::Charges {
            to: at(300.0, 0.0),
            again: false
        })
    );
    // Whatever it does: moving too.
    let mut hunter = fighting(casts::HUNTER);
    let at_hunter = (at(300.0, 0.0), at(0.0, 0.0));
    let mut rolls = Script::new(vec![2]);
    assert!(hunter.charges(at_hunter, true, 130.0, &mut rolls).is_some());
    // Another creature charges by no roll, nor a black rider on foot.
    assert!(not_charging(&mut fighting(76), vec![2, 10, 0, 0, 0, 0]));
    assert!(not_charging(
        &mut fighting(BLACK_RIDER),
        vec![10, 0, 0, 0, 0, 0]
    ));
    // A creature riding but no black rider neither.
    let mut riding = fighting(76);
    riding.rides = true;
    assert!(not_charging(&mut riding, vec![10, 0, 0, 0, 0, 0]));
    // A riding one by its roll of 10 of 11, standing alone.
    let mut rider = fighting(BLACK_RIDER);
    rider.rides = true;
    let at_rider = (at(500.0, 0.0), at(0.0, 0.0));
    let roll = |n| Script::new(vec![n]);
    assert!(
        rider
            .charges(at_rider, true, 130.0, &mut roll(10))
            .is_none()
    );
    assert!(
        rider
            .charges(at_rider, false, 130.0, &mut roll(9))
            .is_none()
    );
    assert!(
        rider
            .charges(at_rider, false, 130.0, &mut roll(10))
            .is_some()
    );
}

#[test]
fn a_whole_boss_keeps_back_unless_it_is_the_first_or_attacked() {
    use crate::spawning::Script;
    let sight = |distance: f32, current: u32| Pursuit {
        health: Some((current, 120)),
        here: at(10.0, 10.0),
        hero: at(10.0 + distance, 10.0),
        ..hornets_sight(distance, false)
    };
    let boss = |listed: u32| CastSight {
        ranged_target: false,
        elite: true,
        listed,
        ..hornets_cast(0, (0, false), false)
    };
    let decide = |mind: &mut Mind, sight: &Pursuit, cast: &CastSight, rolls: Vec<u32>| {
        mind.cast(sight, cast, || true, &mut Script::new(rolls))
    };
    let near = sight(270.0, 120);
    // A goblin (the mark 0x400) of no rank, a wounded boss, the first of the list, a list of
    // one, or one the hero attacks: the melee decides.
    let mut goblin = fighting(76);
    let common = CastSight {
        ranged_target: false,
        elite: false,
        ..boss(3)
    };
    assert_eq!(decide(&mut goblin, &near, &common, vec![2, 0]), None);
    assert_eq!(
        decide(&mut goblin, &sight(270.0, 110), &boss(3), vec![2, 0]),
        None
    );
    assert_eq!(goblin.stands, 0);
    let first = CastSight {
        ranged_target: false,
        nearest: true,
        ..boss(3)
    };
    assert_eq!(decide(&mut goblin, &near, &first, vec![2, 0]), None);
    assert_eq!(decide(&mut goblin, &near, &boss(1), vec![2, 0]), None);
    let attacked = Pursuit {
        targeted: true,
        ..near
    };
    assert_eq!(decide(&mut goblin, &attacked, &boss(3), vec![2, 0]), None);
    assert_eq!(goblin.stands, 0);
    // A list of two keeps it back already.
    assert!(decide(&mut goblin, &near, &boss(2), vec![2, 0]).is_some());
    goblin.stands = 0;
    // A whole boss of the mark 0, which casts nothing, keeps back as the goblin.
    let mut other = fighting(77);
    assert_eq!(other.mark(), 0);
    assert!(decide(&mut other, &near, &boss(3), vec![2, 0]).is_some());
    // Missing less than a twelfth (9 of 120 below 10): it walks to 280 from the hero at the
    // angle of its roll, by its roll of 2 of 3, and stands 25 decisions.
    let to = decide(&mut goblin, &sight(270.0, 111), &boss(3), vec![2, 90]);
    let Some(Pursues::Strolls(to, false)) = to else {
        panic!("no keep-back: {to:?}");
    };
    assert!((to - at(280.0, 290.0)).length() < 1e-2, "{to:?}");
    assert_eq!(goblin.stands, casts::KEEP_STANDS);
    // Else by a roll of 4 of 6 the melee decides, standing nothing after; else it turns to the
    // hero where the list holds more than three, else by a roll of 4 or 5 of 6, to stand its
    // pause.
    let mut goblin = fighting(76);
    assert_eq!(decide(&mut goblin, &near, &boss(3), vec![0, 4]), None);
    assert_eq!(goblin.stands, 0);
    let faces = Some(Pursues::Faces);
    assert_eq!(decide(&mut goblin, &near, &boss(4), vec![0, 0]), faces);
    assert_eq!(goblin.stands, casts::KEEP_PAUSE);
    goblin.stands = 0;
    assert_eq!(decide(&mut goblin, &near, &boss(3), vec![0, 0, 4]), faces);
    goblin.stands = 0;
    assert_eq!(decide(&mut goblin, &near, &boss(3), vec![0, 0, 3]), None);
    assert_eq!(goblin.stands, 0);
    // Walking, it walks not off.
    goblin.stands = 0;
    let walking = Pursuit {
        walk: Some(Walking {
            target: at(0.0, 0.0),
            next: at(0.0, 0.0),
            comes_on: false,
            runs: false,
        }),
        ..near
    };
    assert_eq!(decide(&mut goblin, &walking, &boss(3), vec![2, 0]), None);
    // At 300 it keeps back; from beyond, it walks into its band, to 270 from the hero, for 25
    // moves, its pause after; then it keeps back.
    let mut goblin = fighting(76);
    assert!(decide(&mut goblin, &sight(300.0, 120), &boss(3), vec![2, 0]).is_some());
    // Slowed to 0.1 or less, it comes on from beyond no more, and keeps back (`0x4D54FD`–`0x4D5543`).
    let mut goblin = fighting(76);
    let slowed = Pursuit {
        time: casts::SLOWED_TO,
        ..sight(301.0, 120)
    };
    assert!(decide(&mut goblin, &slowed, &boss(3), vec![2, 0]).is_some());
    let mut goblin = fighting(76);
    let band = Some(Pursues::KeepsBand(at(41.0, 10.0)));
    for _ in 0..24 {
        goblin.stands = 0;
        assert_eq!(
            decide(&mut goblin, &sight(301.0, 120), &boss(3), vec![2, 0]),
            band
        );
        assert_eq!(goblin.stands, casts::KEEP_PAUSE);
    }
    goblin.stands = 0;
    assert!(matches!(
        decide(&mut goblin, &sight(301.0, 120), &boss(3), vec![2, 0]),
        Some(Pursues::Strolls(_, false))
    ));
    // Within 240 it comes on once ordered alone.
    let mut goblin = fighting(76);
    assert!(matches!(
        decide(&mut goblin, &sight(239.0, 120), &boss(3), vec![2, 0]),
        Some(Pursues::Strolls(..))
    ));
    let mut goblin = fighting(76);
    goblin.mirrors = ORDER_GIVEN;
    assert_eq!(
        decide(&mut goblin, &sight(239.0, 120), &boss(3), vec![2, 0]),
        Some(Pursues::KeepsBand(at(-21.0, 10.0)))
    );
    goblin.stands = 0;
    assert!(matches!(
        decide(&mut goblin, &sight(240.0, 120), &boss(3), vec![2, 0]),
        Some(Pursues::Strolls(..))
    ));
    // A mark not of the keep-back: its own special.
    let mut hornet = fighting(casts::HORNET);
    assert_eq!(decide(&mut hornet, &near, &boss(3), vec![2, 0]), None);
    // A dragon of no rank casts as ever: the keep-back is no caster's gate.
    let mut dragon = fighting(52);
    let far = hornets_sight(2_000.0, false);
    let cast = hornets_cast(0, (0, false), false);
    assert!((0..2).any(|roll| matches!(
        dragon.cast(&far, &cast, || true, &mut Script::new(vec![roll, 0, 0])),
        Some(Pursues::Casts { .. })
    )));
}

#[test]
fn a_lich_and_an_animated_conjurer_throw_their_traps_by_a_roll_of_three() {
    use crate::spawning::Script;
    let cast = hornets_cast(0, (0, false), false);
    // Point-blank: no test of the distance nor of the way (#2731).
    let near = hornets_sight(10.0, false);
    let trap = |spell| Some(Pursues::Casts { spell, variant: 0 });
    let mut lich = fighting(34);
    let mut dice = Script::new(vec![1, 0]);
    assert_eq!(
        lich.cast(&near, &cast, || false, &mut dice),
        trap(casts::VENOM)
    );
    // The roll of three, and the deadline's.
    assert_eq!(dice.taken(), 2);
    assert_eq!(lich.stands, 0);
    assert!(lich.cast_ordered());
    let renewed = cast.now.floor() + f64::from(casts::deadline(lich.level, false, 0, 0));
    assert!((lich.cast_deadline - renewed).abs() < 1e-9);
    // Its deadline not below the clock: melee, whatever the roll.
    lich.stands = 0;
    lich.cast_deadline = cast.now;
    assert_eq!(
        lich.cast(&near, &cast, || true, &mut Script::new(vec![1, 0])),
        None
    );
    lich.cast_deadline = cast.now - 0.5;
    assert_eq!(
        lich.cast(&near, &cast, || true, &mut Script::new(vec![1, 0])),
        trap(casts::VENOM)
    );
    // Rolls of 0 and 2: melee.
    for roll in [0, 2] {
        let mut lich = fighting(34);
        assert_eq!(
            lich.cast(&near, &cast, || true, &mut Script::new(vec![roll, 0])),
            None
        );
    }
    // The animated conjurer its explosive charge.
    let mut conjurer = fighting(81);
    assert_eq!(
        conjurer.cast(&near, &cast, || true, &mut Script::new(vec![1, 0])),
        trap(casts::BOMB)
    );
    assert_eq!(casts::own_mark(34), Some(casts::OwnMark::Trapper));
    assert!(casts::throws_trap(casts::VENOM) && casts::throws_trap(casts::BOMB));
    assert!(!casts::throws_trap(casts::FLOWER_LEAP));
    // The first of the slots 109, 84 and 79 that its model has: the lich's 84, which lacks 109;
    // with none, the last, which plays nothing.
    assert_eq!(casts::trap_clip(|slot| slot != 109), 84);
    assert_eq!(casts::trap_clip(|_| true), 109);
    assert_eq!(casts::trap_clip(|slot| slot == 79), 79);
    assert_eq!(casts::trap_clip(|_| false), 79);
    // Thrown once less than 0.7 of its clip is left.
    assert!((casts::TRAP_THROWN - 0.3).abs() < 1e-6);
}

#[test]
fn the_dark_elves_and_the_type_701_order_their_weapon_arts_by_their_rolls() {
    use crate::spawning::Script;
    let cast = hornets_cast(0, (0, false), false);
    let order = |art| Some(Pursues::MakesArt { art });
    let trap = |spell| Some(Pursues::Casts { spell, variant: 0 });
    let decide = |mind: &mut Mind, sight: &Pursuit, rolls: Vec<u32>| {
        mind.cast(sight, &cast, || true, &mut Script::new(rolls))
    };
    for creature in [133, 319, 320, 321, 326] {
        assert_eq!(casts::own_mark(creature), Some(casts::OwnMark::DarkElves));
    }
    assert_eq!(casts::own_mark(701), Some(casts::OwnMark::GenericArts));
    // A dark elf within its reach and 30, by a roll of 0 of 3 with its deadline passed: by its
    // first roll not 0 the kick or the `Attacke` by a coin, of 0 a trap by a roll of three.
    let mut elf = fighting(133);
    let reach = reach_f32(elf.size(), SIZE);
    let edge = hornets_sight(reach + casts::SPECIAL_ARTS_REACH, false);
    let mut dice = Script::new(vec![0, 1, 1, 2]);
    assert_eq!(
        elf.cast(&edge, &cast, || true, &mut dice),
        order(casts::DARK_ELFS_KICK)
    );
    assert_eq!(dice.taken(), 4);
    let renewed = cast.now.floor() + f64::from(casts::deadline(elf.level, false, 0, 2));
    assert!((elf.cast_deadline - renewed).abs() < 1e-9);
    // Its count reaches no stand: the order clears its counters.
    assert_eq!(elf.stands, 0);
    assert!(!elf.cast_ordered());
    // A first roll not 0 takes a coin: 2 of it is 0, the `Attacke`.
    assert_eq!(
        decide(&mut fighting(320), &edge, vec![0, 2, 2, 0]),
        order(casts::DARK_ELFS_ATTACKE)
    );
    // A first of 0 takes a roll of three: 2 the explosive charge, 0 the venom, thrown as a lich
    // throws them.
    let mut elf = fighting(326);
    assert_eq!(decide(&mut elf, &edge, vec![0, 0, 2, 0]), trap(casts::BOMB));
    assert!(elf.cast_ordered());
    assert_eq!(
        decide(&mut fighting(319), &edge, vec![0, 0, 0, 0]),
        trap(casts::VENOM)
    );
    // Its roll of 1 or 2, its deadline not below the clock, or beyond its reach and 30: none.
    assert_eq!(decide(&mut fighting(133), &edge, vec![1, 1, 1, 0]), None);
    let mut waiting = fighting(133);
    waiting.cast_deadline = cast.now;
    assert_eq!(decide(&mut waiting, &edge, vec![0, 1, 1, 0]), None);
    // A moment past the deadline's whole second but within it: none.
    let later = CastSight {
        now: cast.now + 0.9,
        ..cast
    };
    assert_eq!(
        waiting.cast(&edge, &later, || true, &mut Script::new(vec![0, 1, 1, 0])),
        None
    );
    let beyond = hornets_sight(reach + casts::SPECIAL_ARTS_REACH + 1.0, false);
    assert_eq!(decide(&mut fighting(133), &beyond, vec![0, 1, 1, 0]), None);
    // The type 701 within its reach and 30 by a coin of 1, its art by a second, with no deadline.
    let mut generic = fighting(701);
    generic.cast_deadline = cast.now + 100.0;
    let reach = reach_f32(generic.size(), SIZE);
    let edge = hornets_sight(reach + casts::SPECIAL_ARTS_REACH, false);
    assert_eq!(
        decide(&mut generic, &edge, vec![1, 1]),
        order(casts::GENERIC_HARDHIT)
    );
    assert!((generic.cast_deadline - (cast.now + 100.0)).abs() < 1e-9);
    assert_eq!(
        decide(&mut fighting(701), &edge, vec![1, 0]),
        order(casts::GENERIC_ATTACKE)
    );
    assert_eq!(decide(&mut fighting(701), &edge, vec![0, 1]), None);
    let beyond = hornets_sight(reach + casts::SPECIAL_ARTS_REACH + 1.0, false);
    assert_eq!(decide(&mut fighting(701), &beyond, vec![1, 1]), None);
    // A boss of 137 always the `Hardhit`.
    assert_eq!(casts::generic_art(137, 0), casts::GENERIC_HARDHIT);
    // Neither mark swoops.
    assert!(!fighting(133).swoops() && !fighting(701).swoops());
}

#[test]
fn a_boss_of_the_type_137_takes_701s_mark_and_its_special() {
    use crate::spawning::Script;
    // Elite, the hero's list of four, by which a keep-back turns to the hero.
    let cast = CastSight {
        elite: true,
        listed: 4,
        ..hornets_cast(0, (0, false), false)
    };
    let decide = |mind: &mut Mind, sight: &Pursuit, rolls: Vec<u32>| {
        mind.cast(sight, &cast, || true, &mut Script::new(rolls))
    };
    let mut boss = fighting(casts::GENERIC_BOSS);
    assert_eq!((boss.mark(), casts::own_mark(boss.creature)), (0, None));
    let reach = reach_f32(boss.size(), SIZE);
    let edge = Pursuit {
        boss: true,
        // Whole: its mark of 0 would keep back, 701's does not.
        health: Some((100, 100)),
        ..hornets_sight(reach + casts::SPECIAL_ARTS_REACH, false)
    };
    // At the specials' call it takes 701's mark, whose low byte's bit `0x80` turns those it
    // strikes, and by a coin of 1 orders the `Hardhit` whatever the second roll.
    assert_eq!(
        decide(&mut boss, &edge, vec![1, 0]),
        Some(Pursues::MakesArt {
            art: casts::GENERIC_HARDHIT
        })
    );
    assert_eq!(boss.mark(), casts::GENERIC_MARK);
    assert_ne!(boss.mark() & 0x80, 0);
    // By a coin of 0 the melee decides.
    assert_eq!(decide(&mut boss, &edge, vec![0]), None);
    // A champion of 137, and a boss of the heroes' class, keep their mark of 0 and keep back.
    let champion = Pursuit {
        boss: false,
        ..edge
    };
    let mut plain = fighting(casts::GENERIC_BOSS);
    assert_eq!(
        decide(&mut plain, &champion, vec![0, 0]),
        Some(Pursues::Faces)
    );
    let mut hero = fighting(casts::GENERIC_BOSS);
    hero.class = HEROES_CLASS;
    assert_eq!(decide(&mut hero, &edge, vec![0, 0]), Some(Pursues::Faces));
    assert_eq!((plain.mark(), hero.mark()), (0, 0));
    assert_eq!(
        (plain.stands, hero.stands),
        (casts::KEEP_PAUSE, casts::KEEP_PAUSE)
    );
    // 701 raised by the Vampiress takes its mark again at the next call.
    let mut raised = fighting(casts::GENERIC_ARTIST);
    raised.raised();
    assert_eq!(raised.mark(), 0);
    assert_eq!(
        decide(&mut raised, &hornets_sight(1_000.0, false), vec![]),
        None
    );
    assert_eq!(raised.mark(), casts::GENERIC_MARK);
}

#[test]
fn the_underworlds_bosses_order_the_heroes_arts_by_their_rolls() {
    use crate::spawning::Script;
    let cast = hornets_cast(0, (0, false), false);
    let near = hornets_sight(100.0, false);
    let order = |art| Some(Pursues::MakesArt { art });
    let decide = |mind: &mut Mind, sight: &Pursuit, cast: &CastSight, rolls: Vec<u32>| {
        mind.cast(sight, cast, || true, &mut Script::new(rolls))
    };
    // The ice elf champion within its reach and 30, by a roll of 0 of 3, the coin's art.
    let mut champion = fighting(146);
    let reach = reach_f32(champion.size(), SIZE);
    let edge = hornets_sight(reach + casts::SPECIAL_ARTS_REACH, false);
    // The order clears its counters, as the art's end takes its melee up from its start
    // (docs/re/fight.md, "The stand under the special mode").
    (champion.comes, champion.banding, champion.mirrors) = (2, true, ORDER_GIVEN);
    assert_eq!(
        decide(&mut champion, &edge, &cast, vec![0, 0]),
        order(casts::DARK_ELFS_ATTACKE)
    );
    assert_eq!((champion.stands, champion.comes), (0, 0));
    assert_eq!((champion.comes, champion.mirrors), (0, 0));
    assert!(!champion.cast_ordered() && !champion.banding);
    let mut champion = fighting(146);
    assert_eq!(
        decide(&mut champion, &near, &cast, vec![0, 1]),
        order(casts::DARK_ELFS_HARDHIT)
    );
    assert_eq!(decide(&mut fighting(146), &near, &cast, vec![1]), None);
    let beyond = hornets_sight(reach + casts::SPECIAL_ARTS_REACH + 1.0, false);
    assert_eq!(decide(&mut fighting(146), &beyond, &cast, vec![0, 0]), None);
    // A hell golem by its roll of 15 p, 3 on bronze: R(1, 100) of 2 passes, of 3 not.
    assert_eq!(
        decide(&mut fighting(204), &near, &cast, vec![1]),
        order(casts::GLADIATORS_ATTACKE)
    );
    assert_eq!(decide(&mut fighting(350), &near, &cast, vec![2]), None);
    // A queen of 0x217 by 50 p, 65 on niobium.
    let niobium = CastSight {
        ranged_target: false,
        difficulty: Difficulty::Niobium,
        ..cast
    };
    assert_eq!(
        decide(&mut fighting(247), &near, &niobium, vec![63]),
        order(casts::DARK_ELFS_ATTACKE)
    );
    assert_eq!(decide(&mut fighting(354), &near, &niobium, vec![64]), None);
    // The rolls and the executors.
    assert!(casts::special_passes(30, Difficulty::Bronze, 5));
    assert!(!casts::special_passes(30, Difficulty::Bronze, 6));
    assert!(casts::special_passes(15, Difficulty::Gold, 11));
    assert!(!casts::special_passes(15, Difficulty::Gold, 12));
    assert_eq!(casts::executor(146), Some(4));
    assert_eq!(casts::executor(204), Some(2));
    assert_eq!(casts::executor(218), Some(5));
    assert_eq!(casts::executor(76), Some(4));
    // `0x5500D0` whole (#2731): a hero's type its own, and those it names.
    assert_eq!(casts::executor(34), Some(4));
    assert_eq!(casts::executor(5), Some(5));
    assert_eq!(casts::executor(80), Some(7));
    assert_eq!(casts::executor(137), Some(3));
    assert_eq!(casts::executor(701), Some(3));
    assert_eq!(casts::executor(141), Some(1));
}

#[test]
fn a_fetzer_chooses_its_phase_once_and_makes_its_art_by_it() {
    use crate::spawning::Script;
    let cast = |fetzer| CastSight {
        ranged_target: false,
        fetzer,
        difficulty: Difficulty::Niobium,
        ..hornets_cast(0, (0, false), false)
    };
    // Its own target fighting it, or another.
    let decide = |mind: &mut Mind, (fetzer, targeted): (bool, bool), rolls: Vec<u32>| {
        mind.stands = 0;
        let near = hornets_sight(100.0, targeted);
        mind.cast(&near, &cast(fetzer), || true, &mut Script::new(rolls))
    };
    let art = Some(Pursues::MakesArt {
        art: casts::DARK_ELFS_ATTACKE,
    });
    // No other Fetzer fights the hero: 0x217 at once, standing a decision.
    let mut fetzer = fighting(202);
    assert_eq!(fetzer.mark(), casts::FETZER_CHOOSES);
    assert_eq!(
        decide(&mut fetzer, (false, false), vec![]),
        Some(Pursues::Faces)
    );
    assert_eq!(fetzer.mark(), casts::FETZER_PHASE);
    assert_eq!(fetzer.stands, 0);
    // Then by 50 p, 65 on niobium.
    assert_eq!(decide(&mut fetzer, (false, true), vec![63]), art);
    assert_eq!(decide(&mut fetzer, (false, true), vec![64]), None);
    // Another fights the hero, its own target fighting another: it stops, out of its fight,
    // and takes the idle action at its next thought, its mark kept.
    let mut idling = fighting(344);
    assert_eq!(
        decide(&mut idling, (true, false), vec![]),
        Some(Pursues::Idles)
    );
    assert_eq!(idling.mark(), casts::FETZER_CHOOSES);
    assert!(!idling.fighting() && idling.idle_asked);
    // Its next thought takes the idle action, a fidget at the roll 0, once.
    let senses = Senses {
        hero_size: SIZE,
        dt: 0.01,
        seen: false,
        here: Spot::default(),
        hero: at(100.0, 0.0),
        hero_moves: false,
        hero_held: false,
        looked_held: false,
        hero_idle: true,
        takes_on: true,
        walking: false,
        striking: false,
        hero_down: false,
        sliding: false,
        flight: false,
        foes: &[],
        listed: &[],
        own: 0.0,
        ranked: false,
        fellow_fights: false,
        followed: false,
        settled: Settled::default(),
    };
    let thought = idling.think(
        &senses,
        |_| true,
        || false,
        |_| true,
        &mut Script::new(vec![]),
    );
    assert_eq!(thought.fidget, Some(Fidget::Attack));
    assert!(!idling.idle_asked);
    // Its own target fighting it: 0x21B by 0 of 3, else 0x217, standing the decision.
    let mut fast = fighting(202);
    assert_eq!(
        decide(&mut fast, (true, true), vec![0]),
        Some(Pursues::Faces)
    );
    assert_eq!(fast.mark(), casts::FETZER_FAST);
    assert!(fast.fighting() && !fast.idle_asked);
    let mut plain = fighting(202);
    decide(&mut plain, (true, true), vec![2]);
    assert_eq!(plain.mark(), casts::FETZER_PHASE);
    // 0x21B by 15 p, 19 on niobium; 344 of 0x217 by 30 p, 39.
    assert_eq!(decide(&mut fast, (true, false), vec![17]), art);
    assert_eq!(decide(&mut fast, (true, false), vec![18]), None);
    let mut waiting = fighting(344);
    waiting.phase = Some(casts::FETZER_PHASE);
    assert_eq!(decide(&mut waiting, (false, false), vec![37]), art);
    assert_eq!(decide(&mut waiting, (false, false), vec![38]), None);
    // Struck while it chooses it takes its phase, and keeps it after.
    let mut struck = fighting(202);
    struck.fetzer_struck(0);
    assert_eq!(struck.mark(), casts::FETZER_FAST);
    struck.fetzer_struck(1);
    assert_eq!(struck.mark(), casts::FETZER_FAST);
    let mut other = fighting(344);
    other.fetzer_struck(1);
    assert_eq!(other.mark(), casts::FETZER_PHASE);
    // Of its phase 0x217 a whole boss keeps back as the mark's others.
    assert!(casts::KEEPS_BACK.contains(&other.mark()));
}

#[test]
fn a_brain_footer_stares_by_its_roll_its_deadline_and_its_strength() {
    use crate::spawning::Script;
    let cast = |stare| CastSight {
        ranged_target: false,
        stare,
        ..hornets_cast(0, (0, false), false)
    };
    let near = hornets_sight(300.0, false);
    let decide = |mind: &mut Mind, stare: Option<f32>, clear: bool, rolls: Vec<u32>| {
        mind.stands = 0;
        mind.cast(&near, &cast(stare), || clear, &mut Script::new(rolls))
    };
    // Its roll of 30 p, 6 on bronze: R(1, 100) of 5 passes, of 6 not.
    let mut footer = fighting(203);
    assert_eq!(decide(&mut footer, Some(0.5), true, vec![5, 0]), None);
    assert_eq!(
        decide(&mut footer, Some(0.5), true, vec![4, 0]),
        Some(Pursues::Stares { strength: 0.5 })
    );
    // It stands none after it, deciding again at its next tick (#4660).
    assert_eq!(footer.stands, 0);
    // Its deadline renewed as the casters', from the clock's whole second: none while it runs.
    let sight = cast(Some(0.5));
    let renewed = sight.now.floor()
        + f64::from(casts::deadline(
            footer.level,
            sight.elite,
            sight.hostiles,
            0,
        ));
    assert!((footer.cast_deadline - renewed).abs() < 1e-9);
    assert_eq!(decide(&mut footer, Some(0.5), true, vec![0, 0]), None);
    // Nor without a straight line, nor with its deadline more than 100 s ahead.
    let mut footer = fighting(351);
    assert_eq!(decide(&mut footer, Some(0.5), false, vec![0, 0]), None);
    footer.cast_deadline = 151.0;
    assert_eq!(decide(&mut footer, Some(0.5), true, vec![0, 0]), None);
    // Too weak: by a coin it fails, standing and its deadline renewed, or fights in melee.
    let mut weak = fighting(352);
    assert_eq!(decide(&mut weak, None, true, vec![0, 1]), None);
    assert_eq!(
        decide(&mut weak, None, true, vec![0, 0, 0]),
        Some(Pursues::Faces)
    );
    assert_eq!(weak.stands, 0);
    assert!(weak.cast_deadline > 50.0);
    // Its strength by the levels.
    let terms = (0.85, 1.0, 1.1);
    let close = |a: Option<f32>, b: f32| a.is_some_and(|a| (a - b).abs() < 1e-3);
    assert!(close(casts::stare_strength(20, 20, terms), 0.3));
    assert!(close(
        casts::stare_strength(22, 20, terms),
        0.3 + 0.4 * (31.0 / 29.0 - 1.0) / 0.1
    ));
    assert!(close(casts::stare_strength(30, 20, terms), 1.0));
    assert!(close(
        casts::stare_strength(17, 20, terms),
        0.1 + 0.2 * (26.0 / 29.0 - 0.85) / 0.15
    ));
    assert_eq!(casts::stare_strength(15, 20, terms), None);
    // At most 0.04 of the way to UnterExpVoll: none.
    assert_eq!(casts::stare_strength(50, 60, terms), None);
    assert!(casts::stare_strength(51, 60, terms).is_some());
    // Up to the hero's level 10 the threshold is (H + 6)/(H + 9), from 92 (H − 6)/(H + 9).
    assert!(close(
        casts::stare_strength(4, 5, terms),
        0.1 + 0.2 * (13.0 / 14.0 - 11.0 / 14.0) / (1.0 - 11.0 / 14.0)
    ));
    assert!(close(casts::stare_strength(92, 92, terms), 0.3));
    assert_eq!(casts::stare_strength(77, 92, terms), None);
    assert!(casts::stare_strength(80, 92, terms).is_some());
    assert_eq!(casts::stare_strength(179, 200, terms), None);
    // The balance's terms, the installation's defaults.
    assert_eq!(
        crate::fight::Rules::default().weighing_terms(),
        (0.85, 1.0, 1.1)
    );
    // Its kinds by its type.
    assert_eq!(
        casts::stare(203).map(|s| (s.variant, s.whole)),
        Some((10, 2))
    );
    let blue = casts::stare(351).unwrap();
    assert!(blue.spells && !blue.weapon_arts && blue.combos);
    let yellow = casts::stare(352).unwrap();
    assert!(!yellow.spells && yellow.weapon_arts && yellow.combos);
    assert_eq!(casts::stare(76), None);
}

#[test]
fn a_dryad_leaps_near_shoots_far_and_takes_its_bow_once_landed() {
    use crate::spawning::Script;
    let decide = |mind: &mut Mind, sight: &Pursuit, cast: &CastSight, rolls: Vec<u32>| {
        mind.stands = 0;
        mind.cast(sight, cast, || true, &mut Script::new(rolls))
    };
    let to = at(400.0, 0.0);
    let found = CastSight {
        ranged_target: false,
        leap: Some(to),
        group: GroupSight::default(),
        target_led: false,
        target_idle: false,
        ..hornets_cast(0, (0, false), false)
    };
    let none = hornets_cast(0, (0, false), false);
    let mut dryad = fighting(218);
    let reach = reach_f32(dryad.size(), SIZE);
    let near = hornets_sight(2.0 * reach.floor() - 1.0, false);
    let far = hornets_sight(2.0 * reach.floor(), false);
    // Near, in one decision of three, it leaps to the point found, or does nothing special.
    assert_eq!(
        decide(&mut dryad, &near, &found, vec![0]),
        Some(Pursues::Leaps(to))
    );
    // Its melee taken up from its start at the leap's end, it stands none after it (#4659).
    assert!(!dryad.cast_ordered() && dryad.stands == 0);
    assert_eq!(decide(&mut fighting(218), &near, &found, vec![1]), None);
    assert_eq!(decide(&mut fighting(218), &near, &none, vec![0]), None);
    // Nothing while it does not fight, or while it strikes.
    let mut idle = fighting(218);
    idle.fighting = false;
    assert_eq!(decide(&mut idle, &near, &found, vec![0]), None);
    let striking = Pursuit {
        striking: true,
        ..near
    };
    assert_eq!(decide(&mut fighting(218), &striking, &found, vec![0]), None);
    // Far, in one of six: 1062 by a roll of 0 of 3, else 1004 or 1008 by a coin; none here
    // with a bow, which orders it at its decision at range.
    for (rolls, art) in [
        (vec![1, 0], 1062),
        (vec![1, 1, 0], 1004),
        (vec![1, 2, 1], 1008),
    ] {
        assert_eq!(
            decide(&mut fighting(219), &far, &none, rolls),
            Some(Pursues::MakesArt { art }),
            "{art}"
        );
    }
    assert_eq!(decide(&mut fighting(218), &far, &none, vec![0]), None);
    let mut archer = fighting(218);
    archer.ranged = true;
    assert_eq!(decide(&mut archer, &far, &none, vec![1]), None);
    // Landed (`0x210`): far, its bow of the two by one coin (#4400); with one, nothing; near,
    // `0x20E`.
    for (coin, bow) in [(0, 1732), (1, 1733)] {
        let mut landed = fighting(218);
        landed.phase = Some(casts::DRYAD_LANDED);
        landed.stands = 0;
        let mut rolls = Script::new(vec![coin]);
        assert_eq!(
            landed.cast(&far, &none, || true, &mut rolls),
            Some(Pursues::TakesBow(bow))
        );
        assert_eq!(rolls.taken(), 1);
        assert!(landed.ranged);
    }
    let mut landed = fighting(218);
    landed.phase = Some(casts::DRYAD_LANDED);
    landed.ranged = true;
    assert_eq!(decide(&mut landed, &far, &none, vec![]), None);
    assert_eq!(decide(&mut landed, &near, &none, vec![]), None);
    assert_eq!(landed.mark(), 0x20E);
}

/// A dryad of `0x20E` with a bow orders its far art at its decision at range, its roll before
/// the band's test: outside the band it makes it, inside it its plain shot (#4930).
#[test]
fn a_dryad_with_a_bow_orders_its_far_art_at_its_decision_outside_its_shots_band() {
    use crate::spawning::Script;
    let dryad = || {
        let mut dryad = fighting(218);
        dryad.ranged = true;
        dryad
    };
    // At 700, at its roll, 1062, 1004 or 1008, its art's end leaving it to decide again as a
    // shot's does.
    for (rolls, art) in [
        (vec![1, 0], 1062),
        (vec![1, 1, 0], 1004),
        (vec![1, 2, 1], 1008),
    ] {
        let mut shooter = dryad();
        assert_eq!(
            shooter.pursue(&at_range(700.0, None), || true, &mut Script::new(rolls)),
            Some(Pursues::MakesArt { art }),
            "{art}"
        );
        assert!(shooter.shot && shooter.deciding);
    }
    // At another roll it orders nothing in that tick, as any archer.
    let mut shooter = dryad();
    let next = shooter.pursue(&at_range(700.0, None), || true, &mut Script::new(vec![0]));
    assert_eq!(next, None);
    assert!(!shooter.shot && !shooter.deciding);
    // At 400 the art rolled gives way to its plain shot, whose clip the next roll chooses.
    let mut rolls = Script::new(vec![1, 0, 3]);
    assert_eq!(
        dryad().pursue(&at_range(400.0, None), || true, &mut rolls),
        Some(Pursues::Shoots {
            choice: 3,
            chain: 1.0
        })
    );
    // From twice its reach on, which lies in the band, its roll taken before its shot's; not
    // nearer.
    let reach = reach_f32(dryad().size(), SIZE).floor();
    let rolls = || Script::new(vec![1, 0, 3, 0, 0]);
    for (d, choice) in [(2.0 * reach, 3), (2.0 * reach - 1.0, 1)] {
        assert!((250.0..=650.0).contains(&d), "{d}");
        assert_eq!(
            dryad().pursue(&at_range(d, None), || true, &mut rolls()),
            Some(Pursues::Shoots { choice, chain: 1.0 }),
            "{d}"
        );
    }
    // None landed (`0x210`), of a mark set to 0, of another type, or between its decisions.
    let mut landed = dryad();
    landed.phase = Some(casts::DRYAD_LANDED);
    let mut unmarked = dryad();
    unmarked.phase = Some(0);
    let mut moving = dryad();
    moving.deciding = false;
    for mut other in [landed, unmarked, archer(), moving] {
        let next = other.pursue(&at_range(700.0, None), || true, &mut rolls());
        assert!(!matches!(next, Some(Pursues::MakesArt { .. })), "{next:?}");
    }
}

/// A shot that starts with its target beyond 1,000 sends its shooter back to its decision, which
/// raises its chain as a call does, at most once until its next update (`0x4DCE48`, #4930).
#[test]
fn a_shot_started_beyond_1000_raises_the_chain_once_until_the_next_update() {
    let mut dryad = fighting(218);
    assert!(!dryad.starts_shot(FAR_SHOT));
    assert_eq!(dryad.chain(), 1.0);
    assert!(dryad.starts_shot(FAR_SHOT + 1.0));
    assert!(!dryad.starts_shot(1_200.0));
    assert!((dryad.chain() - 1.1).abs() < 1e-6);
    // Up to 1.7.
    for _ in 0..10 {
        dryad.begins_update(false);
        dryad.starts_shot(1_200.0);
    }
    assert!((dryad.chain() - 1.7).abs() < 1e-5, "{}", dryad.chain());
    // One of the heroes' class goes back to no decision.
    let mut hero_kind = fighting(218);
    hero_kind.class = HEROES_CLASS;
    assert!(!hero_kind.starts_shot(1_200.0));
    assert_eq!(hero_kind.chain(), 1.0);
}

#[test]
fn a_leaps_search_turns_by_a_tenth_from_its_angle_at_300_to_500() {
    use crate::spawning::Script;
    // From the angle 0, the first try 300 off along it; the second 0.1 on, 500 off.
    let mut tries = Vec::new();
    let found = casts::leap_point(at(0.0, 0.0), &mut Script::new(vec![0, 0, 200]), |to| {
        tries.push(to);
        tries.len() == 2
    });
    assert!((tries[0] - at(300.0, 0.0)).length() < 1e-3);
    let second = at(0.1f32.cos() * 500.0, 0.1f32.sin() * 500.0);
    assert_eq!(found, Some(tries[1]));
    assert!((tries[1] - second).length() < 1e-2);
    // None fits: some 603 tries, then none.
    let mut count = 0;
    let mut rng = crate::spawning::Rng::of(1, 2, 3);
    assert_eq!(
        casts::leap_point(at(0.0, 0.0), &mut rng, |_| {
            count += 1;
            false
        }),
        None
    );
    assert!((602..=604).contains(&count), "{count}");
}

#[test]
fn a_goblin_of_the_mark_0x400_runs_round_the_second_member_of_its_group_that_strikes() {
    use crate::spawning::Script;
    // `0x4DB4B7`–`0x4DB65A` (#4666): about the second other member that strikes, at
    // `⌊3·r/2⌋` and a random angle, standing 15 decisions; with fewer it fights hand to hand.
    let member = at(500.0, 200.0);
    let cast = |striker| CastSight {
        ranged_target: false,
        striker,
        ..hornets_cast(0, (0, false), false)
    };
    let sight = hornets_sight(150.0, false);
    let mut goblin = fighting(76);
    assert_eq!(goblin.mark(), casts::GOBLINS_MARK);
    let mut rolls = Script::new(vec![90]);
    let Some(Pursues::Strolls(to, true)) =
        goblin.cast(&sight, &cast(Some((member, SIZE))), || true, &mut rolls)
    else {
        panic!("no run round");
    };
    let round = (casts::GOBLINS_ROUND * reach_f32(goblin.size(), SIZE)).floor();
    assert!((to - (member + at(0.0, round))).length() < 1e-2, "{to:?}");
    assert_eq!(goblin.stands, casts::GOBLINS_STANDS);
    // Standing, it faces; with no second striker it fights hand to hand.
    assert_eq!(
        goblin.cast(&sight, &cast(Some((member, SIZE))), || true, &mut rolls),
        Some(Pursues::Faces)
    );
    let mut alone = fighting(76);
    assert_eq!(
        alone.cast(&sight, &cast(None), || true, &mut Script::new(vec![])),
        None
    );
    // Another mark's creature takes no such run.
    let mut other = fighting(77);
    assert_ne!(other.mark(), casts::GOBLINS_MARK);
    assert_eq!(
        other.cast(
            &sight,
            &cast(Some((member, SIZE))),
            || true,
            &mut Script::new(vec![90])
        ),
        None
    );
}

#[test]
fn a_casters_deadline_passes_below_the_whole_seconds_of_the_moment() {
    use crate::spawning::Script;
    // docs/re/ai.md, "The creatures' spells": the deadline is whole seconds, passed below the
    // whole seconds of the moment, so that a wait of `D` s passes `D` to `D + 1` s after it.
    assert!(!casts::deadline_passed(16.0, 16.99) && casts::deadline_passed(16.0, 17.0));
    // A magic skeleton of the mark 1 casts at 10.7, its deadline then 15 (its wait of 5 s at its
    // level 10), and casts again at 16.0, not at 15.99.
    let mut skeleton = Mind::new(at(0.0, 0.0), 0x1, (true, false), None, SPEEDS, (48, 5));
    skeleton.level = 10;
    skeleton.fighting = true;
    let sight = hornets_sight(270.0, false);
    // No stone, its casting path, its cast by a roll of 2, its deadline's roll or its run's.
    let mut decide = |now| {
        skeleton.cast_ends();
        let cast = CastSight {
            now,
            ..hornets_cast(0, (0, false), false)
        };
        let decided = skeleton.cast(&sight, &cast, || true, &mut Script::new(vec![0, 1, 2, 0]));
        (decided, skeleton.cast_deadline)
    };
    assert!(matches!(decide(10.7), (Some(Pursues::Casts { .. }), 15.0)));
    assert_eq!(decide(15.99), (Some(Pursues::Faces), 15.0));
    assert!(matches!(decide(16.0), (Some(Pursues::Casts { .. }), 21.0)));
    // A minimummy takes its dagger at 10.7, its deadline then 12, and again at 13.0, not at
    // 12.99.
    let mut mummy = fighting(192);
    let far = hornets_sight(3.0 * reach_f32(mummy.size(), SIZE), false);
    let mut decide = |now| {
        mummy.stands = 0;
        let cast = CastSight {
            now,
            elite: true,
            ..hornets_cast(0, (0, false), false)
        };
        let decided = mummy.cast(&far, &cast, || true, &mut Script::new(vec![0, 0]));
        (decided, mummy.cast_deadline)
    };
    assert_eq!(decide(10.7), (Some(Pursues::TakesDagger), 12.0));
    assert!(matches!(decide(12.99), (Some(Pursues::Strolls(..)), 12.0)));
    assert_eq!(decide(13.0), (Some(Pursues::TakesDagger), 15.0));
}

#[test]
fn a_minimummy_blinks_throws_runs_or_strikes() {
    use crate::spawning::Script;
    let cast = |elite, group_strike| CastSight {
        ranged_target: false,
        elite,
        group_strike,
        ..hornets_cast(0, (0, false), false)
    };
    let decide = |mind: &mut Mind, sight: &Pursuit, cast: &CastSight, rolls: Vec<u32>| {
        mind.stands = 0;
        mind.cast(sight, cast, || true, &mut Script::new(rolls))
    };
    let boss = cast(true, None);
    // Walking, it walks on.
    let mut mummy = fighting(192);
    let walking = Pursuit {
        walk: Some(Walking {
            target: at(0.0, 0.0),
            next: at(0.0, 0.0),
            comes_on: false,
            runs: false,
        }),
        ..hornets_sight(300.0, false)
    };
    assert_eq!(
        decide(&mut mummy, &walking, &boss, vec![]),
        Some(Pursues::Faces)
    );
    // A boss nearer than 1.5 reaches blinks to 3 reaches from the hero at its angle.
    let reach = reach_f32(mummy.size(), SIZE);
    let near = hornets_sight((1.5 * reach).floor() - 1.0, false);
    let Some(Pursues::BlinksTo(to)) = decide(&mut mummy, &near, &boss, vec![90]) else {
        panic!("no blink");
    };
    assert!(
        (to - (near.hero + at(0.0, 3.0 * reach))).length() < 1e-2,
        "{to:?}"
    );
    // Its deadline goes 2 s on only once the blink moved it.
    assert_eq!(mummy.cast_deadline, casts::NO_DEADLINE);
    mummy.mummy_blinked(50.0);
    assert!((mummy.cast_deadline - 52.0).abs() < 1e-9);
    // Its deadline running, it runs about the hero at 3 reaches, standing 15 decisions.
    let far = hornets_sight(3.0 * reach, false);
    let Some(Pursues::Strolls(to, true)) = decide(&mut mummy, &far, &boss, vec![0]) else {
        panic!("no run");
    };
    assert!(((to - far.hero).length() - 3.0 * reach).abs() < 1e-2);
    assert_eq!(mummy.stands, casts::MUMMY_STANDS);
    // Its deadline passed, by a coin of 0 it takes a dagger into its empty hand, and holding
    // one throws it and 2 to 4 more; Tuktuk whatever its deadline.
    assert_eq!(
        decide(&mut fighting(192), &far, &boss, vec![0]),
        Some(Pursues::TakesDagger)
    );
    let armed = CastSight {
        ranged_target: false,
        armed: true,
        ..boss
    };
    for (roll, more) in [(0, 2), (2, 4)] {
        let mut thrower = fighting(192);
        assert_eq!(
            decide(&mut thrower, &far, &armed, vec![0, roll]),
            Some(Pursues::ThrowsDaggers { more })
        );
        assert!(!thrower.cast_ordered() && thrower.stands == 0);
        assert!((thrower.cast_deadline - 52.0).abs() < 1e-9);
    }
    assert!(matches!(
        decide(&mut fighting(192), &far, &boss, vec![1, 0]),
        Some(Pursues::Strolls(..))
    ));
    let mut tuktuk = fighting(casts::TUKTUK);
    tuktuk.cast_deadline = 100.0;
    assert_eq!(
        decide(&mut tuktuk, &far, &cast(false, None), vec![0]),
        Some(Pursues::TakesDagger)
    );
    // A plain one: two of its group strike, it runs round the hero at 1.5 of its reach and
    // theirs.
    let mut plain = fighting(342);
    let Some(Pursues::Strolls(to, true)) =
        decide(&mut plain, &far, &cast(false, Some(SIZE)), vec![0])
    else {
        panic!("no round");
    };
    let round = (1.5 * reach_f32(plain.size(), SIZE)).floor();
    assert!(((to - far.hero).length() - round).abs() < 1e-2);
    // Else the Gladiator's Attacke by 40 p, 8 on bronze.
    let plain_cast = cast(false, None);
    assert_eq!(
        decide(&mut fighting(343), &far, &plain_cast, vec![6]),
        Some(Pursues::MakesArt {
            art: casts::GLADIATORS_ATTACKE
        })
    );
    assert_eq!(decide(&mut fighting(343), &far, &plain_cast, vec![7]), None);
    // At 1.5 reaches no blink; a deadline at the clock's second is not passed; the daggers'
    // and the plain one's deadlines 2 s on.
    let edge = hornets_sight((1.5 * reach).floor(), false);
    assert!(!matches!(
        decide(&mut fighting(192), &edge, &boss, vec![0, 0]),
        Some(Pursues::BlinksTo(_))
    ));
    let mut due = fighting(192);
    due.cast_deadline = 50.0;
    assert!(matches!(
        decide(&mut due, &far, &boss, vec![0]),
        Some(Pursues::Strolls(..))
    ));
    let mut thrower = fighting(192);
    decide(&mut thrower, &far, &boss, vec![0]);
    assert!((thrower.cast_deadline - 52.0).abs() < 1e-9);
    let mut striker = fighting(343);
    decide(&mut striker, &far, &plain_cast, vec![6]);
    assert!((striker.cast_deadline - 52.0).abs() < 1e-9);
    // The fogs' seconds.
    assert!((casts::blink_fog_seconds(10) - 2.2).abs() < 1e-5);
    assert!((casts::blink_fog_seconds(200) - 6.0).abs() < 1e-5);
}

#[test]
fn a_black_magician_casts_keeps_its_band_and_runs_about() {
    use crate::spawning::Script;
    let mut mage = Mind::new(at(0.0, 0.0), 0x1, (true, false), None, SPEEDS, (266, 2));
    mage.level = 10;
    assert!(mage.sent_at());
    let sight = |distance: f32| Pursuit {
        here: at(0.0, 0.0),
        hero: at(distance, 0.0),
        walk: None,
        striking: false,
        health: None,
        target_makes: false,
        listed: None,
        targeted: false,
        hero_size: SIZE,
        outdoors: true,
        fly_slot: false,
        ghost: false,
        ground: true,
        strikes_down: false,
        levels_meet: true,
        way: false,
        held: None,
        hired: false,
        boss: false,
        target_level: 1,
        time: 1.0,
    };
    let cast = CastSight {
        ranged_target: false,
        now: 50.0,
        at_hero: true,
        target_level: 3,
        held: false,
        uncaged: false,
        elite: false,
        hostiles: 0,
        crowded: false,
        nearest: true,
        scripted: 0,
        hero_low: false,
        followers: 0,
        friends: (false, false),
        id: 0,
        hornets: (0, false),
        hornet_lives: false,
        listed: 0,
        difficulty: Difficulty::Bronze,
        fetzer: false,
        stare: None,
        group_strike: None,
        striker: None,
        group_non_striker: false,
        armed: false,
        leap: None,
        group: GroupSight::default(),
        target_led: false,
        target_idle: false,
    };
    // At 500: no cage (0), its cast (1), its deadline's roll (0), the fireball (1 of 3).
    let mut rolls = Script::new(vec![0, 1, 0, 1]);
    assert_eq!(
        mage.cast(&sight(500.0), &cast, || true, &mut rolls),
        Some(Pursues::Casts {
            spell: crate::spells::FIREBALL,
            variant: 0
        })
    );
    // Near after its cast, it walks back to 270 from its target; slowed to 0.1 or less, not
    // (`0x4D61F8`–`0x4D622E`).
    let slowed = Pursuit {
        time: casts::SLOWED_TO,
        ..sight(200.0)
    };
    let mut rolls = Script::new(vec![0]);
    assert_ne!(
        mage.clone().cast(&slowed, &cast, || true, &mut rolls),
        Some(Pursues::KeepsBand(at(-70.0, 0.0)))
    );
    let mut rolls = Script::new(vec![0]);
    assert_eq!(
        mage.cast(&sight(200.0), &cast, || true, &mut rolls),
        Some(Pursues::KeepsBand(at(-70.0, 0.0)))
    );
    // At 500, its deadline running: no cast (0), it stays by its roll of 0 of 10.
    let mut rolls = Script::new(vec![0, 0, 0]);
    assert_eq!(
        mage.cast(&sight(500.0), &cast, || true, &mut rolls),
        Some(Pursues::Faces)
    );
    // At 300 without a cast it runs to a point 300 about its target, then stands 3 ticks.
    mage.mirrors = 0;
    let mut rolls = Script::new(vec![0, 0, 0, 0]);
    assert_eq!(
        mage.cast(&sight(380.0), &cast, || true, &mut rolls),
        Some(Pursues::Strolls(at(680.0, 0.0), true))
    );
    assert_eq!(mage.stands, casts::MAGE_RUN_STANDS);
}

#[test]
fn the_god_and_anducar_fight_hand_to_hand_after_some_turns() {
    use crate::spawning::Script;
    let sight = |distance: f32| Pursuit {
        here: at(0.0, 0.0),
        hero: at(distance, 0.0),
        walk: None,
        striking: false,
        health: None,
        target_makes: false,
        listed: None,
        targeted: false,
        hero_size: SIZE,
        outdoors: true,
        fly_slot: false,
        ghost: false,
        ground: true,
        strikes_down: false,
        levels_meet: true,
        way: false,
        held: None,
        hired: false,
        boss: false,
        target_level: 1,
        time: 1.0,
    };
    let cast = CastSight {
        ranged_target: false,
        now: 50.0,
        at_hero: false,
        target_level: 3,
        held: false,
        uncaged: false,
        elite: false,
        hostiles: 0,
        crowded: false,
        nearest: true,
        scripted: 0,
        hero_low: false,
        followers: 0,
        friends: (false, false),
        id: 0,
        hornets: (0, false),
        hornet_lives: false,
        listed: 0,
        difficulty: Difficulty::Bronze,
        fetzer: false,
        stare: None,
        group_strike: None,
        striker: None,
        group_non_striker: false,
        armed: false,
        leap: None,
        group: GroupSight::default(),
        target_led: false,
        target_idle: false,
    };
    // At 500 with no deadline, no cast (0) and staying (0 of 2), each turns, then by a roll of
    // four the god faces its target on 0 alone and Anducar's copy on all but 0; a black
    // magician draws no such roll.
    let decides = |creature: u32, turn: u32| {
        let mut mind = Mind::new(
            at(0.0, 0.0),
            0x1,
            (true, false),
            None,
            SPEEDS,
            (creature, 2),
        );
        mind.level = 10;
        assert!(mind.sent_at());
        mind.cast(
            &sight(500.0),
            &cast,
            || true,
            &mut Script::new(vec![0, 0, turn]),
        )
    };
    assert_eq!(decides(casts::GOD, 0), Some(Pursues::Faces));
    assert_eq!(decides(casts::GOD, 1), None);
    assert_eq!(decides(casts::GOD, 3), None);
    assert_eq!(decides(casts::ANDUCAR, 0), None);
    assert_eq!(decides(casts::ANDUCAR, 3), Some(Pursues::Faces));
    assert_eq!(decides(266, 1), Some(Pursues::Faces));
}

#[test]
fn a_magician_of_the_mark_8_whose_target_fights_it_ends_its_stand_fleeing_or_striking() {
    use crate::spawning::Script;
    let mage_of = |creature| {
        let mut mage = Mind::new(
            at(0.0, 0.0),
            0x1,
            (true, false),
            None,
            SPEEDS,
            (creature, 2),
        );
        mage.level = 10;
        assert!(mage.sent_at());
        mage.stands = casts::MAGE_RUN_STANDS;
        mage
    };
    let sight = |distance: f32, targeted: bool| Pursuit {
        here: at(0.0, 0.0),
        hero: at(distance, 0.0),
        walk: None,
        striking: false,
        health: None,
        target_makes: false,
        listed: None,
        targeted,
        hero_size: SIZE,
        outdoors: true,
        fly_slot: false,
        ghost: false,
        ground: true,
        strikes_down: false,
        levels_meet: true,
        way: false,
        held: None,
        hired: false,
        boss: false,
        target_level: 1,
        time: 1.0,
    };
    let cast = |target_level| CastSight {
        ranged_target: false,
        now: 50.0,
        at_hero: true,
        target_level,
        held: false,
        uncaged: false,
        elite: false,
        hostiles: 0,
        crowded: false,
        nearest: true,
        scripted: 0,
        hero_low: false,
        followers: 0,
        friends: (false, false),
        id: 0,
        hornets: (0, false),
        hornet_lives: false,
        listed: 0,
        difficulty: Difficulty::Bronze,
        fetzer: false,
        stare: None,
        group_strike: None,
        striker: None,
        group_non_striker: false,
        armed: false,
        leap: None,
        group: GroupSight::default(),
        target_led: false,
        target_idle: false,
    };
    let decide = |mage: &mut Mind, sight: &Pursuit, level, rolls: Vec<u32>| {
        mage.cast(sight, &cast(level), || true, &mut Script::new(rolls))
    };
    // A target that does not fight it: it stands on, its count falling.
    let mut mage = mage_of(266);
    assert_eq!(
        decide(&mut mage, &sight(300.0, false), 12, vec![]),
        Some(Pursues::Faces)
    );
    assert_eq!(mage.stands, casts::MAGE_RUN_STANDS - 1);
    // Its target two levels above it fights it: by the coin's 1 it flees 700 from it, once.
    assert_eq!(
        decide(&mut mage, &sight(300.0, true), 12, vec![1]),
        Some(Pursues::Flees(at(-700.0, 0.0)))
    );
    assert_eq!(mage.stands, 0);
    assert!(mage.fled());
    // Fled already, it strikes at once wherever it stands, by its clip's choice.
    mage.stands = 2;
    assert_eq!(
        decide(&mut mage, &sight(300.0, true), 12, vec![3]),
        Some(Pursues::Strikes(Some(3)))
    );
    // By the coin's 0 it strikes; a target one level above it, a boss and a target that makes an
    // art or a spell draw no coin.
    let mut mage = mage_of(266);
    assert_eq!(
        decide(&mut mage, &sight(300.0, true), 12, vec![0, 4]),
        Some(Pursues::Strikes(Some(4)))
    );
    for (level, boss, makes) in [(11, false, false), (12, true, false), (12, false, true)] {
        let mut mage = mage_of(266);
        let sight = Pursuit {
            boss,
            target_makes: makes,
            ..sight(300.0, true)
        };
        assert_eq!(
            decide(&mut mage, &sight, level, vec![2]),
            Some(Pursues::Strikes(Some(2)))
        );
        assert!(!mage.fled());
    }
    // Sharifo flees whatever else holds.
    let mut sharifo = mage_of(casts::SHARIFO);
    assert_eq!(
        decide(&mut sharifo, &sight(300.0, true), 1, vec![]),
        Some(Pursues::Flees(at(-700.0, 0.0)))
    );
    // Nearer than the band's lower bound, or on another level, the attack's start refuses its
    // strike.
    let mut mage = mage_of(266);
    assert_eq!(
        decide(&mut mage, &sight(20.0, true), 1, vec![]),
        Some(Pursues::Refused)
    );
    let mut mage = mage_of(266);
    let apart = Pursuit {
        levels_meet: false,
        ..sight(300.0, true)
    };
    assert_eq!(decide(&mut mage, &apart, 1, vec![]), Some(Pursues::Refused));
    assert_eq!(mage.stands, 0);
    // The band's lower bound, the reach less 15, from wherever it stands: at it it strikes.
    let lo = reach_f32(mage_of(266).size(), SIZE) - 15.0;
    for (distance, strikes) in [(lo, true), (lo - 1.0, false)] {
        let mut mage = mage_of(266);
        let off = Pursuit {
            here: at(100.0, 50.0),
            hero: at(100.0 + distance, 50.0),
            ..sight(300.0, true)
        };
        let decided = if strikes {
            Pursues::Strikes(Some(2))
        } else {
            Pursues::Refused
        };
        assert_eq!(decide(&mut mage, &off, 1, vec![2]), Some(decided));
    }
}

#[test]
fn anducars_demon_beyond_400_stays_its_count_set() {
    use crate::spawning::Script;
    let mut demon = Mind::new(
        at(0.0, 0.0),
        0x1,
        (true, false),
        None,
        SPEEDS,
        (casts::ANDUCARS_DEMON, 2),
    );
    demon.level = 30;
    assert!(demon.sent_at());
    let sight = Pursuit {
        here: at(0.0, 0.0),
        hero: at(500.0, 0.0),
        walk: None,
        striking: false,
        health: None,
        target_makes: false,
        listed: None,
        targeted: false,
        hero_size: SIZE,
        outdoors: true,
        fly_slot: false,
        ghost: false,
        ground: true,
        strikes_down: false,
        levels_meet: true,
        way: false,
        held: None,
        hired: false,
        boss: false,
        target_level: 1,
        time: 1.0,
    };
    let cast = CastSight {
        ranged_target: false,
        now: 50.0,
        at_hero: true,
        target_level: 3,
        held: false,
        uncaged: false,
        elite: false,
        hostiles: 0,
        crowded: false,
        nearest: true,
        scripted: 0,
        hero_low: false,
        followers: 0,
        friends: (false, false),
        id: 0,
        hornets: (0, false),
        hornet_lives: false,
        listed: 0,
        difficulty: Difficulty::Bronze,
        fetzer: false,
        stare: None,
        group_strike: None,
        striker: None,
        group_non_striker: false,
        armed: false,
        leap: None,
        group: GroupSight::default(),
        target_led: false,
        target_idle: false,
    };
    // No cage (0), no cast (0), no stay by its roll (1), its stay beyond 400 (0 or 1 of 3), which
    // neither turns it nor walks it.
    for roll in [0, 1] {
        demon.stands = 0;
        let mut rolls = Script::new(vec![0, 0, 1, roll]);
        assert_eq!(
            demon.cast(&sight, &cast, || true, &mut rolls),
            Some(Pursues::Stays)
        );
        assert_eq!(demon.stands, casts::MAGE_RUN_STANDS);
    }
    // Its third case beyond 400, and any at 400, runs 700 about its target, at a run.
    for (x, roll) in [(500.0, 2), (400.0, 0)] {
        demon.stands = 0;
        let sight = Pursuit {
            hero: at(x, 0.0),
            ..sight
        };
        let mut rolls = Script::new(vec![0, 0, 1, roll, 0]);
        assert_eq!(
            demon.cast(&sight, &cast, || true, &mut rolls),
            Some(Pursues::Strolls(at(x + 700.0, 0.0), true))
        );
        assert_eq!(demon.stands, casts::MAGE_RUN_STANDS);
    }
}

#[test]
fn an_attack_turns_one_of_a_friendly_pair_against_every_side() {
    let (monster, townsman) = ((2, 33), (3, 688));
    // Two monsters, friends: the attacker, hostile to the heroes, turns.
    assert_eq!(attack_sides(monster, Some(monster), false), Sided::Attacker);
    // Two townsfolk: none, but where a group attacks a group, the target.
    assert_eq!(
        attack_sides(townsman, Some(townsman), false),
        Sided::Neither
    );
    assert_eq!(attack_sides(townsman, Some(townsman), true), Sided::Target);
    // Against the hero: a monster is hostile already, a townsman stays its friend.
    assert_eq!(attack_sides(monster, None, false), Sided::Neither);
    assert_eq!(attack_sides(townsman, None, false), Sided::Neither);
    // The side turned is hostile to and from every side.
    assert!(hostile(AGAINST_EVERY_SIDE, 33, 2, 33) && hostile(2, 33, AGAINST_EVERY_SIDE, 33));
}

fn at(x: f32, y: f32) -> Spot {
    Spot::new(x, y)
}

#[test]
fn a_group_steps_by_its_fellows_step_each_and_its_home_within_50() {
    let mut thief = Mind::new(at(0.0, 0.0), 0x1, (true, false), Some(3), SPEEDS, (307, 14));
    let mut rng = Rng::of(48, 38, 0);
    for _ in 0..20 {
        let target = thief.fellow_steps(at(100.0, 100.0), at(300.0, -40.0), &mut rng);
        assert!((target.x - 400.0).abs() <= 50.0 && (target.y - 60.0).abs() <= 50.0);
        let home = thief.home - target;
        assert!(home.x.abs() <= 50.0 && home.y.abs() <= 50.0);
    }
    // docs/re/ai.md, "The idle action": one that bears a name of its own steps with its fellows,
    // its home left where it was.
    let mut named = Mind::new(at(0.0, 0.0), 0x1, (true, false), Some(3), SPEEDS, (267, 14));
    named.named = true;
    let target = named.fellow_steps(at(100.0, 100.0), at(300.0, -40.0), &mut rng);
    assert!((target.x - 400.0).abs() <= 50.0 && (target.y - 60.0).abs() <= 50.0);
    assert_eq!(named.home, at(0.0, 0.0));
}

#[test]
fn a_hire_keeps_the_kept_body_and_the_high_bits_and_drops_the_modes() {
    // The Dark Elf's quest master of the word 0x2000, hired (probed for #4268).
    assert_eq!(hired_flags(0x2000), 0x2100);
    assert_eq!(hired_flags(0), FOLLOWS);
    // A guard's and a townsperson's modes, the boss's and the juggler's bits go.
    assert_eq!(hired_flags(0x4000 | 0x8 | 0x8_0000 | 0x1000_0000), FOLLOWS);
    // A sight pending, the raised dead's and the parting's hold stay, with the high bits.
    let kept = SIGHT | 0x200_0000 | 0x800_0000 | 0x8000_0000 | 0x2_0000 | 0x4_0000;
    assert_eq!(hired_flags(kept | 0xFFF), kept | FOLLOWS);
    assert_eq!(hired_flags(u32::MAX), 0xEFF6_2100);
    // An escort's hire keeps the same and takes the flag 4 in place of the follower's (#4391).
    assert_eq!(escorted_flags(0x2000), 0x2004);
    assert_eq!(escorted_flags(kept | 0xFFF), kept | ESCORTED);
    assert_eq!(escorted_flags(hired_flags(u32::MAX)), 0xEFF6_2004);
}

#[test]
fn a_follower_keeps_the_band_of_150_to_240_about_its_master() {
    let master = at(1000.0, 1000.0);
    let off = |d: f32| keeps(at(1000.0 + d, 1000.0), master);
    // The distance rounded to the nearest: 1,500.4 is 1,500 and 240.4 is 240, 149.4 is 149.
    assert_eq!(off(1_500.6), Keeps::PutNear);
    assert_eq!(off(1_500.4), Keeps::Walks);
    assert_eq!(off(240.6), Keeps::Walks);
    assert_eq!([240.4, 200.0, 149.5].map(off), [Keeps::Stands; 3]);
    assert_eq!(off(149.4), Keeps::StepsOff);
    // On its way to the master it heads again from beyond 270 and stops within 170 on the
    // master's floor; stepping off it does neither.
    let way =
        |d: f32, same_floor, off| on_the_way(at(1000.0 + d, 1000.0), master, same_floor, off, true);
    assert_eq!(way(300.0, true, false), Some(OnTheWay::HeadsAgain));
    assert_eq!(way(270.0, true, false), None);
    assert_eq!(way(185.0, true, false), None);
    assert_eq!(way(170.0, true, false), None);
    assert_eq!(way(169.0, true, false), Some(OnTheWay::Stops));
    // On another floor it does not stop within 170, still heads again beyond 270, and is put
    // near beyond 1,500.
    assert_eq!(way(100.0, false, false), None);
    assert_eq!(way(300.0, false, false), Some(OnTheWay::HeadsAgain));
    assert_eq!(way(1_600.0, false, false), Some(OnTheWay::PutNear));
    // One not re-aimed walks on, and stops all the same on the master's floor.
    let held_off = |d: f32| on_the_way(at(1000.0 + d, 1000.0), master, true, false, false);
    assert_eq!(held_off(300.0), None);
    assert_eq!(held_off(160.0), Some(OnTheWay::Stops));
    assert_eq!(held_off(1_600.0), Some(OnTheWay::PutNear));
    assert_eq!(way(200.0, true, false), None);
    assert_eq!(way(160.0, true, false), Some(OnTheWay::Stops));
    assert_eq!(way(100.0, true, true), None);
    assert_eq!(way(1_600.0, true, true), Some(OnTheWay::PutNear));
    // Farther than 2,000 it is put near the master whatever it does, as the master stands, and
    // not while the master walks.
    assert!(pulled(at(3_001.0, 1000.0), master, true));
    assert!(!pulled(at(2_999.0, 1000.0), master, true));
    assert!(!pulled(at(3_000.0, 1000.0), master, true));
    assert!(!pulled(at(3_100.0, 1000.0), master, false));
}

#[test]
fn an_escort_steps_off_220_at_random_and_stands_far_from_a_fight() {
    let mut dice = crate::spawning::Rng::of(50, 39, 0);
    let master = Spot::new(1_000.0, 2_000.0);
    let points = escort_stepping_off(master, 0, &mut dice);
    assert_eq!(points.len(), 10);
    for (point, on) in points {
        assert!(((point - master).length() - 220.0).abs() < 0.01);
        assert_eq!(on, 0);
    }
    let here = Spot::new(1_000.0, 1_400.0);
    // The hero is in danger while a hostile is nearer than 300 or the master fights.
    assert!(escort_danger(Some(250.0), false) && escort_danger(None, true));
    assert!(!escort_danger(Some(300.0), false) && !escort_danger(None, false));
    // 600 from its master it stands in danger; within 500 it flees, at 500 too.
    assert!(escort_stands(here, master, true) && !escort_stands(here, master, false));
    assert!(!escort_flees(here, master, true));
    let near = Spot::new(1_000.0, 1_500.0);
    assert!(!escort_stands(near, master, true) && escort_flees(near, master, true));
    assert!(!escort_flees(near, master, false));
    // Walking, it heads for its master again but while a hostile is nearer than 300.
    assert!(escort_reaimed(None) && escort_reaimed(Some(300.0)));
    assert!(!escort_reaimed(Some(299.0)));
}

#[test]
fn a_healer_heals_its_master_near_and_wounded_out_of_its_band() {
    let master = Spot::new(1_000.0, 2_000.0);
    let at = |d: f32| Spot::new(1_000.0, 2_000.0 - d);
    let heal = u8::try_from(casts::HEAL).unwrap();
    // The novice beside the Vampiress at 40 of 129, and at 86, two thirds whole; not at 87.
    assert!(heals_master(heal, at(100.0), master, (40, 129)));
    assert!(heals_master(heal, at(100.0), master, (86, 129)));
    assert!(!heals_master(heal, at(100.0), master, (87, 129)));
    // Farther than 240 up to 350, not at 350; not in its band, where it does nothing.
    assert!(heals_master(heal, at(300.0), master, (40, 129)));
    assert!(heals_master(heal, at(349.0), master, (40, 129)));
    assert!(!heals_master(heal, at(350.0), master, (40, 129)));
    assert!(!heals_master(heal, at(200.0), master, (40, 129)));
    assert!(heals_master(heal, at(149.0), master, (40, 129)));
    assert!(heals_master(heal, at(241.0), master, (40, 129)));
    // Only the heal's mark.
    assert!(!heals_master(5, at(100.0), master, (40, 129)));
    assert!(!heals_master(0, at(100.0), master, (40, 129)));
    assert_eq!(HEALS_WITHIN, 350.0);
}

#[test]
fn a_follower_steps_off_ahead_of_its_master_then_behind_and_aside() {
    // Each axis by a roll of its own, the y's first: 0 turns it by −50/60, 100 by +50/60.
    struct Rolls(Vec<u32>);
    impl crate::spawning::Dice for Rolls {
        fn below(&mut self, _: u32) -> u32 {
            self.0.remove(0)
        }
    }
    let mut rolls = Rolls(vec![0, 100, 50, 50, 50, 50, 50, 50]);
    let points = stepping_off(at(0.0, 0.0), 0.0, 0, &mut rolls).map(|(point, floor)| {
        // On the ground, on the ground.
        assert_eq!(floor, 0);
        point
    });
    let turn = 50.0_f32 / 60.0;
    let near = |p: Spot, x: f32, y: f32| (p.x - x).abs() < 0.01 && (p.y - y).abs() < 0.01;
    assert!(
        near(points[0], 195.0 * turn.cos(), -195.0 * turn.sin()),
        "{:?}",
        points[0]
    );
    // Then the other way and either side, unturned.
    assert!(points[1].x < -194.9 && points[1].y.abs() < 0.2);
    assert!(near(
        points[2],
        195.0 * 1.51_f32.cos(),
        195.0 * 1.51_f32.sin()
    ));
    assert!(near(
        points[3],
        195.0 * 1.51_f32.cos(),
        -195.0 * 1.51_f32.sin()
    ));
}

#[test]
fn a_follower_on_a_floor_rolls_each_points_floor_before_it() {
    struct Rolls(Vec<(u32, u32)>);
    impl crate::spawning::Dice for Rolls {
        fn below(&mut self, n: u32) -> u32 {
            let (wanted, roll) = self.0.remove(0);
            assert_eq!(n, wanted);
            roll
        }
    }
    // On floor 2: a floor of 0 to 2, then the point's two axes, for each point.
    let mut rolls = Rolls(
        [0, 2, 1, 2]
            .into_iter()
            .flat_map(|floor| [(3, floor), (101, 50), (101, 50)])
            .collect(),
    );
    let points = stepping_off(at(0.0, 0.0), 0.0, 2, &mut rolls);
    assert_eq!(points.map(|(_, floor)| floor), [0, 2, 1, 2]);
    assert!(points[0].0.x > 194.9 && points[1].0.x < -194.9);
}

#[test]
fn a_follower_far_away_is_put_behind_its_master_first() {
    let points: Vec<Spot> = put_near(at(0.0, 0.0), 0.0, put_radius(1.0, None)).collect();
    assert_eq!(points.len(), 63);
    assert!((points[0].x + 1024.0).abs() < 0.01 && points[0].y.abs() < 0.01);
    let near: Vec<Spot> = put_near(at(0.0, 0.0), 0.0, put_radius(2.0, None))
        .take(1)
        .collect();
    assert!((near[0].length() - 512.0).abs() < 0.01);
}

#[test]
fn a_follower_takes_the_second_hostile_near_its_master_else_the_masters_target() {
    let wolf = Mind::new(
        Spot::default(),
        FOLLOWS,
        (false, true),
        None,
        SPEEDS,
        (588, 6),
    );
    let master = at(0.0, 0.0);
    assert_eq!(
        wolf.helps(master, Some(1), Some((2, at(300.0, 0.0)))),
        Some(2)
    );
    assert_eq!(
        wolf.helps(master, Some(1), Some((2, at(400.0, 0.0)))),
        Some(1)
    );
    assert_eq!(wolf.helps(master, Some(1), None), Some(1));
    assert_eq!(wolf.helps(master, None, Some((2, at(10.0, 0.0)))), None);
    // A creature that comes at the master sends it within 350, from afar 600: one with a ranged
    // weapon, of the marks 1, 4 or `0x20`, or of a scripts' spell (`0x4E0084`–`0x4E00B5`).
    assert!(defends(master, at(340.0, 0.0), false));
    assert!(!defends(master, at(360.0, 0.0), false));
    assert!(defends(master, at(590.0, 0.0), true));
    assert!(!defends(master, at(610.0, 0.0), true));
    let afar = |ranged, mark, spell| {
        defends(
            master,
            at(500.0, 0.0),
            alerts_from_afar(ranged, mark, spell),
        )
    };
    assert!(afar(true, 0, 0) && afar(false, 1, 0) && afar(false, 4, 0) && afar(false, 0x20, 0));
    assert!(afar(false, 0, 7) && afar(false, 0x21, 0));
    assert!(
        !afar(false, 0, 0) && !afar(false, 2, 0) && !afar(false, 8, 0) && !afar(false, 0x218, 0)
    );
    // A strike at the master sends it at the second hostile within 300, else the attacker.
    let struck = at(1_000.0, 0.0);
    assert_eq!(answers_strike(struck, 1, Some((2, at(1_290.0, 0.0)))), 2);
    assert_eq!(answers_strike(struck, 1, Some((2, at(1_000.0, 300.0)))), 1);
    assert_eq!(answers_strike(struck, 1, Some((2, at(1_310.0, 0.0)))), 1);
    assert_eq!(answers_strike(struck, 1, None), 1);
    // Sent at a foe it fights, but not twice, and no leash takes it home.
    let mut wolf = wolf;
    assert!(wolf.follows() && wolf.sent_at() && wolf.fighting());
    assert!(!wolf.sent_at());
}

#[test]
fn a_creature_wounded_to_a_third_flees_once_near_a_hero_that_makes_no_art() {
    let goblin = Mind::new(Spot::default(), 0x1, (true, false), None, SPEEDS, (76, 2));
    let health = |current| (current, 72);
    assert!(flees(health(24), 150.0, &goblin, (false, false), 0));
    // A boss never flees (#4365).
    assert!(!flees(health(24), 150.0, &goblin, (false, true), 0));
    // More than a third left, too far, the hero making an art or a spell (a plain strike
    // refuses none, #2497), or not this tick: it stays.
    assert!(!flees(health(25), 150.0, &goblin, (false, false), 0));
    assert!(!flees(health(24), 200.0, &goblin, (false, false), 0));
    assert!(!flees(health(24), 150.0, &goblin, (true, false), 0));
    assert!(!flees(health(24), 150.0, &goblin, (false, false), 3));
    // Once a fight, and never a creature of the classes 1 and 5.
    let fled = Mind {
        fled: true,
        ..goblin.clone()
    };
    assert!(!flees(health(10), 150.0, &fled, (false, false), 0));
    let hero_like = Mind::new(Spot::default(), 0x1, (true, false), None, SPEEDS, (7, 1));
    assert!(!flees(health(10), 150.0, &hero_like, (false, false), 0));
}

#[test]
fn a_struck_guard_that_fights_a_living_foe_runs_off_and_the_others_stand() {
    let mut guard = on_guard();
    assert!(!guard.hostile());
    // Out of a fight it stands, and fighting none that lives too.
    assert!(!guard.runs_off_struck(false, (false, false), true));
    guard.fighting = true;
    assert!(guard.runs_off_struck(false, (false, false), true));
    assert!(!guard.runs_off_struck(false, (false, false), false));
    // The hero's follower, a horse, one riding or owning a horse of its own (#5574) and an animal
    // stand.
    assert!(!guard.runs_off_struck(true, (false, false), true));
    assert!(!guard.runs_off_struck(false, (true, false), true));
    assert!(!guard.runs_off_struck(false, (false, true), true));
    let riding = Mind {
        rides: true,
        ..guard.clone()
    };
    assert!(!riding.runs_off_struck(false, (false, false), true));
    let animal = Mind {
        side: ANIMALS,
        ..guard.clone()
    };
    assert!(!animal.hostile() && !animal.runs_off_struck(false, (false, false), true));
    // One hostile to the hero turns on its attacker instead.
    let mut goblin = Mind::new(Spot::default(), 0x1, (true, false), None, SPEEDS, (76, 2));
    goblin.fighting = true;
    assert!(goblin.hostile() && !goblin.runs_off_struck(false, (false, false), true));
}

#[test]
fn a_struck_creature_runs_off_700_from_its_target_or_about_itself() {
    let mut none = crate::spawning::Script::new(Vec::new());
    // From 10 to 1,000 off its target, 700 beyond its place along the line from it.
    assert_eq!(
        runs_off(at(110.0, 50.0), at(100.0, 50.0), &mut none),
        at(810.0, 50.0)
    );
    assert_eq!(
        runs_off(at(0.0, -1_000.0), at(0.0, 0.0), &mut none),
        at(0.0, -1_700.0)
    );
    // Nearer or farther, a point within 400 of itself along each axis.
    let mut rolls = crate::spawning::Script::new(vec![0, 800, 400, 0]);
    assert_eq!(
        runs_off(at(9.0, 0.0), at(0.0, 0.0), &mut rolls),
        at(-391.0, 400.0)
    );
    assert_eq!(
        runs_off(at(1_001.0, 0.0), at(0.0, 0.0), &mut rolls),
        at(1_001.0, -400.0)
    );
}

#[test]
fn a_creature_ordered_off_runs_on_until_its_run_ends_and_then_comes_on() {
    let sight = Pursuit {
        hero_size: SIZE,
        outdoors: true,
        fly_slot: false,
        ghost: false,
        ground: true,
        strikes_down: false,
        levels_meet: true,
        way: false,
        held: None,
        hired: false,
        boss: false,
        target_level: 1,
        here: at(0.0, 0.0),
        hero: at(300.0, 0.0),
        walk: Some(Walking {
            target: at(-700.0, 0.0),
            next: at(-700.0, 0.0),
            comes_on: false,
            runs: true,
        }),
        striking: false,
        health: None,
        target_makes: false,
        listed: None,
        targeted: false,
        time: 1.0,
    };
    let mut guard = on_guard();
    guard.fighting = true;
    // Taking its place about its target, or stepped back, its fight would steer it at its
    // target at once; ordered off, its run goes on.
    for (placing, stepped) in [(Some(true), false), (None, true)] {
        let mut mind = Mind {
            placing,
            stepped,
            ..guard.clone()
        };
        let mut rolls = crate::spawning::Script::new(vec![1; 4]);
        assert!(matches!(
            mind.pursue(&sight, || true, &mut rolls),
            Some(Pursues::ComesOn { .. })
        ));
        let mut mind = Mind {
            placing,
            stepped,
            ..guard.clone()
        };
        mind.ordered_off();
        let mut rolls = crate::spawning::Script::new(vec![1; 4]);
        assert_eq!(mind.pursue(&sight, || true, &mut rolls), None);
    }
    // Its run over, it comes on at its target again.
    let ended = Pursuit {
        walk: None,
        ..sight
    };
    let mut rolls = crate::spawning::Script::new(vec![1; 4]);
    assert!(matches!(
        guard.pursue(&ended, || true, &mut rolls),
        Some(Pursues::ComesOn { .. })
    ));
}

#[test]
fn the_hero_of_set_58_strikes_down_a_creature_that_would_flee_it() {
    let sight = |strikes_down| Pursuit {
        hero_size: SIZE,
        outdoors: true,
        fly_slot: false,
        ghost: false,
        ground: true,
        strikes_down,
        levels_meet: true,
        way: false,
        held: None,
        hired: false,
        boss: false,
        target_level: 1,
        here: at(0.0, 0.0),
        hero: at(150.0, 0.0),
        walk: None,
        striking: false,
        health: Some((10, 72)),
        target_makes: false,
        listed: None,
        targeted: false,
        time: 1.0,
    };
    let mut mind = Mind::new(Spot::default(), 0x1, (true, false), None, SPEEDS, (76, 6));
    mind.fighting = true;
    let mut rolls = crate::spawning::Script::new(vec![0; 4]);
    assert_eq!(
        mind.pursue(&sight(true), || true, &mut rolls),
        Some(Pursues::StruckDown)
    );
    // Struck down, it has not fled, and so may flee or be struck down again.
    assert!(!mind.fled);
    let mut rolls = crate::spawning::Script::new(vec![0; 4]);
    assert!(matches!(
        mind.pursue(&sight(false), || true, &mut rolls),
        Some(Pursues::Flees(_))
    ));
    assert!(mind.fled);
    // The levels: the hero's, twice the difficulty's index and 2 at least the creature's on
    // bronze's scale.
    assert!(struck_down(10, Difficulty::Bronze, 12));
    assert!(!struck_down(10, Difficulty::Bronze, 13));
    assert!(struck_down(10, Difficulty::Niobium, 20));
    assert!(!struck_down(10, Difficulty::Niobium, 21));
}

#[test]
fn a_boss_never_flees_and_a_levelled_creature_counts_as_fled() {
    // docs/re/fight.md, "Melee: the AI's state 4" and "Bosses and champions" (#4365): at a third
    // of its health, within 199 of a hero that makes no art.
    let sight = |boss| Pursuit {
        hero_size: SIZE,
        outdoors: true,
        fly_slot: false,
        ghost: false,
        ground: true,
        strikes_down: false,
        levels_meet: true,
        way: false,
        held: None,
        hired: false,
        boss,
        target_level: 1,
        here: at(0.0, 0.0),
        hero: at(150.0, 0.0),
        walk: None,
        striking: false,
        health: Some((24, 72)),
        target_makes: false,
        listed: None,
        targeted: false,
        time: 1.0,
    };
    let goblin = || {
        let mut mind = Mind::new(Spot::default(), 0x1, (true, false), None, SPEEDS, (76, 6));
        mind.fighting = true;
        mind
    };
    let flees = |mind: &mut Mind, boss: bool| {
        let mut rolls = crate::spawning::Script::new(vec![0; 4]);
        matches!(
            mind.pursue(&sight(boss), || true, &mut rolls),
            Some(Pursues::Flees(_))
        )
    };
    // A common goblin flees at the roll 0 of eight.
    assert!(flees(&mut goblin(), false));
    // A boss never.
    assert!(!flees(&mut goblin(), true));
    // A champion levelled at its first fight has fled, so flees no more in it; after the fight
    // it may again.
    let mut champion = goblin();
    champion.levelled();
    assert!(!flees(&mut champion, false));
    champion.rises();
    champion.fighting = true;
    assert!(flees(&mut champion, false));
}

#[test]
fn the_hero_of_set_60_cages_a_far_ranged_fighter_or_mage() {
    // ⌊30·D⌋: 30 on bronze to 70 on niobium, as the set's two lines tell.
    let chances = Difficulty::ALL.map(bind_chance);
    assert_eq!(chances, [30, 40, 50, 60, 70]);
    assert!(binds(201.0, true, 29, Difficulty::Bronze));
    assert!(!binds(201.0, true, 30, Difficulty::Bronze));
    assert!(binds(201.0, true, 69, Difficulty::Niobium));
    assert!(!binds(200.0, true, 0, Difficulty::Bronze));
    assert!(!binds(500.0, false, 0, Difficulty::Bronze));
    // A bow in hand, a caster's mark of the bits 0x25 or a script's spell.
    assert!(bindable(true, 76, 0));
    assert!(bindable(false, 44, 0));
    assert!(bindable(false, 271, 0));
    assert!(bindable(false, 186, 0));
    assert!(!bindable(false, 76, 0));
    // The magicians of the mark 8 only by their script's spell.
    assert!(!bindable(false, 105, 0));
    assert!(bindable(false, 105, 38));
    assert!(!bindable(false, 202, 0));
}

#[test]
fn a_wounded_crow_takes_off_as_it_flees_outside_a_dungeon() {
    let sight = |outdoors| Pursuit {
        hero_size: SIZE,
        outdoors,
        fly_slot: false,
        ghost: false,
        ground: true,
        strikes_down: false,
        levels_meet: true,
        way: false,
        held: None,
        hired: false,
        boss: false,
        target_level: 1,
        here: at(0.0, 0.0),
        hero: at(150.0, 0.0),
        walk: None,
        striking: false,
        health: Some((10, 72)),
        target_makes: false,
        listed: None,
        targeted: false,
        time: 1.0,
    };
    // A bat 514 or crow 513 with slot 179 on the ground outside a dungeon takes wing as it flees
    // wounded (`0x4E1336`, #5572); indoors, without slot 179, or as a ghost it does not.
    for (creature, outdoors, fly_slot, ghost_flag, flies) in [
        (513, true, true, false, true),
        (514, true, true, false, true),
        (514, false, true, false, false),
        (46, true, true, true, false),
        (76, true, false, false, false),
    ] {
        let mut mind = Mind::new(
            Spot::default(),
            0x1,
            (true, false),
            None,
            SPEEDS,
            (creature, 6),
        );
        mind.fighting = true;
        let mut rolls = crate::spawning::Script::new(vec![0; 4]);
        let s = Pursuit {
            fly_slot,
            ghost: ghost_flag,
            ..sight(outdoors)
        };
        assert!(matches!(
            mind.pursue(&s, || true, &mut rolls),
            Some(Pursues::Flees(_))
        ));
        assert_eq!(
            mind.flying, flies,
            "{creature} {outdoors} {fly_slot} {ghost_flag}"
        );
    }
}

#[test]
fn a_fleeing_creature_runs_on_and_a_coming_one_follows_the_hero() {
    let mut goblin = Mind::new(Spot::default(), 0x1, (true, false), None, SPEEDS, (76, 2));
    goblin.fighting = true;
    let mut rng = Rng::of(51, 39, 0);
    // 700 off, the hero far from where its walk heads: a flight runs on (#387), a walk that
    // comes on turns after the hero.
    let sight = |comes_on| Pursuit {
        hero_size: SIZE,
        outdoors: true,
        fly_slot: false,
        ghost: false,
        ground: true,
        strikes_down: false,
        levels_meet: true,
        way: false,
        held: None,
        hired: false,
        boss: false,
        target_level: 1,
        here: at(0.0, 0.0),
        hero: at(150.0, 0.0),
        walk: Some(Walking {
            target: at(-700.0, 0.0),
            next: at(-700.0, 0.0),
            comes_on,
            runs: true,
        }),
        striking: false,
        health: Some((72, 72)),
        target_makes: true,
        listed: None,
        targeted: false,
        time: 1.0,
    };
    assert_eq!(goblin.pursue(&sight(false), || true, &mut rng), None);
    assert!(matches!(
        goblin.pursue(&sight(true), || true, &mut rng),
        Some(Pursues::ComesOn { runs: true, .. })
    ));
}

/// A bandit with a bow (the type 640, class 3) fighting the hero, deciding.
fn archer() -> Mind {
    let mut bandit = Mind::new(Spot::default(), 0x1, (true, false), None, SPEEDS, (640, 3));
    bandit.ranged = true;
    bandit.fighting = true;
    bandit
}

/// What an archer at the origin sees of the hero at `d` along x, standing or walking.
fn at_range(d: f32, walk: Option<Walking>) -> Pursuit {
    Pursuit {
        hero_size: SIZE,
        outdoors: true,
        fly_slot: false,
        ghost: false,
        ground: true,
        strikes_down: false,
        levels_meet: true,
        way: false,
        held: None,
        hired: false,
        boss: false,
        target_level: 1,
        here: Spot::default(),
        hero: at(d, 0.0),
        walk,
        striking: false,
        health: Some((72, 72)),
        target_makes: false,
        listed: None,
        targeted: false,
        time: 1.0,
    }
}

#[test]
fn an_archer_shoots_from_250_to_650_as_it_decides_and_in_its_band_as_it_moves() {
    let mut rng = Rng::of(48, 38, 1);
    for d in [250.0, 400.0, 650.0] {
        let mut bandit = archer();
        assert!(
            matches!(
                bandit.pursue(&at_range(d, None), || true, &mut rng),
                Some(Pursues::Shoots { .. })
            ),
            "{d}"
        );
    }
    // At 700 it orders nothing as it decides, its walk going on, and shoots in its band along
    // a straight line at the next tick (#4306), but not while its shot plays.
    let mut bandit = archer();
    let strolling = Some(Walking {
        target: at(0.0, 300.0),
        next: at(0.0, 300.0),
        comes_on: false,
        runs: false,
    });
    assert_eq!(
        bandit.pursue(&at_range(700.0, strolling), || true, &mut rng),
        None
    );
    let shot = bandit.pursue(&at_range(700.0, None), || true, &mut rng);
    assert!(matches!(shot, Some(Pursues::Shoots { .. })), "{shot:?}");
    let playing = Pursuit {
        striking: true,
        ..at_range(400.0, None)
    };
    assert_eq!(bandit.pursue(&playing, || true, &mut rng), None);
    // A shot leaves its chain as it is; a call of its group in mid-shot raises the next.
    let mut chains: Vec<f32> = (0..10)
        .filter_map(
            |_| match bandit.pursue(&at_range(400.0, None), || true, &mut rng) {
                Some(Pursues::Shoots { chain, .. }) => Some(chain),
                _ => None,
            },
        )
        .collect();
    assert_eq!(chains.len(), 10);
    assert!(chains.iter().all(|&chain| chain == 1.0), "{chains:?}");
    bandit.group = Some(1);
    bandit.called_mid_shot(1);
    chains.clear();
    if let Some(Pursues::Shoots { chain, .. }) =
        bandit.pursue(&at_range(400.0, None), || true, &mut rng)
    {
        chains.push(chain);
    }
    assert_eq!(chains.len(), 1);
    assert!((chains[0] - 1.1).abs() < 1e-5, "{chains:?}");
}

#[test]
fn an_archer_tells_each_decision_at_range_once_but_not_its_moves_nor_its_shot_playing() {
    // docs/re/fight.md, "Bosses and champions": the state 8 levels at each of its decisions,
    // its sub-state 0, before it reads its band; its sub-states 1 and 8 do not.
    let mut rng = Rng::of(48, 38, 2);
    let mut bandit = archer();
    assert!(!bandit.decided_at_range());
    // Deciding at 700, it orders nothing and moves from the next tick.
    assert_eq!(
        bandit.pursue(&at_range(700.0, None), || true, &mut rng),
        None
    );
    assert!(bandit.decided_at_range());
    assert!(!bandit.decided_at_range());
    let shot = bandit.pursue(&at_range(700.0, None), || true, &mut rng);
    assert!(matches!(shot, Some(Pursues::Shoots { .. })), "{shot:?}");
    assert!(!bandit.decided_at_range());
    // Its shot playing, it decides nothing; then it decides and shoots in the same tick.
    let playing = Pursuit {
        striking: true,
        ..at_range(400.0, None)
    };
    assert_eq!(bandit.pursue(&playing, || true, &mut rng), None);
    assert!(!bandit.decided_at_range());
    let shot = bandit.pursue(&at_range(400.0, None), || true, &mut rng);
    assert!(matches!(shot, Some(Pursues::Shoots { .. })), "{shot:?}");
    assert!(bandit.decided_at_range());
    // After its shot, the hero gone beyond 800, it leaves the fight before any decision.
    assert_eq!(
        bandit.pursue(&at_range(900.0, None), || true, &mut rng),
        Some(Pursues::GivesUp)
    );
    assert!(!bandit.decided_at_range());
}

#[test]
fn an_archer_after_its_shot_answers_its_groups_alarm_with_no_test_of_the_take_up() {
    // docs/re/fight.md, "The shots' chain": called between two shots, it decides at its next
    // update and shoots without the wait for the hero's look, its factor as it was.
    let mut rng = Rng::of(48, 38, 2);
    let mut bandit = archer();
    bandit.group = Some(10);
    assert!(!bandit.after_shot());
    let shot = bandit.pursue(&at_range(400.0, None), || true, &mut rng);
    assert!(matches!(shot, Some(Pursues::Shoots { .. })), "{shot:?}");
    assert!(bandit.after_shot());
    // Its shot playing or ended, its own take-up gives up where it finds no line to the hero.
    let mut alone = bandit.clone();
    assert_eq!(
        alone.pursue(&at_range(400.0, None), || false, &mut rng),
        Some(Pursues::GivesUp)
    );
    assert!(!alone.after_shot() && !alone.fighting());
    // Its group's alarm, at a creature or at the hero, sends it to its decision, which shoots.
    let chain = bandit.chain();
    let mut called = bandit.clone();
    assert!(!bandit.joins(11, false) && !bandit.hears_alarm(11, false));
    assert!(bandit.joins(10, false));
    assert!(bandit.hostile() && called.hears_alarm(10, false));
    for mind in [&mut bandit, &mut called] {
        assert!(!mind.after_shot() && mind.fighting());
        let shot = mind.pursue(&at_range(400.0, None), || false, &mut rng);
        assert!(
            matches!(shot, Some(Pursues::Shoots { chain: c, .. }) if c == chain),
            "{shot:?}"
        );
    }
    // Deaf, it takes no call.
    bandit.deaf = true;
    assert!(bandit.after_shot() && !bandit.joins(10, false) && !bandit.hears_alarm(10, false));
}

/// What a creature at the origin senses of the hero `d` off along x as it thinks: whether the
/// hero looked, walks and is held, `dt` seconds of its timer.
fn sensing<'a>(d: f32, dt: f32, (seen, moves, held): (bool, bool, bool)) -> Senses<'a> {
    Senses {
        dt,
        seen,
        here: Spot::default(),
        hero: at(d, 0.0),
        hero_moves: moves,
        hero_held: held,
        looked_held: false,
        hero_idle: true,
        takes_on: true,
        walking: false,
        striking: false,
        hero_down: false,
        sliding: false,
        flight: false,
        hero_size: SIZE,
        foes: &[],
        listed: &[],
        own: 0.0,
        ranked: false,
        fellow_fights: false,
        followed: false,
        settled: Settled::default(),
    }
}

#[test]
fn an_archer_dormant_after_its_shot_wakes_by_the_looks_gate_or_its_timer_else_steps_about() {
    // docs/re/fight.md, "At range: the AI's state 8"; docs/re/ai.md, "Dormant and awake".
    let mut rng = Rng::of(48, 38, 3);
    let mut bandit = archer();
    let shot = bandit.pursue(&at_range(600.0, None), || true, &mut rng);
    assert!(matches!(shot, Some(Pursues::Shoots { .. })), "{shot:?}");
    assert!(bandit.after_shot());
    let mut think = |mind: &mut Mind, senses: &Senses| {
        mind.think(senses, |_| true, || false, |_| true, &mut rng)
    };
    // The hero standing 600 off: its look wakes it, a wake its fight takes once, and it takes
    // nothing up in its thought.
    let mut woken = bandit.clone();
    let thought = think(&mut woken, &sensing(600.0, 0.0, (true, false, false)));
    assert!(!thought.attacks && thought.step.is_none() && thought.fidget.is_none());
    assert!(woken.after_shot() && woken.woken_after_shot() && !woken.woken_after_shot());
    // No look, no wake.
    let mut unseen = bandit.clone();
    think(&mut unseen, &sensing(600.0, 0.0, (false, false, false)));
    assert!(!unseen.woken_after_shot());
    // The hero walking 600 off, standing 850 off or held 300 off, its look of a hold's end: the
    // look wakes it not and gives it the idle action, a step or a fidget now and then.
    for senses in [
        sensing(600.0, 0.0, (true, true, false)),
        sensing(850.0, 0.0, (true, false, false)),
        Senses {
            looked_held: true,
            ..sensing(300.0, 0.0, (true, false, true))
        },
    ] {
        let mut idle = bandit.clone();
        let mut acts = 0;
        for _ in 0..60 {
            let thought = think(&mut idle, &senses);
            assert!(!idle.woken_after_shot() && !thought.attacks);
            acts += usize::from(thought.step.is_some() || thought.fidget.is_some());
        }
        assert!(acts > 0 && idle.after_shot(), "{senses:?}");
    }
    // Its own timer wakes it whatever the look, the hero walking.
    let mut timed = bandit.clone();
    timed.clock = timed.period;
    think(&mut timed, &sensing(600.0, 0.1, (false, true, false)));
    assert!(timed.woken_after_shot());
    // The look measures from where it stands, and reaches no farther than its range.
    let mut away = bandit.clone();
    let mut senses = sensing(1_600.0, 0.0, (true, false, false));
    senses.here = at(1_000.0, 0.0);
    think(&mut away, &senses);
    assert!(away.woken_after_shot());
    let mut beyond = bandit.clone();
    for _ in 0..60 {
        let thought = think(&mut beyond, &sensing(RANGE, 0.0, (true, false, false)));
        assert!(thought.step.is_none() && thought.fidget.is_none());
    }
    // A wake of one not after its shot is the take-up's, not its fight's.
    let mut fresh = archer();
    think(&mut fresh, &sensing(600.0, 0.0, (true, false, false)));
    assert!(!fresh.after_shot() && !fresh.woken_after_shot());
}

#[test]
fn an_archer_struck_after_its_shot_decides_with_no_test_of_the_take_up() {
    // docs/re/ai.md, "Foes among the creatures": the blow takes it from the AI's state 0.
    let mut rng = Rng::of(48, 38, 2);
    let mut bandit = archer();
    let shot = bandit.pursue(&at_range(400.0, None), || true, &mut rng);
    assert!(matches!(shot, Some(Pursues::Shoots { .. })), "{shot:?}");
    assert!(bandit.after_shot());
    bandit.deciding = false;
    assert!(bandit.turns_on(false, false, false));
    assert!(!bandit.after_shot() && bandit.fighting() && bandit.deciding);
    // No line to the hero, it shoots all the same.
    let shot = bandit.pursue(&at_range(400.0, None), || false, &mut rng);
    assert!(matches!(shot, Some(Pursues::Shoots { .. })), "{shot:?}");
}

#[test]
fn a_take_up_of_the_hero_held_ends_dormant_and_of_a_foe_goes_on() {
    // docs/re/fight.md, "Who fights: the test of the levels": the creature weighed held.
    let foes = [Foe {
        at: at(200.0, 0.0),
        takes_on: true,
        size: SIZE,
        creature: GOBLIN,
        side: FIGHTERS,
        fights: true,
        marked: false,
        hero: false,
    }];
    let mut rng = Rng::of(48, 38, 4);
    let (mut at_foe, mut at_hero) = (0, 0);
    for held in [false, true] {
        for _ in 0..30 {
            // Woken as it is made.
            let mut goblin = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (76, 2));
            let mut senses = sensing(300.0, 0.0, (false, false, held));
            senses.foes = &foes;
            let thought = goblin.think(&senses, |_| true, || false, |_| true, &mut rng);
            if thought.foe.is_some() {
                at_foe += 1;
                assert!(thought.attacks && goblin.fighting());
            } else {
                at_hero += usize::from(held);
                assert_eq!(thought.attacks, !held);
                assert_eq!(goblin.fighting(), !held);
            }
        }
    }
    assert!(at_foe > 0 && at_hero > 0);
}

#[test]
fn an_archer_backs_off_at_a_run_or_at_a_walk_backwards() {
    assert_eq!(backs_off_how(0, 3), (true, false));
    assert_eq!(backs_off_how(1, 3), (false, true));
    // Class 5 walks where another runs.
    assert_eq!(backs_off_how(0, 5), (false, false));
    assert_eq!(backs_off_how(1, 5), (false, true));
}

#[test]
fn an_archer_backs_off_ten_times_then_shoots_near() {
    let mut rng = Rng::of(48, 38, 2);
    let mut bandit = archer();
    // Deciding, it orders nothing (#4306).
    assert_eq!(
        bandit.pursue(&at_range(200.0, None), || true, &mut rng),
        None
    );
    let (mut runs, mut walks) = (0, 0);
    for _ in 0..10 {
        match bandit.pursue(&at_range(200.0, None), || true, &mut rng) {
            // As far again from the hero, away from it.
            Some(Pursues::BacksOff {
                to,
                runs: run,
                backwards,
            }) => {
                assert!((to - at(-200.0, 0.0)).length() < 1e-3, "{to:?}");
                // Backwards at a walk alone.
                assert!(!(run && backwards));
                if run {
                    runs += 1;
                } else {
                    assert!(backwards);
                    walks += 1;
                }
            }
            other => panic!("{other:?}"),
        }
    }
    assert!(runs > 0 && walks > 0, "{runs} {walks}");
    // While it walks, it walks on; the eleventh time it shoots where it stands.
    let walking = Some(Walking {
        target: at(-200.0, 0.0),
        next: at(-200.0, 0.0),
        comes_on: false,
        runs: false,
    });
    let mut fresh = archer();
    fresh.deciding = false;
    assert_eq!(
        fresh.pursue(&at_range(200.0, walking), || true, &mut rng),
        None
    );
    assert!(matches!(
        bandit.pursue(&at_range(200.0, None), || true, &mut rng),
        Some(Pursues::Shoots { .. })
    ));
    // A shot counts the backs anew, its next decision a tick before its back off.
    assert_eq!(
        bandit.pursue(&at_range(200.0, None), || true, &mut rng),
        None
    );
    assert!(matches!(
        bandit.pursue(&at_range(200.0, None), || true, &mut rng),
        Some(Pursues::BacksOff { .. })
    ));
    // Past its decision, at the near end of its band itself, it shoots.
    let mut bandit = archer();
    bandit.deciding = false;
    assert!(matches!(
        bandit.pursue(&at_range(KEEPS.0, None), || true, &mut rng),
        Some(Pursues::Shoots { .. })
    ));
}

#[test]
fn an_archer_comes_on_from_afar_goes_round_without_a_line_and_gives_up_beyond_2000() {
    let mut rng = Rng::of(48, 38, 3);
    let mut bandit = archer();
    // Deciding, it orders nothing; it comes on at the next tick (#4306).
    assert_eq!(
        bandit.pursue(&at_range(900.0, None), || true, &mut rng),
        None
    );
    assert_eq!(
        bandit.pursue(&at_range(900.0, None), || true, &mut rng),
        Some(Pursues::ComesOn {
            runs: false,
            within: 450.0
        })
    );
    // Coming on after the hero, it walks on; the hero gone elsewhere, it turns after it.
    let coming = |target| {
        Some(Walking {
            target,
            next: target,
            comes_on: true,
            runs: false,
        })
    };
    assert_eq!(
        bandit.pursue(&at_range(900.0, coming(at(900.0, 0.0))), || true, &mut rng),
        None
    );
    assert!(matches!(
        bandit.pursue(&at_range(900.0, coming(at(600.0, 0.0))), || true, &mut rng),
        Some(Pursues::ComesOn { .. })
    ));
    // In the band without a straight line, it goes round the hero, keeping its distance.
    for _ in 0..50 {
        let Some(Pursues::GoesRound { to, within, .. }) =
            bandit.pursue(&at_range(500.0, None), || false, &mut rng)
        else {
            panic!("goes round");
        };
        let hero = at(500.0, 0.0);
        let turned = (to - hero).y.atan2(-(to - hero).x).to_degrees().abs();
        assert!(
            ((to - hero).length() - 500.0).abs() < 0.01 && turned <= 30.01,
            "{to:?}"
        );
        assert_eq!(within, 25.0);
    }
    assert_eq!(
        bandit.pursue(&at_range(2100.0, None), || true, &mut rng),
        Some(Pursues::GivesUp)
    );
    assert_eq!(
        bandit.pursue(&at_range(400.0, None), || true, &mut rng),
        None
    );
}

#[test]
fn an_archer_gives_up_after_its_shot_a_hero_gone_beyond_800_or_out_of_its_line() {
    let mut rng = Rng::of(48, 38, 4);
    // A shot from 630, the hero then at `d`, with a straight line or not.
    let after_shot = |d: f32, line: bool, rng: &mut Rng| {
        let mut bandit = archer();
        let shot = bandit.pursue(&at_range(630.0, None), || true, rng);
        assert!(matches!(shot, Some(Pursues::Shoots { .. })), "{shot:?}");
        let next = bandit.pursue(&at_range(d, None), || line, rng);
        (next, bandit.fighting)
    };
    // Seen in the original: the thief of 50,41 dropped its target at 875 and 940 (#972); at
    // 800 it is no longer within.
    for d in [800.0, 875.0, 940.0] {
        assert_eq!(
            after_shot(d, true, &mut rng),
            (Some(Pursues::GivesUp), false)
        );
    }
    assert_eq!(
        after_shot(500.0, false, &mut rng),
        (Some(Pursues::GivesUp), false)
    );
    // Within 800 along its line, it decides again: it shoots from 250 to 650, else it orders
    // nothing and acts in its band at the next tick (#4306).
    assert!(matches!(
        after_shot(630.0, true, &mut rng),
        (Some(Pursues::Shoots { .. }), true)
    ));
    assert_eq!(after_shot(750.0, true, &mut rng), (None, true));
    let mut bandit = archer();
    bandit.pursue(&at_range(630.0, None), || true, &mut rng);
    bandit.pursue(&at_range(750.0, None), || true, &mut rng);
    assert!(matches!(
        bandit.pursue(&at_range(750.0, None), || true, &mut rng),
        Some(Pursues::Shoots { .. })
    ));
    // Before any shot, as its fight starts, it comes on from beyond 800.
    let mut bandit = archer();
    assert_eq!(
        bandit.pursue(&at_range(875.0, None), || true, &mut rng),
        None
    );
    assert!(matches!(
        bandit.pursue(&at_range(875.0, None), || true, &mut rng),
        Some(Pursues::ComesOn { .. })
    ));
    // A player's follower keeps its foe.
    let hired = |d| Pursuit {
        hired: true,
        boss: false,
        ..at_range(d, None)
    };
    let mut follower = archer();
    follower.pursue(&hired(630.0), || true, &mut rng);
    assert_eq!(follower.pursue(&hired(875.0), || true, &mut rng), None);
    assert!(matches!(
        follower.pursue(&hired(875.0), || true, &mut rng),
        Some(Pursues::ComesOn { .. })
    ));
}

#[test]
fn a_players_follower_goes_to_no_melee_from_its_bow() {
    let mut rng = Rng::of(48, 38, 9);
    // Its foe striking it from near, it neither switches as it decides nor as it would back
    // off: it backs off at the next tick, its band kept (#4309).
    let struck = Pursuit {
        hired: true,
        boss: false,
        ..attacked(190.0)
    };
    for _ in 0..100 {
        let mut follower = archer();
        assert_eq!(follower.pursue(&struck, || true, &mut rng), None);
        let next = follower.pursue(&struck, || true, &mut rng);
        assert!(matches!(next, Some(Pursues::BacksOff { .. })), "{next:?}");
    }
}

/// The rolls of `rolls` in turn, each checked against the bound asked for: a scripted
/// `rand() % n`.
fn scripted(rolls: &[u32]) -> impl FnMut(u32) -> u32 + '_ {
    let mut rolls = rolls.iter();
    move |n| {
        let roll = *rolls.next().expect("a roll scripted");
        assert!(roll < n, "{roll} of {n}");
        roll
    }
}

#[test]
fn the_switch_to_melee_rolls_its_weapon_and_the_bit_in_the_originals_order() {
    // A bandit (640, class 3): a coin to go, then the weapon, then the bit in three of four.
    let bandit = |rolls: &[u32]| melee_switch(640, 3, &mut scripted(rolls));
    assert_eq!(bandit(&[0]), None);
    assert_eq!(bandit(&[1, 0, 1]), Some((SWORD, true)));
    assert_eq!(bandit(&[1, 0, 0]), Some((SWORD, false)));
    assert_eq!(bandit(&[1, 3, 0, 3]), Some((DAGGER, true)));
    assert_eq!(bandit(&[1, 1, 1, 1, 2]), Some((STREITKOLBEN, true)));
    assert_eq!(bandit(&[1, 2, 2, 0, 1]), Some((SWORD_BASTARD, true)));
    // Of class 5, no bit and no roll for it, but the black rider (256) as the others.
    assert_eq!(
        melee_switch(300, 5, &mut scripted(&[1, 0])),
        Some((SWORD, false))
    );
    assert_eq!(
        melee_switch(BLACK_RIDER, 5, &mut scripted(&[1, 0, 1])),
        Some((SWORD, true))
    );
    // The goblin warrior (76) only when a roll of three comes 1, then as the others.
    let goblin = |rolls: &[u32]| melee_switch(GOBLIN_WARRIOR, 8, &mut scripted(rolls));
    assert_eq!(goblin(&[1, 0, 0]), Some((SWORD, false)));
    assert_eq!(goblin(&[1, 0, 2]), Some((SWORD, false)));
    assert_eq!(goblin(&[1, 0, 1, 3]), Some((SWORD, true)));
    assert_eq!(goblin(&[1, 0, 1, 0]), Some((SWORD, false)));
    // The bow taken again, by a coin.
    assert_eq!(bow(&mut scripted(&[0])), BOW_SHORT);
    assert_eq!(bow(&mut scripted(&[1])), BOW_LONG);
}

/// What an archer at the origin sees of the hero at `d` along x attacking it, standing.
fn attacked(d: f32) -> Pursuit {
    Pursuit {
        targeted: true,
        ..at_range(d, None)
    }
}

#[test]
fn an_archer_attacked_from_near_goes_to_melee_in_one_case_of_two_as_it_decides_or_backs_off() {
    let mut rng = Rng::of(48, 38, 4);
    let (mut melee, mut weapons, mut bits) = (0, HashSet::new(), 0);
    for _ in 0..400 {
        let mut bandit = archer();
        // Its switch as it decides, else its back off at the next tick (#4306).
        let next = bandit
            .pursue(&attacked(190.0), || true, &mut rng)
            .or_else(|| bandit.pursue(&attacked(190.0), || true, &mut rng));
        match next {
            Some(Pursues::ToMelee(Some(weapon))) => {
                melee += 1;
                weapons.insert(weapon);
                bits += u32::from(bandit.takes_bow);
                assert!(!bandit.ranged);
                // Its melee decides at its next tick and acts at the one after (#4308).
                assert_eq!(
                    [(); 2].map(|()| bandit.takes_up()),
                    [TakeUp::Decides, TakeUp::Acts]
                );
            }
            // Not this time: it backs off, as one not attacked.
            Some(Pursues::BacksOff { .. }) => {}
            other => panic!("{other:?}"),
        }
    }
    // A coin as it decides, and another as it would back off: three cases of four.
    assert!((250..350).contains(&melee), "{melee}");
    assert_eq!(weapons.len(), 4);
    assert!(bits * 4 > melee * 2 && bits < melee, "{bits} of {melee}");
    // Not attacked, or attacked from beyond 1.5 times the reach, it never goes.
    for sight in [at_range(190.0, None), attacked(200.0)] {
        for _ in 0..50 {
            let mut bandit = archer();
            assert_eq!(bandit.pursue(&sight, || true, &mut rng), None);
            let next = bandit.pursue(&sight, || true, &mut rng);
            assert!(matches!(next, Some(Pursues::BacksOff { .. })), "{next:?}");
        }
    }
    // Backing off, it goes only once it stands.
    let mut backing = archer();
    backing.deciding = false;
    let walking = Some(Walking {
        target: at(-190.0, 0.0),
        next: at(-190.0, 0.0),
        comes_on: false,
        runs: false,
    });
    let sight = Pursuit {
        targeted: true,
        ..at_range(190.0, walking)
    };
    assert_eq!(backing.pursue(&sight, || true, &mut rng), None);
    let gone = (0..100)
        .filter(|_| {
            let mut standing = archer();
            standing.deciding = false;
            matches!(
                standing.pursue(&attacked(190.0), || true, &mut rng),
                Some(Pursues::ToMelee(Some(_)))
            )
        })
        .count();
    assert!((25..75).contains(&gone), "{gone}");
}

#[test]
fn a_creature_that_went_to_melee_from_its_bow_takes_one_beyond_its_reach_and_100() {
    let mut rng = Rng::of(48, 38, 5);
    let mut bandit = archer();
    while !matches!(
        bandit.pursue(&attacked(190.0), || true, &mut rng),
        Some(Pursues::ToMelee(Some(_)))
    ) || !bandit.takes_bow
    {
        bandit = archer();
    }
    // In melee now: it comes on at the hero within its reach + 100.
    assert!(matches!(
        bandit.pursue(&attacked(230.0), || true, &mut rng),
        Some(Pursues::ComesOn { .. })
    ));
    // Beyond, coming on or not, it takes a bow and fights at range again, the bit cleared.
    let coming = Some(Walking {
        target: at(231.0, 0.0),
        next: at(231.0, 0.0),
        comes_on: true,
        runs: true,
    });
    let taken = bandit.pursue(&at_range(231.0, coming), || true, &mut rng);
    assert!(
        matches!(taken, Some(Pursues::TakesBow(BOW_SHORT | BOW_LONG))),
        "{taken:?}"
    );
    assert!(bandit.ranged && !bandit.takes_bow);
    assert!(matches!(
        bandit.pursue(&at_range(400.0, None), || true, &mut rng),
        Some(Pursues::Shoots { .. })
    ));
    // A creature that started in melee never takes a bow.
    let mut goblin = goblin();
    assert!(matches!(
        goblin.pursue(&at_range(400.0, None), || true, &mut rng),
        Some(Pursues::ComesOn { .. })
    ));
}

#[test]
fn an_archer_of_class_5_within_150_goes_to_melee_in_one_case_of_four_with_its_bow_away() {
    let mut rng = Rng::of(48, 38, 6);
    let skeleton = || {
        let mut skeleton = archer();
        skeleton.class = 5;
        skeleton
    };
    let gone = (0..400)
        .filter(|_| {
            let mut archer = skeleton();
            match archer.pursue(&at_range(140.0, None), || true, &mut rng) {
                Some(Pursues::ToMelee(None)) => {
                    assert!(!archer.ranged && !archer.takes_bow);
                    true
                }
                _ => false,
            }
        })
        .count();
    assert!((60..140).contains(&gone), "{gone}");
    for _ in 0..50 {
        let mut archer = skeleton();
        assert_eq!(
            archer.pursue(&at_range(160.0, None), || true, &mut rng),
            None
        );
        let next = archer.pursue(&at_range(160.0, None), || true, &mut rng);
        assert!(matches!(next, Some(Pursues::BacksOff { .. })), "{next:?}");
    }
    // Not at 150 itself; the distance is the hero's from where the archer stands.
    for _ in 0..50 {
        let next = skeleton().pursue(&at_range(150.0, None), || true, &mut rng);
        assert!(!matches!(next, Some(Pursues::ToMelee(_))), "{next:?}");
    }
    let away = Pursuit {
        here: at(1_000.0, 0.0),
        hero: at(1_140.0, 0.0),
        ..at_range(140.0, None)
    };
    let gone = (0..100)
        .filter(|_| {
            let next = skeleton().pursue(&away, || true, &mut rng);
            matches!(next, Some(Pursues::ToMelee(None)))
        })
        .count();
    assert!(gone > 0, "{gone}");
    // The black rider (256, class 5) on foot, of the mark 10, keeps his bow.
    let rider = || {
        let mut rider = Mind::new(Spot::default(), 0x1, (true, false), None, SPEEDS, (256, 5));
        rider.ranged = true;
        rider.fighting = true;
        rider
    };
    assert_eq!(rider().mark(), KEEPS_BOW_MARK);
    for _ in 0..100 {
        let next = rider().pursue(&at_range(140.0, None), || true, &mut rng);
        assert!(!matches!(next, Some(Pursues::ToMelee(_))), "{next:?}");
    }
}

#[test]
fn a_flyer_of_the_mark_2_takes_its_swoop_by_a_roll_and_strikes_not_on_the_point() {
    use crate::spawning::Script;
    let at = |x, y| Spot::new(x, y);
    let target = at(1_000.0, 500.0);
    let off = |x, y| target + at(x, y);
    // The gargoyle 02 (61), of the mark 2.
    let mut gargoyle = Mind::new(off(300.0, 0.0), 0x1, (true, false), None, SPEEDS, (61, 0));
    assert_eq!(gargoyle.mark(), SWOOPS_BY_ROLL);
    assert!(!gargoyle.swoops());
    gargoyle.fighting = true;
    let sight = |here: Spot| Pursuit {
        hero: target,
        ..listed(here, 0, here)
    };
    let reach = reach_f32(gargoyle.size(), SIZE);
    // On the ground, a roll of 0 of 4: no swoop.
    let next = gargoyle.pursue(
        &sight(off(reach + 100.0, 0.0)),
        || true,
        &mut Script::new(vec![0; 8]),
    );
    assert!(!matches!(next, Some(Pursues::Swoops { .. })), "{next:?}");
    assert!(!gargoyle.flying);
    // By a roll of 3 it takes its swoop and flies at its target, aloft.
    let next = gargoyle.pursue(
        &sight(off(reach + 100.0, 0.0)),
        || true,
        &mut Script::new(vec![3; 8]),
    );
    assert!(
        matches!(next, Some(Pursues::Swoops { strikes: false, .. })),
        "{next:?}"
    );
    assert!(gargoyle.swoops() && gargoyle.swooping());
    // On its target's own point its pass strikes nothing, and flies at it again.
    let next = gargoyle.pursue(&sight(target), || true, &mut Script::new(vec![0; 8]));
    assert!(
        matches!(next, Some(Pursues::Swoops { strikes: false, .. })),
        "{next:?}"
    );
    // Within its band, its pass strikes and moves its home to its place.
    let here = off(reach - SWOOP_BAND - 1.0, 0.0);
    let next = gargoyle.pursue(&sight(here), || true, &mut Script::new(vec![0; 8]));
    assert!(
        matches!(next, Some(Pursues::Swoops { strikes: true, .. })),
        "{next:?}"
    );
    assert_eq!(gargoyle.home, here);
    // Sharifo's mark of many bits takes no swoop.
    let sharifo = Mind::new(target, 0x1, (true, false), None, SPEEDS, (701, 0));
    assert!(!sharifo.swoops_by_roll());
}

#[test]
fn a_flyer_swoops_on_the_ground_alone_and_takes_its_swoop_by_a_roll_outside_a_dungeon() {
    use crate::spawning::Script;
    let target = Spot::new(1_000.0, 500.0);
    let swoops = |mut mind: Mind, (outdoors, ground)| {
        mind.fighting = true;
        let here = target + Spot::new(reach_f32(mind.size(), SIZE) + 100.0, 0.0);
        let sight = Pursuit {
            hero: target,
            outdoors,
            ground,
            ..listed(here, 0, here)
        };
        let next = mind.pursue(&sight, || true, &mut Script::new(vec![3; 8]));
        (matches!(next, Some(Pursues::Swoops { .. })), mind.flying)
    };
    let gargoyle = |flying| {
        let mut mind = Mind::new(Spot::default(), 0x1, (true, false), None, SPEEDS, (61, 0));
        mind.flying = flying;
        mind
    };
    // The gargoyle of the mark 2 on the ground by a roll of 3: outside a dungeon it takes its
    // swoop; in one it stays on the ground, but swoops on where it flies already.
    assert_eq!(swoops(gargoyle(false), (true, true)), (true, true));
    assert_eq!(swoops(gargoyle(false), (false, true)), (false, false));
    assert!(swoops(gargoyle(true), (false, true)).0);
    // Off the ground none swoops, aloft or not: the Vampiress's distracting bat neither, which
    // swoops in a dungeon.
    assert!(!swoops(gargoyle(true), (false, false)).0);
    let bat = || {
        let mut bat = Mind::new(Spot::default(), 0x1, (true, false), None, SPEEDS, (595, 6));
        bat.distracts();
        bat
    };
    assert!(swoops(bat(), (false, true)).0);
    assert!(!swoops(bat(), (false, false)).0);
}

#[test]
fn the_marks_swoop_by_their_whole_values_not_their_bits() {
    use crate::spawning::Script;
    let at = |x, y| Spot::new(x, y);
    let target = at(1_000.0, 500.0);
    // The dark elf 319 (the Wood Elf's companion) and Sharifo 701, of the marks `0x1FF` and
    // `0x1FE`, hold the bits of `0x80` and `0x100` but are neither (#3972).
    for creature in [319, 320, 321, 326, 133, 701] {
        let mut mind = Mind::new(target, 0x1, (true, false), None, SPEEDS, (creature, 0));
        assert!(mind.mark() & 0x180 != 0, "{creature}");
        assert!(!mind.swoops(), "{creature}");
        mind.flying = true;
        assert!(!mind.swoops(), "{creature}");
        // In melee beyond its reach it walks at its target, its flyer's bit cleared.
        mind.fighting = true;
        let here = target + at(400.0, 0.0);
        let sight = Pursuit {
            hero: target,
            ..listed(here, 0, here)
        };
        let next = mind.pursue(&sight, || true, &mut Script::new(vec![3; 16]));
        assert!(!matches!(next, Some(Pursues::Swoops { .. })), "{next:?}");
        assert!(!mind.flying, "{creature}");
    }
    // The marks `0x80` and `0x100` swoop, and `0x80` with a bit of `0xF000` does not.
    let mut bat = Mind::new(target, 0x1, (true, false), None, SPEEDS, (594, 0));
    for (mark, swoops) in [(0x80, true), (0x100, true), (0x1080, false), (0x180, false)] {
        bat.phase = Some(mark);
        assert_eq!(bat.swoops(), swoops, "{mark:#x}");
    }
}

#[test]
fn the_distracting_bat_swoops_through_its_target_and_turns_back() {
    let mut rng = Rng::of(7, 0, 1);
    let at = |x, y| Spot::new(x, y);
    // Its target at (1000, 500); its home far off.
    let target = at(1_000.0, 500.0);
    let off = |x, y| target + at(x, y);
    let mut bat = Mind::new(
        off(5_000.0, 0.0),
        0x1,
        (true, false),
        None,
        SPEEDS,
        (595, 0),
    );
    assert!(!bat.swoops());
    bat.distracts();
    assert_eq!(bat.mark(), 0x80);
    assert!(bat.swoops());
    // The mark keeps its high bits and its own `0x80`, clearing the rest; with a high bit it
    // is no `0x80`, and swoops not, as the dispatch compares the whole mark (#3972).
    bat.phase = Some(0x10A1);
    bat.distracts();
    assert_eq!(bat.mark(), 0x1080);
    assert!(!bat.swoops());
    bat.phase = None;
    bat.distracts();
    bat.fighting = true;
    let sight = |here: Spot, walk: Option<Spot>| Pursuit {
        hero: target,
        walk: walk.map(|target| Walking {
            target,
            next: target,
            comes_on: false,
            runs: true,
        }),
        ..listed(here, 0, here)
    };
    let reach = reach_f32(bat.size(), SIZE);
    let band = reach - SWOOP_BAND;
    let swoops = |next: Option<Pursues>, want: Spot, strike: bool| {
        matches!(next, Some(Pursues::Swoops { to, strikes })
                if (to - want).length() < 1e-2 && strikes == strike)
    };
    // Beyond its band, by a unit, it flies at its target, aloft.
    let next = bat.pursue(&sight(off(band + 1.0, 0.0), None), || true, &mut rng);
    assert!(swoops(next, target, false), "{next:?}");
    assert!(bat.swooping());
    // At its band, its pass strikes and flies on 350 beyond the target along its line.
    let next = bat.pursue(&sight(off(band, 0.0), None), || true, &mut rng);
    assert!(swoops(next, off(-SWOOP_BEYOND, 0.0), true), "{next:?}");
    // Felled, it stops, held 3 s, its flyer's bit kept; sent at its foe again, as its master's
    // alert sends it in the same frame, it passes again at once.
    bat.falls_from_swoop();
    assert!(!bat.fighting && bat.held() && bat.flying);
    assert_eq!(bat.clock, bat.period - SWOOP_FALL_HOLD);
    assert!(bat.sent_at());
    let next = bat.pursue(&sight(off(0.0, band), None), || true, &mut rng);
    assert!(swoops(next, off(0.0, -SWOOP_BEYOND), true), "{next:?}");
    // Its pass's strike moved its home to its place (#3707).
    assert_eq!(bat.home, off(0.0, band));
    // Turning: near its target and far from home, standing, it flies off to 350 on its side;
    // moving, it flies on; at 300, not nearer, it does not.
    bat.home = off(5_000.0, 0.0);
    let next = bat.pursue(&sight(off(0.0, -200.0), None), || true, &mut rng);
    assert!(swoops(next, off(0.0, -TURN_OFF), false), "{next:?}");
    let moving = sight(off(-200.0, 0.0), Some(off(-350.0, 0.0)));
    assert_eq!(bat.pursue(&moving, || true, &mut rng), None);
    // Farther than 750 it flies at the target; at 750 it does not.
    let next = bat.pursue(&sight(off(-751.0, 0.0), None), || true, &mut rng);
    assert!(swoops(next, target, false), "{next:?}");
    // Between, moving away from it, it turns its heading by 0.05 rad, 300 on (docs/decisions/ai.md,
    // "A swooping flyer's turn").
    let away = sight(off(-500.0, 0.0), Some(off(-900.0, 0.0)));
    let turned = at(-(TURN_STEP.cos()), -(TURN_STEP.sin())) * TURN_AHEAD;
    let next = bat.pursue(&away, || true, &mut rng);
    assert!(swoops(next, off(-500.0, 0.0) + turned, false), "{next:?}");
    // Its heading's cosine to the target at 0.8 is not below it: it passes again at its next
    // decision, the cosine taken of both components.
    let toward = sight(off(-500.0, 0.0), Some(off(-500.0 + 400.0, 300.0)));
    assert_eq!(bat.pursue(&toward, || true, &mut rng), None);
    let next = bat.pursue(&sight(off(-500.0, 0.0), None), || true, &mut rng);
    assert!(swoops(next, target, false), "{next:?}");
    // On a diagonal: its heading's cosine to the target at 0.8 passes again, at 0.79 turns.
    let here = off(-300.0, -400.0);
    let heading = |x: f32, y: f32| sight(here, Some(here + at(x, y) * 100.0));
    bat.swoop = Swoop::Turn;
    assert_eq!(bat.pursue(&heading(0.96, 0.28), || true, &mut rng), None);
    bat.swoop = Swoop::Turn;
    let next = bat.pursue(&heading(0.964_5, 0.264_1), || true, &mut rng);
    assert!(
        matches!(next, Some(Pursues::Swoops { strikes: false, .. })),
        "{next:?}"
    );
    // Turning at 300 from it with its home near: no flight off; at 750 none at the target.
    bat.swoop = Swoop::Turn;
    bat.home = off(-300.0, 0.0);
    assert_eq!(
        bat.pursue(&sight(off(-300.0, 0.0), None), || true, &mut rng),
        None
    );
    bat.swoop = Swoop::Turn;
    bat.home = off(5_000.0, 0.0);
    assert_eq!(
        bat.pursue(&sight(off(0.0, -300.0), None), || true, &mut rng),
        None
    );
    bat.swoop = Swoop::Turn;
    assert_eq!(
        bat.pursue(&sight(off(-750.0, 0.0), None), || true, &mut rng),
        None
    );
    // Its home 450 off is not farther than 450.
    bat.swoop = Swoop::Turn;
    bat.home = off(-650.0, 0.0);
    assert_eq!(
        bat.pursue(&sight(off(-200.0, 0.0), None), || true, &mut rng),
        None
    );
    // Out of the fight its swoop starts again from its pass.
    bat.swoop = Swoop::Turn;
    bat.leaves_fight();
    assert!(!bat.swooping());
    assert_eq!(bat.swoop, Swoop::Pass);
}

#[test]
fn a_blow_fells_a_swooping_flyer_by_its_share_of_its_health() {
    // As seen: 11 of 26 left gives 29, 16 of 37 30, 33 of 20 62.
    assert_eq!(swoop_fall_chance(11, 26), 29);
    assert_eq!(swoop_fall_chance(16, 37), 30);
    assert_eq!(swoop_fall_chance(33, 20), 62);
    assert_eq!(swoop_fall_chance(0, 30), 0);
    assert_eq!(swoop_fall_chance(0, 0), 0);
    assert_eq!(swoop_fall_chance(10, 0), 100);
    assert!(swoop_falls(18, 30) && !swoop_falls(30, 30) && !swoop_falls(0, 0));
}

#[test]
fn a_swooping_flyers_pass_at_a_bearer_of_855_or_set_41_sets_it_down_and_855_may_cage_it() {
    use PassTerror::{Caged, Flies, SetDown};
    // Neither: it flies on.
    assert_eq!(pass_terror(0.0, 0, [0, 0]), Flies);
    // 855 sets it down whatever the first roll, and cages it below its value.
    assert_eq!(pass_terror(20.0, 0, [100, 19]), Caged);
    assert_eq!(pass_terror(20.0, 0, [100, 20]), SetDown);
    assert_eq!(pass_terror(0.5, 0, [100, 0]), Caged);
    // Set 41 alone sets it down below its faces, and never cages it.
    assert_eq!(pass_terror(0.0, 20, [19, 0]), SetDown);
    assert_eq!(pass_terror(0.0, 20, [20, 0]), Flies);
    // The cage's chance: the faces of the roll's 101 below the value.
    assert!((crate::fight::caging_chance(20.0) - 20.0 / 101.0).abs() < 1e-6);
    assert!((crate::fight::caging_chance(0.5) - 1.0 / 101.0).abs() < 1e-6);
    assert!(crate::fight::caging_chance(0.0).abs() < 1e-6);
    assert!((crate::fight::caging_chance(500.0) - 1.0).abs() < 1e-6);
    // Set down, its flying is over at once, its swoop from its pass again.
    let mut gargoyle = Mind::new(Spot::default(), 0x1, (true, false), None, SPEEDS, (61, 0));
    gargoyle.flying = true;
    gargoyle.descends = true;
    gargoyle.swoop = Swoop::Turn;
    gargoyle.set_down();
    assert!(!gargoyle.flying && !gargoyle.descends);
    assert_eq!(gargoyle.swoop, Swoop::Pass);
}

/// Dice that give their rolls in turn.
struct Rolls(Vec<u32>);

impl crate::spawning::Dice for Rolls {
    fn below(&mut self, _: u32) -> u32 {
        self.0.remove(0)
    }
}

#[test]
fn a_creature_steps_off_its_target_its_reach_along_their_line_or_at_a_rolled_angle() {
    let at = |x, y| Spot::new(x, y);
    // Seen (#4125): a goblin 75 from the Vampiress, its reach 100, stepped from
    // (221773, 142669) to (221703, 142739), each axis's share cut toward 0.
    let here = at(221_773.0, 142_669.0);
    let hero = at(221_826.0, 142_616.0);
    assert_eq!(
        step_off(here, hero, 100.0, &mut Rolls(Vec::new())),
        at(221_703.0, 142_739.0)
    );
    // On her place, within 2 units, at the rolled 338 degrees: 92 and −37 on (seen within a
    // unit, its place not whole), the share of 3.14 for pi.
    let here = at(221_907.0, 142_536.0);
    assert_eq!(
        step_off(here, at(221_908.0, 142_537.0), 100.0, &mut Rolls(vec![338])),
        at(221_999.0, 142_499.0)
    );
    // At 3 apart the line, not a roll.
    assert_eq!(
        step_off(at(3.0, 0.0), Spot::default(), 100.0, &mut Rolls(Vec::new())),
        at(103.0, 0.0)
    );
}

#[test]
fn at_the_bands_near_edge_it_strikes_where_it_stands_deciding_or_taking_its_place() {
    let mut rng = Rng::of(7, 0, 1);
    let at = |x, y| Spot::new(x, y);
    // The band's near edge 115 from the hero: no step back, as it decides.
    let edge = listed(at(115.0, 0.0), 0, at(115.0, 0.0));
    assert!(matches!(
        goblin().pursue(&edge, || true, &mut rng),
        Some(Pursues::Strikes(_))
    ));
    // Nor where its place held it a tick, the second of the hero's hostiles.
    let mut second = goblin();
    let held = listed(at(-115.0, 0.0), 1, at(-100.0, 100.0));
    assert!(matches!(
        second.pursue(&held, || true, &mut rng),
        Some(Pursues::TakesPlace { .. })
    ));
    assert!(matches!(
        second.pursue(&held, || true, &mut rng),
        Some(Pursues::Strikes(_))
    ));
}

#[test]
fn the_heroes_class_never_steps_back_and_strikes_where_it_stands() {
    let mut rng = Rng::of(7, 0, 1);
    let mut hero_like = goblin();
    hero_like.class = HEROES_CLASS;
    let sight = listed(Spot::new(40.0, 0.0), 0, Spot::new(40.0, 0.0));
    assert!(matches!(
        hero_like.pursue(&sight, || true, &mut rng),
        Some(Pursues::Strikes(_))
    ));
}

#[test]
fn the_heroes_class_coming_on_nearer_than_its_band_strikes_and_pushes_its_target_back() {
    let mut rng = Rng::of(7, 0, 2);
    let coming = |here: Spot| Pursuit {
        walk: Some(Walking {
            target: Spot::default(),
            next: Spot::default(),
            comes_on: true,
            runs: true,
        }),
        ..listed(here, 0, here)
    };
    let mut hero_like = goblin();
    hero_like.class = HEROES_CLASS;
    // 100 from the hero, below the band's lower bound of 115: the point 115 from it, through
    // the hero, 15 beyond the hero's place.
    assert!(matches!(
        hero_like.pursue(&coming(at(100.0, 0.0)), || true, &mut rng),
        Some(Pursues::Pushes { to, choice: Some(_) }) if to == at(-15.0, 0.0)
    ));
    // At 114.6, 115 by the nearest whole unit, it strikes in the band and pushes nothing.
    assert!(matches!(
        hero_like.pursue(&coming(at(114.6, 0.0)), || true, &mut rng),
        Some(Pursues::Strikes(_))
    ));
    // At 114.4 it pushes; a blow under way, it rolls none.
    let busy = Pursuit {
        striking: true,
        ..coming(at(114.4, 0.0))
    };
    assert!(matches!(
        hero_like.pursue(&busy, || true, &mut rng),
        Some(Pursues::Pushes { choice: None, .. })
    ));
    // Another class pushes none; nor does the heroes' class standing, or with its target on
    // another level.
    let mut other = goblin();
    assert!(!matches!(
        other.pursue(&coming(at(100.0, 0.0)), || true, &mut rng),
        Some(Pursues::Pushes { .. })
    ));
    let standing = listed(at(100.0, 0.0), 0, at(100.0, 0.0));
    assert!(matches!(
        hero_like.pursue(&standing, || true, &mut rng),
        Some(Pursues::Strikes(_))
    ));
    let elsewhere = Pursuit {
        levels_meet: false,
        ..coming(at(100.0, 0.0))
    };
    assert!(!matches!(
        hero_like.pursue(&elsewhere, || true, &mut rng),
        Some(Pursues::Pushes { .. })
    ));
}

#[test]
fn a_push_puts_its_target_at_the_bands_lower_bound_from_the_pusher() {
    // Seen (#4156): the Vampiress at (222307, 142399), her goblin 44 off at (−31, −31), her
    // `R − 15` 85: the point (222248, 142340), each share of −59.9 cut toward 0.
    assert_eq!(
        push_off(at(222_307.0, 142_399.0), at(222_276.0, 142_368.0), 100.0),
        at(222_248.0, 142_340.0)
    );
    assert_eq!(
        push_off(at(0.0, 0.0), at(31.0, 31.0), 100.0),
        at(59.0, 59.0)
    );
    // On its target's own place the point is its own.
    assert_eq!(push_off(at(5.0, 7.0), at(5.4, 7.4), 100.0), at(5.0, 7.0));
}

#[test]
fn the_hero_moving_nearer_than_its_band_pushes_its_target() {
    let reach = reach(SIZE, SIZE);
    let lo = units(reach) - BAND;
    let target = at(500.0, 300.0);
    let off = |x: f32| at(500.0 + x, 300.0);
    // Moving, nearer than the band's lower bound by the nearest whole unit: it pushes.
    assert_eq!(
        hero_pushes(true, off(lo - 0.6), target, reach),
        Some(push_off(off(lo - 0.6), target, units(reach)))
    );
    // At the bound by the nearest whole unit, or standing, it does not.
    assert_eq!(hero_pushes(true, off(lo - 0.4), target, reach), None);
    assert_eq!(hero_pushes(false, off(lo - 10.0), target, reach), None);
}

#[test]
fn an_order_to_walk_within_30_along_each_axis_only_turns_one_that_stands() {
    let here = at(100.0, 100.0);
    // Standing or striking: within 30 along both axes it turns, beyond along either it walks.
    assert!(!walks_to_order(false, here, at(130.0, 70.0)));
    assert!(walks_to_order(false, here, at(130.5, 100.0)));
    assert!(walks_to_order(false, here, at(100.0, 69.0)));
    // Moving, it walks to any point, its own place too.
    assert!(walks_to_order(true, here, here));
}

/// The type 56 (class 8) fighting the hero in melee.
fn dasher() -> Mind {
    let mut dasher = Mind::new(
        Spot::default(),
        0x1,
        (true, false),
        None,
        SPEEDS,
        (DASHER, 8),
    );
    dasher.fighting = true;
    dasher
}

#[test]
fn the_type_56s_dash_takes_it_96_on_a_tick_a_figure_at_every_19th_step() {
    let along = |line: Vec<Spot>| line.into_iter().map(|p| (p.x, p.y)).collect::<Vec<_>>();
    // Seen (#4133): on a line of (−376, +407) the points after 1, 20, 39, 58, 77 and 96 steps,
    // 89 across after 96 along.
    assert_eq!(
        along(dash_line(at(0.0, 0.0), at(-376.0, 407.0))),
        [
            (-1.0, 1.0),
            (-18.0, 20.0),
            (-36.0, 39.0),
            (-54.0, 58.0),
            (-71.0, 77.0),
            (-89.0, 96.0)
        ]
    );
    // A line of 50 whole units along its longer axis: the points after 1, 20 and 39 steps,
    // from where it stands.
    assert_eq!(
        along(dash_line(at(1000.5, 2000.0), at(1051.2, 2010.0))),
        [(1001.5, 2000.0), (1020.5, 2004.0), (1039.5, 2008.0)]
    );
    // Of 96 steps the last point is the line's end; of 95 it stops at the 77th.
    assert_eq!(
        dash_line(at(0.0, 0.0), at(0.0, -96.0)).last(),
        Some(&at(0.0, -96.0))
    );
    assert_eq!(
        dash_line(at(0.0, 0.0), at(95.0, 0.0)).last(),
        Some(&at(77.0, 0.0))
    );
    assert!(dash_line(at(3.0, 4.0), at(3.5, 4.0)).is_empty());
}

#[test]
fn the_type_56_dashes_at_its_target_by_its_roll_and_strikes_it_within_its_reach() {
    let sight = |x: f32, way: bool| Pursuit {
        way,
        ..listed(at(x, 0.0), 0, at(x, 0.0))
    };
    let dashes = |mut mind: Mind, sight: &Pursuit| {
        mind.pursue(sight, || true, &mut Rolls(vec![0; 20])) == Some(Pursues::Dashes)
    };
    // By its roll of 0 in 11, its target from 151 to 699 off by a straight way that the
    // creatures block, it takes the dash.
    for x in [151.0, 500.0, 699.0] {
        assert!(dashes(dasher(), &sight(x, true)), "{x}");
    }
    for x in [150.0, 700.0] {
        assert!(!dashes(dasher(), &sight(x, true)), "{x}");
    }
    assert!(!dashes(dasher(), &sight(500.0, false)));
    assert!(!dashes(goblin(), &sight(500.0, true)));
    let striking = Pursuit {
        striking: true,
        ..sight(500.0, true)
    };
    assert!(!dashes(dasher(), &striking));
    let mut fives = Rolls(vec![5; 20]);
    assert_ne!(
        dasher().pursue(&sight(500.0, true), || true, &mut fives),
        Some(Pursues::Dashes)
    );
    // Dashing, it rolls nothing and asks no way: a tick on beyond its reach, the strike within
    // it, and then it fights hand to hand.
    let mut dasher = dasher();
    let reach = reach_f32(dasher.size(), SIZE);
    let none = &mut Rolls(Vec::new());
    assert_eq!(
        dasher.pursue(&sight(500.0, true), || true, &mut Rolls(vec![0])),
        Some(Pursues::Dashes)
    );
    for x in [404.0, reach + 1.0] {
        assert_eq!(
            dasher.pursue(&sight(x, false), || true, none),
            Some(Pursues::Dashes)
        );
    }
    assert_eq!(
        dasher.pursue(&sight(reach, false), || true, none),
        Some(Pursues::DashStrikes)
    );
    assert!(matches!(
        dasher.pursue(&sight(reach, false), || true, &mut Rolls(vec![1; 20])),
        Some(Pursues::Strikes(_))
    ));
}

#[test]
fn a_held_heros_foe_stands_off_the_type_56_always_another_by_its_roll_and_stops_its_fight() {
    let free = |x: f32| listed(at(x, 0.0), 0, at(x, 0.0));
    let held = |x: f32| Pursuit {
        held: Some(20),
        hired: false,
        boss: false,
        ..free(x)
    };
    let none = &mut Rolls(Vec::new());
    // The type 56 at once, its dash ended.
    let mut dasher = dasher();
    dasher.dashing = true;
    assert_eq!(
        dasher.pursue(&held(400.0), || true, none),
        Some(Pursues::StandsOff)
    );
    assert_ne!(
        dasher.pursue(&free(400.0), || true, &mut Rolls(vec![1; 20])),
        Some(Pursues::Dashes)
    );
    assert!(!dasher.fighting());
    // Another type by the balance's roll in 1,000: 20 fights on, 19 stands off.
    let mut goblin = goblin();
    assert_ne!(
        goblin.pursue(&held(130.0), || true, &mut Rolls(vec![20; 20])),
        Some(Pursues::StandsOff)
    );
    assert!(goblin.fighting());
    goblin.deaf = true;
    assert_eq!(
        goblin.pursue(&held(130.0), || true, &mut Rolls(vec![19])),
        Some(Pursues::StandsOff)
    );
    // Standing off, it stops (`0x54E6D0(1, 0)`): out of its fight, its bit `0x10` cleared, so
    // that its target free again it strikes not.
    assert!(!goblin.fighting() && !goblin.deaf);
    assert_eq!(goblin.pursue(&free(130.0), || true, none), None);
    // The hero's look at the hold's end finds her held and takes it not; the next does, and it
    // comes at her.
    let mut rng = Rng::of(48, 38, 3);
    let thought = goblin.think(
        &Senses {
            looked_held: true,
            ..sensing(130.0, 0.0, (true, false, true))
        },
        |_| true,
        || false,
        |_| true,
        &mut rng,
    );
    assert!(!thought.attacks && !goblin.fighting());
    let thought = goblin.think(
        &sensing(130.0, 0.0, (true, false, false)),
        |_| true,
        || false,
        |_| true,
        &mut rng,
    );
    assert!(thought.attacks, "{thought:?}");
}

/// The side of the fighters that the looks' tests weigh, none of their lookers'.
const FIGHTERS: u8 = 15;

#[test]
fn an_idle_hostiles_look_takes_a_near_fighter_or_a_marked_one_in_one_tick_of_three() {
    use crate::spawning::Script;
    // docs/re/ai.md, "Foes among the creatures": the hero 500 off, a goblin of the side 2.
    let goblin = Mind::new(at(0.0, 0.0), 0x1, (false, true), None, SPEEDS, (76, 2));
    let hero = at(500.0, 0.0);
    let foe = |x: f32, side: u8, fights: bool, marked: bool| Foe {
        at: at(x, 0.0),
        takes_on: true,
        size: SIZE,
        creature: GOBLIN,
        side,
        fights,
        marked,
        hero: false,
    };
    let look = |mind: &Mind, foes: &[Foe], followed: bool, rolls: Vec<u32>| {
        let mut script = Script::new(rolls);
        let picked = mind.picks_foe((at(0.0, 0.0), hero), foes, followed, &mut script);
        (picked, script.taken())
    };
    let fighter = foe(200.0, FIGHTERS, true, false);
    // The look's roll of 2 gives it, and each found is taken in two cases of three.
    assert_eq!(look(&goblin, &[fighter], false, vec![2, 1]), (Some(0), 2));
    assert_eq!(look(&goblin, &[fighter], false, vec![2, 0]), (None, 2));
    assert_eq!(look(&goblin, &[fighter], false, vec![1, 1]), (None, 1));
    // The hero's list holding a follower that stops the looks, it draws no roll and looks not.
    assert_eq!(look(&goblin, &[fighter], true, vec![2, 1]), (None, 0));
    // The last taken counts.
    let two = [fighter, foe(300.0, FIGHTERS, true, false)];
    assert_eq!(look(&goblin, &two, false, vec![2, 1, 1]), (Some(1), 3));
    assert_eq!(look(&goblin, &two, false, vec![2, 1, 0]), (Some(0), 3));
    // Not fighting, of its own side or farther than the hero, a plain one is passed, with no
    // roll drawn; no farther than the hero by the rounded distances, it is taken.
    for passed in [
        foe(200.0, FIGHTERS, false, false),
        foe(200.0, 2, true, false),
        foe(500.6, FIGHTERS, true, false),
    ] {
        assert_eq!(look(&goblin, &[passed], false, vec![2, 1]), (None, 1));
    }
    assert_eq!(
        look(
            &goblin,
            &[foe(500.4, FIGHTERS, true, false)],
            false,
            vec![2, 1]
        ),
        (Some(0), 2)
    );
    // A marked one, turned or of the scripts' tag, whatever its side, its fight and its distance
    // against the hero's, but nearer than 800 by the rounded distance.
    let marked = foe(799.4, 2, false, true);
    assert_eq!(look(&goblin, &[marked], false, vec![2, 1]), (Some(0), 2));
    let beyond = foe(799.6, 2, false, true);
    assert_eq!(look(&goblin, &[beyond], false, vec![2, 1]), (None, 1));
    // So is a fighter nearer than 800 alone, the hero farther.
    let far_hero = |foes: &[Foe]| {
        let mut script = Script::new(vec![2, 1]);
        goblin.picks_foe((at(0.0, 0.0), at(2_000.0, 0.0)), foes, false, &mut script)
    };
    assert_eq!(far_hero(&[foe(799.4, FIGHTERS, true, false)]), Some(0));
    assert_eq!(far_hero(&[foe(799.6, FIGHTERS, true, false)]), None);
    // Off the origin, the distances are from where it stands.
    let off = |x: f32| {
        let mut script = Script::new(vec![2, 1]);
        let fighter = Foe {
            at: at(1_000.0 + x, 0.0),
            ..fighter
        };
        let (here, hero) = (at(1_000.0, 0.0), at(1_500.0, 0.0));
        goblin.picks_foe((here, hero), &[fighter], false, &mut script)
    };
    assert_eq!(off(200.0), Some(0));
    assert_eq!(off(600.0), None);
}

#[test]
fn the_side_5_the_turned_and_the_type_75_look_always_and_take_those_their_cases_admit() {
    use crate::spawning::Script;
    let hero = at(500.0, 0.0);
    let foe = |side: u8, creature: u32| Foe {
        at: at(700.0, 0.0),
        takes_on: true,
        size: SIZE,
        creature,
        side,
        fights: false,
        marked: false,
        hero: false,
    };
    let look = |mind: &Mind, foe: Foe, followed: bool, rolls: Vec<u32>| {
        let mut script = Script::new(rolls);
        let picked = mind.picks_foe((at(0.0, 0.0), hero), &[foe], followed, &mut script);
        (picked, script.taken())
    };
    // A black rider of the side 5 looks whatever its roll and the hero's followers, and takes
    // one that does not fight, farther than the hero, of a side not 3, 5 or 6.
    let mut rider = Mind::new(at(0.0, 0.0), 0x1, (false, true), None, SPEEDS, (76, 2));
    rider.side = LOOKS_ALWAYS;
    assert_eq!(
        look(&rider, foe(2, GOBLIN), false, vec![0, 1]),
        (Some(0), 2)
    );
    assert_eq!(look(&rider, foe(2, GOBLIN), true, vec![1]), (Some(0), 1));
    for spared in SPARED_BY_SIDE_5 {
        assert_eq!(
            look(&rider, foe(spared, GOBLIN), false, vec![0, 1]),
            (None, 1)
        );
    }
    // One turned over takes any.
    let mut turned = Mind::new(at(0.0, 0.0), 0x1, (false, true), None, SPEEDS, (76, 2));
    turned.turned = true;
    assert_eq!(look(&turned, foe(5, GOBLIN), true, vec![1]), (Some(0), 1));
    // The type 75 takes those of its own side too, not of the types it spares.
    let spider = Mind::new(
        at(0.0, 0.0),
        0x1,
        (false, true),
        None,
        SPEEDS,
        (AGAINST_ALL, 2),
    );
    assert_eq!(look(&spider, foe(2, GOBLIN), true, vec![1]), (Some(0), 1));
    for spared in SPARED_BY_AGAINST_ALL {
        assert_eq!(look(&spider, foe(2, spared), true, vec![1]), (None, 0));
    }
    // A plain goblin takes none of them.
    let goblin = Mind::new(at(0.0, 0.0), 0x1, (false, true), None, SPEEDS, (76, 2));
    assert_eq!(look(&goblin, foe(2, GOBLIN), false, vec![2, 1]), (None, 1));
}

#[test]
fn a_follower_of_the_flag_0x100_or_of_the_scripts_tag_0x50_stops_the_looks() {
    assert!(stops_looks(FOLLOWS) && stops_looks(TAGGED) && stops_looks(0x1_0101));
    assert!(!stops_looks(0) && !stops_looks(0x4 | 0x1));
}

/// A goblin warrior (76, class 8) fighting the hero in melee.
fn goblin() -> Mind {
    let mut goblin = Mind::new(Spot::default(), 0x1, (true, false), None, SPEEDS, (76, 8));
    goblin.fighting = true;
    goblin
}

/// What a goblin at `here` sees of the hero at the origin, standing, the `index`-th of the
/// hero's hostiles, whose first stands at `first`.
fn listed(here: Spot, index: usize, first: Spot) -> Pursuit {
    Pursuit {
        hero_size: SIZE,
        outdoors: true,
        fly_slot: false,
        ghost: false,
        ground: true,
        strikes_down: false,
        levels_meet: true,
        way: false,
        held: None,
        hired: false,
        boss: false,
        target_level: 1,
        here,
        hero: Spot::default(),
        walk: None,
        striking: false,
        health: Some((72, 72)),
        target_makes: false,
        listed: Some((index, first)),
        targeted: false,
        time: 1.0,
    }
}

#[test]
fn a_creature_coming_on_strikes_at_the_first_tick_that_finds_it_in_the_band() {
    let mut rng = Rng::of(7, 0, 2);
    let coming = |here: Spot, levels_meet| Pursuit {
        walk: Some(Walking {
            target: Spot::default(),
            next: Spot::default(),
            comes_on: true,
            runs: true,
        }),
        levels_meet,
        ..listed(here, 0, here)
    };
    // Seen (#4138): the goblin warrior that ran 19 units along each axis from 151 off stood a
    // tick on 124.5 off and struck there; at 145.4 and 114.6, its distance by the nearest
    // whole unit 145 and 115, it strikes too.
    for here in [at(-88.0, 88.0), at(145.4, 0.0), at(114.6, 0.0)] {
        let mut goblin = goblin();
        let pursues = goblin.pursue(&coming(here, true), || true, &mut rng);
        assert!(matches!(pursues, Some(Pursues::Strikes(_))), "{here:?}");
    }
    // A blow already under way, it rolls no new one.
    let busy = Pursuit {
        striking: true,
        ..coming(at(-88.0, 88.0), true)
    };
    assert_eq!(
        goblin().pursue(&busy, || true, &mut Rng::of(7, 0, 3)),
        Some(Pursues::Strikes(None))
    );
    // Beyond the band, at 145.6, it walks on; its target on another level, it strikes not.
    let mut goblin = goblin();
    let beyond = goblin.pursue(&coming(at(145.6, 0.0), true), || true, &mut rng);
    assert_eq!(beyond, None);
    let elsewhere = goblin.pursue(&coming(at(-88.0, 88.0), false), || true, &mut rng);
    assert!(!matches!(elsewhere, Some(Pursues::Strikes(_))));
    // Coming on from afar, its walk stops nearer than its reach, the band's middle, at the
    // latest.
    assert!(matches!(
        goblin.pursue(
            &listed(at(600.0, 0.0), 0, at(600.0, 0.0)),
            || true,
            &mut rng
        ),
        Some(Pursues::ComesOn { within, .. }) if (within - 130.0).abs() < 1e-6
    ));
}

#[test]
fn a_creature_strikes_its_target_on_its_own_level_alone() {
    let mut rng = Rng::of(7, 0, 1);
    let at = |x, y| Spot::new(x, y);
    // In the band of an armed goblin and a hero of the size 130, 115 to 145, its far edge
    // too, on one level: it strikes.
    for x in [130.0, 145.0] {
        let sight = listed(at(x, 0.0), 0, at(x, 0.0));
        assert!(matches!(
            goblin().pursue(&sight, || true, &mut rng),
            Some(Pursues::Strikes(_))
        ));
    }
    // On another, as through a doorway, it comes on, in its band or nearer (#3852).
    for x in [130.0, 60.0] {
        let apart = Pursuit {
            levels_meet: false,
            way: false,
            held: None,
            hired: false,
            boss: false,
            ..listed(at(x, 0.0), 0, at(x, 0.0))
        };
        assert!(matches!(
            goblin().pursue(&apart, || true, &mut rng),
            Some(Pursues::ComesOn { .. })
        ));
    }
}

#[test]
fn a_creature_too_near_steps_off_its_reach_and_strikes_where_it_stops() {
    let mut rng = Rng::of(7, 0, 1);
    let at = |x, y| Spot::new(x, y);
    // The band of an armed goblin and a hero of the size 130: 115 to 145 about the reach of
    // 130, which it steps from its own place away from the hero.
    let mut near = goblin();
    let sight = listed(at(40.0, 0.0), 0, at(40.0, 0.0));
    assert_eq!(
        near.pursue(&sight, || true, &mut rng),
        Some(Pursues::StepsBack(at(170.0, 0.0)))
    );
    // Stepping back, it is steered at each tick to its place mirrored about the hero's while
    // nearer than the band, strikes as it reaches the band, its distance rounded to the
    // nearest, and comes on beyond it or with the hero on another level.
    let stepping = |x, y| Pursuit {
        walk: Some(Walking {
            target: at(170.0, 0.0),
            next: at(170.0, 0.0),
            comes_on: false,
            runs: true,
        }),
        ..listed(at(x, y), 0, at(x, y))
    };
    assert_eq!(
        near.pursue(&stepping(60.0, 0.0), || true, &mut rng),
        Some(Pursues::StepsBack(at(120.0, 0.0)))
    );
    // The hero moved aside: the mirror is about its new place.
    assert_eq!(
        near.pursue(&stepping(48.0, 36.0), || true, &mut rng),
        Some(Pursues::StepsBack(at(96.0, 72.0)))
    );
    assert_eq!(
        near.pursue(&stepping(114.4, 0.0), || true, &mut rng),
        Some(Pursues::StepsBack(at(228.8, 0.0)))
    );
    assert!(matches!(
        near.pursue(&stepping(114.6, 0.0), || true, &mut rng),
        Some(Pursues::Strikes(Some(_)))
    ));
    let mut apart = goblin();
    assert!(matches!(
        apart.pursue(&sight, || true, &mut rng),
        Some(Pursues::StepsBack(_))
    ));
    let other_level = Pursuit {
        levels_meet: false,
        ..stepping(120.0, 0.0)
    };
    assert!(matches!(
        apart.pursue(&other_level, || true, &mut rng),
        Some(Pursues::ComesOn { .. })
    ));
    // At the band's far edge, 145 rounded, it strikes.
    let mut far = goblin();
    assert!(matches!(
        far.pursue(&sight, || true, &mut rng),
        Some(Pursues::StepsBack(_))
    ));
    assert!(matches!(
        far.pursue(&stepping(145.4, 0.0), || true, &mut rng),
        Some(Pursues::Strikes(Some(_)))
    ));
    // Stopped short of the band, it strikes where it stands, the second of the hero's
    // hostiles too, deciding no place anew (the sub-state 2).
    let mut short = goblin();
    assert!(matches!(
        short.pursue(&sight, || true, &mut rng),
        Some(Pursues::StepsBack(_))
    ));
    let stopped = listed(at(90.0, 30.0), 2, at(90.0, 90.0));
    assert!(matches!(
        goblin().pursue(&stopped, || true, &mut rng),
        Some(Pursues::TakesPlace { .. })
    ));
    assert!(matches!(
        short.pursue(&stopped, || true, &mut rng),
        Some(Pursues::Strikes(Some(_)))
    ));
    // Then, at the strike's end, it decides anew.
    assert!(matches!(
        short.pursue(&stopped, || true, &mut rng),
        Some(Pursues::TakesPlace { .. })
    ));
    // One made at the hero's own point steps off it its reach in a rolled direction, and
    // where it stops it strikes (#2513, #4134).
    let off = |pursues| match pursues {
        Some(Pursues::StepsBack(to)) => (to - Spot::default()).length(),
        other => panic!("{other:?}"),
    };
    let mut risen = goblin();
    let on_the_hero = listed(Spot::default(), 0, Spot::default());
    let step = off(risen.pursue(&on_the_hero, || true, &mut rng));
    assert!((128.0..=130.0).contains(&step), "{step}");
    assert!(matches!(
        risen.pursue(&on_the_hero, || true, &mut rng),
        Some(Pursues::Strikes(Some(_)))
    ));
    // So does the second of the hero's hostiles there, whose place lies within its band.
    let mut second = goblin();
    let crowded = listed(Spot::default(), 1, at(50.0, 0.0));
    let step = off(second.pursue(&crowded, || true, &mut rng));
    assert!((128.0..=130.0).contains(&step), "{step}");
    assert!(matches!(
        second.pursue(&crowded, || true, &mut rng),
        Some(Pursues::Strikes(Some(_)))
    ));
}

/// What a goblin at `here` sees of the hero at the origin as it walks, coming on or not, at a
/// run.
fn walking(here: Spot, comes_on: bool) -> Pursuit {
    Pursuit {
        walk: Some(Walking {
            target: Spot::default(),
            next: Spot::default(),
            comes_on,
            runs: true,
        }),
        ..listed(here, 0, here)
    }
}

#[test]
fn a_casters_walk_into_its_band_leaves_both_steps_counters_to_its_melee() {
    // docs/re/fight.md, "Stepping off its target": the casters' band shares the step's
    // counters, its walk writing `+0x12B` 1 beside the moves counted in `+0x12A`; its special
    // mode cleared alone, the creature takes the counters' branch at its next tick moving in
    // the band's sub-state, the mirror's raise reaching an order given.
    let mut rng = Rng::of(7, 0, 1);
    let mut caster = goblin();
    caster.comes = 1;
    let to = at(-70.0, 0.0);
    assert_eq!(caster.walks_into_band(to), Pursues::KeepsBand(to));
    assert!(caster.banding && caster.mirrors == BAND_WALKED && !caster.cast_ordered());
    caster.banding = false;
    assert!(matches!(
        caster.pursue(&walking(at(90.0, 120.0), true), || true, &mut rng),
        Some(Pursues::Steers { .. })
    ));
    assert_eq!((caster.comes, caster.mirrors), (2, ORDER_GIVEN));
    assert!(caster.cast_ordered());
}

#[test]
fn the_steps_counters_steer_a_creature_to_its_bands_middle_then_strike_at_once() {
    // docs/re/fight.md, "Stepping off its target": a goblin's band 115 to 145 about its reach
    // of 130 from a hero of the size 130 at the origin.
    let mut rng = Rng::of(7, 0, 1);
    let mut goblin = goblin();
    // It steps off, is steered once by the mirror and comes on beyond the band: both counters 1.
    let near = listed(at(40.0, 0.0), 0, at(40.0, 0.0));
    assert!(matches!(
        goblin.pursue(&near, || true, &mut rng),
        Some(Pursues::StepsBack(_))
    ));
    assert_eq!(
        goblin.pursue(&walking(at(60.0, 0.0), false), || true, &mut rng),
        Some(Pursues::StepsBack(at(120.0, 0.0)))
    );
    assert!(matches!(
        goblin.pursue(&walking(at(160.0, 0.0), false), || true, &mut rng),
        Some(Pursues::ComesOn { .. })
    ));
    assert_eq!((goblin.comes, goblin.mirrors), (1, 1));
    // Coming on, it is steered to the point 130 from the hero on the line through it, at its
    // gait, backwards within the band's far edge, for three ticks.
    let steers = |to, backwards| {
        Some(Pursues::Steers {
            to,
            runs: true,
            backwards,
        })
    };
    assert_eq!(
        goblin.pursue(&walking(at(90.0, 120.0), true), || true, &mut rng),
        steers(at(78.0, 104.0), false)
    );
    assert_eq!(
        goblin.pursue(&walking(at(87.0, 116.0), false), || true, &mut rng),
        steers(at(78.0, 104.0), true)
    );
    assert_eq!(
        goblin.pursue(&walking(at(-30.0, 40.0), false), || true, &mut rng),
        steers(at(-78.0, 104.0), true)
    );
    assert_eq!((goblin.comes, goblin.mirrors), (4, 4));
    // Then it strikes at once wherever the hero stands, both counters 0: 50 off, nearer than
    // the band, the attack's start refuses that strike.
    assert_eq!(
        goblin.pursue(&walking(at(-30.0, 40.0), false), || true, &mut rng),
        Some(Pursues::Refused)
    );
    assert_eq!((goblin.comes, goblin.mirrors), (0, 0));
}

#[test]
fn the_steps_counters_strike_nearer_than_the_band_is_refused_unless_of_the_heroes_class() {
    // docs/re/fight.md, "Stepping off its target": a goblin's band 115 to 145 from a hero of the
    // size 130 at the origin; its counters' strike refused nearer than 115, as rounded.
    let mut rng = Rng::of(7, 0, 1);
    let counted = || Mind {
        comes: 4,
        mirrors: 4,
        ..goblin()
    };
    let at_x = |x| walking(at(x, 0.0), true);
    for (x, refused) in [
        (50.0, true),
        (114.4, true),
        (114.6, false),
        (115.0, false),
        (130.0, false),
        (200.0, false),
    ] {
        let mut goblin = counted();
        let next = goblin.pursue(&at_x(x), || true, &mut rng);
        if refused {
            assert_eq!(next, Some(Pursues::Refused), "{x}");
        } else {
            assert!(matches!(next, Some(Pursues::Strikes(Some(_)))), "{x}");
        }
        assert_eq!((goblin.comes, goblin.mirrors), (0, 0), "{x}");
    }
    // The heroes' class strikes nearer too, and a strike under way is not refused.
    let mut hero_like = Mind {
        class: HEROES_CLASS,
        ..counted()
    };
    assert!(matches!(
        hero_like.pursue(&at_x(50.0), || true, &mut rng),
        Some(Pursues::Strikes(Some(_)))
    ));
    let mut striking = counted();
    let sight = Pursuit {
        striking: true,
        ..walking(at(50.0, 0.0), true)
    };
    assert_eq!(
        striking.pursue(&sight, || true, &mut rng),
        Some(Pursues::Strikes(None))
    );
    // Standing after its step back, its strike is marked a near one and passes nearer too.
    let mut standing = Mind {
        stepped: true,
        ..counted()
    };
    let stands = listed(at(60.0, 0.0), 0, at(60.0, 0.0));
    assert!(matches!(
        standing.pursue(&stands, || true, &mut rng),
        Some(Pursues::Strikes(Some(_)))
    ));
}

#[test]
fn an_unmarked_strike_at_a_target_on_another_layer_is_refused() {
    // docs/re/fight.md, "Stepping off its target": on another layer than its target's the
    // attack's start passes a strike marked a near one alone, a creature of the heroes' class too.
    let mut rng = Rng::of(7, 0, 1);
    let apart = |sight: Pursuit| Pursuit {
        levels_meet: false,
        ..sight
    };
    // The counters' strike, which carries no mark, at any distance and of any class.
    for class in [goblin().class, HEROES_CLASS] {
        for x in [50.0, 130.0, 200.0] {
            let mut counted = Mind {
                comes: 4,
                mirrors: 4,
                class,
                ..goblin()
            };
            let next = counted.pursue(&apart(walking(at(x, 0.0), true)), || true, &mut rng);
            assert_eq!(next, Some(Pursues::Refused), "{class} {x}");
            assert_eq!((counted.comes, counted.mirrors), (0, 0), "{class} {x}");
        }
    }
    // Standing after its step back, marked only nearer than the band's lower bound, 115: refused
    // there and farther, and struck nearer.
    for (x, refused) in [(114.4, false), (114.6, true), (140.0, true)] {
        let mut standing = Mind {
            stepped: true,
            ..goblin()
        };
        let stands = apart(listed(at(x, 0.0), 0, at(x, 0.0)));
        let next = standing.pursue(&stands, || true, &mut rng);
        if refused {
            assert_eq!(next, Some(Pursues::Refused), "{x}");
        } else {
            assert!(matches!(next, Some(Pursues::Strikes(Some(_)))), "{x}");
        }
    }
    // A strike under way is not refused.
    let mut striking = Mind {
        stepped: true,
        ..goblin()
    };
    let sight = Pursuit {
        striking: true,
        ..apart(listed(at(140.0, 0.0), 0, at(140.0, 0.0)))
    };
    assert_eq!(
        striking.pursue(&sight, || true, &mut rng),
        Some(Pursues::Strikes(None))
    );
    // Its place held, the hero on another layer within its band, it comes on rather than strikes.
    let mut placing = Mind {
        placing: Some(true),
        ..goblin()
    };
    assert!(matches!(
        placing.pursue(
            &apart(listed(at(130.0, 0.0), 0, at(130.0, 0.0))),
            || true,
            &mut rng
        ),
        Some(Pursues::ComesOn { runs: true, .. })
    ));
    // On its own layer it strikes at its band's upper bound, 145, and comes on beyond it.
    for (x, comes_on) in [(145.0, false), (145.5, true)] {
        let mut placing = Mind {
            placing: Some(true),
            ..goblin()
        };
        let next = placing.pursue(&listed(at(x, 0.0), 0, at(x, 0.0)), || true, &mut rng);
        assert_eq!(
            matches!(next, Some(Pursues::ComesOn { runs: true, .. })),
            comes_on,
            "{x}"
        );
    }
}

#[test]
fn the_steps_counters_steer_only_a_creature_that_moves_with_both_above_0() {
    let mut rng = Rng::of(7, 0, 1);
    let steered = |mind: &mut Mind, sight: &Pursuit, rng: &mut Rng| {
        matches!(
            mind.pursue(sight, || true, rng),
            Some(Pursues::Steers { .. })
        )
    };
    // Its come-ons alone counted, it strikes in the band as it comes on; the mirror's alone,
    // it is steered by the mirror.
    let mut comes = Mind {
        comes: 9,
        ..goblin()
    };
    assert!(matches!(
        comes.pursue(&walking(at(130.0, 0.0), true), || true, &mut rng),
        Some(Pursues::Strikes(_))
    ));
    let mut mirrors = Mind {
        mirrors: 9,
        stepped: true,
        ..goblin()
    };
    assert_eq!(
        mirrors.pursue(&walking(at(60.0, 0.0), false), || true, &mut rng),
        Some(Pursues::StepsBack(at(120.0, 0.0)))
    );
    // One above 3 and the other not, 3 too, it is steered still, coming on, stepping back or to
    // its place.
    for (comes, mirrors, stepped, placing, comes_on) in [
        (4, 3, false, None, true),
        (3, 4, true, None, false),
        (2, 2, false, Some(true), false),
    ] {
        let mut mind = Mind {
            comes,
            mirrors,
            stepped,
            placing,
            ..goblin()
        };
        assert!(steered(
            &mut mind,
            &walking(at(130.0, 0.0), comes_on),
            &mut rng
        ));
        assert_eq!((mind.comes, mind.mirrors), (comes + 1, mirrors + 1));
        assert!(mind.placing.is_none());
    }
    // Neither coming on, nor stepping back, nor to its place, its walk goes on.
    let mut other = Mind {
        comes: 2,
        mirrors: 2,
        ..goblin()
    };
    assert_eq!(
        other.pursue(&walking(at(130.0, 0.0), false), || true, &mut rng),
        None
    );
    // Standing after its step back, it strikes where it stands, both counters kept.
    let mut standing = Mind {
        comes: 2,
        mirrors: 2,
        stepped: true,
        ..goblin()
    };
    let stands = listed(at(130.0, 0.0), 0, at(130.0, 0.0));
    assert!(matches!(
        standing.pursue(&stands, || true, &mut rng),
        Some(Pursues::Strikes(_))
    ));
    assert_eq!((standing.comes, standing.mirrors), (2, 2));
}

#[test]
fn the_mirror_steers_a_creature_to_its_place_mirrored_about_the_heros_wherever_it_stands() {
    // The hero at 100,50, the goblin stepping back 40 off along `+x`: to 40 beyond itself.
    let mut goblin = Mind {
        stepped: true,
        ..goblin()
    };
    let sight = Pursuit {
        hero: at(100.0, 50.0),
        ..walking(at(140.0, 50.0), false)
    };
    assert_eq!(
        goblin.pursue(&sight, || true, &mut Rng::of(7, 0, 1)),
        Some(Pursues::StepsBack(at(180.0, 50.0)))
    );
    assert_eq!(goblin.mirrors, 1);
}

#[test]
fn a_creature_counts_its_come_ons_beyond_the_band_or_off_its_targets_level() {
    let mut rng = Rng::of(7, 0, 1);
    let mut goblin = goblin();
    // 146 off, beyond the band, it walks on and counts; 145 off, in it, it strikes and does not.
    assert_eq!(
        goblin.pursue(&walking(at(146.0, 0.0), true), || true, &mut rng),
        None
    );
    assert!(matches!(
        goblin.pursue(&walking(at(145.0, 0.0), true), || true, &mut rng),
        Some(Pursues::Strikes(_))
    ));
    assert_eq!(goblin.comes, 1);
    let elsewhere = Pursuit {
        levels_meet: false,
        ..walking(at(130.0, 0.0), true)
    };
    goblin.pursue(&elsewhere, || true, &mut rng);
    assert_eq!(goblin.comes, 2);
    // A byte, 255 raised is 0.
    goblin.comes = 255;
    goblin.pursue(&walking(at(146.0, 0.0), true), || true, &mut rng);
    assert_eq!(goblin.comes, 0);
    // The sub-state 0 sets both to 0, after a cast or as it leaves its fight, and so does a
    // switch from its bow.
    let counted = Mind {
        comes: 3,
        mirrors: 3,
        ..goblin.clone()
    };
    let mut cast = counted.clone();
    cast.cast_ends();
    assert_eq!((cast.comes, cast.mirrors), (0, 0));
    let mut melee = counted;
    melee.goes_to_melee(None);
    assert_eq!((melee.comes, melee.mirrors), (0, 0));
}

#[test]
fn the_steps_counters_point_lies_the_reach_from_the_target_on_the_line_through_the_creature() {
    // 98 off, 90 and 40 along the axes, as the integer division cuts each share.
    assert_eq!(
        steered_to(at(100.0, 60.0), at(10.0, 20.0), 130.0),
        at(129.0, 73.0)
    );
    // On its target's place the point is the target's; within a unit the distance is 1.
    assert_eq!(
        steered_to(at(10.0, 20.0), at(10.0, 20.0), 130.0),
        at(10.0, 20.0)
    );
    assert_eq!(
        steered_to(at(1.0, 1.0), Spot::default(), 130.0),
        at(130.0, 130.0)
    );
}

#[test]
fn the_reach_is_the_mean_of_the_two_types_sizes() {
    // The Seraphim, the Gladiator and the Mage beside a goblin warrior, of the default size.
    assert_eq!(reach(size(1, true), size(76, false)), 115);
    assert_eq!(reach(size(2, true), size(76, false)), 125);
    assert_eq!(reach(size(3, true), size(76, false)), 130);
    // The Dark Elf by what he holds, the Wood Elf, the types 32 to 34, a great beast.
    assert_eq!(size(4, false), 80);
    assert_eq!(size(4, true), 110);
    assert_eq!(size(290, true), 110);
    assert_eq!(size(5, true), 70);
    assert_eq!(size(33, false), 100);
    assert_eq!(size(52, false), 480);
    // In whole units: 70 and 125 reach 97.
    assert_eq!(reach(70, 125), 97);
    let mut mind = Mind::new(Spot::default(), 0x1, (true, false), None, SPEEDS, (4, 0));
    assert_eq!(mind.size(), 80);
    mind.armed = true;
    assert_eq!(mind.size(), 110);
    // The hero's band and hits by its reach with its target.
    assert!(!hero_comes_on(false, 160.0, 115, true));
    assert!(hero_comes_on(false, 161.0, 115, true));
    // On another level within its band it comes on, its way through the door (#4379); striking
    // at once, it strikes where it stands.
    assert!(hero_comes_on(false, 100.0, 115, false));
    assert!(!hero_comes_on(true, 100.0, 115, false));
    assert!(!hero_comes_on(true, 161.0, 115, true));
    // Its hit at one and a half times its band's upper bound, the whole part.
    assert!(hit_lands(240.0, 115, true, false));
    assert!(!hit_lands(240.5, 115, true, false));
    assert!(hit_lands(241.0, 116, true, false));
    assert!(!hit_lands(241.5, 116, true, false));
    // A creature's at three times its band's upper bound.
    assert!(hit_lands(390.0, 115, false, false));
    assert!(!hit_lands(390.5, 115, false, false));
    // A big striker's at the whole part of its share of that.
    assert!(hit_lands(139.0, 115, false, true));
    assert!(!hit_lands(139.5, 115, false, true));
}

#[test]
fn a_creatures_strike_reaches_three_times_its_band_with_its_target() {
    // A goblin warrior (76) against the Seraphim (100) and the Gladiator (120), and a great
    // beast (52, 480) against the Seraphim (#677), small and big.
    let goblin = size(76, false);
    let lands_within = |size, other, big, distance: f32| {
        hit_lands(distance, reach(size, other), false, big)
            && !hit_lands(distance + 0.5, reach(size, other), false, big)
    };
    assert!(lands_within(goblin, size(1, true), false, 390.0));
    assert!(lands_within(goblin, size(2, true), false, 420.0));
    assert!(lands_within(size(52, false), size(1, true), false, 915.0));
    assert!(lands_within(size(52, false), size(1, true), true, 326.0));
    assert!(lands_within(goblin, goblin, false, 435.0));
}

#[test]
fn a_strike_that_does_not_chain_at_a_target_fighting_in_a_line_parries_in_one_case_of_four() {
    let parry = |chains, fights, line, roll, slot| parry(chains, fights, || line, || roll, slot);
    assert_eq!(parry(false, true, true, 1, Some(53)), Some(53));
    assert_eq!(parry(false, true, true, 0, Some(53)), None);
    assert_eq!(parry(false, true, true, 2, Some(53)), None);
    assert_eq!(parry(true, true, true, 1, Some(53)), None);
    assert_eq!(parry(false, false, true, 1, Some(53)), None);
    assert_eq!(parry(false, true, false, 1, Some(53)), None);
    assert_eq!(parry(false, true, true, 1, None), None);
    // The small spider's walk, the slot 27, is no parry's.
    assert_eq!(parry(false, true, true, 1, Some(27)), None);
    assert_eq!(parry(false, true, true, 1, Some(28)), Some(28));
    // The roll is drawn only where the strike may parry.
    let mut drawn = false;
    let _ = super::parry(
        true,
        true,
        || true,
        || {
            drawn = true;
            1
        },
        Some(53),
    );
    assert!(!drawn);
    let _ = super::parry(
        false,
        true,
        || false,
        || {
            drawn = true;
            1
        },
        Some(53),
    );
    assert!(!drawn);
}

#[test]
fn the_heros_attack_strikes_on_while_the_player_asks() {
    // Held or clicked again, it strikes on at its living target.
    assert!(!attack_ends(false, false, true, true));
    // Released with no click owed, it ends with its strike.
    assert!(attack_ends(false, false, true, false));
    // A strike at once, a click elsewhere or the target's death end it, held or not.
    assert!(attack_ends(true, false, true, true));
    assert!(attack_ends(false, true, true, true));
    assert!(attack_ends(false, false, false, true));
}

#[test]
fn a_ctrl_click_on_the_ground_raises_the_chain_to_1_7() {
    // As seen: 1.5000001 to 1.6000001, then 1.7000001, which stays.
    let mut chain = 1.500_000_1;
    chain = ground_shot_chain(chain);
    assert!((chain - 1.6).abs() < 1e-5 && chain < GROUND_SHOT_CHAIN);
    chain = ground_shot_chain(chain);
    assert!((chain - 1.7).abs() < 1e-5 && chain >= GROUND_SHOT_CHAIN);
    assert_eq!(ground_shot_chain(chain), chain);
    assert_eq!(ground_shot_chain(GROUND_SHOT_CHAIN), GROUND_SHOT_CHAIN);
    // From the strikes' 1.0 it rises too.
    assert!((ground_shot_chain(1.0) - 1.1).abs() < 1e-6);
    // The held going on's raise leaves a chain above 1.5 as it is.
    assert_eq!(held_shot_chain(chain), chain);
}

#[test]
fn the_heros_held_shot_goes_on_raising_its_chain_to_1_5() {
    // Five raises from 1.0, the last to 1.5000001, which stays.
    let mut chain = 1.0;
    let mut raised = Vec::new();
    for _ in 0..7 {
        chain = held_shot_chain(chain);
        raised.push(chain);
    }
    assert_eq!(raised[4], 1.500_000_1);
    assert_eq!(raised[5..], [1.500_000_1, 1.500_000_1]);
    assert!((raised[0] - 1.1).abs() < 1e-6 && raised[3] < HELD_SHOT_CHAIN);
    // A chain of 1.5 itself is not below 1.5, nor one raised to 1.7 by the state 8.
    assert_eq!(held_shot_chain(HELD_SHOT_CHAIN), HELD_SHOT_CHAIN);
    assert_eq!(held_shot_chain(1.7), 1.7);
    // It goes on with less than 0.1 s of its clip left.
    assert!(held_shot_goes_on(0.099) && held_shot_goes_on(0.0) && !held_shot_goes_on(0.1));
    // An eighth into its clip, or from its start with the effect 17 or a gun.
    assert_eq!(held_shot_restart(1.6, false), 0.2);
    assert_eq!(held_shot_restart(1.6, true), 0.0);
}

#[test]
fn a_held_strike_gives_way_to_the_next_before_its_clip_ends() {
    // The Seraphim's one-handed clip: one hit, 0.987 s at 1.54 times 1.25; the next starts with
    // 0.13 s left, 0.857 s after the strike's start.
    let speed = 1.54;
    assert!(!strike_gives_way([0.39, 0.0], 0, (0.1, speed), 1));
    assert!(!strike_gives_way([0.39, 0.0], 1, (0.14, speed), 1));
    assert!(strike_gives_way([0.39, 0.0], 1, (0.129, speed), 1));
    assert!((0.987 - STRIKE_TURN / speed - 0.857).abs() < 0.001);
    // A clip of two hits waits for its second.
    assert!(!strike_gives_way([0.3, 0.95], 1, (0.05, speed), 1));
    assert!(strike_gives_way([0.3, 0.95], 2, (0.05, speed), 1));
    // A faster strike turns sooner.
    assert!(!strike_gives_way([0.39, 0.0], 1, (0.1, 2.2), 1));
    // Two weapons' strike of one hit point waits for its second hit too (#2748).
    assert!(!strike_gives_way([0.39, 0.0], 1, (0.05, speed), 8));
    assert!(strike_gives_way([0.39, 0.0], 2, (0.05, speed), 8));
}

#[test]
fn two_weapons_hit_twice_whatever_the_clip() {
    // A clip of one hit point hits once with one weapon, and with two a second time at the
    // step after the first (`0x4EA1F0`, #2748).
    assert!(!hit_due([0.4, 0.0], 0, 0.39, 8, true));
    assert!(hit_due([0.4, 0.0], 0, 0.4, 1, true));
    assert!(!hit_due([0.4, 0.0], 1, 1.0, 1, true));
    assert!(hit_due([0.4, 0.0], 1, 0.4, 8, true));
    assert!(!hit_due([0.4, 0.0], 2, 1.0, 8, true));
    // A clip of two hit points hits its second at its own point.
    assert!(!hit_due([0.3, 0.4], 1, 0.39, 8, true));
    assert!(hit_due([0.3, 0.4], 1, 0.4, 1, true));
    // A first point of 0 is the clip's half.
    assert!(!hit_due([0.0, 0.0], 0, 0.49, 1, true));
    assert!(hit_due([0.0, 0.0], 0, 0.5, 1, true));
    assert_eq!(
        [-0.1, 0.0, 0.3, 1.2].map(first_hit_at),
        [0.5, 0.5, 0.3, 1.2]
    );
    assert!(hits_twice(0.0, 8) && hits_twice(0.4, 1) && !hits_twice(0.0, 1));
}

#[test]
fn a_creature_not_of_the_heroes_class_lands_one_hit_a_swing() {
    // Its first at its first fraction (seen: an Amazon 316 at the first tick past 0.2389,
    // #3686), and no second, whatever its clip's second fraction or its two weapons.
    assert!(!hit_due([0.238_929, 0.449_757], 0, 0.21, 0, false));
    assert!(hit_due([0.238_929, 0.449_757], 0, 0.24, 0, false));
    assert!(!hit_due([0.238_929, 0.449_757], 1, 1.0, 0, false));
    assert!(!hit_due([0.4, 0.0], 1, 1.0, 8, false));
    assert!(hit_due([0.0, 0.0], 0, 0.5, 8, false));
}

#[test]
fn the_second_to_fourth_of_the_heros_hostiles_take_their_places_about_it() {
    let hero = at(1000.0, 1000.0);
    let first = at(880.0, 1000.0);
    let near = at(900.0, 1060.0);
    // Along the world's +x, −y and +y, 115 from the hero; the first and the fifth have none,
    // nor one 115 or more from the first.
    assert_eq!(
        place(near, hero, (1, first), 130.0),
        Some(at(1115.0, 1000.0))
    );
    assert_eq!(
        place(near, hero, (2, first), 130.0),
        Some(at(1000.0, 885.0))
    );
    assert_eq!(
        place(near, hero, (3, first), 130.0),
        Some(at(1000.0, 1115.0))
    );
    assert_eq!(place(near, hero, (0, first), 130.0), None);
    assert_eq!(place(near, hero, (4, first), 130.0), None);
    assert_eq!(place(at(880.0, 1115.0), hero, (1, first), 130.0), None);
    // The second, in the band, its place farther than 145 from it: it walks there for a
    // tick, stopping within 40, at a run in one case of two.
    let mut rng = Rng::of(51, 39, 4);
    let here = at(-100.0, 60.0);
    let first = at(-120.0, 0.0);
    let mut runs = 0;
    for _ in 0..200 {
        let mut second = goblin();
        match second.pursue(&listed(here, 1, first), || true, &mut rng) {
            Some(Pursues::TakesPlace {
                to,
                runs: run,
                within,
            }) => {
                assert_eq!((to, within), (at(115.0, 0.0), 40.0));
                runs += usize::from(run);
            }
            other => panic!("{other:?}"),
        }
        // Then, walking there, it is steered by the hero alone: in the band it strikes.
        let walking = Pursuit {
            walk: Some(Walking {
                target: at(115.0, 0.0),
                next: at(115.0, 0.0),
                comes_on: false,
                runs: false,
            }),
            ..listed(here, 1, first)
        };
        assert!(matches!(
            second.pursue(&walking, || true, &mut rng),
            Some(Pursues::Strikes(Some(_)))
        ));
    }
    assert!((70..130).contains(&runs), "{runs}");
    // Beyond the band it comes on at its place's gait, nearer it steps back.
    let mut second = goblin();
    let far = at(-140.0, 60.0);
    let Some(Pursues::TakesPlace { runs, .. }) =
        second.pursue(&listed(far, 1, first), || true, &mut rng)
    else {
        panic!("takes its place");
    };
    assert_eq!(
        second.pursue(&listed(far, 1, first), || true, &mut rng),
        Some(Pursues::ComesOn {
            runs,
            within: 130.0
        })
    );
    let close = at(-60.0, 60.0);
    assert!(matches!(
        second.pursue(&listed(close, 1, first), || true, &mut rng),
        Some(Pursues::TakesPlace { .. })
    ));
    assert!(matches!(
        second.pursue(&listed(close, 1, first), || true, &mut rng),
        Some(Pursues::StepsBack(_))
    ));
    // One of class 5 walks; one whose place lies within 145 of it fights as the others.
    let mut undead = goblin();
    undead.class = 5;
    for _ in 0..50 {
        assert!(matches!(
            undead.pursue(&listed(here, 1, first), || true, &mut rng),
            Some(Pursues::TakesPlace { runs: false, .. })
        ));
        undead.placing = None;
    }
    let by_its_place = at(100.0, 60.0);
    let mut third = goblin();
    assert!(matches!(
        third.pursue(&listed(by_its_place, 1, at(30.0, 100.0)), || true, &mut rng),
        Some(Pursues::Strikes(Some(_)))
    ));
    // The first itself fights as the others.
    let mut nearest = goblin();
    assert!(matches!(
        nearest.pursue(&listed(first, 0, first), || true, &mut rng),
        Some(Pursues::Strikes(Some(_)))
    ));
}

#[test]
fn a_marked_creatures_strike_chains_in_one_case_of_four() {
    use crate::spawning::Script;
    let marked = |creature| casts::mark(creature) != 0;
    assert!(marked(76) && marked(118) && marked(34) && marked(573) && marked(701));
    assert!(!marked(77) && !marked(572) && !marked(1) && !marked(36));
    // A goblin warrior chains on a roll of 0 of 0..4, acting at once, else stands for the tick of
    // its strike's end and that of its decision in sub-state 6, and acts at the one after (#4308).
    let mut rng = Rng::of(51, 39, 7);
    let mut warrior = goblin();
    warrior.active = true;
    warrior.mid_strike_4 = true;
    assert!(warrior.ends_strike(true, &mut Script::new(vec![0])));
    assert!(warrior.active && warrior.mid_strike_4);
    assert_eq!(warrior.takes_up(), TakeUp::Acts);
    for roll in 1..4 {
        warrior.active = true;
        warrior.mid_strike_4 = true;
        assert!(!warrior.ends_strike(true, &mut Script::new(vec![roll])));
        assert!(!warrior.active && !warrior.mid_strike_4);
        assert!(warrior.sixth && !warrior.deciding);
        assert_eq!(
            [(); 3].map(|()| warrior.takes_up()),
            [TakeUp::Waits, TakeUp::Decides, TakeUp::Acts]
        );
    }
    // #6156 (`0x4DB8A0`): without a straight way, neither marked nor unmarked NPCs chain, taking
    // the 2-tick pause in sub-state 0 (`deciding`, not `sixth`) without consuming `rng`.
    let mut blocked_marked = goblin();
    blocked_marked.active = true;
    blocked_marked.mid_strike_4 = true;
    assert!(!blocked_marked.ends_strike(false, &mut Script::new(vec![0])));
    assert!(!blocked_marked.active && !blocked_marked.mid_strike_4);
    assert!(!blocked_marked.sixth && blocked_marked.deciding);
    assert_eq!(
        [(); 3].map(|()| blocked_marked.takes_up()),
        [TakeUp::Waits, TakeUp::Decides, TakeUp::Acts]
    );
    let mut blocked_unmarked = goblin();
    blocked_unmarked.creature = 77;
    blocked_unmarked.active = true;
    assert!(!blocked_unmarked.ends_strike(false, &mut Script::new(vec![1])));
    assert!(!blocked_unmarked.active && !blocked_unmarked.sixth && blocked_unmarked.deciding);
    let band = listed(at(-120.0, 0.0), 0, at(-120.0, 0.0));
    assert!(matches!(
        warrior.pursue(&band, || true, &mut rng),
        Some(Pursues::Strikes(Some(_)))
    ));
    // Out of its fight as its strike ends, it clears `active` and waits for nothing.
    let mut done = goblin();
    done.fighting = false;
    done.active = true;
    assert!(!done.ends_strike(true, &mut Script::new(vec![1])));
    assert!(!done.active);
    assert_eq!(done.takes_up(), TakeUp::Acts);
    // An unmarked NPC chains in four cases of five (`rand() % 5 != 0`, #5910); on 0 it stops in
    // sub-state 0 (`deciding`, not `sixth`) and clears `active`.
    let mut unmarked = goblin();
    unmarked.creature = 77;
    for roll in 1..5 {
        unmarked.active = true;
        assert!(unmarked.ends_strike(true, &mut Script::new(vec![roll])));
        assert!(unmarked.active);
        assert_eq!(unmarked.takes_up(), TakeUp::Acts);
    }
    unmarked.active = true;
    assert!(!unmarked.ends_strike(true, &mut Script::new(vec![0])));
    assert!(!unmarked.active && !unmarked.sixth && unmarked.deciding);
    assert_eq!(
        [(); 3].map(|()| unmarked.takes_up()),
        [TakeUp::Waits, TakeUp::Decides, TakeUp::Acts]
    );
    // One of class 1 never chains (marked or unmarked) and enters sub-state 6.
    for creature in [76, 77] {
        let mut human = goblin();
        human.creature = creature;
        human.class = 1;
        human.active = true;
        assert!(!human.ends_strike(true, &mut Script::new(vec![0])));
        assert!(!human.active && human.sixth && !human.deciding);
        assert_eq!(human.takes_up(), TakeUp::Waits);
    }
    // Its own mark, not its type's: a goblin raised by the awakening 1034, its mark cleared,
    // chains in four cases of five and stops in sub-state 0 on 0 (docs/re/fight.md, "The strike's
    // end and its chain", #5910).
    let mut raised = goblin();
    raised.raised();
    assert!((1..5).all(|roll| raised.ends_strike(true, &mut Script::new(vec![roll]))));
    assert!(!raised.ends_strike(true, &mut Script::new(vec![0])));
    assert!(!raised.sixth && raised.deciding);
}

#[test]
fn a_melee_creature_decides_at_the_tick_after_its_walk_of_the_sub_state_6_ends_and_acts_after() {
    // Seen (#4300): a goblin whose walk in the sub-state 6 ended decided at the next update and
    // walked at the one after (docs/re/fight.md, "The decision's tick", #4361).
    let mut rng = Rng::of(51, 39, 7);
    let mut walker = goblin();
    let band = listed(at(-120.0, 0.0), 0, at(-120.0, 0.0));
    let walking = |comes_on| Pursuit {
        walk: Some(Walking {
            target: at(-300.0, 0.0),
            next: at(-300.0, 0.0),
            comes_on,
            runs: false,
        }),
        ..band
    };
    // Its walk goes on at the tick t: it decides nothing.
    walker.walk_goes_on(true);
    assert_eq!(walker.takes_up(), TakeUp::Acts);
    assert_eq!(walker.pursue(&walking(false), || true, &mut rng), None);
    // Ended by t + 1, it stands at t + 1, its decision's tick, and strikes at t + 2.
    walker.walk_goes_on(false);
    assert_eq!(walker.takes_up(), TakeUp::Decides);
    walker.walk_goes_on(false);
    assert_eq!(walker.takes_up(), TakeUp::Acts);
    assert!(matches!(
        walker.pursue(&band, || true, &mut rng),
        Some(Pursues::Strikes(Some(_)))
    ));
    // Once only: at the tick after, it acts again.
    walker.walk_goes_on(false);
    assert_eq!(walker.takes_up(), TakeUp::Acts);
    // A walk that goes on through the tick waits for its end.
    assert_eq!(walker.pursue(&walking(false), || true, &mut rng), None);
    walker.walk_goes_on(true);
    assert_eq!(walker.takes_up(), TakeUp::Acts);
    // A come-on's end leaves it in the sub-state 2: it acts at once.
    let mut coming = goblin();
    let far = Pursuit {
        walk: Some(Walking {
            target: at(-10.0, 0.0),
            next: at(-10.0, 0.0),
            comes_on: true,
            runs: false,
        }),
        ..listed(at(-400.0, 0.0), 0, at(-400.0, 0.0))
    };
    assert_eq!(coming.pursue(&far, || true, &mut rng), None);
    coming.walk_goes_on(false);
    assert_eq!(coming.takes_up(), TakeUp::Acts);
    // At range, or out of its fight, it waits for nothing.
    let mut archer = goblin();
    assert_eq!(archer.pursue(&walking(false), || true, &mut rng), None);
    archer.ranged = true;
    archer.walk_goes_on(false);
    assert_eq!(archer.takes_up(), TakeUp::Acts);
    let mut done = goblin();
    assert_eq!(done.pursue(&walking(false), || true, &mut rng), None);
    done.loses_foe();
    done.walk_goes_on(false);
    assert_eq!(done.takes_up(), TakeUp::Acts);
}

#[test]
fn an_archer_sent_to_its_fight_in_its_walks_end_sets_its_chain_back_and_decides_a_tick_later() {
    // docs/re/fight.md, "The shots' chain", "The walk's end" (`0x4DC5B5`, #4921): an archer
    // raised in mid-shot, walking at its last update.
    let raised = || {
        let mut bandit = archer();
        bandit.group = Some(1);
        assert!(bandit.called_mid_shot(1));
        bandit.begins_update(true);
        bandit
    };
    let tick = |mind: &mut Mind, walking: bool| {
        mind.begins_update(walking);
        mind.walk_goes_on(walking);
        mind.takes_up()
    };
    let raised_chain = |mind: &Mind| (mind.chain() - 1.1).abs() < 1e-5;
    // Its walk ended since its last update, and its group's alarm sends it in this tick before
    // its update: it decides in the walk's end, its chain back to 1, and waits a tick more.
    let mut sent = raised();
    assert!(raised_chain(&sent));
    sent.enters(Entry::Sent, true);
    assert_eq!(tick(&mut sent, false), TakeUp::Waits);
    assert_eq!(sent.chain(), 1.0);
    assert_eq!(tick(&mut sent, false), TakeUp::Acts);
    // Its idle take-up at the tick its idle step ends: its decision at the next tick, in the
    // walk's end, so a tick later.
    let mut own = raised();
    own.enters(Entry::Own, true);
    assert_eq!(tick(&mut own, true), TakeUp::Waits);
    assert!(raised_chain(&own));
    assert_eq!(tick(&mut own, false), TakeUp::Waits);
    assert_eq!(own.chain(), 1.0);
    assert_eq!(tick(&mut own, false), TakeUp::Acts);
    // Its walk ended at an update before, or going on: it decides as any archer, its chain
    // raised still.
    let mut later = raised();
    later.begins_update(false);
    later.enters(Entry::Sent, true);
    assert_eq!(tick(&mut later, false), TakeUp::Acts);
    assert!(raised_chain(&later));
    let mut walking = raised();
    walking.enters(Entry::Sent, true);
    assert_eq!(tick(&mut walking, true), TakeUp::Acts);
    assert!(raised_chain(&walking));
    // In its fight, past its entry's first decision, a walk's end changes nothing.
    let mut fighting = raised();
    assert_eq!(tick(&mut fighting, false), TakeUp::Acts);
    assert!(raised_chain(&fighting));
    // Nor in melee, whose decision waits as before.
    let mut melee = raised();
    melee.ranged = false;
    melee.enters(Entry::Sent, true);
    assert_eq!(tick(&mut melee, false), TakeUp::Decides);
    assert_eq!(tick(&mut melee, false), TakeUp::Acts);
    assert!(raised_chain(&melee));
}

#[test]
fn a_wounded_creature_flees_along_the_line_or_about_itself_on_its_targets_place() {
    // `0x4E115F`–`0x4E126E` (#4422): 5 from the hero, its flight's roll 0, it flees to a point
    // `R(0, 800) − 400` off its place along each axis; 10 from it, 700 beyond along the line.
    let wounded = |here: Spot| Pursuit {
        health: Some((10, 72)),
        ..listed(here, 0, here)
    };
    let mut rolls = crate::spawning::Script::new(vec![0, 100, 700]);
    assert_eq!(
        goblin().pursue(&wounded(at(5.0, 0.0)), || true, &mut rolls),
        Some(Pursues::Flees(at(-295.0, 300.0)))
    );
    let mut rolls = crate::spawning::Script::new(vec![0]);
    assert_eq!(
        goblin().pursue(&wounded(at(10.0, 0.0)), || true, &mut rolls),
        Some(Pursues::Flees(at(710.0, 0.0)))
    );
}

#[test]
fn a_melee_creature_decides_a_tick_later_after_its_flight_ends() {
    // The original's flight ends in the sub-state 3, which writes the sub-state 0 at the update
    // after the walk's end; its melee decides at the next (docs/re/fight.md, "The decision's
    // tick", #4361).
    let mut fleer = goblin();
    let wounded = Pursuit {
        health: Some((10, 72)),
        listed: None,
        ..listed(at(-150.0, 0.0), 0, at(-150.0, 0.0))
    };
    let mut rolls = crate::spawning::Script::new(vec![0; 4]);
    let Some(Pursues::Flees(to)) = fleer.pursue(&wounded, || true, &mut rolls) else {
        panic!("a wounded goblin flees");
    };
    // Its flight goes on: it decides nothing.
    let fleeing = Pursuit {
        walk: Some(Walking {
            target: to,
            next: to,
            comes_on: false,
            runs: true,
        }),
        ..wounded
    };
    fleer.walk_goes_on(true);
    assert_eq!(fleer.takes_up(), TakeUp::Acts);
    let mut rng = Rng::of(51, 39, 7);
    assert_eq!(fleer.pursue(&fleeing, || true, &mut rng), None);
    // Ended by t + 1, it stands at t + 1 and t + 2, decides at t + 2 and acts at t + 3.
    fleer.walk_goes_on(false);
    assert_eq!(fleer.takes_up(), TakeUp::Waits);
    fleer.walk_goes_on(false);
    assert_eq!(fleer.takes_up(), TakeUp::Decides);
    fleer.walk_goes_on(false);
    assert_eq!(fleer.takes_up(), TakeUp::Acts);
    // A walk of its sub-state 6 after it is decided a tick after its end again.
    assert_eq!(fleer.pursue(&fleeing, || true, &mut rng), None);
    fleer.walk_goes_on(false);
    assert_eq!(fleer.takes_up(), TakeUp::Decides);
    // Out of its fight it forgets its flight.
    let mut gone = goblin();
    let mut rolls = crate::spawning::Script::new(vec![0; 4]);
    assert!(matches!(
        gone.pursue(&wounded, || true, &mut rolls),
        Some(Pursues::Flees(_))
    ));
    gone.loses_foe();
    assert!(!gone.in_flight);
}

#[test]
fn a_creature_goes_for_the_nearest_closed_door_that_a_hero_turned() {
    let door = |door, x, layer, open, barred, marked| DoorSeen {
        door,
        at: at(x, 0.0),
        layer,
        open,
        barred,
        marked,
    };
    let doors = [
        door("open", 50.0, 0, true, false, true),
        door("unmarked", 60.0, 0, false, false, false),
        door("barred", 70.0, 0, false, true, true),
        door("upstairs", 80.0, 2, false, false, true),
        door("far", 900.0, 1, false, false, true),
        door("farther", -1000.0, 0, false, false, true),
    ];
    assert_eq!(door_in_the_way(Spot::default(), 0, doors), Some("far"));
    assert_eq!(door_in_the_way(Spot::default(), 2, doors), Some("upstairs"));
    assert_eq!(door_in_the_way(Spot::default(), 3, doors), None);
    assert_eq!(door_in_the_way::<&str>(Spot::default(), 0, []), None);
    // The ground and the first floor meet either way, no other two.
    assert!(meets(0, 1) && meets(1, 0) && meets(2, 2) && !meets(0, 2) && !meets(2, 1));
    // It opens a door within 300 on a layer that meets the door's.
    assert!(opens(at(0.0, 0.0), 0, at(300.0, 0.0), 1));
    // The distance rounded to the nearest: below 300.5 (#4424).
    assert!(opens(at(0.0, 0.0), 0, at(300.4, 0.0), 0));
    assert!(!opens(at(0.0, 0.0), 0, at(300.6, 0.0), 0));
    assert!(!opens(at(0.0, 0.0), 0, at(250.0, 200.0), 0));
    // The distance between the two, away from the origin.
    assert!(opens(at(1000.0, 0.0), 0, at(1200.0, 0.0), 0));
    assert!(!opens(at(0.0, 0.0), 2, at(10.0, 0.0), 1));
}

#[test]
fn a_melee_creature_without_a_line_to_the_hero_comes_on_along_a_way_or_gives_up() {
    let hero = at(500.0, 0.0);
    // One search, of a way to the hero's own place: along one it comes on.
    let mut coming = goblin();
    (coming.comes, coming.mirrors) = (3, 2);
    let mut tries = Vec::new();
    let blocked = coming.blocked(hero, true, |to| {
        tries.push(to);
        true
    });
    assert_eq!(blocked, Blocked::ComesOn);
    assert!(coming.fighting && tries == [hero]);
    // Standing, the way found takes the sub-state 0, which clears the step's counters
    // (`0x4E4921`); moving, they stay.
    assert_eq!((coming.comes, coming.mirrors), (0, 0));
    let mut moving = goblin();
    (moving.comes, moving.mirrors) = (3, 2);
    assert_eq!(moving.blocked(hero, false, |_| true), Blocked::ComesOn);
    assert_eq!((moving.comes, moving.mirrors), (3, 2));
    // No way to its own place, a cell beside it reached or not: it leaves the fight, a goblin
    // that goes for doors too, and seeks none.
    let mut stuck = goblin();
    assert!(stuck.seeks_doors());
    assert_eq!(stuck.blocked(hero, true, |to| to != hero), Blocked::GivesUp);
    assert!(!stuck.fighting && !stuck.to_door());
}

#[test]
fn a_creature_going_for_its_door_thinks_nothing_and_looks_for_the_hero_at_the_door() {
    let mut rng = Rng::of(50, 40, 7);
    let hero = at(500.0, 0.0);
    let senses = |seen| Senses {
        hero_size: SIZE,
        dt: 0.01,
        seen,
        here: Spot::default(),
        hero,
        hero_moves: false,
        hero_held: false,
        looked_held: false,
        hero_idle: true,
        takes_on: true,
        walking: false,
        striking: false,
        hero_down: false,
        sliding: false,
        flight: false,
        foes: &[],
        listed: &[],
        own: 0.0,
        ranked: false,
        fellow_fights: false,
        followed: false,
        settled: Settled::default(),
    };
    // Idle by the hero without a straight line, it goes for the door in its way.
    let mut opener = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (76, 8));
    let thought = opener.think(&senses(false), |_| false, || true, |_| true, &mut rng);
    assert!(thought.door && opener.to_door());
    // Going for its door it thinks nothing and hears no alarm, and at the door it looks for
    // the hero again at once.
    opener.group = Some(9);
    opener.hears_alarm(9, false);
    assert!(!opener.fighting);
    let thought = opener.think(&senses(true), |_| true, || true, |_| true, &mut rng);
    assert_eq!(thought, Thought::default());
    opener.left_door();
    assert!(!opener.to_door() && opener.awake);
}

#[test]
fn a_rider_got_off_for_a_door_thinks_again_at_its_next_decision() {
    let mut rng = Rng::of(50, 40, 7);
    let senses = Senses {
        hero_size: SIZE,
        dt: 0.01,
        seen: false,
        here: Spot::default(),
        hero: at(500.0, 0.0),
        hero_moves: false,
        hero_held: false,
        looked_held: false,
        hero_idle: true,
        takes_on: true,
        walking: false,
        striking: false,
        hero_down: false,
        sliding: false,
        flight: false,
        foes: &[],
        listed: &[],
        own: 0.0,
        ranked: false,
        fellow_fights: false,
        followed: false,
        settled: Settled::default(),
    };
    let mut rider = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (76, 8));
    assert!(
        rider
            .think(&senses, |_| false, || true, |_| true, &mut rng)
            .door
    );
    rider.gets_off_for_door();
    assert!(!rider.to_door() && !rider.awake);
    // Woken for its next decision, it thinks again, and the door in its way takes it on foot.
    rider.awake = true;
    let thought = rider.think(&senses, |_| false, || true, |_| true, &mut rng);
    assert!(thought.door && rider.to_door());
}

#[test]
fn the_hero_with_a_bow_shoots_where_it_stands_within_its_band() {
    // As the original's Wood Elf shot at once from 107 and from 537.
    assert!(!hero_comes_on_to_shoot(false, 107.0, false));
    assert!(!hero_comes_on_to_shoot(false, 537.0, false));
    // From farther it comes on, until within 450; at once it shoots where it stands.
    assert!(hero_comes_on_to_shoot(false, 966.0, false));
    assert!(hero_comes_on_to_shoot(false, 600.0, true));
    assert!(!hero_comes_on_to_shoot(false, 440.0, true));
    assert!(!hero_comes_on_to_shoot(true, 966.0, false));
}

#[test]
fn a_timer_fires_after_its_period_less_its_jitter_counts_for_all_and_wakes_the_timed() {
    let mut rng = Rng::of(50, 40, 8);
    // A hostile creature woken by `CreateNPC` (the period 2.5 s), its clock at 0: run 2.55 s,
    // its timer fires, wakes it and keeps 0.05 s less the jitter `0.1·r − 1.5`.
    let mut timed = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (76, 8));
    timed.clock = 0.0;
    timed.awake = false;
    let mut same = rng.clone();
    let jitter = f32::from(u16::try_from(same.below(31)).unwrap_or(0)) * 0.1;
    assert!(jitter > 0.0 && (jitter - JITTER).abs() > 0.05, "{jitter}");
    timed.run_timer(2.55, (false, false), &mut rng);
    assert!(timed.awake);
    assert!(
        (timed.clock - (0.05 - (jitter - JITTER))).abs() < 1e-4,
        "{}",
        timed.clock
    );
    // Not yet at its period, it sleeps on.
    let mut early = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (76, 8));
    early.clock = 0.0;
    early.awake = false;
    early.run_timer(2.4, (false, false), &mut rng);
    assert!(!early.awake);
    // A creature of none of the timed flags counts its time too, but its firing wakes it not and
    // keeps no jitter; held, its hold ends by it, and it stays dormant (`0x53947B`–`0x53954A`).
    let made = |flags| {
        let mut mind = Mind::new(
            Spot::default(),
            flags,
            (false, false),
            None,
            SPEEDS,
            (76, 8),
        );
        mind.clock = 0.0;
        mind.awake = false;
        mind
    };
    let mut untimed = made(0x20);
    untimed.run_timer(PERIOD - 0.1, (false, false), &mut rng);
    assert!(!untimed.awake && (untimed.clock - (PERIOD - 0.1)).abs() < 1e-4);
    untimed.run_timer(0.2, (false, false), &mut rng);
    assert!(
        !untimed.awake && (untimed.clock - 0.1).abs() < 1e-4,
        "{}",
        untimed.clock
    );
    untimed.stunned(3.0);
    untimed.run_timer(2.9, (false, false), &mut rng);
    assert!(untimed.held());
    untimed.run_timer(0.2, (false, false), &mut rng);
    assert!(!untimed.held() && !untimed.awake);
    // One of the flags' bit 0 its hold's end wakes.
    let mut timed = made(0x1);
    timed.stunned(3.0);
    timed.run_timer(3.1, (false, false), &mut rng);
    assert!(!timed.held() && timed.awake);
}

#[test]
fn a_timers_firing_jitters_and_wakes_only_a_dormant_creature() {
    // `0x53949A`, `0x5394EE` (#4560): a firing that finds the creature awake, or fighting not
    // after its shot, wakes nothing and keeps what is above its period, its next a period later.
    let made = || {
        let mut mind = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (76, 8));
        mind.clock = 0.0;
        mind.awake = false;
        mind
    };
    let jitter = |rng: &Rng| {
        let mut same = rng.clone();
        f32::from(u16::try_from(same.below(31)).unwrap_or(0)) * 0.1
    };
    let mut rng = Rng::of(50, 40, 8);
    let drawn = jitter(&rng);
    assert!((drawn - JITTER).abs() > 0.05, "{drawn}");
    // Dormant, and dormant after its shot: woken, the jitter taken off.
    let mut after_shot = made();
    after_shot.fighting = true;
    after_shot.shot = true;
    for mut dormant in [made(), after_shot] {
        let drawn = jitter(&rng);
        dormant.run_timer(2.55, (false, false), &mut rng);
        assert!(dormant.awake);
        let kept = 0.05 - (drawn - JITTER);
        assert!((dormant.clock - kept).abs() < 1e-4, "{}", dormant.clock);
    }
    // Awake already, fighting, going for a door or taking its behaviour: no wake, no jitter, and
    // no number drawn.
    let mut awake = made();
    awake.awake = true;
    let mut fighting = made();
    fighting.fighting = true;
    let mut to_door = made();
    to_door.to_door = true;
    let mut active = made();
    active.active = true;
    for (index, mut mind) in [awake, fighting, to_door, active].into_iter().enumerate() {
        let before = rng.clone();
        mind.run_timer(2.55, (false, false), &mut rng);
        assert_eq!(mind.awake, index == 0, "{index}");
        assert!((mind.clock - 0.05).abs() < 1e-5, "{index}: {}", mind.clock);
        assert_eq!(rng, before, "{index}");
        // Its next firing a period later.
        mind.run_timer(2.4, (false, false), &mut rng);
        assert!((mind.clock - 2.45).abs() < 1e-5, "{index}: {}", mind.clock);
        mind.run_timer(0.1, (false, false), &mut rng);
        assert!((mind.clock - 0.05).abs() < 1e-4, "{index}: {}", mind.clock);
    }
    // A held one, out of its fight, is let go and woken.
    let mut held = made();
    held.fighting = true;
    held.stunned(1.0);
    held.run_timer(10.0, (false, false), &mut rng);
    assert!(!held.held() && held.awake);
    // Held while it slides, woken: it thinks nothing, its wake kept for its hold's end.
    let mut slides = made();
    slides.stunned(1.0);
    slides.think(
        &Senses {
            sliding: true,
            ..sensing(600.0, 10.0, (true, false, false))
        },
        |_| true,
        || false,
        |_| true,
        &mut rng,
    );
    assert!(slides.held() && slides.awake);
}

#[test]
fn a_wake_by_a_call_starts_the_timers_period_again() {
    // `sdk_WAKE` (`0x59F5AC`–`0x59F5CF`, #4561): the creature woken, its timer's count at its
    // period, so that its next firing wakes nothing and starts the period again.
    let mut rng = Rng::of(50, 40, 8);
    // `CreateNPC`'s wake: the count at its period of 2.5 s, its first firing a tick on.
    let mut created = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (76, 8));
    assert!(created.awake && created.clock == PERIOD_HOSTILE);
    let before = rng.clone();
    created.run_timer(0.1, (false, false), &mut rng);
    assert!(
        (created.clock - 0.1).abs() < 1e-5 && rng == before,
        "{}",
        created.clock
    );
    // The hero's look: its wake in the same tick as the firing, which draws nothing; the timer
    // fires next a period on.
    let mut looked = Mind::new(Spot::default(), 0x1, (false, false), None, SPEEDS, (76, 8));
    looked.clock = 4.0;
    looked.think(
        &sensing(600.0, 0.1, (true, false, false)),
        |_| true,
        || false,
        |_| true,
        &mut rng,
    );
    assert!((looked.clock - 0.1).abs() < 1e-5, "{}", looked.clock);
    assert!(!looked.awake);
    // A look that finds it fighting leaves its timer alone.
    let mut fighting = Mind::new(Spot::default(), 0x1, (false, false), None, SPEEDS, (76, 8));
    fighting.fighting = true;
    fighting.clock = 4.0;
    fighting.think(
        &sensing(600.0, 0.1, (true, false, false)),
        |_| true,
        || false,
        |_| true,
        &mut rng,
    );
    assert!((fighting.clock - 4.1).abs() < 1e-5, "{}", fighting.clock);
    // Its group's alarm: an idle member's count at its period; a wake pending keeps its count.
    let mut member = Mind::new(
        Spot::default(),
        0x1,
        (false, false),
        Some(7),
        SPEEDS,
        (76, 8),
    );
    member.clock = 1.0;
    assert!(member.wakes(7, false) && member.awake && member.clock == PERIOD);
    member.clock = 1.0;
    assert!(member.wakes(7, false) && member.clock == 1.0);
}

#[test]
fn no_hold_lasts_past_its_bounds_and_a_throws_flight_counts_no_time() {
    let mut rng = Rng::of(50, 40, 8);
    let held = |seconds| {
        let mut mind = Mind::new(
            Spot::default(),
            0x4000,
            (false, false),
            None,
            SPEEDS,
            (76, 8),
        );
        mind.stunned(seconds);
        mind
    };
    // Held for 400 s, its count set back to −395: put to 0 at its next update, it is let go
    // a period later (`0x537F45`).
    let mut long = held(400.0);
    long.run_timer(0.1, (false, false), &mut rng);
    assert!(
        long.held() && (long.clock - 0.1).abs() < 1e-5,
        "{}",
        long.clock
    );
    long.run_timer(PERIOD, (false, false), &mut rng);
    assert!(!long.held());
    // Held for 100 s, within the bounds, it stays held past a period.
    let mut kept = held(100.0);
    kept.run_timer(10.0, (false, false), &mut rng);
    assert!(kept.held());
    // A period above 150 is put to 5 s (`0x537F5E`).
    let mut slow = held(3.0);
    slow.period = 200.0;
    slow.clock = 0.0;
    slow.run_timer(0.1, (false, false), &mut rng);
    assert_eq!(slow.period, PERIOD);
    // A count of −150 and a period of 150 are within them.
    let mut edge = held(3.0);
    edge.clock = COUNT_LEAST;
    edge.period = PERIOD_MOST;
    edge.run_timer(0.5, (false, false), &mut rng);
    assert!(
        (edge.clock - (COUNT_LEAST + 0.5)).abs() < 1e-4,
        "{}",
        edge.clock
    );
    assert_eq!(edge.period, PERIOD_MOST);
    // In a throw's flight its count stands, and its firing is tested still.
    let mut thrown = held(3.0);
    let count = thrown.clock;
    thrown.run_timer(2.9, (false, true), &mut rng);
    assert!(thrown.held() && thrown.clock == count);
    thrown.clock = thrown.period + 0.1;
    thrown.run_timer(0.1, (false, true), &mut rng);
    assert!(!thrown.held());
}

#[test]
fn a_creature_that_takes_its_target_up_stands_two_ticks_in_melee_and_one_at_range() {
    let senses = Senses {
        hero_size: SIZE,
        dt: 0.1,
        seen: true,
        here: Spot::default(),
        hero: at(100.0, 0.0),
        hero_moves: false,
        hero_held: false,
        looked_held: false,
        hero_idle: true,
        takes_on: true,
        walking: false,
        striking: false,
        hero_down: false,
        sliding: false,
        flight: false,
        foes: &[],
        listed: &[],
        own: 0.0,
        ranked: false,
        fellow_fights: false,
        followed: false,
        settled: Settled::default(),
    };
    for (ranged, ticks) in [(false, 2), (true, 1)] {
        let mut rng = Rng::of(50, 40, 8);
        let mut goblin = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (76, 8));
        goblin.ranged = ranged;
        // Not yet taken up, it does not stand.
        assert_eq!(goblin.takes_up(), TakeUp::Acts);
        let thought = goblin.think(&senses, |_| true, || false, |_| true, &mut rng);
        assert!(thought.attacks && goblin.fighting);
        for tick in 1..=ticks {
            let decides = tick == ticks && !ranged;
            let stands = if decides {
                TakeUp::Decides
            } else {
                TakeUp::Waits
            };
            assert_eq!(goblin.takes_up(), stands);
        }
        assert_eq!(goblin.takes_up(), TakeUp::Acts);
        // Fighting, it takes nothing up again at its next thought.
        goblin.think(&senses, |_| true, || false, |_| true, &mut rng);
        assert_eq!(goblin.takes_up(), TakeUp::Acts);
    }
}

#[test]
fn each_way_into_a_fight_takes_the_original_ticks_to_its_first_act() {
    // To the first walk or strike, and to the first shot (docs/re/ai.md, "The ticks before a
    // fight acts", #4300).
    for (entry, melee, shot) in [
        (Entry::Own, 2, 1),
        (Entry::Turned, 3, 2),
        (Entry::Sent, 1, 0),
        (Entry::Between, 2, 1),
    ] {
        assert_eq!(entry_ticks(entry, false), melee, "{entry:?}");
        assert_eq!(entry_ticks(entry, true), shot, "{entry:?}");
    }
    let stands = |mind: &mut Mind| {
        std::iter::from_fn(|| Some(mind.takes_up()))
            .take_while(|&up| up != TakeUp::Acts)
            .collect::<Vec<_>>()
    };
    let mut goblin = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (76, 8));
    // Sent by an alarm before the tick's fight ran: it decides in that tick.
    goblin.enters(Entry::Sent, true);
    assert_eq!(stands(&mut goblin), [TakeUp::Decides]);
    // By a strike's tail after it ran: it acts at the next tick.
    goblin.enters(Entry::Sent, false);
    assert!(stands(&mut goblin).is_empty());
    // By an arrow after it ran: it decides at the next tick and acts at the one after.
    goblin.enters(Entry::Between, false);
    assert_eq!(stands(&mut goblin), [TakeUp::Decides]);
    // A guard's attack before it ran: its walk goes on through that tick.
    goblin.enters(Entry::Own, true);
    assert_eq!(stands(&mut goblin), [TakeUp::Waits, TakeUp::Decides]);
    // At range it shoots at its first update, after the arrow at the next tick.
    let mut archer = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (76, 8));
    archer.ranged = true;
    archer.enters(Entry::Between, false);
    assert!(stands(&mut archer).is_empty());
    archer.enters(Entry::Turned, true);
    assert_eq!(stands(&mut archer), [TakeUp::Waits, TakeUp::Waits]);
    // Leaving its fight it waits no more.
    goblin.enters(Entry::Turned, true);
    goblin.fighting = true;
    goblin.loses_foe();
    assert_eq!(goblin.takes_up(), TakeUp::Acts);
}

#[test]
fn a_held_hostile_beyond_the_looks_gate_takes_its_idle_action_and_stays_held() {
    // docs/re/ai.md, "Dormant and awake" and "A held creature": the look's wake skips a held
    // creature (`0x59F580`), but its idle action reaches one beyond the gate (`0x54EA30`), whose
    // step waits for the hold's end.
    let mut rng = Rng::of(50, 40, 8);
    let mut think = |mind: &mut Mind, senses: &Senses| {
        mind.think(senses, |_| true, || false, |_| true, &mut rng)
    };
    let mut goblin = Mind::new(Spot::default(), 0x1, (false, false), None, SPEEDS, (76, 8));
    goblin.knocked(0.0);
    let mut acts = 0;
    for _ in 0..60 {
        let thought = think(&mut goblin, &sensing(900.0, 0.0, (true, false, false)));
        assert!(!thought.attacks && goblin.held());
        acts += usize::from(thought.step.is_some() || thought.fidget.is_some());
    }
    assert!(acts > 0);
    // Unlooked at, or within the gate, it takes nothing, held on.
    for senses in [
        sensing(900.0, 0.0, (false, false, false)),
        sensing(300.0, 0.0, (true, false, false)),
    ] {
        let mut held = Mind::new(Spot::default(), 0x1, (false, false), None, SPEEDS, (76, 8));
        held.knocked(0.0);
        for _ in 0..60 {
            assert_eq!(think(&mut held, &senses), Thought::default(), "{senses:?}");
        }
        assert!(held.held());
    }
    // One held in its fight, by the bare-handed `Attacke`, takes none.
    let mut fighter = Mind::new(Spot::default(), 0x1, (false, false), None, SPEEDS, (76, 8));
    fighter.fighting = true;
    fighter.held_at_least(10.0);
    for _ in 0..60 {
        let thought = think(&mut fighter, &sensing(900.0, 0.0, (true, false, false)));
        assert!(thought.step.is_none() && thought.fidget.is_none() && fighter.held());
    }
}

#[test]
fn a_knocked_creature_is_held_until_its_timer_fires_with_its_slide_over() {
    let mut rng = Rng::of(50, 40, 8);
    let senses = |dt, sliding| Senses {
        hero_size: SIZE,
        dt,
        seen: true,
        here: Spot::default(),
        hero: at(100.0, 0.0),
        hero_moves: false,
        hero_held: false,
        looked_held: false,
        hero_idle: true,
        takes_on: true,
        walking: false,
        striking: false,
        hero_down: false,
        sliding,
        flight: false,
        foes: &[],
        listed: &[],
        own: 0.0,
        ranked: false,
        fellow_fights: false,
        followed: false,
        settled: Settled::default(),
    };
    // A creature of a script, woken as it is made, with the period 2.5 s.
    let mut goblin = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (76, 8));
    let thought = goblin.think(&senses(0.1, false), |_| true, || false, |_| true, &mut rng);
    assert!(thought.attacks && goblin.fighting);
    goblin.knocked(0.0);
    assert!(goblin.held() && !goblin.fighting);
    // Held, it thinks nothing for 3 s, the hero beside it.
    for _ in 0..29 {
        let thought = goblin.think(&senses(0.1, false), |_| true, || false, |_| true, &mut rng);
        assert_eq!(thought, Thought::default());
    }
    assert!(goblin.held());
    // Its timer fires: it goes, and takes the hero on again.
    let thought = goblin.think(&senses(0.11, false), |_| true, || false, |_| true, &mut rng);
    assert!(!goblin.held() && thought.attacks);
    // A firing while it slides holds it on.
    goblin.knocked(0.0);
    for _ in 0..31 {
        goblin.think(&senses(0.1, true), |_| true, || false, |_| true, &mut rng);
    }
    assert!(goblin.held());
    // The roar's hold of 3.35 s outlasts the event's 3.
    let mut roared = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (76, 8));
    roared.knocked(3.35);
    for _ in 0..33 {
        roared.think(&senses(0.1, false), |_| true, || false, |_| true, &mut rng);
    }
    assert!(roared.held());
    roared.think(&senses(0.1, false), |_| true, || false, |_| true, &mut rng);
    assert!(!roared.held());
    // A stunned creature is held without a slide, at least 2 s.
    let mut stunned = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (76, 8));
    stunned.stunned(0.5);
    for _ in 0..19 {
        stunned.think(&senses(0.1, false), |_| true, || false, |_| true, &mut rng);
    }
    assert!(stunned.held());
    stunned.think(&senses(0.11, false), |_| true, || false, |_| true, &mut rng);
    assert!(!stunned.held());
    // `held_for` holds for the exact seconds asked without clamping to 2 s (#5526).
    let mut exact = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (76, 8));
    exact.think(&senses(0.1, false), |_| true, || false, |_| true, &mut rng);
    assert!(exact.fighting);
    exact.to_door = true;
    exact.held_for(1.0);
    assert!(exact.held() && !exact.fighting && !exact.to_door);
    for _ in 0..9 {
        exact.think(&senses(0.1, false), |_| true, || false, |_| true, &mut rng);
    }
    assert!(exact.held());
    exact.think(&senses(0.11, false), |_| true, || false, |_| true, &mut rng);
    assert!(!exact.held());
    // The cannon's knock and the Vampiress's domination stop it: it leaves the fight, held by
    // nothing, and thinks at its next update.
    for stop in [Mind::knocked_unheld as fn(&mut Mind), Mind::stopped] {
        let mut shot = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (76, 8));
        shot.think(&senses(0.1, false), |_| true, || false, |_| true, &mut rng);
        assert!(shot.fighting);
        shot.to_door = true;
        stop(&mut shot);
        assert!(!shot.held() && !shot.fighting && !shot.to_door);
    }
    // The bare-handed Attacke holds it 3 s at least, its fight kept (#3429).
    let mut gripped = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (76, 8));
    gripped.think(&senses(0.1, false), |_| true, || false, |_| true, &mut rng);
    assert!(gripped.fighting);
    gripped.held_at_least(3.0);
    assert!(gripped.held() && gripped.fighting);
    for _ in 0..29 {
        gripped.think(&senses(0.1, false), |_| true, || false, |_| true, &mut rng);
    }
    assert!(gripped.held());
    gripped.think(&senses(0.11, false), |_| true, || false, |_| true, &mut rng);
    assert!(!gripped.held());
    // A timer due later than 3 s keeps its own.
    let mut later = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (76, 8));
    later.knocked(5.0);
    later.held_at_least(3.0);
    for _ in 0..45 {
        later.think(&senses(0.1, false), |_| true, || false, |_| true, &mut rng);
    }
    assert!(later.held());
    // The backbreaker's let-go brings a stun's 5 s back to 0.5 s (#3621).
    let mut thrown = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (76, 8));
    thrown.stunned(5.0);
    thrown.think(&senses(0.1, false), |_| true, || false, |_| true, &mut rng);
    thrown.let_go(0.5);
    for _ in 0..4 {
        thrown.think(&senses(0.1, false), |_| true, || false, |_| true, &mut rng);
    }
    assert!(thrown.held());
    thrown.think(&senses(0.11, false), |_| true, || false, |_| true, &mut rng);
    assert!(!thrown.held());
    // Its timer runs without its thought, as while a script's clip plays (#3628): a stun of
    // 5 s run 4.9 s so and thought once at 5.0 s lets it go, and it attacks in that tick.
    let mut clipped = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (76, 8));
    clipped.stunned(5.0);
    for _ in 0..49 {
        clipped.run_timer(0.1, (false, false), &mut rng);
    }
    assert!(clipped.held());
    let thought = clipped.think(&senses(0.11, false), |_| true, || false, |_| true, &mut rng);
    assert!(!clipped.held() && thought.attacks);
    // A hold due sooner than 0.5 s keeps its own.
    let mut sooner = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (76, 8));
    sooner.stunned(2.0);
    for _ in 0..18 {
        sooner.think(&senses(0.1, false), |_| true, || false, |_| true, &mut rng);
    }
    sooner.let_go(0.5);
    sooner.think(&senses(0.11, false), |_| true, || false, |_| true, &mut rng);
    assert!(sooner.held());
    sooner.think(&senses(0.11, false), |_| true, || false, |_| true, &mut rng);
    assert!(!sooner.held());
}

#[test]
fn an_idle_creature_without_a_straight_line_goes_for_the_door_in_its_way() {
    let mut rng = Rng::of(50, 40, 8);
    let senses = Senses {
        hero_size: SIZE,
        dt: 0.01,
        seen: false,
        here: Spot::default(),
        hero: at(500.0, 0.0),
        hero_moves: false,
        hero_held: false,
        looked_held: false,
        hero_idle: true,
        takes_on: true,
        walking: false,
        striking: false,
        hero_down: false,
        sliding: false,
        flight: false,
        foes: &[],
        listed: &[],
        own: 0.0,
        ranked: false,
        fellow_fights: false,
        followed: false,
        settled: Settled::default(),
    };
    // A creature of a script, awake as it is made, by the hero: with a straight line it
    // attacks; without, it goes for a door that is found, and is busy with it.
    let made = || Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (76, 8));
    let mut sees = made();
    let thought = sees.think(
        &senses,
        |_| true,
        || panic!("no door asked"),
        |_| true,
        &mut rng,
    );
    assert!(thought.attacks && !thought.door);
    let mut blind = made();
    let thought = blind.think(&senses, |_| false, || true, |_| true, &mut rng);
    assert!(thought.door && !thought.attacks && blind.to_door() && !blind.fighting);
    // Without a door it stays as it was; a beast seeks none.
    let mut doorless = made();
    let thought = doorless.think(&senses, |_| false, || false, |_| true, &mut rng);
    assert!(!thought.door && !thought.attacks && !doorless.to_door());
    let mut beast = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (75, 2));
    let thought = beast.think(
        &senses,
        |_| false,
        || panic!("no door asked"),
        |_| true,
        &mut rng,
    );
    assert!(!thought.door && !beast.to_door());
}

#[test]
fn a_hostile_creature_leaves_a_settlement_that_it_and_the_hero_stand_in_by_one_roll_of_six() {
    // docs/re/ai.md, "Dormant and awake" (`0x543125`–`0x543272`).
    struct Rolls(fn(u32) -> u32);
    impl crate::spawning::Dice for Rolls {
        fn below(&mut self, n: u32) -> u32 {
            (self.0)(n)
        }
    }
    // It at 1000,1000, the hero 300 off, taken on.
    fn senses(walking: bool, settled: Settled) -> Senses<'static> {
        Senses {
            hero_size: SIZE,
            dt: 0.01,
            seen: false,
            here: at(1000.0, 1000.0),
            hero: at(1300.0, 1000.0),
            hero_moves: false,
            hero_held: false,
            looked_held: false,
            hero_idle: true,
            takes_on: true,
            walking,
            striking: false,
            hero_down: false,
            sliding: false,
            flight: false,
            foes: &[],
            listed: &[],
            own: 0.0,
            ranked: false,
            fellow_fights: false,
            followed: false,
            settled,
        }
    }
    let think = |home: Spot, senses: &Senses, roll: fn(u32) -> u32| {
        let mut mind = Mind::new(home, 0x1, (false, true), None, SPEEDS, (GOBLIN, 8));
        mind.think(senses, |_| true, || false, |_| true, &mut Rolls(roll))
    };
    // The roll of six at 1, every other at 0.
    let one: fn(u32) -> u32 = |n| u32::from(n == 6);
    let zero: fn(u32) -> u32 = |_| 0;
    let (far, near) = (at(1300.0, 1000.0), at(1000.0, 1100.0));
    let settled = Settled {
        here: true,
        home: false,
        hero: true,
    };
    // Outside a settlement, or the hero outside it, or its home in one, it takes its target.
    for outside in [
        Settled::default(),
        Settled {
            hero: false,
            ..settled
        },
        Settled {
            home: true,
            ..settled
        },
    ] {
        let thought = think(far, &senses(false, outside), one);
        assert!(thought.attacks && thought.home.is_none() && !thought.stops);
    }
    // Both in it, its home none, the roll at 1: it walks home, walking or standing, and takes
    // no target.
    for walking in [false, true] {
        let thought = think(far, &senses(walking, settled), one);
        assert_eq!(thought.home, Some(far));
        assert!(!thought.attacks && !thought.stops);
    }
    // Beyond 200 along either axis it walks home; within 200 along both, 200 itself, it stops.
    let thought = think(at(1000.0, 1300.0), &senses(false, settled), one);
    assert_eq!(thought.home, Some(at(1000.0, 1300.0)));
    for home in [near, at(1200.0, 1000.0), at(1000.0, 800.0)] {
        let thought = think(home, &senses(false, settled), one);
        assert!(thought.stops && thought.home.is_none() && !thought.attacks);
    }
    // At another roll it takes its target.
    let thought = think(far, &senses(false, settled), zero);
    assert!(thought.attacks && thought.home.is_none() && !thought.stops);
    // `0x4D4DA0` holds a creature in a settlement by its side, its home none.
    assert!(in_settlement(8, (true, false)) && in_settlement(15, (true, false)));
    assert!(!in_settlement(8, (true, true)) && !in_settlement(8, (false, false)));
    assert!(!in_settlement(3, (true, false)) && !in_settlement(12, (true, false)));
}

#[test]
fn a_hostile_creature_of_neither_bit_0_nor_a_behaviour_stands_and_an_enter_ones_word_0_takes_bit_0()
{
    // docs/re/ai.md, "The awake part's gate" and "The rule of the word 0".
    let mut rng = Rng::of(1, 2, 3);
    let senses = sensing(300.0, 0.01, (false, false, false));
    let down = Senses {
        hero_down: true,
        ..sensing(300.0, 0.01, (false, false, false))
    };
    let mut think = |mind: &mut Mind, senses: &Senses| {
        mind.think(senses, |_| true, || false, |_| true, &mut rng)
    };
    // A script's goblin of the word 0, made by no `Enter`: woken, it takes no target, and its
    // word stays 0.
    let mut goblin = Mind::new(Spot::default(), 0, (false, true), None, SPEEDS, (GOBLIN, 2));
    goblin.first_update(2, (false, false, false));
    assert!(goblin.hostile());
    for _ in 0..3 {
        goblin.wake();
        let thought = think(&mut goblin, &senses);
        assert!(!thought.attacks && !goblin.fighting());
        assert_eq!(goblin.flags, 0);
    }
    // An `Enter` function's, its word fallen to 0 as a turn's end leaves it: bit 0 at its next
    // update, and then it takes the hero at a wake.
    let entered = || {
        let mut goblin = Mind::new(Spot::default(), 0, (true, false), None, SPEEDS, (GOBLIN, 2));
        goblin.first_update(2, (false, false, false));
        assert_eq!(goblin.flags, HOSTILE);
        goblin.flags = 0;
        goblin
    };
    let mut goblin = entered();
    goblin.wake();
    let thought = think(&mut goblin, &senses);
    assert!(!thought.attacks);
    assert_eq!(goblin.flags, HOSTILE);
    goblin.wake();
    assert!(think(&mut goblin, &senses).attacks);
    // The hero dead, it takes the townsfolk's flags; an animal of class 6 the loose farm
    // animals'.
    let mut goblin = entered();
    think(&mut goblin, &down);
    assert_eq!(goblin.flags, TOWNSFOLK);
    let mut boar = Mind::new(Spot::default(), 0, (true, false), None, SPEEDS, (543, 6));
    boar.first_update(6, (false, false, false));
    boar.flags = 0;
    think(&mut boar, &down);
    assert_eq!(boar.flags, FARM_LOOSE);
    // Turned or confused, of a dialogue, a trade or a hold, of the horses' class or the boat,
    // it takes nothing.
    for change in [
        |mind: &mut Mind| mind.turned = true,
        |mind: &mut Mind| mind.confused = true,
        |mind: &mut Mind| mind.dialogue = true,
        |mind: &mut Mind| mind.trader = true,
        |mind: &mut Mind| mind.kept = true,
        |mind: &mut Mind| mind.class = crate::horses::CLASS,
        |mind: &mut Mind| mind.creature = crate::horses::BOAT,
    ] {
        let mut goblin = entered();
        change(&mut goblin);
        think(&mut goblin, &senses);
        assert_eq!(goblin.flags, 0);
    }
}

#[test]
fn an_idle_creature_steps_about_by_chance_where_its_levels_spare_the_hero_and_always_where_no_way_leads()
 {
    // Every roll by `roll` of its range: the one in three, and the rest.
    struct Rolls(fn(u32) -> u32);
    impl crate::spawning::Dice for Rolls {
        fn below(&mut self, n: u32) -> u32 {
            (self.0)(n)
        }
    }
    fn senses(hero: f32, takes_on: bool, foes: &[Foe]) -> Senses<'_> {
        Senses {
            hero_size: SIZE,
            dt: 0.01,
            seen: false,
            here: Spot::default(),
            hero: at(hero, 0.0),
            hero_moves: false,
            hero_held: false,
            looked_held: false,
            hero_idle: true,
            takes_on,
            walking: false,
            striking: false,
            hero_down: false,
            sliding: false,
            flight: false,
            foes,
            listed: &[],
            own: 0.0,
            ranked: false,
            fellow_fights: false,
            followed: false,
            settled: Settled::default(),
        }
    }
    // Awake as it is made; the idle action, where it comes, is a fidget at the roll 0.
    let think = |senses: &Senses, (clear, door, way): (bool, bool, bool), roll: fn(u32) -> u32| {
        let mut mind = Mind::new(
            Spot::default(),
            0x1,
            (false, true),
            None,
            SPEEDS,
            (GOBLIN, 8),
        );
        mind.think(senses, |_| clear, || door, |_| way, &mut Rolls(roll))
    };
    let zero: fn(u32) -> u32 = |_| 0;
    let no_third: fn(u32) -> u32 = |n| u32::from(n == 3);
    let idles = |thought: Thought| thought.fidget.is_some() || thought.step.is_some();
    // Its test of the levels failed, beyond its reach: the idle action in one case of three.
    let spares = senses(500.0, false, &[]);
    assert!(idles(think(&spares, (true, false, true), zero)));
    assert!(!idles(think(&spares, (true, false, true), no_third)));
    // Taking the hero on, with no straight line and no door, or 800 off and farther: dormant,
    // whatever the roll.
    for roll in [zero, no_third] {
        let thought = think(&senses(500.0, true, &[]), (false, false, true), roll);
        assert!(!idles(thought) && !thought.attacks && !thought.door);
        let thought = think(&senses(900.0, true, &[]), (true, false, true), roll);
        assert!(!idles(thought) && !thought.attacks);
    }
    // A straight line and no way: the idle action at every roll, and no fight.
    let walled = think(&senses(500.0, true, &[]), (true, false, false), no_third);
    assert!(idles(walled) && !walled.attacks);
    // With a way, or a ranged weapon in a hand, it comes at the hero; in a group it raises the
    // alarm on the roll 0 of two.
    let comes = think(&senses(500.0, true, &[]), (true, false, true), zero);
    assert!(comes.attacks && !comes.alarm);
    let grouped = |roll| {
        let mut mind = Mind::new(
            Spot::default(),
            0x1,
            (false, true),
            None,
            SPEEDS,
            (GOBLIN, 8),
        );
        mind.group = Some(9);
        mind.think(
            &senses(500.0, true, &[]),
            |_| true,
            || false,
            |_| true,
            &mut Rolls(roll),
        )
    };
    assert!(grouped(zero).attacks && grouped(zero).alarm);
    let second: fn(u32) -> u32 = |n| u32::from(n == 2);
    assert!(grouped(second).attacks && !grouped(second).alarm);
    let mut archer = Mind::new(
        Spot::default(),
        0x1,
        (false, true),
        None,
        SPEEDS,
        (GOBLIN, 8),
    );
    archer.ranged = true;
    let thought = archer.think(
        &senses(500.0, true, &[]),
        |_| true,
        || false,
        |_| panic!("no way asked"),
        &mut Rolls(no_third),
    );
    assert!(thought.attacks);
    // A foe of the types 203, 351 and 352 it comes at with no way; another not. It looks for a
    // foe at the roll 2 of three.
    let looks: fn(u32) -> u32 = |n| if n == 3 { 2 } else { 0 };
    for (creature, attacks) in [(203, true), (351, true), (352, true), (GOBLIN, false)] {
        let foe = [Foe {
            at: at(200.0, 0.0),
            takes_on: true,
            size: SIZE,
            creature,
            side: FIGHTERS,
            fights: true,
            marked: false,
            hero: false,
        }];
        let thought = think(&senses(500.0, true, &foe), (true, false, false), looks);
        assert_eq!(
            (thought.foe, thought.attacks),
            (attacks.then_some(0), attacks)
        );
    }
}

#[test]
fn a_lone_boss_or_champion_and_one_of_a_sight_pending_take_on_a_hero_above_them() {
    // The hero above it and beyond its reach, within 800 on a line (`0x543DD5`–`0x543E14`,
    // #4376).
    let senses = Senses {
        hero_size: SIZE,
        dt: 0.01,
        seen: false,
        here: at(1_000.0, 0.0),
        hero: at(1_500.0, 0.0),
        hero_moves: false,
        hero_held: false,
        looked_held: false,
        hero_idle: true,
        takes_on: false,
        walking: false,
        striking: false,
        hero_down: false,
        sliding: false,
        flight: false,
        foes: &[],
        listed: &[],
        own: 0.0,
        ranked: false,
        fellow_fights: false,
        followed: false,
        settled: Settled::default(),
    };
    let ranked = Senses {
        ranked: true,
        ..senses
    };
    let attacks = |flags: u32, group: Option<u32>, senses: &Senses, clear: bool| {
        let mut mind = Mind::new(
            at(1_000.0, 0.0),
            flags,
            (false, true),
            None,
            SPEEDS,
            (76, 8),
        );
        mind.group = group;
        let thought = mind.think(
            senses,
            |_| clear,
            || false,
            |_| true,
            &mut Rng::of(50, 40, 8),
        );
        assert_eq!(thought.attacks, mind.fighting);
        thought.attacks
    };
    // A common creature fails the test of the levels and lets the hero pass.
    assert!(!attacks(0x1, None, &senses, true));
    // A boss or a champion of no group comes at it whatever the levels; of a group it waits.
    assert!(attacks(0x1, None, &ranked, true));
    assert!(!attacks(0x1, Some(4), &ranked, true));
    // One whose sight is pending comes at it, in a group too.
    assert!(attacks(0x1 | SIGHT, Some(4), &senses, true));
    // Spared, it goes on as one that passed: within 800 and on a line alone.
    let far = Senses {
        hero: at(1_800.0, 0.0),
        ..ranked
    };
    assert!(!attacks(0x1, None, &far, true));
    assert!(!attacks(0x1, None, &ranked, false));
}

#[test]
fn a_shots_arrow_leaves_at_its_clips_fraction() {
    assert!(looses(0.0, 0.0));
    assert!(!looses(0.4, 0.39) && looses(0.4, 0.4));
    assert!(!looses(1.2, 0.49) && looses(1.2, 0.5));
    assert_eq!(
        [-0.2, 0.0, 0.536, 1.0, 1.2].map(loose_at),
        [0.0, 0.0, 0.536, 0.5, 0.5]
    );
}

#[test]
fn a_shot_steps_at_ticks_alone_and_ends_at_its_second_tick_after_its_arrow() {
    // A strike steps at a tick or as its clip ends, a shot at a tick alone (#4315).
    assert!(strike_steps(false, true, false) && strike_steps(false, false, true));
    assert!(strike_steps(true, true, false) && strike_steps(true, true, true));
    assert!(!strike_steps(true, false, true) && !strike_steps(false, false, false));
    // A strike ends with its clip whatever its ticks, a shot at its second tick after its
    // arrow whatever is left of its clip.
    let shot = Some(SHOT_ENDS_AFTER);
    assert!(strike_ends(None, 0, true) && !strike_ends(None, 2, false));
    assert!(!strike_ends(shot, 1, true) && !strike_ends(shot, 0, true));
    assert!(strike_ends(shot, 2, false) && strike_ends(shot, 3, true));
    // A railgun's shot at its first tick after its second bolt (#4398).
    assert!(!strike_ends(Some(1), 0, true) && strike_ends(Some(1), 1, false));
}

#[test]
fn a_shooter_shoots_again_a_tick_after_its_wake_with_a_bow_two_without() {
    assert_eq!(shot_wake(true), 1);
    assert_eq!(shot_wake(false), 2);
}

#[test]
fn a_shooter_dormant_after_its_shot_wakes_counts_its_ticks_and_decides() {
    let wakes = |woken, held, rides, roused| ShotWakes {
        woken,
        held,
        rides,
        roused,
        fidgets: false,
    };
    let none = wakes(false, false, false, false);
    // Unwoken it stands dormant.
    assert_eq!(after_shot(None, none, true), AfterShot::default());
    // The look's wake takes it up: a bow shoots again a tick later.
    let look = wakes(true, false, false, false);
    let first = after_shot(None, look, true);
    assert_eq!(
        first,
        AfterShot {
            woken: Some(0),
            searches: false,
            decides: false,
        }
    );
    assert!(after_shot(first.woken, none, true).decides);
    // Without a bow it searches a way in the wake's tick and decides two ticks later.
    let bare = after_shot(None, look, false);
    assert!(bare.searches && !bare.decides);
    let next = after_shot(bare.woken, none, false);
    assert_eq!(next.woken, Some(1));
    assert!(!next.searches && !next.decides);
    assert!(after_shot(next.woken, none, false).decides);
    // A wake that finds the hero held ends the take-up; a horse or its group's alarm wakes it
    // whatever the look.
    assert_eq!(
        after_shot(None, wakes(true, true, false, false), true).woken,
        None
    );
    assert_eq!(
        after_shot(None, wakes(false, true, true, false), true).woken,
        Some(0)
    );
    assert_eq!(
        after_shot(None, wakes(false, true, false, true), true).woken,
        Some(0)
    );
    // The count stops at its top.
    assert_eq!(after_shot(Some(u8::MAX), none, true).woken, Some(u8::MAX));
    // A fidget loses every wake that finds it, and the count, once started, goes on.
    for (woken, rides, roused) in [
        (true, false, false),
        (false, true, false),
        (false, false, true),
    ] {
        let fidgets = ShotWakes {
            fidgets: true,
            ..wakes(woken, false, rides, roused)
        };
        assert_eq!(after_shot(None, fidgets, true), AfterShot::default());
        assert_eq!(after_shot(Some(0), fidgets, true).woken, Some(1));
    }
}

#[test]
fn a_wake_found_in_a_fidget_is_lost() {
    // docs/re/ai.md, "Dormant and awake": `0x542CAE`, `0x5445DF`.
    let mut rng = Rng::of(50, 40, 8);
    let mut mind = Mind::new(Spot::default(), 0x1, (false, false), None, SPEEDS, (76, 8));
    mind.clock = 0.0;
    mind.run_timer(PERIOD + 0.1, (false, false), &mut rng);
    assert!(mind.awake);
    mind.loses_wake();
    assert!(!mind.awake);
}

#[test]
fn a_shooter_without_a_bow_searches_a_way_in_its_wakes_tick() {
    assert!(searches_after_shot(0, false));
    assert!(!searches_after_shot(1, false) && !searches_after_shot(2, false));
    assert!(!searches_after_shot(0, true));
    // The search finds the stance in play once the shot's end's blend of 0.2 s is over.
    assert!(!search_paces(0.199) && search_paces(0.2) && search_paces(0.3));
}

#[test]
fn a_motions_own_factor_speeds_its_clip_from_0_8_and_below_5() {
    // The Mage's bow, the Dwarf's crossbow, the riding crossbows' 0.8 itself, the Vampiress's
    // art clip, and the bounds.
    for factor in [1.4, 1.25, 0.8, 0.948_623, 4.99] {
        assert_eq!(motion_factor(factor), factor);
    }
    // None, 1, the record 0's 0.6, the riding crossbows' 0.7, the Dwarf's strikes' 0.4, 5.
    for factor in [0.0, 1.0, 0.6, 0.7, 0.79, 0.4, 5.0, 6.0] {
        assert_eq!(motion_factor(factor), 1.0);
    }
}

#[test]
fn a_slot_of_79_to_153_takes_a_stand_in_and_another_none() {
    for slot in [79, 145, 153] {
        assert_eq!(stand_ins(slot), [89, 84, 79]);
    }
    for slot in [0, 78, 154, 164] {
        assert!(stand_ins(slot).is_empty());
    }
}

#[test]
fn a_creature_is_hostile_to_the_hero_by_its_side() {
    for side in [0, 1, 3, 4, 6, 7] {
        assert!(!hostile_to_heroes(side, 295), "{side}");
    }
    for side in [2, 5, 8, 9, 10, 11, 12, 13, 14, 15, 16] {
        assert!(hostile_to_heroes(side, 295), "{side}");
    }
    // The spiders of type 75, whatever their side.
    assert!(hostile_to_heroes(6, 75));
    // An animal of no master is the foe of a hero that bears the bonus 864, no other class nor
    // a follower (#3395).
    assert!(animals_foe(true, ANIMAL_CLASS, false));
    assert!(!animals_foe(false, ANIMAL_CLASS, false));
    assert!(!animals_foe(true, ANIMAL_CLASS, true));
    assert!(!animals_foe(true, 7, false));
    // A rabbit of its own side, a friend, a foe of the hero while the hero bears the bonus
    // 864, and a friend again as it goes (#3395); turned over, the other way about.
    let mut rabbit = Mind::new(Spot::default(), 0, (false, true), None, SPEEDS, (516, 6));
    assert!(!rabbit.hostile());
    rabbit.foe_of_bearer = true;
    assert!(rabbit.hostile());
    rabbit.turned = true;
    assert!(!rabbit.hostile());
    rabbit.turned = false;
    rabbit.foe_of_bearer = false;
    assert!(!rabbit.hostile());
    // The creature maker: a hostile bandit of class 7 on side 2, a peaceful goblin of class 2
    // on side 3, a rabbit on its own, an animal made hostile on side 2.
    assert_eq!(made_side(7, 279, true), 2);
    assert_eq!(made_side(2, 76, true), 2);
    assert_eq!(made_side(2, 76, false), 3);
    assert_eq!(made_side(6, 516, false), 6);
    assert_eq!(made_side(6, 516, true), 2);
    // `CreateNPC`: the last of `0x08` and `0x0E` and the peaceful modes counts; `0x8D`
    // makes peaceful whatever comes before.
    assert_eq!(created_hostility([0x08, 0x12]), Some(true));
    assert_eq!(created_hostility([0x08, 0x0E]), Some(false));
    assert_eq!(created_hostility([0x0E, 0x08]), Some(true));
    assert_eq!(created_hostility([0x08, 0x2B]), Some(false));
    assert_eq!(created_hostility([0x8D, 0x08]), Some(false));
    assert_eq!(created_hostility([0x46, 0x13]), None);
    let side = |class, creature, tags: &[u8]| {
        let flags = crate::ways::flags_word(tags.iter().copied());
        created_side(
            class,
            creature,
            flags,
            created_hostility(tags.iter().copied()),
        )
    };
    // The start's captain of the garrison of 52,39 (`0E 46 13`, class 7) stays on the side 7,
    // a friend of the hero, though its mode 2 stands in the hero's way (#580).
    assert_eq!(side(7, 297, &[0x0E, 0x46, 0x13]), 7);
    assert!(!hostile_to_heroes(side(7, 297, &[0x0E, 0x46, 0x13]), 297));
    // A quest's bandit (`08 46`, class 7) on the side 14, a monster (`08 12`) on its own.
    assert_eq!(side(7, 279, &[0x08, 0x46]), 14);
    assert_eq!(side(2, 76, &[0x08, 0x12]), 2);
    // Without either: its class's side, but the guards' modes make a hostile class peaceful.
    assert_eq!(side(7, 279, &[0x12]), 7);
    assert_eq!(side(2, 76, &[0x12]), 2);
    assert_eq!(side(2, 76, &[0x46]), 7);
    assert_eq!(side(2, 76, &[0x4C]), 3);
    assert_eq!(side(3, 640, &[0x0E]), 3);
    // The tag `0x85` puts it on the side 2.
    assert_eq!(side(3, 640, &[0x85]), 2);
    // `SetNPCState`: a townsperson made hostile on the side 2, or 14 with the guards' mode in
    // the record; a monster already hostile keeps its side, an animal does not; a hostile
    // bandit made peaceful on the side 3, or 7 on the side 14; a friend made peaceful keeps
    // its side.
    assert_eq!(stated_side(3, 640, 0, true), 2);
    assert_eq!(stated_side(3, 640, 0x4000, true), 14);
    assert_eq!(stated_side(7, 297, 0, true), 14);
    assert_eq!(stated_side(2, 76, 0, true), 2);
    assert_eq!(stated_side(5, 76, 0x4000, true), 5);
    assert_eq!(stated_side(6, 516, 0, true), 2);
    assert_eq!(stated_side(2, 279, 0, false), 3);
    assert_eq!(stated_side(14, 279, 0x4000, false), 7);
    assert_eq!(stated_side(3, 640, 0x4000, false), 3);
    // `SetGroupState`: a member turned flashes red or near white, one left on its side not
    // (#2893).
    assert_eq!(
        grouped_flash(3, 640, true),
        Some(crate::particles::TURNED_HOSTILE)
    );
    assert_eq!(grouped_flash(2, 76, true), None);
    assert_eq!(
        grouped_flash(2, 279, false),
        Some(crate::particles::TURNED_PEACEFUL)
    );
    assert_eq!(grouped_flash(3, 640, false), None);
    // `SetNPCState`: a creature put on another side flashes so, one left on its own not.
    assert_eq!(
        stated_flash(3, stated_side(3, 640, 0, true), true),
        Some(crate::particles::TURNED_HOSTILE)
    );
    assert_eq!(
        stated_flash(6, stated_side(6, 516, 0, true), true),
        Some(crate::particles::TURNED_HOSTILE)
    );
    assert_eq!(
        stated_flash(14, stated_side(14, 279, 0x4000, false), false),
        Some(crate::particles::TURNED_PEACEFUL)
    );
    assert_eq!(stated_flash(2, stated_side(2, 76, 0, true), true), None);
    assert_eq!(
        stated_flash(3, stated_side(3, 640, 0x4000, false), false),
        None
    );
    assert_ne!(
        crate::particles::TURNED_HOSTILE,
        crate::particles::TURNED_PEACEFUL
    );
    // A mind takes the maker's side by its flags' bit 0 until it is given one.
    let mind = |flags, class| {
        Mind::new(
            Spot::default(),
            flags,
            (true, false),
            None,
            SPEEDS,
            (640, class),
        )
    };
    assert!(mind(0x1, 3).hostile());
    assert!(!mind(0x4000, 3).hostile());
    assert!(mind(0x400, 2).hostile());
    let mut captain = mind(0x2, 7);
    assert!(!captain.hostile());
    captain.side = 2;
    assert!(captain.hostile());
}

#[test]
fn a_hostile_creature_of_a_script_wakes_as_it_is_made_and_looks_every_2_5_s() {
    let home = Spot::default();
    let script = Mind::new(home, 0x1, (false, true), None, SPEEDS, (0, 0));
    assert!(script.awake && script.period == PERIOD_HOSTILE);
    // A fill's hostile creature and a peaceful one sleep until woken, on a timer of 5 s.
    let fill = Mind::new(home, 0x1, (true, false), Some(7), SPEEDS, (0, 0));
    assert!(!fill.awake && fill.period == PERIOD);
    let villager = Mind::new(home, 0x400, (true, true), None, SPEEDS, (0, 0));
    assert!(!villager.awake && !villager.hostile());
    // The mode 2 is not woken (#580).
    let captain = Mind::new(home, 0x2, (false, true), None, SPEEDS, (297, 7));
    assert!(!captain.awake && captain.period == PERIOD);
}

#[test]
fn the_heros_look_waits_out_its_hold_and_its_first_after_finds_it_held() {
    // docs/re/ai.md, "Dormant and awake": no look through the hold, the first at its end
    // finding the hero held, the next a period on.
    let mut look = Look::default();
    assert_eq!(look.looks(0.25, false), None);
    assert_eq!(look.looks(0.25, false), Some(false));
    for _ in 0..24 {
        assert_eq!(look.looks(0.125, true), None);
    }
    assert_eq!(look.looks(0.125, false), Some(true));
    assert_eq!(look.looks(0.125, false), None);
    assert_eq!(look.looks(0.125, false), None);
    assert_eq!(look.looks(0.125, false), Some(false));
    // The look's gate: the first look at the hold's end gives a hostile one of bit 0 the idle
    // action, which the next wakes to its take-up; a peaceful one it wakes whatever the hold.
    let mut rng = Rng::of(48, 38, 4);
    let mut think = |mind: &mut Mind, looked_held| {
        let senses = Senses {
            looked_held,
            ..sensing(600.0, 0.0, (true, false, false))
        };
        mind.think(&senses, |_| true, || false, |_| true, &mut rng)
    };
    let mut thief = Mind::new(Spot::default(), 0x1, (false, false), None, SPEEDS, (640, 3));
    let mut fresh = thief.clone();
    assert!(think(&mut fresh, false).attacks);
    assert!(!think(&mut thief, true).attacks);
    assert!(think(&mut thief, false).attacks);
    assert!(look_wakes(false, (0, false), 600.0, (false, true, true)));
}

#[test]
fn the_timers_keep_what_is_above_their_period() {
    // Ticks of 7 frames at 60 a second: the hero looks 3, 3 and then 2 ticks apart, as the
    // original's looks came 233 or 350 ms apart (#617).
    let mut look = Look::default();
    let looks: Vec<bool> = (0..8)
        .map(|_| look.looks(7.0 / 60.0, false).is_some())
        .collect();
    assert_eq!(looks, [false, false, true, false, false, true, false, true]);
    // Exactly at its period it waits for the next tick.
    let mut clock = 0.3;
    assert!(!fires(&mut clock, 0.3));
    // A long tick fires once and keeps what is above its periods.
    let mut clock = 1.0;
    assert!(fires(&mut clock, 0.3) && (clock - 0.1).abs() < 1e-6);
    // Above ten periods it starts again from 0.
    let mut clock = 50.0;
    assert!(fires(&mut clock, 0.3) && clock == 0.0);
}

#[test]
fn a_peaceful_creature_of_an_enter_function_takes_a_behaviour_by_its_class() {
    let made = |flags, created, creature, class| {
        let made = (true, created);
        Mind::new(
            Spot::default(),
            flags,
            made,
            None,
            SPEEDS,
            (creature, class),
        )
        .flags
    };
    // A fill's animals by the creature maker's lists and their constructor's critter bit: the
    // first rabbit wild, a pig farm, the other rabbits that bit alone, which no first update
    // replaces, so that they take no behaviour (#468).
    let fill = |creature| of_type(creature) | constructed(creature, 0);
    assert_eq!(made(fill(516), false, 516, 6), WILD | CRITTER);
    assert_eq!(made(fill(520), false, 520, 6), FARM);
    assert_eq!(made(fill(592), false, 592, 6), CRITTER);
    // A fill's type of class 6 on neither list and no critter: the loose farm animals' at the
    // first update.
    assert_eq!(made(fill(529), false, 529, 6), FARM_LOOSE);
    // `CreateNPC`'s without a tag: class 6 the loose farm animals', the jugglers theirs, the
    // others the townsfolk's; a tag or hostility keeps its own.
    assert_eq!(made(0, true, 560, 6), FARM_LOOSE);
    assert_eq!(made(0, true, 78, 3), JUGGLER);
    assert_eq!(made(0, true, 640, 3), TOWNSFOLK);
    assert_eq!(made(0x4000, true, 640, 3), 0x4000);
    assert_eq!(made(0x1, false, 512, 6), 0x1);
    // An `Init` function's creature without a tag keeps none and stands.
    let init = Mind::new(Spot::default(), 0, (false, true), None, SPEEDS, (560, 6));
    assert_eq!(init.flags, 0);
}

#[test]
fn a_speaker_a_trader_or_a_kept_creature_takes_no_first_update() {
    let held = |flags, (dialogue, trader, kept)| {
        let mut mind = Mind::new(Spot::default(), flags, (true, true), None, SPEEDS, (692, 3));
        mind.first_update(3, (dialogue, trader, kept));
        mind.flags
    };
    // The merchant of 50,40 without a tag keeps none, as the novice with a dialogue does
    // (#482); a townsperson without either takes the townsfolk's.
    assert_eq!(held(0, (false, true, false)), 0);
    assert_eq!(held(0, (true, false, false)), 0);
    assert_eq!(held(0, (false, false, true)), 0);
    assert_eq!(held(0, (false, false, false)), TOWNSFOLK);
    // A tag's flags stay: the first update only gives a creature without any.
    assert_eq!(held(TOWNSFOLK, (false, true, false)), TOWNSFOLK);
}

#[test]
fn an_enter_creatures_first_update_gives_one_hostile_to_the_hero_bit_0_and_passes_over_horses_and_the_boat()
 {
    let first = |flags, enter, side, (dialogue, trader, kept), kind| {
        let mut mind = Mind::new(Spot::default(), flags, (enter, true), None, SPEEDS, kind);
        mind.first_update(side, (dialogue, trader, kept));
        (mind.flags, mind.side)
    };
    let none = (false, false, false);
    let foes = 2;
    assert!(hostile_to_heroes(foes, 640) && !hostile_to_heroes(3, 640));
    // Hostile to the hero by its side: the flags' bit 0 alone, whatever its class or type.
    assert_eq!(first(0, true, foes, none, (640, 3)), (HOSTILE, foes));
    assert_eq!(first(0, true, foes, none, (560, 6)), (HOSTILE, foes));
    assert_eq!(first(0, true, foes, none, (78, 3)), (HOSTILE, foes));
    assert_eq!(first(0, true, 3, none, (640, 3)), (TOWNSFOLK, 3));
    // The horses' class and the boat keep none, whatever their side.
    for side in [3, foes] {
        assert_eq!(first(0, true, side, none, (641, crate::horses::CLASS)).0, 0);
        assert_eq!(first(0, true, side, none, (crate::horses::BOAT, 3)).0, 0);
    }
    // A hostile one held keeps none; a tag's flags stay; an `Init` function's creature takes none.
    assert_eq!(first(0, true, foes, (true, false, false), (640, 3)).0, 0);
    assert_eq!(first(0, true, foes, (false, false, true), (640, 3)).0, 0);
    assert_eq!(first(TOWNSFOLK, true, foes, none, (640, 3)).0, TOWNSFOLK);
    assert_eq!(first(0, false, foes, none, (640, 3)).0, 0);
}

#[test]
fn a_crow_takes_off_from_one_near_and_walks_from_one_farther() {
    let mut rng = Rng::of(5, 13, 250);
    let home = at(1000.0, 1000.0);
    let mut crow = Mind::new(home, of_type(513), (true, false), None, SPEEDS, (513, 6));
    crow.flies = true;
    // Nearer than 200 it takes off, its point five runs' draws and 400 along the line away:
    // the one it fears 150 off along x, it flies 775 to 1,900 on along x.
    for _ in 0..200 {
        crow.flying = false;
        let fear = Some(at(850.0, 1000.0));
        let (to, why) = crow
            .behaves(home, fear, (false, None, true), &mut rng)
            .unwrap();
        assert_eq!(why, Why::Flees);
        assert!(crow.flying && crow.gait(why, true) == Gait::Flies);
        assert!((1775.0..=2900.0).contains(&to.x), "{to:?}");
        assert!((to.y - 1000.0).abs() < 1.0, "{to:?}");
    }
    // At 200 itself it takes off not: nearer than 200 alone.
    crow.flying = false;
    let (_, why) = crow
        .behaves(home, Some(at(800.0, 1000.0)), (false, None, true), &mut rng)
        .unwrap();
    assert!(why == Why::Flees && !crow.flying);
    // Farther, it walks away on the ground, and inside a dungeon or on a floor it runs.
    crow.flying = false;
    let fear = Some(at(750.0, 1000.0));
    let (_, why) = crow
        .behaves(home, fear, (false, None, true), &mut rng)
        .unwrap();
    assert!(!crow.flying && crow.gait(why, true) == Gait::Walks);
    let fear = Some(at(850.0, 1000.0));
    let (_, why) = crow
        .behaves(home, fear, (false, None, false), &mut rng)
        .unwrap();
    assert!(!crow.flying && crow.gait(why, false) == Gait::Runs);
    // A stroll takes it off, a crowded one at once.
    let (_, why) = crow
        .behaves(home, None, (true, None, true), &mut rng)
        .unwrap();
    assert!(why == Why::Strolls && crow.flying);
    // A rabbit does not fly.
    let mut rabbit = Mind::new(home, of_type(516), (true, false), None, SPEEDS, (516, 6));
    let fear = Some(at(850.0, 1000.0));
    let (_, why) = rabbit
        .behaves(home, fear, (false, None, true), &mut rng)
        .unwrap();
    assert!(!rabbit.flying && rabbit.gait(why, true) == Gait::Runs);
}

#[test]
fn a_flyer_climbs_to_its_height_and_comes_down_where_it_stands() {
    let high = FLIES_HIGH;
    assert_eq!(climbs(0.0, (true, true), (0.5, high)), Some(55.0));
    // Below its height it climbs a whole step, past it; there or above, it is at it.
    assert_eq!(climbs(100.0, (true, true), (0.5, high)), Some(155.0));
    assert_eq!(climbs(155.0, (true, true), (0.5, high)), Some(high));
    assert_eq!(climbs(high, (true, true), (0.5, high)), Some(high));
    assert_eq!(climbs(100.0, (true, true), (0.1, 40.0)), Some(40.0));
    assert_eq!(climbs(100.0, (true, false), (0.5, high)), Some(45.0));
    assert_eq!(climbs(55.0, (true, false), (0.5, high)), None);
    assert_eq!(climbs(80.0, (false, true), (0.1, high)), None);
}

#[test]
fn a_flyer_in_melee_is_no_flyer_but_in_its_flight_and_comes_down() {
    // A crow aloft in melee loses its flying at its decision, and comes down.
    let sight = hornets_sight(300.0, false);
    let mut crow = fighting(513);
    crow.flying = true;
    let mut rng = crate::spawning::Rng::of(1, 2, 3);
    crow.pursue(&sight, || true, &mut rng);
    assert!(!crow.flying && crow.descends);
    // Fled and walking its flight, it keeps it; a hornet always.
    let mut fleeing = fighting(513);
    fleeing.flying = true;
    fleeing.fled = true;
    let walking = Pursuit {
        walk: Some(Walking {
            target: Spot::new(10.0, 0.0),
            next: Spot::new(10.0, 0.0),
            comes_on: false,
            runs: true,
        }),
        ..sight
    };
    fleeing.pursue(&walking, || true, &mut rng);
    assert!(fleeing.flying && !fleeing.descends);
    let mut hornet = fighting(190);
    hornet.flying = true;
    hornet.pursue(&sight, || true, &mut rng);
    assert!(hornet.flying && !hornet.descends);
    // Not fighting, nothing is taken.
    let mut idle = fighting(513);
    idle.fighting = false;
    idle.flying = true;
    idle.pursue(&sight, || true, &mut rng);
    assert!(idle.flying);
    // 110 a second, a hornet 220, to the ground.
    assert_eq!(descends(100.0, 513, 0.5), Some(45.0));
    assert_eq!(descends(30.0, 513, 0.5), None);
    assert_eq!(descends(55.0, 513, 0.5), None);
    assert_eq!(descends(150.0, 190, 0.5), Some(40.0));
    assert_eq!(descends(100.0, 336, 0.5), None);
}

#[test]
fn a_flyer_in_melee_flies_at_most_half_its_distance_and_the_hornets_keep_flying() {
    // The hornets by their constructor's bit (#2569); a crow not.
    let hornet = |creature| {
        Mind::new(
            Spot::default(),
            HOSTILE | constructed(creature, crate::ways::FLIES),
            (false, false),
            None,
            SPEEDS,
            (creature, 2),
        )
    };
    for creature in [190, 335, 336] {
        assert!(hornet(creature).flying, "{creature}");
        assert!(!lands(creature), "{creature}");
    }
    assert!(!hornet(513).flying && lands(513) && lands(193));
    assert!(!lands(9) && !lands(514) && !lands(596));
    // 120 aloft, the Daemon's type 9 60, the bats none; in melee half the whole distance.
    assert_eq!(flies_up_to(190, None), FLIES_HIGH);
    assert_eq!(flies_up_to(9, None), 60.0);
    assert_eq!(flies_up_to(514, None), 0.0);
    assert_eq!(flies_up_to(595, Some(500.0)), 0.0);
    assert_eq!(flies_up_to(190, Some(97.9)), 48.0);
    assert_eq!(flies_up_to(190, Some(300.0)), FLIES_HIGH);
    assert_eq!(flies_up_to(9, Some(100.0)), 50.0);
    assert_eq!(flies_up_to(9, Some(150.0)), 60.0);
    assert_eq!(flies_up_to(190, Some(-4.0)), 0.0);
}

#[test]
fn the_marked_undead_go_for_doors_and_the_rest_of_their_class_not() {
    let home = at(0.0, 0.0);
    let mind = |creature, class| {
        Mind::new(home, 0, (false, false), None, SPEEDS, (creature, class)).seeks_doors()
    };
    // A goblin goes; a skeleton warrior and a ghoul not, a magic skeleton, a mummy and the
    // black rider do (#1369); the beasts and the animals never.
    assert!(mind(76, 1));
    assert!(!mind(32, 5) && !mind(36, 5));
    assert!(mind(48, 5) && mind(44, 5) && mind(256, 5));
    assert!(!mind(190, 2) && !mind(516, 6));
    // Its own mark, not its type's: a magic skeleton raised by the awakening 1034, its mark
    // cleared, goes for no door (docs/re/fight.md, "Doors in the way").
    let mut raised = Mind::new(home, 0, (false, false), None, SPEEDS, (48, 5));
    raised.raised();
    assert!(raised.mark() == 0 && !raised.seeks_doors());
}

#[test]
fn an_animal_fears_one_that_attacks_from_farther() {
    let home = at(1000.0, 1000.0);
    let rabbit = Mind::new(home, of_type(516), (true, false), None, SPEEDS, (516, 6));
    let pig = Mind::new(home, of_type(520), (true, false), None, SPEEDS, (520, 6));
    let one = |x: f32, animal: bool, flags: u32, attacks: bool| Fearsome {
        at: at(x, 1000.0),
        animal,
        flags,
        attacks,
    };
    // The rabbit fears a creature within 300, one that attacks within 800, and an animal
    // only while it attacks.
    assert_eq!(rabbit.fears(&one(0.0, false, 0, false)), Some(300.0));
    assert_eq!(rabbit.fears(&one(0.0, false, 0, true)), Some(800.0));
    assert_eq!(rabbit.fears(&one(0.0, true, 0, false)), None);
    assert_eq!(rabbit.fears(&one(0.0, true, 0, true)), Some(800.0));
    // The pig within 200, an attacker within 800, a townsperson only while it attacks.
    assert_eq!(pig.fears(&one(0.0, false, 0, false)), Some(200.0));
    assert_eq!(pig.fears(&one(0.0, false, TOWNSFOLK, false)), None);
    assert_eq!(pig.fears(&one(0.0, false, TOWNSFOLK, true)), Some(800.0));
    assert_eq!(
        rabbit.fears(&one(0.0, false, TOWNSFOLK, false)),
        Some(300.0)
    );
    // The nearest within its own distance: an attacker 700 off over a walker 400 off, whom
    // the rabbit does not fear; none beyond.
    let feared = rabbit.nearest_feared(
        home,
        [one(1400.0, false, 0, false), one(1700.0, false, 0, true)],
    );
    assert_eq!(feared, Some(at(1700.0, 1000.0)));
    let feared = rabbit.nearest_feared(
        home,
        [one(1250.0, false, 0, false), one(1700.0, false, 0, true)],
    );
    assert_eq!(feared, Some(at(1250.0, 1000.0)));
    assert_eq!(
        rabbit.nearest_feared(
            home,
            [one(1300.0, false, 0, false), one(1800.0, false, 0, true)]
        ),
        None
    );
    assert_eq!(
        pig.nearest_feared(home, [one(1200.0, false, 0, false)]),
        None
    );
}

#[test]
fn a_wild_animal_flees_at_a_run_and_a_farm_animal_steps_away() {
    let mut rng = Rng::of(48, 39, 2);
    let home = at(1000.0, 1000.0);
    let rabbit = Mind::new(home, of_type(516), (true, false), None, SPEEDS, (516, 6));
    let pig = Mind::new(home, of_type(520), (true, false), None, SPEEDS, (520, 6));
    let hero = at(1100.0, 1000.0);
    // Within 300 of the hero the rabbit runs from it, by half to twice its distance along x
    // and across by up to half of none; beyond, it stands.
    for _ in 0..100 {
        let (to, why) = behaviour(&rabbit, home, Some(hero), (false, None), &mut rng).unwrap();
        assert_eq!(why, Why::Flees);
        assert!(
            (800.0..=950.0).contains(&to.x) && (950.0..=1050.0).contains(&to.y),
            "{to:?}"
        );
    }
    // Within 200 the pig walks to the point beyond itself.
    let (to, why) = behaviour(&pig, home, Some(hero), (false, None), &mut rng).unwrap();
    assert!(
        why == Why::StepsAway && (to - at(900.0, 1000.0)).length() < 0.01,
        "{to:?}"
    );
    // Farther than 380 from home the rabbit walks back within 50 of it.
    let strayed = home + at(0.0, 400.0);
    let (to, why) = behaviour(&rabbit, strayed, None, (false, None), &mut rng).unwrap();
    let d = to - home;
    assert!(
        why == Why::GoesBack && d.x.abs() <= 50.0 && d.y.abs() <= 50.0,
        "{d:?}"
    );
    // A stroll stays within 100 of home for the rabbit, 150 for the pig.
    for _ in 0..200 {
        let (to, _) = behaviour(&rabbit, home, None, (true, None), &mut rng).unwrap();
        let d = to - home;
        assert!(d.x.abs() <= 100.0 && d.y.abs() <= 100.0, "{d:?}");
        let (to, _) = behaviour(&pig, home, None, (true, None), &mut rng).unwrap();
        let d = to - home;
        assert!(d.x.abs() <= 150.0 && d.y.abs() <= 150.0, "{d:?}");
    }
}

#[test]
fn a_guard_strolls_about_its_post_and_goes_back_to_it() {
    let mut rng = Rng::of(50, 39, 4);
    let post = at(1000.0, 1000.0);
    let guard = Mind::new(post, 0x4000, (false, true), None, SPEEDS, (0, 3));
    // Within 90 of its post along each axis it stands; farther it walks back to it.
    let near = post + at(90.0, -90.0);
    assert_eq!(behaviour(&guard, near, None, (false, None), &mut rng), None);
    let far = post + at(20.0, 95.0);
    assert_eq!(
        behaviour(&guard, far, None, (false, None), &mut rng),
        Some((post, Why::GoesBack))
    );
    // By chance it strolls within 200 of its post, from wherever it stands; it fears no one.
    let hero = Some(far + at(1.0, 0.0));
    for _ in 0..100 {
        let (to, why) = behaviour(&guard, far, hero, (true, None), &mut rng).unwrap();
        let d = to - post;
        assert!(
            why == Why::Strolls && d.x.abs() <= 200.0 && d.y.abs() <= 200.0,
            "{d:?}"
        );
    }
    // Walking, it decides too: on a stroll farther than 90 it turns back to its post, within
    // 90 it walks on, going back already it goes on, and it may stroll again (#608).
    let stroll = Some(post + at(180.0, -150.0));
    assert_eq!(
        behaviour(&guard, far, None, (false, stroll), &mut rng),
        Some((post, Why::GoesBack))
    );
    assert_eq!(
        behaviour(&guard, near, None, (false, stroll), &mut rng),
        None
    );
    assert_eq!(
        behaviour(&guard, far, None, (false, Some(post)), &mut rng),
        None
    );
    let (_, why) = behaviour(&guard, far, None, (true, stroll), &mut rng).unwrap();
    assert_eq!(why, Why::Strolls);
    // One with a dialogue does nothing at the roll, though it stands 100 off its post, and walks
    // back to it otherwise (`0x4F00BB`).
    let mut talker = Mind::new(post, 0x4000, (false, true), None, SPEEDS, (0, 3));
    talker.dialogue = true;
    let off = post + at(100.0, 0.0);
    assert_eq!(behaviour(&talker, off, None, (true, None), &mut rng), None);
    assert_eq!(
        behaviour(&talker, off, None, (false, None), &mut rng),
        Some((post, Why::GoesBack))
    );
    // A townsperson, of no animal's flags nor the guards' mode, takes none of this.
    let folk = Mind::new(post, 0x8, (false, true), None, SPEEDS, (0, 3));
    assert_eq!(behaviour(&folk, off, None, (true, None), &mut rng), None);
    // An animal decides only standing.
    let rabbit = Mind::new(post, of_type(516), (true, false), None, SPEEDS, (516, 6));
    let strayed = post + at(500.0, 0.0);
    assert_eq!(
        behaviour(&rabbit, strayed, None, (true, stroll), &mut rng),
        None
    );
}

#[test]
fn a_crowded_creature_of_a_behaviour_is_woken_idle_its_timers_count_kept() {
    // docs/re/ai.md, "The crowded wake" (`0x54646C`–`0x5464BF`).
    let woken = |flags: u32, set: fn(&mut Mind)| {
        let mut mind = Mind::new(
            Spot::default(),
            flags,
            (false, false),
            None,
            SPEEDS,
            (76, 2),
        );
        set(&mut mind);
        let clock = mind.clock;
        mind.wakes_crowded();
        assert_eq!(mind.clock, clock);
        mind.awake()
    };
    // A farm animal, a guard, one that stands and a juggler, idle.
    for flags in [0x10, 0x4000, 0x800, 0x1000_0000] {
        assert!(woken(flags, |_| {}), "{flags:#x}");
    }
    // One of no behaviour's bit, or not idle.
    assert!(!woken(0x1, |_| {}));
    assert!(!woken(0x10, |mind| mind.active = true));
    assert!(!woken(0x4000, |mind| mind.fighting = true));
}

#[test]
fn a_creature_that_parts_is_woken_its_timers_count_kept() {
    // docs/re/ai.md, "The peaceful creatures' behaviours" (`0x545CD2`–`0x545D0D`): whatever its
    // behaviour, hostile, a townsperson or a farm animal; one that does not part stays dormant.
    let mut rng = Rng::of(0, 0, 3);
    let home = at(1000.0, 1000.0);
    for flags in [0x1, TOWNSFOLK, 0x10] {
        let mut mind = Mind::new(home, flags, (false, false), None, SPEEDS, (76, 2));
        let clock = mind.clock;
        while mind
            .parts(
                home,
                Parting {
                    crowded: true,
                    on_ground: true,
                    ..Parting::default()
                },
                &mut rng,
            )
            .is_none()
        {
            assert!(!mind.awake(), "{flags:#x}");
        }
        assert!(mind.awake(), "{flags:#x}");
        assert_eq!(mind.clock, clock);
        let mut alone = Mind::new(home, flags, (false, false), None, SPEEDS, (76, 2));
        assert!((0..100).all(|_| {
            alone
                .parts(
                    home,
                    Parting {
                        crowded: false,
                        on_ground: true,
                        ..Parting::default()
                    },
                    &mut rng,
                )
                .is_none()
        }));
        assert!(!alone.awake());
    }
}

#[test]
fn a_crowded_creature_parts_about_itself_but_near_the_worlds_diagonal() {
    let mut rng = Rng::of(50, 39, 5);
    let near = |to: Spot, at: Spot| (to - at).x.abs() <= 100.0 && (to - at).y.abs() <= 100.0;
    // At the start of the Seraphim, far from the diagonal: about itself, wherever home is.
    let here = at(173_688.0, 134_781.0);
    let home = here + at(250.0, 0.0);
    for _ in 0..50 {
        assert!(near(parting(home, here, &mut rng), here));
    }
    // Near the diagonal, its measure 30 to 400: about home.
    let here = at(10_000.0, 10_000.0);
    let home = at(10_100.0, 10_000.0);
    for _ in 0..50 {
        assert!(near(parting(home, here, &mut rng), home));
    }
    // On the diagonal at home, its measure 0: about itself.
    assert!(near(parting(here, here, &mut rng), here));
}

#[test]
fn guards_and_townsfolk_take_torches_by_night_and_put_them_away_by_day() {
    let home = at(1000.0, 1000.0);
    let guard = Mind::new(home, GUARD, (false, false), None, SPEEDS, (640, 3));
    // A guard of an odd id: by night into its empty left hand, away by day or at dusk, a
    // shield kept.
    assert_eq!(guard.guard_torch(true, true, None), Some(Torch::Takes));
    assert_eq!(guard.guard_torch(true, true, Some(TORCH)), None);
    assert_eq!(
        guard.guard_torch(true, false, Some(TORCH)),
        Some(Torch::PutsAway)
    );
    assert_eq!(guard.guard_torch(true, true, Some(1753)), None);
    assert_eq!(guard.guard_torch(true, false, Some(1753)), None);
    assert_eq!(guard.guard_torch(true, false, None), None);
    // Of an even id, never; nor the types spared.
    assert_eq!(guard.guard_torch(false, true, None), None);
    assert_eq!(guard.guard_torch(false, false, Some(TORCH)), None);
    for spared in [71, 512, 600, 164] {
        let spared = Mind::new(home, GUARD, (false, false), None, SPEEDS, (spared, 3));
        assert_eq!(spared.guard_torch(true, true, None), None);
    }
    let animal = Mind::new(home, GUARD, (false, false), None, SPEEDS, (640, 6));
    assert_eq!(animal.guard_torch(true, true, None), None);
    // A townsperson on the evening's way outdoors by night takes one, not at dusk; on its
    // other ways it puts away whatever it holds there, but outdoors by night.
    let farmer = Mind::new(home, TOWNSFOLK, (true, true), None, SPEEDS, (640, 3));
    let outdoors_night = (true, true);
    assert_eq!(
        farmer.townsperson_torch(true, outdoors_night, None),
        Some(Torch::Takes)
    );
    assert_eq!(farmer.townsperson_torch(true, (true, false), None), None);
    assert_eq!(
        farmer.townsperson_torch(true, outdoors_night, Some(TORCH)),
        None
    );
    assert_eq!(
        farmer.townsperson_torch(false, outdoors_night, Some(TORCH)),
        None
    );
    assert_eq!(
        farmer.townsperson_torch(false, (false, true), Some(TORCH)),
        Some(Torch::PutsAway)
    );
    assert_eq!(
        farmer.townsperson_torch(false, (true, false), Some(1753)),
        Some(Torch::PutsAway)
    );
    assert_eq!(farmer.townsperson_torch(false, (true, false), None), None);
}

#[test]
fn a_townsperson_rolls_home_an_animal_or_a_stop() {
    let mut rng = Rng::of(50, 39, 6);
    let home = at(1000.0, 1000.0);
    let farmer = Mind::new(home, TOWNSFOLK, (true, true), None, SPEEDS, (640, 3));
    let (pig, wife) = ("pig", "wife");
    let (mut homes, mut visits, mut again, mut stops) = (0, 0, 0, 0);
    let (mut partners, mut walking, mut houses) = (0, 0, 0);
    for _ in 0..26_000 {
        match townsperson(&farmer, Some(wife), Some(pig), None, &mut rng) {
            Decision::GoesHome => homes += 1,
            Decision::Visits(animal) if animal == pig => visits += 1,
            Decision::Partner(partner, home) if partner == wife => {
                partners += 1;
                walking += usize::from(home);
            }
            Decision::House => houses += 1,
            Decision::Again => again += 1,
            Decision::Stop => stops += 1,
            other => panic!("{other:?}"),
        }
    }
    // Home in one roll of 26, the animal in one, a partner in two, one of them walking home.
    assert!((800..1_200).contains(&homes), "{homes}");
    assert!((800..1_200).contains(&visits), "{visits}");
    assert!((1_700..2_300).contains(&partners) && (800..1_200).contains(&walking));
    // A house in three rolls of 26; a field's roll in two thirds of two rolls of 26.
    assert!((2_700..3_300).contains(&houses), "{houses}");
    assert!((1_100..1_600).contains(&again), "{again}");
    assert_eq!(homes + visits + partners + houses + again + stops, 26_000);
    // For flag 8 or 0x8000 on roll 5 or 8, two thirds take the field branch (`Decision::Again`,
    // never `Decision::Stop`), even without a trader; a townsperson without those bits visits a
    // trader or stops without rolling for a field.
    use crate::spawning::Script;
    for flags in [TOWNSFOLK, TOWNSFOLK_TOO] {
        let folk = Mind::new(home, flags, (true, true), None, SPEEDS, (640, 3));
        for roll_val in [5, 8] {
            for trader in [None, Some("smith")] {
                assert_eq!(
                    townsperson(
                        &folk,
                        None,
                        None,
                        trader,
                        &mut Script::new(vec![roll_val, 1])
                    ),
                    Decision::Again
                );
                assert_eq!(
                    townsperson(
                        &folk,
                        None,
                        None,
                        trader,
                        &mut Script::new(vec![roll_val, 2])
                    ),
                    Decision::Again
                );
                assert_eq!(
                    townsperson(
                        &folk,
                        None,
                        None,
                        trader,
                        &mut Script::new(vec![roll_val, 0])
                    ),
                    trader.map_or(Decision::Stop, Decision::Trade)
                );
            }
        }
    }
    let other_folk = Mind::new(home, 0x400, (true, true), None, SPEEDS, (640, 3));
    assert_eq!(
        townsperson(
            &other_folk,
            None,
            None,
            Some("smith"),
            &mut Script::new(vec![5])
        ),
        Decision::Trade("smith")
    );
    assert_eq!(
        townsperson::<&str>(&other_folk, None, None, None, &mut Script::new(vec![8])),
        Decision::Stop
    );
    // Without a human or an animal those rolls walk home or stop.
    assert!((0..100).all(|_| !matches!(
        townsperson::<&str>(&farmer, None, None, None, &mut rng),
        Decision::Partner(..) | Decision::Visits(_)
    )));
    // Without an animal the roll of 1 stops; a child always rolls 20, a juggler 9.
    assert!((0..100).all(|_| roll(&farmer, &mut rng) != 9));
    let child = Mind::new(home, TOWNSFOLK, (true, true), None, SPEEDS, (702, 3));
    assert!((0..100).all(|_| roll(&child, &mut rng) == 20));
    let juggler = Mind::new(home, 0, (true, true), None, SPEEDS, (78, 3));
    assert_eq!(juggler.flags, JUGGLER);
    assert!((0..100).all(|_| roll(&juggler, &mut rng) == 9));
    assert!((0..100).all(|_| {
        townsperson(&juggler, Some(wife), Some(pig), None, &mut rng) == Decision::Juggle
    }));
}

#[test]
fn a_townsperson_before_the_daemon_fears_her_below_25_quests_and_walks_up_from_50() {
    struct Rolls(Vec<(u32, u32)>);
    impl crate::spawning::Dice for Rolls {
        fn below(&mut self, n: u32) -> u32 {
            let (wanted, roll) = self.0.remove(0);
            assert_eq!(n, wanted);
            roll
        }
    }
    let daemon = at(1000.0, 2000.0);
    let looks = |quests, rolls: &[(u32, u32)]| {
        let mut rolls = Rolls(rolls.to_vec());
        let looks = onlooks(quests, daemon, &mut rolls);
        assert!(rolls.0.is_empty(), "rolls left: {:?}", rolls.0);
        looks
    };
    let line = |key: &str, shade| Onlooks {
        line: Some((key.to_owned(), shade)),
        walks_up: None,
    };
    // In two cases of three it shows nothing, whatever the count.
    assert_eq!(looks(0, &[(3, 1)]), Onlooks::default());
    assert_eq!(looks(60, &[(3, 2)]), Onlooks::default());
    // Below 25 its line is red, of the six keys, with no second roll.
    assert_eq!(looks(24, &[(3, 0), (6, 5)]), line("DaeAh6", Shade::Red));
    // From 25 to 49 it is yellow in two cases of three.
    assert_eq!(looks(25, &[(3, 0), (3, 0)]), Onlooks::default());
    assert_eq!(
        looks(49, &[(3, 0), (3, 1), (6, 0)]),
        line("DaeAh1a", Shade::Yellow)
    );
    // From 50 green, and it walks up to her: x's distance, x's sign, y's, y's sign.
    assert_eq!(
        looks(
            50,
            &[(3, 0), (3, 2), (6, 2), (101, 0), (2, 1), (101, 100), (2, 0)]
        ),
        Onlooks {
            line: Some(("DaeAh3b".to_owned(), Shade::Green)),
            walks_up: Some(at(950.0, 2150.0)),
        }
    );
    assert_eq!(looks(50, &[(3, 0), (3, 0)]), Onlooks::default());
    // The Daemon near puts it in danger below 25 alone.
    assert!(daemon_danger(true, 24));
    assert!(!daemon_danger(true, 25));
    assert!(!daemon_danger(false, 0));
}

#[test]
fn a_townspersons_evening_way_goes_for_a_door_in_five_ticks_of_seven_out_of_danger() {
    let (here, door) = (at(1000.0, 1000.0), Some(at(1200.0, 1000.0)));
    let way = |(inside, danger), rolls: &[u32]| {
        let mut rolls = Rolls(rolls.to_vec());
        let way = evening_way(here, (inside, danger), door, &mut rolls);
        assert!(rolls.0.is_empty(), "rolls left: {:?}", rolls.0);
        way
    };
    // Outdoors out of danger, the roll of 7 below 5 goes for the door, else the way indoors, which
    // walks on its roll of 101 below 46.
    assert_eq!(way((false, false), &[4]), Evening::GoesIn);
    assert_eq!(way((false, false), &[5, 45]), Evening::Indoors(true));
    assert_eq!(way((false, false), &[6, 46]), Evening::Indoors(false));
    // In danger outdoors it rolls not, and goes for the door; indoors it takes the way indoors.
    assert_eq!(way((false, true), &[]), Evening::GoesIn);
    assert_eq!(way((true, true), &[0]), Evening::Indoors(true));
    assert_eq!(way((true, false), &[100]), Evening::Indoors(false));
    // It goes by stages of 700 toward a door farther than 1,000, into the house of a nearer one.
    let far =
        |door, rolls: Vec<u32>| evening_way(here, (false, true), Some(door), &mut Rolls(rolls));
    assert_eq!(
        far(at(2500.0, 1000.0), vec![150, 150]),
        Evening::Toward(at(1700.0, 1000.0))
    );
    assert_eq!(far(at(2000.0, 1000.0), vec![]), Evening::GoesIn);
    // Indoors on the day's way it leaves on the roll of 7 below 5.
    assert!(leaves_by_day(&mut Rolls(vec![4])));
    assert!(!leaves_by_day(&mut Rolls(vec![5])));
    // So, at random, five ticks of seven for each.
    let mut rng = Rng::of(50, 39, 6);
    let goes = (0..7_000)
        .filter(|_| evening_way(here, (false, false), door, &mut rng) == Evening::GoesIn)
        .count();
    assert!((4_800..5_200).contains(&goes), "{goes}");
    let leaves = (0..7_000).filter(|_| leaves_by_day(&mut rng)).count();
    assert!((4_800..5_200).contains(&leaves), "{leaves}");
}

#[test]
fn a_townsperson_visits_the_second_nearest_trader_within_800() {
    let home = Spot::default();
    let smith = ("smith", at(300.0, 0.0));
    let wizard = ("wizard", at(700.0, 0.0));
    let merchant = ("merchant", at(900.0, 0.0));
    assert_eq!(
        trader_for(home, vec![wizard, smith, merchant]),
        Some("wizard")
    );
    assert_eq!(trader_for(home, vec![merchant, smith]), Some("smith"));
    assert_eq!(trader_for(home, vec![merchant]), Some("merchant"));
    assert_eq!(trader_for::<&str>(home, Vec::new()), None);
    // A citizen visits it in two rolls of 26, a farmer of the flag 8 in a third of those.
    let count = |flags| {
        let mind = Mind::new(home, flags, (true, true), None, SPEEDS, (652, 3));
        let mut rng = Rng::of(50, 39, 8);
        (0..26_000)
            .filter(|_| {
                matches!(
                    townsperson(&mind, None, None, Some(smith.0), &mut rng),
                    Decision::Trade(_)
                )
            })
            .count()
    };
    assert!(
        (1_700..2_300).contains(&count(CITIZEN)),
        "{}",
        count(CITIZEN)
    );
    assert!(
        (500..850).contains(&count(TOWNSFOLK)),
        "{}",
        count(TOWNSFOLK)
    );
}

#[test]
fn a_child_plays_outside_and_gathers_about_the_hero_on_a_settlements_ground() {
    let mut rng = Rng::of(50, 39, 9);
    let home = Spot::default();
    let kid = Mind::new(home, TOWNSFOLK, (true, true), None, SPEEDS, (702, 3));
    let hero = at(1000.0, 0.0);
    // The hero off a settlement's ground, it plays about itself near home, toward home from
    // afar.
    for _ in 0..50 {
        let Child::Plays(to) = child(&kid, home, (hero, false, false), false, &mut rng) else {
            panic!("plays");
        };
        assert!(to.x.abs() <= 400.0 && to.y.abs() <= 400.0, "{to:?}");
        let far = at(2000.0, 0.0);
        let Child::Plays(to) = child(&kid, far, (hero, false, false), false, &mut rng) else {
            panic!("plays");
        };
        assert!((to - at(1200.0, 0.0)).length() < 0.01, "{to:?}");
    }
    // The hero on a settlement's ground, from afar it follows it (but in one case of 13 it
    // plays).
    let follows = (0..1300)
        .filter(|_| child(&kid, home, (hero, false, false), true, &mut rng) == Child::FollowsHero)
        .count();
    assert!((1_150..1_250).contains(&follows), "{follows}");
    // Near, it mostly turns to the hero.
    let near = at(100.0, 0.0);
    let looks = (0..1300)
        .filter(|_| {
            matches!(
                child(&kid, home, (near, false, false), true, &mut rng),
                Child::LooksUp | Child::Speaks(_)
            )
        })
        .count();
    assert!((1_050..1_250).contains(&looks), "{looks}");
    // Before the Daemon it runs 700 away, within 400 more.
    let Child::Flees(to) = child(&kid, home, (near, true, false), true, &mut rng) else {
        panic!("flees");
    };
    assert!(
        (to.x + 700.0).abs() <= 400.0 && to.y.abs() <= 400.0,
        "{to:?}"
    );
    // The hero standing with Shift held shoos it within 500, about itself within 400, but
    // in one case of 13 it plays; farther it stays rather than follow.
    let shooed = (0..1300)
        .filter_map(
            |_| match child(&kid, home, (near, false, true), true, &mut rng) {
                Child::Shooed(to) => Some(to),
                _ => None,
            },
        )
        .inspect(|to| assert!(to.x.abs() <= 400.0 && to.y.abs() <= 400.0, "{to:?}"))
        .count();
    assert!((1_150..1_250).contains(&shooed), "{shooed}");
    let stays = (0..1300)
        .filter(|_| child(&kid, home, (hero, false, true), true, &mut rng) == Child::Stays)
        .count();
    assert!((1_150..1_250).contains(&stays), "{stays}");
}

#[test]
fn a_townsperson_runs_700_from_its_threat() {
    let mut rng = Rng::of(50, 39, 10);
    let (here, goblin) = (Spot::default(), at(500.0, 0.0));
    for _ in 0..50 {
        let to = runs_from(here, goblin, &mut rng);
        assert!(
            (to.x + 700.0).abs() <= 100.0 && to.y.abs() <= 100.0,
            "{to:?}"
        );
    }
}

#[test]
fn a_townsperson_follows_its_partner_and_meets_it() {
    let here = at(1000.0, 500.0);
    let partner = |d: f32| at(1000.0 + d, 500.0);
    assert_eq!(follow(here, partner(950.0), (false, false)), Why::GoesBack);
    assert_eq!(follow(here, partner(900.0), (false, false)), Why::Follows);
    assert_eq!(follow(here, partner(500.0), (false, false)), Why::Follows);
    assert_eq!(follow(here, partner(241.0), (false, false)), Why::Follows);
    assert_eq!(follow(here, partner(240.0), (false, false)), Why::Forgets);
    assert_eq!(follow(here, partner(220.0), (false, false)), Why::Forgets);
    assert_eq!(follow(here, partner(200.0), (false, false)), Why::Forgets);
    assert_eq!(follow(here, partner(199.0), (false, false)), Why::Meets);
    assert_eq!(follow(here, partner(150.0), (false, false)), Why::Meets);
    assert_eq!(
        follow(here, partner(149.0), (false, false)),
        Why::StepsOffThenMeets
    );
    assert_eq!(
        follow(here, partner(81.0), (false, false)),
        Why::StepsOffThenMeets
    );
    assert_eq!(follow(here, partner(80.0), (false, false)), Why::StepsOff);
    assert_eq!(follow(here, partner(60.0), (false, false)), Why::StepsOff);
    // The hero is never left behind for its distance.
    assert_eq!(follow(here, partner(950.0), (true, false)), Why::Follows);
    assert_eq!(follow(here, partner(220.0), (true, false)), Why::Forgets);
}

#[test]
fn a_townsperson_in_danger_stands_beyond_500_from_its_partner_and_steps_off_at_whole_radians() {
    // docs/re/ai.md, "Partners"; docs/decisions/ai.md, "A follower of a creature partner in
    // danger stands" (#5657, #5659, #5661, #5662).
    use crate::spawning::Script;
    let here = at(1000.0, 500.0);
    let partner = |d: f32| at(1000.0 + d, 500.0);
    // In danger: the hero's nearest hostile below 300 from the hero, or its partner fighting.
    assert!(in_danger(Some(299.0), false) && !in_danger(Some(300.0), false));
    assert!(!in_danger(None, false) && in_danger(None, true));
    // In danger beyond 500 both stand; within 500 a creature partner stands except at meeting
    // distance, while a player partner runs off at 200..=240 and follows/steps off otherwise.
    assert_eq!(follow(here, partner(501.0), (false, true)), Why::Stands);
    assert_eq!(follow(here, partner(501.0), (true, true)), Why::Stands);
    assert_eq!(follow(here, partner(500.0), (false, true)), Why::Stands);
    assert_eq!(follow(here, partner(220.0), (false, true)), Why::Stands);
    assert_eq!(follow(here, partner(199.0), (false, true)), Why::Meets);
    assert_eq!(follow(here, partner(150.0), (false, true)), Why::Meets);
    assert_eq!(
        follow(here, partner(149.0), (false, true)),
        Why::StepsOffThenMeets
    );
    assert_eq!(follow(here, partner(80.0), (false, true)), Why::Stands);
    assert_eq!(follow(here, partner(500.0), (true, true)), Why::Follows);
    assert_eq!(follow(here, partner(241.0), (true, true)), Why::Follows);
    assert_eq!(follow(here, partner(240.0), (true, true)), Why::Flees);
    assert_eq!(follow(here, partner(200.0), (true, true)), Why::Flees);
    assert_eq!(follow(here, partner(199.0), (true, true)), Why::Meets);
    assert_eq!(
        follow(here, partner(120.0), (true, true)),
        Why::StepsOffThenMeets
    );
    assert_eq!(follow(here, partner(80.0), (true, true)), Why::StepsOff);
    assert_eq!(follow(here, partner(600.0), (false, false)), Why::Follows);
    // Playing a clip once (`follow_clip`, `0x4EF4BD`, #5659): skips step 7, keeps danger & meeting.
    assert_eq!(
        follow_clip(here, partner(300.0), (false, false)),
        Why::Forgets
    );
    assert_eq!(
        follow_clip(here, partner(80.0), (false, false)),
        Why::Forgets
    );
    assert_eq!(follow_clip(here, partner(81.0), (false, false)), Why::Meets);
    assert_eq!(
        follow_clip(here, partner(199.0), (false, false)),
        Why::Meets
    );
    assert_eq!(
        follow_clip(here, partner(200.0), (false, false)),
        Why::Forgets
    );
    assert_eq!(follow_clip(here, partner(501.0), (true, true)), Why::Stands);
    assert_eq!(follow_clip(here, partner(500.0), (true, true)), Why::Flees);
    assert_eq!(
        follow_clip(here, partner(500.0), (false, true)),
        Why::Stands
    );
    assert_eq!(follow_clip(here, partner(120.0), (true, true)), Why::Meets);
    // Step-off floor (`step_off_floor`, `0x4EF63C`, #5661): 0 on ground (no roll), `0..=f` upstairs.
    assert_eq!(step_off_floor(0, &mut Script::new(vec![])), 0);
    assert_eq!(step_off_floor(2, &mut Script::new(vec![0])), 0);
    assert_eq!(step_off_floor(2, &mut Script::new(vec![2])), 2);
    assert_eq!(step_off_floor(2, &mut Script::new(vec![3])), 0);
    // Out of danger it walks up to a creature at 900 and goes back from one beyond, its distance
    // taken from wherever it stands.
    assert_eq!(follow(here, partner(900.0), (false, false)), Why::Follows);
    let off = at(1000.0, 1000.0);
    assert_eq!(
        follow(off, at(1100.0, 1000.0), (false, false)),
        Why::StepsOffThenMeets
    );
    assert_eq!(
        follow(off, at(1950.0, 1000.0), (false, false)),
        Why::GoesBack
    );
    // Walking after the hero, it forgets her from 1,380.
    assert!(!forgets_on_its_way(1379.0) && forgets_on_its_way(1380.0));
    // Walking, it is re-aimed at its partner farther than 270, rounded, after the hero but while a
    // hostile lies below 300 from her.
    assert!(!partner_reaimed(off, at(1270.4, 1000.0), false, None));
    assert!(partner_reaimed(here, partner(270.6), false, Some(100.0)));
    assert!(partner_reaimed(here, partner(900.0), true, Some(300.0)));
    assert!(!partner_reaimed(here, partner(900.0), true, Some(299.0)));
    // Its step-off's points: at angles of whole radians below 361, truncated toward 0, the first
    // that it reaches.
    struct Angles(Vec<u32>);
    impl crate::spawning::Dice for Angles {
        fn below(&mut self, n: u32) -> u32 {
            assert_eq!(n, 361);
            self.0.remove(0)
        }
    }
    let from = at(1000.5, -1000.5);
    let mut tried = Vec::new();
    let mut dice = Angles(vec![0, 2, 3]);
    let to = steps_off(from, &mut dice, |to| {
        tried.push(to);
        tried.len() == 3
    });
    assert_eq!(to, Some(at(782.0, -969.0)));
    assert_eq!(tried[..2], [at(1220.0, -1000.0), at(908.0, -800.0)]);
    // None reached in its ten tries.
    let mut dice = Angles(vec![5; 10]);
    assert_eq!(steps_off(from, &mut dice, |_| false), None);
    assert!(dice.0.is_empty());
}

#[test]
fn a_child_of_the_townsfolk_keeps_to_the_settlements() {
    // docs/re/ai.md, "Partners": a child of the flag 8 alone, `0x8000` not taken for it.
    let mind = |flags, creature| {
        Mind::new(
            Spot::default(),
            flags,
            (true, true),
            None,
            SPEEDS,
            (creature, 3),
        )
    };
    assert!(mind(TOWNSFOLK, 229).keeps_to_settlements());
    assert!(mind(TOWNSFOLK, 705).keeps_to_settlements());
    assert!(!mind(TOWNSFOLK_TOO, 705).keeps_to_settlements());
    assert!(!mind(CITIZEN, 229).keeps_to_settlements());
    assert!(!mind(TOWNSFOLK, 640).keeps_to_settlements());
}

#[test]
fn a_stroll_and_a_parting_come_in_one_tick_of_101_and_of_6() {
    let mut rng = Rng::of(0, 0, 3);
    let home = at(1000.0, 1000.0);
    let mut rabbit = Mind::new(home, of_type(516), (true, false), None, SPEEDS, (516, 6));
    // 10,000 ticks, about 99 strolls standing alone, and about 1,667 partings crowded.
    let strolls = (0..10_000)
        .filter(|_| {
            rabbit
                .behaves(home, None, (false, None, false), &mut rng)
                .is_some()
        })
        .count();
    assert!((70..130).contains(&strolls), "{strolls}");
    let mut farmer = Mind::new(home, TOWNSFOLK, (true, true), None, SPEEDS, (640, 3));
    let crowded_ground = Parting {
        crowded: true,
        on_ground: true,
        ..Parting::default()
    };
    let alone_ground = Parting {
        crowded: false,
        on_ground: true,
        ..Parting::default()
    };
    let parts = (0..10_000)
        .filter(|_| farmer.parts(home, crowded_ground, &mut rng).is_some())
        .count();
    assert!((1_500..1_850).contains(&parts), "{parts}");
    assert!((0..100).all(|_| farmer.parts(home, alone_ground, &mut rng).is_none()));
    assert!(!farmer.flying);
    // A crow takes its flight to part on the ground (`0x545D36`), on a floor not; crowded
    // or not, it takes none where it does not part.
    let crow = || {
        let mut crow = Mind::new(home, of_type(513), (true, false), None, SPEEDS, (513, 6));
        crow.flies = true;
        crow
    };
    let mut aloft = crow();
    while aloft.parts(home, crowded_ground, &mut rng).is_none() {
        assert!(!aloft.flying);
    }
    assert!(aloft.flying);
    let mut indoors = crow();
    let crowded_floor = Parting {
        crowded: true,
        on_ground: false,
        ..Parting::default()
    };
    while indoors.parts(home, crowded_floor, &mut rng).is_none() {}
    assert!(!indoors.flying);
    let mut alone = crow();
    assert!((0..100).all(|_| alone.parts(home, alone_ground, &mut rng).is_none()));
    assert!(!alone.flying);
}

#[test]
fn the_waters_crab_and_fish_take_no_behaviour() {
    let mut rng = Rng::of(0, 0, 3);
    let home = at(1000.0, 1000.0);
    let hero = Some(at(1020.0, 1000.0));
    for creature in [163, 164, 165, 166] {
        assert!(still(creature));
        // Made by the waters as by an `Enter` function, of class 6: the loose farm animals'
        // flag, which it keeps, and no stroll, no step away, crowded or not.
        let mut fish = Mind::new(home, 0, (true, false), None, SPEEDS, (creature, 6));
        assert_eq!(fish.flags, FARM_LOOSE);
        assert!((0..1_000).all(|_| {
            fish.behaves(home, hero, (true, None, false), &mut rng)
                .is_none()
                && fish
                    .behaves(home, None, (false, None, false), &mut rng)
                    .is_none()
        }));
    }
    // A chicken of the same flag steps away from the hero.
    assert!(!still(560) && !still(167) && !still(162));
    let mut chicken = Mind::new(home, 0, (true, false), None, SPEEDS, (560, 6));
    assert!(
        chicken
            .behaves(home, hero, (false, None, false), &mut rng)
            .is_some()
    );
}

#[test]
fn the_idle_action_steps_about_home_or_turns_about_the_hero() {
    let hero = at(1000.0, 1000.0);
    let here = at(1500.0, 1000.0);
    let mut rng = Rng::of(48, 39, 1);
    let script = Mind::new(at(1480.0, 990.0), 0x1, (false, true), None, SPEEDS, (0, 0));
    let fill = Mind::new(here, 0x1, (true, false), None, SPEEDS, (0, 0));
    let (mut steps, mut homes, mut fidgets) = (0, 0, 0);
    let step = |mind: &Mind, rng: &mut Rng| match idle_action(mind, (here, hero), false, rng) {
        Some(Idle::Step(target)) => Some(target),
        _ => None,
    };
    for _ in 0..2000 {
        if let Some(Idle::Fidget(_)) = idle_action(&script, (here, hero), false, &mut rng) {
            fidgets += 1;
        }
        if let Some(target) = step(&script, &mut rng) {
            if target == script.home {
                homes += 1;
            } else {
                let d = target - here;
                assert!(d.x.abs() <= 150.0 && d.y.abs() <= 150.0, "{d:?}");
                steps += 1;
            }
        }
        // An `Enter` function's creature keeps its distance from the hero.
        if let Some(target) = step(&fill, &mut rng) {
            let (before, after) = ((here - hero).length(), (target - hero).length());
            assert!((before - after).abs() < 0.01, "{before} {after}");
        }
    }
    // A step in about 22 % of the actions, home in a quarter of them; a fidget in a tenth.
    assert!((350..550).contains(&(steps + homes)), "{steps} {homes}");
    assert!(homes > 50 && homes < steps, "{steps} {homes}");
    assert!((130..270).contains(&fidgets), "{fidgets}");
}

#[test]
fn a_creature_riding_and_a_black_horse_take_no_idle_action_before_its_rolls() {
    let (hero, here) = (at(1000.0, 1000.0), at(1500.0, 1000.0));
    let mut rider = Mind::new(here, 0x1, (false, true), None, SPEEDS, (BLACK_RIDER, 5));
    rider.rides = true;
    let horse = Mind::new(here, 0x1, (false, true), None, SPEEDS, (BLACK_HORSE, 0));
    let (mut rng, mut fresh) = (Rng::of(48, 22, 1), Rng::of(48, 22, 1));
    for _ in 0..500 {
        assert!(idle_action(&rider, (here, hero), false, &mut rng).is_none());
        assert!(idle_action(&horse, (here, hero), false, &mut rng).is_none());
    }
    // No roll taken: the dice go on as fresh ones.
    assert_eq!(
        [(); 8].map(|()| rng.below(1000)),
        [(); 8].map(|()| fresh.below(1000))
    );
    // On foot the rider fidgets and steps again, as any other creature.
    rider.rides = false;
    let acts = (0..500)
        .filter(|_| idle_action(&rider, (here, hero), false, &mut rng).is_some())
        .count();
    assert!((50..250).contains(&acts), "{acts}");
}

#[test]
fn a_creature_of_the_tag_0x74_and_a_named_one_take_no_idle_action_before_its_rolls() {
    // docs/re/ai.md, "The idle action", the gates 5 and 6: neither steps, fidgets nor raises its
    // group's alarm while a fellow fights; one whose key is its type's acts as any other.
    let (hero, here) = (at(1000.0, 1000.0), at(1500.0, 1000.0));
    let stays = Mind::new(here, 0x1 | STAYS, (true, false), Some(4), SPEEDS, (279, 14));
    let mut named = Mind::new(here, 0x1, (true, false), Some(4), SPEEDS, (279, 14));
    named.named = true;
    let (mut rng, mut fresh) = (Rng::of(48, 38, 1), Rng::of(48, 38, 1));
    for _ in 0..500 {
        for mind in [&stays, &named] {
            assert!(idle_action(mind, (here, hero), false, &mut rng).is_none());
            assert!(idle_action(mind, (here, hero), true, &mut rng).is_none());
        }
    }
    // No roll taken: the dice go on as fresh ones.
    assert_eq!(
        [(); 8].map(|()| rng.below(1000)),
        [(); 8].map(|()| fresh.below(1000))
    );
    named.named = false;
    assert_eq!(
        idle_action(&named, (here, hero), true, &mut rng),
        Some(Idle::Alarm)
    );
    let acts = (0..500)
        .filter(|_| idle_action(&named, (here, hero), false, &mut rng).is_some())
        .count();
    assert!((50..250).contains(&acts), "{acts}");
}

#[test]
fn a_confused_creature_takes_no_idle_action_before_its_rolls_nor_its_groups_alarm() {
    // docs/re/ai.md, "The idle action", item 2 (`0x54EA6E`, #5454): the effect 13's bit.
    let (hero, here) = (at(1000.0, 1000.0), at(1500.0, 1000.0));
    let mut confused = Mind::new(here, 0x1, (true, false), Some(5000), SPEEDS, (640, 3));
    confused.confused = true;
    let (mut rng, mut fresh) = (Rng::of(48, 54, 1), Rng::of(48, 54, 1));
    for _ in 0..1000 {
        assert!(idle_action(&confused, (here, hero), false, &mut rng).is_none());
        // Its gate comes before the group's alarm.
        assert!(idle_action(&confused, (here, hero), true, &mut rng).is_none());
    }
    // No roll taken: the dice go on as fresh ones.
    assert_eq!(
        [(); 8].map(|()| rng.below(1000)),
        [(); 8].map(|()| fresh.below(1000))
    );
    // Its confusion over, it fidgets and steps again, and raises the alarm.
    confused.confused = false;
    let acts = (0..1000)
        .filter(|_| idle_action(&confused, (here, hero), false, &mut rng).is_some())
        .count();
    assert!((100..500).contains(&acts), "{acts}");
    assert_eq!(
        idle_action(&confused, (here, hero), true, &mut rng),
        Some(Idle::Alarm)
    );
}

#[test]
fn a_standing_member_raises_its_groups_alarm_while_a_fellow_fights_in_its_idle_actions_stead() {
    // docs/re/ai.md, "The idle action" (`0x54EAEB`–`0x54EB1E`).
    let (hero, here) = (at(1000.0, 1000.0), at(1500.0, 1000.0));
    let member = Mind::new(here, 0x1, (true, false), Some(5000), SPEEDS, (640, 3));
    let (mut rng, mut fresh) = (Rng::of(48, 38, 4), Rng::of(48, 38, 4));
    for _ in 0..200 {
        let action = idle_action(&member, (here, hero), true, &mut rng);
        assert_eq!(action, Some(Idle::Alarm));
    }
    // No roll taken: the dice go on as fresh ones.
    assert_eq!(
        [(); 8].map(|()| rng.below(1000)),
        [(); 8].map(|()| fresh.below(1000))
    );
    // No fellow that fights, or no group: its rolls, a step or a fidget now and then.
    let alone = Mind::new(here, 0x1, (true, false), None, SPEEDS, (640, 3));
    for (mind, fights) in [(&member, false), (&alone, true)] {
        let acts: Vec<Idle> = (0..200)
            .filter_map(|_| idle_action(mind, (here, hero), fights, &mut rng))
            .collect();
        assert!(!acts.is_empty() && !acts.contains(&Idle::Alarm), "{acts:?}");
    }
    // A rider on its horse returns before the alarm.
    let mut rider = Mind::new(
        here,
        0x1,
        (false, true),
        Some(5000),
        SPEEDS,
        (BLACK_RIDER, 5),
    );
    rider.rides = true;
    assert!(idle_action(&rider, (here, hero), true, &mut rng).is_none());
    // Through its thought, the hero walking 600 off, whose look wakes it not: the alarm in its
    // idle action's stead, no target taken up, neither a step nor a fidget.
    let mut standing = Mind::new(
        Spot::default(),
        0x1,
        (true, false),
        Some(5000),
        SPEEDS,
        (640, 3),
    );
    let senses = Senses {
        fellow_fights: true,
        followed: false,
        settled: Settled::default(),
        ..sensing(600.0, 0.0, (true, true, false))
    };
    for _ in 0..60 {
        let thought = standing.think(&senses, |_| true, || false, |_| true, &mut rng);
        assert!(thought.alarm && !thought.attacks, "{thought:?}");
        assert!(
            thought.step.is_none() && thought.fidget.is_none(),
            "{thought:?}"
        );
        assert!(!standing.fighting());
    }
    // The hero out of its range, or itself walking or its strike or shot playing: no idle action,
    // no alarm.
    for senses in [
        Senses {
            fellow_fights: true,
            followed: false,
            settled: Settled::default(),
            ..sensing(RANGE, 0.0, (true, false, false))
        },
        Senses {
            walking: true,
            ..senses
        },
    ] {
        let thought = standing.think(&senses, |_| true, || false, |_| true, &mut rng);
        assert!(!thought.alarm, "{senses:?}");
    }
}

#[test]
fn the_heros_look_wakes_and_gives_the_idle_action_as_far_as_it_lists() {
    // docs/decisions/fight.md, "The hero's look reaches a fixed 2,625": the hero standing 2,000
    // off, not held, beyond the hostile one's gate.
    let mut rng = Rng::of(48, 38, 4);
    let mut member = Mind::new(
        Spot::default(),
        0x1,
        (true, false),
        Some(5000),
        SPEEDS,
        (640, 3),
    );
    let senses = Senses {
        fellow_fights: true,
        followed: false,
        settled: Settled::default(),
        ..sensing(2_000.0, 0.0, (true, false, false))
    };
    let thought = member.think(&senses, |_| true, || false, |_| true, &mut rng);
    assert!(thought.alarm, "{thought:?}");
    assert!(look_wakes(false, (0, false), 2_000.0, (false, false, true)));
}

#[test]
fn a_woman_slaps_her_partner_in_one_meeting_of_eleven_from_100_to_140() {
    let mut rng = Rng::of(50, 39, 4);
    let home = Spot::default();
    let mut woman = Mind::new(home, TOWNSFOLK, (true, false), None, SPEEDS, (100, 3));
    woman.woman = true;
    let man = Mind::new(home, TOWNSFOLK, (true, false), None, SPEEDS, (101, 3));
    let slaps = |mind: &Mind, distance: f32, rng: &mut Rng| {
        (0..1100).filter(|_| mind.slaps(distance, rng)).count()
    };
    assert!((60..140).contains(&slaps(&woman, 120.0, &mut rng)));
    assert_eq!(slaps(&woman, 100.0, &mut rng), 0);
    assert_eq!(slaps(&woman, 140.0, &mut rng), 0);
    assert_eq!(slaps(&man, 120.0, &mut rng), 0);
}

#[test]
fn a_fidget_tries_the_models_fun_clips_in_turn_else_its_attack() {
    let mut rng = Rng::of(48, 39, 3);
    // Without a fun clip, its attack's always.
    assert!((0..200).all(|_| fidget(0, &mut rng) == Fidget::Attack));
    // With the slots 181 and 185: half the attack's and a quarter more where neither is
    // taken; of the fun ones, the earlier taken twice as often as the later.
    let fun = (1 << 1) | (1 << 5);
    let (mut attack, mut first, mut second) = (0, 0, 0);
    for _ in 0..4000 {
        match fidget(fun, &mut rng) {
            Fidget::Attack => attack += 1,
            Fidget::Fun(181) => first += 1,
            Fidget::Fun(185) => second += 1,
            other => panic!("{other:?}"),
        }
    }
    assert!((2300..2700).contains(&attack), "{attack}");
    assert!((800..1200).contains(&first), "{first}");
    assert!((350..650).contains(&second), "{second}");
}

#[test]
fn a_point_turns_about_the_vertical_as_the_worlds_do() {
    // A quarter turn takes the grid's x to its −y, and its y to its x.
    let x = Spot::new(1.0, 0.0).turned(90.0);
    let y = Spot::new(0.0, 1.0).turned(90.0);
    assert!((x - at(0.0, -1.0)).length() < 1e-6, "{x:?}");
    assert!((y - at(1.0, 0.0)).length() < 1e-6, "{y:?}");
    assert_eq!(Spot::default().unit(), Spot::default());
}

#[test]
fn a_chain_of_shots_grows_by_a_tenth_up_to_1_7_and_falls_back_in_melee() {
    let mut chain = Chain::default();
    assert_eq!(chain.factor, 1.0);
    chain.raise();
    assert!((chain.factor - 1.1).abs() < 1e-6);
    for _ in 0..10 {
        chain.raise();
    }
    // Seven raises, the last from just below 1.7 to just above it.
    assert!((chain.factor - 1.7).abs() < 1e-5, "{}", chain.factor);
    chain.reset();
    assert_eq!(chain.factor, 1.0);
}

#[test]
fn a_call_to_fight_in_mid_shot_raises_the_chain_once_until_the_next_update() {
    let mut mind = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (75, 2));
    mind.group = Some(4);
    assert!(!mind.called_mid_shot(5));
    assert!(mind.called_mid_shot(4));
    assert!(!mind.called_mid_shot(4));
    assert!((mind.chain() - 1.1).abs() < 1e-6);
    mind.begins_update(false);
    assert!(mind.called_mid_shot(4));
    assert!((mind.chain() - 1.2).abs() < 1e-6);
    // A strike's end sets it back.
    mind.ends_strike(true, &mut crate::spawning::Script::new(vec![0]));
    assert_eq!(mind.chain(), 1.0);
}

#[test]
fn a_strike_of_a_marks_bit_0x80_in_mid_shot_raises_the_chain_once_until_the_next_update() {
    // No group needed: the bat's strike at an archer alone.
    let mut mind = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (75, 2));
    assert!(mind.struck_mid_shot());
    assert!(!mind.struck_mid_shot());
    assert!((mind.chain() - 1.1).abs() < 1e-6);
    // A group's call in the same update finds it raised already.
    mind.group = Some(4);
    assert!(!mind.called_mid_shot(4));
    mind.begins_update(false);
    assert!(mind.struck_mid_shot());
    assert!((mind.chain() - 1.2).abs() < 1e-6);
}

#[test]
fn the_sides_make_two_creatures_hostile_by_the_table_and_the_spider() {
    // A peaceful creature of a side friendly to the heroes, 3 or 7, and a hostile one of 2 are
    // hostile both ways; two of a side are friends, as are the sides 0 and 6 of every side but
    // 13.
    for peaceful in [3, 7] {
        assert!(hostile(peaceful, 689, 2, 537) && hostile(2, 537, peaceful, 689));
    }
    assert!(!hostile(2, 76, 2, 537) && !hostile(3, 689, 3, 297));
    assert!(!hostile(6, 512, 2, 76) && !hostile(2, 76, 0, 0));
    assert!((0..16).all(|side| hostile(13, 0, side, 0)));
    // The medium spider is hostile to every creature but its own and the types 99 and 109,
    // and they to it, whatever their sides.
    assert!(hostile(2, 75, 2, 76) && hostile(2, 76, 2, 75));
    assert!(!hostile(2, 75, 2, 75) && !hostile(2, 99, 2, 75) && !hostile(2, 75, 2, 109));
    // The heroes' hostility is the same table's.
    assert_eq!(hostile_to_heroes(2, 76), hostile(2, 76, HEROES, 0));
    assert!(hostile_to_heroes(6, 75) && !hostile_to_heroes(3, 689));
}

#[test]
fn a_creature_turned_over_takes_the_nearest_of_the_heros_hostiles_within_1000() {
    let seen = |distance| Listed {
        creature: 76,
        class: 8,
        hostile: false,
        distance,
    };
    let foe = |x| Foe {
        at: at(x, 0.0),
        takes_on: false,
        size: SIZE,
        creature: GOBLIN,
        side: FIGHTERS,
        fights: true,
        marked: false,
        hero: false,
    };
    // The nearest of those nearer than 1,000, whatever their order; none beyond.
    let listed = [
        (foe(900.0), seen(900.0)),
        (foe(300.0), seen(300.0)),
        (foe(1_200.0), seen(1_200.0)),
    ];
    assert_eq!(turned_foe(&listed), Some(1));
    assert_eq!(turned_foe(&listed[2..]), None);
    assert_eq!(turned_foe(&[]), None);
    // Nearer than 1,000: one at 1,000 is not taken.
    assert_eq!(turned_foe(&[(foe(1_000.0), seen(1_000.0))]), None);
    // A goblin turned over by the effect 14, the hero seen near it, takes that foe at its
    // first look and fights it, its index after the fighters' (#3976).
    let mut goblin = Mind::new(at(0.0, 0.0), 0x1, (false, true), None, SPEEDS, (76, 2));
    goblin.turned = true;
    assert!(!goblin.hostile());
    let senses = Senses {
        dt: 0.1,
        seen: true,
        here: Spot::default(),
        hero: at(200.0, 0.0),
        hero_moves: false,
        hero_held: false,
        looked_held: false,
        hero_idle: true,
        takes_on: true,
        walking: false,
        striking: false,
        hero_down: false,
        sliding: false,
        flight: false,
        hero_size: SIZE,
        foes: &[foe(50.0)],
        listed: &listed,
        own: 0.0,
        ranked: false,
        fellow_fights: false,
        followed: false,
        settled: Settled::default(),
    };
    let thought = goblin.think(&senses, |_| true, || true, |_| true, &mut Rng::of(1, 2, 3));
    assert!(thought.attacks && goblin.fighting);
    assert_eq!(thought.foe, Some(1 + 1));
    // Its flags' bit 0 is gone for good, as the behaviours' (`0x40001` to `0x40000`).
    assert_eq!(goblin.flags, 0);
    // From its idle state's thought, three ticks to its first walk or strike (#4300).
    let up = |mind: &mut Mind| (0..3).map(|_| mind.takes_up()).collect::<Vec<_>>();
    assert_eq!(
        up(&mut goblin),
        [TakeUp::Waits, TakeUp::Waits, TakeUp::Decides]
    );
    assert_eq!(goblin.takes_up(), TakeUp::Acts);
    // With none of the hero's hostiles near it, it takes none.
    let mut alone = Mind::new(at(0.0, 0.0), 0x1, (false, true), None, SPEEDS, (76, 2));
    alone.turned = true;
    let far = Senses {
        listed: &listed[2..],
        ..senses
    };
    let thought = alone.think(&far, |_| true, || true, |_| true, &mut Rng::of(1, 2, 3));
    assert!(!thought.attacks && !alone.fighting);
    // So it waits for one, and goes at the one it finds a tick sooner.
    let thought = alone.think(&senses, |_| true, || true, |_| true, &mut Rng::of(1, 2, 3));
    assert!(thought.attacks && alone.fighting);
    assert_eq!(
        up(&mut alone),
        [TakeUp::Waits, TakeUp::Decides, TakeUp::Acts]
    );
    // Its sides turned back meanwhile, it waits for none.
    let mut back = Mind::new(at(0.0, 0.0), 0x1, (false, true), None, SPEEDS, (76, 2));
    back.turned = true;
    back.think(&far, |_| true, || true, |_| true, &mut Rng::of(1, 2, 3));
    back.turned = false;
    let unseen = Senses { seen: false, ..far };
    back.think(&unseen, |_| true, || true, |_| true, &mut Rng::of(1, 2, 3));
    back.turned = true;
    let thought = back.think(&senses, |_| true, || true, |_| true, &mut Rng::of(1, 2, 3));
    assert!(thought.attacks);
    assert_eq!(
        up(&mut back),
        [TakeUp::Waits, TakeUp::Waits, TakeUp::Decides]
    );
}

#[test]
fn a_goblin_changed_into_a_chicken_stays_hostile_and_fights_not() {
    // A chicken (544, class 6) standing in for a goblin of the side 8 (#4057).
    let mut chicken = Mind::new(at(0.0, 0.0), 0x10, (false, true), None, SPEEDS, (544, 6));
    chicken.changed(8);
    assert!(chicken.hostile());
    assert_eq!((chicken.flags, chicken.side), (FARM_LOOSE, 8));
    // The hero seen beside it, it never comes at her, where a goblin does.
    let senses = Senses {
        dt: 0.5,
        seen: true,
        here: Spot::default(),
        hero: at(100.0, 0.0),
        hero_moves: false,
        hero_held: false,
        looked_held: false,
        hero_idle: true,
        takes_on: true,
        walking: false,
        striking: false,
        hero_down: false,
        sliding: false,
        flight: false,
        hero_size: SIZE,
        foes: &[],
        listed: &[],
        own: 0.0,
        ranked: false,
        fellow_fights: false,
        followed: false,
        settled: Settled::default(),
    };
    let mut rng = Rng::of(30, 73, 1);
    let attacks = |mind: &mut Mind, rng: &mut Rng| {
        (0..400).any(|_| {
            mind.think(&senses, |_| true, || true, |_| true, rng)
                .attacks
        })
    };
    assert!(!attacks(&mut chicken, &mut rng) && !chicken.fighting);
    let mut goblin = Mind::new(at(0.0, 0.0), 0x1, (false, true), None, SPEEDS, (76, 8));
    assert!(attacks(&mut goblin, &mut rng));
}

#[test]
fn a_hostile_guard_of_a_fill_stands_on_guard_where_it_would_step() {
    let senses = Senses {
        dt: 0.1,
        seen: true,
        here: Spot::default(),
        hero: at(1_000.0, 0.0),
        hero_moves: false,
        hero_held: false,
        looked_held: false,
        hero_idle: true,
        takes_on: true,
        walking: false,
        striking: false,
        hero_down: false,
        sliding: false,
        flight: false,
        hero_size: SIZE,
        foes: &[],
        listed: &[],
        own: 0.0,
        ranked: false,
        fellow_fights: false,
        followed: false,
        settled: Settled::default(),
    };
    // A plain hostile one steps about, beyond its wake's reach.
    let mut rng = Rng::of(30, 73, 1);
    let mut plain = Mind::new(at(0.0, 0.0), 0x1, (false, true), None, SPEEDS, (32, 2));
    let stepped = (0..400).any(|_| {
        plain
            .think(&senses, |_| true, || true, |_| true, &mut rng)
            .step
            .is_some()
    });
    assert!(stepped && !plain.on_guard());
    // A fill's skeleton of the word `0x4001` stands on guard instead, its home moved, and
    // thinks nothing more there (#3073).
    let mut rng = Rng::of(30, 73, 1);
    let mut guard = Mind::new(at(0.0, 0.0), 0x4001, (false, true), None, SPEEDS, (32, 2));
    let mut steps = 0;
    for _ in 0..400 {
        steps += usize::from(
            guard
                .think(&senses, |_| true, || true, |_| true, &mut rng)
                .step
                .is_some(),
        );
        if guard.on_guard() {
            break;
        }
    }
    assert!(guard.on_guard() && steps == 0 && guard.home != at(0.0, 0.0));
    let near = Senses {
        hero: at(100.0, 0.0),
        ..senses
    };
    let thought = guard.think(&near, |_| true, || true, |_| true, &mut rng);
    assert!(!thought.attacks && thought.step.is_none() && !guard.fighting());
    // A foe within 500 takes it into its fight.
    assert!(guard.guards(Spot::default(), at(400.0, 0.0)) && !guard.on_guard());
    // Fighting, or of no guards' mode, it does not; one of the mode does whatever its side, a
    // peaceful one's step taking it awake to its behaviour (`0x4EE1A4`).
    assert!(!guard.guards_instead() && !plain.guards_instead());
    let mut peaceful = on_guard();
    peaceful.active = false;
    assert!(!peaceful.hostile() && peaceful.guards_instead() && peaceful.active);
    assert!(!peaceful.on_guard());
}

#[test]
fn a_guard_far_from_the_hero_goes_dormant_its_timer_set_back_by_the_distance_and_a_roll() {
    // docs/re/ai.md, "A behaviour's far dormancy" (`0x4EF97D`–`0x4EFA26`).
    let mut rng = Rng::of(50, 39, 6);
    let guard = || {
        let mut guard = Mind::new(
            Spot::default(),
            0x4001,
            (false, true),
            None,
            SPEEDS,
            (32, 2),
        );
        guard.active = true;
        guard
    };
    // Within 1,500, the distance rounded, it stays awake; one dormant, or of no guards' mode,
    // is not taken.
    let mut near = guard();
    assert!(!near.guards_far(1_500.4, &mut rng) && near.active);
    let mut dormant = guard();
    dormant.active = false;
    assert!(!dormant.guards_far(1_600.0, &mut rng));
    let mut plain = Mind::new(Spot::default(), 0x1, (false, true), None, SPEEDS, (32, 2));
    plain.active = true;
    assert!(!plain.guards_far(1_600.0, &mut rng) && plain.active);
    // Farther, its count is its period less the whole 250s of the distance, plus a third of a
    // roll from 1 to 10.
    for distance in [1_500.6, 1_749.0, 2_000.0] {
        let mut far = guard();
        let roll = f32::from(u16::try_from(rng.clone().below(10)).unwrap()) + 1.0;
        assert!(far.guards_far(distance, &mut rng) && !far.active);
        let whole = (distance.round() / 250.0).floor();
        assert_eq!(far.clock, far.period - whole + roll * FAR_ROLL_SHARE);
        // So the timer of a hostile one, its wake at its making taken, wakes it once that much is
        // counted.
        far.awake = false;
        let fires = whole - roll * FAR_ROLL_SHARE;
        let mut counted = 0.0;
        while !far.awake && counted < 10.0 {
            far.run_timer(0.05, (false, false), &mut rng);
            counted += 0.05;
        }
        assert!(
            (counted - fires).abs() < 0.1,
            "{distance}: {counted} against {fires}"
        );
    }
}

#[test]
fn a_guard_of_an_enter_groups_step_moves_its_group_and_a_lone_one_its_home() {
    // docs/re/ai.md, "The idle action": the step of an `Enter` function's member sends its whole
    // group (`0x54F2AE`), itself among them, whose guards' mode then takes its behaviour.
    let senses = Senses {
        dt: 0.1,
        ..sensing(1_000.0, 0.1, (true, false, false))
    };
    let first_step = |mind: &mut Mind| {
        let mut rng = Rng::of(30, 73, 1);
        (0..400).find_map(|_| {
            mind.think(&senses, |_| true, || true, |_| true, &mut rng)
                .step
        })
    };
    let mut member = Mind::new(at(0.0, 0.0), 0x4001, (true, true), Some(9), SPEEDS, (32, 2));
    assert!(first_step(&mut member).is_some());
    assert!(!member.on_guard() && member.home == at(0.0, 0.0));
    let mut lone = Mind::new(at(0.0, 0.0), 0x4001, (true, true), None, SPEEDS, (32, 2));
    assert_eq!(first_step(&mut lone), None);
    assert!(lone.on_guard() && lone.home != at(0.0, 0.0));
}

#[test]
fn an_order_to_walk_takes_a_creature_from_its_way_to_a_door() {
    // docs/re/ai.md, "An order to walk: the event 4", its step 8.
    let mut mind = Mind::new(at(0.0, 0.0), 0x1, (true, false), Some(9), SPEEDS, (32, 2));
    mind.to_door = true;
    mind.takes_order();
    assert!(!mind.to_door());
}

/// A guard of the start's kind, peaceful on the side 7, awake by its behaviour.
fn on_guard() -> Mind {
    let mut guard = Mind::new(
        Spot::default(),
        0x4000,
        (false, true),
        None,
        SPEEDS,
        (689, 14),
    );
    guard.side = 7;
    guard.active = true;
    guard
}

#[test]
fn a_hostile_guard_without_the_flags_bit_0_takes_its_behaviour_and_wakes_at_its_alarm() {
    let mut rng = Rng::of(22, 55, 2);
    // A bear of the start, `CreateNPC`'s mode `0x4000` with the tag `0x08`: hostile on the
    // side 14, its flags word the mode alone, in a group.
    let mut bear = Mind::new(
        at(0.0, 0.0),
        0x4000,
        (false, true),
        Some(7),
        SPEEDS,
        (537, 6),
    );
    bear.side = 14;
    assert!(bear.hostile() && !bear.awake());
    let senses = Senses {
        dt: 0.1,
        seen: true,
        here: Spot::default(),
        hero: at(300.0, 0.0),
        hero_moves: false,
        hero_held: false,
        looked_held: false,
        hero_idle: true,
        takes_on: true,
        walking: false,
        striking: false,
        hero_down: false,
        sliding: false,
        flight: false,
        hero_size: SIZE,
        foes: &[],
        listed: &[],
        own: 0.0,
        ranked: false,
        fellow_fights: false,
        followed: false,
        settled: Settled::default(),
    };
    // The hero's look gives it the idle action alone, without bit 0.
    let thought = bear.think(&senses, |_| true, || true, |_| true, &mut rng);
    assert!(!thought.attacks && !bear.active && !bear.fighting());
    // Its group's alarm wakes it, and it takes its guard's behaviour, not the hero's pursuit.
    assert!(!bear.wakes(8, false) && bear.wakes(7, false));
    let thought = bear.think(&senses, |_| true, || true, |_| true, &mut rng);
    assert!(!thought.attacks && bear.active && !bear.fighting());
    assert!(bear.guards(Spot::default(), at(300.0, 0.0)) && bear.fighting());
    // Busy, it neither wakes nor joins; one idle joins its fellow's fight.
    assert!(!bear.wakes(7, false) && !bear.joins(7, false));
    let mut fellow = Mind::new(
        at(0.0, 0.0),
        0x4000,
        (false, true),
        Some(7),
        SPEEDS,
        (538, 6),
    );
    fellow.side = 14;
    assert!(fellow.joins(7, false) && fellow.fighting());
    // With bit 0 it comes at the hero as before.
    let mut marked = Mind::new(at(0.0, 0.0), 0x4001, (false, false), None, SPEEDS, (537, 6));
    marked.side = 14;
    let thought = marked.think(&senses, |_| true, || true, |_| true, &mut rng);
    assert!(thought.attacks && !marked.active);
}

#[test]
fn a_guard_attacks_the_nearest_creature_hostile_to_it_within_500() {
    let here = Spot::default();
    let mut guard = on_guard();
    assert!(!guard.guards(here, at(500.0, 0.0)));
    assert!(guard.active && !guard.fighting());
    assert!(guard.guards(here, at(300.0, 400.0 - 0.01)));
    // It fights, and its behaviour waits.
    assert!(guard.fighting() && !guard.active);
    assert!(!guard.guards(here, at(10.0, 0.0)));
    // Its foe gone, it leaves the fight.
    guard.loses_foe();
    assert!(!guard.fighting() && !guard.active);
    // Not a guard, or one asleep.
    let mut asleep = on_guard();
    asleep.active = false;
    let mut farmer = on_guard();
    farmer.flags = TOWNSFOLK;
    for mut other in [asleep, farmer] {
        assert!(!other.guards(here, at(100.0, 0.0)));
    }
    // One with a bow attacks too, to fight at range (#670).
    let mut archer = on_guard();
    archer.ranged = true;
    assert!(archer.guards(here, at(100.0, 0.0)) && archer.fighting());
}

#[test]
fn a_creature_waiting_in_its_queue_is_deaf_to_its_foes() {
    // `+0x200` bit `0x10` (#3253): a guard waiting leaves its fight, takes no event `0x100`,
    // its own, an alarm's or a sending's, and does not part; done, it hears them again.
    let here = Spot::default();
    let mut guard = on_guard();
    guard.group = Some(7);
    assert!(guard.guards(here, at(100.0, 0.0)));
    // Its first tick stops its fight, the stop leaving it to hear; the next finds it idle.
    guard.waits(true, false);
    assert!(!guard.deaf() && !guard.fighting());
    guard.waits(true, false);
    assert!(guard.deaf() && !guard.fighting());
    guard.active = true;
    assert!(!guard.guards(here, at(100.0, 0.0)));
    assert!(!guard.sent_at());
    assert!(!guard.joins(7, false));
    assert!(!guard.hears_alarm(7, false));
    let mut rng = Rng::of(1, 2, 3);
    for _ in 0..60 {
        assert!(
            guard
                .parts(
                    here,
                    Parting {
                        crowded: true,
                        on_ground: true,
                        ..Parting::default()
                    },
                    &mut rng,
                )
                .is_none()
        );
    }
    guard.waits(false, false);
    assert!(!guard.deaf());
    assert!(guard.sent_at() && guard.fighting());
    // Hearing again leaves a fight it took up as it was.
    guard.waits(false, false);
    assert!(guard.fighting());
    // One walking is stopped likewise, and deaf from its next tick.
    let mut walker = on_guard();
    walker.waits(true, true);
    assert!(!walker.deaf());
    walker.waits(true, false);
    assert!(walker.deaf());
}

#[test]
fn an_emerged_creature_is_deaf_until_its_cast_acts_or_a_stop_in_its_fight() {
    // docs/re/fight.md, "Sides": `CreateNPC`'s tag `0x8D` gives `+0x200` bit `0x10`, kept in its
    // fight, which its cast's act or a stop of its fight clears.
    let here = Spot::default();
    let mut demon = on_guard();
    demon.group = Some(7);
    demon.emerges();
    assert!(
        demon.deaf() && !demon.sent_at() && !demon.joins(7, false) && !demon.hears_alarm(7, false)
    );
    assert!(!demon.guards(here, at(100.0, 0.0)));
    demon.cast_acts();
    assert!(!demon.deaf() && demon.sent_at());
    // Struck while it stands, a knock-back leaves the bit.
    let mut standing = on_guard();
    standing.emerges();
    standing.knocked(0.0);
    assert!(standing.deaf());
    // One knocked back, stunned, shot back by the cannon or dominated in its fight loses it.
    for stop in [
        Mind::knocked as fn(&mut Mind, f32),
        Mind::stunned,
        |mind: &mut Mind, _| mind.knocked_unheld(),
        |mind: &mut Mind, _| mind.stopped(),
    ] {
        let mut fighting = on_guard();
        assert!(fighting.guards(here, at(100.0, 0.0)));
        fighting.emerges();
        stop(&mut fighting, 0.0);
        assert!(!fighting.deaf() && !fighting.fighting());
    }
}

#[test]
fn the_groups_alarm_sends_its_hostile_idle_members_at_the_hero() {
    let member = || {
        Mind::new(
            Spot::default(),
            0x1,
            (false, false),
            Some(7),
            SPEEDS,
            (76, 14),
        )
    };
    let mut idle = member();
    assert!(idle.hostile());
    assert!(!idle.hears_alarm(8, false));
    assert!(idle.hears_alarm(7, false) && idle.fighting());
    // Not one that fights already, goes for a door, waits deaf, or is no foe of the heroes.
    assert!(!idle.hears_alarm(7, false));
    let mut to_door = member();
    to_door.to_door = true;
    let mut deaf = member();
    deaf.waits(true, false);
    let mut friend = member();
    friend.turned = true;
    assert!(!friend.hostile());
    for mut other in [to_door, deaf] {
        assert!(!other.hears_alarm(7, false));
    }
    assert!(!friend.hears_alarm(7, false));
}

#[test]
fn the_groups_alarm_reaches_a_striker_and_an_archer_in_mid_shot_and_no_guard_on_guard() {
    // docs/re/ai.md, "Groups": the alarm reaches each member in the AI's state 0 whatever its
    // action (`0x46B17F`), which a strike's order sets (`0x4E4CF0`); not one on guard (the state
    // 2) nor one going for a door (1).
    let member = || {
        Mind::new(
            Spot::default(),
            0x1,
            (false, false),
            Some(7),
            SPEEDS,
            (76, 14),
        )
    };
    // A member that fights, its melee strike playing, joins a fellow's fight and comes at the
    // hero; not between its strikes, nor once a mid-strike alarm already moved it into state 4.0.
    let mut striker = member();
    assert!(striker.hears_alarm(7, false) && striker.fighting());
    assert!(!striker.joins(7, false) && !striker.hears_alarm(7, false));
    let mut striker_hero = striker.clone();
    assert!(striker.joins(7, true) && striker.fighting());
    assert!(!striker.joins(7, true) && !striker.wakes(7, true));
    assert!(striker_hero.hears_alarm(7, true) && !striker_hero.hears_alarm(8, true));
    let mut to_door = member();
    to_door.to_door = true;
    assert!(!to_door.hears_alarm(7, true) && !to_door.joins(7, true));
    // An archer in mid-shot wakes at the alarm of a fellow that fights no one.
    let mut rng = Rng::of(48, 38, 2);
    let mut bandit = archer();
    bandit.group = Some(7);
    assert!(!bandit.wakes(7, false));
    let shot = bandit.pursue(&at_range(400.0, None), || true, &mut rng);
    assert!(matches!(shot, Some(Pursues::Shoots { .. })), "{shot:?}");
    assert!(!bandit.wakes(8, true) && !bandit.awake);
    assert!(bandit.wakes(7, true) && bandit.awake);
    // A hostile guard on guard hears none of it; off guard, it does.
    let mut guard = member();
    guard.flags = 0x4000;
    assert!(guard.guards_instead() && guard.on_guard());
    assert!(!guard.hears_alarm(7, false) && !guard.joins(7, false) && !guard.wakes(7, false));
    guard.active = false;
    assert!(guard.hears_alarm(7, false) && guard.fighting());
}

#[test]
fn an_idle_hostile_creature_takes_a_creature_that_fights_near_it_in_a_tick_of_three() {
    let mut rng = Rng::of(22, 55, 1);
    // A bear woken by the hero 600 off, its home where it stands; a boss fights 200 from it.
    let senses = |foes| Senses {
        dt: 0.1,
        seen: true,
        here: Spot::default(),
        hero: at(600.0, 0.0),
        hero_moves: false,
        hero_held: false,
        looked_held: false,
        hero_idle: true,
        takes_on: true,
        walking: false,
        striking: false,
        hero_down: false,
        sliding: false,
        flight: false,
        hero_size: SIZE,
        foes,
        listed: &[],
        own: 0.0,
        ranked: false,
        fellow_fights: false,
        followed: false,
        settled: Settled::default(),
    };
    let bear = || {
        let mut bear = Mind::new(Spot::default(), 0x1, (false, false), None, SPEEDS, (537, 6));
        bear.side = 2;
        bear
    };
    let boss = [Foe {
        at: at(0.0, 200.0),
        takes_on: true,
        size: SIZE,
        creature: GOBLIN,
        side: FIGHTERS,
        fights: true,
        marked: false,
        hero: false,
    }];
    let (mut at_boss, mut at_hero) = (0, 0);
    for _ in 0..600 {
        let mut mind = bear();
        let thought = mind.think(&senses(&boss), |_| true, || true, |_| true, &mut rng);
        assert!(thought.attacks && mind.fighting(), "{thought:?}");
        match thought.foe {
            Some(0) => at_boss += 1,
            None => at_hero += 1,
            other => panic!("{other:?}"),
        }
    }
    // One tick in three, the boss in two cases of three of those: two in nine.
    assert!((100..170).contains(&at_boss), "{at_boss} {at_hero}");
    // None farther than the hero, nor beyond 800 of it; and the straight line is the foe's.
    let far = [
        Foe {
            at: at(0.0, 700.0),
            takes_on: true,
            size: SIZE,
            creature: GOBLIN,
            side: FIGHTERS,
            fights: true,
            marked: false,
            hero: false,
        },
        Foe {
            at: at(-810.0, 0.0),
            takes_on: true,
            size: SIZE,
            creature: GOBLIN,
            side: FIGHTERS,
            fights: true,
            marked: false,
            hero: false,
        },
    ];
    let mut blocked = 0;
    for _ in 0..200 {
        let mut mind = bear();
        let thought = mind.think(&senses(&far), |_| true, || true, |_| true, &mut rng);
        assert_eq!(thought.foe, None);
        // With a straight line to the hero alone, it attacks the hero or, its foe taken,
        // nothing.
        let mut mind = bear();
        let to_hero = |to: Spot| to == at(600.0, 0.0);
        let thought = mind.think(&senses(&boss), to_hero, || false, |_| true, &mut rng);
        assert_eq!(thought.foe, None);
        blocked += usize::from(!thought.attacks);
    }
    assert!((25..75).contains(&blocked), "{blocked}");
    // One with a bow takes the boss as often, to fight it at range (#670).
    let mut taken = 0;
    for _ in 0..600 {
        let mut archer = bear();
        archer.ranged = true;
        let thought = archer.think(&senses(&boss), |_| true, || true, |_| true, &mut rng);
        taken += usize::from(thought.foe == Some(0));
    }
    assert!((100..170).contains(&taken), "{taken}");
}

#[test]
fn the_underworlds_pairs_are_foes_and_take_each_other_among_the_heros_hostiles() {
    // 189 and 334 against 188 and 245, whatever their sides, both ways.
    for hunter in UNDERWORLD_HUNTERS {
        for hunted in UNDERWORLD_HUNTED {
            assert!(hostile(2, hunter, 2, hunted) && hostile(2, hunted, 2, hunter));
        }
    }
    assert!(!hostile(2, 189, 2, 334) && !hostile(2, 188, 2, 245));
    let listed = |creature, class, hostile, distance| Listed {
        creature,
        class,
        hostile,
        distance,
    };
    let no_roll = || -> u32 { unreachable!("no roll here") };
    // A hunter the nearest hunted within 500, with no roll.
    let near = [
        listed(245, 3, false, 450.0),
        listed(188, 3, false, 300.0),
        listed(700, 3, true, 100.0),
    ];
    assert_eq!(underworld_foe((189, 3), &near, 0.0, no_roll), Some(1));
    assert_eq!(underworld_foe((334, 15), &near[..1], 0.0, no_roll), Some(0));
    assert_eq!(
        underworld_foe((189, 3), &[listed(188, 3, false, 500.0)], 0.0, no_roll),
        None
    );
    // A dryad the nearest guard within 700 hostile one way or the other, by 1 of 2.
    let guards = [
        listed(10, GUARDS_CLASS, false, 100.0),
        listed(11, GUARDS_CLASS, true, 650.0),
        listed(12, GUARDS_CLASS, true, 300.0),
        listed(13, GUARDS_CLASS, true, 700.0),
    ];
    assert_eq!(
        underworld_foe((216, DRYADS_CLASS), &guards, 0.0, || 1),
        Some(2)
    );
    assert_eq!(
        underworld_foe((216, DRYADS_CLASS), &guards, 0.0, || 0),
        None
    );
    assert_eq!(
        underworld_foe((216, DRYADS_CLASS), &guards[3..], 0.0, no_roll),
        None
    );
    // A guard the nearest dryad nearer than it stands from the hero, hostile or not.
    let dryads = [
        listed(216, DRYADS_CLASS, false, 400.0),
        listed(217, DRYADS_CLASS, false, 250.0),
    ];
    assert_eq!(
        underworld_foe((10, GUARDS_CLASS), &dryads, 300.0, || 3),
        Some(1)
    );
    assert_eq!(
        underworld_foe((10, GUARDS_CLASS), &dryads, 250.0, no_roll),
        None
    );
    // Another creature none.
    assert_eq!(underworld_foe((537, 3), &near, 900.0, no_roll), None);
}

#[test]
fn an_idle_hunter_of_the_underworld_takes_its_hunted_for_its_foe() {
    let mut rng = Rng::of(22, 55, 1);
    let hunted = Foe {
        at: at(0.0, 200.0),
        takes_on: true,
        size: SIZE,
        creature: GOBLIN,
        side: FIGHTERS,
        fights: true,
        marked: false,
        hero: false,
    };
    let listed = [(
        hunted,
        Listed {
            creature: 188,
            class: 3,
            hostile: true,
            distance: 200.0,
        },
    )];
    let senses = Senses {
        dt: 0.1,
        seen: true,
        here: Spot::default(),
        hero: at(600.0, 0.0),
        hero_moves: false,
        hero_held: false,
        looked_held: false,
        hero_idle: true,
        takes_on: true,
        walking: false,
        striking: false,
        hero_down: false,
        sliding: false,
        flight: false,
        hero_size: SIZE,
        foes: &[],
        listed: &listed,
        own: 600.0,
        ranked: false,
        fellow_fights: false,
        followed: false,
        settled: Settled::default(),
    };
    let mut hunter = Mind::new(Spot::default(), 0x1, (false, false), None, SPEEDS, (189, 6));
    hunter.side = 2;
    let thought = hunter.think(
        &senses,
        |to| to == at(0.0, 200.0),
        || true,
        |_| true,
        &mut rng,
    );
    assert!(thought.attacks && thought.foe == Some(0), "{thought:?}");
    // Its index comes after the fighters': a fighter far beyond its look, and the nearer of
    // two hunted, the second of the list.
    let fighter = [Foe {
        at: at(-900.0, 0.0),
        takes_on: true,
        size: SIZE,
        creature: GOBLIN,
        side: FIGHTERS,
        fights: true,
        marked: false,
        hero: false,
    }];
    let far = (
        Foe {
            at: at(0.0, 450.0),
            ..hunted
        },
        Listed {
            distance: 450.0,
            ..listed[0].1
        },
    );
    let two = [far, listed[0]];
    let senses = Senses {
        foes: &fighter,
        listed: &two,
        ..senses
    };
    let mut hunter = Mind::new(Spot::default(), 0x1, (false, false), None, SPEEDS, (189, 6));
    hunter.side = 2;
    let thought = hunter.think(
        &senses,
        |to| to == at(0.0, 200.0),
        || true,
        |_| true,
        &mut rng,
    );
    assert!(thought.attacks && thought.foe == Some(2), "{thought:?}");
}

#[test]
fn a_refused_art_leaves_its_maker_dormant_and_a_refused_cast_awake() {
    // docs/re/fight.md, "Across a building's levels"; docs/re/ai.md, "The creatures' spells"
    // (#4381): either refusal stops the maker and leaves its fight; after a cast its idle state
    // takes its target up again at its next update by its own tests.
    let senses = Senses {
        hero_size: SIZE,
        dt: 0.01,
        seen: false,
        here: Spot::default(),
        hero: at(300.0, 0.0),
        hero_moves: false,
        hero_held: false,
        looked_held: false,
        hero_idle: true,
        takes_on: true,
        walking: false,
        striking: false,
        hero_down: false,
        sliding: false,
        flight: false,
        foes: &[],
        listed: &[],
        own: 0.0,
        ranked: false,
        fellow_fights: false,
        followed: false,
        settled: Settled::default(),
    };
    // A goblin made by a fill, not woken, sent at the hero.
    let fighting = || {
        let mut mind = Mind::new(Spot::default(), 0x1, (false, false), None, SPEEDS, (76, 8));
        assert!(mind.sent_at());
        assert!(mind.fighting());
        mind
    };
    let mut rng = Rng::of(50, 40, 8);
    // An art refused: dormant, its thought takes nothing up.
    let mut art = fighting();
    art.art_refused();
    assert!(!art.fighting());
    let thought = art.think(&senses, |_| true, || false, |_| true, &mut rng);
    assert!(!thought.attacks && !art.fighting());
    // A cast refused: awake, its next thought takes the hero up again.
    let mut cast = fighting();
    cast.cast_refused();
    assert!(!cast.fighting());
    let thought = cast.think(&senses, |_| true, || false, |_| true, &mut rng);
    assert!(thought.attacks && cast.fighting());
    // By its own tests: without a line and a door it stays out of the fight.
    let mut blind = fighting();
    blind.cast_refused();
    let thought = blind.think(&senses, |_| false, || false, |_| true, &mut rng);
    assert!(!thought.attacks && !blind.fighting());
}

#[test]
fn a_hostile_leaves_its_fight_as_the_hero_falls_knocked_down() {
    // docs/re/fight.md, "A knock-down" (#4386): each of the hero's near hostiles stops.
    let mut mind = Mind::new(Spot::default(), 0x1, (false, false), None, SPEEDS, (76, 8));
    assert!(mind.sent_at());
    assert!(mind.fighting());
    mind.hero_falls();
    assert!(!mind.fighting());
}

#[test]
fn a_split_creature_is_marked_split_and_fled_a_levelled_one_fled_alone() {
    let made = || {
        Mind::new(
            Spot::new(10.0, 20.0),
            0x1,
            (false, true),
            None,
            [70.0, 180.0],
            (76, 2),
        )
    };
    let mut split = made();
    assert!(!split.split() && !split.fled());
    split.split_off();
    assert!(split.split() && split.fled());
    let mut levelled = made();
    levelled.levelled();
    assert!(!levelled.split() && levelled.fled());
}

/// A follower of the flag 4 of a script's spell from 1 to 72 within 350 of its struck master is
/// stopped and woken, and its wake makes a dormant mind awake (`0x535FAD`, #4756).
#[test]
fn an_escort_of_a_scripts_spell_near_its_struck_master_is_woken() {
    let master = Spot::new(1_000.0, 2_000.0);
    let near = Spot::new(1_000.0, 2_349.0);
    assert!(escort_woken(
        u8::try_from(casts::HEAL).unwrap(),
        near,
        master
    ));
    assert!(escort_woken(1, near, master) && escort_woken(72, near, master));
    assert!(!escort_woken(0, near, master) && !escort_woken(73, near, master));
    assert!(!escort_woken(7, Spot::new(1_000.0, 2_350.0), master));
    let mut escort = Mind::new(at(0.0, 0.0), 0x1, (false, false), None, SPEEDS, (313, 14));
    assert!(!escort.awake());
    escort.wake();
    assert!(escort.awake());
}

/// The black magician 10 stands its count after its turn and its blink, and its splinters' end
/// clears it (`0x4D71BF`, #4665).
#[test]
fn the_black_magician_10_stands_after_its_turn_and_its_blink() {
    use crate::spawning::Script;
    let cast = CastSight {
        at_hero: false,
        ..hornets_cast(0, (0, false), false)
    };
    // Between its blink and its band: its turn by 0 of a coin, its splinters by 1 (#5578).
    let mut mage = fighting(271);
    let mid = hornets_sight(250.0, false);
    assert_eq!(
        mage.cast(&mid, &cast, || true, &mut Script::new(vec![0])),
        Some(Pursues::Faces)
    );
    assert_eq!(mage.stands, casts::BLINKER_STANDS);
    let mut mage = fighting(271);
    assert_eq!(
        mage.cast(&mid, &cast, || true, &mut Script::new(vec![1])),
        Some(Pursues::Casts {
            spell: casts::SPLINTERS,
            variant: 0
        })
    );
    mage.cast_ends();
    assert_eq!(mage.stands, 0);
    // Near, it blinks and then stands; slowed to 0.1 or less, it does not blink but takes the
    // coin of its splinters (`0x4D7209`–`0x4D7225`).
    let slowed = Pursuit {
        time: casts::SLOWED_TO,
        ..hornets_sight(100.0, false)
    };
    assert_eq!(
        fighting(271).cast(&slowed, &cast, || true, &mut Script::new(vec![0])),
        Some(Pursues::Faces)
    );
    // At its near reach itself, no blink either.
    let at_reach = hornets_sight(casts::BLINKER_NEAR, false);
    assert_eq!(
        fighting(271).cast(&at_reach, &cast, || true, &mut Script::new(vec![0])),
        Some(Pursues::Faces)
    );
    let mut mage = fighting(271);
    assert_eq!(
        mage.cast(
            &hornets_sight(100.0, false),
            &cast,
            || true,
            &mut Script::new(vec![])
        ),
        Some(Pursues::Blinks)
    );
    assert_eq!(mage.stands, casts::BLINKER_STANDS);
}

/// The black magician 10 past its blink's far reach walks into its band, to the point at
/// [`casts::BAND_POINT`] from its target towards it, marking the step's counter `+0x12B` a band's
/// walk; at that reach, or at its last move, it decides as nearer (#4583).
#[test]
fn the_black_magician_10_past_its_far_reach_walks_into_its_band_until_its_last_move() {
    use crate::spawning::Script;
    let cast = CastSight {
        at_hero: false,
        ..hornets_cast(0, (0, false), false)
    };
    let mut mage = fighting(271);
    assert_eq!(
        mage.cast(
            &hornets_sight(400.0, false),
            &cast,
            || true,
            &mut Script::new(vec![])
        ),
        Some(Pursues::KeepsBand(at(400.0 - casts::BAND_POINT, 0.0)))
    );
    assert_eq!((mage.comes, mage.mirrors), (1, BAND_WALKED));
    // Slowed to 0.1 or less, it takes no band's walk (`0x4D71CB`–`0x4D71F9`).
    let slowed = Pursuit {
        time: casts::SLOWED_TO,
        ..hornets_sight(400.0, false)
    };
    assert_eq!(
        fighting(271).cast(&slowed, &cast, || true, &mut Script::new(vec![0])),
        Some(Pursues::Faces)
    );
    assert!(mage.banding);
    // At the far reach itself, its coin turns it.
    let mut mage = fighting(271);
    assert_eq!(
        mage.cast(
            &hornets_sight(casts::BLINKER_FAR, false),
            &cast,
            || true,
            &mut Script::new(vec![0])
        ),
        Some(Pursues::Faces)
    );
    // Its last move walks no more.
    let mut mage = fighting(271);
    mage.comes = casts::BAND_MOVES - 1;
    assert_eq!(
        mage.cast(
            &hornets_sight(400.0, false),
            &cast,
            || true,
            &mut Script::new(vec![0])
        ),
        Some(Pursues::Faces)
    );
    assert_eq!(mage.mirrors, 0);
}

/// A magician whose band's walk orders none, Anducar's demon between 300 and 800 from its target,
/// stands two ticks and decides at the third; a decision past its band puts its moves back to 0
/// where it does not walk, and keeps them where it walks (#4496).
#[test]
fn a_magician_whose_bands_walk_orders_none_stands_two_ticks_and_then_decides() {
    use crate::spawning::Script;
    let cast = CastSight {
        at_hero: false,
        ..hornets_cast(0, (0, false), false)
    };
    let mut demon = fighting(casts::ANDUCARS_DEMON);
    let far = hornets_sight(700.0, false);
    let mut rolls = Script::new(vec![]);
    assert_eq!(
        demon.cast(&far, &cast, || true, &mut rolls),
        Some(Pursues::Faces)
    );
    assert_eq!((demon.band_waits, demon.comes), (casts::BAND_WAITS, 1));
    assert!(!demon.banding);
    for _ in 0..casts::BAND_WAITS {
        assert_eq!(
            demon.cast(&far, &cast, || true, &mut rolls),
            Some(Pursues::Faces)
        );
    }
    // The two ticks count no move and draw no roll; the third decides, its band again.
    assert_eq!((demon.band_waits, demon.comes, rolls.taken()), (0, 1, 0));
    demon.cast(&far, &cast, || true, &mut rolls);
    assert_eq!((demon.band_waits, demon.comes), (casts::BAND_WAITS, 2));
    // Out of its band's entry and standing, its moves go back to 0; walking, they stay.
    let near = hornets_sight(400.0, false);
    let mut mage = fighting(266);
    mage.comes = 5;
    mage.cast(&near, &cast, || true, &mut Script::new(vec![2, 2, 2]));
    assert_eq!(mage.comes, 0);
    let walking = Pursuit {
        walk: Some(Walking {
            target: at(100.0, 0.0),
            next: at(100.0, 0.0),
            comes_on: false,
            runs: true,
        }),
        ..near
    };
    mage.comes = 5;
    mage.cast(&walking, &cast, || true, &mut Script::new(vec![2, 2, 2]));
    assert_eq!(mage.comes, 6);
    // A cast's end clears the wait.
    demon.cast_ends();
    assert_eq!(demon.band_waits, 0);
}

/// The band's walk nearer than its lower bound draws its run's roll where it runs already, a type
/// not of class 5, and none of class 5 (`0x4E2119`–`0x4E215B`, #4496).
#[test]
fn the_bands_walk_near_its_target_draws_the_run_s_roll_but_for_class_5() {
    use crate::spawning::Script;
    let thief = Mind::new(at(0.0, 0.0), 0x1, (true, true), None, SPEEDS, (313, 14));
    let undead = Mind::new(at(0.0, 0.0), 0x1, (true, true), None, SPEEDS, (32, 5));
    let mut rolls = Script::new(vec![0]);
    assert!(thief.keeps_band_runs(200.0, &mut rolls));
    assert_eq!(rolls.taken(), 1);
    let mut rolls = Script::new(vec![0]);
    assert!(!undead.keeps_band_runs(200.0, &mut rolls));
    assert_eq!(rolls.taken(), 0);
}

/// A magician of the mark 8 on its own walk decides no more than its plant cage and its band's
/// entry: it answers with its walk going on, drawing no roll and keeping its moves, and casts
/// nothing until its walk ends (`0x4D6234`, #4775).
#[test]
fn a_walking_magician_of_the_mark_8_casts_nothing_until_its_walk_ends() {
    use crate::spawning::Script;
    let cast = CastSight {
        at_hero: false,
        ..hornets_cast(0, (0, false), false)
    };
    let near = hornets_sight(400.0, false);
    let walking = Pursuit {
        walk: Some(Walking {
            target: at(100.0, 0.0),
            next: at(100.0, 0.0),
            comes_on: false,
            runs: true,
        }),
        ..near
    };
    let mut mage = fighting(266);
    mage.comes = 5;
    let mut rolls = Script::new(vec![0; 8]);
    assert_eq!(
        mage.cast(&walking, &cast, || true, &mut rolls),
        Some(Pursues::Faces)
    );
    assert_eq!(
        (rolls.taken(), mage.comes, mage.cast_ordered(), mage.stands),
        (0, 6, false, 0)
    );
    // Standing, it decides on: its moves back to 0, its rolls drawn.
    let mut rolls = Script::new(vec![0; 8]);
    mage.cast(&near, &cast, || true, &mut rolls);
    assert_eq!(mage.comes, 0);
    assert!(rolls.taken() > 0);
}

/// A magician of the mark 8 counts a move at each decision before its plant cage, so that a cage
/// brings its band's entry's bound of [`casts::MAGE_MOVES`] a move nearer (`0x4D5F79`–`0x4D5F90`).
#[test]
fn a_magician_of_the_mark_8_counts_a_move_at_its_cage_too() {
    use crate::spawning::Script;
    let caster = || {
        let mut mage = fighting(266);
        mage.level = 10;
        mage.comes = casts::MAGE_MOVES - 2;
        mage
    };
    let free = CastSight {
        at_hero: false,
        ..hornets_cast(0, (0, false), false)
    };
    let far = hornets_sight(900.0, false);
    // Its cage at 600 by a roll of 2 of 4, the deadline's roll after it, its move counted.
    let mut mage = caster();
    let cage = mage.cast(
        &hornets_sight(600.0, false),
        &hornets_cast(0, (0, false), false),
        || true,
        &mut Script::new(vec![2, 0]),
    );
    assert_eq!(
        cage,
        Some(Pursues::Casts {
            spell: casts::CAGE,
            variant: 0
        })
    );
    assert_eq!(mage.comes, casts::MAGE_MOVES - 1);
    // Its next decision, farther than its band, reaches the bound and decides on: no cast by a
    // roll of 0, its stay by a roll of 0 of 10 with its deadline running, its turn.
    let answer = mage.cast(&far, &free, || true, &mut Script::new(vec![0, 0]));
    assert_eq!((answer, mage.comes), (Some(Pursues::Faces), 0));
    // With no cage before, the same decision takes its band's walk.
    let mut mage = caster();
    let answer = mage.cast(&far, &free, || true, &mut Script::new(vec![]));
    assert!(matches!(answer, Some(Pursues::KeepsBand(_))));
}

/// A magician of the mark 8 marks its order given only where it chooses a spell: Sharifa's choice
/// of none leaves it unmarked, so that her next decision within [`casts::MAGE_NEAR`] casts rather
/// than walk into her band (`0x4D6A70`).
#[test]
fn a_magician_of_the_mark_8_choosing_no_spell_marks_no_order() {
    use crate::spawning::Script;
    let mut sharifa = fighting(casts::SHARIFA);
    let near = hornets_sight(300.0, false);
    let free = CastSight {
        at_hero: false,
        ..hornets_cast(0, (0, false), false)
    };
    // Its cast by a roll of 1, the deadline's roll, her choice of none by 20 of 21.
    let answer = sharifa.cast(&near, &free, || true, &mut Script::new(vec![1, 0, 20]));
    assert_eq!(
        (answer, sharifa.cast_ordered()),
        (Some(Pursues::Faces), false)
    );
    // Past her deadline, her next decision casts her fire strike by 0 of 21.
    let later = CastSight {
        now: 1_000.0,
        ..free
    };
    let answer = sharifa.cast(&near, &later, || true, &mut Script::new(vec![1, 0, 0]));
    assert_eq!(
        answer,
        Some(Pursues::Casts {
            spell: 5,
            variant: 0
        })
    );
    assert!(sharifa.cast_ordered());
}

/// A magician's type's own heal or shield is cast with no friend for it, and gives up the aid of
/// its chance, whose roll is drawn still (docs/re/ai.md, "The creatures' spells", `0x4D36CD`).
#[test]
fn a_magicians_own_heal_or_shield_is_cast_without_a_friend_and_gives_up_its_aid() {
    use crate::spawning::Script;
    let decide = |creature: u32, scripted: u16, friends: (bool, bool), rolls: Vec<u32>| {
        let mut mage = fighting(creature);
        let sight = CastSight {
            at_hero: false,
            scripted,
            friends,
            ..hornets_cast(0, (0, false), false)
        };
        let mut rng = Script::new(rolls);
        let answer = mage.cast(&hornets_sight(300.0, false), &sight, || true, &mut rng);
        (answer, mage.cast_ordered(), rng.below(1000))
    };
    let cast = |spell| Some(Pursues::Casts { spell, variant: 0 });
    // Its cast by a roll of 1, the deadline's roll, the aid's roll of 101 and its shield's of 3;
    // the next roll, 9, comes after them.
    for (creature, spell) in [(266, casts::FIRE_SKIN), (267, casts::HEAL)] {
        for friends in [(false, false), (true, true)] {
            assert_eq!(
                decide(creature, spell, friends, vec![1, 0, 0, 0, 9]),
                (cast(spell), true, 9),
                "{creature} {friends:?}"
            );
        }
    }
}

/// A magician's aid by its chance is a decision of its own: the heal of a friend wounded, else the
/// fire skin or the stone skin of one that fights, else its type's spell.
#[test]
fn a_magicians_aid_heals_a_wounded_friend_or_shields_one_that_fights() {
    use crate::spawning::Script;
    let decide = |friends: (bool, bool), rolls: Vec<u32>| {
        let mut mage = fighting(266);
        let sight = CastSight {
            at_hero: false,
            scripted: 5,
            friends,
            ..hornets_cast(0, (0, false), false)
        };
        let answer = mage.cast(
            &hornets_sight(300.0, false),
            &sight,
            || true,
            &mut Script::new(rolls),
        );
        (answer, mage.cast_ordered())
    };
    let aids = |spell| (Some(Pursues::Aids { spell }), true);
    assert_eq!(decide((true, true), vec![1, 0, 29]), aids(casts::HEAL));
    assert_eq!(
        decide((false, true), vec![1, 0, 0, 1]),
        aids(casts::FIRE_SKIN)
    );
    assert_eq!(
        decide((false, true), vec![1, 0, 0, 0]),
        aids(casts::STONE_SKIN)
    );
    let fire = (
        Some(Pursues::Casts {
            spell: 5,
            variant: 0,
        }),
        true,
    );
    assert_eq!(decide((true, true), vec![1, 0, 30]), fire);
    assert_eq!(decide((false, false), vec![1, 0, 0]), fire);
}

/// A magician of the mark 8 of the class 5, the goblin mage 143, walks its run about its target,
/// any other running it (`0x4D6C00`–`0x4D6C12`).
#[test]
fn a_magician_of_the_mark_8_of_the_class_5_walks_its_run() {
    use crate::spawning::Script;
    let free = CastSight {
        at_hero: false,
        ..hornets_cast(0, (0, false), false)
    };
    for (creature, class, runs) in [(143, 5, false), (266, 2, true)] {
        let mut mage = Mind::new(
            at(0.0, 0.0),
            0x1,
            (true, false),
            None,
            SPEEDS,
            (creature, class),
        );
        mage.fighting = true;
        // No cast by a roll of 0, nearer than 400 no stay, its run at 0 degrees.
        let answer = mage.cast(
            &hornets_sight(300.0, false),
            &free,
            || true,
            &mut Script::new(vec![0, 0, 0]),
        );
        assert_eq!(answer, Some(Pursues::Strolls(at(600.0, 0.0), runs)));
        assert_eq!(mage.stands, casts::MAGE_RUN_STANDS);
    }
}

#[test]
fn the_spider_leaps_at_its_target_within_twice_its_reach_and_else_fights_hand_to_hand() {
    // docs/re/ai.md, "The other marks": the spider 71 of the mark `0x40`.
    use crate::spawning::Script;
    let spider = || {
        let mut spider = Mind::new(at(0.0, 0.0), 0x1, (true, false), None, SPEEDS, (71, 2));
        spider.fighting = true;
        spider.level = 5;
        spider
    };
    let reach = reach_f32(spider().size(), SIZE);
    let decide = |d: f32, rolls: Vec<u32>| {
        spider().cast(
            &hornets_sight(d, false),
            &hornets_cast(0, (0, false), false),
            || true,
            &mut Script::new(rolls),
        )
    };
    // At twice its reach: ten times the line along x, the y's part of 0 a roll of 70 less 50,
    // then its spin.
    assert_eq!(
        decide(2.0 * reach, vec![70, 0, 30, 15]),
        Some(Pursues::Hops {
            velocity: [20.0 * reach, 200.0],
            spin: [-15.0, 15.0, 0.0],
        })
    );
    // Farther, the melee decides.
    assert_eq!(decide(2.0 * reach + 1.0, vec![]), None);
}

/// A target `d` along the grid's x from a creature at (1000, 700), the two away from the origin.
fn shifted(d: f32, targeted: bool) -> Pursuit {
    Pursuit {
        here: at(1000.0, 700.0),
        hero: at(1000.0 - d, 700.0),
        ..hornets_sight(d, targeted)
    }
}

#[test]
fn anducars_guard_measures_from_where_it_stands_and_renews_or_clears_its_deadline() {
    use crate::spawning::Script;
    let plain = hornets_cast(0, (0, false), false);
    let decide = |guard: &mut Mind, sight: &Pursuit, cast: &CastSight, rolls: Vec<u32>| {
        guard.cast(sight, cast, || true, &mut Script::new(rolls))
    };
    let fire = Some(Pursues::Casts {
        spell: casts::GUARDS_FIRE,
        variant: 0,
    });
    // Its fire renews its deadline from the moment's whole second, 50, by the roll 0.
    let mut guard = anducars_guard(None);
    assert_eq!(
        decide(
            &mut guard,
            &hornets_sight(600.0, false),
            &plain,
            vec![0, 1, 0, 5]
        ),
        fire
    );
    let renewed = 50.0 + f64::from(casts::deadline(10, false, 0, 0));
    assert!(
        (guard.cast_deadline - renewed).abs() < 1e-9,
        "{}",
        guard.cast_deadline
    );
    // Two hostiles listed: its cage's roll is of six, 8 a 2 there.
    let crowded = CastSight {
        hostiles: 2,
        ..plain
    };
    let mut guard = anducars_guard(None);
    assert_eq!(
        decide(
            &mut guard,
            &hornets_sight(600.0, false),
            &crowded,
            vec![8, 0, 5]
        ),
        fire
    );
    // A deadline more than 100 s ahead of the moment goes to 0; 100 s or less stays.
    for (deadline, kept) in [(200.0, 0.0), (150.0, 150.0), (120.0, 120.0)] {
        let mut guard = anducars_guard(None);
        guard.cast_deadline = deadline;
        assert_eq!(
            decide(
                &mut guard,
                &hornets_sight(600.0, false),
                &plain,
                vec![0, 0, 0, 5]
            ),
            Some(Pursues::Faces)
        );
        assert_eq!(guard.cast_deadline, kept, "{deadline}");
    }
    // 300 from its target off the origin: its run's point at 0 degrees is its own place, so it
    // turns; at 90 degrees it runs, and the last roll of 0 keeps that walk within the band's
    // far bound.
    let near = shifted(300.0, false);
    let mut guard = anducars_guard(None);
    assert_eq!(
        decide(&mut guard, &near, &plain, vec![0, 0, 0, 0, 5]),
        Some(Pursues::Faces)
    );
    let mut guard = anducars_guard(None);
    let run = decide(&mut guard, &near, &plain, vec![0, 0, 0, 90, 0]);
    assert!(strolls_to(run, at(700.0, 1000.0), true), "{run:?}");
    // Its third roll there takes the band's wait, as 300 lies within the band.
    let mut guard = anducars_guard(None);
    assert_eq!(
        decide(&mut guard, &shifted(300.0, true), &plain, vec![0, 0, 1, 2]),
        Some(Pursues::Faces)
    );
    assert_eq!(guard.band_waits, casts::BAND_WAITS);
    // The 547th of its list: 65,580 degrees, 60 once whole turns are taken off.
    let far_listed = CastSight {
        group: GroupSight {
            index: Some(546),
            members: 547,
            ..GroupSight::default()
        },
        ..plain
    };
    let mut guard = anducars_guard(Some(7));
    let run = decide(
        &mut guard,
        &hornets_sight(600.0, false),
        &far_listed,
        vec![0, 0, 1, 90, 5],
    );
    assert!(strolls_to(run, at(750.0, 259.808), true), "{run:?}");
}

#[test]
fn the_prince_and_its_guards_measure_from_where_they_stand_to_their_bounds() {
    use crate::spawning::Script;
    let creature = |kind, group| {
        let mut mind = Mind::new(at(0.0, 0.0), 0x1, (true, false), group, SPEEDS, (kind, 2));
        mind.fighting = true;
        mind.level = 10;
        mind
    };
    let plain = hornets_cast(0, (0, false), false);
    // The prince within its reach and 30 of its target off the origin, a member counted: a run
    // 280 about its target.
    let mut prince = creature(185, Some(3));
    let reach = reach_f32(prince.size(), SIZE);
    let counted = CastSight {
        group: GroupSight {
            near: 1,
            ..GroupSight::default()
        },
        ..plain
    };
    let run = prince.cast(
        &shifted(reach, false),
        &counted,
        || true,
        &mut Script::new(vec![180]),
    );
    assert!(
        strolls_to(run, at(1000.0 - reach - 280.0, 700.0), true),
        "{run:?}"
    );
    // A prince's guard: off the origin within twice its reach it fights hand to hand.
    let guard = || creature(205, Some(4));
    let reach = reach_f32(guard().size(), SIZE);
    let decide = |guard: &mut Mind, sight: Pursuit, cast: &CastSight| {
        guard.cast(&sight, cast, || true, &mut Script::new(vec![0]))
    };
    let first = Member {
        at: at(-500.0, 0.0),
        facing: at(1.0, 0.0),
        runs: false,
    };
    let placed = |members| CastSight {
        group: GroupSight {
            index: Some(2),
            members,
            first: Some(first),
            near: 0,
        },
        ..plain
    };
    assert_eq!(
        decide(&mut guard(), shifted(2.0 * reach, false), &placed(3)),
        None
    );
    // Nearly whole at a target that fights nothing, it leaves its fight beyond seven reaches only.
    let idle = CastSight {
        target_idle: true,
        ..plain
    };
    for d in [6.0 * reach, 7.0 * reach] {
        let sight = Pursuit {
            health: Some((95, 100)),
            ..hornets_sight(d, false)
        };
        assert_eq!(decide(&mut guard(), sight, &idle), None, "{d}");
    }
    // A list of two takes its place.
    let place = casts::princes_guard_place(first.at, first.facing, 2, guard().size());
    let beyond = 2.0 * reach + 1.0;
    assert_eq!(
        decide(&mut guard(), hornets_sight(beyond, false), &placed(2)),
        Some(Pursues::Strolls(place, false))
    );
    // 10 from its place, as rounded, it walks there still.
    let ten = Pursuit {
        here: place + at(10.0, 0.0),
        hero: place + at(10.0 + beyond, 0.0),
        ..hornets_sight(beyond, false)
    };
    assert_eq!(
        decide(&mut guard(), ten, &placed(3)),
        Some(Pursues::Strolls(place, false))
    );
}

#[test]
fn a_blink_that_moves_its_creature_leaves_it_dormant_until_a_look_wakes_it() {
    // docs/re/ai.md, "The dispatch and the common ground" (#4687): the teleport sets the AI's
    // state 0, its sub-state 0, so that the creature leaves its fight until a look or its timer
    // wakes it and its idle handler takes its target up again.
    let senses = |seen| Senses {
        hero_size: SIZE,
        dt: 0.01,
        seen,
        here: Spot::default(),
        hero: at(300.0, 0.0),
        hero_moves: false,
        hero_held: false,
        looked_held: false,
        hero_idle: true,
        takes_on: true,
        walking: false,
        striking: false,
        hero_down: false,
        sliding: false,
        flight: false,
        foes: &[],
        listed: &[],
        own: 0.0,
        ranked: false,
        fellow_fights: false,
        followed: false,
        settled: Settled::default(),
    };
    let mut mind = Mind::new(Spot::default(), 0x1, (false, false), None, SPEEDS, (76, 8));
    assert!(mind.sent_at());
    assert!(mind.fighting());
    let mut rng = Rng::of(50, 40, 8);
    mind.teleported();
    assert!(!mind.fighting());
    let thought = mind.think(&senses(false), |_| true, || false, |_| true, &mut rng);
    assert!(!thought.attacks && !mind.fighting());
    let thought = mind.think(&senses(true), |_| true, || false, |_| true, &mut rng);
    assert!(thought.attacks && mind.fighting());
}

#[test]
fn a_hostile_guard_of_bit_0_woken_before_a_fallen_hero_loses_the_bit_for_good_and_stands_on_guard()
{
    // docs/re/ai.md, "The guards' mode on a hostile creature".
    let senses = |down| Senses {
        hero_down: down,
        ..sensing(300.0, 0.0, (false, false, false))
    };
    // `CreateNPC` wakes it as it makes it: before the hero alive it comes at him.
    let mut rng = Rng::of(4, 7, 9);
    let mut guard = Mind::new(at(0.0, 0.0), 0x4001, (false, true), None, SPEEDS, (32, 2));
    let thought = guard.think(&senses(false), |_| true, || true, |_| true, &mut rng);
    assert!(thought.attacks && guard.flags & 0x1 != 0 && !guard.on_guard());
    // Before the hero fallen it loses its bit 0 and takes its guards' behaviour.
    let mut guard = Mind::new(at(0.0, 0.0), 0x4001, (false, true), None, SPEEDS, (32, 2));
    let thought = guard.think(&senses(true), |_| true, || true, |_| true, &mut rng);
    assert!(!thought.attacks && guard.flags == 0x4000 && guard.on_guard());
    // A plain hostile one keeps its bit and its way.
    let mut plain = Mind::new(at(0.0, 0.0), 0x1, (false, true), None, SPEEDS, (32, 2));
    let thought = plain.think(&senses(true), |_| true, || true, |_| true, &mut rng);
    assert!(thought.attacks && plain.flags == 0x1);
    // Beyond the hero's bounds along either axis it goes dormant, its bit kept; at them it loses
    // the bit.
    for (hero, kept) in [
        (at(FAR_X + 1.0, 0.0), true),
        (at(0.0, FAR_Y + 1.0), true),
        (at(FAR_X, 0.0), false),
        (at(0.0, FAR_Y), false),
    ] {
        let mut guard = Mind::new(at(0.0, 0.0), 0x4001, (false, true), None, SPEEDS, (32, 2));
        let far = Senses {
            hero,
            ..senses(true)
        };
        guard.think(&far, |_| true, || true, |_| true, &mut rng);
        assert_eq!(guard.flags & 0x1 != 0, kept, "{hero:?}");
    }
}

#[test]
fn a_creature_woken_while_its_strike_plays_takes_its_behaviour_or_does_nothing_and_the_look_wakes_it_not()
 {
    // docs/re/ai.md, "The guards' mode on a hostile creature".
    let striking = Senses {
        striking: true,
        walking: true,
        ..sensing(300.0, 0.0, (true, false, false))
    };
    // Woken by `CreateNPC`, its strike playing: the guard takes its behaviour, its bit kept.
    let mut rng = Rng::of(5, 8, 13);
    let mut guard = Mind::new(at(0.0, 0.0), 0x4001, (false, true), None, SPEEDS, (32, 2));
    let thought = guard.think(&striking, |_| true, || true, |_| true, &mut rng);
    assert!(!thought.attacks && guard.flags == 0x4001 && guard.on_guard());
    // A hostile one of no behaviour does nothing.
    let mut plain = Mind::new(at(0.0, 0.0), 0x1, (false, true), None, SPEEDS, (32, 2));
    let thought = plain.think(&striking, |_| true, || true, |_| true, &mut rng);
    assert_eq!(thought, Thought::default());
    assert!(!plain.fighting() && !plain.on_guard());
    // Dormant, the hero's look within its reach wakes it not while its strike plays, and does
    // once it ends.
    let thought = plain.think(&striking, |_| true, || true, |_| true, &mut rng);
    assert!(!thought.attacks);
    let thought = plain.think(
        &sensing(300.0, 0.0, (true, false, false)),
        |_| true,
        || true,
        |_| true,
        &mut rng,
    );
    assert!(thought.attacks);
}

#[test]
fn a_creature_talked_to_is_deaf_until_its_talk_ends() {
    // docs/re/netscript.md, "The talk's start": the one talked to holds `+0x200` bit `0x10` while
    // the dialogue's window stands.
    let mut listener = on_guard();
    listener.talks(true);
    assert!(listener.deaf() && !listener.sent_at());
    listener.talks(false);
    assert!(!listener.deaf() && listener.sent_at());
}

#[test]
fn the_event_0x100_retargets_a_fighter_whose_fight_does_not_decide() {
    // docs/re/ai.md, "Foes among the creatures", the event `0x100` (`0x52FA63`–`0x52FB2B`): a
    // fighter in its sub-state 0 keeps its fight, any other takes the event's foe, deciding.
    let mut rng = Rng::of(1, 2, 3);
    let mut goblin = Mind::new(Spot::default(), 0x1, (true, false), None, SPEEDS, (76, 2));
    assert!(goblin.sent_at() && goblin.fighting() && goblin.deciding);
    assert!(!goblin.sent_at());
    // Its melee's decision takes it out of the sub-state 0, coming on: sent again, it decides.
    goblin.pursue(&at_range(600.0, None), || true, &mut rng);
    assert!(goblin.fighting() && !goblin.deciding);
    assert!(goblin.sent_at() && goblin.deciding);
    assert!(!goblin.sent_at());
    // An archer deciding keeps its fight; in or after its shot it takes the event, deciding with
    // no take-up's test after the shot.
    let mut bandit = archer();
    assert!(!bandit.sent_at());
    assert!(matches!(
        bandit.pursue(&at_range(400.0, None), || true, &mut rng),
        Some(Pursues::Shoots { .. })
    ));
    assert!(bandit.after_shot());
    assert!(bandit.sent_at() && bandit.deciding && !bandit.after_shot());
    assert!(!bandit.sent_at());
    // Moving to its band, the sub-state 1, it takes it too.
    bandit.deciding = false;
    assert!(bandit.sent_at() && bandit.deciding);
}

#[test]
fn a_far_creature_woken_by_its_timer_sets_its_clock_to_minus_3() {
    // docs/re/ai.md, "Dormant and awake" (`0x544426`, #5567): a creature woken with the hero
    // farther than 1,500 along x sets its timer's count to −3.0, not −1.5.
    let mut rng = Rng::of(1, 2, 3);
    let mut mind = Mind::new(at(0.0, 0.0), 0x1, (false, true), None, SPEEDS, (76, 2));
    mind.awake = true;
    mind.clock = 0.5;
    let far = sensing(1_600.0, 0.0, (false, false, false));
    mind.think(&far, |_| true, || true, |_| true, &mut rng);
    assert_eq!(mind.clock, -3.0);
}

#[test]
fn wild_animal_flight_and_take_off_use_whole_draws_in_order() {
    // docs/re/ai.md, "The peaceful creatures' behaviours" (`0x4F02A4`–`0x4F0339`) and "The flyers"
    // (`0x4F03CA`–`0x4F0451`, #5570): whole draws via `0x443B20`, skipping 0-span axes.
    use crate::spawning::Script;
    let here = at(100.0, 100.0);
    // Feared 10 off along x (falling side) and 0 along y: only 2 draws: x along R(5, 20) (roll 10
    // -> +15, distinguishing ax * 2 = 20 from ax + 2 = 12) and y across R(0, 10) − 5; y along and
    // x across draw nothing.
    let mut dice = Script::new(vec![10, 7]);
    assert_eq!(
        flight(here, at(90.0, 100.0), &mut dice),
        at(100.0 + 15.0, 100.0 + 2.0)
    );
    // Negative offsets and odd distances: dx = -10, dy = -5 -> x along = -R(5, 20), x across =
    // R(0, 5) - 2, y along = -R(2, 10), y across = R(0, 10) - 5.
    let mut dice = Script::new(vec![0, 5, 1, 0]);
    assert_eq!(
        flight(here, at(110.0, 105.0), &mut dice),
        at(100.0 - 5.0 + 3.0, 100.0 - 3.0 - 5.0)
    );
    // Take-off on falling side (dx = 150, dy = 0): only 1 draw R(75, 300), y skips roll.
    // Roll 100 (distinguishing abs * 2 = 300 from abs + 2 = 152):
    // x' = trunc(1000 + 5 * (+1) * (75 + 100) + 400 * 150 / 150) = 1000 + 875 + 400 = 2275.
    let mut dice = Script::new(vec![100]);
    assert_eq!(
        take_off(at(1000.0, 1000.0), at(850.0, 1000.0), &mut dice),
        at(2275.0, 1000.0)
    );
    // Take-off on rising side (dx = -150, dy = 0): 5 * (-1) * 75 + 400 = +25 -> 1025.
    let mut dice = Script::new(vec![0]);
    assert_eq!(
        take_off(at(1000.0, 1000.0), at(1150.0, 1000.0), &mut dice),
        at(1025.0, 1000.0)
    );
    // Take-off with diagonal offsets truncates toward 0 (`0x84A1F4`).
    // dx = 3, dy = 4 -> D = 5, 400*3/5 = 240, 400*4/5 = 320; R(1, 6) and R(2, 8).
    let mut dice = Script::new(vec![0, 1]);
    assert_eq!(
        take_off(at(100.6, 100.6), at(97.6, 96.6), &mut dice),
        at(100.0 + 5.0 + 240.0, 100.0 + 15.0 + 320.0)
    );
}

#[test]
fn rounded_distances_decide_followers_look_and_specials() {
    // docs/re/ai.md (`0x5370B0`, `0x4B2350`, #5569): followers, step-aside and specials round
    // straight distances to the nearest whole unit.
    use crate::spawning::Script;
    let origin = at(1000.0, 0.0);
    let off = |dx: f32| at(1000.0 + dx, 0.0);
    let sighted = |dx: f32| {
        let mut s = at_range(dx, None);
        s.here = origin;
        s.hero = off(dx);
        s
    };
    // Followers' tests.
    assert!(escort_woken(7, off(349.4), origin));
    assert!(!escort_woken(7, off(349.6), origin));
    assert!(heals_master(7, off(349.4), origin, (10, 100)));
    assert!(!heals_master(7, off(349.6), origin, (10, 100)));
    let follower = Mind::new(origin, FOLLOWS, (false, false), None, SPEEDS, (76, 2));
    assert_eq!(
        follower.helps(origin, Some("a"), Some(("b", off(349.4)))),
        Some("b")
    );
    assert_eq!(
        follower.helps(origin, Some("a"), Some(("b", off(349.6)))),
        Some("a")
    );
    assert!(defends(origin, off(349.4), false));
    assert!(!defends(origin, off(349.6), false));
    assert_eq!(answers_strike(origin, "a", Some(("b", off(299.4)))), "b");
    assert_eq!(answers_strike(origin, "a", Some(("b", off(299.6)))), "a");
    // Look's step-aside (`ASIDE_WITHIN` = 91, rounded < 91).
    let peaceful = on_guard();
    let mut rng = Rng::of(1, 2, 3);
    assert!(
        peaceful
            .steps_aside(off(90.4), origin, &mut rng, |_| true)
            .is_some()
    );
    assert!(
        peaceful
            .steps_aside(off(90.6), origin, &mut rng, |_| true)
            .is_none()
    );
    // Specials' rounded distances (`0x4D4E50`–`0x4DB8A0`):
    let cast_sight = |now| CastSight {
        now,
        ..hornets_cast(0, (0, false), false)
    };
    // 1. Hornet queen's walk test (`QUEEN_KEEPS` = 100): 99.6 rounds to 100 -> Faces, 99.4 ->
    //    circles.
    let mut queen = fighting(casts::QUEEN);
    let mut sight = hornets_sight(300.0, false);
    sight.here = origin;
    sight.hero = off(300.0);
    let mut cast = cast_sight(0.0);
    cast.hornet_lives = true;
    sight.walk = Some(Walking {
        target: off(99.6),
        next: off(99.6),
        comes_on: false,
        runs: true,
    });
    assert_eq!(
        queen.cast(&sight, &cast, || true, &mut Script::new(vec![])),
        Some(Pursues::Faces)
    );
    sight.walk = Some(Walking {
        target: off(99.4),
        next: off(99.4),
        comes_on: false,
        runs: true,
    });
    assert!(matches!(
        queen.cast(&sight, &cast, || true, &mut Script::new(vec![])),
        Some(Pursues::Strolls(..))
    ));
    // 2. Ice champion (`OwnMark::IceChampion`, `d <= reach + 30`): reach + 30.4 orders art,
    //    reach + 30.6 returns None.
    let mut champ = fighting(146);
    let mut s = sighted(0.0);
    let reach = reach_f32(champ.size(), s.hero_size);
    s.hero = off(reach + 30.4);
    assert!(matches!(
        champ.cast(&s, &cast_sight(0.0), || true, &mut Script::new(vec![0, 0])),
        Some(Pursues::MakesArt { .. })
    ));
    s.hero = off(reach + 30.6);
    assert_eq!(
        champ.cast(&s, &cast_sight(0.0), || true, &mut Script::new(vec![0, 0])),
        None
    );
    // 3. Demon prince (`d > reach + 30`): at reach + 30.4 runs about target, at reach + 30.6 casts
    //    fan.
    let mut prince = fighting(185);
    let mut s = sighted(0.0);
    let reach = reach_f32(prince.size(), s.hero_size);
    let mut c = cast_sight(0.0);
    c.group.near = 1;
    s.hero = off(reach + 30.4);
    assert!(matches!(
        prince.cast(&s, &c, || true, &mut Script::new(vec![0])),
        Some(Pursues::Strolls(..))
    ));
    let mut prince = fighting(185);
    s.hero = off(reach + 30.6);
    assert!(matches!(
        prince.cast(&s, &c, || true, &mut Script::new(vec![0])),
        Some(Pursues::Casts { .. })
    ));
    // 4. Prince's guard (`d <= 2 * reach`): 2*reach + 0.4 -> None, 2*reach + 0.6 -> Strolls.
    let mut guard = fighting(205);
    let mut s = sighted(0.0);
    let reach = reach_f32(guard.size(), s.hero_size);
    let mut c = cast_sight(0.0);
    c.group = GroupSight {
        index: Some(2),
        members: 3,
        first: Some(Member {
            at: origin,
            facing: at(1.0, 0.0),
            runs: false,
        }),
        near: 3,
    };
    s.hero = off(2.0 * reach + 0.4);
    s.health = Some((10, 100));
    assert_eq!(guard.cast(&s, &c, || true, &mut Script::new(vec![])), None);
    s.hero = off(2.0 * reach + 0.6);
    assert!(matches!(
        guard.cast(&s, &c, || true, &mut Script::new(vec![])),
        Some(Pursues::Strolls(..))
    ));
    // 5. Mark 1 caster (`Mind::cast` `leaves_band` > 300): at 300.4 stays in band and casts, at
    //    300.6 walks into band.
    let mut shaman = fighting(67);
    let mut s = sighted(300.4);
    let mut c = cast_sight(100.0);
    c.at_hero = false;
    assert!(matches!(
        shaman.cast(&s, &c, || true, &mut Script::new(vec![1, 2, 0])),
        Some(Pursues::Casts { .. })
    ));
    let mut shaman = fighting(67);
    s.hero = off(300.6);
    assert!(matches!(
        shaman.cast(&s, &c, || true, &mut Script::new(vec![1])),
        Some(Pursues::KeepsBand(..))
    ));
    // 6. Keep-back (`keeps_back` `leaves_band` > 300): at 300.4 rolls keep-back, at 300.6 walks
    //    into band.
    let mut boss = fighting(76);
    let mut c = cast_sight(0.0);
    c.elite = true;
    c.listed = 4;
    let mut s = sighted(300.4);
    s.health = Some((100, 100));
    assert_eq!(
        boss.cast(&s, &c, || true, &mut Script::new(vec![0, 0])),
        Some(Pursues::Faces)
    );
    let mut boss = fighting(76);
    s.hero = off(300.6);
    assert!(matches!(
        boss.cast(&s, &c, || true, &mut Script::new(vec![])),
        Some(Pursues::KeepsBand(..))
    ));
    // 7. Mark 8 magician (`keeps_mages_band` & `mage_casts` `cages` >= 400):
    //    - `keeps_mages_band` (`MAGE_FAR` = 600): at 600.4 stays in band and casts, at 600.6 walks
    //      into band.
    let mut mage = fighting(266);
    let mut s = sighted(600.4);
    let mut c = cast_sight(100.0);
    c.at_hero = false;
    assert!(matches!(
        mage.cast(&s, &c, || true, &mut Script::new(vec![1, 0, 0, 100, 0])),
        Some(Pursues::Casts { .. })
    ));
    let mut mage = fighting(266);
    s.hero = off(600.6);
    assert!(matches!(
        mage.cast(&s, &c, || true, &mut Script::new(vec![])),
        Some(Pursues::KeepsBand(..))
    ));
    //    - `mage_casts` `cages` (`>= 400`): at 399.6 cages, at 399.4 does not cage.
    let mut mage = fighting(266);
    let mut s = sighted(399.6);
    let mut c = cast_sight(100.0);
    c.target_level = 1;
    mage.level = 20;
    assert!(matches!(
        mage.cast(&s, &c, || true, &mut Script::new(vec![2, 0])),
        Some(Pursues::Casts {
            spell: casts::CAGE,
            ..
        })
    ));
    let mut mage = fighting(266);
    mage.level = 20;
    s.hero = off(399.4);
    assert!(matches!(
        mage.cast(&s, &c, || true, &mut Script::new(vec![2, 0, 1, 0])),
        Some(Pursues::Strolls(..))
    ));
    // 8. Anducar's guard (`anducars_guard` `d` & `GUARD_RUN_NEAR` 80 & `band_answer`):
    //    - `band_answer` via `targeted` (roll 2): at 300.4 stands (`Faces`), at 300.6 walks.
    let mut ag = fighting(184);
    let mut s = sighted(300.4);
    s.targeted = true;
    let mut c = cast_sight(0.0);
    c.at_hero = false;
    assert_eq!(
        ag.cast(&s, &c, || false, &mut Script::new(vec![2, 1, 2])),
        Some(Pursues::Faces)
    );
    let mut ag = fighting(184);
    s.hero = off(300.6);
    assert!(matches!(
        ag.cast(&s, &c, || false, &mut Script::new(vec![2, 1, 2])),
        Some(Pursues::KeepsBand(..))
    ));
    //    - `GUARD_RUN_NEAR` (80): hero at `origin`, angle 0 -> point at `off(300)`.
    //      guard at `off(219.6)` -> dist 80.4 rounds to 80 <= 80 -> Faces;
    //      guard at `off(219.4)` -> dist 80.6 rounds to 81 > 80 -> Strolls.
    let mut ag = fighting(184);
    let mut c = cast_sight(0.0);
    c.at_hero = false;
    c.group.index = Some(0);
    let mut s = sighted(0.0);
    s.here = off(219.6);
    s.hero = origin;
    assert_eq!(
        ag.cast(&s, &c, || false, &mut Script::new(vec![2, 1, 0, 1])),
        Some(Pursues::Faces)
    );
    let mut ag = fighting(184);
    s.here = off(219.4);
    assert!(matches!(
        ag.cast(&s, &c, || false, &mut Script::new(vec![2, 1, 0, 1])),
        Some(Pursues::Strolls(..))
    ));
}

#[test]
fn come_on_runs_on_faces_above_three() {
    // docs/re/fight.md, "Melee: the AI's state 4" (`0x4E13CD`–`0x4E13E3`, #5578): `rand() % 11`
    // above 3 runs (4..=10), 0..=3 walks; a type not of class 5 upgrades on `rand() % 3 != 0`.
    use crate::spawning::Script;
    let skeleton = Mind::new(at(0.0, 0.0), 0x1, (true, false), None, SPEEDS, (48, 5));
    assert!(!skeleton.comes_on_runs(&mut Script::new(vec![0])));
    assert!(!skeleton.comes_on_runs(&mut Script::new(vec![3])));
    assert!(skeleton.comes_on_runs(&mut Script::new(vec![4])));
    assert!(skeleton.comes_on_runs(&mut Script::new(vec![7])));
    assert!(skeleton.comes_on_runs(&mut Script::new(vec![10])));
    let goblin = Mind::new(at(0.0, 0.0), 0x1, (true, false), None, SPEEDS, (76, 2));
    assert!(!goblin.comes_on_runs(&mut Script::new(vec![3, 0])));
    assert!(goblin.comes_on_runs(&mut Script::new(vec![3, 1])));
}

#[test]
fn the_queens_walk_test_measures_to_its_ways_next_point() {
    // docs/re/ai.md (`0x4DAB44`, #5581): the hornet queen compares its rounded distance to its
    // way's point 1 (`Walking::next`), not its walk's end (`Walking::target`).
    use crate::spawning::Script;
    let here = at(500.0, 50.0);
    let mut queen = fighting(casts::QUEEN);
    let cast = hornets_cast(1, (0, false), true);
    let walk_sight = |target, next| Pursuit {
        here,
        hero: at(800.0, 50.0),
        walk: Some(Walking {
            target,
            next,
            comes_on: false,
            runs: true,
        }),
        ..hornets_sight(300.0, false)
    };
    // 120 from walk's end, 60 from its way's next point: decides and circles.
    assert!(matches!(
        queen.cast(
            &walk_sight(at(620.0, 50.0), at(560.0, 50.0)),
            &cast,
            || true,
            &mut Script::new(vec![])
        ),
        Some(Pursues::Strolls(..))
    ));
    // 99.6 from next point (rounds to 100 >= 100): walks on; 99.4 (rounds to 99): circles.
    assert_eq!(
        queen.cast(
            &walk_sight(at(620.0, 50.0), at(599.6, 50.0)),
            &cast,
            || true,
            &mut Script::new(vec![])
        ),
        Some(Pursues::Faces)
    );
    assert!(matches!(
        queen.cast(
            &walk_sight(at(620.0, 50.0), at(599.4, 50.0)),
            &cast,
            || true,
            &mut Script::new(vec![])
        ),
        Some(Pursues::Strolls(..))
    ));
}

#[test]
fn anducars_guards_dropped_fire_checks_its_melees_band_and_layer() {
    // docs/re/ai.md (`0x51CFD0`, #5582): a dropped fire stands 1 tick within its melee's band
    // `[reach - BAND, reach + BAND]` on its layer, and 2 outside it or on another layer.
    use crate::spawning::Script;
    let plain = CastSight {
        at_hero: false,
        ..hornets_cast(0, (0, false), false)
    };
    let dropped = |d: f32, levels_meet: bool| {
        let mut guard = anducars_guard(None);
        let mut sight = hornets_sight(d, false);
        sight.levels_meet = levels_meet;
        // Fire cast (roll 1), deadline roll 0, then GUARD_ANSWERS roll 0 drops it.
        let answer = guard.cast(&sight, &plain, || true, &mut Script::new(vec![1, 0, 0]));
        assert_eq!(answer, Some(Pursues::Faces));
        guard.band_waits
    };
    let reach = reach_f32(anducars_guard(None).size(), SIZE);
    assert_eq!(dropped(reach, true), 1);
    assert_eq!(dropped(reach - BAND, true), 1);
    assert_eq!(dropped(reach + BAND, true), 1);
    assert_eq!(dropped(reach - BAND - 1.0, true), 2);
    assert_eq!(dropped(reach + BAND + 1.0, true), 2);
    assert_eq!(dropped(270.0, true), 2);
    assert_eq!(dropped(reach, false), 2);
}

#[test]
fn a_larva_and_the_demon_prince_stay_unturned_unless_placed() {
    // docs/re/ai.md (`0x4D9789`, `0x4D8578`, #5584): the larva's walk / 1-in-3 and the demon
    // prince's stand answer `Pursues::Stays` (leaving facing) when not placed, and `None` when
    // placed (sub-state 5); the mark 8, keep-back and black magician 10 keep `Pursues::Faces`.
    use crate::spawning::Script;
    let mut larva = fighting(191);
    let cast = hornets_cast(0, (0, false), false);
    let mut near = hornets_sight(100.0, false);
    assert_eq!(
        larva.cast(&near, &cast, || true, &mut Script::new(vec![0])),
        Some(Pursues::Stays)
    );
    near.walk = Some(Walking {
        target: at(200.0, 0.0),
        next: at(200.0, 0.0),
        comes_on: false,
        runs: true,
    });
    assert_eq!(
        larva.cast(&near, &cast, || true, &mut Script::new(vec![])),
        Some(Pursues::Stays)
    );
    // Placed (2nd of hero's list standing right beside 1st): answers None so melee places it.
    let mut placed_sight = hornets_sight(100.0, false);
    placed_sight.listed = Some((1, at(0.0, 0.0)));
    assert_eq!(
        larva.cast(&placed_sight, &cast, || true, &mut Script::new(vec![0])),
        None
    );
    // Demon prince beyond reach + 30 with a member counted, coin 1: Stays unless placed.
    let mut prince = fighting(185);
    let reach = reach_f32(prince.size(), SIZE);
    let mut counted = cast;
    counted.group.near = 1;
    let far = hornets_sight(reach + 35.0, false);
    assert_eq!(
        prince.cast(&far, &counted, || true, &mut Script::new(vec![1])),
        Some(Pursues::Stays)
    );
    let mut far_placed = far;
    far_placed.listed = Some((1, at(0.0, 0.0)));
    assert_eq!(
        prince.cast(&far_placed, &counted, || true, &mut Script::new(vec![1])),
        None
    );
}

#[test]
fn a_special_keeping_substate_0_refuses_event_0x100_until_another_substate_is_written() {
    // docs/re/fight.md, "The stand under the special mode"; docs/re/ai.md, "Foes among the
    // creatures" (`0x52FA63`–`0x52FB2B`): a decision of the sub-state 0 whose special answers 1
    // keeping its sub-state keeps `deciding`, refusing `sent_at()`, until a decision writes
    // another sub-state.
    use crate::spawning::Script;
    let base_cast = CastSight {
        now: 100.0,
        at_hero: false,
        ..hornets_cast(0, (0, false), false)
    };
    // Mark 1 caster (`80`): turn (`Faces`) and stand keep sub-state 0; band walk (`KeepsBand`)
    // writes sub-state 1 and cast (`Casts`) writes AI state 6, both allowing `sent_at()`.
    let mut skeleton = Mind::new(at(0.0, 0.0), 0x1, (true, false), None, SPEEDS, (80, 5));
    assert!(skeleton.sent_at() && !skeleton.sent_at());
    skeleton.cast_deadline = 200.0;
    let in_band = hornets_sight(270.0, false);
    assert_eq!(
        skeleton.cast(
            &in_band,
            &base_cast,
            || true,
            &mut Script::new(vec![1, 0, 0])
        ),
        Some(Pursues::Faces)
    );
    assert!(!skeleton.sent_at());
    // Standing out its count keeps sub-state 0 too.
    assert_eq!(
        skeleton.cast(&in_band, &base_cast, || true, &mut Script::new(vec![])),
        Some(Pursues::Faces)
    );
    assert!(!skeleton.sent_at());
    // A run about the target (`Strolls`) keeps sub-state 0.
    skeleton.stands = 0;
    skeleton.cast_deadline = casts::NO_DEADLINE;
    assert!(matches!(
        skeleton.cast(
            &in_band,
            &base_cast,
            || true,
            &mut Script::new(vec![1, 0, 2, 0, 0])
        ),
        Some(Pursues::Strolls(..))
    ));
    assert!(!skeleton.sent_at());
    // Walking into the band (`KeepsBand`) writes sub-state 1 -> accepts `sent_at()`.
    skeleton.stands = 0;
    let far = hornets_sight(500.0, false);
    assert!(matches!(
        skeleton.cast(&far, &base_cast, || true, &mut Script::new(vec![1])),
        Some(Pursues::KeepsBand(_))
    ));
    assert!(skeleton.sent_at() && !skeleton.sent_at());
    // Casting (`Casts`) writes AI state 6 -> accepts `sent_at()`; `cast_ends()` restores sub-state 0.
    skeleton.stands = 0;
    skeleton.banding = false;
    skeleton.cast_deadline = casts::NO_DEADLINE;
    assert!(matches!(
        skeleton.cast(
            &in_band,
            &base_cast,
            || true,
            &mut Script::new(vec![1, 2, 0])
        ),
        Some(Pursues::Casts { .. })
    ));
    assert!(skeleton.sent_at());
    skeleton.deciding = false;
    skeleton.cast_ends();
    assert!(!skeleton.sent_at());

    // Mark 8 magician (`266`): turn keeps sub-state 0; walking writes sub-state 1; run writes
    // sub-state 6; `stand_ends` `Refused` restores sub-state 0 while `Strikes`/`Flees` clear it.
    let mut mage = fighting(266);
    mage.level = 10;
    mage.cast_deadline = 200.0;
    assert!(!mage.sent_at());
    let walking_sight = Pursuit {
        walk: Some(Walking {
            target: at(400.0, 0.0),
            next: at(400.0, 0.0),
            comes_on: false,
            runs: false,
        }),
        ..hornets_sight(270.0, false)
    };
    assert_eq!(
        mage.cast(
            &walking_sight,
            &base_cast,
            || true,
            &mut Script::new(vec![])
        ),
        Some(Pursues::Faces)
    );
    assert!(mage.sent_at());
    // Anducar's copy walking keeps sub-state 0 (`0x4D6D0A`).
    let mut anducar = fighting(casts::ANDUCAR);
    assert_eq!(
        anducar.cast(
            &walking_sight,
            &base_cast,
            || true,
            &mut Script::new(vec![])
        ),
        Some(Pursues::Faces)
    );
    assert!(!anducar.sent_at());
    // Mark 8 run writes sub-state 6 (`0x4D6BDD`).
    let mut runner = fighting(266);
    runner.cast_deadline = 200.0;
    assert!(matches!(
        runner.cast(
            &in_band,
            &base_cast,
            || false,
            &mut Script::new(vec![0, 0, 0])
        ),
        Some(Pursues::Strolls(..))
    ));
    assert!(runner.sent_at());
    // `stand_ends`: `Refused` restores sub-state 0; `Strikes` clears it.
    let mut standing = fighting(266);
    standing.deciding = false;
    standing.stands = 2;
    let mut too_close = hornets_sight(10.0, false);
    too_close.targeted = true;
    assert_eq!(
        standing.cast(&too_close, &base_cast, || true, &mut Script::new(vec![])),
        Some(Pursues::Refused)
    );
    assert!(!standing.sent_at());
    standing.stands = 2;
    let mut strikes_sight = hornets_sight(200.0, false);
    strikes_sight.targeted = true;
    assert!(matches!(
        standing.cast(
            &strikes_sight,
            &base_cast,
            || true,
            &mut Script::new(vec![0])
        ),
        Some(Pursues::Strikes(_))
    ));
    assert!(standing.sent_at());

    // Ice druid stroll (`0x4D7E3C`), demon prince run (`0x4D85B5`), elite minimummy run
    // (`0x4D9666`), blinker walking in band (`0x4D71EB`), and Anducar's guard walking, run > 80,
    // dropped fire, and `band_answer` all leave sub-state 0.
    let mut ice_druid = fighting(141);
    assert!(matches!(
        ice_druid.cast(&in_band, &base_cast, || true, &mut Script::new(vec![1, 0])),
        Some(Pursues::Strolls(..))
    ));
    assert!(ice_druid.sent_at());

    let mut prince = fighting(185);
    let mut counted = base_cast;
    counted.group.near = 1;
    assert!(matches!(
        prince.cast(
            &hornets_sight(100.0, false),
            &counted,
            || true,
            &mut Script::new(vec![0])
        ),
        Some(Pursues::Strolls(..))
    ));
    assert!(prince.sent_at());

    let mut mummy = fighting(192);
    let mut elite = base_cast;
    elite.elite = true;
    mummy.cast_deadline = 200.0;
    assert!(matches!(
        mummy.cast(
            &hornets_sight(300.0, false),
            &elite,
            || true,
            &mut Script::new(vec![0])
        ),
        Some(Pursues::Strolls(..))
    ));
    assert!(mummy.sent_at());

    let mut blinker = fighting(271);
    let blinker_walk = Pursuit {
        walk: Some(Walking {
            target: at(500.0, 0.0),
            next: at(500.0, 0.0),
            comes_on: false,
            runs: false,
        }),
        ..hornets_sight(400.0, false)
    };
    assert_eq!(
        blinker.cast(&blinker_walk, &base_cast, || true, &mut Script::new(vec![])),
        Some(Pursues::Faces)
    );
    assert!(blinker.sent_at());

    let mut guard = anducars_guard(None);
    assert_eq!(
        guard.cast(
            &walking_sight,
            &base_cast,
            || true,
            &mut Script::new(vec![1])
        ),
        Some(Pursues::Faces)
    );
    assert!(guard.sent_at());
    let mut guard = anducars_guard(None);
    guard.cast_deadline = 150.0;
    assert!(matches!(
        guard.cast(
            &in_band,
            &base_cast,
            || false,
            &mut Script::new(vec![0, 0, 0, 1])
        ),
        Some(Pursues::Strolls(..))
    ));
    assert!(guard.sent_at());
    let mut guard = anducars_guard(None);
    assert_eq!(
        guard.cast(
            &in_band,
            &base_cast,
            || true,
            &mut Script::new(vec![1, 0, 0])
        ),
        Some(Pursues::Faces)
    );
    assert!(guard.sent_at());
    // `band_answer` when `!band_walks` (staying in band on answer 0) leaves sub-state 0:
    // angle 180 puts the run point at `(-30, 0)`, within `GUARD_RUN_NEAR` (80) -> `decided = Faces`,
    // then `GUARD_ANSWERS` roll 0 falls into `band_answer` (`band_waits > 0`, sub-state 1/2).
    let mut guard = anducars_guard(None);
    guard.cast_deadline = 150.0;
    assert_eq!(
        guard.cast(
            &in_band,
            &base_cast,
            || true,
            &mut Script::new(vec![0, 0, 180, 0])
        ),
        Some(Pursues::Faces)
    );
    assert!(guard.sent_at());

    // `ordered_art` (`MakesArt`) leaves sub-state 0 into AI state 11.
    let mut artist = fighting(701);
    assert!(matches!(
        artist.cast(
            &hornets_sight(100.0, false),
            &base_cast,
            || true,
            &mut Script::new(vec![1, 0])
        ),
        Some(Pursues::MakesArt { .. })
    ));
    assert!(artist.sent_at());

    // `walk_goes_on`: end of a flight restores sub-state 0; end of another walk leaves sub-state 6.
    let mut flyer = fighting(76);
    flyer.deciding = false;
    flyer.walks_on = true;
    flyer.in_flight = true;
    flyer.walk_goes_on(false);
    assert!(!flyer.sent_at());
    let mut walker = fighting(76);
    walker.deciding = true;
    walker.walks_on = true;
    walker.walk_goes_on(false);
    assert!(walker.sent_at());

    // `pursue` `Refused` (stepped back on another level, or steered counters > 3) restores sub-state 0.
    let mut other_layer = fighting(76);
    other_layer.stepped = true;
    let mut off_level = hornets_sight(130.0, false);
    off_level.levels_meet = false;
    assert_eq!(
        other_layer.pursue(&off_level, || true, &mut Script::new(vec![])),
        Some(Pursues::Refused)
    );
    assert!(!other_layer.sent_at());
    let mut steered = fighting(76);
    steered.comes = 4;
    steered.mirrors = 4;
    let mut moving_off = off_level;
    moving_off.walk = Some(Walking {
        target: at(130.0, 0.0),
        next: at(130.0, 0.0),
        comes_on: true,
        runs: false,
    });
    assert_eq!(
        steered.pursue(&moving_off, || true, &mut Script::new(vec![])),
        Some(Pursues::Refused)
    );
    assert!(!steered.sent_at());
}

#[test]
fn an_idle_hostiles_look_weighs_the_hero_in_her_place_in_the_sectors_list() {
    // docs/re/ai.md, "Foes among the creatures" (`0x5433F2`–`0x54361A`): the hero is weighed as
    // any creature of the sector; taken after an earlier creature, she becomes the target again.
    use crate::spawning::Script;
    let goblin = Mind::new(
        at(1_000.0, 500.0),
        0x1,
        (false, true),
        None,
        SPEEDS,
        (76, 2),
    );
    let here = at(1_000.0, 500.0);
    let hero = at(1_400.0, 500.0);
    let fighter = Foe {
        at: at(1_200.0, 500.0),
        takes_on: true,
        size: SIZE,
        creature: GOBLIN,
        side: FIGHTERS,
        fights: true,
        marked: false,
        hero: false,
    };
    let hero_foe = |fights: bool| Foe {
        at: hero,
        takes_on: true,
        size: SIZE,
        creature: 1,
        side: HEROES,
        fights,
        marked: false,
        hero: true,
    };
    // Hero after the fighter: fighting hero rolls 1 -> overwrites fighter (None); rolls 0 -> keeps fighter.
    let list = [fighter, hero_foe(true)];
    assert_eq!(
        goblin.picks_foe((here, hero), &list, false, &mut Script::new(vec![2, 1, 1])),
        None
    );
    assert_eq!(
        goblin.picks_foe((here, hero), &list, false, &mut Script::new(vec![2, 1, 0])),
        Some(0)
    );
    // Hero before the fighter: fighter taken after her wins.
    let reversed = [hero_foe(true), fighter];
    assert_eq!(
        goblin.picks_foe(
            (here, hero),
            &reversed,
            false,
            &mut Script::new(vec![2, 1, 1])
        ),
        Some(1)
    );
    // Non-fighting hero is not admitted for a plain looker (no roll drawn), keeping the fighter.
    let mut script = Script::new(vec![2, 1, 1]);
    assert_eq!(
        goblin.picks_foe(
            (here, hero),
            &[fighter, hero_foe(false)],
            false,
            &mut script
        ),
        Some(0)
    );
    assert_eq!(script.taken(), 2);
    // Side 5 admits the non-fighting hero too and overwrites the earlier fighter.
    let mut rider = goblin;
    rider.side = LOOKS_ALWAYS;
    assert_eq!(
        rider.picks_foe(
            (here, hero),
            &[fighter, hero_foe(false)],
            false,
            &mut Script::new(vec![0, 1, 1])
        ),
        None
    );
}

#[test]
fn animals_townsfolk_and_partners_far_dormancy_sets_the_timer_by_rounded_distance() {
    // docs/re/ai.md, "A behaviour's far dormancy" (`0x4EF3BC`–`0x4EF448`, `0x4EFFE3`–`0x4F0079`,
    // `0x4F065A`–`0x4F06F0`, `0x4F0B49`–`0x4F0BCF`): rounded distances, `k = 150` for wild
    // animals and `k = 250` for farm animals, townsfolk and followers of the flag 4.
    use crate::spawning::Script;
    let mut wild = Mind::new(at(0.0, 0.0), WILD, (false, false), None, SPEEDS, (512, 6));
    wild.active = true;
    assert!(!wild.is_far(1_500.4, 1.0));
    assert!(wild.is_far(1_500.6, 1.0));
    wild.dormant_far(1_649.4, &mut Script::new(vec![3]));
    assert!(!wild.active);
    assert_eq!(wild.clock, wild.period - 10.0 + 4.0 * FAR_ROLL_SHARE);
    wild.active = true;
    wild.dormant_far(1_650.0, &mut Script::new(vec![0]));
    assert_eq!(wild.clock, wild.period - 11.0 + FAR_ROLL_SHARE);

    let mut farm = Mind::new(at(0.0, 0.0), FARM, (false, false), None, SPEEDS, (520, 6));
    farm.active = true;
    assert!(!farm.is_far(1_500.4, 1.0));
    assert!(farm.is_far(1_500.6, 1.0));
    farm.dormant_far(1_749.4, &mut Script::new(vec![2]));
    assert!(!farm.active);
    assert_eq!(farm.clock, farm.period - 6.0 + 3.0 * FAR_ROLL_SHARE);
    farm.active = true;
    farm.dormant_far(1_750.0, &mut Script::new(vec![0]));
    assert_eq!(farm.clock, farm.period - 7.0 + FAR_ROLL_SHARE);

    let mut folk = Mind::new(
        at(0.0, 0.0),
        TOWNSFOLK,
        (false, false),
        None,
        SPEEDS,
        (640, 3),
    );
    folk.active = true;
    assert!(!folk.is_far(600.4, 1.0));
    assert!(folk.is_far(600.6, 1.0));
    assert!(!folk.is_far(1_200.4, 2.0));
    assert!(folk.is_far(1_200.6, 2.0));
    folk.dialogue = true;
    assert!(!folk.is_far(2_000.0, 1.0));
    folk.dialogue = false;
    folk.active = false;
    assert!(!folk.is_far(2_000.0, 1.0));
    folk.active = true;
    folk.dormant_far(750.0, &mut Script::new(vec![5]));
    assert!(!folk.active);
    assert_eq!(folk.clock, folk.period - 3.0 + 6.0 * FAR_ROLL_SHARE);

    let mut guard = Mind::new(at(0.0, 0.0), GUARD, (false, false), None, SPEEDS, (76, 7));
    guard.active = true;
    assert!(!guard.is_far(2_000.0, 1.0));

    let mut partner = Mind::new(
        at(0.0, 0.0),
        TOWNSFOLK,
        (false, false),
        None,
        SPEEDS,
        (229, 3),
    );
    partner.active = true;
    assert!(!partner.partner_far(1_500.4, &mut Script::new(vec![1])) && partner.active);
    assert!(partner.partner_far(1_500.6, &mut Script::new(vec![1])) && !partner.active);
    assert_eq!(partner.clock, partner.period - 6.0 + 2.0 * FAR_ROLL_SHARE);
}

#[test]
fn the_god_and_anducar_and_his_demon_halve_or_quarter_their_cast_deadline() {
    // docs/re/ai.md, "The casters' deadline" (`0x4D6A12`, `0x4D6A2F`, `0x4D6F42`, `0x4D6F5F`):
    // 144 and 182 halve `n + D` on a cast, 183 quarters it; before `n > D` (or `D/3`), each
    // waits until its halved or quartered second passes.
    use crate::spawning::Script;
    let sight = hornets_sight(380.0, false);
    let cast_at = |now: f64, at_hero: bool| CastSight {
        now,
        at_hero,
        hostiles: 26,
        target_level: 1,
        ..hornets_cast(0, (0, false), false)
    };
    // Level 10, not elite, 26 hostiles, roll 0 -> `D = floor(32 * 29 / 30) = 30`.
    assert_eq!(casts::deadline(10, false, 26, 0), 30);

    // Anducar (182) at `n = 10`: deadline becomes `floor((10 + 30) / 2) = 20`, waits at 20, casts at 21.
    let mut anducar = fighting(casts::ANDUCAR);
    anducar.level = 10;
    assert!(matches!(
        anducar.cast(
            &sight,
            &cast_at(10.4, false),
            || true,
            &mut Script::new(vec![1, 0, 0, 0])
        ),
        Some(Pursues::Casts { .. })
    ));
    assert_eq!(anducar.cast_deadline, 20.0);
    // At 20.9, deadline 20 has not passed (`20 < 20` is false): does not cast.
    assert!(matches!(
        anducar.cast(
            &sight,
            &cast_at(20.9, false),
            || true,
            &mut Script::new(vec![1, 0, 0, 0])
        ),
        Some(Pursues::Strolls(..))
    ));
    anducar.stands = 0;
    // At 21.0, deadline 20 has passed (`20 < 21`): casts, renewing to `floor((21 + 30) / 2) = 25`.
    assert!(matches!(
        anducar.cast(
            &sight,
            &cast_at(21.0, false),
            || true,
            &mut Script::new(vec![1, 0, 0, 0])
        ),
        Some(Pursues::Casts { .. })
    ));
    assert_eq!(anducar.cast_deadline, 25.0);
    // Past `D = 30` (at `n = 31`): renewed deadline `floor((31 + 30) / 2) = 30 < 31`, already passed!
    assert!(matches!(
        anducar.cast(
            &sight,
            &cast_at(31.0, false),
            || true,
            &mut Script::new(vec![1, 0, 0, 0])
        ),
        Some(Pursues::Casts { .. })
    ));
    assert_eq!(anducar.cast_deadline, 30.0);
    assert!(matches!(
        anducar.cast(
            &sight,
            &cast_at(31.1, false),
            || true,
            &mut Script::new(vec![1, 0, 0, 0])
        ),
        Some(Pursues::Casts { .. })
    ));

    // The god (144): halves on cast (`floor((10 + 30) / 2) = 20`), but keeps full `n + D` on plant cage.
    let mut god = fighting(casts::GOD);
    god.level = 10;
    assert!(matches!(
        god.cast(
            &sight,
            &cast_at(10.0, false),
            || true,
            &mut Script::new(vec![1, 0, 0, 0])
        ),
        Some(Pursues::Casts { .. })
    ));
    assert_eq!(god.cast_deadline, 20.0);
    let mut god_cage = fighting(casts::GOD);
    god_cage.level = 10;
    let cage_sight = hornets_sight(500.0, false);
    assert!(matches!(
        god_cage.cast(
            &cage_sight,
            &cast_at(10.0, true),
            || true,
            &mut Script::new(vec![2, 0])
        ),
        Some(Pursues::Casts {
            spell: casts::CAGE,
            ..
        })
    ));
    assert_eq!(god_cage.cast_deadline, 40.0);

    // Anducar's demon (183): quarters `n + D` (`floor((5 + 30) / 4) = 8`), waits at 8, casts at 9;
    // past `D / 3 = 10` (at `n = 11`), `floor((11 + 30) / 4) = 10 < 11`, casts at once.
    let mut demon = fighting(casts::ANDUCARS_DEMON);
    demon.level = 10;
    assert!(matches!(
        demon.cast(
            &sight,
            &cast_at(5.0, false),
            || true,
            &mut Script::new(vec![1, 0, 0, 0])
        ),
        Some(Pursues::Casts { .. })
    ));
    assert_eq!(demon.cast_deadline, 8.0);
    assert!(matches!(
        demon.cast(
            &sight,
            &cast_at(8.9, false),
            || true,
            &mut Script::new(vec![1, 0, 0, 0])
        ),
        Some(Pursues::Strolls(..))
    ));
    demon.stands = 0;
    assert!(matches!(
        demon.cast(
            &sight,
            &cast_at(9.0, false),
            || true,
            &mut Script::new(vec![1, 0, 0, 0])
        ),
        Some(Pursues::Casts { .. })
    ));
    assert_eq!(demon.cast_deadline, 9.0);
    assert!(matches!(
        demon.cast(
            &sight,
            &cast_at(11.0, false),
            || true,
            &mut Script::new(vec![1, 0, 0, 0])
        ),
        Some(Pursues::Casts { .. })
    ));
    assert_eq!(demon.cast_deadline, 10.0);
    assert!(matches!(
        demon.cast(
            &sight,
            &cast_at(11.1, false),
            || true,
            &mut Script::new(vec![1, 0, 0, 0])
        ),
        Some(Pursues::Casts { .. })
    ));
}

#[test]
fn a_melee_fighter_in_mid_strike_is_woken_into_behaviour_and_runs_state_4_0() {
    use crate::spawning::Script;
    let mut rng = Rng::of(51, 39, 7);

    // `dormant(striking)`: a fighting melee creature in state 0.0 (`!active && !mid_strike_4 &&
    // !to_door && !ranged`) is dormant while striking, but not if idle-only (`striking == false`),
    // already `active`, `mid_strike_4`, `to_door`, or `ranged`.
    let mut guard = Mind::new(
        Spot::default(),
        0x4000,
        (false, false),
        None,
        SPEEDS,
        (76, 7),
    );
    guard.fighting = true;
    assert!(guard.dormant(true));
    assert!(!guard.dormant(false));
    guard.to_door = true;
    assert!(!guard.dormant(true));
    guard.to_door = false;
    guard.active = true;
    assert!(!guard.dormant(true));
    guard.active = false;
    guard.mid_strike_4 = true;
    assert!(!guard.dormant(true));
    guard.mid_strike_4 = false;
    guard.ranged = true;
    assert!(!guard.dormant(true));

    // `run_timer` (non-striking) does NOT wake a fighting melee creature, whereas `think` with
    // `striking == true` wakes it on timer expiry and puts a behaviour creature into `active`.
    let mut timed = Mind::new(
        Spot::default(),
        0x4001,
        (false, false),
        None,
        SPEEDS,
        (76, 7),
    );
    timed.fighting = true;
    timed.clock = 0.0;
    timed.run_timer(timed.period + 0.1, (false, false), &mut rng);
    assert!(!timed.awake());

    let mut think_guard = Mind::new(
        Spot::default(),
        0x4001,
        (false, false),
        None,
        SPEEDS,
        (76, 7),
    );
    think_guard.fighting = true;
    think_guard.clock = 0.0;
    let striking_timer = Senses {
        striking: true,
        ..sensing(200.0, think_guard.period + 0.1, (false, false, false))
    };
    think_guard.think(&striking_timer, |_| true, || false, |_| true, &mut rng);
    assert!(think_guard.active);

    // Without a behaviour bit, waking in mid-strike does not set `active`.
    let mut plain = goblin();
    plain.flags = 0x1;
    plain.clock = 0.0;
    let plain_timer = Senses {
        striking: true,
        ..sensing(200.0, plain.period + 0.1, (false, false, false))
    };
    plain.think(&plain_timer, |_| true, || false, |_| true, &mut rng);
    assert!(!plain.active);

    // Peaceful hero look wakes a peaceful melee fighter in mid-strike (`0x547944`), while hostile
    // look still skips a striking creature (`0x54782F`) and does not ask an idle action.
    let mut peaceful = Mind::new(
        Spot::default(),
        0x4000,
        (false, false),
        None,
        SPEEDS,
        (76, 7),
    );
    peaceful.fighting = true;
    peaceful.clock = 0.0;
    let look_striking = Senses {
        hero_idle: true,
        striking: true,
        ..sensing(200.0, 0.1, (true, false, false))
    };
    peaceful.think(&look_striking, |_| true, || false, |_| true, &mut rng);
    assert!(peaceful.active);

    let mut hostile_guard = Mind::new(
        Spot::default(),
        0x4000,
        (false, false),
        None,
        SPEEDS,
        (76, 2),
    );
    hostile_guard.fighting = true;
    hostile_guard.clock = 0.0;
    let thought = hostile_guard.think(&look_striking, |_| true, || false, |_| true, &mut rng);
    assert!(!hostile_guard.active && thought == Thought::default());

    // Woken while `after_shot()` and `striking`, it takes the striking branch rather than
    // setting `shot_woken`.
    let mut after_shot = Mind::new(
        Spot::default(),
        0x4000,
        (false, true),
        None,
        SPEEDS,
        (76, 7),
    );
    after_shot.fighting = true;
    after_shot.ranged = true;
    after_shot.shot = true;
    after_shot.clock = 0.0;
    after_shot.think(&look_striking, |_| true, || false, |_| true, &mut rng);
    assert!(!after_shot.woken_after_shot() && after_shot.active);

    // Wake-only group alarm reaches a striking melee fighter in state 0.0, setting `awake` and
    // resetting `clock` to `period`, but not one already `active` or `mid_strike_4`.
    let mut ally = Mind::new(
        Spot::default(),
        0x4000,
        (false, false),
        None,
        SPEEDS,
        (76, 7),
    );
    ally.group = Some(9);
    ally.fighting = true;
    ally.clock = 0.5;
    assert!(ally.wakes(9, true));
    assert!(ally.awake() && (ally.clock - ally.period).abs() < 1e-6);
    ally.awake = false;
    ally.active = true;
    assert!(!ally.wakes(9, true));
    ally.active = false;
    ally.mid_strike_4 = true;
    assert!(!ally.wakes(9, true));

    // A guard woken mid-strike runs `guards()` while `fighting == true` and enters state 4.0
    // (`mid_strike_4 == true`); a non-fighting guard entering fight keeps `mid_strike_4 == false`.
    let mut fresh_guard = Mind::new(
        Spot::default(),
        0x4000,
        (false, false),
        None,
        SPEEDS,
        (76, 7),
    );
    fresh_guard.active = true;
    assert!(fresh_guard.guards(Spot::default(), at(300.0, 0.0)));
    assert!(!fresh_guard.active && !fresh_guard.mid_strike_4 && fresh_guard.fighting);

    let mut mid_guard = Mind::new(
        Spot::default(),
        0x4000,
        (false, false),
        None,
        SPEEDS,
        (76, 7),
    );
    mid_guard.fighting = true;
    mid_guard.active = true;
    assert!(mid_guard.guards(at(1_000.0, 0.0), at(1_300.0, 0.0)));
    assert!(
        !mid_guard.active && mid_guard.mid_strike_4 && mid_guard.deciding && mid_guard.fighting
    );

    // Mid-strike state 4.0 (`striking: true, mid_strike_4: true`): `decides_first` clears counters
    // and tests wounded flight, skipping dodge/band; when `!mid_strike_4`, it returns `None`
    // untouched.
    let wounded = |d: f32| Pursuit {
        striking: true,
        health: Some((1, 100)),
        ..listed(at(-d, 0.0), 0, at(-d, 0.0))
    };
    let mut non_deciding = goblin();
    non_deciding.comes = 3;
    non_deciding.mirrors = 2;
    non_deciding.mid_strike_4 = false;
    assert_eq!(
        non_deciding.decides_first(&wounded(120.0), &mut Script::new(vec![0])),
        None
    );
    assert_eq!((non_deciding.comes, non_deciding.mirrors), (3, 2));

    let mut fleeing = goblin();
    fleeing.mid_strike_4 = true;
    fleeing.comes = 3;
    fleeing.mirrors = 2;
    fleeing.shots.raise();
    assert!(matches!(
        fleeing.decides_first(&wounded(120.0), &mut Script::new(vec![0])),
        Some(Pursues::Flees(_))
    ));
    assert!(!fleeing.mid_strike_4);
    assert_eq!((fleeing.comes, fleeing.mirrors), (0, 0));
    assert_eq!(fleeing.chain(), 1.0);

    // Mid-strike `pursue` in state 4.0: stays in 4.0 (`mid_strike_4 == true`) when within give-up,
    // without bow switch and without flight; gives up strictly beyond `GIVES_UP`; switches to bow
    // strictly beyond `reach + TAKES_BOW_BEYOND`; flees when wounded if `decides_first` was not
    // asked, and does NOT re-roll flight when `decides_first` already asked.
    let mut staying = goblin();
    staying.mid_strike_4 = true;
    staying.comes = 4;
    staying.mirrors = 5;
    staying.shots.raise();
    let at_give_up = Pursuit {
        striking: true,
        here: at(500.0, 0.0),
        hero: at(GIVES_UP + 500.0, 0.0),
        health: Some((100, 100)),
        ..listed(at(500.0, 0.0), 0, at(500.0, 0.0))
    };
    assert_eq!(staying.pursue(&at_give_up, || true, &mut rng), None);
    assert!(staying.mid_strike_4 && staying.fighting);
    assert_eq!((staying.comes, staying.mirrors), (0, 0));
    assert_eq!(staying.chain(), 1.0);

    let past_give_up = Pursuit {
        striking: true,
        health: Some((100, 100)),
        ..listed(at(-(GIVES_UP + 1.0), 0.0), 0, at(-(GIVES_UP + 1.0), 0.0))
    };
    assert_eq!(
        staying.pursue(&past_give_up, || true, &mut rng),
        Some(Pursues::GivesUp)
    );
    assert!(!staying.fighting && !staying.mid_strike_4);

    let mut bowman = goblin();
    bowman.mid_strike_4 = true;
    bowman.takes_bow = true;
    let reach = reach_f32(bowman.size(), SIZE);
    let at_bow_edge = Pursuit {
        striking: true,
        health: Some((100, 100)),
        ..listed(
            at(-(reach + TAKES_BOW_BEYOND), 0.0),
            0,
            at(-(reach + TAKES_BOW_BEYOND), 0.0),
        )
    };
    assert_eq!(bowman.pursue(&at_bow_edge, || true, &mut rng), None);
    let past_bow_edge = Pursuit {
        striking: true,
        health: Some((100, 100)),
        ..listed(
            at(-(reach + TAKES_BOW_BEYOND + 1.0), 0.0),
            0,
            at(-(reach + TAKES_BOW_BEYOND + 1.0), 0.0),
        )
    };
    assert!(matches!(
        bowman.pursue(&past_bow_edge, || true, &mut Script::new(vec![0])),
        Some(Pursues::TakesBow(_))
    ));
    assert!(!bowman.mid_strike_4);

    // Direct `pursue` without `decides_first` triggers mid-strike wounded flight...
    let mut direct_flee = goblin();
    direct_flee.mid_strike_4 = true;
    assert!(matches!(
        direct_flee.pursue(&wounded(120.0), || true, &mut Script::new(vec![0])),
        Some(Pursues::Flees(_))
    ));
    assert!(!direct_flee.mid_strike_4);
    // ...while if `decides_first` already ran and did not flee, `pursue` does not re-roll flight.
    let mut asked_once = goblin();
    asked_once.mid_strike_4 = true;
    assert_eq!(
        asked_once.decides_first(&wounded(120.0), &mut Script::new(vec![1])),
        None
    );
    assert_eq!(
        asked_once.pursue(&wounded(120.0), || true, &mut Script::new(vec![0])),
        None
    );
}

#[test]
fn a_medium_spider_in_a_group_turns_its_mark_to_0x400_on_a_missed_shot_and_back_to_4() {
    use crate::spawning::Script;
    let here = at(0.0, 0.0);
    let sight = Pursuit {
        here,
        hero: at(120.0, 0.0),
        ..listed(here, 0, at(120.0, 0.0))
    };
    let base_cast = hornets_cast(0, (0, false), false);
    let spider_in_group = |group: Option<u32>| {
        let mut mind = Mind::new(
            here,
            0x1,
            (true, false),
            group,
            SPEEDS,
            (crate::undead::MEDIUM_SPIDER, 2),
        );
        assert!(mind.sent_at());
        mind
    };
    // Without a group: shoots and keeps mark 4.
    let mut lone = spider_in_group(None);
    assert!(matches!(
        lone.cast(&sight, &base_cast, || true, &mut Script::new(vec![0])),
        Some(Pursues::Casts {
            spell: casts::SPIDER_SHOT,
            variant: 0,
        })
    ));
    assert_eq!(lone.mark(), casts::MARK_4);

    // In a group, hitting `SPIDER_SHOOTS_ON` (2) shoots and keeps mark 4.
    let mut hits = spider_in_group(Some(7));
    assert!(matches!(
        hits.cast(
            &sight,
            &base_cast,
            || true,
            &mut Script::new(vec![casts::SPIDER_SHOOTS_ON]),
        ),
        Some(Pursues::Casts {
            spell: casts::SPIDER_SHOT,
            variant: 0,
        })
    ));
    assert_eq!(hits.mark(), casts::MARK_4);

    // In a group, missing the 1-in-3 roll turns its mark from 4 to `0x400` and returns `None`.
    let mut misses = spider_in_group(Some(7));
    assert_eq!(
        misses.cast(&sight, &base_cast, || true, &mut Script::new(vec![0])),
        None
    );
    assert_eq!(misses.mark(), casts::GOBLINS_MARK);

    // In the goblins' `0x400` case, a group member not striking turns the spider's mark back to 4.
    let mut back_by_member = misses.clone();
    assert_eq!(
        back_by_member.cast(
            &sight,
            &CastSight {
                group_non_striker: true,
                ..base_cast
            },
            || true,
            &mut Script::new(vec![0]),
        ),
        None
    );
    assert_eq!(back_by_member.mark(), casts::MARK_4);

    // With a second striker and no non-striker, the spider keeps `0x400` and runs round.
    let mut keeps_goblin = misses.clone();
    assert!(matches!(
        keeps_goblin.cast(
            &sight,
            &CastSight {
                striker: Some((at(50.0, 0.0), SIZE)),
                group_non_striker: false,
                ..base_cast
            },
            || true,
            &mut Script::new(vec![90]),
        ),
        Some(Pursues::Strolls(_, true))
    ));
    assert_eq!(keeps_goblin.mark(), casts::GOBLINS_MARK);

    // Without a group, the `0x400` case turns the spider's mark back to 4.
    let mut ungrouped = misses;
    ungrouped.group = None;
    assert_eq!(
        ungrouped.cast(&sight, &base_cast, || true, &mut Script::new(vec![0])),
        None
    );
    assert_eq!(ungrouped.mark(), casts::MARK_4);

    // A regular goblin of mark `0x400` never turns its mark to 4.
    let mut goblin = Mind::new(here, 0x1, (true, false), Some(7), SPEEDS, (76, 2));
    assert!(goblin.sent_at());
    assert_eq!(goblin.mark(), casts::GOBLINS_MARK);
    assert_eq!(
        goblin.cast(
            &sight,
            &CastSight {
                group_non_striker: true,
                ..base_cast
            },
            || true,
            &mut Script::new(vec![0]),
        ),
        None
    );
    assert_eq!(goblin.mark(), casts::GOBLINS_MARK);
}

#[test]
fn parting_refuses_ridden_black_horse_princes_guards_busy_and_hero_busy() {
    use crate::spawning::Script;
    let home = at(1000.0, 1000.0);
    let base = Parting {
        crowded: true,
        on_ground: true,
        ..Parting::default()
    };
    let make = |creature, class| {
        Mind::new(
            home,
            TOWNSFOLK,
            (true, true),
            None,
            SPEEDS,
            (creature, class),
        )
    };
    // Baseline: an ordinary crowded creature parts on roll 0.
    let mut ok = make(640, 3);
    assert!(
        ok.parts(home, base, &mut Script::new(vec![0, 50, 50]))
            .is_some()
    );
    // Refused when ridden (`+0x1EC` not 0).
    let mut ridden = make(550, 4);
    assert!(
        ridden
            .parts(
                home,
                Parting {
                    ridden: true,
                    ..base
                },
                &mut Script::new(vec![0, 50, 50]),
            )
            .is_none()
    );
    // Refused for the black horse (type 261).
    let mut black_horse = make(BLACK_HORSE, 4);
    assert!(
        black_horse
            .parts(home, base, &mut Script::new(vec![0, 50, 50]))
            .is_none()
    );
    // Refused for the prince's guards (mark `0x218`, e.g. type 187).
    let mut guard = make(187, 2);
    assert_eq!(guard.mark(), casts::PRINCES_GUARDS_MARK);
    assert!(
        guard
            .parts(home, base, &mut Script::new(vec![0, 50, 50]))
            .is_none()
    );
    // Refused when holding `+0x200` bit `0x10` in the world (casting or making an art).
    let mut busy = make(640, 3);
    assert!(
        busy.parts(
            home,
            Parting { busy: true, ..base },
            &mut Script::new(vec![0, 50, 50]),
        )
        .is_none()
    );
    // Refused while the local hero is in AI state 1 (going to target) or 10 (talking).
    let mut hero_busy = make(640, 3);
    assert!(
        hero_busy
            .parts(
                home,
                Parting {
                    hero_busy: true,
                    ..base
                },
                &mut Script::new(vec![0, 50, 50]),
            )
            .is_none()
    );
}

#[test]
fn queue_goes_on_and_waits_clear_ai_states_1_2_4_and_8() {
    let make = || {
        Mind::new(
            Spot::default(),
            0x8,
            (false, false),
            None,
            [70.0, 180.0],
            (76, 2),
        )
    };
    // `queue_goes_on` clears state 1 (`to_door`), state 2 (`active`, `waits_turned`) and combat
    // states 4/8 (`fighting`).
    let mut door = make();
    door.to_door = true;
    assert!(!door.idle());
    door.queue_goes_on();
    assert!(door.idle() && !door.to_door);

    let mut active = make();
    active.active = true;
    assert!(!active.idle());
    active.queue_goes_on();
    assert!(active.idle() && !active.active);

    let mut turned = make();
    turned.waits_turned = true;
    turned.queue_goes_on();
    assert!(!turned.waits_turned);

    let mut fighter = make();
    assert!(fighter.sent_at());
    assert!(fighter.fighting());
    fighter.queue_goes_on();
    assert!(!fighter.fighting() && fighter.idle());

    // `waits(true, false)` stops state 1 (`to_door`) and state 2 (`active`), clearing `deaf` on
    // the stopping tick and setting `deaf` once idle; `waits(false, false)` clears `deaf` without
    // clearing AI states.
    let mut wait_door = make();
    wait_door.to_door = true;
    wait_door.waits(true, false);
    assert!(wait_door.idle() && !wait_door.deaf());
    wait_door.waits(true, false);
    assert!(wait_door.deaf());
    wait_door.active = true;
    wait_door.waits(false, false);
    assert!(!wait_door.deaf() && wait_door.active);

    let mut wait_active = make();
    wait_active.active = true;
    wait_active.waits(true, false);
    assert!(wait_active.idle() && !wait_active.deaf());
}

#[test]
fn awaited_for_talk_stops_mind_and_backs_off_timer_by_five_seconds() {
    let mut mind = Mind::new(at(0.0, 0.0), 0x1, (false, true), None, SPEEDS, (76, 2));
    assert!(mind.sent_at());
    assert!(mind.fighting());
    mind.to_door = true;
    let before = mind.clock;
    mind.awaited_for_talk();
    assert!(!mind.fighting() && mind.idle() && !mind.to_door);
    assert!((mind.clock - (before - TALK_BACKOFF)).abs() < 1e-6);
}
