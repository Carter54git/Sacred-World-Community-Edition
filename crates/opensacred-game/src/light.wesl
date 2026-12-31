// The world's light at a point of the screen (`daynight::Night`, docs/re/daynight.md, "The
// light"): by which the night's pass multiplies the frame (`night.wesl`) and of which the rain's
// drops and the snow's flakes are (`skies.wesl`). `daynight::Night::colour_at` computes the same
// on the CPU.

struct Night {
    /// The darkness, the dark's level, the day's part out of 1, the light sources' count.
    params: vec4<f32>,
    /// The original's screen pixels per unit of the texture coordinates across and down, and 1
    /// in a dungeon.
    scale: vec4<f32>,
    /// The light sources: texture coordinates, and radius in the original's pixels
    /// (docs/decisions/drawing.md, "Night as a pass over the frame").
    lights: array<vec4<f32>, 32>,
};

/// The light's colour at the texture coordinates `uv` of the world camera's view.
fn colour(night: Night, uv: vec2<f32>) -> vec3<f32> {
    // The light's level: the dark's, and each source's radius less its distance, at most 223
    // each and 255 in all (`0x41B510`).
    var level = night.params.y;
    let count = u32(night.params.w);
    for (var i = 0u; i < count; i++) {
        let source = night.lights[i];
        let reach = source.z - length((uv - source.xy) * night.scale.xy);
        if reach >= 1.0 {
            level += min(reach, 223.0);
        }
    }
    level = min(level, 255.0);
    // The night's ramp of the level (`0x417F00`), with the day's part added to each channel, up
    // to white.
    let base = 64.0 + 64.0 * night.params.x;
    // In a dungeon, at any hour: the grey ramp, the blue one's three quarters and 64.
    if night.scale.z > 0.5 {
        return vec3(((base + level / 3.0) * 0.75 + 64.0) / 255.0);
    }
    let ramp = vec3(base + level / 4.0, base + level / 4.0, base + level / 3.0) / 255.0;
    return min(ramp + night.params.z, vec3(1.0));
}
