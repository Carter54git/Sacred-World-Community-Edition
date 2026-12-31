//! The Dwarf's mines: a mine on the ground ([`DwarfMine`]), his mines' sign ([`MineSign`]) and the
//! blast ([`Explosion`]) (docs/re/effects.md, "The Dwarf's mines").

use super::*;

/// The blast's flames' textures, the mine's and the bomb trap's, of a grid of 4; its scorch's two,
/// one by a coin; the trap's ring's; the scorch's half side; the ring's width and segments; the
/// quake of a mine's blast (`0x779960`, `0x779B60`, `0x7BAD70`).
pub const EXPLOSION_FLAMES: [&str; 2] = ["PARTICLE_FIRE01", "PARTICLE_FIRE04"];
pub const EXPLOSION_GRID: u8 = 4;
pub const EXPLOSION_SCORCHES: [&str; 2] = ["FX_STREAKS02", "FX_STREAKS01"];
pub const EXPLOSION_RING: &str = "Fx_ExplosionCircle01";
pub const EXPLOSION_SCORCH_HALF: f32 = 50.0;
pub const EXPLOSION_RING_WIDTH: f32 = 20.0;
pub const EXPLOSION_RING_SEGMENTS: u16 = 15;
pub const MINE_QUAKE: u32 = 21;
const EXPLOSION_COUNT: usize = 100;
/// How long it makes flames and strikes, how long its scorch lies whole, and how fast it fades
/// and its ring grows (`0x779A50`, the floats at `0x890820`, `0x89076C` and `0x8907D8`).
pub const EXPLOSION_BURNS: f32 = 0.8;
const EXPLOSION_SCORCHED: f32 = 10.0;
const EXPLOSION_FADES: f32 = 0.2;
const EXPLOSION_RING_GROWS: f32 = 50.0;
const EXPLOSION_RING_FROM: f32 = 10.0;
const EXPLOSION_RING_TO: f32 = 50.0;

/// A blast, `cParticleSystem_explosion` (794, `FX_EXPLOSION`, its constructor `0x779960`, its
/// start `0x779F60`, its run `0x779A50` and its draw `0x779B60`), of the scale 1 that both its
/// makers give it (the variant 100): a Dwarf's mine's (`+0x3C` 0) and the Dark Elf's bomb trap's
/// (1). For 0.8 s a flame every 0.02 s at the detail 2 within 20 of a point 10 over its place, of
/// a size of 10 ± 5 growing by 20 a second, living 0.85 s (−300), turned at random, its 4 × 4
/// frames played once over its life, white at the alpha of its life, added (the flags 7): of
/// `PARTICLE_FIRE01` the mine's, of `FIRE04` the trap's; a scorch of `FX_STREAKS02` or `01` under
/// it on the ground, of a half side of 50 at a turn at random, whole for 10 s and fading over 5,
/// laid over by its alpha; and the trap's alone, a ring of `Fx_ExplosionCircle01` from 10 out to
/// 50 at 50 a second, 20 wide, added whole. It strikes once while it burns (its flags `0x400`)
/// and it ends with its scorch.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Explosion {
    pub system: System,
    trap: bool,
    clock: f32,
    /// Its scorch's texture of [`EXPLOSION_SCORCHES`], its turn, and its alpha.
    #[serde(with = "crate::fixed::index")]
    pub scorch: usize,
    pub scorch_turn: f32,
    pub fade: f32,
    ring: f32,
}

impl Explosion {
    /// Whether it is a trap's, the explosive charge's (#3775).
    pub fn trap(&self) -> bool {
        self.trap
    }

    /// A mine's blast, or the bomb trap's where `trap`: its scorch's coin rolled as it is made,
    /// then its turn as it starts.
    pub fn new(trap: bool, dice: &mut impl Dice) -> Self {
        let scorch = usize::try_from(dice.below(2)).unwrap_or(0);
        let scorch_turn = dice.unit() * std::f32::consts::TAU;
        Self {
            system: System::new(EXPLOSION_COUNT),
            trap,
            clock: 0.0,
            scorch,
            scorch_turn,
            fade: 1.0,
            ring: EXPLOSION_RING_FROM,
        }
    }

    fn layer() -> Layer {
        Layer {
            life: -300.0,
            size: 20.0,
            ..Layer::default()
        }
    }

    fn block() -> Block {
        Block {
            size: spread(10.0, 5.0),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            offset: spread([0.0, 0.0, 10.0], [20.0; 3]),
            interval: 0.02,
            ..Block::default()
        }
    }

    /// Its flames' texture of [`EXPLOSION_FLAMES`].
    pub fn flames(&self) -> usize {
        usize::from(self.trap)
    }

    /// Whether it strikes still: while it burns.
    pub fn strikes(&self) -> bool {
        self.clock <= EXPLOSION_BURNS
    }

    /// Its ring's inner radius while it shows, the trap's alone.
    pub fn ring(&self) -> Option<f32> {
        (self.trap && self.ring < EXPLOSION_RING_TO).then_some(self.ring)
    }

    /// A run of `dt` seconds (`0x779A50`): its flames age, and while it burns new ones rise; past
    /// 10 s its scorch fades; its ring grows.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        let layers = [Self::layer()];
        self.system.update(dt, &layers);
        if self.strikes() {
            self.system
                .emit(&[Self::block()], &layers, EXPLOSION_COUNT, dice);
        } else if self.clock > EXPLOSION_SCORCHED {
            self.fade = (self.fade - EXPLOSION_FADES * dt).max(0.0);
        }
        self.clock += dt;
        self.ring += EXPLOSION_RING_GROWS * dt;
    }

    /// Whether it ended: its scorch gone.
    pub fn done(&self) -> bool {
        self.fade <= 0.0
    }
}

/// A Dwarf's mine's model and its textures, its own and its flash's, its smoke's, its model's
/// scale, and its particles at most (`0x7BAC30`, `0x7BAF30`).
pub const MINE_MODEL: &str = "DWARF_MINE.GRN";
pub const MINE_TEXTURE: &str = "DWARF_MINE";
pub const MINE_FLASH_TEXTURE: &str = "DWARF_MINE2";
pub const MINE_SMOKE_TEXTURE: &str = "PARTICLE_SMOKE04";
pub const MINE_SCALE: f32 = 0.4;
const MINE_COUNT: usize = 100;
const MINE_PUFFS: usize = 20;
/// Its flash's clock's turn (`0x7BAD70`, the float at `0x8909A8`): from 1.5 it goes back to −0.2,
/// and below 0 the flash shows.
const MINE_BLINK_TOP: f32 = 1.5;
const MINE_BLINK_FROM: f32 = -0.2;

/// A Dwarf's mine lying on the ground (1153, `FX_DWARF_MINE`, `cParticleSystem_dwarf_mine`, its
/// constructor `0x7BAC30`, its start `0x7BB0B0`, its run `0x7BAD70` and its draw `0x7BAF30`): its
/// model [`MINE_MODEL`] at 0.4 of its size, turned about the vertical at random, in its own
/// texture, lit as the world's models are; its button's flash, the model again in
/// [`MINE_FLASH_TEXTURE`] added whole, for 0.2 s in every 1.7 s from 1.5 s after it is laid;
/// and as it is laid a burst of 20 dark puffs of [`MINE_SMOKE_TEXTURE`] rising ever faster,
/// growing by 8 a second, living 1.275 s (−200), of the ramp [`DwarfMine::ramp`], laid over by
/// their alpha, turned, darkened by the night (the flags `0x4C`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DwarfMine {
    pub system: System,
    /// Its turn about the vertical.
    pub turn: f32,
    blink: f32,
    smoked: bool,
}

impl DwarfMine {
    /// A mine as it is laid, its turn rolled.
    pub fn new(dice: &mut impl Dice) -> Self {
        Self {
            system: System::new(MINE_COUNT),
            turn: dice.unit() * std::f32::consts::TAU,
            blink: 0.0,
            smoked: false,
        }
    }

    fn layer() -> Layer {
        Layer {
            life: -200.0,
            size: 8.0,
            ..Layer::default()
        }
    }

    fn block() -> Block {
        Block {
            buoyancy: spread(-35.0, 5.0),
            size: spread(6.0, 2.0),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            velocity: spread([0.0, 0.0, 15.0], [20.0, 20.0, 0.0]),
            offset: spread([0.0; 3], [5.0; 3]),
            frames: FRAME_OF_LAYER,
            ..Block::default()
        }
    }

    /// Its puffs' ramp (`+0x20B8`): a grey (50, 50, 50) of 256 at the alpha 0.996, to the alpha
    /// 0.39 over 60 entries, then to (74, 56, 71) at the alpha 0 over 196.
    pub fn ramp() -> Ramp {
        let grey = |alpha: f32| [50.0 / 256.0, 50.0 / 256.0, 50.0 / 256.0, alpha];
        Ramp::new(
            grey(255.0 / 256.0),
            &[
                (grey(100.0 / 256.0), 60),
                ([74.0 / 256.0, 56.0 / 256.0, 71.0 / 256.0, 0.0], 196),
            ],
        )
    }

    /// A run of `dt` seconds (`0x7BAD70`): its flash's clock turns, its puffs age, and at its
    /// first run they burst.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        self.blink += dt;
        if self.blink > MINE_BLINK_TOP {
            self.blink = MINE_BLINK_FROM;
        }
        self.system.update(dt, &[Self::layer()]);
        if !self.smoked {
            self.smoked = true;
            self.system
                .burst(&Self::block(), MINE_PUFFS, MINE_COUNT, dice);
        }
    }

    /// Whether its button flashes.
    pub fn flashes(&self) -> bool {
        self.blink < 0.0
    }
}

/// The mines' sign's texture, its particles at most, the circle its tongues stand on, and how
/// many it makes a second while every mine is left (`0x7BA580`, `0x7BA610`, the float at
/// `0x890D48`).
pub const MINE_SIGN_TEXTURE: &str = "PARTICLE_FLOOP01";
const MINE_SIGN_COUNT: usize = 500;
pub const MINE_SIGN_RADIUS: f32 = 25.0;
const MINE_SIGN_RATE: f32 = 200.0;
/// Its accumulator's top, at which it starts again (the float at `0x890998`).
pub(super) const MINE_SIGN_TOP: f32 = 100.0;

/// The Dwarf's sign of his mines (1154, `FX_DWARF_MINE_SIGN`, `cParticleSystem_dwarf_mine_sign`,
/// its constructor `0x7BA580`, its start `0x7BA8D0`, its run `0x7BA610` and its draw `0x7BA830`),
/// riding with him (its flags `0x2202`): tongues of [`MINE_SIGN_TEXTURE`] lying flat on the ground
/// about his feet, each standing on the circle of 25 and pointing out from it at a turn of ±0.1,
/// along an arc from his right that is the share of his mines left, as many a second as 200
/// times that share; of a size of 4 ± 2 growing by 8 a second, living 1.275 s (−200), of the ramp
/// [`MineSign::ramp`], added by their alpha (the flags `0x8D`). It goes with his last mine.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MineSign {
    pub system: System,
    due: f32,
}

impl Default for MineSign {
    fn default() -> Self {
        Self::new()
    }
}

impl MineSign {
    /// A sign as it starts.
    pub fn new() -> Self {
        Self {
            system: System::new(MINE_SIGN_COUNT),
            due: 0.0,
        }
    }

    fn layer() -> Layer {
        Layer {
            life: -200.0,
            size: 8.0,
            ..Layer::default()
        }
    }

    /// Its ramp (`+0x20B4`): from (17, 7, 228) of 256 at the alpha 1, to (51, 126, 203) at 0.79
    /// over 96 entries, to (60, 141, 141) at 0.55 over 49, to (64, 64, 64) at 0.25 over 111.
    pub fn ramp() -> Ramp {
        let c = |r: f32, g: f32, b: f32, a: f32| [r / 256.0, g / 256.0, b / 256.0, a];
        Ramp::new(
            c(17.0, 7.0, 228.0, 1.0),
            &[
                (c(51.0, 126.0, 203.0, 0.79), 96),
                (c(60.0, 141.0, 141.0, 0.55), 49),
                (c(64.0, 64.0, 64.0, 0.25), 111),
            ],
        )
    }

    /// A run of `dt` seconds (`0x7BA610`) with the share `share_left` of the mines left: its
    /// tongues age, and new ones stand along its arc, each at a point at random on it, its turn
    /// pointing out.
    pub fn update(&mut self, dt: f32, share_left: f32, dice: &mut impl Dice) {
        let layers = [Self::layer()];
        self.system.update(dt, &layers);
        self.due += share_left * dt * MINE_SIGN_RATE;
        if self.due > MINE_SIGN_TOP {
            self.due = 0.0;
        }
        while self.due >= 1.0 {
            let a = std::f32::consts::TAU * share_left * dice.unit();
            let (sin, cos) = a.sin_cos();
            let block = Block {
                size: spread(4.0, 2.0),
                angle: spread(std::f32::consts::FRAC_PI_2 - a, 0.1),
                offset: spread(
                    [MINE_SIGN_RADIUS * cos, MINE_SIGN_RADIUS * sin, 0.0],
                    [0.0; 3],
                ),
                ..Block::default()
            };
            self.system.burst(&block, 1, MINE_SIGN_COUNT, dice);
            self.due -= 1.0;
        }
    }
}
