// The fragment stage of the game's extensions of Bevy's own material (`models::ModelMaterial`,
// `blended::Sorted`, `fx::Effect`): its colour encoded for the frame, which holds sRGB values
// (`srgb::Frame`). A model's second pass (`models::Pass::Fringe`) keeps the translucent texels
// that the original's alpha test keeps (`FRINGE`). A model's fragment (`NEAREST`) takes only the
// samples over which no model's texel lies nearer (`nearest.wesl`), and is lit by the fixed
// function's sum per pixel in the frame's values rather than Bevy's physically based light
// (`FIXED_LIGHT`, docs/re/drawing.md, "The models' light"; docs/decisions/drawing.md, "Models'
// light per pixel"), in the world's colour at its place, which the
// night's pass then leaves by the frame's alpha (`LEAVES_NIGHT`; docs/decisions/drawing.md,
// "Night as a pass over the frame"); its other passes lay its
// effect under its texels
// (`EFFECT`, `HOLOGRAM`) or draw it in the water form's look or a vision's (`WATER`, `VISION`).
// A particle's texel (`fx::Effect`, `PARTICLES`) is encoded and then multiplied by its vertices'
// colour, which holds the frame's values, before its alpha premultiplies an added one, and a
// system's added and laid layers drawn as one mesh are premultiplied each by its own (`MIXED`); one of list 4 (`LIST_4`, `fx::over_all`) takes the samples over which no model's
// texel lies nearer than its true point. A blended particle or model's pass that the untinted
// cameras draw is drawn by the one of what lies behind the veil where it lies behind the faded
// sprites, by the other where it does not (`VEIL_SPLIT`, `veil::Behind`, #3851, #3856, #4080); a
// lamp's glow is dimmed by them (`VEILED`, #3889). A model drawn apart from the world by a camera of its own, whose frame takes linear
// light (`model_effects::ApartMaterial`, `LINEAR`), keeps its colour linear, its effect laid
// under it in sRGB values all the same, and one with no effect is laid by its alpha in those
// values (`LAID`); a figure of the choice of the hero is lit by the
// figures' own two lights in the frame's values (`model_effects::FigureMaterial`,
// `FIGURE_LIGHT`, #3726).
//
// Bevy's own fragment stage (`bevy_pbr::render::pbr`, MIT OR Apache-2.0) but for the encoding,
// without the meshlets, the decals and the order-independent transparency, which the game does
// not use.

import bevy_pbr::render::{
    forward_io::VertexOutput,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
};
import package::post::encode;
@if(LINEAR || VISION || FIXED_LIGHT)
import bevy_render::color_operations::{linear_to_srgb, srgb_to_linear};
@if(FIXED_LIGHT)
import bevy_pbr::render::{mesh_functions, mesh_view_bindings::lights};
@if(NEAREST && DEPTH_PREPASS)
import bevy_pbr::render::mesh_view_bindings::depth_prepass_texture;
@if(NEAREST && NORMAL_PREPASS)
import bevy_pbr::render::mesh_view_bindings::normal_prepass_texture;
@if(VEILED)
import bevy_pbr::render::mesh_view_bindings::view;
@if(VEILED)
import package::veil;
import package::slots;
@if(NEAREST && (DEPTH_PREPASS || NORMAL_PREPASS))
import package::nearest;

/// The alpha of a model's opaque texels, which its first pass draws (`models::OPAQUE`).
const OPAQUE: f32 = 254.5 / 255.0;
/// The original's alpha test of a model's texels, which drops those of alpha 64 or less
/// (`models::CUTOFF`).
const CUTOFF: f32 = 64.5 / 255.0;

/// The device's default material's specular power (`models::Specular`).
const SPECULAR_POWER: f32 = 30.0;
/// The world's ambient light, of which a model takes its share `s` (docs/re/drawing.md, "The
/// models' light"): 0.7 times the world's colour at its place.
const AMBIENT: f32 = 0.7;
/// Every effect's light's range and its quadratic attenuation, in the models' units (`0x642B90`,
/// `fx_lights`).
const EFFECT_RANGE: f32 = 200.0;
const EFFECT_QUADRATIC: f32 = 0.000125;
/// How much nearer the camera a particle of list 4 is laid than its true point
/// (`statics::LIST_4_FORWARD`, `fx::Quads::ahead`).
const LIST_4_FORWARD: f32 = 1000.0;

/// Each model's light by its mesh's tag (`models::Anchors`): its ambient share `s` of the world's
/// colour in `x`, 0.8 for an object and 0.3 for a creature, pulsing under the cursor (`hover`;
/// #1460, #3108), and the world's colour at its place `g` in `yzw`, white by day.
@if(FIXED_LIGHT && !SIXTEEN_BYTE_ALIGNMENT)
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var<storage, read> slot_lights: array<vec4<f32>>;
/// The effects' lights that shine (`fx_lights`, at most 7), two entries each: its place in the
/// world with the reciprocal of the models' scale, then its colour, a colour of 0 shining none.
@if(FIXED_LIGHT && !SIXTEEN_BYTE_ALIGNMENT)
@group(constants::MATERIAL_BIND_GROUP) @binding(109) var<storage, read> effect_lights: array<vec4<f32>>;
/// The two of them in the WebGL build, the third table and the fourth (`models::Anchors`).
@if(FIXED_LIGHT && SIXTEEN_BYTE_ALIGNMENT)
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var records: texture_2d<f32>;

/// The light of the model of `slot`.
@if(FIXED_LIGHT && SIXTEEN_BYTE_ALIGNMENT)
fn slot_light(slot: u32) -> vec4<f32> {
    return textureLoad(records, slots::at(slot, 2u), 0);
}
@if(FIXED_LIGHT && !SIXTEEN_BYTE_ALIGNMENT)
fn slot_light(slot: u32) -> vec4<f32> {
    return slot_lights[slot];
}

/// The entry `slot` of the effects' lights.
@if(FIXED_LIGHT && SIXTEEN_BYTE_ALIGNMENT)
fn effect_light(slot: u32) -> vec4<f32> {
    return textureLoad(records, slots::at(slot, 3u), 0);
}
@if(FIXED_LIGHT && !SIXTEEN_BYTE_ALIGNMENT)
fn effect_light(slot: u32) -> vec4<f32> {
    return effect_lights[slot];
}
/// The effects' lights at most (`models::EFFECT_LIGHTS`).
const EFFECT_LIGHTS: u32 = 7u;

/// The choice's figures' two lights (`0x6F1250`; docs/re/drawing.md, "The models drawn apart"):
/// the directions toward them in the figures' scene, whose `(x, y, z)` is the client's `(x, z, y)`,
/// the first's `(1, −1, 2)/√6` and the second's `(0, 1, 1)/√2` there; their colours; and the
/// first's ambient, 0.1 of its colour, times the material's 0.7.
const FIGURE_FIRST: vec3<f32> = vec3<f32>(0.40824829, 0.81649658, -0.40824829);
const FIGURE_FIRST_COLOUR: vec3<f32> = vec3<f32>(0.6, 0.9, 1.0);
const FIGURE_AMBIENT: f32 = 0.07;
const FIGURE_SECOND: vec3<f32> = vec3<f32>(0.0, 0.70710678, 0.70710678);
const FIGURE_SECOND_COLOUR: vec3<f32> = vec3<f32>(0.65, 0.8, 1.0);
/// The share of the second light that a figure takes, in `x`: 1 under the cursor or chosen, else
/// 0 (`model_effects::TwoLights`).
@if(FIGURE_LIGHT)
@group(constants::MATERIAL_BIND_GROUP) @binding(110) var<uniform> figure_second: vec4<f32>;

/// The effect's texture and the glow's under a model's texels, their offsets and the glow's share
/// of its colour, in `x` (`models::Pass::Effect`, `model_effects`; #1834, #1848); in the effect's
/// place, the texture of the water form's look or of a vision's (`models::Pass::Water`,
/// `models::Pass::Vision`).
@if(EFFECT || WATER || VISION)
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var effect_texture: texture_2d<f32>;
@if(EFFECT || WATER || VISION)
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var effect_sampler: sampler;
@if(EFFECT)
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var glow_texture: texture_2d<f32>;
@if(EFFECT)
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var glow_sampler: sampler;
@if(EFFECT)
@group(constants::MATERIAL_BIND_GROUP) @binding(107) var<uniform> effect_offsets: vec4<f32>;
@if(EFFECT)
@group(constants::MATERIAL_BIND_GROUP) @binding(108) var<uniform> effect_glows: vec4<f32>;

/// The veil over the effects that the untinted camera draws (`veil::VEIL`, #3851): at each of its
/// texels, over the world camera's area, the place toward the camera of the nearest faded texel of
/// a fading sprite there in its red (`veil::toward`) and the product of what such texels let
/// through in its alpha.
@if(VEILED)
@group(constants::MATERIAL_BIND_GROUP) @binding(111) var veil_texture: texture_2d<f32>;

/// How much further back than the veil's nearest faded texel a particle's fragment lies before
/// that texel dims it, in world units: a particle at the faded texel's own place is not before it.
const VEIL_SLACK: f32 = 1.0;

/// The veil's texel at a fragment's `position`, by its share of the screen.
@if(VEILED)
fn veil_at(position: vec4<f32>) -> vec4<f32> {
    let share = (position.xy - view.main_pass_viewport.xy) / view.main_pass_viewport.zw;
    let size = vec2<f32>(textureDimensions(veil_texture));
    let at = vec2<i32>(clamp(share * size, vec2(0.0), size - 1.0));
    return textureLoad(veil_texture, at, 0);
}

/// Whether a fragment at `position` lies behind the veil's nearest faded texel there, `texel`.
@if(VEILED)
fn behind(position: vec4<f32>, texel: vec4<f32>) -> bool {
    return veil::toward(position.z) < texel.r - VEIL_SLACK;
}

/// What the faded sprites before a fragment at `position` let through of it: the veil's product
/// where the fragment lies behind the veil's nearest texel there, else all of it.
@if(VEILED && !VEIL_SPLIT)
fn let_through(position: vec4<f32>) -> f32 {
    let texel = veil_at(position);
    return select(1.0, texel.a, behind(position, texel));
}

/// The fragment's colour and, for a model's, the samples it takes.
struct Output {
    @location(0) color: vec4<f32>,
    @if(NEAREST && DEPTH_PREPASS)
    @builtin(sample_mask) samples: u32,
}

/// The samples of the pixel at `position` over which no model's texel lies nearer than the point
/// `world` of this one, as a mask: the prepass holds the nearest model's depth over each sample
/// (`prepass.wesl`). The point is the pixel's centre; its depth over the samples may differ from
/// it by half its change across the pixel.
@if(NEAREST && DEPTH_PREPASS)
fn nearest_samples(position: vec2<f32>, world: vec3<f32>) -> u32 {
    let own = nearest::depth(world);
    let slack = 0.5 * fwidth(own) + nearest::tolerance();
    let pixel = vec2<i32>(position);
@if(MULTISAMPLED) {
    var samples = 0u;
    for (var i = 0u; i < textureNumSamples(depth_prepass_texture); i ++) {
        if !nearest::nearer(textureLoad(depth_prepass_texture, pixel, i32(i)), own, slack) {
            samples |= 1u << i;
        }
    }
    return samples;
}
@else {
    if nearest::nearer(textureLoad(depth_prepass_texture, pixel, 0), own, slack) {
        return 0u;
    }
    return 0xFFFFFFFFu;
}
}

/// Whether a model's texel lies nearer than the point `world` over the pixel at `position`, in the
/// WebGL build, which keeps the prepass's depth in the normals' texture (`nearest::packed`).
@if(NEAREST && NORMAL_PREPASS)
fn hidden(position: vec2<f32>, world: vec3<f32>) -> bool {
    let own = nearest::depth(world);
    let slack = 0.5 * fwidth(own) + nearest::tolerance();
    let texel = textureLoad(normal_prepass_texture, vec2<i32>(position), 0);
    return nearest::nearer(nearest::unpacked(texel), own, slack);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> Output {
    var out: Output;
@if(NEAREST && NORMAL_PREPASS) {
    var point = in.world_position.xyz;
@if(LIST_4) {
    point = nearest::further(point, LIST_4_FORWARD);
}
    let behind_a_model = hidden(in.position.xy, point);
}
@if(NEAREST && DEPTH_PREPASS) {
    var world = in.world_position.xyz;
@if(LIST_4) {
    world = nearest::further(world, LIST_4_FORWARD);
}
    // Zero coverage in `@builtin(sample_mask)` drops every sample without an early `discard`
    // (`OpKill` in Naga's SPIR-V backend) before `pbr_input_from_standard_material`'s implicit-LOD
    // texture sampling, while keeping `nearest_samples`'s `fwidth` in uniform control flow.
    out.samples = nearest_samples(in.position.xy, world);
}
    var input = in;
@if(PARTICLES && VERTEX_COLORS) {
    // A particle's vertices' colour is taken apart from its texel, which it multiplies in the
    // frame's values below.
    input.color = vec4<f32>(1.0);
}
    var pbr_input = pbr_input_from_standard_material(input, is_front);
@if(NEAREST && NORMAL_PREPASS) {
    if behind_a_model {
        discard;
    }
}
@if(HOLOGRAM) {
    // The kind 8's texture is added whole, whatever its alpha (`ONE`, `ONE`).
    pbr_input.material.base_color.a = 1.0;
}
@if(WATER) {
    // The water form's look (`models::Pass::Water`, `0x40BD70`): the texture taken by the
    // model's own normal, in the model's frame, its x and its y the texture's coordinates, as the
    // original hands its vertices' normals to the device as their texture's; white, its alpha
    // tested as a model's texels are.
    let world_from_local = mesh_functions::get_world_from_local(in.instance_index);
    let turn = mat3x3<f32>(
        normalize(world_from_local[0].xyz),
        normalize(world_from_local[1].xyz),
        normalize(world_from_local[2].xyz),
    );
    let local = transpose(turn) * normalize(in.world_normal);
    // glTF's frame is the model's turned by −90° about x: the model's y is its −z.
    let texel = textureSample(effect_texture, effect_sampler, vec2<f32>(local.x, -local.z));
    if texel.a < CUTOFF {
        discard;
    }
    pbr_input.material.base_color = texel;
}
@if(VISION) {
    // A vision's look (`models::Pass::Vision`, `0x40C320`, #2519): the model's texel times its
    // grey, its alpha tested, then times twice the vision's texture taken by the model's own
    // normal as the water form's, in the frame's sRGB values as the original's stages modulate
    // them (`MODULATE`, `MODULATE2X`), added whole to the frame and unlit.
    let world_from_local = mesh_functions::get_world_from_local(in.instance_index);
    let turn = mat3x3<f32>(
        normalize(world_from_local[0].xyz),
        normalize(world_from_local[1].xyz),
        normalize(world_from_local[2].xyz),
    );
    let local = transpose(turn) * normalize(in.world_normal);
    let pattern = textureSample(effect_texture, effect_sampler, vec2<f32>(local.x, -local.z));
    let texel = pbr_input.material.base_color;
    if texel.a < CUTOFF {
        discard;
    }
    let added = min(2.0 * linear_to_srgb(texel.rgb) * linear_to_srgb(pattern.rgb), vec3(1.0));
    pbr_input.material.base_color = vec4<f32>(srgb_to_linear(added), 1.0);
}
    // The texture's alpha, over a model's effect, before an opaque pass makes it whole.
    let over = pbr_input.material.base_color.a;
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color
    );
@if(FRINGE) {
    let alpha = pbr_input.material.base_color.a;
    if alpha >= OPAQUE || alpha < CUTOFF {
        discard;
    }
}
@if(FIGURE_ALPHA_TEST) {
    if pbr_input.material.base_color.a < CUTOFF {
        discard;
    }
}
    if (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
@if(FIXED_LIGHT) {
    // The fixed function's light of the model (docs/re/drawing.md, "The models' light"): the
    // world's ambient share `0.7·s` and the sun's diffuse `max(n·l, 0)`, both in the world's
    // colour `g` at its place, and each effect's light's diffuse in its colour, falling by
    // `1 / (1 + 0.000125 d²)` within 200 of its own place (`0x642B90`); each channel held at 1,
    // times the texel in the frame's sRGB values, as the device modulates them. Where the draw
    // turns the specular on (`models::Specular`, `SPECULARENABLE`), the Blinn-Phong term of the
    // default material's power 30 in each light's colour is added after the texture. The normal is
    // the vertices' own, unflipped, as the device takes it; the sun is the world's directional
    // light, its direction the original's.
        let slot = slot_light(mesh_functions::get_tag(in.instance_index));
        let g = slot.yzw;
        let n = normalize(in.world_normal);
        let sun = lights.directional_lights[0].direction_to_light;
        var light = g * (AMBIENT * slot.x + max(dot(n, sun), 0.0));
        var highlight = vec3<f32>(0.0);
@if(SPECULAR) {
        highlight = g * pow(max(dot(n, normalize(sun + pbr_input.V)), 0.0), SPECULAR_POWER);
}
        for (var i = 0u; i < EFFECT_LIGHTS; i++) {
            let place = effect_light(2u * i);
            let colour = effect_light(2u * i + 1u).rgb;
            let to = place.xyz - in.world_position.xyz;
            let reach = length(to);
            let d = reach * place.w;
            if d < EFFECT_RANGE && any(colour > vec3<f32>(0.0)) && reach > 0.0 {
                let l = to / reach;
                let fall = 1.0 / (1.0 + EFFECT_QUADRATIC * d * d);
                light += colour * max(dot(n, l), 0.0) * fall;
@if(SPECULAR) {
                let lit = pow(max(dot(n, normalize(l + pbr_input.V)), 0.0), SPECULAR_POWER);
                highlight += colour * lit * fall;
}
            }
        }
        let texel = linear_to_srgb(pbr_input.material.base_color.rgb);
        let frame = min(texel * min(light, vec3<f32>(1.0)) + highlight, vec3<f32>(1.0));
        out.color = vec4<f32>(srgb_to_linear(frame), pbr_input.material.base_color.a);
}
@else {
@if(FIGURE_LIGHT) {
    // The choice's figures' two lights (`0x6F1B30`, #3726): the first's ambient and diffuse, the
    // second's diffuse at the figure's share, summed and held at 1 in each channel, times the
    // texel in the frame's sRGB values, with no specular, as the device lights them.
        let n = normalize(in.world_normal);
        let first = FIGURE_FIRST_COLOUR * (FIGURE_AMBIENT + max(dot(n, FIGURE_FIRST), 0.0));
        let second = FIGURE_SECOND_COLOUR * figure_second.x * max(dot(n, FIGURE_SECOND), 0.0);
        let texel = linear_to_srgb(pbr_input.material.base_color.rgb);
        let frame = texel * min(first + second, vec3<f32>(1.0));
        out.color = vec4<f32>(srgb_to_linear(frame), pbr_input.material.base_color.a);
}
@else {
        out.color = apply_pbr_lighting(pbr_input);
}
}
    } else {
        out.color = pbr_input.material.base_color;
    }
@if(PARTICLES) {
    // A particle's texel in the frame's values times its vertices' colour, which holds them,
    // as the original's device modulates the two (`MODULATE`; docs/re/effects.md, "Drawing and
    // blending", #4148), then times its alpha where Bevy's last steps premultiply an added one:
    // the product laid or added as it is, as the device blends its particles (`SRCALPHA` with
    // `INVSRCALPHA` or `ONE`, `fx::Particles`); one added whole takes no alpha (`ONE`, `ONE`).
    var frame = encode(out.color);
@if(VERTEX_COLORS) {
    frame *= in.color;
}
@if(WHOLE) {
    frame = vec4<f32>(frame.rgb, 1.0);
}
    out.color = main_pass_post_lighting_processing(pbr_input, frame);
@if(MIXED) {
    // A system's added and laid layers in one mesh, in their particles' slots' order, as the
    // original switches the blend at each change of layer (`0x761B00`, `fx::mixed_material`),
    // premultiplied: a particle's colour times its alpha, an added one's (its alpha negative)
    // taking nothing of the frame away, a laid one's covering it by its alpha.
    let alpha = abs(out.color.a);
    out.color = vec4<f32>(out.color.rgb * alpha, select(alpha, 0.0, out.color.a < 0.0));
}
}
@else {
@if(LINEAR) {
@if(LAID) {
    // An item of the interface rendered into a linear-light `Rgba8UnormSrgb` picture
    // (`model_effects::Making::laid`), premultiplied in linear space so `figures.wesl` recovers
    // straight sRGB colour `C` via `linear_to_srgb(texel.rgb / texel.a)` and UI blending
    // (`SRCALPHA`, `INVSRCALPHA`) yields `a * C + (1 - a) * B` (`0x40E9C0`, `0x40EFD9`;
    // docs/re/drawing.md, "The models' light").
    let alpha = out.color.a;
    out.color = vec4<f32>(out.color.rgb * alpha, alpha);
}
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
}
@else {
    out.color = encode(main_pass_post_lighting_processing(pbr_input, out.color));
}
}
// Under the texture the effect's colour, the glow's added to it, both unlit, each moved by its
// offsets, laid in the frame's sRGB values as the original's passes blend them (`0x406510`).
@if(EFFECT) {
    let effect = encode(textureSample(effect_texture, effect_sampler, in.uv + effect_offsets.xy));
    let glow = encode(textureSample(glow_texture, glow_sampler, in.uv + effect_offsets.zw));
    let under = min(effect.rgb + glow.rgb * effect_glows.x, vec3(1.0));
@if(HOLOGRAM) {
    // The kind 8's: the effect blended at half its alpha, the texture added over it, laid as one
    // premultiplied colour (`models::Pass::Hologram`).
    let half = effect.a * 0.5;
    out.color = vec4(min(effect.rgb * half + out.color.rgb, vec3(1.0)), half);
}
@else {
@if(LINEAR) {
    out.color = vec4(srgb_to_linear(mix(under, linear_to_srgb(out.color.rgb), over)), 1.0);
}
@else {
    out.color = vec4(mix(under, out.color.rgb, over), 1.0);
}
}
}
// Drawn over the night by the untinted cameras, blended, a particle or a model's pass lies
// behind the faded sprites or not: the camera of what lies behind them draws it whole where it
// does, the frame's copy then laid back over it by what they let through (`veil::Behind`,
// #4080), and the other camera where it does not, as the original blends each sprite drawn
// after it over it by its alpha (`veil`, #3851, #3856).
@if(VEIL_SPLIT) {
    if behind(in.position, veil_at(in.position)) != veil::draws_behind() {
        discard;
    }
}
// Drawn among the sprites, blended, a lamp's glow is dimmed by the faded sprites before it
// (`blended::Veiled`, #3889): a premultiplied colour whole, else its alpha.
@if(VEILED && !VEIL_SPLIT) {
    let through = let_through(in.position);
@if(PREMULTIPLY_ALPHA) {
    out.color *= through;
}
@else {
    out.color.a *= through;
}
}
// A lit model took the world's colour at its place in its light (`daynight`, #3693): the night's
// pass leaves its pixel untouched (`0.0`); for kinds 1 to 4 (`EFFECT`), the effect and glow
// passes laid under the lit main pass are unlit too (`0x406510`), so every pixel leaves the night
// pass untouched regardless of `over`.
@if(LEAVES_NIGHT) {
    if (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        out.color.a = 0.0;
    }
}
    return out;
}
