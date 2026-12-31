//! The bursts made once at a start ([`Burst`], [`Stream`]): a creature's burst's colour and cloud
//! ([`burst_colour`], [`burst_cloud`]), and the sparks at a model's vertices
//! ([`vertex_picks_at_most`], [`vertex_sparks`], [`generic_sparks`], [`changeling_sparks`]) with
//! the colour of who rises a level ([`Riser`]) (docs/re/effects.md, "The emission at a figure",
//! "The level-up's sparks").

use super::*;

/// A system that makes its particles once, as it starts, and lives while they do: the classes
/// whose update only ages them (as `cParticleSystem_puzzleSolved_v`'s, `0x76CF20`): its texture,
/// its grid, how it is drawn, its one layer's rates, its ramp, and its particles.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Burst {
    #[serde(with = "statics")]
    pub texture: statics::Name,
    pub grid: u8,
    pub blend: Blend,
    pub layer: Layer,
    pub ramp: Ramp,
    pub particles: Vec<Particle>,
    /// The height in its frame at which its particles bounce, where they do ([`System::update_over`]).
    pub ground: Option<f32>,
    /// The radius of its light while it lives, 0 for none.
    pub light: f32,
    /// Whether the light at it tints it (the draw's flag `0x40`), so that it darkens by night.
    pub tinted: bool,
    /// Whether its draw takes its layer as the trail's too (`0x761B00`'s fourth argument), each
    /// particle drawn again as shrinking copies back along its way ([`spark_trail`]).
    #[serde(default)]
    pub trail: bool,
    /// Particles it emits on from its start, where it does ([`Stream`]).
    pub stream: Option<Stream>,
}

/// A burst's emission from its start (`0x764760` of an interval above 0): its block, for how long
/// it emits, and how many of its particles may live at once.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Stream {
    pub block: Block,
    pub until: f32,
    #[serde(with = "crate::fixed::index")]
    pub count: usize,
}

/// The colour of a creature's burst by its gib set (`0x427160`, `items.pak +0x6F`): 0 red, 1
/// green, 2 black, 3 the bones' brown, 4 a translucent pale blue; another set black, the
/// original's colour of a type that is no creature, where the original gives a set past 4 the
/// red of 0, a set that no creature has.
pub fn burst_colour(set: u8) -> u32 {
    match set {
        0 => 0xFFAA_0000,
        1 => 0xFF00_AA00,
        2 => 0xFF11_1111,
        3 => 0xFF73_5623,
        4 => 0x80AB_BECD,
        _ => 0xFF00_0000,
    }
}

/// The cloud of a creature's burst (809, `FX_CLOUD`, `cParticleSystem_cloud`, its start
/// `0x784220` and update `0x783F70`; #1264), in the colour `colour` (the FX event's `+0x38`, the
/// set's): for 1 s, a particle every 0.02 s (the `DETAILLEVEL` 2's; 1.5 and 2.2 times that below),
/// up to 100, within (10, 10, 25) of 50 over the place, of a velocity of ± 2 along each axis, a
/// buoyancy of 40 (they sink), a size of 10 ± 4 that grows by 20 a second and an angle of π ± π,
/// living 1.275 s (−200); `PARTICLE_CLOUD01` laid over the frame by its alpha and turned, of the
/// colour at the alpha of its life, tinted by the light at it (the flags `0x46`).
pub fn burst_cloud(colour: u32) -> Burst {
    let [_, r, g, b] = colour.to_be_bytes().map(|c| f32::from(c) / 255.0);
    Burst {
        texture: "PARTICLE_CLOUD01",
        grid: 1,
        blend: Blend::Over,
        layer: Layer {
            life: -200.0,
            size: 20.0,
            ..Layer::default()
        },
        ramp: Ramp::new([r, g, b, 1.0], &[([r, g, b, 0.0], 256)]),
        particles: Vec::new(),
        ground: None,
        light: 0.0,
        tinted: true,
        trail: false,
        stream: Some(Stream {
            block: Block {
                buoyancy: spread(40.0, 0.0),
                size: spread(10.0, 4.0),
                angle: spread(std::f32::consts::PI, std::f32::consts::PI),
                velocity: spread([0.0; 3], [2.0, 2.0, 2.0]),
                offset: spread([0.0, 0.0, 50.0], [10.0, 10.0, 25.0]),
                interval: 0.02,
                ..Block::default()
            },
            until: 1.0,
            count: 100,
        }),
    }
}

/// The colours of a follower's level-up's sparks, a darker gold, and another creature's, a red
/// (`addExperience`'s pick, `0x57F523` to `0x57F544`; [`Riser::colour`]).
const FOLLOWER_RISES: u32 = 0xFFC0_9517;
const CREATURE_RISES: u32 = 0xFFC0_2020;

/// Who rises a level, which picks the colour of the generic system's variant 2 that
/// `addExperience` makes at it once the level's setter has run (`0x57E160`, `0x57F4F2` to
/// `0x57F59E`; docs/re/fight.md, "The hero's levels").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Riser {
    /// A player's hero, an id of 16 or below.
    Hero,
    /// A creature whose master (`+0x251`) is a player, 1 to 16: a follower; one let go is a
    /// creature (docs/decisions/fight.md, "A let-go follower's level-up sparks").
    Follower,
    /// Another creature, an id above 16.
    Creature,
}

impl Riser {
    /// Who rises: a creature that follows a player (`follows`) a follower, whose master the
    /// original tests first, else a hero (`hero`) or another creature.
    pub fn of(hero: bool, follows: bool) -> Self {
        if follows {
            Self::Follower
        } else if hero {
            Self::Hero
        } else {
            Self::Creature
        }
    }

    /// The colour of its level-up's sparks: a hero's the gold of a statue's power-up
    /// ([`STATUE_COLOUR`]), a follower's [`FOLLOWER_RISES`], another creature's
    /// [`CREATURE_RISES`].
    pub fn colour(self) -> u32 {
        match self {
            Self::Hero => STATUE_COLOUR,
            Self::Follower => FOLLOWER_RISES,
            Self::Creature => CREATURE_RISES,
        }
    }
}

/// The vertices of a model whose meshes hold `counts` vertices each that a burst of at most `most`
/// at its vertices takes (`0x767FB0`), each a mesh's index and its vertex's: `N`, the least of
/// `most` and all its vertices `V`, every `⌊V/N⌋`th vertex of each mesh from its first in turn,
/// until `N`.
pub fn vertex_picks_at_most(counts: &[usize], most: usize) -> Vec<(usize, usize)> {
    let total: usize = counts.iter().sum();
    let wanted = total.min(most);
    if wanted == 0 {
        return Vec::new();
    }
    let step = (total / wanted).max(1);
    counts
        .iter()
        .enumerate()
        .flat_map(|(mesh, &count)| (0..count).step_by(step).map(move |vertex| (mesh, vertex)))
        .take(wanted)
        .collect()
}

/// The changeling's sparks' colour, (128, 255, 128) (`0x795E20`'s corners).
pub const CHANGELING_GREEN: u32 = 0xFF80_FF80;

/// The Wood Elf's changeling's sparks (845, `cParticleSystem_changeling`, its start `0x795E20`,
/// run `0x795BC0` and draw `0x795C00`; #1092): one at each of the points `points` of the
/// creature's model in the system's frame ([`vertex_picks_at_most`]), of a size of 5 ± 2 that falls by 2
/// a second, never ageing otherwise; at the change falling at a buoyancy of 150 ± 30 and moving at
/// ± (3, 3, 0), bouncing at the ground of the system's frame (0) without loss, and at the change
/// back (`back`) rising at 150 ± 30; `PARTICLE_SPARK06` added whole in its green; no light. The
/// system ends with its last spark, within 3.5 s.
pub fn changeling_sparks(points: &[[f32; 3]], back: bool, dice: &mut impl Dice) -> Burst {
    let [a, r, g, b] = CHANGELING_GREEN.to_be_bytes().map(|c| f32::from(c) / 255.0);
    let block = Block {
        buoyancy: spread(if back { -150.0 } else { 150.0 }, 30.0),
        size: spread(5.0, 2.0),
        velocity: spread([0.0; 3], if back { [0.0; 3] } else { [3.0, 3.0, 0.0] }),
        ..Block::default()
    };
    let particles = points
        .iter()
        .take(GENERIC_PARTICLES)
        .map(|&place| Particle {
            place,
            velocity: spread_3(block.velocity, dice),
            buoyancy: spread_f32(block.buoyancy, dice),
            size: spread_f32(block.size, dice),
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
            size: -2.0,
            ..Layer::default()
        },
        ramp: Ramp::new([r, g, b, a], &[([r, g, b, a], 256)]),
        particles,
        ground: Some(0.0),
        light: 0.0,
        tinted: false,
        trail: false,
        stream: None,
    }
}

/// The sparks of the generic system's variant 2 in the colour `colour` (`0x796E10`'s case 2;
/// #2211): one at each of the points `points` of a model in the system's frame
/// ([`vertex_picks_at_most`]), an item's that leaves the Seraphim's hands or a creature's that rises a
/// level ([`Riser`]), of a size of 7 ± 3 that falls by 5 a second, still, never ageing; each
/// `PARTICLE_SPARK06` added in the colour by its alpha ([`Blend::Add`]), whole for the callers'
/// opaque colours as the original's flags `0x11` add it; no light. The system ends with its last
/// spark, within 2 s.
pub fn vertex_sparks(points: &[[f32; 3]], colour: u32, dice: &mut impl Dice) -> Burst {
    let [a, r, g, b] = colour.to_be_bytes().map(|c| f32::from(c) / 255.0);
    let size = spread(7.0, 3.0);
    let particles = points
        .iter()
        .take(GENERIC_PARTICLES)
        .map(|&place| Particle {
            place,
            velocity: [0.0; 3],
            buoyancy: 0.0,
            size: spread_f32(size, dice),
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
            size: -5.0,
            ..Layer::default()
        },
        ramp: Ramp::new([r, g, b, a], &[([r, g, b, a], 256)]),
        particles,
        ground: None,
        light: 0.0,
        tinted: false,
        trail: false,
        stream: None,
    }
}

/// The sparks of the generic system's variant 0 in the colour `colour` (`0x796E86`; #1262): one
/// at each of the points `points` of a body in the system's frame, at most [`GENERIC_PARTICLES`]
/// (the original's every `⌊V/500⌋`th vertex of its model, the game's points; of a model of fewer
/// vertices one at each, `0x767FB0`, #4149), each of a buoyancy of 150 ± 30, a size of 5 ± 2 that
/// falls by 2 a second, a velocity of ± (3, 3, 0), never ageing otherwise, bouncing at the ground
/// of the system's frame (0); `PARTICLE_SPARK06` added in the colour by its alpha
/// ([`Blend::Add`]), whole for the callers' opaque colours as the original's flags `0x11` add it;
/// a light of 100 while they live.
pub fn generic_sparks(points: &[[f32; 3]], colour: u32, dice: &mut impl Dice) -> Burst {
    let [a, r, g, b] = colour.to_be_bytes().map(|c| f32::from(c) / 255.0);
    let block = Block {
        buoyancy: spread(150.0, 30.0),
        size: spread(5.0, 2.0),
        velocity: spread([0.0; 3], [3.0, 3.0, 0.0]),
        ..Block::default()
    };
    let particles = points
        .iter()
        .take(GENERIC_PARTICLES)
        .map(|&place| Particle {
            place,
            velocity: spread_3(block.velocity, dice),
            buoyancy: spread_f32(block.buoyancy, dice),
            size: spread_f32(block.size, dice),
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
            size: -2.0,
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
