//! The bolts: the railgun's and the BFG's glows ([`bfg_greys`]), the fireball ([`Firestrike`]), the
//! emperor ([`Emperor`]), the goblin mages' ball's impact ([`GoblinImpact`], [`GoblinLanding`]) and
//! the whirlwind's and the fire bolt's trails ([`BoltTrail`]) (docs/re/effects.md, "The bolts",
//! "The goblin mages' ball", "The whirlwind and the fire bolt").

use super::*;

/// The railgun's bolt (801, `cParticleSystem_railgun`, docs/re/effects.md, "The bolts"): no
/// particles but two crossed quads of `FX_PLASMA_CENTER`, one flat and one upright, of these half
/// sides along the flight and across it (`0x77E7A0`), laid over by their alpha; and, for a hero's
/// bolt, a line of [`RAILGUN_GLOWS`] glows of `PARTICLE_GLOW01` facing the camera, of the half side
/// [`RAILGUN_GLOW_HALF`] and the colour [`RAILGUN_GLOW_COLOUR`], added, the first
/// [`RAILGUN_GLOW_BEHIND`] behind the bolt's centre and each [`RAILGUN_GLOW_STEP`] on (`0x40DA80`
/// from `0x77EBC0`); its light [`RAILGUN_LIGHT`].
pub const RAILGUN_HALF: (f32, f32) = (20.0, 15.0);
pub const RAILGUN_GLOWS: usize = 8;
pub const RAILGUN_GLOW_HALF: f32 = 15.0;
pub const RAILGUN_GLOW_BEHIND: f32 = 20.0;
pub const RAILGUN_GLOW_STEP: f32 = 5.0;
pub const RAILGUN_GLOW_COLOUR: [f32; 4] = [32.0 / 255.0, 32.0 / 255.0, 64.0 / 255.0, 1.0];

/// The bolts' lights, their systems' radii (`+0x9C`) in the pixels of the original's screen, which
/// their objects' draw adds at their places on the ground (`0x5AA26E`, docs/re/effects.md,
/// "Lights"): the railgun's, the BFG's and the fireball's; the Daemon's bolt has none.
pub const RAILGUN_LIGHT: f32 = 100.0;
pub const BFG_LIGHT: f32 = 120.0;
pub const FIRESTRIKE_LIGHT: f32 = 200.0;

/// The BFG's bolt (875, `cParticleSystem_bfg`): three glows of `FX_BFG_1` to `3` of this half
/// side, added, in greys that pulse ([`bfg_greys`]); and a flat quad of `PARTICLE_GLOW03` on the
/// ground under it, of this half side and colour, added (`0x77F290`); its light [`BFG_LIGHT`].
pub const BFG_GLOW_HALF: f32 = 35.0;
pub const BFG_GROUND_HALF: f32 = 60.0;
pub const BFG_GROUND_COLOUR: [f32; 4] = [72.0 / 255.0, 185.0 / 255.0, 1.0, 1.0];
/// The BFG's pulse, in radians a second of its clock (`0x897E5C`).
const BFG_PULSE: f32 = 4.21;

/// The greys of the BFG's three glows at its clock `t` (`0x77F1C0`): with `a = 4.21 t`, the first
/// `⌊127 (sin a + 1)⌋`, the second 255 less that, the third `⌊127 (cos a + 1)⌋`, as shares of 255.
pub fn bfg_greys(t: f32) -> [f32; 3] {
    let a = BFG_PULSE * t;
    let first = (127.0 * (a.sin() + 1.0)).floor();
    let third = (127.0 * (a.cos() + 1.0)).floor();
    [first, 255.0 - first, third].map(|grey| grey / 255.0)
}

/// What a fireball's system does (`cParticleSystem_firestrike`'s state, `+0x20A8`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flames {
    /// It flies, leaving its trail of flames.
    Flying,
    /// It hit or stopped: one flame more at its place, at its next run.
    Burst,
    /// It makes no more; it ends as its last flame dies.
    Out,
}

/// The Mage's fireball (778, `cParticleSystem_firestrike`, `0x76BAE0`; docs/re/effects.md, "The
/// bolts"): a trail of `FIRE01` flames left along its way in the world, one every 0.07 s, each of a
/// half side of 15 growing by 16 a second, turned at random, drifting by up to 4 a second along
/// each axis and living 0.73 s, added and turned, its 4 × 4 frames played once over its life
/// ([`age_frame`]); at a hit or a stop one flame more of the burst's block, then none, the system
/// ending with its last flame; at its time's end none more and no burst. Its light
/// [`FIRESTRIKE_LIGHT`] lasts as long as it does.
#[derive(Clone, Debug, PartialEq)]
pub struct Firestrike {
    pub system: System,
    pub state: Flames,
}

/// The fireball's texture and its grid.
pub const FIRESTRIKE_TEXTURE: &str = "PARTICLE_FIRE01";
pub const FIRESTRIKE_GRID: u8 = 4;
/// Its particles at most (`0x76BAE0`).
const FIRESTRIKE_COUNT: usize = 50;

impl Firestrike {
    pub fn new() -> Self {
        Self {
            system: System::new(FIRESTRIKE_COUNT),
            state: Flames::Flying,
        }
    }

    /// Its one layer (`+0x20C0`, written anew at each run).
    fn layer() -> Layer {
        Layer {
            life: -350.0,
            size: 16.0,
            ..Layer::default()
        }
    }

    /// The flying block (`+0x20E0`) at the detail 2.
    fn flying() -> Block {
        Block {
            size: spread(15.0, 0.0),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            velocity: spread([0.0; 3], [4.0; 3]),
            interval: 0.07,
            ..Block::default()
        }
    }

    /// The burst's block (`+0x2144`).
    fn burst() -> Block {
        Block {
            size: spread(10.0, 0.0),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            velocity: spread([0.0; 3], [20.0; 3]),
            offset: spread([0.0; 3], [15.0; 3]),
            ..Block::default()
        }
    }

    /// A run of `dt` seconds, its place now at `to` in the models' frame
    /// (`0x76BBD0`): its flames age; flying, it leaves them along the way at their interval;
    /// burst, one at `to`.
    pub fn update(&mut self, dt: f32, to: [f32; 3], dice: &mut impl Dice) {
        let layers = [Self::layer()];
        self.system.update(dt, &layers);
        match self.state {
            Flames::Flying => {
                self.system
                    .emit_along(&[Self::flying()], &layers, FIRESTRIKE_COUNT, to, dice);
            }
            Flames::Burst => {
                let mut flame = born(&Self::burst(), 0, dice);
                for (axis, at) in flame.place.iter_mut().zip(to) {
                    *axis += at;
                }
                self.system.particles.push(flame);
                self.state = Flames::Out;
            }
            Flames::Out => {}
        }
    }

    /// Its hit or its stop at a cell: one flame more at its next run, then none.
    pub fn hit(&mut self) {
        if self.state == Flames::Flying {
            self.state = Flames::Burst;
        }
    }

    /// Its time's end: no flame more.
    pub fn out(&mut self) {
        if self.state == Flames::Flying {
            self.state = Flames::Out;
        }
    }

    /// Whether it ended: no flame more to make and none alive.
    pub fn done(&self) -> bool {
        self.state == Flames::Out && self.system.particles.is_empty()
    }
}

impl Default for Firestrike {
    fn default() -> Self {
        Self::new()
    }
}

/// The Daemon's bolt of her 1103 (1159, `cParticleSystem_emperor`, `0x7BD9B0`; docs/re/effects.md,
/// "The bolts"): rays of `LIGHTNING01`'s 2 × 2 frames riding with it, one every 0.005 s for its
/// first 1.14 s, each of a half side of 10 ± 7, turned at random about its foot at the bolt's
/// centre and living 0.21 s, added in a ramp from (219, 219, 254) to black; and while it makes
/// them a glow of `PARTICLE_GLOW03` of (224, 224, 255) flickering at its centre. At a hit (on its
/// target's neck) or a stop it flares 2 s more, its rays and its glow 1.75 times as large.
#[derive(Clone, Debug, PartialEq)]
pub struct Emperor {
    pub system: System,
    /// Until when of its clock it makes rays, and its flare's scale.
    until: f32,
    pub scale: f32,
}

/// The emperor's rays' texture and grid, its glow's texture and colour (its half side is
/// [`Emperor::glow_half`]).
pub const EMPEROR_TEXTURE: &str = "PARTICLE_LIGHTNING01";
pub const EMPEROR_GRID: u8 = 2;
pub const EMPEROR_GLOW_TEXTURE: &str = "PARTICLE_GLOW03";
pub const EMPEROR_GLOW_COLOUR: [f32; 4] = [224.0 / 255.0, 224.0 / 255.0, 1.0, 1.0];
/// Its particles at most, how long it makes rays, its flare's time and scale.
const EMPEROR_COUNT: usize = 400;
const EMPEROR_EMITS: f32 = 1.14;
const EMPEROR_FLARE: f32 = 2.0;
const EMPEROR_FLARE_SCALE: f32 = 1.75;
/// How fast an emperor's ray loses its life, a second (`+0x20B0`).
const EMPEROR_FADES: f32 = 1200.0;
/// The seconds an emperor's ray lives, its life of 255 lost at [`EMPEROR_FADES`]: what its bolt
/// flies and strikes on past its rays' time, until its last dies (`0x7BDA50`).
pub const EMPEROR_RAYS_LIVE: f32 = 255.0 / EMPEROR_FADES;

impl Emperor {
    pub fn new() -> Self {
        Self {
            system: System::new(EMPEROR_COUNT),
            until: EMPEROR_EMITS,
            scale: 1.0,
        }
    }

    /// Its layer (`+0x20B0`) and its block (`+0x20D0`) at the detail 2, the block's size and its
    /// spread by its scale.
    fn layer() -> Layer {
        Layer {
            life: -EMPEROR_FADES,
            ..Layer::default()
        }
    }

    fn block(&self) -> Block {
        Block {
            size: spread(10.0 * self.scale, 7.0 * self.scale),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            interval: 0.005,
            frames: 4,
            ..Block::default()
        }
    }

    /// Its ramp (`+0x2134`, computed): the entry `i` of `(⌊220 i / 256⌋, ⌊220 i / 256⌋,
    /// ⌊255 i / 256⌋)`, opaque.
    pub fn ramp() -> Ramp {
        Ramp(std::array::from_fn(|i| {
            #[expect(clippy::cast_precision_loss, reason = "an entry below 256")]
            let i = i as f32;
            [
                (220.0 * i / 256.0).floor() / 255.0,
                (220.0 * i / 256.0).floor() / 255.0,
                (255.0 * i / 256.0).floor() / 255.0,
                1.0,
            ]
        }))
    }

    /// A run of `dt` seconds (`0x7BDA50`): its rays age, and it makes them about its centre while
    /// its clock is below their end.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        let layers = [Self::layer()];
        self.system.update(dt, &layers);
        if self.emits() {
            self.system
                .emit(&[self.block()], &layers, EMPEROR_COUNT, dice);
        }
    }

    /// Whether it makes rays still, and draws its glow.
    pub fn emits(&self) -> bool {
        self.system.clock < self.until
    }

    /// Its flare at a hit or a stop: 2 s more of rays, 1.75 times as large (`+0x74`'s bit `0x2`).
    pub fn flare(&mut self) {
        self.until = self.system.clock + EMPEROR_FLARE;
        self.scale = EMPEROR_FLARE_SCALE;
    }

    /// The half side of its glow at a roll `roll` of `[0, 1)`: `(10 + 4 roll)` times its scale.
    pub fn glow_half(&self, roll: f32) -> f32 {
        (10.0 + 4.0 * roll) * self.scale
    }

    /// Whether it ended: no ray more to make and none alive.
    pub fn done(&self) -> bool {
        !self.emits() && self.system.particles.is_empty()
    }
}

impl Default for Emperor {
    fn default() -> Self {
        Self::new()
    }
}

/// The goblin mages' ball's impact's textures (786, `cParticleSystem_goblinimpact`, its
/// constructor `0x774670`): the cracks' lightning, a 2 × 2 grid of bolts, the glow and the
/// streaks.
pub const GOBLIN_IMPACT_CRACKS: &str = "PARTICLE_LIGHTNING01";
pub const GOBLIN_IMPACT_GLOW: &str = "PARTICLE_GLOW03";
pub const GOBLIN_IMPACT_STREAKS: &str = "PARTICLE_LINE01";
/// Its particles at most, and the radius of its world light, every variant's (`+0x9C`).
const GOBLIN_IMPACT_COUNT: usize = 200;
pub const GOBLIN_IMPACT_LIGHT: f32 = 200.0;
/// Its glow's colour (160, 176, 255), added whole.
pub const GOBLIN_IMPACT_GLOW_COLOUR: [f32; 4] = [160.0 / 255.0, 176.0 / 255.0, 1.0, 1.0];
/// The streaks' half width by their size (the draw's factor 0.125).
pub const GOBLIN_STREAK_WIDTH: f32 = 0.125;

/// What a goblin mages' ball's landing makes (the event's `+0x38`): its impact at each hostile it
/// strikes (the variant 0, `0x5AED3E`), or, landing on no creature, a summoning at its own place
/// (`0x5A7531`): the variant 2 for a caster of the type 144, 3 for 143, else 1, of which the
/// variant 1 alone draws its streaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum GoblinLanding {
    Hit,
    Summons(u8),
}

impl GoblinLanding {
    /// A miss's variant by its caster's type.
    pub fn missed_by(caster: u32) -> Self {
        match caster {
            144 => Self::Summons(2),
            143 => Self::Summons(3),
            _ => Self::Summons(1),
        }
    }

    /// The creature a miss summons, by its variant (`0x5B2600`'s action 1): the god's child 145,
    /// the undead goblin 142, else the goblin warrior 76.
    pub fn summoned(self) -> Option<u32> {
        match self {
            Self::Hit => None,
            Self::Summons(2) => Some(145),
            Self::Summons(3) => Some(142),
            Self::Summons(_) => Some(76),
        }
    }

    /// The item that the summoned creature of the type `creature` takes into its right hand (the
    /// slot 13), made by the item maker at its level (`0x5B2600`'s action 1, `0x5B45CD` to
    /// `0x5B4670`): the god's child 145 the magic wand 1850; none for the others, made as their
    /// types make them. The boss's bit that the maker gives the child its caster's hire clears at
    /// once, so no summoned child is a boss (docs/re/fight.md, "Bosses and champions").
    pub fn summoned_wand(creature: u32) -> Option<u32> {
        (creature == 145).then_some(1850)
    }
}

/// The goblin mages' ball's impact (786, `cParticleSystem_goblinimpact`, its start `0x774C40`, run
/// `0x774730` and draw `0x774910`; docs/re/effects.md, "The goblin mages' ball"): its variant,
/// its particles, the glow's half side that falls from 20 by 5 a second (`+0x20AC`) and its turn
/// (`+0x20A4`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GoblinImpact {
    pub landing: GoblinLanding,
    pub system: System,
    pub glow: f32,
    turn: f32,
}

/// How much its glow's half side falls a second, and how fast its turn grows.
const GOBLIN_GLOW_FALLS: f32 = 5.0;
const GOBLIN_TURNS: f32 = 10.0;
/// How long after a miss its creature is made: once its turn passes π (`0x774730`'s action 1).
pub const GOBLIN_SUMMONS: f32 = std::f32::consts::PI / GOBLIN_TURNS;
/// The radius of the circle a miss's streaks are traced along.
const GOBLIN_RING: f32 = 15.0;

impl GoblinImpact {
    /// An impact of `landing` at its start: its glow's half side 20, its turn 0.
    pub fn new(landing: GoblinLanding) -> Self {
        Self {
            landing,
            system: System::new(GOBLIN_IMPACT_COUNT),
            glow: 20.0,
            turn: 0.0,
        }
    }

    /// Its layer: a hit's cracks live about 1 s (the life's rate −256), a miss's streaks 2.55 s
    /// (−100) shrinking by 10 a second.
    pub fn layer(&self) -> Layer {
        match self.landing {
            GoblinLanding::Hit => Layer {
                life: -256.0,
                ..Layer::default()
            },
            GoblinLanding::Summons(_) => Layer {
                life: -100.0,
                size: -10.0,
                ..Layer::default()
            },
        }
    }

    /// Its block: a hit's crack of a size 30 ± 8 turned by π ± π, one of the grid's four frames at
    /// random, every 0.01 s; a miss's streak of a size 40 ± 10 every 0.004 s, at its turn's point
    /// of the circle of 15 ([`Self::update`]); the variants 2 and 3 emit none.
    pub fn block(&self) -> Option<Block> {
        match self.landing {
            GoblinLanding::Hit => Some(Block {
                size: spread(30.0, 8.0),
                angle: spread(std::f32::consts::PI, std::f32::consts::PI),
                interval: 0.01,
                frames: 4,
                ..Block::default()
            }),
            GoblinLanding::Summons(1) => Some(Block {
                size: spread(40.0, 10.0),
                interval: 0.004,
                ..Block::default()
            }),
            GoblinLanding::Summons(_) => None,
        }
    }

    /// Its ramp: a hit's pale blue (0.6, 0.8, 1.0) showing over the first 25 entries of its
    /// life, its alpha rising from 0 over 10 and falling to 0 over 15; a miss's blue (0.39, 0.39,
    /// 1.0) rising over 10, held over 200 and fading over 46.
    pub fn ramp(&self) -> Ramp {
        match self.landing {
            GoblinLanding::Hit => {
                let blue = |a: f32| [0.6, 0.8, 1.0, a];
                Ramp::new(
                    blue(0.0),
                    &[(blue(1.0), 10), (blue(0.0), 15), (blue(0.0), 231)],
                )
            }
            GoblinLanding::Summons(_) => {
                let blue = |a: f32| [0.390_625, 0.390_625, 1.0, a];
                Ramp::new(
                    blue(0.0),
                    &[(blue(1.0), 10), (blue(1.0), 200), (blue(0.0), 46)],
                )
            }
        }
    }

    /// Runs it `dt` seconds on: a hit ages its cracks and makes them while its glow's half side
    /// stays above 10, which falls by 5 a second; a miss ages its streaks and makes them along
    /// its circle while its turn, growing by 10 a second, stays below 2π, born along the turn's
    /// way in the frame (docs/decisions/drawing.md, "Goblin ball's ring's streaks along its
    /// turn").
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        let layers = [self.layer()];
        self.system.update(dt, &layers);
        match self.landing {
            GoblinLanding::Hit => {
                if self.glow > 10.0
                    && let Some(block) = self.block()
                {
                    self.system
                        .emit(&[block], &layers, GOBLIN_IMPACT_COUNT, dice);
                }
                self.glow -= GOBLIN_GLOW_FALLS * dt;
            }
            GoblinLanding::Summons(_) => {
                if self.turn < std::f32::consts::TAU {
                    let ring =
                        |turn: f32| [GOBLIN_RING * turn.cos(), GOBLIN_RING * turn.sin(), 0.0];
                    if let Some(block) = self.block() {
                        let way = (
                            ring((self.turn - GOBLIN_TURNS * dt).max(0.0)),
                            ring(self.turn),
                        );
                        self.system
                            .emit_along(&[block], &layers, GOBLIN_IMPACT_COUNT, way.1, dice);
                    }
                    self.turn += GOBLIN_TURNS * dt;
                }
            }
        }
    }

    /// Whether it is over: a hit once its glow's half side reaches 10 (2 s), at once; a miss once
    /// its turn has passed 2π and its last streak is gone.
    pub fn done(&self) -> bool {
        match self.landing {
            GoblinLanding::Hit => self.glow <= 10.0,
            GoblinLanding::Summons(_) => {
                self.turn >= std::f32::consts::TAU && self.system.particles.is_empty()
            }
        }
    }
}

/// The whirlwind's texture and particles (831, `0x789E10`), and the fire bolt's (922,
/// `0x7AA980`).
pub const WINDSTRIKE_TEXTURE: &str = "PARTICLE_CLOUD01";
pub const SHADDAR_TEXTURE: &str = "PARTICLE_SMOKE03";
const WINDSTRIKE_COUNT: usize = 200;
/// How fast a whirlwind's puff loses its life, a second (`0x78A170`'s layer).
const WINDSTRIKE_FADES: f32 = 400.0;
/// The seconds a whirlwind's puff lives, its life of 255 lost at [`WINDSTRIKE_FADES`]: what its
/// bolt flies and strikes on past the time of its puffs, until its last dies (`0x789EA0`).
pub const WINDSTRIKE_LIVES: f32 = 255.0 / WINDSTRIKE_FADES;
const SHADDAR_COUNT: usize = 200;

/// Which of the two bolts' trails: the Mage's whirlwind's dust (831, `FX_WINDSTRIKE`, of the spell
/// 29) or the fire bolt's green smoke (922, `FX_SHADDAR_MAGIC`, of the creatures' spell 52).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TrailKind {
    Windstrike,
    Shaddar,
}

/// A bolt's trail of particles (#1092): the whirlwind's (831, `cParticleSystem_windstrike`, its
/// start `0x78A170`, run `0x789EA0` and draw `0x789F50`), puffs of [`WINDSTRIKE_TEXTURE`] in the
/// colour of the ground under its caster, one every 0.01 s at the detail 2, shot up at 350 ± 50
/// and falling back at the buoyancy 700, of the size 10 ± 5 growing by 30 a second, within 15 of
/// its way, living 0.64 s, laid over the scene by their life's alpha and untinted (the flags
/// `0x64`, whose tint reads no particle's own colour), left in the world along its way, a column
/// of dust about 90 high behind it, gone at once at a cell that stops it; or the fire bolt's (922, `cParticleSystem_shaddar_magic`, `0x7AAC20`,
/// `0x7AAA60`, `0x7AAB90`), puffs of [`SHADDAR_TEXTURE`]'s first frame riding with it, one every
/// 0.05 s, of the size 12 ± 6 growing by 13 a second, flying off at up to 18 along each axis and
/// turning, living 0.57 s, of the ramp [`BoltTrail::ramp`] added by their alpha, a cloud of green
/// smoke about it that fades where it stops.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BoltTrail {
    pub system: System,
    pub kind: TrailKind,
    out: bool,
    /// The colour of the ground where the whirlwind leaves, of 1, about which each puff's own is
    /// rolled ([`WINDSTRIKE_SPREAD`]); white for the fire bolt.
    ground: [f32; 3],
}

/// The spread of each whirlwind's puff's own colour about the ground's (`0x78A170`, 16 in each
/// byte; #3155).
pub const WINDSTRIKE_SPREAD: f32 = 16.0 / 255.0;

impl BoltTrail {
    /// A trail of `kind` as its bolt starts.
    pub fn new(kind: TrailKind) -> Self {
        let count = match kind {
            TrailKind::Windstrike => WINDSTRIKE_COUNT,
            TrailKind::Shaddar => SHADDAR_COUNT,
        };
        Self {
            system: System::new(count),
            kind,
            out: false,
            ground: [1.0; 3],
        }
    }

    /// The whirlwind's trail of the ground's colour `ground`, of 1, where it leaves.
    pub fn with_ground(self, ground: [f32; 3]) -> Self {
        Self { ground, ..self }
    }

    fn layer(&self) -> Layer {
        match self.kind {
            TrailKind::Windstrike => Layer {
                life: -WINDSTRIKE_FADES,
                size: 30.0,
                ..Layer::default()
            },
            TrailKind::Shaddar => Layer {
                life: -450.0,
                size: 13.0,
                ..Layer::default()
            },
        }
    }

    fn block(&self) -> Block {
        match self.kind {
            TrailKind::Windstrike => Block {
                buoyancy: spread(700.0, 0.0),
                size: spread(10.0, 5.0),
                angle: spread(std::f32::consts::PI, std::f32::consts::PI),
                velocity: spread([0.0, 0.0, 350.0], [0.0, 0.0, 50.0]),
                offset: spread([0.0; 3], [15.0, 15.0, 0.0]),
                interval: 0.01,
                colour: spread(self.ground, [WINDSTRIKE_SPREAD; 3]),
                ..Block::default()
            },
            TrailKind::Shaddar => Block {
                size: spread(12.0, 6.0),
                angle: spread(std::f32::consts::PI, std::f32::consts::PI),
                spin: spread(0.0, 10.0),
                velocity: spread([0.0; 3], [18.0; 3]),
                interval: 0.05,
                ..Block::default()
            },
        }
    }

    /// The fire bolt's puffs' ramp (`+0x20B0`), at the alpha 0.781: from (0.332, 0.980, 0.758) to
    /// (0.555, 0.984, 0.645) over 76 entries, to (0.129, 0.996, 0.641) over 66, to nothing over
    /// 114.
    pub fn ramp() -> Ramp {
        Ramp::new(
            [0.332, 0.980, 0.758, 0.781],
            &[
                ([0.555, 0.984, 0.645, 0.781], 76),
                ([0.129, 0.996, 0.641, 0.781], 66),
                ([0.129, 0.996, 0.641, 0.0], 114),
            ],
        )
    }

    /// A run of `dt` seconds, its bolt now at `to` in the models' frame
    /// (`0x789EA0`, `0x7AAA60`): its puffs age, and while its bolt flies it makes new ones, the
    /// whirlwind's along its way for the time of its course alone
    /// ([`crate::spells::WHIRLWIND_COURSE`]), its bolt flying on past it, the fire bolt's about its
    /// origin, riding with it.
    pub fn update(&mut self, dt: f32, to: [f32; 3], dice: &mut impl Dice) {
        let layers = [self.layer()];
        self.system.update(dt, &layers);
        let (_, puffs_for, _) = crate::spells::WHIRLWIND_COURSE;
        if self.out || (self.kind == TrailKind::Windstrike && self.system.clock >= puffs_for) {
            return;
        }
        let blocks = [self.block()];
        match self.kind {
            TrailKind::Windstrike => {
                self.system
                    .emit_along(&blocks, &layers, WINDSTRIKE_COUNT, to, dice);
            }
            TrailKind::Shaddar => self.system.emit(&blocks, &layers, SHADDAR_COUNT, dice),
        }
    }

    /// Its bolt's end: it makes no more; the whirlwind's at a cell that stops it, `at_once`, goes
    /// at once with its puffs (`+0x74`'s bit `0x2`); the fire bolt's at its hit or a cell that
    /// stops it, not past its 2 s (`timed`), first bursts one puff more about its place, of the
    /// size 10, turned at random, up to 15 off and flying off at up to 20 along each axis
    /// (`0x7AAAC0`–`0x7AAB46`, #3457), of the trail's ramp and life.
    pub fn end(&mut self, at_once: bool, timed: bool, dice: &mut impl Dice) {
        if !self.out && self.kind == TrailKind::Shaddar && !timed {
            let last = Block {
                size: spread(10.0, 0.0),
                angle: spread(std::f32::consts::PI, std::f32::consts::PI),
                velocity: spread([0.0; 3], [20.0; 3]),
                offset: spread([0.0; 3], [15.0; 3]),
                ..Block::default()
            };
            self.system.burst(&last, 1, SHADDAR_COUNT, dice);
        }
        self.out = true;
        if at_once && self.kind == TrailKind::Windstrike {
            self.system.particles.clear();
        }
    }

    /// Whether it ended: out and no puff alive.
    pub fn done(&self) -> bool {
        self.out && self.system.particles.is_empty()
    }
}
