//! The Dwarf's berserk and the force of hell: the berserk's ribbons ([`Berserk`],
//! [`BerserkRibbon`]) and the force of hell's sweeps ([`ForceOfHell`])
//! (docs/re/effects.md, "The Dwarf's berserk", "The force of hell").

use super::*;

/// The force of hell's colour, (255, 170, 101) (`0x7C40E0`), and its glow line along a blade:
/// a bead every 2 units of a half side of 3 and a roll of up to 1 more (`0x40DA80`).
pub const FORCE_COLOUR: [f32; 3] = [1.0, 170.0 / 255.0, 101.0 / 255.0];
pub const FORCE_LINE: GlowLine = GlowLine {
    density: 0.5,
    half: 3.0,
    argb: 0xFFFF_AA65,
};
/// The force of hell's sparks at most (`0x5A0C50`).
const FORCE_COUNT: usize = 500;
/// The force of hell's texture, of its sparks and its line's beads.
pub const FORCE_TEXTURE: &str = "PARTICLE_GLOW01";

/// The Daemon's force of hell along a blade (1173, `cParticleSystem_forceofhell`, its start
/// `0x7C40E0`, run `0x7C3F80` and draw `0x7C4000`; docs/re/effects.md, "The force of hell"): for
/// its seconds tiny orange sparks rain from random points along the blade that the bearer holds,
/// between its bones `weapon_fx01` and `weapon_fx02` as they swept since the frame before
/// (`0x766200`), falling, fading over 0.85 s, riding with the bearer; past its seconds it ends
/// with its last spark, its glow line along the blade drawn until then (`0x7C4000` reads no stop).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ForceOfHell {
    pub system: System,
    seconds: f32,
}

impl ForceOfHell {
    /// A force of `seconds`, its spell's value 0 at its level (`29 + L`, at most 90).
    pub fn new(seconds: f32) -> Self {
        Self {
            system: System::new(FORCE_COUNT),
            seconds,
        }
    }

    /// Its sparks' layer: the life by −300 a second (0.85 s).
    fn layer() -> Layer {
        Layer {
            life: -300.0,
            ..Layer::default()
        }
    }

    /// A spark's trail at the top detail, its draw passing its one layer as the trail's
    /// (`0x7C4000` at `DETAILLEVEL` 2, `0x761B00`): the bats' ([`spark_trail`]).
    pub fn trail(spark: &Particle) -> Vec<([f32; 3], f32)> {
        spark_trail(spark, &Self::layer())
    }

    /// Its block: a spark of the size 0.65 every 0.01 s, of the velocity up to 20 along each axis,
    /// falling at 60 ± 10.
    fn block() -> Block {
        Block {
            buoyancy: spread(60.0, 10.0),
            size: spread(0.65, 0.0),
            velocity: spread([0.0; 3], [20.0; 3]),
            interval: 0.01,
            ..Block::default()
        }
    }

    /// A run of `dt` seconds, its blade's two ends now at `blade` in its frame where it has one:
    /// its sparks age, and within its seconds it makes them along the blade's sweep since its
    /// last emission.
    pub fn update(&mut self, dt: f32, blade: Option<[[f32; 3]; 2]>, dice: &mut impl Dice) {
        let layers = [Self::layer()];
        self.system.update(dt, &layers);
        if let Some(sweep) = blade.filter(|_| self.system.clock < self.seconds) {
            self.system
                .emit_along_segment(&[Self::block()], &layers, FORCE_COUNT, sweep, dice);
        }
    }

    /// Whether it is over: its seconds passed and its last spark gone (`0x7C3F80`).
    pub fn done(&self) -> bool {
        self.system.clock >= self.seconds && self.system.particles.is_empty()
    }

    /// A spark's colour at its life: the force's at the alpha of its life.
    pub fn colour(life: f32) -> [f32; 4] {
        let [r, g, b] = FORCE_COLOUR;
        [r, g, b, life.clamp(0.0, 255.0) / 255.0]
    }

    /// A bead's half side, rolled for each bead each frame: 3 and up to 1 more (`0x40DA80`).
    pub fn bead_half(dice: &mut impl Dice) -> f32 {
        FORCE_LINE.half + dice.unit()
    }
}

/// The Dwarf's berserk's model (`fx_dwarf_kriegsrausch.grn`, no mesh: nine points and a clip),
/// its points, its ribbons' texture and its world light's reach.
pub const BERSERK_MODEL: &str = "FX_DWARF_KRIEGSRAUSCH.GRN";
pub const BERSERK_POINTS: [&str; 9] = [
    "particle_source_01",
    "particle_source_02",
    "particle_source_03",
    "particle_source_04",
    "particle_source_05",
    "particle_source_06",
    "particle_source_07",
    "particle_source_08",
    "particle_source_09",
];
pub const BERSERK_TEXTURE: &str = "fx_kriegsrausch";
pub const BERSERK_LIGHT: f32 = 150.0;
/// Its ribbons at most.
const BERSERK_RIBBONS: u8 = 8;

/// A ribbon of the berserk: its nine pairs of points, each of the outer and the inner side.
pub type BerserkRibbon = [[[f32; 3]; 2]; 9];

/// The Dwarf's berserk (1082's object 1019, `cParticleSystem_kriegsrausch`, its start
/// `0x7B64D0`, run `0x7B5F30` and draw `0x7B60D0`; docs/re/effects.md, "The Dwarf's berserk"):
/// over his head for the effect's seconds, ribbons along the nine points of its model's clip, an
/// arc sweeping round and widening, each ribbon turned and tilted its own way, as many and as
/// wide as his frenzy is high; fading in over a second and out over a second.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Berserk {
    clock: f32,
    seconds: f32,
    stage: u8,
    fade: f32,
    turns: [f32; 8],
    tilts: [f32; 8],
    pub(super) scale: f32,
    speed: f32,
    count: u8,
    pub(super) width: f32,
    beat: f32,
}

impl Berserk {
    /// A berserk for `seconds`, its eight ribbons' turns `2π·U` and tilts `2U − 1`, its scale
    /// `35/(55 + 10·U)` and its clip's speed `0.7 + 0.6·U` (the controlled animation's
    /// parameter 2) rolled; one ribbon of the width 0.5 until its first beat.
    pub fn new(seconds: f32, dice: &mut impl Dice) -> Self {
        let turns = std::array::from_fn(|_| dice.unit() * std::f32::consts::TAU);
        let tilts = std::array::from_fn(|_| 2.0f32.mul_add(dice.unit(), -1.0));
        let scale = 35.0 / 10.0f32.mul_add(dice.unit(), 55.0);
        let speed = 0.6f32.mul_add(dice.unit(), 0.7);
        Self {
            clock: 0.0,
            seconds,
            stage: 0,
            fade: 0.0,
            turns,
            tilts,
            scale,
            speed,
            count: 1,
            width: 0.5,
            beat: 1.0,
        }
    }

    /// Its clip's speed.
    pub fn speed(&self) -> f32 {
        self.speed
    }

    /// A run of `dt` seconds at its bearer's frenzy's share `frenzy` of the effect's whole value:
    /// it fades in by 1 a second, holds through its seconds and fades out by 1 a second; once a
    /// second its beat takes `p = ⌊100·share⌋`, its ribbons `⌊p/12⌋ + 1` and their width `p/150`
    /// held within 0.4 and 1.5 (the step's case `0x3FB`, `0x5B04DC`; `0x7B5F30`, #4082).
    pub fn update(&mut self, dt: f32, frenzy: f32) {
        self.clock += dt;
        match self.stage {
            0 => {
                self.fade += dt;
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
            _ => self.fade = (self.fade - dt).max(0.0),
        }
        self.beat -= dt;
        if self.beat <= 0.0 {
            self.beat += 1.0;
            let p = (100.0 * frenzy.max(0.0)).trunc();
            self.count = ribbon_count(p);
            self.width = (p / 150.0).clamp(BERSERK_WIDTH.0, BERSERK_WIDTH.1);
        }
    }

    /// Whether it has faded out.
    pub fn done(&self) -> bool {
        self.stage == 2 && self.fade <= 0.0
    }

    /// Its ribbons along the points `points` of its clip (the model's frame, `z` up), each point
    /// turned about the upright by the ribbon's turn and then in the plane of `x` and `z` by its
    /// tilt, its side the unit of its way to the next point (the last's the eighth's) crossed with
    /// `(0, −2, −1)`, its pair `10·width·fade` either side; all at its scale.
    pub fn ribbons(&self, points: &[[f32; 3]; 9]) -> Vec<BerserkRibbon> {
        let reach = 10.0 * self.width * self.fade;
        (0..usize::from(self.count))
            .map(|n| ribbon(points, (self.turns[n], self.tilts[n]), reach, self.scale))
            .collect()
    }
}

/// A ribbon along the nine `points` of a clip (the model's frame, `z` up) (`0x7B60D0`,
/// `0x793230`): each point turned about the upright by `turn` and then in the plane of `x` and
/// `z` by `tilt`, its side the unit of its way to the next point (the last's the eighth's)
/// crossed with `(0, −2, −1)`, its pair `reach` either side; all at `scale`.
pub(super) fn ribbon(
    points: &[[f32; 3]; 9],
    (turn, tilt): (f32, f32),
    reach: f32,
    scale: f32,
) -> BerserkRibbon {
    let (sin_a, cos_a) = turn.sin_cos();
    let (sin_b, cos_b) = tilt.sin_cos();
    let turned = |[x, y, z]: [f32; 3]| {
        let across = x * cos_a - y * sin_a;
        [
            across * cos_b - z * sin_b,
            x * sin_a + y * cos_a,
            across * sin_b + z * cos_b,
        ]
    };
    let mut side = [0.0; 3];
    std::array::from_fn(|k| {
        if k < 8 {
            let way: [f32; 3] = std::array::from_fn(|axis| points[k + 1][axis] - points[k][axis]);
            let [x, y, z] = turned(way);
            let cross = [-y + 2.0 * z, x, -2.0 * x];
            let length = cross.iter().map(|c| c * c).sum::<f32>().sqrt();
            side = if length >= 1e-7 {
                cross.map(|c| c / length)
            } else {
                [0.0; 3]
            };
        }
        let at = turned(points[k]);
        [1.0, -1.0]
            .map(|sign| std::array::from_fn(|axis| (at[axis] + sign * side[axis] * reach) * scale))
    })
}

/// The bounds of a berserk's ribbons' width (`0x7B5F30`, #4082).
const BERSERK_WIDTH: (f32, f32) = (0.4, 1.5);

/// The ribbons of the share `p` per cent: `⌊p/12⌋ + 1`, at most 8.
fn ribbon_count(p: f32) -> u8 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a share of 0 to a few hundred per cent, its twelfths' whole part"
    )]
    let count = (p / 12.0).clamp(0.0, 7.0) as u8;
    (count + 1).min(BERSERK_RIBBONS)
}
