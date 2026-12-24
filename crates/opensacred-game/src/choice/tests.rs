use super::*;

#[test]
fn the_arrows_choose_the_figures_in_the_screens_order() {
    let class = |chosen: Option<Class>, by| {
        ORDER[step(chosen.and_then(|c| ORDER.iter().position(|&o| o == c)), by)]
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
        stands: ORDER.map(|class| Some(Stand { class, saved: None })),
        ..Choice::default()
    };
    choose(&mut choice, &Words::default(), 3);
    app.insert_resource(choice);
    app.world_mut().run_system_cached(start).unwrap();
    let request = &app.world().resource::<Request>().0;
    assert_eq!(request.class, Some(ORDER[3]));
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
fn the_export_runs_over_the_game_its_back_returns_to_it_and_esc_to_the_menu() {
    // docs/re/underworld.md, "When the original writes one": under the export the game's time
    // runs; Back hides the choice alone (`0x70D6E0`'s action 0), Esc brings the menu back paused.
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
        .insert_state(AppState::InGame)
        .add_plugins(crate::pause::PausePlugin)
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(Choice {
            scope: Some(Scope::Export),
            ..Default::default()
        })
        .add_systems(
            Update,
            export_keys
                .before(crate::pause::toggle)
                .run_if(in_state(Exporting::Shown)),
        );
    app.update();
    let states = |app: &App| {
        (
            *app.world().resource::<State<Exporting>>().get(),
            *app.world().resource::<State<crate::pause::Play>>().get(),
        )
    };
    let show = |app: &mut App| {
        app.world_mut()
            .resource_mut::<NextState<Exporting>>()
            .set(Exporting::Shown);
        app.update();
    };
    show(&mut app);
    assert_eq!(
        states(&app),
        (Exporting::Shown, crate::pause::Play::Running)
    );
    // Back: the game again, running.
    app.world_mut().run_system_cached(back).unwrap();
    app.update();
    assert_eq!(
        states(&app),
        (Exporting::Hidden, crate::pause::Play::Running)
    );
    // Esc: the menu over the game, paused.
    show(&mut app);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.update();
    app.update();
    assert_eq!(
        states(&app),
        (Exporting::Hidden, crate::pause::Play::Paused)
    );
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
