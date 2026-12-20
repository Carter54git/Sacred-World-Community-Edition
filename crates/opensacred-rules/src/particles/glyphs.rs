//! The Underworld's glyphs and the temple door's spikes: [`UwGlyph`], [`GlyphFire`] and
//! [`DoorSpikes`] (docs/re/effects.md, "The Underworld's glyphs").

use super::*;

/// The Underworld's FX types of its main quests 52 and 53 (#2918; docs/re/effects.md, "The
/// Underworld's glyphs"): the temple door's spikes, the four locks' glyphs (their variant the type
/// less 1175) and the glyphs' fire.
pub const DOOR_SPIKES: u32 = 1174;
pub const UW_GLYPHS: std::ops::RangeInclusive<u32> = 1175..=1178;
pub const UW_GLYPH_FIRE: u32 = 1179;

/// The textures' offsets of a glyph's model and of the fire's at the clock `t`, its two passes'
/// (the texture transform's translation, `0x898DC0`, `0x8990F0`): `(sin 0.285t, cos 0.193t)`, the
/// Dwarf's burrowing's lit pass's too, and `(sin 0.063t, cos 0.143t)`.
pub fn glyph_offsets(t: f32) -> [[f32; 2]; 2] {
    [
        [(0.285 * t).sin(), (0.193 * t).cos()],
        [(0.063 * t).sin(), (0.143 * t).cos()],
    ]
}

/// The temple door's spikes' model (`0x7C4470`), how many of the ten made are drawn, and their
/// tilt of the model's up toward its +x before each one's turn (`0x653850`).
pub const DOOR_SPIKE_MODEL: &str = "DOOR_SPIKE.GRN";
pub const DOOR_SPIKE_TEXTURE: &str = "door_spike";
const SPIKES_DRAWN: u8 = 6;
pub const SPIKE_TILT: f32 = 0.6;
/// A pair of the door's spikes' step along the models' (1, 1) from the system's point, and the
/// size of its first pair and what each next adds (its start `0x7C4780`).
const SPIKE_STEP: f32 = 13.0;
const SPIKE_SIZES: (f32, f32) = (7.0, 2.7);
/// The turns about the upright of the forward spikes and of the back ones, in radians (its draw
/// `0x7C45C0`).
const SPIKE_TURNS: [f32; 2] = [
    3.0 * std::f32::consts::FRAC_PI_4,
    -std::f32::consts::FRAC_PI_4,
];

/// A spike of the door (`+0x20AC`, `+0x20D8`): its size, the model's scale at its whole growth;
/// its foot's offset from the system's point along the models' diagonal (1, 1); and its turn about
/// the upright after its tilt (`0x653790`), so that each leans in over the middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorSpike {
    pub size: f32,
    pub offset: [f32; 2],
    pub turn: f32,
}

/// The temple door's spikes (`cParticleSystem_doorspikes`): their growth from the ground, and
/// their state: growing for a second, standing until the scripts signal them, then sinking for a
/// second and gone.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DoorSpikes {
    pub growth: f32,
    pub sinking: bool,
    pub signalled: bool,
}

impl DoorSpikes {
    /// The spikes `dt` seconds on (`0x7C4520`): grown by the time to 1; then, once signalled (a
    /// signal while they grow waits), sinking by the time, and gone below 0. Whether they stand.
    pub fn update(&mut self, dt: f32) -> bool {
        if self.sinking {
            self.growth -= dt;
            return self.growth >= 0.0;
        }
        if self.growth < 1.0 {
            self.growth = (self.growth + dt).min(1.0);
        } else if self.signalled {
            self.sinking = true;
        }
        true
    }

    /// The spikes drawn ([`SPIKES_DRAWN`]; `0x7C4780`, `0x7C45C0`): the `i`-th's size by its
    /// pair `⌊i/2⌋` ([`SPIKE_SIZES`]), at `⌊i/2⌋ + 0.5` steps ([`SPIKE_STEP`]) along (1, 1), the
    /// even ones forward and the odd ones back, each turned by its side's of [`SPIKE_TURNS`].
    pub fn spikes() -> Vec<DoorSpike> {
        let (first, step) = SPIKE_SIZES;
        (0..SPIKES_DRAWN)
            .map(|i| {
                let pair = f32::from(i / 2);
                let along = SPIKE_STEP * (pair + 0.5);
                let forward = i % 2 == 0;
                DoorSpike {
                    size: first + step * pair,
                    offset: if forward {
                        [along, along]
                    } else {
                        [-along, -along]
                    },
                    turn: SPIKE_TURNS[usize::from(!forward)],
                }
            })
            .collect()
    }
}

/// A glyph's models by its variant (`0x7C5100`), its textures (`0x7C4A00`): its model's in place
/// of its own and its rings', and its model's scale, lift and grey (`0x80808080`); its rings'
/// lift, half width, colour (`0xFF644B00`) and count; its glow's half side and colour
/// (`0xFF5E4700`).
pub const UW_GLYPH_MODELS: [&str; 4] = ["GLYPH_A.GRN", "GLYPH_B.GRN", "GLYPH_C.GRN", "GLYPH_D.GRN"];
pub const UW_GLYPH_TEXTURES: [&str; 3] =
    ["FX_MULTITEXBASE06", "fx_demonform_demon", "PARTICLE_GLOW03"];
pub const UW_GLYPH_SCALE: f32 = 0.35;
pub const UW_GLYPH_LIFT: f32 = 140.0;
pub const UW_GLYPH_GREY: f32 = 128.0 / 255.0;
pub const UW_RING_LIFT: f32 = 145.0;
pub const UW_RING_HALF: f32 = 3.0;
pub const UW_RING_COLOUR: [f32; 4] = [100.0 / 255.0, 75.0 / 255.0, 0.0, 1.0];
const UW_RINGS: usize = 20;
const UW_RING_POINTS: usize = 9;
pub const UW_GLOW_HALF: f32 = 100.0;
pub const UW_GLOW_COLOUR: [f32; 4] = [94.0 / 255.0, 71.0 / 255.0, 0.0, 1.0];
/// A ring's speed, in half turns a second, and its radius: each a base and the span of its roll
/// (the start `0x7C5100`).
const UW_RING_SPEED: (f32, f32) = (-0.45, -0.8);
const UW_RING_RADIUS: (f32, f32) = (10.0, 5.0);
/// The steps of a half turn from one of a ring's points to the next, its radius's factor, and its
/// height's step by its index and the index at its height 0 (the draw `0x7C4C10`).
const UW_RING_STEPS: f32 = 9.0;
const UW_RING_WIDENS: f32 = 1.2;
const UW_RING_HEIGHT: (f32, f32) = (2.0, 10.0);

/// A lock's glyph (`cParticleSystem_uw_glyph`): its clock, its model's turn, and its twenty
/// rings' speeds and radii.
#[derive(Clone, Debug, PartialEq)]
pub struct UwGlyph {
    pub clock: f32,
    pub phase: f32,
    pub rings: [[f32; 2]; UW_RINGS],
}

impl UwGlyph {
    /// The glyph at its start (`0x7C5100`): each ring's speed and radius rolled in that order
    /// ([`UW_RING_SPEED`], [`UW_RING_RADIUS`]).
    pub fn new(dice: &mut impl Dice) -> Self {
        let rings = [(); UW_RINGS].map(|()| {
            let (speed, span) = UW_RING_SPEED;
            let speed = speed + span * dice.unit();
            let (radius, span) = UW_RING_RADIUS;
            let radius = radius + span * dice.unit();
            [speed, radius]
        });
        Self {
            clock: 0.0,
            phase: 0.0,
            rings,
        }
    }

    /// The glyph `dt` seconds on (`0x7C4B40`): its clock, and its model's turn a radian a second,
    /// wrapped at a whole turn. It never ends.
    pub fn update(&mut self, dt: f32) {
        self.clock += dt;
        self.phase = (self.phase + dt).rem_euclid(std::f32::consts::TAU);
    }

    /// The ring `k`'s points about the glyph's rings' lift: an arc of its radius times
    /// [`UW_RING_WIDENS`], its points a half turn over [`UW_RING_STEPS`] apart, at its height by
    /// `k` ([`UW_RING_HEIGHT`]), turning at its speed times π a second.
    pub fn ring(&self, k: usize) -> [[f32; 3]; UW_RING_POINTS] {
        let [speed, radius] = self.rings.get(k).copied().unwrap_or([0.0; 2]);
        let (step, middle) = UW_RING_HEIGHT;
        let height = step * (f32::from(u8::try_from(k).unwrap_or(0)) - middle);
        std::array::from_fn(|j| {
            let share = f32::from(u8::try_from(j).unwrap_or(0)) / UW_RING_STEPS;
            let angle = (share + speed * self.clock) * std::f32::consts::PI;
            [
                UW_RING_WIDENS * radius * angle.cos(),
                UW_RING_WIDENS * radius * angle.sin(),
                height,
            ]
        })
    }

    /// A ring's band facing the camera (`0x7C4C10`): at each point the pair 3 to each side of it,
    /// across the band's way and the view's, the last point taking the one before's.
    pub fn band(points: &[[f32; 3]; UW_RING_POINTS]) -> [[[f32; 3]; 2]; UW_RING_POINTS] {
        let across = |j: usize| {
            let [a, b] = [points[j], points[j + 1]];
            let [x, y, z] = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            // The way × the view's (0, −2, −1) in the models' frame (`0x89094C`, `0x89074C`).
            let n = [2.0 * z - y, x, -2.0 * x];
            let length = n.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-6);
            n.map(|v| UW_RING_HALF * v / length)
        };
        std::array::from_fn(|j| {
            let n = across(j.min(UW_RING_POINTS - 2));
            let p = points[j];
            [
                [p[0] + n[0], p[1] + n[1], p[2] + n[2]],
                [p[0] - n[0], p[1] - n[1], p[2] - n[2]],
            ]
        })
    }
}

/// The glyphs' fire's model, its textures (its model's two passes' and its glows'), and its
/// model's scale and lift (`0x7C54C0`, `0x7C5680`).
pub const UW_FIRE_MODEL: &str = "FIRE-GLYPH.GRN";
pub const UW_FIRE_TEXTURES: [&str; 3] =
    ["FX_MULTITEXBASE03", "FX_MULTITEXBASE06", "PARTICLE_GLOW03"];
pub const UW_FIRE_SCALE: f32 = 0.16;
pub const UW_FIRE_LIFT: f32 = 130.0;
const UW_FIRE_COUNT: usize = 300;

/// The glyphs' fire (`cParticleSystem_uw_glyph_fire`): its glows about its sign, its clock and
/// its model's turn; it never ends of itself.
#[derive(Clone, Debug, PartialEq)]
pub struct GlyphFire {
    pub system: System,
    pub phase: f32,
}

impl Default for GlyphFire {
    fn default() -> Self {
        Self {
            system: System::new(UW_FIRE_COUNT),
            phase: 0.0,
        }
    }
}

impl GlyphFire {
    /// Its layer (`+0x24AC`): the life −150 a second.
    pub fn layers() -> [Layer; 1] {
        [Layer {
            life: -150.0,
            ..Layer::default()
        }]
    }

    /// Its block (`+0x24CC`): the size 20 ± 5, still, within (25, 25, 45) of 128 over its point,
    /// one every 0.015 s at the detail 2.
    pub fn blocks() -> [Block; 1] {
        [Block {
            size: spread(20.0, 5.0),
            offset: spread([0.0, 0.0, 128.0], [25.0, 25.0, 45.0]),
            interval: 0.015,
            ..Block::default()
        }]
    }

    /// Its ramp (`+0x20AC`): from black up to a faint red over 40 entries, to a faint orange over
    /// 160 and back to black over 56, its alpha 0 throughout.
    pub fn ramp() -> Ramp {
        Ramp::new(
            [0.0; 4],
            &[
                ([0.125, 0.011_718_75, 0.001_953_125, 0.0], 40),
                ([0.125, 0.042_968_75, 0.003_906_25, 0.0], 160),
                ([0.0; 4], 56),
            ],
        )
    }

    /// The fire `dt` seconds on (`0x7C5600`): its model's turn a radian a second, wrapped at a
    /// whole turn, and its glows aged and emitted.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        self.phase = (self.phase + dt).rem_euclid(std::f32::consts::TAU);
        let layers = Self::layers();
        self.system.update(dt, &layers);
        self.system
            .emit(&Self::blocks(), &layers, UW_FIRE_COUNT, dice);
    }
}
