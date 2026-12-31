//! The look of the light 20 (#1092; docs/re/effects.md, "The light"): on its bearer for its
//! seconds (`spells`), `cParticleSystem_maglite` draws (817, `0x784E90`) a ball of light of 21
//! flat slices of `PARTICLE_GLOW03` added by their alpha (`opensacred_rules::particles::
//! maglite_slices`) about its bearer's head (the FX event `0x2C`'s bone 20, kept on it at each
//! frame by the flag `0x200`), untinted by the night, and lights the night about it by the
//! spell's second value at its level. The ball lies at its bearer's place in the original's order
//! of drawing, each quad at its own depth from the root (`fx::Orders::borne_by`, #2220, #3458).

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::prelude::*;
use opensacred_rules::particles::{self, maglite_slices};

use crate::frame::Playing;
use crate::fx::{
    BoneMesh, Effect, LaidApart, Orders, Quads, empty, particle_material, particle_texture,
};
use crate::game::{AppState, Data};
use crate::{daynight, iso};

/// The bone the ball keeps to (bone 20).
const HEAD: [&str; 1] = [crate::making::HEAD];

/// A light's object to give its look: the radius of its light and its bearer
/// (`spells::strikes_about`).
#[derive(Component)]
pub(crate) struct Look {
    pub light: f32,
    pub bearer: Option<Entity>,
}

/// A light's look: its bearer, its ball's entity and the ball's mesh.
#[derive(Component)]
struct Shown {
    bearer: Option<Entity>,
    ball: Entity,
    mesh: Handle<Mesh>,
}

/// A magic light's look as a save keeps it with its object (#3775): its light and the bearer
/// it follows by its name; it has no state of its own to go on with.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
// Named apart from the other modules' saved looks, which the saves' layouts trace by name (#4097);
// RON writes no names.
#[serde(rename = "MagicLightLook")]
pub struct SavedLook {
    light: f32,
    #[serde(with = "crate::names::optional")]
    bearer: Option<Entity>,
}

impl bevy::ecs::entity::MapEntities for SavedLook {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.bearer = self.bearer.map(|bearer| mapper.get_mapped(bearer));
    }
}

/// The look of the magic light's object `object` as a save keeps it, if it has one.
pub(crate) fn saved_look(world: &World, object: Entity) -> Option<SavedLook> {
    let look = world.get::<Look>(object)?;
    Some(SavedLook {
        light: look.light,
        bearer: look.bearer,
    })
}

/// Gives the loaded object `object` its look as the save kept it.
pub(crate) fn look_again(object: &mut EntityWorldMut<'_>, saved: SavedLook) {
    object.insert(Look {
        light: saved.light,
        bearer: crate::names::found(saved.bearer),
    });
}

/// A light's lamp, of the object it goes with.
#[derive(Component)]
struct Lamp(Entity);

/// The ball's material, made as the first light shows; none where its texture is missing.
#[derive(Resource, Default)]
struct Made(Option<Option<Handle<Effect>>>);

/// Gives each new light its ball and its lamp (`0x7850D0`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources as arguments"
)]
fn show(
    mut commands: Commands,
    looks: Query<(Entity, &Look, &Transform), Added<Look>>,
    (data, assets, mut made, mut materials, mut meshes): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Made>,
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
    ),
) {
    for (entity, look, transform) in &looks {
        let material = made
            .0
            .get_or_insert_with(|| {
                let image = data.as_ref().and_then(|data| {
                    particle_texture(&data.0.assets, &assets, particles::MAGLITE_TEXTURE)
                });
                if image.is_none() {
                    warn!(
                        "magic lights: no texture {}; the light is not drawn",
                        particles::MAGLITE_TEXTURE
                    );
                }
                image.map(|image| materials.add(particle_material(image, AlphaMode::Add)))
            })
            .clone();
        let mesh = meshes.add(empty());
        let mut ball = commands.spawn((
            Transform::IDENTITY,
            Visibility::default(),
            NoFrustumCulling,
            RenderLayers::layer(iso::UNTINTED),
            BoneMesh,
            ChildOf(entity),
        ));
        if let Some(material) = material {
            ball.insert((Mesh3d(mesh.clone()), MeshMaterial3d(material)));
        }
        let ball = ball.id();
        commands.entity(entity).insert(Shown {
            bearer: look.bearer,
            ball,
            mesh,
        });
        debug!(
            "magic lights: {entity} at {:.0},{:.0} on {:?}, its light {}",
            transform.translation.x, transform.translation.z, look.bearer, look.light
        );
        if look.light > 0.0 {
            commands.spawn((
                Transform::from_translation(transform.translation.with_y(0.0)),
                daynight::Light(look.light),
                Lamp(entity),
                DespawnOnExit(AppState::InGame),
            ));
        }
    }
}

/// The ball: its slices flat in the systems' frame about its centre, at the world's scale.
fn ball() -> Quads {
    let s = iso::MODEL_SCALE;
    let (across, down) = iso::fx_axes();
    let mut quads = Quads::default();
    for (height, half) in maglite_slices() {
        let at = |x: f32, y: f32| (across * x * half + down * y * half + Vec3::Y * height) * s;
        quads.push_corners(
            [at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)],
            [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
            particles::MAGLITE_COLOUR,
        );
    }
    quads
}

/// Keeps each light's ball at its bearer's head (`0x5AA480`), its object at the bearer's place,
/// and lays the ball at its bearer's place in the order, each quad at its own depth from the root,
/// as its system follows the bearer (the flag `0x200`), or at its object's place without one
/// (#2220, #3458).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn keep(
    shown: Query<(&Shown, &GlobalTransform), Without<BoneMesh>>,
    mut balls: Query<
        (&mut Transform, &mut GlobalTransform),
        (
            With<BoneMesh>,
            Without<Shown>,
            Without<crate::models::Ordered>,
            Without<Camera3d>,
            Without<Name>,
        ),
    >,
    (children, bones, worn): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    (mut meshes, orders): (ResMut<Assets<Mesh>>, Orders),
) {
    for (shown, place) in &shown {
        let head = shown
            .bearer
            .and_then(|bearer| crate::making::bone(bearer, &HEAD, &children, (&bones, &worn)));
        let Ok((mut at, mut global)) = balls.get_mut(shown.ball) else {
            continue;
        };
        if let Some(head) = head {
            at.translation = head - place.translation();
        }
        let origin = place.translation() + at.translation;
        *global = GlobalTransform::from_translation(origin);
        let order = match shown.bearer {
            Some(bearer) => orders.borne_by(bearer),
            None => orders.at(place.translation()),
        };
        if let Some(mut mesh) = meshes.get_mut(&shown.mesh) {
            let mut quads = ball();
            quads.in_order(order, origin);
            quads.into_mesh(&mut mesh);
        }
    }
}

/// Keeps each light's lamp on its object's place on the ground, and puts it out as its object
/// goes.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
fn follow(
    mut commands: Commands,
    mut lamps: Query<
        (Entity, &Lamp, &mut Transform, &mut GlobalTransform),
        (Without<Shown>, LaidApart),
    >,
    shown: Query<&GlobalTransform, (With<Shown>, Without<Lamp>)>,
) {
    for (lamp, &Lamp(of), mut transform, mut global) in &mut lamps {
        match shown.get(of) {
            Ok(place) => {
                let ground = place.translation().with_y(0.0);
                transform.translation = ground;
                *global = GlobalTransform::from_translation(ground);
            }
            Err(_) => commands.entity(lamp).despawn(),
        }
    }
}

/// The lights' looks.
pub struct MagicLightsPlugin;

impl Plugin for MagicLightsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Made>()
            .add_systems(
                Update,
                show.in_set(Playing).run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                PostUpdate,
                (keep, follow)
                    .chain()
                    .after(TransformSystems::Propagate)
                    .before(VisibilitySystems::VisibilityPropagate)
                    .in_set(Playing)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::tests::{centre, looks_app, mesh_quads, quads_of};

    /// The lamps of `world`: what each lights, its radius and its place.
    fn lamps(world: &mut World) -> Vec<(Entity, f32, Vec3)> {
        world
            .query::<(&Lamp, &daynight::Light, &Transform)>()
            .iter(world)
            .map(|(&Lamp(of), light, at)| (of, light.0, at.translation))
            .collect()
    }

    /// A light's object of `light` on `bearer` at `at`.
    fn light_on(world: &mut World, light: f32, bearer: Option<Entity>, at: Vec3) -> Entity {
        world
            .spawn((
                Look { light, bearer },
                Transform::from_translation(at),
                GlobalTransform::from_translation(at),
            ))
            .id()
    }

    #[test]
    fn the_light_is_a_ball_of_21_flat_slices_55_across_at_its_middle() {
        // docs/re/effects.md, "The light" (`0x784E90`): 21 flat quads at the heights
        // `2.5 (k − 10)` about its place, each of the half side `√(3025 − h²)`, of (175, 175, 255)
        // at an alpha of 24.
        let s = iso::MODEL_SCALE;
        let mut mesh = empty();
        ball().into_mesh(&mut mesh);
        let quads = mesh_quads(&mesh);
        assert_eq!(quads.len(), 21);
        for ((corners, colours), k) in quads.iter().zip(0..21_u8) {
            let height = 2.5 * (f32::from(k) - 10.0);
            assert!(
                corners
                    .iter()
                    .all(|corner| (corner.y - height * s).abs() < 1e-4)
            );
            assert!(centre(corners).xz().length() < 1e-4);
            let half = (3_025.0 - height * height).sqrt();
            let corner = corners[0].xz().length() / std::f32::consts::SQRT_2;
            assert!((corner - half * s).abs() < 1e-3, "{k}: {corner}");
            assert_eq!(*colours, [particles::MAGLITE_COLOUR; 4]);
        }
        let widest = (quads[10].0[0].xz().length() / std::f32::consts::SQRT_2) / s;
        assert!((widest - 55.0).abs() < 1e-3);
    }

    #[test]
    fn the_light_keeps_its_ball_at_its_bearers_head_and_lights_the_ground_under_it() {
        // docs/re/effects.md, "The light": its FX event's case `0x2C` has it follow its bearer's
        // `Bip01 Head`, which the flag `0x200` keeps it at at each frame; its light by night the
        // spell's second value (`+0x9C`), untinted by the night itself.
        let mut app = looks_app();
        let world = app.world_mut();
        world.init_resource::<Made>();
        let at = Vec3::new(600.0, 8.0, 450.0);
        let bearer = world.spawn(GlobalTransform::from_translation(at)).id();
        let head = world
            .spawn((
                Name::new(crate::making::HEAD),
                GlobalTransform::from_translation(at + Vec3::Y * 140.0),
                ChildOf(bearer),
            ))
            .id();
        let object = light_on(world, 300.0, Some(bearer), at);
        // A light of no radius lights nothing.
        let dark = light_on(world, 0.0, None, Vec3::new(100.0, 0.0, 100.0));
        world.run_system_cached(show).unwrap();
        assert_eq!(lamps(world), [(object, 300.0, at.with_y(0.0))]);
        let shown = world.get::<Shown>(object).unwrap();
        let (ball, mesh) = (shown.ball, shown.mesh.clone());
        assert_eq!(shown.bearer, Some(bearer));
        assert!(
            world
                .get::<Shown>(dark)
                .is_some_and(|shown| shown.bearer.is_none())
        );
        let ball_of = world.entity(ball);
        assert_eq!(ball_of.get::<ChildOf>().map(ChildOf::parent), Some(object));
        assert_eq!(
            ball_of.get::<RenderLayers>(),
            Some(&RenderLayers::layer(iso::UNTINTED))
        );
        for (place, raised) in [(at, 140.0), (at + Vec3::new(30.0, 0.0, -20.0), 150.0)] {
            // Its bearer walks on, its object with it, the bearer's head raised.
            world
                .entity_mut(object)
                .insert(GlobalTransform::from_translation(place));
            world
                .entity_mut(head)
                .insert(GlobalTransform::from_translation(place + Vec3::Y * raised));
            world.run_system_cached(keep).unwrap();
            world.run_system_cached(follow).unwrap();
            let ball_at = world.get::<Transform>(ball).unwrap().translation;
            assert_eq!(ball_at, Vec3::Y * raised);
            assert_eq!(quads_of(world, &mesh).len(), 21);
            assert_eq!(lamps(world), [(object, 300.0, place.with_y(0.0))]);
        }
        // Its object gone, its lamp goes out.
        world.despawn(object);
        world.run_system_cached(follow).unwrap();
        assert!(lamps(world).is_empty());
    }

    #[test]
    fn a_light_saved_lights_on_about_its_bearer_of_its_name() {
        // #3775: its light and the bearer it follows by its name.
        use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
        let mut app = App::new();
        app.add_plugins(NamesPlugin);
        let world = app.world_mut();
        let hero = world.spawn(Named(Id::Hero)).id();
        let object = world
            .spawn(Look {
                light: 250.0,
                bearer: Some(hero),
            })
            .id();
        let none = world.spawn_empty().id();
        assert!(saved_look(world, none).is_none());
        let mut refs = Refs::default();
        let look = mapped(
            saved_look(world, object).unwrap(),
            &mut Saving {
                world: &*world,
                refs: &mut refs,
            },
        );
        let text = crate::saves::text_of(&(&refs, &look)).unwrap();
        let (refs, look): (Refs, SavedLook) = ron::from_str(&text).unwrap();
        let mut loaded = App::new();
        loaded.add_plugins(NamesPlugin);
        let world = loaded.world_mut();
        world.spawn_batch((0..3).map(|_| ()));
        let hero = world.spawn(Named(Id::Hero)).id();
        let look = mapped(
            look,
            &mut Loading {
                refs: &refs,
                names: world.resource::<Names>(),
                lost: 0,
            },
        );
        let mut object = world.spawn_empty();
        look_again(&mut object, look);
        let again = object.get::<Look>().map(|look| (look.light, look.bearer));
        assert_eq!(again, Some((250.0, Some(hero))));
    }
}
