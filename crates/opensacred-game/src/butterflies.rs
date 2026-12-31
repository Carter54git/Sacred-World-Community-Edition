//! The butterflies (#1073; docs/re/effects.md, "The butterflies", docs/re/weather.md): as a sector
//! of the butterflies' weather entries comes in, [`SWARMS`] swarms an entry at walkable places at
//! random (the event of kind 10), each of the rules' [`opensacred_rules::butterflies::Swarm`]; a
//! swarm wanders along its way in the effects' frame (`iso::flight`), turning by its own rate and
//! turning back from a cell of a kind that stops it or that neither a walker nor an arrow passes,
//! so that it flies over a cliff's edge and the water an arrow flies over (#3053), its butterflies
//! fluttering about a point above it (`cParticleSystem_butterfly`, `0x79B020`, the system's flag
//! `0x8000`). By day they are drawn as billboards of `PARTICLE_BUTTERFLY01` playing its wing beats
//! over their looping life, each its own colour, opaque at every life; by night as fireflies,
//! glows of `PARTICLE_GLOW03` tinted by the night's level; both at dusk and dawn (`0x79B3E0`). They
//! go with their sector. Each swarm lies at its place in the original's order of drawing as it
//! wanders (`fx::Orders::at`, #2220).

use bevy::prelude::*;
use opensacred_rules::butterflies::{Fly, SWARMS};
use opensacred_rules::particles;
use opensacred_rules::spawning::Rng;

use crate::daynight::{self, Clock};
use crate::frame::{Playing, Unpaused};
use crate::fx::{Orders, Quads, empty, particle_material, particle_texture};
use crate::game::{AppState, Data};
use crate::sectors::Streamer;
use crate::terrain::Heights;
use crate::weather::Weather;
use crate::{iso, paths};

/// The tries for a walkable place of a swarm in its sector (**estimate**).
const TRIES: u32 = 40;
/// A butterfly's size, in the models' units (the start's block, at `0x79B7CF`).
const SIZE: f32 = 4.0;
/// The night's level below which the butterflies show (the draw's, at `0x79B420`).
const DAY_BELOW: f64 = 240.0;
/// The night's level above which the fireflies show (the draw's, at `0x79B4C3`).
const NIGHT_ABOVE: f64 = 16.0;
/// The half side of a glowing swarm's glow at its first butterfly, in the models' units (the
/// draw's, at `0x79B4A7`).
const SWARM_GLOW: f32 = 7.5;
/// A firefly's half side, in the models' units (the draw's, at `0x79B53E`).
const FIREFLY: f32 = 5.0;
/// The frames a side of the wings' square atlas (the draw's grid, at `0x79B440`–`0x79B443`).
const GRID: u8 = 8;
/// The seed of the butterflies' `rand()` (**estimate**: any).
const SEED: usize = 0x369;

/// A swarm, at its entity's place: its rules' swarm, and its meshes of the butterflies and of the
/// glows.
#[derive(Component)]
struct Swarm {
    swarm: opensacred_rules::butterflies::Swarm,
    meshes: [Handle<Mesh>; 2],
}

/// The swarms' materials and dice, and the sectors whose swarms are made.
#[derive(Resource)]
struct Butterflies {
    wings: Option<Handle<crate::fx::Effect>>,
    glow: Option<Handle<crate::fx::Effect>>,
    dice: Rng,
    made: Vec<(u32, u32)>,
}

fn begin(
    mut commands: Commands,
    data: Option<Res<Data>>,
    assets: Res<AssetServer>,
    mut materials: ResMut<Assets<crate::fx::Effect>>,
) {
    let mut material = |name: &str, alpha_mode| {
        let data = data.as_ref()?;
        let image = particle_texture(&data.0.assets, &assets, name)?;
        Some(materials.add(particle_material(image, alpha_mode)))
    };
    let wings = material("particle_butterfly01", AlphaMode::Blend);
    let glow = material("particle_glow03", AlphaMode::Add);
    commands.insert_resource(Butterflies {
        wings,
        glow,
        dice: crate::seed::dice(SEED),
        made: Vec::new(),
    });
}

/// Makes the swarms of each sector that has come in, and forgets the sectors gone.
fn make(
    mut commands: Commands,
    mut butterflies: ResMut<Butterflies>,
    mut streamer: Option<ResMut<Streamer>>,
    weather: Option<Res<Weather>>,
    heights: Res<Heights>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let (Some(streamer), Some(weather)) = (streamer.as_mut(), weather) else {
        return;
    };
    let loaded: Vec<(u32, u32)> = streamer.sectors().collect();
    butterflies.made.retain(|at| loaded.contains(at));
    let side = u32::try_from(opensacred_data::world::SIDE).unwrap_or(64);
    for at in loaded {
        if butterflies.made.contains(&at) {
            continue;
        }
        butterflies.made.push(at);
        let entries = weather.butterflies(at);
        for _ in 0..entries * SWARMS {
            let butterflies = &mut *butterflies;
            let mut place = None;
            for _ in 0..TRIES {
                let cell = (
                    at.0 * side + butterflies.dice.below(side),
                    at.1 * side + butterflies.dice.below(side),
                );
                let (Ok(cx), Ok(cy)) = (i32::try_from(cell.0), i32::try_from(cell.1)) else {
                    continue;
                };
                if heights.walkable((cx, cy)) {
                    place = Some(iso::ground(
                        f32::from(u16::try_from(cell.0).unwrap_or(0)) + 0.5,
                        f32::from(u16::try_from(cell.1).unwrap_or(0)) + 0.5,
                    ));
                    break;
                }
            }
            let Some(mut place) = place else {
                continue;
            };
            place.y = heights.standing(place.x, place.z, None).unwrap_or(0.0);
            let swarm = opensacred_rules::butterflies::Swarm::new(&mut butterflies.dice);
            let count = swarm.flies.len();
            let wings = meshes.add(empty());
            let glows = meshes.add(empty());
            let mut swarm = commands.spawn((
                Swarm {
                    swarm,
                    meshes: [wings.clone(), glows.clone()],
                },
                Transform::from_translation(place),
                Visibility::default(),
            ));
            swarm.with_children(|layers| {
                for (mesh, material) in [
                    (wings, butterflies.wings.clone()),
                    (glows, butterflies.glow.clone()),
                ] {
                    if let Some(material) = material {
                        layers.spawn((
                            Mesh3d(mesh),
                            MeshMaterial3d(material),
                            Transform::default(),
                            bevy::camera::visibility::NoFrustumCulling,
                            // Untinted by the night: the wings' draw flags `0x20` take each
                            // butterfly's own colour, which no tint touches (#1191).
                            bevy::camera::visibility::RenderLayers::layer(crate::iso::UNTINTED),
                        ));
                    }
                }
            });
            let swarm = swarm.id();
            let (cx, cy) = paths::cell_of(place.x, place.z);
            debug!("butterflies: a swarm of {count} in {at:?} at {cx},{cy}");
            streamer.adopt(&mut commands, at, swarm);
        }
    }
}

/// Moves each swarm and its butterflies a frame on (`0x5A8885`, `0x79B020`).
fn wander(
    time: Res<Time>,
    mut butterflies: ResMut<Butterflies>,
    heights: Res<Heights>,
    mut swarms: Query<(&mut Swarm, &mut Transform)>,
) {
    let dt = time.delta_secs().min(0.1);
    for (mut swarm, mut transform) in &mut swarms {
        let swarm = &mut swarm.swarm;
        // Its step in the effects' frame, taken to the ground (`0x5AA330`); a cell that stops it
        // (`0x636D70`) or that may not be walked on unless an arrow flies over it (`0x636D20`)
        // turns it back.
        let next = transform.translation + iso::flight(swarm.way.map(|v| v * swarm.speed * dt));
        let cell = paths::cell_of(next.x, next.z);
        if heights.flies_through(cell, None) {
            transform.translation = next;
            if let Some(y) = heights.standing(next.x, next.z, None) {
                transform.translation.y = y;
            }
        } else {
            (swarm.way, swarm.turn) = particles::bounced(swarm.way, &mut butterflies.dice);
        }
        swarm.way = particles::wandered(swarm.way, swarm.turn, dt);
        for fly in &mut swarm.flies {
            fly.update(dt, &mut butterflies.dice);
        }
    }
}

/// Lays each swarm's butterflies and glows out by the night's level (`0x79B3E0`), at its place in
/// the order (#2220).
fn draw(
    clock: Option<Res<Clock>>,
    swarms: Query<(&Swarm, &Transform)>,
    (mut meshes, orders): (ResMut<Assets<Mesh>>, Orders),
) {
    let night = clock.map_or(0.0, |clock| daynight::level(clock.minutes()));
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the night's level, 0 to 255"
    )]
    let n = (night / 255.0) as f32;
    for (swarm, at) in &swarms {
        let mut wings = Quads::default();
        let mut glows = Quads::default();
        // The models' frame, its third coordinate up, at the world's scale.
        let place = |fly: &Fly| crate::bolt_looks::world(fly.offset);
        let swarm_glow = swarm.swarm.glow;
        let flies = &swarm.swarm.flies;
        if night < DAY_BELOW {
            for fly in flies {
                // Its wing beat, a frame of the grid by its age.
                let frame = opensacred_rules::particles::age_frame(fly.life, GRID);
                let corner =
                    Vec2::new(f32::from(frame % GRID), f32::from(frame / GRID)) / f32::from(GRID);
                let [r, g, b] = fly.colour;
                wings.push(
                    place(fly),
                    SIZE * iso::MODEL_SCALE,
                    0.0,
                    (corner, 1.0 / f32::from(GRID)),
                    // Opaque at every life: the block's colour word holds the alpha `0xFF`
                    // (`0x79B7F5`; docs/re/effects.md, "The billboards", #4246).
                    [r, g, b, 1.0],
                );
            }
            if swarm_glow && let Some(first) = flies.first() {
                let [r, g, b] = first.colour;
                glows.push(
                    place(first),
                    SWARM_GLOW * iso::MODEL_SCALE,
                    0.0,
                    (Vec2::ZERO, 1.0),
                    [r, g, b, 1.0],
                );
            }
        }
        if night > NIGHT_ABOVE {
            for fly in flies {
                glows.push(
                    place(fly),
                    FIREFLY * iso::MODEL_SCALE,
                    0.0,
                    (Vec2::ZERO, 1.0),
                    [n, n, n / 2.0, 1.0],
                );
            }
        }
        let order = orders.at(at.translation);
        for (mesh, mut quads) in swarm.meshes.iter().zip([wings, glows]) {
            if let Some(mut mesh) = meshes.get_mut(mesh) {
                quads.in_order(order, at.translation);
                quads.into_mesh(&mut mesh);
            }
        }
    }
}

fn end(mut commands: Commands) {
    commands.remove_resource::<Butterflies>();
}

/// The butterflies and the fireflies.
pub struct ButterfliesPlugin;

impl Plugin for ButterfliesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), begin)
            .add_systems(OnExit(AppState::InGame), end)
            .add_systems(
                Update,
                (make, wander, draw)
                    .chain()
                    .run_if(resource_exists::<Butterflies>)
                    .in_set(Playing)
                    .in_set(Unpaused),
            );
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::time::Duration;

    use bevy::ecs::system::RunSystemOnce;
    use bevy::mesh::VertexAttributeValues;
    use bevy::time::TimeUpdateStrategy;
    use opensacred_data::world::{
        Cell, SIDE, Sector, SectorEntry, SectorWeather, Sprites, WeatherKind,
    };

    use super::*;

    /// Sector (0, 0) of flat ground, each cell's ground byte that `ground` gives for it.
    fn heights(ground: impl Fn((usize, usize)) -> u8) -> Heights {
        let cells = (0..SIDE * SIDE)
            .map(|k| Cell {
                tile: 0,
                overlays: Vec::new(),
                heights: [0; 4],
                light: [255; 4],
                heights2: [0; 4],
                offsets: [0; 2],
                flags: 0,
                ground: ground((k % SIDE, k / SIDE)),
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

    /// The swarms' resource, of no texture.
    fn butterflies() -> Butterflies {
        Butterflies {
            wings: None,
            glow: None,
            dice: crate::seed::dice(SEED),
            made: Vec::new(),
        }
    }

    /// The quads of the mesh `mesh`, each its centre and its first vertex's colour, the one quad
    /// of no size that an empty mesh holds left out.
    fn quads(world: &World, mesh: &Handle<Mesh>) -> Vec<(Vec3, [f32; 4])> {
        let mesh = world.resource::<Assets<Mesh>>().get(mesh).unwrap();
        let (
            Some(VertexAttributeValues::Float32x3(positions)),
            Some(VertexAttributeValues::Float32x4(colours)),
        ) = (
            mesh.attribute(Mesh::ATTRIBUTE_POSITION),
            mesh.attribute(Mesh::ATTRIBUTE_COLOR),
        )
        else {
            panic!("a mesh of no quads");
        };
        positions
            .chunks(4)
            .zip(colours.chunks(4))
            .filter(|(corners, _)| corners.iter().any(|corner| corner != &corners[0]))
            .map(|(corners, colours)| {
                let centre = corners.iter().map(|&p| Vec3::from_array(p)).sum::<Vec3>() / 4.0;
                (centre, colours[0])
            })
            .collect()
    }

    #[test]
    fn a_sector_of_the_butterflies_weather_lays_ten_swarms_an_entry_at_walkable_cells_once() {
        // The weather's event of kind 10 (docs/re/effects.md, "Who makes them", "The
        // butterflies"; docs/re/weather.md): ten swarms of 3 to 6 an entry of the butterflies of
        // its sector, each at a walkable cell of it, on the ground there; adopted by the sector,
        // and not made again while it stays.
        let entry = |kind| SectorWeather {
            kind,
            off: [0; 2],
            on: [0; 2],
            intensity: [0; 2],
        };
        let map = opensacred_data::world::World {
            sectors: vec![SectorEntry {
                x: 0,
                y: 0,
                id: 1,
                file: String::new(),
                music: 0,
                area: 0,
                dungeon: false,
                weather: vec![
                    entry(WeatherKind::Butterflies),
                    entry(WeatherKind::Rain),
                    entry(WeatherKind::Butterflies),
                ],
                nature: 0,
                reach: None,
            }],
            sheets: Vec::new(),
            atlases: Vec::new(),
            assembled_from: Vec::new(),
        };
        let weather = Weather::new(&map);
        let mut streamer = Streamer::empty(Arc::new(crate::sectors::Shared {
            assets: PathBuf::new(),
            world: map,
            sprites: Sprites {
                sprites: Vec::new(),
            },
            tables: crate::tables::Tables::new(&PathBuf::new()),
            shadows: None,
        }));
        let mut world = World::new();
        // Its sector and the one beside it, of no weather, in.
        let grounds = [(0, 0), (1, 0)].map(|at| {
            streamer.mark_loaded(at);
            let ground = world.spawn_empty().id();
            streamer.adopt(&mut world.commands(), at, ground);
            ground
        });
        world.flush();
        world.insert_resource(streamer);
        world.insert_resource(weather);
        // Its cells walkable in its right half alone.
        world.insert_resource(heights(|(x, _)| if x < 32 { 0x41 } else { 0x40 }));
        world.insert_resource(butterflies());
        world.init_resource::<Assets<Mesh>>();
        world.run_system_once(make).unwrap();
        let swarms = |world: &mut World| {
            world
                .query_filtered::<(&Swarm, &Transform), With<crate::sectors::InSector>>()
                .iter(world)
                .map(|(swarm, at)| (swarm.swarm.flies.len(), at.translation))
                .collect::<Vec<_>>()
        };
        let made = swarms(&mut world);
        assert_eq!(made.len(), 20);
        for (flies, at) in made {
            assert!((3..=6).contains(&flies));
            let (cx, cy) = paths::cell_of(at.x, at.z);
            assert!((32..64).contains(&cx) && (0..64).contains(&cy), "{cx},{cy}");
            assert_eq!(at.y, 0.0);
        }
        world.run_system_once(make).unwrap();
        assert_eq!(swarms(&mut world).len(), 20);
        assert!(
            grounds
                .iter()
                .all(|&ground| world.get_entity(ground).is_ok())
        );
    }

    #[test]
    fn a_swarm_wanders_at_its_speed_and_turns_back_from_a_cell_that_stops_its_flight() {
        // `0x5A8885`, `0x636D70`, `0x636D20` (docs/re/effects.md, "The butterflies"): it moves by
        // its speed along its way in the effects' frame; where the next cell is of a low nibble
        // that stops it (3, 5 to 10) or neither a walker nor an arrow passes, it stays where it
        // was and its way turns back; a cell of the nibble 2, an arrow's, it flies over.
        let start = iso::ground(30.5, 20.5);
        let way = iso::in_flight(iso::ground(31.5, 20.5) - start);
        let length = way[0].hypot(way[1]);
        let way = way.map(|v| v / length);
        for (ground, passes) in [
            (0x40, true),
            (0x42, true),
            (0x41, false),
            (0x43, false),
            (0x46, false),
            (0x4A, false),
        ] {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                    100,
                )))
                .insert_resource(heights(|(x, _)| if x > 32 { ground } else { 0x40 }))
                .insert_resource(butterflies())
                .add_systems(Update, wander);
            let mut swarm = opensacred_rules::butterflies::Swarm::new(&mut crate::seed::dice(1));
            (swarm.way, swarm.turn, swarm.speed) = (way, 0.0, 30.0);
            let swarm = app
                .world_mut()
                .spawn((
                    Swarm {
                        swarm,
                        meshes: [Handle::default(), Handle::default()],
                    },
                    Transform::from_translation(start),
                ))
                .id();
            // Its first frame of no time, its second a tenth of a second at 30 units a second.
            app.update();
            app.update();
            let at = app.world().get::<Transform>(swarm).unwrap().translation;
            let step = iso::flight(way.map(|v| v * 30.0 * 0.1));
            assert!((at - start - step).length() < 1e-3, "{at}");
            let mut last = at;
            let (mut crossed, mut bounced) = (false, false);
            for _ in 0..200 {
                app.update();
                let now = app.world().get::<Transform>(swarm).unwrap().translation;
                let heading = app.world().get::<Swarm>(swarm).unwrap().swarm.way;
                if paths::cell_of(now.x, now.z).0 > 32 {
                    crossed = true;
                    break;
                }
                if heading[0] * way[0] + heading[1] * way[1] < 0.0 {
                    assert_eq!(now, last, "{ground:#x}");
                    bounced = true;
                    break;
                }
                last = now;
            }
            assert_eq!((crossed, bounced), (passes, !passes), "{ground:#x}");
        }
    }

    #[test]
    fn the_butterflies_show_by_day_the_fireflies_by_night_and_both_at_dusk() {
        // The draw `0x79B3E0` (docs/re/effects.md, "The butterflies"): below the night's level 240
        // each butterfly its own colour, opaque, and a glowing swarm's glow at its first; above 16
        // a firefly at each in the colour `(N, N, N/2)`.
        for (clock, night, wings, fireflies) in [
            (crate::daynight::Clock::at(12, 0), 0.0, true, false),
            (crate::daynight::Clock::at(0, 0), 255.0, false, true),
            (crate::daynight::Clock::at(21, 0), 85.0, true, true),
        ] {
            assert_eq!(crate::daynight::level(clock.minutes()), f64::from(night));
            let n = night / 255.0;
            let mut world = World::new();
            world.insert_resource(clock);
            world.init_resource::<Assets<Mesh>>();
            world.init_resource::<Assets<bevy::render::storage::ShaderBuffer>>();
            world.init_resource::<crate::models::Anchors>();
            let meshes: [Handle<Mesh>; 2] =
                std::array::from_fn(|_| world.resource_mut::<Assets<Mesh>>().add(empty()));
            let mut swarm = opensacred_rules::butterflies::Swarm::new(&mut crate::seed::dice(2));
            swarm.glow = true;
            let flies = swarm.flies.clone();
            world.spawn((
                Swarm {
                    swarm,
                    meshes: meshes.clone(),
                },
                Transform::default(),
            ));
            world.run_system_once(draw).unwrap();
            let [shown, glows] = meshes.each_ref().map(|mesh| quads(&world, mesh));
            let colours: Vec<[f32; 4]> = shown.iter().map(|&(_, colour)| colour).collect();
            let expected: Vec<[f32; 4]> = if wings {
                flies
                    .iter()
                    .map(|fly| {
                        let [r, g, b] = fly.colour;
                        [r, g, b, 1.0]
                    })
                    .collect()
            } else {
                Vec::new()
            };
            assert_eq!(colours, expected, "{night}");
            let mut lit: Vec<[f32; 4]> = Vec::new();
            if wings {
                let [r, g, b] = flies[0].colour;
                lit.push([r, g, b, 1.0]);
            }
            if fireflies {
                lit.extend(flies.iter().map(|_| [n, n, n / 2.0, 1.0]));
            }
            let glowing: Vec<[f32; 4]> = glows.iter().map(|&(_, colour)| colour).collect();
            assert_eq!(glowing.len(), lit.len(), "{night}");
            for (got, want) in glowing.iter().zip(&lit) {
                assert!(
                    got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-5),
                    "{night}"
                );
            }
        }
    }
}
