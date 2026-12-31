//! The town stash's window (#1411; docs/re/containers.md, "The town stash (5200)"): the original's
//! `UI_WND_CHEST` (`cUI_Chest`, `0x6ACB40`) at (0, 0) of its screen, 640 × 320, shown as the hero
//! opens a town stash, with the inventory (`containers`): its frame (`0x6AD540`), its grid of 20 ×
//! 10 cells from (0, 20) with the items in it, drawn as the backpack's (`backpack`), and its
//! clicks (`0x6ACFC0`): the cursor's item put in where it fits or in place of the one item under
//! it, an item taken onto the empty cursor, and Shift with a click sending an item to the
//! backpack; and Shift with a click on the backpack's item sending it here (#1663, `0x6C0150`).
//! Its grid is one for every town stash, kept while the game runs and by its saves (#1959).
//!
//! As the inventory hides, the window hides with it (`0x6ACD80`): the stash is no more emptied
//! and its lid closes with its sound.
//!
//! The window's show and hide each play its `UI_CLICK01` (`containers`, #1767).
//!
//! The hovered item's tooltip is the backpack's (`0x75B390`, [`hovered`], `tooltip`; #3085).

use bevy::prelude::*;
use opensacred_rules::drops::Dropped;
use opensacred_rules::inventory::{Grid, Put, held_at};
use opensacred_rules::spawning::Rng;

use crate::backpack;
use crate::bar::{self, UiImages};
use crate::choice::Layer;
use crate::drops::Tables;
use crate::game::AppState;
use crate::hud::Pointer;
use crate::inventory::{Shown, screen_point};
use crate::pickup::{Pack, lift_from, put_into};
use crate::sfx;

/// The window on the original's screen (`0x759AF0` at `0x75A046`) and the clicks it takes, 32
/// below its rectangle too (`0x6ACFC0`).
pub(crate) const WINDOW: Rect = Rect {
    min: Vec2::new(0.0, 0.0),
    max: Vec2::new(640.0, 352.0),
};
/// The grid: its top left on the screen and its columns and rows (`0x6ACB40`: the inventory
/// entry's `+0x115C`, `+0x115E`; **seen** from (0, 20) in the original's frames).
const GRID: Vec2 = Vec2::new(0.0, 20.0);
const COLUMNS: u8 = 20;
const ROWS: u8 = 10;
/// The frame (`0x6AD540`): the right edge's ten pieces from 20 down, the image 34 and the last 57,
/// each standing at its third anchor from the window's right; the bottom edge's ten pieces of the
/// images 15 to 19 at random from the left, each at its second anchor above 340; the top edge's
/// twenty of the image 21, each at its second anchor above 16.
const RIGHT: (u32, u32) = (34, 57);
const RIGHT_PIECES: u8 = 10;
const RIGHT_FROM: f32 = 20.0;
const BOTTOM: (u32, u32) = (15, 5);
const BOTTOM_PIECES: u8 = 10;
const BOTTOM_AT: f32 = 340.0;
const TOP: u32 = 21;
const TOP_PIECES: u8 = 20;
const TOP_AT: f32 = 16.0;
/// The render layer of the items' models.
const ITEMS: usize = 14;
/// The town stash sort button's top-left corner on the 1024 × 768 screen, clear of
/// `UI_WND_INVENTORY`'s tabs across `x = 0..455, y = 349..368` (docs/decisions/interface.md,
/// "Town stash sort button and right-click sort modes").
pub(crate) const SORT_AT: Vec2 = Vec2::new(608.0, 338.0);

/// The items in the town stashes, one store for all of them (the window's own inventory entry,
/// `0x6ACB40`): each by its key and its place in the grid.
#[derive(Resource, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Chest {
    pub items: Vec<(u32, Dropped)>,
    pub grid: Grid,
}

impl Default for Chest {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            grid: Grid::new(COLUMNS, ROWS),
        }
    }
}

impl Chest {
    /// Removes any item whose type fails `known` from the town stash (docs/decisions/items.md,
    /// "Non-working runes removed"), returning how many were removed.
    pub(crate) fn prune_unknown(&mut self, known: impl Fn(u32) -> bool) -> usize {
        let mut removed = 0;
        let mut drop_keys = Vec::new();
        self.items.retain(|&(key, ref dropped)| {
            if known(dropped.item) {
                true
            } else {
                drop_keys.push(key);
                removed += 1;
                false
            }
        });
        for key in drop_keys {
            self.grid.remove(key);
        }
        removed
    }
}

/// The town stash whose window shows (`+0x154`), none while it does not.
#[derive(Resource, Default)]
pub struct Opened(pub Option<Entity>);

/// Independent row/column sort toggle state for the town stash (`UI_WND_CHEST`), separate from
/// `inventory::SortByRows` so sorting the backpack never flips the stash's toggle and vice versa.
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct StashSortByRows(pub bool);

/// The town stash sort button's picture.
#[derive(Component)]
struct SortButton;

/// The window's container.
#[derive(Component)]
struct Root;

/// The items' camera, light and models.
#[derive(Component, Clone)]
struct Scene;

/// A cell's tint, at its column and row.
#[derive(Component)]
struct Tint((u8, u8));

/// An item's model, by its key in the store.
#[derive(Component)]
struct Model(u32);

/// Whether the window shows: a town stash opened and the inventory shown.
fn showing(shown: &Shown, opened: &Opened) -> bool {
    shown.0 && opened.0.is_some()
}

/// The images and places of the window's frame (`0x6AD540`), by `anchors` and `size` of an image.
fn frame(
    dice: &mut Rng,
    anchors: impl Fn(u32) -> [f32; 4],
    size: impl Fn(u32) -> Vec2,
) -> Vec<(u32, Vec2)> {
    let mut pieces = Vec::new();
    let mut y = RIGHT_FROM;
    for step in 0..RIGHT_PIECES {
        let piece = if step + 1 == RIGHT_PIECES {
            RIGHT.1
        } else {
            RIGHT.0
        };
        pieces.push((piece, Vec2::new(WINDOW.width() - anchors(piece)[2], y)));
        y += size(piece).y;
    }
    let mut x = 0.0;
    for _ in 0..BOTTOM_PIECES {
        let piece = BOTTOM.0 + dice.below(BOTTOM.1);
        pieces.push((piece, Vec2::new(x, BOTTOM_AT - anchors(piece)[1])));
        x += size(piece).x;
    }
    let mut x = 0.0;
    for _ in 0..TOP_PIECES {
        pieces.push((TOP, Vec2::new(x, TOP_AT - anchors(TOP)[1])));
        x += size(TOP).x;
    }
    pieces
}

/// Makes the window, its frame, its grid and the items' camera as it shows, and takes them away as
/// it hides.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn show(
    mut commands: Commands,
    (shown, opened, by_rows): (Res<Shown>, Res<Opened>, Option<Res<StashSortByRows>>),
    olds: Query<Entity, Or<(With<Root>, With<Scene>)>>,
    (images, assets): (Res<UiImages>, Res<AssetServer>),
    mut targets: ResMut<Assets<Image>>,
    mut layers: ResMut<Assets<Layer>>,
    window: Option<Single<&Window>>,
    mut dice: Local<Option<Rng>>,
) {
    if !shown.is_changed() && !opened.is_changed() {
        return;
    }
    for old in &olds {
        commands.entity(old).despawn();
    }
    if !showing(&shown, &opened) {
        return;
    }
    let root = commands
        .spawn((Root, crate::cinema::Interface, backpack::screen()))
        .id();
    let dice = dice.get_or_insert_with(|| crate::seed::dice(1411));
    let pieces = frame(
        dice,
        |index| images.anchors(index),
        |index| images.size(index),
    );
    for (index, at) in pieces {
        let piece = commands
            .spawn((
                bar::piece(&images, &assets, index, at, Vec2::ZERO),
                ZIndex(1),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(root).add_child(piece);
    }
    let sort_btn = commands
        .spawn((
            bar::piece(
                &images,
                &assets,
                crate::inventory::sort_image(by_rows.as_deref().is_some_and(|b| b.0)),
                SORT_AT,
                Vec2::ZERO,
            ),
            ZIndex(2),
            Pickable::IGNORE,
            crate::control_glow::Glows,
            SortButton,
            crate::ui_tree::UiName::aliased("DEFAULT_BUTTON", "stash_sort"),
        ))
        .id();
    commands.entity(root).add_child(sort_btn);
    let scale = window.map_or(1.0, |window| window.height() / bar::SCREEN.y);
    backpack::spawn_grid(
        &mut commands,
        (&images, &assets),
        (&mut targets, &mut layers),
        scale,
        (root, GRID, (COLUMNS, ROWS)),
        (ITEMS, Tint, Scene),
    );
}

/// Lays the items' models out as the store holds them while the window shows, and their sockets'
/// icons over them.
fn lay_out(
    mut commands: Commands,
    (shown, opened): (Res<Shown>, Res<Opened>),
    chest: Res<Chest>,
    (tables, images, assets): backpack::Looks,
    mut models: Query<(Entity, &Model, &mut Transform)>,
    added: Query<(), Added<Tint>>,
    mut icons: Query<(Entity, &mut backpack::Icons)>,
) {
    if !showing(&shown, &opened) || !(chest.is_changed() || !added.is_empty()) {
        return;
    }
    let Some(tables) = tables else {
        return;
    };
    let laid = models
        .iter_mut()
        .map(|(entity, model, transform)| (entity, model.0, transform))
        .collect();
    backpack::lay_models(
        &mut commands,
        (&tables, &assets),
        (&chest.items, &chest.grid),
        laid,
        (ITEMS, |key| (Scene, Model(key))),
    );
    backpack::lay_icons(
        &mut commands,
        (&tables, &images, &assets),
        (&chest.items, &chest.grid),
        (&mut icons, ITEMS),
    );
}

/// The pointer on the original's screen from the grid's top left.
fn on_grid(pointer: &Pointer, ui_scale: &UiScale, windows: &Query<&Window>) -> Option<Vec2> {
    Some(screen_point(pointer, ui_scale, windows)? - GRID)
}

/// The item of the window's grid under the pointer while the window shows, where it lies and
/// what it is, whose tooltip shows as the backpack's does (`0x75B390`, the style `0xB`; #3085):
/// at its right edge and 16, its top and 16, from the grid's top left on the screen ([`GRID`]).
pub(crate) fn hovered(
    (shown, opened, chest): (&Shown, &Opened, &Chest),
    (pointer, ui_scale, windows): (&Pointer, &UiScale, &Query<&Window>),
) -> Option<(opensacred_rules::inventory::Placed, Dropped, Vec2)> {
    if !showing(shown, opened) {
        return None;
    }
    let cell = backpack::cell_in(on_grid(pointer, ui_scale, windows)?, (COLUMNS, ROWS))?;
    let placed = *chest.grid.at(cell)?;
    let dropped = chest
        .items
        .iter()
        .find(|(key, _)| *key == placed.key)?
        .1
        .clone();
    Some((placed, dropped, GRID))
}

/// Tints the cells while the window shows, as the backpack's (`backpack::cell_tint`).
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources, queries and locals as arguments"
)]
fn tint(
    (shown, opened): (Res<Shown>, Res<Opened>),
    (chest, pack): (Res<Chest>, Res<Pack>),
    (pointer, ui_scale): (Res<Pointer>, Res<UiScale>),
    windows: Query<&Window>,
    (wearing, rules, tables): (
        crate::equipment::Wearing,
        Res<crate::fight::Rules>,
        Option<Res<Tables>>,
    ),
    added: Query<(), Added<Tint>>,
    mut tints: Query<(&Tint, &mut BackgroundColor)>,
    (mut last_held, mut refused_cache): (
        Local<Option<Option<backpack::HeldOver>>>,
        Local<std::collections::HashMap<u32, bool>>,
    ),
) {
    if !showing(&shown, &opened) {
        *last_held = None;
        return;
    }
    let holds_upgrade = tables
        .as_deref()
        .is_some_and(|tables| crate::blacksmith::holds_upgrade(&pack, tables));
    let held = (!holds_upgrade)
        .then_some(pack.held.as_ref())
        .flatten()
        .and_then(|held| {
            let at = on_grid(&pointer, &ui_scale, &windows)?;
            let (cell, highlight) = chest.grid.held_highlight((at.x, at.y), held.size, true)?;
            Some((cell, held.size, highlight))
        });
    let dirty = last_held.is_none()
        || *last_held != Some(held)
        || shown.is_changed()
        || opened.is_changed()
        || chest.is_changed()
        || rules.is_changed()
        || wearing.is_changed()
        || !added.is_empty();
    if !dirty {
        return;
    }
    *last_held = Some(held);
    let wearer = wearing.wearer();
    refused_cache.clear();
    for (key, dropped) in &chest.items {
        refused_cache.insert(
            *key,
            backpack::refuses(wearer.as_ref(), (&rules, tables.as_deref()), dropped),
        );
    }
    let refused = |key: u32| refused_cache.get(&key).copied().unwrap_or(false);
    for (tint, mut colour) in &mut tints {
        let wanted = backpack::cell_tint(&chest.grid, held, tint.0, refused, |_| false);
        colour.set_if_neq(BackgroundColor(wanted));
    }
}

/// A left click on the grid while the window shows (`0x6ACFC0`): with Shift on an item, the item
/// into the backpack where it fits; with the cursor empty, the item onto the cursor; with an item,
/// put where it fits, with its sound, or in place of the one item under it.
fn click(
    (shown, opened, modals, menu): (
        Res<Shown>,
        Res<Opened>,
        crate::inventory::Modals,
        Option<Res<crate::inventory::sort_menu::SortMenu>>,
    ),
    (buttons, keys): (Res<ButtonInput<MouseButton>>, crate::controls::Keys),
    (pointer, ui_scale): (Res<Pointer>, Res<UiScale>),
    windows: Query<&Window>,
    (mut chest, mut pack): (ResMut<Chest>, ResMut<Pack>),
    tables: Option<Res<Tables>>,
    mut sounds: MessageWriter<sfx::Play>,
) {
    if modals.blocks()
        || menu.as_deref().is_some_and(|menu| menu.open.is_some())
        || !showing(&shown, &opened)
        || !buttons.just_pressed(MouseButton::Left)
    {
        return;
    }
    let Some(at) = on_grid(&pointer, &ui_scale, &windows) else {
        return;
    };
    let Some(cell) = backpack::cell_in(at, (COLUMNS, ROWS)) else {
        return;
    };
    let chest = &mut *chest;
    let shift = keys.pressed(crate::controls::Action::SendItem);
    if shift && pack.held.is_none() {
        // Into the backpack (`0x5DEBC0`, `0x5DECC0`): out of the store where the backpack takes it.
        let Some(placed) = chest.grid.at(cell).copied() else {
            return;
        };
        let Some(index) = chest.items.iter().position(|(key, _)| *key == placed.key) else {
            return;
        };
        if pack.take_with_key(placed.key, chest.items[index].1.clone(), placed.size) {
            chest.grid.remove(placed.key);
            let (_, dropped) = chest.items.remove(index);
            debug!("town stash: {} into the backpack", dropped.item);
        }
        return;
    }
    let Some(held) = pack.held.clone() else {
        if lift_from((&mut chest.items, &mut chest.grid), &mut pack.held, cell) {
            debug!("town stash: the item at {cell:?} onto the cursor");
        }
        return;
    };
    // An upgrade (the cursor's kind 5) is no item that the grid takes (#1662).
    if tables
        .as_deref()
        .is_some_and(|tables| crate::blacksmith::holds_upgrade(&pack, tables))
    {
        return;
    }
    let put = put_into(
        (&mut chest.items, &mut chest.grid),
        &mut pack.held,
        held_at((at.x, at.y), held.size),
    );
    debug!("town stash: {} put at {cell:?}: {put:?}", held.dropped.item);
    if put == Put::Placed {
        let category = tables.map_or(0, |tables| tables.category(held.dropped.item));
        let (id, rate) = crate::held::put_sound(category);
        sounds.write(sfx::Play {
            sound: sfx::Of::Id(id),
            at: None,
            rate,
        });
    }
}

/// Shift with a left press on the backpack's item while the window shows sends it into the store
/// where it fits first (`0x6C0150` with the manager's `UI_WND_CHEST` shown: `0x5DEBC0`,
/// `0x5DECC0` of the reference `0x11`), before the backpack's own press takes it onto the cursor;
/// an item that fits nowhere stays.
fn send_shifted(
    (shown, opened, modals, menu): (
        Res<Shown>,
        Res<Opened>,
        crate::inventory::Modals,
        Option<Res<crate::inventory::sort_menu::SortMenu>>,
    ),
    (buttons, keys): (Res<ButtonInput<MouseButton>>, crate::controls::Keys),
    (pointer, ui_scale, page): (Res<Pointer>, Res<UiScale>, Res<crate::inventory::Page>),
    windows: Query<&Window>,
    (mut chest, mut pack): (ResMut<Chest>, ResMut<Pack>),
) {
    if modals.blocks()
        || menu.as_deref().is_some_and(|menu| menu.open.is_some())
        || !showing(&shown, &opened)
        || pack.held.is_some()
        || !buttons.just_pressed(MouseButton::Left)
        || !keys.pressed(crate::controls::Action::SendItem)
    {
        return;
    }
    let Some(cell) =
        backpack::on_grid(&pointer, &ui_scale, &windows, &page).and_then(backpack::cell_under)
    else {
        return;
    };
    let Some(placed) = pack.grid.at(cell).copied() else {
        return;
    };
    if chest.grid.take(placed.key, placed.size).is_none() {
        return;
    }
    match pack.move_out(placed.key) {
        Some((_, dropped)) => {
            debug!("town stash: {} from the backpack", dropped.item);
            chest.items.push((placed.key, dropped));
        }
        None => {
            chest.grid.remove(placed.key);
        }
    }
}

/// A left click on the town stash's sort button toggles [`StashSortByRows`] and sorts [`Chest`]
/// using the active stash sort mode (docs/decisions/interface.md, "Town stash sort button and
/// right-click sort modes").
fn sort(
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (shown, opened, images): (Res<Shown>, Res<Opened>, Res<UiImages>),
    modals: crate::inventory::Modals,
    (menu, settings): (
        Option<Res<crate::inventory::sort_menu::SortMenu>>,
        Option<Res<crate::settings::Settings>>,
    ),
    (mut chest, mut by_rows): (ResMut<Chest>, ResMut<StashSortByRows>),
    (sort_read, mut sounds): (
        crate::inventory::sort_menu::SortRead,
        MessageWriter<sfx::Play>,
    ),
) {
    if modals.blocks()
        || menu.as_deref().is_some_and(|menu| menu.open.is_some())
        || !showing(&shown, &opened)
        || !buttons.just_pressed(MouseButton::Left)
    {
        return;
    }
    let size = images.size(crate::inventory::sort_image(by_rows.0));
    let on_button = screen_point(&pointer, &ui_scale, &windows)
        .is_some_and(|at| Rect::from_corners(SORT_AT, SORT_AT + size).contains(at));
    if !on_button {
        return;
    }
    crate::inventory::play(&mut sounds, crate::inventory::CLICK);
    let mode = crate::inventory::sort_menu::mode_of(
        settings.as_deref(),
        crate::inventory::sort_menu::Target::Stash,
    );
    by_rows.0 = !by_rows.0;
    let chest = &mut *chest;
    if sort_read.sort_container(&chest.items, &mut chest.grid, mode, by_rows.0) {
        let by = if by_rows.0 { "rows" } else { "columns" };
        info!("town stash: sorted by {by} ({})", mode.as_str());
    } else {
        info!("town stash: left as it was: the sort leaves an item out");
    }
}

/// Updates the town stash sort button's image when [`StashSortByRows`] toggles.
fn sort_picture(
    mut commands: Commands,
    by_rows: Res<StashSortByRows>,
    (images, assets): (Res<UiImages>, Res<AssetServer>),
    buttons: Query<Entity, With<SortButton>>,
) {
    if !by_rows.is_changed() {
        return;
    }
    for button in &buttons {
        let picture = bar::piece(
            &images,
            &assets,
            crate::inventory::sort_image(by_rows.0),
            SORT_AT,
            Vec2::ZERO,
        );
        commands.entity(button).insert(picture);
    }
}

/// Hover tooltip for the town stash sort button (`UI_TOOLTIP_AUTOSORT` plus active mode and
/// right-click hint).
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy tooltip system takes its UI, settings, menu, and asset resources as arguments"
)]
fn sort_tip(
    mut commands: Commands,
    time: Res<Time<Real>>,
    (shown, opened, by_rows): (Res<Shown>, Res<Opened>, Option<Res<StashSortByRows>>),
    (menu, settings): (
        Option<Res<crate::inventory::sort_menu::SortMenu>>,
        Option<Res<crate::settings::Settings>>,
    ),
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (images, assets, texts): (
        Option<Res<UiImages>>,
        Res<AssetServer>,
        Option<Res<crate::lines::Texts>>,
    ),
    tips: Query<Entity, With<crate::tooltip::TipRoot>>,
    mut rest: Local<crate::tooltip::Rest>,
) {
    let sort_size = images.as_deref().map(|images| {
        images.size(crate::inventory::sort_image(
            by_rows.as_deref().is_some_and(|b| b.0),
        ))
    });
    let over = showing(&shown, &opened)
        && menu.as_deref().is_none_or(|menu| menu.open.is_none())
        && sort_size
            .zip(screen_point(&pointer, &ui_scale, &windows))
            .is_some_and(|(size, at)| Rect::from_corners(SORT_AT, SORT_AT + size).contains(at));
    let (gone, due) = rest.step(over.then_some(0), time.elapsed_secs());
    if gone {
        for tip in &tips {
            commands.entity(tip).try_despawn();
        }
    }
    if due.is_none() {
        return;
    }
    let Some(text) = texts
        .as_deref()
        .and_then(|texts| texts.named(crate::inventory::SORT_TIP))
    else {
        return;
    };
    let mode = crate::inventory::sort_menu::mode_of(
        settings.as_deref(),
        crate::inventory::sort_menu::Target::Stash,
    );
    let label = crate::inventory::sort_menu::tooltip_text(text, mode);
    let panel = crate::tooltip::spawn_tip_left_in(
        &mut commands,
        &assets,
        (&label, SORT_AT + crate::inventory::SORT_TIP_FROM),
        crate::tooltip::Frame::Screen,
    );
    if let Some(images) = images {
        crate::tooltip::add_border(&mut commands, (&images, &assets), panel);
    }
}

/// The town stash's window.
pub struct TownStashPlugin;

/// Empties the town stash as a game starts, as a new hero's stash starts empty (#1970); a loaded
/// save's is put back after it (`saves`).
fn empty(mut chest: ResMut<Chest>, mut by_rows: ResMut<StashSortByRows>) {
    *chest = Chest::default();
    *by_rows = StashSortByRows::default();
}

impl Plugin for TownStashPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Chest>()
            .init_resource::<Opened>()
            .init_resource::<StashSortByRows>()
            .add_systems(OnEnter(AppState::InGame), empty)
            .add_systems(
                OnExit(AppState::InGame),
                |mut opened: ResMut<Opened>, mut by_rows: ResMut<StashSortByRows>| {
                    opened.0 = None;
                    *by_rows = StashSortByRows::default();
                },
            )
            .add_systems(
                Update,
                (
                    show,
                    lay_out,
                    click.after(crate::inventory::sort_menu::Handled),
                    (
                        sort.in_set(crate::frame::Unpaused)
                            .after(crate::inventory::sort_menu::Handled),
                        sort_picture,
                    )
                        .chain(),
                    sort_tip.after(crate::inventory::sort_menu::Handled),
                    tint,
                )
                    .chain()
                    .after(crate::inventory::Opened)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                Update,
                send_shifted
                    .after(crate::inventory::sort_menu::Handled)
                    .before(crate::held::Click)
                    .after(crate::inventory::Opened)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frame_runs_round_the_grid() {
        let mut dice = Rng::of(1, 0, 0);
        let pieces = frame(
            &mut dice,
            |_| [0.0, 4.0, 8.0, 0.0],
            |_| Vec2::new(32.0, 32.0),
        );
        assert_eq!(pieces.len(), 40);
        // The right edge: 34 nine times from 20 down, then 57, each at 640 less its anchor.
        assert_eq!(pieces[0], (34, Vec2::new(632.0, 20.0)));
        assert_eq!(pieces[9], (57, Vec2::new(632.0, 308.0)));
        // The bottom edge of 15 to 19, the top of 21.
        assert!(
            pieces[10..20]
                .iter()
                .all(|&(i, at)| (15..=19).contains(&i) && at.y == 336.0)
        );
        assert!(pieces[20..].iter().all(|&(i, at)| i == 21 && at.y == 12.0));
    }

    #[test]
    fn a_new_game_starts_with_an_empty_stash() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .init_state::<AppState>()
            .init_resource::<Chest>()
            .init_resource::<StashSortByRows>()
            .add_systems(OnEnter(AppState::InGame), empty);
        app.update();
        app.world_mut().resource_mut::<Chest>().items.push((
            1,
            Dropped {
                kind: opensacred_rules::drops::Kind::Weapon,
                item: 1712,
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
        ));
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::InGame);
        app.update();
        assert_eq!(*app.world().resource::<Chest>(), Chest::default());
    }

    #[test]
    fn shift_transfer_to_and_from_stash_preserves_use_binding() {
        let mut pack = Pack::default();
        let mut chest = Chest::default();
        assert!(pack.take(
            Dropped {
                kind: opensacred_rules::drops::Kind::Weapon,
                item: 6081,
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
        pack.bind_use("use_barrel".into());
        let key = pack.items[0].0;

        // Pack -> Chest via `move_out` (as `send_shifted` calls it) preserves `pack.uses`.
        let placed = *pack.grid.at((0, 0)).unwrap();
        assert!(chest.grid.take(placed.key, placed.size).is_some());
        let (_, dropped) = pack.move_out(placed.key).unwrap();
        chest.items.push((placed.key, dropped));
        assert_eq!(pack.use_of(key), Some("use_barrel"));

        // Chest -> Pack via `take_with_key` (as Shift-click calls it) restores the same key and `Use:`.
        let stashed = *chest.grid.at((0, 0)).unwrap();
        let index = chest
            .items
            .iter()
            .position(|(k, _)| *k == stashed.key)
            .unwrap();
        assert!(pack.take_with_key(stashed.key, chest.items[index].1.clone(), stashed.size));
        chest.grid.remove(stashed.key);
        chest.items.remove(index);
        let returned_key = pack.items[0].0;
        assert_eq!(returned_key, key);
        assert_eq!(pack.use_of(returned_key), Some("use_barrel"));
    }

    #[test]
    fn town_stash_tint_ignores_held_blacksmith_upgrade() {
        let mut pack = Pack::default();
        pack.hold(
            Dropped {
                kind: opensacred_rules::drops::Kind::Other,
                item: 8000,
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
        );
        let mut app = App::new();
        app.insert_resource(Shown(true))
            .insert_resource(Opened(Some(Entity::PLACEHOLDER)))
            .insert_resource(Chest::default())
            .insert_resource(pack)
            .insert_resource(Pointer(Some(GRID + Vec2::splat(16.0))))
            .insert_resource(UiScale(1.0))
            .insert_resource(crate::fight::Rules::default())
            .insert_resource(crate::fight::Experience::default())
            .insert_resource(Tables::of_items(&[(
                8000,
                opensacred_rules::smith::UPGRADES,
                0,
            )]))
            .add_systems(Update, tint);
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });
        let cell = app
            .world_mut()
            .spawn((Tint((0, 0)), BackgroundColor(Color::NONE)))
            .id();
        app.update();
        assert_eq!(
            app.world().get::<BackgroundColor>(cell).unwrap().0,
            Color::NONE
        );
    }

    #[test]
    fn click_and_send_shifted_ignore_input_while_modal_blocks() {
        // `#6792`: modal dialogs (such as `P` pause `BusyDlg`) block town-stash grid clicks and
        // Shift+left backpack transfers.
        let sample = |item: u32| Dropped {
            kind: opensacred_rules::drops::Kind::Weapon,
            item,
            level: 1,
            key: 16,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        };
        let run = |modal_busy: bool| {
            let mut app = App::new();
            let mut chest = Chest::default();
            assert!(chest.grid.take(1, (1, 1)).is_some());
            chest.items.push((1, sample(1712)));
            let mut pack = Pack::default();
            assert!(pack.take(sample(1713), (1, 1)));
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Left);
            let mut keys = ButtonInput::<KeyCode>::default();
            keys.press(KeyCode::ShiftLeft);
            app.insert_resource(Shown(true))
                .insert_resource(Opened(Some(Entity::PLACEHOLDER)))
                .insert_resource(crate::pause::Busy(modal_busy))
                .insert_resource(chest)
                .insert_resource(pack)
                .insert_resource(buttons)
                .insert_resource(keys)
                .insert_resource(Pointer(Some(GRID + Vec2::splat(16.0))))
                .insert_resource(UiScale(1.0))
                .insert_resource(crate::inventory::Page::default())
                .add_message::<sfx::Play>()
                .add_systems(Update, (click, send_shifted));
            app.world_mut().spawn(Window {
                resolution: (1024, 768).into(),
                ..default()
            });
            app.update();
            let chest_after_grid = app.world().resource::<Chest>().items.len();

            // Now move pointer onto backpack cell (0, 0) and Shift+left click again.
            app.world_mut().resource_mut::<Pointer>().0 = Some(backpack::GRID + Vec2::splat(16.0));
            app.world_mut()
                .resource_mut::<ButtonInput<MouseButton>>()
                .reset(MouseButton::Left);
            app.world_mut()
                .resource_mut::<ButtonInput<MouseButton>>()
                .press(MouseButton::Left);
            app.update();
            let pack_len = app.world().resource::<Pack>().items.len();
            let held = app.world().resource::<Pack>().held.is_some();
            let chest_len = app.world().resource::<Chest>().items.len();
            (chest_after_grid, pack_len, held, chest_len)
        };
        // Blocked by modal: neither stash click nor Shift+left backpack transfer moves any item.
        assert_eq!(run(true), (1, 1, false, 1));
        // Unblocked: first click moves stash item -> pack (0 in chest), second moves pack(0,0) -> chest.
        assert_eq!(run(false), (0, 1, false, 1));
    }

    #[test]
    fn left_click_sort_button_sorts_stash_independently_of_backpack() {
        let item = |id: u32| Dropped {
            kind: opensacred_rules::drops::Kind::Weapon,
            item: id,
            level: 1,
            key: 16,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        };
        let mut chest = Chest::default();
        assert!(chest.grid.place(1, (8, 5), (1, 1)));
        assert!(chest.grid.place(2, (9, 5), (1, 1)));
        chest.items.push((1, item(1712))); // weapon (cat 5)
        chest.items.push((2, item(5375))); // rune (cat 28, sorts before weapon)

        let mut pack = Pack::default();
        assert!(pack.grid.place(10, (7, 4), (1, 1)));
        pack.items.push((10, item(1712)));
        let pack_grid_before = pack.grid.clone();

        let images = UiImages::for_test_entries(&[
            (71, [0, 0, 32, 32], [false; 2]),
            (73, [0, 0, 32, 32], [false; 2]),
        ]);
        let mut buttons = ButtonInput::<MouseButton>::default();
        buttons.press(MouseButton::Left);

        let mut app = App::new();
        app.insert_resource(Shown(true))
            .insert_resource(Opened(Some(Entity::PLACEHOLDER)))
            .insert_resource(StashSortByRows(false))
            .insert_resource(crate::inventory::SortByRows(false))
            .insert_resource(images)
            .insert_resource(buttons)
            .insert_resource(Pointer(Some(SORT_AT + Vec2::splat(10.0))))
            .insert_resource(UiScale(1.0))
            .insert_resource(chest)
            .insert_resource(pack)
            .insert_resource(Tables::of_items(&[(1712, 5, 0), (5375, 28, 0)]))
            .add_message::<sfx::Play>();
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });

        app.world_mut().run_system_cached(sort).unwrap();

        // Stash toggle flipped and chest sorted (rune 2 before weapon 1 at (0,0)/(1,0));
        // backpack toggle and grid are completely untouched.
        assert!(app.world().resource::<StashSortByRows>().0);
        assert!(!app.world().resource::<crate::inventory::SortByRows>().0);
        assert_eq!(app.world().resource::<Pack>().grid, pack_grid_before);
        let sorted_chest = &app.world().resource::<Chest>().grid;
        assert_eq!(sorted_chest.at((0, 0)).map(|p| p.key), Some(2));
        assert_eq!(sorted_chest.at((1, 0)).map(|p| p.key), Some(1));
        let plays: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<sfx::Play>>()
            .drain()
            .collect();
        assert_eq!(plays.len(), 1);
        assert_eq!(plays[0].sound, sfx::Of::Id(crate::inventory::CLICK));
    }
}
