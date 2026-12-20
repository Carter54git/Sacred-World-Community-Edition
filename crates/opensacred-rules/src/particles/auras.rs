//! The effect 33's auras over a bearer's head: their colour by the effect's value ([`power_aura`])
//! and their two quads ([`aura_quads`]) (docs/re/effects.md, "The effect 33's auras").

/// The colour of the generic system's variant 2 that the Seraphim's energy bolts' effect makes of
/// her weapons, (128, 128, 255) (the adder `0x582D50`'s case 17).
pub const WEAPON_SPARKS: u32 = 0xFF80_80FF;

/// The texture of the aura over the head of a creature under the effect 33 (`cGranny +0xC8`,
/// loaded at `0x401318`): a white ring of rays about a black middle.
pub const AURA_TEXTURE: &str = "FX_AURA01";
/// The bone the aura stands at, and how far above it in the models' units (`0x40A690`'s point,
/// raised by `0x890754`).
pub const AURA_BONE: &str = "Bip01 Head";
pub const AURA_RISE: f32 = 5.0;

/// The colour of the aura that the effect 33 of the whole value `whole` puts over its bearer's
/// head (#2767): the adder sets the bit `0x8000`, `0x10000`, `0x20000`, `0x40000`, `0x80000` or
/// `0x1000000` of `+0xB0` by the whole values 0 to 5 (a statue's power-ups of the four damage
/// kinds, the purple and the blue potions), and the model's draw (`0x44A9D0`) draws `0x40A690`
/// of the style 1 to 6 for each, in a grey, a red, a green, a blue, a cyan and an orange
/// (`0x40A782` to `0x40A7B4`); none for another whole value.
pub fn power_aura(whole: i32) -> Option<u32> {
    match whole {
        0 => Some(0xFF30_3030),
        1 => Some(0xFF30_0000),
        2 => Some(0xFF00_3000),
        3 => Some(0xFF00_0030),
        4 => Some(0xFF00_3030),
        5 => Some(0xFFFF_8030),
        _ => None,
    }
}

/// The aura's quads' half side in the models' units, its pulse's swing of it, and the
/// milliseconds of half its pulse, over which the sine's argument runs π (`0x40AB46`–`0x40ABD0`:
/// the floats at `0x890798`, `0x8907A0` and `0x89070C`).
const AURA_HALF: f32 = 20.0;
const AURA_SWING: f32 = 0.05;
const AURA_PULSE: f32 = 1024.0;
/// The milliseconds over which each of the aura's quads turns a radian, the second the other way
/// (the floats at `0x890794` and `0x890790`).
const AURA_TURNS: [f32; 2] = [8192.0, -16_384.0];

/// The aura's two quads at the real time `millis` in milliseconds (`0x40A690`, the styles 1 to 7):
/// each camera-facing, of the half side `H·(1 + s·sin(πt/P))` ([`AURA_HALF`], [`AURA_SWING`],
/// [`AURA_PULSE`]), and turned in the screen's plane by `t` over each of [`AURA_TURNS`] radians,
/// `t` the time modulo 65,536.
pub fn aura_quads(millis: u64) -> [(f32, f32); 2] {
    let t = f32::from(u16::try_from(millis % 65_536).unwrap_or(0));
    let half = AURA_HALF * (1.0 + AURA_SWING * (t * std::f32::consts::PI / AURA_PULSE).sin());
    AURA_TURNS.map(|turn| (half, t / turn))
}
