//! The generic system's variants (`cParticleSystem_generic`, 856): the poison's glows
//! ([`poison_glows`]), the dark smoke ([`dark_smoke`]), the falling sparks ([`falling_sparks`]) and
//! the sparks about a place with no creature ([`place_points`]), the rings and the smoke
//! ([`generic_ring`], [`generic_smoke`]), the gold arrow ([`Beacon`], [`helix_ribbons`]), the undead's death flames
//! ([`death_flames`]) and the scorch ([`scorch_alpha`]), and the variant of a last death
//! ([`burn_variant`]) (docs/re/effects.md, "The generic system's flashes").

use super::*;

/// The particles of `cParticleSystem_generic` (`0x796150`, 856, `FX_GENERIC`).
pub const GENERIC_PARTICLES: usize = 500;
/// The colour of an undead goblin's sparks at its last death (`0x541B95`, the event's `+0x38`).
pub const BURN_SPARKS: u32 = 0xFFFF_4040;
/// The colours of the generic sparks of the variant 0 that a `SetGroupState`'s hostility makes at
/// a member whose side it changes (`0x49E760`, the 856 by the FX event `0x50` at `0x49F172` and
/// `0x49F276`; #2893), and a `SetNPCState`'s at its creature (`0x461969`, `0x461A50`): red as it
/// turns hostile, the undead goblins' burning's, and near white as it turns peaceful.
pub const TURNED_HOSTILE: u32 = 0xFFFF_4040;
pub const TURNED_PEACEFUL: u32 = 0xFFF0_F0F0;

/// The variant of the 856 that a creature of the type `creature` makes at its last death
/// (`0x53ECA0`'s cases 3 to 5): 0, the red sparks, for the undead goblins 142 and 143; 7, the
/// flames, for the fire ghoul 73; 8, the pale flames, for the magic skeletons 48, 80 and 81; none
/// for another.
pub fn burn_variant(creature: u32) -> Option<u8> {
    match creature {
        142 | 143 => Some(0),
        73 => Some(7),
        48 | 80 | 81 => Some(8),
        _ => None,
    }
}

/// The colours of the fight's flashes, the generic sparks' (docs/re/effects.md, "The generic
/// system's flashes", #3081): a critical hit's at its defender (859's, `0x56EF58`), 842's at its
/// attacker as it pays (`0x570803`), and the split's white at each of its two (846's, `0x56F530`,
/// `0x56F5E1`). Each is opaque: the variant 0 adds whole and reads no alpha, 842's by its value
/// among them, so that [`generic_sparks`]' [`Blend::Add`] draws them as the original does.
pub const CRITICAL_FLASH: u32 = 0xFFFF_2020;
pub const PAINKILLER_FLASH: u32 = 0xFFF0_4040;
pub const SPLIT_FLASH: u32 = 0xFFFF_FFFF;

/// The seconds of the burning light (816) that a stun makes at its creature (`0x56D739`, the FX
/// event `0x2B` with an array of 0s, `0x77FA60`).
pub const STUN_LIGHT: f32 = 0.5;

/// The most glows of the generic system's variant 6 (`0x79727E`).
pub const POISON_GLOWS: usize = 300;
/// The poison's glows' life a second (`0x79727E`–`0x79738A`): they live 0.498 s.
const POISON_GLOW_LIFE: f32 = -512.0;

/// The glows of the generic system's variant 6, a poison's strike's at its bearer (`0x560872`;
/// docs/re/effects.md, "The generic system's flashes", #3081): at most [`POISON_GLOWS`] of its
/// figure's points `points`, every `⌊V/300⌋`th, each still, of the size 0.03·s growing by 0.3·s a
/// second and of a buoyancy of −5·s, `s` the bearer's type's size, living 0.498 s,
/// `PARTICLE_GLOW03` added whole in its ramp's colour, the entry `k` (⌊20k/256⌋, ⌊127k/256⌋,
/// ⌊25k/256⌋) of 255, a green from (19, 126, 24) to black, untinted and lighting nothing.
pub fn poison_glows(points: &[[f32; 3]], size: f32) -> Burst {
    let step = (points.len() / POISON_GLOWS).max(1);
    let particles = points
        .iter()
        .step_by(step)
        .take(POISON_GLOWS)
        .map(|&place| Particle {
            place,
            velocity: [0.0; 3],
            buoyancy: -5.0 * size,
            size: 0.03 * size,
            life: 255.0,
            angle: 0.0,
            spin: 0.0,
            layer: 0,
            frame: 0,
            colour: [1.0; 3],
        })
        .collect();
    let mut entries = [[0.0; 4]; 256];
    for (k, entry) in entries.iter_mut().enumerate() {
        let k = f32::from(u16::try_from(k).unwrap_or(0));
        let part = |most: f32| (most * k / 256.0).floor() / 255.0;
        *entry = [part(20.0), part(127.0), part(25.0), 1.0];
    }
    Burst {
        texture: "PARTICLE_GLOW03",
        grid: 1,
        blend: Blend::Whole,
        layer: Layer {
            life: POISON_GLOW_LIFE,
            size: 0.3 * size,
            ..Layer::default()
        },
        ramp: Ramp(entries),
        particles,
        ground: None,
        light: 0.0,
        tinted: false,
        trail: false,
        stream: None,
    }
}

/// The most puffs of the generic system's variant 9 (`0x7975AA`–`0x79767F`).
pub const DARK_PUFFS: usize = 300;
/// The dark smoke's puffs' life a second (`0xC3AF0000`): they live 0.729 s.
const DARK_PUFF_LIFE: f32 = -350.0;
/// The dark smoke's grey, and the alpha of its ramp's entry 256 (the float 40 at `0x890974`).
const DARK_GREY: u8 = 0x22;
const DARK_ALPHA: f32 = 40.0;

/// The dark smoke of the generic system's variant 9, the Vampiress's night form's at its burn by
/// day (`0x560CD4`; docs/re/effects.md, "The generic system's flashes"): at most
/// [`DARK_PUFFS`] of its figure's points `points`, every `⌊V/300⌋`th, each still, of the size 5
/// growing by 10 a second, of the buoyancy −20, turned at random by `π ± π`, living 0.729 s;
/// `PARTICLE_CLOUD01` laid over the frame by its alpha and turned, the grey `0x222222` of the
/// alpha `⌊40k/256⌋` of 255 at the entry `k`, untinted and lighting nothing.
pub fn dark_smoke(points: &[[f32; 3]], dice: &mut impl Dice) -> Burst {
    let step = (points.len() / DARK_PUFFS).max(1);
    let angle = spread(std::f32::consts::PI, std::f32::consts::PI);
    let particles = points
        .iter()
        .step_by(step)
        .take(DARK_PUFFS)
        .map(|&place| Particle {
            place,
            velocity: [0.0; 3],
            buoyancy: -20.0,
            size: 5.0,
            life: 255.0,
            angle: spread_f32(angle, dice),
            spin: 0.0,
            layer: 0,
            frame: 0,
            colour: [1.0; 3],
        })
        .collect();
    let grey = f32::from(DARK_GREY) / 255.0;
    let mut entries = [[0.0; 4]; 256];
    for (k, entry) in entries.iter_mut().enumerate() {
        let k = f32::from(u16::try_from(k).unwrap_or(0));
        *entry = [grey, grey, grey, (DARK_ALPHA * k / 256.0).floor() / 255.0];
    }
    Burst {
        texture: PARTICLE_CLOUD,
        grid: 1,
        blend: Blend::Over,
        layer: Layer {
            life: DARK_PUFF_LIFE,
            size: 10.0,
            ..Layer::default()
        },
        ramp: Ramp(entries),
        particles,
        ground: None,
        light: 0.0,
        tinted: false,
        trail: false,
        stream: None,
    }
}

/// The generic system's variant of the sparks at a figure or about a place
/// ([`generic_sparks`], [`place_points`]; `0x796E10`'s case 0).
pub const FLASH: u8 = 0;
/// The variant of the small sparks that fall ([`falling_sparks`]; `0x796E10`'s case 5).
pub const FALLING: u8 = 5;
/// The variant of the poison's glows ([`poison_glows`]; `0x796E10`'s case 6).
pub const POISON_GLOW: u8 = 6;
/// The variant of the death flames ([`death_flames`]; `0x796E10`'s case 7).
pub const FLAMES: u8 = 7;
/// The variant of the pale death flames ([`death_flames`]; `0x796E10`'s case 8).
pub const PALE_FLAMES: u8 = 8;
/// The variant of the dark smoke ([`dark_smoke`]; `0x796E10`'s case 9).
pub const DARK_SMOKE: u8 = 9;
/// The most sparks of the variant [`FALLING`] at a creature's figure (`0x796E10`'s case 5).
pub const FALLING_SPARKS: usize = 250;
/// The sparks of the variant [`FLASH`] about a place with no creature (`+0x2524`).
pub const FLASH_AT_PLACE: usize = 150;
/// The sparks of the variant [`FALLING`] about a place with no creature (`+0x2524`).
pub const FALLING_AT_PLACE: usize = 75;
/// How high over a place with no creature the variants [`FLASH`] and [`FALLING`] bear their
/// sparks (`+0x2500` … `+0x2514`).
const PLACE_HEIGHT: f32 = 30.0;
/// The spread of those sparks along each axis about their height (`+0x2500` … `+0x2514`).
const PLACE_SPREAD: f32 = 10.0;
/// The size the variant [`FALLING`]'s sparks are born at.
const FALLING_SIZE: f32 = 3.0;
/// The change of the variant [`FALLING`]'s sparks' size a second, which ends them.
const FALLING_SHRINKS: f32 = -1.5;
/// The growth of the variant [`FALLING`]'s sparks' buoyancy a second.
const FALLING_GROWS: f32 = 30.0;

/// `count` points about a place with no creature, where the variants [`FLASH`] and [`FALLING`]
/// bear their sparks (`0x796E10`'s cases 0 and 5): `PLACE_HEIGHT` over it within
/// `PLACE_SPREAD` along each axis.
pub fn place_points(count: usize, dice: &mut impl Dice) -> Vec<[f32; 3]> {
    let about = spread([0.0, 0.0, PLACE_HEIGHT], [PLACE_SPREAD; 3]);
    (0..count).map(|_| spread_3(about, dice)).collect()
}

/// The sparks of the generic system's variant 5 in the colour `colour` (`0x796E10`'s case 5,
/// `0x7962F0`'s case 5; docs/re/effects.md, "The generic system's flashes"): one at each of the
/// points `points`, at most [`FALLING_SPARKS`], still, of the size 3 falling by 1.5 a second, of
/// the buoyancy 0 growing by 30 a second (they fall ever faster), never ageing otherwise, bouncing
/// at the ground of the system's frame (0); `PARTICLE_SPARK06` added in the colour, a light of 100
/// while they live.
pub fn falling_sparks(points: &[[f32; 3]], colour: u32) -> Burst {
    let [a, r, g, b] = colour.to_be_bytes().map(|c| f32::from(c) / 255.0);
    let particles = points
        .iter()
        .take(FALLING_SPARKS)
        .map(|&place| Particle {
            place,
            velocity: [0.0; 3],
            buoyancy: 0.0,
            size: FALLING_SIZE,
            life: 255.0,
            angle: 0.0,
            spin: 0.0,
            layer: 0,
            frame: 0,
            colour: [1.0; 3],
        })
        .collect();
    Burst {
        texture: "PARTICLE_SPARK06",
        grid: 1,
        blend: Blend::Add,
        layer: Layer {
            buoyancy: FALLING_GROWS,
            size: FALLING_SHRINKS,
            ..Layer::default()
        },
        ramp: Ramp::new([r, g, b, a], &[([r, g, b, a], 256)]),
        particles,
        ground: Some(0.0),
        light: 100.0,
        tinted: false,
        trail: false,
        stream: None,
    }
}

/// The variant of the generic system that a statue's power-up makes on the hero (`0x4A95B4`,
/// #1846), and its colour, a gold: its sparks at the hero's model's vertices
/// ([`vertex_sparks`], #2766).
pub const STATUE_SPARKS: u8 = 2;
pub const STATUE_COLOUR: u32 = 0xFFD0_A527;

/// The variant of the generic system that a script's `Partikel` makes most (`0x796E10`, #1828):
/// a ring of sparks rising about its place.
pub const RISING_RING: u8 = 1;
/// The variant of a script's object or creature appearing in tight sparks, with its sound
/// (`SOUND_FX_SPAWN`).
pub const SPAWN_RING: u8 = 4;
/// The sound that the generic system's variant 4 plays as it starts (`0x693510(2050, …)`).
pub const SPAWN_SOUND: u32 = 2050;

/// The sparks of the generic system's variants 1 and 4 in the colour `colour` (`0x796E10`,
/// `0x7962F0`; #1828), none for another variant: at its first update a ring about the system's
/// place, of 150 particles of radius 25 and a size of 20 rising at 2 (variant 1), or of 500 of
/// radius 10 and a size of 7 rising at 1 (variant 4), each at an angle θ round the ring, of a
/// buoyancy of −(10 + 80·U) (they rise ever faster) and of a random angle; living at most 2.45 s
/// (−104; variant 4 shrinks out at 0.875 s from size 7), shrinking by 8 a second and turning by 3
/// radians a second, bouncing at the ground of
/// the system's frame (0); `PARTICLE_SPARK02` added in the colour (the flags `0x05`), a light of
/// 150, or 100, while they live. The rolls' order within a particle is an **estimate**.
pub fn generic_ring(variant: u8, colour: u32, dice: &mut impl Dice) -> Option<Burst> {
    let (count, radius, rise, size, light) = match variant {
        RISING_RING => (150, 25.0, 2.0, 20.0, 150.0),
        SPAWN_RING => (GENERIC_PARTICLES, 10.0, 1.0, 7.0, 100.0),
        _ => return None,
    };
    let [a, r, g, b] = colour.to_be_bytes().map(|c| f32::from(c) / 255.0);
    let particles = (0..count)
        .map(|_| {
            let theta = dice.unit() * std::f32::consts::TAU;
            let buoyancy = -(10.0 + 80.0 * dice.unit());
            let angle = dice.unit() * std::f32::consts::TAU;
            Particle {
                place: [theta.cos() * radius, theta.sin() * radius, 0.0],
                velocity: [0.0, 0.0, rise],
                buoyancy,
                size,
                life: 255.0,
                angle,
                spin: 0.0,
                layer: 0,
                frame: 0,
                colour: [1.0; 3],
            }
        })
        .collect();
    Some(Burst {
        texture: "PARTICLE_SPARK02",
        grid: 1,
        blend: Blend::Add,
        layer: Layer {
            life: -104.0,
            size: -8.0,
            angle: 3.0,
            ..Layer::default()
        },
        ramp: Ramp::new([r, g, b, a], &[([r, g, b, a], 256)]),
        particles,
        ground: Some(0.0),
        light,
        tinted: false,
        trail: false,
        stream: None,
    })
}

/// The variant of the generic system that puffs a smoke (`0x796E10`'s case 10; #1846), quests
/// 10251's and 10252's, and its larger two, 11 and 12.
pub const SMOKE_PUFFS: u8 = 10;
/// The particles of the variants 10, 11 and 12's bursts (`+0x5C` of their blocks).
const PUFFS: [usize; 3] = [25, 60, 80];

/// The smoke of the generic system's variant `variant`, 10, 11 or 12, in the colour `colour`
/// (`0x796E10`'s cases 10 to 12, `0x7962F0`; #1846), none for another variant: at its clock's 0 a
/// burst of 25, 60 or 80 particles (`0x764760` of the interval 0) within ± (15, 15, 4) of the system's place, each of a velocity of (0, 0, 5) ± (15, 15, 0), a
/// buoyancy of −60 ± 10 (they rise ever faster), a size of 8 ± 1 that grows by 10 a second and
/// an angle of π ± π, living 1.275 s (−200); `PARTICLE_SMOKE04` laid over by its alpha and turned,
/// in the colour (its bytes over 256) from an alpha of 0.996 through 0.39 over 60 entries to 0
/// over 196, tinted by the light at it (the flags `0x4C`), with no light of its own.
pub fn generic_smoke(variant: u8, colour: u32, dice: &mut impl Dice) -> Option<Burst> {
    let count = *PUFFS.get(usize::from(variant.checked_sub(SMOKE_PUFFS)?))?;
    let [_, r, g, b] = colour.to_be_bytes().map(|c| f32::from(c) / 256.0);
    let block = Block {
        buoyancy: spread(-60.0, 10.0),
        size: spread(8.0, 1.0),
        angle: spread(std::f32::consts::PI, std::f32::consts::PI),
        velocity: spread([0.0, 0.0, 5.0], [15.0, 15.0, 0.0]),
        offset: spread([0.0; 3], [15.0, 15.0, 4.0]),
        ..Block::default()
    };
    Some(Burst {
        texture: "PARTICLE_SMOKE04",
        grid: 1,
        blend: Blend::Over,
        layer: Layer {
            life: -200.0,
            size: 10.0,
            ..Layer::default()
        },
        ramp: Ramp::new(
            [r, g, b, 0.996],
            &[([r, g, b, 0.390_625], 60), ([r, g, b, 0.0], 196)],
        ),
        particles: (0..count).map(|_| born(&block, 0, dice)).collect(),
        ground: None,
        light: 0.0,
        tinted: true,
        trail: false,
        stream: None,
    })
}

/// The variant of the generic system that marks a place with a gold arrow (`0x796E10`'s case 3;
/// #1846): the Gladiator's quest 30's two teleports.
pub const GOLD_ARROW: u8 = 3;
/// The arrow's model and texture and the helix's texture (`0x796150`).
pub const ARROW_MODEL: &str = "ARROW2.GRN";
pub const ARROW_TEXTURE: &str = "ARROW2_GOLD";
pub const HELIX_TEXTURE: &str = "FX_HELIX01";
/// The helix's segments, its radius, its half width, and its rise and turn a segment (`0x762C30`
/// of the parameters at `+0x252C`).
const HELIX_SEGMENTS: u8 = 50;
const HELIX_RADIUS: f32 = 17.0;
const HELIX_HALF: f32 = 2.0;
const HELIX_RISE: f32 = 0.25;
const HELIX_TURN: f32 = 0.2;
/// The helix's height over the system's place (`+0x254C`), and the arrow's (`+0x2560` less 5).
const HELIX_HEIGHT: f32 = 50.0;
const ARROW_HEIGHT: f32 = 45.0;

/// A ribbon of the helix: each segment's two edges, its texture's `u` running along it and its `v`
/// 0 at the first edge and 1 at the second.
pub type Ribbon = Vec<[[f32; 3]; 2]>;

/// The gold arrow of the generic system's variant 3 (`0x796E10`'s case 3, its update `0x7962F0`,
/// drawn by `0x7967B0`; #1846): [`ARROW_MODEL`] in [`ARROW_TEXTURE`], lit with its specular
/// highlights (the state `0x80`), standing 45 over the system's place and bobbing by 10 at 7.5
/// radians a second, turning about the upright at 2 radians a second; about it a helix of
/// [`HELIX_TEXTURE`] in the colour, added by its alpha (`0x762C30`), which climbs and turns once
/// in 3.33 s, its alpha `sin(πs)` over the cycle's share `s`, each cycle at a new angle; and a
/// light of `100 + 75 sin 5t` (`+0x9C`). It never ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beacon {
    clock: f32,
    spin: f32,
    bob: f32,
    cycle: f32,
    turn: f32,
    alpha: f32,
}

impl Beacon {
    /// A beacon at its start, its helix at an angle at random (`+0x2540`).
    pub fn new(dice: &mut impl Dice) -> Self {
        Self {
            clock: 0.0,
            spin: 0.0,
            bob: 0.0,
            cycle: 0.0,
            turn: dice.unit() * std::f32::consts::TAU,
            alpha: 0.0,
        }
    }

    /// A frame of `dt` seconds on: the arrow turns and bobs, and the helix's cycle runs, a new
    /// angle at random as it ends, its alpha at the cycle's share otherwise.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        self.spin += 2.0 * dt;
        self.bob += 7.5 * dt;
        self.cycle += 0.3 * dt;
        if self.cycle < 1.0 {
            self.alpha = ((self.cycle * std::f32::consts::PI).sin() * 255.0).trunc() / 255.0;
        } else {
            self.cycle = 0.0;
            self.turn = dice.unit() * std::f32::consts::TAU;
        }
        self.clock += dt;
    }

    /// The radius of its light, in the pixels of the original's screen.
    pub fn light(&self) -> f32 {
        ((5.0 * self.clock).sin() * 75.0 + 100.0).trunc()
    }

    /// The arrow's turn about the upright, in radians, and its height over the system's place.
    pub fn arrow(&self) -> (f32, f32) {
        (self.spin, ARROW_HEIGHT + self.bob.sin() * 10.0)
    }

    /// The helix's alpha, 0 to 1.
    pub fn alpha(&self) -> f32 {
        self.alpha
    }

    /// The helix's two ribbons in the system's frame: one flat, from the radius less the half
    /// width to the radius plus it, one upright, from the half width above to it below; both
    /// starting at the cycle's height and angle (a hundredth of the cycle a quarter of a unit up
    /// and a fifth of a radian on).
    pub fn helix(&self) -> [Ribbon; 2] {
        let t = self.cycle * 100.0;
        helix_ribbons(
            (t * HELIX_RISE + HELIX_HEIGHT, t * HELIX_TURN + self.turn),
            (HELIX_RISE, HELIX_TURN),
            (HELIX_RADIUS, HELIX_HALF),
            HELIX_SEGMENTS,
        )
    }
}

/// A helix's two ribbons of `segments` points (`0x762C30`): from the height and the angle
/// `(z, angle)`, each point `rise` higher and `turn` on, one flat from `radius − half` to
/// `radius + half`, one upright from `half` above to `half` below, at `(cos, sin)` of the angle.
pub fn helix_ribbons(
    (mut z, mut angle): (f32, f32),
    (rise, turn): (f32, f32),
    (radius, half): (f32, f32),
    segments: u8,
) -> [Ribbon; 2] {
    let mut flat = Vec::with_capacity(usize::from(segments));
    let mut upright = Vec::with_capacity(usize::from(segments));
    for _ in 0..segments {
        let (sin, cos) = angle.sin_cos();
        let at = |radius: f32, height: f32| [cos * radius, sin * radius, height];
        flat.push([at(radius - half, z), at(radius + half, z)]);
        upright.push([at(radius, z + half), at(radius, z - half)]);
        z += rise;
        angle += turn;
    }
    [flat, upright]
}

/// How long the generic system's variants 7 and 8 emit their flames, in seconds (`0x796660`).
pub const DEATH_FLAMES_EMIT: f32 = 1.0;
/// The burning's scorch: its quad's half side in the models' units, how long it holds whole and
/// how fast its alpha falls after, a second (`0x796A44`, `0x7966EF`).
pub const SCORCH_HALF: f32 = 50.0;
pub const SCORCH_HOLDS: f32 = 10.0;
pub const SCORCH_FADES: f32 = 0.5;

/// A ramp of two keys: its first colour, and each key's colour and the entries it is reached
/// over ([`Ramp::new`]).
pub(super) type TwoKeys = ([f32; 4], [([f32; 4], u16); 2]);
/// The ramps of the variants 7's and 8's flames, handed to `0x763F50` at `0x797AE1`: 7's
/// (`0x797434`–`0x797492`, its last key's alpha and count at `0x797955`–`0x79795D`) and 8's
/// (`0x79753F`–`0x79759D`, `0x797ACD`–`0x797AD5`).
const GHOUL_FLAMES_RAMP: TwoKeys = (
    [1.0, 1.0, 1.0, 1.0],
    [([1.0, 0.5, 0.2, 1.0], 60), ([1.0, 0.2, 0.0, 0.0], 196)],
);
const SKELETON_FLAMES_RAMP: TwoKeys = (
    [0.7, 1.0, 1.0, 1.0],
    [([0.5, 0.8, 1.0, 1.0], 60), ([0.3, 0.6, 1.0, 0.0], 196)],
);

/// The flames of the generic system's variant 7 (the fire ghoul's) or 8 (the magic skeletons')
/// (`0x797394`, `0x79749F`; #1262): every 0.003 s for [`DEATH_FLAMES_EMIT`], `PARTICLE_CLOUD01`
/// of a half side of 20, turned at random, shot up at 350 ± 130 (± 15 across) from within 8 of the
/// place, living 0.34 s (−750 a second), added by their alpha: white to orange to a fading red for
/// 7, pale cyan to blue for 8; no light; none for another variant.
pub fn death_flames(variant: u8) -> Option<Fire> {
    let (start, keys) = match variant {
        7 => GHOUL_FLAMES_RAMP,
        8 => SKELETON_FLAMES_RAMP,
        _ => return None,
    };
    let ramp = Ramp::new(start, &keys);
    Some(Fire {
        texture: "particle_cloud01",
        layers: vec![Layer {
            life: -750.0,
            ..Layer::default()
        }],
        blocks: vec![Block {
            size: spread(20.0, 0.0),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            velocity: spread([0.0, 0.0, 350.0], [15.0, 15.0, 130.0]),
            offset: spread([0.0; 3], [8.0, 8.0, 0.0]),
            interval: 0.003,
            ..Block::default()
        }],
        ramps: vec![ramp],
        blends: vec![Blend::Add],
        grid: 1,
        count: GENERIC_PARTICLES,
        light: 0.0,
        tinted: false,
    })
}

/// The scorch's alpha at the system's clock `t`: whole to [`SCORCH_HOLDS`], then falling by
/// [`SCORCH_FADES`] a second; none once it is gone, when the system ends.
pub fn scorch_alpha(t: f32) -> Option<f32> {
    let alpha = if t <= SCORCH_HOLDS {
        1.0
    } else {
        1.0 - SCORCH_FADES * (t - SCORCH_HOLDS)
    };
    (alpha > 0.0).then_some(alpha)
}

/// The scorch's texture by the coin of its making (`0x796150`'s end): `FX_STREAKS02` where
/// `rand()` is even, else `FX_STREAKS01`.
pub fn scorch_texture(even: bool) -> &'static str {
    if even { "fx_streaks02" } else { "fx_streaks01" }
}
