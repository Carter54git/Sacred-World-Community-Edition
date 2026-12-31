//! The Gladiator's arts' sights (#1092; docs/re/effects.md, "The Gladiator's sights"): as the
//! clip of his hand of god (1012), his awe (1014) or his heroism (1015) starts,
//! `cParticleSystem_glad_sm_cast` (803) shows at him: the hand of god's pale green sparks shed at
//! his right hand for 2.6 s, each left where it is born, under a swelling green glow; the awe's five
//! white snowflake auras on the ground about his feet, one after another, each held a second and
//! fading; the heroism's burst of sparks from his right hand, drawn back to it under a green
//! star. All untinted by the night and drawn at his place in the order, each quad at its own
//! depth from his root, as the original draws the system after the creature it follows
//! (`fx::Orders::borne_by`, #3458) (`opensacred_rules::particles::GladSight`).
//!
//! The awe made on a follower of his shows at that friend (#3124).

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::prelude::*;
use opensacred_rules::particles::{GLAD_BONE, GLAD_GREEN, GLAD_TEXTURES, GladSight, glad_green};

use crate::bolt_looks::{models, world};
use crate::frame::{Playing as Running, Unpaused};
use crate::fx::{
    Effect, Orders, Quads, empty, particle_material, particle_texture, whole_material,
};
use crate::game::{AppState, Data};
use crate::iso;
use crate::making::{Making, Playing};
use crate::spawning::Rng;

/// The sights' dice (`rand()`).
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x803))
    }
}

/// The Gladiator's awe, which shows about its target, himself or a friend (#3124).
const AWE: u16 = 1014;

/// The sights' materials, made as the first asks, none where a texture is missing: the sparks,
/// the hand of god's glow and the heroism's star added whole, the awe's auras laid over by their
/// alpha.
#[derive(Resource, Default)]
struct Looks(Option<[Option<Handle<Effect>>; 4]>);

/// A sight that shows: its Gladiator, its look, and its meshes, the sparks', the glow's, the
/// auras' and the star's.
#[derive(Component)]
struct Sight {
    caster: Entity,
    look: GladSight,
    meshes: [Handle<Mesh>; 4],
}

/// The hero's Gladiator's sight as a save keeps it (#3777), if one shows; a load gives it to the
/// hero, whose art its doing gives back, and it goes on as it went.
pub(crate) fn saved(world: &mut World) -> Option<GladSight> {
    let mut sights = world.query::<&Sight>();
    sights.iter(world).next().map(|sight| sight.look.clone())
}

/// Gives a loaded save's sight to the hero (#3777).
pub(crate) fn again(world: &mut World, sight: Option<GladSight>) {
    let Some(sight) = sight else {
        return;
    };
    let mut heroes = world.query_filtered::<Entity, With<crate::hero::Body>>();
    if let Some(hero) = heroes.iter(world).next() {
        world.entity_mut(hero).insert(crate::fx::Resumes(sight));
    }
}

/// Makes the sight of each of the Gladiator's three arts whose clip starts (`0x50329F`: the
/// event `0x41`, at the art's first run).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn start(
    mut commands: Commands,
    started: Query<(Entity, &Making, Option<&crate::fx::Resumes<GladSight>>), Added<Playing>>,
    (data, assets, mut looks): (Option<Res<Data>>, Res<AssetServer>, ResMut<Looks>),
    (mut effects, mut meshes): (ResMut<Assets<Effect>>, ResMut<Assets<Mesh>>),
) {
    for (caster, making, resumed) in &started {
        // A loaded sight goes on as it went (#3777).
        let look = match resumed {
            Some(crate::fx::Resumes(look)) => {
                commands
                    .entity(caster)
                    .remove::<crate::fx::Resumes<GladSight>>();
                look.clone()
            }
            None => {
                let Some(look) = GladSight::new(making.art) else {
                    continue;
                };
                look
            }
        };
        let materials = looks
            .0
            .get_or_insert_with(|| {
                let mut material = |name: &str, whole: bool| {
                    let image = data
                        .as_deref()
                        .and_then(|data| particle_texture(&data.0.assets, &assets, name));
                    if image.is_none() {
                        warn!("glad sights: no texture {name}; its part is not drawn");
                    }
                    image.map(|image| {
                        effects.add(if whole {
                            whole_material(image)
                        } else {
                            particle_material(image, AlphaMode::Blend)
                        })
                    })
                };
                let [sparks, glow, aura, star] = GLAD_TEXTURES;
                [
                    material(sparks, true),
                    material(glow, true),
                    material(aura, false),
                    material(star, true),
                ]
            })
            .clone();
        let parts: [Handle<Mesh>; 4] = std::array::from_fn(|_| meshes.add(empty()));
        let mut sight = commands.spawn((
            Transform::IDENTITY,
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ));
        for (mesh, material) in parts.iter().zip(materials) {
            if let Some(material) = material {
                sight.with_child((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                    RenderLayers::layer(iso::UNTINTED),
                ));
            }
        }
        // The awe about the friend it is made on, its root (`0x5490B0`, #3124).
        let at = if making.art == AWE {
            making.target
        } else {
            caster
        };
        sight.insert(Sight {
            caster: at,
            look,
            meshes: parts,
        });
        debug!("glad sights: {caster}'s {} shows", making.art);
    }
}

/// Runs each sight a frame on (`0x78F6E0`) and draws it (`0x78F890`): the sparks facing the
/// camera in the green ramp of their life, the glow or the star at his right hand, the auras flat
/// on the ground at his root, white at their alpha; it goes once it is over, or with him.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut sights: Query<(Entity, &mut Sight)>,
    (places, children, bones, worn): (
        Query<&GlobalTransform>,
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    (mut dice, mut meshes): (ResMut<Dice>, ResMut<Assets<Mesh>>),
    orders: Orders,
) {
    let dt = time.delta_secs().min(0.1);
    let s = iso::MODEL_SCALE;
    let ramp = glad_green();
    let (across, depth) = iso::fx_axes();
    for (entity, mut sight) in &mut sights {
        let sight = &mut *sight;
        let Ok(root) = places.get(sight.caster).map(GlobalTransform::translation) else {
            commands.entity(entity).despawn();
            continue;
        };
        let hand = crate::making::bone(sight.caster, &[GLAD_BONE], &children, (&bones, &worn))
            .unwrap_or(root);
        sight.look.update(dt, models(hand), &mut dice.0);
        if sight.look.done() {
            commands.entity(entity).despawn();
            continue;
        }
        let whole = (Vec2::ZERO, 1.0);
        let mut quads: [Quads; 4] = std::array::from_fn(|_| Quads::default());
        for spark in &sight.look.system.particles {
            quads[0].push(
                world(spark.place),
                spark.size * s,
                0.0,
                whole,
                ramp.at(spark.life),
            );
        }
        if let Some((half, star)) = sight.look.glow() {
            quads[if star { 3 } else { 1 }].push(hand, half * s, 0.0, whole, GLAD_GREEN);
        }
        for (half, turn, alpha) in sight.look.auras() {
            let (sin, cos) = turn.sin_cos();
            let corner = |x: f32, y: f32| {
                root + (across * (x * cos + y * sin) + depth * (y * cos - x * sin)) * half * s
            };
            quads[2].push_corners(
                [
                    corner(-1.0, -1.0),
                    corner(1.0, -1.0),
                    corner(1.0, 1.0),
                    corner(-1.0, 1.0),
                ],
                [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
                [1.0, 1.0, 1.0, alpha],
            );
        }
        let order = orders.borne_by(sight.caster);
        for (handle, mut part) in sight.meshes.iter().zip(quads) {
            if let Some(mut mesh) = meshes.get_mut(handle) {
                part.in_order(order, Vec3::ZERO);
                part.into_mesh(&mut mesh);
            }
        }
    }
}

/// The Gladiator's arts' sights.
pub struct GladSightsPlugin;

impl Plugin for GladSightsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .init_resource::<Dice>()
            .add_systems(
                Update,
                start
                    .in_set(Running)
                    .in_set(Unpaused)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                PostUpdate,
                run.after(TransformSystems::Propagate)
                    .before(VisibilitySystems::VisibilityPropagate)
                    .in_set(Running)
                    .in_set(Unpaused)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}
