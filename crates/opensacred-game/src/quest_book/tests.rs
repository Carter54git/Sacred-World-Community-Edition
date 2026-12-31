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
        class: Some("Seraphim".to_owned()),
        played: played.to_owned(),
        world: "0.03".to_owned(),
        kills: 0,
        rises: 0,
    };
    assert_ne!(at("0:00:34"), at("0:00:35"));
    assert_eq!(at("0:00:34").timeless(), at("0:00:35").timeless());
    assert_eq!(
        at("0:00:34").rows()[1],
        ("UI_STATS_PLAYTIME", "0:00:34".to_owned())
    );
}

#[test]
fn the_circles_model_rocks_by_its_two_sines() {
    assert!(rocked(0.0).angle_between(Quat::IDENTITY) < 1e-6);
    // At a quarter of the turn about x the tilt about x is `-0.2`, and about the up axis
    // `+0.2·sin(0.9142·t)`, applied as `Rx(-about_x) * Ry(+about_up)`.
    let t = std::f32::consts::FRAC_PI_2 / ROCK_X;
    let (about_x, about_up, about_z) = rocked(t).to_euler(EulerRot::XYZ);
    assert!((about_x + ROCK).abs() < 1e-5, "{about_x}");
    assert!(
        (about_up - ROCK * (ROCK_UP * t).sin()).abs() < 1e-5,
        "{about_up}"
    );
    assert!(about_z.abs() < 1e-5);
    // Never more than 0.2 about either.
    for k in 0_u16..200 {
        let (x, up, _) = rocked(f32::from(k) * 0.37).to_euler(EulerRot::XYZ);
        assert!(up.abs() <= ROCK + 1e-5 && x.abs() <= ROCK + 1e-5);
    }
}

#[test]
fn circle_pose_scales_offsets_and_keeps_zero_scale_identity() {
    // `scale == 0.0` stays unscaled identity `1.0` (`0x434270`).
    let zero = crate::drops::Pose {
        turns: [0.5, 0.25, -0.5],
        scale: 0.0,
        offsets: [10.0, -5.0],
    };
    assert_eq!(circle_pose(zero), Transform::IDENTITY);

    // Default missing-record pose (`scale == 1.0`, zero offsets) scales by `2.5`.
    let missing = crate::drops::Pose {
        turns: [0.0; 3],
        scale: 1.0,
        offsets: [0.0; 2],
    };
    let missing_pose = circle_pose(missing);
    assert!((missing_pose.scale - Vec3::splat(MODEL_SCALE)).length() < 1e-5);
    assert!(missing_pose.translation.length() < 1e-5);

    // Non-zero scale scales both linear scale and offsets by `2.5` (`0x434270`).
    let pose = crate::drops::Pose {
        turns: [0.3, -0.4, 0.2],
        scale: 2.0,
        offsets: [4.0, -6.0],
    };
    let base = crate::backpack::posed(Vec3::ZERO, pose);
    let scaled = circle_pose(pose);
    assert!((scaled.scale - base.scale * MODEL_SCALE).length() < 1e-5);
    assert!((scaled.translation - base.translation * MODEL_SCALE).length() < 1e-5);
    assert!(scaled.translation.length() > 1.0);
}

#[test]
fn a_latest_foes_portrait_asks_its_tooltip_over_its_upper_16_rows() {
    // Latest foes header and rows (`0x6DDCC0`, seen): title at (550, 167), headers at y 191,
    // first row at y 210: hitbox from 208 to 224 and x 550 to 574, edges inclusive.
    assert_eq!(LATEST_TITLE.1, Vec2::new(550.0, 167.0));
    assert_eq!(LATEST_HEADER_Y, 191.0);
    let hit = foe_under(Vec2::new(550.0, 208.0), 2);
    assert_eq!(hit, Some((0, 210.0)));
    assert_eq!(foe_under(Vec2::new(574.0, 224.0), 2), Some((0, 210.0)));
    assert_eq!(foe_under(Vec2::new(549.0, 215.0), 2), None);
    assert_eq!(foe_under(Vec2::new(575.0, 215.0), 2), None);
    assert_eq!(foe_under(Vec2::new(560.0, 207.0), 2), None);
    assert_eq!(foe_under(Vec2::new(560.0, 225.0), 2), None);
    // Tooltip top-left sits at (598, 216) for row 0.
    let (_, y) = hit.unwrap();
    assert_eq!(FOE_TIP_AT + Vec2::new(0.0, y), Vec2::new(598.0, 216.0));
    // The second row 24 below; a row the tab does not list asks none.
    assert_eq!(foe_under(Vec2::new(560.0, 240.0), 2), Some((1, 234.0)));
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
    assert_eq!(
        heros[0].own,
        Some(OwnPage {
            title: String::new(),
            text: String::new(),
            picture: 0x5C8,
        })
    );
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
    let model = Model::of(&book, Some(&texts), &Measures::default(), None);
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
    world.insert_resource(crate::scripts::ScriptState::for_test_quests(quests));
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
            book.selected.get(&(0, 0)),
            None,
            "9000 must not select row {row_9000}"
        );
        assert_eq!(
            world
                .resource::<crate::scripts::ScriptState>()
                .quests()
                .tracked(),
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
    assert_eq!(book.selected.get(&(0, 0)), Some(&row_154));
    assert_eq!(
        world
            .resource::<crate::scripts::ScriptState>()
            .quests()
            .tracked(),
        Some(154)
    );
}

#[test]
fn toggle_and_click_are_blocked_by_covering_modals_and_esc_menu() {
    use opensacred_data::text::message;
    use opensacred_rules::quests::{Compass, Quests, Target};

    let ftl = format!("{} = Side 154\n", message("154"));
    let texts = Texts::of(&ftl);
    let mut quests = Quests::default();
    quests.set_up(154, &mut |_| true);
    quests.trigger(154, &mut |_| true);
    quests.write(154, 0, 154);
    quests.set_chapter(154, 1);
    quests.set_compass(
        Some(154),
        Compass {
            target: Target::Cell(10, 10),
            radius: 0,
        },
    );
    let entries = quests.book().to_vec();
    let probe_book = Book {
        shown: true,
        tab: 0,
        chapter: 0,
        entries: entries.clone(),
        stale: false,
        ..Book::default()
    };
    let model = Model::of(&probe_book, Some(&texts), &Measures::default(), None);
    let y_154 = model
        .rows
        .iter()
        .find_map(|&(y, row, _)| match row {
            Row::Entry(_) => Some(y),
            _ => None,
        })
        .expect("entry row present");

    let base_app = || {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .init_state::<crate::pause::Play>()
            .init_state::<crate::pause::Exporting>()
            .init_resource::<crate::controls::Controls>()
            .init_resource::<crate::inventory::Shown>()
            .init_resource::<crate::world_map::Map>()
            .init_resource::<Measures>()
            .insert_resource(Texts::of(&ftl))
            .insert_resource(UiImages::for_test_entries(&[(
                usize::try_from(bar::BOOK_BUTTON.0).unwrap(),
                [0, 0, 34, 34],
                [false; 2],
            )]))
            .insert_resource(Book {
                shown: true,
                tab: 0,
                chapter: 0,
                entries: entries.clone(),
                stale: false,
                ..Book::default()
            })
            .insert_resource(UiScale(1.0))
            .insert_resource(Pointer(None))
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .add_message::<sfx::Play>();
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..Window::default()
        });
        app.update();
        app
    };

    // Sanity check: without a covering modal, Esc closes the book and consumes Escape.
    {
        let mut app = base_app();
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::Escape);
        app.insert_resource(keys);
        app.world_mut().run_system_cached(toggle).unwrap();
        assert!(!app.world().resource::<Book>().shown);
        assert!(
            !app.world()
                .resource::<ButtonInput<KeyCode>>()
                .just_pressed(KeyCode::Escape)
        );
    }

    let check_blocked = |name: &str, setup: fn(&mut App)| {
        let mut app = base_app();
        setup(&mut app);

        // L and Esc leave the book open and leave keys unconsumed.
        for code in [KeyCode::KeyL, KeyCode::Escape] {
            let mut keys = ButtonInput::<KeyCode>::default();
            keys.press(code);
            app.insert_resource(keys);
            app.insert_resource(ButtonInput::<MouseButton>::default());
            app.insert_resource(Pointer(None));
            app.world_mut().run_system_cached(toggle).unwrap();
            assert!(app.world().resource::<Book>().shown, "{name}: {code:?}");
            assert!(
                app.world()
                    .resource::<ButtonInput<KeyCode>>()
                    .just_pressed(code),
                "{name}: {code:?} must remain unconsumed"
            );
        }

        // Clicking UI_TB_BOOK leaves the book open.
        app.insert_resource(ButtonInput::<KeyCode>::default());
        let mut buttons = ButtonInput::<MouseButton>::default();
        buttons.press(MouseButton::Left);
        app.insert_resource(buttons);
        app.insert_resource(Pointer(Some(bar::BOOK_BUTTON.1 + Vec2::splat(10.0))));
        app.world_mut().run_system_cached(toggle).unwrap();
        assert!(app.world().resource::<Book>().shown, "{name}: UI_TB_BOOK");

        // Clicking tabs, close button, and rows leaves tab, shown, and selection unchanged.
        for point in [
            Vec2::new(TAB_X + TAB_STEP + 10.0, TAB_Y + 10.0),
            CLOSE.1 + Vec2::splat(10.0),
            Vec2::new(LIST.x + BESIDE_ICON + 10.0, y_154 + 4.0),
        ] {
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Left);
            app.insert_resource(buttons);
            app.insert_resource(Pointer(Some(point)));
            app.world_mut().run_system_cached(click).unwrap();
            let book = app.world().resource::<Book>();
            assert!(book.shown, "{name}: click at {point:?}");
            assert_eq!(book.tab, 0, "{name}: click at {point:?}");
            assert!(book.selected.is_empty(), "{name}: click at {point:?}");
        }
    };

    check_blocked("esc_menu", |app| {
        app.world_mut().spawn(crate::esc_menu::Window);
    });
    check_blocked("saves_window", |app| {
        app.insert_resource(crate::saves_window::Listing::for_test());
    });
    check_blocked("options", |app| {
        app.insert_resource(crate::options::Draft::of(
            crate::settings::Settings::default(),
        ));
    });
    check_blocked("busy", |app| {
        app.insert_resource(crate::pause::Busy(true));
    });
    check_blocked("exporting", |app| {
        app.world_mut()
            .resource_mut::<NextState<crate::pause::Exporting>>()
            .set(crate::pause::Exporting::Shown);
        app.update();
    });
    check_blocked("purchase", |app| {
        app.insert_resource(crate::purchase::Asking {
            ask: crate::purchase::Ask::Sell,
            price: 10,
        });
    });
    check_blocked("paused", |app| {
        app.world_mut()
            .resource_mut::<NextState<crate::pause::Play>>()
            .set(crate::pause::Play::Paused);
        app.update();
    });
    check_blocked("halt", |app| {
        app.insert_resource(crate::pause::Halt::for_test_held());
    });
    check_blocked("stables", |app| {
        let opened = crate::stables::opened(app.world_mut(), None, None);
        app.insert_resource(opened);
    });
}

#[test]
fn rebuild_clamps_page_and_selection_resets_text_page_and_clamps_arrows() {
    use opensacred_rules::quests::Quests;

    let make_live = |count: u32| {
        let mut quests = Quests::default();
        for q in 150..(150 + count) {
            quests.set_up(q, &mut |_| true);
            quests.trigger(q, &mut |_| true);
            quests.write(q, 0, q);
            quests.set_chapter(q, 1);
        }
        crate::scripts::ScriptState::for_test_quests(quests)
    };

    // Build a 2-page chapter (20 side quests exceed PAGE_DEPTH = 334 -> 2 pages).
    let mut world = World::new();
    world.init_resource::<Measures>();
    world.init_resource::<Messages<sfx::Play>>();
    world.insert_resource(make_live(20));
    let mut book = Book {
        shown: true,
        tab: 0,
        chapter: 0,
        stale: true,
        ..Book::default()
    };
    world.insert_resource(book);
    world.run_system_cached(build).unwrap();
    {
        let book = world.resource::<Book>();
        let model = Model::of(book, None, &Measures::default(), None);
        assert!(model.pages.len() >= 2);
    }

    // Select page 1, row 4, text_page 2, then shrink to 2 quests (1 page of 3 rows incl. ornament).
    {
        let mut book = world.resource_mut::<Book>();
        book.page = 1;
        book.selected.insert((0, 1), 4);
        book.text_page = 2;
        book.stale = true;
    }
    world.insert_resource(make_live(2));
    world.run_system_cached(build).unwrap();
    {
        let book = world.resource::<Book>();
        assert_eq!(book.page, 0);
        assert_eq!(book.selected(0), 0);
        assert_eq!(book.text_page, 0);
    }

    // In-bounds page 0 / row 1 survives rebuild while text_page still resets to 0.
    {
        let mut book = world.resource_mut::<Book>();
        book.page = 0;
        book.selected.insert((0, 0), 1);
        book.text_page = 2;
        book.stale = true;
    }
    world.run_system_cached(build).unwrap();
    {
        let book = world.resource::<Book>();
        assert_eq!(book.page, 0);
        assert_eq!(book.selected(0), 1);
        assert_eq!(book.text_page, 0);
    }

    // Even with stale unclamped indices on a 1-page / 1-text-page model, arrows stay hidden.
    book = Book {
        shown: true,
        tab: 0,
        chapter: 0,
        page: 1,
        text_page: 2,
        entries: vec![entry(150, 1), entry(151, 1)],
        ..Book::default()
    };
    let model = Model::of(&book, None, &Measures::default(), None);
    assert_eq!(model.pages.len(), 1);
    assert_eq!(model.text_pages, 1);
    for arrow in 0..4 {
        assert!(!arrow_shown(&book, &model, arrow), "arrow {arrow}");
    }
    let clamped_page = book.page.min(model.pages.len().saturating_sub(1));
    assert_eq!(
        format!("{}/{}", clamped_page + 1, model.pages.len().max(1)),
        "1/1"
    );
}

#[test]
fn list_row_selection_is_isolated_per_chapter() {
    let entries = vec![
        entry(150, 1),
        entry(151, 1),
        entry(152, 1),
        entry(160, 2),
        entry(161, 2),
        entry(162, 2),
    ];
    let book = Book {
        shown: true,
        tab: 0,
        chapter: 0,
        entries,
        ..Book::default()
    };
    let model = Model::of(&book, None, &Measures::default(), None);
    let y_row3 = model.rows[3].0;
    let mark1 = mark_at(1, book.shifts[1]) + Vec2::splat(10.0);
    let mark0 = mark_at(0, book.shifts[0]) + Vec2::splat(10.0);

    let mut world = World::new();
    world.insert_resource(book);
    world.insert_resource(Measures::default());
    world.insert_resource(UiScale(1.0));
    world.insert_resource(Pointer(None));
    world.insert_resource(ButtonInput::<MouseButton>::default());
    world.init_resource::<Messages<sfx::Play>>();
    world.spawn(Window {
        resolution: (1024, 768).into(),
        ..Window::default()
    });

    let click_at = |world: &mut World, at: Vec2| {
        let mut buttons = ButtonInput::<MouseButton>::default();
        buttons.press(MouseButton::Left);
        world.insert_resource(buttons);
        world.insert_resource(Pointer(Some(at)));
        world.run_system_cached(click).unwrap();
    };

    // Select row 3 in chapter 0 page 0.
    click_at(
        &mut world,
        Vec2::new(LIST.x + BESIDE_ICON + 10.0, y_row3 + 4.0),
    );
    assert_eq!(world.resource::<Book>().selected(0), 3);

    // Switch to chapter 1: selection must start at 0, not inherit chapter 0's row 3.
    click_at(&mut world, mark1);
    assert_eq!(world.resource::<Book>().chapter, 1);
    assert_eq!(world.resource::<Book>().selected(0), 0);

    // Returning to chapter 0 preserves chapter 0's own row 3 selection.
    click_at(&mut world, mark0);
    assert_eq!(world.resource::<Book>().chapter, 0);
    assert_eq!(world.resource::<Book>().selected(0), 3);
}

#[test]
fn foe_tip_refreshes_when_kills_latest_shifts_under_hovered_row() {
    use opensacred_data::text::message;

    let ftl = format!("{} = Goblin\n{} = Wolf\n", message("76"), message("40"));
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Font>()
        .insert_resource(Texts::of(&ftl))
        .insert_resource(Book {
            shown: true,
            tab: TABS - 1,
            ..Book::default()
        })
        .insert_resource(UiScale(1.0))
        .insert_resource(Pointer(Some(Vec2::new(560.0, 215.0))))
        .add_systems(Update, foe_tip);
    app.world_mut().spawn(Window {
        resolution: (1024, 768).into(),
        ..Window::default()
    });

    let mut kills = crate::statistics::Kills::default();
    let foe = |creature: u32| crate::statistics::Foe {
        creature,
        level: 1,
        health: 10,
        ..Default::default()
    };
    kills.record(foe(76), (50, 50));
    app.insert_resource(kills);
    app.update();

    let tip_spans = |world: &mut World| -> (Vec<Entity>, Vec<String>) {
        let tips = world
            .query_filtered::<Entity, With<FoeTip>>()
            .iter(world)
            .collect();
        let spans = world
            .query::<&TextSpan>()
            .iter(world)
            .map(|span| span.0.clone())
            .collect();
        (tips, spans)
    };
    let (tips_before, spans_before) = tip_spans(app.world_mut());
    assert_eq!(tips_before.len(), 1);
    assert_eq!(spans_before, vec!["Goblin".to_owned()]);

    // Recording creature 40 shifts row 0 under the steady pointer from 76 to 40.
    app.world_mut()
        .resource_mut::<crate::statistics::Kills>()
        .record(foe(40), (50, 50));
    app.update();
    let (tips_after, spans_after) = tip_spans(app.world_mut());
    assert_eq!(tips_after.len(), 1);
    assert_ne!(tips_after[0], tips_before[0]);
    assert_eq!(spans_after, vec!["Wolf".to_owned()]);
}

#[test]
fn stats_block_omits_character_row_when_no_local_hero_exists() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Font>();
    let tally = opensacred_rules::statistics::Tally {
        kills: 7,
        rises: 2,
        played: 65.0,
    };
    let stats = Stats::of(None, None, &tally, (3, 100));
    assert_eq!(stats.rows().len(), 4);
    assert_eq!(stats.rows()[0].0, "UI_STATS_PLAYTIME");

    let root = app.world_mut().spawn_empty().id();
    app.world_mut()
        .resource_scope(|world, assets: Mut<AssetServer>| {
            let mut commands = world.commands();
            stats_block(&mut commands, root, (&assets, None), &stats);
        });
    app.world_mut().flush();

    let mut labels = app.world_mut().query::<(&Text, &Node)>();
    let entries: Vec<(String, Val)> = labels
        .iter(app.world())
        .map(|(text, node)| (text.0.clone(), node.top))
        .collect();
    assert!(
        !entries.iter().any(|(text, _)| text == "UI_STATS_CHARACTER"),
        "character row must be omitted when no hero exists: {entries:?}"
    );
    let expected_row0_top = Val::Px(STATS_AT.y + STATS_FIRST + Style::Body.drop());
    assert!(
        entries
            .iter()
            .any(|(text, top)| text == "UI_STATS_PLAYTIME" && *top == expected_row0_top),
        "UI_STATS_PLAYTIME must shift up to row 0: {entries:?}"
    );
    assert_eq!(
        app.world_mut()
            .query_filtered::<Entity, With<Played>>()
            .iter(app.world())
            .count(),
        1
    );
}

#[test]
fn model_reads_art_icon_height_from_ui_images() {
    let icon = 42_u32;
    let leaf = Leaf {
        title: "Art".to_owned(),
        text: "Description".to_owned(),
        picture: Picture::Icon(icon),
    };
    let book = Book {
        shown: true,
        tab: 1,
        chapter: 2,
        others: [
            vec![
                Chapter::default(),
                Chapter::default(),
                Chapter {
                    leaves: vec![leaf],
                    own: None,
                },
            ],
            Vec::new(),
        ],
        ..Book::default()
    };
    let mut measures = Measures::default();
    measures.0.insert((Style::Title, "Art".to_owned()), 1);
    measures
        .0
        .insert((Style::Body, "Description".to_owned()), 20);

    let icon_index = usize::try_from(icon).unwrap();
    let images_64 = UiImages::for_test_entries(&[(icon_index, [0, 0, 64, 64], [false; 2])]);
    let images_128 = UiImages::for_test_entries(&[(icon_index, [0, 0, 64, 128], [false; 2])]);
    let model_64 = Model::of(&book, None, &measures, Some(&images_64));
    let model_128 = Model::of(&book, None, &measures, Some(&images_128));

    let (_, body_height) = body(1);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "small non-negative test line count"
    )]
    let expected_128 =
        ((body_height - 128.0 - ICON_BELOW).max(0.0) / Style::Body.line()).floor() as usize;
    assert_eq!(model_128.first, expected_128);
    assert_eq!(model_64.first - model_128.first, 3);
    assert!(model_128.text_pages >= model_64.text_pages);
}

#[test]
fn foe_tip_displays_custom_name_over_creature_type() {
    use opensacred_data::text::{message, sacred_hash};

    let ftl = format!(
        "{} = Goblin\n{} = Boss Custom\n",
        message("76"),
        message("BOSS_CUSTOM"),
    );
    let mut kills = crate::statistics::Kills::default();
    kills.record(
        crate::statistics::Foe {
            creature: 76,
            name: sacred_hash(b"BOSS_CUSTOM"),
            level: 4,
            health: 100,
            ..Default::default()
        },
        (70, 30),
    );
    kills.record(
        crate::statistics::Foe {
            creature: 76,
            name: 0,
            level: 2,
            health: 50,
            ..Default::default()
        },
        (80, 20),
    );

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Font>()
        .insert_resource(Book {
            shown: true,
            tab: TABS - 1,
            ..Book::default()
        })
        .insert_resource(kills)
        .insert_resource(Texts::of(&ftl))
        .insert_resource(UiScale(1.0))
        .insert_resource(Pointer(None))
        .add_systems(Update, foe_tip);
    app.world_mut().spawn(Window {
        resolution: (1024, 768).into(),
        ..Window::default()
    });

    let tip_text = |app: &mut App| -> Vec<String> {
        app.world_mut()
            .query::<&TextSpan>()
            .iter(app.world())
            .map(|span| span.0.clone())
            .collect()
    };

    // Row 0 is the latest kill (`name == 0`), which falls back to creature type 76 ("Goblin").
    let at = |row: u8| {
        Vec2::new(
            (FOE_TIP_X[0] + FOE_TIP_X[1]) / 2.0,
            LATEST_ROWS + STATS_ROW * f32::from(row) + (FOE_TIP_Y[0] + FOE_TIP_Y[1]) / 2.0,
        )
    };
    app.insert_resource(Pointer(Some(at(0))));
    app.update();
    assert_eq!(tip_text(&mut app), ["Goblin"]);

    // Row 1 has the same creature type (76) with a custom `sdk_REFKEY` name ("Boss Custom").
    app.insert_resource(Pointer(Some(at(1))));
    app.update();
    assert_eq!(tip_text(&mut app), ["Boss Custom"]);
}

#[test]
fn main_tab_tooltip_is_borderless_and_anchored_top_left() {
    use opensacred_data::text::message;

    let ftl = format!("{} = Hero\n", message(TAB_TIPS[1]));
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Font>()
        .insert_resource(Book {
            shown: true,
            tab: 0,
            ..Book::default()
        })
        .insert_resource(Texts::of(&ftl))
        .insert_resource(UiScale(1.0))
        .insert_resource(Pointer(Some(tab_at(1, 0) + Vec2::splat(10.0))))
        .add_systems(Update, tooltip);
    app.world_mut().spawn(Window {
        resolution: (1024, 768).into(),
        ..Window::default()
    });

    // Advance past `TIP_AFTER` (1/3 s) so the tooltip spawns on tab 1 at `(236, 96)`.
    app.update();
    app.world_mut()
        .resource_mut::<Time<Real>>()
        .advance_by(std::time::Duration::from_millis(400));
    app.update();

    let roots: Vec<Entity> = app
        .world_mut()
        .query_filtered::<Entity, With<TipRoot>>()
        .iter(app.world())
        .collect();
    assert_eq!(roots.len(), 1);
    let root_children = app
        .world()
        .get::<Children>(roots[0])
        .expect("TipRoot has panel child");
    assert_eq!(root_children.len(), 1);
    let panel = root_children[0];
    // Borderless (`0x20B`): only the single text body child, zero border `ImageNode` children.
    let panel_children = app
        .world()
        .get::<Children>(panel)
        .expect("panel has body child");
    assert_eq!(panel_children.len(), 1);
    let image_children = panel_children
        .iter()
        .filter(|&child| app.world().get::<ImageNode>(child).is_some())
        .count();
    assert_eq!(image_children, 0);

    // Seed layout size and run `centre_tips`: top-left lands at `(268, 96)`, not centred `(244, 84)`.
    app.world_mut().entity_mut(panel).insert(ComputedNode {
        unrounded_size: Vec2::new(48.0, 24.0),
        size: Vec2::new(48.0, 24.0),
        inverse_scale_factor: 1.0,
        ..ComputedNode::DEFAULT
    });
    crate::tooltip::run_centre_tips(app.world_mut());
    let node = app.world().get::<Node>(panel).expect("panel Node");
    assert_eq!((node.left, node.top), (Val::Px(268.0), Val::Px(96.0)));
    assert_eq!(
        app.world().get::<Visibility>(panel),
        Some(&Visibility::Inherited)
    );
}

#[test]
fn hero_class_chapter_shows_class_title_on_both_pages_justifies_text_and_places_picture() {
    use opensacred_data::text::message;

    // `0x6AF250` class title mapping across all hero types and fallbacks.
    for (creature, expected) in [
        (1, "9010"),
        (2, "9011"),
        (3, "9012"),
        (4, "9013"),
        (5, "9014"),
        (6, "9015"),
        (7, "9015"),
        (8, "9017"),
        (9, "9016"),
        (0, "9016"),
        (10, "9016"),
    ] {
        assert_eq!(class_title(creature), expected, "creature {creature}");
        assert_eq!(chapter_title(1, 0, creature), Some(expected));
    }

    let ftl = format!(
        "{} = Gladiator\n{} = A fierce warrior of Ancaria.\n",
        message("9010"),
        message("1061"),
    );
    let texts = Texts::of(&ftl);
    let reader = Reader {
        creature: 1,
        arts: None,
        quest_items: &[],
        books: &[],
    };
    let others = other_books(&reader, (Some(&texts), &[], None));
    let book = Book {
        shown: true,
        tab: 1,
        chapter: 0,
        others,
        ..Book::default()
    };
    let model = Model::of(&book, Some(&texts), &Measures::default(), None);
    assert_eq!(model.title, "Gladiator");
    assert_eq!(model.title_lines, 1);
    assert_eq!(body(model.title_lines).0, 204.0);

    // Run `show` and verify left title, right title, justified left-page text, and picture at y 204.
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Font>()
        .init_asset::<Image>()
        .init_asset::<crate::choice::Layer>()
        .insert_resource(book)
        .insert_resource(texts)
        .init_resource::<UiImages>()
        .init_resource::<Measures>()
        .init_resource::<crate::minimap::Minimaps>()
        .init_resource::<crate::explored::MapSectors>()
        .init_resource::<Pointed>()
        .insert_resource(UiScale(1.0))
        .insert_resource(Pointer(None))
        .add_systems(Update, show);
    app.world_mut().spawn(Window {
        resolution: (1024, 768).into(),
        ..Window::default()
    });
    app.update();

    let mut titles = Vec::new();
    let mut class_justify = None;
    let mut query = app.world_mut().query::<(&Text, &TextLayout, &Node)>();
    for (text, layout, node) in query.iter(app.world()) {
        if text.0 == "Gladiator" {
            titles.push((node.left, layout.justify));
        }
        if text.0 == "A fierce warrior of Ancaria." {
            class_justify = Some(layout.justify);
        }
    }
    assert_eq!(
        titles.len(),
        2,
        "class title must appear on both left and right pages: {titles:?}"
    );
    assert!(
        titles
            .iter()
            .any(|&(left, _)| left == Val::Px(LEFT_TITLE.min.x))
            && titles
                .iter()
                .any(|&(left, _)| left == Val::Px(RIGHT_TITLE.x)),
        "expected left and right page title positions: {titles:?}"
    );
    assert_eq!(
        class_justify,
        Some(Justify::Justified),
        "non-list chapter text must be justified (0x500)"
    );
    let picture_top = app
        .world_mut()
        .query::<(&ImageNode, &Node)>()
        .iter(app.world())
        .find_map(|(_, node)| {
            (node.width == Val::Px(CLASS_PICTURE) && node.height == Val::Px(CLASS_PICTURE))
                .then_some(node.top)
        });
    assert_eq!(picture_top, Some(Val::Px(204.0)));
}

#[test]
fn tab_clicks_sound_only_on_change_and_rebuild_on_tab_3() {
    use opensacred_rules::quests::Quests;

    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        bevy::state::app::StatesPlugin,
    ))
    .init_state::<crate::pause::Play>()
    .init_state::<crate::pause::Exporting>()
    .init_resource::<Measures>()
    .init_resource::<UiImages>()
    .insert_resource(Book {
        shown: true,
        tab: 0,
        stale: false,
        ..Book::default()
    })
    .insert_resource(UiScale(1.0))
    .insert_resource(Pointer(None))
    .init_resource::<ButtonInput<MouseButton>>()
    .add_message::<sfx::Play>()
    .add_systems(Update, (click, build).chain());
    app.world_mut()
        .insert_resource(crate::scripts::ScriptState::for_test_quests(
            Quests::default(),
        ));
    app.world_mut().spawn(Window {
        resolution: (1024, 768).into(),
        ..Window::default()
    });

    let click_tab = |app: &mut App, target: usize| -> usize {
        let current = app.world().resource::<Book>().tab;
        let corner = tab_at(target, current);
        app.insert_resource(Pointer(Some(corner + Vec2::splat(4.0))));
        let mut buttons = ButtonInput::<MouseButton>::default();
        buttons.press(MouseButton::Left);
        app.insert_resource(buttons);
        app.world_mut()
            .resource_mut::<Messages<sfx::Play>>()
            .clear();
        app.update();
        app.world_mut()
            .resource_mut::<Messages<sfx::Play>>()
            .drain()
            .filter(|play| matches!(play.sound, sfx::Of::Id(TURNS)))
            .count()
    };

    // Switch 0 -> 3: tab-switch sound + rebuild sound = 2 x TURNS.
    assert_eq!(click_tab(&mut app, 3), 2);
    assert_eq!(app.world().resource::<Book>().tab, 3);
    // Re-click tab 3: no switch sound, rebuild sound only = 1 x TURNS.
    assert_eq!(click_tab(&mut app, 3), 1);
    assert_eq!(app.world().resource::<Book>().tab, 3);
    // Switch 3 -> 0: 2 x TURNS.
    assert_eq!(click_tab(&mut app, 0), 2);
    assert_eq!(app.world().resource::<Book>().tab, 0);
    // Re-click tab 0: 1 x TURNS.
    assert_eq!(click_tab(&mut app, 0), 1);
}

#[test]
fn hero_book_rebuilds_when_hero_creature_changes_while_open() {
    use opensacred_data::text::message;
    use opensacred_rules::quests::Quests;

    let ftl = format!(
        "{} = Vampiress\n{} = Dwarf\n",
        message("9015"),
        message("9017"),
    );
    let mut hero = crate::hero::Hero::new(
        String::new(),
        [String::new(), String::new(), String::new()],
        Vec3::ZERO,
    );
    hero.creature = 6;

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .insert_resource(hero)
        .insert_resource(Texts::of(&ftl))
        .init_resource::<Measures>()
        .init_resource::<UiImages>()
        .insert_resource(Book {
            shown: true,
            tab: 1,
            stale: true,
            ..Book::default()
        })
        .add_message::<sfx::Play>()
        .add_systems(Update, build);
    app.world_mut()
        .insert_resource(crate::scripts::ScriptState::for_test_quests(
            Quests::default(),
        ));

    let turns = |app: &mut App| -> usize {
        app.world_mut()
            .resource_mut::<Messages<sfx::Play>>()
            .drain()
            .filter(|play| matches!(play.sound, sfx::Of::Id(TURNS)))
            .count()
    };

    // Initial build records creature 6 and plays TURNS once.
    app.update();
    assert_eq!(turns(&mut app), 1);
    assert_eq!(app.world().resource::<Book>().built_creature, Some(6));
    assert_eq!(
        app.world().resource::<Book>().others[0][0]
            .own
            .as_ref()
            .map(|own| (own.title.as_str(), own.picture)),
        Some(("Vampiress", 0x5CC))
    );

    // Same creature on next tick: no rebuild, no sound.
    app.update();
    assert_eq!(turns(&mut app), 0);

    // Vampiress day (6) -> night (7) while open on tab 1: rebuilds and plays TURNS (`0x6B3E20`).
    app.world_mut().resource_mut::<crate::hero::Hero>().creature = 7;
    app.update();
    assert_eq!(turns(&mut app), 1);
    assert_eq!(app.world().resource::<Book>().built_creature, Some(7));

    // Switching to Dwarf (8) while open on tab 1 updates class page title and picture.
    app.world_mut().resource_mut::<crate::hero::Hero>().creature = 8;
    app.update();
    assert_eq!(turns(&mut app), 1);
    assert_eq!(
        app.world().resource::<Book>().others[0][0]
            .own
            .as_ref()
            .map(|own| (own.title.as_str(), own.picture)),
        Some(("Dwarf", 0x5CE))
    );
}

#[test]
fn statistics_foes_headers_disable_wrapping_and_stay_centred() {
    use opensacred_data::text::message;

    let ftl = format!(
        "{} = Level\n{} = Highest level\n",
        message("LOG_1070"),
        message("UI_STATS_MAX_LEVEL"),
    );
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Font>()
        .init_asset::<Image>()
        .init_asset::<crate::choice::Layer>()
        .insert_resource(Book {
            shown: true,
            tab: TABS - 1,
            ..Book::default()
        })
        .insert_resource(Texts::of(&ftl))
        .init_resource::<UiImages>()
        .init_resource::<Measures>()
        .init_resource::<crate::minimap::Minimaps>()
        .init_resource::<crate::explored::MapSectors>()
        .init_resource::<Pointed>()
        .init_resource::<crate::statistics::Tally>()
        .init_resource::<crate::statistics::Kills>()
        .insert_resource(UiScale(1.0))
        .insert_resource(Pointer(None))
        .add_systems(Update, show);
    app.world_mut().spawn(Window {
        resolution: (1024, 768).into(),
        ..Window::default()
    });
    app.update();

    let mut checked = 0;
    let mut headers = app.world_mut().query::<(&Text, &TextLayout, &ChildOf)>();
    for (text, layout, parent) in headers.iter(app.world()) {
        let expected_centre = match text.0.as_str() {
            "Level" => 615.0,
            "Highest level" => 625.0,
            _ => continue,
        };
        assert_eq!(layout.linebreak, LineBreak::NoWrap, "{}", text.0);
        assert_eq!(layout.justify, Justify::Center, "{}", text.0);
        let container = app
            .world()
            .get::<Node>(parent.parent())
            .expect("header container Node");
        assert_eq!(container.justify_content, JustifyContent::Center);
        assert_eq!(container.width, Val::Px(80.0));
        assert_eq!(container.left, Val::Px(expected_centre - 40.0));
        checked += 1;
    }
    assert_eq!(checked, 2);
}
