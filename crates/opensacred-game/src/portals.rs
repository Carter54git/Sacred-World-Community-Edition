//! Quick-travel waypoint portals (docs/re/netscript.md, "Quick-travel portals (`Teleporter`,
//! `EE_USEPORTAL`)"; docs/re/menus.md, "Portal selection (modes 5 and 6)"; docs/re/cursor.md,
//! "The stargates"; docs/decisions/interface.md, "Action buttons fire on pointer release"): tracks
//! the hero's unlocked portal bitmask ([`Unlocked`], `cCreature +0x578`),
//! consumes NetScript `Teleporter` (130) triggers ([`Pending`]) to unlock bits, stop movement, and
//! open `DEFAULT_BUSYDLG` in mode 5 (Ancaria) or mode 6 (Underworld) ([`Menu`]), handles active
//! stargate clicks (docs/decisions/interface.md, "Clicking an active stargate walks to its portal
//! cell"), and performs `EE_USEPORTAL` fast travel ([`Travel`]) carrying followers and ridden
//! mounts without pausing, fading, or re-triggering the arrival cell.

use bevy::picking::events::{PointerClick, PointerOut, PointerOver};
use bevy::prelude::*;
use bevy::text::{FontSize, LineBreak, TextLayout};
use opensacred_rules::portals::{self, Mode};

use crate::attack::Aim;
use crate::bar;
use crate::busy_dialog::{self, word};
use crate::choice::{self, Atlases};
use crate::controls::{Action, KeysMut};
use crate::fixed_step::LoadTracked as _;
use crate::frame::{Control, HoldsControl, OnWorld, Playing, Step, Unpaused};
use crate::game::{AppState, FONT};
use crate::hero::{Arrival, Body};
use crate::hud::Pointer;
use crate::lines::Texts;
use crate::paths;
use crate::riding::{CarryMount, Seat};
use crate::saves_window::word_node;
use crate::stargates::Gate;
use crate::terrain::Heights;
use crate::ui_tree::UiName;
use crate::under_cursor::UnderCursor;

/// Backdrop and inner box tint (`0xAF000000`, `0x722500` kind 2).
const SHADE: Color = Color::linear_rgba(0.0, 0.0, 0.0, 175.0 / 255.0);
/// Inner dark panel rectangle in single-player mode (`(352, 132)`, `320 × 504`).
const PANEL: Rect = Rect::from_corners(Vec2::new(352.0, 132.0), Vec2::new(672.0, 636.0));
/// Framed content box surrounded by the style-1 `UI_STATIC_FRAME` (`(384, 164)`, `256 × 440`).
const FRAMED: Rect = Rect::from_corners(Vec2::new(384.0, 164.0), Vec2::new(640.0, 604.0));
/// Title box (`UI_PORTAL_TITLE`, `(384, 144)`, `256 × 25`, font 3 `tmHeight = 25`).
const TITLE_RECT: Rect = Rect::from_corners(Vec2::new(384.0, 144.0), Vec2::new(640.0, 169.0));
/// Horizontal `UI_STATIC_TEXTBAR` rule (`(364, 174)`, `296 × 17`).
const RULE_AT: Vec2 = Vec2::new(364.0, 174.0);
const RULE_WIDTH: f32 = 296.0;
/// First portal row top (`y = 189`), row height (`25`, font 3 `tmHeight`), and vertical pitch
/// (`29`, `H + 4`) (`0x721B10`, `0x721380`).
const ROW_TOP: f32 = 189.0;
const ROW_HEIGHT: f32 = 25.0;
const ROW_STEP: f32 = 29.0;
/// Font 3 size (`AntiquaSSK 16`, 24 px em matching `overview` and `choice`).
const ROW_FONT: f32 = 24.0;
/// Cancel button rectangle in single-player mode (`y = FRAMED.max.y - 24`, centred on `FRAMED`,
/// size `2 × w(281) × h(281)`, `0x7208F0`).
fn cancel_rect(ui: &bar::UiImages) -> Rect {
    let size = busy_dialog::button_size(ui, 2.0);
    let min = Vec2::new(FRAMED.center().x - size.x / 2.0, FRAMED.max.y - 24.0);
    Rect::from_corners(min, min + size)
}
/// Cancel button text size and vertical raise (`0x722500`, matching `busy_dialog`).
const BUTTON_FONT: f32 = 20.0;
const BUTTON_RISE: f32 = 4.0;
/// Portal list text colours (`0x721B10`): locked grey (`0xFF3F3F3F`), unlocked white
/// (`0xFFFFFFFF`), and title / hovered unlocked pale yellow (`0xFFFFFF80`).
const LOCKED: Color = Color::linear_rgb(63.0 / 255.0, 63.0 / 255.0, 63.0 / 255.0);
const HOVER: Color = Color::linear_rgb(1.0, 1.0, 128.0 / 255.0);
/// Text keys with fallbacks when texts are absent.
const TITLE_TEXT: (&str, &str) = ("UI_PORTAL_TITLE", "Portals");
const CANCEL_TEXT: (&str, &str) = ("UI_NET_CANCEL", "Cancel");

/// The hero's unlocked quick-travel portal bitmask (`cCreature +0x578`, `0x55D0C0`), persisted in
/// both saves and hero exports (`saves::Character::portals`).
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unlocked(pub u32);

/// One `Teleporter` (record 130, `0x4AE040`) execution queued by `scripts`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Triggered {
    /// Bitmask ORed into [`Unlocked`] from every `0x0B` operand in the record.
    pub bits: u32,
    /// Dialog mode opened by the last `0x0B` operand, or `None` when negative or absent.
    pub mode: Option<Mode>,
}

/// `Teleporter` triggers queued by `scripts` for [`open`] to apply to the hero.
#[derive(Resource, Default, Debug)]
pub struct Pending(pub Vec<Triggered>);

/// Currently open portal selection dialog (`DEFAULT_BUSYDLG` mode 5 or 6), if any.
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Menu(pub Option<Mode>);

/// Request to travel to portal `id` (`EE_USEPORTAL`, `cEngine_receiveEvent` `0x618090` event
/// `0x16`).
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Travel(pub u8);

/// Root marker of the spawned portal selection dialog.
#[derive(Component)]
struct Root;

/// Marker on an unlocked portal row storing its portal id.
#[derive(Component, Clone, Copy)]
struct Row(u8);

/// Marker on the dialog's Cancel button.
#[derive(Component)]
struct CancelButton;

/// Clears per-game portal state at the start of a new game before `saves::put_character` runs.
fn reset(mut unlocked: ResMut<Unlocked>, mut pending: ResMut<Pending>, mut menu: ResMut<Menu>) {
    unlocked.0 = 0;
    pending.0.clear();
    menu.0 = None;
}

/// Clears open portal UI state on leaving `AppState::InGame`.
fn leave(mut pending: ResMut<Pending>, mut menu: ResMut<Menu>) {
    pending.0.clear();
    menu.0 = None;
}

/// Drains [`Pending`] `Teleporter` triggers (`0x4AE040`): unlocks bits in [`Unlocked`], stops
/// hero movement (`0x54E6D0(1, 0)`), and opens `DEFAULT_BUSYDLG` in mode 5 or 6.
fn open(
    mut unlocked: ResMut<Unlocked>,
    mut pending: ResMut<Pending>,
    mut menu: ResMut<Menu>,
    mut heroes: Query<&mut Body>,
) {
    if pending.0.is_empty() {
        return;
    }
    for trigger in pending.0.drain(..) {
        unlocked.0 |= trigger.bits;
        for mut body in &mut heroes {
            body.halt();
        }
        if let Some(mode) = trigger.mode {
            menu.0 = Some(mode);
        }
    }
}

/// Handles a left click on an active stargate (`FX_STARGATE` `802` or `FX_STARGATE_UW` `1180`;
/// docs/decisions/interface.md, "Clicking an active stargate walks to its portal cell"): walks the
/// hero onto the stargate's `Wegpunkte_*` trigger cell on floor 0, or opens the portal menu
/// directly when already standing on that cell.
fn click_gate(
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, under, aim): (Res<Pointer>, Res<UnderCursor>, Res<Aim>),
    gates: Query<(&Gate, &GlobalTransform)>,
    mut heroes: Query<(&Transform, &mut Body), Without<crate::hero::Deaf>>,
    heights: Option<Res<Heights>>,
    mut pending: ResMut<Pending>,
) {
    if !buttons.just_pressed(MouseButton::Left) || pointer.0.is_none() || aim.0 {
        return;
    }
    let Some((gate, at)) = under.0.and_then(|entity| gates.get(entity).ok()) else {
        return;
    };
    let gate_cell = paths::cell_of(at.translation().x, at.translation().z);
    let portal = portals::at_trigger(gate_cell);
    let target_cell = portal.map_or(gate_cell, |p| p.trigger);
    let centre = paths::centre(target_cell);
    let y = heights
        .as_deref()
        .and_then(|heights| heights.standing(centre.x, centre.y, None))
        .unwrap_or(at.translation().y);
    let target = Vec3::new(centre.x, y, centre.y);
    for (transform, mut body) in &mut heroes {
        let hero_cell = paths::cell_of(transform.translation.x, transform.translation.z);
        if body.level().is_none() && hero_cell == target_cell {
            body.halt();
            let bits = portal.map_or(0, |p| portals::unlock_bit(i32::from(p.id)));
            let mode = Some(if gate.is_underworld() {
                Mode::Underworld
            } else {
                Mode::Ancaria
            });
            pending.0.push(Triggered { bits, mode });
        } else {
            body.send_onto(target, None);
        }
    }
}

/// Closes the portal selection dialog on Escape (`cUI_BusyDlg::0x721320`, `0x7208F0(4, 0, 0)`)
/// without pausing or opening the Esc menu; Enter is ignored (`0x724B50`).
fn escape_key(
    mut keys: KeysMut,
    console: Option<Res<crate::console::Console>>,
    mut menu: ResMut<Menu>,
) {
    if menu.0.is_none() || console.is_some_and(|console| console.is_open()) {
        return;
    }
    if keys.take(Action::Back) {
        menu.0 = None;
    }
}

/// Spawns or rebuilds the `DEFAULT_BUSYDLG` portal selection UI (`0x722500` kind 2, `0x721B10`)
/// while [`Menu`] holds a mode, and despawns it when closed.
fn show(
    mut commands: Commands,
    menu: Res<Menu>,
    unlocked: Res<Unlocked>,
    (ui, assets, texts): (Res<bar::UiImages>, Res<AssetServer>, Option<Res<Texts>>),
    roots: Query<Entity, With<Root>>,
) {
    let changed = menu.is_changed() || unlocked.is_changed();
    let has_root = !roots.is_empty();
    if !changed && (menu.0.is_some() == has_root) {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    let Some(mode) = menu.0 else {
        return;
    };
    let atlases = Atlases::load(&ui, &assets);
    let font: Handle<Font> = assets.load_tracked(FONT);
    let texts = texts.as_deref();
    let lettering = |size: f32| TextFont {
        font: font.clone().into(),
        font_size: FontSize::Px(size),
        ..default()
    };
    let mask = unlocked.0;
    commands
        .spawn((
            Root,
            UiName::new("DEFAULT_BUSYDLG"),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(SHADE),
            GlobalZIndex(21),
            Pickable::default(),
            DespawnOnExit(AppState::InGame),
        ))
        .with_children(|dark| {
            dark.spawn((busy_dialog::screen(), Pickable::IGNORE))
                .with_children(|picture| {
                    picture.spawn((
                        choice::place(PANEL),
                        BackgroundColor(SHADE),
                        Pickable::IGNORE,
                    ));
                    choice::frame_about(picture, &atlases, FRAMED);
                    choice::rule(picture, &atlases, RULE_AT, RULE_WIDTH);
                    picture.spawn((
                        Node {
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..choice::place(TITLE_RECT)
                        },
                        Pickable::IGNORE,
                        children![(
                            Text::new(word(texts, TITLE_TEXT)),
                            lettering(ROW_FONT),
                            TextLayout::new(Justify::Center, LineBreak::NoWrap),
                            TextColor(HOVER),
                            Pickable::IGNORE,
                        )],
                    ));
                    for (index, portal) in portals::rows(mode).iter().enumerate() {
                        let row = f32::from(u8::try_from(index).unwrap_or(u8::MAX));
                        let top = ROW_TOP + ROW_STEP * row;
                        let rect = Rect::from_corners(
                            Vec2::new(FRAMED.min.x, top),
                            Vec2::new(FRAMED.max.x, top + ROW_HEIGHT),
                        );
                        let is_unlocked = portals::unlocked(mask, portal.id);
                        let colour = if is_unlocked { Color::WHITE } else { LOCKED };
                        let label = word(texts, (portal.key, portal.key));
                        let mut row_node = picture.spawn((
                            UiName::new(portal.key),
                            Node {
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..choice::place(rect)
                            },
                            if is_unlocked {
                                Pickable::default()
                            } else {
                                Pickable::IGNORE
                            },
                            children![(
                                Text::new(label),
                                lettering(ROW_FONT),
                                TextLayout::new(Justify::Center, LineBreak::NoWrap),
                                TextColor(colour),
                                Pickable::IGNORE,
                            )],
                        ));
                        if is_unlocked {
                            row_node
                                .insert(Row(portal.id))
                                .observe(hover_in)
                                .observe(hover_out)
                                .observe(click_row);
                        }
                    }
                    let cancel = cancel_rect(&ui);
                    choice::button_pieces(picture, &atlases, cancel);
                    picture
                        .spawn((
                            CancelButton,
                            UiName::new("UI_NET_CANCEL"),
                            word_node(cancel, BUTTON_RISE),
                            Pickable::default(),
                            children![(
                                Text::new(word(texts, CANCEL_TEXT)),
                                lettering(BUTTON_FONT),
                                TextColor(Color::WHITE),
                                Pickable::IGNORE,
                            )],
                        ))
                        .observe(hover_in)
                        .observe(hover_out)
                        .observe(
                            |click: On<PointerClick>,
                             mut menu: ResMut<Menu>,
                             mut sounds: MessageWriter<crate::sfx::Play>| {
                                if click.button == PointerButton::Primary {
                                    crate::inventory::play(&mut sounds, crate::inventory::CLICK);
                                    menu.0 = None;
                                }
                            },
                        );
                });
        });
}

/// Clicks an unlocked portal row (`0x720A80(4, portal_id)`): hides the dialog silently and emits
/// [`Travel`] for that portal.
fn click_row(
    click: On<PointerClick>,
    rows: Query<&Row>,
    mut menu: ResMut<Menu>,
    mut travel: MessageWriter<Travel>,
) {
    if click.button == PointerButton::Primary
        && let Ok(&Row(id)) = rows.get(click.entity)
    {
        menu.0 = None;
        travel.write(Travel(id));
    }
}

/// Lights a hovered unlocked portal row or Cancel button (`0xFFFFFF80`).
fn hover_in(over: On<PointerOver>, children: Query<&Children>, mut colours: Query<&mut TextColor>) {
    paint_label(over.entity, HOVER, &children, &mut colours);
}

/// Restores a portal row or Cancel button label to white on pointer leave.
fn hover_out(out: On<PointerOut>, children: Query<&Children>, mut colours: Query<&mut TextColor>) {
    paint_label(out.entity, Color::WHITE, &children, &mut colours);
}

/// Paints each [`TextColor`] child of `entity` with `colour`.
fn paint_label(
    entity: Entity,
    colour: Color,
    children: &Query<&Children>,
    colours: &mut Query<&mut TextColor>,
) {
    let Ok(children) = children.get(entity) else {
        return;
    };
    for child in children.iter() {
        if let Ok(mut text) = colours.get_mut(child) {
            text.0 = colour;
        }
    }
}

/// Carries out `EE_USEPORTAL` (`0x618090` event `0x16`): teleports the hero synchronously to the
/// portal's ground cell (floor 0, heading unchanged, no fade, no sound), keeps a ridden mount
/// seated via [`CarryMount`] (`0x54DBAC`–`0x54DC34`), and suppresses re-triggering the arrival
/// cell via `scripts::ScriptState::set_at` (`+0x14` bit `0x40000000`).
fn travel(
    mut commands: Commands,
    mut requests: MessageReader<Travel>,
    mut heroes: Query<(Entity, &mut Transform, &mut Body, Has<Seat>)>,
    mut live: Option<ResMut<crate::scripts::ScriptState>>,
) {
    let Some((id, cell)) = requests
        .read()
        .filter_map(|&Travel(id)| portals::destination(id).map(|cell| (id, cell)))
        .last()
    else {
        return;
    };
    let centre = paths::centre(cell);
    let target = Vec3::new(centre.x, 0.0, centre.y);
    for (entity, mut transform, mut body, riding) in &mut heroes {
        body.put(&mut transform, target, Arrival::On(Some(0)));
        if riding {
            commands.entity(entity).insert(CarryMount);
        }
    }
    if let Some(live) = live.as_deref_mut() {
        live.set_at(cell);
    }
    info!("portals: EE_USEPORTAL id={id} to {},{}", cell.0, cell.1);
}

/// Quick-travel waypoint portals, destination menu, stargate clicking, and travel.
pub struct PortalsPlugin;

impl Plugin for PortalsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Unlocked>()
            .init_resource::<Pending>()
            .init_resource::<Menu>()
            .add_message::<Travel>()
            .hold_control(|menu: Res<Menu>| menu.0.is_none())
            .add_systems(OnEnter(AppState::InGame), reset)
            .add_systems(OnExit(AppState::InGame), leave)
            .add_systems(
                Update,
                (
                    travel
                        .in_set(Unpaused)
                        .in_set(Step::HeroMove)
                        .before(crate::hero::run),
                    click_gate
                        .in_set(Control)
                        .in_set(OnWorld)
                        .after(crate::attack::aim)
                        .after(crate::hero::steer)
                        .in_set(Unpaused)
                        .in_set(Step::HeroMove),
                ),
            )
            .add_systems(
                Update,
                (
                    open.in_set(Unpaused).after(Step::HeroMove),
                    escape_key,
                    show.after(open).after(escape_key),
                )
                    .in_set(Playing),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            AssetPlugin::default(),
        ))
        .init_asset::<Font>()
        .init_asset::<Image>()
        .insert_state(AppState::InGame)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<crate::controls::Controls>()
        .init_resource::<bar::UiImages>()
        .init_resource::<Pointer>()
        .init_resource::<UnderCursor>()
        .init_resource::<Aim>()
        .init_resource::<UiScale>()
        .add_message::<crate::sfx::Play>()
        .add_plugins(crate::frame::FramePlugin)
        .add_plugins(PortalsPlugin);
        // Run `OnEnter(AppState::InGame)` (`reset`) before test setup mutates resources.
        app.update();
        app
    }

    #[test]
    fn teleporter_trigger_unlocks_bits_stops_hero_and_opens_mode() {
        let mut app = test_app();
        let hero = app
            .world_mut()
            .spawn((Transform::default(), Body::standing()))
            .id();
        app.world_mut()
            .get_mut::<Body>(hero)
            .unwrap()
            .send_onto(Vec3::new(500.0, 0.0, 500.0), None);
        assert!(app.world().get::<Body>(hero).unwrap().ordered());
        app.world_mut().resource_mut::<Pending>().0.push(Triggered {
            bits: portals::unlock_bit(0),
            mode: portals::mode_for(0),
        });
        app.update();
        assert_eq!(app.world().resource::<Unlocked>().0, 1 << 0);
        assert_eq!(app.world().resource::<Menu>().0, Some(Mode::Ancaria));
        assert!(!app.world().get::<Body>(hero).unwrap().ordered());

        // Negative `0x0B` still sets its bit mod 32 and does not open or change the menu.
        app.world_mut().resource_mut::<Menu>().0 = None;
        app.world_mut().resource_mut::<Pending>().0.push(Triggered {
            bits: portals::unlock_bit(-1),
            mode: portals::mode_for(-1),
        });
        app.update();
        assert_eq!(app.world().resource::<Unlocked>().0, (1 << 0) | (1 << 31));
        assert_eq!(app.world().resource::<Menu>().0, None);

        // Underworld index 14 opens Underworld mode 6.
        app.world_mut().resource_mut::<Pending>().0.push(Triggered {
            bits: portals::unlock_bit(14),
            mode: portals::mode_for(14),
        });
        app.update();
        assert_eq!(
            app.world().resource::<Unlocked>().0,
            (1 << 0) | (1 << 14) | (1 << 31)
        );
        assert_eq!(app.world().resource::<Menu>().0, Some(Mode::Underworld));
    }

    #[test]
    fn escape_closes_portal_menu_and_cancel_plays_click() {
        use bevy::picking::events::Pointer as PickingPointer;
        use bevy::picking::pointer::{Location, PointerId};

        let mut app = test_app();
        app.world_mut().resource_mut::<Unlocked>().0 = 1 << 0;
        app.world_mut().resource_mut::<Menu>().0 = Some(Mode::Ancaria);
        app.update();

        // Escape closes the portal dialog.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        assert_eq!(app.world().resource::<Menu>().0, None);

        // Re-open and click Cancel: plays `UI_CLICK01` and closes dialog without travel.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::Escape);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        app.world_mut().resource_mut::<Menu>().0 = Some(Mode::Ancaria);
        app.update();

        let cancel = app
            .world_mut()
            .query_filtered::<Entity, With<CancelButton>>()
            .single(app.world())
            .expect("Cancel button spawned");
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
            entity: cancel,
            pointer,
            button: PointerButton::Primary,
            hit,
            duration: std::time::Duration::ZERO,
            count: 1,
        });
        app.update();
        assert_eq!(app.world().resource::<Menu>().0, None);
        let sounds: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<crate::sfx::Play>>()
            .drain()
            .collect();
        assert_eq!(sounds.len(), 1);
        assert_eq!(sounds[0].sound, crate::sfx::Of::Id(crate::inventory::CLICK));
    }

    #[test]
    fn clicking_unlocked_row_emits_silent_travel_and_teleports_mounted_hero() {
        use bevy::picking::events::Pointer as PickingPointer;
        use bevy::picking::pointer::{Location, PointerId};

        let mut app = test_app();
        let heading = Quat::from_rotation_y(1.23);
        let horse = app.world_mut().spawn(Transform::default()).id();
        let hero = app
            .world_mut()
            .spawn((
                Transform::from_rotation(heading),
                Body::standing(),
                Seat::Riding {
                    horse,
                    speeds: [200.0, 400.0],
                    offset: Vec3::ZERO,
                },
            ))
            .id();
        app.world_mut().resource_mut::<Unlocked>().0 = (1 << 0) | (1 << 12);
        app.world_mut().resource_mut::<Menu>().0 = Some(Mode::Ancaria);
        app.update();

        let row_12 = app
            .world_mut()
            .query::<(Entity, &Row)>()
            .iter(app.world())
            .find_map(|(entity, row)| (row.0 == 12).then_some(entity))
            .expect("unlocked Shaddar-Nur row spawned");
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
            entity: row_12,
            pointer,
            button: PointerButton::Primary,
            hit,
            duration: std::time::Duration::ZERO,
            count: 1,
        });
        app.update();

        assert_eq!(app.world().resource::<Menu>().0, None);
        let sounds: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<crate::sfx::Play>>()
            .drain()
            .collect();
        assert!(sounds.is_empty(), "portal row click is silent");

        let transform = *app.world().get::<Transform>(hero).unwrap();
        assert_eq!(
            paths::cell_of(transform.translation.x, transform.translation.z),
            (4625, 2489)
        );
        assert_eq!(transform.rotation, heading);
        assert!(app.world().get::<Body>(hero).unwrap().landing());
        assert!(app.world().get::<CarryMount>(hero).is_some());
    }

    #[test]
    fn clicking_active_stargate_walks_when_away_and_opens_when_standing_on_it() {
        let mut app = test_app();
        let trigger = portals::ANCARIA[0].trigger;
        let centre = paths::centre(trigger);
        let gate_pos = Vec3::new(centre.x, 0.0, centre.y);
        let gate = app
            .world_mut()
            .spawn((
                Gate::of(802).unwrap(),
                Transform::from_translation(gate_pos),
                GlobalTransform::from_translation(gate_pos),
            ))
            .id();
        let away = paths::centre((trigger.0 + 4, trigger.1));
        let hero = app
            .world_mut()
            .spawn((Transform::from_xyz(away.x, 0.0, away.y), Body::standing()))
            .id();
        app.world_mut().resource_mut::<Pointer>().0 = Some(Vec2::new(512.0, 384.0));
        app.world_mut().resource_mut::<UnderCursor>().0 = Some(gate);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();

        assert!(
            app.world().get::<Body>(hero).unwrap().ordered(),
            "hero walks to portal trigger cell"
        );
        assert_eq!(app.world().resource::<Menu>().0, None);

        // Standing directly on the trigger cell, clicking the gate opens the portal menu.
        app.world_mut()
            .get_mut::<Transform>(hero)
            .unwrap()
            .translation = gate_pos;
        let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        buttons.release(MouseButton::Left);
        buttons.clear();
        buttons.press(MouseButton::Left);
        app.update();
        assert_eq!(app.world().resource::<Unlocked>().0, 1 << 0);
        assert_eq!(app.world().resource::<Menu>().0, Some(Mode::Ancaria));
        assert!(!app.world().get::<Body>(hero).unwrap().ordered());
    }

    #[test]
    fn portal_cancel_excludes_side_caps_and_rows_span_384_to_640() {
        let mut app = test_app();
        app.insert_resource(bar::UiImages::for_test_entries(&[
            (280, [0, 0, 45, 37], [false; 2]),
            (281, [0, 0, 38, 37], [false; 2]),
            (282, [0, 0, 46, 37], [false; 2]),
        ]));
        app.world_mut().resource_mut::<Unlocked>().0 = 1 << 0;
        app.world_mut().resource_mut::<Menu>().0 = Some(Mode::Ancaria);
        app.update();

        let cancel_node = app
            .world_mut()
            .query_filtered::<&Node, With<CancelButton>>()
            .single(app.world())
            .expect("Cancel button spawned");
        let default_cancel = cancel_rect(&bar::UiImages::default());
        assert_eq!(default_cancel, Rect::new(474.0, 580.0, 550.0, 617.0));
        assert_eq!(cancel_node.left, Val::Px(default_cancel.min.x));
        assert_eq!(cancel_node.top, Val::Px(default_cancel.min.y));
        assert_eq!(cancel_node.height, Val::Px(default_cancel.height()));
        assert_eq!(cancel_node.width, Val::Px(76.0));
        let custom_ui = bar::UiImages::for_test_entries(&[(281, [0, 0, 50, 44], [false; 2])]);
        assert_eq!(
            cancel_rect(&custom_ui),
            Rect::new(462.0, 580.0, 562.0, 624.0)
        );

        assert_eq!(TITLE_RECT, Rect::new(384.0, 144.0, 640.0, 169.0));

        let unlocked_rows: Vec<&Node> = app
            .world_mut()
            .query_filtered::<&Node, With<Row>>()
            .iter(app.world())
            .collect();
        assert_eq!(unlocked_rows.len(), 1);
        assert_eq!(unlocked_rows[0].left, Val::Px(384.0));
        assert_eq!(unlocked_rows[0].width, Val::Px(256.0));
        assert_eq!(unlocked_rows[0].top, Val::Px(189.0));
        assert_eq!(unlocked_rows[0].height, Val::Px(25.0));

        let all_rows: Vec<(&str, &Node)> = app
            .world_mut()
            .query::<(&UiName, &Node)>()
            .iter(app.world())
            .filter(|(name, _)| portals::ANCARIA.iter().any(|p| p.key == name.name))
            .map(|(name, node)| (name.name, node))
            .collect();
        assert_eq!(all_rows.len(), portals::ANCARIA.len());
        for (index, portal) in portals::ANCARIA.iter().enumerate() {
            let (_, node) = all_rows
                .iter()
                .find(|(name, _)| *name == portal.key)
                .expect("portal row UiName spawned");
            let expected_top = 189.0 + 29.0 * f32::from(u8::try_from(index).unwrap());
            assert_eq!(node.left, Val::Px(384.0), "row {index}");
            assert_eq!(node.width, Val::Px(256.0), "row {index}");
            assert_eq!(node.top, Val::Px(expected_top), "row {index}");
            assert_eq!(node.height, Val::Px(25.0), "row {index}");
        }
    }
}
