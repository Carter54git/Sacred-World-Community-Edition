use super::*;

/// A spot is lit by the pointer over it alone: a mark, an arrow, a row wherever along it
/// (#3993).
#[test]
fn a_spot_is_lit_by_the_pointer_over_it() {
    assert!(Spot::Mark(2).under(Some(Over::Mark(2))));
    assert!(!Spot::Mark(2).under(Some(Over::Mark(1))));
    assert!(Spot::Row(3).under(Some(Over::Row(3, true))));
    assert!(Spot::Row(3).under(Some(Over::Row(3, false))));
    assert!(!Spot::Arrow(1).under(Some(Over::Tab(1))));
    assert!(!Spot::Arrow(1).under(None));
    assert_eq!(lit_by(Spot::Arrow(0), (10, 11), Some(Over::Arrow(0))), 11);
    assert_eq!(lit_by(Spot::Arrow(0), (10, 11), Some(Over::Close)), 10);
}

/// The statistics' block is the same whatever its time played, which is kept in place: the
/// book is not made anew each second (#3993).
#[test]
fn the_statistics_block_is_alike_whatever_its_time() {
    let at = |played: &str| Stats {
        class: "Seraphim".to_owned(),
        played: played.to_owned(),
        world: "0.03".to_owned(),
        kills: 0,
        rises: 0,
    };
    assert_ne!(at("0:00:34"), at("0:00:35"));
    assert_eq!(at("0:00:34").timeless(), at("0:00:35").timeless());
    assert_eq!(at("0:00:34").values()[PLAYED_ROW], "0:00:34");
}

#[test]
fn the_circles_model_rocks_by_its_two_sines() {
    assert!(rocked(0.0).angle_between(Quat::IDENTITY) < 1e-6);
    // At a quarter of the turn about x the tilt about x is the whole 0.2, and about the up
    // axis 0.2·sin(0.9142·t).
    let t = std::f32::consts::FRAC_PI_2 / ROCK_X;
    let (about_up, about_x, about_z) = rocked(t).to_euler(EulerRot::YXZ);
    assert!((about_x + ROCK).abs() < 1e-5, "{about_x}");
    assert!(
        (about_up + ROCK * (ROCK_UP * t).sin()).abs() < 1e-5,
        "{about_up}"
    );
    assert!(about_z.abs() < 1e-5);
    // Never more than 0.2 about either.
    for k in 0..200 {
        let (up, x, _) = rocked(k as f32 * 0.37).to_euler(EulerRot::YXZ);
        assert!(up.abs() <= ROCK + 1e-5 && x.abs() <= ROCK + 1e-5);
    }
}

#[test]
fn a_latest_foes_portrait_asks_its_tooltip_over_its_upper_16_rows() {
    // The first row at y 211: from 209 to 225 and from x 550 to 574, the edges in.
    assert_eq!(foe_under(Vec2::new(550.0, 209.0), 2), Some((0, 211.0)));
    assert_eq!(foe_under(Vec2::new(574.0, 225.0), 2), Some((0, 211.0)));
    assert_eq!(foe_under(Vec2::new(549.0, 215.0), 2), None);
    assert_eq!(foe_under(Vec2::new(575.0, 215.0), 2), None);
    assert_eq!(foe_under(Vec2::new(560.0, 208.0), 2), None);
    assert_eq!(foe_under(Vec2::new(560.0, 226.0), 2), None);
    // The second row 24 below; a row the tab does not list asks none.
    assert_eq!(foe_under(Vec2::new(560.0, 240.0), 2), Some((1, 235.0)));
    assert_eq!(foe_under(Vec2::new(560.0, 240.0), 1), None);
}

#[test]
fn a_character_of_the_system_font_takes_its_bytes_cell() {
    assert_eq!(system_cell(0), Rect::new(0.0, 0.0, 8.0, 10.0));
    // `0` is the byte 48: the row 1, the column 16.
    assert_eq!(system_cell(b'0'), Rect::new(128.0, 10.0, 136.0, 20.0));
    assert_eq!(system_cell(b'9'), Rect::new(200.0, 10.0, 208.0, 20.0));
    assert_eq!(system_cell(255), Rect::new(248.0, 70.0, 256.0, 80.0));
}

fn entry(quest: u32, chapter: i32) -> Entry {
    Entry {
        quest,
        title: Some(quest),
        chapter,
        ..Entry::default()
    }
}

#[test]
fn a_chapters_list_puts_an_ornament_first_and_before_a_main_quest_after_a_side_one() {
    let entries = [
        entry(1, 1),
        entry(150, 1),
        entry(2, 1),
        entry(3, 2),
        Entry {
            title: None,
            ..entry(4, 1)
        },
        entry(151, 0),
    ];
    let pages = pages(&entries, 0, |_| 25.0);
    assert_eq!(
        pages,
        [vec![
            Row::Ornament,
            Row::Entry(0),
            Row::Entry(1),
            Row::Ornament,
            Row::Entry(2),
            Row::Entry(5),
        ]]
    );
    assert_eq!(
        marked(&entries),
        [true, true, false, false, false, false, false]
    );
    // A chapter without entries is one empty page, no ornament on it (#2367).
    assert_eq!(super::pages(&entries, 3, |_| 25.0), [Vec::<Row>::new()]);
    assert_eq!(super::pages(&[], 0, |_| 25.0), [Vec::<Row>::new()]);
}

#[test]
fn a_page_of_the_list_ends_once_its_rows_reach_334_down() {
    let entries: Vec<Entry> = (150..170).map(|quest| entry(quest, 1)).collect();
    // The ornament's 26, then rows of 21: twelve reach 278, fourteen 320, fifteen 341.
    let pages = pages(&entries, 0, |_| 20.0);
    assert_eq!(pages[0].len(), 1 + 15);
    assert_eq!(pages[1][0], Row::Ornament);
    assert_eq!(pages[1][1], Row::Entry(15));
}

#[test]
fn a_rows_colour_follows_how_it_stands_and_the_pointer() {
    let mut quest = entry(150, 1);
    assert_eq!(row_colour(&quest, false, false), ROW);
    quest.standing = Standing::Won;
    assert_eq!(row_colour(&quest, false, false), ENDED);
    assert_eq!(icon(&quest, false), 0x49C);
    quest.new = true;
    assert_eq!(row_colour(&quest, false, false), NEW);
    assert_eq!(row_colour(&quest, true, false), SELECTED);
    assert_eq!(row_colour(&quest, true, true), HOVERED_NEW);
    quest.standing = Standing::Entered;
    assert_eq!((icon(&quest, true), icon(&quest, false)), (0x499, 0x49A));
    assert_eq!(icon(&entry(1, 1), false), 0x496);
}

#[test]
fn the_history_draws_its_segments_as_the_original_does() {
    let point = |resistance| crate::statistics::LevelRecord {
        gold: 0,
        damages: [31, 0, 0, 0],
        resistances: [resistance, 0, 0, 0],
    };
    // The original's frame at the level 3: the levels 1 and 2 kept, then the values now.
    let graph = Graph {
        points: vec![point(5), point(5), point(7)],
    };
    assert_eq!((graph.highest(), graph.maxima()), (2, (31, 7, 0)));
    let segments = graph.segments();
    // No gold line at 0 gold; the red flat at 370, the blue at 413 then up to 350.
    assert_eq!(segments.len(), 6);
    assert!(segments.iter().all(|s| s.2 != HISTORY_GOLD.0));
    let red: Vec<_> = segments.iter().filter(|s| s.2 == HISTORY_RED.0).collect();
    assert!(
        red.iter()
            .all(|(a, b, _)| (a.y - 370.0).abs() < 1e-3 && (b.y - 370.0).abs() < 1e-3)
    );
    let blue: Vec<(f32, f32, f32, f32)> = segments
        .iter()
        .filter(|s| s.2 == HISTORY_BLUE.0)
        .map(|(a, b, _)| (a.x, a.y, b.x, b.y))
        .collect();
    assert_eq!(
        blue,
        [
            (180.0, 413.0, 263.0, 413.0),
            (263.0, 413.0, 346.0, 413.0),
            (346.0, 413.0, 429.0, 350.0),
        ]
    );
}

#[test]
fn an_items_text_takes_its_first_line_and_its_others_once_each() {
    let quest = Entry {
        lines: vec![7, 8, 7, 9, 8],
        ..entry(1, 1)
    };
    assert_eq!(item_text(&quest, None), "7\n\n8\n\n7\n\n9");
}

#[test]
fn the_hero_tab_shows_the_heros_class() {
    assert_eq!(tab_image(1, 1), 0x5B7);
    assert_eq!(tab_image(1, 7), 0x5BA);
    assert_eq!(tab_image(1, 9), 0x5C0);
    assert_eq!(tab_at(2, 2), Vec2::new(308.0, 72.0));
    assert_eq!(mark_at(5, 3.0), Vec2::new(863.0, 184.0));
    assert_eq!(mark_at(4, 0.0), Vec2::new(86.0, 504.0));
}

fn book_record(slot: u32, title: u32, chapter: u32) -> opensacred_data::tables::Item {
    opensacred_data::tables::Item {
        slot,
        kind: 0,
        class: 0,
        subclass: 0,
        name: String::new(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0, 0, title, 0, 0, 0, 0, 0],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0, 0, (chapter << 16) | 0x0200, 0, 0, 0, 0, 0, 0, 0],
    }
}

#[test]
fn the_information_book_puts_each_book_read_in_its_records_chapter() {
    let items = [
        book_record(4100, 8000, 0),
        book_record(4125, 8002, 1),
        book_record(4175, 8004, 4),
        book_record(4097, 0, 0),
    ];
    let reader = Reader {
        creature: 2,
        arts: None,
        quest_items: &[],
        books: &[4175, 4100, 4097, 4999, 4125],
    };
    let [heros, infos] = other_books(&reader, (None, &items, None));
    assert_eq!(heros[0].own, Some((String::new(), 0x5C8)));
    assert!(heros[1..].iter().all(|chapter| !chapter.holds()));
    let counts: Vec<usize> = infos.iter().map(|chapter| chapter.leaves.len()).collect();
    assert_eq!(counts, [1, 1, 0, 0, 1, 0, 0]);
}

#[test]
fn the_heros_chapters_take_its_class_and_its_arts_kinds() {
    assert_eq!(class_page(7), (1065, 0x5CC));
    assert_eq!(class_page(9), (1066, 0x5CD));
    assert_eq!(class_mark(6), class_mark(7));
    assert_eq!(class_mark(0), class_mark(1));
    assert!(magic(1) && magic(1019));
    assert!(!magic(51) && !magic(57) && !magic(1000));
}

#[test]
fn unnamed_quest_items_keyed_minus_one_resolve_type_title_and_description() {
    use opensacred_data::text::message;
    let ftl = format!(
        "{} = Water Flask\n{} = A quest flask.\n",
        message("6048"),
        message("9123"),
    );
    let texts = Texts::of(&ftl);
    let items = [book_record(6048, 9123, 0)];
    let quest_items = [(6048, "-1".to_owned())];
    let reader = Reader {
        creature: 2,
        arts: None,
        quest_items: &quest_items,
        books: &[],
    };
    let [heros, _] = other_books(&reader, (Some(&texts), &items, None));
    assert_eq!(heros[4].leaves.len(), 1);
    assert_eq!(heros[4].leaves[0].title, "Water Flask");
    assert_eq!(heros[4].leaves[0].text, "A quest flask.");
}

#[test]
fn page_arrows_emit_questbook_turn_sound_without_click() {
    use opensacred_data::text::message;
    let body_text = "Long quest journal line for multi-page wrapping.";
    let mut ftl = String::new();
    for id in 1..=40_u32 {
        ftl.push_str(&format!("{} = Quest {id}\n", message(&id.to_string())));
    }
    ftl.push_str(&format!("{} = {body_text}\n", message("900")));
    let texts = Texts::of(&ftl);

    let mut book = Book {
        shown: true,
        chapter: 0,
        ..Book::default()
    };
    for id in 1..=40_u32 {
        book.entries.push(Entry {
            quest: id,
            title: Some(id),
            lines: vec![900],
            chapter: 1,
            ..Entry::default()
        });
    }

    let mut measures = Measures::default();
    measures.0.insert((Style::Body, "900".to_owned()), 80);

    let mut world = World::new();
    world.insert_resource(book);
    world.insert_resource(texts);
    world.insert_resource(measures);
    world.insert_resource(UiScale(1.0));
    world.insert_resource(Pointer(None));
    world.insert_resource(ButtonInput::<MouseButton>::default());
    world.init_resource::<Messages<sfx::Play>>();
    world.spawn(Window {
        resolution: (1024, 768).into(),
        ..Window::default()
    });

    // Click next list page (1), previous list page (0), next text page (3), previous text page (2).
    for arrow in [1_usize, 0, 3, 2] {
        let mut buttons = ButtonInput::<MouseButton>::default();
        buttons.press(MouseButton::Left);
        world.insert_resource(buttons);
        world.insert_resource(Pointer(Some(ARROWS[arrow] + Vec2::splat(1.0))));
        world.run_system_cached(click).unwrap();
        let played: Vec<_> = world
            .resource_mut::<Messages<sfx::Play>>()
            .drain()
            .map(|p| (p.sound, p.at, p.rate))
            .collect();
        assert_eq!(
            played,
            [(sfx::Of::Id(TURNS), None, (0.5, sfx::Roll::None))],
            "arrow {arrow}"
        );
    }
}

#[test]
fn clicking_untrackable_9000_side_quest_does_not_track_dirty_or_select_row() {
    use opensacred_data::text::message;
    use opensacred_rules::quests::{Compass, Quests, Target};

    let ftl = format!(
        "{} = Side 154\n{} = Side 9000\n",
        message("154"),
        message("9000")
    );
    let texts = Texts::of(&ftl);

    let mut quests = Quests::default();
    for (quest, cell) in [(154_u32, (10, 10)), (9000_u32, (20, 20))] {
        quests.set_up(quest, &mut |_| true);
        quests.trigger(quest, &mut |_| true);
        quests.write(quest, 0, quest);
        quests.set_chapter(quest, 1);
        quests.set_compass(
            Some(quest),
            Compass {
                target: Target::Cell(cell.0, cell.1),
                radius: 0,
            },
        );
    }
    assert_eq!(quests.tracked(), None);

    let entries = quests.book().to_vec();
    let book = Book {
        shown: true,
        tab: 0,
        chapter: 0,
        entries,
        stale: false,
        ..Book::default()
    };
    let model = Model::of(&book, Some(&texts), &Measures::default());
    let row_of = |quest: u32| {
        model
            .rows
            .iter()
            .enumerate()
            .find_map(|(i, &(y, row, _))| match row {
                Row::Entry(index) if book.entries[index].quest == quest => Some((i, y)),
                _ => None,
            })
            .expect("row present")
    };
    let (row_154, y_154) = row_of(154);
    let (row_9000, y_9000) = row_of(9000);

    let mut world = World::new();
    world.insert_resource(book);
    world.insert_non_send(crate::scripts::Live::for_test_quests(quests));
    world.insert_resource(texts);
    world.insert_resource(Measures::default());
    world.insert_resource(UiScale(1.0));
    world.insert_resource(Pointer(None));
    world.insert_resource(ButtonInput::<MouseButton>::default());
    world.init_resource::<Messages<sfx::Play>>();
    world.spawn(Window {
        resolution: (1024, 768).into(),
        ..Window::default()
    });

    // Right-clicking (or icon-clicking) untrackable quest 9000 leaves stale, selection and tracked unchanged.
    for (button, x) in [
        (MouseButton::Right, LIST.x + BESIDE_ICON + 10.0),
        (MouseButton::Left, LIST.x + 4.0),
    ] {
        let mut buttons = ButtonInput::<MouseButton>::default();
        buttons.press(button);
        world.insert_resource(buttons);
        world.insert_resource(Pointer(Some(Vec2::new(x, y_9000 + 4.0))));
        world.run_system_cached(click).unwrap();
        let book = world.resource::<Book>();
        assert!(!book.stale, "9000 must not dirty the book");
        assert_eq!(
            book.selected.get(&0),
            None,
            "9000 must not select row {row_9000}"
        );
        assert_eq!(
            world.non_send::<crate::scripts::Live>().quests().tracked(),
            None
        );
    }

    // Right-clicking trackable quest 154 tracks it, dirties the book, and selects its row.
    let mut buttons = ButtonInput::<MouseButton>::default();
    buttons.press(MouseButton::Right);
    world.insert_resource(buttons);
    world.insert_resource(Pointer(Some(Vec2::new(
        LIST.x + BESIDE_ICON + 10.0,
        y_154 + 4.0,
    ))));
    world.run_system_cached(click).unwrap();
    let book = world.resource::<Book>();
    assert!(book.stale);
    assert_eq!(book.selected.get(&0), Some(&row_154));
    assert_eq!(
        world.non_send::<crate::scripts::Live>().quests().tracked(),
        Some(154)
    );
}
