//! The Dwarf's arts (docs/re/arts.md, "The Dwarf's"): his guns' arts and the classes of what he
//! holds ([`executors_class`], [`gun_rundum_gathers`]), his frenzy ([`berserk`], [`frenzy_rises`]),
//! the cannon worn ([`wants_cannon`]), the sweep ([`sweep_reaches`]), the guns' damages and the
//! flamethrower's, the mortar's and the cannon's ways ([`gun_damage`], [`mortar_point`],
//! [`cannon_run`], [`cannon_damages`]) and the hurl ([`hurl_speed`]).

use super::*;

/// The Dwarf's `Hardhit` 1079 (the family 1001), firing a gun he holds (`0x515298`).
pub const DWARF_HARDHIT: u16 = 1079;
/// The Dwarf's 1083, which throws its target ([`Style::Hurl`]).
pub const HURL: u16 = 1083;
/// The Dwarf's 1084, which strikes its target and those about it ([`Style::Sweep`]).
pub const SWEEP: u16 = 1084;
/// The Dwarf's `Attacke` 1080 (the family 1002), firing a gun he holds (`0x514E8F`).
pub const DWARF_ATTACKE: u16 = 1080;

/// The Dwarf's war cry 1089 (`Kriegsschrei`), whose start makes its look and its sign, and whose
/// effects' key his followers' renewal seeks (`0x51630A`).
pub const WAR_CRY: u16 = 1089;

/// The Dwarf's guns' classes of what he holds (`0x546F80` with the flag 1; docs/re/arts.md, "The
/// Dwarf's"): his pistols' 13 and his muskets' 14, which the order's call reads as 12 (a
/// crossbow's) without the flag.
pub const PISTOL: u8 = 13;
pub const MUSKET: u8 = 14;

/// The class of what the Dwarf holds as his executor and the order of his gun arts read it
/// (`0x546F80` with the flag 1, `0x51847F`, `0x51551D`), of the class without the flag `class`
/// (`motions::class`) and whether he holds a gun (`gun`): a musket's [`MUSKET`], which the
/// class without the flag gives as 12, a crossbow's; any other as it is.
pub fn executors_class(class: u8, gun: bool) -> u8 {
    if gun && class == 12 { MUSKET } else { class }
}

/// Whether the art `art` is one of the Dwarf's own three that his gun fires ([`DWARF_RUNDUM`],
/// [`DWARF_HARDHIT`], [`DWARF_ATTACKE`]).
pub fn dwarf_gun_art(art: u16) -> bool {
    matches!(art, DWARF_RUNDUM | DWARF_HARDHIT | DWARF_ATTACKE)
}

/// The distance from which the order makes one of the Dwarf's gun arts ([`dwarf_gun_art`]) with a
/// gun of the class `class` in hand (`0x4FD0F0`, the case 8 of its switch on the type; `0x4FD40D`,
/// `0x4FD773`): a musket's 0, where he stands; a pistol's 0 where a line of sight or flight leads
/// from him to the target (`sight`, the straight way of the flyer's flag), else none, the record's
/// own; and none for what is no gun. The order asks it again as he walks, so that the line, once
/// it opens, makes the art where he is (its sub-state 1).
pub fn gun_order_distance(class: u8, sight: impl FnOnce() -> bool) -> Option<i32> {
    match class {
        MUSKET => Some(0),
        PISTOL if sight() => Some(0),
        _ => None,
    }
}

/// How near the Dwarf his `Rundum` with a gun gathers its other creatures, in whole world units
/// (the float 1,000 at `0x890B54`, against `0x5370B0`'s distance rounded).
pub const GUN_RUNDUM_WITHIN: u32 = 1_000;

/// How many creatures beside its target his `Rundum` with a gun gathers (the state's `+0x180`,
/// `+0x184` and `+0x188`).
pub const GUN_RUNDUM_GATHERS: usize = 3;

/// The creatures that the Dwarf's `Rundum` with a gun gathers before its clip (`0x518760` to
/// `0x518894`): of the hero's list of hostiles in its order, nearest first (`hostiles`), up to
/// [`GUN_RUNDUM_GATHERS`] other than its target (`target`), each hostile to him and alive
/// (`0x548F60`), nearer him than [`GUN_RUNDUM_WITHIN`] and in his line of sight (`sees`, the
/// straight way of the flyer's flag from him, `0x4FCC80`), in that order.
pub fn gun_rundum_gathers(
    target: Option<u32>,
    hostiles: &[Candidate],
    mut sees: impl FnMut(&Candidate) -> bool,
) -> Vec<u32> {
    hostiles
        .iter()
        .filter(|c| Some(c.id) != target && c.hostile && c.distance < GUN_RUNDUM_WITHIN)
        .filter(|c| sees(c))
        .take(GUN_RUNDUM_GATHERS)
        .map(|c| c.id)
        .collect()
}

/// Whom the shot `shot` (from 0) of the Dwarf's `Rundum` with a gun strikes (`0x515C95`): the
/// order's target (`target`) for the first, the creatures gathered (`gathered`,
/// [`gun_rundum_gathers`]) for the next three in turn, and none for a slot the gathering left
/// unfilled (its word the order's copy's, **seen** 0) nor for the fifth and later, whose word
/// is the count of the shots itself; with none he turns to the order's point and strikes
/// nothing.
pub fn gun_rundum_shot<T: Copy>(shot: usize, target: Option<T>, gathered: &[T]) -> Option<T> {
    match shot {
        0 => target,
        _ => gathered.get(shot - 1).copied(),
    }
}

/// The effect of the Dwarf's 1082 (`0x2F`): while it holds, his attack speed is his stats' and
/// his frenzy's (the creature's float `+0x584`; [`quickened`], `0x584FE0`), which his strikes
/// raise toward its whole value ([`frenzy_rises`]) and which falls by its value a second
/// ([`frenzy_falls`]).
pub const FRENZY: u32 = 47;

/// The Dwarf's berserk's per cent of the art `record` at the level `level`, his effect
/// [`FRENZY`]'s list word: `[+0x68]·L + [+0x64]` (27 + 3·L on file; `0x51604A`), which the
/// strike's resolution adds to his wounds' per cent (`0x56E165`) and the art's tooltip tells.
pub fn berserk(record: &WeaponArt, level: u32) -> u16 {
    let word = i64::from(record.value_68[0]) * i64::from(level) + i64::from(record.value_60[1]);
    u16::try_from(word.max(0)).unwrap_or(u16::MAX)
}

/// The part of the way to its whole value that the Dwarf's frenzy rises by at a strike (the float
/// 1/3 at `0x890910`), and the frenzy at or below which it falls to 0 (`0x890C9C`).
const FRENZY_RISES: f32 = 0.333_333_34;
const FRENZY_LEAST: f32 = 1.192_092_9e-7;

/// The Dwarf's frenzy `frenzy` after a strike of his lands, his effect [`FRENZY`] of the whole
/// value `whole` holding (`0x56B130` at `0x56DC09`): a third of the way to the whole value, held
/// at it.
pub fn frenzy_rises(frenzy: f32, whole: i32) -> f32 {
    let whole = narrow(f64::from(whole));
    if frenzy < whole {
        frenzy + (whole - frenzy) * FRENZY_RISES
    } else {
        whole
    }
}

/// The Dwarf's frenzy `frenzy` after a frame of `dt` seconds, his effect [`FRENZY`] of the value
/// `value` holding (`0x537E57`): less the value a second, a fifth of it while he fights a foe
/// (his query `0x11`, seen: 1 a second while he struck a goblin, 5 once it was dead), and 0 once
/// it comes to [`FRENZY_LEAST`].
pub fn frenzy_falls(frenzy: f32, value: f32, dt: f32, fighting: bool) -> f32 {
    let value = if fighting { value * 0.2 } else { value };
    let frenzy = frenzy - value * dt;
    if frenzy <= FRENZY_LEAST { 0.0 } else { frenzy }
}

/// The equipment's slot of the Dwarf's cannon (`+0x1DC`, the category 33's).
pub const CANNON_SLOT: u8 = 14;

/// Whether `art` wants a cannon worn (`0x51D840`): the Dwarf's flamethrower, mortar and cannon
/// (1085 to 1087) are refused while the equipment's slot 14 is empty (`0x51DB68`, `0x51DB82`).
pub fn wants_cannon(art: u16) -> bool {
    matches!(art, 1085..=1087)
}

/// The flag of an art's record (the spell's `+0x90`, the weapon art's `+0x74`) that it is made
/// with a two-handed weapon only (`UI_STAT_2H_ONLY`), the Dwarf's [`HURL`] and [`SWEEP`]'s.
pub const TWO_HANDED_ONLY: u8 = 4;

/// The classes of what a creature holds (`0x546F80(0)`) that an art of [`TWO_HANDED_ONLY`] is
/// made with (`0x51D840`).
pub(super) const TWO_HANDED: [u8; 2] = [2, 3];

/// Whether the launch test refuses an art of the record's flags `flags` to a hero holding what is
/// of the class `class` (`0x546F80(0)`): one of [`TWO_HANDED_ONLY`] unless the class is 2 or 3
/// (`0x51D840`; docs/re/arts.md, "The Dwarf's").
pub fn refused_one_handed(flags: u8, class: u8) -> bool {
    flags & TWO_HANDED_ONLY != 0 && !TWO_HANDED.contains(&class)
}

/// Whether a creature `offset` from the target of the Dwarf's 1084 `record` lies within its sweep
/// (`0x600730`): its squared whole distance at most `⌊[+0x58]⌋` (26,000, a radius of about 161).
pub fn sweep_reaches(record: &WeaponArt, [dx, dy]: [f32; 2]) -> bool {
    let [dx, dy] = [dx, dy].map(|d| f64::from(d.trunc()));
    dx.mul_add(dx, dy * dy) <= f64::from(record.value_58[0]).trunc()
}

/// The factor of the Dwarf's 1084's strikes at the creatures about its target, of `record` at
/// the level in play `level`: its own factor ([`factor`]) times `[+0x5C]` (0.6).
pub fn sweep_factor(record: &WeaponArt, level: u32) -> f32 {
    narrow(f64::from(factor(record, level)) * f64::from(record.value_58[1]))
}

/// The casts' rate of a maker of the casts' speed `cast` in per cent, the stats' `+0x3E`: the rate
/// of its spells' clips (`0x51E110`) and of the Dwarf's guns' clips and their fires' sights
/// (`0x518CF6`, `0x518C65`, `0x518D87`; docs/re/arts.md, "The Dwarf's").
pub fn cast_rate(cast: f32) -> f32 {
    cast / 100.0
}

/// The damage of a kind of the Dwarf's guns, its record's pair `[base, step]` at the level in play
/// `level`, his multiplier of the kind `multiplier` and the gun's factor `gun` (`0x4D21C0`,
/// [`crate::fight::Rules::glance_factor`] of his `a2`): `⌊⌊(base + step·L)·m⌋·g⌋`.
pub fn gun_damage([base, step]: [f32; 2], level: u32, multiplier: f32, gun: f64) -> f32 {
    let value = f64::from(level).mul_add(f64::from(step), f64::from(base));
    let first = whole_units(value * f64::from(multiplier));
    narrow(f64::from(
        i32::try_from(whole_units(
            f64::from(i32::try_from(first).unwrap_or(0)) * gun,
        ))
        .unwrap_or(0),
    ))
}

/// What is left of the flamethrower's clip within which it burns (`0x516D45`): from 0.65 to 0.2.
pub const FLAMES: [f32; 2] = [0.65, 0.2];
/// How far before the Dwarf his flames reach (`0x44CDF0`).
pub const FLAMES_LENGTH: f32 = 300.0;

/// The seconds of the flamethrower's burns, of `record` at the level in play `level`:
/// `max(2, ⌊([+0x60] + [+0x64]·L)/([+0x68] + [+0x6C]·L)⌋)` (3 at the level 1).
pub fn flame_seconds(record: &WeaponArt, level: u32) -> u32 {
    daemon_ratio(record, level).max(2)
}

/// How near the Dwarf a mortar's shell lands at least, how long after it leaves it strikes, and
/// how far about its point (`0x5B40CD`, `0x5B05E3`; the impact 1020's size).
pub const MORTAR_LEAST: f32 = 200.0;
pub const MORTAR_DELAY: f32 = 0.775;
pub const MORTAR_REACH: f32 = 150.0;

/// Where the Dwarf's mortar shell lands, from `here` toward the point `aim` (his target's place,
/// else the action's point): the point itself, or where it lies nearer than [`MORTAR_LEAST`],
/// that far along the line to it, truncated; along `facing` where the point is within 20, where
/// the original's line is random (docs/decisions/arts.md, "Mortar's shell from his own feet
/// along his facing").
pub fn mortar_point(here: [f32; 2], aim: [f32; 2], facing: [f32; 2]) -> [f32; 2] {
    let [dx, dy] = [aim[0] - here[0], aim[1] - here[1]];
    let distance = dx.hypot(dy);
    if distance >= MORTAR_LEAST {
        return aim;
    }
    let [ux, uy] = if distance > 20.0 {
        [dx / distance, dy / distance]
    } else {
        facing
    };
    [
        (here[0] + ux * MORTAR_LEAST).trunc(),
        (here[1] + uy * MORTAR_LEAST).trunc(),
    ]
}

/// How far ahead of the cannon's clip's first hit point its flash comes, a share of the clip for
/// each unit of the clips' rate (docs/re/arts.md, "The Dwarf's", 1087).
pub const CANNON_FLASH_LEAD: f32 = 0.05;

/// What a run of the Dwarf's cannon 1087 does (`0x518E44`, `0x5173AA`, `0x517B64`, `0x5174E7`;
/// docs/re/arts.md, "The Dwarf's", 1087).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CannonRun {
    /// Before the flash, while what is left of the clip has not reached it.
    Wait,
    /// Make the flash (`+0x18C` 0 to 1) and return; turning and shooting wait for a later run.
    Flash,
    /// After the flash, turn to the target while what is left of the clip is at least
    /// [`cannon_left`].
    Turn,
    /// After the flash, shoot once what is left of the clip falls below [`cannon_left`].
    Shoot,
}

/// What is left of the cannon's clip below which it shoots, its target `distance` off
/// (`0x5174E7`): `0.5 − 0.0002·d`, `d` held to 100 to 1,000, later the farther.
pub fn cannon_left(distance: f32) -> f32 {
    0.5 - 0.0002 * distance.clamp(100.0, 1000.0)
}

/// What a run of the Dwarf's cannon 1087 does at `left` of its clip still to play, its clip's
/// first hit point `first`, its rate `rate`, its target `distance` off, and whether it has already
/// `flashed` (`0x518E44`, `0x5173AA`, `0x517B64`, `0x5174E7`): before the flash, where `first` is
/// above 0, it only flashes once `left < 1 − first + CANNON_FLASH_LEAD·rate` and returns; from the
/// next run, it turns while `left >= cannon_left(distance)` and shoots below it.
pub fn cannon_run(left: f32, first: f32, rate: f32, distance: f32, flashed: bool) -> CannonRun {
    if !flashed && first > 0.0 {
        if left < 1.0 - first + CANNON_FLASH_LEAD * rate {
            CannonRun::Flash
        } else {
            CannonRun::Wait
        }
    } else if left < cannon_left(distance) {
        CannonRun::Shoot
    } else {
        CannonRun::Turn
    }
}

/// The cannon's line: steps of 40 to the first cell that stops it, at most 25.
pub const CANNON_STEP: f32 = 40.0;
pub const CANNON_STEPS: u32 = 25;
/// The part of each damage that the cannon's shot deals a creature other than its target, at
/// least 1 each; and how far its knockback slides a creature.
pub const CANNON_OTHERS: f32 = 0.1;
pub const CANNON_KNOCK: f32 = 100.0;

/// The damages of the cannon's shot of `record` at the level in play `level`, the Dwarf's
/// multipliers `multipliers` and gun factor `gun`, on its target (`target`) or another: the
/// physical of `[+0x50] + [+0x54]·L` times his fire multiplier, the fire of `[+0x58] +
/// [+0x5C]·L` times his physical one (**hypothesis**: swapped by a defect, as the code reads),
/// another creature a tenth of each, at least 1 each.
pub fn cannon_damages(
    record: &WeaponArt,
    level: u32,
    multipliers: [f32; 4],
    gun: f64,
    target: bool,
) -> [f32; 4] {
    let physical = gun_damage(record.factor, level, multipliers[1], gun);
    let fire = gun_damage(record.value_58, level, multipliers[0], gun);
    let part = |d: f32| {
        if target {
            d
        } else {
            (d * CANNON_OTHERS).trunc().max(1.0)
        }
    };
    [part(physical), part(fire), 0.0, 0.0]
}

/// The speed at which the Dwarf's 1083 `record` at the level in play `level` throws a creature of
/// type `creature` and level `target` (`0x514790`, `0x4D2160`): `35·s`, `s` its `[+0x50]` (400)
/// times `min(1, L/M)`, `[+0x50]·[+0x54]` (120) for a big type (`big`, `0x426CB0`) and 0 for the
/// type 52.
pub fn hurl_speed(
    record: &WeaponArt,
    level: u32,
    (creature, target): (u32, u32),
    big: bool,
) -> f32 {
    let strength = f64::from(record.factor[0]);
    let s = if creature == 52 {
        0.0
    } else if big {
        strength * f64::from(record.factor[1])
    } else {
        strength * (f64::from(level) / f64::from(target.max(1))).min(1.0)
    };
    narrow(35.0 * s)
}

/// How long the Dwarf's 1083 at the level in play `level` holds its target of level `target`, in
/// seconds: `max(2, 2·L + 3 − M)`.
pub fn hurl_hold(level: u32, target: u32) -> f32 {
    narrow((2.0 * f64::from(level) + 3.0 - f64::from(target)).max(2.0))
}

/// The factor of the Dwarf's 1083's strike at its target, `record` at the level in play
/// `level`: `L·[+0x5C] + [+0x58]` (0.9 + 0.1·L).
pub fn hurl_factor(record: &WeaponArt, level: u32) -> f32 {
    let [base, step] = record.value_58.map(f64::from);
    narrow(f64::from(level).mul_add(step, base))
}
