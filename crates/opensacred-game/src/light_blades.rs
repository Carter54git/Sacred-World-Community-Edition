//! The look of the Seraphim's blades of light (#1092; docs/re/effects.md, "The blades of light"):
//! about its caster for its seconds (`spells`), `cParticleSystem_holywall` draws (814, `0x7846C0`)
//! a glow on the ground under it, laid over by its alpha, a ring of dots of light at its size and
//! two spirals of them climbing from the ring and turning (`opensacred_rules::particles::Blades`),
//! and a spark at each spiral's top, the dots and sparks facing the camera and added whole; all
//! untinted by the night.

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::prelude::*;
use opensacred_rules::particles::{self, Blades};
use opensacred_rules::spawning::Rng;

use crate::frame::Playing;
use crate::fx::{Effect, Quads, empty, particle_material, particle_texture, whole_material};
use crate::game::{AppState, Data};
use crate::iso;

/// A blades of light's object to give its look, of its caster (`spells::strikes_about`).
#[derive(Component)]
pub(crate) struct Look(pub Entity);

/// A blades of light's look: its turn and height, its radius in its frame (its caster's size,
/// `0x428CE0`), its dice, and its parts' meshes, the glow's, the dots' and the sparks'.
#[derive(Component)]
struct Shown {
    blades: Blades,
    radius: f32,
    dice: Rng,
    parts: [Handle<Mesh>; 3],
}

/// The glow's, the dots' and the sparks' materials, made as the first blades show; none where a
/// texture is missing.
#[derive(Resource, Default)]
struct Materials(Option<[Option<Handle<Effect>>; 3]>);

/// A blades of light's look as a save keeps it with its object (#3775): its caster by its
/// name and its blades, radius and dice, none for one not shown yet.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
// Named apart from the other modules' saved looks, which the saves' layouts trace by name (#4097);
// RON writes no names.
#[serde(rename = "LightBladesLook")]
pub struct SavedLook {
    #[serde(with = "crate::names::required")]
    caster: Entity,
    shown: Option<(Blades, f32, Rng)>,
}

impl bevy::ecs::entity::MapEntities for SavedLook {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.caster = mapper.get_mapped(self.caster);
    }
}

/// The look of the blades of light's object `object` as a save keeps it, if it has one.
pub(crate) fn saved_look(world: &World, object: Entity) -> Option<SavedLook> {
    let Look(caster) = *world.get::<Look>(object)?;
    let shown = world
        .get::<Shown>(object)
        .map(|shown| (shown.blades, shown.radius, shown.dice.clone()));
    Some(SavedLook { caster, shown })
}

/// Gives the loaded object `object` its look as the save kept it.
pub(crate) fn look_again(object: &mut EntityWorldMut<'_>, saved: SavedLook) {
    object.insert(Look(saved.caster));
    if let Some(shown) = saved.shown {
        object.insert(crate::fx::Resumes(shown));
    }
}

/// The seed of the looks' `rand()` (**estimate**: any).
const SEED: usize = 0x32E;

/// Gives each new blades of light its look (`0x784C90`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources as arguments"
)]
fn show(
    mut commands: Commands,
    looks: Query<
        (
            Entity,
            &Look,
            Option<&crate::fx::Resumes<(Blades, f32, Rng)>>,
        ),
        Added<Look>,
    >,
    sizes: Query<&crate::arrows::Size>,
    (data, assets, mut made, mut materials, mut meshes): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Materials>,
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
    ),
) {
    for (entity, &Look(caster), resumed) in &looks {
        let parts_materials = made
            .0
            .get_or_insert_with(|| {
                let image = |name: &str| {
                    let image = data
                        .as_ref()
                        .and_then(|data| particle_texture(&data.0.assets, &assets, name));
                    if image.is_none() {
                        warn!("light blades: no texture {name}; its part is not drawn");
                    }
                    image
                };
                let disc = image(particles::BLADES_DISC_TEXTURE)
                    .map(|image| materials.add(particle_material(image, AlphaMode::Blend)));
                let [dots, sparks] = [
                    particles::BLADES_DOT_TEXTURE,
                    particles::BLADES_SPARK_TEXTURE,
                ]
                .map(|name| image(name).map(|image| materials.add(whole_material(image))));
                [disc, dots, sparks]
            })
            .clone();
        let parts = [
            meshes.add(empty()),
            meshes.add(empty()),
            meshes.add(empty()),
        ];
        for (mesh, material) in parts.iter().zip(parts_materials) {
            if let Some(material) = material {
                commands.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                    RenderLayers::layer(iso::UNTINTED),
                    ChildOf(entity),
                ));
            }
        }
        let radius = sizes
            .get(caster)
            .map_or(crate::arrows::size(0), |size| size.0);
        let index = usize::try_from(entity.index_u32()).unwrap_or(0);
        // A loaded look shows on as it showed (#3775).
        let (blades, radius, dice) = match resumed {
            Some(crate::fx::Resumes(shown)) => shown.clone(),
            None => (Blades::default(), radius, crate::seed::dice(SEED ^ index)),
        };
        commands
            .entity(entity)
            .remove::<crate::fx::Resumes<(Blades, f32, Rng)>>()
            .insert(Shown {
                blades,
                radius,
                dice,
                parts,
            });
    }
}

/// Runs each blades of light's look a frame on (`0x784630`, `0x7846C0`), about its object's place,
/// which goes with its caster.
fn run(
    time: Res<Time>,
    mut shown: Query<(&mut Shown, &GlobalTransform)>,
    mut meshes: ResMut<Assets<Mesh>>,
    orders: crate::fx::Orders,
) {
    let dt = time.delta_secs().min(0.1);
    let s = iso::MODEL_SCALE;
    let (across, down) = iso::fx_axes();
    // A point of its frame about its place, at the world's scale.
    let at = |[x, y, z]: [f32; 3]| (across * x + down * y + Vec3::Y * z) * s;
    for (mut shown, place) in &mut shown {
        let shown = &mut *shown;
        shown.blades.update(dt);
        let mut disc = Quads::default();
        let half = (shown.radius + particles::BLADES_DISC_BEYOND) * s;
        let ground = Vec3::Y * crate::iso::GROUND_LIFT;
        disc.push_corners(
            [
                ground + (-across - down) * half,
                ground + (across - down) * half,
                ground + (across + down) * half,
                ground + (-across + down) * half,
            ],
            [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
            particles::BLADES_DISC_COLOUR,
        );
        let mut dots = Quads::default();
        for dot in shown.blades.dots(shown.radius) {
            dots.push_facing(
                at(dot),
                particles::BLADES_DOT_HALF * s,
                particles::BLADES_DOT_COLOURS,
            );
        }
        let (least, more) = particles::BLADES_SPARK_HALF;
        // The spark's half side rolled at each draw, its least and up to its more.
        let roll = shown.dice.unit();
        let spark = (least + more * roll) * s;
        let mut sparks = Quads::default();
        for at_top in shown.blades.sparks(shown.radius) {
            sparks.push_facing(at(at_top), spark, [[1.0; 4]; 4]);
        }
        // At its object's place in the order, as the original draws the system (#2188).
        let origin = place.translation();
        let order = orders.at(origin);
        for (handle, mut quads) in shown.parts.iter().zip([disc, dots, sparks]) {
            if let Some(mut mesh) = meshes.get_mut(handle) {
                quads.in_order(order, origin);
                quads.into_mesh(&mut mesh);
            }
        }
    }
}

/// The blades of light's looks.
pub struct LightBladesPlugin;

impl Plugin for LightBladesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Materials>().add_systems(
            Update,
            (show, run)
                .chain()
                .in_set(Playing)
                .run_if(in_state(AppState::InGame)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::tests::{centre, looks_app, quads_of, tick};

    /// An app of the blades of light.
    fn blades() -> App {
        let mut app = looks_app();
        app.init_resource::<Materials>();
        app
    }

    /// The blades of light's object of `caster` at `at`.
    fn blades_of(world: &mut World, caster: Entity, at: Vec3) -> Entity {
        world
            .spawn((Look(caster), GlobalTransform::from_translation(at)))
            .id()
    }

    #[test]
    fn the_blades_of_light_stand_at_their_casters_size_a_heros_50() {
        // docs/re/effects.md, "The blades of light" (`0x784C90`): its radius its caster's size
        // (`0x428CE0`), 50 for the heroes; its turn and height 0.
        let mut app = blades();
        let world = app.world_mut();
        let ogre = world.spawn(crate::arrows::Size(80.0)).id();
        let hero = world.spawn_empty().id();
        let of_ogre = blades_of(world, ogre, Vec3::ZERO);
        let of_hero = blades_of(world, hero, Vec3::ZERO);
        world.run_system_cached(show).unwrap();
        for (object, radius) in [(of_ogre, 80.0), (of_hero, 50.0)] {
            let shown = world.get::<Shown>(object).unwrap();
            assert_eq!((shown.blades, shown.radius), (Blades::default(), radius));
        }
    }

    #[test]
    fn the_blades_of_light_lay_a_glow_beyond_their_ring_500_dots_and_two_rolled_sparks() {
        // docs/re/effects.md, "The blades of light" (`0x784630`, `0x7846C0`): its turn on by 5
        // radians a second and its height up by 33; a glow of the half side of its radius and 20
        // under it in (175, 175, 255); 100 dots on its ring and two spirals of 200 of the half side
        // 4, their corners' colours; a white spark at each spiral's top of the half side 15 and up
        // to 10 more at random at each draw.
        let mut app = blades();
        let world = app.world_mut();
        let caster = world.spawn(crate::arrows::Size(60.0)).id();
        let at = Vec3::new(900.0, 15.0, 300.0);
        let object = blades_of(world, caster, at);
        world.run_system_cached(show).unwrap();
        let parts = world.get::<Shown>(object).unwrap().parts.clone();
        let s = iso::MODEL_SCALE;
        let (across, down) = iso::fx_axes();
        let frame_at = |[x, y, z]: [f32; 3]| (across * x + down * y + Vec3::Y * z) * s;
        let lift = Vec3::Y * iso::GROUND_LIFT;
        let mut halves = Vec::new();
        for frame in 1..=6_u8 {
            tick(world, 0.1);
            world.run_system_cached(run).unwrap();
            let blades = world.get::<Shown>(object).unwrap().blades;
            let t = 0.1 * f32::from(frame);
            assert!((blades.angle - 5.0 * t).abs() < 1e-4, "{}", blades.angle);
            assert!((blades.height - 33.0 * t).abs() < 1e-3, "{}", blades.height);
            let [disc, dots, sparks] = parts.each_ref().map(|part| quads_of(world, part));
            let [(corners, colours)] = disc.try_into().unwrap();
            assert_eq!(colours, [particles::BLADES_DISC_COLOUR; 4]);
            assert!(corners[0].distance(lift + (-across - down) * 80.0 * s) < 1e-3);
            assert!(corners[2].distance(lift + (across + down) * 80.0 * s) < 1e-3);
            let wanted = blades.dots(60.0);
            assert_eq!(dots.len(), 500);
            let [bottom_left, top_left, bottom_right, top_right] = particles::BLADES_DOT_COLOURS;
            for ((corners, colours), dot) in dots.iter().zip(wanted) {
                assert!(centre(corners).distance(frame_at(dot)) < 1e-3);
                let half = (corners[0] - centre(corners)).length();
                assert!((half - 4.0 * s * std::f32::consts::SQRT_2).abs() < 1e-3);
                assert_eq!(*colours, [bottom_left, bottom_right, top_right, top_left]);
            }
            assert_eq!(sparks.len(), 2);
            for ((corners, colours), top) in sparks.iter().zip(blades.sparks(60.0)) {
                assert!(centre(corners).distance(frame_at(top)) < 1e-3);
                assert_eq!(*colours, [[1.0; 4]; 4]);
                let half = (corners[0] - centre(corners)).length() / std::f32::consts::SQRT_2;
                assert!(
                    (15.0 * s - 1e-3..=25.0 * s + 1e-3).contains(&half),
                    "{half}"
                );
                halves.push(half);
            }
            // Both sparks of one roll a draw.
            assert!((halves[halves.len() - 1] - halves[halves.len() - 2]).abs() < 1e-3);
        }
        assert!(
            halves.iter().any(|&half| (half - halves[0]).abs() > 1e-2),
            "{halves:?}"
        );
    }

    #[test]
    fn the_blades_of_light_saved_turn_on_about_their_caster_of_its_name() {
        // #3775: its caster by its name and its blades, radius and dice.
        use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
        let mut app = blades();
        app.add_plugins(NamesPlugin);
        let world = app.world_mut();
        let hero = world.spawn(Named(Id::Hero)).id();
        let shown = (
            Blades {
                angle: 1.5,
                height: 40.0,
            },
            70.0,
            Rng::of(4, 5, 6),
        );
        let object = world
            .spawn((
                Look(hero),
                Shown {
                    blades: shown.0,
                    radius: shown.1,
                    dice: shown.2.clone(),
                    parts: Default::default(),
                },
            ))
            .id();
        let none = world.spawn_empty().id();
        assert!(saved_look(world, none).is_none());
        let look = saved_look(world, object).unwrap();
        let mut refs = Refs::default();
        let look = mapped(
            look,
            &mut Saving {
                world: &*world,
                refs: &mut refs,
            },
        );
        let text = crate::saves::text_of(&(&refs, &look)).unwrap();
        let (refs, look): (Refs, SavedLook) = ron::from_str(&text).unwrap();
        let mut loaded = blades();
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
        let mut object = world.spawn(GlobalTransform::default());
        look_again(&mut object, look);
        let object = object.id();
        world.run_system_cached(show).unwrap();
        let entity = world.entity(object);
        let again = entity.get::<Shown>().unwrap();
        assert_eq!(entity.get::<Look>().map(|look| look.0), Some(hero));
        assert_eq!((again.blades, again.radius, again.dice.clone()), shown);
        assert!(!entity.contains::<crate::fx::Resumes<(Blades, f32, Rng)>>());
    }
}
