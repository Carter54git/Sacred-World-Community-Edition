//! The butterflies' swarms (docs/re/effects.md, "The butterflies"; `cParticleSystem_butterfly`,
//! `0x79B020`): a swarm rolled as it is made ([`Swarm::new`]), its butterflies' rolls and their
//! flutter about the point above it ([`Fly`]), in the effects' frame and the models' units. A
//! swarm wanders as [`crate::particles::wandered`] and [`crate::particles::bounced`] turn it.

use crate::particles::rolled_colour;
use crate::spawning::Dice;

/// The swarms an entry of the butterflies makes (the event of kind 10, its count set at
/// `0x419E35` and run down at `0x41A0DB`).
pub const SWARMS: u32 = 10;
/// One swarm in this many glows (the event's `+0x38` of 1, rolled at `0x419F9F`–`0x419FAF`).
pub const GLOWS_ONE_IN: u32 = 31;
/// The most of a swarm's turn, in radians a second (the float `0x8907E4`, stored at `0x5A3BDC`).
const TURN_MOST: f32 = 0.3;
/// The least of a swarm's speed, in the effects' frame's units a second, its roll reaching twice
/// it (the float `0x890798`, at `0x79B81C`–`0x79B843`).
const SPEED_LEAST: f32 = 20.0;
/// The least butterflies of a swarm and the span of their roll (`0x79B749`–`0x79B763`).
const FLIES: (u32, u32) = (3, 4);
/// A butterfly's spread about its swarm along the ground as it starts, in the models' units
/// (`0x79B7B4`–`0x79B7E5`).
const FLY_SPREAD: f32 = 5.0;
/// A butterfly's height over its swarm as it starts and that height's spread, in the models' units
/// (`0x79B7B4`–`0x79B7E5`).
const FLY_HEIGHT: (f32, f32) = (20.0, 12.0);
/// The least seconds to a butterfly's turn and their roll's span (the floats `0x890670` and
/// `0x8984F8`, at `0x79B0DD`–`0x79B0E9`).
const TURN_TIMER: (f32, f32) = (0.5, 0.7);
/// A butterfly's flutter's speed a second, in the models' units (the float `0x897814`, at
/// `0x79B2A2`–`0x79B2BE`).
pub const FLUTTER: f32 = 13.0;
/// A butterfly's pull toward the point [`ABOVE`] its swarm, in the models' units a second (the
/// float `0x890918`, at `0x79B26B`–`0x79B287`).
pub const PULL: f32 = 8.0;
/// The height of the point over the swarm that pulls its butterflies, in the models' units (the
/// float `0x8907D0`, at `0x79B1AB`).
pub const ABOVE: f32 = 50.0;
/// A butterfly's life's fall a second (the float `0x890998`, at `0x79B074`).
pub const LIFE_FALL: f32 = 100.0;
/// A butterfly's whole life, from which it falls and to which it loops (the float `0x890908`, at
/// `0x79B0A6`).
pub const LIFE: f32 = 255.0;
/// The block's colour and its spread, a colour of its own for each butterfly (`0xFF808080` ±
/// `0x7F7F7F`, `0x79B7F5`, `0x79B7FF`).
pub const COLOUR: [f32; 3] = [128.0 / 255.0; 3];
pub const SPREAD: [f32; 3] = [127.0 / 255.0; 3];

/// A swarm as it is made: the way it goes in the effects' frame, how fast it turns, in radians a
/// second, and goes, in the frame's units a second, whether it glows, and its butterflies.
#[derive(Clone, Debug, PartialEq)]
pub struct Swarm {
    pub way: [f32; 2],
    pub turn: f32,
    pub speed: f32,
    pub glow: bool,
    pub flies: Vec<Fly>,
}

impl Swarm {
    /// A swarm rolled by `dice`: one in [`GLOWS_ONE_IN`] glows, its way any, its turn up to
    /// [`TURN_MOST`], its speed [`SPEED_LEAST`] to twice it, whole, and its butterflies, as many as
    /// [`FLIES`] rolls ([`Fly::new`]).
    pub fn new(dice: &mut impl Dice) -> Self {
        let glow = dice.below(GLOWS_ONE_IN) == 0;
        let way = crate::flight::unit([dice.signed(), dice.signed()]).unwrap_or([1.0, 0.0]);
        let turn = dice.unit() * TURN_MOST;
        let speed = (SPEED_LEAST * (1.0 + dice.unit())).floor();
        let count = FLIES.0 + dice.below(FLIES.1);
        Self {
            way,
            turn,
            speed,
            glow,
            flies: (0..count).map(|_| Fly::new(dice)).collect(),
        }
    }
}

/// A butterfly: its offset from its swarm and its velocity a second, in the models' units, the
/// seconds to its next turn, its life and its colour, of 1.
#[derive(Clone, Debug, PartialEq)]
pub struct Fly {
    pub offset: [f32; 3],
    pub velocity: [f32; 3],
    pub timer: f32,
    pub life: f32,
    pub colour: [f32; 3],
}

impl Fly {
    /// A butterfly rolled by `dice`: [`FLY_SPREAD`] about its swarm along the ground and
    /// [`FLY_HEIGHT`] over it, still, its turn at once, its whole life, and its colour
    /// ([`COLOUR`], [`SPREAD`]).
    pub fn new(dice: &mut impl Dice) -> Self {
        let (height, spread) = FLY_HEIGHT;
        let offset = [
            FLY_SPREAD * dice.signed(),
            FLY_SPREAD * dice.signed(),
            height + spread * dice.signed(),
        ];
        Self {
            offset,
            velocity: [0.0; 3],
            timer: 0.0,
            life: LIFE,
            colour: rolled_colour(COLOUR, SPREAD, dice),
        }
    }

    /// Runs the butterfly `dt` seconds on: its life falls, looping; at its turn, every
    /// [`TURN_TIMER`]'s seconds, a velocity of [`FLUTTER`] any way and [`PULL`] toward the point
    /// [`ABOVE`] its swarm; and it moves along its velocity.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        self.life -= LIFE_FALL * dt;
        if self.life < 0.0 {
            self.life += LIFE;
        }
        self.timer -= dt;
        if self.timer <= 0.0 {
            let (least, span) = TURN_TIMER;
            self.timer = least + span * dice.unit();
            let wander = normalized([dice.signed(), dice.signed(), dice.signed()]);
            let [x, y, z] = self.offset;
            let pull = normalized([-x, -y, ABOVE - z]);
            self.velocity = std::array::from_fn(|k| wander[k] * FLUTTER + pull[k] * PULL);
        }
        for (offset, velocity) in self.offset.iter_mut().zip(self.velocity) {
            *offset += velocity * dt;
        }
    }
}

/// `v` of unit length, 0 where it has none.
fn normalized(v: [f32; 3]) -> [f32; 3] {
    crate::flight::unit(v).unwrap_or([0.0; 3])
}

#[cfg(test)]
mod tests;
