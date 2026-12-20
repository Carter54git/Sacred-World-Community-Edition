//! The summonings' sights (777, `FX_BIGSUMMON`, #1092; docs/re/effects.md, "The summoning"): at
//! each summoning's point, a hero's (`followers`) or a creature's (`creature_casts`), twenty
//! orbits swell out from its middle 20 over the ground to 160 and back over 3.14 s, a rim of ten
//! translucent triangles of the caster's colour drawn with their depth not tested, at one depth
//! before a creature standing at the summoning's place (`fx::Orders::before_at`,
//! `fx::Quads::at_order`, #2220, #4081), two glows at the middle,
//! white bolts from it as the creature comes, and for a hero's the runes on the ground, turning
//! either way and fading in and out (`opensacred_rules::particles::BigSummon`); its light on the
//! night swells with it; none is tinted by the night.

use std::collections::HashMap;

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::prelude::*;
use opensacred_rules::particles::{
    BigSummon, SUMMON_GLOW, SUMMON_GLOW_COLOUR, SUMMON_RUNES, summon_colour,
};

use crate::bolt_looks::world;
use crate::frame::{Playing, Unpaused};
use crate::fx::{
    Effect, Quads, empty, particle_material, particle_texture, plain_blend_material, whole_material,
};
use crate::game::{AppState, Data};
use crate::iso;
use crate::spawning::Rng;

const BOLT_WIDTH: f32 = 0.75;

/// A summoning's sight to make at its entity's place for its caster ([`make`]).
#[derive(Component)]
struct Unmade {
    caster: Entity,
}

/// A summoning's sight that shows: its look and the meshes of its plain and glowing runes, its
/// triangles, its bolts and its glows; it ends as its sector leaves the 3 × 3 about the hero, as
/// the original's 777, of no system flags, does (`EndsIdle`).
#[derive(Component)]
#[require(crate::sectors::EndsIdle)]
struct Shown {
    look: BigSummon,
    /// Whether its runes are the Vampiress's, as its caster was.
    vampiress: bool,
    meshes: [Handle<Mesh>; 5],
}

/// A summoning's sight as a save keeps it (#3812, the epic #3753): its place, its look, which
/// holds its caster's colour, and whether its runes are the Vampiress's; a load makes it again
/// there, going on as it went.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename = "SavedSummonLook")]
pub struct SavedLook {
    at: Vec3,
    look: BigSummon,
    vampiress: bool,
}

/// The summonings' sights in `world` as a save keeps them (#3812).
pub(crate) fn saved(world: &mut World) -> Vec<SavedLook> {
    let mut shown = world.query::<(&Shown, &Transform)>();
    shown
        .iter(world)
        .map(|(shown, at)| SavedLook {
            at: at.translation,
            look: shown.look.clone(),
            vampiress: shown.vampiress,
        })
        .collect()
}

/// Makes a loaded save's summonings' sights again (#3812).
pub(crate) fn again(world: &mut World, looks: Vec<SavedLook>) {
    for saved in looks {
        world.spawn((
            // No caster: the kept look holds its colour and its runes.
            Unmade {
                caster: Entity::PLACEHOLDER,
            },
            crate::daynight::Light(0.0),
            Transform::from_translation(saved.at),
            Visibility::default(),
            crate::fx::Resumes((saved.look, saved.vampiress)),
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// The sights' materials, made as first asked by their texture and whether laid over: none
/// where a texture is missing.
#[derive(Resource, Default)]
struct Looks(
    HashMap<(&'static str, bool), Option<Handle<Effect>>>,
    Option<Handle<Effect>>,
);

/// The sights' dice.
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x777))
    }
}

/// Starts the sight of a summoning by `caster` at `at` (the event 4, `0x523413`, `0x512B39`).
pub(crate) fn spawn(commands: &mut Commands, at: Vec3, caster: Entity) {
    commands.spawn((
        Unmade { caster },
        crate::daynight::Light(0.0),
        Transform::from_translation(at),
        Visibility::default(),
        DespawnOnExit(AppState::InGame),
    ));
}

/// Gives each new sight its look in its caster's colour, the hero's with runes (`+0xA9` 0), its
/// meshes and its materials (`0x7699A0`, `0x76A440`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn make(
    mut commands: Commands,
    unmade: Query<(
        Entity,
        &Unmade,
        Option<&crate::fx::Resumes<(BigSummon, bool)>>,
    )>,
    (hero, heroes, minds): (
        Option<Res<crate::hero::Hero>>,
        Query<(), With<crate::hero::Body>>,
        Query<&crate::ai::Mind>,
    ),
    (data, assets, mut looks, mut dice): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Looks>,
        ResMut<Dice>,
    ),
    (mut effects, mut meshes): (ResMut<Assets<Effect>>, ResMut<Assets<Mesh>>),
) {
    for (entity, unmade, resumed) in &unmade {
        let by_hero = heroes.contains(unmade.caster);
        let caster = if by_hero {
            hero.as_deref().map_or(0, |hero| hero.creature)
        } else {
            minds.get(unmade.caster).map_or(0, |mind| mind.creature)
        };
        // A loaded sight goes on as it went, in its runes (#3812).
        let (look, vampiress) = match resumed {
            Some(crate::fx::Resumes(kept)) => kept.clone(),
            None => (
                BigSummon::new(summon_colour(caster), by_hero, &mut dice.0),
                matches!(caster, 6 | 7),
            ),
        };
        let mut material = |name: &'static str, over: bool| {
            looks
                .0
                .entry((name, over))
                .or_insert_with(|| {
                    let image = data
                        .as_ref()
                        .and_then(|data| particle_texture(&data.0.assets, &assets, name));
                    if image.is_none() {
                        warn!("summon looks: no texture {name}; its part is not drawn");
                    }
                    image.map(|image| {
                        effects.add(if over {
                            particle_material(image, AlphaMode::Blend)
                        } else {
                            whole_material(image)
                        })
                    })
                })
                .clone()
        };
        let [plain, glowing] = SUMMON_RUNES[usize::from(!vampiress)];
        let parts = [
            material(plain, true),
            material(glowing, false),
            None,
            None,
            material(SUMMON_GLOW, false),
        ];
        let plain_blend = looks
            .1
            .get_or_insert_with(|| effects.add(plain_blend_material()))
            .clone();
        let meshes_of: [Handle<Mesh>; 5] = std::array::from_fn(|_| meshes.add(empty()));
        let mut shown = commands.entity(entity);
        shown
            .remove::<(Unmade, crate::fx::Resumes<(BigSummon, bool)>)>()
            .insert(Shown {
                look,
                vampiress,
                meshes: meshes_of.clone(),
            });
        for (index, (mesh, material)) in meshes_of.into_iter().zip(parts).enumerate() {
            let material = if matches!(index, 2 | 3) {
                Some(plain_blend.clone())
            } else {
                material
            };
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
        debug!(
            "summon looks: {}'s summoning, the caster's type {caster}, runes {by_hero}, vampiress {vampiress}",
            unmade.caster
        );
    }
}

/// A line from `from` to `to` facing the camera, `width` to each side, in `colour`.
fn line(quads: &mut Quads, (from, to): (Vec3, Vec3), width: f32, colour: [f32; 4]) {
    let across = (to - from).cross(iso::forward()).normalize_or_zero() * width;
    quads.push_shaded(
        [from - across, from + across, to + across, to - across],
        [colour; 4],
    );
}

/// Runs each sight a frame on (`0x769C60`, `0x769FC0`): its runes flat on the ground, its
/// triangles and its bolts at one depth before a creature standing at its place, its glows facing
/// the camera at its middle, each of their quads where a model's texel at its point of the cell
/// lies (#4081), its light; it goes once it is over.
fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut sights: Query<(
        Entity,
        &mut Shown,
        &mut crate::daynight::Light,
        &GlobalTransform,
    )>,
    (mut meshes, mut dice, orders): (ResMut<Assets<Mesh>>, ResMut<Dice>, crate::fx::Orders),
) {
    let s = iso::MODEL_SCALE;
    for (entity, mut shown, mut light, place) in &mut sights {
        shown.look.update(time.delta_secs());
        if shown.look.done() {
            commands.entity(entity).despawn();
            continue;
        }
        light.0 = shown.look.light();
        let mut runes = [Quads::default(), Quads::default()];
        for rune in shown.look.runes() {
            let corner = |(x, y): (f32, f32)| {
                let [x, y] = opensacred_rules::particles::flat_turn([x, y], rune.turn);
                world([rune.half * x, rune.half * y, 0.0]) + Vec3::Y * crate::iso::GROUND_LIFT
            };
            if let Some(quads) = runes.get_mut(rune.texture) {
                quads.push_corners(
                    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(corner),
                    [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
                    rune.colour,
                );
            }
        }
        let mut triangles = Quads::default();
        for (corners, colours) in shown.look.triangles() {
            let [a, b, c] = corners.map(world);
            let [ca, cb, cc] = colours;
            triangles.push_shaded([a, b, c, c], [ca, cb, cc, cc]);
        }
        let mut bolts = Quads::default();
        if shown.look.bolts_show() {
            for bolt in shown.look.bolts(&mut dice.0) {
                for pair in bolt.windows(2) {
                    line(
                        &mut bolts,
                        (world(pair[0]), world(pair[1])),
                        BOLT_WIDTH,
                        [1.0; 4],
                    );
                }
            }
        }
        let mut glows = Quads::default();
        let middle = world(BigSummon::middle());
        for half in shown.look.glows() {
            glows.push(middle, half * s, 0.0, (Vec2::ZERO, 1.0), SUMMON_GLOW_COLOUR);
        }
        // At its object's place in the order, as the original draws the system (#2188): the
        // runes and the glows each quad where a model's texel at its point of the cell lies, as
        // the original depth tests them against the creatures of its cell; the triangles and the
        // bolts, of no depth test in the original, at one depth before a creature standing there
        // (#2220, #4081).
        let origin = place.translation();
        let order = orders.drawn_at(origin);
        let before = orders.before_at(origin);
        let [mut plain, mut glowing] = runes;
        for quads in [&mut plain, &mut glowing, &mut glows] {
            quads.in_order(order, origin);
        }
        triangles.at_order(before, origin);
        bolts.at_order(before, origin);
        for (handle, quads) in shown
            .meshes
            .iter()
            .zip([plain, glowing, triangles, bolts, glows])
        {
            if let Some(mut mesh) = meshes.get_mut(handle) {
                quads.into_mesh(&mut mesh);
            }
        }
    }
}

/// The summonings' sights.
pub struct SummonLooksPlugin;

impl Plugin for SummonLooksPlugin {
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

    /// An app that makes and runs the sights at frames of a twentieth of a second, of no texture,
    /// the hero of the type `hero`.
    fn app(hero: u32) -> App {
        let mut app = App::new();
        let mut kind = crate::hero::Hero::new(String::new(), Default::default(), Vec3::ZERO);
        kind.creature = hero;
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )))
            .insert_resource(kind)
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<Effect>>()
            .init_resource::<Assets<bevy::render::storage::ShaderBuffer>>()
            .init_resource::<crate::models::Anchors>()
            .init_resource::<Looks>()
            .init_resource::<Dice>()
            .add_systems(Update, (make, run).chain());
        app
    }

    /// The quads of the mesh `mesh`, each its corners and their colours, the one quad of no size
    /// that an empty mesh holds left out.
    fn quads(app: &App, mesh: &Handle<Mesh>) -> Vec<([Vec3; 4], [[f32; 4]; 4])> {
        let mesh = app.world().resource::<Assets<Mesh>>().get(mesh).unwrap();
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
                (
                    std::array::from_fn(|k| Vec3::from_array(corners[k])),
                    std::array::from_fn(|k| colours[k]),
                )
            })
            .collect()
    }

    /// A creature of the type `creature`.
    fn mind(creature: u32) -> crate::ai::Mind {
        crate::ai::Mind::new(
            Vec3::ZERO,
            0,
            (false, false),
            None,
            [10.0, 20.0],
            (creature, 2),
        )
    }

    #[test]
    fn a_summoning_takes_its_casters_colour_and_a_heros_lays_the_runes_of_its_kind() {
        // The FX event 4's `+0x3C`, the colour of its caster's type (`0x427130`), and its `+0xA9`,
        // 0 for a hero's (docs/re/effects.md, "The summoning"): the Wood Elf's green, the
        // Vampiress's red with her runes, a creature's violet with none.
        let mut app = app(5);
        let hero = app.world_mut().spawn(crate::hero::Body::standing()).id();
        let goblin = app.world_mut().spawn(mind(76)).id();
        spawn(&mut app.world_mut().commands(), Vec3::ZERO, hero);
        spawn(&mut app.world_mut().commands(), Vec3::X * 100.0, goblin);
        app.world_mut().flush();
        app.update();
        app.world_mut().resource_mut::<crate::hero::Hero>().creature = 6;
        spawn(&mut app.world_mut().commands(), Vec3::X * 200.0, hero);
        app.world_mut().flush();
        app.update();
        let world = app.world_mut();
        let mut made: Vec<(f32, [f32; 4], usize, bool)> = world
            .query::<(&Shown, &Transform)>()
            .iter(world)
            .map(|(shown, at)| {
                let (_, [middle, ..]) = shown.look.triangles()[0];
                (
                    at.translation.x,
                    middle,
                    shown.look.runes().len(),
                    shown.vampiress,
                )
            })
            .collect();
        made.sort_by(|a, b| a.0.total_cmp(&b.0));
        let colour = |[r, g, b]: [u8; 3]| [r, g, b, 0xAA].map(|c| f32::from(c) / 255.0);
        assert_eq!(
            made,
            [
                (0.0, colour([0x40, 0xFF, 0x40]), 4, false),
                (100.0, colour([0xE7, 0x49, 0xFF]), 0, false),
                (200.0, colour([0xFF, 0x48, 0x48]), 4, true),
            ]
        );
    }

    #[test]
    fn a_summoning_swells_its_light_bolts_as_its_creature_comes_and_ends_at_pi_seconds() {
        // `0x769C60` and `0x769FC0` (docs/re/effects.md, "The summoning"): its world light
        // `⌊100·(1 − cos φ)⌋`; its bolts while φ lies within 2.9 and 3.4, ten of six points; it
        // ends as φ passes 6.28; a hero's runes flat on the ground, the plain pair black at the
        // alpha `⌊127k⌋`, the glowing pair grey at it; ten triangles from its middle 20 over its
        // place at the alpha `0xAA` to their rim at none; two glows at the middle.
        let mut app = app(5);
        let hero = app.world_mut().spawn(crate::hero::Body::standing()).id();
        let at = Vec3::new(50.0, 3.0, 50.0);
        spawn(&mut app.world_mut().commands(), at, hero);
        app.world_mut().flush();
        app.update();
        let s = iso::MODEL_SCALE;
        let (mut most, mut bolts, mut last) = (0.0f32, Vec::new(), 0.0);
        loop {
            let world = app.world_mut();
            let Some((light, meshes, look)) = world
                .query::<(&Shown, &crate::daynight::Light)>()
                .iter(world)
                .next()
                .map(|(shown, light)| (light.0, shown.meshes.clone(), shown.look.clone()))
            else {
                break;
            };
            last = app.world().resource::<Time>().elapsed_secs();
            assert_eq!(light, look.light());
            most = most.max(light);
            let [plain, glowing, triangles, lines, glows] =
                meshes.each_ref().map(|mesh| quads(&app, mesh));
            if !lines.is_empty() {
                assert_eq!(lines.len(), 10 * 5);
                bolts.push(last);
            }
            if (last - 0.5).abs() < 1e-3 {
                let alpha = (127.0 * look.swell()).floor() / 255.0;
                assert!(alpha > 0.0);
                for (runes, colour) in [
                    (&plain, [0.0, 0.0, 0.0, alpha]),
                    (&glowing, [alpha, alpha, alpha, 1.0]),
                ] {
                    assert_eq!(runes.len(), 2);
                    for (corners, colours) in runes {
                        assert!(
                            corners
                                .iter()
                                .all(|c| (c.y - iso::GROUND_LIFT).abs() < 1e-4)
                        );
                        assert_eq!(*colours, [colour; 4]);
                    }
                }
                assert_eq!(triangles.len(), 10);
                let middle = Vec3::Y * 20.0 * s;
                let [r, g, b] = summon_colour(5);
                for (corners, colours) in &triangles {
                    assert!(corners[0].distance(middle) < 1e-4, "{}", corners[0]);
                    let rim = [r, g, b, 0.0];
                    assert_eq!(*colours, [[r, g, b, 170.0 / 255.0], rim, rim, rim]);
                }
                assert_eq!(glows.len(), 2);
                for (corners, colours) in &glows {
                    let centre = corners.iter().sum::<Vec3>() / 4.0;
                    assert!(centre.distance(middle) < 1e-4, "{centre}");
                    assert_eq!(*colours, [SUMMON_GLOW_COLOUR; 4]);
                }
            }
            app.update();
            assert!(last < 5.0);
        }
        assert!((199.0..=200.0).contains(&most), "{most}");
        let (first, end) = (bolts[0], bolts[bolts.len() - 1]);
        assert!(
            (1.4..=1.5).contains(&first) && (1.65..1.72).contains(&end),
            "{bolts:?}"
        );
        // Its last frame before φ passes 6.28, at 3.14 s.
        assert!((3.05..3.15).contains(&last), "{last}");
    }

    #[test]
    fn a_summoning_saved_comes_back_at_its_place_in_its_colour_and_runes() {
        // Docs/re/effects.md, "Each frame", "Through a save": its look kept whole, going on as it
        // went with no caster, its runes the Vampiress's as they were.
        let mut look = BigSummon::new(summon_colour(6), true, &mut crate::seed::dice(4));
        look.update(0.5);
        let at = Vec3::new(7.0, 1.0, 3.0);
        let mut world = World::new();
        world.spawn((
            Shown {
                look: look.clone(),
                vampiress: true,
                meshes: std::array::from_fn(|_| Handle::default()),
            },
            Transform::from_translation(at),
        ));
        let kept = saved(&mut world);
        let text = crate::saves::text_of(&kept).unwrap();
        let kept: Vec<SavedLook> = ron::from_str(&text).unwrap();
        // A hero of another type now, of no caster's colour.
        let mut app = app(5);
        again(app.world_mut(), kept);
        let world = app.world_mut();
        world.run_system_once(make).unwrap();
        let made: Vec<(Vec3, f32, BigSummon, bool)> = world
            .query::<(&Transform, &crate::daynight::Light, &Shown)>()
            .iter(world)
            .map(|(place, light, shown)| {
                (
                    place.translation,
                    light.0,
                    shown.look.clone(),
                    shown.vampiress,
                )
            })
            .collect();
        assert_eq!(made, [(at, 0.0, look, true)]);
    }
}
