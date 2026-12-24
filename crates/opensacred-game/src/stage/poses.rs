//! The bones' poses of the stand's clip (#5750): its creature's nodes and the items that it holds
//! placed in its model at equal times of the clip ([`poses`], [`Poses`]), which `stage poses`
//! gives for the checks of the clips' structure that need no frame (`tools/game/clips.py`).

use std::collections::VecDeque;

use bevy::animation::graph::AnimationNodeIndex;
use bevy::animation::{AnimatedBy, animate_targets};
use bevy::math::Affine3A;
use bevy::prelude::*;
use serde_json::{Value, json};

use super::{MOST_FRAMES, Next, Stand, Subject};
use crate::npcs;

/// A node's place in its creature's model, the creature's own placement left out: the product of
/// the transforms of the nodes from the model's root to it.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    /// The node's name.
    pub name: String,
    /// Its translation, in the model's units.
    pub translation: Vec3,
    /// Its rotation.
    pub rotation: Quat,
}

/// An item that the stand's creature holds, placed as its model's root is ([`Placed`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    /// Its item's type, 0 for a model of no type.
    pub item: u32,
    /// What holds it: `left` or `right` for a hand, `back` for the back.
    pub on: &'static str,
    /// Its root's place, named by the creature's node that it hangs from.
    pub at: Placed,
}

/// The stand's creature at a time of its clip.
#[derive(Clone, Debug, PartialEq)]
pub struct Pose {
    /// The time of the clip, in seconds from its start.
    pub time: f32,
    /// The creature's nodes that its animation player moves, breadth first from its root.
    pub bones: Vec<Placed>,
    /// The items that it holds.
    pub held: Vec<Held>,
}

/// The poses of the stand's clip, as `stage poses` gives them ([`poses`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Poses {
    /// The creature's type.
    pub creature: u32,
    /// The clip, by its name in the model.
    pub clip: String,
    /// The clip's length in seconds, as its animation gives it.
    pub length: f32,
    /// The poses, at their times in order.
    pub poses: Vec<Pose>,
}

/// The times of `frames` poses of a clip of `length` seconds: equal steps from its start to its
/// end, both of them; its start alone for one.
pub fn times(length: f32, frames: u32) -> Vec<f32> {
    let steps = frames.saturating_sub(1);
    // Below `MOST_FRAMES`, exact in an `f32`.
    let exact = |n: u32| f32::from(u16::try_from(n).unwrap_or(u16::MAX));
    (0..frames)
        .map(|k| {
            if steps == 0 {
                0.0
            } else {
                length * exact(k) / exact(steps)
            }
        })
        .collect()
}

/// The poses of the stand's creature at `frames` times of its clip ([`times`]), as `stage poses`
/// asks for them: each time's pose set on its animation player and applied at once (Bevy's
/// `animate_targets`), then its nodes read ([`placed`]); the stand's own pose set back after.
/// Refused while the stand has not drawn its creature with the items that it holds, which `wait
/// staged` waits for.
pub fn poses(world: &mut World, frames: u32) -> Result<Poses, String> {
    if !(1..=MOST_FRAMES).contains(&frames) {
        return Err(format!("the poses take 1 to {MOST_FRAMES} frames"));
    }
    let stand = world.get_resource::<Stand>().ok_or("no stand stands")?;
    let not_yet = "the stand has not drawn its creature yet: wait staged";
    if world.contains_resource::<Next>() {
        return Err(not_yet.into());
    }
    let shown = stand.shown.as_ref().ok_or("the stand shows no creature")?;
    let played = shown
        .playing
        .as_ref()
        .filter(|_| stand.posed())
        .ok_or(not_yet)?;
    if world
        .get::<npcs::Equipment>(shown.entity)
        .is_some_and(|equipment| !equipment.is_empty())
    {
        return Err(not_yet.into());
    }
    let Subject::Creature { creature, .. } = shown.subject;
    let (root, player, node) = (shown.entity, played.player, played.node);
    let (clip, length, at) = (played.name.clone(), played.length, played.played);
    let mut poses = Vec::new();
    for time in times(length, frames) {
        pose_at(world, player, node, time)?;
        let (bones, held) = placed(world, root);
        poses.push(Pose { time, bones, held });
    }
    let back = if length > 0.0 { at % length } else { 0.0 };
    pose_at(world, player, node, back)?;
    Ok(Poses {
        creature,
        clip,
        length,
        poses,
    })
}

/// Sets the clip of the node `node` of the animation player `player` to `time`, and applies the
/// animations to their nodes at once.
fn pose_at(
    world: &mut World,
    player: Entity,
    node: AnimationNodeIndex,
    time: f32,
) -> Result<(), String> {
    let mut player = world
        .get_mut::<AnimationPlayer>(player)
        .ok_or("the stand's creature has no animation player")?;
    player
        .animation_mut(node)
        .ok_or("the stand's creature plays no clip")?
        .seek_to(time);
    world
        .run_system_cached(animate_targets)
        .map_err(|e| format!("posing the stand's creature: {e}"))
}

/// The nodes under `root` that an animation player moves ([`AnimatedBy`]) and the items that it
/// holds, placed in its model ([`Placed`]), breadth first: an item's own nodes are not its
/// holder's, and a worn item, whose meshes its wearer's bones move, is not held.
fn placed(world: &World, root: Entity) -> (Vec<Placed>, Vec<Held>) {
    let name = |entity| {
        world
            .get::<Name>(entity)
            .map_or_else(String::new, |name| name.as_str().to_owned())
    };
    let (mut bones, mut held) = (Vec::new(), Vec::new());
    let mut queue = VecDeque::from([(root, Affine3A::IDENTITY)]);
    while let Some((entity, above)) = queue.pop_front() {
        let Some(children) = world.get::<Children>(entity) else {
            continue;
        };
        for &child in children {
            let whole = above
                * world
                    .get::<Transform>(child)
                    .map_or(Affine3A::IDENTITY, Transform::compute_affine);
            let place = |name: String| {
                let (_, rotation, translation) = whole.to_scale_rotation_translation();
                Placed {
                    name,
                    translation,
                    rotation,
                }
            };
            if let Some(piece) = world.get::<npcs::Piece>(child) {
                let on = match world.get::<npcs::Wielded>(child) {
                    Some(wielded) if wielded.half() == 0 => Some("left"),
                    Some(_) => Some("right"),
                    None => world.get::<npcs::Shouldered>(child).map(|_| "back"),
                };
                if let Some(on) = on {
                    held.push(Held {
                        item: piece.item(),
                        on,
                        at: place(name(entity)),
                    });
                }
                continue;
            }
            if world.get::<AnimatedBy>(child).is_some() {
                bones.push(place(name(child)));
            }
            queue.push_back((child, whole));
        }
    }
    (bones, held)
}

/// A place's translation and rotation as JSON: arrays of `x`, `y` and `z`, and of `x`, `y`, `z`
/// and `w`.
fn transform(placed: &Placed) -> (Value, Value) {
    (
        json!(placed.translation.to_array()),
        json!(placed.rotation.to_array()),
    )
}

impl Poses {
    /// The poses' lines: a head of the creature, its clip, its length and the poses' count, then a
    /// line a pose of its time and the place of each item held.
    pub fn lines(&self) -> Vec<String> {
        let first = self.poses.first();
        let mut lines = vec![format!(
            "creature {} playing {}, {:.3} s: {} poses of {} bones, {} items held",
            self.creature,
            self.clip,
            self.length,
            self.poses.len(),
            first.map_or(0, |pose| pose.bones.len()),
            first.map_or(0, |pose| pose.held.len())
        )];
        for pose in &self.poses {
            let mut line = format!("  {:.3} s", pose.time);
            for held in &pose.held {
                let [x, y, z] = held.at.translation.to_array();
                line.push_str(&format!(
                    ", {} {} on {} at {x:.2} {y:.2} {z:.2}",
                    held.item, held.on, held.at.name
                ));
            }
            lines.push(line);
        }
        lines
    }

    /// The poses as the format `json` gives them: `creature`, `clip`, `length` and `poses`, each
    /// of `time`, `bones`, each of `name`, `translation` and `rotation`, and `held`, each of
    /// `item`, `on`, `bone` (the node that it hangs from), `translation` and `rotation`,
    /// unrounded.
    pub fn json(&self) -> Value {
        let bone = |bone: &Placed| {
            let (translation, rotation) = transform(bone);
            json!({ "name": bone.name, "translation": translation, "rotation": rotation })
        };
        let held = |held: &Held| {
            let (translation, rotation) = transform(&held.at);
            json!({
                "item": held.item,
                "on": held.on,
                "bone": held.at.name,
                "translation": translation,
                "rotation": rotation,
            })
        };
        json!({
            "creature": self.creature,
            "clip": self.clip,
            "length": self.length,
            "poses": self
                .poses
                .iter()
                .map(|pose| json!({
                    "time": pose.time,
                    "bones": pose.bones.iter().map(bone).collect::<Vec<_>>(),
                    "held": pose.held.iter().map(held).collect::<Vec<_>>(),
                }))
                .collect::<Vec<_>>(),
        })
    }
}
