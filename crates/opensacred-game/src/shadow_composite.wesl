// Composes the per-view shadow coverage buffer (`shadows::ShadowCoverage`) onto the frame once per
// pixel (`shadows`, #5905; docs/decisions/drawing.md, "Models' shadows by coverage, not stencil"):
// dry shadows in the shadows' layer (`blended::Layer::Shadows`, red channel) and sunk shadows
// under the liquids (`blended::Layer::UnderLiquids`, green channel).

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

/// The shadow's alpha: its texture's (`WEATHER_RAIN01.TGA`, black at 170 everywhere) times its
/// vertices' (opaque black), 170 / 255 (`cGranny::renderShadow`, `0x406FF0`).
const DARKNESS: f32 = 0.6666667;

/// The per-view shadow coverage (`Rg8Unorm`): dry shadows' coverage in red, sunk shadows' in green.
@if(MULTISAMPLED)
@group(0) @binding(0) var coverage: texture_multisampled_2d<f32>;
@if(!MULTISAMPLED)
@group(0) @binding(0) var coverage: texture_2d<f32>;

@if(MULTISAMPLED)
@fragment
fn fragment(
    in: FullscreenVertexOutput,
    @builtin(sample_index) sample_index: u32,
) -> @location(0) vec4<f32> {
    let sample = textureLoad(coverage, vec2<i32>(in.position.xy), i32(sample_index));
    var share = sample.r;
@if(WET) {
    share = sample.g;
}
    if share <= 0.0 {
        discard;
    }
    return vec4(0.0, 0.0, 0.0, DARKNESS * share);
}

@if(!MULTISAMPLED)
@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let sample = textureLoad(coverage, vec2<i32>(in.position.xy), 0);
    var share = sample.r;
@if(WET) {
    share = sample.g;
}
    if share <= 0.0 {
        discard;
    }
    return vec4(0.0, 0.0, 0.0, DARKNESS * share);
}
