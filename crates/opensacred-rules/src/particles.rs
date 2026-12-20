//! The particle systems' machinery (docs/re/effects.md, "The particle systems"), with no engine:
//! the particles of 64 bytes, the emitter layers of their rates, the emission blocks, the colour
//! ramps of 256 entries over a particle's life, the update of `0x7640C0` and the emission of
//! `0x764760`; and the systems made of it, class by class of the original's `cParticleSystem_*`,
//! each with its tables and its clock, in a submodule each by the note's sections (the fires and
//! smokes of `cParticleSystem_smoke` in `fires`, the bolts in `bolts`, …), whose items it
//! re-exports.
//!
//! Places, sizes and speeds are in the models' units, the third coordinate up.
//!
//! Every system emits at the options' detail that held as it started ([`set_detail`],
//! [`interval_factor`]), as every class of the original multiplies its blocks' intervals at its
//! start.

use std::sync::atomic::{AtomicU8, Ordering};

use crate::spawning::Dice;

mod arrows;
mod auras;
mod berserk;
mod blood;
mod bodies;
mod bolts;
mod bursts;
mod casts;
mod dark_elf;
mod demon;
mod dragons;
mod dwarf;
mod fear;
mod fires;
mod footprints;
mod forge;
mod frost;
mod gates;
mod generic;
mod gladiator;
mod glitter;
mod glyphs;
mod grenades;
mod guns;
mod hellfire;
mod hits;
mod holy;
mod lasers;
mod light_strikes;
mod lightning;
mod marks;
mod meteors;
mod mines;
mod plants;
mod prisons;
mod rings;
mod runes;
mod shields;
mod skulls;
mod souls;
mod spits;
mod streaks;
mod summons;
mod teleports;
mod tentacles;
mod torches;
mod traps;
mod vampiress;
mod winds;
mod wood_elf;

pub use arrows::*;
pub use auras::*;
pub use berserk::*;
pub use blood::*;
pub use bodies::*;
pub use bolts::*;
pub use bursts::*;
pub use casts::*;
pub use dark_elf::*;
pub use demon::*;
pub use dragons::*;
pub use dwarf::*;
pub use fear::*;
pub use fires::*;
pub use footprints::*;
pub use forge::*;
pub use frost::*;
pub use gates::*;
pub use generic::*;
pub use gladiator::*;
pub use glitter::*;
pub use glyphs::*;
pub use grenades::*;
pub use guns::*;
pub use hellfire::*;
pub use hits::*;
pub use holy::*;
pub use lasers::*;
pub use light_strikes::*;
pub use lightning::*;
pub use marks::*;
pub use meteors::*;
pub use mines::*;
pub use plants::*;
pub use prisons::*;
pub use rings::*;
pub use runes::*;
pub use shields::*;
pub use skulls::*;
pub use souls::*;
pub use spits::*;
pub use streaks::*;
pub use summons::*;
pub use teleports::*;
pub use tentacles::*;
pub use torches::*;
pub use traps::*;
pub use vampiress::*;
pub use winds::*;
pub use wood_elf::*;

/// Whether an object that the start makes on the global `cell`, an effect of the type `effect` if
/// it is one, ends at once, the start's sector `start` (docs/re/effects.md, "The set-up: one
/// system per type", #3049): an effect of a type not [`persistent`] outside the 3 × 3 sectors
/// about the start, which the start makes at once in a sector that no `Enter` has marked (`+0x30`
/// bit `0x800`, `0x48907C`) and the simulation's tick ends at its first run (`0x5A6210`): the
/// add-on's temple door's spikes (1174), whose sector lies far from the add-on's start.
pub fn ends_at_start(start: (u32, u32), cell: (u32, u32), effect: Option<u32>) -> bool {
    let side = u32::try_from(opensacred_data::world::SIDE).unwrap_or(64);
    let sector = (cell.0 / side, cell.1 / side);
    let outside = sector.0.abs_diff(start.0) > 1 || sector.1.abs_diff(start.1) > 1;
    outside && effect.is_some_and(|kind| !persistent(kind))
}

/// Whether an FX object of the type `kind` is persistent (the set-up `0x5A0C50`'s tail, its
/// `+0x14` bit `0x10000000` left clear; docs/re/effects.md, "The set-up: one system per type"):
/// the simulation's tick keeps it in a sector that is not active, where it ends one of any other
/// type at once (`0x5A6210`, #3049).
pub fn persistent(kind: u32) -> bool {
    matches!(
        kind,
        768 | 771
            | 787
            | 795
            | 802
            | 810..=813
            | 827..=830
            | 832
            | 833
            | 841
            | 853
            | 854
            | 876
            | 879
            | 881
            | 882
            | 884..=886
            | 889
            | 890
            | 894..=900
            | 904
            | 939
            | 1160
            | 1161
            | 1175..=1181
    )
}

/// The options' detail (`DETAILLEVEL`, the byte `0x182EE78`), 0 to 2, that the systems started
/// from now take: the high's 2 until the game sets it.
static DETAIL: AtomicU8 = AtomicU8::new(2);

/// Sets the options' detail, 0 to 2, that the systems started from now take ([`System::new`]).
pub fn set_detail(detail: u8) {
    DETAIL.store(detail.min(2), Ordering::Relaxed);
}

/// The factors of the emitters' intervals at the options' detail 0, 1 and 2, which each class's
/// start loads by the detail's byte from the floats at `0x8978BC`, `0x8909A8` and `0x89066C` (as
/// at `0x78176B`–`0x78177F` in `0x7816A0`; docs/re/effects.md, "The particle systems").
const DETAIL_FACTORS: [f32; 3] = [2.2, 1.5, 1.0];

/// The factor of the emitters' intervals at the options' detail `detail` ([`DETAIL_FACTORS`]), a
/// detail above 2 taking 2's, which every class of the original multiplies its blocks' intervals
/// by at its start.
pub fn interval_factor(detail: u8) -> f32 {
    DETAIL_FACTORS[usize::from(detail.min(2))]
}

/// A particle (`0x7640C0`, `0x764760`): its place, velocity, buoyancy (each second its upward
/// velocity falls by it, so a negative one rises), size (the half side of its quad), life (255 at
/// its birth, dying at 0), angle and its speed, and its layer.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Particle {
    pub place: [f32; 3],
    pub velocity: [f32; 3],
    pub buoyancy: f32,
    pub size: f32,
    pub life: f32,
    pub angle: f32,
    pub spin: f32,
    pub layer: u8,
    /// Its frame of the texture's grid.
    pub frame: u8,
    /// Its own colour, of 1, where its block gives one (the plants' healing's butterflies), else
    /// white.
    pub colour: [f32; 3],
}

impl Particle {
    /// Whether it lives: its life and its size above 0.
    pub fn alive(&self) -> bool {
        self.life > 0.0 && self.size > 0.0
    }
}

/// An emitter layer's rates a second (32 bytes): of the buoyancy, the life (−200 lives 1.275 s),
/// the size and the angle; the wind its buoyancy carries it by; and its pull toward the system's
/// place (`+0x1C`), by which its particles' velocity turns toward it each second.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Layer {
    pub buoyancy: f32,
    pub life: f32,
    pub size: f32,
    pub angle: f32,
    pub wind: [f32; 3],
    pub pull: f32,
}

impl Layer {
    /// The layer with `wind` for its own, as the classes that copy the renderer's wind into their
    /// layers' (`+0x10` … `+0x18`) have it.
    pub fn blown(self, wind: [f32; 3]) -> Self {
        Self { wind, ..self }
    }
}

/// The renderer's wind at the minute `minute` of the day, in the models' frame (`0x41A4F0`
/// writes it at each frame, `+0x68` … `+0x74`; docs/re/effects.md, "The update"):
/// `(cos θ, sin θ, 0)` times its length `k`, `θ = 0.0043641417·m` and
/// `k = 2·|m/1439 − 0.5| + 0.2`, so that it turns once a day in the ground's plane, 1.2 long at
/// midnight and 0.2 at noon.
pub fn renderer_wind(minute: u16) -> [f32; 3] {
    let m = f32::from(minute);
    let theta = 0.004_364_141_7 * m;
    let k = 2.0 * (m / 1439.0 - 0.5).abs() + 0.2;
    [k * theta.cos(), k * theta.sin(), 0.0]
}

/// A value and its spread, which adds a uniform `[−spread, spread]`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spread<T> {
    pub value: T,
    pub spread: T,
}

/// A spread as a save keeps it: its value and its spread, a pair of no name, so that the spreads
/// of a number and of a point keep apart in the saves' layout.
impl<T: serde::Serialize> serde::Serialize for Spread<T> {
    fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        (&self.value, &self.spread).serialize(to)
    }
}

impl<'de, T: serde::Deserialize<'de>> serde::Deserialize<'de> for Spread<T> {
    fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let (value, spread) = <(T, T)>::deserialize(from)?;
        Ok(Self { value, spread })
    }
}

const fn spread<T>(value: T, spread: T) -> Spread<T> {
    Spread { value, spread }
}

/// An emission block (100 bytes a layer): a particle's buoyancy, size, angle, its speed, its
/// velocity and its offset from the system's place, each with its spread, and the interval
/// between two particles in seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Block {
    pub buoyancy: Spread<f32>,
    pub size: Spread<f32>,
    pub angle: Spread<f32>,
    pub spin: Spread<f32>,
    pub velocity: Spread<[f32; 3]>,
    pub offset: Spread<[f32; 3]>,
    pub interval: f32,
    /// A frame of the texture's grid at random below it, the first for 0 or 1, the particle's
    /// layer for [`FRAME_OF_LAYER`] (`+0x60`).
    pub frames: u8,
    /// A colour of each particle's own and its spread, of 1 (`+0x50`, `+0x54`): rolled where it
    /// spreads, else white.
    pub colour: Spread<[f32; 3]>,
}

/// A block's frames that give each particle the frame of its layer's index (`0x764760`).
pub const FRAME_OF_LAYER: u8 = 0xFF;

/// A colour ramp over a particle's life (`0x763F50`): 256 entries of red, green, blue and alpha in
/// 0 to 1, the entry 255 the colour at its birth and the entry 0 at its death.
#[derive(Clone, Debug, PartialEq)]
pub struct Ramp(pub [[f32; 4]; 256]);

/// A ramp as a save keeps it: its entries in order, a shorter list read back padded with none.
impl serde::Serialize for Ramp {
    fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        self.0.as_slice().serialize(to)
    }
}

impl<'de> serde::Deserialize<'de> for Ramp {
    fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let kept = Vec::<[f32; 4]>::deserialize(from)?;
        let mut entries = [[0.0; 4]; 256];
        for (entry, kept) in entries.iter_mut().zip(kept) {
            *entry = kept;
        }
        Ok(Self(entries))
    }
}

impl Ramp {
    /// The ramp from `start` through `keys`, from the entry 255 down, each key's count of entries
    /// going from the colour before it toward it, `s/count` of the way at its `s`-th entry
    /// (`0x763FB7`…`0x76406E`): its first entry the colour before it, and the key itself first
    /// reached at the next key's first entry; the counts sum to 256. Each channel is kept as its
    /// byte, `v·255` truncated, over 255.
    pub fn new(start: [f32; 4], keys: &[([f32; 4], u16)]) -> Self {
        let mut entries = [[0.0; 4]; 256];
        let mut at = 255_usize;
        let mut from = start;
        for &(to, count) in keys {
            for step in 0..count {
                let share = f32::from(step) / f32::from(count);
                if let Some(entry) = entries.get_mut(at) {
                    *entry = std::array::from_fn(|k| {
                        ((from[k] + (to[k] - from[k]) * share) * 255.0).trunc() / 255.0
                    });
                }
                at = at.saturating_sub(1);
            }
            from = to;
        }
        Self(entries)
    }

    /// The colour at the life `life`, its entry rounded down.
    pub fn at(&self, life: f32) -> [f32; 4] {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a life of 0 to 255, rounded down to its entry"
        )]
        let entry = life.clamp(0.0, 255.0) as usize;
        self.0[entry.min(255)]
    }
}

fn spread_f32(value: Spread<f32>, dice: &mut impl Dice) -> f32 {
    value.value + value.spread * dice.signed()
}

fn spread_3(value: Spread<[f32; 3]>, dice: &mut impl Dice) -> [f32; 3] {
    std::array::from_fn(|k| value.value[k] + value.spread[k] * dice.signed())
}

/// The point `[x, y]` of the models' frame turned about the upright by `angle` in radians, as
/// `0x653790`'s matrix turns a row vector, its `x` toward its `−y` as `angle` grows: a flat
/// quad's corner, a billboard's of the flag `0x04` (docs/re/effects.md, "The billboards
/// (`0x761B00`)").
pub fn flat_turn([x, y]: [f32; 2], angle: f32) -> [f32; 2] {
    let (sin, cos) = angle.sin_cos();
    [x * cos + y * sin, -x * sin + y * cos]
}

/// A particle's own colour, of 1, rolled about `colour` by `spread`, both of 1, as the emission
/// rolls it (`0x764760` at `0x765209`, #3155): each byte of the colour's word, the alpha, red,
/// green and blue in turn, its value less its spread plus twice its spread by a roll, truncated
/// and ORed unclamped into the word shifted a byte on, so that a byte above 255 sets the lowest
/// bit of the byte above it and one below 0 every bit above it. The alpha is rolled as 255 with
/// no spread and not kept: a block's own alpha does nothing where its draw adds it whole, as the
/// flags `0x31` of the holy light's sparks do ([`HOLY_SPARK_COLOUR`]).
pub fn rolled_colour(colour: [f32; 3], spread: [f32; 3], dice: &mut impl Dice) -> [f32; 3] {
    let [r, g, b] = colour.map(|c| c * 255.0);
    let [sr, sg, sb] = spread.map(|s| s * 255.0);
    let word = [(255.0, 0.0), (r, sr), (g, sg), (b, sb)].into_iter().fold(
        0_u32,
        |word, (value, spread)| {
            let unit = dice.unit();
            let byte = crate::fight::truncated(f64::from(value - spread + 2.0 * spread * unit));
            let byte = i32::try_from(byte).unwrap_or(0).cast_unsigned();
            (word << 8) | byte
        },
    );
    [16, 8, 0].map(|shift| f32::from(u8::try_from((word >> shift) & 0xFF).unwrap_or(0)) / 255.0)
}

/// A wandering system's heading `heading` turned by its turn `turn`, in radians a second, over
/// `dt` seconds (the update's flag `0x8000`, `0x5A8885`).
pub fn wandered([x, y]: [f32; 2], turn: f32, dt: f32) -> [f32; 2] {
    let (sin, cos) = (turn * dt).sin_cos();
    [x * cos - y * sin, y * cos + x * sin]
}

/// The most of a wandering system's new turn as it turns back, in radians a second (the float at
/// `0x8907D8`, at `0x5A8C1F`–`0x5A8C3A`).
const BOUNCE_TURN: f32 = 0.2;

/// A wandering system's heading and turn as it turns back from a cell that it may not cross:
/// its heading `heading` reversed, and a new turn of [`BOUNCE_TURN`] times a roll.
pub fn bounced(heading: [f32; 2], dice: &mut impl Dice) -> ([f32; 2], f32) {
    (heading.map(|v| -v), BOUNCE_TURN * dice.unit())
}

/// A system's particles, its clock, when it last emitted (0 before its first emission), where its
/// way stood then, and the detail's factor of its intervals ([`interval_factor`]). Its particles
/// lie in the order of their births, the dead dropped and the new appended
/// (docs/decisions/drawing.md, "A system's particles drawn in the order of their births").
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct System {
    pub particles: Vec<Particle>,
    pub clock: f32,
    last: f32,
    /// Its way's points at the moment of its last emission, the first block's offset in them, the
    /// second its other point's on a system of two points (`+0x2088`, `+0x2094`): none before its
    /// first emission; a save made before they were kept takes where its points stand at its
    /// first call after the load.
    #[serde(default)]
    way: Option<[[f32; 3]; 2]>,
    factor: f32,
    /// Whether its very first particle came at the clock 0, which leaves the moment 0: a call at
    /// that clock again emits none, as a frame on which the game's time stands makes it (a pause,
    /// a held step of `--fixed-step`), where the original's emits a first again
    /// (docs/re/effects.md, "The emission"; docs/decisions/drawing.md, "A system at the clock 0
    /// emits its first particle once"). A save keeps it not: a loaded system at the clock 0 emits
    /// its first again at most once.
    #[serde(skip)]
    first_at_zero: bool,
}

impl Default for System {
    fn default() -> Self {
        Self::new(0)
    }
}

impl System {
    /// A system of up to `count` particles, at the options' detail that holds now
    /// ([`set_detail`]).
    pub fn new(count: usize) -> Self {
        Self::at_factor(count, interval_factor(DETAIL.load(Ordering::Relaxed)))
    }

    /// A system of up to `count` particles whose blocks' intervals take the factor `factor`.
    pub fn at_factor(count: usize, factor: f32) -> Self {
        Self {
            particles: Vec::with_capacity(count),
            clock: 0.0,
            last: 0.0,
            way: None,
            factor,
            first_at_zero: false,
        }
    }

    /// The detail's factor of its intervals.
    pub fn factor(&self) -> f32 {
        self.factor
    }

    /// One frame of `dt` seconds of each living particle by its layer's rates (`0x7640C0`): its
    /// place moves by its velocity, its upward velocity falls by `dt` times its buoyancy and its
    /// velocity takes that much of the wind, its angle turns by its speed, and its buoyancy, life,
    /// size and angle change by the layer's rates; the dead are dropped.
    pub fn update(&mut self, dt: f32, layers: &[Layer]) {
        self.update_over(dt, layers, None);
    }

    /// [`Self::update`], each particle bouncing at the height `ground` of the system's frame
    /// without loss (`0x7645C0`, the mode 0): its vertical velocity turned about where its place
    /// lies at or below it, after its move and before its layer's rates.
    pub fn update_over(&mut self, dt: f32, layers: &[Layer], ground: Option<f32>) {
        self.run(dt, layers, ground.map(Ground::Bounces));
    }

    /// [`Self::update`], each particle dying at the height `ground` of the system's frame
    /// (`0x7645C0`, the mode 2): its life set to 0 where its place lies at or below it, after its
    /// move and before its layer's rates.
    pub fn update_to_ground(&mut self, dt: f32, layers: &[Layer], ground: f32) {
        self.run(dt, layers, Some(Ground::Stops(ground)));
    }

    /// [`Self::update`] of a system at `place`, which its layers' pull draws its particles to.
    pub fn update_toward(&mut self, dt: f32, layers: &[Layer], place: [f32; 3]) {
        self.clock += dt;
        for particle in &mut self.particles {
            let Some(layer) = layers.get(usize::from(particle.layer)) else {
                particle.life = 0.0;
                continue;
            };
            age(particle, dt, layer, None, Some(place));
        }
        self.particles.retain(Particle::alive);
    }

    fn run(&mut self, dt: f32, layers: &[Layer], ground: Option<Ground>) {
        self.clock += dt;
        for particle in &mut self.particles {
            let Some(layer) = layers.get(usize::from(particle.layer)) else {
                particle.life = 0.0;
                continue;
            };
            age(particle, dt, layer, ground, None);
        }
        self.particles.retain(Particle::alive);
    }

    /// Emits, at the system's place (the origin), its first particle at once and then as many
    /// particles as whole intervals of the first block, times the detail's factor, have passed
    /// since the last emission, each of a block that `pick` chooses and aged by its share of the
    /// time (`0x764760`), up to `count` alive: those a full system holds back are owed, and come
    /// at later calls as it has room, each aged from its own moment.
    pub fn emit(&mut self, blocks: &[Block], layers: &[Layer], count: usize, dice: &mut impl Dice) {
        self.emit_at(blocks, layers, count, dice, ([[0.0; 3]; 2], false));
    }

    /// [`Self::emit`] by a system now at `at` (no flag 2: the particles stay in the world): each
    /// particle born on the straight way from where the system stood at its last emission to
    /// `at`, at its moment's share of the time since then (`0x764760`; docs/re/effects.md, "The
    /// emission"), so that a trail lies along its way, the particles a full system owed among it.
    pub fn emit_along(
        &mut self,
        blocks: &[Block],
        layers: &[Layer],
        count: usize,
        at: [f32; 3],
        dice: &mut impl Dice,
    ) {
        self.emit_at(blocks, layers, count, dice, ([at, at], false));
    }

    /// [`Self::emit_along`] by a system of two points now at `at` (`0x766200`; docs/re/effects.md,
    /// "The emission between two points"): each particle born at a point at random on the segment
    /// between them as it stood at the particle's moment on their straight sweeps since the last
    /// emission.
    pub fn emit_along_segment(
        &mut self,
        blocks: &[Block],
        layers: &[Layer],
        count: usize,
        at: [[f32; 3]; 2],
        dice: &mut impl Dice,
    ) {
        self.emit_at(blocks, layers, count, dice, (at, true));
    }

    /// A burst of `count` particles of `block` at once, of the layer 0, while the system has room
    /// below `room` (`0x764760` of a block of the interval 0).
    pub fn burst(&mut self, block: &Block, count: usize, room: usize, dice: &mut impl Dice) {
        for _ in 0..count {
            if self.particles.len() >= room {
                break;
            }
            self.particles.push(born(block, 0, dice));
        }
    }

    /// [`Self::emit`] by a system whose points stand at `present`, each particle born at a point
    /// at random between the two where `segment`, else at the first: the very first at its block's
    /// offset from them, the others on the way from where the points stood at the last emission
    /// to them and the first block's offset, whatever the particle's block, with its own block's
    /// spread about it, as the steady emission of `0x764760` reads the first block's `+0x38`
    /// alone (#2070).
    fn emit_at<D: Dice>(
        &mut self,
        blocks: &[Block],
        layers: &[Layer],
        count: usize,
        dice: &mut D,
        (present, segment): ([[f32; 3]; 2], bool),
    ) {
        let Some(first) = blocks.first() else {
            return;
        };
        let interval = first.interval * self.factor;
        if interval <= 0.0 {
            return;
        }
        // A point at random on the segment of `a` and `b` where it is one, by a roll of its own.
        let along = |[a, b]: [[f32; 3]; 2], dice: &mut D| -> [f32; 3] {
            if segment {
                let r = dice.unit();
                std::array::from_fn(|k| a[k] + (b[k] - a[k]) * r)
            } else {
                a
            }
        };
        let offset = |points: [[f32; 3]; 2], offset: [f32; 3]| {
            points.map(|point| std::array::from_fn(|k| point[k] + offset[k]))
        };
        // While it has not emitted, the moment of its last emission 0, its first particle at
        // once, of the block that `pick` chooses at that block's own offset, unaged, and the
        // moment its clock, so that the others come whole intervals after it; with no room,
        // none, and it tries again at its next call (`0x764760`'s `+0x2084`, #4270).
        if self.last == 0.0 && !(self.first_at_zero && self.clock == 0.0) {
            if self.particles.len() >= count {
                return;
            }
            let layer = pick(blocks, dice);
            if let (Some(block), Some(_)) = (blocks.get(layer), layers.get(layer)) {
                let mut particle = born(block, layer, dice);
                let at = along(present, dice);
                for (axis, at) in particle.place.iter_mut().zip(at) {
                    *axis += at;
                }
                self.particles.push(particle);
                // The way from its points and that block's offset, without the particle's spread
                // (`0x765333`, `0x766EFC`).
                self.way = Some(offset(present, block.offset.value));
            }
            self.last = self.clock;
            self.first_at_zero = self.clock == 0.0;
        }
        // As many as whole intervals have passed, held to its room, the `i`-th at `i` steps of a
        // whole interval's share of the time since the last emission along the way from its
        // points then to its points now: the moment and the points move by those emitted alone,
        // so that a full system owes the rest, on the way it lags behind on, and a call with none
        // owed leaves them (`0x7653B9`–`0x765B18`, `0x766F92`–`0x767904`).
        let ends = offset(present, first.offset.value);
        let way = self.way.unwrap_or(ends);
        let span = self.clock - self.last;
        let share = if span > 0.0 { interval / span } else { 0.0 };
        let steps: [[f32; 3]; 2] = std::array::from_fn(|end| {
            std::array::from_fn(|k| (ends[end][k] - way[end][k]) * share)
        });
        let on_way = |i: f32| -> [[f32; 3]; 2] {
            std::array::from_fn(|end| std::array::from_fn(|k| way[end][k] + i * steps[end][k]))
        };
        let mut emitted = 0.0_f32;
        let mut room = count.saturating_sub(self.particles.len());
        while room > 0 && self.last + interval <= self.clock {
            room -= 1;
            self.last += interval;
            emitted += 1.0;
            let layer = pick(blocks, dice);
            let (Some(block), Some(rates)) = (blocks.get(layer), layers.get(layer)) else {
                continue;
            };
            let mut particle = born(block, layer, dice);
            let at = along(on_way(emitted), dice);
            // Its own block's spread about the way's point, which holds the first block's offset.
            let shift: [f32; 3] = std::array::from_fn(|k| at[k] - block.offset.value[k]);
            for (axis, shift) in particle.place.iter_mut().zip(shift) {
                *axis += shift;
            }
            // Pre-aged by its layer's rates, its angle unturned by its own spin
            // (`0x7659CB`–`0x765AA5`).
            let spin = std::mem::take(&mut particle.spin);
            age(&mut particle, self.clock - self.last, rates, None, None);
            particle.spin = spin;
            if particle.alive() {
                self.particles.push(particle);
            }
        }
        self.way = Some(on_way(emitted));
    }
}

/// `particle` as a draw lays it whose flags lack the turn `0x04` (`0x761B00`): its angle rolled
/// and left out, so that it is drawn unturned.
fn unturned(particle: Particle) -> Particle {
    Particle {
        angle: 0.0,
        ..particle
    }
}

/// A particle of the block `block` of the layer `layer`, at its offset from the system's place,
/// each value rolled about its spread (`0x764760`).
fn born(block: &Block, layer: usize, dice: &mut impl Dice) -> Particle {
    Particle {
        place: spread_3(block.offset, dice),
        velocity: spread_3(block.velocity, dice),
        buoyancy: spread_f32(block.buoyancy, dice),
        size: spread_f32(block.size, dice),
        life: 255.0,
        angle: spread_f32(block.angle, dice),
        spin: spread_f32(block.spin, dice),
        layer: u8::try_from(layer).unwrap_or(0),
        frame: match block.frames {
            FRAME_OF_LAYER => u8::try_from(layer).unwrap_or(0),
            frames if frames > 1 => u8::try_from(dice.below(u32::from(frames))).unwrap_or(0),
            _ => 0,
        },
        colour: if block.colour.spread == [0.0; 3] {
            [1.0; 3]
        } else {
            rolled_colour(block.colour.value, block.colour.spread, dice)
        },
    }
}

/// What a particle does at its system's ground (`0x7645C0`'s mode): it bounces without loss (the
/// mode 0) or it dies (the mode 2).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ground {
    Bounces(f32),
    Stops(f32),
}

/// A particle aged by `dt` seconds under the layer `layer`, at `ground` where given, drawn by the
/// layer's pull toward the system's place `centre` where given: its velocity less `dt` times the
/// pull along the unit way from the place to it.
fn age(
    particle: &mut Particle,
    dt: f32,
    layer: &Layer,
    ground: Option<Ground>,
    centre: Option<[f32; 3]>,
) {
    for k in 0..3 {
        particle.place[k] += dt * particle.velocity[k];
    }
    let fall = dt * particle.buoyancy;
    particle.velocity[2] -= fall;
    for k in 0..3 {
        particle.velocity[k] += fall * layer.wind[k];
    }
    particle.angle += dt * particle.spin;
    if let Some(centre) = centre.filter(|_| layer.pull != 0.0) {
        let away: [f32; 3] = std::array::from_fn(|k| particle.place[k] - centre[k]);
        let length = away.iter().map(|v| v * v).sum::<f32>().sqrt();
        if length >= 1e-7 {
            let pull = dt * layer.pull / length;
            for (velocity, away) in particle.velocity.iter_mut().zip(away) {
                *velocity -= pull * away;
            }
        }
    }
    match ground {
        Some(Ground::Bounces(ground)) if particle.place[2] <= ground => {
            particle.velocity[2] = -particle.velocity[2];
        }
        Some(Ground::Stops(ground)) if particle.place[2] <= ground => particle.life = 0.0,
        _ => {}
    }
    particle.buoyancy += dt * layer.buoyancy;
    particle.life += dt * layer.life;
    particle.size += dt * layer.size;
    particle.angle += dt * layer.angle;
}

/// The layer that a particle of the blocks `blocks` takes (`0x7687F0`): the first for one, the
/// first four times in five for two, and for three or more each by its share of their rates, the
/// inverses of their intervals, by one roll.
fn pick(blocks: &[Block], dice: &mut impl Dice) -> usize {
    match blocks {
        [] | [_] => 0,
        [_, _] => usize::from(dice.below(5) == 0),
        _ => {
            let rate = |block: &Block| {
                if block.interval > 0.0 {
                    1.0 / block.interval
                } else {
                    0.0
                }
            };
            let whole: f32 = blocks.iter().map(rate).sum();
            let roll = dice.unit();
            let mut reached = 0.0;
            for (index, block) in blocks.iter().enumerate() {
                reached += rate(block);
                if roll < reached / whole {
                    return index;
                }
            }
            blocks.len() - 1
        }
    }
}

/// The `&'static` names of the particle systems' classes as a save keeps them (`#[serde(with)]`,
/// #3773): a name written as its text and read back as the one `&'static` copy of that text,
/// made once for each text that a load meets.
pub mod statics {
    use std::collections::HashSet;
    use std::sync::{LazyLock, Mutex, PoisonError};

    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    /// A `&'static` name, which serde reads through [`deserialize`] rather than borrowing it of
    /// the save's bytes.
    pub type Name = &'static str;

    /// The names read back so far.
    static NAMES: LazyLock<Mutex<HashSet<&'static str>>> =
        LazyLock::new(|| Mutex::new(HashSet::new()));

    /// The one `&'static` copy of `name`.
    pub fn intern(name: &str) -> &'static str {
        let mut names = NAMES.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(&kept) = names.get(name) {
            return kept;
        }
        let kept: &'static str = Box::leak(name.to_owned().into_boxed_str());
        names.insert(kept);
        kept
    }

    pub fn serialize<S: Serializer>(name: &&'static str, to: S) -> Result<S::Ok, S::Error> {
        name.serialize(to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<&'static str, D::Error> {
        let name = String::deserialize(from)?;
        Ok(intern(&name))
    }
}

#[cfg(test)]
mod tests;
