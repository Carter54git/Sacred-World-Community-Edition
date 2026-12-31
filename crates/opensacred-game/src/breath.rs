//! The Daemon's breath of fire 1102 (#760; docs/re/arts.md, "The Daemon's"): it leaves her toward
//! her point at `150·(1 − t/10)` units a second, bouncing over its start's ground, turning back
//! from a cell that it may not pass (`Heights::passes`), and burns each hostile creature it meets
//! once (`opensacred_rules::arts::Burn`, kept on her, `burns`); as far as the point in three
//! dimensions, its hop's height counted, at most 650, it
//! stops, lays a pair of fires every 0.15 s across its line in the effects' frame, and goes
//! (`opensacred_rules::breath`, `opensacred_rules::flight`); each fire burns for 10 s each creature it meets once. At each bounce
//! of its hop while it flies, one every 1.05 s, it leaves a small fire of the variant 1 on the
//! ground, whose strikes are her (`fx::SmallFire`,
//! `opensacred_rules::particles::breath_small_fire`), and a burst of sparks
//! (`opensacred_rules::particles::bounce_sparks`, `puffs`; #3301).
//! It looks as its systems (#1092; docs/re/effects.md, "The breath of fire"): flames and smoke
//! along its way and a wall of fires where it stops, untinted by the night (`iso::UNTINTED`).

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::prelude::*;
use opensacred_rules::arts::Burn;
use opensacred_rules::breath::{self, WALL_BURNS, wall_spreads};
use opensacred_rules::flight;
use opensacred_rules::particles::{self, System, walloffire, walloffire_line};
use opensacred_rules::spawning::Rng;

use crate::ai::Mind;
use crate::bolt_looks::{models, world};
use crate::burns::Burns;
use crate::crowd::InTheWay;
use crate::fight::Health;
use crate::frame::{Playing, Step};
use crate::fx::{Effect, Orders, Quads, drawn_quads, empty, mixes, particle_texture};
use crate::game::{AppState, Data};
use crate::hero::Body;
use crate::npcs::Dies;
use crate::terrain::{Heights, Level};
use crate::{arrows, daynight, iso, paths};

/// What the breath's hop adds to its maker's height to rise over the ground under its start
/// (`+0xAC`, `0x89078C`): 80 of the effects' frame's height, the models' units (`iso::flight_3d`,
/// #4229; **estimate** that its height is the models').
const RISE: f32 = 80.0 * iso::MODEL_SCALE;

/// What a breath and its fires burn with: its maker, its fire a blow and its seconds.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
// Named apart from the particles' fire (`opensacred_rules::particles::Fire`), which the saves'
// layouts trace by name (#4097); RON writes no names.
#[serde(rename = "BreathFire")]
pub struct Fire {
    #[serde(with = "crate::names::required")]
    pub by: Entity,
    pub damage: f32,
    pub seconds: f32,
}

/// A breath on its way: its fire, where it left, its direction, its step's share along the
/// ground, how far it flies, its time, its level, the creatures it has burned, how many times it
/// has bounced, and once stopped how many pairs of fires it has laid; ends as its sector leaves
/// the 3 × 3 about the hero, as the original's 1006 does (`0x4954C0`, `0x5A6210`;
/// [`crate::sectors::EndsIdle`]).
#[derive(Component, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[require(crate::sectors::EndsIdle)]
#[serde(rename = "DaemonBreath")]
pub struct Breath {
    fire: Fire,
    from: Vec2,
    direction: Vec2,
    /// The ground's share of its direction in three dimensions of the frame, which its step takes
    /// (`opensacred_rules::breath::aimed`); 1 where a save has none.
    #[serde(default = "full_share")]
    share: f32,
    distance: f32,
    time: f32,
    level: Level,
    #[serde(with = "crate::names::many")]
    touched: Vec<Entity>,
    #[serde(with = "crate::saves::fixed::index")]
    bounces: usize,
    #[serde(with = "crate::saves::fixed::opt_index")]
    laid: Option<usize>,
}

impl bevy::ecs::entity::MapEntities for Breath {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.fire.by = mapper.get_mapped(self.fire.by);
        for touched in &mut self.touched {
            *touched = mapper.get_mapped(*touched);
        }
    }
}

/// The Daemon's breaths and their walls' fires as a save keeps them (#3772): each breath on its
/// way with where it is, and each fire of a wall, with their makers and the creatures they
/// burned by their names; a load makes them again there, their looks anew.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedBreaths {
    breaths: Vec<(Breath, Vec3)>,
    walls: Vec<SavedWallFire>,
}

/// A fire of a breath's wall as a save keeps it ([`SavedBreaths`]).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct SavedWallFire {
    fire: Fire,
    at: Vec2,
    ground: f32,
    level: Level,
    left: f32,
    #[serde(with = "crate::names::many")]
    touched: Vec<Entity>,
}

impl bevy::ecs::entity::MapEntities for SavedBreaths {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        for (breath, _) in &mut self.breaths {
            breath.map_entities(mapper);
        }
        for wall in &mut self.walls {
            wall.fire.by = mapper.get_mapped(wall.fire.by);
            for touched in &mut wall.touched {
                *touched = mapper.get_mapped(*touched);
            }
        }
    }
}

/// The breaths and their walls' fires in `world` as a save keeps them (#3772).
pub(crate) fn saved(world: &mut World) -> SavedBreaths {
    let mut breaths = world.query::<(&Breath, &Transform)>();
    let breaths = breaths
        .iter(world)
        .map(|(breath, at)| (breath.clone(), at.translation))
        .collect();
    let mut walls = world.query::<&WallFire>();
    let walls = walls
        .iter(world)
        .map(|wall| SavedWallFire {
            fire: wall.fire,
            at: wall.at,
            ground: wall.ground,
            level: wall.level,
            left: wall.left,
            touched: wall.touched.clone(),
        })
        .collect();
    SavedBreaths { breaths, walls }
}

/// A loaded breath's place, which its look takes in place of its start's ([`show`]).
#[derive(Component)]
struct Resumed(Vec3);

/// Makes a loaded save's breaths and walls' fires again (#3772), each going on as it went, its
/// look anew; one whose maker the load finds not is left out.
pub(crate) fn again(world: &mut World, saved: SavedBreaths) {
    for (breath, at) in saved.breaths {
        if crate::names::found(Some(breath.fire.by)).is_none() {
            continue;
        }
        world.spawn((breath, Resumed(at)));
    }
    let walls: Vec<SavedWallFire> = saved
        .walls
        .into_iter()
        .filter(|wall| crate::names::found(Some(wall.fire.by)).is_some())
        .collect();
    if walls.is_empty() {
        return;
    }
    if let Err(e) = world.run_system_cached_with(walls_again, walls) {
        warn!("breath: the saved walls' fires are not made: {e}");
    }
}

/// Makes the saved walls' fires `walls` again ([`again`]).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources as arguments"
)]
fn walls_again(
    In(walls): In<Vec<SavedWallFire>>,
    mut commands: Commands,
    mut looks: ResMut<Looks>,
    (data, assets, mut materials, mut meshes): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
    ),
) {
    if looks.materials.is_none() {
        looks.materials = Some(make_looks(data.as_deref(), &assets, &mut materials));
    }
    for wall in walls {
        let fire = wall_fire(
            &mut commands,
            &looks,
            &mut meshes,
            (wall.fire, wall.at, wall.ground, wall.level),
        );
        commands
            .entity(fire)
            .entry::<WallFire>()
            .and_modify(move |mut made| {
                made.left = wall.left;
                made.touched = wall.touched;
            });
    }
}

/// Makes a fire of a breath's wall of `fire` at `at` on its ground `ground` of `level`: its light
/// at its place at the height 0 (`0x41B200`), its flames on the ground.
fn wall_fire(
    commands: &mut Commands,
    looks: &Looks,
    meshes: &mut Assets<Mesh>,
    (fire, at, ground, level): (Fire, Vec2, f32, Level),
) -> Entity {
    let mesh = meshes.add(empty());
    let entity = commands
        .spawn((
            Transform::from_xyz(at.x, 0.0, at.y),
            Visibility::default(),
            daynight::Light(looks.wall.light),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    let material = looks.materials.as_ref().and_then(|made| made[3].clone());
    if let Some(material) = material {
        let flames = commands
            .spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material),
                Transform::from_xyz(0.0, ground, 0.0),
                NoFrustumCulling,
                RenderLayers::layer(iso::UNTINTED),
            ))
            .id();
        commands.entity(entity).add_child(flames);
    }
    let index = usize::try_from(entity.index_u32()).unwrap_or(0);
    commands.entity(entity).insert(WallFire {
        fire,
        at,
        ground,
        level,
        left: WALL_BURNS,
        touched: Vec::new(),
        flames: System::new(looks.wall.count),
        dice: crate::seed::dice(SEED ^ 0x3EF ^ index),
        mesh,
    });
    entity
}

impl Breath {
    /// A breath of `fire` from `from` toward `to`, each at the height of its ground, on `level`.
    pub fn new(fire: Fire, from: Vec3, to: Vec3, level: Level) -> Self {
        let (direction, share, distance) = breath::aimed(iso::fx_frame(), iso::point(to - from));
        Self {
            fire,
            from: from.xz(),
            direction: iso::from_spot(direction),
            share,
            distance,
            time: 0.0,
            level,
            touched: Vec::new(),
            bounces: 0,
            laid: None,
        }
    }
}

/// A fire of a breath's wall: its fire, its place and its ground's height, its level, how long it
/// burns on, the creatures it has burned, and its look: its flames, their dice and their mesh;
/// ends as its sector leaves the 3 × 3 about the hero, as the original's 1007 does (`0x4954C0`,
/// `0x5A6210`; [`crate::sectors::EndsIdle`]).
#[derive(Component)]
#[require(crate::sectors::EndsIdle)]
struct WallFire {
    fire: Fire,
    at: Vec2,
    ground: f32,
    level: Level,
    left: f32,
    touched: Vec<Entity>,
    flames: System,
    dice: Rng,
    mesh: Handle<Mesh>,
}

/// The seed of the looks' `rand()` (**estimate**: any).
const SEED: usize = 0x3EE;

/// A breath's look, which outlives its breath while its flames burn: its breath while it lives,
/// its flames and smoke, their dice, its place, its lamp, its parts'
/// meshes, the flames', the smoke's and the glow's, and the renderer's wind its layers took last,
/// at each frame while it flew (`0x7AE290`'s state 0), kept once it stops.
#[derive(Component)]
struct Look {
    breath: Option<Entity>,
    system: System,
    dice: Rng,
    place: Vec3,
    lamp: Entity,
    parts: [Handle<Mesh>; 3],
    wind: [f32; 3],
}

/// The looks' systems, and their materials, made as the first breath leaves: the breath's flames
/// added, its smoke laid over, its glow and the wall's flames added whole; none where a texture is
/// missing.
#[derive(Resource)]
struct Looks {
    breath: particles::Fire,
    wall: particles::Fire,
    materials: Option<[Option<Handle<Effect>>; 4]>,
}

impl Default for Looks {
    fn default() -> Self {
        Self {
            breath: walloffire(),
            wall: walloffire_line(),
            materials: None,
        }
    }
}

/// Makes the looks' materials: the breath's flames and smoke as one mesh in the order of their
/// particles' births (`fx::mixed_material`, `0x761B00`), none apart for its smoke, its glow and
/// the wall's flames added whole.
fn make_looks(
    data: Option<&Data>,
    assets: &AssetServer,
    materials: &mut Assets<Effect>,
) -> [Option<Handle<Effect>>; 4] {
    let breath = walloffire();
    let wall = walloffire_line();
    // Each part's texture and its blend, none for the breath's flames and smoke mixed.
    [
        Some((breath.texture, None)),
        None,
        Some((
            particles::WALLOFFIRE_GLOW_TEXTURE,
            Some(particles::Blend::Whole),
        )),
        wall.blends
            .first()
            .map(|&blend| (wall.texture, Some(blend))),
    ]
    .map(|part| {
        let (texture, blend) = part?;
        let image = data.and_then(|data| particle_texture(&data.0.assets, assets, texture));
        if image.is_none() {
            warn!("breath: no texture {texture}; its part is not drawn");
        }
        image.map(|image| {
            materials.add(match blend {
                Some(blend) => crate::fx::blend_material(image, blend),
                None => crate::fx::mixed_material(image),
            })
        })
    })
}

/// A part of a look: its mesh under `parent` in `material`, untinted by the night.
fn part(commands: &mut Commands, parent: Entity, mesh: Handle<Mesh>, material: Handle<Effect>) {
    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::IDENTITY,
        NoFrustumCulling,
        RenderLayers::layer(iso::UNTINTED),
        ChildOf(parent),
    ));
}

/// What the breath and its fires meet: the creatures with their places, their stands in the
/// way, their minds, healths, sizes and effects.
type Meets<'a> = (
    Entity,
    &'a Transform,
    &'a InTheWay,
    &'a Mind,
    &'a Health,
    (
        Option<&'a arrows::Size>,
        Option<&'a crate::effects::Effects>,
    ),
);

/// The creatures on `level` alive and hostile to the hero, not in `touched`, nearer `at` than 50
/// and their sizes, but those that hold the effect 38, which the fires spare (`0x5539D0`, #3438).
fn met<'a>(
    creatures: impl Iterator<Item = Meets<'a>>,
    at: Vec2,
    level: Level,
    touched: &[Entity],
) -> Vec<Entity> {
    creatures
        .filter(|(entity, place, way, mind, health, (size, effects))| {
            way.creature
                && way.level == level
                && mind.hostile()
                && health.current > 0
                && !touched.contains(entity)
                && !effects
                    .is_some_and(|effects| effects.holds(opensacred_rules::fight::SPARED_BY_FIRE))
                && (place.translation.xz() - at).length()
                    < arrows::size(0) + size.map_or(arrows::size(0), |size| size.0)
        })
        .map(|(entity, ..)| entity)
        .collect()
}

/// Burns `targets` by `fire`, kept on its maker.
fn burn(commands: &mut Commands, fire: Fire, targets: Vec<Entity>) {
    if targets.is_empty() {
        return;
    }
    commands
        .entity(fire.by)
        .entry::<Burns>()
        .or_default()
        .and_modify(move |mut burns| {
            for target in targets {
                burns.add(target, Burn::new(fire.damage, 1, fire.seconds));
            }
        });
}

/// Puts each new breath at its start, and gives it its look: its flames and smoke, its glow and
/// its lamp (`0x7AE5A0`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources as arguments"
)]
fn show(
    mut commands: Commands,
    mut looks: ResMut<Looks>,
    breaths: Query<(Entity, &Breath, Option<&Resumed>), Added<Breath>>,
    heights: Res<Heights>,
    (data, assets, mut materials, mut meshes): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
    ),
) {
    for (entity, breath, resumed) in &breaths {
        let start = start_ground(breath, &heights);
        // A loaded breath goes on from where it was (#3772).
        let place = resumed.map_or(
            Vec3::new(
                breath.from.x,
                start + breath::height(0.0, start + RISE),
                breath.from.y,
            ),
            |Resumed(at)| *at,
        );
        commands.entity(entity).remove::<Resumed>().insert((
            Transform::from_translation(place),
            DespawnOnExit(AppState::InGame),
        ));
        let made = looks
            .materials
            .get_or_insert_with(|| make_looks(data.as_deref(), &assets, &mut materials))
            .clone();
        let look = commands
            .spawn((
                Transform::IDENTITY,
                Visibility::default(),
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        let lamp = commands
            .spawn((
                Transform::from_translation(place.with_y(0.0)),
                daynight::Light(looks.breath.light),
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        let parts = [
            meshes.add(empty()),
            meshes.add(empty()),
            meshes.add(empty()),
        ];
        for (mesh, material) in parts.iter().zip(&made) {
            if let Some(material) = material {
                part(&mut commands, look, mesh.clone(), material.clone());
            }
        }
        let index = usize::try_from(look.index_u32()).unwrap_or(0);
        commands.entity(look).insert(Look {
            breath: Some(entity),
            system: System::new(looks.breath.count),
            dice: crate::seed::dice(SEED ^ index),
            place,
            lamp,
            parts,
            wind: [0.0; 3],
        });
    }
}

/// Runs each breath's look a frame on (`0x7AE290`, `0x7AE4F0`): while its breath flies, its flames
/// and smoke left along the way it went, once its breath stopped no more; its glow at its place
/// while the look lives; and once its breath is gone and its last flame has died it goes, its lamp
/// with it. The whole look lies at its breath's place in the order, where its object draws it
/// (#2220).
fn glow(
    mut commands: Commands,
    (time, clock): (Res<Time>, Option<Res<daynight::Clock>>),
    looks: Res<Looks>,
    mut shown: Query<(Entity, &mut Look)>,
    breaths: Query<(&Breath, &Transform)>,
    mut lamps: Query<&mut Transform, (With<daynight::Light>, Without<Breath>)>,
    (mut meshes, orders): (ResMut<Assets<Mesh>>, Orders),
) {
    let fire = &looks.breath;
    let dt = time.delta_secs().min(0.1);
    for (entity, mut look) in &mut shown {
        let look = &mut *look;
        let flying = match look.breath.map(|breath| breaths.get(breath)) {
            Some(Ok((breath, transform))) => {
                look.place = transform.translation;
                breath.laid.is_none()
            }
            Some(Err(_)) => {
                look.breath = None;
                false
            }
            None => false,
        };
        if flying {
            look.wind = clock
                .as_deref()
                .map_or([0.0; 3], crate::daynight::Clock::wind);
        }
        let layers: Vec<_> = fire
            .layers
            .iter()
            .map(|layer| layer.blown(look.wind))
            .collect();
        look.system.update(dt, &layers);
        if flying {
            look.system.emit_along(
                &fire.blocks,
                &layers,
                fire.count,
                models(look.place),
                &mut look.dice,
            );
        }
        if look.breath.is_none() && look.system.particles.is_empty() {
            commands.entity(look.lamp).despawn();
            commands.entity(entity).despawn();
            continue;
        }
        if let Ok(mut lamp) = lamps.get_mut(look.lamp) {
            lamp.translation = look.place.with_y(0.0);
        }
        // The particles lie in the world, in the models' frame: the look stands at its origin.
        let order = orders.at(look.place);
        let drawn = drawn_quads(fire, &look.system, if mixes(fire) { 1 } else { 2 });
        for (mut quads, handle) in drawn.into_iter().zip(&look.parts) {
            if let Some(mut mesh) = meshes.get_mut(handle) {
                quads.in_order(order, Vec3::ZERO);
                quads.into_mesh(&mut mesh);
            }
        }
        if let Some(mut mesh) = meshes.get_mut(&look.parts[2]) {
            let mut quads = Quads::default();
            quads.push(
                look.place,
                particles::WALLOFFIRE_GLOW_HALF * iso::MODEL_SCALE,
                0.0,
                (Vec2::ZERO, 1.0),
                [1.0; 4],
            );
            quads.in_order(order, Vec3::ZERO);
            quads.into_mesh(&mut mesh);
        }
    }
}

/// The quads of a wall's fire's flames about its foot, standing on their feet in its ramp, each
/// its frame of the 4 × 4 by its age (`0x7AEBF0`, the flags `0x99`).
pub(crate) fn wall_quads(fire: &particles::Fire, flames: &System) -> Quads {
    let grid = fire.grid.max(1);
    let side = 1.0 / f32::from(grid);
    let mut quads = Quads::default();
    for flame in &flames.particles {
        let frame = particles::age_frame(flame.life, grid);
        let corner = Vec2::new(f32::from(frame % grid), f32::from(frame / grid)) * side;
        let colour = fire
            .ramps
            .first()
            .map_or([1.0; 4], |ramp| ramp.at(flame.life));
        quads.push_footed(
            world(flame.place),
            flame.size * iso::MODEL_SCALE,
            0.0,
            (corner, side),
            colour,
        );
    }
    quads
}

/// Flies each breath a frame on, burns what it meets, leaves a small fire of the variant 1 and a
/// burst of sparks at each bounce of its hop while it flies (`0x5A6F46` to `0x5A6FC5`,
/// `0x5AA560`: the objects 878 and 1009; #3301), and lays its wall where it stops (`0x5A6680`,
/// `0x5AFB64`, `0x5B3F1C`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
fn breathe(
    mut commands: Commands,
    time: Res<Time>,
    heights: Res<Heights>,
    looks: Res<Looks>,
    (mut meshes, mut small_fires): (ResMut<Assets<Mesh>>, MessageWriter<crate::fx::SmallFire>),
    mut breaths: Query<(Entity, &mut Breath, &mut Transform)>,
    creatures: Query<
        (
            Entity,
            &Transform,
            &InTheWay,
            &Mind,
            &Health,
            (Option<&arrows::Size>, Option<&crate::effects::Effects>),
        ),
        (Without<Body>, Without<Dies>, Without<Breath>),
    >,
) {
    let dt = time.delta_secs();
    let spreads = wall_spreads();
    for (entity, mut breath, mut transform) in &mut breaths {
        breath.time += dt;
        let here = transform.translation.xz();
        if let Some(laid) = breath.laid {
            // Stopped: a pair of fires across its line every 0.15 s, then it goes.
            let due = breath::walls_due(laid, breath.time, spreads.len());
            for &spread in spreads.get(laid..due).unwrap_or_default() {
                let way = iso::spot(breath.direction);
                let across = iso::from_spot(flight::across(iso::fx_frame(), way, spread));
                for at in [here + across, here - across] {
                    if !heights.walkable_on(paths::cell_of(at.x, at.y), breath.level) {
                        continue;
                    }
                    let ground = heights.standing(at.x, at.y, breath.level).unwrap_or(0.0);
                    wall_fire(
                        &mut commands,
                        &looks,
                        &mut meshes,
                        (breath.fire, at, ground, breath.level),
                    );
                }
            }
            breath.laid = Some(due);
            if due >= spreads.len() {
                commands.entity(entity).despawn();
            }
            continue;
        }
        let frame = iso::fx_frame();
        let travel = breath::travel(breath.time, breath.share, dt);
        let (at, direction) = breath::step(
            frame,
            (iso::spot(here), iso::spot(breath.direction)),
            travel,
            |at| heights.passes(paths::cell_of(at.x, at.y), breath.level),
        );
        let at = iso::from_spot(at);
        breath.direction = iso::from_spot(direction);
        let start = start_ground(&breath, &heights);
        let hop = breath::height(breath.time, start + RISE);
        transform.translation = Vec3::new(at.x, start + hop, at.y);
        let ground = heights.standing(at.x, at.y, breath.level).unwrap_or(0.0);
        if particles::breath_bounced(breath.time - dt, breath.time) {
            // Where it touches the ground, its small fire of the breath's caster, then its
            // sparks of no caster, both on the ground under it (docs/decisions/drawing.md, "The
            // breath's small fire and sparks on the ground under its bounce").
            let place = Vec3::new(at.x, ground, at.y);
            small_fires.write(crate::fx::SmallFire {
                at: place,
                object: None,
                level: breath.level,
                caster: Some(breath.fire.by),
                breath: true,
            });
            breath.bounces += 1;
            let index = usize::try_from(entity.index_u32()).unwrap_or(0);
            let mut dice = crate::seed::dice(SEED ^ 0x3F0 ^ index ^ (breath.bounces << 20));
            crate::puffs::spawn(
                &mut commands,
                particles::bounce_sparks(&mut dice),
                place,
                crate::puffs::On::Level(breath.level),
            );
        }
        let burned = met(creatures.iter(), at, breath.level, &breath.touched);
        breath.touched.extend(&burned);
        burn(&mut commands, breath.fire, burned);
        // Its way from its start in three dimensions of the frame, its hop's height too
        // (`0x7AE290`).
        let way = at - breath.from;
        if breath::stops(
            frame,
            iso::point(Vec3::new(way.x, hop, way.y)),
            breath.distance,
            breath.time,
        ) {
            debug!("breath: {entity} stops at {:.0},{:.0}", at.x, at.y);
            breath.laid = Some(0);
            breath.time = 0.0;
        }
    }
}

/// The height of the ground under the breath's start, which its hop keeps for its whole flight
/// and adds to its rise, its maker's height in the frame being her ground's (`0x5A5631`,
/// `0x51AD15` to `0x51AD3A`, `0x5A6FCA` to `0x5A6FF0`; docs/re/effects.md, "The breath (1006)").
fn start_ground(breath: &Breath, heights: &Heights) -> f32 {
    heights
        .standing(breath.from.x, breath.from.y, breath.level)
        .unwrap_or(0.0)
}

/// 1, a loaded breath's share of its step along the ground where its save has none.
fn full_share() -> f32 {
    1.0
}

/// Burns what each fire of a wall meets while it burns, and runs its flames a frame on
/// (`0x7AEB80`): made while it burns, it goes with its last. Its flames lie at its place in the
/// order, where its object draws them (#2220).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
fn flare(
    mut commands: Commands,
    time: Res<Time>,
    looks: Res<Looks>,
    (mut meshes, orders): (ResMut<Assets<Mesh>>, Orders),
    mut fires: Query<(Entity, &mut WallFire)>,
    creatures: Query<
        (
            Entity,
            &Transform,
            &InTheWay,
            &Mind,
            &Health,
            (Option<&arrows::Size>, Option<&crate::effects::Effects>),
        ),
        (Without<Body>, Without<Dies>),
    >,
) {
    let dt = time.delta_secs().min(0.1);
    for (entity, mut fire) in &mut fires {
        let fire = &mut *fire;
        fire.left -= time.delta_secs();
        let wall = &looks.wall;
        fire.flames.update(dt, &wall.layers);
        if fire.left > 0.0 {
            fire.flames
                .emit(&wall.blocks, &wall.layers, wall.count, &mut fire.dice);
        }
        if let Some(mut mesh) = meshes.get_mut(&fire.mesh) {
            // The flames' mesh stands on the fire's ground at its place.
            let foot = Vec3::new(fire.at.x, fire.ground, fire.at.y);
            let mut quads = wall_quads(wall, &fire.flames);
            quads.in_order(orders.at(foot), foot);
            quads.into_mesh(&mut mesh);
        }
        if fire.left <= 0.0 {
            if fire.flames.particles.is_empty() {
                commands.entity(entity).despawn();
            }
            continue;
        }
        let burned = met(creatures.iter(), fire.at, fire.level, &fire.touched);
        fire.touched.extend(&burned);
        burn(&mut commands, fire.fire, burned);
    }
}

/// The Daemon's breath of fire.
pub struct BreathPlugin;

impl Plugin for BreathPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>().add_systems(
            Update,
            (show, breathe, glow, flare)
                .chain()
                .after(Step::Npcs)
                .in_set(Playing),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[derive(Resource, Default)]
    struct Kindled(Vec<crate::fx::SmallFire>);

    fn kindled(mut fires: MessageReader<crate::fx::SmallFire>, mut kept: ResMut<Kindled>) {
        kept.0.extend(fires.read().copied());
    }

    /// Runs `app` for `frames` frames of 0.05 s.
    fn run(app: &mut App, frames: usize) {
        for _ in 0..frames {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(50));
            app.update();
        }
    }

    #[test]
    fn a_breath_reaches_in_the_effects_frame() {
        let (right, down) = iso::fx_axes();
        // Its reach of 650 of the frame: 985 world units across the screen, 881 up or down it.
        let fire = Fire {
            by: Entity::PLACEHOLDER,
            damage: 1.0,
            seconds: 1.0,
        };
        let reach = |way: Vec3, far: f32| {
            let breath = Breath::new(fire, Vec3::ZERO, way.with_y(0.0) * far, None);
            breath.distance
        };
        assert!((reach(right, 500.0) - 500.0 / iso::MODEL_SCALE).abs() < 0.1);
        assert!((reach(right, 2000.0) - breath::MOST).abs() < 1e-3);
        assert!(
            (reach(down, 881.0) - 649.8).abs() < 0.2,
            "{}",
            reach(down, 881.0)
        );
        // Its reach counts the point's height over her: 300 of the frame across the screen and
        // 400 up, 500 (#4716).
        let up =
            right.with_y(0.0) * (300.0 * iso::MODEL_SCALE) + Vec3::Y * (400.0 * iso::MODEL_SCALE);
        let breath = Breath::new(fire, Vec3::ZERO, up, None);
        assert!((breath.distance - 500.0).abs() < 0.1, "{}", breath.distance);
        assert!(breath.direction.dot(right.xz()) > 0.9999);
        // Its step goes along that line, the ground taking 300 of each 500 of it.
        assert!((breath.share - 0.6).abs() < 1e-4, "{}", breath.share);
        // It rises 80 of the models' units, 121 world units, over her height.
        assert!((RISE - 121.3).abs() < 0.1);
    }

    /// Two sectors of walkable cells, those of the columns before `edge` at the second corner
    /// height `high`, the others at 0.
    fn hill(high: i8, edge: usize) -> Heights {
        use opensacred_data::world::{Cell, SIDE, Sector};
        let cell = |column: usize| Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [if column < edge { high } else { 0 }; 4],
            offsets: [0; 2],
            flags: 0,
            ground: 0x40,
        };
        let mut heights = Heights::default();
        for x in 0..2 {
            heights.add(&Sector {
                x,
                y: 0,
                id: x,
                liquids: [0; 2],
                cells: (0..SIDE * SIDE)
                    .map(|index| cell(if x == 0 { index % SIDE } else { SIDE }))
                    .collect(),
                statics: Vec::new(),
                layers: Vec::new(),
                buildings: Vec::new(),
            });
        }
        heights
    }

    #[test]
    fn a_breath_hops_over_the_ground_under_its_start_and_its_reach_counts_its_height() {
        let mut app = App::new();
        // A hill of 47.5 of the models' height, as the one the original's was seen on.
        app.init_resource::<Assets<Mesh>>()
            .insert_resource(hill(19, 3))
            .init_resource::<Looks>()
            .insert_resource(Time::<()>::default())
            .add_message::<crate::fx::SmallFire>()
            .add_systems(Update, breathe);
        let fire = Fire {
            by: Entity::PLACEHOLDER,
            damage: 1.0,
            seconds: 1.0,
        };
        let heights = app.world().resource::<Heights>();
        let grounded = |at: Vec3| at.with_y(heights.standing(at.x, at.z, None).unwrap());
        let from = grounded(iso::ground(1.5, 10.5));
        let start = from.y;
        assert!((start / iso::MODEL_SCALE - 47.5).abs() < 2.0, "{start}");
        let far = Breath::new(fire, from, grounded(iso::ground(40.5, 10.5)), None);
        // A point a cell off on the hill: a reach under her height and 80.
        let near = Breath::new(fire, from, grounded(iso::ground(2.5, 10.5)), None);
        assert!(near.distance < (start + RISE) / iso::MODEL_SCALE);
        let place = Transform::from_translation(from);
        let far = app.world_mut().spawn((far, place)).id();
        let near = app.world_mut().spawn((near, place)).id();
        let hops = |app: &App, breath: Entity| {
            let at = app.world().get::<Transform>(breath).unwrap().translation;
            let time = app.world().get::<Breath>(breath).unwrap().time;
            (at, at.y - (start + breath::height(time, start + RISE)))
        };
        // Its first step rises her height and 80 over the ground under its start, and stops the
        // near one, though it has gone less than its reach along the ground.
        run(&mut app, 1);
        assert_eq!(app.world().get::<Breath>(near).unwrap().laid, Some(0));
        assert_eq!(app.world().get::<Breath>(far).unwrap().laid, None);
        let (at, off) = hops(&app, far);
        assert!(off.abs() < 1e-3, "{off}");
        assert!(at.y - start > 0.98 * (start + RISE), "{at}");
        // Off the hill its hop keeps the ground under its start.
        run(&mut app, 30);
        let (at, off) = hops(&app, far);
        let heights = app.world().resource::<Heights>();
        assert_eq!(heights.standing(at.x, at.z, None), Some(0.0), "{at}");
        assert!(off.abs() < 1e-3, "{off}");
        assert_eq!(app.world().get::<Breath>(far).unwrap().laid, None);
    }

    #[test]
    fn a_breath_flies_on_over_water_and_turns_back_before_rock() {
        // docs/re/effects.md, "The breath (1006)": a cell it hops into that may be neither walked
        // on nor flown over by an arrow turns it about (`0x636D20` at `0x5A7039`).
        for (ground, crosses) in [(0x42, true), (0x41, false)] {
            let mut app = App::new();
            app.init_resource::<Assets<Mesh>>()
                .insert_resource(Heights::row(&[0x40, 0x40, 0x40, ground, ground, 0x40]))
                .init_resource::<Looks>()
                .insert_resource(Time::<()>::default())
                .add_message::<crate::fx::SmallFire>()
                .add_systems(Update, breathe);
            let fire = Fire {
                by: Entity::PLACEHOLDER,
                damage: 1.0,
                seconds: 1.0,
            };
            let from = iso::ground(1.5, 0.5);
            let breath = Breath::new(fire, from, iso::ground(40.5, 0.5), None);
            let breath = app
                .world_mut()
                .spawn((breath, Transform::from_translation(from)))
                .id();
            // The farthest cell along the row it comes to before it stops.
            let mut farthest = 1;
            for _ in 0..60 {
                run(&mut app, 1);
                let Some(at) = app.world().get::<Transform>(breath) else {
                    break;
                };
                farthest = farthest.max(paths::cell_of(at.translation.x, at.translation.z).0);
            }
            assert_eq!(farthest > 4, crosses, "the ground {ground:#x}: {farthest}");
            assert!(farthest >= 2, "{farthest}");
        }
    }

    #[test]
    fn a_breath_steps_the_slower_along_the_ground_toward_a_point_below_him() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .insert_resource(hill(0, 0))
            .init_resource::<Looks>()
            .insert_resource(Time::<()>::default())
            .add_message::<crate::fx::SmallFire>()
            .add_systems(Update, breathe);
        let fire = Fire {
            by: Entity::PLACEHOLDER,
            damage: 1.0,
            seconds: 1.0,
        };
        let from = iso::ground(30.5, 30.5);
        // Toward points 650 of the frame off across the screen, one on her ground and one 200
        // below it.
        let level = Breath::new(fire, from, from + iso::flight_3d([650.0, 0.0, 0.0]), None);
        let below = Breath::new(
            fire,
            from,
            from + iso::flight_3d([650.0, 0.0, -200.0]),
            None,
        );
        let place = Transform::from_translation(from);
        let level = app.world_mut().spawn((level, place)).id();
        let below = app.world_mut().spawn((below, place)).id();
        run(&mut app, 10);
        let gone = |breath: Entity| {
            let at = app.world().get::<Transform>(breath).unwrap().translation;
            at.xz().distance(from.xz())
        };
        // Along the ground 650 of each 680 that the level one goes.
        let share = gone(below) / gone(level);
        let expected = 650.0 / 650.0_f32.hypot(200.0);
        assert!((share - expected).abs() < 1e-3, "{share}");
        assert!(gone(level) > 100.0, "{}", gone(level));
    }

    #[test]
    fn a_breath_leaves_its_small_fire_and_sparks_at_each_bounce_while_it_flies() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Heights>()
            .init_resource::<Looks>()
            .init_resource::<Kindled>()
            .insert_resource(Time::<()>::default())
            .add_message::<crate::fx::SmallFire>()
            .add_systems(Update, (breathe, kindled).chain());
        let daemon = app.world_mut().spawn_empty().id();
        let fire = Fire {
            by: daemon,
            damage: 10.0,
            seconds: 5.0,
        };
        let breath = Breath::new(fire, Vec3::ZERO, Vec3::new(600.0, 0.0, 0.0), None);
        app.world_mut().spawn((breath, Transform::default()));
        // The first bounce at π/6 s, 0.52; none before it.
        run(&mut app, 10);
        assert!(app.world().resource::<Kindled>().0.is_empty());
        run(&mut app, 2);
        // The second at π/2 s, 1.57.
        run(&mut app, 20);
        let world = app.world_mut();
        let fires = &world.resource::<Kindled>().0;
        assert_eq!(fires.len(), 2);
        for fire in fires {
            assert!(fire.breath && fire.caster == Some(daemon) && fire.level.is_none());
            assert_eq!(fire.at.y, 0.0, "on the ground");
        }
        let sparks = world.query::<&crate::puffs::Unmade>().iter(world).count();
        assert_eq!(sparks, 2);
    }

    #[test]
    fn a_breath_saved_goes_on_from_where_it_was() {
        use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
        let mut app = App::new();
        app.add_plugins(NamesPlugin);
        let daemon = app.world_mut().spawn(Named(Id::Hero)).id();
        let goblin = app.world_mut().spawn(Named(Id::Born(6))).id();
        let fire = Fire {
            by: daemon,
            damage: 12.0,
            seconds: 3.0,
        };
        let mut breath = Breath::new(fire, Vec3::ZERO, Vec3::new(600.0, 0.0, 0.0), None);
        breath.time = 0.4;
        breath.touched = vec![goblin];
        let at = Vec3::new(150.0, 90.0, 0.0);
        app.world_mut()
            .spawn((breath.clone(), Transform::from_translation(at)));
        let mut refs = Refs::default();
        let kept = mapped(
            saved(app.world_mut()),
            &mut Saving {
                world: app.world(),
                refs: &mut refs,
            },
        );
        let text = crate::saves::text_of(&(&refs, &kept)).unwrap();
        let (refs, kept): (Refs, SavedBreaths) = ron::from_str(&text).unwrap();
        let mut loaded = App::new();
        loaded.add_plugins(NamesPlugin);
        loaded.world_mut().spawn_batch((0..4).map(|_| ()));
        let daemon = loaded.world_mut().spawn(Named(Id::Hero)).id();
        let goblin = loaded.world_mut().spawn(Named(Id::Born(6))).id();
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
        let made: Vec<(Breath, Vec3)> = world
            .query::<(&Breath, &Resumed)>()
            .iter(world)
            .map(|(breath, Resumed(at))| (breath.clone(), *at))
            .collect();
        assert_eq!(
            made,
            [(
                Breath {
                    fire: Fire { by: daemon, ..fire },
                    touched: vec![goblin],
                    ..breath
                },
                at
            )]
        );
    }

    #[test]
    fn breaths_and_wall_fires_end_outside_the_active_3_by_3() {
        use bevy::ecs::system::RunSystemOnce;
        let size = iso::CELL * opensacred_data::world::SIDE as f32;
        let at = |x: f32, y: f32| Vec3::new((x + 0.5) * size, 0.0, (y + 0.5) * size);
        let mut world = World::new();
        let daemon = world.spawn_empty().id();
        world.spawn((
            Transform::from_translation(at(50.0, 50.0)),
            crate::hero::Body::standing(),
        ));
        let fire = Fire {
            by: daemon,
            damage: 10.0,
            seconds: 3.0,
        };
        let far_at = at(52.0, 50.0);
        let near_at = at(50.0, 50.0);
        let far_breath = world
            .spawn((
                Transform::from_translation(far_at),
                Breath::new(fire, far_at, far_at + Vec3::X * 100.0, None),
            ))
            .id();
        let far_wall = world
            .spawn((
                Transform::from_translation(far_at),
                WallFire {
                    fire,
                    at: far_at.xz(),
                    ground: 0.0,
                    level: None,
                    left: 3.0,
                    touched: Vec::new(),
                    flames: System::new(4),
                    dice: Rng::of(1, 2, 3),
                    mesh: Handle::default(),
                },
            ))
            .id();
        let near_wall = world
            .spawn((
                Transform::from_translation(near_at),
                WallFire {
                    fire,
                    at: near_at.xz(),
                    ground: 0.0,
                    level: None,
                    left: 3.0,
                    touched: Vec::new(),
                    flames: System::new(4),
                    dice: Rng::of(1, 2, 3),
                    mesh: Handle::default(),
                },
            ))
            .id();
        world
            .run_system_once(crate::sectors::end_idle)
            .expect("end_idle runs");
        assert!(world.get_entity(far_breath).is_err());
        assert!(world.get_entity(far_wall).is_err());
        assert!(world.get_entity(near_wall).is_ok());
    }
}
