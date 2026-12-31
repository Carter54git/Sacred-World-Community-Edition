use super::*;

/// The channel's record of a creature of the type `creature` killed.
fn death(events: &mut Events, creature: u32) {
    events.push(
        Kind::Fight,
        "death",
        1.0,
        json!({ "creature": "5v0", "type": creature, "level": 3, "killed": true }),
    );
}

/// The channel's record of the sector `x, y` spawned.
fn spawned(events: &mut Events, x: u32, y: u32) {
    events.push(Kind::Streaming, "spawned", 1.0, json!({ "sector": [x, y] }));
}

#[test]
fn the_counting_reads_the_kills_and_the_sectors_from_its_turning_on() {
    let mut events = Events::default();
    events.turn(&[Kind::Fight], true);
    death(&mut events, 9);
    let mut coverage = Coverage::default();
    coverage.turn(true, &mut events);
    // The channel takes the kinds the categories read.
    assert!(events.takes(Kind::Streaming));
    death(&mut events, 76);
    death(&mut events, 76);
    spawned(&mut events, 50, 44);
    events.push(Kind::Fight, "strike", 1.0, json!({ "attacker": "1v0" }));
    coverage.read(&events);
    assert_eq!(
        coverage.run,
        BTreeMap::from([
            (Category::Creatures, BTreeSet::from(["76".to_owned()])),
            (Category::Sectors, BTreeSet::from(["50,44".to_owned()])),
        ])
    );
    // A read reads each event once; the counts stay as the counting stops.
    spawned(&mut events, 51, 44);
    coverage.read(&events);
    coverage.turn(false, &mut events);
    assert!(!coverage.on);
    assert_eq!(coverage.run[&Category::Sectors].len(), 2);
}

#[test]
fn the_report_counts_the_run_of_all_less_the_excluded() {
    let every = BTreeMap::from([
        (
            Category::Creatures,
            BTreeSet::from(["1".to_owned(), "2".to_owned(), "3".to_owned()]),
        ),
        (
            Category::Sectors,
            BTreeSet::from(["1,1".to_owned(), "1,2".to_owned()]),
        ),
    ]);
    let excluded = [Excluded {
        category: Category::Creatures,
        id: "3".into(),
        reason: "no script makes it".into(),
    }];
    let coverage = Coverage {
        on: true,
        // An id the tables do not name is not counted.
        run: BTreeMap::from([(
            Category::Creatures,
            BTreeSet::from(["1".to_owned(), "9".to_owned()]),
        )]),
        next: 0,
    };
    let report = Report::of(coverage.on, &coverage.run, &every, &excluded);
    assert_eq!(
        report.lines(),
        [
            "coverage on",
            "creatures: 1 / 2 run, 1 excluded",
            "  not run: 2",
            "sectors: 0 / 2 run, 0 excluded",
            "  not run: 1,1 1,2",
            // A category of no ids in the tables is told, with none.
            "arts: 0 / 0 run, 0 excluded",
            "effects: 0 / 0 run, 0 excluded",
            "kinds: 0 / 0 run, 0 excluded",
            "slots: 0 / 0 run, 0 excluded",
            "windows: 0 / 0 run, 0 excluded",
            "functions: 0 / 0 run, 0 excluded",
            "clips: 0 / 0 run, 0 excluded",
            "quests: 0 / 0 run, 0 excluded",
            "sounds: 0 / 0 run, 0 excluded",
            "skills: 0 / 0 run, 0 excluded",
            "sets: 0 / 0 run, 0 excluded",
            "items: 0 / 0 run, 0 excluded",
        ]
    );
    let mut json = report.json();
    json["categories"].as_array_mut().unwrap().truncate(2);
    assert_eq!(
        json,
        json!({
            "on": true,
            "categories": [
                {
                    "category": "creatures", "run": ["1"], "all": 2, "not_run": ["2"],
                    "excluded": [{ "id": "3", "reason": "no script makes it" }],
                },
                {
                    "category": "sectors", "run": [], "all": 2, "not_run": ["1,1", "1,2"],
                    "excluded": [],
                },
            ],
        })
    );
}

#[test]
fn the_arts_the_items_the_windows_and_the_functions_are_read_from_their_events() {
    let mut events = Events::default();
    let mut coverage = Coverage::default();
    coverage.turn(true, &mut events);
    assert!(READ.iter().all(|&kind| events.takes(kind)));
    let made = |art| json!({ "maker": "5v0", "type": null, "art": art, "level": 1 });
    events.push(Kind::Art, "made", 1.0, made(1032));
    events.push(Kind::Art, "made", 1.0, made(12));
    let given = |effect| json!({ "creature": "5v0", "type": 76, "effect": effect });
    events.push(Kind::Effect, "given", 1.0, given(13));
    events.push(Kind::Effect, "given", 1.0, given(31));
    events.push(
        Kind::Item,
        "picked",
        1.0,
        json!({ "item": 5, "category": 40 }),
    );
    // A kind not known, before the drops' tables are read, is not counted.
    events.push(
        Kind::Item,
        "used",
        1.0,
        json!({ "item": 6, "category": null }),
    );
    events.push(
        Kind::Item,
        "worn",
        1.0,
        json!({ "item": 7, "category": 3, "slot": 4 }),
    );
    events.push(
        Kind::Window,
        "shown",
        1.0,
        json!({ "window": "UI_WND_INVENTORY" }),
    );
    // A window hidden is not one shown.
    events.push(
        Kind::Window,
        "hidden",
        1.0,
        json!({ "window": "UI_WND_TASKBAR" }),
    );
    events.push(
        Kind::Script,
        "loaded",
        1.0,
        json!({ "functions": ["StartCode", "Sector1Init"] }),
    );
    events.push(Kind::Script, "ran", 1.0, json!({ "function": "OMO12Gate" }));
    let begun = |creature: Value| json!({ "entity": "5v0", "type": creature, "clip": "WALK", "length": 1.0 });
    events.push(Kind::Clip, "begun", 1.0, begun(json!(76)));
    events.push(Kind::Quest, "set-up", 1.0, json!({ "quest": 12 }));
    events.push(Kind::Quest, "won", 1.0, json!({ "quest": 12 }));
    // The hero's and the objects' clips are no creature type's.
    events.push(Kind::Clip, "begun", 1.0, begun(Value::Null));
    let played = |file: Value| json!({ "file": file });
    events.push(
        Kind::Sound,
        "played",
        1.0,
        played(json!("sound/samples/00100.opus")),
    );
    // A sample of no file, made by the game, is no file's.
    events.push(Kind::Sound, "played", 1.0, played(Value::Null));
    events.push(Kind::Skill, "held", 1.0, json!({ "skill": 2, "level": 5 }));
    events.push(Kind::Item, "set", 1.0, json!({ "set": 1, "pieces": 2 }));
    coverage.read(&events);
    let set = |ids: &[&str]| ids.iter().map(|&id| id.to_owned()).collect::<BTreeSet<_>>();
    assert_eq!(coverage.run[&Category::Windows], set(&["UI_WND_INVENTORY"]));
    assert_eq!(
        coverage.run[&Category::Functions],
        set(&["OMO12Gate", "Sector1Init", "StartCode"])
    );
    assert_eq!(coverage.run[&Category::Clips], set(&["76,WALK"]));
    assert_eq!(
        coverage.run[&Category::Quests],
        set(&["12,set-up", "12,won"])
    );
    assert_eq!(coverage.run[&Category::Arts], set(&["1032", "12"]));
    assert_eq!(coverage.run[&Category::Effects], set(&["13", "31"]));
    assert_eq!(coverage.run[&Category::Kinds], set(&["3", "40"]));
    assert_eq!(coverage.run[&Category::Slots], set(&["4"]));
    assert_eq!(
        coverage.run[&Category::Sounds],
        set(&["sound/samples/00100.opus"])
    );
    assert_eq!(coverage.run[&Category::Skills], set(&["2"]));
    assert_eq!(coverage.run[&Category::Sets], set(&["1"]));
    assert_eq!(coverage.run[&Category::Items], set(&["5", "6", "7"]));
}

#[test]
fn the_sounds_are_the_files_of_the_indexs_samples_and_music_that_the_assets_hold() {
    let index = opensacred_data::sound::Sound {
        samples: vec![100, 1020, 1021],
        profiles: Vec::new(),
        music: vec![opensacred_data::sound::Music {
            id: Some(3),
            name: "MUSIC_WOOD01".to_owned(),
        }],
        names: Vec::new(),
    };
    assert_eq!(
        // A dead sample, which `build` leaves out, is none.
        sounds(&index, |file| file != "sound/samples/01021.opus"),
        BTreeSet::from(
            [
                "sound/music/MUSIC_WOOD01.opus",
                "sound/samples/00100.opus",
                "sound/samples/01020.opus",
            ]
            .map(String::from)
        )
    );
}

#[test]
fn a_types_clips_are_listed_by_it_and_its_models_clips() {
    let clip = |name: &str| crate::motions::Clip {
        name: name.to_owned(),
        slots: vec![2],
        length: 1.0,
    };
    let mut clips = Clips::default();
    clips.add(76, &[clip("WALK"), clip("DYING_A")]);
    // Two types of one model each have its clips.
    clips.add(77, &[clip("WALK")]);
    assert_eq!(
        clips.0,
        BTreeSet::from(["76,DYING_A", "76,WALK", "77,WALK"].map(String::from))
    );
    let every = BTreeMap::from([(Category::Clips, clips.0.clone())]);
    let run = BTreeMap::from([(Category::Clips, BTreeSet::from(["77,WALK".to_owned()]))]);
    let report = Report::of(true, &run, &every, &[]);
    assert!(
        report
            .lines()
            .contains(&"clips: 1 / 3 run, 0 excluded".to_owned())
    );
}

#[test]
fn a_quests_stages_are_its_set_up_trigger_and_win_and_its_loss_where_it_has_one() {
    assert_eq!(
        quest_stages(&BTreeMap::from([(12, true), (150, false)])),
        BTreeSet::from(
            [
                "12,set-up",
                "12,triggered",
                "12,won",
                "12,lost",
                "150,set-up",
                "150,triggered",
                "150,won",
            ]
            .map(String::from)
        )
    );
}

#[test]
fn the_ids_go_in_their_numbers_order() {
    let ids = ["10", "9", "2,10", "x", "2,9"].map(String::from);
    assert_eq!(ordered(ids.iter()), ["2,9", "2,10", "9", "10", "x"]);
}

#[test]
fn the_exclusions_read_each_with_its_reason() {
    let exclusions = exclusions().unwrap();
    assert!(
        exclusions
            .iter()
            .all(|excluded| !excluded.reason.is_empty())
    );
    let read: Vec<Excluded> =
        ron::from_str(r#"[(category: sectors, id: "0,0", reason: "the void")]"#).unwrap();
    assert_eq!(read[0].category, Category::Sectors);
}

#[test]
fn the_plugin_counts_the_frames_events_while_on_and_nothing_while_off() {
    let mut app = App::new();
    app.init_resource::<Events>().add_plugins(CoveragePlugin);
    app.world_mut()
        .resource_mut::<Events>()
        .turn(&[Kind::Fight], true);
    death(&mut app.world_mut().resource_mut::<Events>(), 76);
    app.update();
    assert!(app.world().resource::<Coverage>().run.is_empty());
    app.world_mut()
        .resource_scope(|world, mut coverage: Mut<Coverage>| {
            coverage.turn(true, &mut world.resource_mut::<Events>());
        });
    death(&mut app.world_mut().resource_mut::<Events>(), 77);
    app.update();
    assert_eq!(
        app.world().resource::<Coverage>().run[&Category::Creatures],
        BTreeSet::from(["77".to_owned()])
    );
}

/// A fresh directory for one test's file.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "opensacred-game-coverage-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The ids run of the creature types `creatures` and the sectors `sectors`.
fn run(creatures: &[&str], sectors: &[&str]) -> BTreeMap<Category, BTreeSet<String>> {
    let set = |ids: &[&str]| ids.iter().map(|&id| id.to_owned()).collect();
    BTreeMap::from([
        (Category::Creatures, set(creatures)),
        (Category::Sectors, set(sectors)),
    ])
}

#[test]
fn two_runs_merge_into_one_file_a_union_by_category_read_back() {
    let path = scratch("merge").join("coverage.ron");
    // No file: nothing held.
    assert_eq!(Kept::read(path.clone()).unwrap().held, Counts::new());
    merge_into(&path, &run(&["76", "9"], &["50,44"])).unwrap();
    let first = Kept::read(path.clone()).unwrap();
    assert_eq!(first.held["creatures"].len(), 2);
    let written = merge_into(&path, &run(&["76", "77"], &[])).unwrap();
    let read = Kept::read(path.clone()).unwrap().held;
    assert_eq!(read, written);
    assert_eq!(
        read,
        Counts::from([
            (
                "creatures".to_owned(),
                BTreeSet::from(["76", "77", "9"].map(String::from))
            ),
            ("sectors".to_owned(), BTreeSet::from(["50,44".to_owned()])),
        ])
    );
    // UTF-8 RON with LF line ends.
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains('\n') && !text.contains('\r'));
}

#[test]
fn a_category_this_game_does_not_know_is_kept_as_it_is() {
    let path = scratch("unknown").join("coverage.ron");
    std::fs::write(&path, r#"{"dialogues": ["12:3"], "creatures": ["1"]}"#).unwrap();
    let written = merge_into(&path, &run(&["2"], &[])).unwrap();
    assert_eq!(written["dialogues"], BTreeSet::from(["12:3".to_owned()]));
    assert_eq!(written["creatures"].len(), 2);
    // A file that does not read is refused.
    std::fs::write(&path, "not RON").unwrap();
    assert!(Kept::read(path.clone()).is_err());
    assert!(merge_into(&path, &run(&["3"], &[])).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "not RON");
}

#[test]
fn the_report_counts_the_files_ids_with_the_runs() {
    let kept = Kept {
        path: PathBuf::from("coverage.ron"),
        held: Counts::from([
            ("creatures".to_owned(), BTreeSet::from(["1".to_owned()])),
            ("dialogues".to_owned(), BTreeSet::from(["4".to_owned()])),
        ]),
        merged: false,
    };
    let coverage = Coverage {
        on: true,
        run: run(&["2"], &["1,1"]),
        next: 0,
    };
    assert_eq!(counted(&coverage, Some(&kept)), run(&["1", "2"], &["1,1"]));
    assert_eq!(counted(&coverage, None), coverage.run);
}

#[test]
fn the_file_counts_from_the_start_and_takes_the_runs_ids_as_the_game_ends() {
    let path = scratch("ending").join("coverage.ron");
    std::fs::write(&path, r#"{"creatures": ["1"]}"#).unwrap();
    let mut app = App::new();
    app.init_resource::<Events>()
        .add_message::<AppExit>()
        .insert_resource(Kept::read(path.clone()).unwrap())
        .add_plugins(CoveragePlugin);
    app.update();
    // On from the start.
    assert!(app.world().resource::<Coverage>().on);
    death(&mut app.world_mut().resource_mut::<Events>(), 76);
    app.update();
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        r#"{"creatures": ["1"]}"#
    );
    // The frame that asks the game to end merges the run's ids, its own events among them, once.
    death(&mut app.world_mut().resource_mut::<Events>(), 77);
    app.world_mut().write_message(AppExit::Success);
    app.update();
    assert_eq!(
        Kept::read(path.clone()).unwrap().held["creatures"],
        BTreeSet::from(["1", "76", "77"].map(String::from))
    );
    std::fs::write(&path, r#"{"creatures": []}"#).unwrap();
    app.update();
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        r#"{"creatures": []}"#
    );
}

#[test]
fn skills_sets_and_items_persist_through_coverage_file_round_trip() {
    let path = scratch("expanded").join("coverage.ron");
    let run = BTreeMap::from([
        (
            Category::Skills,
            BTreeSet::from(["2".to_owned(), "7".to_owned()]),
        ),
        (Category::Sets, BTreeSet::from(["1".to_owned()])),
        (
            Category::Items,
            BTreeSet::from(["925".to_owned(), "4053".to_owned()]),
        ),
    ]);
    merge_into(&path, &run).unwrap();
    let kept = Kept::read(path).unwrap();
    assert_eq!(
        kept.held["skills"],
        BTreeSet::from(["2", "7"].map(String::from))
    );
    assert_eq!(kept.held["sets"], BTreeSet::from(["1".to_owned()]));
    assert_eq!(
        kept.held["items"],
        BTreeSet::from(["925", "4053"].map(String::from))
    );
}
