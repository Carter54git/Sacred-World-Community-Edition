//! The look of the battle fog (#1092; docs/re/effects.md, "The battle fog"): where a fog trap
//! lies (`spells`), where a dryad druid blinks (`creature_casts`) and where a minimummy blinks
//! from and to (`ai`, #2565), `cParticleSystem_battlefog` (868, `0x7707D0`) puffs
//! `PARTICLE_SMOKE03` for its seconds, laid over by its alpha and tinted by the light at it
//! (`opensacred_rules::particles::battle_fog`), its puffs living out after; a blink's two of their
//! variants, the warm one where it leaves and the cool one where it lands (the FX event `0x5C`'s
//! `+0x3C`, #3157), a fog trap's of none. Its layer takes the renderer's wind at each frame
//! (`daynight::Clock::wind`, #3154), which its buoyancy of 0 ± 3 carries its puffs by, both ways.
//! Each fog sounds [`FOG_SOUND`] as it starts, whoever makes it.

use bevy::camera::visibility::NoFrustumCulling;
use bevy::prelude::*;
use opensacred_rules::particles::{System, battle_fog};
use opensacred_rules::spawning::Rng;

use crate::frame::Playing;
use crate::fx::{Effect, Quads, blend_material, empty, particle_texture};
use crate::game::{AppState, Data};
use crate::iso;

/// A fog to make at the place `at` for `seconds`, of its variant.
#[derive(Component)]
struct Unmade {
    at: Vec3,
    seconds: f32,
    variant: Variant,
}

/// A fog: its puffs, their dice, its seconds, its variant, and its mesh; it ends as its sector
/// leaves the 3 × 3 about the hero, as the original's 868, of no system flags, does (`EndsIdle`).
#[derive(Component)]
#[require(crate::sectors::EndsIdle)]
struct Fog {
    puffs: System,
    dice: Rng,
    seconds: f32,
    variant: Variant,
    mesh: Handle<Mesh>,
}

/// A battle fog as a save keeps it (#3778): its place, its seconds and variant, and its puffs and
/// dice; a load makes it again there, going on as it went.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename = "SavedBattleFog")]
pub struct SavedLook {
    at: Vec3,
    seconds: f32,
    variant: Variant,
    shown: (System, Rng),
}

/// The battle fogs in `world` as a save keeps them (#3778).
pub(crate) fn saved(world: &mut World) -> Vec<SavedLook> {
    let mut fogs = world.query::<(&Fog, &Transform)>();
    fogs.iter(world)
        .map(|(fog, at)| SavedLook {
            at: at.translation,
            seconds: fog.seconds,
            variant: fog.variant,
            shown: (fog.puffs.clone(), fog.dice.clone()),
        })
        .collect()
}

/// Makes a loaded save's battle fogs again (#3778).
pub(crate) fn again(world: &mut World, fogs: Vec<SavedLook>) {
    for saved in fogs {
        world.spawn((
            Unmade {
                at: saved.at,
                seconds: saved.seconds,
                variant: saved.variant,
            },
            crate::fx::Resumes(saved.shown),
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// A battle fog's variant, its event's `+0x3C` (`0x7709F0`): a fog trap's of none, a blink's warm
/// one where it leaves (1) and its cool one where it lands (2) (`0x4D9166`, `0x4D929A`; the dryad
/// druid's `0x4D6533`, `0x4D6663`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum Variant {
    Plain = 0,
    Leaves = 1,
    Lands = 2,
}

/// The fogs' systems by their variants and their material, made as the first fog rises; no
/// material where its texture is missing.
#[derive(Resource)]
struct Looks {
    fogs: [opensacred_rules::particles::Fire; 3],
    material: Option<Option<Handle<Effect>>>,
}

impl Looks {
    /// The system of the variant `variant`.
    fn fog(&self, variant: Variant) -> &opensacred_rules::particles::Fire {
        &self.fogs[variant as usize]
    }
}

impl Default for Looks {
    fn default() -> Self {
        Self {
            fogs: [battle_fog(0), battle_fog(1), battle_fog(2)],
            material: None,
        }
    }
}

/// The seed of the fogs' `rand()` (**estimate**: any).
const SEED: usize = 0x364;

/// The fog's sound as its system starts, at its place (`0x7709F0`): `DELF_SCHLACHTENNEBEL`.
const FOG_SOUND: u32 = 2055;

/// A battle fog of `variant` rising at the place `at` on the ground for `seconds` (`spells`,
/// `creature_casts`, `ai`).
pub(crate) fn rise(commands: &mut Commands, at: Vec3, seconds: f32, variant: Variant) {
    commands.spawn((
        Unmade {
            at,
            seconds,
            variant,
        },
        DespawnOnExit(AppState::InGame),
    ));
}

/// Makes each fog asked for, with its sound ([`FOG_SOUND`]) unless a load resumes it
/// (`0x7709F0`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources as arguments"
)]
fn make(
    mut commands: Commands,
    unmade: Query<(Entity, &Unmade, Option<&crate::fx::Resumes<(System, Rng)>>)>,
    mut looks: ResMut<Looks>,
    (data, assets, mut materials, mut meshes): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
    ),
    mut points: MessageWriter<crate::sfx::PlayAt>,
) {
    for (
        entity,
        &Unmade {
            at,
            seconds,
            variant,
        },
        resumed,
    ) in &unmade
    {
        let fog = looks.fog(variant);
        let (texture, blend) = (fog.texture, fog.blends.first().copied());
        let material = looks
            .material
            .get_or_insert_with(|| {
                let image = data
                    .as_ref()
                    .and_then(|data| particle_texture(&data.0.assets, &assets, texture));
                if image.is_none() {
                    warn!("battle fogs: no texture {texture}; the fog is not drawn");
                }
                image.zip(blend).map(|(image, blend)| {
                    materials.add(crate::fx::among_objects(blend_material(image, blend)))
                })
            })
            .clone();
        commands.entity(entity).despawn();
        if resumed.is_none() {
            points.write(crate::sfx::PlayAt {
                sound: crate::sfx::Of::Id(FOG_SOUND),
                point: at,
                rate: (0.5, crate::sfx::Roll::None),
                factor: 1.0,
            });
        }
        let mesh = meshes.add(empty());
        let index = usize::try_from(entity.index_u32()).unwrap_or(0);
        // A loaded fog goes on as it went (#3778).
        let (puffs, dice) = match resumed {
            Some(crate::fx::Resumes(shown)) => shown.clone(),
            None => (
                System::new(looks.fog(variant).count),
                crate::seed::dice(SEED ^ index),
            ),
        };
        let mut fog = commands.spawn((
            Fog {
                puffs,
                dice,
                seconds,
                variant,
                mesh: mesh.clone(),
            },
            Transform::from_translation(at),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ));
        // Tinted by the light at it: drawn with the world under the night's pass.
        if let Some(material) = material {
            fog.with_child((
                Mesh3d(mesh),
                MeshMaterial3d(material),
                Transform::IDENTITY,
                NoFrustumCulling,
            ));
        }
    }
}

/// Runs each fog a frame on (`0x770700`): its puffs aged, carried by the renderer's wind, and new
/// ones for its seconds; then it goes with its last.
fn drift(
    mut commands: Commands,
    (time, clock): (Res<Time>, Option<Res<crate::daynight::Clock>>),
    looks: Res<Looks>,
    mut fogs: Query<(Entity, &mut Fog, &GlobalTransform)>,
    (mut meshes, orders): (ResMut<Assets<Mesh>>, crate::fx::Orders),
) {
    let dt = time.delta_secs().min(0.1);
    let wind = clock
        .as_deref()
        .map_or([0.0; 3], crate::daynight::Clock::wind);
    for (entity, mut puffs, place) in &mut fogs {
        let puffs = &mut *puffs;
        let fog = looks.fog(puffs.variant);
        let layers: Vec<_> = fog.layers.iter().map(|layer| layer.blown(wind)).collect();
        puffs.puffs.update(dt, &layers);
        if puffs.puffs.clock < puffs.seconds {
            puffs
                .puffs
                .emit(&fog.blocks, &layers, fog.count, &mut puffs.dice);
        } else if puffs.puffs.particles.is_empty() {
            commands.entity(entity).despawn();
            continue;
        }
        if let Some(mut mesh) = meshes.get_mut(&puffs.mesh) {
            // At its object's place in the order, as the original draws the system (#2188).
            let origin = place.translation();
            let mut quads = quads(fog, &puffs.puffs);
            quads.in_order(orders.at(origin), origin);
            quads.into_mesh(&mut mesh);
        }
    }
}

/// The quads of a fog's puffs in the systems' frame (docs/re/effects.md, "Their flight"): its
/// spread of 30 along the screen's horizontal and 80 down it, each puff its frame of the 2 × 2,
/// turned, in the ramp's colour at its life.
fn quads(fog: &opensacred_rules::particles::Fire, puffs: &System) -> Quads {
    let s = iso::MODEL_SCALE;
    let (across, down) = iso::fx_axes();
    let grid = fog.grid.max(1);
    let side = 1.0 / f32::from(grid);
    let mut quads = Quads::default();
    for puff in &puffs.particles {
        let [x, y, z] = puff.place;
        let frame = Vec2::new(
            f32::from(puff.frame % grid),
            f32::from(puff.frame / grid % grid),
        ) * side;
        quads.push(
            (across * x + down * y + Vec3::Y * z) * s,
            puff.size * s,
            puff.angle,
            (frame, side),
            fog.ramps[0].at(puff.life),
        );
    }
    quads
}

/// The battle fogs' looks.
pub struct BattleFogsPlugin;

impl Plugin for BattleFogsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>().add_systems(
            Update,
            (make, drift)
                .chain()
                .in_set(Playing)
                .run_if(in_state(AppState::InGame)),
        );
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::mesh::VertexAttributeValues;
    use bevy::time::TimeUpdateStrategy;
    use opensacred_rules::particles::Particle;

    use super::*;

    /// The sounds played at points, each its id and its point.
    #[derive(Resource, Default)]
    struct Heard(Vec<(u32, Vec3)>);

    fn hear(mut points: MessageReader<crate::sfx::PlayAt>, mut heard: ResMut<Heard>) {
        heard
            .0
            .extend(points.read().filter_map(|play| match play.sound {
                crate::sfx::Of::Id(id) => Some((id, play.point)),
                crate::sfx::Of::Profile(..) => None,
            }));
    }

    /// An app that makes and runs the fogs at frames of a tenth of a second, of no texture.
    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<Effect>>()
            .init_resource::<Assets<bevy::render::storage::ShaderBuffer>>()
            .init_resource::<crate::models::Anchors>()
            .init_resource::<Looks>()
            .add_message::<crate::sfx::PlayAt>()
            .init_resource::<Heard>()
            .add_systems(Update, (make, drift, hear).chain());
        app
    }

    /// The fog in `app`: its place, its variant and its puffs' lives.
    fn fog(app: &mut App) -> Option<(Vec3, Variant, Vec<f32>)> {
        let world = app.world_mut();
        world
            .query::<(&Fog, &Transform)>()
            .iter(world)
            .next()
            .map(|(fog, at)| {
                let lives = fog.puffs.particles.iter().map(|puff| puff.life).collect();
                (at.translation, fog.variant, lives)
            })
    }

    /// Runs `app` until `seconds` have passed since its start.
    fn run_to(app: &mut App, seconds: f32) {
        while app.world().resource::<Time>().elapsed_secs() < seconds - 1e-4 {
            app.update();
        }
    }

    #[test]
    fn a_fogs_puffs_take_their_variants_ramp_and_each_its_frame_of_the_two_by_two() {
        // The start `0x7709F0` and the draw `0x7707D0` (docs/re/effects.md, "The battle fog"):
        // the ramp from the variant's colour, 1 (193, 183, 173) and 2 (173, 183, 193) at an alpha
        // of 150, else a grey of 120 at none, in 256ths; each puff its frame of the 2 × 2.
        let looks = Looks::default();
        let mut puffs = System::new(4);
        puffs.particles = (0..4)
            .map(|frame| Particle {
                place: [0.0; 3],
                velocity: [0.0; 3],
                buoyancy: 0.0,
                size: 60.0,
                life: 255.0,
                angle: 0.0,
                spin: 0.0,
                layer: 0,
                frame,
                colour: [1.0; 3],
            })
            .collect();
        for (variant, start) in [
            (Variant::Plain, [120, 120, 120, 0]),
            (Variant::Leaves, [193, 183, 173, 150]),
            (Variant::Lands, [173, 183, 193, 150]),
        ] {
            let mut mesh = empty();
            quads(looks.fog(variant), &puffs).into_mesh(&mut mesh);
            let (
                Some(VertexAttributeValues::Float32x4(colours)),
                Some(VertexAttributeValues::Float32x2(uvs)),
            ) = (
                mesh.attribute(Mesh::ATTRIBUTE_COLOR),
                mesh.attribute(Mesh::ATTRIBUTE_UV_0),
            )
            else {
                panic!("a mesh of no quads");
            };
            // Each byte over 256, kept by the ramp as its byte truncated, `⌊255·c/256⌋`.
            let start = start.map(|c: u8| f32::from(u16::from(c) * 255 / 256) / 255.0);
            assert!(colours.iter().all(|&colour| colour == start), "{variant:?}");
            for (frame, uvs) in uvs.chunks(4).enumerate() {
                let corner = [frame % 2, frame / 2].map(|k| if k == 0 { 0.0 } else { 0.5 });
                let low = uvs
                    .iter()
                    .fold([1.0f32; 2], |a, b| [a[0].min(b[0]), a[1].min(b[1])]);
                let high = uvs
                    .iter()
                    .fold([0.0f32; 2], |a, b| [a[0].max(b[0]), a[1].max(b[1])]);
                assert_eq!((low, high), (corner, corner.map(|c| c + 0.5)), "{frame}");
            }
        }
    }

    #[test]
    fn a_battle_fog_puffs_at_its_place_for_its_seconds_and_goes_with_its_last_puff() {
        // The start `0x7709F0` and the run `0x770700` (docs/re/effects.md, "The battle fog"): a
        // puff every 0.3 s for its seconds, each living 5.1 s (the life −50 a second); then it
        // lives while a puff does.
        let mut app = app();
        let at = Vec3::new(30.0, 2.0, 40.0);
        rise(&mut app.world_mut().commands(), at, 1.0, Variant::Leaves);
        app.world_mut().flush();
        run_to(&mut app, 0.95);
        let (place, variant, lives) = fog(&mut app).unwrap();
        assert_eq!((place, variant), (at, Variant::Leaves));
        // Its start sounds once at its place, whoever made it.
        assert_eq!(app.world().resource::<Heard>().0, [(FOG_SOUND, at)]);
        assert!(lives.len() >= 3, "{lives:?}");
        // None born past its second: at 4 s each has lived three at least.
        run_to(&mut app, 4.0);
        let (.., lives) = fog(&mut app).unwrap();
        assert!(!lives.is_empty());
        assert!(
            lives.iter().all(|&life| life <= 255.0 - 50.0 * 3.0 + 1e-3),
            "{lives:?}"
        );
        run_to(&mut app, 5.5);
        assert!(fog(&mut app).is_some());
        run_to(&mut app, 6.3);
        assert!(fog(&mut app).is_none());
    }

    #[test]
    fn a_battle_fogs_puffs_drift_both_ways_on_the_renderers_wind() {
        // The run `0x770700` (docs/re/effects.md, "The battle fog", "The renderer's wind"): its
        // layer takes the wind, `(1.2, 0, 0)` at midnight, by which a puff's buoyancy of 0 ± 3
        // carries it along the screen's horizontal, a falling one along it, a rising one against.
        let puffs = |clock: Option<crate::daynight::Clock>| {
            let mut app = app();
            if let Some(clock) = clock {
                app.insert_resource(clock);
            }
            let mesh = app.world_mut().resource_mut::<Assets<Mesh>>().add(empty());
            app.world_mut().spawn((
                Fog {
                    puffs: System::new(battle_fog(0).count),
                    dice: crate::seed::dice(7),
                    seconds: 3.0,
                    variant: Variant::Plain,
                    mesh,
                },
                Transform::default(),
                GlobalTransform::default(),
            ));
            run_to(&mut app, 3.0);
            let world = app.world_mut();
            let fog = world.query::<&Fog>().single(world).unwrap();
            fog.puffs
                .particles
                .iter()
                .map(|puff| (puff.place, puff.buoyancy))
                .collect::<Vec<_>>()
        };
        let calm = puffs(None);
        let windy = puffs(Some(crate::daynight::Clock::at(0, 0)));
        assert_eq!(calm.len(), windy.len());
        assert!(calm.len() > 5);
        let (mut along, mut against) = (0, 0);
        for (&([x, y, z], g), &([wx, wy, wz], wg)) in calm.iter().zip(&windy) {
            assert_eq!((y, z, g), (wy, wz, wg));
            match (wx - x) * g {
                d if d > 1e-3 => along += 1,
                d if d < -1e-3 => against += 1,
                _ => {}
            }
        }
        assert!(along > 0 && against == 0, "{along} {against}");
        let ways = calm.iter().filter(|(_, g)| *g > 0.0).count();
        assert!(ways > 0 && ways < calm.len(), "{ways}");
    }

    #[test]
    fn a_battle_fog_saved_comes_back_at_its_place_its_puffs_as_they_were() {
        // Docs/re/effects.md, "Each frame", "Through a save": its particles, its place and its
        // timers come back, its start not run again.
        let fire = battle_fog(2);
        let mut puffs = System::new(fire.count);
        let mut dice = crate::seed::dice(5);
        for _ in 0..10 {
            puffs.update(0.1, &fire.layers);
            puffs.emit(&fire.blocks, &fire.layers, fire.count, &mut dice);
        }
        assert!(!puffs.particles.is_empty());
        let at = Vec3::new(12.0, 3.0, 45.0);
        let mut world = World::new();
        world.spawn((
            Fog {
                puffs: puffs.clone(),
                dice: dice.clone(),
                seconds: 4.0,
                variant: Variant::Lands,
                mesh: Handle::default(),
            },
            Transform::from_translation(at),
        ));
        let kept = saved(&mut world);
        let text = crate::saves::text_of(&kept).unwrap();
        let kept: Vec<SavedLook> = ron::from_str(&text).unwrap();
        let mut app = app();
        again(app.world_mut(), kept);
        app.update();
        // Its start not run again, it sounds not.
        assert!(app.world().resource::<Heard>().0.is_empty());
        let world = app.world_mut();
        let made: Vec<(Vec3, f32, Variant, System, Rng)> = world
            .query::<(&Fog, &Transform)>()
            .iter(world)
            .map(|(fog, place)| {
                (
                    place.translation,
                    fog.seconds,
                    fog.variant,
                    fog.puffs.clone(),
                    fog.dice.clone(),
                )
            })
            .collect();
        assert_eq!(made, [(at, 4.0, Variant::Lands, puffs, dice)]);
    }
}
