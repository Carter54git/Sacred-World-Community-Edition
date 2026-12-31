//! Tests of melee combat decisions, pursuit, and weapon switching.

use super::*;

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
    // At 400 the art rolled gives way to its plain shot, consuming no extra roll for the shot clip.
    let mut rolls = Script::new(vec![1, 0]);
    assert_eq!(
        dryad().pursue(&at_range(400.0, None), || true, &mut rolls),
        Some(Pursues::Shoots { chain: 1.0 })
    );
    assert_eq!(rolls.taken(), 2);
    // From twice its reach on, which lies in the band, its far-art rolls are taken before the
    // shot; nearer, zero rolls are taken.
    let reach = reach_f32(dryad().size(), SIZE).floor();
    let rolls = || Script::new(vec![1, 0, 3, 0, 0]);
    for (d, taken) in [(2.0 * reach, 2), (2.0 * reach - 1.0, 0)] {
        assert!((250.0..=650.0).contains(&d), "{d}");
        let mut script = rolls();
        assert_eq!(
            dryad().pursue(&at_range(d, None), || true, &mut script),
            Some(Pursues::Shoots { chain: 1.0 }),
            "{d}"
        );
        assert_eq!(script.taken(), taken, "{d}");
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
    // Fled already, it strikes at once wherever it stands, consuming no attack clip roll.
    mage.stands = 2;
    assert_eq!(
        decide(&mut mage, &sight(300.0, true), 12, vec![]),
        Some(Pursues::Strikes(true))
    );
    // By the coin's 0 it strikes; a target one level above it, a boss and a target that makes an
    // art or a spell draw no coin.
    let mut mage = mage_of(266);
    assert_eq!(
        decide(&mut mage, &sight(300.0, true), 12, vec![0]),
        Some(Pursues::Strikes(true))
    );
    for (level, boss, makes) in [(11, false, false), (12, true, false), (12, false, true)] {
        let mut mage = mage_of(266);
        let sight = Pursuit {
            boss,
            target_makes: makes,
            ..sight(300.0, true)
        };
        assert_eq!(
            decide(&mut mage, &sight, level, vec![]),
            Some(Pursues::Strikes(true))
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
            Pursues::Strikes(true)
        } else {
            Pursues::Refused
        };
        assert_eq!(decide(&mut mage, &off, 1, vec![]), Some(decided));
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
    let mut switched = false;
    for _ in 0..1_000 {
        if matches!(
            bandit.pursue(&attacked(190.0), || true, &mut rng),
            Some(Pursues::ToMelee(Some(_)))
        ) && bandit.takes_bow
        {
            switched = true;
            break;
        }
        bandit = archer();
    }
    assert!(switched, "archer never switched to melee with takes_bow");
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
        Some(Pursues::Pushes { to, starts: true }) if to == at(-15.0, 0.0)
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
        Some(Pursues::Pushes { starts: false, .. })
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
