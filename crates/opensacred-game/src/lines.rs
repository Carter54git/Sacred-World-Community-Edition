//! The lines over the creatures (#270): a line of the game's texts that a creature shows over
//! itself, rising and fading, in a colour, as the original's experience, rewards' gold, children
//! and the Daemon's onlookers do (the engine's event of type 6; docs/re/ai.md, "The townsfolk",
//! "The lines over the creatures"). The texts come from `text/en-US/global.ftl` by name
//! (`opensacred_data::text`).

use std::collections::HashMap;
use std::path::Path;

use bevy::prelude::*;
use opensacred_data::text;

use crate::files;
use crate::frame::Step;
use crate::game::{AppState, FONT};

/// How long a line shows, in seconds of the real time, fading evenly from its colour to nothing
/// (docs/decisions/interface.md, "Lines over the creatures fade by the time").
const SHOWS: f32 = 3.0;
/// How far right of a creature's point on the ground of the height 0 a line starts and how high
/// over it, in the original's pixels at the zoom 1, which the zoom scales (`0x6190B5`), and how
/// fast it rises, in pixels of the screen a second, which it does not (the slot's `0x41E4D0`, its
/// draw `0x41E590`; docs/re/ai.md, "The lines over the creatures"). The interface's pixels are
/// the original's (`hud::scale`).
const RIGHT: f32 = 20.0;
const ABOVE: f32 = 120.0;
const RISES: f32 = 25.0;
/// The font 1's size, as the game's other texts of it take it (`foe_panel`).
const FONT_SIZE: f32 = 19.5;
/// How wide a line's box is, in logical pixels, centred over the creature.
const WIDTH: f32 = 320.0;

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

/// The lines a creature shows over itself, one under another in the order they came (the gold's
/// and the experience's of a reward, seen 2026-10-28, #1386): each its text, its colour, how long
/// it still shows, and its label once it has one. Lines in their place take their labels away
/// ([`replaced`]); [`Says::push`] adds one under them.
#[derive(Component, Clone, Debug)]
pub struct Says {
    lines: Vec<Said>,
}

/// One of a creature's lines.
#[derive(Clone, Debug)]
struct Said {
    line: Line,
    color: Color,
    left: f32,
    label: Option<Entity>,
    higher: f32,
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

    /// The line of `text` itself, in `color`: the Daemon's form's countdown (`0x5635BB`).
    pub fn own(text: impl Into<String>, color: Color) -> Self {
        Self::of(Line::Own(text.into()), color)
    }

    fn of(line: Line, color: Color) -> Self {
        Self {
            lines: vec![Said {
                line,
                color,
                left: SHOWS,
                label: None,
                higher: 0.0,
            }],
        }
    }

    /// Adds the lines of `under` under those it shows.
    pub fn push(&mut self, under: Says) {
        self.lines.extend(under.lines);
    }

    /// Shows `says` over `entity` under the lines it shows already, or alone.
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

/// How far each line shows under the one before, in logical pixels.
const LINE_HEIGHT: f32 = 20.0;

/// Where a line that has shown `shown` of its [`SHOWS`] seconds stands above its place, and its
/// colour's share left: it rises [`RISES`] pixels a second and fades evenly.
fn run(shown: f32) -> (f32, f32) {
    (RISES * shown, (1.0 - shown / SHOWS).clamp(0.0, 1.0))
}

/// Shows each creature's lines over it, following it on the screen, each rising and fading until
/// its time is out, on the real time, the world paused or not (`0x41E520`).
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
    mut nodes: Query<(&mut Node, &mut TextColor)>,
) {
    let Some((camera, view)) = cameras.iter().next() else {
        return;
    };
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
        // Its point on the ground of the height 0, moved right and up as the original's at the
        // zoom 1, which the view's zoom scales with the world.
        let ground = at.translation().with_y(0.0);
        let start = ground
            + crate::iso::right() * (RIGHT / crate::iso::PIXELS_PER_UNIT)
            + crate::iso::up() * (ABOVE / crate::iso::PIXELS_PER_UNIT);
        let Ok(point) = camera.world_to_viewport(view, start) else {
            continue;
        };
        // The window's pixels in the interface's, which `UiScale` scales (`hud::scale`).
        let point = point / ui_scale.0;
        let mut top = point.y;
        // Not followed (#5559): the gold's word stands 20 higher; an event of no text (−1) 80
        // higher with no word; one of `+0x1C` n above 1 90·n higher.
        for said in &mut says.lines {
            let (risen, share) = run(SHOWS - said.left);
            let (left, at_top) = (Val::Px(point.x - WIDTH / 2.0), Val::Px(top - said.higher - risen));
            top += LINE_HEIGHT;
            let color = said.color.with_alpha(said.color.alpha() * share);
            match said.label.map(|label| nodes.get_mut(label)) {
                Some(Ok((mut node, mut shown))) => {
                    node.left = left;
                    node.top = at_top;
                    shown.0 = color;
                }
                _ => {
                    let label = commands
                        .spawn(label(
                            text(said).unwrap_or_default(),
                            color,
                            assets.load(FONT),
                            (left, at_top),
                        ))
                        .id();
                    debug!("lines: {entity} says {}", said.line.name());
                    said.label = Some(label);
                }
            }
        }
    }
}

/// A line's label, its box's corner at `(left, top)`. It takes no pointer: the original draws
/// the lines with the world, out of the interface's manager's windows that take the cursor
/// (`0x75AA90`), so the cursor and a click read what lies under a line (#1602).
fn label(text: String, color: Color, font: Handle<Font>, (left, top): (Val, Val)) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left,
            top,
            width: Val::Px(WIDTH),
            justify_content: JustifyContent::Center,
            ..default()
        },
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
        app.add_systems(Update, show.in_set(Step::Npcs))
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
    fn a_line_takes_no_pointer() {
        let mut world = World::new();
        let line = world
            .spawn(label(
                "+12".into(),
                Color::WHITE,
                Handle::default(),
                (Val::Px(0.0), Val::Px(0.0)),
            ))
            .id();
        let pickable = world.get::<Pickable>(line).copied();
        assert!(pickable.is_some_and(|p| !p.is_hoverable && !p.should_block_lower));
    }
}
