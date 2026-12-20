//! The Gladiator's sights: his arts' ([`GladSight`]), his rings under the heroic courage and the
//! dagger stare ([`GladRings`]), and a trampling horse's floops ([`HorseFloops`])
//! (docs/re/effects.md, "The Gladiator's sights", "The hit sparks").

use super::*;

/// The Gladiator's sights' textures (803, `cParticleSystem_glad_sm_cast`, its constructor
/// `0x78F640`): the sparks, the hand of god's glow (`GLOW04`, the glow style 1), the awe's auras
/// and the heroism's star (`SPARK07`, the glow style 4).
pub const GLAD_TEXTURES: [&str; 4] = [
    "PARTICLE_SPARK06",
    "PARTICLE_GLOW04",
    "FX_AURA",
    "PARTICLE_SPARK07",
];
/// The green of the sights' glows and stars (`0xFF80FF80`, the draw `0x78F890`), and the half side
/// of the heroism's star in the models' units (`0x78FB27`).
pub const GLAD_GREEN: [f32; 4] = [128.0 / 255.0, 1.0, 128.0 / 255.0, 1.0];
pub const GLAD_STAR_HALF: f32 = 20.0;

/// The sparks' ramp (`0x78FD20`): the entry `i` (`⌊i/2⌋`, `i`, `⌊i/2⌋`), pale green at a spark's
/// birth to black at its death.
pub fn glad_green() -> Ramp {
    Ramp(std::array::from_fn(|i| {
        let full = u8::try_from(i).unwrap_or(u8::MAX);
        let (i, h) = (f32::from(full) / 255.0, f32::from(full / 2) / 255.0);
        [h, i, h, 1.0]
    }))
}

/// The sparks of a sight at most at once.
const GLAD_COUNT: usize = 100;
/// The sparks' life a second, the hand of god's and the heroism's (the start `0x78FD20`, its
/// switch through the table `0x78FFA0`).
const GLAD_SPARK_LIFE: f32 = -400.0;
/// The hand of god's seconds (the start's `0x78FE18`); its sparks' size at its start and their
/// growth by the second of its clock (the run `0x78F6E0`'s float at `0x8982BC`, at `0x78F811`);
/// the spread of their place along each axis and their interval at the detail 2 (the start's);
/// and its glow's half side by the second of its clock (the draw's float at `0x8909EC`, at
/// `0x78F9AE`).
const HAND_OF_GOD: f32 = 2.6;
const HAND_OF_GOD_SIZE: (f32, f32) = (2.0, 3.5);
const HAND_OF_GOD_SPREAD: f32 = 5.0;
const HAND_OF_GOD_INTERVAL: f32 = 0.05;
const HAND_OF_GOD_GLOW: f32 = 7.0;
/// The factors of the hand of god's interval at the options' detail 0, 1 and 2, its class's own:
/// the start's three intervals over the detail 2's (docs/re/effects.md, "The Gladiator's
/// sights", #2817).
const HAND_OF_GOD_FACTORS: [f32; 3] = [1.1, 0.75, 1.0];

/// The factor of the hand of god's interval at the options' detail `detail`
/// ([`HAND_OF_GOD_FACTORS`]), a detail above 2 taking 2's.
pub fn hand_of_god_factor(detail: u8) -> f32 {
    HAND_OF_GOD_FACTORS[usize::from(detail.min(2))]
}

/// The awe's first timer, as it starts (`0x78FEE3`) and as the one before starts it (the run's
/// `0x78F782`); the timer below which one starts the next (the float at `0x8982C0`, at
/// `0x78F7D2`); and their fall a second, the frame's time doubled (`0x78F79F`).
pub(super) const AWE_TIMER: f32 = 3.0;
pub(super) const AWE_NEXT: f32 = 2.85;
pub(super) const AWE_FALL: f32 = 2.0;
/// The awe's auras' half sides: the first's, and what each next one adds (the draw's floats at
/// `0x890F18` and `0x890798`, at `0x78FA8C`–`0x78FA92`).
const AWE_HALVES: (f32, f32) = (30.0, 20.0);
/// The heroism's burst and its end, in seconds of its clock (the start's `0x78FD9D` and its
/// case's); its sparks' pull toward the bone a second (`0x78FDE5`); their size and the spread of
/// their velocity along each axis (the start's).
pub(super) const HEROISM: [f32; 2] = [0.65, 1.3];
const HEROISM_PULL: f32 = 400.0;
const HEROISM_SIZE: f32 = 3.5;
const HEROISM_SPREAD: f32 = 100.0;

/// One of the Gladiator's arts' sights (803, `cParticleSystem_glad_sm_cast`, its start
/// `0x78FD20`, run `0x78F6E0` and draw `0x78F890`; docs/re/effects.md, "The Gladiator's sights"),
/// made as the art's clip starts: the hand of god's (1012) pale green sparks shed at his right hand
/// for 2.6 s under a swelling glow; the awe's (1014) five white snowflake auras on the ground about
/// his feet, one after another; the heroism's (1015) burst of sparks from his right hand, drawn
/// back to it under a green star.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GladSight {
    art: u16,
    pub system: System,
    timers: [f32; 5],
    burst: bool,
}

impl GladSight {
    /// The sight of `art`, where it is the hand of god, the awe or the heroism.
    pub fn new(art: u16) -> Option<Self> {
        let mut timers = [0.0; 5];
        match art {
            1012 | 1015 => {}
            1014 => timers[0] = AWE_TIMER,
            _ => return None,
        }
        Some(Self {
            art,
            system: System::at_factor(
                GLAD_COUNT,
                hand_of_god_factor(DETAIL.load(Ordering::Relaxed)),
            ),
            timers,
            burst: false,
        })
    }

    /// The sparks' layer: their life by [`GLAD_SPARK_LIFE`] a second, the heroism's drawn back
    /// to his hand at [`HEROISM_PULL`] a second each second.
    fn layer(&self) -> Layer {
        Layer {
            life: GLAD_SPARK_LIFE,
            pull: if self.art == 1015 { HEROISM_PULL } else { 0.0 },
            ..Layer::default()
        }
    }

    /// Runs it `dt` seconds on, its bone now at `to` in its frame: the hand of god
    /// sheds a spark at its interval within its spread of the bone, of its size growing by its
    /// clock ([`HAND_OF_GOD_SIZE`]), left where it is born; the awe's timers fall by
    /// [`AWE_FALL`] a second, each starting the next as it passes [`AWE_NEXT`]; the heroism
    /// bursts all its sparks at the bone at its start ([`HEROISM`]), of [`HEROISM_SIZE`] and the
    /// velocity up to [`HEROISM_SPREAD`] along each axis, drawn back to it.
    pub fn update(&mut self, dt: f32, to: [f32; 3], dice: &mut impl Dice) {
        let layers = [self.layer()];
        match self.art {
            1012 => {
                self.system.update(dt, &layers);
                if self.system.clock < HAND_OF_GOD {
                    let (size, growth) = HAND_OF_GOD_SIZE;
                    let block = Block {
                        size: spread(size + growth * self.system.clock, 0.0),
                        offset: spread([0.0; 3], [HAND_OF_GOD_SPREAD; 3]),
                        interval: HAND_OF_GOD_INTERVAL,
                        ..Block::default()
                    };
                    self.system
                        .emit_along(&[block], &layers, GLAD_COUNT, to, dice);
                }
            }
            1014 => {
                self.system.clock += dt;
                for i in 0..self.timers.len() {
                    if self.timers[i] <= 0.0 {
                        continue;
                    }
                    let was = self.timers[i];
                    self.timers[i] = (was - AWE_FALL * dt).max(0.0);
                    if was >= AWE_NEXT
                        && self.timers[i] < AWE_NEXT
                        && let Some(next) = self.timers.get_mut(i + 1)
                    {
                        *next = AWE_TIMER;
                    }
                }
            }
            _ => {
                self.system.update_toward(dt, &layers, to);
                if !self.burst && self.system.clock >= HEROISM[0] {
                    self.burst = true;
                    let block = Block {
                        size: spread(HEROISM_SIZE, 0.0),
                        velocity: spread([0.0; 3], [HEROISM_SPREAD; 3]),
                        ..Block::default()
                    };
                    let first = self.system.particles.len();
                    self.system.burst(&block, GLAD_COUNT, GLAD_COUNT, dice);
                    for particle in &mut self.system.particles[first..] {
                        particle.place = std::array::from_fn(|k| particle.place[k] + to[k]);
                    }
                }
            }
        }
    }

    /// Whether it is over: the hand of god past its seconds with its last spark gone, the awe
    /// with its fifth aura gone, the heroism at its end ([`HEROISM`]) whatever lives.
    pub fn done(&self) -> bool {
        match self.art {
            1012 => self.system.clock >= HAND_OF_GOD && self.system.particles.is_empty(),
            1014 => self.timers.iter().all(|&t| t <= 0.0),
            _ => self.system.clock > HEROISM[1],
        }
    }

    /// Its glow at the bone, the half side and whether it is the heroism's star: the hand of
    /// god's swelling by [`HAND_OF_GOD_GLOW`] a second, the heroism's from its burst.
    pub fn glow(&self) -> Option<(f32, bool)> {
        match self.art {
            1012 => Some((HAND_OF_GOD_GLOW * self.system.clock, false)),
            1015 if self.system.clock >= HEROISM[0] => Some((GLAD_STAR_HALF, true)),
            _ => None,
        }
    }

    /// The awe's auras that show: each one's half side ([`AWE_HALVES`]), its turn (π/6 for the
    /// even ones) and its alpha, whole while its timer is above 1 and fading with it below.
    pub fn auras(&self) -> Vec<(f32, f32, f32)> {
        let (first, step) = AWE_HALVES;
        self.timers
            .iter()
            .zip([0.0_f32, 1.0, 2.0, 3.0, 4.0])
            .filter(|&(&timer, _)| timer > 0.0)
            .map(|(&timer, i)| {
                let turn = if i % 2.0 == 0.0 {
                    std::f32::consts::FRAC_PI_6
                } else {
                    0.0
                };
                (first + step * i, turn, timer.min(1.0))
            })
            .collect()
    }
}

/// The Gladiator's heroic courage's rings' textures (842, its constructor `0x78E910`): the five
/// rings `FX_RINGX1` to `FX_RINGX5` and the glow `FX_RINGXGLOW` under them, each drawn as a flat
/// square of [`GLAD_RINGS_HALF`].
pub const GLAD_RINGS_TEXTURES: [&str; 6] = [
    "FX_RINGX1",
    "FX_RINGX2",
    "FX_RINGX3",
    "FX_RINGX4",
    "FX_RINGX5",
    "FX_RINGXGLOW",
];
/// The dagger stare's rays' texture (842's `+0x2580`), of [`GLAD_RAYS_SEGMENTS`] segments a ring.
pub const GLAD_RAYS_TEXTURE: &str = "FX_GRADIENT3";
pub const GLAD_RAYS_SEGMENTS: u16 = 15;
/// The half side of each of the heroic courage's squares, in the models' units (`0x78ED70`).
pub const GLAD_RINGS_HALF: f32 = 75.0;
/// The heroic courage's ramp's dim blue (32, 32, 128) and its pulse's raise at its peak, (144,
/// 144, 80) more (the floats 176 at `0x898298` and 208 at `0x898294`).
const COURAGE_DIM: [f32; 3] = [32.0, 32.0, 128.0];
const COURAGE_PULSE: [f32; 3] = [144.0, 144.0, 80.0];
/// The entries of the clock a second and of the lag of each ring behind the one within it (the
/// floats 100 at `0x890998` and −100 at `0x892120`, the ring's index times 40).
const COURAGE_ENTRIES: f32 = 100.0;
const COURAGE_LAG: i64 = 40;
/// The dagger stare's three rings' first values, how fast each grows a second and where it goes
/// back to 0 (the float 40 at `0x890974`), and its radii's inner and outer offsets
/// (`0x89076C`, `0x8907D0`).
const STARE_STARTS: [f32; 3] = [0.0, -5.0, -10.0];
const STARE_GROWS: f32 = 40.0;
const STARE_INNER: f32 = 10.0;
const STARE_OUTER: f32 = 50.0;
/// The dagger stare's rays' colour at their brightest, (128, 96, 32) (`0x892118`, `0x896770`).
const STARE_COLOUR: [f32; 3] = [128.0, 96.0, 32.0];

/// The Gladiator's rings under the bearer of his heroic courage (1015) or his dagger stare (1016)
/// (842 of the value 1015 or 1016, its start `0x78F180`, run `0x78EA70` and draw `0x78ED70`;
/// docs/re/effects.md, "The hit sparks"), lying for the art's effect's seconds: the heroic
/// courage's dim blue disc of five rings and a glow, a pale pulse running out across it every 2.56
/// s; the dagger stare's three orange-yellow rings of rays swelling out to the radius 90 every
/// second. No particle.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GladRings {
    /// The art, 1015 or 1016.
    pub art: u16,
    /// Its clock and its seconds, the effect's.
    pub clock: f32,
    pub seconds: f32,
    /// The dagger stare's three rings' values, each from 0 to 40 (`+0x20AC`…).
    values: [f32; 3],
}

impl GladRings {
    /// The rings of `art` for `seconds`, where it is the heroic courage or the dagger stare.
    pub fn new(art: u16, seconds: f32) -> Option<Self> {
        matches!(art, 1015 | 1016).then_some(Self {
            art,
            clock: 0.0,
            seconds,
            values: STARE_STARTS,
        })
    }

    /// Runs it `dt` seconds on: its clock, and each of the dagger stare's values by 40 a second,
    /// back to 0 once it passes 40; whether it still lies (`0x78EA70`).
    pub fn update(&mut self, dt: f32) -> bool {
        self.clock += dt;
        for value in &mut self.values {
            *value += STARE_GROWS * dt;
            if *value > STARE_GROWS {
                *value = 0.0;
            }
        }
        self.clock <= self.seconds
    }

    /// The heroic courage's six squares' colours, the five rings' and then the glow's, in 0 to 1:
    /// the ring `k` in the ramp's entry `(⌊100·t⌋ − 40·k) mod 256`, the glow in `⌊100·t⌋ mod 256`
    /// (`0x78ED70`); `None` for the dagger stare.
    pub fn courage(&self) -> Option<[[f32; 4]; 6]> {
        if self.art != 1015 {
            return None;
        }
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a clock of some seconds times 100, its whole part, as `__ftol` takes it"
        )]
        let now = (self.clock * COURAGE_ENTRIES).clamp(0.0, 1.0e9) as i64;
        let lags: [i64; 6] = [0, 1, 2, 3, 4, 0];
        Some(lags.map(|k| {
            courage_entry(u8::try_from((now - COURAGE_LAG * k).rem_euclid(256)).unwrap_or(0))
        }))
    }

    /// The dagger stare's rings that show: each one's inner and outer radius, `v + 10` and
    /// `v + 50`, and its colour `(⌊128·s⌋, ⌊96·s⌋, ⌊32·s⌋)`, `s = sin(π·(1 − v/40)²)`, of each
    /// value `v` of 0 or more (`0x78EA70`, `0x78ED70`); none for the heroic courage.
    pub fn rays(&self) -> Vec<(f32, f32, [f32; 4])> {
        if self.art != 1016 {
            return Vec::new();
        }
        self.values
            .iter()
            .filter(|&&value| value >= 0.0)
            .map(|&value| {
                let s = (std::f32::consts::PI * (1.0 - value / STARE_GROWS).powi(2)).sin();
                let [r, g, b] = STARE_COLOUR.map(|top| (top * s).trunc().max(0.0) / 255.0);
                (value + STARE_INNER, value + STARE_OUTER, [r, g, b, 1.0])
            })
            .collect()
    }
}

/// The heroic courage's ramp's entry `entry`, of 0 to 255 (`0x78F180`): the dim blue outside 64
/// to 191, and within them the pulse `dim + raise·cos((i − 128)·π/128)`, its peak at 128.
pub(super) fn courage_entry(entry: u8) -> [f32; 4] {
    let c = if (64..=191).contains(&entry) {
        (f32::from(entry.abs_diff(128)) * std::f32::consts::PI / 128.0).cos()
    } else {
        0.0
    };
    let channel = |k: usize| (COURAGE_DIM[k] + COURAGE_PULSE[k] * c).trunc() / 255.0;
    [channel(0), channel(1), channel(2), 1.0]
}

/// The horse's floops' tongues at most at once (`FX_GLAD_SM_HIT`'s 600), their circle's radius
/// and how many a second they come (`0x78EA70`).
const FLOOPS_COUNT: usize = 600;
pub const FLOOPS_RADIUS: f32 = 45.0;
const FLOOPS_RATE: f32 = 400.0;

/// A trampling horse's floops (842, `FX_GLAD_SM_HIT`, its variant 1077; the start `0x78F180`,
/// the run `0x78EA70` and the draw `0x78ED70`), standing at the horse at each frame (its flags
/// `0x202`): tongues of [`MINE_SIGN_TEXTURE`] lying flat on the ground about the horse's feet,
/// each standing on the circle of [`FLOOPS_RADIUS`] at a point at random and pointing out from it
/// at a turn of ±0.1, 400 a second while the trample runs, as the mines' sign makes its own
/// ([`MineSign`]); of a size of 6 ± 3 growing by 8 a second, living 1.7 s (−150), of the ramp
/// [`HorseFloops::ramp`], added by their alpha (the flags `0x8D`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HorseFloops {
    pub system: System,
    due: f32,
}

impl Default for HorseFloops {
    fn default() -> Self {
        Self::new()
    }
}

impl HorseFloops {
    /// The floops as they start.
    pub fn new() -> Self {
        Self {
            system: System::new(FLOOPS_COUNT),
            due: 0.0,
        }
    }

    fn layer() -> Layer {
        Layer {
            life: -150.0,
            size: 8.0,
            ..Layer::default()
        }
    }

    /// Its ramp (`+0x20B4`): from (228, 7, 7) of 256 at the alpha 1, to (203, 126, 1) at 0.79
    /// over 96 entries, to (141, 141, 0) at 0.55 over 49, to (64, 64, 64) at 0.25 over 111.
    pub fn ramp() -> Ramp {
        let c = |r: f32, g: f32, b: f32, a: f32| [r / 256.0, g / 256.0, b / 256.0, a];
        Ramp::new(
            c(228.0, 7.0, 7.0, 1.0),
            &[
                (c(203.0, 126.0, 1.0, 0.79), 96),
                (c(141.0, 141.0, 0.0, 0.55), 49),
                (c(64.0, 64.0, 64.0, 0.25), 111),
            ],
        )
    }

    /// A run of `dt` seconds (`0x78EA70`): its tongues age, and while `on`, the trample running,
    /// new ones stand on its circle, each at a point at random, its turn pointing out; the
    /// count due starts again past 100.
    pub fn update(&mut self, dt: f32, on: bool, dice: &mut impl Dice) {
        let layers = [Self::layer()];
        self.system.update(dt, &layers);
        if !on {
            return;
        }
        self.due += dt * FLOOPS_RATE;
        if self.due > MINE_SIGN_TOP {
            self.due = 0.0;
        }
        while self.due >= 1.0 {
            let a = std::f32::consts::TAU * dice.unit();
            let (sin, cos) = a.sin_cos();
            let block = Block {
                size: spread(6.0, 3.0),
                angle: spread(std::f32::consts::FRAC_PI_2 - a, 0.1),
                offset: spread([FLOOPS_RADIUS * cos, FLOOPS_RADIUS * sin, 0.0], [0.0; 3]),
                ..Block::default()
            };
            self.system.burst(&block, 1, FLOOPS_COUNT, dice);
            self.due -= 1.0;
        }
    }
}
