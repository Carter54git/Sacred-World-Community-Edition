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
use bevy::window::PrimaryWindow;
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
pub(crate) fn click(
    (shown, page): (Res<Shown>, Res<crate::inventory::Page>),
    (buttons, keys): (Res<ButtonInput<MouseButton>>, crate::controls::Keys),
    (pointer, ui_scale): (Res<Pointer>, Res<UiScale>),
    windows: Query<&Window>,
    (mut pack, art): (ResMut<Pack>, Option<Res<crate::art_slots::HeldArt>>),
    tables: Option<Res<Tables>>,
    mut sounds: MessageWriter<sfx::Play>,
    modals: crate::inventory::Modals,
) {
    if modals.blocks()
        || !shown.0
        || !buttons.just_pressed(MouseButton::Left)
        || keys.pressed(crate::controls::Action::SendItem)
    {
        return;
    }
    // Not followed (#6668): in hardcore mode (0x182EE50) after a death (0x4246F0 != 0), ignore
    // inventory, equipment, gold-line and weapon-set clicks (0x6C01E7, 0x6B6B4D, 0x6A629E,
    // 0x6E1E0C).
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
        if pack.lift(cell) {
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
/// camera and full-window render target for the game session, and hiding the held view while the
/// world map shows (`0x6C7BB0`; docs/re/maps.md, "The window").
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn show(
    mut commands: Commands,
    pack: Res<Pack>,
    map: Option<Res<crate::world_map::Map>>,
    (tables, assets): (Option<Res<Tables>>, Res<AssetServer>),
    mut view_nodes: Query<&mut Visibility, (With<ViewNode>, Without<Model>)>,
    view_cameras: Query<(), With<ViewCamera>>,
    models: Query<(Entity, &Model)>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    mut targets: ResMut<Assets<Image>>,
    mut layers: ResMut<Assets<Layer>>,
) {
    let map_shown = map.as_deref().is_some_and(|map| map.shown);
    let map_changed = map.as_ref().is_some_and(DetectChanges::is_changed);
    if !pack.is_changed() && !map_changed {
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
                .map(|look| (held.key, held.size, held.dropped.item, look))
        });
    let key = wanted.as_ref().map(|(key, ..)| *key);
    if models.iter().map(|(_, model)| model.key).next() == key {
        let shown = if key.is_some() && !map_shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        for mut visibility in &mut view_nodes {
            visibility.set_if_neq(shown);
        }
        return;
    }
    for (entity, _) in &models {
        commands.entity(entity).despawn();
    }
    let Some((key, size, item, (model, texture, pose))) = wanted else {
        for mut visibility in &mut view_nodes {
            visibility.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    let view_visibility = if map_shown {
        Visibility::Hidden
    } else {
        Visibility::Inherited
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
            view_visibility,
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
            visibility.set_if_neq(view_visibility);
        }
    }
    let mut entity = commands.spawn((
        Model { key, size, pose },
        Matte,
        crate::model_effects::ItemType(item),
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
/// of the original's screen; hidden while the cursor is off the window or the world map shows.
fn follow(
    pointer: Res<Pointer>,
    ui_scale: Res<UiScale>,
    map: Option<Res<crate::world_map::Map>>,
    mut models: Query<(&Model, &mut Transform, &mut Visibility)>,
) {
    let map_shown = map.as_deref().is_some_and(|map| map.shown);
    for (model, mut transform, mut visibility) in &mut models {
        let Some(at) = (!map_shown).then_some(pointer.0).flatten() else {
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

/// Hides the cursor while an item is held (unless the world map shows, `0x6C7BB0`), the item the
/// cursor, and while the stand stands (`stage`), whose frames show none. Uses
/// [`crate::hud::CursorHidden`] (a transparent custom cursor) instead of `CursorOptions::visible`
/// so Windows `winit` does not narrow borderless fullscreen confinement to a 1 × 1 center lock.
fn cursor(
    pack: Res<Pack>,
    map: Option<Res<crate::world_map::Map>>,
    stand: Option<Res<crate::stage::Stand>>,
    mut hidden: ResMut<crate::hud::CursorHidden>,
) {
    let hide = (pack.held.is_some() && !map.is_some_and(|map| map.shown)) || stand.is_some();
    hidden.set_if_neq(crate::hud::CursorHidden(hide));
}

/// A left click on the world with an item held consumes the click (`0x6172C0`; docs/re/items.md,
/// "The click"): where nothing lies under the cursor (`UnderCursor`), it drops the held item
/// beside the hero (`cEngine::dropItem`, `0x611620`), on the first cell about the hero's, from the
/// one toward the click, that may be walked on, else the hero's own; where an object lies under
/// the cursor, it neither drops the item nor passes the click to downstream world handlers.
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn drop_held(
    mut commands: Commands,
    mut buttons: ResMut<ButtonInput<MouseButton>>,
    mut pack: ResMut<Pack>,
    (pointer, under): (Res<Pointer>, Option<Res<crate::under_cursor::UnderCursor>>),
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
    if under.is_some_and(|under| under.0.is_some()) {
        return;
    }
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
        (&assets, &tables, Some(&heights), &mut dice),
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
    modals: crate::inventory::Modals,
    (heights, heroes): (
        Res<Heights>,
        Query<(&Transform, &Body, Option<&crate::fight::Holding>)>,
    ),
    (assets, tables, mut dice): (Res<AssetServer>, Option<Res<Tables>>, ResMut<Dice>),
) {
    if modals.blocks()
        || !shown.0
        || merchant.is_some()
        || stash.0.is_some()
        || pack.held.is_some()
        || !buttons.just_pressed(MouseButton::Left)
        || !keys.pressed(crate::controls::Action::SendItem)
    {
        return;
    }
    // Not followed (#6662): Shift+left transfers backpack item to UI_WND_TRADE entry 0x1A while
    // +0xBB4 == 0 (0x6C0150, 0x75AA30, 0x6EBC40).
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
        (&assets, &tables, Some(&heights), &mut dice),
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

/// Restores the cursor when leaving a game so quitting to the menus while holding an item never
/// leaves the cursor hidden (docs/re/window.md).
fn restore_cursor(mut hidden: ResMut<crate::hud::CursorHidden>) {
    hidden.set_if_neq(crate::hud::CursorHidden(false));
}

/// The cursor's item.
pub struct HeldPlugin;

impl Plugin for HeldPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<crate::hud::CursorHidden>()
            .add_systems(OnExit(AppState::InGame), restore_cursor)
            .add_systems(
                Update,
                (
                    click.in_set(Click).in_set(Unpaused).before(show),
                    drop_shifted.in_set(Click).in_set(Unpaused),
                    (show, follow, cursor)
                        .chain()
                        .before(backpack::layer)
                        .before(crate::hud::cursor)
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

    #[test]
    fn clicking_a_world_object_with_a_held_item_neither_drops_nor_acts() {
        use opensacred_rules::drops::{Dropped, Kind};
        let mut app = App::new();
        app.add_plugins((
            bevy::prelude::MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            bevy::world_serialization::WorldSerializationPlugin,
        ));
        let mut pack = Pack::default();
        let item = Dropped {
            item: 1711,
            kind: Kind::Weapon,
            level: 1,
            quality: 0,
            key: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        };
        assert!(pack.hold(item.clone(), (1, 1)));
        app.insert_resource(pack)
            .insert_resource(Tables::of_items(&[(1711, 5, 0)]))
            .insert_resource(Dice(opensacred_rules::spawning::Rng::of(0, 0, 1)))
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<attack::Aim>()
            .init_resource::<Heights>()
            .init_resource::<Buildings>()
            .insert_resource(Pointer(Some(Vec2::new(100.0, 100.0))))
            .init_resource::<crate::under_cursor::UnderCursor>()
            .add_systems(
                Update,
                (
                    drop_held.before(hero::steer),
                    hero::steer,
                    crate::pickup::pick.after(hero::steer),
                ),
            );
        let mut camera = Camera::default();
        camera.computed.clip_from_view =
            Projection::Orthographic(OrthographicProjection::default_3d()).get_clip_from_view();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(800, 600),
            scale_factor: 1.0,
        });
        app.world_mut().spawn((
            camera,
            GlobalTransform::from(
                Transform::from_translation(Vec3::new(0.0, 200.0, 200.0))
                    .looking_at(Vec3::ZERO, Vec3::Y),
            ),
        ));
        let hero = app
            .world_mut()
            .spawn((Transform::default(), Body::standing()))
            .id();
        let lying = app
            .world_mut()
            .spawn((
                crate::drops::Lying {
                    dropped: item,
                    resting: true,
                    level: None,
                },
                GlobalTransform::from_translation(Vec3::new(150.0, 0.0, 150.0)),
            ))
            .id();
        // Clicking while an object is under the cursor keeps the item held and blocks walk/pickup.
        app.world_mut()
            .resource_mut::<crate::under_cursor::UnderCursor>()
            .0 = Some(lying);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(app.world().resource::<Pack>().held.is_some());
        assert_eq!(
            app.world_mut()
                .query::<&crate::drops::Lying>()
                .iter(app.world())
                .count(),
            1
        );
        assert!(app.world().get::<crate::pickup::Picks>(hero).is_none());
        assert!(!app.world().get::<Body>(hero).unwrap().ordered());
        // With nothing under the cursor, left-clicking drops the held item onto the ground.
        app.world_mut()
            .resource_mut::<crate::under_cursor::UnderCursor>()
            .0 = None;
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(app.world().resource::<Pack>().held.is_none());
        assert_eq!(
            app.world_mut()
                .query::<&crate::drops::Lying>()
                .iter(app.world())
                .count(),
            2
        );
    }

    #[test]
    fn modals_block_backpack_click() {
        let mut pack = Pack::default();
        assert!(pack.put(
            opensacred_rules::drops::Dropped {
                kind: opensacred_rules::drops::Kind::Other,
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
            (0, 0),
            (1, 1),
        ));
        let mut buttons = ButtonInput::<MouseButton>::default();
        buttons.press(MouseButton::Left);
        let mut app = App::new();
        app.add_message::<sfx::Play>()
            .insert_resource(Shown(true))
            .insert_resource(crate::inventory::Page(0))
            .insert_resource(buttons)
            .insert_resource(ButtonInput::<KeyCode>::default())
            .insert_resource(crate::controls::Controls::default())
            .insert_resource(Pointer(Some(crate::backpack::GRID + Vec2::splat(16.0))))
            .insert_resource(UiScale(1.0))
            .insert_resource(pack)
            .insert_resource(crate::pause::Busy(true))
            .add_systems(Update, click);
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });
        app.update();
        let pack = app.world().resource::<Pack>();
        assert!(pack.held.is_none());
        assert!(pack.grid.at((0, 0)).is_some());
    }

    #[test]
    fn world_map_hides_held_item_view_and_restores_os_cursor() {
        let mut pack = Pack::default();
        let item = opensacred_rules::drops::Dropped {
            item: 1711,
            kind: opensacred_rules::drops::Kind::Weapon,
            level: 1,
            quality: 0,
            key: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        };
        assert!(pack.hold(item, (1, 1)));

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Layer>()
            .init_asset::<bevy::gltf::Gltf>()
            .init_asset::<bevy::world_serialization::WorldAsset>()
            .init_resource::<crate::hud::CursorHidden>()
            .insert_resource(pack)
            .insert_resource(Tables::of_items(&[(1711, 5, 0)]).with_looks(&[(1711, "sword.glb")]))
            .insert_resource(Pointer(Some(Vec2::new(200.0, 200.0))))
            .insert_resource(UiScale(1.0))
            .insert_resource(crate::world_map::Map::default())
            .add_systems(Update, (show, follow, cursor).chain());
        let window = app
            .world_mut()
            .spawn((
                PrimaryWindow,
                Window {
                    resolution: (1024, 768).into(),
                    ..default()
                },
                bevy::window::CursorOptions::default(),
            ))
            .id();

        // Frame 1 (map hidden): spawns ViewNode and Model, shows both, hides cursor via
        // `CursorHidden` while leaving `CursorOptions::visible` true, and clears Pack's change
        // flag for subsequent frames.
        app.update();
        assert_eq!(
            *app.world_mut()
                .query_filtered::<&Visibility, With<ViewNode>>()
                .single(app.world())
                .unwrap(),
            Visibility::Inherited
        );
        assert_eq!(
            *app.world_mut()
                .query_filtered::<&Visibility, With<Model>>()
                .single(app.world())
                .unwrap(),
            Visibility::Inherited
        );
        assert!(app.world().resource::<crate::hud::CursorHidden>().0);
        assert!(
            app.world()
                .get::<bevy::window::CursorOptions>(window)
                .unwrap()
                .visible
        );

        // Frame 2: opening the world map without mutating Pack hides both ViewNode and Model and
        // restores the cursor while keeping Pack::held intact.
        app.world_mut()
            .resource_mut::<crate::world_map::Map>()
            .shown = true;
        app.update();
        assert_eq!(
            *app.world_mut()
                .query_filtered::<&Visibility, With<ViewNode>>()
                .single(app.world())
                .unwrap(),
            Visibility::Hidden
        );
        assert_eq!(
            *app.world_mut()
                .query_filtered::<&Visibility, With<Model>>()
                .single(app.world())
                .unwrap(),
            Visibility::Hidden
        );
        assert!(!app.world().resource::<crate::hud::CursorHidden>().0);
        assert!(
            app.world()
                .get::<bevy::window::CursorOptions>(window)
                .unwrap()
                .visible
        );
        assert!(app.world().resource::<Pack>().held.is_some());

        // Frame 3: closing the world map restores ViewNode and Model visibility and hides the
        // cursor again without clearing `CursorOptions::visible`.
        app.world_mut()
            .resource_mut::<crate::world_map::Map>()
            .shown = false;
        app.update();
        assert_eq!(
            *app.world_mut()
                .query_filtered::<&Visibility, With<ViewNode>>()
                .single(app.world())
                .unwrap(),
            Visibility::Inherited
        );
        assert_eq!(
            *app.world_mut()
                .query_filtered::<&Visibility, With<Model>>()
                .single(app.world())
                .unwrap(),
            Visibility::Inherited
        );
        assert!(app.world().resource::<crate::hud::CursorHidden>().0);
        assert!(
            app.world()
                .get::<bevy::window::CursorOptions>(window)
                .unwrap()
                .visible
        );
    }

    #[test]
    fn leaving_in_game_while_holding_item_restores_os_cursor() {
        let mut pack = Pack::default();
        let item = opensacred_rules::drops::Dropped {
            item: 1711,
            kind: opensacred_rules::drops::Kind::Weapon,
            level: 1,
            quality: 0,
            key: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        };
        assert!(pack.hold(item, (1, 1)));

        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::input::InputPlugin,
            bevy::state::app::StatesPlugin,
            crate::frame::FramePlugin,
            crate::pause::PausePlugin,
            HeldPlugin,
        ))
        .init_state::<AppState>()
        .init_asset::<Image>()
        .init_asset::<Layer>()
        .init_asset::<bevy::gltf::Gltf>()
        .init_asset::<bevy::world_serialization::WorldAsset>()
        .add_message::<sfx::Play>()
        .insert_resource(pack)
        .insert_resource(Tables::of_items(&[(1711, 5, 0)]))
        .insert_resource(Dice(opensacred_rules::spawning::Rng::of(0, 0, 1)))
        .insert_resource(Shown(false))
        .insert_resource(crate::inventory::Page(0))
        .insert_resource(Pointer(Some(Vec2::new(200.0, 200.0))))
        .insert_resource(UiScale(1.0))
        .insert_resource(crate::town_stash::Opened::default())
        .insert_resource(Heights::default())
        .insert_resource(Buildings::default())
        .insert_resource(crate::pause::Halt::for_test_held());
        app.world_mut()
            .spawn((Camera::default(), GlobalTransform::default()));
        let window = app
            .world_mut()
            .spawn((
                PrimaryWindow,
                Window {
                    resolution: (1024, 768).into(),
                    ..default()
                },
                bevy::window::CursorOptions {
                    visible: true,
                    ..default()
                },
            ))
            .id();

        app.update();
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::InGame);
        app.update();
        assert!(app.world().resource::<crate::hud::CursorHidden>().0);
        assert!(
            app.world()
                .get::<bevy::window::CursorOptions>(window)
                .unwrap()
                .visible
        );

        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Menu);
        app.update();
        assert!(!app.world().resource::<crate::hud::CursorHidden>().0);
        assert!(
            app.world()
                .get::<bevy::window::CursorOptions>(window)
                .unwrap()
                .visible
        );
    }
}
