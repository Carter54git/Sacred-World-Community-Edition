//! The health rings under the creatures and the ranks' symbols (docs/re/fight.md, "The health
//! rings"): how long a ring shows and its alpha ([`ring_alpha`]), its side and colour
//! ([`ring_colour`]), and the symbol's turn ([`symbol_turn`]).

use super::*;

/// How long a health ring shows, in seconds of the world's ticks (the creature's `+0x20C`, run
/// down at each tick and held at 0, `0x537ECD`–`0x537F01`; #2486): the hero's while it fights, 4
/// (an attack's target, a strike, an art); while it stands in the fight ([`in_fight_within`]), 1,
/// though it held more; a creature's that the hero strikes, hit or missed, 7 (`0x56B610`); a
/// creature's under the cursor or, with Alt held, any hostile one's in view, at least 1
/// (`0x61258A`, `0x599ACC`).
pub const RING_FIGHTS: f32 = 4.0;
pub const RING_NEAR: f32 = 1.0;
pub const RING_STRUCK: f32 = 7.0;
/// A health ring's alpha of 255 at `timer` seconds left (`0x599D42`): whole from half a second,
/// `⌊512·t⌋` below it.
pub fn ring_alpha(timer: f32) -> u8 {
    if timer >= 0.5 {
        255
    } else {
        u8::try_from(whole_part(512.0 * timer).min(255)).unwrap_or(255)
    }
}

/// A health ring's half side, in world units, of a creature of the size `size` (`items.pak +0x14`,
/// 50 for 0, `0x428CE0`), `hero` the hero's (`0x599D08`–`0x599DA3`): half its size, whole; where
/// that is exactly 50, a third of its reach against itself ([`crate::minds::reach`]); the hero's
/// times 3/2, whole.
pub fn ring_half_side(size: u32, hero: bool) -> u32 {
    let half = size / 2;
    let half = if half == 50 {
        crate::minds::reach(size, size) / 3
    } else {
        half
    };
    if hero { half * 3 / 2 } else { half }
}

/// The colour of a hostile creature's health ring, of its level `level` on bronze's scale against
/// the hero's `hero` (`0x599B71`–`0x599E3C`): with `r` and `t` of [`levels_ratio`] and
/// `q = (r − t)/(UnterExpVoll − t)`: grey where `r` is not
/// above `t` or `q` not above 0.04, as the creatures that fight none (`takes_on`); from green to
/// yellow below `UnterExpVoll`; from yellow to red up to `ObereEXPVoll`, `s` the share of the way;
/// red above it; each part truncated.
pub fn ring_colour(level: u32, hero: u32, rules: &Rules) -> [u8; 3] {
    let [_, anteil, voll, upper] = rules.experience;
    let (r, t) = levels_ratio(level, hero, anteil);
    let byte = |value: f32| u8::try_from(whole_part(value).min(255)).unwrap_or(255);
    let q = (r - t) / (voll - t);
    if r <= t || q <= 0.04 {
        [128, 128, 128]
    } else if r < voll {
        [
            byte(43.0 + 177.0 * q),
            byte(221.0 + 19.0 * q),
            byte(15.0 + 23.0 * (1.0 - q)),
        ]
    } else if r <= upper {
        let s = (r - voll) / (upper - voll);
        [
            byte(220.0 + 35.0 * s),
            byte(240.0 * (1.0 - s)),
            byte(15.0 * (1.0 - s)),
        ]
    } else {
        [255, 0, 0]
    }
}

/// How far a champion's or a boss's symbol under it has turned about the upright at `ms`
/// milliseconds of the real clock, in radians (`0x4087E0`: the timer's counter in milliseconds,
/// its low 16 bits, times 2π/16,384): once round in 16.384 s, its turn starting again every
/// 65.536 s.
pub fn symbol_turn(ms: u64) -> f32 {
    let ms = u16::try_from(ms & 0xFFFF).unwrap_or(0);
    f32::from(ms) * std::f32::consts::TAU / 16_384.0
}

/// A champion's or a boss's symbol's half side, in world units, of a creature of the size `size`
/// (`items.pak +0x14`, 50 for 0; `0x59A025`–`0x59A033`, `0x4087E0`): twice half its size, whole.
pub fn symbol_half_side(size: u32) -> u32 {
    size / 2 * 2
}

/// The fan of a health ring's fill at the share `health` of its most, `r` its half side
/// (`0x4080C0`): its centre, then the square's edge from `(0, r)` toward `(r, r)` and round, up to
/// where the ray at `2π·health` from `+y` toward `+x` meets it; none for no health.
pub fn ring_pie(health: f32, r: f32) -> Vec<[f32; 2]> {
    let health = health.clamp(0.0, 1.0);
    let edge: [[f32; 2]; 9] = [
        [0.0, r],
        [r, r],
        [r, 0.0],
        [r, -r],
        [0.0, -r],
        [-r, -r],
        [-r, 0.0],
        [-r, r],
        [0.0, r],
    ];
    // The vertex `2 + ⌊8h⌋`, at most the ninth, takes the ray's point; the fan draws up to it.
    let last = usize::try_from(whole_part(8.0 * health))
        .unwrap_or(0)
        .min(7)
        + 1;
    let angle = std::f32::consts::TAU * health;
    let (x, y) = angle.sin_cos();
    let reach = x.abs().max(y.abs()).max(f32::EPSILON);
    let mut fan = vec![[0.0, 0.0]];
    fan.extend_from_slice(&edge[..last]);
    fan.push([x * r / reach, y * r / reach]);
    fan
}
