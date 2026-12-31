//! Tests of townsfolk routines, followers, and peaceful creatures.

use super::*;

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
    for spared in [71, 512, 600] {
        let spared = Mind::new(home, GUARD, (false, false), None, SPEEDS, (spared, 3));
        assert_eq!(spared.guard_torch(true, true, None), None);
    }
    let mut still_guard = Mind::new(home, GUARD, (false, false), None, SPEEDS, (640, 3));
    still_guard.still = true;
    assert_eq!(still_guard.guard_torch(true, true, None), None);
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
    assert!(is_still_category(STILL_CATEGORY));
    assert!(!is_still_category(0));
    // Category `0x20` (`still == true`) creatures take no behaviour regardless of creature ID or
    // class: crab 163 (class 0, `TOWNSFOLK`), fish 164..=166 (class 6, `FARM_LOOSE`), and an
    // arbitrary modded type 999 (class 0).
    for (creature, class, expected_flags) in [
        (163, 0, TOWNSFOLK),
        (164, 6, FARM_LOOSE),
        (165, 6, FARM_LOOSE),
        (166, 6, FARM_LOOSE),
        (999, 0, TOWNSFOLK),
    ] {
        let mut mind = Mind::new(home, 0, (true, false), None, SPEEDS, (creature, class));
        mind.still = true;
        assert_eq!(mind.flags, expected_flags);
        assert!((0..1_000).all(|_| {
            mind.behaves(home, hero, (true, None, false), &mut rng)
                .is_none()
                && mind
                    .behaves(home, None, (false, None, false), &mut rng)
                    .is_none()
        }));
        // `Mind::think` must never activate a still creature (whether striking or idle), and
        // `activity_icon` must return `None` even with a non-zero activity.
        let senses = Senses {
            hero_idle: true,
            ..sensing(20.0, 0.1, (true, false, false))
        };
        mind.awake = true;
        let thought = mind.think(&senses, |_| true, || false, |_| true, &mut rng);
        assert!(!mind.active && thought.step.is_none() && thought.fidget.is_none());
        let striking_senses = Senses {
            striking: true,
            ..senses
        };
        mind.awake = true;
        mind.think(&striking_senses, |_| true, || false, |_| true, &mut rng);
        assert!(!mind.active);
        mind.activity = activity::WALKS;
        assert_eq!(activity_icon(&mind), None);
    }
    // A chicken without `still` (same `FARM_LOOSE` flag) steps away from the hero.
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
