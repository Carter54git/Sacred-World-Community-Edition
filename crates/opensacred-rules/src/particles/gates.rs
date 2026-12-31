//! The gates: the hell gates' rise, fall and head ([`HellgateUp`], [`HellgateDown`],
//! [`HellgateHead`]) and the stargates ([`Stargate`]) (docs/re/effects.md, "The hell gates", "The
//! stargates").

use super::*;

/// The hell gates' FX types (#2917; docs/re/effects.md, "The hell gates"): the gate up
/// (`FX_HELLGATE_UP`), the gate down (`FX_HELLGATE_DOWN`) and the gate's head
/// (`FX_HELLGATE_HEAD`).
pub const HELLGATE_UP: u32 = 1160;
pub const HELLGATE_DOWN: u32 = 1161;
pub const HELLGATE_HEAD: u32 = 1181;

/// The gate up's textures (`0x7BDF50`): its threads' glows and its pools' quads.
pub const GATE_UP_TEXTURES: [&str; 2] = ["PARTICLE_GLOW08", "PARTICLE_GLOW03"];
/// Its threads' half sides (`+0x20A8`…) and lengths, of the detail's factor
/// ([`interval_factor`]), and the height they reach.
const THREAD_HALVES: [f32; 15] = [
    20.0, 12.0, 10.0, 6.0, 4.0, 4.0, 4.0, 4.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0,
];
const THREAD_LENGTHS: [f32; 15] = [
    1000.0, 800.0, 800.0, 800.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0, 600.0,
    600.0, 600.0,
];
pub const THREAD_HEIGHT: f32 = 300.0;
/// A pool's half side for a thread's half side, and its colour (`0xFFA0A0FF`).
const POOL_SIZE: f32 = 4.5;
pub const GATE_POOL_COLOUR: [f32; 4] = [160.0 / 255.0, 160.0 / 255.0, 1.0, 1.0];
/// The gate up's fade a second once signalled (`0x7BDFF0`).
const GATE_UP_FADING: f32 = 0.07;
/// Its start (`0x7BE3A0`): the most distance of a thread's foot from its point; each thread's
/// rates `A`, `B` and `C`; and each of its waves' amplitude, frequency along the height and
/// speed; each rate and figure a base and the span of its roll.
const THREAD_FOOT: f32 = 50.0;
const THREAD_RATES: [(f32, f32); 3] = [(0.8, 0.2), (0.02, 0.0467), (2.2, 2.5)];
const THREAD_WAVES: [(f32, f32); 3] = [(5.0, 3.0), (0.006_67, 0.0333), (0.2, 2.5)];

/// A thread of light of the gate up (`0x7BE3A0`): its glows' half side, its length that sets how
/// many glows it draws, its foot's offset, its three rates `A`, `B`, `C`, and its ten waves along
/// each of x and y, each an amplitude, a frequency along the height and a speed.
#[derive(Clone, Debug, PartialEq)]
pub struct GateThread {
    pub half: f32,
    pub length: f32,
    pub foot: [f32; 2],
    pub rates: [f32; 3],
    pub waves: [[[f32; 3]; 10]; 2],
}

/// A glow of a thread: its place in the models' frame about the gate's point and its colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GateGlow {
    pub place: [f32; 3],
    pub colour: [f32; 4],
}

/// The gate up (`cParticleSystem_hellgate_up`): fifteen threads of light swaying over its point,
/// its clock, and its fade once the scripts signal it (`+0x305C`), which ends it at 0.
#[derive(Clone, Debug, PartialEq)]
pub struct HellgateUp {
    pub threads: Vec<GateThread>,
    pub clock: f32,
    pub fade: f32,
    pub signalled: bool,
}

impl HellgateUp {
    /// The gate at its start (`0x7BE3A0`), of the detail's factor `factor`: each thread's foot
    /// within [`THREAD_FOOT`] of its point at random, its rates and its waves rolled
    /// ([`THREAD_RATES`], [`THREAD_WAVES`]).
    pub fn new(factor: f32, dice: &mut impl Dice) -> Self {
        let threads = THREAD_HALVES
            .iter()
            .zip(THREAD_LENGTHS)
            .map(|(&half, length)| {
                let angle = std::f32::consts::TAU * dice.unit();
                let radius = THREAD_FOOT * dice.unit();
                let rates = THREAD_RATES.map(|(base, span)| base + span * dice.unit());
                let waves = [(); 2].map(|()| {
                    [(); 10].map(|()| THREAD_WAVES.map(|(base, span)| base + span * dice.unit()))
                });
                GateThread {
                    half,
                    length: factor * length,
                    foot: [radius * angle.cos(), radius * angle.sin()],
                    rates,
                    waves,
                }
            })
            .collect();
        Self {
            threads,
            clock: 0.0,
            fade: 1.0,
            signalled: false,
        }
    }

    /// The gate `dt` seconds on (`0x7BDFF0`): its clock, and once signalled its fade falling by
    /// 0.07 a second. Whether it lives: its fade above 0.
    pub fn update(&mut self, dt: f32) -> bool {
        self.clock += dt;
        if self.signalled {
            self.fade -= GATE_UP_FADING * dt;
        }
        self.fade >= 0.0
    }

    /// A thread's offset from the gate's point at the height `t` along it: its foot and the sum of
    /// its ten waves along each axis at the gate's clock.
    pub fn sway(&self, thread: &GateThread, t: f32) -> [f32; 2] {
        let tau = self.clock;
        let along = |axis: usize| {
            thread.foot[axis]
                + thread.waves[axis]
                    .iter()
                    .map(|[amplitude, frequency, speed]| {
                        amplitude * (frequency * t - speed * tau).sin()
                    })
                    .sum::<f32>()
        };
        [along(0), along(1)]
    }

    /// Whether a thread shows (`0x7BE060`): always before the signal; after it while
    /// `2(F − 0.5) + (sin Aτ + sin Bτ + sin Cτ)/3` holds at 0 or more, so that the threads blink
    /// out one by one as the fade falls.
    pub fn shows(&self, thread: &GateThread) -> bool {
        if !self.signalled {
            return true;
        }
        let tau = self.clock;
        let [a, b, c] = thread.rates;
        2.0 * (self.fade - 0.5) + ((a * tau).sin() + (b * tau).sin() + (c * tau).sin()) / 3.0 >= 0.0
    }

    /// A thread's glows (`0x7BE060`): `⌊L/s⌋` of them up its height, each swayed, of its colour
    /// `0.6 + 0.5·sin²(B t − C τ)` of (128, 128, 196); after the signal two dark gaps run up it,
    /// growing as the fade falls, where no glow shows.
    pub fn glows(&self, thread: &GateThread) -> Vec<GateGlow> {
        let tau = self.clock;
        let [a, b, c] = thread.rates;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a count of glows of 0 to some thousands, rounded down"
        )]
        let count = (thread.length / thread.half).floor().clamp(0.0, 60_000.0) as u16;
        let gaps = self.signalled.then(|| {
            let open = 1.0 - self.fade;
            [(50.0, 160.0), (133.0, 114.0)].map(|(speed, width): (f32, f32)| {
                let from = (speed * c * tau).rem_euclid(THREAD_HEIGHT);
                (from, from + width * a * open)
            })
        });
        let mut glows = Vec::new();
        for k in 0..count {
            let t = THREAD_HEIGHT * f32::from(k) / f32::from(count);
            if gaps.is_some_and(|gaps| gaps.iter().any(|&(from, to)| from < t && t < to)) {
                continue;
            }
            let [x, y] = self.sway(thread, t);
            let q = 0.6 + 0.5 * (b * t - c * tau).sin().powi(2);
            let red = (128.0 * q).floor() / 255.0;
            glows.push(GateGlow {
                place: [x, y, t],
                colour: [red, red, (196.0 * q).floor() / 255.0, 1.0],
            });
        }
        glows
    }

    /// A thread's pool of light on the ground under its foot: its centre and its half side.
    pub fn pool(&self, thread: &GateThread) -> ([f32; 3], f32) {
        let [x, y] = self.sway(thread, 0.0);
        ([x, y, 0.0], POOL_SIZE * thread.half)
    }
}

/// The gate down's texture (`0x7BEA70`), its grid of 2 × 2, its particles, and how fast its
/// sparks' turn grows, a second each second (`+0x20EC`, `+0x20F0`).
pub const GATE_DOWN_TEXTURE: &str = "particle_multi03";
pub const GATE_DOWN_GRID: u8 = 2;
const GATE_DOWN_COUNT: usize = 999;
const GATE_DOWN_SPIN_GROWTH: f32 = 2.5;

/// The gate down (`cParticleSystem_hellgate_down`): rings of sparks laid flat on the ground at its
/// point, spinning ever faster as they shrink, red laid over by their alpha four times in five,
/// yellow added the fifth; it never ends of itself, and loops the tentacles' sound
/// ([`GATE_DOWN_LOOP`]).
#[derive(Clone, Debug, PartialEq)]
pub struct HellgateDown {
    pub system: System,
}

/// The gate down's loop, `DEMON_TENTAKEL_LOOP` (`0x7BEBF0`).
pub const GATE_DOWN_LOOP: u32 = 2123;

impl Default for HellgateDown {
    fn default() -> Self {
        Self {
            system: System::new(GATE_DOWN_COUNT),
        }
    }
}

impl HellgateDown {
    /// Its two layers (`+0x20AC`, `+0x20CC`): the life −50 and the size −35 a second.
    pub fn layers() -> [Layer; 2] {
        [Layer {
            life: -50.0,
            size: -35.0,
            ..Layer::default()
        }; 2]
    }

    /// Its two blocks (`+0x20F4`, `+0x2158`): falling, the buoyancy 4; the size 140 ± 15; any
    /// angle, turning at 0.5 ± 0.15 a second; at its point; each of its layer's frame; one every
    /// 0.005 s at the detail 2.
    pub fn blocks() -> [Block; 2] {
        [Block {
            buoyancy: spread(4.0, 0.0),
            size: spread(140.0, 15.0),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            spin: spread(0.5, 0.15),
            interval: 0.005,
            frames: FRAME_OF_LAYER,
            ..Block::default()
        }; 2]
    }

    /// Its ramps (`0x763F50` at `+0x21BC` and `+0x25BC`): the layer 0's red pulsing dark and
    /// bright toward black, the layer 1's yellow fading in and darkening.
    pub fn ramps() -> [Ramp; 2] {
        let c = |r: f32, g: f32, b: f32, a: f32| [r / 255.0, g / 255.0, b / 255.0, a / 255.0];
        [
            Ramp::new(
                c(254.0, 9.0, 9.0, 89.0),
                &[
                    (c(99.0, 4.0, 4.0, 254.0), 80),
                    (c(199.0, 9.0, 9.0, 239.0), 50),
                    (c(49.0, 4.0, 4.0, 229.0), 50),
                    (c(0.0, 0.0, 0.0, 139.0), 76),
                ],
            ),
            Ramp::new(
                c(249.0, 208.0, 80.0, 0.0),
                &[
                    (c(249.0, 208.0, 80.0, 254.0), 20),
                    (c(219.0, 179.0, 64.0, 239.0), 160),
                    (c(79.0, 44.0, 14.0, 139.0), 76),
                ],
            ),
        ]
    }

    /// How its layers are drawn: the red laid over by its alpha, the yellow added.
    pub const BLENDS: [Blend; 2] = [Blend::Over, Blend::Add];

    /// The gate `dt` seconds on (`0x7BEB00`): its sparks aged, each one's turn growing by 2.5 a
    /// second each second (`0x764330`), and new ones emitted.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        let layers = Self::layers();
        self.system.update(dt, &layers);
        for particle in &mut self.system.particles {
            particle.spin += GATE_DOWN_SPIN_GROWTH * dt;
        }
        self.system
            .emit(&Self::blocks(), &layers, GATE_DOWN_COUNT, dice);
    }
}

/// The gate's head's textures (`0x7C6CA0`, `0x762E10`'s styles 3 and 9): its smoke's, of a grid
/// of 2 × 2, and its eyes' large and small glows'.
pub const GATE_HEAD_TEXTURES: [&str; 3] =
    ["PARTICLE_SMOKE03", "PARTICLE_GLOW01", "PARTICLE_GLOW08"];
pub const GATE_HEAD_GRID: u8 = 2;
const GATE_HEAD_COUNT: usize = 250;
/// Its two eyes' places about its point (`0xC2100000`…), and their pulse's rate a second.
const GATE_EYES: [[f32; 3]; 2] = [[-36.0, -257.0, 60.0], [57.0, -207.0, 60.0]];
const GATE_EYE_RATE: f32 = 0.945;
/// Its eyes' glows (its draw `0x7C6E00`): the large one's half side and its pulse's swing of it,
/// the small one's half side, the green and blue bytes of the large one's red and of the small
/// one's, and what the beat adds to them at its height.
const GATE_EYE_LARGE: (f32, f32) = (80.0, 0.2);
const GATE_EYE_SMALL: f32 = 17.0;
const GATE_EYE_REDS: [f32; 2] = [48.0, 112.0];
const GATE_EYE_BEAT: f32 = 16.0;
/// Its fade's fall at each run for each second of its clock once signalled (its run `0x7C6D30`).
const GATE_HEAD_FADING: f32 = 0.25;

/// An eye of the gate's head (`0x7C6E00`): its place about the head's point, its large glow's
/// half side and colour, and its small glow's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GateEye {
    pub place: [f32; 3],
    pub large: (f32, [f32; 4]),
    pub small: (f32, [f32; 4]),
}

/// The gate's head (`cParticleSystem_hellgate_head`): pale red smoke drifting before two pulsing
/// red eyes, its clock, and its fade once the scripts signal it.
#[derive(Clone, Debug, PartialEq)]
pub struct HellgateHead {
    pub system: System,
    pub clock: f32,
    pub fade: f32,
    pub signalled: bool,
}

impl Default for HellgateHead {
    fn default() -> Self {
        Self {
            system: System::new(GATE_HEAD_COUNT),
            clock: 0.0,
            fade: 1.0,
            signalled: false,
        }
    }
}

impl HellgateHead {
    /// Its layer (`+0x24B0`): the life −65 and the size +12 a second.
    pub fn layers() -> [Layer; 1] {
        [Layer {
            life: -65.0,
            size: 12.0,
            ..Layer::default()
        }]
    }

    /// Its block (`+0x24D0`): rising ever faster, the buoyancy −30; the size 25 ± 6; any angle,
    /// turning at 0 ± 1 a second; drifting toward the viewer and to the left; from a point before
    /// the eyes; a frame of four at random; one every 0.06 s at the detail 2.
    pub fn blocks() -> [Block; 1] {
        [Block {
            buoyancy: spread(-30.0, 0.0),
            size: spread(25.0, 6.0),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            spin: spread(0.0, 1.0),
            velocity: spread([-30.0, 60.0, 0.0], [6.0; 3]),
            offset: spread([-22.0, -113.0, 30.0], [5.0; 3]),
            interval: 0.06,
            frames: 4,
            ..Block::default()
        }]
    }

    /// Its ramp (`+0x20AC`): a pale red, its alpha up to 49 over 20 entries, held over 30, and
    /// gone over 206.
    pub fn ramp() -> Ramp {
        let red = |a: f32| [254.0 / 255.0, 99.0 / 255.0, 99.0 / 255.0, a / 255.0];
        Ramp::new(
            red(0.0),
            &[(red(49.0), 20), (red(49.0), 30), (red(0.0), 206)],
        )
    }

    /// The head `dt` seconds on (`0x7C6D30`): its clock; before the signal its smoke aged and
    /// emitted; after it the smoke stands, and its fade falls by a quarter of its whole clock at
    /// each run, not of the frame's time, so that a head signalled after 4 s goes at once.
    /// Whether it lives: its fade at 0 or above.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) -> bool {
        self.clock += dt;
        if self.signalled {
            self.fade -= GATE_HEAD_FADING * self.clock;
            return self.fade >= 0.0;
        }
        let layers = Self::layers();
        self.system.update(dt, &layers);
        self.system
            .emit(&Self::blocks(), &layers, GATE_HEAD_COUNT, dice);
        true
    }

    /// Its two eyes at its clock (`0x7C6E00`): each a large glow pulsing by the sine of
    /// [`GATE_EYE_RATE`] times its clock ([`GATE_EYE_LARGE`]) and a small one
    /// ([`GATE_EYE_SMALL`]), both by the fade, in reds ([`GATE_EYE_REDS`]) brightening by the
    /// beat of that phase ([`GATE_EYE_BEAT`], `0x768600`).
    pub fn eyes(&self) -> [GateEye; 2] {
        let phase = GATE_EYE_RATE * self.clock;
        let b = beat(phase);
        let channel = |base: f32| (base + GATE_EYE_BEAT * b).round() / 255.0;
        let (half, swing) = GATE_EYE_LARGE;
        let large = half * (1.0 + swing * phase.sin()) * self.fade;
        let [large_red, small_red] = GATE_EYE_REDS.map(channel);
        GATE_EYES.map(|place| GateEye {
            place,
            large: (large, [1.0, large_red, large_red, 1.0]),
            small: (GATE_EYE_SMALL * self.fade, [1.0, small_red, small_red, 1.0]),
        })
    }
}

/// The slots of a stargate's pictures, among which its start (`0x780BB0`, `0x7C6BE0`) and its run
/// roll ([`STARGATE_PICTURES`]).
pub(super) const STARGATE_SLOTS: usize = 16;
/// The stargates' pictures (802 `0x77FBE0`, 1180 `0x7C5C10`): the world map's sectors' pictures
/// that their windows show, [`STARGATE_SLOTS`] each, the add-on's seven with repeats.
pub const STARGATE_PICTURES: [[&str; STARGATE_SLOTS]; 2] = [
    [
        "MINIMAP058028",
        "MINIMAP063031",
        "MINIMAP049032",
        "MINIMAP034035",
        "MINIMAP061032",
        "MINIMAP044044",
        "MINIMAP044043",
        "MINIMAP044042",
        "MINIMAP044041",
        "MINIMAP045044",
        "MINIMAP050036",
        "MINIMAP050035",
        "MINIMAP050037",
        "MINIMAP051034",
        "MINIMAP051035",
        "MINIMAP051036",
    ],
    [
        "MINIMAP005005",
        "MINIMAP005026",
        "MINIMAP024018",
        "MINIMAP033009",
        "MINIMAP027022",
        "MINIMAP009015",
        "MINIMAP050070",
        "MINIMAP005005",
        "MINIMAP005026",
        "MINIMAP024018",
        "MINIMAP033009",
        "MINIMAP027022",
        "MINIMAP009015",
        "MINIMAP050070",
        "MINIMAP027022",
        "MINIMAP024018",
    ],
];
/// Their whirls' textures, a gate's and an add-on gate's: the blended and the added.
pub const STARGATE_WHIRLS: [[&str; 2]; 2] =
    [["FX_WHIRL01", "FX_WHIRL02"], ["FX_WHIRL03", "FX_WHIRL04"]];
/// How high over its point a gate's middle stands, in the models' units.
pub const STARGATE_HIGH: f32 = 95.0;
/// The world's light about a gate (`+0x9C`, its constructors' `0x7801BF` and `0x7C61EF`).
pub const STARGATE_LIGHT: f32 = 200.0;
/// Its window's grid: its columns and its rows.
pub const STARGATE_COLUMNS: u16 = 20;
pub const STARGATE_ROWS: u16 = 34;
/// Its whirls' alphas (`0x8FFFFFFF`, `0xAFFFFFFF`).
pub const STARGATE_WHIRL_ALPHAS: [f32; 2] = [143.0 / 255.0, 175.0 / 255.0];
/// The direction of the light that shades its window's ripples (`0x897EB8`).
pub(super) const STARGATE_SHADE: [f32; 3] = [2.0 / 3.0, -2.0 / 3.0, 1.0 / 3.0];
/// The most of a picture's levels and of its window's fades, a picture's level as it is shown
/// whole (its start `0x780BB0`, `0x7C6BE0`; its constructor `0x77FBE0`'s fades).
const STARGATE_WHOLE: u8 = 15;
/// Its whirls' turns at its start, in radians (its start's).
const STARGATE_WHIRLS_START: f32 = std::f32::consts::FRAC_PI_4;
/// Its run (`0x780450`, `0x7C6480`): the longest frame it runs, in seconds; its ripples' phase a
/// second; its growth a second; the clock's times at which the next picture starts to fade in, the
/// shown one to fade out, and the next is shown; and the levels a second of a fade.
const STARGATE_LONGEST_FRAME: f32 = 1.0;
const STARGATE_RIPPLE_RATE: f32 = 5.0;
const STARGATE_GROWS: f32 = 0.5;
const STARGATE_FADES: [f32; 3] = [3.0, 4.0, 5.0];
const STARGATE_FADE_RATE: f32 = 15.9;
/// Its whirls' turns a second over its growth, and the growth at or below which they take the
/// rate that follows in place of it (its run's).
const STARGATE_WHIRL_TURNS: [f32; 2] = [0.3, 0.4];
const STARGATE_SMALL: (f32, f32) = (0.1, 0.1);
/// Its window's fade by a vertex's distance from the capsule's spine (its constructor
/// `0x77FBE0`): the spine's column, its ends' rows, the distance in the grid's steps beyond which
/// a vertex is clear, and the fade a step within it.
const STARGATE_SPINE: f32 = 9.5;
const STARGATE_SPINE_ENDS: [u16; 2] = [10, 24];
const STARGATE_FADE_REACH: f32 = 10.0;
const STARGATE_FADE_STEP: f32 = 3.2;
/// Its window's ripples (`0x7802A0`): their centre in the grid's steps, their height toward the
/// viewer and their rings' rate along the distance; and the grey of the shading's middle (the
/// float at `0x8907BC`).
const STARGATE_RIPPLE_CENTRE: [f32; 2] = [9.5, 17.0];
const STARGATE_RIPPLE: (f32, f32) = (5.0, 2.0);
const STARGATE_GREY: f32 = 127.9;
/// Its window's vertices (its constructor `0x77FBE0`): a step of the grid in the models' units,
/// the column and the row at the gate's middle, the steps of the texture's whole width and
/// height, and a vertex's alpha of 255 a level of its picture and a step of its fade.
const STARGATE_STEP: f32 = 6.0;
const STARGATE_MIDDLE: [f32; 2] = [10.0, 17.0];
const STARGATE_TEXTURE_STEPS: f32 = 33.0;
const STARGATE_ALPHA: f32 = 1.133_333_4;

/// The level 0 to [`STARGATE_WHOLE`] that `value` truncates to.
fn truncated_level(value: f32) -> u8 {
    (0..=STARGATE_WHOLE)
        .rev()
        .find(|&level| f32::from(level) <= value)
        .unwrap_or(0)
}

/// A gate's window's vertex: its place in the gate's own frame (the models' axes, its middle at
/// the origin, not yet scaled), its texture's coordinates, and its colour in its two copies, the
/// picture shown and the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GateVertex {
    pub place: [f32; 3],
    pub uv: [f32; 2],
    pub colours: [[f32; 4]; 2],
}

/// A stargate (802, `cParticleSystem_stargate`, and the add-on's 1180, `0x780BB0`, `0x780450`,
/// `0x780790`): an upright window facing the viewer, 114 by 198, of a world map's picture, its
/// edges fading in a capsule, its ripples running out from its middle; its picture changes at the
/// end of each cycle of [`STARGATE_FADES`], the next fading in and then the shown out; two whirls
/// turn about it in an ellipse of 250 by 440; it grows from nothing by [`STARGATE_GROWS`] a
/// second.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Stargate {
    pub(super) clock: f32,
    /// Its ripples' phase, by [`STARGATE_RIPPLE_RATE`] a second (`+0x20AC`).
    phase: f32,
    /// Its growth, from 0 to 1 by [`STARGATE_GROWS`] a second (`+0x20B8`).
    growth: f32,
    pub(super) state: u8,
    /// The pictures shown and next, of [`STARGATE_SLOTS`] (`+0x20C4`, `+0x20C8`).
    #[serde(with = "crate::fixed::array2")]
    pub pictures: [usize; 2],
    /// Their levels, 0 to [`STARGATE_WHOLE`] (`+0x20CC`, `+0x20D0`).
    pub levels: [u8; 2],
    /// Its whirls' turns (`+0x20B0`, `+0x20B4`).
    pub turns: [f32; 2],
}

impl Stargate {
    /// A gate as it starts, its two pictures rolled, the shown one whole.
    pub fn new(dice: &mut impl Dice) -> Self {
        Self {
            clock: 0.0,
            phase: 0.0,
            growth: 0.0,
            state: 0,
            pictures: [0, 0].map(|_| Self::picture(dice)),
            levels: [STARGATE_WHOLE, 0],
            turns: [STARGATE_WHIRLS_START; 2],
        }
    }

    /// A picture's slot rolled by `dice`, of [`STARGATE_SLOTS`].
    fn picture(dice: &mut impl Dice) -> usize {
        let slots = u32::try_from(STARGATE_SLOTS).unwrap_or(u32::MAX);
        usize::try_from(dice.below(slots)).unwrap_or(0)
    }

    /// Its scale, `sin(g·π/2)` of its growth `g` (`0x6539D0`).
    pub fn scale(&self) -> f32 {
        (self.growth * std::f32::consts::FRAC_PI_2).sin()
    }

    /// A run of `dt` seconds (none past [`STARGATE_LONGEST_FRAME`]): its ripples run, it grows,
    /// its pictures change at [`STARGATE_FADES`], and its whirls turn by [`STARGATE_WHIRL_TURNS`]
    /// a second, faster while it is small.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        if dt > STARGATE_LONGEST_FRAME {
            return;
        }
        let level = |share: f32| truncated_level(share * STARGATE_FADE_RATE);
        let [fade_in, fade_out, shown] = STARGATE_FADES;
        self.clock += dt;
        self.phase += STARGATE_RIPPLE_RATE * dt;
        if self.phase > std::f32::consts::TAU {
            self.phase -= std::f32::consts::TAU;
        }
        if self.growth < 1.0 {
            self.growth = (self.growth + STARGATE_GROWS * dt).min(1.0);
        }
        match self.state {
            0 if self.clock > fade_in => self.state = 1,
            1 => {
                self.levels[1] = level(self.clock - fade_in);
                if self.clock > fade_out {
                    self.levels[1] = STARGATE_WHOLE;
                    self.state = 2;
                }
            }
            2 => {
                self.levels[0] = level(shown - self.clock);
                if self.clock > shown {
                    self.levels = [STARGATE_WHOLE, 0];
                    self.pictures[0] = self.pictures[1];
                    self.pictures[1] = Self::picture(dice);
                    self.clock = 0.0;
                    self.state = 0;
                }
            }
            _ => {}
        }
        let (small, slow) = STARGATE_SMALL;
        let rate = if self.growth <= small {
            slow
        } else {
            1.0 / self.growth
        };
        for (turn, turns) in self.turns.iter_mut().zip(STARGATE_WHIRL_TURNS) {
            *turn += turns * rate * dt;
        }
    }

    /// The fade of its window's vertex in the column `i` and the row `j`, 0 to
    /// [`STARGATE_WHOLE`] (`0x77FBE0`): [`STARGATE_FADE_STEP`] a step of the distance within
    /// [`STARGATE_FADE_REACH`] of the capsule's spine, the segment of [`STARGATE_SPINE`]'s column
    /// between [`STARGATE_SPINE_ENDS`]' rows, truncated; none beyond it.
    pub fn mask(i: u16, j: u16) -> u8 {
        let [top, bottom] = STARGATE_SPINE_ENDS;
        let x = f32::from(i) - STARGATE_SPINE;
        let d = if j < top {
            (x * x + (f32::from(j) - f32::from(top)).powi(2)).sqrt()
        } else if j >= bottom {
            (x * x + (f32::from(j) - f32::from(bottom)).powi(2)).sqrt()
        } else {
            x.abs()
        };
        if d > STARGATE_FADE_REACH {
            return 0;
        }
        truncated_level(STARGATE_FADE_STEP * (STARGATE_FADE_REACH - d))
    }

    /// Its window's vertices, row by row (`0x7802A0`): each [`STARGATE_STEP`] a step about
    /// [`STARGATE_MIDDLE`], its ripple toward the viewer `A·cos(k·r − t)` ([`STARGATE_RIPPLE`]),
    /// `r` its distance in steps from [`STARGATE_RIPPLE_CENTRE`], `t` the phase; its grey the
    /// shading of a slope of `sin(r − t)` under the light about [`STARGATE_GREY`]; its alpha the
    /// level of its copy's picture times its fade ([`STARGATE_ALPHA`]).
    pub fn window(&self) -> Vec<GateVertex> {
        let t = self.phase;
        let [centre_i, centre_j] = STARGATE_RIPPLE_CENTRE;
        let [middle_i, middle_j] = STARGATE_MIDDLE;
        let (height, rings) = STARGATE_RIPPLE;
        let mut vertices = Vec::with_capacity(usize::from(STARGATE_COLUMNS * STARGATE_ROWS));
        for j in 0..STARGATE_ROWS {
            for i in 0..STARGATE_COLUMNS {
                let (dx, dy) = (f32::from(i) - centre_i, f32::from(j) - centre_j);
                // Its exact distance (docs/decisions/drawing.md, "Stargates' ripples by the exact
                // distance").
                let r = (dx * dx + dy * dy).sqrt();
                let slope = (r - t).sin() / r.max(f32::EPSILON);
                let normal = [-dx * slope, -1.0, -dy * slope];
                let length = normal.iter().map(|v| v * v).sum::<f32>().sqrt();
                let lit: f32 = normal
                    .iter()
                    .zip(STARGATE_SHADE)
                    .map(|(n, l)| n / length * l)
                    .sum();
                let grey = (STARGATE_GREY * (1.0 + lit)).trunc().clamp(0.0, 255.0) / 255.0;
                let mask = f32::from(Self::mask(i, j));
                let colours = self.levels.map(|level| {
                    let alpha = (f32::from(level) * mask * STARGATE_ALPHA).trunc() / 255.0;
                    [grey, grey, grey, alpha]
                });
                vertices.push(GateVertex {
                    place: [
                        STARGATE_STEP * (f32::from(i) - middle_i),
                        height * (rings * r - t).cos(),
                        STARGATE_STEP * (f32::from(j) - middle_j),
                    ],
                    uv: [
                        f32::from(i) / STARGATE_TEXTURE_STEPS,
                        1.0 - f32::from(j) / STARGATE_TEXTURE_STEPS,
                    ],
                    colours,
                });
            }
        }
        vertices
    }

    /// Its window's triangles over [`Self::window`]'s vertices.
    pub fn triangles() -> Vec<u32> {
        let columns = u32::from(STARGATE_COLUMNS);
        let mut indices = Vec::new();
        for j in 0..u32::from(STARGATE_ROWS) - 1 {
            for i in 0..columns - 1 {
                let v = i + columns * j;
                indices.extend([v, v + columns, v + 1, v + 1, v + columns, v + columns + 1]);
            }
        }
        indices
    }

    /// The corners of its whirl `k` in the gate's frame, about its middle, in the order of a
    /// quad's bottom left, top left, top right and bottom right of the texture: each at
    /// `(125·sin(a), 0, 220·cos(a))` for its turn `a` and its corner's quarter.
    pub fn whirl(&self, k: usize) -> [[f32; 3]; 4] {
        let turn = self.turns.get(k).copied().unwrap_or(0.0);
        let corner = |quarter: f32| {
            let a = turn + quarter * std::f32::consts::FRAC_PI_2;
            [125.0 * a.sin(), 0.0, 220.0 * a.cos()]
        };
        // The strip's (0, 1), (0, 0), (1, 1), (1, 0) at the quarters 0, 1, 3 and 2.
        [corner(0.0), corner(1.0), corner(2.0), corner(3.0)]
    }
}
