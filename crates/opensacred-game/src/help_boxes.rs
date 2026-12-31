//! The help screen's boxes over the windows (#4003; docs/re/interface.md, "The help screen"):
//! while the keys' help shows (`help`, H) over the inventory, the smith's, the merchant's or the
//! combat master's window or the world map, the original's boxes of that window stand at their
//! places in the keys' list's stead (`cUI_Manager_showHelp`, `0x75B4F0`), each a black panel at
//! 0.38 of what lies under it, as wide as its place's width and as high as its text's lines of 20
//! pixels and 4, its text of `global.res` white from 4 pixels in, wrapped and justified, its
//! marked words pale yellow (`tooltip::coloured`); a box that would cross the screen's edge is
//! moved within it, 16 pixels from the left and 32 from the right and the bottom.
//!
//! The mode is the original's (`cUI_Manager_render`, `0x758ED0`), in its order: none while the
//! saves' window, the options or the menu over the game shows; the world map's; the combat
//! master's COMBO page's and EXCHANGE page's; the merchant's; the smith's; the inventory's,
//! whichever its page; else the world's, where the keys' list shows. The help ends as the
//! inventory hides and as the master's COMBO page does (the manager's event 7) and as a game
//! loads, as the original's.
//!
//! The boxes name the keys that `controls.toml` binds (`Controls::renamed`), and the exchange's
//! result's box tells what its slot's buttons do, where the original's says that its right click
//! teaches the rune (docs/decisions/interface.md, "Help's rune box tells its slot's buttons").

use bevy::prelude::*;
use bevy::text::{FontSize, LineHeight};

use crate::bar;
use crate::controls::{Action, Controls};
use crate::game::{AppState, FONT};
use crate::help::Help;
use crate::lines::Texts;
use crate::tooltip::{FONT_SIZE, argb, coloured};

/// What the help shows, by what shows under it.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Mode {
    /// The saves' window, the options or the menu over the game: nothing.
    Hidden,
    /// The world, the quest book and the overview map among it: the keys' list (`help`).
    #[default]
    World,
    Inventory,
    Smith,
    Combos,
    Exchange,
    Merchant,
    WorldMap,
}

/// What shows of the windows that choose the mode.
#[derive(Clone, Copy, Debug, Default)]
struct Open {
    /// The saves' window, the options or the menu over the game.
    covered: bool,
    world_map: bool,
    /// The combat master's window, and whether it shows its EXCHANGE page.
    master: Option<bool>,
    merchant: bool,
    smith: bool,
    inventory: bool,
}

/// The mode of what shows, in the original's order (`0x758ED0`).
fn mode_of(open: Open) -> Mode {
    if open.covered {
        Mode::Hidden
    } else if open.world_map {
        Mode::WorldMap
    } else if let Some(exchanging) = open.master {
        if exchanging {
            Mode::Exchange
        } else {
            Mode::Combos
        }
    } else if open.merchant {
        Mode::Merchant
    } else if open.smith {
        Mode::Smith
    } else if open.inventory {
        Mode::Inventory
    } else {
        Mode::World
    }
}

/// A box's text: the original's of `global.res` by its number, or the game's own in its place.
#[derive(Clone, Copy, Debug)]
enum Said {
    Original(&'static str),
    Own(&'static str),
}

use crate::fixed_step::LoadTracked as _;
use Said::Original;

/// A box: its text, and its place's corner and width on the original's screen.
type Place = (Said, [f32; 3]);

/// Every mode's first box: the H key opens the help.
const OPENS: Said = Original("9900");

/// The boxes of each mode (the places' tables from `0x17EE9D8` to `0x17EEBB8`, the texts' lists
/// from `0x9EC534` to `0x9EC5C8`), all of the world's (including `9900`) left to the keys' list
/// (docs/decisions/interface.md, "Help in the world lists every key").
const INVENTORY: [Place; 9] = [
    (OPENS, [20.0, 80.0, 180.0]),
    (Original("9920"), [215.0, 20.0, 430.0]),
    (Original("9921"), [215.0, 135.0, 430.0]),
    (Original("9923"), [215.0, 220.0, 430.0]),
    (Original("9922"), [140.0, 450.0, 440.0]),
    (Original("9925"), [40.0, 625.0, 170.0]),
    (Original("9926"), [670.0, 450.0, 230.0]),
    (Original("9927"), [60.0, 730.0, 250.0]),
    (Original("9928"), [720.0, 730.0, 250.0]),
];
const SMITH: [Place; 4] = [
    (OPENS, [300.0, 600.0, 310.0]),
    (Original("9945"), [150.0, 60.0, 300.0]),
    (Original("9946"), [150.0, 200.0, 300.0]),
    (Original("9947"), [460.0, 250.0, 280.0]),
];
const COMBOS: [Place; 6] = [
    (OPENS, [300.0, 600.0, 310.0]),
    (Original("9930"), [80.0, 50.0, 210.0]),
    (Original("9932"), [80.0, 130.0, 420.0]),
    (Original("9931"), [350.0, 300.0, 250.0]),
    (Original("9933"), [100.0, 420.0, 510.0]),
    (Original("9934"), [100.0, 520.0, 510.0]),
];
const MERCHANT: [Place; 5] = [
    (OPENS, [300.0, 600.0, 310.0]),
    (Original("9940"), [150.0, 45.0, 220.0]),
    (Original("9941"), [200.0, 150.0, 250.0]),
    (Original("9942"), [200.0, 420.0, 250.0]),
    (Original("9943"), [750.0, 380.0, 300.0]),
];
const WORLD_MAP: [Place; 6] = [
    (OPENS, [250.0, 100.0, 310.0]),
    (Original("9951"), [50.0, 200.0, 250.0]),
    (Original("9950"), [350.0, 200.0, 300.0]),
    (Original("9952"), [700.0, 200.0, 250.0]),
    (Original("9953"), [100.0, 600.0, 300.0]),
    (Original("9954"), [600.0, 680.0, 200.0]),
];
const EXCHANGE: [Place; 4] = [
    (OPENS, [300.0, 600.0, 310.0]),
    (Original("9971"), [30.0, 100.0, 350.0]),
    (Said::Own("boxes-rune-made"), [30.0, 270.0, 350.0]),
    (Original("9972"), [430.0, 280.0, 250.0]),
];

/// The boxes of `mode`, none where the keys' list or nothing shows.
fn places(mode: Mode) -> &'static [Place] {
    match mode {
        Mode::Hidden | Mode::World => &[],
        Mode::Inventory => &INVENTORY,
        Mode::Smith => &SMITH,
        Mode::Combos => &COMBOS,
        Mode::Exchange => &EXCHANGE,
        Mode::Merchant => &MERCHANT,
        Mode::WorldMap => &WORLD_MAP,
    }
}

/// The keys that the boxes' texts name as the original's, by their texts' numbers: each as the
/// text writes it, and its action.
const KEYS: [(&str, &str, Action); 3] = [
    ("9900", "[H]", Action::Help),
    ("9942", "SHIFT", Action::SendItem),
    ("9954", "[M]", Action::WorldMap),
];

/// The text of `said`, its keys as `controls` binds them; none where the texts lack it.
fn text_of(said: Said, texts: Option<&Texts>, controls: &Controls) -> Option<String> {
    match said {
        Said::Own(name) => Some(crate::own_texts::text(name).to_owned()),
        Original(number) => {
            let mut text = texts?.named(number)?.to_owned();
            for &(of, written, action) in &KEYS {
                if of == number {
                    text = controls.renamed(&text, (written, action));
                }
            }
            Some(text)
        }
    }
}

/// The boxes' panel: black at 0.38 of what lies under it (**measured**).
const PANEL: Color = Color::linear_rgba(0.0, 0.0, 0.0, 0.62);
/// The text's inset from the panel's left and right, half of it above and below its lines.
const INSET: f32 = 4.0;
/// A line's height.
const LINE: f32 = 20.0;
/// How far within the screen's left, and its right and bottom, a box is kept.
const LEFT: f32 = 16.0;
const RIGHT: f32 = 32.0;

/// The corner of a box of `size` placed at `at`, kept within the screen (**seen**: the world's
/// box at x 10 drawn from 16, the merchant's box of the gold at x 750 and 300 wide from 692, the
/// bar's slots' boxes at y 730 from 692).
fn within(at: Vec2, size: Vec2) -> Vec2 {
    Vec2::new(
        at.x.min(bar::SCREEN.x - RIGHT - size.x).max(LEFT),
        at.y.min(bar::SCREEN.y - RIGHT - size.y),
    )
}

/// The root of the boxes of a mode.
#[derive(Component)]
struct Boxes(Mode);

/// A box and its place's corner.
#[derive(Component)]
struct Corner(Vec2);

/// Takes the mode from what shows, and ends the help as the inventory hides and as the combat
/// master's COMBO page does.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources one by one"
)]
pub(crate) fn choose(
    (covers, listing, draft, busy, portals, asking, exporting): (
        Query<(), With<crate::esc_menu::Window>>,
        Option<Res<crate::saves_window::Listing>>,
        Option<Res<crate::options::Draft>>,
        Option<Res<crate::pause::Busy>>,
        Option<Res<crate::portals::Menu>>,
        Option<Res<crate::purchase::Asking>>,
        Option<Res<State<crate::pause::Exporting>>>,
    ),
    (map, master, merchant, smith, inventory): (
        Option<Res<crate::world_map::Map>>,
        Option<Res<crate::master::Master>>,
        Option<Res<crate::merchant::Merchant>>,
        Option<Res<crate::blacksmith::Blacksmith>>,
        Option<Res<crate::inventory::Shown>>,
    ),
    (mut mode, mut help): (ResMut<Mode>, ResMut<Help>),
    mut was: Local<(bool, bool)>,
) {
    let open = Open {
        covered: !covers.is_empty()
            || listing.is_some()
            || draft.is_some()
            || busy.is_some_and(|busy| busy.0)
            || portals.is_some_and(|portals| portals.0.is_some())
            || asking.is_some()
            || exporting.is_some_and(|state| *state.get() == crate::pause::Exporting::Shown),
        world_map: map.is_some_and(|map| map.shown),
        master: master.map(|master| master.exchanging()),
        merchant: merchant.is_some(),
        smith: smith.is_some(),
        inventory: inventory.is_some_and(|shown| shown.0),
    };
    let combos = open.master == Some(false);
    let (inventory_was, combos_was) = *was;
    if help.shown && ((inventory_was && !open.inventory) || (combos_was && !combos)) {
        help.shown = false;
    }
    *was = (open.inventory, combos);
    mode.set_if_neq(mode_of(open));
}

/// Makes the boxes of the help's mode as the help shows over a window, and takes them away as it
/// hides; again as the keys or the texts change.
fn spawn(
    mut commands: Commands,
    (help, mode): (Res<Help>, Res<Mode>),
    (texts, controls): (Option<Res<Texts>>, Option<Res<Controls>>),
    assets: Res<AssetServer>,
    roots: Query<(Entity, &Boxes)>,
) {
    let wanted = Some(*mode).filter(|&mode| help.shown && !places(mode).is_empty());
    let built = roots.iter().next().map(|(_, boxes)| boxes.0);
    let changed = controls.as_ref().is_some_and(Res::is_changed)
        || texts.as_ref().is_some_and(Res::is_changed);
    if built == wanted && !changed {
        return;
    }
    for (root, _) in &roots {
        commands.entity(root).despawn();
    }
    let Some(mode) = wanted else {
        return;
    };
    let defaults = Controls::default();
    let controls = controls.as_deref().unwrap_or(&defaults);
    let font = TextFont {
        font: assets.load_tracked(FONT).into(),
        font_size: FontSize::Px(FONT_SIZE),
        ..default()
    };
    commands
        .spawn((Boxes(mode), crate::backpack::screen(), GlobalZIndex(4)))
        .with_children(|root| {
            for &(said, [x, y, width]) in places(mode) {
                let Some(text) = text_of(said, texts.as_deref(), controls) else {
                    continue;
                };
                root.spawn((
                    Corner(Vec2::new(x, y)),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(x),
                        top: Val::Px(y),
                        width: Val::Px(width),
                        padding: UiRect::axes(Val::Px(INSET), Val::Px(INSET / 2.0)),
                        ..default()
                    },
                    BackgroundColor(PANEL),
                    // Shown once laid out and kept within the screen (`place`).
                    Visibility::Hidden,
                    Pickable::IGNORE,
                ))
                .with_children(|panel| {
                    // The text's spaces before its first word draw nothing (seen: 9900's).
                    let mut runs = coloured(&text);
                    if let Some((first, _)) = runs.first_mut() {
                        *first = first.trim_start().to_owned();
                    }
                    // Wrapped and justified by Bevy's glyphs (docs/decisions/interface.md,
                    // "Wrapped lines by Bevy's glyphs").
                    panel
                        .spawn((
                            Text::default(),
                            font.clone(),
                            LineHeight::Px(LINE),
                            TextLayout::justify(Justify::Justified),
                            TextColor(Color::WHITE),
                            Pickable::IGNORE,
                        ))
                        .with_children(|line| {
                            for (words, colour) in runs {
                                line.spawn((
                                    TextSpan::new(words),
                                    font.clone(),
                                    LineHeight::Px(LINE),
                                    TextColor(argb(colour)),
                                ));
                            }
                        });
                });
            }
        });
}

/// Keeps each box within the screen by its size as laid out, and shows it from then.
fn place(mut boxes: Query<(&Corner, &ComputedNode, &mut Node, &mut Visibility)>) {
    for (corner, computed, mut node, mut visibility) in &mut boxes {
        let size = computed.size() * computed.inverse_scale_factor();
        if size == Vec2::ZERO {
            continue;
        }
        let at = within(corner.0, size);
        if node.left != Val::Px(at.x) {
            node.left = Val::Px(at.x);
        }
        if node.top != Val::Px(at.y) {
            node.top = Val::Px(at.y);
        }
        visibility.set_if_neq(Visibility::Inherited);
    }
}

/// The help hidden as a game loads, as the original makes its windows anew.
fn end(mut help: ResMut<Help>) {
    help.shown = false;
}

/// The help screen's boxes over the windows.
pub struct HelpBoxesPlugin;

impl Plugin for HelpBoxesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Mode>()
            .add_systems(OnEnter(AppState::Loading), end)
            .add_systems(Update, (choose, spawn, place).chain());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mode_follows_the_windows_in_the_originals_order() {
        let open = Open::default();
        assert_eq!(mode_of(open), Mode::World);
        let inventory = Open {
            inventory: true,
            ..open
        };
        assert_eq!(mode_of(inventory), Mode::Inventory);
        // The trade windows open the inventory beside them, and their modes win.
        let smith = Open {
            smith: true,
            ..inventory
        };
        assert_eq!(mode_of(smith), Mode::Smith);
        let merchant = Open {
            merchant: true,
            ..smith
        };
        assert_eq!(mode_of(merchant), Mode::Merchant);
        let combos = Open {
            master: Some(false),
            ..merchant
        };
        assert_eq!(mode_of(combos), Mode::Combos);
        let exchange = Open {
            master: Some(true),
            ..merchant
        };
        assert_eq!(mode_of(exchange), Mode::Exchange);
        let map = Open {
            world_map: true,
            ..exchange
        };
        assert_eq!(mode_of(map), Mode::WorldMap);
        let covered = Open {
            covered: true,
            ..map
        };
        assert_eq!(mode_of(covered), Mode::Hidden);
    }

    #[test]
    fn a_box_is_kept_within_the_screen() {
        // The world's box at x 10, the merchant's gold's at x 750 and 300 wide, the bar's slots'
        // two lines high at y 730.
        assert_eq!(
            within(Vec2::new(10.0, 270.0), Vec2::new(270.0, 84.0)),
            Vec2::new(16.0, 270.0)
        );
        assert_eq!(
            within(Vec2::new(750.0, 380.0), Vec2::new(300.0, 24.0)),
            Vec2::new(692.0, 380.0)
        );
        assert_eq!(
            within(Vec2::new(60.0, 730.0), Vec2::new(250.0, 44.0)),
            Vec2::new(60.0, 692.0)
        );
    }

    #[test]
    fn the_boxes_keys_are_those_bound_and_the_rune_box_the_games_own() {
        let texts = Texts::of(
            "id-82978434 = <color=FFFFFF80> [H] Key opens the Help screen.\n\
             id-82978888 = sell with SHIFT and a click\n",
        );
        let (controls, _) =
            Controls::parse("[world]\nhelp = [\"F10\"]\n[interface]\nsend_item = [\"Alt\"]\n")
                .unwrap();
        assert_eq!(
            text_of(OPENS, Some(&texts), &controls).as_deref(),
            Some("<color=FFFFFF80> [F10] Key opens the Help screen.")
        );
        assert_eq!(
            text_of(Original("9942"), Some(&texts), &controls).as_deref(),
            Some("sell with Alt and a click")
        );
        assert_eq!(text_of(Original("9943"), Some(&texts), &controls), None);
        assert!(crate::own_texts::has("boxes-rune-made"));
        let own = text_of(Said::Own("boxes-rune-made"), None, &controls).unwrap();
        assert!(
            own.contains("right click puts it into the backpack"),
            "{own}"
        );
    }

    #[test]
    fn choose_hides_help_mode_while_export_window_is_shown() {
        let mut app = App::new();
        app.add_plugins(bevy::state::app::StatesPlugin)
            .insert_state(AppState::InGame)
            .add_sub_state::<crate::pause::Play>()
            .add_sub_state::<crate::pause::Exporting>()
            .init_resource::<Mode>()
            .insert_resource(Help { shown: true })
            .add_systems(Update, choose);
        app.update();
        assert_eq!(*app.world().resource::<Mode>(), Mode::World);

        app.world_mut()
            .resource_mut::<NextState<crate::pause::Play>>()
            .set(crate::pause::Play::Paused);
        app.update();
        app.world_mut()
            .resource_mut::<NextState<crate::pause::Exporting>>()
            .set(crate::pause::Exporting::Shown);
        app.update();
        assert_eq!(*app.world().resource::<Mode>(), Mode::Hidden);
        // Opening Export hides the mode without clearing `help.shown` (`0x758ED0`).
        assert!(app.world().resource::<Help>().shown);

        app.world_mut()
            .resource_mut::<NextState<crate::pause::Play>>()
            .set(crate::pause::Play::Running);
        app.update();
        assert_eq!(*app.world().resource::<Mode>(), Mode::World);
    }

    #[test]
    fn choose_hides_help_mode_while_purchase_or_portals_is_shown() {
        let mut app = App::new();
        app.init_resource::<Mode>()
            .insert_resource(Help { shown: true })
            .insert_resource(crate::inventory::Shown(true))
            .insert_resource(crate::purchase::Asking {
                ask: crate::purchase::Ask::Buy,
                price: 10,
            })
            .add_systems(Update, choose);
        app.update();
        assert_eq!(*app.world().resource::<Mode>(), Mode::Hidden);
        assert!(app.world().resource::<Help>().shown);

        app.world_mut().remove_resource::<crate::purchase::Asking>();
        app.update();
        assert_eq!(*app.world().resource::<Mode>(), Mode::Inventory);

        app.world_mut().insert_resource(crate::portals::Menu(Some(
            opensacred_rules::portals::Mode::Ancaria,
        )));
        app.update();
        assert_eq!(*app.world().resource::<Mode>(), Mode::Hidden);
        assert!(app.world().resource::<Help>().shown);

        app.world_mut().remove_resource::<crate::portals::Menu>();
        app.update();
        assert_eq!(*app.world().resource::<Mode>(), Mode::Inventory);
    }
}
