//! Tests of ranged combat, charges, parting, and doors.

use super::*;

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
        Some(Pursues::Strikes(false))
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
        Some(Pursues::Strikes(true))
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
        Some(Pursues::Strikes(true))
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
        Some(Pursues::Strikes(true))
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
        Some(Pursues::Strikes(true))
    ));
    // So does the second of the hero's hostiles there, whose place lies within its band.
    let mut second = goblin();
    let crowded = listed(Spot::default(), 1, at(50.0, 0.0));
    let step = off(second.pursue(&crowded, || true, &mut rng));
    assert!((128.0..=130.0).contains(&step), "{step}");
    assert!(matches!(
        second.pursue(&crowded, || true, &mut rng),
        Some(Pursues::Strikes(true))
    ));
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
            assert!(matches!(next, Some(Pursues::Strikes(true))), "{x}");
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
        Some(Pursues::Strikes(true))
    ));
    let mut striking = counted();
    let sight = Pursuit {
        striking: true,
        ..walking(at(50.0, 0.0), true)
    };
    assert_eq!(
        striking.pursue(&sight, || true, &mut rng),
        Some(Pursues::Strikes(false))
    );
    // Standing after its step back, its strike is marked a near one and passes nearer too.
    let mut standing = Mind {
        stepped: true,
        ..counted()
    };
    let stands = listed(at(60.0, 0.0), 0, at(60.0, 0.0));
    assert!(matches!(
        standing.pursue(&stands, || true, &mut rng),
        Some(Pursues::Strikes(true))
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
            assert!(matches!(next, Some(Pursues::Strikes(true))), "{x}");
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
        Some(Pursues::Strikes(false))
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
    // The hero's band and hits by its reach with its target (`0x4B2350` rounded distance).
    assert!(!hero_comes_on(false, 160.0, 115, true));
    assert!(!hero_comes_on(false, 160.4, 115, true));
    assert!(hero_comes_on(false, 160.6, 115, true));
    assert!(hero_comes_on(false, 161.0, 115, true));
    // Between world ticks, a melee come-on walk stops only strictly nearer than `R` (`0x5987E8`),
    // on the target's level.
    assert!(hero_come_on_arrives(114.0, 115, true));
    assert!(hero_come_on_arrives(114.4, 115, true));
    assert!(!hero_come_on_arrives(114.6, 115, true));
    assert!(!hero_come_on_arrives(115.0, 115, true));
    assert!(!hero_come_on_arrives(130.0, 115, true));
    assert!(!hero_come_on_arrives(160.0, 115, true));
    assert!(!hero_come_on_arrives(100.0, 115, false));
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
            Some(Pursues::Strikes(true))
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
        Some(Pursues::Strikes(true))
    ));
    // The first itself fights as the others.
    let mut nearest = goblin();
    assert!(matches!(
        nearest.pursue(&listed(first, 0, first), || true, &mut rng),
        Some(Pursues::Strikes(true))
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
        Some(Pursues::Strikes(true))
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
        Some(Pursues::Strikes(true))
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
