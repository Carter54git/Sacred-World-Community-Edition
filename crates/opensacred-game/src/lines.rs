//! The lines over the creatures (#270): a line of the game's texts that a creature shows over
//! itself, rising and fading, in a colour, as the original's experience, rewards' gold, children
//! and the Daemon's onlookers do (the engine's event of type 6; docs/re/ai.md, "The townsfolk",
//! "The lines over the creatures"). Each starts at its own place, and the labels' search
//! ([`crate::labels::lay_out_in`]) moves one off another that it touches. The texts come from
//! `text/en-US/global.ftl` by name (`opensacred_data::text`).

use std::collections::HashMap;
use std::path::Path;

use bevy::prelude::*;
use opensacred_data::text;

use crate::files;
use crate::fixed_step::LoadTracked as _;
use crate::frame::Step;
use crate::game::{AppState, FONT};

/// How long a line or a damage's number shows, in seconds of the real time, fading evenly from
/// its colour to nothing (docs/decisions/interface.md, "Lines over the creatures fade by the
/// time").
pub(crate) const SHOWS: f32 = 3.0;
/// How far right of a creature's point on the ground of the height 0 a line starts and how high
/// over it, in the original's pixels at the zoom 1, which the zoom scales (`0x6190B5`), and how
/// fast it rises, in pixels of the screen a second, which it does not (the slot's `0x41E4D0`, its
/// draw `0x41E590`; docs/re/ai.md, "The lines over the creatures"). The interface's pixels are
/// the original's (`hud::scale`).
const RIGHT: f32 = 20.0;
const ABOVE: f32 = 120.0;
const RISES: f32 = 25.0;
/// How much higher than [`ABOVE`] a line of the gold's word starts (the text `0x3EC`), and a line
/// of no text, the Daemon's countdown (the text −1, the float at `0x89078C`), in the original's
/// pixels at the zoom 1, which the zoom scales as it does [`ABOVE`] (`0x619104`–`0x61912B`).
pub(crate) const GOLD_HIGHER: f32 = 20.0;
pub(crate) const UNWORDED_HIGHER: f32 = 80.0;
/// How much higher a pick-up's line starts for each floor of its picker's where the floor is
/// above 1 ([`floor_higher`]), in the original's pixels at the zoom 1, which the zoom scales as
/// it does [`ABOVE`] (`0x619150`–`0x619175`).
const FLOOR_HIGHER: f32 = 90.0;
/// The game's word for gold (the text 1004, `0x3EC`), which a line of gold shows after its
/// amount ([`Says::gold`]).
const GOLD_WORD: &str = "1004";

/// How much higher a pick-up's line starts over a picker on the floor `floor` (0 the ground, 1 a
/// building's ground floor, `k` its floor `k`; docs/re/ai.md, "The lines over the creatures"):
/// [`FLOOR_HIGHER`] for each floor where it is above 1, nothing on the ground or the floor 1.
pub(crate) fn floor_higher(floor: u8) -> f32 {
    if floor > 1 {
        FLOOR_HIGHER * f32::from(floor)
    } else {
        0.0
    }
}
/// The font 1's size, as the game's other texts of it take it (`foe_panel`).
const FONT_SIZE: f32 = 19.5;
/// The height of the font's capitals at [`FONT_SIZE`], in the interface's pixels, the share of
/// its size that the damage's numbers' capitals take (`fight`): a line's box in the layout is its
/// text's width and this height, 2 pixels larger each way (`0x41E590`).
const CAP: f32 = 13.5;

/// The game's texts, by their ids.
#[derive(Resource, Default)]
pub struct Texts(HashMap<u32, String>);

impl Texts {
    /// The texts of `assets`, none where they cannot be read.
    pub fn read(assets: &Path) -> Self {
        let path = assets.join(text::GLOBAL);
        match files::read_to_string(&path) {
            Ok(ftl) => Self(parse(&ftl)),
            Err(e) => {
                warn!("no lines over the creatures: {}: {e}", path.display());
                Self::default()
            }
        }
    }

    /// The texts of a Fluent file as the converter writes it.
    #[cfg(test)]
    pub fn of(ftl: &str) -> Self {
        Self(parse(ftl))
    }

    /// The text of the id `id`, its name's hash (`opensacred_data::text::sacred_hash`).
    pub fn id(&self, id: u32) -> Option<&str> {
        self.0.get(&id).map(String::as_str)
    }

    /// The text named `name`.
    pub fn named(&self, name: &str) -> Option<&str> {
        self.0
            .get(&text::sacred_hash(name.as_bytes()))
            .map(String::as_str)
    }
}

/// The messages `id-N = text` of a Fluent file as the converter writes it
/// (`opensacred_convert::text::pattern`), their string literals (`{" "}`, which keep the spaces
/// at a line's ends, the braces and an empty line) undone, and a message's continued lines
/// (`\n    `) joined by their line breaks (#1030).
fn parse(ftl: &str) -> HashMap<u32, String> {
    let mut texts = HashMap::new();
    let mut current: Option<(u32, String)> = None;
    for line in ftl.lines() {
        if let Some(continued) = line.strip_prefix("    ")
            && let Some((_, text)) = current.as_mut()
        {
            text.push('\n');
            text.push_str(&unquote(continued));
            continue;
        }
        texts.extend(current.take());
        current = line
            .strip_prefix("id-")
            .and_then(|rest| rest.split_once(" = "))
            .and_then(|(id, value)| Some((id.parse().ok()?, unquote(value))));
    }
    texts.extend(current);
    texts
}

/// A line of a Fluent pattern with its string literals (`{"…"}`) undone.
fn unquote(value: &str) -> String {
    let mut text = String::new();
    let mut rest = value;
    while let Some(start) = rest.find("{\"") {
        text.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("\"}") else {
            break;
        };
        text.push_str(&after[..end]);
        rest = &after[end + 2..];
    }
    text.push_str(rest);
    text
}

/// The lines a creature shows over itself, in the order they came: each its text, its colour,
/// how much higher it starts, how long it still shows, and its label once it has one. Lines in
/// their place take their labels away ([`replaced`]); [`Says::push`] adds one after them.
#[derive(Component, Clone, Debug)]
pub struct Says {
    lines: Vec<Said>,
}

/// One of a creature's lines.
#[derive(Clone, Debug)]
struct Said {
    line: Line,
    color: Color,
    /// How much higher than [`ABOVE`] it starts, in the original's pixels at the zoom 1.
    higher: f32,
    left: f32,
    label: Option<Entity>,
}

/// A line's text: one of the game's texts by its name, or a text of its own (a number).
#[derive(Clone, Debug)]
enum Line {
    Named(String),
    Own(String),
}

impl Says {
    /// The line of the text named `name`, in `color`.
    pub fn new(name: impl Into<String>, color: Color) -> Self {
        Self::of(Line::Named(name.into()), color)
    }

    /// The line of `text` itself, in `color`: the Daemon's form's countdown (`0x5635BB`), an
    /// item's name.
    pub fn own(text: impl Into<String>, color: Color) -> Self {
        Self::of(Line::Own(text.into()), color)
    }

    /// The line of `amount` and the game's word for gold that `texts` holds, in `color`,
    /// [`GOLD_HIGHER`] higher: a reward's gold (`0x48DA40`) or a pile picked up (`0x558080`).
    pub fn gold(amount: i64, texts: Option<&Texts>, color: Color) -> Self {
        let word = texts
            .and_then(|texts| texts.named(GOLD_WORD))
            .unwrap_or_default();
        Self::own(format!("{amount} {word}").trim_end().to_owned(), color).higher(GOLD_HIGHER)
    }

    fn of(line: Line, color: Color) -> Self {
        Self {
            lines: vec![Said {
                line,
                color,
                higher: 0.0,
                left: SHOWS,
                label: None,
            }],
        }
    }

    /// Its lines starting `by` higher still, in the original's pixels at the zoom 1:
    /// [`GOLD_HIGHER`], [`UNWORDED_HIGHER`] or a floor's ([`floor_higher`]).
    pub fn higher(mut self, by: f32) -> Self {
        for said in &mut self.lines {
            said.higher += by;
        }
        self
    }

    /// Its lines, in order: each its text or its text's name, how much higher it starts and its
    /// colour.
    #[cfg(test)]
    pub(crate) fn shown(&self) -> Vec<(String, f32, Color)> {
        self.lines
            .iter()
            .map(|said| (said.line.name().to_owned(), said.higher, said.color))
            .collect()
    }

    /// Adds the lines of `after` after those it shows.
    pub fn push(&mut self, after: Says) {
        self.lines.extend(after.lines);
    }

    /// Shows `says` over `entity` after the lines it shows already, or alone.
    pub fn add(commands: &mut Commands, entity: Entity, says: Says) {
        commands
            .entity(entity)
            .queue(
                move |mut entity: EntityWorldMut| match entity.get_mut::<Says>() {
                    Some(mut shown) => shown.push(says),
                    None => {
                        entity.insert(says);
                    }
                },
            );
    }
}

/// A line's label goes with it, at its end or as others take its place.
fn replaced(replaced: On<Discard<Says>>, mut commands: Commands, speakers: Query<&Says>) {
    if let Ok(says) = speakers.get(replaced.entity) {
        for label in says.lines.iter().filter_map(|said| said.label) {
            commands.entity(label).try_despawn();
        }
    }
}

impl Line {
    /// The text's name, or the text itself.
    fn name(&self) -> &str {
        match self {
            Self::Named(text) | Self::Own(text) => text,
        }
    }
}

/// Where a line that has shown `shown` of its [`SHOWS`] seconds stands above its place, and its
/// colour's share left: it rises [`RISES`] pixels a second and fades evenly.
fn run(shown: f32) -> (f32, f32) {
    (RISES * shown, (1.0 - shown / SHOWS).clamp(0.0, 1.0))
}

/// The floating labels gathered in a frame by [`show`] and `fight::rise`, laid out
/// together in one screen layout by [`lay_out`] (`0x60E8A0`, `cLabelLayout`, #5838).
#[derive(Resource, Default)]
pub(crate) struct Floating {
    /// Each measured label's remaining seconds, its UI node entity and its desired box in UI
    /// pixels.
    wanted: Vec<(f32, Entity, Rect)>,
}

impl Floating {
    /// Adds a measured label with `left` seconds remaining and its desired UI box `rect`.
    pub(crate) fn push(&mut self, left: f32, label: Entity, rect: Rect) {
        self.wanted.push((left, label, rect));
    }
}

/// Lays `wanted` out together, older first (least time remaining), through
/// [`crate::labels::lay_out_in`] (`0x60E8A0`, `cLabelLayout`), reporting each label's placed box
/// (or none where no free place is found) to `place`.
pub(crate) fn place_labels(
    wanted: &mut [(f32, Entity, Rect)],
    mut place: impl FnMut(Entity, Option<Rect>),
) {
    if wanted.is_empty() {
        return;
    }
    // Older first, as the engine's texts take their slots in turn.
    wanted.sort_by(|a, b| a.0.total_cmp(&b.0));
    let corners: Vec<Vec2> = wanted.iter().map(|(_, _, rect)| rect.min).collect();
    let sizes: Vec<Vec2> = wanted.iter().map(|(_, _, rect)| rect.size()).collect();
    let order: Vec<usize> = (0..wanted.len()).collect();
    let laid = crate::labels::lay_out_in(&order, &corners, &sizes);
    for (&(_, label, _), laid) in wanted.iter().zip(laid) {
        place(label, laid);
    }
}

/// Lays every floating line and damage number gathered in [`Floating`] out together in one pass
/// (`0x60E8A0`, `cLabelLayout`, #5838).
pub(crate) fn lay_out(
    mut floating: ResMut<Floating>,
    mut nodes: Query<(&mut Node, &mut Visibility)>,
) {
    let mut wanted = std::mem::take(&mut floating.wanted);
    place_labels(&mut wanted, |label, laid| {
        let Ok((mut node, mut visibility)) = nodes.get_mut(label) else {
            return;
        };
        match laid {
            Some(rect) => {
                // The text within its box's margin of a pixel.
                node.left = Val::Px(rect.min.x + 1.0);
                node.top = Val::Px(rect.min.y);
                visibility.set_if_neq(Visibility::Inherited);
            }
            None => {
                visibility.set_if_neq(Visibility::Hidden);
            }
        }
    });
}

/// Shows each creature's lines over it, following it on the screen, each rising and fading until
/// its time is out, on the real time, the world paused or not (`0x41E520`): each at its own start,
/// gathered into [`Floating`] so [`lay_out`] lays lines and damage numbers out together by the
/// labels' search, older first (`0x60E8A0`, `0x6620F0`, #5838), a line hidden until its text is
/// measured and where the search finds no place for it.
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn show(
    mut commands: Commands,
    time: Res<Time<Real>>,
    texts: Option<Res<Texts>>,
    assets: Res<AssetServer>,
    cameras: Query<(&Camera, &GlobalTransform), crate::iso::Eye>,
    ui_scale: Res<UiScale>,
    mut speakers: Query<(Entity, &GlobalTransform, &mut Says)>,
    mut nodes: Query<(&mut Node, &mut TextColor, &mut Visibility, &ComputedNode)>,
    mut floating: Option<ResMut<Floating>>,
) {
    let Some((camera, view)) = cameras.iter().next() else {
        return;
    };
    // Each measured line's time left, its label and its box wanted.
    let mut wanted: Vec<(f32, Entity, Rect)> = Vec::new();
    for (entity, at, mut says) in &mut speakers {
        let text = |said: &Said| match &said.line {
            Line::Named(name) => texts
                .as_ref()
                .and_then(|texts| texts.named(name))
                .map(str::to_owned),
            Line::Own(text) => Some(text.clone()),
        };
        let delta = time.delta_secs();
        says.lines.retain_mut(|said| {
            said.left -= delta;
            let goes = said.left <= 0.0 || text(said).is_none();
            if goes && let Some(label) = said.label {
                commands.entity(label).try_despawn();
            }
            !goes
        });
        if says.lines.is_empty() {
            commands.entity(entity).remove::<Says>();
            continue;
        }
        // Its point on the ground of the height 0.
        let ground = at.translation().with_y(0.0);
        for said in &mut says.lines {
            let (risen, share) = run(SHOWS - said.left);
            let color = said.color.with_alpha(said.color.alpha() * share);
            let Some((label, (_, mut shown, mut visibility, computed))) = said
                .label
                .and_then(|label| nodes.get_mut(label).ok().map(|found| (label, found)))
            else {
                let label = commands
                    .spawn(label(
                        text(said).unwrap_or_default(),
                        color,
                        assets.load_tracked(FONT),
                    ))
                    .id();
                debug!("lines: {entity} says {}", said.line.name());
                said.label = Some(label);
                continue;
            };
            shown.0 = color;
            // Its start moved right and up from its point as the original's at the zoom 1, which
            // the view's zoom scales with the world, its rise not.
            let start = ground
                + crate::iso::right() * (RIGHT / crate::iso::PIXELS_PER_UNIT)
                + crate::iso::up() * ((ABOVE + said.higher) / crate::iso::PIXELS_PER_UNIT);
            let width = computed.size().x * computed.inverse_scale_factor();
            let Ok(point) = camera.world_to_viewport(view, start) else {
                visibility.set_if_neq(Visibility::Hidden);
                continue;
            };
            if width <= 0.0 {
                continue;
            }
            // The window's pixels in the interface's, which `UiScale` scales (`hud::scale`).
            let point = point / ui_scale.0;
            let size = Vec2::new(width, CAP) + 2.0;
            let corner = line_corner(point, size, risen);
            wanted.push((said.left, label, Rect::from_corners(corner, corner + size)));
        }
    }
    if let Some(floating) = floating.as_deref_mut() {
        floating.wanted.extend(wanted);
    } else {
        place_labels(&mut wanted, |label, laid| {
            let Ok((mut node, _, mut visibility, _)) = nodes.get_mut(label) else {
                return;
            };
            match laid {
                Some(rect) => {
                    // The text within its box's margin of a pixel.
                    node.left = Val::Px(rect.min.x + 1.0);
                    node.top = Val::Px(rect.min.y);
                    visibility.set_if_neq(Visibility::Inherited);
                }
                None => {
                    visibility.set_if_neq(Visibility::Hidden);
                }
            }
        });
    }
}

/// The upper left corner of the box of `size` of a line whose start is at `point`, in the
/// interface's pixels, risen `risen`: its middle under the start, its top risen from it.
fn line_corner(point: Vec2, size: Vec2, risen: f32) -> Vec2 {
    Vec2::new(point.x - size.x / 2.0, point.y - risen)
}

/// A line's label, hidden until [`show`] measures and places it. It takes no pointer: the
/// original draws the lines with the world, out of the interface's manager's windows that take
/// the cursor (`0x75AA90`), so the cursor and a click read what lies under a line (#1602).
fn label(text: String, color: Color, font: Handle<Font>) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            ..default()
        },
        Visibility::Hidden,
        Text::new(text),
        TextFont {
            font: font.into(),
            font_size: FontSize::Px(FONT_SIZE),
            ..default()
        },
        TextColor(color),
        TextLayout::justify(Justify::Center),
        Pickable::IGNORE,
        DespawnOnExit(AppState::InGame),
    )
}

/// The lines over the creatures.
pub struct LinesPlugin;

impl Plugin for LinesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Floating>()
            .add_systems(
                Update,
                (
                    show.after(crate::npcs::Updated).in_set(Step::Npcs),
                    lay_out.after(Step::Npcs),
                ),
            )
            .add_observer(replaced);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_reads_back_with_its_spaces() {
        let texts = parse(
            "# a comment\n\nid-49 = Seraphim\nid-50 = {\" \"}two {\"{\"}words{\"  \"}\nnot a message\n\
             id-51 = first\n    {\"\"}\n    {\" \"}third\n",
        );
        assert_eq!(texts.get(&49).map(String::as_str), Some("Seraphim"));
        assert_eq!(texts.get(&50).map(String::as_str), Some(" two {words  "));
        assert_eq!(texts.get(&51).map(String::as_str), Some("first\n\n third"));
        assert_eq!(texts.len(), 3);
        let texts = Texts(texts);
        assert_eq!(texts.named("1"), Some("Seraphim"));
    }

    #[test]
    fn a_line_rises_25_pixels_a_second_and_fades_evenly_over_3_s() {
        assert_eq!(run(0.0), (0.0, 1.0));
        let (risen, share) = run(1.5);
        assert!((risen - 37.5).abs() < 1e-4 && (share - 0.5).abs() < 1e-6);
        assert_eq!(run(SHOWS).1, 0.0);
        assert_eq!(run(4.0).1, 0.0);
    }

    #[test]
    fn a_rewards_gold_line_starts_over_its_experience_line_and_a_line_that_touches_is_moved_off() {
        // docs/re/ai.md, "The lines over the creatures", "Where it starts", "Several lines at
        // once": the gold's line starts 20 over the experience's at the zoom 1 and 40 at the zoom
        // 0.5, its start divided by the zoom, and both stand at their starts; at the zoom 2 they
        // start 10 apart and touch, and the later is moved off, so that they stand 16 apart.
        let size = Vec2::new(60.0, CAP) + 2.0;
        let start = Vec2::new(500.0, 300.0);
        let experience = line_corner(start, size, 0.0);
        let gold_at = |zoom: f32| line_corner(start - Vec2::Y * GOLD_HIGHER / zoom, size, 0.0);
        for zoom in [1.0, 0.5] {
            let gold = gold_at(zoom);
            let laid = crate::labels::lay_out_in(&[0, 1], &[gold, experience], &[size; 2]);
            let laid: Vec<_> = laid.iter().map(|rect| rect.map(|rect| rect.min)).collect();
            assert_eq!(laid, [Some(gold), Some(experience)], "{zoom}");
        }
        let gold = gold_at(2.0);
        let laid = crate::labels::lay_out_in(&[0, 1], &[gold, experience], &[size; 2]);
        assert_eq!(laid[0].map(|rect| rect.min), Some(gold));
        assert_eq!(laid[1].map(|rect| rect.min.y - gold.y), Some(16.0));
        // A line's middle stands under its start, its top risen from it.
        assert_eq!(line_corner(start, size, 25.0), Vec2::new(469.0, 275.0));
    }

    /// A pick-up's line starts `90·n` higher on a floor `n` above 1, and no higher on the ground
    /// or the floor 1 (docs/re/ai.md, "The lines over the creatures", "Where it starts").
    #[test]
    fn a_pick_ups_line_starts_90_higher_for_each_floor_above_the_first() {
        let raised: Vec<f32> = (0..4).map(floor_higher).collect();
        assert_eq!(raised, [0.0, 0.0, 180.0, 270.0]);
        let gold = Says::gold(250, None, Color::WHITE).higher(floor_higher(2));
        assert_eq!(gold.shown(), [("250".to_owned(), 200.0, Color::WHITE)]);
    }

    #[test]
    fn a_line_takes_no_pointer() {
        let mut world = World::new();
        let line = world
            .spawn(label("+12".into(), Color::WHITE, Handle::default()))
            .id();
        let pickable = world.get::<Pickable>(line).copied();
        assert!(pickable.is_some_and(|p| !p.is_hoverable && !p.should_block_lower));
    }

    #[test]
    fn a_line_and_a_damage_number_gathered_together_are_laid_out_without_overlapping() {
        let mut app = App::new();
        app.init_resource::<Floating>().add_systems(Update, lay_out);
        let size = Vec2::new(60.0, CAP) + 2.0;
        let rect = Rect::from_corners(Vec2::new(400.0, 260.0), Vec2::new(400.0, 260.0) + size);
        let older = app
            .world_mut()
            .spawn((Node::default(), Visibility::Hidden))
            .id();
        let newer = app
            .world_mut()
            .spawn((Node::default(), Visibility::Hidden))
            .id();
        {
            let mut floating = app.world_mut().resource_mut::<Floating>();
            floating.push(2.5, newer, rect);
            floating.push(1.5, older, rect);
        }
        app.update();
        let placed = |entity| {
            let node = app.world().get::<Node>(entity).unwrap();
            let vis = *app.world().get::<Visibility>(entity).unwrap();
            let (Val::Px(x), Val::Px(y)) = (node.left, node.top) else {
                panic!("expected pixel coordinates");
            };
            assert_eq!(vis, Visibility::Inherited);
            Rect::from_corners(Vec2::new(x - 1.0, y), Vec2::new(x - 1.0, y) + size)
        };
        let older_rect = placed(older);
        let newer_rect = placed(newer);
        assert_eq!(older_rect, rect);
        assert!(older_rect.intersect(newer_rect).is_empty());
        assert!(app.world().resource::<Floating>().wanted.is_empty());
    }
}
