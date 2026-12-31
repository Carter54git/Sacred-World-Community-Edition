//! Tests of casters, marks, group calls, and special behaviours.

use super::*;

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

#[test]
fn unlevelled_clears_fled_mark_set_by_levelled() {
    let mut mind = Mind::new(at(0.0, 0.0), 0x1, (false, true), None, SPEEDS, (76, 2));
    assert!(!mind.fled());
    mind.levelled();
    assert!(mind.fled());
    mind.unlevelled();
    assert!(!mind.fled());
}

#[test]
fn npc_strikes_pushes_and_shots_consume_no_attack_clip_rng() {
    // `0x5467A0(4)` returns only the single first/fixed slot for non-hero NPCs (`+0x200` bit
    // `0x40` clear), never rolling `_rand()` for attack clip selection: `pursue` draws only its
    // single flight roll (`taken() == 1`, matching `striking: true`), and `at_range` draws none.
    use crate::spawning::Script;
    let mut melee_rng = Script::new(vec![]);
    let mut warrior = goblin();
    warrior.creature = 77;
    let in_band = Pursuit {
        listed: None,
        ..listed(at(130.0, 0.0), 0, at(130.0, 0.0))
    };
    assert_eq!(
        warrior.pursue(&in_band, || true, &mut melee_rng),
        Some(Pursues::Strikes(true))
    );
    assert_eq!(melee_rng.taken(), 1);

    let mut busy_rng = Script::new(vec![]);
    let mut busy_warrior = goblin();
    busy_warrior.creature = 77;
    assert_eq!(
        busy_warrior.pursue(
            &Pursuit {
                striking: true,
                ..in_band
            },
            || true,
            &mut busy_rng
        ),
        Some(Pursues::Strikes(false))
    );
    assert_eq!(busy_rng.taken(), melee_rng.taken());

    let mut push_rng = Script::new(vec![]);
    let mut hero_like = goblin();
    hero_like.creature = 77;
    hero_like.class = HEROES_CLASS;
    let coming = Pursuit {
        listed: None,
        walk: Some(Walking {
            target: Spot::default(),
            next: Spot::default(),
            comes_on: true,
            runs: true,
        }),
        ..listed(at(100.0, 0.0), 0, at(100.0, 0.0))
    };
    assert!(matches!(
        hero_like.pursue(&coming, || true, &mut push_rng),
        Some(Pursues::Pushes { starts: true, .. })
    ));
    assert_eq!(push_rng.taken(), 1);

    let mut shot_rng = Script::new(vec![]);
    let mut shooter = archer();
    assert_eq!(
        shooter.pursue(&at_range(400.0, None), || true, &mut shot_rng),
        Some(Pursues::Shoots { chain: 1.0 })
    );
    assert_eq!(shot_rng.taken(), 0);
}

#[test]
fn disarm_recovery_swaps_right_to_empty_left_and_wakes_for_pickup_otherwise() {
    assert_eq!(
        disarm_recovery(false, true),
        DisarmRecovery::SwapRightToLeft
    );
    assert_eq!(disarm_recovery(true, true), DisarmRecovery::RecoverDropped);
    assert_eq!(disarm_recovery(true, false), DisarmRecovery::RecoverDropped);
    assert_eq!(
        disarm_recovery(false, false),
        DisarmRecovery::RecoverDropped
    );

    let mut creature = goblin();
    creature.flags = 0;
    creature.awake = false;
    creature.wake_for_recovery();
    assert_eq!(creature.flags & crate::ways::HOSTILE, crate::ways::HOSTILE);
    assert!(!creature.dormant(false));
}
