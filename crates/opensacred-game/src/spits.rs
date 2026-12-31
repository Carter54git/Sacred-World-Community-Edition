//! The creatures' spit (880, #2099; docs/re/effects.md, "The creatures' spit"): the giant spider
//! (55) and the killer crab queen (348), coming on at their target from 371 away, may take the
//! melee's state 9 (`creature_casts`, `opensacred_rules::casts::SPIT`), play their clip and, at
//! its share, spit a gib part of the giant spider's set ahead of them along their facing, from the
//! spider's head (`Head_02`) or the queen's feet (`opensacred_rules::particles::Spit`): it flies
//! its arc tumbling, trailing green blobs (the queen's red), opaque at every life, laid over by
//! their texture's alpha and untinted by the night, strikes once a second every creature hostile
//! to its spitter it comes within its size and theirs of, the hero among them, with the spit's fixed damages and no hit chance
//! (`opensacred_rules::fight::Rules::spit_damages`), and lands, laying a mark of blood and
//! sounding; over a cell that may not be walked on it ends at once. In one case of three the giant
//! spider bears two to four young of half its level and one on its spot instead. The eiterblume
//! (186) and its spinneling (333) spit as the spider does, from their feet, by their own mark's
//! decision (#2226, `opensacred_rules::casts::flower`), and the crab queen, by an odd roll, first
//! drops its ten plant cages on its target, which hold it 3 s (`plant_cages`).

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::prelude::*;
use opensacred_rules::casts::{
    CRAB_CAGES, CRAB_CAGES_HOLD, CRAB_QUEEN, SPIT_LANDS, SPIT_MARK_HALF, SPIT_MARK_HOLDS,
    SPIT_MARKS, SPIT_SOUNDS, YOUNG_SPIDER, bears_young, crab_cages, spit_reach, spit_sound, young,
    young_level,
};
use opensacred_rules::particles::{
    SPIT_GRID, SPIT_SCALE, SPIT_SIZE, SPIT_TEXTURES, Spit, spit_part,
};

use crate::bolt_looks::{models, world};
use crate::crowd::InTheWay;
use crate::fight::{self, Health};
use crate::frame::{Playing, Unpaused};
use crate::fx::{Effect, Orders, Quads, empty, particle_material, particle_texture};
use crate::game::{AppState, Data};
use crate::hero::Body;
use crate::npcs::{Dies, Retexture};
use crate::spawning::Rng;
use crate::terrain::{Heights, Level};
use crate::{ai, iso, models as model_looks, paths};

/// The bone the spit leaves from (the FX event `0x66`'s bone 41 of the table at `0x8E7200`): the
/// giant spider's head; a spitter without it spits from its feet.
const HEAD: &str = "Head_02";

/// A creature that spits at the clip's share of its cast (`creature_casts`).
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Spat {
    pub spitter: Entity,
    pub target: Entity,
}

/// The spits' dice (`rand()`; **estimate**: any seed).
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x880))
    }
}

/// The blobs' materials, the spiders' and the crab queen's, laid over by their alpha; made at the
/// first spit, none where a texture is missing.
#[derive(Resource, Default)]
struct Looks {
    made: bool,
    blobs: [Option<Handle<Effect>>; 2],
}

/// A spit in flight: its system in the frame of its start, its spitter, its damages, the level it
/// flies on, its model and the mesh of its blobs; ends as its sector leaves the 3 × 3 about the
/// hero, as the original's 880 does (`0x4954C0`, `0x5A6210`; [`crate::sectors::EndsIdle`]).
#[derive(Component)]
#[require(crate::sectors::EndsIdle)]
struct Flight {
    spit: Spit,
    spitter: Entity,
    damages: [f32; 4],
    level: Level,
    model: Option<Entity>,
    mesh: Handle<Mesh>,
    /// The part whose model it shows (`drops::Tables::look`).
    part: u32,
}

/// A spit in flight as a save keeps it (#3769): its flight but its blobs, which a load starts
/// anew, its spitter by its name, its damages, its level, the part it shows, and its frame's
/// place; a load makes it again there, flying on.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedSpit {
    spit: Spit,
    #[serde(with = "crate::names::required")]
    spitter: Entity,
    damages: [f32; 4],
    level: Level,
    part: u32,
    at: Vec3,
}

impl bevy::ecs::entity::MapEntities for SavedSpit {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.spitter = mapper.get_mapped(self.spitter);
    }
}

/// The spits in flight in `world` as a save keeps them (#3769).
pub(crate) fn saved(world: &mut World) -> Vec<SavedSpit> {
    let mut flights = world.query::<(&Flight, &Transform)>();
    flights
        .iter(world)
        .map(|(flight, at)| SavedSpit {
            spit: flight.spit.clone(),
            spitter: flight.spitter,
            damages: flight.damages,
            level: flight.level,
            part: flight.part,
            at: at.translation,
        })
        .collect()
}

/// Sends a loaded save's spits on their flights again (#3769), each with its model and its
/// blobs.
pub(crate) fn again(world: &mut World, spits: Vec<SavedSpit>) {
    if let Err(e) = world.run_system_cached_with(spit_again, spits) {
        warn!("spits: the saved spits are not made: {e}");
    }
}

/// Makes the saved spits `spits` again ([`again`]).
fn spit_again(
    In(spits): In<Vec<SavedSpit>>,
    mut commands: Commands,
    (data, assets, tables): (
        Option<Res<Data>>,
        Res<AssetServer>,
        Option<Res<crate::drops::Tables>>,
    ),
    (mut looks, mut materials, mut meshes): (
        ResMut<Looks>,
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
    ),
) {
    looks.make(data.as_deref(), &assets, &mut materials);
    for saved in spits {
        let start = saved.at;
        let model = tables
            .as_deref()
            .and_then(|tables| tables.look(saved.part))
            .map(|(model, texture, _)| {
                let mut model = commands.spawn((
                    model_looks::scene(&assets, model),
                    Transform::from_translation(start).with_scale(Vec3::ZERO),
                    model_looks::Ordered::default(),
                    DespawnOnExit(AppState::InGame),
                ));
                if let Some(texture) = texture {
                    model.insert(Retexture::load(&assets, texture));
                }
                model.id()
            });
        let mesh = meshes.add(empty());
        let mut flying = commands.spawn((
            Transform::from_translation(start),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ));
        if let Some(material) = looks.blobs[usize::from(saved.spit.crab)].clone() {
            flying.with_child((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material),
                Transform::IDENTITY,
                NoFrustumCulling,
                RenderLayers::layer(crate::iso::UNTINTED),
            ));
        }
        flying.insert(Flight {
            spit: saved.spit,
            spitter: saved.spitter,
            damages: saved.damages,
            level: saved.level,
            model,
            mesh,
            part: saved.part,
        });
    }
}

impl Looks {
    /// Makes the blobs' materials at the first spit, once the game's data is there.
    fn make(&mut self, data: Option<&Data>, assets: &AssetServer, materials: &mut Assets<Effect>) {
        if self.made {
            return;
        }
        let Some(data) = data else {
            return;
        };
        self.made = true;
        self.blobs = SPIT_TEXTURES.map(|name| {
            let image = particle_texture(&data.0.assets, assets, name);
            if image.is_none() {
                warn!("spits: no texture {name}; its blobs are not drawn");
            }
            image.map(|image| materials.add(particle_material(image, AlphaMode::Blend)))
        });
    }
}

/// The way on the ground from the spit's start to its end, `reach` ahead along `facing` in the
/// effects' frame (`0x4E5A2A` to `0x4E5B60`, #4229): the facing turned into the frame's axes, a
/// unit there, and that many of the frame's units along it brought to the ground ([`iso::flight`]),
/// so that it reaches farther across the screen than up or down it.
fn spit_way(facing: Vec3, reach: f32) -> Vec3 {
    let (across, down) = iso::fx_axes();
    let way = Vec2::new(facing.dot(across), facing.dot(down)).normalize_or(Vec2::X);
    iso::flight((way * reach).into())
}

/// Spits for each creature whose clip reaches its share (`0x4E4CF0`'s sub-state 5, `0x4E5A2A`):
/// the giant spider bears its young where the first roll asks it, else the spit flies from the
/// spitter's head toward a point ahead of it along its facing, 300 to 400 of the effects' frame
/// away ([`spit_way`]), level with it.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn spit(
    mut commands: Commands,
    mut spat: MessageReader<Spat>,
    spitters: Query<
        (
            &Transform,
            &ai::Mind,
            &InTheWay,
            Option<&crate::npcs::Arms>,
            Option<&fight::Combat>,
        ),
        Without<Dies>,
    >,
    (children, bones, worn, targets): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
        Query<(), (With<fight::Health>, Without<Dies>)>,
    ),
    (data, assets, tables, rules): (
        Option<Res<Data>>,
        Res<AssetServer>,
        Option<Res<crate::drops::Tables>>,
        Res<fight::Rules>,
    ),
    (mut dice, mut looks, mut materials, mut meshes, mut sounds): (
        ResMut<Dice>,
        ResMut<Looks>,
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
        MessageWriter<crate::sfx::Play>,
    ),
) {
    for &Spat { spitter, target } in spat.read() {
        let Ok((at, mind, way, arms, combat)) = spitters.get(spitter) else {
            continue;
        };
        let dice = &mut dice.0;
        // The first roll, for every spitter (`0x4E5A2A`).
        if bears_young(mind.creature, dice.below(3)) {
            let count = young(|| dice.below(3));
            let level = young_level(mind.level);
            info!("spits: {spitter} bears {count} young of level {level}");
            let (place, layer) = (at.translation, way.level);
            commands.queue(move |world: &mut World| bear(world, (place, layer), count, level));
            continue;
        }
        let crab = mind.creature == CRAB_QUEEN;
        // The crab queen's cages on its target, by an odd roll, before its spit (`0x4E58EF`).
        if crab && crab_cages(mind.creature, dice.below(0x8000)) && targets.contains(target) {
            info!("spits: {spitter} drops its cages on {target}");
            hold(&mut commands, target);
        }
        looks.make(data.as_deref(), &assets, &mut materials);
        // Its part, rolled as it is made (`0x77B040`), then its reach (`0x4E5B3B`).
        let part = spit_part(dice);
        let reach = spit_reach(dice.unit());
        let place = at.translation;
        let end = place + spit_way(at.rotation * Vec3::X, reach);
        let start =
            crate::making::bone(spitter, &[HEAD], &children, (&bones, &worn)).unwrap_or(place);
        let flight = Spit::new(crab, ([0.0; 3], models(end - start)), dice);
        let skill_2 = arms.map_or(0, |arms| arms.skill_level(mind.level, 2));
        let dexterity = combat.map_or(0.0, |combat| combat.attributes[2]);
        let damages = rules
            .0
            .spit_damages(mind.creature, mind.level, (dexterity, skill_2));
        let model =
            tables
                .as_deref()
                .and_then(|tables| tables.look(part))
                .map(|(model, texture, _)| {
                    let mut model = commands.spawn((
                        model_looks::scene(&assets, model),
                        Transform::from_translation(start).with_scale(Vec3::ZERO),
                        model_looks::Ordered::default(),
                        DespawnOnExit(AppState::InGame),
                    ));
                    if let Some(texture) = texture {
                        model.insert(Retexture::load(&assets, texture));
                    }
                    model.id()
                });
        let mesh = meshes.add(empty());
        let mut flying = commands.spawn((
            Transform::from_translation(start),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ));
        if let Some(material) = looks.blobs[usize::from(crab)].clone() {
            flying.with_child((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material),
                Transform::IDENTITY,
                NoFrustumCulling,
                RenderLayers::layer(crate::iso::UNTINTED),
            ));
        }
        flying.insert(Flight {
            spit: flight,
            spitter,
            damages,
            level: way.level,
            model,
            mesh,
            part,
        });
        let flying = flying.id();
        info!("spits: {spitter} spits {part} toward {end} with {damages:?}");
        // Its sound as it starts (`0x77B700`), in four cases of five.
        if let Some(sound) = spit_sound(SPIT_SOUNDS, dice.below(5)) {
            sounds.write(crate::sfx::Play {
                sound: crate::sfx::Of::Id(sound),
                at: Some(flying),
                rate: (0.4, crate::sfx::Roll::Share(0.2)),
            });
        }
    }
}

/// Holds `target` by the crab queen's cages: its ten cages about it, the first and the sixth
/// sounding, which give it the plant cage's effect 15 for 3 s as they have grown (`0x5B5CC8`,
/// `plant_cages`, #3166).
fn hold(commands: &mut Commands, target: Entity) {
    crate::plant_cages::cage(commands, target, CRAB_CAGES, (false, CRAB_CAGES_HOLD));
}

/// Makes `count` young spiders of `level` on the spot `place` of the layer `layer`, hostile
/// (`sdk_CREATE(75, …)`, `+0x1F4 |= 1`, `sdk_WAKE`): the original's offset of 0 to 2 world units
/// puts them all on the spider's own spot.
fn bear(world: &mut World, (place, layer): (Vec3, Level), count: u32, level: u32) {
    let floor = world
        .get_resource::<Heights>()
        .and_then(|heights| heights.floor(layer))
        .map_or(0, |(_, floor)| i32::from(floor));
    let (x, y) = paths::cell_of(place.x, place.z);
    let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
        return;
    };
    let request = crate::npcs::Spawn {
        creature: YOUNG_SPIDER,
        cells: vec![(x, y); usize::try_from(count).unwrap_or(0)],
        floor,
        level: Some(level),
        rank: fight::Rank::Common,
        hostile: Some(true),
        immortal: false,
        roams: false,
        heading: None,
        items: Vec::new(),
    };
    match world.run_system_cached_with(crate::npcs::spawn_creatures, request) {
        Ok(Ok(made)) => {
            debug!("spits: young spiders {made:?}");
            // Each woken, its sight running where it sees the hero (`0x4E58E4`, `0x59F5AC`–
            // `0x59F5CF`, #3149).
            for young in made {
                if let Ok(mut young) = world.get_entity_mut(young) {
                    if let Some(mut mind) = young.get_mut::<ai::Mind>() {
                        mind.wake();
                    }
                    young.insert(crate::ai::Woken);
                }
            }
        }
        Ok(Err(e)) => warn!("spits: no young spider is made: {e}"),
        Err(e) => warn!("spits: no young spider is made: {e}"),
    }
}

/// The square of a blob's frame of the 2 × 2 grid: its corner and its side.
fn frame(frame: u8) -> (Vec2, f32) {
    let side = f32::from(SPIT_GRID);
    let corner = Vec2::new(f32::from(frame % SPIT_GRID), f32::from(frame / SPIT_GRID)) / side;
    (corner, 1.0 / side)
}

/// Flies each spit a frame on (`0x77B180`, `0x5A6680`'s flags 8 and `0x40000`): over a cell that
/// may not be walked on it ends at once; it strikes the creatures hostile to its spitter that it
/// comes within its size and theirs of on its level, the hero among them, once a second; landed,
/// it lays its mark and sounds; its model tumbles at twice its size and its blobs shrink away; it
/// goes with its last blob.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn fly(
    mut commands: Commands,
    time: Res<Time>,
    mut flights: Query<(Entity, &mut Flight, &Transform)>,
    mut models: Query<&mut Transform, Without<Flight>>,
    minds: Query<&ai::Mind, Without<Dies>>,
    hero: Query<(Entity, &GlobalTransform, &Body, &Health), (Without<Flight>, Without<Dies>)>,
    creatures: Query<
        (
            Entity,
            &GlobalTransform,
            &InTheWay,
            &Health,
            Option<&crate::arrows::Size>,
        ),
        (Without<Body>, Without<Flight>, Without<Dies>),
    >,
    (heights, orders): (Res<Heights>, Orders),
    (mut meshes, mut dice, mut hits, mut sounds): (
        ResMut<Assets<Mesh>>,
        ResMut<Dice>,
        MessageWriter<fight::Hit>,
        MessageWriter<crate::sfx::PlayAt>,
    ),
) {
    let dt = time.delta_secs().min(0.1);
    let s = iso::MODEL_SCALE;
    let hero = hero.iter().next();
    for (entity, mut flight, place) in &mut flights {
        let origin = place.translation;
        let Flight {
            spit,
            spitter,
            damages,
            level,
            model,
            mesh,
            ..
        } = &mut *flight;
        let lands = spit.update(dt, &mut dice.0);
        let head = origin + world(spit.place());
        let cell = paths::cell_of(head.x, head.z);
        let open = heights.walkable_on(cell, *level) || heights.flown_over(cell, *level);
        if spit.flies() && !open {
            debug!("spits: {entity} ends over {cell:?}");
            if let Some(model) = model.take() {
                commands.entity(model).try_despawn();
            }
            commands.entity(entity).despawn();
            continue;
        }
        if lands {
            // Its mark of blood on the ground (`0x5B33AB`) and its sound (`0x77B180`), whatever
            // became of its spitter (docs/decisions/drawing.md, "A spit's mark laid whatever
            // became of its spitter").
            let ground = heights.standing(head.x, head.z, *level).unwrap_or(head.y);
            let at = head.with_y(ground);
            let marks = &SPIT_MARKS[usize::from(spit.crab)];
            let texture = marks[usize::try_from(dice.0.below(6)).unwrap_or(0) % marks.len()];
            crate::marks::lay(
                &mut commands,
                (at, *level),
                (texture, SPIT_MARK_HOLDS, SPIT_MARK_HALF),
            );
            if let Some(sound) = spit_sound(SPIT_LANDS, dice.0.below(5)) {
                sounds.write(crate::sfx::PlayAt {
                    sound: crate::sfx::Of::Id(sound),
                    point: at,
                    rate: (0.4, crate::sfx::Roll::Share(0.2)),
                    factor: 1.0,
                });
            }
            if let Some(model) = model.take() {
                commands.entity(model).try_despawn();
            }
        }
        if spit.done() {
            commands.entity(entity).despawn();
            continue;
        }
        // The creatures it touches, hostile to its spitter and alive (`0x5AB490`, `0x548F30`).
        if spit.flies()
            && let Ok(spitter_mind) = minds.get(*spitter)
        {
            let within = |at: Vec3, size: f32| (at - head).xz().length() < SPIT_SIZE + size;
            let mut touched: Vec<Entity> = Vec::new();
            if let Some((hero, at, body, health)) = hero
                && body.level() == *level
                && health.current > 0
                && spitter_mind.hostile()
                && within(at.translation(), crate::arrows::size(0))
            {
                touched.push(hero);
            }
            touched.extend(
                creatures
                    .iter()
                    .filter(|&(other, at, way, health, size)| {
                        other != *spitter
                            && way.creature
                            && way.level == *level
                            && health.current > 0
                            && minds
                                .get(other)
                                .is_ok_and(|other| spitter_mind.hostile_to(other))
                            && within(
                                at.translation(),
                                size.map_or(crate::arrows::size(0), |size| size.0),
                            )
                    })
                    .map(|(other, ..)| other),
            );
            if !touched.is_empty() && spit.strikes() {
                for target in touched {
                    debug!("spits: {entity} of {spitter} strikes {target}");
                    hits.write(hit(*spitter, target, *damages));
                }
            }
        }
        if let Some(model) = *model
            && let Ok(mut transform) = models.get_mut(model)
        {
            let [a, b] = spit.turns;
            *transform = Transform::from_translation(head)
                .with_rotation(Quat::from_rotation_z(b) * Quat::from_rotation_x(a))
                .with_scale(Vec3::splat(SPIT_SCALE * s));
        }
        let mut quads = Quads::default();
        // Opaque at every life, the blocks' alpha byte `0xFF` taking the life ORed into it
        // unchanged, and untinted, the flag `0x20` reading no tint (docs/re/effects.md, "The
        // classes' alphas", #4278).
        for blob in &spit.system.particles {
            let [r, g, b] = blob.colour;
            quads.push(
                world(blob.place),
                blob.size * s,
                blob.angle,
                frame(blob.frame),
                [r, g, b, 1.0],
            );
        }
        if let Some(mut mesh) = meshes.get_mut(&*mesh) {
            quads.in_order(orders.at(head), origin);
            quads.into_mesh(&mut mesh);
        }
    }
}

/// Despawns a flight's detached tumbling model when the flight entity goes (including when
/// `sectors::end_idle` ends it outside the active 3 × 3).
fn drop_model(removed: On<Remove<Flight>>, flights: Query<&Flight>, mut commands: Commands) {
    if let Ok(flight) = flights.get(removed.entity)
        && let Some(model) = flight.model
    {
        commands.entity(model).try_despawn();
    }
}

/// The creatures' spit and the giant spider's young.
pub struct SpitsPlugin;

impl Plugin for SpitsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Spat>()
            .init_resource::<Dice>()
            .init_resource::<Looks>()
            .add_observer(drop_model)
            .add_systems(
                Update,
                (spit, fly)
                    .chain()
                    .in_set(Playing)
                    .in_set(Unpaused)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

/// A spit's strike of `target`, the event 5 from its object with `spitter` the attacker
/// (`0x5AE93E`): `damages` its fixed damages, an effect's object's strike, which plays no sound at
/// its target and calls no line of it ([`fight::Hit::object`]).
fn hit(spitter: Entity, target: Entity, damages: [f32; 4]) -> fight::Hit {
    fight::Hit {
        attacker: spitter,
        target,
        share: 1.0,
        ranged: true,
        art: None,
        fixed: Some(damages),
        kind: fight::Kind::Plain,
        word: fight::Word::None,
        ward: false,
        object: true,
        weapon: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spits_strike_is_its_objects_with_its_spitter_the_attacker() {
        let (spitter, target) = (
            Entity::from_raw_u32(1).unwrap(),
            Entity::from_raw_u32(2).unwrap(),
        );
        let damages = [3.0, 0.0, 0.0, 7.0];
        let struck = hit(spitter, target, damages);
        assert!(struck.object);
        assert_eq!(
            (struck.attacker, struck.target, struck.fixed),
            (spitter, target, Some(damages))
        );
    }

    #[test]
    fn the_spit_reaches_in_the_effects_frame() {
        let (right, down) = iso::fx_axes();
        // 300 of the frame: 454.8 world units across the screen, 406.8 up or down it, on the
        // ground, along its facing.
        let across = spit_way(right, 300.0);
        assert!((across.length() - 300.0 * iso::MODEL_SCALE).abs() < 0.1);
        assert!(across.normalize().dot(right) > 0.9999);
        let up = spit_way(-down, 300.0);
        assert!((up.length() - 406.8).abs() < 0.1, "{}", up.length());
        assert!(up.normalize().dot(-down) > 0.9999);
        assert!(across.y.abs() < 1e-4 && up.y.abs() < 1e-4);
        // Along a world axis, half a frame's way between the two: the frame's facing a unit,
        // not the world's.
        let along = spit_way(Vec3::X, 300.0);
        assert!(
            (431.0..432.0).contains(&along.length()),
            "{}",
            along.length()
        );
    }

    #[test]
    fn spit_flight_ends_outside_the_active_3_by_3_and_despawns_its_model() {
        use bevy::ecs::system::RunSystemOnce;
        let size = iso::CELL * opensacred_data::world::SIDE as f32;
        let at = |x: f32, y: f32| Vec3::new((x + 0.5) * size, 0.0, (y + 0.5) * size);
        let mut world = World::new();
        world.add_observer(drop_model);
        let spitter = world.spawn_empty().id();
        world.spawn((
            Transform::from_translation(at(50.0, 50.0)),
            Body::standing(),
        ));
        let model = world.spawn(Transform::default()).id();
        let far = world
            .spawn((
                Transform::from_translation(at(52.0, 50.0)),
                Flight {
                    spit: Spit::new(false, ([0.0; 3], [100.0, 0.0, 0.0]), &mut Rng::of(1, 2, 3)),
                    spitter,
                    damages: [3.0, 0.0, 0.0, 7.0],
                    level: None,
                    model: Some(model),
                    mesh: Handle::default(),
                    part: 0,
                },
            ))
            .id();
        let near = world
            .spawn((
                Transform::from_translation(at(50.0, 50.0)),
                Flight {
                    spit: Spit::new(false, ([0.0; 3], [100.0, 0.0, 0.0]), &mut Rng::of(1, 2, 3)),
                    spitter,
                    damages: [3.0, 0.0, 0.0, 7.0],
                    level: None,
                    model: None,
                    mesh: Handle::default(),
                    part: 0,
                },
            ))
            .id();
        world
            .run_system_once(crate::sectors::end_idle)
            .expect("end_idle runs");
        assert!(world.get_entity(far).is_err());
        assert!(world.get_entity(model).is_err());
        assert!(world.get_entity(near).is_ok());
    }
}
