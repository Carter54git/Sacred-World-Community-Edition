//! The healings' sights (784, `FX_HEALING`, #1092; docs/re/effects.md, "The healing"): each heal,
//! the hero's spell 7 (`spells`), a healer's (`creature_casts`) or the goblin mages' ball's on its
//! caster's friends, bursts 400 sparks on a ring about its creature's feet, which it follows,
//! that rise ever faster and shrink, turned and added by their alpha in a hero's red or a creature's pale blue, for
//! 2.45 s, untinted by the night (`opensacred_rules::particles::HealingSight`); each sounds
//! [`HEALING_SOUND`] as it starts, whoever heals.

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::prelude::*;
use opensacred_rules::particles::{HEALING_TEXTURE, HealingSight, healing_corners};

use crate::bolt_looks::world;
use crate::frame::{Playing, Unpaused};
use crate::fx::{Effect, Quads, empty, particle_material, particle_texture};
use crate::game::{AppState, Data};
use crate::iso;
use crate::spawning::Rng;

/// A sight to make at its creature's feet ([`make`]): whose heal it is, a hero's or a creature's.
#[derive(Component)]
struct Unmade {
    target: Entity,
    hero: bool,
}

/// A sight that shows at its creature: its look, its corners' colours and its mesh.
#[derive(Component)]
struct Shown {
    /// Its creature and whether a hero's, as it was asked.
    target: Entity,
    hero: bool,
    look: HealingSight,
    corners: [[f32; 4]; 4],
    mesh: Handle<Mesh>,
}

/// A healing's sight as a save keeps it (#3779, the epic #3753): its creature by its name,
/// whether a hero's, and its look; a load makes it again at its creature, going on as it went.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename = "SavedHealingSight")]
pub struct SavedLook {
    #[serde(with = "crate::names::required")]
    target: Entity,
    hero: bool,
    look: HealingSight,
}

impl bevy::ecs::entity::MapEntities for SavedLook {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.target = mapper.get_mapped(self.target);
    }
}

/// The healings' sights in `world` as a save keeps them (#3779).
pub(crate) fn saved(world: &mut World) -> Vec<SavedLook> {
    let mut shown = world.query::<&Shown>();
    shown
        .iter(world)
        .map(|shown| SavedLook {
            target: shown.target,
            hero: shown.hero,
            look: shown.look.clone(),
        })
        .collect()
}

/// Makes a loaded save's healings' sights again (#3779); one whose creature the load finds not is
/// left out.
pub(crate) fn again(world: &mut World, looks: Vec<SavedLook>) {
    for saved in looks {
        if crate::names::found(Some(saved.target)).is_none() {
            continue;
        }
        world.spawn((
            Unmade {
                target: saved.target,
                hero: saved.hero,
            },
            crate::fx::Resumes(saved.look),
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// The sparks' material, made as first asked; none where its texture is missing.
#[derive(Resource, Default)]
struct Looks(Option<Option<Handle<Effect>>>);

/// The sights' dice.
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x784))
    }
}

/// The healing's object's `MAGE_HEALING` as it starts, at its target, which it follows
/// (`cParticleSystem_healing`, 784, `0x774330`), besides the hero's cast's `SPELL_HEALING`.
const HEALING_SOUND: u32 = 2020;

/// Starts the sight of a heal of `target`, a hero's or a creature's (the event `0x10`).
pub(crate) fn heal(commands: &mut Commands, target: Entity, hero: bool) {
    commands.spawn((Unmade { target, hero }, DespawnOnExit(AppState::InGame)));
}

/// Gives each new sight its sparks at its creature's feet (`0x774330`, its first run
/// `0x773FC0`), its mesh and its material, and sounds it ([`HEALING_SOUND`]) unless a load
/// resumes it.
fn make(
    mut commands: Commands,
    unmade: Query<(Entity, &Unmade, Option<&crate::fx::Resumes<HealingSight>>)>,
    places: Query<&GlobalTransform>,
    (data, assets, mut looks, mut dice): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Looks>,
        ResMut<Dice>,
    ),
    (mut effects, mut meshes, mut sounds): (
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
        MessageWriter<crate::sfx::Play>,
    ),
) {
    for (entity, unmade, resumed) in &unmade {
        let Ok(at) = places.get(unmade.target) else {
            commands.entity(entity).despawn();
            continue;
        };
        if resumed.is_none() {
            sounds.write(crate::sfx::Play {
                sound: crate::sfx::Of::Id(HEALING_SOUND),
                at: Some(unmade.target),
                rate: (0.5, crate::sfx::Roll::None),
            });
        }
        let material = looks
            .0
            .get_or_insert_with(|| {
                let image = data
                    .as_ref()
                    .and_then(|data| particle_texture(&data.0.assets, &assets, HEALING_TEXTURE));
                if image.is_none() {
                    warn!("healings: no texture {HEALING_TEXTURE}; the healings are not drawn");
                }
                image.map(|image| effects.add(particle_material(image, AlphaMode::Add)))
            })
            .clone();
        let mesh = meshes.add(empty());
        let mut shown = commands.entity(entity);
        shown
            .remove::<(Unmade, crate::fx::Resumes<HealingSight>)>()
            .insert((
                Shown {
                    target: unmade.target,
                    hero: unmade.hero,
                    // A loaded sight goes on as it went (#3779).
                    look: resumed.map_or_else(
                        || HealingSight::new(&mut dice.0),
                        |crate::fx::Resumes(look)| look.clone(),
                    ),
                    corners: healing_corners(unmade.hero),
                    mesh: mesh.clone(),
                },
                Transform::from_translation(at.translation()),
                Visibility::default(),
            ));
        if let Some(material) = material {
            shown.with_child((
                Mesh3d(mesh),
                MeshMaterial3d(material),
                Transform::IDENTITY,
                NoFrustumCulling,
                RenderLayers::layer(iso::UNTINTED),
            ));
        }
    }
}

/// Runs each sight a frame on (`0x773FC0`, `0x774120`): at its creature's root while it is
/// there, else where it last was (the FX event `0x10`'s following, docs/re/effects.md, "The
/// healing"); its sparks turned, facing the camera, in its corners' colours; it goes with its
/// last spark.
fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut sights: Query<(Entity, &mut Shown, &mut Transform)>,
    places: Query<&GlobalTransform>,
    mut meshes: ResMut<Assets<Mesh>>,
    orders: crate::fx::Orders,
) {
    let dt = time.delta_secs().min(0.1);
    for (entity, mut shown, mut at) in &mut sights {
        if let Ok(place) = places.get(shown.target) {
            at.translation = place.translation();
        }
        shown.look.update(dt);
        if shown.look.done() {
            commands.entity(entity).despawn();
            continue;
        }
        let mut quads = Quads::default();
        for particle in &shown.look.system.particles {
            quads.push_facing_turned(
                world(particle.place),
                particle.size * iso::MODEL_SCALE,
                particle.angle,
                shown.corners,
            );
        }
        if let Some(mut mesh) = meshes.get_mut(&shown.mesh) {
            // At its place in the order (#2188), each quad where a model's texel at its point of
            // the cell lies, as the original depth tests the sparks against the creatures of its
            // cell (#4081).
            quads.in_order(orders.drawn_at(at.translation), at.translation);
            quads.into_mesh(&mut mesh);
        }
    }
}

/// The healings' sights.
pub struct HealingsPlugin;

impl Plugin for HealingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .init_resource::<Dice>()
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

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::ecs::system::RunSystemOnce;
    use bevy::mesh::VertexAttributeValues;
    use bevy::time::TimeUpdateStrategy;

    use super::*;

    /// The sounds played at entities, each its id and its entity.
    #[derive(Resource, Default)]
    struct Heard(Vec<(u32, Option<Entity>)>);

    fn hear(mut sounds: MessageReader<crate::sfx::Play>, mut heard: ResMut<Heard>) {
        heard
            .0
            .extend(sounds.read().filter_map(|play| match play.sound {
                crate::sfx::Of::Id(id) => Some((id, play.at)),
                crate::sfx::Of::Profile(..) => None,
            }));
    }

    /// An app that makes and runs the sights at frames of a twentieth of a second, of no texture.
    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<Effect>>()
            .init_resource::<Assets<bevy::render::storage::ShaderBuffer>>()
            .init_resource::<crate::models::Anchors>()
            .init_resource::<Looks>()
            .init_resource::<Dice>()
            .add_message::<crate::sfx::Play>()
            .init_resource::<Heard>()
            .add_systems(Update, (make, run, hear).chain());
        app
    }

    #[test]
    fn a_heal_sounds_at_its_creature_whoever_heals() {
        // The start `0x774330` plays `MAGE_HEALING` once, at its object on the healed.
        let mut app = app();
        let healed = app.world_mut().spawn(GlobalTransform::default()).id();
        heal(&mut app.world_mut().commands(), healed, false);
        app.world_mut().flush();
        app.update();
        app.update();
        assert_eq!(
            app.world().resource::<Heard>().0,
            [(HEALING_SOUND, Some(healed))]
        );
    }

    /// The sight of `target`: its place, its corners' colours and its mesh's quads, each its
    /// centre in the models' frame about the sight's place, where its mesh stands, and its
    /// vertices' colours.
    fn sight(app: &mut App, target: Entity) -> Option<(Vec3, [[f32; 4]; 4], Vec<Quad>)> {
        let world = app.world_mut();
        let (at, corners, mesh) = world
            .query::<(&Shown, &Transform)>()
            .iter(world)
            .find(|(shown, _)| shown.target == target)
            .map(|(shown, at)| (at.translation, shown.corners, shown.mesh.clone()))?;
        let mesh = world.resource::<Assets<Mesh>>().get(&mesh)?;
        let (
            Some(VertexAttributeValues::Float32x3(positions)),
            Some(VertexAttributeValues::Float32x4(colours)),
        ) = (
            mesh.attribute(Mesh::ATTRIBUTE_POSITION),
            mesh.attribute(Mesh::ATTRIBUTE_COLOR),
        )
        else {
            return None;
        };
        let quads = positions
            .chunks(4)
            .zip(colours.chunks(4))
            .map(|(corners, colours)| {
                let centre = corners.iter().map(|&p| Vec3::from_array(p)).sum::<Vec3>() / 4.0;
                (crate::bolt_looks::models(centre), colours.to_vec())
            })
            .collect();
        Some((at, corners, quads))
    }

    /// A quad of a sight: its centre in the models' frame and its vertices' colours.
    type Quad = ([f32; 3], Vec<[f32; 4]>);

    #[test]
    fn a_heal_bursts_its_sparks_on_a_ring_at_its_creatures_feet_in_a_heros_red_or_a_creatures_blue()
    {
        // `0x774330` and its first run `0x773FC0` (docs/re/effects.md, "The healing"): 400 sparks
        // on a ring of 20 about its creature's root, in a hero's red with a pink corner or a
        // creature's pale blue (`0xFF8080FF`).
        let mut app = app();
        let feet = Vec3::new(100.0, 4.0, 50.0);
        let hero = app
            .world_mut()
            .spawn(GlobalTransform::from_translation(feet))
            .id();
        let goblin = app
            .world_mut()
            .spawn(GlobalTransform::from_xyz(-30.0, 0.0, 80.0))
            .id();
        let gone = app.world_mut().spawn_empty().id();
        for (target, by_hero) in [(hero, true), (goblin, false), (gone, false)] {
            heal(&mut app.world_mut().commands(), target, by_hero);
        }
        app.world_mut().flush();
        app.update();
        let red = [1.0, 0.0, 0.0, 1.0];
        let pink = [1.0, 127.0 / 255.0, 127.0 / 255.0, 1.0];
        let blue = [128.0 / 255.0, 128.0 / 255.0, 1.0, 1.0];
        for (target, at, corners) in [
            (hero, feet, [red, pink, red, red]),
            (goblin, Vec3::new(-30.0, 0.0, 80.0), [blue; 4]),
        ] {
            let (place, kept, quads) = sight(&mut app, target).unwrap();
            assert_eq!((place, kept), (at, corners));
            assert_eq!(quads.len(), 400);
            for ([x, y, z], colours) in quads {
                assert!(
                    (x.hypot(y) - 20.0).abs() < 1e-2 && z.abs() < 1e-2,
                    "{x} {y} {z}"
                );
                assert!(colours.iter().all(|colour| corners.contains(colour)));
            }
        }
        // None for a creature with no place.
        let world = app.world_mut();
        assert_eq!(world.query::<&Shown>().iter(world).count(), 2);
        assert_eq!(world.query::<&Unmade>().iter(world).count(), 0);
    }

    #[test]
    fn a_heals_sight_follows_its_creature_and_stays_where_it_last_was_once_it_is_gone() {
        // The FX event `0x10` follows the target at its root (docs/re/effects.md, "The healing").
        let mut app = app();
        let goblin = app
            .world_mut()
            .spawn(GlobalTransform::from_xyz(10.0, 0.0, 20.0))
            .id();
        heal(&mut app.world_mut().commands(), goblin, false);
        app.world_mut().flush();
        app.update();
        let walked = Vec3::new(40.0, 2.0, 25.0);
        app.world_mut()
            .entity_mut(goblin)
            .insert(GlobalTransform::from_translation(walked));
        app.update();
        assert_eq!(sight(&mut app, goblin).map(|(at, ..)| at), Some(walked));
        // Its sparks about its place, on the ring at its creature's feet.
        let (.., quads) = sight(&mut app, goblin).unwrap();
        assert!(
            quads
                .iter()
                .all(|([x, y, _], _)| (x.hypot(*y) - 20.0).abs() < 1e-2)
        );
        app.world_mut().despawn(goblin);
        app.update();
        assert_eq!(sight(&mut app, goblin).map(|(at, ..)| at), Some(walked));
    }

    #[test]
    fn a_heals_sparks_rise_ever_faster_and_end_in_two_and_a_half_seconds() {
        // `0x773FC0` (docs/re/effects.md, "The healing"): the buoyancy `−(80U + 10)` raises them
        // ever faster; their life of −104 a second ends them, and the sight, at 2.45 s.
        let mut app = app();
        let hero = app.world_mut().spawn(GlobalTransform::default()).id();
        heal(&mut app.world_mut().commands(), hero, true);
        app.world_mut().flush();
        app.update();
        let mut heights = Vec::new();
        let mut last = 0.0;
        while let Some((.., quads)) = sight(&mut app, hero) {
            last = app.world().resource::<Time>().elapsed_secs();
            if [0.0, 1.0, 2.0].iter().any(|&t| (last - t).abs() < 1e-3) {
                let mean = quads.iter().map(|([.., z], _)| z).sum::<f32>() / 400.0;
                heights.push(mean);
            }
            app.update();
            assert!(last < 5.0);
        }
        assert!((last - 2.45).abs() < 0.06, "{last}");
        let [start, second, third] = heights[..] else {
            panic!("{heights:?}");
        };
        assert!(
            start < second && second - start < third - second,
            "{heights:?}"
        );
    }

    #[test]
    fn a_heals_sight_saved_goes_on_at_its_creature_and_one_of_a_creature_found_not_is_left_out() {
        // Docs/re/effects.md, "Each frame", "Through a save": a loaded system goes on as it went.
        let mut app = app();
        let feet = Vec3::new(7.0, 0.0, 9.0);
        let goblin = app
            .world_mut()
            .spawn(GlobalTransform::from_translation(feet))
            .id();
        let mut look = HealingSight::new(&mut crate::seed::dice(2));
        look.update(1.0);
        let kept = |target| SavedLook {
            target,
            hero: false,
            look: look.clone(),
        };
        again(
            app.world_mut(),
            vec![kept(goblin), kept(Entity::PLACEHOLDER)],
        );
        let world = app.world_mut();
        world.run_system_once(make).unwrap();
        let shown: Vec<(Entity, bool, HealingSight, Vec3)> = world
            .query::<(&Shown, &Transform)>()
            .iter(world)
            .map(|(shown, at)| (shown.target, shown.hero, shown.look.clone(), at.translation))
            .collect();
        assert_eq!(shown, [(goblin, false, look, feet)]);
    }
}
