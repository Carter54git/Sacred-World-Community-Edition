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
    use crate::spawning::Script;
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
    let hero = Spot::new(50.0, 20.0);
    let far = Spot::new(550.0, 20.0);
    let near = Spot::new(150.0, 20.0);
    // Moving or standing, it charges in one case of eleven (`0x4D5A98`), and runs exactly 20
    // approach updates (`CHARGE_UPDATES`) before striking in passing (`0x4E2EF9`).
    let started = mind
        .charges((far, hero), true, 130.0, &mut Script::new(vec![10]))
        .expect("a charge while moving");
    assert_eq!(
        started,
        Pursues::Charges {
            to: hero,
            again: false
        }
    );
    for _ in 1..CHARGE_UPDATES {
        assert_eq!(
            mind.charges((far, hero), true, 130.0, &mut dice),
            Some(Pursues::Charges {
                to: hero,
                again: false,
            })
        );
    }
    let Some(Pursues::Passes { to }) = mind.charges((far, hero), true, 130.0, &mut dice) else {
        panic!("a strike in passing after 20 approach updates");
    };
    assert!(
        ((to - hero).length() - 400.0).abs() < 0.1 && to.x < hero.x,
        "{to:?}"
    );
    // Riding away within 300 it rides on while moving; stopped there, it takes up to 10 further
    // legs, each 400 units away from `hero` along `here - hero` turned ±30°.
    assert_eq!(mind.charges((near, hero), true, 130.0, &mut dice), None);
    for _ in 0..CHARGE_LEGS {
        let Some(Pursues::RidesAway { to }) = mind.charges((near, hero), false, 130.0, &mut dice)
        else {
            panic!("a ride-away leg");
        };
        assert!(
            ((to - hero).length() - 400.0).abs() < 0.1 && to.x > hero.x,
            "leg target {to:?} must be 400 away from hero {hero:?} along +x"
        );
    }
    // Its 10th ride-away leg ridden, its charge ends, the step's counter `+0x12B` at 0 (#4583).
    mind.mirrors = 3;
    assert_eq!(mind.charges((near, hero), false, 130.0, &mut dice), None);
    assert_eq!((mind.charge, mind.mirrors), (Charge::None, 0));
    // Re-charging from >= 300 (`rng == 2`) also emits exactly 20 `Charges` before `Passes`.
    mind.charge = Charge::Away(0);
    assert_eq!(
        mind.charges((far, hero), false, 130.0, &mut Script::new(vec![2])),
        Some(Pursues::Charges {
            to: hero,
            again: true,
        })
    );
    for _ in 1..CHARGE_UPDATES {
        assert_eq!(
            mind.charges((far, hero), true, 130.0, &mut dice),
            Some(Pursues::Charges {
                to: hero,
                again: false,
            })
        );
    }
    assert!(matches!(
        mind.charges((far, hero), true, 130.0, &mut dice),
        Some(Pursues::Passes { .. })
    ));
}

#[test]
fn dormant_mounted_black_rider_wakes_on_each_tick_when_standing() {
    let make = |creature, rides| {
        let mut mind = Mind::new(
            at(0.0, 0.0),
            0x80001,
            (false, false),
            None,
            SPEEDS,
            (creature, 5),
        );
        mind.rides = rides;
        mind
    };
    let senses_with = |walking, striking| Senses {
        dt: 0.1,
        seen: false,
        hero_moves: true,
        takes_on: true,
        walking,
        striking,
        ranked: true,
        ..sensing(600.0, 0.0, (false, true, false))
    };
    let mut dice = Rng::of(1, 2, 6567);
    // Standing dormant mounted black rider wakes on its first 0.1 s tick despite moving hero > 400.
    let mut rider = make(BLACK_RIDER, true);
    assert!(!rider.fighting());
    let _ = rider.think(
        &senses_with(false, false),
        |_| true,
        || false,
        |_| true,
        &mut dice,
    );
    assert!(rider.fighting());
    // Walking, striking, dismounted, or non-black-rider creatures do not auto-wake on that tick.
    for (creature, rides, walking, striking) in [
        (BLACK_RIDER, false, false, false),
        (76, true, false, false),
        (BLACK_RIDER, true, true, false),
        (BLACK_RIDER, true, false, true),
    ] {
        let mut other = make(creature, rides);
        let _ = other.think(
            &senses_with(walking, striking),
            |_| true,
            || false,
            |_| true,
            &mut dice,
        );
        assert!(
            !other.fighting(),
            "creature={creature} rides={rides} walking={walking} striking={striking}"
        );
    }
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
    // A riding one by its roll of 10 of 11, standing or walking (`0x4D5A98`).
    let mut rider = fighting(BLACK_RIDER);
    rider.rides = true;
    let at_rider = (at(500.0, 0.0), at(0.0, 0.0));
    let roll = |n| Script::new(vec![n]);
    assert!(rider.charges(at_rider, true, 130.0, &mut roll(9)).is_none());
    assert!(
        rider
            .charges(at_rider, true, 130.0, &mut roll(10))
            .is_some()
    );
    rider.charge = Charge::None;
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

fn at(x: f32, y: f32) -> Spot {
    Spot::new(x, y)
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

/// What an archer at the origin sees of the hero at `d` along x attacking it, standing.
fn attacked(d: f32) -> Pursuit {
    Pursuit {
        targeted: true,
        ..at_range(d, None)
    }
}

/// Dice that give their rolls in turn.
struct Rolls(Vec<u32>);

impl crate::spawning::Dice for Rolls {
    fn below(&mut self, _: u32) -> u32 {
        self.0.remove(0)
    }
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

/// The side of the fighters that the looks' tests weigh, none of their lookers'.
const FIGHTERS: u8 = 15;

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

/// A target `d` along the grid's x from a creature at (1000, 700), the two away from the origin.
fn shifted(d: f32, targeted: bool) -> Pursuit {
    Pursuit {
        here: at(1000.0, 700.0),
        hero: at(1000.0 - d, 700.0),
        ..hornets_sight(d, targeted)
    }
}

mod behaviour;
mod casters;
mod combat;
mod pursuit;
