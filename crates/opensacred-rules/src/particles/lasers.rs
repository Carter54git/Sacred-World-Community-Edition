//! The laser beams and their impact: [`LaserSegment`], [`laser_axes`] and [`laser_impact`]
//! (docs/re/effects.md, "The laser beams", "The eye lasers' impact (909)").

use super::*;

/// The eye lasers' impact's texture, its sparks, its light in the world and its Direct3D
/// light's colour, the priority 2 (909, `0x7A6510`; docs/re/effects.md, "The systems' Direct3D
/// lights").
pub const LASER_IMPACT_TEXTURE: &str = "PARTICLE_SPARK06";
const LASER_IMPACT_COUNT: usize = 50;
pub const LASER_IMPACT_LIGHT: f32 = 200.0;
pub const LASER_IMPACT_D3D: [f32; 3] = [1.0, 0.8, 0.2];

/// The eye lasers' impact where a beam reaches its target (909, `FX_LASERBEAM_IMPACT`,
/// `cParticleSystem_laserbeam_impact`, its start `0x7A68A0`, its run `0x7A65F0`, its draw
/// `0x7A6660`; docs/re/effects.md, "The eye lasers' impact (909)", #3152): fifty sparks at once
/// within 5 of its place, of the size 4 shrinking by 7 a second (gone within 0.57 s), flying
/// (0, 0, 50) ± (80, 80, 40) and falling at the buoyancy 100 ± 40, from a pale yellow
/// (199, 199, 39) to an orange (159, 99, 19) over 200 entries and to black, added whole and not
/// turned, untinted, each trailing shrinking copies back along its way (its draw's own layer as
/// the trail's), lighting the world by 200.
pub fn laser_impact(dice: &mut impl Dice) -> Burst {
    let block = Block {
        buoyancy: spread(100.0, 40.0),
        size: spread(4.0, 0.0),
        velocity: spread([0.0, 0.0, 50.0], [80.0, 80.0, 40.0]),
        offset: spread([0.0; 3], [5.0; 3]),
        ..Block::default()
    };
    let byte = |c: f32| c / 255.0;
    // Not turned (the draw's flags `0x19`): the block's angle, π ± π, is drawn by nothing.
    let particles = (0..LASER_IMPACT_COUNT)
        .map(|_| born(&block, 0, dice))
        .collect();
    Burst {
        texture: LASER_IMPACT_TEXTURE,
        grid: 1,
        blend: Blend::Whole,
        layer: Layer {
            life: -350.0,
            size: -7.0,
            ..Layer::default()
        },
        ramp: Ramp::new(
            [byte(199.0), byte(199.0), byte(39.0), 1.0],
            &[
                ([byte(159.0), byte(99.0), byte(19.0), 1.0], 200),
                ([0.0, 0.0, 0.0, 1.0], 56),
            ],
        ),
        particles,
        ground: None,
        light: LASER_IMPACT_LIGHT,
        tinted: false,
        trail: true,
        stream: None,
    }
}

/// The laser beams' variants that their callers lay (`0x604030`'s flags byte): the Vampiress's
/// bite's, the hellfire's and the eye lasers', the drains'.
pub const BITE_BEAM: u8 = 0;
pub const LASER_BEAM: u8 = 1;
pub const DRAIN_BEAM: u8 = 2;
/// The zhadum's (1165, `0x5B2263`; docs/re/effects.md, "The zhadum").
pub const ZHADUM_BEAM: u8 = 5;

/// Each laser segment's light (`0x7A5327`, its start's alone): the world lit by 80 at its start,
/// whole until it ends.
pub const LASER_LIGHT: f32 = 80.0;

/// A laser segment's quad: its four corners in its own frame and their texture's points.
pub type LaserQuad = ([[f32; 3]; 4], [[f32; 2]; 4]);

/// A segment of a laser beam (901, `FX_LASERBEAM`, `cParticleSystem_laserbeam`, its constructor
/// `0x7A3790`, start `0x7A50B0`, run `0x7A3DF0` and draw `0x7A4D50`; #1092, #2119): the `k`-th of
/// the `n` that `createLaserbeam` (`0x604030`) lays along a line, a cell of ground long each,
/// staying where it was laid. It is two crossed quads along its axis, one across and one upright,
/// added whole in its variant's texture and colour times its fade, which holds for its variant's
/// seconds and then falls by its rate a second, when it ends: the bite's (0) and the drains' (2 and
/// the others) 20 wide in `FX_VAMPBLOODLINE`, a quarter of the texture stepping every 0.1 s,
/// swaying across and up and down by up to 7 at the chain's middle, half grey or tinted; the
/// lasers' (1) and the variant 4's 30 wide in `LASERBEAMPART`, straight, orange and pale pink;
/// the zhadum's (5) 70 wide, straight, in two sets of quads, `LASERBEAMPART3` and
/// `LASERBEAMPART4`, flowing from its start to its end at 0.44 and 0.78 of the texture a second,
/// white.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LaserSegment {
    variant: u8,
    k: u16,
    n: u16,
    clock: f32,
    fade: f32,
}

impl LaserSegment {
    /// Its variant, of which its look's textures and flow are (#3774).
    pub fn variant(&self) -> u8 {
        self.variant
    }

    /// The `k`-th segment of `n` of the variant `variant` as it starts (`0x7A50B0`).
    pub fn new(variant: u8, (k, n): (u16, u16)) -> Self {
        Self {
            variant,
            k,
            n: n.max(1),
            clock: 0.0,
            fade: 1.0,
        }
    }

    /// Its variant's hold in seconds and the fall of its fade a second (`+0x20F4`, `+0x20F8`).
    fn hold_rate(&self) -> (f32, f32) {
        match self.variant {
            0 => (4.4, 20.0),
            1 | 4 => (0.0, 2.0),
            5 => (1.0, 1.5),
            _ => (0.0, 1.0),
        }
    }

    /// Whether it is straight, the texture whole (the variants 1, 4 and 5), rather than swaying
    /// and 20 wide on a quarter of it.
    fn straight(&self) -> bool {
        matches!(self.variant, 1 | 4 | 5)
    }

    /// Whether its texture flows along it (the variant 5), so that it repeats along its `u`.
    pub fn flows(variant: u8) -> bool {
        variant == ZHADUM_BEAM
    }

    /// Its texture by its variant (`+0x2404`, `+0x2408`; the variant 5's first set's
    /// `+0x240C`).
    pub fn texture(variant: u8) -> &'static str {
        match variant {
            1 | 4 => "LASERBEAMPART",
            ZHADUM_BEAM => "LASERBEAMPART3",
            _ => "FX_VAMPBLOODLINE",
        }
    }

    /// The texture of its second set of quads, the variant 5's alone (`+0x2410`).
    pub fn second_texture(variant: u8) -> Option<&'static str> {
        (variant == ZHADUM_BEAM).then_some("LASERBEAMPART4")
    }

    /// The sound each segment of the variant plays as it starts: the bite's `VAMP_BLUTBISS`, the
    /// lasers' `SPELL_LASER` (`0x7A50B0`).
    pub fn sound(variant: u8) -> Option<u32> {
        match variant {
            0 => Some(2076),
            1 => Some(2074),
            _ => None,
        }
    }

    /// A run of `dt` seconds (`0x7A3DF0`): past its hold its fade falls by its rate.
    pub fn update(&mut self, dt: f32) {
        self.clock += dt;
        let (hold, rate) = self.hold_rate();
        if self.clock > hold {
            self.fade -= rate * dt;
        }
    }

    /// Whether it ended: its fade below 0.
    pub fn done(&self) -> bool {
        self.fade < 0.0
    }

    /// Its colour now, as the frame's values (`⌊255 f⌋`, halved but for the lasers and the
    /// zhadum's).
    pub fn colour(&self) -> [f32; 4] {
        let c = (255.0 * self.fade.max(0.0)).floor();
        let [r, g, b] = match self.variant {
            1 => [255.0, 146.0, 39.0].map(|v| (v * self.fade.max(0.0)).floor()),
            4 => [255.0, 235.0, 235.0].map(|v| (v * self.fade.max(0.0)).floor()),
            10 => [
                (c / 2.0).floor(),
                (c * 50.0 / 255.0).floor(),
                (c * 50.0 / 255.0).floor(),
            ],
            11 => [
                (c * 50.0 / 255.0).floor(),
                (c * 50.0 / 255.0).floor(),
                (c / 2.0).floor(),
            ],
            12 => [
                (c / 2.0).floor(),
                (c / 2.0).floor(),
                (c * 50.0 / 255.0).floor(),
            ],
            ZHADUM_BEAM => [c; 3],
            _ => [(c / 2.0).floor(); 3],
        };
        [r / 255.0, g / 255.0, b / 255.0, 1.0]
    }

    /// The sway of the joint `j` of the chain at its clock, across and up (`0x7A3DF0`): 0 at both
    /// ends of the chain, up to 7 at its middle.
    fn sway(&self, j: u16) -> (f32, f32) {
        let (j, t) = (f32::from(j), self.clock);
        let s = (j * std::f32::consts::PI / f32::from(self.n)).sin();
        let a = 4.0 * (1.456_34 * j + 3.0 * t + 1.783_56).cos()
            + 3.0 * (2.852_61 * j + 5.895_635 * t).cos();
        let b = 4.0 * (0.964_52 * j + 3.0 * t + 0.743_72).cos()
            + 3.0 * (2.578_38 * j + 5.836_23 * t).cos();
        (a * s, b * s)
    }

    /// Its two quads in its own frame, `x` along it from 0 to `length`, `y` across and `z` up,
    /// each its corners from its start's minus side to its end's and back on the plus side, and
    /// their texture's points: the across one and the upright one.
    pub fn quads(&self, length: f32) -> [LaserQuad; 2] {
        self.set(length, FLOWS[0])
    }

    /// The variant 5's second set of quads, as [`Self::quads`] but flowing at 0.78 a second.
    pub fn second_quads(&self, length: f32) -> Option<[LaserQuad; 2]> {
        (self.variant == ZHADUM_BEAM).then(|| self.set(length, FLOWS[1]))
    }

    /// A set of its two quads, its texture's `u` falling by `flow` a second where its variant
    /// flows.
    fn set(&self, length: f32, flow: f32) -> [LaserQuad; 2] {
        let (half, ends) = match self.variant {
            ZHADUM_BEAM => (35.0, [(0.0, 0.0); 2]),
            1 | 4 => (15.0, [(0.0, 0.0); 2]),
            _ => (10.0, [self.sway(self.k), self.sway(self.k + 1)]),
        };
        // The band of the texture: whole, or the quarter that steps every 0.1 s.
        let (low, high) = if self.straight() {
            (0.0, 1.0)
        } else {
            let quarter = (10.0 * self.clock).floor().rem_euclid(4.0) * 0.25;
            (quarter, quarter + 0.25)
        };
        // Its `u` from its start to its end, falling, so that the texture flows on along it
        // (`0x7A46CA`).
        let shift = if Self::flows(self.variant) {
            flow * self.clock
        } else {
            0.0
        };
        let [u0, u1] = [-shift, 1.0 - shift];
        let uvs = [[u0, high], [u1, high], [u1, low], [u0, low]];
        let [(a0, b0), (a1, b1)] = ends;
        let across = [
            [0.0, a0 - half, b0],
            [length, a1 - half, b1],
            [length, a1 + half, b1],
            [0.0, a0 + half, b0],
        ];
        let upright = [
            [0.0, a0, b0 - half],
            [length, a1, b1 - half],
            [length, a1, b1 + half],
            [0.0, a0, b0 + half],
        ];
        [(across, uvs), (upright, uvs)]
    }
}

/// The flows of the variant 5's two sets of quads along their texture, a second (`0x8987EC`,
/// `0x8987E8`).
const FLOWS: [f32; 2] = [0.44, 0.78];

/// The axes of a laser segment's frame along `direction` in the models' frame (`0x7A50B0`):
/// turned about `(0, −n.z, n.y)` by `acos(n.x)`, so that its `x` lies along the unit direction
/// `n`; its `x`, `y` and `z` there.
pub fn laser_axes(direction: [f32; 3]) -> [[f32; 3]; 3] {
    let length = direction.iter().map(|v| v * v).sum::<f32>().sqrt();
    let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    if length < 1e-7 {
        return identity;
    }
    let n = direction.map(|v| v / length);
    let axis = [0.0, -n[2], n[1]];
    let size = axis.iter().map(|v| v * v).sum::<f32>().sqrt();
    if size < 1e-7 {
        return identity;
    }
    let a = axis.map(|v| v / size);
    let angle = n[0].clamp(-1.0, 1.0).acos();
    let (sin, cos) = angle.sin_cos();
    // Rodrigues's turn of `v` about `a` by the angle.
    let turn = |v: [f32; 3]| {
        let cross = [
            a[1] * v[2] - a[2] * v[1],
            a[2] * v[0] - a[0] * v[2],
            a[0] * v[1] - a[1] * v[0],
        ];
        let dot = a[0] * v[0] + a[1] * v[1] + a[2] * v[2];
        std::array::from_fn(|i| v[i] * cos + cross[i] * sin + a[i] * dot * (1.0 - cos))
    };
    identity.map(turn)
}

/// The points of a vine, the thorns' plant's or a tentacle's tendril's (`0x798820`, `0x7B0DF0`).
pub const VINE_POINTS: u16 = 128;
