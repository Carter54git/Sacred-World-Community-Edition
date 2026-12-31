//! The FX objects' particle systems (#1092; docs/re/effects.md): the world's fires and smokes, the
//! smoke class's variants 1 to 13 (the chimneys' smokes 771, 810 and 811, the fire smokes
//! `FX_FI_SMOKE_*` 812, 813 and 876, the geyser 879, the lavas' smokes 882 and 881, the fires
//! `FX_FIRE_L` 884 to 886 and the magic fire 904) that the scripts' `CreateObj` places with their
//! heights (`npcs`). Each runs its particles by `opensacred_rules::particles` at the frame's time
//! and draws them as the original's billboards (`0x761B00`): a quad of the particle's size facing
//! the camera, turned by its angle, coloured by its layer's ramp at its life, of its variant's
//! texture, each layer added to the frame or laid over it, the chimneys' smokes and the geyser
//! tinted by the night and the rest not; and a fire lights the night by its system's radius
//! (`+0x9C`, docs/re/effects.md, "Lights"). A geyser bursts by its clock, with its sound; the two
//! larger fire smokes and a bursting geyser strike the creatures in them once a second (`scald`,
//! #2518); and the fires' loop plays at the fires near the hero (`crackle`, `0x690420`).
//!
//! The small fires of `cParticleSystem_smallfire`'s variant 2 (878, `FX_SMALLFIRE`, #1808) that
//! six pieces of set 23 leave at each of the hero's steps (`0x63918C`, `sound::HeroStep`): their
//! flames and smoke as the fires', emitted for 8 s and drawn at the top detail alone, over a patch of burnt ground (`FX_GROUNDSTEP`'s
//! frames, added to the frame) for 9 s, a light of 150, the fires' loop at 0.6, and once a second
//! a strike at each living creature hostile to the hero within their reach of the hero's place at
//! the step, of the hero's strength and dexterity (`opensacred_rules::fight::small_fire_damages`,
//! no hit chance, through the resistances); and those that a Big Demon's steps leave, its strikes
//! at the living hostile to it, the hero among them (#3028).
//!
//! The last burnings (#1262), the generic system's variants 7 and 8 that `undead` starts where a
//! fire ghoul or a magic skeleton dies its last death: their flames, emitted for a second, over a
//! scorch on the ground that stays for 10 s and fades.
//!
//! The other effects' modules draw with this one's parts: the particles' material ([`Effect`],
//! #2017) and its makers, the quads of a mesh ([`Quads`]), the particles' textures, and the depth
//! of a system's place in the original's order of drawing ([`Orders`], [`InOrder`], #2178).
//!
//! The smoke class's layers take the renderer's wind at each frame (`0x76E2D0`,
//! `daynight::Clock::wind`, #3154), which carries its rising flames and smokes against it. A fire
//! of flames added and smoke laid over, the steps' small fires among them, draws both as one mesh
//! in the order of their particles' births, switching the blend at each change of layer as the
//! original does (`0x761B00`, [`mixed_material`], #3661; docs/decisions/drawing.md, "A system's
//! particles drawn in the order of their births"), so that a flame born after the smoke about it
//! lies over it whichever way the wind lays them.
//!
//! The small fire's variant 1 is the one that the Daemon's breath leaves at each bounce
//! (`breath`), with no burnt ground, its flames and smoke drawn at every detail. The other classes
//! are their own modules', the small fire's variant 0 `lava_bursts`'s and the torches' flames
//! `torches`'s.

use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::camera::primitives::{Aabb, Frustum};
use bevy::image::{ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology, VertexAttributeValues};
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;
use opensacred_rules::particles::{
    Blend, DEATH_FLAMES_EMIT, Fire, GROUND_GRID, GROUND_HALF, GROUND_TEXTURE, Geyser, Jet,
    Particle, SCORCH_HALF, SMALL_FIRE_EMITS, System, breath_small_fire, death_flames, fire,
    ground_frame, scorch_alpha, scorch_texture, small_fire,
};
use opensacred_rules::spawning::Rng;

use crate::bolt_looks::world;
use crate::fixed_step::LoadTracked as _;
use crate::frame::{Playing, Unpaused};
use crate::game::{AppState, Data};
use crate::{daynight, iso};

/// The seed of the particles' `rand()` (**estimate**: any).
const SEED: usize = 0x76E;

/// A loaded look's state, which its module's making takes in place of a new one (#3773, the
/// epic #3753): a look made of a kept state, or a passing sight made again by a load.
#[derive(Component)]
pub struct Resumes<S: Send + Sync + 'static>(pub S);

/// How many steps a load's first frame played runs the fixed systems on by ([`Preroll`]), and
/// each step's seconds: 6 s.
const PREROLL_STEPS: usize = 120;
const PREROLL_STEP: f32 = 0.05;

/// Whether the fixed systems pre-roll, from a load's resume (`saves`) to the end of its first
/// frame played (#3805; docs/decisions/drawing.md, "The sectors' fixed systems come back burning,
/// not particle for particle" and "Effects in flight kept through a load"): the steady systems
/// that the sectors, the scripts and the worn items make anew as they come in, which a save does
/// not keep, run on by [`Preroll::steps`] before they are first drawn, so that a fire in view
/// stands burning rather than building up.
#[derive(Resource, Default)]
pub struct Preroll(pub bool);

impl Preroll {
    /// The steps that a frame of `dt` seconds runs a fixed system on by, each with whether it is
    /// the frame's own: the frame's alone, and as a load's first frame is played the pre-roll's
    /// before it.
    pub fn steps(&self, dt: f32) -> impl Iterator<Item = (f32, bool)> {
        let count = if self.0 { PREROLL_STEPS } else { 0 };
        std::iter::repeat_n((PREROLL_STEP, false), count).chain(std::iter::once((dt, true)))
    }
}

/// Ends a load's pre-roll once its first frame is played.
fn end_preroll(mut preroll: ResMut<Preroll>) {
    if preroll.0 {
        preroll.0 = false;
    }
}

/// A fire: its variant's data, its particles and its dice, and its layers' meshes.
#[derive(Component)]
pub struct Burning {
    variant: u8,
    fire: Arc<Fire>,
    system: System,
    dice: Rng,
    /// Each layer's entity, whose bounds [`burn`] keeps, and its mesh.
    layers: Vec<(Entity, Handle<Mesh>)>,
    /// A geyser's clock and its jet of its own, which the clock changes.
    geyser: Option<(Geyser, Fire)>,
    /// The level of its place, and how long until it may strike again ([`scald`]).
    level: crate::terrain::Level,
    cooldown: f32,
    /// Whether its type puts it in list 4 ([`over_all`]).
    over: bool,
}

/// The fires' and smokes' variants and each one's materials of its layers, made as the game
/// starts, and the same of list 4 ([`over_all`]).
#[derive(Resource, Default)]
struct Fires {
    variants: Vec<(u8, Arc<Fire>, Layers)>,
}

/// A variant's materials of its layers, and the same of list 4 ([`over_all`]).
type Layers = [Vec<Material>; 2];

/// A layer's material, none without its texture.
type Material = Option<Handle<Effect>>;

/// What a fire's material is made of: its texture, its blend, whether it is of list 4 and whether
/// the night tints it.
type MaterialKey = (&'static str, Blend, bool, bool);

/// The smoke class's variants that the game makes: the chimneys', the fire smokes', the geyser,
/// the lavas' smokes, the fires and the magic fire (docs/re/effects.md).
const VARIANTS: [u8; 13] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13];

/// The steps' small fires' data and materials: their flame's and smoke's layers' and their burnt
/// ground's, made as the game starts.
#[derive(Resource)]
struct StepFires {
    fire: Arc<Fire>,
    breath: Arc<Fire>,
    layers: Vec<Material>,
    ground: Material,
}

/// A small fire that a step of the hero leaves (#1808), a step of a Big Demon's (#3028), a
/// creature's cast (#2898) or a bounce of the Daemon's breath (#3301): its variant's data, its
/// particles and dice, its layers' meshes and its ground's, whether its particles draw at the top
/// detail alone, the level of its place, the creature whose strike its strikes are, and how long
/// until it may strike again; ends as its sector leaves the 3 × 3 about the hero, as the
/// original's 878 does (`0x495711`, `0x5A6210`; [`crate::sectors::EndsIdle`]).
#[derive(Component)]
#[require(crate::sectors::EndsIdle)]
pub struct StepFire {
    fire: Arc<Fire>,
    system: System,
    dice: Rng,
    meshes: Vec<Handle<Mesh>>,
    ground: Option<Handle<Mesh>>,
    /// Whether its particles draw at `DETAILLEVEL` 2 alone: the variant 2's, whose burnt ground
    /// draws at every detail; the breath's variant 1 draws them at every detail (`0x79F7D0`).
    top_detail: bool,
    level: crate::terrain::Level,
    caster: Option<Entity>,
    /// Where its object stands on the ground, about which its strikes gather, where that is not
    /// its own place: a step's, at its walker's place.
    object: Option<Vec2>,
    cooldown: f32,
}

/// A small fire of the variant 2 at `at` on `level`, of the caster `caster`, whose strike its
/// strikes are, its object at `object` where that is not `at`: a Big Demon's at each of its steps,
/// at the stepping foot and its object at the demon's place (`0x639532`, the demon its caster;
/// #3028; docs/re/effects.md, "The steps' small fire (878, `cParticleSystem_smallfire`)"), or
/// the one that a big demon's fire, the spell 50, leaves at its feet (`0x527669`: 878 by the FX
/// event `0x65`), whose caster is the object's own id, for which its strikes gather no target, so
/// that it never strikes: none here (docs/re/arts.md, "The creatures' own spells"; #2898).
///
/// The Daemon's breath leaves one of the variant 1 at each bounce, narrower and shorter, its
/// caster the breath's (`0x5AA5A9`, `breath`; #3301), with no burnt ground under it, which the
/// original draws for the variant 2 alone (`0x79F7D0`, #4221): `breath`.
#[derive(Message, Clone, Copy, Debug)]
pub struct SmallFire {
    pub at: Vec3,
    pub object: Option<Vec3>,
    pub level: crate::terrain::Level,
    pub caster: Option<Entity>,
    pub breath: bool,
}

/// The fires' loop's place's factor of a step's small fire (`0x690630`, 0.6).
const STEP_FIRE_VOLUME: f32 = 0.6;

/// The last burnings' flames of the variants 7 and 8 and their materials, and the scorches'
/// materials of `FX_STREAKS01` and `02` (#1262), made as the game starts.
#[derive(Resource)]
struct DeathFires {
    flames: Vec<(u8, Arc<Fire>)>,
    flame: Material,
    scorches: [Material; 2],
}

/// A last burning to make: its variant, as [`last_burning`] leaves it for [`ignite`].
#[derive(Component)]
struct Unburnt(u8);

/// A last burning of the generic system's variant 7 or 8 (#1262): its flames' data, particles and
/// dice, its flames' mesh and its scorch's.
#[derive(Component)]
struct DeathFire {
    fire: Arc<Fire>,
    system: System,
    dice: Rng,
    flames: Handle<Mesh>,
    scorch: Option<Handle<Mesh>>,
}

/// Starts the last burning of the variant `variant` (7 the fire ghoul's, 8 the magic skeletons')
/// at `at` on the level `layered` (`0x5A5AE2`: put at the event's point, following nothing).
pub fn last_burning(
    commands: &mut Commands,
    variant: u8,
    at: Vec3,
    layered: Option<crate::buildings::Layered>,
) {
    let mut fire = commands.spawn((
        Unburnt(variant),
        Transform::from_translation(at),
        Visibility::default(),
        DespawnOnExit(AppState::InGame),
    ));
    if let Some(layered) = layered {
        fire.insert(layered);
    }
}

/// Gives each new last burning its particles, its flames' mesh and its scorch, of `FX_STREAKS02`
/// or `01` by a coin (`0x796150`'s end), untinted.
fn ignite(
    mut commands: Commands,
    death_fires: Option<Res<DeathFires>>,
    unburnt: Query<(Entity, &Unburnt)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Some(death_fires) = death_fires else {
        return;
    };
    for (entity, &Unburnt(variant)) in &unburnt {
        commands.entity(entity).remove::<Unburnt>();
        let Some((_, fire)) = death_fires.flames.iter().find(|(v, _)| *v == variant) else {
            continue;
        };
        let index = usize::try_from(entity.index_u32()).unwrap_or(0);
        let mut dice = crate::seed::dice(SEED ^ index);
        let scorch_material = death_fires.scorches[usize::from(dice.below(2) == 0)].clone();
        let flames = meshes.add(empty());
        let mut scorch = None;
        let untinted = bevy::camera::visibility::RenderLayers::layer(iso::UNTINTED);
        commands.entity(entity).with_children(|parts| {
            if let Some(material) = scorch_material {
                let mesh = meshes.add(empty());
                scorch = Some(mesh.clone());
                parts.spawn((
                    Mesh3d(mesh),
                    MeshMaterial3d(material),
                    Transform::from_translation(Vec3::Y * crate::iso::GROUND_LIFT),
                    bevy::camera::visibility::NoFrustumCulling,
                    untinted.clone(),
                ));
            }
            if let Some(material) = death_fires.flame.clone() {
                parts.spawn((
                    Mesh3d(flames.clone()),
                    MeshMaterial3d(material),
                    Transform::default(),
                    bevy::camera::visibility::NoFrustumCulling,
                    untinted,
                ));
            }
        });
        commands.entity(entity).insert(DeathFire {
            fire: fire.clone(),
            system: System::new(fire.count),
            dice,
            flames,
            scorch,
        });
    }
}

/// Runs each last burning a frame on (`0x7962F0`): its flames emitted for [`DEATH_FLAMES_EMIT`]
/// and aging, its scorch whole for 10 s and fading over 2 (`scorch_alpha`, `0x796A44`); it goes
/// with its scorch.
fn burn_on(
    mut commands: Commands,
    time: Res<Time>,
    mut fires: Query<(Entity, &mut DeathFire)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let dt = time.delta_secs().min(0.1);
    for (entity, mut burning) in &mut fires {
        let DeathFire {
            fire,
            system,
            dice,
            flames,
            scorch,
        } = &mut *burning;
        system.update(dt, &fire.layers);
        if system.clock < DEATH_FLAMES_EMIT {
            system.emit(&fire.blocks, &fire.layers, fire.count, dice);
        }
        let Some(alpha) = scorch_alpha(system.clock) else {
            commands.entity(entity).despawn();
            continue;
        };
        if let Some(mut mesh) = meshes.get_mut(&*flames) {
            layer_quads(fire, system, 0).into_mesh(&mut mesh);
        }
        if let Some(mut mesh) = scorch.as_ref().and_then(|handle| meshes.get_mut(handle)) {
            let half = SCORCH_HALF;
            let mut quads = Quads::default();
            quads.push_corners(
                [
                    world([-half, -half, 0.0]),
                    world([half, -half, 0.0]),
                    world([half, half, 0.0]),
                    world([-half, half, 0.0]),
                ],
                [
                    Vec2::new(0.0, 0.0),
                    Vec2::new(1.0, 0.0),
                    Vec2::new(1.0, 1.0),
                    Vec2::new(0.0, 1.0),
                ],
                [1.0, 1.0, 1.0, alpha],
            );
            quads.into_mesh(&mut mesh);
        }
    }
}

/// A fire to make: its variant, the level of its place and whether it is of list 4, as `spawn`
/// leaves it for [`light`].
#[derive(Component)]
struct Unlit(u8, crate::terrain::Level, bool);

/// Spawns the fire of the variant `variant` at `at` on `level`, in its layer and visibility, of
/// list 4 where `over` (its type's flag `0x800000`, #3286).
pub fn spawn(
    commands: &mut Commands,
    (variant, level, over): (u8, crate::terrain::Level, bool),
    at: Vec3,
    (layered, visibility): (crate::buildings::Layered, Visibility),
) -> Entity {
    commands
        .spawn((
            Unlit(variant, level, over),
            Transform::from_translation(at),
            layered,
            visibility,
        ))
        .id()
}

/// The path of the `texture.pak` texture of `name`, its case aside, relative to the asset
/// directory (`textures/texture/<number>-<name>.<extension>`).
pub(crate) fn texture_path(assets: &std::path::Path, name: &str) -> Option<String> {
    // The browser's archives do not change while the game runs, and listing the thousands of
    // textures anew for each effect holds its one thread.
    #[cfg(target_arch = "wasm32")]
    {
        static TEXTURES: std::sync::OnceLock<Names> = std::sync::OnceLock::new();
        let textures = TEXTURES.get_or_init(|| textures(assets).unwrap_or_default());
        textures.get(&name.to_ascii_lowercase()).cloned()
    }
    #[cfg(not(target_arch = "wasm32"))]
    textures(assets)?.remove(&name.to_ascii_lowercase())
}

/// Paths by names.
type Names = std::collections::HashMap<String, String>;

/// The paths of [`texture_path`] by the textures' names in lower case, the first of a name.
fn textures(assets: &std::path::Path) -> Option<Names> {
    let dir = assets.join("textures").join("texture");
    let mut textures = Names::new();
    for entry in crate::files::read_dir(&dir).ok()? {
        let file = entry.file_name().unwrap_or_default().to_string_lossy();
        let Some((stem, _)) = file.split_once('-').and_then(|(_, r)| r.rsplit_once('.')) else {
            continue;
        };
        textures
            .entry(stem.to_ascii_lowercase())
            .or_insert_with(|| format!("textures/texture/{file}"));
    }
    Some(textures)
}

/// The particles' texture of `name` (`textures/texture/<number>-<name>.<extension>`), sampled
/// without its smaller levels, as the original's textures have one: the quads are small, and the
/// smaller levels' averaged alpha would dim what they add up to.
pub(crate) fn particle_texture(
    assets: &std::path::Path,
    server: &AssetServer,
    name: &str,
) -> Option<Handle<Image>> {
    let path = texture_path(assets, name)?;
    Some(
        server
            .load_tracked_builder()
            .with_settings(|settings: &mut ImageLoaderSettings| {
                settings.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                    lod_max_clamp: 0.0,
                    ..ImageSamplerDescriptor::linear()
                });
            })
            .load::<Image>(path),
    )
}

/// [`particle_texture`], repeated along its width: the lightning's strips, whose `u` runs on past
/// 1 (`lightning_strikes`).
pub(crate) fn repeated_texture(
    assets: &std::path::Path,
    server: &AssetServer,
    name: &str,
) -> Option<Handle<Image>> {
    let path = texture_path(assets, name)?;
    Some(
        server
            .load_tracked_builder()
            .with_settings(|settings: &mut ImageLoaderSettings| {
                settings.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                    lod_max_clamp: 0.0,
                    address_mode_u: bevy::image::ImageAddressMode::Repeat,
                    ..ImageSamplerDescriptor::linear()
                });
            })
            .load::<Image>(path),
    )
}

/// [`particle_texture`], repeated along both its axes: a model's texture whose coordinates
/// scroll (`dwarf_burrows`).
pub(crate) fn wrapped_texture(
    assets: &std::path::Path,
    server: &AssetServer,
    name: &str,
) -> Option<Handle<Image>> {
    let path = texture_path(assets, name)?;
    Some(
        server
            .load_tracked_builder()
            .with_settings(|settings: &mut ImageLoaderSettings| {
                settings.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                    lod_max_clamp: 0.0,
                    address_mode_u: bevy::image::ImageAddressMode::Repeat,
                    address_mode_v: bevy::image::ImageAddressMode::Repeat,
                    ..ImageSamplerDescriptor::linear()
                });
            })
            .load::<Image>(path),
    )
}

/// The particles' material (#2017): Bevy's own, its texel encoded for the frame of sRGB values and
/// multiplied by its vertices' colour, which holds the frame's values (#4148), before an added
/// one is premultiplied by its alpha (`standard.wesl`'s `PARTICLES`), so that the texels' and
/// the colours' values are multiplied and laid over the frame or added to it as they are, as
/// the original's device modulates and blends them (docs/re/effects.md, "Drawing and
/// blending"); Bevy's own writes linear light, which the frame takes for its values, its middle
/// tones dark. Its vertex
/// stage takes an orthographic view's depth relative to the point the camera looks at
/// (`effects.wesl`, #3935).
pub(crate) type Effect = ExtendedMaterial<StandardMaterial, Particles>;

/// The vertex stage of [`Effect`], embedded in the binary.
const VERTEX: &str = "embedded://opensacred_game/effects.wesl";

/// The extension of [`Effect`]: whether an added particle takes its colour whole, its alpha
/// unused, as the original's source `ONE` does (`0x761B00`'s flag `0x10`, the glows' styles but
/// 3), where Bevy's premultiplies it by its alpha: the texels of `PARTICLE_FIRE02` and of some
/// glows carry an alpha as their brightness, which that would take twice (#1092); whether its
/// `depth_bias` is a blended layer's, for its order alone ([`layered`]); whether it is of list
/// 4 ([`over_all`]); and whether it draws a system's added and laid layers in one mesh
/// ([`mixed_material`]). Every one holds the veil (`veil::VEIL`), which an effect that the
/// untinted camera draws reads (`standard.wesl`'s `VEILED`, #3851).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
#[bind_group_data(ParticlesKey)]
pub(crate) struct Particles {
    whole: bool,
    layered: bool,
    over: bool,
    mixed: bool,
    #[texture(111)]
    veil: Option<Handle<Image>>,
}

impl Default for Particles {
    fn default() -> Self {
        Self {
            whole: false,
            layered: false,
            over: false,
            mixed: false,
            veil: Some(crate::veil::VEIL),
        }
    }
}

/// What the pipeline of an [`Effect`] depends on beyond Bevy's own material.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ParticlesKey {
    whole: bool,
    layered: bool,
    over: bool,
    mixed: bool,
}

impl From<&Particles> for ParticlesKey {
    fn from(extension: &Particles) -> Self {
        Self {
            whole: extension.whole,
            layered: extension.layered,
            over: extension.over,
            mixed: extension.mixed,
        }
    }
}

impl MaterialExtension for Particles {
    fn vertex_shader() -> ShaderRef {
        VERTEX.into()
    }

    fn fragment_shader() -> ShaderRef {
        crate::shaders::STANDARD.into()
    }

    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        #[cfg(feature = "webgl")]
        crate::models::keep_normals(descriptor);
        if let Some(fragment) = descriptor.fragment.as_mut() {
            fragment.shader_defs.push("PARTICLES".into());
            // Drawn by the untinted camera, the one with no depth prepass, after the world and
            // its night: dimmed by the faded sprites before it (`veil`, #3851). The world's
            // camera draws its effects among the sprites' translucent texels.
            if crate::veil::veiled(key.mesh_key) {
                fragment.shader_defs.push("VEILED".into());
                fragment.shader_defs.push("VEIL_SPLIT".into());
            }
            if key.bind_group_data.whole {
                fragment.shader_defs.push("WHOLE".into());
            }
            if key.bind_group_data.mixed {
                fragment.shader_defs.push("MIXED".into());
            }
            if key.bind_group_data.over {
                // A model's texel nearer than its true point hides it (`standard.wesl`).
                fragment.shader_defs.push("NEAREST".into());
                fragment.shader_defs.push("LIST_4".into());
            }
        }
        if key.bind_group_data.layered {
            crate::blended::unbias(descriptor);
        }
        Ok(())
    }
}

/// `material` in the blended layer `layer`: drawn after every mesh of the layers before it and
/// before every mesh of those after, its depth as it is (`blended`, [`Particles`]).
pub(crate) fn layered(material: Effect, layer: crate::blended::Layer) -> Effect {
    Effect {
        base: StandardMaterial {
            depth_bias: layer.bias(),
            ..material.base
        },
        extension: Particles {
            layered: true,
            ..material.extension
        },
    }
}

/// `material` among the objects of list 3 ([`crate::blended::Layer::Objects`]): an effect that the
/// world's camera draws, which the original draws in list 3 after its cell's other objects, over
/// the underlays of lists 0 and 2 and the statics' shadows of list 1 whatever their rows, and among
/// list 3's sprites and models by its depth (docs/re/drawing.md, "The models",
/// #3459).
pub(crate) fn among_objects(material: Effect) -> Effect {
    layered(material, crate::blended::Layer::Objects)
}

/// `material` of an FX object of list 4 (#3286): in the last of the blended layers, over every
/// sprite's texels, its quads [`crate::statics::LIST_4_FORWARD`] nearer the camera than they lie
/// ([`Quads::ahead`]), so that every sprite and model lies behind them, and each of its fragments
/// dropped where a model's texel lies nearer than the fragment's true point (`standard.wesl`'s
/// `LIST_4`, the models' prepass): as the original draws list 4 last, the sprites without the
/// depth test, and its particles tested against the models' depths (`0x62AE90`, `0x761B00`).
pub(crate) fn over_all(material: Effect) -> Effect {
    let material = layered(material, crate::blended::Layer::Overlays);
    Effect {
        extension: Particles {
            over: true,
            ..material.extension
        },
        ..material
    }
}

/// A particles' material of the texture `image`, unlit, added to the frame by its alpha or laid
/// over it by its alpha ([`Effect`]).
pub(crate) fn particle_material(image: Handle<Image>, alpha_mode: AlphaMode) -> Effect {
    Effect {
        base: StandardMaterial {
            base_color_texture: Some(image),
            unlit: true,
            alpha_mode,
            double_sided: true,
            cull_mode: None,
            ..default()
        },
        extension: Particles::default(),
    }
}

/// A particles' material of the texture `image` added to the frame whole, its alpha unused
/// (`ONE`, `ONE`, [`Particles`]).
pub(crate) fn whole_material(image: Handle<Image>) -> Effect {
    Effect {
        extension: Particles {
            whole: true,
            ..Particles::default()
        },
        ..particle_material(image, AlphaMode::Add)
    }
}

/// A particles' material of the texture `image` drawn by `blend`: [`particle_material`] added or
/// laid over by its alpha, or [`whole_material`].
pub(crate) fn blend_material(image: Handle<Image>, blend: Blend) -> Effect {
    match blend {
        Blend::Add => particle_material(image, AlphaMode::Add),
        Blend::Whole => whole_material(image),
        Blend::Over => particle_material(image, AlphaMode::Blend),
    }
}

/// A particles' material of the texture `image` for a system of two layers, one added to the frame
/// by its alpha and one laid over it (`SRCALPHA` with `ONE` or `INVSRCALPHA`), drawn as one mesh
/// in the order of their particles' births, as the original switches the blend at each change of
/// layer (`0x761B00`, docs/re/effects.md, "The billboards"; docs/decisions/drawing.md, "A system's
/// particles drawn in the order of their births"): premultiplied, an added particle's colour
/// taking nothing of the frame away, a laid one's covering it by its alpha; its added particles'
/// vertices carry their alpha negative ([`mixed_quads`], `standard.wesl`'s `MIXED`).
pub(crate) fn mixed_material(image: Handle<Image>) -> Effect {
    Effect {
        extension: Particles {
            mixed: true,
            ..Particles::default()
        },
        ..particle_material(image, AlphaMode::Premultiplied)
    }
}

/// A material of no texture, of its vertices' colours alone, added to the frame by their alpha
/// (`SRCALPHA`, `ONE`): the geometry that a system draws with its texture stage emptied, as the
/// holy light's column (`holy_lights`).
pub(crate) fn plain_material() -> Effect {
    Effect {
        base: StandardMaterial {
            unlit: true,
            alpha_mode: AlphaMode::Add,
            double_sided: true,
            cull_mode: None,
            ..default()
        },
        extension: Particles::default(),
    }
}

/// A material of no texture, of its vertices' colours alone, laid over the frame by their alpha
/// (`SRCALPHA`, `INVSRCALPHA`), its depth tested: the parade's streaks (`blow_sights`), and the
/// summoning's triangles and bolts, which the original draws with its depth not tested, laid at
/// their place's depth ([`Quads::at_order`]).
pub(crate) fn plain_blend_material() -> Effect {
    Effect {
        base: StandardMaterial {
            alpha_mode: AlphaMode::Blend,
            ..plain_material().base
        },
        extension: Particles::default(),
    }
}

/// A mesh of no quads, which a system fills each frame ([`Quads::into_mesh`]).
pub(crate) fn empty() -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    Quads::default().into_mesh(&mut mesh);
    mesh
}

/// How far beyond the sides of a camera's view a mesh is still laid out ([`Views::near`]), in
/// world units: more than the view moves in a frame, whose cameras [`Views`] knows as they were.
const NEAR_VIEW: f32 = 100.0;

/// What the world's cameras saw in the last frame.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Views<'w, 's> {
    frusta: Query<'w, 's, &'static Frustum, iso::Eye>,
}

impl Views<'_, '_> {
    /// Whether `bounds`, about an entity at `at`, may come into a view in this frame: within
    /// [`NEAR_VIEW`] of the sides of one. Always where the world has no camera.
    pub(crate) fn near(&self, bounds: &Aabb, at: &GlobalTransform) -> bool {
        self.frusta.is_empty()
            || self
                .frusta
                .iter()
                .any(|frustum| near(frustum, bounds, &at.affine()))
    }

    /// Lays `quads`, about an entity at `at`, into the mesh `handle` of `meshes`
    /// ([`Quads::lay`]) where they may come into a view, and none where not.
    pub(crate) fn lay(
        &self,
        quads: Quads,
        at: &GlobalTransform,
        meshes: &mut Assets<Mesh>,
        handle: &Handle<Mesh>,
    ) {
        let quads = if self.near(&quads.bounds(), at) {
            quads
        } else {
            Quads::default()
        };
        quads.lay(meshes, handle);
    }
}

/// Whether the box `bounds` of the space `world` lies within [`NEAR_VIEW`] of the inside of each
/// of the four sides of `frustum`, whatever its depth.
fn near(frustum: &Frustum, bounds: &Aabb, world: &bevy::math::Affine3A) -> bool {
    let centre = world.transform_point3a(bounds.center);
    frustum.half_spaces.iter().take(4).all(|side| {
        let reach = bounds.relative_radius(&side.normal(), &world.matrix3);
        side.normal().dot(centre) + side.d() + reach + NEAR_VIEW > 0.0
    })
}

/// Quads facing the camera, as the original's billboards (`0x761B00`), each of a centre about
/// its entity, a half side in world units, an angle in the screen's plane, a square of the texture
/// (its corner and its side, in shares of the texture) and a colour of the frame's values, which
/// an [`Effect`] multiplies the texels' values by, as the original's device does. A growing angle
/// turns a quad's `x` from the screen's right toward its foot, clockwise on the screen, as the
/// flag `0x04`'s turn by `0x653790` does in the camera's matrix (docs/re/effects.md, "The
/// billboards").
#[derive(Default)]
pub(crate) struct Quads {
    positions: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colours: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Quads {
    /// Its vertices' colours, four a quad, for the tests of the looks that make them.
    #[cfg(test)]
    pub(crate) fn colours(&self) -> &[[f32; 4]] {
        &self.colours
    }

    pub(crate) fn push(
        &mut self,
        centre: Vec3,
        size: f32,
        angle: f32,
        (corner, side): (Vec2, f32),
        colour: [f32; 4],
    ) {
        let (right, up) = (iso::right(), iso::up());
        let (sin, cos) = angle.sin_cos();
        let (r, u) = (
            (right * cos - up * sin) * size,
            (up * cos + right * sin) * size,
        );
        let base = u32::try_from(self.positions.len()).unwrap_or(0);
        for (offset, [s, t]) in [
            (-r - u, [0.0, 1.0]),
            (r - u, [1.0, 1.0]),
            (r + u, [1.0, 0.0]),
            (-r + u, [0.0, 0.0]),
        ] {
            self.positions.push((centre + offset).to_array());
            self.uvs.push([corner.x + s * side, corner.y + t * side]);
            self.colours.push(colour);
        }
        self.indices
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    /// A quad facing the camera standing on its foot `foot`, `size` across each way and twice
    /// that up, turned by `angle` about its foot in the screen's plane, the texture's bottom at the
    /// foot (`0x761B00`'s flags `0x80` and `0x04`: the Daemon's rays, `bolt_looks`).
    pub(crate) fn push_footed(
        &mut self,
        foot: Vec3,
        size: f32,
        angle: f32,
        (corner, side): (Vec2, f32),
        colour: [f32; 4],
    ) {
        let (right, up) = (iso::right(), iso::up());
        let (sin, cos) = angle.sin_cos();
        let (r, u) = (
            (right * cos - up * sin) * size,
            (up * cos + right * sin) * size,
        );
        self.push_corners(
            [foot - r, foot + r, foot + r + u * 2.0, foot - r + u * 2.0],
            [
                Vec2::new(corner.x, corner.y + side),
                Vec2::new(corner.x + side, corner.y + side),
                Vec2::new(corner.x + side, corner.y),
                corner,
            ],
            colour,
        );
    }

    /// A ray facing the camera from its foot `foot`, `across` to each side and `length` up, turned
    /// by `angle` about its foot in the screen's plane, the whole texture, its bottom at the foot
    /// (`0x761B00`'s flags `0x80` and `0x04` of a factor below 1: the demon fire's rays,
    /// `demon_fires`), but its first `hidden` up from the foot, which something that writes the
    /// depth hides there (a ball about the foot).
    pub(crate) fn push_ray(
        &mut self,
        foot: Vec3,
        (across, length, hidden): (f32, f32, f32),
        angle: f32,
        colour: [f32; 4],
    ) {
        if hidden >= length {
            return;
        }
        let (right, up) = (iso::right(), iso::up());
        let (sin, cos) = angle.sin_cos();
        let (r, along) = ((right * cos - up * sin) * across, up * cos + right * sin);
        let (from, to) = (foot + along * hidden.max(0.0), foot + along * length);
        let v = 1.0 - hidden.max(0.0) / length;
        self.push_corners(
            [from - r, from + r, to + r, to - r],
            [Vec2::new(0.0, v), Vec2::new(1.0, v), Vec2::X, Vec2::ZERO],
            colour,
        );
    }

    /// A quad facing the camera about `centre`, of the half side `size`, the whole texture, its
    /// corners' colours `colours` from the bottom left, the top left, the bottom right and the top
    /// right (the blades of light's dots, `light_blades`).
    pub(crate) fn push_facing(&mut self, centre: Vec3, size: f32, colours: [[f32; 4]; 4]) {
        self.push_facing_turned(centre, size, 0.0, colours);
    }

    /// [`Self::push_facing`] turned by `angle` in the screen's plane (the flags `0x04`: the
    /// healing's sparks, `healings`).
    pub(crate) fn push_facing_turned(
        &mut self,
        centre: Vec3,
        size: f32,
        angle: f32,
        colours: [[f32; 4]; 4],
    ) {
        let (right, up) = (iso::right(), iso::up());
        let (sin, cos) = angle.sin_cos();
        let (r, u) = (
            (right * cos - up * sin) * size,
            (up * cos + right * sin) * size,
        );
        let Ok(first) = u32::try_from(self.positions.len()) else {
            return;
        };
        let [bottom_left, top_left, bottom_right, top_right] = colours;
        for (offset, uv, colour) in [
            (-r - u, [0.0, 1.0], bottom_left),
            (r - u, [1.0, 1.0], bottom_right),
            (r + u, [1.0, 0.0], top_right),
            (-r + u, [0.0, 0.0], top_left),
        ] {
            self.positions.push((centre + offset).to_array());
            self.uvs.push(uv);
            self.colours.push(colour);
        }
        // Split from its top left to its bottom right, as the original's strip of the bottom
        // left, the top left, the bottom right and the top right is: the colour at its middle,
        // where its texture is brightest, is the mean of those two corners'.
        self.indices
            .extend([0, 3, 1, 3, 2, 1].map(|index| first + index));
    }

    /// A quad of the four corners `corners`, in order about it, each its own colour of `colours`
    /// (the holy light's column, `holy_lights`), split from its second corner to its fourth, as
    /// the original's strips are.
    pub(crate) fn push_shaded(&mut self, corners: [Vec3; 4], colours: [[f32; 4]; 4]) {
        let Ok(first) = u32::try_from(self.positions.len()) else {
            return;
        };
        self.positions
            .extend(corners.map(|corner| corner.to_array()));
        self.uvs.extend([[0.0, 0.0]; 4]);
        self.colours.extend(colours);
        self.indices
            .extend([0, 1, 3, 1, 2, 3].map(|index| first + index));
    }

    /// A quad of the four corners `corners`, in order about it, with the texture's points `uvs`
    /// and the colour `colour`: a beam's segment (`beams`).
    pub(crate) fn push_corners(&mut self, corners: [Vec3; 4], uvs: [Vec2; 4], colour: [f32; 4]) {
        self.push_corners_shaded(corners, uvs, [colour; 4]);
    }

    /// [`Self::push_corners`] with each corner its own colour of `colours` (the light strikes'
    /// fade to their top, `light_strikes`).
    pub(crate) fn push_corners_shaded(
        &mut self,
        corners: [Vec3; 4],
        uvs: [Vec2; 4],
        colours: [[f32; 4]; 4],
    ) {
        let Ok(first) = u32::try_from(self.positions.len()) else {
            return;
        };
        self.positions
            .extend(corners.map(|corner| corner.to_array()));
        self.uvs.extend(uvs.map(|uv| uv.to_array()));
        self.colours.extend(colours);
        self.indices
            .extend([0, 1, 2, 0, 2, 3].map(|index| first + index));
    }

    /// A flat ring about `centre` between the radii `inner` and `outer` in world units, of
    /// `segments` quads in `colour`, each the texture's width along it and its height from the
    /// inner radius out (`0x763530`: the rings of poison and of the fear).
    pub(crate) fn push_ring(
        &mut self,
        centre: Vec3,
        (inner, outer): (f32, f32),
        segments: u16,
        colour: [f32; 4],
    ) {
        let (across, down) = iso::fx_axes();
        let edge = |k: u16, radius: f32| {
            let angle = std::f32::consts::TAU * f32::from(k) / f32::from(segments.max(1));
            centre + (across * angle.sin() + down * angle.cos()) * radius
        };
        for k in 0..segments {
            self.push_corners(
                [
                    edge(k, inner),
                    edge(k, outer),
                    edge(k + 1, outer),
                    edge(k + 1, inner),
                ],
                [Vec2::ZERO, Vec2::Y, Vec2::ONE, Vec2::X],
                colour,
            );
        }
    }

    /// Lays every vertex nearer the camera than the depth of `order` back to it along the line of
    /// sight, where one is given, the mesh's origin at `origin` (its entity's place, of no turn and
    /// no scale): in the camera's orthographic view each vertex shows where it did, none nearer
    /// than its system's place in the original's order of drawing ([`Orders`], #2178), so that a
    /// creature drawn after the system covers it; a vertex further back keeps its depth, hidden
    /// by a creature drawn before the system in front of it, as the original's depth test hides
    /// it (#2188).
    /// A system that its bearer carries ([`Orders::borne_by`]) lays each vertex as
    /// [`Self::as_drawn`] does.
    pub(crate) fn in_order(&mut self, order: Option<InOrder>, origin: Vec3) {
        let Some(order) = order else {
            return;
        };
        for position in &mut self.positions {
            let vertex = Vec3::from_array(*position);
            *position = if order.drawn {
                order.drawn(vertex, origin)
            } else {
                order.no_nearer(vertex, origin)
            }
            .to_array();
        }
    }

    /// Brings every vertex `by` world units nearer the camera along the line of sight, where it
    /// shows still in the camera's orthographic view: the quads of list 4 ([`over_all`]).
    pub(crate) fn ahead(&mut self, by: f32) {
        let back = -iso::forward() * by;
        for position in &mut self.positions {
            *position = (Vec3::from_array(*position) + back).to_array();
        }
    }

    /// Lays every vertex at the depth of `order` along the line of sight, where one is given, the
    /// mesh's origin at `origin`: the quads of a system that the original draws with its depth
    /// not tested, at its place in the order (the stargates' whirls, the summonings' triangles
    /// and bolts, #2220), tested here at that one depth, so that they lie over what the order
    /// draws before them and under what it draws after, as the original's lie
    /// (docs/decisions/drawing.md, "Effects at their bearers' places").
    pub(crate) fn at_order(&mut self, order: Option<InOrder>, origin: Vec3) {
        let Some(order) = order else {
            return;
        };
        for position in &mut self.positions {
            *position = order.on(Vec3::from_array(*position), origin).to_array();
        }
    }

    /// Lays every vertex where a texel of the model of `order` at its place lies, where one is
    /// given ([`Orders::over`]), the mesh's origin at `origin`, the model's root: a system that
    /// the original draws after the model, depth tested against it, so that what lies before the
    /// model's surface covers it and what lies behind it stays hidden (the level-up's sparks,
    /// #2762).
    pub(crate) fn as_drawn(&mut self, order: Option<InOrder>, origin: Vec3) {
        let Some(order) = order else {
            return;
        };
        for position in &mut self.positions {
            *position = order.drawn(Vec3::from_array(*position), origin).to_array();
        }
    }

    /// Lays each quad where a model's texel at its point of the cell under its centre lies
    /// ([`InOrder::drawn`]), `order_at` giving that cell's order for the centre in the world, the
    /// mesh's origin at `origin`: a system whose quads spread over many cells, each depth tested
    /// by the original against the creatures about it (the fire spiral's flames, #4080). A quad
    /// of no order stays as it is.
    pub(crate) fn in_cells(&mut self, origin: Vec3, order_at: impl Fn(Vec3) -> Option<InOrder>) {
        for quad in self.positions.chunks_mut(4) {
            let centre = quad.iter().fold(Vec3::ZERO, |sum, &position| {
                sum + Vec3::from_array(position)
            }) * 0.25;
            let Some(order) = order_at(origin + centre) else {
                continue;
            };
            for position in quad {
                *position = order.drawn(Vec3::from_array(*position), origin).to_array();
            }
        }
    }

    /// Appends the quads of `other` to its own: the systems of many objects in one mesh, each
    /// laid in its own order first ([`Self::in_order`]; the items' glitter, #2220).
    pub(crate) fn append(&mut self, other: Quads) {
        let Ok(first) = u32::try_from(self.positions.len()) else {
            return;
        };
        self.positions.extend(other.positions);
        self.uvs.extend(other.uvs);
        self.colours.extend(other.colours);
        self.indices
            .extend(other.indices.into_iter().map(|index| first + index));
    }

    /// The box about the quads, an empty one at the origin for none.
    pub(crate) fn bounds(&self) -> Aabb {
        Aabb::enclosing(self.positions.iter().map(|&at| Vec3::from_array(at))).unwrap_or_default()
    }

    /// Puts the quads into `mesh`; none put a quad of no size and no colour, which draws nothing,
    /// as the renderer warns of a mesh without vertices (#1203).
    pub(crate) fn into_mesh(self, mesh: &mut Mesh) {
        self.or_none().put(mesh);
    }

    /// Puts the quads into the mesh `handle` of `meshes` as [`Self::into_mesh`] does; a mesh that
    /// holds them already is left alone, as the renderer uploads again each one borrowed mutably.
    pub(crate) fn lay(self, meshes: &mut Assets<Mesh>, handle: &Handle<Mesh>) {
        let quads = self.or_none();
        if meshes.get(handle).is_some_and(|mesh| quads.fills(mesh)) {
            return;
        }
        if let Some(mut mesh) = meshes.get_mut(handle) {
            quads.put(&mut mesh);
        }
    }

    /// The quads, or for none the one quad that draws nothing.
    fn or_none(mut self) -> Self {
        if self.indices.is_empty() {
            self.push(Vec3::ZERO, 0.0, 0.0, (Vec2::ZERO, 0.0), [0.0; 4]);
        }
        self
    }

    /// Whether `mesh` holds these very quads.
    fn fills(&self, mesh: &Mesh) -> bool {
        matches!(mesh.indices(), Some(Indices::U32(held)) if *held == self.indices)
            && matches!(
                mesh.attribute(Mesh::ATTRIBUTE_POSITION),
                Some(VertexAttributeValues::Float32x3(held)) if *held == self.positions
            )
            && matches!(
                mesh.attribute(Mesh::ATTRIBUTE_UV_0),
                Some(VertexAttributeValues::Float32x2(held)) if *held == self.uvs
            )
            && matches!(
                mesh.attribute(Mesh::ATTRIBUTE_COLOR),
                Some(VertexAttributeValues::Float32x4(held)) if *held == self.colours
            )
    }

    /// Puts the quads into `mesh` as they are.
    fn put(self, mesh: &mut Mesh) {
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.colours);
        mesh.insert_indices(Indices::U32(self.indices));
    }
}

/// How far forward a place comes per world unit that its cell lies right of the point the camera
/// looks at (`ACROSS` of `order.wesl`).
const ACROSS: f32 = 0.002;
/// How far forward per place in a cell (`CHAIN` of `order.wesl`).
const CHAIN: f32 = 0.0045;
/// The part of a model's vertex's own depth from its anchor that it keeps (`SQUEEZE` of
/// `models.wesl`).
const SQUEEZE: f32 = 0.01;
/// How far behind its root along the line of sight the back of a creature's body lies, in world
/// units (**estimate**: about half a man's depth): a system at its bearer's place lies that far
/// behind it, so that the bearer's model, whose texels lie at their own depths from its root,
/// covers it.
const BODY: f32 = 20.0;
/// How far before its bearer's root a system that the original draws after the bearer's model,
/// its depth not tested, lays its quads, in world units of a model's own depth
/// ([`Orders::before`]): before every texel of the model, whose own depth spreads less than that
/// either way (**estimate**), and far short of the next diagonal's cells, some 33 world units
/// nearer, so that what the order draws after that cell still covers it.
const BEFORE: f32 = 400.0;

/// The depth of a system's place in the original's order of drawing, where it lays its quads
/// ([`Quads::in_order`]): the place of its cell at height 0, and how far forward of that place
/// along the line of sight the system lies (`order.wesl`'s order beyond the place's own depth).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct InOrder {
    place: Vec3,
    beyond: f32,
    /// The upper storey's floor that the system stands on, if any, whose plane the order lies
    /// no further back than.
    floor: Option<OnFloor>,
    /// Whether its system is drawn as its bearer's model's texels, each vertex at its own depth
    /// from the root ([`Orders::over`], [`Self::drawn`]), rather than no nearer than its place.
    drawn: bool,
    /// The bearer's model's root, from which [`Self::drawn`] takes a vertex's own depth.
    root: Vec3,
}

/// An upper storey's floor under a system, as `models.wesl`'s `on_floor` lays a model standing
/// on it: the height of its plane, how far behind the ground point under a point of the plane
/// what stands there lies at most, in its order among the quads standing on the floor
/// ([`crate::statics::Floor::under`]), the point the camera looks at, and the part of the
/// system's own depth that it keeps (`ON_FLOOR_SQUEEZE`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct OnFloor {
    height: f32,
    behind: f32,
    looked: Vec3,
    own: f32,
}

impl OnFloor {
    /// The floor `floor` of [`crate::statics::Floor::under`] (its plane's height and how far
    /// behind), the camera looking at `looked`, a system `behind` units of its own depth
    /// behind a model of the anchor `anchor` rooted at `root`.
    fn new(floor: Vec4, anchor: Vec4, root: Vec3, looked: Vec3, behind: f32) -> Self {
        let own = (root - anchor.xyz()).with_y(0.0).dot(-iso::forward());
        Self {
            height: floor.x,
            behind: floor.y,
            looked,
            own: ON_FLOOR_SQUEEZE * (own - behind),
        }
    }
}

/// The part of its own depth that a model's vertex keeps on a floor's plane (`ON_FLOOR_SQUEEZE`
/// of `models.wesl`).
const ON_FLOOR_SQUEEZE: f32 = 0.002;

/// A mesh of a system that follows a model's bones, a child of the system's own entity, which
/// [`lay`] places.
#[derive(Component)]
pub(crate) struct BoneMesh;

/// The meshes of the systems that follow a model's bones ([`BoneMesh`]), apart from the models'
/// roots, the cameras that [`Orders`] reads, and named bone entities (`making::bone`).
pub(crate) type BoneMeshes<'w, 's> = Query<
    'w,
    's,
    &'static mut GlobalTransform,
    (
        With<BoneMesh>,
        Without<crate::models::Ordered>,
        Without<Camera3d>,
        Without<Name>,
    ),
>;

/// The filter of a system's own entity that [`lay`] places: apart from its meshes, the models'
/// roots, the cameras that [`Orders`] reads, and named bone entities (`making::bone`).
pub(crate) type LaidApart = (
    Without<BoneMesh>,
    Without<crate::models::Ordered>,
    Without<Camera3d>,
    Without<Name>,
);

/// Lays a system that follows a model's bones, its entity and its meshes ([`BoneMesh`]), at
/// `origin` within a frame whose transforms are propagated already: run so, after
/// `TransformSystems::Propagate`, it takes the bones where the model is drawn in the same frame,
/// where run before the propagation it took them a frame behind, and its quads lay over or under
/// the model as the bones' last frame's places fell (#3935).
pub(crate) fn lay(
    origin: Vec3,
    (transform, global): (&mut Transform, &mut GlobalTransform),
    children: Option<&Children>,
    meshes: &mut BoneMeshes,
) {
    transform.translation = origin;
    *global = GlobalTransform::from_translation(origin);
    for child in children.into_iter().flat_map(|children| children.iter()) {
        if let Ok(mut mesh) = meshes.get_mut(child) {
            *mesh = GlobalTransform::from_translation(origin);
        }
    }
}

/// Where the original draws a particle system in its draw lists (#2047, #2941;
/// docs/re/drawing.md, "The effects among the creatures"): its FX object's whole system at the
/// object's place, after the creatures of its cell, a system that follows a creature in that
/// creature's cell; its billboards are depth tested and write no depth, so a model drawn before
/// them hides each quad behind its surface and one drawn after them covers them. The game draws
/// a system that a creature carries at the creature's place in the order, each quad at its own
/// depth from its root ([`Orders::borne_by`], #3458); one at an object's place that the original
/// depth tests against the creatures of its cell each quad where a model's texel at its point of
/// the cell lies ([`Orders::drawn_at`], #4081), one of no depth test at one depth before a
/// creature there ([`Orders::before`], [`Orders::before_at`]), and the others just behind a
/// creature standing there ([`Orders::at`]; docs/decisions/drawing.md, "Effects at their
/// bearers' places"), the models' texels writing their depths (`models.wesl`); the systems drawn
/// by the [`iso::Untinted`] camera test the world's depth too.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Orders<'w, 's> {
    anchors: Res<'w, crate::models::Anchors>,
    models: Query<'w, 's, (&'static crate::models::Ordered, &'static GlobalTransform)>,
    eye: Query<'w, 's, &'static GlobalTransform, iso::Eye>,
    heights: Option<Res<'w, crate::terrain::Heights>>,
    floors: Query<'w, 's, &'static crate::statics::Floor>,
}

impl Orders<'_, '_> {
    /// The depth of a system that `bearer` carries, as the original draws it after its bearer's
    /// model, each of its quads at its particle's own depth, so that what lies before the model's
    /// surface covers it and what lies behind it stays hidden ([`Self::over`], laid by
    /// [`Quads::in_order`]; docs/re/drawing.md, "The models", #3458); on an upper storey's floor,
    /// no further back than the floor's plane where each of its vertices shows, as the model's
    /// (`models.wesl`'s `on_floor`, #2220). `None`, its quads at their own depths, where `bearer`
    /// has no model in the order or the world has no camera.
    pub(crate) fn borne_by(&self, bearer: Entity) -> Option<InOrder> {
        self.over(bearer)
    }

    /// The depth of a system that the original draws after the model of `bearer` standing in its
    /// cell, its billboards depth tested against the model's (the level-up's sparks, #2762): at
    /// the model's root and its place, each of the system's vertices keeping its own depth from
    /// the root as the model's texels keep theirs ([`Quads::as_drawn`]), so that the part of a
    /// quad before the model's surface covers it and its part behind it stays hidden, as the
    /// original's quad stands at its vertex (#4094). `None` as [`Self::borne_by`].
    pub(crate) fn over(&self, bearer: Entity) -> Option<InOrder> {
        // The root's own depth from its anchor whole, as `models.wesl` takes a texel's, where
        // `InOrder::of` takes it along the ground.
        self.borne(bearer, |rise| -rise).map(|order| InOrder {
            drawn: true,
            ..order
        })
    }

    /// The depth of a system drawn just behind `bearer`'s model (such as its shadow dots,
    /// `0x44B776`, `0x407960`; docs/re/drawing.md, "The shadow dots"): at `bearer`'s cell anchor
    /// (including sunk offset and upper-storey floor clamp), [`BODY`] units of a model's own depth
    /// behind `bearer`'s root so the model covers it while it stays in front of the ground and any
    /// upper storey's floor.
    pub(crate) fn under(&self, bearer: Entity) -> Option<InOrder> {
        self.borne(bearer, |_| BODY)
    }

    /// The depth of a system that `bearer` carries, `behind` units of its own depth behind its
    /// root, given how far the root's own depth lies before its own depth along the ground.
    fn borne(&self, bearer: Entity, behind: impl Fn(f32) -> f32) -> Option<InOrder> {
        let (ordered, at) = self.models.get(bearer).ok()?;
        let (anchor, floor) = self.anchors.of(ordered.slot()?)?;
        let root = at.translation();
        let behind = behind((root.y - anchor.y) * -iso::forward().y);
        let looked = self.looked()?;
        let mut order = InOrder::of(anchor, floor.z, root, looked, behind);
        if floor.w > 0.5 {
            order.floor = Some(OnFloor::new(floor, anchor, root, looked, behind));
        }
        Some(order)
    }

    /// The depth of a system whose object stands at `position`, carried by no model: at the
    /// place of its cell, as just behind a creature standing there.
    pub(crate) fn at(&self, position: Vec3) -> Option<InOrder> {
        self.order(crate::models::place_of(position), 0.0, position)
    }

    /// [`Self::at`] for a sunk object under a liquid's surface (`models::Sunk`,
    /// `statics::UNDER_LIQUIDS_BACK`; docs/re/drawing.md, "The liquid cells").
    pub(crate) fn sunk_at(&self, position: Vec3) -> Option<InOrder> {
        self.order(
            crate::models::place_of(position),
            crate::statics::UNDER_LIQUIDS_BACK,
            position,
        )
    }

    /// The depth of a system whose object stands at `position`, carried by no model, that the
    /// original draws after the creatures of its cell with its billboards depth tested against
    /// their models (docs/re/drawing.md, "The effects at a creature, by their depth test",
    /// #4081): each vertex where a model's texel at that point of the cell lies, its own depth
    /// from the cell's anchor squeezed as `models.wesl` squeezes a texel's
    /// ([`Quads::in_order`]), so that a creature's texel before a quad covers it and the quad
    /// covers those behind it.
    pub(crate) fn drawn_at(&self, position: Vec3) -> Option<InOrder> {
        self.rooted(position, |rise| -rise).map(|order| InOrder {
            drawn: true,
            ..order
        })
    }

    /// [`Self::drawn_at`] for a system of an object on `level`: on an upper storey's floor, no
    /// further back than the floor's plane where each of its vertices shows, as a creature
    /// standing there (#2220).
    pub(crate) fn drawn_at_level(
        &self,
        position: Vec3,
        level: crate::terrain::Level,
    ) -> Option<InOrder> {
        let order = self.drawn_at(position)?;
        let part = self.heights.as_deref().and_then(|heights| {
            heights
                .floor(level)
                .and_then(|floor| crate::models::upper(heights, floor))
        });
        let rise = (position.y - self.anchor_at(position).y) * -iso::forward().y;
        let place = crate::models::place_of(position);
        self.on_storey(order, part, (place, position), -rise)
    }

    /// The depth of a system that the original draws after the model of `bearer` with its depth
    /// not tested, over every texel of the model and under what a later cell draws (the light
    /// strikes, the lightning; docs/re/drawing.md, "The effects at a creature, by their depth
    /// test", #4081): one depth, [`BEFORE`] before the model's root ([`Quads::at_order`]).
    /// `None` as [`Self::borne_by`].
    pub(crate) fn before(&self, bearer: Entity) -> Option<InOrder> {
        self.borne(bearer, |rise| -BEFORE - rise)
    }

    /// [`Self::before`] for a system whose object stands at `position`, carried by no model, as
    /// before a model rooted there (the summoning's triangles and bolts).
    pub(crate) fn before_at(&self, position: Vec3) -> Option<InOrder> {
        self.rooted(position, |rise| -BEFORE - rise)
    }

    /// The anchor of a model rooted at `position` (`models::anchor`): its cell's centre at the
    /// cell's height, at the root's height where the world has no heights.
    fn anchor_at(&self, position: Vec3) -> Vec4 {
        self.heights.as_deref().map_or_else(
            || crate::models::place_of(position).with_y(position.y),
            |heights| crate::models::anchor(heights, position),
        )
    }

    /// The depth of a system at `position`, `behind` units of a model's own depth behind a model
    /// rooted there, given how far the root's own depth lies before its own depth along the
    /// ground, as [`Self::borne`] takes a bearer's.
    fn rooted(&self, position: Vec3, behind: impl Fn(f32) -> f32) -> Option<InOrder> {
        let anchor = self.anchor_at(position);
        let behind = behind((position.y - anchor.y) * -iso::forward().y);
        Some(InOrder::of(anchor, 0.0, position, self.looked()?, behind))
    }

    /// The depth of a system whose object has stood at `position` from the world's start, a
    /// fire of the world's: after the statics of its cell, at the last place of its chain short of
    /// the next cell of its diagonal (33.8 places on, see `models::PLACE`), as `0x62AE90` walks
    /// each cell's wobj chain twice — non-FX objects first, then FX objects (`docs/re/drawing.md`,
    /// "The models") — so FX objects draw after creatures regardless of chain order, but for the
    /// texels of a model's own depth before its place.
    pub(crate) fn after_statics(&self, position: Vec3) -> Option<InOrder> {
        let place = crate::models::place_of(position);
        let anchor = Vec4::new(place.x, 0.0, place.z, LAST_PLACE);
        Some(InOrder::of(anchor, 0.0, anchor.xyz(), self.looked()?, 0.0))
    }

    /// The depth of an FX object of list 0 on the ground at `position`, a type of the flag `0x4`
    /// (the marks, the blood's splashes and puddles, the summonings' pentagrams; #3285): in list
    /// 0, [`crate::statics::LIST_0_BACK`] behind its cell's place, after its cell's statics there,
    /// as the walk appends it after the cell's other objects (`0x62AE90`, docs/re/drawing.md, "The
    /// models"); under the statics' shadows of list 1, the underlays of list 2 and every sprite
    /// and model of lists 3 and 4, its quads laid at that one depth ([`Quads::at_order`]).
    pub(crate) fn in_list_0(&self, position: Vec3) -> Option<InOrder> {
        Some(InOrder::in_list_0(position, self.looked()?))
    }

    /// Translation along the line of sight that adjusts a stationary footprint mesh built with
    /// [`InOrder::in_footprints_local`] at `origin` for the current camera position.
    pub(crate) fn list_0_shift(&self, origin: Vec3) -> Option<Vec3> {
        Some(InOrder::list_0_shift(origin, self.looked()?))
    }

    /// [`Self::after_statics`] for a system of an object `layered` in a building: on an upper
    /// storey's floor, no further back than the floor's plane where each of its vertices shows,
    /// in its order among the quads standing on the floor, as a model standing there
    /// (`models.wesl`'s `on_floor`, #2220); on the ground and a building's ground floor, as on
    /// the ground.
    pub(crate) fn after_statics_in(
        &self,
        position: Vec3,
        layered: Option<&crate::buildings::Layered>,
    ) -> Option<InOrder> {
        let order = self.after_statics(position)?;
        let part = self
            .heights
            .as_deref()
            .and_then(|heights| crate::models::storey(heights, layered, None));
        let place = crate::models::place_of(position);
        self.on_storey(order, part, (place, place.xyz()), 0.0)
    }

    /// [`Self::at`] for a system of an object on `level`: on an upper storey's floor, no further
    /// back than the floor's plane where each of its vertices shows, as a creature standing
    /// there (#2220).
    pub(crate) fn at_level(&self, position: Vec3, level: crate::terrain::Level) -> Option<InOrder> {
        let order = self.at(position)?;
        let part = self.heights.as_deref().and_then(|heights| {
            heights
                .floor(level)
                .and_then(|floor| crate::models::upper(heights, floor))
        });
        let place = crate::models::place_of(position);
        self.on_storey(order, part, (place, position), BODY)
    }

    /// `order` on the upper storey's floor `part`, if any, for a system `behind` units of its own
    /// depth behind a model of the anchor and root `at`.
    fn on_storey(
        &self,
        mut order: InOrder,
        part: Option<(crate::buildings::Anchor, u8)>,
        (anchor, root): (Vec4, Vec3),
        behind: f32,
    ) -> Option<InOrder> {
        if let Some(floor) = part.and_then(|part| self.floors.iter().find(|f| f.part == part)) {
            let on = floor.under(anchor);
            order.floor = Some(OnFloor::new(on, anchor, root, self.looked()?, behind));
        }
        Some(order)
    }

    /// The point the world's camera looks at, if there is one.
    fn looked(&self) -> Option<Vec3> {
        let eye = self.eye.single().ok()?;
        Some(eye.translation() + iso::forward() * iso::DISTANCE)
    }

    /// [`InOrder::of`], the camera looking at the point that the world's camera does, just behind
    /// the body of a creature rooted at `root`.
    fn order(&self, anchor: Vec4, sunk: f32, root: Vec3) -> Option<InOrder> {
        Some(InOrder::of(anchor, sunk, root, self.looked()?, BODY))
    }
}

/// The last place of a cell's chain short of the next cell of its diagonal, which lies 33.8
/// places on (see `models::PLACE`).
const LAST_PLACE: f32 = 33.0;

// In front of the statics' places of its cell's chain (to 32) and of a model's own place, behind
// the next cell of its diagonal, a cell's diagonal along the screen's right.
const _: () = assert!(32.0 < LAST_PLACE && crate::models::PLACE < LAST_PLACE);
const _: () = assert!(CHAIN * LAST_PLACE < ACROSS * iso::CELL * std::f32::consts::SQRT_2);

/// How far back along the line of sight footprints lie (`0x62FF60`, `0x639B50`; docs/re/
/// drawing.md, "The rows", "The footprints"): strictly in front of the liquids' surfaces
/// (`liquids::BACK`) and strictly behind every static of list 0 (`statics::LIST_0_BACK`).
pub(crate) const FOOTPRINTS_BACK: f32 = 4_200.0;
const _: () = assert!(
    crate::statics::LIST_0_BACK < FOOTPRINTS_BACK && FOOTPRINTS_BACK < crate::liquids::BACK
);

impl InOrder {
    /// The order of a footprint on the ground at `position`, the camera looking at `looked`
    /// (`0x62FF60`, `0x639B50`; docs/re/drawing.md, "The footprints"): over liquids and before
    /// list 0.
    pub(crate) fn in_footprints(position: Vec3, looked: Vec3) -> Self {
        let place = crate::models::place_of(position);
        let anchor = Vec4::new(place.x, 0.0, place.z, 0.0);
        Self::of(anchor, FOOTPRINTS_BACK, anchor.xyz(), looked, 0.0)
    }

    /// Static footprint order anchored at `position` with `looked = position`, paired with
    /// [`Self::list_0_shift`] so stationary footprint meshes are built once.
    pub(crate) fn in_footprints_local(position: Vec3) -> Self {
        Self::in_footprints(position, position)
    }

    /// The order of an FX object of list 0 on the ground at `position`, the camera looking at
    /// `looked` ([`Orders::in_list_0`]).
    pub(crate) fn in_list_0(position: Vec3, looked: Vec3) -> Self {
        let place = crate::models::place_of(position);
        let anchor = Vec4::new(place.x, 0.0, place.z, LAST_PLACE);
        Self::of(
            anchor,
            crate::statics::LIST_0_BACK,
            anchor.xyz(),
            looked,
            0.0,
        )
    }

    /// View-dependent shift along the line of sight matching [`Self::in_footprints`] at `looked`
    /// when added to vertices built with [`Self::in_footprints_local`] at `origin`.
    pub(crate) fn list_0_shift(origin: Vec3, looked: Vec3) -> Vec3 {
        iso::forward() * (ACROSS * (looked - origin).dot(iso::right()))
    }

    /// How far `vertex`, from a mesh's origin `origin`, lies behind the order's depth along the
    /// line of sight toward the camera: below 0 where it lies nearer the camera. On a floor, the
    /// nearer of its place's depth and the floor's where the vertex shows, as `models.wesl`
    /// takes the nearer of the two for a model's vertex: the ground point under the plane's
    /// point on its line of sight, as far behind as what stands on the floor lies, ordered as
    /// `order.wesl` orders it.
    fn shift(&self, vertex: Vec3, origin: Vec3) -> f32 {
        let placed = self.placed(vertex, origin);
        self.on_floor(vertex, origin)
            .map_or(placed, |on| placed.max(on))
    }

    /// How far `vertex`, from a mesh's origin `origin`, lies behind its place's depth along the
    /// line of sight toward the camera ([`Self::shift`]).
    fn placed(&self, vertex: Vec3, origin: Vec3) -> f32 {
        (self.place - origin - vertex).dot(-iso::forward()) + self.beyond
    }

    /// How far `vertex`, from a mesh's origin `origin`, lies behind its floor's depth where it
    /// shows ([`Self::shift`]), if the order stands on a floor.
    fn on_floor(&self, vertex: Vec3, origin: Vec3) -> Option<f32> {
        let back = -iso::forward();
        let floor = self.floor?;
        let world = origin + vertex;
        let plane = world + back * ((floor.height - world.y) / back.y);
        let under = Vec3::new(plane.x, 0.0, plane.z) - back * floor.behind;
        Some(
            (under - world).dot(back)
                + ACROSS * (under - floor.looked).dot(iso::right())
                + floor.own,
        )
    }

    /// `vertex`, from a mesh's origin `origin`, laid along the line of sight where a texel of the
    /// model of the order ([`Orders::over`]) at its place lies ([`Quads::as_drawn`]): at the
    /// order's depth plus its own depth from the model's root, squeezed as `models.wesl` squeezes
    /// a model's, on a floor no further back than the floor's plane brought forward by its own
    /// depth squeezed as there. The own depth is taken from the root whatever the mesh's origin,
    /// the root or the world's start (#3842): from the world's start it was the vertex's whole
    /// depth in the world, which brought the quads some thousands of units nearer.
    pub(crate) fn drawn(&self, vertex: Vec3, origin: Vec3) -> Vec3 {
        let own = (origin + vertex - self.root).dot(-iso::forward());
        let placed = self.placed(vertex, origin) + SQUEEZE * own;
        let shift = self
            .on_floor(vertex, origin)
            .map_or(placed, |on| placed.max(on + ON_FLOOR_SQUEEZE * own));
        vertex - iso::forward() * shift
    }

    /// `vertex`, from a mesh's origin `origin`, laid back along the line of sight to the order's
    /// depth where it lies nearer the camera ([`Quads::in_order`]).
    pub(crate) fn no_nearer(&self, vertex: Vec3, origin: Vec3) -> Vec3 {
        vertex - iso::forward() * self.shift(vertex, origin).min(0.0)
    }

    /// `vertex`, from a mesh's origin `origin`, laid back along the line of sight to `by` units
    /// behind the order's depth where it lies nearer than that ([`Self::no_nearer`] with a
    /// margin): what the original draws before a quad of its own system at the order's depth,
    /// that quad's depth not tested, so that it never covers it (a stargate's window under its
    /// whirls, #2539).
    pub(crate) fn behind(&self, vertex: Vec3, origin: Vec3, by: f32) -> Vec3 {
        vertex - iso::forward() * (self.shift(vertex, origin) - by).min(0.0)
    }

    /// `vertex`, from a mesh's origin `origin`, laid along the line of sight at the order's depth
    /// ([`Quads::at_order`]).
    pub(crate) fn on(&self, vertex: Vec3, origin: Vec3) -> Vec3 {
        vertex - iso::forward() * self.shift(vertex, origin)
    }

    /// The depth `behind` units of a model's own depth behind a model rooted at `root` of the
    /// anchor `anchor` (its cell's centre and its place in the cell), its place `sunk` units
    /// further back (under a liquid's surface, `models::Sunk`), the camera looking at `looked`, as
    /// `models.wesl` lays the model's texels: its place's depth and the root's own depth from the
    /// anchor, less `behind`, squeezed.
    fn of(anchor: Vec4, sunk: f32, root: Vec3, looked: Vec3, behind: f32) -> Self {
        let back = -iso::forward();
        let place = Vec3::new(anchor.x, 0.0, anchor.z) - back * sunk;
        let own = (root - anchor.xyz()).with_y(0.0).dot(back);
        Self {
            place,
            beyond: ACROSS * (place - looked).dot(iso::right())
                + CHAIN * anchor.w
                + SQUEEZE * (own - behind),
            floor: None,
            drawn: false,
            root,
        }
    }
}

/// The variants and the materials of their layers, one a texture and a blend.
fn begin(
    mut commands: Commands,
    data: Option<Res<Data>>,
    assets: Res<AssetServer>,
    mut materials: ResMut<Assets<Effect>>,
) {
    let mut made: Vec<(MaterialKey, Material)> = Vec::new();
    let mut mixed: Vec<((&'static str, bool, bool), Material)> = Vec::new();
    // A fire's material of its layers drawn as one ([`mixes`]), of list 4 or not.
    let mut mixed_of = |fire: &Fire, over: bool, materials: &mut Assets<Effect>| -> Material {
        let key = (fire.texture, over, fire.tinted);
        if let Some((_, material)) = mixed.iter().find(|(k, _)| *k == key) {
            return material.clone();
        }
        let image = data
            .as_ref()
            .and_then(|data| particle_texture(&data.0.assets, &assets, fire.texture));
        let material = image.map(|image| {
            let material = mixed_material(image);
            materials.add(match (over, fire.tinted) {
                (true, _) => over_all(material),
                (false, true) => among_objects(material),
                (false, false) => material,
            })
        });
        mixed.push((key, material.clone()));
        material
    };
    let mut variants = Vec::new();
    for variant in VARIANTS {
        let Some(fire) = fire(variant) else {
            continue;
        };
        if mixes(&fire) {
            let layers = [false, true].map(|over| vec![mixed_of(&fire, over, &mut materials)]);
            variants.push((variant, Arc::new(fire), layers));
            continue;
        }
        let [layers, over] = [false, true].map(|over| {
            fire.blends
                .iter()
                .map(|&blend| {
                    let key = (fire.texture, blend, over, fire.tinted);
                    if let Some((_, material)) = made.iter().find(|(k, _)| *k == key) {
                        return material.clone();
                    }
                    let image = data
                        .as_ref()
                        .and_then(|data| particle_texture(&data.0.assets, &assets, fire.texture));
                    if image.is_none() {
                        warn!("fx: no texture {}; its effects are not drawn", fire.texture);
                    }
                    let material = image.map(|image| {
                        let material = blend_material(image, blend);
                        // A tinted one among the objects, as the world's camera draws it
                        // (#3459).
                        materials.add(match (over, fire.tinted) {
                            (true, _) => over_all(material),
                            (false, true) => among_objects(material),
                            (false, false) => material,
                        })
                    });
                    made.push((key, material.clone()));
                    material
                })
                .collect::<Vec<_>>()
        });
        variants.push((variant, Arc::new(fire), [layers, over]));
    }
    // The steps' small fire takes the fires' materials, and its burnt ground one added.
    let step = small_fire();
    let layers = if mixes(&step) {
        vec![mixed_of(&step, false, &mut materials)]
    } else {
        step.blends
            .iter()
            .map(|&blend| {
                made.iter()
                    .find(|(key, _)| *key == (step.texture, blend, false, step.tinted))
                    .or_else(|| {
                        made.iter().find(|((texture, of, over, _), _)| {
                            (*texture, *of, *over) == (step.texture, blend, false)
                        })
                    })
                    .and_then(|(_, material)| material.clone())
            })
            .collect()
    };
    let ground = data
        .as_ref()
        .and_then(|data| particle_texture(&data.0.assets, &assets, GROUND_TEXTURE))
        .map(|image| materials.add(particle_material(image, AlphaMode::Add)));
    commands.insert_resource(StepFires {
        fire: Arc::new(step),
        breath: Arc::new(breath_small_fire()),
        layers,
        ground,
    });
    // The last burnings: their flames of `PARTICLE_CLOUD01` added, their scorches laid over by
    // their alpha.
    let image = |name: &str| {
        data.as_ref()
            .and_then(|data| particle_texture(&data.0.assets, &assets, name))
    };
    let flames: Vec<(u8, Arc<Fire>)> = [7, 8]
        .into_iter()
        .filter_map(|variant| Some((variant, Arc::new(death_flames(variant)?))))
        .collect();
    let flame = flames
        .first()
        .and_then(|(_, fire)| image(fire.texture))
        .map(|image| materials.add(particle_material(image, AlphaMode::Add)));
    let scorches = [false, true].map(|even| {
        image(scorch_texture(even))
            .map(|image| materials.add(particle_material(image, AlphaMode::Blend)))
    });
    commands.insert_resource(DeathFires {
        flames,
        flame,
        scorches,
    });
    commands.insert_resource(Fires { variants });
}

/// Leaves a small fire at each step of the hero that wears six pieces of set 23 (`0x63918C`,
/// #1808), at its place on its level, untinted by the night as the fires; and one where a Big
/// Demon's step or a creature's cast asks for one ([`SmallFire`], #2898, #3028), on its building
/// floor's layer (`buildings::Layered::at`, `0x62AE90`; docs/re/drawing.md, "Buildings: masks and
/// layers").
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources, readers, and queries as arguments"
)]
fn kindle(
    mut commands: Commands,
    mut steps: MessageReader<crate::sound::HeroStep>,
    mut cast: MessageReader<SmallFire>,
    step_fires: Option<Res<StepFires>>,
    heights: Option<Res<crate::terrain::Heights>>,
    buildings: Option<Res<crate::buildings::Buildings>>,
    heroes: Query<(
        Entity,
        &crate::hero::Body,
        Option<&crate::fight::Holding>,
        Option<&crate::buildings::Layered>,
    )>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Some(step_fires) = step_fires else {
        steps.clear();
        cast.clear();
        return;
    };
    for &SmallFire {
        at,
        object,
        level,
        caster,
        breath,
    } in cast.read()
    {
        let fire = if breath {
            &step_fires.breath
        } else {
            &step_fires.fire
        };
        let anchor_at = object.unwrap_or(at);
        let layered = heights
            .as_deref()
            .map(|heights| crate::buildings::Layered::at(heights, anchor_at.x, anchor_at.z, level));
        light_small_fire(
            &mut commands,
            (&step_fires, fire, &mut meshes),
            (at, level, layered, buildings.as_deref()),
            (caster, !breath),
            object,
        );
    }
    let Some((hero, body, holding, layered)) = heroes.iter().next() else {
        steps.clear();
        return;
    };
    let fiery = holding.is_some_and(|holding| holding.0.sets.fiery_steps());
    // At the step's point, its object at the hero's place.
    for &crate::sound::HeroStep { at, point } in steps.read() {
        if !fiery {
            continue;
        }
        light_small_fire(
            &mut commands,
            (&step_fires, &step_fires.fire, &mut meshes),
            (point, body.level(), layered.copied(), buildings.as_deref()),
            (Some(hero), true),
            Some(at),
        );
    }
}

/// A small fire at `at` on `level`, in the layer of a building's of `layered`, whose strikes are
/// those of `caster`, none for none, over its burnt ground where `burnt` asks for it (the variant
/// 2's, `0x79F7D0` by its byte `+0x20AC`), its object at `object` where that is not `at`.
fn light_small_fire(
    commands: &mut Commands,
    (step_fires, variant, meshes): (&StepFires, &Arc<Fire>, &mut Assets<Mesh>),
    (at, level, layered, buildings): (
        Vec3,
        crate::terrain::Level,
        Option<crate::buildings::Layered>,
        Option<&crate::buildings::Buildings>,
    ),
    (caster, burnt): (Option<Entity>, bool),
    object: Option<Vec3>,
) {
    {
        let mut handles = Vec::new();
        let mut ground = None;
        let visibility = layered
            .zip(buildings)
            .map_or(Visibility::default(), |(layered, buildings)| {
                layered.visibility(buildings)
            });
        let mut fire = commands.spawn((
            Transform::from_translation(at),
            visibility,
            daynight::Light(variant.light),
            DespawnOnExit(AppState::InGame),
        ));
        if let Some(layered) = layered {
            fire.insert(layered);
        }
        fire.with_children(|parts| {
            let untinted = bevy::camera::visibility::RenderLayers::layer(iso::UNTINTED);
            for material in step_fires.layers.iter().flatten() {
                let mesh = meshes.add(empty());
                handles.push(mesh.clone());
                parts.spawn((
                    Mesh3d(mesh),
                    MeshMaterial3d(material.clone()),
                    Transform::default(),
                    bevy::camera::visibility::NoFrustumCulling,
                    untinted.clone(),
                ));
            }
            if let Some(material) = step_fires.ground.clone().filter(|_| burnt) {
                let mesh = meshes.add(empty());
                ground = Some(mesh.clone());
                parts.spawn((
                    Mesh3d(mesh),
                    MeshMaterial3d(material),
                    Transform::from_translation(Vec3::Y * crate::iso::GROUND_LIFT),
                    bevy::camera::visibility::NoFrustumCulling,
                    untinted,
                ));
            }
        });
        let index = usize::try_from(fire.id().index_u32()).unwrap_or(0);
        fire.insert(StepFire {
            fire: variant.clone(),
            system: System::new(variant.count),
            dice: crate::seed::dice(SEED ^ index),
            meshes: handles,
            ground,
            top_detail: burnt,
            level,
            caster,
            object: object.map(Vec3::xz),
            cooldown: 0.0,
        });
    }
}

/// The quads of a fire's layer `layer` of its system `system`, facing the camera.
pub(crate) fn layer_quads(fire: &Fire, system: &System, layer: usize) -> Quads {
    let mut quads = Quads::default();
    for particle in system
        .particles
        .iter()
        .filter(|p| usize::from(p.layer) == layer)
    {
        push_particle(&mut quads, fire, particle, 1.0);
    }
    quads
}

/// Whether a fire's layers are drawn as one mesh in the order of their particles' births
/// ([`mixed_material`]): two or more, some added by their alpha and some laid over, none added
/// whole.
pub(crate) fn mixes(fire: &Fire) -> bool {
    fire.layers.len() > 1
        && fire.blends.contains(&Blend::Add)
        && fire.blends.contains(&Blend::Over)
        && !fire.blends.contains(&Blend::Whole)
}

/// The quads of every layer of a fire's system `system` in the order of its particles' births
/// (docs/decisions/drawing.md, "A system's particles drawn in the order of their births"), facing
/// the camera, an added layer's alpha negative ([`mixed_material`]).
pub(crate) fn mixed_quads(fire: &Fire, system: &System) -> Quads {
    let mut quads = Quads::default();
    for particle in &system.particles {
        let added = fire.blends.get(usize::from(particle.layer)) == Some(&Blend::Add);
        push_particle(&mut quads, fire, particle, if added { -1.0 } else { 1.0 });
    }
    quads
}

/// The quads of a fire's system for its `meshes` meshes: one of its layers in the order of their
/// particles' births where it [`mixes`] them, else one a layer.
pub(crate) fn drawn_quads(fire: &Fire, system: &System, meshes: usize) -> Vec<Quads> {
    if mixes(fire) && meshes == 1 {
        return vec![mixed_quads(fire, system)];
    }
    (0..meshes)
        .map(|layer| layer_quads(fire, system, layer))
        .collect()
}

/// A particle's quad of its layer's ramp at its life, its texture's frame of the grid, its alpha
/// times `sign`.
fn push_particle(quads: &mut Quads, fire: &Fire, particle: &Particle, sign: f32) {
    let layer = usize::from(particle.layer);
    let ramp = &fire.ramps[layer.min(fire.ramps.len() - 1)];
    let grid = f32::from(fire.grid.max(1));
    // Its frame's square of the texture's grid.
    let side = fire.grid.max(1);
    let frame = Vec2::new(
        f32::from(particle.frame % side),
        f32::from(particle.frame / side % side),
    );
    let [r, g, b, a] = ramp.at(particle.life);
    quads.push(
        world(particle.place),
        particle.size * iso::MODEL_SCALE,
        particle.angle,
        (frame / grid, 1.0 / grid),
        [r, g, b, a * sign],
    );
}

/// Runs each step's small fire a frame on (`0x79F6D0`): its particles, emitted while its clock is
/// below [`SMALL_FIRE_EMITS`] and drawn at the top detail alone where [`StepFire::top_detail`]
/// asks it, and its burnt ground's frame, drawn at every detail (`0x79F7D0`, the quad of a half
/// side of [`GROUND_HALF`] turned by a half turn); it goes once it emits no more and its last
/// particle and its ground are gone.
fn smoulder(
    mut commands: Commands,
    time: Res<Time>,
    mut fires: Query<(Entity, &mut StepFire)>,
    mut meshes: ResMut<Assets<Mesh>>,
    settings: Option<Res<crate::settings::Settings>>,
) {
    let dt = time.delta_secs().min(0.1);
    let top = crate::settings::detail(settings.as_deref()) == 2;
    for (entity, mut step) in &mut fires {
        let StepFire {
            fire,
            system,
            dice,
            meshes: layers,
            ground,
            top_detail,
            ..
        } = &mut *step;
        // The variant 2's flames and smoke at the top detail alone (`DETAILLEVEL` 2).
        let drawn = top || !*top_detail;
        let fire: &Fire = fire;
        system.update(dt, &fire.layers);
        if system.clock < SMALL_FIRE_EMITS {
            system.emit(&fire.blocks, &fire.layers, fire.count, dice);
        }
        let frame = ground_frame(system.clock);
        if system.clock >= SMALL_FIRE_EMITS && system.particles.is_empty() && frame.is_none() {
            commands.entity(entity).despawn();
            continue;
        }
        let quads = if drawn {
            drawn_quads(fire, system, layers.len())
        } else {
            layers.iter().map(|_| Quads::default()).collect()
        };
        for (quads, handle) in quads.into_iter().zip(layers) {
            if let Some(mut mesh) = meshes.get_mut(handle) {
                quads.into_mesh(&mut mesh);
            }
        }
        if let Some(mut mesh) = ground.as_ref().and_then(|handle| meshes.get_mut(handle)) {
            let mut quads = Quads::default();
            if let Some(frame) = frame {
                let half = GROUND_HALF;
                let grid = f32::from(GROUND_GRID);
                let corner = Vec2::new(
                    f32::from(frame % GROUND_GRID),
                    f32::from(frame / GROUND_GRID % GROUND_GRID),
                ) / grid;
                let side = 1.0 / grid;
                // The angle π and the grid's half turn of each frame cancel: the frame lies
                // upright, `u` along its `x`, its top row on the far side.
                quads.push_corners(
                    [
                        world([-half, -half, 0.0]),
                        world([half, -half, 0.0]),
                        world([half, half, 0.0]),
                        world([-half, half, 0.0]),
                    ],
                    [
                        corner,
                        corner + Vec2::new(side, 0.0),
                        corner + Vec2::splat(side),
                        corner + Vec2::new(0.0, side),
                    ],
                    [1.0; 4],
                );
            }
            quads.into_mesh(&mut mesh);
        }
    }
}

/// Strikes from each fire smoke, and from a geyser while it bursts, at most once a second, every
/// living creature on its level within its size and 50 of its point, the hero, the peaceful and
/// the hostile alike, as nobody's (`0x5A6680`, `0x5AB490`, `0x5FF7C0`; `0x5ABD80`'s cases `0x32D`,
/// `0x36C` and `0x36F`; #2518): the fire's physical and fire damage, sure, through their
/// resistances (`fight::Burn`, `opensacred_rules::fight::scald`); its reach and its cooldown are
/// `opensacred_rules::fight::scalds` and `scald_cooled`. Fires standing outside the active 3 × 3
/// about the hero stand off the timer (`0x495711`, `0x5FE930`; [`crate::sectors::active`]).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn scald(
    time: Res<Time>,
    mut burns: MessageWriter<crate::fight::Burn>,
    mut fires: Query<(&mut Burning, &GlobalTransform)>,
    (bodies, hero): (
        Query<&Transform, With<crate::hero::Body>>,
        Option<Res<crate::hero::Hero>>,
    ),
    creatures: Query<
        (
            Entity,
            &Transform,
            &crate::crowd::InTheWay,
            &crate::fight::Health,
            Option<&crate::arrows::Size>,
        ),
        (Without<crate::hero::Body>, Without<crate::npcs::Dies>),
    >,
    heroes: Query<
        (
            Entity,
            &Transform,
            &crate::hero::Body,
            &crate::fight::Health,
            Option<&crate::arrows::Size>,
        ),
        Without<crate::npcs::Dies>,
    >,
) {
    let dt = time.delta_secs();
    let hero_at =
        crate::sectors::hero_point(bodies.iter().map(|at| at.translation), hero.as_deref());
    for (mut fire, at) in &mut fires {
        if hero_at.is_some_and(|hero| !crate::sectors::active(hero, at.translation())) {
            continue;
        }
        fire.cooldown = opensacred_rules::fight::scald_cooled(fire.cooldown, dt);
        let bursting = fire
            .geyser
            .as_ref()
            .is_none_or(|(geyser, _)| geyser.bursting());
        let Some(damages) = opensacred_rules::fight::scald(fire.variant).filter(|_| bursting)
        else {
            continue;
        };
        if fire.cooldown > 0.0 {
            continue;
        }
        let here = at.translation().xz();
        let within = |place: &Transform, size: Option<&crate::arrows::Size>| {
            let size = size.map_or(opensacred_rules::arrows::size(0), |size| size.0);
            opensacred_rules::fight::scalds((place.translation.xz() - here).length(), size)
        };
        let creatures = creatures
            .iter()
            .filter(|(_, place, way, health, size)| {
                way.creature
                    && way.level == fire.level
                    && health.current > 0
                    && within(place, *size)
            })
            .map(|(target, ..)| target);
        let heroes = heroes
            .iter()
            .filter(|(_, place, body, health, size)| {
                body.level() == fire.level && health.current > 0 && within(place, *size)
            })
            .map(|(target, ..)| target);
        let mut struck = false;
        for target in creatures.chain(heroes) {
            burns.write(crate::fight::Burn { target, damages });
            struck = true;
        }
        if struck {
            fire.cooldown = opensacred_rules::fight::SCALD_PERIOD;
        }
    }
}

/// Strikes from each small fire with a caster, at most once a second, every living creature
/// hostile to its caster on its level within [`opensacred_rules::fight::SMALL_FIRE_REACH`] and its
/// size of it (`0x5AB490`, `0x5AE436`): the caster's strike of the fire's damages of its strength
/// and dexterity, sure, through the resistances (`0x5AE44D`). Of a hero's, the creatures hostile
/// to the hero, never the hero; of a creature's, the living hostile to it (`0x548F60`): the hero
/// where it is hostile to the hero, and the creatures hostile to it by their sides, its fellows
/// left out (#3028). One whose caster is gone from the world ends at once, at any frame, as its
/// gathering ends it where its caster's stamp differs (`0x5AB4ED`–`0x5AB508`;
/// `crate::fight::caster_here`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn scorch(
    mut commands: Commands,
    time: Res<Time>,
    mut hits: MessageWriter<crate::fight::Hit>,
    mut fires: Query<(Entity, &mut StepFire, &Transform)>,
    (casters, bodies, minds): (
        Query<(&crate::fight::Combat, Option<&crate::ai::Mind>)>,
        Query<(), With<crate::hero::Body>>,
        Query<&crate::ai::Mind>,
    ),
    heroes: Query<
        (
            Entity,
            &Transform,
            &crate::hero::Body,
            &crate::fight::Health,
            Option<&crate::arrows::Size>,
        ),
        Without<crate::npcs::Dies>,
    >,
    creatures: Query<
        (
            Entity,
            &Transform,
            &crate::crowd::InTheWay,
            &crate::ai::Mind,
            &crate::fight::Health,
            Option<&crate::arrows::Size>,
        ),
        (Without<crate::hero::Body>, Without<crate::npcs::Dies>),
    >,
) {
    let dt = time.delta_secs();
    for (entity, mut step, at) in &mut fires {
        step.cooldown = (step.cooldown - dt).max(0.0);
        let Some(caster) = step.caster else {
            continue;
        };
        let here = (
            bodies.contains(caster),
            minds.get(caster).ok().map(|mind| &mind.thinks),
        );
        if !crate::fight::caster_here(here) {
            debug!("fx: the small fire {entity} goes out with its caster {caster}");
            commands.entity(entity).despawn();
            continue;
        }
        if step.cooldown > 0.0 {
            continue;
        }
        let Ok((combat, caster_mind)) = casters.get(caster) else {
            continue;
        };
        let combat = &combat.0;
        let damages = opensacred_rules::fight::small_fire_damages(
            combat.attributes[0],
            combat.attributes[2],
            [combat.multipliers[0], combat.multipliers[1]],
        );
        let here = step.object.unwrap_or(at.translation.xz());
        let within = |place: &Transform, size: Option<&crate::arrows::Size>| {
            let reach = opensacred_rules::fight::SMALL_FIRE_REACH
                + size.map_or(opensacred_rules::arrows::size(0), |size| size.0);
            (place.translation.xz() - here).length() < reach
        };
        let hostile = |mind: &crate::ai::Mind| match caster_mind {
            Some(caster) => caster.hostile_to(mind),
            None => mind.hostile(),
        };
        let creatures = creatures
            .iter()
            .filter(|&(target, place, way, mind, health, size)| {
                target != caster
                    && way.creature
                    && way.level == step.level
                    && health.current > 0
                    && hostile(mind)
                    && within(place, size)
            })
            .map(|(target, ..)| target);
        // A creature's fire takes the hero where the creature is hostile to the hero.
        let heroes = heroes
            .iter()
            .filter(|&(target, place, body, health, size)| {
                caster_mind.is_some_and(|caster| caster.hostile())
                    && target != caster
                    && body.level() == step.level
                    && health.current > 0
                    && within(place, size)
            })
            .map(|(target, ..)| target);
        let mut struck = false;
        for target in creatures.chain(heroes) {
            hits.write(crate::fight::Hit {
                attacker: caster,
                target,
                share: 1.0,
                ranged: false,
                art: None,
                fixed: Some(damages),
                kind: crate::fight::Kind::Plain,
                word: crate::fight::Word::None,
                ward: false,
                object: true,
                weapon: None,
            });
            struck = true;
        }
        if struck {
            step.cooldown = opensacred_rules::fight::SMALL_FIRE_PERIOD;
        }
    }
}

/// Gives each new fire its particles, its layers' meshes and its light.
fn light(
    mut commands: Commands,
    fires: Res<Fires>,
    unlit: Query<(Entity, &Unlit, &Transform)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for (entity, &Unlit(variant, level, over), at) in &unlit {
        commands.entity(entity).remove::<Unlit>();
        let (x, z) = (at.translation.x, at.translation.z);
        debug!(
            "fx: a fire of the variant {variant} at {:?}",
            crate::paths::cell_of(x, z)
        );
        let Some((_, fire, layers)) = fires.variants.iter().find(|(v, ..)| *v == variant) else {
            continue;
        };
        let materials = &layers[usize::from(over)];
        let mut handles = Vec::new();
        commands.entity(entity).with_children(|layers| {
            for material in materials {
                let Some(material) = material.clone() else {
                    continue;
                };
                let mesh = meshes.add(empty());
                // A system that the light at it does not tint keeps its colours by night: the
                // camera after the night's pass draws it (#1191).
                let layer = layers
                    .spawn((
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(material),
                        Transform::default(),
                        Aabb::default(),
                        bevy::camera::visibility::NoAutoAabb,
                    ))
                    .insert_if(
                        bevy::camera::visibility::RenderLayers::layer(iso::UNTINTED),
                        || !fire.tinted,
                    )
                    .id();
                handles.push((layer, mesh));
            }
        });
        let index = usize::try_from(entity.index_u32()).unwrap_or(0);
        let mut dice = crate::seed::dice(SEED ^ index);
        let geyser = (variant == GEYSER).then(|| (Geyser::new(&mut dice), (**fire).clone()));
        let mut burning = commands.entity(entity);
        burning.insert(Burning {
            variant,
            fire: fire.clone(),
            system: System::new(fire.count),
            dice,
            layers: handles,
            geyser,
            level,
            cooldown: 0.0,
            over,
        });
        if fire.light > 0.0 {
            burning.insert(daynight::Light(fire.light));
        }
    }
}

/// The geyser's variant of the smoke class, and its bursts' two sounds (`0x76E2D0`).
const GEYSER: u8 = 7;
const GEYSER_SOUNDS: [u32; 2] = [211, 212];
/// The rate's factor of a geyser's burst's sound, its base and its roll (`playSFX`'s third
/// argument, at `0x76E521` and `0x76E570`).
const GEYSER_RATE: (f32, crate::sfx::Roll) = (0.4, crate::sfx::Roll::Share(0.2));

/// The geysers' sound's latch, which every geyser shares (`0x17EEBC8`).
#[derive(Resource, Default)]
struct GeyserLatch(bool);

/// Runs each fire's particles a frame on, carried by the renderer's wind (`0x76E2D0`), and lays
/// its layers' quads out facing the camera; a geyser runs its clock first, its burst's sound at
/// it, one of two at the rate's factor [`GEYSER_RATE`]. Each layer takes its quads' bounds, by
/// which the cameras leave it out, and its mesh is laid out only near a camera's view ([`Views`]).
fn burn(
    (time, clock, preroll): (Res<Time>, Option<Res<crate::daynight::Clock>>, Res<Preroll>),
    mut fires: Query<(
        Entity,
        &mut Burning,
        &GlobalTransform,
        Option<&crate::buildings::Layered>,
    )>,
    (mut meshes, mut bounds): (ResMut<Assets<Mesh>>, Query<&mut Aabb>),
    (mut latch, mut sounds): (ResMut<GeyserLatch>, MessageWriter<crate::sfx::Play>),
    (orders, views): (Orders, Views),
) {
    let dt = time.delta_secs().min(0.1);
    let wind = clock
        .as_deref()
        .map_or([0.0; 3], crate::daynight::Clock::wind);
    for (entity, mut burning, at, layered) in &mut fires {
        // At its object's place in the order, after its cell's statics and under what a row
        // nearer draws (#2188); on an upper storey's floor, no further back than its plane
        // (#2220); one of list 4 over every sprite (#3286).
        let place = at.translation();
        let order = orders.after_statics_in(place, layered);
        let over = burning.over;
        let Burning {
            fire,
            system,
            dice,
            layers,
            geyser,
            ..
        } = &mut *burning;
        let fire: &Arc<Fire> = fire;
        // A load's first frame runs it on first (#3805), a geyser's sounds at the frame's own
        // step alone.
        for (dt, own_step) in preroll.steps(dt) {
            let fire: &Fire = match geyser.as_mut() {
                Some((geyser, own)) => {
                    if let Jet::Bursts { sounds: true } = geyser.update(dt, own, &mut latch.0, dice)
                        && own_step
                    {
                        let pick = usize::try_from(dice.below(2)).unwrap_or(0);
                        sounds.write(crate::sfx::Play {
                            sound: crate::sfx::Of::Id(GEYSER_SOUNDS[pick]),
                            at: Some(entity),
                            rate: GEYSER_RATE,
                        });
                    }
                    own
                }
                None => fire,
            };
            let blown: Vec<_> = fire.layers.iter().map(|layer| layer.blown(wind)).collect();
            // Its update's blown layers age its new particles too (`0x764760`).
            system.update(dt, &blown);
            system.emit(&fire.blocks, &blown, fire.count, dice);
        }
        let fire: &Fire = geyser.as_ref().map_or(fire.as_ref(), |(_, own)| own);
        for (mut quads, (layer, handle)) in drawn_quads(fire, system, layers.len())
            .into_iter()
            .zip(layers)
        {
            if over {
                quads.ahead(crate::statics::LIST_4_FORWARD);
            } else {
                quads.in_order(order, place);
            }
            let around = quads.bounds();
            if let Ok(mut bounds) = bounds.get_mut(*layer) {
                *bounds = around;
            }
            if views.near(&around, at) {
                quads.lay(&mut meshes, handle);
            }
        }
    }
}

/// The fires' loop, `INDOORFIRE_LOOP`, how many of it play at most, and how near the hero a fire
/// sounds, in the original's screen pixels (`0x690420`).
const FIRE_LOOP: u32 = 210;
const LOOPS: usize = 4;
const NEAR: i32 = 300;

/// The loop's place's factor of a fire of the variant `variant` (`0x690587`, `playSFX`'s seventh
/// argument, `sfx::placed_by`, #3331), by its type: 0.3 for `FX_FI_SMOKE_S`
/// and the smallest `FX_FIRE_L`, 0.4 for the middle ones and the magic fire 904 (the variant 13,
/// #2830), 0.6 for the largest; none for a smoke.
fn crackle_volume(variant: u8) -> Option<f32> {
    match variant {
        4 | 10 => Some(0.3),
        5 | 11 | 13 => Some(0.4),
        6 | 12 => Some(0.6),
        _ => None,
    }
}

/// The loop's place's factor of a fire, a world's of its variant ([`crackle_volume`]) or a step's
/// small fire's ([`STEP_FIRE_VOLUME`]): as loud as any sample at the fire, silent sooner.
fn volume_of(burning: Option<&Burning>) -> Option<f32> {
    match burning {
        Some(burning) => crackle_volume(burning.variant),
        None => Some(STEP_FIRE_VOLUME),
    }
}

/// One active fire loop: its source entity, audio handle, and last applied `(volume, pan)`.
type CrackleLoop = (
    Entity,
    Handle<bevy_kira_audio::AudioInstance>,
    Option<(f32, f32)>,
);

/// The fires' loops that play, each at its fire with its last applied `(volume, pan)`.
#[derive(Resource, Default)]
struct Crackles(Vec<CrackleLoop>);

/// The fires' loop near the hero (`0x690420`, `0x678E40`): at each frame, while fewer than four
/// play, one more starts at the nearest untracked fire within 300 pixels (at most one loop per
/// fire), looping at the sample's rate; each plays at its fire's place by its factor
/// ([`volume_of`]), and stops when its fire goes or is further than 300.
/// Places the fire loops at every frame (docs/decisions/sound.md, "Placed sounds placed again at
/// every frame"), picking the nearest qualifying fire within [`NEAR`] (docs/decisions/sound.md,
/// "Fire loops pick the nearest fire within 300").
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their filters"
)]
fn crackle(
    mut crackles: ResMut<Crackles>,
    fires: Query<(Entity, Option<&Burning>, &GlobalTransform), Or<(With<Burning>, With<StepFire>)>>,
    heroes: Query<&GlobalTransform, With<crate::hero::Body>>,
    mut sfx: ResMut<crate::sfx::Sfx>,
    heard: Res<crate::sfx::Listener>,
    assets: Res<AssetServer>,
    (audio, played): (Res<bevy_kira_audio::Audio>, Res<crate::events::Played>),
    mut instances: ResMut<Assets<bevy_kira_audio::AudioInstance>>,
    settings: Option<Res<crate::settings::Settings>>,
) {
    use crate::events::PlayNoted;
    use bevy_kira_audio::prelude::{AudioTween, PlaybackState};
    let Some(hero) = heroes.iter().next().map(GlobalTransform::translation) else {
        return;
    };
    // None at the lowest sound quality (`0x690451`).
    let quiet = crate::settings::low_sound(settings.as_deref());
    let near = |at: &GlobalTransform| {
        !quiet && crate::sfx::screen_distance(at.translation(), hero) <= NEAR
    };
    crackles.0.retain(|(fire, handle, _)| {
        // A loop whose instance is not made yet is starting.
        #[expect(
            clippy::disallowed_methods,
            reason = "a loop's own sound, which steers nothing of the play"
        )]
        let playing = instances.get(handle).is_none_or(|instance| {
            matches!(
                instance.state(),
                PlaybackState::Playing { .. } | PlaybackState::Queued
            )
        });
        let keep = playing && fires.get(*fire).is_ok_and(|(_, _, at)| near(at));
        if !keep && let Some(mut instance) = instances.get_mut(handle) {
            instance.stop(AudioTween::default());
        }
        keep
    });
    // At most one loop per fire (`0x690420`, `0x678E40`), picking the nearest untracked fire
    // within `NEAR` (docs/decisions/sound.md, "Fire loops pick the nearest fire within 300").
    if crackles.0.len() < LOOPS
        && let Some((fire, _)) = fires
            .iter()
            .filter(|(fire, burning, at)| {
                !crackles.0.iter().any(|(playing, ..)| playing == fire)
                    && volume_of(*burning).is_some()
                    && near(at)
            })
            .map(|(fire, _, at)| (fire, crate::sfx::screen_distance(at.translation(), hero)))
            .min_by_key(|&(_, d)| d)
        && let Some((id, file)) = sfx.with_id(FIRE_LOOP)
    {
        let sample = sfx.sample(id, file, &assets);
        let handle = audio
            .play_noted(sample, &played)
            .looped()
            .with_volume(crate::sfx::decibels(0.0))
            .handle();
        debug!(
            "fx: the fires' loop starts at {fire}, {} playing",
            crackles.0.len() + 1
        );
        crackles.0.push((fire, handle, None));
    }
    for (fire, handle, applied) in &mut crackles.0 {
        let Ok((_, burning, at)) = fires.get(*fire) else {
            continue;
        };
        let factor = volume_of(burning).unwrap_or(0.0);
        let (volume, pan) = crate::sfx::placed_at_by(at.translation(), Some(hero), *heard, factor);
        crate::sfx::update_miles(&mut instances, handle, applied, volume, pan);
    }
}

fn end(
    mut commands: Commands,
    crackles: Option<Res<Crackles>>,
    mut instances: ResMut<Assets<bevy_kira_audio::AudioInstance>>,
) {
    commands.remove_resource::<Fires>();
    commands.remove_resource::<StepFires>();
    commands.remove_resource::<DeathFires>();
    for (_, handle, _) in crackles.iter().flat_map(|crackles| &crackles.0) {
        if let Some(mut instance) = instances.get_mut(handle) {
            instance.stop(bevy_kira_audio::prelude::AudioTween::default());
        }
    }
    commands.insert_resource(Crackles::default());
}

/// The FX objects' particle systems.
pub struct FxPlugin;

impl Plugin for FxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<crate::events::Played>();
        bevy::asset::embedded_asset!(app, "effects.wesl");
        crate::shaders::embed_standard(app);
        app.add_plugins(MaterialPlugin::<Effect>::default())
            .init_resource::<Crackles>()
            .init_resource::<GeyserLatch>()
            .init_resource::<Preroll>()
            .add_systems(
                Last,
                end_preroll.run_if(in_state(crate::pause::Play::Running)),
            )
            .add_message::<SmallFire>()
            .add_systems(OnEnter(AppState::InGame), begin)
            .add_systems(OnExit(AppState::InGame), end)
            .add_systems(
                Update,
                (
                    light.run_if(resource_exists::<Fires>),
                    kindle,
                    ignite,
                    burn,
                    burn_on,
                    smoulder,
                    scorch,
                    scald,
                    crackle,
                )
                    .chain()
                    .in_set(Playing)
                    .in_set(Unpaused),
            );
    }
}

#[cfg(test)]
pub(crate) mod tests;
