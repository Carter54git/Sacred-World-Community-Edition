//! The interface's busy dialog (`DEFAULT_BUSYDLG`, `cUI_BusyDlg`; docs/re/menus.md, "The busy
//! dialog"; docs/decisions/interface.md, "Action buttons fire on pointer release"): the screen
//! darkened, its framed box, a line in white in its middle and its buttons
//! under it, laid out on the original's screen centred along the window's width as the bar is.
//! The menu over a game's Quit asks in it (`esc_menu`), as the saves' window and the choice of
//! the hero ask their questions (`saves_window`, `choice`), and since #1687 the key P pauses the
//! game under it (`0x618090`): the line `UI_BUSY_PAUSE` over an OK alone, the OK or P again going
//! on, Esc doing nothing (seen).

use bevy::picking::events::{PointerClick, PointerOut, PointerOver};
use bevy::prelude::*;

use crate::bar;
use crate::choice::{self, Atlases};
use crate::controls::{Action, Keys};
use crate::fixed_step::LoadTracked as _;
use crate::game::{AppState, FONT};
use crate::lines::Texts;
use crate::pause::{Busy, Play};
use crate::saves_window::word_node;

/// The dialog's dark box and its framed box, its line's row and the size of its line's letters.
const BOX: Rect = Rect::from_corners(Vec2::new(288.0, 288.0), Vec2::new(736.0, 480.0));
const FRAMED: Rect = Rect::from_corners(Vec2::new(320.0, 320.0), Vec2::new(704.0, 448.0));
const LINE_ROW: f32 = 367.0;
const LINE_SIZE: f32 = 19.0;
/// The size of the buttons' words and the rows their rectangle is raised by, the rise that the
/// dialog gives its `cUI_Button2`s (`0x722500`, at `0x7228C5`, `0x722B20` and `0x722C06`): set as
/// every text button's word (`saves_window::word_node`; docs/decisions/interface.md, "Texts placed
/// by Bevy's layout").
const WORDS: f32 = 20.0;
const RISE: f32 = 4.0;
/// The middle slice of the three-piece dialog button (`ui_images.ron` image 281, `38 × 37`,
/// `0x722500`) and its fallback size in headless tests without `ui_images.ron`.
pub(crate) const BUTTON_MIDDLE: u32 = 281;
const DEFAULT_BUTTON_MIDDLE: Vec2 = Vec2::new(38.0, 37.0);

/// The button middle sprite's dimensions from `ui` (image 281), falling back to the original
/// `38 × 37` when `ui` lacks it.
pub(crate) fn button_middle(ui: &bar::UiImages) -> Vec2 {
    let size = ui.size(BUTTON_MIDDLE);
    if size.x > 0.0 && size.y > 0.0 {
        size
    } else {
        DEFAULT_BUTTON_MIDDLE
    }
}

/// A three-piece dialog button's middle rectangle size: `multiplier` times image 281's width and
/// its height (`0x7208F0`, `0x718CA0`, `0x715DFA`).
pub(crate) fn button_size(ui: &bar::UiImages, multiplier: f32) -> Vec2 {
    let middle = button_middle(ui);
    Vec2::new(middle.x * multiplier, middle.y)
}

/// OK beside Cancel in mode 3 (`x + 64`, `y + h − 24`, width `2 × w(281)`, height `h(281)`;
/// `0x7208F0`; docs/re/menus.md, "The busy dialog (`DEFAULT_BUSYDLG`)").
pub(crate) fn ok_beside(ui: &bar::UiImages) -> Rect {
    let size = button_size(ui, 2.0);
    let min = Vec2::new(FRAMED.min.x + 64.0, FRAMED.max.y - 24.0);
    Rect::from_corners(min, min + size)
}

/// Cancel beside OK in mode 3 (`x + w − 64 − width`, `y + h − 24`, width `2 × w(281)`, height
/// `h(281)`; `0x7208F0`).
pub(crate) fn cancel(ui: &bar::UiImages) -> Rect {
    let size = button_size(ui, 2.0);
    let min = Vec2::new(FRAMED.max.x - 64.0 - size.x, FRAMED.max.y - 24.0);
    Rect::from_corners(min, min + size)
}

/// OK (or Cancel) alone centred along the dialog in modes 1, 2 and 7 (`0x7208F0`).
pub(crate) fn ok_alone(ui: &bar::UiImages) -> Rect {
    let size = button_size(ui, 2.0);
    let min = Vec2::new(FRAMED.center().x - size.x / 2.0, FRAMED.max.y - 24.0);
    Rect::from_corners(min, min + size)
}
/// The darkening of the screen behind the dialog (**estimate**, seen: the world dimmed by about
/// half).
const DARKENED: Color = Color::linear_rgba(0.0, 0.0, 0.0, 0.5);
/// The buttons' label colour under the pointer (`0xFFFFFF80`; `cUI_Button2`'s `+0xAC`, set by
/// `cUI_BusyDlg` at `0x7228CA`, `0x722B25` and `0x722C0B`, drawn at `0x72C241`;
/// docs/re/menus.md, "The busy dialog").
const HOVER: Color = Color::linear_rgb(1.0, 1.0, 128.0 / 255.0);
/// The pause's line (`UI_BUSY_PAUSE`) and the dialog's OK (`UI_NET_OK`) and Cancel
/// (`UI_NET_CANCEL`) keys (`cUI_BusyDlg::0x722500` at `0x722BEE`, `0x722B08`, `0x7228AD`), with
/// the words where the texts lack them.
const PAUSE: (&str, &str) = ("UI_BUSY_PAUSE", "Pause");
pub(crate) const OK: (&str, &str) = ("UI_NET_OK", "OK");
pub(crate) const CANCEL_TEXT: (&str, &str) = ("UI_NET_CANCEL", "Cancel");

/// The words of the text named `name`, else `word`.
pub(crate) fn word(texts: Option<&Texts>, (name, word): (&str, &str)) -> String {
    texts
        .and_then(|texts| texts.named(name))
        .unwrap_or(word)
        .to_owned()
}

/// A node of the original's screen, centred along the window's width as the bar is.
pub(crate) fn screen() -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Percent(50.0),
        top: Val::Px(0.0),
        margin: UiRect::left(Val::Px(-bar::SCREEN.x / 2.0)),
        width: Val::Px(bar::SCREEN.x),
        height: Val::Px(bar::SCREEN.y),
        ..default()
    }
}

/// Makes the dialog, `marker` on its root, of the line `line` and the buttons `buttons`, each
/// carrying its answer at its rectangle with its text and clicking as it is pressed ([`click`]),
/// while the game is paused: the buttons and their answers, to observe.
pub(crate) fn spawn<B: Component + Copy>(
    commands: &mut Commands,
    (ui, assets, texts): (&bar::UiImages, &AssetServer, Option<&Texts>),
    (marker, line): (impl Bundle, (&str, &str)),
    buttons: &[(B, Rect, (&str, &str))],
) -> Vec<(Entity, B)> {
    let atlases = Atlases::load(ui, assets);
    let font: Handle<Font> = assets.load_tracked(FONT);
    let lettering = |size: f32| TextFont {
        font: font.clone().into(),
        font_size: FontSize::Px(size),
        ..default()
    };
    let mut spawned = Vec::new();
    commands
        .spawn((
            marker,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(DARKENED),
            GlobalZIndex(21),
            Pickable::default(),
            DespawnOnExit(Play::Paused),
        ))
        .with_children(|dark| {
            dark.spawn((screen(), Pickable::IGNORE))
                .with_children(|picture| {
                    picture.spawn((
                        choice::place(BOX),
                        BackgroundColor(choice::SHADE),
                        Pickable::IGNORE,
                    ));
                    choice::frame_about(picture, &atlases, FRAMED);
                    picture.spawn((
                        Node {
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..choice::place(Rect::new(
                                FRAMED.min.x,
                                LINE_ROW - LINE_SIZE,
                                FRAMED.max.x,
                                LINE_ROW + LINE_SIZE,
                            ))
                        },
                        Pickable::IGNORE,
                        children![(
                            Text::new(word(texts, line)),
                            lettering(LINE_SIZE),
                            TextColor(Color::WHITE),
                            Pickable::IGNORE,
                        )],
                    ));
                    for &(answer, rect, text) in buttons {
                        choice::button_pieces(picture, &atlases, rect);
                        let button = picture
                            .spawn((
                                answer,
                                word_node(rect, RISE),
                                Pickable::default(),
                                children![(
                                    Text::new(word(texts, text)),
                                    lettering(WORDS),
                                    TextColor(Color::WHITE),
                                    Pickable::IGNORE,
                                )],
                            ))
                            .observe(click)
                            .observe(hover_in)
                            .observe(hover_out)
                            .id();
                        spawned.push((button, answer));
                    }
                });
        });
    spawned
}

/// A button's own click as the left button presses it: each of the dialog's buttons is a
/// `cUI_Button2`, whose sound (`+0x18`) its makers set to `UI_CLICK01` (`0x72A95C`, `0x72AA63`,
/// `0x731C90`) and whose input plays it (`0x72B560`; seen, the pause's OK and the quit's Cancel,
/// #1671).
fn click(click: On<PointerClick>, mut sounds: MessageWriter<crate::sfx::Play>) {
    if click.button == PointerButton::Primary {
        crate::inventory::play(&mut sounds, crate::inventory::CLICK);
    }
}

/// Lights a button's label under the pointer (`cUI_Button2::draw`, `0x72C241`).
fn hover_in(over: On<PointerOver>, children: Query<&Children>, mut colours: Query<&mut TextColor>) {
    paint_label(over.entity, HOVER, &children, &mut colours);
}

/// Restores a button's label when the pointer leaves it (`cUI_Button2::draw`, `0x72C24D`).
fn hover_out(out: On<PointerOut>, children: Query<&Children>, mut colours: Query<&mut TextColor>) {
    paint_label(out.entity, Color::WHITE, &children, &mut colours);
}

/// Paints each [`TextColor`] child of `button` with `colour`.
fn paint_label(
    button: Entity,
    colour: Color,
    children: &Query<&Children>,
    colours: &mut Query<&mut TextColor>,
) {
    let Ok(children) = children.get(button) else {
        return;
    };
    for child in children.iter() {
        if let Ok(mut text) = colours.get_mut(child) {
            text.0 = colour;
        }
    }
}

/// The pause's window, and its OK.
#[derive(Component)]
struct PauseWindow;
#[derive(Component, Clone, Copy)]
struct GoOn;

/// P pauses a running game under the pause's window, and again goes on from it (`0x618090`,
/// `0x721380`); it leaves the menu over a game alone.
fn pause_key(
    keys: Keys,
    play: Res<State<Play>>,
    mut next: ResMut<NextState<Play>>,
    mut busy: ResMut<Busy>,
) {
    if !keys.just_pressed(Action::Pause) {
        return;
    }
    match play.get() {
        Play::Running => {
            busy.0 = true;
            next.set(Play::Paused);
        }
        Play::Paused if busy.0 => next.set(Play::Running),
        Play::Paused => {}
    }
}

/// Shows the pause's window as P pauses the game (the event `0x39` to `DEFAULT_BUSYDLG` of the
/// mode 1, its OK's reaction 2 going on, `0x720A80`).
fn show(
    mut commands: Commands,
    busy: Res<Busy>,
    (ui, assets, texts): (Res<bar::UiImages>, Res<AssetServer>, Option<Res<Texts>>),
) {
    if !busy.0 {
        return;
    }
    let buttons = spawn(
        &mut commands,
        (&ui, &assets, texts.as_deref()),
        (PauseWindow, PAUSE),
        &[(GoOn, ok_alone(&ui), OK)],
    );
    for (button, _) in buttons {
        commands.entity(button).observe(
            |click: On<PointerClick>, mut next: ResMut<NextState<Play>>| {
                if click.button == PointerButton::Primary {
                    next.set(Play::Running);
                }
            },
        );
    }
}

/// The busy dialog's pause.
pub struct BusyDialogPlugin;

impl Plugin for BusyDialogPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Play::Paused), show).add_systems(
            Update,
            pause_key
                .before(crate::pause::toggle)
                .run_if(in_state(AppState::InGame))
                .in_set(crate::frame::Menus),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn p_pauses_under_the_pause_window_esc_leaves_it_and_p_goes_on() {
        use crate::frame::HoldsControl;
        /// A window under the pointer, and what takes the keyboard.
        #[derive(Resource, Default)]
        struct Holds {
            window: bool,
            console: bool,
        }
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            AssetPlugin::default(),
        ))
        .init_asset::<Font>()
        .init_asset::<Image>()
        .insert_state(AppState::InGame)
        .add_plugins((
            crate::pause::PausePlugin,
            crate::esc_menu::EscMenuPlugin,
            BusyDialogPlugin,
        ))
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<choice::Images>()
        .init_resource::<bar::UiImages>()
        .init_resource::<crate::hud::Pointer>()
        .init_resource::<UiScale>()
        .add_message::<crate::sfx::Play>();
        crate::frame::held_back(&mut app);
        app.init_resource::<Holds>()
            .hold_clicks(|holds: Res<Holds>| !holds.window)
            .hold_control(|holds: Res<Holds>| !holds.console);
        app.update();
        let play = |app: &App| *app.world().resource::<State<Play>>().get();
        let windows = |app: &mut App| {
            app.world_mut()
                .query_filtered::<(), With<PauseWindow>>()
                .iter(app.world())
                .count()
        };
        let menus = |app: &mut App| {
            app.world_mut()
                .query::<&crate::esc_menu::Entry>()
                .iter(app.world())
                .count()
        };
        press(&mut app, KeyCode::KeyP);
        assert_eq!(play(&app), Play::Paused);
        assert_eq!((windows(&mut app), menus(&mut app)), (1, 0));
        // Esc neither goes on nor opens the menu.
        press(&mut app, KeyCode::Escape);
        assert_eq!(play(&app), Play::Paused);
        assert_eq!((windows(&mut app), menus(&mut app)), (1, 0));
        press(&mut app, KeyCode::KeyP);
        assert_eq!(play(&app), Play::Running);
        assert_eq!(windows(&mut app), 0);
        // Under the menu over a game P does nothing, and Esc pauses with the menu alone.
        press(&mut app, KeyCode::Escape);
        press(&mut app, KeyCode::KeyP);
        assert_eq!(play(&app), Play::Paused);
        assert_eq!((windows(&mut app), menus(&mut app)), (0, 5));
        press(&mut app, KeyCode::Escape);
        assert_eq!(play(&app), Play::Running);
        // The pointer over the bar or a window, or a dialogue's window, holds back the clicks on
        // the world alone (#2877): P and Esc pause as before.
        app.world_mut().resource_mut::<Holds>().window = true;
        press(&mut app, KeyCode::KeyP);
        assert_eq!(play(&app), Play::Paused);
        assert_eq!((windows(&mut app), menus(&mut app)), (1, 0));
        press(&mut app, KeyCode::KeyP);
        assert_eq!(play(&app), Play::Running);
        press(&mut app, KeyCode::Escape);
        assert_eq!(play(&app), Play::Paused);
        assert_eq!((windows(&mut app), menus(&mut app)), (0, 5));
        press(&mut app, KeyCode::Escape);
        assert_eq!(play(&app), Play::Running);
        // What takes the keyboard holds both keys back.
        app.world_mut().resource_mut::<Holds>().console = true;
        press(&mut app, KeyCode::KeyP);
        assert_eq!(play(&app), Play::Running);
        press(&mut app, KeyCode::Escape);
        assert_eq!(play(&app), Play::Running);
    }

    #[test]
    fn busy_dialog_buttons_highlight_under_the_pointer_and_restore_on_leave() {
        // docs/re/menus.md, "The busy dialog" (`0x722500`, `0x72C241`, #5904): `cUI_Button2`
        // labels highlight to `0xFFFFFF80` under the pointer and return to white when it leaves.
        use bevy::picking::events::Pointer;
        use bevy::picking::pointer::PointerId;
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            AssetPlugin::default(),
        ))
        .init_asset::<Font>()
        .init_asset::<Image>()
        .insert_state(AppState::InGame)
        .add_plugins((crate::pause::PausePlugin, BusyDialogPlugin))
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<choice::Images>()
        .init_resource::<bar::UiImages>()
        .add_message::<crate::sfx::Play>();
        app.update();
        app.world_mut().resource_mut::<Busy>().0 = true;
        app.world_mut()
            .resource_mut::<NextState<Play>>()
            .set(Play::Paused);
        app.update();
        let button = app
            .world_mut()
            .query_filtered::<Entity, With<GoOn>>()
            .single(app.world())
            .expect("pause dialog spawns its OK button");
        let label = app
            .world()
            .get::<Children>(button)
            .and_then(|children| children.first().copied())
            .expect("button has a label child");
        assert_eq!(app.world().get::<TextColor>(label).unwrap().0, Color::WHITE);
        let location = bevy::picking::pointer::Location {
            target: bevy::camera::NormalizedRenderTarget::None {
                width: 1024,
                height: 768,
            },
            position: Vec2::ZERO,
        };
        let pointer = Pointer::new(PointerId::Mouse, location);
        let hit = bevy::picking::backend::HitData::new(Entity::PLACEHOLDER, 0.0, None, None);
        app.world_mut().trigger(PointerOver {
            entity: button,
            pointer: pointer.clone(),
            hit: hit.clone(),
        });
        assert_eq!(app.world().get::<TextColor>(label).unwrap().0, HOVER);
        app.world_mut().trigger(PointerOut {
            entity: button,
            pointer,
            hit,
        });
        assert_eq!(app.world().get::<TextColor>(label).unwrap().0, Color::WHITE);
    }

    #[test]
    fn busy_dialog_button_rects_follow_ui_images_and_keep_76x37_defaults() {
        let empty = bar::UiImages::default();
        assert_eq!(ok_beside(&empty).min, Vec2::new(384.0, 424.0));
        assert_eq!(ok_beside(&empty).max, Vec2::new(460.0, 461.0));
        assert_eq!(cancel(&empty).min, Vec2::new(564.0, 424.0));
        assert_eq!(cancel(&empty).max, Vec2::new(640.0, 461.0));
        assert_eq!(ok_alone(&empty).min, Vec2::new(474.0, 424.0));
        assert_eq!(ok_alone(&empty).max, Vec2::new(550.0, 461.0));

        let custom = bar::UiImages::for_test_entries(&[(281, [0, 0, 50, 44], [false; 2])]);
        assert_eq!(ok_beside(&custom), Rect::new(384.0, 424.0, 484.0, 468.0));
        assert_eq!(cancel(&custom), Rect::new(540.0, 424.0, 640.0, 468.0));
        assert_eq!(ok_alone(&custom), Rect::new(462.0, 424.0, 562.0, 468.0));

        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            AssetPlugin::default(),
        ))
        .init_asset::<Font>()
        .init_asset::<Image>()
        .insert_state(AppState::InGame)
        .add_plugins((crate::pause::PausePlugin, BusyDialogPlugin))
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<choice::Images>()
        .insert_resource(bar::UiImages::for_test_entries(&[
            (280, [0, 0, 45, 37], [false; 2]),
            (281, [0, 0, 38, 37], [false; 2]),
            (282, [0, 0, 46, 37], [false; 2]),
        ]))
        .add_message::<crate::sfx::Play>();
        app.update();
        app.world_mut().resource_mut::<Busy>().0 = true;
        app.world_mut()
            .resource_mut::<NextState<Play>>()
            .set(Play::Paused);
        app.update();
        let node = app
            .world_mut()
            .query_filtered::<&Node, With<GoOn>>()
            .single(app.world())
            .expect("pause dialog spawns OK button");
        let expected = ok_alone(&empty);
        assert_eq!(node.left, Val::Px(expected.min.x));
        assert_eq!(node.top, Val::Px(expected.min.y));
        assert_eq!(node.width, Val::Px(76.0));
        assert_eq!(node.height, Val::Px(37.0));
        assert_eq!(OK.0, "UI_NET_OK");
        assert_eq!(CANCEL_TEXT.0, "UI_NET_CANCEL");

        let hash = opensacred_data::text::sacred_hash;
        let ftl = format!(
            "id-{} = ConfirmOk\nid-{} = AbortCancel\nid-{} = WrongOk\nid-{} = WrongCancel\n",
            hash(b"UI_NET_OK"),
            hash(b"UI_NET_CANCEL"),
            hash(b"1024"),
            hash(b"1025"),
        );
        let texts = Texts::of(&ftl);
        assert_eq!(word(Some(&texts), OK), "ConfirmOk");
        assert_eq!(word(Some(&texts), CANCEL_TEXT), "AbortCancel");
    }
}
