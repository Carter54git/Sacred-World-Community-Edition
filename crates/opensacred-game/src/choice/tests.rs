use super::*;

/// The original eight-class pedestal order from `0x9E3248` (`tables/figures.ron`), used by tests.
const DEFAULT_CLASSES: [Class; 8] = [
    Class::Gladiator,
    Class::Seraphim,
    Class::Daemon,
    Class::Dwarf,
    Class::WoodElf,
    Class::Mage,
    Class::DarkElf,
    Class::Vampiress,
];

fn class_look(pedestal: usize, class: Class) -> Look {
    Look {
        stand: Stand { class, saved: None },
        pedestal,
        window: Rect::from_corners(Vec2::ZERO, Vec2::splat(100.0)),
        place: Transform::IDENTITY,
        model: None,
        idle: String::new(),
        held: Vec::new(),
    }
}

#[test]
fn the_arrows_choose_the_figures_in_the_screens_order() {
    let class = |chosen: Option<Class>, by| {
        DEFAULT_CLASSES[step(
            chosen.and_then(|c| DEFAULT_CLASSES.iter().position(|&o| o == c)),
            DEFAULT_CLASSES.len(),
            by,
        )]
    };
    assert_eq!(class(None, 1), Class::Gladiator);
    assert_eq!(class(None, -1), Class::Vampiress);
    assert_eq!(class(Some(Class::Gladiator), 1), Class::Seraphim);
    assert_eq!(class(Some(Class::Gladiator), -1), Class::Vampiress);
    assert_eq!(class(Some(Class::Vampiress), 1), Class::Gladiator);
    assert_eq!(class(Some(Class::Dwarf), 1), Class::WoodElf);
}

#[test]
fn a_saved_hero_of_the_underworlds_level_is_chosen_with_its_name_and_difficulties() {
    let words = Words::default();
    let saved = |level, highest| Stand {
        class: Class::Dwarf,
        saved: Some(Saved {
            name: "Hero".into(),
            level,
            highest,
            slot: 6,
            version: crate::saves::VERSION,
        }),
    };
    let mut choice = Choice::default();
    choice.stands[6] = Some(saved(29, highest_won(&[false; 6])));
    choice.stands[0] = Some(saved(24, 0));
    choice.stands[1] = Some(saved(
        25,
        highest_won(&[true, true, false, false, false, false]),
    ));
    // A free pedestal and a hero below level 25 are not chosen (`0x70CA30`).
    choose(&mut choice, &words, 3);
    choose(&mut choice, &words, 0);
    assert_eq!(choice.chosen, None);
    // A hero that won nothing is offered bronze and silver; one that won silver, gold too.
    choose(&mut choice, &words, 6);
    assert_eq!(choice.chosen, Some(6));
    assert_eq!(choice.name, "Hero");
    assert_eq!(choice.offered, [Difficulty::Bronze, Difficulty::Silver]);
    choose(&mut choice, &words, 1);
    assert_eq!(choice.offered.len(), 3);
    // Niobium is the last, however high the hero won.
    assert_eq!(offered_to(highest_won(&[true; 6])), Difficulty::ALL);
}

/// While the difficulties' list is open, the button under the cursor lights beneath it and
/// the others go out (#3998); once it is closed, their own hover lights them.
#[test]
fn the_buttons_beneath_the_open_list_light_under_the_cursor() {
    let mut world = World::new();
    // At a scale of 2, the pointer's logical place over Import's middle.
    let mut window = Window::default();
    window.resolution.set_scale_factor(2.0);
    world.spawn((window, PrimaryWindow));
    world.insert_resource(crate::hud::Pointer(Some(Vec2::new(256.0, 332.0))));
    let list = world.spawn((Part::List, Visibility::Inherited)).id();
    let word = |world: &mut World, rect: Rect, lit: bool| {
        world
            .spawn((
                Word { lit, greyed: false },
                ComputedNode {
                    size: rect.size(),
                    ..ComputedNode::DEFAULT
                },
                UiGlobalTransform::from_translation(rect.center()),
                InheritedVisibility::VISIBLE,
            ))
            .id()
    };
    let import = word(&mut world, IMPORT_BUTTON.0, false);
    let back = word(&mut world, BACK_BUTTON.0, true);
    let lit = |world: &World, entity| world.get::<Word>(entity).is_some_and(|word| word.lit);
    world.run_system_cached(light_beneath).unwrap();
    assert!(lit(&world, import));
    assert!(!lit(&world, back));
    // Closed: the buttons' own hover tells.
    world.entity_mut(list).insert(Visibility::Hidden);
    world.entity_mut(back).insert(Word {
        lit: true,
        greyed: false,
    });
    world.run_system_cached(light_beneath).unwrap();
    assert!(lit(&world, back));
}

#[test]
fn a_saved_hero_starts_in_its_classs_tree_of_the_add_on() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
        .init_state::<AppState>()
        .init_resource::<Request>();
    let mut choice = Choice::default();
    choice.stands[6] = Some(Stand {
        class: Class::Dwarf,
        saved: Some(Saved {
            name: "Hero".into(),
            level: 29,
            highest: 0,
            slot: 6,
            version: crate::saves::VERSION,
        }),
    });
    choose(&mut choice, &Words::default(), 6);
    choice.difficulty = Difficulty::Silver;
    app.insert_resource(choice);
    app.world_mut().run_system_cached(start).unwrap();
    app.update();
    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::Loading
    );
    let request = &app.world().resource::<Request>().0;
    assert_eq!(request.class, Some(Class::Dwarf));
    assert_eq!(request.name.as_deref(), Some("Hero"));
    assert_eq!(request.difficulty, Some(Difficulty::Silver));
    assert_eq!(request.tree.as_deref(), Some("addon-type_npc_zwerg"));
    assert_eq!(request.chosen, Some(6));
}

/// A new game chosen after a load starts at its class's start, from the command line's game,
/// not where the loaded hero stood (#2712).
#[test]
fn a_new_game_after_a_load_begins_from_the_command_lines_game() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
        .init_state::<AppState>();
    let launch = crate::game::NewGame {
        zoom: Some(1.5),
        ..crate::game::NewGame::default()
    };
    app.insert_resource(Launch(launch));
    // The load's own game: its hero's sector, class and difficulty.
    app.insert_resource(Request(crate::game::NewGame {
        class: Some(Class::Seraphim),
        sector: Some((55, 38)),
        difficulty: Some(Difficulty::Gold),
        ..crate::game::NewGame::default()
    }));
    let mut choice = Choice {
        stands: DEFAULT_CLASSES.map(|class| Some(Stand { class, saved: None })),
        ..Choice::default()
    };
    choose(&mut choice, &Words::default(), 3);
    app.insert_resource(choice);
    app.world_mut().run_system_cached(start).unwrap();
    let request = &app.world().resource::<Request>().0;
    assert_eq!(request.class, Some(DEFAULT_CLASSES[3]));
    assert_eq!(request.sector, None);
    assert_eq!(request.difficulty, Some(Difficulty::Bronze));
    assert_eq!(request.zoom, Some(1.5));
}

#[test]
fn an_imported_hero_of_any_level_starts_in_the_ancaria_campaign_with_its_character() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
        .init_state::<AppState>()
        .init_resource::<Request>();
    let exported = |level| Stand {
        class: Class::WoodElf,
        saved: Some(Saved {
            name: "Elda".into(),
            level,
            highest: 0,
            slot: 2,
            version: crate::saves::VERSION,
        }),
    };
    // The Underworld campaign's choice takes no hero below level 25, the import any.
    let mut choice = Choice::default();
    choice.stands[2] = Some(exported(3));
    choose(&mut choice, &Words::default(), 2);
    assert_eq!(choice.chosen, None);
    let mut choice = Choice {
        importing: true,
        ..default()
    };
    choice.stands[2] = Some(exported(3));
    choose(&mut choice, &Words::default(), 2);
    assert_eq!(choice.chosen, Some(2));
    // The erase button shows for a saved hero.
    assert_eq!(chosen_slot(&choice), Some(2));
    app.insert_resource(choice);
    app.world_mut().run_system_cached(start).unwrap();
    app.update();
    let request = &app.world().resource::<Request>().0;
    assert_eq!(request.class, Some(Class::WoodElf));
    assert_eq!(request.name.as_deref(), Some("Elda"));
    // In the class's own tree of the Ancaria campaign, the saved hero's whole character.
    assert_eq!((request.tree.as_deref(), request.chosen), (None, Some(2)));
}

#[test]
fn the_export_takes_any_pedestal_and_shows_nothing_of_its_hero() {
    let saved = Stand {
        class: Class::Dwarf,
        saved: Some(Saved {
            name: "Hero".into(),
            level: 3,
            highest: 0,
            slot: 6,
            version: crate::saves::VERSION,
        }),
    };
    let mut choice = Choice {
        exporting: true,
        ..default()
    };
    choice.stands[6] = Some(saved);
    // A free pedestal, and a saved hero of any level (seen).
    choose(&mut choice, &Words::default(), 2);
    assert_eq!(choice.chosen, Some(2));
    choose(&mut choice, &Words::default(), 6);
    assert_eq!(choice.chosen, Some(6));
    assert!(choice.name.is_empty());
    // The Underworld campaign's choice takes no free pedestal.
    let mut choice = Choice::default();
    choose(&mut choice, &Words::default(), 2);
    assert_eq!(choice.chosen, None);
}

#[test]
fn the_arrows_choose_a_hero_whose_name_the_keys_type_and_enter_starts_it() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        bevy::state::app::StatesPlugin,
        AssetPlugin::default(),
    ))
    .init_asset::<Font>()
    .init_asset::<Image>()
    .init_asset::<Mesh>()
    .init_asset::<StandardMaterial>()
    .init_asset::<bevy::shader::Shader>()
    .init_state::<AppState>()
    .add_message::<KeyboardInput>()
    .add_plugins((menu::MenuPlugin, ChoicePlugin))
    .init_resource::<ButtonInput<KeyCode>>()
    .init_resource::<Request>();
    crate::frame::held_back(&mut app);
    app.insert_resource(Figures(Some(Lineup {
        classes: DEFAULT_CLASSES
            .into_iter()
            .enumerate()
            .map(|(pedestal, class)| class_look(pedestal, class))
            .collect(),
        ..Lineup::default()
    })));
    app.update();
    app.world_mut()
        .resource_mut::<NextState<Screen>>()
        .set(Screen::Heroes);
    app.update();
    let typed = |app: &mut App, key: Key, text: Option<&str>| {
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::Unidentified(bevy::input::keyboard::NativeKeyCode::Unidentified),
            logical_key: key,
            state: bevy::input::ButtonState::Pressed,
            text: text.map(Into::into),
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();
    };
    // Enter starts nothing before a hero is chosen.
    typed(&mut app, Key::Enter, None);
    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::Menu
    );
    // Left of no choice is the last figure, the Vampiress; right twice, the Seraphim.
    typed(&mut app, Key::ArrowLeft, None);
    typed(&mut app, Key::ArrowRight, None);
    typed(&mut app, Key::ArrowRight, None);
    typed(&mut app, Key::Character("x".into()), Some("x"));
    typed(&mut app, Key::Character("y".into()), Some("y"));
    // The console's key types nothing (#2666).
    app.world_mut().write_message(KeyboardInput {
        key_code: KeyCode::Backquote,
        logical_key: Key::Character("`".into()),
        state: bevy::input::ButtonState::Pressed,
        text: Some("`".into()),
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
    app.update();
    typed(&mut app, Key::Backspace, None);
    typed(&mut app, Key::Enter, None);
    app.update();
    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::Loading
    );
    let request = &app.world().resource::<Request>().0;
    assert_eq!(request.class, Some(Class::Seraphim));
    assert_eq!(request.name.as_deref(), Some("Seraphimx"));
    assert_eq!(request.difficulty, Some(Difficulty::Bronze));
    // The Ancaria campaign's game runs in the class's own tree, of the class's template.
    assert_eq!((request.tree.as_deref(), request.chosen), (None, None));
}

#[test]
fn a_new_hero_is_offered_bronze_and_silver() {
    assert_eq!(offered(None), [Difficulty::Bronze, Difficulty::Silver]);
    // One that the command line names above them is offered with those below it.
    assert_eq!(offered(Some(Difficulty::Gold)).len(), 3);
}

/// The Gladiator of the client's table, as `tables/figures.ron` holds him.
fn gladiator() -> Showcase {
    Showcase {
        class: 2,
        items: [1726, 0, 4054, 0, 0, 0, 0, 0],
        position: [-100.0, -82.5, -59.0],
        turn: -30.0,
        floats_34: [-80.0, 90.0, 40.0],
        window: [35.0, 320.0, 120.0, 320.0],
    }
}

#[test]
fn a_figure_takes_its_class_default_where_its_slot_is_empty() {
    // The Gladiator's belt in the body's slot and, his default, in the belt's.
    assert_eq!(
        slots(&gladiator(), Class::Gladiator),
        [(13, 1726), (1, 4054), (2, 4054)]
    );
    // The Dwarf's helmet takes the head's slot, which his goggles do not; his boots go in
    // none.
    let dwarf = Showcase {
        class: 8,
        items: [1853, 0, 3009, 3010, 3012, 3011, 3008, 0],
        ..gladiator()
    };
    assert_eq!(
        slots(&dwarf, Class::Dwarf),
        [(13, 1853), (1, 3009), (0, 3012), (4, 3011), (2, 3008)]
    );
}

#[test]
fn the_camera_shows_a_figure_where_the_original_does() {
    use bevy::camera::CameraProjection;
    let (eye, projection) = camera();
    let place = place_of(&gladiator());
    // The Gladiator's feet, where the original's view and projection (`0x6F50B0`), worked
    // out by hand, put them on its 1024 × 768 screen.
    let clip =
        projection.get_clip_from_view() * eye.to_matrix().inverse() * place.translation.extend(1.0);
    let ndc = clip.truncate() / clip.w;
    let feet = Vec2::new(
        (ndc.x + 1.0) / 2.0 * menu::SCREEN.x,
        (1.0 - ndc.y) / 2.0 * menu::SCREEN.y,
    );
    assert!(feet.distance(Vec2::new(100.9, 663.1)) < 0.5, "{feet}");
    // His front turned 30° from the camera to the screen's right.
    let front = place.rotation * Vec3::X;
    assert!(front.distance(Vec3::new(0.5, 0.0, 0.866)) < 1e-3, "{front}");
}

#[test]
fn the_frame_lays_its_pieces_where_the_original_does() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>();
    let ui = UiImages::for_test_entries(&[
        (294, [173, 1, 32, 17], [false, false]),
        (296, [152, 19, 32, 17], [false, false]),
        (297, [185, 19, 32, 17], [false, false]),
        (310, [148, 223, 41, 32], [false, false]),
        (311, [190, 178, 32, 44], [false, false]),
        (312, [150, 223, 24, 32], [true, false]),
        (313, [190, 180, 32, 30], [false, true]),
        (314, [223, 178, 32, 44], [false, false]),
        (315, [225, 178, 30, 44], [true, false]),
        (316, [223, 180, 32, 42], [false, true]),
        (317, [225, 180, 30, 42], [true, true]),
        (318, [148, 178, 41, 44], [false, false]),
        (319, [150, 178, 39, 44], [true, false]),
        (320, [148, 180, 41, 42], [false, true]),
        (321, [150, 180, 39, 42], [true, true]),
    ]);
    let assets = app.world().resource::<AssetServer>().clone();
    let atlases = Atlases::load(&ui, &assets);
    app.world_mut()
        .commands()
        .spawn(Node::default())
        .with_children(|picture| frame(picture, &atlases));
    app.world_mut().flush();
    let px = |val: Val| match val {
        Val::Px(px) => px,
        _ => panic!("{val:?}"),
    };
    // Each piece's place, size, first texel and turns.
    let pieces: Vec<([f32; 4], Vec2, [bool; 2])> = app
        .world_mut()
        .query::<(&ImageNode, &Node)>()
        .iter(app.world())
        .map(|(image, node)| {
            (
                [node.left, node.top, node.width, node.height].map(px),
                image.rect.map(|rect| rect.min).unwrap_or_default(),
                [image.flip_x, image.flip_y],
            )
        })
        .collect();
    // The crest's 4, the corners' 4, the edges' 12 and 12, the sides' 4 and 4, and the rule's
    // 14.
    assert_eq!(pieces.len(), 54);
    let at = |place: [f32; 4]| pieces.iter().filter(|p| p.0 == place).count();
    // The top right corner, turned across, and the crest's bottom right half, turned both ways.
    assert!(pieces.contains(&(
        [704.0, 539.0, 39.0, 44.0],
        Vec2::new(150.0, 178.0),
        [true, false]
    )));
    assert!(pieces.contains(&(
        [512.0, 711.0, 30.0, 42.0],
        Vec2::new(225.0, 180.0),
        [true, true]
    )));
    // The foot's edges 12 rows under the box, the right sides 15 columns out of it.
    assert_eq!(at([672.0, 723.0, 32.0, 30.0]), 1);
    for y in [583.0, 615.0, 647.0, 679.0] {
        assert_eq!(at([719.0, y, 24.0, 32.0]), 1, "{y}");
    }
    assert_eq!(at([719.0, 711.0, 24.0, 32.0]), 0);
    // The rule's right end over its last middle.
    assert_eq!(at([684.0, 683.0, 32.0, 17.0]), 1);
    assert_eq!(at([692.0, 683.0, 32.0, 17.0]), 1);
    assert_eq!(at([716.0, 683.0, 32.0, 17.0]), 0);
}

#[test]
fn a_description_singles_out_the_words_its_marks_name() {
    assert_eq!(
        spans("The <colorw=FFFFFF80>Dark <colorw=FFFFFF80>Elf comes <sigh>here"),
        [
            ("The ".to_owned(), false),
            ("Dark".to_owned(), true),
            (" ".to_owned(), false),
            ("Elf".to_owned(), true),
            (" comes ".to_owned(), false),
            ("here".to_owned(), false),
        ]
    );
    assert_eq!(spans("plain"), [("plain".to_owned(), false)]);
}

#[test]
fn the_figures_texture_is_the_windows_height_of_the_frustums_shape_never_below_768_rows() {
    assert_eq!(stage_pixels(1080.0), UVec2::new(1533, 1080));
    assert_eq!(stage_pixels(2160.0), UVec2::new(3065, 2160));
    assert_eq!(stage_pixels(600.0), UVec2::new(1090, 768));
}

#[test]
fn the_figures_texture_follows_the_windows_height() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Layer>()
        .add_systems(PostUpdate, follow_window);
    let window = app
        .world_mut()
        .spawn((
            Window {
                resolution: bevy::window::WindowResolution::new(1920, 1080)
                    .with_scale_factor_override(1.0),
                ..default()
            },
            PrimaryWindow,
        ))
        .id();
    let made = stage_pixels(1080.0);
    let world = app.world_mut();
    let image = world
        .resource_mut::<Assets<Image>>()
        .add(Image::new_target_texture(
            made.x,
            made.y,
            TextureFormat::Rgba8UnormSrgb,
            None,
        ));
    let layer = world.resource_mut::<Assets<Layer>>().add(Layer {
        figures: image.clone(),
    });
    world.spawn(MaterialNode(layer.clone()));
    world.spawn((Stage, RenderTarget::from(image.clone())));
    let size = |app: &App| {
        app.world()
            .resource::<Assets<Image>>()
            .get(&image)
            .map(Image::size)
    };
    let told = |app: &mut App| {
        app.world_mut()
            .resource_mut::<Messages<AssetEvent<Layer>>>()
            .drain()
            .any(|event| event.is_modified(&layer))
    };
    let resize = |app: &mut App, (width, height): (u32, u32)| {
        if let Some(mut window) = app.world_mut().get_mut::<Window>(window) {
            window.resolution.set_physical_resolution(width, height);
        }
    };
    app.update();
    told(&mut app);
    assert_eq!(size(&app), Some(UVec2::new(1533, 1080)));
    // F11's full screen: the texture made again at its height, and its material told.
    resize(&mut app, (3840, 2160));
    app.update();
    assert_eq!(size(&app), Some(UVec2::new(3065, 2160)));
    assert!(told(&mut app));
    // A minimised window leaves it.
    resize(&mut app, (0, 0));
    app.update();
    assert_eq!(size(&app), Some(UVec2::new(3065, 2160)));
    assert!(!told(&mut app));
}

#[test]
fn the_export_pauses_the_game_its_back_resumes_it_and_esc_reopens_the_menu() {
    // docs/decisions/interface.md, "Export screen pauses the game": under the export the game
    // stays paused; Back resumes the game (`0x70D6E0`'s action 0), and Esc dismisses an open
    // overwrite dialog or reopens the Esc menu over the still-paused game.
    #[derive(Resource, Default)]
    struct WorldTicks(u32);

    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        bevy::state::app::StatesPlugin,
        AssetPlugin::default(),
    ))
    .init_asset::<Font>()
    .init_asset::<Image>()
    .insert_state(AppState::InGame)
    .add_plugins((crate::pause::PausePlugin, crate::esc_menu::EscMenuPlugin))
    .init_resource::<ButtonInput<KeyCode>>()
    .init_resource::<ButtonInput<MouseButton>>()
    .init_resource::<Images>()
    .init_resource::<UiImages>()
    .init_resource::<crate::hud::Pointer>()
    .init_resource::<UiScale>()
    .init_resource::<WorldTicks>()
    .add_message::<crate::sfx::Play>()
    .insert_resource(Choice {
        scope: Some(Scope::Export),
        ..Default::default()
    });
    crate::frame::held_back(&mut app);
    app.hold_control(|exporting: Option<Res<State<Exporting>>>| !exported(exporting))
        .add_systems(
            Update,
            (
                (|mut ticks: ResMut<WorldTicks>| ticks.0 += 1).in_set(crate::frame::Unpaused),
                export_keys
                    .before(crate::pause::toggle)
                    .run_if(in_state(Exporting::Shown)),
            ),
        );
    app.update();
    let states = |app: &App| {
        (
            app.world()
                .get_resource::<State<Exporting>>()
                .map(|s| *s.get()),
            *app.world().resource::<State<crate::pause::Play>>().get(),
            app.world().resource::<Time<Virtual>>().is_paused(),
        )
    };
    let esc_menus = |app: &mut App| {
        app.world_mut()
            .query_filtered::<(), With<crate::esc_menu::Window>>()
            .iter(app.world())
            .count()
    };
    let ticks = |app: &App| app.world().resource::<WorldTicks>().0;
    assert!(ticks(&app) > 0);
    let show = |app: &mut App| {
        app.world_mut()
            .resource_mut::<NextState<crate::pause::Play>>()
            .set(crate::pause::Play::Paused);
        app.update();
        for entity in app
            .world_mut()
            .query_filtered::<Entity, With<crate::esc_menu::Window>>()
            .iter(app.world())
            .collect::<Vec<_>>()
        {
            app.world_mut().entity_mut(entity).despawn();
        }
        app.world_mut()
            .resource_mut::<NextState<Exporting>>()
            .set(Exporting::Shown);
        app.update();
    };
    show(&mut app);
    assert_eq!(
        states(&app),
        (Some(Exporting::Shown), crate::pause::Play::Paused, true)
    );
    assert_eq!(esc_menus(&mut app), 0);
    let frozen = ticks(&app);
    app.update();
    app.update();
    assert_eq!(ticks(&app), frozen);
    // Back: exits Exporting and resumes the game and its `Unpaused` systems.
    app.world_mut().run_system_cached(back).unwrap();
    app.update();
    assert_eq!(states(&app), (None, crate::pause::Play::Running, false));
    assert_eq!(esc_menus(&mut app), 0);
    assert!(ticks(&app) > frozen);
    let press_esc = |app: &mut App| {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(KeyCode::Escape);
        keys.clear();
        app.update();
    };
    // Esc with an overwrite Question open closes the Question alone while staying in Export.
    show(&mut app);
    let paused_ticks = ticks(&app);
    let question = app.world_mut().spawn(Question).id();
    press_esc(&mut app);
    assert!(app.world().get_entity(question).is_err());
    assert_eq!(
        states(&app),
        (Some(Exporting::Shown), crate::pause::Play::Paused, true)
    );
    assert_eq!(esc_menus(&mut app), 0);
    assert_eq!(ticks(&app), paused_ticks);
    // Esc with no Question leaves Export and reopens the Esc menu over the still-paused game.
    press_esc(&mut app);
    assert_eq!(
        states(&app),
        (Some(Exporting::Hidden), crate::pause::Play::Paused, true)
    );
    assert_eq!(esc_menus(&mut app), 1);
    assert_eq!(ticks(&app), paused_ticks);
}

#[test]
fn idle_paused_advances_pedestal_figures_on_real_time_alone() {
    use std::time::Duration;

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<AnimationClip>()
        .init_asset::<AnimationGraph>()
        .init_resource::<crate::pause::FocusPause>()
        .add_systems(Update, idle_paused);

    let mut clip = AnimationClip::default();
    clip.set_duration(2.0);
    let clip = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(clip);
    let (graph, node) = AnimationGraph::from_clip(clip);
    let graph = app
        .world_mut()
        .resource_mut::<Assets<AnimationGraph>>()
        .add(graph);

    let mut figure_player = AnimationPlayer::default();
    figure_player.play(node).repeat();
    let figure_anim = app
        .world_mut()
        .spawn((figure_player, AnimationGraphHandle(graph.clone())))
        .id();
    let _figure = app
        .world_mut()
        .spawn(Figure {
            pedestal: 0,
            gltf: None,
            idle: String::new(),
        })
        .add_child(figure_anim)
        .id();

    let mut world_player = AnimationPlayer::default();
    world_player.play(node).repeat();
    let world_anim = app
        .world_mut()
        .spawn((world_player, AnimationGraphHandle(graph)))
        .id();

    let seek = |app: &App, entity: Entity| {
        app.world()
            .get::<AnimationPlayer>(entity)
            .unwrap()
            .animation(node)
            .unwrap()
            .seek_time()
    };

    // Prime TimePlugin on frame 0 before applying manual real-time steps.
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        Duration::ZERO,
    ));
    app.world_mut().resource_mut::<Time<Virtual>>().pause();
    app.update();

    // Advance real time by 0.5 s while virtual time is paused: only the pedestal figure advances.
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        Duration::from_secs_f32(0.5),
    ));
    app.update();
    let t1 = seek(&app, figure_anim);
    assert!((t1 - 0.5).abs() < 1e-4, "expected 0.5, got {t1}");
    assert_eq!(seek(&app, world_anim), 0.0);

    // Wraps modulo clip duration (2.0 s).
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        Duration::from_secs_f32(1.75),
    ));
    app.update();
    let t2 = seek(&app, figure_anim);
    assert!((t2 - 0.25).abs() < 1e-4, "expected 0.25, got {t2}");
    assert_eq!(seek(&app, world_anim), 0.0);

    // While virtual time is unpaused, `idle_paused` leaves clips alone.
    app.world_mut().resource_mut::<Time<Virtual>>().unpause();
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        Duration::from_secs_f32(0.5),
    ));
    app.update();
    let t3 = seek(&app, figure_anim);
    assert!((t3 - 0.25).abs() < 1e-4, "expected 0.25, got {t3}");
}

#[test]
fn a_double_click_starts_its_figures_game_and_on_a_hero_not_chosen_the_one_chosen() {
    use bevy::ecs::system::RunSystemOnce;
    let started = |stands: Vec<(usize, Stand)>, chosen: Option<usize>, pedestal: usize| {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .init_state::<AppState>()
            .init_resource::<Request>()
            .init_resource::<Words>();
        let mut choice = Choice::default();
        for (at, stand) in stands {
            choice.stands[at] = Some(stand);
        }
        choice.chosen = chosen;
        app.insert_resource(choice);
        app.world_mut()
            .run_system_once(
                move |mut commands: Commands, mut choice: ResMut<Choice>, words: Res<Words>| {
                    double_clicked(&mut commands, &mut choice, &words, pedestal);
                },
            )
            .unwrap();
        app.update();
        let state = *app.world().resource::<State<AppState>>().get();
        (state == AppState::Loading).then(|| app.world().resource::<Request>().0.clone())
    };
    let class = |class| Stand { class, saved: None };
    let saved = |level, slot| Stand {
        class: Class::Dwarf,
        saved: Some(Saved {
            name: "Hero".into(),
            level,
            highest: 0,
            slot,
            version: crate::saves::VERSION,
        }),
    };
    // A class's figure, none chosen before, starts its game.
    let request = started(vec![(3, class(Class::Mage))], None, 3).unwrap();
    assert_eq!(request.class, Some(Class::Mage));
    // A free pedestal starts nothing.
    assert!(started(vec![], None, 3).is_none());
    // A hero below the Underworld's level is not chosen, and the hero chosen before starts.
    let heroes = vec![(6, saved(UNDERWORLD_LEVEL, 6)), (0, saved(24, 0))];
    let request = started(heroes, Some(6), 0).unwrap();
    assert_eq!(request.chosen, Some(6));
}

#[test]
fn a_hero_of_a_newer_layout_is_named_before_it_loads_while_an_older_loads_at_once() {
    use bevy::ecs::system::RunSystemOnce;
    let setup = |version: u32| {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            AssetPlugin::default(),
        ))
        .init_asset::<Font>()
        .init_asset::<Image>()
        .init_state::<AppState>()
        .init_state::<Screen>()
        .init_resource::<Request>()
        .init_resource::<Images>()
        .init_resource::<UiImages>();
        let mut choice = Choice {
            chosen: Some(0),
            scope: Some(Scope::Menu(Screen::Underworld)),
            name: "Elda".into(),
            ..Choice::default()
        };
        choice.stands[0] = Some(Stand {
            class: Class::Seraphim,
            saved: Some(Saved {
                name: "Elda".into(),
                level: UNDERWORLD_LEVEL,
                highest: 0,
                slot: 0,
                version,
            }),
        });
        app.insert_resource(choice);
        app
    };
    // A hero of VERSION + 1 opens the newer-version warning dialog instead of loading.
    let mut newer = setup(crate::saves::VERSION + 1);
    newer.world_mut().run_system_once(start).unwrap();
    newer.update();
    assert_ne!(
        *newer.world().resource::<State<AppState>>().get(),
        AppState::Loading
    );
    let texts: Vec<String> = newer
        .world_mut()
        .query::<&Text>()
        .iter(newer.world())
        .map(|t| t.0.clone())
        .collect();
    assert!(
        texts.iter().any(|t| t.contains("newer version")),
        "{texts:?}"
    );
    // Answering Cancel dismisses the dialog without loading.
    newer
        .world_mut()
        .run_system_once_with(answered, Answer::Cancel)
        .unwrap();
    newer.update();
    assert_ne!(
        *newer.world().resource::<State<AppState>>().get(),
        AppState::Loading
    );
    assert_eq!(
        newer
            .world_mut()
            .query::<&Question>()
            .iter(newer.world())
            .count(),
        0
    );
    // Re-opening and answering LoadNewer proceeds to load the hero.
    newer.world_mut().run_system_once(start).unwrap();
    newer.update();
    newer
        .world_mut()
        .run_system_once_with(answered, Answer::LoadNewer)
        .unwrap();
    newer.update();
    assert_eq!(
        *newer.world().resource::<State<AppState>>().get(),
        AppState::Loading
    );
    assert_eq!(newer.world().resource::<Request>().0.chosen, Some(0));

    // A hero of VERSION - 1 loads immediately without a warning dialog.
    let mut older = setup(crate::saves::VERSION - 1);
    older.world_mut().run_system_once(start).unwrap();
    older.update();
    assert_eq!(
        *older.world().resource::<State<AppState>>().get(),
        AppState::Loading
    );
    assert_eq!(
        older
            .world_mut()
            .query::<&Question>()
            .iter(older.world())
            .count(),
        0
    );
}

#[test]
fn frame_pieces_read_from_ui_images_and_empty_table_does_not_loop() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>();
    let assets = app.world().resource::<AssetServer>().clone();

    // Empty `UiImages` (no converted assets) produces zero-sized pieces without looping.
    let empty = UiImages::default();
    let empty_atlases = Atlases::load(&empty, &assets);
    assert_eq!(empty_atlases.size(BUTTON_LEFT), Vec2::ZERO);
    app.world_mut()
        .commands()
        .spawn(Node::default())
        .with_children(|parent| {
            frame(parent, &empty_atlases);
            let rect = button_pieces(
                parent,
                &empty_atlases,
                Rect::new(100.0, 200.0, 180.0, 237.0),
            );
            assert_eq!(rect, Rect::new(100.0, 200.0, 180.0, 237.0));
        });
    app.world_mut().flush();

    // Populated `UiImages` drives `Atlases::piece` rects, sizes, and flip flags.
    let ui = UiImages::for_test_entry(usize::try_from(BUTTON_LEFT).unwrap(), [45, 37]);
    let atlases = Atlases::load(&ui, &assets);
    assert_eq!(atlases.size(BUTTON_LEFT), Vec2::new(45.0, 37.0));
    let (_, rect, turned) = atlases.piece(BUTTON_LEFT).expect("button piece loaded");
    assert_eq!(rect, Rect::new(0.0, 0.0, 45.0, 37.0));
    assert_eq!(turned, [false, false]);
}

#[test]
fn settle_applies_alpha_test_and_blend_while_preserving_bands_add() {
    // docs/re/drawing.md, "The models" & "The models' light" (`0x6F1B30`, `0x405C90`): plain
    // glTF figure materials receive `AlphaMode::Mask(models::CUTOFF)` (or `AlphaMode::Blend` with
    // `TwoLights::is_blended()` when translucent texels are present), while `Bands` preserves
    // `AlphaMode::Add`.
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<model_effects::FigureMaterial>()
        .init_asset::<model_effects::ApartMaterial>()
        .init_asset::<AnimationGraph>()
        .init_resource::<model_effects::Apart>()
        .init_resource::<model_effects::Materials>()
        .add_systems(Update, settle);

    let semi_tex = app
        .world_mut()
        .resource_mut::<Assets<Image>>()
        .add(Image::new(
            Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            vec![200, 150, 100, 128],
            TextureFormat::Rgba8UnormSrgb,
            bevy::asset::RenderAssetUsages::default(),
        ));
    let (plain_mat, translucent_mat, bands_mat) = {
        let mut mats = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
        (
            mats.add(StandardMaterial {
                alpha_mode: AlphaMode::Opaque,
                ..default()
            }),
            mats.add(StandardMaterial {
                alpha_mode: AlphaMode::Opaque,
                base_color_texture: Some(semi_tex),
                ..default()
            }),
            mats.add(StandardMaterial {
                alpha_mode: AlphaMode::Add,
                ..default()
            }),
        )
    };
    let figure = app
        .world_mut()
        .spawn((
            Figure {
                pedestal: 0,
                gltf: None,
                idle: String::new(),
            },
            Shades::default(),
        ))
        .id();
    let plain_mesh = app
        .world_mut()
        .spawn((ChildOf(figure), MeshMaterial3d(plain_mat)))
        .id();
    let translucent_mesh = app
        .world_mut()
        .spawn((ChildOf(figure), MeshMaterial3d(translucent_mat)))
        .id();
    let bands_mesh = app
        .world_mut()
        .spawn((
            ChildOf(figure),
            MeshMaterial3d(Handle::<StandardMaterial>::default()),
            crate::models::Bands(bands_mat),
        ))
        .id();

    app.update();
    let figs = app
        .world()
        .resource::<Assets<model_effects::FigureMaterial>>();
    let mat_of = |entity: Entity| {
        let handle = &app
            .world()
            .get::<MeshMaterial3d<model_effects::FigureMaterial>>(entity)
            .expect("settled into FigureMaterial")
            .0;
        figs.get(handle).expect("FigureMaterial asset")
    };
    let plain = mat_of(plain_mesh);
    assert_eq!(
        plain.base.alpha_mode,
        AlphaMode::Mask(crate::models::CUTOFF)
    );
    assert!(!plain.extension.is_blended());

    let translucent = mat_of(translucent_mesh);
    assert_eq!(translucent.base.alpha_mode, AlphaMode::Blend);
    assert!(translucent.extension.is_blended());

    let bands = mat_of(bands_mesh);
    assert_eq!(bands.base.alpha_mode, AlphaMode::Add);
    assert!(!bands.extension.is_blended());
}

#[test]
fn free_pedestal_labels_derive_from_figure_windows_including_erased_slots_6_and_7() {
    // Original `0x9E3248` pedestal windows (`docs/re/menus.md`, "The choice's controls"):
    // slot 1 `(170..270, 220..510)` middle `(220, 365)`, slot 6 `(760..850, 250..470)` middle
    // `(805, 360)`, and slot 7 `(860..950, 345..655)` middle `(905, 500)`; `0x6F15A0` top-aligns
    // font 3 at `window.center().y`, putting the midline `+17` px below (`(220, 382)`, `(805, 377)`
    // and `(905, 517)`).
    let slot6 = Rect::from_corners(Vec2::new(760.0, 250.0), Vec2::new(850.0, 470.0));
    let slot7 = Rect::from_corners(Vec2::new(860.0, 345.0), Vec2::new(950.0, 655.0));
    assert_eq!(free_label_center(slot6), Vec2::new(805.0, 377.0));
    assert_eq!(free_label_center(slot7), Vec2::new(905.0, 517.0));
    let slot1 = Rect::from_corners(Vec2::new(170.0, 220.0), Vec2::new(270.0, 510.0));
    assert_eq!(free_label_center(slot1), Vec2::new(220.0, 382.0));
}

#[test]
fn class_screen_derives_stands_from_tables_figures_not_hardcoded_order() {
    let looks = vec![
        class_look(0, Class::Seraphim),
        class_look(1, Class::Gladiator),
    ];
    let stands = stands_of_classes(&looks);
    assert_eq!(stands[0].as_ref().map(|s| s.class), Some(Class::Seraphim));
    assert_eq!(stands[1].as_ref().map(|s| s.class), Some(Class::Gladiator));
    assert!(stands[2].is_none());
}

#[test]
fn erase_tip_is_suppressed_in_export_mode_dropped_on_exit_and_bordered_at_712_546() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        bevy::state::app::StatesPlugin,
        AssetPlugin::default(),
    ))
    .init_asset::<Font>()
    .init_asset::<Image>()
    .init_state::<AppState>()
    .add_sub_state::<Screen>()
    .init_state::<Exporting>()
    .init_resource::<Words>()
    .insert_resource(UiScale(1.0))
    .insert_resource(crate::hud::Pointer(Some(Vec2::new(688.0, 586.0))))
    .insert_resource(UiImages::for_test_entries(&[
        (21, [0, 0, 16, 6], [false; 2]),
        (34, [0, 0, 6, 16], [false; 2]),
        (55, [0, 0, 38, 18], [false; 2]),
    ]))
    .add_systems(Update, erase_tip.run_if(choosing_saved))
    .add_systems(OnExit(Exporting::Shown), drop_tips);

    app.world_mut().spawn(Window {
        resolution: bevy::window::WindowResolution::new(1024, 768),
        ..default()
    });
    let saved = Stand {
        class: Class::Dwarf,
        saved: Some(Saved {
            name: "Hero".into(),
            level: 29,
            highest: 0,
            slot: 6,
            version: crate::saves::VERSION,
        }),
    };

    // 1. Export mode: resting over `(680..696, 578..594)` past `TIP_AFTER` must NOT spawn a tip.
    let mut export_choice = Choice {
        exporting: true,
        scope: Some(Scope::Export),
        chosen: Some(6),
        ..Choice::default()
    };
    export_choice.stands[6] = Some(saved.clone());
    app.insert_resource(export_choice);
    app.world_mut()
        .resource_mut::<NextState<Exporting>>()
        .set(Exporting::Shown);
    app.update();
    app.world_mut()
        .resource_mut::<Time<Real>>()
        .advance_by(std::time::Duration::from_secs_f32(0.1));
    app.update();
    app.world_mut()
        .resource_mut::<Time<Real>>()
        .advance_by(std::time::Duration::from_secs_f32(0.5));
    app.update();
    assert_eq!(
        app.world_mut()
            .query_filtered::<Entity, With<crate::tooltip::TipRoot>>()
            .iter(app.world())
            .count(),
        0,
        "Export mode must not spawn a phantom erase tooltip"
    );

    // Leaving `Exporting::Shown` despawns any `TipRoot`.
    app.world_mut().spawn(crate::tooltip::TipRoot);
    app.world_mut()
        .resource_mut::<NextState<Exporting>>()
        .set(Exporting::Hidden);
    app.update();
    assert_eq!(
        app.world_mut()
            .query_filtered::<Entity, With<crate::tooltip::TipRoot>>()
            .iter(app.world())
            .count(),
        0,
        "OnExit(Exporting::Shown) must despawn any TipRoot"
    );

    // 2. Underworld mode: resting over the erase button spawns a bordered style-0x0B panel at
    // top-left `(712, 546)` (clamped 16 px inside `1024 × 768`).
    let mut uw_choice = Choice {
        scope: Some(Scope::Menu(Screen::Underworld)),
        chosen: Some(6),
        ..Choice::default()
    };
    uw_choice.stands[6] = Some(saved);
    app.insert_resource(uw_choice);
    app.world_mut()
        .resource_mut::<NextState<Screen>>()
        .set(Screen::Underworld);
    app.update();
    app.world_mut()
        .resource_mut::<Time<Real>>()
        .advance_by(std::time::Duration::from_secs_f32(0.1));
    app.update();
    app.world_mut()
        .resource_mut::<Time<Real>>()
        .advance_by(std::time::Duration::from_secs_f32(0.5));
    app.update();

    let roots: Vec<Entity> = app
        .world_mut()
        .query_filtered::<Entity, With<crate::tooltip::TipRoot>>()
        .iter(app.world())
        .collect();
    assert_eq!(roots.len(), 1);
    let panel = app
        .world()
        .get::<Children>(roots[0])
        .expect("TipRoot has panel child")[0];
    let border_images = app
        .world()
        .get::<Children>(panel)
        .expect("panel has children")
        .iter()
        .filter(|&child| app.world().get::<ImageNode>(child).is_some())
        .count();
    assert_eq!(border_images, 8, "erase tooltip must carry 8 border pieces");

    app.world_mut().entity_mut(panel).insert(ComputedNode {
        unrounded_size: Vec2::new(100.0, 30.0),
        size: Vec2::new(100.0, 30.0),
        inverse_scale_factor: 1.0,
        ..ComputedNode::DEFAULT
    });
    crate::tooltip::run_centre_tips(app.world_mut());
    let node = app.world().get::<Node>(panel).unwrap();
    assert_eq!((node.left, node.top), (Val::Px(712.0), Val::Px(546.0)));

    // A 400 px wide panel clamps 16 px from the right edge (`1024 - 16 - 400 = 608`).
    app.world_mut().entity_mut(panel).insert(ComputedNode {
        unrounded_size: Vec2::new(400.0, 30.0),
        size: Vec2::new(400.0, 30.0),
        inverse_scale_factor: 1.0,
        ..ComputedNode::DEFAULT
    });
    crate::tooltip::run_centre_tips(app.world_mut());
    let node = app.world().get::<Node>(panel).unwrap();
    assert_eq!(node.left, Val::Px(608.0));
}

#[test]
fn esc_closes_choice_question_before_leaving_underworld_or_import() {
    for (screen, expected_exit) in [
        (Screen::Underworld, Screen::Main),
        (Screen::Import, Screen::Heroes),
    ] {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            AssetPlugin::default(),
        ))
        .init_asset::<Font>()
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<bevy::shader::Shader>()
        .init_state::<AppState>()
        .add_message::<KeyboardInput>()
        .add_plugins((menu::MenuPlugin, ChoicePlugin))
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<crate::hud::Pointer>()
        .init_resource::<UiScale>()
        .init_resource::<Request>();
        crate::frame::held_back(&mut app);
        app.update();
        app.world_mut()
            .resource_mut::<NextState<Screen>>()
            .set(screen);
        app.update();
        app.world_mut().spawn((Question, DespawnOnExit(screen)));
        app.update();

        // First Esc dismisses `Question` and keeps the choice screen open.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::Escape);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        app.update();
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<Question>>()
                .iter(app.world())
                .count(),
            0,
            "first Esc must despawn choice::Question on {screen:?}"
        );
        assert_eq!(
            *app.world().resource::<State<Screen>>().get(),
            screen,
            "first Esc must keep {screen:?} open"
        );

        // Second Esc leaves the choice screen cleanly.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        app.update();
        assert_eq!(
            *app.world().resource::<State<Screen>>().get(),
            expected_exit
        );
    }
}

#[test]
fn difficulty_list_rows_and_erase_button_match_original_geometry_and_ui_name() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Font>()
        .init_asset::<Image>();
    let assets = app.world().resource::<AssetServer>().clone();
    let ui = UiImages::for_test_entries(&[(
        usize::try_from(ERASE).unwrap(),
        [0, 0, 16, 16],
        [false; 2],
    )]);
    let words = Words::default();
    let font = Handle::<Font>::default();

    app.world_mut()
        .commands()
        .spawn(Node::default())
        .with_children(|parent| {
            list(parent, &words, &font);
            erase_button(parent, (&ui, &assets));
        });
    app.world_mut().flush();

    let mut rows: Vec<(usize, &Node)> = app
        .world_mut()
        .query::<(&Listed, &Node)>()
        .iter(app.world())
        .filter_map(|(listed, node)| match *listed {
            Listed::Row(row) => Some((row, node)),
            Listed::Box => None,
        })
        .collect();
    rows.sort_unstable_by_key(|(row, _)| *row);
    assert_eq!(rows.len(), Difficulty::ALL.len());
    for (row, node) in rows {
        assert_eq!(node.left, Val::Px(448.0), "row {row}");
        assert_eq!(node.width, Val::Px(128.0), "row {row}");
        assert_eq!(node.height, Val::Px(21.0), "row {row}");
        let expected_top = 634.0 + 22.0 * f32::from(u8::try_from(row).unwrap());
        assert_eq!(node.top, Val::Px(expected_top), "row {row}");
        assert_eq!(node.padding.top, Val::Px(3.0), "row {row}");
    }

    let erase_names: Vec<&str> = app
        .world_mut()
        .query_filtered::<&UiName, With<Part>>()
        .iter(app.world())
        .map(|name| name.name)
        .collect();
    assert_eq!(erase_names, ["UI_CHAR_ERASE_TOOLTIP"]);
}

#[test]
fn name_field_accepts_up_to_63_chars_and_clips_horizontally() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Font>()
        .init_asset::<Image>()
        .add_message::<KeyboardInput>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(crate::controls::Controls::default())
        .insert_resource(Words::default())
        .insert_resource(Choice {
            chosen: Some(0),
            ..Choice::default()
        })
        .add_systems(Update, keys);

    let input = "A123456789B123456789C123456789D123456789E123456789F123456789G123456789";
    assert_eq!(input.len(), 70);
    for ch in input.chars() {
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::KeyA,
            logical_key: Key::Character(ch.to_string().into()),
            state: bevy::input::ButtonState::Pressed,
            text: Some(ch.to_string().into()),
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    }
    app.update();
    let typed = &app.world().resource::<Choice>().name;
    assert_eq!(typed.chars().count(), 63);
    assert_eq!(typed, &input[..63]);

    // `choice::name` places `Part::Name` with `NoWrap` inside an `Overflow::clip()` box of
    // `NAME_FIELD.max.x - NAME_AT.x` (259 px) and `caret` scrolls it left when wider.
    let assets = app.world().resource::<AssetServer>().clone();
    let ui = UiImages::default();
    let atlases = Atlases::load(&ui, &assets);
    let font = Handle::<Font>::default();
    app.world_mut()
        .commands()
        .spawn(Node::default())
        .with_children(|parent| {
            name(parent, &atlases, &font, true);
        });
    app.world_mut().flush();

    let (name_entity, layout, parent) = app
        .world_mut()
        .query::<(Entity, &Part, &TextLayout, &ChildOf)>()
        .iter(app.world())
        .find_map(|(e, p, l, parent)| (*p == Part::Name).then_some((e, *l, parent.parent())))
        .expect("Part::Name spawned");
    assert_eq!(layout.linebreak, LineBreak::NoWrap);
    let clip_node = app.world().get::<Node>(parent).unwrap();
    assert_eq!(clip_node.overflow, Overflow::clip());
    assert_eq!(clip_node.width, Val::Px(NAME_FIELD.max.x - NAME_AT.x));

    // Simulate a 400 px wide laid-out name text and verify `caret` shifts `left` to -(400 - 259).
    app.world_mut()
        .entity_mut(name_entity)
        .insert(ComputedNode {
            size: Vec2::new(400.0, 20.0),
            unrounded_size: Vec2::new(400.0, 20.0),
            inverse_scale_factor: 1.0,
            ..ComputedNode::DEFAULT
        });
    let mut scroll_app = app;
    scroll_app.add_systems(Update, caret);
    scroll_app.update();
    let shifted = scroll_app.world().get::<Node>(name_entity).unwrap();
    assert_eq!(
        shifted.left,
        Val::Px(-(400.0 - (NAME_FIELD.max.x - NAME_AT.x)))
    );
}
