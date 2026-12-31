//! The keys' help (docs/10 §9): H shows and hides in a game, as the original's H its help screen,
//! over the middle of the screen, what each key does everywhere, in the game, in the menus and in
//! the console, the keys as `controls.toml` has them (`controls`). Esc hides it too, without
//! pausing a game, after the console has had its Esc; the game goes on under it. The command
//! `keys on|off` shows and hides it from a script or from afar. Its words are the messages of
//! `text/en-US/help.ftl` (`own_texts`, #1986), named in its table. In the world it stands for the
//! original's three boxes (docs/decisions/interface.md, "Help in the world lists every key").

use bevy::input::InputSystems;
use bevy::picking::Pickable;
use bevy::prelude::*;
use bevy::text::FontSize;

use crate::controls::{ART_KEYS, ART_SLOTS, Action, Controls, KeysMut, WEAPON_SETS};
use crate::own_texts;

/// A row's keys: the keys of actions, the first of each where there are several, between words
/// before and after them; or words alone, for the mouse and the console's line. The words are
/// messages' names, none where empty.
pub struct Row {
    before: &'static str,
    actions: &'static [Action],
    after: &'static str,
}

const fn of(actions: &'static [Action]) -> Row {
    Row {
        before: "",
        actions,
        after: "",
    }
}

const fn words(before: &'static str) -> Row {
    Row {
        before,
        actions: &[],
        after: "",
    }
}

impl Row {
    /// Its keys' text, by the controls in force.
    fn text(&self, controls: &Controls) -> String {
        let names = match self.actions {
            [action] => controls.names(*action),
            actions => actions
                .iter()
                .filter_map(|&action| controls.bindings(action).first().map(|b| b.name()))
                .collect::<Vec<_>>()
                .join(", "),
        };
        let between = if self.before.is_empty() || names.is_empty() {
            ""
        } else {
            ", "
        };
        format!(
            "{}{between}{names}{}",
            own_texts::text(self.before),
            own_texts::text(self.after)
        )
    }
}

/// A place's name and its rows: each row's keys and what they do, the words messages' names.
type Place = (&'static str, &'static [(Row, &'static str)]);

/// The keys and what they do, by where they work, the places in two columns side by side, so
/// that the help keeps within the screen's height (#1952): in the game, then everywhere, in the
/// menus and in the console.
pub const KEYS: [&[Place]; 2] = [
    &[(
        "help-in-the-game",
        &[
            (of(&[Action::Help]), "help-help"),
            (words("help-left-button"), "help-run"),
            (of(&[Action::Walk]), "help-walk"),
            (words("help-left-button-on-a-foe"), "help-strike"),
            (
                Row {
                    before: "",
                    actions: &[Action::StrikeAtOnce],
                    after: "help-and-left-button",
                },
                "help-strike-at-once",
            ),
            (words("help-right-button-on-a-foe"), "help-make-art"),
            (words("help-glowing-cursor"), "help-art-ready"),
            (of(&[Action::Labels]), "help-labels"),
            (of(&[Action::Inventory]), "help-inventory"),
            (of(&[Action::QuestBook]), "help-quest-book"),
            (of(&[Action::WorldMap]), "help-world-map"),
            (of(&[Action::Overview]), "help-overview"),
            (of(&[Action::CombatArts]), "help-combat-arts"),
            (of(&[Action::Combos]), "help-combos"),
            (of(&[Action::ZoomIn, Action::ZoomOut]), "help-zoom-keys"),
            (of(&[Action::ZoomBack]), "help-zoom-back"),
            (of(&WEAPON_SETS), "help-weapon-sets"),
            (of(&ART_SLOTS), "help-art-slots"),
            (of(&ART_KEYS), "help-art-keys"),
            (words("help-the-same-over-an-art"), "help-bind"),
            (of(&[Action::BeltPotion]), "help-belt-potion"),
            (
                of(&[
                    Action::PurplePotion,
                    Action::BluePotion,
                    Action::GreenPotion,
                    Action::YellowPotion,
                ]),
                "help-potions",
            ),
            (of(&[Action::FollowerPotion]), "help-follower-potion"),
            (of(&[Action::Collect]), "help-collect"),
            (
                Row {
                    before: "",
                    actions: &[Action::SendItem],
                    after: "help-and-click-on-an-item",
                },
                "help-send-item",
            ),
            (words("help-wheel"), "help-zoom-wheel"),
            (of(&[Action::Pause]), "help-pause"),
            (of(&[Action::QuickSave]), "help-quick-save"),
            (of(&[Action::QuickLoad]), "help-quick-load"),
            (of(&[Action::Saves]), "help-saves"),
            (of(&[Action::Options]), "help-options"),
            (of(&[Action::Screenshot]), "help-screenshot"),
            (of(&[Action::Back]), "help-pause-menu"),
        ],
    )],
    &[
        (
            "help-everywhere",
            &[
                (of(&[Action::Overlay]), "help-overlay"),
                (of(&[Action::Log]), "help-log"),
                (of(&[Action::Window]), "help-window"),
                (of(&[Action::Console]), "help-console"),
                (of(&[Action::SkipMovie]), "help-skip-movie"),
            ],
        ),
        (
            "help-in-the-menus",
            &[
                (
                    Row {
                        before: "help-mouse",
                        actions: &[Action::Next, Action::Previous],
                        after: "",
                    },
                    "help-choose",
                ),
                (
                    Row {
                        before: "help-click",
                        actions: &[Action::Confirm],
                        after: "",
                    },
                    "help-do-it",
                ),
                (
                    of(&[
                        Action::PageUp,
                        Action::PageDown,
                        Action::ScrollStart,
                        Action::ScrollEnd,
                    ]),
                    "help-scroll-list",
                ),
                (of(&[Action::MenuScreenshot]), "help-screenshot"),
                (of(&[Action::Back]), "help-back"),
            ],
        ),
        (
            "help-in-the-console",
            &[
                (words("help-enter"), "help-run-line"),
                (words("help-up-down"), "help-history"),
                (words("help-tab"), "help-complete"),
                (words("help-paste-copy-keys"), "help-paste-copy"),
                (words("help-page-keys"), "help-scroll"),
                (of(&[Action::Back]), "help-close"),
            ],
        ),
    ],
];

/// The text's size on the original's 768-pixel-high screen (`hud`).
const TITLE: f32 = 16.0;
const TEXT: f32 = 11.0;
/// How wide the keys' column is.
const KEY_WIDTH: f32 = 170.0;
/// The panel's padding, the space between its rows, above a place's name and between its two
/// columns.
const PADDING: f32 = 14.0;
const GAP: f32 = 3.0;
const PLACE_MARGIN: f32 = 8.0;
const COLUMN_GAP: f32 = 28.0;
/// The panel's colours, in the frame's sRGB values (`hud`).
const BACK: Color = Color::linear_rgba(0.02, 0.02, 0.03, 0.9);
const GOLD: Color = Color::linear_rgb(0.86, 0.74, 0.45);
const WORDS: Color = Color::linear_rgb(0.85, 0.85, 0.85);

/// Whether the help shows.
#[derive(Resource, Default)]
pub struct Help {
    pub shown: bool,
}

/// The help's panel.
#[derive(Component)]
struct Panel;

fn spawn(mut commands: Commands, controls: Option<Res<Controls>>) {
    let defaults = Controls::default();
    let controls = controls.as_deref().unwrap_or(&defaults);
    let text = |size: f32, colour: Color, words: &str| {
        (
            Text::new(words),
            TextFont {
                font_size: FontSize::Px(size),
                ..default()
            },
            TextColor(colour),
        )
    };
    commands
        .spawn((
            Panel,
            // The whole screen, to centre the panel, letting the mouse through around it.
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
            GlobalZIndex(i32::MAX - 1),
            Visibility::Hidden,
        ))
        .with_children(|screen| {
            screen
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(PADDING)),
                        row_gap: Val::Px(GAP),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(BACK),
                    BorderColor::all(GOLD),
                ))
                .with_children(|panel| {
                    panel.spawn(text(TITLE, GOLD, own_texts::text("help-title")));
                    panel
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(COLUMN_GAP),
                            ..default()
                        })
                        .with_children(|columns| {
                            for places in KEYS {
                                columns
                                    .spawn(Node {
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(GAP),
                                        ..default()
                                    })
                                    .with_children(|column| {
                                        for (place, keys) in places {
                                            column.spawn((
                                                text(TEXT, GOLD, own_texts::text(place)),
                                                Node {
                                                    margin: UiRect::top(Val::Px(PLACE_MARGIN)),
                                                    ..default()
                                                },
                                            ));
                                            for (key, does) in *keys {
                                                column
                                                    .spawn(Node {
                                                        flex_direction: FlexDirection::Row,
                                                        ..default()
                                                    })
                                                    .with_children(|row| {
                                                        row.spawn((
                                                            text(TEXT, WORDS, &key.text(controls)),
                                                            Node {
                                                                width: Val::Px(KEY_WIDTH),
                                                                ..default()
                                                            },
                                                        ));
                                                        row.spawn(text(
                                                            TEXT,
                                                            WORDS,
                                                            own_texts::text(does),
                                                        ));
                                                    });
                                            }
                                        }
                                    });
                            }
                        });
                });
        });
}

/// H shows and hides the help in a game, as the original's H its help screen, the key taken from
/// the game; out of one the key is a letter of the hero's name. Esc hides it, taken from the game
/// so that it does not pause it. Both do nothing while a covering modal or busy dialog shows
/// (`0x757840`, `0x7572C0`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries grouped in tuples"
)]
fn keys(
    mut keys: KeysMut,
    mut help: ResMut<Help>,
    state: Option<Res<State<crate::game::AppState>>>,
    (covers, listing, draft): (
        Query<(), With<crate::esc_menu::Window>>,
        Option<Res<crate::saves_window::Listing>>,
        Option<Res<crate::options::Draft>>,
    ),
    (busy, portals, exporting): (
        Option<Res<crate::pause::Busy>>,
        Option<Res<crate::portals::Menu>>,
        Option<Res<State<crate::pause::Exporting>>>,
    ),
) {
    let in_game = state.is_some_and(|state| *state.get() == crate::game::AppState::InGame);
    let covered = !covers.is_empty()
        || listing.is_some()
        || draft.is_some()
        || busy.is_some_and(|busy| busy.0)
        || portals.is_some_and(|portals| portals.0.is_some())
        || exporting.is_some_and(|state| *state.get() == crate::pause::Exporting::Shown);
    if !in_game || covered {
        return;
    }
    if keys.take(Action::Help) {
        help.shown = !help.shown;
    } else if help.shown && keys.take(Action::Back) {
        help.shown = false;
    }
}

/// Clears the help flag when leaving a game so it does not leak into menus or another game.
fn clear(mut help: ResMut<Help>) {
    help.shown = false;
}

/// The keys' list as the help shows over the world, where no window's boxes stand in its stead
/// (`help_boxes`).
fn show(
    help: Res<Help>,
    mode: Option<Res<crate::help_boxes::Mode>>,
    mut panel: Single<&mut Visibility, With<Panel>>,
) {
    let world = mode.is_none_or(|mode| *mode == crate::help_boxes::Mode::World);
    let visibility = if help.shown && world {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    if **panel != visibility {
        **panel = visibility;
    }
}

/// The keys' help on H.
pub struct HelpPlugin;

impl Plugin for HelpPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Help>()
            .add_systems(Startup, spawn)
            .add_systems(OnExit(crate::game::AppState::InGame), clear)
            .add_systems(
                PreUpdate,
                keys.after(InputSystems)
                    .after(crate::console::keys)
                    .before(crate::world_map::toggle)
                    .before(crate::quest_book::toggle)
                    .before(crate::inventory::toggle),
            )
            .add_systems(Update, show.after(crate::help_boxes::choose));
    }
}

#[cfg(test)]
mod tests {
    use bevy::input::ButtonState;
    use bevy::input::keyboard::{Key, KeyboardInput};

    use super::*;
    use crate::frame::Menus;

    /// Every place, the columns' in turn.
    fn places() -> impl Iterator<Item = &'static Place> {
        KEYS.iter().flat_map(|column| column.iter())
    }

    #[test]
    fn the_help_names_every_action_by_its_keys() {
        let controls = Controls::default();
        let rows: Vec<(String, &str)> = places()
            .flat_map(|(_, rows)| {
                rows.iter()
                    .map(|(row, does)| (row.text(&controls), own_texts::text(does)))
            })
            .collect();
        // Every action has its row.
        let shown: Vec<Action> = places()
            .flat_map(|(_, rows)| rows.iter().flat_map(|(row, _)| row.actions.iter().copied()))
            .collect();
        for action in Action::all() {
            assert!(shown.contains(&action), "{action:?}");
        }
        for (keys, does) in [
            ("H", "this help"),
            ("Shift", "walk rather than run, while held"),
            ("Control+left button", "strike at once"),
            ("1, 2, 3, 4, 5", "the weapon sets"),
            (
                "F1, F2, F3, F4, F5, F6",
                "the art of the key into the selected slot",
            ),
            ("Q, W, E, R", "a purple, blue, green or yellow potion"),
            ("Mouse, ArrowDown, ArrowUp", "choose"),
            ("Click, Enter, NumpadEnter", "do it"),
            ("Ctrl+V, Ctrl+C", "paste, copy the line"),
            ("Escape, Space", "held, as either button, stop a movie"),
        ] {
            assert!(rows.contains(&(keys.to_owned(), does)), "{keys}: {rows:#?}");
        }
    }

    #[test]
    fn the_table_names_every_message_of_the_helps_file_and_no_other() {
        let mut named = vec!["help-title"];
        for (place, rows) in places() {
            named.push(place);
            for (row, does) in *rows {
                named.extend(
                    [row.before, row.after, does]
                        .into_iter()
                        .filter(|n| !n.is_empty()),
                );
            }
        }
        for name in &named {
            assert!(own_texts::has(name), "{name}");
        }
        for name in own_texts::names().filter(|name| name.starts_with("help-")) {
            assert!(named.contains(&name), "{name} is named by no row");
        }
    }

    #[test]
    fn each_column_keeps_within_the_screens_height() {
        // A line of Bevy's text is 1.2 of its size high, and the panel's gap follows each.
        let line = |size: f32| size * 1.2 + GAP;
        let count = |n: usize| f32::from(u16::try_from(n).unwrap());
        for places in KEYS {
            let rows: usize = places.iter().map(|(_, rows)| rows.len()).sum();
            let height = 2.0 * (PADDING + 1.0)
                + line(TITLE)
                + count(places.len()) * (line(TEXT) + PLACE_MARGIN)
                + count(rows) * line(TEXT);
            // Room for a few rows more within the screen.
            assert!(height + 4.0 * line(TEXT) < crate::bar::SCREEN.y, "{height}");
        }
    }

    /// H shows the help in a game, and is a letter of the hero's name out of one (#4001).
    #[test]
    fn h_shows_the_help_in_a_game_and_esc_hides_it_without_reaching_the_game() {
        #[derive(Resource, Default)]
        struct Escaped(u32);
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::input::InputPlugin,
            bevy::state::app::StatesPlugin,
            HelpPlugin,
        ))
        .init_state::<crate::game::AppState>()
        .init_resource::<Escaped>()
        .add_systems(
            Update,
            (|keys: Res<ButtonInput<KeyCode>>, mut escaped: ResMut<Escaped>| {
                if keys.just_pressed(KeyCode::Escape) {
                    escaped.0 += 1;
                }
            })
            .in_set(Menus),
        );
        app.update();
        let press = |app: &mut App, key: KeyCode, logical: Key| {
            for state in [ButtonState::Pressed, ButtonState::Released] {
                app.world_mut().write_message(KeyboardInput {
                    key_code: key,
                    logical_key: logical.clone(),
                    state,
                    text: None,
                    repeat: false,
                    window: Entity::PLACEHOLDER,
                });
                app.update();
            }
        };
        let shown = |app: &mut App| {
            let mut panels = app.world_mut().query_filtered::<&Visibility, With<Panel>>();
            *panels.single(app.world()).unwrap() != Visibility::Hidden
        };
        assert!(!shown(&mut app));
        // In the menus H types the hero's name.
        press(&mut app, KeyCode::KeyH, Key::Character("h".into()));
        assert!(!shown(&mut app));
        app.world_mut()
            .resource_mut::<NextState<crate::game::AppState>>()
            .set(crate::game::AppState::InGame);
        app.update();
        press(&mut app, KeyCode::KeyH, Key::Character("h".into()));
        assert!(shown(&mut app));
        press(&mut app, KeyCode::Escape, Key::Escape);
        assert!(!shown(&mut app));
        assert_eq!(app.world().resource::<Escaped>().0, 0);
        press(&mut app, KeyCode::Escape, Key::Escape);
        assert_eq!(app.world().resource::<Escaped>().0, 1);
        press(&mut app, KeyCode::KeyH, Key::Character("h".into()));
        press(&mut app, KeyCode::KeyH, Key::Character("h".into()));
        assert!(!shown(&mut app));
    }

    #[test]
    fn modals_and_busy_dialog_block_help_toggle_and_preserve_esc_and_hidden_help() {
        #[derive(Resource, Default)]
        struct Escaped(u32);
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::input::InputPlugin,
            bevy::state::app::StatesPlugin,
            HelpPlugin,
        ))
        .init_state::<crate::game::AppState>()
        .add_sub_state::<crate::pause::Play>()
        .add_sub_state::<crate::pause::Exporting>()
        .init_resource::<Escaped>()
        .init_resource::<crate::help_boxes::Mode>()
        .add_systems(Update, crate::help_boxes::choose.before(show))
        .add_systems(
            Update,
            (|keys: Res<ButtonInput<KeyCode>>, mut escaped: ResMut<Escaped>| {
                if keys.just_pressed(KeyCode::Escape) {
                    escaped.0 += 1;
                }
            })
            .in_set(Menus),
        );
        app.update();
        app.world_mut()
            .resource_mut::<NextState<crate::game::AppState>>()
            .set(crate::game::AppState::InGame);
        app.update();

        let press = |app: &mut App, key: KeyCode, logical: Key| {
            for state in [ButtonState::Pressed, ButtonState::Released] {
                app.world_mut().write_message(KeyboardInput {
                    key_code: key,
                    logical_key: logical.clone(),
                    state,
                    text: None,
                    repeat: false,
                    window: Entity::PLACEHOLDER,
                });
                app.update();
            }
        };
        let panel_visible = |app: &mut App| {
            let mut panels = app.world_mut().query_filtered::<&Visibility, With<Panel>>();
            *panels.single(app.world()).unwrap() != Visibility::Hidden
        };
        let mut check_modal = |name: &str, open: fn(&mut World), close: fn(&mut World)| {
            // Starting hidden: H does not open help.
            app.world_mut().resource_mut::<Help>().shown = false;
            open(app.world_mut());
            app.update();
            press(&mut app, KeyCode::KeyH, Key::Character("h".into()));
            assert!(
                !app.world().resource::<Help>().shown,
                "{name}: H opened help"
            );
            // Starting shown: H leaves help.shown true and Esc reaches the modal unconsumed.
            app.world_mut().resource_mut::<Help>().shown = true;
            app.update();
            let before = app.world().resource::<Escaped>().0;
            press(&mut app, KeyCode::KeyH, Key::Character("h".into()));
            assert!(app.world().resource::<Help>().shown, "{name}: H hid help");
            press(&mut app, KeyCode::Escape, Key::Escape);
            assert!(
                app.world().resource::<Help>().shown,
                "{name}: Esc cleared hidden help"
            );
            assert_eq!(
                app.world().resource::<Escaped>().0,
                before + 1,
                "{name}: Esc was consumed by help"
            );
            close(app.world_mut());
            app.update();
        };

        check_modal(
            "options::Draft",
            |world| {
                world.insert_resource(crate::options::Draft::of(
                    crate::settings::Settings::default(),
                ));
            },
            |world| {
                world.remove_resource::<crate::options::Draft>();
            },
        );
        check_modal(
            "saves_window::Listing",
            |world| world.insert_resource(crate::saves_window::Listing::empty()),
            |world| {
                world.remove_resource::<crate::saves_window::Listing>();
            },
        );
        check_modal(
            "esc_menu::Window",
            |world| {
                world.spawn(crate::esc_menu::Window);
            },
            |world| {
                let ids: Vec<Entity> = world
                    .query_filtered::<Entity, With<crate::esc_menu::Window>>()
                    .iter(world)
                    .collect();
                for id in ids {
                    world.despawn(id);
                }
            },
        );
        check_modal(
            "pause::Busy",
            |world| world.insert_resource(crate::pause::Busy(true)),
            |world| {
                world.remove_resource::<crate::pause::Busy>();
            },
        );
        check_modal(
            "portals::Menu",
            |world| {
                world.insert_resource(crate::portals::Menu(Some(
                    opensacred_rules::portals::Mode::Ancaria,
                )));
            },
            |world| {
                world.remove_resource::<crate::portals::Menu>();
            },
        );
        check_modal(
            "pause::Exporting::Shown",
            |world| {
                world
                    .resource_mut::<NextState<crate::pause::Play>>()
                    .set(crate::pause::Play::Paused);
                world.run_schedule(StateTransition);
                world
                    .resource_mut::<NextState<crate::pause::Exporting>>()
                    .set(crate::pause::Exporting::Shown);
            },
            |world| {
                world
                    .resource_mut::<NextState<crate::pause::Play>>()
                    .set(crate::pause::Play::Running);
            },
        );

        // Help opened before P-pause or the portal dialog hides its Panel while either holds.
        app.world_mut().resource_mut::<Help>().shown = true;
        app.update();
        assert!(panel_visible(&mut app));
        app.world_mut().insert_resource(crate::pause::Busy(true));
        app.update();
        assert!(!panel_visible(&mut app));
        app.world_mut().remove_resource::<crate::pause::Busy>();
        app.update();
        assert!(panel_visible(&mut app));
        app.world_mut().insert_resource(crate::portals::Menu(Some(
            opensacred_rules::portals::Mode::Ancaria,
        )));
        app.update();
        assert!(!panel_visible(&mut app));
        app.world_mut().remove_resource::<crate::portals::Menu>();
        app.update();
        assert!(panel_visible(&mut app));

        // Leaving InGame clears help.shown.
        app.world_mut()
            .resource_mut::<NextState<crate::game::AppState>>()
            .set(crate::game::AppState::Menu);
        app.update();
        assert!(!app.world().resource::<Help>().shown);
    }

    #[test]
    fn escape_closes_help_alone_over_world_map_quest_book_and_inventory() {
        let mut map = crate::world_map::Map::default();
        map.shown = true;
        let mut book = crate::quest_book::Book::default();
        book.shown = true;
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::input::InputPlugin,
            bevy::state::app::StatesPlugin,
        ))
        .init_state::<crate::game::AppState>()
        .init_state::<crate::pause::Play>()
        .add_sub_state::<crate::pause::Exporting>()
        .add_message::<crate::sfx::Play>()
        .insert_resource(crate::hud::Pointer::default())
        .insert_resource(UiScale(1.0))
        .insert_resource(crate::bar::UiImages::default())
        .insert_resource(map)
        .insert_resource(crate::pause::Still::default())
        .insert_resource(book)
        .insert_resource(crate::inventory::Shown(true))
        .insert_resource(crate::inventory::Page(0))
        .insert_resource(crate::inventory::Opening::default())
        .insert_resource(crate::inventory::PendingPageSound::default())
        // Register the three window toggles BEFORE `HelpPlugin`'s `keys` to verify the explicit
        // `.before(...)` ordering closes Help alone on Escape.
        .add_systems(
            PreUpdate,
            (
                crate::world_map::toggle,
                crate::quest_book::toggle,
                crate::inventory::toggle,
            )
                .chain()
                .after(InputSystems)
                .run_if(in_state(crate::game::AppState::InGame)),
        )
        .add_plugins(HelpPlugin);
        app.update();
        app.world_mut()
            .resource_mut::<NextState<crate::game::AppState>>()
            .set(crate::game::AppState::InGame);
        app.update();

        app.world_mut().resource_mut::<Help>().shown = true;
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::Escape,
            logical_key: Key::Escape,
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();

        assert!(!app.world().resource::<Help>().shown);
        assert!(app.world().resource::<crate::world_map::Map>().shown);
        assert!(app.world().resource::<crate::quest_book::Book>().shown);
        assert!(app.world().resource::<crate::inventory::Shown>().0);
    }
}
