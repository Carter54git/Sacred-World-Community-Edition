//! The torches' flames and the breath of fire's wall: a torch's smoke ([`Torchsmoke`]) and a fire
//! of the wall ([`walloffire`], [`walloffire_line`]) (docs/re/effects.md, "The torches' flames", "A
//! fire of its wall (1007)").

use super::*;

/// A lit torch's flame (787 `FX_TORCHSMOKE`, `cParticleSystem_torchsmoke`, `0x774F00`;
/// docs/re/effects.md, "The torches' flames"), which the torch's `cWeapon3D` makes and ends: a
/// flame of `PARTICLE_FIRE01` every 0.03 s at its bone, of a half side of 7, turned at random,
/// rising at 50 ± 10 within 1.5 of the bone and living 0.32 s, riding with the torch's holder
/// (its flags `0x204`: the system's frame has its origin at the holder's place on the ground, so
/// that its flames trail the bone's swing about the holder alone), added and turned, its 4 × 4
/// frames played once over its life ([`age_frame`]); and a glow of `PARTICLE_GLOW01` at the bone
/// ([`TORCH_GLOW_HALF`],
/// [`TORCH_GLOW_COLOUR`]), added by its alpha. Put out, it makes no more and ends with its last
/// flame.
#[derive(Clone, Debug, PartialEq)]
pub struct Torchsmoke {
    pub system: System,
    pub lit: bool,
}

/// The torch's flames' texture and grid, its glow's texture, half side and colour (the style 3,
/// `SRCALPHA`, `ONE`, `0x775050`), and the loop it plays at the torch while it burns
/// (`TORCHFIRE_LOOP`, its place's factor 0.4, `0x7753CB`).
pub const TORCH_TEXTURE: &str = "PARTICLE_FIRE01";
pub const TORCH_GRID: u8 = 4;
pub const TORCH_GLOW_TEXTURE: &str = "PARTICLE_GLOW01";
pub const TORCH_GLOW_HALF: f32 = 20.0;
pub const TORCH_GLOW_COLOUR: [f32; 4] = [1.0, 234.0 / 255.0, 59.0 / 255.0, 128.0 / 255.0];
pub const TORCH_LOOP: u32 = 219;
pub const TORCH_LOOP_VOLUME: f32 = 0.4;
/// Its particles at most (`0x774F00`).
const TORCH_COUNT: usize = 200;

impl Torchsmoke {
    pub fn new() -> Self {
        Self {
            system: System::new(TORCH_COUNT),
            lit: true,
        }
    }

    /// Its layer: the life −800 a second, no growth.
    fn layer() -> Layer {
        Layer {
            life: -800.0,
            ..Layer::default()
        }
    }

    /// Its block, at the detail 2.
    fn block() -> Block {
        Block {
            size: spread(7.0, 0.0),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            velocity: spread([0.0, 0.0, 50.0], [10.0; 3]),
            offset: spread([0.0; 3], [1.5; 3]),
            interval: 0.03,
            ..Block::default()
        }
    }

    /// A run of `dt` seconds, its bone now at `to` in its frame, the models' about
    /// its holder's place (`0x774FE0`): its flames age and, while it burns, it leaves new ones
    /// along the way.
    pub fn update(&mut self, dt: f32, to: [f32; 3], dice: &mut impl Dice) {
        let layers = [Self::layer()];
        self.system.update(dt, &layers);
        if self.lit {
            self.system
                .emit_along(&[Self::block()], &layers, TORCH_COUNT, to, dice);
        }
    }

    /// Put out (`+0x20A8` 1): no flame more.
    pub fn put_out(&mut self) {
        self.lit = false;
    }

    /// Whether it ended: put out and no flame alive.
    pub fn done(&self) -> bool {
        !self.lit && self.system.particles.is_empty()
    }
}

impl Default for Torchsmoke {
    fn default() -> Self {
        Self::new()
    }
}

/// The particles of the Daemon's breath and of its wall's fires (`0x5A0C50`'s count for the types
/// 1006 and 1007).
const WALLOFFIRE_COUNT: usize = 250;

/// The look of the Daemon's breath of fire 1102, `cParticleSystem_walloffire` (`FX_WALLOFFIRE`,
/// 1006, its start `0x7AE5A0` and its run `0x7AE290`; docs/re/effects.md, "The breath of fire"):
/// a fire of the smoke class's make that it leaves along its way while it flies, a flame of
/// `PARTICLE_FIRE03` every 0.01 s, one in five a smoke, both rising at 35 within 9 of its place
/// along x, the flame of a half side of 5 growing by 12 a second for 2.55 s in the fires' ramp
/// ([`fire`]'s), added, the smoke of 3 growing by 15 for 1.96 s in their smoke's, laid over, both
/// turned at random and untinted; stopped, it makes no more. Its light is 100, and its glow
/// ([`WALLOFFIRE_GLOW_TEXTURE`]) lies at its place while it lives.
pub fn walloffire() -> Fire {
    let pi = std::f32::consts::PI;
    let layer = |life: f32, size: f32| Layer {
        life,
        size,
        ..Layer::default()
    };
    let block = |buoyancy: Spread<f32>, size: Spread<f32>, spin: f32| Block {
        buoyancy,
        size,
        angle: spread(pi, pi),
        spin: spread(0.0, spin),
        velocity: spread([0.0; 3], [0.5; 3]),
        offset: spread([0.0; 3], [9.0, 0.0, 0.0]),
        interval: 0.01,
        frames: 0,
        colour: Spread::default(),
    };
    Fire {
        texture: "particle_fire03",
        layers: vec![layer(-100.0, 12.0), layer(-130.0, 15.0)],
        blocks: vec![
            block(spread(-35.0, 34.0), spread(5.0, 0.5), 0.0),
            block(spread(-35.0, 5.0), spread(3.0, 1.0), 2.0),
        ],
        ramps: vec![flame_ramp(), fire_smoke_ramp(1.0)],
        blends: vec![Blend::Add, Blend::Over],
        grid: 1,
        count: WALLOFFIRE_COUNT,
        light: 100.0,
        tinted: false,
    }
}

/// The breath's glow at its place (`0x7AE4F0`): `PARTICLE_GLOW03` of a half side of 20, white,
/// added whole (the style 5, `ONE`, `ONE`), its depth tested.
pub const WALLOFFIRE_GLOW_TEXTURE: &str = "PARTICLE_GLOW03";
pub const WALLOFFIRE_GLOW_HALF: f32 = 20.0;

/// The look of a fire of the breath's wall, `cParticleSystem_walloffire_line`
/// (`FX_WALLOFFIRE_LINE`, 1007, its start `0x7AEC60` and its run `0x7AEB80`): a flame of
/// `PARTICLE_FIRE02` every 0.08 s within 40 of its place on the ground along each axis, of a half
/// side of 40 ± 10 shrinking by 17 a second, standing on its foot, living 2.55 s and playing its
/// 4 × 4 frames once over it, in a grey of 199 that comes up over its first 10 entries and goes
/// over its last 46, added whole (`0x761B00`'s flags `0x99`: `ONE`, `ONE`), untinted; it makes
/// them for the seconds of its event (`+0x48`, 10: the art's [`crate::breath::WALL_BURNS`]) and
/// ends with its last. Its light is 200.
pub fn walloffire_line() -> Fire {
    let grey = |g: f32| [g / 255.0, g / 255.0, g / 255.0, 1.0];
    Fire {
        texture: "particle_fire02",
        layers: vec![Layer {
            life: -100.0,
            size: -17.0,
            ..Layer::default()
        }],
        blocks: vec![Block {
            size: spread(40.0, 10.0),
            offset: spread([0.0; 3], [40.0, 40.0, 0.0]),
            interval: 0.08,
            ..Block::default()
        }],
        // The ramp's alpha is 0 in the original's, which its source `ONE` does not take.
        ramps: vec![Ramp::new(
            grey(0.0),
            &[(grey(199.0), 10), (grey(199.0), 200), (grey(0.0), 46)],
        )],
        // Unread: `breath` draws the wall's fires added whole by a material of its own.
        blends: vec![Blend::Whole],
        grid: 4,
        count: WALLOFFIRE_COUNT,
        light: 200.0,
        tinted: false,
    }
}
