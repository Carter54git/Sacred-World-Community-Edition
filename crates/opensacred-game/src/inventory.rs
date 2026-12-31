//! The inventory's windows (#1267; docs/re/inventory.md, §1, §2 and §4): the key `I` and the
//! bar's inventory button (`UI_TB_INVENTORY`) open the inventory (`cUI_Inventory3`, at (0, 388),
//! 640 × 256) and the equipment beside it (`cUI_Equipment`, at (656, 388), 256 × 256) together
//! (`0x6C5A50`), and close them; laid out on the original's 1024 × 768 screen centred along the
//! window's width, as the bar is (`bar`).
//!
//! The sounds (#1767, seen in the original's traces): the windows shown play their tab sheet's
//! pages' shows ([`show`]), the items page's `UI_INV_CLOSE01` and the others'
//! `UI_CLICK01`, and the page selected; hidden, nothing; the bar's button its click.
//!
//! The inventory's frame is the original's (`0x6C6490`): a top and a bottom edge of ten steps, the
//! first and the last pieces their own and the others at random, each standing on the window's
//! edge by its anchor, and a right edge of nine pieces; its three tabs above it, the items' first,
//! and its sort's button, which sorts the backpack (#1321). The equipment's ornament at its
//! alpha, framed as the original frames it
//! (`0x6BAC80`). Clicks over the windows do not reach the world.
//!
//! The grid's cells and the items are `backpack`'s (#1268), the slots `equipment`'s (#1288), the
//! spells' and the combos' pages `spells_page`'s (#1528) and `combos_page`'s (#1530), and the
//! statistics window beside them `statistics`' (#1521). A tab's label lies on its shadow, white on
//! the selected page's tab and paler under the pointer than elsewhere ([`tint_tabs`]), the
//! master's and the merchant's too. The camera does not shift as the equipment shows (docs/decisions/drawing.md, "Camera without the view's lag and
//! offset").

use bevy::input::InputSystems;
use bevy::prelude::*;
use opensacred_rules::spawning::{Dice, Rng};

use crate::bar::{self, UiImages};
use crate::fixed_step::LoadTracked as _;
use crate::frame::HoldsControl;
use crate::game::{AppState, FONT};
use crate::hud::Pointer;
use crate::lines::Texts;
use crate::sfx;
use crate::ui_tree::UiName;

pub(crate) mod sort_menu;

/// The inventory's window and the equipment's on the original's screen (`0x6C5930`,
/// `0x6B6410`).
const INVENTORY: Rect = Rect {
    min: Vec2::new(0.0, 388.0),
    max: Vec2::new(640.0, 644.0),
};
pub(crate) const EQUIPMENT: Rect = Rect {
    min: Vec2::new(656.0, 388.0),
    max: Vec2::new(912.0, 644.0),
};
/// The items page's sound as it shows: its show (`0x6C00F0`) posts (14, 2, 1) of the value 0,
/// whose handler plays `UI_INV_CLOSE01` (the value 1's `UI_INV_OPEN01`, 7111, no code posts).
pub(crate) const ITEMS_PAGE: u32 = 7112;
/// `UI_CLICK01`: the spells' and the combos' pages as they show (`0x6C1E60`, `0x6BF3F0`: (14, 2,
/// 2) and (14, 2, 3)), and the bar's buttons' own sound as they are pressed (`cUI_Button2`'s
/// `+0x18`, `0x72B560`).
pub(crate) const CLICK: u32 = 7000;
/// The pages' sounds as the windows show, in the order the original's tab sheet shows them
/// (seen, #1767): the items', the spells', the combos' and the items' again.
const SHEET_SHOWS: [u32; 4] = [ITEMS_PAGE, CLICK, CLICK, ITEMS_PAGE];

/// The sound of the page `page` as it shows.
fn page_sound(page: u8) -> u32 {
    if page == 0 { ITEMS_PAGE } else { CLICK }
}

/// Plays the interface's sound `id` in the middle, as the sound event (14, 2) plays it.
pub(crate) fn play(sounds: &mut MessageWriter<sfx::Play>, id: u32) {
    sounds.write(sfx::Play {
        sound: sfx::Of::Id(id),
        at: None,
        rate: (0.5, sfx::Roll::None),
    });
}

/// The inventory's frame (`0x6C6490`, all of `GUI_main_03`): the top edge's first and last
/// pieces and the range of the others, the bottom edge's, and the right edge's, which starts 4
/// down and stands at its pieces' second anchors.
const TOP: (u32, u32, (u32, u32)) = (5, 12, (22, 5));
const BOTTOM: (u32, u32, (u32, u32)) = (3, 13, (15, 5));
const STEPS: usize = 10;
const RIGHT: (u32, u32, (u32, u32)) = (32, 33, (28, 3));
const RIGHT_PIECES: usize = 9;
const RIGHT_FROM: f32 = 4.0;
/// The tabs (`cUI_TabSheet`, `0x729980`; `cUI_TabControl`, `0x728800`, `0x728350`): drawn from
/// three `GUI_main_01` pieces at their native 43 px height (left cap 105, middle tile 107, right
/// cap 106) over each tab's `w × 19` control rectangle so the clasps extend 4 px over the window
/// top; the texts of the items', the spells' and the combos' pages (1155 to 1157); their least
/// width, horizontal text room, top (`−20 − 19`), control height, gap between tabs, label/hover
/// vertical shift (`+1`), and input click vertical shift (`+4`).
const TAB_LEFT: u32 = 105;
const TAB_MID: u32 = 107;
const TAB_RIGHT: u32 = 106;
const TAB_TEXTS: [&str; 3] = ["1155", "1156", "1157"];
/// The names of the pages that the tabs of [`TAB_TEXTS`] show, which each tab takes for the tools
/// (docs/re/inventory.md §2).
const TAB_PAGES: [&str; 3] = ["UI_TABPAGE_ITEMS", "UI_TABPAGE_SPELLS", "UI_TABPAGE_COMBOS"];
const TAB_WIDTH: f32 = 128.0;
const TAB_ROOM: f32 = 12.0;
const TAB_TOP: f32 = -39.0;
const TAB_HEIGHT: f32 = 19.0;
const TAB_GAP: f32 = 16.0;
const TAB_FONT: f32 = 15.0;
const TAB_HOVER_SHIFT: f32 = 1.0;
const TAB_CLICK_SHIFT: f32 = 4.0;
/// A tab's label's colours (the tab control's draw `0x728800`, `0x728D2A`–`0x728DF0`): on the
/// selected page's tab, under the pointer, and otherwise.
const TAB_CHOSEN: Color = Color::WHITE;
const TAB_POINTED: Color = Color::srgb_u8(0xF6, 0xE6, 0xBA);
const TAB_PLAIN: Color = Color::srgb_u8(0xE6, 0xD6, 0xAA);
/// The shadow a tab's label lies on (`0x728D2A`): black at the alpha 128, 2 right of it and 3
/// below.
const TAB_SHADOW: (Vec2, Color) = (Vec2::new(2.0, 3.0), Color::srgba_u8(0, 0, 0, 128));
/// The sort's button (`cUI_Button2` at `+0x158`), at (−2, 254) of the window, its picture with
/// its state clear (the image 71, two arrows to the right), and its picture with its state set,
/// of the sort by rows (73, an arrow down; seen, #1669).
pub(crate) const SORT: (u32, Vec2) = (71, Vec2::new(-2.0, 254.0));
const SORT_BY_ROWS: u32 = 73;

/// The sort's button's state (its flags' bit 4, the window's `+0x168`): set, the sort goes by
/// rows. Each press turns it before the sort reads it (`0x6C61C0`), so that the sorts go by rows
/// and by columns in turn, the first by rows (seen, #1669), reset when leaving a game.
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SortByRows(pub bool);

/// The sort's button's picture.
#[derive(Component)]
struct SortButton;

/// The picture of the sort's button in the state `by_rows`.
pub(crate) fn sort_image(by_rows: bool) -> u32 {
    if by_rows { SORT_BY_ROWS } else { SORT.0 }
}
/// The equipment's ornament (`GUI_main_ornament`), drawn at an alpha of `0x9F` (`0x6BAC80`).
const ORNAMENT: u32 = 376;
const ORNAMENT_ALPHA: f32 = 159.0 / 255.0;
/// The equipment's frame (`0x6BAC80`): a right edge of eight pieces from 10 down, 34 or, in 41
/// cases of a hundred, 34 or 35; a top edge of four from −1 along, 50, 7, 7 and 51, the last 3
/// along; a bottom edge of 60, two of 15 to 19 and 61, the last 3 back.
const EQUIPMENT_RIGHT: usize = 8;
const EQUIPMENT_RIGHT_FROM: f32 = 10.0;
const EQUIPMENT_TOP: [u32; 4] = [50, 7, 7, 51];
const EQUIPMENT_BOTTOM: (u32, u32, (u32, u32)) = (60, 61, (15, 5));

/// The windows made or taken away as they show and hide, which the grid's page follows
/// (`backpack`).
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Opened;

/// The equipment window, which the slots' frames go into (`equipment`, #1288).
#[derive(Component)]
pub(crate) struct EquipmentWindow;

/// Whether the inventory's windows show.
#[derive(Resource, Default)]
pub struct Shown(pub bool);

/// Covering modals and pause states that block inventory, equipment, statistics, belt, rune,
/// weapon-set, forge, and quest-book input (`0x757840`, `0x757B6C`–`0x757C48`,
/// `0x75893C`–`0x758A9D`, `0x7572C0`; docs/re/window.md, "A press's way through the windows").
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Modals<'w, 's> {
    esc_menu: Query<'w, 's, (), With<crate::esc_menu::Window>>,
    saves: Option<Res<'w, crate::saves_window::Listing>>,
    options: Option<Res<'w, crate::options::Draft>>,
    busy: Option<Res<'w, crate::pause::Busy>>,
    portals: Option<Res<'w, crate::portals::Menu>>,
    exporting: Option<Res<'w, State<crate::pause::Exporting>>>,
    asking: Option<Res<'w, crate::purchase::Asking>>,
    stables: Option<Res<'w, crate::stables::Opened>>,
    play: Option<Res<'w, State<crate::pause::Play>>>,
    halt: Option<Res<'w, crate::pause::Halt>>,
    focus: Option<Res<'w, crate::pause::FocusPause>>,
}

impl Modals<'_, '_> {
    /// Whether a window drawn above the world map currently holds input (`0x757840`,
    /// `0x757B6C`–`0x757C48`, `0x75893C`–`0x758A9D`; docs/re/maps.md, "The window").
    pub(crate) fn covering_map(&self) -> bool {
        !self.esc_menu.is_empty()
            || self.saves.is_some()
            || self.options.is_some()
            || self.busy.as_deref().is_some_and(|busy| busy.0)
            || self
                .portals
                .as_deref()
                .is_some_and(|portals| portals.0.is_some())
    }

    /// Whether a pause or covering modal currently holds input over game UI windows.
    pub(crate) fn blocks(&self) -> bool {
        self.covering_map()
            || self
                .exporting
                .as_deref()
                .is_some_and(|state| *state.get() == crate::pause::Exporting::Shown)
            || self.asking.is_some()
            || self.stables.is_some()
            || self
                .play
                .as_deref()
                .is_some_and(|state| *state.get() == crate::pause::Play::Paused)
            || self.halt.as_deref().is_some_and(|halt| halt.held())
            || self
                .focus
                .as_deref()
                .is_some_and(crate::pause::FocusPause::paused)
    }
}

/// The page of the inventory's tab sheet that shows (`cUI_TabSheet`): 0 the items', 1 the
/// spells' (`spells_page`), 2 the combos'; the items' each time the windows show (`0x6C5A50`,
/// `0x729940(0)`).
#[derive(Resource, Default)]
pub struct Page(pub u8);

/// The page that the windows show on as they next show, the items' page where none (F and C,
/// #1596).
#[derive(Resource, Default)]
pub struct Opening(pub Option<u8>);

/// A tab of the tab sheet, by its page.
#[derive(Component)]
pub(crate) struct Tab(u8);

/// A tab of a tab sheet, the selected page's where it holds ([`tint_tabs`]).
#[derive(Component, Default, PartialEq, Eq)]
pub(crate) struct SheetTab(bool);

impl SheetTab {
    /// A tab, the selected page's where `chosen` holds.
    pub(crate) fn of(chosen: bool) -> Self {
        Self(chosen)
    }
}

/// A tab's label, of its tab.
#[derive(Component)]
struct TabLabel(Entity);

/// The container of a tab's tiled `105`/`107`/`106` background pieces (`0x728800`), remembering
/// the tab width it was last tiled for.
#[derive(Component)]
struct TabFrame {
    /// The parent [`SheetTab`] entity whose computed width drives the tiling.
    tab: Entity,
    /// The rounded logical width last tiled into this container.
    width: f32,
}

impl Tab {
    /// The page whose tab it is.
    pub(crate) fn page(&self) -> u8 {
        self.0
    }
}

/// The container of the windows, the original's screen centred along the window's width.
#[derive(Component)]
pub(crate) struct Screen;

/// A piece of `count` at random from `first` (`rand()` / 32767 · count + first, truncated).
fn at_random(dice: &mut impl Dice, (first, count): (u32, u32)) -> u32 {
    first + dice.below(count)
}

/// The images and places of the inventory's frame: each piece's image and its place in the
/// window, by `anchors` and `size` of an image (`0x6C6490`).
fn inventory_frame(
    dice: &mut Rng,
    anchors: impl Fn(u32) -> [f32; 4],
    size: impl Fn(u32) -> Vec2,
) -> Vec<(u32, Vec2)> {
    let height = INVENTORY.height();
    let width = INVENTORY.width();
    let mut pieces = Vec::new();
    let pick =
        |dice: &mut Rng, step: usize, last: usize, (first, end, range): (u32, u32, (u32, u32))| {
            if step == 0 {
                first
            } else if step == last {
                end
            } else {
                at_random(dice, range)
            }
        };
    let mut x = 0.0;
    for step in 0..STEPS {
        let top = pick(dice, step, STEPS - 1, TOP);
        pieces.push((top, Vec2::new(x, -anchors(top)[1])));
        let bottom = pick(dice, step, STEPS - 1, BOTTOM);
        pieces.push((bottom, Vec2::new(x, height - anchors(bottom)[1])));
        x += size(bottom).x;
    }
    let mut y = RIGHT_FROM;
    for step in 0..RIGHT_PIECES {
        let piece = pick(dice, step, RIGHT_PIECES - 1, RIGHT);
        pieces.push((piece, Vec2::new(width - anchors(piece)[2] + 1.0, y)));
        y += size(piece).y;
    }
    pieces
}

/// The images and places of the equipment's frame (`0x6BAC80`).
fn equipment_frame(
    dice: &mut impl Dice,
    anchors: impl Fn(u32) -> [f32; 4],
    size: impl Fn(u32) -> Vec2,
) -> Vec<(u32, Vec2)> {
    let side = EQUIPMENT.width();
    let mut pieces = Vec::new();
    let mut y = EQUIPMENT_RIGHT_FROM;
    for _ in 0..EQUIPMENT_RIGHT {
        let piece = if dice.below(100) > 40 {
            34
        } else {
            at_random(dice, (34, 2))
        };
        pieces.push((piece, Vec2::new(side - anchors(piece)[2], y)));
        y += size(piece).y;
    }
    let mut x = -1.0;
    let (first, last, range) = EQUIPMENT_BOTTOM;
    for (step, &top) in EQUIPMENT_TOP.iter().enumerate() {
        if step == 3 {
            x += 3.0;
        }
        pieces.push((top, Vec2::new(x, -anchors(top)[1])));
        let bottom = match step {
            0 => first,
            3 => {
                x -= 3.0;
                last
            }
            _ => at_random(dice, range),
        };
        pieces.push((bottom, Vec2::new(x, side - anchors(bottom)[1])));
        x += size(bottom).x;
    }
    pieces
}

/// A left click on the sort's button on the items' page while the windows show plays its click
/// (a `cUI_Button2`, seen, #1671), turns the button's state and sorts the backpack's grid in it
/// (`cInventoryEntry::autoSortItems`, `0x5DB6B0`, `0x6C61C0`, #1321, #1669): by the items'
/// categories and areas, at their first fits by rows where the state is set, else by columns;
/// the grid as it was where the sort leaves an item out.
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its UI, settings, pack, and sort context resources as arguments"
)]
fn sort(
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (shown, page, images): (Res<Shown>, Res<Page>, Res<UiImages>),
    modals: Modals,
    menu: Option<Res<sort_menu::SortMenu>>,
    settings: Option<Res<crate::settings::Settings>>,
    (mut pack, mut by_rows): (ResMut<crate::pickup::Pack>, ResMut<SortByRows>),
    (sort_read, mut sounds): (sort_menu::SortRead, MessageWriter<crate::sfx::Play>),
) {
    if modals.blocks()
        || menu.as_deref().is_some_and(|menu| menu.open.is_some())
        || !shown.0
        || page.0 != 0
        || !buttons.just_pressed(MouseButton::Left)
    {
        return;
    }
    let corner = INVENTORY.min + SORT.1;
    let size = images.size(sort_image(by_rows.0));
    let on_button = screen_point(&pointer, &ui_scale, &windows)
        .is_some_and(|at| Rect::from_corners(corner, corner + size).contains(at));
    if !on_button {
        return;
    }
    // Not followed (#6663): in a network game a second auto-sort click within 2 s waits 5 s
    // (0x6C61C0).
    play(&mut sounds, CLICK);
    let mode = sort_menu::mode_of(settings.as_deref(), sort_menu::Target::Backpack);
    by_rows.0 = !by_rows.0;
    let pack = &mut pack.pack;
    if sort_read.sort_container(&pack.items, &mut pack.grid, mode, by_rows.0) {
        let by = if by_rows.0 { "rows" } else { "columns" };
        info!("inventory: the backpack sorted by {by} ({})", mode.as_str());
    } else {
        info!("inventory: the backpack left as it was: the sort leaves an item out");
    }
}

/// The sort's button's tooltip: its text (`0x6C6A1D`) and its top left corner from the button's
/// (`0x6C63C0`, the style `0xB`).
pub(crate) const SORT_TIP: &str = "UI_TOOLTIP_AUTOSORT";
pub(crate) const SORT_TIP_FROM: Vec2 = Vec2::new(60.0, 24.0);

/// The sort's button's tooltip (#2772), shown on the items' page once the pointer rests on the
/// button a third of a second and taken away as it leaves, switches page, or the window hides
/// (`tooltip::Rest`, `0x6C63C0`), with the border.
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy tooltip system takes its UI, settings, menu, and asset resources as arguments"
)]
fn sort_tip(
    mut commands: Commands,
    time: Res<Time<Real>>,
    (shown, page, by_rows): (Res<Shown>, Res<Page>, Option<Res<SortByRows>>),
    (menu, settings): (
        Option<Res<sort_menu::SortMenu>>,
        Option<Res<crate::settings::Settings>>,
    ),
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (images, assets, texts): (Option<Res<UiImages>>, Res<AssetServer>, Option<Res<Texts>>),
    tips: Query<Entity, With<crate::tooltip::TipRoot>>,
    mut rest: Local<crate::tooltip::Rest>,
) {
    let corner = INVENTORY.min + SORT.1;
    let sort_size = images
        .as_deref()
        .map(|images| images.size(sort_image(by_rows.as_deref().is_some_and(|b| b.0))));
    let over = shown.0
        && page.0 == 0
        && menu.as_deref().is_none_or(|menu| menu.open.is_none())
        && sort_size
            .zip(screen_point(&pointer, &ui_scale, &windows))
            .is_some_and(|(size, at)| Rect::from_corners(corner, corner + size).contains(at));
    let (gone, due) = rest.step(over.then_some(0), time.elapsed_secs());
    if gone {
        for tip in &tips {
            commands.entity(tip).try_despawn();
        }
    }
    if due.is_none() {
        return;
    }
    let Some(text) = texts.as_deref().and_then(|texts| texts.named(SORT_TIP)) else {
        return;
    };
    let mode = sort_menu::mode_of(settings.as_deref(), sort_menu::Target::Backpack);
    let label = sort_menu::tooltip_text(text, mode);
    let panel = crate::tooltip::spawn_tip_left_in(
        &mut commands,
        &assets,
        (&label, corner + SORT_TIP_FROM),
        crate::tooltip::Frame::Screen,
    );
    if let Some(images) = images {
        crate::tooltip::add_border(&mut commands, (&images, &assets), panel);
    }
}

/// The sort's button's picture and visibility (`0x6C63C0`): shown on the items' page alone, its
/// image updated as its sort state turns.
fn sort_picture(
    mut commands: Commands,
    (by_rows, page): (Res<SortByRows>, Res<Page>),
    (images, assets): (Res<UiImages>, Res<AssetServer>),
    mut buttons: Query<(Entity, &mut Visibility), With<SortButton>>,
) {
    let visibility = if page.0 == 0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for (button, mut vis) in &mut buttons {
        vis.set_if_neq(visibility);
        if by_rows.is_changed() {
            let picture = bar::piece(&images, &assets, sort_image(by_rows.0), SORT.1, Vec2::ZERO);
            commands.entity(button).insert(picture);
        }
    }
}

/// The page-select sound queued by [`toggle`] as the windows open, emitted after
/// [`SHEET_SHOWS`] inside [`show`] (docs/re/sound.md, "The interface").
#[derive(Resource, Default)]
pub(crate) struct PendingPageSound(Option<u32>);

/// Suppresses the next [`page_sounds`] emission once (set when another window switches `Page`
/// while playing its own page-select sound, such as `blacksmith::open`).
#[derive(Resource, Default)]
pub(crate) struct SuppressPageSound(pub bool);

/// `I` and the bar's inventory button show and hide the windows (`0x6C5A50`), and Esc hides
/// them; F and C show them on the combat arts' and the combos' pages, the original's
/// Quickstart's windows, or hide them from those pages (#1596); the keys taken from the game; not
/// while the world map shows (`0x757840`). The windows shown select their page with its sound
/// (the items' by `0x729940(0)`), after their tab sheet's ([`show`]); hidden, they play
/// nothing; the button plays its click (seen, #1767).
pub(crate) fn toggle(
    mut keys: crate::controls::KeysMut,
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    images: Res<UiImages>,
    (mut shown, map, modals): (ResMut<Shown>, Res<crate::world_map::Map>, Modals),
    (mut page, mut opening, mut pending): (ResMut<Page>, ResMut<Opening>, ResMut<PendingPageSound>),
    mut sounds: MessageWriter<sfx::Play>,
) {
    if map.shown || modals.blocks() {
        return;
    }
    let wanted = [
        (
            crate::controls::Action::CombatArts,
            crate::spells_page::PAGE,
        ),
        (crate::controls::Action::Combos, crate::combos_page::PAGE),
    ]
    .into_iter()
    .find(|&(action, _)| keys.take(action))
    .map(|(_, page)| page);
    if let Some(wanted) = wanted {
        if shown.0 && page.0 != wanted {
            page.0 = wanted;
            return;
        }
        shown.0 = !shown.0;
        opening.0 = Some(wanted);
        pending.0 = shown.0.then(|| page_sound(wanted));
        return;
    }
    let pressed = keys.take(crate::controls::Action::Inventory);
    let clicked = buttons.just_pressed(MouseButton::Left)
        && screen_point(&pointer, &ui_scale, &windows).is_some_and(|at| {
            let (index, corner) = bar::INVENTORY_BUTTON;
            Rect::from_corners(corner, corner + images.size(index)).contains(at)
        });
    // Esc closes the windows after the world map and the quest book, which take it first, and
    // before the pause's menu (`cUI_Manager::handleEsc`, `0x7572C0`, #1592).
    let escaped = shown.0 && keys.take(crate::controls::Action::Back);
    if !(pressed || clicked || escaped) {
        return;
    }
    if clicked {
        play(&mut sounds, CLICK);
    }
    shown.0 = !shown.0;
    pending.0 = shown.0.then_some(ITEMS_PAGE);
}

/// The pointer on the original's screen, centred along the window's width as the bar is.
pub(crate) fn screen_point(
    pointer: &Pointer,
    ui_scale: &UiScale,
    windows: &Query<&Window>,
) -> Option<Vec2> {
    let at = pointer.0?;
    let window = windows.single().ok()?;
    let scale = ui_scale.0.max(0.01);
    let width = window.width() / scale;
    let at = at / scale;
    Some(Vec2::new(at.x - (width - bar::SCREEN.x) / 2.0, at.y))
}

/// Makes the windows as they show, with their tab sheet's pages' sounds in its order, whichever
/// way they show (a key, the bar's button, a stash's or a trader's window; seen, #1767), and
/// takes them away as they hide, in silence.
pub(crate) fn show(
    mut commands: Commands,
    (shown, mut page, mut opening, mut pending): (
        Res<Shown>,
        ResMut<Page>,
        ResMut<Opening>,
        ResMut<PendingPageSound>,
    ),
    (screens, by_rows): (Query<Entity, With<Screen>>, Res<SortByRows>),
    (images, assets, texts): (Res<UiImages>, Res<AssetServer>, Option<Res<Texts>>),
    mut dice: Local<Option<Rng>>,
    mut sounds: MessageWriter<sfx::Play>,
) {
    if !shown.is_changed() {
        return;
    }
    for screen in &screens {
        commands.entity(screen).despawn();
    }
    let wanted = opening.0.take();
    let select_sound = pending.0.take();
    if !shown.0 {
        // Not followed (#6662): hide UI_WND_TRADE when inventory hides (0x6C5A50, 0x75AA30).
        return;
    }
    page.0 = wanted.unwrap_or(0);
    for id in SHEET_SHOWS {
        play(&mut sounds, id);
    }
    if let Some(id) = select_sound {
        play(&mut sounds, id);
    }
    let dice = dice.get_or_insert_with(|| crate::seed::dice(1267));
    let anchors = |index| images.anchors(index);
    let size = |index| images.size(index);
    let piece = |index: u32, at: Vec2| bar::piece(&images, &assets, index, at, Vec2::ZERO);
    let font: Handle<Font> = assets.load_tracked(FONT);
    let screen = commands
        .spawn((
            Screen,
            crate::cinema::Interface,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Px(0.0),
                margin: UiRect::left(Val::Px(-bar::SCREEN.x / 2.0)),
                width: Val::Px(bar::SCREEN.x),
                height: Val::Px(bar::SCREEN.y),
                ..default()
            },
            Pickable::IGNORE,
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    let window = |rect: Rect| (bar::placed(rect.min, rect.size()), Pickable::IGNORE);
    let inventory = commands
        .spawn((window(INVENTORY), UiName::new(crate::ui_tree::INVENTORY)))
        .id();
    let equipment = commands
        .spawn((
            window(EQUIPMENT),
            EquipmentWindow,
            UiName::new(crate::ui_tree::EQUIPMENT),
        ))
        .id();
    commands
        .entity(screen)
        .add_children(&[inventory, equipment]);
    // The equipment's ornament under its frame.
    let (mut ornament, node) = piece(ORNAMENT, Vec2::ZERO);
    ornament.color = Color::srgba(1.0, 1.0, 1.0, ORNAMENT_ALPHA);
    let ornament = commands.spawn((ornament, node, Pickable::IGNORE)).id();
    commands.entity(equipment).add_child(ornament);
    for (index, at) in equipment_frame(dice, anchors, size) {
        let child = commands.spawn((piece(index, at), Pickable::IGNORE)).id();
        commands.entity(equipment).add_child(child);
    }
    for (index, at) in inventory_frame(dice, anchors, size) {
        let child = commands.spawn((piece(index, at), Pickable::IGNORE)).id();
        commands.entity(inventory).add_child(child);
    }
    let sort = commands
        .spawn((
            piece(sort_image(by_rows.0), SORT.1),
            if page.0 == 0 {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
            Pickable::IGNORE,
            crate::control_glow::Glows,
            SortButton,
            UiName::aliased("DEFAULT_BUTTON", "sort"),
        ))
        .id();
    commands.entity(inventory).add_child(sort);
    // The tabs above the window, tiled from images 105, 107 and 106.
    let labels: Vec<String> = TAB_TEXTS
        .iter()
        .map(|key| {
            texts
                .as_deref()
                .and_then(|texts| texts.named(key))
                .unwrap_or(key)
                .to_owned()
        })
        .collect();
    let (tabs, each) = spawn_tabs(&mut commands, (&images, &assets), &font, &labels);
    commands
        .entity(tabs)
        .insert(UiName::new("UI_TABSHEET_INVENTORY"));
    commands.entity(inventory).add_child(tabs);
    for ((index, tab), page) in (0_u8..).zip(each).zip(TAB_PAGES) {
        commands.entity(tab).insert((Tab(index), UiName::new(page)));
    }
}

/// The `(image, x)` sequence that `cUI_TabControl`'s draw (`0x728800`) lays for a tab of width
/// `width`: left cap [`TAB_LEFT`] at `0`, middle tile [`TAB_MID`] repeated while
/// `width − left − right > 0`, and right cap [`TAB_RIGHT`] after the last tile.
fn tab_tiles(width: f32, left: f32, mid: f32, right: f32) -> Vec<(u32, f32)> {
    let mut tiles = vec![(TAB_LEFT, 0.0)];
    let mut x = left;
    let mut remaining = width - left - right;
    if mid > 0.0 {
        while remaining > 0.0 {
            tiles.push((TAB_MID, x));
            x += mid;
            remaining -= mid;
        }
    }
    tiles.push((TAB_RIGHT, x));
    tiles
}

/// A tab sheet's tabs (`cUI_TabSheet`, `0x729980`; `cUI_TabControl`, `0x728800`;
/// docs/decisions/interface.md, "Texts placed by Bevy's layout") of `labels`, in a row standing
/// above its sheet's top left: each in its stored case over the tiled `105`/`107`/`106` pieces
/// at their native 43 px height; the row and each tab.
pub(crate) fn spawn_tabs(
    commands: &mut Commands,
    (images, assets): (&UiImages, &AssetServer),
    font: &Handle<Font>,
    labels: &[String],
) -> (Entity, Vec<Entity>) {
    let tabs = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(TAB_TOP),
                column_gap: Val::Px(TAB_GAP),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let left_w = images.size(TAB_LEFT).x;
    let mid_w = images.size(TAB_MID).x;
    let right_w = images.size(TAB_RIGHT).x;
    let mut each = Vec::new();
    for label in labels {
        let tab = commands
            .spawn((
                Node {
                    min_width: Val::Px(TAB_WIDTH),
                    height: Val::Px(TAB_HEIGHT),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::FlexStart,
                    overflow: Overflow::visible(),
                    ..default()
                },
                SheetTab::default(),
                Pickable::IGNORE,
            ))
            .with_children(|tab| {
                let id = tab.target_entity();
                // The tiled `105`/`107`/`106` background behind the label, overflowing the
                // `w × 19` control rectangle down 4 px over the window top.
                tab.spawn((
                    TabFrame {
                        tab: id,
                        width: TAB_WIDTH,
                    },
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        top: Val::Px(0.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|frame| {
                    for (index, x) in tab_tiles(TAB_WIDTH, left_w, mid_w, right_w) {
                        let (image, node) =
                            bar::piece(images, assets, index, Vec2::new(x, 0.0), Vec2::ZERO);
                        frame.spawn((image, node, Pickable::IGNORE));
                    }
                });
                // The label knows its tab, whose state and place colour it; shifted +1 down so
                // foreground lies at `(x, y + 1)` and its `(2, 3)` shadow at `(x + 2, y + 4)`.
                tab.spawn((
                    Node {
                        height: Val::Px(TAB_HEIGHT),
                        padding: UiRect::horizontal(Val::Px(TAB_ROOM)),
                        top: Val::Px(TAB_HOVER_SHIFT),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_child((
                    Text::new(label.clone()),
                    TextFont {
                        font: font.clone().into(),
                        font_size: FontSize::Px(TAB_FONT),
                        ..default()
                    },
                    TextColor(TAB_PLAIN),
                    TextShadow {
                        offset: TAB_SHADOW.0,
                        color: TAB_SHADOW.1,
                    },
                    TabLabel(id),
                    Pickable::IGNORE,
                ));
            })
            .id();
        commands.entity(tabs).add_child(tab);
        each.push(tab);
    }
    (tabs, each)
}

/// Retiles each tab's `105`/`107`/`106` background pieces once Bevy computes a layout width
/// different from what it was tiled for (`0x728800`).
fn tile_tabs(
    mut commands: Commands,
    (images, assets): (Res<UiImages>, Res<AssetServer>),
    tabs: Query<&ComputedNode, With<SheetTab>>,
    mut frames: Query<(Entity, &mut TabFrame, Option<&Children>)>,
) {
    let left_w = images.size(TAB_LEFT).x;
    let mid_w = images.size(TAB_MID).x;
    let right_w = images.size(TAB_RIGHT).x;
    for (entity, mut frame, children) in &mut frames {
        let Ok(node) = tabs.get(frame.tab) else {
            continue;
        };
        let width = (node.size().x * node.inverse_scale_factor()).round();
        if width <= 0.0 || (width - frame.width).abs() < 0.5 {
            continue;
        }
        frame.width = width;
        if let Some(children) = children {
            for child in children.iter() {
                commands.entity(child).despawn();
            }
        }
        let mut pieces = Vec::new();
        for (index, x) in tab_tiles(width, left_w, mid_w, right_w) {
            let (image, node) = bar::piece(&images, &assets, index, Vec2::new(x, 0.0), Vec2::ZERO);
            pieces.push(commands.spawn((image, node, Pickable::IGNORE)).id());
        }
        commands.entity(entity).add_children(&pieces);
    }
}

/// Whether physical pointer `point` lies in a tab's control rectangle shifted down by `shift`
/// logical UI pixels (`[x, x + w] × [y + shift, y + shift + h]`).
fn tab_hit(node: &ComputedNode, transform: &UiGlobalTransform, point: Vec2, shift: f32) -> bool {
    let inv = node.inverse_scale_factor();
    let shift_phys = if inv > 0.0 { shift / inv } else { shift };
    node.contains_point(*transform, point - Vec2::new(0.0, shift_phys))
}

/// Whether physical pointer `point` hovers a tab's label (`0x728D2A`–`0x728DF0`:
/// `[x, x + w] × [y + 1, y + 1 + h]`).
fn tab_hovered(node: &ComputedNode, transform: &UiGlobalTransform, point: Vec2) -> bool {
    tab_hit(node, transform, point, TAB_HOVER_SHIFT)
}

/// Whether physical pointer `point` hits a tab's click rectangle (`0x728350`:
/// `[x, x + w] × [y + 4, y + 4 + h]`).
pub(crate) fn tab_clicked(node: &ComputedNode, transform: &UiGlobalTransform, point: Vec2) -> bool {
    tab_hit(node, transform, point, TAB_CLICK_SHIFT)
}

/// Whether a left or right mouse press occurred this frame (`cUI_TabControl`, `0x728350`).
pub(crate) fn tab_pressed(buttons: &ButtonInput<MouseButton>) -> bool {
    buttons.just_pressed(MouseButton::Left) || buttons.just_pressed(MouseButton::Right)
}

/// A tab's click rectangle (`[x, x + w] × [y + 4, y + 4 + h]`) in 1024 × 768 screen pixels.
fn tab_click_rect(
    node: &ComputedNode,
    transform: &UiGlobalTransform,
    window: &Window,
    ui_scale: f32,
) -> Option<Rect> {
    let size = node.size();
    if size.x <= 0.0 || size.y <= 0.0 {
        return None;
    }
    let scale = ui_scale.max(0.01);
    let to_screen = 1.0 / (window.scale_factor() * scale);
    let offset = Vec2::new((window.width() / scale - bar::SCREEN.x) / 2.0, 0.0);
    let half = size * 0.5;
    let shift = Vec2::new(0.0, TAB_CLICK_SHIFT);
    let min = (transform.translation - half) * to_screen - offset + shift;
    let max = (transform.translation + half) * to_screen - offset + shift;
    Some(Rect::from_corners(min, max))
}

/// Colours each tab's label as the tab control's draw does (`0x728800`, `0x728D2A`–`0x728DF0`):
/// white on the selected page's tab, else paler under the pointer than elsewhere ([`tab_colour`]).
fn tint_tabs(
    (pointer, windows): (Res<Pointer>, Query<&Window>),
    tabs: Query<(&SheetTab, &ComputedNode, &UiGlobalTransform)>,
    mut labels: Query<(&TabLabel, &mut TextColor)>,
) {
    // The pointer in the window's physical pixels, as the interface's nodes lie.
    let point = pointer
        .0
        .zip(windows.single().ok())
        .map(|(at, window)| at * window.scale_factor());
    for (label, mut colour) in &mut labels {
        let Ok((tab, node, transform)) = tabs.get(label.0) else {
            continue;
        };
        let over = point.is_some_and(|point| tab_hovered(node, transform, point));
        colour.set_if_neq(TextColor(tab_colour(tab.0, over)));
    }
}

/// A tab's label's colour: on the selected page's tab, `chosen`, else under the pointer, `over`.
fn tab_colour(chosen: bool, over: bool) -> Color {
    match (chosen, over) {
        (true, _) => TAB_CHOSEN,
        (false, true) => TAB_POINTED,
        (false, false) => TAB_PLAIN,
    }
}

/// Marks the inventory's tab of the page shown the selected one.
fn choose_tab(page: Res<Page>, mut tabs: Query<(&Tab, &mut SheetTab)>) {
    for (tab, mut sheet) in &mut tabs {
        sheet.set_if_neq(SheetTab::of(tab.0 == page.0));
    }
}

/// A left or right click on a tab shows its page (`cUI_TabControl`, `0x728350`, `0x729260`).
fn select(
    buttons: Res<ButtonInput<MouseButton>>,
    (shown, mut page, modals): (Res<Shown>, ResMut<Page>, Modals),
    (pointer, windows): (Res<Pointer>, Query<&Window>),
    tabs: Query<(&Tab, &ComputedNode, &UiGlobalTransform)>,
) {
    if modals.blocks() || !shown.0 || !tab_pressed(&buttons) {
        return;
    }
    // The pointer in the window's physical pixels, as the interface's nodes lie.
    let (Some(at), Ok(window)) = (pointer.0, windows.single()) else {
        return;
    };
    let point = at * window.scale_factor();
    let Some(tab) = tabs
        .iter()
        .find(|(_, node, transform)| tab_clicked(node, transform, point))
        .map(|(tab, ..)| tab.0)
    else {
        return;
    };
    if page.0 == tab {
        return;
    }
    page.0 = tab;
}

/// The sound of a page that shows while the windows do (a tab, a key; #1722, #1767): the items'
/// `UI_INV_CLOSE01` (`0x6C00F0`, (14, 2, 1)), the spells' (`0x6C1E60`, (14, 2, 2)) and the
/// combos' (`0x6BF3F0`, (14, 2, 3)) `UI_CLICK01`. The windows' show plays their tab sheet's
/// ([`show`]), and their page's select its own ([`toggle`]).
pub(crate) fn page_sounds(
    shown: Res<Shown>,
    page: Res<Page>,
    mut suppress: Option<ResMut<SuppressPageSound>>,
    mut sounds: MessageWriter<sfx::Play>,
    mut last: Local<Option<u8>>,
) {
    let suppressed = suppress
        .as_mut()
        .is_some_and(|suppress| std::mem::take(&mut suppress.0));
    if shown.is_changed() || !shown.0 {
        *last = None;
        return;
    }
    if !suppressed
        && let Some(was) = *last
        && was != page.0
    {
        play(&mut sounds, page_sound(page.0));
    }
    *last = Some(page.0);
}

/// The traders' and the stashes' windows that show with the inventory: a town stash's, a combat
/// master's, a merchant's and a smith's.
type BesideWindows<'w> = (
    Option<Res<'w, crate::town_stash::Opened>>,
    Option<Res<'w, crate::master::Master>>,
    Option<Res<'w, crate::merchant::Merchant>>,
    Option<Res<'w, crate::blacksmith::Blacksmith>>,
);

/// Whether the pointer is off the windows that show, whose clicks do not reach the world: the
/// inventory with its individual tabs above it, the equipment and the statistics (#1521), and any
/// modal beside-window (`UI_WND_CHEST`, `UI_WND_MERCHANT`, blacksmith, `UI_WND_MASTER`), which
/// swallows all world clicks screen-wide (`0x618090` -> `0x75AED0`).
fn off_the_windows(
    shown: Option<Res<Shown>>,
    (images, by_rows, sort_menu): (
        Res<UiImages>,
        Option<Res<SortByRows>>,
        Option<Res<sort_menu::SortMenu>>,
    ),
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    tabs: Query<(&ComputedNode, &UiGlobalTransform), With<SheetTab>>,
    (stash, master, merchant, smith): BesideWindows,
) -> bool {
    if !shown.is_some_and(|shown| shown.0) {
        return true;
    }
    if sort_menu.is_some_and(|menu| menu.open.is_some()) {
        return false;
    }
    // `0x618090` -> `0x75AED0`: while any modal beside-window is open, no click reaches the world.
    // Not followed (#6662): multiplayer `UI_WND_TRADE` (`+0xD8`) is not implemented yet.
    if stash.is_some_and(|stash| stash.0.is_some())
        || master.is_some()
        || merchant.is_some()
        || smith.is_some()
    {
        return false;
    }
    let Ok(window) = windows.single() else {
        return true;
    };
    let Some(at) = screen_point(&pointer, &ui_scale, &windows) else {
        return true;
    };
    let tab_rects: Vec<Rect> = tabs
        .iter()
        .filter_map(|(node, transform)| tab_click_rect(node, transform, window, ui_scale.0))
        .collect();
    let sort_size = images.size(sort_image(by_rows.as_deref().is_some_and(|b| b.0)));
    !over_windows(
        at,
        crate::statistics::close_button(&images),
        sort_size,
        &tab_rects,
    )
}

/// Whether `at` is over the windows that show with the inventory: the inventory, its individual
/// tabs' click rects (`0x728350`), its sort's button, which stands below it but its top two rows
/// (`0x6C627B`), the equipment, and the statistics window with its close button `close`, which
/// stands out of its right edge (#1593).
fn over_windows(at: Vec2, close: Rect, sort_size: Vec2, tabs: &[Rect]) -> bool {
    let sort = INVENTORY.min + SORT.1;
    INVENTORY.contains(at)
        || tabs.iter().any(|tab| tab.contains(at))
        || Rect::from_corners(sort, sort + sort_size).contains(at)
        || EQUIPMENT.contains(at)
        || crate::statistics::WINDOW.contains(at)
        || close.contains(at)
}

/// The windows hidden at each game's start.
fn hide(mut shown: ResMut<Shown>, mut pending: ResMut<PendingPageSound>) {
    shown.0 = false;
    pending.0 = None;
}

/// Resets the inventory UI resources when leaving a game.
fn leave(
    mut shown: ResMut<Shown>,
    mut page: ResMut<Page>,
    mut sort: ResMut<SortByRows>,
    mut opening: ResMut<Opening>,
    mut pending: ResMut<PendingPageSound>,
    mut suppress: ResMut<SuppressPageSound>,
) {
    shown.0 = false;
    *page = Page::default();
    *sort = SortByRows::default();
    *opening = Opening::default();
    pending.0 = None;
    *suppress = SuppressPageSound::default();
}

/// The inventory's windows.
pub struct InventoryPlugin;

impl Plugin for InventoryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Shown>()
            .init_resource::<Page>()
            .init_resource::<SortByRows>()
            .init_resource::<sort_menu::SortMenu>()
            .init_resource::<Opening>()
            .init_resource::<PendingPageSound>()
            .init_resource::<SuppressPageSound>()
            .hold_clicks(off_the_windows)
            .add_systems(OnEnter(AppState::InGame), (hide, sort_menu::reset))
            .add_systems(OnExit(AppState::InGame), (leave, sort_menu::reset))
            .add_systems(
                PreUpdate,
                (
                    sort_menu::close_on_escape
                        .after(InputSystems)
                        .after(crate::console::keys)
                        .after(crate::quest_book::toggle)
                        .before(toggle),
                    toggle
                        .after(InputSystems)
                        .after(crate::console::keys)
                        // The book takes Esc before the inventory (`0x7572C0`).
                        .after(crate::quest_book::toggle),
                )
                    .run_if(in_state(AppState::InGame))
                    .run_if(crate::cinema::free),
            )
            .add_systems(
                Update,
                (
                    show.in_set(Opened),
                    select
                        .in_set(Opened)
                        .in_set(crate::frame::Unpaused)
                        .after(show),
                    page_sounds.after(Opened),
                    (choose_tab, tint_tabs).chain().after(Opened),
                    tile_tabs.after(Opened),
                    sort_menu::handle
                        .in_set(sort_menu::Handled)
                        .in_set(crate::frame::Unpaused)
                        .before(crate::held::Click)
                        .after(Opened),
                    sort_menu::draw.after(sort_menu::Handled),
                    (
                        sort.in_set(crate::frame::Unpaused)
                            .after(sort_menu::Handled),
                        sort_picture,
                    )
                        .chain()
                        .after(Opened),
                    sort_tip.after(sort_menu::Handled).after(Opened),
                )
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pieces' anchors and sizes of the table (`tables/ui_images.ron`): each of the top's
    /// stands 8 over its line, the bottom's 4, and the right's 1 from its left.
    fn anchors(index: u32) -> [f32; 4] {
        match index {
            5 => [102.0, 9.0, 0.0, 0.0],
            12 => [0.0, 9.0, 0.0, 0.0],
            22..=26 | 16 | 17 | 19 => [0.0, 8.0, 0.0, 0.0],
            30 => [0.0, 0.0, 11.0, 0.0],
            28 | 29 | 32 | 33 | 34 | 35 => [0.0, 0.0, 1.0, 0.0],
            _ => [0.0; 4],
        }
    }

    fn size(index: u32) -> Vec2 {
        match index {
            5 => Vec2::new(103.0, 20.0),
            32 => Vec2::new(16.0, 16.0),
            33 => Vec2::new(16.0, 14.0),
            28..=30 => Vec2::new(16.0, 32.0),
            34 => Vec2::new(6.0, 32.0),
            35 => Vec2::new(19.0, 32.0),
            50 => Vec2::new(64.0, 19.0),
            60 => Vec2::new(64.0, 23.0),
            61 => Vec2::new(70.0, 18.0),
            _ => Vec2::new(64.0, 20.0),
        }
    }

    #[test]
    fn the_sorts_button_shows_its_state() {
        // Seen in the original: two arrows to the right at a game's start, an arrow down after
        // a sort by rows.
        assert_eq!(sort_image(SortByRows::default().0), 71);
        assert_eq!(sort_image(true), 73);
    }

    #[test]
    fn the_inventorys_frame_stands_on_its_edges() {
        let mut dice = Rng::of(0, 0, 1);
        let pieces = inventory_frame(&mut dice, anchors, size);
        assert_eq!(pieces.len(), 2 * STEPS + RIGHT_PIECES);
        // The top's first piece raised by its anchor, the bottom's first on the window's foot.
        assert_eq!(pieces[0], (5, Vec2::new(0.0, -9.0)));
        assert_eq!(pieces[1], (3, Vec2::new(0.0, 256.0)));
        // The steps go by the bottom pieces' widths; the last ones their own.
        assert_eq!(pieces[2].1.x, 64.0);
        assert_eq!(pieces[18].0, 12);
        assert_eq!(pieces[19].0, 13);
        assert!(
            pieces[2..18]
                .iter()
                .step_by(2)
                .all(|(i, _)| (22..=26).contains(i))
        );
        assert!(
            pieces[3..18]
                .iter()
                .step_by(2)
                .all(|(i, _)| (15..=19).contains(i))
        );
        // The right edge from 4 down at the pieces' second anchors.
        assert_eq!(pieces[20], (32, Vec2::new(640.0, 4.0)));
        assert_eq!(pieces[21].1.y, 20.0);
        assert_eq!(pieces.last().map(|p| p.0), Some(33));
    }

    #[test]
    fn the_equipments_frame_closes_its_square() {
        let mut dice = Rng::of(0, 0, 2);
        let pieces = equipment_frame(&mut dice, anchors, size);
        assert_eq!(pieces.len(), EQUIPMENT_RIGHT + 8);
        assert!(
            pieces[..EQUIPMENT_RIGHT]
                .iter()
                .all(|(i, _)| *i == 34 || *i == 35)
        );
        assert_eq!(pieces[0].1, Vec2::new(255.0, 10.0));
        // The top from −1, its last 3 along, and the bottom's last 3 back.
        let top: Vec<u32> = pieces[EQUIPMENT_RIGHT..]
            .iter()
            .step_by(2)
            .map(|(i, _)| *i)
            .collect();
        assert_eq!(top, EQUIPMENT_TOP);
        assert_eq!(pieces[EQUIPMENT_RIGHT].1.x, -1.0);
        let last_top = pieces[EQUIPMENT_RIGHT + 6];
        let last_bottom = pieces[EQUIPMENT_RIGHT + 7];
        assert_eq!(last_top.1.x, last_bottom.1.x + 3.0);
        assert_eq!(last_bottom.0, 61);
    }

    #[test]
    fn the_pages_sound_as_the_originals_tab_sheet_shows_them() {
        // The items page's (14, 2, 1) of the value 0, the others' `UI_CLICK01`.
        assert_eq!([0, 1, 2].map(page_sound), [ITEMS_PAGE, CLICK, CLICK]);
        assert_eq!(
            [crate::spells_page::PAGE, crate::combos_page::PAGE].map(page_sound),
            [CLICK, CLICK]
        );
        // The windows shown by `I`: the sheet's four and the items page's select (seen).
        let shown: Vec<u32> = SHEET_SHOWS.into_iter().chain([page_sound(0)]).collect();
        assert_eq!(shown, [7112, 7000, 7000, 7112, 7112]);
    }

    #[test]
    fn the_buttons_out_of_the_windows_hold_their_clicks() {
        // The statistics window's close button, 34 wide at (898, 10), out of its right edge.
        let close = Rect::from_corners(Vec2::new(898.0, 10.0), Vec2::new(932.0, 44.0));
        let sort_size = Vec2::splat(34.0);
        let sort = INVENTORY.min + SORT.1;
        let tabs = [
            Rect::from_corners(Vec2::new(0.0, 353.0), Vec2::new(128.0, 372.0)),
            Rect::from_corners(Vec2::new(144.0, 353.0), Vec2::new(311.0, 372.0)),
            Rect::from_corners(Vec2::new(327.0, 353.0), Vec2::new(455.0, 372.0)),
        ];
        for at in [
            sort + Vec2::splat(1.0),
            sort + sort_size - Vec2::splat(1.0),
            Vec2::new(930.0, 26.0),
            Vec2::new(64.0, 360.0),
            Vec2::new(220.0, 360.0),
            Vec2::new(390.0, 360.0),
        ] {
            assert!(over_windows(at, close, sort_size, &tabs), "{at}");
        }
        // The world beside them, including right of the Combos tab and between tabs.
        assert!(!over_windows(
            sort + Vec2::new(sort_size.x + 1.0, 30.0),
            close,
            sort_size,
            &tabs
        ));
        assert!(!over_windows(
            Vec2::new(935.0, 26.0),
            close,
            sort_size,
            &tabs
        ));
        assert!(!over_windows(
            Vec2::new(550.0, 360.0),
            close,
            sort_size,
            &tabs
        ));
        assert!(!over_windows(
            Vec2::new(136.0, 360.0),
            close,
            sort_size,
            &tabs
        ));
    }

    #[test]
    fn equipment_frame_rolls_below_100_not_101() {
        /// Scripted dice recording every `below(bound)` call and returning `raw % bound`.
        struct Scripted {
            raws: std::collections::VecDeque<u32>,
            bounds: Vec<u32>,
        }
        impl Dice for Scripted {
            fn below(&mut self, bound: u32) -> u32 {
                self.bounds.push(bound);
                self.raws.pop_front().unwrap_or(0) % bound
            }
        }
        // Row 0: raw 100 -> 100 % 100 == 0 <= 40, takes 34/35 branch and consumes `below(2)` -> 35.
        //        (With wrong bound 101, 100 % 101 == 100 > 40 would skip `below(2)` and yield 34.)
        // Row 1: raw 40 -> 40 <= 40, consumes `below(2)` -> 35.
        // Row 2: raw 41 -> 41 > 40, picks 34 without consuming `below(2)`.
        // Remaining 5 right-edge pieces: raw 50 -> 34 without second draw; 2 bottom pieces: raw 0.
        let mut dice = Scripted {
            raws: [100, 1, 40, 1, 41, 50, 50, 50, 50, 50, 0, 0].into(),
            bounds: Vec::new(),
        };
        let pieces = equipment_frame(&mut dice, anchors, size);
        assert_eq!(pieces[0].0, 35);
        assert_eq!(pieces[1].0, 35);
        assert_eq!(pieces[2].0, 34);
        assert_eq!(
            dice.bounds,
            vec![100, 2, 100, 2, 100, 100, 100, 100, 100, 100, 5, 5]
        );
    }

    #[test]
    fn sort_button_hidden_and_inactive_on_spells_and_combos_pages() {
        use opensacred_rules::drops::{Dropped, Kind};
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<Font>()
        .init_asset::<Image>()
        .insert_resource(UiImages::for_test_entries(&[
            (usize::try_from(SORT.0).unwrap(), [0, 0, 34, 34], [false; 2]),
            (
                usize::try_from(SORT_BY_ROWS).unwrap(),
                [0, 0, 34, 34],
                [false; 2],
            ),
        ]))
        .insert_resource(Shown(true))
        .init_resource::<Page>()
        .insert_resource(Opening(Some(1)))
        .init_resource::<SortByRows>()
        .init_resource::<PendingPageSound>()
        .insert_resource(crate::drops::Tables::of_items(&[(5171, 9, 0)]))
        .insert_resource(Texts::of(&format!(
            "{} = Auto Sort\n",
            opensacred_data::text::message(SORT_TIP)
        )))
        .init_resource::<ButtonInput<MouseButton>>()
        .insert_resource(Pointer(Some(INVENTORY.min + SORT.1 + Vec2::splat(10.0))))
        .insert_resource(UiScale(1.0))
        .add_message::<sfx::Play>();
        let mut pack = crate::pickup::Pack::default();
        assert!(pack.take(
            Dropped {
                kind: Kind::Other,
                item: 5171,
                level: 1,
                key: 16,
                quality: 0,
                amount: 1,
                values: None,
                named: None,
                socketed: Vec::new(),
                name_key: 0,
                script: None,
            },
            (1, 1),
        ));
        let before_grid = pack.grid.clone();
        app.insert_resource(pack);
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..Window::default()
        });

        app.world_mut().run_system_cached(show).unwrap();
        assert_eq!(app.world().resource::<Page>().0, 1);
        app.world_mut()
            .resource_mut::<Messages<sfx::Play>>()
            .clear();

        let sort_vis = |app: &mut App| {
            app.world_mut()
                .query_filtered::<&Visibility, With<SortButton>>()
                .single(app.world())
                .copied()
                .unwrap()
        };
        // Spells page: sort button hidden, click does nothing and emits no sound, hover spawns no tip.
        assert_eq!(sort_vis(&mut app), Visibility::Hidden);
        for target_page in [1_u8, 2] {
            app.world_mut().resource_mut::<Page>().0 = target_page;
            app.world_mut().run_system_cached(sort_picture).unwrap();
            assert_eq!(sort_vis(&mut app), Visibility::Hidden);

            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Left);
            app.world_mut().insert_resource(buttons);
            app.world_mut().run_system_cached(sort).unwrap();
            assert_eq!(
                app.world().resource::<crate::pickup::Pack>().grid,
                before_grid
            );
            assert!(!app.world().resource::<SortByRows>().0);
            assert!(
                app.world_mut()
                    .resource_mut::<Messages<sfx::Play>>()
                    .drain()
                    .next()
                    .is_none()
            );

            // Advance real time past tooltip rest threshold while hovering sort rect.
            app.world_mut()
                .resource_mut::<Time<Real>>()
                .advance_by(std::time::Duration::from_secs(1));
            app.world_mut().run_system_cached(sort_tip).unwrap();
            let tip_count = app
                .world_mut()
                .query_filtered::<Entity, With<crate::tooltip::TipRoot>>()
                .iter(app.world())
                .count();
            assert_eq!(tip_count, 0);
        }

        // Switching to items page reveals the sort button and enables click and tooltip.
        app.world_mut().resource_mut::<Page>().0 = 0;
        app.world_mut().run_system_cached(sort_picture).unwrap();
        assert_eq!(sort_vis(&mut app), Visibility::Inherited);
        let mut buttons = ButtonInput::<MouseButton>::default();
        buttons.press(MouseButton::Left);
        app.world_mut().insert_resource(buttons);
        app.world_mut().run_system_cached(sort).unwrap();
        assert!(app.world().resource::<SortByRows>().0);
        assert_eq!(
            app.world_mut()
                .resource_mut::<Messages<sfx::Play>>()
                .drain()
                .count(),
            1
        );
    }

    #[test]
    fn sort_hit_tip_and_over_windows_follow_ui_images_size() {
        let images = UiImages::for_test_entries(&[
            (usize::try_from(SORT.0).unwrap(), [0, 0, 48, 48], [false; 2]),
            (
                usize::try_from(SORT_BY_ROWS).unwrap(),
                [0, 0, 48, 48],
                [false; 2],
            ),
        ]);
        let at = INVENTORY.min + SORT.1 + Vec2::new(40.0, 40.0);
        assert!(over_windows(at, Rect::EMPTY, images.size(SORT.0), &[]));

        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<Font>()
        .init_asset::<Image>()
        .insert_resource(images)
        .insert_resource(Shown(true))
        .insert_resource(Page(0))
        .init_resource::<SortByRows>()
        .init_resource::<crate::pickup::Pack>()
        .insert_resource(crate::drops::Tables::of_items(&[]))
        .insert_resource(Texts::of(&format!(
            "{} = Auto Sort\n",
            opensacred_data::text::message(SORT_TIP)
        )))
        .insert_resource(Pointer(Some(at)))
        .insert_resource(UiScale(1.0))
        .add_message::<sfx::Play>();
        let mut buttons = ButtonInput::<MouseButton>::default();
        buttons.press(MouseButton::Left);
        app.insert_resource(buttons);
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..Window::default()
        });

        app.world_mut().run_system_cached(sort).unwrap();
        assert!(app.world().resource::<SortByRows>().0);

        // Two steps past tooltip rest duration spawn TipRoot at (40, 40) inside the 48x48 button.
        app.world_mut().run_system_cached(sort_tip).unwrap();
        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(std::time::Duration::from_secs(1));
        app.world_mut().run_system_cached(sort_tip).unwrap();
        let tip_count = app
            .world_mut()
            .query_filtered::<Entity, With<crate::tooltip::TipRoot>>()
            .iter(app.world())
            .count();
        assert_eq!(tip_count, 1);
    }

    #[test]
    fn tabs_tile_105_107_106_keep_case_hit_shift_and_open_world_beside_tabs() {
        // 0x728800 tiling: w=128 -> 105@0, 4×107@42..75, 106@86 (total 128); w=167 -> 8×107, 106@130.
        assert_eq!(
            tab_tiles(128.0, 42.0, 11.0, 42.0),
            vec![
                (105, 0.0),
                (107, 42.0),
                (107, 53.0),
                (107, 64.0),
                (107, 75.0),
                (106, 86.0),
            ]
        );
        let wide = tab_tiles(167.0, 42.0, 11.0, 42.0);
        assert_eq!(wide.len(), 10);
        assert_eq!(wide.first(), Some(&(105, 0.0)));
        assert_eq!(wide.last(), Some(&(106, 130.0)));

        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<Font>()
        .init_asset::<Image>()
        .insert_resource(UiImages::for_test_entries(&[
            (
                usize::try_from(TAB_LEFT).unwrap(),
                [0, 0, 42, 43],
                [false; 2],
            ),
            (
                usize::try_from(TAB_MID).unwrap(),
                [0, 0, 11, 43],
                [false; 2],
            ),
            (
                usize::try_from(TAB_RIGHT).unwrap(),
                [0, 0, 42, 43],
                [false; 2],
            ),
        ]))
        .insert_resource(Shown(true))
        .insert_resource(Page(0))
        .init_resource::<UiScale>()
        .init_resource::<Pointer>()
        .init_resource::<ButtonInput<MouseButton>>();
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..Window::default()
        });

        use bevy::ecs::system::RunSystemOnce;
        let labels = vec![
            "Items".to_owned(),
            "Combat Arts".to_owned(),
            "Combos".to_owned(),
        ];
        let font = Handle::<Font>::default();
        let labels_for_spawn = labels.clone();
        let (row, each) = app
            .world_mut()
            .run_system_once(
                move |mut commands: Commands, images: Res<UiImages>, assets: Res<AssetServer>| {
                    spawn_tabs(&mut commands, (&images, &assets), &font, &labels_for_spawn)
                },
            )
            .unwrap();

        // Row geometry: y = -39, column_gap = 16.
        let row_node = app.world().get::<Node>(row).unwrap();
        assert_eq!(row_node.top, Val::Px(-39.0));
        assert_eq!(row_node.column_gap, Val::Px(16.0));
        // Each tab: height = 19, stored case preserved (not uppercased).
        for &tab in &each {
            assert_eq!(app.world().get::<Node>(tab).unwrap().height, Val::Px(19.0));
        }
        let texts: Vec<String> = app
            .world_mut()
            .query_filtered::<&Text, With<TabLabel>>()
            .iter(app.world())
            .map(|t| t.0.clone())
            .collect();
        assert_eq!(texts, labels);

        // Assign computed tab rects matching seen (0,349) 128x19, (144,349) 167x19, (327,349) 128x19.
        let rects = [
            (Vec2::new(64.0, 358.5), Vec2::new(128.0, 19.0)),
            (Vec2::new(227.5, 358.5), Vec2::new(167.0, 19.0)),
            (Vec2::new(391.0, 358.5), Vec2::new(128.0, 19.0)),
        ];
        for ((index, &tab), (center, sz)) in (0_u8..).zip(&each).zip(rects) {
            app.world_mut().entity_mut(tab).insert((
                Tab(index),
                ComputedNode {
                    size: sz,
                    inverse_scale_factor: 1.0,
                    ..ComputedNode::DEFAULT
                },
                UiGlobalTransform::from_xy(center.x, center.y),
            ));
        }
        // `tile_tabs` retiles the 167 px Spells tab to 10 pieces (105 + 8×107 + 106).
        app.world_mut().run_system_cached(tile_tabs).unwrap();
        let spells_frame_children = app
            .world_mut()
            .query::<(&TabFrame, &Children)>()
            .iter(app.world())
            .find(|(f, _)| f.tab == each[1])
            .map(|(_, c)| c.len());
        assert_eq!(spells_frame_children, Some(10));

        // Hover check uses +1 px vertical shift: (200, 349) outside, (200, 350) & (200, 368.5) inside.
        let (spells_node, spells_tf) = (
            app.world().get::<ComputedNode>(each[1]).unwrap(),
            app.world().get::<UiGlobalTransform>(each[1]).unwrap(),
        );
        assert!(!tab_hovered(
            spells_node,
            spells_tf,
            Vec2::new(200.0, 349.5)
        ));
        assert!(tab_hovered(spells_node, spells_tf, Vec2::new(200.0, 350.5)));
        assert!(tab_hovered(spells_node, spells_tf, Vec2::new(200.0, 368.5)));

        // Click check uses +4 px shift and accepts right-click as well as left-click.
        let mut buttons = ButtonInput::<MouseButton>::default();
        buttons.press(MouseButton::Right);
        app.world_mut().insert_resource(buttons);
        // Above +4 shift (y = 351): ignored.
        app.world_mut()
            .insert_resource(Pointer(Some(Vec2::new(200.0, 351.0))));
        app.world_mut().run_system_cached(select).unwrap();
        assert_eq!(app.world().resource::<Page>().0, 0);
        // Inside +4 shift (y = 370, which is 2 px past raw 368 bottom): right-click switches to page 1.
        app.world_mut()
            .insert_resource(Pointer(Some(Vec2::new(200.0, 370.0))));
        app.world_mut().run_system_cached(select).unwrap();
        assert_eq!(app.world().resource::<Page>().0, 1);

        // `off_the_windows` lets clicks reach the open world right of Combos tab (550, 360) and
        // blocks clicks inside each tab's +4 shifted hit rect.
        app.world_mut()
            .insert_resource(Pointer(Some(Vec2::new(550.0, 360.0))));
        assert!(app.world_mut().run_system_cached(off_the_windows).unwrap());
        for inside in [
            Vec2::new(64.0, 360.0),
            Vec2::new(220.0, 360.0),
            Vec2::new(390.0, 360.0),
        ] {
            app.world_mut().insert_resource(Pointer(Some(inside)));
            assert!(
                !app.world_mut().run_system_cached(off_the_windows).unwrap(),
                "{inside}"
            );
        }

        // `0x618090` -> `0x75AED0` (#6805): any open modal beside-window blocks world clicks
        // screen-wide, even at the open world gap (550, 360), while `Shown(false)` still allows
        // world clicks.
        app.add_message::<crate::sfx::Play>();
        app.world_mut()
            .insert_resource(Pointer(Some(Vec2::new(550.0, 360.0))));
        let dummy = app.world_mut().spawn_empty().id();

        app.world_mut()
            .insert_resource(crate::town_stash::Opened(Some(dummy)));
        assert!(!app.world_mut().run_system_cached(off_the_windows).unwrap());
        app.world_mut().resource_mut::<Shown>().0 = false;
        assert!(app.world_mut().run_system_cached(off_the_windows).unwrap());
        app.world_mut().resource_mut::<Shown>().0 = true;
        app.world_mut()
            .remove_resource::<crate::town_stash::Opened>();

        app.world_mut()
            .insert_resource(crate::master::Master::showing(dummy));
        assert!(!app.world_mut().run_system_cached(off_the_windows).unwrap());
        app.world_mut().remove_resource::<crate::master::Master>();

        crate::merchant::open(app.world_mut(), dummy);
        assert!(!app.world_mut().run_system_cached(off_the_windows).unwrap());
        app.world_mut()
            .remove_resource::<crate::merchant::Merchant>();

        crate::blacksmith::open(app.world_mut(), dummy);
        assert!(!app.world_mut().run_system_cached(off_the_windows).unwrap());
        app.world_mut()
            .remove_resource::<crate::blacksmith::Blacksmith>();
        assert!(app.world_mut().run_system_cached(off_the_windows).unwrap());
    }

    #[test]
    fn a_tabs_label_is_white_on_the_page_shown_and_paler_under_the_pointer() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(Page(1));
        let tabs: Vec<Entity> = (0_u8..3)
            .map(|page| world.spawn((Tab(page), SheetTab::default())).id())
            .collect();
        world.run_system_once(choose_tab).unwrap();
        let chosen: Vec<bool> = tabs
            .iter()
            .map(|&tab| world.get::<SheetTab>(tab).unwrap().0)
            .collect();
        assert_eq!(chosen, [false, true, false]);
        // White on the page shown, pointed at or not; else paler under the pointer.
        assert_eq!(tab_colour(true, false), TAB_CHOSEN);
        assert_eq!(tab_colour(true, true), TAB_CHOSEN);
        assert_eq!(tab_colour(false, true), TAB_POINTED);
        assert_eq!(tab_colour(false, false), TAB_PLAIN);
    }

    #[test]
    fn toggle_emits_page_select_sound_after_sheet_shows() {
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<Font>()
        .init_asset::<Image>()
        .init_resource::<UiImages>()
        .init_resource::<Shown>()
        .init_resource::<Page>()
        .init_resource::<SortByRows>()
        .init_resource::<Opening>()
        .init_resource::<PendingPageSound>()
        .init_resource::<crate::world_map::Map>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<Pointer>()
        .insert_resource(UiScale(1.0))
        .add_message::<sfx::Play>();
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..Window::default()
        });

        let step = |app: &mut App| -> Vec<sfx::Of> {
            app.world_mut().run_system_cached(toggle).unwrap();
            app.world_mut().run_system_cached(show).unwrap();
            app.world_mut()
                .resource_mut::<Messages<sfx::Play>>()
                .drain()
                .map(|p| p.sound)
                .collect()
        };
        let ids = |ids: &[u32]| ids.iter().copied().map(sfx::Of::Id).collect::<Vec<_>>();

        // `I` opens items page: 4 SHEET_SHOWS followed by ITEMS_PAGE.
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyI);
        app.world_mut().insert_resource(keys);
        assert_eq!(step(&mut app), ids(&[7112, 7000, 7000, 7112, 7112]));
        // Closing via `I` is silent.
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyI);
        app.world_mut().insert_resource(keys);
        assert!(step(&mut app).is_empty());

        // `F` opens spells page: 4 SHEET_SHOWS followed by CLICK.
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyF);
        app.world_mut().insert_resource(keys);
        assert_eq!(step(&mut app), ids(&[7112, 7000, 7000, 7112, 7000]));
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyF);
        app.world_mut().insert_resource(keys);
        assert!(step(&mut app).is_empty());

        // `C` opens combos page: 4 SHEET_SHOWS followed by CLICK.
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyC);
        app.world_mut().insert_resource(keys);
        assert_eq!(step(&mut app), ids(&[7112, 7000, 7000, 7112, 7000]));
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyC);
        app.world_mut().insert_resource(keys);
        assert!(step(&mut app).is_empty());

        // Bar button click emits CLICK before SHEET_SHOWS, then ITEMS_PAGE after.
        app.world_mut()
            .insert_resource(ButtonInput::<KeyCode>::default());
        let mut buttons = ButtonInput::<MouseButton>::default();
        buttons.press(MouseButton::Left);
        app.world_mut().insert_resource(buttons);
        app.world_mut()
            .insert_resource(Pointer(Some(bar::INVENTORY_BUTTON.1)));
        assert_eq!(step(&mut app), ids(&[7000, 7112, 7000, 7000, 7112, 7112]));
        app.world_mut()
            .insert_resource(ButtonInput::<MouseButton>::default());
        app.world_mut().resource_mut::<Shown>().0 = false;
        assert!(step(&mut app).is_empty());

        // Opening directly (stash or merchant) emits only the 4 SHEET_SHOWS sounds.
        app.world_mut().resource_mut::<Shown>().0 = true;
        assert_eq!(step(&mut app), ids(&[7112, 7000, 7000, 7112]));
    }

    #[test]
    fn modals_and_pause_block_toggle_sort_and_select() {
        let base_app = || {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
                .insert_state(AppState::InGame)
                .add_sub_state::<crate::pause::Play>()
                .add_sub_state::<crate::pause::Exporting>()
                .insert_resource(UiImages::for_test_entries(&[(
                    usize::try_from(SORT.0).unwrap(),
                    [0, 0, 34, 34],
                    [false; 2],
                )]))
                .insert_resource(Shown(true))
                .insert_resource(Page(0))
                .init_resource::<SortByRows>()
                .init_resource::<Opening>()
                .init_resource::<PendingPageSound>()
                .init_resource::<SuppressPageSound>()
                .init_resource::<crate::world_map::Map>()
                .init_resource::<crate::pickup::Pack>()
                .insert_resource(crate::drops::Tables::of_items(&[]))
                .insert_resource(UiScale(1.0))
                .add_message::<sfx::Play>();
            app.world_mut().spawn(Window {
                resolution: (1024, 768).into(),
                ..Window::default()
            });
            app.world_mut().spawn((
                Tab(1),
                ComputedNode {
                    size: Vec2::new(128.0, 24.0),
                    inverse_scale_factor: 1.0,
                    ..ComputedNode::DEFAULT
                },
                UiGlobalTransform::from_xy(208.0, 360.0),
            ));
            app.update();
            app
        };

        let check_blocked = |setup: fn(&mut App)| {
            let mut app = base_app();
            setup(&mut app);

            // Key I and Esc leave Shown(true).
            for code in [KeyCode::KeyI, KeyCode::Escape] {
                let mut keys = ButtonInput::<KeyCode>::default();
                keys.press(code);
                app.insert_resource(keys);
                app.insert_resource(ButtonInput::<MouseButton>::default());
                app.insert_resource(Pointer(None));
                app.world_mut().run_system_cached(toggle).unwrap();
                assert!(app.world().resource::<Shown>().0, "{code:?}");
            }

            // Left-click on sort button leaves SortByRows false.
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Left);
            app.insert_resource(buttons);
            app.insert_resource(Pointer(Some(INVENTORY.min + SORT.1 + Vec2::splat(10.0))));
            app.world_mut().run_system_cached(sort).unwrap();
            assert!(!app.world().resource::<SortByRows>().0);

            // Left-click on Spells tab leaves Page(0).
            app.insert_resource(Pointer(Some(Vec2::new(208.0, 360.0))));
            app.world_mut().run_system_cached(select).unwrap();
            assert_eq!(app.world().resource::<Page>().0, 0);
        };

        check_blocked(|app| {
            app.world_mut()
                .resource_mut::<NextState<crate::pause::Play>>()
                .set(crate::pause::Play::Paused);
            app.update();
        });
        check_blocked(|app| {
            app.world_mut().spawn(crate::esc_menu::Window);
        });
        check_blocked(|app| {
            app.insert_resource(crate::pause::Busy(true));
        });
        check_blocked(|app| {
            app.insert_resource(crate::options::Draft::of(
                crate::settings::Settings::default(),
            ));
        });
        check_blocked(|app| {
            app.world_mut()
                .resource_mut::<NextState<crate::pause::Play>>()
                .set(crate::pause::Play::Paused);
            app.update();
            app.world_mut()
                .resource_mut::<NextState<crate::pause::Exporting>>()
                .set(crate::pause::Exporting::Shown);
            app.update();
        });
        check_blocked(|app| {
            app.insert_resource(crate::purchase::Asking {
                ask: crate::purchase::Ask::Sell,
                price: 10,
            });
        });
        check_blocked(|app| {
            let opened = crate::stables::opened(app.world_mut(), None, None);
            app.insert_resource(opened);
        });
        check_blocked(|app| {
            app.insert_resource(crate::portals::Menu(Some(
                opensacred_rules::portals::Mode::Ancaria,
            )));
        });
        check_blocked(|app| {
            app.insert_resource(crate::saves_window::Listing::empty());
        });
    }

    #[test]
    fn exiting_in_game_resets_inventory_ui_resources() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .insert_resource(Shown(true))
            .insert_resource(Page(2))
            .insert_resource(SortByRows(true))
            .insert_resource(Opening(Some(1)))
            .insert_resource(PendingPageSound(Some(7000)))
            .insert_resource(SuppressPageSound(true))
            .add_systems(OnExit(AppState::InGame), leave);
        app.update();
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Menu);
        app.update();
        assert!(!app.world().resource::<Shown>().0);
        assert_eq!(app.world().resource::<Page>().0, 0);
        assert!(!app.world().resource::<SortByRows>().0);
        assert_eq!(app.world().resource::<Opening>().0, None);
        assert_eq!(app.world().resource::<PendingPageSound>().0, None);
        assert!(!app.world().resource::<SuppressPageSound>().0);
    }
}
