//! The archers' arrows (docs/re/fight.md, "The archers"): a shot's arrow (`cArrow3D`, type 3070)
//! flies straight from its shooter's left hand toward its target's point at 600 a second for
//! 1.5 s (`0x5BB010`), ends on a cell that may not be walked on, but the ground's nibble 2, or at
//! the ground (`0x5BAA60`), and in each frame hits its target, or the first creature, nearer the
//! part of its way it flew than the sum of the two types' sizes (`0x5FFC70`, `0x6226B0`), when
//! that creature may be hit (`0x548F60`); after a hit it sticks in a creature of a size above 20
//! for 5 s, but not in the local player's hero (`0x5BAB40`).
//! Here too are a shot's count of arrows and their fan (the multi-shot's, the bow arts'), the
//! Wood Elf's special arrows (their types, her homing blades, her club arrow's knock), the
//! `Hardhit`'s ray with a bow, the arrows that pass through what they hit, a creature's deflection
//! of an arrow, and the element that an arrow or a weapon in hand shows ([`Element`]).
//! The arrows fly in the effects' frame ([`Frame`]): their speed, their reach, their fans' turns,
//! the ray's steps and the blades' turns are the frame's, their points and their hits the world's.
//! `opensacred-game` (`arrows`) makes the arrows, draws them, finds the creatures near them and
//! sends the hits; this module is the rules alone, over points of the ground ([`Spot`]) and
//! heights.

use crate::minds::Spot;

/// How fast an arrow flies, in the effects' frame's units a second (`+0x200`, [`Frame`]), and how
/// long, in seconds (`+0x234`): at most 900 of the frame from the hand.
pub const SPEED: f32 = 600.0;
pub const LIFE: f32 = 1.5;
/// The size of a type whose `items.pak +0x14` is 0, as the arrows' and the heroes' are
/// (`0x428CE0`).
pub const SIZE: f32 = 50.0;
/// The effect of the multi-shot (`0x15`): a shot of any shooter with it looses as many arrows as
/// its whole value (`+0x25D`, 1 to 20).
pub const MULTI_SHOT: u32 = 0x15;
/// The most arrows of a shot (`+0x25D`).
const MOST_ARROWS: u32 = 20;
/// How far each arrow of a shot after the first turns from the first, to either side in turn,
/// in radians (`⌈i/2⌉ · 0.05`), and a special arrow's of the Wood Elf (`⌈i/2⌉ · 0.15`).
const FAN: f32 = 0.05;
const SPECIAL_FAN: f32 = 0.15;

/// The type of a plain shot's arrow (`ARROW_LONG.GRN`).
pub const ARROW: u32 = 3070;
/// The type of the `Rundum`'s arrows with a bow (`TYPE_WEAPON_ARROW_MULTI`).
pub const MULTI_ARROW: u32 = 3069;
/// The type of the `Hardhit`'s ray with a bow (`TYPE_WEAPON_ARROW_HARD`, #2275).
pub const HARD_ARROW: u32 = 3068;
/// The type of the `Attacke`'s arrows with a bow (`TYPE_WEAPON_ARROW_ZEAL`, #2275).
pub const ZEAL_ARROW: u32 = 3079;
/// How far the `Attacke`'s arrows with a bow turn from the first, to either side in turn, in
/// radians (`⌈i/2⌉ · 0.01`, `0x4DCB80`).
const ZEAL_FAN: f32 = 0.01;

/// The `Hardhit`'s ray with a bow (`0x4DCB80` at its case `0x3E`, #2275): from the shooter's
/// left hand along the ground toward its target, a step of 40 of the frame at a time while the point's cell may
/// be walked on or its ground's nibble is 2, which the arrows fly over (`0x636A60`, which takes
/// `0x636C10` or that nibble), at most 25, each step laying the object 887 (`FX_HARDHIT_BOW`); its
/// arrow stands at the hand for 1 s (`0x5BD2D0`: its speed 0, `+0x234` 1.0) and tests the whole
/// ray for its hits at each frame (`0x5BB010`, `+0x244` its length).
pub const RAY_STEP: f32 = 40.0;
pub const RAY_STEPS: u32 = 25;
pub const RAY_LIFE: f32 = 1.0;

/// The `Hardhit`'s ray's points from `from` toward `toward` on the ground, [`RAY_STEP`] of
/// `frame` apart: the first [`RAY_STEPS`] at most, each while `walkable` lets its cell be walked
/// or flown over; and the ray's length, their count times the step, in world units (`0x4DCB80`).
/// With no way to its target every point is `from`.
pub fn ray(
    from: Spot,
    toward: Spot,
    walkable: impl Fn(Spot) -> bool,
    frame: Frame,
) -> (Vec<Spot>, f32) {
    let step = frame.along(Point::new(toward - from, 0.0), RAY_STEP).ground;
    let mut points = Vec::new();
    let mut at = from;
    while points.len() < usize::try_from(RAY_STEPS).unwrap_or(usize::MAX) && walkable(at) {
        points.push(at);
        at = at + step;
    }
    let length = f32::from(u16::try_from(points.len()).unwrap_or(u16::MAX)) * step.length();
    (points, length)
}

/// The type of the arrows that a shot of the combat art `art` makes (`0x4DCB80`, the byte
/// `+0x18E` the art less 1000): the Wood Elf's special arrows 1004, 1006, 1007 and 1008 the
/// types 3078, 3074, 3075 and 3077 (`ARROW_EXPLOSION.GRN`, `ARROW_SPIDER.GRN`,
/// `ARROW_LONG.GRN`, `ARROW_BLADE.GRN`), the `Rundum` with a bow (1061) the type 3069
/// (`TYPE_WEAPON_ARROW_MULTI`, #2238), the `Hardhit` and the `Attacke` with a bow (1062, 1063)
/// the types 3068 and 3079 ([`HARD_ARROW`], [`ZEAL_ARROW`], #2275), any other shot [`ARROW`].
pub fn projectile(art: Option<u16>) -> u32 {
    match art {
        Some(1061) => MULTI_ARROW,
        Some(1062) => HARD_ARROW,
        Some(1063) => ZEAL_ARROW,
        Some(1004) => 3078,
        Some(1006) => SPIDER_ARROW,
        Some(1007) => 3075,
        Some(1008) => 3077,
        _ => ARROW,
    }
}

/// The arrows of a shot of `art`'s `count` arrows (`+0x261`, 1 for a plain shot) of a hero with
/// the multi-shot's whole value `whole` (`+0x25D`): their product, 1 to 20.
pub fn volley_of(count: u32, whole: Option<i32>) -> u32 {
    (count.max(1) * volley(whole)).clamp(1, MOST_ARROWS)
}

/// The arrows of a shot of a shooter with the multi-shot's whole value `whole` (`+0x25D`): that
/// many, 1 to 20, 1 without it.
pub fn volley(whole: Option<i32>) -> u32 {
    whole
        .and_then(|whole| u32::try_from(whole).ok())
        .map_or(1, |whole| whole.clamp(1, MOST_ARROWS))
}

/// How far the `i`-th arrow of a shot turns in the plane from the first's line (`0x4DD90E`):
/// `⌈i/2⌉ · 0.05` radians, to one side for an odd `i` and to the other for an even.
pub fn fanned(i: u32) -> f32 {
    fanned_by(i, FAN)
}

/// How far the `i`-th arrow of a shot of `count` arrows of the combat art `art` turns from the
/// first's line (`0x4DCB80`): by `⌈i/2⌉ · 0.15` radians for the Wood Elf's 1004, 1006 and 1007,
/// by `⌈i/2⌉ · 2π/count` for her 1008, round the circle, by `⌈i/2⌉ · 0.01` for the `Attacke`
/// with a bow (1063), as [`fanned`] for any other.
pub fn fanned_for(i: u32, count: u32, art: Option<u16>) -> f32 {
    match art {
        Some(1004 | 1006 | 1007) => fanned_by(i, SPECIAL_FAN),
        Some(1063) => fanned_by(i, ZEAL_FAN),
        Some(1008) => {
            let count = f32::from(u16::try_from(count.max(1)).unwrap_or(u16::MAX));
            fanned_by(i, std::f32::consts::TAU / count)
        }
        _ => fanned(i),
    }
}

fn fanned_by(i: u32, fan: f32) -> f32 {
    let step = f32::from(u16::try_from(i.div_ceil(2)).unwrap_or(u16::MAX)) * fan;
    if i % 2 == 1 { step } else { -step }
}

/// How fast the Wood Elf's blades 1008 fly (type 3077, `0x5BD2D0`: two thirds of [`SPEED`]),
/// and how fast they turn toward their target, in radians a second (`0x5BB010`: by at most
/// 5 times the frame's time).
pub const HOMING_SPEED: f32 = 400.0;
pub const HOMING_TURN: f32 = 5.0;
/// How often a blade strikes, in seconds (`+0x240`), and how far from the creature it struck it
/// takes its next target (`0x600570`: a squared distance below 100,000).
pub const BLADE_STRIKES_EVERY: f32 = 0.5;
pub const BLADE_NEXT_WITHIN: f32 = 316.227_77;

/// The next target of a blade that struck `current` at `struck` (`0x600570`): the nearest of its
/// shooter's foes `foes`, each at its point, other than it within [`BLADE_NEXT_WITHIN`] of that
/// point, else `current`.
pub fn blade_next<T: Copy + PartialEq>(
    current: T,
    struck: Spot,
    foes: impl IntoIterator<Item = (T, Spot)>,
) -> T {
    foes.into_iter()
        .filter(|&(foe, _)| foe != current)
        .map(|(foe, at)| (foe, (at - struck).length()))
        .filter(|&(_, distance)| distance < BLADE_NEXT_WITHIN)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(current, |(foe, _)| foe)
}

/// Whether the Wood Elf's club arrow 1007 at the level in play `level` knocks back the creature
/// of the level `target` that it hits, shot by a hero of the level `hero` (`0x5BB010`): below
/// `0.4·hero + 5·level`, and of a type that a kick may move (`arts::knockback_chance` above 0,
/// with no roll; not here).
pub fn club_knocks(target: u32, hero: u32, level: u32) -> bool {
    let bound = f64::from(hero).mul_add(0.4, f64::from(5 * level));
    f64::from(target) < bound
}

/// The effect by which a creature, the hero or any other, turns arrows aside (`0x19`, `0x561090`).
pub const DEFLECTION: u32 = 0x19;

/// The chance that a creature with the effect [`DEFLECTION`] keyed by `art`, of the level `level`
/// (its entry's first word at `+0x08`), turns an arrow of a shooter of the level `shooter` aside
/// (`0x561090`): `c / (L + 9 + c)`, `c = (5·level + 9)·k`, `k` 2 for the effect of the spell 22
/// and 1 for the others, at most 1; a roll of `rand() / 32767` not above it turns the arrow.
pub fn deflection_chance(level: u16, art: u32, shooter: u32) -> f32 {
    let k = if art == 0x16 { 2.0 } else { 1.0 };
    let c = (f32::from(level) * 5.0 + 9.0) * k;
    let shooter = f32::from(u16::try_from(shooter).unwrap_or(u16::MAX));
    (c / (shooter + 9.0 + c)).min(1.0)
}

/// One in how many arrows that the fire skin ends it throws off in an arc
/// (`0x56162E`–`0x5617EF`, `rand() % 5`).
pub const FIRE_SKIN_THROWS_ONE_IN: u32 = 5;

/// Whether an arrow that the effect [`DEFLECTION`] keyed by `art` ends is thrown off in an arc
/// toward its shooter by a `roll` of `0..FIRE_SKIN_THROWS_ONE_IN` (the object 877 of the variant
/// 1, `0x561751`; docs/re/effects.md, "The fire skin's arrow"): the fire skin's alone, on a roll
/// of 0.
pub fn thrown_off(art: u32, roll: u32) -> bool {
    art == u32::from(crate::spells::FIRE_SKIN) && roll == 0
}

/// What becomes of an arrow that the effect [`DEFLECTION`] keyed by `art` turns aside
/// (`0x561090`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deflected {
    /// Sent back at its shooter, the hero its shooter now, its hits of the effect's value: the
    /// Dark Elf's arrowproof 1045 (`0x415`).
    Back,
    /// Sent off in a direction at random in the plane, the hero its shooter now: the spell 28.
    Away,
    /// Destroyed: the spells 22, 24 and 30.
    Gone,
    /// Neither hits nor is changed, flying on: the others.
    Passes,
}

/// What becomes of an arrow that the effect [`DEFLECTION`] keyed by `art` turns aside.
pub fn deflected(art: u32) -> Deflected {
    match art {
        0x415 => Deflected::Back,
        0x1C => Deflected::Away,
        0x16 | 0x18 | 0x1E => Deflected::Gone,
        _ => Deflected::Passes,
    }
}

/// The `Creature.pak` class of the ghosts, which the arrows pass through (`0x426BC0`).
pub const GHOST: u8 = 11;
/// How long an arrow that passes through what it hits waits before it may hit again, in seconds
/// (`+0x240`, `0x5BB010`).
pub const PASSES_EVERY: f32 = 0.5;

/// Whether an arrow of the type `projectile` passes through the creature it hits rather than
/// ending there (`0x5BB010`): the plain arrow 3070 and the bow arts' 3069 and 3079 pass through a
/// ghost ([`GHOST`], `ghost`) and through anything where their shooter's flag of set 63 holds
/// (`pierces`, the stats' `+0x148` bit `0x10000000`, `0x5BBD87`), hitting again at most every
/// [`PASSES_EVERY`]; the others end at their hit.
pub fn passes(projectile: u32, ghost: bool, pierces: bool) -> bool {
    matches!(projectile, ARROW | MULTI_ARROW | ZEAL_ARROW) && (ghost || pierces)
}

/// How long an arrow stays stuck in a creature after its hit, in seconds, and the size above
/// which a creature takes it (`0x5BAB40`).
pub const STICKS_FOR: f32 = 5.0;
const STICKS_ABOVE: f32 = 20.0;

/// A type's size for the arrows' hits: its `items.pak +0x14`, 50 for 0 (`0x428CE0`).
pub fn size(word: u32) -> f32 {
    match u16::try_from(word) {
        Ok(0) | Err(_) => SIZE,
        Ok(size) => f32::from(size),
    }
}

/// A point of the world: its point of the ground and its height, in world units.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Point {
    pub ground: Spot,
    pub height: f32,
}

impl Point {
    pub const fn new(ground: Spot, height: f32) -> Self {
        Self { ground, height }
    }

    /// The point `seconds` on along `velocity`, a velocity a second.
    fn on(self, velocity: Self, seconds: f32) -> Self {
        Self::new(
            self.ground + velocity.ground * seconds,
            self.height + velocity.height * seconds,
        )
    }
}

/// The effects' frame (the models'), in which the arrows fly (`0x5BB010`, `0x5BAA60` by
/// `0x623AD0`; docs/re/fight.md, "The archers"): the world's vectors of its three units, the first
/// two on the ground and square to each other, the third up. A frame's straight flight is a
/// straight one in the world, so that an arrow keeps its point and its velocity in the world while
/// its speed and its turns are the frame's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub across: Spot,
    pub down: Spot,
    pub up: f32,
}

impl Frame {
    /// The world's own units, a unit of the frame a world unit along each axis.
    pub const WORLD: Self = Self {
        across: Spot::new(1.0, 0.0),
        down: Spot::new(0.0, 1.0),
        up: 1.0,
    };

    /// The world's vector of the frame's `[x, y, z]`.
    pub fn world(self, [x, y, z]: [f32; 3]) -> Point {
        Point::new(self.across * x + self.down * y, self.up * z)
    }

    /// The frame's `[x, y, z]` of the world's vector `v`, [`Frame::world`]'s inverse.
    pub fn frame(self, v: Point) -> [f32; 3] {
        let along = |axis: Spot| {
            let square = axis.x * axis.x + axis.y * axis.y;
            if square > 0.0 {
                (v.ground.x * axis.x + v.ground.y * axis.y) / square
            } else {
                0.0
            }
        };
        let up = v.height / self.up;
        [
            along(self.across),
            along(self.down),
            if up.is_finite() { up } else { 0.0 },
        ]
    }

    /// The world's velocity of `speed` units of the frame a second along the world's way `way`,
    /// none for no way.
    fn along(self, way: Point, speed: f32) -> Point {
        let [x, y, z] = self.frame(way);
        let length = (x * x + y * y + z * z).sqrt();
        if length >= 1e-7 {
            self.world([x, y, z].map(|v| v * (speed / length)))
        } else {
            Point::default()
        }
    }

    /// The length in the frame of the world's vector `v`.
    fn length(self, v: Point) -> f32 {
        let [x, y, z] = self.frame(v);
        (x * x + y * y + z * z).sqrt()
    }
}

/// An arrow in flight (`cArrow3D`, `0x5BB010`): where it is, its velocity a second, fixed at its
/// start in three dimensions without gravity, how long it still flies, and a ray's length, along
/// which a ray tests its hits standing ([`Arrow::ray`]); all in world units.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Arrow {
    at: Point,
    velocity: Point,
    left: f32,
    reach: Option<f32>,
}

impl Arrow {
    /// An arrow from `from` toward `toward`, straight at 600 of `frame` a second for 1.5 s
    /// (`0x4EB700`); it leads no moving target. One aimed at its own point stands where it is.
    pub fn new(from: Point, toward: Point, frame: Frame) -> Self {
        Self {
            at: from,
            velocity: frame.along(
                Point::new(toward.ground - from.ground, toward.height - from.height),
                SPEED,
            ),
            left: LIFE,
            reach: None,
        }
    }

    /// The `Hardhit`'s ray with a bow from `from` toward `toward`, of the length `length` (the
    /// type 3068, `0x5BD2D0`): it stands where it is for [`RAY_LIFE`], pointing along its way,
    /// and tests its hits along the whole of it at each frame (`+0x244`, `0x5BB010`).
    pub fn ray(from: Point, toward: Point, length: f32) -> Self {
        Self {
            at: from,
            velocity: along(
                toward.ground - from.ground,
                toward.height - from.height,
                1.0,
            ),
            left: RAY_LIFE,
            reach: Some(length),
        }
    }

    /// A blade of the Wood Elf's 1008 from `from` toward `toward`, at [`HOMING_SPEED`] of `frame`
    /// for `seconds` (`0x5BD2D0`), which [`Arrow::home`] turns toward its target.
    pub fn homing(from: Point, toward: Point, seconds: f32, frame: Frame) -> Self {
        Self {
            at: from,
            velocity: frame.along(
                Point::new(toward.ground - from.ground, toward.height - from.height),
                HOMING_SPEED,
            ),
            left: seconds,
            reach: None,
        }
    }

    /// A homing arrow's turn in a frame of `dt` seconds before its flight (`0x5BB010`, `+0x1E4`
    /// bit `0x10`): its direction turned toward `toward` by at most [`HOMING_TURN`] times `dt`
    /// radians of `frame`, its speed there kept; then, where its next point's cell may not be
    /// walked on (`walkable`), its velocity turned back, and else, where that point would lie at
    /// or below the ground (`ground`), its rise.
    pub fn home(
        &mut self,
        dt: f32,
        toward: Point,
        walkable: impl FnOnce(Point) -> bool,
        ground: impl FnOnce(Point) -> Option<f32>,
        frame: Frame,
    ) {
        let speed = frame.length(self.velocity);
        if speed < 1e-7 {
            return;
        }
        let [vx, vy, vz] = frame.frame(self.velocity).map(|v| v / speed);
        let way = Point::new(
            toward.ground - self.at.ground,
            toward.height - self.at.height,
        );
        let [tx, ty, tz] = {
            let to = frame.frame(way);
            let length = (to[0] * to[0] + to[1] * to[1] + to[2] * to[2]).sqrt();
            if length >= 1e-7 {
                to.map(|v| v / length)
            } else {
                [0.0; 3]
            }
        };
        let dot = (vx * tx + vy * ty + vz * tz).clamp(-1.0, 1.0);
        let angle = dot.acos();
        if angle > 0.001 {
            // The part of the way toward it square to its flight, the plane it turns in.
            let [ux, uy, uz] = [tx - dot * vx, ty - dot * vy, tz - dot * vz];
            let length = (ux * ux + uy * uy + uz * uz).sqrt();
            if length >= 1e-7 {
                let (sin, cos) = angle.min(HOMING_TURN * dt).sin_cos();
                let turned = |v: f32, u: f32| (v * cos + u / length * sin) * speed;
                self.velocity = frame.world([turned(vx, ux), turned(vy, uy), turned(vz, uz)]);
            }
        }
        let next = self.at.on(self.velocity, dt);
        if !walkable(next) {
            self.velocity = Point::new(self.velocity.ground * -1.0, -self.velocity.height);
        } else if ground(next).is_some_and(|ground| next.height <= ground) {
            self.velocity.height = -self.velocity.height;
        }
    }

    /// Where it is.
    pub fn at(&self) -> Point {
        self.at
    }

    /// Its velocity a second, the way it points.
    pub fn velocity(&self) -> Point {
        self.velocity
    }

    /// The arrow turned about the vertical by `angle` radians in `frame`'s plane, its speed and its
    /// rise there kept (`0x4DCB80`'s fans).
    pub fn turned_by(mut self, angle: f32, frame: Frame) -> Self {
        let (sin, cos) = angle.sin_cos();
        let [x, y, z] = frame.frame(self.velocity);
        self.velocity = frame.world([x * cos - y * sin, x * sin + y * cos, z]);
        self
    }

    /// The arrow turned where it is along the world's `direction` at [`SPEED`] of `frame`, its
    /// time going on (`0x561090`).
    pub fn turn(&mut self, direction: Point, frame: Frame) {
        self.velocity = frame.along(direction, SPEED);
    }

    /// Its flight in a frame of `dt` seconds (`0x5BB010`): none once its time is out, when it is
    /// destroyed; else its time runs down and its next point lies `dt` seconds on, where it goes
    /// when `open` lets it fly there ([`open`], `0x5BAA60`), and else its time ends where it is.
    /// The part of its way it flew, from its last point to its next, on which its hits are
    /// tested ([`picks`]) whether or not it got there.
    /// A ray stands, its way the whole ray.
    pub fn fly(&mut self, dt: f32, open: impl FnOnce(Point) -> bool) -> Option<(Spot, Spot)> {
        if self.left <= 0.0 {
            return None;
        }
        self.left -= dt;
        if let Some(reach) = self.reach {
            return Some((
                self.at.ground,
                self.at.ground + self.velocity.ground * reach,
            ));
        }
        let next = self.at.on(self.velocity, dt);
        let from = self.at.ground;
        if open(next) {
            self.at = next;
        } else {
            self.left = 0.0;
        }
        Some((from, next.ground))
    }
}

/// The velocity of `speed` along the ground's `ground` and the rise `up`, none for no way.
fn along(ground: Spot, up: f32, speed: f32) -> Point {
    let length = (ground.length().powi(2) + up * up).sqrt();
    if length >= 1e-7 {
        Point::new(ground * (speed / length), up * (speed / length))
    } else {
        Point::default()
    }
}

/// Whether an arrow may fly to a point (`0x5BAA60`): its cell may be walked on (`walkable`,
/// `0x636C10`), or is of the ground's nibble 2 (`flown_over`, the ponds, the fences and the
/// walls), which it flies over; and it lies above the ground's height there (`ground`,
/// `0x636520`), which is none outside the world. The statics do not stop it.
pub fn open(walkable: bool, flown_over: bool, height: f32, ground: Option<f32>) -> bool {
    (walkable || flown_over) && ground.is_some_and(|ground| height > ground)
}

/// The distance in the plane of `point` from the part of a way from `from` to `to` (`0x6226B0`).
pub(crate) fn from_way(from: Spot, to: Spot, point: Spot) -> f32 {
    let way = to - from;
    let length = way.x * way.x + way.y * way.y;
    let along = if length > 0.0 {
        let to_point = point - from;
        ((to_point.x * way.x + to_point.y * way.y) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (point - (from + way * along)).length()
}

/// The creature that an arrow of size `size`, flying from `from` to `to` in a frame, comes on
/// (`0x5FFC70`, `0x6226B0`): of the creatures `near`, each with its point of the ground and its
/// size, those whose point lies nearer that part of its way, in the plane, than the sum of the two
/// sizes; of them its `target` when it is one, else the first; the height is not tested. The
/// arrow hits it only when it may be hit, alive and hostile to the shooter (`0x548F60`); any
/// other lets it fly on.
pub fn picks<T: Copy + PartialEq>(
    (from, to): (Spot, Spot),
    size: f32,
    near: impl IntoIterator<Item = (T, Spot, f32)>,
    target: T,
) -> Option<T> {
    let mut first = None;
    for (creature, at, its) in near {
        if from_way(from, to, at) >= size + its {
            continue;
        }
        if creature == target {
            return Some(creature);
        }
        first = first.or(Some(creature));
    }
    first
}

/// Whether an arrow's way finds `creature` among those near it ([`picks`]): any but its
/// `shooter`, and its shooter too where that is its `target`, the creature that turned it aside
/// and so took it over, its target kept (`+0x204`, `0x561090`; docs/re/fight.md, "The archers").
/// So an arrow sent back strikes nothing while its sender lies within its reach, its sender no
/// foe of its own.
pub fn meets<T: PartialEq>(creature: T, shooter: T, target: T) -> bool {
    creature != shooter || creature == target
}

/// Whether a stopped arrow sticks into the creature it hit (`0x5BAB40`): one of a size above 20,
/// but not the local player's hero (`hero`).
pub fn sticks(size: f32, hero: bool) -> bool {
    !hero && size > STICKS_ABOVE
}

/// The type of the Wood Elf's spider arrow 1006 ([`projectile`]).
const SPIDER_ARROW: u32 = 3074;

/// Whether an arrow of the special art `art`, none for a plain one, stops at its hit and sticks
/// there ([`sticks`]): one that passes through flies on (`passes`), as a homing blade does to its
/// next (`homes`), but the spider arrow 1006, which stops at its first hit whatever it would pass;
/// of those that stop, the plain arrow, the `Rundum`'s and the `Attacke`'s with a bow and the
/// spider arrow alone stick (`0x5BB010`'s cases `0xBFD`, `0xBFE`, `0xC02` and `0xC07` call
/// `0x5BAB40`), and the `Hardhit`'s ray, the club arrow and the explosive arrow stick nowhere (the
/// cases `0xBFC`, `0xC03` and `0xC06`).
pub fn stuck(art: Option<u16>, (passes, homes): (bool, bool), size: f32, hero: bool) -> bool {
    let kind = projectile(art);
    let stops = kind == SPIDER_ARROW || !(passes || homes);
    stops && matches!(kind, ARROW | MULTI_ARROW | SPIDER_ARROW | ZEAL_ARROW) && sticks(size, hero)
}

/// Whether an arrow's hit sets its target's head burning: a burning arrow's of `element`
/// (`0x5BCCF4`), whoever shot it, as every arrow of a game of one player is the local player's
/// (`0x4DD3A4`, `0x4DF718`).
pub fn burns_head(element: Option<Element>) -> bool {
    element == Some(Element::Fire)
}

/// How far back along its flight from the point where its ray met the creature's model a stuck
/// arrow is kept (the float at `0x890CA0`; docs/re/effects.md, "The arrows' elements", #3978).
pub const STUCK_BACK: f32 = 8.5;

/// How far along the ray from `origin` along `direction` it meets the triangle `triangle`, from
/// either side, at a distance of 0 or more (`GrannyLockSequenceForRayIntersection`'s triangle
/// test, `0x1003AE70` of `granny.dll`); none where it misses it or runs along its plane.
pub fn ray_meets(origin: [f32; 3], direction: [f32; 3], [a, b, c]: [[f32; 3]; 3]) -> Option<f32> {
    let sub = |p: [f32; 3], q: [f32; 3]| [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
    let dot = |p: [f32; 3], q: [f32; 3]| p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
    let cross = |p: [f32; 3], q: [f32; 3]| {
        [
            p[1] * q[2] - p[2] * q[1],
            p[2] * q[0] - p[0] * q[2],
            p[0] * q[1] - p[1] * q[0],
        ]
    };
    let (ab, ac) = (sub(b, a), sub(c, a));
    let h = cross(direction, ac);
    let det = dot(ab, h);
    if det == 0.0 {
        return None;
    }
    let s = sub(origin, a);
    let u = dot(s, h) / det;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = cross(s, ab);
    let v = dot(direction, q) / det;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = dot(ac, q) / det;
    (t >= 0.0).then_some(t)
}

/// Where a stopped arrow at `origin` flying along the unit `direction` sticks into the creature of
/// the posed triangles `triangles` (`0x5BAB40`, #3978): its ray's nearest meeting with them, then
/// [`STUCK_BACK`] back along its flight; none where its ray meets none, and it does not stick.
pub fn stuck_at(
    origin: [f32; 3],
    direction: [f32; 3],
    triangles: impl IntoIterator<Item = [[f32; 3]; 3]>,
) -> Option<[f32; 3]> {
    let t = triangles
        .into_iter()
        .filter_map(|triangle| ray_meets(origin, direction, triangle))
        .min_by(f32::total_cmp)?;
    let along = t - STUCK_BACK;
    Some([
        origin[0] + direction[0] * along,
        origin[1] + direction[1] * along,
        origin[2] + direction[2] * along,
    ])
}

/// The element that an arrow shows of its shooter's weapon (`+0x248`, `0x5BD2D0`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Element {
    Fire,
    Poison,
    Magic,
}

/// The share of its element above which an arrow shows it (`cItemBase`'s `+0x1DC`, `0x5BE130`).
pub const ELEMENT_SHOWS_ABOVE: f32 = 0.1;

/// The element that a shot's arrow takes (`0x5BD2D0`): [`element`] of the item that shoots it,
/// of each kind's most damage of its own record (`0x5BEB30(−1)` at `0x5BD560`), the left hand's
/// of `hands` (slot 12), or the right's (slot 13) under the BFG's effect (`bfg`, the effect 16;
/// `0x556F50` at `0x4DE766`–`0x4DE798`); nothing else its shooter holds or wears.
pub fn shot_element(hands: [Option<[f32; 4]>; 2], bfg: bool) -> Option<(Element, f32)> {
    hands[usize::from(bfg)].and_then(element)
}

/// The element that an arrow of a weapon of each kind's most damage `most` (physical, fire, magic,
/// poison; its record's `+0x24` to `+0x2A`, whole) shows, and its share (`0x5BD2D0`): the largest
/// of the three larger than both others, its most over twice the physical, held to 0 … 1; none
/// where it does not pass [`ELEMENT_SHOWS_ABOVE`], or where no kind is larger than both others.
pub fn element(most: [f32; 4]) -> Option<(Element, f32)> {
    let [physical, fire, magic, poison] = most.map(f32::trunc);
    let (kind, value) = if fire > poison && fire > magic {
        (Element::Fire, fire)
    } else if poison > fire && poison > magic {
        (Element::Poison, poison)
    } else if magic > poison && magic > fire {
        (Element::Magic, magic)
    } else {
        return None;
    };
    let share = (value / (physical * 2.0)).clamp(0.0, 1.0);
    (share > ELEMENT_SHOWS_ABOVE).then_some((kind, share))
}

/// The element that a weapon of each kind's most damage `most` (physical, fire, magic, poison; its
/// record's `+0x24` to `+0x2A`, whole) shows in hand, and its share (`cWeapon3D::toggleVisuals`,
/// `0x5CDB60`): the largest of the three, larger than both others and than a third of the
/// physical; the fire's and the poison's share `(v − min/2) / (max/3 − min/2)`, the magic's
/// `(v − min/3) / (max/4 − min/3)`, `min` and `max` the balance's `SpawnWeaponMin` and
/// `SpawnWeaponMax`, held to 0 … 1; none where it does not pass [`ELEMENT_SHOWS_ABOVE`].
pub fn weapon_element(most: [f32; 4], [min, max]: [f32; 2]) -> Option<(Element, f32)> {
    const THIRD: f32 = 0.333_333_34;
    let [physical, fire, magic, poison] = most.map(f32::trunc);
    let third = physical * THIRD;
    let (kind, share) = if fire > poison && fire > magic && fire > third {
        let low = min * 0.5;
        (Element::Fire, (fire - low) / (max * THIRD - low))
    } else if poison > fire && poison > magic && poison > third {
        let low = min * 0.5;
        (Element::Poison, (poison - low) / (max * THIRD - low))
    } else if magic > poison && magic > fire && magic > third {
        let low = min * THIRD;
        (Element::Magic, (magic - low) / (max * 0.25 - low))
    } else {
        return None;
    };
    let share = share.clamp(0.0, 1.0);
    (share > ELEMENT_SHOWS_ABOVE).then_some((kind, share))
}

/// The line of glows that an item of an element draws along its bones `weapon_fx01` to
/// `weapon_fx03` (`0x5BEE90`, through `0x40DA80`; `crate::particles::glow_segments`), its half
/// side by the share `share`.
pub fn element_line(element: Element, share: f32) -> crate::particles::GlowLine {
    let (density, half, argb) = match element {
        Element::Fire => (0.5, share * 4.0 + 2.0, 0x40FF_8844),
        Element::Poison => (0.5, share * 4.0 + 2.0, 0x4044_FF44),
        Element::Magic => (0.7, share * 10.0, 0x5070_33FF),
    };
    crate::particles::GlowLine {
        density,
        half,
        argb,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blade_takes_the_nearest_other_foe_within_its_reach_else_keeps_its_target() {
        let at = |x| Spot { x, y: 0.0 };
        let foes = [
            (1, at(0.0)),
            (2, at(300.0)),
            (3, at(-100.0)),
            (4, at(316.3)),
        ];
        assert_eq!(blade_next(1, at(0.0), foes), 3);
        assert_eq!(blade_next(1, at(0.0), [(1, at(0.0)), (4, at(316.3))]), 1);
        assert_eq!(blade_next(1, at(0.0), [(2, at(316.2))]), 2);
    }

    #[test]
    fn a_stuck_arrow_meets_the_nearest_triangle_and_stands_back_from_it() {
        // A triangle across the x axis at 100, another behind it at 150, one beside the ray.
        let at = |x: f32| [[x, -10.0, -10.0], [x, 10.0, -10.0], [x, 0.0, 10.0]];
        let near = at(100.0);
        assert_eq!(ray_meets([0.0; 3], [1.0, 0.0, 0.0], near), Some(100.0));
        // Met from either side, but not behind the ray's start, nor along its plane.
        assert_eq!(
            ray_meets([200.0, 0.0, 0.0], [-1.0, 0.0, 0.0], near),
            Some(100.0)
        );
        assert_eq!(ray_meets([200.0, 0.0, 0.0], [1.0, 0.0, 0.0], near), None);
        assert_eq!(ray_meets([100.0, 0.0, 0.0], [0.0, 1.0, 0.0], near), None);
        // Missed beside each of its edges, met at its corners' bounds.
        assert_eq!(ray_meets([0.0, 0.0, -11.0], [1.0, 0.0, 0.0], near), None);
        assert_eq!(ray_meets([0.0, 9.0, 0.0], [1.0, 0.0, 0.0], near), None);
        assert_eq!(ray_meets([0.0, -9.0, 0.0], [1.0, 0.0, 0.0], near), None);
        assert_eq!(ray_meets([0.0, 1.0, 9.9], [1.0, 0.0, 0.0], near), None);
        assert_eq!(
            ray_meets([0.0, 0.0, -10.0], [1.0, 0.0, 0.0], near),
            Some(100.0)
        );
        assert_eq!(
            ray_meets([0.0, -10.0, -10.0], [1.0, 0.0, 0.0], near),
            Some(100.0)
        );
        assert!(ray_meets([0.0, 4.9, 0.0], [1.0, 0.0, 0.0], near).is_some());
        assert_eq!(
            ray_meets([0.0, 5.0, 0.0], [1.0, 0.0, 0.0], near),
            Some(100.0)
        );
        // A triangle in the plane x + y = 100, met by a ray along x = y at (50, 50, 0).
        let tilted = [[100.0, 0.0, -10.0], [0.0, 100.0, -10.0], [50.0, 50.0, 10.0]];
        assert_eq!(ray_meets([0.0; 3], [1.0, 1.0, 0.0], tilted), Some(50.0));
        // It sticks 8.5 short of the nearest, whatever their order; none where its ray meets none.
        let stuck = stuck_at([0.0; 3], [1.0, 0.0, 0.0], [at(150.0), near]);
        assert_eq!(stuck, Some([100.0 - STUCK_BACK, 0.0, 0.0]));
        assert_eq!(stuck_at([0.0; 3], [0.0, 1.0, 0.0], [near]), None);
        // Along y and along z, from a start off the ray's axis.
        let across_y = [
            [-10.0, 100.0, -10.0],
            [10.0, 100.0, -10.0],
            [0.0, 100.0, 10.0],
        ];
        assert_eq!(
            stuck_at([1.0, 0.0, 2.0], [0.0, 1.0, 0.0], [across_y]),
            Some([1.0, 100.0 - STUCK_BACK, 2.0])
        );
        let across_z = [
            [-10.0, -10.0, 100.0],
            [10.0, -10.0, 100.0],
            [0.0, 10.0, 100.0],
        ];
        assert_eq!(
            stuck_at([1.0, 2.0, 0.0], [0.0, 0.0, 1.0], [across_z]),
            Some([1.0, 2.0, 100.0 - STUCK_BACK])
        );
        assert_eq!(
            stuck_at([0.0, 0.0, 30.0], [1.0, 0.0, 0.0], [near, at(150.0)]),
            None
        );
    }

    fn at(x: f32, y: f32) -> Spot {
        Spot::new(x, y)
    }

    #[test]
    fn a_size_of_0_is_50() {
        assert_eq!(size(0), 50.0);
        assert_eq!(size(45), 45.0);
        assert_eq!(size(25), 25.0);
    }

    #[test]
    fn an_arrow_flies_straight_at_600_a_second_for_1_5_s() {
        // From a hand 90 over the ground toward a neck 130 over it, 600 away along x.
        let from = Point::new(at(0.0, 0.0), 90.0);
        let toward = Point::new(at(600.0, 0.0), 130.0);
        let mut arrow = Arrow::new(from, toward, Frame::WORLD);
        let speed = arrow.velocity();
        let length = (speed.ground.length().powi(2) + speed.height.powi(2)).sqrt();
        assert!((length - SPEED).abs() < 1e-3, "{length}");
        // A second takes it on by 600 along its way, rising as it goes.
        let mut flown = 0.0;
        let mut frames = 0;
        while let Some((last, next)) = arrow.fly(0.125, |_| true) {
            flown += (next - last).length();
            frames += 1;
            if frames == 8 {
                let p = arrow.at();
                assert!(
                    (p.ground.x - 598.7).abs() < 0.5 && p.height > 125.0,
                    "{p:?}"
                );
            }
        }
        // It flies 1.5 s, 12 frames of 0.125 s, about 900 along the ground, and then is gone.
        assert_eq!(frames, 12);
        assert!((flown - 898.0).abs() < 2.0, "{flown}");
        assert_eq!(arrow.fly(0.1, |_| true), None);
    }

    /// The game's effects' frame: a unit 1.516 world units across the screen, along (1, −1), and
    /// 1.356 down it, along (1, 1), and 1.516 high.
    fn screen() -> Frame {
        let half = std::f32::consts::FRAC_1_SQRT_2;
        let scale = 1.516;
        let tilt = 0.894_427_2;
        Frame {
            across: Spot::new(half * scale, -half * scale),
            down: Spot::new(half * scale * tilt, half * scale * tilt),
            up: scale,
        }
    }

    #[test]
    fn the_arrows_fly_and_turn_in_the_effects_frame() {
        let frame = screen();
        let across = Spot::new(1.0, -1.0) * std::f32::consts::FRAC_1_SQRT_2;
        let down = Spot::new(1.0, 1.0) * std::f32::consts::FRAC_1_SQRT_2;
        let level = |way: Spot| Point::new(way * 1000.0, 0.0);
        // 600 of the frame a second: 909.6 world units across the screen, 813.6 down it, on the
        // world's line to the target; its 1.5 s reach 1,364 and 1,220.
        let shot = Arrow::new(Point::default(), level(across), frame);
        assert!((shot.velocity().ground.length() - 909.6).abs() < 0.1);
        assert!(
            (shot.velocity().ground.x * across.y - shot.velocity().ground.y * across.x).abs()
                < 1e-3
        );
        let shot = Arrow::new(Point::default(), level(down), frame);
        assert!((shot.velocity().ground.length() - 813.6).abs() < 0.1);
        let mut shot = Arrow::new(Point::default(), level(across), frame);
        let mut flown = 0.0;
        while let Some((last, next)) = shot.fly(0.125, |_| true) {
            flown += (next - last).length();
        }
        assert!((flown - 1364.4).abs() < 0.5, "{flown}");
        // A fan's 0.05 rad in the frame is 0.0447 on the ground about the screen's horizontal,
        // 0.894 of it, and 0.0559 about its vertical, 1.118 of it; its speed in the frame kept.
        let angle = |arrow: Arrow, from: Spot| {
            let v = arrow.velocity().ground;
            (from.x * v.y - from.y * v.x).atan2(from.x * v.x + from.y * v.y)
        };
        let first = Arrow::new(Point::default(), level(across), frame);
        assert!((angle(first.turned_by(0.05, frame), across) - 0.0447).abs() < 1e-4);
        assert!((frame.length(first.turned_by(0.05, frame).velocity()) - SPEED).abs() < 1e-2);
        let first = Arrow::new(Point::default(), level(down), frame);
        assert!((angle(first.turned_by(0.05, frame), down) - 0.0559).abs() < 1e-4);
        // Its rise kept by the turn.
        let rising = Arrow::new(Point::default(), Point::new(across * 1000.0, 100.0), frame);
        let turned = rising.turned_by(0.3, frame);
        assert!((turned.velocity().height - rising.velocity().height).abs() < 1e-3);
        assert!((frame.length(turned.velocity()) - SPEED).abs() < 1e-2);
        assert!((frame.length(rising.velocity()) - SPEED).abs() < 1e-2);
        // The ray's steps 40 of the frame apart: 60.6 world units across the screen.
        let (points, length) = ray(Spot::new(0.0, 0.0), across * 500.0, |_| true, frame);
        assert!(((points[1] - points[0]).length() - 60.64).abs() < 0.01);
        assert!((length - 25.0 * 60.64).abs() < 0.5);
        // Sent back at 600 of the frame, and a blade's 400 of it.
        let mut back = Arrow::new(Point::default(), level(across), frame);
        back.turn(Point::new(down * -1.0, 0.0), frame);
        assert!((back.velocity().ground.length() - 813.6).abs() < 0.1);
        let blade = Arrow::homing(Point::default(), level(across), 6.0, frame);
        assert!((blade.velocity().ground.length() - 606.4).abs() < 0.1);
    }

    #[test]
    fn a_blade_homes_from_its_own_place_and_height() {
        let open = |_: Point| true;
        let low = |_: Point| Some(-100.0);
        // From (100, 50) 20 high toward (100, 150) as high: along y, level.
        let blade = Arrow::homing(
            Point::new(Spot::new(100.0, 50.0), 20.0),
            Point::new(Spot::new(100.0, 150.0), 20.0),
            6.0,
            Frame::WORLD,
        );
        let v = blade.velocity();
        assert!(v.ground.x.abs() < 1e-3 && v.height.abs() < 1e-3);
        assert!((v.ground.y - HOMING_SPEED).abs() < 1e-3);
        // Flying level along x 50 high, its target ahead as high: no turn.
        let mut level = Arrow::homing(
            Point::new(Spot::new(0.0, 0.0), 50.0),
            Point::new(Spot::new(100.0, 0.0), 50.0),
            6.0,
            Frame::WORLD,
        );
        let ahead = |high: f32| Point::new(Spot::new(1000.0, 0.0), high);
        level.home(0.1, ahead(50.0), open, low, Frame::WORLD);
        assert!(level.velocity().height.abs() < 1e-3);
        // Its target 100 above it 1000 ahead, within its turn: onto the line, rising a tenth of
        // its way.
        level.home(0.1, ahead(150.0), open, low, Frame::WORLD);
        let v = level.velocity();
        assert!((v.height / v.ground.x - 0.1).abs() < 1e-3, "{v:?}");
        // The ray from its own place: along its line.
        let (points, _) = ray(
            Spot::new(0.0, 100.0),
            Spot::new(300.0, 100.0),
            |_| true,
            Frame::WORLD,
        );
        assert!((points[1] - Spot::new(40.0, 100.0)).length() < 1e-3);
    }

    #[test]
    fn a_frame_without_an_axis_takes_nothing_along_it() {
        let flat = Frame {
            across: Spot::new(0.0, 0.0),
            down: Spot::new(0.0, 2.0),
            up: 0.0,
        };
        assert_eq!(
            flat.frame(Point::new(Spot::new(3.0, 4.0), 5.0)),
            [0.0, 2.0, 0.0]
        );
        assert_eq!(
            flat.world([1.0, 2.0, 3.0]),
            Point::new(Spot::new(0.0, 4.0), 0.0)
        );
        assert_eq!(
            Frame::WORLD.frame(Point::new(Spot::new(3.0, 4.0), 5.0)),
            [3.0, 4.0, 5.0]
        );
    }

    #[test]
    fn a_blade_turns_in_the_effects_frame() {
        let frame = screen();
        let across = Spot::new(1.0, -1.0) * std::f32::consts::FRAC_1_SQRT_2;
        let down = Spot::new(1.0, 1.0) * std::f32::consts::FRAC_1_SQRT_2;
        // Along the screen's horizontal, its target down the screen: half a radian in a tenth of a
        // second in the frame, its speed there kept.
        let mut blade = Arrow::homing(
            Point::default(),
            Point::new(across * 100.0, 0.0),
            6.0,
            frame,
        );
        blade.home(
            0.1,
            Point::new(down * 1000.0, 0.0),
            |_| true,
            |_| None,
            frame,
        );
        let [x, y, z] = frame.frame(blade.velocity());
        assert!((y.atan2(x) - 0.5).abs() < 1e-4 && z.abs() < 1e-4);
        assert!((frame.length(blade.velocity()) - HOMING_SPEED).abs() < 1e-2);
    }

    #[test]
    fn an_arrow_ends_where_it_may_not_fly_on() {
        let mut arrow = Arrow::new(
            Point::new(at(0.0, 0.0), 90.0),
            Point::new(at(600.0, 0.0), 0.0),
            Frame::WORLD,
        );
        // The frame it meets a wall it stays where it was, its way tested for hits still, and
        // it is gone the next.
        let way = arrow.fly(0.1, |_| false);
        assert_eq!(arrow.at().ground, at(0.0, 0.0));
        assert!(way.is_some_and(|(last, next)| last == at(0.0, 0.0) && next.x > 50.0));
        assert_eq!(arrow.fly(0.1, |_| true), None);
        // A wall's cell, a pond's, a fence's of nibble 2 it flies over; under the ground or off
        // the world it ends.
        assert!(open(true, false, 50.0, Some(10.0)));
        assert!(open(false, true, 50.0, Some(10.0)));
        assert!(!open(false, false, 50.0, Some(10.0)));
        assert!(!open(true, false, 10.0, Some(10.0)));
        assert!(!open(true, false, 50.0, None));
    }

    #[test]
    fn an_arrow_hits_its_target_or_the_first_creature_near_its_way() {
        let way = (at(0.0, 0.0), at(100.0, 0.0));
        // The hero 90 off the way: within the arrow's 50 and its own 50.
        let hero = ("hero", at(50.0, 90.0), 50.0);
        // A wolf of 45 that 96 off misses; a goblin of 25, 41 from the way's end, is near.
        let wolf = ("wolf", at(50.0, -96.0), 45.0);
        let goblin = ("goblin", at(140.0, 10.0), 25.0);
        assert_eq!(picks(way, 50.0, [wolf, hero, goblin], "hero"), Some("hero"));
        // Without its target near, the first that is, the farther ones not.
        assert_eq!(picks(way, 50.0, [wolf, goblin], "hero"), Some("goblin"));
        assert_eq!(picks(way, 50.0, [wolf], "hero"), None);
        let far = ("hero", at(50.0, 101.0), 50.0);
        assert_eq!(picks(way, 50.0, [far], "hero"), None);
        // A way of no length measures from its point.
        let still = (at(0.0, 0.0), at(0.0, 0.0));
        assert_eq!(
            picks(still, 50.0, [("hero", at(0.0, 99.0), 50.0)], "hero"),
            Some("hero")
        );
    }

    #[test]
    fn an_arrow_sent_back_meets_its_sender_and_strikes_none_beside_it_within_its_reach() {
        // Sent back, its shooter and its target the hero, it finds the hero too (#4382); any
        // other finds any creature but its shooter.
        assert!(meets("hero", "hero", "hero") && meets("goblin", "hero", "hero"));
        assert!(!meets("archer", "archer", "hero") && meets("hero", "archer", "hero"));
        let way = (at(0.0, 0.0), at(100.0, 0.0));
        let hero = ("hero", at(20.0, 10.0), 50.0);
        let goblin = ("goblin", at(30.0, 20.0), 25.0);
        let near = |list: Vec<(&'static str, Spot, f32)>| {
            list.into_iter()
                .filter(|&(creature, ..)| meets(creature, "hero", "hero"))
        };
        // The hero within its reach: its target, whom the hero's own arrow does not strike.
        assert_eq!(
            picks(way, 50.0, near(vec![goblin, hero]), "hero"),
            Some("hero")
        );
        // The hero out of its reach: the goblin.
        assert_eq!(picks(way, 50.0, near(vec![goblin]), "hero"), Some("goblin"));
    }

    #[test]
    fn an_arrow_sticks_in_a_creature_but_not_in_the_hero() {
        assert!(sticks(45.0, false));
        assert!(!sticks(20.0, false));
        assert!(!sticks(50.0, true));
    }

    #[test]
    fn a_multi_shot_fans_its_arrows_to_either_side() {
        assert_eq!(volley(None), 1);
        assert_eq!(volley(Some(2)), 2);
        assert_eq!(volley(Some(0)), 1);
        assert_eq!(volley(Some(30)), 20);
        assert_eq!(fanned(1), 0.05);
        assert_eq!(fanned(2), -0.05);
        assert!((fanned(3) - 0.1).abs() < 1e-6 && (fanned(4) + 0.1).abs() < 1e-6);
        assert!((fanned_for(1, 1, Some(1004)) - 0.15).abs() < 1e-6);
        assert!((fanned_for(4, 5, Some(1007)) + 0.3).abs() < 1e-6);
        assert_eq!(fanned_for(1, 2, None), 0.05);
        // The blades round the circle: four a quarter of it apart, the last opposite the first.
        assert!((fanned_for(1, 4, Some(1008)) - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert!((fanned_for(3, 4, Some(1008)) - std::f32::consts::PI).abs() < 1e-6);
        let arrow = Arrow::new(
            Point::default(),
            Point::new(Spot::new(600.0, 0.0), 0.0),
            Frame::WORLD,
        );
        let turned = arrow.turned_by(std::f32::consts::FRAC_PI_2, Frame::WORLD);
        assert!(turned.velocity().ground.x.abs() < 1e-3);
        assert!((turned.velocity().ground.y - SPEED).abs() < 1e-3);
    }

    #[test]
    fn a_deflection_turns_an_arrow_by_its_level_against_the_shooters() {
        // The arrowproof of level 1 against a shooter of level 1: 14 / (1 + 9 + 14).
        assert!((deflection_chance(1, 0x415, 1) - 14.0 / 24.0).abs() < 1e-6);
        // The spell 22's doubles its `c`; at most 1.
        assert!((deflection_chance(1, 0x16, 1) - 28.0 / 38.0).abs() < 1e-6);
        assert!(deflection_chance(1, 0x415, 50) < 0.25);
        assert_eq!(deflected(0x415), Deflected::Back);
        assert_eq!(deflected(0x1C), Deflected::Away);
        assert_eq!(deflected(0x16), Deflected::Gone);
        assert_eq!(deflected(0x18), Deflected::Gone);
        assert_eq!(deflected(0x1E), Deflected::Gone);
        // The fire skin's alone throws one off, on a roll of 0 of five.
        assert_eq!(FIRE_SKIN_THROWS_ONE_IN, 5);
        assert!(thrown_off(0x18, 0));
        assert!(!thrown_off(0x18, 1) && !thrown_off(0x18, 4));
        assert!(!thrown_off(0x16, 0) && !thrown_off(0x1E, 0) && !thrown_off(0x415, 0));
        assert_eq!(deflected(7), Deflected::Passes);
        // Sent back along a new direction at its speed, where it is.
        let mut arrow = Arrow::new(
            Point::default(),
            Point::new(Spot::new(600.0, 0.0), 0.0),
            Frame::WORLD,
        );
        arrow.turn(Point::new(Spot::new(0.0, -3.0), 0.0), Frame::WORLD);
        assert_eq!(arrow.at(), Point::default());
        assert!((arrow.velocity().ground.y + SPEED).abs() < 1e-3);
    }

    #[test]
    fn the_special_arrows_fly_their_own_projectiles() {
        assert_eq!(projectile(None), ARROW);
        assert_eq!(projectile(Some(1004)), 3078);
        assert_eq!(projectile(Some(1006)), 3074);
        assert_eq!(projectile(Some(1007)), 3075);
        assert_eq!(projectile(Some(1008)), 3077);
        // The `Rundum` with a bow's own (#2238); another art's shot a plain arrow.
        assert_eq!(projectile(Some(1061)), MULTI_ARROW);
        // The `Hardhit`'s and the `Attacke`'s with a bow (#2275).
        assert_eq!(projectile(Some(1062)), HARD_ARROW);
        assert_eq!(projectile(Some(1063)), ZEAL_ARROW);
        assert!((fanned_for(3, 5, Some(1063)) - 0.02).abs() < 1e-6);
        assert_eq!(projectile(Some(1064)), ARROW);
        // Its count times the multi-shot's, at most 20.
        assert_eq!(volley_of(3, None), 3);
        assert_eq!(volley_of(5, Some(3)), 15);
        assert_eq!(volley_of(5, Some(6)), 20);
        assert_eq!(volley_of(1, Some(2)), 2);
        assert_eq!(
            [1, 3, 4, 9].map(crate::arts::bow_rundum_arrows),
            [2, 4, 5, 5]
        );
        assert!(crate::arts::bow_rundum(1069) && !crate::arts::bow_rundum(1062));
        assert!(crate::arts::bow_hardhit(1070) && !crate::arts::bow_hardhit(1071));
        assert!(crate::arts::bow_attacke(1080) && !crate::arts::bow_attacke(1079));
        // The Daemon's `Attacke` alone of her arts (#5042).
        assert!(crate::arts::bow_attacke(1092) && !crate::arts::bow_attacke(1091));
    }

    #[test]
    fn the_plain_and_the_bow_arts_arrows_pass_through_the_ghosts() {
        assert!(passes(ARROW, true, false) && passes(MULTI_ARROW, false, true));
        assert!(passes(ZEAL_ARROW, true, true));
        // Not a living creature for a shooter without the flag, nor the other arrows.
        assert!(!passes(ARROW, false, false));
        assert!(!passes(HARD_ARROW, true, true) && !passes(3077, true, false));
    }

    #[test]
    fn the_hardhits_ray_stands_and_tests_its_whole_length() {
        // Its points 40 apart while their cells may be walked on, at most 25.
        let from = Spot::new(0.0, 0.0);
        let (points, length) = ray(from, Spot::new(300.0, 0.0), |at| at.x < 200.0, Frame::WORLD);
        assert_eq!(points.len(), 5);
        assert!((points[4].x - 160.0).abs() < 1e-3);
        assert!((length - 200.0).abs() < 1e-3);
        assert_eq!(
            ray(from, Spot::new(0.0, 9.0), |_| true, Frame::WORLD)
                .0
                .len(),
            25
        );
        // It stands a second, its way the ray's whole length along its line.
        let mut arrow = Arrow::ray(
            Point::new(from, 80.0),
            Point::new(Spot::new(0.0, 100.0), 80.0),
            200.0,
        );
        let (a, b) = arrow.fly(0.5, |_| true).expect("a way");
        assert_eq!((a, arrow.at().ground), (from, from));
        assert!((b.y - 200.0).abs() < 1e-3 && b.x.abs() < 1e-3);
        assert!(arrow.fly(0.5, |_| true).is_some());
        assert!(arrow.fly(0.1, |_| true).is_none());
    }

    #[test]
    fn a_blade_turns_toward_its_target_at_its_rate() {
        let open = |_: Point| true;
        let low = |_: Point| Some(-100.0);
        // Flying along +x at 400, its target square to its way along +y.
        let mut blade = Arrow::homing(
            Point::default(),
            Point::new(Spot::new(100.0, 0.0), 0.0),
            6.0,
            Frame::WORLD,
        );
        assert!((blade.velocity().ground.x - HOMING_SPEED).abs() < 1e-3);
        let target = Point::new(Spot::new(0.0, 1000.0), 0.0);
        blade.home(0.1, target, open, low, Frame::WORLD);
        // A tenth of a second turns it by half a radian, its speed kept.
        let v = blade.velocity();
        assert!((v.ground.y.atan2(v.ground.x) - 0.5).abs() < 1e-4);
        assert!((Frame::WORLD.length(blade.velocity()) - HOMING_SPEED).abs() < 1e-2);
        // Near its line it turns onto it.
        let mut near = Arrow::homing(
            Point::default(),
            Point::new(Spot::new(100.0, 0.0), 0.0),
            6.0,
            Frame::WORLD,
        );
        near.home(
            0.1,
            Point::new(Spot::new(1000.0, 100.0), 0.0),
            open,
            low,
            Frame::WORLD,
        );
        let v = near.velocity();
        assert!((v.ground.y.atan2(v.ground.x) - 0.1_f32.atan()).abs() < 1e-4);
        // A cell that may not be walked on sends it back; the ground turns its rise.
        let mut back = Arrow::homing(
            Point::default(),
            Point::new(Spot::new(100.0, 0.0), 0.0),
            6.0,
            Frame::WORLD,
        );
        back.home(
            0.1,
            Point::new(Spot::new(1000.0, 0.0), 0.0),
            |_| false,
            low,
            Frame::WORLD,
        );
        assert!((back.velocity().ground.x + HOMING_SPEED).abs() < 1e-3);
        let mut up = Arrow::homing(
            Point::new(Spot::default(), 10.0),
            Point::new(Spot::new(100.0, 0.0), 0.0),
            6.0,
            Frame::WORLD,
        );
        let falling = up.velocity().height;
        up.home(
            0.1,
            Point::new(Spot::new(1000.0, 0.0), -90.0),
            open,
            |_| Some(8.0),
            Frame::WORLD,
        );
        assert!(falling < 0.0 && up.velocity().height > 0.0);
    }

    #[test]
    fn the_club_arrow_knocks_back_a_creature_below_its_bound() {
        // A hero of level 1 at the level 1: below 5.4.
        assert!(club_knocks(5, 1, 1));
        assert!(!club_knocks(6, 1, 1));
        // Of level 20 at the level 3: below 23.
        assert!(club_knocks(22, 20, 3));
        assert!(!club_knocks(23, 20, 3));
    }

    #[test]
    fn an_arrow_shows_the_largest_element_of_its_weapon_above_a_fifth_of_its_physical() {
        assert_eq!(element([20.0, 10.0, 2.0, 0.0]), Some((Element::Fire, 0.25)));
        assert_eq!(
            element([20.0, 0.0, 2.0, 30.0]),
            Some((Element::Poison, 0.75))
        );
        assert_eq!(element([5.0, 0.0, 40.0, 0.0]), Some((Element::Magic, 1.0)));
        // A fifth of the physical or less, a tie, or none at all.
        assert_eq!(element([20.0, 4.0, 0.0, 0.0]), None);
        assert_eq!(element([20.0, 10.0, 10.0, 0.0]), None);
        assert_eq!(element([20.0, 0.0, 0.0, 0.0]), None);
        // The bow's alone: the left hand's, the right's under the BFG's effect.
        let fire = Some([20.0, 10.0, 2.0, 0.0]);
        let plain = Some([60.0, 0.0, 0.0, 0.0]);
        assert_eq!(shot_element([plain, fire], false), None);
        assert_eq!(
            shot_element([fire, plain], false),
            Some((Element::Fire, 0.25))
        );
        assert_eq!(
            shot_element([plain, fire], true),
            Some((Element::Fire, 0.25))
        );
        assert_eq!(shot_element([None, fire], false), None);
        assert_eq!(element_line(Element::Fire, 0.5).density, 0.5);
        // In hand: above a third of the physical, by the balance's 25 and 275.
        let spawn = [25.0, 275.0];
        let (kind, share) = weapon_element([60.0, 40.0, 0.0, 0.0], spawn).unwrap();
        assert_eq!(kind, Element::Fire);
        assert!((share - 27.5 / (275.0 * 0.333_333_34 - 12.5)).abs() < 1e-6);
        assert_eq!(weapon_element([150.0, 40.0, 0.0, 0.0], spawn), None);
        assert_eq!(weapon_element([60.0, 14.0, 0.0, 0.0], spawn), None);
        assert_eq!(element_line(Element::Magic, 0.5).half, 5.0);
    }

    #[test]
    fn a_stopped_arrow_sticks_but_the_hardhits_ray_and_those_that_fly_on() {
        let big = 50.0;
        assert!(stuck(None, (false, false), big, false));
        // The `Rundum`'s and the `Attacke`'s arrows with a bow as a plain one.
        assert!(stuck(Some(1061), (false, false), big, false));
        assert!(stuck(Some(1063), (false, false), big, false));
        // The club arrow, the explosive arrow and a blade stopped stick nowhere.
        for art in [1007, 1004, 1008] {
            assert!(!stuck(Some(art), (false, false), big, false), "{art}");
        }
        // The spider arrow as a plain one, whatever it would pass; never in the hero or a small
        // creature.
        assert!(stuck(Some(1006), (false, false), big, false));
        assert!(stuck(Some(1006), (true, false), big, false));
        assert!(!stuck(None, (false, false), big, true));
        assert!(!stuck(None, (false, false), 20.0, false));
        // The ray, and the arrows that pass through or home on.
        assert!(!stuck(
            Some(crate::arts::BOW_HARDHIT),
            (false, false),
            big,
            false
        ));
        assert!(!stuck(None, (true, false), big, false));
        assert!(!stuck(Some(1008), (false, true), big, false));
    }

    #[test]
    fn a_burning_arrow_sets_a_head_burning_whoever_shot_it() {
        assert!(burns_head(Some(Element::Fire)));
        assert!(!burns_head(Some(Element::Magic)));
        assert!(!burns_head(None));
    }

    #[test]
    fn a_blades_next_is_found_about_the_point_it_struck_short_of_its_reach() {
        let at = |x| Spot { x, y: 0.0 };
        // Near the point it struck, far from the world's origin.
        assert_eq!(
            blade_next(1, at(1000.0), [(2, at(1100.0)), (3, at(0.0))]),
            2
        );
        // One exactly at its reach is out of it.
        assert_eq!(blade_next(1, at(0.0), [(2, at(BLADE_NEXT_WITHIN))]), 1);
    }
}
