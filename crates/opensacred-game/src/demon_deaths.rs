//! The big demons' death (919, `FX_BIG_DEMON_DEATH`, #2537; docs/re/effects.md, "The big demons'
//! death"): at the body of a big demon (53, 94) at its first tick of lying, in place of a blood
//! puddle (`bodies`), a dim ball of glows that swells over 2 s and pulses, and ten writhing rays of
//! `FX_GHOST2` that shoot from it in turn for some 13 s, all added whole, then fading away over
//! 3.3 s; its light in the world's table as it grows and fades
//! (`opensacred_rules::particles::DemonDeath`). Untinted by the night, as the draw reads no tint
//! (`+0xA0`).

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::prelude::*;
use opensacred_rules::particles::{
    DEMON_DEATH_D3D, DEMON_DEATH_GLOW, DEMON_DEATH_GLOW_COLOUR, DEMON_DEATH_RAYS,
    DEMON_DEATH_TEXTURE, DemonDeath,
};

use crate::bolt_looks::world;
use crate::frame::{Playing, Unpaused};
use crate::fx::{Effect, Orders, Quads, empty, particle_texture, whole_material};
use crate::game::{AppState, Data};
use crate::spawning::Rng;
use crate::{daynight, iso};

/// A big demon's death to make at its body's head ([`make`]).
#[derive(Component)]
pub(crate) struct Unmade {
    body: Entity,
}

/// Makes a big demon's death at its body `body` (`0x53FE31`, the object 919 by the FX event
/// `0x7F`), at the place `at` where it lies until [`make`] finds the head's bone.
pub(crate) fn spawn(commands: &mut Commands, body: Entity, at: Vec3) {
    commands.spawn((
        Unmade { body },
        Transform::from_translation(at),
        Visibility::default(),
        DespawnOnExit(AppState::InGame),
    ));
}

/// The head's bone (20), at which it stands (`0x5A55A1`).
const HEAD: [&str; 1] = [crate::making::HEAD];

/// A death that shows: its system, its glows' and its rays' meshes, and its light.
#[derive(Component)]
struct Shown {
    death: DemonDeath,
    glows: Handle<Mesh>,
    rays: Handle<Mesh>,
    light: Entity,
}

/// A demon's death's look as a save keeps it (#3777): where it was and its look; a load makes it
/// again there, going on as it went.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedDeath {
    at: Vec3,
    death: DemonDeath,
}

/// The demons' deaths in `world` as a save keeps them (#3777).
pub(crate) fn saved(world: &mut World) -> Vec<SavedDeath> {
    let mut shown = world.query::<(&Shown, &Transform)>();
    shown
        .iter(world)
        .map(|(shown, at)| SavedDeath {
            at: at.translation,
            death: shown.death.clone(),
        })
        .collect()
}

/// Makes a loaded save's demons' deaths again where they were (#3777).
pub(crate) fn again(world: &mut World, deaths: Vec<SavedDeath>) {
    for saved in deaths {
        world.spawn((
            Unmade {
                body: Entity::PLACEHOLDER,
            },
            Transform::from_translation(saved.at),
            Visibility::default(),
            crate::fx::Resumes(saved.death),
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// The glows' and the rays' materials, added whole, made at the first death; none where a texture
/// is missing.
#[derive(Resource, Default)]
struct Looks(Option<[Option<Handle<Effect>>; 2]>);

/// The deaths' dice (`rand()`).
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x919))
    }
}

/// Gives each new death its system (`0x7A9D30`), its meshes and materials and its lights: placed
/// once at the lying demon's `Bip01 Head`, else where it lies, upright (the event `0x7F`'s case
/// `0x5A55A1`, the flags `0x40`, #3152); its light in the world's table and its Direct3D light of
/// (0.8, 0.8, 1), the priority 2, on the models about it (`fx_lights`).
fn make(
    mut commands: Commands,
    mut unmade: Query<(
        Entity,
        &Unmade,
        &mut Transform,
        Option<&crate::fx::Resumes<DemonDeath>>,
    )>,
    (children, bones, worn): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    (data, assets, mut looks, mut dice): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Looks>,
        ResMut<Dice>,
    ),
    (mut effects, mut meshes): (ResMut<Assets<Effect>>, ResMut<Assets<Mesh>>),
) {
    for (entity, unmade, mut transform, resumed) in &mut unmade {
        if let Some(head) = crate::making::bone(unmade.body, &HEAD, &children, (&bones, &worn)) {
            transform.translation = head;
        }
        let materials = looks
            .0
            .get_or_insert_with(|| {
                [DEMON_DEATH_GLOW, DEMON_DEATH_TEXTURE].map(|name| {
                    let image = data
                        .as_deref()
                        .and_then(|data| particle_texture(&data.0.assets, &assets, name));
                    if image.is_none() {
                        warn!("demon deaths: no texture {name}; its part is not drawn");
                    }
                    image.map(|image| effects.add(whole_material(image)))
                })
            })
            .clone();
        let [glows, rays] = [meshes.add(empty()), meshes.add(empty())];
        for (mesh, material) in [glows.clone(), rays.clone()].into_iter().zip(materials) {
            if let Some(material) = material {
                commands.spawn((
                    Mesh3d(mesh),
                    MeshMaterial3d(material),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                    RenderLayers::layer(iso::UNTINTED),
                    ChildOf(entity),
                ));
            }
        }
        // Its light in the world's table, on the ground at its place (`+0x9C`).
        let light = commands
            .spawn((daynight::Light(0.0), Transform::IDENTITY, ChildOf(entity)))
            .id();
        commands.spawn(crate::fx_lights::child(
            DEMON_DEATH_D3D,
            crate::fx_lights::HIGH,
            entity,
        ));
        debug!("demon deaths: {entity} starts");
        commands
            .entity(entity)
            .remove::<(Unmade, crate::fx::Resumes<DemonDeath>)>()
            .insert(Shown {
                // A loaded death goes on as it went (#3777).
                death: resumed.map_or_else(
                    || DemonDeath::new(&mut dice.0),
                    |crate::fx::Resumes(death)| death.clone(),
                ),
                glows,
                rays,
                light,
            });
    }
}

/// Runs each death a frame on (`0x7A9610`) and draws it (`0x7A97F0`): its ball's glows facing the
/// viewer at their slices, its rays' ribbons, its texture's `u` 0 on one edge and 1 on the other
/// and its `v` the point's eighth along, all at its place in the order; its light; it goes once
/// faded.
fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut shown: Query<(Entity, &mut Shown, &GlobalTransform)>,
    mut lights: Query<&mut daynight::Light>,
    (mut meshes, orders, mut dice): (ResMut<Assets<Mesh>>, Orders, ResMut<Dice>),
) {
    let dt = time.delta_secs().min(0.1);
    let s = iso::MODEL_SCALE;
    for (entity, mut look, place) in &mut shown {
        let look = &mut *look;
        look.death.update(dt, &mut dice.0);
        if look.death.done() {
            debug!("demon deaths: {entity} ends");
            commands.entity(entity).despawn();
            continue;
        }
        if let Ok(mut light) = lights.get_mut(look.light) {
            light.0 = look.death.light();
        }
        let mut glows = Quads::default();
        for (offset, half) in look.death.glows() {
            glows.push(
                world(offset),
                half * s,
                0.0,
                (Vec2::ZERO, 1.0),
                DEMON_DEATH_GLOW_COLOUR,
            );
        }
        let mut rays = Quads::default();
        for k in 0..DEMON_DEATH_RAYS {
            let ribbon = look.death.ribbon(k);
            for pair in ribbon.windows(2) {
                let ([near_a, near_b], v0) = pair[0];
                let ([far_a, far_b], v1) = pair[1];
                rays.push_corners(
                    [world(near_a), world(near_b), world(far_b), world(far_a)],
                    [
                        Vec2::new(0.0, v0),
                        Vec2::new(1.0, v0),
                        Vec2::new(1.0, v1),
                        Vec2::new(0.0, v1),
                    ],
                    [1.0; 4],
                );
            }
        }
        // At its object's place in the order, as the original draws the system (#2188).
        let origin = place.translation();
        let order = orders.at(origin);
        for (handle, mut part) in [(&look.glows, glows), (&look.rays, rays)] {
            if let Some(mut mesh) = meshes.get_mut(handle) {
                part.in_order(order, origin);
                part.into_mesh(&mut mesh);
            }
        }
    }
}

/// The big demons' deaths.
pub struct DemonDeathsPlugin;

impl Plugin for DemonDeathsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .init_resource::<Dice>()
            .add_systems(OnExit(AppState::InGame), |mut looks: ResMut<Looks>| {
                looks.0 = None;
            })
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
