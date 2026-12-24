//! The Dark Elf's sights: his wards ([`DarkWard`]), the helix of the testosterone and the
//! adrenaline ([`DarkHelix`]) and the sights of his hit sparks' class that are no hit
//! ([`DarkSight`], [`DarkSightKind`]) (docs/re/effects.md, "The Dark Elf's wards", "The Dark Elf's
//! casts").

use super::*;

/// The Dark Elf's casts' helices' colours, the testosterone's (1047) red and the adrenaline's
/// (1048) yellow (`0x794300`).
pub const DARK_HELIX_COLOURS: [[f32; 3]; 2] =
    [[1.0, 64.0 / 255.0, 64.0 / 255.0], [1.0, 1.0, 64.0 / 255.0]];
/// When the helix shows, how fast its phase grows and how fast its steps' rise grows, a second,
/// and its first rise a step (`0x793E50`, `0x794300`).
const DARK_HELIX_START: f32 = 3.0;
const DARK_HELIX_RATE: f32 = 0.6;
const DARK_HELIX_STRETCH: f32 = 1.5;
const DARK_HELIX_RISE: f32 = 0.1;
/// The helix's steps, their turn, its radius and its ribbons' half width (`0x794300`).
const DARK_HELIX_STEPS: u8 = 50;
const DARK_HELIX_TURN: f32 = -0.4;
const DARK_HELIX_RADIUS: f32 = 20.0;
const DARK_HELIX_HALF: f32 = 3.0;

/// The Dark Elf's casts' helix (1047, 1048; 865, `cParticleSystem_dark_sm_cast`, its start
/// `0x794300`, run `0x793E50` and draw `0x793FD0`; docs/re/effects.md, "The Dark Elf's casts"):
/// 3 s after the art starts, a coil of [`HELIX_TEXTURE`] of radius 20 winds up from his root,
/// spinning and stretching as it rises, red or yellow, fading in and out over 1.67 s.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DarkHelix {
    clock: f32,
    phase: f32,
    rise: f32,
    base: f32,
    colour: [f32; 3],
}

impl DarkHelix {
    /// The helix of `art`, where it is the testosterone (1047) or the adrenaline (1048), its first
    /// step at the angle `base` (`rand()/32767·2π`).
    pub fn new(art: u16, base: f32) -> Option<Self> {
        let colour = match art {
            1047 => DARK_HELIX_COLOURS[0],
            1048 => DARK_HELIX_COLOURS[1],
            _ => return None,
        };
        Some(Self {
            clock: 0.0,
            phase: 0.0,
            rise: DARK_HELIX_RISE,
            base,
            colour,
        })
    }

    /// A run of `dt` seconds: its clock; from 3 s its phase grows by 0.6 a second and its steps'
    /// rise by `1 + 1.5 dt` a frame.
    pub fn update(&mut self, dt: f32) {
        self.clock += dt;
        if self.clock < DARK_HELIX_START {
            return;
        }
        self.phase += DARK_HELIX_RATE * dt;
        self.rise *= 1.0 + DARK_HELIX_STRETCH * dt;
    }

    /// Whether its phase has reached 1.
    pub fn done(&self) -> bool {
        self.phase >= 1.0
    }

    /// Whether it shows: from 3 s until it is done.
    pub fn shows(&self) -> bool {
        self.clock >= DARK_HELIX_START && !self.done()
    }

    /// Its colour, at the alpha `⌊255 sin(π·phase)⌋`.
    pub fn colour(&self) -> [f32; 4] {
        let alpha = (255.0 * (std::f32::consts::PI * self.phase).sin().max(0.0)).floor() / 255.0;
        let [r, g, b] = self.colour;
        [r, g, b, alpha]
    }

    /// Its two ribbons (`0x762C30` with `t = 100·phase`): its 50 steps from the height `t` times
    /// the rise and the angle `base − 0.4 t`, each a rise higher and 0.4 rad on clockwise.
    pub fn ribbons(&self) -> [Ribbon; 2] {
        let t = 100.0 * self.phase;
        helix_ribbons(
            (t * self.rise, DARK_HELIX_TURN * t + self.base),
            (self.rise, DARK_HELIX_TURN),
            (DARK_HELIX_RADIUS, DARK_HELIX_HALF),
            DARK_HELIX_STEPS,
        )
    }
}

/// The models of the Dark Elf's two wards, the arrowproof's (1045, 883) and the spellproof's
/// (1046, 870), as `npcs::model_files` names them; each carries its own texture,
/// `MAGICSHIELD2` and `MAGICSHIELD` (`0x7A0790`, `0x7A01D0`).
pub const DARK_WARD_MODELS: [&str; 2] = ["MAGICSHIELD2.GRN", "MAGICSHIELD.GRN"];
/// The wards' world light (`+0x9C`).
pub const DARK_WARD_LIGHT: f32 = 300.0;
/// How fast a ward turns about the upright and rises out of the ground or sinks back, in radians
/// a second (`0x7A0940`).
const DARK_WARD_TURN: f32 = 0.5;
const DARK_WARD_RISE: f32 = 0.5;
/// How fast a ward's flash falls, a second (`0x7A0940`).
const DARK_WARD_FADE: f32 = 1.0;

/// One of the Dark Elf's wards about its bearer (docs/re/effects.md, "The Dark Elf's wards"): the
/// arrowproof's model (`cParticleSystem_fernumleitung`, 883, its run `0x7A0940`, its draw
/// `0x7A0A60`) or the spellproof's (`cParticleSystem_magieumleitung`, 870, `0x7A0380`,
/// `0x7A0490`), a cylinder of runes that rises out of the ground over π s, stands for its seconds
/// turning at 0.5 rad a second and pulsing grey once a second, and sinks back over π s; the
/// arrowproof's breathes a little wider and narrower. Each arrow or spell it turns aside widens
/// it by a tenth for a moment. No particle.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DarkWard {
    clock: f32,
    seconds: f32,
    turn: f32,
    rise: f32,
    flash: f32,
    breathes: bool,
}

impl DarkWard {
    /// A ward of `seconds`, its effect's (44 + L); the arrowproof's `breathes`.
    pub fn new(seconds: f32, breathes: bool) -> Self {
        Self {
            clock: 0.0,
            seconds,
            turn: 0.0,
            rise: 0.0,
            flash: 0.0,
            breathes,
        }
    }

    /// A run of `dt` seconds: its clock; its turn falling by 0.5 a second; within its seconds
    /// risen by 0.5 a second up to π/2, past them sunk by as much; its flash falling by 1 a
    /// second.
    pub fn update(&mut self, dt: f32) {
        self.clock += dt;
        self.turn -= DARK_WARD_TURN * dt;
        if self.clock <= self.seconds {
            self.rise = (self.rise + DARK_WARD_RISE * dt).min(std::f32::consts::FRAC_PI_2);
        } else {
            self.rise -= DARK_WARD_RISE * dt;
        }
        self.flash = (self.flash - DARK_WARD_FADE * dt).max(0.0);
    }

    /// An arrow or a spell turned aside: its flash at 1 (its word's bit 8).
    pub fn flash(&mut self) {
        self.flash = 1.0;
    }

    /// Whether it has sunk back into the ground past its seconds.
    pub fn done(&self) -> bool {
        self.clock > self.seconds && self.rise <= 0.0
    }

    /// Its scale across, `0.75 + 0.03 sin t` for the arrowproof and 1 for the spellproof, plus a
    /// tenth of its flash.
    pub fn breadth(&self) -> f32 {
        let breadth = if self.breathes {
            0.75 + 0.03 * self.clock.sin()
        } else {
            1.0
        };
        breadth + 0.1 * self.flash
    }

    /// Its scale upright, `sin` of its rise.
    pub fn height(&self) -> f32 {
        self.rise.max(0.0).sin()
    }

    /// Its turn about the upright in the models' frame, in radians: clockwise on the screen.
    pub fn turn(&self) -> f32 {
        self.turn
    }

    /// The grey of its vertices, a share of 255: 128 up to 240 and back each second
    /// ([`beat`] about `0x808080` by `0x707070`).
    pub fn grey(&self) -> f32 {
        (128.0 + 112.0 * beat(self.clock)) / 255.0
    }
}

/// What a sight of the Dark Elf's hit sparks' class shows that is no hit (864,
/// `cParticleSystem_dark_sm_hit` of the event's `+0x3C` 1042, 1046 to 1048 or 16; #2923).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DarkSightKind {
    /// 1042: the magic circle under a creature that the viper holds, for its seconds.
    Circle,
    /// 1046: the symbol of the kind of a turned spell's largest damage under a creature it
    /// strikes (0 the physical, 1 the magic, 2 the fire, 3 the poison), fading.
    Symbol(u8),
    /// 16: the fear's symbol under a creature that the banishing circle takes, at its cast and at
    /// each cell it steps onto within it, fading (`0x59FD33`, `0x597D87`).
    Fear,
    /// 1047, red, and 1048, yellow: a boon's crackle of lightning at his hand, for its seconds.
    Crackle { red: bool },
}

impl DarkSightKind {
    /// The symbol under a creature that a turned spell of the damages `damages` strikes (the
    /// physical, the fire, the magic and the poison's): its largest kind's, the first of equal
    /// ones (**hypothesis**: the event's `+0x44` names the kind by the symbols' order).
    pub fn turned(damages: [f32; 4]) -> Self {
        let largest = (1..4).fold(0, |best, kind| {
            if damages[kind] > damages[best] {
                kind
            } else {
                best
            }
        });
        Self::Symbol([0, 2, 1, 3][largest])
    }
}

/// The sights' textures: the circle's, the fear's, the four kinds' symbols, the crackle's
/// lightning (a grid of 2 by 2) and the glow that the crackle shines in.
pub const DARK_CIRCLE: &str = "FX_MAGICCIRCLE04";
pub const DARK_FEAR: &str = "FXGROUND_FEAR";
pub const DARK_SYMBOLS: [&str; 4] = [
    "FXGROUND_PHYSISCH",
    "FXGROUND_MAGISCH",
    "FXGROUND_FEUER",
    "FXGROUND_GIFT",
];
pub const DARK_LIGHTNING: &str = "PARTICLE_LIGHTNING01";
pub const DARK_LIGHTNING_GRID: u8 = 2;
pub const DARK_GLOW: &str = "PARTICLE_GLOW03";
/// The light of every sight of the class (`+0x9C`), and its flat quads' half side.
pub const DARK_SIGHT_LIGHT: f32 = 200.0;
pub const DARK_SIGHT_HALF: f32 = 40.0;
const DARK_SIGHT_COUNT: usize = 153;

/// A flat quad of a sight: its texture, its turn, its colour, and whether it is added whole
/// (`ONE`, `ONE`) rather than laid over by its alpha.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DarkFlat {
    pub texture: &'static str,
    pub turn: f32,
    pub colour: [f32; 4],
    pub whole: bool,
}

/// How fast the 864's symbols and the fear fade, a second (`0x7946A0`), and how fast the fear
/// turns, in radians a second (`0x794820`).
const SIGHTS_FADE: f32 = 0.75;
const FEAR_TURNS: f32 = 4.0;

/// A sight of the Dark Elf's hit sparks' class that is no hit (864, its start `0x794CE0`, run
/// `0x7946A0` and draw `0x794820`; #2923): its kind, its particles, its clock, its time and its
/// fade.
#[derive(Clone, Debug, PartialEq)]
pub struct DarkSight {
    pub kind: DarkSightKind,
    pub system: System,
    clock: f32,
    time: f32,
    fade: f32,
}

impl DarkSight {
    /// A sight of `kind`, the circle and the crackle of `seconds` (the event's `+0x2C`).
    pub fn new(kind: DarkSightKind, seconds: f32) -> Self {
        Self {
            kind,
            system: System::new(DARK_SIGHT_COUNT),
            clock: 0.0,
            time: seconds,
            fade: 1.0,
        }
    }

    /// The crackle's layer: the life −800 a second (0.32 s).
    pub fn layers() -> [Layer; 1] {
        [Layer {
            life: -800.0,
            ..Layer::default()
        }]
    }

    /// The crackle's block: the size 4 ± 3, any angle, one every 0.02 s at the detail 2.
    pub fn block() -> Block {
        Block {
            size: spread(4.0, 3.0),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            interval: 0.02,
            ..Block::default()
        }
    }

    /// The crackle's colour at a bolt's life `life`, 0 to 255, opaque: `(i, i/2, i/2)` red or
    /// `(i, i, i/2)` yellow of `i` its life whole (`0x794E8F`, `0x794F60`).
    pub fn crackle_colour(red: bool, life: f32) -> [f32; 4] {
        let i = life.clamp(0.0, 255.0).floor();
        let half = (i / 2.0).floor();
        let [r, g, b] = if red { [i, half, half] } else { [i, i, half] };
        [r / 255.0, g / 255.0, b / 255.0, 1.0]
    }

    /// Its run of `dt` seconds (`0x7946A0`): the circle stands past its time; the symbols fade by
    /// [`SIGHTS_FADE`] a second; the crackle's bolts age and come while its time runs, and it ends
    /// with the last. Whether it lives.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) -> bool {
        match self.kind {
            DarkSightKind::Circle => {
                self.clock += dt;
                self.clock <= self.time
            }
            DarkSightKind::Symbol(_) | DarkSightKind::Fear => {
                self.clock += dt;
                self.fade -= SIGHTS_FADE * dt;
                self.fade >= 0.0
            }
            DarkSightKind::Crackle { .. } => {
                let layers = Self::layers();
                self.system.update(dt, &layers);
                let lives = if self.clock < self.time {
                    self.system
                        .emit(&[Self::block()], &layers, DARK_SIGHT_COUNT, dice);
                    true
                } else {
                    !self.system.particles.is_empty()
                };
                self.clock += dt;
                lives
            }
        }
    }

    /// Its flat quad of the half side [`DARK_SIGHT_HALF`] (`0x7631E0`): the circle white, added
    /// whole, turning a radian a second; a symbol white at the alpha of its fade, laid over,
    /// turning a radian a second, the fear's four; none for the crackle.
    pub fn flat(&self) -> Option<DarkFlat> {
        let faded = [1.0, 1.0, 1.0, (255.0 * self.fade.max(0.0)).floor() / 255.0];
        match self.kind {
            DarkSightKind::Circle => Some(DarkFlat {
                texture: DARK_CIRCLE,
                turn: self.clock,
                colour: [1.0; 4],
                whole: true,
            }),
            DarkSightKind::Symbol(kind) => Some(DarkFlat {
                texture: DARK_SYMBOLS[usize::from(kind.min(3))],
                turn: self.clock,
                colour: faded,
                whole: false,
            }),
            DarkSightKind::Fear => Some(DarkFlat {
                texture: DARK_FEAR,
                turn: FEAR_TURNS * self.clock,
                colour: faded,
                whole: false,
            }),
            DarkSightKind::Crackle { .. } => None,
        }
    }

    /// The crackle's glow at its place (`0x762E10` of the style 5): its half side `7 + 2·r` of a
    /// roll `r` of 0 to 1, and its colour, (255, 64, 64) or (255, 255, 64); none for the others.
    pub fn glow(&self, roll: f32) -> Option<(f32, [f32; 4])> {
        match self.kind {
            DarkSightKind::Crackle { red } => {
                let colour = if red {
                    [1.0, 64.0 / 255.0, 64.0 / 255.0, 1.0]
                } else {
                    [1.0, 1.0, 64.0 / 255.0, 1.0]
                };
                Some((7.0 + 2.0 * roll, colour))
            }
            _ => None,
        }
    }
}
