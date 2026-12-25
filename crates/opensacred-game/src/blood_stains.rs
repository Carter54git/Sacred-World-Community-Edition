//! Per-vertex red blood spatter on wounded creature models (`cGranny`, `0x402560`, `0x402490`,
//! `0x402470`; docs/re/saves.md, "The file"): on any strike of at least a fiftieth of its target's
//! most health (`opensacred_rules::particles::blow_bleeds`), [`stain`] claims or reuses a slot in
//! the shared pool ([`Slots`], [`MAX_SLOTS`]) for a random own sub-mesh below [`MAX_VERTICES`]
//! vertices and paints one random triangle's three vertices red ([`RED_MIN`], [`RED_SPAN`]).
//!
//! [`Wash`] restores the original unstained mesh handles and frees the creature's slots on
//! creature event 6 heals, passive regeneration reaching full health, hero respawn, Vampiress form
//! changes and changeling transforms; despawning frees them via [`release`]. Active stains persist
//! across saves as part `0x94` ([`SavedStains`], [`saved`], [`again`]) and are wired by
//! [`BloodStainsPlugin`].

use std::collections::HashMap;

use bevy::ecs::entity::{EntityMapper, MapEntities};
use bevy::mesh::{Indices, VertexAttributeValues};
use bevy::prelude::*;
use bevy::world_serialization::WorldAssetRoot;
use opensacred_rules::particles::blow_bleeds;

use crate::fight::Struck;
use crate::frame::{Playing, Step, Unpaused};
use crate::game::AppState;
use crate::models::{Fringe, OrderedWith, Source, Spawned, Unplaced, WithEffect};
use crate::shadows::{MaskCopy, NoShadow, Shadow};
use crate::spawning::Rng;

/// Secondary mesh copies spawned beside a model's own visual glTF meshes (`models`, `shadows`,
/// `skins`), excluded from per-vertex blood staining.
type SecondaryCopy = Or<(
    With<Fringe>,
    With<WithEffect>,
    With<Shadow>,
    With<MaskCopy>,
    With<NoShadow>,
)>;

/// Number of global blood-stain slots (`0xA23FC0`, allocation mask `0xAA42C0`).
pub(crate) const MAX_SLOTS: usize = 32;
/// Exclusive vertex limit per sub-mesh eligible for vertex blood spatter (`0x402560`).
pub(crate) const MAX_VERTICES: usize = 4_096;
/// Minimum red channel byte painted onto a stained triangle's vertices (`0x402560`).
const RED_MIN: u8 = 200;
/// Span of random red channel bytes added to [`RED_MIN`] (`0x402560`).
const RED_SPAN: u32 = 56;
/// Dice seed for choosing sub-meshes, triangles and red channel values.
const SEED: usize = 0x402560;

/// Global 32-slot allocation mask (`0xAA42C0`), one bit per stained sub-mesh across all creatures.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slots {
    /// Bitmask of currently occupied slots (bits `0..32`).
    mask: u32,
}

impl Slots {
    /// Whether all [`MAX_SLOTS`] slots are currently occupied (`0xAA42C0 == 0xFFFFFFFF`).
    pub fn is_full(&self) -> bool {
        self.mask == u32::MAX
    }

    /// Current 32-bit allocation mask (`0xAA42C0`).
    #[cfg(test)]
    pub fn mask(&self) -> u32 {
        self.mask
    }

    /// Claims the lowest free slot bit (`0..MAX_SLOTS`), returning its index or `None` when full.
    fn claim(&mut self) -> Option<u8> {
        if self.is_full() {
            return None;
        }
        let zeros = (!self.mask).trailing_zeros();
        if usize::try_from(zeros).ok().is_none_or(|b| b >= MAX_SLOTS) {
            return None;
        }
        let bit = u8::try_from(zeros).ok()?;
        self.mask |= 1_u32 << bit;
        Some(bit)
    }

    /// Releases every slot bit present in `mask` (`0x402470`, `0x402490`).
    fn release(&mut self, mask: u32) {
        self.mask &= !mask;
    }
}

/// Dice used by [`stain`] to choose sub-meshes, triangles and red channel bytes.
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(SEED))
    }
}

/// Washes all per-vertex blood stains off a creature and frees its [`Slots`] bits
/// (`0x402490(mask, 0xFF)`, `0x402470(mask)`).
#[derive(Event, Clone, Copy, Debug)]
pub(crate) struct Wash(pub(crate) Entity);

/// One stained sub-mesh belonging to a creature (`0xA23FC0` slot entry).
#[derive(Clone, Debug)]
struct StainedMesh {
    /// Slot index in [`Slots`] (`0..32`).
    slot: u8,
    /// Deterministic index among the creature's own glTF sub-meshes.
    sub_mesh: u16,
    /// Entity holding the sub-mesh's [`Mesh3d`].
    entity: Entity,
    /// Original unstained shared mesh handle, restored on [`Wash`].
    original: Handle<Mesh>,
    /// Private cloned mesh handle carrying vertex colour data.
    stained: Handle<Mesh>,
    /// Vertex count of the sub-mesh (`+0x04`).
    vertices: u16,
    /// Sorted unique `(vertex_index, red)` pairs (`red` in `200..=255`).
    stains: Vec<(u16, u8)>,
}

/// Active per-vertex blood stains held by a creature (`cObject3D +0x5C`).
#[derive(Component, Default, Clone, Debug)]
pub struct BloodStains {
    /// Stained sub-meshes currently bound on this creature.
    meshes: Vec<StainedMesh>,
}

impl BloodStains {
    /// Bitmask of all [`Slots`] bits held by this creature (`cObject3D +0x5C`).
    pub fn mask(&self) -> u32 {
        self.meshes
            .iter()
            .fold(0_u32, |acc, entry| acc | (1_u32 << entry.slot))
    }

    /// Whether no stained sub-meshes are held.
    pub fn is_empty(&self) -> bool {
        self.meshes.is_empty()
    }

    /// Serialisable form of this creature's stained sub-meshes.
    fn saved_meshes(&self) -> Vec<SavedMeshStains> {
        self.meshes
            .iter()
            .map(|entry| SavedMeshStains {
                sub_mesh: entry.sub_mesh,
                vertices: entry.vertices,
                stains: entry.stains.clone(),
            })
            .collect()
    }
}

/// Loaded blood stains waiting for a creature's model to finish [`crate::models::convert`].
#[derive(Component, Clone, Debug)]
pub struct PendingStains {
    /// Saved per-sub-mesh stain records to apply once the model is ready.
    meshes: Vec<SavedMeshStains>,
}

/// One stained sub-mesh as a save keeps it (part `0x94`, `0x403EA0`).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SavedMeshStains {
    /// Deterministic index among the creature's own glTF sub-meshes (`+0x00`).
    pub sub_mesh: u16,
    /// Expected vertex count of the sub-mesh (`+0x04`).
    pub vertices: u16,
    /// Stained `(vertex_index, red)` pairs (`0xFFrr0000`, all other vertices white).
    pub stains: Vec<(u16, u8)>,
}

/// A creature's per-vertex blood stains as a save keeps them (part `0x94`, `0x403EA0`).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SavedStains {
    /// Stained creature, serialised by its save name (`crate::names::required`).
    #[serde(with = "crate::names::required")]
    pub creature: Entity,
    /// Stained sub-meshes belonging to `creature`.
    pub meshes: Vec<SavedMeshStains>,
}

impl MapEntities for SavedStains {
    fn map_entities<E: EntityMapper>(&mut self, mapper: &mut E) {
        self.creature = mapper.get_mapped(self.creature);
    }
}

/// Collects every stained creature's vertex blood spatter in `world` for saving (part `0x94`,
/// `0x403EA0`).
pub(crate) fn saved(world: &mut World) -> Vec<SavedStains> {
    let mut query = world.query::<(Entity, Option<&BloodStains>, Option<&PendingStains>)>();
    query
        .iter(world)
        .filter_map(|(creature, active, pending)| {
            let meshes = match (active, pending) {
                (Some(stains), _) if !stains.is_empty() => stains.saved_meshes(),
                (_, Some(pending)) if !pending.meshes.is_empty() => pending.meshes.clone(),
                _ => return None,
            };
            Some(SavedStains { creature, meshes })
        })
        .collect()
}

/// Attaches a loaded save's vertex blood stains to their creatures so [`apply_saved`] paints them
/// once their models spawn (part `0x94`, `0x403EA0`).
pub(crate) fn again(world: &mut World, stains: Vec<SavedStains>) {
    for saved in stains {
        if saved.meshes.is_empty() || crate::names::found(Some(saved.creature)).is_none() {
            continue;
        }
        if let Ok(mut entity) = world.get_entity_mut(saved.creature) {
            entity.insert(PendingStains {
                meshes: saved.meshes,
            });
        }
    }
}

/// Linear RGBA vertex colour corresponding to `0xFFrr0000` modulated in sRGB (`0x402560`,
/// `standard.wesl`).
fn stain_rgba(red: u8) -> [f32; 4] {
    Color::srgb_u8(red, 0, 0).to_linear().to_f32_array()
}

/// Records `(vertex, red)` into the sorted unique `stains` list.
fn upsert_stain(stains: &mut Vec<(u16, u8)>, vertex: u16, red: u8) {
    match stains.binary_search_by_key(&vertex, |&(idx, _)| idx) {
        Ok(pos) => stains[pos].1 = red,
        Err(pos) => stains.insert(pos, (vertex, red)),
    }
}

/// Number of triangles in `mesh`, or 0 when the mesh has no drawable triangles.
fn triangle_count(mesh: &Mesh) -> usize {
    match mesh.indices() {
        Some(Indices::U16(indices)) => indices.len() / 3,
        Some(Indices::U32(indices)) => indices.len() / 3,
        None => mesh.count_vertices() / 3,
    }
}

/// Three vertex indices of triangle `triangle` in `mesh`, validated against `vertex_count`.
fn triangle_vertices(mesh: &Mesh, triangle: usize, vertex_count: usize) -> Option<[u16; 3]> {
    let base = triangle.checked_mul(3)?;
    let raw = match mesh.indices() {
        Some(Indices::U16(indices)) => [
            usize::from(*indices.get(base)?),
            usize::from(*indices.get(base + 1)?),
            usize::from(*indices.get(base + 2)?),
        ],
        Some(Indices::U32(indices)) => [
            usize::try_from(*indices.get(base)?).ok()?,
            usize::try_from(*indices.get(base + 1)?).ok()?,
            usize::try_from(*indices.get(base + 2)?).ok()?,
        ],
        None => [base, base + 1, base + 2],
    };
    if raw.iter().any(|&idx| idx >= vertex_count) {
        return None;
    }
    Some([
        u16::try_from(raw[0]).ok()?,
        u16::try_from(raw[1]).ok()?,
        u16::try_from(raw[2]).ok()?,
    ])
}

/// Builds a cloned `Mesh` with vertex colours initialised to white (`0xFFFFFFFF`) and painted
/// with `stains`.
fn build_stained_mesh(original: &Mesh, vertex_count: usize, stains: &[(u16, u8)]) -> Mesh {
    let mut colours = vec![[1.0_f32; 4]; vertex_count];
    for &(vertex, red) in stains {
        if let Some(slot) = colours.get_mut(usize::from(vertex)) {
            *slot = stain_rgba(red);
        }
    }
    let mut cloned = original.clone();
    cloned.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    cloned
}

/// Updates stained vertices in place on an already cloned mesh's vertex colour attribute.
fn paint_vertices_on(mesh: &mut Mesh, vertices: [u16; 3], red: u8) {
    let colour = stain_rgba(red);
    if let Some(VertexAttributeValues::Float32x4(colours)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
    {
        for vertex in vertices {
            if let Some(slot) = colours.get_mut(usize::from(vertex)) {
                *slot = colour;
            }
        }
    }
}

/// Query filter matching attached sub-model roots (`Source`, `OrderedWith`).
type SubModel = Or<(With<Source>, With<OrderedWith>)>;

/// Query item for entities waiting to reapply saved per-vertex blood stains.
type PendingRow<'a> = (
    Entity,
    &'a PendingStains,
    Option<&'a WorldAssetRoot>,
    Has<Spawned>,
    Has<Unplaced>,
);

/// Own glTF sub-mesh entities of `root` in deterministic depth-first order, skipping attached
/// sub-models (`Source`, `OrderedWith`) and secondary draw copies (`Fringe`, `WithEffect`,
/// `Shadow`, `MaskCopy`, `NoShadow`).
fn own_meshes(
    root: Entity,
    children: &Query<&Children>,
    sub_models: &Query<(), SubModel>,
    copies: &Query<(), SecondaryCopy>,
    mesh_entities: &Query<&mut Mesh3d>,
) -> Vec<(u16, Entity)> {
    let mut result = Vec::new();
    let mut stack = vec![root];
    while let Some(entity) = stack.pop() {
        if (entity != root && sub_models.contains(entity)) || copies.contains(entity) {
            continue;
        }
        if mesh_entities.contains(entity)
            && let Ok(index) = u16::try_from(result.len())
        {
            result.push((index, entity));
        }
        if let Ok(kids) = children.get(entity) {
            for child in kids.iter().rev() {
                stack.push(child);
            }
        }
    }
    result
}

/// Sets `Mesh3d` on `mesh_entity` and on any direct [`Fringe`] child to `handle`.
fn set_mesh_with_fringes(
    mesh_entity: Entity,
    handle: &Handle<Mesh>,
    children: &Query<&Children>,
    fringes: &Query<(), With<Fringe>>,
    mesh_entities: &mut Query<&mut Mesh3d>,
) {
    if let Ok(mut mesh3d) = mesh_entities.get_mut(mesh_entity) {
        mesh3d.0 = handle.clone();
    }
    if let Ok(kids) = children.get(mesh_entity) {
        for &child in kids {
            if fringes.contains(child)
                && let Ok(mut mesh3d) = mesh_entities.get_mut(child)
            {
                mesh3d.0 = handle.clone();
            }
        }
    }
}

/// Resets the global slot mask when entering or leaving a game.
fn reset(mut slots: ResMut<Slots>) {
    *slots = Slots::default();
}

/// Frees a creature's [`Slots`] bits whenever its [`BloodStains`] is removed or the creature is
/// despawned (`0x44A498`, `0x402470`, `0x402490`).
fn release(
    removed: On<Remove<BloodStains>>,
    stains: Query<&BloodStains>,
    mut slots: ResMut<Slots>,
) {
    if let Ok(stains) = stains.get(removed.entity) {
        slots.release(stains.mask());
    }
}

/// Washes all per-vertex blood stains off the target of [`Wash`], restoring its original unstained
/// meshes and freeing its slots (`0x402490(mask, 0xFF)`, `0x402470(mask)`).
fn on_wash(
    wash: On<Wash>,
    mut commands: Commands,
    stains: Query<&BloodStains>,
    children: Query<&Children>,
    fringes: Query<(), With<Fringe>>,
    mut mesh_entities: Query<&mut Mesh3d>,
) {
    let entity = wash.0;
    if let Ok(stains) = stains.get(entity) {
        for entry in &stains.meshes {
            set_mesh_with_fringes(
                entry.entity,
                &entry.original,
                &children,
                &fringes,
                &mut mesh_entities,
            );
        }
    }
    if let Ok(mut entity_commands) = commands.get_entity(entity) {
        entity_commands.try_remove::<(BloodStains, PendingStains)>();
    }
}

/// Stains one random triangle of one random eligible own sub-mesh on each creature struck for at
/// least `⌊max_health / 50⌋` damage (`0x5325FB`–`0x532711`, `0x402560`).
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn stain(
    mut commands: Commands,
    mut blows: MessageReader<Struck>,
    mut slots: ResMut<Slots>,
    mut dice: ResMut<Dice>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut stained: Query<&mut BloodStains>,
    pending: Query<(), With<PendingStains>>,
    children: Query<&Children>,
    sub_models: Query<(), SubModel>,
    copies: Query<(), SecondaryCopy>,
    fringes: Query<(), With<Fringe>>,
    mut mesh_entities: Query<&mut Mesh3d>,
) {
    let mut added: HashMap<Entity, BloodStains> = HashMap::new();
    for blow in blows.read() {
        if !blow_bleeds(blow.damage, blow.most) || pending.contains(blow.target) {
            continue;
        }
        if slots.is_full() {
            continue;
        }
        let candidates = own_meshes(blow.target, &children, &sub_models, &copies, &mesh_entities);
        let eligible: Vec<(u16, Entity, usize, usize)> = candidates
            .into_iter()
            .filter_map(|(sub_mesh, mesh_entity)| {
                let handle = &mesh_entities.get(mesh_entity).ok()?.0;
                let mesh = meshes.get(handle)?;
                let vertices = mesh.count_vertices();
                let triangles = triangle_count(mesh);
                (vertices > 0 && vertices < MAX_VERTICES && triangles > 0).then_some((
                    sub_mesh,
                    mesh_entity,
                    vertices,
                    triangles,
                ))
            })
            .collect();
        let Ok(count) = u32::try_from(eligible.len()) else {
            continue;
        };
        if count == 0 {
            continue;
        }
        let pick = usize::try_from(dice.0.below(count)).unwrap_or(0);
        let (sub_mesh, mesh_entity, vertex_count, triangles) = eligible[pick];
        let Ok(tri_count) = u32::try_from(triangles) else {
            continue;
        };
        let triangle = usize::try_from(dice.0.below(tri_count)).unwrap_or(0);
        let red = RED_MIN + u8::try_from(dice.0.below(RED_SPAN)).unwrap_or(0);

        let Ok(handle) = mesh_entities.get(mesh_entity).map(|m| m.0.clone()) else {
            continue;
        };
        let Some(verts) = meshes
            .get(&handle)
            .and_then(|mesh| triangle_vertices(mesh, triangle, vertex_count))
        else {
            continue;
        };

        if let Some(entry) = stained
            .get_mut(blow.target)
            .ok()
            .and_then(|existing| {
                existing
                    .into_inner()
                    .meshes
                    .iter_mut()
                    .find(|e| e.sub_mesh == sub_mesh)
            })
            .or_else(|| {
                added.get_mut(&blow.target).and_then(|existing| {
                    existing.meshes.iter_mut().find(|e| e.sub_mesh == sub_mesh)
                })
            })
        {
            for v in verts {
                upsert_stain(&mut entry.stains, v, red);
            }
            if let Some(mut mesh) = meshes.get_mut(&entry.stained) {
                paint_vertices_on(&mut mesh, verts, red);
            }
            continue;
        }

        let Some(slot) = slots.claim() else {
            continue;
        };
        let Some(base_mesh) = meshes.get(&handle) else {
            slots.release(1_u32 << slot);
            continue;
        };
        let mut stain_list = Vec::with_capacity(3);
        for v in verts {
            upsert_stain(&mut stain_list, v, red);
        }
        let cloned = build_stained_mesh(base_mesh, vertex_count, &stain_list);
        let stained_handle = meshes.add(cloned);
        set_mesh_with_fringes(
            mesh_entity,
            &stained_handle,
            &children,
            &fringes,
            &mut mesh_entities,
        );
        let entry = StainedMesh {
            slot,
            sub_mesh,
            entity: mesh_entity,
            original: handle,
            stained: stained_handle,
            vertices: u16::try_from(vertex_count).unwrap_or(u16::MAX),
            stains: stain_list,
        };
        if let Ok(mut existing) = stained.get_mut(blow.target) {
            existing.meshes.push(entry);
        } else {
            added.entry(blow.target).or_default().meshes.push(entry);
        }
    }
    for (entity, new_stains) in added {
        if let Ok(mut entity_commands) = commands.get_entity(entity) {
            entity_commands.try_insert(new_stains);
        } else {
            slots.release(new_stains.mask());
        }
    }
}

/// Applies loaded [`PendingStains`] once each creature's model has spawned and been converted by
/// [`crate::models::convert`] (part `0x94`, `0x403EA0`).
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn apply_saved(
    mut commands: Commands,
    pending: Query<PendingRow<'_>>,
    mut slots: ResMut<Slots>,
    mut meshes: ResMut<Assets<Mesh>>,
    children: Query<&Children>,
    sub_models: Query<(), SubModel>,
    copies: Query<(), SecondaryCopy>,
    fringes: Query<(), With<Fringe>>,
    mut mesh_entities: Query<&mut Mesh3d>,
) {
    for (entity, saved, asset_root, spawned, unplaced) in &pending {
        if asset_root.is_some() && (!spawned || unplaced) {
            continue;
        }
        let own = own_meshes(entity, &children, &sub_models, &copies, &mesh_entities);
        let mut applied = Vec::new();
        for saved_mesh in &saved.meshes {
            if saved_mesh.stains.is_empty()
                || applied
                    .iter()
                    .any(|e: &StainedMesh| e.sub_mesh == saved_mesh.sub_mesh)
            {
                continue;
            }
            let Some(&(_, mesh_entity)) = own.iter().find(|&&(idx, _)| idx == saved_mesh.sub_mesh)
            else {
                continue;
            };
            let Ok(original_handle) = mesh_entities.get(mesh_entity).map(|m| m.0.clone()) else {
                continue;
            };
            let Some(base_mesh) = meshes.get(&original_handle) else {
                continue;
            };
            let vertex_count = base_mesh.count_vertices();
            if vertex_count == 0
                || vertex_count >= MAX_VERTICES
                || usize::from(saved_mesh.vertices) != vertex_count
            {
                continue;
            }
            let Some(slot) = slots.claim() else {
                break;
            };
            let mut stain_list = Vec::with_capacity(saved_mesh.stains.len());
            for &(v, red) in &saved_mesh.stains {
                if usize::from(v) < vertex_count {
                    upsert_stain(&mut stain_list, v, red);
                }
            }
            if stain_list.is_empty() {
                slots.release(1_u32 << slot);
                continue;
            }
            let cloned = build_stained_mesh(base_mesh, vertex_count, &stain_list);
            let stained_handle = meshes.add(cloned);
            set_mesh_with_fringes(
                mesh_entity,
                &stained_handle,
                &children,
                &fringes,
                &mut mesh_entities,
            );
            applied.push(StainedMesh {
                slot,
                sub_mesh: saved_mesh.sub_mesh,
                entity: mesh_entity,
                original: original_handle,
                stained: stained_handle,
                vertices: saved_mesh.vertices,
                stains: stain_list,
            });
        }
        if let Ok(mut entity_commands) = commands.get_entity(entity) {
            entity_commands.try_remove::<PendingStains>();
            if !applied.is_empty() {
                entity_commands.try_insert(BloodStains { meshes: applied });
            }
        }
    }
}

/// Per-vertex blood spatter on wounded creature models and its save/load support.
pub struct BloodStainsPlugin;

impl Plugin for BloodStainsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Slots>()
            .init_resource::<Dice>()
            .add_observer(release)
            .add_observer(on_wash)
            .add_systems(OnEnter(AppState::InGame), reset)
            .add_systems(OnExit(AppState::InGame), reset)
            .add_systems(
                Update,
                (
                    apply_saved.after(Step::Models),
                    stain.in_set(Unpaused).after(apply_saved),
                )
                    .in_set(Playing),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::RenderAssetUsages;
    use bevy::mesh::PrimitiveTopology;

    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            AssetPlugin::default(),
        ))
        .init_asset::<Mesh>()
        .insert_state(AppState::InGame)
        .add_message::<Struck>()
        .add_plugins(crate::frame::FramePlugin)
        .add_plugins(BloodStainsPlugin);
        app.update();
        app
    }

    fn quad_mesh() -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::all())
            .with_inserted_attribute(
                Mesh::ATTRIBUTE_POSITION,
                vec![
                    [0.0, 0.0, 0.0],
                    [1.0, 0.0, 0.0],
                    [1.0, 1.0, 0.0],
                    [0.0, 1.0, 0.0],
                ],
            )
            .with_inserted_indices(Indices::U16(vec![0, 1, 2, 0, 2, 3]))
    }

    fn big_mesh(vertices: usize) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::all())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0, 0.0, 0.0]; vertices])
            .with_inserted_indices(Indices::U16(vec![0, 1, 2]))
    }

    fn strike(target: Entity, damage: u32, most: u32) -> Struck {
        Struck {
            target,
            attacker: None,
            damage,
            health: most.saturating_sub(damage),
            most,
            shooter: None,
            through: None,
        }
    }

    #[test]
    fn blow_above_fiftieth_stains_one_triangle_and_below_does_not() {
        let mut app = test_app();
        let original = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(quad_mesh());
        let creature = app.world_mut().spawn_empty().id();
        let mesh_child = app
            .world_mut()
            .spawn((Mesh3d(original.clone()), ChildOf(creature)))
            .id();

        // Below 1/50 of max health: leaves mesh completely unstained.
        app.world_mut().write_message(strike(creature, 1, 100));
        app.update();
        assert!(app.world().get::<BloodStains>(creature).is_none());
        assert_eq!(app.world().resource::<Slots>().mask(), 0);
        assert_eq!(app.world().get::<Mesh3d>(mesh_child).unwrap().0, original);

        // At 1/50 of max health (2 of 100): claims slot 0, clones mesh, paints 3 vertices red.
        app.world_mut().write_message(strike(creature, 2, 100));
        app.update();
        let stains = app
            .world()
            .get::<BloodStains>(creature)
            .expect("creature should be stained");
        assert_eq!(stains.mask(), 1);
        assert_eq!(app.world().resource::<Slots>().mask(), 1);
        assert_eq!(stains.meshes.len(), 1);
        assert_eq!(stains.meshes[0].stains.len(), 3);
        for &(_, red) in &stains.meshes[0].stains {
            assert!(red >= RED_MIN);
        }

        // Original shared mesh remains unstained while child's cloned mesh has ATTRIBUTE_COLOR.
        let meshes = app.world().resource::<Assets<Mesh>>();
        assert!(
            meshes
                .get(&original)
                .unwrap()
                .attribute(Mesh::ATTRIBUTE_COLOR)
                .is_none()
        );
        let swapped = &app.world().get::<Mesh3d>(mesh_child).unwrap().0;
        assert_ne!(swapped, &original);
        let Some(VertexAttributeValues::Float32x4(colours)) = meshes
            .get(swapped)
            .unwrap()
            .attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("stained mesh should carry Float32x4 vertex colours");
        };
        assert_eq!(colours.len(), 4);
        let red_count = colours
            .iter()
            .filter(|c| c[0] > 0.5 && c[1] == 0.0 && c[2] == 0.0 && c[3] == 1.0)
            .count();
        let white_count = colours.iter().filter(|&&c| c == [1.0; 4]).count();
        assert_eq!((red_count, white_count), (3, 1));
    }

    #[test]
    fn sub_mesh_at_or_above_vertex_limit_and_held_items_are_skipped() {
        let mut app = test_app();
        let too_big = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(big_mesh(MAX_VERTICES));
        let weapon_mesh = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(quad_mesh());
        let creature = app.world_mut().spawn_empty().id();
        app.world_mut()
            .spawn((Mesh3d(too_big.clone()), ChildOf(creature)));
        let weapon = app
            .world_mut()
            .spawn((OrderedWith(creature), ChildOf(creature)))
            .id();
        let weapon_child = app
            .world_mut()
            .spawn((Mesh3d(weapon_mesh.clone()), ChildOf(weapon)))
            .id();

        app.world_mut().write_message(strike(creature, 50, 100));
        app.update();
        assert!(app.world().get::<BloodStains>(creature).is_none());
        assert_eq!(app.world().resource::<Slots>().mask(), 0);
        assert_eq!(
            app.world().get::<Mesh3d>(weapon_child).unwrap().0,
            weapon_mesh
        );
    }

    #[test]
    fn wash_restores_original_mesh_and_frees_slot() {
        let mut app = test_app();
        let original = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(quad_mesh());
        let creature = app.world_mut().spawn_empty().id();
        let mesh_child = app
            .world_mut()
            .spawn((Mesh3d(original.clone()), ChildOf(creature)))
            .id();

        app.world_mut().write_message(strike(creature, 10, 100));
        app.update();
        assert_eq!(app.world().resource::<Slots>().mask(), 1);
        assert_ne!(app.world().get::<Mesh3d>(mesh_child).unwrap().0, original);

        app.world_mut().trigger(Wash(creature));
        app.update();
        assert!(app.world().get::<BloodStains>(creature).is_none());
        assert_eq!(app.world().resource::<Slots>().mask(), 0);
        assert_eq!(app.world().get::<Mesh3d>(mesh_child).unwrap().0, original);
    }

    #[test]
    fn despawning_stained_creature_frees_slot() {
        let mut app = test_app();
        let original = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(quad_mesh());
        let creature = app.world_mut().spawn_empty().id();
        app.world_mut().spawn((Mesh3d(original), ChildOf(creature)));

        app.world_mut().write_message(strike(creature, 10, 100));
        app.update();
        assert_eq!(app.world().resource::<Slots>().mask(), 1);

        app.world_mut().despawn(creature);
        app.update();
        assert_eq!(app.world().resource::<Slots>().mask(), 0);
    }

    #[test]
    fn thirty_two_slot_cap_matches_allocation_mask() {
        let mut app = test_app();
        let original = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(quad_mesh());
        let mut creatures = Vec::new();
        for _ in 0..=MAX_SLOTS {
            let creature = app.world_mut().spawn_empty().id();
            app.world_mut()
                .spawn((Mesh3d(original.clone()), ChildOf(creature)));
            creatures.push(creature);
        }
        for &creature in &creatures {
            app.world_mut().write_message(strike(creature, 10, 100));
        }
        app.update();
        assert_eq!(app.world().resource::<Slots>().mask(), u32::MAX);
        assert!(
            app.world()
                .get::<BloodStains>(creatures[MAX_SLOTS])
                .is_none()
        );

        // Washing one creature frees its slot so the 33rd creature can now claim it.
        app.world_mut().trigger(Wash(creatures[0]));
        app.update();
        assert_eq!(app.world().resource::<Slots>().mask(), !1_u32);

        app.world_mut()
            .write_message(strike(creatures[MAX_SLOTS], 10, 100));
        app.update();
        assert_eq!(app.world().resource::<Slots>().mask(), u32::MAX);
        assert_eq!(
            app.world()
                .get::<BloodStains>(creatures[MAX_SLOTS])
                .unwrap()
                .mask(),
            1
        );
    }

    #[test]
    fn save_and_load_round_trips_vertex_blood_stains() {
        let mut saved_app = test_app();
        let original = saved_app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(quad_mesh());
        let creature = saved_app.world_mut().spawn_empty().id();
        saved_app
            .world_mut()
            .spawn((Mesh3d(original), ChildOf(creature)));

        saved_app
            .world_mut()
            .write_message(strike(creature, 10, 100));
        saved_app.update();
        let expected_stains = saved_app
            .world()
            .get::<BloodStains>(creature)
            .unwrap()
            .saved_meshes();

        let dumped = saved(saved_app.world_mut());
        assert_eq!(dumped.len(), 1);
        assert_eq!(dumped[0].meshes, expected_stains);

        // Restore into a fresh world onto a newly spawned entity mapped from the saved one.
        let mut loaded_app = test_app();
        let fresh_mesh = loaded_app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(quad_mesh());
        let loaded_creature = loaded_app.world_mut().spawn_empty().id();
        let loaded_child = loaded_app
            .world_mut()
            .spawn((Mesh3d(fresh_mesh.clone()), ChildOf(loaded_creature)))
            .id();
        let mut remapped = dumped;
        remapped[0].creature = loaded_creature;
        again(loaded_app.world_mut(), remapped);
        loaded_app.update();

        assert!(
            loaded_app
                .world()
                .get::<PendingStains>(loaded_creature)
                .is_none()
        );
        let restored = loaded_app
            .world()
            .get::<BloodStains>(loaded_creature)
            .expect("saved stains should be restored");
        assert_eq!(restored.saved_meshes(), expected_stains);
        assert_eq!(loaded_app.world().resource::<Slots>().mask(), 1);
        assert_ne!(
            loaded_app.world().get::<Mesh3d>(loaded_child).unwrap().0,
            fresh_mesh
        );
    }

    #[test]
    fn two_blows_same_frame_reuse_slot_without_leaking() {
        let mut app = test_app();
        let original = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(quad_mesh());
        let creature = app.world_mut().spawn_empty().id();
        let mesh_child = app
            .world_mut()
            .spawn((Mesh3d(original.clone()), ChildOf(creature)))
            .id();

        app.world_mut().write_message(strike(creature, 10, 100));
        app.world_mut().write_message(strike(creature, 10, 100));
        app.update();

        let stains = app
            .world()
            .get::<BloodStains>(creature)
            .expect("creature should be stained");
        assert_eq!(stains.meshes.len(), 1);
        assert_eq!(stains.mask(), 1);
        assert_eq!(app.world().resource::<Slots>().mask(), 1);

        // Washing must restore the true original mesh (not an intermediate clone) and clear slot 0.
        app.world_mut().trigger(Wash(creature));
        app.update();
        assert_eq!(app.world().resource::<Slots>().mask(), 0);
        assert_eq!(app.world().get::<Mesh3d>(mesh_child).unwrap().0, original);
    }

    #[test]
    fn shadow_and_mask_copies_are_skipped() {
        let mut app = test_app();
        let original = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(quad_mesh());
        let creature = app.world_mut().spawn_empty().id();
        let visual = app
            .world_mut()
            .spawn((Mesh3d(original.clone()), ChildOf(creature)))
            .id();
        let shadow = app
            .world_mut()
            .spawn((Mesh3d(original.clone()), Shadow, ChildOf(visual)))
            .id();
        let mask = app
            .world_mut()
            .spawn((Mesh3d(original.clone()), MaskCopy, ChildOf(visual)))
            .id();
        let overlay = app
            .world_mut()
            .spawn((Mesh3d(original.clone()), NoShadow, ChildOf(visual)))
            .id();

        app.world_mut().write_message(strike(creature, 20, 100));
        app.update();

        let stains = app
            .world()
            .get::<BloodStains>(creature)
            .expect("visual sub-mesh should be stained");
        assert_eq!(stains.meshes.len(), 1);
        assert_eq!(stains.meshes[0].sub_mesh, 0);
        assert_ne!(app.world().get::<Mesh3d>(visual).unwrap().0, original);
        assert_eq!(app.world().get::<Mesh3d>(shadow).unwrap().0, original);
        assert_eq!(app.world().get::<Mesh3d>(mask).unwrap().0, original);
        assert_eq!(app.world().get::<Mesh3d>(overlay).unwrap().0, original);
    }
}
