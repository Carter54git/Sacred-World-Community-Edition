//! The world map (#1561; docs/re/maps.md; `cUI_Megamap`, `UI_WND_MEGAMAP`): `M` shows and hides
//! it, the bar's map button shows it, and its close button and Esc hide it; it pauses the game
//! while it shows (a single player's, `0x6C7BB0`), and its show hides the inventory and the quest
//! book. It is laid out on the original's 1024 × 768 screen centred along the window's width, as
//! the bar is (`bar`).
//!
//! The map of 2,048 × 2,816 pixels, the Underworld's three rows of 256 × 256 pictures above
//! Ancaria's eight (`ui_worldMapUW<row><column>`, `ui_worldMapX<row><column>`), shown from its
//! scroll, which its show puts so that the hero stands at the screen's middle (or the dungeon's
//! overworld entrance when inside a hidden sector; docs/decisions/interface.md, "World map centres
//! on dungeon entrance in hidden sectors"); the pointer at the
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
/// and the close button (232).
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
/// The tooltip: the titles in the font 2, Carolingia 12, at the pointer's right (or flipped left
/// near the right edge, 3 pixels lower), over grey at half its alpha (`cUI_Megamap::render`,
/// `0x6C9F60` at `0x6CA516`–`0x6CA602`; docs/re/maps.md, "The render (`0x6C9F60`)").
const TIP_RIGHT: f32 = 34.0;
const TIP_FLIP_DROP: f32 = 3.0;
const TIP_SIZE: f32 = 18.0;
const TIP_GROUND: u32 = 0x7F7F_7F7F;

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
    /// The last non-hidden world point where the hero stood during this game, used as a fallback
    /// when the hero stands in a hidden sector with no reachable exit or entrance trigger
    /// (docs/decisions/interface.md, "World map centres on dungeon entrance in hidden sectors").
    last_overworld: Option<Vec2>,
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

/// The portal icon image (125, `UI_MAP_TELEPORTER`, 32 × 32 about each visited portal's cell;
/// `0x6C8A40`, `0x6C92C0`; docs/decisions/interface.md, "Underworld portals shown on the world
/// map").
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

/// Computes the world map's frontier sectors (`0x6331D0`, `0x6333F0`), excluding dungeon sectors
/// (`0x622E20`) and non-existent neighbour sectors when `world.ron` data is loaded.
fn map_frontier(
    sectors: &opensacred_rules::explored::Sectors,
    data: Option<&crate::game::Data>,
    dungeons: Option<&crate::daynight::Dungeons>,
) -> Vec<((u16, u16), u8)> {
    let mut existing = std::collections::HashSet::new();
    let mut data_dungeons = std::collections::HashSet::new();
    if let Some(data) = data {
        for entry in &data.0.world.sectors {
            if let (Ok(x), Ok(y)) = (u16::try_from(entry.x), u16::try_from(entry.y)) {
                existing.insert((x, y));
                if entry.dungeon {
                    data_dungeons.insert((x, y));
                }
            }
        }
    }
    let has_world = data.is_some();
    sectors.frontier_filtered(
        |s| {
            dungeons.is_some_and(|d| d.sector((u32::from(s.0), u32::from(s.1))))
                || data_dungeons.contains(&s)
        },
        |s| !has_world || existing.contains(&s),
    )
}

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
    live: Option<Res<crate::scripts::ScriptState>>,
    (data, dungeons): (
        Option<Res<crate::game::Data>>,
        Option<Res<crate::daynight::Dungeons>>,
    ),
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
        names.font = crate::files::read(crate::files::path(crate::game::FONT))
            .inspect_err(|e| warn!("world map: no font for the places' names: {e}"))
            .ok();
    }
    let ink = names.ink.get_or_insert_with(|| {
        let file = images.file(INK)?;
        crate::place_names::Ink::read(file)
            .inspect_err(|e| warn!("world map: no ink for the places' names: {e}"))
            .ok()
    });
    let places = live.as_deref().map(crate::scripts::ScriptState::map_names);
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
    for portal in opensacred_rules::portals::all() {
        let cell = portal.destination;
        let sector = (
            u16::try_from(cell.0 / 64).unwrap_or(u16::MAX),
            u16::try_from(cell.1 / 64).unwrap_or(u16::MAX),
        );
        if sectors.visited(sector) {
            let (image, _) = bar::piece(&images, &assets, PORTAL, Vec2::ZERO, Vec2::ZERO);
            icon(&mut commands, image, cell_pixel(cell));
        }
    }
    for at in frontier_dots(&map_frontier(
        &sectors,
        data.as_deref(),
        dungeons.as_deref(),
    )) {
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
/// the pin's mark takes it away, elsewhere in the mode it ends the mode (`0x6C8140`;
/// docs/decisions/interface.md, "Unset world-map pin leaves marker 3 alone").
fn place_pin(
    mut map: ResMut<Map>,
    images: Res<UiImages>,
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
        Rect::from_corners(PIN_BUTTON.1, PIN_BUTTON.1 + images.size(PIN_BUTTON.0)).contains(at);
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

/// The pin's mark, its picture 64 × 64 about its place on the map (docs/decisions/interface.md,
/// "Unset world-map pin leaves marker 3 alone").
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
                    // Over the hero's cross (`ZIndex(1)`) and under the quests' icons (`ZIndex(3)`),
                    // matching `0x6C9F60`'s draw order (steps 4, 5, 6).
                    ZIndex(2),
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
    let marks = creatures.marks(laid, true, &mut classes);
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
    (live, seek): (
        Option<Res<crate::scripts::ScriptState>>,
        crate::compass::Seek,
    ),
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
                (&minimaps, &land, &mut pictures),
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
                    (live.map_places(), &land, hides, map.pin_world),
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

/// The lens's places (`0x6CCBD0` at `0x6CF4E9`–`0x6CF537`): the images of the kinds 1 to 4, the
/// last two green (`0xFF00FF00`), the others as they are, across the lens's 25-sector diamond.
const PLACE_IMAGES: [(u32, u32); 4] = [
    (125, 0xFFFF_FFFF),
    (126, 0xFFFF_FFFF),
    (139, 0xFF00_FF00),
    (138, 0xFF00_FF00),
];

/// The image and the colour of a lens's place of the kind `kind`, none but of 1 to 4.
fn place_image(kind: u8) -> Option<(u32, u32)> {
    PLACE_IMAGES.get(usize::from(kind).checked_sub(1)?).copied()
}

/// Whether the lens of the iso plane's point `point` takes a place at the cell `cell`: within its
/// 25-sector diamond (`|dx| + |dy| <= 3`, `0x6CF4E9`–`0x6CF537`).
fn place_within(cell: (i32, i32), point: Vec2) -> bool {
    let sector = (cell.0.div_euclid(64), cell.1.div_euclid(64));
    crate::minimap::in_diamond(sector, point)
}

/// One explored script place as [`places_in_lens`] draws it: its cell and its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LensPlace {
    /// The place's cell.
    cell: (i32, i32),
    /// The `SetMapIcon` kind (1 to 4).
    kind: u8,
}

/// The explored places of `places` that [`places_in_lens`] draws about `point`, skipping hidden
/// sectors when `hides` is set (the world map's lens, `0x6CA81A`).
pub(crate) fn visible_places(
    places: &[opensacred_rules::quests::MapPlace],
    land: &crate::explored::Land,
    hides: Option<&crate::daynight::Dungeons>,
    point: Vec2,
) -> Vec<LensPlace> {
    places
        .iter()
        .filter(|place| {
            let sector = (place.cell.0.div_euclid(64), place.cell.1.div_euclid(64));
            place_image(place.kind).is_some()
                && !hides.is_some_and(|dungeons| dungeons.hides(sector))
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
    (places, land, hides, pin): (
        &[opensacred_rules::quests::MapPlace],
        &crate::explored::Land,
        Option<&crate::daynight::Dungeons>,
        Option<Vec2>,
    ),
    point: Vec2,
) {
    let visible = visible_places(places, land, hides, point);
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
    live: &crate::scripts::ScriptState,
    seek: &crate::compass::Seek,
    hides: Option<&crate::daynight::Dungeons>,
    point: Vec2,
) -> Vec<LensQuest> {
    let quests = live.quests();
    let sectors: Vec<(i32, i32)> = crate::minimap::in_order(point)
        .into_iter()
        .map(|(sector, _)| sector)
        .collect();
    let centre = crate::minimap::world(point);
    let centre_cell = crate::paths::cell_of(centre.x, centre.y);
    let centre_sector = (centre_cell.0.div_euclid(64), centre_cell.1.div_euclid(64));
    // When the overview lens (`hides == None`) is centred inside a hidden dungeon sector, show
    // quests targeting cells/creatures inside that dungeon at their own cell rather than
    // redirecting them to the outside entrance.
    let in_hidden = hides.is_none() && seek.hides(centre_sector);
    let mut listed: Vec<(usize, LensQuest)> = Vec::new();
    for entry in quests.book() {
        // Resolves live creature/object targets and dungeon entrances directly (docs/decisions/interface.md,
        // "Every quest in a dungeon shown at its way in", "Quest book's picture where its creature
        // stands").
        let Some(at) = quests.compass(entry.quest).and_then(|compass| {
            if in_hidden {
                seek.target_of(compass)
            } else {
                seek.shown_at(live, entry.quest, compass)
            }
        }) else {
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
/// in one of the lens's sectors, sector by sector in the lens's column order
/// (`minimap::in_order`, ascending `(x - y, x + y)`, `0x6CCBD0`) and each sector's in the log's
/// order; their icons' boxes laid out not to overlap by the labels' layout, an icon of no free
/// place left out with its title ([`QUEST_BOX`], #3107); each icon at its own size from its laid
/// its title beside the box in the font 2 over grey, white for a quest that runs and grey for one
/// ended, free to overlap; none in a hidden sector where `hides` names the dungeons whose hidden
/// sectors the lens strikes from its list (the world map's, #3479).
pub(crate) fn quests_in_lens(
    commands: &mut Commands,
    plane: Entity,
    (images, assets, texts): (&UiImages, &AssetServer, Option<&Texts>),
    (live, seek, hides): (
        &crate::scripts::ScriptState,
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

/// Where the world map centres and draws the hero's white cross for the hero standing at `hero`
/// (`x`, `z`): `hero` itself outside hidden sectors, or the dungeon's overworld exit
/// (`scripts::ScriptState::surface_exit`), falling back to `last_overworld` and then `hero`
/// (docs/decisions/interface.md, "World map centres on dungeon entrance in hidden sectors").
fn hero_world_point(
    hero: Vec2,
    live: Option<&crate::scripts::ScriptState>,
    dungeons: Option<&crate::daynight::Dungeons>,
    last_overworld: Option<Vec2>,
) -> Vec2 {
    let Some(dungeons) = dungeons else {
        return hero;
    };
    let cell = crate::paths::cell_of(hero.x, hero.y);
    if !dungeons.hides(opensacred_rules::mouths::sector_of(cell)) {
        return hero;
    }
    live.and_then(|live| live.surface_exit(cell, dungeons))
        .map(crate::paths::centre)
        .or(last_overworld)
        .unwrap_or(hero)
}

/// Records the hero's world position while standing outside hidden sectors, as a fallback for
/// one-way hidden rooms without an exit or entrance trigger ([`hero_world_point`]).
fn track_overworld(
    mut map: ResMut<Map>,
    heroes: Query<&GlobalTransform, With<crate::hero::Body>>,
    dungeons: Option<Res<crate::daynight::Dungeons>>,
) {
    let (Some(hero), Some(dungeons)) = (heroes.iter().next(), dungeons.as_deref()) else {
        return;
    };
    let at = hero.translation().xz();
    let cell = crate::paths::cell_of(at.x, at.y);
    if !dungeons.hides(opensacred_rules::mouths::sector_of(cell)) {
        map.last_overworld = Some(at);
    }
}

/// What [`toggle`] needs to place the hero on the world map: its body, the scripts and the
/// dungeons.
type HeroLook<'w, 's> = (
    Query<'w, 's, &'static GlobalTransform, With<crate::hero::Body>>,
    Option<Res<'w, crate::scripts::ScriptState>>,
    Option<Res<'w, crate::daynight::Dungeons>>,
);

/// `M` shows and hides the map, the bar's map button (`UI_TB_MAP`) shows it, and its close button
/// and Esc hide it; its show pauses the game and hides the inventory and the book, its hide goes
/// on (`0x757840`, `0x6E4DF0`; docs/re/maps.md, "The window").
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
pub(crate) fn toggle(
    mut keys: crate::controls::KeysMut,
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, ui_scale, windows, images): (
        Res<Pointer>,
        Res<UiScale>,
        Query<&Window>,
        Res<UiImages>,
    ),
    modals: crate::inventory::Modals,
    talk: Option<Res<crate::talk::Shown>>,
    mut map: ResMut<Map>,
    (mut inventory, mut book): (
        ResMut<crate::inventory::Shown>,
        ResMut<crate::quest_book::Book>,
    ),
    (heroes, live, dungeons): HeroLook,
    (mut still, mut next, mut sounds): (
        ResMut<Still>,
        ResMut<NextState<Play>>,
        MessageWriter<crate::sfx::Play>,
    ),
) {
    if !map.shown {
        if modals.blocks() {
            return;
        }
        let clicked = buttons.just_pressed(MouseButton::Left)
            && screen_point(&pointer, &ui_scale, &windows).is_some_and(|at| {
                let (index, corner) = bar::MAP_BUTTON;
                Rect::from_corners(corner, corner + images.size(index)).contains(at)
            });
        if clicked {
            // The button's click; the map's show and hide play nothing, the inventory and the book
            // hiding under it in silence (seen, #1767).
            crate::inventory::play(&mut sounds, crate::inventory::CLICK);
        }
        // `M` alone is blocked by a dialogue with buttons (`0x758379`, `0x17EA2E4`); buttonless
        // tooltips do not block `M`, and `UI_TB_MAP` opens the map beneath any dialogue.
        let keyed = !talk.as_deref().is_some_and(crate::talk::Shown::has_buttons)
            && keys.take(crate::controls::Action::WorldMap);
        if !(keyed || clicked) {
            return;
        }
        map.shown = true;
        map.pin_mode = false;
        map.edge = None;
        // Centre on the hero (`0x6C7BB0`; docs/re/maps.md, "The window"), or on the dungeon's
        // overworld entrance in hidden sectors (docs/decisions/interface.md, "World map centres on
        // dungeon entrance in hidden sectors").
        if let Some(hero) = heroes.iter().next() {
            let at = pixel(hero_world_point(
                hero.translation().xz(),
                live.as_deref(),
                dungeons.as_deref(),
                map.last_overworld,
            ));
            map.scroll = clamped(at - bar::SCREEN / 2.0);
        }
        inventory.0 = false;
        book.shown = false;
        still.0 = true;
        next.set(Play::Paused);
        info!("world map: shown");
        return;
    }
    if modals.covering_map() {
        return;
    }
    let pressed = keys.take(crate::controls::Action::WorldMap);
    let escaped = keys.take(crate::controls::Action::Back);
    let closed = buttons.just_pressed(MouseButton::Left)
        && screen_point(&pointer, &ui_scale, &windows).is_some_and(|at| {
            let (index, corner) = CLOSE_BUTTON;
            Rect::from_corners(corner, corner + images.size(index)).contains(at)
        });
    if closed {
        // The close button's click (seen, #1671).
        crate::inventory::play(&mut sounds, crate::inventory::CLICK);
    }
    if !(pressed || escaped || closed) {
        return;
    }
    map.shown = false;
    map.pin_mode = false;
    map.edge = None;
    next.set(Play::Running);
    info!("world map: hidden");
}

/// The edges' scroll and the right button's drag.
fn scroll(
    mut map: ResMut<Map>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
) {
    if !map.shown {
        if map.edge.is_some() {
            map.edge = None;
        }
        return;
    }
    let Some(at) = screen_point(&pointer, &ui_scale, &windows) else {
        if map.edge.is_some() {
            map.edge = None;
        }
        return;
    };
    // The edges scroll while no button is held, neither in the pin's mode (`0x6C9F60`); off
    // the bar their arrow shows, which a button held leaves as it was (`0x6CA0C4`).
    let step = if map.pin_mode {
        if map.edge.is_some() {
            map.edge = None;
        }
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

/// Makes the map as it shows and takes it away as it hides, rebuilding an open map's layers when
/// [`crate::explored::MapSectors`] changes (as on `reveal-map`).
fn show(
    mut commands: Commands,
    map: Res<Map>,
    sectors: Option<Res<crate::explored::MapSectors>>,
    (images, assets): (Res<UiImages>, Res<AssetServer>),
    roots: Query<Entity, With<MapRoot>>,
) {
    let rebuild = map.shown && sectors.is_some_and(|sectors| sectors.is_changed());
    if !rebuild && (!map.is_changed() || map.shown == !roots.is_empty()) {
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
    /// Its image index, its corner, and its tooltip's text.
    fn place(self) -> (u32, Vec2, &'static str) {
        match self {
            Self::Pin => (PIN_BUTTON.0, PIN_BUTTON.1, PIN_TIP),
            Self::Close => (CLOSE_BUTTON.0, CLOSE_BUTTON.1, CLOSE_TIP),
        }
    }

    /// The button under the point `at` of the original's screen.
    fn at(at: Vec2, images: &UiImages) -> Option<Self> {
        [Self::Pin, Self::Close].into_iter().find(|button| {
            let (index, corner, _) = button.place();
            Rect::from_corners(corner, corner + images.size(index)).contains(at)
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
    (images, assets, texts): (Res<UiImages>, Res<AssetServer>, Option<Res<Texts>>),
    parents: Query<&ChildOf>,
    (mut rest, mut shown): (Local<crate::tooltip::Rest>, Local<Option<Entity>>),
) {
    let over = screen_point(&pointer, &ui_scale, &windows)
        .filter(|_| map.shown)
        .and_then(|at| MapButton::at(at, &images));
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
    let (index, corner, name) = button.place();
    let text = texts
        .as_deref()
        .and_then(|texts| texts.named(name))
        .unwrap_or(name);
    let centre = Vec2::new(corner.x + images.size(index).x / 2.0, corner.y - TIP_ABOVE);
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

/// Moves the map by its scroll, the hero's cross to the hero (or the dungeon's overworld entrance
/// in hidden sectors; docs/decisions/interface.md, "World map centres on dungeon entrance in
/// hidden sectors"), and the quests' icons to their compasses' cells.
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
    (live, seek, dungeons): (
        Option<Res<crate::scripts::ScriptState>>,
        crate::compass::Seek,
        Option<Res<crate::daynight::Dungeons>>,
    ),
    mut cached_hero: Local<Option<(Vec2, Vec2)>>,
) {
    if !map.shown {
        *cached_hero = None;
        return;
    }
    let Ok((container, mut node)) = scrolled.single_mut() else {
        return;
    };
    node.left = Val::Px(-map.shown_scroll().x);
    node.top = Val::Px(-map.shown_scroll().y);
    if let (Some(hero), Ok(mut cross)) = (heroes.iter().next(), crosses.single_mut()) {
        let raw = hero.translation().xz();
        let shown = match *cached_hero {
            Some((cached_raw, cached_point)) if cached_raw == raw => cached_point,
            _ => {
                let point = hero_world_point(
                    raw,
                    live.as_deref(),
                    dungeons.as_deref(),
                    map.last_overworld,
                );
                *cached_hero = Some((raw, point));
                point
            }
        };
        let at = pixel(shown) - Vec2::splat(CROSS / 2.0);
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
        // The compass's cell, its middle (`0x497540`), resolving live creature/object targets and
        // hidden-sector entrances directly (docs/decisions/interface.md, "Every quest in a dungeon
        // shown at its way in", "Quest book's picture where its creature stands").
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
                        // Over the hero's cross (`ZIndex(1)`) and the pin (`ZIndex(2)`), matching
                        // `0x6C9F60`'s draw order (steps 4, 5, 6).
                        ZIndex(3),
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

/// The titles of the quests whose icons lie under the pointer, at its right or flipped left near
/// the screen's right edge (`0x6C9F60` at `0x6CA516`–`0x6CA602`); none while the lens, drawn
/// after them, shows.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn tooltip(
    mut commands: Commands,
    (map, lens): (Res<Map>, Res<Lens>),
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (assets, texts): (Res<AssetServer>, Option<Res<Texts>>),
    (icons, live): (
        Query<(&QuestIcon, &Node), Without<MapTip>>,
        Option<Res<crate::scripts::ScriptState>>,
    ),
    (roots, mut tips): (
        Query<Entity, With<MapRoot>>,
        Query<(Entity, &ComputedNode, &mut Node, &mut Visibility), With<MapTip>>,
    ),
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
        if let (Some(at), Ok((_, computed, mut node, mut visibility))) = (at, tips.single_mut()) {
            let panel_width = computed.size().x * computed.inverse_scale_factor();
            if panel_width > 0.0 {
                let text_width = (panel_width - 2.0 * TITLE_PAD).max(0.0);
                let corner = tip_place(at, text_width);
                node.left = Val::Px(corner.x);
                node.top = Val::Px(corner.y);
                visibility.set_if_neq(Visibility::Inherited);
            }
        }
        return;
    }
    *was = under.clone();
    for (tip, ..) in &tips {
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
            tip_node(at, 0.0),
            Visibility::Hidden,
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
            TextLayout {
                linebreak: bevy::text::LineBreak::NoWrap,
                ..default()
            },
            TextColor(Color::WHITE),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(tip);
}

/// The top-left corner of the quest tooltip's grey panel for pointer `at` and measured text width
/// `width` (`cUI_Megamap::render`, `0x6CA516`–`0x6CA602`): text starts [`TIP_RIGHT`] right of `at`
/// or flips to `at.x - width`, `at.y +` [`TIP_FLIP_DROP`] when `at.x + TIP_RIGHT` or its right
/// edge reaches the screen edge, and the panel begins [`TITLE_PAD`] left of the text.
fn tip_place(at: Vec2, width: f32) -> Vec2 {
    let text = if at.x + TIP_RIGHT >= bar::SCREEN.x || at.x + TIP_RIGHT + width >= bar::SCREEN.x {
        Vec2::new(at.x - width, at.y + TIP_FLIP_DROP)
    } else {
        Vec2::new(at.x + TIP_RIGHT, at.y)
    };
    Vec2::new(text.x - TITLE_PAD, text.y)
}

/// The tooltip's node at the pointer `at` for measured text width `width` (`0x6CA516`–`0x6CA602`).
fn tip_node(at: Vec2, width: f32) -> Node {
    let corner = tip_place(at, width);
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(corner.x),
        top: Val::Px(corner.y),
        padding: UiRect {
            left: Val::Px(TITLE_PAD),
            right: Val::Px(TITLE_PAD),
            top: Val::Px(0.0),
            bottom: Val::Px(TITLE_FOOT),
        },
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
                    track_overworld,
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

    #[test]
    fn lens_quests_orders_sectors_by_minimap_column_order() {
        use bevy::ecs::system::RunSystemOnce;
        use opensacred_rules::quests::{Compass, Quests, Target};

        let mut quests = Quests::default();
        // Sector (9, 10) has dx = -1, dy = 0 (earlier in `ground`) and x - y = -1.
        // Sector (10, 12) has dx = 0, dy = 2 (later in `ground`) and x - y = -2 (earlier in `in_order`).
        for (quest, cell) in [
            (150_u32, (9 * 64 + 10, 10 * 64 + 10)),
            (151, (10 * 64 + 10, 12 * 64 + 10)),
        ] {
            quests.set_up(quest, &mut |_| true);
            quests.trigger(quest, &mut |_| true);
            quests.write(quest, 0, quest);
            quests.set_compass(
                Some(quest),
                Compass {
                    target: Target::Cell(cell.0, cell.1),
                    radius: 0,
                },
            );
        }

        let mut world = World::new();
        world.insert_resource(crate::scripts::ScriptState::for_test_quests(quests));
        let point = crate::minimap::iso(crate::paths::centre((10 * 64 + 32, 10 * 64 + 32)));
        let listed = world
            .run_system_once(
                move |live: Res<crate::scripts::ScriptState>, seek: crate::compass::Seek| {
                    lens_quests(&live, &seek, None, point)
                },
            )
            .unwrap();
        let titles: Vec<Option<u32>> = listed.into_iter().map(|quest| quest.title).collect();
        assert_eq!(titles, vec![Some(151), Some(150)]);
    }

    #[test]
    fn toggle_respects_modals_portals_buttoned_dialogue_and_closing_guards() {
        let images = || {
            UiImages::for_test_entries(&[
                (bar::MAP_BUTTON.0 as usize, [0, 0, 34, 34], [false; 2]),
                (CLOSE_BUTTON.0 as usize, [0, 0, 34, 34], [false; 2]),
            ])
        };
        let make_app = |shown: bool, pointer_at: Vec2| {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
                .init_state::<AppState>()
                .add_sub_state::<Play>()
                .add_sub_state::<crate::pause::Exporting>()
                .add_message::<crate::sfx::Play>()
                .init_resource::<ButtonInput<KeyCode>>()
                .init_resource::<ButtonInput<MouseButton>>()
                .insert_resource(crate::controls::Controls::default())
                .insert_resource(Pointer(Some(pointer_at)))
                .insert_resource(UiScale(1.0))
                .insert_resource(images())
                .insert_resource(Map {
                    shown,
                    ..Map::default()
                })
                .init_resource::<crate::inventory::Shown>()
                .init_resource::<crate::quest_book::Book>()
                .insert_resource(Still(shown))
                .add_systems(Update, toggle);
            app.world_mut().spawn(Window {
                resolution: (1024, 768).into(),
                ..default()
            });
            app.world_mut()
                .resource_mut::<NextState<AppState>>()
                .set(AppState::InGame);
            app.update();
            if shown {
                app.world_mut()
                    .resource_mut::<NextState<Play>>()
                    .set(Play::Paused);
                app.update();
            }
            app
        };

        // Opening is blocked by covering modals, Play::Paused, and portals for both M and MAP_BUTTON.
        type Setup = fn(&mut App);
        let open_blockers: [(&str, Setup); 10] = [
            ("Busy", |app| {
                app.insert_resource(crate::pause::Busy(true));
            }),
            ("Exporting::Shown", |app| {
                app.world_mut()
                    .resource_mut::<NextState<Play>>()
                    .set(Play::Paused);
                app.update();
                app.world_mut()
                    .resource_mut::<NextState<crate::pause::Exporting>>()
                    .set(crate::pause::Exporting::Shown);
                app.update();
            }),
            ("purchase::Asking", |app| {
                app.insert_resource(crate::purchase::Asking {
                    ask: crate::purchase::Ask::Buy,
                    price: 50,
                });
            }),
            ("stables::Opened", |app| {
                let opened = crate::stables::opened(app.world_mut(), None, None);
                app.insert_resource(opened);
            }),
            ("Halt", |app| {
                app.insert_resource(crate::pause::Halt::for_test_held());
            }),
            ("portals::Menu", |app| {
                app.insert_resource(crate::portals::Menu(Some(
                    opensacred_rules::portals::Mode::Ancaria,
                )));
            }),
            ("Play::Paused", |app| {
                app.world_mut()
                    .resource_mut::<NextState<Play>>()
                    .set(Play::Paused);
                app.update();
            }),
            ("EscMenu", |app| {
                app.world_mut().spawn(crate::esc_menu::Window);
            }),
            ("SavesListing", |app| {
                app.insert_resource(crate::saves_window::Listing::for_test());
            }),
            ("OptionsDraft", |app| {
                app.insert_resource(crate::options::Draft::of(
                    crate::settings::Settings::default(),
                ));
            }),
        ];
        for (label, setup) in open_blockers {
            for via_click in [false, true] {
                let mut app = make_app(false, bar::MAP_BUTTON.1 + Vec2::splat(16.0));
                setup(&mut app);
                if via_click {
                    app.world_mut()
                        .resource_mut::<ButtonInput<MouseButton>>()
                        .press(MouseButton::Left);
                } else {
                    app.world_mut()
                        .resource_mut::<ButtonInput<KeyCode>>()
                        .press(KeyCode::KeyM);
                }
                app.update();
                assert!(
                    !app.world().resource::<Map>().shown,
                    "{label} must block opening via {}",
                    if via_click { "MAP_BUTTON" } else { "M" }
                );
            }
        }

        // Q1: buttoned dialogue blocks M opening, buttonless does not, MAP_BUTTON opens over
        // buttoned dialogue, and M still closes an already-open map over buttoned dialogue.
        let mut app = make_app(false, bar::MAP_BUTTON.1 + Vec2::splat(16.0));
        app.insert_resource(crate::talk::Shown::with_buttons(Entity::PLACEHOLDER));
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyM);
        app.update();
        assert!(!app.world().resource::<Map>().shown);

        let mut app = make_app(false, bar::MAP_BUTTON.1 + Vec2::splat(16.0));
        app.insert_resource(crate::talk::Shown::of(Entity::PLACEHOLDER));
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyM);
        app.update();
        assert!(app.world().resource::<Map>().shown);

        let mut app = make_app(false, bar::MAP_BUTTON.1 + Vec2::splat(16.0));
        app.insert_resource(crate::talk::Shown::with_buttons(Entity::PLACEHOLDER));
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(app.world().resource::<Map>().shown);

        let mut app = make_app(true, Vec2::ZERO);
        app.insert_resource(crate::talk::Shown::with_buttons(Entity::PLACEHOLDER));
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyM);
        app.update();
        assert!(!app.world().resource::<Map>().shown);
        assert!(matches!(
            app.world().resource::<NextState<Play>>(),
            NextState::Pending(Play::Running)
        ));

        // Closing an open map with no covering modal sets Play::Running; covering modals
        // (Busy, EscMenu, SavesListing, OptionsDraft) keep it open and leave Play unchanged.
        let mut app = make_app(true, CLOSE_BUTTON.1 + Vec2::splat(16.0));
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(!app.world().resource::<Map>().shown);
        assert!(matches!(
            app.world().resource::<NextState<Play>>(),
            NextState::Pending(Play::Running)
        ));

        let close_blockers: [(&str, Setup); 4] = [
            ("Busy", |app| {
                app.insert_resource(crate::pause::Busy(true));
            }),
            ("EscMenu", |app| {
                app.world_mut().spawn(crate::esc_menu::Window);
            }),
            ("SavesListing", |app| {
                app.insert_resource(crate::saves_window::Listing::for_test());
            }),
            ("OptionsDraft", |app| {
                app.insert_resource(crate::options::Draft::of(
                    crate::settings::Settings::default(),
                ));
            }),
        ];
        for (label, setup) in close_blockers {
            let mut app = make_app(true, CLOSE_BUTTON.1 + Vec2::splat(16.0));
            setup(&mut app);
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::KeyM);
            app.update();
            assert!(
                app.world().resource::<Map>().shown,
                "{label} must block closing open map"
            );
            assert!(
                matches!(
                    app.world().resource::<NextState<Play>>(),
                    NextState::Unchanged
                ),
                "{label} must leave Play unchanged"
            );
        }
    }

    #[test]
    fn lens_quests_keeps_in_dungeon_targets_for_overview_inside_dungeon() {
        use bevy::ecs::system::RunSystemOnce;
        use opensacred_rules::quests::{Compass, Quests, Target};

        let dungeon_cell = (67 * 64 + 20, 64 + 20);
        let outside_cell = (27 * 64 + 20, 29 * 64 + 20);
        let mut quests = Quests::default();
        quests.set_up(200, &mut |_| true);
        quests.trigger(200, &mut |_| true);
        quests.write(200, 0, 200);
        quests.set_compass(
            Some(200),
            Compass {
                target: Target::Cell(dungeon_cell.0, dungeon_cell.1),
                radius: 0,
            },
        );

        let mut world = World::new();
        let dungeons = crate::daynight::Dungeons::with_sectors([(67, 1)]);
        world.insert_resource(dungeons);
        world.insert_resource(crate::scripts::ScriptState::for_test_quests_with_leads(
            quests,
            &[(
                "EXIT_DUNGEON",
                (67 * 64 + 10, 64 + 10),
                "ExitFn",
                outside_cell,
            )],
        ));

        let in_dungeon = crate::minimap::iso(crate::paths::centre(dungeon_cell));
        let outside = crate::minimap::iso(crate::paths::centre(outside_cell));

        // Overview (`hides = None`) centred inside the hidden dungeon lists the target at its cell.
        let inside_overview = world
            .run_system_once(
                move |live: Res<crate::scripts::ScriptState>, seek: crate::compass::Seek| {
                    lens_quests(&live, &seek, None, in_dungeon)
                },
            )
            .unwrap();
        assert_eq!(inside_overview.len(), 1);
        assert_eq!(inside_overview[0].cell, dungeon_cell);

        // World-map lens (`hides = Some`) centred outside lists the quest at the outside entrance.
        let outside_world = world
            .run_system_once(
                move |live: Res<crate::scripts::ScriptState>,
                      seek: crate::compass::Seek,
                      dungeons: Res<crate::daynight::Dungeons>| {
                    lens_quests(&live, &seek, Some(&dungeons), outside)
                },
            )
            .unwrap();
        assert_eq!(outside_world.len(), 1);
        assert_eq!(outside_world[0].cell, outside_cell);

        // Overview (`hides = None`) centred outside still lists the quest at the outside entrance.
        let outside_overview = world
            .run_system_once(
                move |live: Res<crate::scripts::ScriptState>, seek: crate::compass::Seek| {
                    lens_quests(&live, &seek, None, outside)
                },
            )
            .unwrap();
        assert_eq!(outside_overview.len(), 1);
        assert_eq!(outside_overview[0].cell, outside_cell);
    }

    #[test]
    fn visible_places_uses_25_sector_diamond_and_hides_hidden_sectors_on_world_lens() {
        use opensacred_rules::explored::Stamp;
        use opensacred_rules::quests::MapPlace;

        let cell_in = |(sx, sy): (i32, i32)| (sx * 64 + 32, sy * 64 + 32);
        let centre = cell_in((50, 39));
        let tip = cell_in((53, 39)); // |dx| + |dy| == 3
        let corner = cell_in((52, 41)); // |dx| == 2, |dy| == 2 (outside diamond)
        let hidden = cell_in((51, 39)); // hidden dungeon sector

        let mut land = crate::explored::Land::default();
        for cell in [centre, tip, corner, hidden] {
            land.stamp(cell, Stamp::Night);
        }
        let places = vec![
            MapPlace {
                cell: centre,
                kind: 1,
            },
            MapPlace { cell: tip, kind: 2 },
            MapPlace {
                cell: corner,
                kind: 2,
            },
            MapPlace {
                cell: hidden,
                kind: 2,
            },
        ];
        let dungeons = crate::daynight::Dungeons::with_sectors([(51, 39)]);
        let point = crate::minimap::iso(crate::paths::centre(centre));

        let world_places = visible_places(&places, &land, Some(&dungeons), point);
        let world_cells: Vec<(i32, i32)> = world_places.iter().map(|p| p.cell).collect();
        assert_eq!(world_cells, vec![centre, tip]);

        let overview_places = visible_places(&places, &land, None, point);
        let overview_cells: Vec<(i32, i32)> = overview_places.iter().map(|p| p.cell).collect();
        assert_eq!(overview_cells, vec![centre, tip, hidden]);
    }

    #[test]
    fn quest_tooltip_flips_left_near_right_edge_and_uses_exact_padding() {
        assert_eq!(
            tip_place(Vec2::new(200.0, 300.0), 120.0),
            Vec2::new(232.0, 300.0)
        );
        assert_eq!(
            tip_place(Vec2::new(980.0, 300.0), 120.0),
            Vec2::new(858.0, 303.0)
        );
        assert_eq!(
            tip_place(Vec2::new(990.0, 300.0), 0.0),
            Vec2::new(988.0, 303.0)
        );

        let node = tip_node(Vec2::new(980.0, 300.0), 120.0);
        assert_eq!(node.left, Val::Px(858.0));
        assert_eq!(node.top, Val::Px(303.0));
        assert_eq!(node.padding.left, Val::Px(2.0));
        assert_eq!(node.padding.right, Val::Px(2.0));
        assert_eq!(node.padding.top, Val::Px(0.0));
        assert_eq!(node.padding.bottom, Val::Px(4.0));
    }

    #[test]
    fn pin_mark_draws_above_hero_cross_and_below_quest_icons() {
        use opensacred_rules::quests::{Compass, Quests, Target};

        let mut quests = Quests::default();
        quests.set_up(150, &mut |_| true);
        quests.trigger(150, &mut |_| true);
        quests.write(150, 0, 150);
        quests.set_compass(
            Some(150),
            Compass {
                target: Target::Cell(3241, 2511),
                radius: 0,
            },
        );

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .insert_resource(UiImages::for_test_entries(&[(
                SIDE_ICON as usize,
                [0, 0, 14, 14],
                [false; 2],
            )]))
            .insert_resource(Map {
                shown: true,
                pin: Some(Vec2::new(500.0, 500.0)),
                pin_world: Some(Vec2::new(1000.0, 1000.0)),
                ..Map::default()
            })
            .add_systems(Update, (show, follow, show_pin).chain());
        app.world_mut()
            .resource_mut::<UiImages>()
            .insert_file_for_test(PUSHPIN, "textures/pushpin.ktx2");
        app.world_mut()
            .insert_resource(crate::scripts::ScriptState::for_test_quests(quests));
        app.update();

        let cross_z = app
            .world_mut()
            .query_filtered::<&ZIndex, With<Cross>>()
            .single(app.world())
            .unwrap()
            .0;
        let pin_z = app
            .world_mut()
            .query_filtered::<&ZIndex, With<PinMark>>()
            .single(app.world())
            .unwrap()
            .0;
        let quest_z = app
            .world_mut()
            .query_filtered::<&ZIndex, With<QuestIcon>>()
            .single(app.world())
            .unwrap()
            .0;
        assert!(
            cross_z < pin_z && pin_z < quest_z,
            "expected Cross({cross_z}) < PinMark({pin_z}) < QuestIcon({quest_z})"
        );
    }

    #[test]
    fn map_buttons_read_hit_boxes_and_tooltip_centres_from_ui_images() {
        let images = UiImages::for_test_entries(&[
            (bar::MAP_BUTTON.0 as usize, [0, 0, 48, 48], [false; 2]),
            (PIN_BUTTON.0 as usize, [0, 0, 48, 48], [false; 2]),
            (CLOSE_BUTTON.0 as usize, [0, 0, 48, 48], [false; 2]),
        ]);

        // MapButton::at uses the 48 × 48 dimensions from UiImages (beyond the old 34 × 34 box).
        assert_eq!(
            MapButton::at(PIN_BUTTON.1 + Vec2::splat(40.0), &images),
            Some(MapButton::Pin)
        );
        assert_eq!(
            MapButton::at(CLOSE_BUTTON.1 + Vec2::splat(40.0), &images),
            Some(MapButton::Close)
        );

        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            AssetPlugin::default(),
        ))
        .init_asset::<Font>()
        .init_state::<AppState>()
        .add_sub_state::<Play>()
        .add_sub_state::<crate::pause::Exporting>()
        .add_message::<crate::sfx::Play>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .insert_resource(crate::controls::Controls::default())
        .insert_resource(Pointer(Some(bar::MAP_BUTTON.1 + Vec2::splat(40.0))))
        .insert_resource(UiScale(1.0))
        .insert_resource(images)
        .init_resource::<Map>()
        .init_resource::<crate::inventory::Shown>()
        .init_resource::<crate::quest_book::Book>()
        .init_resource::<Still>()
        .add_systems(Update, (toggle, place_pin).chain());
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::InGame);
        app.update();

        // Click at bar::MAP_BUTTON + (40, 40) opens the world map.
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(app.world().resource::<Map>().shown);

        // Click at PIN_BUTTON + (40, 40) enters pin mode.
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .reset_all();
        app.world_mut().resource_mut::<Pointer>().0 = Some(PIN_BUTTON.1 + Vec2::splat(40.0));
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(app.world().resource::<Map>().pin_mode);

        // Click at CLOSE_BUTTON + (40, 40) closes the world map.
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .reset_all();
        app.world_mut().resource_mut::<Pointer>().0 = Some(CLOSE_BUTTON.1 + Vec2::splat(40.0));
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(!app.world().resource::<Map>().shown);

        // button_tips centres the tooltip at corner.x + 24.0 (half of 48 px width).
        let mut tip_app = App::new();
        tip_app
            .add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Font>()
            .insert_resource(UiImages::for_test_entries(&[(
                PIN_BUTTON.0 as usize,
                [0, 0, 48, 48],
                [false; 2],
            )]))
            .insert_resource(Map {
                shown: true,
                ..Map::default()
            })
            .insert_resource(Pointer(Some(PIN_BUTTON.1 + Vec2::splat(40.0))))
            .insert_resource(UiScale(1.0))
            .add_systems(Update, button_tips);
        tip_app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });
        tip_app.update();
        tip_app
            .world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(std::time::Duration::from_secs(2));
        tip_app.update();
        let tip = tip_app
            .world_mut()
            .query::<&crate::tooltip::Tip>()
            .single(tip_app.world())
            .unwrap();
        assert_eq!(tip.centre().x, PIN_BUTTON.1.x + 24.0);
    }

    #[test]
    fn hero_world_point_redirects_hidden_dungeon_to_surface_exit_and_falls_back() {
        use opensacred_data::luau::{Index, Lead};

        let mut index = Index {
            triggers: vec![
                ("tpraus_cave".into(), "OMO-1tpraus_cave".into()),
                ("tpraus_other".into(), "OMO-1tpraus_other".into()),
            ],
            ..Index::default()
        };
        index
            .leads
            .insert("OMO-1tpraus_cave".into(), Lead::Cell(2846, 2990, 0));
        index
            .leads
            .insert("OMO-1tpraus_other".into(), Lead::Cell(1200, 1500, 0));
        let (live, _vm) = crate::scripts::scripts_of_index(
            &[(
                "start.luau",
                "local F = {}\n\
                 F[\"StartCode\"] = function()\n\
                   set_base_trigger { _01 = \"tpraus_cave\", _0C = { 5658, 4669, 0 } }\n\
                   set_base_trigger { _01 = \"tpraus_other\", _0C = { 5658, 4737, 0 } }\n\
                   return true\n\
                 end\n\
                 return F",
            )],
            index,
        );
        // Hidden dungeon sector (88, 72) in area 2 touches unrelated dungeon (88, 73)..(88, 74)
        // in area 34; (46, 4) is a non-hidden SHOWN_BLOCKS dungeon sector; (98, 22) is an isolated
        // hidden room with no exit trigger.
        let dungeons = crate::daynight::Dungeons::with_areas([
            ((88, 72), 2),
            ((88, 73), 34),
            ((88, 74), 34),
            ((46, 4), 56),
            ((98, 22), 25),
        ]);
        let last = Vec2::new(1000.0, 2000.0);

        // Hidden dungeon with exit: resolves to (2846, 2990)'s centre, ignoring area 34.
        let in_cave = crate::paths::centre((5658, 4665));
        assert_eq!(
            hero_world_point(in_cave, Some(&live), Some(&dungeons), Some(last)),
            crate::paths::centre((2846, 2990))
        );

        // Non-hidden dungeon sector in SHOWN_BLOCKS: stays at hero's own position.
        let shown_dungeon = crate::paths::centre((46 * 64 + 10, 4 * 64 + 10));
        assert_eq!(
            hero_world_point(shown_dungeon, Some(&live), Some(&dungeons), Some(last)),
            shown_dungeon
        );

        // Isolated one-way hidden room with no exit trigger: falls back to last_overworld, else
        // raw hero position.
        let one_way = crate::paths::centre((98 * 64 + 10, 22 * 64 + 10));
        assert_eq!(
            hero_world_point(one_way, Some(&live), Some(&dungeons), Some(last)),
            last
        );
        assert_eq!(
            hero_world_point(one_way, Some(&live), Some(&dungeons), None),
            one_way
        );
    }

    #[test]
    fn map_frontier_excludes_dungeons_and_missing_world_sectors() {
        let mut sectors = opensacred_rules::explored::Sectors::default();
        sectors.enter((40, 2)); // dungeon sector
        sectors.enter((50, 39)); // overworld sector
        let dungeons = crate::daynight::Dungeons::with_sectors([(40, 2)]);
        let without_world = map_frontier(&sectors, None, Some(&dungeons));
        assert!(!without_world.iter().any(|(s, _)| s.0 == 40 || s.0 == 41));
        assert!(without_world.iter().any(|(s, _)| *s == (51, 39)));
        assert!(without_world.iter().any(|(s, _)| *s == (49, 39)));

        // With `game::Data` present, non-existent neighbour sectors are excluded too.
        let entry = |x, y, dungeon| opensacred_data::world::SectorEntry {
            x,
            y,
            id: 1,
            file: String::new(),
            music: 0,
            area: 0,
            dungeon,
            weather: Vec::new(),
            nature: 0,
            reach: None,
        };
        let world = opensacred_data::world::World {
            sectors: vec![
                entry(40, 2, true),
                entry(50, 39, false),
                entry(51, 39, false),
            ],
            sheets: Vec::new(),
            atlases: Vec::new(),
            assembled_from: Vec::new(),
        };
        let data = crate::game::Data(std::sync::Arc::new(crate::sectors::Shared {
            assets: std::path::PathBuf::new(),
            world,
            sprites: opensacred_data::world::Sprites {
                sprites: Vec::new(),
            },
            tables: crate::tables::Tables::new(std::path::Path::new("")),
            shadows: None,
        }));
        let with_world = map_frontier(&sectors, Some(&data), Some(&dungeons));
        assert_eq!(with_world, vec![((51, 39), 1 << 3)]);
    }

    #[test]
    fn edge_arrow_clears_when_pointer_leaves_pin_mode_sets_or_map_toggles() {
        use crate::cursors::Edge;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .add_sub_state::<Play>()
            .init_resource::<Map>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseMotion>()
            .init_resource::<Pointer>()
            .init_resource::<UiScale>()
            .init_resource::<UiImages>()
            .init_resource::<crate::inventory::Shown>()
            .init_resource::<crate::quest_book::Book>()
            .init_resource::<Still>()
            .add_message::<crate::sfx::Play>()
            .add_systems(Update, (toggle, scroll).chain());
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });

        // Pointer off window clears a stale edge arrow.
        {
            let mut map = app.world_mut().resource_mut::<Map>();
            map.shown = true;
            map.edge = Some(Edge::North);
        }
        app.world_mut().resource_mut::<Pointer>().0 = None;
        app.update();
        assert_eq!(app.world().resource::<Map>().edge(), None);

        // Pin mode clears any edge arrow even with a live pointer.
        {
            let mut map = app.world_mut().resource_mut::<Map>();
            map.shown = true;
            map.pin_mode = true;
            map.edge = Some(Edge::West);
        }
        app.world_mut().resource_mut::<Pointer>().0 = Some(Vec2::new(500.0, 400.0));
        app.update();
        assert_eq!(app.world().resource::<Map>().edge(), None);

        // Toggling the map off and back on clears any stale edge arrow.
        {
            let mut map = app.world_mut().resource_mut::<Map>();
            map.shown = true;
            map.pin_mode = false;
            map.edge = Some(Edge::East);
        }
        app.world_mut().resource_mut::<Pointer>().0 = None;
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyM);
        app.update();
        assert!(!app.world().resource::<Map>().shown);
        assert_eq!(app.world().resource::<Map>().edge(), None);

        app.world_mut().resource_mut::<Map>().edge = Some(Edge::South);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyM);
        app.update();
        assert!(app.world().resource::<Map>().shown);
        assert_eq!(app.world().resource::<Map>().edge(), None);
    }

    #[test]
    fn changing_map_sectors_while_map_is_open_rebuilds_layers_and_clears_frontier() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Image>()
            .init_resource::<Map>()
            .init_resource::<UiImages>()
            .init_resource::<UiScale>()
            .init_resource::<Names>()
            .init_resource::<crate::explored::MapSectors>()
            .add_systems(Update, (show, show_layers).chain());
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });
        let entry = |x: u32, y: u32| opensacred_data::world::SectorEntry {
            x,
            y,
            id: y * 100 + x,
            file: String::new(),
            music: 0,
            area: 1,
            dungeon: false,
            weather: Vec::new(),
            nature: 0,
            reach: None,
        };
        let world = opensacred_data::world::World {
            sectors: vec![entry(50, 39), entry(51, 39)],
            sheets: Vec::new(),
            atlases: Vec::new(),
            assembled_from: Vec::new(),
        };
        app.insert_resource(crate::game::Data(std::sync::Arc::new(
            crate::sectors::Shared {
                assets: std::path::PathBuf::new(),
                world,
                sprites: opensacred_data::world::Sprites {
                    sprites: Vec::new(),
                },
                tables: crate::tables::Tables::new(std::path::Path::new("")),
                shadows: None,
            },
        )));
        app.world_mut()
            .resource_mut::<crate::explored::MapSectors>()
            .0
            .enter((50, 39));
        app.world_mut().resource_mut::<Map>().shown = true;
        app.update();

        let dots_before = app
            .world_mut()
            .query_filtered::<Entity, With<FrontierDot>>()
            .iter(app.world())
            .count();
        assert_eq!(dots_before, 1);

        // Entering the remaining world sector while the map is still open rebuilds layers and
        // clears the frontier dot.
        app.world_mut()
            .resource_mut::<crate::explored::MapSectors>()
            .0
            .enter((51, 39));
        app.update();

        let roots_after = app
            .world_mut()
            .query_filtered::<Entity, With<MapRoot>>()
            .iter(app.world())
            .count();
        assert_eq!(roots_after, 1);
        let dots_after = app
            .world_mut()
            .query_filtered::<Entity, With<FrontierDot>>()
            .iter(app.world())
            .count();
        assert_eq!(dots_after, 0);
    }
}
