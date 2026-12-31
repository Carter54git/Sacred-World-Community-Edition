//! The main menu, its submenus and the choice of the hero (docs/10 §4). The main
//! menu is the original's (docs/re/menus.md, #1118): its picture of 12 tiles over its moving water
//! (`ripples`, #1127), the column of its items in Carolingia, gold, lit under the cursor with a
//! glow and fading in as a menu replaces another, and the Multiplayer and Extras submenus, whose
//! movies play (#1946) and whose credits roll (`credits`, #2929); the items whose screens the
//! game does not have yet stand greyed: the Multiplayer submenu's networks, which wait for M9. The
//! campaigns
//! open their choices of the hero (`choice`), Load Game the saves' window (`saves_window`, #1990)
//! and Options the options window (`options`, #2340); a paused game's menu is the original's Esc
//! menu (`esc_menu`, #1410). The mouse chooses by pointing and clicking, the keyboard with the
//! arrows and Enter; Esc goes back a screen (docs/decisions/interface.md, "Menus' scale and
//! keys").

use std::collections::HashMap;
use std::path::Path;

use crate::fixed_step::LoadTracked as _;
use crate::game::{AppState, FONT};
use crate::hud;
use crate::lines::Texts;
use crate::movies::Show;
use crate::ripples::{self, Pond, Ripples};
use crate::settings::{Movies, Settings};
use crate::ui_tree::UiName;
use bevy::picking::events::{PointerClick, PointerEnter};
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::text::{FontSize, LineBreak};

/// The menu's screen.
#[derive(SubStates, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[source(AppState = AppState::Menu)]
pub enum Screen {
    #[default]
    Main,
    Multiplayer,
    Extras,
    Heroes,
    /// The saves' window for loading (`saves_window`, #1990).
    Load,
    Underworld,
    /// The options window (`options`, #2340).
    Options,
    /// The Ancaria campaign's import of a saved hero (`choice`, #2552).
    Import,
    /// The Extras' credits (`credits`, #2929).
    Credits,
}

/// What an item of a menu does.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Ancaria,
    Underworld,
    Multiplayer,
    Options,
    LoadGame,
    Extras,
    Quit,
    LocalNetwork,
    ClosedInternet,
    OpenInternet,
    Credits,
    Intro,
    Extro,
    UnderworldIntro,
    UnderworldExtro,
    Back,
}

impl Item {
    /// The name of its text among the game's texts (docs/re/menus.md), a number's for `res:N`,
    /// and the word it shows without them.
    fn text(self) -> (&'static str, &'static str) {
        match self {
            Self::Ancaria => ("UI_MAINMENU_CAMPAIGN_SACRED", "Ancaria"),
            Self::Underworld => ("UI_MAINMENU_CAMPAIGN_ADDON", "Underworld"),
            Self::Multiplayer => ("1042", "Multiplayer"),
            Self::Options => ("1043", "Options"),
            Self::Extras => ("1044", "Extras"),
            Self::LoadGame => ("1045", "Load Game"),
            Self::Quit => ("1046", "Quit"),
            Self::LocalNetwork => ("UI_MAIN_LAN2", "Local Network"),
            Self::ClosedInternet => ("UI_MAIN_INET_CLOSED", "Closed Internet"),
            Self::OpenInternet => ("UI_NET_OPENNET", "Open Internet"),
            Self::Credits => ("UI_MAIN_CREDITS", "Credits"),
            Self::Intro => ("UI_MAIN_INTRO", "Intro"),
            Self::Extro => ("UI_MAIN_EXTRO", "Extro"),
            Self::UnderworldIntro => ("UI_MAIN_INTRO_UW", "Underworld Intro"),
            Self::UnderworldExtro => ("UI_MAIN_EXTRO_UW", "Underworld Extro"),
            Self::Back => ("UI_NET_BACK", "Back"),
        }
    }

    /// The name of its label on `screen` (docs/re/menus.md, "The main menu's controls").
    fn ui_name(self, screen: Screen) -> &'static str {
        match self {
            Self::Ancaria => "UI_LABEL_NEWGAME",
            Self::Underworld => "UI_LABEL_NEWADDON",
            Self::Multiplayer => "UI_LABEL_MULTIPLAYER",
            Self::Options => "UI_LABEL_OPTIONS",
            Self::LoadGame => "UI_LABEL_LOADGAME",
            Self::Extras => "UI_LABEL_EXTRAS",
            Self::Quit => "UI_LABEL_QUIT",
            Self::LocalNetwork => "UI_LABEL_MP_LAN",
            Self::ClosedInternet => "UI_LABEL_MP_INET_CLOSED",
            Self::OpenInternet => "UI_LABEL_MP_INET_OPEN",
            Self::Credits => "UI_LABEL_XTR_CREDITS",
            Self::Intro => "UI_LABEL_XTR_INTRO",
            Self::Extro => "UI_LABEL_XTR_EXTRO",
            Self::UnderworldIntro => "UI_LABEL_XTR_INTRO_UW",
            Self::UnderworldExtro => "UI_LABEL_XTR_EXTRO_UW",
            Self::Back if screen == Screen::Multiplayer => "UI_LABEL_MP_BACK",
            Self::Back => "UI_LABEL_XTR_BACK",
        }
    }

    /// Whether it does anything yet.
    fn works(self) -> bool {
        // Not followed (#6888): Multiplayer submenu entries (Local Network, Closed Internet, Open
        // Internet) open `UI_WND_NETWORK` (`0x71492A`, `0x714B38`, `0x714D3E`).
        !matches!(
            self,
            Self::LocalNetwork | Self::ClosedInternet | Self::OpenInternet
        )
    }

    /// The movie it plays, the Extras' (`0x7125B0`).
    fn movie(self) -> Option<&'static str> {
        match self {
            Self::Intro => Some("intro"),
            Self::Extro => Some("extro"),
            Self::UnderworldIntro => Some("introuw"),
            Self::UnderworldExtro => Some("extrouw"),
            _ => None,
        }
    }
}

/// The items of the main menu's screens, each with its row: the rows 32 pixels apart, the row 0's
/// centre on the row 287 of the original's screen, an empty row before the last item. The Extras
/// offer each campaign's extro once `movies` says it has played, after the campaign's intro
/// (`0x713670`).
fn rows(screen: Screen, movies: &Movies) -> Vec<(Item, u8)> {
    match screen {
        Screen::Main => vec![
            (Item::Ancaria, 0),
            (Item::Underworld, 1),
            (Item::Multiplayer, 2),
            (Item::Options, 3),
            (Item::LoadGame, 4),
            (Item::Extras, 5),
            (Item::Quit, 7),
        ],
        Screen::Multiplayer => vec![
            (Item::LocalNetwork, 1),
            (Item::ClosedInternet, 2),
            (Item::OpenInternet, 3),
            (Item::Back, 5),
        ],
        Screen::Extras => {
            let items = [
                Some(Item::Credits),
                Some(Item::Intro),
                movies.extro.then_some(Item::Extro),
                Some(Item::UnderworldIntro),
                movies.extro_underworld.then_some(Item::UnderworldExtro),
            ];
            let mut rows: Vec<(Item, u8)> = items.into_iter().flatten().zip(0..).collect();
            let back = rows.last().map_or(0, |&(_, row)| row + 2);
            rows.push((Item::Back, back));
            rows
        }
        Screen::Heroes
        | Screen::Underworld
        | Screen::Import
        | Screen::Load
        | Screen::Options
        | Screen::Credits => Vec::new(),
    }
}

/// An item's place on its screen, in the order of the arrows.
#[derive(Component)]
struct Place(usize);

/// An item of the main menu's screens, which the original's gold and glow light.
#[derive(Component)]
struct Gilded(Item, usize);

/// The place of the item chosen on the screen: the one the mouse points at, or the arrows moved
/// to.
#[derive(Resource, Default)]
struct Chosen(usize);

/// How long the screen has shown, in seconds, which its items fade in by.
#[derive(Resource, Default)]
struct Shown(f32);

/// The menus' images, relative to the asset directory, if the converted assets have them.
#[derive(Resource, Default)]
pub struct Images {
    /// The main menu's picture, which the converter assembles from its tiles (#1824).
    background: Background,
    /// The main menu's water: its bed, the portal reflected in it, and the first game's portal
    /// that the menu's first showing reflects (docs/re/menus.md, "The water").
    bed: Option<String>,
    reflection: Option<String>,
    first: Option<String>,
}

impl Images {
    /// Finds the main menu's picture and water among the converted assets.
    pub fn find(assets: &Path) -> Self {
        let mut found = hud::find_textures(
            assets,
            &["ui_uw_main_center", "ui_uw_main_ref", "ui_main_ref"],
        );
        let first = found.pop().flatten();
        let reflection = found.pop().flatten();
        let bed = found.pop().flatten();
        Self {
            background: Background::find(assets, PICTURE),
            bed,
            reflection,
            first,
        }
    }
}

/// Whether the main menu has not shown another screen yet since the menus started: its water
/// then reflects the first game's portal, as the menus' start sets it after the menu has set its
/// own (`0x7598E0`, `0x711EE0`).
#[derive(Resource)]
struct FirstShowing(bool);

impl Default for FirstShowing {
    fn default() -> Self {
        Self(true)
    }
}

/// The menus' words from the game's texts, by their names.
#[derive(Resource, Default)]
pub struct Words(HashMap<&'static str, String>);

impl Words {
    /// The words of the menus' items, of the choice of the hero and of the options window among
    /// `texts`.
    pub fn read(texts: &Texts) -> Self {
        // Every item that any settings show.
        let all = Movies {
            show: true,
            extro: true,
            extro_underworld: true,
        };
        let names = [Screen::Main, Screen::Multiplayer, Screen::Extras]
            .into_iter()
            .flat_map(|screen| {
                rows(screen, &all)
                    .into_iter()
                    .map(|(item, _)| item.text().0)
            })
            .chain(crate::choice::names())
            .chain(crate::options::names());
        Self(
            names
                .filter_map(|name| Some((name, texts.named(name)?.to_owned())))
                .collect(),
        )
    }

    /// What `item` says.
    fn of(&self, item: Item) -> &str {
        let (name, word) = item.text();
        self.get(name).unwrap_or(word)
    }

    /// The text named `name`, if the game's texts have it.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str)
    }
}

/// The original's screen, which the menus' pictures fill.
pub const SCREEN: Vec2 = Vec2::new(1024.0, 768.0);

/// The main menu's label box (`0x713670`; `docs/re/menus.md`, "The main menu's controls"):
/// `256 × 30` at `x = 384`, row `0` starting at `top = 270`, stepped every `32` rows, and the
/// items' size in Carolingia.
const LABEL_LEFT: f32 = 384.0;
const LABEL_WIDTH: f32 = 256.0;
const LABEL_HEIGHT: f32 = 30.0;
const FIRST_ROW_TOP: f32 = 270.0;
const ROW: f32 = 32.0;
const ITEM_SIZE: f32 = 29.0;
/// The main menu's font, Carolingia (`font/CAROLING.TTF`).
pub(crate) const MENU_FONT: &str = "ui/fonts/caroling.ttf";
/// The items' gold, an item lit, one that does nothing yet and their dark outline, in the frame's
/// sRGB values (`hud`): flat midpoint gold instead of the original's vertical gradient
/// (docs/decisions/interface.md, "Main menu items in flat gold").
const ITEM_GOLD: Color = Color::linear_rgb(0.94, 0.70, 0.26);
const ITEM_LIT: Color = Color::linear_rgb(1.0, 0.96, 0.72);
pub(crate) const ITEM_GREY: Color = Color::linear_rgb(0.52, 0.48, 0.42);
pub(crate) const OUTLINE: Color = Color::linear_rgb(0.08, 0.0, 0.0);
/// The glow behind an item lit: pale, blurred at its edges.
const GLOW: Color = Color::linear_rgba(1.0, 0.95, 0.8, 0.45);
const GLOW_BLUR: f32 = 10.0;
const GLOW_SPREAD: f32 = 2.0;
/// How long a screen's items take to fade in, in seconds.
const FADE: f32 = 0.25;
/// The size of the version in the picture's bottom right corner.
const VERSION_SIZE: f32 = 12.0;
const VERSION: Color = Color::linear_rgb(0.85, 0.85, 0.85);

/// An item's node, chosen when the mouse enters it and done when it is clicked, if it does
/// anything yet.
fn item<'a>(
    parent: &'a mut ChildSpawnerCommands,
    item: Item,
    place: usize,
    node: impl Bundle,
) -> EntityCommands<'a> {
    let mut entity = parent.spawn((item, Place(place), node));
    entity
        .observe(move |_: On<PointerEnter>, mut chosen: ResMut<Chosen>| {
            if item.works() {
                chosen.0 = place;
            }
        })
        .observe(move |click: On<PointerClick>, mut commands: Commands| {
            if click.button == PointerButton::Primary {
                commands.run_system_cached_with(act, item);
            }
        });
    entity
}

/// Marker for the `UI_MAINMENU` 1024 × 768 screen container so [`crate::credits`] parents its
/// Cancel button inside `UI_MAINMENU`.
#[derive(Component)]
pub(crate) struct MainMenu;

/// System set holding [`main_screen`] so [`crate::credits`] can parent its Cancel button under
/// [`MainMenu`] after the screen spawns.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct MainScreen;

/// The main menu or a submenu: the original's picture over its water, with the column of the
/// screen's items (docs/decisions/interface.md, "Texts placed by Bevy's layout", "Main menu items
/// in flat gold"), the first that does anything chosen, and the game's version in its corner.
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources one by one"
)]
fn main_screen(
    mut commands: Commands,
    screen: Res<State<Screen>>,
    images: Res<Images>,
    words: Res<Words>,
    assets: Res<AssetServer>,
    mut chosen: ResMut<Chosen>,
    mut shown: ResMut<Shown>,
    first: Res<FirstShowing>,
    mut ripples: Ripples,
    mut targets: ResMut<Assets<Image>>,
    settings: Option<Res<Settings>>,
) {
    let screen = *screen.get();
    let items = rows(
        screen,
        &settings.map(|s| s.movies.clone()).unwrap_or_default(),
    );
    chosen.0 = items.iter().position(|(item, _)| item.works()).unwrap_or(0);
    shown.0 = 0.0;
    let pond = Pond {
        bed: images.bed.as_ref(),
        reflection: if first.0 {
            &images.first
        } else {
            &images.reflection
        }
        .as_ref(),
        view: ripples::MAIN,
        cave: false,
    };
    let water = ripples.spawn(&mut commands, (&mut targets, &assets), (screen, &pond));
    let font: Handle<Font> = assets.load_tracked(MENU_FONT);
    let small: Handle<Font> = assets.load_tracked(FONT);
    commands
        .spawn((
            DespawnOnExit(screen),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::BLACK),
        ))
        .with_children(|root| {
            root.spawn((
                MainMenu,
                Node {
                    width: Val::Px(SCREEN.x),
                    height: Val::Px(SCREEN.y),
                    flex_shrink: 0.0,
                    ..default()
                },
                UiName::new(crate::ui_tree::MAIN_MENU),
            ))
            .with_children(|picture| {
                self::water(picture, water);
                images.background.spawn(picture, &assets, ());
                for (place, &(entry, row)) in items.iter().enumerate() {
                    item(
                        picture,
                        entry,
                        place,
                        (
                            UiName::new(entry.ui_name(screen)),
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(LABEL_LEFT),
                                top: Val::Px(FIRST_ROW_TOP + ROW * f32::from(row)),
                                width: Val::Px(LABEL_WIDTH),
                                height: Val::Px(LABEL_HEIGHT),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            children![(
                                Gilded(entry, place),
                                Text::new(words.of(entry)),
                                TextFont {
                                    font: font.clone().into(),
                                    font_size: FontSize::Px(ITEM_SIZE),
                                    ..default()
                                },
                                TextLayout::new(Justify::Center, LineBreak::NoWrap),
                                TextColor(Color::NONE),
                                TextShadow {
                                    offset: Vec2::splat(1.0),
                                    color: Color::NONE,
                                },
                                Node {
                                    padding: UiRect::horizontal(Val::Px(6.0)),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                                BoxShadow::new(
                                    Color::NONE,
                                    Val::Px(0.0),
                                    Val::Px(0.0),
                                    Val::Px(GLOW_SPREAD),
                                    Val::Px(GLOW_BLUR),
                                ),
                                Pickable::IGNORE,
                            )],
                        ),
                    );
                }
                picture.spawn((
                    Text::new(env!("OPENSACRED_VERSION")),
                    TextFont {
                        font: small.into(),
                        font_size: FontSize::Px(VERSION_SIZE),
                        ..default()
                    },
                    TextColor(VERSION),
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(6.0),
                        bottom: Val::Px(4.0),
                        ..default()
                    },
                ));
            });
        });
}

/// The main menu's picture as the converter assembles it from its 12 tiles (`opensacred-convert
/// ui`, #1824).
const PICTURE: &str = "ui/screens/mainmenu.ktx2";

/// A menu's background: the one picture of it that the converter assembles from its twelve tiles
/// of `texture.pak`, filtered as a whole (#1824, #2634); the tiles themselves are not among the
/// game's assets (#2646).
#[derive(Clone, Debug, Default)]
pub struct Background {
    picture: Option<String>,
}

impl Background {
    /// Finds the picture `picture`, a path under `assets`, among the converted assets.
    pub fn find(assets: &std::path::Path, picture: &str) -> Self {
        Self {
            picture: crate::files::exists(assets.join(picture)).then(|| picture.to_owned()),
        }
    }

    /// Spawns it into `parent` over the whole of the original's screen, with `extra`.
    pub fn spawn(
        &self,
        parent: &mut ChildSpawnerCommands,
        assets: &AssetServer,
        extra: impl Bundle,
    ) {
        let Some(file) = &self.picture else {
            return;
        };
        parent.spawn((
            ImageNode::new(hud::image(assets, file.clone())),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Px(SCREEN.x),
                height: Val::Px(SCREEN.y),
                ..default()
            },
            extra,
        ));
    }
}

/// The picture's height in the window's pixels, by the window's height `window`: the original's
/// 768 scaled to it, not below it.
pub fn picture_height(window: Option<f32>) -> f32 {
    SCREEN.y * window.map_or(1.0, |height| height / SCREEN.y).max(1.0)
}

/// A menu's water (`ripples`), its texture over the whole picture under its background, which
/// leaves the main menu's clear below the row 652.
pub fn water(picture: &mut ChildSpawnerCommands, texture: Handle<Image>) {
    let mut image = ImageNode::new(texture);
    image.image_mode = NodeImageMode::Stretch;
    picture.spawn((
        image,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Px(SCREEN.x),
            height: Val::Px(SCREEN.y),
            ..default()
        },
    ));
}

/// Remembers that the main menu has shown another screen, once a screen not of the main menu
/// shows.
fn forget_first(screen: Option<Res<State<Screen>>>, mut first: ResMut<FirstShowing>) {
    // Tested here rather than as its condition, which a held frame of the fixed step, skipping
    // the system, would spend (`fixed_step::Builds`); the screens' state is the menu's alone.
    let Some(screen) = screen.filter(|screen| screen.is_changed()) else {
        return;
    };
    if !matches!(
        screen.get(),
        Screen::Main | Screen::Multiplayer | Screen::Extras | Screen::Credits
    ) {
        first.0 = false;
    }
}

/// Remembers that the main menu has shown another screen, once a game shows.
fn forget_first_for_game(mut first: ResMut<FirstShowing>) {
    first.0 = false;
}

/// Does what `item` does; an item that does nothing yet does nothing. The Extras' movies play
/// whatever the settings' `[movies] show` says, as the original's Extras clear its player's flag
/// while one plays (`0x7125B0`).
fn act(
    In(item): In<Item>,
    mut screen: ResMut<NextState<Screen>>,
    mut exit: MessageWriter<AppExit>,
    mut shows: MessageWriter<Show>,
) {
    if let Some(movie) = item.movie() {
        shows.write(Show::one(movie));
        return;
    }
    match item {
        Item::Ancaria => screen.set(Screen::Heroes),
        Item::Underworld => screen.set(Screen::Underworld),
        Item::Multiplayer => screen.set(Screen::Multiplayer),
        Item::Extras => screen.set(Screen::Extras),
        Item::LoadGame => screen.set(Screen::Load),
        Item::Options => screen.set(Screen::Options),
        Item::Back => screen.set(Screen::Main),
        Item::Credits => screen.set(Screen::Credits),
        Item::Quit => {
            #[cfg(target_arch = "wasm32")]
            opensacred_data::archive::web::return_to_launcher();
            exit.write(AppExit::Success);
        }
        Item::LocalNetwork
        | Item::ClosedInternet
        | Item::OpenInternet
        | Item::Intro
        | Item::Extro
        | Item::UnderworldIntro
        | Item::UnderworldExtro => {}
    }
}

/// The main menu's question before it quits, asked by Esc (`0x712410`, #3421).
#[derive(Component)]
struct Asking;

/// The answers to the main menu's question: OK quits (the reaction 5), Cancel stays (0).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum Quits {
    Yes,
    No,
}

/// The number of the question that the main menu asks before it quits, 1 to 8, of a roll of
/// `rand()` (`0x71248D`): `⌊roll/32767 · 7 + 1⌋`, the 8 for the largest roll alone.
fn quit_question(roll: u32) -> u32 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a question's number of 1 to 8, as the original's float truncated"
    )]
    let number = (f64::from(roll) / 32_767.0 * 7.0 + 1.0) as u32;
    number.clamp(1, 8)
}

/// The dice of the main menu's question (`rand()`; **estimate**: any seed).
#[derive(Resource)]
struct Questions(opensacred_rules::spawning::Rng);

impl Default for Questions {
    fn default() -> Self {
        Self(crate::seed::dice(0x3421))
    }
}

/// Asks the main menu's question before it quits in the busy dialog: one of
/// `UI_BUSY_REALLY_QUIT1` to `8` at random over OK and Cancel (docs/re/menus.md, "The main menu",
/// #3421; docs/decisions/interface.md, "Action buttons fire on pointer release"); OK quits, Cancel
/// closes it.
fn ask_to_quit(
    commands: &mut Commands,
    (ui, assets, texts): (&crate::bar::UiImages, &AssetServer, Option<&Texts>),
    roll: u32,
) {
    let line = format!("UI_BUSY_REALLY_QUIT{}", quit_question(roll));
    let buttons = crate::busy_dialog::spawn(
        commands,
        (ui, assets, texts),
        (
            (Asking, DespawnOnExit(Screen::Main)),
            (line.as_str(), "Do you really want to quit?"),
        ),
        &[
            (
                Quits::Yes,
                crate::busy_dialog::ok_beside(ui),
                ("UI_NET_OK", "OK"),
            ),
            (
                Quits::No,
                crate::busy_dialog::cancel(ui),
                ("UI_NET_CANCEL", "Cancel"),
            ),
        ],
    );
    for (entity, answer) in buttons {
        commands.entity(entity).observe(
            move |click: On<PointerClick>,
                  mut commands: Commands,
                  asked: Query<Entity, With<Asking>>,
                  mut exit: MessageWriter<AppExit>| {
                if click.button != PointerButton::Primary {
                    return;
                }
                for question in &asked {
                    commands.entity(question).despawn();
                }
                if answer == Quits::Yes {
                    #[cfg(target_arch = "wasm32")]
                    opensacred_data::archive::web::return_to_launcher();
                    exit.write(AppExit::Success);
                }
            },
        );
    }
}

/// System set holding [`keys`] so modal handlers (such as `choice::question_keys`) can run
/// before the menu leaves a screen on Esc.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct MenuKeys;

/// The arrows move the choice among the items that do anything, Enter does it, Esc goes back from
/// a submenu or the heroes to the main menu, from the import to the classes, from the credits to
/// the Extras (`0x712410`, seen; docs/decisions/interface.md, "Menus' scale and keys"), and on
/// the main menu asks whether to quit ([`ask_to_quit`]); while the question shows, Esc dismisses
/// it as Cancel (docs/decisions/interface.md, "Esc dismisses confirmation dialogs") and other keys
/// do nothing.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn keys(
    mut commands: Commands,
    keys: crate::controls::Keys,
    screen: Option<Res<State<Screen>>>,
    mut next: ResMut<NextState<Screen>>,
    mut chosen: ResMut<Chosen>,
    items: Query<(&Item, &Place)>,
    asking: Query<Entity, With<Asking>>,
    choice_questions: Query<(), With<crate::choice::Question>>,
    saves_questions: Query<(), With<crate::saves_window::Question>>,
    (ui, assets, texts, mut questions): (
        Option<Res<crate::bar::UiImages>>,
        Res<AssetServer>,
        Option<Res<Texts>>,
        ResMut<Questions>,
    ),
) {
    if !asking.is_empty() {
        if keys.just_pressed(crate::controls::Action::Back) {
            for question in &asking {
                commands.entity(question).despawn();
            }
        }
        return;
    }
    if !choice_questions.is_empty() || !saves_questions.is_empty() {
        return;
    }
    if keys.just_pressed(crate::controls::Action::Back)
        && screen
            .as_deref()
            .is_some_and(|screen| *screen.get() == Screen::Main)
    {
        if let Some(ui) = ui.as_deref() {
            let roll = questions.0.below(32_768);
            ask_to_quit(&mut commands, (ui, &assets, texts.as_deref()), roll);
        }
        return;
    }
    if keys.just_pressed(crate::controls::Action::Back)
        && let Some(screen) = screen.filter(|screen| *screen.get() != Screen::Main)
    {
        next.set(match screen.get() {
            Screen::Import => Screen::Heroes,
            Screen::Credits => Screen::Extras,
            _ => Screen::Main,
        });
        return;
    }
    let mut places: Vec<usize> = items
        .iter()
        .filter(|(item, _)| item.works())
        .map(|(_, place)| place.0)
        .collect();
    if places.is_empty() {
        return;
    }
    places.sort_unstable();
    let at = places.iter().position(|&place| place == chosen.0);
    let count = places.len();
    if keys.just_pressed(crate::controls::Action::Next) {
        chosen.0 = places[at.map_or(0, |at| (at + 1) % count)];
    }
    if keys.just_pressed(crate::controls::Action::Previous) {
        chosen.0 = places[at.map_or(count - 1, |at| (at + count - 1) % count)];
    }
    if keys.just_pressed(crate::controls::Action::Confirm)
        && let Some((item, _)) = items
            .iter()
            .find(|(item, place)| place.0 == chosen.0 && item.works())
    {
        commands.run_system_cached_with(act, *item);
    }
}

/// A main menu's item, its text's outline and its glow.
type Gilt = (
    &'static Gilded,
    &'static mut TextColor,
    &'static mut TextShadow,
    &'static mut BoxShadow,
);

/// Lights the item chosen: a main menu's in near white with a glow behind it, the others gold
/// and the ones that do nothing yet grey, all fading in as their screen shows. The fade stands
/// while a movie plays, so that the menu's first showing follows the start's logos, as the
/// original makes it after them (`initApp`, docs/re/movies.md).
fn light(
    time: Res<Time>,
    chosen: Res<Chosen>,
    mut shown: ResMut<Shown>,
    movie: Option<Res<crate::movies::Movie>>,
    mut gilded: Query<Gilt>,
) {
    if movie.is_none() {
        shown.0 += time.delta_secs();
    }
    let alpha = (shown.0 / FADE).clamp(0.0, 1.0);
    for (Gilded(item, place), mut text, mut outline, mut glow) in &mut gilded {
        let on = *place == chosen.0 && item.works();
        let colour = if !item.works() {
            ITEM_GREY
        } else if on {
            ITEM_LIT
        } else {
            ITEM_GOLD
        };
        text.0 = colour.with_alpha(alpha);
        outline.color = OUTLINE.with_alpha(alpha);
        if let Some(style) = glow.0.first_mut() {
            style.color = if on {
                GLOW.with_alpha(GLOW.alpha() * alpha)
            } else {
                Color::NONE
            };
        }
    }
}

/// Whether the main menu shows.
fn shown(app: Option<Res<State<AppState>>>) -> bool {
    app.is_some_and(|app| *app.get() == AppState::Menu)
}

/// The main menu, its submenus and their keys.
pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_sub_state::<Screen>()
            .add_message::<Show>()
            .init_resource::<Chosen>()
            .init_resource::<Questions>()
            .init_resource::<Shown>()
            .init_resource::<Images>()
            .init_resource::<Words>()
            .init_resource::<FirstShowing>()
            .add_systems(OnEnter(Screen::Main), main_screen)
            .add_systems(OnEnter(Screen::Multiplayer), main_screen)
            .add_systems(OnEnter(Screen::Extras), main_screen)
            .add_systems(OnEnter(Screen::Credits), main_screen.in_set(MainScreen))
            .add_systems(OnExit(AppState::Menu), forget_first_for_game)
            .add_systems(Update, forget_first)
            .add_systems(
                Update,
                (keys.in_set(crate::frame::Menus).in_set(MenuKeys), light)
                    .chain()
                    .run_if(shown),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Request;

    fn press(app: &mut App, key: KeyCode) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(key);
        keys.clear();
        app.update();
    }

    fn menu_app() -> App {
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
        .init_state::<AppState>()
        .add_plugins(MenuPlugin)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Request>();
        app.update();
        app
    }

    fn screen(app: &App) -> Screen {
        *app.world().resource::<State<Screen>>().get()
    }

    fn items(app: &mut App) -> Vec<Item> {
        let mut items: Vec<(usize, Item)> = app
            .world_mut()
            .query::<(&Item, &Place)>()
            .iter(app.world())
            .map(|(item, place)| (place.0, *item))
            .collect();
        items.sort_unstable_by_key(|(place, _)| *place);
        items.into_iter().map(|(_, item)| item).collect()
    }

    #[test]
    fn the_main_menus_question_is_one_of_eight_the_last_for_the_largest_roll_alone() {
        assert_eq!(quit_question(0), 1);
        assert_eq!(quit_question(4_680), 1);
        assert_eq!(quit_question(4_681), 2);
        assert_eq!(quit_question(32_766), 7);
        assert_eq!(quit_question(32_767), 8);
    }

    #[test]
    fn the_campaign_opens_the_choice_of_the_hero_and_esc_goes_back() {
        let mut app = menu_app();
        assert_eq!(screen(&app), Screen::Main);
        assert_eq!(
            items(&mut app),
            [
                Item::Ancaria,
                Item::Underworld,
                Item::Multiplayer,
                Item::Options,
                Item::LoadGame,
                Item::Extras,
                Item::Quit
            ]
        );
        press(&mut app, KeyCode::Enter);
        assert_eq!(screen(&app), Screen::Heroes);
        press(&mut app, KeyCode::Escape);
        assert_eq!(screen(&app), Screen::Main);
    }

    #[test]
    fn the_items_fade_in_after_the_movie_that_plays() {
        let mut app = menu_app();
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(100),
        ));
        let root = app.world_mut().spawn_empty().id();
        app.insert_resource(crate::movies::Movie::still(root, true));
        app.world_mut().resource_mut::<Shown>().0 = 0.0;
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(app.world().resource::<Shown>().0, 0.0);
        app.world_mut().remove_resource::<crate::movies::Movie>();
        app.update();
        app.update();
        assert!(app.world().resource::<Shown>().0 > 0.0);
    }

    #[test]
    fn the_arrows_pass_over_the_items_that_do_nothing_yet_into_the_submenus() {
        let mut app = menu_app();
        // Down from the Ancaria campaign is the Underworld's, whose choice Esc leaves.
        press(&mut app, KeyCode::ArrowDown);
        press(&mut app, KeyCode::Enter);
        assert_eq!(screen(&app), Screen::Underworld);
        press(&mut app, KeyCode::Escape);
        assert_eq!(screen(&app), Screen::Main);
        // Down twice is Multiplayer.
        press(&mut app, KeyCode::ArrowDown);
        press(&mut app, KeyCode::ArrowDown);
        press(&mut app, KeyCode::Enter);
        assert_eq!(screen(&app), Screen::Multiplayer);
        assert_eq!(
            items(&mut app),
            [
                Item::LocalNetwork,
                Item::ClosedInternet,
                Item::OpenInternet,
                Item::Back
            ]
        );
        // Back is the one item of the submenu that does anything.
        press(&mut app, KeyCode::ArrowDown);
        press(&mut app, KeyCode::Enter);
        assert_eq!(screen(&app), Screen::Main);
        // Up from the Ancaria campaign is Quit; up again, Extras, past the options and the saves.
        press(&mut app, KeyCode::ArrowUp);
        press(&mut app, KeyCode::ArrowUp);
        press(&mut app, KeyCode::Enter);
        assert_eq!(screen(&app), Screen::Extras);
        assert_eq!(items(&mut app).last(), Some(&Item::Back));
        press(&mut app, KeyCode::Escape);
        assert_eq!(screen(&app), Screen::Main);
    }

    #[test]
    fn the_credits_roll_from_the_extras_and_esc_or_their_end_brings_them_back() {
        let mut app = menu_app();
        app.add_plugins(crate::credits::CreditsPlugin);
        app.world_mut()
            .resource_mut::<NextState<Screen>>()
            .set(Screen::Extras);
        app.update();
        assert_eq!(items(&mut app).first(), Some(&Item::Credits));
        press(&mut app, KeyCode::Enter);
        assert_eq!(screen(&app), Screen::Credits);
        assert!(items(&mut app).is_empty());
        press(&mut app, KeyCode::Escape);
        assert_eq!(screen(&app), Screen::Extras);
        // With no lines they end once four lines' height has climbed past the screen's top, 868
        // pixels at 50 a second.
        press(&mut app, KeyCode::Enter);
        assert_eq!(screen(&app), Screen::Credits);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(250),
        ));
        for _ in 0..66 {
            app.update();
        }
        assert_eq!(screen(&app), Screen::Credits);
        for _ in 0..6 {
            app.update();
        }
        assert_eq!(screen(&app), Screen::Extras);
    }

    #[test]
    fn the_extras_offer_each_extro_once_seen_after_its_campaigns_intro() {
        let movies = |extro, extro_underworld| Movies {
            show: true,
            extro,
            extro_underworld,
        };
        assert_eq!(
            rows(Screen::Extras, &movies(false, false)),
            [
                (Item::Credits, 0),
                (Item::Intro, 1),
                (Item::UnderworldIntro, 2),
                (Item::Back, 4)
            ]
        );
        assert_eq!(
            rows(Screen::Extras, &movies(true, false)),
            [
                (Item::Credits, 0),
                (Item::Intro, 1),
                (Item::Extro, 2),
                (Item::UnderworldIntro, 3),
                (Item::Back, 5)
            ]
        );
        assert_eq!(
            rows(Screen::Extras, &movies(true, true)),
            [
                (Item::Credits, 0),
                (Item::Intro, 1),
                (Item::Extro, 2),
                (Item::UnderworldIntro, 3),
                (Item::UnderworldExtro, 4),
                (Item::Back, 6)
            ]
        );
    }

    #[test]
    fn menu_items_sit_in_the_originals_256x30_rects_with_ui_names() {
        let mut app = menu_app();
        for (target, expected_names) in [
            (
                Screen::Main,
                vec![
                    "UI_LABEL_NEWGAME",
                    "UI_LABEL_NEWADDON",
                    "UI_LABEL_MULTIPLAYER",
                    "UI_LABEL_OPTIONS",
                    "UI_LABEL_LOADGAME",
                    "UI_LABEL_EXTRAS",
                    "UI_LABEL_QUIT",
                ],
            ),
            (
                Screen::Multiplayer,
                vec![
                    "UI_LABEL_MP_LAN",
                    "UI_LABEL_MP_INET_CLOSED",
                    "UI_LABEL_MP_INET_OPEN",
                    "UI_LABEL_MP_BACK",
                ],
            ),
            (
                Screen::Extras,
                vec![
                    "UI_LABEL_XTR_CREDITS",
                    "UI_LABEL_XTR_INTRO",
                    "UI_LABEL_XTR_INTRO_UW",
                    "UI_LABEL_XTR_BACK",
                ],
            ),
        ] {
            app.world_mut()
                .resource_mut::<NextState<Screen>>()
                .set(target);
            app.update();
            let mut found: Vec<(usize, &str, &Node)> = app
                .world_mut()
                .query::<(&Place, &UiName, &Node)>()
                .iter(app.world())
                .map(|(place, name, node)| (place.0, name.name, node))
                .collect();
            found.sort_unstable_by_key(|(place, ..)| *place);
            let names: Vec<&str> = found.iter().map(|(_, name, _)| *name).collect();
            assert_eq!(names, expected_names, "screen {target:?}");
            for (index, (_, _, node)) in found.iter().enumerate() {
                assert_eq!(node.left, Val::Px(384.0), "screen {target:?} item {index}");
                assert_eq!(node.width, Val::Px(256.0), "screen {target:?} item {index}");
                assert_eq!(node.height, Val::Px(30.0), "screen {target:?} item {index}");
            }
            let expected_rows = rows(target, &Movies::default());
            for ((_, _, node), (_, row)) in found.iter().zip(expected_rows) {
                let expected_top = 270.0 + 32.0 * f32::from(row);
                assert_eq!(
                    node.top,
                    Val::Px(expected_top),
                    "screen {target:?} row {row}"
                );
            }
        }
    }

    #[test]
    fn esc_on_load_screen_does_not_leave_while_saves_question_is_open() {
        let mut app = menu_app();
        app.world_mut()
            .resource_mut::<NextState<Screen>>()
            .set(Screen::Load);
        app.update();
        assert_eq!(screen(&app), Screen::Load);
        let question = app.world_mut().spawn(crate::saves_window::Question).id();
        app.update();
        press(&mut app, KeyCode::Escape);
        assert_eq!(screen(&app), Screen::Load);
        app.world_mut().entity_mut(question).despawn();
        app.update();
        press(&mut app, KeyCode::Escape);
        assert_eq!(screen(&app), Screen::Main);
    }

    #[test]
    fn esc_dismisses_the_main_menus_quit_dialog_without_exiting() {
        let mut app = menu_app();
        app.insert_resource(crate::bar::UiImages::default())
            .add_message::<AppExit>();
        assert_eq!(screen(&app), Screen::Main);
        assert_eq!(
            app.world_mut().query::<&Asking>().iter(app.world()).count(),
            0
        );
        press(&mut app, KeyCode::Escape);
        assert_eq!(
            app.world_mut().query::<&Asking>().iter(app.world()).count(),
            1
        );
        press(&mut app, KeyCode::Escape);
        assert_eq!(
            app.world_mut().query::<&Asking>().iter(app.world()).count(),
            0
        );
        assert_eq!(screen(&app), Screen::Main);
    }

    #[test]
    fn menu_items_stay_single_line_centred_without_shrinking() {
        let mut app = menu_app();
        for target in [Screen::Main, Screen::Multiplayer, Screen::Extras] {
            app.world_mut()
                .resource_mut::<NextState<Screen>>()
                .set(target);
            app.update();
            let labels: Vec<(Item, &TextLayout, &Node)> = app
                .world_mut()
                .query::<(&Gilded, &TextLayout, &Node)>()
                .iter(app.world())
                .map(|(gilded, layout, node)| (gilded.0, layout, node))
                .collect();
            assert!(!labels.is_empty(), "screen {target:?}");
            for (item, layout, node) in labels {
                assert_eq!(
                    layout.linebreak,
                    LineBreak::NoWrap,
                    "screen {target:?} item {item:?}"
                );
                assert_eq!(
                    layout.justify,
                    Justify::Center,
                    "screen {target:?} item {item:?}"
                );
                assert_eq!(node.flex_shrink, 0.0, "screen {target:?} item {item:?}");
            }
        }
    }
}
