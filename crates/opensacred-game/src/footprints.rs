//! The footprints (#3066; docs/re/drawing.md, "The footprints"): at each step on the ground of a
//! creature whose type lays them (`opensacred_rules::particles::lays_footprints`), a 26.9-unit
//! square lies flat at its height, 19 units ahead, turned by its facing leaning toward the
//! screen's level (`footprint_axes`): desert print on `DESERT` and snow on `ARCTIC` (alpha-laid
//! for 8.3 s, then gone), ripples on water (five frames added at 7/s), none on other ground
//! (swamp included). At most 64 lie at once, oldest giving way, one per cell
//! (docs/decisions/drawing.md, "One footprint a cell, none waiting"). Drawn before list 0, over
//! ground and liquids and under sprites and models (`blended::Layer::Footprints`,
//! `fx::FOOTPRINTS_BACK`), tinted by night. None aloft, in a winged form, for the Big Demon, or
//! with six pieces of set 23 (`fx`). On a building's floor a print takes the ground's nature.

use std::collections::VecDeque;

use bevy::camera::visibility::NoFrustumCulling;
use bevy::prelude::*;
use opensacred_rules::particles::{
    FOOTPRINT_AHEAD, FOOTPRINT_SIDE, FOOTPRINTS, PRINT_TEXTURES, Print, RIPPLE_FRAMES, RIPPLE_RATE,
    RIPPLE_TEXTURES, footprint_axes,
};

use crate::blended::Layer;
use crate::frame::{Playing, Unpaused};
use crate::fx::{
    Effect, InOrder, Orders, Quads, empty, layered, particle_material, particle_texture,
};
use crate::game::{AppState, Data};

/// A step that may lay a footprint: where its creature stands and the way it faces, on the ground.
#[derive(Message, Clone, Copy, Debug)]
pub struct Step {
    pub at: Vec3,
    pub facing: Vec3,
}

/// The materials, found at the first footprint: the two prints' and the ripples' five frames'.
#[derive(Resource, Default)]
struct Looks {
    made: bool,
    prints: [Option<Handle<Effect>>; 2],
    ripples: Vec<Option<Handle<Effect>>>,
}

/// The footprints lying, oldest first, each its cell and its entity.
#[derive(Resource, Default)]
struct Lying(VecDeque<((i32, i32), Entity)>);

/// A footprint: its look, how long it has lain, and its square's child whose transform tracks
/// the view-dependent list-0 depth offset without rebuilding the mesh each frame.
#[derive(Component)]
struct Footprint {
    print: Print,
    age: f32,
    part: Entity,
}

/// Finds the materials at the first footprint (`0x6392AE`).
fn find_looks(looks: &mut Looks, data: &Data, server: &AssetServer, effects: &mut Assets<Effect>) {
    looks.made = true;
    let assets = &data.0.assets;
    let material = |name: &str, alpha: AlphaMode, effects: &mut Assets<Effect>| {
        let image = particle_texture(assets, server, name);
        if image.is_none() {
            warn!("footprints: no texture {name}; its footprints are not drawn");
        }
        image.map(|image| effects.add(layered(particle_material(image, alpha), Layer::Footprints)))
    };
    looks.prints = PRINT_TEXTURES.map(|name| material(name, AlphaMode::Blend, effects));
    looks.ripples = RIPPLE_TEXTURES
        .iter()
        .map(|name| material(name, AlphaMode::Add, effects))
        .collect();
}

/// The footsteps of the hero, which lay footprints but of the fires of set 23 (`0x639080`,
/// `0x63918C`); the Daemon's form of 1094 tells none (`sound::HeroStep`).
fn hero_steps(
    mut steps: MessageReader<crate::sound::HeroStep>,
    heroes: Query<(&Transform, Option<&crate::fight::Holding>), With<crate::hero::Body>>,
    mut prints: MessageWriter<Step>,
) {
    let Some((transform, holding)) = heroes.iter().next() else {
        steps.clear();
        return;
    };
    let fiery = holding.is_some_and(|holding| holding.0.sets.fiery_steps());
    for &crate::sound::HeroStep { at, .. } in steps.read() {
        if !fiery {
            prints.write(Step {
                at,
                facing: transform.rotation * Vec3::X,
            });
        }
    }
}

/// Lays a footprint at each step on a ground of a print, one to a cell, the oldest of 64 giving
/// way (`0x41EA30`, `0x41EAF0`).
fn lay(
    mut commands: Commands,
    mut steps: MessageReader<Step>,
    heights: Res<crate::terrain::Heights>,
    orders: Orders,
    (mut lying, mut looks, data, server): (
        ResMut<Lying>,
        ResMut<Looks>,
        Option<Res<Data>>,
        Res<AssetServer>,
    ),
    (mut effects, mut meshes): (ResMut<Assets<Effect>>, ResMut<Assets<Mesh>>),
) {
    for step in steps.read() {
        // Bridges over water read as `BRIDGE` and lay no ripples (docs/decisions/sound.md,
        // "No water ripples on bridges over water").
        let Some(print) = heights
            .step_nature(step.at.x, step.at.z)
            .and_then(Print::of)
        else {
            continue;
        };
        let cell = crate::paths::cell_of(step.at.x, step.at.z);
        if lying.0.iter().any(|&(lies, _)| lies == cell) {
            continue;
        }
        let Some((forward, right)) = footprint_axes([step.facing.x, step.facing.z]) else {
            continue;
        };
        if !looks.made {
            let Some(data) = data.as_deref() else {
                return;
            };
            find_looks(&mut looks, data, &server, &mut effects);
        }
        let material = match print {
            Print::Desert => looks.prints[0].clone(),
            Print::Snow => looks.prints[1].clone(),
            Print::Ripple => looks.ripples.first().cloned().flatten(),
        };
        let Some(material) = material else {
            continue;
        };
        if lying.0.len() >= FOOTPRINTS
            && let Some((_, oldest)) = lying.0.pop_front()
        {
            commands.entity(oldest).try_despawn();
        }
        // Its square about its middle ahead of the creature, the texture's top its far edge and
        // its `u` from the creature's left, built once before list 0.
        let forward = Vec3::new(forward[0], 0.0, forward[1]);
        let right = Vec3::new(right[0], 0.0, right[1]);
        let middle = step.at + forward * FOOTPRINT_AHEAD;
        let half = FOOTPRINT_SIDE / 2.0;
        let corners = [
            (forward - right) * half,
            (forward + right) * half,
            (right - forward) * half,
            (-forward - right) * half,
        ];
        let mut quads = Quads::default();
        quads.push_corners(corners, [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y], [1.0; 4]);
        quads.at_order(Some(InOrder::in_footprints_local(middle)), middle);
        let mut built = empty();
        quads.into_mesh(&mut built);
        let mesh = meshes.add(built);
        let shift = orders.list_0_shift(middle).unwrap_or(Vec3::ZERO);
        let part = commands
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(material),
                Transform::from_translation(shift),
                NoFrustumCulling,
            ))
            .id();
        let entity = commands
            .spawn((
                Footprint {
                    print,
                    age: 0.0,
                    part,
                },
                Transform::from_translation(middle),
                Visibility::default(),
                DespawnOnExit(AppState::InGame),
            ))
            .add_child(part)
            .id();
        lying.0.push_back((cell, entity));
    }
}

/// Ages each footprint (`0x41EC49`): a print goes after its 8.3 s, the ripples turn their frames
/// at 7 a second and go after the last; each lies before list 0 at its cell's place
/// (`fx::Orders::list_0_shift`), updating only its child transform when the camera pans.
fn age(
    mut commands: Commands,
    time: Res<Time>,
    mut footprints: Query<(Entity, &mut Footprint, &Transform)>,
    mut parts: Query<(&mut MeshMaterial3d<Effect>, &mut Transform), Without<Footprint>>,
    (mut lying, looks, orders): (ResMut<Lying>, Res<Looks>, Orders),
) {
    let dt = time.delta_secs().min(0.1);
    for (entity, mut footprint, at) in &mut footprints {
        footprint.age += dt;
        if footprint.age >= footprint.print.seconds() {
            commands.entity(entity).despawn();
            lying.0.retain(|&(_, lies)| lies != entity);
            continue;
        }
        let Ok((mut material, mut part_transform)) = parts.get_mut(footprint.part) else {
            continue;
        };
        if footprint.print == Print::Ripple {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a frame of 0 to 4 by the ripples' age of less than 0.72 s"
            )]
            let frame =
                ((footprint.age * RIPPLE_RATE) as usize).min(usize::from(RIPPLE_FRAMES) - 1);
            if let Some(Some(next)) = looks.ripples.get(frame)
                && material.0 != *next
            {
                material.0 = next.clone();
            }
        }
        if let Some(shift) = orders.list_0_shift(at.translation)
            && part_transform.translation != shift
        {
            part_transform.translation = shift;
        }
    }
}

/// Clears tracked footprint cells on leaving a game as `DespawnOnExit` despawns their entities
/// (docs/decisions/saves.md, "Footprints not kept through a save").
fn clear_lying(mut lying: ResMut<Lying>) {
    lying.0.clear();
}

/// The footprints.
pub struct FootprintsPlugin;

impl Plugin for FootprintsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Step>()
            .init_resource::<Looks>()
            .init_resource::<Lying>()
            .add_systems(OnExit(AppState::InGame), clear_lying)
            .add_systems(
                Update,
                (hero_steps, lay, age)
                    .chain()
                    .in_set(Playing)
                    .in_set(Unpaused)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_lying_drops_tracked_footprints_on_exit() {
        let mut app = App::new();
        app.init_resource::<Lying>()
            .add_systems(Update, clear_lying);
        app.world_mut()
            .resource_mut::<Lying>()
            .0
            .push_back(((10, 20), Entity::PLACEHOLDER));
        app.update();
        assert!(app.world().resource::<Lying>().0.is_empty());
    }

    #[test]
    fn static_footprint_mesh_plus_shift_matches_per_frame_order_and_sorts_between_liquids_and_list_0()
     {
        // docs/re/drawing.md, "The rows" & "The footprints" (`0x62FF60`, `0x639B50`): footprints
        // sort strictly after liquids and strictly before list-0 statics (index 0).
        assert!(Layer::Liquids.bias() < Layer::Footprints.bias());
        assert!(Layer::Footprints.bias() < Layer::Underlays.bias());

        let origin = Vec3::new(12_345.0, 20.0, 9_876.0);
        let looked = Vec3::new(11_900.0, 0.0, 10_250.0);
        let local = InOrder::in_footprints_local(origin);
        let shift = InOrder::list_0_shift(origin, looked);
        let dynamic = InOrder::in_footprints(origin, looked);
        for corner in [
            Vec3::new(13.0, 0.0, -13.0),
            Vec3::new(13.0, 0.0, 13.0),
            Vec3::new(-13.0, 0.0, 13.0),
            Vec3::new(-13.0, 0.0, -13.0),
        ] {
            let a = local.on(corner, origin) + shift;
            let b = dynamic.on(corner, origin);
            assert!((a - b).length() < 1e-3, "a={a:?}, b={b:?}");
        }

        let back = -crate::iso::forward();
        let fp_depth = (origin + dynamic.on(Vec3::ZERO, origin) - looked).dot(back);
        let cell_place = crate::models::place_of(origin);
        let list0_index0 = (Vec3::new(cell_place.x, 0.0, cell_place.z)
            - back * crate::statics::LIST_0_BACK
            - looked)
            .dot(back)
            + 0.002
                * (Vec3::new(cell_place.x, 0.0, cell_place.z) - looked).dot(crate::iso::right());
        let liquid_depth =
            (Vec3::new(cell_place.x, 0.0, cell_place.z) - back * crate::liquids::BACK - looked)
                .dot(back);
        assert!(
            fp_depth > liquid_depth + 100.0,
            "footprint ({fp_depth}) must lie over liquid surfaces ({liquid_depth})"
        );
        assert!(
            fp_depth < list0_index0 - 100.0,
            "footprint ({fp_depth}) must lie strictly behind list-0 index 0 ({list0_index0})"
        );
    }
}
