//! The world map (#1561; docs/re/maps.md; `cUI_Megamap`, `UI_WND_MEGAMAP`): `M` shows and hides
//! it, the bar's map button shows it, and its close button and Esc hide it; it pauses the game
//! while it shows (a single player's, `0x6C7BB0`), and its show hides the inventory and the quest
//! book. It is laid out on the original's 1024 × 768 screen centred along the window's width, as
//! the bar is (`bar`).
//!
//! The map of 2,048 × 2,816 pixels, the Underworld's three rows of 256 × 256 pictures above
//! Ancaria's eight (`ui_worldMapUW<row><column>`, `ui_worldMapX<row><column>`), shown from its
//! scroll, which its show puts so that the hero stands at the screen's middle; the pointer at the
//! screen's edge, off the buttons' bar, scrolls it 4 pixels a frame, and the right button held
//! drags it, within the map. A world point's pixel is its iso point's, scaled and moved
//! (`0x6CB3B0`). Over the map: each quest log entry's icon at its compass's cell (`0x6C9A60`), a
//! main quest's and a side quest's, coloured by how it stands, the titles of those under the
//! pointer in a tooltip; the hero's white cross (`0x6C9520`); the black edge 70 pixels deep; the
//! window's frame (`0x725870`, the style 1); the buttons' ornament and the buttons.
//!
//! The left button held off the bar shows the lens (#1568, `0x6CCBD0`): over 0.2 s a view of
//! 700 × 525 at the screen's middle of the minimap's ground about the point under the pointer
//! (`minimap`), its fog of war over the land explored (`explored`), the quests' icons with
//! their titles beside them, the creatures' marks (#1571, `lens_creatures`), the places of
//! the start scripts' `SetMapIcon`s of a kind whose cells are explored and the pin (#2932); the
//! map's tooltip hides under it.
//!
//! The pin's button starts the pin's mode, its cursor the pin (#1569, `0x6C8140`): a left
//! release off the bar places the pin there, its mark the pin's picture 64 × 64, its world
//! point the compass's outer pin's target (`compass`); a right press on the mark takes it
//! away, elsewhere it ends the mode; the edges do not scroll and the lens does not show in it.
//! The pin's button shows its second image while the mode holds; both buttons glow under the
//! pointer and show their tooltips, and the screen's edges their arrows (#2933, `cursors`).
//!
//! Under the hero and the quests (#1567): the people's icons of `bin/merc.bin` in the areas
//! initialised by the sectors seen (`explored::initialised`; docs/decisions/interface.md, "No map
//! icon for a trader that a script makes"), the portals of the sectors visited, the frontier of
//! the land walked, red dots toward the sectors entered, and the pacified areas.
//!
//! Under them all, the places' names (#1577, `place_names`): each name of the start scripts'
//! `SetMapIcon`s whose sector has been seen, written on its arc in the ink of
//! `ui_worldMapFontBg`.
//!
//! The lens draws no party, which a network game alone has (docs/re/maps.md, "The lens and the
//! fog of war").

use bevy::input::InputSystems;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::text::FontSize;
use opensacred_rules::quests::{Entry, Standing};

use crate::bar::{self, UiImages};
use crate::fixed_step::LoadTracked as _;
use crate::frame::HoldsControl;
use crate::game::AppState;
use crate::hud::Pointer;
use crate::inventory::screen_point;
use crate::lines::Texts;
use crate::menu::MENU_FONT;
use crate::pause::{Play, Still};
use crate::tooltip::argb;

/// The map's pictures, eight across and eleven down, the first three rows the Underworld's, and
/// its size (`0x6C7540`, `0x6CB530`).
const COLUMNS: u8 = 8;
const ROWS: u8 = 11;
const UNDERWORLD_ROWS: u8 = 3;
const TILE: f32 = 256.0;
const SIZE: Vec2 = Vec2::new(2048.0, 2816.0);
/// A world point's pixel of the map from its iso point (`0x6CB3B0`).
const SCALE: Vec2 = Vec2::new(0.007_446, 0.014_914);
const OFFSET: Vec2 = Vec2::new(1_018.749_94, -186.947_39);
/// The scroll at the screen's edges, 4 pixels a frame, within 1 pixel of them (`0x6C9F60`).
const EDGE_STEP: f32 = 4.0;
const EDGE: f32 = 1.0;
/// The buttons' bar, where the edges do not scroll: the ornament's two halves 80 wide, 32 more on
/// either side, from y 685 (`0x6CB530`).
const BAR: Rect = Rect {
    min: Vec2::new(400.0, 685.0),
    max: Vec2::new(624.0, 750.0),
};
/// The ornament's halves (`GUI_main_07`, images 228 and 229) under the buttons: the pin's (230)
/// and the close button (232), 34 × 34.
const ORNAMENT: [(u32, Vec2); 2] = [
    (228, Vec2::new(432.0, 685.0)),
    (229, Vec2::new(512.0, 685.0)),
];
const PIN_BUTTON: (u32, Vec2) = (230, Vec2::new(432.0, 685.0));
const CLOSE_BUTTON: (u32, Vec2) = (232, Vec2::new(558.0, 685.0));
/// The pin's button's second image, which it shows while the pin's mode holds (seen, #2933), and
/// the buttons' tooltips' texts, each centred 20 above its button's top's middle, as the bar's
/// (seen).
const PIN_PRESSED: u32 = 231;
const PIN_TIP: &str = "UI_TOOLTIP_MAP1";
const CLOSE_TIP: &str = "UI_TOOLTIP_MAP2";
const TIP_ABOVE: f32 = 20.0;
const BUTTON: f32 = 34.0;
/// The window's frame (`0x725870`, the style 1) about (48, 48) 928 × 672: its corners, its edges
/// across and down (`GUI_main_12`, images 310 to 321), the bottom edge 12 below the rectangle and
/// the right one 15 right of it.
const FRAMED: Rect = Rect {
    min: Vec2::new(48.0, 48.0),
    max: Vec2::new(976.0, 720.0),
};
const LEFT_EDGE: u32 = 310;
const TOP_EDGE: u32 = 311;
const RIGHT_EDGE: u32 = 312;
const BOTTOM_EDGE: u32 = 313;
const CORNERS: [u32; 4] = [318, 319, 320, 321];
const BOTTOM_BELOW: f32 = 12.0;
const RIGHT_BESIDE: f32 = 15.0;
/// The black edge, from black at the screen's edge to clear 70 pixels in.
const FADE: f32 = 70.0;
/// The hero's cross: the diagonals of a 22-pixel square, white.
const CROSS: f32 = 22.0;
/// The quests' icons (`0x4974B0`, `0x4972E0`): a main quest's (138) and another's (139), each a
/// square of a third of its width twice over, coloured by how the quest stands; the box about an
/// icon whose title the tooltip writes.
const MAIN_ICON: u32 = 138;
const SIDE_ICON: u32 = 139;
const MAIN_RUNS: u32 = 0xFFFF_FF80;
const SIDE_RUNS: u32 = 0xFF00_6CFF;
const WON: u32 = 0xFF00_FF00;
const LOST: u32 = 0xFFFF_0000;
const TIP_BOX: f32 = 16.0;
/// The tooltip: the titles in the font 2, Carolingia 12, at the pointer's right, over grey at half
/// its alpha (**hypothesis** for its offsets).
const TIP_RIGHT: f32 = 34.0;
const TIP_SIZE: f32 = 18.0;
const TIP_GROUND: u32 = 0x7F7F_7F7F;
const TIP_INSET: f32 = 3.0;

/// The world map: whether it shows, and its scroll, the map's pixel at the screen's corner.
#[derive(Resource, Debug, Default)]
pub struct Map {
    pub shown: bool,
    scroll: Vec2,
    /// Whether the pin's mode holds (`+0xC0154` bit `0x100`), and the pin: its place on the map
    /// (`+0xC06C0`) and its world point, the compass's outer pin's (#1569).
    pin_mode: bool,
    pin: Option<Vec2>,
    pin_world: Option<Vec2>,
    /// The edge of the screen that the pointer touches off the buttons' bar, whose arrow the
    /// cursor shows (`0x6C7920`, #2933).
    edge: Option<crate::cursors::Edge>,
}

impl Map {
    /// The scroll in whole pixels, as the original keeps it (**measured**: the map's pictures 1
    /// pixel left of the original's at the scroll's fraction).
    fn shown_scroll(&self) -> Vec2 {
        self.scroll.trunc()
    }

    /// Whether the pin's mode holds, which the cursor's pin shows.
    pub fn pin_mode(&self) -> bool {
        self.shown && self.pin_mode
    }

    /// The world point of the pin, the compass's outer pin's target.
    pub fn pin_target(&self) -> Option<Vec2> {
        self.pin_world
    }

    /// The edge whose arrow the cursor shows, while the map shows outside the pin's mode.
    pub fn edge(&self) -> Option<crate::cursors::Edge> {
        self.edge.filter(|_| self.shown && !self.pin_mode)
    }

    /// The pin as a save keeps it (#1959): its place on the map and its world point.
    pub fn pinned(&self) -> Option<(Vec2, Vec2)> {
        self.pin.zip(self.pin_world)
    }

    /// Puts a loaded save's pin back.
    pub fn pin_again(&mut self, pinned: Option<(Vec2, Vec2)>) {
        self.pin = pinned.map(|(at, _)| at);
        self.pin_world = pinned.map(|(_, world)| world);
    }
}

/// The pin's picture, which its mode's cursor and its mark show (`MOUSE_PUSHPIN`).
pub(crate) const PUSHPIN: &str = "mouse_pushpin";
/// The places' names' ink (`0x6C8A40`, the flag `0x800`): its alpha the names' opacity.
pub(crate) const INK: &str = "ui_worldmapfontbg";
/// The pin's mark's side, the box about the mark that a right press takes it away within, and
/// the hot spot's offset of the cursor's picture (`0x6C8140`).
const PIN_MARK: f32 = 64.0;
const PIN_SPOT: f32 = 16.0;

/// The portals (`0x6C8A40`, `EE_USEPORTAL`'s cells 0 to 12), each shown once its sector has been
/// visited, the image 125 32 × 32 about its cell's pixel.
const PORTALS: [(i32, i32); 13] = [
    (3357, 2459),
    (2642, 3057),
    (1343, 2239),
    (2383, 4160),
    (1393, 2832),
    (1860, 3496),
    (3500, 3590),
    (2455, 2010),
    (1395, 1508),
    (3132, 2220),
    (3291, 1397),
    (4062, 2508),
    (4625, 2489),
];
const PORTAL: u32 = 125;
const ICON: f32 = 32.0;
/// The people's icons (`0x49A350`, `bin/merc.bin`'s places, `0x46F9B0`;
/// docs/decisions/interface.md, "No map icon for a trader that a script makes"): by the kind the
/// trader's, the smith's, the combat master's and the horse trader's cursor pictures, each whole
/// in a quad of 32 × 32 about its cell's pixel (the picture, the texture's top left quarter, at
/// half its size), shown once its area is initialised.
pub(crate) const PEOPLE: [&str; 4] = [
    "mouse_trader",
    "mouse_blacksmith",
    "mouse_combo",
    "mouse_horsetrader",
];
/// The pacified areas (`0x6C9330`): each area pacified that has a place (`0xAD6F38`, the cells
/// `0x61DC20` writes), the image 364 32 × 32 about its cell's pixel.
const PACIFIED: [(u8, (i32, i32)); 26] = [
    (1, (3387, 2555)),
    (2, (2962, 2869)),
    (3, (2588, 3167)),
    (4, (2163, 3114)),
    (5, (2071, 3564)),
    (6, (1841, 3520)),
    (7, (1854, 3037)),
    (8, (1364, 2773)),
    (9, (1507, 2248)),
    (10, (1826, 2421)),
    (12, (2491, 2272)),
    (13, (2665, 2043)),
    (14, (2463, 2026)),
    (15, (2710, 2570)),
    (16, (3156, 2325)),
    (17, (3047, 2163)),
    (18, (2784, 1711)),
    (19, (3481, 1525)),
    (20, (3945, 1733)),
    (21, (3727, 2228)),
    (22, (4254, 2001)),
    (23, (4151, 2575)),
    (24, (3520, 3514)),
    (25, (1937, 4091)),
    (110, (2162, 2528)),
    (111, (1723, 2072)),
];
const PACIFIED_IMAGE: u32 = 364;

/// The frontier of the land walked (`0x6C8800`): a red square of 2 × 2 for each entered neighbour
/// of a sector not entered, about the sector's corner's pixel 20 lower, toward the neighbour.
const FRONTIER_DOWN: f32 = 20.0;
const FRONTIER_TOWARD: [Vec2; 8] = [
    Vec2::new(0.0, -20.0),
    Vec2::new(10.0, -10.0),
    Vec2::new(20.0, 0.0),
    Vec2::new(-10.0, -10.0),
    Vec2::new(10.0, 10.0),
    Vec2::new(-20.0, 0.0),
    Vec2::new(-10.0, 10.0),
    Vec2::new(0.0, 20.0),
];
const FRONTIER_DOT: f32 = 2.0;
const FRONTIER_RED: u32 = 0xFFFF_0000;

/// A dot of the frontier.
#[derive(Component)]
struct FrontierDot;

/// The frontier's dots' places on the map (`0x6C8800`), of the sectors and their bits.
fn frontier_dots(frontier: &[((u16, u16), u8)]) -> Vec<Vec2> {
    frontier
        .iter()
        .flat_map(|&((x, y), bits)| {
            let corner = crate::paths::centre((i32::from(x) * 64, i32::from(y) * 64));
            let base = pixel(corner) + Vec2::new(0.0, FRONTIER_DOWN);
            (0..8)
                .filter(move |k| bits & (1 << k) != 0)
                .map(move |k| base + FRONTIER_TOWARD[k])
        })
        .collect()
}

/// The middle of the cell `cell` on the map.
fn cell_pixel(cell: (i32, i32)) -> Vec2 {
    pixel(crate::paths::centre(cell))
}

/// The places' names written, by their text, cell and arc and the scale of their images: the box
/// on the map and the image, kept from one show of the map to the next and cleared when leaving a
/// game.
#[derive(Resource, Default)]
struct Names {
    written: Vec<(crate::place_names::Key, Rect, Handle<Image>)>,
    font: Option<Vec<u8>>,
    ink: Option<Option<crate::place_names::Ink>>,
}

/// What the places' names' images are made with: the game's texts, the images, and the scale of
/// the interface on the window.
type Writing<'w, 's> = (
    Option<Res<'w, Texts>>,
    ResMut<'w, Assets<Image>>,
    Res<'w, UiScale>,
    Query<'w, 's, &'static Window>,
);

/// Lays the map's layers on it as it shows, in the original's order: the places' names, the
/// people's icons and the portals (`0x6C8A40`), the frontier's dots (`0x6C8800`) and the pacified
/// areas (`0x6C9330`).
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn show_layers(
    mut commands: Commands,
    (images, assets): (Res<UiImages>, Res<AssetServer>),
    sectors: Res<crate::explored::MapSectors>,
    streamer: Option<Res<crate::sectors::Streamer>>,
    live: Option<NonSend<crate::scripts::Live>>,
    data: Option<Res<crate::game::Data>>,
    scrolled: Query<Entity, Added<Scrolled>>,
    (texts, mut pictures, ui_scale, windows): Writing,
    mut names: ResMut<Names>,
) {
    let Ok(container) = scrolled.single() else {
        return;
    };
    // The names under the icons, each image made once at the window's scale.
    let scale = ui_scale.0 * windows.single().map_or(1.0, Window::scale_factor);
    let names = &mut *names;
    if names.font.is_none() {
        names.font = crate::files::read(crate::game::FONT)
            .inspect_err(|e| warn!("world map: no font for the places' names: {e}"))
            .ok();
    }
    let ink = names.ink.get_or_insert_with(|| {
        let file = images.file(INK)?;
        crate::place_names::Ink::read(file)
            .inspect_err(|e| warn!("world map: no ink for the places' names: {e}"))
            .ok()
    });
    let places = live.as_deref().map(crate::scripts::Live::map_names);
    for place in places.into_iter().flatten() {
        let sector = (
            u16::try_from(place.cell.0.div_euclid(64)).unwrap_or(u16::MAX),
            u16::try_from(place.cell.1.div_euclid(64)).unwrap_or(u16::MAX),
        );
        if !sectors.seen(sector) {
            continue;
        }
        let key = crate::place_names::Key::of(place, scale);
        let made = names.written.iter().find(|(k, _, _)| *k == key);
        let (rect, image) = match made {
            Some((_, rect, image)) => (*rect, image.clone()),
            None => {
                let (Some(font), Some(text)) = (
                    names.font.as_deref(),
                    texts.as_deref().and_then(|texts| texts.named(&place.text)),
                ) else {
                    continue;
                };
                let at = (cell_pixel(place.cell), place.curvature, place.angle);
                let Some((rect, image)) =
                    crate::place_names::render(font, text, at, ink.as_ref(), scale)
                else {
                    continue;
                };
                let image = pictures.add(image);
                names.written.push((key, rect, image.clone()));
                (rect, image)
            }
        };
        let child = commands
            .spawn((
                ImageNode::new(image),
                bar::placed(rect.min, rect.size()),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(container).add_child(child);
    }
    let icon = |commands: &mut Commands, image: ImageNode, at: Vec2| {
        let child = commands
            .spawn((
                image,
                bar::placed(at - Vec2::splat(ICON / 2.0), Vec2::splat(ICON)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(container).add_child(child);
    };
    let area = |cell: (i32, i32)| {
        let sector = (
            u32::try_from(cell.0.div_euclid(64)).ok()?,
            u32::try_from(cell.1.div_euclid(64)).ok()?,
        );
        streamer.as_deref()?.area(sector)
    };
    let initialised = crate::explored::initialised(&sectors, streamer.as_deref());
    let people = data
        .as_deref()
        .and_then(|data| data.0.tables.mercenaries().ok())
        .unwrap_or_default();
    let mut shown = 0;
    for person in people {
        let (Ok(x), Ok(y)) = (i32::try_from(person.x), i32::try_from(person.y)) else {
            continue;
        };
        let ran = area((x, y)).is_some_and(|area| initialised.contains(&area));
        let file = usize::try_from(person.kind)
            .ok()
            .and_then(|kind| PEOPLE.get(kind))
            .and_then(|name| images.file(name));
        if let (true, Some(file)) = (ran, file) {
            let image = ImageNode::new(crate::hud::image(&assets, file.to_owned()));
            icon(&mut commands, image, cell_pixel((x, y)));
            shown += 1;
        }
    }
    debug!("world map: {shown} people's icons, the areas initialised {initialised:?}");
    for cell in PORTALS {
        let sector = (
            u16::try_from(cell.0 / 64).unwrap_or(u16::MAX),
            u16::try_from(cell.1 / 64).unwrap_or(u16::MAX),
        );
        if sectors.entered(sector) {
            let (image, _) = bar::piece(&images, &assets, PORTAL, Vec2::ZERO, Vec2::ZERO);
            icon(&mut commands, image, cell_pixel(cell));
        }
    }
    for at in frontier_dots(&sectors.frontier()) {
        let dot = commands
            .spawn((
                FrontierDot,
                bar::placed(at, Vec2::splat(FRONTIER_DOT)),
                BackgroundColor(argb(FRONTIER_RED)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(container).add_child(dot);
    }
    for (area, cell) in PACIFIED {
        if live.as_deref().is_some_and(|live| live.pacified(area)) {
            let (image, _) = bar::piece(&images, &assets, PACIFIED_IMAGE, Vec2::ZERO, Vec2::ZERO);
            icon(&mut commands, image, cell_pixel(cell));
        }
    }
}

/// The pin's mark on the map.
#[derive(Component)]
struct PinMark;

/// The pin's button starts the pin's mode; in it a left release off the bar places the pin, its
/// world point kept as the compass's outer pin's (`0x4A63B0`, the marker 2); a right press within
/// the pin's mark takes it away, elsewhere in the mode it ends the mode (`0x6C8140`).
fn place_pin(
    mut map: ResMut<Map>,
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    mut sounds: MessageWriter<crate::sfx::Play>,
) {
    if !map.shown {
        return;
    }
    let Some(at) = screen_point(&pointer, &ui_scale, &windows) else {
        return;
    };
    let on_button =
        Rect::from_corners(PIN_BUTTON.1, PIN_BUTTON.1 + Vec2::splat(BUTTON)).contains(at);
    // The button's click as it is pressed (a `cUI_Button2`, seen, #1671).
    if buttons.just_pressed(MouseButton::Left) && on_button {
        crate::inventory::play(&mut sounds, crate::inventory::CLICK);
    }
    if buttons.just_pressed(MouseButton::Left) && on_button && !map.pin_mode {
        map.pin_mode = true;
        return;
    }
    let scroll = map.shown_scroll();
    if map.pin_mode && buttons.just_released(MouseButton::Left) && !BAR.contains(at) {
        // The mark at the cursor's picture's middle, the world point at the pointer.
        map.pin = Some(scroll + at + Vec2::splat(PIN_SPOT));
        map.pin_world = Some(crate::minimap::world(iso_of(scroll + at)));
        map.pin_mode = false;
        info!("world map: the pin placed at the map's {}", scroll + at);
    }
    if buttons.just_pressed(MouseButton::Right) {
        let on_pin = map
            .pin
            .is_some_and(|pin| (pin - scroll - at).abs().max_element() <= PIN_MARK / 2.0);
        if on_pin {
            map.pin = None;
            map.pin_world = None;
            info!("world map: the pin taken away");
        } else if map.pin_mode {
            map.pin_mode = false;
        }
    }
}

/// The pin's mark, its picture 64 × 64 about its place on the map.
fn show_pin(
    mut commands: Commands,
    map: Res<Map>,
    (images, assets): (Res<UiImages>, Res<AssetServer>),
    scrolled: Query<Entity, With<Scrolled>>,
    mut marks: Query<(Entity, &mut Node), With<PinMark>>,
) {
    let place = map.pin.filter(|_| map.shown);
    match (place, marks.single_mut()) {
        (Some(pin), Ok((_, mut node))) => {
            node.left = Val::Px(pin.x - PIN_MARK / 2.0);
            node.top = Val::Px(pin.y - PIN_MARK / 2.0);
        }
        (Some(pin), Err(_)) => {
            let (Ok(container), Some(file)) = (scrolled.single(), images.file(PUSHPIN)) else {
                return;
            };
            let mark = commands
                .spawn((
                    PinMark,
                    ImageNode::new(crate::hud::image(&assets, file.to_owned())),
                    bar::placed(pin - Vec2::splat(PIN_MARK / 2.0), Vec2::splat(PIN_MARK)),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(container).add_child(mark);
        }
        (None, _) => {
            for (mark, _) in &marks {
                commands.entity(mark).despawn();
            }
        }
    }
}

/// The lens (`0x6CCBD0`): its view of 700 × 525 about the screen's middle, grown and shrunk at 5
/// a second, and the title's colours by how a quest stands (`0x4972E0(i, 1)`).
const LENS: Vec2 = Vec2::new(700.0, 525.0);
const LENS_RATE: f32 = 5.0;
const TITLE_RUNS: u32 = 0xFFFF_FFFF;
const TITLE_ENDED: u32 = 0xFFAF_AFAF;
/// The lens's quests' icons' boxes, laid out by the labels' layout (`0x6620F0`), each wanted with
/// its top left 8 left of and 8 above its compass's point (`0x6CE3FD`, `0x6CE404`); their titles
/// from 8 right of the laid box's right edge, its top at the box's, over a panel from 2 left of the
/// text to 2 right of it and to 4 below its foot (`0x6CE7F8`, #3107).
const QUEST_BOX: f32 = 16.0;
const TITLE_FROM_BOX: f32 = 8.0;
const TITLE_PAD: f32 = 2.0;
const TITLE_FOOT: f32 = 4.0;

/// The lens: whether the left button holds it, its alpha, the screen's point it shows, and the
/// iso plane's point and sector its content was laid out for.
#[derive(Resource, Debug, Default)]
struct Lens {
    on: bool,
    alpha: f32,
    at: Vec2,
    laid: Option<(Vec2, (i32, i32))>,
}

/// The lens's view, and its plane, which holds its content at the screen's places of the point it
/// was laid out for.
#[derive(Component)]
struct LensView;
#[derive(Component)]
struct LensPlane;

/// The nodes of a kind of the lens's, apart from another's.
type Placed<'w, 's, T, U> = Query<'w, 's, (Entity, &'static mut Node), (With<T>, Without<U>)>;

/// The creatures' marks of the lens, laid again each frame.
#[derive(Component)]
struct CreatureLayer;

/// How far about the lens's point the creatures it marks stand: its sectors', four sectors.
const CREATURES_REACH: f32 = 4.0 * 64.0 * crate::iso::CELL;

/// Lays the creatures' marks in the lens's plane each frame (#1571, `lens_creatures`).
fn lens_marks(
    mut commands: Commands,
    lens: Res<Lens>,
    (images, assets): (Res<UiImages>, Res<AssetServer>),
    creatures: crate::lens_creatures::Creatures,
    planes: Query<Entity, With<LensPlane>>,
    layers: Query<Entity, With<CreatureLayer>>,
    mut classes: Local<std::collections::HashMap<u32, u8>>,
) {
    for layer in &layers {
        commands.entity(layer).despawn();
    }
    let (Some((laid, _)), Ok(plane)) = (lens.laid, planes.single()) else {
        return;
    };
    let marks = creatures.marks(crate::minimap::world(laid), CREATURES_REACH, &mut classes);
    let layer = commands
        .spawn((
            CreatureLayer,
            bar::placed(Vec2::ZERO, bar::SCREEN),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(plane).add_child(layer);
    crate::lens_creatures::spawn(&mut commands, layer, (&images, &assets), &marks, laid);
}

/// The iso plane's point of the map's pixel `pixel` (`0x6CCBD0`: `0x6CB3B0` undone).
fn iso_of(pixel: Vec2) -> Vec2 {
    (pixel - OFFSET) / SCALE
}

/// The lens's view at its alpha `alpha`: (512 − 350a, 384 − 262.5a) 700a × 525a.
fn lens_view(alpha: f32) -> Rect {
    Rect::from_center_size(bar::SCREEN / 2.0, LENS * alpha)
}

/// The left button held on the map, off the bar, holds the lens on, the pointer kept; its alpha
/// follows at 5 a second, of the real time.
fn hold_lens(
    map: Res<Map>,
    mut lens: ResMut<Lens>,
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    time: Res<Time<Real>>,
) {
    if !map.shown {
        *lens = Lens::default();
        return;
    }
    let at = screen_point(&pointer, &ui_scale, &windows);
    let off_bar = at.is_some_and(|at| !BAR.contains(at));
    if buttons.just_pressed(MouseButton::Left) && off_bar && !map.pin_mode {
        lens.on = true;
    }
    if buttons.just_released(MouseButton::Left) {
        lens.on = false;
    }
    if lens.on
        && let Some(at) = at.filter(|_| off_bar)
    {
        lens.at = at;
    }
    let step = LENS_RATE * time.delta_secs();
    lens.alpha = if lens.on {
        (lens.alpha + step).min(1.0)
    } else {
        (lens.alpha - step).max(0.0)
    };
}

/// Lays the lens's content out about its point: the ground, the fog and the quests' icons with
/// their titles; moves it as the point moves within its sector, and lays it out again as it
/// leaves it.
#[expect(
    clippy::too_many_arguments,
    reason = "the lens, its pieces, the land explored and the quests"
)]
fn show_lens(
    mut commands: Commands,
    (map, mut lens): (Res<Map>, ResMut<Lens>),
    (images, assets, mut pictures): (Res<UiImages>, Res<AssetServer>, ResMut<Assets<Image>>),
    (minimaps, land, texts): (
        Res<crate::minimap::Minimaps>,
        Res<crate::explored::Land>,
        Option<Res<Texts>>,
    ),
    roots: Query<Entity, With<MapRoot>>,
    mut views: Placed<LensView, LensPlane>,
    mut planes: Placed<LensPlane, LensView>,
    (live, seek): (Option<NonSend<crate::scripts::Live>>, crate::compass::Seek),
    dungeons: Option<Res<crate::daynight::Dungeons>>,
) {
    if lens.alpha <= 0.0 {
        for (view, _) in &views {
            commands.entity(view).despawn();
        }
        lens.laid = None;
        return;
    }
    let Some(root) = roots.iter().next() else {
        return;
    };
    let point = iso_of(lens.at + map.shown_scroll());
    let world = crate::minimap::world(point);
    let sector = (
        (world.x / (64.0 * crate::iso::CELL)).floor(),
        (world.y / (64.0 * crate::iso::CELL)).floor(),
    );
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a sector of the world, within its 128"
    )]
    let sector = (sector.0 as i32, sector.1 as i32);
    let rect = lens_view(lens.alpha);
    let (view, plane) = match (views.single_mut(), lens.laid) {
        (Ok((view, mut node)), Some((_, laid))) if laid == sector => {
            node.left = Val::Px(rect.min.x);
            node.top = Val::Px(rect.min.y);
            node.width = Val::Px(rect.width());
            node.height = Val::Px(rect.height());
            (view, None)
        }
        _ => {
            for (view, _) in &views {
                commands.entity(view).despawn();
            }
            let mut node = bar::placed(rect.min, rect.size());
            node.overflow = Overflow::clip();
            let view = commands
                .spawn((LensView, node, ZIndex(1), Pickable::IGNORE))
                .id();
            commands.entity(root).add_child(view);
            let plane = commands
                .spawn((
                    LensPlane,
                    bar::placed(Vec2::ZERO, bar::SCREEN),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(view).add_child(plane);
            // The world map's lens hides the hidden sectors, black, and strikes them from its list,
            // their fog and their quests' icons left out (`0x6CA81A`, #3479).
            let hides = dungeons.as_deref();
            crate::minimap::spawn(
                &mut commands,
                plane,
                (&minimaps, &assets),
                (point, Vec2::ZERO),
                (1.0, hides),
            );
            // The world map's lens forces its fog opaque, whatever `EXPLOREMAP` says (its call's
            // eighth argument, 1; `0x6CA84F`).
            crate::minimap::spawn_fog(
                &mut commands,
                plane,
                (&land, &mut pictures),
                (point, Vec2::ZERO),
                (true, hides),
            );
            if let Some(live) = live.as_deref() {
                quests_in_lens(
                    &mut commands,
                    plane,
                    (&images, &assets, texts.as_deref()),
                    (live, &seek, hides),
                    point,
                );
                places_in_lens(
                    &mut commands,
                    plane,
                    (&images, &assets),
                    (live.map_places(), &land, map.pin_world),
                    point,
                );
            }
            lens.laid = Some((point, sector));
            (view, Some(plane))
        }
    };
    let _ = view;
    // The plane at the point it was laid out for, less the view's corner.
    let laid = lens.laid.map_or(point, |(laid, _)| laid);
    let offset = (laid - point) / 12.0 - rect.min;
    match plane {
        Some(plane) => {
            commands
                .entity(plane)
                .insert(bar::placed(offset, bar::SCREEN));
        }
        None => {
            if let Ok((_, mut node)) = planes.single_mut() {
                node.left = Val::Px(offset.x);
                node.top = Val::Px(offset.y);
            }
        }
    }
}

/// The lens's places (`0x6CCBD0` at `0x6CF4E9`): the images of the kinds 1 to 4, the last two
/// green (`0xFF00FF00`), the others as they are, and how far about the lens's sector, in sectors,
/// it takes them (its 5 × 5 sectors).
const PLACE_IMAGES: [(u32, u32); 4] = [
    (125, 0xFFFF_FFFF),
    (126, 0xFFFF_FFFF),
    (139, 0xFF00_FF00),
    (138, 0xFF00_FF00),
];
const PLACES_REACH: i32 = 2;

/// The image and the colour of a lens's place of the kind `kind`, none but of 1 to 4.
fn place_image(kind: u8) -> Option<(u32, u32)> {
    PLACE_IMAGES.get(usize::from(kind).checked_sub(1)?).copied()
}

/// Whether the lens of the iso plane's point `point` takes a place at the cell `cell`: within its
/// sector's 5 × 5 sectors.
fn place_within(cell: (i32, i32), point: Vec2) -> bool {
    let world = crate::minimap::world(point);
    let sector = |x: f32| (x / (64.0 * crate::iso::CELL)).floor();
    let (x, y) = (sector(world.x), sector(world.y));
    #[expect(
        clippy::cast_precision_loss,
        reason = "a cell of the world, within its 8,192"
    )]
    let within =
        |cell: i32, of: f32| ((cell.div_euclid(64)) as f32 - of).abs() <= PLACES_REACH as f32;
    within(cell.0, x) && within(cell.1, y)
}

/// One explored script place as [`places_in_lens`] draws it: its cell and its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LensPlace {
    /// The place's cell.
    cell: (i32, i32),
    /// The `SetMapIcon` kind (1 to 4).
    kind: u8,
}

/// The explored places of `places` that [`places_in_lens`] draws about `point`.
pub(crate) fn visible_places(
    places: &[opensacred_rules::quests::MapPlace],
    land: &crate::explored::Land,
    point: Vec2,
) -> Vec<LensPlace> {
    places
        .iter()
        .filter(|place| {
            place_image(place.kind).is_some()
                && place_within(place.cell, point)
                && land.0.explored(place.cell)
        })
        .map(|place| LensPlace {
            cell: place.cell,
            kind: place.kind,
        })
        .collect()
}

/// Spawns the already-filtered `visible` places and optional `pin` into `plane` about `point`.
pub(crate) fn spawn_places_in_lens(
    commands: &mut Commands,
    plane: Entity,
    (images, assets): (&UiImages, &AssetServer),
    (visible, pin): (&[LensPlace], Option<Vec2>),
    point: Vec2,
) {
    let screen_of = |world: Vec2| (crate::minimap::iso(world) - point) / 12.0 + bar::SCREEN / 2.0;
    for &place in visible {
        let Some((image, colour)) = place_image(place.kind) else {
            continue;
        };
        let screen = screen_of(crate::paths::centre(place.cell));
        let size = images.size(image);
        let (mut picture, node) =
            bar::piece(images, assets, image, screen - size / 2.0, Vec2::ZERO);
        picture.color = argb(colour);
        let child = commands.spawn((picture, node, Pickable::IGNORE)).id();
        commands.entity(plane).add_child(child);
    }
    let (Some(pin), Some(file)) = (pin, images.file(PUSHPIN)) else {
        return;
    };
    let screen = screen_of(pin);
    let mark = commands
        .spawn((
            ImageNode::new(crate::hud::image(assets, file.to_owned())),
            bar::placed(screen - Vec2::splat(PIN_MARK / 2.0), Vec2::splat(PIN_MARK)),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(plane).add_child(mark);
}

/// The places of `SetMapIcon` in the lens about the iso plane's point `point` (`0x6CCBD0`, #2932):
/// each whose cell the hero has explored (`0x638E60`), its kind's image at its own size about the
/// cell's middle, in its colour; then the pin, its picture 64 × 64 about its world point, explored
/// or not.
pub(crate) fn places_in_lens(
    commands: &mut Commands,
    plane: Entity,
    (images, assets): (&UiImages, &AssetServer),
    (places, land, pin): (
        &[opensacred_rules::quests::MapPlace],
        &crate::explored::Land,
        Option<Vec2>,
    ),
    point: Vec2,
) {
    let visible = visible_places(places, land, point);
    spawn_places_in_lens(commands, plane, (images, assets), (&visible, pin), point);
}

/// One quest entry as [`quests_in_lens`] lays it out: whether it is a main quest, how it stands,
/// its title text id and its compass's cell, in the lens's sectors' order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LensQuest {
    /// Whether the entry is a main quest (`Entry::main`).
    main: bool,
    /// How the entry stands.
    standing: Standing,
    /// The entry's title text id, if any.
    title: Option<u32>,
    /// The cell where the quest's icon stands.
    cell: (i32, i32),
}

/// The quests of the log whose compasses fall in the lens's sectors about `point`, ordered by
/// their sector's place in the lens's list and then the log's order (`0x497620`).
pub(crate) fn lens_quests(
    live: &crate::scripts::Live,
    seek: &crate::compass::Seek,
    hides: Option<&crate::daynight::Dungeons>,
    point: Vec2,
) -> Vec<LensQuest> {
    let quests = live.quests();
    let sectors: Vec<(i32, i32)> = crate::minimap::ground(point)
        .into_iter()
        .map(|(sector, _)| sector)
        .collect();
    let mut listed: Vec<(usize, LensQuest)> = Vec::new();
    for entry in quests.book() {
        let Some(at) = quests
            .compass(entry.quest)
            .and_then(|compass| seek.shown_at(live, entry.quest, compass))
        else {
            continue;
        };
        let cell = crate::paths::cell_of(at.x, at.y);
        let sector = (cell.0.div_euclid(64), cell.1.div_euclid(64));
        if hides.is_some_and(|dungeons| dungeons.hides(sector)) {
            continue;
        }
        let Some(place) = sectors.iter().position(|&listed| listed == sector) else {
            continue;
        };
        listed.push((
            place,
            LensQuest {
                main: entry.main(),
                standing: entry.standing,
                title: entry.title,
                cell,
            },
        ));
    }
    listed.sort_by_key(|&(place, _)| place);
    listed.into_iter().map(|(_, quest)| quest).collect()
}

/// Spawns the laid-out icons and titles for `listed` ([`lens_quests`]) into `plane` about `point`.
pub(crate) fn spawn_quests_in_lens(
    commands: &mut Commands,
    plane: Entity,
    (images, assets, texts): (&UiImages, &AssetServer, Option<&Texts>),
    listed: &[LensQuest],
    point: Vec2,
) {
    let corners: Vec<Vec2> = listed
        .iter()
        .map(|entry| {
            let middle = crate::paths::centre(entry.cell);
            let screen = (crate::minimap::iso(middle) - point) / 12.0 + bar::SCREEN / 2.0;
            screen - Vec2::splat(QUEST_BOX / 2.0)
        })
        .collect();
    let sizes = vec![Vec2::splat(QUEST_BOX); corners.len()];
    let order: Vec<usize> = (0..corners.len()).collect();
    let laid = crate::labels::lay_out_in(&order, &corners, &sizes);
    for (entry, laid) in listed.iter().zip(laid) {
        let Some(laid) = laid else {
            continue;
        };
        let (image, colour) = icon_for(entry.main, entry.standing);
        let (mut picture, node) = bar::piece(images, assets, image, laid.min, Vec2::ZERO);
        picture.color = argb(colour);
        let child = commands.spawn((picture, node, Pickable::IGNORE)).id();
        commands.entity(plane).add_child(child);
        let Some(title) = entry.title else {
            continue;
        };
        let title = texts
            .and_then(|texts| texts.id(title))
            .map_or_else(|| title.to_string(), crate::talk::shown_text);
        let colour = if entry.standing == Standing::Entered {
            TITLE_RUNS
        } else {
            TITLE_ENDED
        };
        let label = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(laid.max.x + TITLE_FROM_BOX - TITLE_PAD),
                    top: Val::Px(laid.min.y),
                    padding: UiRect {
                        left: Val::Px(TITLE_PAD),
                        right: Val::Px(TITLE_PAD),
                        top: Val::Px(0.0),
                        bottom: Val::Px(TITLE_FOOT),
                    },
                    ..default()
                },
                BackgroundColor(argb(TIP_GROUND)),
                Pickable::IGNORE,
            ))
            .with_child((
                Text::new(title),
                TextFont {
                    font: assets.load_tracked(MENU_FONT).into(),
                    font_size: FontSize::Px(TIP_SIZE),
                    ..default()
                },
                TextColor(argb(colour)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(plane).add_child(label);
    }
}

/// The quests' icons and titles in the lens about the iso plane's point `point`, at their
/// compasses' cells ([`lens_quests`], [`spawn_quests_in_lens`]): the log's entries whose cell lies
/// in one of the lens's sectors, sector by sector in the order of their list and each sector's in
/// the log's order (**hypothesis** for the list's order, `minimap::ground`'s); their icons' boxes
/// laid out not to overlap by the labels' layout, an icon of no free place left out with its title
/// ([`QUEST_BOX`], #3107); each icon at its own size from its laid box's top left in its colour,
/// its title beside the box in the font 2 over grey, white for a quest that runs and grey for one
/// ended, free to overlap; none in a hidden sector where `hides` names the dungeons whose hidden
/// sectors the lens strikes from its list (the world map's, #3479).
pub(crate) fn quests_in_lens(
    commands: &mut Commands,
    plane: Entity,
    (images, assets, texts): (&UiImages, &AssetServer, Option<&Texts>),
    (live, seek, hides): (
        &crate::scripts::Live,
        &crate::compass::Seek,
        Option<&crate::daynight::Dungeons>,
    ),
    point: Vec2,
) {
    let listed = lens_quests(live, seek, hides, point);
    spawn_quests_in_lens(commands, plane, (images, assets, texts), &listed, point);
}

/// The map's container, its pictures' and its markers' that its scroll moves, the hero's cross,
/// and the tooltip.
#[derive(Component)]
struct MapRoot;
#[derive(Component)]
struct Scrolled;
#[derive(Component)]
struct Cross;
#[derive(Component)]
struct MapTip;
/// A quest's icon, by its quest.
#[derive(Component)]
struct QuestIcon(u32);

/// The picture of the map's row `row` and column `column`.
fn tile(row: u8, column: u8) -> String {
    if row < UNDERWORLD_ROWS {
        format!("ui_worldmapuw{row}{column}")
    } else {
        format!("ui_worldmapx{}{column}", row - UNDERWORLD_ROWS)
    }
}

/// The pictures of the map, for `UiImages` to find.
pub(crate) fn tiles() -> Vec<String> {
    (0..ROWS)
        .flat_map(|row| (0..COLUMNS).map(move |column| tile(row, column)))
        .collect()
}

/// The map's pixel of the world point `at` (`0x6CB3B0`).
pub fn pixel(at: Vec2) -> Vec2 {
    crate::minimap::iso(at) * SCALE + OFFSET
}

/// The scroll held within the map.
fn clamped(scroll: Vec2) -> Vec2 {
    scroll.clamp(Vec2::ZERO, SIZE - bar::SCREEN)
}

/// The edge or the corner of the screen at the point `at` (`0x6CA042`–`0x6CA0BE`): the left at x
/// below 1, the right at x above 1022, the top at y below 1 and the bottom at y above 766, the
/// corners where both hold; none within.
fn edge_at(at: Vec2) -> Option<crate::cursors::Edge> {
    use crate::cursors::Edge;
    let left = at.x < EDGE;
    let right = at.x > bar::SCREEN.x - 2.0 * EDGE;
    let top = at.y < EDGE;
    let bottom = at.y > bar::SCREEN.y - 2.0 * EDGE;
    Some(match (left, right, top, bottom) {
        (true, _, true, _) => Edge::NorthWest,
        (_, true, true, _) => Edge::NorthEast,
        (true, _, _, true) => Edge::SouthWest,
        (_, true, _, true) => Edge::SouthEast,
        (_, _, true, _) => Edge::North,
        (_, _, _, true) => Edge::South,
        (true, ..) => Edge::West,
        (_, true, ..) => Edge::East,
        _ => return None,
    })
}

/// The scroll of the pointer at `at`, off the bar, at the screen's edges: 4 pixels a frame toward
/// each edge it is at.
fn edge_scroll(at: Vec2) -> Vec2 {
    if BAR.contains(at) {
        return Vec2::ZERO;
    }
    let along = |value: f32, size: f32| {
        if value < EDGE {
            -EDGE_STEP
        } else if value > size - 2.0 * EDGE {
            EDGE_STEP
        } else {
            0.0
        }
    };
    Vec2::new(along(at.x, bar::SCREEN.x), along(at.y, bar::SCREEN.y))
}

/// A quest's icon and colour by whether it is a main quest and how it stands
/// (`0x4974B0`, `0x4972E0`).
fn icon_for(main: bool, standing: Standing) -> (u32, u32) {
    let image = if main { MAIN_ICON } else { SIDE_ICON };
    let colour = match (standing, main) {
        (Standing::Entered, true) => MAIN_RUNS,
        (Standing::Entered, false) => SIDE_RUNS,
        (Standing::Won, _) => WON,
        (Standing::Lost, _) => LOST,
    };
    (image, colour)
}

/// A quest's icon and colour by its entry ([`icon_for`]).
fn icon(entry: &Entry) -> (u32, u32) {
    icon_for(entry.main(), entry.standing)
}

/// The side of an icon's square, twice a third of its image's width (`0x6C9A60`).
fn icon_side(width: f32) -> f32 {
    2.0 * (width / 3.0).floor()
}

/// The pieces of the window's frame about [`FRAMED`] (`0x725870`), by `size` of an image.
fn frame(size: impl Fn(u32) -> Vec2) -> Vec<(u32, Vec2)> {
    let rect = FRAMED;
    let corner = size(CORNERS[0]);
    let mut pieces = vec![
        (CORNERS[0], rect.min - corner),
        (CORNERS[1], Vec2::new(rect.max.x, rect.min.y - corner.y)),
        (
            CORNERS[2],
            Vec2::new(rect.min.x - size(CORNERS[2]).x, rect.max.y),
        ),
        (CORNERS[3], rect.max),
    ];
    let (top, bottom) = (size(TOP_EDGE), size(BOTTOM_EDGE));
    for i in 0..times(rect.width(), top.x) {
        let i = f32::from(i);
        pieces.push((
            TOP_EDGE,
            Vec2::new(rect.min.x + top.x * i, rect.min.y - corner.y),
        ));
        pieces.push((
            BOTTOM_EDGE,
            Vec2::new(rect.min.x + bottom.x * i, rect.max.y + BOTTOM_BELOW),
        ));
    }
    let (left, right) = (size(LEFT_EDGE), size(RIGHT_EDGE));
    for i in 0..times(rect.height() + corner.y, left.y).saturating_sub(1) {
        let i = f32::from(i);
        pieces.push((
            LEFT_EDGE,
            Vec2::new(rect.min.x - corner.x, rect.min.y + left.y * i),
        ));
        pieces.push((
            RIGHT_EDGE,
            Vec2::new(rect.max.x + RIGHT_BESIDE, rect.min.y + right.y * i),
        ));
    }
    pieces
}

/// The whole times `step` goes into `length`.
fn times(length: f32, step: f32) -> u16 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a frame's pieces along a side, a few dozen"
    )]
    let times = (length / step).floor().max(0.0) as u16;
    times
}

/// `M` shows and hides the map, the bar's map button (`UI_TB_MAP`) shows it, and its close button
/// and Esc hide it; its show pauses the game and hides the inventory and the book, its hide goes
/// on.
fn toggle(
    mut keys: crate::controls::KeysMut,
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    mut map: ResMut<Map>,
    (mut inventory, mut book): (
        ResMut<crate::inventory::Shown>,
        ResMut<crate::quest_book::Book>,
    ),
    (heroes, mut sounds): (
        Query<&GlobalTransform, With<crate::hero::Body>>,
        MessageWriter<crate::sfx::Play>,
    ),
    (mut still, mut next): (ResMut<Still>, ResMut<NextState<Play>>),
) {
    let clicked = !map.shown
        && buttons.just_pressed(MouseButton::Left)
        && screen_point(&pointer, &ui_scale, &windows).is_some_and(|at| {
            let (_, corner) = bar::MAP_BUTTON;
            Rect::from_corners(corner, corner + Vec2::splat(BUTTON)).contains(at)
        });
    if clicked {
        // The button's click; the map's show and hide play nothing, the inventory and the book
        // hiding under it in silence (seen, #1767).
        crate::inventory::play(&mut sounds, crate::inventory::CLICK);
    }
    let pressed = keys.take(crate::controls::Action::WorldMap) || clicked;
    let escaped = map.shown && keys.take(crate::controls::Action::Back);
    let closed = map.shown
        && buttons.just_pressed(MouseButton::Left)
        && screen_point(&pointer, &ui_scale, &windows).is_some_and(|at| {
            let corner = CLOSE_BUTTON.1;
            Rect::from_corners(corner, corner + Vec2::splat(BUTTON)).contains(at)
        });
    if closed {
        // The close button's click (seen, #1671).
        crate::inventory::play(&mut sounds, crate::inventory::CLICK);
    }
    if !(pressed || escaped || closed) {
        return;
    }
    map.shown = !map.shown;
    map.pin_mode = false;
    if map.shown {
        // The hero at the screen's middle (**hypothesis**: the show centres it).
        if let Some(hero) = heroes.iter().next() {
            let at = pixel(hero.translation().xz());
            map.scroll = clamped(at - bar::SCREEN / 2.0);
        }
        inventory.0 = false;
        book.shown = false;
        still.0 = true;
        next.set(Play::Paused);
    } else {
        next.set(Play::Running);
    }
    info!("world map: {}", if map.shown { "shown" } else { "hidden" });
}

/// The edges' scroll and the right button's drag.
fn scroll(
    mut map: ResMut<Map>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
) {
    if !map.shown {
        return;
    }
    let Some(at) = screen_point(&pointer, &ui_scale, &windows) else {
        return;
    };
    // The edges scroll while no button is held, neither in the pin's mode (`0x6C9F60`); off
    // the bar their arrow shows, which a button held leaves as it was (`0x6CA0C4`).
    let step = if map.pin_mode {
        Vec2::ZERO
    } else if buttons.pressed(MouseButton::Right) {
        -motion.delta / ui_scale.0.max(0.01)
    } else if buttons.pressed(MouseButton::Left) {
        Vec2::ZERO
    } else {
        let edge = edge_at(at).filter(|_| !BAR.contains(at));
        if map.edge != edge {
            map.edge = edge;
        }
        edge_scroll(at)
    };
    if step != Vec2::ZERO {
        map.scroll = clamped(map.scroll + step);
    }
}

/// Makes the map as it shows and takes it away as it hides.
fn show(
    mut commands: Commands,
    map: Res<Map>,
    (images, assets): (Res<UiImages>, Res<AssetServer>),
    roots: Query<Entity, With<MapRoot>>,
) {
    if !map.is_changed() || map.shown == !roots.is_empty() {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    if !map.shown {
        return;
    }
    let root = commands
        .spawn((
            MapRoot,
            crate::cinema::Interface,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Px(0.0),
                margin: UiRect::left(Val::Px(-bar::SCREEN.x / 2.0)),
                width: Val::Px(bar::SCREEN.x),
                height: Val::Px(bar::SCREEN.y),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::BLACK),
            GlobalZIndex(3),
            Pickable::IGNORE,
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    let scrolled = commands
        .spawn((
            Scrolled,
            bar::placed(-map.shown_scroll(), SIZE),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(scrolled);
    for row in 0..ROWS {
        for column in 0..COLUMNS {
            let Some(file) = images.file(&tile(row, column)) else {
                continue;
            };
            let at = TILE * Vec2::new(f32::from(column), f32::from(row));
            let child = commands
                .spawn((
                    ImageNode::new(crate::hud::image(&assets, file.to_owned())),
                    bar::placed(at, Vec2::splat(TILE)),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(scrolled).add_child(child);
        }
    }
    // The hero's cross, its two diagonals turned about its middle.
    let cross = commands
        .spawn((
            Cross,
            bar::placed(Vec2::ZERO, Vec2::splat(CROSS)),
            // The hero and the quests over the frontier's dots (`0x6C9520` after `0x6C8800`).
            ZIndex(1),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(scrolled).add_child(cross);
    let diagonal = CROSS * std::f32::consts::SQRT_2;
    for turn in [std::f32::consts::FRAC_PI_4, -std::f32::consts::FRAC_PI_4] {
        let line = commands
            .spawn((
                bar::placed(
                    Vec2::new((CROSS - diagonal) / 2.0, CROSS / 2.0 - 0.5),
                    Vec2::new(diagonal, 1.0),
                ),
                UiTransform::from_rotation(Rot2::radians(turn)),
                BackgroundColor(Color::WHITE),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(cross).add_child(line);
    }
    // The black edge, the frame, the ornament and the buttons, over the map.
    let fade = |to: fn(Vec<ColorStop>) -> LinearGradient| {
        BackgroundGradient::from(to(vec![
            ColorStop::new(Color::BLACK, Val::Px(0.0)),
            ColorStop::new(Color::NONE, Val::Px(FADE)),
        ]))
    };
    for (rect, to) in [
        (
            Rect::new(0.0, 0.0, bar::SCREEN.x, FADE),
            LinearGradient::to_bottom as fn(_) -> _,
        ),
        (
            Rect::new(0.0, bar::SCREEN.y - FADE, bar::SCREEN.x, bar::SCREEN.y),
            LinearGradient::to_top,
        ),
        (
            Rect::new(0.0, 0.0, FADE, bar::SCREEN.y),
            LinearGradient::to_right,
        ),
        (
            Rect::new(bar::SCREEN.x - FADE, 0.0, bar::SCREEN.x, bar::SCREEN.y),
            LinearGradient::to_left,
        ),
    ] {
        let band = commands
            .spawn((
                bar::placed(rect.min, rect.size()),
                fade(to),
                ZIndex(2),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(root).add_child(band);
    }
    let pieces = frame(|index| images.size(index))
        .into_iter()
        .chain(ORNAMENT);
    for (index, at) in pieces {
        let child = commands
            .spawn((
                bar::piece(&images, &assets, index, at, Vec2::ZERO),
                ZIndex(2),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(root).add_child(child);
    }
    // The two buttons, which glow under the pointer (`0x731F00`, #2933).
    for (button, (index, at)) in [
        (MapButton::Pin, PIN_BUTTON),
        (MapButton::Close, CLOSE_BUTTON),
    ] {
        let child = commands
            .spawn((
                button,
                bar::piece(&images, &assets, index, at, Vec2::ZERO),
                ZIndex(2),
                crate::control_glow::Glows,
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(root).add_child(child);
    }
}

/// A button of the map's bar.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum MapButton {
    Pin,
    Close,
}

impl MapButton {
    /// Its corner and its tooltip's text.
    fn place(self) -> (Vec2, &'static str) {
        match self {
            Self::Pin => (PIN_BUTTON.1, PIN_TIP),
            Self::Close => (CLOSE_BUTTON.1, CLOSE_TIP),
        }
    }

    /// The button under the point `at` of the original's screen.
    fn at(at: Vec2) -> Option<Self> {
        [Self::Pin, Self::Close].into_iter().find(|button| {
            let corner = button.place().0;
            Rect::from_corners(corner, corner + Vec2::splat(BUTTON)).contains(at)
        })
    }
}

/// The pin's button pressed, its second image, while the pin's mode holds (seen, #2933).
fn press_pin(
    map: Res<Map>,
    images: Res<UiImages>,
    mut buttons: Query<(&MapButton, &mut ImageNode)>,
) {
    let index = if map.pin_mode {
        PIN_PRESSED
    } else {
        PIN_BUTTON.0
    };
    let Some((_, rect)) = images.part(index) else {
        return;
    };
    for (button, mut picture) in &mut buttons {
        if *button == MapButton::Pin && picture.rect != Some(rect) {
            picture.rect = Some(rect);
        }
    }
}

/// The buttons' tooltips (`UI_TOOLTIP_MAP1`, `UI_TOOLTIP_MAP2`) as the pointer rests on one, each
/// centred 20 above its top's middle over the map, taken away as it leaves or the map hides.
fn button_tips(
    mut commands: Commands,
    map: Res<Map>,
    time: Res<Time<Real>>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (assets, texts): (Res<AssetServer>, Option<Res<Texts>>),
    parents: Query<&ChildOf>,
    (mut rest, mut shown): (Local<crate::tooltip::Rest>, Local<Option<Entity>>),
) {
    let over = screen_point(&pointer, &ui_scale, &windows)
        .filter(|_| map.shown)
        .and_then(MapButton::at);
    let number = over.map(|button| match button {
        MapButton::Pin => 0,
        MapButton::Close => 1,
    });
    let (gone, due) = rest.step(number, time.elapsed_secs());
    if gone && let Some(panel) = shown.take() {
        let root = parents.get(panel).map_or(panel, ChildOf::parent);
        commands.entity(root).despawn();
    }
    let (Some(button), Some(_)) = (over, due) else {
        return;
    };
    let (corner, name) = button.place();
    let text = texts
        .as_deref()
        .and_then(|texts| texts.named(name))
        .unwrap_or(name);
    let centre = Vec2::new(corner.x + BUTTON / 2.0, corner.y - TIP_ABOVE);
    *shown = Some(crate::tooltip::spawn_tip_in(
        &mut commands,
        &assets,
        (text, centre),
        crate::tooltip::Frame::OverMap,
    ));
}

/// The map's pictures' container, the hero's cross and the quests' icons, apart.
type ScrolledNodes<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static mut Node),
    (With<Scrolled>, Without<Cross>, Without<QuestIcon>),
>;
type CrossNodes<'w, 's> =
    Query<'w, 's, &'static mut Node, (With<Cross>, Without<Scrolled>, Without<QuestIcon>)>;
type IconNodes<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static QuestIcon,
        &'static mut Node,
        &'static mut ImageNode,
    ),
    (Without<Scrolled>, Without<Cross>),
>;

/// Moves the map by its scroll, the hero's cross to the hero, and the quests' icons to their
/// compasses' cells.
#[expect(
    clippy::too_many_arguments,
    reason = "the map, its pieces, the hero, the quests and their places"
)]
fn follow(
    mut commands: Commands,
    map: Res<Map>,
    (images, assets): (Res<UiImages>, Res<AssetServer>),
    mut scrolled: ScrolledNodes,
    mut crosses: CrossNodes,
    mut icons: IconNodes,
    heroes: Query<&GlobalTransform, With<crate::hero::Body>>,
    (live, seek): (Option<NonSend<crate::scripts::Live>>, crate::compass::Seek),
) {
    if !map.shown {
        return;
    }
    let Ok((container, mut node)) = scrolled.single_mut() else {
        return;
    };
    node.left = Val::Px(-map.shown_scroll().x);
    node.top = Val::Px(-map.shown_scroll().y);
    if let (Some(hero), Ok(mut cross)) = (heroes.iter().next(), crosses.single_mut()) {
        let at = pixel(hero.translation().xz()) - Vec2::splat(CROSS / 2.0);
        cross.left = Val::Px(at.x);
        cross.top = Val::Px(at.y);
    }
    let Some(live) = live else {
        return;
    };
    let quests = live.quests();
    let mut shown = Vec::new();
    for entry in quests.book() {
        let Some(at) = quests
            .compass(entry.quest)
            .and_then(|compass| seek.shown_at(&live, entry.quest, compass))
        else {
            continue;
        };
        // The compass's cell, its middle (`0x497540`), the way into a hidden sector for a target
        // there (#3419).
        let middle = crate::paths::centre(crate::paths::cell_of(at.x, at.y));
        let (image, colour) = icon(entry);
        let side = icon_side(images.size(image).x);
        let corner = pixel(middle) - Vec2::splat(side / 2.0);
        shown.push(entry.quest);
        match icons.iter_mut().find(|(_, icon, ..)| icon.0 == entry.quest) {
            Some((_, _, mut node, mut picture)) => {
                node.left = Val::Px(corner.x);
                node.top = Val::Px(corner.y);
                picture.color = argb(colour);
            }
            None => {
                let (mut picture, mut node) =
                    bar::piece(&images, &assets, image, corner, Vec2::ZERO);
                node.width = Val::Px(side);
                node.height = Val::Px(side);
                picture.color = argb(colour);
                picture.image_mode = NodeImageMode::Stretch;
                let child = commands
                    .spawn((
                        QuestIcon(entry.quest),
                        picture,
                        node,
                        ZIndex(1),
                        Pickable::IGNORE,
                    ))
                    .id();
                commands.entity(container).add_child(child);
            }
        }
    }
    for (entity, icon, ..) in &icons {
        if !shown.contains(&icon.0) {
            commands.entity(entity).despawn();
        }
    }
}

/// The titles of the quests whose icons lie under the pointer, at its right (`0x6C9F60`); none
/// while the lens, drawn after them, shows.
fn tooltip(
    mut commands: Commands,
    (map, lens): (Res<Map>, Res<Lens>),
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (assets, texts): (Res<AssetServer>, Option<Res<Texts>>),
    (icons, live): (
        Query<(&QuestIcon, &Node)>,
        Option<NonSend<crate::scripts::Live>>,
    ),
    (roots, tips): (Query<Entity, With<MapRoot>>, Query<Entity, With<MapTip>>),
    mut was: Local<Vec<u32>>,
) {
    let at = (map.shown && lens.alpha <= 0.0)
        .then(|| screen_point(&pointer, &ui_scale, &windows))
        .flatten();
    let under: Vec<u32> = at
        .map(|at| {
            icons
                .iter()
                .filter(|(_, node)| {
                    let (Val::Px(left), Val::Px(top), Val::Px(side)) =
                        (node.left, node.top, node.width)
                    else {
                        return false;
                    };
                    let middle =
                        Vec2::new(left, top) + Vec2::splat(side / 2.0) - map.shown_scroll();
                    (middle - at).abs().max_element() <= TIP_BOX / 2.0
                })
                .map(|(icon, _)| icon.0)
                .collect()
        })
        .unwrap_or_default();
    if *was == under && (under.is_empty() || !tips.is_empty()) {
        if let (Some(at), Some(tip)) = (at, tips.iter().next()) {
            commands.entity(tip).insert(tip_node(at));
        }
        return;
    }
    *was = under.clone();
    for tip in &tips {
        commands.entity(tip).despawn();
    }
    let (Some(at), Some(root), Some(live)) = (at, roots.iter().next(), live) else {
        return;
    };
    let titles: Vec<String> = live
        .quests()
        .book()
        .iter()
        .filter(|entry| under.contains(&entry.quest))
        .filter_map(|entry| entry.title)
        .map(|id| {
            texts
                .as_deref()
                .and_then(|texts| texts.id(id))
                .map_or_else(|| id.to_string(), crate::talk::shown_text)
        })
        .collect();
    if titles.is_empty() {
        return;
    }
    let tip = commands
        .spawn((
            MapTip,
            tip_node(at),
            ZIndex(3),
            BackgroundColor(argb(TIP_GROUND)),
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(titles.join("\n")),
            TextFont {
                font: assets.load_tracked(MENU_FONT).into(),
                font_size: FontSize::Px(TIP_SIZE),
                ..default()
            },
            TextColor(Color::WHITE),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(tip);
}

/// The tooltip's node at the pointer `at`.
fn tip_node(at: Vec2) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(at.x + TIP_RIGHT),
        top: Val::Px(at.y),
        padding: UiRect::all(Val::Px(TIP_INSET)),
        ..default()
    }
}

/// Whether the map hides: the world takes the pointer while it does not show.
fn hidden(map: Res<Map>) -> bool {
    !map.shown
}

/// A new game's map, hidden.
fn reset(mut map: ResMut<Map>) {
    *map = Map::default();
}

/// Drops cached world-map place-name images on leaving a game.
fn clear_names(mut names: ResMut<Names>) {
    names.written.clear();
}

/// The world map.
pub struct WorldMapPlugin;

impl Plugin for WorldMapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Map>()
            .init_resource::<Lens>()
            .init_resource::<Names>()
            .hold_control(hidden)
            .add_systems(OnEnter(AppState::InGame), reset)
            .add_systems(OnExit(AppState::InGame), clear_names)
            .add_systems(
                PreUpdate,
                toggle
                    .after(InputSystems)
                    .after(crate::console::keys)
                    .before(crate::quest_book::toggle)
                    .before(crate::inventory::toggle)
                    .run_if(in_state(AppState::InGame))
                    .run_if(crate::cinema::free),
            )
            .add_systems(
                Update,
                (
                    place_pin,
                    scroll,
                    show,
                    show_layers,
                    follow,
                    show_pin,
                    press_pin,
                    tooltip,
                    button_tips,
                    hold_lens,
                    show_lens,
                    lens_marks,
                )
                    .chain()
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_edges_arrows_are_the_screens_edges_and_corners() {
        use crate::cursors::Edge;
        let at = |x: f32, y: f32| edge_at(Vec2::new(x, y));
        assert_eq!(at(0.0, 0.0), Some(Edge::NorthWest));
        assert_eq!(at(1023.0, 0.5), Some(Edge::NorthEast));
        assert_eq!(at(0.0, 767.0), Some(Edge::SouthWest));
        assert_eq!(at(1023.0, 767.0), Some(Edge::SouthEast));
        assert_eq!(at(512.0, 0.0), Some(Edge::North));
        assert_eq!(at(512.0, 767.0), Some(Edge::South));
        assert_eq!(at(0.0, 384.0), Some(Edge::West));
        assert_eq!(at(1023.0, 384.0), Some(Edge::East));
        // Within a pixel of the edge's, none: x 1 to 1022, y 1 to 766.
        assert_eq!(at(1.0, 1.0), None);
        assert_eq!(at(1022.0, 766.0), None);
        assert_eq!(at(512.0, 384.0), None);
    }

    #[test]
    fn the_maps_pictures_put_the_underworld_above_ancaria() {
        let tiles = tiles();
        assert_eq!(tiles.len(), 88);
        assert_eq!(tiles[0], "ui_worldmapuw00");
        assert_eq!(tiles[23], "ui_worldmapuw27");
        assert_eq!(tiles[24], "ui_worldmapx00");
        assert_eq!(tiles[87], "ui_worldmapx77");
    }

    /// The Seraphim's start, the cell (3241, 2511), at the map's pixel that the original's frame
    /// shows at the screen's middle with the map scrolled to it.
    #[test]
    fn a_world_point_falls_on_its_maps_pixel() {
        let middle = crate::paths::centre((3241, 2511));
        let at = pixel(middle);
        assert!((at - Vec2::new(1_279.7, 1_872.2)).length() < 0.5, "{at}");
        assert_eq!(clamped(Vec2::new(-5.0, 3_000.0)), Vec2::new(0.0, 2_048.0));
    }

    #[test]
    fn the_edges_scroll_off_the_bar() {
        assert_eq!(edge_scroll(Vec2::new(0.0, 300.0)), Vec2::new(-4.0, 0.0));
        assert_eq!(edge_scroll(Vec2::new(1_023.0, 767.0)), Vec2::new(4.0, 4.0));
        assert_eq!(edge_scroll(Vec2::new(500.0, 300.0)), Vec2::ZERO);
        assert_eq!(edge_scroll(Vec2::new(500.0, 700.0)), Vec2::ZERO);
    }

    #[test]
    fn a_quests_icon_is_a_third_of_its_width_twice_over() {
        assert_eq!((icon_side(22.0), icon_side(14.0)), (14.0, 8.0));
        let mut side = Entry {
            quest: 150,
            ..Entry::default()
        };
        assert_eq!(icon(&side), (SIDE_ICON, SIDE_RUNS));
        side.standing = Standing::Won;
        assert_eq!(icon(&side).1, WON);
        let main = Entry {
            quest: 1,
            standing: Standing::Lost,
            ..Entry::default()
        };
        assert_eq!(icon(&main), (MAIN_ICON, LOST));
    }

    #[test]
    fn the_frame_stands_about_its_rectangle() {
        let size = |index: u32| match index {
            310 => Vec2::new(41.0, 32.0),
            311 => Vec2::new(32.0, 44.0),
            312 => Vec2::new(24.0, 32.0),
            313 => Vec2::new(32.0, 30.0),
            318 => Vec2::new(41.0, 44.0),
            319 => Vec2::new(39.0, 44.0),
            _ => Vec2::new(41.0, 42.0),
        };
        let pieces = frame(size);
        assert_eq!(pieces[0], (318, Vec2::new(7.0, 4.0)));
        assert_eq!(pieces[3], (321, Vec2::new(976.0, 720.0)));
        // 29 across, top and bottom, and (672 + 44) / 32 − 1 = 21 down each side.
        assert_eq!(pieces.len(), 4 + 2 * 29 + 2 * 21);
        assert!(pieces.contains(&(313, Vec2::new(48.0, 732.0))));
        assert!(pieces.contains(&(312, Vec2::new(991.0, 48.0))));
    }
}
