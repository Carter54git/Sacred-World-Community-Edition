use super::*;

#[test]
fn the_changeling_changes_the_nearest_that_it_may_each_into_an_animal_by_a_roll() {
    let near = |id, distance, big| Changeable {
        id,
        distance,
        class: 1,
        big,
        level: 1,
        rank: Rank::Common,
    };
    let mut hostiles: Vec<_> = (0..25)
        .map(|i| near(i, 100.0 - f32::from(i), false))
        .collect();
    hostiles.push(near(30, 1.0, true));
    hostiles.push(near(31, CHANGES_WITHIN, false));
    let mut dice = crate::spawning::Rng::of(0, 0, 1);
    let changed = changed(hostiles, (10, 1), &mut dice);
    let ids: Vec<u8> = changed.iter().map(|(c, _)| c.id).collect();
    // The nearest 20 of those it may change, the big one and the one at the bound left out.
    assert_eq!(ids, (5..25).rev().collect::<Vec<u8>>());
    assert!(changed.iter().all(|(_, animal)| ANIMALS.contains(animal)));
}

#[test]
fn the_irritation_holds_a_hostile_living_common_creature_and_the_conversion_no_big_one() {
    let common = Rank::Common;
    assert!(holds_target(IRRITATION, (true, true), common, true));
    assert!(holds_target(
        CONVERSION,
        (true, true),
        Rank::Levelled,
        false
    ));
    assert!(!holds_target(CONVERSION, (true, true), common, true));
    assert!(!holds_target(IRRITATION, (false, true), common, false));
    assert!(!holds_target(IRRITATION, (true, false), common, false));
    assert!(!holds_target(IRRITATION, (true, true), Rank::Boss, false));
    assert!(!holds_target(
        IRRITATION,
        (true, true),
        Rank::Champion,
        false
    ));
}

#[test]
fn a_cast_turns_its_caster_by_its_spell() {
    // The fireball, 8, the whirlwind and 52 to the target, else the point.
    for spell in [5, 8, 29, 52] {
        assert_eq!(turn(spell), Some(Turn::Target), "{spell}");
    }
    // The Mage's lightning strike 33, the Seraphim's 13, 15, 18, 19, the Wood Elf's 3, 38 to
    // 40 and 42, and the Mage's 23, 25, 26 and 34 to the point.
    for spell in [
        3, 6, 12, 13, 15, 18, 19, 23, 25, 26, 33, 34, 38, 39, 40, 42, 43, 49, 50, 53, 69, 70, 71,
    ] {
        assert_eq!(turn(spell), Some(Turn::Point), "{spell}");
    }
    // None of the others: the stone skin 2, the healing 7, the regeneration 32, the
    // Dwarf's 55 to 59 and the Daemon's 60 to 67, and those that fall to the default.
    for spell in [
        1, 2, 4, 7, 9, 10, 11, 14, 16, 17, 20, 21, 22, 24, 27, 28, 30, 31, 32, 35, 36, 37, 41, 44,
        48, 51, 54, 55, 59, 60, 64, 67, 68, 72,
    ] {
        assert_eq!(turn(spell), None, "{spell}");
    }
    assert!(turns_at_act(FIREBALL));
    assert!(!turns_at_act(29));
    assert!(!turns_at_act(33));
}

#[test]
fn a_spells_objects_count_follows_its_id_alone() {
    let counts: [(&[u16], u32); 7] = [
        (&[4, 25, 27, 28, 1000, 1017, 1019, 1059, 1067, 1999], 0),
        (
            &[
                2, 3, 6, 7, 8, 12, 13, 15, 17, 24, 30, 32, 38, 42, 52, 53, 55, 60, 64, 1018,
            ],
            1,
        ),
        (&[1, 37, 63], 2),
        (&[5], 3),
        (&[11], 5),
        (&[16, 35], 9),
        (
            &[
                0, 9, 10, 14, 26, 29, 33, 34, 36, 39, 41, 43, 51, 54, 61, 62, 65, 70, 72, 73, 999,
            ],
            MOST_OBJECTS,
        ),
    ];
    for (ids, count) in counts {
        for &id in ids {
            assert_eq!(objects(id), count, "{id}");
        }
    }
}

#[test]
fn the_hellfire_weighs_the_archers_and_the_casters() {
    // 1, 3 more with a bow, 6 more of a caster's mark's bits 0x25 or a script's spell.
    assert_eq!(hellfire_weight(false, 0, 0), 1);
    assert_eq!(hellfire_weight(true, 0, 0), 4);
    assert_eq!(hellfire_weight(false, 0x201, 0), 7);
    assert_eq!(hellfire_weight(false, 0x4, 0), 7);
    assert_eq!(hellfire_weight(false, 0x20, 0), 7);
    assert_eq!(hellfire_weight(true, 0x8, 0), 4);
    assert_eq!(hellfire_weight(false, 0, 12), 7);
    assert_eq!(hellfire_weight(true, 0x21, 3), 10);
}

#[test]
fn a_spells_clip_is_its_lists_slot() {
    assert_eq!(slot(FIREBALL), 155);
    assert_eq!((slot(7), slot(32), slot(2), slot(18)), (161, 157, 163, 163));
    // The lists beyond those four (#2324): the lightning's 158, the holy shield's and the
    // blades of light's 157, the spiral's 156, the conversion's 159, the summoning's 160, the
    // fire skin's 162; a spell of no list 154.
    assert_eq!(slot(LIGHTNING), 158);
    assert_eq!((slot(HOLY_SHIELD), slot(BLADES_OF_LIGHT)), (157, 157));
    assert_eq!(
        (slot(SPIRAL), slot(CONVERSION), slot(crate::casts::SUMMON)),
        (156, 159, 160)
    );
    assert_eq!((slot(FIRE_SKIN), slot(6)), (162, 164));
    assert_eq!(slot(PURGATORY), 154);
    // From the saddle, 199 for its list, else 197 (#2302).
    assert_eq!((riding_slot(HEALING), riding_slot(HOLY_SHIELD)), (199, 199));
    assert_eq!((riding_slot(FIREBALL), riding_slot(LIGHTNING)), (197, 197));
}

#[test]
fn the_magic_defence_turns_aside_the_spells_objects_whose_strikes_ask_it() {
    assert!(
        [
            FIREBALL, LIGHTNING, METEORS, SPLINTERS, BUBBLE, 49, 53, 1049, 1086
        ]
        .iter()
        .all(|&key| warded(key))
    );
    // The pentagram, the plant cage, the big demons' fire, the fire bolt and the songs.
    assert!(!warded(6) && !warded(CAGE) && !warded(50) && !warded(52) && !warded(CHOIR));
    assert!(!warded(1050) && !warded(1087));
}

fn record(id: u16, effects: &[(usize, [u16; 2])], value: [u16; 2], cap: u16) -> Spell {
    let mut spell = Spell {
        id,
        name: 0,
        description: 0,
        short_description: 0,
        icon: String::new(),
        sprites: [0; 3],
        launch: 2,
        regeneration: [0; 2],
        effects: [[0; 2]; 13],
        values: [[0; 2]; 3],
        caps: [0; 3],
        element: 0,
        classes: 4,
        flags: 0,
    };
    for &(pair, of) in effects {
        spell.effects[pair] = of;
    }
    spell.values[0] = value;
    spell.caps[0] = cap;
    spell
}

#[test]
fn the_stone_skin_and_the_regeneration_give_their_records_effects_for_their_value() {
    // GOG 2.28's 2: the defence 15 + 5·L, the physical resistance 25 + 40·L, the poison's
    // 10 + 15·L, for 44 + L seconds at most 120; 32: the regeneration 135 + 15·L for 70 + 2·L
    // at most 180.
    let skin = record(
        2,
        &[(5, [15, 5]), (6, [25, 40]), (9, [10, 15])],
        [44, 1],
        120,
    );
    let given: Vec<_> = effects(&skin, 1)
        .into_iter()
        .map(|(e, s)| (e.id, e.value, e.art, s))
        .collect();
    assert_eq!(
        given,
        [(2, 0.2, 2, 45.0), (7, 65.0, 2, 45.0), (10, 25.0, 2, 45.0)]
    );
    assert_eq!(effects(&skin, 90)[0].1, 120.0);
    let reiki = record(32, &[(12, [135, 15])], [70, 2], 180);
    let [(regeneration, seconds)] = effects(&reiki, 1)[..] else {
        panic!("one effect");
    };
    assert_eq!(
        (regeneration.id, regeneration.value, seconds),
        (12, 1.5, 72.0)
    );
    assert_eq!(
        lasting(&reiki, 1),
        (
            Effect {
                id: LASTS,
                whole: 0,
                value: 0.0,
                art: 32,
                level: 0
            },
            72.0
        )
    );
    assert!(lasts(STONE_SKIN) && lasts(REIKI) && !lasts(HEALING) && !lasts(FIREBALL));
}

#[test]
fn the_seraphims_lights_strike_about_them_once_a_second() {
    assert_eq!(
        [HOLY_LIGHT, BLADES_OF_LIGHT, LIGHT].map(|s| area(s).map(|a| (a.reach, a.follows))),
        [
            Some((150.0, false)),
            Some((110.0, true)),
            Some((200.0, true))
        ]
    );
    assert_eq!(area(LIGHT).unwrap().classes, [5, 9, 11]);
    assert!(area(LIGHTNING).is_none() && borne(LIGHT) && !borne(HOLY_LIGHT));
    // GOG 2.28's 15 lives 24 + L seconds, at most 60; 17 and 20 44 + L, at most 120.
    let light = record(HOLY_LIGHT, &[(2, [6, 9])], [24, 1], 60);
    assert_eq!((value(&light, 0, 1), value(&light, 0, 50)), (25, 60));
    assert_eq!(
        [LIGHTNING, HOLY_LIGHT, BLADES_OF_LIGHT, LIGHT].map(share),
        [Some(0.5), Some(0.65), Some(0.35), Some(0.35)]
    );
    assert_eq!((share(9), share(44), share(70)), (None, None, Some(0.95)));
}

#[test]
fn the_crusaders_strength_raises_the_attack_and_the_shield_turns_arrows() {
    // GOG 2.28's 21: the attack 50 + 25·L for 44 + L at most 120; 22: 43 + 2·L at most 120.
    let strength = record(CRUSADERS_STRENGTH, &[(4, [50, 25])], [44, 1], 120);
    let [(attack, seconds)] = effects(&strength, 1)[..] else {
        panic!("one effect");
    };
    assert_eq!((attack.id, attack.value, seconds), (1, 0.75, 45.0));
    let shield = record(HOLY_SHIELD, &[], [43, 2], 120);
    let (deflection, seconds) = holy_shield(&shield, 3);
    assert_eq!(
        (deflection.id, deflection.art, deflection.level, seconds),
        (0x19, 22, 3, 49.0)
    );
    assert_eq!(holy_shield(&shield, 60).1, 120.0);
    assert!(lasts(CRUSADERS_STRENGTH) && lasts(HOLY_SHIELD));
}

#[test]
fn the_irritation_and_the_conversion_hold_their_target_by_the_levels() {
    // GOG 2.28's 18 and 19: the value 0 14 + L, at most 30 and 25.
    let irritation = record(IRRITATION, &[], [14, 1], 30);
    // Seen: the Seraphim of level 1 on a goblin of level 5, the effect 13 of the whole
    // value 1 for 3 s, trunc(15/4).
    let (effect, seconds) = holding(&irritation, 1, 1, 5).unwrap();
    assert_eq!(
        (effect.id, effect.whole, effect.art, seconds),
        (13, 1, 18, 3.0)
    );
    // A caster of the target's level or above takes the whole value 0, by 5L/M at most 1.
    assert_eq!(holding(&irritation, 1, 10, 10).unwrap().1, 7.5);
    assert_eq!(holding(&irritation, 2, 10, 5).unwrap().1, 16.0);
    let conversion = record(CONVERSION, &[], [14, 1], 25);
    let (effect, seconds) = holding(&conversion, 1, 1, 5).unwrap();
    assert_eq!((effect.id, seconds), (14, 15.0));
    assert!(holding(&record(HOLY_SHIELD, &[], [43, 2], 120), 1, 1, 1).is_none());
}

#[test]
fn the_mages_skins_and_shields_turn_arrows_and_strike_about_him() {
    // GOG 2.28's 24: the defence 15 + 5·L, the fire resistance 25 + 40·L, for 44 + L at most
    // 120; 30: the four resistances; 27: the attack and the speed, for 19 + L at most 60.
    let skin = record(
        FIRE_SKIN,
        &[(1, [2, 3]), (5, [15, 5]), (7, [25, 40])],
        [44, 1],
        120,
    );
    let given: Vec<_> = effects(&skin, 1)
        .iter()
        .map(|(e, _)| (e.id, e.value))
        .collect();
    assert_eq!(given, [(2, 0.2), (8, 65.0)]);
    let turns: Vec<_> = turning(&skin, 2)
        .iter()
        .map(|(e, s)| (e.id, e.level, *s))
        .collect();
    assert_eq!(turns, [(0x19, 2, 46.0)]);
    let wall = record(
        SHIELD_WALL,
        &[(6, [4, 6]), (7, [4, 6]), (8, [25, 40]), (9, [4, 6])],
        [44, 1],
        120,
    );
    let ids: Vec<_> = turning(&wall, 1).iter().map(|(e, _)| e.id).collect();
    assert_eq!(ids, [0x19, 0x1A]);
    assert_eq!(effects(&wall, 1).len(), 4);
    let quickening = record(QUICKENING, &[(4, [10, 7]), (10, [13, 2])], [19, 1], 60);
    let given: Vec<_> = effects(&quickening, 1)
        .iter()
        .map(|(e, s)| (e.id, e.value, *s))
        .collect();
    assert_eq!(given, [(1, 0.17, 20.0), (28, 1.15, 20.0)]);
    assert_eq!(area(FIRE_SKIN).map(|a| a.reach), Some(120.0));
    assert_eq!(area(GUST).map(|a| a.reach), Some(125.0));
    // The gust disarms surely a creature more than 3 levels below the spell's, and one of its
    // own level in one case of 19 (#2298).
    let mut dice = crate::spawning::Rng::of(3, 4, 5);
    assert!(gust_disarms(10, 6, &mut dice) && gust_disarms(0, 50, &mut dice));
    let disarmed = (0..19_000)
        .filter(|_| gust_disarms(10, 10, &mut dice))
        .count();
    assert!((800..1200).contains(&disarmed), "{disarmed}");
    assert!(turning(&record(SPRING, &[], [70, 2], 180), 1).is_empty());
    // The stone, the cage, 19, 36 and 1031 test their target's level, a boss's times 1.3:
    // at the caster's level 1 and the spell's 1, a target of 5 passes, of 6 not; a boss of 4
    // (5.2, truncated 5) passes, of 5 (6.5) not; another spell always.
    assert!(level_admits(CAGE, (5, false), (1, 1)) && !level_admits(CAGE, (6, false), (1, 1)));
    assert!(level_admits(STONE, (4, true), (1, 1)) && !level_admits(STONE, (5, true), (1, 1)));
    // A boss of 20 is 25 (25.999…, the float 1.3 a little short of it), above 2 + 20.
    assert!(!level_admits(STONE, (20, true), (5, 4)) && level_admits(STONE, (20, false), (5, 4)));
    assert!(level_admits(19, (14, false), (10, 2)) && !level_admits(36, (15, false), (10, 2)));
    // The master's bite 1031 so too: at the Vampiress's level 10 and the art's 2, a target
    // of 14 passes, of 15 not; a boss of 11 (14.3, truncated 14) passes, of 12 (15.6) not.
    assert!(level_admits(1031, (14, false), (10, 2)) && !level_admits(1031, (15, false), (10, 2)));
    assert!(level_admits(1031, (11, true), (10, 2)) && !level_admits(1031, (12, true), (10, 2)));
    assert!(level_admits(FIREBALL, (99, true), (1, 1)) && level_admits(1030, (99, true), (1, 1)));
    // The spells that last refuse a cast while their effects hold.
    assert_eq!(
        (locked_by(FIRE_SKIN), locked_by(FIREBALL)),
        (&[24][..], &[][..])
    );
    let locked = |spell| !locked_by(spell).is_empty();
    assert!(locked(17) && locked(40) && !locked(13));
    assert!(locked(3) && locked(crate::casts::SPRINTERS_AURA) && !locked(73));
}

#[test]
fn the_dwarfs_greed_burrowing_and_steel_give_their_effects() {
    // GOG 2.28's 55: the defence's pair (100, 10), the value 0 19 + L at most 60, the value 1
    // 15 + 5·L; 59: the attack (15, 10), the physical resistance (100, 15), 29 + L at most 90.
    let mut greed = record(GREED, &[(5, [100, 10])], [19, 1], 60);
    greed.values[1] = [15, 5];
    let [(effect, seconds)] = dwarfs(&greed, 2)[..] else {
        panic!("one effect");
    };
    assert_eq!(
        (effect.id, effect.whole, effect.value, seconds),
        (42, 2, 120.0, 21.0)
    );
    assert_eq!(treasure(&greed, 2), 25);
    let steel = record(STEEL, &[(4, [15, 10]), (6, [100, 15])], [29, 1], 90);
    let given: Vec<_> = dwarfs(&steel, 1)
        .iter()
        .map(|(e, s)| (e.id, e.value, *s))
        .collect();
    assert_eq!(given, [(56, 115.0, 30.0), (1, 0.25, 30.0), (2, 0.0, 30.0)]);
    let burrowing = record(BURROWING, &[(5, [30, 20])], [7, 1], 15);
    assert_eq!(dwarfs(&burrowing, 1)[0].0.id, 58);
    assert_eq!(effects(&burrowing, 1)[0].0.id, 2);
    assert!(dwarfs(&record(ARMOUR, &[], [44, 1], 120), 1).is_empty());
}

#[test]
fn the_dwarfs_sign_carries_mines_by_the_ratio_of_its_values() {
    // GOG 2.28's 56: the value 0 400 + 224·L at most 11, the value 1 101 + 20·L: 5 mines at
    // level 1, 8 at level 10, 11 from level 178.
    let mut mines = record(MINES, &[(0, [8, 8]), (1, [7, 7])], [400, 224], 11);
    mines.values[1] = [101, 20];
    assert_eq!(
        [1, 10, 200].map(|level| ratio(&mines, 0, 1, level)),
        [5, 8, 11]
    );
    mines.values[1] = [0, 0];
    assert_eq!(ratio(&mines, 0, 1, 1), 11);
}

#[test]
fn the_daemons_doom_rises_with_his_kills_and_falls_with_the_time() {
    // GOG 2.28's 62: the value 0 24 + L at most 60, 1 840 + 60·L, 2 56 + 4·L.
    let mut doom = record(DOOM, &[], [24, 1], 60);
    doom.values[1] = [840, 60];
    doom.values[2] = [56, 4];
    let [(effect, seconds)] = daemons(&doom, 1)[..] else {
        panic!("one effect");
    };
    assert_eq!(
        (effect.id, effect.whole, effect.value, effect.level, seconds),
        (46, 60, 1.0, 900, 25.0)
    );
    // Each kill a third of the way to 1.9, then the fall of 0.06 a second.
    let once = doom_kills(1.0, 900);
    assert!((once - 1.3).abs() < 1e-6);
    assert!((doom_kills(once, 900) - 1.5).abs() < 1e-6);
    assert!((doom_fades(1.3, 60, 2.0) - 1.18).abs() < 1e-6);
    assert_eq!(doom_fades(1.03, 60, 1.0), 1.0);
    // The most the kills raise it to: where a kill adds nothing, 1.9 (#1741).
    assert!((doom_most(900) - 1.9).abs() < 1e-6);
    assert!((doom_kills(doom_most(900), 900) - doom_most(900)).abs() < 1e-6);
    // The spellproof's share: 40 + 20 times 1.25 among three, all magic.
    assert_eq!(
        spellproof_share([0.0, 20.0, 40.0, 0.0], 1.25, 3),
        Some([0.0, 0.0, 25.0, 0.0])
    );
    assert_eq!(spellproof_share([10.0, 0.0, 0.0, 0.0], 1.0, 0), None);
    // Of two kinds alike the first.
    assert_eq!(
        spellproof_share([10.0, 10.0, 0.0, 0.0], 1.0, 1),
        Some([20.0, 0.0, 0.0, 0.0])
    );
    // The choir's slowing: 2M/(15·L) held to 0.5 to 1, a boss's level times 1.3.
    assert!((choir_slows(30, false, 4) - 1.0).abs() < 1e-6);
    assert!((choir_slows(15, false, 2) - 1.0).abs() < 1e-6);
    assert!((choir_slows(12, false, 2) - 0.8).abs() < 1e-6);
    assert!((choir_slows(1, false, 5) - 0.5).abs() < 1e-6);
    assert!((choir_slows(10, true, 2) - 13.0 / 15.0).abs() < 1e-6);
    // 63: the fire (4, 1), the attack (20, 20), the value 1 25 + 5·L, twice.
    let mut force = record(FORCE, &[(1, [4, 1]), (4, [20, 20])], [29, 1], 90);
    force.values[1] = [25, 5];
    let given: Vec<_> = daemons(&force, 1)
        .iter()
        .map(|(e, _)| (e.id, e.whole, e.value))
        .collect();
    assert_eq!(
        given,
        [
            (4, 1, 0.3),
            (59, 5, 0.0),
            (1, 0, 0.4),
            (4, 1, 0.3),
            (59, 5, 0.0),
            (1, 0, 0.4)
        ]
    );
    // 67: the attack and the defence (110, 10): −1/6 at level 1, for 1 s.
    let terror = record(FEAR, &[(4, [110, 10]), (5, [110, 10])], [25, 0], 0);
    let given = fear(&terror, 1);
    assert_eq!(given.len(), 2);
    assert!((given[0].0.value + 1.0 / 6.0).abs() < 1e-6 && given[1].1 == 1.0);
}

#[test]
fn the_mages_meteors_splinters_and_whirlwinds_come_by_their_values() {
    // GOG 2.28's 26: 201 + 100·L over 93 + 7·L, at most 16; 34: 325 + 108·L over 103 + 5·L,
    // at most 21; 29: 6 + L at most 20.
    let mut meteors = record(METEORS, &[(0, [15, 9]), (1, [3, 2])], [201, 100], 16);
    meteors.values[1] = [93, 7];
    assert_eq!([1, 10, 20].map(|l| count(&meteors, l)), [3, 7, 9]);
    let mut splinters = record(SPLINTERS, &[(0, [2, 3]), (2, [2, 3])], [325, 108], 21);
    splinters.values[1] = [103, 5];
    assert_eq!([1, 10, 20].map(|l| count(&splinters, l)), [4, 9, 12]);
    let whirlwind = record(WHIRLWIND, &[(3, [6, 4])], [6, 1], 20);
    assert_eq!(count(&whirlwind, 1), 7);
    let winds = fan(WHIRLWIND, 7, 0.0);
    assert!((winds[0] + 0.25).abs() < 1e-6 && (winds[6] - 0.35).abs() < 1e-6);
    // Four splinters at 100: 0.15 apart, from −0.15 to 0.3, as the original's at 82.09 (#4224).
    let shards = fan(SPLINTERS, 4, 100.0);
    assert!((shards[0] + 0.15).abs() < 1e-6 && (shards[3] - 0.3).abs() < 1e-6);
    let seen = fan(SPLINTERS, 4, 82.09);
    assert!((seen[0] + 15.0 / 82.09).abs() < 1e-6 && (seen[3] - 30.0 / 82.09).abs() < 1e-6);
    assert_eq!(fan(SPLINTERS, 2, 20.0), [0.0, 0.3]);
    assert!((fan(SPLINTERS, 3, 300.0)[0] + 0.025).abs() < 1e-6);
    // The spiral's flame at its full growth, 40 to 120.
    assert!((spiral_radius(175.0, 0.0) - 120.0).abs() < 1e-4);
    assert!((spiral_radius(175.0, std::f32::consts::PI) - 40.0).abs() < 1e-4);
    assert!((spiral_radius(175.0, std::f32::consts::FRAC_PI_3) - 100.0).abs() < 1e-4);
    // Its growth taken whole and held to 175: after 0.0105 s, 1.575 grown is 1.
    let grown = SPIRAL_GROWS * 0.0105;
    assert!((spiral_radius(grown, 0.0) - 120.0 / 175.0).abs() < 1e-6);
    assert!((spiral_radius(175.9, 0.0) - 120.0).abs() < 1e-4);
    assert!((spiral_radius(180.0, 0.0) - 120.0).abs() < 1e-4);
}

#[test]
fn the_teleport_goes_along_its_line_to_the_last_point_he_may_stand_on() {
    let open = |_: [f32; 2]| true;
    // Toward a point 300 off, 90 points: it stops before passing it.
    assert_eq!(
        teleport([0.0, 0.0], [300.0, 0.0], 90, open, open),
        [300.0, 0.0]
    );
    // Only 10 points: 90 at most.
    assert_eq!(
        teleport([0.0, 0.0], [300.0, 0.0], 10, open, open),
        [90.0, 0.0]
    );
    // A wall at 150 stops it; a stretch he may not stand on before is passed over.
    let wall = |p: [f32; 2]| p[0] < 150.0;
    let ground = |p: [f32; 2]| !(100.0..130.0).contains(&p[0]);
    assert_eq!(
        teleport([0.0, 0.0], [300.0, 0.0], 90, wall, ground),
        [140.0, 0.0]
    );
    assert_eq!(teleport([5.0, 5.0], [5.0, 5.0], 90, open, open), [5.0, 5.0]);
    // From elsewhere than the origin, the point stops it alike.
    assert_eq!(
        teleport([100.0, 100.0], [400.0, 100.0], 90, open, open),
        [400.0, 100.0]
    );
    // A caster that is no player passes the point, as far as its points.
    assert_eq!(
        teleport_through([0.0, 0.0], [300.0, 0.0], 90, open, open),
        [890.0, 0.0]
    );
    assert_eq!(
        teleport_through([0.0, 0.0], [300.0, 0.0], 90, wall, ground),
        [140.0, 0.0]
    );
}

#[test]
fn the_changeling_changes_the_weaker_creatures_for_its_seconds() {
    // GOG 2.28's 36: v₀ 14 + L at most 30.
    let changeling = record(CHANGELING, &[], [14, 1], 30);
    assert_eq!(changed_seconds(&changeling, 1, Rank::Common), 15.0);
    assert_eq!(changed_seconds(&changeling, 1, Rank::Levelled), 15.0);
    // A boss and a champion stay a third.
    assert_eq!(changed_seconds(&changeling, 1, Rank::Boss), 5.0);
    assert_eq!(changed_seconds(&changeling, 1, Rank::Champion), 5.0);
    assert_eq!(changed_seconds(&changeling, 10, Rank::Champion), 8.0);
    assert_eq!(changed_seconds(&changeling, 40, Rank::Common), 30.0);
    assert!(changes(2, false, 5, Rank::Common, 1, 1));
    assert!(!changes(2, false, 6, Rank::Common, 1, 1));
    assert!(!changes(2, false, 5, Rank::Boss, 1, 1));
    // A boss's level times 1.3 truncated: 6.5 is 6, below 6.2; a champion's is its own.
    assert!(changes(2, false, 5, Rank::Boss, 3, 1));
    assert!(!changes(2, false, 7, Rank::Boss, 3, 1));
    assert!(!changes(2, false, 7, Rank::Champion, 3, 1));
    assert!(changes(2, false, 6, Rank::Champion, 3, 1));
    // 8 times 1.3 is 10, not below 9.4, where a champion's 8 is.
    assert!(!changes(2, false, 8, Rank::Boss, 11, 1));
    assert!(changes(2, false, 8, Rank::Champion, 11, 1));
    assert!(!changes(2, true, 1, Rank::Common, 1, 1));
    assert!(!changes(10, false, 1, Rank::Common, 1, 1));
    assert_eq!(ANIMALS.len(), 14);
}

#[test]
fn the_banishing_circles_runes_lie_at_whole_places_200_about_the_caster() {
    // docs/re/effects.md, "The banishing circle's runes" (#4712).
    let places: Vec<[f32; 2]> = (0..8).map(|i| rune_place([1_000.5, 2_000.5], i)).collect();
    assert_eq!(
        places,
        [
            [1_096.0, 1_824.0],
            [944.0, 1_808.0],
            [824.0, 1_904.0],
            [808.0, 2_056.0],
            [904.0, 2_176.0],
            [1_056.0, 2_192.0],
            [1_176.0, 2_096.0],
            [1_192.0, 1_944.0],
        ]
    );
}

#[test]
fn the_ring_of_frosts_objects_lie_at_whole_places_170_about_the_caster() {
    // Seen 2026-12-04 in the original (#4077): the caster at (221826, 142616).
    let here = [221_826.0, 142_616.0];
    let offsets: Vec<[f32; 2]> = (0..8)
        .map(|k| {
            let at = frost_place(here, k);
            [at[0] - here[0], at[1] - here[1]]
        })
        .collect();
    assert_eq!(
        offsets,
        [
            [81.0, -150.0],
            [-48.0, -164.0],
            [-150.0, -82.0],
            [-164.0, 47.0],
            [-82.0, 149.0],
            [47.0, 163.0],
            [149.0, 81.0],
            [163.0, -48.0],
        ]
    );
}

#[test]
fn the_ring_of_frost_slows_a_creature_by_its_level_over_the_rings() {
    assert_eq!(frost_slow(1, 1, false, false), 0.3);
    assert_eq!(frost_slow(1, 9, false, false), 0.6);
    assert_eq!(frost_slow(1, 30, false, false), 0.8);
    assert_eq!(frost_slow(2, 9, true, false), 0.6);
    assert_eq!(frost_slow(3, 9, true, true), 0.8);
    let held = |value| Effect::new(15, value);
    assert_eq!(crate::fight::time_factor(&[]), 1.0);
    assert_eq!(crate::fight::time_factor(&[held(0.5), held(0.3)]), 0.3);
    assert_eq!(crate::fight::time_factor(&[held(0.0)]), 1e-4);
}

#[test]
fn the_banishing_circle_sends_the_weaker_creatures_700_away() {
    assert!(banishes(1, 8, false));
    assert!(!banishes(1, 9, false));
    assert!(banishes(2, 13, false) && !banishes(2, 14, false));
    assert!(!banishes(10, 1, true));
    assert_eq!(banished_to([300.0, 400.0], [0.0, 0.0]), [720.0, 960.0]);
    assert_eq!(banished_to([5.0, 5.0], [5.0, 5.0]), [705.0, 5.0]);
}

#[test]
fn a_zone_holds_the_cells_within_4_along_each_axis() {
    assert!(in_zone((10, 10), (10, 10)));
    assert!(in_zone((14, 6), (10, 10)));
    assert!(in_zone((6, 14), (10, 10)));
    assert!(!in_zone((15, 10), (10, 10)));
    assert!(!in_zone((5, 10), (10, 10)));
    assert!(!in_zone((10, 15), (10, 10)));
    assert!(!in_zone((10, 5), (10, 10)));
}

#[test]
fn every_zone_holds_the_9_by_9_cells_about_its_cell_and_no_other() {
    let square = |(x, y): (i32, i32), reach: i32| -> Vec<(i32, i32)> {
        (y - reach..=y + reach)
            .flat_map(|cy| (x - reach..=x + reach).map(move |cx| (cx, cy)))
            .collect()
    };
    for zone in [(4, 4), (10, 10), (511, 300)] {
        let held: Vec<_> = square(zone, 8)
            .into_iter()
            .filter(|&cell| in_zone(cell, zone))
            .collect();
        assert_eq!(held.len(), 81);
        assert_eq!(held, square(zone, 4));
    }
}

#[test]
fn each_spell_acts_below_the_share_of_its_clip_that_the_originals_table_gives_it() {
    // docs/re/arts.md, "When it acts": the shares by the spell, none for 9 and 10, which compare
    // none, nor for those the cast's switch does not know.
    let shares: [(f32, &[u16]); 17] = [
        (1.0, &[1]),
        (0.9, &[3, 42, 43, 57]),
        (0.8, &[14, 35, 37, 39, 40]),
        (0.78, &[50]),
        (0.73, &[34]),
        (0.7, &[11, 24, 38]),
        (0.66, &[5, 29, 52, 53]),
        (0.65, &[15, 33]),
        (0.64, &[49]),
        (0.6, &[6, 23]),
        (0.56, &[2, 4, 16, 18, 19, 27]),
        (
            0.5,
            &[
                7, 8, 12, 13, 26, 28, 41, 55, 56, 58, 61, 63, 64, 65, 66, 67, 72,
            ],
        ),
        (0.44, &[69]),
        (0.35, &[17, 20, 21, 22, 25, 30, 31, 32, 36]),
        (0.2, &[59, 60, 71]),
        (0.1, &[62]),
        (0.95, &[70]),
    ];
    let none = [9, 10, 44, 45, 46, 47, 48, 51, 54, 68];
    for spell in 1..=72 {
        let given = shares
            .iter()
            .find(|(_, spells)| spells.contains(&spell))
            .map(|&(share, _)| share);
        assert_eq!(given.is_none(), none.contains(&spell), "the spell {spell}");
        assert_eq!(share(spell), given, "the spell {spell}");
    }
}

#[test]
fn a_spellproof_shares_a_spell_out_truncated_in_the_kind_of_its_largest_damage() {
    // 1 + 9 times 1.0 among 4, 2.5, truncated, all of the poison's kind, the largest.
    assert_eq!(
        spellproof_share([1.0, 0.0, 0.0, 9.0], 1.0, 4),
        Some([0.0, 0.0, 0.0, 2.0])
    );
    // 3 + 4 times 1.5 among 1, 10.5, truncated, of the fire's.
    assert_eq!(
        spellproof_share([0.0, 4.0, 3.0, 0.0], 1.5, 1),
        Some([0.0, 10.0, 0.0, 0.0])
    );
}

#[test]
fn the_times_factor_is_the_value_of_the_last_hold_and_of_no_other_effect() {
    use crate::fight::{TIME, time_factor};
    let held = |value| Effect::new(TIME, value);
    assert_eq!(time_factor(&[held(0.25)]), 0.25);
    // An effect of another id, before or after the hold, is not the time's.
    assert_eq!(time_factor(&[Effect::new(TIME + 1, 0.5)]), 1.0);
    assert_eq!(
        time_factor(&[
            Effect::new(TIME - 1, 0.7),
            held(0.4),
            Effect::new(TIME + 1, 0.6)
        ]),
        0.4
    );
}

#[test]
fn the_whirlwind_knocks_back_a_creature_below_its_level() {
    // GOG 2.28's 29: v₁ 60 + 10·L at most 200.
    let mut whirlwind = record(WHIRLWIND, &[], [6, 1], 20);
    whirlwind.values[1] = [60, 10];
    whirlwind.caps[1] = 200;
    assert_eq!(whirlwind_knocks(&whirlwind, 1, 1), (70.0, 5.4));
    assert_eq!(whirlwind_knocks(&whirlwind, 20, 10).0, 200.0);
    assert!(whirlwind_knocks_back(5.4, 5, false, false));
    assert!(!whirlwind_knocks_back(5.4, 6, false, false));
    assert!(!whirlwind_knocks_back(5.4, 5, true, false));
    assert!(!whirlwind_knocks_back(5.4, 1, false, true));
    // A boss's level times the float 1.3 truncated (#4076): 5 for 4, and 12 for 10, its
    // product 12.9999995.
    assert!(whirlwind_knocks_back(5.1, 4, true, false));
    assert!(whirlwind_knocks_back(12.5, 10, true, false));
    assert!(!whirlwind_knocks_back(12.0, 10, true, false));
}

#[test]
fn the_wood_elfs_thorns_souls_and_cages_come_by_their_values() {
    // GOG 2.28's 39: 10 + 130·L at most 10 over 49 + 21·L; 41 the same at most 8; 40: 14 + L
    // at most 30.
    let mut thorns = record(THORNS, &[(2, [2, 1]), (3, [4, 3])], [10, 130], 10);
    thorns.values[2] = [49, 21];
    assert_eq!([1, 5, 10].map(|l| count(&thorns, l)), [2, 4, 5]);
    let mut souls = record(SOULS, &[(0, [9, 5]), (2, [5, 2])], [10, 130], 8);
    souls.values[2] = [49, 21];
    assert_eq!([1, 10, 100].map(|l| count(&souls, l)), [2, 5, 6]);
    let cage = record(CAGE, &[], [14, 1], 30);
    assert_eq!([1, 5, 6, 20].map(|l| count(&cage, l)), [3, 3, 4, 4]);
}

#[test]
fn the_hellfire_strikes_from_its_growth_to_its_seconds_and_shrinks_two_more() {
    assert_eq!(hellfire_times(30.0), (30.0, 32.0));
    assert_eq!(hellfire_times(1.0), (2.0, 4.0));
}

#[test]
fn the_hell_disk_turns_past_its_slack_and_slows_to_hover() {
    assert_eq!(disk_turns(0.4, 0.1), 0.0);
    assert_eq!(disk_turns(1.0, 0.01), 0.25);
    assert_eq!(disk_turns(1.0, 0.1), 1.0);
    assert_eq!(disk_slows(12.0), 1.0);
    assert_eq!(disk_slows(9.0), 0.5);
    assert_eq!(disk_slows(5.0), 0.0);
}

#[test]
fn a_thorn_strikes_through_its_rise_and_sink_and_a_creatures_stands_three_seconds() {
    // GOG 2.28's 39 lives 19 + L at most 50, the 65's tentacle 10 s.
    let mut thorns = record(THORNS, &[], [0, 0], 0);
    thorns.values[1] = [19, 1];
    thorns.caps[1] = 50;
    assert_eq!(thorn_seconds(&thorns, 1, true), 22.0);
    assert_eq!(thorn_seconds(&thorns, 40, true), 52.0);
    assert_eq!(thorn_seconds(&thorns, 40, false), 5.0);
    let mut tentacles = record(TENTACLES, &[], [44, 1], 90);
    tentacles.values[1] = [10, 0];
    assert_eq!(tentacle_seconds(&tentacles, 7), 11.0);
}

#[test]
fn a_creatures_stone_or_cage_holds_three_seconds_and_a_heros_its_value() {
    // GOG 2.28's 25 and 40 hold 14 + L at most 30.
    let mut stone = record(STONE, &[], [0, 0], 0);
    stone.values[0] = [14, 1];
    stone.caps[0] = 30;
    assert_eq!(holds(&stone, 3, true), 17);
    assert_eq!(holds(&stone, 40, true), 30);
    assert_eq!(holds(&stone, 40, false), 3);
    let mut cage = record(CAGE, &[], [0, 0], 0);
    cage.values[0] = [14, 1];
    assert_eq!(holds(&cage, 10, false), 3);
}

#[test]
fn the_healing_heals_its_value_raised_by_the_magic_lore() {
    // 10 + 50·L, times 1.12 by the magic lore at level 1.
    let healing_record = record(7, &[], [10, 50], 0);
    assert_eq!(healing(&healing_record, 1, 12.0), 67);
    assert_eq!(healing(&healing_record, 2, 0.0), 110);
}

#[test]
fn the_fireball_acts_at_two_thirds_of_its_clip_left_and_flies_faster_by_its_level() {
    assert_eq!(share(FIREBALL), Some(0.66));
    assert_eq!(share(10), None);
    // At level 1, 160 a second for 2.5 s, some 400; held at 500 from level 35.
    assert_eq!((fireball_speed(1, true), fireball_life(1)), (160.0, 2.5));
    assert_eq!(
        (fireball_speed(35, true), fireball_speed(60, true)),
        (500.0, 500.0)
    );
    // A creature's: the magic skeletons of level 10 cast it at 3, so at 154 (seen, #3259).
    assert_eq!(fireball_speed(3, false), 154.0);
    assert_eq!(
        (fireball_speed(46, false), fireball_speed(47, false)),
        (498.0, 500.0)
    );
    assert!(made(FIREBALL) && made(REIKI) && !made(6));
}

#[test]
fn the_emerging_glow_rises_over_a_third_of_ten_seconds_and_falls_over_five() {
    // Unseen at its making, a grey of 76 after 1 s, in its first phase.
    assert_eq!(emerging_glow(0.0), (0.0, true));
    assert_eq!(emerging_glow(1.0), (76.0 / 255.0, true));
    assert_eq!(emerging_glow(3.3), (252.0 / 255.0, true));
    // Its second phase at full, then a fifth of it a second down, the grey truncated.
    assert_eq!(emerging_glow(EMERGING_RISES), (1.0, false));
    assert_eq!(emerging_glow(EMERGING_RISES + 2.5), (127.0 / 255.0, false));
    assert_eq!(
        emerging_glow(EMERGING_RISES + EMERGING_FALLS + 1.0),
        (0.0, false)
    );
    assert!((EMERGING_RISES + EMERGING_FALLS - 8.333_333).abs() < 1e-4);
}

#[test]
fn the_skin_of_lava_pulses_between_a_quarter_and_three_quarters() {
    assert_eq!(lava_skin_grey(0.0), 128.0 / 255.0);
    let peak = std::f32::consts::FRAC_PI_8;
    assert_eq!(lava_skin_grey(peak), 192.0 / 255.0);
    assert_eq!(lava_skin_grey(3.0 * peak), 64.0 / 255.0);
}

#[test]
fn a_vision_is_gold_or_red_by_its_type_and_pulses_by_the_real_clock() {
    // The Daemon's vision and Valor's ghost, and the state 22's other types, gold; any other
    // vision red.
    assert_eq!(VISIONS.map(vision), ["fx_multiTexBase06"; 2]);
    assert_eq!(vision(322), "fx_multiTexBase06");
    assert_eq!(vision(76), "fx_multiTexBase03");
    // 1.75·127.9 at 0, the sine's trough 191 and its crest 255 a quarter turn either way.
    assert_eq!(vision_grey(0.0), 223.0 / 255.0);
    let quarter = std::f64::consts::FRAC_PI_2 / 0.004;
    assert_eq!(vision_grey(quarter), 191.0 / 255.0);
    assert_eq!(vision_grey(3.0 * quarter), 255.0 / 255.0);
}

#[test]
fn the_crosses_pulse_by_the_real_clock_and_a_skin_blinks_out_every_fifth() {
    assert_eq!(cross_skin_grey(0.0), 50.0 / 255.0);
    let peak = std::f64::consts::FRAC_PI_2 / 0.007;
    assert_eq!(cross_skin_grey(peak), 100.0 / 255.0);
    assert_eq!(cross_skin_grey(3.0 * peak), 0.0);
    assert!(skin_shows(1.9));
    assert!(!skin_shows(1.7));
    assert!(skin_shows(0.3));
    assert!(!skin_shows(0.1));
}

#[test]
fn the_chain_lightning_leaps_to_the_nearest_foe_within_its_look_while_strikes_are_left() {
    let foes = [("far", 300.0), ("near", 120.0), ("beyond", CHAIN_LOOKS)];
    assert_eq!(chain_next(3, foes), Some("near"));
    assert_eq!(chain_next(1, [("far", 300.0)]), Some("far"));
    // None beyond its look, or once no strike is left.
    assert_eq!(chain_next(3, [("beyond", CHAIN_LOOKS)]), None);
    assert_eq!(chain_next(0, foes), None);
    assert_eq!(chain_next::<&str>(3, []), None);
}

#[test]
fn a_follower_shares_the_war_cry_at_half_its_second_value_and_its_sign_within_500() {
    let cry = [
        (Effect::new(1, 0.5), 30.0),
        (
            Effect {
                art: 1089,
                ..Effect::new(2, 0.6)
            },
            20.0,
        ),
    ];
    let shared = war_cry_shared(&cry);
    let values: Vec<_> = shared
        .iter()
        .map(|(effect, seconds)| (effect.id, effect.art, effect.value, *seconds))
        .collect();
    assert_eq!(values, [(1, 0, 0.3, 30.0), (2, 1089, 0.3, 20.0)]);
    // A cry of one effect: no second value to halve.
    assert_eq!(war_cry_shared(&cry[..1])[0].0.value, 0.0);
    assert!(war_cry_signed(499.9) && !war_cry_signed(WAR_CRY_SIGN_WITHIN));
}

#[test]
fn the_changeling_leaves_one_at_its_bound() {
    let near = |id, distance| Changeable {
        id,
        distance,
        class: 1,
        big: false,
        level: 1,
        rank: Rank::Common,
    };
    let mut dice = crate::spawning::Rng::of(0, 0, 1);
    let changed = changed([near(0, CHANGES_WITHIN), near(1, 10.0)], (10, 1), &mut dice);
    assert_eq!(changed.iter().map(|(c, _)| c.id).collect::<Vec<u8>>(), [1]);
}
