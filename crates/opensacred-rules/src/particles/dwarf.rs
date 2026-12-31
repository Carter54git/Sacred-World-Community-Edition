//! The Dwarf's sights: his war cry and its sign ([`WarCry`], [`WarCrySign`]), his burrowing
//! ([`Burrow`]), his greed ([`Greed`]) and his armour and steel ([`DwarfArmour`]), and the dwarves'
//! magic ([`DwarfMagic`]) (docs/re/effects.md, "The Dwarf's war cry", "The Dwarf's burrowing", "The
//! Dwarf's greed", "The Dwarf's armour and steel", "The dwarves' magic").

use super::*;

/// The Dwarf's war cry's ghosts' model (`fx_dwar_ghost.grn`, a floating dwarf), its textures,
/// the ghosts', the sparks' and the glow's, and its glow's colour, (64, 128, 240).
pub const WAR_CRY_MODEL: &str = "FX_DWAR_GHOST.GRN";
pub const WAR_CRY_TEXTURES: [&str; 3] = ["fx_dwarf_ghost", "PARTICLE_SPARK07", "PARTICLE_GLOW03"];
pub const WAR_CRY_GLOW: [f32; 3] = [64.0 / 255.0, 128.0 / 255.0, 240.0 / 255.0];
/// Its sparks at most and in its burst; the delay before its ghosts rise, and the clock of its
/// burst, both at its rate; how its ghosts grow a run, a share of their phase, at 60 runs a second
/// (docs/decisions/drawing.md, "The war cry's ghosts grow by the time").
const WAR_CRY_COUNT: usize = 700;
const WAR_CRY_BURST: usize = 170;
const WAR_CRY_DELAY: f32 = 0.7;
const WAR_CRY_BURST_AT: f32 = 1.1;
const WAR_CRY_GROWTH: f32 = 0.013;

/// The Dwarf's war cry (1023, `cParticleSystem_kriegsschrei`, its start `0x7B8300`, run
/// `0x7B7F10` and draw `0x7B80F0`; docs/re/effects.md, "The Dwarf's war cry"): as the art starts,
/// at its clips' rate, a blue glow flat at his feet growing for 1.1 s; three dwarf ghosts rising
/// one after another from 0.7 s, growing, glowing up and dark again; at 1.1 s a burst of 170
/// sparks leaping and bouncing on the ground, white through blue to black; the glow shrinking
/// after it by 10 a second, and with it the cry ends.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WarCry {
    pub sparks: System,
    clock: f32,
    rate: f32,
    stage: u8,
    phases: [f32; 3],
    heights: [f32; 3],
    scales: [f32; 3],
    glow: f32,
    burst: bool,
    ramp: Ramp,
}

impl WarCry {
    /// A cry at the clips' rate `rate` (the Dwarf's `+0x3E6` over 100).
    pub fn new(rate: f32) -> Self {
        let c = |r: f32, g: f32, b: f32| [r / 255.0, g / 255.0, b / 255.0, 1.0];
        Self {
            sparks: System::new(WAR_CRY_COUNT),
            clock: 0.0,
            rate,
            stage: 0,
            phases: [0.0, -0.5, -1.0],
            heights: [0.0; 3],
            scales: [1.5; 3],
            glow: 0.0,
            burst: false,
            ramp: Ramp::new(
                c(254.0, 254.0, 254.0),
                &[
                    (c(79.0, 115.0, 133.0), 14),
                    (c(67.0, 127.0, 232.0), 13),
                    (c(40.0, 82.0, 151.0), 60),
                    (c(0.0, 0.0, 0.0), 169),
                ],
            ),
        }
    }

    /// A run of `dt` seconds: its clock on by `dt` at its rate; past its delay its ghosts' phases
    /// on by twice that, their heights `50.2·sin(φ/2)` and their scales growing by `0.013·φ` a
    /// run, until the last's passes π; until its burst its glow `25·t`, and at 1.1 its burst;
    /// after it its sparks age, bouncing on the ground, and its glow shrinks by 10 a second.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        let d = dt * self.rate;
        self.clock += d;
        match self.stage {
            0 => {
                if WAR_CRY_DELAY < self.clock {
                    self.stage = 1;
                }
            }
            1 => {
                for phase in &mut self.phases {
                    *phase += 2.0 * d;
                }
                if self.phases[2] > std::f32::consts::PI {
                    self.stage = 2;
                }
                let runs = dt * 60.0;
                for ((phase, height), scale) in self
                    .phases
                    .iter()
                    .zip(&mut self.heights)
                    .zip(&mut self.scales)
                {
                    *height = 50.2 * (phase / 2.0).sin();
                    *scale += WAR_CRY_GROWTH * phase * runs;
                }
            }
            _ => {}
        }
        if !self.burst {
            self.glow = 25.0 * self.clock;
            if self.clock >= WAR_CRY_BURST_AT {
                self.burst = true;
                self.glow = 27.5;
                let block = Block {
                    buoyancy: spread(280.0, 60.0),
                    size: spread(2.0, 1.0),
                    velocity: spread([0.0, 0.0, 80.0], [25.0, 25.0, 5.0]),
                    offset: spread([0.0; 3], [12.0, 12.0, 0.0]),
                    ..Block::default()
                };
                self.sparks
                    .burst(&block, WAR_CRY_BURST, WAR_CRY_COUNT, dice);
            }
        } else {
            self.sparks.update_over(dt, &[Self::layer()], Some(0.0));
            self.glow = (self.glow - 10.0 * dt).max(0.0);
        }
    }

    /// Its sparks' layer: their life falling by 50 a second, their size by 1.5.
    fn layer() -> Layer {
        Layer {
            life: -50.0,
            size: -1.5,
            ..Layer::default()
        }
    }

    /// Whether it has ended: its glow gone after its burst.
    pub fn done(&self) -> bool {
        self.burst && self.glow <= 0.0
    }

    /// Whether it has burst.
    pub fn burst(&self) -> bool {
        self.burst
    }

    /// Its glow's half side.
    pub fn glow_half(&self) -> f32 {
        self.glow
    }

    /// Its ghosts that show, each its index, its height over his feet, its scale and its colour:
    /// while they rise, those whose phase `φ` lies within 0 to π, of `(⌊32·v⌋, ⌊64·v⌋, ⌊128·v⌋)`,
    /// `v = sin φ·(1 − 0.3·i)`.
    pub fn ghosts(&self) -> Vec<(usize, f32, f32, [f32; 3])> {
        if self.stage != 1 {
            return Vec::new();
        }
        (0..3)
            .filter(|&i| (0.0..std::f32::consts::PI).contains(&self.phases[i]))
            .map(|i| {
                let fade = [1.0, 0.7, 0.4][i];
                let v = self.phases[i].sin() * fade;
                let colour = [32.0, 64.0, 128.0].map(|c: f32| (c * v).trunc() / 255.0);
                (i, self.heights[i], self.scales[i], colour)
            })
            .collect()
    }

    /// A spark's colour at its life.
    pub fn colour(&self, life: f32) -> [f32; 4] {
        self.ramp.at(life)
    }
}

/// The Dwarf's burrowing's dome's models, a phase each (`fx_shield_phase1` to `4`, each a mesh
/// `Hedra01`: its cap, its upper part, down to the ground, and whole), its textures, the dome's
/// lit and added passes' and its glow's, the glow's half side and the dome's scale.
pub const BURROW_MODELS: [&str; 4] = [
    "FX_SHIELD_PHASE1.GRN",
    "FX_SHIELD_PHASE2.GRN",
    "FX_SHIELD_PHASE3.GRN",
    "FX_SHIELD_PHASE4.GRN",
];
pub const BURROW_TEXTURES: [&str; 3] = ["Fx_dwarf_shield", "Fx_dwarf_shield2", "PARTICLE_GLOW03"];
pub const BURROW_GLOW_HALF: f32 = 60.0;
pub const BURROW_SCALE: f32 = 1.2;
/// How fast its phases come and go, a phase a second.
const BURROW_PACE: f32 = 2.7;

/// The Dwarf's burrowing's dome (1152, `cParticleSystem_dwarf_shield`, its start `0x7B9C80`, run
/// `0x7B98C0` and draw `0x7B99D0`; docs/re/effects.md, "The Dwarf's burrowing"): a dome over him,
/// built down from its cap in three phases over 1.11 s, whole through the spell's seconds, and
/// taken back up over 1.30 s; turning a radian a second, its two textures scrolling, its
/// brightness breathing, a blue glow flat at his feet.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Burrow {
    clock: f32,
    seconds: f32,
    stage: u8,
    progress: f32,
    #[serde(with = "crate::fixed::index")]
    phase: usize,
}

impl Burrow {
    /// A dome for `seconds`, its spell's value 0 at its level (`7 + L`).
    pub fn new(seconds: f32) -> Self {
        Self {
            clock: 0.0,
            seconds,
            stage: 0,
            progress: 0.0,
            phase: 0,
        }
    }

    /// A run of `dt` seconds: its clock on; its phases come at 2.7 a second until the fourth,
    /// whole, which holds through its seconds; then they go at 2.7 a second, and past the first it
    /// ends.
    pub fn update(&mut self, dt: f32) {
        self.clock += dt;
        match self.stage {
            0 => {
                self.progress += BURROW_PACE * dt;
                self.phase = phase_of(self.progress);
                if self.phase > 2 {
                    self.stage = 1;
                    self.phase = 3;
                    self.progress = 3.5;
                }
            }
            1 => {
                if self.seconds < self.clock {
                    self.stage = 2;
                }
            }
            2 => {
                self.progress -= BURROW_PACE * dt;
                self.phase = phase_of(self.progress);
                if self.progress < 0.0 {
                    self.stage = 3;
                    self.phase = 0;
                }
            }
            _ => {}
        }
    }

    /// Whether it has ended.
    pub fn done(&self) -> bool {
        self.stage == 3
    }

    /// Its phase's model of [`BURROW_MODELS`].
    pub fn phase(&self) -> usize {
        self.phase
    }

    /// Its turn about the upright in the models' frame, a radian a second (`0x653790`,
    /// anticlockwise as seen from above).
    pub fn turn(&self) -> f32 {
        self.clock
    }

    /// Its brightness, `0.7 + 0.3·sin 2.5t`.
    fn brightness(&self) -> f32 {
        0.3f32.mul_add((2.5 * self.clock).sin(), 0.7)
    }

    /// Its lit pass's alpha, `⌊128·b⌋`, white.
    pub fn lit_alpha(&self) -> f32 {
        (128.0 * self.brightness()).trunc() / 255.0
    }

    /// Its added pass's grey, `⌊255·b⌋`.
    pub fn added_grey(&self) -> f32 {
        (255.0 * self.brightness()).trunc() / 255.0
    }

    /// Its glow's colour, `(⌊96·b⌋, ⌊100·b⌋, ⌊255·b⌋)`.
    pub fn glow_colour(&self) -> [f32; 3] {
        let b = self.brightness();
        [96.0, 100.0, 255.0].map(|c: f32| (c * b).trunc() / 255.0)
    }

    /// Its textures' offsets, the lit pass's `(sin 0.285t, cos 0.193t)` and the added pass's
    /// `(sin 0.247t, cos 0.125t)` (the texture transform's translation, `0x8000`).
    pub fn offsets(&self) -> [[f32; 2]; 2] {
        let t = self.clock;
        [
            [(0.285 * t).sin(), (0.193 * t).cos()],
            [(0.247 * t).sin(), (0.125 * t).cos()],
        ]
    }
}

/// A phase's index of the progress `progress`, truncated as `__ftol` takes it.
fn phase_of(progress: f32) -> usize {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a progress of 0 to 3.5, its whole part"
    )]
    let phase = progress.clamp(0.0, 3.0) as usize;
    phase
}

/// The Dwarf's war cry's sign's textures, its glow's and its rays' (`+0x20C4`, `+0x20C0`), and
/// its colour, (64, 128, 255).
pub const WAR_CRY_SIGN_TEXTURES: [&str; 2] = ["PARTICLE_GLOW03", "PARTICLE_LINE02"];
pub const WAR_CRY_BLUE: [f32; 3] = [64.0 / 255.0, 128.0 / 255.0, 1.0];
/// Its rays' half width, and where they start and end from its place at the whole fade.
pub const WAR_CRY_RAY_HALF: f32 = 4.0;
pub const WAR_CRY_RAY_FROM: f32 = 20.0;
const WAR_CRY_RAY_TO: f32 = 65.0;
/// Its rays about it, the share of the round its sweep takes, and how fast its phase goes back.
const WAR_CRY_RAYS: u8 = 80;
const WAR_CRY_SWEEP: f32 = 0.4;
const WAR_CRY_TURN: f32 = 0.35;

/// A ray of the war cry's sign: its angle about the upright, its outer end's distance, and the
/// alphas it is drawn at, once whole and three more times where it flashes.
#[derive(Clone, Debug, PartialEq)]
pub struct Ray {
    pub angle: f32,
    pub outer: f32,
    pub alphas: Vec<f32>,
}

/// The sign of the Dwarf's war cry on its bearer (1150, `cParticleSystem_kriegsschrei_sign`, its
/// start `0x7B8E10`, run `0x7B88E0` and draw `0x7B89C0`; docs/re/effects.md, "The Dwarf's war
/// cry's sign"): for the boon's seconds a blue glow flat at its feet and two opposite fans of
/// blue rays flat about it, each of 40% of the round, its leading rays the longest, going round
/// once in 2.86 s, the rays flashing where they pass a side; fading in over 2 s and out over 2 s
/// past its seconds.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WarCrySign {
    clock: f32,
    seconds: f32,
    stage: u8,
    fade: f32,
    phase: f32,
}

impl WarCrySign {
    /// A sign for `seconds`, the boon's.
    pub fn new(seconds: f32) -> Self {
        Self {
            clock: 0.0,
            seconds,
            stage: 0,
            fade: 0.0,
            phase: 0.0,
        }
    }

    /// A run of `dt` seconds: its clock on, its phase back by 0.35 a second, wrapping; it fades in
    /// by 0.5 a second to 1, holds through its seconds, then fades out by 0.5 a second.
    pub fn update(&mut self, dt: f32) {
        self.clock += dt;
        self.phase -= WAR_CRY_TURN * dt;
        if self.phase < 0.0 {
            self.phase += 1.0;
        }
        match self.stage {
            0 => {
                self.fade += 0.5 * dt;
                if self.fade > 1.0 {
                    self.fade = 1.0;
                    self.stage = 1;
                }
            }
            1 => {
                if self.seconds < self.clock {
                    self.stage = 2;
                }
            }
            _ => self.fade = (self.fade - 0.5 * dt).max(0.0),
        }
    }

    /// Whether it has faded out.
    pub fn done(&self) -> bool {
        self.stage == 2 && self.fade <= 0.0
    }

    /// Its glow's half side, 30 at the whole fade.
    pub fn glow_half(&self) -> f32 {
        30.0 * self.fade
    }

    /// Its rays: of the 80 at the shares `f = i/80` of the round, those within the sweep of 0.4
    /// past its phase `p`, at `δ = f − p` (wrapped), each reaching `20 + 45·(1 − 2.5·δ)·fade`,
    /// at the angle `2π·f` and again at `2π·f + π`; where `S = sin 2π(f + p)` passes 0.5, drawn
    /// three more times at the alpha `⌊510·(S − 0.5)⌋`.
    pub fn rays(&self) -> Vec<Ray> {
        let p = self.phase;
        let mut rays = Vec::new();
        for i in 0..WAR_CRY_RAYS {
            let f = f32::from(i) * 0.0125;
            let within = |f: f32| p < f && f < p + WAR_CRY_SWEEP;
            if !within(f) && !within(f + 1.0) {
                continue;
            }
            let mut delta = f - p;
            if delta < 0.0 {
                delta += 1.0;
            }
            let outer = (1.0 - 2.5 * delta).mul_add(
                (WAR_CRY_RAY_TO - WAR_CRY_RAY_FROM) * self.fade,
                WAR_CRY_RAY_FROM,
            );
            let flash = (std::f32::consts::TAU * (f + p)).sin();
            let mut alphas = vec![1.0];
            if flash > 0.5 {
                let alpha = (510.0 * (flash - 0.5)).trunc() / 255.0;
                alphas.extend([alpha; 3]);
            }
            let angle = std::f32::consts::TAU * f;
            for angle in [angle, angle + std::f32::consts::PI] {
                rays.push(Ray {
                    angle,
                    outer,
                    alphas: alphas.clone(),
                });
            }
        }
        rays
    }
}

/// The Dwarf's greed's sparks' texture (`+0x294C`), the bone they stand at, its light's colour
/// at its brightest's half, (1, 0.5, 0.1), and its sparks at most (`0x5A0C50`).
pub const GREED_TEXTURE: &str = "PARTICLE_SPARK07";
pub const GREED_BONE: &str = "Bip01 Neck";
pub const GREED_LIGHT: [f32; 3] = [1.0, 0.5, 0.1];
const GREED_COUNT: usize = 100;
/// Its sparks' white cores' size, a share of theirs (the second pass of `0x7BB830`).
pub const GREED_CORE: f32 = 0.4;
/// How long its light stays at a point before it leaps to another.
const GREED_LEAP: f32 = 0.2;

/// The Dwarf's greed (1155, `cParticleSystem_dwarf_gier`, its start `0x7BB8D0`, run `0x7BB620`
/// and draw `0x7BB830`; docs/re/effects.md, "The Dwarf's greed"): for its seconds tiny sparks
/// about his neck, a spark every 0.007 s within 18 across and 20 up and down of a point 15 under
/// it, swelling, brightening from black to gold, held, then fading over 0.32 s, each with a white
/// core; and its light leaping about them every 0.2 s, flaring up and out each time; past its
/// seconds it ends with its last spark.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Greed {
    pub sparks: System,
    seconds: f32,
    leap: f32,
    light: [f32; 3],
    ramps: [Ramp; 2],
}

impl Greed {
    /// The greed for `seconds`, its spell's value 0 at its level (`19 + L`).
    pub fn new(seconds: f32) -> Self {
        let ramp = |[r, g, b]: [f32; 3]| {
            let black = [0.0, 0.0, 0.0, 1.0];
            let colour = [r / 255.0, g / 255.0, b / 255.0, 1.0];
            Ramp::new(black, &[(colour, 60), (colour, 140), (black, 56)])
        };
        Self {
            sparks: System::new(GREED_COUNT),
            seconds,
            leap: 0.0,
            light: [0.0; 3],
            ramps: [ramp([223.0, 153.0, 17.0]), ramp([254.0, 254.0, 254.0])],
        }
    }

    /// Its sparks' block: the size 3 ± 2 at a point within (18, 18, 20) of (0, 0, −15) from the
    /// neck, still, every 0.007 s.
    fn block() -> Block {
        Block {
            size: spread(3.0, 2.0),
            offset: spread([0.0, 0.0, -15.0], [18.0, 18.0, 20.0]),
            interval: 0.007,
            ..Block::default()
        }
    }

    /// A run of `dt` seconds: its clock on and its sparks aged, made within its seconds; its
    /// light's time down, and spent, 0.2 again at a point at random within its sparks' block.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        let layers = [Layer {
            life: -800.0,
            size: 1.0,
            ..Layer::default()
        }];
        self.sparks.update(dt, &layers);
        if self.sparks.clock < self.seconds {
            self.sparks
                .emit(&[Self::block()], &layers, GREED_COUNT, dice);
        }
        self.leap -= dt;
        if self.leap < 0.0 {
            self.leap = GREED_LEAP;
            let block = Self::block();
            // Its rolls of `z`, `y`, then `x`.
            let [z, y, x] =
                [2, 1, 0].map(|k| block.offset.value[k] + block.offset.spread[k] * dice.signed());
            self.light = [x, y, z];
        }
    }

    /// Whether it is over: its seconds passed and its last spark gone.
    pub fn done(&self) -> bool {
        self.sparks.clock >= self.seconds && self.sparks.particles.is_empty()
    }

    /// Its light's point from the neck.
    pub fn light_point(&self) -> [f32; 3] {
        self.light
    }

    /// Its light's colour: `2·sin(5π·τ)` times [`GREED_LIGHT`], `τ` its time left at its point,
    /// from dark up to twice and back over its 0.2 s.
    pub fn light_colour(&self) -> [f32; 3] {
        let flare = 2.0 * (5.0 * std::f32::consts::PI * self.leap).sin();
        GREED_LIGHT.map(|c| c * flare.max(0.0))
    }

    /// A spark's colour at its life: gold, else the white of its core.
    pub fn colour(&self, life: f32, core: bool) -> [f32; 4] {
        self.ramps[usize::from(core)].at(life)
    }
}

/// The Dwarf's armour's (1021) and steel's (1022) textures, each a ring of runes on black.
pub const DWARF_ARMOUR_TEXTURES: [&str; 2] = ["fx_dwarf_panzer", "fx_dwarf_stahl"];
/// Their rings' half side; the copies stacked over the first and how far apart, by the height
/// `0.2·(sin t + 2)` at the whole fade; how fast they turn, in radians a second.
pub const DWARF_ARMOUR_HALF: f32 = 45.0;
const DWARF_ARMOUR_COPIES: u8 = 70;
const DWARF_ARMOUR_TURN: f32 = 0.6524;

/// The Dwarf's armour (1021, `cParticleSystem_panzer`, its start `0x7B7B50`, run `0x7B78E0` and
/// draw `0x7B79A0`) or steel (1022, `cParticleSystem_stahl`, `0x7BA240`, `0x7B9FE0`, `0x7BA0A0`)
/// on its bearer (docs/re/effects.md, "The Dwarf's armour and steel"): its ring flat at the
/// bearer's feet and 70 fainter copies stacked over it, a column breathing up and down, turning,
/// its colour swinging between red and green, fading in over 2 s and out over 2 s from half a
/// second before its seconds end; its light the same colour, unfaded.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DwarfArmour {
    steel: bool,
    pub(super) clock: f32,
    seconds: f32,
    stage: u8,
    fade: f32,
}

impl DwarfArmour {
    /// The armour's, or the steel's where `steel`, for `seconds`, its spell's value 0 at its level.
    pub fn new(steel: bool, seconds: f32) -> Self {
        Self {
            steel,
            clock: 0.0,
            seconds,
            stage: 0,
            fade: 0.0,
        }
    }

    /// Its texture of [`DWARF_ARMOUR_TEXTURES`].
    pub fn texture(&self) -> &'static str {
        DWARF_ARMOUR_TEXTURES[usize::from(self.steel)]
    }

    /// A run of `dt` seconds: its clock on; it fades in by 0.5 a second to 1, holds until half a
    /// second before its seconds, then fades out by 0.5 a second.
    pub fn update(&mut self, dt: f32) {
        self.clock += dt;
        match self.stage {
            0 => {
                self.fade += 0.5 * dt;
                if self.fade > 1.0 {
                    self.fade = 1.0;
                    self.stage = 1;
                }
            }
            1 => {
                if self.seconds - 0.5 < self.clock {
                    self.stage = 2;
                }
            }
            _ => self.fade = (self.fade - 0.5 * dt).max(0.0),
        }
    }

    /// Whether it has faded out.
    pub fn done(&self) -> bool {
        self.stage == 2 && self.fade <= 0.0
    }

    /// Its colour, of its light and its rings: with `c = cos 0.5425·t`, the armour's
    /// `(0.15 + 0.35·(1 + c), 0.15 + 0.35·(1 − c), 0.137)`, the steel's
    /// `(0.25 + 0.2·c, 0.25 − 0.2·c, 1)`.
    pub fn colour(&self) -> [f32; 3] {
        let c = (0.5425 * self.clock).cos();
        if self.steel {
            [0.2f32.mul_add(c, 0.25), 0.2f32.mul_add(-c, 0.25), 1.0]
        } else {
            [
                0.35f32.mul_add(1.0 + c, 0.15),
                0.35f32.mul_add(1.0 - c, 0.15),
                0.137,
            ]
        }
    }

    /// Its rings' turn: the armour's `−0.6524·t`, the steel's `+0.6524·t`.
    pub fn turn(&self) -> f32 {
        let turn = DWARF_ARMOUR_TURN * self.clock;
        if self.steel { turn } else { -turn }
    }

    /// Its rings' colour at the alpha `alpha`: the colour's bytes, the blue the armour's 34 or the
    /// steel's 255.
    fn ring_colour(&self, alpha: f32) -> [f32; 4] {
        let [r, g, _] = self.colour().map(|c| (c * 255.0).trunc() / 255.0);
        let b = if self.steel { 1.0 } else { 34.0 / 255.0 };
        [r, g, b, alpha]
    }

    /// Its rings, each its height over the bearer's feet and its colour: the first at the alpha
    /// `⌊140·f⌋`, then the copy `i` of 0 to 69 at `i·0.2·(sin t + 2)·f` and the alpha
    /// `⌊45·(1 − i/70)·f⌋`.
    pub fn rings(&self) -> Vec<(f32, [f32; 4])> {
        let byte = |a: f32| a.trunc() / 255.0;
        let step = 0.2 * (self.clock.sin() + 2.0) * self.fade;
        let copies = f32::from(DWARF_ARMOUR_COPIES);
        std::iter::once((0.0, self.ring_colour(byte(140.0 * self.fade))))
            .chain((0..DWARF_ARMOUR_COPIES).map(|i| {
                let i = f32::from(i);
                let alpha = byte(45.0 * (1.0 - i / copies) * self.fade);
                (i * step, self.ring_colour(alpha))
            }))
            .collect()
    }
}

/// The dwarves' magic's texture and particles (832, 833, `0x78A2D0`).
pub const DWARF_MAGIC_TEXTURE: &str = "PARTICLE_SPARK04";
const DWARF_MAGIC_COUNT: usize = 100;

/// The world light of a dwarves' magic of the variant 1 (832) and 2 (833) (`+0x9C`).
pub fn dwarf_magic_light(variant: u8) -> f32 {
    if variant == 2 { 400.0 } else { 350.0 }
}

/// The dwarves' magic (832 of the variant 1 and 833 of the variant 2, `cParticleSystem_dwarfmagic`,
/// `0x78A5D0`, `0x78A360`, `0x78A3B0`): the scripts' lamps of the dwarves' halls and the caves,
/// a star of `PARTICLE_SPARK04` every 0.2 s 100 over its place, rising, swelling and turning as
/// it fades from white through pale yellow (832) or pale blue (833) to nothing; it never ends.
#[derive(Clone, Debug, PartialEq)]
pub struct DwarfMagic {
    pub system: System,
    variant: u8,
}

impl DwarfMagic {
    /// A magic of its variant, 1 or 2.
    pub fn new(variant: u8) -> Self {
        Self {
            // One every 0.2 s whatever the detail (`0x78A5D0`, #2817).
            system: System::at_factor(DWARF_MAGIC_COUNT, 1.0),
            variant,
        }
    }

    fn blue(&self) -> bool {
        self.variant == 2
    }

    /// Its layer: the buoyancy −10 (−12), the life −175 (−150), the size +1.5 (+2.5), the angle
    /// +2.1 a second.
    fn layer(&self) -> Layer {
        let (buoyancy, life, size) = if self.blue() {
            (-12.0, -150.0, 2.5)
        } else {
            (-10.0, -175.0, 1.5)
        };
        Layer {
            buoyancy,
            life,
            size,
            angle: 2.1,
            ..Layer::default()
        }
    }

    /// Its block: the buoyancy −30 (−40), the size 1 ± 0.5 (2 ± 1), the angle π ± π, the place
    /// (0, 0, 100) ± 5 (± 15), one every 0.2 s.
    fn block(&self) -> Block {
        let (buoyancy, size, place) = if self.blue() {
            (-40.0, spread(2.0, 1.0), 15.0)
        } else {
            (-30.0, spread(1.0, 0.5), 5.0)
        };
        Block {
            buoyancy: spread(buoyancy, 0.0),
            size,
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            offset: spread([0.0, 0.0, 100.0], [place; 3]),
            interval: 0.2,
            ..Block::default()
        }
    }

    /// Its ramp: from white to pale yellow (1, 1, 0.6), else pale blue (0.7, 0.7, 1), over 128
    /// entries, to black over 128, whole.
    pub fn ramp(&self) -> Ramp {
        let middle = if self.blue() {
            [0.7, 0.7, 1.0, 1.0]
        } else {
            [1.0, 1.0, 0.6, 1.0]
        };
        Ramp::new([1.0; 4], &[(middle, 128), ([0.0, 0.0, 0.0, 1.0], 128)])
    }

    /// A run of `dt` seconds: its stars age, and it makes them.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        let layers = [self.layer()];
        self.system.update(dt, &layers);
        let blocks = [self.block()];
        self.system.emit(&blocks, &layers, DWARF_MAGIC_COUNT, dice);
    }
}
