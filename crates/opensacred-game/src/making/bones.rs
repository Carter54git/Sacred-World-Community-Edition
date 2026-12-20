//! The point of a model's bone but its worn items' ([`bone`], [`bone_entity`], [`Worn`]), which the
//! effects' modules read, and the head's and the neck's bones ([`HEAD`], [`NECK`]).

use super::*;

/// The head's bone of the models' skeletons, at which the effects about a head stand.
pub(crate) const HEAD: &str = "Bip01 Head";
/// The neck's bone of the models' skeletons, the bone of kind 3 of the table at `0x8E7200`, at
/// which the effects about a creature's neck stand.
pub(crate) const NECK: &str = "Bip01 Neck";

/// The worn items' models (`npcs::WornBy`), whose nodes of their wearers' bones' names keep their
/// rest pose under their wearers, their skinned meshes following the wearers' bones (#2030).
pub(crate) type Worn<'w, 's> = Query<'w, 's, (), With<crate::npcs::WornBy>>;

/// The world point of the first of `names` among `root`'s descendants, but its worn items'
/// ([`Worn`]).
pub(crate) fn bone(
    root: Entity,
    names: &[&str],
    children: &Query<&Children>,
    (bones, worn): (&Query<(&Name, &GlobalTransform)>, &Worn),
) -> Option<Vec3> {
    bone_entity(root, names, children, (bones, worn))
        .and_then(|bone| bones.get(bone).ok())
        .map(|(_, at)| at.translation())
}

/// The first of `names` among `root`'s descendants, but its worn items' ([`Worn`]).
pub(crate) fn bone_entity(
    root: Entity,
    names: &[&str],
    children: &Query<&Children>,
    (bones, worn): (&Query<(&Name, &GlobalTransform)>, &Worn),
) -> Option<Entity> {
    let mut found: Option<(usize, Entity)> = None;
    let mut stack = vec![root];
    while let Some(entity) = stack.pop() {
        if entity != root && worn.contains(entity) {
            continue;
        }
        if let Ok((name, _)) = bones.get(entity)
            && let Some(rank) = names.iter().position(|n| *n == name.as_str())
            && found.is_none_or(|(best, _)| rank < best)
        {
            found = Some((rank, entity));
        }
        if let Ok(kids) = children.get(entity) {
            stack.extend(kids.iter());
        }
    }
    found.map(|(_, bone)| bone)
}
