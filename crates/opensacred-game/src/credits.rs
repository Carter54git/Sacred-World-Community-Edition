//! The credits of the main menu's Extras (#2929; docs/re/menus.md, "The credits";
//! docs/decisions/interface.md, "Action buttons fire on pointer release"): the main
//! menu's state 3 (`cUI_MainMenu +0x154`), its picture and water with no items, the lines of
//! `credits2.txt` (`0x715F10`) climbing over them from the screen's foot at 50 pixels a second in
//! the font 3, centred, 25 pixels apart, a heading white and a name `0xFFFFFF80`, each line's
//! text the game's text its key names, empty where none (`0x7128D0`); once the lines and four
//! more have passed the screen's top the Extras come back, as a click on the Cancel button at the
//! bottom right (`+0x18C`, images 280 to 282, `0x7125B0`) or Esc (`0x712410`) brings them at once.

use bevy::picking::events::{PointerClick, PointerOut, PointerOver};
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;

use crate::bar::{self, UiImages};
use crate::fixed_step::LoadTracked as _;
use crate::game::FONT;
use crate::lines::Texts;
use crate::menu::{MainMenu, SCREEN, Screen};
use crate::saves_window::{lettering, stretched, word_node};
use crate::ui_tree::UiName;

/// The credits' file among the converted assets: `Sacred.exe` reads `credits2.txt` alone
/// (docs/02 §11).
const FILE: &str = "ui/texts/credits2.txt";
/// Where the lines' top starts, the screen's foot, and how fast it climbs, in pixels a second
/// (`+0x17C` set to 768.0 as the screen shows, `0x711DA0`; less the frame's seconds times 50,
/// `0x7128D0`).
const START: f32 = 768.0;
const PACE: f32 = 50.0;
/// A line's height, the font 3's of `A`, and the lines past the last whose height the top
/// climbs above the screen's before the Extras come back (`0x7128D0`).
const LINE: f32 = 25.0;
const PAST: f32 = 4.0;
/// The font 3, AntiquaSSK 16, at the size the overview writes it, and how far down its line its
/// letters stand (`overview`).
const SIZE: f32 = 24.0;
const DROP: f32 = 2.0;
/// The colours of a heading (`TYPE`) and of a name (`SUB`) (`0x715F10`: -1 and `0xFFFFFF80`).
const HEADING: u32 = 0xFFFF_FFFF;
const NAME: u32 = 0xFFFF_FF80;
/// The Cancel button: its middle's corner (`0x715DFA`), its pieces (`2 × w(281)` by `h(281)`),
/// its word's size and how far up its word's rectangle is raised (`0x715ED6`;
/// `saves_window::word_node`), and its word's colours, white and `0xFFFFFF80` under the cursor.
const CANCEL_AT: Vec2 = Vec2::new(844.0, 704.0);
const BUTTON: [u32; 3] = [280, 281, 282];
const WORDS: f32 = 20.0;
const RISE: f32 = 3.0;
const LIT: u32 = 0xFFFF_FF80;

/// A line of the credits' file: a heading's or a name's text by its key, or an empty line.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Line {
    Heading(String),
    Name(String),
    Empty,
}

/// The lines of a credits' file (`0x715F10`): its words, each `//` taking the rest of its line
/// away, `TYPE = KEY` a heading, `SUB = KEY` a name, `NEWLINE` an empty line, any other word
/// passed over.
fn parse(text: &str) -> Vec<Line> {
    let mut words = text.lines().flat_map(|line| {
        let line = line.split("//").next().unwrap_or_default();
        line.replace('=', " = ")
            .split_whitespace()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    });
    let mut lines = Vec::new();
    while let Some(word) = words.next() {
        let line: fn(String) -> Line = match word.as_str() {
            "TYPE" => Line::Heading,
            "SUB" => Line::Name,
            "NEWLINE" => {
                lines.push(Line::Empty);
                continue;
            }
            _ => continue,
        };
        // The word after the keyword, its `=`, passed over; the next its key.
        let _ = words.next();
        if let Some(key) = words.next() {
            lines.push(line(key));
        }
    }
    lines
}

/// The lines' top after `seconds` more from `top`.
fn climbed(top: f32, seconds: f32) -> f32 {
    top - seconds * PACE
}

/// Whether the lines' top `top` of `count` lines has climbed past their end: their height and
/// four lines' more above the screen's top.
fn ended(top: f32, count: usize) -> bool {
    let count = u16::try_from(count).map_or(f32::from(u16::MAX), f32::from);
    top < -(LINE * (count + PAST))
}

/// The credits shown: their lines' count and their top.
#[derive(Resource, Debug, Default)]
struct Shown {
    count: usize,
    top: f32,
}

/// The column of the lines, which climbs.
#[derive(Component)]
struct Column;

/// The Cancel button's word, lit under the cursor.
#[derive(Component)]
struct Cancel;

/// The credits' lines over the main menu's picture, and the Cancel button
/// (docs/decisions/interface.md, "Credits' Cancel silent off the credits page").
fn show(
    mut commands: Commands,
    (assets, ui, texts): (Res<AssetServer>, Option<Res<UiImages>>, Option<Res<Texts>>),
    main_menu: Query<Entity, With<MainMenu>>,
) {
    let lines = crate::files::read_to_string(crate::files::path(FILE))
        .map(|text| parse(&text))
        .unwrap_or_else(|e| {
            warn!("credits: reading {FILE}: {e}");
            Vec::new()
        });
    commands.insert_resource(Shown {
        count: lines.len(),
        top: START,
    });
    let font: Handle<Font> = assets.load_tracked(FONT);
    let text = |key: &str| {
        texts
            .as_deref()
            .and_then(|texts| texts.named(key))
            .unwrap_or_default()
            .to_owned()
    };
    let words = text("UI_CANCEL");
    let spawn_contents = |picture: &mut ChildSpawnerCommands| {
        picture
            .spawn((
                DespawnOnExit(Screen::Credits),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Px(SCREEN.x),
                    height: Val::Px(SCREEN.y),
                    overflow: Overflow::clip(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|clip| {
                clip.spawn((
                    Column,
                    Node {
                        flex_direction: FlexDirection::Column,
                        ..bar::placed(Vec2::new(0.0, START), Vec2::new(SCREEN.x, 0.0))
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|column| {
                    for line in &lines {
                        let (words, colour) = match line {
                            Line::Heading(key) => (text(key), HEADING),
                            Line::Name(key) => (text(key), NAME),
                            Line::Empty => (String::new(), HEADING),
                        };
                        column.spawn((
                            Node {
                                width: Val::Px(SCREEN.x),
                                height: Val::Px(LINE),
                                flex_shrink: 0.0,
                                justify_content: JustifyContent::Center,
                                padding: UiRect::top(Val::Px(DROP)),
                                ..default()
                            },
                            Pickable::IGNORE,
                            children![(
                                Text::new(words),
                                lettering(&font, SIZE),
                                TextLayout::no_wrap(),
                                TextColor(crate::tooltip::argb(colour)),
                                Pickable::IGNORE,
                            )],
                        ));
                    }
                });
            });
        if let Some(ui) = ui.as_deref() {
            cancel(picture, (ui, &assets, &font), words);
        }
    };
    if let Ok(menu_entity) = main_menu.single() {
        commands.entity(menu_entity).with_children(spawn_contents);
    } else {
        commands
            .spawn((
                DespawnOnExit(Screen::Credits),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                GlobalZIndex(1),
                Pickable::IGNORE,
            ))
            .with_children(|root| {
                root.spawn((
                    Node {
                        width: Val::Px(SCREEN.x),
                        height: Val::Px(SCREEN.y),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(spawn_contents);
            });
    }
}

/// The Cancel button: its pieces, the middle stretched over its size, and its word, which a click
/// presses (docs/decisions/interface.md, "Credits' Cancel silent off the credits page").
fn cancel(
    picture: &mut ChildSpawnerCommands,
    (ui, assets, font): (&UiImages, &AssetServer, &Handle<Font>),
    words: String,
) {
    let [left, middle, right] = BUTTON;
    let cancel_size = crate::busy_dialog::button_size(ui, 2.0);
    picture.spawn((
        DespawnOnExit(Screen::Credits),
        bar::piece(
            ui,
            assets,
            left,
            CANCEL_AT - Vec2::new(ui.size(left).x, 0.0),
            Vec2::ZERO,
        ),
        Pickable::IGNORE,
    ));
    picture.spawn((
        DespawnOnExit(Screen::Credits),
        stretched((ui, assets), middle, CANCEL_AT, cancel_size),
        Pickable::IGNORE,
    ));
    picture.spawn((
        DespawnOnExit(Screen::Credits),
        bar::piece(
            ui,
            assets,
            right,
            CANCEL_AT + Vec2::new(cancel_size.x, 0.0),
            Vec2::ZERO,
        ),
        Pickable::IGNORE,
    ));
    picture
        .spawn((
            DespawnOnExit(Screen::Credits),
            UiName::aliased("DEFAULT_BUTTON", "cancel"),
            word_node(Rect::from_corners(CANCEL_AT, CANCEL_AT + cancel_size), RISE),
            Pickable::default(),
            children![(
                Cancel,
                Text::new(words),
                lettering(font, WORDS),
                TextColor(Color::WHITE),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            )],
        ))
        .observe(
            |_: On<PointerOver>, mut words: Query<&mut TextColor, With<Cancel>>| {
                for mut colour in &mut words {
                    colour.0 = crate::tooltip::argb(LIT);
                }
            },
        )
        .observe(
            |_: On<PointerOut>, mut words: Query<&mut TextColor, With<Cancel>>| {
                for mut colour in &mut words {
                    colour.0 = Color::WHITE;
                }
            },
        )
        .observe(
            |click: On<PointerClick>,
             mut screen: ResMut<NextState<Screen>>,
             mut sounds: MessageWriter<crate::sfx::Play>| {
                if click.button == PointerButton::Primary {
                    crate::inventory::play(&mut sounds, crate::inventory::CLICK);
                    screen.set(Screen::Extras);
                }
            },
        );
}

/// The lines climb by the frame's time; past their end the Extras come back.
fn climb(
    time: Res<Time>,
    mut shown: ResMut<Shown>,
    mut columns: Query<&mut Node, With<Column>>,
    mut screen: ResMut<NextState<Screen>>,
) {
    shown.top = climbed(shown.top, time.delta_secs());
    for mut node in &mut columns {
        node.top = Val::Px(shown.top);
    }
    if ended(shown.top, shown.count) {
        screen.set(Screen::Extras);
    }
}

/// The credits of the Extras.
pub struct CreditsPlugin;

impl Plugin for CreditsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Shown>()
            .add_systems(
                OnEnter(Screen::Credits),
                show.after(crate::menu::MainScreen),
            )
            .add_systems(Update, climb.run_if(in_state(Screen::Credits)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_gives_headings_names_and_empty_lines() {
        let text = "// a comment\r\nNEWLINE\r\nTYPE=HEAD_A\r\n\tSUB = NAME_B // a note\r\n\
                    SUB=NAME_C//a note\r\nOTHER\r\nNEWLINE\r\n";
        assert_eq!(
            parse(text),
            [
                Line::Empty,
                Line::Heading("HEAD_A".to_owned()),
                Line::Name("NAME_B".to_owned()),
                Line::Name("NAME_C".to_owned()),
                Line::Empty,
            ]
        );
    }

    #[test]
    fn the_lines_climb_until_four_more_have_passed() {
        // 50 pixels a second from the foot.
        assert_eq!(climbed(START, 2.0), 668.0);
        // Three lines end once their top is above -(25 * 7).
        assert!(!ended(-175.0, 3));
        assert!(ended(-175.5, 3));
        // No line ends after four lines' height.
        assert!(ended(-100.5, 0));
        assert!(!ended(-100.0, 0));
    }

    #[test]
    fn credits_reads_layered_file_and_parents_cancel_under_ui_mainmenu() {
        use bevy::picking::events::Pointer as PickingPointer;
        use bevy::picking::pointer::{Location, PointerId};

        let dir =
            std::env::temp_dir().join(format!("opensacred-credits-layered-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let file_path = dir.join(FILE);
        std::fs::create_dir_all(file_path.parent().unwrap()).unwrap();
        std::fs::write(&file_path, "TYPE = CRED_HEAD\nSUB = CRED_NAME\nNEWLINE\n").unwrap();
        crate::files::init(&dir).unwrap();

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
        .init_state::<crate::game::AppState>()
        .add_plugins((crate::menu::MenuPlugin, CreditsPlugin))
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<crate::game::Request>()
        .insert_resource(UiImages::for_test_entries(&[
            (280, [0, 0, 45, 37], [false; 2]),
            (281, [0, 0, 38, 37], [false; 2]),
            (282, [0, 0, 46, 37], [false; 2]),
        ]))
        .add_message::<crate::sfx::Play>();
        app.update();
        app.world_mut()
            .resource_mut::<NextState<Screen>>()
            .set(Screen::Credits);
        app.update();

        assert_eq!(app.world().resource::<Shown>().count, 3);
        let menu_root = app
            .world_mut()
            .query_filtered::<Entity, With<MainMenu>>()
            .single(app.world())
            .expect("UI_MAINMENU spawned");
        let (cancel_entity, cancel_name, cancel_node, cancel_parent) = app
            .world_mut()
            .query::<(Entity, &UiName, &Node, &ChildOf)>()
            .iter(app.world())
            .find(|(_, name, ..)| name.name == "DEFAULT_BUTTON")
            .expect("credits Cancel spawned with UiName DEFAULT_BUTTON");
        assert_eq!(cancel_name.alias, Some("cancel"));
        assert_eq!(cancel_parent.parent(), menu_root);
        assert_eq!(cancel_node.left, Val::Px(844.0));
        assert_eq!(cancel_node.top, Val::Px(704.0));
        assert_eq!(cancel_node.width, Val::Px(76.0));
        assert_eq!(cancel_node.height, Val::Px(37.0));

        let location = Location {
            target: bevy::camera::NormalizedRenderTarget::None {
                width: 1024,
                height: 768,
            },
            position: Vec2::ZERO,
        };
        let pointer = PickingPointer::new(PointerId::Mouse, location);
        let hit = bevy::picking::backend::HitData::new(Entity::PLACEHOLDER, 0.0, None, None);
        app.world_mut().trigger(PointerClick {
            entity: cancel_entity,
            pointer,
            button: PointerButton::Primary,
            hit,
            duration: std::time::Duration::ZERO,
            count: 1,
        });
        app.update();
        assert_eq!(
            *app.world().resource::<State<Screen>>().get(),
            Screen::Extras
        );
        let sounds: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<crate::sfx::Play>>()
            .drain()
            .collect();
        assert_eq!(sounds.len(), 1);
        assert_eq!(sounds[0].sound, crate::sfx::Of::Id(crate::inventory::CLICK));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn credits_cancel_scales_with_ui_images_281() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            AssetPlugin::default(),
        ))
        .init_asset::<Font>()
        .init_asset::<Image>()
        .init_state::<crate::game::AppState>()
        .add_sub_state::<Screen>()
        .add_plugins(CreditsPlugin)
        .insert_resource(UiImages::for_test_entries(&[
            (280, [0, 0, 45, 44], [false; 2]),
            (281, [0, 0, 50, 44], [false; 2]),
            (282, [0, 0, 46, 44], [false; 2]),
        ]));
        app.update();
        app.world_mut()
            .resource_mut::<NextState<Screen>>()
            .set(Screen::Credits);
        app.update();
        let node = app
            .world_mut()
            .query::<(&UiName, &Node)>()
            .iter(app.world())
            .find(|(name, _)| name.name == "DEFAULT_BUTTON")
            .map(|(_, node)| node)
            .expect("credits Cancel spawned");
        assert_eq!(node.width, Val::Px(100.0));
        assert_eq!(node.height, Val::Px(44.0));
    }
}
