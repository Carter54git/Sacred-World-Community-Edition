//! The look of the Daemon's ring of poison 1101 (#1092; docs/re/effects.md, "The ring of poison"):
//! where she makes it, `cParticleSystem_ringofpoison` lies for 3 s (1008, `0x7AF550`): its burst of
//! sparks (`opensacred_rules::particles::ring_sparks`, by `puffs`) and a screen's quake of 30 at
//! its start, its green ring spreading over the ground for 0.75 s (`poison_ring`), its two twirls
//! turning on the ground and shrinking (`poison_twirls`), both added whole and untinted by the
//! night, and its light of 200 at it. The blast of her charge 1091 (1168, `FX_KAMIKAZE`,
//! "The Daemon's blast") is the same but for its ring's reach and its blue-white colours
//! (`blast_ring`, `blast_sparks`, `BLAST_TWIRL_COLOUR`). A ring made on a building's floor lies
//! on that floor's layer (docs/re/effects.md, "Where in the frame").

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::prelude::*;
use opensacred_rules::particles::{self, poison_ring, poison_twirls};

use crate::buildings::Layered;
use crate::frame::Playing;
use crate::fx::{Effect, Quads, empty, particle_texture, whole_material};
use crate::game::{AppState, Data};
use crate::{daynight, iso};

/// A ring: its kind, its clock, its place on the ground, its lamp, its parts' meshes, the
/// ring's and the twirls', and its layer of a building's floor, none for the ground's.
#[derive(Component)]
struct Ring {
    kind: Kind,
    clock: f32,
    place: Vec3,
    lamp: Entity,
    parts: [Handle<Mesh>; 2],
    layered: Option<Layered>,
}

/// The ring's and the twirls' materials, made as the first ring is; none where a texture is
/// missing.
#[derive(Resource, Default)]
struct Materials(Option<[Option<Handle<Effect>>; 2]>);

/// A ring to make at the place on the ground `at` (`making`, `blast`), of its kind, by a caster on
/// `level`.
#[derive(Message)]
pub struct Made {
    pub at: Vec3,
    pub kind: Kind,
    pub level: crate::terrain::Level,
}

/// A ring's kind: the ring of poison 1008, or the blast 1168 of its reach a second.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename = "PoisonRingKind")]
pub enum Kind {
    Poison,
    Blast(f32),
}

/// The rings' dice of their sparks.
#[derive(Resource)]
struct Rolls(opensacred_rules::spawning::Rng);

impl Default for Rolls {
    fn default() -> Self {
        Self(crate::seed::dice(0x3F0))
    }
}

/// Makes each ring asked for: its sparks, its quake, its lamp and its parts (`0x7AF840`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources as arguments"
)]
fn make(
    mut commands: Commands,
    mut made: MessageReader<Made>,
    (mut rolls, heights): (ResMut<Rolls>, Option<Res<crate::terrain::Heights>>),
    (data, assets, mut made_materials, mut materials, mut meshes): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Materials>,
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
    ),
) {
    for &Made { at, kind, level } in made.read() {
        let layered = heights
            .as_deref()
            .and_then(|heights| crate::buildings::layer_at(heights, at, level));
        let parts_materials = ring_materials(
            &mut made_materials,
            data.as_deref(),
            &assets,
            &mut materials,
        );
        let sparks = match kind {
            Kind::Poison => particles::ring_sparks(&mut rolls.0),
            Kind::Blast(_) => particles::blast_sparks(&mut rolls.0),
        };
        crate::puffs::spawn(&mut commands, sparks, at, crate::puffs::On::Level(level));
        // The charge's blast's quake alone as she lands (docs/decisions/weather.md, "Daemon's
        // charge lands with its blast's quake alone").
        commands.queue(|world: &mut World| {
            if let Some(mut weather) = world.get_resource_mut::<crate::weather::Weather>() {
                weather.set(opensacred_rules::weather::Event::Quake(
                    particles::POISON_RING_QUAKE,
                ));
            }
        });
        spawn_ring(
            &mut commands,
            (parts_materials, &mut meshes),
            (kind, 0.0, at, layered),
        );
    }
}

/// The ring's and the twirls' materials, made as the first ring is.
fn ring_materials(
    made: &mut Materials,
    data: Option<&Data>,
    assets: &AssetServer,
    materials: &mut Assets<Effect>,
) -> [Option<Handle<Effect>>; 2] {
    made.0
        .get_or_insert_with(|| {
            [
                particles::POISON_RING_TEXTURE,
                particles::POISON_TWIRL_TEXTURE,
            ]
            .map(|texture| {
                let image = data.and_then(|data| particle_texture(&data.0.assets, assets, texture));
                if image.is_none() {
                    warn!("poison rings: no texture {texture}; its part is not drawn");
                }
                image.map(|image| materials.add(whole_material(image)))
            })
        })
        .clone()
}

/// Makes a ring of `kind` at `at` on the ground, `clock` seconds on: its lamp and its parts, on
/// the layer `layered` of a building's floor where it is made on one, hidden with that floor and
/// its lamp dark while it is (`buildings::enter`, `daynight::shining`), as the original chains an
/// FX object on the layer of the place it is made at (`0x5FBA40`; docs/re/effects.md, "Where in
/// the frame").
fn spawn_ring(
    commands: &mut Commands,
    (parts_materials, meshes): ([Option<Handle<Effect>>; 2], &mut Assets<Mesh>),
    (kind, clock, at, layered): (Kind, f32, Vec3, Option<Layered>),
) {
    let lamp = commands
        .spawn((
            Transform::from_translation(at.with_y(0.0)),
            daynight::Light(particles::POISON_RING_LIGHT),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    if let Some(layered) = layered {
        commands.entity(lamp).insert(layered);
    }
    let parts = [meshes.add(empty()), meshes.add(empty())];
    let ring = commands
        .spawn((
            Transform::IDENTITY,
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    for (mesh, material) in parts.iter().zip(parts_materials) {
        if let Some(material) = material {
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material),
                Transform::IDENTITY,
                NoFrustumCulling,
                RenderLayers::layer(iso::UNTINTED),
                ChildOf(ring),
            ));
        }
    }
    commands.entity(ring).insert(Ring {
        kind,
        clock,
        place: at,
        lamp,
        parts,
        layered,
    });
    if let Some(layered) = layered {
        commands.entity(ring).insert(layered);
    }
    debug!("poison rings: {ring} at {:.0},{:.0}", at.x, at.z);
}

/// A ring as a save keeps it (#3812, the epic #3753): its kind, its clock, its place and its
/// layer; a load makes it again there, its sparks kept with the bursts.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename = "SavedPoisonRing")]
pub struct SavedRing {
    kind: Kind,
    clock: f32,
    place: Vec3,
    // A save of the version 129 or older keeps none: its ring lies on the ground's
    // layer.
    #[serde(default)]
    layered: Option<Layered>,
}

/// The rings in `world` as a save keeps them (#3812).
pub(crate) fn saved(world: &mut World) -> Vec<SavedRing> {
    let mut rings = world.query::<&Ring>();
    rings
        .iter(world)
        .map(|ring| SavedRing {
            kind: ring.kind,
            clock: ring.clock,
            place: ring.place,
            layered: ring.layered,
        })
        .collect()
}

/// Makes a loaded save's rings again (#3812).
pub(crate) fn again(world: &mut World, rings: Vec<SavedRing>) {
    if rings.is_empty() {
        return;
    }
    if let Err(e) = world.run_system_cached_with(rings_again, rings) {
        warn!("poison rings: the saved rings are not made: {e}");
    }
}

/// Makes the saved rings `rings` again ([`again`]).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn rings_again(
    In(rings): In<Vec<SavedRing>>,
    mut commands: Commands,
    (data, assets, mut made, mut materials, mut meshes): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Materials>,
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
    ),
) {
    let parts_materials = ring_materials(&mut made, data.as_deref(), &assets, &mut materials);
    for saved in rings {
        spawn_ring(
            &mut commands,
            (parts_materials.clone(), &mut meshes),
            (saved.kind, saved.clock, saved.place, saved.layered),
        );
    }
}

/// Runs each ring a frame on (`0x7AF550`, `0x7AF650`): its ring and its twirls by its clock; at
/// 3 s it goes, its lamp with it.
fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut rings: Query<(Entity, &mut Ring)>,
    mut meshes: ResMut<Assets<Mesh>>,
    orders: crate::fx::Orders,
) {
    let s = iso::MODEL_SCALE;
    for (entity, mut ring) in &mut rings {
        ring.clock += time.delta_secs();
        if ring.clock >= particles::POISON_RING_LIVES {
            commands.entity(ring.lamp).despawn();
            commands.entity(entity).despawn();
            continue;
        }
        let ground = ring.place + Vec3::Y * crate::iso::GROUND_LIFT;
        let mut band = Quads::default();
        let band_at = match ring.kind {
            Kind::Poison => poison_ring(ring.clock),
            Kind::Blast(reach) => particles::blast_ring(ring.clock, reach),
        };
        let twirl = match ring.kind {
            Kind::Poison => particles::POISON_TWIRL_COLOUR,
            Kind::Blast(_) => particles::BLAST_TWIRL_COLOUR,
        };
        if let Some((inner, outer, colour)) = band_at {
            band.push_ring(
                ground,
                (inner * s, outer * s),
                particles::POISON_RING_SEGMENTS,
                colour,
            );
        }
        let mut twirls = Quads::default();
        for (half, angle) in poison_twirls(ring.clock).into_iter().flatten() {
            let corner = |x: f32, y: f32| {
                let [x, y] = opensacred_rules::particles::flat_turn([x, y], angle);
                ground + crate::bolt_looks::world([x, y, 0.0]) * half
            };
            twirls.push_corners(
                [
                    corner(-1.0, -1.0),
                    corner(1.0, -1.0),
                    corner(1.0, 1.0),
                    corner(-1.0, 1.0),
                ],
                [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
                twirl,
            );
        }
        // At its object's place in the order, as the original draws the system (#2188).
        let order = orders.at(ring.place);
        for (handle, mut quads) in ring.parts.iter().zip([band, twirls]) {
            if let Some(mut mesh) = meshes.get_mut(handle) {
                quads.in_order(order, Vec3::ZERO);
                quads.into_mesh(&mut mesh);
            }
        }
    }
}

/// The Daemon's rings of poison.
pub struct PoisonRingsPlugin;

impl Plugin for PoisonRingsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Made>()
            .init_resource::<Materials>()
            .init_resource::<Rolls>()
            .add_systems(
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
    use opensacred_rules::spawning::Rng;

    use super::*;
    use crate::fx::tests::{centre, looks_app, quads_of, tick};

    /// A blast's reach a second.
    const REACH: f32 = 300.0;

    /// The weather of a world of no sectors.
    fn weather() -> crate::weather::Weather {
        crate::weather::Weather::new(&opensacred_data::world::World {
            sectors: Vec::new(),
            sheets: Vec::new(),
            atlases: Vec::new(),
            assembled_from: Vec::new(),
        })
    }

    /// An app of the rings, its weather hearing their quakes.
    fn rings() -> App {
        let mut app = looks_app();
        app.add_message::<Made>()
            .init_resource::<Materials>()
            .init_resource::<Rolls>()
            .insert_resource(weather());
        app
    }

    /// A ring's state: its kind, clock, place, lamp and parts.
    type Lying = (Kind, f32, Vec3, Entity, [Handle<Mesh>; 2]);

    /// The rings of `world`.
    fn lying(world: &mut World) -> Vec<Lying> {
        world
            .query::<&Ring>()
            .iter(world)
            .map(|ring| {
                (
                    ring.kind,
                    ring.clock,
                    ring.place,
                    ring.lamp,
                    ring.parts.clone(),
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
    fn a_ring_bursts_its_sparks_quakes_the_screen_and_lights_200_where_it_is_made() {
        // docs/re/effects.md, "The ring of poison", "The Daemon's blast" (`0x7AF840`,
        // `0x7AF550`): its 150 sparks at once, the blast's turning pale blue, a quake of 30 at its
        // start, its light 200.
        for kind in [Kind::Poison, Kind::Blast(REACH)] {
            let mut app = rings();
            let world = app.world_mut();
            let at = Vec3::new(400.0, 25.0, 600.0);
            world.write_message(Made {
                at,
                kind,
                level: None,
            });
            world.run_system_cached(make).unwrap();
            let sparks: Vec<(particles::Burst, Vec3)> = world
                .query::<(&crate::puffs::Unmade, &Transform)>()
                .iter(world)
                .map(|(unmade, place)| (unmade.burst().clone(), place.translation))
                .collect();
            let [(burst, place)] = sparks.as_slice() else {
                panic!("one burst");
            };
            let expected = match kind {
                Kind::Poison => particles::ring_sparks(&mut Rng::of(0, 0, 1)),
                Kind::Blast(_) => particles::blast_sparks(&mut Rng::of(0, 0, 1)),
            };
            assert_eq!(*place, at);
            assert_eq!(burst.particles.len(), 150);
            assert_eq!(
                (&burst.ramp, burst.texture),
                (&expected.ramp, expected.texture)
            );
            let mut quaked = weather();
            quaked.set(opensacred_rules::weather::Event::Quake(30));
            let heard = world.resource::<crate::weather::Weather>();
            assert_eq!((heard.quakes, heard.state.quake), (1, quaked.state.quake));
            let [(ring_kind, clock, place, lamp, _)] = lying(world).try_into().unwrap();
            assert_eq!((ring_kind, clock, place), (kind, 0.0, at));
            let lit = world.get::<daynight::Light>(lamp).map(|light| light.0);
            assert_eq!(lit, Some(200.0));
            assert_eq!(lamps(world), [(200.0, at.with_y(0.0))]);
        }
    }

    #[test]
    fn a_ring_spreads_for_0_75_s_its_twirls_shrinking_and_goes_at_3_s_with_its_lamp() {
        // docs/re/effects.md, "The ring of poison" (`0x7AF650`): its band of 50 segments between
        // the radii `150 t` and 40 more below 0.75 s, the blast's at its reach a second; its two
        // twirls of the half sides `100 (1 − (t/3)²)` and `90 (1 − (t/3)²)` in (65, 255, 66), the
        // blast's (224, 224, 255); past 3 s it ends.
        let s = iso::MODEL_SCALE;
        for kind in [Kind::Poison, Kind::Blast(REACH)] {
            let mut app = rings();
            let world = app.world_mut();
            let at = Vec3::new(400.0, 25.0, 600.0);
            world.write_message(Made {
                at,
                kind,
                level: None,
            });
            world.run_system_cached(make).unwrap();
            let [(.., parts)] = lying(world).try_into().unwrap();
            let ground = at + Vec3::Y * iso::GROUND_LIFT;
            for frame in 1..=13_u8 {
                tick(world, 0.25);
                world.run_system_cached(run).unwrap();
                let t = 0.25 * f32::from(frame);
                if t >= 3.0 {
                    assert!(lying(world).is_empty() && lamps(world).is_empty(), "{t}");
                    continue;
                }
                let [(_, clock, ..)] = lying(world).try_into().unwrap();
                assert_eq!(clock, t);
                let [band, twirls] = parts.each_ref().map(|part| quads_of(world, part));
                let band_at = match kind {
                    Kind::Poison => poison_ring(t),
                    Kind::Blast(reach) => particles::blast_ring(t, reach),
                };
                match band_at {
                    Some((inner, outer, colour)) => {
                        assert!(t < 0.75);
                        assert_eq!(band.len(), 50);
                        for (corners, colours) in &band {
                            assert_eq!(*colours, [colour; 4]);
                            let off = corners.map(|corner| (corner - ground).length());
                            assert!((off[0] - inner * s).abs() < 1e-2, "{t}: {off:?}");
                            assert!((off[1] - outer * s).abs() < 1e-2, "{t}: {off:?}");
                            assert!(corners.iter().all(|corner| corner.y == ground.y));
                        }
                    }
                    None => assert!(t >= 0.75 && band.is_empty(), "{t}"),
                }
                let twirl = match kind {
                    Kind::Poison => particles::POISON_TWIRL_COLOUR,
                    Kind::Blast(_) => particles::BLAST_TWIRL_COLOUR,
                };
                let shrink = 1.0 - (t / 3.0).powi(2);
                assert_eq!(twirls.len(), 2);
                for ((corners, colours), half) in twirls.iter().zip([100.0, 90.0]) {
                    assert_eq!(*colours, [twirl; 4]);
                    assert!(centre(corners).distance(ground) < 1e-3);
                    let corner = (corners[0] - ground).length();
                    let expected = half * shrink * s * std::f32::consts::SQRT_2;
                    assert!((corner - expected).abs() < 1e-2, "{t}: {corner}");
                }
                assert_eq!(lamps(world), [(200.0, at.with_y(0.0))]);
            }
        }
    }

    #[test]
    fn a_ring_saved_spreads_on_where_it_lay_with_no_second_burst_or_quake() {
        // #3812: its kind, its clock and its place; its sparks kept with the bursts.
        let mut app = rings();
        let world = app.world_mut();
        let at = Vec3::new(400.0, 25.0, 600.0);
        world.write_message(Made {
            at,
            kind: Kind::Blast(REACH),
            level: None,
        });
        world.run_system_cached(make).unwrap();
        tick(world, 0.25);
        world.run_system_cached(run).unwrap();
        let rings = saved(world);
        let text = crate::saves::text_of(&rings).unwrap();
        let rings: Vec<SavedRing> = ron::from_str(&text).unwrap();
        let mut loaded = self::rings();
        let world = loaded.world_mut();
        again(world, rings);
        let again: Vec<(Kind, f32, Vec3)> = lying(world)
            .into_iter()
            .map(|(kind, clock, place, ..)| (kind, clock, place))
            .collect();
        assert_eq!(again, [(Kind::Blast(REACH), 0.25, at)]);
        assert_eq!(lamps(world), [(200.0, at.with_y(0.0))]);
        assert_eq!(
            world.query::<&crate::puffs::Unmade>().iter(world).count(),
            0
        );
        assert_eq!(world.resource::<crate::weather::Weather>().quakes, 0);
    }

    #[test]
    fn a_ring_lies_on_the_floor_it_is_made_on_and_keeps_it_through_a_save() {
        // docs/re/effects.md, "Where in the frame", **On which level** (`0x5FBA40`): a ring made
        // on a building's floor lies on that floor's layer, its lamp with it; one on the ground
        // on none.
        use crate::buildings::Buildings;
        use crate::terrain::Heights;
        // The tests' house anchored at (4, 4), its layer `(0, 0, 1)` its floor 1.
        let heights = Heights::built_house();
        let floor = Layered::of(&heights, Some((4, 4)), 1);
        let inside = crate::iso::ground(5.5, 5.5);
        let mut app = rings();
        app.insert_resource(heights);
        let world = app.world_mut();
        for (at, level) in [(inside, Some((0, 0, 1))), (inside, None)] {
            world.write_message(Made {
                at,
                kind: Kind::Poison,
                level,
            });
        }
        world.run_system_cached(make).unwrap();
        let mut layers: Vec<(Option<Layered>, Option<Layered>)> = world
            .query::<(&Ring, Option<&Layered>)>()
            .iter(world)
            .map(|(ring, layered)| (layered.copied(), world.get::<Layered>(ring.lamp).copied()))
            .collect();
        layers.sort_by_key(|(layered, _)| layered.is_some());
        assert_eq!(layers, [(None, None), (Some(floor), Some(floor))]);
        // Hidden while the hero is outside, shown with the hero on that floor (`buildings::enter`).
        assert_eq!(floor.visibility(&Buildings::default()), Visibility::Hidden);
        assert_eq!(
            floor.visibility(&Buildings::inside((4, 4), 1)),
            Visibility::Inherited
        );
        // A save keeps its layer.
        let text = crate::saves::text_of(&saved(world)).unwrap();
        let kept: Vec<SavedRing> = ron::from_str(&text).unwrap();
        let mut loaded = self::rings();
        let world = loaded.world_mut();
        again(world, kept);
        let mut layers: Vec<Option<Layered>> = world
            .query_filtered::<Option<&Layered>, With<Ring>>()
            .iter(world)
            .map(Option::<&Layered>::copied)
            .collect();
        layers.sort_by_key(Option::is_some);
        assert_eq!(layers, [None, Some(floor)]);
    }
}
