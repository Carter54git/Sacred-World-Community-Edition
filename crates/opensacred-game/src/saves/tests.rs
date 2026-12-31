use super::*;

#[test]
fn the_quick_keys_ask_for_a_save_but_under_a_stash_and_for_its_load() {
    use bevy::input::ButtonState;
    use bevy::input::keyboard::{Key, KeyCode, KeyboardInput};
    let mut app = App::new();
    app.add_plugins((bevy::MinimalPlugins, bevy::input::InputPlugin))
        .init_resource::<Asked>()
        .add_systems(Update, quick_keys);
    app.update();
    let press = |app: &mut App, keys: &[KeyCode]| {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            for &key in keys {
                app.world_mut().write_message(KeyboardInput {
                    key_code: key,
                    logical_key: Key::F9,
                    state,
                    text: None,
                    repeat: false,
                    window: Entity::PLACEHOLDER,
                });
            }
            app.update();
        }
        app.world_mut().resource_mut::<Asked>().0.take()
    };
    assert_eq!(press(&mut app, &[KeyCode::F9]), Some(Quick::Save));
    assert_eq!(
        press(&mut app, &[KeyCode::ControlLeft, KeyCode::KeyZ]),
        Some(Quick::Save)
    );
    assert_eq!(press(&mut app, &[KeyCode::F8]), Some(Quick::Load));
    assert_eq!(
        press(&mut app, &[KeyCode::ControlRight, KeyCode::KeyX]),
        Some(Quick::Load)
    );
    // The town stash's window refuses the save, not the load.
    app.insert_resource(crate::town_stash::Opened(Some(Entity::PLACEHOLDER)));
    assert_eq!(press(&mut app, &[KeyCode::F9]), None);
    assert_eq!(press(&mut app, &[KeyCode::F8]), Some(Quick::Load));
    app.insert_resource(crate::town_stash::Opened(None));
    assert_eq!(press(&mut app, &[KeyCode::F9]), Some(Quick::Save));
    // A dialogue's window refuses it too (#2878), and its close allows it again.
    app.insert_resource(crate::talk::Shown::of(Entity::PLACEHOLDER));
    assert_eq!(press(&mut app, &[KeyCode::F9]), None);
    assert_eq!(press(&mut app, &[KeyCode::F8]), Some(Quick::Load));
    app.world_mut().remove_resource::<crate::talk::Shown>();
    assert_eq!(press(&mut app, &[KeyCode::F9]), Some(Quick::Save));
}

#[test]
fn quick_keys_are_held_back_while_paused_or_under_modal_windows_while_waited_still_runs() {
    use crate::frame::HoldsControl;
    use bevy::input::ButtonState;
    use bevy::input::keyboard::{Key, KeyCode, KeyboardInput};
    use bevy::state::app::AppExtStates;

    #[derive(Resource)]
    struct ModalOpen(bool);

    let mut app = App::new();
    app.add_plugins((
        bevy::MinimalPlugins,
        bevy::input::InputPlugin,
        bevy::state::app::StatesPlugin,
    ))
    .init_state::<AppState>()
    .add_sub_state::<crate::pause::Play>()
    .insert_resource(ModalOpen(false));
    crate::frame::held_back(&mut app);
    app.hold_control(|modal: Res<ModalOpen>| !modal.0)
        .add_plugins(SavesPlugin);
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::InGame);
    app.update();
    app.update();

    let press = |app: &mut App, keys: &[KeyCode]| {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            for &key in keys {
                app.world_mut().write_message(KeyboardInput {
                    key_code: key,
                    logical_key: Key::F9,
                    state,
                    text: None,
                    repeat: false,
                    window: Entity::PLACEHOLDER,
                });
            }
            app.update();
        }
    };

    // Paused (Esc menu, Options, P pause dialog): F9, Ctrl+Z, F8, Ctrl+X do not fire.
    app.world_mut()
        .resource_mut::<NextState<crate::pause::Play>>()
        .set(crate::pause::Play::Paused);
    app.update();
    press(&mut app, &[KeyCode::F9]);
    press(&mut app, &[KeyCode::ControlLeft, KeyCode::KeyZ]);
    assert!(!app.world().resource::<Waiting>().waits());
    press(&mut app, &[KeyCode::F8]);
    press(&mut app, &[KeyCode::ControlLeft, KeyCode::KeyX]);
    assert!(app.world().resource::<Asked>().0.is_none());

    // Running, but modal holds control (Export screen, horse purchase, world map, cinema):
    // quick keys stay blocked while console/script waited saves still advance.
    app.world_mut()
        .resource_mut::<NextState<crate::pause::Play>>()
        .set(crate::pause::Play::Running);
    app.world_mut().resource_mut::<ModalOpen>().0 = true;
    app.update();
    press(&mut app, &[KeyCode::F9]);
    press(&mut app, &[KeyCode::ControlLeft, KeyCode::KeyZ]);
    assert!(!app.world().resource::<Waiting>().waits());
    press(&mut app, &[KeyCode::F8]);
    press(&mut app, &[KeyCode::ControlLeft, KeyCode::KeyX]);
    assert!(app.world().resource::<Asked>().0.is_none());

    // Pending waited save still drains while modal holds control.
    app.insert_resource(crate::save_picture::Taken::for_test(2, None));
    app.world_mut()
        .resource_mut::<Waiting>()
        .0
        .push_back(Pending {
            save: Waits::Auto(30000),
            target: 2,
            frames: 0,
        });
    app.update();
    assert!(!app.world().resource::<Waiting>().waits());

    // Running with no modal: F9 starts a waiting quick save.
    app.world_mut().resource_mut::<ModalOpen>().0 = false;
    app.update();
    press(&mut app, &[KeyCode::F9]);
    assert!(app.world().resource::<Waiting>().waits());
}

/// Builds a minimal saveable `World` backed by a temporary `SettingsFile` directory, returning
/// its `saves/` directory.
pub(crate) fn saveable_world(dir: &Path) -> (bevy::prelude::World, PathBuf) {
    let (settings_file, _) = crate::settings::SettingsFile::read(Some(dir.join("settings.toml")));
    let saves_dir = directory(Some(&settings_file)).unwrap();
    let mut world = bevy::prelude::World::new();
    world.insert_resource(settings_file);
    world.insert_resource(crate::save_picture::Taken::default());
    world.insert_resource(Waiting::default());
    world.insert_resource(crate::fight::Experience::default());
    world.insert_resource(Clock::default());
    world.insert_resource(arts::HeroArts::default());
    world.insert_resource(Pack::default());
    world.insert_resource(crate::seed::Game(0));
    world.insert_resource(crate::npcs::Npcs::bare(&[]));
    world.insert_resource(crate::scripts::ScriptState::for_test_quests(
        opensacred_rules::quests::Quests::default(),
    ));
    world.spawn((
        Body::standing(),
        Transform::default(),
        crate::fight::Base(opensacred_rules::fight::Base::default()),
        Health {
            current: 100,
            most: 100,
            level: 1,
        },
    ));
    (world, saves_dir)
}

/// Runs `waited` once on `world`, for tests outside `saves`.
pub(crate) fn flush_waited(world: &mut bevy::prelude::World) {
    waited(world);
}

#[test]
fn leave_and_forget_each_clear_queued_autosaves_and_asked() {
    use bevy::ecs::system::RunSystemOnce;

    // Test `leave` independently of `forget`.
    let mut leave_world = bevy::prelude::World::new();
    leave_world.insert_resource(Waiting::default());
    leave_world.insert_resource(AutoSaves(vec![30001]));
    leave_world.insert_resource(Asked(Some(Quick::Save)));
    leave_world.run_system_once(leave).unwrap();
    assert!(leave_world.resource::<AutoSaves>().0.is_empty());
    assert!(leave_world.resource::<Asked>().0.is_none());

    // Test `forget` independently of `leave`.
    let mut forget_world = bevy::prelude::World::new();
    forget_world.insert_resource(AutoSaves(vec![30002]));
    forget_world.insert_resource(Asked(Some(Quick::Load)));
    forget_world.run_system_once(forget).unwrap();
    assert!(forget_world.resource::<AutoSaves>().0.is_empty());
    assert!(forget_world.resource::<Asked>().0.is_none());
}

#[test]
fn picture_first_queues_overlapping_saves_and_dispatches_both_when_captures_arrive() {
    let dir = scratch("overlapping-waits");
    let (mut world, saves_dir) = saveable_world(&dir);

    picture_first(&mut world, Waits::Quick);
    picture_first(&mut world, Waits::Auto(30000));
    assert_eq!(world.resource::<Waiting>().0.len(), 2);

    // First capture arrives: Quick writes GAME00.zip while Auto(30000) stays queued.
    world.resource_mut::<crate::save_picture::Taken>().count = 1;
    waited(&mut world);
    assert!(
        saves_dir
            .join(format!("{QUICK_FILE}.{EXTENSION}"))
            .is_file()
    );
    assert!(!saves_dir.join(format!("GAME01.{EXTENSION}")).is_file());
    assert_eq!(world.resource::<Waiting>().0.len(), 1);

    // Second capture arrives: Auto(30000) writes GAME01.zip and queue drains.
    world.resource_mut::<crate::save_picture::Taken>().count = 2;
    waited(&mut world);
    assert!(saves_dir.join(format!("GAME01.{EXTENSION}")).is_file());
    assert!(!world.resource::<Waiting>().waits());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_autosave_takes_the_first_slot_from_1_that_no_save_holds() {
    let dir = scratch("slots");
    assert_eq!(free_slot(&dir), "GAME01");
    for stem in ["GAME00", "GAME01", "GAME03"] {
        fs::write(dir.join(format!("{stem}.{EXTENSION}")), b"").unwrap();
    }
    assert_eq!(free_slot(&dir), "GAME02");
    fs::write(dir.join(format!("GAME02.{EXTENSION}")), b"").unwrap();
    assert_eq!(free_slot(&dir), "GAME04");
    fs::remove_dir_all(&dir).unwrap();
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "opensacred-game-saves-{name}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

pub(crate) fn header(name: &str, saved: u64) -> Header {
    Header {
        version: VERSION,
        name: name.to_owned(),
        class: Class::Dwarf,
        hero: "Dwarf".to_owned(),
        difficulty: Difficulty::Silver,
        level: 7,
        clock: 8.0 * 3600.0,
        saved,
        tree: Some("addon-type_npc_zwerg".to_owned()),
    }
}

pub(crate) fn character() -> Character {
    Character {
        version: VERSION,
        name: "Elda".to_owned(),
        class: Class::Seraphim,
        experience: Experience::default(),
        base: opensacred_rules::fight::Base::default(),
        arts: Arts::default(),
        slots: ArtSlots::default(),
        selected: Some(1078),
        combos: HeroCombos::default(),
        pack: Pack::default().kept(),
        sets: WeaponSets::default(),
        tally: Tally::default(),
        kills: Kills::default(),
        history: History::default(),
        wins: Wins([0, 1, 0, 0, 0]),
        runes_given: 3,
        quests: opensacred_rules::rewards::QuestCounts {
            quests: 12,
            since_piece: 5,
        },
        survival: 125.0,
        quest_bits: QuestBits::of_word(1, 0b100_0001),
        portals: 0b1_0000_0000_0001,
        horse: None,
        effects: Effects::default(),
        explored: Explored::default(),
    }
}

/// The `hero.ron` of a save of the version 92 or older (#4192): the fields of `character`
/// but its name and class, and those of [`hero`]'s game's state, in one structure.
pub(crate) fn older_hero_text(character: &Character) -> String {
    let fields = |text: String| {
        text.trim_end()
            .trim_start_matches('(')
            .trim_end_matches(')')
            .to_owned()
    };
    let character = without(&text_of(character).unwrap(), &["name", "class", "effects"]);
    format!(
        "({}{})\n",
        fields(character),
        fields(text_of(&hero()).unwrap())
    )
}

pub(crate) fn hero() -> Hero {
    Hero {
        at: (1234.5, 6789.0),
        floor: 1,
        heading: 135.0,
        health: 99,
        effects: Effects::default(),
        home: Some(Teleport {
            cell: (3236, 2511),
            layer: 1,
            heading: None,
        }),
        clock: Clock::default(),
        queue: crate::npcs::SavedQueue::default(),
        chain: 1.5,
        marks: crate::fight::KnockMarks::SECOND,
        zoom: 1.5,
        walk: Some(Walk {
            to: (1300.0, 0.0, 6800.0),
            floor: Some(0),
        }),
        windows: Windows {
            book: false,
            inventory: true,
        },
        blood: Some(crate::blood_fountains::SavedBlood {
            part: Some(0),
            bled: Some(0),
        }),
        just_placed: true,
    }
}

#[test]
fn a_load_gives_back_the_day_bank_of_the_art_slots() {
    let mut night = ArtSlots::carried(
        [Some(1022), None, None, None, None],
        [None, Some(1023), None, None, None],
        1,
    );
    night.turn(true);
    let saved = Character {
        slots: night,
        ..character()
    };
    let mut world = bevy::prelude::World::new();
    let entity = world.spawn_empty().id();
    put_character(&mut world, entity, &saved, Some(99));
    let slots = world.resource::<ArtSlots>();
    assert_eq!(
        (slots.arts, slots.selected),
        ([Some(1022), None, None, None, None], 1)
    );
}

#[test]
fn a_load_keeps_a_musket_beside_a_shield_in_a_set() {
    // A save made before the muskets were held in both hands: the shield 3096 in the left half
    // and the musket 1853, of the kind 14, in the right, both kept (#5801).
    use opensacred_rules::drops::{Dropped, Kind};
    let item = |kind, item, key| Dropped {
        kind,
        item,
        level: 1,
        key,
        quality: 0,
        amount: 1,
        values: None,
        named: None,
        socketed: Vec::new(),
        name_key: 0,
        script: None,
    };
    let mut sets = WeaponSets::default();
    sets.halves[0] = [
        Some(item(Kind::Armour, 3096, 1)),
        Some(item(Kind::Weapon, 1853, 2)),
    ];
    let saved = Character {
        sets,
        ..character()
    };
    let mut world = bevy::prelude::World::new();
    let entity = world.spawn_empty().id();
    put_character(&mut world, entity, &saved, Some(99));
    let loaded = world.resource::<WeaponSets>();
    let held = loaded.halves[loaded.selected]
        .each_ref()
        .map(|half| half.as_ref().map(|dropped| dropped.item));
    assert_eq!(held, [Some(3096), Some(1853)]);
}

#[test]
fn a_load_keeps_a_kind_2_weapon_in_a_dwarfs_set() {
    // A Dwarf save made before weapon kind 2 was refused: the two-handed sword 1726 in the right
    // half stays until the player changes the set (#7135).
    use opensacred_rules::drops::{Dropped, Kind};
    let sword = Dropped {
        kind: Kind::Weapon,
        item: 1726,
        level: 1,
        key: 1,
        quality: 0,
        amount: 1,
        values: None,
        named: None,
        socketed: Vec::new(),
        name_key: 0,
        script: None,
    };
    let mut sets = WeaponSets::default();
    sets.halves[0] = [None, Some(sword)];
    let saved = Character {
        class: crate::game::Class::Dwarf,
        sets,
        ..character()
    };
    let mut world = bevy::prelude::World::new();
    let entity = world.spawn_empty().id();
    put_character(&mut world, entity, &saved, Some(99));
    let loaded = world.resource::<WeaponSets>();
    let held = loaded.halves[loaded.selected]
        .each_ref()
        .map(|half| half.as_ref().map(|dropped| dropped.item));
    assert_eq!(held, [None, Some(1726)]);
}

#[test]
fn a_load_counts_the_heros_skill_slots_from_its_base() {
    // A Dwarf of level 29 holding five skills, one to learn, as an older save read him: its
    // count of the skills learnt passed over.
    let mut base = opensacred_rules::fight::Base::default();
    base.skills[..5].copy_from_slice(&[2, 10, 11, 5, 29]);
    let text = ron::to_string(&Experience::carried((1_800_000, 29), (0, 9, 1), 5))
        .unwrap()
        .replace("to_learn:1)", "to_learn:1,learnt:3)");
    let read: Experience = ron::from_str(&text).unwrap();
    let saved = Character {
        experience: read,
        base,
        ..character()
    };
    let mut world = bevy::prelude::World::new();
    let entity = world.spawn_empty().id();
    put_character(&mut world, entity, &saved, Some(99));
    let rules = opensacred_rules::fight::Rules::default();
    let mut loaded = world.resource::<crate::fight::Experience>().0;
    let mut carried = Experience::carried((1_800_000, 29), (0, 9, 1), 5);
    let to_30 = opensacred_rules::fight::level_end(29) - 1_800_000;
    assert!(loaded.add(to_30, &rules) && carried.add(to_30, &rules));
    // Level 30 counts his five slots, the one to learn and the one it opens.
    assert_eq!((loaded.skill_points, carried.skill_points), (13, 13));
}

#[test]
fn an_import_starts_with_no_kills_by_type_and_no_levels_records_which_a_load_puts_back() {
    let mut kills = Kills::default();
    kills.record(
        crate::statistics::Foe {
            creature: 76,
            level: 3,
            ..Default::default()
        },
        (80, 20),
    );
    let mut history = History::default();
    history.rise(1, 4, crate::statistics::LevelRecord::default());
    let saved = Character {
        kills: kills.clone(),
        history: history.clone(),
        ..character()
    };
    let put = |health| {
        let mut world = bevy::prelude::World::new();
        let entity = world.spawn_empty().id();
        put_character(&mut world, entity, &saved, health);
        (
            world.resource::<crate::statistics::Kills>().0.clone(),
            world.resource::<crate::statistics::History>().0.clone(),
        )
    };
    assert_eq!(put(Some(99)), (kills.clone(), history));
    assert_eq!(put(None), (Kills::default(), History::default()));
    // Loading a character with no kills replaces a prior character's kills and last foe.
    let mut world = bevy::prelude::World::new();
    world.insert_resource(crate::statistics::Kills(kills));
    assert!(
        world
            .resource::<crate::statistics::Kills>()
            .last_foe()
            .is_some()
    );
    let entity = world.spawn_empty().id();
    put_character(&mut world, entity, &character(), Some(99));
    assert_eq!(
        world.resource::<crate::statistics::Kills>().last_foe(),
        None
    );
}

#[test]
fn a_walk_goes_on_to_its_target_on_the_level_a_click_chose() {
    let heights = Heights::default();
    let target = Vec3::new(1300.0, 2.0, 6800.0);
    // No level chosen: whatever level the way reaches.
    let walk = Walk::of(target, None, Some(&heights));
    assert_eq!(walk.floor, None);
    assert_eq!(walk.order(&heights), (target, None));
    // The ground chosen: the ground's.
    let walk = Walk::of(target, Some(None), Some(&heights));
    assert_eq!(walk.floor, Some(0));
    assert_eq!(walk.order(&heights), (target, Some(None)));
    // A floor that no building holds at the target any more: whatever level the way reaches.
    let walk = Walk {
        floor: Some(2),
        ..walk
    };
    assert_eq!(walk.order(&heights), (target, None));
}

#[test]
fn a_load_starts_at_the_saves_zoom_but_where_the_run_names_one() {
    let (header, character, hero) = (header("zoomed", 10), character(), hero());
    let game = game_of((&header, &character), &hero, crate::game::Shows::default());
    assert_eq!(game.zoom, Some(1.5));
    // The character's class and name, not the header's, which the saves' list shows.
    assert_eq!(
        (game.class, game.name.as_deref()),
        (Some(Class::Seraphim), Some("Elda"))
    );
    // The hero's sector, of its cell.
    let cell = crate::paths::cell_of(hero.at.0, hero.at.1);
    let side = i32::try_from(opensacred_data::world::SIDE).unwrap();
    let sector = |c: i32| u32::try_from(c.div_euclid(side)).unwrap();
    assert_eq!(game.sector, Some((sector(cell.0), sector(cell.1))));
    assert_eq!(game.tree.as_deref(), Some("addon-type_npc_zwerg"));
    // The run's `--zoom` holds over the save's.
    let shows = crate::game::Shows::of(&NewGame {
        zoom: Some(0.5),
        ..NewGame::default()
    });
    assert_eq!(game_of((&header, &character), &hero, shows).zoom, Some(0.5));
}

/// The scripts of a game in the middle of its quests: a variable, a quest set up, a timer, a
/// function done, the `rand()` on, two batches of the play's records of the world, a trigger
/// opened and a quest's item taken.
fn saved_scripts() -> Scripts {
    use opensacred_data::netscript::{Body, Operand, Record, Value};
    let mut state = opensacred_rules::quests::Scripts::default();
    state.variables.set("played", 3);
    state.quests.set_up(1202, &mut |_| true);
    state.timers.set(7, "zeit1202", 4320);
    // A cave's entrance that the lens draws (#2932).
    state.map_places.0.push(opensacred_rules::quests::MapPlace {
        cell: (3249, 2509),
        kind: 2,
    });
    let record = |kind, name: &str| Record {
        kind,
        body: Body::Operands(vec![Operand {
            tag: 0x01,
            value: Value::Str(name.to_owned()),
        }]),
    };
    Scripts {
        seed: 0x5EED,
        scripts: crate::scripts::Saved {
            state,
            done: vec![("start.luau".to_owned(), "Region3Init".to_owned())],
            rng: opensacred_rules::spawning::Rng::of(1, 2, 3),
            mode: crate::scripts::Mode {
                anim: true,
                cinema: false,
            },
        },
        npcs: crate::npcs::Saved {
            records: vec![
                vec![record(1, "res:giver"), record(3, "chest")],
                vec![record(5, "res:giver")],
            ],
            opened: ["gate".to_owned()].into(),
            taken: [12].into(),
            ..crate::npcs::Saved::default()
        },
    }
}

/// The world of a game played a while: gold in the town stash, the land about a cell explored
/// and its sector entered, the map's pin and the weather (the creatures', the followers' and
/// the drops' parts are `npcs`' and `drops`' tests').
fn saved_world() -> World {
    let mut world = World::default();
    let gold = opensacred_rules::drops::gold_pile(250);
    world.stash.items.push((1, gold));
    let stamp = opensacred_rules::explored::Stamp::at(600, false);
    world.land.stamp((3200, 2500), stamp);
    world.sectors.enter((50, 39));
    world.pin = Some((Vec2::new(10.0, 20.0), Vec2::new(3200.0, 2500.0)));
    world.weather = Some(opensacred_rules::weather::Weather::default());
    world.clock = Some(Clock::at(21, 30));
    world
}

#[test]
fn a_save_reads_back_as_written_and_lists_the_newest_first() {
    let dir = scratch("round");
    let live = Live::default();
    let people = (&character(), &hero());
    let parts = (&saved_scripts(), &saved_world(), &live);
    let picture = Picture::sample(&[90; 1024 * 768 * 4], 1024, 768).unwrap();
    write(
        &file(&dir, "first").unwrap(),
        (&header("first", 10), Some(&picture)),
        people,
        parts,
    )
    .unwrap();
    write(
        &file(&dir, "second one").unwrap(),
        (&header("second one", 20), None),
        people,
        parts,
    )
    .unwrap();
    // The picture read with the header alone.
    assert_eq!(
        super::header(&file(&dir, "first").unwrap()).unwrap().1,
        Some(picture.clone())
    );
    let Parts {
        header: read_header,
        character: read_character,
        hero: read_hero,
        scripts: read_scripts,
        world: read_world,
        live: read_live,
    } = read(&file(&dir, "first").unwrap()).unwrap();
    assert_eq!(read_live, Live::default());
    assert_eq!(read_header, header("first", 10));
    assert_eq!(
        text_of(&read_character).unwrap(),
        text_of(&character()).unwrap()
    );
    assert_eq!(read_hero.at, (1234.5, 6789.0));
    assert_eq!(read_hero.heading, 135.0);
    assert_eq!((read_hero.floor, read_hero.health), (1, 99));
    assert_eq!(read_character.selected, Some(1078));
    assert_eq!(read_character.runes_given, 3);
    assert_eq!(read_hero.chain, 1.5);
    assert_eq!(read_hero.marks, crate::fight::KnockMarks::SECOND);
    assert_eq!(read_hero.zoom, 1.5);
    assert_eq!(read_hero.walk, hero().walk);
    assert_eq!(read_hero.windows, hero().windows);
    assert_eq!(read_hero.blood, hero().blood);
    assert_eq!(read_character.quests.quests, 12);
    assert_eq!(read_character.quests.since_piece, 5);
    assert_eq!(read_hero.home.map(|home| home.cell), Some((3236, 2511)));
    assert!(
        (read_world.clock.as_ref().expect("world clock").minutes() - (21.0 * 60.0 + 30.0)).abs()
            < 1e-6
    );
    // The scripts whole: their state, the functions done, the `rand()` and the placements'.
    assert_eq!(read_scripts, saved_scripts());
    // The world whole: the stash's gold, the land and the sectors, the pin, the weather.
    assert_eq!(read_world, saved_world());
    assert!(read_world.land.explored((3200, 2500)));
    assert!(read_world.sectors.entered((50, 39)));
    let names: Vec<String> = list(&dir).into_iter().map(|(name, _)| name).collect();
    assert_eq!(names, ["second one", "first"]);
    // Written again from what it read, the same bytes.
    let again = dir.join("again.sav");
    write(
        &again,
        (&read_header, Some(&picture)),
        (&read_character, &read_hero),
        (&read_scripts, &read_world, &read_live),
    )
    .unwrap();
    assert_eq!(
        fs::read(&again).unwrap(),
        fs::read(file(&dir, "first").unwrap()).unwrap()
    );
    // The write leaves no file beside it.
    let files = fs::read_dir(&dir).unwrap().count();
    assert_eq!(files, 3);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn loads_legacy_hero_clock_when_world_clock_is_absent() {
    let legacy_hero = Hero {
        clock: Clock::at(21, 30),
        ..hero()
    };
    let text = text_of(&legacy_hero).unwrap();
    let parsed: Hero = ron::from_str(&text).expect("legacy Hero::clock reads");
    assert!((parsed.clock.minutes() - (21.0 * 60.0 + 30.0)).abs() < 1e-6);
    // World without `clock` defaults to `None`, so restore falls back to `Hero::clock`.
    let legacy_world: World = ron::from_str("()").expect("empty World reads");
    assert!(legacy_world.clock.is_none());
    let resolved = legacy_world.clock.unwrap_or_else(|| parsed.clock.clone());
    assert!((resolved.minutes() - (21.0 * 60.0 + 30.0)).abs() < 1e-6);
    // When `World::clock` is present, it round-trips and takes precedence over legacy `Hero::clock`.
    let with_clock = World {
        clock: Some(Clock::at(6, 15)),
        ..Default::default()
    };
    let with_clock_text = text_of(&with_clock).unwrap();
    let parsed_world: World = ron::from_str(&with_clock_text).expect("World::clock reads");
    let preferred = parsed_world.clock.unwrap_or(parsed.clock);
    assert!((preferred.minutes() - (6.0 * 60.0 + 15.0)).abs() < 1e-6);
}

#[test]
fn a_save_writes_its_hash_ordered_sets_and_maps_sorted() {
    let names: Vec<String> = (0..64).map(|n| format!("trigger{n:02}")).collect();
    let laid: Vec<(usize, u32)> = (0..64_u32)
        .map(|n| (usize::try_from(n).unwrap(), n * 3))
        .collect();
    let forward = crate::npcs::Saved {
        opened: names.iter().cloned().collect(),
        laid: laid.iter().copied().collect(),
        ..Default::default()
    };
    let backward = crate::npcs::Saved {
        opened: names.iter().rev().cloned().collect(),
        laid: laid.iter().rev().copied().collect(),
        ..Default::default()
    };
    let text = text_of(&forward).unwrap();
    assert_eq!(text, text_of(&backward).unwrap());
    let at = |item: &str| text.find(item).unwrap();
    assert!(at("\"trigger00\"") < at("\"trigger01\""));
    assert!(at("\"trigger62\"") < at("\"trigger63\""));
    assert!(at("62: 186") < at("63: 189"));
    let back: crate::npcs::Saved = ron::from_str(&text).unwrap();
    assert_eq!(back, forward);
}

#[test]
fn a_save_that_does_not_read_stands_in_the_slots_and_is_not_loaded() {
    let dir = scratch("stale");
    let live = Live::default();
    let people = (&character(), &hero());
    let parts = (&saved_scripts(), &World::default(), &live);
    write(
        &file(&dir, "GAME01").unwrap(),
        (&header("now", 2), None),
        people,
        parts,
    )
    .unwrap();
    // A legacy postcard save whose header reads as the last postcard layout's, and
    // one of whose bytes only the version reads.
    let mut before = postcard::to_allocvec(&Header {
        version: 91,
        ..header("old", 1)
    })
    .unwrap();
    before.extend([0xFF; 3]);
    fs::write(file(&dir, "GAME02").unwrap(), before).unwrap();
    let mut bytes = postcard::to_allocvec(&86_u32).unwrap();
    bytes.extend([0xFF; 3]);
    fs::write(file(&dir, "GAME03").unwrap(), bytes).unwrap();
    fs::write(file(&dir, "GAME04").unwrap(), []).unwrap();
    // A save whose header does not read.
    write_parts(&file(&dir, "GAME05").unwrap(), &[(HEADER, b"(version: ")]).unwrap();
    let (_, listed) = slots(&dir);
    let shown: Vec<(&str, &str, bool)> = listed
        .iter()
        .map(|slot| (slot.stem.as_str(), slot.header.name.as_str(), slot.stale))
        .collect();
    assert_eq!(
        shown,
        [
            ("GAME01", "now", false),
            ("GAME02", "old", true),
            ("GAME03", "GAME03", true),
            ("GAME05", "GAME05", true)
        ]
    );
    assert!(listed[1].picture.is_none() && listed[2].header.saved > 0);
    assert_eq!(
        (listed[2].header.version, listed[3].header.version),
        (86, 0)
    );
    assert!(read(&file(&dir, "GAME02").unwrap()).is_err());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_name_finds_the_first_slot_that_reads_whose_save_bears_it() {
    let dir = scratch("named");
    let live = Live::default();
    let people = (&character(), &hero());
    let parts = (&saved_scripts(), &World::default(), &live);
    // A legacy postcard save.
    let before = postcard::to_allocvec(&header("old", 1)).unwrap();
    fs::write(file(&dir, "GAME01").unwrap(), before).unwrap();
    for (stem, header) in [
        ("GAME00", header(QUICK_SAVE, 1)),
        ("GAME02", header("mage", 2)),
        ("GAME04", header("old", 3)),
        ("GAME05", header("mage", 4)),
        ("mage", header("mage", 5)),
    ] {
        write(&file(&dir, stem).unwrap(), (&header, None), people, parts).unwrap();
    }
    assert_eq!(slot_named(&dir, QUICK_SAVE).as_deref(), Some("GAME00"));
    // The first slot by its file's name, the console's own files left out.
    assert_eq!(slot_named(&dir, "mage").as_deref(), Some("GAME02"));
    // A slot that does not read is passed over.
    assert_eq!(slot_named(&dir, "old").as_deref(), Some("GAME04"));
    // A name that no slot bears: the console's save takes the first free slot.
    assert_eq!(slot_named(&dir, "dwarf"), None);
    assert_eq!(free_slot(&dir), "GAME03");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_save_of_another_version_reads_and_one_whose_part_does_not_is_refused() {
    let dir = scratch("version");
    let live = Live::default();
    let people = (&character(), &hero());
    let parts = (&saved_scripts(), &World::default(), &live);
    for version in [VERSION - 1, VERSION + 1] {
        let other = Header {
            version,
            ..header("other", 1)
        };
        write(&file(&dir, "other").unwrap(), (&other, None), people, parts).unwrap();
        assert_eq!(read(&file(&dir, "other").unwrap()).unwrap().header, other);
        assert_eq!(list(&dir), [("other".to_owned(), other)]);
    }
    // A header edited: a field missing reads where it is an `Option`, an unknown one is
    // passed over, and a field missing that is neither refuses it, by its file and part.
    let path = file(&dir, "edited").unwrap();
    let texts = [
        text_of(&character()).unwrap(),
        text_of(&hero()).unwrap(),
        text_of(&saved_scripts()).unwrap(),
        text_of(&World::default()).unwrap(),
        text_of(&live).unwrap(),
    ];
    let with_header = |header: &str| {
        let entries = [
            (HEADER, header.as_bytes()),
            (CHARACTER, texts[0].as_bytes()),
            (HERO, texts[1].as_bytes()),
            (SCRIPTS, texts[2].as_bytes()),
            (WORLD, texts[3].as_bytes()),
            (LIVE, texts[4].as_bytes()),
        ];
        write_parts(&path, &entries).unwrap();
        read(&path).map(|parts| parts.header)
    };
    let text = text_of(&header("edited", 2)).unwrap();
    let edited = |field: &str, with: &str| {
        let lines = text.lines().map(|line| {
            if line.trim_start().starts_with(field) {
                with
            } else {
                line
            }
        });
        lines.collect::<Vec<_>>().join("\n")
    };
    assert_eq!(
        with_header(&edited("tree:", "    gone: 3,")).unwrap(),
        Header {
            tree: None,
            ..header("edited", 2)
        }
    );
    let error = format!("{:#}", with_header(&edited("level:", "")).unwrap_err());
    assert!(
        error.contains("edited.sav") && error.contains(HEADER) && error.contains("level"),
        "{error}"
    );
    // A part that does not parse is refused by its file and part.
    let error = format!("{:#}", with_header("(version: 92,").unwrap_err());
    assert!(
        error.contains("edited.sav") && error.contains(HEADER),
        "{error}"
    );
    // And a part that is not there.
    write_parts(&path, &[(HEADER, text.as_bytes())]).unwrap();
    let error = format!("{:#}", read(&path).unwrap_err());
    assert!(error.contains("no hero.ron"), "{error}");
    // A field of a default missing reads as its default, the reading of every part.
    #[derive(Deserialize, Debug, PartialEq)]
    struct Part {
        name: String,
        #[serde(default)]
        count: u32,
    }
    write_parts(&path, &[(HERO, b"(name: \"Elda\")")]).unwrap();
    let archive = Archive::open(&path).unwrap();
    let part: Part = part_of(&archive, HERO).unwrap();
    assert_eq!(
        part,
        Part {
            name: "Elda".to_owned(),
            count: 0
        }
    );
    drop(archive);
    for bad in ["", "../up", "a/b", "a.sav"] {
        assert!(file(&dir, bad).is_err(), "{bad}");
    }
    fs::remove_dir_all(&dir).unwrap();
}

/// A part's text without its top-level fields `fields`, as a player trims it by hand.
fn without(text: &str, fields: &[&str]) -> String {
    let mut dropping = false;
    let mut kept = Vec::new();
    for line in text.lines() {
        let field = line
            .strip_prefix("    ")
            .and_then(|rest| rest.split_once(':'))
            .map(|(name, _)| name)
            .filter(|name| name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'));
        match field {
            Some(name) if !name.is_empty() => dropping = fields.contains(&name),
            _ if !line.starts_with(' ') => dropping = false,
            _ => {}
        }
        if !dropping {
            kept.push(line);
        }
    }
    kept.join("\n")
}

#[test]
fn a_save_of_its_required_fields_alone_reads_the_rest_at_their_defaults() {
    // The character's and the hero's fields of a default left out, their required ones kept.
    let defaulted = [
        "selected",
        "combos",
        "tally",
        "kills",
        "history",
        "wins",
        "runes_given",
        "quests",
        "survival",
        "quest_bits",
        "portals",
        "horse",
        "effects",
        "explored",
    ];
    let trimmed = without(&text_of(&character()).unwrap(), &defaulted);
    for field in defaulted {
        assert!(!trimmed.contains(&format!("\n    {field}:")), "{field}");
    }
    let read: Character = ron::from_str(&trimmed).unwrap();
    let nothing = Character {
        selected: None,
        combos: HeroCombos::default(),
        tally: Tally::default(),
        kills: Kills::default(),
        history: History::default(),
        wins: Wins::default(),
        runes_given: 0,
        quests: opensacred_rules::rewards::QuestCounts::default(),
        survival: 0.0,
        quest_bits: QuestBits::default(),
        portals: 0,
        horse: None,
        effects: Effects::default(),
        explored: Explored::default(),
        ..character()
    };
    assert_eq!(text_of(&read).unwrap(), text_of(&nothing).unwrap());
    let defaulted = [
        "effects",
        "home",
        "queue",
        "chain",
        "marks",
        "zoom",
        "walk",
        "windows",
        "blood",
        "just_placed",
    ];
    let trimmed = without(&text_of(&hero()).unwrap(), &defaulted);
    for field in defaulted {
        assert!(!trimmed.contains(&format!("\n    {field}:")), "{field}");
    }
    let read: Hero = ron::from_str(&trimmed).unwrap();
    let nothing = Hero {
        effects: Effects::default(),
        home: None,
        queue: crate::npcs::SavedQueue::default(),
        chain: 1.0,
        marks: 0,
        zoom: 1.0,
        walk: None,
        windows: Windows::default(),
        blood: None,
        just_placed: false,
        ..hero()
    };
    assert_eq!(text_of(&read).unwrap(), text_of(&nothing).unwrap());
    // The world and what lives, written by hand: nothing of it but the names' table.
    let world: World = ron::from_str("()").unwrap();
    assert_eq!(world, World::default());
    let live: Live = ron::from_str("(refs: ([]))").unwrap();
    assert_eq!(live, Live::default());
    // A structure of counters gives what it lists, and nothing of the rest.
    let tally: Tally = ron::from_str("(kills: 3)").unwrap();
    assert_eq!(
        tally,
        Tally {
            kills: 3,
            ..Tally::default()
        }
    );
    let world: World = ron::from_str("(ridden: true, arrows: [((1.0, 2.0, 3.0), 4)])").unwrap();
    assert_eq!(
        world,
        World {
            ridden: true,
            arrows: vec![(Vec3::new(1.0, 2.0, 3.0), 4)],
            ..World::default()
        }
    );
    // An item without its amount and sockets is one item with none.
    let item: opensacred_rules::drops::Dropped = ron::from_str(
        "(kind: Gold, item: 1712, level: 0, key: 16, quality: 0, values: None, named: None)",
    )
    .unwrap();
    assert_eq!((item.amount, item.socketed.len()), (1, 0));
}

#[test]
fn a_save_without_a_required_field_is_refused_by_its_name() {
    let refused = |text: String, field: &str| {
        assert!(!text.contains(&format!("\n    {field}:")), "{field}");
        text
    };
    let error = ron::from_str::<Hero>(&refused(
        without(&text_of(&hero()).unwrap(), &["health"]),
        "health",
    ))
    .unwrap_err();
    assert!(error.to_string().contains("`health`"), "{error}");
    for field in ["name", "class", "pack"] {
        let error = ron::from_str::<Character>(&refused(
            without(&text_of(&character()).unwrap(), &[field]),
            field,
        ))
        .unwrap_err();
        assert!(error.to_string().contains(&format!("`{field}`")), "{error}");
    }
    let error = ron::from_str::<Header>(&refused(
        without(&text_of(&header("hand", 1)).unwrap(), &["class"]),
        "class",
    ))
    .unwrap_err();
    assert!(error.to_string().contains("`class`"), "{error}");
    let error = ron::from_str::<Scripts>(&refused(
        without(&text_of(&saved_scripts()).unwrap(), &["seed"]),
        "seed",
    ))
    .unwrap_err();
    assert!(error.to_string().contains("`seed`"), "{error}");
    let error = ron::from_str::<Live>("()").unwrap_err();
    assert!(error.to_string().contains("`refs`"), "{error}");
    let error = ron::from_str::<opensacred_rules::drops::Dropped>(
        "(kind: Gold, level: 0, key: 16, quality: 0)",
    )
    .unwrap_err();
    assert!(error.to_string().contains("`item`"), "{error}");
}

#[test]
fn a_characters_skill_slots_are_written_to_the_last_held_and_read_from_the_originals_eight() {
    let mut character = character();
    character.base.skills[..3].copy_from_slice(&[12, 25, 4]);
    character.base.levels[..3].copy_from_slice(&[3, 0, 1]);
    let text = ron::to_string(&character).unwrap();
    assert!(text.contains("skills:(12,25,4)"), "{text}");
    assert_eq!(
        ron::from_str::<Character>(&text).unwrap().base,
        character.base
    );
    // A slot past the original's eight reads back.
    let mut more = character.clone();
    more.base.skills[14] = 9;
    more.base.levels[14] = 2;
    let text = ron::to_string(&more).unwrap();
    assert_eq!(ron::from_str::<Character>(&text).unwrap().base, more.base);
    // The version 136's character, its eight slots each.
    let older = ron::to_string(&character)
        .unwrap()
        .replace("skills:(12,25,4)", "skills:(12,25,4,0,0,0,0,7)")
        .replace("levels:(3,0,1)", "levels:(3,0,1,0,0,0,0,0)");
    let read = ron::from_str::<Character>(&older).unwrap();
    assert_eq!(read.base.skills[..8], [12, 25, 4, 0, 0, 0, 0, 7]);
    assert_eq!(read.base.levels, character.base.levels);
}

#[test]
fn a_save_of_the_version_92_reads_its_character_from_its_hero() {
    let dir = scratch("older");
    let path = file(&dir, "older").unwrap();
    let header = Header {
        version: 92,
        class: Class::Seraphim,
        hero: "Elda".to_owned(),
        ..header("older", 1)
    };
    let texts = [
        text_of(&header).unwrap(),
        older_hero_text(&character()),
        text_of(&older_scripts()).unwrap(),
        text_of(&World::default()).unwrap(),
        text_of(&Live::default()).unwrap(),
    ];
    let entries = [HEADER, HERO, SCRIPTS, WORLD, LIVE]
        .into_iter()
        .zip(&texts)
        .map(|(name, text)| (name, text.as_bytes()))
        .collect::<Vec<_>>();
    write_parts(&path, &entries).unwrap();
    let parts = read(&path).unwrap();
    assert_eq!(
        text_of(&parts.character).unwrap(),
        text_of(&character()).unwrap()
    );
    assert_eq!(text_of(&parts.hero).unwrap(), text_of(&hero()).unwrap());
    // Written again, it holds its character apart.
    let again = file(&dir, "again").unwrap();
    write(
        &again,
        (&parts.header, None),
        (&parts.character, &parts.hero),
        (&parts.scripts, &parts.world, &parts.live),
    )
    .unwrap();
    let archive = Archive::open(&again).unwrap();
    let character: Character = part_of(&archive, CHARACTER).unwrap();
    assert_eq!(character.name, "Elda");
    drop(archive);
    fs::remove_dir_all(&dir).unwrap();
}

/// The scripts of a save older than [`QUEST_BITS_KEPT`] whose variable `HeroQBit` holds the
/// quest bits of [`character`], on silver.
fn older_scripts() -> Scripts {
    let mut scripts = saved_scripts();
    let state = &mut scripts.scripts.state;
    state.difficulty = 1;
    state.variables.set(crate::scripts::QUEST_BITS, 0b100_0001);
    scripts
}

#[test]
fn a_save_of_the_version_98_takes_its_quest_bits_from_its_scripts_variable_and_a_later_not() {
    let dir = scratch("quest-bits");
    let none = Character {
        quest_bits: QuestBits::default(),
        ..character()
    };
    let cases = [
        (98, without(&text_of(&none).unwrap(), &["quest_bits"])),
        (VERSION, text_of(&none).unwrap()),
    ];
    for (version, character_text) in cases {
        let path = file(&dir, &format!("v{version}")).unwrap();
        let header = Header {
            version,
            ..header("quest bits", 1)
        };
        let texts = [
            text_of(&header).unwrap(),
            character_text,
            text_of(&hero()).unwrap(),
            text_of(&older_scripts()).unwrap(),
            text_of(&World::default()).unwrap(),
            text_of(&Live::default()).unwrap(),
        ];
        let entries = [HEADER, CHARACTER, HERO, SCRIPTS, WORLD, LIVE]
            .into_iter()
            .zip(&texts)
            .map(|(name, text)| (name, text.as_bytes()))
            .collect::<Vec<_>>();
        write_parts(&path, &entries).unwrap();
        let bits = read(&path).unwrap().character.quest_bits;
        let wanted = if version < QUEST_BITS_KEPT {
            character().quest_bits
        } else {
            QuestBits::default()
        };
        assert_eq!(bits, wanted, "{version}");
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_hero_loaded_with_over_a_second_of_form_50_loses_every_drowning_55() {
    use opensacred_rules::arts::{DROWNS, FORMED};
    use opensacred_rules::fight::Effect;
    let mut effects = Effects::default();
    effects.add(Effect::new(FORMED, 0.0), 2.0);
    effects.add(Effect::new(DROWNS, 1.0), 5.0);
    effects.add(Effect::new(DROWNS, 2.0), 4.0);
    clean_loaded_effects(&mut effects);
    assert!(effects.holds(FORMED));
    assert!(!effects.holds(DROWNS));
    // With 1 s or less of effect 50 left, drowning stays.
    let mut ending = Effects::default();
    ending.add(Effect::new(FORMED, 0.0), 1.0);
    ending.add(Effect::new(DROWNS, 1.0), 5.0);
    clean_loaded_effects(&mut ending);
    assert!(ending.holds(DROWNS));
}

#[test]
fn restore_and_resume_preserve_cleaned_hero_effects_knock_marks_and_npc_sources() {
    use bevy::ecs::system::RunSystemOnce;
    use opensacred_rules::arts::{DROWNS, FORMED};
    use opensacred_rules::fight::{Effect, Poison};

    let run_case = |populate_hero_doing: bool| {
        // Prepare a saved hero with Daemon form 50 (> 1 s), drowning 55, and an NPC-sourced
        // poison effect mapped into `refs`.
        let mut source_app = App::new();
        source_app.add_plugins(crate::names::NamesPlugin);
        let source_npc = source_app
            .world_mut()
            .spawn(crate::names::Named(crate::names::Id::Born(4)))
            .id();
        let mut raw_effects = Effects::default();
        raw_effects.add(Effect::new(FORMED, 0.0), 2.0);
        raw_effects.add(Effect::new(DROWNS, 1.0), 5.0);
        raw_effects.poison(
            Poison {
                whole: 4,
                value: 0.4,
                seconds: 12.0,
                gathered: 3,
            },
            source_npc,
        );
        let mut refs = Refs::default();
        let saved_effects = crate::names::mapped(
            raw_effects.clone(),
            &mut Saving {
                world: source_app.world(),
                refs: &mut refs,
            },
        );

        let mut saved_hero = hero();
        saved_hero.effects = saved_effects.clone();
        saved_hero.marks = crate::fight::KnockMarks::FIRST;

        let hero_doing = if populate_hero_doing {
            // Simulate an older save's `live.ron` holding an uncleaned hero `effects` copy
            // and `marks: None`.
            crate::doings::Doing::with_effects_and_marks(Some(saved_effects), None)
        } else {
            crate::doings::Doing::default()
        };
        let live = Live {
            refs,
            doings: crate::doings::Doings(vec![(crate::names::Id::Hero, hero_doing)]),
            ..Live::default()
        };

        let mut app = App::new();
        app.add_plugins((
            bevy::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            crate::names::NamesPlugin,
        ));
        let hero_entity = app
            .world_mut()
            .spawn((
                crate::names::Named(crate::names::Id::Hero),
                Body::standing(),
                Transform::default(),
                crate::fight::Base(opensacred_rules::fight::Base::default()),
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
            ))
            .id();
        app.insert_resource(Restore(
            Box::new((character(), saved_hero)),
            Box::default(),
            Box::new(live),
        ));

        // `restore` runs before sectors spawn NPCs (`Id::Born(4)` is not in `Names` yet).
        app.world_mut().run_system_once(restore).unwrap();
        assert!(app.world().contains_resource::<Resuming>());

        // Sectors spawn the NPC before `resume` completes.
        let loaded_npc = app
            .world_mut()
            .spawn(crate::names::Named(crate::names::Id::Born(4)))
            .id();
        app.world_mut().run_system_once(resume).unwrap();
        assert!(!app.world().contains_resource::<Resuming>());

        let effects = app.world().get::<Effects>(hero_entity).unwrap();
        assert!(effects.holds(FORMED));
        assert!(
            !effects.holds(DROWNS),
            "drowning 55 must stay removed after resume (populate_hero_doing={populate_hero_doing})"
        );
        let poison_sources: Vec<Entity> = effects
            .timed()
            .iter()
            .filter_map(|timed| timed.source)
            .collect();
        assert_eq!(
            poison_sources,
            vec![loaded_npc],
            "NPC effect source must resolve at resume rather than be lost in restore"
        );
        assert_eq!(
            app.world()
                .get::<crate::fight::KnockMarks>(hero_entity)
                .map(|marks| marks.0),
            Some(crate::fight::KnockMarks::FIRST),
            "hero KnockMarks must survive resume (populate_hero_doing={populate_hero_doing})"
        );
    };

    run_case(true);
    run_case(false);
}

#[test]
fn put_character_on_import_normalizes_night_vampiress_base_to_day_form() {
    let day_attrs = [18, 22, 14, 16, 12, 10];
    let night_attrs = [34, 28, 20, 24, 16, 12];

    for with_forms in [true, false] {
        let mut world = bevy::prelude::World::new();
        if with_forms {
            world.insert_resource(crate::forms::Forms::for_test_bases(
                false,
                day_attrs,
                night_attrs,
            ));
        }
        let day_base = opensacred_rules::fight::Base {
            attributes: day_attrs,
            night: false,
            ..opensacred_rules::fight::Base::default()
        };
        let hero_entity = world
            .spawn((
                Body::standing(),
                crate::fight::Base(day_base),
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
            ))
            .id();
        let mut night_character = character();
        night_character.class = Class::Vampiress;
        night_character.base.attributes = night_attrs;
        night_character.base.night = true;

        put_character(&mut world, hero_entity, &night_character, None);
        let loaded = world.get::<crate::fight::Base>(hero_entity).unwrap().0;
        assert_eq!(
            loaded.attributes, day_attrs,
            "with_forms={with_forms}: imported Vampiress must keep day base attributes"
        );
        assert!(
            !loaded.night,
            "with_forms={with_forms}: imported Vampiress must start with night == false"
        );
    }
}

#[test]
fn put_character_hydrates_static_base_fields_from_active_tables_and_reads_full_or_slim_ron() {
    let active_base = opensacred_rules::fight::Base {
        id: 1,
        attributes: [25, 21, 19, 17, 15, 13],
        bonus: [[1, 2], [3, 4], [5, 6], [7, 8], [9, 10], [11, 12]],
        bonus_value: [5, 10, 15, 20, 25, 30],
        bonus_class: [1, 0, 2, 0, 3, 0],
        damping: [
            [10, 20, 30, 40, 50],
            [11, 21, 31, 41, 51],
            [12, 22, 32, 42, 52],
            [13, 23, 33, 43, 53],
        ],
        experience: [120, 240],
        learnable: [2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30, 32],
        ..opensacred_rules::fight::Base::default()
    };
    let mut stale_saved = character();
    stale_saved.base = opensacred_rules::fight::Base {
        id: 77,
        attributes: [1, 2, 3, 4, 5, 6],
        bonus: [[9, 9]; 6],
        bonus_value: [88; 6],
        bonus_class: [7; 6],
        damping: [[99; 5]; 4],
        experience: [900, 901],
        skills: [12, 25, 4, 0, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0],
        extras: [3, 4, 5, 6, 7, 8],
        levels: [2, 1, 3, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0],
        learnable: [99; 16],
        night: false,
        vision: false,
        horse_pace: None,
        hardened: opensacred_rules::fight::Hardened::Platinum,
    };

    for health in [Some(99), None] {
        let mut world = bevy::prelude::World::new();
        let hero_entity = world
            .spawn((
                Body::standing(),
                crate::fight::Base(active_base),
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
            ))
            .id();
        put_character(&mut world, hero_entity, &stale_saved, health);
        let loaded = world.get::<crate::fight::Base>(hero_entity).unwrap().0;
        assert_eq!(loaded.id, active_base.id);
        assert_eq!(loaded.attributes, active_base.attributes);
        assert_eq!(loaded.bonus, active_base.bonus);
        assert_eq!(loaded.bonus_value, active_base.bonus_value);
        assert_eq!(loaded.bonus_class, active_base.bonus_class);
        assert_eq!(loaded.damping, active_base.damping);
        assert_eq!(loaded.experience, active_base.experience);
        assert_eq!(loaded.learnable, active_base.learnable);
        assert_eq!(loaded.hardened, active_base.hardened);
        assert_eq!(loaded.skills, stale_saved.base.skills);
        assert_eq!(loaded.extras, stale_saved.base.extras);
        assert_eq!(loaded.levels, stale_saved.base.levels);
    }

    // Full RON `Character` (as written by existing saves/exports) round-trips cleanly.
    let full_text = text_of(&stale_saved).unwrap();
    let read_full: Character = ron::from_str(&full_text).unwrap();
    assert_eq!(read_full.base, stale_saved.base);

    // Slim RON `Base` (omitting static table fields) also deserializes cleanly.
    let slim_base = "(skills: (12, 25, 4, 0, 0, 0, 0, 7), extras: (3, 4, 5, 6, 7, 8), levels: (2, 1, 3, 0, 0, 0, 0, 5))";
    let read_slim: opensacred_rules::fight::Base = ron::from_str(slim_base).unwrap();
    assert_eq!(read_slim.skills[..8], [12, 25, 4, 0, 0, 0, 0, 7]);
    assert_eq!(read_slim.extras, [3, 4, 5, 6, 7, 8]);
    assert_eq!(read_slim.levels[..8], [2, 1, 3, 0, 0, 0, 0, 5]);
}

#[test]
fn put_character_clears_held_item_on_import_and_preserves_it_on_load() {
    let held = crate::pickup::Held {
        key: 9,
        dropped: opensacred_rules::drops::Dropped {
            kind: opensacred_rules::drops::Kind::Weapon,
            item: 1853,
            level: 1,
            key: 9,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        },
        size: (1, 2),
    };
    let mut source_pack = Pack::default();
    source_pack.held = Some(held.clone());
    let hero_with_held = Character {
        pack: source_pack.kept(),
        ..character()
    };

    // Import (`health == None`) clears any cursor item even if a hero file carried one.
    let mut import_world = bevy::prelude::World::new();
    import_world.insert_resource(Pack::default());
    let import_hero = import_world
        .spawn((
            Body::standing(),
            crate::fight::Base(opensacred_rules::fight::Base::default()),
            Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ))
        .id();
    put_character(&mut import_world, import_hero, &hero_with_held, None);
    assert_eq!(import_world.resource::<Pack>().held, None);

    // Full-save load (`health == Some(_)`) preserves the saved cursor item (#2822).
    let mut load_world = bevy::prelude::World::new();
    load_world.insert_resource(Pack::default());
    let load_hero = load_world
        .spawn((
            Body::standing(),
            crate::fight::Base(opensacred_rules::fight::Base::default()),
            Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ))
        .id();
    put_character(&mut load_world, load_hero, &hero_with_held, Some(99));
    assert_eq!(load_world.resource::<Pack>().held, Some(held));
}

#[test]
fn put_character_restores_unlocked_portals_on_both_load_and_import() {
    let mask = (1 << 0) | (1 << 12) | (1 << 14);
    let saved = Character {
        portals: mask,
        ..character()
    };
    for health in [Some(100), None] {
        let mut world = bevy::prelude::World::new();
        let hero_entity = world
            .spawn((
                Body::standing(),
                crate::fight::Base(opensacred_rules::fight::Base::default()),
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
            ))
            .id();
        put_character(&mut world, hero_entity, &saved, health);
        assert_eq!(world.resource::<crate::portals::Unlocked>().0, mask);
    }
}

#[test]
fn prune_unknown_drops_removed_items_from_pack_cursor_and_town_stash() {
    let make_dropped = |item: u32| opensacred_rules::drops::Dropped {
        kind: opensacred_rules::drops::Kind::Rune,
        item,
        level: 1,
        key: 0,
        quality: 0,
        amount: 1,
        values: None,
        named: None,
        socketed: Vec::new(),
        name_key: 0,
        script: None,
    };
    let mut pack = Pack::default();
    assert!(pack.put(make_dropped(5767), (0, 0), (1, 1)));
    assert!(pack.put(make_dropped(5776), (1, 0), (1, 1)));
    pack.held = Some(crate::pickup::Held {
        key: 3,
        dropped: make_dropped(5635),
        size: (1, 1),
    });
    let mut stash = Chest::default();
    stash.items.push((10, make_dropped(5767)));
    let _ = stash.grid.put(10, (0, 0), (1, 1));
    stash.items.push((11, make_dropped(5776)));
    let _ = stash.grid.put(11, (1, 0), (1, 1));

    let valid_item = opensacred_data::tables::Item {
        slot: 5767,
        kind: 34,
        class: 1,
        subclass: 8,
        name: String::new(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0, 0, 0, 0, 0, 0, 28 << 16, 0],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0, 0, 0, 0, 1085 << 16, 0, 0, 0, 0, 0],
    };
    let mut app = App::new();
    app.insert_resource(drops::Tables::of_items(&[]).with_catalogue(&[valid_item]))
        .insert_resource(pack)
        .insert_resource(stash)
        .insert_resource(PruneUnknown)
        .add_systems(Update, prune_unknown);
    app.update();

    let pack = app.world().resource::<Pack>();
    let pack_ids: Vec<u32> = pack.items.iter().map(|(_, d)| d.item).collect();
    assert_eq!(pack_ids, vec![5767]);
    assert_eq!(pack.grid.items.len(), 1);
    assert!(pack.held.is_none());

    let stash = app.world().resource::<Chest>();
    let stash_ids: Vec<u32> = stash.items.iter().map(|(_, d)| d.item).collect();
    assert_eq!(stash_ids, vec![5767]);
    assert_eq!(stash.grid.items.len(), 1);
    assert!(app.world().get_resource::<PruneUnknown>().is_none());
}

#[test]
fn put_character_on_import_merges_explored_land_and_marks_sectors_visited_only() {
    let mut imported_explored = Explored::default();
    let mut bits = [0u8; opensacred_rules::explored::BYTES];
    bits[5] = 0b0010_0100;
    assert!(imported_explored.insert_sector((53, 39), &bits));
    let mut second_bits = [0u8; opensacred_rules::explored::BYTES];
    second_bits[0] = 0x01;
    assert!(imported_explored.insert_sector((41, 48), &second_bits));

    let saved = Character {
        explored: imported_explored,
        ..character()
    };

    // Import merges into existing `Land` and marks sectors `visited` without touching
    // `seen`, `entered`, or `frontier`.
    let mut world = bevy::prelude::World::new();
    let mut land = Land::default();
    let mut spawn_bits = [0u8; opensacred_rules::explored::BYTES];
    spawn_bits[0] = 0x80;
    assert!(land.0.insert_sector((97, 60), &spawn_bits));
    world.insert_resource(land);
    let sectors = Sectors::new_game();
    let base_frontier = sectors.frontier();
    world.insert_resource(MapSectors(sectors));
    let hero_entity = world
        .spawn((
            Body::standing(),
            crate::fight::Base(opensacred_rules::fight::Base::default()),
            Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ))
        .id();

    put_character(&mut world, hero_entity, &saved, None);

    let land = world.resource::<Land>();
    assert_eq!(land.0.bits((97, 60)), Some(spawn_bits.as_slice()));
    assert_eq!(land.0.bits((53, 39)), Some(bits.as_slice()));
    assert_eq!(land.0.bits((41, 48)), Some(second_bits.as_slice()));

    let sectors = world.resource::<MapSectors>();
    assert!(sectors.0.visited((53, 39)));
    assert!(sectors.0.visited((41, 48)));
    assert!(!sectors.0.entered((53, 39)));
    assert!(!sectors.0.seen((53, 39)));
    assert_eq!(sectors.0.entered_count(), 3);
    assert_eq!(sectors.0.frontier(), base_frontier);

    // Full-save load (`health == Some(_)`) leaves `Land` and `MapSectors` to `restore_world`.
    let mut load_world = bevy::prelude::World::new();
    load_world.insert_resource(Land::default());
    load_world.insert_resource(MapSectors(Sectors::new_game()));
    let load_hero = load_world
        .spawn((
            Body::standing(),
            crate::fight::Base(opensacred_rules::fight::Base::default()),
            Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ))
        .id();
    put_character(&mut load_world, load_hero, &saved, Some(99));
    assert!(!load_world.resource::<Land>().0.holds((53, 39)));
    assert!(!load_world.resource::<MapSectors>().0.visited((53, 39)));

    // Legacy RON `Sectors` without `visited` still counts `entered` as visited.
    let legacy: Sectors = ron::from_str("(seen: [(33, 39)], entered: [(33, 39)])").unwrap();
    assert!(legacy.visited((33, 39)));
    assert_eq!(legacy.entered_count(), 1);
}

#[test]
fn put_character_on_import_restores_timed_effects_strips_transient_ids_and_recomputes_stats() {
    use opensacred_rules::arts::{DROWNS, FORMED, NIGHT_FORM};
    use opensacred_rules::fight::Effect;
    use opensacred_rules::fight::effects::{ATTACK, DAMAGE_OF};
    use opensacred_rules::set_bonuses::SPRING_MARK;

    let make_world = |night_character: bool, formed_left: f32| {
        let mut world = bevy::prelude::World::new();
        world.insert_resource(crate::fight::Rules::default());
        world.insert_resource(crate::fight::Experience::default());
        let base = opensacred_rules::fight::Base {
            attributes: [20; 6],
            ..opensacred_rules::fight::Base::default()
        };
        let combat = opensacred_rules::fight::combat(
            &base,
            1,
            opensacred_rules::fight::Holds::default(),
            &[],
            &opensacred_rules::fight::Rules::default(),
        );
        let dummy_source = world.spawn_empty().id();
        let hero_entity = world
            .spawn((
                Body::standing(),
                crate::fight::Base(base),
                crate::fight::Combat(combat),
                crate::fight::Regenerates::new(0.0),
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
            ))
            .id();

        let mut effects = Effects::default();
        // Surviving buff: effect 1 (`ATTACK`) raises `A`'s multiplier (`0x5796A0`).
        effects.add_from(Effect::new(ATTACK, 0.5), 60.0, dummy_source);
        effects.add(Effect::new(NIGHT_FORM, 0.0), 30.0);
        effects.add(Effect::new(DAMAGE_OF, 25.0), 40.0);
        effects.add(Effect::new(SPRING_MARK, 0.0), 10.0);
        effects.add(Effect::new(FORMED, 0.0), formed_left);
        effects.add(Effect::new(DROWNS, 1.0), 15.0);

        let mut saved = character();
        saved.base = base;
        saved.base.night = night_character;
        saved.effects = effects;

        put_character(&mut world, hero_entity, &saved, None);
        (world, hero_entity, combat.attack)
    };

    // Night-form import with Daemon form 50 > 1 s: strips 22, 33, 40, and 55; keeps 32 and 50;
    // clears entity sources; recomputes `Combat` so effect 32 increases attack.
    let (world, hero_entity, base_attack) = make_world(true, 2.0);
    let loaded = world.get::<Effects>(hero_entity).unwrap();
    assert!(loaded.holds(ATTACK));
    assert!(loaded.holds(FORMED));
    assert!(!loaded.holds(NIGHT_FORM));
    assert!(!loaded.holds(DAMAGE_OF));
    assert!(!loaded.holds(SPRING_MARK));
    assert!(!loaded.holds(DROWNS));
    assert!(loaded.timed().iter().all(|t| t.source.is_none()));
    assert!(
        world
            .get::<crate::fight::Combat>(hero_entity)
            .unwrap()
            .0
            .attack
            > base_attack,
        "refit must reflect surviving imported timed effects"
    );

    // Day-form import with Daemon form 50 <= 1 s: strips 33 and 40, keeps 55 (<= 1 s), and
    // does not strip 22 without `reverted_night`.
    let (world_day, hero_day, _) = make_world(false, 1.0);
    let loaded_day = world_day.get::<Effects>(hero_day).unwrap();
    assert!(loaded_day.holds(ATTACK));
    assert!(loaded_day.holds(DROWNS));
    assert!(loaded_day.holds(NIGHT_FORM));
    assert!(!loaded_day.holds(DAMAGE_OF));
    assert!(!loaded_day.holds(SPRING_MARK));
}

#[test]
fn put_character_on_import_reverts_night_vampiress_and_resets_day_art_cooldowns_only() {
    use opensacred_rules::arts::{Entry, Table};

    let make_entry = |art: u16, time: f32| Entry {
        table: Table::WeaponArts,
        art,
        level: 1,
        bonus: 0,
        flags: 0,
        time,
        factor: 1.0,
        remaining: 0.0,
    };
    let mut arts = Arts::default();
    for (idx, &day_art) in crate::forms::DAY_ARTS.iter().enumerate() {
        arts.entries.push(make_entry(day_art, 10.0 + idx as f32));
    }
    // Night art 1029 must keep its remaining regeneration untouched.
    arts.entries.push(make_entry(1029, 18.0));

    let run = |night_exported: bool| {
        let mut world = bevy::prelude::World::new();
        let day_attrs = [18, 22, 14, 16, 12, 10];
        let night_attrs = [34, 28, 20, 24, 16, 12];
        world.insert_resource(crate::forms::Forms::for_test_bases(
            false,
            day_attrs,
            night_attrs,
        ));
        world.insert_resource(crate::arts::HeroArts::default());
        let day_base = opensacred_rules::fight::Base {
            attributes: day_attrs,
            night: false,
            ..opensacred_rules::fight::Base::default()
        };
        let hero_entity = world
            .spawn((
                Body::standing(),
                crate::fight::Base(day_base),
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
            ))
            .id();
        let mut saved = character();
        saved.class = Class::Vampiress;
        saved.arts = arts.clone();
        saved.base.attributes = if night_exported {
            night_attrs
        } else {
            day_attrs
        };
        saved.base.night = night_exported;

        put_character(&mut world, hero_entity, &saved, None);
        let loaded_arts = world.resource::<crate::arts::HeroArts>().arts.clone();
        let loaded_base = world.get::<crate::fight::Base>(hero_entity).unwrap().0;
        (loaded_base, loaded_arts)
    };

    let (night_base, night_arts) = run(true);
    assert!(!night_base.night);
    for &day_art in &crate::forms::DAY_ARTS {
        let entry = night_arts
            .entries
            .iter()
            .find(|e| e.art == day_art)
            .unwrap();
        assert_eq!(
            entry.remaining, entry.time,
            "night-form import must set day art {day_art} remaining to full time"
        );
        assert!(entry.remaining > 0.0);
    }
    let night_only = night_arts.entries.iter().find(|e| e.art == 1029).unwrap();
    assert_eq!(night_only.remaining, 0.0);

    let (_, day_arts) = run(false);
    for entry in &day_arts.entries {
        assert_eq!(
            entry.remaining, 0.0,
            "day-form import must not reset art {} cooldown",
            entry.art
        );
    }
}

#[test]
fn reads_pre_170_save_with_legacy_bevy_0_20_entity_bits() {
    let dir = std::env::temp_dir().join(format!("opensacred-legacy-bits-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("legacy169.sav");

    let mut refs = Refs::default();
    let mut world = bevy::prelude::World::new();
    let hero_ent = world
        .spawn(crate::names::Named(crate::names::Id::Hero))
        .id();
    let mapped_hero = {
        let mut saving = Saving {
            world: &world,
            refs: &mut refs,
        };
        crate::names::mapped(hero_ent, &mut saving)
    };
    let mut effects = Effects::default();
    effects.add_from(
        opensacred_rules::fight::Effect::new(1, 1.0),
        10.0,
        mapped_hero,
    );
    let mut header = header("legacy", 1);
    let ch = character();
    let mut hero = hero();
    hero.effects = effects;
    let scripts = Scripts {
        seed: 1,
        scripts: crate::scripts::Saved {
            state: opensacred_rules::quests::Scripts::default(),
            done: Vec::new(),
            rng: opensacred_rules::spawning::Rng::of(1, 2, 3),
            mode: crate::scripts::Mode::default(),
        },
        npcs: crate::npcs::Saved::default(),
    };
    let world_part = World::default();
    let live = Live {
        refs,
        ..Live::default()
    };

    // Write a v170 save first and confirm clean 1-based Refs index (`Some(1)`).
    write(
        &path,
        (&header, None),
        (&ch, &hero),
        (&scripts, &world_part, &live),
    )
    .unwrap();
    let v170 = read(&path).unwrap();
    assert_eq!(v170.hero.effects.timed()[0].source, Some(mapped_hero));

    // Rewrite header as version 169 and hero.ron's source as legacy Bevy 0.20 `to_bits()`.
    header.version = 169;
    let hero_ron = text_of(&hero).unwrap().replace(
        "source: Some(1)",
        &format!("source: Some({})", mapped_hero.to_bits()),
    );
    assert!(hero_ron.contains(&mapped_hero.to_bits().to_string()));
    let entries = [
        (HEADER, text_of(&header).unwrap().into_bytes()),
        (CHARACTER, text_of(&ch).unwrap().into_bytes()),
        (HERO, hero_ron.into_bytes()),
        (SCRIPTS, text_of(&scripts).unwrap().into_bytes()),
        (WORLD, text_of(&world_part).unwrap().into_bytes()),
        (LIVE, text_of(&live).unwrap().into_bytes()),
    ];
    let borrowed: Vec<(&str, &[u8])> = entries.iter().map(|(n, b)| (*n, b.as_slice())).collect();
    write_parts(&path, &borrowed).unwrap();

    let v169 = read(&path).unwrap();
    assert_eq!(v169.hero.effects.timed()[0].source, Some(mapped_hero));
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn put_character_clamps_out_of_range_weapon_set_and_art_slot_indices() {
    let mut world = bevy::prelude::World::new();
    let hero_ent = world
        .spawn((
            crate::fight::Base(opensacred_rules::fight::Base::default()),
            Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ))
        .id();
    let mut ch = character();
    ch.sets.selected = crate::sets::SETS + 4;
    ch.slots.selected = crate::art_slots::SLOTS + 4;

    put_character(&mut world, hero_ent, &ch, Some(50));

    assert_eq!(world.resource::<WeaponSets>().selected, 0);
    assert_eq!(world.resource::<ArtSlots>().selected, 0);
}

#[test]
fn leave_clears_transient_restore_resources_while_preserving_incoming_load() {
    let mut app = App::new();
    app.init_resource::<Waiting>()
        .init_resource::<AutoSaves>()
        .init_resource::<Asked>()
        .insert_resource(Held(true))
        .insert_resource(Resuming {
            live: Live::default(),
            hero_effects: Effects::default(),
            creature_effects: Vec::new(),
            frames: 5,
        })
        .insert_resource(WalkOn(Walk {
            to: (10.0, 0.0, 20.0),
            floor: None,
        }))
        .insert_resource(RideOn {
            horse: Entity::PLACEHOLDER,
            health: 50,
        })
        .insert_resource(drops::Again(Vec::new()))
        .insert_resource(PruneUnknown)
        .insert_resource(Filling::new())
        .insert_resource(Restore(
            Box::new((character(), hero())),
            Box::default(),
            Box::default(),
        ))
        .add_systems(Update, leave);

    app.update();

    let world = app.world();
    assert!(!world.resource::<Held>().0);
    assert!(!world.contains_resource::<Resuming>());
    assert!(!world.contains_resource::<WalkOn>());
    assert!(!world.contains_resource::<RideOn>());
    assert!(!world.contains_resource::<drops::Again>());
    assert!(!world.contains_resource::<PruneUnknown>());
    assert!(!world.contains_resource::<Filling>());
    assert!(world.contains_resource::<Restore>());
}

#[test]
fn restore_and_resume_resolve_follower_and_horse_effect_sources() {
    use bevy::ecs::system::RunSystemOnce;
    use opensacred_rules::fight::Poison;

    let mut source_app = App::new();
    source_app.add_plugins(crate::names::NamesPlugin);
    let source_npc = source_app
        .world_mut()
        .spawn(crate::names::Named(crate::names::Id::Born(4)))
        .id();
    let mut raw_effects = Effects::default();
    raw_effects.poison(
        Poison {
            whole: 3,
            value: 0.5,
            seconds: 10.0,
            gathered: 2,
        },
        source_npc,
    );
    let mut refs = Refs::default();
    let saved_effects = crate::names::mapped(
        raw_effects,
        &mut Saving {
            world: source_app.world(),
            refs: &mut refs,
        },
    );

    let mut app = App::new();
    app.add_plugins((
        bevy::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        crate::names::NamesPlugin,
    ));
    let _hero = app
        .world_mut()
        .spawn((
            crate::names::Named(crate::names::Id::Hero),
            Body::standing(),
            Transform::default(),
            crate::fight::Base(opensacred_rules::fight::Base::default()),
            Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ))
        .id();
    let follower_entity = app
        .world_mut()
        .spawn((
            crate::names::Named(crate::names::Id::Born(10)),
            Effects::default(),
        ))
        .id();
    let horse_entity = app
        .world_mut()
        .spawn((
            crate::names::Named(crate::names::Id::Born(11)),
            Effects::default(),
        ))
        .id();

    let live = Live {
        refs,
        ..Live::default()
    };
    app.insert_resource(Resuming {
        live,
        hero_effects: Effects::default(),
        creature_effects: vec![
            (follower_entity, saved_effects.clone()),
            (horse_entity, saved_effects),
        ],
        frames: 0,
    });

    // Sectors spawn the source NPC into `Names` before `resume` completes.
    let loaded_npc = app
        .world_mut()
        .spawn(crate::names::Named(crate::names::Id::Born(4)))
        .id();
    app.world_mut().run_system_once(resume).unwrap();
    assert!(!app.world().contains_resource::<Resuming>());

    for (label, entity) in [("follower", follower_entity), ("horse", horse_entity)] {
        let effects = app.world().get::<Effects>(entity).unwrap();
        let sources: Vec<Entity> = effects
            .timed()
            .iter()
            .filter_map(|timed| timed.source)
            .collect();
        assert_eq!(
            sources,
            vec![loaded_npc],
            "{label} effect source must resolve at resume once NPCs enter Names"
        );
    }
}

#[test]
fn quick_keys_queues_refused_notice_when_blocked_or_hero_dead() {
    use bevy::input::ButtonState;
    use bevy::input::keyboard::{Key, KeyCode, KeyboardInput};

    let mut app = App::new();
    app.add_plugins((bevy::MinimalPlugins, bevy::input::InputPlugin))
        .init_resource::<Asked>()
        .init_resource::<crate::save_notice::Notice>()
        .add_systems(Update, quick_keys);
    let hero = app
        .world_mut()
        .spawn((
            Body::standing(),
            Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ))
        .id();
    app.update();

    let press_f9 = |app: &mut App| {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            app.world_mut().write_message(KeyboardInput {
                key_code: KeyCode::F9,
                logical_key: Key::F9,
                state,
                text: None,
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
            app.update();
        }
        (
            app.world_mut().resource_mut::<Asked>().0.take(),
            app.world()
                .resource::<crate::save_notice::Notice>()
                .pending(),
        )
    };

    // Allowed while alive: queues save, waits for write completion before showing notice.
    assert_eq!(press_f9(&mut app), (Some(Quick::Save), None));

    // Refused while town stash is open.
    app.insert_resource(crate::town_stash::Opened(Some(Entity::PLACEHOLDER)));
    assert_eq!(
        press_f9(&mut app),
        (None, Some(crate::save_notice::Kind::Refused))
    );
    app.insert_resource(crate::town_stash::Opened(None));
    app.insert_resource(crate::save_notice::Notice::default());

    // Refused while dialogue is open.
    app.insert_resource(crate::talk::Shown::of(Entity::PLACEHOLDER));
    assert_eq!(
        press_f9(&mut app),
        (None, Some(crate::save_notice::Kind::Refused))
    );
    app.world_mut().remove_resource::<crate::talk::Shown>();
    app.insert_resource(crate::save_notice::Notice::default());

    // Refused while hero is dead (docs/decisions/saves.md, "Dead hero not saved").
    app.world_mut().get_mut::<Health>(hero).unwrap().current = 0;
    assert_eq!(
        press_f9(&mut app),
        (None, Some(crate::save_notice::Kind::Refused))
    );
}

#[test]
fn waited_quick_save_queues_saved_refused_and_failed_notices() {
    let dir = scratch("quick-save-notice");
    let (mut world, saves_dir) = saveable_world(&dir);
    world.init_resource::<crate::save_notice::Notice>();

    // Successful quick save queues Kind::Saved.
    picture_first(&mut world, Waits::Quick);
    world.resource_mut::<crate::save_picture::Taken>().count = 1;
    waited(&mut world);
    assert_eq!(
        world.resource::<crate::save_notice::Notice>().pending(),
        Some(crate::save_notice::Kind::Saved)
    );

    // Autosave leaves the quick-save notice untouched.
    world.insert_resource(crate::save_notice::Notice::default());
    picture_first(&mut world, Waits::Auto(30000));
    world.resource_mut::<crate::save_picture::Taken>().count = 2;
    waited(&mut world);
    assert_eq!(
        world.resource::<crate::save_notice::Notice>().pending(),
        None
    );

    // Hero dying between capture and write queues Kind::Refused.
    {
        let mut heroes = world.query_filtered::<&mut Health, With<Body>>();
        heroes.iter_mut(&mut world).next().unwrap().current = 0;
    }
    picture_first(&mut world, Waits::Quick);
    world.resource_mut::<crate::save_picture::Taken>().count = 3;
    waited(&mut world);
    assert_eq!(
        world.resource::<crate::save_notice::Notice>().pending(),
        Some(crate::save_notice::Kind::Refused)
    );

    // Write failure with an alive hero (blocked saves directory) queues Kind::Failed.
    {
        let mut heroes = world.query_filtered::<&mut Health, With<Body>>();
        heroes.iter_mut(&mut world).next().unwrap().current = 100;
    }
    fs::remove_dir_all(&saves_dir).unwrap();
    fs::write(&saves_dir, b"not a directory").unwrap();
    world.insert_resource(crate::save_notice::Notice::default());
    picture_first(&mut world, Waits::Quick);
    world.resource_mut::<crate::save_picture::Taken>().count = 4;
    waited(&mut world);
    assert_eq!(
        world.resource::<crate::save_notice::Notice>().pending(),
        Some(crate::save_notice::Kind::Failed)
    );

    let _ = fs::remove_dir_all(&dir);
}
