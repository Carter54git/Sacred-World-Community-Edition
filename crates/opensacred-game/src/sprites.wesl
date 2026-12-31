// The static objects' shader (`statics::SpriteMaterial`): a sprite's quads in the plane of the
// screen at the depth of their cell, brought forward a little in the original's order of drawing,
// so that sprites at the same depth do not fight (docs/re/drawing.md; docs/decisions/drawing.md,
// "Sprites ordered through the depth buffer"), and placed on screen by the
// original's pixels, so that abutting sprites meet (`on_screen`). A sprite is drawn twice
// (docs/decisions/drawing.md, "Sprites' opaque and translucent texels apart"): its opaque texels
// through the depth buffer, then the others (`FRINGE`) blended by their alpha over what lies behind
// them, as the original blends them, a sprite's texels of alpha 64 or less dropped (`ALPHA_TEST`).
// The sprites standing on an upper storey's floor stay in front of its plane (`fragment_on_floor`).
// Those of a fading type fade about the points drawn before them, the hero's and the creatures'
// about it (`faded`), their texels near the alpha test's cutoff coming in from nothing
// (`FADE_IN`); the texels that the points fade go into the veil over the untinted effects as
// well (`VEIL`, `fragment_veil`, #3851). Where the screen
// shrinks the sprites, their pages' levels stand in for the image (`level_of`, #839).

import bevy_pbr::render::mesh_view_bindings::view;
import package::{order, post::post_process, veil};
import package::slots;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var atlas: texture_2d<f32>;
/// What the texels are multiplied by (`statics::SpriteMaterial::tint`): white, but for the
/// statics' shadows, which fade by night.
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<uniform> tint: vec4<f32>;
/// What the sprites of the fading types fade about (`statics::Fade`): the radius, the alpha at a
/// point, the count of the points and the deeper fade's `k`; then each point on the original's
/// screen with 1 where it has a first fading sprite, its place in the order and that sprite's
/// place, in their order of drawing (`fade_points`).
@if(!SIXTEEN_BYTE_ALIGNMENT)
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<storage, read> fade: array<vec4<f32>>;
/// The same in the WebGL build.
@if(SIXTEEN_BYTE_ALIGNMENT)
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var fades: texture_2d<f32>;

/// The entry `slot` of what the sprites fade about.
@if(SIXTEEN_BYTE_ALIGNMENT)
fn fade_of(slot: u32) -> vec4<f32> {
    return textureLoad(fades, slots::at(slot, 0u), 0);
}
@if(!SIXTEEN_BYTE_ALIGNMENT)
fn fade_of(slot: u32) -> vec4<f32> {
    return fade[slot];
}
/// Resolved per-pixel dry shadow coverage (`shadows::FRINGE_COVERAGE`, `Rg8Unorm`, dry in `.r`),
/// read by `Pass::Fringe` in `Layer::Objects` (`FRINGE_SHADOW`, #6198).
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var shadow_coverage: texture_2d<f32>;
/// Single-sampled `Depth32Float` depth of the nearest dry shadow (`shadows::FRINGE_DEPTH`, #6198).
@if(!SIXTEEN_BYTE_ALIGNMENT)
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var shadow_depth: texture_depth_2d;
/// The same in the WebGL build, whose shaders load no texel of a depth texture.
@if(SIXTEEN_BYTE_ALIGNMENT)
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var shadow_depth: texture_2d<f32>;
/// Frame UV and texel shift for animated miniatures (`statics::SpriteMaterial::frame_offset`):
/// `xy` shifts UVs by `(col * cell_w / atlas_w, row * cell_h / atlas_h)` and `zw` shifts source
/// texel bounds by `(col * cell_w, row * cell_h)`; zero for still sprites and miniatures.
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var<uniform> frame_offset: vec4<f32>;

struct Vertex {
    /// The vertex in the world, from its sprite's cell: unused here (`on_screen`).
    @location(0) position: vec3<f32>,
    @location(1) uv: vec2<f32>,
    /// The centre of the sprite's cell, at height 0 and its draw list's depth, and its place in
    /// the cell's chain.
    @location(2) anchor: vec4<f32>,
    /// The piece's texels in the atlas: its first column and row, and its last.
    @location(3) source: vec4<f32>,
    /// The vertex on the original's screen, in its pixels at zoom 1.
    @location(4) screen: vec2<f32>,
    /// 1 for a sprite of a type that fades about the points.
    @location(5) fades: f32,
    /// For a sprite standing on an upper storey's floor, the place of the floor's plane at the
    /// vertex's point, a little in front of it; the anchor for any other.
    @location(6) floor: vec4<f32>,
    /// Where the ground point under the floor's point lies in the cells of the floor's part, 0 to
    /// 1 along each axis inside them; −1 for a sprite on no floor.
    @location(7) footprint: vec2<f32>,
};

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) source: vec4<f32>,
    /// The point on the original's screen.
    @location(2) screen: vec2<f32>,
    /// 1 where the sprite is of a fading type.
    @location(3) @interpolate(flat) fades: f32,
    /// The depth of the floor's plane brought forward, which the sprite lies no further back
    /// than over the floor's part (`fragment_on_floor`); a plane, linear across the screen.
    @location(4) floor: f32,
    @location(5) footprint: vec2<f32>,
    /// The sprite's place in the order toward the camera (`order::toward`), which the points'
    /// places are tested against.
    @location(6) @interpolate(flat) order: f32,
};

/// What `fragment_on_floor` writes: the colour and the depth.
struct OnFloor {
    @location(0) colour: vec4<f32>,
    @builtin(frag_depth) depth: f32,
};

/// The alpha of the opaque texels, which the first pass draws: all of it, the atlases' 4 bits of
/// alpha at 15.
const OPAQUE: f32 = 254.5 / 255.0;
/// The original's alpha test, which drops a sprite's texels of alpha 64 or less: `ALPHAREF` 64,
/// `ALPHAFUNC` `GREATER` (`0x643190`). The miniatures are drawn without it.
const CUTOFF: f32 = 64.0 / 255.0;
/// The alpha above [`CUTOFF`] over which a texel that the fade brings near the cutoff comes in
/// from nothing, where the original's alpha test shows it at once at a quarter, so that the hole
/// about a point ends softly (docs/decisions/drawing.md, "Trees' fade hole's soft edge"): half the
/// cutoff, some 30 of the original's pixels at zoom 1 by the fade's slope (`statics::FADE_IN`).
const FADE_IN: f32 = 32.0 / 255.0;
/// The least alpha that the second pass blends.
const CLEAR: f32 = 0.5 / 255.0;
/// The models' shadow alpha (`shadow_composite.wesl`'s `DARKNESS`, 170 / 255;
/// `cGranny::renderShadow`, `0x406FF0`), applied to `Pass::Fringe` fragments that lie behind a dry
/// shadow (#6198).
const SHADOW_DARKNESS: f32 = 0.6666667;

/// Screen pixels at zoom 1 per world unit (`iso::PIXELS_PER_UNIT`): a cell's diagonal is 96 pixels.
const PIXELS_PER_UNIT: f32 = 1.2649111;

/// Where the vertex at `screen`, a point of the original's screen in its pixels at zoom 1, lies
/// in clip space. Taken from the screen's pixels rather than the vertex's world position: two
/// sprites whose edges meet at one pixel of the original then put their edges at one place, where
/// their world positions, worked out from their own cells, rounded apart and could leave a column
/// of pixels between them (#113). The camera's projection is orthographic and centred.
fn on_screen(screen: vec2<f32>) -> vec2<f32> {
    let right = view.world_from_view[0].xyz;
    let up = view.world_from_view[1].xyz;
    let back = view.world_from_view[2].xyz;
    // The point the camera looks at, on the original's screen, the same for every vertex.
    let looked_at = view.world_position - back * order::DISTANCE;
    let centre = vec2(dot(looked_at, right), -dot(looked_at, up)) * PIXELS_PER_UNIT;
    // World units right and up of that point, the view's x and y.
    let along = vec2(screen.x - centre.x, centre.y - screen.y) / PIXELS_PER_UNIT;
    return vec2(
        view.clip_from_view[0][0] * along.x + view.clip_from_view[3][0],
        view.clip_from_view[1][1] * along.y + view.clip_from_view[3][1],
    );
}

@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    var out: VertexOutput;
    // The depth of the anchor's place in the order, the same for every vertex of a sprite. The
    // mesh's world positions, from the sprite's cell, serve Bevy's culling and order alone.
    out.position = vec4(on_screen(vertex.screen), order::depth(vertex.anchor, 0.0), 1.0);
    out.uv = vertex.uv + frame_offset.xy;
    out.source = vertex.source + frame_offset.zwzw;
    out.screen = vertex.screen;
    out.floor = order::depth(vertex.floor, 0.0);
    out.footprint = vertex.footprint;
    out.fades = vertex.fades;
    out.order = order::toward(vertex.anchor, 0.0);
    return out;
}

/// The texel at `at` of the atlas's level `level`, held within the piece's texels there, its
/// colour weighted by its alpha; none where the alpha test drops it, as the original tests each
/// texel before it blends. A texel that the test keeps comes in from nothing over [`FADE_IN`]
/// above the cutoff, or over its own alpha's part above it where that is less, so that a texel at
/// its own alpha, unfaded, keeps it whole.
fn texel(at: vec2<i32>, source: vec4<i32>, alpha: f32, level: u32) -> vec4<f32> {
    let texel = textureLoad(atlas, clamp(at, source.xy, source.zw), level);
    // The vertices' alpha times the texel's, as the original's texture stage modulates them,
    // before its alpha test.
    var a = texel.a * alpha;
@if(ALPHA_TEST) {
    if a <= CUTOFF {
        return vec4(0.0);
    }
    a *= clamp((a - CUTOFF) / min(FADE_IN, texel.a - CUTOFF), 0.0, 1.0);
}
    return vec4(texel.rgb * a, a);
}

/// The atlas's level `level` at `uv`, filtered linearly between the piece's four nearest texels
/// (docs/decisions/drawing.md, "Linear filter at every zoom"), their colours weighted by their
/// alphas: a transparent texel, black in the atlases, adds nothing
/// to the colour of its neighbours, which a sampler's filtering darkened. Past the piece's edge the
/// atlas holds other pieces; its edge's texels stand in for them (docs/decisions/drawing.md,
/// "Statics' shadows within their atlas cells"). A page's sprites lie at multiples of its levels'
/// halvings (`statics::pack`), so that a piece's texels at a level are its texels shifted right by
/// the level.
fn filtered(uv: vec2<f32>, source: vec4<i32>, alpha: f32, level: u32) -> vec4<f32> {
    let at = uv * vec2<f32>(textureDimensions(atlas, level)) - 0.5;
    let corner = floor(at);
    let t = at - corner;
    let i = vec2<i32>(corner);
    let held = source >> vec4(level);
    let top = mix(
        texel(i, held, alpha, level),
        texel(i + vec2(1, 0), held, alpha, level),
        t.x,
    );
    let bottom = mix(
        texel(i + vec2(0, 1), held, alpha, level),
        texel(i + vec2(1, 1), held, alpha, level),
        t.x,
    );
    return mix(top, bottom, t.y);
}

/// The last level of the atlas in the WebGL build, whose shaders cannot ask it: a page's, whose
/// texels alone go through the alpha test (`statics::SpriteMaterial`), of
/// `opensacred_data::world::SPRITE_LEVELS`, and any other's one level.
@if(SIXTEEN_BYTE_ALIGNMENT && ALPHA_TEST)
const LAST_LEVEL: f32 = 3.0;
@if(SIXTEEN_BYTE_ALIGNMENT && !ALPHA_TEST)
const LAST_LEVEL: f32 = 0.0;

/// The level of the atlas, fractional, that the screen calls for at `uv`: the base 2 logarithm of
/// the texels that a pixel spans, from 0, the image, where a texel covers a pixel or more, to the
/// atlas's last level. The quads lie in the plane of the screen and the camera is orthographic, so
/// that a pixel spans as many texels down as across, as many over the whole screen (#839). A
/// miniature's atlas and the shadows' have one level alone.
fn level_of(uv: vec2<f32>) -> f32 {
    let across = abs(dpdx(uv.x)) * f32(textureDimensions(atlas).x);
@if(!SIXTEEN_BYTE_ALIGNMENT)
    let last = f32(textureNumLevels(atlas) - 1u);
@if(SIXTEEN_BYTE_ALIGNMENT)
    let last = LAST_LEVEL;
    return clamp(log2(max(across, 1.0)), 0.0, last);
}

/// The atlas at `uv` at the level `level` of [`level_of`]: its two nearest levels blended, so that
/// a change of level does not show as the zoom moves.
fn sampled(uv: vec2<f32>, source: vec4<i32>, alpha: f32, level: f32) -> vec4<f32> {
    let low = floor(level);
    let near = filtered(uv, source, alpha, u32(low));
    let t = level - low;
    if t <= 0.0 {
        return near;
    }
    return mix(near, filtered(uv, source, alpha, u32(low) + 1u), t);
}

/// The pixels of the box's edge over which a point's `k` fades out (`statics::FADE_EDGE`).
const FADE_EDGE: f32 = 64.0;

/// The alpha out of 1 of the point at `screen` of a fading sprite whose place lies at `place`
/// in the order (`order::toward`) (`0x62FF60`): the least of the points drawn before the sprite
/// whose radius holds it across and down, each `G·(1 − k) + (255 − G)·t` out of 255, `t` the
/// distance over the radius held at 1, `k` 0 up to the point's first fading sprite and the deeper
/// fade's after it, its part fading out over the box's outermost [`FADE_EDGE`] pixels; else 1.
/// Per point here, where the original gives each corner of its sprites' pieces of 64 pixels this
/// alpha and lets the rasterizer blend it between them; `k` at once where the original's rises
/// sprite by sprite; and the least where the original takes the last point's in the order, which
/// cuts the hole about an earlier point off along the later one's box (docs/decisions/drawing.md,
/// "Trees' fade per pixel", "Trees' deeper fade from the second on", "Trees' fade holes merged").
/// The same as `statics::TreeFade::about`.
fn faded(screen: vec2<f32>, place: f32) -> f32 {
    let radius = fade_of(0u).x;
    var alpha = 1.0;
    if radius <= 0.0 {
        return alpha;
    }
    let count = u32(fade_of(0u).z);
    for (var i = 0u; i < count; i ++) {
        let point = fade_of(1u + 3u * i);
        let offset = screen - point.xy;
        if abs(offset.x) >= radius || abs(offset.y) >= radius {
            continue;
        }
        // Drawn after the point: nearer than its place.
        if place <= order::toward(fade_of(2u + 3u * i), 0.0) {
            continue;
        }
        let deeper = point.z > 0.5 && place > order::toward(fade_of(3u + 3u * i), 0.0);
        let k = select(0.0, fade_of(0u).w, deeper);
        let t = min(length(offset) / radius, 1.0);
        let edge = clamp((radius - max(abs(offset.x), abs(offset.y))) / FADE_EDGE, 0.0, 1.0);
        alpha = min(alpha, (fade_of(0u).y * (1.0 - k * edge) + (255.0 - fade_of(0u).y) * t) / 255.0);
    }
    return alpha;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    return shade(in, in.position.z);
}

/// The fragment of a mesh some of whose sprites stand on an upper storey's floor
/// (`statics::Standing`): the original draws them after the floor, over it whole and without the
/// depth test, while the floor tests the depth in its plane (`0x62FF60`, docs/re/drawing.md,
/// "Depth"). Over the floor's part such a sprite lies no further back than the floor's plane,
/// brought forward a little in their order; elsewhere at its place, as any sprite.
@fragment
fn fragment_on_floor(in: VertexOutput) -> OnFloor {
    var out: OnFloor;
    let over = all(in.footprint >= vec2(0.0)) && all(in.footprint < vec2(1.0));
    out.depth = select(in.position.z, max(in.position.z, in.floor), over);
    out.colour = shade(in, out.depth);
    return out;
}

/// The veil's fragment (`statics::Pass::Veil`, `veil`): of a fading sprite's texel that a point
/// fades and the second pass draws translucent, its place toward the camera in its colour
/// (`veil::toward`; over an upper storey's floor the floor's plane's, as `fragment_on_floor`
/// lays it) and what it lets through, `1 − alpha`, in its alpha; none for any other texel, so that
/// the sprites' own translucent edges and the opaque texels, which hide what lies behind them
/// through the depth buffer, leave the veil as it is.
@fragment
fn fragment_veil(in: VertexOutput) -> @location(0) vec4<f32> {
    // Before any branch, as a derivative must be.
    let level = level_of(in.uv);
    let fade = select(1.0, faded(in.screen, in.order), in.fades > 0.5);
    if fade >= 1.0 {
        discard;
    }
    let alpha = sampled(in.uv, vec4<i32>(in.source), fade, level).a * tint.a;
    if alpha >= OPAQUE || alpha < CLEAR {
        discard;
    }
    let over = all(in.footprint >= vec2(0.0)) && all(in.footprint < vec2(1.0));
    let near = veil::toward(select(in.position.z, max(in.position.z, in.floor), over));
    return vec4(near, near, near, 1.0 - alpha);
}

/// Multiplicative darkening factor for a `Pass::Fringe` (`Layer::Objects`) fragment at `pixel`
/// and reversed-Z `depth` when a dry model shadow lies in front of it (`depth < shadow_depth`):
/// multiplying `out.rgb` by `1 - DARKNESS * share` matches applying the shadow after the fringe,
/// eliminating bright unshadowed hairlines along sprites' translucent edges (#6198).
@if(FRINGE_SHADOW)
fn shadow_factor(pixel: vec2<f32>, depth: f32) -> f32 {
    let size = vec2<i32>(textureDimensions(shadow_coverage));
    let coord = vec2<i32>(pixel);
    if any(coord < vec2(0)) || any(coord >= size) {
        return 1.0;
    }
    let share = textureLoad(shadow_coverage, coord, 0).r;
    if share <= 0.0 {
        return 1.0;
    }
    @if(SIXTEEN_BYTE_ALIGNMENT) {
    let shadow_z = textureLoad(shadow_depth, coord, 0).r;
    if depth >= shadow_z {
        return 1.0;
    }
}
@if(!SIXTEEN_BYTE_ALIGNMENT) {
    let shadow_z = textureLoad(shadow_depth, coord, 0);
    if depth >= shadow_z {
        return 1.0;
    }
}
    return 1.0 - SHADOW_DARKNESS * share;
}

/// The colour of a sprite's fragment, or none in the pass that leaves it to the other.
fn shade(in: VertexOutput, depth: f32) -> vec4<f32> {
    // Before any branch, as a derivative must be.
    let level = level_of(in.uv);
    let alpha = select(1.0, faded(in.screen, in.order), in.fades > 0.5);
    let weighted = sampled(in.uv, vec4<i32>(in.source), alpha, level);
    var colour = vec4(weighted.rgb / max(weighted.a, 0.0001), weighted.a) * tint;
@if(FRINGE) {
    if colour.a >= OPAQUE || colour.a < CLEAR {
        discard;
    }
}
@else {
    if colour.a < OPAQUE {
        discard;
    }
    colour.a = 1.0;
}
    var out = post_process(colour, in.position.xy);
@if(FRINGE_SHADOW) {
    out = vec4(out.rgb * shadow_factor(in.position.xy, depth), out.a);
}
    return out;
}
