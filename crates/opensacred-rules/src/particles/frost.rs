//! The ring of frost and the ice splinters: [`Iceberg`] and [`IceSplinters`] (docs/re/effects.md,
//! "The ring of frost", "The ice splinters").

use super::*;

/// The look of an object of the ring of frost 35, `cParticleSystem_circleofice` (840, its start
/// `0x78E070`, its run `0x78DC10` and its draw `0x78DD00`; docs/re/effects.md, "The ring of
/// frost"), where it stands for its seconds: for its first 1.5 s a strike of light flickering
/// down on its place ([`ICE_STRIKE_QUAD`]), its frame of eight rolled anew every 0.07 s, over a
/// glow; then a burst of sparks falling about it, and its iceberg ([`ICE_MODELS`], turned at
/// random) standing on a wider glow to its end. Its light is 150.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Iceberg {
    pub sparks: System,
    /// Its clock (`+0x20A0`).
    pub clock: f32,
    /// Its strike's frame (`+0x20B4`, 0 to 7): its texture the half of it, its half of the
    /// texture's breadth the rest ([`Iceberg::strike`]).
    pub frame: u8,
    /// Its iceberg's angle about the upright (`+0x20AC`) and its model of the four (`+0x21C4`).
    pub turn: f32,
    #[serde(with = "crate::fixed::index")]
    pub model: usize,
    seconds: f32,
    flicker: f32,
    stands: bool,
}

/// The strikes' textures (`+0x21D4`, two frames each), their quad (`+0x2144`: from −60 to 60
/// across and −40 to 400 up, the texture's `u` up it and its `v` across), the glow's texture and
/// its half sides while it strikes and while it stands, a hero's colour (`+0x20B8`), the
/// icebergs, a hero's texture of them, the sparks' texture and the light; a creature's colour and
/// texture show at no cast (docs/re/effects.md, "The ring of frost").
pub const ICE_STRIKES: [&str; 4] = [
    "FX_LIGHTSTRIKE01",
    "FX_LIGHTSTRIKE02",
    "FX_LIGHTSTRIKE03",
    "FX_LIGHTSTRIKE04",
];
pub const ICE_STRIKE_QUAD: [f32; 4] = [-60.0, 60.0, -40.0, 400.0];
pub const ICE_GLOW_TEXTURE: &str = "PARTICLE_GLOW03";
pub const ICE_GLOW_HALVES: [f32; 2] = [25.0, 50.0];
pub const ICE_COLOUR: [f32; 4] = [1.0; 4];
pub const ICE_MODELS: [&str; 4] = [
    "ICEBERG01.GRN",
    "ICEBERG02.GRN",
    "ICEBERG03.GRN",
    "ICEBERG04.GRN",
];
pub const ICE_TEXTURE: &str = "ICEBERG";
pub const ICE_SPARK_TEXTURE: &str = "PARTICLE_SPARK02";
pub const ICE_LIGHT: f32 = 150.0;
/// How long it strikes, how often its strike's frame changes, and its sparks (`0x5A0C50`'s count
/// for the type 840, all of them in its burst).
const ICE_STRIKES_FOR: f32 = 1.5;
pub(super) const ICE_FLICKER: f32 = 0.07;
const ICE_SPARKS: usize = 50;

impl Iceberg {
    /// An object of the ring of frost for `seconds` (`0x78D870`, `0x78E070`): its iceberg's model
    /// rolled first, as its constructor rolls it, then its angle.
    pub fn new(seconds: f32, dice: &mut impl Dice) -> Self {
        let model = usize::try_from(dice.below(4)).unwrap_or(0);
        let turn = dice.unit() * std::f32::consts::TAU;
        Self {
            sparks: System::new(ICE_SPARKS),
            clock: 0.0,
            frame: 0,
            turn,
            model,
            seconds,
            flicker: 0.0,
            stands: false,
        }
    }

    /// Its sparks' layer (`+0x20BC`): the life −150 a second.
    pub fn layer() -> Layer {
        Layer {
            life: -150.0,
            ..Layer::default()
        }
    }

    /// Its sparks' ramp (`+0x21FC`): the grey of its entry, from white at their birth to black.
    pub fn ramp() -> Ramp {
        Ramp(std::array::from_fn(|k| {
            let grey = f32::from(u8::try_from(k).unwrap_or(u8::MAX)) / 255.0;
            [grey, grey, grey, 0.0]
        }))
    }

    /// Its sparks' block (`+0x20DC`): the size 10, 30 up within 30 of its place along each axis,
    /// flying at up to 10 along each, falling by 140 ± 20 a second.
    fn burst() -> Block {
        Block {
            buoyancy: spread(140.0, 20.0),
            size: spread(10.0, 0.0),
            velocity: spread([0.0; 3], [10.0; 3]),
            offset: spread([0.0, 0.0, 30.0], [30.0; 3]),
            ..Block::default()
        }
    }

    /// A run of `dt` seconds (`0x78DC10`): striking, its frame rolled anew every 0.07 s, and past
    /// 1.5 s its burst; standing, its sparks age, bouncing on the ground.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        self.clock += dt;
        if self.stands {
            self.sparks.update_over(dt, &[Self::layer()], Some(0.0));
            return;
        }
        if self.clock > ICE_STRIKES_FOR {
            let block = Self::burst();
            for _ in 0..ICE_SPARKS {
                self.sparks.particles.push(born(&block, 0, dice));
            }
            self.stands = true;
        }
        self.flicker += dt;
        if self.flicker > ICE_FLICKER {
            self.flicker -= ICE_FLICKER;
            self.frame = u8::try_from(dice.below(8)).unwrap_or(0);
        }
    }

    /// Whether it strikes yet, before its iceberg stands.
    pub fn striking(&self) -> bool {
        !self.stands
    }

    /// Its strike's texture (of [`ICE_STRIKES`]) and the texture's breadth it takes, from its
    /// left edge to its right: an even frame's from a half to nothing, an odd frame's from all of
    /// it to a half.
    pub fn strike(&self) -> (usize, [f32; 2]) {
        strike_frame(self.frame)
    }

    /// Whether it ended: standing past its seconds.
    pub fn done(&self) -> bool {
        self.stands && self.clock > self.seconds
    }
}

/// A strike of light's frame `frame` (0 to 7, `rand() & 7`): its texture of [`ICE_STRIKES`], the
/// half of it, and the texture's breadth it takes from its left edge to its right, an even
/// frame's from a half to nothing, an odd frame's from all of it to a half (the ring of frost's
/// and the light strikes' draws, `0x78DD00`, `0x770F30`).
pub fn strike_frame(frame: u8) -> (usize, [f32; 2]) {
    let texture = usize::from(frame / 2);
    if frame.is_multiple_of(2) {
        (texture, [0.5, 0.0])
    } else {
        (texture, [1.0, 0.5])
    }
}

/// The ice splinters' model and textures (839, `0x78CA30`): the icicle (the first of the three
/// it loads, the one drawn, a hero's in its model's own texture), the others' icicles' texture,
/// the rings' and the sparks'.
pub const SPLINTER_MODEL: &str = "ICICLE01.GRN";
pub const SPLINTER_OTHERS_TEXTURE: &str = "ICICLE2";
pub const SPLINTER_RING_TEXTURE: &str = "FX_CIRCLE02";
pub const SPLINTER_SPARK_TEXTURE: &str = "PARTICLE_SPARK07";
const SPLINTER_SHARDS: usize = 5;
const SPLINTER_COUNT: usize = 200;
/// How many of the places it passed each icicle draws a ring at (of the ten it keeps).
pub const SPLINTER_RINGS: usize = 4;

/// The ice splinters (839, `cParticleSystem_icebullets`, `0x78D640`, `0x78CD10`, `0x78CF50`):
/// five icicles about their place, each within 20 of it along each axis, laid along their flight
/// and turning about it at a radian a second, each trailing rings at the places they passed, one
/// every 0.1 s; at their end they burst into 40 sparks each, which fall and bounce off the
/// ground.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IceSplinters {
    pub system: System,
    /// The icicles' offsets from their place.
    pub offsets: [[f32; 3]; SPLINTER_SHARDS],
    /// How long they flew, their turn about their flight in radians.
    pub clock: f32,
    /// The time to the next ring's place, from 1 down by 10 a second (`+0x265C`).
    pub timer: f32,
    /// The places they passed, the newest first (`+0x25E4`).
    pub history: [Option<[f32; 3]>; SPLINTER_RINGS],
    pub hero: bool,
    burst: bool,
}

impl IceSplinters {
    /// The splinters leaving `start` in the models' frame, a hero's or another's.
    pub fn new(start: [f32; 3], hero: bool, dice: &mut impl Dice) -> Self {
        let mut history = [None; SPLINTER_RINGS];
        history[0] = Some(start);
        Self {
            system: System::new(SPLINTER_COUNT),
            offsets: std::array::from_fn(|_| spread_3(spread([0.0; 3], [20.0; 3]), dice)),
            clock: 0.0,
            timer: 1.0,
            history,
            hero,
            burst: false,
        }
    }

    /// Whether they still fly: drawn as icicles and rings, not burst.
    pub fn flying(&self) -> bool {
        !self.burst
    }

    /// The sparks' ramp (`+0x20A8`): each entry `i` a hero's blue white `(⌊i/2⌋, ⌊i/2⌋, i)`,
    /// another's grey `⌊i/4⌋`, in 255ths, its alpha 0 (drawn whole).
    pub fn ramp(&self) -> Ramp {
        let hero = self.hero;
        Ramp(std::array::from_fn(|i| {
            let i = f32::from(u8::try_from(i).unwrap_or(u8::MAX));
            if hero {
                let half = (i / 2.0).floor();
                [half / 255.0, half / 255.0, i / 255.0, 0.0]
            } else {
                let grey = (i / 4.0).floor() / 255.0;
                [grey, grey, grey, 0.0]
            }
        }))
    }

    /// A run of `dt` seconds at `place` in the models' frame, `ground` the ground's height under
    /// it: they turn, and while they fly take a ring's place every 0.1 s; their sparks age,
    /// their upward velocity turned back at the ground (`0x7645C0` of the mode 0).
    pub fn update(&mut self, dt: f32, place: [f32; 3], ground: f32) {
        self.clock += dt;
        if !self.burst {
            self.timer -= 10.0 * dt;
            if self.timer <= 0.0 {
                self.history.rotate_right(1);
                self.history[0] = Some(place);
                self.timer = 1.0;
            }
        }
        let layers = [Layer {
            life: -150.0,
            ..Layer::default()
        }];
        self.system.update_over(dt, &layers, Some(ground));
    }

    /// The rings to draw: each icicle's at each place it passed, its centre, its half side
    /// `2·((2 − timer) + j)` for the `j`-th place back, and its colour's share, the last fading
    /// by the timer; none once they burst.
    pub fn rings(&self) -> Vec<([f32; 3], f32, f32)> {
        if self.burst {
            return Vec::new();
        }
        let mut rings = Vec::new();
        for offset in &self.offsets {
            for (j, place) in self.history.iter().enumerate() {
                let Some(place) = place else {
                    continue;
                };
                // A place not yet passed is skipped, as the original skips one of x and y 0.
                let j = f32::from(u8::try_from(j).unwrap_or(0));
                let share = if j >= 3.0 { self.timer } else { 1.0 };
                rings.push((
                    std::array::from_fn(|k| place[k] + offset[k]),
                    2.0 * ((2.0 - self.timer) + j),
                    share,
                ));
            }
        }
        rings
    }

    /// Their end at `place`, flying along the unit `direction`, both in the models' frame, at
    /// their time's end or at a cell that stops them: the icicles go, 40 sparks bursting from
    /// each, flying on at 70 along their way within 10 along each axis.
    pub fn burst(&mut self, place: [f32; 3], direction: [f32; 3], dice: &mut impl Dice) {
        if self.burst {
            return;
        }
        self.burst = true;
        let per = SPLINTER_COUNT / SPLINTER_SHARDS;
        for offset in self.offsets {
            let block = Block {
                buoyancy: spread(140.0, 20.0),
                size: spread(2.0, 0.0),
                velocity: spread(direction.map(|d| 70.0 * d), [10.0; 3]),
                offset: spread(std::array::from_fn(|k| place[k] + offset[k]), [2.0; 3]),
                ..Block::default()
            };
            self.system.burst(&block, per, SPLINTER_COUNT, dice);
        }
    }

    /// Whether they ended: burst and no spark alive.
    pub fn done(&self) -> bool {
        self.burst && self.system.particles.is_empty()
    }
}
