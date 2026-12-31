//! The tooltips of the bar and the portraits' column (#1681, a part of #1594; docs/re/interface.md,
//! "The tooltip"), each of the style `0x209` (`tooltip::spawn_tip_in`), as the pointer rests a
//! third of a second on its control: a button of the bar its text centred 20 above its top's middle
//! (`0x6E4560`), and a belt's slot its kind's text and key alike (#1684); a portrait's ring or
//! picture the text 9960 with the creature's health and its
//! most, four wide each, centred 64 left of the ring's corner; the hero's experience bar the text
//! 9961 with the experience into the level and the level's span, six wide each, centred 24 left of
//! the bar's corner (`0x6D7B80`).
//!
//! The buttons' and the belt's texts name the action's keys of `controls.toml` instead of the
//! original's fixed keys (`controls::Controls::keyed`; docs/decisions/interface.md, "Tooltips name
//! the keys in force").
//!
//! The column's "+" shows the hero's list of bonuses (`bonus_list`).
//!
//! The horse's button shows its own text, its top right by it (the style `0x20B`, `0x6D7AB4`),
//! and the mount's bar shows the horse's description (`riding::description`, `0x55C9F0`) centred
//! 92 left of and 32 above the bar's corner (`0x6D7B80`).
//!
//! The disc's and the compass's texts, and the slots' own, show in neither game: the original
//! makes their controls hidden or not the bar's children (docs/re/interface.md, "The bar's and
//! the column's tooltips", #3110); a weapon set's slot's item's tooltip is `tooltip`'s (#1689)
//! and an art slot's `tooltip::art`'s (#1694).

use bevy::prelude::*;

use crate::bar::{self, UiImages};
use crate::controls::{Action, Keys};
use crate::fight::{Experience, Health};
use crate::game::AppState;
use crate::hero::Body;
use crate::hud::Pointer;
use crate::inventory::screen_point;
use crate::lines::Texts;
use crate::tooltip::{
    Frame, Line, LiveTip, Rest, Tip, TipRoot, spawn_live_lines_tip_in, spawn_live_tip_in,
    spawn_live_tip_right_in, update_live_lines_tip, update_live_tip_text,
};

/// The bar's buttons' texts, in the order of `bar::BUTTONS`: Inventory, Options, Map, Book and
/// Collect, each ending in its key, which the action's keys replace (#1980).
const BUTTON_TEXTS: [(&str, Action); 5] = [
    ("9907", Action::Inventory),
    ("9908", Action::Back),
    ("9910", Action::WorldMap),
    ("9911", Action::QuestBook),
    ("9909", Action::Collect),
];
/// The belt's slots' texts, the slots 1 to 5 (red, purple, blue, green and yellow), each its
/// potion's name and its key (the names at `0x94C880`), the key the action's.
const BELT_TEXTS: [(&str, Action); 5] = [
    ("POTION_RED_HINT", Action::BeltPotion),
    ("POTION_BLACK_HINT", Action::PurplePotion),
    ("POTION_BLUE_HINT", Action::BluePotion),
    ("POTION_GREEN_HINT", Action::GreenPotion),
    ("POTION_YELLOW_HINT", Action::YellowPotion),
];
/// A button's or a belt slot's tooltip's centre above its top's middle.
const ABOVE: f32 = 20.0;
/// The health's text and its tooltip's centre left of the ring's corner; the experience's text and
/// its tooltip's centre left of the bar's corner.
const HEALTH: &str = "9960";
const HEALTH_LEFT: f32 = 64.0;
const EXPERIENCE: &str = "9961";
const EXPERIENCE_LEFT: f32 = 24.0;
/// The horse's description's centre left of and above the mount's bar's corner (`0x6D7B80`),
/// and the horse's button's own text, its key, and its top right corner beside the button's
/// (**measured** in the original's frame).
const HORSE_BESIDE: Vec2 = Vec2::new(92.0, 32.0);
const HORSE_BUTTON_TEXT: u32 = 151_704_389;
const HORSE_TEXT_AT: Vec2 = Vec2::new(4.0, 26.0);

/// A control whose tooltip the pointer rests on: a button of the bar by its index, a belt's slot,
/// 1 to 5, a creature's health by its entry in the column, the hero's experience, the column's
/// "+" of the hero's bonuses (#1698), the horse's button, or the mount's bar (#2301).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Button(usize),
    Belt(u8),
    Health(usize),
    Experience,
    Bonuses,
    HorseButton,
    Mount,
}

/// The bonuses' list's place, its centre kept 16 pixels within the screen (`0x6D7B80`, the
/// style 9).
const BONUSES_AT: Vec2 = Vec2::new(16.0, 16.0);

impl Control {
    /// The control as a number for the rest's timer.
    fn number(self) -> u32 {
        let index = |i: usize| u32::try_from(i).unwrap_or(0);
        match self {
            Self::Button(i) => index(i),
            Self::Belt(slot) => 8 + u32::from(slot),
            Self::Health(k) => 16 + index(k),
            Self::Experience => 32,
            Self::Bonuses => 33,
            Self::HorseButton => 34,
            Self::Mount => 35,
        }
    }
}

/// The control of the bar under the point `at` of the original's screen, the bar's places centred
/// along the window: a button, else a belt's slot (`0x6E4560`'s order).
fn bar_control(images: &UiImages, at: Vec2) -> Option<Control> {
    bar::BUTTONS
        .iter()
        .position(|&(index, corner)| {
            Rect::from_corners(corner, corner + images.size(index)).contains(at)
        })
        .map(Control::Button)
        .or_else(|| bar::belt_slot(at).map(Control::Belt))
}

/// The control of the portraits' column under the point `at` of the original's screen, the
/// column's places at the window's right, of `entries` shown (the hero's first): the bonuses'
/// "+", the horse's button and the mount's bar while the hero owns a horse (`horse`), the hero's
/// experience bar, else an entry's ring or picture (`0x6D7B80`'s order).
fn column_control(images: &UiImages, at: Vec2, entries: usize, horse: bool) -> Option<Control> {
    let (plus, at_plus) = bar::BONUSES;
    if Rect::from_corners(at_plus, at_plus + images.size(plus)).contains(at) {
        return Some(Control::Bonuses);
    }
    // The horse's button and the mount's bar while the hero owns a horse (#2301).
    let (button_image, button) = bar::HORSE_BUTTON;
    let (bar_image, bar_at) = bar::MOUNT_FRAME;
    if horse && Rect::from_corners(button, button + images.size(button_image)).contains(at) {
        return Some(Control::HorseButton);
    }
    if horse && Rect::from_corners(bar_at, bar_at + images.size(bar_image)).contains(at) {
        return Some(Control::Mount);
    }
    let (frame, corner) = bar::EXPERIENCE_FRAME;
    if Rect::from_corners(corner, corner + images.size(frame)).contains(at) {
        return Some(Control::Experience);
    }
    bar::entry_under(at, entries).map(Control::Health)
}

/// A text of `texts` by its name, the name where it has none.
fn named<'a>(texts: Option<&'a Texts>, name: &'a str) -> &'a str {
    texts.and_then(|texts| texts.named(name)).unwrap_or(name)
}

/// The health's line (`"%s: %4d/%4d"`, `0x9E1620`).
fn health_line(text: &str, health: &Health) -> String {
    format!("{text}: {:4}/{:4}", health.current, health.most)
}

/// The experience's line (`"%s: %6d/%6d"`, `0x9E1638`): the experience into the level and the
/// level's span.
fn experience_line(text: &str, experience: &opensacred_rules::fight::Experience) -> String {
    let level = experience.level;
    let (start, end) = (
        opensacred_rules::fight::level_start(level),
        opensacred_rules::fight::level_end(level),
    );
    format!(
        "{text}: {:6}/{:6}",
        experience.points.saturating_sub(start),
        end.saturating_sub(start)
    )
}

/// A tooltip currently shown by [`tips`], kept so live controls refresh in place without hiding
/// or respawning their panel (`0x6E8876`, `0x6D7B80`).
struct ShownTip {
    control: Control,
    tip: LiveTip,
    content: ShownContent,
}

/// The rendered payload of a [`ShownTip`], compared each frame to skip unchanged updates.
#[derive(PartialEq)]
enum ShownContent {
    Text(String),
    Lines(Vec<Line>),
}

/// Shows the tooltip of the control that the pointer rests on, refreshes dynamic tooltips each
/// frame while hovered (`0x6E8876`, `0x6D7B80`), and takes the tooltip away as the pointer leaves.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn tips(
    mut commands: Commands,
    time: Res<Time<Real>>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (images, assets, texts): (Res<UiImages>, Res<AssetServer>, Option<Res<Texts>>),
    (entries, experience, keys): (Option<Res<bar::Entries>>, Res<Experience>, Keys),
    bars: Query<(), With<bar::BarRoot>>,
    (heroes, healths): (
        Query<
            (
                &Health,
                Option<&crate::fight::Base>,
                Option<&crate::fight::Combat>,
            ),
            With<Body>,
        >,
        Query<&Health>,
    ),
    (holding, arts, data, rules, difficulty, sets): (
        Query<&crate::fight::Holding, With<Body>>,
        Option<Res<crate::arts::HeroArts>>,
        Option<Res<crate::game::Data>>,
        Option<Res<crate::fight::Rules>>,
        Option<Res<crate::game::Difficulty>>,
        Option<Res<crate::sets::WeaponSets>>,
    ),
    (owned, sheet): (Option<Res<crate::riding::Owned>>, crate::riding::HorseSheet),
    (tips, mut tip_nodes): (Query<Entity, With<TipRoot>>, Query<&mut Node, With<Tip>>),
    mut rest: Local<Rest>,
    mut shown: Local<Option<ShownTip>>,
) {
    let entries = entries.as_deref().map_or(&[][..], |entries| &entries.0[..]);
    let over = if bars.is_empty() {
        None
    } else {
        screen_point(&pointer, &ui_scale, &windows)
            .and_then(|at| bar_control(&images, at))
            .or_else(|| {
                let at = bar::column_point(&pointer, &ui_scale, &windows)?;
                let horse = owned
                    .as_ref()
                    .and_then(|owned| owned.0)
                    .is_some_and(|horse| healths.contains(horse));
                column_control(&images, at, entries.len() + 1, horse)
            })
    };
    if shown
        .as_ref()
        .is_some_and(|prev| !tips.contains(prev.tip.root))
    {
        *shown = None;
    }
    let (gone, _) = rest.step(over.map(Control::number), time.elapsed_secs());
    if gone && let Some(prev) = shown.take() {
        commands.entity(prev.tip.root).despawn();
    }
    let Some(control) = over.filter(|control| rest.showing() == Some(control.number())) else {
        return;
    };
    let texts = texts.as_deref();
    let wanted = match control {
        Control::HorseButton => texts
            .and_then(|texts| texts.id(HORSE_BUTTON_TEXT))
            .map(|text| {
                (
                    ShownContent::Text(text.to_owned()),
                    bar::HORSE_BUTTON.1 + HORSE_TEXT_AT,
                    Frame::Column,
                )
            }),
        Control::Mount => owned
            .as_ref()
            .and_then(|owned| owned.0)
            .and_then(|horse| sheet.lines(horse, texts))
            .map(|lines| {
                (
                    ShownContent::Lines(lines),
                    bar::MOUNT_FRAME.1 - HORSE_BESIDE,
                    Frame::Column,
                )
            }),
        Control::Button(i) => {
            let (index, corner) = bar::BUTTONS[i];
            let size = images.size(index);
            let (name, action) = BUTTON_TEXTS[i];
            Some((
                ShownContent::Text(keys.controls().keyed(named(texts, name), action)),
                Vec2::new(corner.x + size.x / 2.0, corner.y - ABOVE),
                Frame::Screen,
            ))
        }
        Control::Belt(slot) => {
            let index = usize::from(slot.saturating_sub(1));
            let corner = bar::BELT[index.min(bar::BELT.len() - 1)];
            let (name, action) = BELT_TEXTS[index.min(BELT_TEXTS.len() - 1)];
            Some((
                ShownContent::Text(keys.controls().keyed(named(texts, name), action)),
                Vec2::new(corner.x + bar::BELT_SIDE / 2.0, corner.y - ABOVE),
                Frame::Screen,
            ))
        }
        Control::Health(k) => {
            let health = match k {
                0 => heroes.iter().next().map(|(health, ..)| health),
                k => entries
                    .get(k - 1)
                    .and_then(|&entity| healths.get(entity).ok()),
            };
            health.map(|health| {
                let step = bar::ENTRY_STEP * f32::from(u8::try_from(k).unwrap_or(0));
                (
                    ShownContent::Text(health_line(named(texts, HEALTH), health)),
                    bar::RING_AT + Vec2::new(-HEALTH_LEFT, step),
                    Frame::Column,
                )
            })
        }
        Control::Experience => {
            let (_, corner) = bar::EXPERIENCE_FRAME;
            Some((
                ShownContent::Text(experience_line(named(texts, EXPERIENCE), &experience.0)),
                corner - Vec2::new(EXPERIENCE_LEFT, 0.0),
                Frame::Column,
            ))
        }
        Control::Bonuses => {
            let hero_stats = heroes.iter().next();
            let list = format_bonus_list(
                holding
                    .iter()
                    .next()
                    .map_or(&[][..], |holding| &holding.0.items[..]),
                hero_stats.and_then(|(_, base, _)| base),
                hero_stats.and_then(|(_, _, combat)| combat),
                experience.level,
                (
                    arts.as_deref(),
                    data.as_deref(),
                    rules.as_deref(),
                    difficulty.as_deref(),
                    sets.as_deref(),
                    texts,
                ),
            );
            (!list.is_empty()).then_some((ShownContent::Text(list), BONUSES_AT, Frame::Screen))
        }
    };
    let Some((content, at, frame)) = wanted else {
        if let Some(prev) = shown.take() {
            commands.entity(prev.tip.root).despawn();
        }
        return;
    };
    let shrink = control == Control::Bonuses;
    if let Some(prev) = shown.as_mut()
        && prev.control == control
    {
        if prev.content != content {
            match &content {
                ShownContent::Text(text) => {
                    if let Ok(mut node) = tip_nodes.get_mut(prev.tip.panel) {
                        update_live_tip_text(
                            &mut commands,
                            &assets,
                            &prev.tip,
                            &mut node,
                            text,
                            shrink,
                        );
                    }
                }
                ShownContent::Lines(lines) => {
                    update_live_lines_tip(&mut commands, (&images, &assets), &prev.tip, lines);
                }
            }
            prev.content = content;
        }
        return;
    }
    if let Some(prev) = shown.take() {
        commands.entity(prev.tip.root).despawn();
    }
    let tip = match &content {
        ShownContent::Text(text) if control == Control::HorseButton => {
            spawn_live_tip_right_in(&mut commands, &assets, (text, at), frame)
        }
        ShownContent::Text(text) => {
            let tip = spawn_live_tip_in(&mut commands, &assets, (text, at), frame, shrink);
            // The bonuses' list's style `0x8009` has the border that the bar's `0x209` leaves out (seen).
            if control == Control::Bonuses {
                crate::tooltip::add_border(&mut commands, (&images, &assets), tip.panel);
            }
            tip
        }
        ShownContent::Lines(lines) => {
            spawn_live_lines_tip_in(&mut commands, (&images, &assets), (lines, at), frame)
        }
    };
    *shown = Some(ShownTip {
        control,
        tip,
        content,
    });
}

/// Formats the hero's `+` bonuses list text from its active items, base/combat stats, level,
/// arts, balance chances, difficulty, weapon sets and localized texts.
#[expect(
    clippy::type_complexity,
    reason = "shares the exact runtime inputs of the bar tooltip and the bonus-list command"
)]
fn format_bonus_list(
    items: &[opensacred_rules::fight::ItemValues],
    base: Option<&crate::fight::Base>,
    combat: Option<&crate::fight::Combat>,
    level: u32,
    (arts, data, rules, difficulty, sets, texts): (
        Option<&crate::arts::HeroArts>,
        Option<&crate::game::Data>,
        Option<&crate::fight::Rules>,
        Option<&crate::game::Difficulty>,
        Option<&crate::sets::WeaponSets>,
        Option<&Texts>,
    ),
) -> String {
    let holder = arts.map_or(1, |arts| arts.kind);
    let combat_attrs = combat.map_or([0.0; 6], |combat| combat.attributes);
    let grown = base.map_or(combat_attrs, |base| {
        opensacred_rules::fight::grown_attributes(base, level)
    });
    let list = opensacred_rules::fight::listed_bonuses(items, holder, grown, combat_attrs);
    let clock_rates = opensacred_rules::fight::clock_rates(items, holder, grown);
    let marked = opensacred_rules::fight::is_marked(items, holder);
    let torch_light = crate::daynight::holds_torch(sets);
    let marks_undead = opensacred_rules::fight::marks_undead(items, holder);
    let text = |name: &str| texts.and_then(|texts| texts.named(name)).map(str::to_owned);
    let art = |id: u32| {
        let arts = arts?;
        let id = u16::try_from(id).ok()?;
        let name = arts
            .tables
            .spells
            .iter()
            .find(|spell| spell.id == id)
            .map(|spell| spell.name)
            .or_else(|| {
                arts.tables
                    .weapon_arts
                    .iter()
                    .find(|art| art.id == id)
                    .map(|art| art.name)
            })?;
        texts?.id(name).map(str::to_owned)
    };
    let terror = |value: f32| {
        rules.map_or((0, 0), |rules| {
            (
                rules.0.terror_base(),
                rules.0.terror_threshold(value, level),
            )
        })
    };
    let words = crate::bonus_list::Words {
        text: &text,
        art: &art,
        terror: &terror,
    };
    let balance = data.and_then(|data| data.0.tables.balance().ok());
    let chances = balance.map_or(&[][..], |balance| &balance.effect_chances[..]);
    let difficulty = difficulty.map(|d| d.0).unwrap_or_default();
    let ctx = crate::bonus_list::Context {
        holder,
        difficulty,
        marked: Some(marked),
        clock_rates,
        skills: arts.map(|arts| &arts.skills[..]),
        arts: arts.map(|arts| arts.tables.as_ref()),
        rules: rules.map(|r| &r.0),
        chances,
        torch_light,
        marks_undead,
    };
    crate::bonus_list::text(&list, &ctx, &words)
}

/// Builds the hero's `+` bonuses list text from `world` (the `bonus-list` command, #7215).
pub(crate) fn hero_bonus_list(world: &mut World) -> Result<String, String> {
    let mut state = bevy::ecs::system::SystemState::<(
        Option<Res<Experience>>,
        Query<
            (
                Option<&crate::fight::Base>,
                Option<&crate::fight::Combat>,
                Option<&crate::fight::Holding>,
            ),
            With<Body>,
        >,
        Option<Res<crate::arts::HeroArts>>,
        Option<Res<crate::game::Data>>,
        Option<Res<crate::fight::Rules>>,
        Option<Res<crate::game::Difficulty>>,
        Option<Res<crate::sets::WeaponSets>>,
        Option<Res<Texts>>,
    )>::new(world);
    let (experience, heroes, arts, data, rules, difficulty, sets, texts) =
        state.get(world).map_err(|e| e.to_string())?;
    let Some(experience) = experience else {
        return Err("no game is played".into());
    };
    let (base, combat, holding) = heroes.iter().next().ok_or("no hero")?;
    let items = holding.map_or(&[][..], |holding| &holding.0.items[..]);
    Ok(format_bonus_list(
        items,
        base,
        combat,
        experience.level,
        (
            arts.as_deref(),
            data.as_deref(),
            rules.as_deref(),
            difficulty.as_deref(),
            sets.as_deref(),
            texts.as_deref(),
        ),
    ))
}

/// The tooltips of the bar and the portraits' column.
pub struct BarTipsPlugin;

impl Plugin for BarTipsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, tips.run_if(in_state(AppState::InGame)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lines_write_their_numbers_as_wide_as_the_original() {
        let health = Health {
            current: 119,
            most: 119,
            level: 1,
        };
        assert_eq!(health_line("Health", &health), "Health:  119/ 119");
        let experience = opensacred_rules::fight::Experience::default();
        let line = experience_line("Experience", &experience);
        assert!(line.starts_with("Experience:      0/"), "{line}");
    }

    #[test]
    fn a_belts_slot_has_its_tooltip_after_the_buttons() {
        let images = UiImages::default();
        assert_eq!(
            bar_control(&images, Vec2::new(450.0, 680.0)),
            Some(Control::Belt(1))
        );
        assert_eq!(
            bar_control(&images, Vec2::new(575.0, 680.0)),
            Some(Control::Belt(5))
        );
        assert_eq!(bar_control(&images, Vec2::new(300.0, 680.0)), None);
    }

    #[test]
    fn a_portraits_ring_and_picture_go_before_the_entries_below() {
        let images = UiImages::default();
        // Without the images' table the experience bar has no size; the ring is the column's.
        assert_eq!(
            column_control(&images, Vec2::new(940.0, 20.0), 1, false),
            Some(Control::Health(0))
        );
        assert_eq!(
            column_control(&images, Vec2::new(940.0, 160.0), 2, false),
            Some(Control::Health(1))
        );
        assert_eq!(
            column_control(&images, Vec2::new(940.0, 160.0), 1, false),
            None
        );
        // The horse's button over the ring while the hero owns a horse, the ring else, sized from
        // `ui_images.ron`.
        let button_images =
            UiImages::for_test_entry(usize::try_from(bar::HORSE_BUTTON.0).unwrap(), [52, 46]);
        let button = bar::HORSE_BUTTON.1 + Vec2::new(45.0, 40.0);
        assert_eq!(
            column_control(&button_images, button, 1, true),
            Some(Control::HorseButton)
        );
        assert_eq!(column_control(&button_images, button, 1, false), None);
        let over_ring = bar::HORSE_BUTTON.1 + Vec2::splat(10.0);
        assert_eq!(
            column_control(&button_images, over_ring, 1, false),
            Some(Control::Health(0))
        );
    }

    #[test]
    fn hovered_health_tooltip_refreshes_in_place_as_health_changes() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Font>();
        app.init_resource::<UiScale>()
            .init_resource::<UiImages>()
            .init_resource::<Experience>()
            .init_resource::<crate::controls::Controls>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .insert_resource(Pointer(Some(Vec2::new(940.0, 20.0))));
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });
        app.world_mut().spawn(bar::BarRoot);
        let hero = app
            .world_mut()
            .spawn((
                Body::standing(),
                Health {
                    current: 100,
                    most: 120,
                    level: 1,
                },
            ))
            .id();
        app.add_systems(Update, tips);

        let advance = |app: &mut App, secs: f32| {
            app.world_mut()
                .resource_mut::<Time<Real>>()
                .advance_by(std::time::Duration::from_secs_f32(secs));
            app.update();
        };
        let shown_text = |app: &mut App| -> Vec<String> {
            app.world_mut()
                .query::<&TextSpan>()
                .iter(app.world())
                .map(|span| span.0.clone())
                .collect()
        };

        // Start hover at t = 0, then pass TIP_AFTER (1/3 s).
        advance(&mut app, 0.01);
        assert!(shown_text(&mut app).is_empty());
        advance(&mut app, 0.4);
        assert_eq!(shown_text(&mut app), ["9960: 100/ 120"]);

        // Simulate `centre_tips` showing the panel once laid out, then change health while hovered.
        let panel = app
            .world_mut()
            .query_filtered::<Entity, With<Tip>>()
            .single(app.world())
            .unwrap();
        *app.world_mut().get_mut::<Visibility>(panel).unwrap() = Visibility::Inherited;
        app.world_mut().get_mut::<Health>(hero).unwrap().current = 115;
        advance(&mut app, 0.05);

        // Same panel entity stays visible with updated text.
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<Tip>>()
                .single(app.world())
                .unwrap(),
            panel
        );
        assert_eq!(
            app.world().get::<Visibility>(panel),
            Some(&Visibility::Inherited)
        );
        assert_eq!(shown_text(&mut app), ["9960: 115/ 120"]);
    }
}
