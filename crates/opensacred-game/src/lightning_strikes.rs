//! The look of the lightning 13 (#1092; docs/re/effects.md, "The lightning"): at what it strikes,
//! `cParticleSystem_lightningStrike` draws (798, `0x77D000`) three bolts rising from it out of the
//! screen for 0.25 s, each of segments 250 high slanting at random and its strip of
//! `FX_LIGHTSTRIKE05` turned over at random at each draw, a glow for 0.1 s and a burst of sparks
//! (`opensacred_rules::particles::{LightningBolt, lightning_sparks}`, by `puffs`), all added
//! whole and untinted by the night, its light of 200 while its sparks fall; a creature's of
//! `FX_LIGHTSTRIKE06` in violet (`+0xA9`). The system stands at the struck creature's
//! `Bip01 Neck`, else its root, following it while it lives (the FX event `0x1F`, its flags
//! `0x1200`): the bolts' foot, the sparks' burst and the glow 2 under it (#3156). Its bolts and
//! its glow, which the original draws with their depth not tested (`0x77D000`), lie at one depth
//! of its place in the order, before the struck creature's whole model (`fx::Orders::before`,
//! `fx::Quads::at_order`, #3156, #4081; docs/decisions/drawing.md, "Effects at their bearers'
//! places"): over the creature and what the order draws before it, under what it draws after.

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::prelude::*;
use opensacred_rules::particles::{self, LightningBolt, lightning_sparks};
use opensacred_rules::spawning::Rng;

use crate::frame::Playing;
use crate::fx::{
    BoneMesh, BoneMeshes, Effect, LaidApart, Quads, empty, particle_texture, repeated_texture,
    whole_material,
};
use crate::game::{AppState, Data};
use crate::{daynight, iso};

/// How many segments a bolt rises by: past the top of the screen at the farthest zoom, where the
/// original's stops (`0x6251E0`), always (docs/decisions/drawing.md, "Lightning always of twelve
/// segments").
const SEGMENTS: u16 = 12;

/// How long a lightning lives: as long as its sparks (the life −250 a second).
const LIVES: f32 = 255.0 / 250.0;

/// A lightning to make at the creature `target`, else at the place `at`, a hero's or a
/// creature's.
#[derive(Component)]
struct Unmade {
    target: Option<Entity>,
    at: Vec3,
    hero: bool,
}

/// A lightning: its clock, its bolts, its kind (0 a hero's, 1 a creature's), its dice of the
/// strips' turns, its lamp, its parts' meshes, the bolts' and the glow's, the struck
/// creature's neck (or root) that it follows, and the struck creature.
#[derive(Component)]
struct Strike {
    clock: f32,
    bolts: [LightningBolt; particles::LIGHTNING_BOLTS],
    kind: usize,
    dice: Rng,
    lamp: Entity,
    parts: [Handle<Mesh>; 2],
    follows: Option<Entity>,
    struck: Option<Entity>,
}

/// A lightning's kept state: its clock, its bolts and its dice.
type StrikeState = (f32, [LightningBolt; particles::LIGHTNING_BOLTS], Rng);

/// A lightning as a save keeps it (#3812, the epic #3753): the struck creature by its name, its
/// place, whether a hero's, and its state; a load makes it again at its creature's neck, else
/// its place, going on as it went.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedStrike {
    #[serde(with = "crate::names::optional")]
    struck: Option<Entity>,
    at: Vec3,
    hero: bool,
    kept: StrikeState,
}

impl bevy::ecs::entity::MapEntities for SavedStrike {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.struck = self.struck.map(|struck| mapper.get_mapped(struck));
    }
}

/// The lightnings in `world` as a save keeps them (#3812).
pub(crate) fn saved(world: &mut World) -> Vec<SavedStrike> {
    let mut strikes = world.query::<(&Strike, &Transform)>();
    strikes
        .iter(world)
        .map(|(strike, at)| SavedStrike {
            struck: strike.struck,
            at: at.translation,
            hero: strike.kind == 0,
            kept: (strike.clock, strike.bolts, strike.dice.clone()),
        })
        .collect()
}

/// Makes a loaded save's lightnings again (#3812).
pub(crate) fn again(world: &mut World, strikes: Vec<SavedStrike>) {
    for saved in strikes {
        world.spawn((
            Unmade {
                target: crate::names::found(saved.struck),
                at: saved.at,
                hero: saved.hero,
            },
            crate::fx::Resumes(saved.kept),
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// How far under the system's first point its glow lies, in the models' units (`0x77D000`).
const GLOW_UNDER: f32 = 2.0;

/// The bolts' materials, a hero's and a creature's, and the glow's, made as the first lightning
/// strikes; none where a texture is missing.
#[derive(Resource, Default)]
struct Materials(Option<[Option<Handle<Effect>>; 3]>);

/// The lightnings' dice.
#[derive(Resource)]
struct Rolls(Rng);

impl Default for Rolls {
    fn default() -> Self {
        Self(crate::seed::dice(0x31E))
    }
}

/// A lightning striking the creature `target` at the place `at`, a hero's or a creature's
/// (`spells`, `creature_casts`).
pub(crate) fn strike(commands: &mut Commands, target: Entity, at: Vec3, hero: bool) {
    commands.spawn((
        Unmade {
            target: Some(target),
            at,
            hero,
        },
        DespawnOnExit(AppState::InGame),
    ));
}

/// Makes each lightning asked for (`0x77D5C0`): its sparks, its bolts, its glow and its lamp, at
/// its target's neck, else its root (`0x5A49FD`, `0x44CB80`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources as arguments"
)]
fn make(
    mut commands: Commands,
    unmade: Query<(Entity, &Unmade, Option<&crate::fx::Resumes<StrikeState>>)>,
    mut rolls: ResMut<Rolls>,
    (children, bones, worn): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    (data, assets, mut made, mut materials, mut meshes): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Materials>,
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
    ),
) {
    for (entity, &Unmade { target, at, hero }, resumed) in &unmade {
        // The struck creature's neck, else its root, which the system follows.
        let follows = target.map(|target| {
            crate::making::bone_entity(target, &[crate::making::NECK], &children, (&bones, &worn))
                .unwrap_or(target)
        });
        let at = follows
            .and_then(|follows| bones.get(follows).ok())
            .map_or(at, |(_, place)| place.translation());
        let made = made
            .0
            .get_or_insert_with(|| {
                let mut warned = |image: Option<Handle<Image>>, name: &str| {
                    if image.is_none() {
                        warn!("lightning strikes: no texture {name}; its part is not drawn");
                    }
                    image.map(|image| materials.add(whole_material(image)))
                };
                let assets_dir = data.as_ref().map(|data| data.0.assets.clone());
                let [hero_bolt, creature_bolt] = particles::LIGHTNING_TEXTURES.map(|name| {
                    let image = assets_dir
                        .as_ref()
                        .and_then(|dir| repeated_texture(dir, &assets, name));
                    warned(image, name)
                });
                let glow = assets_dir.as_ref().and_then(|dir| {
                    particle_texture(dir, &assets, particles::LIGHTNING_GLOW_TEXTURE)
                });
                let glow = warned(glow, particles::LIGHTNING_GLOW_TEXTURE);
                [hero_bolt, creature_bolt, glow]
            })
            .clone();
        let kind = usize::from(!hero);
        // A loaded lightning goes on as it went, its sparks kept with the bursts (#3812).
        let kept = resumed.map(|crate::fx::Resumes(kept)| kept.clone());
        if kept.is_none() {
            crate::puffs::spawn(
                &mut commands,
                lightning_sparks(particles::LIGHTNING_COLOURS[kind], &mut rolls.0),
                at,
                follows.map_or(crate::puffs::On::Level(None), crate::puffs::On::Follows),
            );
        }
        let lamp = commands
            .spawn((
                Transform::from_translation(at.with_y(0.0)),
                daynight::Light(particles::LIGHTNING_LIGHT),
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        let parts = [meshes.add(empty()), meshes.add(empty())];
        commands.entity(entity).despawn();
        let strike = commands
            .spawn((
                Transform::from_translation(at),
                Visibility::default(),
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        // Its Direct3D light at its place (`0x77CD70`, `0x77D000`).
        commands.spawn((
            crate::fx_lights::child(crate::fx_lights::PALE_BLUE, crate::fx_lights::HIGH, strike),
            BoneMesh,
        ));
        for (mesh, material) in parts.iter().zip([made[kind].clone(), made[2].clone()]) {
            if let Some(material) = material {
                commands.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                    RenderLayers::layer(iso::UNTINTED),
                    BoneMesh,
                    ChildOf(strike),
                ));
            }
        }
        let (clock, bolts, dice) = kept.unwrap_or_else(|| {
            let index = usize::try_from(strike.index_u32()).unwrap_or(0);
            (
                0.0,
                LightningBolt::three(&mut rolls.0),
                crate::seed::dice(0x31E ^ index),
            )
        });
        commands.entity(strike).insert(Strike {
            clock,
            bolts,
            kind,
            dice,
            lamp,
            parts,
            follows,
            struck: target,
        });
    }
}

/// Runs each lightning a frame on (`0x77CF70`, `0x77D000`): at its creature's neck while it
/// lives, its bolts for 0.25 s, its strips turned at random at each draw, its glow for 0.1 s;
/// once its sparks are gone it goes, its lamp with it.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut strikes: Query<
        (
            Entity,
            &mut Strike,
            (&mut Transform, &mut GlobalTransform),
            Option<&Children>,
        ),
        (Without<daynight::Light>, LaidApart),
    >,
    (places, mut lamps): (
        Query<&GlobalTransform, (Without<Strike>, Without<BoneMesh>, Without<daynight::Light>)>,
        Query<
            (&mut Transform, &mut GlobalTransform),
            (With<daynight::Light>, Without<Strike>, LaidApart),
        >,
    ),
    (mut meshes, orders, mut laid): (ResMut<Assets<Mesh>>, crate::fx::Orders, BoneMeshes),
) {
    let s = iso::MODEL_SCALE;
    let (across, down) = iso::fx_axes();
    let at = |[x, y, z]: [f32; 3]| (across * x + down * y + Vec3::Y * z) * s;
    for (entity, mut strike, (mut place, mut global), parts) in &mut strikes {
        let strike = &mut *strike;
        if let Some(at) = strike.follows.and_then(|follows| places.get(follows).ok()) {
            let origin = at.translation();
            crate::fx::lay(origin, (&mut place, &mut global), parts, &mut laid);
            if let Ok((mut lamp, mut lamp_global)) = lamps.get_mut(strike.lamp) {
                let ground = origin.with_y(0.0);
                lamp.translation = ground;
                *lamp_global = GlobalTransform::from_translation(ground);
            }
        }
        let clock = strike.clock;
        strike.clock += time.delta_secs();
        if clock >= LIVES {
            commands.entity(strike.lamp).despawn();
            commands.entity(entity).despawn();
            continue;
        }
        let colour = particles::LIGHTNING_COLOURS[strike.kind];
        let mut bolts = Quads::default();
        if clock <= particles::LIGHTNING_BOLTS_SHOW {
            for bolt in strike.bolts {
                for k in 0..SEGMENTS {
                    let flip = strike.dice.below(2) == 1;
                    let corners = bolt.segment(k, flip);
                    bolts.push_corners(
                        corners.map(|(corner, _)| at(corner)),
                        corners.map(|(_, [u, v])| Vec2::new(u, v)),
                        [1.0; 4],
                    );
                }
            }
        }
        let mut glow = Quads::default();
        if clock <= particles::LIGHTNING_GLOW_SHOWS {
            glow.push(
                Vec3::NEG_Y * GLOW_UNDER * s,
                particles::LIGHTNING_GLOW_HALF * s,
                0.0,
                (Vec2::ZERO, 1.0),
                colour,
            );
        }
        // At one depth of its object's place in the order, its depth not tested (#3156): after
        // the struck creature's model, which carries it, else at its place.
        let origin = place.translation;
        let order = strike
            .struck
            .and_then(|struck| orders.before(struck))
            .or_else(|| orders.before_at(origin));
        for (handle, mut quads) in strike.parts.iter().zip([bolts, glow]) {
            if let Some(mut mesh) = meshes.get_mut(handle) {
                quads.at_order(order, origin);
                quads.into_mesh(&mut mesh);
            }
        }
    }
}

/// The lightnings' looks.
pub struct LightningStrikesPlugin;

impl Plugin for LightningStrikesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Materials>()
            .init_resource::<Rolls>()
            .add_systems(
                Update,
                make.in_set(Playing).run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                PostUpdate,
                run.after(TransformSystems::Propagate)
                    .before(VisibilitySystems::VisibilityPropagate)
                    .in_set(Playing)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::tests::{centre, looks_app, quads_of, tick};

    /// An app of the lightnings.
    fn lightnings() -> App {
        let mut app = looks_app();
        app.init_resource::<Materials>().init_resource::<Rolls>();
        app
    }

    /// A creature rooted at `root`, its neck's bone at `neck` where it has one.
    fn creature(world: &mut World, root: Vec3, neck: Option<Vec3>) -> (Entity, Option<Entity>) {
        let creature = world.spawn(GlobalTransform::from_translation(root)).id();
        let neck = neck.map(|at| {
            world
                .spawn((
                    Name::new(crate::making::NECK),
                    GlobalTransform::from_translation(at),
                    ChildOf(creature),
                ))
                .id()
        });
        (creature, neck)
    }

    /// Strikes `target` at `at`, a hero's lightning or a creature's, and makes it.
    fn struck(world: &mut World, target: Entity, at: Vec3, hero: bool) {
        let mut commands = world.commands();
        strike(&mut commands, target, at, hero);
        world.flush();
        world.run_system_cached(make).unwrap();
    }

    /// A lightning's state: its entity, place, kind, clock, what it follows, what it struck, its
    /// lamp and its parts.
    type Striking = (
        Entity,
        Vec3,
        usize,
        f32,
        Option<Entity>,
        Option<Entity>,
        Entity,
        [Handle<Mesh>; 2],
    );

    /// The lightnings of `world`.
    fn striking(world: &mut World) -> Vec<Striking> {
        world
            .query::<(Entity, &Strike, &Transform)>()
            .iter(world)
            .map(|(entity, strike, at)| {
                (
                    entity,
                    at.translation,
                    strike.kind,
                    strike.clock,
                    strike.follows,
                    strike.struck,
                    strike.lamp,
                    strike.parts.clone(),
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
    fn a_lightning_strikes_at_the_creatures_neck_and_follows_it_its_sparks_with_it() {
        // docs/re/effects.md, "The lightning", "Where it stands": the FX event `0x1F` takes the
        // target's `Bip01 Neck` and its flags `0x1200` keep the system there at each frame, the
        // bolts' foot, the sparks' burst and the glow with it; its light 200 and its Direct3D
        // point light of (0.8, 0.8, 1.0).
        let mut app = lightnings();
        let world = app.world_mut();
        let neck_at = Vec3::new(500.0, 90.0, 400.0);
        let (goblin, neck) = creature(world, Vec3::new(500.0, 0.0, 400.0), Some(neck_at));
        struck(world, goblin, Vec3::new(500.0, 0.0, 400.0), true);
        assert_eq!(world.query::<&Unmade>().iter(world).count(), 0);
        let [(strike, at, kind, clock, follows, of, lamp, _)] = striking(world).try_into().unwrap();
        assert_eq!(
            (at, kind, clock, follows, of),
            (neck_at, 0, 0.0, neck, Some(goblin))
        );
        assert_eq!(
            lamps(world),
            [(particles::LIGHTNING_LIGHT, neck_at.with_y(0.0))]
        );
        assert!(world.get::<daynight::Light>(lamp).is_some());
        let sparks: Vec<(particles::Burst, Vec3, Option<Entity>)> = world
            .query::<(&crate::puffs::Unmade, &Transform)>()
            .iter(world)
            .map(|(unmade, at)| (unmade.burst().clone(), at.translation, unmade.follows()))
            .collect();
        let [(burst, sparks_at, sparks_follow)] = sparks.as_slice() else {
            panic!("one burst");
        };
        let expected = lightning_sparks(particles::LIGHTNING_COLOURS[0], &mut Rng::of(0, 0, 1));
        assert_eq!((&burst.ramp, burst.particles.len()), (&expected.ramp, 150));
        assert_eq!((*sparks_at, *sparks_follow), (neck_at, neck));
        let lights: Vec<([f32; 3], Entity, u8)> = world
            .query::<&crate::fx_lights::FxLight>()
            .iter(world)
            .map(|light| (light.colour, light.owner, light.priority))
            .collect();
        assert_eq!(
            lights,
            [(crate::fx_lights::PALE_BLUE, strike, crate::fx_lights::HIGH)]
        );
        // The creature staggers on: the lightning, its lamp with it.
        let moved = Vec3::new(560.0, 95.0, 380.0);
        world
            .entity_mut(neck.unwrap())
            .insert(GlobalTransform::from_translation(moved));
        tick(world, 0.1);
        world.run_system_cached(run).unwrap();
        let [(_, at, ..)] = striking(world).try_into().unwrap();
        assert_eq!(at, moved);
        assert_eq!(
            lamps(world),
            [(particles::LIGHTNING_LIGHT, moved.with_y(0.0))]
        );
    }

    #[test]
    fn a_lightning_on_a_creature_without_a_neck_follows_its_root() {
        // docs/re/effects.md, "The lightning", "Where it stands": its `__Root` where the model
        // has no neck (`0x44CB80`).
        let mut app = lightnings();
        let world = app.world_mut();
        let root = Vec3::new(500.0, 0.0, 400.0);
        let (wolf, _) = creature(world, root, None);
        struck(world, wolf, root, false);
        let [(_, at, kind, _, follows, ..)] = striking(world).try_into().unwrap();
        assert_eq!((at, kind, follows), (root, 1, Some(wolf)));
        let moved = Vec3::new(450.0, 0.0, 470.0);
        world
            .entity_mut(wolf)
            .insert(GlobalTransform::from_translation(moved));
        tick(world, 0.1);
        world.run_system_cached(run).unwrap();
        let [(_, at, ..)] = striking(world).try_into().unwrap();
        assert_eq!(at, moved);
    }

    #[test]
    fn a_lightnings_bolts_show_a_quarter_second_its_glow_a_tenth_and_it_goes_with_its_sparks() {
        // docs/re/effects.md, "The lightning" (`0x77CF70`, `0x77D000`): three bolts of 250-high
        // segments rising from its place out of the screen while its bolt is on, 0.25 s; a glow of
        // the half side 25 in its colour 2 under its first point while its glow is on, 0.1 s;
        // it lives while a spark does, 1.02 s.
        let s = iso::MODEL_SCALE;
        for hero in [true, false] {
            let mut app = lightnings();
            let world = app.world_mut();
            let neck_at = Vec3::new(500.0, 90.0, 400.0);
            let (goblin, _) = creature(world, Vec3::new(500.0, 0.0, 400.0), Some(neck_at));
            struck(world, goblin, neck_at, hero);
            let [(.., parts)] = striking(world).try_into().unwrap();
            let colour = particles::LIGHTNING_COLOURS[usize::from(!hero)];
            for frame in 0..14_u8 {
                // The frame draws at its clock before the frame's time.
                let clock = 0.1 * f32::from(frame);
                tick(world, 0.1);
                world.run_system_cached(run).unwrap();
                if clock >= 255.0 / 250.0 {
                    assert!(
                        striking(world).is_empty() && lamps(world).is_empty(),
                        "{clock}"
                    );
                    continue;
                }
                assert_eq!(lamps(world).len(), 1, "{clock}");
                let [bolts, glow] = parts.each_ref().map(|part| quads_of(world, part));
                if clock <= 0.25 {
                    assert_eq!(bolts.len(), 3 * usize::from(SEGMENTS), "{clock}");
                    for bolt in bolts.chunks(usize::from(SEGMENTS)) {
                        // Its foot at the system's place, 20 wide, its top 12 segments up.
                        let (foot, _) = bolt[0];
                        assert!(((foot[0] + foot[1]) * 0.5).length() < 1e-3);
                        assert!((foot[0].distance(foot[1]) - 20.0 * s).abs() < 1e-3);
                        let (top, _) = bolt[usize::from(SEGMENTS) - 1];
                        let high = 250.0 * f32::from(SEGMENTS) * s;
                        assert!((top[2].y - high).abs() < 1e-2, "{}", top[2].y);
                        assert!(bolt.iter().all(|(_, colours)| *colours == [[1.0; 4]; 4]));
                    }
                } else {
                    assert!(bolts.is_empty(), "{clock}");
                }
                if clock <= 0.1 {
                    let [(corners, colours)] = glow.try_into().unwrap();
                    assert_eq!(colours, [colour; 4]);
                    assert!(centre(&corners).distance(Vec3::NEG_Y * 2.0 * s) < 1e-3);
                    let half = (corners[0] - centre(&corners)).length();
                    assert!((half - 25.0 * s * std::f32::consts::SQRT_2).abs() < 1e-3);
                } else {
                    assert!(glow.is_empty(), "{clock}");
                }
            }
        }
    }

    #[test]
    fn a_lightning_saved_goes_on_at_its_creatures_neck_with_no_second_burst() {
        // #3812: the struck creature by its name, its place, whose and its state; its sparks
        // kept with the bursts.
        use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
        let mut app = lightnings();
        app.add_plugins(NamesPlugin);
        let world = app.world_mut();
        let neck_at = Vec3::new(500.0, 90.0, 400.0);
        let (goblin, _) = creature(world, Vec3::new(500.0, 0.0, 400.0), Some(neck_at));
        world.entity_mut(goblin).insert(Named(Id::Born(5)));
        struck(world, goblin, neck_at, false);
        for _ in 0..2 {
            tick(world, 0.1);
            world.run_system_cached(run).unwrap();
        }
        let kept: Vec<StrikeState> = world
            .query::<&Strike>()
            .iter(world)
            .map(|strike| (strike.clock, strike.bolts, strike.dice.clone()))
            .collect();
        let strikes = saved(world);
        let mut refs = Refs::default();
        let mut saving = Saving {
            world: &*world,
            refs: &mut refs,
        };
        let strikes: Vec<SavedStrike> = strikes
            .into_iter()
            .map(|strike| mapped(strike, &mut saving))
            .collect();
        let text = crate::saves::text_of(&(&refs, &strikes)).unwrap();
        let (refs, strikes): (Refs, Vec<SavedStrike>) = ron::from_str(&text).unwrap();
        let mut loaded = lightnings();
        loaded.add_plugins(NamesPlugin);
        let world = loaded.world_mut();
        world.spawn_batch((0..3).map(|_| ()));
        let neck_again = Vec3::new(520.0, 92.0, 410.0);
        let (goblin, neck) = creature(world, Vec3::new(520.0, 0.0, 410.0), Some(neck_again));
        world.entity_mut(goblin).insert(Named(Id::Born(5)));
        let mut loading = Loading {
            refs: &refs,
            names: world.resource::<Names>(),
            lost: 0,
        };
        let strikes: Vec<SavedStrike> = strikes
            .into_iter()
            .map(|strike| mapped(strike, &mut loading))
            .collect();
        again(world, strikes);
        world.run_system_cached(make).unwrap();
        let [(_, at, kind, _, follows, of, ..)] = striking(world).try_into().unwrap();
        assert_eq!((at, kind, follows, of), (neck_again, 1, neck, Some(goblin)));
        let resumed: Vec<StrikeState> = world
            .query::<&Strike>()
            .iter(world)
            .map(|strike| (strike.clock, strike.bolts, strike.dice.clone()))
            .collect();
        assert_eq!(resumed, kept);
        assert_eq!(
            world.query::<&crate::puffs::Unmade>().iter(world).count(),
            0
        );
    }
}
