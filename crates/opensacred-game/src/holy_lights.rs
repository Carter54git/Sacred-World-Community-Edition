//! The look of the Seraphim's holy light (#1092; docs/re/effects.md, "The holy light"): where its
//! object stands (`spells`), `cParticleSystem_holylight` draws for its seconds (804, `0x781100`) a
//! column of light 1,000 high of its vertices' colours alone, added by their alpha and pulsing,
//! its ground symbol turning and a glow on the ground, both added whole, and sparks of
//! `PARTICLE_GLOW03` rising from it, its column and sparks narrowing as it fades
//! (`opensacred_rules::particles::HolyLight`); all untinted by the night, its light of 200 at it,
//! and its Direct3D point light on the models about it (`fx_lights`, #2106).
//!
//! Each spark is drawn in its own colour, rolled about the block's by ±15 each (`+0x2138`,
//! #3155).

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::prelude::*;
use opensacred_rules::particles::{self, Column, HOLY_COLUMN, HolyLight, holy_pulse};
use opensacred_rules::spawning::Rng;

use crate::bolt_looks::world;
use crate::frame::Playing;
use crate::fx::{Effect, Quads, empty, particle_texture, plain_material, whole_material};
use crate::game::{AppState, Data};
use crate::{daynight, iso};

/// A holy light's object to give its look, of its seconds (`spells::strikes_about`).
#[derive(Component)]
pub(crate) struct Look(pub f32);

/// A holy light's look: its sparks and fade, its clock, its dice, and its parts' meshes, the
/// column's, the symbol's, the glow's and the sparks' (its lamp a [`Lamp`] of its own).
#[derive(Component)]
struct Shown {
    light: HolyLight,
    clock: f32,
    dice: Rng,
    parts: [Handle<Mesh>; 4],
}

/// A holy light's look as a save keeps it with its object (#3775, `spells::SavedSpellObject`):
/// its seconds and its sparks, fade, clock and dice, none for one not shown yet; a load gives it
/// to its object made again, which shows on as it showed.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
// Named apart from the other modules' saved looks, which the saves' layouts trace by name (#4097);
// RON writes no names.
#[serde(rename = "HolyLightLook")]
pub struct SavedLook {
    seconds: f32,
    shown: Option<(HolyLight, f32, Rng)>,
}

impl bevy::ecs::entity::MapEntities for SavedLook {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

/// The look of the holy light's object `object` as a save keeps it, if it has one.
pub(crate) fn saved_look(world: &World, object: Entity) -> Option<SavedLook> {
    let Look(seconds) = *world.get::<Look>(object)?;
    let shown = world
        .get::<Shown>(object)
        .map(|shown| (shown.light.clone(), shown.clock, shown.dice.clone()));
    Some(SavedLook { seconds, shown })
}

/// Gives the loaded object `object` its look as the save kept it.
pub(crate) fn look_again(object: &mut EntityWorldMut<'_>, saved: SavedLook) {
    object.insert(Look(saved.seconds));
    if let Some(shown) = saved.shown {
        object.insert(crate::fx::Resumes(shown));
    }
}

/// A holy light's lamp, of the object it lights.
#[derive(Component)]
struct Lamp(Entity);

/// The column's, the symbol's and the glow's and sparks' materials, made as the first holy light
/// shows; none where a texture is missing.
#[derive(Resource, Default)]
struct Materials(Option<[Option<Handle<Effect>>; 3]>);

/// The seed of the looks' `rand()` (**estimate**: any).
const SEED: usize = 0x324;

/// Gives each new holy light its look (`0x7816A0`).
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
            &Transform,
            Option<&crate::fx::Resumes<(HolyLight, f32, Rng)>>,
        ),
        Added<Look>,
    >,
    (data, assets, mut made, mut materials, mut meshes): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Materials>,
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
    ),
) {
    for (entity, &Look(seconds), transform, resumed) in &looks {
        let [column, symbol, glow] = made
            .0
            .get_or_insert_with(|| {
                let column = Some(materials.add(plain_material()));
                let [symbol, glow] = [particles::HOLY_SYMBOL_TEXTURE, particles::HOLY_GLOW_TEXTURE]
                    .map(|name| {
                        let image = data
                            .as_ref()
                            .and_then(|data| particle_texture(&data.0.assets, &assets, name));
                        if image.is_none() {
                            warn!("holy lights: no texture {name}; its part is not drawn");
                        }
                        image.map(|image| materials.add(whole_material(image)))
                    });
                [column, symbol, glow]
            })
            .clone();
        let parts = [
            meshes.add(empty()),
            meshes.add(empty()),
            meshes.add(empty()),
            meshes.add(empty()),
        ];
        for (mesh, material) in parts.iter().zip([column, symbol, glow.clone(), glow]) {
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
        commands.spawn((
            Transform::from_translation(transform.translation.with_y(0.0)),
            daynight::Light(particles::HOLY_LIGHT_LIGHT),
            Lamp(entity),
            DespawnOnExit(AppState::InGame),
        ));
        // Its Direct3D light at its place (`0x780C70`, `0x781100`).
        commands.spawn(crate::fx_lights::child(
            crate::fx_lights::PALE_BLUE,
            crate::fx_lights::HIGH,
            entity,
        ));
        let index = usize::try_from(entity.index_u32()).unwrap_or(0);
        // A loaded look shows on as it showed (#3775).
        let (light, clock, dice) = match resumed {
            Some(crate::fx::Resumes(shown)) => shown.clone(),
            None => (
                HolyLight::new(seconds),
                0.0,
                crate::seed::dice(SEED ^ index),
            ),
        };
        commands
            .entity(entity)
            .remove::<crate::fx::Resumes<(HolyLight, f32, Rng)>>()
            .insert(Shown {
                light,
                clock,
                dice,
                parts,
            });
    }
}

/// Runs each holy light's look a frame on (`0x781030`, `0x781100`); once it fades out it draws
/// nothing, its object's time running out with it.
fn run(
    time: Res<Time>,
    mut shown: Query<(&mut Shown, &GlobalTransform)>,
    mut meshes: ResMut<Assets<Mesh>>,
    orders: crate::fx::Orders,
) {
    let dt = time.delta_secs().min(0.1);
    let s = iso::MODEL_SCALE;
    for (mut shown, place) in &mut shown {
        let shown = &mut *shown;
        shown.clock += dt;
        shown.light.update(dt, &mut shown.dice);
        if shown.light.done() {
            for handle in &shown.parts {
                if let Some(mut mesh) = meshes.get_mut(handle) {
                    Quads::default().into_mesh(&mut mesh);
                }
            }
            continue;
        }
        let pulse = holy_pulse(shown.clock);
        let fade = shown.light.fade;
        let c = HOLY_COLUMN;
        // Scaled by the fade across (`0x653A80`).
        let (across, depth) = iso::fx_axes();
        let at = |x: f32, y: f32, z: f32| (across * x * fade + depth * y * fade + Vec3::Y * z) * s;
        let column = column_quads(&c, c.alphas.map(|alpha| (pulse * alpha).trunc()), at);
        let flat = |half: f32, angle: f32, colour: [f32; 4]| {
            let mut quads = Quads::default();
            let corner = |x: f32, y: f32| {
                let [x, y] = opensacred_rules::particles::flat_turn([x, y], angle);
                world([x, y, 0.0]) * half + Vec3::Y * crate::iso::GROUND_LIFT
            };
            quads.push_corners(
                [
                    corner(-1.0, -1.0),
                    corner(1.0, -1.0),
                    corner(1.0, 1.0),
                    corner(-1.0, 1.0),
                ],
                [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
                colour,
            );
            quads
        };
        let grey = particles::HOLY_SYMBOL_GREY;
        let symbol = flat(
            particles::HOLY_SYMBOL_HALF,
            particles::HOLY_SYMBOL_TURN * shown.clock,
            [grey, grey, grey, 1.0],
        );
        let glow = flat(particles::HOLY_GLOW_HALF, 0.0, particles::HOLY_GLOW_COLOUR);
        let mut sparks = Quads::default();
        // Each spark in its own colour, rolled about the block's (#3155).
        for spark in &shown.light.system.particles {
            let [r, g, b] = spark.colour;
            sparks.push(
                world(spark.place),
                spark.size * s,
                0.0,
                (Vec2::ZERO, 1.0),
                [r, g, b, particles::HOLY_SPARK_COLOUR[3]],
            );
        }
        // At its object's place in the order, as the original draws the system (#2188), each quad where a model's texel at its point of the cell lies, as the original depth tests
        // the system against the creatures of its cell (#4081).
        let origin = place.translation();
        let order = orders.drawn_at(origin);
        for (handle, mut quads) in shown.parts.iter().zip([column, symbol, glow, sparks]) {
            if let Some(mut mesh) = meshes.get_mut(handle) {
                quads.in_order(order, origin);
                quads.into_mesh(&mut mesh);
            }
        }
    }
}

/// The quads of a column of light `c` (the holy light's, the purgatory's): its cylinder and its
/// two bands across it, from its edge out to nothing, its feet's alphas `feet` (out of 255), at
/// the points that `at` gives of the systems' frame. That frame's x lies along the screen's
/// horizontal on the ground (docs/re/effects.md, "Their flight", `iso::fx_axes`), so that the
/// bands face the camera; the quads split as the original's strips are.
pub(crate) fn column_quads(
    c: &Column,
    feet: [f32; 2],
    at: impl Fn(f32, f32, f32) -> Vec3,
) -> Quads {
    let colour = |rgb: [f32; 3], alpha: f32| [rgb[0], rgb[1], rgb[2], alpha / 255.0];
    let mut column = Quads::default();
    let foot = colour(c.foot, feet[0]);
    let top = colour(c.top, c.tops[0]);
    for k in 0..c.segments {
        let angle = |k: u16| std::f32::consts::TAU * f32::from(k) / f32::from(c.segments);
        let (a, b) = (angle(k), angle(k + 1));
        column.push_shaded(
            [
                at(c.radius * a.sin(), c.radius * a.cos(), 0.0),
                at(c.radius * b.sin(), c.radius * b.cos(), 0.0),
                at(c.radius * b.sin(), c.radius * b.cos(), c.height),
                at(c.radius * a.sin(), c.radius * a.cos(), c.height),
            ],
            [foot, foot, top, top],
        );
    }
    let inner_foot = colour(c.foot, feet[1]);
    let inner_top = colour(c.top, c.tops[1]);
    for side in [-1.0, 1.0] {
        let (inner, outer) = (side * c.radius, side * c.band);
        column.push_shaded(
            [
                at(outer, 0.0, 0.0),
                at(inner, 0.0, 0.0),
                at(inner, 0.0, c.height),
                at(outer, 0.0, c.height),
            ],
            [
                colour(c.foot, 0.0),
                inner_foot,
                inner_top,
                colour(c.top, 0.0),
            ],
        );
    }
    column
}

/// Puts out the lamp of each holy light gone or faded out.
fn unlit(mut commands: Commands, lamps: Query<(Entity, &Lamp)>, shown: Query<&Shown>) {
    for (lamp, &Lamp(of)) in &lamps {
        if shown.get(of).map_or(true, |shown| shown.light.done()) {
            commands.entity(lamp).despawn();
        }
    }
}

/// The holy lights' looks.
pub struct HolyLightsPlugin;

impl Plugin for HolyLightsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Materials>().add_systems(
            Update,
            (show, run, unlit)
                .chain()
                .in_set(Playing)
                .run_if(in_state(AppState::InGame)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::tests::{centre, looks_app, mesh_quads, quads_of, tick};

    /// A holy light's object of `seconds` at `place`, with its look's materials to make.
    fn holy_light(world: &mut World, seconds: f32, place: Vec3) -> Entity {
        world.init_resource::<Materials>();
        world
            .spawn((
                Look(seconds),
                Transform::from_translation(place),
                GlobalTransform::from_translation(place),
            ))
            .id()
    }

    #[test]
    fn a_holy_lights_column_rises_1000_its_bands_across_it_fading_out_to_their_edges() {
        // docs/re/effects.md, "The holy light": 13 pairs of vertices every π/6 at the radius 7,
        // white at the foot and (160, 160, 255) at 1,000, and two bands from 7 out to 17.5 along
        // the frame's x, their inner edges of the bands' alphas, their outer edges of none.
        let c = HOLY_COLUMN;
        let mut mesh = empty();
        column_quads(&c, [100.0, 120.0], Vec3::new).into_mesh(&mut mesh);
        let quads = mesh_quads(&mesh);
        let segments = usize::from(c.segments);
        assert_eq!((segments, quads.len()), (12, 14));
        let [r, g, b] = c.top;
        let (foot, top) = ([1.0, 1.0, 1.0, 100.0 / 255.0], [r, g, b, 112.0 / 255.0]);
        let mut angles = Vec::new();
        for (corners, colours) in &quads[..segments] {
            for (k, corner) in corners.iter().enumerate() {
                assert!((corner.xy().length() - 7.0).abs() < 1e-4, "{corner}");
                assert_eq!(corner.z, if k < 2 { 0.0 } else { 1_000.0 });
            }
            assert_eq!(*colours, [foot, foot, top, top]);
            angles.push(corners[0].x.atan2(corners[0].y));
        }
        // Its segments go once round, each a twelfth of a turn.
        angles.sort_by(f32::total_cmp);
        for pair in angles.windows(2) {
            assert!((pair[1] - pair[0] - std::f32::consts::PI / 6.0).abs() < 1e-4);
        }
        let none = |[r, g, b, _]: [f32; 4]| [r, g, b, 0.0];
        let inner = ([1.0, 1.0, 1.0, 120.0 / 255.0], [r, g, b, 128.0 / 255.0]);
        for ((corners, colours), side) in quads[segments..].iter().zip([-1.0, 1.0]) {
            assert!(corners.iter().all(|corner| corner.y == 0.0));
            let across = corners.map(|corner| corner.x * side);
            assert_eq!(across, [17.5, 7.0, 7.0, 17.5]);
            assert_eq!(corners.map(|corner| corner.z), [0.0, 0.0, 1_000.0, 1_000.0]);
            assert_eq!(*colours, [none(inner.0), inner.0, inner.1, none(inner.1)]);
        }
    }

    #[test]
    fn a_holy_light_stands_its_lamp_of_200_and_a_pale_blue_light_at_its_place() {
        // docs/re/effects.md, "The holy light": its light 200 and its Direct3D point light of
        // (0.8, 0.8, 1.0) (`0x780C70`); its column of its vertices' colours alone, untinted.
        let mut app = looks_app();
        let world = app.world_mut();
        let place = Vec3::new(300.0, 20.0, 500.0);
        let object = holy_light(world, 8.0, place);
        world.run_system_cached(show).unwrap();
        let shown = world.get::<Shown>(object).unwrap();
        assert_eq!((&shown.light, shown.clock), (&HolyLight::new(8.0), 0.0));
        let column = shown.parts[0].clone();
        let lamps: Vec<(Entity, f32, Vec3)> = world
            .query::<(&Lamp, &daynight::Light, &Transform)>()
            .iter(world)
            .map(|(&Lamp(of), light, at)| (of, light.0, at.translation))
            .collect();
        assert_eq!(
            lamps,
            [(object, particles::HOLY_LIGHT_LIGHT, place.with_y(0.0))]
        );
        let lights: Vec<([f32; 3], Entity, u8)> = world
            .query::<&crate::fx_lights::FxLight>()
            .iter(world)
            .map(|light| (light.colour, light.owner, light.priority))
            .collect();
        assert_eq!(
            lights,
            [(crate::fx_lights::PALE_BLUE, object, crate::fx_lights::HIGH)]
        );
        // Of no texture read, its column alone is drawn, under its object, untinted by the night.
        let parts: Vec<(Entity, RenderLayers, Handle<Mesh>)> = world
            .query::<(&ChildOf, &RenderLayers, &Mesh3d)>()
            .iter(world)
            .map(|(of, layers, mesh)| (of.parent(), layers.clone(), mesh.0.clone()))
            .collect();
        assert_eq!(
            parts,
            [(object, RenderLayers::layer(iso::UNTINTED), column)]
        );
    }

    #[test]
    fn a_holy_light_narrows_as_it_fades_its_symbol_turning_and_goes_out_with_its_lamp() {
        // docs/re/effects.md, "The holy light" (`0x781030`, `0x781100`): its world matrix its
        // fade along x and y, its foot's alpha its pulse times 112, its symbol of the half side 50
        // turning at 0.5 radians a second, its glow of 100 in (75, 233, 247), its sparks each of
        // its own colour; its fade down by `dt / seconds`, ending it at 0.01.
        let mut app = looks_app();
        let world = app.world_mut();
        let object = holy_light(world, 1.0, Vec3::new(300.0, 20.0, 500.0));
        world.run_system_cached(show).unwrap();
        let parts = world.get::<Shown>(object).unwrap().parts.clone();
        let s = iso::MODEL_SCALE;
        let (across, down) = iso::fx_axes();
        let lift = Vec3::Y * iso::GROUND_LIFT;
        let unturned = (-1.0_f32).atan2(-1.0);
        // The sparks' colours drawn over its life.
        let mut seen = Vec::new();
        for frame in 1..=12_u8 {
            tick(world, 0.1);
            world.run_system_cached(run).unwrap();
            world.run_system_cached(unlit).unwrap();
            let lamps = world.query::<&Lamp>().iter(world).count();
            let shown = world.get::<Shown>(object).unwrap();
            let (fade, clock) = (shown.light.fade, shown.clock);
            let [column, symbol, glow, sparks] = parts.each_ref().map(|part| quads_of(world, part));
            if shown.light.done() {
                assert!(frame >= 10, "{frame}");
                assert!(column.is_empty() && symbol.is_empty() && glow.is_empty());
                assert!(sparks.is_empty());
                assert_eq!(lamps, 0);
                continue;
            }
            assert!(
                (fade - (1.0 - 0.1 * f32::from(frame))).abs() < 1e-4,
                "{fade}"
            );
            assert_eq!(lamps, 1, "{frame}");
            // Its bands reach 17.5 times its fade across, its column 1,000 up whatever its fade.
            let corners = column.iter().flat_map(|(corners, _)| corners);
            let widest = corners.clone().map(|c| c.xz().length()).fold(0.0, f32::max);
            let highest = corners.map(|c| c.y).fold(0.0, f32::max);
            assert!((widest - 17.5 * fade * s).abs() < 1e-3, "{frame}: {widest}");
            assert!((highest - 1_000.0 * s).abs() < 1e-2, "{highest}");
            let foot = (holy_pulse(clock) * 112.0).trunc() / 255.0;
            assert_eq!(column[0].1[0][3], foot);
            // The symbol turned on by half a radian a second; the glow not turned.
            let [(corners, colours)] = symbol.as_slice() else {
                panic!("one symbol");
            };
            let grey = particles::HOLY_SYMBOL_GREY;
            assert_eq!(*colours, [[grey, grey, grey, 1.0]; 4]);
            let corner = corners[0] - lift;
            assert!((corner.length() - 50.0 * s * std::f32::consts::SQRT_2).abs() < 1e-3);
            let turn = corner.dot(down).atan2(corner.dot(across)) - unturned;
            let turn = turn.rem_euclid(std::f32::consts::TAU);
            let turn = turn.min(std::f32::consts::TAU - turn);
            assert!((turn - 0.5 * clock).abs() < 1e-3, "{frame}: {turn}");
            let [(corners, colours)] = glow.as_slice() else {
                panic!("one glow");
            };
            assert_eq!(*colours, [particles::HOLY_GLOW_COLOUR; 4]);
            assert!(centre(corners).distance(lift) < 1e-4);
            let corner = corners[0] - lift;
            assert!(
                corner.distance((-across - down) * 100.0 * s) < 1e-3,
                "{corner}"
            );
            // Each spark of its own colour about the block's.
            assert_eq!(sparks.len(), shown.light.system.particles.len());
            let [r, g, b, a] = particles::HOLY_SPARK_COLOUR;
            let spread = particles::HOLY_SPARK_SPREAD + 1.0 / 255.0;
            for (_, colours) in &sparks {
                let [sr, sg, sb, sa] = colours[0];
                assert!((sr - r).abs() <= spread && (sg - g).abs() <= spread);
                assert!((sb - b).abs() <= spread && sa == a, "{:?}", colours[0]);
                seen.push(colours[0]);
            }
        }
        assert!(seen.iter().any(|&colour| colour != seen[0]), "{seen:?}");
    }

    #[test]
    fn a_holy_light_saved_shows_on_as_it_showed_and_one_not_shown_yet_starts_anew() {
        let mut app = looks_app();
        let world = app.world_mut();
        world.init_resource::<Materials>();
        let mut dice = Rng::of(1, 2, 3);
        let mut light = HolyLight::new(6.0);
        for _ in 0..5 {
            light.update(0.1, &mut dice);
        }
        let shown = world
            .spawn((
                Look(6.0),
                Shown {
                    light: light.clone(),
                    clock: 0.5,
                    dice: dice.clone(),
                    parts: Default::default(),
                },
            ))
            .id();
        let unshown = world.spawn(Look(6.0)).id();
        let saved = vec![
            saved_look(world, shown).unwrap(),
            saved_look(world, unshown).unwrap(),
        ];
        let none = world.spawn_empty().id();
        assert!(saved_look(world, none).is_none());
        let text = crate::saves::text_of(&saved).unwrap();
        let loaded: Vec<SavedLook> = ron::from_str(&text).unwrap();
        assert_eq!(loaded, saved);
        world.despawn(shown);
        world.despawn(unshown);
        let again: Vec<Entity> = loaded
            .into_iter()
            .map(|saved| {
                let mut object = world.spawn((Transform::default(), GlobalTransform::default()));
                look_again(&mut object, saved);
                object.id()
            })
            .collect();
        world.run_system_cached(show).unwrap();
        let shown: Vec<(f32, HolyLight, f32, Rng, bool)> = again
            .iter()
            .map(|&object| {
                let entity = world.entity(object);
                let shown = entity.get::<Shown>().unwrap();
                (
                    entity.get::<Look>().unwrap().0,
                    shown.light.clone(),
                    shown.clock,
                    shown.dice.clone(),
                    entity.contains::<crate::fx::Resumes<(HolyLight, f32, Rng)>>(),
                )
            })
            .collect();
        assert_eq!(shown[0], (6.0, light, 0.5, dice, false));
        assert_eq!(
            (&shown[1].1, shown[1].2, shown[1].4),
            (&HolyLight::new(6.0), 0.0, false)
        );
    }
}
