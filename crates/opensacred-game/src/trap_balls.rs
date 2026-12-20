//! The look of the thrown balls (867, `FX_BALL`, #1092; docs/re/effects.md, "The thrown
//! balls"): each ball of the Dark Elf's traps and of the goblin mages' spell 53 shows its bottle
//! tumbling as it flies and leaves a trail of glows behind it, added in its variant's colour and
//! untinted by the night (`opensacred_rules::particles::TrapBall`); its ball landed, its trail
//! shrinks away and its bottle goes with its last glow.

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::prelude::*;
use opensacred_rules::particles::{self, TrapBall};

use crate::bolt_looks::{models, world};
use crate::frame::{Playing, Unpaused};
use crate::fx::{Effect, Quads, empty, particle_material, particle_texture};
use crate::game::{AppState, Data};
use crate::spawning::Rng;
use crate::{iso, models as model_looks};

/// A thrown ball's variant, the art or the spell that throws it (the event's `+0x3C`), which
/// colours its glows; its look follows it ([`show`]).
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Thrown(pub(crate) u16);

/// The balls' dice.
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x867))
    }
}

/// What the looks take, found at the first ball: its model, relative to the asset directory, and
/// its glows' material.
#[derive(Resource, Default)]
struct Looks {
    made: bool,
    model: Option<String>,
    glows: Option<Handle<Effect>>,
}

/// A ball's look, which outlives its ball while its glows live: its ball while it flies, its
/// system, its model, its place, and its glows' mesh.
#[derive(Component)]
struct Shown {
    ball: Option<Entity>,
    look: TrapBall,
    model: Option<Entity>,
    place: Vec3,
    mesh: Handle<Mesh>,
}

/// A look carried alone by a load, its ball gone, which [`show`] makes and then lets go
/// (#3779).
#[derive(Component)]
struct Alone;

/// A thrown ball's look as a save keeps it (#3779, the epic #3753): its state and its place.
/// A load gives a flying ball's to its ball made again (`spells::SpellLook`, `creature_casts::SavedCastObject`), and makes one
/// that outlives its ball again on its own.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename = "SavedTrapBall")]
pub struct SavedLook {
    look: TrapBall,
    place: Vec3,
}

impl SavedLook {
    /// The look `shown` as a save keeps it.
    fn of(shown: &Shown) -> Self {
        Self {
            look: shown.look.clone(),
            place: shown.place,
        }
    }
}

/// The look of the ball `ball` as a save keeps it with its ball, if it shows (#3779).
pub(crate) fn saved_look(world: &World, ball: Entity) -> Option<SavedLook> {
    let mut shown = world.try_query::<&Shown>()?;
    shown
        .iter(world)
        .find(|shown| shown.ball == Some(ball))
        .map(SavedLook::of)
}

/// The looks in `world` that outlive their balls, as a save keeps them (#3779).
pub(crate) fn saved(world: &mut World) -> Vec<SavedLook> {
    let mut shown = world.query::<&Shown>();
    shown
        .iter(world)
        .filter(|shown| shown.ball.is_none())
        .map(SavedLook::of)
        .collect()
}

/// Makes a loaded save's looks that outlived their balls again, each on its own (#3779).
pub(crate) fn again(world: &mut World, looks: Vec<SavedLook>) {
    for saved in looks {
        world.spawn((
            Alone,
            Transform::from_translation(saved.place),
            crate::fx::Resumes(saved),
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// Gives each new ball its look (`0x79E630`, `0x79EA50`): its model and its glows.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn show(
    mut commands: Commands,
    balls: Query<
        (
            Entity,
            Option<&Thrown>,
            &Transform,
            Option<&crate::fx::Resumes<SavedLook>>,
            Has<Alone>,
        ),
        Or<(Added<Thrown>, Added<Alone>)>,
    >,
    (data, assets, mut looks): (Option<Res<Data>>, Res<AssetServer>, ResMut<Looks>),
    (mut effects, mut meshes, mut dice): (
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
        ResMut<Dice>,
    ),
) {
    for (entity, thrown, place, resumed, alone) in &balls {
        // A loaded ball's look goes on as it went, one whose ball had landed on its own (#3779).
        let kept = match resumed {
            Some(crate::fx::Resumes(saved)) => saved.clone(),
            None => {
                let Some(colour) = thrown.and_then(|thrown| particles::ball_colour(thrown.0))
                else {
                    continue;
                };
                SavedLook {
                    look: TrapBall::new(colour, &mut dice.0),
                    place: place.translation,
                }
            }
        };
        if !looks.made {
            looks.made = true;
            if let Some(data) = data.as_deref() {
                looks.model = crate::npcs::model_files(&data.0.assets)
                    .ok()
                    .and_then(|files| files.get(particles::BALL_MODEL).cloned());
                if looks.model.is_none() {
                    warn!(
                        "thrown balls: no {}; their bottles are not drawn",
                        particles::BALL_MODEL
                    );
                }
                let image = particle_texture(&data.0.assets, &assets, particles::BALL_TEXTURE);
                if image.is_none() {
                    warn!(
                        "thrown balls: no texture {}; their glows are not drawn",
                        particles::BALL_TEXTURE
                    );
                }
                looks.glows =
                    image.map(|image| effects.add(particle_material(image, AlphaMode::Add)));
            }
        }
        let model = looks.model.as_ref().map(|model| {
            commands
                .spawn((
                    model_looks::scene(&assets, model),
                    Transform::from_translation(kept.place)
                        .with_scale(Vec3::splat(iso::MODEL_SCALE)),
                    model_looks::Ordered::default(),
                    DespawnOnExit(AppState::InGame),
                ))
                .id()
        });
        let mesh = meshes.add(empty());
        let mut shown = commands.spawn((
            Transform::IDENTITY,
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ));
        if let Some(material) = looks.glows.clone() {
            shown.with_child((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material),
                Transform::IDENTITY,
                NoFrustumCulling,
                RenderLayers::layer(iso::UNTINTED),
            ));
        }
        shown.insert(Shown {
            ball: (!alone).then_some(entity),
            look: kept.look,
            model,
            place: kept.place,
            mesh,
        });
        if alone {
            commands.entity(entity).despawn();
        } else if resumed.is_some() {
            commands
                .entity(entity)
                .remove::<crate::fx::Resumes<SavedLook>>();
        }
    }
}

/// Runs each ball's look a frame on (`0x79E730`, `0x79E900`): its bottle at its place, tumbling
/// about the models' x and then y, and its glows; it goes with its last glow.
fn fly(
    mut commands: Commands,
    time: Res<Time>,
    mut shown: Query<(Entity, &mut Shown)>,
    balls: Query<&Transform, With<Thrown>>,
    mut transforms: Query<&mut Transform, Without<Thrown>>,
    (mut dice, mut meshes, orders): (ResMut<Dice>, ResMut<Assets<Mesh>>, crate::fx::Orders),
) {
    let dt = time.delta_secs().min(0.1);
    let s = iso::MODEL_SCALE;
    let (across, down) = iso::fx_axes();
    for (entity, mut look) in &mut shown {
        let look = &mut *look;
        match look.ball.map(|ball| balls.get(ball)) {
            Some(Ok(place)) => look.place = place.translation,
            _ => {
                if look.ball.take().is_some() {
                    look.look.end();
                }
            }
        }
        look.look.update(dt, models(look.place), &mut dice.0);
        if look.look.done() {
            if let Some(model) = look.model {
                commands.entity(model).try_despawn();
            }
            commands.entity(entity).despawn();
            continue;
        }
        if let Some(mut at) = look.model.and_then(|model| transforms.get_mut(model).ok()) {
            let [x, y] = look.look.turns;
            at.translation = look.place;
            at.rotation = Quat::from_axis_angle(down, y) * Quat::from_axis_angle(across, x);
        }
        let mut quads = Quads::default();
        for glow in &look.look.system.particles {
            quads.push(
                world(glow.place),
                glow.size * s,
                0.0,
                (Vec2::ZERO, 1.0),
                look.look.glow_colour(),
            );
        }
        if let Some(mut mesh) = meshes.get_mut(&look.mesh) {
            // At its object's place in the order, which a moving object heads in its cell (#2188).
            quads.in_order(orders.at(look.place), Vec3::ZERO);
            quads.into_mesh(&mut mesh);
        }
    }
}

/// The thrown balls' looks.
pub struct TrapBallsPlugin;

impl Plugin for TrapBallsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Dice>()
            .init_resource::<Looks>()
            .add_systems(
                Update,
                (show, fly)
                    .chain()
                    .in_set(Playing)
                    .in_set(Unpaused)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}
