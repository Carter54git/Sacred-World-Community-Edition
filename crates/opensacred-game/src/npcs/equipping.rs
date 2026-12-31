//! The items' models on their holders (docs/re/equipment.md, "The bones"): an NPC's
//! equipment loaded and attached by its bones once its scene is ready ([`equipment()`],
//! [`equipment_ready`], [`equip`], [`right_bone`], [`Showcase`]), the worn items bound to their
//! wearers' skeletons ([`bind_worn`], [`WornBy`], [`Wielded`], [`Shouldered`]), and the textures
//! that the placed models take in place of their own ([`retexture`], [`Retexture`]).
//!
//! Each item's model is attached by its socket bone, `Bone_weapon_02` in the left hand and
//! `Bone_weapon_01` in the right, to the NPC's hand, or its forearm for a shield. A model takes the
//! texture its `items.pak` record names at `+0x08`, a `texture.pak` record, in place of the GRN's
//! own (docs/02 §6.1): the chests, vases and coffins have none of their own, and the soldiers,
//! horses, wolves and citizens wear their record's variant of their model's skin.

use super::*;
use crate::fixed_step::LoadTracked as _;

/// `FX_OPAQUE.TGA`, the texture record 203: 16 × 16 texels of nothing, which the items that the
/// original draws by their effects name (the Seraphim's 3809, its glow): such an item takes it
/// where its effect is drawn (#1834), its effect showing whole, else its model's own material.
pub(super) const FX_OPAQUE: u32 = 203;

/// The texture a placed model takes in place of its own: its item's (`items.pak +0x08`).
#[derive(Component)]
pub struct Retexture(pub(super) Handle<Image>);

impl Retexture {
    /// The texture `texture`, relative to the asset directory, repeated ([`load_texture`]).
    pub fn load(assets: &AssetServer, texture: &str) -> Self {
        Self(load_texture(assets, texture))
    }

    /// The texture.
    pub fn image(&self) -> &Handle<Image> {
        &self.0
    }
}

/// The glTF materials given an item's texture, by the material and the texture: shared by the
/// models of one item via non-owning [`AssetId`]s so unloaded models release their materials
/// (#6114).
#[derive(Resource, Default)]
pub struct Retextured(
    pub(super) HashMap<(AssetId<StandardMaterial>, AssetId<Image>), AssetId<StandardMaterial>>,
);

/// Prunes entries from [`Retextured`] whose retextured `StandardMaterial` was dropped (#6114).
pub(super) fn prune_retextured(
    mut events: MessageReader<bevy::asset::AssetEvent<StandardMaterial>>,
    materials: Res<Assets<StandardMaterial>>,
    mut retextured: ResMut<Retextured>,
) {
    let removed = events.read().any(|event| {
        matches!(
            event,
            bevy::asset::AssetEvent::Removed { .. } | bevy::asset::AssetEvent::Unused { .. }
        )
    });
    if !removed {
        return;
    }
    retextured.0.retain(|_, id| materials.contains(*id));
}

/// The model of an item that an NPC holds, attached to its hand (`equip`): the hand, its holder
/// being the NPC of its `models::OrderedWith`.
#[derive(Component, Clone, Copy, Debug)]
pub struct Wielded(pub(super) Hand);

impl Wielded {
    /// An item in the left hand.
    #[cfg(test)]
    pub(crate) fn left() -> Self {
        Self(Hand::Left)
    }

    /// An item in the right hand.
    #[cfg(test)]
    pub(crate) fn right() -> Self {
        Self(Hand::Right)
    }

    /// Its hand's half of a weapon set, 0 the left and 1 the right (`0x556F50`).
    pub(crate) fn half(&self) -> usize {
        match self.0 {
            Hand::Left => 0,
            Hand::Right => 1,
        }
    }

    /// Its hand's slot of its holder's equipment ([`equipment::LEFT_HAND`],
    /// [`equipment::RIGHT_HAND`]).
    pub(crate) fn slot(&self) -> u8 {
        match self.0 {
            Hand::Left => equipment::LEFT_HAND,
            Hand::Right => equipment::RIGHT_HAND,
        }
    }

    /// The model in the hand of the equipment's slot `slot`, [`equipment::RIGHT_HAND`] the right
    /// and any other the left, for the tests.
    #[cfg(test)]
    pub(crate) fn in_slot(slot: u8) -> Self {
        Self(if slot == equipment::RIGHT_HAND {
            Hand::Right
        } else {
            Hand::Left
        })
    }
}

/// The model of an item that a creature wears on its skeleton (`equip`): its wearer, whose bones
/// its skinned meshes follow ([`bind_worn`]).
#[derive(Component, Clone, Copy, Debug)]
pub struct WornBy(pub Entity);

/// A worn item's skinned mesh whose joints are its wearer's bones.
#[derive(Component)]
pub struct Bound;

/// Marks a worn piece whose scene has spawned and whose skinned meshes are all bound to its
/// wearer's skeleton, so [`bind_worn`] skips walking its descendants on later frames.
#[derive(Component)]
pub struct PieceBound;

/// The model of an item that a creature carries on its back (`equip`, [`Mount::Back`]).
#[derive(Component, Clone, Copy, Debug)]
pub struct Shouldered;

/// An item's model on a creature, held in a hand ([`Wielded`]), carried on its back
/// ([`Shouldered`]) or worn ([`WornBy`]).
pub type Carried = Or<(With<Wielded>, With<Shouldered>, With<WornBy>)>;

/// Binds the skinned meshes of each worn item to its wearer's bones of their joints' names, as
/// `GrannyWearSequence` merges a worn item onto its wearer's skeleton (`0x44C980`, docs/re/
/// equipment.md, "Worn items and the classes' defaults"): each joint becomes the wearer's bone of
/// its name where the wearer has one, not a bone of the items it holds or wears.
pub fn bind_worn(
    mut commands: Commands,
    worn: Query<(Entity, &WornBy, Has<models::Spawned>), Without<PieceBound>>,
    children: Query<&Children>,
    names: Query<&Name>,
    items: Query<(), Carried>,
    mut meshes: Query<(&mut SkinnedMesh, Has<DynamicSkinnedMeshBounds>), Without<Bound>>,
) {
    let any_unbound = !meshes.is_empty();
    for (piece, by, spawned) in &worn {
        if !any_unbound {
            if spawned {
                commands.entity(piece).insert(PieceBound);
            }
            continue;
        }
        let skinned: Vec<Entity> = children
            .iter_descendants(piece)
            .filter(|&entity| meshes.contains(entity))
            .collect();
        if skinned.is_empty() {
            if spawned {
                commands.entity(piece).insert(PieceBound);
            }
            continue;
        }
        let mut bones: HashMap<&str, Entity> = HashMap::new();
        let mut stack = vec![by.0];
        while let Some(entity) = stack.pop() {
            if let Ok(name) = names.get(entity) {
                bones.entry(name.as_str()).or_insert(entity);
            }
            for &child in children.get(entity).into_iter().flatten() {
                if !items.contains(child) {
                    stack.push(child);
                }
            }
        }
        for entity in skinned {
            let Ok((mut mesh, dynamic)) = meshes.get_mut(entity) else {
                continue;
            };
            for joint in &mut mesh.joints {
                let bone = names
                    .get(*joint)
                    .ok()
                    .and_then(|name| bones.get(name.as_str()));
                if let Some(&bone) = bone {
                    *joint = bone;
                }
            }
            let mut mesh = commands.entity(entity);
            mesh.insert(Bound);
            // Bounds that follow the joints follow the wearer's bones; others stay the item's own.
            if !dynamic {
                mesh.insert(NoFrustumCulling);
            }
        }
        if spawned {
            commands.entity(piece).insert(PieceBound);
        }
    }
}

/// An NPC's equipment still to attach: each item's model, its texture, its hand, and whether the
/// NPC's own scene is ready.
#[derive(Component)]
pub struct Equipment(pub(super) Vec<Equip>);

pub struct Equip {
    /// What it is made of, its hand and where it goes among them.
    pub(super) piece: Piece,
    pub(super) gltf: Handle<Gltf>,
    pub(super) texture: Option<Handle<Image>>,
    pub(super) ready: bool,
    /// The frames it waits once its holder's scene is ready ([`SETTLES`]).
    pub(super) waits: u8,
}

/// How many frames an item waits after its holder's scene is ready before it is attached
/// ([`equip`]): Bevy's spawner may spawn a scene's instance anew within its first two frames
/// (`WORLD_ASSET_AGE_THRESHOLD`), despawning the bones of the holder and the items on them, and a
/// spawn of an item's scene still queued then panics on its despawned root (#488).
pub(super) const SETTLES: u8 = 4;

/// The left hand's socket of an item's model, whose lack moves a weapon put in the left hand into
/// an empty right hand (`0x5555D7`; [`moves_right`]).
pub(super) const LEFT_SOCKET: &str = "Bone_weapon_02";

/// Marks a hero-choice or export figure whose [`Equipment`] attaches by `cUI_NetGranny`
/// (`0x6F3E90`; docs/re/equipment.md, "The choice of the hero's figures") instead of the world
/// rules (`0x555300`): left-hand weapons on `Bip01 L Hand`, shields on `Bip01 L Forearm` or
/// `Bip01 L ForeArm`, right-hand weapons without `_OGRE` or [`GUARDS_WEAPONS`] overrides, no
/// move-right, and missing bones skipped rather than falling back to [`ROOT_BONE`].
#[derive(Component, Clone, Copy, Debug)]
pub struct Showcase;

/// The Dwarf's creature type (`0x555300`), whose left-hand shields attach to `Shildbone`.
const DWARF: u32 = 8;

/// The second spelling of the left forearm's bone (`0x44C670`, `0x6F3E90`).
const LEFT_FOREARM_ALT: &str = "Bip01 L ForeArm";

/// The models' bone 0, the skeleton's root (docs/02 §4.2), which the join takes for a bone that
/// a model lacks (`0x44C670`; docs/re/equipment.md, "The bones").
pub(super) const ROOT_BONE: &str = "__Root";

/// Whether a type of the weapon kind `kind` goes into an empty right hand from the left where its
/// model lacks [`LEFT_SOCKET`] (`0x555300` at `0x5555D7`–`0x55560B`): one of a `Weapon.pak`
/// record, neither ranged ([`RANGED`], `0x427ED0`) nor a worn fist weapon (`0x43EE30`, `fist`),
/// its kind left as its record gives it (docs/decisions/items.md, "Left hand's weapon moved
/// without the kind's write").
pub(super) fn moves_right(kind: Option<u8>, fist: bool) -> bool {
    !fist && kind.is_some_and(|kind| !RANGED.contains(&kind))
}

/// Whether the model `gltf` has the left hand's socket ([`LEFT_SOCKET`]).
pub(crate) fn has_left_socket(gltf: &Gltf, nodes: &Assets<GltfNode>) -> bool {
    pose(gltf, nodes, LEFT_SOCKET).is_some()
}

/// The bones that join an item to its holder (`0x555300`, `0x401AE0`): the item's socket for its
/// hand, the holder's own socket of that name if its skeleton has one, else its hand, and for a
/// shield its forearm (the Dwarf's `Shildbone` first where `creature` is [`DWARF`]); in the right
/// hand as [`right_bone`] has it, none for an item it does not hold; for the back, the item's
/// `Bone_spine` on the holder's `Bip01 Spine2` (`0x6F3E90`).
pub(super) fn bones(
    hand: Hand,
    mount: Mount,
    right: Option<RightBone>,
    creature: Option<u32>,
) -> Option<(&'static str, Option<&'static str>, &'static str)> {
    let own = Some("Bone_weapon_01");
    Some(match (hand, mount) {
        (_, Mount::Back) => ("Bone_spine", None, "Bip01 Spine2"),
        (Hand::Left, Mount::Forearm) => (
            "Bone_weapon_02",
            (creature == Some(DWARF)).then_some("Shildbone"),
            "Bip01 L Forearm",
        ),
        (Hand::Right, Mount::Forearm) => ("Bone_weapon_01", None, "Bip01 R Forearm"),
        (Hand::Left, _) => ("Bone_weapon_02", Some("Bone_weapon_02"), "Bip01 L Hand"),
        (Hand::Right, _) => match right? {
            RightBone::Hand => ("Bone_weapon_01", None, "Bip01 R Hand"),
            RightBone::Own => ("Bone_weapon_01", own, "Bip01 R Hand"),
            RightBone::Forced => ("Bone_weapon_01", own, ROOT_BONE),
        },
    })
}

/// The bones that join an item to a hero-choice or export figure (`cUI_NetGranny`, `0x6F3E90`;
/// docs/re/equipment.md, "The choice of the hero's figures"): never the figure's own
/// `Bone_weapon_02`, Dwarf's `Shildbone`, `_OGRE` or [`GUARDS_WEAPONS`].
pub(super) fn figure_bones(
    hand: Hand,
    mount: Mount,
    right: Option<RightBone>,
) -> Option<(&'static str, Option<&'static str>, &'static str)> {
    Some(match (hand, mount) {
        (_, Mount::Back) => ("Bone_spine", None, "Bip01 Spine2"),
        (Hand::Left, Mount::Forearm) => ("Bone_weapon_02", None, "Bip01 L Forearm"),
        (Hand::Right, Mount::Forearm) => ("Bone_weapon_01", None, "Bip01 R Forearm"),
        (Hand::Left, _) => ("Bone_weapon_02", None, "Bip01 L Hand"),
        (Hand::Right, _) => match right? {
            RightBone::Own => ("Bone_weapon_01", Some("Bone_weapon_01"), "Bip01 R Hand"),
            RightBone::Hand | RightBone::Forced => ("Bone_weapon_01", None, "Bip01 R Hand"),
        },
    })
}

/// How a right hand holds an item ([`right_bone`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RightBone {
    /// By the hand's bone (`0x401AE0`).
    Hand,
    /// By its holder's own `Bone_weapon_01` where its skeleton has one, else by the hand's.
    Own,
    /// By its holder's own `Bone_weapon_01`, else by its root, never by the hand's.
    Forced,
}

/// How a holder of the creature type `creature` (none when unknown) holds in its right hand the
/// item of the type `item`, of the category `category` (none for an instrument, of the
/// category [`HELD`]), its type's name holding `_OGRE` or not (`ogre`): a weapon by its own
/// socket but an ogres' weapon by the hand, an instrument by the hand, the princes' guards'
/// weapons by its own socket whatever its skeleton has but on the creature [`GUARDS_BY_HAND`],
/// and an item of another category not at all (`0x55571A`; docs/re/equipment.md, "The right
/// hand's bone").
pub(super) fn right_bone(
    item: u32,
    category: Option<u8>,
    ogre: bool,
    creature: Option<u32>,
) -> Option<RightBone> {
    if GUARDS_WEAPONS.contains(&item) && creature != Some(GUARDS_BY_HAND) {
        return Some(RightBone::Forced);
    }
    match category.unwrap_or(HELD) {
        WEAPON if !ogre => Some(RightBone::Own),
        WEAPON | HELD => Some(RightBone::Hand),
        _ => None,
    }
}

/// The equipment of the items `held`, their models and textures loading, to attach once its
/// holder's scene is ready ([`equip`]).
pub fn equipment(assets: &AssetServer, held: &[Held]) -> Equipment {
    Equipment(
        held.iter()
            .map(|held| Equip {
                piece: held.piece(),
                gltf: assets.load_tracked(held.model.clone()),
                texture: held.texture.as_ref().map(|t| load_texture(assets, t)),
                ready: false,
                waits: SETTLES,
            })
            .collect(),
    )
}

impl Equip {
    /// The item of `piece` that its holder takes, its model and texture loading: ready to attach
    /// at once where the holder's scene has spawned (`settled`), else waiting for it as an item
    /// given at the holder's making does ([`equipment_ready`], [`SETTLES`]), so that a creature
    /// made anew, an undead that changes its type, holds what it is given once its model is in
    /// (#4329).
    pub(super) fn taken(piece: Piece, assets: &AssetServer, settled: bool) -> Self {
        Self {
            gltf: assets.load_tracked(piece.model.clone()),
            texture: piece.texture.as_ref().map(|t| load_texture(assets, t)),
            piece,
            ready: settled,
            waits: if settled { 0 } else { SETTLES },
        }
    }
}

impl Equipment {
    /// The equipment ready to attach at once: its holder's scene is in place already, as a hero's
    /// whose form keeps its model (`hero::Hero::wear`).
    pub fn ready(mut self) -> Self {
        for item in &mut self.0 {
            item.ready = true;
        }
        self
    }

    /// Whether every item is attached.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Takes out an item of `piece`, which its holder carries already: whether one was there.
    pub fn take(&mut self, piece: &Piece) -> bool {
        match self.0.iter().position(|item| item.piece == *piece) {
            Some(at) => {
                self.0.remove(at);
                true
            }
            None => false,
        }
    }
}

/// Marks an NPC's equipment as ready to attach once its scene has spawned.
pub fn equipment_ready(ready: On<WorldInstanceReady>, mut npcs: Query<&mut Equipment>) {
    if let Ok(mut equipment) = npcs.get_mut(ready.entity) {
        for item in &mut equipment.0 {
            item.ready = true;
        }
    }
}

/// The bone named `wanted` of `holder`'s own skeleton, the nearest its root, breadth first: never
/// one of the models of the items it holds or wears ([`Piece`]), whose sockets bear the same names,
/// as the original takes the creature's own bone (`0x555300`, `0x401AE0`). The Vampiress, whose
/// skeleton has no `Bone_weapon_01`, had a new weapon put on her shield's (#2512).
pub(super) fn own_bone(
    holder: Entity,
    wanted: &str,
    (children, names, pieces): (&Query<&Children>, &Query<&Name>, &Query<(), With<Piece>>),
) -> Option<Entity> {
    let mut queue = std::collections::VecDeque::from([holder]);
    while let Some(entity) = queue.pop_front() {
        let Ok(kids) = children.get(entity) else {
            continue;
        };
        for &kid in kids.iter() {
            if pieces.contains(kid) {
                continue;
            }
            if names.get(kid).is_ok_and(|name| name.as_str() == wanted) {
                return Some(kid);
            }
            queue.push_back(kid);
        }
    }
    None
}

/// Attaches each NPC's equipment, once its scene is ready and the item's glTF and its scene are
/// loaded: the item's socket bone (see [`bones`]) goes onto the NPC's own bone that holds it
/// ([`own_bone`]), a weapon in the left hand whose model lacks [`LEFT_SOCKET`] in the right where
/// the holder holds nothing there ([`moves_right`]), attached to `Bip01 R Hand` when the holder's
/// skeleton lacks `Bone_weapon_01` (`0x5555F3`–`0x55571A`; docs/decisions/items.md, "Moved
/// left-hand weapon attaches to Bip01 R Hand"). The item's scene is spawned
/// only once it is loaded, so that it spawns at once: a spawn put off to a later frame panics in
/// Bevy's spawner when its holder is despawned meanwhile, as a hero's is by a new game started at
/// once (#488).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
pub fn equip(
    mut commands: Commands,
    mut npcs: Query<(Entity, &mut Equipment, Option<&mut Arms>, Has<Showcase>)>,
    (gltfs, worlds, nodes, data): (
        Res<Assets<Gltf>>,
        Res<Assets<WorldAsset>>,
        Res<Assets<GltfNode>>,
        Option<Res<Npcs>>,
    ),
    (children, names, pieces): (Query<&Children>, Query<&Name>, Query<(), With<Piece>>),
    held: Query<(&Piece, &models::OrderedWith)>,
    (minds, heroes): (
        Query<&ai::Mind>,
        Query<&crate::model_effects::ItemType, With<crate::hero::Body>>,
    ),
) {
    let in_right = |piece: &Piece| piece.hand == Hand::Right && piece.mount.handed();
    for (npc, mut equipment, mut arms, figure) in &mut npcs {
        let mut right_held = equipment.0.iter().any(|item| in_right(&item.piece))
            || held
                .iter()
                .any(|(piece, with)| with.0 == npc && in_right(piece));
        equipment.0.retain_mut(|item| {
            if !item.ready {
                return true;
            }
            if item.waits > 0 {
                item.waits -= 1;
                return true;
            }
            let Some(gltf) = gltfs.get(&item.gltf) else {
                return true;
            };
            // A worn item's model (armour, or a fist weapon in a hand, `0x43EE30`) goes under its
            // wearer, its skinned meshes then bound to the wearer's bones ([`bind_worn`]).
            if matches!(item.piece.mount, Mount::Worn | Mount::HandWorn) {
                let Some(scene) = gltf.scenes.first().cloned() else {
                    return false;
                };
                if !worlds.contains(&scene) {
                    return true;
                }
                let mut piece = commands.spawn((
                    WorldAssetRoot(scene),
                    models::Source(item.gltf.clone()),
                    Transform::default(),
                    ChildOf(npc),
                    models::OrderedWith(npc),
                    WornBy(npc),
                    item.piece.clone(),
                ));
                if item.piece.mount == Mount::HandWorn {
                    piece.insert(Wielded(item.piece.hand));
                }
                if let Some(texture) = &item.texture {
                    piece.insert(Retexture(texture.clone()));
                }
                bevy::log::debug!("npcs: {npc} wears {}", piece.id());
                return false;
            }
            // A weapon in the left hand whose model lacks its socket goes into an empty right hand
            // (`0x5555F3`–`0x55560B`): it hangs by its `Bone_weapon_01` on the holder's own, else
            // on `Bip01 R Hand` (docs/decisions/items.md, "Left hand's weapon moved without the
            // kind's write"; docs/decisions/items.md, "Moved left-hand weapon attaches to Bip01 R
            // Hand"). Choice and export figures (`0x6F3E90`) never move left-hand items right.
            let moved = !figure
                && item.piece.hand == Hand::Left
                && item.piece.mount == Mount::Hand
                && !right_held
                && data
                    .as_deref()
                    .is_some_and(|data| data.moves_right(item.piece.item))
                && !has_left_socket(gltf, &nodes);
            let hand = if moved { Hand::Right } else { item.piece.hand };
            let creature = minds
                .get(npc)
                .ok()
                .map(|mind| mind.creature)
                .or_else(|| heroes.get(npc).ok().map(|kind| kind.0));
            let Some((socket, own, holder)) = (if figure {
                // `0x6F4044`–`0x6F4086`: slot 13 attaches category-5 weapons via `Bone_weapon_01`
                // else `Bip01 R Hand`, with neither `_OGRE` nor `GUARDS_WEAPONS` overrides.
                let is_weapon = data
                    .as_deref()
                    .and_then(|data| data.gear.get(&item.piece.item))
                    .is_none_or(|gear| gear.category == WEAPON);
                figure_bones(hand, item.piece.mount, is_weapon.then_some(RightBone::Own))
            } else {
                let right = data.as_deref().map_or_else(
                    || right_bone(item.piece.item, Some(WEAPON), false, creature),
                    |data| data.right_bone(item.piece.item, creature),
                );
                bones(hand, item.piece.mount, right, creature)
            }) else {
                // Its model is made, and joined to nothing (`0x44C670` refusing no bone).
                bevy::log::debug!("npcs: {npc}'s right hand holds no {}", item.piece.item);
                return false;
            };
            // In world mode (`0x44C670`, #3964), a missing socket or holder bone falls back to
            // bone 0 (`ROOT_BONE`). Choice and export figures (`0x6F4158`–`0x6F4162`) skip
            // attachment when either lookup fails.
            let item_pose = if figure {
                pose(gltf, &nodes, socket)
            } else {
                pose(gltf, &nodes, socket).or_else(|| pose(gltf, &nodes, ROOT_BONE))
            };
            let Some(pose) = item_pose else {
                bevy::log::warn!(
                    "npcs: {npc}'s item has neither {socket} nor {ROOT_BONE}; not held"
                );
                return false;
            };
            let named = |wanted: &str| own_bone(npc, wanted, (&children, &names, &pieces));
            let target = own.and_then(named).or_else(|| named(holder)).or_else(|| {
                (holder == "Bip01 L Forearm")
                    .then(|| named(LEFT_FOREARM_ALT))
                    .flatten()
            });
            let target = if figure {
                target
            } else {
                target.or_else(|| named(ROOT_BONE))
            };
            let Some(holder) = target else {
                bevy::log::warn!(
                    "npcs: {npc} has neither {holder} nor {ROOT_BONE}; its item not held"
                );
                return false;
            };
            let Some(scene) = gltf.scenes.first().cloned() else {
                return false;
            };
            if !worlds.contains(&scene) {
                return true;
            }
            if moved {
                bevy::log::debug!(
                    "npcs: {npc}'s {} lacks {LEFT_SOCKET} and goes into its empty right hand",
                    item.piece.item
                );
                item.piece.hand = Hand::Right;
                right_held = true;
                if let Some(arms) = arms.as_mut()
                    && let Some((held, _)) = arms
                        .holding
                        .iter_mut()
                        .find(|(held, _)| held.hand == Hand::Left && held.item == item.piece.item)
                {
                    held.hand = Hand::Right;
                }
            }
            let mut weapon = commands.spawn((
                WorldAssetRoot(scene),
                models::Source(item.gltf.clone()),
                Transform::from_matrix(pose.to_matrix().inverse()),
                ChildOf(holder),
                models::OrderedWith(npc),
                item.piece.clone(),
            ));
            if item.piece.mount == Mount::Back {
                weapon.insert(Shouldered);
            } else {
                weapon.insert(Wielded(item.piece.hand));
            }
            if let Some(texture) = &item.texture {
                weapon.insert(Retexture(texture.clone()));
            }
            bevy::log::debug!("npcs: {npc} wields {} in {holder}", weapon.id());
            false
        });
        if equipment.0.is_empty() {
            commands.entity(npc).remove::<Equipment>();
        }
    }
}

/// A node's place in its model by the chain of nodes from the root: the whole of their
/// transforms, scales included, and the product of their rotations alone.
#[derive(Clone, Copy)]
pub(super) struct Chain {
    pub(super) whole: Affine3A,
    pub(super) rotation: Quat,
}

impl Chain {
    pub(super) const ROOT: Self = Self {
        whole: Affine3A::IDENTITY,
        rotation: Quat::IDENTITY,
    };

    /// The place of a child whose own transform is `local`.
    pub(super) fn then(self, local: &Transform) -> Self {
        Self {
            whole: self.whole * local.compute_affine(),
            rotation: self.rotation * local.rotation,
        }
    }

    /// The node's position and orientation, without a scale: the position by the whole chain,
    /// so that the scales above the node place it, and the orientation by the rotations.
    pub(super) fn pose(self) -> Transform {
        Transform::from_translation(self.whole.translation.into()).with_rotation(self.rotation)
    }
}

/// The pose of the node named `name` in a glTF's scene, from its root: its position and
/// orientation alone ([`Chain::pose`]). The scale of the sockets takes no part: the dark elves'
/// blades have sockets of scale 0.23 and meshes as long as a sword's (**hypothesis**: the
/// client's attach takes the components of mask `0x3F`, `0x44C670`, which by these models are
/// the position and the orientation). The scales of the nodes above a socket do place it: the
/// daggers' `Bone_weapon_01` lies under a node of scale 0.4, and placed without it they were held
/// a hand's width off their grip (#814). In every item the socket's whole transform is a rotation
/// times a uniform scale, the rotation that the product of the chain's rotations gives.
pub(super) fn pose(gltf: &Gltf, nodes: &Assets<GltfNode>, name: &str) -> Option<Transform> {
    let all: Vec<&GltfNode> = gltf
        .nodes
        .iter()
        .filter_map(|node| nodes.get(node))
        .collect();
    let children: HashSet<usize> = all
        .iter()
        .flat_map(|node| node.children.iter().filter_map(|child| nodes.get(child)))
        .map(|child| child.index)
        .collect();
    let mut stack: Vec<(&GltfNode, Chain)> = all
        .into_iter()
        .filter(|node| !children.contains(&node.index))
        .map(|node| (node, Chain::ROOT))
        .collect();
    while let Some((node, parent)) = stack.pop() {
        let placed = parent.then(&node.transform);
        if node.name == name {
            return Some(placed.pose());
        }
        stack.extend(
            node.children
                .iter()
                .filter_map(|child| nodes.get(child))
                .map(|child| (child, placed)),
        );
    }
    None
}

/// Gives the meshes of a placed model that has just spawned its item's texture, each glTF
/// material copied once per texture with that texture as its base colour, and attaches its item
/// type's model effect (`0x406510`, `0x426450`, `0x4262D0`, `0x426520`; docs/re/drawing.md, "The
/// models' effects") by its item slot ([`Piece`], [`crate::model_effects::ItemType`], or
/// [`crate::drops::Lying`]): kind 9 (`models::Bands`), kinds 1 to 4 or 8 (`models::Effect`, with
/// kind 1's glow), and kind 5 (`models::Pulse`); the interface (`backpack::Matte`, `0x40F270`)
/// takes kinds 1 to 4 alone. A model takes its effect whatever the options' detail, which chooses
/// as it draws whether the effect is shown (`model_effects::shown`, #2943): `models` and
/// `backpack::layer` keep a mesh's plain material beside its effect's.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's query names the components it reads"
)]
pub fn retexture(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    models: Query<(
        Option<&Retexture>,
        Option<&Piece>,
        Option<&crate::model_effects::ItemType>,
        Option<&crate::drops::Lying>,
        Has<crate::backpack::Matte>,
    )>,
    children: Query<&Children>,
    mut meshes: Query<(
        &bevy::prelude::Mesh3d,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
    (mut materials, mut retextured): (ResMut<Assets<StandardMaterial>>, ResMut<Retextured>),
    (table, assets, mut effects): (
        Option<Res<crate::model_effects::Table>>,
        Res<AssetServer>,
        ResMut<crate::model_effects::Materials>,
    ),
) {
    let Ok((retexture, piece, item_type, lying, flat)) = models.get(ready.entity) else {
        return;
    };
    let item = piece
        .map(Piece::item)
        .or_else(|| item_type.map(|item| item.0))
        .or_else(|| lying.map(|lying| lying.dropped.item));
    let effects_of = item
        .zip(table.as_deref())
        .and_then(|(item, table)| table.of(item).map(|effect| (effect, table)));
    let effect = effects_of
        .map(|(effect, _)| effect)
        .filter(|&(kind, _)| !flat && kind == crate::model_effects::RUNNING_BANDS);
    // The kinds 1 to 4's effect, and the kind 1's glow, under every mesh, and the kind 8's
    // outside the interface (#1850).
    let under = effects_of
        .filter(|&((kind, _), _)| {
            crate::model_effects::under(kind) || (!flat && kind == crate::model_effects::HOLOGRAM)
        })
        .map(|((kind, texture), table)| effects.under(kind, (texture, table.glow()), &assets));
    // The kind 5's pulse over every mesh (#1850).
    let pulse = effects_of
        .filter(|&((kind, _), _)| !flat && kind == crate::model_effects::PULSE)
        .map(|((_, texture), _)| effects.pulse(texture, &assets));
    if retexture.is_none() && effect.is_none() && under.is_none() && pulse.is_none() {
        return;
    }
    for entity in children.iter_descendants(ready.entity) {
        let Ok((mesh, mut material)) = meshes.get_mut(entity) else {
            continue;
        };
        if let Some(under) = &under {
            commands.entity(entity).insert(under.clone());
        }
        if let Some(pulse) = &pulse {
            commands.entity(entity).insert(pulse.clone());
        }
        if let Some((_, texture)) = effect
            && crate::model_effects::first_primitive(&assets, mesh)
            && let Some(bands) =
                effects.running_bands(&material.0, texture, (&assets, &mut materials))
        {
            commands.entity(entity).insert(models::Bands(bands));
        }
        let Some(Retexture(texture)) = retexture else {
            continue;
        };
        let key = (material.0.id(), texture.id());
        let handle = match retextured
            .0
            .get(&key)
            .copied()
            .and_then(|id| materials.get_strong_handle(id))
        {
            Some(handle) => handle,
            None => {
                let Some(original) = materials.get(&material.0) else {
                    continue;
                };
                let mut copy = original.clone();
                copy.base_color_texture = Some(texture.clone());
                let handle = materials.add(copy);
                retextured.0.insert(key, handle.id());
                handle
            }
        };
        material.0 = handle;
    }
}
