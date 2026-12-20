//! The look of the Wood Elf's changeling's ring (888, `cParticleSystem_changeling_cast`, #4056;
//! docs/re/effects.md, "The Wood Elf's sights"): as she starts the spell 36, up to 16 objects 200
//! about her on the cells that may be walked on (`opensacred_rules::particles::changeling_ring`),
//! `HELF_VERWANDLUNG_CAST` at the first and the ninth as they are made, each a column of green
//! glows rising from it for a second, added whole, over a green pool flat on the ground, added
//! by its alpha, fading from 1 s to 1.5 s (`opensacred_rules::particles::ChangelingColumn`); they
//! stand where they were made, untinted by the night, and go with their last glow.

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::prelude::*;
use opensacred_rules::particles::{
    self, CHANGELING_POOL_HALF, CHANGELING_RING_SOUNDED, CHANGELING_RING_TEXTURE, ChangelingColumn,
};
use opensacred_rules::spawning::Rng;

use crate::bolt_looks::world;
use crate::frame::{Playing, Unpaused};
use crate::fx::{Effect, Quads, empty, particle_material, particle_texture, whole_material};
use crate::game::{AppState, Data};
use crate::hero::Body;
use crate::iso;
use crate::making::Making;

/// `HELF_VERWANDLUNG_CAST`, which plays at the ring's objects of [`CHANGELING_RING_SOUNDED`] as
/// they are made (`0x5201A9`–`0x5201DE`).
const RING_SOUND: u32 = 2063;
/// The seed of the columns' `rand()` (**estimate**: any).
const SEED: usize = 0x888;

/// An object of the ring to make at its place `at`.
#[derive(Component)]
struct Unmade {
    at: Vec3,
}

/// An object of the ring: its place, its look, its dice, and its parts' meshes, its pool's and
/// its glows'.
#[derive(Component)]
struct Shown {
    at: Vec3,
    column: ChangelingColumn,
    dice: Rng,
    parts: [Handle<Mesh>; 2],
}

/// An object of the changeling's ring as a save keeps it: its place, its look and its dice; a
/// load makes it again there, going on as it went.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename = "SavedChangelingRing")]
pub struct SavedLook {
    at: Vec3,
    shown: (ChangelingColumn, Rng),
}

/// The ring's objects in `world` as a save keeps them.
pub(crate) fn saved(world: &mut World) -> Vec<SavedLook> {
    let mut shown = world.query::<&Shown>();
    shown
        .iter(world)
        .map(|shown| SavedLook {
            at: shown.at,
            shown: (shown.column.clone(), shown.dice.clone()),
        })
        .collect()
}

/// Makes a loaded save's ring's objects again.
pub(crate) fn again(world: &mut World, objects: Vec<SavedLook>) {
    for saved in objects {
        world.spawn((
            Unmade { at: saved.at },
            crate::fx::Resumes(saved.shown),
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// The materials of the pools, added by their alpha, and of the glows, added whole, made at the
/// first; none where the texture is missing.
#[derive(Resource, Default)]
struct Looks(Option<[Option<Handle<Effect>>; 2]>);

/// Lays the ring about each hero who starts the changeling, as its cast starts (`0x51E110` at
/// `0x51FF65`): an object at each of the ring's places that may be walked on on the hero's
/// floor, at the height of the ground or the floor there (`0x636890`, `0x449950`), and the
/// sample at those of [`CHANGELING_RING_SOUNDED`] that are made.
fn lay(
    mut commands: Commands,
    started: Query<(&Making, &GlobalTransform, &Body), Added<crate::making::Playing>>,
    heights: Option<Res<crate::terrain::Heights>>,
    mut sounds: MessageWriter<crate::sfx::PlayAt>,
) {
    let Some(heights) = heights else {
        return;
    };
    for (making, place, body) in &started {
        if making.art != opensacred_rules::spells::CHANGELING {
            continue;
        }
        let (centre, level) = (place.translation(), body.level());
        for (index, [x, z]) in particles::changeling_ring([centre.x, centre.z]) {
            let cell = crate::paths::cell_of(x, z);
            let Some(ground) = heights
                .standing(x, z, level)
                .filter(|_| heights.walkable_at(cell, level))
            else {
                continue;
            };
            let at = Vec3::new(x, ground, z);
            commands.spawn((Unmade { at }, DespawnOnExit(AppState::InGame)));
            if CHANGELING_RING_SOUNDED.contains(&index) {
                sounds.write(crate::sfx::PlayAt {
                    sound: crate::sfx::Of::Id(RING_SOUND),
                    point: at,
                    rate: (0.5, crate::sfx::Roll::None),
                    factor: 1.0,
                });
            }
        }
    }
}

/// Makes each object asked for (`0x7A13C0`, `0x7A1750`): its look, its meshes and its materials.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources as arguments"
)]
fn make(
    mut commands: Commands,
    unmade: Query<(
        Entity,
        &Unmade,
        Option<&crate::fx::Resumes<(ChangelingColumn, Rng)>>,
    )>,
    (data, assets, mut looks): (Option<Res<Data>>, Res<AssetServer>, ResMut<Looks>),
    (mut effects, mut meshes): (ResMut<Assets<Effect>>, ResMut<Assets<Mesh>>),
) {
    for (entity, unmade, resumed) in &unmade {
        let materials = looks
            .0
            .get_or_insert_with(|| {
                let image = data.as_deref().and_then(|data| {
                    particle_texture(&data.0.assets, &assets, CHANGELING_RING_TEXTURE)
                });
                if image.is_none() {
                    warn!("changeling rings: no texture {CHANGELING_RING_TEXTURE}; not drawn");
                }
                [
                    image
                        .clone()
                        .map(|image| effects.add(particle_material(image, AlphaMode::Add))),
                    image.map(|image| effects.add(whole_material(image))),
                ]
            })
            .clone();
        let parts: [Handle<Mesh>; 2] = std::array::from_fn(|_| meshes.add(empty()));
        let index = usize::try_from(entity.index_u32()).unwrap_or(0);
        // A loaded object goes on as it went.
        let (column, dice) = match resumed {
            Some(crate::fx::Resumes(shown)) => shown.clone(),
            None => (ChangelingColumn::default(), crate::seed::dice(SEED ^ index)),
        };
        let mut made = commands.entity(entity);
        made.remove::<(Unmade, crate::fx::Resumes<(ChangelingColumn, Rng)>)>()
            .insert((
                Shown {
                    at: unmade.at,
                    column,
                    dice,
                    parts: parts.clone(),
                },
                Transform::from_translation(unmade.at),
                Visibility::default(),
            ));
        for (mesh, material) in parts.into_iter().zip(materials) {
            if let Some(material) = material {
                made.with_child((
                    Mesh3d(mesh),
                    MeshMaterial3d(material),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                    RenderLayers::layer(iso::UNTINTED),
                ));
            }
        }
    }
}

/// Runs each object a frame on (`0x7A1450`) and draws it (`0x7A14C0`): its pool flat on the
/// ground of [`CHANGELING_POOL_HALF`] while it shows, and its glows facing the camera, at its
/// place in the order, as the original draws the system; it goes with its last glow.
fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut shown: Query<(Entity, &mut Shown)>,
    mut meshes: ResMut<Assets<Mesh>>,
    orders: crate::fx::Orders,
) {
    let dt = time.delta_secs().min(0.1);
    let s = iso::MODEL_SCALE;
    let (across, down) = iso::fx_axes();
    let lift = Vec3::Y * crate::iso::GROUND_LIFT;
    for (entity, mut shown) in &mut shown {
        let shown = &mut *shown;
        shown.column.update(dt, &mut shown.dice);
        if shown.column.done() {
            commands.entity(entity).despawn();
            continue;
        }
        let mut pool = Quads::default();
        if let Some(colour) = shown.column.pool() {
            let half = CHANGELING_POOL_HALF * s;
            let (a, d) = (across * half, down * half);
            pool.push_corners(
                [lift - a - d, lift + a - d, lift + a + d, lift - a + d],
                [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
                colour,
            );
        }
        let mut glows = Quads::default();
        for glow in &shown.column.glows.particles {
            glows.push(
                world(glow.place),
                glow.size * s,
                0.0,
                (Vec2::ZERO, 1.0),
                ChangelingColumn::glow_colour(glow.life),
            );
        }
        let order = orders.at(shown.at);
        for (handle, mut part) in shown.parts.iter().zip([pool, glows]) {
            if let Some(mut mesh) = meshes.get_mut(handle) {
                part.in_order(order, shown.at);
                part.into_mesh(&mut mesh);
            }
        }
    }
}

/// The changeling's ring.
pub struct ChangelingRingsPlugin;

impl Plugin for ChangelingRingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>().add_systems(
            Update,
            (lay, make, run)
                .chain()
                .in_set(Playing)
                .in_set(Unpaused)
                .run_if(in_state(AppState::InGame)),
        );
    }
}
