//! The stand of the animations (#5748): the bare game that it stands in ([`Stand`], #5763), with
//! no script, sector, music or interface, held still on a backdrop of its own, the hero hidden at
//! its centre; the subject on it ([`Subject`], #5764), a creature that plays one of its clips by
//! the stand's own clock, its animation player taken from its NPC's systems, holding the weapons
//! asked ([`unheld`], #5765); and a creature
//! type's clips listed from its model's file, each with its slots, its length and its motion's own
//! factor of speed ([`list`], [`Listing`]), which the command `stage list` prints with no game
//! played. A sheet lays the clip's frames at equal times into one picture ([`Sheet`], [`lay`],
//! #5749), and the clip's poses give its nodes' places at equal times ([`poses()`], #5750).
//! A class's hero stands on it as a creature of its type, by its weapon sets ([`hero`],
//! [`list_hero`], #5751).

use std::path::PathBuf;

use bevy::animation::graph::AnimationNodeIndex;
use bevy::gltf::Gltf;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::time::Real;
use serde_json::{Value, json};

use crate::cinema::Look;
use crate::daynight::Clock;
use crate::events::{Events, Kind};
use crate::frame::{Playing, Step};
use crate::game::{AppState, NewGame, Request};
use crate::hero::{Body, GameSpeed};
use crate::npcs::Npc;
use crate::pause::{Play, Still};
use crate::sectors::Shared;
use crate::{fight, models, motions, npcs, paths};

mod heroes;
mod poses;

pub use heroes::*;
pub use poses::*;

/// The stand's backdrop, the colour that the camera clears its frame to while it stands.
pub const BACKDROP: Color = Color::srgb(0.3, 0.3, 0.3);

/// The camera's zoom on the stand, the game's at its start.
pub const ZOOM: f32 = 1.0;

/// The hour of the stand's clock, noon, whose light stands still.
const NOON: u32 = 12;

/// The most frames that a sheet takes (`stage sheet`).
pub const MOST_FRAMES: u32 = 256;

/// The frames that a sheet's frame is rendered with its pose before it is captured: the pose set
/// on the first, shown on the next.
const POSE_FRAMES: u32 = 2;

/// The bare game that the stand stands in while it is played (#5763): its game's
/// [`NewGame::bare`], held by the pause, the backdrop's colour that it took the place of, and the
/// subject that it shows.
#[derive(Resource)]
pub struct Stand {
    /// The camera's clear colour before the stand's [`BACKDROP`], given back as the game ends.
    backdrop: Color,
    /// The subject shown, none before the first and after a clip missing.
    shown: Option<Shown>,
}

impl Stand {
    /// Whether the stand's subject is posed: its clip's pose set on a frame that has shown.
    fn posed(&self) -> bool {
        self.shown
            .as_ref()
            .and_then(|shown| shown.playing.as_ref())
            .is_some_and(|playing| playing.seeks > 1)
    }
}

/// Whether the stand has drawn what it was asked to show, which `wait staged` waits for: with no
/// subject asked next ([`Next`]) and no sheet being drawn ([`Sheet`]), its subject drawn up
/// ([`drawn_up`]); or no subject shown, none asked or its clip missing.
pub fn staged(world: &World) -> bool {
    !world.contains_resource::<Next>() && !world.contains_resource::<Sheet>() && drawn_up(world)
}

/// Whether the stand's subject is drawn: posed, the items that it holds attached
/// ([`npcs::Equipment`]) and the models about the hero drawn ([`crate::drawn::Drawn::ready`]),
/// its textures and pipelines among them; or no subject shown.
fn drawn_up(world: &World) -> bool {
    let Some(stand) = world.get_resource::<Stand>() else {
        return true;
    };
    let Some(shown) = &stand.shown else {
        return true;
    };
    stand.posed()
        && world
            .get::<npcs::Equipment>(shown.entity)
            .is_none_or(npcs::Equipment::is_empty)
        && world
            .get_resource::<crate::drawn::Drawn>()
            .is_some_and(crate::drawn::Drawn::ready)
}

/// What the stand shows (#5764).
#[derive(Clone, Debug, PartialEq)]
pub enum Subject {
    /// A creature at the stand's centre, peaceful and common, that no sector keeps.
    Creature {
        /// Its type.
        creature: u32,
        /// The clip that it plays, by its name in its model, none for the clip that it stands
        /// in.
        clip: Option<String>,
        /// The heading that it faces, in a placement's degrees (`npcs::heading`): 0 to the
        /// screen's right, 90 down.
        heading: f32,
        /// The weapons and the shields that it holds, by their types, as a `CreateNPC`'s items
        /// ([`npcs::Spawn::items`]), none for its type's own.
        items: Vec<u32>,
    },
}

/// The subject that the stand shows next, as `stage TYPE` asks it: as the bare game begins, or in
/// the place of the one that it shows.
#[derive(Resource, Clone, Debug)]
pub struct Next(pub Subject);

/// The subject on the stand.
struct Shown {
    /// What was asked.
    subject: Subject,
    /// Its root.
    entity: Entity,
    /// Its clip, once the stand plays it.
    playing: Option<Played>,
}

/// The clip that the stand plays on its subject's animation player, by its own clock.
struct Played {
    /// The animation player, which its NPC gave up ([`Npc::give_up_player`]).
    player: Entity,
    /// The clip's node in the player's graph, and the clip.
    node: AnimationNodeIndex,
    clip: AssetId<AnimationClip>,
    /// The clip's name in its model, empty where its model names it not.
    name: String,
    /// The clip's length in seconds.
    length: f32,
    /// The seconds of the clip played: the real time's, by the game's speed and the motion's own
    /// factor ([`motions::Factors::of`]).
    played: f32,
    /// The frames on which the stand set its pose, the first of which shows it.
    seeks: u32,
}

/// The game that the command `stage` starts: the class's hero in a bare game, at noon and at the
/// stand's [`ZOOM`].
pub fn bare_game() -> NewGame {
    NewGame {
        bare: true,
        time: Some(Clock::at(NOON, 0)),
        zoom: Some(ZOOM),
        ..default()
    }
}

/// Sets the stand up as its bare game begins: its backdrop, and the world held still by the
/// pause without its menu, as `pause on` holds it.
fn begin(
    mut commands: Commands,
    request: Res<Request>,
    mut clear: ResMut<ClearColor>,
    mut still: ResMut<Still>,
    mut play: ResMut<NextState<Play>>,
) {
    if !request.0.bare {
        return;
    }
    commands.insert_resource(Stand {
        backdrop: clear.0,
        shown: None,
    });
    clear.0 = BACKDROP;
    still.0 = true;
    play.set(Play::Paused);
}

/// Holds the stand's look at each frame: the interface hidden with no bars, as the cinema hides
/// it, and the hero hidden at the stand's centre, where the camera looks.
fn hold(look: Option<ResMut<Look>>, mut bodies: Query<&mut Visibility, With<Body>>) {
    if let Some(mut look) = look
        && !look.shown()
    {
        look.hold();
    }
    for mut visibility in &mut bodies {
        visibility.set_if_neq(Visibility::Hidden);
    }
}

/// Puts the next subject up ([`Next`]) once the hero stands at the stand's centre: the one shown
/// before goes, and the creature asked is made on the hero's cell, as the command `spawn` makes
/// one, turned to its heading.
fn put_up(world: &mut World) {
    if !world.contains_resource::<Next>() {
        return;
    }
    let centre = world
        .query_filtered::<&Transform, With<Body>>()
        .iter(world)
        .next()
        .map(|transform| paths::cell_of(transform.translation.x, transform.translation.z));
    let Some((x, y)) = centre else {
        return;
    };
    let Some(Next(subject)) = world.remove_resource::<Next>() else {
        return;
    };
    take_down(world);
    let Subject::Creature {
        creature,
        heading,
        ref items,
        ..
    } = subject;
    let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
        return;
    };
    let request = npcs::Spawn {
        creature,
        cells: vec![(x, y)],
        floor: 0,
        level: None,
        rank: fight::Rank::Common,
        hostile: Some(false),
        immortal: false,
        roams: true,
        heading: Some(heading),
        items: items.clone(),
    };
    let made = match world.run_system_cached_with(npcs::spawn_creatures, request) {
        Ok(Ok(made)) => made,
        Ok(Err(e)) => {
            warn!("stage: creature {creature}: {e}");
            return;
        }
        Err(e) => {
            warn!("stage: creature {creature}: {e}");
            return;
        }
    };
    if let (Some(&entity), Some(mut stand)) = (made.first(), world.get_resource_mut::<Stand>()) {
        stand.shown = Some(Shown {
            subject,
            entity,
            playing: None,
        });
    }
}

/// The first of the item types `items` that is neither a weapon nor a shield, which the stand's
/// creature cannot hold: by the category (docs/02 §6.1) of the `items.pak` record that it shows
/// (`opensacred_rules::drops::resolve_item_slots`, `0x4257A0`), as the assets' tables `data` give
/// them.
pub fn unheld(data: &Shared, items: &[u32]) -> Result<Option<u32>, String> {
    let error = |e: anyhow::Error| format!("{e:#}");
    let records = data.tables.items().map_err(error)?;
    let weapons = data.tables.weapons().map_err(error)?;
    let by_slot: std::collections::HashMap<u32, &opensacred_data::tables::Item> =
        records.iter().map(|record| (record.slot, record)).collect();
    let resolved =
        opensacred_rules::drops::resolve_item_slots(records.iter().map(|r| r.slot), weapons);
    Ok(first_unheld(items, |item| {
        resolved
            .get(&item)
            .and_then(|root| by_slot.get(root))
            .map_or(0, |record| npcs::category(record))
    }))
}

/// The first of the items `items` that is neither a weapon nor a shield by its category
/// `category` ([`unheld`]).
fn first_unheld(items: &[u32], category: impl Fn(u32) -> u8) -> Option<u32> {
    items
        .iter()
        .copied()
        .find(|&item| !matches!(category(item), npcs::WEAPON | npcs::SHIELD))
}

/// Whether the stand shows a subject, the condition of the systems that play its clip.
fn showing(stand: Option<Res<Stand>>) -> bool {
    stand.is_some_and(|stand| stand.shown.is_some())
}

/// Takes the stand's subject down, despawned.
fn take_down(world: &mut World) {
    let old = world
        .get_resource_mut::<Stand>()
        .and_then(|mut stand| stand.shown.take());
    if let Some(old) = old {
        world.despawn(old.entity);
    }
}

/// Tells the events' channel that the creature type `creature` has no clip `clip` (`clip
/// missing`), and takes the stand's subject down, and the one it was to show next, so that it
/// plays nothing.
pub fn missing(world: &mut World, creature: u32, clip: &str) {
    let time = world
        .get_resource::<Time<Virtual>>()
        .map_or(0.0, Time::elapsed_secs_f64);
    if let Some(mut events) = world.get_resource_mut::<Events>() {
        events.push(
            Kind::Clip,
            "missing",
            time,
            json!({ "creature": creature, "clip": clip }),
        );
    }
    clear(world);
}

/// Takes the stand's subject down, and the one it was to show next, so that it shows nothing.
pub fn clear(world: &mut World) {
    world.remove_resource::<Next>();
    take_down(world);
}

/// Takes the subject's animation player from its NPC once its model is posed ([`Npc::give_up_player`]),
/// adds its clip to the player's graph and plays it alone, with no transition and at no speed of its
/// own, so that the stand's clock alone moves it ([`play`]). A clip that its model has not goes to
/// the events' channel as [`missing`] tells, and the subject plays nothing.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn take_player(
    mut commands: Commands,
    mut stand: ResMut<Stand>,
    mut npcs: Query<&mut Npc, Without<models::Unposed>>,
    mut players: Query<&mut AnimationPlayer>,
    (gltfs, clips, mut graphs): (
        Res<Assets<Gltf>>,
        Res<Assets<AnimationClip>>,
        ResMut<Assets<AnimationGraph>>,
    ),
) {
    let Some(shown) = stand.shown.as_mut() else {
        return;
    };
    if shown.playing.is_some() {
        return;
    }
    let Ok(mut npc) = npcs.get_mut(shown.entity) else {
        return;
    };
    let Some(npcs::GivenUp {
        player,
        graph,
        gltf,
        stands_in,
    }) = npc.give_up_player()
    else {
        return;
    };
    let Subject::Creature { creature, clip, .. } = &shown.subject;
    let name = clip.clone().or(stands_in);
    let gltf = gltfs.get(&gltf);
    let handle = match (&name, gltf) {
        (Some(name), Some(gltf)) => gltf.named_animations.get(name.as_str()).cloned(),
        (None, Some(gltf)) => gltf.animations.first().cloned(),
        (_, None) => None,
    };
    let (Some(handle), Some(mut graph)) = (handle, graphs.get_mut(&graph)) else {
        let (creature, clip) = (*creature, name.unwrap_or_default());
        commands.queue(move |world: &mut World| missing(world, creature, &clip));
        return;
    };
    // The clip's name in its model, its first clip's where none was asked.
    let name = name
        .or_else(|| {
            gltf.and_then(|gltf| {
                gltf.named_animations
                    .iter()
                    .find(|(_, named)| **named == handle)
                    .map(|(named, _)| named.to_string())
            })
        })
        .unwrap_or_default();
    let root = graph.root;
    let node = graph.add_clip(handle.clone(), 1.0, root);
    commands.entity(player).remove::<AnimationTransitions>();
    if let Ok(mut animation) = players.get_mut(player) {
        animation.stop_all();
        animation.play(node).repeat().set_speed(0.0);
    }
    shown.playing = Some(Played {
        player,
        node,
        clip: handle.id(),
        name,
        length: clips.get(&handle).map_or(0.0, AnimationClip::duration),
        played: 0.0,
        seeks: 0,
    });
}

/// Plays the subject's clip by the stand's own clock: at each frame after the first, the real
/// time's seconds by the game's speed and the motion's own factor, the clip's pose set there,
/// looping, whatever the pause holds; while a sheet is drawn, at the time that its frame asks.
fn play(
    mut stand: ResMut<Stand>,
    (real, speed, factors): (Res<Time<Real>>, Res<GameSpeed>, Res<motions::Factors>),
    sheet: Option<Res<Sheet>>,
    mut players: Query<&mut AnimationPlayer>,
) {
    let Some(played) = stand
        .shown
        .as_mut()
        .and_then(|shown| shown.playing.as_mut())
    else {
        return;
    };
    // A sheet's frames are posed at their own times ([`draw_sheet`]).
    if played.seeks > 0 && sheet.is_none() {
        played.played += real.delta_secs() * speed.0 * factors.of(played.clip);
    }
    let Ok(mut player) = players.get_mut(played.player) else {
        return;
    };
    let Some(active) = player.animation_mut(played.node) else {
        return;
    };
    let at = if played.length > 0.0 {
        played.played % played.length
    } else {
        0.0
    };
    active.seek_to(at);
    played.seeks += 1;
}

/// Takes the stand down as its game ends: the backdrop's colour given back, and the cursor shown
/// again, which `held` hides while the stand stands.
fn end(
    mut commands: Commands,
    stand: Option<Res<Stand>>,
    mut clear: ResMut<ClearColor>,
    hidden: Option<ResMut<crate::hud::CursorHidden>>,
) {
    let Some(stand) = stand else {
        return;
    };
    clear.0 = stand.backdrop;
    commands.remove_resource::<Stand>();
    commands.remove_resource::<Next>();
    commands.remove_resource::<Sheet>();
    if let Some(mut hidden) = hidden {
        hidden.set_if_neq(crate::hud::CursorHidden(false));
    }
}

/// A sheet of the stand's clip that `stage sheet` asked for (#5749): its frames at equal times of
/// the clip from its start, each posed and captured in turn once the subject is drawn up
/// ([`draw_sheet`]), then laid into one PNG ([`lay`]).
#[derive(Resource)]
pub struct Sheet {
    /// The PNG's file, as the command gave it.
    path: PathBuf,
    /// The frames to take, 1 to [`MOST_FRAMES`].
    frames: u32,
    /// The frames captured, in their order.
    taken: Vec<Frame>,
    /// The frames rendered with the next frame's pose, none before it is set.
    posed: Option<u32>,
    /// Whether the next frame's capture is asked and not taken yet.
    capturing: bool,
}

/// A frame of a sheet: its size in pixels and its pixels' red, green, blue and alpha, rows from
/// the top.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    /// Its width in pixels.
    pub width: u32,
    /// Its height in pixels.
    pub height: u32,
    /// Its pixels, four bytes each.
    pub rgba: Vec<u8>,
}

/// A sheet laid out ([`lay`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Laid {
    /// Its width in pixels.
    pub width: u32,
    /// Its height in pixels.
    pub height: u32,
    /// The width and the height of each frame's cell: the creature's box over all its frames.
    pub cell: (u32, u32),
    /// The cells in a row ([`columns`]).
    pub columns: u32,
    /// Its pixels' red, green and blue, rows from the top.
    pub rgb: Vec<u8>,
}

/// Asks the stand for a sheet of `frames` frames of its clip into `path`, as `stage sheet` does:
/// what the command tells.
pub fn sheet(world: &mut World, path: PathBuf, frames: u32) -> Result<String, String> {
    let stand = world.get_resource::<Stand>().ok_or("no stand stands")?;
    if stand.shown.is_none() && !world.contains_resource::<Next>() {
        return Err("the stand shows no creature".into());
    }
    if world.contains_resource::<Sheet>() {
        return Err("a sheet is being drawn".into());
    }
    if !(1..=MOST_FRAMES).contains(&frames) {
        return Err(format!("a sheet takes 1 to {MOST_FRAMES} frames"));
    }
    let told = format!("the stand draws {frames} frames into {}", path.display());
    world.insert_resource(Sheet {
        path,
        frames,
        taken: Vec::new(),
        posed: None,
        capturing: false,
    });
    Ok(told)
}

/// Draws the sheet asked for ([`Sheet`]), a frame at a time, whatever the clock and the pause:
/// once the subject is drawn up ([`drawn_up`]), each frame's time of the clip set, rendered
/// [`POSE_FRAMES`] frames, then captured ([`captured`]); the frames all taken, laid and written
/// ([`write_sheet`]). A creature asked next once the sheet has begun, or none shown, gives it up.
fn draw_sheet(world: &mut World) {
    let Some(sheet) = world.get_resource::<Sheet>() else {
        return;
    };
    if sheet.capturing {
        return;
    }
    let begun = sheet.posed.is_some() || !sheet.taken.is_empty();
    let (frames, taken, posed) = (sheet.frames, sheet.taken.len(), sheet.posed);
    if world.contains_resource::<Next>() {
        if begun {
            give_up(world, "another creature was asked");
        }
        return;
    }
    if !world
        .get_resource::<Stand>()
        .is_some_and(|stand| stand.shown.is_some())
    {
        give_up(world, "the stand shows no creature");
        return;
    }
    if !begun && !drawn_up(world) {
        return;
    }
    if u32::try_from(taken).is_ok_and(|taken| taken >= frames) {
        write_sheet(world);
        return;
    }
    match posed {
        None => {
            // The frame's share of the clip: below 256 frames, exact in an `f32`.
            let share = f32::from(u16::try_from(taken).unwrap_or(u16::MAX))
                / f32::from(u16::try_from(frames).unwrap_or(u16::MAX));
            let mut stand = world.resource_mut::<Stand>();
            if let Some(played) = stand
                .shown
                .as_mut()
                .and_then(|shown| shown.playing.as_mut())
            {
                played.played = played.length * share;
            }
            world.resource_mut::<Sheet>().posed = Some(0);
        }
        Some(rendered) if rendered < POSE_FRAMES => {
            world.resource_mut::<Sheet>().posed = Some(rendered + 1);
        }
        Some(_) => {
            world.spawn(Screenshot::primary_window()).observe(captured);
            let mut sheet = world.resource_mut::<Sheet>();
            sheet.posed = None;
            sheet.capturing = true;
        }
    }
}

/// Takes a sheet's frame from its capture ([`draw_sheet`]).
fn captured(
    captured: On<ScreenshotCaptured>,
    mut commands: Commands,
    sheet: Option<ResMut<Sheet>>,
) {
    let Some(mut sheet) = sheet else {
        return;
    };
    sheet.capturing = false;
    match captured.image.clone().try_into_dynamic() {
        Ok(frame) => {
            let frame = frame.to_rgba8();
            sheet.taken.push(Frame {
                width: frame.width(),
                height: frame.height(),
                rgba: frame.into_raw(),
            });
        }
        Err(e) => {
            error!(
                "stage: the sheet {}: a frame's format: {e}",
                sheet.path.display()
            );
            commands.remove_resource::<Sheet>();
        }
    }
}

/// Gives the sheet up, for the reason `why`.
fn give_up(world: &mut World, why: &str) {
    if let Some(sheet) = world.remove_resource::<Sheet>() {
        error!("stage: the sheet {}: {why}", sheet.path.display());
    }
}

/// Lays the sheet's frames ([`lay`]) and writes them to its file as a PNG, its end told in the
/// log.
fn write_sheet(world: &mut World) {
    let Some(sheet) = world.remove_resource::<Sheet>() else {
        return;
    };
    let written = lay(&sheet.taken).and_then(|laid| {
        let bytes = png(&laid)?;
        std::fs::write(&sheet.path, bytes).map_err(|e| e.to_string())?;
        Ok(laid)
    });
    match written {
        Ok(laid) => info!(
            "stage: the sheet {} written: {} frames of {} by {} in {} columns",
            sheet.path.display(),
            sheet.taken.len(),
            laid.cell.0,
            laid.cell.1,
            laid.columns
        ),
        Err(e) => error!("stage: the sheet {}: {e}", sheet.path.display()),
    }
}

/// The cells in a row of a sheet of `n` frames: the fewest whose square holds them all, at least
/// one.
pub fn columns(n: usize) -> usize {
    let root = n.isqrt();
    if root * root < n {
        root + 1
    } else {
        root.max(1)
    }
}

/// The sheet of `frames`, all of one size, in rows of [`columns`] cells: each frame cropped to the
/// creature's box, the smallest that holds every pixel of every frame whose colour is not the
/// backdrop's, the first frame's top left pixel; the cells that no frame fills of the backdrop.
pub fn lay(frames: &[Frame]) -> Result<Laid, String> {
    let first = frames.first().ok_or("no frame taken")?;
    if frames
        .iter()
        .any(|frame| (frame.width, frame.height) != (first.width, first.height))
    {
        return Err("the frames differ in size".into());
    }
    let backdrop: [u8; 3] = first
        .rgba
        .get(..3)
        .and_then(|pixel| pixel.try_into().ok())
        .ok_or("a frame of no pixel")?;
    let width = usize::try_from(first.width).map_err(|e| e.to_string())?;
    let mut bounds: Option<[usize; 4]> = None;
    for frame in frames {
        for (at, pixel) in frame.rgba.as_chunks::<4>().0.iter().enumerate() {
            if pixel[..3] == backdrop {
                continue;
            }
            let (x, y) = (at % width, at / width);
            bounds = Some(match bounds {
                None => [x, y, x, y],
                Some([left, top, right, bottom]) => {
                    [left.min(x), top.min(y), right.max(x), bottom.max(y)]
                }
            });
        }
    }
    let [left, top, right, bottom] = bounds.ok_or("the creature shows on no frame")?;
    let cell = (right - left + 1, bottom - top + 1);
    let columns = columns(frames.len());
    let rows = frames.len().div_ceil(columns);
    let (sheet_width, sheet_height) = (columns * cell.0, rows * cell.1);
    let mut rgb = backdrop.repeat(sheet_width * sheet_height);
    for (index, frame) in frames.iter().enumerate() {
        let (x0, y0) = ((index % columns) * cell.0, (index / columns) * cell.1);
        for y in 0..cell.1 {
            let from = ((top + y) * width + left) * 4;
            let row = frame
                .rgba
                .get(from..from + cell.0 * 4)
                .ok_or("a frame shorter than its size")?;
            let to = ((y0 + y) * sheet_width + x0) * 3;
            for (out, pixel) in rgb
                .get_mut(to..to + cell.0 * 3)
                .ok_or("a sheet shorter than its size")?
                .as_chunks_mut::<3>()
                .0
                .iter_mut()
                .zip(row.as_chunks::<4>().0)
            {
                out.copy_from_slice(&pixel[..3]);
            }
        }
    }
    let size = |n: usize| u32::try_from(n).map_err(|e| e.to_string());
    Ok(Laid {
        width: size(sheet_width)?,
        height: size(sheet_height)?,
        cell: (size(cell.0)?, size(cell.1)?),
        columns: size(columns)?,
        rgb,
    })
}

/// The PNG of the sheet `laid`, at eight bits a channel.
fn png(laid: &Laid) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, laid.width, laid.height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .map_err(|e| format!("writing the sheet's header: {e}"))?;
    writer
        .write_image_data(&laid.rgb)
        .map_err(|e| format!("writing the sheet's pixels: {e}"))?;
    writer
        .finish()
        .map_err(|e| format!("ending the sheet's PNG: {e}"))?;
    Ok(bytes)
}

/// The stand of the animations.
pub struct StagePlugin;

impl Plugin for StagePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), begin)
            .add_systems(OnExit(AppState::InGame), end)
            .add_systems(
                Update,
                (
                    (
                        put_up.run_if(resource_exists::<Next>),
                        draw_sheet.run_if(resource_exists::<Sheet>),
                        (take_player, play).chain().run_if(showing),
                    )
                        .chain()
                        .after(Step::Npcs),
                    hold.after(Step::Shadows),
                )
                    .in_set(Playing)
                    .run_if(resource_exists::<Stand>),
            );
    }
}

/// A creature type's clips, as `stage list` gives them ([`list`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Listing {
    /// The creature type.
    pub creature: u32,
    /// Its model's file, as the assets name it.
    pub model: String,
    /// Its model's clips, by their lowest slot, then their names, a clip without a slot last.
    pub clips: Vec<Listed>,
}

/// A clip of a [`Listing`].
#[derive(Clone, Debug, PartialEq)]
pub struct Listed {
    /// The clip: its name, its slots and its length.
    pub clip: motions::Clip,
    /// Its motion's own factor of its speed, as `tables/motions.ron` gives it
    /// ([`motions::Factors::of_motions`]), 1 where none applies.
    pub factor: f32,
}

impl Listing {
    /// The listing of `clips` of the model `model` of the type `creature`, their factors by
    /// `factors`, ordered.
    fn of(
        creature: u32,
        model: String,
        clips: Vec<motions::Clip>,
        factors: &std::collections::HashMap<String, f32>,
    ) -> Self {
        let mut clips: Vec<Listed> = clips
            .into_iter()
            .map(|clip| Listed {
                factor: factors.get(&clip.name).copied().unwrap_or(1.0),
                clip,
            })
            .collect();
        clips.sort_by(|a, b| {
            let lowest = |listed: &Listed| listed.clip.slots.iter().min().copied();
            match (lowest(a), lowest(b)) {
                (Some(x), Some(y)) => x.cmp(&y),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            }
            .then_with(|| a.clip.name.cmp(&b.clip.name))
        });
        Self {
            creature,
            model,
            clips,
        }
    }

    /// The clip of these named `asked`, case aside, by its name in the model.
    pub fn clip(&self, asked: &str) -> Option<&str> {
        self.clips
            .iter()
            .map(|listed| listed.clip.name.as_str())
            .find(|name| name.eq_ignore_ascii_case(asked))
    }

    /// The listing's lines: a head of the type, its model and its clips' count, then a line a
    /// clip of its name, its slots, its length in seconds and its factor where it is not 1.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = vec![format!(
            "creature {}: {}, {} clips",
            self.creature,
            self.model,
            self.clips.len()
        )];
        for listed in &self.clips {
            let slots: Vec<String> = listed.clip.slots.iter().map(u16::to_string).collect();
            let mut line = format!(
                "  {}  slots {}  {:.2} s",
                listed.clip.name,
                if slots.is_empty() {
                    "none".to_owned()
                } else {
                    slots.join(" ")
                },
                listed.clip.length
            );
            if listed.factor != 1.0 {
                line.push_str(&format!("  factor {:.2}", listed.factor));
            }
            lines.push(line);
        }
        lines
    }

    /// The listing as the format `json` gives it: `creature`, `model` and `clips`, each of `name`,
    /// `slots`, `length` in seconds and `factor`, unrounded.
    pub fn json(&self) -> Value {
        json!({
            "creature": self.creature,
            "model": self.model,
            "clips": self
                .clips
                .iter()
                .map(|listed| json!({
                    "name": listed.clip.name,
                    "slots": listed.clip.slots,
                    "length": listed.clip.length,
                    "factor": listed.factor,
                }))
                .collect::<Vec<_>>(),
        })
    }
}

/// The creature types that have a model, by their order in the creatures' table, each with its
/// model's file as the assets name it: its record of the items' table, whose name is its model's
/// (`npcs::model_files`), as [`list`] finds it.
pub fn types(data: &Shared) -> Result<Vec<(u32, String)>, String> {
    let error = |e: anyhow::Error| format!("{e:#}");
    let items = data.tables.items().map_err(error)?;
    let models = crate::npcs::model_files(&data.assets).map_err(error)?;
    Ok(data
        .tables
        .creatures()
        .map_err(error)?
        .iter()
        .filter_map(|record| {
            let item = items.iter().find(|item| item.slot == record.id)?;
            let model = models.get(&item.name.to_ascii_uppercase())?;
            Some((record.id, model.clone()))
        })
        .collect())
}

/// The clips of the creature type `creature`: its record of the items' table, whose name is its
/// model's (`npcs::model_files`), that model's clips ([`motions::clips`]), and their motions'
/// factors of `tables/motions.ron`. An error where the type is no creature's or has no model.
pub fn list(data: &Shared, creature: u32) -> Result<Listing, String> {
    let error = |e: anyhow::Error| format!("{e:#}");
    if !data
        .tables
        .creatures()
        .map_err(error)?
        .iter()
        .any(|record| record.id == creature)
    {
        return Err(format!("no creature type {creature}"));
    }
    let items = data.tables.items().map_err(error)?;
    let item = items
        .iter()
        .find(|item| item.slot == creature)
        .ok_or_else(|| format!("the creature type {creature} has no item's record"))?;
    let models = crate::npcs::model_files(&data.assets).map_err(error)?;
    let model = models
        .get(&item.name.to_ascii_uppercase())
        .ok_or_else(|| format!("the creature type {creature} has no model"))?;
    let clips = motions::clips(&data.assets.join(model)).map_err(error)?;
    let factors = motions::Factors::of_motions(data.tables.motions().map_err(error)?);
    Ok(Listing::of(creature, model.clone(), clips, &factors))
}

#[cfg(test)]
mod tests;
