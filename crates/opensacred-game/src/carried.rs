//! The creatures that another carries in its right hand (#3959; docs/re/netscript.md, "`PlayAnim`"):
//! a queued `PlayAnim` of the slot 255 has its creature take up the creature of its second name,
//! or put it down where it carries it already (`0x59E151`). Taken up, the carried's own
//! `Bip01 Pelvis` hangs on the carrier's `Bip01 R Hand`, turned as the hand turns, as Granny's
//! attachment joins the two sequences (`0x44C670`, `GrannyAttachSequence`), its hit clip, the slot
//! 175, looping at the rate 1.0; it thinks, walks and strikes not, stands in no cell's way, and goes
//! with its carrier, destroyed when the carrier is (`0x463A70`). Put down, it stands at the
//! carrier's place, its heading as it was taken up. The add-on's `nimm_vilya_1` alone asks it: the
//! demon carries Vilya to the gate at the Underworld's start.
//!
//! The original's take-up drops the item of the carrier's right hand and spares the carrier what
//! follows a strike's damage; the carrier keeps both here (docs/decisions/netscript.md, "Carrying
//! keeps the carrier's hand and its strikes").

use bevy::prelude::*;

use crate::game::AppState;
use crate::making::Worn;
use crate::npcs::ScriptClip;

/// The carried's bone that the carrier's hand takes (`0x59E1D1`).
const CARRIED_BY: [&str; 1] = ["Bip01 Pelvis"];
/// The carrier's bone that holds it.
const HELD_AT: [&str; 1] = ["Bip01 R Hand"];
/// The carried's first hit clip (`HIT_A`), which it plays as it hangs, looping (`0x5930B0`), from
/// its beginning (docs/decisions/ai.md, "A creature's first clip at its beginning").
const HANGS: u16 = 175;

/// A creature that another carries: its carrier, and its heading as it was taken up, which it
/// takes back as it is put down.
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Carried {
    #[serde(with = "crate::names::required")]
    by: Entity,
    rotation: Quat,
}

impl Carried {
    #[cfg(test)]
    pub(crate) fn for_test(by: Entity) -> Self {
        Self {
            by,
            rotation: Quat::IDENTITY,
        }
    }
}

impl bevy::ecs::entity::MapEntities for Carried {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.by = mapper.get_mapped(self.by);
    }
}

/// A creature carried, which a save keeps with its carrier by its name.
impl crate::doings::Saves for Carried {
    type Saved = Carried;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// Creature flags bit `+0x1F4 0x800_0000` set while carried (`0x59E151`, `0x4F47E0`,
/// docs/re/netscript.md, "`PlayAnim`") and cleared unconditionally on put-down.
const STAYS: u32 = 0x800_0000;

/// What `carrier`'s `PlayAnim` of the slot 255 does to `carried` at its turn (`0x59E151`): puts it
/// down where `carrier` carries it (copying the carrier's floor and clearing [`STAYS`]), else
/// takes it up, stopping any active action/AI state and clearing `deaf` (`0x54E6D0`), setting
/// [`STAYS`], and cutting its hit clip 175 in unblended.
pub(crate) fn carry(commands: &mut Commands, carrier: Entity, carried: Entity) {
    commands.queue(move |world: &mut World| {
        let Some(place) = world.get::<Transform>(carrier).map(|at| at.translation) else {
            return;
        };
        let carrier_level = world
            .get::<crate::crowd::InTheWay>(carrier)
            .and_then(|way| way.level);
        let layered = world
            .get_resource::<crate::terrain::Heights>()
            .map(|heights| crate::buildings::Layered::at(heights, place.x, place.z, carrier_level));
        let Ok(mut entity) = world.get_entity_mut(carried) else {
            return;
        };
        let held = entity.get::<Carried>().copied();
        match held {
            Some(held) if held.by == carrier => {
                entity.remove::<(Carried, ScriptClip)>();
                if let Some(mut transform) = entity.get_mut::<Transform>() {
                    transform.translation = place;
                    transform.rotation = held.rotation;
                }
                if let Some(mut way) = entity.get_mut::<crate::crowd::InTheWay>() {
                    way.level = carrier_level;
                }
                if let (Some(layered), Some(mut current)) =
                    (layered, entity.get_mut::<crate::buildings::Layered>())
                {
                    *current = layered;
                }
                if let Some(mut mind) = entity.get_mut::<crate::ai::Mind>() {
                    mind.flags &= !STAYS;
                }
                info!("carried: {carrier} puts {carried} down");
            }
            _ => {
                let rotation = entity
                    .get::<Transform>()
                    .map_or(Quat::IDENTITY, |at| at.rotation);
                let active_action = entity.contains::<crate::npcs::Walk>()
                    || entity.contains::<crate::npcs::Strikes>();
                let alive_for_stop = entity
                    .get::<crate::fight::Health>()
                    .is_none_or(|health| health.current > 1);
                if let Some(mut mind) = entity.get_mut::<crate::ai::Mind>() {
                    mind.flags |= STAYS;
                    if alive_for_stop && (active_action || !mind.idle()) {
                        mind.queue_goes_on();
                        mind.waits(false, false);
                    }
                }
                entity
                    .remove::<(crate::npcs::Walk, crate::npcs::Strikes)>()
                    .insert((
                        Carried {
                            by: carrier,
                            rotation,
                        },
                        ScriptClip::carried(HANGS),
                    ));
                info!("carried: {carrier} takes {carried} up");
            }
        }
    });
}

/// Where the root of a model goes so that its bone of the world's pose `bone`, now at `bone` with
/// its root at `root`, lies on the pose `hand`: placed and turned so, the root's scale kept.
pub(crate) fn root_for(root: Transform, bone: Transform, hand: Transform) -> Transform {
    let turn = root.rotation.inverse() * bone.rotation;
    let offset = root.rotation.inverse() * (bone.translation - root.translation);
    let rotation = (hand.rotation * turn.inverse()).normalize();
    Transform {
        translation: hand.translation - rotation * offset,
        rotation,
        scale: root.scale,
    }
}

/// Holds each carried creature at its carrier's hand at each frame, after everything that moves a
/// creature in the frame: its pelvis on the hand, by the bones' poses of the frame before; a bone
/// that a model lacks is its root (`0x44C670`). One whose carrier is gone is gone with it.
fn hold(
    mut commands: Commands,
    mut carried: Query<(Entity, &mut Transform, &GlobalTransform, &Carried)>,
    carriers: Query<&GlobalTransform, Without<Carried>>,
    children: Query<&Children>,
    (bones, worn): (Query<(&Name, &GlobalTransform)>, Worn),
) {
    for (entity, mut transform, global, held) in &mut carried {
        let Ok(carrier) = carriers.get(held.by) else {
            debug!("carried: {entity} goes with its carrier {}", held.by);
            commands.entity(entity).despawn();
            continue;
        };
        let pose = |root: Entity, names: &[&str]| {
            crate::making::bone_entity(root, names, &children, (&bones, &worn))
                .and_then(|bone| bones.get(bone).ok())
                .map(|(_, at)| at.compute_transform())
        };
        let hand = pose(held.by, &HELD_AT).unwrap_or_else(|| carrier.compute_transform());
        let root = global.compute_transform();
        let bone = pose(entity, &CARRIED_BY).unwrap_or(root);
        *transform = root_for(root, bone, hand);
    }
}

/// The carried creatures held at their carriers' hands.
pub struct CarriedPlugin;

impl Plugin for CarriedPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            hold.before(bevy::transform::TransformSystems::Propagate)
                .run_if(in_state(AppState::InGame)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_carried_bone_lies_on_the_hand_turned_as_it_turns() {
        // A model of the scale 0.5 standing at (10, 0, 0), its pelvis 40 up and turned a quarter
        // about the upright; a hand at (3, 70, -2), turned a quarter about its x.
        let root = Transform::from_xyz(10.0, 0.0, 0.0).with_scale(Vec3::splat(0.5));
        let bone = Transform::from_xyz(10.0, 40.0, 0.0)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
        let hand = Transform::from_xyz(3.0, 70.0, -2.0)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2));
        let placed = root_for(root, bone, hand);
        // The bone as the new root carries it: the same offset and turn from the root.
        let turn = root.rotation.inverse() * bone.rotation;
        let offset = root.rotation.inverse() * (bone.translation - root.translation);
        let moved = placed.translation + placed.rotation * offset;
        assert!(moved.distance(hand.translation) < 1e-4, "{moved}");
        assert!(turned_as(placed.rotation * turn, hand.rotation));
        assert_eq!(placed.scale, root.scale);
    }

    /// Whether two turns take each axis to the same place.
    fn turned_as(a: Quat, b: Quat) -> bool {
        [Vec3::X, Vec3::Y, Vec3::Z]
            .into_iter()
            .all(|axis| (a * axis).distance(b * axis) < 1e-4)
    }

    #[test]
    fn a_bone_at_the_root_puts_the_root_on_the_hand() {
        let root = Transform::from_xyz(5.0, 1.0, 2.0);
        let hand = Transform::from_xyz(-4.0, 60.0, 9.0).with_rotation(Quat::from_rotation_z(1.0));
        let placed = root_for(root, root, hand);
        assert!(placed.translation.distance(hand.translation) < 1e-4);
        assert!(turned_as(placed.rotation, hand.rotation));
    }

    #[test]
    fn carry_take_up_stops_and_clears_deaf_and_put_down_copies_floor_and_clears_stays() {
        let mut world = World::new();
        let floor = Some((2, 1, 1));
        let carrier = world
            .spawn((
                Transform::from_xyz(30.0, 0.0, 40.0),
                crate::crowd::InTheWay::of(0, 0, floor),
            ))
            .id();
        let mut mind =
            crate::ai::Mind::new(Vec3::ZERO, 0x1, (false, true), None, [70.0, 180.0], (76, 2));
        assert!(mind.send_at_hero());
        mind.thinks.emerges();
        let carried = world
            .spawn((
                Transform::from_xyz(10.0, 0.0, 20.0),
                crate::crowd::InTheWay::of(0, 0, None),
                mind,
                crate::fight::Health {
                    current: 50,
                    most: 50,
                    level: 1,
                },
            ))
            .id();

        // Take-up: clears fighting and `deaf`, sets `STAYS`, inserts carried unblended clip 175.
        carry(&mut world.commands(), carrier, carried);
        world.flush();
        let m = world.get::<crate::ai::Mind>(carried).unwrap();
        assert!(!m.fighting() && !m.thinks.deaf());
        assert_ne!(m.flags & STAYS, 0);
        assert!(world.get::<Carried>(carried).is_some());
        assert_eq!(world.get::<ScriptClip>(carried).unwrap().slot(), HANGS);

        // Put-down: copies carrier's `InTheWay.level` and clears `STAYS`.
        carry(&mut world.commands(), carrier, carried);
        world.flush();
        assert!(world.get::<Carried>(carried).is_none());
        assert!(world.get::<ScriptClip>(carried).is_none());
        assert_eq!(
            world.get::<crate::crowd::InTheWay>(carried).unwrap().level,
            floor
        );
        assert_eq!(
            world.get::<crate::ai::Mind>(carried).unwrap().flags & STAYS,
            0
        );
    }
}
