//! The look of the banishing circle's runes (#1092; docs/re/effects.md, "The banishing circle's
//! runes"): eight about the Mage for its seconds (`spells`), each `cParticleSystem_groundsymbol`
//! (805, `0x781DC0`), its rune `runeshield<n>` facing the camera laid over by its alpha, its two
//! glows added over it, light bars of `runeshield_gradient` rising above it in a warm colour, and
//! tiny sparks rising (`opensacred_rules::particles::{Rune, rune_colours}`), untinted by the night.

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use opensacred_rules::particles::{self, Rune, rune_colours};
use opensacred_rules::spawning::Rng;

use crate::bolt_looks::world;
use crate::fixed_step::LoadTracked as _;
use crate::frame::Playing;
use crate::fx::{
    Effect, Quads, empty, particle_material, particle_texture, texture_path, whole_material,
};
use crate::game::{AppState, Data};
use crate::{daynight, iso};

/// A rune to make at the place `at`, of its index (0 to 7) and its seconds.
#[derive(Component)]
struct Unmade {
    at: Vec3,
    index: usize,
    seconds: f32,
}

/// A rune: its sparks, its dice, its clock, its lamp, and its parts' meshes: the rune, its first
/// glow, its second, its bar and rays, and its sparks. It ends as its sector leaves the 3 × 3
/// about the hero, as the original's 805, of no system flags, does (`EndsIdle`), and its lamp
/// goes with it ([`Shown::put_out`]); its circle's zone counts on apart (`spells::zones`).
#[derive(Component)]
#[require(crate::sectors::EndsIdle)]
#[component(on_remove = Shown::put_out)]
struct Shown {
    /// Its index among the circle's eight and its place, as it was asked.
    index: usize,
    at: Vec3,
    rune: Rune,
    dice: Rng,
    clock: f32,
    lamp: Entity,
    parts: [Handle<Mesh>; 5],
}

impl Shown {
    /// Puts out the lamp of a rune that goes, at its end or with its sector.
    fn put_out(
        mut world: bevy::ecs::world::DeferredWorld,
        context: bevy::ecs::lifecycle::HookContext,
    ) {
        if let Some(lamp) = world.get::<Shown>(context.entity).map(|rune| rune.lamp) {
            world.commands().entity(lamp).try_despawn();
        }
    }
}

/// A banishing's rune as a save keeps it (#3778): its index, its place, and its look, dice and
/// clock; a load makes it again there, going on as it went.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename = "SavedRune")]
pub struct SavedLook {
    #[serde(with = "crate::saves::fixed::index")]
    index: usize,
    at: Vec3,
    shown: (Rune, Rng, f32),
}

/// The runes in `world` as a save keeps them (#3778).
pub(crate) fn saved(world: &mut World) -> Vec<SavedLook> {
    let mut shown = world.query::<&Shown>();
    shown
        .iter(world)
        .map(|shown| SavedLook {
            index: shown.index,
            at: shown.at,
            shown: (shown.rune.clone(), shown.dice.clone(), shown.clock),
        })
        .collect()
}

/// Makes a loaded save's runes again (#3778).
pub(crate) fn again(world: &mut World, runes: Vec<SavedLook>) {
    for saved in runes {
        world.spawn((
            Unmade {
                at: saved.at,
                index: saved.index,
                seconds: 0.0,
            },
            crate::fx::Resumes(saved.shown),
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// The runes' materials by their index (the rune laid over, its two glows added whole), and the
/// bars' and the sparks', made as they are first asked; none where a texture is missing.
#[derive(Resource, Default)]
struct Materials {
    runes: Vec<Option<[Option<Handle<Effect>>; 3]>>,
    shared: Option<[Option<Handle<Effect>>; 2]>,
}

/// The seed of the runes' `rand()` (**estimate**: any).
const SEED: usize = 0x325;

/// The eight runes of a banishing circle about `centre` for `seconds` (`0x522DE3`): the rune `i`
/// at its angle, 200 off at a whole place (`opensacred_rules::spells::rune_place`), only where a
/// creature may stand, its cell one that may be walked on (`0x636890`, #2052).
pub(crate) fn circle(
    commands: &mut Commands,
    heights: &crate::terrain::Heights,
    (centre, level): (Vec3, crate::terrain::Level),
    seconds: f32,
) {
    for index in 0..8u8 {
        let [x, z] = opensacred_rules::spells::rune_place(centre.xz().into(), index);
        let at = Vec3::new(x, centre.y, z);
        let cell = crate::paths::cell_of(at.x, at.z);
        let Some(ground) = heights
            .standing(at.x, at.z, level)
            .filter(|_| heights.walkable_on(cell, level))
        else {
            continue;
        };
        commands.spawn((
            Unmade {
                at: at.with_y(ground),
                index: usize::from(index),
                seconds,
            },
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// A rune's texture of `name`, repeated along its width where `repeat` (the second ray's).
fn texture(data: &Data, assets: &AssetServer, name: &str, repeat: bool) -> Option<Handle<Image>> {
    if !repeat {
        return particle_texture(&data.0.assets, assets, name);
    }
    let path = texture_path(&data.0.assets, name)?;
    Some(
        assets
            .load_tracked_builder()
            .with_settings(|settings: &mut ImageLoaderSettings| {
                settings.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                    lod_max_clamp: 0.0,
                    address_mode_u: ImageAddressMode::Repeat,
                    ..ImageSamplerDescriptor::linear()
                });
            })
            .load::<Image>(path),
    )
}

/// Makes each rune asked for (`0x7825E0`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources as arguments"
)]
fn make(
    mut commands: Commands,
    unmade: Query<(
        Entity,
        &Unmade,
        Option<&crate::fx::Resumes<(Rune, Rng, f32)>>,
    )>,
    (data, assets, mut made, mut materials, mut meshes): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Materials>,
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
    ),
) {
    for (entity, unmade, resumed) in &unmade {
        commands.entity(entity).despawn();
        let Some(data) = data.as_deref() else {
            continue;
        };
        if made.runes.len() < 8 {
            made.runes.resize(8, None);
        }
        let mut load = |name: String, over: bool| {
            let image = texture(data, &assets, &name, false);
            if image.is_none() {
                warn!("banishing runes: no texture {name}; its part is not drawn");
            }
            image.map(|image| {
                materials.add(if over {
                    particle_material(image, AlphaMode::Blend)
                } else {
                    whole_material(image)
                })
            })
        };
        let n = unmade.index + 1;
        let rune = made.runes[unmade.index]
            .get_or_insert_with(|| {
                [
                    load(format!("runeshield{n}"), true),
                    load(format!("runeshield{n}_glow1"), false),
                    load(format!("runeshield{n}_glow2"), false),
                ]
            })
            .clone();
        let shared = made
            .shared
            .get_or_insert_with(|| {
                let bar = texture(data, &assets, "runeshield_gradient", true)
                    .map(|image| materials.add(whole_material(image)));
                let sparks = particle_texture(&data.0.assets, &assets, "particle_glow03")
                    .map(|image| materials.add(whole_material(image)));
                [bar, sparks]
            })
            .clone();
        let lamp = commands
            .spawn((
                Transform::from_translation(unmade.at.with_y(0.0)),
                daynight::Light(particles::RUNE_LIGHT),
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        let parts: [Handle<Mesh>; 5] = std::array::from_fn(|_| meshes.add(empty()));
        let shown = commands
            .spawn((
                Transform::from_translation(unmade.at),
                Visibility::default(),
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        let [rune_over, glow1, glow2] = rune;
        let [bar, sparks] = shared;
        for (mesh, material) in parts.iter().zip([rune_over, glow1, glow2, bar, sparks]) {
            if let Some(material) = material {
                commands.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                    RenderLayers::layer(iso::UNTINTED),
                    ChildOf(shown),
                ));
            }
        }
        let index = usize::try_from(shown.index_u32()).unwrap_or(0);
        // A loaded rune goes on as it went (#3778).
        let (rune, dice, clock) = match resumed {
            Some(crate::fx::Resumes(shown)) => shown.clone(),
            None => (
                Rune::new(unmade.seconds),
                crate::seed::dice(SEED ^ index),
                0.0,
            ),
        };
        commands.entity(shown).insert(Shown {
            index: unmade.index,
            at: unmade.at,
            rune,
            dice,
            clock,
            lamp,
            parts,
        });
    }
}

/// A quad facing the camera of `[left, right, bottom, top]` in the screen's right and up, the
/// texture's width `across` times across it, in `colour`.
fn facing(quads: &mut Quads, [left, right, bottom, top]: [f32; 4], across: f32, colour: [f32; 4]) {
    let s = iso::MODEL_SCALE;
    let (r, u) = (iso::right() * s, iso::up() * s);
    let at = |x: f32, y: f32| r * x + u * y;
    quads.push_corners(
        [
            at(left, bottom),
            at(right, bottom),
            at(right, top),
            at(left, top),
        ],
        [
            Vec2::new(0.0, 1.0),
            Vec2::new(across, 1.0),
            Vec2::new(across, 0.0),
            Vec2::ZERO,
        ],
        colour,
    );
}

/// Runs each rune a frame on (`0x781D60`, `0x781DC0`); past its seconds it goes, its lamp with it
/// ([`Shown::put_out`]).
fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut shown: Query<(Entity, &mut Shown, &GlobalTransform)>,
    mut meshes: ResMut<Assets<Mesh>>,
    orders: crate::fx::Orders,
) {
    let dt = time.delta_secs().min(0.1);
    for (entity, mut rune, at) in &mut shown {
        let rune = &mut *rune;
        rune.clock += dt;
        rune.rune.update(dt, &mut rune.dice);
        if rune.rune.done() {
            commands.entity(entity).despawn();
            continue;
        }
        let (grey, bar, rays) = rune_colours(rune.clock);
        let mut quads: [Quads; 5] = std::array::from_fn(|_| Quads::default());
        facing(&mut quads[0], particles::RUNE_QUAD, 1.0, [1.0; 4]);
        facing(&mut quads[1], particles::RUNE_QUAD, 1.0, grey);
        facing(&mut quads[2], particles::RUNE_QUAD, 1.0, [1.0; 4]);
        facing(&mut quads[3], particles::RUNE_BAR, 1.0, bar);
        for ((sides, across), colour) in particles::RUNE_RAYS.iter().zip(rays) {
            facing(&mut quads[3], *sides, *across, colour);
        }
        for spark in &rune.rune.sparks.particles {
            quads[4].push(
                world(spark.place),
                spark.size * iso::MODEL_SCALE,
                0.0,
                (Vec2::ZERO, 1.0),
                particles::RUNE_SPARK_COLOUR,
            );
        }
        // At its object's place in the order, as the original draws the system (#2188).
        let origin = at.translation();
        let order = orders.at(origin);
        for (handle, mut part) in rune.parts.iter().zip(quads) {
            if let Some(mut mesh) = meshes.get_mut(handle) {
                part.in_order(order, origin);
                part.into_mesh(&mut mesh);
            }
        }
    }
}

/// The banishing circle's runes.
pub struct BanishingRunesPlugin;

impl Plugin for BanishingRunesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Materials>().add_systems(
            Update,
            (make, run)
                .chain()
                .in_set(Playing)
                .run_if(in_state(AppState::InGame)),
        );
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    use opensacred_data::world::{Cell, SIDE, Sector, Sprites};

    use super::*;
    use crate::fx::tests::{centre, looks_app, quads_of, tick};

    /// The game's data of no assets, every texture missing.
    fn data() -> Data {
        Data(Arc::new(crate::sectors::Shared {
            assets: PathBuf::from("no assets"),
            world: opensacred_data::world::World {
                sectors: Vec::new(),
                sheets: Vec::new(),
                atlases: Vec::new(),
                assembled_from: Vec::new(),
            },
            sprites: Sprites {
                sprites: Vec::new(),
            },
            tables: crate::tables::Tables::new(Path::new("no assets")),
            shadows: None,
        }))
    }

    /// An app of the runes.
    fn runes() -> App {
        let mut app = looks_app();
        app.init_resource::<Materials>().insert_resource(data());
        app
    }

    /// A rune's state: its entity, its place, its index, its look, dice and clock, its lamp and
    /// its parts.
    type Standing = (
        Entity,
        Vec3,
        usize,
        Rune,
        Rng,
        f32,
        Entity,
        [Handle<Mesh>; 5],
    );

    /// The runes of `world`.
    fn standing(world: &mut World) -> Vec<Standing> {
        world
            .query::<(Entity, &Shown, &Transform)>()
            .iter(world)
            .map(|(entity, shown, at)| {
                (
                    entity,
                    at.translation,
                    shown.index,
                    shown.rune.clone(),
                    shown.dice.clone(),
                    shown.clock,
                    shown.lamp,
                    shown.parts.clone(),
                )
            })
            .collect()
    }

    /// The lamps of `world`: their radii and places.
    fn lamps(world: &mut World) -> Vec<(f32, Vec3)> {
        world
            .query::<(&daynight::Light, &Transform)>()
            .iter(world)
            .map(|(light, at)| (light.0, at.translation))
            .collect()
    }

    #[test]
    fn a_banishing_circle_lays_its_eight_runes_200_off_only_where_a_creature_may_stand() {
        // docs/re/effects.md, "The banishing circle's runes" (`0x522DE3`): the rune `i` at the
        // angle `i·π/4 + π − 0.5`, 200 off, on the ground where a creature may stand
        // (`0x636890`, `0x449950`).
        let middle = Vec3::new(1_500.0, 0.0, 1_600.0);
        let places: Vec<Vec3> = (0..8_u8)
            .map(|index| {
                let [x, z] = opensacred_rules::spells::rune_place(middle.xz().into(), index);
                Vec3::new(x, 0.0, z)
            })
            .collect();
        // The ground raised, the cell of the third rune a wall's.
        let cell = Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [2; 4],
            offsets: [0; 2],
            flags: 0,
            ground: 0x40,
        };
        let mut cells = vec![cell; SIDE * SIDE];
        let (cx, cz) = crate::paths::cell_of(places[2].x, places[2].z);
        let wall = usize::try_from(cz).unwrap() * SIDE + usize::try_from(cx).unwrap();
        cells[wall].ground = 0x41;
        let mut heights = crate::terrain::Heights::default();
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
        let mut world = World::new();
        let mut commands = world.commands();
        circle(&mut commands, &heights, (middle, None), 7.5);
        world.flush();
        let mut runes: Vec<(usize, Vec3, f32)> = world
            .query::<&Unmade>()
            .iter(&world)
            .map(|rune| (rune.index, rune.at, rune.seconds))
            .collect();
        runes.sort_by_key(|&(index, ..)| index);
        let expected: Vec<(usize, Vec3, f32)> = places
            .iter()
            .enumerate()
            .filter(|&(index, _)| index != 2)
            .map(|(index, at)| {
                let ground = heights.standing(at.x, at.z, None).unwrap();
                (index, at.with_y(ground), 7.5)
            })
            .collect();
        assert_eq!(runes, expected);
        assert!(expected.iter().all(|&(_, at, _)| at.y > 0.0));
        for (_, at, _) in &expected {
            let off = (at.xz() - middle.xz()).length();
            assert!((199.0..=201.5).contains(&off), "{off}");
        }
    }

    #[test]
    fn a_rune_lit_50_pulses_its_glow_and_bars_and_goes_with_its_lamp_past_its_seconds() {
        // docs/re/effects.md, "The banishing circle's runes" (`0x7825E0`, `0x781D60`,
        // `0x781DC0`): its light 50; facing the camera its rune 64 across and 32 high, white, its
        // first glow in its grey, its second white, its bar and its three rays in their warm
        // colours, its sparks in (128, 64, 0); past its seconds it ends.
        let mut app = runes();
        let world = app.world_mut();
        let at = Vec3::new(700.0, 12.0, 500.0);
        world.spawn(Unmade {
            at,
            index: 3,
            seconds: 0.45,
        });
        world.run_system_cached(make).unwrap();
        assert_eq!(world.query::<&Unmade>().iter(world).count(), 0);
        let [(rune, place, index, look, _, clock, lamp, parts)] =
            standing(world).try_into().unwrap();
        assert_eq!((place, index, look, clock), (at, 3, Rune::new(0.45), 0.0));
        assert_eq!(lamps(world), [(particles::RUNE_LIGHT, at.with_y(0.0))]);
        let s = iso::MODEL_SCALE;
        let facing = |x: f32, y: f32| (iso::right() * x + iso::up() * y) * s;
        for frame in 1..=7_u8 {
            tick(world, 0.1);
            world.run_system_cached(run).unwrap();
            if frame >= 5 {
                // Its sparks' clock past its 0.45 s.
                assert!(world.get_entity(rune).is_err() && world.get_entity(lamp).is_err());
                assert!(lamps(world).is_empty());
                continue;
            }
            let [(_, _, _, look, _, clock, ..)] = standing(world).try_into().unwrap();
            assert!((clock - 0.1 * f32::from(frame)).abs() < 1e-5);
            let (grey, bar, rays) = rune_colours(clock);
            let [over, glow1, glow2, bars, sparks] =
                parts.each_ref().map(|part| quads_of(world, part));
            for (part, colour) in [(over, [1.0; 4]), (glow1, grey), (glow2, [1.0; 4])] {
                let [(corners, colours)] = part.try_into().unwrap();
                assert_eq!(colours, [colour; 4]);
                assert!(corners[0].distance(facing(-32.0, -16.0)) < 1e-3);
                assert!(corners[2].distance(facing(32.0, 16.0)) < 1e-3);
            }
            assert_eq!(bars.len(), 4);
            assert_eq!(
                bars.iter().map(|(_, c)| c[0]).collect::<Vec<_>>(),
                [bar, rays[0], rays[1], rays[2]]
            );
            let tops: Vec<Vec3> = bars.iter().map(|(corners, _)| corners[2]).collect();
            assert!(tops[0].distance(facing(6.0, 64.0)) < 1e-3);
            assert!(tops[1].distance(facing(8.0, 48.0)) < 1e-3);
            assert!(tops[3].distance(facing(8.0, 64.0)) < 1e-3);
            assert_eq!(sparks.len(), look.sparks.particles.len());
            assert!(!sparks.is_empty());
            for (corners, colours) in &sparks {
                assert_eq!(*colours, [particles::RUNE_SPARK_COLOUR; 4]);
                // Within 6 of its place along x and y, rising.
                let spark = centre(corners);
                assert!(spark.xz().length() < 9.0 * s && spark.y > -1e-3, "{spark}");
            }
        }
    }

    #[test]
    fn a_rune_ends_with_its_sector_and_its_lamp_with_it() {
        // docs/re/spawning.md, "The sectors' functions": the rune 805, of no system flags, goes
        // as its sector leaves the 3 × 3 about the hero (`sectors::end_idle`), its light with it.
        let mut app = runes();
        let world = app.world_mut();
        world.spawn(Unmade {
            at: Vec3::new(700.0, 12.0, 500.0),
            index: 3,
            seconds: 5.0,
        });
        world.run_system_cached(make).unwrap();
        let [(rune, _, _, _, _, _, lamp, _)] = standing(world).try_into().unwrap();
        assert!(world.get::<crate::sectors::EndsIdle>(rune).is_some());
        world.despawn(rune);
        world.flush();
        assert!(world.get_entity(lamp).is_err());
        assert!(lamps(world).is_empty());
    }

    #[test]
    fn a_rune_saved_goes_on_where_it_stood_as_it_went() {
        // #3778: its index, its place, and its look, dice and clock.
        let mut app = runes();
        let world = app.world_mut();
        let at = Vec3::new(700.0, 12.0, 500.0);
        world.spawn(Unmade {
            at,
            index: 6,
            seconds: 3.0,
        });
        world.run_system_cached(make).unwrap();
        for _ in 0..4 {
            tick(world, 0.1);
            world.run_system_cached(run).unwrap();
        }
        let before: Vec<(Vec3, usize, Rune, Rng, f32)> = standing(world)
            .into_iter()
            .map(|(_, at, index, rune, dice, clock, ..)| (at, index, rune, dice, clock))
            .collect();
        let runes = saved(world);
        let text = crate::saves::text_of(&runes).unwrap();
        let runes: Vec<SavedLook> = ron::from_str(&text).unwrap();
        let mut loaded = self::runes();
        let world = loaded.world_mut();
        again(world, runes);
        world.run_system_cached(make).unwrap();
        let again: Vec<(Vec3, usize, Rune, Rng, f32)> = standing(world)
            .into_iter()
            .map(|(_, at, index, rune, dice, clock, ..)| (at, index, rune, dice, clock))
            .collect();
        assert_eq!(again, before);
        assert_eq!(lamps(world), [(particles::RUNE_LIGHT, at.with_y(0.0))]);
    }
}
