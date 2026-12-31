use super::*;

#[test]
fn a_map_icon_is_a_name_of_four_numbers_and_a_text_else_a_place_of_three() {
    assert_eq!(
        map_icon(Some("NAME"), &[100, 200, 5, -10]),
        Some(MapIcon::Name("NAME", [100, 200, 5, -10]))
    );
    let place = |kind| {
        Some(MapIcon::Place(MapPlace {
            cell: (100, 200),
            kind,
        }))
    };
    assert_eq!(map_icon(None, &[100, 200, 2]), place(2));
    // A text of three numbers is a place too; the third's low byte its kind.
    assert_eq!(map_icon(Some("NAME"), &[100, 200, 0x101]), place(1));
    // Four numbers and no text, a cell below 0 or no third: nothing.
    assert_eq!(map_icon(None, &[100, 200, 2, 3]), None);
    assert_eq!(map_icon(None, &[-1, 200, 2]), None);
    assert_eq!(map_icon(None, &[100, -1, 2]), None);
    assert_eq!(map_icon(Some("NAME"), &[100, 200]), None);
    // The cell's 0 is a cell.
    assert_eq!(
        map_icon(None, &[0, 0, 1]),
        Some(MapIcon::Place(MapPlace {
            cell: (0, 0),
            kind: 1
        }))
    );
}

#[test]
fn a_places_third_number_spreads_its_cells_and_its_fourth_is_the_level() {
    use crate::spawning::Script;
    let mut positions = Positions::default();
    positions.define("posSoldatenDMG", &[1321, 2254, 6]);
    positions.define("posOrkChampion", &[2872, 3181, 0, 1]);
    positions.define("below", &[5, 6, 2, -1]);
    let soldiers = positions.place("POSSOLDATENDMG").unwrap();
    assert_eq!(
        soldiers,
        Place {
            cell: (1321, 2254),
            radius: 6,
            level: 0
        }
    );
    assert_eq!(positions.place("posorkchampion").unwrap().level, 1);
    assert_eq!(positions.place("below").unwrap().level, 0);
    // x first, then y, each `rand() % 13` less 6; the first free cell is kept.
    let mut dice = Script::new(vec![5, 13, 0, 12]);
    assert_eq!(soldiers.drawn(&mut dice, |_| true), (1320, 2248));
    assert_eq!(dice.taken(), 2);
    let mut dice = Script::new(vec![5, 13, 0, 12]);
    assert_eq!(
        soldiers.drawn(&mut dice, |cell| cell != (1320, 2248)),
        (1315, 2260)
    );
    assert_eq!(dice.taken(), 4);
    // None free in ten tries: the tenth.
    let mut dice = Script::new((0..20).collect());
    assert_eq!(
        soldiers.drawn(&mut dice, |_| false),
        (1321 - 6 + 5, 2254 - 6 + 6)
    );
    assert_eq!(dice.taken(), 20);
    // No radius: the cell itself, nothing drawn.
    let mut dice = Script::new(vec![1, 2]);
    let champion = positions.place("posOrkChampion").unwrap();
    assert_eq!(champion.drawn(&mut dice, |_| false), (2872, 3181));
    assert_eq!(dice.taken(), 0);
}

#[test]
fn a_map_icon_of_a_text_keeps_its_key_cell_and_arc_bytes() {
    let mut names = MapNames::default();
    names.add("res:CITY_A", [3376, 2670, 73, 43]);
    names.add("res:CITY_A", [3120, 2774, -71, 8]);
    names.add("CITY_B", [1, 2, 300, -300]);
    assert_eq!(
        names.0[0],
        MapName {
            text: "CITY_A".into(),
            cell: (3376, 2670),
            curvature: 73,
            angle: 43,
        }
    );
    // Repeats kept; the bytes signed.
    assert_eq!(names.0[1].curvature, -71);
    assert_eq!((names.0[2].curvature, names.0[2].angle), (44, -44));
}

#[test]
fn the_quest_items_list_refuses_a_type_twice_and_all_after_the_key_0() {
    let mut items = QuestItems::default();
    assert!(items.add(1741, "Res:17640"));
    assert!(items.holds("res:17640") && !items.holds("res:17630"));
    // A second item of a type held already is refused (quest 154's).
    assert!(!items.add(1741, "res:17630"));
    assert!(!items.holds("res:17630"));
    // An entry of the key 0 refuses every later one, and answers no name but its own (the
    // repair of #3147).
    assert!(items.add(4609, ""));
    assert!(!items.add(6029, "res:6029"));
    assert!(!items.holds("res:17630"));
    assert!(items.holds(""));
}

/// A runtime that records the functions it ran and answers `through` for each.
fn runtime(ran: &mut Vec<String>, through: bool) -> impl FnMut(&str) -> bool + '_ {
    move |name| {
        ran.push(name.to_owned());
        through
    }
}

#[test]
fn the_logs_entries_keep_the_order_the_quests_entered_it() {
    let mut quests = Quests::default();
    let mut ran = Vec::new();
    for quest in [150, 1, 2] {
        quests.set_up(quest, &mut runtime(&mut ran, true));
        assert!(quests.trigger(quest, &mut runtime(&mut ran, true)));
    }
    assert_eq!(
        [150, 1, 2, 3].map(|quest| quests.entry(quest)),
        [Some(0), Some(1), Some(2), None]
    );
    // Every quest set up, by its number, with its flags.
    let entered = SET_UP | ENTERED;
    assert_eq!(
        quests.all_flags().collect::<Vec<_>>(),
        [(1, entered), (2, entered), (150, entered)]
    );
    // The newest main quest's marker with its quest, once it has a compass.
    assert_eq!(quests.marked(Marker::Main), None);
    let compass = Compass {
        target: Target::Cell(3240, 2511),
        radius: 0,
    };
    quests.set_compass(Some(2), compass.clone());
    assert_eq!(quests.marked(Marker::Main), Some((2, &compass)));
}

/// The quest book's entries (#1560): `QuestBook`'s title and ten lines, `SetQuestInfo`'s
/// chapter, which a new entry takes from the newest main quest's, how an entry stands, and
/// the side quest tracked.
#[test]
fn the_logs_entries_take_their_titles_lines_and_chapters() {
    let mut quests = Quests::default();
    let mut ran = Vec::new();
    let enter = |quests: &mut Quests, quest: u32, ran: &mut Vec<String>| {
        quests.set_up(quest, &mut runtime(ran, true));
        quests.trigger(quest, &mut runtime(ran, true));
    };
    // Nothing for a quest out of the log.
    quests.write(1, 0, 11);
    enter(&mut quests, 1, &mut ran);
    assert_eq!(quests.book()[0].title, None);
    quests.write(1, 0, 11);
    quests.write(1, 10, 12);
    for text in 20..32 {
        quests.write(1, 1, text);
    }
    quests.write(1, -1, 40);
    quests.write(1, 1, 0);
    let entry = &quests.book()[0];
    assert_eq!(entry.title, Some(12));
    assert_eq!(entry.lines, (20..30).collect::<Vec<_>>());
    assert!(entry.main() && entry.new && entry.chapter == 0);
    // The chapter set, and taken by the next entry from the newest main quest.
    quests.set_chapter(1, 2);
    enter(&mut quests, 150, &mut ran);
    enter(&mut quests, 151, &mut ran);
    assert_eq!(
        quests
            .book()
            .iter()
            .map(|entry| entry.chapter)
            .collect::<Vec<_>>(),
        [2, 2, 2]
    );
    // The newest side quest tracked, another tracked by a click, not a main one or one
    // ended.
    assert_eq!(quests.tracked(), Some(151));
    assert!(quests.track(150) && quests.tracked() == Some(150));
    assert!(!quests.track(1));
    quests.exit(151, &mut runtime(&mut ran, true));
    quests.lose(1, &mut runtime(&mut ran, true));
    assert!(!quests.track(151));
    assert_eq!(
        quests
            .book()
            .iter()
            .map(|entry| entry.standing)
            .collect::<Vec<_>>(),
        [Standing::Lost, Standing::Entered, Standing::Won]
    );
    // An untrigger takes the entry out, the later ones moving up.
    quests.untrigger(1);
    assert_eq!(quests.entry(150), Some(0));
}

#[test]
fn a_quest_triggered_before_it_is_set_up_does_nothing() {
    let mut quests = Quests::default();
    let mut ran = Vec::new();
    assert!(!quests.trigger(1, &mut runtime(&mut ran, true)));
    assert!(ran.is_empty());
    assert_eq!(quests.flags(1), 0);
    assert!(!quests.in_log(1));
}

#[test]
fn a_quest_set_up_runs_its_set_up_and_its_trigger_but_does_not_enter() {
    let mut quests = Quests::default();
    let mut ran = Vec::new();
    quests.set_up(7, &mut runtime(&mut ran, true));
    assert_eq!(ran, ["QIS_OnSetUp7", "QIS_Trigger7"]);
    assert_eq!(quests.flags(7), SET_UP);
    // Set up once.
    quests.set_up(7, &mut runtime(&mut ran, true));
    assert_eq!(ran.len(), 2);
}

#[test]
fn a_quest_set_up_and_triggered_enters_once() {
    let mut quests = Quests::default();
    let mut ran = Vec::new();
    quests.set_up(1, &mut runtime(&mut ran, true));
    ran.clear();
    assert!(quests.trigger(1, &mut runtime(&mut ran, true)));
    assert_eq!(ran, ["QIS_Trigger1", "QIS_OnEnter1"]);
    assert!(quests.in_log(1));
    assert_eq!(quests.flags(1), SET_UP | ENTERED);
    // A second trigger runs the trigger alone.
    ran.clear();
    assert!(!quests.trigger(1, &mut runtime(&mut ran, true)));
    assert_eq!(ran, ["QIS_Trigger1"]);
}

#[test]
fn a_trigger_that_does_not_run_through_does_not_enter() {
    let mut quests = Quests::default();
    let mut ran = Vec::new();
    quests.set_up(3, &mut runtime(&mut ran, true));
    ran.clear();
    assert!(!quests.trigger(3, &mut runtime(&mut ran, false)));
    assert_eq!(ran, ["QIS_Trigger3"]);
    assert_eq!(quests.flags(3) & ENTERED, 0);
}

#[test]
fn an_exit_after_a_loss_does_nothing_and_an_untrigger_takes_the_log_entry() {
    let mut quests = Quests::default();
    let mut ran = Vec::new();
    // Neither before the quest is entered.
    quests.set_up(2, &mut runtime(&mut ran, true));
    assert!(!quests.lose(2, &mut runtime(&mut ran, true)));
    quests.trigger(2, &mut runtime(&mut ran, true));
    ran.clear();
    assert!(quests.lose(2, &mut runtime(&mut ran, true)));
    assert_eq!(ran, ["QIS_OnLose2"]);
    assert!(!quests.exit(2, &mut runtime(&mut ran, true)));
    assert_eq!(ran.len(), 1);
    assert_eq!(quests.flags(2), SET_UP | ENTERED | FINISHED);
    quests.untrigger(2);
    assert!(!quests.in_log(2));
    assert_eq!(quests.flags(2), SET_UP | FINISHED);
}

/// The compasses (#1462): set on a quest in the log, or waiting for the next quest entered;
/// the needle the newest main quest's, the inner pin the newest side quest's but 9000 to
/// 9499's; a new marker for a main quest, or the newest side quest, whose compass changed.
#[test]
fn the_markers_show_the_newest_quests_compasses() {
    let mut quests = Quests::default();
    let mut ran = Vec::new();
    let enter = |quests: &mut Quests, quest: u32, ran: &mut Vec<String>| {
        quests.set_up(quest, &mut runtime(ran, true));
        quests.trigger(quest, &mut runtime(ran, true));
    };
    let cell = |x, y| Compass {
        target: Target::Cell(x, y),
        radius: COMPASS_RADIUS,
    };
    // A compass for a quest not in the log waits for the next one entered.
    quests.set_compass(Some(1), cell(10, 20));
    assert_eq!(quests.marker(Marker::Main), None);
    enter(&mut quests, 1, &mut ran);
    assert_eq!(quests.marker(Marker::Main), Some(&cell(10, 20)));
    assert!(quests.take_fresh());
    assert!(!quests.take_fresh());
    // The same target again is no new marker; another is.
    quests.set_compass(Some(1), cell(10, 20));
    assert!(!quests.take_fresh());
    quests.set_compass(Some(1), cell(11, 20));
    assert!(quests.take_fresh());
    // A side quest's compass is the pin's, and a new marker as it is the newest.
    enter(&mut quests, 120, &mut ran);
    quests.set_compass(Some(120), cell(5, 5));
    assert_eq!(quests.marker(Marker::Side), Some(&cell(5, 5)));
    assert!(quests.take_fresh());
    // An older side quest's changes no marker.
    enter(&mut quests, 130, &mut ran);
    quests.set_compass(Some(120), cell(6, 6));
    assert!(!quests.take_fresh());
    assert_eq!(quests.marker(Marker::Side), None);
    // 9000 to 9499 show no pin, and a finished quest no marker; the book neither tracks
    // such a quest nor names it tracked (#1745).
    enter(&mut quests, 9001, &mut ran);
    quests.set_compass(Some(9001), cell(7, 7));
    assert_eq!(quests.marker(Marker::Side), None);
    assert_eq!(quests.tracked(), None);
    assert!(!quests.track(9001));
    assert!(!pinned(9499) && pinned(9500) && pinned(8999));
    quests.exit(1, &mut runtime(&mut ran, true));
    assert_eq!(quests.marker(Marker::Main), None);
    // A compass that waited is gone with the next entry that enters nothing.
    quests.set_compass(None, cell(8, 8));
    quests.trigger(1, &mut runtime(&mut ran, true));
    enter(&mut quests, 2, &mut ran);
    assert_eq!(quests.marker(Marker::Main), None);
}

#[test]
fn an_exit_runs_its_section_before_it_finishes_the_quest() {
    let mut quests = Quests::default();
    let mut ran = Vec::new();
    quests.set_up(4, &mut runtime(&mut ran, true));
    quests.trigger(4, &mut runtime(&mut ran, true));
    assert_eq!(quests.step(Transition::Exit, 4, &[]), Some(Section::OnExit));
    // Not yet finished while the section runs.
    assert_eq!(quests.flags(4) & FINISHED, 0);
    assert_eq!(quests.step(Transition::Exit, 4, &[false]), None);
    assert_eq!(quests.flags(4) & FINISHED, FINISHED);
    assert_eq!(quests.step(Transition::Lose, 4, &[]), None);
}

#[test]
fn exit_and_lose_clear_tracked_side_quest_but_leave_main_quest_slot() {
    let mut quests = Quests::default();
    let mut ran = Vec::new();
    let enter = |quests: &mut Quests, quest: u32, ran: &mut Vec<String>| {
        quests.set_up(quest, &mut runtime(ran, true));
        quests.trigger(quest, &mut runtime(ran, true));
    };
    let cell = |x, y| Compass {
        target: Target::Cell(x, y),
        radius: COMPASS_RADIUS,
    };

    // Main quest 1 and tracked side quest 150 entered.
    enter(&mut quests, 1, &mut ran);
    enter(&mut quests, 150, &mut ran);
    assert_eq!(quests.tracked(), Some(150));
    let _ = quests.take_fresh();

    // Exiting tracked side quest 150 clears newest[1] and prevents spurious sonar on set_compass.
    assert!(quests.exit(150, &mut runtime(&mut ran, true)));
    assert_eq!(quests.tracked(), None);
    assert_eq!(quests.newest[1], None);
    quests.set_compass(Some(150), cell(10, 10));
    assert!(!quests.take_fresh());

    // Exiting an untracked older side quest 151 keeps tracked 152 intact.
    enter(&mut quests, 151, &mut ran);
    enter(&mut quests, 152, &mut ran);
    assert_eq!(quests.tracked(), Some(152));
    assert!(quests.exit(151, &mut runtime(&mut ran, true)));
    assert_eq!(quests.tracked(), Some(152));

    // Losing tracked side quest 152 clears newest[1] and suppresses sonar on set_compass.
    let _ = quests.take_fresh();
    assert!(quests.lose(152, &mut runtime(&mut ran, true)));
    assert_eq!(quests.tracked(), None);
    assert_eq!(quests.newest[1], None);
    quests.set_compass(Some(152), cell(12, 12));
    assert!(!quests.take_fresh());

    // Exiting unpinned side quest 9000 also clears newest[1].
    enter(&mut quests, 9000, &mut ran);
    assert_eq!(quests.newest[1], Some(9000));
    assert!(quests.exit(9000, &mut runtime(&mut ran, true)));
    assert_eq!(quests.newest[1], None);

    // Exiting main quest 1 leaves newest[0] intact (`0x46CBE0` never clears `+0x3A4`).
    assert!(quests.exit(1, &mut runtime(&mut ran, true)));
    assert_eq!(quests.newest[0], Some(1));
}

#[test]
fn variables_are_set_by_name_kept_to_31_bytes() {
    let mut variables = Variables::default();
    assert_eq!((variables.get("gold"), variables.value("gold")), (None, 0));
    variables.set("gold", 5);
    variables.set("gold", 7);
    // One variable whatever the case of its name: the start's `Regionchange` and the
    // quests' `RegionChange`.
    variables.set("Regionchange", 0);
    variables.set("RegionChange", 128);
    assert_eq!(variables.get("REGIONCHANGE"), Some(128));
    assert_eq!(variables.value("gold"), 7);
    let long = "a".repeat(40);
    variables.set(&long, 1);
    assert_eq!(variables.get(&"a".repeat(31)), Some(1));
    assert_eq!(variables.get(&"a".repeat(35)), Some(1));
}

#[test]
fn a_replace_spawns_word_ors_its_tags_bits() {
    assert_eq!(spawn_word([0x46]), 0x4000);
    assert_eq!(spawn_word([0x08, 0x12]), 0x1);
    assert_eq!(spawn_word([0x0E, 0x46, 0x12]), 0x4001);
    assert_eq!(spawn_word([0x13, 0x2B, 0x2E, 0x30]), 0x3A);
    assert_eq!(spawn_word([0x2F, 0x31, 0x32]), 0xC0);
    assert_eq!(spawn_word([0x42, 0x43, 0x44, 0x45]), 0x3C00);
    assert_eq!(spawn_word([0x4C, 0x50]), 0x1_8000);
    assert_eq!(spawn_word([0x85, 0x74]), 0xA00_0000);
    assert_eq!(spawn_word([]), 0);
    // Every tag of the list takes a bit, including `0x74` (#6007).
    assert!(SPAWN_WORD_TAGS.iter().all(|&tag| spawn_word([tag]) != 0));
    assert!(SPAWN_WORD_TAGS.contains(&0x74));
    assert_ne!(spawn_word(SPAWN_WORD_TAGS) & 0x800_0000, 0);
    assert_eq!(spawn_word([0x74]), 0x800_0000);
}

#[test]
fn a_replace_spawn_swaps_the_types_of_its_areas_fills() {
    use crate::spawning::Entry;
    let line = |creature, hostile| Entry {
        creature,
        weight: 100,
        hostile,
    };
    let fill = Fill {
        per_area: (1, 2, 100),
        entries: vec![line(279, false), line(35, false)],
        hostile: false,
        word: 0,
    };
    let mut replacements = Replacements::default();
    // `Init58`'s: the soldier 279 becomes the skeleton warrior 32, hostile, in area 1.
    replacements.add(Replacement {
        area: 1,
        pairs: vec![(279, 32)],
        hostile: true,
        word: 0x4000,
    });
    let changed = replacements.fill(1, &fill);
    assert_eq!(changed.entries, [line(32, true), line(35, true)]);
    // Its guards' mode to the run's creatures (#3073).
    assert_eq!(changed.word, 0x4000);
    // Another area's fill, and a fill of none of its types, stay.
    assert_eq!(replacements.fill(2, &fill), fill);
    let other = Fill {
        per_area: (1, 2, 100),
        entries: vec![line(35, false)],
        hostile: false,
        word: 0,
    };
    assert_eq!(replacements.fill(1, &other), other);
    // A later entry swaps back; the same types again take the first's place and append.
    replacements.add(Replacement {
        area: 1,
        pairs: vec![(32, 279)],
        hostile: false,
        word: 0,
    });
    assert_eq!(
        replacements.fill(1, &fill).entries,
        [line(279, false), line(35, false)]
    );
    replacements.add(Replacement {
        area: 1,
        pairs: vec![(279, 33)],
        word: 0,
        hostile: true,
    });
    assert_eq!(replacements.0.len(), 3);
    assert_eq!(replacements.0[0].pairs, [(279, 33)]);
}

#[test]
fn a_region_change_replaces_its_areas_list_within_a_function_and_adds_after_a_call() {
    let mut lists = AreaTypes::default();
    assert!(lists.is_empty());
    // `GoodToBad`'s two records of area 5, in one function: the second replaces the first.
    let hostile = region_change_word([0x08, 0x12]);
    assert_eq!(hostile, 0x1);
    lists.add(5, &[279, 276, 297, 296], hostile, false);
    lists.add(5, &[1211, 1209, 1210, 1209], 0, false);
    assert_eq!(lists.turn(5, 279), None);
    assert_eq!(
        lists.turn(5, 1210),
        Some(Turn {
            from: 1210,
            to: 1209,
            flags: 0
        })
    );
    // `WillbursTot45`'s, after its `call("GoodToBad")`, adds to it; an odd last type is left.
    lists.add(5, &[281, 274, 297, 296, 1208], 0, true);
    assert_eq!(lists.turn(5, 297).map(|turn| turn.to), Some(296));
    assert_eq!(lists.turn(5, 1208), None);
    assert_eq!(lists.turn(4, 297), None);
    // The first pair of a type counts, in every area that holds one.
    lists.add(4, &[297, 296, 297, 279], hostile, false);
    assert_eq!(lists.turn(4, 297).map(|turn| turn.to), Some(296));
    let areas: Vec<u8> = lists.turns(297).map(|(area, _)| area).collect();
    assert_eq!(areas, [4, 5]);
    // An area above 49 keeps nothing.
    lists.add(50, &[1, 2], 0, false);
    assert_eq!(lists.turn(50, 1), None);
}

#[test]
fn a_region_change_turns_a_creature_its_items_its_word_and_its_side() {
    use opensacred_data::netscript::{Operand, Value};
    let op = |tag, value| Operand { tag, value };
    let marker = |tag| op(tag, Value::Marker);
    // `GoodToBad`'s record of area 4: hostile, mode 1; `BadToGood`'s, peaceful.
    let good_to_bad = AreaChange::of(&[
        op(0x02, Value::I32(279)),
        op(0x02, Value::I32(276)),
        op(0x02, Value::I32(1211)),
        op(0x02, Value::I32(1209)),
        marker(0x08),
        marker(0x12),
        op(0x69, Value::Str("4".into())),
    ])
    .expect("an area of the 50");
    assert_eq!(good_to_bad.area, 4);
    assert_eq!(good_to_bad.word, 0x1);
    assert_eq!(good_to_bad.hostile, Some(true));
    assert_eq!(good_to_bad.creature(279), Some((276, 1)));
    assert_eq!(good_to_bad.creature(286), None);
    assert_eq!(good_to_bad.item(1211, 1), 1209);
    assert_eq!(good_to_bad.item(1729, 1), 1729);
    // The word replaced but its `0x2000`; a record of no tags keeps it.
    assert_eq!(good_to_bad.word(0x4000 | 0x2000), 0x2001);
    let bare = AreaChange::of(&[op(0x02, Value::I32(1)), op(0x02, Value::I32(2))]).expect("area 0");
    assert_eq!((bare.area, bare.word, bare.hostile), (0, 0, None));
    assert_eq!(bare.word(0x4000), 0x4000);
    // A guard of side 7, a friend of the heroes, turns hostile as 14; another as 2.
    assert_eq!(good_to_bad.side(7, 276), 14);
    assert_eq!(good_to_bad.side(3, 276), 2);
    // A hostile record leaves a hostile one; a peaceful one turns it back, 7 in the guards'
    // mode.
    assert_eq!(good_to_bad.side(14, 276), 14);
    let bad_to_good = AreaChange {
        area: 4,
        types: vec![276, 279],
        word: region_change_word([0x0E, 0x46]),
        hostile: Some(false),
    };
    assert_eq!(bad_to_good.side(14, 279), 7);
    assert_eq!(bad_to_good.side(7, 279), 7);
    // Each pair in order turns the type it has then; a pair whose new type is 0 none.
    let chain = AreaChange {
        area: 0,
        types: vec![1, 2, 2, 3, 3, 0],
        word: 0,
        hostile: None,
    };
    assert_eq!(chain.creature(1), Some((3, 2)));
    assert_eq!(chain.item(1, 2), 0);
    // An area above 49 changes nothing.
    assert_eq!(AreaChange::of(&[op(0x69, Value::Str("50".into()))]), None);
}

#[test]
fn a_turned_create_npc_takes_the_pairs_flags_in_its_words_low_half() {
    let turn = |flags| Turn {
        from: 279,
        to: 276,
        flags,
    };
    // No flags: the word stays.
    assert_eq!(turn(0).of(0x0200_4000), (276, 0x0200_4000));
    // `0x12`'s 1 replaces the mode, the high half kept.
    assert_eq!(turn(0x1).of(0x0200_4000), (276, 0x0200_0001));
    // `0x4C`'s top bit spreads over the high half.
    assert_eq!(turn(0x8000).of(0x0200_4000), (276, 0xFFFF_8000));
    // `0x14` clears the bits before it, not those after.
    assert_eq!(region_change_word([0x12, 0x14, 0x46]), 0x4000);
    assert_eq!(region_change_word([0x85, 0x14]), 0x200_0000);
}

#[test]
fn a_creatures_icon_is_its_stamps_its_trades_or_its_dialogues() {
    // The novice's dialogue's icon, 0, and one that `SetIcon` made 13.
    assert_eq!(icon(5, 0, Some(0)), 0);
    assert_eq!(icon(5, 0, Some(13)), 13);
    assert_eq!(icon(0, 0, None), 0);
    // A smith with a dialogue shows the smith's; the trader of `0x64` its stamp's 4.
    assert_eq!(icon(5, SMITH, Some(10)), 0x20);
    assert_eq!(icon(0, MERCHANT | WIZARD, None), 0x21);
    assert_eq!(icon(TRADER_TALK, TRADER, Some(0)), 4);
    assert_eq!(icon(0, TRADER, None), 0x23);
}

#[test]
fn an_underworld_townsperson_says_a_line_of_its_chapter_its_region_or_its_kind() {
    struct Rolls(Vec<u32>);
    impl Dice for Rolls {
        fn below(&mut self, n: u32) -> u32 {
            let roll = self.0.remove(0);
            assert!(roll < n, "{roll} below {n}");
            roll
        }
    }
    let still = |_| 0;
    let say = |kind, region, atmosphere: &dyn Fn(u16) -> i32, rolls: Vec<u32>| {
        let mut dice = Rolls(rolls);
        let line = underworld_line(kind, region, atmosphere, &mut dice);
        assert!(dice.0.is_empty(), "{:?} left", dice.0);
        line
    };
    // Outside the regions 50 to 69, none and no roll.
    assert_eq!(say(220, 49, &still, vec![]), None);
    // The chapter's line (`R(0, 2)` 0): the first, the farmers' 11, others' 12.
    assert_eq!(say(220, 51, &still, vec![0, 2]), Some("NPCUWR_113".into()));
    assert_eq!(say(1, 51, &still, vec![0, 4]), Some("NPCUWR_125".into()));
    // The region 52's atmosphere risen: the second chapter, the region 55's 21.
    let second = |region| i32::from(region == 52);
    assert_eq!(say(1, 55, &second, vec![0, 0]), Some("NPCUWR_211".into()));
    assert_eq!(say(1, 51, &second, vec![0, 0]), Some("NPCUWR_221".into()));
    // The third and the fourth: the nines' 31 and the `a`s' 41, else 12 or 22.
    let third = |region| i32::from(region == 52 || region == 53);
    assert_eq!(say(170, 51, &third, vec![0, 1]), Some("NPCUWR_312".into()));
    assert_eq!(say(1, 51, &third, vec![0, 3, 1]), Some("NPCUWR_224".into()));
    let fourth = |region| i32::from([52, 53, 54].contains(&region));
    assert_eq!(say(216, 51, &fourth, vec![0, 0]), Some("NPCUWR_411".into()));
    assert_eq!(
        say(1, 51, &fourth, vec![0, 1, 0]),
        Some("NPCUWR_122".into())
    );
    let after = |region| i32::from(CHAPTERS.contains(&region));
    assert_eq!(say(1, 51, &after, vec![0, 0]), Some("NPCUWR_511".into()));
    // The region's line (`R(0, 1)` 1): 52 to 58 by the region, none of the region 50.
    assert_eq!(say(1, 51, &still, vec![1, 1, 0]), Some("NPCUWR_521".into()));
    assert_eq!(say(1, 55, &still, vec![2, 1, 0]), Some("NPCUWR_541".into()));
    assert_eq!(say(1, 64, &still, vec![1, 1, 0]), Some("NPCUWR_581".into()));
    assert_eq!(say(1, 50, &still, vec![1, 1]), None);
    let lines: Vec<_> = [52, 53, 54, 56]
        .map(|region| say(1, region, &still, vec![1, 1, 0]))
        .into_iter()
        .flatten()
        .collect();
    assert_eq!(
        lines,
        ["NPCUWR_531", "NPCUWR_551", "NPCUWR_561", "NPCUWR_571"]
    );
    // The kind's line (`R(0, 1)` 0) of the region's atmosphere: 1 at 0, 2 at 1, 3 above.
    assert_eq!(
        say(220, 50, &still, vec![1, 0, 0]),
        Some("NPCUWR_611".into())
    );
    assert_eq!(
        say(232, 53, &|_| 1, vec![1, 0, 0]),
        Some("NPCUWR_721".into())
    );
    assert_eq!(
        say(170, 53, &|_| 5, vec![1, 0, 0]),
        Some("NPCUWR_931".into())
    );
    assert_eq!(
        say(192, 53, &still, vec![1, 0, 1]),
        Some("NPCUWR_812".into())
    );
    assert_eq!(
        say(238, 53, &still, vec![1, 0, 1]),
        Some("NPCUWR_a12".into())
    );
    assert_eq!(
        say(709, 53, &still, vec![1, 0, 1]),
        Some("NPCUWR_b12".into())
    );
    // Another kind says nothing there.
    assert_eq!(say(1, 53, &still, vec![1, 0]), None);
}

#[test]
fn a_region_runs_its_init_once_whichever_of_its_areas_comes_first() {
    // The starting sector 50,39 is of the area 1, Adelina's 50,45 of the area 2; the areas
    // 15 to 18 all make the region 24, and 50 to 68 the regions 51 to 69 (`0x95CBFC`).
    assert_eq!(region(1), 1);
    assert_eq!(region(2), 2);
    assert_eq!(region(9), 111);
    assert_eq!([15, 16, 17, 18].map(region), [24; 4]);
    assert_eq!(region(50), 51);
    assert_eq!(region(68), 69);
    assert_eq!(region(69), 0);
    let mut regions = Regions::default();
    assert!(regions.init(region(15)));
    assert!(!regions.init(region(16)));
    assert!(regions.ran(24) && !regions.ran(2));
}

#[test]
fn a_walk_enters_or_leaves_first_by_its_step() {
    // docs/re/spawning.md, "The regions' `Enter` and `Exit`": these enter before they leave.
    for step in [
        (-1, 0),
        (0, -1),
        (-1, -1),
        (1, -1),
        (-1, 1),
        (3, 0),
        (0, -5),
    ] {
        assert_eq!(
            enters_first((55, 31), (55 + step.0, 31 + step.1)),
            Some(true),
            "{step:?}"
        );
    }
    // These leave first, the last two by the places' order alone, not seen.
    for step in [(1, 0), (0, 1), (1, 1), (2, 2), (2, 0)] {
        assert_eq!(
            enters_first((55, 31), (55 + step.0, 31 + step.1)),
            Some(false),
            "{step:?}"
        );
    }
    assert_eq!(enters_first((55, 31), (55, 31)), None);
}

#[test]
fn a_regions_enter_runs_once_an_entry_and_its_exit_as_it_is_left() {
    let mut entered = Entered::default();
    // The new game's walk about 50,39 enters the region 1, no region current yet.
    assert_eq!(entered.walk(None, (50, 39), 1), [RegionRun::Enter(1)]);
    assert_eq!(entered.walk(Some((50, 39)), (51, 39), 1), []);
    // The teleport to 55,31 enters the region 21 first, then leaves the region 1 (seen).
    assert_eq!(
        entered.walk(Some((51, 39)), (55, 31), 21),
        [RegionRun::Enter(21), RegionRun::Exit(1)]
    );
    assert!(!entered.entered(1) && entered.entered(21));
    // From 55,31 to 55,30 of the region 20 enters first; the step back leaves first (seen).
    assert_eq!(
        entered.walk(Some((55, 31)), (55, 30), 20),
        [RegionRun::Enter(20), RegionRun::Exit(21)]
    );
    assert_eq!(
        entered.walk(Some((55, 30)), (55, 31), 21),
        [RegionRun::Exit(20), RegionRun::Enter(21)]
    );
}

#[test]
fn after_a_load_the_region_left_runs_its_exit_a_walk_late() {
    // A save in 55,30 of the region 20 keeps the region entered, not the current one (seen).
    let mut saved = Entered::default();
    saved.walk(None, (55, 30), 20);
    let text = serde_json::to_string(&saved).unwrap();
    let mut entered: Entered = serde_json::from_str(&text).unwrap();
    assert!(entered.entered(20));
    assert_eq!(
        entered.walk(Some((55, 30)), (55, 31), 21),
        [RegionRun::Enter(21)]
    );
    assert_eq!(
        entered.walk(Some((55, 31)), (56, 31), 21),
        [RegionRun::Exit(20)]
    );
}

#[test]
fn a_region_stepped_out_of_before_the_late_exit_runs_no_enter_again() {
    let mut entered = Entered::default();
    entered.walk(None, (55, 30), 20);
    let mut entered: Entered =
        serde_json::from_str(&serde_json::to_string(&entered).unwrap()).unwrap();
    // Into the region 21 leaving first, its `Enter` taking the region 20 for the current one.
    assert_eq!(
        entered.walk(Some((54, 30)), (55, 30), 21),
        [RegionRun::Enter(21)]
    );
    // Straight back: the region 20 is the current one, so no `Exit` runs.
    assert_eq!(entered.walk(Some((55, 30)), (54, 30), 20), []);
    // The region 21 stays entered, so its next entry runs no `Enter`.
    assert!(entered.entered(21));
    assert_eq!(
        entered.walk(Some((54, 30)), (55, 30), 21),
        [RegionRun::Exit(20)]
    );
}

#[test]
fn a_base_trigger_holds_its_box_split_at_the_sectors_edges() {
    let mut triggers = Triggers::default();
    // Quest 201's line of cells by the wolves, and a box across four sectors.
    triggers.set("Wolfattack", (3205, 2902, 0), Some((3205, 2916)));
    triggers.set("wide", (130, 130, 3), Some((126, 126)));
    assert_eq!(triggers.at((3205, 2910), 0), Some("Wolfattack"));
    // The ground's floor 1 is the ground's to a trigger, floor 2 another layer.
    assert_eq!(triggers.at((3205, 2910), 1), Some("Wolfattack"));
    assert_eq!(triggers.at((3205, 2910), 2), None);
    assert_eq!(triggers.at((3206, 2910), 0), None);
    for cell in [(126, 126), (127, 128), (128, 127), (130, 130)] {
        assert_eq!(triggers.at(cell, 3), Some("wide"), "{cell:?}");
    }
    assert_eq!(triggers.0.len(), 5);
    // One cell without a second corner; a layer past 16 is the ground's.
    triggers.set("one", (10, 20, 40), None);
    assert_eq!(triggers.at((10, 20), 0), Some("one"));
    assert_eq!(triggers.at((10, 21), 0), None);
    // Cross-sector lookup (`0x6230C0`): searching sector `(0, 0)` for a box in sector `(1, 0)`
    // finds nothing, while searching `(1, 0)` finds it.
    triggers.set("edge", (64, 10, 0), Some((66, 12)));
    assert_eq!(triggers.at_in_sector((0, 0), (64, 10), 0), None);
    assert_eq!(triggers.at_in_sector((1, 0), (64, 10), 0), Some("edge"));
    assert_eq!(triggers.at_in_sector((1, 0), (64, 10), 1), Some("edge"));
    assert_eq!(triggers.at_in_sector((1, 0), (64, 10), 2), None);
    assert_eq!(triggers.at_in_sector((1, 0), (67, 10), 0), None);
    assert_eq!(triggers.at_in_sector((1, 0), (64, 13), 0), None);
}

#[test]
fn a_base_trigger_removed_by_name_goes_from_every_sector_or_about_a_corner() {
    let mut triggers = Triggers::default();
    triggers.set("a", (10, 10, 0), Some((12, 12)));
    triggers.set("b", (11, 11, 0), None);
    triggers.set("A", (200, 200, 0), None);
    triggers.set("c", (10, 10, 0), None);
    // The first set holds the cell.
    assert_eq!(triggers.at((11, 11), 0), Some("a"));
    // About a far corner, the near boxes stay.
    triggers.delete("a", Some((1000, 1000)));
    assert_eq!(triggers.at((11, 11), 0), Some("a"));
    triggers.delete("a", Some((70, 70)));
    assert_eq!(triggers.at((11, 11), 0), Some("b"));
    assert_eq!(triggers.at((200, 200), 0), Some("A"));
    // The last box moved into the place of the one taken out comes before the others.
    let mut swapped = Triggers::default();
    for name in ["x", "y", "z"] {
        swapped.set(name, (5, 5, 0), None);
    }
    swapped.delete("X", None);
    assert_eq!(swapped.at((5, 5), 0), Some("z"));
    triggers.delete("a", None);
    assert_eq!(triggers.at((200, 200), 0), None);
}

#[test]
fn a_base_triggers_function_names_its_quest_and_its_trigger() {
    assert_eq!(
        trigger_function("OMO201Wolfattack"),
        Some((201, "Wolfattack"))
    );
    assert_eq!(
        trigger_function("OMO-1tpreinHQ_5.7.4"),
        Some((-1, "tpreinHQ_5.7.4"))
    );
    assert_eq!(trigger_function("OMO-1"), Some((-1, "")));
    assert_eq!(trigger_function("OMO"), None);
    assert_eq!(trigger_function("QIS_OnEnter1"), None);
}

#[test]
fn a_place_defined_again_replaces_its_numbers() {
    let mut positions = Positions::default();
    positions.define("pos_posTochter", &[3244, 2928]);
    positions.define("tpreinzHQ_5.7.4", &[5536, 2291, 0, 7, 9]);
    positions.define("POS_POSTOCHTER", &[1, 2, 3]);
    assert_eq!(positions.get("pos_postochter"), Some(&[1, 2, 3][..]));
    assert_eq!(
        positions.get("tpreinzhq_5.7.4"),
        Some(&[5536, 2291, 0, 7][..])
    );
    assert_eq!(positions.get("nowhere"), None);
    // A number −1 fills none, and a place without its x and its y is not kept (`0x478780`).
    positions.define("pos_posTochter", &[7]);
    positions.define("filled", &[-1, 4, -1, 5, 6, 7]);
    assert_eq!(positions.get("pos_postochter"), Some(&[1, 2, 3][..]));
    assert_eq!(positions.get("filled"), Some(&[4, 5, 6, 7][..]));
}

#[test]
fn a_place_of_a_second_name_takes_its_cell_and_radius() {
    // docs/re/netscript.md, "Spawns and markers": `0x478780`'s two names.
    let mut positions = Positions::default();
    positions.define("LOC_RG1_ZIEL1", &[1246, 3422, 5, 2]);
    positions.define("LOC_RG1_ZIEL2", &[7, 8]);
    positions.define("LOC_RG1_DUNGEONZIEL1", &[0, 0]);
    positions.define_like("LOC_RG1_DUNGEONZIEL1", "loc_rg1_ziel1");
    positions.define_like("LOC_RG1_DUNGEONZIEL2", "LOC_RG1_ZIEL2");
    positions.define_like("LOC_RG1_DUNGEONZIEL3", "nowhere");
    assert_eq!(
        positions.get("loc_rg1_dungeonziel1"),
        Some(&[1246, 3422, 5, -1][..])
    );
    assert_eq!(
        positions.get("loc_rg1_dungeonziel2"),
        Some(&[7, 8, -1, -1][..])
    );
    assert_eq!(positions.get("loc_rg1_dungeonziel3"), None);
    let place = positions.place("loc_rg1_dungeonziel1").unwrap();
    assert_eq!(
        (place.cell, place.radius, place.level),
        ((1246, 3422), 5, 0)
    );
}

#[test]
fn the_loads_places_lie_under_those_the_runs_defined() {
    // docs/re/netscript.md, "The tree's load and its tables".
    let mut positions = Positions::default();
    positions.define("pos_arena2002_1", &[10, 20]);
    let loaded: [(&str, &[i32]); 3] = [
        ("POS_ARENA2002_1", &[1, 2]),
        ("pos_teleportZiel2404", &[3, 4, 0, 2, 9]),
        ("nameless", &[]),
    ];
    positions.underlay(loaded);
    assert_eq!(positions.get("pos_arena2002_1"), Some(&[10, 20][..]));
    assert_eq!(
        positions.get("pos_teleportziel2404"),
        Some(&[3, 4, 0, 2][..])
    );
    assert_eq!(positions.get("nameless"), None);
    let places: Vec<(&str, Place)> = positions.places().collect();
    assert_eq!(
        places,
        [
            ("pos_arena2002_1", Place::of(&[10, 20]).unwrap()),
            ("pos_teleportziel2404", Place::of(&[3, 4, 0, 2]).unwrap()),
        ]
    );
}

#[test]
fn a_timer_runs_its_time_in_minutes_after_it_is_set_whatever_the_date() {
    let mut timers = Timers::default();
    // Quest 1202's three days, and a timer that a day's end does not hurry.
    timers.set(1202, "zeit1202", 4_320);
    for _ in 0..100 {
        timers.tick();
    }
    timers.set(7, "seven", 1_440);
    // Neither a negative id, nor a time of 0, nor a function without a name.
    timers.set(-1, "never", 1);
    timers.set(8, "never", 0);
    timers.set(9, "", 1);
    assert_eq!(timers.list().len(), 2);
    let mut run = Vec::new();
    for _ in 100..4_320 + 100 {
        timers.tick();
        while let Some(timer) = timers.due().cloned() {
            run.push((timers.minutes(), timer.function.clone()));
            timers.ran(timer.id);
        }
    }
    assert_eq!(
        run,
        [(1_540, "seven".to_owned()), (4_320, "zeit1202".to_owned())]
    );
    assert!(timers.list().is_empty());
}

#[test]
fn a_timer_set_again_starts_anew_in_its_place_and_one_deleted_goes() {
    let mut timers = Timers::default();
    timers.set(1, "a", 10);
    timers.set(2, "b", 10);
    timers.set(3, "c", 10);
    for _ in 0..5 {
        timers.tick();
    }
    // Set again, the first takes the new function and starts anew where it stands.
    timers.set(1, "a2", 10);
    let functions = |t: &Timers| {
        t.list()
            .iter()
            .map(|t| t.function.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(functions(&timers), ["a2", "b", "c"]);
    // Deleted, the last takes the first's place.
    timers.delete(1);
    assert_eq!(functions(&timers), ["c", "b"]);
    for _ in 0..5 {
        timers.tick();
    }
    assert_eq!(timers.due().map(|t| t.function.as_str()), Some("c"));
}

#[test]
fn two_quests_drops_of_one_creature_type_stand_side_by_side() {
    let mut drops = Drops::default();
    // Quests 15015 and 10259 on the creature type 38 (docs/re/netscript.md).
    drops.set(38, 6005, 75);
    drops.set(38, 4931, 65);
    drops.set(99, 1355, 75);
    assert_eq!(drops.of(38).collect::<Vec<_>>(), [(6005, 75), (4931, 65)]);
    // The later quest counted, its chance 0 takes its own pair out alone.
    drops.set(38, 4931, 0);
    assert_eq!(drops.of(38).collect::<Vec<_>>(), [(6005, 75)]);
    drops.set(38, 6005, 50);
    assert_eq!(drops.of(38).collect::<Vec<_>>(), [(6005, 50)]);
    drops.set(40, 1, 0);
    assert_eq!(drops.of(40).count(), 0);
    assert_eq!(drops.of(99).collect::<Vec<_>>(), [(1355, 75)]);
}

#[test]
fn a_death_runs_its_first_function_and_takes_the_others_out() {
    let mut deaths = DeathFunctions::default();
    assert_eq!(deaths.take(), None);
    // `CreateNPC`'s `0x05` and `0x60`, in their order; a sight function runs at no death, and
    // the death takes it out.
    deaths.add("tot2203");
    deaths.see("schmuggler1402");
    assert_eq!(deaths.take().as_deref(), Some("tot2203"));
    assert!(deaths.is_empty());
    let mut sights = DeathFunctions::default();
    assert_eq!(sights.sight(), None);
    sights.add("tot2203");
    sights.see("schmugler1402");
    sights.see("later");
    // The sight runs the first `See:` entry, which stays (#2475).
    assert_eq!(sights.sight(), Some("schmugler1402"));
    assert_eq!(sights.sight(), Some("schmugler1402"));
    let mut sights = DeathFunctions::default();
    sights.see("schmugler1402");
    assert_eq!(sights.take(), None);
    assert!(!sights.is_empty());
    // An item's entries are no death's, and stay; a `wegw` entry runs and stays.
    let mut deaths = DeathFunctions::default();
    deaths.add("Take:take1404");
    deaths.add("wegweiser");
    deaths.add("od_5002");
    assert_eq!(deaths.take().as_deref(), Some("wegweiser"));
    assert_eq!(deaths.take().as_deref(), Some("wegweiser"));
    // `SetNPCState`'s `0x05` replaces the deaths' and the sight functions, its `0x60` adds a
    // sight function.
    let mut deaths = DeathFunctions::default();
    deaths.add("first");
    deaths.see("look");
    deaths.set("lose670");
    deaths.see("second");
    assert_eq!(deaths.take().as_deref(), Some("lose670"));
    assert_eq!(deaths.take(), None);
}

#[test]
fn a_body_lies_on_while_a_function_not_an_items_nor_a_sights_stands() {
    let mut deaths = DeathFunctions::default();
    assert!(!deaths.holds());
    // The death takes its function out, and the sight's; an item's entry holds nothing.
    deaths.add("tot1");
    deaths.see("look");
    deaths.add("Take:take1404");
    deaths.add("Use:use1");
    assert!(deaths.holds());
    assert_eq!(deaths.take().as_deref(), Some("tot1"));
    assert!(!deaths.holds());
    // A `wegw` entry stays through the death, and holds the body.
    let mut deaths = DeathFunctions::default();
    deaths.add("tot2");
    deaths.add("wegweiser");
    assert_eq!(deaths.take().as_deref(), Some("tot2"));
    assert!(deaths.holds());
}

#[test]
fn a_count_runs_its_function_once_done_and_starts_again_when_set_again() {
    let mut kills = Counts::default();
    // A new type is kept only with a function, and a count of 0 takes one out.
    kills.set(691, 3, None);
    assert_eq!(kills.count(691), None);
    kills.set(691, 2, Some("ok_10252"));
    assert_eq!(
        kills.count(691),
        Some(Counted::Goes {
            counted: 1,
            asked: 2
        })
    );
    // Set again, it starts again at its new count.
    kills.set(691, 3, None);
    assert_eq!(
        kills.count(691),
        Some(Counted::Goes {
            counted: 1,
            asked: 3
        })
    );
    kills.count(691);
    assert_eq!(kills.count(691), Some(Counted::Done("ok_10252".into())));
    assert_eq!(kills.count(691), None);
    kills.set(190, 5, Some("ok_10253"));
    kills.set(190, 0, None);
    assert_eq!(kills.count(190), None);
    // A creature's type matches every active `SetDrop` item without overwriting its stored type.
    let mut collecting = Counts::default();
    collecting.set(38, 2, Some("oc_10250"));
    assert_eq!(collecting.entries().collect::<Vec<_>>(), [(38, 2)]);
    let drops_of = |kind: u32, item: u32| kind == 38 && matches!(item, 6005 | 6006);
    assert_eq!(collecting.count_matching(|kind| drops_of(kind, 38)), None);
    assert_eq!(
        collecting.count_matching(|kind| drops_of(kind, 6005)),
        Some(Counted::Goes {
            counted: 1,
            asked: 2
        })
    );
    assert_eq!(collecting.entries().collect::<Vec<_>>(), [(38, 1)]);
    assert_eq!(
        collecting.count_matching(|kind| drops_of(kind, 6006)),
        Some(Counted::Done("oc_10250".into()))
    );
    assert!(collecting.entries().next().is_none());
}

#[test]
fn the_scripts_state_round_trips() {
    let mut scripts = Scripts::default();
    let mut ran = Vec::new();
    scripts.quests.set_up(1, &mut runtime(&mut ran, true));
    scripts.quests.trigger(1, &mut runtime(&mut ran, true));
    scripts.variables.set("quest1_done", 1);
    scripts.regions.init(2);
    scripts.positions.define("novizin1", &[3237, 2514]);
    scripts
        .triggers
        .set("Wolfattack", (3205, 2902, 0), Some((3205, 2916)));
    scripts.timers.set(1202, "zeit1202", 4_320);
    scripts.drops.set(38, 6005, 75);
    scripts
        .done
        .insert(("quests/1.luau".to_owned(), "QIS_OnEnter1".to_owned()));
    let bytes = postcard::to_allocvec(&scripts).expect("the state serializes");
    let back: Scripts = postcard::from_bytes(&bytes).expect("the state reads back");
    // A loaded game's entries are not new: no save keeps `+0xC`.
    assert!(scripts.quests.book[0].new && !back.quests.book[0].new);
    scripts.quests.book[0].new = false;
    assert_eq!(back, scripts);
}
#[test]
fn a_stash_takes_a_place_from_its_pool_and_a_search_takes_it_away() {
    /// Dice that answer each `below` with its largest number.
    struct Last;
    impl crate::spawning::Dice for Last {
        fn below(&mut self, n: u32) -> u32 {
            n.saturating_sub(1)
        }
    }
    let mut pools = Pools::default();
    for cell in [(1, 1), (2, 2), (3, 3)] {
        pools.add("Versteck_1", cell);
    }
    let mut stashes = Stashes::default();
    stashes.lay(
        &mut pools,
        ("res:VERSTECKMOUSEOVER", "Versteck_1", "VERSTECK"),
        2,
        &mut Last,
    );
    let cells: Vec<_> = stashes.0.iter().map(|stash| stash.cell).collect();
    assert_eq!(cells, [(3, 3), (2, 2)]);
    assert_eq!(pools.len("Versteck_1"), 1);
    assert_eq!(stashes.0[0].text, "VERSTECKMOUSEOVER");
    // More than the pool holds lays what it holds.
    stashes.lay(&mut pools, ("t", "Versteck_1", "f"), 5, &mut Last);
    assert_eq!(stashes.0.len(), 3);
    assert_eq!(
        stashes.search((2, 2), 0).map(|stash| stash.function),
        Some("VERSTECK".into())
    );
    assert_eq!(stashes.search((2, 2), 0), None);
}

#[test]
fn a_mouse_events_uses_run_out_unless_endless_and_its_flags_choose_its_look() {
    let mut events = Stashes::default();
    let well = [-53, -47, 52, 50];
    events.mouse_event(
        (5, 6, 0),
        ("BRUNNEN", "BRUNNENMOUSEOVER"),
        (Some(1), true, well),
    );
    let none = [0; 4];
    events.mouse_event(
        (7, 8, 0),
        ("setvar_009", "res:GRABSTEIN"),
        (Some(1), false, none),
    );
    events.mouse_event((9, 9, 0), ("F_Gold", "CURSED_GOLD"), (None, true, none));
    events.mouse_event((9, 9, 0), ("other", "OTHER"), (Some(2), true, none));
    events.mouse_event((-1, 9, 0), ("none", "NONE"), (Some(1), true, none));
    events.mouse_event((3, 3, 0), ("", ""), (Some(1), true, none));
    assert_eq!(events.0[0].boxed, Some(well));
    assert_eq!(events.0[1].boxed, None);
    let looks: Vec<_> = events
        .0
        .iter()
        .map(|event| (event.cell, event.look))
        .collect();
    assert_eq!(
        looks,
        [
            ((5, 6), Look::Hidden),
            ((7, 8), Look::Hidden),
            ((9, 9), Look::Sparks)
        ]
    );
    assert_eq!(events.0[1].text, "GRABSTEIN");
    // The well gives once; the gravestone each time.
    assert_eq!(
        events.search((5, 6), 0).map(|event| event.function),
        Some("BRUNNEN".into())
    );
    assert_eq!(events.search((5, 6), 0), None);
    for _ in 0..3 {
        assert_eq!(
            events.search((7, 8), 0).map(|event| event.uses),
            Some(ENDLESS)
        );
    }
}

#[test]
fn stashes_search_matches_both_cell_and_floor() {
    let mut events = Stashes::default();
    events.mouse_event(
        (10, 20, 0),
        ("fn_ground", "GROUND"),
        (Some(1), true, [0; 4]),
    );
    events.mouse_event((10, 20, 1), ("fn_upper", "UPPER"), (Some(1), true, [0; 4]));
    assert_eq!(events.0.len(), 2);
    // Floor 2 holds nothing on (10, 20).
    assert_eq!(events.search((10, 20), 2), None);
    // Searching floor 1 removes only floor 1 and leaves floor 0 intact.
    assert_eq!(
        events.search((10, 20), 1).map(|event| event.function),
        Some("fn_upper".into())
    );
    assert_eq!(events.search((10, 20), 1), None);
    assert_eq!(events.0.len(), 1);
    assert_eq!(
        events.search((10, 20), 0).map(|event| event.function),
        Some("fn_ground".into())
    );
    assert!(events.0.is_empty());
}

#[test]
fn mouse_event_keeps_box_when_any_of_the_four_corners_is_nonzero() {
    // `0x4A6560` (#6809): all four corners `(x0, y0, x1, y1)` decide boxedness.
    let mut events = Stashes::default();
    events.mouse_event((1, 1, 0), ("a", ""), (Some(1), true, [0, 0, 0, 0]));
    events.mouse_event((2, 1, 0), ("b", ""), (Some(1), true, [0, 0, 0, 20]));
    events.mouse_event((3, 1, 0), ("c", ""), (Some(1), true, [0, -10, 0, 0]));
    events.mouse_event((4, 1, 0), ("d", ""), (Some(1), true, [-5, 0, 0, 0]));
    events.mouse_event((5, 1, 0), ("e", ""), (Some(1), true, [0, 0, 5, 0]));
    assert_eq!(events.0[0].boxed, None);
    assert_eq!(events.0[1].boxed, Some([0, 0, 0, 20]));
    assert_eq!(events.0[2].boxed, Some([0, -10, 0, 0]));
    assert_eq!(events.0[3].boxed, Some([-5, 0, 0, 0]));
    assert_eq!(events.0[4].boxed, Some([0, 0, 5, 0]));
}

#[test]
fn a_quest_bit_is_its_difficultys_own_and_bits_past_159_or_difficulties_past_niobium_are_none() {
    let mut bits = QuestBits::default();
    bits.set(1, 102, true);
    // The bit 102 of silver: the bit 6 of its word 3, apart from the bit 6 and from bronze's.
    assert_eq!(bits.0[1], [0, 0, 0, 1 << 6, 0]);
    assert!(bits.holds(1, 102));
    assert!(!bits.holds(1, 6));
    assert!(!bits.holds(0, 102));
    for (difficulty, bit) in [(0, 0), (0, 31), (0, 32), (4, 159)] {
        bits.set(difficulty, bit, true);
        assert!(bits.holds(difficulty, bit), "{difficulty} {bit}");
    }
    assert_eq!(bits.0[0], [1 | 1 << 31, 1, 0, 0, 0]);
    assert_eq!(bits.0[4], [0, 0, 0, 0, 1 << 31]);
    // Out of range: nothing set, and false.
    let before = bits;
    for (difficulty, bit) in [(0, 160), (0, -1), (0, i32::MIN), (5, 0), (u8::MAX, 3)] {
        bits.set(difficulty, bit, true);
        assert!(!bits.holds(difficulty, bit), "{difficulty} {bit}");
    }
    assert_eq!(bits, before);
    // Cleared, its neighbours kept.
    bits.set(0, 31, false);
    bits.set(1, 102, false);
    assert_eq!(bits.0[0], [1, 1, 0, 0, 0]);
    assert_eq!(bits.0[1], [0; 5]);
    bits.set(1, 102, false);
    assert_eq!(bits.0[1], [0; 5]);
}

#[test]
fn an_older_saves_word_is_the_bits_0_to_31_of_its_difficulty() {
    let bits = QuestBits::of_word(2, 0b1_0010);
    assert_eq!(bits.0[2], [0b1_0010, 0, 0, 0, 0]);
    assert!(bits.holds(2, 1) && bits.holds(2, 4) && !bits.holds(2, 0));
    assert_eq!(bits.0.iter().filter(|set| **set != [0; 5]).count(), 1);
    assert_eq!(QuestBits::of_word(5, u32::MAX), QuestBits::default());
}

#[test]
fn compass_cell_zero_zero_clears_the_marker_without_firing_sonar() {
    let mut quests = Quests::default();
    quests.set_up(1, &mut |_| true);
    quests.trigger(1, &mut |_| true);
    // Fresh (0, 0) hides the marker and does not flag fresh.
    quests.set_compass(
        Some(1),
        Compass {
            target: Target::Cell(0, 0),
            radius: COMPASS_RADIUS,
        },
    );
    assert_eq!(quests.marker(Marker::Main), None);
    assert_eq!(quests.marked(Marker::Main), None);
    assert!(!quests.take_fresh());

    // Non-zero cells on either axis keep the marker active and set fresh.
    for (x, y) in [(0, 1), (1, 0), (100, 200)] {
        quests.set_compass(
            Some(1),
            Compass {
                target: Target::Cell(x, y),
                radius: COMPASS_RADIUS,
            },
        );
        assert_eq!(
            quests.marked(Marker::Main).map(|(q, c)| (q, &c.target)),
            Some((1, &Target::Cell(x, y)))
        );
        assert!(quests.take_fresh());
    }

    // Overwriting an active compass with (0, 0) clears the marker without firing fresh.
    quests.set_compass(
        Some(1),
        Compass {
            target: Target::Cell(0, 0),
            radius: COMPASS_RADIUS,
        },
    );
    assert_eq!(quests.marker(Marker::Main), None);
    assert_eq!(quests.marked(Marker::Main), None);
    assert!(!quests.take_fresh());
}

#[test]
fn quest_zero_is_neither_a_main_nor_a_trackable_side_quest() {
    assert!(!pinned(0));
    assert!(!pinned(1));
    assert!(!pinned(SIDE_FROM - 1));
    assert!(pinned(SIDE_FROM));
    assert!(pinned(SIDE_FROM + 1));
    assert!(pinned(8999));
    assert!(!pinned(9000));
    assert!(!pinned(9499));
    assert!(pinned(9500));

    let mut quests = Quests::default();
    let main_compass = Compass {
        target: Target::Cell(10, 20),
        radius: COMPASS_RADIUS,
    };
    quests.set_up(1, &mut |_| true);
    quests.trigger(1, &mut |_| true);
    quests.set_compass(Some(1), main_compass.clone());
    assert!(quests.take_fresh());

    // Enter quest 0 and set a compass on it: main marker stays quest 1's, side marker stays None,
    // quest 0 is neither tracked nor trackable, and does not trigger sonar (`take_fresh`).
    quests.set_up(0, &mut |_| true);
    quests.trigger(0, &mut |_| true);
    assert!(
        quests
            .book()
            .iter()
            .find(|entry| entry.quest == 0)
            .is_some_and(|entry| !entry.main())
    );
    quests.set_compass(
        Some(0),
        Compass {
            target: Target::Cell(30, 40),
            radius: COMPASS_RADIUS,
        },
    );
    assert_eq!(quests.marker(Marker::Main), Some(&main_compass));
    assert_eq!(quests.marker(Marker::Side), None);
    assert_eq!(quests.tracked(), None);
    assert!(!quests.track(0));
    assert!(!quests.take_fresh());

    // Updating an older main quest's compass still sets fresh (distinguishing main vs newest side).
    quests.set_up(2, &mut |_| true);
    quests.trigger(2, &mut |_| true);
    quests.set_compass(
        Some(1),
        Compass {
            target: Target::Cell(11, 21),
            radius: COMPASS_RADIUS,
        },
    );
    assert!(quests.take_fresh());

    // Updating a 9000..9499 side quest's compass does not set fresh either.
    quests.set_up(9000, &mut |_| true);
    quests.trigger(9000, &mut |_| true);
    quests.set_compass(
        Some(9000),
        Compass {
            target: Target::Cell(50, 60),
            radius: COMPASS_RADIUS,
        },
    );
    assert!(!quests.take_fresh());
}

#[test]
fn spawn_item_defaults_updates_and_round_trips() {
    let mut scripts = Scripts::default();
    assert_eq!(scripts.spawn_item.0, crate::containers::DEFAULT_SPAWN_ITEM);
    assert_eq!(scripts.spawn_item.0, [25, 45, 30, 10, 50, 50, 50, 50]);

    // Prefix update leaves trailing entries intact; full 8-value update replaces all 8.
    scripts.spawn_item.set(&[15, 82, 20]);
    assert_eq!(scripts.spawn_item.0, [15, 82, 20, 10, 50, 50, 50, 50]);
    scripts.spawn_item.set(&[15, 82, 20, 1, 40, 40, 1, 1, 999]);
    assert_eq!(scripts.spawn_item.0, [15, 82, 20, 1, 40, 40, 1, 1]);

    // Serde round-trip preserves updated weights and defaults older saves lacking `spawn_item`.
    let text = serde_json::to_string(&scripts).unwrap();
    let decoded: Scripts = serde_json::from_str(&text).unwrap();
    assert_eq!(decoded.spawn_item.0, [15, 82, 20, 1, 40, 40, 1, 1]);
    let mut map: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&text).unwrap();
    map.remove("spawn_item");
    let legacy: Scripts = serde_json::from_value(serde_json::Value::Object(map)).unwrap();
    assert_eq!(legacy.spawn_item.0, crate::containers::DEFAULT_SPAWN_ITEM);
}
