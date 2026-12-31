//! The particle systems that make their particles once and live while they do (#1261;
//! docs/re/effects.md, "The undead's effects"): the ring of an undead that rises again and the
//! dust of a corpse that vanishes, the variants 3 and 4 of 781 (`TYPE_FX_PUZZLE_SOLVED_V`,
//! `opensacred_rules::particles::{rise_ring, body_end}`), drawn as the fires' billboards (`fx`): a
//! quad of each particle facing the camera, of its ramp's colour at its life, not tinted by the
//! night unless the light at it tints it (`Burst::tinted`). A ring follows the creature it rises
//! about; the dust stays where the corpse lay. A burst may stream on (`Burst::stream`, #1264),
//! pull its particles back (`Layer::pull`) or trail copies along its way (`Burst::trail`). One
//! made at a creature's model is drawn over it ([`spawn_over`], #2762), one at a figure where it
//! no longer stands against the models of its cell ([`spawn_drawn_in`]). Each lies on a
//! building's floor as [`On`] gives it. The other modules' bursts are made here too
//! (`hit_sparks`, `change_sparks`, `poison_rings`, `lightning_strikes`, `script_particles`).

use std::collections::HashMap;

use bevy::camera::visibility::VisibilitySystems;
use bevy::prelude::*;
use opensacred_rules::particles::{Blend, Burst, System, spark_trail};

use crate::buildings::Layered;
use crate::frame::{Playing, Unpaused};
use crate::fx::{BoneMesh, BoneMeshes, LaidApart, Quads, empty, particle_texture};
use crate::game::{AppState, Data};
use crate::iso;
use crate::terrain::{Heights, Level};

/// A burst to make at its entity's place ([`make`]), following `follows` where given, or drawn
/// over the model of `over`, or against the models of its cell where `drawn`.
#[derive(Component)]
pub struct Unmade {
    burst: Burst,
    follows: Option<Entity>,
    over: Option<Entity>,
    drawn: bool,
}

#[cfg(test)]
impl Unmade {
    /// The burst it makes.
    pub(crate) fn burst(&self) -> &Burst {
        &self.burst
    }

    /// The entity it follows, where it follows one.
    pub(crate) fn follows(&self) -> Option<Entity> {
        self.follows
    }

    /// The creature whose model it is drawn over, where it is drawn over one.
    pub(crate) fn over(&self) -> Option<Entity> {
        self.over
    }

    /// Whether it is drawn against the models of its cell.
    pub(crate) fn drawn(&self) -> bool {
        self.drawn
    }
}

/// Where a burst lies among a building's floors as it is made, its layer shown and hidden with
/// the floor that the buildings' states show (`buildings::Layered`), as the original's
/// `sdk_CREATE` (`0x5FBA40`) gives an FX object the layer of the place it is given
/// (docs/re/effects.md, "Where in the frame", **On which level** and **What moves the object**).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum On {
    /// At the place of this entity, following it and on its bearer's layer from floor to floor,
    /// as the original moves a borne system's object into its bearer's cell and layer at each
    /// update: the layer of the entity, or of its nearest ancestor that has one (a bone's
    /// creature).
    Follows(Entity),
    /// Standing where it is made, on the layer of this creature or object as it is made: its
    /// maker's, or that of the one it is made at.
    LayerOf(Entity),
    /// Standing where it is made, on the layer of this level at its place
    /// (`buildings::layer_at`): none, the ground's, shown on every cell, for the ground.
    Level(Level),
}

/// Starts `burst` at `at`, following an entity or standing on a floor as `on` gives it: the
/// burst's entity.
pub fn spawn(commands: &mut Commands, burst: Burst, at: Vec3, on: On) -> Entity {
    let made = commands
        .spawn((
            Unmade {
                burst,
                follows: follows(on),
                over: None,
                drawn: false,
            },
            Transform::from_translation(at),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    commands.queue(move |world: &mut World| put_on_layer(world, made, on));
    made
}

/// Starts `burst` at `at`, the root of the model of `creature`, standing there on that creature's
/// layer and drawn over that model as the original draws a system after the creature standing in
/// its cell, depth tested against it (`fx::Orders::over`; the level-up's sparks, #2762): the
/// burst's entity.
pub fn spawn_over(commands: &mut Commands, burst: Burst, at: Vec3, creature: Entity) -> Entity {
    let made = commands
        .spawn((
            Unmade {
                burst,
                follows: None,
                over: Some(creature),
                drawn: false,
            },
            Transform::from_translation(at),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    commands.queue(move |world: &mut World| put_on_layer(world, made, On::LayerOf(creature)));
    made
}

/// [`spawn`] from a world, as the undead's raising runs (`undead`).
pub fn spawn_in(world: &mut World, burst: Burst, at: Vec3, on: On) {
    let made = world
        .spawn((
            Unmade {
                burst,
                follows: follows(on),
                over: None,
                drawn: false,
            },
            Transform::from_translation(at),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    put_on_layer(world, made, on);
}

/// [`spawn_over`] from a world (`group_looks`).
pub fn spawn_over_in(world: &mut World, burst: Burst, at: Vec3, creature: Entity) {
    let made = world
        .spawn((
            Unmade {
                burst,
                follows: None,
                over: Some(creature),
                drawn: false,
            },
            Transform::from_translation(at),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    put_on_layer(world, made, On::LayerOf(creature));
}

/// Starts `burst` at `at` from a world, standing there on the layer of `of` and drawn against the
/// models of its cell as the original draws a system after the creatures of its cell, its
/// billboards depth tested against them (`fx::Orders::drawn_at`; a member's figures where it no
/// longer stands, `group_looks`).
pub fn spawn_drawn_in(world: &mut World, burst: Burst, at: Vec3, of: Entity) {
    let made = world
        .spawn((
            Unmade {
                burst,
                follows: None,
                over: None,
                drawn: true,
            },
            Transform::from_translation(at),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    put_on_layer(world, made, On::LayerOf(of));
}

/// The entity whose place a burst made `on` follows.
fn follows(on: On) -> Option<Entity> {
    match on {
        On::Follows(entity) => Some(entity),
        On::LayerOf(_) | On::Level(_) => None,
    }
}

/// Puts the burst `made` on the layer that `on` gives it, following its bearer's
/// (`buildings::LayerOf`) where it follows one; nothing where that is the ground's.
fn put_on_layer(world: &mut World, made: Entity, on: On) {
    let (layered, bearer) = match on {
        On::Follows(entity) => match layer_of(world, entity) {
            Some((bearer, layered)) => (Some(layered), Some(bearer)),
            None => (None, None),
        },
        On::LayerOf(entity) => (layer_of(world, entity).map(|(_, layered)| layered), None),
        On::Level(level) => {
            let at = world.get::<Transform>(made).map(|at| at.translation);
            let heights = world.get_resource::<Heights>();
            let layered = heights
                .zip(at)
                .and_then(|(heights, at)| crate::buildings::layer_at(heights, at, level));
            (layered, None)
        }
    };
    let (Some(layered), Ok(mut made)) = (layered, world.get_entity_mut(made)) else {
        return;
    };
    made.insert(layered);
    if let Some(bearer) = bearer {
        made.insert(crate::buildings::LayerOf(bearer));
    }
}

/// The layer of `entity`, or of its nearest ancestor that has one, and whose it is.
fn layer_of(world: &World, entity: Entity) -> Option<(Entity, Layered)> {
    let mut at = entity;
    loop {
        if let Some(&layered) = world.get::<Layered>(at) {
            return Some((at, layered));
        }
        at = world.get::<ChildOf>(at)?.parent();
    }
}

/// A burst that lives: its texture's grid, its layer, its ramp, its particles, the entity it
/// follows, the creature whose model it is drawn over, whether it is drawn against the models of
/// its cell, the mesh its quads go into and the dice of what it streams.
#[derive(Component)]
struct Puff {
    burst: Burst,
    system: System,
    follows: Option<Entity>,
    over: Option<Entity>,
    drawn: bool,
    mesh: Handle<Mesh>,
    dice: opensacred_rules::spawning::Rng,
}

/// The seed of the streams' `rand()` (**estimate**: any).
const SEED: usize = 0x329;

/// A burst's particles and its dice of what it streams, which a load gives it ([`make`]).
pub struct Running {
    system: System,
    dice: opensacred_rules::spawning::Rng,
}

/// A burst as a save keeps it (#3773, the epic #3753), as the original's save keeps a particle
/// system with every particle (docs/re/saves.md, "What a load gives back of the doings"): its
/// burst, its place, the creature it follows and the one whose model it is drawn over by their
/// names, whether it is drawn against the models of its cell, its layer, none for the ground's,
/// and its particles and its dice, none for one not made yet; a load makes it again there, its
/// particles living on.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedPuff {
    burst: Burst,
    at: Vec3,
    #[serde(with = "crate::names::optional")]
    follows: Option<Entity>,
    #[serde(with = "crate::names::optional")]
    over: Option<Entity>,
    #[serde(default)]
    drawn: bool,
    #[serde(default)]
    layered: Option<Layered>,
    running: Option<(System, opensacred_rules::spawning::Rng)>,
}

impl bevy::ecs::entity::MapEntities for SavedPuff {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.follows = self.follows.map(|follows| mapper.get_mapped(follows));
        self.over = self.over.map(|over| mapper.get_mapped(over));
    }
}

/// The bursts in `world` as a save keeps them (#3773).
pub(crate) fn saved(world: &mut World) -> Vec<SavedPuff> {
    let mut puffs = world.query::<(&Puff, &Transform, Option<&Layered>)>();
    let mut saved: Vec<SavedPuff> = puffs
        .iter(world)
        .map(|(puff, at, layered)| SavedPuff {
            burst: puff.burst.clone(),
            at: at.translation,
            follows: puff.follows,
            over: puff.over,
            drawn: puff.drawn,
            layered: layered.copied(),
            running: Some((puff.system.clone(), puff.dice.clone())),
        })
        .collect();
    let mut unmade = world.query::<(&Unmade, &Transform, Option<&Layered>)>();
    saved.extend(unmade.iter(world).map(|(unmade, at, layered)| SavedPuff {
        burst: unmade.burst.clone(),
        at: at.translation,
        follows: unmade.follows,
        over: unmade.over,
        drawn: unmade.drawn,
        layered: layered.copied(),
        running: None,
    }));
    saved
}

/// Makes a loaded save's bursts again where they were (#3773), their particles living on, each on
/// its layer, one that follows a creature on that one's again; one whose creature the load finds
/// not stands where it was, drawn as any.
pub(crate) fn again(world: &mut World, puffs: Vec<SavedPuff>) {
    for saved in puffs {
        let follows = crate::names::found(saved.follows);
        let mut made = world.spawn((
            Unmade {
                burst: saved.burst,
                follows,
                over: crate::names::found(saved.over),
                drawn: saved.drawn,
            },
            Transform::from_translation(saved.at),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ));
        if let Some(layered) = saved.layered {
            made.insert(layered);
        }
        if let Some((system, dice)) = saved.running {
            made.insert(crate::fx::Resumes(Running { system, dice }));
        }
        let made = made.id();
        if let Some(follows) = follows {
            put_on_layer(world, made, On::Follows(follows));
        }
    }
}

/// The bursts' materials by their texture and blend, made as they are first asked; none where the
/// texture is missing.
#[derive(Resource, Default)]
struct Materials(HashMap<(&'static str, Blend, bool), Option<Handle<crate::fx::Effect>>>);

/// Gives each new burst its particles, its mesh and its material, in the camera that draws after
/// the night's pass, as the untinted effects (#1191), unless the light at it tints it.
fn make(
    mut commands: Commands,
    unmade: Query<(Entity, &Unmade, Option<&crate::fx::Resumes<Running>>)>,
    data: Option<Res<Data>>,
    assets: Res<AssetServer>,
    (mut made, mut materials, mut meshes): (
        ResMut<Materials>,
        ResMut<Assets<crate::fx::Effect>>,
        ResMut<Assets<Mesh>>,
    ),
) {
    for (entity, unmade, resumed) in &unmade {
        let burst = unmade.burst.clone();
        let material = made
            .0
            .entry((burst.texture, burst.blend, burst.tinted))
            .or_insert_with(|| {
                let image = data
                    .as_ref()
                    .and_then(|data| particle_texture(&data.0.assets, &assets, burst.texture));
                if image.is_none() {
                    warn!(
                        "puffs: no texture {}; its bursts are not drawn",
                        burst.texture
                    );
                }
                image.map(|image| {
                    let material = crate::fx::blend_material(image, burst.blend);
                    // A tinted burst, which the world's camera draws, among the objects (#3459).
                    materials.add(if burst.tinted {
                        crate::fx::among_objects(material)
                    } else {
                        material
                    })
                })
            })
            .clone();
        let mesh = meshes.add(empty());
        let tinted = burst.tinted;
        let count = burst
            .stream
            .map_or(0, |stream| stream.count)
            .max(burst.particles.len());
        let index = usize::try_from(entity.index_u32()).unwrap_or(0);
        // A loaded burst's particles live on (#3773).
        let (system, dice) = match resumed {
            Some(crate::fx::Resumes(running)) => (running.system.clone(), running.dice.clone()),
            None => {
                let mut system = System::new(count);
                system.particles.clone_from(&burst.particles);
                (system, crate::seed::dice(SEED ^ index))
            }
        };
        let mut puff = commands.entity(entity);
        if burst.light > 0.0 {
            puff.insert(crate::daynight::Light(burst.light));
        }
        puff.remove::<(Unmade, crate::fx::Resumes<Running>)>()
            .insert(Puff {
                burst,
                system,
                follows: unmade.follows,
                over: unmade.over,
                drawn: unmade.drawn,
                mesh: mesh.clone(),
                dice,
            });
        if let Some(material) = material {
            puff.with_children(|parts| {
                parts
                    .spawn((
                        Mesh3d(mesh),
                        MeshMaterial3d(material),
                        Transform::default(),
                        bevy::camera::visibility::NoFrustumCulling,
                        BoneMesh,
                    ))
                    .insert_if(
                        bevy::camera::visibility::RenderLayers::layer(iso::UNTINTED),
                        || !tinted,
                    );
            });
        }
    }
}

/// Ages each burst's particles a frame on by its layer, emits on those it streams while its time
/// lasts, keeps it at the entity it follows, and lays its quads out facing the camera; a burst
/// whose particles are all gone, its stream over, goes.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut puffs: Query<
        (
            Entity,
            &mut Puff,
            (&mut Transform, &mut GlobalTransform),
            Option<&Children>,
        ),
        LaidApart,
    >,
    places: Query<&GlobalTransform, (Without<Puff>, Without<BoneMesh>)>,
    (mut meshes, orders, mut laid): (ResMut<Assets<Mesh>>, crate::fx::Orders, BoneMeshes),
) {
    let dt = time.delta_secs().min(0.1);
    for (entity, mut puff, (mut transform, mut global), parts) in &mut puffs {
        let Puff {
            burst,
            system,
            follows,
            over,
            drawn,
            mesh,
            dice,
        } = &mut *puff;
        if let Some(at) = follows.and_then(|follows| places.get(follows).ok()) {
            crate::fx::lay(
                at.translation(),
                (&mut transform, &mut global),
                parts,
                &mut laid,
            );
        }
        let layers = std::slice::from_ref(&burst.layer);
        if burst.layer.pull == 0.0 {
            system.update_over(dt, layers, burst.ground);
        } else {
            system.update_toward(dt, layers, [0.0; 3]);
        }
        let streaming = burst.stream.filter(|stream| system.clock < stream.until);
        if let Some(stream) = streaming {
            system.emit(
                std::slice::from_ref(&stream.block),
                layers,
                stream.count,
                dice,
            );
        }
        if system.particles.is_empty() && streaming.is_none() {
            commands.entity(entity).despawn();
            continue;
        }
        let Some(mut mesh) = meshes.get_mut(mesh) else {
            continue;
        };
        let mut quads = lay(burst, system);
        // Over the creature it was made at, as the original draws the system after it (#2762),
        // while that creature's model stands in the order.
        if let Some(order) = (*over).and_then(|over| orders.over(over)) {
            quads.as_drawn(Some(order), transform.translation);
            quads.into_mesh(&mut mesh);
            continue;
        }
        // At the place of the creature it follows, each quad at its own depth from the root, as
        // the original draws the system after the creature (#3458); else against the models of
        // its cell where it is drawn so, or over a creature whose model stands in no order, or at
        // its place (#2188).
        let order = match *follows {
            Some(follows) => orders.borne_by(follows),
            None if *drawn || over.is_some() => orders.drawn_at(transform.translation),
            None => orders.at(transform.translation),
        };
        quads.in_order(order, transform.translation);
        quads.into_mesh(&mut mesh);
    }
}

/// A point of the world at `at` in the frame of a burst at `origin`: the models' units, the third
/// coordinate up.
pub fn local(at: Vec3, origin: Vec3) -> [f32; 3] {
    crate::bolt_looks::models(at - origin)
}

/// A burst's quads in its frame: each particle facing the camera in its ramp's colour, and its
/// copies back along its way where its draw takes its layer as the trail's ([`Burst::trail`]).
fn lay(burst: &Burst, system: &System) -> Quads {
    let side = burst.grid.max(1);
    let grid = f32::from(side);
    let mut quads = Quads::default();
    for particle in &system.particles {
        let frame = Vec2::new(
            f32::from(particle.frame % side),
            f32::from(particle.frame / side % side),
        );
        let colour = own(burst.ramp.at(particle.life), particle.colour);
        quads.push(
            crate::bolt_looks::world(particle.place),
            particle.size * iso::MODEL_SCALE,
            particle.angle,
            (frame / grid, 1.0 / grid),
            colour,
        );
        // Its copies back along its way, where its draw takes its layer as the trail's.
        if burst.trail {
            for (place, half) in spark_trail(particle, &burst.layer) {
                quads.push(
                    crate::bolt_looks::world(place),
                    half * iso::MODEL_SCALE,
                    particle.angle,
                    (frame / grid, 1.0 / grid),
                    colour,
                );
            }
        }
    }
    quads
}

/// A particle's colour of its ramp's `ramp`, times its own `colour` where its block rolled one
/// (each glow its own, as the arrows' trails, `opensacred_rules::particles::arrow_trail`); white
/// for the others, which keep their ramp's.
fn own([r, g, b, a]: [f32; 4], [cr, cg, cb]: [f32; 3]) -> [f32; 4] {
    [r * cr, g * cg, b * cb, a]
}

/// The bursts that make their particles once.
pub struct PuffsPlugin;

impl Plugin for PuffsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Materials>()
            .add_systems(
                Update,
                make.in_set(Playing)
                    .in_set(Unpaused)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                PostUpdate,
                run.after(TransformSystems::Propagate)
                    .before(VisibilitySystems::VisibilityPropagate)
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
    fn a_point_of_the_world_takes_the_bursts_frame() {
        let origin = Vec3::new(100.0, 5.0, 200.0);
        let at = origin + crate::bolt_looks::world([2.0, -1.0, 3.0]);
        let [x, y, z] = local(at, origin);
        assert!((x - 2.0).abs() < 1e-3 && (y + 1.0).abs() < 1e-3 && (z - 3.0).abs() < 1e-3);
    }

    #[test]
    fn the_eye_lasers_sparks_trail_copies_back_along_their_way() {
        let impact = opensacred_rules::particles::laser_impact(&mut crate::seed::dice(SEED));
        // A tenth of a second on.
        let mut system = System::new(impact.particles.len());
        system.particles.clone_from(&impact.particles);
        system.update(0.1, std::slice::from_ref(&impact.layer));
        let vertices = |burst: &Burst| {
            let mut mesh = empty();
            lay(burst, &system).into_mesh(&mut mesh);
            mesh.count_vertices()
        };
        let plain = Burst {
            trail: false,
            ..impact.clone()
        };
        // Four corners a spark, and four more for each of its copies.
        let sparks = system.particles.len();
        assert_eq!(vertices(&plain), 4 * sparks);
        let copies: usize = system
            .particles
            .iter()
            .map(|spark| spark_trail(spark, &impact.layer).len())
            .sum();
        assert!(copies > 0);
        assert_eq!(vertices(&impact), 4 * (sparks + copies));
    }

    #[test]
    fn a_burst_saved_lives_on_by_the_name_of_what_it_follows() {
        use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
        let mut app = App::new();
        app.add_plugins(NamesPlugin);
        let hero = app.world_mut().spawn(Named(Id::Hero)).id();
        let burst = opensacred_rules::particles::rise_ring();
        let mut system = System::new(4);
        system.particles.clone_from(&burst.particles);
        system.clock = 0.7;
        let at = Vec3::new(5.0, 0.0, 6.0);
        app.world_mut().spawn((
            Puff {
                burst: burst.clone(),
                system: system.clone(),
                follows: Some(hero),
                over: None,
                drawn: false,
                mesh: Handle::default(),
                dice: crate::seed::dice(SEED),
            },
            Transform::from_translation(at),
        ));
        let mut refs = Refs::default();
        let kept = mapped(
            saved(app.world_mut()),
            &mut Saving {
                world: app.world(),
                refs: &mut refs,
            },
        );
        let text = crate::saves::text_of(&(&refs, &kept)).unwrap();
        let (refs, kept): (Refs, Vec<SavedPuff>) = ron::from_str(&text).unwrap();
        let mut loaded = App::new();
        loaded.add_plugins(NamesPlugin);
        loaded.world_mut().spawn_batch((0..3).map(|_| ()));
        let hero = loaded.world_mut().spawn(Named(Id::Hero)).id();
        let kept = mapped(
            kept,
            &mut Loading {
                refs: &refs,
                names: loaded.world().resource::<Names>(),
                lost: 0,
            },
        );
        again(loaded.world_mut(), kept);
        let world = loaded.world_mut();
        let made: Vec<_> = world
            .query::<(&Unmade, &Transform, &crate::fx::Resumes<Running>)>()
            .iter(world)
            .map(|(unmade, place, resumed)| {
                (
                    unmade.burst.clone(),
                    unmade.follows,
                    place.translation,
                    resumed.0.system.clone(),
                )
            })
            .collect();
        assert_eq!(made, [(burst, Some(hero), at, system)]);
    }

    #[test]
    fn a_burst_lies_on_the_floor_it_is_made_on_and_hides_with_it() {
        // docs/re/effects.md, "Where in the frame", **On which level** and **What moves the
        // object** (`0x5FBA40`, `0x5FDE80`): a burst made at a creature or at a place on a
        // building's floor lies on that floor's layer, one borne by the creature on its bearer's.
        use crate::buildings::{Buildings, LayerOf};
        // The tests' house anchored at (4, 4), its layer `(0, 0, 1)` its floor 1.
        let heights = Heights::built_house();
        let floor = Layered::of(&heights, Some((4, 4)), 1);
        let place = crate::iso::ground(5.5, 5.5);
        let mut world = World::new();
        world.insert_resource(heights);
        let creature = world.spawn(floor).id();
        let neck = world.spawn(ChildOf(creature)).id();
        let burst = opensacred_rules::particles::rise_ring();
        let mut queue = bevy::ecs::world::CommandQueue::default();
        let mut commands = Commands::new(&mut queue, &world);
        let mut make = |on| spawn(&mut commands, burst.clone(), place, on);
        let borne = make(On::Follows(neck));
        let made_by = make(On::LayerOf(creature));
        let on_floor = make(On::Level(Some((0, 0, 1))));
        let on_ground = make(On::Level(None));
        let over = spawn_over(&mut commands, burst.clone(), place, creature);
        queue.apply(&mut world);
        for made in [borne, made_by, on_floor, over] {
            assert_eq!(world.get::<Layered>(made), Some(&floor), "{made}");
        }
        assert_eq!(world.get::<Layered>(on_ground), None);
        // The one at the creature's neck follows the creature's layer; the others stand.
        assert_eq!(world.get::<LayerOf>(borne), Some(&LayerOf(creature)));
        assert_eq!(world.get::<LayerOf>(over), None);
        // Hidden while the hero is outside, shown with the hero on that floor (`buildings::enter`).
        assert_eq!(floor.visibility(&Buildings::default()), Visibility::Hidden);
        assert_eq!(
            floor.visibility(&Buildings::inside((4, 4), 1)),
            Visibility::Inherited
        );
        // A save keeps the layer of each that stands.
        let kept: Vec<SavedPuff> = saved(&mut world)
            .into_iter()
            .filter(|kept| kept.follows.is_none())
            .collect();
        let mut loaded = World::new();
        again(&mut loaded, kept);
        let mut layers: Vec<Option<Layered>> = loaded
            .query_filtered::<Option<&Layered>, With<Unmade>>()
            .iter(&loaded)
            .map(Option::<&Layered>::copied)
            .collect();
        layers.sort_by_key(Option::is_some);
        assert_eq!(layers, [None, Some(floor), Some(floor), Some(floor)]);
    }
}
