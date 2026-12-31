//! The Wood Elf's sights: the speed's ([`SpeedSight`]), the plants' healing ([`NatureHealing`]),
//! the bow's ring ([`BowRundumRing`]), the changeling's ring ([`changeling_ring`],
//! [`ChangelingColumn`]), the `Hardhit`'s ray ([`HardRay`]) and the multi-shot's ([`MultiShot`])
//! (docs/re/effects.md, "The Wood Elf's sights", "The `Hardhit`'s ray").

use super::*;

/// The speed's two systems' textures, the twirls' and the dots', by their variant (`0x79A750`).
pub const SPEED_TEXTURES: [&str; 2] = ["PARTICLE_TWIRL02", "PARTICLE_DOTS02"];
/// A speed's system's particles at most, its size and the size's spread, its interval at the
/// detail 2, by its variant, and its growth from its start, by a second.
const SPEED_PARTICLES: usize = 250;
const SPEED_SIZES: [(f32, f32); 2] = [(40.0, 1.0), (30.0, 0.0)];
const SPEED_INTERVALS: [f32; 2] = [0.1, 0.25];
const SPEED_GROWTH: (f32, f32) = (0.2, 0.66);

/// A colour given in 256ths, opaque.
pub(super) fn s256(r: u16, g: u16, b: u16) -> [f32; 4] {
    [
        f32::from(r) / 256.0,
        f32::from(g) / 256.0,
        f32::from(b) / 256.0,
        1.0,
    ]
}

/// A ramp whose colours are given in 256ths, opaque: its first colour, and each key's colour and
/// the entries it is reached over.
pub(super) type Ramp256 = ([u16; 3], &'static [([u16; 3], u16)]);
/// The speed's ramps by its variant, handed to `0x763F50` by its start (`0x79AB70`, at
/// `0x79AF1D`): the twirls' (`0x79ADB2`–`0x79AF01`), green, a yellow flash, green, cyan, a deep
/// blue, sea green, blue and at their death almost white; the dots' (`0x79AC69`–`0x79AD27`) at
/// half the brightness, from dark blue through teal and green to grey.
const SPEED_RAMPS: [Ramp256; 2] = [
    (
        [20, 255, 22],
        &[
            ([249, 233, 18], 53),
            ([80, 243, 13], 54),
            ([17, 245, 252], 12),
            ([22, 23, 252], 12),
            ([6, 254, 155], 57),
            ([27, 69, 255], 56),
            ([237, 240, 255], 12),
        ],
    ),
    (
        [5, 25, 127],
        &[
            ([3, 127, 111], 119),
            ([40, 127, 8], 14),
            ([50, 127, 6], 110),
            ([120, 127, 119], 13),
        ],
    ),
];

/// The ramp from `start` through `keys` ([`Ramp::new`]), their colours in 256ths, opaque.
pub(super) fn ramp_256((start, keys): ([u16; 3], &[([u16; 3], u16)])) -> Ramp {
    let of = |[r, g, b]: [u16; 3]| s256(r, g, b);
    let keys: Vec<([f32; 4], u16)> = keys
        .iter()
        .map(|&(colour, entries)| (of(colour), entries))
        .collect();
    Ramp::new(of(start), &keys)
}

/// The speed's ramp of its variant, the twirls' of 0 and the dots' of another ([`SPEED_RAMPS`]).
fn speed_ramp(variant: usize) -> Ramp {
    ramp_256(SPEED_RAMPS[usize::from(variant != 0)])
}

/// One of the speed's two systems (846, `cParticleSystem_highspeed`; its start `0x79AB70`, its run
/// `0x79A840`, its draw `0x79A8F0`; #1092): at its bearer's root and riding with it, squares flat
/// on the ground about its feet, turned at random, added whole in the ramp of their life of 1 s,
/// born within 5 of it and drifting up to 5 a second; the twirls (variant 0) of the half side
/// 40 ± 1 every 0.1 s, the dots (1) of 30 every 0.25 s, both grown from a fifth of it by 0.66 a
/// second; until its seconds, when it goes at once.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SpeedSight {
    pub system: System,
    #[serde(with = "crate::fixed::index")]
    variant: usize,
    growth: f32,
    seconds: f32,
    ramp: Ramp,
}

impl SpeedSight {
    /// The system of `variant` (0 or 1) for `seconds`, the spell's value 0 at its level.
    pub fn new(variant: usize, seconds: f32) -> Self {
        let variant = variant.min(1);
        Self {
            system: System::new(SPEED_PARTICLES),
            variant,
            growth: SPEED_GROWTH.0,
            seconds,
            ramp: speed_ramp(variant),
        }
    }

    /// A run of `dt` seconds: its growth up to 1, its particles aged over their second, and new
    /// ones of its size grown so far at its interval.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        self.growth = (self.growth + SPEED_GROWTH.1 * dt).min(1.0);
        let layers = [Layer {
            life: -255.0,
            ..Layer::default()
        }];
        let (size, spreading) = SPEED_SIZES[self.variant];
        let block = Block {
            size: spread(size * self.growth, spreading),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            velocity: spread([0.0; 3], [5.0, 5.0, 0.0]),
            offset: spread([0.0; 3], [5.0, 5.0, 0.0]),
            interval: SPEED_INTERVALS[self.variant],
            ..Block::default()
        };
        self.system.update(dt, &layers);
        self.system.emit(&[block], &layers, SPEED_PARTICLES, dice);
    }

    /// Whether its seconds are over.
    pub fn done(&self) -> bool {
        self.system.clock > self.seconds
    }

    /// Its texture.
    pub fn texture(&self) -> &'static str {
        SPEED_TEXTURES[self.variant]
    }

    /// The colour of a particle of the life `life`.
    pub fn colour(&self, life: f32) -> [f32; 4] {
        self.ramp.at(life)
    }
}

/// The plants' healing's textures, its butterflies' (8 × 8 frames) and their glows'; the glows'
/// colour, a grey of 80; the butterflies' grid.
pub const NATURE_HEALING_TEXTURES: [&str; 2] = ["PARTICLE_BUTTERFLY01", "PARTICLE_GLOW03"];
pub const NATURE_HEALING_GLOW: [f32; 4] = [80.0 / 255.0, 80.0 / 255.0, 80.0 / 255.0, 1.0];
pub const NATURE_HEALING_GRID: u8 = 8;
/// Its butterflies at most, and how long it lays them.
const NATURE_HEALING_PARTICLES: usize = 200;
const NATURE_HEALING_EMITS: f32 = 3.0;

/// The plants' healing's sight (851, `cParticleSystem_naturehealing`; its start `0x79C1D0`, its
/// run `0x79BEF0`, its draw `0x79BF60`; #1092): for 3 s one butterfly every 0.01 s at its
/// bearer's root, within 12 of it, left in the world, rising (the buoyancy −35 ± 10, the
/// velocity (0, 0, 15) ± (15, 15, 5)), of the half side 3, of a colour of its own at random
/// about the grey 128, living 1.457 s, beating its wings through its 64 frames once, opaque at
/// every life; each with a faint grey glow; its layer keeps the renderer's wind of the minute it
/// starts in ([`Self::wind`], `0x79C1D0`).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct NatureHealing {
    pub system: System,
    /// The renderer's wind as it started ([`renderer_wind`]), which its start copies into its
    /// layer once.
    pub wind: [f32; 3],
}

impl NatureHealing {
    /// Its layer: the life rate −175, and its wind.
    fn layers(&self) -> [Layer; 1] {
        [Layer {
            life: -175.0,
            wind: self.wind,
            ..Layer::default()
        }]
    }

    /// A run of `dt` seconds, its bearer's root now at `to` in the models' frame: its
    /// butterflies aged, and for its first 3 s new ones along the way.
    pub fn update(&mut self, dt: f32, to: [f32; 3], dice: &mut impl Dice) {
        let layers = self.layers();
        let grey = 128.0 / 255.0;
        let block = Block {
            buoyancy: spread(-35.0, 10.0),
            size: spread(3.0, 0.0),
            velocity: spread([0.0, 0.0, 15.0], [15.0, 15.0, 5.0]),
            offset: spread([0.0; 3], [12.0, 12.0, 0.0]),
            colour: spread([grey; 3], [127.0 / 255.0; 3]),
            interval: 0.01,
            ..Block::default()
        };
        self.system.update(dt, &layers);
        if self.system.clock <= NATURE_HEALING_EMITS {
            self.system
                .emit_along(&[block], &layers, NATURE_HEALING_PARTICLES, to, dice);
        }
    }

    /// Whether it ended: past its 3 s with no butterfly left.
    pub fn done(&self) -> bool {
        self.system.clock > NATURE_HEALING_EMITS && self.system.particles.is_empty()
    }

    /// A butterfly's frame of the grid by its age, and its colour, opaque at every life: the
    /// block's colour word holds the alpha `0xFF`, which the billboards' alpha of the life is
    /// ORed into (`0x79C2EE`, `0x76232A`; docs/re/effects.md, "The billboards", #4246).
    pub fn butterfly(butterfly: &Particle) -> (u8, [f32; 4]) {
        let [r, g, b] = butterfly.colour;
        (
            age_frame(butterfly.life, NATURE_HEALING_GRID),
            [r, g, b, 1.0],
        )
    }
}

/// The multi-shot's sight's textures: its comets' tails' glows (the style 5), their heads (the
/// style 4) and its burst's sparks; its colour, (128, 255, 128); the bone it stands at.
pub const MULTI_SHOT_TEXTURES: [&str; 3] =
    ["PARTICLE_GLOW03", "PARTICLE_SPARK07", "PARTICLE_SPARK06"];
pub const MULTI_SHOT_GREEN: [f32; 4] = [128.0 / 255.0, 1.0, 128.0 / 255.0, 1.0];
pub const MULTI_SHOT_BONE: &str = "Bip01 L Finger3";
/// The `Rundum` with a bow's ring (861 of the art 1061, its start `0x795880`, its run
/// `0x795140`, its draw `0x7952C0`; #2240): for 1.3 s at the shooter's root, which it follows, a
/// horizontal ring of 50 glows of [`MULTI_SHOT_TEXTURES`]' first through the shooter's left
/// hand's third finger as it looses, beginning one step past the hand and ending on it, each of
/// the half side `0.2·|i − 25|` (none on the far side), and a star of the second at the hand of
/// the half side 25; all shrinking to nothing by `1.3 − t`, in [`MULTI_SHOT_GREEN`], added whole.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BowRundumRing {
    /// The hand's point from the root as it looses, in the models' frame (`+0x2534`), and the
    /// clock.
    offset: [f32; 3],
    clock: f32,
}

/// Its seconds, its glows, each a step of the turn on from the one before, their half sides'
/// factor and the star's.
const BOW_RING_SECONDS: f32 = 1.3;
const BOW_RING_GLOWS: u16 = 50;
const BOW_RING_GLOW: f32 = 0.2;
const BOW_RING_STAR: f32 = 25.0;

impl BowRundumRing {
    /// A ring through the hand's point `offset` from the shooter's root, in the models' frame.
    pub fn new(offset: [f32; 3]) -> Self {
        Self { offset, clock: 0.0 }
    }

    /// A run of `dt` seconds: its clock.
    pub fn update(&mut self, dt: f32) {
        self.clock += dt;
    }

    /// Whether it ended: past its 1.3 s.
    pub fn done(&self) -> bool {
        self.clock > BOW_RING_SECONDS
    }

    fn left(&self) -> f32 {
        (BOW_RING_SECONDS - self.clock).max(0.0)
    }

    /// Its glows in the root's frame, each its point and its half side: the `i`-th the hand's
    /// point turned about the upright by `(i + 1)` steps of `2π/50`.
    pub fn glows(&self) -> Vec<([f32; 3], f32)> {
        let [x, y, z] = self.offset;
        let step = std::f32::consts::TAU / f32::from(BOW_RING_GLOWS);
        (0..BOW_RING_GLOWS)
            .map(|i| {
                let (sin, cos) = (step * f32::from(i + 1)).sin_cos();
                let half = BOW_RING_GLOW * (f32::from(i) - 25.0).abs() * self.left();
                ([x * cos - y * sin, x * sin + y * cos, z], half)
            })
            .collect()
    }

    /// Its star at the hand: its point and its half side.
    pub fn star(&self) -> ([f32; 3], f32) {
        (self.offset, BOW_RING_STAR * self.left())
    }
}

/// The changeling's ring about its caster (the spell 36's cast, `0x51E110` at `0x51FF65` to
/// `0x5201F7`; docs/re/effects.md, "The Wood Elf's sights"): up to 16 objects 888, the `i`-th at
/// the angle `i·π/8 + π − 0.5`, from the banishing's runes' [`RUNES_START`], 200 off along the
/// world's `sin` and `cos`, each made only where it may be walked on;
/// `HELF_VERWANDLUNG_CAST` plays at those of [`CHANGELING_RING_SOUNDED`] as they are made.
pub const CHANGELING_RING_OBJECTS: u8 = 16;
pub const CHANGELING_RING_APART: f32 = std::f32::consts::FRAC_PI_8;
pub const CHANGELING_RING_FROM: f32 = 200.0;
pub const CHANGELING_RING_SOUNDED: [u8; 2] = [0, 8];

/// The places of the changeling's ring's objects about its caster's place `[x, z]` on the
/// ground, the original's `x` and `y`: each object's index and its place, the caster's plus the
/// object's offset truncated to a whole unit.
pub fn changeling_ring([x, z]: [f32; 2]) -> impl Iterator<Item = (u8, [f32; 2])> {
    (0..CHANGELING_RING_OBJECTS).map(move |i| {
        let (sin, cos) = (RUNES_START + CHANGELING_RING_APART * f32::from(i)).sin_cos();
        (
            i,
            [
                (x + CHANGELING_RING_FROM * sin).trunc(),
                (z + CHANGELING_RING_FROM * cos).trunc(),
            ],
        )
    })
}

/// The changeling's ring's texture, its glows' and its pools'.
pub const CHANGELING_RING_TEXTURE: &str = "PARTICLE_GLOW03";
/// Its glows at most (`0x7A13C0`), how long they come, when its pool is gone (it fades from 1 s,
/// [`ChangelingColumn::pool`]), the pool's half side, and its colour (48, 255, 64).
const CHANGELING_GLOWS: usize = 100;
const CHANGELING_EMITS: f32 = 1.0;
const CHANGELING_POOL_SECONDS: f32 = 1.5;
pub const CHANGELING_POOL_HALF: f32 = 40.0;
const CHANGELING_POOL_GREEN: [f32; 3] = [48.0 / 255.0, 1.0, 64.0 / 255.0];
/// Its glows' layer: the life −200 a second (1.275 s) and the size +5.
const CHANGELING_LAYER: Layer = Layer {
    buoyancy: 0.0,
    life: -200.0,
    size: 5.0,
    angle: 0.0,
    wind: [0.0; 3],
    pull: 0.0,
};

/// Its glows' block (`0x7A1750`): the buoyancy −20 ± 10, the size 5 ± 2, rising at 15 ± 3, born
/// 10 ± 5 above its place within 3 along each axis of the ground, one every 0.05 s.
fn changeling_block() -> Block {
    Block {
        buoyancy: spread(-20.0, 10.0),
        size: spread(5.0, 2.0),
        velocity: spread([0.0, 0.0, 15.0], [0.0, 0.0, 3.0]),
        offset: spread([0.0, 0.0, 10.0], [3.0, 3.0, 5.0]),
        interval: 0.05,
        ..Block::default()
    }
}

/// The look of an object of the changeling's ring, `cParticleSystem_changeling_cast` (888, its
/// start `0x7A1750`, its run `0x7A1450`, its draw `0x7A14C0`; docs/re/effects.md, "The Wood
/// Elf's sights"), standing where it was made: for its first second a glow of
/// [`CHANGELING_RING_TEXTURE`] every 0.05 s rising from it ever faster, green going dark over its
/// 1.275 s ([`ChangelingColumn::glow_colour`]), added whole; and under it to 1.5 s a pool of the
/// texture flat on the ground ([`ChangelingColumn::pool`]), added by its alpha. It ends with its
/// last glow, near 2.3 s; it has no light, and the night tints it not.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ChangelingColumn {
    pub glows: System,
}

impl Default for ChangelingColumn {
    fn default() -> Self {
        Self {
            glows: System::new(CHANGELING_GLOWS),
        }
    }
}

impl ChangelingColumn {
    /// A run of `dt` seconds (`0x7A1450`): its clock on and its glows aged, and while the clock
    /// is below 1 s its glows come.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        let layers = [CHANGELING_LAYER];
        self.glows.update(dt, &layers);
        if self.glows.clock < CHANGELING_EMITS {
            self.glows
                .emit(&[changeling_block()], &layers, CHANGELING_GLOWS, dice);
        }
    }

    /// Whether it ended: past its emission with no glow left.
    pub fn done(&self) -> bool {
        self.glows.clock >= CHANGELING_EMITS && self.glows.particles.is_empty()
    }

    /// Its pool's colour by its clock `t`, none from 1.5 s: (48, 255, 64), opaque to 1 s and of
    /// the alpha `⌊255·(3 − 2t)⌋` after (`0x7A14C0`).
    pub fn pool(&self) -> Option<[f32; 4]> {
        let t = self.glows.clock;
        if t >= CHANGELING_POOL_SECONDS {
            return None;
        }
        // The fade's `3 − 2t` is 1 at 1 s and more before it, where the pool is opaque.
        let alpha = ((255.0 * (3.0 - 2.0 * t)).floor() / 255.0).min(1.0);
        let [r, g, b] = CHANGELING_POOL_GREEN;
        Some([r, g, b, alpha])
    }

    /// A glow's colour at its life `life`, its ramp's entry `i` its life rounded down:
    /// `(⌊48·i/256⌋, ⌊255·i/256⌋, ⌊64·i/256⌋)`, green at its birth and black at its death.
    pub fn glow_colour(life: f32) -> [f32; 4] {
        let i = life.clamp(0.0, 255.0).floor();
        let entry = |k: f32| (k * i / 256.0).floor() / 255.0;
        [entry(48.0), entry(255.0), entry(64.0), 1.0]
    }
}

/// The `Hardhit`'s ray's sight's texture (887, `cParticleSystem_hardhitbow`'s motes; its line the
/// items' lines' [`GLOW_LINE_TEXTURE`]).
pub const HARD_RAY_TEXTURE: &str = "PARTICLE_GLOW03";
/// Its motes, their offset from its line and their speed off it for each unit of the offset,
/// their size, their layer's rates (the life −180 a second, 1.42 s, the size 0.5), its line's
/// density, half side and colour (`0xD0D0FF`), and how fast the line fades (`1 − 3t`).
const HARD_RAY_MOTES: u16 = 30;
const HARD_RAY_OFFSET: f32 = 3.0;
const HARD_RAY_SPEED: f32 = 0.7;
const HARD_RAY_SIZE: f32 = 3.0;
const HARD_RAY_LAYER: Layer = Layer {
    buoyancy: 0.0,
    life: -180.0,
    size: 0.5,
    angle: 0.0,
    wind: [0.0; 3],
    pull: 0.0,
};
const HARD_RAY_LINE: (f32, f32, u32) = (0.7, 1.5, 0x00D0_D0FF);
const HARD_RAY_FADE: f32 = 3.0;

/// The `Hardhit`'s ray's sight at a step of the ray (887, `cParticleSystem_hardhitbow`, its start
/// `0x7A1320`, its run `0x7A0DF0`, its draw `0x7A1080`; #2279), along its segment from `from` to
/// `to` (the FX event `0x68`'s point less and plus 20 along the ray, `0x5A4F90`), in the models'
/// frame: a line of glows over the segment, pale blue at the alpha `1 − 3t`, gone after a third of
/// a second (`0x40DA80`); and 30 motes of [`HARD_RAY_TEXTURE`] set at its first run, the `i`-th
/// at `i/30` along the segment and 3 off it, each turned a step of `2π/30` about the segment from
/// the one before, the first straight up, flying off at 0.7 times that offset a second, of the
/// size 3 growing by 0.5 a second, aging from 255 by −180 a second, in the ramp's
/// `(⌊k/8⌋, ⌊k/4⌋, ⌊k/8⌋)` of the life `k`, added whole; it ends with its last mote.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HardRay {
    from: [f32; 3],
    to: [f32; 3],
    clock: f32,
    motes: System,
    ramp: Ramp,
}

impl HardRay {
    /// The sight along the segment from `from` to `to`, its motes set about it.
    pub fn new(from: [f32; 3], to: [f32; 3]) -> Self {
        let n = f32::from(HARD_RAY_MOTES);
        let way: [f32; 3] = std::array::from_fn(|k| to[k] - from[k]);
        let length = way.iter().map(|d| d * d).sum::<f32>().sqrt();
        let axis = if length > 1e-7 {
            way.map(|d| d / length)
        } else {
            [1.0, 0.0, 0.0]
        };
        let step = std::f32::consts::TAU / n;
        let mut offset = [0.0, 0.0, HARD_RAY_OFFSET];
        let mut motes = System::new(usize::from(HARD_RAY_MOTES));
        for i in 0..HARD_RAY_MOTES {
            let share = f32::from(i) / n;
            motes.particles.push(Particle {
                place: std::array::from_fn(|k| from[k] + way[k] * share + offset[k]),
                velocity: offset.map(|o| o * HARD_RAY_SPEED),
                buoyancy: 0.0,
                size: HARD_RAY_SIZE,
                life: 255.0,
                angle: 0.0,
                spin: 0.0,
                layer: 0,
                frame: 0,
                colour: [1.0; 3],
            });
            offset = turned(offset, axis, step);
        }
        let ramp = Ramp(std::array::from_fn(|k| {
            let x = f32::from(u16::try_from(k).unwrap_or(0)) / 256.0;
            let channel = |c: f32| {
                f32::from(u16::try_from(crate::fight::whole_part(x * c)).unwrap_or(0)) / 255.0
            };
            [channel(32.0), channel(64.0), channel(32.0), 0.0]
        }));
        Self {
            from,
            to,
            clock: 0.0,
            motes,
            ramp,
        }
    }

    /// A run of `dt` seconds: its clock, and its motes by their layer.
    pub fn update(&mut self, dt: f32) {
        self.clock += dt;
        self.motes.update(dt, &[HARD_RAY_LAYER]);
    }

    /// Whether it ended: its last mote gone.
    pub fn done(&self) -> bool {
        self.motes.particles.is_empty()
    }

    /// Its line of glows over its segment while it fades out, none after.
    pub fn line(&self) -> Option<(GlowLine, [f32; 3], [f32; 3])> {
        let left = 1.0 - self.clock * HARD_RAY_FADE;
        (left > 0.0).then(|| {
            let (density, half, rgb) = HARD_RAY_LINE;
            let alpha = crate::fight::whole_part(left * 255.0).min(255);
            let line = GlowLine {
                density,
                half,
                argb: alpha << 24 | rgb,
            };
            (line, self.from, self.to)
        })
    }

    /// Its motes, each its place, size and colour.
    pub fn motes(&self) -> impl Iterator<Item = ([f32; 3], f32, [f32; 4])> + '_ {
        self.motes
            .particles
            .iter()
            .map(|mote| (mote.place, mote.size, self.ramp.at(mote.life)))
    }
}

/// Its comets at most; how fast they go round, in radians a second; the point they go round
/// through, along the models' `x` from the hand (the draw `0x7952C0`); their tails' glows, each a
/// step of the turn behind the one before, of the half sides `k/15`; their heads' half side.
const MULTI_SHOT_ORBITS: u32 = 6;
const MULTI_SHOT_TURN: f32 = 5.0;
const MULTI_SHOT_FROM: [f32; 3] = [4.0, 0.0, 0.0];
const MULTI_SHOT_TAIL: u8 = 20;
const MULTI_SHOT_STEP: f32 = 0.15;
pub const MULTI_SHOT_HEAD: f32 = 5.0;
/// Its burst's sparks at its first run; their half side, their speed along each axis at most,
/// how fast they age (−400, 0.6375 s) and the pull back to the hand are [`MultiShot::update`]'s.
const MULTI_SHOT_SPARKS: usize = 200;

/// The Seraphim's bolts' sight (844 of 1019): its comets, the point they go round through, their
/// colour, (96, 96, 192), and the bones it stands at, an object each (`0x504B96`, `0x504C4F`).
const SERA_BOLTS_ORBITS: u32 = 4;
const SERA_BOLTS_FROM: [f32; 3] = [6.0, 0.0, 0.0];
pub const SERA_BOLTS_BLUE: [f32; 4] = [96.0 / 255.0, 96.0 / 255.0, 192.0 / 255.0, 1.0];

/// A comet of the multi-shot's sight: its tail's glows from its end on, each its place about the
/// hand in the models' frame and its half side, and its head's place.
pub type Comet = (Vec<([f32; 3], f32)>, [f32; 3]);

/// `v` turned about the unit axis `axis` by `angle` radians (Rodrigues's rotation).
fn turned(v: [f32; 3], axis: [f32; 3], angle: f32) -> [f32; 3] {
    let (sin, cos) = angle.sin_cos();
    let [x, y, z] = axis;
    let dot = x * v[0] + y * v[1] + z * v[2];
    let cross = [
        y * v[2] - z * v[1],
        z * v[0] - x * v[2],
        x * v[1] - y * v[0],
    ];
    std::array::from_fn(|k| v[k] * cos + cross[k] * sin + axis[k] * dot * (1.0 - cos))
}

/// The Wood Elf's multi-shot's sight (861, `cParticleSystem_elve_sm_cast` of the art 1005; its
/// start `0x795880`, its run `0x795140`, its draw `0x7952C0`; #1092): at her left hand's third
/// finger for the art's seconds, `min(L + 1, 6)` green comets going round the hand on axes at
/// random at 5 radians a second, each a star of the half side 5 with a tail of 20 glows shrinking
/// behind it over 3 radians; and at its first run a burst of 200 sparks that fly out at up to 60
/// along each axis from the hand's place, standing in the world and pulled toward the hand's
/// place of the moment, pale green fading to black over 0.64 s; all added whole, untinted.
///
/// The Seraphim's bolts' sight (844 of 1019, `cParticleSystem_sera_sm_cast`, its start
/// `0x790CE0`, its run `0x790680`, its draw `0x790820`) is the same but for its comets, four
/// headless ones going round 6 from the hand, their glows of the half sides `k/10`, and its
/// colours, blue ([`MultiShot::seraphim`]).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MultiShot {
    pub sparks: System,
    axes: Vec<[f32; 3]>,
    angle: f32,
    seconds: f32,
    burst: bool,
    seraphim: bool,
    /// The hand's place in the models' frame where its burst left it, from which its sparks'
    /// places are taken: none before its first run, or in a save made before #4202.
    #[serde(default)]
    pub(super) from: Option<[f32; 3]>,
    /// The hand's place in the models' frame at its last run.
    #[serde(default)]
    pub(super) hand: [f32; 3],
}

/// `count` axes at random, each three `rand()` of −1 to 1 made unit.
fn comet_axes(count: u32, dice: &mut impl Dice) -> Vec<[f32; 3]> {
    let mut unit = || dice.signed();
    (0..count)
        .map(|_| {
            let axis = [unit(), unit(), unit()];
            let length = axis.iter().map(|a| a * a).sum::<f32>().sqrt();
            if length > f32::EPSILON {
                axis.map(|a| a / length)
            } else {
                [0.0, 0.0, 1.0]
            }
        })
        .collect()
}

impl MultiShot {
    /// The sight of the art at its level `level` for `seconds`, its comets' axes rolled.
    pub fn new(level: u32, seconds: f32, dice: &mut impl Dice) -> Self {
        Self {
            sparks: System::new(MULTI_SHOT_SPARKS),
            axes: comet_axes((level + 1).min(MULTI_SHOT_ORBITS), dice),
            angle: 0.0,
            seconds,
            burst: false,
            seraphim: false,
            from: None,
            hand: [0.0; 3],
        }
    }

    /// The Seraphim's bolts' sight at a hand for `seconds`, the effect's (`29.5 + 0.5·L`), its
    /// four comets' axes rolled.
    pub fn seraphim(seconds: f32, dice: &mut impl Dice) -> Self {
        Self {
            sparks: System::new(MULTI_SHOT_SPARKS),
            axes: comet_axes(SERA_BOLTS_ORBITS, dice),
            angle: 0.0,
            seconds,
            burst: false,
            seraphim: true,
            from: None,
            hand: [0.0; 3],
        }
    }

    /// A run of `dt` seconds, the hand at `hand` in the models' frame: its sparks aged where they
    /// stand in the world and pulled toward the hand's place of the moment (`0x7640C0` applies a
    /// layer's pull to every system toward its place, #2198; docs/re/effects.md, "The bolts'
    /// sparks in the world"), then its burst at its first, from the hand's place then, so that its
    /// first draw shows them whole at the hand; its comets' angle on by 5 radians a second,
    /// wrapping.
    pub fn update(&mut self, dt: f32, hand: [f32; 3], dice: &mut impl Dice) {
        let from = *self.from.get_or_insert(hand);
        self.hand = hand;
        let layers = [Layer {
            life: -400.0,
            pull: 250.0,
            ..Layer::default()
        }];
        self.sparks
            .update_toward(dt, &layers, std::array::from_fn(|k| hand[k] - from[k]));
        if !self.burst {
            self.burst = true;
            let block = Block {
                size: spread(2.5, 0.0),
                velocity: spread([0.0; 3], [60.0, 60.0, 60.0]),
                ..Block::default()
            };
            self.sparks
                .burst(&block, MULTI_SHOT_SPARKS, MULTI_SHOT_SPARKS, dice);
        }
        self.angle = (self.angle + MULTI_SHOT_TURN * dt).rem_euclid(std::f32::consts::TAU);
    }

    /// Its burst's sparks, each with its place from the hand at its last run, in the models'
    /// frame: where it stands in the world from the burst's place.
    pub fn sparks_at_hand(&self) -> impl Iterator<Item = ([f32; 3], &Particle)> + '_ {
        let from = self.from.unwrap_or(self.hand);
        let shift: [f32; 3] = std::array::from_fn(|k| from[k] - self.hand[k]);
        self.sparks
            .particles
            .iter()
            .map(move |spark| (std::array::from_fn(|k| spark.place[k] + shift[k]), spark))
    }

    /// Whether its seconds are over.
    pub fn done(&self) -> bool {
        self.sparks.clock > self.seconds
    }

    /// Its comets, each its tail's glows from its end on, of their places about the hand in the
    /// models' frame and their half sides, then its head (the Seraphim's draws none).
    pub fn comets(&self) -> Vec<Comet> {
        let (from, halves) = if self.seraphim {
            (SERA_BOLTS_FROM, 10.0)
        } else {
            (MULTI_SHOT_FROM, 15.0)
        };
        self.axes
            .iter()
            .map(|&axis| {
                let mut point = turned(from, axis, self.angle);
                let mut tail = Vec::with_capacity(usize::from(MULTI_SHOT_TAIL));
                for k in 0..MULTI_SHOT_TAIL {
                    tail.push((point, f32::from(k) / halves));
                    point = turned(point, axis, MULTI_SHOT_STEP);
                }
                (tail, point)
            })
            .collect()
    }

    /// Its comets' heads' half side, none for the Seraphim's.
    pub fn head(&self) -> Option<f32> {
        (!self.seraphim).then_some(MULTI_SHOT_HEAD)
    }

    /// Its comets' colour: the multi-shot's green, the Seraphim's blue.
    pub fn colour(&self) -> [f32; 4] {
        if self.seraphim {
            SERA_BOLTS_BLUE
        } else {
            MULTI_SHOT_GREEN
        }
    }

    /// The colour of a spark of the life `life`: of its ramp's entry `i`, `(⌊i/2⌋, i, ⌊i/2⌋)`
    /// pale green or the Seraphim's `(⌊i/2⌋, ⌊i/2⌋, i)` pale blue at its birth, black at its
    /// death.
    pub fn spark_colour(&self, life: f32) -> [f32; 4] {
        let [half, whole] = ramp_entry(life);
        if self.seraphim {
            [half, half, whole, 1.0]
        } else {
            [half, whole, half, 1.0]
        }
    }
}
