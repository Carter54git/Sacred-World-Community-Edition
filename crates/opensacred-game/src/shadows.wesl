// The models' shadows' shader (`shadows::ShadowMaterial`): a model's mesh flattened onto the
// plane at its root's height along the original's light (`cGranny::renderShadow`, `0x406FF0`),
// writing its coverage into the per-view shadow coverage buffer (`Rg8Unorm`, `Max`-blended, dry
// in red and sunk in green) for `shadow_composite.wesl` to darken every pixel at most once
// (docs/re/drawing.md, "The models' shadows"; docs/decisions/drawing.md, "Models' shadows by
// coverage, not stencil"), its edges soft by the mask of the shadows blurred about the pixel
// (#2624; "The models' shadows' soft edges"), whose copies the same vertex stage flattens and
// `mask` draws, the nearest's caster's number kept where they overlap, so that a shadow's edge is
// blurred by its own silhouette and those of the shadows in front of or at its plane alone
// (#2722, #2737, #5905), over a level of the mask at close zooms (`shadow_levels.wesl`, #2739).
//
// The vertex stage is Bevy's own (`bevy_pbr::render::mesh`, MIT OR Apache-2.0) but for the
// flattening, as the models' is (`models.wesl`).

import bevy_pbr::render::{
    mesh_bindings::mesh,
    mesh_functions,
    mesh_view_bindings::view,
    skinning,
    morph::morph_position,
    forward_io::{Vertex, UncompressedVertex, decompress_vertex},
    view_transformations::position_world_to_clip,
};
import package::order;
import package::slots;

/// Each model's anchor (`models::Anchors`), by the mesh's tag, as the models' shader takes it.
@if(!SIXTEEN_BYTE_ALIGNMENT)
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> anchors: array<vec4<f32>>;
/// Each model's root (`shadows::Grounds`), by the mesh's tag: the plane of its shadow is at its
/// height, as the original's is at the object's (`+0xF0`).
@if(!SIXTEEN_BYTE_ALIGNMENT)
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<storage, read> grounds: array<vec4<f32>>;
/// Each model's floor (`models::Anchors`), by the mesh's tag, as the models' shader takes it: for
/// a model under a liquid's surface, how far back its place lies, third.
@if(!SIXTEEN_BYTE_ALIGNMENT)
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<storage, read> floors: array<vec4<f32>>;
/// The anchors and the floors in the WebGL build, a table each (`models::Anchors`).
@if(SIXTEEN_BYTE_ALIGNMENT)
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var records: texture_2d<f32>;
/// The roots in the WebGL build.
@if(SIXTEEN_BYTE_ALIGNMENT)
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var roots: texture_2d<f32>;

/// The anchor of the model of `slot`.
@if(SIXTEEN_BYTE_ALIGNMENT)
fn anchor_of(slot: u32) -> vec4<f32> {
    return textureLoad(records, slots::at(slot, 0u), 0);
}
@if(!SIXTEEN_BYTE_ALIGNMENT)
fn anchor_of(slot: u32) -> vec4<f32> {
    return anchors[slot];
}

/// The floor of the model of `slot`.
@if(SIXTEEN_BYTE_ALIGNMENT)
fn floor_of(slot: u32) -> vec4<f32> {
    return textureLoad(records, slots::at(slot, 1u), 0);
}
@if(!SIXTEEN_BYTE_ALIGNMENT)
fn floor_of(slot: u32) -> vec4<f32> {
    return floors[slot];
}

/// The root of the model of `slot`.
@if(SIXTEEN_BYTE_ALIGNMENT)
fn ground_of(slot: u32) -> vec4<f32> {
    return textureLoad(roots, slots::at(slot, 0u), 0);
}
@if(!SIXTEEN_BYTE_ALIGNMENT)
fn ground_of(slot: u32) -> vec4<f32> {
    return grounds[slot];
}
/// Where any model's shadow lies (`shadows::ShadowMask`), the size of the view: its red whole
/// there and none elsewhere, its green and blue the nearest shadow's caster's number.
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var shadow_mask: texture_2d<f32>;
/// A level of the mask (`shadow_levels.wesl`, #2739), the one that `soft` names: each texel a
/// block of the mask's pixels two to the level across, the two casters that cover the most of it
/// in its red and green and their shares of it, of [`WHOLE`], in its blue and alpha.
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var shadow_level: texture_2d<u32>;
/// Its x 1 for the soft edges, at the highest detail, 0 for the original's sharp ones (#2628);
/// its y the level of the mask that the blur reads, 0 for the mask's own pixels (#2739); its z 1
/// for a sunk model's shadow (`Layer::UnderLiquids`, green coverage channel) and 0 for a dry one
/// (`Layer::Shadows`, red coverage channel, #5905).
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var<uniform> soft: vec4<f32>;

/// How far a point moves along X on the plane per unit of its height above it: the original's
/// shadow takes a point `z` above it to `(x + z/2, y − z/2)` in its frame of the models, `x`
/// right on the screen and `y` toward the viewer (`shadows::tests`).
const LEAN_X: f32 = 0.036930;
/// How far along Z, the same way.
const LEAN_Z: f32 = -0.670176;
/// The part of its own depth that a model keeps (`models.wesl`).
const SQUEEZE: f32 = 0.01;
/// The part of its own depth that a model keeps on an upper storey's floor (`models.wesl`).
const ON_FLOOR_SQUEEZE: f32 = 0.002;
/// How far behind the plane the shadow lies, in units of the model's own depth: the model's
/// soles, on the plane, cover it, as the original draws a model over its shadow.
const BEHIND: f32 = 1.0;
/// The spread of a shadow's edge, in world units: the blur's standard deviation, a pixel and a
/// half at zoom 1 (1.2649 pixels a unit), so that the edge ramps over some four pixels, about as
/// the statics' stretched silhouettes do, and scales with the zoom as they do. `shadows.rs`
/// chooses the mask's level by the same (`shadows::SOFTNESS`).
const SOFTNESS: f32 = 1.2;
/// How far a shadow's vertices at its silhouette move out of it on the screen, in spreads, so that
/// the blurred edge beyond the silhouette is drawn too: two spreads, and some to spare. Out of
/// it is down the slope of the shadow's mask ([`covered`]) at the vertex, whatever the mesh's
/// normals: a flat, one-sided part (a blade, a wing) grows on both sides (#2630). The mask's
/// copies stay as they are.
const REACH: f32 = 2.5;
/// How far apart the mask is read about a vertex for its slope, in pixels.
const SLOPE_STEP: f32 = 1.5;
/// A whole block's share in a level of the mask (`shadow_levels.wesl`).
const WHOLE: f32 = 65535.0;
/// The most samples of the blur each way from a pixel.
const MOST_SAMPLES: i32 = 8;

struct Flattened {
    @builtin(position) position: vec4<f32>,
    /// The model's anchor.
    @location(0) @interpolate(flat) anchor: vec4<f32>,
    /// The height of the shadow's plane.
    @location(1) @interpolate(flat) ground: f32,
    /// The model's floor record (`floors[tag]`): upper-storey plane (`x`, `y`, `w > 0.5`) or
    /// sunk offset under a liquid's surface (`z`).
    @location(2) @interpolate(flat) storey: vec4<f32>,
    /// Its caster's number in the mask: the slot of its anchors, plus one.
    @location(3) @interpolate(flat) caster: u32,
};

struct Shade {
    @location(0) colour: vec4<f32>,
    @builtin(frag_depth) depth: f32,
};

/// A shadow, as [`covered`] tells its mask from the others': its caster's number in the mask, and
/// what places its plane (`plane_depth`).
struct Plane {
    caster: u32,
    anchor: vec4<f32>,
    ground: f32,
    storey: vec4<f32>,
};

/// The shadow that `in` draws, its caster's number as the mask holds it.
fn plane_of(in: Flattened) -> Plane {
    return Plane(in.caster & 0xFFFFu, in.anchor, in.ground, in.storey);
}

@if(MORPH_TARGETS)
fn morph_vertex(vertex_in: UncompressedVertex, instance_index: u32) -> UncompressedVertex {
    var vertex = vertex_in;
    let first_vertex = mesh[instance_index].first_vertex_index;
    let vertex_index = vertex.index - first_vertex;
    let morph_descriptor_index = mesh[instance_index].morph_descriptor_index;
    let weight_count = bevy_pbr::render::morph::layer_count(morph_descriptor_index);
    for (var i: u32 = 0u; i < weight_count; i ++) {
        let weight = bevy_pbr::render::morph::weight_at(i, morph_descriptor_index);
        if weight == 0.0 {
            continue;
        }
        vertex.position += weight * morph_position(vertex_index, i, morph_descriptor_index);
    }
    return vertex;
}

/// The point where the light through `world` meets the plane at height `ground`.
fn flatten(world: vec3<f32>, ground: f32) -> vec3<f32> {
    let height = world.y - ground;
    return vec3(world.x + LEAN_X * height, ground, world.z + LEAN_Z * height);
}

@vertex
fn vertex(vertex_no_morph: Vertex) -> Flattened {
    let uncompressed_vertex_no_morph = decompress_vertex(vertex_no_morph, vertex_no_morph.instance_index);
@if(MORPH_TARGETS)
    var vertex = morph_vertex(uncompressed_vertex_no_morph, vertex_no_morph.instance_index);
@else
    var vertex = uncompressed_vertex_no_morph;

@if(SKINNED)
    var world_from_local = skinning::skin_model(
        vertex.joint_indices,
        vertex.joint_weights,
        vertex_no_morph.instance_index
    );
@else
    var world_from_local = mesh_functions::get_world_from_local(vertex_no_morph.instance_index);

    let world = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(vertex.position, 1.0));
    let tag = mesh_functions::get_tag(vertex_no_morph.instance_index);
    var out: Flattened;
    out.ground = ground_of(tag).y;
    out.anchor = anchor_of(tag);
    out.storey = floor_of(tag);
    out.caster = tag + 1u;
    out.position = position_world_to_clip(flatten(world.xyz, out.ground));
@if(SOFT_EDGES)
    {
        out.position = outward(out.position, plane_of(out));
    }
    return out;
}

/// Pixels on the screen to a world unit: the projection is orthographic, as many across as up.
fn per_unit() -> f32 {
    return view.clip_from_view[1][1] * view.main_pass_viewport.w * 0.5;
}

/// The vertex at `clip` of the shadow `own` moved [`REACH`] spreads out of the silhouette, down
/// the slope of its mask ([`covered`]) about it, where the mask slopes: the vertices within a
/// shadow, where it is level, stay. The slope is that of the mask that its pixels blur, so that
/// the ramp beyond the silhouette is drawn wherever they draw one: over another's shadow behind
/// it, a chest's own under the chest that it falls on, too, where every shadow's mask is level
/// (#2737); and not into a shadow in front of it, under which it runs on whole.
fn outward(clip: vec4<f32>, own: Plane) -> vec4<f32> {
    if soft.x < 0.5 {
        return clip;
    }
    let ndc = clip.xy / clip.w;
    let at = vec2(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    let step = SLOPE_STEP / view.main_pass_viewport.zw;
    let slope = vec2(
        covered(at + vec2(step.x, 0.0), own) - covered(at - vec2(step.x, 0.0), own),
        covered(at + vec2(0.0, step.y), own) - covered(at - vec2(0.0, step.y), own),
    );
    let steep = length(slope);
    if steep < 0.05 {
        return clip;
    }
    // In pixels, down the screen; then in the clip space's units, up it.
    let away = -slope / steep * REACH * SOFTNESS * per_unit();
    return vec4(clip.xy + vec2(away.x, -away.y) * 2.0 / view.main_pass_viewport.zw * clip.w, clip.zw);
}

/// The depth no further back than which a shadow point at `world` of a caster standing on an
/// upper storey's floor lies, matching `models.wesl`'s `on_floor`: over the floor's opaque plane
/// and strictly behind the model's own soles (`own - BEHIND`).
fn on_floor(world: vec3<f32>, storey: vec4<f32>, own: f32) -> f32 {
    let back = view.world_from_view[2].xyz;
    let plane = world + back * ((storey.x - world.y) / back.y);
    let under = vec3(plane.x, 0.0, plane.z) - back * storey.y;
    return order::depth(vec4(under, 0.0), ON_FLOOR_SQUEEZE * own);
}

/// The depth of the plane at height `ground` at the screen pixel `pixel`; shadows disable depth
/// writes (`shadows::ShadowMaterial`) and merge coverage via `Rg8Unorm` `Max` blending instead of
/// the original's stencil (`0x643470`, state `0x10000`; docs/decisions/drawing.md, "Models'
/// shadows by coverage, not stencil").
/// The model's own depth of that point, as the models' shader takes it, squeezed, at the model's
/// place, `storey.z` units further back under a liquid's surface, and clamped no further back
/// than the upper storey's floor plane when `storey.w > 0.5` (`models.wesl`'s `on_floor`).
fn plane_depth(pixel: vec2<f32>, anchor: vec4<f32>, ground: f32, storey: vec4<f32>) -> f32 {
    let right = view.world_from_view[0].xyz;
    let up = view.world_from_view[1].xyz;
    let back = view.world_from_view[2].xyz;
    // The pixel's height in the view, in world units: the projection is orthographic.
    let ndc_y = 1.0 - 2.0 * (pixel.y - view.main_pass_viewport.y) / view.main_pass_viewport.w;
    let along = (ndc_y - view.clip_from_view[3][1]) / view.clip_from_view[1][1];
    // How far in front of the camera the row's lines of sight meet the plane: the camera's right
    // is level, so the column does not matter.
    let ahead = (view.world_position.y + up.y * along - ground) / back.y;
    let own = dot(view.world_position - anchor.xyz, back) - ahead;
    let place = vec4(vec3(anchor.x, 0.0, anchor.z) - back * storey.z, anchor.w);
    var depth = order::depth(place, SQUEEZE * (own - BEHIND));
    if storey.w > 0.5 {
        let ndc_x = 2.0 * (pixel.x - view.main_pass_viewport.x) / view.main_pass_viewport.z - 1.0;
        let across = (ndc_x - view.clip_from_view[3][0]) / view.clip_from_view[0][0];
        let world = view.world_position + right * across + up * along - back * ahead;
        depth = max(depth, on_floor(world, storey, own - BEHIND));
    }
    return depth;
}

/// The caster of the nearest shadow at the mask's pixel `texel`, 0 where none lies.
fn caster_of(texel: vec4<f32>) -> u32 {
    if texel.r < 0.5 {
        return 0u;
    }
    return u32(round(texel.g * 255.0)) | (u32(round(texel.b * 255.0)) << 8u);
}

/// Whether the shadow of `caster` at the screen pixel `pixel` is of the shadow `own`'s mask: one
/// for its own silhouette or a nearer or equal-depth shadow's (such as a mounted rider and horse,
/// #5905), none for a shadow strictly behind its plane, or for 0, none. `ours` is the precomputed
/// `plane_depth` of `own` at `pixel`.
fn counts(caster: u32, pixel: vec2<f32>, own: Plane, ours: f32) -> f32 {
    if caster == 0u {
        return 0.0;
    }
    if caster == own.caster {
        return 1.0;
    }
    let tag = caster - 1u;
    let theirs = plane_depth(pixel, anchor_of(tag), ground_of(tag).y, floor_of(tag));
    return select(0.0, 1.0, theirs >= ours);
}

/// The share of the mask at `at` that is the shadow `own`'s: its own silhouette, and those of the
/// shadows whose planes lie in front of its own, which it runs on under whole, as the mask's
/// nearest caster at each pixel tells ([`counts`]), weighed between the four pixels about `at` as
/// a linear sampler weighs them. Another's shadow behind it is not: a chest's own under the chest
/// that the shadow falls on, which the chest hides, or a further creature's on the ground, where
/// both darken; its edge stayed sharp within their silhouettes (#2722, #2737). Where the shadows
/// in front of it lie, it lies too or the mask cannot tell, and the edge stays whole there, as no
/// lighter ring shows about a nearer creature's shadow that it runs on under.
fn covered(at: vec2<f32>, own: Plane) -> f32 {
    let size = vec2<i32>(textureDimensions(shadow_mask));
    let pixel_pos = at * view.main_pass_viewport.zw + view.main_pass_viewport.xy;
    let place = at * vec2<f32>(size) - 0.5;
    let corner = vec2<i32>(floor(place));
    let part = place - floor(place);
    var share = 0.0;
    var has_ours = false;
    var ours = 0.0;
    for (var k = 0; k < 4; k++) {
        let offset = vec2(k & 1, k >> 1u);
        let across = select(1.0 - part.x, part.x, offset.x == 1);
        let down = select(1.0 - part.y, part.y, offset.y == 1);
        let weight = across * down;
        if weight <= 1e-6 {
            continue;
        }
        let pixel = clamp(corner + offset, vec2(0), size - 1);
        let caster = caster_of(textureLoad(shadow_mask, pixel, 0));
        if caster == 0u {
            continue;
        }
        if caster == own.caster {
            share += weight;
        } else {
            if !has_ours {
                ours = plane_depth(pixel_pos, own.anchor, own.ground, own.storey);
                has_ours = true;
            }
            share += weight * counts(caster, pixel_pos, own, ours);
        }
    }
    return share;
}

/// The share of the mask at `at` that is the shadow `own`'s, as [`covered`] tells it, over the
/// blocks of the mask's level `level` (`shadow_level`), the mask's own pixels the level 0:
/// weighed between the four blocks about `at`, each by the shares of it that its casters cover
/// and that count for `own` ([`counts`]).
fn covered_on(at: vec2<f32>, own: Plane, level: u32) -> f32 {
    if level == 0u {
        return covered(at, own);
    }
    let size = vec2<i32>(textureDimensions(shadow_level));
    let pixel_pos = at * view.main_pass_viewport.zw + view.main_pass_viewport.xy;
    let place = at * vec2<f32>(textureDimensions(shadow_mask)) / f32(1u << level) - 0.5;
    let corner = vec2<i32>(floor(place));
    let part = place - floor(place);
    var share = 0.0;
    var has_ours = false;
    var ours = 0.0;
    for (var k = 0; k < 4; k++) {
        let offset = vec2(k & 1, k >> 1u);
        let across = select(1.0 - part.x, part.x, offset.x == 1);
        let down = select(1.0 - part.y, part.y, offset.y == 1);
        let weight = across * down;
        if weight <= 1e-6 {
            continue;
        }
        let block = clamp(corner + offset, vec2(0), size - 1);
        let texel = textureLoad(shadow_level, block, 0);
        var mine = 0.0;
        if texel.x != 0u {
            if texel.x == own.caster {
                mine += f32(texel.z);
            } else {
                if !has_ours {
                    ours = plane_depth(pixel_pos, own.anchor, own.ground, own.storey);
                    has_ours = true;
                }
                mine += f32(texel.z) * counts(texel.x, pixel_pos, own, ours);
            }
        }
        if texel.y != 0u {
            if texel.y == own.caster {
                mine += f32(texel.w);
            } else {
                if !has_ours {
                    ours = plane_depth(pixel_pos, own.anchor, own.ground, own.storey);
                    has_ours = true;
                }
                mine += f32(texel.w) * counts(texel.y, pixel_pos, own, ours);
            }
        }
        share += weight * mine / WHOLE;
    }
    return share;
}

/// The share of the pixels about `pixel` that the shadow `own` covers: its mask ([`covered`])
/// blurred by a Gaussian of [`SOFTNESS`], sampled over a grid across two spreads each way, half a
/// spread apart, a pixel at least, so that no pixel of a thin part's mask (a blade a few pixels
/// wide) falls between the samples (#2630). It is a half on a straight edge and one a few pixels
/// within. Where half a spread is more than a pixel and a tenth, at close zooms on a large
/// screen, the samples lie on the mask's level that `soft` names (`shadows::level_for`), whose
/// blocks are as wide as that or wider, a block apart, so that each part of the mask falls in a
/// block that the samples weigh alike in every row: on the mask's own pixels, two of which a
/// sample takes in, a thin part one or two pixels high fell between samples in some rows and not
/// in the next, and its edge was striped across (#2739). The Gaussian is narrower by as much as
/// the blocks spread the mask, so that the edge is as wide as the pixels' would make it. A pixel
/// whose mask is whole two spreads away every way, the diagonals too, lies well within a shadow,
/// and the grid is spared; one near the edge, within or out, takes it whole.
fn coverage(pixel: vec2<f32>, own: Plane) -> f32 {
    let spread = SOFTNESS * per_unit();
    let texel = 1.0 / view.main_pass_viewport.zw;
    let at = (pixel - view.main_pass_viewport.xy) * texel;
    let step = max(0.5 * spread, 1.0);
    let level = u32(soft.y);
    var apart = step;
    var reach = 4;
    if level > 0u {
        apart = f32(1u << level);
        reach = min(i32(ceil(4.0 * step / apart)), MOST_SAMPLES);
    }
    let far = 2.0 * spread * texel;
    var inside = true;
    for (var i = -1; i <= 1 && inside; i++) {
        for (var j = -1; j <= 1; j++) {
            if covered_on(at + vec2(f32(i), f32(j)) * far, own, level) < 0.999 {
                inside = false;
                break;
            }
        }
    }
    if inside {
        return 1.0;
    }
    // A block's share spreads a part of the mask over the block, and the weighing between the
    // blocks about a sample over as much again: a variance of a quarter of the block's width
    // squared, which the mask's own pixels add too.
    let block = f32(1u << level);
    let variance = 4.0 * step * step + 0.25 * (1.0 - block * block);
    let inv_2var = -0.5 / variance;
    var sum = 0.0;
    var weights = 0.0;
    for (var i = -reach; i <= reach; i++) {
        let ox = f32(i) * apart;
        let wx = exp(inv_2var * ox * ox);
        for (var j = -reach; j <= reach; j++) {
            let oy = f32(j) * apart;
            let weight = wx * exp(inv_2var * oy * oy);
            sum += weight * covered_on(at + vec2(ox, oy) * texel, own, level);
            weights += weight;
        }
    }
    return sum / weights;
}

@fragment
fn fragment(in: Flattened) -> Shade {
    var out: Shade;
    // Half at the silhouette's edge, full a few pixels within, none a few pixels beyond, where the
    // vertices moved out of the silhouette still reach; sharp, as the original's, below the
    // highest detail. Dry shadows write red, sunk shadows write green, merged by `Max` blending
    // into the per-view coverage target (#5905).
    var share = 1.0;
    if soft.x > 0.5 {
        share = coverage(in.position.xy, plane_of(in));
    }
    let wet = soft.z > 0.5;
    out.colour = vec4(select(share, 0.0, wet), select(0.0, share, wet), 0.0, 0.0);
    out.depth = plane_depth(in.position.xy, in.anchor, in.ground, in.storey);
    return out;
}

/// The shadows' copies in the mask (`shadows::MaskMaterial`): wherever one lies, its red whole and
/// its caster's number in its green and blue, at the depth of its plane, which the depth test
/// keeps the nearest's of where they overlap.
@fragment
fn mask(in: Flattened) -> Shade {
    var out: Shade;
    let caster = in.caster & 0xFFFFu;
    out.colour = vec4(1.0, f32(caster & 0xFFu) / 255.0, f32(caster >> 8u) / 255.0, 1.0);
    out.depth = plane_depth(in.position.xy, in.anchor, in.ground, in.storey);
    return out;
}

/// Writes only the dry shadow's plane depth into `shadows::FRINGE_DEPTH` (`Depth32Float`) so
/// `sprites.wesl`'s `Pass::Fringe` can darken translucent sprite edges that lie behind a shadow
/// (#6198). Discards expanded soft-edge skirt fragments with zero `Rg8Unorm` coverage so a nearer
/// shadow's skirt cannot supply a nearer depth for a further shadow behind an intervening fringe.
@fragment
fn depth_only(in: Flattened) -> @builtin(frag_depth) f32 {
    if soft.x > 0.5 && coverage(in.position.xy, plane_of(in)) < 0.5 / 255.0 {
        discard;
    }
    return plane_depth(in.position.xy, in.anchor, in.ground, in.storey);
}
