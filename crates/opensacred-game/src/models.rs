//! The models among the sprites (docs/re/drawing.md, "The models"): the client draws a creature
//! or an object of the world at its cell's place in the draw lists, after the cell's statics, and
//! an ordinary sprite without the depth test, so a sprite drawn later covers a model whole and one
//! drawn earlier lies under it whole. The game draws the sprites at the depths of their places
//! (`order.wesl`); a model's meshes take [`ModelMaterial`], whose vertex shader puts the model at
//! its anchor's place, the centre of the cell its root stands in (a script's object's own cell,
//! wherever its model stands), with a small part of its own depth (`models.wesl`). A model's root
//! carries [`Ordered`], with its slot of the [`Anchors`]
//! that its meshes' tags name; a model that another holds, an NPC's weapon, [`OrderedWith`] its
//! holder, whose slot its meshes take. A model standing on an upper storey's floor lies no
//! further back than the floor's plane, as the sprites standing on it do ([`statics::Floor`]).
//!
//! Among themselves the client's models are ordered by their true depths: it draws each with the
//! depth test and the depth write on, and the sprites with neither, so its depth buffer holds the
//! models' depths alone. The camera's depth prepass draws the models alone, at their true depths
//! (`prepass.wesl`), and over each sample a model's main pass keeps its fragment only if no model's
//! texel lies nearer there (`nearest.wesl`, `standard.wesl`): the nearest model then takes its
//! place among the sprites (#998).
//!
//! A mesh whose texture has translucent texels is drawn twice, as the sprites are
//! (docs/decisions/drawing.md, "Models' translucent meshes drawn twice"): its opaque texels through
//! the depth buffer, then, by a copy of the mesh ([`Fringe`]), the others that the original's alpha
//! test keeps, blended by their alpha in the objects' layer of the blended things ([`Pass`]).
//!
//! A model that the original draws under a liquid's surface ([`Sinks`]) lies, while it stands in
//! a liquid cell ([`Sunk`]), as far back as the liquid cells' miniatures, its translucent texels
//! in their layer.
//!
//! The other passes of [`Pass`] draw what the original lays on a model or in its place: an
//! effect of its type under or over its texels (`model_effects`: [`Effect`], [`Pulse`],
//! [`Bands`]), a skin in place of its own texture (`skins`), and an effect's own model added to
//! the frame or laid over it about the creature it stands at (`dark_wards`, `dwarf_burrows`,
//! `war_cries`). A mesh of an effect keeps its plain material beside the effect's, and the
//! options' detail chooses between them at every frame ([`Dressed`], [`WithEffect`], #2943).

use std::collections::HashMap;

#[cfg(any(test, not(feature = "webgl")))]
use bevy::asset::RenderAssetUsages;
use bevy::asset::{AssetEvent, embedded_asset};
use bevy::camera::visibility::{DynamicSkinnedMeshBounds, NoFrustumCulling, RenderLayers};
use bevy::gltf::Gltf;
use bevy::mesh::skinning::SkinnedMesh;
use bevy::mesh::{MeshTag, MeshVertexBufferLayoutRef};
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
    MaterialPlugin,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, BlendComponent, BlendFactor, BlendOperation, RenderPipelineDescriptor,
    SpecializedMeshPipelineError, TextureFormat,
};
#[cfg(any(test, not(feature = "webgl")))]
use bevy::render::storage::ShaderBuffer;
use bevy::shader::{ShaderDefVal, ShaderRef};
use bevy::world_serialization::{WorldInstance, WorldInstanceReady};

use crate::blended::Layer;
use crate::buildings::{self, Layered};
use crate::fixed_step::LoadTracked as _;
use crate::frame::Step;
use crate::hero::Body;
use crate::npcs::Object;
use crate::slots::Records;
use crate::terrain::Heights;
use crate::{blended, iso, paths, statics};

/// The shader of [`ModelMaterial`], embedded in the binary.
const SHADER: &str = "embedded://opensacred_game/models.wesl";
/// The vertex stage of the prepass of [`ModelMaterial`], embedded in the binary.
const PREPASS: &str = "embedded://opensacred_game/prepass.wesl";

/// A model's place in its cell (`order.wesl`; docs/decisions/drawing.md, "Models among the
/// sprites by cell depth"): after the statics of the cell's chain, which take the places `0..=31`,
/// short of `fx::LAST_PLACE` (33.0) and the next cell of the diagonal, at 33.8. The model's own
/// depth spreads it half a unit either way (`models.wesl`), over the places of a few cells of its
/// diagonal, and far from the next diagonal's.
pub(crate) const PLACE: f32 = 32.0;

/// The original's alpha test of a model's texels, which drops those of alpha 64 or less:
/// `cGranny::render` (`0x405C90`) turns it on for every model, at the device's `ALPHAREF` 64 and
/// `ALPHAFUNC` `GREATER` (`0x643190`), with the texture's alpha in the first stage (docs/re/
/// drawing.md, "The models"). Bevy keeps a texel of alpha at the cutoff or above it, which lies
/// between 64 and 65 of 255. The same as `CUTOFF` of `standard.wesl`, which tests the texels of
/// [`Pass::Fringe`].
pub(crate) const CUTOFF: f32 = 64.5 / 255.0;

/// The alpha of the opaque texels, which [`Pass::Body`] draws: all of it. The same as `OPAQUE`
/// of `standard.wesl`, which leaves them out of [`Pass::Fringe`].
const OPAQUE: f32 = 254.5 / 255.0;

/// A glTF material of a model, drawn at the model's place in the order.
pub type ModelMaterial = ExtendedMaterial<StandardMaterial, InOrder>;

/// The texels of its glTF material that a [`ModelMaterial`] draws.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pass {
    /// Those that the original's alpha test keeps ([`CUTOFF`]), opaque through the depth buffer:
    /// of a material without translucent texels.
    Tested,
    /// The opaque ones ([`OPAQUE`]), through the depth buffer: of a material with translucent
    /// texels, which [`Pass::Fringe`] draws.
    Body,
    /// The translucent ones that the alpha test keeps, blended by their alpha over what lies
    /// behind them, in the model's layer of the blended things (the objects', or under the
    /// liquids for a [`Sunk`] model), as the original blends them; their depth tested and
    /// written, as the original's (docs/re/drawing.md, "The models").
    Fringe(Layer),
    /// All of them added to what lies behind them, as the original adds an effect's texture to the
    /// frame (`ONE`, `ONE`), in the model's layer of the blended things; their depth tested and not
    /// written: of a material that draws an effect on a model (`model_effects`, #1309), and of an
    /// effect's own model at its place, which lies over the creature there where it is nearer and
    /// behind it where it is farther (the Dark Elf's wards, `dark_wards`, #4036; the Dwarf's war
    /// cry's ghosts, `war_cries`, and his burrowing dome's added pass, `dwarf_burrows`, #4038).
    Added(Layer),
    /// As [`Pass::Added`], blended by their alpha over what lies behind them, lit: an effect's
    /// own model that the original lays over the frame (`SRCALPHA`, `INVSRCALPHA`, `0x40D060`)
    /// at its place, its depth tested and not written (the Dwarf's burrowing's dome,
    /// `dwarf_burrows`, #4038).
    Blended(Layer),
    /// All of them over the model's effect and its glow, which lie under them (`model_effects`,
    /// the kinds 1 to 4): opaque through the depth buffer, each texel the effect's and the
    /// glow's colours under the texture's by its alpha, as the original's passes lay them.
    Effect,
    /// All of them added over the model's effect, which lies under them blended at half its
    /// alpha (`model_effects`, the kind 8, #1850), drawn on `iso::UNTINTED` after the night's
    /// pass, their depth tested and written: the original's effect pass and its main pass added
    /// (`ONE`, `ONE`) laid in one, its colour the effect's by its half alpha plus the texture's,
    /// over what lies behind by the rest (premultiplied).
    Hologram,
    /// All of them in place of the model's own, of the texture of the water form's skin taken by
    /// the model's own normals (`skins`, `0x40BD70`), lit, blended by its alpha over what lies
    /// behind them, the alpha test on, their depth written, in the objects' layer of the blended
    /// things.
    Water,
    /// All of them in place of the model's own, a vision's (`skins`, `0x40C320`, #2519): each
    /// texel times its grey, then twice the vision's texture taken by the model's own normals,
    /// unlit, added to what lies behind them, the alpha test on, their depth written, in the
    /// objects' layer of the blended things.
    Vision,
}

/// The models' anchors, floors and lights, which every [`ModelMaterial`] shares, and its pass.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
#[bind_group_data(InOrderKey)]
pub struct InOrder {
    #[cfg_attr(not(feature = "webgl"), storage(100, read_only))]
    #[cfg_attr(
        feature = "webgl",
        texture(100, sample_type = "float", filterable = false)
    )]
    anchors: Handle<Records>,
    #[cfg_attr(not(feature = "webgl"), storage(101, read_only))]
    floors: Handle<Records>,
    #[cfg_attr(not(feature = "webgl"), storage(102, read_only))]
    lights: Handle<Records>,
    /// The effects' lights that shine ([`Anchors::effect_lights`], `fx_lights`).
    #[cfg_attr(not(feature = "webgl"), storage(109, read_only))]
    effect_lights: Handle<Records>,
    /// The effect's texture and the glow's under a [`Pass::Effect`]'s texels, and their offsets,
    /// the effect's in `x` and `y`, the glow's in `z` and `w` (`model_effects`).
    #[texture(103)]
    #[sampler(104)]
    effect: Option<Handle<Image>>,
    #[texture(105)]
    #[sampler(106)]
    glow: Option<Handle<Image>>,
    #[uniform(107)]
    pub offsets: Vec4,
    /// The glow's share of its colour added under the texels: 1 for the kind 1, 0 for the kinds
    /// that draw no glow (#1848), in `x`.
    #[uniform(108)]
    glows: Vec4,
    pass: Pass,
    /// Whether it draws the device's specular highlights ([`Specular`]).
    specular: bool,
    /// Whether its base is lit, by which its pixels leave the night's pass ([`set_lit`], #3693).
    lit: bool,
    /// The veil over what the untinted camera draws (`veil::VEIL`, #3856), which a blended pass
    /// that it draws reads (`standard.wesl`'s `VEILED`).
    #[texture(111)]
    veil: Option<Handle<Image>>,
}

/// What the pipeline of a [`ModelMaterial`] depends on beyond Bevy's own material.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct InOrderKey {
    fringe: bool,
    effect: bool,
    hologram: bool,
    water: bool,
    vision: bool,
    specular: bool,
    /// Lit, of a pass that covers its pixels whole or of one blended over what lies behind
    /// ([`InOrder::lit`]).
    lit_opaque: bool,
    lit_blended: bool,
}

impl From<&InOrder> for InOrderKey {
    fn from(extension: &InOrder) -> Self {
        Self {
            fringe: matches!(extension.pass, Pass::Fringe(_)),
            effect: matches!(extension.pass, Pass::Effect | Pass::Hologram),
            hologram: extension.pass == Pass::Hologram,
            water: extension.pass == Pass::Water,
            vision: extension.pass == Pass::Vision,
            specular: extension.specular,
            lit_opaque: extension.lit
                && matches!(extension.pass, Pass::Tested | Pass::Body | Pass::Effect),
            lit_blended: extension.lit
                && matches!(
                    extension.pass,
                    Pass::Fringe(_) | Pass::Blended(_) | Pass::Water
                ),
        }
    }
}

impl MaterialExtension for InOrder {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }

    /// Bevy's own, its colour encoded for the frame (`srgb`).
    fn fragment_shader() -> ShaderRef {
        crate::shaders::STANDARD.into()
    }

    /// The models' true depths, which Bevy's own prepass fragment stage tests by their alpha as the
    /// main pass does.
    fn prepass_vertex_shader() -> ShaderRef {
        PREPASS.into()
    }

    /// The depths written into the normals' texture as well, which the WebGL build reads.
    #[cfg(feature = "webgl")]
    fn prepass_fragment_shader() -> ShaderRef {
        PREPASS.into()
    }

    /// None: the game's light casts no shadows, the models' own are drawn by `shadows`, and the
    /// prepass's vertex stage, which Bevy's shadow passes would take, squeezes the depth.
    fn enable_shadows() -> bool {
        false
    }

    /// The depth as the vertex shader puts it: a blended material's `depth_bias` is its layer of
    /// the blended things. In the main pass, a model's fragments take only the samples over which
    /// no model's texel lies nearer; the fringe's keep the texels it draws, and write their depth.
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        blended::unbias(descriptor);
        #[cfg(feature = "webgl")]
        keep_normals(descriptor);
        if descriptor
            .vertex
            .shader_defs
            .contains(&ShaderDefVal::from("PREPASS_PIPELINE"))
        {
            return Ok(());
        }
        // The fragment stage reads the model's light by its mesh's tag, and sums the fixed
        // function's light of it (`standard.wesl`).
        descriptor
            .vertex
            .shader_defs
            .push("VERTEX_OUTPUT_INSTANCE_INDEX".into());
        if let Some(fragment) = descriptor.fragment.as_mut() {
            // A blended pass that the untinted camera draws, dimmed by the faded sprites before it
            // (`veil`, #3856).
            if crate::veil::veiled(key.mesh_key) {
                fragment.shader_defs.push("VEILED".into());
                fragment.shader_defs.push("VEIL_SPLIT".into());
            }
            fragment.shader_defs.push("NEAREST".into());
            fragment
                .shader_defs
                .push("VERTEX_OUTPUT_INSTANCE_INDEX".into());
            fragment.shader_defs.push("FIXED_LIGHT".into());
            if key.bind_group_data.specular {
                fragment.shader_defs.push("SPECULAR".into());
            }
            if key.bind_group_data.fringe {
                fragment.shader_defs.push("FRINGE".into());
            }
            if key.bind_group_data.effect {
                fragment.shader_defs.push("EFFECT".into());
            }
            if key.bind_group_data.hologram {
                fragment.shader_defs.push("HOLOGRAM".into());
            }
            if key.bind_group_data.water {
                fragment.shader_defs.push("WATER".into());
            }
            if key.bind_group_data.vision {
                fragment.shader_defs.push("VISION".into());
            }
            // A lit model took the world's colour at its place in its light, which the night's
            // pass must not take again: its opaque pixels write the frame's alpha 0, the share of
            // a pixel that the pass still darkens, and its blended ones take their own share of it
            // away, as their colour covers what lies behind (`night.wesl`, #3693).
            if key.bind_group_data.lit_opaque {
                fragment.shader_defs.push("LEAVES_NIGHT".into());
            }
            if key.bind_group_data.lit_blended
                && let Some(Some(target)) = fragment.targets.first_mut()
                && let Some(blend) = target.blend.as_mut()
            {
                blend.alpha = BlendComponent {
                    src_factor: BlendFactor::Zero,
                    dst_factor: BlendFactor::OneMinusSrcAlpha,
                    operation: BlendOperation::Add,
                };
            }
        }
        if (key.bind_group_data.fringe
            || key.bind_group_data.hologram
            || key.bind_group_data.water
            || key.bind_group_data.vision)
            && let Some(depth) = descriptor.depth_stencil.as_mut()
        {
            depth.depth_write_enabled = Some(true);
        }
        Ok(())
    }
}

/// Has a pipeline of the world's camera take a mesh's normals from the mesh, not from the prepass's
/// texture, which holds the models' depths in the WebGL build (`nearest.wesl`).
#[cfg(feature = "webgl")]
pub fn keep_normals(descriptor: &mut RenderPipelineDescriptor) {
    let taken = ShaderDefVal::from("LOAD_PREPASS_NORMALS");
    descriptor.vertex.shader_defs.retain(|def| *def != taken);
    if let Some(fragment) = descriptor.fragment.as_mut() {
        fragment.shader_defs.retain(|def| *def != taken);
    }
}

/// Every model's anchor, by the slot its root holds, for the shader by its meshes' tags: the
/// centre of the model's cell at the cell's height, from which the model's own depth is measured,
/// and the place in the cell. The place in the order is that centre at height 0, as the sprites'
/// (#112). And the floor that the model stands on, if it stands on an upper storey's
/// ([`statics::Floor::under`]), zero for any other; but for a [`Sunk`] model, how far back along
/// the line of sight its place lies, in the third coordinate. And its light: the share of the
/// world's colour that its ambient light takes, `s`, in `x`, 0.8 for an object and 0.3 for a
/// creature, pulsing under the cursor (`hover`, #1460, #3108), and the world's colour at its place,
/// `g`, in the rest, white by day ([`PLAIN_LIGHT`]; `standard.wesl`, #3692). And the effects'
/// lights that shine, apart from the slots ([`Self::effect_lights`]).
#[derive(Resource)]
pub struct Anchors {
    buffer: Handle<Records>,
    anchors: Vec<Vec4>,
    floor_buffer: Handle<Records>,
    floors: Vec<Vec4>,
    light_buffer: Handle<Records>,
    lights: Vec<Vec4>,
    effect_buffer: Handle<Records>,
    effects: Vec<Vec4>,
    free: Vec<u32>,
    anchors_changed: bool,
    floors_changed: bool,
    lights_changed: bool,
    effects_changed: bool,
}

/// Minimum slot capacity for [`Anchors`] per-slot storage buffers, grown in powers of two so
/// spawning models does not reallocate GPU buffers and rebuild material bind groups on every slot
/// (#6113).
#[cfg(not(feature = "webgl"))]
const MIN_ANCHOR_SLOTS: usize = 256;

/// Builds a per-slot `ShaderBuffer` whose GPU byte size is rounded up to a power of two (at least
/// [`MIN_ANCHOR_SLOTS`] entries).
#[cfg(not(feature = "webgl"))]
fn slot_buffer(values: &[Vec4]) -> ShaderBuffer {
    let slots = values.len().next_power_of_two().max(MIN_ANCHOR_SLOTS);
    let bytes = u64::try_from(slots.saturating_mul(size_of::<[f32; 4]>())).unwrap_or(u64::MAX);
    let data: Vec<[f32; 4]> = values.iter().map(|v| v.to_array()).collect();
    let mut buffer = ShaderBuffer::new(data, RenderAssetUsages::default());
    buffer.resize_buffer(bytes);
    buffer
}

/// A model's light in its slot until it is given its own: the ambient share of an object's, 0.8
/// (`0x631B59`–`0x631C51`, mirrored in `0x62E410` at `0x62FDE9`), and the world's colour at its
/// place white, the day's (docs/re/drawing.md, "The models' light").
pub const PLAIN_LIGHT: Vec4 = Vec4::new(0.8, 1.0, 1.0, 1.0);

/// The effects' lights that shine at once at most, the device's lights but the sun's
/// (`fx_lights`), each two entries of [`Anchors::effect_lights`]' buffer.
pub const EFFECT_LIGHTS: usize = 7;

impl Anchors {
    /// The shader's buffer of the anchors, by slot.
    pub fn buffer(&self) -> &Handle<Records> {
        &self.buffer
    }

    /// The shader's buffer of the floors and of how far back the sunk models' places lie, by slot.
    pub fn floor_buffer(&self) -> &Handle<Records> {
        &self.floor_buffer
    }

    /// Allocates a slot for tests and stores its anchor and floor records.
    #[cfg(test)]
    pub(crate) fn set_test_slot(&mut self, anchor: Vec4, floor: Vec4) -> u32 {
        let slot = u32::try_from(self.anchors.len()).unwrap();
        self.anchors.push(anchor);
        self.floors.push(floor);
        self.lights.push(Vec4::ONE);
        slot
    }

    /// Updates an existing slot's anchor and floor records in tests.
    #[cfg(test)]
    pub(crate) fn update_test_slot(&mut self, slot: u32, anchor: Vec4, floor: Vec4) {
        let slot = usize::try_from(slot).unwrap();
        self.anchors[slot] = anchor;
        self.floors[slot] = floor;
    }

    /// The anchor and the floor of the model of `slot`, as its meshes' shader takes them.
    pub fn of(&self, slot: u32) -> Option<(Vec4, Vec4)> {
        let slot = usize::try_from(slot).ok()?;
        Some((*self.anchors.get(slot)?, *self.floors.get(slot)?))
    }

    /// Gives the model of `slot` the world's colour at its place `colour` (`daynight`, #3693).
    pub fn colour(&mut self, slot: u32, colour: Vec3) {
        if let Some(light) = usize::try_from(slot)
            .ok()
            .and_then(|slot| self.lights.get_mut(slot))
            && Vec3::new(light.y, light.z, light.w) != colour
        {
            *light = Vec4::new(light.x, colour.x, colour.y, colour.z);
            self.lights_changed = true;
        }
    }

    /// Gives the model of `slot` the ambient share `share` of the world's colour at its place.
    pub fn light(&mut self, slot: u32, share: f32) {
        if let Some(light) = usize::try_from(slot)
            .ok()
            .and_then(|slot| self.lights.get_mut(slot))
            && light.x != share
        {
            light.x = share;
            self.lights_changed = true;
        }
    }

    /// The effects' lights that shine, at most [`EFFECT_LIGHTS`]: each its place in the world and
    /// its colour, for the shader as its place with the reciprocal of the models' scale, by which
    /// its distances are in the models' units, then its colour; the rest of the buffer of the
    /// colour 0, which shines none.
    pub fn effect_lights(&mut self, lights: impl IntoIterator<Item = (Vec3, [f32; 3])>) {
        let mut effects = vec![Vec4::ZERO; 2 * EFFECT_LIGHTS];
        for (at, (place, [r, g, b])) in lights.into_iter().take(EFFECT_LIGHTS).enumerate() {
            effects[2 * at] = place.extend(iso::MODEL_SCALE.recip());
            effects[2 * at + 1] = Vec4::new(r, g, b, 0.0);
        }
        if effects != self.effects {
            self.effects = effects;
            self.effects_changed = true;
        }
    }

    /// Reads the ambient share stored for `slot`, for tests.
    #[cfg(test)]
    pub(crate) fn light_of(&self, slot: u32) -> f32 {
        self.lights[usize::try_from(slot).expect("slot fits in usize")].x
    }

    /// Allocates an anchor slot without running `ModelsPlugin`, for tests.
    #[cfg(test)]
    pub(crate) fn claim_slot(&mut self) -> u32 {
        let slot = u32::try_from(self.anchors.len()).expect("slot fits in u32");
        self.anchors.push(Vec4::ZERO);
        self.floors.push(Vec4::ZERO);
        self.lights.push(PLAIN_LIGHT);
        slot
    }

    /// The effects' lights as the shader takes them ([`Self::effect_lights`]).
    #[cfg(test)]
    pub(crate) fn effects(&self) -> &[Vec4] {
        &self.effects
    }

    /// Allocates an anchor slot for tests without running `ModelsPlugin`.
    #[cfg(test)]
    pub(crate) fn claim(&mut self) -> u32 {
        let slot = u32::try_from(self.anchors.len()).expect("slot fits in u32");
        self.anchors.push(Vec4::ZERO);
        self.floors.push(Vec4::ZERO);
        self.lights.push(PLAIN_LIGHT);
        slot
    }

    /// Reads the world light colour stored for `slot`, for tests.
    #[cfg(test)]
    pub(crate) fn colour_of(&self, slot: u32) -> Vec3 {
        let light = self.lights[usize::try_from(slot).expect("slot fits in usize")];
        Vec3::new(light.y, light.z, light.w)
    }

    /// Sends the tables that changed to the graphics card.
    #[cfg(not(feature = "webgl"))]
    fn send(&mut self, buffers: &mut Assets<Records>) {
        if self.anchors_changed {
            self.anchors_changed = false;
            if let Some(mut buffer) = buffers.get_mut(&self.buffer) {
                *buffer = slot_buffer(&self.anchors);
            }
        }
        if self.floors_changed {
            self.floors_changed = false;
            if let Some(mut buffer) = buffers.get_mut(&self.floor_buffer) {
                *buffer = slot_buffer(&self.floors);
            }
        }
        if self.lights_changed {
            self.lights_changed = false;
            if let Some(mut buffer) = buffers.get_mut(&self.light_buffer) {
                *buffer = slot_buffer(&self.lights);
            }
        }
        if self.effects_changed {
            self.effects_changed = false;
            let data: Vec<[f32; 4]> = self.effects.iter().map(|a| a.to_array()).collect();
            if let Some(mut buffer) = buffers.get_mut(&self.effect_buffer) {
                *buffer = ShaderBuffer::new(data, RenderAssetUsages::default());
            }
        }
    }

    /// Sends the tables to the graphics card where one changed, the four in one texture.
    #[cfg(feature = "webgl")]
    fn send(&mut self, buffers: &mut Assets<Records>) {
        if !(self.anchors_changed
            || self.floors_changed
            || self.lights_changed
            || self.effects_changed)
        {
            return;
        }
        self.anchors_changed = false;
        self.floors_changed = false;
        self.lights_changed = false;
        self.effects_changed = false;
        if let Some(mut buffer) = buffers.get_mut(&self.buffer) {
            *buffer = tables([&self.anchors, &self.floors, &self.lights, &self.effects]);
        }
    }
}

/// The texture of the models' tables, in the order that the shaders take them.
#[cfg(feature = "webgl")]
fn tables(tables: [&[Vec4]; 4]) -> Records {
    let tables = tables.map(|table| table.iter().map(Vec4::to_array).collect::<Vec<_>>());
    crate::slots::texture(tables.iter().map(Vec::as_slice))
}

impl FromWorld for Anchors {
    fn from_world(world: &mut World) -> Self {
        let mut buffers = world.resource_mut::<Assets<Records>>();
        let effects = vec![Vec4::ZERO; 2 * EFFECT_LIGHTS];
        let anchors = vec![Vec4::ZERO];
        let floors = vec![Vec4::ZERO];
        let lights = vec![PLAIN_LIGHT];
        #[cfg(feature = "webgl")]
        let (buffer, floor_buffer, light_buffer, effect_buffer) = {
            let all = buffers.add(tables([&anchors, &floors, &lights, &effects]));
            (all.clone(), all.clone(), all.clone(), all)
        };
        #[cfg(not(feature = "webgl"))]
        let (buffer, floor_buffer, light_buffer, effect_buffer) = (
            buffers.add(slot_buffer(&anchors)),
            buffers.add(slot_buffer(&floors)),
            buffers.add(slot_buffer(&lights)),
            buffers.add(ShaderBuffer::new(
                effects.iter().map(|e| e.to_array()).collect::<Vec<_>>(),
                RenderAssetUsages::default(),
            )),
        );
        Self {
            buffer,
            anchors,
            floor_buffer,
            floors,
            light_buffer,
            lights,
            effect_buffer,
            effects,
            free: Vec::new(),
            anchors_changed: false,
            floors_changed: false,
            lights_changed: false,
            effects_changed: false,
        }
    }
}

/// The root of a model drawn at the place of the cell it stands in, and its slot of the
/// [`Anchors`].
#[derive(Component, Default)]
pub struct Ordered(Option<u32>);

impl Ordered {
    /// The model's slot of the [`Anchors`], which the tags of the meshes at its place name.
    pub fn slot(&self) -> Option<u32> {
        self.0
    }

    /// Constructs an [`Ordered`] bound to `slot`, for tests.
    #[cfg(test)]
    pub(crate) fn with_slot(slot: u32) -> Self {
        Self(Some(slot))
    }
}

/// The root of a model that the original draws under a liquid's surface while it lies in a
/// liquid cell: the row walk sends a world object of such a cell whose type passes `0x434070`, of
/// the category `0x20` (the waters' crab and fish) or an item of a `Weapon.pak` record, to the
/// liquid cells' objects rather than to the lists, unless it is a chest's or flies (`0x62AE90` at
/// `0x62CB04`), and `0x62E410` draws those before the surfaces (docs/re/drawing.md, "The liquid
/// cells"). The creatures of the category `0x20` (`npcs`), the scripts' objects of such a type
/// (`npcs`, #3065), the drops at rest (`drops`) and a hurled weapon once it lies (`hurled`)
/// take it.
#[derive(Component)]
pub struct Sinks;

/// The root of a model whose draw turns the device's specular highlights on (`SPECULARENABLE`;
/// the gold arrow and the iceberg, `0x405C90`, #3169): the materials of its own texture draw
/// them (`standard.wesl`'s `SPECULAR`): the default material's specular 1 of the power 30
/// (docs/re/effects.md, "The systems' Direct3D lights"), the fixed function's Blinn-Phong term in
/// the light's colour added after the texture, as `SPECULARENABLE` adds it, where Bevy's own
/// highlight is a far fainter spot.
#[derive(Component)]
pub struct Specular;

/// The root of a [`Sinks`] model that stands in a liquid cell: its place in the order lies as far
/// back as the liquid cells' miniatures ([`statics::UNDER_LIQUIDS_BACK`]), under the surfaces,
/// and its translucent texels and its shadow are drawn in their layer ([`Layer::UnderLiquids`]).
#[derive(Component)]
pub struct Sunk;

/// The model material of `base` that draws its texels of `pass`: a mesh of it, tagged with a
/// model's slot of the `anchors`, is drawn at that model's place in the order.
pub fn in_order(base: StandardMaterial, anchors: &Anchors, pass: Pass) -> ModelMaterial {
    let (alpha_mode, depth_bias) = match pass {
        Pass::Tested => (AlphaMode::Mask(CUTOFF), base.depth_bias),
        Pass::Body => (AlphaMode::Mask(OPAQUE), base.depth_bias),
        Pass::Fringe(layer) | Pass::Blended(layer) => (AlphaMode::Blend, layer.bias()),
        Pass::Added(layer) => (AlphaMode::Add, layer.bias()),
        Pass::Effect => (AlphaMode::Opaque, base.depth_bias),
        Pass::Hologram => (AlphaMode::Premultiplied, Layer::Objects.bias()),
        Pass::Water => (AlphaMode::Blend, Layer::Objects.bias()),
        Pass::Vision => (AlphaMode::Add, Layer::Objects.bias()),
    };
    let lit = !base.unlit;
    ModelMaterial {
        base: StandardMaterial {
            alpha_mode,
            depth_bias,
            ..base
        },
        extension: InOrder {
            anchors: anchors.buffer.clone(),
            floors: anchors.floor_buffer.clone(),
            lights: anchors.light_buffer.clone(),
            effect_lights: anchors.effect_buffer.clone(),
            effect: None,
            glow: None,
            offsets: Vec4::ZERO,
            glows: Vec4::ZERO,
            pass,
            specular: false,
            lit,
            veil: Some(crate::veil::VEIL),
        },
    }
}

/// Lights `material`'s base or leaves it unlit, its pixels leaving the night's pass or not with it
/// ([`InOrder::lit`]).
pub fn set_lit(material: &mut ModelMaterial, lit: bool) {
    material.base.unlit = !lit;
    material.extension.lit = lit;
}

/// The model material of `base` that draws its texels in the water form's look ([`Pass::Water`]):
/// white, lit, of the texture `texture` taken by the model's own normals.
pub fn water(base: StandardMaterial, anchors: &Anchors, texture: Handle<Image>) -> ModelMaterial {
    let mut material = in_order(
        StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: None,
            unlit: false,
            ..base
        },
        anchors,
        Pass::Water,
    );
    material.extension.effect = Some(texture);
    material
}

/// The material of a vision's model made of its own material `base` (`skins`, [`Pass::Vision`],
/// #2519): its texture in the grey `grey`, unlit, the vision's `texture` over it.
pub fn vision(
    base: StandardMaterial,
    anchors: &Anchors,
    texture: Handle<Image>,
    grey: Color,
) -> ModelMaterial {
    let mut material = in_order(
        StandardMaterial {
            base_color: grey,
            unlit: true,
            ..base
        },
        anchors,
        Pass::Vision,
    );
    material.extension.effect = Some(texture);
    material
}

/// The effect of the kinds 1 to 4 and 8 that a model's meshes lie over (`model_effects`, #1834,
/// #1848, #1850): its kind, the effect's texture and the glow's, the kind 1's alone, which
/// [`convert`] puts under each mesh's texels ([`Pass::Effect`], the kind 8's [`Pass::Hologram`]).
#[derive(Component, Clone, Debug)]
pub struct Effect {
    pub kind: u8,
    pub effect: Handle<Image>,
    pub glow: Option<Handle<Image>>,
}

/// The effect texture of the kind 5 that a model's meshes are drawn again with, added to the frame
/// (`model_effects`, #1850): [`convert`] gives each mesh a copy of it, the same mesh skinned to the
/// same joints, of the effect texture unlit and added ([`Pass::Added`]), whose colour pulses.
#[derive(Component, Clone, Debug)]
pub struct Pulse(pub Handle<Image>);

/// The material of the kind 9's effect that a model's first primitive is drawn with instead of
/// its own (`model_effects`, #1309): the glTF material's copy of the effect texture, added to the
/// frame, which [`convert`] makes a model material of beside the primitive's own ([`Dressed`]).
#[derive(Component, Clone, Debug)]
pub struct Bands(pub Handle<StandardMaterial>);

/// A mesh of the kind 9's bands ([`Bands`]) or kind 8's hologram ([`Pass::Hologram`]) while their
/// effect shows, drawn after the night's pass on [`iso::UNTINTED`], and its own render layers,
/// which it takes again when the effect hides at detail 0 (`0x406576`, `0x406EDA`, `0x406510`;
/// docs/re/drawing.md, "The band by night", "The models' effects", #3720).
#[derive(Component, Clone, Debug)]
struct AfterNight(Option<RenderLayers>);

impl AfterNight {
    /// The render layers of its mesh with its bands shown or not.
    fn layers(&self, shown: bool) -> Option<RenderLayers> {
        if shown {
            Some(RenderLayers::layer(iso::UNTINTED))
        } else {
            self.0.clone()
        }
    }
}

/// A mesh of a model of an effect ([`Effect`], [`Bands`]) and its two model materials: plain, as
/// `cGranny::render` draws a flagged type at the options' detail 0, and over its effect, as
/// `renderComplex` draws it above (`0x44A8C0`), between which [`follow_detail`] chooses as the
/// detail changes (#2943).
#[derive(Component, Clone, Debug)]
pub struct Dressed {
    plain: Handle<ModelMaterial>,
    effect: Handle<ModelMaterial>,
}

impl Dressed {
    /// The material that draws the mesh with its effect shown or not.
    fn material(&self, shown: bool) -> &Handle<ModelMaterial> {
        if shown { &self.effect } else { &self.plain }
    }
}

/// A copy of a mesh of a model of an effect that the options' detail shows or hides (#2943): a
/// pulse's ([`Pulse`]), shown with the effect (`true`), or the [`Fringe`] of a [`Dressed`] mesh,
/// shown without it (`false`).
#[derive(Component, Clone, Copy, Debug)]
pub struct WithEffect(bool);

impl WithEffect {
    /// A dummy [`WithEffect`] marker for unit tests.
    #[cfg(test)]
    pub(crate) fn for_test() -> Self {
        Self(false)
    }

    /// Its visibility while the models' effects are shown or not.
    fn visibility(self, shown: bool) -> Visibility {
        if self.0 == shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    }
}

/// The model materials of [`Pass::Effect`] and [`Pass::Hologram`] and of the pulses ([`Pulse`])
/// and their kinds, whose offsets and colours `model_effects` moves while they remain live
/// (#6114).
#[derive(Resource, Default)]
pub struct EffectMaterials(pub Vec<(AssetId<ModelMaterial>, u8)>);

/// Whether some texels of `base` are translucent, of alpha under 1 and so drawn in two passes:
/// those of its colour, or of its texture's image (`None` while the image loads; an image that
/// failed to load has none).
/// Whether `image` has any semi-transparent texel (`65..=254`) that needs blending in addition to
/// `cGranny::render`'s (`0x405C90`) alpha test (`CUTOFF`): RGBA8 images inspect their alpha bytes,
/// BC7 has none, and any other format or missing data is treated as blended.
pub(crate) fn has_semi_transparent_texels(image: &Image) -> bool {
    match (image.texture_descriptor.format, &image.data) {
        (TextureFormat::Rgba8UnormSrgb | TextureFormat::Rgba8Unorm, Some(data)) => data
            .as_chunks::<4>()
            .0
            .iter()
            .any(|&[.., alpha]| (65..u8::MAX).contains(&alpha)),
        (TextureFormat::Bc7RgbaUnormSrgb | TextureFormat::Bc7RgbaUnorm, _) => false,
        _ => true,
    }
}

/// Whether a glTF material `base` has any semi-transparent texels (`65..=254`), returning `None`
/// while its base texture is still loading (`choice::settle`).
pub(crate) fn semi_transparent(
    base: &StandardMaterial,
    images: &Assets<Image>,
    server: Option<&AssetServer>,
) -> Option<bool> {
    if base.base_color.alpha() < 1.0 {
        return Some(true);
    }
    let Some(texture) = &base.base_color_texture else {
        return Some(false);
    };
    match images.get(texture) {
        Some(image) => Some(has_semi_transparent_texels(image)),
        None if server.is_some_and(|server| server.load_state(texture).is_loading()) => None,
        None => Some(false),
    }
}

/// Whether `base` has translucent texels (`alpha < 255`) in its colour or image.
fn translucent(
    base: &StandardMaterial,
    images: &Assets<Image>,
    server: &AssetServer,
) -> Option<bool> {
    if base.base_color.alpha() < 1.0 {
        return Some(true);
    }
    let Some(texture) = &base.base_color_texture else {
        return Some(false);
    };
    match images.get(texture) {
        Some(image) => Some(translucent_texels(image)),
        None if server.load_state(texture).is_loading() => None,
        None => Some(false),
    }
}

/// Whether some texels of `image` are of alpha under 255: of 8-bit RGBA, as the converter writes
/// every texture with such a texel (`opensacred_data::texture`), by their alpha; of BC7, which it
/// writes only of opaque images, none; of another format or without its data, taken to be.
fn translucent_texels(image: &Image) -> bool {
    match (image.texture_descriptor.format, &image.data) {
        (TextureFormat::Rgba8UnormSrgb | TextureFormat::Rgba8Unorm, Some(data)) => data
            .as_chunks::<4>()
            .0
            .iter()
            .any(|&[.., alpha]| alpha < u8::MAX),
        (TextureFormat::Bc7RgbaUnormSrgb | TextureFormat::Bc7RgbaUnorm, _) => false,
        _ => true,
    }
}

/// The root of a model drawn at its holder's place: an NPC's weapon.
#[derive(Component)]
pub struct OrderedWith(pub Entity);

/// The glTF that a model's scene comes from, held while the model stands (#1626): a glTF that no
/// handle holds is unloaded while its scene stays with the models that show it, and a load of it
/// again puts a new scene in the old one's place, which Bevy's spawner then makes anew in every
/// model of it, for a frame as the glTF has it (its own materials, a worn item's skinned meshes on
/// the item's own skeleton, at the wearer's feet). Its path names the model's file, by which the
/// model finds its effect (`npcs::retexture`, #1875).
#[derive(Component)]
pub struct Source(pub Handle<Gltf>);

/// The scene of the glTF `model` for a model's root, with the glTF it comes from ([`Source`]).
pub fn scene(assets: &AssetServer, model: &str) -> (WorldAssetRoot, Source) {
    (
        WorldAssetRoot(assets.load_tracked(GltfAssetLabel::Scene(0).from_asset(model.to_owned()))),
        Source(assets.load_tracked(model.to_owned())),
    )
}

/// A model whose scene is ready and whose meshes have their glTF materials still.
#[derive(Component)]
pub struct Unplaced;

/// A model whose scene has spawned, [`Unplaced`] or not (`drawn`, #3909).
#[derive(Component)]
pub struct Spawned;

/// A mesh of a model whose scene has just spawned, hidden until [`convert`] gives it its model
/// material (#1628). Drawn before, it showed for a frame the glTF's material, lit by the scene's
/// lights and out of the order, and a worn item's mesh on the item's own skeleton, which
/// `npcs::bind_worn` binds to its wearer's bones in the frame [`convert`] runs in.
#[derive(Component)]
pub struct Veiled;

/// A model's root whose skeleton has no pose yet: an NPC's, until Bevy animates the graph that
/// `npcs::animate` gave its player, a frame after it is given (`npcs::posed`). [`convert`] leaves
/// its models veiled, those it holds and wears too, which would show their rest pose for a frame.
#[derive(Component)]
pub struct Unposed;

/// The look of a model's root taken away where another is made in its place ([`keep_look`]),
/// which lingers until the model of the one made shows ([`convert`]), or goes with it.
#[derive(Component)]
#[relationship(relationship_target = Lingering)]
pub struct Lingers(pub Entity);

/// The looks that linger where this model's root was made ([`Lingers`]).
#[derive(Component)]
#[relationship_target(relationship = Lingers, linked_spawn)]
pub struct Lingering(Vec<Entity>);

/// What of a model's root its look is made of, which [`keep_look`] keeps: where it stands and
/// whether it shows, its scene and what it holds and wears, its slot, its layer and its shadow,
/// and how liquids and highlights take it.
type Look = (
    (Transform, Visibility, Children),
    (WorldAssetRoot, WorldInstance, Source, Ordered, Spawned),
    (
        Layered,
        Sinks,
        Sunk,
        Specular,
        crate::shadows::Casts,
        crate::sectors::InSector,
    ),
);

/// Strips `old` to its model's look ([`Look`]), that a creature made in its place takes its place
/// with no frame of nothing between them: what it was, its creature and its mind, goes at once,
/// its look with the one made there ([`linger`]).
pub(crate) fn keep_look(world: &mut World, old: Entity) {
    if let Ok(mut old) = world.get_entity_mut(old) {
        old.retain::<Look>();
    }
}

/// Has the look of `old` ([`keep_look`]) linger until the model of `new`, made in its place,
/// shows ([`Lingers`]); takes it away at once where none is made.
pub(crate) fn linger(world: &mut World, old: Entity, new: Option<Entity>) {
    keep_look(world, old);
    let Ok(mut old) = world.get_entity_mut(old) else {
        return;
    };
    match new {
        Some(new) => {
            old.insert(Lingers(new));
        }
        None => old.despawn(),
    }
}

/// The copy of a model's mesh that draws the translucent texels of its material
/// ([`Pass::Fringe`]), a child of the mesh: its material in the objects' layer, and in the layer
/// under the liquids, which it takes while its model is [`Sunk`].
#[derive(Component, Clone)]
pub struct Fringe {
    dry: Handle<ModelMaterial>,
    wet: Handle<ModelMaterial>,
}

impl Fringe {
    /// A dummy [`Fringe`] marker for unit tests.
    #[cfg(test)]
    pub(crate) fn for_test() -> Self {
        Self {
            dry: Handle::default(),
            wet: Handle::default(),
        }
    }

    /// The material of a fringe whose model is sunk or not.
    fn material(&self, sunk: bool) -> &Handle<ModelMaterial> {
        if sunk { &self.wet } else { &self.dry }
    }
}

/// The model materials made of a glTF material: of its meshes, and of their [`Fringe`] copies if
/// it has translucent texels.
#[derive(Clone)]
struct Made {
    mesh: Handle<ModelMaterial>,
    fringe: Option<Fringe>,
}

/// Non-owning asset ids of [`Made`], upgraded through `Assets::get_strong_handle` while live so
/// unloaded models release their materials (#6114).
#[derive(Clone, Copy)]
struct MadeIds {
    mesh: AssetId<ModelMaterial>,
    fringe: Option<(AssetId<ModelMaterial>, AssetId<ModelMaterial>)>,
}

impl MadeIds {
    fn of(made: &Made) -> Self {
        Self {
            mesh: made.mesh.id(),
            fringe: made
                .fringe
                .as_ref()
                .map(|fringe| (fringe.dry.id(), fringe.wet.id())),
        }
    }

    fn upgrade(self, materials: &mut Assets<ModelMaterial>) -> Option<Made> {
        let mesh = materials.get_strong_handle(self.mesh)?;
        let fringe = match self.fringe {
            Some((dry, wet)) => Some(Fringe {
                dry: materials.get_strong_handle(dry)?,
                wet: materials.get_strong_handle(wet)?,
            }),
            None => None,
        };
        Some(Made { mesh, fringe })
    }

    fn live(self, materials: &Assets<ModelMaterial>) -> bool {
        materials.contains(self.mesh)
            && self
                .fringe
                .is_none_or(|(dry, wet)| materials.contains(dry) && materials.contains(wet))
    }
}

/// The model materials made of the glTF ones, by the glTF material: as they are, over their
/// effects ([`Effect`]), and the pulses' copies by the material and the effect texture ([`Pulse`]).
/// Stores non-owning [`AssetId`]s so despawned models release their `ModelMaterial`s (#6114).
#[derive(Resource, Default)]
pub struct Converted(
    HashMap<AssetId<StandardMaterial>, MadeIds>,
    HashMap<AssetId<StandardMaterial>, AssetId<ModelMaterial>>,
    HashMap<(AssetId<StandardMaterial>, AssetId<Image>), AssetId<ModelMaterial>>,
);

impl Converted {
    /// The model material that draws the meshes of the glTF material `material`, once made.
    pub fn mesh_of(&self, material: AssetId<StandardMaterial>) -> Option<AssetId<ModelMaterial>> {
        self.0.get(&material).map(|made| made.mesh)
    }
}

/// Prunes entries from [`Converted`] whose `ModelMaterial` assets were dropped (#6114).
fn prune_converted(
    mut events: MessageReader<AssetEvent<ModelMaterial>>,
    materials: Res<Assets<ModelMaterial>>,
    mut converted: ResMut<Converted>,
) {
    let removed = events.read().any(|event| {
        matches!(
            event,
            AssetEvent::Removed { .. } | AssetEvent::Unused { .. }
        )
    });
    if !removed {
        return;
    }
    converted.0.retain(|_, ids| ids.live(&materials));
    converted.1.retain(|_, id| materials.contains(*id));
    converted.2.retain(|_, id| materials.contains(*id));
}

/// The models' material, its shader and the buffer of the anchors, and the models' places.
pub struct ModelsPlugin;

impl Plugin for ModelsPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "models.wesl");
        embedded_asset!(app, "prepass.wesl");
        crate::shaders::embed_standard(app);
        app.add_plugins(MaterialPlugin::<ModelMaterial>::default())
            .init_resource::<Anchors>()
            .init_resource::<Converted>()
            .init_resource::<EffectMaterials>()
            .add_observer(hold)
            .add_observer(release)
            .add_observer(ready)
            .add_systems(
                Update,
                (prune_converted, convert, follow_detail, place, soak)
                    .chain()
                    .in_set(Step::Models)
                    .in_set(crate::fixed_step::Builds),
            );
    }
}

/// The anchor of a model whose root stands at `position`: the centre of its cell, at the cell's
/// height and as high again over it as the root stands over its own ground (on a building's
/// floor), from which the model's own depth is measured, after the cell's statics.
pub(crate) fn anchor(heights: &Heights, position: Vec3) -> Vec4 {
    let centre = iso::ground(
        (position.x / iso::CELL).floor() + 0.5,
        (position.z / iso::CELL).floor() + 0.5,
    );
    let lift = heights
        .at(position.x, position.z)
        .map_or(0.0, |ground| position.y - ground);
    let height = heights
        .at(centre.x, centre.z)
        .map_or(position.y, |ground| ground + lift);
    Vec4::new(centre.x, height, centre.z, PLACE)
}

/// The place in the order of a model whose root stands at `position`: the centre of its cell at
/// height 0, after the cell's statics, as `models.wesl` takes its anchor.
pub fn place_of(position: Vec3) -> Vec4 {
    let centre = iso::ground(
        (position.x / iso::CELL).floor() + 0.5,
        (position.z / iso::CELL).floor() + 0.5,
    );
    Vec4::new(centre.x, 0.0, centre.z, PLACE)
}

/// Gives a new model root a slot of the anchors.
fn hold(added: On<Add<Ordered>>, mut anchors: ResMut<Anchors>, mut roots: Query<&mut Ordered>) {
    let Ok(mut ordered) = roots.get_mut(added.entity) else {
        return;
    };
    let slot = anchors.free.pop().or_else(|| {
        let slot = u32::try_from(anchors.anchors.len()).ok()?;
        anchors.anchors.push(Vec4::ZERO);
        anchors.floors.push(Vec4::ZERO);
        anchors.lights.push(PLAIN_LIGHT);
        anchors.anchors_changed = true;
        anchors.floors_changed = true;
        Some(slot)
    });
    // A slot taken again lights its new model plainly, as an object by day, until it is given
    // its own light (`hover`).
    if let Some(light) = slot
        .and_then(|slot| usize::try_from(slot).ok())
        .and_then(|slot| anchors.lights.get_mut(slot))
    {
        *light = PLAIN_LIGHT;
        anchors.lights_changed = true;
    }
    ordered.0 = slot;
}

/// Frees the slot of a model root that goes.
fn release(removed: On<Remove<Ordered>>, mut anchors: ResMut<Anchors>, roots: Query<&Ordered>) {
    if let Ok(Ordered(Some(slot))) = roots.get(removed.entity) {
        anchors.free.push(*slot);
    }
}

/// A model's root, of its own place or its holder's.
type Model = Or<(With<Ordered>, With<OrderedWith>)>;

/// Marks a model whose scene has spawned, to give its meshes their places, and veils its meshes
/// until then ([`Veiled`]). A model of no slot, which [`convert`] leaves as it is (the items of the
/// choice's figures, whose holders are not in the order), is shown at once.
fn ready(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    models: Query<Option<&OrderedWith>, Model>,
    roots: Query<&Ordered>,
    children: Query<&Children>,
    raw: Query<(), With<MeshMaterial3d<StandardMaterial>>>,
) {
    let Ok(with) = models.get(ready.entity) else {
        return;
    };
    commands
        .entity(ready.entity)
        .try_insert((Unplaced, Spawned));
    let root = with.map_or(ready.entity, |with| with.0);
    if !roots.get(root).is_ok_and(|ordered| ordered.0.is_some()) {
        return;
    }
    for entity in children.iter_descendants(ready.entity) {
        if raw.contains(entity) {
            commands
                .entity(entity)
                .try_insert((Veiled, Visibility::Hidden));
        }
    }
}

/// Shows the meshes of `model` that [`ready`] veiled, where they have not gone.
fn unveil(
    commands: &mut Commands,
    children: &Query<&Children>,
    veiled: &Query<(), With<Veiled>>,
    model: Entity,
) {
    for entity in children.iter_descendants(model) {
        if veiled.contains(entity) {
            commands
                .entity(entity)
                .try_remove::<Veiled>()
                .try_insert(Visibility::Inherited);
        }
    }
}

/// What [`convert`] reads of what hides a model: its veiled meshes ([`Veiled`]), the roots with no
/// pose yet ([`Unposed`]) and the looks that linger in their place ([`Lingering`]).
type Veils<'w, 's> = (
    Query<'w, 's, (), With<Veiled>>,
    Query<'w, 's, (), With<Unposed>>,
    Query<'w, 's, &'static Lingering>,
);

/// Takes away the looks that lingered in the place of `model` ([`Lingers`]), which shows now.
fn go_lingering(commands: &mut Commands, lingering: &Query<&Lingering>, model: Entity) {
    for &old in lingering.get(model).into_iter().flat_map(|looks| &looks.0) {
        commands.entity(old).try_despawn();
    }
}

/// A mesh of a model as [`convert`] reads it: its glTF material, and what its [`Fringe`] copy
/// takes of it.
type ModelMesh = (
    &'static MeshMaterial3d<StandardMaterial>,
    &'static Mesh3d,
    Option<&'static SkinnedMesh>,
    Has<DynamicSkinnedMeshBounds>,
    Has<NoFrustumCulling>,
    Option<&'static Effect>,
    Option<&'static Pulse>,
    Option<&'static Bands>,
    Option<&'static RenderLayers>,
);

/// The model materials of the glTF material `material` (`base`) drawn as it is, made once
/// ([`Converted`]): added to the frame where it is, an effect's (`model_effects`); in two passes,
/// its [`Fringe`]'s among them, where it has translucent texels; else in one. None while its
/// image loads, whose alpha tells which.
fn made(
    (material, base): (AssetId<StandardMaterial>, &StandardMaterial),
    (images, server, anchors): (&Assets<Image>, &AssetServer, &Anchors),
    (converted, materials): (&mut Converted, &mut Assets<ModelMaterial>),
) -> Option<Made> {
    if let Some(&ids) = converted.0.get(&material)
        && let Some(both) = ids.upgrade(materials)
    {
        return Some(both);
    }
    let added = base.alpha_mode == AlphaMode::Add;
    let translucent = translucent(base, images, server)?;
    let both = if added {
        Made {
            mesh: materials.add(in_order(base.clone(), anchors, Pass::Added(Layer::Objects))),
            fringe: None,
        }
    } else if translucent {
        let mut in_layer =
            |layer| materials.add(in_order(base.clone(), anchors, Pass::Fringe(layer)));
        let fringe = Fringe {
            dry: in_layer(Layer::Objects),
            wet: in_layer(Layer::UnderLiquids),
        };
        Made {
            mesh: materials.add(in_order(base.clone(), anchors, Pass::Body)),
            fringe: Some(fringe),
        }
    } else {
        Made {
            mesh: materials.add(in_order(base.clone(), anchors, Pass::Tested)),
            fringe: None,
        }
    };
    converted.0.insert(material, MadeIds::of(&both));
    Some(both)
}

/// Spawns a copy of the mesh `entity` of a model as a child of it, the same mesh skinned to the
/// same joints and bounded as it, of the material `material`, tagged with its model's slot
/// `slot`, with `extra`; none where the mesh has gone by the time the commands apply, a model
/// despawned in the frame it is converted ([`convert`]).
fn copy_of(
    commands: &mut Commands,
    entity: Entity,
    (mesh, skinned, dynamic, unculled): (&Mesh3d, Option<&SkinnedMesh>, bool, bool),
    (material, slot): (Handle<ModelMaterial>, u32),
    extra: impl Bundle,
) {
    let mesh = mesh.0.clone();
    let skinned = skinned.cloned();
    commands
        .entity(entity)
        .queue_silenced(move |parent: EntityWorldMut| {
            let parent_id = parent.id();
            let mut copy = parent.into_world_mut().spawn((
                Mesh3d(mesh),
                MeshMaterial3d(material),
                MeshTag::new(slot),
                ChildOf(parent_id),
                extra,
            ));
            if let Some(skinned) = skinned {
                copy.insert(skinned);
            }
            if dynamic {
                copy.insert(DynamicSkinnedMeshBounds);
            }
            if unculled {
                copy.insert(NoFrustumCulling);
            }
        });
}

/// Gives the meshes of each model that has just spawned the model materials of their glTF
/// materials (after `npcs::retexture` has given them their item's texture) and their root's
/// slot of the anchors for a tag; and each mesh whose material has translucent texels a
/// [`Fringe`] copy, the same mesh skinned to the same joints, tagged with the same slot, in its
/// root's layer; then shows its veiled meshes ([`Veiled`]) and takes away the looks that lingered
/// in its place ([`Lingers`]). A model waits, veiled, for the images of its materials, whose
/// alpha says which have them, and while its root has no pose ([`Unposed`]). A material added to the frame, an effect's
/// (`model_effects`), is drawn so in the objects' layer ([`Pass::Added`]). A mesh of an effect
/// takes its plain material and its effect's ([`Dressed`]), and its pulse's copy ([`WithEffect`]),
/// the options' detail choosing which it is drawn with (#2943). Its commands pass over a model
/// that goes in the same frame, one that a system unordered with it despawned before them (an
/// arrow that sticks nowhere, `arrows::stick`).
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its queries and resources as arguments"
)]
pub fn convert(
    mut commands: Commands,
    models: Query<(Entity, Option<&OrderedWith>), With<Unplaced>>,
    roots: Query<(&Ordered, Has<Sunk>, Has<Specular>)>,
    children: Query<&Children>,
    meshes: Query<ModelMesh>,
    (veiled, unposed, lingering): Veils,
    (standard, images, server): (
        Res<Assets<StandardMaterial>>,
        Res<Assets<Image>>,
        Res<AssetServer>,
    ),
    mut materials: ResMut<Assets<ModelMaterial>>,
    (mut converted, mut effects): (ResMut<Converted>, ResMut<EffectMaterials>),
    (anchors, settings): (Res<Anchors>, Option<Res<crate::settings::Settings>>),
) {
    let shown = crate::model_effects::shown(settings.as_deref());
    'models: for (model, with) in &models {
        let root = with.map_or(model, |with| with.0);
        if unposed.contains(root) {
            continue;
        }
        let Ok((Ordered(Some(slot)), sunk, glossy)) = roots.get(root) else {
            commands.entity(model).try_remove::<Unplaced>();
            unveil(&mut commands, &children, &veiled, model);
            go_lingering(&mut commands, &lingering, model);
            continue;
        };
        let mut made_of = Vec::new();
        let mut banded = Vec::new();
        let mut pulses = Vec::new();
        for entity in children.iter_descendants(model) {
            let Ok((material, .., effect, pulse, bands, _)) = meshes.get(entity) else {
                continue;
            };
            let Some(base) = standard.get(&material.0) else {
                continue;
            };
            let Some(plain) = made(
                (material.0.id(), base),
                (&images, &server, &anchors),
                (&mut converted, &mut materials),
            ) else {
                continue 'models;
            };
            // Its specular highlights where its draw turns them on: the materials of its own
            // texture, which no other model shares (`npcs::Retexture`).
            if glossy {
                let fringes = plain.fringe.iter().flat_map(|f| [&f.dry, &f.wet]);
                for handle in std::iter::once(&plain.mesh).chain(fringes) {
                    if let Some(mut made) = materials.get_mut(handle)
                        && !made.extension.specular
                    {
                        made.extension.specular = true;
                    }
                }
            }
            // Its pulse's copy, the effect texture unlit and added over it (#1850).
            if let Some(Pulse(texture)) = pulse {
                let key = (material.0.id(), texture.id());
                let added = converted
                    .2
                    .get(&key)
                    .copied()
                    .and_then(|id| materials.get_strong_handle(id))
                    .unwrap_or_else(|| {
                        let mut added = base.clone();
                        added.base_color = Color::WHITE;
                        added.base_color_texture = Some(texture.clone());
                        added.unlit = true;
                        added.alpha_mode = AlphaMode::Add;
                        let added =
                            materials.add(in_order(added, &anchors, Pass::Added(Layer::Objects)));
                        converted.2.insert(key, added.id());
                        effects.0.push((added.id(), crate::model_effects::PULSE));
                        added
                    });
                pulses.push((entity, added));
            }
            // Over its effect: one pass of every texel, opaque (#1834) or the hologram's (#1850);
            // the kind 9's bands in place of the first primitive, added (#1309).
            let over = if let Some(effect) = effect {
                let is_hologram = effect.kind == crate::model_effects::HOLOGRAM;
                if is_hologram {
                    banded.push(entity);
                }
                let key = material.0.id();
                let over = converted
                    .1
                    .get(&key)
                    .copied()
                    .and_then(|id| materials.get_strong_handle(id))
                    .unwrap_or_else(|| {
                        let pass = if is_hologram {
                            Pass::Hologram
                        } else {
                            Pass::Effect
                        };
                        let mut over = in_order(base.clone(), &anchors, pass);
                        over.extension.effect = Some(effect.effect.clone());
                        // A kind of no glow adds the effect's texture at no share.
                        over.extension.glow =
                            Some(effect.glow.clone().unwrap_or_else(|| effect.effect.clone()));
                        over.extension.glows =
                            Vec4::X * if effect.glow.is_some() { 1.0 } else { 0.0 };
                        let over = materials.add(over);
                        converted.1.insert(key, over.id());
                        effects.0.push((over.id(), effect.kind));
                        over
                    });
                Some(over)
            } else if let Some(Bands(bands)) = bands
                && let Some(base) = standard.get(bands)
            {
                let Some(added) = made(
                    (bands.id(), base),
                    (&images, &server, &anchors),
                    (&mut converted, &mut materials),
                ) else {
                    continue 'models;
                };
                banded.push(entity);
                Some(added.mesh)
            } else {
                None
            };
            made_of.push((entity, plain, over));
        }
        commands.entity(model).try_remove::<Unplaced>();
        unveil(&mut commands, &children, &veiled, model);
        go_lingering(&mut commands, &lingering, model);
        // The pulse's copies draw after the night's pass, which leaves them as they are: the
        // original adds its two passes unlit in their own colours, which no night's light
        // darkens (`0x40D310`; #2172).
        for (entity, added) in pulses {
            let Ok((_, mesh, skinned, dynamic, unculled, ..)) = meshes.get(entity) else {
                continue;
            };
            let with = WithEffect(true);
            copy_of(
                &mut commands,
                entity,
                (mesh, skinned, dynamic, unculled),
                (added, *slot),
                (
                    RenderLayers::layer(iso::UNTINTED),
                    with,
                    with.visibility(shown),
                    crate::shadows::NoShadow,
                ),
            );
        }
        // The bands draw after the night's pass while they show (#3720).
        for entity in banded {
            let after = AfterNight(meshes.get(entity).ok().and_then(|mesh| mesh.8.cloned()));
            let mut mesh = commands.entity(entity);
            match after.layers(shown) {
                Some(layers) => mesh.try_insert(layers),
                None => mesh.try_remove::<RenderLayers>(),
            };
            mesh.try_insert(after);
        }
        for (entity, Made { mesh: own, fringe }, over) in made_of {
            let dressed = over.is_some();
            let mut mesh = commands.entity(entity);
            mesh.try_remove::<MeshMaterial3d<StandardMaterial>>()
                .try_insert(MeshTag::new(*slot));
            match over {
                Some(effect) => {
                    let dressed = Dressed { plain: own, effect };
                    mesh.try_insert((MeshMaterial3d(dressed.material(shown).clone()), dressed));
                }
                None => {
                    mesh.try_insert(MeshMaterial3d(own));
                }
            }
            let (Some(fringe), Ok((_, mesh, skinned, dynamic, unculled, ..))) =
                (fringe, meshes.get(entity))
            else {
                continue;
            };
            let material = (fringe.material(sunk).clone(), *slot);
            let mesh = (mesh, skinned, dynamic, unculled);
            if dressed {
                // A dressed mesh's fringe, drawn with its plain material alone.
                let with = WithEffect(false);
                copy_of(
                    &mut commands,
                    entity,
                    mesh,
                    material,
                    (fringe, with, with.visibility(shown)),
                );
            } else {
                copy_of(&mut commands, entity, mesh, material, fringe);
            }
        }
    }
}

/// Draws each model of an effect over it or plainly as the options' detail has it, at every
/// frame as the original's draw reads it (`0x44A8C0`, #2943): a [`Dressed`] mesh in its material
/// of the detail, unless a skin's lies on it (`skins`), which gives the mesh back the one it took
/// and which this then changes; and the copies of [`WithEffect`] shown or hidden.
fn follow_detail(
    mut commands: Commands,
    settings: Option<Res<crate::settings::Settings>>,
    mut meshes: Query<(&Dressed, &mut MeshMaterial3d<ModelMaterial>)>,
    mut copies: Query<(&WithEffect, &mut Visibility)>,
    banded: Query<(Entity, &AfterNight, Option<&RenderLayers>)>,
) {
    let shown = crate::model_effects::shown(settings.as_deref());
    for (entity, after, layers) in &banded {
        let wanted = after.layers(shown);
        if layers != wanted.as_ref() {
            match wanted {
                Some(layers) => commands.entity(entity).try_insert(layers),
                None => commands.entity(entity).try_remove::<RenderLayers>(),
            };
        }
    }
    for (dressed, mut material) in &mut meshes {
        // Borrowed mutably only to change it.
        if material.0 == *dressed.material(!shown) {
            material.0 = dressed.material(shown).clone();
        }
    }
    for (&with, mut visibility) in &mut copies {
        visibility.set_if_neq(with.visibility(shown));
    }
}

/// The building's part whose floor a model stands on, if it stands on an upper storey's: the
/// hero's by its level, an NPC's or an object's by its layer. A model on the ground or on a
/// building's floor 1 stands on none.
pub(crate) fn storey(
    heights: &Heights,
    layered: Option<&Layered>,
    body: Option<&Body>,
) -> Option<(buildings::Anchor, u8)> {
    let (building, floor) = match (body, layered) {
        (Some(body), _) => heights.floor(body.level())?,
        (
            None,
            Some(&Layered {
                building: Some(building),
                layer,
                ..
            }),
        ) => (building, u8::try_from(layer).ok()?),
        _ => return None,
    };
    upper(heights, (building, floor))
}

/// The part of the floor `floor` of `building` where it is an upper storey's, raised over the
/// ground; none for its ground floor.
pub(crate) fn upper(
    heights: &Heights,
    (building, floor): (buildings::Anchor, u8),
) -> Option<(buildings::Anchor, u8)> {
    let level = heights.floor_level(building, usize::from(floor));
    if heights.lift(level) <= 0.0 {
        return None;
    }
    Some((building, 1u8.checked_shl(u32::from(floor))?))
}

/// A model's root as [`place`] reads it: where it stands, its own and in the world with whether
/// it is another's child, its slot, its layer, the hero's body, a script's object, and whether it
/// sinks under a liquid's surface and is sunk now.
type Root = (
    Entity,
    (&'static Transform, &'static GlobalTransform, Has<ChildOf>),
    &'static Ordered,
    Option<&'static Layered>,
    Option<&'static Body>,
    Option<&'static Object>,
    (Has<Sinks>, Has<Sunk>),
);

/// Whether a model that [`Sinks`] whose root stands at `root` lies under a liquid's surface: in a
/// liquid cell, of the natures `WATERA` and `WATERB` (`0x62AE90`).
fn sunk(heights: &Heights, root: Vec3) -> bool {
    matches!(
        heights.liquid_bed(paths::cell_of(root.x, root.z)),
        opensacred_rules::spawning::Bed::Water(_)
    )
}

/// Keeps each model's anchor at the cell its root stands in, and the floor it stands on, or how
/// far back it lies under a liquid's surface ([`Sunk`]), and the shader's buffers with them. A
/// script's object takes its own cell's place, its logical position's, wherever its model stands:
/// the client chains the object into the list of the cell at its position on its layer
/// (`0x5FCCB0`), which the row walk draws after the cell's statics (`0x62AE90`), while it draws
/// the model at the floats `+0xCC…+0xD4` (docs/re/drawing.md, "The models"); so the leaf of an
/// upper storey's door, whose model stands in the cell before its own, is drawn over the back
/// wall's sprites of its cell (#459).
pub fn place(
    mut commands: Commands,
    heights: Res<Heights>,
    roots: Query<Root>,
    floors: Query<&statics::Floor>,
    mut anchors: ResMut<Anchors>,
    mut buffers: ResMut<Assets<Records>>,
) {
    let floors: HashMap<(buildings::Anchor, u8), &statics::Floor> =
        floors.iter().map(|floor| (floor.part, floor)).collect();
    for (entity, (transform, global, child), ordered, layered, body, object, (sinks, was)) in &roots
    {
        let Some(slot) = ordered.0.and_then(|slot| usize::try_from(slot).ok()) else {
            continue;
        };
        // A child's own place is its parent's frame's, a stuck arrow's its creature's: its place in
        // the world, as its transform propagated it (#3974).
        let own = if child {
            global.translation()
        } else {
            transform.translation
        };
        let root = object.map_or(own, |object| object.at);
        let at = anchor(&heights, root);
        let under = sinks && sunk(&heights, root);
        if under != was {
            if under {
                commands.entity(entity).try_insert(Sunk);
            } else {
                commands.entity(entity).try_remove::<Sunk>();
            }
        }
        let on = if under {
            Vec4::new(0.0, 0.0, statics::UNDER_LIQUIDS_BACK, 0.0)
        } else {
            storey(&heights, layered, body)
                .and_then(|part| floors.get(&part))
                .map_or(Vec4::ZERO, |floor| floor.under(place_of(root)))
        };
        let anchors = &mut *anchors;
        if let Some(anchor) = anchors.anchors.get_mut(slot)
            && *anchor != at
        {
            *anchor = at;
            anchors.anchors_changed = true;
        }
        if let Some(floor) = anchors.floors.get_mut(slot)
            && *floor != on
        {
            *floor = on;
            anchors.floors_changed = true;
        }
    }
    anchors.send(&mut buffers);
}

/// Gives the [`Fringe`] copies of each model that has just sunk under a liquid's surface, or come
/// out of one, the material of its layer.
fn soak(
    sunk: Query<Entity, Added<Sunk>>,
    mut dried: RemovedComponents<Sunk>,
    wet: Query<(), With<Sunk>>,
    children: Query<&Children>,
    mut fringes: Query<(&Fringe, &mut MeshMaterial3d<ModelMaterial>)>,
) {
    for root in sunk.iter().chain(dried.read()) {
        let under = wet.contains(root);
        for entity in children.iter_descendants(root) {
            if let Ok((fringe, mut material)) = fringes.get_mut(entity) {
                let wanted = fringe.material(under);
                if material.0 != *wanted {
                    material.0 = wanted.clone();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::render::render_resource::{Extent3d, TextureDimension};
    use opensacred_data::world::{Building, Sector};

    use super::*;
    use crate::statics::tests::{ORDER, shader_constant};

    #[test]
    fn the_bands_draw_after_the_night_while_they_show_and_in_their_own_layers_else() {
        let own = AfterNight(Some(RenderLayers::layer(3)));
        assert_eq!(own.layers(true), Some(RenderLayers::layer(iso::UNTINTED)));
        assert_eq!(own.layers(false), Some(RenderLayers::layer(3)));
        assert_eq!(
            AfterNight(None).layers(true),
            Some(RenderLayers::layer(iso::UNTINTED))
        );
        assert_eq!(AfterNight(None).layers(false), None);
    }

    #[test]
    fn a_models_gltf_stays_loaded_while_the_model_stands() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::world_serialization::WorldSerializationPlugin,
        ))
        .init_asset::<Gltf>();
        let model = "models/item.glb";
        let server = app.world().resource::<AssetServer>().clone();
        let root = app.world_mut().spawn(scene(&server, model)).id();
        let held = || server.get_handle::<Gltf>(model).map(|held| held.id());
        // Its load, of no file, fails on the server's tasks, which hold the glTF while they run:
        // the frames go on until it has failed, however long that takes (#1632).
        let gltf = held().expect("a load");
        for _ in 0..10_000 {
            if matches!(server.load_state(gltf), bevy::asset::LoadState::Failed(_)) {
                break;
            }
            app.update();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert!(matches!(
            server.load_state(gltf),
            bevy::asset::LoadState::Failed(_)
        ));
        // While the model stands its glTF is held, so that a load of it again finds the same
        // glTF rather than loading it anew, which would replace the model's scene (#1626).
        assert_eq!(held(), Some(gltf));
        app.world_mut().entity_mut(root).despawn();
        app.update();
        assert_eq!(held(), None);
    }

    #[test]
    fn a_models_meshes_wait_hidden_for_their_model_material() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::world_serialization::WorldSerializationPlugin,
        ))
        .register_type::<ChildOf>()
        .register_type::<Children>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<ModelMaterial>()
        .init_asset::<ShaderBuffer>()
        .init_resource::<Anchors>()
        .init_resource::<Converted>()
        .init_resource::<EffectMaterials>()
        .add_observer(hold)
        .add_observer(ready)
        .add_systems(Update, convert);
        let mut empty = World::new();
        empty.spawn_empty();
        let world = app.world_mut();
        let scene = world
            .resource_mut::<Assets<bevy::world_serialization::WorldAsset>>()
            .add(bevy::world_serialization::WorldAsset::new(empty));
        let material = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let mesh_of = |world: &mut World, model| {
            world
                .spawn((
                    Mesh3d(Handle::default()),
                    MeshMaterial3d(material.clone()),
                    Visibility::default(),
                    ChildOf(model),
                ))
                .id()
        };
        // A model in the order, and an item held by a figure that is not (the choice's).
        let model = world
            .spawn((WorldAssetRoot(scene.clone()), Ordered::default()))
            .id();
        let mesh = mesh_of(world, model);
        let figure = world.spawn(Transform::default()).id();
        let item = world
            .spawn((WorldAssetRoot(scene), OrderedWith(figure)))
            .id();
        let held = mesh_of(world, item);
        let visibility = |app: &App, entity| *app.world().get::<Visibility>(entity).unwrap();
        // The frame the scenes spawn in.
        app.update();
        assert_eq!(visibility(&app, mesh), Visibility::Hidden);
        assert_eq!(visibility(&app, held), Visibility::Inherited);
        // The next, which gives the model's mesh its material.
        app.update();
        assert_eq!(visibility(&app, mesh), Visibility::Inherited);
        assert!(
            app.world()
                .get::<MeshMaterial3d<ModelMaterial>>(mesh)
                .is_some()
        );
        assert!(app.world().get::<Veiled>(mesh).is_none());
    }

    /// What a creature is besides its look, which [`keep_look`] takes away.
    #[derive(Component)]
    struct Alive;

    #[test]
    fn a_model_made_in_place_of_another_shows_posed_as_the_others_look_goes() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::world_serialization::WorldSerializationPlugin,
        ))
        .register_type::<ChildOf>()
        .register_type::<Children>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<ModelMaterial>()
        .init_asset::<ShaderBuffer>()
        .init_resource::<Anchors>()
        .init_resource::<Converted>()
        .init_resource::<EffectMaterials>()
        .add_observer(hold)
        .add_observer(ready)
        .add_systems(Update, convert);
        let mut empty = World::new();
        empty.spawn_empty();
        let world = app.world_mut();
        let scene = world
            .resource_mut::<Assets<bevy::world_serialization::WorldAsset>>()
            .add(bevy::world_serialization::WorldAsset::new(empty));
        let material = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let model_of = |world: &mut World, posed: bool| {
            let model = world
                .spawn((WorldAssetRoot(scene.clone()), Ordered::default(), Alive))
                .id();
            if !posed {
                world.entity_mut(model).insert(Unposed);
            }
            let mesh = world
                .spawn((
                    Mesh3d(Handle::default()),
                    MeshMaterial3d(material.clone()),
                    Visibility::default(),
                    ChildOf(model),
                ))
                .id();
            (model, mesh)
        };
        let visibility = |app: &App, entity| app.world().get::<Visibility>(entity).copied();
        let (old, old_mesh) = model_of(app.world_mut(), true);
        app.update();
        app.update();
        assert_eq!(visibility(&app, old_mesh), Some(Visibility::Inherited));
        // A creature made in its place, whose skeleton has no pose yet: the old one's look stays,
        // what it was besides goes.
        let (new, new_mesh) = model_of(app.world_mut(), false);
        linger(app.world_mut(), old, Some(new));
        assert!(app.world().get::<Alive>(old).is_none());
        assert!(app.world().get::<Ordered>(old).is_some());
        for _ in 0..3 {
            app.update();
            assert_eq!(visibility(&app, new_mesh), Some(Visibility::Hidden));
            assert_eq!(visibility(&app, old_mesh), Some(Visibility::Inherited));
        }
        // Posed, it shows, and the old look goes in the same frame.
        app.world_mut().entity_mut(new).remove::<Unposed>();
        app.update();
        assert_eq!(visibility(&app, new_mesh), Some(Visibility::Inherited));
        assert!(app.world().get_entity(old).is_err());
        assert!(app.world().get_entity(old_mesh).is_err());
        // A look lingering for a model that goes before it shows goes with it, and one for none
        // goes at once.
        let (again, _) = model_of(app.world_mut(), true);
        let (newer, _) = model_of(app.world_mut(), false);
        linger(app.world_mut(), again, Some(newer));
        app.update();
        app.world_mut().entity_mut(newer).despawn();
        assert!(app.world().get_entity(again).is_err());
        let (alone, _) = model_of(app.world_mut(), true);
        linger(app.world_mut(), alone, None);
        assert!(app.world().get_entity(alone).is_err());
    }

    #[test]
    fn a_model_of_an_effect_follows_the_options_detail() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::world_serialization::WorldSerializationPlugin,
        ))
        .register_type::<ChildOf>()
        .register_type::<Children>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<ModelMaterial>()
        .init_asset::<ShaderBuffer>()
        .init_resource::<Anchors>()
        .init_resource::<Converted>()
        .init_resource::<EffectMaterials>()
        .init_resource::<crate::settings::Settings>()
        .add_observer(hold)
        .add_observer(ready)
        .add_systems(Update, (convert, follow_detail).chain());
        let mut empty = World::new();
        empty.spawn_empty();
        let world = app.world_mut();
        let scene = world
            .resource_mut::<Assets<bevy::world_serialization::WorldAsset>>()
            .add(bevy::world_serialization::WorldAsset::new(empty));
        // A mesh of translucent texels, over the kind 1's effect and pulsing as the kind 5.
        let material = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial {
                base_color: Color::srgba(1.0, 1.0, 1.0, 0.5),
                ..default()
            });
        let model = world
            .spawn((WorldAssetRoot(scene), Ordered::default()))
            .id();
        let mesh = world
            .spawn((
                Mesh3d(Handle::default()),
                MeshMaterial3d(material),
                Visibility::default(),
                ChildOf(model),
                Effect {
                    kind: crate::model_effects::MULTITEX,
                    effect: Handle::default(),
                    glow: None,
                },
                Pulse(Handle::default()),
            ))
            .id();
        let detail = |app: &mut App, detail| {
            app.world_mut()
                .resource_mut::<crate::settings::Settings>()
                .graphics
                .detail = detail;
            app.update();
        };
        // Spawned at the detail 0, then converted.
        detail(&mut app, 0);
        app.update();
        let drawn = |app: &App| {
            app.world()
                .get::<MeshMaterial3d<ModelMaterial>>(mesh)
                .unwrap()
                .0
                .clone()
        };
        // Its copies: the fringe, drawn plain alone, and the pulse's, with the effect alone.
        let copies = |app: &App| {
            let mut copies: Vec<(bool, Visibility)> = app
                .world()
                .get::<Children>(mesh)
                .unwrap()
                .iter()
                .filter_map(|copy| {
                    let with = app.world().get::<WithEffect>(copy)?;
                    Some((with.0, *app.world().get::<Visibility>(copy)?))
                })
                .collect();
            copies.sort_by_key(|&(with, _)| with);
            copies
        };
        let dressed = app.world().get::<Dressed>(mesh).unwrap().clone();
        assert_ne!(dressed.plain, dressed.effect);
        assert_eq!(drawn(&app), dressed.plain);
        assert_eq!(
            copies(&app),
            [(false, Visibility::Inherited), (true, Visibility::Hidden)]
        );
        // The detail raised in play: over the effect at once, its pulse shown, its fringe hidden.
        detail(&mut app, 2);
        assert_eq!(drawn(&app), dressed.effect);
        assert_eq!(
            copies(&app),
            [(false, Visibility::Hidden), (true, Visibility::Inherited)]
        );
        detail(&mut app, 1);
        assert_eq!(drawn(&app), dressed.effect);
        // A skin's material stays while it lies on the mesh, and the one it gives back changes.
        let skin = app
            .world_mut()
            .resource_mut::<Assets<ModelMaterial>>()
            .add(in_order(
                StandardMaterial::default(),
                &anchors(),
                Pass::Water,
            ));
        app.world_mut()
            .entity_mut(mesh)
            .insert(MeshMaterial3d(skin.clone()));
        detail(&mut app, 0);
        assert_eq!(drawn(&app), skin);
        assert_eq!(
            copies(&app),
            [(false, Visibility::Inherited), (true, Visibility::Hidden)]
        );
        app.world_mut()
            .entity_mut(mesh)
            .insert(MeshMaterial3d(dressed.effect.clone()));
        app.update();
        assert_eq!(drawn(&app), dressed.plain);
    }

    /// A model despawned in the frame of its conversion by a system before it and unordered with
    /// it, as `arrows::stick` despawns an arrow that sticks nowhere (#4934).
    #[derive(Component)]
    struct Goes;

    fn goes(mut commands: Commands, going: Query<Entity, With<Goes>>) {
        for entity in &going {
            commands.entity(entity).despawn();
        }
    }

    #[test]
    fn a_model_that_goes_in_the_frame_of_its_conversion_is_passed_over() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::world_serialization::WorldSerializationPlugin,
        ))
        .register_type::<ChildOf>()
        .register_type::<Children>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<ModelMaterial>()
        .init_asset::<ShaderBuffer>()
        .init_resource::<Anchors>()
        .init_resource::<Converted>()
        .init_resource::<EffectMaterials>()
        .init_resource::<crate::settings::Settings>()
        .add_observer(hold)
        .add_observer(ready)
        // No sync point between them: the despawn applies before the conversion's commands.
        .add_systems(Update, (goes, convert).chain_ignore_deferred());
        let mut empty = World::new();
        empty.spawn_empty();
        let world = app.world_mut();
        let scene = world
            .resource_mut::<Assets<bevy::world_serialization::WorldAsset>>()
            .add(bevy::world_serialization::WorldAsset::new(empty));
        // A mesh of translucent texels and an effect, which takes the fringe's and the pulse's
        // copies, and a plain one, both veiled until converted.
        let translucent = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial {
                base_color: Color::srgba(1.0, 1.0, 1.0, 0.5),
                ..default()
            });
        let plain = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let model = world
            .spawn((WorldAssetRoot(scene), Ordered::default()))
            .id();
        let meshes = [
            world
                .spawn((
                    Mesh3d(Handle::default()),
                    MeshMaterial3d(translucent),
                    Visibility::default(),
                    ChildOf(model),
                    Effect {
                        kind: crate::model_effects::MULTITEX,
                        effect: Handle::default(),
                        glow: None,
                    },
                    Pulse(Handle::default()),
                ))
                .id(),
            world
                .spawn((
                    Mesh3d(Handle::default()),
                    MeshMaterial3d(plain),
                    Visibility::default(),
                    ChildOf(model),
                ))
                .id(),
        ];
        // The frame its scene spawns in, then the one that converts it and despawns it.
        app.update();
        assert!(app.world().get::<Unplaced>(model).is_some());
        app.world_mut().entity_mut(model).insert(Goes);
        app.update();
        let world = app.world_mut();
        assert!(world.get_entity(model).is_err());
        assert!(meshes.iter().all(|&mesh| world.get_entity(mesh).is_err()));
        // No copy was left behind without its mesh.
        let copies = world
            .query_filtered::<(), Or<(With<Fringe>, With<WithEffect>)>>()
            .iter(world)
            .count();
        assert_eq!(copies, 0);
    }

    #[test]
    fn a_model_keeps_within_its_cells_place() {
        let squeeze = shader_constant(include_str!("models.wesl"), "SQUEEZE");
        let (chain, across) = (
            shader_constant(ORDER, "CHAIN"),
            shader_constant(ORDER, "ACROSS"),
        );
        // The place: after a chain of 32 statics (`0..=31`), short of the next cell of the
        // diagonal, a cell's diagonal apart along the screen's right.
        let next = across * iso::CELL * std::f32::consts::SQRT_2;
        assert!(chain * 31.0 < chain * PLACE && chain * PLACE < next);
        let cell = iso::ground(10.5, 10.5);
        let next_cell = iso::ground(11.5, 9.5);
        assert!(
            statics::nearness([cell.x, 0.0, cell.z, 31.0])
                < statics::nearness([cell.x, 0.0, cell.z, PLACE])
        );
        assert!(
            statics::nearness([cell.x, 0.0, cell.z, PLACE])
                < statics::nearness([next_cell.x, 0.0, next_cell.z, 0.0])
        );
        // A model 80 units deep, half of it either way of its place, stays far from the places
        // of the next diagonal, a cell along the grid further back.
        let half = squeeze * 40.0;
        let diagonal = iso::CELL * Vec3::X.dot(-iso::forward());
        assert!(chain * PLACE + half < diagonal / 10.0);
        // Its parts a tenth of a unit apart stay a step of the depth buffer (a thousandth of a
        // unit, docs/05 §3.6) apart.
        assert!(squeeze * 0.1 >= 0.001);
    }

    #[test]
    fn the_models_true_depths_lie_behind_all_that_is_drawn() {
        let mut world = World::new();
        let camera = world.spawn(iso::camera(Vec3::ZERO, 1.0)).id();
        let Some(Projection::Orthographic(ortho)) = world.get::<Projection>(camera) else {
            panic!("the camera's projection is not orthographic");
        };
        // The reversed depth of a point so far from the camera.
        let reversed = |distance: f32| (ortho.far - distance) / (ortho.far - ortho.near);
        let nearest = include_str!("nearest.wesl");
        let part = shader_constant(nearest, "PART");
        // The prepass's depths of the models lie behind the ground, the farthest of what the main
        // pass draws, with 2,000 units to spare for the ground's heights about the point looked at.
        assert!(part < reversed(iso::DISTANCE + iso::GROUND_BEHIND + 2_000.0));
        // The tolerance, half a unit of the world, spans a hundred of the depth buffer's steps
        // there, and a step is a few thousandths of a unit.
        let tolerance = shader_constant(nearest, "TOLERANCE") * part / (ortho.far - ortho.near);
        assert!(tolerance > 100.0 * part * f32::EPSILON);
    }

    /// The anchors of a world of their own.
    fn anchors() -> Anchors {
        let mut world = World::new();
        world.init_resource::<Assets<ShaderBuffer>>();
        Anchors::from_world(&mut world)
    }

    /// The least alpha of 255 that a mask of `material` keeps: Bevy keeps a texel of alpha at its
    /// cutoff or above.
    fn mask(material: &ModelMaterial) -> u8 {
        let AlphaMode::Mask(cutoff) = material.base.alpha_mode else {
            panic!("{:?}", material.base.alpha_mode);
        };
        (0..=u8::MAX)
            .find(|&alpha| f32::from(alpha) / 255.0 >= cutoff)
            .unwrap()
    }

    #[test]
    fn a_models_texels_are_tested_as_the_originals() {
        // A glTF material without an alpha mode, OPAQUE, as the converter writes every one; the
        // original keeps the texels of alpha above 64.
        let material = StandardMaterial::default();
        let tested = in_order(material.clone(), &anchors(), Pass::Tested);
        assert_eq!(mask(&tested), 65);
        // In two passes, the opaque texels through the depth buffer, and the others that the test
        // keeps blended in the objects' layer: the fringe's shader keeps those of alpha 65 to 254.
        let body = in_order(material.clone(), &anchors(), Pass::Body);
        assert_eq!(mask(&body), 255);
        let fringe = in_order(material.clone(), &anchors(), Pass::Fringe(Layer::Objects));
        assert_eq!(fringe.base.alpha_mode, AlphaMode::Blend);
        assert_eq!(fringe.base.depth_bias, Layer::Objects.bias());
        // A sunk model's, under the liquids' surfaces.
        let wet = in_order(
            material.clone(),
            &anchors(),
            Pass::Fringe(Layer::UnderLiquids),
        );
        assert_eq!(wet.base.depth_bias, Layer::UnderLiquids.bias());
        // Over the kind 1's effect: every texel opaque, the effect's shader's.
        let over = in_order(material.clone(), &anchors(), Pass::Effect);
        assert_eq!(over.base.alpha_mode, AlphaMode::Opaque);
        let key = InOrderKey::from(&over.extension);
        assert!(key.effect && !key.fringe);
        // An effect's, added to the frame in the objects' layer, its depth not written.
        let added = in_order(material, &anchors(), Pass::Added(Layer::Objects));
        assert_eq!(added.base.alpha_mode, AlphaMode::Add);
        assert_eq!(added.base.depth_bias, Layer::Objects.bias());
        assert!(!InOrderKey::from(&added.extension).fringe);
        let shader = include_str!("standard.wesl");
        let kept = |alpha: u8| {
            let alpha = f32::from(alpha) / 255.0;
            alpha >= shader_constant(shader, "CUTOFF") && alpha < shader_constant(shader, "OPAQUE")
        };
        assert!(!kept(64) && kept(65) && kept(254) && !kept(255));
    }

    #[test]
    fn a_material_with_translucent_texels_takes_two_passes() {
        let image = |alpha: u8, format| {
            Image::new_fill(
                Extent3d {
                    width: 2,
                    height: 2,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                &[10, 20, 30, alpha],
                format,
                RenderAssetUsages::default(),
            )
        };
        assert!(!translucent_texels(&image(
            255,
            TextureFormat::Rgba8UnormSrgb
        )));
        assert!(translucent_texels(&image(
            200,
            TextureFormat::Rgba8UnormSrgb
        )));
        // Texels of alpha 0, which the alpha test drops, count too: the filtered alpha at their
        // edges lies between.
        assert!(translucent_texels(&image(0, TextureFormat::Rgba8Unorm)));
        // BC7, which the converter writes of opaque images alone.
        let mut bc7 = image(0, TextureFormat::Rgba8UnormSrgb);
        bc7.texture_descriptor.format = TextureFormat::Bc7RgbaUnormSrgb;
        assert!(!translucent_texels(&bc7));
        // A format the converter does not write.
        assert!(translucent_texels(&image(
            255,
            TextureFormat::Bgra8UnormSrgb
        )));
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>();
        let mut images = app.world_mut().resource_mut::<Assets<Image>>();
        let opaque = images.add(image(255, TextureFormat::Rgba8UnormSrgb));
        let ghostly = images.add(image(128, TextureFormat::Rgba8UnormSrgb));
        let (images, server) = (
            app.world().resource::<Assets<Image>>(),
            app.world().resource::<AssetServer>(),
        );
        let of = |texture: Option<Handle<Image>>, base_color| StandardMaterial {
            base_color,
            base_color_texture: texture,
            ..default()
        };
        assert_eq!(
            translucent(&of(None, Color::WHITE), images, server),
            Some(false)
        );
        assert_eq!(
            translucent(&of(Some(opaque.clone()), Color::WHITE), images, server),
            Some(false)
        );
        assert_eq!(
            translucent(&of(Some(ghostly), Color::WHITE), images, server),
            Some(true)
        );
        assert_eq!(
            translucent(
                &of(Some(opaque), Color::srgba(1.0, 1.0, 1.0, 0.5)),
                images,
                server
            ),
            Some(true)
        );
    }

    #[test]
    fn a_model_stands_on_its_buildings_upper_storeys() {
        // A building anchored at the cell (5, 5), its floor 1 on the ground, its floor 2 140 units
        // of the models' height up.
        let sector = Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells: Vec::new(),
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: vec![Building {
                cell: 5 * 64 + 5,
                floors: vec![1, 2],
                heights: vec![0, 140],
                open: false,
            }],
        };
        let mut heights = Heights::default();
        heights.add(&sector);
        let on = |building, layer| {
            storey(
                &heights,
                Some(&Layered::of(&heights, building, layer)),
                None,
            )
        };
        // On floor 2, its part of mask 4; on floor 1 and on the ground, no floor's.
        assert_eq!(on(Some((5, 5)), 2), Some(((5, 5), 4)));
        assert_eq!(on(Some((5, 5)), 1), None);
        assert_eq!(on(Some((5, 5)), 0), None);
        assert_eq!(on(None, 2), None);
        assert_eq!(storey(&heights, None, None), None);
    }

    #[test]
    fn a_model_takes_the_place_of_its_cells_centre() {
        let heights = Heights::default();
        // Anywhere in cell (3250, 2520): its centre, after the cell's statics.
        let inside = iso::ground(3250.8, 2520.1) + Vec3::Y * 7.0;
        let centre = iso::ground(3250.5, 2520.5);
        assert_eq!(
            anchor(&heights, inside),
            Vec4::new(centre.x, 7.0, centre.z, PLACE)
        );
    }

    #[test]
    fn a_sinking_model_lies_under_the_surface_in_a_liquid_cell() {
        use bevy::ecs::system::RunSystemOnce;
        use opensacred_data::world::{Cell, SIDE};

        // A sector whose cell (3, 0) lies under the water of its first slot, over a bed of −10.
        let cell = |ground| Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [-10; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags: 0,
            ground,
        };
        let mut cells = vec![cell(0x40); SIDE * SIDE];
        cells[3] = cell(0x92);
        let sector = Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [1, 0],
            cells,
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        let mut heights = Heights::default();
        heights.add(&sector);
        let (wet, dry) = (iso::ground(3.5, 0.5), iso::ground(4.5, 0.5));
        assert!(sunk(&heights, wet) && !sunk(&heights, dry));

        let mut world = World::new();
        world.init_resource::<Assets<ShaderBuffer>>();
        world.insert_resource(heights);
        world.init_resource::<Anchors>();
        world.add_observer(hold);
        // A fish in the water, and a model that does not sink beside it.
        let root = |world: &mut World, at: Vec3| {
            world
                .spawn((Transform::from_translation(at), Ordered::default()))
                .id()
        };
        let fish = root(&mut world, wet);
        world.entity_mut(fish).insert(Sinks);
        let other = root(&mut world, wet);
        world.run_system_once(place).unwrap();
        let floor = |world: &World, entity: Entity| {
            let slot = world.get::<Ordered>(entity).unwrap().slot().unwrap();
            world.resource::<Anchors>().floors[usize::try_from(slot).unwrap()]
        };
        assert!(world.entity(fish).contains::<Sunk>());
        assert_eq!(
            floor(&world, fish),
            Vec4::new(0.0, 0.0, statics::UNDER_LIQUIDS_BACK, 0.0)
        );
        assert!(!world.entity(other).contains::<Sunk>());
        assert_eq!(floor(&world, other), Vec4::ZERO);
        // Out of the water, it lies among the lists again.
        world.get_mut::<Transform>(fish).unwrap().translation = dry;
        world.run_system_once(place).unwrap();
        assert!(!world.entity(fish).contains::<Sunk>());
        assert_eq!(floor(&world, fish), Vec4::ZERO);
    }

    #[test]
    fn slot_buffer_rounds_up_to_power_of_two_slots() {
        let min_bytes = u64::try_from(MIN_ANCHOR_SLOTS * size_of::<[f32; 4]>()).unwrap();
        assert_eq!(slot_buffer(&[Vec4::ZERO]).buffer_size(), min_bytes);
        assert_eq!(
            slot_buffer(&vec![Vec4::ZERO; MIN_ANCHOR_SLOTS]).buffer_size(),
            min_bytes
        );
        assert_eq!(
            slot_buffer(&vec![Vec4::ZERO; MIN_ANCHOR_SLOTS + 1]).buffer_size(),
            min_bytes * 2
        );
    }

    #[test]
    fn converted_and_effect_materials_release_when_models_despawn() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<ShaderBuffer>()
            .init_asset::<Image>()
            .init_asset::<StandardMaterial>()
            .init_asset::<ModelMaterial>()
            .init_resource::<Anchors>()
            .init_resource::<Converted>()
            .init_resource::<EffectMaterials>()
            .add_systems(Update, prune_converted);

        let src = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let anchors = app.world().resource::<Anchors>();
        let model_mat = in_order(StandardMaterial::default(), anchors, Pass::Tested);
        let handle = app
            .world_mut()
            .resource_mut::<Assets<ModelMaterial>>()
            .add(model_mat);
        let id = handle.id();
        app.world_mut().resource_mut::<Converted>().0.insert(
            src.id(),
            MadeIds {
                mesh: id,
                fringe: None,
            },
        );
        app.world_mut()
            .resource_mut::<EffectMaterials>()
            .0
            .push((id, crate::model_effects::MULTITEX));

        let holder = app.world_mut().spawn(MeshMaterial3d(handle)).id();
        app.update();
        assert!(app.world().resource::<Assets<ModelMaterial>>().contains(id));
        assert!(
            app.world()
                .resource::<Converted>()
                .mesh_of(src.id())
                .is_some()
        );

        app.world_mut().entity_mut(holder).despawn();
        // Two frames: first drops the asset and queues AssetEvent::Removed, second prunes Converted.
        app.update();
        app.update();
        assert!(
            !app.world().resource::<Assets<ModelMaterial>>().contains(id),
            "Converted and EffectMaterials must not hold strong handles alive after despawn"
        );
        assert_eq!(app.world().resource::<Converted>().mesh_of(src.id()), None);
    }

    #[test]
    fn leaves_night_writes_zero_alpha_for_effect_passes() {
        let shader = include_str!("standard.wesl");
        let block = shader
            .split("@if(LEAVES_NIGHT)")
            .nth(1)
            .expect("LEAVES_NIGHT block in standard.wesl");
        assert!(block.contains("out.color.a = 0.0;"));
        assert!(
            !block.contains("1.0 - over"),
            "Pass::Effect must not darken unlit effect/glow areas in night.wesl"
        );
    }

    #[test]
    fn hologram_pass_uses_untinted_render_layer_and_writes_depth() {
        // docs/re/drawing.md, "The models' effects" (`0x406510`): kind-8 `Pass::Hologram` runs on
        // `iso::UNTINTED` (avoiding `night.wesl` darkening its unlit effect and double-darkening
        // its lit main pass) and enables depth write in `InOrder::specialize`.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<StandardMaterial>()
            .init_asset::<ModelMaterial>()
            .init_asset::<ShaderBuffer>()
            .init_resource::<Anchors>()
            .init_resource::<Converted>()
            .init_resource::<EffectMaterials>()
            .add_systems(Update, convert);

        let std_mat = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let tex = app
            .world_mut()
            .resource_mut::<Assets<Image>>()
            .add(Image::default());
        let slot = app.world_mut().resource_mut::<Anchors>().claim_slot();
        let root = app
            .world_mut()
            .spawn((Ordered::with_slot(slot), Unplaced))
            .id();
        let mesh = app
            .world_mut()
            .spawn((
                ChildOf(root),
                Mesh3d::default(),
                MeshMaterial3d(std_mat),
                Effect {
                    kind: crate::model_effects::HOLOGRAM,
                    effect: tex,
                    glow: None,
                },
            ))
            .id();

        app.update();
        assert_eq!(
            app.world().get::<RenderLayers>(mesh),
            Some(&RenderLayers::layer(iso::UNTINTED))
        );
        let mat_handle = &app
            .world()
            .get::<MeshMaterial3d<ModelMaterial>>(mesh)
            .expect("converted to ModelMaterial")
            .0;
        let mat = app
            .world()
            .resource::<Assets<ModelMaterial>>()
            .get(mat_handle)
            .expect("hologram material");
        let key = InOrderKey::from(&mat.extension);
        assert!(key.hologram);
        assert!(!key.lit_opaque && !key.lit_blended);
        let src = include_str!("models.rs");
        let spec = src
            .split("if (key.bind_group_data.fringe")
            .nth(1)
            .and_then(|s| s.split("depth_write_enabled = Some(true)").next())
            .expect("depth_write_enabled block");
        assert!(
            spec.contains("key.bind_group_data.hologram"),
            "Pass::Hologram must enable depth_write_enabled: {spec}"
        );
    }

    #[test]
    fn nearest_sample_mask_does_not_discard_before_texture_sampling() {
        let shader = include_str!("standard.wesl");
        let body = shader
            .split("fn fragment(")
            .nth(1)
            .expect("fragment entry point in standard.wesl");
        let before_sampling = body
            .split("pbr_input_from_standard_material(")
            .next()
            .expect("pbr_input_from_standard_material call in standard.wesl");
        let code: String = before_sampling
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(code.contains("out.samples = nearest_samples("));
        assert!(
            !code.contains("discard"),
            "standard.wesl must not discard before implicit-LOD texture sampling"
        );
    }
}
