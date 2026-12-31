//! Sight, followers, escorts, townsfolk routines, flyers' flight, and hero attack rules.

use super::*;

/// The flags word's bit of a sight pending (`+0x1F4` bit `0x400000`): a `CreateNPC`'s,
/// `SetNPCState`'s or `SetGroupState`'s `0x60` sets it with its `See:` entry, and the creature's
/// first sight of the hero runs that function and clears it ([`sees`], `sdk_WAKE` `0x59F580`,
/// `0x59F78F`; #2475).
pub const SIGHT: u32 = 0x40_0000;
/// How near the hero must stand along the grid's x and y for a creature's sight, strictly
/// (`0x59F5D5`…).
const SIGHT_X: f32 = 600.0;
const SIGHT_Y: f32 = 400.0;
/// The widest angle between a creature's heading and the hero for its sight, in radians,
/// strictly, on the screen's plane (`0x59F810`, 1.0 at `0x89066C`).
const SIGHT_ANGLE: f32 = 1.0;

/// Whether the hero's look wakes a creature `distance` from it, whose sight it then tests
/// (`0x547070` at `0x547B3F` and `0x547839`, #2475): a hostile one of the flags word `flags`'s
/// bit 0 through the look's gate ([`passes_gate`]) that does not fight, or one not hostile within
/// the look's range while the hero's AI's state is 0, `idle` (`0x547905`).
pub fn look_wakes(
    hostile: bool,
    (flags, fighting): (u32, bool),
    distance: f32,
    (moves, held, idle): (bool, bool, bool),
) -> bool {
    if hostile {
        flags & 0x1 != 0 && !fighting && passes_gate(distance, moves, held)
    } else {
        idle && distance < RANGE
    }
}

/// Whether the hero's look passes a hostile creature `distance` from it through its gate
/// (`0x54749D`–`0x5474E4`; docs/re/ai.md, "Dormant and awake"): the hero not `held` (its
/// `+0x200` bit `0x40000`, `0x5474AB`), and the distance, rounded to the nearest (`0x4B2710`),
/// below [`WAKES`] with the hero standing, at most [`WAKES_MOVING`] while it `moves`.
pub fn passes_gate(distance: f32, moves: bool, held: bool) -> bool {
    let distance = distance.round();
    !held
        && if moves {
            distance <= WAKES_MOVING
        } else {
            distance < WAKES
        }
}

/// Whether a creature at `here` that heads along `heading` (a direction on the grid) sees the
/// hero at `hero` (`sdk_WAKE` `0x59F580`, #2475): the hero within 600 along x and 400 along y,
/// and within 1 rad of its heading, both directions measured on the screen's plane, the grid's
/// `(x, y)` showing as `(x − y, (x + y) / 2)` (`0x450650`, `0x622620`); its straight way to the
/// hero (`0x4FCC80`) is the caller's test.
pub fn sees(here: Spot, heading: Spot, hero: Spot) -> bool {
    let away = hero - here;
    if away.x.abs() >= SIGHT_X || away.y.abs() >= SIGHT_Y {
        return false;
    }
    let screen = |v: Spot| ((v.x + v.y) * 0.5).atan2(v.x - v.y);
    let mut angle = (screen(away) - screen(heading)).abs() % std::f32::consts::TAU;
    if angle > std::f32::consts::PI {
        angle = std::f32::consts::TAU - angle;
    }
    angle < SIGHT_ANGLE
}

/// The behaviour of a follower (`+0x1F4` bit `0x100`, `0x4EF150` at `0x4F3E65`; docs/re/ai.md,
/// "Followers"), which a hiring gives a creature with its master (`+0x251`): it keeps near the
/// master and fights for it ([`keeps`], [`Mind::helps`], [`defends`]).
pub const FOLLOWS: u32 = 0x100;

/// The flags' bit of the scripts' tag `0x50` (docs/re/netscript.md), which admits its creature to
/// every idle hostile's look ([`Foe::marked`]).
pub const TAGGED: u32 = 0x1_0000;

/// Whether a follower of the local hero of the flags word `flags` stops the idle hostiles' looks
/// but for those that look always (`+0x1F4 & 0x10100`, `0x543278`–`0x543387`; docs/re/ai.md,
/// "Foes among the creatures"): of [`FOLLOWS`], as the hire by a hero gives, or [`TAGGED`].
pub fn stops_looks(flags: u32) -> bool {
    flags & STOPS_LOOKS != 0
}

/// The flags' bits of [`stops_looks`].
const STOPS_LOOKS: u32 = FOLLOWS | TAGGED;

/// The bits of a creature's flags word that its hire keeps (`sdk_HIRE` at `0x54D088` to
/// `0x54D094`): the kept body's `0x2000` (`undead::LIES_ON`), the confusion's and the effect
/// 14's, the flyer's, a sight pending ([`SIGHT`]), the raised dead's (`undead::RAISED_DEAD`), the
/// parting's hold and the rest of the high bits; its townsfolk's, guards' and animals' modes, the
/// boss's `0x80000` and the juggler's `0x10000000` go (docs/re/ai.md, "The kept body's bit").
const KEPT_BY_HIRE: u32 = 0xEFF6_2000;

/// A hired creature's flags word: its bits that the hire keeps, and the follower's [`FOLLOWS`]
/// (`(F & 0xEFF62000) | 0x100`, `0x54D094`; #4279).
pub fn hired_flags(flags: u32) -> u32 {
    (flags & KEPT_BY_HIRE) | FOLLOWS
}

/// The behaviour of an escort (`+0x1F4` bit 4, `0x4EF150` with the flag 4; docs/re/ai.md,
/// "Followers"), which the scripts' hires of the tags `0x37` and `0x71` give in place of
/// [`FOLLOWS`].
pub const ESCORTED: u32 = 4;

/// An escort's flags word: a hired creature's bits that the hire keeps, and [`ESCORTED`] in place
/// of [`FOLLOWS`] (`0x462A99`–`0x462AAC`, as a load's party clears `FOLLOWS` for one of the flag 4,
/// `0x60BB41`; docs/re/fight.md, "The health's transfers").
pub fn escorted_flags(flags: u32) -> u32 {
    (flags & KEPT_BY_HIRE) | ESCORTED
}
/// How far from its master a follower standing is put near it (`0x5370B0`), walks to it and
/// stands, how near it a follower's walk to it stops (`+0x176`), and how far a follower steps off
/// to.
const PUT_NEAR: f32 = 1_500.0;
/// How far from its master a follower is put near it, fighting or not (`0x545E0E`).
const PULLED: f32 = 2_000.0;
const WALKS_TO: f32 = 240.0;
pub const FOLLOWER_STOPS: f32 = 200.0;
const STANDS_FROM: f32 = 150.0;
const STEPS_TO: f32 = 195.0;
/// The turns of a follower's points to step off to from its master's heading: the other way and
/// either side (`0x4F3E65`).
#[expect(
    clippy::approx_constant,
    reason = "the original's own constant, 3.1415, not π"
)]
const OTHER_WAY: f32 = 3.1415;
const ASIDE_TURN: f32 = 1.51;
/// On its way to its master: how far from it a follower heads for its place again, and how near
/// it stops (`0x4F4770`, `0x5987E8`).
pub(super) const HEADS_AGAIN: f32 = 270.0;
pub const ARRIVES: f32 = 170.0;
/// How near its master a creature that comes at the master sends a follower at it, from afar
/// farther ([`alerts_from_afar`], `0x4E0010`), and how near the master the second of the hero's
/// hostiles takes a follower's help (`0x4F4044`).
const DEFENDS: f32 = 350.0;
const DEFENDS_AT_RANGE: f32 = 600.0;
pub(super) const HELPS_WITHIN: f32 = 350.0;
/// The bits of a mark (`+0x25F`) by which a creature coming at a follower's master alerts it from
/// [`DEFENDS_AT_RANGE`] ([`alerts_from_afar`]): the shamans' holds 1, the big demons' 4 and the
/// spiders' `0x20`.
const DEFENDS_MARKS: u16 = 0x25;
/// How near a struck master the second of the hero's hostiles takes the followers that the
/// strike sends (`0x535E8F`).
const ANSWERS_WITHIN: f32 = 300.0;
/// The radius about its master, at the camera's zoom 1, at which a follower far from it is put,
/// by 0.1 radians from behind the master, in 63 tries (`0x4EBF20`, `0x611400`).
const PUT_AT: f32 = 1_024.0;
const PUT_STEP: f32 = 0.1;
const PUT_TRIES: u16 = 63;

/// What a follower standing does about its master ([`keeps`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keeps {
    /// Farther than 1,500, it is put near the master ([`put_near`]).
    PutNear,
    /// Farther than 240, it walks or runs to the master as the master goes, stopping within
    /// [`ARRIVES`] on the master's floor.
    Walks,
    /// From 150 to 240, it stands.
    Stands,
    /// Nearer than 150, it steps off to 195 from the master ([`stepping_off`]).
    StepsOff,
}

/// What a follower standing at `here` does about its master at `master`, the distance rounded to
/// the nearest (`0x4F3E65`, `0x5370B0` at `0x4F3FCA`).
pub fn keeps(here: Spot, master: Spot) -> Keeps {
    let d = (master - here).length().round();
    if d > PUT_NEAR {
        Keeps::PutNear
    } else if d > WALKS_TO {
        Keeps::Walks
    } else if d >= STANDS_FROM {
        Keeps::Stands
    } else {
        Keeps::StepsOff
    }
}

/// The points a follower on floor `floor` (0 the ground, 1 a building's ground floor) near its
/// master at `master`, of the heading `heading` (radians from the grid's x toward its y), steps
/// off to, each with its floor, in the order it tries them, the first with a way to it taken,
/// else the last (`0x4F3E65`, `0x4F7710`): 195 from the master along its heading, the other way,
/// then to either side, each axis turned by a roll of its own, `(U[0, 100] − 50)/60` radians, the
/// y's first (`0x4F431D` to `0x4F4380`: the sine of the first, the cosine of the second), so that
/// a point lies within 195 of the master along each axis rather than on its circle. Each point's
/// floor is rolled before it: the ground for a follower on the ground, else one from the ground
/// to its own floor (`rand() % (f + 1)`, at `0x4F42E1` and before each later point). The heading
/// is the master's in the world (docs/decisions/ai.md, "A follower's step off along its master's
/// heading in the world").
pub fn stepping_off(
    master: Spot,
    heading: f32,
    floor: u8,
    dice: &mut impl crate::spawning::Dice,
) -> [(Spot, u8); 4] {
    [0.0, OTHER_WAY, ASIDE_TURN, -ASIDE_TURN].map(|turn| {
        let on = match floor {
            0 => 0,
            f => u8::try_from(dice.below(u32::from(f) + 1)).unwrap_or(f),
        };
        let mut jitter = || (f32::from(u16::try_from(dice.below(101)).unwrap_or(50)) - 50.0) / 60.0;
        let along_y = heading + turn + jitter();
        let along_x = heading + turn + jitter();
        (
            master + Spot::new(along_x.cos(), along_y.sin()) * STEPS_TO,
            on,
        )
    })
}

/// How many points a follower of the flag 4 tries as it steps off from its master, how far from
/// it, and how near the hero's nearest hostile puts the hero in danger and how far from it its
/// master leaves such a follower standing then (`0x4EF150` with the flag 4; #1061).
const ESCORT_STEP_TRIES: usize = 10;
const ESCORT_STEPS_TO: f32 = 220.0;
const ESCORT_DANGER: f32 = 300.0;
const ESCORT_STANDS_BEYOND: f32 = 500.0;

/// The points that a follower of the flag 4 (the scripts' `0x37` and `0x71`) nearer than 150 to
/// its master at `master` steps off to, each with its floor, in the order it tries them, the
/// first with a way to it taken, none standing (`0x4EF150`, `0x4FCC80`): 220 from the master at
/// an angle of `rand() % 361` taken as radians, its floor rolled as [`stepping_off`]'s.
pub fn escort_stepping_off(
    master: Spot,
    floor: u8,
    dice: &mut impl crate::spawning::Dice,
) -> [(Spot, u8); ESCORT_STEP_TRIES] {
    std::array::from_fn(|_| {
        let on = match floor {
            0 => 0,
            f => u8::try_from(dice.below(u32::from(f) + 1)).unwrap_or(f),
        };
        let angle = f32::from(u16::try_from(dice.below(361)).unwrap_or(0));
        (
            master + Spot::new(angle.cos(), angle.sin()) * ESCORT_STEPS_TO,
            on,
        )
    })
}

/// How near its master a healer heals it (`0x4EF47E`, `0x4F3EEC`: 350).
pub const HEALS_WITHIN: f32 = 350.0;

/// Whether a follower at `here` whose script's spell is `spell` (`+0x2B6`, its `CreateNPC`'s
/// `0x67`) casts the heal at its master at `master` of health `current` of `most`, as it stands
/// (`0x4EF486`, `0x4F3E73`; #2895): the heal [`casts::HEAL`], its master nearer than 350 and at
/// two thirds of its most health or less (`current ≤ ⌊2·most/3⌋`). Its behaviour runs only out of
/// its band about its master (150 to 240), where it stands doing nothing (`0x5445E6`). A heal
/// that leaves its master as wounded is cast again as its clip ends, with no wait of its own.
pub fn heals_master(spell: u8, here: Spot, master: Spot, (current, most): (u32, u32)) -> bool {
    u16::from(spell) == casts::HEAL
        && (master - here).length().round() < HEALS_WITHIN
        && keeps(here, master) != Keeps::Stands
        && current <= most.saturating_mul(2) / 3
}

/// How near its struck master a follower of the flag 4 is stopped and woken, and the script's
/// spells (`+0x2B6`) that take it (`0x535FAD`).
const ESCORT_WOKEN_WITHIN: f32 = 350.0;
const ESCORT_WOKEN_SPELLS: std::ops::RangeInclusive<u8> = 1..=72;

/// Whether a follower of the flag 4 at `here` whose script's spell is `spell` (`+0x2B6`, its
/// `CreateNPC`'s `0x67`) is stopped and woken as a foe strikes its master at `master`, a player's
/// hero (`0x535FAD`; docs/re/ai.md, "Dormant and awake"): a spell of 1 to 72, within 350 of
/// the master. Its sight then runs, a healer's heal among it ([`heals_master`]).
pub fn escort_woken(spell: u8, here: Spot, master: Spot) -> bool {
    ESCORT_WOKEN_SPELLS.contains(&spell) && (master - here).length().round() < ESCORT_WOKEN_WITHIN
}

/// Whether the hero is in danger for its followers of the flag 4 (`0x4EF150` with the flag 4):
/// its nearest hostile at `nearest` nearer than 300, or the hero `fighting`.
pub fn escort_danger(nearest: Option<f32>, fighting: bool) -> bool {
    fighting || !escort_reaimed(nearest)
}

/// Whether a follower of the flag 4 at `here` stands rather than keeps by its master at
/// `master` in danger ([`escort_danger`]) (`0x4F363D`): the master farther than 500 from it;
/// nearer, its master's danger orders its flight ([`escort_flees`]).
pub fn escort_stands(here: Spot, master: Spot, danger: bool) -> bool {
    danger && (master - here).length() > ESCORT_STANDS_BEYOND
}

/// Whether a follower of the flag 4 at `here` is ordered off in its master's danger
/// ([`escort_danger`]), the master at `master` within 500 of it (`0x4EF150` at `0x539F60`): its
/// flight, which a step off or a walk to the master that follows overwrites.
pub fn escort_flees(here: Spot, master: Spot, danger: bool) -> bool {
    danger && (master - here).length() <= ESCORT_STANDS_BEYOND
}

/// Whether a walking follower of the flag 4 of a player's master heads for the master again
/// ([`OnTheWay::HeadsAgain`]), the hero's nearest hostile at `nearest`: not while that one is
/// nearer than 300, its master's fight not counted (`0x4F4F10`–`0x4F4F34`).
pub fn escort_reaimed(nearest: Option<f32>) -> bool {
    !nearest.is_some_and(|d| d < ESCORT_DANGER)
}

/// What a follower walking at `here` does on its way about its master at `master` (`0x4F4770`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnTheWay {
    /// Farther than 1,500 from it, it is put near it ([`put_near`], `0x4F5EE7`).
    PutNear,
    /// Farther than 270 from it, one walking to it heads for its place again.
    HeadsAgain,
    /// Within 170 of it, one walking to it stops.
    Stops,
}

/// What a follower walking at `here` does about its master at `master`, unless it steps off
/// from it (the walk's mode 3, `0x4F4770`): it stops within [`ARRIVES`] only on the master's
/// floor (`same_floor`, `+0x160 == +0x24`, `0x5987E8`; docs/re/movement.md, "Searching again"),
/// and heads again only where it `reaims` ([`escort_reaimed`]).
pub fn on_the_way(
    here: Spot,
    master: Spot,
    same_floor: bool,
    stepping_off: bool,
    reaims: bool,
) -> Option<OnTheWay> {
    let d = (master - here).length();
    if d > PUT_NEAR {
        Some(OnTheWay::PutNear)
    } else if stepping_off {
        None
    } else if same_floor && d < ARRIVES {
        Some(OnTheWay::Stops)
    } else if d > HEADS_AGAIN && reaims {
        Some(OnTheWay::HeadsAgain)
    } else {
        None
    }
}

/// The radius about its master at which a follower is put (`0x4EBF20`): [`PUT_AT`] over the
/// camera's `zoom`, or, for one that its master's teleport carries, its own `size` over 1
/// (`0x4EBFD7`–`0x4EC001`, `+0x2B8` bit 2).
pub fn put_radius(zoom: f32, carried: Option<u32>) -> f32 {
    match carried {
        Some(size) => f32::from(u16::try_from(size).unwrap_or(u16::MAX)),
        None => PUT_AT / zoom.max(f32::EPSILON),
    }
}

/// The points about its master at `master`, of the heading `heading`, that a follower is put at,
/// in the order tried, the first it may stand on with a way to the master taken (`0x4EBF20`):
/// `radius` ([`put_radius`]) from the master, from straight behind its heading in the world round
/// by 0.1 radians, 63 of them (docs/decisions/ai.md, "A follower or a horse put from behind its
/// master").
pub fn put_near(master: Spot, heading: f32, radius: f32) -> impl Iterator<Item = Spot> {
    (0..PUT_TRIES).map(move |i| {
        let angle = heading + std::f32::consts::PI + PUT_STEP * f32::from(i);
        master + Spot::new(angle.cos(), angle.sin()) * radius
    })
}

/// Whether a follower at `here` is put near its master at `master` whatever it does, fighting
/// or not: farther than 2,000, where its master `stands`, by its standing action (`0x545E0E` to
/// `0x546007`, for a master of `+0x200` bit `0x40`; **hypothesis**: the heroes').
pub fn pulled(here: Spot, master: Spot, stands: bool) -> bool {
    stands && (master - here).length() > PULLED
}

/// Whether a creature at `foe` that comes at a follower's master at `master` sends the follower
/// at it (`0x4E0010`): within [`DEFENDS`] of the master, [`DEFENDS_AT_RANGE`] for one that alerts
/// from afar (`afar`, [`alerts_from_afar`]).
pub fn defends(master: Spot, foe: Spot, afar: bool) -> bool {
    let within = if afar { DEFENDS_AT_RANGE } else { DEFENDS };
    (foe - master).length().round() < within
}

/// Whether a creature coming at a follower's master alerts the follower from afar ([`defends`],
/// `0x4E0084`–`0x4E00B5`): one with a ranged weapon in a hand (`ranged`, `0x54A2A0`), of a mark
/// with any bit of [`DEFENDS_MARKS`] (`mark`) or of a scripts' spell (`spell`, `+0x2B6` not 0).
pub fn alerts_from_afar(ranged: bool, mark: u16, spell: u8) -> bool {
    ranged || mark & DEFENDS_MARKS != 0 || spell != 0
}

/// The foe that a strike by `attacker` at a follower's master at `master` sends each of its
/// followers not fighting at (the event 5's handler's tail, `0x535E8F`; docs/re/ai.md, "Its
/// foes", #4131): the second nearest of the hero's hostiles, `second`, where it stands within 300
/// of the master, else the attacker.
pub fn answers_strike<T>(master: Spot, attacker: T, second: Option<(T, Spot)>) -> T {
    match second {
        Some((foe, at)) if (at - master).length().round() < ANSWERS_WITHIN => foe,
        _ => attacker,
    }
}

/// What a child does by its roll of 20 (`0x4F2AD7`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Child {
    /// It runs to the point, and its playmates follow it.
    Plays(Spot),
    /// It follows the hero at a run.
    FollowsHero,
    /// It turns to the hero and stands.
    LooksUp,
    /// It runs to the point by the hero.
    RunsUp(Spot),
    /// It runs from the Daemon to the point.
    Flees(Spot),
    /// It turns to the hero and says the line.
    Speaks(&'static str),
    /// The hero shoos it: it runs off to the point.
    Shooed(Spot),
    /// The hero holds it off from afar: it stays.
    Stays,
}

/// What a child at `here` does by its roll, the hero at `hero` the Daemon or not, and on a
/// settlement's ground (`in_settlement`) or not (`0x4F2AD7`): before the Daemon it runs 700 away
/// from it, within 400 more (`0x539F60`); in one case of 13, or with the hero off a settlement's
/// ground, it plays: within 800 of home a point within 400 of itself, farther than 1,000 a point
/// 800 toward home, else one within 400 of home; else, the hero standing with Shift held
/// (`shoos`), within 500 it runs off to a point within 400 of itself, and farther it stays (#1364);
/// else it follows the hero from farther than 349, and nearer, within 200 in one case of nine,
/// turns to it and says one of its 35 lines at random, else turns to it, but in one case of 15
/// runs to a point 150 from it at random.
pub fn child(
    mind: &Mind,
    here: Spot,
    (hero, daemon, shoos): (Spot, bool, bool),
    in_settlement: bool,
    rng: &mut impl Dice,
) -> Child {
    if daemon {
        let away = (here - hero).unit();
        return Child::Flees(about(here + away * FLEES_DAEMON, WANDERS, rng));
    }
    if rng.below(13) == 0 || !in_settlement {
        let from_home = (mind.home - here).length();
        let to = if from_home <= PLAYS_NEAR {
            about(here, PLAYS_ABOUT, rng)
        } else if from_home > PLAYS_FAR {
            here + (mind.home - here).unit() * PLAYS_NEAR
        } else {
            about(mind.home, PLAYS_ABOUT, rng)
        };
        return Child::Plays(to);
    }
    let d = (hero - here).length();
    // The hero standing (its action not 1, `0x547060`) with Shift held (`GetAsyncKeyState`).
    if shoos && d < SHOOED_WITHIN {
        return Child::Shooed(about(here, SHOOED_ABOUT, rng));
    }
    if d > GATHERS {
        if shoos {
            Child::Stays
        } else {
            Child::FollowsHero
        }
    } else if rng.below(9) == 0 && d < LOOKS_UP {
        let index = usize::try_from(rng.below(35)).unwrap_or(0);
        Child::Speaks(CHILD_LINES[index % CHILD_LINES.len()])
    } else if rng.below(15) != 0 {
        Child::LooksUp
    } else {
        let degrees = f32::from(u16::try_from(rng.below(360)).unwrap_or(0));
        Child::RunsUp(hero + Spot::new(RUNS_UP, 0.0).turned(degrees))
    }
}

/// Where a townsperson at `here` in danger runs from its threat at `threat` (`0x4F0BDA`):
/// without a door to go in by, 700 away from it along the line, within 100 more along each axis
/// (`0x4F0F5E`).
pub fn runs_from(here: Spot, threat: Spot, rng: &mut impl Dice) -> Spot {
    let away = (here - threat).unit();
    about(here + away * RUNS_FROM, RUNS_ASTRAY, rng)
}

/// Whether the hero at `hero`, the Daemon or not, is the Daemon near a townsperson at `here`:
/// within [`DAEMON_NEAR`] of it (`0x4F0C2E`), whatever its count ([`daemon_danger`]).
pub fn daemon_near(daemon: bool, here: Spot, hero: Spot) -> bool {
    daemon && (hero - here).length() < DAEMON_NEAR
}

/// Whether the Daemon near puts a townsperson in danger: while the hero's count of its quests'
/// rewards is below [`FEARED_BELOW`] (`0x4F0C65`).
pub fn daemon_danger(near: bool, quests: u16) -> bool {
    near && quests < FEARED_BELOW
}

/// The colour of an onlooker's line before the Daemon, by the hero's count of its quests' rewards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shade {
    /// Its fear, below [`FEARED_BELOW`].
    Red,
    /// From [`FEARED_BELOW`] to below [`CHEERED_FROM`].
    Yellow,
    /// From [`CHEERED_FROM`] on.
    Green,
}

/// What a townsperson deciding before the Daemon does besides its evening's way.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Onlooks {
    /// The line it shows over itself, the key of one of the game's texts, and its colour.
    pub line: Option<(String, Shade)>,
    /// Where it walks up to the Daemon in place of its evening's way.
    pub walks_up: Option<Spot>,
}

/// What a townsperson on a free cell before the Daemon at `daemon` does as it decides, by the
/// hero's count of its quests' rewards (`0x4F0DAC`–`0x4F1627`): in one case of
/// [`ONLOOKS_ROLL`] it shows a line, `DaeAh1` to `DaeAh6` red below [`FEARED_BELOW`]; above, in
/// two cases of three, `DaeAh1a` to `DaeAh6a` yellow, or from [`CHEERED_FROM`] `DaeAh1b` to
/// `DaeAh6b` green, and then it walks up to within 50 to 150 of her along each axis, a sign drawn
/// after each axis's distance.
pub fn onlooks(quests: u16, daemon: Spot, rng: &mut impl Dice) -> Onlooks {
    if rng.below(ONLOOKS_ROLL) != 0 {
        return Onlooks::default();
    }
    let shade = if quests < FEARED_BELOW {
        Shade::Red
    } else if rng.below(ONLOOKS_ROLL) == 0 {
        return Onlooks::default();
    } else if quests < CHEERED_FROM {
        Shade::Yellow
    } else {
        Shade::Green
    };
    let suffix = match shade {
        Shade::Red => "",
        Shade::Yellow => "a",
        Shade::Green => "b",
    };
    let line = format!("DaeAh{}{suffix}", 1 + rng.below(ONLOOKS_KEYS));
    let mut off = || {
        let size = u16::try_from(rng.below(WALKS_UP_ROLL))
            .map_or(WALKS_UP_NEAREST, |roll| WALKS_UP_NEAREST + roll);
        // An odd roll turns it toward the axis's lower side.
        let sign = if rng.below(2) == 1 { -1.0 } else { 1.0 };
        sign * f32::from(size)
    };
    let walks_up = (shade == Shade::Green).then(|| {
        let x = off();
        daemon + Spot::new(x, off())
    });
    Onlooks {
        line: Some((line, shade)),
        walks_up,
    }
}

/// Whether a townsperson indoors on a free cell leaves on the day's way, in [`EVENING_OUT`]
/// ticks of [`EVENING_ROLL`], or stands and rolls (`0x4F1AB9`).
pub fn leaves_by_day(rng: &mut impl Dice) -> bool {
    rng.below(EVENING_ROLL) < EVENING_OUT
}

/// The evening's way of a townsperson on a free cell ([`evening_way`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Evening {
    /// The way indoors: it walks among the cells under a building where it holds, or stands.
    Indoors(bool),
    /// It goes into the house of its door.
    GoesIn,
    /// It walks toward its door, to the point.
    Toward(Spot),
    /// Without a door, it wanders to the point.
    Wanders(Spot),
}

/// The evening's way of a townsperson at `here`, `inside` a building or not, the nearest door
/// at `door`, `danger` or not (`0x4F0F5E`), which it takes at dusk and by night, in danger or with
/// the Daemon near. Outdoors, in danger or in [`EVENING_OUT`] ticks of [`EVENING_ROLL`], it goes
/// into the house of the door, by stages of 700 toward it, within 150 more, from farther than
/// 1,000, and without a door it wanders within 400 of itself (`0x4F0F83`–`0x4F0F93`). Indoors, or
/// else, it takes the way indoors (`0x4F1883`): in [`INDOORS_WALKS`] ticks of [`INDOORS_ROLL`] it
/// walks among the cells under a building, else it stands.
pub fn evening_way(
    here: Spot,
    (inside, danger): (bool, bool),
    door: Option<Spot>,
    rng: &mut impl Dice,
) -> Evening {
    if inside || (!danger && rng.below(EVENING_ROLL) >= EVENING_OUT) {
        return Evening::Indoors(rng.below(INDOORS_ROLL) < INDOORS_WALKS);
    }
    match door {
        Some(door) if (door - here).length() > DOOR_FAR => {
            let toward = (door - here).unit();
            Evening::Toward(about(here + toward * DOOR_STAGE, DOOR_STAGE_ASTRAY, rng))
        }
        Some(_) => Evening::GoesIn,
        None => Evening::Wanders(about(here, WANDERS, rng)),
    }
}

/// Where a creature at `here` that shares its cell parts to (`0x544890`): within 100 of its home
/// when the original's measure of its distance from home lies between 30 and 400, else within
/// 100 of itself. The measure takes, of each point, its y from its x (`0x545B30`), not the home
/// from the creature, and gives up past ±32,000, so that a creature parts about itself but near
/// the world's diagonal.
pub fn parting(home: Spot, here: Spot, rng: &mut impl Dice) -> Spot {
    let (a, b) = (here.x - here.y, home.x - home.y);
    let measure = (a * a + b * b).sqrt();
    let measured = a.abs() <= 32_000.0 && b.abs() <= 32_000.0;
    if measured && measure > 30.0 && measure < 400.0 {
        about(home, PART, rng)
    } else {
        about(here, PART, rng)
    }
}

/// Truncates a world coordinate offset to whole units (`0x84A1F4`).
#[expect(
    clippy::cast_possible_truncation,
    reason = "world offsets in units fit in i64"
)]
fn whole_units(value: f32) -> i64 {
    value.trunc() as i64
}

/// Converts a whole world offset back to float units.
fn units_f32(value: i64) -> f32 {
    narrow(f64::from(i32::try_from(value).unwrap_or(0)))
}

/// Where a wild animal at `here` runs from `fear` (`0x4F02A4`–`0x4F0339`): whole draws (`0x443B20`,
/// `crate::drops::between`) in order (x's along, x's across, y's along, y's across), with no draw
/// where both bounds are 0.
pub(super) fn flight<D: Dice>(here: Spot, fear: Spot, rng: &mut D) -> Spot {
    let (dx, dy) = (whole_units(here.x - fear.x), whole_units(here.y - fear.y));
    let (ax, ay) = (dx.abs(), dy.abs());
    let along_x = dx.signum() * crate::drops::between(ax / 2, ax * 2, rng);
    let across_x = crate::drops::between(0, ay, rng) - ay / 2;
    let along_y = dy.signum() * crate::drops::between(ay / 2, ay * 2, rng);
    let across_y = crate::drops::between(0, ax, rng) - ax / 2;
    here + Spot::new(units_f32(along_x + across_x), units_f32(along_y + across_y))
}

/// Where a wild flyer at `here` takes off to from `fear` nearer than 200 (`0x4F03CA`–`0x4F0451`):
/// along each axis away from it by five times a whole number at random between half and twice its
/// distance along that axis (`0x443B20`), and 400 times that axis's distance over the whole
/// distance (at least 1), truncated toward 0 (`0x84A1F4`); the run's draw across is not made.
pub fn take_off<D: Dice>(here: Spot, fear: Spot, rng: &mut D) -> Spot {
    let (dx, dy) = (whole_units(here.x - fear.x), whole_units(here.y - fear.y));
    let whole = Spot::new(units_f32(dx), units_f32(dy))
        .length()
        .round()
        .max(1.0);
    let mut along = |offset: i64| {
        let abs = offset.abs();
        let away = units_f32(offset.signum() * crate::drops::between(abs / 2, abs * 2, rng))
            * TAKE_OFF_RUNS;
        away + TAKE_OFF_LINE * units_f32(abs) / whole
    };
    let rx = along(dx);
    let ry = along(dy);
    Spot::new((here.x + rx).trunc(), (here.y + ry).trunc())
}

/// A walk's gait ([`Mind::gait`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gait {
    Walks,
    Runs,
    Flies,
}

/// A flyer's height over the ground after `seconds` from `height` (`0x5941A0`), `flying`
/// ([`Mind::flying`]) and `moving` or not, `high` its height aloft ([`flies_up_to`]): flying and
/// moving, below `high` it climbs at [`CLIMBS`] a second, else it is at `high`, down to it at
/// once from above (`0x59670E`); flying and standing it comes down at [`CLIMBS`], and once that
/// step reaches the ground it is there (`0x598FD2`): `None`, where a flyer that [`lands`] lands,
/// its flying over and its idle clip played; not flying, it is on the ground at once, as its
/// death sets it down (`0x44D520`).
pub fn climbs(
    height: f32,
    (flying, moving): (bool, bool),
    (seconds, high): (f32, f32),
) -> Option<f32> {
    let step = CLIMBS * seconds;
    match (flying, moving) {
        (true, true) if height < high => Some(height + step),
        (true, true) => Some(high),
        (true, false) if height > step => Some(height - step),
        _ => None,
    }
}

/// A creature's height over the ground after `seconds` from `height` as it comes down with its
/// flying taken (`0x596B3D`: at [`CLIMBS`] a second, a hornet's at 220), `None` once that step
/// reaches the ground (#2577).
pub fn descends(height: f32, creature: u32, seconds: f32) -> Option<f32> {
    let rate = if casts::HORNETS.contains(&creature) {
        HORNETS_DESCEND
    } else {
        CLIMBS
    };
    let step = rate * seconds;
    (height > step).then_some(height - step)
}

/// How fast a hornet whose flying is taken comes down (`0x596C63`).
const HORNETS_DESCEND: f32 = 220.0;

/// How high a flyer of type `creature` flies over the ground as it moves (`0x596600`):
/// [`FLIES_HIGH`], 60 for the Daemon's type 9, at most half the whole distance to its target
/// while it fights it in melee (its AI's state 4 with a target `+0x104`, `0x5370B0`), `aims`;
/// none for the bats, whose clips fly.
pub fn flies_up_to(creature: u32, aims: Option<f32>) -> f32 {
    if BATS.contains(&creature) {
        return 0.0;
    }
    let high = if creature == DAEMONS_TYPE {
        DAEMONS_TYPE_HIGH
    } else {
        FLIES_HIGH
    };
    // The whole distance halved, its fraction dropped (`SHR 1`).
    aims.map_or(high, |distance| high.min((distance.max(0.0) / 2.0).floor()))
}

/// Whether a flyer of type `creature` lands where its flight comes down to the ground, its
/// flying over (`0x598FDD`): every type but the Daemon's type 9, the hornets and the bats, which
/// keep flying on the ground ([`KEEP_FLYING`], #2569).
pub fn lands(creature: u32) -> bool {
    !KEEP_FLYING.contains(&creature)
}

/// What a peaceful creature awake does now by its behaviour, standing at `here` (`0x4EF150`): a
/// wild animal (flags `0x40`, `0x80`) runs from the nearest it fears, `fear`, the hero among them
/// ([`Mind::nearest_feared`], [`flight`]), walks back within 50 of home from farther than 380
/// along an axis, and strolls within 100 of home by chance; a farm animal (`0x10`, `0x20`) steps
/// away from the nearest it fears, to the point beyond itself, and strolls within 150 of home; a
/// guard (`0x4000`) strolls within 200 of its post by chance, where one with a dialogue does
/// nothing (`0x4F00BB`), else walks back to it from farther than 90 along an axis. The animals decide only standing, a guard
/// walking to `walking` too, at every tick whatever its action (`0x4EE030` tests the action
/// `+0x150` for the animals alone; #608): so a guard on a stroll farther than 90 turns back to
/// its post and strays hardly a tick's walk beyond it. The walk's target and why it walks.
pub(super) fn behaviour(
    mind: &Mind,
    here: Spot,
    fear: Option<Spot>,
    (strolls, walking): (bool, Option<Spot>),
    rng: &mut impl Dice,
) -> Option<(Spot, Why)> {
    if walking.is_some() && mind.flags & GUARD == 0 {
        return None;
    }
    if mind.flags & (WILD | WILD_TOO) != 0 {
        if let Some(fear) = fear {
            return Some((flight(here, fear, rng), Why::Flees));
        }
        let from_home = (here - mind.home).abs();
        if from_home.x > ROAMS || from_home.y > ROAMS {
            return Some((about(mind.home, BACK, rng), Why::GoesBack));
        }
        return strolls.then(|| (about(mind.home, STROLL_WILD, rng), Why::Strolls));
    }
    if mind.flags & (FARM | FARM_LOOSE) != 0 {
        if let Some(fear) = fear {
            return Some((here + (here - fear), Why::StepsAway));
        }
        return strolls.then(|| (about(mind.home, STROLL_FARM, rng), Why::Strolls));
    }
    if mind.flags & GUARD != 0 {
        if strolls {
            return (!mind.dialogue).then(|| (about(mind.home, STROLL_GUARD, rng), Why::Strolls));
        }
        let from_post = (here - mind.home).abs();
        let back = from_post.x > POST || from_post.y > POST;
        return (back && walking != Some(mind.home)).then_some((mind.home, Why::GoesBack));
    }
    None
}

/// The hero's band, in which it strikes, `R + 45` (`0x4E0300` for a hero), `R` the reach of the
/// hero and its target ([`reach`]).
const HERO_BAND: f32 = 45.0;

/// How far a creature's hit lands, times its band's upper bound: the reach of the striker and
/// its target ([`reach`]) and [`BAND`] (the float at `0x890768`).
pub const CREATURE_HITS_WITHIN: f32 = 3.0;

/// How far a player's hit lands, times its band's upper bound: the reach of the hero and its
/// target ([`reach`]) and the hero's band (the float at `0x8909A8`).
pub const HERO_HITS_WITHIN: f32 = 1.5;

/// The share of its distance within which a striker of a big type lands a hit (the float at
/// `0x890F68`, `0x4EA277`–`0x4EA29B`).
pub const BIG_HITS_WITHIN: f32 = 0.357;

/// The slot above which a defending slot is played as a parry (`0x4E4ECF`–`0x4E4F85`;
/// docs/re/fight.md, "Melee: the AI's state 4"): one at or below it is a standing slot that the
/// slots' table fell back on, or the small spider's walk.
pub const PARRY_SLOTS_ABOVE: u16 = 27;

/// Whether the hero, its attack aimed at a point `distance` away on the ground, comes on toward
/// it (`0x6172C0`, the AI's state 4 for a hero): farther than its band about the reach `reach`
/// (`0x4E1367`–`0x4E1387`, `0x4E4536`–`0x4E4562`, rounded to the nearest whole unit by
/// `0x4B2350`), or on another level than its target's (`levels_meet`, the layer and the floor,
/// `0x4E1DE8`–`0x4E1E12`; docs/re/fight.md, "Across a building's levels"), unless it strikes at
/// once, where it stands; else it stops, turns to it and strikes.
pub fn hero_comes_on(at_once: bool, distance: f32, reach: u32, levels_meet: bool) -> bool {
    !at_once && (distance.round() > units(reach) + HERO_BAND || !levels_meet)
}

/// Whether the hero's melee come-on walk ends between world ticks (`0x5987E8`–`0x5989C1`,
/// `0x59892D`–`0x598936`, mode 15 with stop distance `R` written at `0x4E207D`–`0x4E2089`;
/// docs/re/fight.md, "Where a creature that comes on stops"; docs/re/movement.md, "Searching
/// again (`0x4F4770`)"): strictly nearer than the reach `reach` (`distance.round() < R`, 45 units
/// inside the hero's strike band) on the target's level (`levels_meet`, docs/decisions/fight.md,
/// "A target on another floor is come at on its floor").
pub fn hero_come_on_arrives(distance: f32, reach: u32, levels_meet: bool) -> bool {
    levels_meet && distance.round() < units(reach)
}

/// Where the hero at `here`, moving (`moving`) as a tick finds it in its melee, coming on to
/// its target at `target` of the reach `reach` ([`reach`]), pushes that target as it strikes at
/// once: nearer than its band's lower bound, `R − 15`, their distance a whole number rounded to
/// the nearest, to the point [`push_off`] gives (the heroes' class moving in the sub-state 2,
/// `0x4E4589`–`0x4E4672`; docs/re/fight.md, "Stepping off its target", #4156); none where it
/// stands or is not so near.
pub fn hero_pushes(moving: bool, here: Spot, target: Spot, reach: u32) -> Option<Spot> {
    let reach = units(reach);
    (moving && (target - here).length().round() < reach - BAND)
        .then(|| push_off(here, target, reach))
}

/// How far the hero with a ranged weapon shoots from where it stands, and how near it comes on to
/// its target from farther (the AI's state 8 for a hero, **hypothesis**: the archers' band's far
/// edge and their stop, `0x4DBFC0`; the original's Wood Elf shot at once from 107 and from 537,
/// #784).
pub const HERO_SHOOTS_WITHIN: f32 = 800.0;
pub const HERO_COMES_ON_TO: f32 = 450.0;

/// Whether the hero with a ranged weapon, its target `distance` away, comes on toward it rather
/// than shooting: farther than [`HERO_SHOOTS_WITHIN`] where it stands, or, coming on already
/// (`coming`), until it is within [`HERO_COMES_ON_TO`]; a shot at once is where it stands.
pub fn hero_comes_on_to_shoot(at_once: bool, distance: f32, coming: bool) -> bool {
    let within = if coming {
        HERO_COMES_ON_TO
    } else {
        HERO_SHOOTS_WITHIN
    };
    !at_once && distance > within
}

/// The creatures' class of the heroes' types (`0x426650`, the class record's `+4`): the only
/// creatures that take a strike's second hit ([`hit_due`]).
pub const HEROES_CLASS: u8 = 1;

/// Whether a strike's next hit is due (`0x4EA1F0`, of the hero's attack action 3, `0x4E4CF0`,
/// and a creature's), `done` of its clip played and `struck` hits sent, by the clip's
/// `fractions` and the class of what the striker holds `class`: the first at its first fraction,
/// 0.5 for one of 0; a second where it hits twice ([`hits_twice`]), at its second fraction, or at
/// the next step after the first where the clip has none, for a striker of the heroes' class
/// alone, `heroes` ([`HEROES_CLASS`]): any other leaves the step as soon as its first is marked
/// (`0x4E6744`, `0x4E726C`; docs/re/fight.md, "The second hit is the heroes' class's alone").
pub fn hit_due([first, second]: [f32; 2], struck: u8, done: f32, class: u8, heroes: bool) -> bool {
    match struck {
        0 => done >= first_hit_at(first),
        1 => heroes && hits_twice(second, class) && done >= second,
        _ => false,
    }
}

/// The share of a strike's clip at which its first hit is due ([`hit_due`]): its first fraction
/// `first`, 0.5 for one of 0 or below (`0x4EA1F0`).
pub fn first_hit_at(first: f32) -> f32 {
    if first > 0.0 { first } else { 0.5 }
}

/// Whether a strike hits twice (`0x4EA1F0`): where its clip has a second fraction `second`, or
/// its striker holds two weapons, the class [`crate::fight::TWO_WEAPONS_CLASS`].
pub fn hits_twice(second: f32, class: u8) -> bool {
    second > 0.0 || class == crate::fight::TWO_WEAPONS_CLASS
}

/// The most to which the hero's shot that goes on raises its chain `+0x210`, the factor of its
/// shots' rate (`0x4DFC8D`, docs/re/fight.md, "The archers").
pub const HELD_SHOT_CHAIN: f32 = 1.5;

/// How much of its clip, in seconds, is left at most as the hero's shot goes on (`0x4DFC8D`,
/// docs/re/fight.md, "The archers").
pub const HELD_SHOT_LEFT: f32 = 0.1;

/// Whether the hero's shot, its button held or asked again, goes on at a tick with `left` seconds
/// of its clip left: less than [`HELD_SHOT_LEFT`] (`0x4DFC8D`; seen with the button held, #3563),
/// so every `7/8·L − 0.1` s of a clip `L` long or at the first tick after.
pub fn held_shot_goes_on(left: f32) -> bool {
    left < HELD_SHOT_LEFT
}

/// The chain after the hero's shot that goes on raises `chain`: 0.1 more while it is below
/// [`HELD_SHOT_CHAIN`], in single precision, so five raises from 1.0, the last to 1.5000001, which
/// is not below it (`0x4DFC8D`; seen 77 goings on in two holds, #3563); the going on's own rate
/// takes the chain before the raise (`0x4DF17D`–`0x4DF199`).
pub fn held_shot_chain(chain: f32) -> f32 {
    if chain < HELD_SHOT_CHAIN {
        chain + 0.1
    } else {
        chain
    }
}

/// The most to which a call to fight in mid-shot, a Ctrl click on the ground among them, raises the
/// hero's chain: the state 8's decision, finding the shot playing, raises it by 0.1 while it is
/// below this (`0x4DC51A`, the floats `0x890ED8` and `0x8907DC`; docs/re/fight.md, "The shots'
/// chain"; seen, #3568, #3577).
pub const GROUND_SHOT_CHAIN: f32 = 1.7;

/// How far a shot's target stands, beyond which the shot's start sends its shooter back to its
/// decision at range (`0x4DCDE7`–`0x4DCE51`, [`Mind::starts_shot`]).
pub const FAR_SHOT: f32 = 1_000.0;

/// The art that a dryad of the mark `0x20E` far from its target orders at a decision, at a
/// roll of 1 of [`casts::DRYADS_ART_ONE_IN`]: the first of [`casts::DRYADS_ARTS`] in one case of
/// three, else the second or the third by a coin (`0x4D88EA`–`0x4D8976`); none at another roll.
pub(super) fn dryads_far_art(rng: &mut impl Dice) -> Option<u16> {
    if rng.below(casts::DRYADS_ART_ONE_IN) != 1 {
        return None;
    }
    Some(if rng.below(3) == 0 {
        casts::DRYADS_ARTS[0]
    } else {
        casts::DRYADS_ARTS[1 + usize::from(rng.below(2) != 0)]
    })
}

/// The chain after a Ctrl click on the ground in mid-shot raises `chain`: 0.1 more while it is
/// below [`GROUND_SHOT_CHAIN`], in single precision, so that 1.6000001 rises to 1.7000001, which
/// is not below it (`0x4DC51A`; seen, #3568).
pub fn ground_shot_chain(chain: f32) -> f32 {
    if chain < GROUND_SHOT_CHAIN {
        chain + 0.1
    } else {
        chain
    }
}

/// Where in its clip of `length` seconds the hero's shot that goes on plays again: an eighth in,
/// its end seven eighths of its length on, so that its arrow leaves `(a − 1/8)·L` after; from its
/// start for a shot of the effect 17 or of a gun, `whole` (`0x4DFC8D`, docs/re/fight.md, "The
/// archers").
pub fn held_shot_restart(length: f32, whole: bool) -> f32 {
    if whole { 0.0 } else { length / 8.0 }
}

/// The turn from a strike to the next that the held button asks for, in seconds at an attack
/// speed's factor of 1: the hit's tick queues the next strike's clip with 0.2 (`0x5491F0`, called
/// by the attack action 3's sub-state 1, `0x4E4CF0`), which it keeps over the attack speed's factor
/// and the creature's `+0x2C9`, 1.0 (`+0x221`), and the next clip starts as the strike's has that
/// much left (observed, #707).
pub const STRIKE_TURN: f32 = 0.2;

/// Whether the hero's strike gives way to the next that the held button asks for, `struck` hits
/// sent of the clip's `fractions` and `left` seconds left of its clip at the attack speed's factor
/// `speed`, the hero holding the class `class`: once its hits are struck, the first and a second
/// where it hits twice ([`hits_twice`]), and what is left is at most [`STRIKE_TURN`] over
/// `speed`, so that the Seraphim's one-handed strikes, 1.9 s at 1.54 times the game's speed of
/// 1.25, come 0.86 s apart rather than 0.99 (#707).
pub fn strike_gives_way(
    [_, second]: [f32; 2],
    struck: u8,
    (left, speed): (f32, f32),
    class: u8,
) -> bool {
    let hits = if hits_twice(second, class) { 2 } else { 1 };
    struck >= hits && left <= STRIKE_TURN / speed
}

/// Which of a hero's `count` attack clips a strike plays (`0x5467A0`'s heroes' case of the action
/// 4, docs/re/motions.md, "The heroes' own cases"; #3893): with more than one, a roll `first` of
/// `rand()/32767` at most 0.2 takes one of the others at even odds by a second such roll `second`,
/// `1 + ⌊second · (count − 1)⌋`, held to the last where the original's one roll in 32,768 runs past
/// it (docs/decisions/fight.md, "The hero's attack clip of the 1-in-32768 roll"); any other roll
/// the first, so that the first plays four times in five. `second` is asked only where `first`
/// takes the others.
pub fn hero_attack(count: usize, first: f32, second: impl FnOnce() -> f32) -> usize {
    if count < 2 || first > 0.2 {
        return 0;
    }
    let others = u16::try_from(count - 1).unwrap_or(u16::MAX);
    let at = (second() * f32::from(others)).floor();
    // Truncated toward zero, the roll at most 1: at most `others` (`_ftol`).
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a share of the others' count, from 0 to it"
    )]
    let at = at.clamp(0.0, f32::from(others) - 1.0) as usize;
    1 + at
}

/// The attack slots that the clips' chooser fixes for some types ([`fixed_attack_slot`]).
pub const FIXED_ATTACK_SLOTS: [u16; 3] = [79, 80, 84];

/// The attack slot that the clips' chooser fixes for a creature of the type `kind` holding what
/// is of `class`, whether its model has the slot or not (`0x5467A0` at `0x546BCE`–`0x546C47`;
/// docs/re/motions.md, "The other cases"; #3894): the barbarian 315 and the warriors 689 and 690
/// holding the class 4 or nothing the slot 84; the dragons 52, 74, 88 and 100 to 103 the slot 80;
/// the fire ghoul 73 the slot 79. None for any other, which strikes by its class's slots.
pub fn fixed_attack_slot(kind: u32, class: u8) -> Option<u16> {
    match kind {
        315 | 689 | 690 if matches!(class, 0 | 4) => Some(84),
        52 | 74 | 88 | 100..=103 => Some(80),
        73 => Some(79),
        _ => None,
    }
}

/// The slots whose clips stand in for the slot `slot` where a model lacks it, the first of them
/// that the model has (the models' clip getter `0x4118B0`, docs/re/motions.md, "Where the model
/// lacks the slot"): the slot 89, else 84, else 79 for a slot of 79 to 153; none outside them,
/// where nothing plays and the clip in play goes on.
pub fn stand_ins(slot: u16) -> &'static [u16] {
    if (79..=153).contains(&slot) {
        &[89, 84, 79]
    } else {
        &[]
    }
}

/// The factor that a motion's own `factor` (`MotionDesc +0x9C`, `floats_62[0]` of
/// `tables/motions.ron`) gives its clip's speed: the factor itself where it is not 1, at least
/// 0.8 and below 5.0, else 1 (`0x413610`, docs/re/movement.md, "The motions' own factors"), so
/// that the Mage's bow shoots at 1.4 times its rate and the riding crossbows at 0.8, and the
/// record 0's 0.6, which a slot that the model lacks reads, applies nothing.
pub fn motion_factor(factor: f32) -> f32 {
    if (0.8..5.0).contains(&factor) {
        factor
    } else {
        1.0
    }
}

/// Where in the world's tick a creature goes into its fight, which none orders an action: its
/// first walk, strike or shot waits for its own updates after it (docs/re/ai.md, "The ticks
/// before a fight acts", #4300).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    /// In its own update, its AI's switch run already: its idle state's take-up (`0x542B20`), a
    /// guard's attack and a follower's taking its master's target (the event `0x100` sent to
    /// itself, `0x4EF150`, `0x4F4044`), and a turned creature's where it waited for a foe.
    Own,
    /// By the behaviour of a turned creature (`0x4EFE3F`), whose idle state gave it the AI's state
    /// 2 at the tick before (`0x544303`): a tick more than [`Entry::Own`].
    Turned,
    /// In the update of the creature that sends it, its own coming after that one's: a group's
    /// alarm (`0x46AE70`), a strike's tail (`0x535C32`), a follower's alert (`0x4E0010`) and a
    /// struck master's call (`0x535E8F`), so that it decides in that tick.
    Sent,
    /// Between two ticks, in no creature's update: the hit of an arrow, a bolt, a hurled item or
    /// an effect's object.
    Between,
}

/// How many of the world's ticks after the tick of its entry `entry` a creature makes its fight's
/// first walk or strike, or with a `ranged` weapon in hand its first shot (`0x4E0300`,
/// `0x4DBFC0`): the melee decides at its first update after the entry and acts at the second,
/// the fight at range shoots at the first (docs/re/ai.md, "The ticks before a fight acts", #4289,
/// #4300).
pub fn entry_ticks(entry: Entry, ranged: bool) -> u8 {
    let melee = match entry {
        Entry::Own | Entry::Between => 2,
        Entry::Turned => 3,
        Entry::Sent => 1,
    };
    melee - u8::from(ranged)
}

/// What a creature gone into its fight, or whose melee is to decide again, does at a tick before
/// its decision acts ([`Mind::takes_up`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TakeUp {
    /// Its fight acts.
    Acts,
    /// It waits for its fight, a walk it began before going on.
    Waits,
    /// Its melee decides: it stands, a walk it began before stopped (seen, #4300).
    Decides,
}

/// How many ticks after the hero's look wakes a creature whose shot ended it shoots again, its
/// idle handler taking its target up in the look's own tick (`0x542B20`, `0x4E0300`, `0x4DBFC0`;
/// seen, #3312, #3572; docs/re/fight.md, "At range: the AI's state 8"): one with a `ranged`
/// weapon in hand, which takes the AI's state 8 at once, two without, which goes through the
/// melee state 4 first.
pub fn shot_wake(ranged: bool) -> u8 {
    if ranged { 1 } else { 2 }
}

/// The blend over which a creature's shot's end starts its standing clip anew at the rate 1.0
/// (`0x4DCB80`'s sub-state 2 through `0x593320`; seen 0.2 s, #3303), in seconds.
pub const SHOT_END_BLEND: f32 = 0.2;

/// Whether a creature whose shot ended searches a way to its target `woken` world's ticks after
/// the hero's look woke it: its idle handler's search as it takes its target up, in the look's
/// own tick, for one with no `ranged` weapon in hand (`0x4F7710` at `0x544217`; seen, #3572;
/// docs/re/motions.md, "Where the model lacks the slot", #3562), which sets the clip in play to
/// its pace's rate (`0x4F75F0`).
pub fn searches_after_shot(woken: u8, ranged: bool) -> bool {
    !ranged && woken == 0
}

/// The wakes that reach a creature dormant after its shot at a tick of its decisions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShotWakes {
    /// Whether its own timer or the hero's look through its gate woke it at this tick's thought
    /// ([`Mind::woken_after_shot`]).
    pub woken: bool,
    /// Whether its target is the hero, held by a knock-down or downed, with no foe of its own: a
    /// wake that finds it so ends its take-up, the creature dormant still (`0x543E93`).
    pub held: bool,
    /// Whether it rides: its horse wakes it in its shot's end's tick, and it takes its target up
    /// at the next, the first that finds the shot ended, whatever the look (`0x54443E`–
    /// `0x5444AC`; docs/re/fight.md, "A rider at range").
    pub rides: bool,
    /// Whether its group's alarm that carries no target roused it, which wakes it as the look
    /// does.
    pub roused: bool,
    /// Whether a fidget's clip plays: a wake that finds it so is lost, its idle handler leaving
    /// it dormant ([`Mind::loses_wake`]).
    pub fidgets: bool,
}

/// A creature's step after its shot at a tick of its decisions ([`after_shot`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AfterShot {
    /// The ticks since its wake, none while it stands dormant.
    pub woken: Option<u8>,
    /// Whether it searches a way to its target at this tick ([`searches_after_shot`]).
    pub searches: bool,
    /// Whether its wait is over and it decides again at this tick ([`shot_wake`]).
    pub decides: bool,
}

/// The step of a creature dormant after its shot, `woken` ticks since its wake or none before
/// it, at a tick of its decisions with the wakes `wakes` and a `ranged` weapon in hand or not.
/// A wake that takes its target up, its horse or its group's alarm starts the count at 0, unless
/// it fidgets, which then goes on a tick at each step; it searches a way and decides again as its count reaches
/// [`searches_after_shot`] and [`shot_wake`] (docs/re/fight.md, "At range: the AI's state 8").
pub fn after_shot(woken: Option<u8>, wakes: ShotWakes, ranged: bool) -> AfterShot {
    let taken_up = wakes.woken && !wakes.held;
    let woken = match woken {
        None if !wakes.fidgets && (taken_up || wakes.rides || wakes.roused) => 0,
        None => return AfterShot::default(),
        Some(ticks) => ticks.saturating_add(1),
    };
    AfterShot {
        woken: Some(woken),
        searches: searches_after_shot(woken, ranged),
        decides: woken >= shot_wake(ranged),
    }
}

/// Whether a search of a way `elapsed` seconds after a shot's end started the standing clip anew
/// finds that clip in play, its blend over, and sets it to the pace's rate; before, the clip
/// blending out takes the rate, and the standing clip plays on at 1.0 (`0x4F75F0` leaves a clip
/// coming in, `+0x235`; seen 2026-11-23, #3473: 284 of the ice druid's 651 stances).
pub fn search_paces(elapsed: f32) -> bool {
    elapsed >= SHOT_END_BLEND
}

/// Whether a shot's arrow leaves, `done` of its clip played, `a` the clip's first fraction
/// (`MotionDesc +0xA0`, `0x4DD90E`): once what is left of the clip is at most `1 − a` of it, at
/// once for an `a` of 0, at the half for one of 1 or more ([`loose_at`]).
pub fn looses(a: f32, done: f32) -> bool {
    done >= loose_at(a)
}

/// The share of a shot's clip at which its arrow leaves, `a` the clip's first fraction
/// (`MotionDesc +0xA0`, `0x4DD90E`): `a`, 0 for an `a` below 0, the half for one of 1 or more.
pub fn loose_at(a: f32) -> f32 {
    if a >= 1.0 { 0.5 } else { a.max(0.0) }
}

/// How many ticks after its arrow or its bolts a shot that plays a clip ends (`0x4DCB80`'s
/// sub-state 2, `0x4DFD47`; seen, #3312).
pub const SHOT_ENDS_AFTER: u8 = 2;

/// Whether a creature's strike or shot takes its step at this frame (`0x4EA1F0`, `0x4DD8DF`): at
/// a tick of the world (`tick`), or for a strike, not a `shot`, as its clip ends between two
/// (`finished`), which the next tick's thought then sees; a shot at a tick alone (#4315).
pub fn strike_steps(shot: bool, tick: bool, finished: bool) -> bool {
    tick || (!shot && finished)
}

/// Whether a creature's strike or shot ends at this frame: a strike with its clip (`finished`), a
/// shot at the `shot`th tick after its arrow or its last bolt (`after`) alone ([`SHOT_ENDS_AFTER`],
/// a shot of bolts its [`crate::arts::Bolt::ends_after`]), whatever is left of its clip, a clip
/// played out before then holding its last pose (`0x4DFD47`; seen, #3312, #4315).
pub fn strike_ends(shot: Option<u8>, after: u8, finished: bool) -> bool {
    match shot {
        Some(ends_after) => after >= ends_after,
        None => finished,
    }
}

/// Whether a hit lands on a target `distance` away on the ground (`0x4EA1F0`, called at
/// `0x4E6706`–`0x4E6726` and `0x4E7407`–`0x4E7421`): within the whole part of
/// [`HERO_HITS_WITHIN`] times a `hero`'s band's upper bound over the reach `reach`, else of
/// [`CREATURE_HITS_WITHIN`] times a creature's, a `big` striker's within the whole part of
/// [`BIG_HITS_WITHIN`] of that.
pub fn hit_lands(distance: f32, reach: u32, hero: bool, big: bool) -> bool {
    let within = if hero {
        HERO_HITS_WITHIN * (units(reach) + HERO_BAND)
    } else {
        CREATURE_HITS_WITHIN * (units(reach) + BAND)
    }
    .trunc();
    let within = if big {
        (BIG_HITS_WITHIN * within).trunc()
    } else {
        within
    };
    distance <= within
}

/// The parry at the start of a creature's strike (`0x4E4ECF`–`0x4E4F85`; docs/re/fight.md,
/// "Melee: the AI's state 4"): a strike that `chains` never parries; one at a target that
/// `fights`, in a straight `line` to it, is a parry in one case of four (`roll`, `rand() & 3`,
/// drawn only then), where its defending `slot` lies above [`PARRY_SLOTS_ABOVE`]: the slot it
/// plays.
pub fn parry(
    chains: bool,
    fights: bool,
    line: impl FnOnce() -> bool,
    roll: impl FnOnce() -> u32,
    slot: Option<u16>,
) -> Option<u16> {
    (!chains && fights && line() && roll() == 1)
        .then_some(slot)
        .flatten()
        .filter(|&slot| slot > PARRY_SLOTS_ABOVE)
}

/// Whether the hero's attack ends with the strike that ends: a strike at once or in the air is
/// one, a click elsewhere ends it, and so does its target's death (not `alive`); else it strikes
/// again while the player asks for it (`asked`: the button that sent it still held, or a click
/// since the strike began), as the original's attack action keeps its first half while the button
/// is held, starting the next strike at the hit ([`strike_gives_way`]), and starts it anew at a
/// click during its second (#705).
pub fn attack_ends(at_once: bool, ends: bool, alive: bool, asked: bool) -> bool {
    at_once || ends || !alive || !asked
}
