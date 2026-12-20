//! The teleport's sight: [`TeleportSight`] and its sparks, [`TeleportSpark`] (docs/re/effects.md,
//! "The teleport").

use super::*;

/// The teleport's sights' texture (774 `FX_TELEPORT_OUT` and 775 `FX_TELEPORT_IN`, one class,
/// `cParticleSystem_teleport`, its constructor `0x771370`), their particles, their world light and
/// their corners' colours (from the bottom left, the top left, the bottom right and the top right),
/// a blue.
pub const TELEPORT_TEXTURE: &str = "PARTICLE_SPARK02";
const TELEPORT_COUNT: usize = 500;
pub const TELEPORT_LIGHT: f32 = 170.0;
pub const TELEPORT_CORNERS: [[f32; 4]; 4] = [
    [0x55 as f32 / 255.0, 0x66 as f32 / 255.0, 1.0, 1.0],
    [0x66 as f32 / 255.0, 0x55 as f32 / 255.0, 1.0, 1.0],
    [0x66 as f32 / 255.0, 0x66 as f32 / 255.0, 1.0, 1.0],
    [0x55 as f32 / 255.0, 0x55 as f32 / 255.0, 1.0, 1.0],
];
/// The ring's radius and its height over its place, the half side of its sparks, and its stages'
/// paces in the run's time (the time times the cast's rate): how fast its arc opens and closes,
/// in radians a second, how fast its cylinder rises and sinks, and how long it holds and pauses.
const TELEPORT_RING: f32 = 30.0;
const TELEPORT_HEIGHT: f32 = 50.0;
const TELEPORT_SPARK: f32 = 7.0;
const TELEPORT_OPENS: f32 = 6.0;
const TELEPORT_RISES: f32 = 25.0;
const TELEPORT_HOLDS: f32 = 0.3;

/// A spark of the teleport: its angle about the ring and its rate, its bob's phase, its star's
/// turn, and for one that broke away its place, its velocity and its life.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct TeleportSpark {
    angle: f32,
    rate: f32,
    bob: f32,
    pub(super) turn: f32,
    pub(super) loose: Option<([f32; 3], [f32; 3], f32)>,
}

/// The stages of a teleport's sight (`+0x20B0`).
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
enum TeleportStage {
    Opens,
    Rises,
    Holds,
    Waits,
    Sinks,
    Closes,
    Done,
}

/// The teleport's sight (774 at the caster's departure, 775 at the arrival; its start `0x771E20`,
/// run `0x771410` and draw `0x771C10`; #1092): 500 sparks on a ring of 30 about its place, 50
/// over it, each running about it at its own rate either way; the ring opens from an arc to the
/// whole circle, rises into a cylinder of 0 to 100, holds 0.3 s, when the hero is put at the
/// arrival, and 0.3 s more, then sinks and closes as it came; a spark now and then breaks away,
/// falls bouncing on the ground and shrinks, and comes back to the ring. Its time runs at the
/// cast's rate; it is added by its alpha in its blue corners, each star at a turn rolled over a
/// whole turn as it is put on the ring and never turned after (the billboards' flags 5, #3455).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TeleportSight {
    pub(super) sparks: Vec<TeleportSpark>,
    arc: f32,
    height: f32,
    timer: f32,
    stage: TeleportStage,
    rate: f32,
}

impl TeleportSight {
    /// A sight at the cast's rate `rate` of the rolls of `dice`: each spark's bob's phase, its
    /// rate of 0.5 to 3 a second either way and its star's turn.
    pub fn new<D: Dice>(rate: f32, dice: &mut D) -> Self {
        let sparks = (0..TELEPORT_COUNT)
            .map(|_| {
                let bob = ROLLED_TURN * dice.unit();
                let speed = 2.5 * dice.unit() + 0.5;
                let rate = if dice.below(2) == 1 { speed } else { -speed };
                TeleportSpark {
                    angle: 0.0,
                    rate,
                    bob,
                    turn: ROLLED_TURN * dice.unit(),
                    loose: None,
                }
            })
            .collect();
        Self {
            sparks,
            arc: 0.0,
            height: 0.0,
            timer: TELEPORT_HOLDS,
            stage: TeleportStage::Opens,
            rate: rate.max(f32::EPSILON),
        }
    }

    /// A ring spark's place about its sight's place: `(30 cos φ, 30 sin φ, 50 + H sin θ)`.
    fn ringed(&self, spark: &TeleportSpark) -> [f32; 3] {
        [
            TELEPORT_RING * spark.angle.cos(),
            TELEPORT_RING * spark.angle.sin(),
            TELEPORT_HEIGHT + self.height * spark.bob.sin(),
        ]
    }

    /// Whether its hold has ended, when its caster is put at the arrival (`0x771410`): the
    /// departure's stands where he was from then, the arrival's rides on him.
    pub fn arrived(&self) -> bool {
        self.stage >= TeleportStage::Waits
    }

    /// A run of `dt` seconds, the ground at the height `ground` in its frame, of the rolls of
    /// `dice`; whether the hero is put at the arrival now, as its hold ends.
    pub fn update(&mut self, dt: f32, ground: f32, dice: &mut impl Dice) -> bool {
        if dt > 1.0 || self.stage == TeleportStage::Done {
            return false;
        }
        let d = dt * self.rate;
        let tau = std::f32::consts::TAU;
        let mut arrives = false;
        // Each of the arc's and the height's stages tests its end before it steps on, so that it
        // ends a run after its value is reached (`0x771410`, #4079).
        match self.stage {
            TeleportStage::Opens => {
                if self.arc >= tau {
                    self.arc = tau;
                    self.stage = TeleportStage::Rises;
                } else {
                    self.arc += TELEPORT_OPENS * d;
                }
            }
            TeleportStage::Rises => {
                if self.height >= TELEPORT_HEIGHT {
                    self.height = TELEPORT_HEIGHT;
                    self.stage = TeleportStage::Holds;
                } else {
                    self.height += TELEPORT_RISES * d;
                }
            }
            TeleportStage::Holds => {
                self.timer -= d;
                if self.timer <= 0.0 {
                    self.timer = TELEPORT_HOLDS;
                    self.stage = TeleportStage::Waits;
                    arrives = true;
                }
            }
            TeleportStage::Waits => {
                self.timer -= d;
                if self.timer <= 0.0 {
                    self.stage = TeleportStage::Sinks;
                }
            }
            TeleportStage::Sinks => {
                if self.height <= 0.0 {
                    self.height = 0.0;
                    self.stage = TeleportStage::Closes;
                } else {
                    self.height -= TELEPORT_RISES * d;
                }
            }
            TeleportStage::Closes => {
                if self.arc <= 0.0 {
                    self.arc = 0.0;
                    self.stage = TeleportStage::Done;
                } else {
                    self.arc -= TELEPORT_OPENS * d;
                }
            }
            TeleportStage::Done => {}
        }
        let arc = self.arc;
        for index in 0..self.sparks.len() {
            let spark = self.sparks[index];
            let next = match spark.loose {
                None => {
                    let mut spark = spark;
                    spark.angle += spark.rate * d;
                    if arc > 0.0 {
                        spark.angle = spark.angle.rem_euclid(arc);
                    } else {
                        spark.angle = 0.0;
                    }
                    spark.bob = (spark.bob + d).rem_euclid(tau);
                    if dice.below(5001) == 0 {
                        let at = self.ringed(&spark);
                        let length = at.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-6);
                        let speed = 10.0 * (dice.unit() + 1.0);
                        spark.loose =
                            Some((at, at.map(|v| v / length * speed), TELEPORT_SPARK - d));
                    }
                    spark
                }
                Some((mut at, mut velocity, mut life)) => {
                    for (axis, speed) in at.iter_mut().zip(velocity) {
                        *axis += speed * d;
                    }
                    velocity[2] -= 90.0 * d;
                    if at[2] < ground {
                        velocity[2] *= -0.9;
                    }
                    life -= 2.0 * d;
                    let mut spark = spark;
                    spark.loose = if life <= 0.0 {
                        spark.angle = 0.0;
                        spark.turn = ROLLED_TURN * dice.unit();
                        None
                    } else {
                        Some((at, velocity, life))
                    };
                    spark
                }
            };
            self.sparks[index] = next;
        }
        arrives
    }

    /// Whether it ended, its arc closed.
    pub fn done(&self) -> bool {
        self.stage == TeleportStage::Done
    }

    /// Its sparks, each a place about its own, a half side and its star's turn: the ring's of 7,
    /// the loose ones' their life, now and then 10 to 12 more (`rand() % 51` 0).
    pub fn sparks(&self, dice: &mut impl Dice) -> Vec<([f32; 3], f32, f32)> {
        self.sparks
            .iter()
            .map(|spark| match spark.loose {
                None => (self.ringed(spark), TELEPORT_SPARK, spark.turn),
                Some((at, _, life)) => {
                    let size = if dice.below(51) == 0 {
                        let more = f32::from(u16::try_from(dice.below(3)).unwrap_or(0));
                        life + 10.0 + more
                    } else {
                        life
                    };
                    (at, size, spark.turn)
                }
            })
            .collect()
    }
}
