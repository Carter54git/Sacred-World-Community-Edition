//! The dragons' fire and the lava: the dragons' breath ([`DragonFire`], [`dragon_fire_variant`]),
//! its fire on the ground ([`GroundFire`]) and the lava's bursts and their small fires
//! ([`lava_bursts`], [`LavaBurst`], [`LavaFlames`]) (docs/re/effects.md, "The dragons' fire", "The
//! lava bursts").

use super::*;

/// The dragons' breath's textures by its variant (`0x77AA20`), its grid, how long it waits before
/// it burns and when it ends, its flames' speed and its light while it burns (`0x77AAE0`).
pub const DRAGON_FIRE_TEXTURES: [&str; 3] =
    ["PARTICLE_FIRE01", "PARTICLE_FIRE06", "PARTICLE_FIRE07"];
pub const DRAGON_FIRE_GRID: u8 = 4;
const DRAGON_FIRE_WAITS: f32 = 1.5;
const DRAGON_FIRE_ENDS: f32 = 4.0;
const DRAGON_FIRE_SPEED: f32 = 1000.0;
pub const DRAGON_FIRE_LIGHT: f32 = 400.0;
/// Its particles at most (`0x5A0C50`).
const DRAGON_FIRE_COUNT: usize = 500;
/// How often it lays a fire on the ground while it burns (`0x77AB8C`).
const GROUND_FIRE_EVERY: f32 = 0.3;

/// A dragon's breath of fire, `cParticleSystem_dragonfire` (`FX_DRAGONFIRE`, 852, its start
/// `0x77AE90`, its run `0x77AAE0` and its draw `0x77AC20`; docs/re/effects.md, "The dragons'
/// fire"), which keeps to the dragon's head: for 1.5 s nothing, then until 4 s a flame of its
/// variant's texture every 0.001 s at the head, within 5 of it on each axis, leaving along the
/// head's own `+y` at 1,000 ± 50 on each axis, of a size of 7 ± 3 that grows by 80 a second and
/// an angle of π ± π, living 0.2 s (−1,300), added whole, turned, its 4 × 4 frames played once
/// over its life; it lights the night by 400 while it burns, and lays a [`GroundFire`] where its
/// head is above the ground every 0.3 s from a first moment at random below 0.3 s.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DragonFire {
    #[serde(skip)]
    pub system: System,
    pub variant: u8,
    clock: f32,
    next: f32,
    alive: bool,
}

impl DragonFire {
    /// A breath of the variant `variant` (the FX event's `+0x38`).
    pub fn new(variant: u8, dice: &mut impl Dice) -> Self {
        let roll = dice.unit();
        Self {
            system: System::new(DRAGON_FIRE_COUNT),
            variant,
            clock: 0.0,
            next: roll * GROUND_FIRE_EVERY,
            alive: true,
        }
    }

    /// Its layer: the life −1,300 a second, the size +80.
    fn layer() -> Layer {
        Layer {
            life: -1300.0,
            size: 80.0,
            ..Layer::default()
        }
    }

    /// Its block at the detail 2, its flames' velocity `velocity`.
    fn block(velocity: [f32; 3]) -> Block {
        Block {
            size: spread(7.0, 3.0),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            velocity: spread(velocity, [50.0; 3]),
            offset: spread([0.0; 3], [5.0; 3]),
            interval: 0.001,
            ..Block::default()
        }
    }

    /// A run of `dt` seconds, the head now at `to` in its frame and its `−y` axis
    /// `along` (of length 1): whether it lays a fire on the ground at `to` this run.
    pub fn update(&mut self, dt: f32, to: [f32; 3], along: [f32; 3], dice: &mut impl Dice) -> bool {
        self.clock += dt;
        if self.clock <= DRAGON_FIRE_WAITS {
            return false;
        }
        let layers = [Self::layer()];
        self.system.clock = self.clock - dt;
        self.system.update(dt, &layers);
        let velocity = along.map(|axis| axis * DRAGON_FIRE_SPEED);
        self.system.emit_along(
            &[Self::block(velocity)],
            &layers,
            DRAGON_FIRE_COUNT,
            to,
            dice,
        );
        if self.clock > DRAGON_FIRE_ENDS {
            self.alive = false;
            return false;
        }
        self.next -= dt;
        if self.next >= 0.0 {
            return false;
        }
        self.next = GROUND_FIRE_EVERY;
        true
    }

    /// Whether it burns: past its wait and before its end, so that it lights the night.
    pub fn burns(&self) -> bool {
        self.alive && self.clock > DRAGON_FIRE_WAITS
    }

    /// Whether it ended (`+0x20B4` 0), its flames with it.
    pub fn done(&self) -> bool {
        !self.alive
    }
}

/// The variant of the breath of a dragon of type `creature` (`0x4E3B6D`): 1 for the types 74 and
/// 100, 2 for 88, 0 for the others.
pub fn dragon_fire_variant(creature: u32) -> u8 {
    match creature {
        74 | 100 => 1,
        88 => 2,
        _ => 0,
    }
}

/// The fires on the ground's FX type (`FX_DRAGON_GROUNDFIRE`), their textures by their variant
/// (`0x7AAFB0`), and their light.
pub const GROUND_FIRE: u16 = 923;
pub const GROUND_FIRE_TEXTURES: [&str; 3] =
    ["PARTICLE_FIRE02", "PARTICLE_FIRE05", "PARTICLE_FIRE08"];
pub const GROUND_FIRE_LIGHT: f32 = 200.0;
/// How long a fire on the ground makes flames (`0x7AB070`).
const GROUND_FIRE_BURNS: f32 = 2.0;
const GROUND_FIRE_COUNT: usize = 100;

/// A fire that a dragon's breath lays on the ground, `cParticleSystem_dragon_groundfire`
/// (`FX_DRAGON_GROUNDFIRE`, 923, its start `0x7AB1A0`, its run `0x7AB070` and its draw
/// `0x7AB0E0`), of its breath's variant: for 2 s a flame every 0.04 s within 50 of its place on
/// the ground along each of its axes, of a size of 40 ± 10 that shrinks by 17 a second, living
/// 2.55 s (−100), standing on its foot, added whole in a grey of 200/256 that rises from nothing
/// over the first 10 entries of its ramp and falls to nothing over the last 46, its 4 × 4 frames
/// played once over its life; it lights the night by 200 while a flame lives.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GroundFire {
    #[serde(skip)]
    pub system: System,
    pub variant: u8,
    clock: f32,
}

impl GroundFire {
    /// A fire of the variant `variant`.
    pub fn new(variant: u8) -> Self {
        Self {
            system: System::new(GROUND_FIRE_COUNT),
            variant,
            clock: 0.0,
        }
    }

    /// Its ramp: from nothing over 10 entries to a grey of 200/256, held over 200 and to nothing
    /// over 46, at an alpha of 0 (it adds whole).
    pub fn ramp() -> Ramp {
        let grey = [200.0 / 256.0, 200.0 / 256.0, 200.0 / 256.0, 0.0];
        Ramp::new([0.0; 4], &[(grey, 10), (grey, 200), ([0.0; 4], 46)])
    }

    /// Its layer: the life −100 a second, the size −17.
    fn layer() -> Layer {
        Layer {
            life: -100.0,
            size: -17.0,
            ..Layer::default()
        }
    }

    /// Its block at the detail 2.
    fn block() -> Block {
        Block {
            size: spread(40.0, 10.0),
            offset: spread([0.0; 3], [50.0, 50.0, 0.0]),
            interval: 0.04,
            ..Block::default()
        }
    }

    /// A run of `dt` seconds (`0x7AB070`): its flames age, and before 2 s new ones rise.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        let layers = [Self::layer()];
        self.system.update(dt, &layers);
        if self.clock < GROUND_FIRE_BURNS {
            self.system.clock = self.clock;
            self.system
                .emit(&[Self::block()], &layers, GROUND_FIRE_COUNT, dice);
        }
        self.clock += dt;
    }

    /// Whether it ended: past its 2 s and no flame alive.
    pub fn done(&self) -> bool {
        self.clock >= GROUND_FIRE_BURNS && self.system.particles.is_empty()
    }
}

/// The lava bursts' sound (`LAVABURST`, `0x79F2E5`), the chance in per cent that a cell of deep
/// lava drawn makes one (`0x41AF60`), and the seconds after one before the next may come.
pub const LAVA_BURST_SOUND: u32 = 206;
/// The fire skin's thrown arrow ([`LavaBurst::thrown`]): its model's scale (`0x79F160`'s
/// variant 1), and the height in the models' frame it is thrown from at its bearer's place, above
/// the frame's zero rather than the bearer's ground (`0x56169F`–`0x5616C2`).
pub const THROWN_ARROW_SCALE: f32 = 0.6;
pub const THROWN_FROM: f32 = 50.0;
const LAVA_BURST_CHANCE: f32 = 0.3;
pub const LAVA_BURST_COOLDOWN: f32 = 1.0;
/// A burst's glow at its rock (`0x79F12A`, the style 5): its half side and its colour, in
/// [`METEOR_GLOW_TEXTURE`], its trail's texture too.
pub const LAVA_GLOW_HALF: f32 = 30.0;
pub const LAVA_GLOW_COLOUR: [f32; 4] = [128.0 / 255.0, 53.0 / 255.0, 10.0 / 255.0, 1.0];
/// Its particles at most (`0x5A0C50`).
const LAVA_BURST_COUNT: usize = 100;

/// Whether a liquid cell of the material `material` and the corner heights `heights` is deep
/// lava (`0x62B680`): of the materials 4 to 6 (`a_lava`, `b_lava`, `c_lava`) and every corner's
/// bed 2 or more below the surface; the cells about it must be liquid too.
pub fn deep_lava(material: u8, heights: [i8; 4]) -> bool {
    (4..=6).contains(&material) && heights.iter().all(|&height| height <= -2)
}

/// Whether a cell of deep lava drawn makes a burst, by a roll of `rand()` on `dice`
/// (`0x41AF60`): its share of 100 below 0.3.
pub fn lava_bursts(dice: &mut impl Dice) -> bool {
    let roll = dice.unit();
    roll * 100.0 < LAVA_BURST_CHANCE
}

/// A lava burst, `cParticleSystem_lavaburst` (`FX_LAVABURST`, 877, its start `0x79F160`, its run
/// `0x79EEE0` and its draw `0x79EFB0`; docs/re/effects.md, "The lava bursts"), of the variant 0:
/// a rock of lava ([`METEOR_MODEL`] in [`METEOR_TEXTURE`], [`METEOR_SCALE`] times its size,
/// turned about two axes at 2 to 4 radians a second each) thrown from the lava in an arc (the
/// object's flag 8): toward a heading at random, 150 to 250 away, as high as 80 to 180 at its
/// middle, in 1.7 to 2.5 s (its share of the way rising by 0.4 to 0.6 a second); a glow at it and
/// a trail of glows every 0.02 s within 1 of it, of a size of 5 ± 2 shrinking by 10 a second,
/// living 1.275 s, added by their alpha in a dim orange fading to black. Landed, it lays a small
/// fire there ([`LavaFlames`]) and ends with its trail.
#[derive(Clone, Debug, PartialEq)]
pub struct LavaBurst {
    pub system: System,
    /// Its rock's two angles and their speeds (`+0x252C` to `+0x2538`).
    pub turns: [f32; 2],
    spins: [f32; 2],
    /// Its share of the way (`+0xA8`), its rate, the arc's height and the way's end in its frame.
    share: f32,
    rate: f32,
    height: f32,
    end: [f32; 3],
    /// Its place in its frame, set at each run for the next one's emission.
    place: [f32; 3],
    landing: bool,
    landed: bool,
}

impl LavaBurst {
    /// A burst from its frame's origin, its arc and its rock's spins rolled on `dice` (`0x5A3C88`,
    /// `0x79F1E7`).
    pub fn new(dice: &mut impl Dice) -> Self {
        let mut unit = || dice.unit();
        let height = unit() * 100.0 + 80.0;
        let rate = unit() * 0.2 + 0.4;
        let heading = unit() * std::f32::consts::TAU;
        let distance = unit() * 100.0 + 150.0;
        let spins = [unit() * 2.0 + 2.0, unit() * 2.0 + 2.0];
        let (sin, cos) = heading.sin_cos();
        Self {
            system: System::new(LAVA_BURST_COUNT),
            turns: [0.0; 2],
            spins,
            share: 0.0,
            rate,
            height,
            end: [cos * distance, sin * distance, 0.0],
            place: [0.0; 3],
            landing: false,
            landed: false,
        }
    }

    /// The fire skin's arrow thrown off (the variant 1, `0x5A3DD7`–`0x5A3E4B`, `0x79F160`;
    /// docs/re/effects.md, "The fire skin's arrow"): a burst whose way ends at `end` in its frame,
    /// as high as 50 to 60 at its middle, in 1.4 to 2 s (its share of the way rising by 0.5 to 0.7
    /// a second), its arrow turned by two angles at random and not turning.
    pub fn thrown(end: [f32; 3], dice: &mut impl Dice) -> Self {
        let mut unit = || dice.unit();
        let height = unit() * 10.0 + 50.0;
        let rate = unit() * 0.2 + 0.5;
        let turns = [
            unit() * std::f32::consts::TAU,
            unit() * std::f32::consts::TAU,
        ];
        Self {
            system: System::new(LAVA_BURST_COUNT),
            turns,
            spins: [0.0; 2],
            share: 0.0,
            rate,
            height,
            end,
            place: [0.0; 3],
            landing: false,
            landed: false,
        }
    }

    /// Its trail's ramp (`0x79F180`): at the entry `k` the colour `⌊128·k/256⌋`, `⌊50·k/256⌋`,
    /// `⌊10·k/256⌋` of 255, opaque.
    pub fn ramp() -> Ramp {
        Ramp(std::array::from_fn(|k| {
            let share = f32::from(u16::try_from(k).unwrap_or(0)) / 256.0;
            let [red, green, blue] =
                [128.0_f32, 50.0, 10.0].map(|top| (share * top).floor() / 255.0);
            [red, green, blue, 1.0]
        }))
    }

    fn layer() -> Layer {
        Layer {
            life: -200.0,
            size: -10.0,
            ..Layer::default()
        }
    }

    fn block() -> Block {
        Block {
            size: spread(5.0, 2.0),
            offset: spread([0.0; 3], [1.0; 3]),
            interval: 0.02,
            ..Block::default()
        }
    }

    /// Its rock's place in its frame: along the way by its share, raised by the arc
    /// `(1 − 4(s − ½)²)` of its height (`0x5A7108`).
    pub fn place(&self) -> [f32; 3] {
        let s = self.share;
        let lift = (1.0 - (s - 0.5) * (s - 0.5) * 4.0) * self.height;
        [self.end[0] * s, self.end[1] * s, self.end[2] * s + lift]
    }

    /// A run of `dt` seconds (`0x79EEE0`, then the object's flag 8 of `0x5A6680`): its trail ages
    /// and, while it flies, leaves new glows from where its rock was; its rock turns; then its rock
    /// goes on along the arc, and once its share reaches 1 it lands. Whether it landed this run,
    /// where a small fire is to be laid at its place ([`Self::place`]).
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) -> bool {
        let layers = [Self::layer()];
        self.system.update(dt, &layers);
        let from = self.place;
        let mut lands = false;
        if !self.landed {
            if self.landing {
                self.landed = true;
                lands = true;
            } else {
                self.system
                    .emit_along(&[Self::block()], &layers, LAVA_BURST_COUNT, from, dice);
            }
        }
        for (turn, spin) in self.turns.iter_mut().zip(self.spins) {
            *turn += dt * spin;
        }
        if !self.landed {
            self.place = self.place();
            if self.share >= 1.0 {
                self.landing = true;
            }
            self.share += dt * self.rate;
        }
        lands
    }

    /// Whether its rock flies, drawn with its glow.
    pub fn flies(&self) -> bool {
        !self.landed
    }

    /// Whether it ended: landed and its trail gone.
    pub fn done(&self) -> bool {
        self.landed && self.system.particles.is_empty()
    }
}

/// The small fire that a lava burst lays where it comes from and where it lands, its texture, its
/// grid and its flames' colour (`0x79F9B5`, `0xFFFF701A`), and its light.
pub const LAVA_FLAMES_TEXTURE: &str = "PARTICLE_FIRE02";
pub const LAVA_FLAMES_GRID: u8 = 4;
pub const LAVA_FLAMES_COLOUR: [f32; 4] = [1.0, 112.0 / 255.0, 26.0 / 255.0, 1.0];
pub const LAVA_FLAMES_LIGHT: f32 = 100.0;
/// Its flames, made at once.
const LAVA_FLAMES: usize = 5;

/// The small fire of a lava burst, `cParticleSystem_smallfire` of the variant 0 (`FX_SMALLFIRE`,
/// 878, its start `0x79F970`, its run `0x79F6D0` and its draw `0x79F7D0`): five flames at once
/// within 5 of its place along the ground's axes, of a size of 20 ± 3 that shrinks by 12 a second,
/// living until they shrink away, standing on their feet, added by their alpha in their orange,
/// their 4 × 4 frames played once over their lives; it lights the night by 100 and strikes
/// nothing (its system's flags 0).
#[derive(Clone, Debug, PartialEq)]
pub struct LavaFlames {
    pub system: System,
}

impl LavaFlames {
    /// Its flames, rolled on `dice` (`0x764760` at its clock's 0, the block's burst of 5).
    pub fn new(dice: &mut impl Dice) -> Self {
        let block = Block {
            size: spread(20.0, 3.0),
            offset: spread([0.0; 3], [5.0, 5.0, 0.0]),
            ..Block::default()
        };
        let mut system = System::new(LAVA_FLAMES);
        system
            .particles
            .extend((0..LAVA_FLAMES).map(|_| born(&block, 0, dice)));
        Self { system }
    }

    /// A run of `dt` seconds: its flames age.
    pub fn update(&mut self, dt: f32) {
        let layer = Layer {
            life: -100.0,
            size: -12.0,
            ..Layer::default()
        };
        self.system.update(dt, &[layer]);
    }

    /// Whether its flames are gone.
    pub fn done(&self) -> bool {
        self.system.particles.is_empty()
    }
}
