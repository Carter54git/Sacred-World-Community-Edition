//! The inventory's combos page (#1530; docs/re/arts.md, "The combos page"): the original's
//! `cUI_ComboTab` (`0x6BEFB0`), the third of the inventory's tabs, at the window's corner (0, 388):
//! its three backgrounds `GUI_hero_combo1` to `3` of 256 × 256, tinted `0xAF`; the hero's four
//! combos' controls (`UI_IV_COMBO0` to `3`) at (32, 32), (320, 32), (32, 140) and (320, 140), each
//! its own bordered frame under its combo's symbol `UI_COMBO1` to `4`, and its steps' lines
//! (`0x581550`'s mode 2) at its right, 72 along and 8 above (`0x6BFCF0`, `0x6BF6F0`); and over a
//! symbol rested on a third of a second its tooltip, `UI_TOOLTIP_COMBOSYMBOL`, centred 48 along
//! from the control and 80 below it (`0x7327B0`).
//!
//! A left press on a symbol takes its combo onto the cursor (the kind 4), the cursor empty, an
//! empty combo too; a press with one on the cursor lets it go; a right press puts the combo into
//! the bar's selected slot (`0x6BF420`, the taskbar's message 6; `art_slots`).
//!
//! While the combat master's window shows, a control's tooltip is its own text, 9937 (#3113).

use bevy::prelude::*;

use crate::art_slots::{ArtSlots, HeldArt};
use crate::arts::HeroArts;
use crate::bar;
use crate::combos::HeroCombos;
use crate::fixed_step::LoadTracked as _;
use crate::game::{AppState, Data, FONT};
use crate::hud::Pointer;
use crate::inventory::{Page, Shown};
use crate::lines::Texts;
use crate::tooltip::{Rest, TipRoot, spawn_tip};

/// The page's corner on the original's screen (the inventory's window), and its size.
const CORNER: Vec2 = Vec2::new(0.0, 388.0);
const SIZE: Vec2 = Vec2::new(640.0, 256.0);
/// The page's number among the inventory's tabs.
pub(crate) const PAGE: u8 = 2;
/// The backgrounds, their side and tint (`0xAFFFFFFF`).
const BACKGROUNDS: [&str; 3] = ["gui_hero_combo1", "gui_hero_combo2", "gui_hero_combo3"];
const BACKGROUND: f32 = 256.0;
const TINT: f32 = 175.0 / 255.0;
/// The combos' symbols, the controls' places on the page, their side and the frame under them.
const SYMBOLS: [&str; 4] = ["ui_combo1", "ui_combo2", "ui_combo3", "ui_combo4"];
const CONTROLS: [Vec2; 4] = [
    Vec2::new(32.0, 32.0),
    Vec2::new(320.0, 32.0),
    Vec2::new(32.0, 140.0),
    Vec2::new(320.0, 140.0),
];
const SYMBOL: f32 = 64.0;
/// The control's own frame under the symbol (**measured** in the original's frames):
/// a line of a pixel of `0xBB` grey, a darker bevel of two within it, and the square black.
const FRAME_LINE: Color = Color::srgb(187.0 / 255.0, 187.0 / 255.0, 187.0 / 255.0);
const FRAME_BEVEL: Color = Color::srgb(34.0 / 255.0, 34.0 / 255.0, 34.0 / 255.0);
/// The steps' lines from a control's corner, their height and colour.
const LINES_FROM: Vec2 = Vec2::new(72.0, -8.0);
const LINE: f32 = 20.0;
const WHITE: u32 = 0xFFFF_FFFF;
/// The tooltip: its text and its centre's place from the control.
const TOOLTIP: &str = "UI_TOOLTIP_COMBOSYMBOL";
/// The controls' own text, their tooltip while the combat master's window shows (the text 9937,
/// which bids the player put the symbol in at the master; seen, #3113).
const MASTER_TOOLTIP: &str = "9937";
const TOOLTIP_FROM: Vec2 = Vec2::new(48.0, 80.0);

/// The files of the backgrounds and the symbols, found once.
#[derive(Resource, Default)]
struct Textures {
    backgrounds: [Option<String>; 3],
    symbols: [Option<String>; 4],
}

/// The page's container.
#[derive(Component)]
struct PageRoot;

/// The control under the point `at` of the original's screen.
fn control_at(at: Vec2) -> Option<usize> {
    CONTROLS.iter().position(|&control| {
        let corner = CORNER + control;
        Rect::from_corners(corner, corner + Vec2::splat(SYMBOL)).contains(at)
    })
}

/// Finds the files of the backgrounds and the symbols once the assets are known.
fn begin(mut commands: Commands, data: Option<Res<Data>>) {
    let Some(data) = data else {
        return;
    };
    let names: Vec<&str> = BACKGROUNDS.iter().chain(&SYMBOLS).copied().collect();
    let mut found = crate::hud::find_textures(&data.0.assets, &names).into_iter();
    let backgrounds = std::array::from_fn(|_| found.next().flatten());
    let symbols = std::array::from_fn(|_| found.next().flatten());
    commands.insert_resource(Textures {
        backgrounds,
        symbols,
    });
}

/// A press on the page (`0x6BF420`): a left press on a slot with the cursor empty takes its combo
/// onto the cursor; a right press on a slot puts its combo into the bar's selected slot; any other
/// press within the page lets go a combo on the cursor, leaving a spell or weapon art alone.
fn pick(
    buttons: Res<ButtonInput<MouseButton>>,
    (shown, page): (Res<Shown>, Res<Page>),
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (combos, pack): (Res<HeroCombos>, Res<crate::pickup::Pack>),
    (mut held, mut slots): (ResMut<HeldArt>, ResMut<ArtSlots>),
    modals: crate::inventory::Modals,
) {
    let (left, right) = (
        buttons.just_pressed(MouseButton::Left),
        buttons.just_pressed(MouseButton::Right),
    );
    if modals.blocks() || !shown.0 || page.0 != PAGE || !(left || right) {
        return;
    }
    let Some(at) = crate::inventory::screen_point(&pointer, &ui_scale, &windows) else {
        return;
    };
    if !Rect::from_corners(CORNER, CORNER + SIZE).contains(at) {
        return;
    }
    if let Some(combo) = control_at(at).and_then(|index| combos.0.get(index)) {
        if left && held.0.is_none() && pack.held.is_none() {
            held.0 = Some(combo.id);
            return;
        }
        if right {
            let slot = slots.selected;
            if let Some(entry) = slots.arts.get_mut(slot)
                && *entry != Some(combo.id)
            {
                *entry = Some(combo.id);
            }
            return;
        }
    }
    if held.0.is_some_and(crate::combos::is_combo) {
        held.0 = None;
    }
}

/// Makes the page as it shows and as the combos' steps change, and takes it away as it hides.
fn show(
    mut commands: Commands,
    (shown, page): (Res<Shown>, Res<Page>),
    (assets, textures): (Res<AssetServer>, Option<Res<Textures>>),
    (combos, arts, texts): (Res<HeroCombos>, Option<Res<HeroArts>>, Option<Res<Texts>>),
    heroes: Query<
        (
            Option<&crate::effects::Effects>,
            Option<&crate::fight::Holding>,
        ),
        With<crate::hero::Body>,
    >,
    roots: Query<Entity, With<PageRoot>>,
    mut was: Local<Option<Vec<Vec<String>>>>,
) {
    let on = shown.0 && page.0 == PAGE;
    let (effects, ranged) = heroes
        .iter()
        .next()
        .map_or((None, false), |(effects, holding)| {
            (
                effects,
                holding.is_some_and(|holding| holding.0.ranged && !holding.0.gun),
            )
        });
    let now = on.then(|| {
        combos
            .0
            .iter()
            .map(|combo| match (arts.as_deref(), texts.as_deref()) {
                (Some(arts), Some(texts)) => {
                    crate::combos::step_lines(combo, arts, effects, ranged, texts)
                }
                _ => Vec::new(),
            })
            .collect::<Vec<_>>()
    });
    if *was == now {
        return;
    }
    *was = now.clone();
    for root in &roots {
        commands.entity(root).despawn();
    }
    let Some(lines) = now else {
        return;
    };
    let textures = textures.as_deref();
    let root = commands
        .spawn((
            PageRoot,
            crate::cinema::Interface,
            crate::backpack::screen(),
            GlobalZIndex(-1),
        ))
        .id();
    let picture = |file: &Option<String>, at: Vec2, side: f32| {
        file.as_ref().map(|file| {
            (
                ImageNode::new(crate::hud::image(&assets, file.clone())),
                bar::placed(at, Vec2::splat(side)),
                Pickable::IGNORE,
            )
        })
    };
    for (index, file) in textures
        .map(|textures| &textures.backgrounds)
        .into_iter()
        .flatten()
        .enumerate()
    {
        let x = BACKGROUND * f32::from(u8::try_from(index).unwrap_or(0));
        if let Some((mut image, node, pickable)) =
            picture(file, CORNER + Vec2::new(x, 0.0), BACKGROUND)
        {
            image.color = Color::srgba(1.0, 1.0, 1.0, TINT);
            let child = commands.spawn((image, node, pickable)).id();
            commands.entity(root).add_child(child);
        }
    }
    let font = assets.load_tracked(FONT);
    for (index, control) in CONTROLS.iter().enumerate() {
        let at = CORNER + *control;
        let mut outer = bar::placed(at, Vec2::splat(SYMBOL));
        outer.border = UiRect::all(Val::Px(1.0));
        let mut inner = Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            border: UiRect::all(Val::Px(2.0)),
            ..default()
        };
        inner.position_type = PositionType::Relative;
        let child = commands
            .spawn((
                outer,
                BorderColor::all(FRAME_LINE),
                BackgroundColor(Color::BLACK),
                Pickable::IGNORE,
            ))
            .with_child((
                inner,
                BorderColor::all(FRAME_BEVEL),
                BackgroundColor(Color::BLACK),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(root).add_child(child);
        let symbol = textures.and_then(|textures| textures.symbols[index].as_ref());
        if let Some(symbol) = picture(&symbol.cloned(), at, SYMBOL) {
            let child = commands.spawn(symbol).id();
            commands.entity(root).add_child(child);
        }
        for (row, line) in lines[index].iter().enumerate() {
            let y = LINE * f32::from(u8::try_from(row).unwrap_or(0));
            let child = commands
                .spawn((
                    bar::placed(at + LINES_FROM + Vec2::new(0.0, y), Vec2::new(240.0, LINE)),
                    Pickable::IGNORE,
                ))
                .with_child((
                    Text::new(line.clone()),
                    TextFont {
                        font: font.clone().into(),
                        font_size: FontSize::Px(crate::tooltip::FONT_SIZE),
                        ..default()
                    },
                    TextLayout {
                        linebreak: LineBreak::NoWrap,
                        ..default()
                    },
                    TextColor(crate::tooltip::argb(WHITE)),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(root).add_child(child);
        }
    }
}

/// The symbol's tooltip, shown once the pointer rests on a control a third of a second and taken
/// away as it leaves or the page hides (`tooltip::Rest`): `UI_TOOLTIP_COMBOSYMBOL`, or while the
/// combat master's window shows the control's own text (#3113).
fn tooltip(
    mut commands: Commands,
    time: Res<Time<Real>>,
    (shown, page, master): (Res<Shown>, Res<Page>, Option<Res<crate::master::Master>>),
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (assets, texts): (Res<AssetServer>, Option<Res<Texts>>),
    tips: Query<Entity, With<TipRoot>>,
    mut rest: Local<Rest>,
) {
    let over = (shown.0 && page.0 == PAGE)
        .then(|| crate::inventory::screen_point(&pointer, &ui_scale, &windows))
        .flatten()
        .and_then(control_at)
        .and_then(|control| u32::try_from(control).ok());
    let (gone, due) = rest.step(over, time.elapsed_secs());
    if gone {
        for tip in &tips {
            commands.entity(tip).despawn();
        }
    }
    let Some(control) = due.and_then(|control| usize::try_from(control).ok()) else {
        return;
    };
    let text = texts.as_deref().and_then(|texts| {
        texts.named(if master.is_some() {
            MASTER_TOOLTIP
        } else {
            TOOLTIP
        })
    });
    if let Some(text) = text {
        spawn_tip(
            &mut commands,
            &assets,
            text,
            CORNER + CONTROLS[control] + TOOLTIP_FROM,
        );
    }
}

/// The inventory's combos page.
pub struct CombosPagePlugin;

impl Plugin for CombosPagePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            begin
                .run_if(resource_exists::<Data>)
                .run_if(not(resource_exists::<Textures>)),
        )
        .add_systems(
            Update,
            (pick, show, tooltip)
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
    fn a_press_finds_its_combos_control() {
        assert_eq!(control_at(Vec2::new(32.0, 420.0)), Some(0));
        assert_eq!(control_at(Vec2::new(383.0, 483.0)), Some(1));
        assert_eq!(control_at(Vec2::new(40.0, 530.0)), Some(2));
        assert_eq!(control_at(Vec2::new(100.0, 420.0)), None);
    }

    /// A window of the default size, the pointer at the point `at` of the original's screen.
    fn pointed(world: &mut World, at: Vec2) {
        let window = Window::default();
        let offset = (window.width() - bar::SCREEN.x) / 2.0;
        world.spawn(window);
        world.insert_resource(Pointer(Some(at + Vec2::new(offset, 0.0))));
        world.init_resource::<UiScale>();
    }

    /// The middle of the control `control`'s symbol on the original's screen.
    fn symbol(control: usize) -> Vec2 {
        CORNER + CONTROLS[control] + Vec2::splat(SYMBOL / 2.0)
    }

    /// What the cursor and the bar's selected slot, the second, hold after a press of `button` at
    /// the point `at` of the page, a new hero's four combos on it and the cursor holding
    /// `on_cursor`.
    fn picked(button: MouseButton, at: Vec2, on_cursor: Option<u16>) -> (Option<u16>, Option<u16>) {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        pointed(&mut world, at);
        let mut buttons = ButtonInput::<MouseButton>::default();
        buttons.press(button);
        world.insert_resource(buttons);
        world.insert_resource(Shown(true));
        world.insert_resource(Page(PAGE));
        world.init_resource::<HeroCombos>();
        world.init_resource::<crate::pickup::Pack>();
        world.insert_resource(HeldArt(on_cursor));
        let mut slots = ArtSlots::default();
        slots.selected = 1;
        world.insert_resource(slots);
        world.run_system_once(pick).unwrap();
        (
            world.resource::<HeldArt>().0,
            world.resource::<ArtSlots>().arts[1],
        )
    }

    #[test]
    fn a_left_press_takes_a_slots_combo_onto_the_cursor_and_a_right_one_puts_it_into_the_bar() {
        // docs/re/arts.md, "The combos page", its input.
        let ids = HeroCombos::default().0.map(|combo| combo.id);
        let (left, right) = (MouseButton::Left, MouseButton::Right);
        // The cursor empty, an empty combo too.
        assert_eq!(picked(left, symbol(2), None), (Some(ids[2]), None));
        assert_eq!(picked(right, symbol(3), None), (None, Some(ids[3])));
        // A second left press lets go what the first took, on a slot or off one.
        assert_eq!(picked(left, symbol(2), Some(ids[2])), (None, None));
        let off = CORNER + Vec2::new(200.0, 200.0);
        assert_eq!(picked(left, off, Some(ids[2])), (None, None));
        // A right press off a slot lets go a combo on the cursor, while a spell or weapon art on
        // the cursor stays on any press (#5354).
        assert_eq!(picked(right, off, Some(ids[2])), (None, None));
        assert_eq!(picked(left, symbol(2), Some(18)), (Some(18), None));
        assert_eq!(picked(left, off, Some(18)), (Some(18), None));
        assert_eq!(picked(right, off, Some(18)), (Some(18), None));
        assert_eq!(picked(right, symbol(3), Some(18)), (Some(18), Some(ids[3])));
    }

    #[test]
    fn a_symbol_rested_on_a_third_of_a_second_shows_its_tooltip_below_it() {
        // docs/re/arts.md, "The combos page": `UI_TOOLTIP_COMBOSYMBOL`, centred 48 along and 80
        // below the control's corner, the master's window shut.
        use std::time::Duration;
        let mut app = App::new();
        app.add_plugins((bevy::app::TaskPoolPlugin::default(), AssetPlugin::default()))
            .init_asset::<Font>()
            .init_resource::<Time<Real>>()
            .insert_resource(Shown(true))
            .insert_resource(Page(PAGE))
            .insert_resource(Texts::of(&format!(
                "{} = Its symbol\n",
                opensacred_data::text::message(TOOLTIP)
            )))
            .add_systems(Update, tooltip);
        pointed(app.world_mut(), symbol(1));
        let rest = |app: &mut App, ms| {
            app.world_mut()
                .resource_mut::<Time<Real>>()
                .update_with_duration(Duration::from_millis(ms));
            app.update();
        };
        let tips = |app: &mut App| {
            let world = app.world_mut();
            let spans: String = world
                .query::<&TextSpan>()
                .iter(world)
                .map(|span| span.0.clone())
                .collect();
            let places: Vec<(Val, Val)> = world
                .query_filtered::<&Node, With<crate::tooltip::Tip>>()
                .iter(world)
                .map(|node| (node.left, node.top))
                .collect();
            (spans, places)
        };
        rest(&mut app, 0);
        rest(&mut app, 200);
        assert_eq!(tips(&mut app), (String::new(), vec![]));
        rest(&mut app, 200);
        let centre = CORNER + CONTROLS[1] + TOOLTIP_FROM;
        assert_eq!(
            tips(&mut app),
            (
                "Its symbol".to_owned(),
                vec![(Val::Px(centre.x), Val::Px(centre.y))]
            )
        );
    }

    #[test]
    fn a_symbol_rested_on_with_the_masters_window_open_shows_text_9937() {
        // docs/re/arts.md, "The combos page": while the combat master's window shows, a control's
        // tooltip is the text named `9937` (#5357).
        use std::time::Duration;
        let mut app = App::new();
        app.add_plugins((bevy::app::TaskPoolPlugin::default(), AssetPlugin::default()))
            .init_asset::<Font>()
            .init_resource::<Time<Real>>()
            .insert_resource(Shown(true))
            .insert_resource(Page(PAGE))
            .insert_resource(crate::master::Master::showing(Entity::PLACEHOLDER))
            .insert_resource(Texts::of(&format!(
                "{} = Put symbol at master\n",
                opensacred_data::text::message(MASTER_TOOLTIP)
            )))
            .add_systems(Update, tooltip);
        pointed(app.world_mut(), symbol(0));
        for ms in [0, 400] {
            app.world_mut()
                .resource_mut::<Time<Real>>()
                .update_with_duration(Duration::from_millis(ms));
            app.update();
        }
        let world = app.world_mut();
        let spans: String = world
            .query::<&TextSpan>()
            .iter(world)
            .map(|span| span.0.clone())
            .collect();
        assert_eq!(spans, "Put symbol at master");
    }

    #[test]
    fn covering_modals_block_combos_page_pick() {
        use bevy::ecs::system::RunSystemOnce;
        let run = |setup: fn(&mut World)| -> Option<u16> {
            let mut world = World::new();
            world.insert_resource(Shown(true));
            world.insert_resource(Page(PAGE));
            world.insert_resource(HeroCombos::default());
            world.insert_resource(crate::pickup::Pack::default());
            world.insert_resource(HeldArt::default());
            world.insert_resource(ArtSlots::default());
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Left);
            world.insert_resource(buttons);
            pointed(&mut world, symbol(0));
            setup(&mut world);
            world.run_system_once(pick).unwrap();
            world.resource::<HeldArt>().0
        };
        type Case = (&'static str, fn(&mut World));
        let cases: [Case; 8] = [
            ("paused", |w| {
                w.insert_resource(State::new(crate::pause::Play::Paused));
            }),
            ("esc_menu", |w| {
                w.spawn(crate::esc_menu::Window);
            }),
            ("busy", |w| {
                w.insert_resource(crate::pause::Busy(true));
            }),
            ("portals", |w| {
                w.insert_resource(crate::portals::Menu(Some(
                    opensacred_rules::portals::Mode::Ancaria,
                )));
            }),
            ("purchase", |w| {
                w.insert_resource(crate::purchase::Asking {
                    ask: crate::purchase::Ask::Buy,
                    price: 10,
                });
            }),
            ("stables", |w| {
                w.insert_resource(crate::stables::Opened::for_test(
                    Entity::PLACEHOLDER,
                    Entity::PLACEHOLDER,
                ));
            }),
            ("exporting", |w| {
                w.insert_resource(State::new(crate::pause::Exporting::Shown));
            }),
            ("halt", |w| {
                w.insert_resource(crate::pause::Halt::for_test_held());
            }),
        ];
        for (name, setup) in cases {
            assert_eq!(run(setup), None, "{name} must block combos_page::pick");
        }
        assert_eq!(run(|_| {}), Some(0x200), "unblocked click picks combo 0");
    }
}
