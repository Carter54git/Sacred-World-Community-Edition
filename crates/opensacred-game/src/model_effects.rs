//! The effects that the original's second model renderer draws on the models of the types whose
//! flags have the bit `0x100000` (`cGranny::renderComplex`, `0x406510`; #1309; docs/re/drawing.md,
//! "The models' effects"): an effect texture of the type's (`+0x66`) moved by a texture matrix on
//! the real-time clock, by the type's kind of effect (`+0x6E`).
//!
//! Of the kind 9, the Seraphim's wings 3111 alone, the model's first primitive, the
//! two tubes along the wings, is drawn with the effect texture instead of the type's, unlit, its
//! colour added to the frame without writing the depth, its texture running along the tubes twice
//! in each cycle of 2,048 ms and then standing for 1,024 ms (`0x4068B9`). Every pair of wings
//! glows in step, as the clock is the frame's. `npcs::retexture` gives the primitive its
//! material's copy of the effect (`models::Bands`).
//!
//! The kinds 1 to 4 lay the effect texture, drifting on that clock, under every texel of the
//! model, the kind 1 with the glow `FX_MULTITEXGLOW01` added to it (#1834, #1848;
//! `models::Effect`, `models::Pass::Effect`). The kind 5 adds the effect texture over the whole
//! model in a colour that pulses (#1850, `models::Pulse`). The kind 8, the Seraphim's hologram
//! 135, blends the effect texture at half its alpha, at offsets rolled anew every frame, under
//! the model's own texture added over it (#1850, `models::Pass::Hologram`). The kind 6, the
//! flying skull's, has no model to draw over, and the kind 7 no type (docs/re/drawing.md, "The
//! models' effects").
//!
//! A model finds its type's effect by its item type ([`Table`], [`ItemType`]), read at the start,
//! so that the choice of the hero's figures find theirs as a game's models do (#1875; `0x406510`,
//! `0x426450`, `0x4262D0`, `0x426520`). The original draws an
//! object, an item on the ground among them, and the figures by `renderComplex`, every kind; its
//! orthographic item draw (`0x40F270`), the interface's, has the kinds 1 to 4 alone. A model drawn
//! apart from the world, by a camera of its own (the interface's items, the figures), lies over
//! its effect through an [`ApartMaterial`]. The options' detail 0 leaves a game's effects out at
//! every frame ([`shown`], #2943), the world's models and the interface's taking their plain
//! materials again; the figures keep theirs.

use bevy::asset::{AssetEvent, AssetId};
use bevy::ecs::system::SystemParam;
use bevy::gltf::GltfAssetLabel;
use bevy::math::Affine2;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
    MaterialPlugin,
};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::shader::{ShaderDefVal, ShaderRef};
use opensacred_data::tables::{Item, Weapon};

use crate::models::{Effect, EffectMaterials};

/// `FX_MULTITEXGLOW01.TGA`, the texture record 200, the glow of the models of an effect of the
/// kind 1 (#1834).
const MULTITEX_GLOW: u32 = 200;

/// The `Items.pak` or derived `Weapon.pak` item type id of a spawned model entity (`0x406510`,
/// `0x426450`, `0x4262D0`, `0x426520`; docs/re/drawing.md, "The models' effects"), read by
/// `npcs::retexture` so effects belong to the item type rather than its `.GRN` file.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemType(pub u32);

/// The effects that the second model renderer draws on the types' models (`0x406510`, `0x426450`,
/// `0x4262D0`, `0x426520`), keyed by item type id (root `Items.pak` slots and derived `Weapon.pak`
/// types inheriting their root slot, `0x4257A0`), which `npcs::retexture` reads: each flagged
/// type's kind and effect texture file ([`Item::model_effect`]); and the glow's texture under the
/// models of the kind 1.
#[derive(Resource, Default)]
pub struct Table {
    by_item: HashMap<u32, (u8, String)>,
    glow: Option<String>,
}

impl Table {
    /// The effects of the types `items` and derived `weapons`, with the textures' files `textures`
    /// by their numbers.
    pub fn new(
        items: &[Item],
        weapons: &[Weapon],
        textures: &std::collections::HashMap<u32, String>,
    ) -> Self {
        let mut by_slot = HashMap::new();
        for item in items {
            if let Some((kind, texture)) = item.model_effect()
                && let Some(file) = textures.get(&texture)
            {
                by_slot.insert(item.slot, (kind, file.clone()));
            }
        }
        let slots = opensacred_rules::drops::resolve_item_slots(
            items.iter().map(|item| item.slot),
            weapons,
        );
        let mut by_item = HashMap::new();
        for (item, root) in slots {
            if let Some(effect) = by_slot.get(&root) {
                by_item.insert(item, effect.clone());
            }
        }
        Self {
            by_item,
            glow: textures.get(&MULTITEX_GLOW).cloned(),
        }
    }

    /// The effect of item type `item` (or its derived root slot): its kind and its texture's file.
    pub fn of(&self, item: u32) -> Option<(u8, &str)> {
        self.by_item
            .get(&item)
            .map(|(kind, texture)| (*kind, texture.as_str()))
    }

    /// The glow's texture under the models of the kind 1.
    pub fn glow(&self) -> Option<&str> {
        self.glow.as_deref()
    }
}

/// Whether a game's models are drawn over their effects at the options' detail: while it is not 0,
/// as `0x44A8C0` chooses `cGranny::renderComplex` for a flagged type of the world and `0x40EA06`
/// lets the orthographic item draw (`0x40E9C0`) take its effects, each reading `DETAILLEVEL` as it
/// draws (#2352, #2377, #2943); the choice of the hero's figures are drawn so whatever the detail
/// (`0x6F1B30`).
pub fn shown(settings: Option<&crate::settings::Settings>) -> bool {
    crate::settings::detail(settings) != 0
}

/// Reads the [`Table`] off the assets' tables at the start; without them no model has an effect.
fn read(mut commands: Commands, data: Option<Res<crate::game::Data>>) {
    let Some(data) = data else {
        return;
    };
    let shared = &data.0;
    let table = shared.tables.items().and_then(|items| {
        let weapons = shared.tables.weapons()?;
        let textures = crate::npcs::texture_files(&shared.assets)?;
        Ok(Table::new(items, weapons, &textures))
    });
    match table {
        Ok(table) => commands.insert_resource(table),
        Err(e) => warn!("model effects: none: {e:#}"),
    }
}

/// The material of a mesh of a model drawn apart from the world, by a camera of its own whose
/// frame takes linear light (the interface's items, the choice of the hero's figures): Bevy's own
/// over the model's effect of the kinds 1 to 4 and the kind 1's glow, laid in sRGB values as
/// `models::Pass::Effect` lays them in the world's frame (`standard.wesl`, #1875); or, an item's
/// with no effect, its texels alone laid by their alpha ([`Making::laid`]).
pub type ApartMaterial = ExtendedMaterial<StandardMaterial, Under>;

/// The effect's texture and the glow's under an [`ApartMaterial`]'s texels, and their offsets,
/// the effect's in `x` and `y`, the glow's in `z` and `w`; and, for a figure of the choice of the
/// hero, its two lights ([`TwoLights`]).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
#[bind_group_data(UnderKey)]
pub struct Under {
    #[texture(103)]
    #[sampler(104)]
    effect: Handle<Image>,
    #[texture(105)]
    #[sampler(106)]
    glow: Handle<Image>,
    #[uniform(107)]
    offsets: Vec4,
    /// The glow's share of its colour added under the texels: 1 for the kind 1, 0 for the kinds
    /// that draw no glow, in `x`.
    #[uniform(108)]
    glows: Vec4,
    /// The share of the figures' second light, in `x` ([`TwoLights`]).
    #[uniform(110)]
    second: Vec4,
    /// Whether it is a figure's, lit by the figures' two lights, else unlit or by Bevy's light as
    /// its base has it.
    figure: bool,
    /// Whether it lays its texels alone, no effect under them, each by its alpha over what lies
    /// behind ([`Making::laid`]), else over its effect.
    laid: bool,
}

/// What the pipeline of an [`ApartMaterial`] depends on beyond Bevy's own material: whether it is
/// a figure's, and whether it lays its texels alone.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct UnderKey {
    figure: bool,
    laid: bool,
}

impl From<&Under> for UnderKey {
    fn from(under: &Under) -> Self {
        Self {
            figure: under.figure,
            laid: under.laid,
        }
    }
}

impl Under {
    /// Lights a figure by its second light, the one under the cursor or chosen, or darkens it
    /// ([`TwoLights::light`]).
    pub fn light(&mut self, lit: bool) {
        self.second = second(lit);
    }
}

/// The material of a figure of the choice of the hero: Bevy's own, lit by the original's two
/// lights of the figures in the frame's values (`0x6F1B30`, `0x6F1250`; docs/re/drawing.md, "The
/// models drawn apart", #3726; `standard.wesl`'s `FIGURE_LIGHT`), in linear light.
pub type FigureMaterial = ExtendedMaterial<StandardMaterial, TwoLights>;

/// The share of the figures' second light that a figure takes, in `x`: the light's colour times
/// white for the figure under the cursor or chosen and times black for the others (`0x642FD0`),
/// so that it lights the front of that one alone.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug, Default)]
#[bind_group_data(TwoLightsKey)]
pub struct TwoLights {
    #[uniform(110)]
    second: Vec4,
    /// Whether this figure mesh blends translucent texels (`AlphaMode::Blend`) while keeping
    /// `cGranny::render`'s (`0x405C90`) alpha test (`models::CUTOFF`) and depth write.
    blended: bool,
}

/// Pipeline key of [`TwoLights`].
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct TwoLightsKey {
    blended: bool,
}

impl From<&TwoLights> for TwoLightsKey {
    fn from(two_lights: &TwoLights) -> Self {
        Self {
            blended: two_lights.blended,
        }
    }
}

impl TwoLights {
    /// A [`TwoLights`] for a blended figure mesh (`AlphaMode::Blend`) that keeps `0x405C90`'s
    /// alpha test (`models::CUTOFF`) and depth write.
    pub fn blended() -> Self {
        Self {
            second: Vec4::ZERO,
            blended: true,
        }
    }

    /// Whether this figure material enables `FIGURE_ALPHA_TEST` and depth write in its pipeline.
    #[cfg(test)]
    pub(crate) fn is_blended(&self) -> bool {
        self.blended
    }

    /// Lights a figure by its second light, or darkens it.
    pub fn light(&mut self, lit: bool) {
        self.second = second(lit);
    }
}

/// The share of the figures' second light: whole for a figure lit, none for one dark.
fn second(lit: bool) -> Vec4 {
    Vec4::X * if lit { 1.0 } else { 0.0 }
}

impl MaterialExtension for TwoLights {
    /// The world's models' (`standard.wesl`), in linear light.
    fn fragment_shader() -> ShaderRef {
        crate::shaders::STANDARD.into()
    }

    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if descriptor
            .vertex
            .shader_defs
            .contains(&ShaderDefVal::from("PREPASS_PIPELINE"))
        {
            return Ok(());
        }
        if let Some(fragment) = descriptor.fragment.as_mut() {
            fragment.shader_defs.push("FIGURE_LIGHT".into());
            fragment.shader_defs.push("LINEAR".into());
            if key.bind_group_data.blended {
                fragment.shader_defs.push("FIGURE_ALPHA_TEST".into());
            }
        }
        if key.bind_group_data.blended
            && let Some(depth) = descriptor.depth_stencil.as_mut()
        {
            depth.depth_write_enabled = Some(true);
        }
        Ok(())
    }
}

impl MaterialExtension for Under {
    /// The world's models' (`standard.wesl`), in linear light.
    fn fragment_shader() -> ShaderRef {
        crate::shaders::STANDARD.into()
    }

    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if descriptor
            .vertex
            .shader_defs
            .contains(&ShaderDefVal::from("PREPASS_PIPELINE"))
        {
            return Ok(());
        }
        if let Some(fragment) = descriptor.fragment.as_mut() {
            fragment.shader_defs.push("LINEAR".into());
            if key.bind_group_data.laid {
                fragment.shader_defs.push("LAID".into());
            } else {
                fragment.shader_defs.push("EFFECT".into());
            }
            if key.bind_group_data.figure {
                fragment.shader_defs.push("FIGURE_LIGHT".into());
            }
        }
        // Laid, its texels of alpha 0 write their depth too, as the original's item draw writes
        // it with no alpha test.
        if key.bind_group_data.laid
            && let Some(depth) = descriptor.depth_stencil.as_mut()
        {
            depth.depth_write_enabled = Some(true);
        }
        Ok(())
    }
}

/// The [`ApartMaterial`]s made, by their kinds, whose offsets [`run`] moves while they last.
#[derive(Resource, Default)]
pub struct Apart(Vec<(AssetId<ApartMaterial>, u8)>);

/// What makes the [`ApartMaterial`]s: the effects' textures, which they wait for, the materials and
/// those made.
#[derive(SystemParam)]
pub struct Making<'w> {
    images: Res<'w, Assets<Image>>,
    materials: ResMut<'w, Assets<ApartMaterial>>,
    made: ResMut<'w, Apart>,
}

impl Making<'_> {
    /// Upgrades a cached [`ApartMaterial`] id while any live entity still holds it (#6114).
    pub fn get_strong(&mut self, id: AssetId<ApartMaterial>) -> Option<Handle<ApartMaterial>> {
        self.materials.get_strong_handle(id)
    }

    /// Whether an [`ApartMaterial`] id is still live in [`Assets<ApartMaterial>`].
    pub fn contains(&self, id: AssetId<ApartMaterial>) -> bool {
        self.materials.contains(id)
    }

    /// A material that draws a mesh of `base` over the effect `effect` apart from the world,
    /// opaque, each texel over the effect by its alpha, a figure's lit by the figures' two lights
    /// (`figure`, [`TwoLights`]); none while the effect's textures load, as a mesh of it would not
    /// be drawn until they are.
    pub fn over(
        &mut self,
        base: StandardMaterial,
        effect: &Effect,
        figure: bool,
    ) -> Option<Handle<ApartMaterial>> {
        let loaded = |image: &Handle<Image>| self.images.contains(image);
        if !loaded(&effect.effect) || !effect.glow.as_ref().is_none_or(loaded) {
            return None;
        }
        let handle = self.materials.add(ApartMaterial {
            base: StandardMaterial {
                alpha_mode: AlphaMode::Opaque,
                ..base
            },
            extension: Under {
                effect: effect.effect.clone(),
                // A kind of no glow adds the effect's texture at no share.
                glow: effect.glow.clone().unwrap_or_else(|| effect.effect.clone()),
                offsets: Vec4::ZERO,
                glows: Vec4::X * if effect.glow.is_some() { 1.0 } else { 0.0 },
                second: Vec4::ZERO,
                figure,
                laid: false,
            },
        });
        self.made.0.push((handle.id(), effect.kind));
        Some(handle)
    }

    /// A material that draws a mesh of `base` apart from the world with no effect under it, each
    /// texel laid by its alpha over what lies behind in the frame's sRGB values, its depth written
    /// wherever its faces lie: the original's orthographic item draw blends by the alpha
    /// (`SRCALPHA`, `INVSRCALPHA`) and leaves the alpha test off (`0x40E9C0` at `0x40EFD9`;
    /// docs/re/drawing.md, "The models drawn apart", #5234).
    pub fn laid(&mut self, base: StandardMaterial) -> Handle<ApartMaterial> {
        self.materials.add(ApartMaterial {
            base: StandardMaterial {
                alpha_mode: AlphaMode::Premultiplied,
                ..base
            },
            extension: Under {
                effect: Handle::default(),
                glow: Handle::default(),
                offsets: Vec4::ZERO,
                glows: Vec4::ZERO,
                second: Vec4::ZERO,
                figure: false,
                laid: true,
            },
        })
    }
}

/// The kind of the effect whose bands run along the model's first primitive (`0x4068B9`): the
/// wings 3111's.
pub const RUNNING_BANDS: u8 = 9;
/// The kind of the effect and the glow under every texel of the model (`0x406510`'s kind 1,
/// 48 types; #1834).
pub const MULTITEX: u8 = 1;
/// The kinds of an effect alone under every texel (#1848): the shield 4017's, running along `v`,
/// the wings 4018's and the bow 1747's along `u`.
pub const ALONG_V: u8 = 2;
pub const ALONG_U: u8 = 3;
pub const ALONG_U_FAST: u8 = 4;
/// The kind of the effect texture added twice over the whole model, once white and once in a
/// grey that pulses (`0x406510`'s kind 5, `0x40D310`): the big demons and Anducar's guard (#1850).
pub const PULSE: u8 = 5;
/// The kind of the effect texture blended at half its alpha, its offsets drawn anew at every
/// draw, with the model's own texture added over it (`0x406510`'s kind 8): `SERAPHIM_holo`,
/// the Seraphim's hologram 135 of the class's quest 50 (#1850).
pub const HOLOGRAM: u8 = 8;
/// The pulse's half period in milliseconds: its grey is `(sin(t·π/1024) + 1)·127.5`.
const PULSE_HALF: f32 = 1_024.0;

/// The colour of the kind 5's two added passes laid in one at the frame's real time `t` in
/// milliseconds: the white's 1 and the grey's share, 1 to 2.
pub fn pulse(t: u16) -> f32 {
    1.0 + ((f32::from(t) * std::f32::consts::PI / PULSE_HALF).sin() + 1.0) / 2.0
}

/// How many milliseconds a texture's width takes along both axes under the kind 1: the effect's
/// (`0x89071C`, 1/16384) and the glow's (`0x890718`, 1/32767); along one axis under the kinds 2
/// and 3 (`0x890714`, 1/2048) and 4 (`0x890710`, 1/1024).
const EFFECT_DRIFT: f32 = 16_384.0;
const GLOW_DRIFT: f32 = 32_767.0;
const ALONG_DRIFT: f32 = 2_048.0;
const FAST_DRIFT: f32 = 1_024.0;

/// Whether the kind `kind` lays its effect under every texel of the model (the kinds 1 to 4).
pub fn under(kind: u8) -> bool {
    (MULTITEX..=ALONG_U_FAST).contains(&kind)
}

/// The kind 8's offsets of a draw (`0x406510`): two fresh `rand() / 32767`, the rolls
/// `u` and `v`, below 32,768 each.
pub fn hologram((u, v): (u16, u16)) -> Vec4 {
    Vec4::new(f32::from(u) / 32_767.0, f32::from(v) / 32_767.0, 0.0, 0.0)
}

/// The length of the kind 9's cycle in milliseconds, and how long each of its two runs lasts.
const CYCLE: u16 = 2_048;
const RUN: f32 = 512.0;
/// How many milliseconds a texture's width takes along `u` (`0x8906F8`, 1/128), and the power of
/// a run's share along `v` (the double 1.3 at `0x8906E8`).
const ACROSS: f32 = 128.0;
const SPEED_UP: f32 = 1.3;

/// The materials of the effects: each model material's copy with an effect texture, by the
/// material and the texture's file, and the textures loaded. Stores non-owning [`AssetId`]s so
/// unloaded models and exited games release their materials and textures (#6114).
#[derive(Resource, Default)]
pub struct Materials {
    running_bands: HashMap<(AssetId<StandardMaterial>, String), AssetId<StandardMaterial>>,
    figure_bands: Vec<AssetId<FigureMaterial>>,
    textures: HashMap<String, AssetId<Image>>,
}

impl Materials {
    /// Loads `file` once while any live model uses it, upgrading the cached [`AssetId`] via
    /// [`AssetServer::get_id_handle`].
    fn texture(&mut self, file: &str, assets: &AssetServer) -> Handle<Image> {
        if let Some(&id) = self.textures.get(file)
            && let Some(handle) = assets.get_id_handle(id)
        {
            return handle;
        }
        let handle = crate::npcs::load_texture(assets, file);
        self.textures.insert(file.to_owned(), handle.id());
        handle
    }

    /// The effect texture `effect` (a file, loaded repeated once) of the kind 5's pulse
    /// (`models::Pulse`).
    pub fn pulse(&mut self, effect: &str, assets: &AssetServer) -> crate::models::Pulse {
        crate::models::Pulse(self.texture(effect, assets))
    }

    /// The effect of the kind `kind` (1 to 4, or 8) of the texture `effect`, and the glow `glow`
    /// of the kind 1 (files, loaded repeated once), which a model's meshes lie over
    /// (`models::Effect`).
    pub fn under(
        &mut self,
        kind: u8,
        (effect, glow): (&str, Option<&str>),
        assets: &AssetServer,
    ) -> Effect {
        let effect_handle = self.texture(effect, assets);
        let glow_handle = glow
            .filter(|_| kind == MULTITEX)
            .map(|file| self.texture(file, assets));
        Effect {
            kind,
            effect: effect_handle,
            glow: glow_handle,
        }
    }

    /// The material that the kind 9's pass draws a primitive of the material `original` with: its
    /// copy with the effect texture `texture` (a file, loaded repeated), white, unlit and added to
    /// the frame (the blend `ONE`, `ONE`, the depth write off), made once and shared; none where
    /// `original` is not loaded.
    pub fn running_bands(
        &mut self,
        original: &Handle<StandardMaterial>,
        texture: &str,
        (assets, materials): (&AssetServer, &mut Assets<StandardMaterial>),
    ) -> Option<Handle<StandardMaterial>> {
        let key = (original.id(), texture.to_owned());
        if let Some(&id) = self.running_bands.get(&key)
            && let Some(handle) = materials.get_strong_handle(id)
        {
            return Some(handle);
        }
        let mut copy = materials.get(original)?.clone();
        let image = self.texture(texture, assets);
        copy.base_color = Color::WHITE;
        copy.base_color_texture = Some(image);
        copy.unlit = true;
        copy.alpha_mode = AlphaMode::Add;
        let handle = materials.add(copy);
        self.running_bands.insert(key, handle.id());
        Some(handle)
    }

    /// Registers a hero-choice [`FigureMaterial`] cloned from a kind-9 running-bands pass so
    /// [`run`] animates its `uv_transform` by real time (`0x6F1B30`, `0x4068B9`;
    /// docs/re/drawing.md, "The models' effects").
    pub fn track_figure_band(&mut self, id: AssetId<FigureMaterial>) {
        self.figure_bands.push(id);
    }
}

/// Whether `mesh` is its model's first primitive, the first rendering state that the kind 9
/// singles out (`0x406B13`, `0x406D80`): the first pass of the model's file, which the converter
/// writes as its first glTF primitive.
pub fn first_primitive(assets: &AssetServer, mesh: &Mesh3d) -> bool {
    let first = GltfAssetLabel::Primitive {
        mesh: 0,
        primitive: 0,
    }
    .to_string();
    assets
        .get_path(mesh.0.id())
        .is_some_and(|path| path.label() == Some(first.as_str()))
}

/// The offset of the kind 9's texture matrix at the frame's real time `t` in milliseconds, held
/// to 16 bits (`0x4068B9`): in each cycle of 2,048 ms, two runs of 512 ms along `v` from 0 to 1,
/// speeding up by the power 1.3, while `u` runs a width each 128 ms; then 1,024 ms at rest.
pub fn running_bands(t: u16) -> Vec2 {
    let r = f32::from(t % CYCLE);
    if r < RUN {
        Vec2::new(r / ACROSS, (r / RUN).powf(SPEED_UP))
    } else if r < 2.0 * RUN {
        Vec2::new(r / ACROSS, ((r - RUN) / RUN).powf(SPEED_UP))
    } else {
        Vec2::ZERO
    }
}

/// The offsets of the kind `kind`'s matrices at the frame's real time `t` in milliseconds, held
/// to 16 bits (`0x406510`), the effect's in `x` and `y`, the glow's in `z` and `w`: the kind 1's
/// effect `_31 = _32 = t / 16384` and glow `t / 32767`; the kind 2's `_32 = t / 2048`, the kind
/// 3's `_31 = t / 2048`, the kind 4's `_31 = t / 1024`.
pub fn offsets(kind: u8, t: u16) -> Vec4 {
    let t = f32::from(t);
    match kind {
        MULTITEX => Vec4::new(
            t / EFFECT_DRIFT,
            t / EFFECT_DRIFT,
            t / GLOW_DRIFT,
            t / GLOW_DRIFT,
        ),
        ALONG_V => Vec4::new(0.0, t / ALONG_DRIFT, 0.0, 0.0),
        ALONG_U => Vec4::new(t / ALONG_DRIFT, 0.0, 0.0, 0.0),
        ALONG_U_FAST => Vec4::new(t / FAST_DRIFT, 0.0, 0.0, 0.0),
        _ => Vec4::ZERO,
    }
}

/// Moves the effects by the frame's real time, the original's performance counter (`0x406592`),
/// which runs on in the pause and at any speed of the game: the kinds 1 to 4's offsets, the kind
/// 5's pulse's colour and the kind 8's offsets, rolled anew, in their model materials
/// (`models::EffectMaterials`); the effects under the models drawn apart from the world, in
/// theirs ([`Apart`]), as long as they last; and the kind 9's textures, in the model materials
/// made of them (`models::Converted`), which draw the meshes, and in them, for those still to be
/// made.
fn run(
    time: Res<Time<bevy::time::Real>>,
    (mut effects, converted, mut under): (
        ResMut<Materials>,
        Res<crate::models::Converted>,
        ResMut<EffectMaterials>,
    ),
    (mut materials, mut models): (
        ResMut<Assets<StandardMaterial>>,
        ResMut<Assets<crate::models::ModelMaterial>>,
    ),
    mut figures: ResMut<Assets<FigureMaterial>>,
    (mut apart, mut aparts, mut dice): (
        ResMut<Apart>,
        ResMut<Assets<ApartMaterial>>,
        Local<Option<crate::spawning::Rng>>,
    ),
    (assets, mut image_events): (Res<AssetServer>, MessageReader<AssetEvent<Image>>),
) {
    if image_events.read().any(|event| {
        matches!(
            event,
            AssetEvent::Removed { .. } | AssetEvent::Unused { .. }
        )
    }) {
        effects
            .textures
            .retain(|_, &mut id| assets.get_id_handle(id).is_some());
    }
    let t = u16::try_from(time.elapsed().as_millis() & 0xFFFF).unwrap_or(0);
    let pulsed = pulse(t);
    under.0.retain(|&(id, kind)| {
        let Some(current) = models.get(id) else {
            return false;
        };
        if kind == PULSE {
            // The frame's value in linear light, which the material's encoding gives back, so
            // that the frame takes the texels' values times it, as the two passes add them
            // (#2172).
            let next = Color::srgb(pulsed, pulsed, pulsed);
            if current.base.base_color != next
                && let Some(mut material) = models.get_mut(id)
            {
                material.base.base_color = next;
            }
        } else if kind == HOLOGRAM {
            let dice = dice.get_or_insert_with(|| crate::seed::dice(0x1850));
            let mut roll = || u16::try_from(dice.below(32_768)).unwrap_or(0);
            let next = hologram((roll(), roll()));
            if current.extension.offsets != next
                && let Some(mut material) = models.get_mut(id)
            {
                material.extension.offsets = next;
            }
        } else {
            let next = offsets(kind, t);
            if current.extension.offsets != next
                && let Some(mut material) = models.get_mut(id)
            {
                material.extension.offsets = next;
            }
        }
        true
    });
    apart.0.retain(|&(id, kind)| {
        let Some(current) = aparts.get(id) else {
            return false;
        };
        let next = offsets(kind, t);
        if current.extension.offsets != next
            && let Some(mut material) = aparts.get_mut(id)
        {
            material.extension.offsets = next;
        }
        true
    });
    if effects.running_bands.is_empty() && effects.figure_bands.is_empty() {
        return;
    }
    let offset = Affine2::from_translation(running_bands(t));
    effects.running_bands.retain(|_, &mut id| {
        let Some(current) = materials.get(id) else {
            return false;
        };
        if current.uv_transform != offset
            && let Some(mut material) = materials.get_mut(id)
        {
            material.uv_transform = offset;
        }
        if let Some(model) = converted.mesh_of(id)
            && models
                .get(model)
                .is_some_and(|current| current.base.uv_transform != offset)
            && let Some(mut material) = models.get_mut(model)
        {
            material.base.uv_transform = offset;
        }
        true
    });
    effects.figure_bands.retain(|&id| {
        let Some(current) = figures.get(id) else {
            return false;
        };
        if current.base.uv_transform != offset
            && let Some(mut material) = figures.get_mut(id)
        {
            material.base.uv_transform = offset;
        }
        true
    });
}

/// The models' effects.
pub struct ModelEffectsPlugin;

impl Plugin for ModelEffectsPlugin {
    fn build(&self, app: &mut App) {
        crate::shaders::embed_standard(app);
        app.add_plugins((
            MaterialPlugin::<ApartMaterial>::default(),
            MaterialPlugin::<FigureMaterial>::default(),
        ))
        .init_resource::<Materials>()
        .init_resource::<Apart>()
        .add_systems(Startup, read)
        .add_systems(Update, run);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_item_finds_the_effect_of_its_own_flagged_type_and_derived_parent() {
        // A type's effect: the subclass's bit 4 (`0x100000`), its texture the high half of
        // `words_58[3]`, its kind the third byte of `words_58[5]`.
        let item = |slot, name: &str, flagged: bool, (kind, texture): (u8, u32)| Item {
            slot,
            kind: 0,
            class: 0,
            subclass: if flagged { 0x10 } else { 0 },
            name: name.to_owned(),
            texture: 0,
            sprite: 0,
            byte_03: 0,
            words_08: [0; 2],
            words_14: [0; 8],
            bytes_34: [0; 3],
            byte_57: 0,
            words_58: [0, 0, 0, texture << 16, 0, u32::from(kind) << 16, 0, 0, 0, 0],
        };
        let weapon = |id, parent| Weapon {
            id,
            parent,
            name: String::new(),
            floats_00: [0.0; 5],
            bytes_14: [0; 4],
            float_18: 0.0,
            bytes_1c: [0; 8],
            words_84: Vec::new(),
        };
        let items = [
            // Shared `ZOMBIE.GRN`: unflagged slot 33 gets none; slots 34 and 119 each keep their
            // own distinct effect texture.
            item(33, "ZOMBIE.GRN", false, (0, 0)),
            item(34, "ZOMBIE.GRN", true, (1, 194)),
            item(119, "ZOMBIE.GRN", true, (1, 195)),
            item(4018, "SeraWings04.grn", true, (3, 8637)),
            item(3111, "SeraWings05.GRN", true, (9, 8636)),
            item(4007, "SeraHair01.grn", false, (1, 8636)),
        ];
        let weapons = [weapon(2500, 3111), weapon(2501, 9999)];
        let textures = [
            (194, "textures/texture/00194-fx_multitex01.ktx2"),
            (195, "textures/texture/00195-fx_multitex02.ktx2"),
            (8636, "textures/texture/08636-serawings05fx01.ktx2"),
            (
                MULTITEX_GLOW,
                "textures/texture/00200-fx_multitexglow01.ktx2",
            ),
        ]
        .map(|(number, file)| (number, file.to_owned()))
        .into();
        let table = Table::new(&items, &weapons, &textures);
        assert_eq!(table.of(33), None);
        assert_eq!(
            table.of(34),
            Some((MULTITEX, "textures/texture/00194-fx_multitex01.ktx2"))
        );
        assert_eq!(
            table.of(119),
            Some((MULTITEX, "textures/texture/00195-fx_multitex02.ktx2"))
        );
        assert_eq!(
            table.of(3111),
            Some((RUNNING_BANDS, "textures/texture/08636-serawings05fx01.ktx2"))
        );
        // Derived `Weapon.pak` item inherits its root slot's effect; unknown parent yields none.
        assert_eq!(
            table.of(2500),
            Some((RUNNING_BANDS, "textures/texture/08636-serawings05fx01.ktx2"))
        );
        assert_eq!(table.of(2501), None);
        // An effect texture the assets lack, and a type of no flag, give no effect.
        assert_eq!(table.of(4018), None);
        assert_eq!(table.of(4007), None);
        assert_eq!(
            table.glow(),
            Some("textures/texture/00200-fx_multitexglow01.ktx2")
        );
    }

    #[test]
    fn the_holograms_offsets_are_its_rolls_over_32767() {
        assert_eq!(hologram((0, 0)), Vec4::ZERO);
        assert_eq!(hologram((32_767, 16_383)).x, 1.0);
        assert!((hologram((32_767, 16_383)).y - 0.5).abs() < 1e-4);
    }

    #[test]
    fn the_pulse_runs_from_white_to_twice_white_in_2048_ms() {
        assert!((pulse(0) - 1.5).abs() < 1e-6);
        assert!((pulse(512) - 2.0).abs() < 1e-6);
        assert!((pulse(1_536) - 1.0).abs() < 1e-6);
        assert!((pulse(2_048) - 1.5).abs() < 1e-4);
    }

    #[test]
    fn the_wings_bands_run_twice_in_a_cycle_and_then_stand() {
        // The first run: from rest, past halfway at 300 ms, and almost done at 511 ms.
        assert_eq!(running_bands(0), Vec2::ZERO);
        let middle = running_bands(256);
        assert_eq!(middle.x, 2.0);
        assert!((middle.y - 0.5_f32.powf(1.3)).abs() < 1e-6);
        assert!(running_bands(511).y > 0.99);
        // The second run begins again from 0.
        assert_eq!(running_bands(512), Vec2::new(4.0, 0.0));
        assert!((running_bands(768).y - middle.y).abs() < 1e-6);
        // At rest for the cycle's second half, and again in the next cycle.
        assert_eq!(running_bands(1_024), Vec2::ZERO);
        assert_eq!(running_bands(2_047), Vec2::ZERO);
        assert_eq!(running_bands(2_048 + 256), middle);
        // The clock's 16 bits are 32 cycles, so its wrap makes no jump.
        assert_eq!(running_bands(u16::MAX), Vec2::ZERO);
    }

    #[test]
    fn the_effects_drift_by_their_kinds() {
        // The kind 1's effect and glow a width in 16 and 33 seconds.
        assert_eq!(offsets(MULTITEX, 0), Vec4::ZERO);
        assert_eq!(
            offsets(MULTITEX, 16_384),
            Vec4::new(1.0, 1.0, 16_384.0 / 32_767.0, 16_384.0 / 32_767.0)
        );
        assert!((offsets(MULTITEX, u16::MAX).z - 2.0).abs() < 1e-3);
        // The shield's along `v`, the wings' and the bow's along `u`, the bow's twice as fast.
        assert_eq!(offsets(ALONG_V, 1_024), Vec4::new(0.0, 0.5, 0.0, 0.0));
        assert_eq!(offsets(ALONG_U, 1_024), Vec4::new(0.5, 0.0, 0.0, 0.0));
        assert_eq!(offsets(ALONG_U_FAST, 1_024), Vec4::new(1.0, 0.0, 0.0, 0.0));
        assert!(under(1) && under(4) && !under(5) && !under(RUNNING_BANDS));
    }

    #[test]
    fn the_effects_are_left_out_at_the_lowest_detail_alone() {
        let at = |detail| {
            let mut settings = crate::settings::Settings::default();
            settings.graphics.detail = detail;
            shown(Some(&settings))
        };
        assert!(!at(0) && at(1) && at(2));
        // Without the settings, at the installation's detail 2.
        assert!(shown(None));
    }

    #[test]
    fn retexture_selects_effect_by_item_type_not_shared_model() {
        let item = |slot, flagged: bool, (kind, texture): (u8, u32)| Item {
            slot,
            kind: 0,
            class: 0,
            subclass: if flagged { 0x10 } else { 0 },
            name: "ZOMBIE.GRN".to_owned(),
            texture: 0,
            sprite: 0,
            byte_03: 0,
            words_08: [0; 2],
            words_14: [0; 8],
            bytes_34: [0; 3],
            byte_57: 0,
            words_58: [0, 0, 0, texture << 16, 0, u32::from(kind) << 16, 0, 0, 0, 0],
        };
        let table = Table::new(
            &[
                item(33, false, (0, 0)),
                item(34, true, (MULTITEX, 194)),
                item(119, true, (MULTITEX, 195)),
            ],
            &[],
            &[
                (194, "textures/texture/00194-fx_multitex01.ktx2".to_owned()),
                (195, "textures/texture/00195-fx_multitex02.ktx2".to_owned()),
                (
                    MULTITEX_GLOW,
                    "textures/texture/00200-fx_multitexglow01.ktx2".to_owned(),
                ),
            ]
            .into(),
        );
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::world_serialization::WorldSerializationPlugin,
        ))
        .register_type::<ChildOf>()
        .register_type::<Children>()
        .register_type::<Mesh3d>()
        .register_type::<MeshMaterial3d<StandardMaterial>>()
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .init_asset::<Image>()
        .insert_resource(table)
        .init_resource::<Materials>()
        .init_resource::<crate::npcs::Retextured>()
        .add_observer(crate::npcs::retexture);

        let mesh = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(Mesh::new(
                bevy::mesh::PrimitiveTopology::TriangleList,
                default(),
            ));
        let mat = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let make_scene = |world: &mut World| {
            let mut scene = World::new();
            scene.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone())));
            world
                .resource_mut::<Assets<bevy::world_serialization::WorldAsset>>()
                .add(bevy::world_serialization::WorldAsset::new(scene))
        };
        let s33 = make_scene(app.world_mut());
        let s34 = make_scene(app.world_mut());
        let s119 = make_scene(app.world_mut());
        let e33 = app
            .world_mut()
            .spawn((WorldAssetRoot(s33), ItemType(33)))
            .id();
        let e34 = app
            .world_mut()
            .spawn((WorldAssetRoot(s34), ItemType(34)))
            .id();
        let e119 = app
            .world_mut()
            .spawn((WorldAssetRoot(s119), ItemType(119)))
            .id();
        app.update();
        app.update();

        let effect_of = |world: &World, root: Entity| {
            world.get::<Children>(root).and_then(|kids| {
                kids.iter()
                    .find_map(|child| world.get::<Effect>(child).cloned())
            })
        };
        assert!(effect_of(app.world(), e33).is_none());
        let eff34 = effect_of(app.world(), e34).expect("slot 34 gets effect");
        let eff119 = effect_of(app.world(), e119).expect("slot 119 gets effect");
        assert_ne!(eff34.effect, eff119.effect);
    }

    #[test]
    fn laid_item_premultiplies_linearly_so_figures_shader_preserves_straight_srgb() {
        // docs/re/drawing.md, "The models' light" (`0x40E9C0`, `0x40EFD9`): `LAID` outputs
        // linear-premultiplied `out.color.rgb * alpha` into `Rgba8UnormSrgb`, so `figures.wesl`
        // (`linear_to_srgb(texel.rgb / texel.a)`) returns straight sRGB `C` within 1/255 and UI
        // blending yields `a * C + (1 - a) * B`.
        let src = include_str!("standard.wesl");
        let laid = src
            .split("@if(LAID)")
            .nth(1)
            .and_then(|s| s.split('}').next())
            .expect("LAID block in standard.wesl");
        let code = laid
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            code.contains("out.color.rgb * alpha") && !code.contains("linear_to_srgb"),
            "LAID must premultiply in linear space: {code}"
        );
        let srgb_to_linear = |c: f32| {
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        let linear_to_srgb = |l: f32| {
            if l <= 0.003_130_8 {
                l * 12.92
            } else {
                1.055 * l.powf(1.0 / 2.4) - 0.055
            }
        };
        let c = 0.8_f32;
        let a = 119.0 / 255.0;
        let out_rgb = srgb_to_linear(c) * a;
        // Hardware encode to 8-bit Rgba8UnormSrgb and decode on textureSample in `figures.wesl`.
        let stored = (linear_to_srgb(out_rgb) * 255.0).round() / 255.0;
        let sampled_rgb = srgb_to_linear(stored);
        let ui_c = linear_to_srgb(sampled_rgb / a);
        assert!(
            (ui_c - c).abs() < 1.0 / 255.0,
            "expected straight sRGB {c}, got {ui_c}"
        );
    }

    #[test]
    fn run_animates_kind_9_running_bands_on_figure_materials() {
        use std::time::Duration;

        use bevy::asset::AssetApp;

        // docs/re/drawing.md, "The models' effects" (`0x6F1B30`, `0x4068B9`): hero choice figures
        // animate kind-9 running bands by real time `t` on their `FigureMaterial`.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<StandardMaterial>()
            .init_asset::<crate::models::ModelMaterial>()
            .init_asset::<ApartMaterial>()
            .init_asset::<FigureMaterial>()
            .init_resource::<Materials>()
            .init_resource::<crate::models::Converted>()
            .init_resource::<EffectMaterials>()
            .init_resource::<Apart>()
            .add_systems(Update, run);

        let handle = app
            .world_mut()
            .resource_mut::<Assets<FigureMaterial>>()
            .add(FigureMaterial {
                base: StandardMaterial {
                    alpha_mode: AlphaMode::Add,
                    ..default()
                },
                extension: TwoLights::default(),
            });
        app.world_mut()
            .resource_mut::<Materials>()
            .track_figure_band(handle.id());

        app.world_mut()
            .resource_mut::<Time<bevy::time::Real>>()
            .advance_by(Duration::from_millis(256));
        app.update();

        let actual = app
            .world()
            .resource::<Assets<FigureMaterial>>()
            .get(&handle)
            .expect("FigureMaterial")
            .base
            .uv_transform;
        assert_eq!(actual, Affine2::from_translation(running_bands(256)));
    }

    #[test]
    fn table_inherits_derived_effects_up_to_catalogue_limit() {
        let base = Item {
            slot: 3111,
            kind: 0,
            class: 0,
            subclass: 0x10,
            name: "SERAWINGS01.GRN".to_owned(),
            texture: 0,
            sprite: 0,
            byte_03: 0,
            words_08: [0; 2],
            words_14: [0; 8],
            bytes_34: [0; 3],
            byte_57: 0,
            words_58: [0, 0, 0, 194 << 16, 0, u32::from(MULTITEX) << 16, 0, 0, 0, 0],
        };
        let derived = |id| Weapon {
            id,
            parent: 3111,
            name: String::new(),
            floats_00: [0.0; 5],
            bytes_14: [0; 4],
            float_18: 0.0,
            bytes_1c: [0; 8],
            words_84: Vec::new(),
        };
        let texture = "textures/texture/00194-fx_multitex01.ktx2";
        let table = Table::new(
            &[base],
            &[
                derived(12_000),
                derived(opensacred_rules::drops::TABLE - 1),
                derived(opensacred_rules::drops::TABLE),
            ],
            &[(194, texture.to_owned())].into(),
        );
        assert_eq!(table.of(12_000), Some((MULTITEX, texture)));
        assert_eq!(
            table.of(opensacred_rules::drops::TABLE - 1),
            Some((MULTITEX, texture))
        );
        assert_eq!(table.of(opensacred_rules::drops::TABLE), None);
    }
}
