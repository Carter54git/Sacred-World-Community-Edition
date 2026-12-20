//! The casts' sights: a spell's and an art's ([`cast_sights`], [`art_sights`], [`CastSight`]), the
//! scripts' rituals' ([`ritual_sights`]) and the homing fires ([`HomingFlames`])
//! (docs/re/effects.md, "The casts' sights", "The homing fires").

use super::*;

/// Where a cast's sight follows its caster (the FX event's bone, `+0x38`): the left hand's ring
/// finger (21), the right's (22), the root (0), or the feet (36, 37).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CastBone {
    Left,
    Right,
    Root,
    LeftFoot,
    RightFoot,
}

/// The sights a spell's cast makes (`0x51E110`, the jump table `0x521C34`): each at its bone, of
/// its style; the fireball's of the style 12 for an undead caster (`0x426A80`), else 9.
pub fn cast_sights(spell: u16, undead: bool) -> Vec<(CastBone, u8)> {
    use CastBone::{Left, Right, Root};
    let both = |style: u8| vec![(Left, style), (Right, style)];
    match spell {
        3 => both(3),
        5 => vec![(Left, if undead { 12 } else { 9 })],
        6 | 26 => vec![(Left, if spell == 6 { 0 } else { 1 })],
        11 => vec![(Right, 9)],
        13 => both(1),
        15 => vec![(Right, 6)],
        17 | 20 | 21 | 22 => vec![(Right, 8), (Left, 8)],
        18 => vec![(Right, 7)],
        23 | 43 => vec![(Left, 5)],
        24 => vec![(Left, 6)],
        29 => vec![(Left, 9)],
        35 | 41 => both(5),
        36 => both(10),
        37 => both(11),
        39 => vec![(Left, 2)],
        40 => vec![(Right, 4)],
        52 => both(12),
        60 => vec![(Left, 14), (Right, 14), (Root, 22)],
        61..=65 | 67 => both(14),
        66 => both(16),
        72 => vec![(Right, 24), (Left, 24)],
        _ => Vec::new(),
    }
}

/// The sights a Daemon's art makes as it starts (`0x51B46E`): 1101 and 1102 at both hands of the
/// styles 15 and 14, 1103 at the right of 21, and her forms 1097 to 1100 at both hands of 20, 18,
/// 17 and 19.
pub fn art_sights(art: u16) -> Vec<(CastBone, u8)> {
    let both = |style: u8| vec![(CastBone::Left, style), (CastBone::Right, style)];
    match art {
        1101 => both(15),
        1102 => both(14),
        1103 => vec![(CastBone::Right, 21)],
        1097 => both(20),
        1098 => both(18),
        1099 => both(17),
        1100 => both(19),
        _ => Vec::new(),
    }
}

/// The sights that a scripts' `Partikel` of `n0` −2 makes at its creature as its turn comes in a
/// queue (the step `0x59CE78`, its table `0x59F558` by `n1`, #1890): two objects 791 of one style,
/// at both hands for `n1` −1 to −8, the styles 0, 1, 2, 3, 5, 6, 7 and 8, at both feet for −10,
/// the style 8; none for −9 or another. The add-on's ritual of `magisches_ritual_beginnen` takes
/// −1, −5, −2, −6, −3 and −7 in turn, and its quest 55 −1.
pub fn ritual_sights(code: i32) -> Vec<(CastBone, u8)> {
    use CastBone::{Left, LeftFoot, Right, RightFoot};
    let style = match code {
        -1 => 0,
        -2 => 1,
        -3 => 2,
        -4 => 3,
        -5 => 5,
        -6 => 6,
        -7 => 7,
        -8 => 8,
        -10 => return vec![(LeftFoot, 8), (RightFoot, 8)],
        _ => return Vec::new(),
    };
    vec![(Left, style), (Right, style)]
}

/// The style of a creature's casts' sights: the blue glow 13, which the FX handler gives a
/// caster above the id 16 whose event's `+0x28` is not 1.0 (`0x5A3A4A`), as the spells' cast
/// writes the point's `x` alone (**seen**: Anducar's demon's fire bolt's sights of the style 13,
/// its `+0xA9` 2; docs/re/effects.md, "The casts' sights").
pub const CREATURES_CAST_STYLE: u8 = 13;

/// A cast's sight's texture of its particles, by its style (`0x776CA0`).
pub fn cast_texture(style: u8) -> &'static str {
    match style {
        5..=8 | 9 | 12 | 24 => "PARTICLE_GLOW03",
        11 => "PARTICLE_SPARK08",
        16 => "PARTICLE_GLOW01",
        _ => "PARTICLE_SPARK06",
    }
}

/// How a cast's sight's particles are drawn by its style: added whole, but the style 16's dark
/// puffs, laid over by their alpha; turned (the style 11).
pub fn cast_blend(style: u8) -> (Blend, bool) {
    if style == 16 {
        (Blend::Over, false)
    } else {
        (Blend::Whole, style == 11)
    }
}

/// The casts' sights' styles, 0 to 24: the start's (`0x7773D0`) switch on the style (`0x77744C`)
/// jumps through the table `0x7786FC` of as many words, each style's case holding its times, its
/// layer, its block and its ramp (their addresses by the style: docs/re/effects.md, "The casts'
/// sights"); the style 23 goes to its end and sets nothing.
const CAST_STYLES: usize = 25;

/// Each style's clock's times, from which and to which its sight shows, by the style (its case of
/// the start's switch, [`CAST_STYLES`]); none for the style 23.
const CAST_TIMES: [(f32, f32); CAST_STYLES] = [
    (1.0, 4.0),
    (0.7, 2.3),
    (0.5, 1.2),
    (0.5, 2.0),
    (0.3, 3.5),
    (1.0, 2.9),
    (0.7, 2.9),
    (2.0, 3.5),
    (4.2, 8.0),
    (0.1, 1.0),
    (0.5, 2.3),
    (1.0, 2.9),
    (0.1, 1.0),
    (0.5, 2.5),
    (0.2, 1.7),
    (0.2, 1.7),
    (0.2, 1.7),
    (0.2, 2.8),
    (0.2, 2.8),
    (0.2, 2.8),
    (0.2, 2.8),
    (0.7, 1.7),
    (1.8, 10.0),
    (0.0, 0.0),
    (4.2, 8.0),
];

/// Each style's layer, its particles' life and size a second, by the style (its case of the
/// start's switch, [`CAST_STYLES`]); none for the styles 10, 13, 22 and 23, which make no
/// particle.
const CAST_LAYERS: [(f32, f32); CAST_STYLES] = [
    (-300.0, 2.0),
    (-300.0, 2.0),
    (-150.0, 0.0),
    (-200.0, 0.0),
    (-100.0, 0.0),
    (-1.0, -20.0),
    (-1.0, -4.0),
    (-1.0, -6.0),
    (-1.0, -6.0),
    (-700.0, -16.0),
    (0.0, 0.0),
    (-200.0, 0.0),
    (-700.0, -16.0),
    (0.0, 0.0),
    (-80.0, -7.0),
    (-80.0, -7.0),
    (-200.0, 10.0),
    (-60.0, -1.5),
    (-60.0, -1.5),
    (-60.0, -1.5),
    (-60.0, -1.5),
    (-200.0, -1.5),
    (0.0, 0.0),
    (0.0, 0.0),
    (-1.0, -6.0),
];

/// A cast's sight's block: its particles' buoyancy and their size, each with its spread; whether
/// it rolls their angles π ± π; the spread of their velocity and of their place along each axis;
/// and its interval at the detail 2, in seconds of its clock.
type CastBlock = ((f32, f32), (f32, f32), bool, f32, f32, f32);

/// Each style's block by the style (its case of the start's switch, [`CAST_STYLES`]); none for
/// the styles 10, 13, 22 and 23.
const CAST_BLOCKS: [Option<CastBlock>; CAST_STYLES] = [
    Some(((0.0, 0.0), (8.0, 0.0), false, 5.0, 2.0, 0.02)),
    Some(((0.0, 0.0), (8.0, 0.0), false, 5.0, 2.0, 0.02)),
    Some(((-10.0, 0.0), (4.0, 0.0), false, 0.0, 2.0, 0.005)),
    Some(((-10.0, 0.0), (4.0, 0.0), false, 0.0, 2.0, 0.005)),
    Some(((0.0, 0.0), (2.5, 0.0), false, 0.0, 0.0, 0.015)),
    Some(((0.0, 0.0), (8.0, 5.0), false, 0.0, 4.0, 0.02)),
    Some(((-15.0, 2.0), (7.0, 5.0), false, 0.0, 3.0, 0.035)),
    Some(((0.0, 0.0), (10.0, 5.0), false, 0.0, 3.0, 0.1)),
    Some(((-30.0, 10.0), (6.0, 2.0), false, 0.0, 2.0, 0.025)),
    Some(((0.0, 0.0), (10.0, 0.0), false, 0.0, 1.0, 0.045)),
    None,
    Some(((0.0, 0.0), (10.0, 0.0), true, 0.0, 3.0, 0.0666)),
    Some(((0.0, 0.0), (10.0, 0.0), false, 0.0, 1.0, 0.045)),
    None,
    Some(((0.0, 0.0), (10.0, 3.0), true, 0.0, 0.0, 0.01)),
    Some(((0.0, 0.0), (7.0, 2.0), true, 0.0, 0.0, 0.01)),
    Some(((0.0, 0.0), (8.0, 0.0), false, 0.0, 0.0, 0.017)),
    Some(((-10.0, 2.0), (4.0, 2.0), true, 0.0, 0.0, 0.01)),
    Some(((-10.0, 2.0), (4.0, 2.0), true, 0.0, 0.0, 0.01)),
    Some(((-10.0, 2.0), (4.0, 2.0), true, 0.0, 0.0, 0.01)),
    Some(((-10.0, 2.0), (4.0, 2.0), true, 0.0, 0.0, 0.01)),
    Some(((0.0, 0.0), (4.0, 2.0), true, 0.0, 0.0, 0.01)),
    None,
    None,
    Some(((-30.0, 10.0), (6.0, 2.0), false, 0.0, 2.0, 0.025)),
];

/// The styles 0 to 4's ramps, built entry by entry from `x = i/256` (`0x89208C`): the most of
/// their dim channels, `⌊128x⌋`, and the entries over which those rise to it (the floats at
/// `0x890D2C` and `0x8907B8`).
const CAST_RAMP_DIM: (f32, f32) = (128.0, 256.0);

/// A dim channel of the styles 0 to 4's ramps at the entry `i` ([`CAST_RAMP_DIM`]).
fn cast_dim(i: f32) -> f32 {
    let (most, entries) = CAST_RAMP_DIM;
    (most * (i / entries)).floor()
}

/// The ramps of the styles 11, 14 and 15, keys that their cases hand to `0x763F50` (at
/// `0x7785F5`), their colours in 256ths; their alphas, of no part in their draws, which add them
/// whole, held whole.
const CAST_SPARKS_RAMPS: [Ramp256; 3] = [
    (
        [129, 255, 6],
        &[
            ([106, 255, 10], 119),
            ([254, 173, 0], 15),
            ([34, 35, 24], 108),
            ([249, 248, 240], 5),
            ([254, 254, 253], 9),
        ],
    ),
    (
        [255, 97, 2],
        &[
            ([254, 132, 77], 76),
            ([168, 99, 68], 66),
            ([56, 55, 56], 114),
        ],
    ),
    (
        [2, 255, 97],
        &[
            ([77, 254, 132], 76),
            ([68, 168, 99], 66),
            ([56, 56, 55], 114),
        ],
    ),
];
/// The style 16's ramp: black at an alpha held, then to transparent (its case at `0x778022`).
const CAST_PUFFS_RAMP: TwoKeys = (
    [0.0, 0.0, 0.0, 0.996],
    [([0.0, 0.0, 0.0, 0.996], 80), ([0.0; 4], 176)],
);
/// The styles 17 to 21's colours in 256ths, by the style (their cases' keys, [`CAST_STYLES`]),
/// and the entries of their ramps' keys: from black to their colour, held, and to black; their
/// alphas, of no part in their draws, held whole.
const CAST_TINTS: [[u16; 3]; 5] = [
    [50, 250, 50],
    [255, 110, 50],
    [140, 140, 160],
    [200, 200, 200],
    [140, 140, 160],
];
const CAST_TINTED_KEYS: [u16; 3] = [10, 150, 96];

/// The styles 5 to 8 and 24's own colours and their spreads, by the style (their cases' blocks'
/// colour words, [`CAST_STYLES`]); none for the rest.
const CAST_OWN: [Option<([u8; 3], [u8; 3])>; CAST_STYLES] = [
    None,
    None,
    None,
    None,
    None,
    Some(([0x80; 3], [0x6F; 3])),
    Some(([0x50, 0x50, 0xE0], [0x30, 0x30, 0x0F])),
    Some(([0x50; 3], [0x30; 3])),
    Some(([0x50, 0x50, 0x80], [0x10, 0x10, 0x30])),
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    Some(([0x50, 0x50, 0x80], [0x10, 0x10, 0x30])),
];

/// The fixed colours of the styles 9 and 12, an orange and a pale cyan: the words their cases
/// write into their ramps' first four words (`0x777B84`, `0x777BFF`, `0x777C0A`–`0x777C1C`).
const CAST_FIREBALL: u32 = 0x00FF_AF2F;
const CAST_UNDEAD_FIREBALL: u32 = 0x008F_FCF4;

/// Each style's glow at its bone by the style (the draw `0x776CA0`, its glows by `0x762E10`): its
/// glow style, its most half side and its colour; none for the styles but 10, 13 and 17 to 21.
const CAST_GLOWS: [Option<(u8, f32, u32)>; CAST_STYLES] = [
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    Some((7, 35.0, 0xFF80_FF80)),
    None,
    None,
    Some((7, 40.0, 0xFF40_40FF)),
    None,
    None,
    None,
    Some((8, 15.0, 0xFF14_FF14)),
    Some((8, 15.0, 0xFFFF_8014)),
    Some((8, 15.0, 0xFF90_90A0)),
    Some((8, 15.0, 0xFF90_90A0)),
    Some((8, 15.0, 0xFF90_90A0)),
    None,
    None,
    None,
];

/// The style 22's two twirls on the ground (the draw `0x776CA0`): each one's half side at the
/// sight's first time, and its turn a second of its clock, in radians.
const CAST_TWIRLS: [(f32, f32); 2] = [(80.0, -1.7), (70.0, -1.3)];

/// A spell's cast's sight in its caster's hands (791, `cParticleSystem_castSpell`, `0x7773D0`,
/// `0x776BB0`, `0x776CA0`): by its style, its particles left where they are born at its bone,
/// from its clock's first time to its second, on its caster's clip's rate, or a glow growing and
/// shrinking between them, or the style 22's twirl on the ground; it ends past its second time
/// with its last particle.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CastSight {
    pub system: System,
    pub style: u8,
    pub clock: f32,
    rate: f32,
    out: bool,
}

const CAST_SIGHT_COUNT: usize = 300;

impl CastSight {
    /// A sight of `style` on a clip of the rate `rate` (the caster's casts' speed over 100, 1 for
    /// the Daemon's arts).
    pub fn new(style: u8, rate: f32) -> Self {
        Self {
            system: System::new(CAST_SIGHT_COUNT),
            style,
            clock: 0.0,
            rate,
            out: false,
        }
    }

    /// Its clock's times, from which and to which it shows ([`CAST_TIMES`]).
    pub fn times(&self) -> (f32, f32) {
        CAST_TIMES
            .get(usize::from(self.style))
            .copied()
            .unwrap_or_default()
    }

    /// Its layer: the life's and the size's rates ([`CAST_LAYERS`]).
    pub(super) fn layer(&self) -> Layer {
        let (life, size) = CAST_LAYERS
            .get(usize::from(self.style))
            .copied()
            .unwrap_or_default();
        Layer {
            life,
            size,
            ..Layer::default()
        }
    }

    /// Its block ([`CAST_BLOCKS`]), its interval at the detail 2 over its clock's rate.
    pub(super) fn block(&self) -> Option<Block> {
        let (buoyancy, size, turned, velocity, place, interval) = CAST_BLOCKS
            .get(usize::from(self.style))
            .copied()
            .flatten()?;
        let angle = if turned {
            spread(std::f32::consts::PI, std::f32::consts::PI)
        } else {
            spread(0.0, 0.0)
        };
        Some(Block {
            buoyancy: spread(buoyancy.0, buoyancy.1),
            size: spread(size.0, size.1),
            angle,
            velocity: spread([0.0; 3], [velocity; 3]),
            offset: spread([0.0; 3], [place; 3]),
            interval: interval / self.rate.max(0.01),
            ..Block::default()
        })
    }

    /// Its ramp, by its style: the styles 0 to 4's built entry by entry ([`cast_dim`]), 11's,
    /// 14's and 15's of their keys ([`CAST_SPARKS_RAMPS`]), 16's ([`CAST_PUFFS_RAMP`]), 17 to
    /// 21's through their colour ([`CAST_TINTS`], [`CAST_TINTED_KEYS`]), and white for the rest.
    pub fn ramp(&self) -> Ramp {
        let entry = |f: fn(f32) -> [f32; 3]| {
            Ramp(std::array::from_fn(|i| {
                let i = f32::from(u8::try_from(i).unwrap_or(u8::MAX));
                let [r, g, b] = f(i);
                [r / 255.0, g / 255.0, b / 255.0, 1.0]
            }))
        };
        match self.style {
            0 => entry(|i| [i, cast_dim(i), i]),
            1 => entry(|i| [cast_dim(i), cast_dim(i), i]),
            2..=4 => entry(|i| [cast_dim(i), i, cast_dim(i)]),
            11 => ramp_256(CAST_SPARKS_RAMPS[0]),
            14 => ramp_256(CAST_SPARKS_RAMPS[1]),
            15 => ramp_256(CAST_SPARKS_RAMPS[2]),
            16 => {
                let (start, keys) = CAST_PUFFS_RAMP;
                Ramp::new(start, &keys)
            }
            17..=21 => {
                let tint = CAST_TINTS[usize::from(self.style - 17)];
                let [rise, hold, fall] = CAST_TINTED_KEYS;
                ramp_256(([0; 3], &[(tint, rise), (tint, hold), ([0; 3], fall)]))
            }
            _ => Ramp::new([1.0; 4], &[([1.0; 4], 256)]),
        }
    }

    /// The styles 5 to 8 and 24's own colour and its spread, of 1, about which each particle's
    /// colour is rolled as it is made, each channel apart ([`CAST_OWN`], [`rolled_colour`]).
    fn own(&self) -> Option<([f32; 3], [f32; 3])> {
        let of = |rgb: [u8; 3]| rgb.map(|c| f32::from(c) / 255.0);
        let (base, spread) = CAST_OWN.get(usize::from(self.style)).copied().flatten()?;
        Some((of(base), of(spread)))
    }

    /// A particle's colour by its style: the styles 5 to 8 and 24's own, rolled as it was made
    /// ([`CastSight::own`]), the styles 9 and 12's fixed ([`CAST_FIREBALL`],
    /// [`CAST_UNDEAD_FIREBALL`]), else its ramp's at its life.
    pub fn colour(&self, particle: &Particle, ramp: &Ramp) -> [f32; 4] {
        if self.own().is_some() {
            let [r, g, b] = particle.colour;
            return [r, g, b, particle.life / 255.0];
        }
        let fixed = match self.style {
            9 => CAST_FIREBALL,
            12 => CAST_UNDEAD_FIREBALL,
            _ => return ramp.at(particle.life),
        };
        let [_, r, g, b] = fixed.to_be_bytes().map(|v| f32::from(v) / 255.0);
        [r, g, b, particle.life / 255.0]
    }

    /// A run of `dt` seconds (its clock on the clip's rate): from its first time its particles age,
    /// and to its second it makes them at its bone, now at `to` in the models' frame.
    pub fn update(&mut self, dt: f32, to: [f32; 3], dice: &mut impl Dice) {
        self.clock += dt * self.rate;
        let (first, second) = self.times();
        if self.clock < first {
            return;
        }
        let layers = [self.layer()];
        self.system.update(dt, &layers);
        if self.clock <= second
            && !self.out
            && let Some(block) = self.block()
        {
            let before = self.system.particles.len();
            self.system
                .emit_along(&[block], &layers, CAST_SIGHT_COUNT, to, dice);
            if let Some((base, spread)) = self.own() {
                for particle in self.system.particles.iter_mut().skip(before) {
                    particle.colour = rolled_colour(base, spread, dice);
                }
            }
        }
    }

    /// Its caster's end: it makes no more.
    pub fn end(&mut self) {
        self.out = true;
    }

    /// The style of its glow, where it has one ([`CAST_GLOWS`]).
    pub fn glow_style(&self) -> Option<u8> {
        let (style, _, _) = CAST_GLOWS.get(usize::from(self.style)).copied().flatten()?;
        Some(style)
    }

    /// Its glow's style, its half side and its colour, while it shows (`0x762E10`,
    /// [`CAST_GLOWS`]): its most half side times `sin(π·(t − A)/(B − A))`, `A` and `B` its times.
    pub fn glow(&self) -> Option<(u8, f32, [f32; 4])> {
        let (first, second) = self.times();
        if self.clock <= first || self.clock >= second {
            return None;
        }
        let (style, half, colour) = CAST_GLOWS.get(usize::from(self.style)).copied().flatten()?;
        let swell = (std::f32::consts::PI * (self.clock - first) / (second - first)).sin();
        let [_, r, g, b] = colour.to_be_bytes().map(|v| f32::from(v) / 255.0);
        Some((style, half * swell, [r, g, b, 1.0]))
    }

    /// Whether it is placed once, at its bone as it starts, and stays there, the style 22's (its
    /// system's flag `0x40`, `0x5A9CAF`–`0x5A9D5C`), where the others stand at their bones at every
    /// frame (`0x200`).
    pub fn placed_once(&self) -> bool {
        self.style == 22
    }

    /// The style 22's two twirls on the ground while it shows ([`CAST_TWIRLS`]): their half sides
    /// times `1 − f²`, `f` its clock's share of its times, and their turns by its clock.
    pub fn twirls(&self) -> Option<[(f32, f32); 2]> {
        let (first, second) = self.times();
        if self.style != 22 || self.clock <= first || self.clock >= second {
            return None;
        }
        let f = (self.clock - first) / (second - first);
        let shrink = 1.0 - f * f;
        Some(CAST_TWIRLS.map(|(half, turn)| (half * shrink, turn * self.clock)))
    }

    /// Whether it ended: past its second time, and no particle alive.
    pub fn done(&self) -> bool {
        let (_, second) = self.times();
        (self.clock > second || self.out) && self.system.particles.is_empty()
    }
}

/// The homing fires' world light (910 and 1164, `+0x9C`, written by their starts `0x7A6F50` and
/// `0x7BFA90`; docs/re/effects.md, "The homing fires").
pub const HOMING_FIRE_LIGHT: f32 = 250.0;

/// The homing fires' texture and particles (910 and 1164, `0x7A6A40`, `0x7BF690`).
pub const HOMING_FIRE_TEXTURE: &str = "PARTICLE_FIRE03";
const HOMING_FIRE_COUNT: usize = 300;

/// The two homing fires, of one code (`0x7A6AD0`, `0x7BF720`): the big demons' (910,
/// `FX_DAEMONFIRE`, of the spell 50) and Anducar's guards' (1164, `FX_ANDUCAR_GARDE`, of the
/// spell 70).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum HomingKind {
    Demon,
    Guard,
}

/// A homing fire's flames (910 and 1164, `cParticleSystem_daemonfire` and
/// `cParticleSystem_anducar_garde`, their starts `0x7A6F50` and `0x7BFA90`, their run and draw
/// of one code; #1092): flames of [`HOMING_FIRE_TEXTURE`] at the fire, one every 0.006 s at the
/// detail 2, rising (the buoyancy −35 ± 34) and growing as they burn for 0.85 s, the demons' of
/// the size 12 ± 1.5 within 15 of it growing by 15 a second, the guards' of 6 ± 0.5 within 5
/// growing by 10, of the ramp [`HomingFlames::ramp`], turned at random, added by their alpha,
/// left in the world behind it as it flies; at its burst all its dead flames at once in a ball,
/// and none more; past its flight it makes no more and ends with its last.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HomingFlames {
    pub system: System,
    kind: HomingKind,
    out: bool,
    burst: bool,
    /// The renderer's wind, which its run copies into both its layers at each frame
    /// ([`renderer_wind`]).
    pub wind: [f32; 3],
}

impl HomingFlames {
    /// The flames of a fire of `kind` as it starts.
    pub fn new(kind: HomingKind) -> Self {
        Self {
            system: System::new(HOMING_FIRE_COUNT),
            kind,
            out: false,
            burst: false,
            wind: [0.0; 3],
        }
    }

    /// Its flames' layer: theirs as it burns, the burst's after it (its layers cleared and set
    /// anew at the burst).
    fn layer(&self) -> Layer {
        if self.burst {
            return Layer {
                life: -200.0,
                size: -15.0,
                wind: self.wind,
                ..Layer::default()
            };
        }
        Layer {
            life: -300.0,
            size: match self.kind {
                HomingKind::Demon => 15.0,
                HomingKind::Guard => 10.0,
            },
            wind: self.wind,
            ..Layer::default()
        }
    }

    fn block(&self) -> Block {
        let (size, offset) = match self.kind {
            HomingKind::Demon => (spread(12.0, 1.5), 15.0),
            HomingKind::Guard => (spread(6.0, 0.5), 5.0),
        };
        Block {
            buoyancy: spread(-35.0, 34.0),
            size,
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            velocity: spread([0.0; 3], [0.5; 3]),
            offset: spread([0.0; 3], [offset; 3]),
            interval: 0.006,
            ..Block::default()
        }
    }

    /// Its flames' ramp (`+0x20AC`): from nothing to a pale yellow at the alpha 0.352 over 5
    /// entries, to an orange red at 0.996 over 40, to a darker red at 0.898 over 29, to black at
    /// 0.547 over 85, to nothing over 97.
    pub fn ramp() -> Ramp {
        Ramp::new(
            [0.0; 4],
            &[
                ([0.996, 0.953, 0.516, 0.352], 5),
                ([0.996, 0.313, 0.156, 0.996], 40),
                ([0.910, 0.262, 0.078, 0.898], 29),
                ([0.0, 0.0, 0.0, 0.547], 85),
                ([0.0; 4], 97),
            ],
        )
    }

    /// A run of `dt` seconds, the fire now at `to` in the models' frame: its flames
    /// age, and until it stops it leaves new ones along its way.
    pub fn update(&mut self, dt: f32, to: [f32; 3], dice: &mut impl Dice) {
        let layers = [self.layer()];
        self.system.update(dt, &layers);
        if !self.out {
            self.system
                .emit_along(&[self.block()], &layers, HOMING_FIRE_COUNT, to, dice);
        }
    }

    /// Its burst at `at` in the models' frame, its contact or a cell that stops it: all its dead
    /// flames at once, of the size 12 ± 1.5 within 15 of it, flying out at up to 25 along each
    /// axis, their life falling by 200 a second and their size by 15; then none more.
    pub fn burst(&mut self, at: [f32; 3], dice: &mut impl Dice) {
        self.out = true;
        let block = Block {
            size: spread(12.0, 1.5),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            velocity: spread([0.0; 3], [25.0; 3]),
            offset: spread(at, [15.0; 3]),
            ..Block::default()
        };
        self.burst = true;
        let room = HOMING_FIRE_COUNT.saturating_sub(self.system.particles.len());
        self.system.burst(&block, room, HOMING_FIRE_COUNT, dice);
    }

    /// Its flight's end: it makes no more.
    pub fn end(&mut self) {
        self.out = true;
    }

    /// Whether it ended: out and no flame alive.
    pub fn done(&self) -> bool {
        self.out && self.system.particles.is_empty()
    }
}

/// The name of the lava's frame `frame`, 0 to 49.
pub fn lava_frame_name(frame: u8) -> String {
    format!("A_LAVA{frame:02}")
}
