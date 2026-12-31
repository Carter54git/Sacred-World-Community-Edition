//! The lava bursts (877, `FX_LAVABURST`, #1964; docs/re/effects.md, "The lava bursts"): while a
//! cell of deep lava is in view (`liquids`, [`Vents`]), at most once a second one of them throws a
//! rock of lava in an arc (`opensacred_rules::particles::LavaBurst`, `GIBS01.GRN` in `C_LAVA00`,
//! lit as the world's models are) with a glow at it and a trail of glows, `LAVABURST` at its
//! object under the arc, and a small fire where it leaves and where it lands
//! (`opensacred_rules::particles::LavaFlames`); the glows and the flames are added and untinted by
//! the night, and the flames light it. A fire skin throws an arrow off so ([`Thrown`];
//! docs/re/effects.md, "The fire skin's arrow").

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::prelude::*;
use opensacred_rules::particles::{self, LavaBurst, LavaFlames};

use crate::frame::{Playing, Unpaused};
use crate::fx::{
    Effect, Quads, empty, particle_material, particle_texture, texture_path, whole_material,
};
use crate::game::{AppState, Data};
use crate::npcs::Retexture;
use crate::sfx::{Of, Play, Roll};
use crate::spawning::Rng;
use crate::terrain::Heights;
use crate::{bolt_looks, daynight, iso, models, npcs};

/// The middles of a sector's cells of deep lava (`liquids`), whence the bursts come; it goes with
/// its sector.
#[derive(Component)]
pub struct Vents(pub Vec<Vec3>);

/// The seconds before the next burst may come (the renderer's `+0x9E08`).
#[derive(Resource, Default)]
struct Cooldown(f32);

/// The bursts' dice: their rolls, their arcs and their flames.
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x877))
    }
}

/// An arrow that a fire skin ends thrown off in an arc (the object 877 of the variant 1,
/// `0x561751`; docs/re/effects.md, "The fire skin's arrow"): from its bearer's place toward its
/// shooter's feet.
#[derive(Message, Clone, Copy, Debug)]
pub struct Thrown {
    /// Where its bearer stands.
    pub bearer: Vec3,
    /// Where its shooter stands.
    pub shooter: Vec3,
}

/// The rock's and the thrown arrow's models and their texture, relative to the asset directory,
/// and the materials of the trail, the glow and the flames; made at the first burst, none where a
/// texture is missing.
#[derive(Resource, Default)]
struct Looks {
    made: bool,
    model: Option<String>,
    arrow: Option<String>,
    texture: Option<String>,
    trail: Option<Handle<Effect>>,
    glow: Option<Handle<Effect>>,
    flames: Option<Handle<Effect>>,
}

/// A burst in flight: its system in the frame of its vent, its rock and the rock's scale, its
/// object and its sound, and the meshes of its trail and its glow.
#[derive(Component)]
struct Burst {
    burst: LavaBurst,
    rock: Option<Entity>,
    /// Its object, which follows the arc's place on the ground through the flights' frame
    /// (`0x5A7140`; docs/re/effects.md, "The lava bursts") and which its sound follows.
    object: Entity,
    /// Whether its `LAVABURST` is yet to play, at its first frame, its object made.
    sounds: bool,
    scale: f32,
    trail: Handle<Mesh>,
    glow: Handle<Mesh>,
}

/// A burst's small fire: its flames in the frame of its place, and their mesh.
#[derive(Component)]
struct Flames {
    flames: LavaFlames,
    mesh: Handle<Mesh>,
}

/// A mesh drawn under `parent` of `material`, untinted by the night.
fn part(
    commands: &mut Commands,
    parent: Entity,
    meshes: &mut Assets<Mesh>,
    material: Option<&Handle<Effect>>,
) -> Handle<Mesh> {
    let mesh = meshes.add(empty());
    if let Some(material) = material {
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::IDENTITY,
            NoFrustumCulling,
            RenderLayers::layer(iso::UNTINTED),
            ChildOf(parent),
        ));
    }
    mesh
}

/// Lays a burst's small fire on the ground at `point`.
fn flames(
    commands: &mut Commands,
    point: Vec3,
    looks: &Looks,
    (meshes, dice): (&mut Assets<Mesh>, &mut Rng),
) {
    let entity = commands
        .spawn((
            Transform::from_translation(point),
            Visibility::default(),
            daynight::Light(particles::LAVA_FLAMES_LIGHT),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    let mesh = part(commands, entity, meshes, looks.flames.as_ref());
    commands.entity(entity).insert(Flames {
        flames: LavaFlames::new(dice),
        mesh,
    });
}

/// Makes the bursts' looks ([`Looks`]) at the first burst.
fn make_looks(
    looks: &mut Looks,
    data: &Data,
    (assets, materials, npcs): (&AssetServer, &mut Assets<Effect>, Option<&npcs::Npcs>),
) {
    if looks.made {
        return;
    }
    let shared = &data.0;
    looks.made = true;
    looks.model = npcs::model_files(&shared.assets)
        .ok()
        .and_then(|files| files.get(particles::METEOR_MODEL).cloned());
    // The long arrow's, `ARROW_LONG.GRN`.
    looks.arrow = npcs
        .and_then(|npcs| npcs.arrow(opensacred_rules::arrows::ARROW))
        .map(|(model, _, _)| model.to_owned());
    looks.texture = texture_path(&shared.assets, particles::METEOR_TEXTURE);
    let load = |name: &str| {
        let image = particle_texture(&shared.assets, assets, name);
        if image.is_none() {
            warn!("lava bursts: no texture {name}; its part is not drawn");
        }
        image
    };
    let glow = load(particles::METEOR_GLOW_TEXTURE);
    let fire = load(particles::LAVA_FLAMES_TEXTURE);
    looks.trail = glow
        .clone()
        .map(|image| materials.add(particle_material(image, AlphaMode::Add)));
    looks.glow = glow.map(|image| materials.add(whole_material(image)));
    looks.flames = fire.map(|image| materials.add(particle_material(image, AlphaMode::Add)));
}

/// Throws `burst` from `point` with its trail and its glow, its rock the model `model` at `scale`
/// times its size, textured as the rock ([`Looks`]).
fn launch(
    commands: &mut Commands,
    point: Vec3,
    (burst, model, scale): (LavaBurst, Option<&str>, f32),
    looks: &Looks,
    (assets, meshes): (&AssetServer, &mut Assets<Mesh>),
) {
    let shown = commands
        .spawn((
            Transform::from_translation(point),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    // Placed in this frame already, for the sound that plays at it.
    let object = commands
        .spawn((
            Transform::from_translation(point),
            GlobalTransform::from_translation(point),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    let trail = part(commands, shown, meshes, looks.trail.as_ref());
    let glow = part(commands, shown, meshes, looks.glow.as_ref());
    let rock = model.map(|model| {
        let mut rock = commands.spawn((
            models::scene(assets, model),
            Transform::from_scale(Vec3::ZERO),
            models::Ordered::default(),
            DespawnOnExit(AppState::InGame),
        ));
        if let Some(texture) = &looks.texture {
            rock.insert(Retexture::load(assets, texture));
        }
        rock.id()
    });
    commands.entity(shown).insert(Burst {
        burst,
        rock,
        object,
        sounds: true,
        scale,
        trail,
        glow,
    });
}

/// A burst's `LAVABURST` at its object `object` ([`particles::LAVA_BURST_SOUND`]), at a rate's
/// factor of 0.4 to 0.6.
fn sound(object: Entity) -> Play {
    Play {
        sound: Of::Id(particles::LAVA_BURST_SOUND),
        at: Some(object),
        rate: (0.4, Roll::Share(0.2)),
    }
}

/// Throws each arrow that a fire skin throws off ([`Thrown`]) from [`particles::THROWN_FROM`]
/// above the ground's zero at its bearer's place to its shooter's feet, its arrow
/// [`particles::THROWN_ARROW_SCALE`] times its size, with `LAVABURST` at it (`0x561751`,
/// `0x5A3DD7`; docs/re/effects.md, "The fire skin's arrow").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources in groups"
)]
fn throw(
    mut commands: Commands,
    mut thrown: MessageReader<Thrown>,
    (data, assets, npcs): (Option<Res<Data>>, Res<AssetServer>, Option<Res<npcs::Npcs>>),
    (mut dice, mut looks, mut materials, mut meshes): (
        ResMut<Dice>,
        ResMut<Looks>,
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
    ),
) {
    for &Thrown { bearer, shooter } in thrown.read() {
        let Some(data) = data.as_deref() else {
            continue;
        };
        make_looks(&mut looks, data, (&assets, &mut materials, npcs.as_deref()));
        let point = bearer.with_y(0.0) + bolt_looks::world([0.0, 0.0, particles::THROWN_FROM]);
        debug!("lava bursts: an arrow thrown off from {point} toward {shooter}");
        // Its end in the flights' frame, so that its object, and its small fire, come down at
        // the shooter's feet (`0x5AA330`).
        let way = shooter - point;
        let [x, y] = iso::in_flight(way);
        let burst = LavaBurst::thrown([x, y, way.y / iso::MODEL_SCALE], &mut dice.0);
        let arrow = looks.arrow.clone();
        launch(
            &mut commands,
            point,
            (burst, arrow.as_deref(), particles::THROWN_ARROW_SCALE),
            &looks,
            (&assets, &mut meshes),
        );
    }
}

/// Rolls a burst at each vent in view while none has come for a second (`0x62B7FA`, `0x41AF60`):
/// each vent's roll in turn, the first that wins throws a rock from it, with its sound and a small
/// fire there.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries in groups"
)]
fn vent(
    mut commands: Commands,
    time: Res<Time>,
    vents: Query<&Vents>,
    cameras: Query<(&Camera, &GlobalTransform), (With<daynight::Night>, Without<iso::Untinted>)>,
    (data, assets, npcs): (Option<Res<Data>>, Res<AssetServer>, Option<Res<npcs::Npcs>>),
    (mut cooldown, mut dice, mut looks, mut materials, mut meshes): (
        ResMut<Cooldown>,
        ResMut<Dice>,
        ResMut<Looks>,
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
    ),
) {
    if cooldown.0 > 0.0 {
        cooldown.0 -= time.delta_secs();
        return;
    }
    let Some((camera, view)) = cameras.iter().next() else {
        return;
    };
    let Some(size) = camera.logical_viewport_size() else {
        return;
    };
    let in_view = |point: Vec3| {
        camera
            .world_to_viewport(view, point)
            .is_ok_and(|p| (0.0..=size.x).contains(&p.x) && (0.0..=size.y).contains(&p.y))
    };
    let Some(point) = vents
        .iter()
        .flat_map(|vents| vents.0.iter().copied())
        .filter(|&point| in_view(point))
        .find(|_| particles::lava_bursts(&mut dice.0))
    else {
        return;
    };
    cooldown.0 = particles::LAVA_BURST_COOLDOWN;
    let Some(data) = data.as_deref() else {
        return;
    };
    make_looks(&mut looks, data, (&assets, &mut materials, npcs.as_deref()));
    debug!("lava bursts: a burst at {point}");
    let burst = LavaBurst::new(&mut dice.0);
    let rock = looks.model.clone();
    launch(
        &mut commands,
        point,
        (burst, rock.as_deref(), particles::METEOR_SCALE),
        &looks,
        (&assets, &mut meshes),
    );
    flames(&mut commands, point, &looks, (&mut meshes, &mut dice.0));
}

/// Flies each burst a frame on (`0x79EEE0`, `0x5A6680`'s flag 8): its rock and its glow along the
/// arc, its object under it with its sound, its trail behind; landed, a small fire on the ground
/// at its object, and it goes with its trail.
/// Its object over a cell that may neither be walked on nor be flown over by an arrow
/// ([`Heights::passes`], `0x636D20`), it ends at once with its trail and lays no fire
/// (`0x5A7162`–`0x5A7174`, `+0x74`'s bit `0x1`).
fn fly(
    mut commands: Commands,
    time: Res<Time>,
    mut bursts: Query<(Entity, &mut Burst, &Transform)>,
    mut rocks: Query<&mut Transform, Without<Burst>>,
    (heights, orders, mut played): (Res<Heights>, crate::fx::Orders, MessageWriter<Play>),
    (looks, mut meshes, mut dice): (Res<Looks>, ResMut<Assets<Mesh>>, ResMut<Dice>),
) {
    let dt = time.delta_secs().min(0.1);
    let s = iso::MODEL_SCALE;
    let ramp = LavaBurst::ramp();
    for (entity, mut shown, place) in &mut bursts {
        let origin = place.translation;
        let Burst {
            burst,
            rock,
            object,
            sounds,
            scale,
            trail,
            glow,
        } = &mut *shown;
        if std::mem::take(sounds) {
            played.write(sound(*object));
        }
        // Its object at the arc's place on the ground through the flights' frame, its cell
        // tested and its small fire laid there (`0x5A7140`–`0x5A7162`, `0x5B2600`), its rock and
        // its trail drawn in the models' frame.
        if burst.update(dt, &mut dice.0) {
            let [x, y, _] = burst.place();
            let landing = origin + iso::flight([x, y]);
            let ground = heights
                .standing(landing.x, landing.z, None)
                .unwrap_or(origin.y);
            flames(
                &mut commands,
                landing.with_y(ground),
                &looks,
                (&mut meshes, &mut dice.0),
            );
        }
        let head = bolt_looks::world(burst.place());
        let [x, y, _] = burst.place();
        let at = origin + iso::flight([x, y]);
        let barred = burst.flies() && !heights.passes(crate::paths::cell_of(at.x, at.z), None);
        if barred {
            debug!("lava bursts: an arc ends over a barred cell at {at}");
        }
        if barred || burst.done() {
            if let Some(rock) = *rock {
                commands.entity(rock).despawn();
            }
            commands.entity(*object).despawn();
            commands.entity(entity).despawn();
            continue;
        }
        if let Ok(mut transform) = rocks.get_mut(*object) {
            transform.translation = at;
        }
        if let Some(mut transform) = rock.and_then(|rock| rocks.get_mut(rock).ok()) {
            let [a, b] = burst.turns;
            *transform = Transform::from_translation(origin + head)
                .with_rotation(Quat::from_rotation_z(b) * Quat::from_rotation_x(a))
                .with_scale(Vec3::splat(if burst.flies() { *scale * s } else { 0.0 }));
        }
        let mut quads = Quads::default();
        for particle in &burst.system.particles {
            quads.push(
                bolt_looks::world(particle.place),
                particle.size * s,
                particle.angle,
                (Vec2::ZERO, 1.0),
                ramp.at(particle.life),
            );
        }
        // At its object's place in the order, as the original draws the system (#2220).
        let order = orders.at(origin + head);
        if let Some(mut mesh) = meshes.get_mut(&*trail) {
            quads.in_order(order, origin);
            quads.into_mesh(&mut mesh);
        }
        let mut quads = Quads::default();
        if burst.flies() {
            quads.push(
                head,
                particles::LAVA_GLOW_HALF * s,
                0.0,
                (Vec2::ZERO, 1.0),
                particles::LAVA_GLOW_COLOUR,
            );
        }
        if let Some(mut mesh) = meshes.get_mut(&*glow) {
            quads.in_order(order, origin);
            quads.into_mesh(&mut mesh);
        }
    }
}

/// Burns each small fire a frame on (`0x79F6D0`), its flames standing on their feet in their
/// orange, their frames by their age; it goes with its last flame.
fn burn(
    mut commands: Commands,
    time: Res<Time>,
    mut fires: Query<(Entity, &mut Flames, &Transform)>,
    (mut meshes, orders): (ResMut<Assets<Mesh>>, crate::fx::Orders),
) {
    let dt = time.delta_secs().min(0.1);
    let grid = particles::LAVA_FLAMES_GRID;
    for (entity, mut fire, place) in &mut fires {
        let Flames { flames, mesh } = &mut *fire;
        flames.update(dt);
        if flames.done() {
            commands.entity(entity).despawn();
            continue;
        }
        let mut quads = Quads::default();
        for particle in &flames.system.particles {
            let frame = particles::age_frame(particle.life, grid);
            let side = f32::from(grid);
            let corner = Vec2::new(f32::from(frame % grid), f32::from(frame / grid)) / side;
            quads.push_footed(
                bolt_looks::world(particle.place),
                particle.size * iso::MODEL_SCALE,
                0.0,
                (corner, 1.0 / side),
                particles::LAVA_FLAMES_COLOUR,
            );
        }
        if let Some(mut mesh) = meshes.get_mut(&*mesh) {
            // At its object's place in the order, as the original draws the system (#2220).
            let origin = place.translation;
            quads.in_order(orders.at(origin), origin);
            quads.into_mesh(&mut mesh);
        }
    }
}

/// The lava bursts and their small fires.
pub struct LavaBurstsPlugin;

impl Plugin for LavaBurstsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Cooldown>()
            .init_resource::<Dice>()
            .init_resource::<Looks>()
            .add_message::<Thrown>()
            .add_systems(
                Update,
                (throw, vent, fly, burn)
                    .chain()
                    .in_set(Playing)
                    .in_set(Unpaused)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                OnExit(AppState::InGame),
                |mut cooldown: ResMut<Cooldown>| cooldown.0 = 0.0,
            );
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;
    use opensacred_data::world::{Cell, SIDE, Sector};

    use super::*;

    /// The cell whose middle the bursts are thrown from.
    const VENT: (i32, i32) = (32, 32);

    /// Sector (0, 0) of flat ground, each cell's ground byte that `ground` gives for it.
    fn world(ground: impl Fn((i32, i32)) -> u8) -> Heights {
        let cells = (0..SIDE * SIDE)
            .map(|k| {
                let x = i32::try_from(k % SIDE).unwrap_or(0);
                let y = i32::try_from(k / SIDE).unwrap_or(0);
                Cell {
                    tile: 0,
                    overlays: Vec::new(),
                    heights: [0; 4],
                    light: [255; 4],
                    heights2: [0; 4],
                    offsets: [0; 2],
                    flags: 0,
                    ground: ground((x, y)),
                }
            })
            .collect();
        let mut heights = Heights::default();
        heights.add(&Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells,
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        });
        heights
    }

    /// A burst thrown from [`VENT`]'s middle with a rock over `heights`, flown a tenth of a second
    /// a frame: the app, and the burst's, its rock's and its object's entities.
    fn thrown(heights: Heights) -> (App, [Entity; 3]) {
        thrown_as(heights, LavaBurst::new(&mut crate::seed::dice(1)))
    }

    /// [`thrown`], the burst `burst`.
    fn thrown_as(heights: Heights, burst: LavaBurst) -> (App, [Entity; 3]) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )))
            .insert_resource(heights)
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<bevy::render::storage::ShaderBuffer>>()
            .init_resource::<crate::models::Anchors>()
            .init_resource::<Looks>()
            .init_resource::<Dice>()
            .add_message::<Play>()
            .add_systems(Update, fly);
        let middle = crate::paths::centre(VENT);
        let point = Vec3::new(middle.x, 0.0, middle.y);
        let rock = app.world_mut().spawn(Transform::default()).id();
        let object = app
            .world_mut()
            .spawn(Transform::from_translation(point))
            .id();
        let burst = app
            .world_mut()
            .spawn((
                Transform::from_translation(point),
                Burst {
                    burst,
                    rock: Some(rock),
                    object,
                    sounds: true,
                    scale: particles::METEOR_SCALE,
                    trail: Handle::default(),
                    glow: Handle::default(),
                },
            ))
            .id();
        (app, [burst, rock, object])
    }

    /// Flies a burst thrown from [`VENT`]'s middle with a rock over `heights` for 4 s: whether its
    /// burst, its rock and its object are left, and how many fires it laid.
    fn flown(heights: Heights) -> (bool, bool, bool, usize) {
        let (mut app, [burst, rock, object]) = thrown(heights);
        for _ in 0..40 {
            app.update();
        }
        let fires = app.world_mut().query::<&Flames>().iter(app.world()).count();
        let world = app.world();
        (
            world.get_entity(burst).is_ok(),
            world.get_entity(rock).is_ok(),
            world.get_entity(object).is_ok(),
            fires,
        )
    }

    #[test]
    fn a_bursts_sound_plays_at_its_object_which_follows_the_arc_on_the_ground() {
        // docs/re/effects.md, "The lava bursts": `LAVABURST` at the object, which follows the
        // arc's place on the ground through the flights' frame.
        let (mut app, [burst, _, object]) = thrown(world(|_| 0x40));
        app.update();
        let played: Vec<_> = app
            .world()
            .resource::<Messages<Play>>()
            .iter_current_update_messages()
            .map(|play| {
                (
                    play.at,
                    matches!(play.sound, Of::Id(particles::LAVA_BURST_SOUND)),
                )
            })
            .collect();
        assert_eq!(played, [(Some(object), true)]);
        let start = app.world().get::<Transform>(object).map(|t| t.translation);
        for _ in 0..5 {
            app.update();
        }
        assert!(
            app.world()
                .resource::<Messages<Play>>()
                .iter_current_update_messages()
                .next()
                .is_none(),
            "it sounds once"
        );
        let world = app.world();
        let (Some(shown), Some(origin), Some(at)) = (
            world.get::<Burst>(burst),
            world.get::<Transform>(burst),
            world.get::<Transform>(object),
        ) else {
            panic!("the burst flies");
        };
        let [x, y, _] = shown.burst.place();
        assert_eq!(at.translation, origin.translation + iso::flight([x, y]));
        assert_ne!(Some(at.translation), start, "its object moves");
    }

    #[test]
    fn a_bursts_small_fire_lies_at_its_object_through_the_flights_frame() {
        // docs/re/effects.md, "The lava bursts": its landing's 878 at the object's place, which
        // follows the arc through the flights' frame, not the models' untilted one.
        let burst = LavaBurst::thrown([0.0, 250.0, 0.0], &mut crate::seed::dice(1));
        let (mut app, [burst, _, _]) = thrown_as(world(|_| 0x40), burst);
        let mut fire = None;
        for _ in 0..40 {
            app.update();
            let mut flames = app.world_mut().query::<(&Flames, &Transform)>();
            if let Some((_, at)) = flames.iter(app.world()).next() {
                fire = Some(at.translation);
                break;
            }
        }
        let fire = fire.expect("it lands and lays its fire");
        let world = app.world();
        let (Some(shown), Some(origin)) =
            (world.get::<Burst>(burst), world.get::<Transform>(burst))
        else {
            panic!("the burst's trail lives on");
        };
        let [x, y, z] = shown.burst.place();
        let landing = origin.translation + iso::flight([x, y]);
        assert_eq!(fire.xz(), landing.xz());
        let off = (fire - origin.translation).xz().length();
        assert!((330.0..375.0).contains(&off), "{off}");
        let untilted = origin.translation + bolt_looks::world([x, y, z]);
        assert!((untilted.xz() - fire.xz()).length() > 30.0);
    }

    #[test]
    fn a_burst_over_ground_walked_on_or_flown_over_lands_and_lays_its_fire() {
        // The ground byte's low nibble 0 walked on, 2 flown over by an arrow.
        for ground in [0x40, 0x42] {
            assert_eq!(
                flown(world(|_| ground)),
                (false, false, false, 1),
                "{ground:#x}"
            );
        }
    }

    #[test]
    fn a_burst_over_a_cell_neither_walked_on_nor_flown_over_ends_with_no_fire() {
        let barred = world(|(x, y)| {
            if (x - VENT.0).abs().max((y - VENT.1).abs()) > 2 {
                0x41
            } else {
                0x40
            }
        });
        assert_eq!(flown(barred), (false, false, false, 0));
    }
}
