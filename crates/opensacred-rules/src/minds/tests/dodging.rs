//! Tests of a creature's dodge from a stronger target after its strikes ([`dodges`]; docs/re/fight.md,
//! "Melee: the AI's state 4", #4423), and of its dodge and its flight asked before its specials
//! ([`Mind::decides_first`]).

use super::*;
use crate::spawning::Script;

/// A ghost (the type 46, whose mark has the bit [`DODGES_MARK`]) of the level 3, fighting.
fn ghost() -> Mind {
    let mut ghost = Mind::new(Spot::default(), 0x1, (true, false), None, SPEEDS, (46, 11));
    ghost.fighting = true;
    ghost.level = 3;
    ghost
}

/// What a creature at `here` sees of its target at the origin, standing, of the level `level`.
fn target_at(here: Spot, level: u32) -> Pursuit {
    Pursuit {
        target_level: level,
        listed: None,
        ..listed(here, 0, Spot::default())
    }
}

/// Its melee's decision after a strike that did not chain, two ticks on.
fn after_strike(mind: &mut Mind, sight: &Pursuit, rolls: Vec<u32>) -> Option<Pursues> {
    assert!(!mind.ends_strike(true, &mut Script::new(vec![1])));
    assert_eq!(mind.takes_up(), TakeUp::Waits);
    assert_eq!(mind.takes_up(), TakeUp::Decides);
    mind.pursue(sight, || true, &mut Script::new(rolls))
}

#[test]
fn a_ghost_dodges_a_target_two_levels_above_it_at_every_second_decision_after_its_strikes() {
    assert_ne!(casts::mark(46) & DODGES_MARK, 0);
    let here = at(150.0, 40.0);
    let sight = target_at(here, 5);
    let mut ghost = ghost();
    // Its first decision flips the bit to 1 and dodges, `k` 1 along x and 5 along y, at a run.
    let dodge = Some(Pursues::Dodges {
        to: at(300.0, 240.0),
        runs: true,
    });
    assert_eq!(after_strike(&mut ghost, &sight, vec![0, 4]), dodge);
    assert!(ghost.dodge_bit && !ghost.fled());
    // Its dodge's end leaves it in the sub-state 0, a tick later: that decision flips nothing.
    let dodging = Pursuit {
        walk: Some(Walking {
            target: at(300.0, 240.0),
            next: at(300.0, 240.0),
            comes_on: false,
            runs: true,
        }),
        ..sight
    };
    assert_eq!(
        ghost.pursue(&dodging, || true, &mut Script::new(vec![1])),
        None
    );
    ghost.walk_goes_on(false);
    assert_eq!(ghost.takes_up(), TakeUp::Waits);
    assert_eq!(ghost.takes_up(), TakeUp::Decides);
    let decided = ghost.pursue(&sight, || true, &mut Script::new(vec![1; 4]));
    assert!(
        !matches!(decided, Some(Pursues::Dodges { .. })),
        "{decided:?}"
    );
    assert!(ghost.dodge_bit);
    // Its next strike's decision flips it to 0 and dodges not; the one after dodges again.
    let decided = after_strike(&mut ghost, &sight, vec![1; 4]);
    assert!(
        !matches!(decided, Some(Pursues::Dodges { .. })),
        "{decided:?}"
    );
    assert!(!ghost.dodge_bit);
    assert_eq!(after_strike(&mut ghost, &sight, vec![0, 4]), dodge);
}

#[test]
fn a_ghost_dodges_not_a_target_one_level_above_it_nor_one_that_makes_an_art_nor_from_200() {
    let here = at(150.0, 40.0);
    let refused = [
        target_at(here, 4),
        Pursuit {
            target_makes: true,
            ..target_at(here, 5)
        },
        target_at(at(199.6, 0.0), 5),
    ];
    for sight in refused {
        let mut ghost = ghost();
        let decided = after_strike(&mut ghost, &sight, vec![1; 4]);
        assert!(
            !matches!(decided, Some(Pursues::Dodges { .. })),
            "{decided:?}"
        );
        // The bit flips all the same.
        assert!(ghost.dodge_bit);
    }
    let mut ghost = ghost();
    assert!(matches!(
        after_strike(&mut ghost, &target_at(at(199.4, 0.0), 5), vec![0, 0]),
        Some(Pursues::Dodges { .. })
    ));
}

#[test]
fn the_type_73_dodges_by_a_coin_and_class_5_walks_its_dodge() {
    let here = at(150.0, 40.0);
    let sight = target_at(here, 5);
    let creature = |creature, class| {
        let mut mind = Mind::new(
            Spot::default(),
            0x1,
            (true, false),
            None,
            SPEEDS,
            (creature, class),
        );
        mind.fighting = true;
        mind.level = 3;
        mind
    };
    // The coin's 0 refuses it; its 1 lets it dodge, `k` 2 and 1.
    let mut bitten = creature(DODGES_BY_COIN, 8);
    let decided = after_strike(&mut bitten, &sight, vec![0, 1, 1, 1]);
    assert!(
        !matches!(decided, Some(Pursues::Dodges { .. })),
        "{decided:?}"
    );
    let mut bitten = creature(DODGES_BY_COIN, 8);
    assert_eq!(
        after_strike(&mut bitten, &sight, vec![1, 1, 0]),
        Some(Pursues::Dodges {
            to: at(450.0, 80.0),
            runs: true,
        })
    );
    // A dodger of class 5 walks.
    let mut walker = ghost();
    walker.class = 5;
    assert_eq!(
        after_strike(&mut walker, &sight, vec![0, 0]),
        Some(Pursues::Dodges {
            to: at(300.0, 80.0),
            runs: false,
        })
    );
}

#[test]
fn a_decision_of_the_sub_state_0_or_a_specials_order_spends_no_dodge() {
    let sight = target_at(at(150.0, 40.0), 5);
    // Gone into its fight, its first decision is of the sub-state 0: no flip, no dodge.
    let mut ghost = ghost();
    let decided = ghost.pursue(&sight, || true, &mut Script::new(vec![1; 4]));
    assert!(
        !matches!(decided, Some(Pursues::Dodges { .. })),
        "{decided:?}"
    );
    assert!(!ghost.dodge_bit);
    // A special's order that takes the decision of the sub-state 6 flips the bit, and the
    // decision after it is of the sub-state 0.
    assert!(!ghost.ends_strike(true, &mut Script::new(vec![1])));
    ghost.decides_special();
    assert!(ghost.dodge_bit);
    let decided = ghost.pursue(&sight, || true, &mut Script::new(vec![1; 4]));
    assert!(
        !matches!(decided, Some(Pursues::Dodges { .. })),
        "{decided:?}"
    );
    assert!(ghost.dodge_bit);
}

#[test]
fn a_creature_of_no_dodgers_mark_neither_flips_nor_dodges() {
    // A goblin, whose mark lacks the bit, two levels below its target.
    assert_eq!(casts::mark(76) & DODGES_MARK, 0);
    let sight = target_at(at(150.0, 40.0), 5);
    let mut goblin = goblin();
    goblin.level = 3;
    let decided = after_strike(&mut goblin, &sight, vec![0; 8]);
    assert!(
        !matches!(decided, Some(Pursues::Dodges { .. })),
        "{decided:?}"
    );
    assert!(!goblin.dodge_bit);
    assert!(!goblin.ends_strike(true, &mut Script::new(vec![1])));
    goblin.decides_special();
    assert!(!goblin.dodge_bit);
    // A dodger's special's order outside a decision of the sub-state 6 flips nothing.
    let mut ghost = ghost();
    ghost.decides_special();
    assert!(!ghost.dodge_bit);
}

#[test]
fn a_dodge_runs_off_along_its_line_from_the_target_and_a_non_ghost_with_slot_179_takes_off() {
    // The target at 100,100, the ghost 150 and 40 beyond it: `k` 1 and 5 along each axis.
    let base = Pursuit {
        hero: at(100.0, 100.0),
        ..target_at(at(250.0, 140.0), 5)
    };
    let mut dodger = ghost();
    assert_eq!(
        after_strike(&mut dodger, &base, vec![0, 4]),
        Some(Pursues::Dodges {
            to: at(400.0, 340.0),
            runs: true,
        })
    );
    assert!(!dodger.flying);
    // A bat 514 with slot 179, not a ghost, on the ground outside a dungeon takes wing on dodge
    // (`0x4E0E83`, #5572); a ghost with slot 179, a creature without slot 179, and one indoors do
    // not.
    for (creature, outdoors, fly_slot, ghost_flag, flies) in [
        (514, true, true, false, true),
        (514, false, true, false, false),
        (46, true, true, true, false),
        (514, true, false, false, false),
    ] {
        let mut flyer = ghost();
        flyer.creature = creature;
        flyer.phase = Some(DODGES_MARK);
        let sight = Pursuit {
            outdoors,
            fly_slot,
            ghost: ghost_flag,
            ..base
        };
        assert!(matches!(
            after_strike(&mut flyer, &sight, vec![0, 0]),
            Some(Pursues::Dodges { .. })
        ));
        assert_eq!(
            flyer.flying, flies,
            "{creature} {outdoors} {fly_slot} {ghost_flag}"
        );
    }
}

#[test]
fn a_flyer_comes_down_at_its_melees_decision_walking_but_not_fled_or_fled_but_standing() {
    let sight = hornets_sight(300.0, false);
    let walking = Pursuit {
        walk: Some(Walking {
            target: Spot::new(10.0, 0.0),
            next: Spot::new(10.0, 0.0),
            comes_on: false,
            runs: true,
        }),
        ..sight
    };
    for (fled, sight) in [(false, walking), (true, sight)] {
        let mut crow = fighting(513);
        crow.flying = true;
        crow.fled = fled;
        crow.pursue(&sight, || true, &mut crate::spawning::Rng::of(1, 2, 3));
        assert!(!crow.flying && crow.descends, "{fled}");
    }
}

#[test]
fn a_dodgers_decision_dodges_before_its_specials_are_asked_and_flips_once() {
    let sight = target_at(at(150.0, 40.0), 5);
    let dodge = Some(Pursues::Dodges {
        to: at(300.0, 240.0),
        runs: true,
    });
    // Its first decision of the sub-state 6 dodges before any special is asked; a special's
    // order or a pursuit after it flips the bit no more.
    let mut ghost = ghost();
    assert!(!ghost.ends_strike(true, &mut Script::new(vec![1])));
    assert_eq!(ghost.takes_up(), TakeUp::Waits);
    assert_eq!(ghost.takes_up(), TakeUp::Decides);
    assert_eq!(
        ghost.decides_first(&sight, &mut Script::new(vec![0, 4])),
        dodge
    );
    assert!(ghost.dodge_bit);
    ghost.decides_special();
    assert!(ghost.dodge_bit);
    // Its second flips the bit back, dodges not, and leaves the decision to the specials and
    // the pursuit, which flip it no more.
    assert!(!ghost.ends_strike(true, &mut Script::new(vec![1])));
    assert_eq!(
        ghost.decides_first(&sight, &mut Script::new(vec![0, 4])),
        None
    );
    assert!(!ghost.dodge_bit);
    ghost.decides_special();
    let decided = ghost.pursue(&sight, || true, &mut Script::new(vec![1; 4]));
    assert!(
        !matches!(decided, Some(Pursues::Dodges { .. })),
        "{decided:?}"
    );
    assert!(!ghost.dodge_bit);
    // A decision of the sub-state 0 is not its to take.
    assert_eq!(
        ghost.decides_first(&sight, &mut Script::new(vec![0, 4])),
        None
    );
    assert!(!ghost.dodge_bit);
}

#[test]
fn a_dodgers_decision_that_takes_its_bow_again_or_stands_off_is_left_to_its_pursuit() {
    let sight = target_at(at(150.0, 40.0), 5);
    let held = Pursuit {
        held: Some(0),
        ..sight
    };
    let mut ghost = ghost();
    assert!(!ghost.ends_strike(true, &mut Script::new(vec![1])));
    assert_eq!(
        ghost.decides_first(&held, &mut Script::new(vec![0, 4])),
        None
    );
    assert!(!ghost.dodge_bit);
    // The pursuit then flips it as before, and dodges.
    assert_eq!(
        ghost.pursue(&sight, || true, &mut Script::new(vec![0, 4])),
        Some(Pursues::Dodges {
            to: at(300.0, 240.0),
            runs: true,
        })
    );
    assert!(ghost.dodge_bit);
}

#[test]
fn a_dodgers_decision_leaves_to_its_pursuit_each_answer_that_comes_before_its_dodge() {
    let near = target_at(at(150.0, 40.0), 5);
    let reach = reach_f32(ghost().size(), near.hero_size);
    let bow_at = |beyond: f32| target_at(at(reach + TAKES_BOW_BEYOND + beyond, 0.0), 5);
    let walking = |comes_on| Pursuit {
        walk: Some(Walking {
            target: Spot::default(),
            next: Spot::default(),
            comes_on,
            runs: true,
        }),
        ..near
    };
    let dodger = |creature: u32, mark: Option<u16>| {
        let mut mind = ghost();
        mind.creature = creature;
        mind.phase = mark;
        mind
    };
    let mut cases: Vec<(&str, Mind, Pursuit, bool)> = vec![
        ("near", ghost(), near, false),
        (
            "held",
            ghost(),
            Pursuit {
                held: Some(0),
                ..near
            },
            true,
        ),
        (
            "given up",
            ghost(),
            target_at(at(GIVES_UP + 1.0, 0.0), 5),
            true,
        ),
        (
            "at the give-up",
            ghost(),
            target_at(at(GIVES_UP, 0.0), 5),
            false,
        ),
        (
            "striking",
            ghost(),
            Pursuit {
                striking: true,
                ..near
            },
            true,
        ),
        ("the dasher", dodger(DASHER, Some(DODGES_MARK)), near, true),
        (
            "a swoop",
            dodger(DODGES_BY_COIN, SWOOPS.first().copied()),
            near,
            true,
        ),
        (
            "a swoop by a roll",
            dodger(DODGES_BY_COIN, Some(SWOOPS_BY_ROLL)),
            near,
            true,
        ),
        ("the hunter", dodger(casts::HUNTER, None), near, true),
        (
            "no dodger",
            dodger(DODGES_BY_COIN + 1, Some(0x20)),
            near,
            true,
        ),
        ("no bow to take beyond", ghost(), bow_at(1.0), false),
        ("coming on", ghost(), walking(true), true),
        ("walking", ghost(), walking(false), false),
    ];
    let mut set = |name, change: fn(&mut Mind), earlier| {
        let mut mind = ghost();
        change(&mut mind);
        cases.push((name, mind, near, earlier));
    };
    set("not fighting", |m| m.fighting = false, true);
    set("ranged", |m| m.ranged = true, true);
    set("standing", |m| m.stands = 1, true);
    set("dashing", |m| m.dashing = true, true);
    set("stepped", |m| m.stepped = true, true);
    set("placing", |m| m.placing = Some(true), true);
    set("riding", |m| m.rides = true, false);
    set(
        "the black rider riding",
        |m| {
            m.rides = true;
            m.creature = BLACK_RIDER;
            m.phase = Some(DODGES_MARK);
        },
        true,
    );
    set(
        "the black rider on foot",
        |m| {
            m.creature = BLACK_RIDER;
            m.phase = Some(DODGES_MARK);
        },
        false,
    );
    let mut bowman = ghost();
    bowman.takes_bow = true;
    cases.push(("taking its bow beyond", bowman.clone(), bow_at(1.0), true));
    cases.push(("taking its bow at", bowman, bow_at(0.0), false));
    for (name, mut mind, sight, earlier) in cases {
        assert!(!mind.ends_strike(true, &mut Script::new(vec![1])), "{name}");
        let fighting = mind.fighting;
        mind.decides_first(&sight, &mut Script::new(vec![1, 0, 4]));
        // Its sub-state kept and its bit left where an earlier answer may take the decision.
        let left = earlier && fighting;
        assert_eq!(mind.dodge_bit, !earlier, "{name}");
        assert_eq!(mind.sixth, left, "{name}");
    }
    // Its distance is its target's from it: the target at 100,100, it 150 and 40 beyond.
    let mut ghost = ghost();
    assert!(!ghost.ends_strike(true, &mut Script::new(vec![1])));
    let sight = Pursuit {
        hero: at(100.0, 100.0),
        ..target_at(at(250.0, 140.0), 5)
    };
    assert!(matches!(
        ghost.decides_first(&sight, &mut Script::new(vec![0, 0])),
        Some(Pursues::Dodges { .. })
    ));
}

#[test]
fn an_odd_count_written_lets_a_dodger_dodge_at_its_second_decision_an_even_one_at_its_first() {
    let sight = target_at(at(150.0, 40.0), 5);
    let dodges = |ghost: &mut Mind| {
        assert!(!ghost.ends_strike(true, &mut Script::new(vec![1])));
        matches!(
            ghost.decides_first(&sight, &mut Script::new(vec![0, 4])),
            Some(Pursues::Dodges { .. })
        )
    };
    // A shot's one arrow, or a spell of an odd count.
    let mut ghost = ghost();
    ghost.counts(1);
    assert!(!dodges(&mut ghost));
    assert!(dodges(&mut ghost));
    // An art's count of 0, after a dodge that left the bit set.
    ghost.counts(0);
    assert!(dodges(&mut ghost));
    ghost.counts(2);
    assert!(dodges(&mut ghost));
}

#[test]
fn a_spells_cast_writes_its_count_an_art_only_launched_and_a_melees_object_nothing() {
    let mut ghost = ghost();
    // The lightning's 1, odd, refused at its start or not.
    ghost.orders(crate::spells::LIGHTNING, false);
    assert!(ghost.dodge_bit);
    // An art that its launch test refused writes nothing; launched, 1067 writes 0, 1018 1.
    ghost.orders(1067, false);
    assert!(ghost.dodge_bit);
    ghost.orders(1067, true);
    assert!(!ghost.dodge_bit);
    ghost.orders(1018, true);
    assert!(ghost.dodge_bit);
    ghost.orders(1000, true);
    assert!(!ghost.dodge_bit);
    // The guard's fire's 20, even, and the last spell's.
    ghost.orders(crate::spells::LIGHTNING, true);
    ghost.orders(casts::GUARDS_FIRE, true);
    assert!(!ghost.dodge_bit);
    ghost.orders(crate::spells::LIGHTNING, true);
    ghost.orders(72, true);
    assert!(!ghost.dodge_bit);
    // A flower's spit, a shot as it comes on and the ids about them write nothing.
    ghost.counts(1);
    for id in [0, 73, casts::SPIT, casts::SPIDER_SHOT, 999] {
        ghost.orders(id, true);
        assert!(ghost.dodge_bit, "{id}");
    }
}

/// Anducar's guard (the type 184, of a dodger's mark) of the level 3, fighting.
fn guard() -> Mind {
    let mut guard = Mind::new(Spot::default(), 0x1, (true, false), None, SPEEDS, (184, 11));
    guard.fighting = true;
    guard.level = 3;
    guard
}

/// What a caster sees beyond its pursuit, of which its stand asks nothing.
fn cast_sight() -> CastSight {
    CastSight {
        ranged_target: false,
        now: 100.0,
        at_hero: false,
        target_level: 5,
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
    }
}

#[test]
fn the_guards_stand_flips_not_its_bit_and_leaves_its_decision_of_the_sub_state_6_to_the_next() {
    assert_ne!(casts::mark(184) & DODGES_MARK, 0);
    let sight = target_at(at(150.0, 40.0), 5);
    let cast = cast_sight();
    let mut guard = guard();
    // After its run, its decisions of the sub-state 6 stand: none dodges, flips its bit or
    // spends the sub-state.
    guard.stands = casts::MAGE_RUN_STANDS;
    assert!(!guard.ends_strike(true, &mut Script::new(vec![1])));
    assert_eq!(guard.takes_up(), TakeUp::Waits);
    assert_eq!(guard.takes_up(), TakeUp::Decides);
    for left in (0..casts::MAGE_RUN_STANDS).rev() {
        assert_eq!(
            guard.decides_first(&sight, &mut Script::new(vec![0, 4])),
            None
        );
        assert_eq!(
            guard.cast(&sight, &cast, || true, &mut Script::new(vec![])),
            Some(Pursues::Faces)
        );
        guard.decides_special();
        assert_eq!(guard.stands, left);
        assert!(!guard.dodge_bit && guard.sixth);
    }
    // The decision after its stand flips the bit and dodges.
    assert_eq!(
        guard.decides_first(&sight, &mut Script::new(vec![0, 4])),
        Some(Pursues::Dodges {
            to: at(300.0, 240.0),
            runs: true,
        })
    );
    assert!(guard.dodge_bit && !guard.sixth);
}

#[test]
fn the_guards_run_leaves_its_melee_in_the_sub_state_6_as_it_ends() {
    let plain = hornets_cast(0, (0, false), false);
    // No hold, no cast, no stay, its run at 90°, then its last roll.
    let run = |distance: f32, last: u32| {
        let mut guard = anducars_guard(None);
        let decided = guard.cast(
            &hornets_sight(distance, false),
            &plain,
            || true,
            &mut Script::new(vec![0, 0, 1, 90, last]),
        );
        guard.decides_special();
        guard.walk_goes_on(true);
        assert!(!guard.sixth);
        guard.walk_goes_on(false);
        (decided, guard.sixth)
    };
    let (decided, sixth) = run(600.0, 5);
    assert!(matches!(decided, Some(Pursues::Strolls(..))) && sixth);
    // The last roll's 0 lets its run go on within the band's far bound.
    let (decided, sixth) = run(270.0, 0);
    assert!(matches!(decided, Some(Pursues::Strolls(..))) && sixth);
    // Beyond, it takes the band's walk instead, which leaves it not there.
    let (decided, sixth) = run(600.0, 0);
    assert!(matches!(decided, Some(Pursues::KeepsBand(..))) && !sixth);
}

#[test]
fn a_wounded_casters_flight_comes_before_its_specials_and_once_in_a_decision() {
    // A magic skeleton (48) given the class 2, at a third of its health, its target 150 off.
    let caster = || {
        let mut mind = Mind::new(Spot::default(), 0x1, (true, false), None, SPEEDS, (48, 2));
        mind.fighting = true;
        mind.level = 3;
        mind
    };
    assert!(casts::mark_1(48).is_some());
    let sight = Pursuit {
        health: Some((30, 90)),
        ..target_at(at(150.0, 0.0), 3)
    };
    let flees = |decided: Option<Pursues>| matches!(decided, Some(Pursues::Flees(_)));
    // Its flight's roll of 0 of 8 flees it before its specials are asked, along its line.
    let mut fled = caster();
    let decided = fled.decides_first(&sight, &mut Script::new(vec![0]));
    assert_eq!(decided, Some(Pursues::Flees(at(850.0, 0.0))));
    assert!(fled.fled());
    // Of 1 it flees not, and the rest of its decision tests its flight no more.
    let mut stays = caster();
    assert_eq!(stays.decides_first(&sight, &mut Script::new(vec![1])), None);
    let decided = stays.pursue(&sight, || true, &mut Script::new(vec![0; 8]));
    assert!(!flees(decided), "{decided:?}");
    assert!(!stays.fled());
    // A decision of its pursuit alone, or the next, tests it.
    assert!(flees(stays.pursue(
        &sight,
        || true,
        &mut Script::new(vec![0])
    )));
    let mut next = caster();
    next.decides_first(&sight, &mut Script::new(vec![1]));
    assert!(flees(next.decides_first(&sight, &mut Script::new(vec![0]))));
    // Striking, it is left whole to its pursuit, which draws the roll and flees not.
    let striking = Pursuit {
        striking: true,
        ..sight
    };
    let mut striker = caster();
    assert_eq!(
        striker.decides_first(&striking, &mut Script::new(vec![])),
        None
    );
    assert!(!flees(striker.pursue(
        &striking,
        || true,
        &mut Script::new(vec![0; 8])
    )));
}
