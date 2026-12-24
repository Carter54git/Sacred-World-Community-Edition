//! The interface's tree for the tools (docs/10 §8): its windows and controls named as the
//! original's driver's `ui` names the original's ([`UiName`], docs/03 §3.8), the command `ui`'s
//! list of them ([`list`]) and its click on one ([`press`]), and `ui dump`'s record of every node
//! shown ([`dump`]).

use bevy::prelude::*;
use bevy::text::{RemSize, TextLayoutInfo};
use bevy::ui::{CalculatedClip, ComputedStackIndex, UiGlobalTransform, UiTargetCamera};
use bevy::window::PrimaryWindow;
use serde_json::{Value, json};

use crate::sent_input::{self, Pending};
use crate::{bar, ui_layers};

/// The windows that the interface names, by the names of [`UiName`]: the windows that `events`
/// tells shown and hidden and the coverage counts (#5759); a window named apart from these is
/// told, and not counted.
pub const WINDOWS: [&str; 7] = [
    CHOICE, MAIN_MENU, EQUIPMENT, INVENTORY, PORTRAITS, STATISTICS, TASKBAR,
];

/// The choice of the hero (`choice`).
pub const CHOICE: &str = "UI_CHARACTER";

/// The main menu (`menu`).
pub const MAIN_MENU: &str = "UI_MAINMENU";

/// The equipment's window (`inventory`).
pub const EQUIPMENT: &str = "UI_WND_EQUIPMENT";

/// The inventory's window (`inventory`).
pub const INVENTORY: &str = "UI_WND_INVENTORY";

/// The portraits' column at the right edge (`bar`).
pub const PORTRAITS: &str = "UI_WND_MERC";

/// The statistics' window (`statistics`).
pub const STATISTICS: &str = "UI_WND_STATS_CHAR";

/// The bar along the bottom (`bar`).
pub const TASKBAR: &str = "UI_WND_TASKBAR";

/// The name of a window or a control of the interface: the original's where its driver's `ui`
/// names one (`UI_WND_TASKBAR`, `UI_TB_INVENTORY`), else the game's own in lower case; and the
/// second name that the driver gives a control whose name several share (`pedestal0`). A named
/// node with no named node above it is a window.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct UiName {
    pub name: &'static str,
    pub alias: Option<&'static str>,
}

impl UiName {
    /// A name with no second name.
    pub const fn new(name: &'static str) -> Self {
        Self { name, alias: None }
    }

    /// A name and its second name.
    pub const fn aliased(name: &'static str, alias: &'static str) -> Self {
        Self {
            name,
            alias: Some(alias),
        }
    }

    /// Whether `wanted` is its name or its second name, in any case.
    fn is(&self, wanted: &str) -> bool {
        self.name.eq_ignore_ascii_case(wanted)
            || self
                .alias
                .is_some_and(|alias| alias.eq_ignore_ascii_case(wanted))
    }
}

/// A node shown, as the tools see it.
#[derive(Debug, PartialEq)]
struct Shown {
    /// Its name, where it has one.
    name: Option<UiName>,
    /// The names of the named nodes above it, the window's first.
    above: Vec<UiName>,
    /// The nodes above it, all of them: Bevy's layout rounds a node's place within its parent to a
    /// whole pixel, so that its edges stand within half a pixel a level of where they would.
    level: usize,
    /// What it draws ([`kind`]).
    kind: &'static str,
    /// Its rectangle, in physical pixels.
    rect: Rect,
    /// The physical pixels' size in the interface's, the original's screen's (`ComputedNode`'s
    /// inverse scale factor).
    inverse: f32,
    /// Its place in the order the interface draws in, from the back (`ComputedStackIndex`).
    depth: u32,
    /// What its ancestors' clipping leaves of the window, in physical pixels, none where nothing
    /// clips it.
    clip: Option<Rect>,
    /// Whether a click picks it (Bevy's picking: a node without `Pickable` does).
    picks: bool,
    /// Its text's font size, in physical pixels.
    font: Option<f32>,
    /// Its text's laid-out size, in physical pixels.
    text: Option<Vec2>,
}

impl Shown {
    /// Where a click picks it: its rectangle within its clip, none where it takes no click.
    fn area(&self) -> Option<Rect> {
        self.picks.then(|| match self.clip {
            Some(clip) => self.rect.intersect(clip),
            None => self.rect,
        })
    }

    /// Its window's name: its own where no named node stands above it.
    fn window(&self) -> Option<&'static str> {
        self.above
            .first()
            .or(self.name.as_ref())
            .map(|name| name.name)
    }
}

/// The world's rectangle that a clip's local rectangle covers.
fn clip_rect(clip: &CalculatedClip) -> Option<Rect> {
    let mut covered: Option<Rect> = None;
    for part in clip.rects()? {
        let to_world = part.world_to_clip_local.inverse();
        let corners = [
            part.rect.min,
            part.rect.max,
            Vec2::new(part.rect.min.x, part.rect.max.y),
            Vec2::new(part.rect.max.x, part.rect.min.y),
        ]
        .map(|corner| to_world.transform_point2(corner));
        let rect = corners
            .iter()
            .fold(Rect::from_corners(corners[0], corners[0]), |rect, &at| {
                rect.union_point(at)
            });
        covered = Some(covered.map_or(rect, |covered| covered.intersect(rect)));
    }
    covered
}

/// What a node draws: a `text`, an `image`, a `material` that draws at the window's pixels
/// (`ui_layers::Native`), a `picture` of `ui_layers`' bands, the images that it assembles shown
/// in the window, a `fill` of a colour or a border, or nothing of its own, a plain `node`.
fn kind(node: EntityRef, computed: &ComputedNode) -> &'static str {
    let border = computed.border.min_inset.max_element() > 0.0
        || computed.border.max_inset.max_element() > 0.0;
    let bordered = border
        && node.get::<BorderColor>().is_some_and(|colour| {
            [colour.top, colour.right, colour.bottom, colour.left]
                .iter()
                .any(|side| !side.is_fully_transparent())
        });
    let filled = node
        .get::<BackgroundColor>()
        .is_some_and(|colour| !colour.0.is_fully_transparent());
    if node.contains::<Text>() {
        "text"
    } else if node.contains::<ImageNode>() {
        "image"
    } else if node.contains::<ui_layers::Native>() {
        "material"
    } else if node.contains::<ui_layers::Composite>() {
        "picture"
    } else if filled || bordered {
        "fill"
    } else {
        "node"
    }
}

/// Every node shown in the window, its window's and each parent's before its children, the
/// interface's roots in the order it draws them. The roots under a camera of their own are left
/// out: the mirrors that `ui_layers` lays out at the original's pixels, of nodes listed already.
fn shown(world: &mut World) -> Vec<Shown> {
    let rem = RemSize(world.get_resource::<RemSize>().map_or(20.0, |rem| rem.0));
    let viewport = {
        let mut windows = world.query_filtered::<&Window, With<PrimaryWindow>>();
        windows
            .iter(world)
            .next()
            .map_or(Vec2::ZERO, |window| window.size())
    };
    let mut roots: Vec<(u32, Entity)> = {
        let mut nodes = world
            .query_filtered::<(Entity, Option<&ChildOf>), (With<Node>, Without<UiTargetCamera>)>();
        let all: Vec<(Entity, Option<Entity>)> = nodes
            .iter(world)
            .map(|(entity, parent)| (entity, parent.map(ChildOf::parent)))
            .collect();
        all.into_iter()
            .filter(|&(_, parent)| parent.is_none_or(|parent| world.get::<Node>(parent).is_none()))
            .map(|(entity, _)| {
                let depth = world.get::<ComputedStackIndex>(entity).map_or(0, |d| d.0);
                (depth, entity)
            })
            .collect()
    };
    roots.sort_unstable();
    let mut found = Vec::new();
    let mut stack: Vec<(Entity, Vec<UiName>, usize)> = roots
        .into_iter()
        .rev()
        .map(|(_, entity)| (entity, Vec::new(), 0))
        .collect();
    while let Some((entity, above, level)) = stack.pop() {
        let node = world.entity(entity);
        if node
            .get::<InheritedVisibility>()
            .is_some_and(|visible| !visible.get())
        {
            continue;
        }
        let name = node.get::<UiName>().copied();
        let clip = node.get::<CalculatedClip>();
        if clip.is_some_and(CalculatedClip::is_fully_clipped) {
            continue;
        }
        if let (Some(computed), Some(transform)) =
            (node.get::<ComputedNode>(), node.get::<UiGlobalTransform>())
            && computed.size.x > 0.0
            && computed.size.y > 0.0
        {
            let centre = transform.affine().translation;
            let kind = kind(node, computed);
            let physical = 1.0 / computed.inverse_scale_factor.max(f32::EPSILON);
            found.push(Shown {
                name,
                above: above.clone(),
                level,
                kind,
                rect: Rect::from_center_size(centre, computed.size),
                inverse: computed.inverse_scale_factor,
                depth: node.get::<ComputedStackIndex>().map_or(0, |d| d.0),
                clip: clip.and_then(clip_rect),
                picks: node
                    .get::<Pickable>()
                    .is_none_or(|pickable| pickable.is_hoverable),
                font: node
                    .get::<TextFont>()
                    .filter(|_| node.contains::<Text>())
                    .map(|font| font.font_size.eval(viewport, rem) * physical),
                text: node.get::<TextLayoutInfo>().map(|layout| layout.size),
            });
        }
        let mut below = above;
        below.extend(name);
        if let Some(children) = node.get::<Children>() {
            for child in children.iter().rev() {
                stack.push((child, below.clone(), level + 1));
            }
        }
    }
    found
}

/// A rectangle as `x,y wxh`, rounded to whole pixels.
fn whole(rect: Rect) -> String {
    // Adding 0 turns a −0 that rounding leaves into 0.
    let round = |value: f32| value.round() + 0.0;
    let size = rect.size();
    format!(
        "{},{} {}x{}",
        round(rect.min.x),
        round(rect.min.y),
        round(size.x),
        round(size.y)
    )
}

/// The command `ui`'s lines: each named node shown under the named node above it, with what it
/// draws and its rectangle in the pixels of the original's screen, [`bar::SCREEN`] centred in the
/// window as the interface lays it, as the original's driver lists its windows and controls.
pub fn list(world: &mut World) -> Vec<String> {
    let width = {
        let mut windows = world.query_filtered::<&Window, With<PrimaryWindow>>();
        windows
            .iter(world)
            .next()
            .map(|window| window.width() * window.scale_factor())
    };
    let lines: Vec<String> = shown(world)
        .into_iter()
        .filter_map(|node| {
            let name = node.name?;
            let alias = name
                .alias
                .map_or_else(String::new, |alias| format!(" ({alias})"));
            // The original's screen's left edge in the window, in the interface's pixels.
            let left = width.map_or(0.0, |width| (width * node.inverse - bar::SCREEN.x) / 2.0);
            let left = Vec2::new(left, 0.0);
            let rect = Rect::from_corners(
                node.rect.min * node.inverse - left,
                node.rect.max * node.inverse - left,
            );
            Some(format!(
                "{}{}{alias} {} {}",
                "  ".repeat(node.above.len()),
                name.name,
                node.kind,
                whole(rect)
            ))
        })
        .collect();
    if lines.is_empty() {
        vec!["no window shown".to_owned()]
    } else {
        lines
    }
}

/// A click of `button` in the middle of the control named or second-named `control` shown within a
/// node named `window` (either in any case), the last such where several are, as the original's
/// driver finds one, sent as the player's click (`sent_input::click`); its line, or why there is
/// none.
pub fn press(
    world: &mut World,
    window: &str,
    control: &str,
    button: MouseButton,
) -> Result<String, String> {
    let found = shown(world)
        .into_iter()
        .rev()
        .find(|node| {
            node.name.is_some_and(|name| name.is(control))
                && node.above.iter().any(|name| name.is(window))
        })
        .ok_or_else(|| {
            format!("no control {control} shown within a window {window} (ui lists them)")
        })?;
    let (entity, scale) = {
        let mut windows = world.query_filtered::<(Entity, &Window), With<PrimaryWindow>>();
        let (entity, shown) = windows.iter(world).next().ok_or("no window")?;
        (entity, shown.scale_factor())
    };
    let at = found.rect.center() / scale;
    world
        .get_resource_mut::<Pending>()
        .ok_or("no input sent")?
        .0
        .extend(sent_input::click(entity, at, button, 2));
    Ok(format!(
        "pressed {} {} at {:.0},{:.0}",
        window,
        found.name.map_or(control, |name| name.name),
        at.x,
        at.y
    ))
}

/// A rectangle as JSON, `[x, y, width, height]` to a hundredth of a pixel.
fn rect_json(rect: Rect) -> Value {
    let round = |value: f32| (value * 100.0).round() / 100.0;
    let size = rect.size();
    json!([
        round(rect.min.x),
        round(rect.min.y),
        round(size.x),
        round(size.y)
    ])
}

/// The command `ui dump`'s lines: every node shown, a JSON object a line, in the order the
/// interface's tree holds them, with its name, its second name and its window's (none where it has
/// none), the nodes above it, what it draws, its rectangle in physical pixels, its place in the
/// order of drawing, its clip and the area where a click picks it, its text's font size and
/// laid-out size.
pub fn dump(world: &mut World) -> Vec<String> {
    shown(world)
        .into_iter()
        .map(|node| {
            json!({
                "name": node.name.map(|name| name.name),
                "alias": node.name.and_then(|name| name.alias),
                "window": node.window(),
                "level": node.level,
                "kind": node.kind,
                "rect": rect_json(node.rect),
                "depth": node.depth,
                "clip": node.clip.map(rect_json),
                "area": node.area().map(rect_json),
                "font": node.font,
                "text": node.text.map(|size| [size.x, size.y]),
            })
            .to_string()
        })
        .collect()
}

#[cfg(test)]
mod tests;
