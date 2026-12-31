//! The purchase window (#1619; docs/re/trade.md, "The purchase window"): `UI_WND_PURCHASE`
//! (`cUI_Purchase`, `0x6DCDD0`), which asks the hero to buy or to sell an item at a merchant's,
//! or tells it that it cannot pay or carry one (`0x6DCED0`): a dark panel with the tooltip's
//! border, at the screen's `(320 − w/2, 114)`, as wide as its text and 32 and 92 high; its text on
//! two lines, the question and the price (`%s: %d %s` of the texts 1055 and 1004), and its buttons, Yes
//! and No (1034, 1035) at a quarter and three quarters of its width, or OK (1028) alone in the
//! middle for what it tells. While it shows it takes the interface's input to itself (`0x6DD450`):
//! the world's clicks are held back, and the windows' clicks wait for its answer, which goes to the
//! window that asked (`0x6DD4A0`, `0x6DD700`).
//!
//! The buttons are their words alone, white, yellow (`0xFFFFFF00`) under the pointer, and play no
//! click of their own (seen, #2940).

use bevy::prelude::*;

use crate::bar::{self, UiImages};
use crate::fixed_step::LoadTracked as _;
use crate::frame::HoldsControl;
use crate::game::{AppState, FONT};
use crate::hud::Pointer;
use crate::lines::Texts;
use crate::tooltip::{PANEL, WHITE, argb};

/// A button's words under the pointer (seen, #2940).
const LIT: u32 = 0xFFFF_FF00;

/// The window's centre along the screen, its top, its height, and the room about its text
/// (`0x6DCED0`).
const CENTRE: f32 = 320.0;
const TOP: f32 = 114.0;
const HEIGHT: f32 = 92.0;
const ROOM: f32 = 32.0;
/// The text's top within the window, its lines' height and the buttons' line (**seen**: the
/// lines at 12 and 32 below the top, 16 in, the buttons at 61).
const TEXT_TOP: f32 = 12.0;
const LINE: f32 = 20.0;
const BUTTONS_AT: f32 = 58.0;
const BUTTON: Vec2 = Vec2::new(60.0, 24.0);
const FONT_SIZE: f32 = 20.0;
/// The texts: the price's word and the gold's, and the buttons'.
const PRICE: &str = "1055";
const GOLD: &str = "1004";
const YES: &str = "1034";
const NO: &str = "1035";
const OK: &str = "1028";

/// What the window asks or tells (its kind, `+0x154`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Whether to buy an item, at its price (1, the text 1000).
    Buy,
    /// That the hero's gold is short of its price (2, the text 1002).
    Poor,
    /// Whether to sell an item, at its price (3, the text 1001).
    Sell,
    /// That the item fits nowhere in the backpack (4, the text 1190).
    Full,
}

impl Ask {
    /// Its first line's text.
    fn text(self) -> &'static str {
        match self {
            Self::Buy => "1000",
            Self::Poor => "1002",
            Self::Sell => "1001",
            Self::Full => "1190",
        }
    }

    /// Whether it asks, with Yes and No, rather than tells, with OK.
    fn asks(self) -> bool {
        matches!(self, Self::Buy | Self::Sell)
    }
}

/// The window that shows: what it asks or tells, and the price.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asking {
    pub ask: Ask,
    pub price: i64,
}

/// The window's answer to the window that asked: what it asked, and whether Yes (OK's is No).
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answered {
    pub ask: Ask,
    pub yes: bool,
}

/// The window's container.
#[derive(Component)]
struct Root;

/// A button of the window, and whether it answers Yes.
#[derive(Component)]
struct Button(bool);

/// Covering modals and pause states drawn above `UI_WND_PURCHASE` (`0x757840`,
/// `0x75893C`–`0x758A9D`; docs/re/window.md, "A press's way through the windows").
#[derive(bevy::ecs::system::SystemParam)]
struct HigherModals<'w, 's> {
    modals: crate::inventory::Modals<'w, 's>,
    portals: Option<Res<'w, crate::portals::Menu>>,
    exporting: Option<Res<'w, State<crate::pause::Exporting>>>,
    map: Option<Res<'w, crate::world_map::Map>>,
    play: Option<Res<'w, State<crate::pause::Play>>>,
    halt: Option<Res<'w, crate::pause::Halt>>,
}

impl HigherModals<'_, '_> {
    fn blocks(&self) -> bool {
        self.modals.covering_map()
            || self
                .portals
                .as_deref()
                .is_some_and(|portals| portals.0.is_some())
            || self
                .exporting
                .as_deref()
                .is_some_and(|state| *state.get() == crate::pause::Exporting::Shown)
            || self.map.as_deref().is_some_and(|map| map.shown)
            || self
                .play
                .as_deref()
                .is_some_and(|state| *state.get() == crate::pause::Play::Paused)
            || self.halt.as_deref().is_some_and(|halt| halt.held())
    }
}

/// Makes the window as it shows, and takes it away as it goes: its left edge at `320 − w/2` and
/// top at `114`, as wide as its text plus `32` (`0x6DCED0`).
fn show(
    mut commands: Commands,
    asking: Option<Res<Asking>>,
    (images, assets, texts): (Res<UiImages>, Res<AssetServer>, Option<Res<Texts>>),
    roots: Query<Entity, With<Root>>,
) {
    let changed = asking.as_ref().is_some_and(|asking| asking.is_changed());
    if !changed && (asking.is_some() || roots.is_empty()) {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    let Some(asking) = asking else {
        return;
    };
    let said = |key: &str| {
        texts
            .as_deref()
            .and_then(|texts| texts.named(key))
            .unwrap_or(key)
            .to_owned()
    };
    let mut lines = vec![said(asking.ask.text())];
    if asking.ask.asks() {
        lines.push(format!("{}: {} {}", said(PRICE), asking.price, said(GOLD)));
    }
    let font: Handle<Font> = assets.load_tracked(FONT);
    let root = commands
        .spawn((
            Root,
            crate::cinema::Interface,
            crate::backpack::screen(),
            GlobalZIndex(3),
        ))
        .id();
    // A row across twice 320 starting at `ROOM / 2`, so a `(w + ROOM)`-wide panel's left edge
    // lands at `320 − w/2` (`0x6DCED0`).
    let mut row = bar::placed(Vec2::new(ROOM / 2.0, TOP), Vec2::new(2.0 * CENTRE, HEIGHT));
    row.justify_content = JustifyContent::Center;
    let row = commands.spawn((row, Pickable::IGNORE)).id();
    commands.entity(root).add_child(row);
    let panel = commands
        .spawn((
            Node {
                height: Val::Px(HEIGHT),
                padding: UiRect {
                    left: Val::Px(ROOM / 2.0),
                    right: Val::Px(ROOM / 2.0),
                    top: Val::Px(TEXT_TOP),
                    bottom: Val::Px(0.0),
                },
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(PANEL),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(row).add_child(panel);
    crate::tooltip::add_border(&mut commands, (&images, &assets), panel);
    let words = |text: String| {
        (
            Text::new(text),
            TextFont {
                font: font.clone().into(),
                font_size: FontSize::Px(FONT_SIZE),
                ..default()
            },
            TextLayout {
                linebreak: LineBreak::NoWrap,
                ..default()
            },
            TextColor(argb(WHITE)),
            Pickable::IGNORE,
        )
    };
    for line in lines {
        let child = commands
            .spawn((
                Node {
                    height: Val::Px(LINE),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_child(words(line))
            .id();
        commands.entity(panel).add_child(child);
    }
    // The buttons at a quarter and three quarters of the width, or one in the middle.
    let buttons = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(BUTTONS_AT),
                height: Val::Px(BUTTON.y),
                justify_content: JustifyContent::SpaceAround,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(panel).add_child(buttons);
    let answers: Vec<(String, bool)> = if asking.ask.asks() {
        vec![(said(YES), true), (said(NO), false)]
    } else {
        vec![(said(OK), false)]
    };
    for (text, yes) in answers {
        let button = commands
            .spawn((
                Button(yes),
                Node {
                    width: Val::Px(BUTTON.x),
                    height: Val::Px(BUTTON.y),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_child(words(text))
            .id();
        commands.entity(buttons).add_child(button);
    }
}

/// A left press on a button (`0x6DD970`) or `Enter`/`NumpadEnter` (`0x6DD960` -> `0x6DD4A0`,
/// confirming Yes on Buy/Sell and OK on Poor/Full) answers; blocked while a higher modal or pause
/// holds input (`0x757840`, `0x75893C`–`0x758A9D`).
fn press(
    mut commands: Commands,
    (buttons, mut keys): (Res<ButtonInput<MouseButton>>, crate::controls::KeysMut),
    (asking, console): (Option<Res<Asking>>, Option<Res<crate::console::Console>>),
    higher: HigherModals,
    (pointer, windows): (Res<Pointer>, Query<&Window>),
    nodes: Query<(&Button, &ComputedNode, &UiGlobalTransform)>,
    mut answers: MessageWriter<Answered>,
) {
    let Some(asking) = asking else {
        return;
    };
    if higher.blocks() {
        return;
    }
    if !console.is_some_and(|console| console.is_open())
        && keys.take(crate::controls::Action::Confirm)
    {
        let yes = asking.ask.asks();
        debug!("purchase: {:?} confirmed {yes} by key", asking.ask);
        answers.write(Answered {
            ask: asking.ask,
            yes,
        });
        commands.remove_resource::<Asking>();
        return;
    }
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let (Some(at), Ok(window)) = (pointer.0, windows.single()) else {
        return;
    };
    let point = at * window.scale_factor();
    let Some(yes) = nodes
        .iter()
        .find(|(_, node, transform)| node.contains_point(**transform, point))
        .map(|(button, ..)| button.0)
    else {
        return;
    };
    debug!("purchase: {:?} answered {yes}", asking.ask);
    answers.write(Answered {
        ask: asking.ask,
        yes,
    });
    commands.remove_resource::<Asking>();
}

/// Each button's words yellow while the pointer is over it and no higher modal blocks, else white.
fn light(
    (pointer, windows): (Res<Pointer>, Query<&Window>),
    higher: HigherModals,
    nodes: Query<(&ComputedNode, &UiGlobalTransform, &Children), With<Button>>,
    mut words: Query<&mut TextColor>,
) {
    let blocked = higher.blocks();
    let point = (!blocked)
        .then(|| {
            pointer
                .0
                .zip(windows.single().ok())
                .map(|(at, window)| at * window.scale_factor())
        })
        .flatten();
    for (node, transform, children) in &nodes {
        let over = point.is_some_and(|point| node.contains_point(*transform, point));
        let colour = argb(if over { LIT } else { WHITE });
        for &child in children {
            if let Ok(mut word) = words.get_mut(child)
                && word.0 != colour
            {
                word.0 = colour;
            }
        }
    }
}

/// Whether no question waits, so that the player's keys and mouse go to the world.
fn answered(asking: Option<Res<Asking>>) -> bool {
    asking.is_none()
}

/// Takes the window away when the inventory closes (`0x6C5A50`).
fn follow_inventory(
    mut commands: Commands,
    shown: Option<Res<crate::inventory::Shown>>,
    asking: Option<Res<Asking>>,
) {
    if asking.is_some() && shown.is_some_and(|shown| !shown.0) {
        commands.remove_resource::<Asking>();
    }
}

/// Takes the window away as a game ends.
fn forget(mut commands: Commands) {
    commands.remove_resource::<Asking>();
}

/// The purchase window.
pub struct PurchasePlugin;

impl Plugin for PurchasePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Answered>()
            .hold_control(answered)
            .add_systems(OnExit(AppState::InGame), forget)
            .add_systems(
                Update,
                (press, follow_inventory, show, light)
                    .chain()
                    .before(crate::inventory::Opened)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follow_inventory_clears_asking_when_inventory_hides() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(crate::inventory::Shown(false))
            .insert_resource(Asking {
                ask: Ask::Sell,
                price: 10,
            })
            .add_systems(Update, follow_inventory);
        app.update();
        assert!(app.world().get_resource::<Asking>().is_none());
    }

    #[test]
    fn asking_blocks_inventory_toggle_hotkeys() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin))
            .add_message::<crate::sfx::Play>()
            .init_resource::<crate::controls::Controls>()
            .init_resource::<crate::hud::Pointer>()
            .init_resource::<UiScale>()
            .init_resource::<UiImages>()
            .init_resource::<crate::world_map::Map>()
            .init_resource::<crate::inventory::Page>()
            .init_resource::<crate::inventory::Opening>()
            .init_resource::<crate::inventory::PendingPageSound>()
            .insert_resource(crate::inventory::Shown(true))
            .insert_resource(Asking {
                ask: Ask::Sell,
                price: 10,
            })
            .add_systems(Update, crate::inventory::toggle);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyI);
        app.update();
        assert!(app.world().resource::<crate::inventory::Shown>().0);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        assert!(app.world().resource::<crate::inventory::Shown>().0);
    }

    #[test]
    fn the_window_asks_to_buy_or_sell_and_tells_the_rest() {
        assert!(Ask::Buy.asks() && Ask::Sell.asks());
        assert!(!Ask::Poor.asks() && !Ask::Full.asks());
        assert_eq!(
            [Ask::Buy, Ask::Poor, Ask::Sell, Ask::Full].map(Ask::text),
            ["1000", "1002", "1001", "1190"]
        );
    }

    #[test]
    fn show_places_panel_at_320_minus_half_text_width_and_top_114() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Font>()
            .init_asset::<Image>()
            .init_resource::<UiImages>()
            .insert_resource(Asking {
                ask: Ask::Buy,
                price: 810,
            })
            .add_systems(Update, show);
        app.update();

        let root = app
            .world_mut()
            .query_filtered::<Entity, With<Root>>()
            .single(app.world())
            .unwrap();
        let row_entity = app.world().get::<Children>(root).unwrap()[0];
        let row = app.world().get::<Node>(row_entity).unwrap();
        let panel_entity = app.world().get::<Children>(row_entity).unwrap()[0];
        let panel = app.world().get::<Node>(panel_entity).unwrap();

        let Val::Px(row_left) = row.left else {
            panic!("row.left must be Px");
        };
        let Val::Px(row_top) = row.top else {
            panic!("row.top must be Px");
        };
        let Val::Px(row_width) = row.width else {
            panic!("row.width must be Px");
        };
        let Val::Px(panel_height) = panel.height else {
            panic!("panel.height must be Px");
        };
        let (Val::Px(pad_l), Val::Px(pad_r)) = (panel.padding.left, panel.padding.right) else {
            panic!("panel horizontal padding must be Px");
        };
        let panel_left = row_left + (row_width - (115.0 + pad_l + pad_r)) / 2.0;
        assert!((panel_left - 262.5).abs() < 1e-4, "panel_left={panel_left}");
        assert!((row_top - 114.0).abs() < 1e-4);
        assert!((panel_height - 92.0).abs() < 1e-4);
    }

    #[test]
    fn higher_modals_and_pause_block_purchase_clicks_and_hover_light() {
        let base_app = || {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
                .insert_state(AppState::InGame)
                .add_sub_state::<crate::pause::Play>()
                .add_sub_state::<crate::pause::Exporting>()
                .add_message::<Answered>()
                .init_resource::<crate::controls::Controls>()
                .init_resource::<ButtonInput<KeyCode>>()
                .insert_resource(Asking {
                    ask: Ask::Buy,
                    price: 100,
                })
                .insert_resource(Pointer(Some(Vec2::new(300.0, 180.0))));
            app.world_mut().spawn(Window {
                resolution: (1024, 768).into(),
                ..Window::default()
            });
            let word = app.world_mut().spawn(TextColor(argb(WHITE))).id();
            app.world_mut()
                .spawn((
                    Button(true),
                    ComputedNode {
                        size: Vec2::new(60.0, 24.0),
                        inverse_scale_factor: 1.0,
                        ..ComputedNode::DEFAULT
                    },
                    UiGlobalTransform::from_xy(300.0, 180.0),
                ))
                .add_child(word);
            app.update();
            (app, word)
        };

        let check_blocked = |name: &str, setup: fn(&mut App)| {
            let (mut app, word) = base_app();
            setup(&mut app);
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Left);
            app.insert_resource(buttons);
            app.world_mut().run_system_cached(press).unwrap();
            app.world_mut().run_system_cached(light).unwrap();
            assert!(
                app.world().get_resource::<Asking>().is_some(),
                "{name}: click dismissed Asking"
            );
            assert!(
                app.world_mut()
                    .resource_mut::<Messages<Answered>>()
                    .drain()
                    .next()
                    .is_none(),
                "{name}: click emitted Answered"
            );
            assert_eq!(
                app.world().get::<TextColor>(word).unwrap().0,
                argb(WHITE),
                "{name}: hover lit button"
            );
        };

        check_blocked("Busy", |app| {
            app.insert_resource(crate::pause::Busy(true));
        });
        check_blocked("Play::Paused", |app| {
            app.world_mut()
                .resource_mut::<NextState<crate::pause::Play>>()
                .set(crate::pause::Play::Paused);
            app.update();
        });
        check_blocked("EscMenu", |app| {
            app.world_mut().spawn(crate::esc_menu::Window);
        });
        check_blocked("Saves", |app| {
            app.insert_resource(crate::saves_window::Listing::empty());
        });
        check_blocked("Options", |app| {
            app.insert_resource(crate::options::Draft::of(
                crate::settings::Settings::default(),
            ));
        });
        check_blocked("Portals", |app| {
            app.insert_resource(crate::portals::Menu(Some(
                opensacred_rules::portals::Mode::Ancaria,
            )));
        });
        check_blocked("Exporting", |app| {
            app.world_mut()
                .resource_mut::<NextState<crate::pause::Play>>()
                .set(crate::pause::Play::Paused);
            app.update();
            app.world_mut()
                .resource_mut::<NextState<crate::pause::Exporting>>()
                .set(crate::pause::Exporting::Shown);
            app.update();
        });
        check_blocked("Map", |app| {
            let mut map = crate::world_map::Map::default();
            map.shown = true;
            app.insert_resource(map);
        });
        check_blocked("Halt", |app| {
            app.insert_resource(crate::pause::Halt::for_test_held());
        });

        // With no higher blocker, hover lights yellow and left-clicking answers Yes.
        let (mut app, word) = base_app();
        app.insert_resource(ButtonInput::<MouseButton>::default());
        app.world_mut().run_system_cached(light).unwrap();
        assert_eq!(app.world().get::<TextColor>(word).unwrap().0, argb(LIT));
        let mut buttons = ButtonInput::<MouseButton>::default();
        buttons.press(MouseButton::Left);
        app.insert_resource(buttons);
        app.world_mut().run_system_cached(press).unwrap();
        assert!(app.world().get_resource::<Asking>().is_none());
        let answered: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<Answered>>()
            .drain()
            .collect();
        assert_eq!(
            answered,
            [Answered {
                ask: Ask::Buy,
                yes: true
            }]
        );
    }

    #[test]
    fn enter_and_numpad_enter_confirm_or_dismiss_while_console_and_escape_do_not() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<Answered>()
            .init_resource::<crate::controls::Controls>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<Pointer>()
            .init_resource::<crate::console::Console>();
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..Window::default()
        });

        let run_key = |app: &mut App, code: KeyCode| {
            let mut keys = ButtonInput::<KeyCode>::default();
            keys.press(code);
            app.insert_resource(keys);
            app.world_mut().run_system_cached(press).unwrap();
            app.world_mut()
                .resource_mut::<Messages<Answered>>()
                .drain()
                .collect::<Vec<_>>()
        };

        // 1. Enter on Ask::Buy confirms Yes.
        app.insert_resource(Asking {
            ask: Ask::Buy,
            price: 100,
        });
        assert_eq!(
            run_key(&mut app, KeyCode::Enter),
            [Answered {
                ask: Ask::Buy,
                yes: true
            }]
        );
        assert!(app.world().get_resource::<Asking>().is_none());

        // 2. NumpadEnter on Ask::Poor dismisses with yes = false.
        app.insert_resource(Asking {
            ask: Ask::Poor,
            price: 0,
        });
        assert_eq!(
            run_key(&mut app, KeyCode::NumpadEnter),
            [Answered {
                ask: Ask::Poor,
                yes: false
            }]
        );
        assert!(app.world().get_resource::<Asking>().is_none());

        // 3. Open console blocks Enter.
        app.insert_resource(Asking {
            ask: Ask::Sell,
            price: 50,
        });
        app.world_mut()
            .resource_mut::<crate::console::Console>()
            .set_open(true);
        assert!(run_key(&mut app, KeyCode::Enter).is_empty());
        assert!(app.world().get_resource::<Asking>().is_some());

        // 4. Closed console + Escape leaves Asking open.
        app.world_mut()
            .resource_mut::<crate::console::Console>()
            .set_open(false);
        assert!(run_key(&mut app, KeyCode::Escape).is_empty());
        assert!(app.world().get_resource::<Asking>().is_some());
    }
}
