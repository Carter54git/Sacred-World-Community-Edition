//! The summonings: a big demon's ([`DemonSummon`]), the summoning's sight ([`BigSummon`]) and the
//! element stones ([`ElementStone`], [`element_stone`]) (docs/re/effects.md, "The big demon's
//! summoning", "The summoning", "The element stones").

use super::*;

/// The look of an object of a big demon's summoning, `cParticleSystem_bigdemonsummon`
/// (`FX_BIG_DEMON_SUMMON`, 918, its start `0x7A92E0`, its run `0x7A8C10` and its draw
/// `0x7A9060`; docs/re/effects.md, "The big demon's summoning"), which the scripts make six at
/// once about one place (the record's `0x03` its variant): its emitter goes, a turn every 4 s,
/// about a circle of the radius 285 (the variant 0) or to and fro along a side of the pentagram
/// in it (1 to 5), and leaves glows of `PARTICLE_GLOW03` where it passes for 8 s, added whole,
/// so that a burning pentagram in a circle is drawn on the ground. The circle's light is 600.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DemonSummon {
    pub system: System,
    pub variant: u8,
    /// Its emitter's share of its turn (`+0x20A8`), up by 0.25 a second.
    pub phase: f32,
    /// Its emitter's place in its frame (`+0x2508`).
    pub emitter: [f32; 3],
}

/// The summoning's texture, its glows at most (`0x5A0C50`'s count for the type 918), its circle's
/// radius, how long it emits, its circle's light and its sounds as each object is set up (the FX
/// event `0x7E`'s case, `0x5A48F0`): `BOSS_SAKKARA_DEMON_GROWL01` or `02` at even odds, at the
/// rate's factor 0.5.
pub const SUMMON_TEXTURE: &str = "PARTICLE_GLOW03";
const SUMMON_COUNT: usize = 400;
pub const SUMMON_RADIUS: f32 = 285.0;
const SUMMON_EMITS: f32 = 8.0;
pub const SUMMON_LIGHT: f32 = 600.0;
pub const SUMMON_GROWLS: [u32; 2] = [11426, 11427];

/// The pentagram's points (`0x7A8A60`): on the circle at the angles 0, 4π/5, 8π/5, 2π/5, 6π/5
/// and 0 again along its frame's `sin` and `cos`, so that each side joins two of its points.
pub(super) fn summon_point(k: usize) -> [f32; 3] {
    let angle = std::f32::consts::TAU * 0.4 * f32::from(u8::try_from(k % 5).unwrap_or(0));
    [
        SUMMON_RADIUS * angle.sin(),
        SUMMON_RADIUS * angle.cos(),
        0.0,
    ]
}

impl DemonSummon {
    /// An object of the variant `variant` (`0x7A92E0`).
    pub fn new(variant: u8) -> Self {
        let mut summon = Self {
            system: System::new(SUMMON_COUNT),
            variant,
            phase: 0.0,
            emitter: [0.0; 3],
        };
        summon.emitter = summon.place();
        summon
    }

    /// Whether it draws the circle (0 and 10) rather than a side.
    fn circle(&self) -> bool {
        self.variant == 0 || self.variant == 10
    }

    /// Its light: the circle's alone.
    pub fn light(&self) -> f32 {
        if self.circle() { SUMMON_LIGHT } else { 0.0 }
    }

    /// Its layer (`+0x24B0`): the life −150 a second, the size −2.
    pub fn layer() -> Layer {
        Layer {
            life: -150.0,
            size: -2.0,
            ..Layer::default()
        }
    }

    /// Its ramp (`+0x20B0`): from black over 5 entries to (150, 150, 196) (a red (150, 100,
    /// 100) for the variants from 10), over 50 to (196, 105, 30) ((196, 38, 30)), and over 201 to
    /// black; the values out of 256, added whole.
    pub fn ramp(&self) -> Ramp {
        let c = |r: f32, g: f32, b: f32| [r / 256.0, g / 256.0, b / 256.0, 1.0];
        let (first, second) = if self.variant < 10 {
            (c(150.0, 150.0, 196.0), c(196.0, 105.0, 30.0))
        } else {
            (c(150.0, 100.0, 100.0), c(196.0, 38.0, 30.0))
        };
        let black = [0.0, 0.0, 0.0, 1.0];
        Ramp::new(black, &[(first, 5), (second, 50), (black, 201)])
    }

    /// Its block (`+0x24D0`), at its emitter: the size 10, one every 0.01 s for the circle and
    /// 0.02 s for a side, at the detail 2.
    fn block(&self) -> Block {
        Block {
            size: spread(10.0, 0.0),
            interval: if self.circle() { 0.01 } else { 0.02 },
            ..Block::default()
        }
    }

    /// Its emitter's place at its phase (`0x7A8C10`): about the circle from (285, 0) turned by a
    /// whole turn of its phase; on its side, from its point to the next over the first half of its
    /// phase and back over the second.
    fn place(&self) -> [f32; 3] {
        if self.circle() {
            let angle = self.phase * std::f32::consts::TAU;
            return [
                SUMMON_RADIUS * angle.cos(),
                SUMMON_RADIUS * angle.sin(),
                0.0,
            ];
        }
        let side = usize::from(self.variant % 10).saturating_sub(1);
        let (from, to) = (summon_point(side), summon_point(side + 1));
        let share = if self.phase < 0.5 {
            2.0 * self.phase
        } else {
            2.0 * (1.0 - self.phase)
        };
        std::array::from_fn(|k| from[k] + (to[k] - from[k]) * share)
    }

    /// A run of `dt` seconds: its glows age, its emitter goes on, and for its first 8 s it leaves
    /// glows along its way.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        let layers = [Self::layer()];
        self.system.update(dt, &layers);
        self.phase += 0.25 * dt;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        self.emitter = self.place();
        if self.system.clock < SUMMON_EMITS {
            let block = self.block();
            self.system
                .emit_along(&[block], &layers, SUMMON_COUNT, self.emitter, dice);
        }
    }

    /// Whether it ended: past its 8 s and no glow alive.
    pub fn done(&self) -> bool {
        self.system.clock >= SUMMON_EMITS && self.system.particles.is_empty()
    }
}

/// The variant of an element stone of the FX type `kind` (`FX_ELEMENTSTONE01` to `07`, the FX
/// event `0x36`'s variants 1 to 7 by the scripts' `CreateObj`, #2915), none for another type.
pub fn element_stone(kind: u32) -> Option<u8> {
    Some(match kind {
        827 => 1,
        828 => 2,
        829 => 3,
        830 => 4,
        841 => 5,
        939 => 6,
        768 => 7,
        _ => return None,
    })
}

/// An element stone's model and sign by its variant less 1 (`cParticleSystem_elementstone`'s
/// start, `0x7897E0`): the water's, the air's, the earth's, the fire's, the lost element's, and
/// the holy and the unholy symbols'.
pub const ELEMENT_STONE_LOOKS: [(&str, &str); 7] = [
    ("HQ_WATERELEMENT.GRN", "FX_WATER"),
    ("HQ_AIRELEMENT.GRN", "FX_AIR"),
    ("HQ_EARTHELEMENT_01.GRN", "FX_EARTH"),
    ("HQ_FIREELEMENT.GRN", "FX_FIRE"),
    ("HQ_LOSTELEMENT.GRN", "FX_VOID"),
    ("SACREDSYMBOL01_01.GRN", "FX_HOLY"),
    ("SACREDSYMBOL02_01.GRN", "FX_UNHOLY"),
];
/// The texture its model wears in place of its own (`FX_MULTITEXBASE01`, `03` for the unholy
/// symbol), its beam's, and its large and small glows' (`PARTICLE_GLOW03`, `05`).
pub const ELEMENT_STONE_TEXTURES: [&str; 5] = [
    "FX_MULTITEXBASE01",
    "FX_MULTITEXBASE03",
    "FX_LIGHTSTRIKE05",
    "PARTICLE_GLOW03",
    "PARTICLE_GLOW05",
];
/// Its model: twice the models' scale, 200 over its point.
pub const ELEMENT_STONE_SCALE: f32 = 2.0;
pub const ELEMENT_STONE_LIFT: f32 = 200.0;
/// Its signs: three upright squares of the half side 20, each tangent to a circle of the radius
/// 40 about its upright, their middles 210 up, 120° apart, of the colour (160, 160, 255), added
/// by their texture's alpha.
pub const ELEMENT_SIGN_HALF: f32 = 20.0;
pub const ELEMENT_SIGN_RADIUS: f32 = 40.0;
pub const ELEMENT_SIGN_LIFT: f32 = 210.0;
pub const ELEMENT_SIGN_COLOUR: [f32; 4] = [160.0 / 255.0, 160.0 / 255.0, 1.0, 1.0];
/// Its beam: an upright strip 10 to each side, from 118 to 200 up, which does not turn.
pub const ELEMENT_BEAM_HALF: f32 = 10.0;
pub const ELEMENT_BEAM_FOOT: f32 = 118.0;
pub const ELEMENT_BEAM_TOP: f32 = 200.0;
/// The share of the beam's texture its height shows (`0x890E94`) and the share across its width.
pub const ELEMENT_BEAM_SPAN: f32 = 0.4;
pub const ELEMENT_BEAM_ACROSS: f32 = 0.125;
/// Its glows: the large one's half side at 210 up, the small one's at least at the beam's foot.
pub const ELEMENT_GLOW_HALF: f32 = 100.0;
pub const ELEMENT_SPARK_HALF: f32 = 10.0;

/// An element stone (`cParticleSystem_elementstone`, #2915; docs/re/effects.md, "The element
/// stones"): no particle of its own; its model turning and its signs going round it at 1 radian a
/// second (`0x7892C0`), its beam's stretch and its spark's size by a roll at each frame drawn, for
/// ever.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ElementStone {
    /// The phase, in radians, below a whole turn.
    pub phase: f32,
}

impl ElementStone {
    /// The stone `dt` seconds on: its phase by 1 radian a second, a whole turn taken off it at
    /// one.
    pub fn update(&mut self, dt: f32) {
        self.phase = (self.phase + dt).rem_euclid(std::f32::consts::TAU);
    }

    /// The colours of its beam's foot, its large glow and its small glow by its `variant`
    /// (`0x78939C`): white and blue-white, the unholy symbol's (7) red.
    pub fn colours(variant: u8) -> [[f32; 4]; 3] {
        let rgb = |r: u8, g: u8, b: u8| {
            [
                f32::from(r) / 255.0,
                f32::from(g) / 255.0,
                f32::from(b) / 255.0,
                1.0,
            ]
        };
        if variant == 7 {
            [rgb(255, 64, 64), rgb(192, 128, 128), rgb(240, 64, 64)]
        } else {
            [rgb(255, 255, 255), rgb(128, 128, 192), rgb(240, 240, 240)]
        }
    }

    /// The middle of the sign `index` (0 to 2) and its facing's across, in the models' frame about
    /// the stone's point: 40 toward the viewer turned by the phase and a third of a turn a sign
    /// ([`flat_turn`]).
    pub fn sign(&self, index: u8) -> ([f32; 3], [f32; 2]) {
        let angle = self.phase + std::f32::consts::TAU * f32::from(index) / 3.0;
        let [x, y] = flat_turn([0.0, ELEMENT_SIGN_RADIUS], angle);
        ([x, y, ELEMENT_SIGN_LIFT], flat_turn([1.0, 0.0], angle))
    }

    /// The beam's texture's `u` at its top and at its foot by a roll `r` of 0 to 1 (`0x849B40`
    /// over 32,767).
    pub fn beam_u(r: f32) -> [f32; 2] {
        [r, r + ELEMENT_BEAM_SPAN]
    }
}

/// The summoning's runes, the Vampiress's and the others', plain and glowing (777,
/// `cParticleSystem_bigsummon`, its constructor `0x7699A0`), and its glows' texture.
pub const SUMMON_RUNES: [[&str; 2]; 2] = [
    ["FX_TRIBALS3_VAMP", "FX_TRIBALS3_VAMP_G"],
    ["FX_TRIBALS3_ELVE", "FX_TRIBALS3_ELVE_G"],
];
pub const SUMMON_GLOW: &str = "PARTICLE_FLARE04";
/// Its glows' colour (`0xFFFFA0A0`), added whole.
pub const SUMMON_GLOW_COLOUR: [f32; 4] = [1.0, 160.0 / 255.0, 160.0 / 255.0, 1.0];
/// Its orbits, its bolts and their points, the height of its middle over its place.
const SUMMON_ORBITS: usize = 20;
const SUMMON_BOLTS: usize = 10;
const SUMMON_BOLT_POINTS: usize = 6;
const SUMMON_RISE: f32 = 20.0;

/// A triangle of the summoning: its corners and their colours.
pub type SummonTriangle = ([[f32; 3]; 3], [[f32; 4]; 3]);

/// The summoning's colour by its caster's type (`0x427130`, the event's `+0x3C`): the Wood
/// Elf's (5) green, the Vampiress's (6 and 7) red, any other's violet.
pub fn summon_colour(caster: u32) -> [f32; 3] {
    let rgb: [u8; 3] = match caster {
        5 => [0x40, 0xFF, 0x40],
        6 | 7 => [0xFF, 0x48, 0x48],
        _ => [0xE7, 0x49, 0xFF],
    };
    rgb.map(|c| f32::from(c) / 255.0)
}

/// A particle of the summoning, orbiting its middle: its azimuth and elevation and their rates.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct Orbit {
    azimuth: f32,
    elevation: f32,
    rates: [f32; 2],
}

/// A quad of the summoning's runes flat on the ground: its texture's index in its pair (0 the
/// plain, laid over by its alpha, 1 the glowing, added whole), its half side, its turn and its
/// colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SummonRune {
    pub texture: usize,
    pub half: f32,
    pub turn: f32,
    pub colour: [f32; 4],
}

/// The summoning's sight (777, `FX_BIGSUMMON`, `cParticleSystem_bigsummon`, its start `0x76A440`,
/// run `0x769C60` and draw `0x769FC0`; #1092) at the summoning's point: twenty particles orbiting
/// its middle 20 over the ground, each a rim of ten translucent triangles of its colour from the
/// middle, out to `80·(1 − cos φ)` and back as its phase φ runs at 2 a second, glows at its
/// middle, white bolts from it as the creature comes, and for a hero's summoning the runes on the
/// ground, turning either way and fading in and out; it ends as its phase passes 2π (3.14 s).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BigSummon {
    pub clock: f32,
    phase: f32,
    orbits: Vec<Orbit>,
    places: Vec<[f32; 3]>,
    bolts: Vec<[f32; 3]>,
    colour: [f32; 3],
    runes: bool,
}

impl BigSummon {
    /// A summoning of `colour`, with runes for a hero's (`+0xA9` 0), of the rolls of `dice` at its
    /// first run: each orbit's azimuth and elevation of a whole turn and their rates of 1 to 3 a
    /// second, either way by an odd roll, then each bolt's step of ±30 along each axis.
    pub fn new<D: Dice>(colour: [f32; 3], runes: bool, dice: &mut D) -> Self {
        let rate = |dice: &mut D| {
            let rate = 2.0 * dice.unit() + 1.0;
            if dice.below(2) == 1 { rate } else { -rate }
        };
        let orbits = (0..SUMMON_ORBITS)
            .map(|_| Orbit {
                azimuth: ROLLED_TURN * dice.unit(),
                elevation: ROLLED_TURN * dice.unit(),
                rates: [rate(dice), rate(dice)],
            })
            .collect();
        let bolts = (0..SUMMON_BOLTS)
            .map(|_| std::array::from_fn(|_| 60.0 * dice.unit() - 30.0))
            .collect();
        Self {
            clock: 0.0,
            phase: 0.0,
            orbits,
            places: vec![[0.0; 3]; SUMMON_ORBITS],
            bolts,
            colour,
            runes,
        }
    }

    /// Its swell, `1 − cos φ`, from 0 to 2 and back.
    pub fn swell(&self) -> f32 {
        1.0 - self.phase.cos()
    }

    /// A run of `dt` seconds, none of a frame longer than a second (`0x769C60`): each orbit out at
    /// `80·(1 − cos φ)` of the phase before, its angles on by their rates within a whole turn,
    /// the clock on and the phase by twice the time.
    pub fn update(&mut self, dt: f32) {
        if dt > 1.0 {
            return;
        }
        let reach = 80.0 * self.swell();
        for (orbit, place) in self.orbits.iter_mut().zip(self.places.iter_mut()) {
            orbit.azimuth = (orbit.azimuth + dt * orbit.rates[0]).rem_euclid(6.29);
            orbit.elevation = (orbit.elevation + dt * orbit.rates[1]).rem_euclid(6.29);
            let (a, b) = (orbit.azimuth, orbit.elevation);
            *place = [
                reach * a.cos() * b.cos(),
                reach * a.sin() * b.cos(),
                reach * b.sin(),
            ];
        }
        self.clock += dt;
        self.phase += 2.0 * dt;
    }

    /// Whether it ended, its phase past 2π.
    pub fn done(&self) -> bool {
        self.phase > ROLLED_TURN
    }

    /// The radius of its world light, `⌊100·(1 − cos φ)⌋`, from 0 to 200 and back.
    pub fn light(&self) -> f32 {
        (100.0 * self.swell()).floor()
    }

    /// Its runes for a hero's summoning (`0x769FC0`): the plain ring black at the alpha
    /// `⌊127·(1 − cos φ)⌋`, of the half sides 55 turned by its clock and 40 against it, then the
    /// glowing ring alike grey at that alpha; none for a creature's.
    pub fn runes(&self) -> Vec<SummonRune> {
        if !self.runes {
            return Vec::new();
        }
        let alpha = (127.0 * self.swell()).floor() / 255.0;
        let rune = |texture: usize, half: f32, turn: f32| SummonRune {
            texture,
            half,
            turn,
            colour: if texture == 0 {
                [0.0, 0.0, 0.0, alpha]
            } else {
                [alpha, alpha, alpha, 1.0]
            },
        };
        vec![
            rune(0, 55.0, self.clock),
            rune(0, 40.0, -self.clock),
            rune(1, 55.0, self.clock),
            rune(1, 40.0, -self.clock),
        ]
    }

    /// Its ten triangles from its middle, 20 over its place, each to two of its orbits, its
    /// colour at the alpha 0xAA at the middle and at none at the rim: their corners from its
    /// place and their colours.
    pub fn triangles(&self) -> Vec<SummonTriangle> {
        let [r, g, b] = self.colour;
        let (middle, rim) = ([r, g, b, 170.0 / 255.0], [r, g, b, 0.0]);
        let up = |[x, y, z]: [f32; 3]| [x, y, z + SUMMON_RISE];
        self.places
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&[a, b]| ([up([0.0; 3]), up(a), up(b)], [middle, rim, rim]))
            .collect()
    }

    /// Whether its bolts show: while its phase is within 2.9 and 3.4 (1.45 to 1.7 s on), as its
    /// creature comes.
    pub fn bolts_show(&self) -> bool {
        self.phase > 2.9 && self.phase < 3.4
    }

    /// Its ten white bolts, each of six points from its middle, a step its bolt's and ±10 more
    /// along each axis rolled anew each frame.
    pub fn bolts(&self, dice: &mut impl Dice) -> Vec<[[f32; 3]; SUMMON_BOLT_POINTS]> {
        self.bolts
            .iter()
            .map(|step| {
                let mut at = [0.0, 0.0, SUMMON_RISE];
                std::array::from_fn(|n| {
                    if n > 0 {
                        for (axis, step) in at.iter_mut().zip(step) {
                            *axis += step + 20.0 * dice.unit() - 10.0;
                        }
                    }
                    at
                })
            })
            .collect()
    }

    /// Its two glows at its middle, of the half sides `20·(1 − cos φ)` and `15·(1 − cos φ)²`, in
    /// [`SUMMON_GLOW_COLOUR`].
    pub fn glows(&self) -> [f32; 2] {
        let swell = self.swell();
        [20.0 * swell, 15.0 * swell * swell]
    }

    /// Its middle, 20 over its place.
    pub fn middle() -> [f32; 3] {
        [0.0, 0.0, SUMMON_RISE]
    }
}
