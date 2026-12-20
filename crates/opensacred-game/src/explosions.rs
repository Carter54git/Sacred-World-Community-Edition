//! The blasts (794, `FX_EXPLOSION`, #1092; docs/re/effects.md, "The Dwarf's mines"): a Dwarf's
//! mine's and the Dark Elf's bomb trap's (`opensacred_rules::particles::Explosion`). For 0.8 s
//! flames rise and play their frames, the mine's of `PARTICLE_FIRE01`, the trap's of `FIRE04`,
//! added and untinted by the night; a scorch lies under them on the ground for 10 s and fades
//! over 5; the trap's ring spreads out from its place.

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::prelude::*;
use opensacred_rules::particles::{self, Explosion};

use crate::frame::{Playing, Unpaused};
use crate::fx::{Effect, Quads, empty, particle_material, particle_texture, whole_material};
use crate::game::{AppState, Data};
use crate::spawning::Rng;
use crate::{bolt_looks, iso};

/// The index of the scorch among a blast's parts.
const SCORCH: usize = 1;

/// The blasts' dice.
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x794))
    }
}

/// The parts' materials by their textures, each made at the first blast that takes it: the two
/// flames', the two scorches' and the ring's; none where a texture is missing.
#[derive(Resource, Default)]
struct Materials(Option<[Option<Handle<Effect>>; 5]>);

/// A blast to start: the bomb trap's where true.
#[derive(Component)]
struct Unmade(bool);

/// A blast: its system in the frame of its place, and the meshes of its flames, its scorch and its
/// ring.
#[derive(Component)]
struct Blast {
    blast: Explosion,
    meshes: [Handle<Mesh>; 3],
}

/// An explosion as a save keeps it (#3775, the epic #3753): its place, whether a trap's, and
/// its look, none for one not made yet; a load makes it again there, going on as it went, with
/// no quake.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedBlast {
    at: Vec3,
    trap: bool,
    blast: Option<Explosion>,
}

/// The explosions in `world` as a save keeps them (#3775).
pub(crate) fn saved(world: &mut World) -> Vec<SavedBlast> {
    let mut blasts = world.query::<(&Transform, Option<&Blast>, Option<&Unmade>)>();
    blasts
        .iter(world)
        .filter_map(|(at, blast, unmade)| match (blast, unmade) {
            (Some(blast), _) => Some(SavedBlast {
                at: at.translation,
                trap: blast.blast.trap(),
                blast: Some(blast.blast.clone()),
            }),
            (None, Some(&Unmade(trap))) => Some(SavedBlast {
                at: at.translation,
                trap,
                blast: None,
            }),
            (None, None) => None,
        })
        .collect()
}

/// Makes a loaded save's explosions again where they were (#3775).
pub(crate) fn again(world: &mut World, blasts: Vec<SavedBlast>) {
    for saved in blasts {
        let mut made = world.spawn((
            Unmade(saved.trap),
            Transform::from_translation(saved.at),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ));
        if let Some(blast) = saved.blast {
            made.insert(crate::fx::Resumes(blast));
        }
    }
}

/// Starts a blast at `at`, a mine's place on the ground, or the bomb trap's where `trap` (the
/// action 1 for the type 794, `0x5B2895`), its maker shaking the screen by 21 as it makes it (the
/// mine's run `0x7BAD70`, the trap's ball `0x79E730`).
pub fn blast(commands: &mut Commands, at: Vec3, trap: bool) {
    commands.queue(|world: &mut World| {
        if let Some(mut weather) = world.get_resource_mut::<crate::weather::Weather>() {
            weather.set(opensacred_rules::weather::Event::Quake(
                particles::MINE_QUAKE,
            ));
        }
    });
    commands.spawn((
        Unmade(trap),
        Transform::from_translation(at),
        Visibility::default(),
        DespawnOnExit(AppState::InGame),
    ));
}

/// Gives each new blast its parts.
fn make(
    mut commands: Commands,
    unmade: Query<(Entity, &Unmade, Option<&crate::fx::Resumes<Explosion>>)>,
    (data, assets): (Option<Res<Data>>, Res<AssetServer>),
    mut dice: ResMut<Dice>,
    (mut made, mut materials, mut meshes): (
        ResMut<Materials>,
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
    ),
) {
    for (entity, &Unmade(trap), resumed) in &unmade {
        let made = made
            .0
            .get_or_insert_with(|| {
                let image = |name: &str| {
                    let image = data
                        .as_ref()
                        .and_then(|data| particle_texture(&data.0.assets, &assets, name));
                    if image.is_none() {
                        warn!("explosions: no texture {name}; its part is not drawn");
                    }
                    image
                };
                let [fire, trap_fire] = particles::EXPLOSION_FLAMES;
                let [scorch, other_scorch] = particles::EXPLOSION_SCORCHES;
                let mut added = |name| {
                    image(name).map(|image| materials.add(particle_material(image, AlphaMode::Add)))
                };
                let flames = [added(fire), added(trap_fire)];
                let mut laid = |name| {
                    image(name)
                        .map(|image| materials.add(particle_material(image, AlphaMode::Blend)))
                };
                let scorches = [laid(scorch), laid(other_scorch)];
                let ring = image(particles::EXPLOSION_RING)
                    .map(|image| materials.add(whole_material(image)));
                let [f0, f1] = flames;
                let [s0, s1] = scorches;
                [f0, f1, s0, s1, ring]
            })
            .clone();
        // A loaded explosion goes on as it went (#3775).
        let blast = match resumed {
            Some(crate::fx::Resumes(blast)) => blast.clone(),
            None => Explosion::new(trap, &mut dice.0),
        };
        let parts: [Handle<Mesh>; 3] = std::array::from_fn(|_| meshes.add(empty()));
        let chosen = [
            made[blast.flames()].clone(),
            made[2 + blast.scorch].clone(),
            made[4].clone(),
        ];
        let mut shown = commands.entity(entity);
        shown.remove::<(Unmade, crate::fx::Resumes<Explosion>)>();
        shown.with_children(|children| {
            for (k, (mesh, material)) in parts.iter().zip(chosen).enumerate() {
                let Some(material) = material else {
                    continue;
                };
                let mut part = children.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                ));
                // The scorch lies on the ground with the world, as the meteors' craters; the
                // flames and the ring are untinted.
                if k != SCORCH {
                    part.insert(RenderLayers::layer(iso::UNTINTED));
                }
            }
        });
        shown.insert(Blast {
            blast,
            meshes: parts,
        });
    }
}

/// Runs each blast a frame on (`0x779A50`, `0x779B60`); it goes with its scorch.
fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut blasts: Query<(Entity, &mut Blast, &GlobalTransform)>,
    (mut dice, mut meshes, orders): (ResMut<Dice>, ResMut<Assets<Mesh>>, crate::fx::Orders),
) {
    let dt = time.delta_secs().min(0.1);
    let s = iso::MODEL_SCALE;
    let grid = particles::EXPLOSION_GRID;
    let side = f32::from(grid);
    let (across, down) = iso::fx_axes();
    let ground = Vec3::Y * crate::iso::GROUND_LIFT;
    for (entity, mut look, at) in &mut blasts {
        let Blast {
            blast,
            meshes: parts,
        } = &mut *look;
        blast.update(dt, &mut dice.0);
        if blast.done() {
            commands.entity(entity).despawn();
            continue;
        }
        let mut flames = Quads::default();
        for flame in &blast.system.particles {
            let frame = particles::age_frame(flame.life, grid);
            let corner = Vec2::new(f32::from(frame % grid), f32::from(frame / grid)) / side;
            flames.push(
                bolt_looks::world(flame.place),
                flame.size * s,
                flame.angle,
                (corner, 1.0 / side),
                [1.0, 1.0, 1.0, flame.life.clamp(0.0, 255.0) / 255.0],
            );
        }
        let mut scorch = Quads::default();
        let (sin, cos) = blast.scorch_turn.sin_cos();
        let half = particles::EXPLOSION_SCORCH_HALF * s;
        let (a, b) = (
            (across * cos + down * sin) * half,
            (down * cos - across * sin) * half,
        );
        scorch.push_corners(
            [
                ground - a - b,
                ground + a - b,
                ground + a + b,
                ground - a + b,
            ],
            [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
            [1.0, 1.0, 1.0, blast.fade],
        );
        let mut ring = Quads::default();
        if let Some(inner) = blast.ring() {
            ring.push_ring(
                ground,
                (inner * s, (inner + particles::EXPLOSION_RING_WIDTH) * s),
                particles::EXPLOSION_RING_SEGMENTS,
                [1.0; 4],
            );
        }
        // At its object's place in the order, as the original draws the system (#2188).
        let origin = at.translation();
        let order = orders.at(origin);
        for (handle, mut part) in parts.iter().zip([flames, scorch, ring]) {
            if let Some(mut mesh) = meshes.get_mut(handle) {
                part.in_order(order, origin);
                part.into_mesh(&mut mesh);
            }
        }
    }
}

/// The blasts.
pub struct ExplosionsPlugin;

impl Plugin for ExplosionsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Dice>()
            .init_resource::<Materials>()
            .add_systems(
                Update,
                (make, run)
                    .chain()
                    .in_set(Playing)
                    .in_set(Unpaused)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}
