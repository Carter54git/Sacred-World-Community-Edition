//! The backpack's grid on the inventory's items' page (#1268; docs/re/inventory.md, §3): its 20 ×
//! 8 cells of 32 pixels at (0, 392) of the original's screen, each the image 165 (`GUI_main_04`),
//! a cell under an item tinted blue (`0x3D59AB` at the alpha `0x40`; `cInventoryEntry_render`,
//! `0x5DC430`), and the items as their 3D models, each centred in its rectangle of cells and
//! turned by its type's pose (`0x40E9C0`, `0x434270`): a camera of their own draws them,
//! orthographic, a unit of the models a pixel of the original's screen, into a texture laid over
//! the cells as the choice of the hero lays its figures (`choice::Layer`).
//!
//! What the hero picks up goes into the grid at its first fit by columns (`pickup::Pack`); while
//! the cursor holds an item over the grid, the cells under it are tinted by where it would go
//! (#1269, `held`), and the cells of an item the hero cannot use are red (#1417). An item's
//! sockets show their icons along its bottom (#1691).
//!
//! The town stash's and the merchant's grids are made of the same parts ([`spawn_grid`],
//! [`lay_models`], [`lay_icons`]), and the smith's, the combat master's and the tooltip's item
//! pictures of [`spawn_picture`].

use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

use bevy::asset::AssetEvent;
use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy::ui_render::prelude::MaterialNode;
use opensacred_rules::drops::Dropped;
use opensacred_rules::inventory::{COLUMNS, Grid, Highlight, ROWS, held_at};

use crate::bar::{self, UiImages};
use crate::choice::Layer;
use crate::drops::{Pose, Tables};
use crate::game::AppState;
use crate::hud::Pointer;
use crate::inventory::Shown;
use crate::item_pictures;
use crate::model_effects::ApartMaterial;
use crate::npcs::Retexture;
use crate::pickup::Pack;

/// The grid's top left on the original's screen, its cells' side and image, and an item's cells'
/// tint (`0x5DC430`).
pub(crate) const GRID: Vec2 = Vec2::new(0.0, 392.0);
pub(crate) const CELL: f32 = 32.0;
const CELL_IMAGE: u32 = 165;
pub(crate) const ITEM_TINT: Color = tinted(0x3D, 0x59, 0xAB);
/// The cells' tints under a held item (`0x5DC430`): where it fits, where it would swap, where it
/// would not go.
const FITS_TINT: Color = tinted(0x3D, 0x91, 0x40);
const SWAPS_TINT: Color = tinted(0x91, 0x21, 0x9E);
pub(crate) const REFUSED_TINT: Color = tinted(0xFF, 0x00, 0x00);
/// The tint of the cells of an item that the scripts put into the backpack, until it is moved (the
/// cells' mark `0x40`, `0x5DC430`; `pickup::Pack::give_marked`, #3543): a pale olive yellow over
/// the item's own, seen over the red of an item the hero cannot use.
const MARKED_TINT: Color = tinted(0xFF, 0xFF, 0x80);
/// The render layer of the items' models.
const ITEMS: usize = 10;
/// The sockets' icons (`cInventoryEntry_render`): the first of an empty socket's and of a filled
/// one's, of the kind 1 (bronze), then 2 (silver) and 3 (gold), the kind 4 as 3 (`0x5BE9E0`); how
/// many of an item's sockets show theirs, and how far over its bottom edge they stand.
const EMPTY_SOCKET: u32 = 393;
const FILLED_SOCKET: u32 = 396;
const ICONS: usize = 4;
const ICONS_UP: f32 = 2.0;

/// A cell's tint of the colour `(r, g, b)` at the alpha `0x40`.
pub(crate) const fn tinted(r: u8, g: u8, b: u8) -> Color {
    Color::srgba(
        r as f32 / 255.0,
        g as f32 / 255.0,
        b as f32 / 255.0,
        64.0 / 255.0,
    )
}

/// The pointer on the original's screen from the grid's top left, in its pixels, while the items'
/// page shows (`page`, the grid none on another).
pub(crate) fn on_grid(
    pointer: &Pointer,
    ui_scale: &UiScale,
    windows: &Query<&Window>,
    page: &crate::inventory::Page,
) -> Option<Vec2> {
    if page.0 != ITEMS_PAGE {
        return None;
    }
    Some(crate::inventory::screen_point(pointer, ui_scale, windows)? - GRID)
}

/// The items' page among the inventory's tabs.
pub(crate) const ITEMS_PAGE: u8 = 0;

/// The cell, column and row, under the point `at` from the grid's top left, where it lies on the
/// grid.
pub(crate) fn cell_under(at: Vec2) -> Option<(u8, u8)> {
    cell_in(at, (COLUMNS, ROWS))
}

/// The cell, column and row, under the point `at` from the top left of a grid of `columns` ×
/// `rows`, where it lies on it (docs/decisions/interface.md, "Grid cell hit test includes the left
/// and top border pixel").
pub(crate) fn cell_in(at: Vec2, (columns, rows): (u8, u8)) -> Option<(u8, u8)> {
    let size = Vec2::new(f32::from(columns), f32::from(rows)) * CELL;
    if at.x < 0.0 || at.y < 0.0 || at.x >= size.x || at.y >= size.y {
        return None;
    }
    let (column, row) = held_at((at.x, at.y), (1, 1));
    Some((u8::try_from(column).ok()?, u8::try_from(row).ok()?))
}

/// A model whose parts take its render layer and an unlit copy of their materials (`layer`): the
/// interface's items, the grid's, the worn ones, the held one (`held`) and the others.
#[derive(Component)]
pub(crate) struct Matte;

/// The grid's interface, laid out on the original's screen centred as the inventory's windows.
#[derive(Component)]
struct Root;

/// The items' camera, light and models.
#[derive(Component, Clone)]
struct Scene;

/// A cell's tint, at its column and row.
#[derive(Component)]
struct Tint((u8, u8));

/// An item's model, by its key in the pack.
#[derive(Component)]
struct Model(u32);

/// The container of a grid's sockets' icons, over its items' picture, by the render layer of its
/// items' models; remembers the icons last laid out so unrelated `Pack` mutations skip rebuilding.
#[derive(Component)]
pub(crate) struct Icons {
    /// Render layer of the grid's item picture.
    pub layer: usize,
    /// Last spawned `(sprite_index, position)` list, `None` before the first layout.
    shown: Option<Vec<(u32, Vec2)>>,
}

impl Icons {
    /// A fresh socket-icon container for `layer`.
    pub(crate) fn of(layer: usize) -> Self {
        Self { layer, shown: None }
    }
}

/// What a grid's items' models and their sockets' icons are made of: the items' tables, the
/// interface's images and the assets.
pub(crate) type Looks<'w> = (
    Option<Res<'w, Tables>>,
    Res<'w, UiImages>,
    Res<'w, AssetServer>,
);

/// Makes the grid, its cells, the items' camera and their picture as the inventory shows, and
/// takes them away as it hides.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn show(
    mut commands: Commands,
    (shown, page): (Res<Shown>, Res<crate::inventory::Page>),
    olds: Query<Entity, Or<(With<Root>, With<Scene>)>>,
    (images, assets): (Res<UiImages>, Res<AssetServer>),
    mut targets: ResMut<Assets<Image>>,
    mut layers: ResMut<Assets<Layer>>,
    window: Option<Single<&Window>>,
) {
    if !shown.is_changed() && !page.is_changed() {
        return;
    }
    for old in &olds {
        commands.entity(old).despawn();
    }
    if !shown.0 || page.0 != ITEMS_PAGE {
        return;
    }
    let root = commands
        .spawn((Root, crate::cinema::Interface, screen(), GlobalZIndex(-1)))
        .id();
    let scale = window.map_or(1.0, |window| window.height() / bar::SCREEN.y);
    spawn_grid(
        &mut commands,
        (&images, &assets),
        (&mut targets, &mut layers),
        scale,
        (root, GRID, (COLUMNS, ROWS)),
        (ITEMS, Tint, Scene),
    );
}

/// A container of the original's screen centred along the window's width, as the inventory's
/// windows lie, for a window's grid.
pub(crate) fn screen() -> impl Bundle {
    (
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
    )
}

/// Makes a grid of `columns` × `rows` cells at `origin` of the container `parent` (`0x5DC430`):
/// each cell the image 165 with its tint over it (`tint` of its column and row), and over them a
/// picture of the window's pixels (`scale` of the original's) that a camera of the render layer
/// `layer` draws the items' models into, its light with it, both `scene`, and over it the
/// container of the items' sockets' icons ([`Icons`] of `layer`): the backpack's grid, a town
/// stash's (`town_stash`), a merchant's (`merchant`).
pub(crate) fn spawn_grid<T: Component, S: Component + Clone>(
    commands: &mut Commands,
    (images, assets): (&UiImages, &AssetServer),
    (targets, layers): (&mut Assets<Image>, &mut Assets<Layer>),
    scale: f32,
    (parent, origin, (columns, rows)): (Entity, Vec2, (u8, u8)),
    (layer, tint, scene): (usize, impl Fn((u8, u8)) -> T, S),
) {
    let size = Vec2::new(f32::from(columns), f32::from(rows)) * CELL;
    let grid = commands
        .spawn((bar::placed(origin, size), Pickable::IGNORE))
        .id();
    commands.entity(parent).add_child(grid);
    for column in 0..columns {
        for row in 0..rows {
            let at = Vec2::new(f32::from(column), f32::from(row)) * CELL;
            let (image, node) = bar::piece(images, assets, CELL_IMAGE, at, Vec2::ZERO);
            let cell = commands
                .spawn((image, node, Pickable::IGNORE))
                .with_child((
                    tint((column, row)),
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(grid).add_child(cell);
        }
    }
    // The items' picture, of the window's pixels, over the cells, and their sockets' icons over
    // it.
    spawn_picture(
        commands,
        (targets, layers),
        scale,
        (grid, size),
        (layer, scene),
    );
    let icons = commands
        .spawn((
            Icons::of(layer),
            bar::placed(Vec2::ZERO, size),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(grid).add_child(icons);
}

/// The icons of the sockets of the items of a grid (`items` by their keys, `grid` their places)
/// with their top lefts from the grid's (`cInventoryEntry_render`): each item's
/// ([`item_icons`]) along its cells' rectangle.
fn socket_icons(
    (items, grid): (&[(u32, Dropped)], &Grid),
    kinds: impl Fn(&Dropped) -> [u8; opensacred_rules::fight::SOCKETS],
    size: impl Fn(u32) -> Vec2,
) -> Vec<(u32, Vec2)> {
    let mut icons = Vec::new();
    for placed in &grid.items {
        let Some((_, dropped)) = items.iter().find(|(key, _)| *key == placed.key) else {
            continue;
        };
        let at = Vec2::new(f32::from(placed.at.0), f32::from(placed.at.1)) * CELL;
        let cells = Vec2::new(f32::from(placed.size.0), f32::from(placed.size.1)) * CELL;
        icons.extend(item_icons(
            dropped,
            kinds(dropped),
            Rect::from_corners(at, at + cells),
            &size,
        ));
    }
    icons
}

/// The icons of the sockets of `dropped`, of the kinds `kinds`, in its rectangle `rect`
/// (`cInventoryEntry_render`): the first four sockets of a kind, empty or filled, from the
/// rectangle's left along its bottom, [`ICONS_UP`] over it, each as wide as its image and as high
/// (`size` of the image).
pub(crate) fn item_icons(
    dropped: &Dropped,
    kinds: [u8; opensacred_rules::fight::SOCKETS],
    rect: Rect,
    size: impl Fn(u32) -> Vec2,
) -> Vec<(u32, Vec2)> {
    let sockets = kinds.iter().filter(|&&kind| kind != 0).count();
    let bottom = rect.max.y - ICONS_UP;
    let mut icons = Vec::new();
    for (i, &kind) in (0_u8..).zip(&kinds).take(sockets.min(ICONS)) {
        let step = match kind {
            1 => 0,
            2 => 1,
            3 | 4 => 2,
            _ => continue,
        };
        let first = if usize::from(i) < dropped.socketed.len() {
            FILLED_SOCKET
        } else {
            EMPTY_SOCKET
        };
        let side = size(first + step).x;
        icons.push((
            first + step,
            Vec2::new(rect.min.x + f32::from(i) * side, bottom - side),
        ));
    }
    icons
}

/// Lays the sockets' icons of `dropped` in its rectangle `rect` of `parent` into it, as a grid's
/// item's (`cInventoryEntry_render`, [`item_icons`]): a worn item's in its slot's frame (§4) and
/// the smith's grid's item (#3096).
pub(crate) fn spawn_item_icons(
    commands: &mut Commands,
    (tables, images, assets): (&Tables, &UiImages, &AssetServer),
    (dropped, rect): (&Dropped, Rect),
    parent: Entity,
) {
    let kinds = tables.own_values(dropped).sockets;
    for (index, at) in item_icons(dropped, kinds, rect, |index| images.size(index)) {
        let icon = commands
            .spawn((
                bar::piece(images, assets, index, at, Vec2::ZERO),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(parent).add_child(icon);
    }
}

/// Lays the sockets' icons of the items of a grid into its container of the render layer
/// `layer` ([`Icons`]), anew.
pub(crate) fn lay_icons(
    commands: &mut Commands,
    (tables, images, assets): (&Tables, &UiImages, &AssetServer),
    (items, grid): (&[(u32, Dropped)], &Grid),
    (containers, layer): (&mut Query<(Entity, &mut Icons)>, usize),
) {
    let Some((container, mut state)) = containers
        .iter_mut()
        .find(|(_, icons)| icons.layer == layer)
    else {
        return;
    };
    let kinds = |dropped: &Dropped| tables.own_values(dropped).sockets;
    let next = socket_icons((items, grid), kinds, |index| images.size(index));
    if state.shown.as_deref() == Some(next.as_slice()) {
        return;
    }
    commands.entity(container).despawn_children();
    for &(index, at) in &next {
        let icon = commands
            .spawn((
                bar::piece(images, assets, index, at, Vec2::ZERO),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(container).add_child(icon);
    }
    state.shown = Some(next);
}

/// Makes a picture of `size` at the corner of the container `parent`, of the window's pixels
/// (`scale` of the original's), that a camera of the render layer `layer` draws the items' models
/// into, a unit of the models a pixel of the original's screen from the picture's top left (the
/// rows going down), the camera `scene`; its target follows the window's size
/// (`item_pictures::WindowPixels`).
pub(crate) fn spawn_picture<S: Component + Clone>(
    commands: &mut Commands,
    (targets, layers): (&mut Assets<Image>, &mut Assets<Layer>),
    scale: f32,
    (parent, size): (Entity, Vec2),
    (layer, scene): (usize, S),
) {
    let target = targets.add(item_pictures::target(item_pictures::pixels(size, scale)));
    let picture = commands
        .spawn((
            bar::placed(Vec2::ZERO, size),
            MaterialNode(layers.add(Layer {
                figures: target.clone(),
            })),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(picture);
    commands.spawn((
        scene.clone(),
        item_pictures::camera(
            target,
            (item_pictures::WindowPixels::Part(size), size),
            (-2, layer),
        ),
    ));
}

/// Where an item of `size` at the cell `at` stands, turned by its type's `pose`: its model's
/// origin at the centre of its rectangle, the grid's top left the origin, the rows going down;
/// the pose `S · Rx · Ry · Rz(−·)` then its offsets along x and z of the game's frame (Z up,
/// `0x434270`) taken into the models' (Y up, `opensacred-convert`'s `to_gltf`); a record of the
/// scale 0 the identity.
///
/// The original client mirrors models' `y` on load (`0x411F50`, docs/re/drawing.md, "The models'
/// turn"), which Direct3D's left-handed view undoes; converted glTF models stay right-handed
/// rotated −90° about X (`iso.rs`), so the pose's turns about x and z run the other way here.
pub(crate) fn placement(at: (u8, u8), size: (u8, u8), pose: Pose) -> Transform {
    let centre = Vec3::new(
        (f32::from(at.0) + f32::from(size.0) / 2.0) * CELL,
        -(f32::from(at.1) + f32::from(size.1) / 2.0) * CELL,
        0.0,
    );
    posed(centre, pose)
}

/// An item's model with its origin at `centre`, turned by its type's `pose` as [`placement`]
/// turns it (`0x40E9C0`), the grid's and a weapon set's slot's alike (`sets`).
pub(crate) fn posed(centre: Vec3, pose: Pose) -> Transform {
    if pose.scale == 0.0 {
        return Transform::from_translation(centre);
    }
    let [a, b, c] = pose.turns;
    let game = Mat4::from_translation(Vec3::new(pose.offsets[0], 0.0, pose.offsets[1]))
        * Mat4::from_rotation_z(-c)
        * Mat4::from_rotation_y(b)
        * Mat4::from_rotation_x(a)
        * Mat4::from_scale(Vec3::splat(pose.scale));
    let mirror = Mat4::from_scale(Vec3::new(1.0, -1.0, 1.0));
    let turn = Mat4::from_rotation_x(-FRAC_PI_2);
    Transform::from_translation(centre)
        * Transform::from_matrix(turn * mirror * game * mirror * turn.inverse())
}

/// Tints the cells while the inventory shows: under an item held over the grid by where it
/// would go, green, purple or red (`0x5DC430`); else under an item blue, or red where the hero
/// may not use it (`0x54ABE0`, #1417).
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources, queries and locals as arguments"
)]
fn tint(
    (shown, page): (Res<Shown>, Res<crate::inventory::Page>),
    pack: Res<Pack>,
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
        Local<Option<Option<HeldOver>>>,
        Local<HashMap<u32, bool>>,
    ),
) {
    if !shown.0 {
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
            let at = on_grid(&pointer, &ui_scale, &windows, &page)?;
            let (cell, highlight) = pack.grid.held_highlight((at.x, at.y), held.size, true)?;
            Some((cell, held.size, highlight))
        });
    let dirty = last_held.is_none()
        || *last_held != Some(held)
        || shown.is_changed()
        || page.is_changed()
        || pack.is_changed()
        || rules.is_changed()
        || wearing.is_changed()
        || !added.is_empty();
    if !dirty {
        return;
    }
    *last_held = Some(held);
    let wearer = wearing.wearer();
    refused_cache.clear();
    for (key, dropped) in &pack.items {
        refused_cache.insert(
            *key,
            refuses(wearer.as_ref(), (&rules, tables.as_deref()), dropped),
        );
    }
    let refused = |key: u32| refused_cache.get(&key).copied().unwrap_or(false);
    let marked = |key: u32| pack.marked(key);
    for (tint, mut colour) in &mut tints {
        let wanted = cell_tint(&pack.grid, held, tint.0, refused, marked);
        colour.set_if_neq(BackgroundColor(wanted));
    }
}

/// An item held over a grid: the cell it would go to, its size, and where it would go.
pub(crate) type HeldOver = ((i32, i32), (u8, u8), Highlight);

/// The tint of the cell `cell` of `grid` (`0x5DC430`), accumulating per-cell flags and resolving
/// them in ascending override order: `0x01` green (`FITS_TINT`) < `0x02` blue (`ITEM_TINT`) <
/// `0x04` red (`REFUSED_TINT`) < `0x10` pale yellow (`MARKED_TINT`) < `(bits & 3) == 3` purple
/// (`SWAPS_TINT`).
pub(crate) fn cell_tint(
    grid: &Grid,
    held: Option<HeldOver>,
    cell: (u8, u8),
    refused: impl Fn(u32) -> bool,
    marked: impl Fn(u32) -> bool,
) -> Color {
    let mut bits: u8 = 0;
    if let Some(placed) = grid.at(cell) {
        bits |= 0x02;
        if refused(placed.key) {
            bits |= 0x04;
        }
        if marked(placed.key) {
            bits |= 0x10;
        }
    }
    if let Some((at, size, highlight)) = held {
        match highlight {
            Highlight::Fits | Highlight::Swaps if Grid::held_over(cell, at, size) => {
                bits |= 0x01;
            }
            Highlight::Refused if Grid::held_over(cell, at, size) => {
                bits |= 0x04;
            }
            Highlight::AllRefused => {
                bits |= 0x04;
            }
            _ => {}
        }
    }
    let mut colour = Color::NONE;
    if bits & 0x01 != 0 {
        colour = FITS_TINT;
    }
    if bits & 0x02 != 0 {
        colour = ITEM_TINT;
    }
    if bits & 0x04 != 0 {
        colour = REFUSED_TINT;
    }
    if bits & 0x10 != 0 {
        colour = MARKED_TINT;
    }
    if bits & 0x03 == 0x03 {
        colour = SWAPS_TINT;
    }
    colour
}

/// Whether the hero that `wearer` tells of may not use the item `dropped` (`0x54ABE0`, #1417),
/// by its type's demands and what it asks of the hero (#2410).
pub(crate) fn refuses(
    wearer: Option<&opensacred_rules::equipment::Wearer>,
    (rules, tables): (&crate::fight::Rules, Option<&Tables>),
    dropped: &Dropped,
) -> bool {
    let (Some(wearer), Some(tables)) = (wearer, tables) else {
        return false;
    };
    let asks = tables.asks(dropped, rules);
    !opensacred_rules::equipment::may_use(wearer, &asks)
}

/// Lays the items' models out as the pack holds them, while the inventory shows: a model for each
/// item, made as it comes, taken away as it goes, and moved where the item moves (the sort,
/// #1321); and their sockets' icons over them (#1691).
fn lay_out(
    mut commands: Commands,
    (shown, page): (Res<Shown>, Res<crate::inventory::Page>),
    pack: Res<Pack>,
    (tables, images, assets): Looks,
    mut models: Query<(Entity, &Model, &mut Transform)>,
    added: Query<(), Added<Tint>>,
    mut icons: Query<(Entity, &mut Icons)>,
) {
    if !shown.0
        || page.0 != ITEMS_PAGE
        || !(pack.is_changed() || shown.is_changed() || !added.is_empty())
    {
        return;
    }
    let Some(tables) = tables else {
        return;
    };
    let laid = models
        .iter_mut()
        .map(|(entity, model, transform)| (entity, model.0, transform))
        .collect();
    lay_models(
        &mut commands,
        (&tables, &assets),
        (&pack.items, &pack.grid),
        laid,
        (ITEMS, |key| (Scene, Model(key))),
    );
    lay_icons(
        &mut commands,
        (&tables, &images, &assets),
        (&pack.items, &pack.grid),
        (&mut icons, ITEMS),
    );
}

/// Lays the models of the items of a grid out (`items` by their keys, `grid` their places): a
/// model for each item, made as it comes (`made` of its key, in the render layer `layer`), taken
/// away as it goes, and moved where the item moves; `laid` the models made before, by their keys.
pub(crate) fn lay_models<B: Bundle>(
    commands: &mut Commands,
    (tables, assets): (&Tables, &AssetServer),
    (items, grid): (&[(u32, Dropped)], &Grid),
    mut laid: Vec<(Entity, u32, Mut<Transform>)>,
    (layer, made): (usize, impl Fn(u32) -> B),
) {
    for (entity, key, _) in &laid {
        if !grid.items.iter().any(|item| item.key == *key) {
            commands.entity(*entity).despawn();
        }
    }
    for placed in &grid.items {
        let Some(item) = items
            .iter()
            .find(|(key, _)| *key == placed.key)
            .map(|(_, dropped)| dropped.item)
        else {
            continue;
        };
        let Some((model, texture, pose)) = tables.look(item) else {
            continue;
        };
        let at = placement(placed.at, placed.size, pose);
        if let Some((.., transform)) = laid.iter_mut().find(|(_, key, _)| *key == placed.key) {
            if **transform != at {
                **transform = at;
            }
            continue;
        }
        let mut entity = commands.spawn((
            made(placed.key),
            Matte,
            crate::model_effects::ItemType(item),
            crate::models::scene(assets, model),
            at,
            RenderLayers::layer(layer),
            DespawnOnExit(AppState::InGame),
        ));
        if let Some(texture) = texture {
            entity.insert(Retexture::load(assets, texture));
        }
    }
}

/// The copies of the items' parts' materials that [`layer`] made, by the material copied: non-owning
/// [`AssetId`]s upgraded while any live UI item still holds them so closed inventory/tooltip scenes
/// drop their [`ApartMaterial`]s and let `model_effects::Apart` prune them (#6114).
type Copies = HashMap<AssetId<StandardMaterial>, AssetId<ApartMaterial>>;

/// A part of an item's model over its type's effect, and its two materials: its laid copy,
/// drawn at the options' detail 0, and its copy over the effect, drawn above it
/// (`model_effects::shown`, #2943).
#[derive(Component)]
pub(crate) struct Dressed {
    laid: Handle<ApartMaterial>,
    over: Handle<ApartMaterial>,
}

/// A part of an item's model over its type's effect whose copy over the effect waits for the
/// effect's textures: the material it came with, which the copy is made of.
#[derive(Component)]
pub(crate) struct Undressed(Handle<StandardMaterial>);

/// A part of an item's model as [`layer`] reads it: the material it came with until its copy
/// takes its place, its copy, its effect, the material it came with while its copy over the
/// effect waits, and its two looks over the effect where it has them.
type Part = (
    Option<&'static MeshMaterial3d<StandardMaterial>>,
    Option<&'static mut MeshMaterial3d<ApartMaterial>>,
    Option<&'static crate::models::Effect>,
    Option<&'static Undressed>,
    Option<&'static Dressed>,
);

/// Puts each part of the items' models into their camera's layer as their scenes come in, and
/// gives it an unlit copy of its material: the original's item draw turns the lighting off but for
/// an object of a second texture, which no item of a game of one player is known to have, so that
/// an item shows its texture's colours with no shade (`0x40E9C0` at `0x40EFEC`, `0x40F270`;
/// docs/re/drawing.md, "The models drawn apart", #3720). The copy lays each texel by its alpha over
/// what lies behind with no alpha test, as that draw blends (`model_effects::Making::laid`,
/// #5234): the smith's upgrade's round token shows round by its corners' alpha 0. A part over its
/// type's effect of the kinds 1 to 4 (`models::Effect`) takes the copy over it instead once its
/// textures are in, as the original's orthographic item draw lays it (`0x40F270`,
/// `model_effects::ApartMaterial`; #1875), and its laid copy again while the options' detail is 0,
/// as that draw reads it at every frame (`0x40EA06`, #2943).
pub(crate) fn layer(
    mut commands: Commands,
    models: Query<(Entity, &RenderLayers), With<Matte>>,
    children: Query<&Children>,
    layered: Query<(), With<RenderLayers>>,
    mut parts: Query<Part>,
    (materials, mut making, settings): (
        Res<Assets<StandardMaterial>>,
        crate::model_effects::Making,
        Option<Res<crate::settings::Settings>>,
    ),
    (mut apart_events, mut laid, mut over): (
        MessageReader<AssetEvent<ApartMaterial>>,
        Local<Copies>,
        Local<Copies>,
    ),
) {
    if apart_events.read().any(|event| {
        matches!(
            event,
            AssetEvent::Removed { .. } | AssetEvent::Unused { .. }
        )
    }) {
        laid.retain(|src, dst| materials.contains(*src) && making.contains(*dst));
        over.retain(|src, dst| materials.contains(*src) && making.contains(*dst));
    }
    let shown = crate::model_effects::shown(settings.as_deref());
    for (model, layers) in &models {
        for part in children.iter_descendants(model) {
            if !layered.contains(part) {
                commands.entity(part).insert(layers.clone());
            }
            let Ok((came, copy, effect, undressed, looks)) = parts.get_mut(part) else {
                continue;
            };
            // Its look of the detail, once it has both.
            if let Some(looks) = looks {
                let wanted = if shown { &looks.over } else { &looks.laid };
                if let Some(mut copy) = copy
                    && copy.0 != *wanted
                {
                    copy.0 = wanted.clone();
                }
                continue;
            }
            // The material it came with as its scene came in, else the one that its copy over its
            // effect waits to be made of.
            let Some(source) = came
                .map(|came| &came.0)
                .or(undressed.map(|undressed| &undressed.0))
                .cloned()
            else {
                continue;
            };
            let id = source.id();
            let Some(base) = materials.get(id) else {
                continue;
            };
            let base = StandardMaterial {
                unlit: true,
                ..base.clone()
            };
            let alone = laid
                .get(&id)
                .copied()
                .and_then(|dst| making.get_strong(dst))
                .unwrap_or_else(|| {
                    let made = making.laid(base.clone());
                    laid.insert(id, made.id());
                    made
                });
            let dressed = effect.and_then(|effect| {
                over.get(&id)
                    .copied()
                    .and_then(|dst| making.get_strong(dst))
                    .or_else(|| {
                        let made = making.over(base, effect, false)?;
                        over.insert(id, made.id());
                        Some(made)
                    })
            });
            let mut part = commands.entity(part);
            if came.is_some() {
                part.remove::<MeshMaterial3d<StandardMaterial>>();
            }
            match dressed {
                Some(dressed) => {
                    let drawn = if shown { &dressed } else { &alone }.clone();
                    part.remove::<Undressed>().insert((
                        MeshMaterial3d(drawn),
                        Dressed {
                            laid: alone,
                            over: dressed,
                        },
                    ));
                }
                // Its laid copy while its effect's textures load.
                None if came.is_some() => {
                    part.insert(MeshMaterial3d(alone));
                    if effect.is_some() {
                        part.insert(Undressed(source));
                    }
                }
                None => {}
            }
        }
    }
}

/// The backpack's grid on the inventory's items' page.
pub struct BackpackPlugin;

impl Plugin for BackpackPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (show, lay_out, tint, layer)
                .chain()
                .after(crate::inventory::Opened)
                .run_if(in_state(AppState::InGame)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cell_tint_matches_0x5dc430_swap_overhang_oversized_and_flag_priority() {
        let mut grid = Grid::new(4, 4);
        assert!(grid.place(7, (0, 0), (1, 1)));
        let is_marked = |key: u32| key == 7;
        let is_refused = |key: u32| key == 7;
        let none = |_: u32| false;

        // 1. Valid 2x3 swap over 1x1 item at (0, 0): occupied (0, 0) turns purple (even when
        // unusable or marked), while free footprint cells turn green.
        let swap = grid
            .held_highlight((16.0, 32.0), (2, 3), true)
            .map(|(at, h)| (at, (2, 3), h));
        assert_eq!(swap, Some(((0, 0), (2, 3), Highlight::Swaps)));
        assert_eq!(cell_tint(&grid, swap, (0, 0), none, none), SWAPS_TINT);
        assert_eq!(cell_tint(&grid, swap, (0, 0), is_refused, none), SWAPS_TINT);
        assert_eq!(cell_tint(&grid, swap, (0, 0), none, is_marked), SWAPS_TINT);
        for free in [(1, 0), (0, 1), (1, 1), (0, 2), (1, 2)] {
            assert_eq!(
                cell_tint(&grid, swap, free, none, none),
                FITS_TINT,
                "{free:?}"
            );
        }

        // 2. Overhanging 2x3 at column 3 (right edge): no highlight, empty (3, 0) stays NONE.
        let overhang = grid
            .held_highlight((112.0, 32.0), (2, 3), true)
            .map(|(at, h)| (at, (2, 3), h));
        assert_eq!(overhang, None);
        assert_eq!(cell_tint(&grid, overhang, (3, 0), none, none), Color::NONE);

        // 3. Marked item 0x40 under refused placement: MARKED_TINT (0x10) beats refusal red (0x04).
        let refused_held = Some(((0, 0), (2, 2), Highlight::Refused));
        assert_eq!(
            cell_tint(&grid, refused_held, (0, 0), none, is_marked),
            MARKED_TINT
        );
        assert_eq!(
            cell_tint(&grid, refused_held, (1, 0), none, is_marked),
            REFUSED_TINT
        );

        // 4. Oversized 1x4 item over 2x3 grid at (48, 80) and (48, 120): all 6 cells turn red,
        // including (0, 0) outside the 1x4 footprint.
        let small = Grid::new(2, 3);
        for point in [(48.0, 80.0), (48.0, 120.0)] {
            let over = small
                .held_highlight(point, (1, 4), true)
                .map(|(at, h)| (at, (1, 4), h));
            assert_eq!(over, Some(((0, 0), (1, 4), Highlight::AllRefused)));
            for c in 0..2 {
                for r in 0..3 {
                    assert_eq!(
                        cell_tint(&small, over, (c, r), none, none),
                        REFUSED_TINT,
                        "{point:?} cell ({c}, {r})"
                    );
                }
            }
        }
    }

    #[test]
    fn backpack_tint_ignores_held_blacksmith_upgrade() {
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
            .insert_resource(crate::inventory::Page(0))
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
    fn an_item_stands_at_its_rectangles_centre_turned_into_the_models_frame() {
        // A sword of 1 × 3 at the column 2, unturned: its origin at (80, −48).
        let plain = Pose {
            scale: 1.0,
            ..Pose::default()
        };
        let at = placement((2, 0), (1, 3), plain);
        assert!((at.translation - Vec3::new(80.0, -48.0, 0.0)).length() < 1e-4);
        assert!(at.rotation.angle_between(Quat::IDENTITY) < 1e-4);
        // The game's offset along its z, its up, goes up the models' y.
        let raised = placement(
            (0, 0),
            (1, 1),
            Pose {
                offsets: [0.0, 5.0],
                ..plain
            },
        );
        assert!((raised.translation - Vec3::new(16.0, -11.0, 0.0)).length() < 1e-4);
        // A turn about the game's up turns about the models' y.
        let turned = placement(
            (0, 0),
            (1, 1),
            Pose {
                turns: [0.0, 0.0, FRAC_PI_2],
                ..plain
            },
        );
        let forward = turned.rotation * Vec3::X;
        assert!(forward.y.abs() < 1e-4 && forward.z.abs() > 0.99);
        // The torch's turn about the game's x stands its shaft, along its file's y (the models'
        // −z), upright through the mirror.
        let torch = placement(
            (0, 0),
            (1, 2),
            Pose {
                turns: [-1.52, 0.0, 0.0],
                ..plain
            },
        );
        assert!((torch.rotation * Vec3::NEG_Z).y > 0.99);
        // A record of the scale 0 leaves the model as it is.
        let none = placement((0, 0), (1, 1), Pose::default());
        assert_eq!(none.scale, Vec3::ONE);
    }

    #[test]
    fn an_items_sockets_show_their_icons_along_its_bottom_filled_first() {
        let dropped = |item, socketed: usize| Dropped {
            kind: opensacred_rules::drops::Kind::Other,
            item,
            level: 0,
            key: 16,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: (0..socketed)
                .map(|_| opensacred_rules::smith::Socketed {
                    item: dropped_ring(),
                    values: opensacred_rules::fight::ItemValues::default(),
                    tier: 0,
                })
                .collect(),
            name_key: 0,
            script: None,
        };
        let mut grid = Grid::new(COLUMNS, ROWS);
        assert!(grid.place(1, (2, 0), (1, 3)));
        assert!(grid.place(2, (4, 1), (2, 2)));
        let items = [(1, dropped(1712, 1)), (2, dropped(4007, 0))];
        // The dagger: a silver socket filled, then a gold one of the kind 4 and a bronze, empty;
        // the helmet five sockets, of which four show.
        let kinds = |dropped: &Dropped| match dropped.item {
            1712 => [2, 4, 1, 0, 0, 0, 0, 0],
            _ => [3, 3, 3, 3, 3, 0, 0, 0],
        };
        let icons = socket_icons((&items, &grid), kinds, |_| Vec2::splat(8.0));
        assert_eq!(
            icons[..3],
            [
                (397, Vec2::new(64.0, 86.0)),
                (395, Vec2::new(72.0, 86.0)),
                (393, Vec2::new(80.0, 86.0)),
            ]
        );
        assert_eq!(icons.len(), 3 + 4);
        assert_eq!(icons[6], (395, Vec2::new(128.0 + 24.0, 86.0)));
        // A worn helmet's in its frame, at its bottom left as the grid's (#3096).
        let frame = Rect::new(96.0, 6.0, 160.0, 70.0);
        let worn = item_icons(&dropped(4007, 1), [1, 2, 0, 0, 0, 0, 0, 0], frame, |_| {
            Vec2::splat(8.0)
        });
        assert_eq!(
            worn,
            [(396, Vec2::new(96.0, 60.0)), (394, Vec2::new(104.0, 60.0))]
        );
    }

    fn dropped_ring() -> Dropped {
        Dropped {
            kind: opensacred_rules::drops::Kind::Other,
            item: 4876,
            level: 0,
            key: 16,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        }
    }

    #[test]
    fn layer_cache_releases_apart_materials_when_items_despawn() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<StandardMaterial>()
            .init_asset::<ApartMaterial>()
            .init_resource::<crate::model_effects::Apart>()
            .add_systems(Update, layer);

        let src = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let root = app
            .world_mut()
            .spawn((Matte, RenderLayers::layer(ITEMS)))
            .id();
        let part = app
            .world_mut()
            .spawn((MeshMaterial3d(src.clone()), ChildOf(root)))
            .id();

        app.update();
        let apart_id = app
            .world()
            .get::<MeshMaterial3d<ApartMaterial>>(part)
            .expect("part converted to ApartMaterial")
            .0
            .id();
        assert!(
            app.world()
                .resource::<Assets<ApartMaterial>>()
                .contains(apart_id)
        );

        app.world_mut().entity_mut(root).despawn();
        app.update();
        app.update();
        assert!(
            !app.world()
                .resource::<Assets<ApartMaterial>>()
                .contains(apart_id),
            "Local<Copies> must not keep ApartMaterial alive after UI item despawns"
        );
    }
}
