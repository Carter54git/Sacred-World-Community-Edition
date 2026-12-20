//! The Daemon's and the big demons' sights: the call of death's sign ([`DoomSign`]), the Daemon's
//! form ([`DemonForm`]), the demon fire ([`DemonFire`]), the hell disk ([`HellDisk`]), the big
//! demons' death ([`DemonDeath`]) and the big demon's illusion ([`illusion_grey`])
//! (docs/re/effects.md, "The call of death's sign", "The Daemon's forms", "The demon fire", "The
//! hell disk", "The big demons' death", "The big demon's illusion").

use super::*;

/// The call of death's sign at a kill, its texture (`+0x20B0`).
pub const DOOM_SIGN_TEXTURE: &str = "fx_transdim_sign";

/// The Daemon's call of death's sign at a kill (1010, `cParticleSystem_callofdeath`, its start
/// `0x7AFD70`, run `0x7AFC10` and draw `0x7AFC60`; docs/re/effects.md, "The call of death's
/// sign"): at the corpse of each creature killed by one who holds the call of death, flat on the
/// ground, its sign of the half side 1.4 times the dead type's size three times over, each turned
/// the less the later it is drawn, braking, fading from the third on over 1.76 s.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DoomSign {
    clock: f32,
    fade: f32,
    size: f32,
}

impl DoomSign {
    /// A sign at the corpse of a type of the size `size` (`items.pak +0x14`, 50 for 0), of the fade
    /// 3.
    pub fn new(size: f32) -> Self {
        Self {
            clock: 0.0,
            fade: 3.0,
            size,
        }
    }

    /// A run of `dt` seconds: its clock on, its fade down by 1.7 a second.
    pub fn update(&mut self, dt: f32) {
        self.clock += dt;
        self.fade = (self.fade - 1.7 * dt).max(0.0);
    }

    /// Whether its fade is gone.
    pub fn done(&self) -> bool {
        self.fade <= 0.0
    }

    /// Its signs' half side, 1.4 times its size.
    pub fn half(&self) -> f32 {
        1.4 * self.size
    }

    /// Its signs, each its turn and its alpha, none at its first: `⌊f⌋` whole, the `j`-th turned
    /// by `0.3/(t + 0.2·j)`, and one more of the alpha of the fade's fraction, `⌊255·frac f⌋`,
    /// turned a step further.
    pub fn signs(&self) -> Vec<(f32, f32)> {
        if self.clock == 0.0 {
            return Vec::new();
        }
        let whole = self.fade.trunc();
        let last = ((self.fade - whole) * 255.0).trunc() / 255.0;
        let mut at = self.clock;
        let mut signs = Vec::new();
        for _ in 0..whole_count(whole) {
            signs.push((0.3 / at, 1.0));
            at += 0.2;
        }
        signs.push((0.3 / at, last));
        signs
    }
}

/// A count of whole signs, the fade's whole part (0 to 3).
fn whole_count(whole: f32) -> u8 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a fade of 0 to 3, its whole part, as `__ftol` takes it"
    )]
    let count = whole.clamp(0.0, 3.0) as u8;
    count
}

/// The Daemon's forms' look's textures (1014, `0x7B1D50`): its crest's three ray bursts, one of
/// them at random in each of its seven squares, its ribbons' streak and its flares'.
pub const DEMON_FORM_CRESTS: [&str; 3] = ["FX_PUNK_1", "FX_PUNK_2", "FX_PUNK_3"];
pub const DEMON_FORM_RIBBON: &str = "FX_DEMONFORM_DEMON";
pub const DEMON_FORM_FLARE: &str = "PARTICLE_FLARE04";
/// Its crest's squares and its rings' points.
pub const DEMON_FORM_SQUARES: usize = 7;
const DEMON_FORM_POINTS: usize = 9;
/// Its ribbons' half width and its flares' half side (its draw `0x7B2230`: the floats at
/// `0x890768` and `0x890918`).
pub const DEMON_FORM_RIBBON_HALF: f32 = 3.0;
pub const DEMON_FORM_FLARE_HALF: f32 = 8.0;
/// How high over the head its crest stands (the float at `0x890918`).
pub const DEMON_FORM_CREST_HIGH: f32 = 8.0;
/// The line of sight across which its ribbons spread, in the models' frame (the floats at
/// `0x89074C` and `0x89094C`).
const DEMON_FORM_SIGHT: [f32; 3] = [0.0, -2.0, -1.0];
/// Its crest's squares (its draw `0x7B2230`): their half side's factor `H` of the growth, its
/// pulse `a + b·sin(t + c·k)` (the floats at `0x897814`, `0x8909A8`, `0x890670`, `0x890820`).
const DEMON_FORM_CREST_HALF: f32 = 13.0;
const DEMON_FORM_CREST_PULSE: [f32; 3] = [1.5, 0.5, 0.8];
/// The share of its light's colour in a square, `a + b·(1 + sin(c·t + d·k))` (the floats at
/// `0x8907D8`, `0x8907E4` and `0x898C0C`, the `d` the pulse's `0x8909A8`).
const DEMON_FORM_CREST_SHARE: [f32; 4] = [0.2, 0.3, 2.4, 1.5];
/// The square in the middle of the fan, and the squares a radian of the fan spans (its draw's).
const DEMON_FORM_FAN: (f32, f32) = (3.0, 17.0);

/// Its three rings' figures (`+0x2228`): their heads' turns `A`, their tails' spread `B`, the
/// periods and the swings of their heights `C`, `D` about `E`, and of their radii `F`, `G` about
/// `H`.
const DEMON_FORM_RINGS: [[f32; 8]; 3] = [
    [2.0, 0.6, 0.354_63, 1.2, -0.7, 1.463, 7.0, 18.0],
    [1.7, 0.5, 0.635_1, 1.1, -0.9, 1.946, 5.0, 16.0],
    [1.5, 0.65, 0.275_5, 1.05, -0.78, 1.102, 5.8, 17.0],
];

/// The Daemon's form's look (1014, `cParticleSystem_demonform`, `0x7B27D0`, `0x7B20F0`,
/// `0x7B2230`), at her head while a form of 1097 to 1100 holds: three comets of its colour
/// whirling about her, each a ribbon of nine points along its head's path led by a flare, and a
/// crest of seven ray bursts fanned over her head, growing over 2 s and pulsing; it goes at once
/// at its seconds' end.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DemonForm {
    pub clock: f32,
    growth: f32,
    seconds: f32,
    variant: u8,
}

impl DemonForm {
    /// The look of the variant of a form: 3 of 1097, 2 of 1098, 1 of 1099, 0 of 1100
    /// (`0x51A4EB`).
    pub fn variant_of(art: u16) -> u8 {
        match art {
            1097 => 3,
            1098 => 2,
            1099 => 1,
            _ => 0,
        }
    }

    /// The look of `variant` for `seconds` (the event's `+0x48`).
    pub fn new(variant: u8, seconds: f32) -> Self {
        Self {
            clock: 0.0,
            growth: 0.0,
            seconds,
            variant,
        }
    }

    /// Its ribbons' and flares' colour (`+0x20D8`): the energy's pale blue, the poison's green,
    /// the fire's orange, the physical's white.
    pub fn colour(&self) -> [f32; 4] {
        let [r, g, b] = match self.variant {
            0 => [116, 190, 255],
            1 => [107, 255, 128],
            2 => [255, 170, 101],
            _ => [255, 255, 255],
        }
        .map(|c: u8| f32::from(c) / 255.0);
        [r, g, b, 1.0]
    }

    /// Its light's colour (`+0x20CC`), and its crest's.
    pub fn light(&self) -> [f32; 3] {
        match self.variant {
            0 => [0.5, 0.7, 1.0],
            1 => [0.4, 1.0, 0.5],
            2 => [1.0, 0.7, 0.4],
            _ => [1.0, 1.0, 1.0],
        }
    }

    /// A run of `dt` seconds: it grows by 0.5 a second to 1.
    pub fn update(&mut self, dt: f32) {
        self.clock += dt;
        self.growth = (self.growth + 0.5 * dt).min(1.0);
    }

    /// Whether its seconds are over.
    pub fn done(&self) -> bool {
        self.clock > self.seconds
    }

    /// Its ring `r`'s nine points about her head, its head first: each at `R·(cos φ, sin φ,
    /// E + D·sin(C·φ))`, `R = H + G·sin(F·φ)`, `φ = π·(A·t − i·B/9)`.
    pub fn ring(&self, r: usize) -> [[f32; 3]; DEMON_FORM_POINTS] {
        let [a, b, c, d, e, f, g, h] = DEMON_FORM_RINGS.get(r).copied().unwrap_or_default();
        std::array::from_fn(|i| {
            let i = f32::from(u8::try_from(i).unwrap_or(0));
            let phi = std::f32::consts::PI * (a * self.clock - i * b / 9.0);
            let radius = h + g * (f * phi).sin();
            [
                radius * phi.cos(),
                radius * phi.sin(),
                radius * (e + d * (c * phi).sin()),
            ]
        })
    }

    /// Its ring `r`'s ribbon: at each point its two edges [`DEMON_FORM_RIBBON_HALF`] either side
    /// across the way to the next point and the line of sight ([`DEMON_FORM_SIGHT`]), the last
    /// point's the one before's.
    pub fn ribbon(&self, r: usize) -> [([f32; 3], [f32; 3]); DEMON_FORM_POINTS] {
        let points = self.ring(r);
        let across = |k: usize| {
            let (Some(from), Some(to)) = (points.get(k), points.get(k + 1)) else {
                return [0.0; 3];
            };
            let d: [f32; 3] = std::array::from_fn(|j| to[j] - from[j]);
            let sight = DEMON_FORM_SIGHT;
            let n = [
                d[1] * sight[2] - d[2] * sight[1],
                d[2] * sight[0] - d[0] * sight[2],
                d[0] * sight[1] - d[1] * sight[0],
            ];
            let length = n.iter().map(|v| v * v).sum::<f32>().sqrt();
            if length < 1e-7 {
                [0.0; 3]
            } else {
                n.map(|v| v / length)
            }
        };
        std::array::from_fn(|k| {
            let n = across(k.min(DEMON_FORM_POINTS - 2));
            let p = points[k];
            let edge =
                |side: f32| std::array::from_fn(|j| p[j] + side * DEMON_FORM_RIBBON_HALF * n[j]);
            (edge(1.0), edge(-1.0))
        })
    }

    /// Its crest's square `k`: its half side `H·g·(a + b·sin(t + c·k))`
    /// ([`DEMON_FORM_CREST_HALF`], [`DEMON_FORM_CREST_PULSE`]), its turn about the world's upright
    /// by its place in the fan ([`DEMON_FORM_FAN`]), and its colour's share of its light's colour
    /// ([`DEMON_FORM_CREST_SHARE`]), added whole.
    pub fn square(&self, k: usize) -> (f32, f32, [f32; 4]) {
        let k = f32::from(u8::try_from(k).unwrap_or(0));
        let t = self.clock;
        let [a, b, c] = DEMON_FORM_CREST_PULSE;
        let half = DEMON_FORM_CREST_HALF * self.growth * (a + b * (t + c * k).sin());
        let [a, b, c, d] = DEMON_FORM_CREST_SHARE;
        let share = a + b * (1.0 + (c * t + d * k).sin());
        let (middle, a_radian) = DEMON_FORM_FAN;
        let [r, g, b] = self.light();
        (
            half,
            (k - middle) / a_radian,
            [r * share, g * share, b * share, 1.0],
        )
    }
}

/// The demon fire's model, its lava's frames (`A_LAVA00` to `A_LAVA49`) and its rays' texture
/// (1015, `0x7B2B00`), and its particles.
pub const DEMON_FIRE_MODEL: &str = "SPHERE.GRN";
/// The sphere's radius in the models' frame, at its size 1.
pub const SPHERE_RADIUS: f32 = 20.0;
pub const LAVA_FRAMES: u8 = 50;
pub const DEMON_FIRE_RAYS: &str = "PARTICLE_LINE01";
const DEMON_FIRE_COUNT: usize = 500;
/// How high over its point the demon fire's ball hangs but for its wobble, in the models' units
/// ([`DemonFire::centre`]; the float at `0x890EA8`, read at the head of its draw `0x7B2DF0`,
/// `0x7B2E02`–`0x7B2E1E`).
pub const DEMON_FIRE_HEIGHT: f32 = 45.0;
/// The demon fire's world light (`+0x9C`, written by its start `0x7B3110`; docs/re/effects.md,
/// "The demon fire").
pub const DEMON_FIRE_LIGHT: f32 = 250.0;
/// The ball's wobble about that height: its swing and its rate in radians a second (the floats
/// at `0x890768` and `0x898C38`, read there).
const DEMON_FIRE_WOBBLE: (f32, f32) = (3.0, 1.17);

/// The lava's frame at the clock `t` running at `rate` frames a second: `⌊fmod(rate·t, 49.5)⌋`, so
/// that its last frame shows half as long (`0x7B2DF0`, `0x7ADBC0`).
pub fn lava_frame(t: f32, rate: f32) -> u8 {
    let at = (rate * t).rem_euclid(49.5).floor();
    u8::try_from(crate::fight::truncated(f64::from(at))).unwrap_or(0)
}

/// The demon fire (1015, `FX_DEMONFIRE`, `cParticleSystem_demonfire`, its constructor
/// `0x7B2B00`, start `0x7B3110`, run `0x7B2CA0` and draw `0x7B2DF0`; #1092): a ball of lava
/// hanging `45 + 3 sin(1.17 t)` over its point, two spheres of [`DEMON_FIRE_MODEL`] in the lava's
/// frames at 70 a second, the inner lit and turning at a radian a second, the outer added over it
/// and turning at 1.2456, of the sizes `(0.3 + 0.05 sin t)·g` and `(0.35 + 0.05 sin t)·g`; and a
/// starburst of thin rays of [`DEMON_FIRE_RAYS`] about it, one every 0.004 s at the detail 2, of
/// the size 30 ± 7 falling by 25 a second, turned at random, within 1 of the ball's centre along
/// each axis, their life falling by 200 a second, of the ramp [`DemonFire::ramp`], added by their
/// alpha. Its growth `g` rises from 0 to 1 over 2 s, holds until it strikes no more, and falls to
/// 0 over 2 s more, when it ends; it makes rays until it strikes no more.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DemonFire {
    pub system: System,
    strikes: f32,
    lives: f32,
}

impl DemonFire {
    /// A fire that strikes until `strikes` seconds from its start and lives `lives`
    /// (`crate::spells::hellfire_times`).
    pub fn new((strikes, lives): (f32, f32)) -> Self {
        Self {
            system: System::new(DEMON_FIRE_COUNT),
            strikes,
            lives,
        }
    }

    fn layer() -> Layer {
        Layer {
            life: -200.0,
            size: -25.0,
            ..Layer::default()
        }
    }

    fn block(centre: [f32; 3]) -> Block {
        Block {
            size: spread(30.0, 7.0),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            offset: spread(centre, [1.0; 3]),
            interval: 0.004,
            ..Block::default()
        }
    }

    /// Its rays' ramp (`+0x20B0`): from nothing in an orange (0.922, 0.363, 0.035) to its full
    /// alpha over 76 entries, to a yellow (0.996, 0.617, 0.25) over 66, to nothing in a brown
    /// (0.566, 0.371, 0.184) over 114.
    pub fn ramp() -> Ramp {
        Ramp::new(
            [0.922, 0.363, 0.035, 0.0],
            &[
                ([0.922, 0.363, 0.035, 0.996], 76),
                ([0.996, 0.617, 0.25, 0.996], 66),
                ([0.566, 0.371, 0.184, 0.0], 114),
            ],
        )
    }

    /// A run of `dt` seconds (`0x7B2CA0`): its rays age, and while it strikes it makes new ones
    /// about its ball's centre.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        let layers = [Self::layer()];
        self.system.update(dt, &layers);
        if self.system.clock < self.strikes {
            let block = Self::block(self.centre());
            self.system.emit(&[block], &layers, DEMON_FIRE_COUNT, dice);
        }
    }

    /// Its ball's centre over its point, in the models' frame (`+0x250C`): [`DEMON_FIRE_HEIGHT`]
    /// and its wobble ([`DEMON_FIRE_WOBBLE`]).
    pub fn centre(&self) -> [f32; 3] {
        let (swing, rate) = DEMON_FIRE_WOBBLE;
        [
            0.0,
            0.0,
            DEMON_FIRE_HEIGHT + swing * (rate * self.system.clock).sin(),
        ]
    }

    /// Its growth `g` (`+0x20A8`).
    pub fn growth(&self) -> f32 {
        let t = self.system.clock;
        if t <= self.strikes {
            (t / 2.0).min(1.0)
        } else {
            (1.0 - (t - self.strikes) / 2.0).max(0.0)
        }
    }

    /// Its two spheres' sizes and turns about the vertical, the inner's and the outer's.
    pub fn spheres(&self) -> [(f32, f32); 2] {
        let (t, g) = (self.system.clock, self.growth());
        let pulse = 0.05 * t.sin();
        [((0.3 + pulse) * g, t), ((0.35 + pulse) * g, 1.2456 * t)]
    }

    /// Its lava's frame now.
    pub fn frame(&self) -> u8 {
        lava_frame(self.system.clock, 70.0)
    }

    /// Whether it ended.
    pub fn done(&self) -> bool {
        self.system.clock >= self.lives
    }
}

/// The hell disk's model, at its size (1005, `0x7AD8C0`, `0x7ADBC0`), and its particles.
pub const HELL_DISK_MODEL: &str = "HELL_DISK.GRN";
pub const HELL_DISK_SCALE: f32 = 0.08;
pub const HELL_DISK_GLOW: &str = "PARTICLE_GLOW03";
const HELL_DISK_COUNT: usize = 300;
/// The colour of its glow (`0x00B07151`).
pub const HELL_DISK_GLOW_COLOUR: [f32; 4] = [176.0 / 255.0, 113.0 / 255.0, 81.0 / 255.0, 1.0];
/// The hell disk's world light (`+0x9C`, written by its start `0x7AE040`; docs/re/effects.md,
/// "The hell disk").
pub const HELL_DISK_LIGHT: f32 = 250.0;

/// The hell disk (1005, `FX_HELLDISK`, `cParticleSystem_helldisk`, its constructor `0x7AD8C0`,
/// start `0x7AE040`, run `0x7ADB10` and draw `0x7ADBC0`; #1092): its model
/// [`HELL_DISK_MODEL`] at 0.08 of its size, its rings whirling in its clip's loop, in the lava's
/// frames at 100 a second and again added over itself half a frame on; a glow of
/// [`HELL_DISK_GLOW`] about it, of the half side `30 + 10·(1 + sin t)`, added whole in
/// [`HELL_DISK_GLOW_COLOUR`]; and a trail of glows behind it, one every 0.015 s at the detail 2,
/// of the size 10 falling by 4 a second, their life falling by 200 a second, of the ramp
/// [`HellDisk::ramp`], added by their alpha. Stopped past its seconds, it makes no more and ends
/// with its last glow, its model and its glow shown till then.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HellDisk {
    pub system: System,
    out: bool,
}

impl Default for HellDisk {
    fn default() -> Self {
        Self::new()
    }
}

impl HellDisk {
    /// A hell disk as it starts (`0x7AE040`).
    pub fn new() -> Self {
        Self {
            system: System::new(HELL_DISK_COUNT),
            out: false,
        }
    }

    fn layer() -> Layer {
        Layer {
            life: -200.0,
            size: -4.0,
            ..Layer::default()
        }
    }

    fn block() -> Block {
        Block {
            size: spread(10.0, 0.0),
            interval: 0.015,
            ..Block::default()
        }
    }

    /// Its trail's ramp (`+0x20B0`): (0.996, 0.391, 0.234) throughout, its alpha 0 for 20 entries,
    /// up to 0.781 over 30 and down to 0 over 206.
    pub fn ramp() -> Ramp {
        let [r, g, b] = [0.996, 0.391, 0.234];
        Ramp::new(
            [r, g, b, 0.0],
            &[
                ([r, g, b, 0.0], 20),
                ([r, g, b, 0.781], 30),
                ([r, g, b, 0.0], 206),
            ],
        )
    }

    /// A run of `dt` seconds, its place now at `to` in the models' frame
    /// (`0x7ADB10`): its glows age, and until it stops it leaves new ones along its way.
    pub fn update(&mut self, dt: f32, to: [f32; 3], dice: &mut impl Dice) {
        let layers = [Self::layer()];
        self.system.update(dt, &layers);
        if !self.out {
            self.system
                .emit_along(&[Self::block()], &layers, HELL_DISK_COUNT, to, dice);
        }
    }

    /// Its stop past its seconds (`+0x20AC` 1): it makes no more glows.
    pub fn end(&mut self) {
        self.out = true;
    }

    /// Whether it ended: stopped and no glow alive.
    pub fn done(&self) -> bool {
        self.out && self.system.particles.is_empty()
    }

    /// The half side of its glow now.
    pub fn glow(&self) -> f32 {
        30.0 + 10.0 * (1.0 + self.system.clock.sin())
    }

    /// Its lava's frames now, its model's and its added copy's half a frame on (`0x7ADBC0`: the
    /// second `⌊fmod(100 t + 50, 49.5)⌋`).
    pub fn frames(&self) -> [u8; 2] {
        let t = self.system.clock;
        [lava_frame(t, 100.0), lava_frame(t + 0.5, 100.0)]
    }
}

/// The big demons' death (919, `FX_BIG_DEMON_DEATH`, `cParticleSystem_bigdemondeath`, its
/// virtual table `0x898974`; the constructor `0x7A94F0`, the start `0x7A9D30`, the run `0x7A9610`,
/// the draw `0x7A97F0`; #2537): made once at a big demon's body (53, 94) at its first tick of
/// lying (`0x53FC5C`, the FX event `0x7F`). It grows over 2 s (`g` by 0.5 a second to 1), holds
/// until 15 s from its start, and fades by 0.3 a second to its end, its light `⌊200·g⌋`:
/// - a ball of 15 glows of style 5 (`PARTICLE_GLOW03`, added whole) of (40, 40, 56), its slices
///   at `(k − 7)/7` of its radius `R = (100 + 10 sin t)·g` along the models' `y`, each of a half
///   side `√(R² − h²)`, depth tested;
/// - ten rays of `FX_GHOST2` from its place, added whole, depth tested and not written: each
///   tilted from the upright by two turns of ±0.5 rad at random, its length `L` growing by 15 a
///   second from its growth's end (the first's from 0, the others' from −2 to −50, so that they
///   start in turn); its points `10·(L − 1.3 j)` along it, `j` of 0 to 8 while that is not below
///   0, each moved `cos((L − 1.3 j)/2)·L/2` along the models' `x`, so that it writhes; a ribbon
///   7 to either side of them facing the viewer (the normal `(0, 2, 1) × d`), its `v` `j/8`; while
///   it holds, a ray whose `L` passes `30 + 20·U` starts again from 0; the rays at a scale of
///   `1 + U` at random, the glows not.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DemonDeath {
    pub(super) clock: f32,
    state: u8,
    growth: f32,
    pub(super) scale: f32,
    pub(super) rays: [([f32; 3], f32); DEMON_DEATH_RAYS],
}

/// The big demons' death's rays, their points at most, and their texture.
pub const DEMON_DEATH_RAYS: usize = 10;
const DEMON_DEATH_POINTS: u8 = 9;
pub const DEMON_DEATH_TEXTURE: &str = "FX_GHOST2";
/// Its ball's glows: their texture (the glows' style 5), their count and colour, added whole.
pub const DEMON_DEATH_GLOW: &str = "PARTICLE_GLOW03";
const DEMON_DEATH_SLICES: u8 = 15;
pub const DEMON_DEATH_GLOW_COLOUR: [f32; 4] = [40.0 / 255.0, 40.0 / 255.0, 56.0 / 255.0, 1.0];
/// Its Direct3D light's colour, the priority 2, while it lives (919's constructor; docs/re/
/// effects.md, "The systems' Direct3D lights", #3152).
pub const DEMON_DEATH_D3D: [f32; 3] = [0.8, 0.8, 1.0];
/// How long it holds from its start, and its light's radius at its whole growth.
const DEMON_DEATH_HOLDS: f32 = 15.0;
const DEMON_DEATH_LIGHT: f32 = 200.0;

impl DemonDeath {
    /// Its start (`0x7A9D30`): each ray's direction and its first length, then its rays' scale,
    /// by `dice`.
    pub fn new(dice: &mut impl Dice) -> Self {
        let rays = std::array::from_fn(|k| {
            let (x, y, z) = (0.0_f32, 0.0_f32, 1.0_f32);
            let (sin, cos) = (dice.unit() - 0.5).sin_cos();
            let (y, z) = (z * sin + y * cos, z * cos - y * sin);
            let (sin, cos) = (dice.unit() - 0.5).sin_cos();
            let (x, z) = (x * cos - z * sin, z * cos + x * sin);
            let length = -2.0 - dice.unit() * 48.0;
            ([x, y, z], if k == 0 { 0.0 } else { length })
        });
        let scale = dice.unit() + 1.0;
        Self {
            clock: 0.0,
            state: 0,
            growth: 0.0,
            scale,
            rays,
        }
    }

    /// A run of `dt` seconds (`0x7A9610`): its growth, its hold and its fade; past its growth its
    /// rays grow, and while it holds one long enough starts again, by `dice`.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        match self.state {
            0 => {
                self.growth += 0.5 * dt;
                if self.growth >= 1.0 {
                    self.growth = 1.0;
                    self.state = 1;
                }
            }
            1 => {
                if self.clock > DEMON_DEATH_HOLDS {
                    self.state = 2;
                }
            }
            2 => {
                self.growth -= 0.3 * dt;
                if self.growth < 0.0 {
                    self.growth = 0.0;
                    self.state = 3;
                }
            }
            _ => {}
        }
        if self.state != 0 {
            let holds = self.state == 1;
            for (_, length) in &mut self.rays {
                *length += 15.0 * dt;
                if holds && dice.unit() * 20.0 + 30.0 < *length {
                    *length = 0.0;
                }
            }
        }
        self.clock += dt;
    }

    /// Whether it has faded away (its alive flag `+0x20A4` cleared).
    pub fn done(&self) -> bool {
        self.state == 3
    }

    /// Its light's radius (`+0x9C`, `⌊200·g⌋`).
    pub fn light(&self) -> f32 {
        (DEMON_DEATH_LIGHT * self.growth).floor()
    }

    /// Its ball's glows (`0x7A982B`–`0x7A98CA`): each one's offset from its place in the models'
    /// frame and its half side.
    pub fn glows(&self) -> Vec<([f32; 3], f32)> {
        let radius = (self.clock.sin() * 10.0 + 100.0) * self.growth;
        (0..DEMON_DEATH_SLICES)
            .map(|k| {
                let h = (f32::from(k) - 7.0) * radius / 7.0;
                ([0.0, h, 0.0], (radius * radius - h * h).max(0.0).sqrt())
            })
            .collect()
    }

    /// The ray `k`'s ribbon in the models' frame, its rays' scale applied (`0x7A9610`,
    /// `0x7A99B0`–`0x7A9B4E`): each of its points' two edges and its `v`; none while it is
    /// shorter than two points or the system still grows.
    pub fn ribbon(&self, k: usize) -> Vec<([[f32; 3]; 2], f32)> {
        let Some(&(dir, length)) = self.rays.get(k) else {
            return Vec::new();
        };
        if self.state == 0 {
            return Vec::new();
        }
        let points: Vec<[f32; 3]> = (0..DEMON_DEATH_POINTS)
            .map_while(|j| {
                let t = length - 1.3 * f32::from(j);
                (t >= 0.0).then(|| {
                    let [x, y, z] = dir.map(|c| c * t * 10.0);
                    [x + (t * 0.5).cos() * length * 0.5, y, z]
                })
            })
            .collect();
        if points.len() < 2 {
            return Vec::new();
        }
        let mut normal = [0.0_f32; 3];
        points
            .iter()
            .zip(0_u8..)
            .map(|(&at, j)| {
                // Toward the next point, the last keeping the one before's.
                if let Some(next) = points.get(usize::from(j) + 1) {
                    let d = [next[0] - at[0], next[1] - at[1], next[2] - at[2]];
                    let n = [-d[1] + 2.0 * d[2], d[0], -2.0 * d[0]];
                    let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                    normal = if length >= 1e-7 {
                        n.map(|c| c / length)
                    } else {
                        [0.0; 3]
                    };
                }
                let edge = |side: f32| {
                    std::array::from_fn(|c| (at[c] + normal[c] * 7.0 * side) * self.scale)
                };
                ([edge(1.0), edge(-1.0)], f32::from(j) * 0.125)
            })
            .collect()
    }
}

/// The big demon's illusion of side quest 402 (917, `FX_BIG_DEMON_ILLUSION`,
/// `cParticleSystem_big_demon_illusion`, its constructor `0x7A8550`, start `0x7A8A40`, run
/// `0x7A8780` and draw `0x7A87B0`; docs/re/effects.md, "The big demon's illusion"; #3059).
pub const BIG_DEMON_ILLUSION: u32 = 917;
/// Its model and the slot of the clip it plays once, `BDMN_CAST_MAGIC01`, and the texture it is
/// drawn in (`0x7A8550`).
pub const ILLUSION_MODEL: &str = "BIG_DEMON.GRN";
pub const ILLUSION_SLOT: u16 = 154;
pub const ILLUSION_TEXTURE: &str = "BIG_DEMON_TEX_FX";
/// The rate its clip plays at, Granny's parameter 2, without the game's speed (`0x7A8550`).
pub const ILLUSION_RATE: f32 = 0.5;
/// Its world light's radius (`+0x9C`, `0x7A8A40`), the same through its life.
pub const ILLUSION_LIGHT: f32 = 200.0;
/// Where its model's `x`, a creature's front, points in the models' frame: a turn of 5π/4 about
/// the upright, its matrix's rows taken as a row vector's (`0x653790`, probed at `0x7A8826`), so
/// that it faces the screen's left a little downward, as a creature of the heading 156° does
/// (seen).
pub const ILLUSION_FRONT: [f32; 3] = [
    -std::f32::consts::FRAC_1_SQRT_2,
    std::f32::consts::FRAC_1_SQRT_2,
    0.0,
];

/// The illusion's life, its clip's `length` played once at [`ILLUSION_RATE`]: the control's end
/// less its start (`0x7A8550`).
pub fn illusion_life(length: f32) -> f32 {
    length / ILLUSION_RATE
}

/// The illusion's grey at its clock `t` of its `life` (`0x7A87B0`): `⌊255·min(1, 3·sin(π·t/T))⌋`
/// of 255, so that it grows in over the first 0.108 of its life, where the sine reaches a third,
/// and fades over its last; 0 past its life.
pub fn illusion_grey(t: f32, life: f32) -> f32 {
    if life <= 0.0 {
        return 0.0;
    }
    let grey = (3.0 * (std::f32::consts::PI * t / life).sin()).clamp(0.0, 1.0);
    (255.0 * grey).floor() / 255.0
}
