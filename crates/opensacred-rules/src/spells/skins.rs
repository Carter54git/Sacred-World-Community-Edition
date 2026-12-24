//! The skins that the spells draw over their bearers and the visions' looks (docs/re/arts.md, "The
//! objects' actions"): the skins' states, textures and greys ([`lava_skin_grey`],
//! [`cross_skin_grey`], [`skin_shows`]), the emerging glow ([`emerging_glow`]) and the visions
//! ([`vision`], [`vision_grey`]).

/// The skin of lava that the fire skin's action 6 gives its bearer (`0x78BE10`: the data 10 and
/// the texture `A_LAVA00`), its overlay state (the event `0x109`, the creature's `+0x60`), which
/// runs for the action's seconds (`+0x68`, `0x44A520`).
pub const LAVA_SKIN_STATE: u8 = 10;
pub const LAVA_SKIN_TEXTURE: &str = "A_LAVA00";
/// The flesh to stone's overlay state (the stone's action 7, its event `0x109`) and its
/// texture, the stone's item type 5095's (`FREEZE_STONE01`); and its sight's model (822,
/// `cParticleSystem_stoned`, `freeze_stone.grn`), drawn in that texture about the held
/// creature's feet at its own size, turned about the upright at random.
pub const STONED_STATE: u8 = 9;
pub const STONED_TEXTURE: &str = "FREEZE_STONE01";
pub const STONED_MODEL: &str = "FREEZE_STONE.GRN";

/// The emerging glow's seconds of rising, at 0.3 a second to 1, and of falling, at 0.2 a second
/// to 0 (`0x44A520`'s case 13; docs/re/effects.md, "The emerging glow", #3074).
pub const EMERGING_RISES: f32 = 1.0 / 0.3;
pub const EMERGING_FALLS: f32 = 1.0 / 0.2;

/// The level of the emerging glow over a creature that `CreateNPC`'s `0x8D` made, `seconds` after
/// its making, and whether it is still in its first phase, in which its model is not drawn
/// (`0x44A520`, `0x44ADA7`): rising by 0.3 a second to 1 over [`EMERGING_RISES`], then falling by
/// 0.2 a second to 0 over [`EMERGING_FALLS`]; its grey `⌊255·level⌋` of 255. It takes any
/// seconds, a frame's (docs/decisions/drawing.md, "Emerging glow by the frame").
pub fn emerging_glow(seconds: f32) -> (f32, bool) {
    let rises = seconds < EMERGING_RISES;
    let level = if rises {
        0.3 * seconds
    } else {
        (1.0 - 0.2 * (seconds - EMERGING_RISES)).max(0.0)
    };
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a grey of 0 to 255, truncated as `_ftol` does"
    )]
    let grey = (255.0 * level.clamp(0.0, 1.0)) as u8;
    (f32::from(grey) / 255.0, rises)
}

/// The grey by which the skin of lava's pass adds its texture over its bearer's model at `left`
/// seconds still to run (`0x44AD7B`): `128 + 64·sin(4·left)` truncated, of 255, so that it pulses
/// between a quarter and three quarters about every 1.6 s.
pub fn lava_skin_grey(left: f32) -> f32 {
    let grey = (left * 4.0).sin() * 64.0 + 128.0;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a grey of 64 to 192, truncated as `__ftol` does"
    )]
    let grey = grey as u8;
    f32::from(grey) / 255.0
}

/// The skins that the buffs' strikes of light ask as they give their effects (their action 6's
/// event `0x109`; docs/re/effects.md, "The light strikes"), for the seconds of their value 0: the
/// crusader's strength's state 6, its bearer's model drawn again in `FX_CROSS` by its coordinates
/// times 3 (`0x44AD29`, `0x40CD30`); the stone skin's state 7, drawn again in `FX_MULTITEXGLOW01`
/// by its coordinates scrolled by 0.05 a second of the real clock along both (`0x44ACAA`,
/// `0x40CA20`), then its state 8 for 2 s more; and the quickening's state 10, the skin of lava's
/// draw in `FX_SPEEDUP`.
pub const CROSS_SKIN_STATE: u8 = 6;
pub const CROSS_SKIN_TEXTURE: &str = "FX_CROSS";
pub const CROSS_SKIN_SCALE: f32 = 3.0;
pub const GLOW_SKIN_STATE: u8 = 7;
pub const GLOW_SKIN_TEXTURE: &str = "FX_MULTITEXGLOW01";
pub const GLOW_SKIN_SCROLL: f32 = 0.05;
pub const SPEED_SKIN_TEXTURE: &str = "FX_SPEEDUP";
pub const SKIN_BLINK: f32 = 2.0;

/// The water form's state 1 and its texture (`0x44AB44`, `0x40BD70`): its bearer's model drawn
/// instead, lit, its depth written, blended by its alpha with the alpha test on, in
/// `GRN_SHADETEXTURE02` (64 × 1, white, its alpha from 0 at its ends to 136 in its middle) taken
/// by its vertices' normals in the model's frame as its texture's coordinates; then the state 3
/// for 2 s, that look and the plain model in turns ([`skin_shows`]).
pub const WATER_SKIN_STATE: u8 = 1;
pub const WATER_SKIN_TEXTURE: &str = "GRN_SHADETEXTURE02";

/// The types that the creature maker marks as visions (the object's `+0x14` bit `0x200000`,
/// `0x52E2E2`–`0x52E2F0`; #2519): Valor's ghost 223 and the Daemon's vision 707
/// (`TYPE_NPC_DAEMONIN_VISION`), whose model the draw shows only as a vision's look ([`vision`]),
/// never plain.
pub const VISIONS: [u32; 2] = [223, 707];

/// The vision's texture of a creature of the type `creature` (`0x44A9D0`, its table `0x44B1B8`):
/// the types 223, 322, 224 and 707 take the state 22, its style 7 in a game of one player (the
/// modes' bit 8, which every start script's `InfoPlayer` 23 sets, `0x4AEA16`), the gold
/// `fx_multiTexBase06`; any other the state 23, the style 8, the red `fx_multiTexBase03`.
pub fn vision(creature: u32) -> &'static str {
    if [223, 322, 224, 707].contains(&creature) {
        "fx_multiTexBase06"
    } else {
        "fx_multiTexBase03"
    }
}

/// The vision's textures in which the items fastened to the Daemon are drawn while one of the
/// Daemon's forms holds, by the form's art, in the order of the answers 1 to 4 to the query `0x4D`
/// (`0x55D260`): the state 15 (`0x44AEC9`), the visions' draw `0x40C320` of the styles 3, 2, 5 and
/// 4 (`cGranny +0xEC`, `+0xE8`, `+0xF8` and `+0xF0`); docs/re/effects.md, "The overlay on what a
/// creature holds".
pub const FORM_ITEM_LOOKS: [(u16, &str); 4] = [
    (1098, "GRN_SHADETEXTURE07"),
    (1099, "GRN_SHADETEXTURE06"),
    (1097, "GRN_SHADETEXTURE09"),
    (1100, "GRN_SHADETEXTURE08"),
];

/// The grey of a vision's model at `ms` milliseconds of the real clock, every vision's alike
/// (`0x40C320`, the floats `0x8907BC`–`0x8907C8`): `⌊127.9·(1.75 − 0.25·sin(0.004·ms))⌋`, of 255,
/// so that it pulses between 191 and 255 about every 1.57 s.
pub fn vision_grey(ms: f64) -> f32 {
    let grey = 127.9 * (1.75 - 0.25 * (0.004 * ms).sin());
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a grey of 191 to 255, truncated as `__ftol` does"
    )]
    let grey = grey as u8;
    f32::from(grey) / 255.0
}

/// The grey by which the crusader's crosses are added over their bearer's model at `ms`
/// milliseconds of the real clock (`0x44AD29`): `50·(1 + sin(0.007·ms))` truncated, of 255, so
/// that it pulses between none and 100 about every 0.9 s.
pub fn cross_skin_grey(ms: f64) -> f32 {
    let grey = (ms * 0.007).sin().mul_add(50.0, 50.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a grey of 0 to 100, truncated as `__ftol` does"
    )]
    let grey = grey as u8;
    f32::from(grey) / 255.0
}

/// Whether a skin that blinks out (the stone skin's state 8, the water form's 3) shows at `left`
/// seconds still to run of its 2 s: `⌊5·left⌋` odd, so that it comes and goes every 0.2 s
/// (`0x44A9D0`).
pub fn skin_shows(left: f32) -> bool {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a count of fifths of a second below 10, truncated as `__ftol` does"
    )]
    let fifths = (left * 5.0) as u8;
    fifths % 2 == 1
}
