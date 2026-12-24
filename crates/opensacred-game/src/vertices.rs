//! A model's vertices as last posed, for the systems whose start bursts their particles at them
//! (`0x767FB0`, `0x44FC30`: the souls' figures, the changeling's, the weapons', the level-up's
//! and the statues' power-up's sparks, the dusts of the bodies' ends), and for the bounds that
//! the original grows as it draws a model (`0x405C90`, #1425; `labels`): each mesh's vertices in
//! the world, a skinned mesh's by its joints' places and weights as the renderer poses it, its
//! worn items' left out. A mesh is the original's, one of its Granny model's: the converter
//! writes it as a glTF mesh of a primitive per pass that share its vertices, which Bevy's loader
//! gives each primitive whole, so the primitives of one mesh count once (#2763). Its vertices
//! are its Granny rendering state's, which the converter writes first, in the state's order, a
//! position that no corner uses at the origin by its own weights, and counts in the mesh's extras
//! (#4160, #4171; docs/02 §4.5; docs/re/effects.md, "The emission at a figure").
//! The meshes come in the order of the model's nodes, which the converter writes in the order of
//! the Granny model's rendering states; a burst takes the creature's own model alone, its held
//! and shouldered items left out as well, which the original draws as models of their own.

use bevy::ecs::system::SystemParam;
use bevy::gltf::GltfMeshExtras;
use bevy::mesh::VertexAttributeValues;
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::prelude::*;

/// A mesh of a model: its mesh, its skin, its place, its node and the glTF mesh's extras, which
/// count its state's vertices ([`in_state`]).
type Shape = (
    &'static Mesh3d,
    Option<&'static SkinnedMesh>,
    &'static GlobalTransform,
    Option<&'static ChildOf>,
    Option<&'static GltfMeshExtras>,
);

/// What a model's vertices are read from.
#[derive(SystemParam)]
pub(crate) struct ModelPoints<'w, 's> {
    children: Query<'w, 's, &'static Children>,
    shapes: Query<'w, 's, Shape>,
    places: Query<'w, 's, &'static GlobalTransform>,
    worn: crate::making::Worn<'w, 's>,
    carried: Query<'w, 's, (), crate::npcs::Carried>,
    poses: Res<'w, Assets<SkinnedMeshInverseBindposes>>,
}

impl ModelPoints<'_, '_> {
    /// The vertices of each mesh of the model at `root` and its descendants, but its worn items',
    /// in the world, mesh by mesh: a skinned mesh's `Σ wᵢ · (jointᵢ · bindᵢ⁻¹) · v`, another's its
    /// entity's transform of `v`; the meshes of `meshes`. The primitives of one glTF mesh, the
    /// children of one node whose vertices are the same, count as one mesh, and its vertices are
    /// its Granny state's ([`in_state`]). The meshes come in the order of the nodes, depth first.
    #[cfg(test)]
    pub(crate) fn of(&self, root: Entity, meshes: &Assets<Mesh>) -> Vec<Vec<Vec3>> {
        self.gathered(root, meshes, |entity| self.worn.contains(entity))
    }

    /// The vertices of each mesh of the model at `root` alone, via [`Self::gathered`] with its
    /// held and shouldered items left out as well: the model that a burst's start loads
    /// (`0x44FC30`), the Dwarf's body, head and skirt, where the original draws his warhammer as a
    /// model of its own (#4160; docs/re/effects.md, "The level-up's sparks").
    fn own(&self, root: Entity, meshes: &Assets<Mesh>) -> Vec<Vec<Vec3>> {
        self.gathered(root, meshes, |entity| self.carried.contains(entity))
    }

    /// The vertices of each mesh of the model at `root` and its descendants in the world, in
    /// the order of the nodes, depth first, but the descendants that `left_out` names and theirs.
    fn gathered(
        &self,
        root: Entity,
        meshes: &Assets<Mesh>,
        left_out: impl Fn(Entity) -> bool,
    ) -> Vec<Vec<Vec3>> {
        let mut found = Vec::new();
        self.visit_meshes(
            root,
            meshes,
            left_out,
            |mesh, positions, skin, place, kept| {
                if let Some(points) = self.posed_step(mesh, &positions[..kept], skin, place, 1) {
                    found.push(points);
                }
            },
        );
        found
    }

    /// Visits each deduplicated mesh of the model at `root` and its descendants, in node depth-first
    /// order, passing the mesh, its vertex positions, skin, transform, and Granny state vertex count.
    fn visit_meshes(
        &self,
        root: Entity,
        meshes: &Assets<Mesh>,
        left_out: impl Fn(Entity) -> bool,
        mut visit: impl FnMut(&Mesh, &[[f32; 3]], Option<&SkinnedMesh>, &GlobalTransform, usize),
    ) {
        let mut taken: Vec<(Option<Entity>, &[[f32; 3]])> = Vec::new();
        let mut stack = vec![root];
        while let Some(entity) = stack.pop() {
            if entity != root && left_out(entity) {
                continue;
            }
            if let Ok((mesh, skin, place, parent, extras)) = self.shapes.get(entity)
                && let Some(mesh) = meshes.get(&mesh.0)
                && let Some(VertexAttributeValues::Float32x3(positions)) =
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            {
                let node = parent.map(ChildOf::parent);
                let shared = taken
                    .iter()
                    .any(|&(other, vertices)| other == node && vertices == positions.as_slice());
                if !shared {
                    taken.push((node, positions));
                    let kept = in_state(extras, positions.len());
                    visit(mesh, positions, skin, place, kept);
                }
            }
            if let Ok(kids) = self.children.get(entity) {
                stack.extend(kids.iter().rev());
            }
        }
    }

    /// The triangles of each mesh of the model at `root` and its descendants as last posed, in the
    /// world, but its worn items' and those that `skips` names (its held items, the arrows stuck in
    /// it): as a ray meets them against the model's sequence (`GrannyLockSequenceForRayIntersection`,
    /// `0x5BAB40`, #3978). Every primitive counts, each of its triangles once.
    pub(crate) fn triangles(
        &self,
        root: Entity,
        meshes: &Assets<Mesh>,
        skips: impl Fn(Entity) -> bool,
    ) -> Vec<[[f32; 3]; 3]> {
        let mut found = Vec::new();
        let mut stack = vec![root];
        while let Some(entity) = stack.pop() {
            if entity != root && (self.worn.contains(entity) || skips(entity)) {
                continue;
            }
            if let Ok((mesh, skin, place, _, _)) = self.shapes.get(entity)
                && let Some(mesh) = meshes.get(&mesh.0)
                && let Some(VertexAttributeValues::Float32x3(positions)) =
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                && let Some(points) = self.posed(mesh, positions, skin, place)
            {
                let order: Vec<usize> = match mesh.indices() {
                    Some(indices) => indices.iter().collect(),
                    None => (0..points.len()).collect(),
                };
                let corner = |index: usize| points.get(index).map(|point| point.to_array());
                found.extend(
                    order
                        .as_chunks::<3>()
                        .0
                        .iter()
                        .filter_map(|&[a, b, c]| Some([corner(a)?, corner(b)?, corner(c)?])),
                );
            }
            if let Ok(kids) = self.children.get(entity) {
                stack.extend(kids.iter());
            }
        }
        found
    }

    /// The vertices `positions` of the mesh `mesh` in the world, skinned by `skin` where it is
    /// skinned, else at `place`.
    fn posed(
        &self,
        mesh: &Mesh,
        positions: &[[f32; 3]],
        skin: Option<&SkinnedMesh>,
        place: &GlobalTransform,
    ) -> Option<Vec<Vec3>> {
        self.posed_step(mesh, positions, skin, place, 1)
    }

    /// Every `step`-th vertex of `positions` in the world, skinned by `skin` where it is skinned,
    /// else transformed by `place`.
    fn posed_step(
        &self,
        mesh: &Mesh,
        positions: &[[f32; 3]],
        skin: Option<&SkinnedMesh>,
        place: &GlobalTransform,
        step: usize,
    ) -> Option<Vec<Vec3>> {
        let step = step.max(1);
        let Some(skin) = skin else {
            return Some(
                positions
                    .iter()
                    .step_by(step)
                    .map(|&p| place.transform_point(Vec3::from_array(p)))
                    .collect(),
            );
        };
        let poses = self.poses.get(&skin.inverse_bindposes)?;
        let Some(VertexAttributeValues::Uint16x4(indices)) =
            mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX)
        else {
            return None;
        };
        let Some(VertexAttributeValues::Float32x4(weights)) =
            mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT)
        else {
            return None;
        };
        let matrices: Vec<Mat4> = skin
            .joints
            .iter()
            .zip(poses.iter())
            .map(|(joint, pose)| {
                self.places
                    .get(*joint)
                    .map_or(Mat4::IDENTITY, |joint| joint.to_matrix() * *pose)
            })
            .collect();
        Some(
            positions
                .iter()
                .zip(indices.iter().zip(weights))
                .step_by(step)
                .map(|(&p, (index, weight))| {
                    let local = Vec3::from_array(p);
                    index
                        .iter()
                        .zip(weight)
                        .filter_map(|(&joint, &weight)| {
                            matrices
                                .get(usize::from(joint))
                                .map(|matrix| matrix.transform_point3(local) * weight)
                        })
                        .sum()
                })
                .collect(),
        )
    }

    /// The points of the model at `root` by which the original grows its bounds as it draws it
    /// (`0x405C90`, `0x40C790`; #1425): of each mesh of `n` vertices every one where `n` is below
    /// 12, every second below 23, every third below 33, else every `⌊n/11⌋`-th, posed in the world.
    /// Skins only the sampled vertices rather than the full mesh (#6112).
    pub(crate) fn bounds_points(&self, root: Entity, meshes: &Assets<Mesh>) -> Vec<Vec3> {
        let mut found = Vec::new();
        self.visit_meshes(
            root,
            meshes,
            |entity| self.worn.contains(entity),
            |mesh, positions, skin, place, kept| {
                let step = bounds_step(kept);
                if let Some(points) = self.posed_step(mesh, &positions[..kept], skin, place, step) {
                    found.extend(points);
                }
            },
        );
        found
    }

    /// The points of the model at `root` that a burst of at most 500 particles takes
    /// (`0x767FB0`, `opensacred_rules::particles::vertex_picks_at_most`), in the world.
    pub(crate) fn picked(&self, root: Entity, meshes: &Assets<Mesh>) -> Vec<Vec3> {
        self.picked_at_most(root, meshes, opensacred_rules::particles::GENERIC_PARTICLES)
    }

    /// The points of the model at `root` that a burst of at most `most` particles takes
    /// (`0x767FB0`, `opensacred_rules::particles::vertex_picks_at_most`), in the world: of its
    /// own meshes ([`Self::own`]).
    pub(crate) fn picked_at_most(
        &self,
        root: Entity,
        meshes: &Assets<Mesh>,
        most: usize,
    ) -> Vec<Vec3> {
        let model = self.own(root, meshes);
        let counts: Vec<usize> = model.iter().map(Vec::len).collect();
        let picks = opensacred_rules::particles::vertex_picks_at_most(&counts, most);
        debug!(
            "vertices: {root}'s meshes of {counts:?} give {:?} points",
            (0..counts.len())
                .map(|mesh| picks.iter().filter(|pick| pick.0 == mesh).count())
                .collect::<Vec<_>>()
        );
        picks
            .into_iter()
            .filter_map(|(mesh, vertex)| model.get(mesh)?.get(vertex).copied())
            .collect()
    }
}

/// How many of a mesh's `count` vertices its Granny rendering state holds: the converter writes
/// them first and their count as `state` in the glTF mesh's extras (#4171; docs/02 §4.5); all of
/// them for a mesh without it.
fn in_state(extras: Option<&GltfMeshExtras>, count: usize) -> usize {
    #[derive(serde::Deserialize)]
    struct Extras {
        state: usize,
    }
    extras
        .and_then(|extras| serde_json::from_str::<Extras>(&extras.value).ok())
        .map_or(count, |extras| extras.state.min(count))
}

/// The step of the vertices of a mesh of `count` that its bounds take ([`ModelPoints::bounds_points`]).
fn bounds_step(count: usize) -> usize {
    match count {
        0..12 => 1,
        12..23 => 2,
        23..33 => 3,
        _ => count / 11,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_primitives_of_one_mesh_count_once() {
        use bevy::asset::RenderAssetUsages;
        use bevy::ecs::system::SystemState;
        use bevy::mesh::PrimitiveTopology;
        let mut world = World::new();
        world.init_resource::<Assets<SkinnedMeshInverseBindposes>>();
        let triangle = |x: f32| {
            Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::all())
                .with_inserted_attribute(
                    Mesh::ATTRIBUTE_POSITION,
                    vec![[x, 0.0, 0.0], [x, 1.0, 0.0], [x, 0.0, 1.0]],
                )
        };
        let mut meshes = Assets::<Mesh>::default();
        // One glTF mesh's two primitives, which hold its vertices each, and another mesh of the
        // node; a mesh of the same vertices under another node.
        let [first, second, other, elsewhere] =
            [0.0, 0.0, 5.0, 0.0].map(|x| meshes.add(triangle(x)));
        world.insert_resource(meshes);
        let place = GlobalTransform::IDENTITY;
        let root = world.spawn(place).id();
        let node = world.spawn((place, ChildOf(root))).id();
        let apart = world.spawn((place, ChildOf(root))).id();
        for (mesh, parent) in [
            (first, node),
            (second, node),
            (other, node),
            (elsewhere, apart),
        ] {
            world.spawn((Mesh3d(mesh), place, ChildOf(parent)));
        }
        let mut state = SystemState::<(ModelPoints, Res<Assets<Mesh>>)>::new(&mut world);
        let (points, meshes) = state.get(&world).expect("the model's points");
        let model = points.of(root, &meshes);
        assert_eq!(model.len(), 3);
        assert_eq!(model.iter().filter(|mesh| mesh[0].x == 0.0).count(), 2);
        // A burst takes every one of their 9 vertices once.
        assert_eq!(points.picked(root, &meshes).len(), 9);
    }

    #[test]
    fn a_bursts_points_are_of_the_models_own_meshes_in_their_nodes_order() {
        use bevy::asset::RenderAssetUsages;
        use bevy::ecs::system::SystemState;
        use bevy::mesh::PrimitiveTopology;
        let mut world = World::new();
        world.init_resource::<Assets<SkinnedMeshInverseBindposes>>();
        let triangle = |x: f32| {
            Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::all())
                .with_inserted_attribute(
                    Mesh::ATTRIBUTE_POSITION,
                    vec![[x, 0.0, 0.0], [x, 1.0, 0.0], [x, 0.0, 1.0]],
                )
        };
        let mut meshes = Assets::<Mesh>::default();
        let [body, head, item, skirt] = [1.0, 2.0, 3.0, 4.0].map(|x| meshes.add(triangle(x)));
        world.insert_resource(meshes);
        let place = GlobalTransform::IDENTITY;
        let root = world.spawn(place).id();
        let bone = world.spawn((place, ChildOf(root))).id();
        // An item on its back, under a bone, before its meshes' nodes.
        let shouldered = world
            .spawn((place, ChildOf(bone), crate::npcs::Shouldered))
            .id();
        world.spawn((Mesh3d(item), place, ChildOf(shouldered)));
        for mesh in [body, head, skirt] {
            let node = world.spawn((place, ChildOf(root))).id();
            world.spawn((Mesh3d(mesh), place, ChildOf(node)));
        }
        let mut state = SystemState::<(ModelPoints, Res<Assets<Mesh>>)>::new(&mut world);
        let (points, meshes) = state.get(&world).expect("the model's points");
        let first_x =
            |model: Vec<Vec<Vec3>>| model.iter().map(|mesh| mesh[0].x).collect::<Vec<_>>();
        assert_eq!(first_x(points.of(root, &meshes)), [3.0, 1.0, 2.0, 4.0]);
        assert_eq!(first_x(points.own(root, &meshes)), [1.0, 2.0, 4.0]);
        assert_eq!(
            points.picked(root, &meshes),
            [1.0, 2.0, 4.0]
                .into_iter()
                .flat_map(|x| [
                    Vec3::new(x, 0.0, 0.0),
                    Vec3::new(x, 1.0, 0.0),
                    Vec3::new(x, 0.0, 1.0)
                ])
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_meshs_points_are_its_states_first_vertices() {
        use bevy::asset::RenderAssetUsages;
        use bevy::ecs::system::SystemState;
        use bevy::mesh::PrimitiveTopology;
        let extras = |value: &str| GltfMeshExtras {
            value: value.to_owned(),
        };
        assert_eq!(in_state(Some(&extras(r#"{"state":2}"#)), 5), 2);
        assert_eq!(in_state(Some(&extras(r#"{"state":9}"#)), 5), 5);
        assert_eq!(in_state(Some(&extras(r#"{"other":1}"#)), 5), 5);
        assert_eq!(in_state(None, 5), 5);
        // A mesh of four vertices whose state holds the first three: a burst takes those.
        let mut world = World::new();
        world.init_resource::<Assets<SkinnedMeshInverseBindposes>>();
        let mut meshes = Assets::<Mesh>::default();
        let mesh = meshes.add(
            Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::all())
                .with_inserted_attribute(
                    Mesh::ATTRIBUTE_POSITION,
                    vec![
                        [0.0, 0.0, 0.0],
                        [1.0, 0.0, 0.0],
                        [2.0, 0.0, 0.0],
                        [3.0, 0.0, 0.0],
                    ],
                ),
        );
        world.insert_resource(meshes);
        let place = GlobalTransform::IDENTITY;
        let root = world.spawn(place).id();
        let node = world.spawn((place, ChildOf(root))).id();
        world.spawn((Mesh3d(mesh), place, ChildOf(node), extras(r#"{"state":3}"#)));
        let mut state = SystemState::<(ModelPoints, Res<Assets<Mesh>>)>::new(&mut world);
        let (points, meshes) = state.get(&world).expect("the model's points");
        assert_eq!(
            points.of(root, &meshes),
            [vec![Vec3::ZERO, Vec3::X, Vec3::X * 2.0]]
        );
    }

    #[test]
    fn the_bounds_take_some_eleven_vertices_of_a_mesh() {
        assert_eq!(
            [5, 12, 22, 23, 32, 33, 1100].map(bounds_step),
            [1, 2, 2, 3, 3, 3, 100]
        );
    }

    #[test]
    fn sparse_bounds_points_matches_full_of_stepped() {
        use bevy::asset::RenderAssetUsages;
        use bevy::ecs::system::SystemState;
        use bevy::mesh::PrimitiveTopology;
        let mut world = World::new();
        let mut bindposes = Assets::<SkinnedMeshInverseBindposes>::default();
        let inverse = bindposes.add(SkinnedMeshInverseBindposes::from(vec![Mat4::IDENTITY]));
        world.insert_resource(bindposes);
        let positions: Vec<[f32; 3]> = (0_u16..40).map(|i| [f32::from(i), 1.0, 0.0]).collect();
        let indices = vec![[0_u16, 0, 0, 0]; 40];
        let weights = vec![[1.0_f32, 0.0, 0.0, 0.0]; 40];
        let mut meshes = Assets::<Mesh>::default();
        let mesh = meshes.add(
            Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::all())
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
                .with_inserted_attribute(
                    Mesh::ATTRIBUTE_JOINT_INDEX,
                    VertexAttributeValues::Uint16x4(indices),
                )
                .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights),
        );
        world.insert_resource(meshes);
        let root = world.spawn(GlobalTransform::IDENTITY).id();
        let joint = world.spawn(GlobalTransform::from_xyz(10.0, 5.0, -2.0)).id();
        let node = world.spawn((GlobalTransform::IDENTITY, ChildOf(root))).id();
        world.spawn((
            Mesh3d(mesh),
            SkinnedMesh {
                inverse_bindposes: inverse,
                joints: vec![joint],
            },
            GlobalTransform::IDENTITY,
            ChildOf(node),
            GltfMeshExtras {
                value: r#"{"state":35}"#.to_owned(),
            },
        ));
        let mut state = SystemState::<(ModelPoints, Res<Assets<Mesh>>)>::new(&mut world);
        let (points, meshes) = state.get(&world).expect("model points");
        let expected: Vec<Vec3> = points
            .of(root, &meshes)
            .into_iter()
            .flat_map(|pts| {
                let step = bounds_step(pts.len());
                pts.into_iter().step_by(step)
            })
            .collect();
        assert_eq!(points.bounds_points(root, &meshes), expected);
    }
}
