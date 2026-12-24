//! The cursor's item (#1269; docs/re/inventory.md, §3 "The clicks on the items' page" and §6):
//! the left button on the grid takes the item under the cursor onto it with no sound, puts the
//! held item where it fits with its category's sound (`(9, 1)`), or in place of the one item under
//! it, which goes onto the cursor (`0x6C0150`); an item picked up while the items' page shows goes
//! onto the empty cursor (`pickup`). The held item is its 3D model centred on the cursor (seen in
//! the original with a potion), drawn over everything by a camera of its own as the grid's items
//! are drawn (`backpack`), and the system's cursor hides while it is held: the item stays the
//! cursor (`0x611E70`); the cell it goes to is the one under the cursor less its offset
//! (`0x655810`). A left click on the world drops it beside the hero, on the cell toward the
//! click that may be walked on (`cEngine::dropItem`, `0x611620`), and does nothing else. Shift
//! with a left press on a backpack's item, the cursor empty and neither a merchant's window nor
//! the town stash's showing, drops that item beside the hero, or turns it into its worth in gold
//! for a hero who wears seven pieces of the set 53 (`drop_shifted`, #1670).

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy::ui_render::prelude::MaterialNode;
use bevy::window::{CursorOptions, PrimaryWindow};
use opensacred_rules::inventory::{Put, drop_cell, held_at};
use opensacred_rules::set_bonuses;

use crate::backpack::{self, Matte, cell_under, on_grid};
use crate::buildings::Buildings;
use crate::choice::Layer;
use crate::drops::{self, Dice, Pose, Tables};
use crate::frame::{Control, Unpaused};
use crate::game::AppState;
use crate::hero::Body;
use crate::hud::Pointer;
use crate::inventory::Shown;
use crate::item_pictures;
use crate::npcs::Retexture;
use crate::pickup::Pack;
use crate::terrain::Heights;
use crate::{attack, hero, paths, pick, sfx};

/// The render layer of the held item's model, and how high its picture lies over the interface.
const HELD: usize = 11;
pub(crate) const OVER_ALL: i32 = 1_000;

/// The held item's fullscreen picture node, kept alive for the game session.
#[derive(Component)]
struct ViewNode;

/// The held item's persistent camera, auto-idled by [`item_pictures::DrawnOnChange`].
#[derive(Component)]
struct ViewCamera;

/// The held item's model: its key in the pack, its size and its pose.
#[derive(Component)]
struct Model {
    key: u32,
    size: (u8, u8),
    pose: Pose,
}

/// `UI_INV_PUTFAILED01`, the grid's refusal of what the cursor holds that is no item (`(9, 2)`).
const PUT_FAILED: u32 = 7004;

/// The sound of an item of the category `category` put into the grid or a slot (`(9, 1)` and
/// `(9, 5)`, docs/re/sound.md, "Items, gold and levels"), and its rate.
pub(crate) fn put_sound(category: u8) -> (u32, (f32, sfx::Roll)) {
    let id = match category {
        6 | 18 | 19 | 21 | 23 | 24 => 7116,
        8 => 7007,
        9 => 7019,
        13 => 7115,
        14 => 7114,
        16 => 7107,
        17 => 7113,
        20 | 28 => 7020,
        _ => return (7005, (0.45, sfx::Roll::Share(0.1))),
    };
    (id, (0.4, sfx::Roll::Share(0.2)))
}

/// The backpack's grid's press, which a merchant's sale by Shift goes before (#1619).
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Click;

/// A left click on the grid while the inventory shows (`0x6C0150`): with the cursor empty, the
/// item under it onto the cursor, but with Shift; with an item, put where it fits, with its sound,
/// or in place of the one item under it; else nothing, and nothing while the purchase window asks.
/// With an art or a combo on the cursor, the refusal's sound alone (the event (9, 2), `0x6C092B`,
/// #1672).
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn click(
    (shown, page): (Res<Shown>, Res<crate::inventory::Page>),
    (buttons, keys): (Res<ButtonInput<MouseButton>>, crate::controls::Keys),
    (pointer, ui_scale): (Res<Pointer>, Res<UiScale>),
    windows: Query<&Window>,
    (mut pack, art): (ResMut<Pack>, Option<Res<crate::art_slots::HeldArt>>),
    tables: Option<Res<Tables>>,
    mut sounds: MessageWriter<sfx::Play>,
    asking: Option<Res<crate::purchase::Asking>>,
) {
    if !shown.0 || asking.is_some() || !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let Some(at) = on_grid(&pointer, &ui_scale, &windows, &page) else {
        return;
    };
    let Some(cell) = cell_under(at) else {
        return;
    };
    if art.is_some_and(|art| art.0.is_some()) {
        sounds.write(sfx::Play {
            sound: sfx::Of::Id(PUT_FAILED),
            at: None,
            rate: (0.5, sfx::Roll::None),
        });
        return;
    }
    let Some(held) = pack.held.clone() else {
        // Shift's press goes to the shops, the stash or the ground (`0x6C0150`, [`drop_shifted`]),
        // never onto the cursor.
        if !keys.pressed(crate::controls::Action::SendItem) && pack.lift(cell) {
            debug!("held: the item at {cell:?} onto the cursor");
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
    let put = pack.put_held(held_at((at.x, at.y), held.size));
    debug!("held: {} put at {cell:?}: {put:?}", held.dropped.item);
    if put == Put::Placed {
        let category = tables.map_or(0, |tables| tables.category(held.dropped.item));
        let (id, rate) = put_sound(category);
        sounds.write(sfx::Play {
            sound: sfx::Of::Id(id),
            at: None,
            rate,
        });
    }
}

/// Swaps the held item's model as an item comes onto or leaves the cursor, reusing a persistent
/// camera and full-window render target for the game session.
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn show(
    mut commands: Commands,
    pack: Res<Pack>,
    (tables, assets): (Option<Res<Tables>>, Res<AssetServer>),
    mut view_nodes: Query<&mut Visibility, (With<ViewNode>, Without<Model>)>,
    view_cameras: Query<(), With<ViewCamera>>,
    models: Query<(Entity, &Model)>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    mut targets: ResMut<Assets<Image>>,
    mut layers: ResMut<Assets<Layer>>,
) {
    if !pack.is_changed() {
        return;
    }
    let wanted = pack
        .held
        .as_ref()
        .zip(tables.as_deref())
        .filter(|(_, tables)| !crate::blacksmith::holds_upgrade(&pack, tables))
        .and_then(|(held, tables)| {
            tables
                .look(held.dropped.item)
                .map(|look| (held.key, held.size, look))
        });
    let key = wanted.as_ref().map(|(key, ..)| *key);
    if models.iter().map(|(_, model)| model.key).next() == key {
        return;
    }
    for (entity, _) in &models {
        commands.entity(entity).despawn();
    }
    let Some((key, size, (model, texture, pose))) = wanted else {
        for mut visibility in &mut view_nodes {
            visibility.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    if view_nodes.is_empty() || view_cameras.is_empty() {
        let Some(window) = window else {
            return;
        };
        let scale = (window.height() / crate::bar::SCREEN.y).max(0.01);
        let size = Vec2::new(window.width(), window.height()) / scale;
        let target = targets.add(item_pictures::target(item_pictures::pixels(size, scale)));
        commands.spawn((
            ViewNode,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            MaterialNode(layers.add(Layer {
                figures: target.clone(),
            })),
            GlobalZIndex(OVER_ALL),
            Pickable::IGNORE,
            DespawnOnExit(AppState::InGame),
        ));
        commands.spawn((
            ViewCamera,
            item_pictures::camera(
                target,
                (item_pictures::WindowPixels::Whole, size),
                (-3, HELD),
            ),
        ));
    } else {
        for mut visibility in &mut view_nodes {
            visibility.set_if_neq(Visibility::Inherited);
        }
    }
    let mut entity = commands.spawn((
        Model { key, size, pose },
        Matte,
        crate::models::scene(&assets, model),
        Transform::default(),
        Visibility::Hidden,
        RenderLayers::layer(HELD),
        DespawnOnExit(AppState::InGame),
    ));
    if let Some(texture) = texture {
        entity.insert(Retexture::load(&assets, texture));
    }
}

/// Keeps the held item's model at the cursor: its rectangle centred on it, on the window's pixels
/// of the original's screen; hidden while the cursor is off the window.
fn follow(
    pointer: Res<Pointer>,
    ui_scale: Res<UiScale>,
    mut models: Query<(&Model, &mut Transform, &mut Visibility)>,
) {
    for (model, mut transform, mut visibility) in &mut models {
        let Some(at) = pointer.0 else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let size = Vec2::new(f32::from(model.size.0), f32::from(model.size.1)) * backpack::CELL;
        let corner = at / ui_scale.0.max(0.01) - size / 2.0;
        let placed = Transform::from_xyz(corner.x, -corner.y, 0.0)
            * backpack::placement((0, 0), model.size, model.pose);
        transform.set_if_neq(placed);
        visibility.set_if_neq(Visibility::Inherited);
    }
}

/// Hides the system's cursor while an item is held, the item the cursor, and while the stand
/// stands (`stage`), whose frames show none.
fn cursor(
    pack: Res<Pack>,
    stand: Option<Res<crate::stage::Stand>>,
    mut options: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    let visible = pack.held.is_none() && stand.is_none();
    for mut options in &mut options {
        if options.visible != visible {
            options.visible = visible;
        }
    }
}

/// A left click on the world with an item held drops it beside the hero (`cEngine::dropItem`,
/// `0x611620`): on the first cell about the hero's, from the one toward the click, that may be
/// walked on, else the hero's own; the click does nothing else.
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn drop_held(
    mut commands: Commands,
    mut buttons: ResMut<ButtonInput<MouseButton>>,
    mut pack: ResMut<Pack>,
    pointer: Res<Pointer>,
    camera: Single<(&Camera, &GlobalTransform), crate::iso::Eye<With<Camera>>>,
    (heights, buildings): (Res<Heights>, Res<Buildings>),
    heroes: Query<(&Transform, &Body)>,
    (assets, tables, mut dice): (Res<AssetServer>, Option<Res<Tables>>, ResMut<Dice>),
) {
    if pack.held.is_none() || !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let (Some(tables), Some((transform, body))) = (tables, heroes.iter().next()) else {
        return;
    };
    // An upgrade (the cursor's kind 5) is no item to drop (#1662).
    if crate::blacksmith::holds_upgrade(&pack, &tables) {
        return;
    }
    buttons.reset(MouseButton::Left);
    let here = transform.translation;
    let level = body.level();
    let hero_cell = paths::cell_of(here.x, here.z);
    let (camera, view) = *camera;
    let toward = pointer
        .0
        .and_then(|cursor| camera.viewport_to_world(view, cursor).ok())
        .map(|ray| pick::order_point(ray, Some(&heights), Some(&buildings), (here.y, level)))
        .map_or(hero_cell, |point| paths::cell_of(point.x, point.z));
    let cell = drop_cell(hero_cell, toward, |cell| heights.walkable_on(cell, level));
    let Some(held) = pack.held.take() else {
        return;
    };
    info!(
        "held: {} dropped at {cell:?} beside the hero at {hero_cell:?}, toward {toward:?}",
        held.dropped.item
    );
    // Its `Use:` function goes with it (#3099), and its script name in it (#3147).
    let kept = pack.release_use(held.key);
    let dropped = drops::drop_at(
        &mut commands,
        (&assets, &tables, &mut dice),
        (cell, level),
        held.dropped,
    );
    // An item already carried passed `0x558080`'s `SetOnCollect` check (`+0x14` bit `0x4000`).
    commands.entity(dropped).insert(crate::pickup::Counted);
    if let Some(function) = kept {
        commands
            .entity(dropped)
            .insert(crate::pickup::KeptUse(function));
    }
}

/// Shift with a left press on the backpack's item, with the cursor empty and neither a merchant's
/// window nor the town stash's showing, drops the item beside the hero (`0x6C0150`: the engine's
/// event `0x14`, `cEngine::dropItem` at the hero's place); a hero who answers its query `0x51`
/// (seven pieces of the set 53 worn, `set_bonuses::into_gold`, #1670) turns it into its worth in
/// gold instead, its record's price (its query 3, `0x5BEB30(−1) + 8`), the item destroyed
/// (`0x5FBDB0`) and the worth added to the gold (`0x57FD80`).
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn drop_shifted(
    mut commands: Commands,
    (shown, page): (Res<Shown>, Res<crate::inventory::Page>),
    (buttons, keys): (Res<ButtonInput<MouseButton>>, crate::controls::Keys),
    (pointer, ui_scale): (Res<Pointer>, Res<UiScale>),
    windows: Query<&Window>,
    mut pack: ResMut<Pack>,
    (merchant, stash): (
        Option<Res<crate::merchant::Merchant>>,
        Res<crate::town_stash::Opened>,
    ),
    asking: Option<Res<crate::purchase::Asking>>,
    (heights, heroes): (
        Res<Heights>,
        Query<(&Transform, &Body, Option<&crate::fight::Holding>)>,
    ),
    (assets, tables, mut dice): (Res<AssetServer>, Option<Res<Tables>>, ResMut<Dice>),
) {
    if !shown.0
        || asking.is_some()
        || merchant.is_some()
        || stash.0.is_some()
        || pack.held.is_some()
        || !buttons.just_pressed(MouseButton::Left)
        || !keys.pressed(crate::controls::Action::SendItem)
    {
        return;
    }
    let (Some(tables), Some((transform, body, holding))) = (tables, heroes.iter().next()) else {
        return;
    };
    let Some(cell) = on_grid(&pointer, &ui_scale, &windows, &page).and_then(cell_under) else {
        return;
    };
    let Some(key) = pack.grid.at(cell).map(|placed| placed.key) else {
        return;
    };
    // Its `Use:` function goes with it (#3099), and its script name in it (#3147).
    let kept = pack.release_use(key);
    let Some((_, dropped)) = pack.take_out(key) else {
        return;
    };
    if holding.is_some_and(|holding| set_bonuses::into_gold(&holding.0.sets.worn)) {
        let worth = tables.worth(&dropped).max(0);
        pack.add_gold(worth);
        info!(
            "held: {} turned into {worth} gold, {} now",
            dropped.item, pack.gold
        );
        return;
    }
    let here = transform.translation;
    let level = body.level();
    let hero_cell = paths::cell_of(here.x, here.z);
    let cell = drop_cell(hero_cell, hero_cell, |cell| {
        heights.walkable_on(cell, level)
    });
    info!(
        "held: {} dropped from the backpack at {cell:?}",
        dropped.item
    );
    let dropped = drops::drop_at(
        &mut commands,
        (&assets, &tables, &mut dice),
        (cell, level),
        dropped,
    );
    // An item already carried passed `0x558080`'s `SetOnCollect` check (`+0x14` bit `0x4000`).
    commands.entity(dropped).insert(crate::pickup::Counted);
    if let Some(function) = kept {
        commands
            .entity(dropped)
            .insert(crate::pickup::KeptUse(function));
    }
}

/// The cursor's item.
pub struct HeldPlugin;

impl Plugin for HeldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                click.in_set(Click).before(show),
                drop_shifted.in_set(Click),
                (show, follow, cursor)
                    .chain()
                    .before(backpack::layer)
                    .after(crate::inventory::Opened),
                drop_held
                    .in_set(Control)
                    .in_set(Unpaused)
                    .before(attack::aim)
                    .before(crate::making::aim)
                    .before(hero::steer),
            )
                .run_if(in_state(AppState::InGame)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_item_put_sounds_by_its_category() {
        assert_eq!(put_sound(9).0, 7019);
        assert_eq!(put_sound(13).0, 7115);
        assert_eq!(put_sound(24).0, 7116);
        let (metal, (base, _)) = put_sound(5);
        assert_eq!((metal, base), (7005, 0.45));
    }
}
