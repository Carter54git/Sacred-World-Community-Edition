use super::*;

/// `n` distinct pieces of the set `set`.
fn wearing(set: u8, n: u32) -> Worn {
    Worn::of((0..n).map(|i| (7000 + i, set)))
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn the_difficulty_scales_by_its_factor() {
    assert_eq!(Difficulty::ALL.map(factor), [1.0, 1.34, 1.67, 2.0, 2.34]);
    // `⌊c·D⌋` as the emulation gave it: 10 → 10, 13, 16, 20, 23; 3 → 3, 4, 5, 6, 7.
    assert_eq!(
        Difficulty::ALL.map(|d| whole(10.0, factor(d))),
        [10.0, 13.0, 16.0, 20.0, 23.0]
    );
    assert_eq!(
        Difficulty::ALL.map(|d| whole(3.0, factor(d))),
        [3.0, 4.0, 5.0, 6.0, 7.0]
    );
}

#[test]
fn the_pieces_count_by_their_distinct_types() {
    // Two of one type count once, an item of no set none.
    let worn = Worn::of([(7001, 2), (7001, 2), (7002, 2), (5000, 0), (7100, 9)]);
    assert_eq!((worn.count(2), worn.count(9), worn.count(0)), (2, 1, 0));
    assert_eq!(worn.sets().collect::<Vec<_>>(), [(2, 2), (9, 1)]);
}

#[test]
fn a_set_gives_its_rows_from_their_counts_on() {
    // Set 2 at 3 pieces on gold: a1 and a3 +16; its skills wait for 4.
    let three = stats(&wearing(2, 3), Difficulty::Gold, false);
    assert_eq!(three.attributes, [0.0, 16.0, 0.0, 16.0, 0.0, 0.0]);
    assert!(three.skills.is_empty());
    // At 5 the skills 9 and 11 of ⌊3·D⌋ and the skill 10 of ⌊2·D⌋.
    let five = stats(&wearing(2, 5), Difficulty::Gold, false);
    assert_eq!(five.skills, [(9, 5), (11, 5), (10, 3)]);
}

#[test]
fn the_values_take_the_difficulty_as_the_switch_does() {
    // Set 7 at 5 on niobium: the attack speed +46, the skill 25 +7, A's multiplier +0.351.
    let seven = stats(&wearing(7, 5), Difficulty::Niobium, false);
    assert_eq!(
        (seven.attack_speed, seven.skills.as_slice()),
        (46.0, &[(25, 7)][..])
    );
    assert!(close(seven.attack_times, 0.351));
    // Set 22 at 5 on silver: the fire resistance +40, its weapons' multiplier and its factor
    // +1.34.
    let starion = stats(&wearing(22, 5), Difficulty::Silver, false);
    assert_eq!(starion.resistances, [0.0, 40.0, 0.0, 0.0]);
    assert!(close(starion.weapon[1], 1.34) && close(starion.resistance_factors[1], 1.34));
    // Set 12 at 4 on bronze: the skill 19's ⌊2·D⌋ that its text calls ⌊3·D⌋.
    let octanion = stats(&wearing(12, 4), Difficulty::Bronze, false);
    assert_eq!(octanion.skills, [(14, 3), (19, 2)]);
    assert_eq!(octanion.attributes[4], 10.0);
    // Set 6 at 5 on bronze: a3 of ⌊5·D⌋ at 4 and ⌊10·D⌋ more at 5.
    assert_eq!(
        stats(&wearing(6, 5), Difficulty::Bronze, false).attributes[3],
        15.0
    );
    // Set 51 at 4 on niobium: the pace times 1.15·D.
    let haste = stats(&wearing(51, 4), Difficulty::Niobium, false);
    assert!(haste.pace_times.is_some_and(|times| close(times, 2.691)));
}

#[test]
fn the_flags_and_the_filled_sets_bonuses() {
    // The six sets' last flags, of the group 0x7C2 that multiplies the whole damage by D.
    for (set, pieces, bit) in [(39, 6, 0x2), (41, 6, 0x400), (44, 5, 0x40), (45, 5, 0x200)] {
        assert_eq!(
            stats(&wearing(set, pieces), Difficulty::Bronze, false).flags & 0x7C2,
            bit
        );
    }
    // Their strikes' whole damage times D: nothing on bronze, 2.34 on niobium (#1727).
    assert_eq!(
        stats(&wearing(39, 6), Difficulty::Niobium, false).whole_damage,
        Some(2.34)
    );
    assert_eq!(
        stats(&wearing(39, 5), Difficulty::Niobium, false).whole_damage,
        None
    );
    // The whole set 28 adds 10·D to the survival bonus's share (#1761).
    assert!(close(
        stats(&wearing(28, 6), Difficulty::Gold, false).survival,
        16.7
    ));
    assert_eq!(
        stats(&wearing(28, 5), Difficulty::Gold, false).survival,
        0.0
    );
    assert!(
        (crate::fight::survival_raise(121, 0.0, crate::fight::LONGEVITY) - 1.25).abs() < 1e-9,
        "half of the curve's 50 after 121 minutes"
    );
    // Set 60's flag only while one of its pieces holds others in its three first sockets.
    assert_eq!(stats(&wearing(60, 4), Difficulty::Bronze, false).flags, 0);
    let filled = wearing(60, 4).filled(60);
    assert_eq!(stats(&filled, Difficulty::Bronze, false).flags, 0x100_0000);
    // Its line, the cages' chance as the code rolls it: 30% on bronze, 70% on niobium (#2547).
    assert!(stats(&filled, Difficulty::Bronze, false).binds());
    assert!(told(60, &filled, Difficulty::Bronze, false).contains(&Told::Binds(30)));
    assert!(told(60, &filled, Difficulty::Niobium, false).contains(&Told::Binds(70)));
    assert!(!told(60, &wearing(60, 4), Difficulty::Bronze, false).contains(&Told::Binds(30)));
    assert!(!stats(&wearing(60, 4), Difficulty::Bronze, false).binds());
    // Set 58's flag at 6: a creature that would flee its wearer is struck down (#2547).
    assert!(stats(&wearing(58, 6), Difficulty::Bronze, false).strikes_fleeing());
    assert!(!stats(&wearing(58, 5), Difficulty::Bronze, false).strikes_fleeing());
    // Set 39's flag at 6: the weather snows (#2911).
    assert!(stats(&wearing(39, 6), Difficulty::Bronze, false).snows());
    assert!(!stats(&wearing(39, 5), Difficulty::Bronze, false).snows());
    assert!(!stats(&wearing(58, 6), Difficulty::Bronze, false).snows());
    // Its line at 6 (#2559).
    assert!(told(58, &wearing(58, 6), Difficulty::Bronze, false).contains(&Told::StrikesFleeing));
    assert!(!told(58, &wearing(58, 5), Difficulty::Bronze, false).contains(&Told::StrikesFleeing));
    // Set 23 has no case; the specials wait for the wearer's values.
    assert_eq!(
        stats(&wearing(23, 6), Difficulty::Bronze, false),
        Stats {
            worn: wearing(23, 6),
            factor: 1.0,
            ..Stats::default()
        }
    );
    assert_eq!(
        stats(&wearing(24, 5), Difficulty::Silver, false).specials,
        [Special::StrengthPart(53.0)]
    );
}

#[test]
fn the_list_tells_the_bonuses_reached_as_they_are_applied() {
    // Set 2 at 5 on gold, in its bonuses' order: the skill 10 that its text calls a life leech.
    let worn = wearing(2, 5);
    assert_eq!(
        told(2, &worn, Difficulty::Gold, false),
        [
            Told::Bonus(Bonus::Attribute(1, 16.0)),
            Told::Bonus(Bonus::Attribute(3, 16.0)),
            Told::Bonus(Bonus::Skill(9, 5)),
            Told::Bonus(Bonus::Skill(11, 5)),
            Told::Bonus(Bonus::Skill(10, 3)),
        ]
    );
    // A set's own lines alone.
    let both = Worn::of((0..5).map(|i| (7000 + i, 2)).chain([(7100, 3), (7101, 3)]));
    assert_eq!(
        told(2, &both, Difficulty::Gold, false),
        told(2, &worn, Difficulty::Gold, false)
    );
    assert!(told(3, &both, Difficulty::Gold, false).is_empty());
    assert!(both.wears(7100) && !both.wears(7102));
    // Set 3 at 4: its arts, and the flag that the foes' labels read (#1425).
    assert_eq!(
        told(3, &wearing(3, 4), Difficulty::Bronze, false),
        [
            Told::Bonus(Bonus::Arts(&[1014, 1015, 1016], 2)),
            Told::KnowEnemy
        ]
    );
    assert!(stats(&wearing(3, 4), Difficulty::Bronze, false).knows_enemies());
    assert!(!stats(&wearing(3, 3), Difficulty::Bronze, false).knows_enemies());
}

#[test]
fn the_whole_damage_and_the_survival_tell_their_shares() {
    // Set 39 at 6: snow alone on bronze, snow before whole damage (+134 %) on niobium.
    let worn = wearing(39, 6);
    let bronze = told(39, &worn, Difficulty::Bronze, false);
    assert!(bronze.contains(&Told::Snows));
    assert!(
        !bronze
            .iter()
            .any(|line| matches!(line, Told::WholeDamage(_)))
    );
    let silver = told(39, &worn, Difficulty::Silver, false);
    let snow_pos = silver
        .iter()
        .position(|line| matches!(line, Told::Snows))
        .expect("set 39@6 emits Snows on Silver");
    let damage_pos = silver
        .iter()
        .position(|line| matches!(line, Told::WholeDamage(share) if close(*share, 0.34)))
        .expect("set 39@6 emits WholeDamage(0.34) on Silver");
    assert!(snow_pos < damage_pos);
    assert!(matches!(
        told(39, &worn, Difficulty::Niobium, false).last(),
        Some(&Told::WholeDamage(share)) if close(share, 1.34)
    ));
    // Set 41 at 6 (another WHOLE_DAMAGE bit, not SNOWS): no Snows line, WholeDamage above Bronze.
    assert!(!told(41, &wearing(41, 6), Difficulty::Silver, false).contains(&Told::Snows));
    assert!(
        !told(41, &wearing(41, 6), Difficulty::Bronze, false)
            .iter()
            .any(|line| matches!(line, Told::WholeDamage(_)))
    );
    // Set 28's survival bonus last, from the six pieces the stats add it at.
    assert!(matches!(
        told(28, &wearing(28, 6), Difficulty::Gold, false).last(),
        Some(&Told::Survival(share)) if close(share, 16.7)
    ));
    assert!(
        !told(28, &wearing(28, 5), Difficulty::Gold, false)
            .iter()
            .any(|line| matches!(line, Told::Survival(_)))
    );
    // Set 53's seven pieces turn the items into gold, its line last.
    assert!(into_gold(&wearing(53, 7)) && !into_gold(&wearing(53, 6)));
    assert_eq!(
        told(53, &wearing(53, 7), Difficulty::Bronze, false).last(),
        Some(&Told::IntoGold)
    );
    assert!(!told(53, &wearing(53, 6), Difficulty::Bronze, false).contains(&Told::IntoGold));
}

#[test]
fn the_readers_of_the_counts_take_their_shares() {
    // Set 19 at 5 on gold: a kill's experience 16.7 % more, its line after its bonuses.
    let nineteen = stats(&wearing(19, 5), Difficulty::Gold, false);
    assert!(close(nineteen.experience(), 0.167));
    assert!(matches!(
        told(19, &wearing(19, 5), Difficulty::Gold, false).last(),
        Some(&Told::Experience(share)) if close(share, 0.167)
    ));
    // Set 1 at 6 on niobium: the rising chance 90 cut to ⌊90·(100 − 70.2)·0.01⌋ = 26.
    let feac = stats(&wearing(1, 6), Difficulty::Niobium, false);
    assert_eq!(feac.rising(90), 26);
    assert_eq!(
        stats(&wearing(1, 5), Difficulty::Niobium, false).rising(90),
        90
    );
    // Set 3 at 8 on silver: the luck 100 to ⌊100·1.268 + 0.5⌋ = 127; set 21 never reaches its
    // reader, asking six of its five pieces.
    assert!(close(
        stats(&wearing(3, 8), Difficulty::Silver, false).luck(100.0),
        127.0
    ));
    assert!(close(
        stats(&wearing(21, 5), Difficulty::Silver, false).luck(100.0),
        100.0
    ));
    // Set 1 at 5 on gold against the undead: fire times 2.002 and 1.501, the others 1.501; none
    // against a dragon. Its fire's line at 2, its four kinds' at 5.
    let feac = stats(&wearing(1, 5), Difficulty::Gold, false);
    let undead = feac.against(UNDEAD);
    assert!(close(undead[FIRE], 2.002 * 1.501) && close(undead[PHYSICAL], 1.501));
    assert_eq!(feac.against(DRAGONS), [1.0; KINDS]);
    assert!(matches!(
        told(1, &wearing(1, 5), Difficulty::Gold, false)[..],
        [Told::Against(UNDEAD, &[FIRE], fire), Told::Against(UNDEAD, ALL_KINDS, all)]
            if close(fire, 1.002) && close(all, 0.501)
    ));
    // Set 28 at 4 on niobium: the defence against a shot times 2.17.
    assert!(close(
        stats(&wearing(28, 4), Difficulty::Niobium, false).ranged_defence(),
        2.17
    ));
    assert!(close(
        stats(&wearing(28, 3), Difficulty::Niobium, false).ranged_defence(),
        1.0
    ));
    // The sight: set 29 at 3 and one of sets 52 and 57, once though both hold.
    let sight = Worn::of(
        (0..3)
            .map(|i| (7200 + i, 29))
            .chain((0..4).map(|i| (7300 + i, 52)))
            .chain((0..6).map(|i| (7400 + i, 57))),
    );
    assert!(close(
        stats(&sight, Difficulty::Bronze, false).sight(),
        150.0
    ));
    assert_eq!(
        told(29, &sight, Difficulty::Gold, false).last(),
        Some(&Told::Sight(50.0 * 1.67))
    );
    // Two sets of luck in turn, each rounded: 127, then ⌊127·1.268 + 0.5⌋ = 161.
    let both = Worn::of(
        (0..8)
            .map(|i| (7000 + i, 3))
            .chain((0..7).map(|i| (7100 + i, 9))),
    );
    assert!(close(
        stats(&both, Difficulty::Silver, false).luck(100.0),
        161.0
    ));
    // The stun's flag: set 64 at 3 adds 0.9·D, set 42 at 5 0.05·D; one term alone.
    assert!(close(
        stats(&wearing(64, 3), Difficulty::Gold, false).stun(10.0),
        10.0 + 0.9 * 1.67
    ));
    assert!(close(
        stats(&wearing(42, 5), Difficulty::Bronze, false).stun(10.0),
        10.05
    ));
    assert!(close(
        stats(&wearing(42, 4), Difficulty::Bronze, false).stun(10.0),
        10.0
    ));
    assert!(matches!(
        told(64, &wearing(64, 3), Difficulty::Bronze, false)[..],
        [.., Told::Stun(term)] if close(term, 0.9)
    ));
    // The magic defence's flag: set 41 at 5 adds 15·D, set 44 at 3 10·D (M17, #2277).
    assert!(close(
        stats(&wearing(41, 5), Difficulty::Bronze, false).magic_defence(4.0),
        19.0
    ));
    assert!(matches!(
        told(44, &wearing(44, 3), Difficulty::Gold, false)[..],
        [.., Told::MagicDefence(term)] if close(term, 10.0 * 1.67)
    ));
    // Set 63's flag at 4: its wearer's arrows pass through what they hit (#2276).
    assert!(stats(&wearing(63, 4), Difficulty::Bronze, false).pierces());
    assert!(!stats(&wearing(63, 3), Difficulty::Bronze, false).pierces());
    assert!(told(63, &wearing(63, 4), Difficulty::Bronze, false).contains(&Told::Pierces));
    // Six pieces of set 23 leave small fires at the steps, five do not; told in the set list
    // (#6312).
    assert!(stats(&wearing(23, 6), Difficulty::Bronze, false).fiery_steps());
    assert!(!stats(&wearing(23, 5), Difficulty::Bronze, false).fiery_steps());
    assert!(told(23, &wearing(23, 6), Difficulty::Bronze, false).contains(&Told::FierySteps));
    assert!(!told(23, &wearing(23, 5), Difficulty::Bronze, false).contains(&Told::FierySteps));
    // Set 41's swooping flyers' terror at 4: ⌊20·D⌋ faces of 101, told as their share (M16,
    // #3597).
    let faces = |n, d| stats(&wearing(41, n), d, false).terror_faces();
    assert_eq!(faces(4, Difficulty::Bronze), 20);
    assert_eq!(faces(4, Difficulty::Silver), 26);
    assert_eq!(faces(3, Difficulty::Bronze), 0);
    assert!(
        told(41, &wearing(41, 4), Difficulty::Bronze, false).contains(&Told::Terror(20.0 / 101.0))
    );
    assert!(
        told(41, &wearing(41, 4), Difficulty::Silver, false).contains(&Told::Terror(26.0 / 101.0))
    );
    assert!(
        !told(41, &wearing(41, 3), Difficulty::Bronze, false)
            .iter()
            .any(|line| matches!(line, Told::Terror(_)))
    );
    // The magic defence: set 41 at 5 adds 15·D, set 44 at 3 10·D, each that holds.
    assert!(close(
        stats(&wearing(41, 5), Difficulty::Gold, false).magic_defence(2.0),
        2.0 + 15.0 * 1.67
    ));
    assert!(close(
        stats(&wearing(44, 3), Difficulty::Bronze, false).magic_defence(0.0),
        10.0
    ));
    assert!(close(
        stats(&wearing(41, 4), Difficulty::Bronze, false).magic_defence(2.0),
        2.0
    ));
    // Six pieces of set 28 raise the creatures' levels by the difficulty's factor truncated.
    assert_eq!(
        stats(&wearing(28, 6), Difficulty::Gold, false).played_part(),
        1
    );
    assert_eq!(
        stats(&wearing(28, 6), Difficulty::Niobium, false).played_part(),
        2
    );
    assert_eq!(
        stats(&wearing(28, 5), Difficulty::Niobium, false).played_part(),
        0
    );
    // Five pieces of set 22 tell their potions' per cent.
    assert!(matches!(
        told(22, &wearing(22, 5), Difficulty::Bronze, false)[..],
        [.., Told::Potions(per_cent)] if close(per_cent, 10.0)
    ));
    // Seven pieces of set 26 let the Dark Elf go unseen, six do not.
    assert!(stats(&wearing(26, 7), Difficulty::Bronze, false).unseen());
    assert!(!stats(&wearing(26, 6), Difficulty::Bronze, false).unseen());
    assert_eq!(
        told(26, &wearing(26, 7), Difficulty::Bronze, false).last(),
        Some(&Told::Unseen)
    );
    // Set 61 at 4 adds 0.15·D to the killer's exorcism, set 54 at 7 0.3·D after it.
    let both = Worn::of(
        (0..4)
            .map(|i| (7500 + i, 61))
            .chain((0..7).map(|i| (7600 + i, 54))),
    );
    assert!(close(
        stats(&both, Difficulty::Platinum, false).exorcist(10.0),
        10.9
    ));
    assert!(close(
        stats(&wearing(61, 3), Difficulty::Platinum, false).exorcist(10.0),
        10.0
    ));
    // Set 16 at 6 adds 30·D to the struck hero's 866, its line held at the difficulty's most;
    // set 30 at 5 adds 10·D to the 856 of a hit.
    let gold = wearing(16, 6);
    assert!(close(
        stats(&gold, Difficulty::Gold, false).gold_for_health(5.0),
        55.1
    ));
    assert!(close(
        stats(&wearing(16, 5), Difficulty::Gold, false).gold_for_health(5.0),
        5.0
    ));
    assert!(matches!(
        told(16, &gold, Difficulty::Gold, false).last(),
        Some(&Told::GoldForHealth(chance)) if close(chance, 50.1)
    ));
    assert!(close(
        stats(&wearing(30, 5), Difficulty::Silver, false).gold_pile(2.0),
        15.4
    ));
    assert!(matches!(
        told(30, &wearing(30, 5), Difficulty::Silver, false).last(),
        Some(&Told::GoldPile(chance)) if close(chance, 13.4)
    ));
    // Two pieces of set 19 add 3·D to the effect 842: 3 on bronze, 7.02 on niobium; one none.
    assert!(close(
        stats(&wearing(19, 2), Difficulty::Bronze, false).painkiller(10.0),
        13.0
    ));
    assert!(close(
        stats(&wearing(19, 2), Difficulty::Niobium, false).painkiller(0.0),
        7.02
    ));
    assert!(close(
        stats(&wearing(19, 1), Difficulty::Niobium, false).painkiller(0.0),
        0.0
    ));
    assert!(matches!(
        told(19, &wearing(19, 2), Difficulty::Silver, false).last(),
        Some(&Told::Painkiller(value)) if close(value, 4.02)
    ));
}

#[test]
fn the_pieces_in_sockets_count_and_fill_their_sets_sockets() {
    // Two pieces of set 60 worn and three more in their sockets: five distinct pieces, the
    // sockets 0 and 1 of the first and 1 and 2 of the second together filling it (#2813).
    let worn = Worn::of_items([
        ((7000, 60), vec![(7002, 60), (7003, 60)]),
        ((7001, 60), vec![(5000, 0), (7004, 60), (7002, 60)]),
    ]);
    assert_eq!(worn.count(60), 5);
    assert!(worn.wears(7004));
    assert!(stats(&worn, Difficulty::Bronze, false).binds());
    // Another set's piece in the socket 2, or set 60's pieces in another set's piece: unfilled.
    let short = Worn::of_items([
        ((7000, 60), vec![(7002, 60), (7003, 60), (7100, 61)]),
        ((7101, 61), vec![(7004, 60), (7005, 60), (7006, 60)]),
    ]);
    assert_eq!(short.count(60), 6);
    assert!(!stats(&short, Difficulty::Bronze, false).binds());
    // An item of no set fills no set's sockets.
    let none = Worn::of_items([
        ((5000, 0), vec![(7002, 60), (7003, 60), (7004, 60)]),
        ((7001, 60), Vec::new()),
    ]);
    assert_eq!(none.count(60), 4);
    assert!(!stats(&none, Difficulty::Bronze, false).binds());
    // A fourth socket's piece counts toward the piece count, and sets bit 3 so the mask
    // (`0xF`) fails sets 60–65's exact equality test with `FILLED` (7).
    let four = Worn::of_items([(
        (7000, 60),
        vec![(7002, 60), (7003, 60), (7004, 60), (7005, 60)],
    )]);
    assert_eq!(four.count(60), 5);
    assert!(!stats(&four, Difficulty::Bronze, false).binds());
}

#[test]
fn every_implemented_set_flag_is_told() {
    assert!(told(46, &wearing(46, 5), Difficulty::Bronze, false).contains(&Told::SendsAway));
    assert!(told(56, &wearing(56, 7), Difficulty::Bronze, false).contains(&Told::NoPoison));
    assert!(told(52, &wearing(52, 6), Difficulty::Bronze, false).contains(&Told::Uncaged(33)));
    assert!(told(55, &wearing(55, 8), Difficulty::Bronze, false).contains(&Told::Steady(66)));
    assert!(told(43, &wearing(43, 6), Difficulty::Bronze, false).contains(&Told::KeepsBoon));
    assert!(told(27, &wearing(27, 6), Difficulty::Bronze, false).contains(&Told::MarksForFire));
    assert!(told(31, &wearing(31, 5), Difficulty::Bronze, false).contains(&Told::MarksForFire));
    assert!(told(32, &wearing(32, 7), Difficulty::Bronze, false).contains(&Told::KeepsSpring));
    assert!(
        told(42, &wearing(42, 5), Difficulty::Silver, false)
            .iter()
            .any(|line| matches!(line, Told::Stun(v) if close(*v, 0.05 * 1.34)))
    );
    // Every non-dead flag in TABLE emits a Told line on Silver (dead 0x2000 TIERSCHRECK and
    // 0x200_0000 emitted via READERS::Exorcist excluded).
    const DEAD_OR_READER: [u32; 2] = [0x2000, 0x200_0000];
    for entry in TABLE {
        let is_flag = match entry.gives {
            Give::Flag(bit) | Give::FlagWhenFilled(bit) => !DEAD_OR_READER.contains(&bit),
            Give::CreatureFlag(_) => true,
            _ => false,
        };
        if !is_flag {
            continue;
        }
        let filled = matches!(entry.gives, Give::FlagWhenFilled(_));
        let before = wearing(entry.set, u32::from(entry.pieces - 1));
        let before = if filled {
            before.filled(entry.set)
        } else {
            before
        };
        let at = wearing(entry.set, u32::from(entry.pieces));
        let at = if filled { at.filled(entry.set) } else { at };
        let at_lines = told(entry.set, &at, Difficulty::Silver, false);
        let before_lines = told(entry.set, &before, Difficulty::Silver, false);
        let added = at_lines.len().saturating_sub(before_lines.len());
        assert!(
            added >= 1,
            "flag entry {entry:?} added no Told line at {} pieces",
            entry.pieces
        );
    }
    // Dead flag 0x2000 on set 40 at 4 still emits no line.
    assert_eq!(
        told(40, &wearing(40, 4), Difficulty::Silver, false),
        told(40, &wearing(40, 3), Difficulty::Silver, false)
    );
}

#[test]
fn set_42_raises_the_bites_by_day_and_every_art_by_night() {
    use crate::arts::ArtBonus;

    // Four pieces on gold: 5 (3 to 7 from bronze to niobium).
    let day = stats(&wearing(42, 4), Difficulty::Gold, false);
    assert!(
        !day.art_bonuses
            .iter()
            .any(|step| matches!(step, ArtBonus::All(_)))
    );
    assert!(
        (1030..=1037).all(|art| day.art_bonuses.contains(&ArtBonus::Single(art, 5))),
        "{:?}",
        day.art_bonuses
    );
    let night = stats(&wearing(42, 4), Difficulty::Gold, true);
    assert_eq!(night.art_bonuses, [ArtBonus::All(5)]);
    // The list tells what applies.
    assert!(
        told(42, &wearing(42, 4), Difficulty::Gold, true).contains(&Told::Bonus(Bonus::AllArts(5)))
    );
    // Two sets reaching `AllArts` (sets 19 at 5 and 42 at 4 by night on bronze) keep separate
    // steps in ascending set order instead of pre-summing across sets (`0x5711F0`).
    let both = Worn::of((1..=5).map(|i| (i, 19)).chain((6..=9).map(|i| (i, 42))));
    let combined = stats(&both, Difficulty::Bronze, true);
    assert_eq!(combined.art_bonuses, [ArtBonus::All(2), ArtBonus::All(3)]);
}

/// An item whose most damages are `most` and whose resistances are `resistance`.
fn item(most: [f32; KINDS], resistance: [f32; KINDS]) -> ItemValues {
    ItemValues {
        damage: most.map(|most| [most / 2.0, most]),
        resistance,
        ..ItemValues::default()
    }
}

#[test]
fn a_kind_dominates_past_its_count_of_items_strictly_above_the_others() {
    let physical = item([10.0, 2.0, 0.0, 0.0], [0.0; KINDS]);
    // Eight items of the physical, seven not.
    assert_eq!(dominance(&vec![physical; 8]), [true, false, false, false]);
    assert_eq!(dominance(&vec![physical; 7]), [false; KINDS]);
    // An item counts its damage and its resistances, each once: four such make eight.
    let both = item([10.0, 0.0, 0.0, 0.0], [5.0, 1.0, 1.0, 1.0]);
    assert_eq!(dominance(&vec![both; 4]), [true, false, false, false]);
    // The fire, the magic and the poison past five, six of each.
    let fire = item([0.0, 7.0, 3.0, 0.0], [0.0; KINDS]);
    let magic = item([0.0; KINDS], [0.0, 0.0, 9.0, 8.0]);
    let poison = item([0.0, 0.0, 0.0, 1.0], [0.0; KINDS]);
    let mut items = vec![fire; 6];
    items.extend([magic; 6]);
    items.extend([poison; 5]);
    assert_eq!(dominance(&items), [false, true, true, false]);
    items.push(poison);
    assert_eq!(dominance(&items), [false, true, true, true]);
    // A tie counts for none, nor does a kind of 0 above negative others; a kind below 0 does
    // above lower others, as the original compares the words signed (`0x57A1A7`).
    let tie = item([6.0, 6.0, 0.0, 0.0], [0.0, 0.0, 4.0, 4.0]);
    assert_eq!(dominance(&vec![tie; 12]), [false; KINDS]);
    let negative = item([0.0, -1.0, -1.0, -1.0], [-2.0, -5.0, -5.0, -5.0]);
    assert_eq!(dominance(&vec![negative; 8]), [true, false, false, false]);
    // A kind strictly above the others only once it is above each: the poison's 3 over 2, 1, 2.
    let last = item([2.0, 1.0, 2.0, 3.0], [0.0; KINDS]);
    assert_eq!(dominance(&vec![last; 6]), [false, false, false, true]);
}

#[test]
fn sets_27_and_31_mark_for_the_fires() {
    let worn = |set: u8, n: u32| stats(&wearing(set, n), Difficulty::Bronze, false);
    assert!(worn(27, 6).marks_for_fire() && !worn(27, 5).marks_for_fire());
    assert!(worn(31, 5).marks_for_fire() && !worn(31, 4).marks_for_fire());
    assert!(!Stats::default().marks_for_fire());
}

#[test]
fn set_43_keeps_the_gladiators_1015_at_his_level_of_it() {
    assert!(keeps_boon(2, KEEPS_BOON));
    assert!(!keeps_boon(3, KEEPS_BOON));
    assert!(!keeps_boon(2, !KEEPS_BOON));
    assert!(stats(&wearing(43, 6), Difficulty::Bronze, false).flags & KEEPS_BOON != 0);
    assert!(stats(&wearing(43, 5), Difficulty::Bronze, false).flags & KEEPS_BOON == 0);
    let record = WeaponArt {
        id: 1015,
        name: 0,
        description: 0,
        short_description: 0,
        icon: String::new(),
        sprites: [0; 3],
        value_3c: 0,
        regeneration: [0.0; 2],
        distance: 0,
        launch: 0,
        factor: [0.25, 0.5],
        value_58: [0.0; 2],
        value_60: [0; 2],
        value_68: [0; 2],
        classes: 2,
        flags: 0,
    };
    // Not learnt or of the level 0: the level 1's; above 100: the level 100's.
    assert_eq!(kept_boon(&record, None), 0.75);
    assert_eq!(kept_boon(&record, Some(0)), 0.75);
    assert_eq!(kept_boon(&record, Some(4)), 2.25);
    assert_eq!(kept_boon(&record, Some(100)), 50.25);
    assert_eq!(kept_boon(&record, Some(150)), 50.25);
}

#[test]
fn set_60_gives_its_wearers_own_cage_a_third_of_its_level() {
    let binds = Stats {
        flags: BINDS,
        ..Stats::default()
    };
    assert_eq!(binds.own_cage_level(12, 30), 10);
    assert_eq!(binds.own_cage_level(12, 32), 10);
    assert_eq!(binds.own_cage_level(12, 2), 1);
    assert_eq!(Stats::default().own_cage_level(12, 30), 12);
}

#[test]
fn set_56_refuses_every_poison_but_a_cure() {
    let poison = |whole, value| crate::fight::Poison {
        whole,
        value,
        seconds: 5.0,
        gathered: 0,
    };
    let worn = stats(&wearing(56, 7), Difficulty::Bronze, false);
    assert!(worn.refuses_poison(&poison(4, 0.4)));
    assert!(worn.refuses_poison(&poison(4, 0.0)));
    assert!(worn.refuses_poison(&poison(0, 0.4)));
    assert!(!worn.refuses_poison(&poison(0, 0.0)));
    let short = stats(&wearing(56, 6), Difficulty::Bronze, false);
    assert!(!short.refuses_poison(&poison(4, 0.4)));
    assert!(!Stats::default().refuses_poison(&poison(4, 0.4)));
}

#[test]
fn set_55_refuses_two_knocks_in_three_and_set_52_answers_the_holds() {
    let none = Stats::default();
    let steady = Stats {
        flags: STEADY,
        ..Stats::default()
    };
    let uncaged = Stats {
        flags: UNCAGED,
        ..Stats::default()
    };
    let refused: Vec<bool> = (0..6).map(|roll| steady.refuses_knock(roll)).collect();
    assert_eq!(refused, [false, true, true, false, true, true]);
    assert!(uncaged.turns_holds() && !steady.turns_holds() && !none.turns_holds());
    assert!(!(0..6).any(|roll| none.refuses_knock(roll) || uncaged.refuses_knock(roll)));
}

#[test]
fn sets_42_and_59_lengthen_the_forms_and_tell_it() {
    // Set 42 at 6 pieces: the night form 1.4·D times as long, its line telling the share more.
    let night = stats(&wearing(42, 6), Difficulty::Silver, false);
    assert!((night.night_form_times() - 1.876).abs() < 1e-5);
    assert_eq!(night.flight_times(), 1.0);
    assert_eq!(
        stats(&wearing(42, 5), Difficulty::Silver, false).night_form_times(),
        1.0
    );
    let told_night = told(42, &wearing(42, 6), Difficulty::Bronze, false);
    assert!(
        told_night
            .iter()
            .any(|line| matches!(line, Told::NightForm(x) if (x - 0.4).abs() < 1e-5))
    );
    // Set 59 at 6 pieces: 1094 `1 + 0.4·D` times as long.
    let flight = stats(&wearing(59, 6), Difficulty::Niobium, false);
    assert!((flight.flight_times() - 1.936).abs() < 1e-5);
    assert_eq!(flight.night_form_times(), 1.0);
    assert_eq!(
        stats(&wearing(59, 5), Difficulty::Niobium, false).flight_times(),
        1.0
    );
    let told_flight = told(59, &wearing(59, 6), Difficulty::Niobium, false);
    assert!(
        told_flight
            .iter()
            .any(|line| matches!(line, Told::Flight(x) if (x - 0.936).abs() < 1e-5))
    );
    assert_eq!(night_times(2.0), 2.8);
    assert_eq!(flight_times(2.0), 1.8);
}

#[test]
fn set_32_at_seven_keeps_the_mages_spring_and_no_other_types() {
    let flags = |n| stats(&wearing(32, n), Difficulty::Bronze, false).creature_flags;
    assert!(keeps_spring(3, flags(7)));
    assert!(!keeps_spring(3, flags(6)));
    assert!(!keeps_spring(1, flags(7)));
    assert!(keeps_spring(3, SPRING_FLAG | MARKS_FOR_FIRE));
    assert!(!keeps_spring(3, MARKS_FOR_FIRE));
}

#[test]
fn sets_40_43_62_and_64_set_the_health_the_experience_and_the_cut_flags() {
    // Set 40 at 6: the most health ×104/100 on every difficulty (`0x565B51`).
    let healthy = stats(&wearing(40, 6), Difficulty::Niobium, false);
    assert!(healthy.healthier());
    assert!(!stats(&wearing(40, 5), Difficulty::Niobium, false).healthier());
    assert!(told(40, &wearing(40, 6), Difficulty::Niobium, false).contains(&Told::Health(4)));
    // Set 51 at 6: lifts the pace/cast speed cap from 220 to 260, on every difficulty (#4567).
    for difficulty in [Difficulty::Bronze, Difficulty::Niobium] {
        assert!(
            told(51, &wearing(51, 6), difficulty, false).contains(&Told::FasterCap(
                crate::fight::SPEED_MOST,
                crate::fight::SPEED_MOST_FASTER,
            ))
        );
    }
    assert!(
        !told(51, &wearing(51, 5), Difficulty::Bronze, false)
            .iter()
            .any(|told| matches!(told, Told::FasterCap(..)))
    );
    // Sets 43 at 5 and 64 at 4: a kill's base times `0.06·D` more (`0x57DC05`).
    assert!(close(
        stats(&wearing(43, 5), Difficulty::Bronze, false).kill_share(),
        0.06
    ));
    assert!(close(
        stats(&wearing(64, 4), Difficulty::Niobium, false).kill_share(),
        0.1404
    ));
    assert_eq!(
        stats(&wearing(43, 4), Difficulty::Bronze, false).kill_share(),
        0.0
    );
    assert!(
        told(43, &wearing(43, 5), Difficulty::Bronze, false)
            .iter()
            .any(|line| matches!(line, Told::KillExperience(x) if close(*x, 0.06)))
    );
    // Set 62 at 4 with its sockets filled: the defender's physical resistance times
    // `max(0, 1 − 0.4·D)` (`0x56C825`), 0.6 on bronze, 0.064 on niobium.
    assert_eq!(
        stats(&wearing(62, 4), Difficulty::Bronze, false).physical_cut(),
        1.0
    );
    let filled = wearing(62, 4).filled(62);
    let cuts = |difficulty| stats(&filled, difficulty, false).physical_cut();
    assert!((cuts(Difficulty::Bronze) - 0.6).abs() < 1e-6);
    assert!((cuts(Difficulty::Niobium) - 0.064).abs() < 1e-6);
    assert!(
        told(62, &filled, Difficulty::Niobium, false)
            .iter()
            .any(|line| matches!(line, Told::CutsPhysical(x) if close(*x, 0.936)))
    );
    // Never below 0.
    assert_eq!(physical_cut(3.0), 0.0);
}

#[test]
fn set_40s_flag_raises_the_most_health_after_the_ranks_factor() {
    use crate::fight::{Holds, Rules, hero_health_held, most_health_held};
    let rules = Rules::default();
    let base = crate::fight::Base {
        id: 3,
        attributes: [16, 15, 20, 14, 30, 10],
        ..crate::fight::Base::default()
    };
    let plain = Holds::default();
    let healthy = Holds {
        sets: stats(&wearing(40, 6), Difficulty::Bronze, false),
        ..Holds::default()
    };
    let most = hero_health_held(&base, 10, &plain, &[], &rules);
    assert_eq!(
        hero_health_held(&base, 10, &healthy, &[], &rules),
        most * 104 / 100
    );
    // A boss's factor first, each taken whole; a creature of the heroes' class takes no level's
    // factor after them.
    let heroes = crate::minds::HEROES_CLASS;
    let boss = most_health_held(&base, (10, heroes), &plain, &[], 2.5, &rules);
    assert_eq!(boss, most * 5 / 2);
    assert_eq!(
        most_health_held(&base, (10, heroes), &healthy, &[], 2.5, &rules),
        boss * 104 / 100
    );
}

#[test]
fn set_62s_flag_cuts_the_physical_resistance_that_a_strike_meets() {
    use crate::fight::{Base, Blow, Holds, Rules, combat, sure_landed};
    let rules = Rules::default();
    let mut attacker = combat(&Base::default(), 1, Holds::default(), &[], &rules);
    attacker.damage = [[30.0; 2], [0.0; 2], [0.0; 2], [0.0; 2]];
    let mut defender = attacker;
    defender.resistance = [10.0, 0.0, 0.0, 0.0];
    defender.damping = [0; crate::fight::KINDS];
    let filled = wearing(62, 4).filled(62);
    let blow = Blow {
        physical_cut: stats(&filled, Difficulty::Bronze, false).physical_cut(),
        ..Blow::default()
    };
    let mut rng = crate::spawning::Rng::of(50, 39, 0);
    let landed = sure_landed(&attacker, &defender, blow, &mut rng);
    // 30 against 10 cut to 6: `30²/36`, 25 let through.
    assert!(close(landed.resistance[0], 6.0), "{landed:?}");
    assert!(close(landed.through[0], 25.0), "{landed:?}");
    let plain = sure_landed(&attacker, &defender, Blow::default(), &mut rng);
    assert!(close(plain.through[0], 22.5), "{plain:?}");
}

#[test]
fn a_blow_of_an_elements_flag_splits_its_number_from_10_by_the_first_bit_held() {
    // docs/re/sets.md, "The damage's two numbers".
    assert_eq!(split_number(0x2, 10), Some(([9, 1], 0)));
    // The two need not sum to the damage.
    assert_eq!(split_number(0x40, 15), Some(([13, 1], 1)));
    // The first bit in the handler's order colours it.
    assert_eq!(split_number(0x400 | 0x80, 123), Some(([110, 12], 2)));
    assert_eq!(split_number(0x100 | 0x200, 20), Some(([18, 2], 3)));
    assert_eq!(split_number(0x200, 20), Some(([18, 2], 4)));
    assert_eq!(split_number(0x400, 20), Some(([18, 2], 5)));
    // Below 10, or of no such bit, one number.
    assert_eq!(split_number(0x2, 9), None);
    assert_eq!(split_number(0x10 | 0x800, 100), None);
}

#[test]
fn set_61_makes_a_fireball_on_15_d_blows_of_100_at_a_third_of_the_struck_ones_level() {
    let filled = stats(&wearing(61, 4).filled(61), Difficulty::Bronze, false);
    assert!(filled.flags & FIREBALLS != 0);
    assert!(stats(&wearing(61, 4), Difficulty::Bronze, false).flags & FIREBALLS == 0);
    // `⌊15·D⌋` of 100: 15 on bronze, 35 on niobium, the set's line too.
    assert_eq!(filled.blows_chance(), 15);
    assert!(filled.fireball_on_blow(14) && !filled.fireball_on_blow(15));
    let unflagged = Stats {
        factor: 1.0,
        ..Stats::default()
    };
    assert!(!unflagged.fireball_on_blow(0));
    let niobium = stats(&wearing(61, 4).filled(61), Difficulty::Niobium, false);
    assert_eq!(niobium.blows_chance(), 35);
    assert!(
        told(61, &wearing(61, 4).filled(61), Difficulty::Bronze, false)
            .contains(&Told::Fireballs(15))
    );
    // At `max(1, ⌊ℓ/3⌋)` of the struck one's level `ℓ`.
    assert_eq!(blows_level(0), 1);
    assert_eq!(blows_level(5), 1);
    assert_eq!(blows_level(6), 2);
    assert_eq!(blows_level(31), 10);
}

#[test]
fn set_64_makes_its_bolts_on_15_d_blows_of_100_and_tells_their_line() {
    let filled = stats(&wearing(64, 4).filled(64), Difficulty::Bronze, false);
    assert!(filled.flags & BOLTS != 0);
    assert!(stats(&wearing(64, 4), Difficulty::Bronze, false).flags & BOLTS == 0);
    assert!(filled.bolts_on_blow(14) && !filled.bolts_on_blow(15));
    assert!(!filled.fireball_on_blow(0));
    let unflagged = Stats {
        factor: 1.0,
        ..Stats::default()
    };
    assert!(!unflagged.bolts_on_blow(0));
    let niobium = stats(&wearing(64, 4).filled(64), Difficulty::Niobium, false);
    assert!(niobium.bolts_on_blow(34) && !niobium.bolts_on_blow(35));
    // The filled sockets add the bolts' line, `⌊15·D⌋` per cent, as the fireballs' (#4898).
    let lines = told(64, &wearing(64, 4).filled(64), Difficulty::Bronze, false);
    let unfilled = told(64, &wearing(64, 4), Difficulty::Bronze, false);
    assert!(lines.contains(&Told::Bolts(15)) && !unfilled.contains(&Told::Bolts(15)));
    assert_eq!(lines.len(), unfilled.len() + 1);
    let niobium = told(64, &wearing(64, 4).filled(64), Difficulty::Niobium, false);
    assert!(niobium.contains(&Told::Bolts(35)));
}

#[test]
fn set_55_keeps_the_daemons_1097_but_its_effect_60_keyed_and_marked_as_its_own() {
    use crate::arts::DAEMON_FORM;
    assert!(stats(&wearing(55, 10), Difficulty::Bronze, false).keeps_form());
    assert!(told(55, &wearing(55, 10), Difficulty::Bronze, false).contains(&Told::KeptForm));
    assert!(!told(55, &wearing(55, 9), Difficulty::Bronze, false).contains(&Told::KeptForm));
    assert!(!stats(&wearing(55, 9), Difficulty::Bronze, false).keeps_form());
    let record = |id| WeaponArt {
        id,
        name: 0,
        description: 0,
        short_description: 0,
        icon: String::new(),
        sprites: [0; 3],
        value_3c: 0,
        regeneration: [0.0; 2],
        distance: 0,
        launch: 2,
        factor: [44.0, 1.0],
        value_58: [10.0, 20.0],
        value_60: [15, 5],
        value_68: [15, 5],
        classes: 0,
        flags: 0,
    };
    // Seen at `L` 4: the effects 3 and 1 of 0.35 keyed by `0x4321`, the effect 7 of 90 keyed by
    // 1097 and marked, for 1,000,000 s, and no effect 60.
    let kept: Vec<(u32, u32, f32, u16, f32)> = kept_form(&record(KEPT_FORM), 4)
        .into_iter()
        .map(|(e, seconds)| (e.id, e.art, e.value, e.level, seconds))
        .collect();
    assert_eq!(
        kept,
        [
            (3, DAEMON_FORM, 0.35, 0, KEPT_FORM_HELD),
            (1, DAEMON_FORM, 0.35, 0, KEPT_FORM_HELD),
            (7, 1097, 90.0, KEPT_FORM_MARK, KEPT_FORM_HELD),
        ]
    );
    assert!(kept_form(&record(1098), 4).is_empty());
    let marked = |art, level| crate::fight::Effect {
        art,
        level,
        ..crate::fight::Effect::new(7, 90.0)
    };
    assert!(kept_form_mark(&marked(1097, KEPT_FORM_MARK)));
    assert!(!kept_form_mark(&marked(1097, 0)));
    assert!(!kept_form_mark(&marked(1098, KEPT_FORM_MARK)));
}

#[test]
fn set_46_sends_away_a_common_creature_of_no_big_type() {
    use crate::fight::Rank;
    assert!(sends_away(false, Rank::Common));
    assert!(sends_away(false, Rank::Levelled));
    assert!(!sends_away(true, Rank::Common));
    assert!(!sends_away(false, Rank::Boss));
    assert!(!sends_away(false, Rank::Champion));
}

#[test]
fn told_scales_reader_bonuses_by_difficulty_factor() {
    let d = factor(Difficulty::Silver);
    assert!(told(3, &wearing(3, 8), Difficulty::Silver, false).contains(&Told::Luck(0.2 * d)));
    assert!(told(1, &wearing(1, 6), Difficulty::Silver, false).contains(&Told::Exorcism(0.3 * d)));
    assert!(
        told(28, &wearing(28, 4), Difficulty::Silver, false)
            .contains(&Told::RangedDefence(0.5 * d))
    );
    assert!(told(4, &wearing(4, 4), Difficulty::Silver, false).contains(&Told::Critical(5.0 * d)));
    assert!(told(26, &wearing(26, 6), Difficulty::Silver, false).contains(&Told::Wounds(0.1 * d)));
    assert!(
        told(61, &wearing(61, 4), Difficulty::Silver, false).contains(&Told::Exorcist(0.15 * d))
    );
}

#[test]
fn told_deduplicates_non_stacking_stun_open_wounds_experienced_and_sight() {
    let worn_of = |sets: &[(u8, u8)]| {
        Worn::of(sets.iter().flat_map(|&(set, count)| {
            (0..count).map(move |i| (u32::from(set) * 100 + u32::from(i), set))
        }))
    };
    let has_stun = |s: &[Told]| s.iter().any(|t| matches!(t, Told::Stun(_)));
    let has_wounds = |s: &[Told]| s.iter().any(|t| matches!(t, Told::OpenWounds(_)));
    let has_exp = |s: &[Told]| s.iter().any(|t| matches!(t, Told::KillExperience(_)));
    let has_sight = |s: &[Told]| s.iter().any(|t| matches!(t, Told::Sight(_)));

    // Set 64 (3 pieces) supersedes Set 42 (5), Set 49 (4), and Set 50 (6) for STUNS.
    for other in [(42, 5), (49, 4), (50, 6)] {
        let both = worn_of(&[(64, 3), other]);
        assert!(has_stun(&told(64, &both, Difficulty::Bronze, false)));
        assert!(!has_stun(&told(other.0, &both, Difficulty::Bronze, false)));
    }
    // Set 49 (4 pieces) supersedes Set 50 (6) and Set 42 (5); Set 50 (6) supersedes Set 42 (5).
    let s49_50 = worn_of(&[(49, 4), (50, 6)]);
    assert!(has_stun(&told(49, &s49_50, Difficulty::Bronze, false)));
    assert!(!has_stun(&told(50, &s49_50, Difficulty::Bronze, false)));
    let s50_42 = worn_of(&[(50, 6), (42, 5)]);
    assert!(has_stun(&told(50, &s50_42, Difficulty::Bronze, false)));
    assert!(!has_stun(&told(42, &s50_42, Difficulty::Bronze, false)));
    // Set 42 (5 pieces) alone still emits Stun; below threshold (4) does not.
    assert!(has_stun(&told(
        42,
        &worn_of(&[(42, 5)]),
        Difficulty::Bronze,
        false
    )));
    assert!(!has_stun(&told(
        42,
        &worn_of(&[(42, 4)]),
        Difficulty::Bronze,
        false
    )));
    // Set 64 at 2 pieces does not supersede Set 49 at 4 pieces.
    let s64_2_49 = worn_of(&[(64, 2), (49, 4)]);
    assert!(has_stun(&told(49, &s64_2_49, Difficulty::Bronze, false)));
    assert!(!has_stun(&told(64, &s64_2_49, Difficulty::Bronze, false)));
    // Set 50 at 5 pieces (below its TABLE threshold 6) does not supersede Set 42 at 5.
    let s50_5_42 = worn_of(&[(50, 5), (42, 5)]);
    assert!(has_stun(&told(42, &s50_5_42, Difficulty::Bronze, false)));

    // OpenWounds: Set 31 (5) + Set 60 (3) share block 10.0 -> emitted only on Set 31.
    let ow = worn_of(&[(31, 5), (60, 3)]);
    assert!(has_wounds(&told(31, &ow, Difficulty::Bronze, false)));
    assert!(!has_wounds(&told(60, &ow, Difficulty::Bronze, false)));
    // Set 60 (3) alone emits OpenWounds; Set 40 (2) + Set 60 (3) are distinct blocks so both emit.
    assert!(has_wounds(&told(
        60,
        &worn_of(&[(60, 3)]),
        Difficulty::Bronze,
        false
    )));
    let ow_diff = worn_of(&[(40, 2), (60, 3)]);
    assert!(has_wounds(&told(40, &ow_diff, Difficulty::Bronze, false)));
    assert!(has_wounds(&told(60, &ow_diff, Difficulty::Bronze, false)));

    // EXPERIENCED: Set 43 (5) + Set 64 (4) share the same flag bit -> emitted only on Set 43;
    // a lower-numbered set with reached bonuses but no EXPERIENCED (Set 2 at 3) does not
    // supersede Set 64.
    let exp = worn_of(&[(43, 5), (64, 4)]);
    assert!(has_exp(&told(43, &exp, Difficulty::Bronze, false)));
    assert!(!has_exp(&told(64, &exp, Difficulty::Bronze, false)));
    assert!(has_exp(&told(
        64,
        &worn_of(&[(2, 3), (64, 4)]),
        Difficulty::Bronze,
        false
    )));

    // Sight group 1: Set 52 (4) + Set 57 (6) share group 1 -> emitted only on Set 52; group 0
    // (Set 29 at 3) is independent and still emits.
    let sights = worn_of(&[(29, 3), (52, 4), (57, 6)]);
    assert!(has_sight(&told(29, &sights, Difficulty::Bronze, false)));
    assert!(has_sight(&told(52, &sights, Difficulty::Bronze, false)));
    assert!(!has_sight(&told(57, &sights, Difficulty::Bronze, false)));
}

#[test]
fn filled_socket_requirement_and_is_filled_cover_sets_60_to_65() {
    for set in 60..=65 {
        assert_eq!(filled_socket_requirement(set), Some((4, 3)), "set {set}");
    }
    for set in [0, 1, 23, 59, 66] {
        assert_eq!(filled_socket_requirement(set), None, "set {set}");
    }
    let unfilled = Worn::of([(7688, 60)]);
    assert!(!unfilled.is_filled(60));
    let filled = unfilled.filled(60);
    assert!(filled.is_filled(60));
    assert!(!filled.is_filled(61));
}
