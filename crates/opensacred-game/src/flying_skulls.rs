//! The look of the death's kiss's flying skull (905, `FX_FLYINGSKULL`, #1092; docs/re/effects.md,
//! "The flying skull"): each skull `spells` sends shows its model at twice its size, turned to its
//! heading, at a point that wobbles about it, and leaves a trail of orange glows behind it, added
//! whole and untinted by the night (`opensacred_rules::particles::FlyingSkull`); its skull gone,
//! its model goes and its trail fades out.

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::prelude::*;
use opensacred_rules::particles::{self, FlyingSkull, skull_turn};

use crate::bolt_looks::{models, world};
use crate::frame::{Playing, Unpaused};
use crate::fx::{Effect, Quads, empty, particle_texture, whole_material};
use crate::game::{AppState, Data};
use crate::spawning::Rng;
use crate::spells::Skull;
use crate::{iso, models as model_looks};

/// The trail's dice.
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x905))
    }
}

/// What the looks take, found at the first skull: its model, relative to the asset directory, and
/// its trail's material.
#[derive(Resource, Default)]
struct Looks {
    made: bool,
    model: Option<String>,
    trail: Option<Handle<Effect>>,
}

/// A skull's look, which outlives its skull while its trail fades: its skull while it flies, its
/// system, its model, its place, and its trail's mesh.
#[derive(Component)]
struct Shown {
    skull: Option<Entity>,
    look: FlyingSkull,
    model: Option<Entity>,
    place: Vec3,
    mesh: Handle<Mesh>,
}

/// A look carried alone by a load, its skull gone, which [`show`] makes and then lets go
/// (#3779).
#[derive(Component)]
struct Alone;

/// A flying skull's look as a save keeps it (#3779, the epic #3753): its state and its place.
/// A load gives a flying skull's to its skull made again (`spells::SavedSkull`), and makes one
/// that outlives its skull again on its own.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename = "SavedFlyingSkull")]
pub struct SavedLook {
    look: FlyingSkull,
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

/// The look of the skull `skull` as a save keeps it with its skull, if it shows (#3779).
pub(crate) fn saved_look(world: &World, skull: Entity) -> Option<SavedLook> {
    let mut shown = world.try_query::<&Shown>()?;
    shown
        .iter(world)
        .find(|shown| shown.skull == Some(skull))
        .map(SavedLook::of)
}

/// The looks in `world` that outlive their skulls, as a save keeps them (#3779).
pub(crate) fn saved(world: &mut World) -> Vec<SavedLook> {
    let mut shown = world.query::<&Shown>();
    shown
        .iter(world)
        .filter(|shown| shown.skull.is_none())
        .map(SavedLook::of)
        .collect()
}

/// Makes a loaded save's looks that outlived their skulls again, each on its own (#3779).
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

/// Gives each new skull its look: its model and its trail (`0x7A6370`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn show(
    mut commands: Commands,
    skulls: Query<
        (
            Entity,
            Option<&Skull>,
            &Transform,
            Option<&crate::fx::Resumes<SavedLook>>,
            Has<Alone>,
        ),
        Or<(Added<Skull>, Added<Alone>)>,
    >,
    (data, assets, mut looks): (Option<Res<Data>>, Res<AssetServer>, ResMut<Looks>),
    (mut effects, mut meshes): (ResMut<Assets<Effect>>, ResMut<Assets<Mesh>>),
) {
    for (entity, skull, place, resumed, alone) in &skulls {
        // A loaded skull's look goes on as it went, one whose skull had gone on its own, its
        // model gone with it (#3779).
        let kept = match (resumed, skull) {
            (Some(crate::fx::Resumes(saved)), _) => saved.clone(),
            (None, Some(skull)) => SavedLook {
                look: FlyingSkull::new(skull.seconds()),
                place: place.translation,
            },
            (None, None) => continue,
        };
        if !looks.made {
            looks.made = true;
            if let Some(data) = data.as_deref() {
                looks.model = crate::npcs::model_files(&data.0.assets)
                    .ok()
                    .and_then(|files| files.get(particles::SKULL_MODEL).cloned());
                if looks.model.is_none() {
                    warn!(
                        "flying skulls: no {}; the skulls are not drawn",
                        particles::SKULL_MODEL
                    );
                }
                let image =
                    particle_texture(&data.0.assets, &assets, particles::SKULL_TRAIL_TEXTURE);
                if image.is_none() {
                    warn!(
                        "flying skulls: no texture {}; their trails are not drawn",
                        particles::SKULL_TRAIL_TEXTURE
                    );
                }
                looks.trail = image.map(|image| effects.add(whole_material(image)));
            }
        }
        let model = looks.model.as_ref().filter(|_| !alone).map(|model| {
            commands
                .spawn((
                    model_looks::scene(&assets, model),
                    Transform::from_translation(kept.place)
                        .with_scale(Vec3::splat(particles::SKULL_SCALE * iso::MODEL_SCALE)),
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
        // Its Direct3D light, following it while it flies, then where it stopped (`0x7A5DE0`,
        // `0x7A6040`).
        let owner = shown.id();
        shown.commands().spawn(crate::fx_lights::light(
            crate::fx_lights::SKULL,
            crate::fx_lights::LOW,
            kept.place,
            owner,
            ((!alone).then_some(entity), Vec3::ZERO),
        ));
        if let Some(material) = looks.trail.clone() {
            shown.with_child((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material),
                Transform::IDENTITY,
                NoFrustumCulling,
                RenderLayers::layer(iso::UNTINTED),
            ));
        }
        shown.insert(Shown {
            skull: (!alone).then_some(entity),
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

/// The skull model's turn by its heading `heading` in the world: by its heading in the flights'
/// frame, the system's own, which its homing flight takes to the world ([`iso::in_flight`];
/// docs/re/effects.md, "The flying skull").
fn turned(heading: Vec3) -> Quat {
    iso::model_turn(skull_turn(iso::in_flight(heading)))
}

/// Runs each skull's look a frame on (`0x7A5F40`, `0x7A6040`): its model at its wobbling point,
/// turned to its heading, while it flies, and its trail; it goes with its last glow.
fn fly(
    mut commands: Commands,
    time: Res<Time>,
    mut shown: Query<(Entity, &mut Shown)>,
    skulls: Query<(&Skull, &Transform)>,
    mut transforms: Query<&mut Transform, Without<Skull>>,
    (mut dice, mut meshes, orders): (ResMut<Dice>, ResMut<Assets<Mesh>>, crate::fx::Orders),
) {
    let dt = time.delta_secs().min(0.1);
    let s = iso::MODEL_SCALE;
    let ramp = FlyingSkull::ramp();
    for (entity, mut look) in &mut shown {
        let look = &mut *look;
        let heading = match look.skull.map(|skull| skulls.get(skull)) {
            Some(Ok((skull, place))) => {
                look.place = place.translation;
                Some(skull.heading())
            }
            _ => {
                if look.skull.take().is_some() {
                    look.look.end();
                }
                None
            }
        };
        look.look.update(dt, models(look.place), &mut dice.0);
        match (look.look.flies(), look.model) {
            (Some(wobble), Some(model)) => {
                if let Ok(mut at) = transforms.get_mut(model) {
                    at.translation = look.place + world(wobble);
                    if let Some(heading) = heading {
                        at.rotation = turned(heading);
                    }
                }
            }
            (None, Some(model)) => {
                commands.entity(model).try_despawn();
                look.model = None;
            }
            _ => {}
        }
        if look.look.done() {
            commands.entity(entity).despawn();
            continue;
        }
        let mut quads = Quads::default();
        for glow in &look.look.system.particles {
            quads.push(
                world(glow.place),
                glow.size * s,
                0.0,
                (Vec2::ZERO, 1.0),
                ramp.at(glow.life),
            );
        }
        if let Some(mut mesh) = meshes.get_mut(&look.mesh) {
            // At its object's place in the order, which a moving object heads in its cell (#2188).
            quads.in_order(orders.at(look.place), Vec3::ZERO);
            quads.into_mesh(&mut mesh);
        }
    }
}

/// The flying skulls' looks.
pub struct FlyingSkullsPlugin;

impl Plugin for FlyingSkullsPlugin {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_skull_turns_by_its_heading_in_the_flights_frame() {
        // docs/re/effects.md, "The flying skull": `atan2(−y, x) + π/2` of its heading in the
        // system's frame, which its flight takes to the world foreshortened by the camera's tilt.
        let heading = iso::flight([1.0, 1.0]).normalize();
        let want = iso::model_turn(skull_turn([1.0, 1.0]));
        let off = turned(heading).angle_between(want);
        assert!(off < 0.1_f32.to_radians(), "{off}");
    }
}
