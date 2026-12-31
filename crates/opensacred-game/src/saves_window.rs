//! The saves' window (`UI_WND_SAVEGAME`, `cUI_Savegame`; #1990, docs/re/menus.md, "The saves'
//! window"): the slots' saves over the whole of the original's screen, the quick save's section
//! above and the list below, three rows shown at a time, each its picture (`save_picture`), its
//! name, its file and its date, with Load, Save, Delete and Back.
//!
//! The main menu's Load Game shows it for loading ([`Mode::Load`], the menus' own window, Save
//! greyed and no empty row); Load asks before it loads, Delete before it erases, and Back and Esc
//! go back to the main menu. In a game the menu over it's Save Game and the key S show the game's
//! window for saving ([`Mode::Save`]), the game standing under it: the list ends with an empty
//! row, the selected row's name takes the keys, Save over a save asks before it overwrites and
//! into the empty row saves at once, into the first free slot, and a save, Back and Esc go on with
//! the game. Each window keeps its list's place between its openings, and each opening selects the
//! first row (`0x71D720`). The window plays no sound of its own, as the original's buttons are not
//! its children (seen).

use bevy::asset::RenderAssetUsages;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::picking::events::{PointerClick, PointerOut, PointerOver, PointerScroll};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::bar::{self, UiImages};
use crate::busy_dialog::{self, word};
use crate::choice::{self, Atlases};
use crate::fixed_step::LoadTracked as _;
use crate::game::FONT;
use crate::lines::Texts;
use crate::menu::Screen;
use crate::pause::Play;
use crate::saves::{self, Slot};

/// How the window shows: for loading from the menus (the original's mode 2), or for saving and
/// loading in a game (mode 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Load,
    Save,
}

/// The longest name the name's field takes (`+0x484`).
const NAME_LENGTH: usize = 40;
/// The caret's blink, its half (`0x3E99999A`), and the editable name's field's left end, an
/// emblem (`+0x4594`'s set).
const CARET: f32 = 0.3;
const EDITABLE: u32 = 331;

/// The background as the converter assembles it from its tiles, `UW_option_01.tga` to
/// `UW_option_12.tga` four to a row (`opensacred-convert ui`, #2634).
const BACKGROUND: &str = "ui/screens/saves.ktx2";
/// The dark fills behind the two boxes (`0x9F000000`).
const FILLS: [Rect; 2] = [
    Rect::from_corners(Vec2::new(44.0, 44.0), Vec2::new(724.0, 180.0)),
    Rect::from_corners(Vec2::new(44.0, 300.0), Vec2::new(724.0, 692.0)),
];
const FILL: Color = Color::linear_rgba(0.0, 0.0, 0.0, 159.0 / 255.0);
/// The boxes that the frames stand about: the quick save's and the list's.
const BOXES: [Rect; 2] = [
    Rect::from_corners(Vec2::new(64.0, 64.0), Vec2::new(704.0, 160.0)),
    Rect::from_corners(Vec2::new(64.0, 320.0), Vec2::new(704.0, 672.0)),
];
/// The separators between the list's rows: their left end, middle and right end, their rows.
const SEPARATOR: [u32; 3] = [296, 294, 297];
const SEPARATORS: [f32; 2] = [419.0, 555.0];
/// The labels' bars (left, middle, right) and their places, the labels' texts over them in the
/// font 7, white.
const LABEL_BAR: [u32; 3] = [342, 343, 344];
const LABELS: [(f32, (&str, &str)); 2] = [
    (32.0, ("UI_SAVE_QUICKSAVE", "Quicksave")),
    (288.0, ("UI_SAVE_SAVEGAMES", "Savegames")),
];
const LABEL_WIDTH: f32 = 137.0;
const LABEL_SIZE: f32 = 13.0;
/// The groups: the quick save's (0) and the list's three rows, each its rectangle, which a click
/// selects, and its picture's corner (`+0x72C`, `+0x6FC`).
const GROUPS: [(Rect, Vec2); 4] = [
    (
        Rect::from_corners(Vec2::new(48.0, 48.0), Vec2::new(720.0, 176.0)),
        Vec2::new(72.0, 64.0),
    ),
    (
        Rect::from_corners(Vec2::new(48.0, 304.0), Vec2::new(720.0, 416.0)),
        Vec2::new(72.0, 312.0),
    ),
    (
        Rect::from_corners(Vec2::new(48.0, 439.0), Vec2::new(720.0, 551.0)),
        Vec2::new(72.0, 447.0),
    ),
    (
        Rect::from_corners(Vec2::new(48.0, 575.0), Vec2::new(720.0, 687.0)),
        Vec2::new(72.0, 583.0),
    ),
];
/// A group's three fields, from its picture's top: the name, the file's name and the date, each
/// 384 × 26 from x 264, its pieces' images (the read-only set's) and its text's inset.
const FIELD_X: f32 = 264.0;
const FIELD_SIZE: Vec2 = Vec2::new(384.0, 26.0);
const FIELD_STEP: f32 = 34.0;
const FIELD: [u32; 3] = [332, 333, 334];
const FIELD_INSET: Vec2 = Vec2::new(4.0, 1.0);
/// The font 1's size, of the fields' and the buttons' words.
const WORDS: f32 = 20.0;
/// The words' colours: white, the selected group's and a lit button's `0xFFFFFF80`, a button not
/// enabled `0xFF7F7F7F`, in the frame's sRGB values (`hud`), as the window's other colours.
const WHITE: Color = Color::WHITE;
const SELECTED: Color = Color::linear_rgb(1.0, 1.0, 128.0 / 255.0);
const DISABLED: Color = Color::linear_rgb(127.0 / 255.0, 127.0 / 255.0, 127.0 / 255.0);
/// An empty row's picture (`0x5555`: a grey of 85 at alpha 85).
const EMPTY_PICTURE: Color =
    Color::linear_rgba(85.0 / 255.0, 85.0 / 255.0, 85.0 / 255.0, 85.0 / 255.0);
/// The quick save's plate where there is none (`ui_sl_quicksave1`'s halves and `ui_sl_quicksave2`).
const PLATE: [(u32, f32); 3] = [(1511, 48.0), (1512, 304.0), (1513, 560.0)];
/// The selection's corners: top left, top right, bottom left, bottom right (`0x71DCE0`).
const CORNERS: [u32; 4] = [278, 276, 279, 277];
/// The scroll bar (`0x752670`): the up arrow, its track, the down arrow and the thumb, and where
/// the thumb runs (**seen**: from the row 357 at the top to above the down arrow).
const UP: (u32, Vec2) = (287, Vec2::new(720.0, 336.0));
const DOWN: (u32, Vec2) = (289, Vec2::new(720.0, 635.0));
const TRACK: u32 = 288;
const THUMB: u32 = 286;
const THUMB_RUN: (f32, f32) = (357.0, 613.0);
/// Page step of `cUI_Scrollbar` on Page Up / Page Down (`0x752A60`).
const SCROLL_PAGE: isize = 5;
/// The buttons, at x 820, 92 × 32, their pieces (the middle stretched over the rectangle, the
/// ends outside it, each as high as the rectangle, the images' 37 rows squeezed into its 32: seen
/// on the original's frame at 1,024 × 768, its ends' gems 18 rows high about the row 302 of the
/// button at 288, #2427) and their words' rectangle, raised 4 rows (`0x72B4B0(0, −4)`, at
/// `0x71F751`; [`word_node`]).
const BUTTON_X: f32 = 820.0;
const BUTTON_SIZE: Vec2 = Vec2::new(92.0, 32.0);
const BUTTON: [u32; 3] = [280, 281, 282];
const BUTTON_RISE: f32 = 4.0;

/// A button of the window.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum Button {
    Load,
    Save,
    Erase,
    Back,
}

impl Button {
    const ALL: [Self; 4] = [Self::Load, Self::Save, Self::Erase, Self::Back];

    fn row(self) -> f32 {
        match self {
            Self::Load => 288.0,
            Self::Save => 352.0,
            Self::Erase => 416.0,
            Self::Back => 672.0,
        }
    }

    fn text(self) -> (&'static str, &'static str) {
        match self {
            Self::Load => ("UI_SAVE_LOAD", "Load"),
            Self::Save => ("UI_SAVE_SAVE", "Save"),
            Self::Erase => ("UI_SAVE_ERASE", "Delete"),
            Self::Back => ("UI_NET_BACK", "Back"),
        }
    }
}

/// The window's state: its mode, the slots' saves, the list's place (the scroll bar's, which may
/// run past the last place the view shows) and the selected group, 0 the quick save's.
#[derive(Resource)]
pub struct Listing {
    mode: Mode,
    quick: Option<Slot>,
    saves: Vec<Slot>,
    place: usize,
    selected: usize,
    /// The user's short date's pattern, read as the window opens.
    pattern: String,
    /// The selected row's name as typed into its field, none until a key types: the field shows
    /// the row's name or the placeholder until then, and the typing goes after it.
    typed: Option<String>,
}

#[cfg(test)]
impl Listing {
    /// An empty saves listing resource for modal-gating tests.
    pub(crate) fn for_test() -> Self {
        Self {
            mode: Mode::Save,
            quick: None,
            saves: Vec::new(),
            place: 0,
            selected: 0,
            pattern: String::new(),
            typed: None,
        }
    }
}

/// The button under the cursor, whose word is lit: apart from the [`Listing`], whose change makes
/// the rows anew (#2668).
#[derive(Resource, Default)]
struct Lit(Option<Button>);

/// The caret after the selected row's name in a game, of its row's colour while it shows: it
/// blinks by its colour alone, the rows standing (#2668: made anew at each blink, the window
/// blinked with it).
#[derive(Component)]
struct Caret(Color);

/// The selected row's name's text in a game, which a key typed changes in place.
#[derive(Component)]
struct NameField;

/// What the rows show but the typed name: a listing changed with this the same changes only the
/// name's field, in place, the rows standing (#2668: made anew, the interface's layers drew their
/// pieces apart for a frame).
#[derive(PartialEq)]
struct Shown {
    rows: Entity,
    mode: Mode,
    first: usize,
    place: usize,
    selected: usize,
    /// The quick save's and the slots' saves: each one's file, name and time.
    saves: Vec<Option<(String, String, u64)>>,
}

impl Shown {
    fn of(rows: Entity, listing: &Listing) -> Self {
        let save = |slot: &Slot| {
            (
                slot.stem.clone(),
                slot.header.name.clone(),
                slot.header.saved,
            )
        };
        Self {
            rows,
            mode: listing.mode,
            first: listing.first(),
            place: listing.place,
            selected: listing.selected,
            saves: std::iter::once(listing.quick.as_ref().map(save))
                .chain(listing.saves.iter().map(|slot| Some(save(slot))))
                .collect(),
        }
    }
}

/// Whether the caret shows at `time`: a half each [`CARET`] of the real time.
fn caret_shows(time: &Time<Real>) -> bool {
    (time.elapsed_secs() / CARET).floor().rem_euclid(2.0) < 1.0
}

impl Listing {
    /// A listing of no saves, for the tests of what the window hides.
    #[cfg(test)]
    pub(crate) fn empty() -> Self {
        Self {
            mode: Mode::Load,
            quick: None,
            saves: Vec::new(),
            place: 0,
            selected: 0,
            pattern: String::new(),
            typed: None,
        }
    }

    /// The first of the list's saves shown: the place, held at most at the last three for loading
    /// and the last two in a game, whose list ends with an empty row (`0x71C2B0`).
    fn first(&self) -> usize {
        let rows = match self.mode {
            Mode::Load => 3,
            Mode::Save => 2,
        };
        self.place.min(self.saves.len().saturating_sub(rows))
    }

    /// The selected row's name's field as it shows: what was typed, else its save's name, else
    /// the placeholder `empty`.
    fn name_field(&self, empty: &str) -> String {
        self.typed.clone().unwrap_or_else(|| {
            self.save_of(self.selected)
                .map_or_else(|| empty.to_owned(), |save| save.header.name.clone())
        })
    }

    /// A character typed into the selected row's name in a game, after what its field shows, up
    /// to [`NAME_LENGTH`] (`0x737AC0`).
    fn type_in(&mut self, typed: &str, empty: &str) {
        if self.mode != Mode::Save || self.selected == 0 {
            return;
        }
        let mut name = self.name_field(empty);
        for c in typed.chars().filter(|&c| u32::from(c) >= 0x20) {
            if name.chars().count() < NAME_LENGTH {
                name.push(c);
            }
        }
        self.typed = Some(name);
    }

    /// Backspace in the selected row's name: its last character gone.
    fn rub_out(&mut self, empty: &str) {
        if self.mode != Mode::Save || self.selected == 0 {
            return;
        }
        let mut name = self.name_field(empty);
        name.pop();
        self.typed = Some(name);
    }

    /// The selection moved to `group`, its field showing its row's name again.
    fn select(&mut self, group: usize) {
        if group != self.selected {
            self.typed = None;
        }
        self.selected = group;
    }

    /// The save of the group `group`, 0 the quick save's.
    fn save_of(&self, group: usize) -> Option<&Slot> {
        match group {
            0 => self.quick.as_ref(),
            row => self.saves.get(self.first() + row - 1),
        }
    }

    /// Whether `button` may be used: Load and Delete where the selected group holds a save, Save
    /// in a game for the list's rows, Back always (`0x71C360`).
    fn enabled(&self, button: Button) -> bool {
        match button {
            Button::Load | Button::Erase => self.save_of(self.selected).is_some(),
            Button::Save => self.mode == Mode::Save && self.selected != 0,
            Button::Back => true,
        }
    }

    /// One row up or down the list, the scroll bar's place within the list's length; the field
    /// shows its row again (`0x71D8A0`).
    fn scroll(&mut self, down: bool) {
        self.page(if down { 1 } else { -1 });
    }

    /// Moves the scroll bar's place by `delta` rows (`0x752A60`), clamped within the list's
    /// length, resetting the field to its row's own name.
    fn page(&mut self, delta: isize) {
        let last = self.saves.len().saturating_sub(1);
        let next = self.place.saturating_add_signed(delta).min(last);
        if next != self.place {
            self.place = next;
        }
        self.typed = None;
    }

    /// Moves the scroll bar's place directly to `place` (`0x752A60`), clamped within the list's
    /// length.
    fn scroll_to(&mut self, place: usize) {
        let last = self.saves.len().saturating_sub(1);
        let next = place.min(last);
        if next != self.place {
            self.place = next;
            self.typed = None;
        }
    }
}

/// The list position for vertical pointer coordinate `y` along the saves scrollbar track
/// (`cUI_Scrollbar`, `0x752A60`, `0x7530C0`, `0x753430`).
fn thumb_place(y: f32, count: usize) -> usize {
    if count <= 1 {
        return 0;
    }
    let run = (THUMB_RUN.1 - THUMB_RUN.0).max(1.0);
    let share = ((y - THUMB_RUN.0) / run).clamp(0.0, 0.9999);
    let count_f = f32::from(u16::try_from(count).unwrap_or(u16::MAX));
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped share in [0, 1) times save count fits in usize"
    )]
    let index = (share * count_f).floor().max(0.0) as usize;
    index.min(count - 1)
}

/// The interactive vertical track rectangle between the saves scrollbar's up and down arrows.
fn track_rect(ui: &UiImages) -> Rect {
    let up_size = ui.size(UP.0);
    let width = up_size
        .x
        .max(ui.size(TRACK).x)
        .max(ui.size(THUMB).x)
        .max(16.0);
    let top = UP.1.y + up_size.y;
    Rect::from_corners(Vec2::new(UP.1.x, top), Vec2::new(UP.1.x + width, DOWN.1.y))
}

/// The places that the windows keep between their openings: the menus' and the game's (#1990).
#[derive(Resource, Default)]
struct Kept {
    menu: usize,
    game: usize,
}

/// Asks for the game's window: the menu over a game's Save Game, or the key S (#1990).
#[derive(Resource, Default)]
pub struct Asked(pub bool);

/// The background's picture, found among the converted assets.
#[derive(Resource, Default)]
pub struct Images {
    background: crate::menu::Background,
}

impl Images {
    /// Finds the background's picture.
    pub fn find(assets: &std::path::Path) -> Self {
        Self {
            background: crate::menu::Background::find(assets, BACKGROUND),
        }
    }
}

/// The window's root, its part that its listing redraws, and a question it asks.
#[derive(Component)]
struct Root;
#[derive(Component)]
struct Rows;
#[derive(Component)]
pub(crate) struct Question;

/// A question's answer and what it answers.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum Answer {
    Load(bool),
    Erase(bool),
    Save(bool),
}

/// Opens the window for loading, as the main menu's Load Game does.
fn open(world: &mut World) {
    open_in(world, Mode::Load);
}

/// Opens the game's window for saving as the game pauses where the key S asked for it
/// ([`s_key`]), the game paused under it; the menu over a game opens it by itself, in its own
/// place ([`open_saving`]).
fn open_game(world: &mut World) {
    // Asked until the pause ends, so that the menu over the game, shown on the same entry, sees
    // it whichever runs first.
    if !world.resource::<Asked>().0 || world.contains_resource::<Listing>() {
        return;
    }
    open_in(world, Mode::Save);
}

/// Opens the window in `mode`: its list read, its place kept, its first row selected.
fn open_in(world: &mut World, mode: Mode) {
    let (quick, saves) = saves::saves_directory(world)
        .map(|dir| saves::slots(&dir))
        .unwrap_or_default();
    let place = world.get_resource::<Kept>().map_or(0, |kept| match mode {
        Mode::Load => kept.menu,
        Mode::Save => kept.game,
    });
    let place = place.min(saves.len().saturating_sub(1));
    world.insert_resource(Listing {
        mode,
        quick,
        saves,
        place,
        selected: 1,
        pattern: short_date_pattern(),
        typed: None,
    });
    world.insert_resource(Lit(None));
    world.run_system_cached(spawn).ok();
}

/// The window's still parts: the background, the fills, the frames, the separators, the labels,
/// the scroll bar's arrows and the buttons; the rows apart ([`redraw`]).
fn spawn(
    mut commands: Commands,
    (images, ui): (Res<Images>, Res<UiImages>),
    (assets, texts, listing): (Res<AssetServer>, Option<Res<Texts>>, Res<Listing>),
) {
    let atlases = Atlases::load(&ui, &assets);
    let font: Handle<Font> = assets.load_tracked(FONT);
    let texts = texts.as_deref();
    let mut root = commands.spawn((
        Root,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::BLACK),
        GlobalZIndex(15),
        Pickable::default(),
    ));
    match listing.mode {
        Mode::Load => root.insert(DespawnOnExit(Screen::Load)),
        // Over the paused game, in the place of the menu over it, which a save goes on from.
        Mode::Save => root.insert(DespawnOnExit(Play::Paused)),
    };
    root.observe(wheel).with_children(|root| {
        root.spawn((busy_dialog::screen(), Pickable::IGNORE))
            .with_children(|screen| {
                images.background.spawn(screen, &assets, Pickable::IGNORE);
                for fill in FILLS {
                    screen.spawn((choice::place(fill), BackgroundColor(FILL), Pickable::IGNORE));
                }
                for framed in BOXES {
                    choice::frame_about(screen, &atlases, framed);
                }
                for y in SEPARATORS {
                    bar_of(screen, (&ui, &assets), SEPARATOR, Vec2::new(44.0, y), 680.0);
                }
                for (y, text) in LABELS {
                    bar_of(
                        screen,
                        (&ui, &assets),
                        LABEL_BAR,
                        Vec2::new(64.0, y),
                        LABEL_WIDTH,
                    );
                    screen.spawn((
                        Node {
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..choice::place(Rect::new(64.0, y, 64.0 + LABEL_WIDTH, y + 16.0))
                        },
                        Pickable::IGNORE,
                        children![(
                            Text::new(word(texts, text)),
                            lettering(&font, LABEL_SIZE),
                            TextColor(WHITE),
                            Pickable::IGNORE,
                        )],
                    ));
                }
                // The scroll bar's track between its arrows, and the arrows (`0x752A60`).
                let up_size = ui.size(UP.0);
                screen.spawn((
                    stretched(
                        (&ui, &assets),
                        TRACK,
                        Vec2::new(UP.1.x, UP.1.y + up_size.y),
                        Vec2::new(ui.size(TRACK).x, DOWN.1.y - UP.1.y - up_size.y),
                    ),
                    Pickable::IGNORE,
                ));
                for (index, at, down) in [(UP.0, UP.1, false), (DOWN.0, DOWN.1, true)] {
                    screen
                        .spawn((
                            bar::piece(&ui, &assets, index, at, Vec2::ZERO),
                            Pickable::default(),
                        ))
                        .observe(
                            move |click: On<PointerClick>, mut listing: ResMut<Listing>| {
                                if click.button == PointerButton::Primary {
                                    listing.scroll(down);
                                }
                            },
                        );
                }
                for button in Button::ALL {
                    let at = Vec2::new(BUTTON_X, button.row());
                    let [left, middle, right] = BUTTON;
                    let end = |index: u32| Vec2::new(ui.size(index).x, BUTTON_SIZE.y);
                    screen.spawn((
                        stretched(
                            (&ui, &assets),
                            left,
                            at - Vec2::new(ui.size(left).x, 0.0),
                            end(left),
                        ),
                        Pickable::IGNORE,
                    ));
                    screen.spawn((
                        stretched((&ui, &assets), middle, at, BUTTON_SIZE),
                        Pickable::IGNORE,
                    ));
                    screen.spawn((
                        stretched(
                            (&ui, &assets),
                            right,
                            at + Vec2::new(BUTTON_SIZE.x, 0.0),
                            end(right),
                        ),
                        Pickable::IGNORE,
                    ));
                    screen
                        .spawn((
                            button,
                            word_node(Rect::from_corners(at, at + BUTTON_SIZE), BUTTON_RISE),
                            Pickable::default(),
                            children![(
                                Text::new(word(texts, button.text())),
                                lettering(&font, WORDS),
                                TextColor(WHITE),
                                Pickable::IGNORE,
                            )],
                        ))
                        .observe(move |_: On<PointerOver>, mut lit: ResMut<Lit>| {
                            lit.0 = Some(button);
                        })
                        .observe(move |_: On<PointerOut>, mut lit: ResMut<Lit>| {
                            if lit.0 == Some(button) {
                                lit.0 = None;
                            }
                        })
                        .observe(move |click: On<PointerClick>, mut commands: Commands| {
                            if click.button == PointerButton::Primary {
                                commands.run_system_cached_with(pressed, button);
                            }
                        });
                }
                screen.spawn((
                    Rows,
                    Node {
                        position_type: PositionType::Absolute,
                        ..choice::place(Rect::new(0.0, 0.0, bar::SCREEN.x, bar::SCREEN.y))
                    },
                    Pickable::IGNORE,
                ));
            });
    });
}

/// A bar of three pieces from `at`, `width` wide: its left end, its middle repeated at its width
/// and its right end at the bar's end, each at its natural size.
pub(crate) fn bar_of(
    parent: &mut ChildSpawnerCommands,
    (ui, assets): (&UiImages, &AssetServer),
    [left, middle, right]: [u32; 3],
    at: Vec2,
    width: f32,
) {
    let end = at.x + width - ui.size(right).x;
    parent.spawn((
        bar::piece(ui, assets, left, at, Vec2::ZERO),
        Pickable::IGNORE,
    ));
    let step = ui.size(middle).x.max(1.0);
    let mut x = at.x + ui.size(left).x;
    while x < end {
        parent.spawn((
            bar::piece(ui, assets, middle, Vec2::new(x, at.y), Vec2::ZERO),
            Pickable::IGNORE,
        ));
        x += step;
    }
    parent.spawn((
        bar::piece(ui, assets, right, Vec2::new(end, at.y), Vec2::ZERO),
        Pickable::IGNORE,
    ));
}

/// The image `index` stretched over `size` at `at`.
pub(crate) fn stretched(
    (ui, assets): (&UiImages, &AssetServer),
    index: u32,
    at: Vec2,
    size: Vec2,
) -> (ImageNode, Node) {
    let (mut image, _) = bar::piece(ui, assets, index, at, Vec2::ZERO);
    image.image_mode = NodeImageMode::Stretch;
    (image, bar::placed(at, size))
}

/// The font 1's height (`tmHeight`, `0x651780`), half of which a button's word's rectangle stands
/// above the button's middle.
const WORDS_HEIGHT: f32 = 20.0;

/// The node of a text button over its unshifted clickable rectangle `rect`, raising only its word
/// by `rise` (`cUI_Button2::input` `0x72B560` / `0x732420`, `cUI_Button2::draw` `0x72B700`;
/// docs/re/menus.md, "The buttons' words (`cUI_Button2`)"; docs/decisions/interface.md, "Texts
/// placed by Bevy's layout", "Text buttons light over their own rectangle"): the clickable and
/// hover area stays on `rect`, while the label sits `⌊h/2⌋ − 10 − rise` rows under `rect`'s top.
pub(crate) fn word_node(rect: Rect, rise: f32) -> Node {
    let top = ((rect.height() / 2.0).floor() - (WORDS_HEIGHT / 2.0).floor() - rise).max(0.0);
    Node {
        justify_content: JustifyContent::Center,
        align_items: AlignItems::FlexStart,
        padding: UiRect::top(Val::Px(top)),
        ..choice::place(rect)
    }
}

pub(crate) fn lettering(font: &Handle<Font>, size: f32) -> TextFont {
    TextFont {
        font: font.clone().into(),
        font_size: bevy::text::FontSize::Px(size),
        ..default()
    }
}

/// The buttons' words' colours as the listing or the button under the cursor changes: greyed
/// where the button does nothing, lit under the cursor.
fn colour_words(
    (listing, lit): (Option<Res<Listing>>, Option<Res<Lit>>),
    buttons: Query<(&Button, &Children)>,
    mut words: Query<&mut TextColor>,
) {
    let (Some(listing), Some(lit)) = (listing, lit) else {
        return;
    };
    if !listing.is_changed() && !lit.is_changed() {
        return;
    }
    for (button, children) in &buttons {
        let colour = if !listing.enabled(*button) {
            DISABLED
        } else if lit.0 == Some(*button) {
            SELECTED
        } else {
            WHITE
        };
        for &child in children {
            if let Ok(mut word) = words.get_mut(child)
                && word.0 != colour
            {
                word.0 = colour;
            }
        }
    }
}

/// The selected row's name's text in a game.
type Names<'w, 's> = Query<'w, 's, &'static mut Text, With<NameField>>;

/// Draws the rows anew as the listing changes: the quick save's group or its plate, the three
/// rows from the first shown, the selection's corners and the scroll bar's thumb.
fn redraw(
    mut commands: Commands,
    (listing, time): (Option<Res<Listing>>, Res<Time<Real>>),
    (rows, mut names): (Query<Entity, With<Rows>>, Names),
    (ui, assets, texts): (Res<UiImages>, Res<AssetServer>, Option<Res<Texts>>),
    (mut pictures, windows): (ResMut<Assets<Image>>, Query<&Window>),
    mut last: Local<Option<Shown>>,
) {
    let Some(listing) = listing.filter(|listing| listing.is_changed()) else {
        return;
    };
    let Ok(rows) = rows.single() else {
        return;
    };
    let texts = texts.as_deref();
    let empty = word(texts, ("UI_SAVE_EMPTY", "<empty>"));
    let shown = Shown::of(rows, &listing);
    if last.as_ref() == Some(&shown) {
        // A key typed: the name's field alone.
        for mut name in &mut names {
            let typed = listing.name_field(&empty);
            if name.0 != typed {
                name.0 = typed;
            }
        }
        return;
    }
    *last = Some(shown);
    let font: Handle<Font> = assets.load_tracked(FONT);
    let place = windows.single().map_or((0, 0), shown_place);
    commands
        .entity(rows)
        .despawn_children()
        .with_children(|rows| {
            for (group, &(rect, picture_at)) in GROUPS.iter().enumerate() {
                let save = listing.save_of(group);
                if group == 0 && save.is_none() {
                    for (index, x) in PLATE {
                        rows.spawn((
                            bar::piece(&ui, &assets, index, Vec2::new(x, rect.min.y), Vec2::ZERO),
                            Pickable::IGNORE,
                        ));
                    }
                } else {
                    // Non-PNG bytes fail decoding and show nothing
                    // (docs/decisions/interface.md, "Save's picture finer than the original's").
                    let picture = save.and_then(|slot| {
                        slot.picture.as_ref().map(|picture| {
                            picture.shown(place).inspect_err(|e| {
                                debug!("saves window: {}'s picture: {e:#}", slot.stem);
                            })
                        })
                    });
                    match picture {
                        Some(Ok(((width, height), rgba))) => {
                            let image = pictures.add(Image::new(
                                Extent3d {
                                    width,
                                    height,
                                    depth_or_array_layers: 1,
                                },
                                TextureDimension::D2,
                                rgba,
                                TextureFormat::Rgba8Unorm,
                                RenderAssetUsages::RENDER_WORLD,
                            ));
                            rows.spawn((
                                ImageNode::new(image),
                                bar::placed(picture_at, PICTURE),
                                Pickable::IGNORE,
                            ));
                        }
                        None if save.is_none() => {
                            rows.spawn((
                                bar::placed(picture_at, PICTURE),
                                BackgroundColor(EMPTY_PICTURE),
                                Pickable::IGNORE,
                            ));
                        }
                        Some(Err(_)) | None => {}
                    }
                    let colour = if listing.selected == group {
                        SELECTED
                    } else {
                        WHITE
                    };
                    let mut lines = match save {
                        Some(save) => [
                            save.header.name.clone(),
                            format!("{}.sav", save.stem),
                            date_line(texts, save.header.saved, &listing.pattern),
                        ],
                        None => [empty.clone(), empty.clone(), empty.clone()],
                    };
                    // In a game the list's rows' names take the keys, the selected one's showing
                    // what was typed and its caret (`0x7382F0`).
                    let editable = listing.mode == Mode::Save && group != 0;
                    let typing = editable && listing.selected == group;
                    if typing {
                        lines[0] = listing.name_field(&empty);
                    }
                    for (k, line) in lines.into_iter().enumerate() {
                        let y = picture_at.y + FIELD_STEP * f32::from(u8::try_from(k).unwrap_or(0));
                        let left = if editable && k == 0 {
                            EDITABLE
                        } else {
                            FIELD[0]
                        };
                        field(rows, (&ui, &assets), Vec2::new(FIELD_X, y), left);
                        let mut text = rows.spawn((
                            Text::new(line),
                            lettering(&font, WORDS),
                            TextColor(colour),
                            TextLayout::no_wrap(),
                            Node {
                                overflow: Overflow::clip(),
                                ..bar::placed(
                                    Vec2::new(FIELD_X, y) + FIELD_INSET,
                                    FIELD_SIZE - FIELD_INSET,
                                )
                            },
                            Pickable::IGNORE,
                        ));
                        if typing && k == 0 {
                            let shows = caret_shows(&time);
                            text.insert(NameField).with_child((
                                TextSpan::new("_"),
                                lettering(&font, WORDS),
                                TextColor(if shows { colour } else { Color::NONE }),
                                Caret(colour),
                            ));
                        }
                    }
                }
                // The group's rectangle, which a click selects, a double press on a save loads.
                rows.spawn((choice::place(rect), Pickable::default()))
                    .observe(
                        move |click: On<PointerClick>,
                              mut listing: ResMut<Listing>,
                              mut commands: Commands| {
                            if click.button != PointerButton::Primary {
                                return;
                            }
                            listing.select(group);
                            if click.count >= 2 && listing.enabled(Button::Load) {
                                commands.run_system_cached_with(pressed, Button::Load);
                            }
                        },
                    );
            }
            let (rect, _) = GROUPS[listing.selected.min(GROUPS.len() - 1)];
            for (k, index) in CORNERS.into_iter().enumerate() {
                let size = ui.size(index);
                let x = if k % 2 == 0 {
                    rect.min.x
                } else {
                    rect.max.x - size.x
                };
                let y = if k < 2 {
                    rect.min.y
                } else {
                    rect.max.y - size.y
                };
                rows.spawn((
                    bar::piece(&ui, &assets, index, Vec2::new(x, y), Vec2::ZERO),
                    Pickable::IGNORE,
                ));
            }
            let last = listing.saves.len().saturating_sub(1).max(1);
            let share = f32::from(u16::try_from(listing.place.min(last)).unwrap_or(0))
                / f32::from(u16::try_from(last).unwrap_or(1));
            let thumb_x = UP.1.x + (ui.size(UP.0).x - ui.size(THUMB).x) / 2.0;
            let thumb_y = THUMB_RUN.0 + (THUMB_RUN.1 - THUMB_RUN.0) * share;
            rows.spawn((
                bar::piece(&ui, &assets, THUMB, Vec2::new(thumb_x, thumb_y), Vec2::ZERO),
                Pickable::IGNORE,
            ));
        });
}

/// The picture's size on the original's screen.
const PICTURE: Vec2 = Vec2::new(128.0, 96.0);
/// The picture's size and the original's screen's height in whole pixels, by which a window's
/// pixels scale it.
const PICTURE_PIXELS: (u32, u32) = (128, 96);
const SCREEN_HEIGHT: u32 = 768;

/// The pixels of the window `window` over which a row's picture shows: [`PICTURE`] scaled as the
/// interface scales with the window's height (`hud::scale`; docs/decisions/interface.md, "Save's
/// picture finer than the original's").
fn shown_place(window: &Window) -> (u32, u32) {
    let height = window.physical_height();
    let scaled = |side: u32| (side * height + SCREEN_HEIGHT / 2) / SCREEN_HEIGHT;
    (scaled(PICTURE_PIXELS.0), scaled(PICTURE_PIXELS.1))
}

/// A field's frame at `at`: its left end right against it, its middle stretched over it and its
/// right end at its end, as wide as the middle (the original's quirk, `0x7382F0`).
fn field(
    parent: &mut ChildSpawnerCommands,
    (ui, assets): (&UiImages, &AssetServer),
    at: Vec2,
    left: u32,
) {
    let [_, middle, right] = FIELD;
    parent.spawn((
        bar::piece(
            ui,
            assets,
            left,
            at - Vec2::new(ui.size(left).x, 0.0),
            Vec2::ZERO,
        ),
        Pickable::IGNORE,
    ));
    parent.spawn((
        stretched((ui, assets), middle, at, FIELD_SIZE),
        Pickable::IGNORE,
    ));
    parent.spawn((
        stretched(
            (ui, assets),
            right,
            at + Vec2::new(FIELD_SIZE.x, 0.0),
            Vec2::new(ui.size(middle).x, FIELD_SIZE.y),
        ),
        Pickable::IGNORE,
    ));
}

/// A save's date line (`0x71E600`): `UI_DATE_DATE`, the date, ` - `, `UI_DATE_TIME` and the time
/// of the computer's clock as it saved, in its time zone, the date in the user's short form
/// (`GetDateFormatA` of `LOCALE_USER_DEFAULT` and `DATE_SHORTDATE`), the time `hh:mm`.
fn date_line(texts: Option<&Texts>, saved: u64, pattern: &str) -> String {
    let date = word(texts, ("UI_DATE_DATE", "Date"));
    let time = word(texts, ("UI_DATE_TIME", "Time"));
    let when = i64::try_from(saved)
        .ok()
        .and_then(|seconds| jiff::Timestamp::from_second(seconds).ok())
        .map(|stamp| stamp.to_zoned_datetime(jiff::tz::TimeZone::system()));
    match when {
        Some(when) => format!(
            "{date} {} - {time} {:02}:{:02}",
            short_date(pattern, i32::from(when.year()), when.month(), when.day()),
            when.hour(),
            when.minute()
        ),
        None => format!("{date} - {time}"),
    }
}

/// The user's short date's pattern (`sShortDate` of `HKCU\Control Panel\International`, which
/// `GetDateFormatA` takes for `DATE_SHORTDATE`), the US one where there is none.
fn short_date_pattern() -> String {
    #[cfg(windows)]
    {
        if let Some(pattern) = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
            .open_subkey(r"Control Panel\International")
            .ok()
            .and_then(|key| key.get_value::<String, _>("sShortDate").ok())
            .filter(|pattern| !pattern.trim().is_empty())
        {
            return pattern;
        }
    }
    "M/d/yyyy".to_owned()
}

/// The date of `year`, `month` and `day` in the Windows pattern `pattern`: `d` and `dd` the day,
/// `M` and `MM` the month, `yy` and `yyyy` the year, text between single quotes as it is, every
/// other character as it is.
fn short_date(pattern: &str, year: i32, month: i8, day: i8) -> String {
    let mut out = String::new();
    let mut chars = pattern.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\'' {
            for c in chars.by_ref() {
                if c == '\'' {
                    break;
                }
                out.push(c);
            }
            continue;
        }
        let mut run = 1;
        while chars.peek() == Some(&c) {
            chars.next();
            run += 1;
        }
        match (c, run) {
            ('d', 1) => out.push_str(&day.to_string()),
            ('d', 2) => out.push_str(&format!("{day:02}")),
            ('M', 1) => out.push_str(&month.to_string()),
            ('M', 2) => out.push_str(&format!("{month:02}")),
            ('y', 1 | 2) => out.push_str(&format!("{:02}", year.rem_euclid(100))),
            ('y', _) => out.push_str(&year.to_string()),
            (c, run) => out.extend(std::iter::repeat_n(c, run)),
        }
    }
    out
}

/// The list one row up or down by the wheel over the window, a row an event whatever its delta.
fn wheel(_: On<PointerScroll>, scroll: Res<AccumulatedMouseScroll>, mut listing: ResMut<Listing>) {
    if scroll.delta.y != 0.0 {
        listing.scroll(scroll.delta.y < 0.0);
    }
}

/// A button pressed, or its key (`0x71CC90`): Load asks first, Delete asks first, Save over a
/// save asks first and into the empty row saves at once, Back goes back to the main menu or on
/// with the game.
fn pressed(
    In(button): In<Button>,
    mut commands: Commands,
    listing: Res<Listing>,
    (ui, assets, texts): (Res<UiImages>, Res<AssetServer>, Option<Res<Texts>>),
    questions: Query<(), With<Question>>,
    (mut screen, play): (ResMut<NextState<Screen>>, Option<ResMut<NextState<Play>>>),
) {
    if !listing.enabled(button) || !questions.is_empty() {
        return;
    }
    // A save that does not read is not loaded (#3171, #4095).
    if button == Button::Load
        && listing
            .save_of(listing.selected)
            .is_some_and(|save| save.stale)
    {
        commands.run_system_cached(unreadable);
        return;
    }
    let (line, yes, no) = match button {
        Button::Load => (
            // docs/decisions/saves.md, "A save of any version loaded".
            if listing
                .save_of(listing.selected)
                .is_some_and(|save| saves::is_newer_layout(save.header.version))
            {
                ("", "A newer version wrote this saved game. Load anyway?")
            } else {
                ("UI_BUSY_LOAD_SURE", "Load the game?")
            },
            Answer::Load(true),
            Answer::Load(false),
        ),
        Button::Erase => (
            ("UI_BUSY_SAVE_ERASE", "Delete the game?"),
            Answer::Erase(true),
            Answer::Erase(false),
        ),
        Button::Save if listing.save_of(listing.selected).is_some() => (
            ("UI_BUSY_SAVE_OVERWRITE", "Overwrite the game?"),
            Answer::Save(true),
            Answer::Save(false),
        ),
        Button::Save => {
            commands.queue(save_selected);
            return;
        }
        Button::Back => {
            match (listing.mode, play) {
                (Mode::Load, _) => screen.set(Screen::Main),
                (Mode::Save, Some(mut play)) => play.set(Play::Running),
                (Mode::Save, None) => {}
            }
            return;
        }
    };
    spawn_question(
        &mut commands,
        (&ui, &assets, texts.as_deref()),
        listing.mode,
        line,
        &[
            (yes, busy_dialog::ok_beside(&ui), ("UI_NET_OK", "OK")),
            (no, busy_dialog::cancel(&ui), ("UI_NET_CANCEL", "Cancel")),
        ],
    );
}

/// Spawns a busy dialog with `line` and `choices`, despawned when the active saves window exits
/// (`Screen::Load` in the main menu; in a game [`busy_dialog::spawn`] already attaches
/// `DespawnOnExit(Play::Paused)`; docs/decisions/interface.md, "Action buttons fire on pointer
/// release").
fn spawn_question(
    commands: &mut Commands,
    ui: (&UiImages, &AssetServer, Option<&Texts>),
    mode: Mode,
    line: (&str, &str),
    choices: &[(Answer, Rect, (&str, &str))],
) {
    let buttons = match mode {
        Mode::Load => busy_dialog::spawn(
            commands,
            ui,
            ((Question, DespawnOnExit(Screen::Load)), line),
            choices,
        ),
        Mode::Save => busy_dialog::spawn(commands, ui, (Question, line), choices),
    };
    for (entity, answer) in buttons {
        commands
            .entity(entity)
            .observe(move |click: On<PointerClick>, mut commands: Commands| {
                if click.button == PointerButton::Primary {
                    commands.run_system_cached_with(answered, answer);
                }
            });
    }
}

/// A save that does not read, which is not loaded (docs/decisions/saves.md, "A save of any
/// version loaded"): the busy dialog tells that it is of another version over a Cancel alone, as
/// the original's tells of one (docs/re/menus.md, "The saves' window (`UI_WND_SAVEGAME`)", #3171),
/// whether its header did not read and the list marked it or a part of it did not as it loaded,
/// its error in the log (#4095).
fn unreadable(
    mut commands: Commands,
    listing: Option<Res<Listing>>,
    (ui, assets, texts): (Res<UiImages>, Res<AssetServer>, Option<Res<Texts>>),
) {
    let mode = listing.map_or(Mode::Load, |listing| listing.mode);
    spawn_question(
        &mut commands,
        (&ui, &assets, texts.as_deref()),
        mode,
        (
            "UI_BUSY_SAVEGAME_VER",
            "The saved game is of another version.",
        ),
        &[(
            Answer::Load(false),
            busy_dialog::ok_alone(&ui),
            ("UI_NET_CANCEL", "Cancel"),
        )],
    );
}

/// A question answered: OK loads the selected save, erases it, its list read anew, or saves over
/// it; either answer closes the question. A save that does not read as it loads is told of
/// ([`unreadable`]).
fn answered(
    In(answer): In<Answer>,
    mut commands: Commands,
    questions: Query<Entity, With<Question>>,
) {
    for question in &questions {
        commands.entity(question).despawn();
    }
    match answer {
        Answer::Load(true) => commands.queue(|world: &mut World| {
            let Some(stem) = selected_stem(world) else {
                return;
            };
            if let Err(e) = saves::load(world, &stem) {
                warn!("saves window: {e:#}");
                if let Err(e) = world.run_system_cached(unreadable) {
                    warn!("saves window: {e}");
                }
            }
        }),
        Answer::Erase(true) => commands.queue(|world: &mut World| {
            let (Some(stem), Some(dir)) = (selected_stem(world), saves::saves_directory(world))
            else {
                return;
            };
            if let Err(e) = saves::erase(&dir, &stem) {
                warn!("saves window: {e:#}");
            }
            let (quick, list) = saves::slots(&dir);
            let mut listing = world.resource_mut::<Listing>();
            listing.quick = quick;
            listing.saves = list;
            listing.place = listing.place.min(listing.saves.len().saturating_sub(1));
            listing.typed = None;
        }),
        Answer::Save(true) => commands.queue(save_selected),
        Answer::Load(false) | Answer::Erase(false) | Answer::Save(false) => {}
    }
}

/// Saves the game into the selected row, named by its name's field (`0x71CC90`'s action 2): over
/// its save, or into the first free slot from 1 for the empty row; the window closes and the game
/// goes on (seen). When the pre-menu picture capture started by Esc or S is still in flight, waits
/// for it rather than saving prematurely or spawning a second capture over the saves window.
fn save_selected(world: &mut World) {
    let empty = word(world.get_resource::<Texts>(), ("UI_SAVE_EMPTY", "<empty>"));
    let (Some(listing), Some(dir)) = (
        world.get_resource::<Listing>(),
        saves::saves_directory(world),
    ) else {
        return;
    };
    let stem = listing
        .save_of(listing.selected)
        .map_or_else(|| saves::free_slot(&dir), |save| save.stem.clone());
    let name = listing.name_field(&empty);
    let pending_picture = world
        .get_resource::<crate::save_picture::Taken>()
        .is_some_and(crate::save_picture::Taken::pending);
    // Saving writes directly without the original's splash screen (docs/decisions/saves.md,
    // "Saving splash screen omitted").
    if pending_picture || saves::saving(world) {
        saves::wait_for_picture(world, stem, name);
    } else if let Err(e) = saves::save_in(world, &stem, &name) {
        warn!("saves window: {e:#}");
    }
    if let Some(mut play) = world.get_resource_mut::<NextState<Play>>() {
        play.set(Play::Running);
    }
}

/// The selected group's save's file.
fn selected_stem(world: &World) -> Option<String> {
    let listing = world.get_resource::<Listing>()?;
    listing
        .save_of(listing.selected)
        .map(|save| save.stem.clone())
}

/// Esc dismisses an open confirmation dialog ([`Question`]) as Cancel without leaving the saves
/// window or toggling the pause (docs/decisions/interface.md, "Esc dismisses confirmation
/// dialogs").
fn question_keys(
    mut commands: Commands,
    mut keys: crate::controls::KeysMut,
    questions: Query<Entity, With<Question>>,
) {
    if questions.is_empty() || !keys.take(crate::controls::Action::Back) {
        return;
    }
    for question in &questions {
        commands.entity(question).despawn();
    }
}

/// Enter (`0x71D890`'s action 11): in a game, Save for a list's row whose name was typed and
/// differs from its save's; else Load. Also handles the scrollbar's Page Up / Page Down (±5),
/// Home (0), and End (last) keys (`cUI_Scrollbar`, `0x752A60`).
fn keys(
    mut commands: Commands,
    keys: crate::controls::Keys,
    mut listing: Option<ResMut<Listing>>,
    questions: Query<(), With<Question>>,
    console: Option<Res<crate::console::Console>>,
) {
    let Some(listing) = listing.as_deref_mut() else {
        return;
    };
    if questions.is_empty() && crate::console::closed(console) {
        if keys.just_pressed(crate::controls::Action::PageUp) {
            listing.page(-SCROLL_PAGE);
        } else if keys.just_pressed(crate::controls::Action::PageDown) {
            listing.page(SCROLL_PAGE);
        } else if keys.just_pressed(crate::controls::Action::ScrollStart) {
            listing.scroll_to(0);
        } else if keys.just_pressed(crate::controls::Action::ScrollEnd) {
            let last = listing.saves.len().saturating_sub(1);
            listing.scroll_to(last);
        }
    }
    if !keys.just_pressed(crate::controls::Action::Confirm) {
        return;
    }
    let renamed = listing.typed.as_ref().is_some_and(|typed| {
        listing
            .save_of(listing.selected)
            .is_none_or(|save| save.header.name != *typed)
    });
    if renamed && listing.enabled(Button::Save) {
        commands.run_system_cached_with(pressed, Button::Save);
    } else if listing.enabled(Button::Load) {
        commands.run_system_cached_with(pressed, Button::Load);
    }
}

/// Clicking or dragging on the saves scrollbar's vertical track or thumb moves the list to the
/// pointer's share of the run (`cUI_Scrollbar`, `0x752A60`, `0x7530C0`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn drag_scrollbar(
    buttons: Option<Res<ButtonInput<MouseButton>>>,
    (pointer, ui_scale, windows, ui): (
        Option<Res<crate::hud::Pointer>>,
        Option<Res<UiScale>>,
        Query<&Window>,
        Option<Res<UiImages>>,
    ),
    questions: Query<(), With<Question>>,
    mut listing: ResMut<Listing>,
    mut dragging: Local<bool>,
) {
    let Some(buttons) = buttons.as_deref() else {
        return;
    };
    if !questions.is_empty() || !buttons.pressed(MouseButton::Left) {
        *dragging = false;
        return;
    }
    let (Some(pointer), Some(ui_scale), Some(ui)) =
        (pointer.as_deref(), ui_scale.as_deref(), ui.as_deref())
    else {
        return;
    };
    let Some(at) = crate::inventory::screen_point(pointer, ui_scale, &windows) else {
        return;
    };
    if buttons.just_pressed(MouseButton::Left) && track_rect(ui).contains(at) {
        *dragging = true;
    }
    if *dragging {
        let next = thumb_place(at.y, listing.saves.len());
        listing.scroll_to(next);
    }
}

/// The keys typed into the selected row's name in a game (`0x737AC0`): its characters, and
/// Backspace; the other keys of the game are taken from the systems after, the window's own
/// (`[interface]`: Esc, Enter) and the tools' (`[tools]`: the console's among them, #2666) left,
/// as the open console takes them. The tools' keys type nothing, and the open console takes
/// every key from the name. Runs even while the window is closed so its `KeyboardInput` reader
/// stays drained and the `S` key that opens the window does not type into the save name.
fn typing(
    mut input: MessageReader<KeyboardInput>,
    mut keys: crate::controls::KeysMut,
    listing: Option<ResMut<Listing>>,
    questions: Query<(), With<Question>>,
    (texts, console): (Option<Res<Texts>>, Option<Res<crate::console::Console>>),
) {
    let typing = listing.filter(|listing| listing.mode == Mode::Save);
    let Some(mut listing) =
        typing.filter(|_| questions.is_empty() && crate::console::closed(console))
    else {
        input.clear();
        return;
    };
    let empty = word(texts.as_deref(), ("UI_SAVE_EMPTY", "<empty>"));
    for event in input.read() {
        if event.state != ButtonState::Pressed
            || keys.in_section(crate::controls::Section::Tools, event.key_code)
        {
            continue;
        }
        match &event.logical_key {
            Key::Backspace => listing.rub_out(&empty),
            _ => {
                if let Some(text) = &event.text {
                    listing.type_in(text, &empty);
                }
            }
        }
    }
    keys.take_all_but(&[
        crate::controls::Section::Interface,
        crate::controls::Section::Tools,
    ]);
}

/// The caret's blink, a half each 0.3 s of the real time: its colour alone.
fn blink(time: Res<Time<Real>>, mut carets: Query<(&mut TextColor, &Caret)>) {
    let shows = caret_shows(&time);
    for (mut colour, caret) in &mut carets {
        let wanted = if shows { caret.0 } else { Color::NONE };
        if colour.0 != wanted {
            colour.0 = wanted;
        }
    }
}

/// The key S in a game (`cUI_Manager_receiveEvent`, `0x757E95`): the saves' window, its picture
/// first, where the interface allows a save, the game paused under it with no menu over it.
fn s_key(
    mut commands: Commands,
    mut keys: crate::controls::KeysMut,
    refusing: saves::Refusing,
    (mut asked, mut play): (ResMut<Asked>, ResMut<NextState<Play>>),
) {
    if keys.take(crate::controls::Action::Saves) && saves::allowed(&refusing) {
        crate::save_picture::take(&mut commands);
        asked.0 = true;
        play.set(Play::Paused);
    }
}

/// Opens the game's window in the menu over a game's place, the game still paused (its Save
/// Game).
pub fn open_saving(world: &mut World) {
    world.resource_mut::<Asked>().0 = true;
    open_in(world, Mode::Save);
}

/// Keeps the list's place as the window closes, by its window.
fn close(mut commands: Commands, listing: Option<Res<Listing>>, mut kept: ResMut<Kept>) {
    if let Some(listing) = listing {
        match listing.mode {
            Mode::Load => kept.menu = listing.place,
            Mode::Save => kept.game = listing.place,
        }
    }
    commands.remove_resource::<Listing>();
    commands.remove_resource::<Lit>();
}

/// The game's window closes with the pause.
fn close_game(
    commands: Commands,
    listing: Option<Res<Listing>>,
    kept: ResMut<Kept>,
    mut asked: ResMut<Asked>,
) {
    asked.0 = false;
    close(commands, listing, kept);
}

/// The saves' window.
pub struct SavesWindowPlugin;

impl Plugin for SavesWindowPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Kept>()
            .init_resource::<Asked>()
            .add_systems(OnEnter(Screen::Load), open)
            .add_systems(OnExit(Screen::Load), close)
            .add_systems(OnEnter(Play::Paused), open_game)
            .add_systems(OnExit(Play::Paused), close_game)
            .add_systems(
                OnExit(crate::game::AppState::InGame),
                |mut asked: ResMut<Asked>| asked.0 = false,
            )
            .add_systems(
                PreUpdate,
                typing
                    .after(bevy::input::InputSystems)
                    .before(crate::console::keys),
            )
            .add_systems(
                Update,
                (
                    question_keys
                        .before(crate::menu::MenuKeys)
                        .before(crate::pause::toggle)
                        .run_if(resource_exists::<Listing>),
                    s_key
                        .in_set(crate::frame::Menus)
                        .run_if(in_state(Play::Running)),
                    (blink, keys, drag_scrollbar, redraw, colour_words)
                        .chain()
                        .run_if(resource_exists::<Listing>),
                ),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::AppState;

    fn slot(stem: &str) -> Slot {
        Slot {
            stem: stem.to_owned(),
            header: saves::Header {
                version: saves::VERSION,
                name: stem.to_owned(),
                class: crate::game::Class::Dwarf,
                hero: "Dwarf".to_owned(),
                difficulty: opensacred_rules::drops::Difficulty::Bronze,
                level: 1,
                clock: 0.0,
                saved: 0,
                tree: None,
            },
            picture: None,
            stale: false,
        }
    }

    fn listing(saves: usize) -> Listing {
        Listing {
            mode: Mode::Load,
            quick: None,
            saves: (1..=saves).map(|n| slot(&format!("GAME{n:02}"))).collect(),
            place: 0,
            selected: 1,
            pattern: "dd/MM/yyyy".to_owned(),
            typed: None,
        }
    }

    #[test]
    fn the_consoles_key_opens_the_console_over_a_games_list_and_types_nothing() {
        // #2666: the name took the console's key and the console stayed shut.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin));
        crate::frame::held_back(&mut app);
        app.add_plugins(crate::console::ConsolePlugin)
            .insert_resource(crate::console::Console::default())
            .insert_resource(crate::journal::Journal::new(None))
            .insert_resource(Listing {
                mode: Mode::Save,
                ..listing(1)
            })
            .add_systems(
                PreUpdate,
                typing
                    .after(bevy::input::InputSystems)
                    .before(crate::console::keys),
            );
        app.update();
        let press = |app: &mut App, key_code: KeyCode, text: &str| {
            for state in [ButtonState::Pressed, ButtonState::Released] {
                app.world_mut().write_message(KeyboardInput {
                    key_code,
                    logical_key: Key::Character(text.into()),
                    state,
                    text: Some(text.into()),
                    repeat: false,
                    window: Entity::PLACEHOLDER,
                });
                app.update();
            }
        };
        let open = |app: &App| app.world().resource::<crate::console::Console>().is_open();
        let typed = |app: &App| app.world().resource::<Listing>().typed.clone();
        press(&mut app, KeyCode::Backquote, "`");
        assert!(open(&app));
        assert_eq!(typed(&app), None);
        // The open console's line takes the keys, the name none.
        press(&mut app, KeyCode::KeyA, "a");
        assert_eq!(typed(&app), None);
        press(&mut app, KeyCode::Backquote, "`");
        assert!(!open(&app));
        assert_eq!(typed(&app), None);
        press(&mut app, KeyCode::KeyB, "b");
        assert_eq!(typed(&app), Some("GAME01b".to_owned()));
    }

    #[test]
    fn the_caret_blinks_by_its_colour_alone() {
        // #2668: the caret's blink made the rows anew, and the window blinked with it.
        use bevy::ecs::system::RunSystemOnce;
        let start = std::time::Instant::now();
        let mut world = World::new();
        let mut real = Time::<Real>::new(start);
        // The elapsed time counts from the first update.
        real.update_with_instant(start);
        world.insert_resource(real);
        let caret = world
            .spawn((TextSpan::new("_"), TextColor(SELECTED), Caret(SELECTED)))
            .id();
        let at = |world: &mut World, seconds: f32| {
            world
                .resource_mut::<Time<Real>>()
                .update_with_instant(start + std::time::Duration::from_secs_f32(seconds));
            world.run_system_once(blink).unwrap();
            world.get::<TextColor>(caret).unwrap().0
        };
        assert_eq!(at(&mut world, 0.1), SELECTED);
        assert_eq!(at(&mut world, 0.4), Color::NONE);
        assert_eq!(at(&mut world, 0.7), SELECTED);
    }

    #[test]
    fn the_menus_list_ends_on_its_last_save_and_its_bar_runs_past_it() {
        let mut listing = listing(10);
        for _ in 0..12 {
            listing.scroll(true);
        }
        // The bar at the list's end, the view at its last three.
        assert_eq!(listing.place, 9);
        assert_eq!(listing.first(), 7);
        assert_eq!(listing.save_of(3).map(|s| s.stem.as_str()), Some("GAME10"));
        // Two rows up change nothing, the third shows GAME07 first (seen).
        listing.scroll(false);
        listing.scroll(false);
        assert_eq!(listing.first(), 7);
        listing.scroll(false);
        assert_eq!(listing.first(), 6);
    }

    #[test]
    fn a_games_list_ends_with_an_empty_row_whose_save_names_by_its_field() {
        let mut listing = Listing {
            mode: Mode::Save,
            ..listing(2)
        };
        for _ in 0..3 {
            listing.scroll(true);
        }
        // Two saves and the empty row.
        assert_eq!(listing.first(), 0);
        assert!(listing.save_of(3).is_none());
        listing.select(3);
        assert!(listing.enabled(Button::Save) && !listing.enabled(Button::Load));
        // The typing goes after the placeholder that the field shows, up to 40.
        listing.type_in("ab", "<empty>");
        assert_eq!(listing.name_field("<empty>"), "<empty>ab");
        listing.rub_out("<empty>");
        assert_eq!(listing.name_field("<empty>"), "<empty>a");
        listing.type_in(&"x".repeat(50), "<empty>");
        assert_eq!(listing.name_field("<empty>").chars().count(), NAME_LENGTH);
        // Another row's field shows its save's name again; the quick save's takes no keys and no
        // save.
        listing.select(1);
        assert_eq!(listing.name_field("<empty>"), "GAME01");
        listing.select(0);
        listing.type_in("ab", "<empty>");
        assert!(listing.typed.is_none() && !listing.enabled(Button::Save));
    }

    #[test]
    fn a_date_takes_the_users_short_pattern() {
        assert_eq!(short_date("dd/MM/yyyy", 2026, 11, 4), "04/11/2026");
        assert_eq!(short_date("M/d/yyyy", 2026, 11, 4), "11/4/2026");
        assert_eq!(short_date("yyyy-MM-dd", 2026, 3, 9), "2026-03-09");
        assert_eq!(short_date("dd.MM.yy", 2026, 11, 4), "04.11.26");
        assert_eq!(short_date("'Day' d", 2026, 11, 4), "Day 4");
    }

    #[test]
    fn a_saves_date_line_tells_its_date_and_time_or_neither() {
        // 2026-11-06 21:20 UTC: a day of 2026 in every time zone; the day and the time are those
        // of the computer's zone.
        let line = date_line(None, 1_794_000_000, "yyyy");
        let time = line.strip_prefix("Date 2026 - Time ").unwrap();
        let (hour, minute) = time.split_once(':').unwrap();
        assert_eq!((hour.len(), minute.len()), (2, 2), "{line}");
        assert!(hour.parse::<u8>().unwrap() < 24 && minute.parse::<u8>().unwrap() < 60);
        // A time that is no date's leaves the words alone.
        assert_eq!(date_line(None, u64::MAX, "yyyy"), "Date - Time");
        assert_eq!(date_line(None, u64::MAX >> 1, "yyyy"), "Date - Time");
    }

    #[test]
    fn load_and_delete_need_a_save_and_save_is_greyed_for_loading() {
        let mut listing = listing(1);
        assert!(listing.enabled(Button::Load) && listing.enabled(Button::Erase));
        assert!(!listing.enabled(Button::Save) && listing.enabled(Button::Back));
        listing.selected = 2;
        assert!(!listing.enabled(Button::Load) && !listing.enabled(Button::Erase));
        listing.selected = 0;
        assert!(!listing.enabled(Button::Load));
        listing.quick = Some(slot("GAME00"));
        assert!(listing.enabled(Button::Load));
    }

    #[test]
    fn a_save_of_a_newer_layout_names_it_before_loading_while_an_older_asks_normally() {
        use bevy::ecs::system::RunSystemOnce;
        let prompt_for = |version: u32| {
            let mut app = App::new();
            app.add_plugins((
                MinimalPlugins,
                bevy::state::app::StatesPlugin,
                AssetPlugin::default(),
            ))
            .init_asset::<Font>()
            .init_asset::<Image>()
            .init_state::<Screen>()
            .init_resource::<UiImages>();
            let mut save = slot("GAME01");
            save.header.version = version;
            app.insert_resource(Listing {
                mode: Mode::Load,
                quick: None,
                saves: vec![save],
                place: 0,
                selected: 1,
                pattern: "dd/MM/yyyy".to_owned(),
                typed: None,
            });
            app.world_mut()
                .run_system_once_with(pressed, Button::Load)
                .unwrap();
            app.update();
            let texts: Vec<String> = app
                .world_mut()
                .query::<&Text>()
                .iter(app.world())
                .map(|t| t.0.clone())
                .collect();
            let answers: Vec<Answer> = app
                .world_mut()
                .query::<&Answer>()
                .iter(app.world())
                .copied()
                .collect();
            (texts, answers)
        };
        let (newer_texts, newer_answers) = prompt_for(saves::VERSION + 1);
        assert!(
            newer_texts.iter().any(|t| t.contains("newer version")),
            "{newer_texts:?}"
        );
        assert!(newer_answers.contains(&Answer::Load(true)));
        assert!(newer_answers.contains(&Answer::Load(false)));
        let (older_texts, older_answers) = prompt_for(saves::VERSION - 1);
        assert!(
            older_texts.iter().any(|t| t == "Load the game?"),
            "{older_texts:?}"
        );
        assert!(!older_texts.iter().any(|t| t.contains("newer version")));
        assert!(older_answers.contains(&Answer::Load(true)));
    }

    #[test]
    fn in_game_confirmation_and_unreadable_dialogs_despawn_on_unpause() {
        use bevy::ecs::system::RunSystemOnce;
        let run_case = |spawn_dialog: fn(&mut World)| {
            let mut app = App::new();
            app.add_plugins((
                MinimalPlugins,
                bevy::state::app::StatesPlugin,
                AssetPlugin::default(),
            ))
            .init_asset::<Font>()
            .init_asset::<Image>()
            .init_state::<AppState>()
            .add_sub_state::<Play>()
            .add_sub_state::<Screen>()
            .init_resource::<UiImages>();
            app.world_mut()
                .resource_mut::<NextState<AppState>>()
                .set(AppState::InGame);
            app.update();
            app.world_mut()
                .resource_mut::<NextState<Play>>()
                .set(Play::Paused);
            app.update();
            app.insert_resource(Listing {
                mode: Mode::Save,
                quick: None,
                saves: vec![slot("GAME01")],
                place: 0,
                selected: 1,
                pattern: "dd/MM/yyyy".to_owned(),
                typed: Some("Test".to_owned()),
            });
            spawn_dialog(app.world_mut());
            app.update();
            let mut spawned = app
                .world_mut()
                .query_filtered::<Option<&DespawnOnExit<Screen>>, With<Question>>();
            let screen_scoped: Vec<bool> = spawned
                .iter(app.world())
                .map(|scoped| scoped.is_some())
                .collect();
            assert_eq!(screen_scoped, vec![false]);
            app.world_mut()
                .resource_mut::<NextState<Play>>()
                .set(Play::Running);
            app.update();
            let remaining = app
                .world_mut()
                .query::<&Question>()
                .iter(app.world())
                .count();
            assert_eq!(remaining, 0);
        };
        run_case(|world| {
            world.run_system_once_with(pressed, Button::Load).unwrap();
        });
        run_case(|world| {
            world.run_system_once_with(pressed, Button::Save).unwrap();
        });
        run_case(|world| {
            world.run_system_once(unreadable).unwrap();
        });
    }

    #[test]
    fn s_key_is_held_back_while_modal_holds_control() {
        use crate::frame::HoldsControl;
        use bevy::input::ButtonState;
        use bevy::input::keyboard::{Key, KeyCode, KeyboardInput};

        #[derive(Resource)]
        struct ModalOpen(bool);

        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::input::InputPlugin,
            bevy::state::app::StatesPlugin,
            AssetPlugin::default(),
        ))
        .init_asset::<Font>()
        .init_asset::<Image>()
        .init_state::<AppState>()
        .add_sub_state::<Play>()
        .add_sub_state::<Screen>()
        .init_resource::<Images>()
        .init_resource::<UiImages>()
        .insert_resource(ModalOpen(true));
        crate::frame::held_back(&mut app);
        app.hold_control(|modal: Res<ModalOpen>| !modal.0)
            .add_plugins(SavesWindowPlugin);
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::InGame);
        app.update();
        app.update();

        let press_s = |app: &mut App| {
            for state in [ButtonState::Pressed, ButtonState::Released] {
                app.world_mut().write_message(KeyboardInput {
                    key_code: KeyCode::KeyS,
                    logical_key: Key::Character("s".into()),
                    state,
                    text: None,
                    repeat: false,
                    window: Entity::PLACEHOLDER,
                });
                app.update();
            }
        };

        // Modal open (Export screen / horse purchase): S is ignored.
        press_s(&mut app);
        assert!(!app.world().resource::<Asked>().0);
        assert_eq!(*app.world().resource::<State<Play>>().get(), Play::Running);

        // Modal closed: S opens the saves window and pauses the game.
        app.world_mut().resource_mut::<ModalOpen>().0 = false;
        app.update();
        press_s(&mut app);
        assert!(app.world().resource::<Asked>().0);
        assert_eq!(*app.world().resource::<State<Play>>().get(), Play::Paused);
    }

    #[test]
    fn save_selected_waits_for_in_flight_capture_without_spawning_a_second_screenshot() {
        use bevy::render::view::screenshot::Screenshot;

        let dir = std::env::temp_dir().join(format!(
            "opensacred-saves-window-picture-wait-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let (mut world, saves_dir) = saves::tests::saveable_world(&dir);

        // Simulate Esc/S starting a capture before the saves window opens.
        let target = crate::save_picture::take_in(&mut world);
        assert_eq!(target, 1);
        assert!(world.resource::<crate::save_picture::Taken>().pending());
        let shots_before = world
            .query_filtered::<Entity, With<Screenshot>>()
            .iter(&world)
            .count();
        assert_eq!(shots_before, 1);

        world.insert_resource(Listing {
            mode: Mode::Save,
            quick: None,
            saves: Vec::new(),
            place: 0,
            selected: 1,
            pattern: "dd/MM/yyyy".to_owned(),
            typed: Some("BeforeMenu".to_owned()),
        });

        // Clicking Save while capture is still in flight queues the save without writing yet or
        // spawning a second Screenshot over the saves window.
        save_selected(&mut world);
        assert!(saves::saving(&world));
        let path = saves_dir.join("GAME01.sav");
        assert!(!path.is_file());
        let shots_after = world
            .query_filtered::<Entity, With<Screenshot>>()
            .iter(&world)
            .count();
        assert_eq!(shots_after, 1);

        // Once the in-flight capture finishes, `waited` writes GAME01.sav with `picture.png`.
        let sample = crate::save_picture::Picture::sample(&vec![128; 16 * 12 * 4], 16, 12).unwrap();
        {
            let mut taken = world.resource_mut::<crate::save_picture::Taken>();
            taken.picture = Some(sample.clone());
            taken.count = target;
        }
        saves::tests::flush_waited(&mut world);
        assert!(!saves::saving(&world));
        assert!(path.is_file());
        let archive = opensacred_data::archive::Archive::open(&path).unwrap();
        assert_eq!(archive.read("picture.png").unwrap().unwrap(), sample.0);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn typing_is_ignored_while_a_confirmation_question_is_open() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin));
        crate::frame::held_back(&mut app);
        app.insert_resource(Listing {
            mode: Mode::Save,
            ..listing(1)
        })
        .add_systems(PreUpdate, typing.after(bevy::input::InputSystems));
        app.update();

        let question = app.world_mut().spawn(Question).id();
        app.update();

        let press_key = |app: &mut App, key_code: KeyCode, logical_key: Key, text: Option<&str>| {
            for state in [ButtonState::Pressed, ButtonState::Released] {
                app.world_mut().write_message(KeyboardInput {
                    key_code,
                    logical_key: logical_key.clone(),
                    state,
                    text: text.map(Into::into),
                    repeat: false,
                    window: Entity::PLACEHOLDER,
                });
                app.update();
            }
        };

        // Typing and Backspace do nothing while `Question` is open.
        press_key(
            &mut app,
            KeyCode::KeyA,
            Key::Character("a".into()),
            Some("a"),
        );
        press_key(&mut app, KeyCode::Backspace, Key::Backspace, None);
        assert_eq!(app.world().resource::<Listing>().typed, None);

        // Once the confirmation dialog closes, typing works again.
        app.world_mut().entity_mut(question).despawn();
        app.update();
        press_key(
            &mut app,
            KeyCode::KeyB,
            Key::Character("b".into()),
            Some("b"),
        );
        assert_eq!(
            app.world().resource::<Listing>().typed,
            Some("GAME01b".to_owned())
        );
    }

    #[test]
    fn word_node_keeps_clickable_rect_unshifted_and_raises_only_text_padding() {
        let rect = Rect::from_corners(Vec2::new(820.0, 288.0), Vec2::new(912.0, 320.0));
        let node = word_node(rect, BUTTON_RISE);
        assert_eq!(node.left, Val::Px(820.0));
        assert_eq!(node.top, Val::Px(288.0));
        assert_eq!(node.width, Val::Px(92.0));
        assert_eq!(node.height, Val::Px(32.0));
        assert_eq!(node.padding.top, Val::Px(2.0));

        let tall = Rect::from_corners(Vec2::new(604.0, 644.0), Vec2::new(699.0, 681.0));
        let tall_node = word_node(tall, 3.0);
        assert_eq!(tall_node.top, Val::Px(644.0));
        assert_eq!(tall_node.height, Val::Px(37.0));
        assert_eq!(tall_node.padding.top, Val::Px(5.0));
    }

    #[test]
    fn scrollbar_track_click_drag_and_keys_move_the_saves_list() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .insert_resource(crate::controls::Controls::default())
            .insert_resource(crate::hud::Pointer::default())
            .insert_resource(UiScale(1.0))
            .insert_resource(UiImages::for_test_entries(&[
                (UP.0 as usize, [0, 0, 21, 21], [false; 2]),
                (TRACK as usize, [0, 0, 21, 20], [false; 2]),
                (THUMB as usize, [0, 0, 21, 21], [false; 2]),
            ]))
            .insert_resource(listing(20))
            .add_systems(Update, (keys, drag_scrollbar).chain());
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });

        // Keyboard PageDown (+5), PageUp (-5), End (19), Home (0).
        for (key, expected) in [
            (KeyCode::PageDown, 5),
            (KeyCode::PageDown, 10),
            (KeyCode::PageUp, 5),
            (KeyCode::End, 19),
            (KeyCode::Home, 0),
        ] {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .reset_all();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(key);
            app.update();
            assert_eq!(app.world().resource::<Listing>().place, expected, "{key:?}");
        }
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();

        // Track click near the middle of THUMB_RUN jumps place to 10; dragging down moves to 19.
        let mid_y = (THUMB_RUN.0 + THUMB_RUN.1) / 2.0;
        app.world_mut().resource_mut::<crate::hud::Pointer>().0 =
            Some(Vec2::new(UP.1.x + 10.0, mid_y));
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert_eq!(app.world().resource::<Listing>().place, 10);

        // Keep button held (not just_pressed) and drag to the bottom of the track.
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .clear_just_pressed(MouseButton::Left);
        app.world_mut().resource_mut::<crate::hud::Pointer>().0 =
            Some(Vec2::new(UP.1.x + 10.0, THUMB_RUN.1));
        app.update();
        assert_eq!(app.world().resource::<Listing>().place, 19);
    }

    #[test]
    fn esc_dismisses_saves_question_without_leaving_load_screen() {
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
        .init_resource::<UiImages>()
        .init_resource::<Images>()
        .init_resource::<Lit>()
        .init_state::<AppState>()
        .add_plugins((crate::menu::MenuPlugin, SavesWindowPlugin))
        .add_message::<KeyboardInput>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<crate::game::Request>();
        app.update();
        app.world_mut()
            .resource_mut::<NextState<Screen>>()
            .set(Screen::Load);
        app.update();
        app.insert_resource(listing(1));
        app.world_mut().spawn(Question);
        app.update();
        assert_eq!(
            app.world_mut()
                .query::<&Question>()
                .iter(app.world())
                .count(),
            1
        );

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        assert_eq!(
            app.world_mut()
                .query::<&Question>()
                .iter(app.world())
                .count(),
            0
        );
        assert_eq!(*app.world().resource::<State<Screen>>().get(), Screen::Load);
    }

    #[test]
    fn esc_dismisses_saves_question_without_unpausing_game() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            AssetPlugin::default(),
        ))
        .init_asset::<Font>()
        .init_asset::<Image>()
        .init_resource::<UiImages>()
        .init_resource::<Images>()
        .init_resource::<Lit>()
        .insert_state(AppState::InGame)
        .add_plugins((crate::pause::PausePlugin, SavesWindowPlugin))
        .add_message::<KeyboardInput>()
        .init_resource::<ButtonInput<KeyCode>>();
        app.update();
        app.world_mut()
            .resource_mut::<NextState<Play>>()
            .set(Play::Paused);
        app.update();
        app.insert_resource(Listing {
            mode: Mode::Save,
            ..listing(1)
        });
        app.world_mut().spawn(Question);
        app.update();
        assert_eq!(
            app.world_mut()
                .query::<&Question>()
                .iter(app.world())
                .count(),
            1
        );

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        assert_eq!(
            app.world_mut()
                .query::<&Question>()
                .iter(app.world())
                .count(),
            0
        );
        assert_eq!(*app.world().resource::<State<Play>>().get(), Play::Paused);
    }

    #[test]
    fn s_key_opening_saves_window_does_not_type_s_into_save_name() {
        let dir = std::env::temp_dir().join(format!(
            "opensacred-saves-window-s-key-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let (settings_file, _) =
            crate::settings::SettingsFile::read(Some(dir.join("settings.toml")));

        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::input::InputPlugin,
            bevy::state::app::StatesPlugin,
            AssetPlugin::default(),
        ))
        .init_asset::<Font>()
        .init_asset::<Image>()
        .init_state::<AppState>()
        .add_sub_state::<Screen>()
        .init_resource::<Images>()
        .init_resource::<UiImages>()
        .insert_resource(settings_file);
        crate::frame::held_back(&mut app);
        app.add_plugins((crate::pause::PausePlugin, SavesWindowPlugin));
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::InGame);
        app.update();
        app.update();

        let press_key = |app: &mut App, key_code: KeyCode, ch: &str| {
            app.world_mut().write_message(KeyboardInput {
                key_code,
                logical_key: Key::Character(ch.into()),
                state: ButtonState::Pressed,
                text: Some(ch.into()),
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
            app.update();
            app.world_mut().write_message(KeyboardInput {
                key_code,
                logical_key: Key::Character(ch.into()),
                state: ButtonState::Released,
                text: None,
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
            app.update();
        };

        // Opening the saves window with S must not append 's' into the selected row's name.
        press_key(&mut app, KeyCode::KeyS, "s");
        app.update();
        assert_eq!(*app.world().resource::<State<Play>>().get(), Play::Paused);
        assert_eq!(app.world().resource::<Listing>().typed, None);

        // Subsequent keys type normally into the field.
        press_key(&mut app, KeyCode::KeyA, "a");
        assert_eq!(
            app.world().resource::<Listing>().typed,
            Some("<empty>a".to_owned())
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
