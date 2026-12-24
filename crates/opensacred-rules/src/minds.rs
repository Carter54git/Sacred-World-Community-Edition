//! The creatures' decisions (docs/re/ai.md, docs/re/fight.md): what a creature does next by its
//! state, its surroundings and the time step. Each is dormant until its own timer or the hero's
//! look wakes it (`0x5375C0`, `0x547070`), and dormant again farther than 1,500 from the hero
//! (`0x542B20`); a hostile creature steps about by the idle action (`0x54EA30`), a group's members
//! together, or comes at the hero and keeps the band of its reach, takes its place about the hero
//! beside the hero's nearest hostile, flees wounded and goes home from too far (`0x4E0300`), or
//! with a ranged weapon keeps 300 to 800 from the hero and shoots (`0x4DBFC0`), going to melee
//! when the hero attacks it from near and taking a bow again beyond its reach (`0x4D4B70`,
//! `0x4D4A80`); without a straight line or a way to the hero it goes for a door that a hero
//! turned and opens it (`0x4D4800`, `0x53A170`); a peaceful animal flees, steps away and strolls
//! about home, a guard keeps its post, and a townsperson and a child roll what they do at each of
//! the hero's looks, by their behaviours (`0x4EF150`); a creature that shares its cell with
//! another parts from it (`0x544890`), and one that walks into the hero's way steps aside
//! (`0x547070`). The hero's
//! attack chooses where it stands and when it strikes (`0x6172C0`).
//! Here too: the sides by which two creatures are hostile and the side that a maker or a script
//! gives a creature ([`hostile`], [`made_side`], [`created_side`]; docs/re/fight.md, "Sides"); a
//! hostile creature taking another that fights for its foe (`0x54338B`) and a group's alarm
//! (`0x46AE70`); the followers keeping by their masters and fighting for them ([`keeps`],
//! [`defends`]; docs/re/ai.md, "Followers"); the casters' decisions by their marks and the
//! bosses' keep-back ([`Mind::cast`], with [`crate::casts`]); the riders' charge;
//! the flyers' take-off, height and landing ([`take_off`], [`climbs`], [`lands`]); a creature's
//! sight of the hero ([`sees`]); the holds of a knockback and a stun ([`Mind::knocked`]); and
//! the townsfolk's doings and their icons ([`activity`]).
//! `opensacred-game` (`ai`, `attack`) keeps the creatures' minds as components, the systems that
//! read the world and carry the decisions out, and the world's points; this module is the rules
//! alone, over points of the ground ([`Spot`]).

use std::ops::{Add, Mul, Sub};

use crate::casts;
use crate::drops::Difficulty;
use crate::spawning::Dice;

/// A point of the ground in the world's units, the original's (a cell's side is 53.66563,
/// `CreateNPC` `0x482E9D`; docs/02 §5.1), in which the creatures' distances are measured: `x`
/// and `y` along the grid, which the game's world takes as its x and z.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
}

impl Spot {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    /// Its distance from the origin.
    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    /// Its direction, of length 1, or the origin for a point too near it.
    pub(crate) fn unit(self) -> Self {
        let recip = self.length().recip();
        if recip.is_finite() && recip > 0.0 {
            self * recip
        } else {
            Self::default()
        }
    }

    /// Its distances from the origin along each axis.
    fn abs(self) -> Self {
        Self::new(self.x.abs(), self.y.abs())
    }

    /// It turned about the origin by `degrees`, as the game's world turns a point about its
    /// vertical: clockwise on the ground's `x` and `y`, so that `turned(−a)` is the original's
    /// turn by `a` (`x·cos a − y·sin a`, `x·sin a + y·cos a`).
    fn turned(self, degrees: f32) -> Self {
        let (sin, cos) = degrees.to_radians().sin_cos();
        Self::new(self.x * cos + self.y * sin, self.y * cos - self.x * sin)
    }
}

impl Add for Spot {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }
}

impl Sub for Spot {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }
}

impl Mul<f32> for Spot {
    type Output = Self;

    fn mul(self, factor: f32) -> Self {
        Self::new(self.x * factor, self.y * factor)
    }
}

/// How often the hero looks about, in seconds (`0x547070`).
const LOOK_EVERY: f32 = 0.3;
/// How far the hero's look reaches, in world units, for its list, its wake and its idle action:
/// the client's `(S + 45) · 25` (`0x547070`) taken at 60 frames a second (docs/decisions/fight.md,
/// "The hero's look reaches a fixed 2,625").
pub const RANGE: f32 = 2_625.0;
/// How near the hero's look wakes a hostile creature of bit 0: below this standing, at most
/// this while the hero moves ([`passes_gate`]).
const WAKES: f32 = 800.0;
const WAKES_MOVING: f32 = 400.0;
/// How far from the hero, along the grid's x and y, an awake creature goes dormant again
/// (`0x542B20`).
const FAR_X: f32 = 1_500.0;
const FAR_Y: f32 = 1_000.0;
/// How far from its home along an axis a hostile creature that leaves a settlement walks home,
/// in one case of six, and within which it stops instead (`0x543217`; docs/re/ai.md, "Dormant and
/// awake").
const AWAY: f32 = 200.0;
/// The sides of a creature that `0x4D4DA0` holds in a settlement, on a settlement's cell where its
/// home's cell is none ([`in_settlement`]; docs/re/ai.md, "Dormant and awake").
pub const AWAY_IN_SETTLEMENTS: [u8; 9] = [2, 5, 6, 8, 9, 10, 11, 14, 15];

/// Whether `0x4D4DA0` holds a creature of the side `side` in a settlement, not a player's hero: on
/// a settlement's cell (`here`), its side one of [`AWAY_IN_SETTLEMENTS`], and its home's cell
/// (`home`) no settlement's; a player's hero is so on any settlement's cell.
pub fn in_settlement(side: u8, (here, home): (bool, bool)) -> bool {
    here && !home && AWAY_IN_SETTLEMENTS.contains(&side)
}
/// A step of the idle action: within 150 along each axis (`rand() % 301 − 150`).
const STEP: i32 = 150;
/// How far a group's member's step strays from its fellow's (`±50`).
const FELLOW: i32 = 50;
/// The periods of the creatures' timers, and the jitter of each firing (`0x5375C0`).
const PERIOD: f32 = 5.0;
/// The least count of a creature's timer that its update keeps, a count set back further put to
/// 0 (`0x8911C8`), and the most period, a longer one put to [`PERIOD`] (`0x891024`): its bounds
/// (`0x537F45`–`0x537F71`, docs/re/ai.md, "Its timer's count").
const COUNT_LEAST: f32 = -150.0;
const PERIOD_MOST: f32 = 150.0;
const PERIOD_HOSTILE: f32 = 2.5;
/// How many seconds a talk started from beyond `1.5 * reach` backs off the target's AI timer
/// (`+0x208`, `0x529C60`).
pub const TALK_BACKOFF: f32 = 5.0;
const JITTER: f32 = 1.5;
/// The timer's count set by the idle handler's far branch (`0x544426`; docs/re/ai.md, "Dormant
/// and awake").
const FAR_CLOCK: f32 = -3.0;
/// The flags whose creatures their own timers' firings wake: the hostile ones and the townsfolk
/// (`0x53949A`, `0x5394EE`).
const TIMED: u32 = 0x3 | 0x408;
/// How long a knocked-back creature is held, its timer set to fire then (`0x531AF7`: `+0x208`
/// set to `+0x204` less the float 3.0 at `0x890768`; [`Mind::knocked`]).
const HELD: f32 = 3.0;
/// The least time a stunned creature is held (`0x4FF0B0` at `0x5009B1`, the float 2.0 at
/// `0x890750`; [`Mind::stunned`]).
const STUNNED: f32 = 2.0;
/// How long a creature that a strike's stun takes is held (`0x56D74B`; [`Mind::shocked`]).
const SHOCKED: f32 = 0.5;

/// The heroes' side (`+0x1F0`), their types' `Creature.pak` class (`0x43ADC0`).
pub const HEROES: u8 = 1;
/// The soldiers' side: the guards, the soldiers and the knights (the types 274 to 303, 184, 197,
/// 199, 213, 249, 257 and 339 to 341), whose friendship with the heroes a horse's theft breaks
/// for its while ([`Mind::provoked`]).
pub const SOLDIERS: u8 = 7;

/// Which sides are friends (`0x890A30`, the client's table of 16 × 16 bytes that `0x423580`
/// reads by two creatures' sides `+0x1F0`, docs/re/fight.md, "Sides"): bit `b` of row `a` set
/// when side `a` is a friend of side `b`, clear when hostile to it. The heroes (1) are friends of
/// the sides 0, 1, 3, 4, 6 and 7 and hostile to the others; side 13 is hostile to all.
const FRIENDS: [u16; 16] = [
    0xDFFF, 0x00DB, 0xDF75, 0x00DB, 0x00DB, 0xCE75, 0xDFFF, 0x00DB, 0xDF55, 0x5F75, 0xDF75, 0xDF75,
    0xDF55, 0x0000, 0xDF75, 0xDC55,
];

/// The type that is hostile to every creature but those of its own type and of the types 99 and
/// 109, whatever their sides (`0x4236F3`).
const AGAINST_ALL: u32 = 75;

/// The animals' side, which the creature maker and `CreateNPC` make hostile even where it is
/// (`0x481002`, `0x48366B`).
const ANIMALS: u8 = 6;

/// Whether a creature of side `side` and type `creature` is hostile to the heroes (`0x548F60`,
/// `0x423580`): its side's row of [`FRIENDS`] without the heroes' bit, or its type
/// [`AGAINST_ALL`]. The flags word's bit `0x40000`, which turns the answer over, is the field
/// `Mind::turned`'s. An animal that a bearer of the items' bonus 864 makes its foe is the field
/// `Mind::foe_of_bearer`'s (#3395). A ridden horse keeps the horses' side, where the original's
/// takes its rider's: it stands aside under its rider, every hit that reaches it striking the
/// rider once (docs/decisions/fight.md, "A ridden horse's hit strikes its rider once").
pub fn hostile_to_heroes(side: u8, creature: u32) -> bool {
    hostile(side, creature, HEROES, 0)
}

/// The types that the type [`AGAINST_ALL`] is a friend of, and they of it.
const SPIDERS_FRIENDS: [u32; 3] = [AGAINST_ALL, 99, 109];

/// The Underworld's two pairs of types each hostile to the other's whatever their sides
/// (`0x423699` to `0x4236DB`, #2905), and the reach of the first's look for the second among the
/// hero's hostiles ([`underworld_foe`]).
pub const UNDERWORLD_HUNTERS: [u32; 2] = [189, 334];
pub const UNDERWORLD_HUNTED: [u32; 2] = [188, 245];
pub const HUNTERS_LOOK: f32 = 500.0;

/// Whether a creature of type `hunter` is of [`UNDERWORLD_HUNTERS`] and one of type `hunted` of
/// [`UNDERWORLD_HUNTED`].
pub fn hunts(hunter: u32, hunted: u32) -> bool {
    UNDERWORLD_HUNTERS.contains(&hunter) && UNDERWORLD_HUNTED.contains(&hunted)
}

/// The factor of a strike's sum where its attacker [`hunts`] its target, the float at `0x890B54`
/// (`0x56D06E`–`0x56D09F`; docs/re/fight.md, "Health").
pub const HUNTERS_STRIKE: f64 = 1000.0;

/// The classes of `Creature.pak` of which each takes one of the other for its foe in one case of
/// two among the hero's hostiles ([`underworld_foe`]): the dryads' and the guards'; and the reach
/// of the first's look.
pub const DRYADS_CLASS: u8 = 15;
pub const GUARDS_CLASS: u8 = 9;
pub const DRYADS_LOOK: f32 = 700.0;

/// The animals' `Creature.pak` class (`0x426A30`), farm or wild.
pub const ANIMAL_CLASS: u8 = 6;

/// Whether a creature of the `Creature.pak` class `class` is a foe of a hero whose items carry
/// the bonus 864 (`bears`, [`crate::fight::foes_of_animals`]), and he its (`0x423580` at
/// `0x42370C` and `0x423794`; docs/re/fight.md, "The animals' foe"): an animal of no master
/// (`followed`), so none of the hero's followers nor one of another's.
pub fn animals_foe(bears: bool, class: u8, followed: bool) -> bool {
    bears && class == ANIMAL_CLASS && !followed
}

/// Whether a creature of side `side` and type `creature` is hostile to one of side `other_side`
/// and type `other` (`0x423580`, through `0x548F60` and `0x549000`): its side's row of
/// [`FRIENDS`] without the other's side's bit, either of them of the type [`AGAINST_ALL`] and
/// the other not of its friends' types, 75, 99 and 109 (`0x4236D9` to `0x423707`), or either of
/// [`UNDERWORLD_HUNTERS`] and the other of [`UNDERWORLD_HUNTED`]. Its other cases, the animals'
/// foe and the turn of the flags word's bit `0x40000`, are the callers' ([`hostile_to_heroes`]).
pub fn hostile(side: u8, creature: u32, other_side: u8, other: u32) -> bool {
    let friends = FRIENDS.get(usize::from(side)).is_some_and(|row| {
        u32::from(*row) & 1_u32.checked_shl(u32::from(other_side)).unwrap_or(0) != 0
    });
    let spider = |a: u32, b: u32| a == AGAINST_ALL && !SPIDERS_FRIENDS.contains(&b);
    !friends
        || spider(creature, other)
        || spider(other, creature)
        || hunts(creature, other)
        || hunts(other, creature)
}

/// How near a creature turned over takes its foe of the hero's hostiles ([`turned_foe`]).
pub const TURNED_TAKES_WITHIN: f32 = 1_000.0;

/// The foe that a creature turned over by the effect 14 takes by its behaviour of `0x40000`
/// (`0x4EF150` at `0x4EFE3F`, sending itself the event `0x100`; docs/re/ai.md, "Foes among the
/// creatures", #3976): the nearest of the hero's hostiles `listed` but itself, nearer it than
/// [`TURNED_TAKES_WITHIN`], whether it fights or not, its index in `listed`; none without one.
pub fn turned_foe(listed: &[(Foe, Listed)]) -> Option<usize> {
    listed
        .iter()
        .enumerate()
        .filter(|(_, (_, seen))| seen.distance < TURNED_TAKES_WITHIN)
        .min_by(|a, b| a.1.1.distance.total_cmp(&b.1.1.distance))
        .map(|(index, _)| index)
}

/// A creature of the hero's list of hostiles (`0xAD3CE0`) as an idle hostile's look sees it
/// ([`underworld_foe`]): its type, its class, whether the two are hostile one way or the other
/// by their sides and types ([`hostile`]), its distance from the looker, and the looker's own
/// distance from the hero where it is in the list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Listed {
    pub creature: u32,
    pub class: u8,
    pub hostile: bool,
    pub distance: f32,
}

/// The foe that an idle hostile of the type `creature` and the class `class` takes among the
/// hero's hostiles `listed` after its look among the fighting creatures (`0x543631` to
/// `0x543B9E`, #2905), its index in `listed`, `own` its own distance from the hero where it is in
/// the list (else the first's), `roll` a `rand() % 2`, rolled only where one is found:
/// - one of [`UNDERWORLD_HUNTERS`] the nearest of [`UNDERWORLD_HUNTED`] within [`HUNTERS_LOOK`];
/// - else one of [`DRYADS_CLASS`] the nearest of [`GUARDS_CLASS`] within [`DRYADS_LOOK`] hostile
///   to it one way or the other, by a roll not 0;
/// - else one of [`GUARDS_CLASS`] the nearest of [`DRYADS_CLASS`] nearer it than its own
///   distance from the hero, by a roll not 0;
///
/// none otherwise, the foe it had kept.
pub fn underworld_foe(
    (creature, class): (u32, u8),
    listed: &[Listed],
    own: f32,
    roll: impl FnOnce() -> u32,
) -> Option<usize> {
    let nearest = |within: f32, takes: &dyn Fn(&Listed) -> bool| {
        listed
            .iter()
            .enumerate()
            .filter(|(_, other)| other.distance < within && takes(other))
            .min_by(|a, b| a.1.distance.total_cmp(&b.1.distance))
            .map(|(index, _)| index)
    };
    if UNDERWORLD_HUNTERS.contains(&creature) {
        return nearest(HUNTERS_LOOK, &|other| {
            UNDERWORLD_HUNTED.contains(&other.creature)
        });
    }
    let found = match class {
        DRYADS_CLASS => nearest(DRYADS_LOOK, &|other| {
            other.class == GUARDS_CLASS && other.hostile
        }),
        GUARDS_CLASS => nearest(own, &|other| other.class == DRYADS_CLASS),
        _ => None,
    }?;
    (!roll().is_multiple_of(2)).then_some(found)
}

/// The side hostile to and from every side, which a script's `Attack` gives one of a pair that
/// is hostile neither way (`0x4A2B40`; [`FRIENDS`]' row 13 is 0 and no row has its bit).
pub const AGAINST_EVERY_SIDE: u8 = 13;

/// Which of a script's `Attack`'s attacker and target takes the side [`AGAINST_EVERY_SIDE`]
/// (`0x4A2B40`, `0x548FB0`; #1830), each a side and a type, the hero for none as the target: none
/// where either is hostile to the other; else the attacker where it is hostile to the heroes;
/// else the target, where it is hostile to the heroes, or always where a group attacks a group,
/// `groups`. A pair that stays friendly fights not.
pub fn attack_sides(attacker: (u8, u32), target: Option<(u8, u32)>, groups: bool) -> Sided {
    let (side, creature) = attacker;
    let either = match target {
        Some((other_side, other)) => {
            hostile(side, creature, other_side, other) || hostile(other_side, other, side, creature)
        }
        None => hostile_to_heroes(side, creature),
    };
    if either {
        Sided::Neither
    } else if hostile_to_heroes(side, creature) {
        Sided::Attacker
    } else {
        match target {
            Some((other_side, other)) if groups || hostile_to_heroes(other_side, other) => {
                Sided::Target
            }
            _ => Sided::Neither,
        }
    }
}

/// Which of an `Attack`'s pair turns against every side ([`attack_sides`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sided {
    Neither,
    Attacker,
    Target,
}

/// The side that the creature maker gives a creature of `Creature.pak` class `class` and type
/// `creature` that it makes hostile or peaceful, `hostile` (`0x480D40`, from `0x480F24`, as a
/// fill's entries ask): its class (`0x43ADC0`, as the constructor gives it); 2 when it is made
/// hostile and its class is not hostile to the heroes, or is the animals'; 3 when it is made
/// peaceful and its class is hostile, but the animals'.
pub fn made_side(class: u8, creature: u32, hostile: bool) -> u8 {
    let against = hostile_to_heroes(class, creature);
    match hostile {
        true if !against || class == ANIMALS => 2,
        false if against && class != ANIMALS => 3,
        _ => class,
    }
}

/// Whether `CreateNPC`'s operand-less tags `tags`, in order, make its creature hostile or
/// peaceful (`0x482510`, the record's hostility at `[ESP+0x34]`, −1 for neither): `0x08`
/// hostile; `0x0E` and the modes `0x2B`, `0x2E`, `0x30`, `0x32` and `0x42` peaceful; the last of
/// them counts, and `0x8D`, handled after the tags, makes it peaceful whatever comes before
/// (`0x4833C6`).
pub fn created_hostility(tags: impl IntoIterator<Item = u8>) -> Option<bool> {
    let (mut hostility, mut seated) = (None, false);
    for tag in tags {
        match tag {
            0x08 => hostility = Some(true),
            0x0E | 0x2B | 0x2E | 0x30 | 0x32 | 0x42 => hostility = Some(false),
            0x8D => seated = true,
            _ => {}
        }
    }
    if seated { Some(false) } else { hostility }
}

/// The side that `CreateNPC` gives its creature of `Creature.pak` class `class` and type
/// `creature`, with the flags word `flags` that its tags make ([`crate::ways::flags_word`]) and
/// their hostility `hostility` ([`created_hostility`]) (`0x483438` to `0x4836B2`): its class, as
/// the constructor gives it (`0x43ADC0`), or 2 with the tag `0x85` (`+0x1F4` bit `0x2000000`);
/// then, one of the mode `0x4000` or `0x8000` without a hostility being peaceful, a hostile one 2
/// unless it is hostile to the heroes already and no animal, 14 instead where its mode is
/// `0x4000` or its side 7; a peaceful one 3 when it is hostile to the heroes, 7 instead where its
/// mode is `0x4000` or its side 7; any other keeps its side.
pub fn created_side(class: u8, creature: u32, flags: u32, hostility: Option<bool>) -> u8 {
    let side = if flags & 0x200_0000 != 0 { 2 } else { class };
    let hostility = hostility.or((flags & 0xC000 != 0).then_some(false));
    let against = hostile_to_heroes(side, creature);
    let guarding = flags & 0x4000 != 0 || side == 7;
    match hostility {
        Some(true) if !against || side == ANIMALS => {
            if guarding {
                14
            } else {
                2
            }
        }
        Some(false) if against => {
            if guarding {
                7
            } else {
                3
            }
        }
        _ => side,
    }
}
/// The side that a `SetNPCState` with a hostility tag gives a creature of side `side` and type
/// `creature` (`0x461540`, after its flags word; docs/re/netscript.md, "`SetNPCState`"): `0x08`
/// (`hostile`) puts one that is not hostile to the hero already, or an animal, on the side 2, or
/// 14 where the record's word `word` ([`crate::ways::state_word`]) has the guards' mode `0x4000`
/// or its side is 7; `0x0E` puts one that is hostile to the hero on the side 3, or 7 so; any other
/// keeps its side.
pub fn stated_side(side: u8, creature: u32, word: u32, hostile: bool) -> u8 {
    let against = hostile_to_heroes(side, creature);
    let guarding = word & 0x4000 != 0 || side == 7;
    match (hostile, guarding) {
        (true, _) if against && side != ANIMALS => side,
        (true, true) => 14,
        (true, false) => 2,
        (false, _) if !against => side,
        (false, true) => 7,
        (false, false) => 3,
    }
}

/// The side that a `SetGroupState` with a hostility tag gives a member of side `side` and type
/// `creature` (`0x49E760`, #1021): as [`stated_side`], but for the animals' case, which it does
/// not have: `0x08` puts a member not hostile to the hero on the side 2, or 14 where the record's
/// word `word` has the guards' mode `0x4000` or its side is 7; `0x0E` puts a hostile one on the
/// side 3, or 7 so.
pub fn grouped_side(side: u8, creature: u32, word: u32, hostile: bool) -> u8 {
    let against = hostile_to_heroes(side, creature);
    let guarding = word & 0x4000 != 0 || side == 7;
    match (hostile, guarding) {
        (true, _) if against => side,
        (true, true) => 14,
        (true, false) => 2,
        (false, _) if !against => side,
        (false, true) => 7,
        (false, false) => 3,
    }
}

/// The colour of the flash that a `SetGroupState`'s hostility `hostile` gives a member of side
/// `side` and type `creature` ([`grouped_side`]): only where it changes the member's side, the
/// generic sparks at its figure (`0x49F172`, `0x49F276`), red as it turns hostile
/// ([`crate::particles::TURNED_HOSTILE`]) and near white as it turns peaceful
/// ([`crate::particles::TURNED_PEACEFUL`]).
pub fn grouped_flash(side: u8, creature: u32, hostile: bool) -> Option<u32> {
    (hostile_to_heroes(side, creature) != hostile).then_some(if hostile {
        crate::particles::TURNED_HOSTILE
    } else {
        crate::particles::TURNED_PEACEFUL
    })
}

/// The colour of the flash that a `SetNPCState`'s hostility `hostile` gives a creature as it
/// puts it from the side `side` on the side `stated` ([`stated_side`]): only where its side
/// changes, the generic sparks at its figure (`0x461969`, `0x461A50`), red as it turns hostile
/// ([`crate::particles::TURNED_HOSTILE`]) and near white as it turns peaceful
/// ([`crate::particles::TURNED_PEACEFUL`]), as [`grouped_flash`]'s.
pub fn stated_flash(side: u8, stated: u8, hostile: bool) -> Option<u32> {
    (stated != side).then_some(if hostile {
        crate::particles::TURNED_HOSTILE
    } else {
        crate::particles::TURNED_PEACEFUL
    })
}

/// The behaviours' flags: the wild animals, the farm animals, the guards, the townsfolk
/// (`0x4EF150`); those that the game follows.
const WILD: u32 = 0x40;
const WILD_TOO: u32 = 0x80;
const FARM: u32 = 0x10;
const FARM_LOOSE: u32 = 0x20;
const GUARD: u32 = 0x4000;
const TOWNSFOLK: u32 = 0x8;
const CITIZEN: u32 = 0x400;
/// `CreateNPC`'s tag `0x4C`, which the behaviours take as 8 (`0x4EE030`).
const TOWNSFOLK_TOO: u32 = 0x8000;
const TOWNSFOLKS: u32 = TOWNSFOLK | CITIZEN | TOWNSFOLK_TOO | JUGGLER;
const BEHAVIOURS: u32 = WILD | WILD_TOO | FARM | FARM_LOOSE | GUARD | TOWNSFOLKS;
/// The wild animals' flags, [`WILD`] and [`WILD_TOO`], and the farm animals', [`FARM`] and
/// [`FARM_LOOSE`].
const WILDS: u32 = 0xC0;
const FARMS: u32 = 0x30;
/// How far from the hero, times the camera's zoom, a townsperson goes dormant again
/// (`0x4F0A87`, the float at `0x891028`; the zoom `0x611400`).
const TOWNSFOLK_RANGE: f32 = 600.0;
/// The children's types (`0x43F670`), which always roll 20.
const CHILDREN: [u32; 7] = [229, 230, 231, 702, 703, 704, 705];
/// The torch that a guard or a townsperson takes into its left hand by night, `TORCH_SMALL_ON`
/// (`0x1600`, made by `sdk_OBJ_CREATE_NPOS` and put into the slot 12).
pub const TORCH: u32 = 0x1600;

/// What a guard or a townsperson does with its left hand by night and by day
/// ([`Mind::guard_torch`], [`Mind::townsperson_torch`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Torch {
    /// It takes a torch ([`TORCH`]) into its empty left hand (`sdk_EQUIP` of the slot 12).
    Takes,
    /// It puts away what its left hand holds, which is gone (`0x556A30` of the slot 12 and
    /// `sdk_DESTROY`).
    PutsAway,
}
/// How far a townsperson follows its partner, how near they meet, farther than which it walks
/// up to it, and how near it steps off to 220 from it (`0x4EF150` with the flag 4,
/// `0x4FC490`).
const FOLLOWS_WITHIN: f32 = 900.0;
const MEETS: (f32, f32) = (80.0, 200.0);
/// Nearer than which a townsperson tries its step-off points first (`0x4EF565`).
const STEP_OFF_BELOW: f32 = 150.0;
const CATCHES_UP: f32 = 240.0;
const STEPS_OFF: f32 = 220.0;
const STEP_OFF_TRIES: usize = 10;
/// How many angles of a whole radian a step-off's point is taken at, `rand() % 361`
/// (`0x4EF593`–`0x4EF5A4`).
const STEP_OFF_ANGLES: u32 = 361;
/// How near the hero the nearest of its hostiles puts a townsperson that follows its partner in
/// danger, strictly (`0x4EF356`–`0x4EF373`, the hero's list's first distance `0xAD3CE4`).
const DANGER_NEAR_HERO: f32 = 300.0;
/// Farther than which from its partner a townsperson that follows it in danger stands
/// (`0x4EF466`).
const STANDS_IN_DANGER: f32 = 500.0;
/// From which distance to its partner a townsperson that walks after it forgets it, the hero
/// among partners (`0x4EF933`).
const FORGETS_FROM: f32 = 1380.0;
/// How near a townsperson the second nearest trader is taken rather than the nearest
/// (`0x4EE660`).
const TRADER_WITHIN: f32 = 800.0;
/// The children's play (`0x4F2AD7`): within 800 of home about itself, farther than 1,000 800
/// toward home, else about home, within 400 along each axis; one farther than 349 from the hero
/// on a settlement's ground follows it, one within 200 of it turns to it, and one now and then
/// runs to 150 from it.
const PLAYS_ABOUT: i32 = 400;
const PLAYS_NEAR: f32 = 800.0;
const PLAYS_FAR: f32 = 1_000.0;
const GATHERS: f32 = 349.0;
const LOOKS_UP: f32 = 200.0;
const RUNS_UP: f32 = 150.0;
/// How near the hero shoos a child, and how far about itself the child runs off
/// (`0x4F2AD7`, #1364).
const SHOOED_WITHIN: f32 = 500.0;
const SHOOED_ABOUT: i32 = 400;
/// How far a townsperson in danger runs from its threat without a door to go in by, within 100
/// more along each axis (`0x4F0BDA`, `0x4F0F5E`).
const RUNS_FROM: f32 = 700.0;
const RUNS_ASTRAY: i32 = 100;
/// How far from a door a townsperson walks toward it by stages, how far a stage goes, within
/// 150 more along each axis, and how far it wanders without a door at dusk (`0x4F0F5E`).
const DOOR_FAR: f32 = 1_000.0;
const DOOR_STAGE: f32 = 700.0;
const DOOR_STAGE_ASTRAY: i32 = 150;
const WANDERS: i32 = 400;
/// How near the Daemon is near a townsperson (`0x4F0C2E`).
const DAEMON_NEAR: f32 = 500.0;
/// The hero's count of its quests' rewards (`+0x2CF`, the count that `Gewinn` raises) below which
/// the Daemon near puts the townsfolk in danger and their line is red (`0x4F0C65`).
pub const FEARED_BELOW: u16 = 25;
/// The count from which the onlookers' line is green, and they walk up to her (`0x4F0DEE`).
const CHEERED_FROM: u16 = 50;
/// The roll of the onlookers' line before the Daemon, and of its colour from [`FEARED_BELOW`]
/// on: of its values 0 shows a line, or the colour's 0 none (`rand() % 3`, `0x4F0DAC`,
/// `0x4F13B1`, `0x4F1486`).
const ONLOOKS_ROLL: u32 = 3;
/// The roll of the line's key among its colour's six (`0x4F0EA0`, `0x4F13C6`, `0x4F149B`).
const ONLOOKS_KEYS: u32 = 6;
/// How far off the Daemon along each axis a townsperson walks up to: the nearest, and the roll
/// added to it (`50 + rand() % 101`, `0x4F1556`–`0x4F1627`).
const WALKS_UP_NEAREST: u16 = 50;
const WALKS_UP_ROLL: u32 = 101;
/// The townsfolk's roll of the evening's way outdoors out of danger, and of the day's way's
/// leaving indoors: of its values those below [`EVENING_OUT`] go for a door or leave, the rest
/// take the way indoors or roll standing (`rand() % 7`, `0x4F0F83`–`0x4F0F93`, `0x4F1AB9`).
pub const EVENING_ROLL: u32 = 7;
/// The values of [`EVENING_ROLL`] that go for a door or leave.
pub const EVENING_OUT: u32 = 5;
/// The roll of the way indoors (`0x4F1883`): of its values those below [`INDOORS_WALKS`] walk.
pub const INDOORS_ROLL: u32 = 101;
/// The values of [`INDOORS_ROLL`] that walk among the cells under a building.
pub const INDOORS_WALKS: u32 = 46;
/// How far a child runs from the Daemon (`0x539F60`).
const FLEES_DAEMON: f32 = 700.0;
/// The children's lines, of which one near the hero says one at random (`0x4F2AD7`).
const CHILD_LINES: [&str; 35] = [
    "KIND_0_0",
    "KIND_1_2",
    "KIND_2_0",
    "KIND_2_3",
    "KIND_3_1",
    "KIND_3_6",
    "KINDGENERVT_2",
    "KINDGENERVT_4",
    "KINDGENERVT_5",
    "KID01",
    "KID02",
    "KID03",
    "KID04",
    "KID05",
    "KID06",
    "KID07",
    "KID08",
    "KID09",
    "KID10",
    "KID11",
    "KID12",
    "KID13",
    "KID14",
    "KID15",
    "KID16",
    "KID17",
    "KID18",
    "KID19",
    "KID20",
    "KID21",
    "KID22",
    "KID23",
    "KID24",
    "KID25",
    "KID26",
];
/// How near the hero a hostile creature comes at it from, and how far it follows it before it
/// gives up (`0x542B20`, `0x4E1B5F`).
const ATTACKS_WITHIN: f32 = 800.0;

/// The types of a target that an idle creature comes at with a straight line to it and no way
/// (`0x4FCC50`, read at `0x544270`; [`Mind::think`]).
pub const FOUGHT_WITH_NO_WAY: [u32; 3] = [203, 351, 352];
const GIVES_UP: f32 = 2_000.0;
/// In how many ticks of one an idle hostile creature looks among the creatures of its sector for
/// one that fights, and of how many cases it takes each it finds in all but one (`0x5433AB`,
/// `0x5435CC`–`0x543616`).
const LOOKS_FOR_FOES: u32 = 3;
const TAKES_FOE: u32 = 3;
/// The side whose creatures look at every idle take-up and take any creature hostile to them but
/// those of the sides [`SPARED_BY_SIDE_5`] (`0x5433BD`, `0x543585`–`0x5435CA`).
const LOOKS_ALWAYS: u8 = 5;
const SPARED_BY_SIDE_5: [u8; 3] = [3, 5, 6];
/// The types that the look of the type [`AGAINST_ALL`], which looks at every idle take-up, passes
/// over when they neither fight nor stand nearer than the hero (`0x5433D6`, `0x543585`–`0x5435CA`).
const SPARED_BY_AGAINST_ALL: [u32; 4] = [AGAINST_ALL, 55, 99, 109];
/// How near a guard attacks the nearest creature hostile to it (`0x4EF150`, `0x4EEE40`).
const GUARD_ATTACKS: f32 = 500.0;
/// The size of a creature of a type without one of its own, of which the reach of two creatures
/// is the mean ([`size`], [`reach`], `0x4DBC60`), the band about the reach a creature keeps
/// (`0x4E0300`), and the face of `rand() % 11` above which it comes on at a run (`0x4E13CD`).
pub const SIZE: u32 = 130;
const BAND: f32 = 15.0;
const RUNS_ABOVE: u32 = 3;
/// How near the hero a wounded creature flees, and in how many ticks of one it does
/// (`0x4E0300`); the leash's distances from home, the nearer for a creature more than
/// [`LEASH_LEVELS`] above its target, and how far its target stands for it to hold
/// (`0x4E4023`–`0x4E419C`, [`Mind::leash`]).
const FLEES_WITHIN: f32 = 199.0;
const FLEES_ONE_IN: u32 = 8;
/// How many levels above its own a magician's target stands at least, that the end of its stand
/// may flee it (`0x4E0ACA`–`0x4E0B46`).
const STAND_FLEES_ABOVE: u32 = 2;
/// The bit of the mark (`+0x25F`) of a creature that dodges, and the type that dodges by a coin
/// whatever its mark (`0x4E0C93`–`0x4E0CB0`; docs/re/fight.md, "Melee: the AI's state 4").
const DODGES_MARK: u16 = 0x10;
const DODGES_BY_COIN: u32 = 73;
/// How near its target a creature dodges, and how many levels above its own its target's stands
/// at least (`0x4E0CB8`, `0x4E0D24`–`0x4E0D40`).
const DODGES_WITHIN: f32 = 200.0;
const DODGES_BELOW: u32 = 2;
/// How many times its distance from its target a dodge's point lies beyond its place along each
/// axis at most, its factor `rand() % 5 + 1` drawn for x, then for y (`0x4E0DC2`–`0x4E0E58`).
const DODGES_FOR: u32 = 5;
/// The flight's order to a struck creature (`0x539F60(0)`, [`runs_off`]): how far beyond its
/// place it runs along the line from its target, the distances from its target between which it
/// runs so, and how far about itself along each axis it runs otherwise.
const RUNS_OFF_FOR: f32 = 700.0;
const RUNS_OFF_ALONG: (f32, f32) = (10.0, 1_000.0);
const RUNS_OFF_ABOUT: i32 = 400;
const LEASH: f32 = 2_500.0;
const LEASH_FAR: f32 = 5_000.0;
const LEASH_LEVELS: u32 = 3;
const LEASH_BEYOND: f32 = 533.0;
/// The places about the hero of the second, third and fourth of its list of hostiles
/// (`0x4E224E`): the directions from the hero along the world's `+x`, `−y` and `+y`, at `R − 15`
/// from it, and how near its place a creature's walk there stops (`+0x176` 40).
const PLACES: [Spot; 3] = [
    Spot::new(1.0, 0.0),
    Spot::new(0.0, -1.0),
    Spot::new(0.0, 1.0),
];
const PLACE_WITHIN: f32 = 40.0;
/// The step's counters (docs/re/fight.md, "Stepping off its target"): above how many ticks
/// each a creature moving in its band's sub-state strikes at once (`0x4E441A`–`0x4E446C`), and
/// how near the point they steer it to its walk stops (`+0x176` 20, `0x4E4509`–`0x4E451E`).
const STEERS_FOR: u8 = 3;
pub const STEERED_WITHIN: f32 = 20.0;
/// What the casters write in the step's counter `+0x12B` (docs/re/ai.md, "The creatures'
/// spells"): at each walk into their band (`0x4E1CAC`, `0x4E1D6E`), and at a special's order,
/// which their band's entry asks of it (`0x4D54FD`–`0x4D5543`).
const BAND_WALKED: u8 = 1;
const ORDER_GIVEN: u8 = 2;
/// How near a door or a container one that went for it turns it, standing, a hero or a creature:
/// the rounded root of their squared distance on the ground compared at `0x53BE8C`.
pub const OPENS_WITHIN: f32 = 300.0;
/// How near the door's point, along each axis, one that goes for the door stands at the order
/// rather than walks (`0x53A3C7`–`0x53A41D`), and how near the point its walk there stops
/// (`+0x176` 20, `0x53A4CE`–`0x53A562`).
pub const AT_THE_DOOR_POINT: f32 = 25.0;
pub const AT_THE_DOOR: f32 = 20.0;
/// How an archer of the class `class` backs off by its roll `roll` of 0 or 1 (`0x4DBFC0`): at a
/// run on 0, at a walk for class 5; at a walk backwards on 1 (`+0x200` bit `0x800`, #3948).
/// Whether it runs, and whether backwards.
fn backs_off_how(roll: u32, class: u8) -> (bool, bool) {
    let backwards = roll != 0;
    (!backwards && class != 5, backwards)
}

/// The archers' band (`0x4DBFC0`): nearer than 300 an archer backs off, up to ten times between
/// its shots, and farther than 800 it comes on, stopping within 450; between, without a straight
/// line to the hero, it goes round to its place turned about the hero by up to 30° either way,
/// stopping within 25; deciding, it shoots from 250 to 650, and moving, anywhere in the band.
const KEEPS: (f32, f32) = (300.0, 800.0);
const BACKS_OFF: u8 = 10;
const COMES_WITHIN: f32 = 450.0;
const GOES_ROUND: u32 = 30;
const GOES_ROUND_WITHIN: f32 = 25.0;
const SHOOTS: (f32, f32) = (250.0, 650.0);
/// The archers' switch to melee (`0x4D4B70`, docs/re/fight.md, "The archers"): an archer whose
/// target attacks it from within 1.5 times the reach between them (`0x4DBC60`) goes to melee in
/// one case of two; before its sub-states, one of class 5 within 150 of its target goes in one
/// case of four, its bow put away, unless its mark (`+0x25F`) is the black rider's 10
/// (`0x4DBFC0`); and a creature that went to melee from its bow takes one again for a target
/// beyond its reach + 100 (`0x4D4A80`).
const SWITCHES_WITHIN: f32 = 1.5;
const DROPS_BOW_WITHIN: f32 = 150.0;
const KEEPS_BOW_MARK: u16 = 0xA;
/// How near a rider shoots at once in the sub-state 1 of its fight at range, whatever its walk
/// and its line (`0x4DC693`–`0x4DC698`; docs/re/fight.md, "A rider at range", #4310).
const RIDER_SHOOTS: f32 = 800.0;
/// The charge (the melee's sub-states 11 and 12, `0x4E2E93`–`0x4E345F`; #2288): one decision
/// in eleven of a riding black rider (`rand() % 11` above 9, `0x4D5A98`), its run at its target
/// until within the reach less 15 or for 20 updates, its legs away of 400 turned ±30°, at most
/// 10, ridden on within 300 of the target, and from 300 its charge again in one case of three
/// with the effect 24 for 10 s.
const CHARGES_ONE_IN: u32 = 11;
/// The hornet hunter's charge, in one decision of three (`0x4DB7B6`: `R(0, 2)` of 2).
const HUNTER_CHARGES_ONE_IN: u32 = 3;
const CHARGE_SHORT: f32 = 15.0;
const CHARGE_UPDATES: u8 = 20;
const CHARGE_AWAY: f32 = 400.0;
const CHARGE_TURN: f32 = 30.0;
const CHARGE_LEGS: u8 = 10;
const CHARGE_LEAVES: f32 = 300.0;
pub const CHARGE_EFFECT_SECONDS: f32 = 10.0;

/// A riding black rider's charge's step, or the hornet hunter's (#2562).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Charge {
    #[default]
    None,
    /// Its run at its target, of the updates run.
    Run(u8),
    /// Its ride away, of the legs ridden.
    Away(u8),
}
/// The marks of a creature that swoops at its target in melee (`0x4D74F9`–`0x4D765B`;
/// docs/re/ai.md, "The flyers", "Swooping"), each the whole mark, its `0xF000` bits with it, as the
/// specials' dispatch compares it (`0x4D51B1`, #3972): `0x80`, which the Vampiress's distracting
/// bat 595 takes as her art 1036 makes it ([`Mind::distracts`]), and `0x100`, which her blood bat
/// 594 of 1035 takes ([`crate::arts::BAT_FEEDS`], [`crate::arts::bat_mark`]); the dark elves'
/// `0x1FF` and 701's `0x1FE`, which hold both bits, have cases of their own.
const SWOOPS: [u16; 2] = [0x80, 0x100];
/// The mark of the flyers that take their swoop at a melee decision on the ground by a roll
/// `rand() % 4` of [`SWOOP_ROLL`], the gargoyles, the harpies and the flight lizards (the table
/// `0x4DB7E0` → `0x4D74F9`; docs/re/ai.md, "The flyers", #3707), and how near its target a pass
/// must be at least to strike (`0x4E24E7`: on its target's own point it strikes nothing).
const SWOOPS_BY_ROLL: u16 = 0x2;
const SWOOP_ROLL: u32 = 3;
const SWOOP_NEAREST: f32 = 1.0;
/// A swooping flyer's band of its target, the two creatures' reach less this (`0x4DBC60` less
/// 15), within which its pass strikes, and how far beyond its target the pass takes it
/// (`0x4E24CC`–`0x4E2B7B`).
const SWOOP_BAND: f32 = 15.0;
pub const SWOOP_BEYOND: f32 = 350.0;
/// Its turn (`0x4E2B80`–`0x4E2E8E`): nearer than 300 to its target and farther than 450 from its
/// home (the original's beyond 32,000 along an axis is farther too) it flies off to 350 from the
/// target on its own side;
/// farther than 750 it flies at the target; moving with its heading's cosine to the target below
/// 0.8, it flies to a point 300 off along its heading turned by 0.05 rad, else it passes again
/// (docs/decisions/ai.md, "A swooping flyer's turn").
const TURN_NEAR: f32 = 300.0;
const TURN_HOME: f32 = 450.0;
const TURN_OFF: f32 = 350.0;
const TURN_FAR: f32 = 750.0;
const TURN_COSINE: f32 = 0.8;
const TURN_STEP: f32 = 0.05;
const TURN_AHEAD: f32 = 300.0;

/// A swooping flyer's step in melee (`+0x2A0`'s sub-states 7 and 8): its pass through its
/// target, and its turn back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Swoop {
    #[default]
    Pass,
    Turn,
}

/// What a swooping flyer's pass does to it after its strike ([`pass_terror`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassTerror {
    /// It flies on.
    Flies,
    /// It is set down ([`Mind::set_down`]).
    SetDown,
    /// It is set down, and [`PASS_CAGES`] plant cages hold it.
    Caged,
}

/// How many plant cages a swooping flyer's pass's terror makes about it (`0x4E26F1`).
pub const PASS_CAGES: u32 = 10;

/// The type of the mark 9 (`TYPE_NPC_TATZELANNOY`, `0x43C540`), whose special is its dash at its
/// target (docs/re/ai.md, "The other marks", #4133).
pub const DASHER: u32 = 56;
/// Its dash's decision: one tick in [`DASH_ONE_IN`] (`rand() % 11` of 0, `0x4D5B77`), its target
/// farther than [`DASH_FROM`] and nearer than [`DASH_TO`] (`0x5370B0`), with a straight way to it
/// tested against terrain and triggers with own id (skipping creatures, `0x4D5B20`,
/// [`Pursuit::way`]).
const DASH_ONE_IN: u32 = 11;
pub const DASH_FROM: f32 = 150.0;
pub const DASH_TO: f32 = 700.0;
/// A tick of its dash ([`dash_line`]): of the line of cells to its target at most [`DASH_LINE`]
/// steps, and a figure at its first step and at every [`DASH_EVERY`]th after it.
const DASH_LINE: u32 = 110;
const DASH_EVERY: u32 = 19;
/// Its dash's strike's knock-back, the event 3 of the strength 60 (`0x4E1641`).
pub const DASH_KNOCKBACK: f32 = 60.0;

/// The places of one tick of the type 56's dash from `from` at its target `to` (`0x4E18CF`,
/// `0x4E1A0F`, `0x4E1A29`; docs/re/ai.md, "The other marks", the mark 9, #4133): along the line
/// of cells to its target, its steps the longer of the two distances in whole units, at most
/// [`DASH_LINE`] of them taken, the point after its first step and after every [`DASH_EVERY`]th
/// after it, each a figure of it in sparks; it stands on the last after the tick. A point lies its
/// steps along the longer axis, the other axis following the line's slope to the nearest whole
/// unit (seen: 89 across after 96 along a line of (−376, +407)), so that a tick takes it 96 on.
pub fn dash_line(from: Spot, to: Spot) -> Vec<Spot> {
    let delta = Spot::new((to.x - from.x).trunc(), (to.y - from.y).trunc());
    let steps = delta.x.abs().max(delta.y.abs());
    let taken = steps.min(units(DASH_LINE));
    (0_u32..)
        .map(|k| k * DASH_EVERY)
        .take_while(|&count| units(count) < taken)
        .map(|count| {
            let along = units(count + 1) / steps;
            Spot::new(
                from.x + (delta.x * along).round(),
                from.y + (delta.y * along).round(),
            )
        })
        .collect()
}

/// How near two places lie, in whole units, where a creature stepping off its target takes its
/// direction by a roll (`0x4E1E9F`).
const STEP_OFF_ROLLS_WITHIN: f32 = 2.0;
/// The original's pi in the roll's degrees (the double at `0x890F10`).
#[expect(
    clippy::approx_constant,
    reason = "the original's own 3.14, not pi, which moves a step of 100 by a unit at some angles"
)]
const STEP_OFF_PI: f64 = 3.14;

/// The point to which a creature nearer than its band to its target steps back as it decides
/// (`0x4E1E22`–`0x4E1F57`; docs/re/fight.md, "Stepping off its target", #4134): `reach` from its
/// own place `here`, the middle of its band, along the line from its target `target` through
/// it, their distance a whole number rounded to the nearest and each axis's share cut toward 0
/// as the integer division cuts it; where the two places lie within 2 units, at an angle of a
/// roll of whole degrees, pi taken as 3.14, each axis's share cut toward 0. So a creature 75
/// from its target steps `reach` away from it, and one on its target's place steps off it.
pub fn step_off(here: Spot, target: Spot, reach: f32, rng: &mut impl Dice) -> Spot {
    let (dx, dy) = ((here.x - target.x).trunc(), (here.y - target.y).trunc());
    let d = (dx * dx + dy * dy).sqrt().round();
    if d <= STEP_OFF_ROLLS_WITHIN {
        let angle = f64::from(rng.below(360)) * STEP_OFF_PI / 180.0;
        let reach = f64::from(reach);
        return Spot::new(
            here.x + narrow((reach * angle.cos()).trunc()),
            here.y + narrow((reach * angle.sin()).trunc()),
        );
    }
    Spot::new(
        here.x + (reach * dx / d).trunc(),
        here.y + (reach * dy / d).trunc(),
    )
}

/// The point to which a creature of the heroes' class that moves nearer than its band to its
/// target pushes it as it strikes at once (`0x4E4589`–`0x4E4672`; docs/re/fight.md, "Stepping
/// off its target", #4156): the band's lower bound, `reach` less 15, from its own place `here`
/// along the line from it through its target at `target`, their distance a whole number
/// rounded to the nearest and each axis's share cut toward 0 as the integer division cuts it;
/// its own place where the two stand on one, the line's vector 0. So the creature it walks
/// into is put back to the band's lower bound.
pub fn push_off(here: Spot, target: Spot, reach: f32) -> Spot {
    let (dx, dy) = ((target.x - here.x).trunc(), (target.y - here.y).trunc());
    let d = (dx * dx + dy * dy).sqrt().round();
    if d == 0.0 {
        return here;
    }
    let lo = reach - BAND;
    Spot::new(
        here.x + (lo * dx / d).trunc(),
        here.y + (lo * dy / d).trunc(),
    )
}

/// The point to which the step's counters steer a creature moving in its band's sub-state
/// (`0x4E4474`–`0x4E4502`; docs/re/fight.md, "Stepping off its target", #4401): `reach`, the
/// band's middle, from its target at `target` along the line from it through the creature at
/// `here`, their distance a whole number rounded to the nearest, 1 where it is 0, and each
/// axis's share cut toward 0 as the integer division cuts it; the target's own place where the
/// two stand on one.
pub fn steered_to(here: Spot, target: Spot, reach: f32) -> Spot {
    let (dx, dy) = ((here.x - target.x).trunc(), (here.y - target.y).trunc());
    let d = (dx * dx + dy * dy).sqrt().round().max(1.0);
    Spot::new(
        target.x + (reach * dx / d).trunc(),
        target.y + (reach * dy / d).trunc(),
    )
}

/// How far from a creature that does not move, along each axis, the point of an order to walk
/// only turns it to face the point (the event 4, `0x52F07A`–`0x52F0E9`; docs/re/ai.md, "An order
/// to walk: the event 4").
pub const ORDER_TURNS_WITHIN: f32 = 30.0;

/// Whether a creature at `here` walks to the point `to` of an order to walk (the event 4,
/// `0x52F07A`–`0x52F177`; docs/re/ai.md, "An order to walk: the event 4", #4156): moving
/// (`moving`, the action 1), whatever the point; standing or striking, to a point farther than
/// [`ORDER_TURNS_WITHIN`] along an axis, a nearer one only turning it to face the point.
pub fn walks_to_order(moving: bool, here: Spot, to: Spot) -> bool {
    moving
        || (to.x - here.x).abs() > ORDER_TURNS_WITHIN
        || (to.y - here.y).abs() > ORDER_TURNS_WITHIN
}

/// A whole number of units of the original's doubles as a float.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a whole step of a few hundred units, which an f32 holds exactly"
)]
fn narrow(value: f64) -> f32 {
    value as f32
}

/// The terror of a swooping flyer's pass on its target, after its strike (`0x4E25E0`–`0x4E28A4`;
/// docs/re/ai.md, "The flyers", #3597): the target's items giving the effect 855 of the value
/// `caging` (`0x4E2616`) and its set 41 the faces `faces` of 101 (M16, `⌊20·D⌋`,
/// `set_bonuses::Stats::terror_faces`), by two rolls of `R(0, 100)`: the flyer is set down where
/// 855 is above 0, or else where `terror` falls below `faces` (`0x4E263D`); and caged where 855
/// holds and `cage` falls below its value (`0x4E26F1`), set 41 alone rolling against 0.
pub fn pass_terror(caging: f32, faces: u32, [terror, cage]: [u32; 2]) -> PassTerror {
    let bears = caging > 0.0;
    if !bears && terror >= faces {
        PassTerror::Flies
    } else if bears && f64::from(cage) < f64::from(caging) {
        PassTerror::Caged
    } else {
        PassTerror::SetDown
    }
}

/// The chance in 101 that a blow of `damage` fells a swooping flyer left at `health` by it, the
/// struck one taking its attacker (`0x535CDD`–`0x535CF6`): `⌊100·d/(h + d)⌋`, 0 for a blow of no
/// damage (docs/re/ai.md, "Foes among the creatures"; seen, #3499).
pub fn swoop_fall_chance(damage: u32, health: u32) -> u32 {
    let whole = u64::from(damage) + u64::from(health);
    if whole == 0 {
        return 0;
    }
    u32::try_from(100 * u64::from(damage) / whole).unwrap_or(0)
}

/// Whether a roll of 0 to 100 (`rand() % 101`, `0x443B20(0, 100)`) below `chance` fells the
/// flyer ([`swoop_fall_chance`]).
pub fn swoop_falls(roll: u32, chance: u32) -> bool {
    roll < chance
}

/// How long a felled swooping flyer's AI stands, its knock-back's hold (`+0x200` bit `0x40000`,
/// its timer set 3 s on, the float at `0x890768`).
pub const SWOOP_FALL_HOLD: f32 = 3.0;

/// The throw that hops a felled swooping flyer from where it is, with no spin: its velocity on
/// the ground and its rise (`0x44DED0`'s first three arguments in `0x535C89`–`0x535D89`).
pub const SWOOP_FALL_HOP: [f32; 2] = [1.0, 1.0];
pub const SWOOP_FALL_RISE: f32 = 50.0;

/// How far beyond its reach its target stands for a creature that went to melee from its bow to
/// take one again (`0x4D4A80`, the archers' switch above).
const TAKES_BOW_BEYOND: f32 = 100.0;
/// The weapons of the switch, `items.pak` types made at the creature's level (`0x5D5080`): the
/// four of melee, held in the right hand, and the two bows, held in the left.
pub const SWORD: u32 = 1753;
pub const DAGGER: u32 = 1712;
pub const SWORD_BASTARD: u32 = 1724;
pub const STREITKOLBEN: u32 = 1719;
pub const BOW_SHORT: u32 = 1732;
pub const BOW_LONG: u32 = 1733;
pub const SWITCHED: [u32; 6] = [
    SWORD,
    DAGGER,
    SWORD_BASTARD,
    STREITKOLBEN,
    BOW_SHORT,
    BOW_LONG,
];
/// The black rider, the creature of class 5 that takes the bow-taking's bit back, and the goblin
/// warrior, which takes it back only in one case of three (`0x4D4B70`).
pub const BLACK_RIDER: u32 = 256;
const GOBLIN_WARRIOR: u32 = 76;
/// The black horse, which takes no idle action, as no creature riding takes one (`0x54EA61`).
pub const BLACK_HORSE: u32 = 261;
/// How far from the hero a creature of a behaviour goes dormant again (`0x5370B0`, the distance).
pub const BEHAVES_WITHIN: f32 = 1_500.0;
/// The distance from the hero by whose whole parts a creature's timer is set back a second each
/// as its behaviour leaves it dormant far (`0x4EF3BC`–`0x4EF448`, `0x4EF998`–`0x4EFA26`,
/// `0x4F065A`–`0x4F06F0`, `0x4F0B49`–`0x4F0BCF`; docs/re/ai.md, "A behaviour's far dormancy"):
/// 250 for followers of the flag 4, guards, farm animals and townsfolk, and 150 for wild animals
/// (`0x4F0035`, [`FAR_WILD_PER_SECOND`]).
const FAR_PER_SECOND: f32 = 250.0;
const FAR_WILD_PER_SECOND: f32 = 150.0;
/// The share of its roll from 1 to 10 that a creature's timer gains as its behaviour leaves it
/// dormant far (the float at `0x890910`; docs/re/ai.md, "A behaviour's far dormancy").
const FAR_ROLL_SHARE: f32 = 0.333_333_34;
/// One that an animal may fear ([`Mind::fears`]): where it stands, whether it is an animal (the
/// types that `0x426A30` and `0x4266F0` test, of the classes 4 and 6), its flags word (`+0x1F4`),
/// whether it attacks (`0x4EB890`: it has a target in the AI's state 4 or 8, or its action's in
/// the action 3 or 5 or the state 6 or `0xB`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fearsome {
    pub at: Spot,
    pub animal: bool,
    pub flags: u32,
    pub attacks: bool,
}

/// How far a woman's partner stands for her slap at their meeting: farther than 100 and nearer
/// than 140 (`0x4FC490`).
const SLAPS_FROM: f32 = 100.0;
const SLAPS_TO: f32 = 140.0;

/// The jugglers' types, and the flag they take at their first update, with which a juggler is a
/// townsperson that always rolls 9 and plays its instrument ([`roll`]).
const JUGGLERS: [u32; 4] = [78, 79, 82, 104];
const JUGGLER: u32 = 0x1000_0000;
/// How near a creature other than an animal makes a wild animal flee and a farm animal step away,
/// and how near one that attacks makes either (`0x4EF150`, #1364).
const FLEE: f32 = 300.0;
const SHY: f32 = 200.0;
const FLEE_ATTACKER: f32 = 800.0;
/// How far from home along an axis brings a wild animal back, within 50 of it.
const ROAMS: f32 = 380.0;
const BACK: i32 = 50;
/// How far about home the animals stroll: the wild within 100, the farm within 150.
const STROLL_WILD: i32 = 100;
const STROLL_FARM: i32 = 150;
/// How far about itself a townsperson whose roll stops by a door's point walks off (`0x4F332F`).
const WALKS_OFF: i32 = 250;
/// How far from its post along an axis sends a guard back to it, and how far about it a guard
/// strolls.
const POST: f32 = 90.0;
const STROLL_GUARD: i32 = 200;
/// The chance of a stroll, a tick's 1 in 101 (`0x4EF150`, `rand() % 101`), about one in 11 s at
/// the world's tick of 108 ms on average (#608, #617).
const STROLLS: u32 = 101;
/// How near the one it fears a flyer on the ground takes off rather than walking away: a wild
/// animal from its flight below 200 (`0x4F03A1`), a farm animal from its step away below 231
/// (`0x4F0953`).
const TAKES_OFF_WILD: f32 = 200.0;
const TAKES_OFF_FARM: f32 = 231.0;
/// How far a wild flyer's take-off carries it (`0x4F03CA`–`0x4F0451`):
/// along each axis away from the one it fears five times the run's draw, and 400 times that
/// axis's distance over the whole, its sign not taken.
const TAKE_OFF_RUNS: f32 = 5.0;
const TAKE_OFF_LINE: f32 = 400.0;
/// A flyer's speed aloft, before its pace, at the run's gait whatever its type's speeds
/// (`0x4F75F0`).
pub const FLIES_AT: f32 = 200.0;
/// How high over the ground a flyer flies, and how fast it climbs there and comes down
/// (`0x5941A0`: `0x596600`, `0x596AB7`, `0x598EAF`).
pub const FLIES_HIGH: f32 = 120.0;
pub const CLIMBS: f32 = 110.0;
/// The types that keep flying where their flight comes down to the ground (`0x598FDD`): the
/// Daemon's type 9, the hornets 190, 335 and 336 and the bats 514, 515 and 594 to 596; the bats,
/// whose clips fly, climb to none, and the Daemon's type 9 to 60 (`0x596600`).
const KEEP_FLYING: [u32; 9] = [9, 190, 335, 336, 514, 515, 594, 595, 596];
const BATS: [u32; 5] = [514, 515, 594, 595, 596];
const DAEMONS_TYPE: u32 = 9;
const DAEMONS_TYPE_HIGH: f32 = 60.0;
/// The chance that an idle creature sharing its cell parts, a tick's 1 in 6 (`0x544890`), and how
/// far about home or itself it goes.
const PARTS: u32 = 6;
const PART: i32 = 100;
/// The flag that keeps a creature from parting and from its idle action (`CreateNPC`'s tag
/// `0x74`; `0x54EACB`).
const STAYS: u32 = 0x800_0000;
/// How near the hero a creature not hostile that walks steps aside, how far about itself it
/// looks for a point it reaches, and in how many tries (`0x547070`).
const ASIDE_WITHIN: f32 = 91.0;
const ASIDE: i32 = 200;
const ASIDE_TRIES: usize = 10;
/// The ticks from the one that puts a creature's melee to its decision to the decision's first
/// walk or strike, that one's own among them: the decision comes at its next update and acts at
/// the one after (the sub-states 0 and 6, `0x4E09D7`; docs/re/fight.md, "The decision's tick",
/// #466, #4308).
const DECIDES_IN: u8 = 2;

/// [`Mind::rides`] as a save holds it: the `Option<bool>` of the saves before it, whose boolean,
/// the rider's id's parity that nothing reads, is written `false` and passed over as read.
mod saved_rides {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[expect(
        clippy::trivially_copy_pass_by_ref,
        reason = "serde's `with` hands the field by reference"
    )]
    pub fn serialize<S: Serializer>(rides: &bool, serializer: S) -> Result<S::Ok, S::Error> {
        rides.then_some(false).serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
        Ok(Option::<bool>::deserialize(deserializer)?.is_some())
    }
}

/// A creature's mind while no foe is near, and in its fight, with the hero or a creature, which
/// a save keeps whole (the original's creature's AI's state and order, `+0xFC` to `+0x14F`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Mind {
    /// Where it was made, the point it goes home to.
    pub home: Spot,
    /// Its flags word (`+0x1F4`, `ways::flags_word`).
    pub flags: u32,
    /// Made by a sector's `Enter` function (`+0x14` bit `0x80000000`): its steps turn about the
    /// hero and move its home.
    pub enter: bool,
    /// Its group, if it is in one (`+0x249`).
    pub group: Option<u32>,
    /// Its walk speed in world units a second, before the game's speed, and its run speed.
    pub speed: f32,
    pub run: f32,
    /// Its type, and its `Creature.pak` class: the animals (4 and 6) flee from the others.
    pub creature: u32,
    pub class: u8,
    /// Its mark as the specials changed it, a Fetzer's phase (#2568), none where it is its
    /// type's ([`Mind::mark`]).
    pub phase: Option<u16>,
    /// Its side (`+0x1F0`), by which it is hostile to the hero or not ([`hostile_to_heroes`]):
    /// as the creature maker leaves it for the flags' bit 0, which it sets on a creature that it
    /// makes hostile ([`made_side`]), unless its maker gives it another ([`created_side`]).
    pub side: u8,
    /// Whether it has a dialogue (`+0x245`, `sdk_STAMP_IDX` `0x5498F0`), which holds it: a
    /// townsperson keeps still, a guard does not stroll, a crowded creature does not part.
    pub dialogue: bool,
    /// Whether `CreateNPC`'s tags `0x1A` or `0x70` to `0x72` keep it (`+0x200` bit `0x200`, with
    /// `0x100` for `0x1A`, `0x482510`), which the lens takes for talkable (`0x54FBC0`, #3107).
    pub kept: bool,
    /// Whether it is a trader: a smith, a merchant or a wizard (`+0x200` bits `0x1000`, `0x2000`,
    /// `0x4000`, `0x4000000`, `CreateNPC`'s tags `0x23`, `0x24`, `0x25`, `0x64`), which the
    /// townsfolk visit, which does not part and which a meeting does not stop.
    pub trader: bool,
    /// Its level (`+0x3FE`, `fight::level`).
    pub level: u32,
    /// A peaceful creature awake, which takes its behaviour at every tick while it stands.
    pub active: bool,
    /// Whether it holds a ranged weapon in a hand (item category 5, weapon kinds 7, 12, 13 and 14,
    /// `0x427ED0`), with which it fights at range (the AI's state 8, `0x4DBFC0`).
    pub ranged: bool,
    /// Whether it holds something of a class other than 0 (`0x546F80(0)`), which its size takes
    /// for some types ([`size`]).
    pub armed: bool,
    /// Whether its type is big (`Creature.pak` flags bit `0x02`, `0x426CB0`), which a kick knocks
    /// back less often (`arts::knockback_chance`).
    pub big: bool,
    /// Whether its type flies (`Creature.pak` flags bit `0x01`, `0x426CF0`, [`crate::ways::FLIES`]),
    /// whether it flies now (`+0x1F4` bit `0x200000`), and its speed aloft, by its pace
    /// ([`FLIES_AT`]).
    pub flies: bool,
    pub flying: bool,
    pub fly: f32,
    /// Whether it comes down from aloft, its flying taken in melee ([`Mind::pursue`]), rather
    /// than set on the ground at once as its death sets it (#2577).
    pub descends: bool,
    /// Whether its sides are turned over (`+0x1F4` bit `0x40000`, which the effect 14 sets, the
    /// Seraphim's conversion's): every answer of hostility between it and another, the hero
    /// among them, is the other way about (`0x423580` at `0x4238C6`).
    pub turned: bool,
    /// Whether it is confused (`+0x1F4` bit `0x20000`, which the effect 13 sets, the confusion's,
    /// the fog's and the Vampiress's domination's): its idle action passes it over
    /// ([`idle_action`], `0x54EA6E`), so that it neither steps nor fidgets. Its effects give it
    /// again after a load.
    #[serde(skip)]
    pub confused: bool,
    /// Whether it bears a name of its own, its key (`+0x3C`) not 0: a `CreateNPC`'s `res:` name, a
    /// fill's rule's or a `SetGroupState`'s, so that its `sdk_REFKEY` (`0x44A1C0`) is not its type.
    /// Its idle action passes it over ([`idle_action`], `0x54EADB`–`0x54EAE5`), and its group's step
    /// moves not its home ([`Self::fellow_steps`], `0x54F3FA`). Its names give it again after a
    /// load.
    #[serde(skip)]
    pub named: bool,
    /// Whether the friendship of its side with the heroes' is broken: a soldier's ([`SOLDIERS`])
    /// while a hero bears a horse's theft's effect 19 (`0x582D50` at `0x584616` sets the
    /// relation of the sides 7 and 1 to 0, keeping the one before, which its end `0x586D80`
    /// puts back; #2320).
    pub provoked: bool,
    /// Whether it is an animal that the hero's items' bonus 864 makes its foe (`+0x200` bit
    /// `0x10000000`, [`animals_foe`], #3395).
    pub foe_of_bearer: bool,
    /// What a townsperson does (`+0x261`, [`activity`]), whose icon its draw shows while Alt is
    /// held ([`activity_icon`]); written as it takes up a doing, kept until the next.
    pub activity: u16,
    /// The fidgets' slots its model has (`+0xF8`): bit `i` the slot `180 + i`, `*_FUN_IDLE_*`
    /// ([`FUN_SLOTS`]), which the idle action's fidget tries.
    pub fun: u16,
    /// Whether its type is a woman's: its `items.pak` name holds `_FEM` as written
    /// (`0x43CED0`, `strstr`), which a meeting's slap takes ([`Self::slaps`]).
    pub woman: bool,
    /// Whether it fights (the AI's state 4, `0x4E0300`, or 8), the hero or a creature, and whether
    /// it has fled in this fight (`+0x1F4` bit `0x200`).
    fighting: bool,
    fled: bool,
    /// The low bit of its word `+0x25D`, which each decision of its melee's sub-state 6 flips
    /// and its dodge then reads ([`dodges`]), cleared as it is made (`0x52DE40`) and written by
    /// [`Self::counts`].
    #[serde(default)]
    dodge_bit: bool,
    /// Whether its melee's next decision is of the sub-state 6 (`+0xFE`), after a strike that
    /// did not chain ([`Self::ends_strike`]) or after a walk of that sub-state ended
    /// ([`Self::walk_goes_on`]), which alone flips [`Self::dodge_bit`]; a save keeps it not.
    #[serde(skip)]
    sixth: bool,
    /// Whether its specials' last answer was a decision of its stand under the special mode
    /// ([`Self::cast`]), which flips not [`Self::dodge_bit`] and keeps [`Self::sixth`].
    #[serde(skip)]
    stood: bool,
    /// Whether [`Self::decides_first`] made its melee's decision's dodge and flight, which
    /// [`Self::pursue`] then makes not.
    #[serde(skip)]
    asked_first: bool,
    /// Whether its specials stopped it out of its fight to take the idle action, which its next
    /// thought takes ([`Self::think`], `0x4D9C20`; docs/decisions/ai.md, "A Fetzer's idle action
    /// at its next thought").
    #[serde(skip)]
    idle_asked: bool,
    /// Whether a hero's bonus 846 split it, or it was made of a split (`+0x1FC` bit 2,
    /// [`Mind::split_off`]), which splits it no more.
    #[serde(default)]
    split: bool,
    /// Whether it holds `+0x200` bit `0x10`, waiting in its queue on a `Wait` of the conditions
    /// `0x58` to `0x5C` ([`Self::waits`], #3253) or emerged ([`Self::emerges`]): it takes no event
    /// `0x100` and does not part.
    deaf: bool,
    /// A caster's (`crate::casts`, #1852): the second of the real clock from which it may cast
    /// again (`+0x24D`), the decisions it stands facing its target (`+0x129`) and whether it
    /// walks into its band (the melee's sub-state 1 in the special mode); its decisions on its
    /// casting path count in [`Self::comes`]'s byte and its orders in [`Self::mirrors`]'s. The
    /// stand runs whatever the sub-state of the decision that set it (docs/decisions/ai.md, "The
    /// specials' walks run their counts whatever the sub-state").
    cast_deadline: f64,
    stands: u8,
    banding: bool,
    /// A magician's world's ticks still to stand where its band's walk ordered none, the melee's
    /// sub-states 1 and 2 of the special mode, before it decides at the next
    /// ([`Self::keeps_mages_band`]).
    #[serde(default)]
    band_waits: u8,
    /// What its last decision asks of its group's list ([`Self::takes_call`]).
    #[serde(skip)]
    call: Option<Call>,
    /// Whether it takes the hero for its target as its cast ends, or at once where its decision
    /// dropped the cast's order ([`Self::turns_to_hero`]; Anducar's guard's `+0x110`).
    #[serde(default)]
    hero_after_cast: bool,
    /// In melee: whether it walks to its place about the hero for this tick (the sub-state 5),
    /// and then at a run.
    placing: Option<bool>,
    /// In melee: whether it stepped back from the hero, the sub-state 2 that a step back leaves
    /// it in (`0x4E210A`): steered by the hero alone while it moves, and striking where it stands
    /// once it stops.
    stepped: bool,
    /// The byte `+0x12A`: in melee, the step's counter of its ticks moving in the band's
    /// sub-state beyond the band or its target on another level ([`Mind::pursue`]), a byte that
    /// wraps; a caster's decisions on its casting path, which the specials count in it too
    /// (docs/re/fight.md, "Stepping off its target").
    #[serde(default)]
    comes: u8,
    /// The byte `+0x12B`: in melee, the step's counter of its ticks steered by the mirror
    /// ([`Mind::mirrored`]), a byte that wraps; [`BAND_WALKED`] at a caster's walk into its
    /// band and [`ORDER_GIVEN`] at a special's order ([`Self::cast_ordered`]); at range, the
    /// times it has backed off since it last decided; 0 as a charge ends.
    #[serde(default)]
    mirrors: u8,
    /// Whether it goes for a door in its way (the AI's state 1 with the door its target,
    /// `0x4D4800`).
    to_door: bool,
    /// Whether its fight decides at its next update (the sub-state 0 of the AI's state 4 or 8),
    /// as each way into its fight leaves it: in melee its next decision takes it out
    /// ([`Self::pursue`]), at range a decision that moves it to its band (the sub-state 1), the
    /// shot's order leaving it idle in the AI's state 0 ([`Self::after_shot`], `0x4DBFC0`).
    deciding: bool,
    shot: bool,
    /// Riding a horse (out of the world with a mount, `+0x14` bit 2 and `+0x1EC`). The
    /// original's horse bends its rider's come-on about the hero within 600 one way or the other
    /// by its id's parity (`0x4F4A85`), a bend that the game's rider, shooting nearer than 800
    /// from its horse's place, never reaches (docs/re/fight.md, "A rider at range", #2288,
    /// #4310). Saved as the older saves hold it ([`saved_rides`]).
    #[serde(with = "saved_rides")]
    pub rides: bool,
    /// Its charge's step, a riding black rider's (#2288) or the hornet hunter's (#2562).
    charge: Charge,
    /// A swooping flyer's step in melee ([`Swoop`], #3589).
    swoop: Swoop,
    /// The type 56's dash at its target, the melee's sub-state 13 (#4133), which a save keeps
    /// not: a load takes its fight up anew.
    #[serde(skip)]
    dashing: bool,
    /// At range: whether it moves at a run (`+0x1F8`), the chain of its shots (`+0x210`), and
    /// whether a call to fight reached it in mid-shot since its last update.
    runs_at_range: bool,
    shots: Chain,
    called: bool,
    /// Whether it went to melee from its bow and takes one again (`+0x2B8` bit `0x10`, which only
    /// the switch to melee sets, `0x4D4D85`, and the bow-taking clears, `0x4D4A80`).
    takes_bow: bool,
    /// Whether its flags are its first update's ([`Self::new`]), which [`Self::first_update`]
    /// decides by its side and its hold.
    first: bool,
    awake: bool,
    clock: f32,
    period: f32,
    /// Held (`+0x200` bit `0x40000`) by a knock-back ([`Self::knocked`]), where it thinks nothing
    /// but the hero's look's idle action until its timer fires with its slide over, or by
    /// [`Self::held_at_least`] or [`Self::let_go`], where a fighter still decides and strikes but
    /// takes no step.
    held: bool,
    /// The ticks it still stands before its fight's decision acts, after it went into its fight
    /// ([`Self::enters`]), after a strike that does not chain ([`Self::ends_strike`]), after
    /// it put its bow away ([`Self::goes_to_melee`]) and after a walk that its melee let run on
    /// ended ([`Self::walk_goes_on`]), which [`Self::takes_up`] counts and a save keeps not.
    #[serde(skip)]
    taking_up: u8,
    /// Whether its melee's last decision let a walk run on, of its sub-state 6 or its flight
    /// ([`Self::pursue`]), or ordered Anducar's guard's run ([`Self::cast`]), whose end its melee
    /// decides after ([`Self::walk_goes_on`]); a save keeps it not.
    #[serde(skip)]
    walks_on: bool,
    /// Whether its walk is its flight ([`Pursues::Flees`]), whose end its melee decides a tick
    /// later than a walk's of its sub-state 6 ([`Self::walk_goes_on`]); a save keeps it not.
    #[serde(skip)]
    in_flight: bool,
    /// Whether its walk went on at its last update ([`Self::begins_update`]); a save keeps it
    /// not.
    #[serde(skip)]
    walked: bool,
    /// Whether its walk ended between its last update and this one, the original's action 2 of
    /// the walk's end until its next update's action switch (`0x4F7142`, `0x4F725D`,
    /// `0x546690`), which [`Self::takes_up`] reads; a save keeps it not.
    #[serde(skip)]
    walk_ended: bool,
    /// Whether it went into its fight ([`Self::enters`]) and its fight's first decision is still
    /// to come, the state 8's in its sub-state 0 at range ([`Self::takes_up`]); a save keeps it
    /// not.
    #[serde(skip)]
    entering: bool,
    /// Its sides turned over, it found none of the hero's hostiles at its last thought, and so
    /// waits for one in the AI's state 2, whose behaviour sends it at one in the tick it finds
    /// it (`0x544303`, `0x4EFE3F`), which a save keeps not.
    #[serde(skip)]
    waits_turned: bool,
    /// Whether its last pursuit decided at range ([`Self::decided_at_range`]), which a save keeps
    /// not.
    #[serde(skip)]
    decided: bool,
    /// Whether its own timer or the hero's look woke it at its last thought as it stood dormant
    /// after its shot ([`Self::after_shot`]), which its fight's update takes
    /// ([`Self::woken_after_shot`]) and a save keeps not.
    #[serde(skip)]
    shot_woken: bool,
    /// Whether a guard's check or a group alarm sent event `0x100` while a melee strike was
    /// playing, putting it into AI state `4.0` in mid-strike (`0x4E0300`, #5909); a save keeps it
    /// not.
    #[serde(skip)]
    mid_strike_4: bool,
}

impl Mind {
    /// Its clock of the real time moved by the whole seconds of `by`, so that a caster's deadline
    /// (`+0x24D`) stays whole ([`casts::deadline_passed`]): kept by a save as the seconds from the
    /// save's time and put on the load's, where the original's load takes it back raw against a
    /// clock of the run (docs/re/saves.md, "What a load gives back of the doings";
    /// docs/decisions/ai.md, "A caster's deadline put on the load's clock").
    pub fn rebase(&mut self, by: f64) {
        self.cast_deadline += by.trunc();
    }

    /// Its size, of which and another's the reach of two creatures is the mean ([`size`]).
    pub fn size(&self) -> u32 {
        size(self.creature, self.armed)
    }

    /// The mind of a creature made at `home` with the flags word `flags`, by an `Enter` function
    /// or not, by `CreateNPC` (`created`) or a fill: `CreateNPC` wakes its creatures of the flags'
    /// bit 0 as it makes them (`sdk_WAKE`, its timer's count at its period) and gives them a timer
    /// of 2.5 s.
    pub fn new(
        home: Spot,
        flags: u32,
        (enter, created): (bool, bool),
        group: Option<u32>,
        [speed, run]: [f32; 2],
        (creature, class): (u32, u8),
    ) -> Self {
        // `CreateNPC` wakes the creatures of its flags' bit 0 and gives them the shorter period
        // (`0x483A03`, `0x48396E`).
        let woken = flags & 0x1 != 0 && created;
        let side = if flags & 0x1 != 0 {
            made_side(class, creature, true)
        } else {
            class
        };
        // A creature of an `Enter` function still without flags takes them at its first update
        // (`0x5375C0`, `0x542B20`), which passes over the horses' class and the boat: the
        // animals of class 6 the loose farm animals', the jugglers theirs, the others the
        // townsfolk's, unless its side or `CreateNPC`'s hold decides otherwise
        // ([`Self::first_update`]). A fill's critter is never without: its constructor's bit.
        let first =
            enter && flags == 0 && class != crate::horses::CLASS && creature != crate::horses::BOAT;
        let flags = if first {
            Self::first_flags(class, creature)
        } else {
            flags
        };
        Self {
            home,
            flags,
            enter,
            group,
            speed,
            run,
            creature,
            class,
            phase: None,
            side,
            dialogue: false,
            kept: false,
            trader: false,
            level: 1,
            active: false,
            ranged: false,
            armed: false,
            big: false,
            flies: false,
            // The hornets fly from their making (`0x52E2DC`, [`crate::ways::constructed`]).
            flying: flags & crate::ways::FLYING != 0,
            fly: 0.0,
            descends: false,
            turned: false,
            confused: false,
            named: false,
            provoked: false,
            foe_of_bearer: false,
            activity: activity::NONE,
            fun: 0,
            woman: false,
            fighting: false,
            deaf: false,
            fled: false,
            dodge_bit: false,
            sixth: false,
            stood: false,
            asked_first: false,
            idle_asked: false,
            split: false,
            cast_deadline: casts::NO_DEADLINE,
            stands: 0,
            banding: false,
            band_waits: 0,
            call: None,
            hero_after_cast: false,
            placing: None,
            stepped: false,
            comes: 0,
            mirrors: 0,
            to_door: false,
            deciding: true,
            shot: false,
            rides: false,
            charge: Charge::None,
            swoop: Swoop::Pass,
            dashing: false,
            runs_at_range: false,
            shots: Chain::default(),
            called: false,
            takes_bow: false,
            first,
            awake: woken,
            // `sdk_WAKE` sets its timer's count to its period (`0x59F5AC`–`0x59F5CF`).
            clock: if woken { PERIOD_HOSTILE } else { 0.0 },
            period: if woken { PERIOD_HOSTILE } else { PERIOD },
            held: false,
            taking_up: 0,
            walks_on: false,
            in_flight: false,
            walked: false,
            walk_ended: false,
            entering: false,
            waits_turned: false,
            decided: false,
            shot_woken: false,
            mid_strike_4: false,
        }
    }

    /// The flags that a creature of an `Enter` function, of the class `class` and the type
    /// `creature`, takes where its word is 0 and it is no foe of the hero's (`0x542B20`,
    /// `0x5445D9`): the loose farm animals' for the class 6, the jugglers' for theirs, the
    /// townsfolk's for the others.
    fn first_flags(class: u8, creature: u32) -> u32 {
        if class == 6 {
            FARM_LOOSE
        } else if JUGGLERS.contains(&creature) {
            JUGGLER
        } else {
            TOWNSFOLK
        }
    }

    /// The rule of the word 0 (`0x5444B5`–`0x5445D9`): a creature that an `Enter` function made,
    /// of no dialogue, trade or hold ([`Self::first_update`]), neither of the horses' class nor
    /// the boat, whose flags word is 0 takes the hostile creatures' bit 0 where the hero lives
    /// and it is hostile to him, else its first flags ([`Self::first_flags`]). A creature turned
    /// or confused holds its effect's bit there, `0x40000` or `0x20000`, and takes nothing.
    fn word_zero(&mut self, hero_down: bool) {
        if self.flags != 0
            || self.turned
            || self.confused
            || !self.enter
            || self.dialogue
            || self.trader
            || self.kept
            || self.class == crate::horses::CLASS
            || self.creature == crate::horses::BOAT
        {
            return;
        }
        self.flags = if !hero_down && self.hostile() {
            crate::ways::HOSTILE
        } else {
            Self::first_flags(self.class, self.creature)
        };
    }

    /// Its first update (`0x542B20`), given its side, its dialogue, whether it is a trader and
    /// whether `CreateNPC`'s tags `0x1A`, `0x70`, `0x71` or `0x72` keep it (`+0x200` bit `0x200`,
    /// `0x482510`): it passes over a creature with a dialogue (`+0x245`) or with any of the
    /// `+0x200` bits `0x40077C0`, the traders' and that bit among them, so that it keeps no flags
    /// and stands (#482), and gives one hostile to the hero by its side ([`hostile_to_heroes`])
    /// the flags' bit 0 alone in place of those of [`Self::new`].
    pub fn first_update(&mut self, side: u8, (dialogue, trader, kept): (bool, bool, bool)) {
        self.side = side;
        self.dialogue = dialogue;
        self.trader = trader;
        self.kept = kept;
        if !self.first {
            return;
        }
        if dialogue || trader || kept {
            self.flags = 0;
            self.first = false;
        } else if hostile_to_heroes(side, self.creature) {
            self.flags = crate::ways::HOSTILE;
        }
    }

    /// Whether it is hostile to the hero, by its side and its type (`0x548F60`,
    /// [`hostile_to_heroes`]) or while its side's friendship is broken ([`Self::provoked`]) or
    /// the hero's items make it a foe ([`Self::foe_of_bearer`]), not
    /// by its flags, the other way about while its sides are turned over ([`Self::turned`]).
    pub fn hostile(&self) -> bool {
        (hostile_to_heroes(self.side, self.creature) || self.provoked || self.foe_of_bearer)
            != self.turned
    }

    /// Makes it the animal of a creature of the side `side` that the Wood Elf's changeling
    /// changed (the effect 20's adder, `0x5848A8`; docs/re/arts.md, "The changed creature"): its
    /// flags word the loose farm animals' [`FARM_LOOSE`], whatever it held, and its side the
    /// creature's, all else kept. So it stays hostile by its side, and the hero's look and its
    /// timer wake it to no fight without the flags' bit 0: an idle one stands or strolls.
    pub fn changed(&mut self, side: u8) {
        self.flags = FARM_LOOSE;
        self.side = side;
    }

    /// Whether it is awake (`sdk_WAKE`): a dormant creature does not look for the hero.
    pub fn awake(&self) -> bool {
        self.awake
    }

    /// Whether it fights (the AI's state 4 or 8), the hero or a creature.
    pub fn fighting(&self) -> bool {
        self.fighting
    }

    /// Whether it is in melee sub-state 2 (stepped back) or 3 (fleeing) (`+0xFE`,
    /// `0x4F5CFF`–`0x4F5E62`; docs/re/movement.md, "Searching again (`0x4F4770`)").
    pub fn melee_substate_2_or_3(&self) -> bool {
        self.fighting && (self.stepped || self.in_flight)
    }

    /// Whether it is hostile to `other` by their sides and types (`0x549000`, [`hostile`]).
    pub fn hostile_to(&self, other: &Self) -> bool {
        hostile(self.side, self.creature, other.side, other.creature)
    }

    /// Whether it is hostile to `other`, [`Self::hostile_to`]'s answer turned over where either's
    /// sides are ([`Self::turned`], `0x423580` at `0x4238C6`).
    pub fn hates(&self, other: &Self) -> bool {
        self.hostile_to(other) != (self.turned || other.turned)
    }

    /// It waits in its queue on a `Wait` of the conditions `0x58` to `0x5C`, `deaf`, or no more
    /// (`0x59CAA5`, docs/re/netscript.md, "`Wait`"): under `+0x200` bit `0x10` a creature takes no
    /// event `0x100` (`0x52FA63`), the guards' and the alarms' call to fight, and does not part;
    /// the wait's tick sets the bit and stops one whose AI state is not 0 or that `walks`
    /// (`0x59CCB8`, `0x54E6D0`), clearing states 1, 2, 4 and 8, the stop clearing the bit again
    /// (`0x54E788`), so that it holds the bit only from a tick that found it idle (#3253;
    /// docs/re/ai.md, "The bit `0x10` of `+0x200`").
    pub fn waits(&mut self, deaf: bool, walks: bool) {
        let busy = !self.idle();
        let stopped = deaf && (busy || walks);
        if deaf && busy {
            self.queue_goes_on();
        }
        self.deaf = deaf && !stopped;
    }

    /// Whether it holds `+0x200` bit `0x10`, deaf to its foes ([`Self::waits`],
    /// [`Self::emerges`], [`Self::talks`]).
    pub fn deaf(&self) -> bool {
        self.deaf
    }

    /// It emerges by `CreateNPC`'s tag `0x8D` (`0x4833B1`; docs/re/fight.md, "Sides"): it takes
    /// `+0x200` bit `0x10` without a wait's stop, and keeps it through its clip and its fight until
    /// its cast acts ([`Self::cast_acts`]) or a knock-back or a stun stops it in its fight
    /// ([`Self::knocked`], [`Self::knocked_unheld`], [`Self::stunned`]), the bit's other clears
    /// never meeting it (docs/re/fight.md, "Sides").
    pub fn emerges(&mut self) {
        self.deaf = true;
    }

    /// It talks with a hero, `on`, or its talk ends: the one talked to holds `+0x200` bit `0x10`
    /// while the dialogue's window stands, from the talk's handler (`0x52AB70`; docs/re/netscript.md,
    /// "The talk's start").
    pub fn talks(&mut self, on: bool) {
        self.deaf = on;
    }

    /// Its cast acts: the spells' executor clears `+0x200` bit `0x10` (`0x5293E4` calling
    /// `0x4FC8E0`), which one that emerged held ([`Self::emerges`]).
    pub fn cast_acts(&mut self) {
        self.deaf = false;
    }

    /// Whether a guard awake attacks the nearest creature hostile to it, standing at `foe`
    /// (`0x4EF150`, `0x4EEE40`): within 500 of it, it sends itself the event `0x100` with the
    /// creature, which takes the AI's state 4 with it for its target (`0x52FA63`), including when
    /// woken in mid-strike (docs/re/ai.md, "The guards' mode on a hostile creature", #5909); the
    /// state 8 with a ranged weapon, in which it fights at range ([`Self::at_range`], #670).
    pub fn guards(&mut self, here: Spot, foe: Spot) -> bool {
        if !self.active || !self.is_guard() || self.deaf || (foe - here).length() >= GUARD_ATTACKS {
            return false;
        }
        if self.fighting {
            self.mid_strike_4 = true;
        }
        self.fighting = true;
        self.deciding = true;
        self.active = false;
        true
    }

    /// Whether, struck, it runs off from its target ([`runs_off`]) rather than turning on its
    /// attacker (the event 5's tail, `0x535A72`–`0x535AAD` and `0x535DDA`–`0x535DE8`): neither
    /// hostile to the local hero nor her follower (`follows_hero`), with no horse of its own
    /// (`owns_horse` or [`Self::rides`], the link `+0x570`), at every blow, a hit or a miss,
    /// whatever it does; and fighting a living target (`fights_living`), for the melee state stops
    /// at once, before it takes a step, a horse (`horse`), a creature of the animals' side
    /// ([`ANIMALS`], `0x4E043D`) and one with no living target (`0x4E0300` at `0x4E4C6D`), so that
    /// those stand (docs/re/ai.md, "Foes among the creatures", "What the order comes to", #3591).
    pub fn runs_off_struck(
        &self,
        follows_hero: bool,
        (horse, owns_horse): (bool, bool),
        fights_living: bool,
    ) -> bool {
        !self.hostile()
            && !follows_hero
            && !self.rides
            && !owns_horse
            && !horse
            && self.side != ANIMALS
            && self.fighting
            && fights_living
    }

    /// Ordered off from its target, struck ([`Self::runs_off_struck`]): its fight's flight, the
    /// AI's state 4 in its sub-state 3, its target kept and its place about it and its step back
    /// forgotten, so that its run goes on until it ends and its fight then takes it back to its
    /// target ([`Self::pursue`]). So is one pushed by a creature of the heroes' class (#4156),
    /// whose order to walk (the AI's state 2) its idle state follows by taking its target again.
    pub fn ordered_off(&mut self) {
        self.placing = None;
        self.stepped = false;
    }

    /// Struck, a creature hostile to the local hero or that hero's follower takes the flags' bit 0
    /// ([`crate::ways::HOSTILE`]), hostile to its attacker or not (the event 5's handler's tail,
    /// `0x535A72`–`0x535C45`; docs/re/ai.md, "Foes among the creatures"); one hostile to its
    /// attacker turns on it too ([`Self::turns_on`]).
    pub fn struck(&mut self) {
        self.flags |= crate::ways::HOSTILE;
    }

    /// Struck by an attacker it is hostile to, a creature hostile to the local hero or that hero's
    /// follower turns on it (the event 5's handler's tail, `0x535A72`–`0x535C45`; docs/re/ai.md,
    /// "Foes among the creatures", #3470): it takes the flags' bit 0 ([`Self::struck`]), and,
    /// neither held (`0x535B5C`) nor in a throw's flight (`flying`, `+0x14` bit `0x100000`,
    /// `0x535B4F`; docs/re/ai.md, "A held creature", #3622), neither `busy` (a script's order
    /// queued, its weapon arts' action, a door's way) nor playing its own strike or shot
    /// (`striking`, which only an attacker of a mark of the bit `0x80` breaks), it takes the AI's
    /// state 4, or 8 with a ranged weapon, deciding, its attacker its target; one in that state
    /// already takes its attacker for its target alone, its decision's sub-state and its counts as
    /// they were (`0x535C89`–`0x535CD7`). One standing after its shot ([`Self::after_shot`]), in
    /// the AI's state 0, takes the state afresh, deciding with no test of the take-up that follows
    /// a shot. The hit leaves its hold as it is. Whether it takes its attacker.
    pub fn turns_on(&mut self, busy: bool, striking: bool, flying: bool) -> bool {
        self.struck();
        if self.held || flying || busy || striking {
            return false;
        }
        if !self.fighting || self.after_shot() {
            self.fighting = true;
            self.deciding = true;
            self.shot = false;
        }
        self.active = false;
        true
    }

    /// A creature sent at a foe by the event `0x100` (`0x52FA63`–`0x52FB2B`; docs/re/ai.md,
    /// "Foes among the creatures"): unless it is deaf (`+0x200` bit `0x10`) or its fight decides
    /// already (the AI's state 4 or 8 in its sub-state 0, `deciding`), it takes the AI's state 4,
    /// or 8 with a ranged weapon, deciding, with no take-up's test after a shot, the foe its
    /// target: a walking or striking fighter, and one in or after its shot, among them; whether
    /// it does.
    pub fn sent_at(&mut self) -> bool {
        if self.deaf || (self.fighting && self.deciding && !self.shot) {
            return false;
        }
        self.fighting = true;
        self.deciding = true;
        self.shot = false;
        self.active = false;
        true
    }

    /// Whether it follows a master ([`FOLLOWS`]).
    pub fn follows(&self) -> bool {
        self.flags & FOLLOWS != 0
    }

    /// The foe a follower standing at its master's side takes while the master at `master` fights
    /// `target` (`0x4F4044` to `0x4F4248`): the second nearest of the hero's hostiles, `second`,
    /// where it stands within 350 of the master, else the master's target; none while the master
    /// fights none, nor for a follower of the heroes' class 1 (`0x426650`).
    pub fn helps<T: Copy>(
        &self,
        master: Spot,
        target: Option<T>,
        second: Option<(T, Spot)>,
    ) -> Option<T> {
        if self.class == HEROES {
            return None;
        }
        target?;
        match second {
            Some((foe, at)) if (at - master).length().round() < HELPS_WITHIN => Some(foe),
            _ => target,
        }
    }

    /// Its foe, a creature, is dead or gone: it leaves the fight, and decides again once its timer
    /// or the hero's look wakes it (**hypothesis**: as it gives up, the AI's state 0).
    pub fn loses_foe(&mut self) {
        self.leaves_fight();
    }

    /// The foe an idle hostile creature at `here` takes instead of the hero at `hero`
    /// (`0x543278`–`0x54361A`; docs/re/ai.md, "Foes among the creatures"): it looks in one tick
    /// of three, by a roll drawn only while the hero's list of followers holds none that stops the
    /// looks (`followed`, [`stops_looks`]), and at every tick, followed or not, where it
    /// [`Self::looks_always`]. It looks among the living creatures of its sector hostile to it
    /// (`foes`, which the caller finds), and admits each nearer than 800, the distances rounded:
    /// one of the bits [`TAGGED`] or turned ([`Foe::marked`]); one of another side that fights,
    /// no farther than the hero; and any other its own case admits ([`Self::admits_in_look`]).
    /// It takes each admitted in two cases of three, the last it takes counting; the hero is
    /// weighed in her place in `foes` (`Foe::hero`), where taking her makes her the target again
    /// (`None`) in the place of any creature taken before her (`0x5433F2`–`0x54361A`). One with a
    /// ranged weapon too, which fights it at range (#670). Its index in `foes`, or `None` for the
    /// hero.
    fn picks_foe(
        &self,
        (here, hero): (Spot, Spot),
        foes: &[Foe],
        followed: bool,
        rng: &mut impl Dice,
    ) -> Option<usize> {
        let rolled = !followed && rng.below(LOOKS_FOR_FOES) == 2;
        if !rolled && !self.looks_always() {
            return None;
        }
        let to_hero = (hero - here).length().round();
        let mut picked = None;
        for (index, foe) in foes.iter().enumerate() {
            let d = (foe.at - here).length().round();
            let admitted = foe.marked
                || (foe.side != self.side && foe.fights && d <= to_hero)
                || self.admits_in_look(foe);
            if d < ATTACKS_WITHIN && admitted && rng.below(TAKES_FOE) != 0 {
                picked = (!foe.hero).then_some(index);
            }
        }
        picked
    }

    /// Whether it looks at every idle take-up, whatever the roll and the hero's followers: of
    /// the side [`LOOKS_ALWAYS`], turned over ([`Self::turned`]) or of the type [`AGAINST_ALL`]
    /// (`0x5433BD`–`0x5433D6`).
    fn looks_always(&self) -> bool {
        self.side == LOOKS_ALWAYS || self.turned || self.creature == AGAINST_ALL
    }

    /// Whether its own case admits `foe` to its look, one of its own side or one that does not
    /// fight or stands farther than the hero among them (`0x543585`–`0x5435CA`): the side
    /// [`LOOKS_ALWAYS`] one not of the sides [`SPARED_BY_SIDE_5`], one turned over any, and the
    /// type [`AGAINST_ALL`] one not of the types [`SPARED_BY_AGAINST_ALL`].
    fn admits_in_look(&self, foe: &Foe) -> bool {
        (self.side == LOOKS_ALWAYS && !SPARED_BY_SIDE_5.contains(&foe.side))
            || self.turned
            || (self.creature == AGAINST_ALL && !SPARED_BY_AGAINST_ALL.contains(&foe.creature))
    }

    /// As its strike in melee ends, whether the next one chains (`0x4E4CF0`, the attack action's
    /// sub-state 2, #466): one of class 1 never chains (`0x426650`), nor does one whose straight
    /// way to the target or the target's group (`0x4DB8A0`, `straight_way`) fails; otherwise one
    /// whose mark (`+0x25F`, [`Self::mark`]) is set chains in one case of four (`rand() % 4 == 0`),
    /// and an unmarked NPC (`+0x25F == 0`, including one whose raising cleared its mark,
    /// [`Self::raised`]) chains in four cases of five (`rand() % 5 != 0`, `0x4E7494`–`0x4E775A`,
    /// #5910). Every non-chaining exit unconditionally overwrites `+0xFC`/`+0xFE`, clearing any
    /// mid-strike state 2.0 (`self.active`, #5909); when fighting, a marked NPC (or class 1) with
    /// `straight_way` takes sub-state 6 (`0x4E81EB`–`0x4E81FA`), while an unmarked NPC or any NPC
    /// whose `straight_way` fails takes sub-state 0 (`0x4E7B36`–`0x4E7B9F`, `0x4E8505`–`0x4E8513`,
    /// #5910), standing through [`Self::takes_up`] for the two ticks (`0x4E09D7`; docs/re/fight.md,
    /// "The decision's tick", #4308). A chaining exit leaves `self.active` and `self.deciding`
    /// untouched across chained strikes. Whether it chains.
    pub fn ends_strike(&mut self, straight_way: bool, rng: &mut impl Dice) -> bool {
        self.shots.reset();
        let unmarked_npc = self.class != HEROES && self.mark() == 0;
        let chains = if !straight_way || self.class == HEROES {
            false
        } else if unmarked_npc {
            rng.below(5) != 0
        } else {
            rng.below(4) == 0
        };
        if !chains {
            self.active = false;
            self.mid_strike_4 = false;
            if self.fighting {
                self.taking_up = DECIDES_IN;
                self.sixth = straight_way && !unmarked_npc;
                self.deciding = !straight_way || unmarked_npc;
            }
        }
        chains
    }

    /// Whether its decisions of the sub-state 6 flip its dodge's bit: its mark of the bit
    /// [`DODGES_MARK`], or the type [`DODGES_BY_COIN`] (`0x4E0C93`–`0x4E0CB0`).
    fn flips_dodge(&self) -> bool {
        self.mark() & DODGES_MARK != 0 || self.creature == DODGES_BY_COIN
    }

    /// Its special's order took its melee's decision in place of [`Self::pursue`]
    /// ([`Self::cast`]): a decision of the sub-state 6 that [`Self::decides_first`] left is spent,
    /// its dodge's bit flipped as the decision flips it before it asks the specials (`0x4E0CB0`,
    /// `0x4E1393`). A decision of its stand under the special mode flips nothing and spends no
    /// decision of the sub-state 6, which the decision after the stand takes (`0x4E4C72`;
    /// docs/re/fight.md, "Melee: the AI's state 4", the guard's stand).
    pub fn decides_special(&mut self) {
        if self.stood {
            return;
        }
        if std::mem::take(&mut self.sixth) && self.flips_dodge() {
            self.dodge_bit = !self.dodge_bit;
        }
    }

    /// Its melee's decision asked before its specials, as the original's decision dodges and
    /// flees before it calls them (`0x4E0C93`–`0x4E126E`, `0x4E1393`, `0x4E13BB`): a dodger's
    /// decision of the sub-state 6 flips its dodge's bit and dodges where [`dodges`] lets it,
    /// then a wounded one flees ([`Self::flight`]). Neither [`Self::decides_special`] nor
    /// [`Self::pursue`] makes those tests again in that decision. `None`, the rest of the
    /// decision left to them, where no test answered, where it is no decision of its melee, or
    /// where an answer that comes before the dodge may take it, which leaves the tests to
    /// [`Self::pursue`]: the stand under the special mode, and [`Self::pursue`]'s stand-off from a
    /// held target, give-up, dash, swoop, bow taken again, charge or step's counters.
    pub fn decides_first(&mut self, sight: &Pursuit, rng: &mut impl Dice) -> Option<Pursues> {
        self.asked_first = false;
        if !self.fighting || self.ranged {
            return None;
        }
        let d = (sight.hero - sight.here).length();
        if sight.striking {
            // In mid-strike, only AI state 4.0 (`self.mid_strike_4`, reached from a guard's or
            // group alarm's event `0x100`) runs its checks (`0x4E0300`, #5909): clearing step
            // counters and shot chain (`0x4E070F`–`0x4E072A`, `0x4E14EF`) and testing wounded
            // flight (`0x4E0EF9`–`0x4E1180`), skipping dodge, band and specials.
            if !self.mid_strike_4 {
                return None;
            }
            self.comes = 0;
            self.mirrors = 0;
            self.shots.reset();
            self.asked_first = true;
            return self.flight(sight, d, rng);
        }
        let reach = reach_f32(self.size(), sight.hero_size);
        let earlier = self.stands > 0
            || sight.held.is_some()
            || d > GIVES_UP
            || self.dashing
            || self.creature == DASHER
            || self.swoops()
            || self.swoops_by_roll()
            || (self.takes_bow && d > reach + TAKES_BOW_BEYOND)
            || (self.rides && self.creature == BLACK_RIDER)
            || self.creature == casts::HUNTER
            || self.stepped
            || self.placing.is_some()
            || sight.walk.is_some_and(|walk| walk.comes_on);
        if earlier {
            return None;
        }
        self.asked_first = true;
        if self.sixth && self.flips_dodge() {
            self.sixth = false;
            self.dodge_bit = !self.dodge_bit;
            if dodges(self, (d, sight.target_level, sight.target_makes), rng) {
                self.decides_in_melee(sight);
                return Some(self.dodging((sight.here, sight.hero), sight.takes_wing(), rng));
            }
        }
        self.flight(sight, d, rng)
    }

    /// Its flight from its target `d` from it at its melee's decision, by a roll of
    /// [`FLEES_ONE_IN`] drawn at each decision that comes so far, where [`flees`] lets it: the
    /// hero of set 58 strikes it down instead, and it has not fled (`0x4E1052`); else it runs off
    /// along the line from its target, or about itself on its target's place ([`runs_off`],
    /// `0x4E115F`–`0x4E126E`), a non-ghost creature with slot 179 on the ground outside a dungeon
    /// taking wing (`0x4E1336`).
    fn flight(&mut self, sight: &Pursuit, d: f32, rng: &mut impl Dice) -> Option<Pursues> {
        let roll = rng.below(FLEES_ONE_IN);
        let health = sight.health?;
        if (sight.striking && !self.mid_strike_4)
            || !flees(health, d, self, (sight.target_makes, sight.boss), roll)
        {
            return None;
        }
        self.decides_in_melee(sight);
        if sight.strikes_down {
            return Some(Pursues::StruckDown);
        }
        self.fled = true;
        // On the ground outside a dungeon, a non-ghost whose model has slot 179 takes wing
        // (`0x4E1336`).
        if sight.takes_wing() {
            self.flying = true;
        }
        self.in_flight = true;
        Some(Pursues::Flees(runs_off(sight.here, sight.hero, rng)))
    }

    /// What every decision of its melee does first (`0x4E05DE`–`0x4E062F`, `0x4E0E45`,
    /// `0x4E1443`): its shots' chain set back, and a flyer no flyer but in its flight from the
    /// fight (its sub-state 3: a fled one walking) and its swoop (the sub-states 7 and 8), the
    /// hornets taking it again at once (#2577), coming down from where it is. The decision takes
    /// it out of its sub-state 0 ([`Self::sent_at`]), to a walk, a strike or a flight.
    fn decides_in_melee(&mut self, sight: &Pursuit) {
        self.deciding = false;
        self.mid_strike_4 = false;
        self.shots.reset();
        self.walks_on = false;
        if self.flying
            && !casts::HORNETS.contains(&self.creature)
            && !(self.fled && sight.walk.is_some())
            && !self.swoops()
        {
            self.flying = false;
            self.descends = true;
        }
    }

    /// Its dodge from its target at `hero`, standing at `here` (`0x4E0DC2`–`0x4E0E58`): off along
    /// its line from the target by 1 to [`DODGES_FOR`] times its distance along each axis, at a
    /// run but for the class 5; a non-ghost creature with slot 179 on the ground outside a dungeon
    /// takes wing as it dodges (`0x4E0E83`).
    fn dodging(
        &mut self,
        (here, hero): (Spot, Spot),
        takes_wing: bool,
        rng: &mut impl Dice,
    ) -> Pursues {
        self.in_flight = true;
        if takes_wing {
            self.flying = true;
        }
        // Its factor along x, then along y.
        let mut k = || f32::from(u8::try_from(rng.below(DODGES_FOR) + 1).unwrap_or(u8::MAX));
        let (kx, ky) = (k(), k());
        let away = here - hero;
        Pursues::Dodges {
            to: here + Spot::new(away.x * kx, away.y * ky),
            runs: self.class != 5,
        }
    }

    /// Its word `+0x25D` written with the count `count` of a shot's arrows, an art's or a spell's
    /// objects (docs/re/fight.md, "Melee: the AI's state 4", the dodge's word): its dodge's bit
    /// is the count's low bit, so that an even count lets it dodge at its next decision of the
    /// sub-state 6 and an odd one at the second.
    pub fn counts(&mut self, count: u32) {
        self.dodge_bit = count & 1 == 1;
    }

    /// Its order of the spell or art `id` written into its dodge's word ([`Self::counts`]) by
    /// [`crate::spells::objects`]: a spell of 1 to 72 as its cast starts, refused there or not
    /// (`0x51D1B4`–`0x51D1F3`); an art of 1000 or more as its order first runs, where its launch
    /// test passed (`launched`, `0x4FE0EC`–`0x4FE118`); nothing for an id between, an object that
    /// its melee makes itself (a spit, a shot as it comes on).
    pub fn orders(&mut self, id: u16, launched: bool) {
        if matches!(id, 1..=72) || (id >= 1000 && launched) {
            self.counts(crate::spells::objects(id));
        }
    }

    /// At its update, its walk going on where `walking`: it hears a call to fight again
    /// ([`Self::called_mid_shot`]), and keeps whether its walk ended since its last update for
    /// [`Self::takes_up`].
    pub fn begins_update(&mut self, walking: bool) {
        self.called = false;
        self.walk_ended = std::mem::replace(&mut self.walked, walking) && !walking;
    }

    /// A call to fight of its group `group` that carries a foe (the event `0x100` of its group's
    /// alarm, `0x46AE70`, `0x52FA63`) reaching it while its shot plays, which sends it to the AI's
    /// state 8's decision (`0x4DC503`–`0x4DC577`; docs/re/fight.md, "The shots' chain"): its
    /// shots' chain 0.1 faster while below 1.7, at most once until its next update; whether it
    /// took the call, whose foe its playing shot then aims at.
    pub fn called_mid_shot(&mut self, group: u32) -> bool {
        self.group == Some(group) && self.struck_mid_shot()
    }

    /// Struck while its shot plays by an attacker whose mark has the bit `0x80`, which sends it to
    /// the AI's state 8 (`0x535AC6`–`0x535B36`): its decision raises its shots' chain as a call
    /// does ([`Self::called_mid_shot`]), at most once until its next update (`0x4DC51A`;
    /// docs/re/fight.md, "The shots' chain"); whether it rose.
    pub fn struck_mid_shot(&mut self) -> bool {
        if self.called {
            return false;
        }
        self.called = true;
        self.shots.raise();
        true
    }

    /// Its shot starts with its target `d` from it, which sends one not of the heroes' class with
    /// a target farther than [`FAR_SHOT`] back to the AI's state 8, whose next decision finds the
    /// shot playing (`0x4DCDE7`–`0x4DCE51`; docs/re/fight.md, "The shots' chain"): its shots'
    /// chain rises as a call's raises it ([`Self::struck_mid_shot`]), the dryads' far arts'
    /// alone in play; whether it rose.
    pub fn starts_shot(&mut self, d: f32) -> bool {
        self.class != HEROES_CLASS && d > FAR_SHOT && self.struck_mid_shot()
    }

    /// Its shots' chain (`+0x210`).
    pub fn chain(&self) -> f32 {
        self.shots.factor
    }

    /// Whether it is a guard by its behaviour (`0x4000`).
    pub fn is_guard(&self) -> bool {
        self.flags & GUARD != 0
    }

    /// Whether it is a wild animal by its behaviour (`0x40`, `0x80`).
    pub fn is_wild_animal(&self) -> bool {
        self.flags & WILDS != 0
    }

    /// Whether it is a farm or a wild animal by its behaviour.
    pub fn is_animal(&self) -> bool {
        self.flags & (WILD | WILD_TOO | FARM | FARM_LOOSE) != 0
    }

    /// Whether it is a townsperson by its behaviour.
    pub fn is_townsperson(&self) -> bool {
        self.flags & TOWNSFOLKS != 0
    }

    /// Whether it is a child, by its type.
    pub fn is_child(&self) -> bool {
        CHILDREN.contains(&self.creature)
    }

    /// Whether, a child of the townsfolk's flag 8, it forgets its partner where the hero stands off
    /// a settlement's ground (`0x4EF191`–`0x4EF29D`, the flag's test at `0x4EF1A6`, which takes
    /// no [`TOWNSFOLK_TOO`] for 8; docs/re/ai.md, "Partners").
    pub fn keeps_to_settlements(&self) -> bool {
        self.is_child() && self.flags & TOWNSFOLK != 0
    }

    /// Whether its type may take a torch by night (`0x4EFA50`, `0x4F0FA8`): none of the type 71,
    /// of the types 512 to 600 or of the class 6 (`0x426A30`), nor of the category `0x20`, the
    /// waters' crab and fish 163 to 166 (`0x434070`, which spares the weapons' types too).
    fn takes_torches(&self) -> bool {
        self.creature != 71
            && !(512..=600).contains(&self.creature)
            && !(163..=166).contains(&self.creature)
            && self.class != ANIMAL_CLASS
    }

    /// What a guard does with its left hand at a tick of its behaviour, awake within 1,500 of the
    /// hero (`0x4EF150` at `0x4EFA50`), `odd` whether its id is odd, by `night` or not (22:20 to
    /// 03:20, `0x41BAB0`), its left hand holding the type `left` (slot 12): one of an even id
    /// never; by night one whose left hand is empty takes a torch ([`TORCH`]), and otherwise,
    /// the dusk and the dawn among it, one that holds a torch there puts it away.
    pub fn guard_torch(&self, odd: bool, night: bool, left: Option<u32>) -> Option<Torch> {
        match left {
            _ if !odd => None,
            None if night && self.takes_torches() => Some(Torch::Takes),
            Some(TORCH) if !night => Some(Torch::PutsAway),
            _ => None,
        }
    }

    /// What a townsperson does with its left hand as it decides, `outdoors` or not, by `night`
    /// or not, its left hand holding the type `left`: on the evening's way outdoors
    /// (`evening_outdoors`) by night it takes a torch into its empty left hand ([`TORCH`],
    /// `0x4F0FA8`); on the evening's way indoors and on the day's way it puts away whatever its
    /// left hand holds, unless it stands outdoors by night (`0x4F1898`, `0x4F1ACF`).
    pub fn townsperson_torch(
        &self,
        evening_outdoors: bool,
        (outdoors, night): (bool, bool),
        left: Option<u32>,
    ) -> Option<Torch> {
        match left {
            None if evening_outdoors && night && self.takes_torches() => Some(Torch::Takes),
            Some(_) if !evening_outdoors && !(outdoors && night) => Some(Torch::PutsAway),
            _ => None,
        }
    }

    /// Sets the creature dormant from its behaviour with its timer's count set back by the whole
    /// parts of `per_second` in `distance` plus [`FAR_ROLL_SHARE`] of a roll from 1 to 10
    /// (docs/re/ai.md, "A behaviour's far dormancy").
    fn set_far_dormant(&mut self, distance: f32, per_second: f32, rng: &mut impl Dice) {
        self.active = false;
        let roll = f32::from(u16::try_from(rng.below(10)).unwrap_or(0)) + 1.0;
        self.clock = self.period - (distance / per_second).floor() + roll * FAR_ROLL_SHARE;
    }

    /// Whether a guard awake by its behaviour, walking or standing, the hero `distance` off, goes
    /// dormant there: farther than [`BEHAVES_WITHIN`], the distance rounded, it leaves its
    /// behaviour, a walk of its going on to its point, and its timer's count is set by
    /// [`FAR_PER_SECOND`] (`0x4EF97D`–`0x4EFA26`; docs/re/ai.md, "A behaviour's far dormancy").
    pub fn guards_far(&mut self, distance: f32, rng: &mut impl Dice) -> bool {
        let distance = distance.round();
        if !(self.active && self.is_guard() && distance > BEHAVES_WITHIN) {
            return false;
        }
        self.set_far_dormant(distance, FAR_PER_SECOND, rng);
        true
    }

    /// Whether a follower of the flag 4 (a partner or a child escort), the hero `distance` off,
    /// goes dormant there: farther than [`BEHAVES_WITHIN`], the distance rounded, it leaves its
    /// behaviour and its timer's count is set by [`FAR_PER_SECOND`] (`0x4EF2B2`,
    /// `0x4EF3BC`–`0x4EF448`; docs/re/ai.md, "A behaviour's far dormancy").
    pub fn partner_far(&mut self, distance: f32, rng: &mut impl Dice) -> bool {
        let distance = distance.round();
        if distance <= BEHAVES_WITHIN {
            return false;
        }
        self.set_far_dormant(distance, FAR_PER_SECOND, rng);
        true
    }

    /// Whether an awake non-guard creature of a behaviour, the hero `distance` off, stands beyond
    /// its far-dormancy range (`0x4EFFCE`, `0x4F0645`, `0x4F0A87`; docs/re/ai.md, "A behaviour's
    /// far dormancy"): `distance` rounded above [`Self::range`], a townsperson with a dialogue
    /// spared.
    pub fn is_far(&self, distance: f32, zoom: f32) -> bool {
        self.active
            && !self.is_guard()
            && !(self.is_townsperson() && self.dialogue)
            && distance.round() > self.range(zoom)
    }

    /// Leaves a non-guard creature of a behaviour dormant from `distance` to the hero (for a
    /// townsperson put into a house, measured again from there, `0x4F0BA0`), setting its timer's
    /// count by [`FAR_WILD_PER_SECOND`] for wild animals (`0x4EFFE3`–`0x4F0079`) and
    /// [`FAR_PER_SECOND`] for farm animals and townsfolk (`0x4F065A`–`0x4F06F0`,
    /// `0x4F0B49`–`0x4F0BCF`; docs/re/ai.md, "A behaviour's far dormancy").
    pub fn dormant_far(&mut self, distance: f32, rng: &mut impl Dice) {
        let per_second = if self.is_wild_animal() {
            FAR_WILD_PER_SECOND
        } else {
            FAR_PER_SECOND
        };
        self.set_far_dormant(distance.round(), per_second, rng);
    }

    /// How far from the hero it goes dormant again while it stands awake by its behaviour: a
    /// townsperson farther than 600 times the camera's `zoom`, any other farther than 1,500.
    pub fn range(&self, zoom: f32) -> f32 {
        if self.is_townsperson() {
            TOWNSFOLK_RANGE * zoom
        } else {
            BEHAVES_WITHIN
        }
    }

    /// Runs its timer `dt` seconds on (the creatures' update, `0x53947B`–`0x53954A`): every
    /// creature counts it, and its firing that finds one of the timed flags ([`TIMED`]) dormant
    /// ([`Self::dormant`]) wakes it, the jitter taken off what the timer kept (`0x5375C0`, #617);
    /// one that finds it awake, or of other flags, wakes nothing and keeps no jitter, its next
    /// firing a period later (#4560). Its firing lets a held creature go where it slides no more,
    /// whatever its flags.
    /// Before it counts, a count set back below [`COUNT_LEAST`] is put to 0 and a period above
    /// [`PERIOD_MOST`] to [`PERIOD`], so that no hold lasts longer than [`PERIOD_MOST`] and a
    /// period; and it counts no time while the creature is in a throw's `flight`, though it tests
    /// its firing (`0x537F3D`–`0x537F8E`, #4115). The update runs it whatever its AI does:
    /// [`Self::think`] runs it first, and a creature that thinks not, a script's clip or queue
    /// running, still runs it (#3628).
    pub fn run_timer(&mut self, dt: f32, (sliding, flight): (bool, bool), rng: &mut impl Dice) {
        self.run_timer_with(dt, (sliding, flight), false, rng);
    }

    /// Runs its timer `dt` seconds on (`0x53947B`–`0x53954A`), waking a timed dormant creature
    /// including a melee fighter in mid-strike (`striking`, `docs/re/ai.md`, "Dormant and awake",
    /// #5909).
    fn run_timer_with(
        &mut self,
        dt: f32,
        (sliding, flight): (bool, bool),
        striking: bool,
        rng: &mut impl Dice,
    ) {
        if !flight {
            if self.clock < COUNT_LEAST {
                self.clock = 0.0;
            }
            if self.period > PERIOD_MOST {
                self.period = PERIOD;
            }
            self.clock += dt;
        }
        if fires(&mut self.clock, self.period) {
            if self.flags & TIMED != 0 && self.dormant(striking) {
                let jitter = f32::from(u16::try_from(rng.below(31)).unwrap_or(15)) * 0.1;
                self.clock -= jitter - JITTER;
                self.awake = true;
            }
            if !sliding {
                self.held = false;
            }
        }
    }

    /// Whether it is dormant, the AI's state 0 in its sub-state 0, which its timer and
    /// `sdk_WAKE` wake (`0x53949A`, `0x59F580`): idle ([`Self::idle`]), standing after its shot
    /// ([`Self::after_shot`]), or playing a melee strike before taking state 2 or 4
    /// (`striking && !self.ranged && !self.mid_strike_4`, #5909), with no wake pending.
    fn dormant(&self, striking: bool) -> bool {
        !self.awake
            && !self.to_door
            && !self.active
            && (self.idle()
                || self.after_shot()
                || (striking && !self.ranged && !self.mid_strike_4))
    }

    /// Woken by `sdk_WAKE` as a foe strikes its master, a follower of the flag 4
    /// ([`escort_woken`]): as [`Self::called`].
    pub fn wake(&mut self) {
        self.called(false);
    }

    /// Woken by `sdk_WAKE` (`0x59F580`) where it is dormant ([`Self::dormant`]), its timer's
    /// count set to its period (`0x59F5AC`–`0x59F5CF`), so that its timer's next firing wakes
    /// nothing and starts its period again (#4561).
    fn called(&mut self, striking: bool) {
        if self.dormant(striking) {
            self.awake = true;
            self.clock = self.period;
        }
    }

    /// Woken by its standing action where it stands crowded and does not part, one of the
    /// behaviours' bits ([`BEHAVIOURS_BITS`]) idle in the AI's state 0 (`0x54646C`–`0x5464BF`):
    /// it takes its behaviour at its next tick as at any wake, its timer's count kept, which
    /// `sdk_WAKE` sets ([`Self::called`]).
    pub fn wakes_crowded(&mut self) {
        if self.flags & BEHAVIOURS_BITS != 0 && self.idle() {
            self.awake = true;
        }
    }

    /// Its own timer, the hero's look and its thought this tick, by what it `senses`
    /// (`0x5375C0`, `0x542B20`): the hero's look first wakes a dormant creature not hostile within
    /// its [`RANGE`] while the hero's AI's state is 0 (`Senses::hero_idle`), and a hostile one of
    /// bit 0 through its gate ([`passes_gate`]), neither held, and gives the idle action to the
    /// other hostile ones in range, held or not; then the timer of a hostile creature or a
    /// townsperson fires every 5 s (2.5 s for one that `CreateNPC` woke) and wakes it where it is
    /// dormant, jittered by ±1.5 s ([`Self::run_timer`]).
    /// Awake, it goes dormant again farther than 1,500 or 1,000 from the hero along the grid's
    /// axes; one standing dormant after its shot ([`Self::after_shot`]) takes its target up in
    /// its fight ([`Self::woken_after_shot`]); a hostile creature of bit 0 not fighting, it and the hero in
    /// a settlement that its home is not ([`in_settlement`], `Senses::settled`), in one case of six
    /// walks home from farther than 200 or stops within it, else takes for its target the hero or
    /// a creature of its
    /// sector that its look takes ([`Self::picks_foe`], `Senses::foes`, [`Thought::foe`]), and
    /// comes at it from
    /// within 800 when it takes it on, has it within its reach, is a boss or a champion of no
    /// group (`Senses::ranked`) or has a sight pending ([`SIGHT`]), and it has a line of sight to
    /// it as a flyer would, over the water and the fences (`clear`, asked with the target's point),
    /// raising its group's alarm in one case of two (`0x46AE70`). Its take-up ends otherwise
    /// (`0x542B20`; docs/re/fight.md, "Who fights: the test of the levels"):
    /// - its test of the levels failed, nothing sparing it: dormant, in one case of three taking its
    ///   idle action;
    /// - its target the hero held (`Senses::hero_held`, `0x543E93`): dormant;
    /// - its target 800 or farther: dormant;
    /// - no straight line: one that goes for doors ([`Self::seeks_doors`]) goes for the door in its
    ///   way that `door` finds (`0x5442E8`, `0x4D4800`), else dormant;
    /// - a straight line but, with no ranged weapon in a hand, no way to its target that `way` finds
    ///   (asked with the target's point, `0x4F7710`): dormant, always taking its idle action, but
    ///   before a target of [`FOUGHT_WITH_NO_WAY`], which it comes at.
    ///
    /// A peaceful creature of a behaviour takes its behaviour while it stands. Woken while its
    /// strike or its shot plays, a creature takes its behaviour, one of no behaviour doing nothing;
    /// and a creature of bit 0 and of a behaviour loses its bit 0 at a wake before a hero dead or
    /// to whom it is no foe ([`Senses::hero_down`]). A hostile creature of neither bit 0 nor a
    /// behaviour does nothing awake, and one not fighting whose word is 0 takes its flags again at
    /// the end ([`Self::word_zero`]). While it goes for a door it thinks nothing.
    pub fn think(
        &mut self,
        senses: &Senses,
        clear: impl FnOnce(Spot) -> bool,
        door: impl FnOnce() -> bool,
        way: impl FnOnce(Spot) -> bool,
        rng: &mut impl Dice,
    ) -> Thought {
        if self.to_door {
            return Thought::default();
        }
        let Senses {
            dt,
            seen,
            here,
            hero,
            hero_moves,
            hero_held,
            looked_held,
            hero_idle,
            takes_on,
            walking,
            striking,
            hero_down,
            sliding,
            flight,
            foes,
            hero_size,
            listed,
            own,
            ranked,
            fellow_fights,
            followed,
            settled,
        } = *senses;
        let mut thought = Thought::default();
        let distance = (here - hero).length();
        // Its idle action, asked by the look below, or by its specials as they stopped it.
        let mut idle = std::mem::take(&mut self.idle_asked);
        // The hero's look, of the hero's update before the creature's (`0x53918C`), which reaches
        // no hostile one on guard (the AI's state 2, which the look, the idle action and its
        // group's alarm, all of the state 0, do not reach; #3073); its hostile branch skips one
        // whose strike or shot plays (`0x54782F`), while its peaceful branch (`0x547944`,
        // `0x547B3F`) tests `+0xFC == 0 && +0xFE == 0` alone and wakes a peaceful fighter in
        // mid-strike (#5909). Its wake, which skips a held creature (`0x59F580`'s test of `+0x200`
        // bit `0x40000`), restarts the timer's period, whose firing below wakes nothing (#4561),
        // and its idle action reaches a held one too (`0x54EA30`). One not hostile it passes over,
        // waking it not and giving it nothing, while the hero's AI's state is not 0 (`0x547905`).
        if seen && distance < RANGE && !self.on_guard() {
            if !self.hostile() {
                if hero_idle && !self.held {
                    self.called(striking);
                }
            } else if !striking {
                if self.flags & 0x1 != 0 && passes_gate(distance, hero_moves, looked_held) {
                    if !self.held {
                        self.called(striking);
                    }
                } else {
                    idle = true;
                }
            }
        }
        self.run_timer_with(dt, (sliding, flight), striking, rng);
        if !self.turned {
            self.waits_turned = false;
        }
        // Nor does a hostile one on guard think (#3073).
        if self.on_guard() {
            return thought;
        }
        // Held, its idle state thinks nothing (`0x542B20` at `0x542B4B`), but the look's idle
        // action reaches it, whose step waits for the hold's end (docs/re/ai.md, "A held
        // creature").
        if self.held {
            if idle {
                self.idle_acts(&mut thought, (here, hero), (walking, fellow_fights), rng);
            }
            return thought;
        }
        if self.awake {
            self.awake = false;
            let away = (here - hero).abs();
            let far = away.x > FAR_X || away.y > FAR_Y;
            // A creature of bit 0 and of a behaviour, a fill's hostile guard of the word `0x4001`,
            // keeps the hostile creatures' way only while the hero is there alive and it is
            // hostile to him; else it loses its bit 0 for good and takes its behaviour below
            // (`0x543091`–`0x5430F6`; docs/re/ai.md, "The guards' mode on a hostile creature").
            // One without the bit loses nothing. Its sides turned over count among the original's
            // behaviours' bits (`0x1006DCF8`), so a turned one, the hero no foe of its, loses the
            // bit too (docs/re/ai.md, "Foes among the creatures").
            if !far
                && !self.after_shot()
                && !striking
                && !self.fighting
                && (self.flags & BEHAVIOURS != 0 || self.turned)
                && (hero_down || !self.hostile())
            {
                self.flags &= !0x1;
            }
            if far {
                self.clock = FAR_CLOCK;
            } else if self.after_shot() && !striking {
                // Dormant after its shot, the AI's state 0, it takes its target up in its fight's
                // update, which has the shot's end (`0x542B20`; docs/re/fight.md, "At range: the
                // AI's state 8").
                self.shot_woken = true;
            } else if striking {
                // Woken while its strike or its shot plays, it takes its behaviour whatever its
                // bit 0 and whether it fights or not, and a creature of no behaviour does nothing
                // (`0x543076`–`0x54308B`, `0x544401`–`0x544418`, #5909).
                if self.flags & BEHAVIOURS != 0 {
                    self.active = true;
                }
            } else if self.hostile() && !self.fighting && self.flags & 0x1 != 0 {
                // It and the hero in a settlement, its home none, it leaves it in one case of
                // six, standing or walking (its strike and its shot taken above): it walks home,
                // its walk overwritten, or within 200 of its home it stops, and takes no target
                // (`0x543125`–`0x543272`).
                let leaves = in_settlement(self.side, (settled.here, settled.home))
                    && settled.hero
                    && rng.below(6) == 1;
                if leaves {
                    let from_home = (here - self.home).abs();
                    if from_home.x > AWAY || from_home.y > AWAY {
                        thought.home = Some(self.home);
                    } else {
                        thought.stops = true;
                    }
                } else {
                    // Its target: the hero, or a creature its look takes (`0x5433F2`); else
                    // the Underworld's foe of its pair among the hero's hostiles (`0x543631`,
                    // #2905), its index after the fighters'.
                    let foe = self.picks_foe((here, hero), foes, followed, rng);
                    let pairs: Vec<Listed> = listed.iter().map(|&(_, seen)| seen).collect();
                    let foe =
                        underworld_foe((self.creature, self.class), &pairs, own, || rng.below(2))
                            .map(|index| foes.len() + index)
                            .or(foe);
                    let picked = foe.and_then(|index| {
                        foes.get(index).or_else(|| {
                            let index = index.checked_sub(foes.len())?;
                            listed.get(index).map(|(foe, _)| foe)
                        })
                    });
                    let (target, takes_on, size, kind) = match picked {
                        Some(foe) => (foe.at, foe.takes_on, foe.size, Some(foe.creature)),
                        None => (hero, takes_on, hero_size, None),
                    };
                    // Its target worth experience to it, or within its reach, or itself a boss
                    // or a champion of no group or of a sight pending, whatever the levels
                    // (`0x543DD5`–`0x543E14`); within 800, a line of sight to it with the
                    // flyer's flag, and a way to it: it comes at it (`0x542B20`).
                    let distance = (here - target).length();
                    let spared = (ranked && self.group.is_none()) || self.flags & SIGHT != 0;
                    let takes_on = takes_on || spared || distance <= reach_f32(self.size(), size);
                    if !takes_on {
                        // Dormant again, in one case of three stepping about (`0x543E37`).
                        idle = rng.below(3) == 0;
                    } else if hero_held && picked.is_none() {
                        // Its target held: dormant again (`0x543E93`).
                    } else if distance >= ATTACKS_WITHIN {
                        // Dormant again (`0x543EB0`–`0x543F49`).
                    } else if !clear(target) {
                        // No straight line: the door in its way (`0x5442E8`), else dormant again
                        // (`0x5442F5`).
                        if self.seeks_doors() && door() {
                            self.to_door = true;
                            thought.door = true;
                        }
                    } else if !self.ranged
                        && !kind.is_some_and(|kind| FOUGHT_WITH_NO_WAY.contains(&kind))
                        && !way(target)
                    {
                        // No way to it: dormant again, stepping about (`0x544265`–`0x544270`).
                        idle = true;
                    } else {
                        self.fighting = true;
                        self.deciding = true;
                        self.enters(Entry::Own, true);
                        thought.attacks = true;
                        thought.foe = foe;
                        // In a group, in one case of two, it raises the alarm (`0x46AE70`).
                        thought.alarm = self.group.is_some() && rng.below(2) == 0;
                    }
                }
            } else if self.turned && !self.fighting {
                // Its sides turned over (the effect 14), the hero no foe of its: its behaviour of
                // `0x40000` takes the nearest of the hero's hostiles within 1,000 and fights it,
                // its index after the fighters' (`0x4EF150` at `0x4EFE3F`, #3976).
                // Its idle state gives it the AI's state 2 (`0x544303`), whose behaviour sends it at
                // its foe at the next tick, or at the tick it finds one where it waited for one.
                if let Some(index) = turned_foe(listed) {
                    self.fighting = true;
                    self.deciding = true;
                    let entry = if self.waits_turned {
                        Entry::Own
                    } else {
                        Entry::Turned
                    };
                    self.waits_turned = false;
                    self.enters(entry, true);
                    thought.attacks = true;
                    thought.foe = Some(foes.len() + index);
                } else {
                    self.waits_turned = true;
                }
            } else if self.flags & BEHAVIOURS != 0 && !self.fighting {
                // A guard that fights takes its behaviour again once its fight is over.
                self.active = true;
            }
            // A hostile one of no bit 0 and of no behaviour does nothing awake: its word holds
            // none of the awake part's bits (`0x542CAE`–`0x542CD4`, `0x544418`).
        }
        // The idle state's end: its word 0 takes its flags again (`0x54443E`).
        if !self.fighting {
            self.word_zero(hero_down);
        }
        if idle {
            self.idle_acts(&mut thought, (here, hero), (walking, fellow_fights), rng);
        }
        thought
    }

    /// Its idle action into `thought` ([`idle_action`], `0x54EA30`), where it stands, `walking`
    /// not, fights not or stands dormant after its shot, and goes for no door; a fellow of its
    /// group fighting where `fellow_fights`.
    fn idle_acts(
        &mut self,
        thought: &mut Thought,
        (here, hero): (Spot, Spot),
        (walking, fellow_fights): (bool, bool),
        rng: &mut impl Dice,
    ) {
        // One dormant after its shot steps and fidgets as any dormant one does (docs/re/fight.md,
        // "At range: the AI's state 8").
        if walking || (self.fighting && !self.after_shot()) || self.to_door {
            return;
        }
        match idle_action(self, (here, hero), fellow_fights, rng) {
            // A step of a member of an `Enter` function's group moves the whole group, itself
            // among them, one of the guards' mode too (`0x54F2AE`; [`Self::fellow_steps`]).
            Some(Idle::Step(step)) if self.enter && self.group.is_some() => {
                thought.step = Some(step);
            }
            // A lone hostile one of the guards' mode takes its behaviour instead, its home
            // moved to the step (#3073).
            Some(Idle::Step(step)) if self.guards_instead() => self.home = step,
            Some(Idle::Step(step)) => {
                thought.step = Some(step);
                if self.enter {
                    self.home = step;
                }
            }
            Some(Idle::Fidget(fidget)) => thought.fidget = Some(fidget),
            Some(Idle::Alarm) => thought.alarm = true,
            None => {}
        }
    }

    /// Gone into its fight by `entry`: it stands through [`Self::takes_up`] for the ticks before
    /// its fight's first walk, strike or shot ([`entry_ticks`]), counted from this tick's
    /// [`Self::takes_up`] where it is still to come (`before`), else from the next tick's.
    pub fn enters(&mut self, entry: Entry, before: bool) {
        self.entering = true;
        let ticks = entry_ticks(entry, self.ranged);
        self.taking_up = if before {
            ticks
        } else {
            ticks.saturating_sub(1)
        };
    }

    /// What it does at this tick after it went into its fight ([`Self::enters`]), which it
    /// counts: a way into a fight sets the fight's state, its sub-state 0 and its target alone and
    /// orders nothing, so that the melee decides at its next update and walks or strikes at the one
    /// after (`0x4E0300`), its decision stopping a walk that went on meanwhile, and the fight at
    /// range shoots at its next (`0x4DBFC0`; docs/re/ai.md, "The two steps after its end", "The
    /// ticks before a fight acts", #4289, #4300). So after a strike in melee that does not chain
    /// ([`Self::ends_strike`]) and after a switch from its bow ([`Self::goes_to_melee`]), whose
    /// melee decides at its next update too (#4308), and after a walk that its melee let run on
    /// ended ([`Self::walk_goes_on`], #4361). The decision acts in its own tick, so that a
    /// flight comes a tick after the original's (docs/decisions/fight.md, "The melee decides and
    /// acts in one tick"). At range its first decision after its entry, where its walk ended since
    /// its last update ([`Self::begins_update`]), sets its shots' chain back to 1 and waits a tick
    /// more, as the original's state 8 decides in the walk's end, the action 2 (`0x4DC5B5`;
    /// docs/re/fight.md, "The shots' chain", "The walk's end").
    pub fn takes_up(&mut self) -> TakeUp {
        let Some(left) = self.taking_up.checked_sub(1) else {
            if std::mem::take(&mut self.entering) && self.ranged && self.walk_ended {
                self.shots.reset();
                return TakeUp::Waits;
            }
            return TakeUp::Acts;
        };
        self.taking_up = left;
        if left == 0 && !self.ranged {
            TakeUp::Decides
        } else {
            TakeUp::Waits
        }
    }

    /// Whether its walk goes on at this tick (`walking`), told before [`Self::takes_up`]: where
    /// a walk that its melee's decision let run on ([`Self::pursue`]) has ended, its melee
    /// decides at this tick, standing, and walks or strikes at the next, as the original's
    /// decides at the update after the one that ends a walk of the sub-state 6 (`0x4E09D7`);
    /// where that walk was its flight, it stands this tick too, as the original's writes the
    /// sub-state 0 at the update after the flight's end and decides at the next (`0x4E14FE`–
    /// `0x4E151D`; docs/re/fight.md, "The decision's tick").
    pub fn walk_goes_on(&mut self, walking: bool) {
        if walking {
            return;
        }
        let flight = std::mem::take(&mut self.in_flight);
        if std::mem::take(&mut self.walks_on) && self.fighting && !self.ranged {
            let ticks = if flight { DECIDES_IN } else { DECIDES_IN - 1 };
            self.taking_up = self.taking_up.max(ticks);
            // The end of a flight or a dodge leaves it in the sub-state 0 (`0x4E14FE`–`0x4E151D`).
            self.sixth = !flight;
            self.deciding = flight;
        }
    }

    /// The step of a group's member, the stepper among them, whose fellow of an `Enter` function
    /// stepped by `step` (`0x54F2AE` to `0x54F725`): the same step from `here`, within 50 more
    /// along each axis, a walking member sent anew; its home within 50 more of that, unless it
    /// bears a name of its own ([`Self::named`], `0x54F3FA`–`0x54F430`).
    pub fn fellow_steps(&mut self, here: Spot, step: Spot, rng: &mut impl Dice) -> Spot {
        let target = about(here + step, FELLOW, rng);
        let home = about(target, FELLOW, rng);
        if !self.named {
            self.home = home;
        }
        target
    }

    /// The alarm of the group `group` (`0x46AE70`): it sends the group's hostile members that it
    /// reaches at the hero ([`Self::reached_by_alarm`], its strike or shot playing where
    /// `striking`; docs/decisions/ai.md, "A group's alarm at the hero sends its hostile members
    /// alone"); whether it sends this one, which leaves any other as it is.
    pub fn hears_alarm(&mut self, group: u32, striking: bool) -> bool {
        if self.reached_by_alarm(group, striking) && self.hostile() && !self.deaf {
            self.answers_alarm(striking);
            true
        } else {
            false
        }
    }

    /// Whether its own timer or the hero's look woke it at its last thought as it stood dormant
    /// after its shot ([`Self::after_shot`], `0x542B20`): its fight's update takes the wake, which
    /// a later update finds no more, so that a wake while its shot still plays is lost.
    pub fn woken_after_shot(&mut self) -> bool {
        std::mem::take(&mut self.shot_woken)
    }

    /// Its wake lost, found in a fidget's clip: its idle handler leaves a creature whose action
    /// stands in a sub-state of 100 or more dormant again (`0x542CAE`, `0x5445DF`; docs/re/ai.md,
    /// "Dormant and awake").
    pub fn loses_wake(&mut self) {
        self.awake = false;
    }

    /// Whether it stands after its shot, its AI in the state 0 from that order until its next
    /// decision at range (`0x4DC9CD`), which its group's alarm reaches as an idle member
    /// (`0x46B17F`; docs/re/fight.md, "The shots' chain", #4370).
    pub fn after_shot(&self) -> bool {
        self.fighting && self.shot
    }

    /// Sent to its fight by its group's alarm (the event `0x100`, `0x52FA63`), to decide at range
    /// or in melee by what it holds; after its shot ([`Self::after_shot`]) with no test of the idle
    /// take-up that follows a shot, its shots' chain as it was.
    fn answers_alarm(&mut self, striking: bool) {
        if striking && !self.ranged {
            self.mid_strike_4 = true;
        }
        self.fighting = true;
        self.deciding = true;
        self.shot = false;
    }

    /// Whether a creature of the guards' mode `0x4000` (a fill's run that a `ReplaceSpawn` of
    /// `0x46` changed, `0x4001`, among them) takes its guards' behaviour in place of the walk of an
    /// idle step, its own or its group fellow's, which takes it: an order to walk sets its AI's
    /// state 2 (`0x52F142`), whose behaviour runs for the mode whatever its bit 0 and its side
    /// (`0x4EE030` at `0x4EE1A4`; docs/re/ai.md, "The guards' mode on a hostile creature", #3073).
    pub fn guards_instead(&mut self) -> bool {
        if self.is_guard() && !self.fighting {
            self.active = true;
            true
        } else {
            false
        }
    }

    /// Whether it is a hostile creature on guard, its guards' behaviour running in the AI's state
    /// 2 ([`Self::guards_instead`]) until a walk of its behaviour, back to its post or a stroll,
    /// takes it back to the state 0, a foe within 500 takes it into its fight, or the hero beyond
    /// 1,500 leaves it dormant.
    pub fn on_guard(&self) -> bool {
        self.active && self.hostile()
    }

    /// Whether it is idle: in the AI's state 0 out of its fight, neither fighting, going for a
    /// door nor taking its behaviour.
    pub fn idle(&self) -> bool {
        !self.fighting && !self.to_door && !self.active
    }

    /// Whether its group `group`'s alarm reaches it, in the AI's state 0 whatever its action
    /// (`0x46B17F`): idle ([`Self::idle`]), after its shot or in mid-shot ([`Self::after_shot`]),
    /// or its strike playing in state 0 (`striking && !self.mid_strike_4`), as a strike's order
    /// sets the AI's state 0 (`0x4E4CF0`); so not one on guard or awake in a behaviour
    /// (`self.active`, the state 2) nor one going for a door (1).
    fn reached_by_alarm(&self, group: u32, striking: bool) -> bool {
        self.group == Some(group)
            && !self.to_door
            && !self.active
            && (self.idle() || self.after_shot() || (striking && !self.mid_strike_4))
    }

    /// The alarm of its group `group` raised by a member that was struck and fights a creature
    /// (`0x46AE70`, the event `0x100` with the member's target, `0x52FA63`): a member that it
    /// reaches ([`Self::reached_by_alarm`], its strike or shot playing where `striking`) takes
    /// that creature for its foe, whatever its side; whether it does. One with a ranged weapon
    /// fights it at range (#670).
    pub fn joins(&mut self, group: u32, striking: bool) -> bool {
        if !self.reached_by_alarm(group, striking) || self.deaf {
            return false;
        }
        self.answers_alarm(striking);
        true
    }

    /// The alarm of its group `group` raised by a member that was struck and fights no one, alive
    /// (`0x46AE70`, `sdk_WAKE`): a member that it reaches ([`Self::reached_by_alarm`], its strike
    /// or shot playing where `striking`) wakes where it is dormant, its timer's period started
    /// again ([`Self::called`]), and decides at its next tick; whether it hears the alarm.
    pub fn wakes(&mut self, group: u32, striking: bool) -> bool {
        if !self.reached_by_alarm(group, striking) {
            return false;
        }
        self.called(striking);
        true
    }

    /// Whether it goes for a door in its way (`0x4D4800`): not of the classes 2, 5 and 6
    /// (`Creature.pak +0x04`; by their models the beasts, the undead and the animals), but one of
    /// class 5 whose mark (`+0x25F`) is set ([`Self::mark`]): of their makers' marks
    /// (`0x43C540`) the magic skeletons, the mummies, the zombie 34, the undead goblins' magician
    /// and the black rider (#1369), and none whose raising cleared it ([`Self::raised`]).
    pub fn seeks_doors(&self) -> bool {
        match self.class {
            2 | 6 => false,
            5 => self.mark() != 0,
            _ => true,
        }
    }

    /// Whether it goes for a door in its way (the AI's state 1).
    pub fn to_door(&self) -> bool {
        self.to_door
    }

    /// An order to walk, the event 4, which it takes whatever its action and its AI's state
    /// (`0x52F13D`–`0x52F177`; docs/re/ai.md, "An order to walk: the event 4"): it goes for its
    /// door no more.
    pub fn takes_order(&mut self) {
        self.to_door = false;
    }

    /// Standing by the door it went for, which it opened or could not, it takes the AI's state 0
    /// again (`0x53A170`), whose choice looks for the hero anew (`0x542B20`), at once
    /// (**hypothesis**: the sub-state that the state 0 takes then is not read).
    pub fn left_door(&mut self) {
        self.to_door = false;
        self.awake = true;
    }

    /// A rider that a door in its way gets off its horse (`0x53A170`; [`rides_through`]) goes for
    /// no door on its horse: on foot it goes for the door at its next decision.
    pub fn gets_off_for_door(&mut self) {
        self.to_door = false;
    }

    /// Knocked back by a kick or the whirling blow (`0x531AF7`, the event of kind 3 in the
    /// creature's events' handler): it leaves its fight and stands (`0x54E6D0`: the AI's state 0,
    /// the action 0), and is held (`+0x200` bit `0x40000`), its timer set to fire in [`HELD`]
    /// seconds, or in `held` where that is longer (the roar's, `0x4FF0B0` at `0x4FFDCA`); held,
    /// it thinks nothing but the hero's look's idle action ([`Self::think`]), and the first
    /// firing of its timer that finds its slide over lets it go and wakes it (`0x5375C0`). Its
    /// slide's count takes a caster's deadline and leaves [`casts::NO_DEADLINE`] there at its end
    /// (`0x531AFC`, `0x594F02`), so that it casts as if its deadline had passed once it fights
    /// again.
    pub fn knocked(&mut self, held: f32) {
        self.held_for(HELD.max(held));
        self.cast_deadline = casts::NO_DEADLINE;
    }

    /// Knocked back by the Dwarf's cannon 1087, which clears the event's hold at once (`+0x200`
    /// bit `0x40000`, `+0x204` 0, `0x51798E`; docs/re/arts.md, "The Dwarf's", #3430): it leaves
    /// its fight and stands as a knocked creature does, but is not held, and thinks again as its
    /// slide ends, its deadline passed as a knocked one's ([`Self::knocked`]).
    pub fn knocked_unheld(&mut self) {
        self.stopped();
        self.cast_deadline = casts::NO_DEADLINE;
    }

    /// Reached by the Gladiator's roar 1014, which writes its slide's count `slide` where a
    /// caster keeps its deadline (`+0x24D`, `0x4FFCC5`–`0x4FFD22`), knocked or not: a caster it
    /// does not knock waits until the real clock's whole seconds pass `slide` itself.
    pub fn roared(&mut self, slide: u32) {
        self.cast_deadline = f64::from(slide);
    }

    /// Stopped where it stands (`0x54E6D0`), unheld: it leaves its fight and stands, and thinks
    /// again at its next update.
    pub fn stopped(&mut self) {
        self.stops();
        self.to_door = false;
    }

    /// Stopped where it stands and its AI timer (`+0x208`) backed off by [`TALK_BACKOFF`] seconds
    /// when a hero starts approaching it from beyond `1.5 * reach` (`0x529C60`, `0x54E6D0`).
    pub fn awaited_for_talk(&mut self) {
        self.stopped();
        self.clock -= TALK_BACKOFF;
    }

    /// Held by the Gladiator's bare-handed `Attacke` (the slot 210, `0x502711`–`0x502772`;
    /// docs/re/arts.md, "The arts' clips", #3429): the knock-back's hold (`+0x200` bit
    /// `0x40000`), its timer set to fire no sooner than `seconds` on, without ending what it
    /// does; so held, a creature that fights decides and strikes a foe within its band, but takes
    /// no step until its timer fires (docs/re/ai.md, "A held creature", #3622).
    pub fn held_at_least(&mut self, seconds: f32) {
        self.held = true;
        self.clock = self.clock.min(self.period - seconds);
    }

    /// Let go by the Gladiator's backbreaker 1010 where the roll keeps it held no more
    /// (`0x4FF0B0`; docs/re/arts.md, "The Gladiator's", #3621): held still, its timer comes back
    /// to fire within `seconds`, a hold due sooner kept, with no least time of a stun.
    pub fn let_go(&mut self, seconds: f32) {
        self.held = true;
        self.clock = self.clock.max(self.period - seconds);
    }

    /// Stunned where it stands by the Gladiator's jump (`0x4FF0B0` at `0x500973`): it leaves its
    /// fight and stands (`0x54E6D0`), and is held as a knocked creature is ([`Self::knocked`])
    /// for `seconds`, at least [`STUNNED`].
    pub fn stunned(&mut self, seconds: f32) {
        self.held_for(seconds.max(STUNNED));
    }

    /// Whether, deciding at `sight`, it is the second, third or fourth of the hero's list of
    /// hostiles nearer than `R − 15` to the first ([`place`]), by which its specials' answer 1,
    /// given with the special mode clear as the mark 4's shot and spit leave it, turns into its
    /// place about the hero (`0x4E13F4`–`0x4E1435`; docs/re/ai.md, "The giant spider's and the
    /// crab queen's spit at their decisions"): the melee then decides ([`Self::pursue`]).
    fn placed(&self, sight: &Pursuit) -> bool {
        let reach = reach_f32(self.size(), sight.hero_size);
        sight
            .listed
            .is_some_and(|listed| place(sight.here, sight.hero, listed, reach).is_some())
    }

    /// The keep-back of a boss or a champion of a mark of [`casts::KEEPS_BACK`] that misses less
    /// than a twelfth of its most health, before any mark's special (`0x4D4EF6`–`0x4D51AC`,
    /// #2563): none where it does not keep back; the melee's decision (`Some(None)`) where it is
    /// the first of the hero's list, the list holds fewer than two or the hero attacks it; else by
    /// the band's entry ([`casts::leaves_band`]) it walks into its band, to [`casts::BAND_POINT`]
    /// from the hero; else standing, in one case of three it walks to [`casts::KEEP_BACK`] from
    /// the hero at a random angle and stands; else in one case of six the melee decides; else it
    /// turns to the hero where the list holds more than three, and otherwise by a roll of 2 of 6,
    /// the melee deciding at the others. Its band's walk and its turn stand [`casts::KEEP_PAUSE`]
    /// decisions after, the melee's decisions none.
    fn keeps_back(
        &mut self,
        sight: &Pursuit,
        cast: &CastSight,
        rng: &mut impl Dice,
    ) -> Option<Option<Pursues>> {
        let (current, most) = sight.health?;
        if !cast.elite
            || most.saturating_sub(current) >= most / casts::KEEP_SHARE
            || !casts::KEEPS_BACK.contains(&self.mark())
        {
            return None;
        }
        if cast.listed < 2 || cast.nearest || sight.targeted {
            return Some(None);
        }
        self.stands = casts::KEEP_PAUSE;
        self.comes = self.comes.saturating_add(1);
        let d = (sight.hero - sight.here).length().round();
        if casts::leaves_band(d, self.cast_ordered(), self.comes, sight.time) {
            let to = sight.hero + (sight.here - sight.hero).unit() * casts::BAND_POINT;
            return Some(Some(self.walks_into_band(to)));
        }
        if sight.walk.is_none() && rng.below(3) == 2 {
            self.stands = casts::KEEP_STANDS;
            let degrees = f32::from(u16::try_from(rng.below(360)).unwrap_or(0));
            let (sin, cos) = degrees.to_radians().sin_cos();
            let to = sight.hero + Spot::new(cos, sin) * casts::KEEP_BACK;
            return Some(Some(Pursues::Strolls(to, false)));
        }
        if rng.below(6) != 4 && (cast.listed > 3 || rng.below(6) >= 4) {
            return Some(Some(Pursues::Faces));
        }
        // It leaves its mode, its count stored under none, and so stands nothing (`0x4D506E`,
        // `0x4D51A1`).
        self.stands = 0;
        Some(None)
    }

    /// The order of the art `art` at its target, at whose end its melee takes its target up again
    /// from its start, its counters cleared, the order's own among them (the AI's state 0,
    /// the state 11's end `0x4FE80A`; docs/re/fight.md, "The stand under the special
    /// mode"): cleared at the order, as no decision comes before the end ([`Self::cast_ends`]).
    fn ordered_art(&mut self, art: u16) -> Pursues {
        self.cast_ends();
        Pursues::MakesArt { art }
    }

    /// Its mark (`+0x25F`): the one the specials gave it ([`Mind::phase`]), else its type's
    /// ([`casts::mark`]).
    pub fn mark(&self) -> u16 {
        self.phase.unwrap_or_else(|| casts::mark(self.creature))
    }

    /// Raised by the Vampiress's awakening 1034, its mark is cleared to its `0xF000` bits
    /// (`0x511088`), so that it makes none of its type's specials (`0x4D4E50`, docs/re/ai.md,
    /// "The creatures' spells"; docs/re/arts.md, "The Vampiress's", #3140).
    pub fn raised(&mut self) {
        self.phase = Some(self.mark() & 0xF000);
    }

    /// The Vampiress's distracting bat takes the mark `0x80` as her art 1036 makes it, the other
    /// bits but `0xF000` cleared (`(mark & 0xF080) | 0x80`, `0x5116A0`), so that it swoops
    /// ([`Self::swoops`], #3589).
    pub fn distracts(&mut self) {
        self.bat_marked(crate::arts::BAT_DISTRACTS);
    }

    /// The Vampiress's bat takes its art's mark's bit `bit` as her art makes it, the other bits but
    /// `0xF000` cleared: the original's `(mark & (0xF000 | bit)) | bit`, which is `(mark & 0xF000) |
    /// bit` (`0x511FB4`, `0x5116A0`, `0x51092F`; `crate::arts::bat_mark`, #4103).
    pub fn bat_marked(&mut self, bit: u16) {
        self.phase = Some((self.mark() & 0xF000) | bit);
    }

    /// Whether it swoops at its target in melee: its mark one of [`SWOOPS`] (`0x4D74F9`), or the
    /// mark [`SWOOPS_BY_ROLL`] while it is aloft in its swoop (#3707).
    pub fn swoops(&self) -> bool {
        SWOOPS.contains(&self.mark()) || (self.flying && self.swoops_by_roll())
    }

    /// Whether it is of the mark that takes its swoop by a roll at its melee decisions, the mark
    /// [`SWOOPS_BY_ROLL`] alone, the whole mark as the dispatch compares it (`0x4D51B1`, #3972).
    fn swoops_by_roll(&self) -> bool {
        self.mark() == SWOOPS_BY_ROLL
    }

    /// Whether it is aloft in its swoop, which a blow may fell ([`swoop_fall_chance`]): fighting,
    /// flying, of a swooping mark.
    pub fn swooping(&self) -> bool {
        self.fighting && self.flying && self.swoops()
    }

    /// A swooping flyer felled (`0x535C89`–`0x535D89`; docs/re/ai.md, "Foes among the
    /// creatures"): it stops, out of its fight (`0x54E6D0(1, 0)`), and is held as a knock-back
    /// holds, its timer set to fire in [`SWOOP_FALL_HOLD`], its flyer's bit kept; its swoop starts
    /// again from its pass.
    pub fn falls_from_swoop(&mut self) {
        self.held_for(SWOOP_FALL_HOLD);
    }

    /// A swooping flyer set down by its pass's terror ([`pass_terror`], `0x54E6D0(1, 0)`,
    /// `0x44D520(1, 0)`): its flying over and its model on the ground at once, its swoop starting
    /// again from its pass.
    pub fn set_down(&mut self) {
        self.flying = false;
        self.descends = false;
        self.swoop = Swoop::Pass;
    }

    /// A swooping flyer's decision at `here` against its target at `target`, its walk `walk` and
    /// the reach of the two `reach` (the sub-states 7 and 8, `0x4E24CC`–`0x4E2E8E`): its pass
    /// within its band strikes the target and flies on [`SWOOP_BEYOND`] beyond it along its line,
    /// taking its turn, and farther flies at the target; its turn as the constants of [`TURN_NEAR`]
    /// tell, else it passes again at its next decision. A hold's clips' factor, at which the
    /// original's pass strikes nothing, is not asked: a held creature decides nothing here.
    fn swoop(
        &mut self,
        (here, target): (Spot, Spot),
        walk: Option<Walking>,
        reach: f32,
    ) -> Option<Pursues> {
        let d = (target - here).length();
        match self.swoop {
            Swoop::Pass if (SWOOP_NEAREST..=reach - SWOOP_BAND).contains(&d) => {
                self.swoop = Swoop::Turn;
                // Its pass's strike moves its home to its place (`0x4E2B10`).
                self.home = here;
                let to = target + (target - here).unit() * SWOOP_BEYOND;
                Some(Pursues::Swoops { to, strikes: true })
            }
            Swoop::Pass => Some(Pursues::Swoops {
                to: target,
                strikes: false,
            }),
            Swoop::Turn => {
                let far_from_home = (here - self.home).length() > TURN_HOME;
                if d < TURN_NEAR && far_from_home {
                    return walk.is_none().then(|| Pursues::Swoops {
                        to: target + (here - target).unit() * TURN_OFF,
                        strikes: false,
                    });
                }
                if d > TURN_FAR {
                    return Some(Pursues::Swoops {
                        to: target,
                        strikes: false,
                    });
                }
                if let Some(walk) = walk {
                    let heading = (walk.target - here).unit();
                    let toward = (target - here).unit();
                    let cosine = heading.x * toward.x + heading.y * toward.y;
                    if cosine < TURN_COSINE {
                        // docs/decisions/ai.md, "A swooping flyer's turn".
                        let turned = heading.turned(-TURN_STEP.to_degrees());
                        return Some(Pursues::Swoops {
                            to: here + turned * TURN_AHEAD,
                            strikes: false,
                        });
                    }
                }
                self.swoop = Swoop::Pass;
                None
            }
        }
    }

    /// A Fetzer struck while it chooses takes its phase (`0x535C78`, #2568): `0x21B` by `roll` of
    /// 0 of 3, else `0x217`.
    pub fn fetzer_struck(&mut self, roll: u32) {
        if self.mark() == casts::FETZER_CHOOSES {
            self.phase = Some(if roll == 0 {
                casts::FETZER_FAST
            } else {
                casts::FETZER_PHASE
            });
        }
    }

    /// Stunned by a strike's effect 862 (M18, `0x56D74B`): it leaves its fight and stands, and is
    /// held for [`SHOCKED`] seconds, which cuts any longer hold short.
    pub fn shocked(&mut self) {
        self.held_for(SHOCKED);
    }

    /// It leaves its fight and is held, its timer set to fire in `seconds` without clamping to
    /// [`STUNNED`] (`debug::hold`).
    pub fn held_for(&mut self, seconds: f32) {
        self.stops();
        self.to_door = false;
        self.held = true;
        self.clock = self.period - seconds;
    }

    /// Whether it is held (`+0x200` bit `0x40000`): after a knock-back ([`Self::knocked`]), or by
    /// [`Self::held_at_least`] or [`Self::let_go`].
    pub fn held(&self) -> bool {
        self.held
    }

    /// A script's queued entry done with more of them waiting sets its AI's state to 0
    /// (`0x59F368`; #1874): it clears states 1 (`to_door`), 2 (`active`, `waits_turned`), 4 and 8
    /// (`fighting`), which an entry that waits for no fight (a sound, a call, a teleport) may end.
    /// A caster's (the states 6 and 11) the caller leaves alone.
    pub fn queue_goes_on(&mut self) {
        self.leaves_fight();
        self.to_door = false;
        self.active = false;
        self.waits_turned = false;
    }

    /// It rises from its death (`0x53E460`, #2459): its action and its state back to 0, out of
    /// its fight.
    pub fn rises(&mut self) {
        self.leaves_fight();
    }

    /// A boss's or a champion's levelling marks it as fled (`+0x1F4` bit `0x200`, `0x550E50`;
    /// docs/re/fight.md, "Bosses and champions"), so that it neither flees wounded ([`flees`])
    /// nor backs off at range until it leaves its fight.
    pub fn levelled(&mut self) {
        self.fled = true;
    }

    /// Split by a hero's bonus 846, or made of the split, it splits no more (`+0x1FC` bit 2) and
    /// counts as fled (`+0x1F4` bit `0x200`, `0x56F1C9`–`0x56F259`; docs/re/fight.md, "The rare
    /// effects"), so that it neither flees wounded nor backs off at range until it leaves its
    /// fight.
    pub fn split_off(&mut self) {
        self.split = true;
        self.fled = true;
    }

    /// Whether a hero's bonus 846 split it, or it was made of a split ([`Self::split_off`]).
    pub fn split(&self) -> bool {
        self.split
    }

    /// Whether it counts as fled in its fight (`+0x1F4` bit `0x200`): fled wounded, or levelled
    /// as a boss or a champion ([`Self::levelled`]), or split ([`Self::split_off`]).
    pub fn fled(&self) -> bool {
        self.fled
    }

    /// Stopped by a knock-back or a stun (`0x54E6D0`): it leaves its fight, and where it fought, the
    /// stop clears `+0x200` bit `0x10` too.
    fn stops(&mut self) {
        if self.fighting {
            self.deaf = false;
        }
        self.leaves_fight();
    }

    /// It leaves its fight, with the hero or a creature: its fight's flags, counts and walks
    /// cleared.
    fn leaves_fight(&mut self) {
        self.fighting = false;
        self.mid_strike_4 = false;
        self.taking_up = 0;
        self.sixth = false;
        self.walks_on = false;
        self.in_flight = false;
        self.fled = false;
        self.swoop = Swoop::Pass;
        self.dashing = false;
        self.placing = None;
        self.stepped = false;
        self.shot = false;
        self.cast_ends();
    }

    /// Whether a special's order is given, the step's counter `+0x12B` at [`ORDER_GIVEN`], which
    /// a mirror's tick reaches from a walk into the band too.
    fn cast_ordered(&self) -> bool {
        self.mirrors == ORDER_GIVEN
    }

    /// A caster's walk into its band ([`Pursues::KeepsBand`]) to `to`, its order counted in the
    /// step's counter `+0x12B` (`0x4E1CAC`, `0x4E1D6E`).
    fn walks_into_band(&mut self, to: Spot) -> Pursues {
        self.banding = true;
        self.mirrors = BAND_WALKED;
        Pursues::KeepsBand(to)
    }

    /// A caster takes its melee up again from its start after its cast (the sub-state 0, which
    /// clears `+0x128` to `+0x12B`, `0x4E070F`–`0x4E0726`; #1852), the step's counters too.
    pub fn cast_ends(&mut self) {
        self.deciding = true;
        self.stands = 0;
        self.banding = false;
        self.band_waits = 0;
        self.comes = 0;
        self.mirrors = 0;
    }

    /// What its last decision asks of its group's list, taken once ([`Call`]).
    pub fn takes_call(&mut self) -> Option<Call> {
        self.call.take()
    }

    /// Whether it takes the hero for its target now, as its cast ends or at once where its
    /// decision dropped the cast's order (Anducar's guard's `+0x110`, `0x4DB0B4`–`0x4DB10C`,
    /// `0x51D041`–`0x51D076`); taken once.
    pub fn turns_to_hero(&mut self) -> bool {
        std::mem::take(&mut self.hero_after_cast)
    }

    /// Its mark set to 0 (`+0x25F`), by Anducar's guard's third roll (`0x4DB1AB`–`0x4DB24C`) or by
    /// the spell that its record gives it (`0x483D01`, `0x47F08A`): it runs no specials from then
    /// on but a boss's or a champion's keep-back, until its type is set again (docs/re/ai.md, "The
    /// other marks", "The creatures' spells").
    pub fn unmark(&mut self) {
        self.phase = Some(0);
    }

    /// Stopped as the player's hero falls knocked down, as each of the hero's near hostiles is
    /// (`0x54E6D0(1, 0)` on each of `0xAD3CE0`, `0x56E366`–`0x56E8CC`; docs/re/fight.md, "A
    /// knock-down"): it leaves its fight and stands, the AI's state 0, until its timer or the
    /// hero's look has it decide again.
    pub fn hero_falls(&mut self) {
        self.leaves_fight();
    }

    /// Its weapon art refused by the launch test (`0x4FE81A`, `0x54E6D0(1, 0)`; docs/re/fight.md,
    /// "Across a building's levels"): it stops and leaves its fight, dormant, until a look or its
    /// timer wakes it and its idle handler takes its target up again by that handler's tests.
    pub fn art_refused(&mut self) {
        self.leaves_fight();
    }

    /// Moved by its blink's teleport, which sets its AI's state, its sub-state, its action and
    /// the action's sub-state 0 (`sdk_ENGINE_TP` `0x54D9D0`; docs/re/ai.md, "The dispatch and
    /// the common ground"): it leaves its fight, dormant, until a look or its timer wakes it and
    /// its idle handler takes its target up again by that handler's tests.
    pub fn teleported(&mut self) {
        self.leaves_fight();
    }

    /// Moved by a minimummy's blink ([`Pursues::BlinksTo`]): its deadline [`casts::MUMMY_DEADLINE`]
    /// on from the whole seconds of `now`, the real clock's; a blink that the teleport refuses
    /// leaves it (`0x4D907D`–`0x4D9374`).
    pub fn mummy_blinked(&mut self, now: f64) {
        self.cast_deadline = now.floor() + casts::MUMMY_DEADLINE;
    }

    /// Moved by the dryad druid's blink ([`Pursues::DruidBlinks`]): its deadline the whole seconds
    /// of `now`, the real clock's, and [`casts::DRUID_DEADLINE`]; a blink that the teleport
    /// refuses leaves it (`0x4D6760`).
    pub fn druid_blinked(&mut self, now: f64) {
        self.cast_deadline = now.floor() + casts::DRUID_DEADLINE;
    }

    /// Its cast refused at its start (`0x51D23E`, the action 4's sub-state 5 at `0x51D6C9`, the
    /// action 0 and the AI's state 0 at `0x51D705`–`0x51D713`; docs/re/ai.md, "The creatures'
    /// spells"): it stops and leaves its fight awake, so that its next thought takes its target
    /// up again by the idle handler's tests ([`Self::think`]).
    pub fn cast_refused(&mut self) {
        self.leaves_fight();
        self.awake = true;
    }

    /// What a caster of the mark 1 does at a decision of its melee (`0x4D51ED`; #1852,
    /// [`crate::casts`]), before it fights hand to hand ([`Self::pursue`]): none for a type of no
    /// cast, out of the fight, at range, striking or coming on to its target (the melee's
    /// sub-state 1, which runs no specials); it decides standing or on a run of its own. Walking
    /// into its band, it decides nothing until it stands. It stands facing its target for
    /// [`casts::STANDS`] decisions after each, which a cast's end clears ([`Self::cast_ends`]); it
    /// casts the stone at the hero from 400 to 1,500
    /// ([`casts::holds`]); else, on its casting path ([`casts::casting`]), it keeps its band
    /// ([`casts::leaves_band`]), casts its type's spell by a roll with a straight way (`clear`)
    /// once its deadline has passed ([`casts::casts`], the deadline renewed), or else, in one case
    /// of three with the deadline passed and standing, runs to a point 280 about its target at a
    /// whole degree, else stands facing it. Off its path, none: it fights hand to hand.
    /// A dragon (`0x4D5B95`, #1853) casts its meteors farther than its reach and 500 from its
    /// target in one decision of two ([`casts::dragon_casts`]). A big
    /// demon casts its eye lasers or its fire as it comes on ([`casts::big_demon_approaches`]) or
    /// standing ([`casts::big_demon_casts`]), and without a straight way fights hand to hand; none
    /// of the three keeps a deadline.
    /// A magician of the mark 8 (`0x4D5F33`, #1854) decides at every tick: the plant cage at the
    /// hero from 400 to 1,500 ([`casts::cages`]); its band ([`casts::mage_leaves_band`],
    /// [`casts::band_walks`]); its cast by a roll with a way and its deadline passed, or else by a
    /// second where its target fights it ([`casts::mage_casts`]), the spell its type's
    /// ([`casts::mage_spell`]); else it stays facing its target ([`casts::mage_stays`]) or,
    /// standing, runs about it; the god and Anducar's copy fight hand to hand after some of their
    /// turns ([`casts::mage_turns`]).
    /// A caster of a mark of its own decides by its mark ([`casts::own_mark`], #1855), a boss of
    /// [`casts::GENERIC_BOSS`] by [`casts::GENERIC_MARK`], given it at each call (#4428). The spiders
    /// 75 and 55 and the crab queen make their own as they come on, and a dragon breathes its fire
    /// so ([`casts::coming_on`], [`casts::approaches`]). Before any standing decision a boss or a
    /// champion of a mark of [`casts::KEEPS_BACK`], of a type of no cast too, may keep back
    /// (#2563). A shot or a spit of the mark 4 at a decision is none where the creature takes its
    /// place about the hero instead ([`Self::placed`]).
    /// A special's answer that keeps its sub-state leaves [`Self::deciding`] as it was, so that a
    /// decision of the sub-state 0 refuses an event `0x100` ([`Self::sent_at`]) until a decision
    /// writes another sub-state (docs/re/fight.md, "The stand under the special mode";
    /// docs/re/ai.md, "Foes among the creatures").
    pub fn cast(
        &mut self,
        sight: &Pursuit,
        cast: &CastSight,
        clear: impl FnMut() -> bool,
        rng: &mut impl Dice,
    ) -> Option<Pursues> {
        let decided = self.decide_cast(sight, cast, clear, rng);
        match decided {
            Some(
                Pursues::Casts { .. }
                | Pursues::Aids { .. }
                | Pursues::HoldsTurned { .. }
                | Pursues::MakesArt { .. }
                | Pursues::Leaps(_)
                | Pursues::ThrowsDaggers { .. }
                | Pursues::KeepsBand(_)
                | Pursues::Hops { .. }
                | Pursues::Flees(_)
                | Pursues::Strikes(_)
                | Pursues::GivesUp
                | Pursues::Idles,
            ) => self.deciding = false,
            Some(Pursues::Refused) => self.deciding = true,
            _ => {}
        }
        decided
    }

    fn decide_cast(
        &mut self,
        sight: &Pursuit,
        cast: &CastSight,
        mut clear: impl FnMut() -> bool,
        rng: &mut impl Dice,
    ) -> Option<Pursues> {
        self.stood = false;
        let mark_1 = casts::mark_1(self.creature);
        let dragon = casts::dragon(self.creature);
        let demon = casts::big_demon(self.creature);
        let mage = casts::mark_8(self.creature);
        // The specials give 701 and a boss of 137 its mark again at each call, but to the heroes'
        // class (`0x4D4E88`–`0x4D4EBB`), so that the boss makes 701's special too.
        let generic = self.creature == casts::GENERIC_ARTIST
            || (self.creature == casts::GENERIC_BOSS && sight.boss);
        if generic && self.class != HEROES_CLASS {
            self.phase = Some(casts::GENERIC_MARK);
        }
        let own = casts::own_mark(self.creature).or_else(|| {
            (self.mark() == casts::GENERIC_MARK).then_some(casts::OwnMark::GenericArts)
        });
        let shot = casts::coming_on(self.creature);
        // A mark set to 0 takes the default, the keep-back aside (`0x4D51D8`–`0x4D51E0`).
        let caster = self.phase != Some(0)
            && (mark_1.is_some() || dragon || demon || mage || own.is_some() || shot.is_some());
        // Its casts, shots and spits as it comes on and at its decisions ask its own mark word of
        // 4, whatever its type (`0x4E1F5C`, `0x4D5B95`).
        let mark_4 = self.mark() == casts::MARK_4;
        let shot = shot.filter(|_| mark_4);
        let goblin = self.mark() == casts::GOBLINS_MARK;
        // A boss or a champion that casts nothing may keep back ([`Self::keeps_back`], #2563).
        if !caster && !goblin && !cast.elite {
            return None;
        }
        // The ranged state calls the specials of the marks that cast nothing, a dryad's
        // (`0x4DC465`, #2566).
        let ranged = self.ranged && own != Some(casts::OwnMark::Dryad);
        if !self.fighting || ranged || sight.striking {
            return None;
        }
        let d = (sight.hero - sight.here).length().round();
        // A big demon casts as it comes on too (`0x4E1F73`), the spider shoots so alone, and a
        // dragon breathes its fire so.
        let comes_on = sight.walk.is_some_and(|walk| walk.comes_on);
        if demon && mark_4 && comes_on {
            let roll = rng.below(101);
            let spell = casts::big_demon_approaches(d, roll, rng.below(5))?;
            // Its order sets the step's counters as a special's (`0x4E1FD2`, `0x4E203C`).
            self.comes = 0;
            self.mirrors = ORDER_GIVEN;
            return Some(Pursues::Casts { spell, variant: 0 });
        }
        if let Some(spell) = shot {
            if comes_on && casts::approaches(d, rng.below(101)) {
                return Some(Pursues::Casts { spell, variant: 0 });
            }
            // The medium spider shoots at each decision of its melee where it has no group, else
            // in one of three; in a group, missing the roll turns its mark from 4 to `0x400` and
            // fights hand to hand (`0x4D4E50`'s mark 4, its branch `0x4D5BD9`; docs/re/ai.md,
            // "Its melee is its shot").
            if !comes_on && self.creature == crate::undead::MEDIUM_SPIDER {
                if self.group.is_none() || rng.below(3) == casts::SPIDER_SHOOTS_ON {
                    return (!self.placed(sight)).then_some(Pursues::Casts { spell, variant: 0 });
                }
                self.phase = Some(casts::GOBLINS_MARK);
                return None;
            }
            // The giant spider and the crab queen spit at each decision of their melee by a roll
            // `rand() % 3` of 2 whatever the distance, else within their special's band as a dragon
            // breathes, and fight hand to hand otherwise (`0x4D5BB6`, `0x4D5C23`; docs/re/ai.md,
            // "The giant spider's and the crab queen's spit at their decisions", #3706).
            if !comes_on && casts::spits_at_decisions(self.creature) {
                let reach = reach_f32(self.size(), sight.hero_size);
                let special = rng.below(3) == casts::SPIT_ON
                    || (casts::in_special_band(d, reach)
                        && casts::mark_4_special(rng.below(3), cast.ranged_target));
                return (special && !self.placed(sight))
                    .then_some(Pursues::Casts { spell, variant: 0 });
            }
            if !dragon && self.creature != casts::FIRE_GHOUL {
                return None;
            }
        }
        // Its band's walk (the sub-state 1) it ends before it decides again, and it stands out
        // the band's sub-states that ordered no walk ([`Self::keeps_mages_band`]).
        self.banding &= sight.walk.is_some();
        if self.banding {
            return Some(Pursues::Faces);
        }
        if self.band_waits > 0 {
            self.band_waits -= 1;
            return Some(Pursues::Faces);
        }
        if sight.walk.is_some_and(|walk| walk.comes_on) {
            return None;
        }
        // The count runs whatever the sub-state of the decision that set it (docs/decisions/ai.md,
        // "The specials' walks run their counts whatever the sub-state").
        if self.stands > 0 {
            // A magician of the mark 8 whose target fights it ends its stand at once
            // (`0x4E0A73`–`0x4E0AC6`).
            if mage && sight.targeted {
                self.stands = 0;
                return Some(self.stand_ends(sight, cast, rng));
            }
            self.stands -= 1;
            // It answers before the decision flips the dodge's bit (`0x4E4C72`), the sub-state 6
            // kept for the decision after the stand ([`Self::decides_special`]).
            self.stood = true;
            return Some(Pursues::Faces);
        }
        if let Some(decided) = self.keeps_back(sight, cast, rng) {
            return decided;
        }
        // A goblin of the mark `0x400` runs round the second other member of its group that
        // strikes, at a random angle, else fights hand to hand (`0x4DB4B7`–`0x4DB65A`, #4666); a
        // medium spider reaching this case turns its mark back to 4 at a member not striking or
        // without a group (`0x4DB55C`, `0x4DB65F`).
        if goblin {
            if self.creature == crate::undead::MEDIUM_SPIDER
                && (self.group.is_none() || cast.group_non_striker)
            {
                self.phase = Some(casts::MARK_4);
            }
            let (at, size) = cast.striker?;
            let round = (casts::GOBLINS_ROUND * reach_f32(self.size(), size)).floor();
            let degrees = f32::from(u16::try_from(rng.below(361)).unwrap_or(0)).to_radians();
            self.stands = casts::GOBLINS_STANDS;
            return Some(Pursues::Strolls(
                at + Spot::new(degrees.cos(), degrees.sin()) * round,
                true,
            ));
        }
        if !caster {
            return None;
        }
        let (here, target) = (sight.here, sight.hero);
        if mage {
            return self.mage_casts(sight, cast, clear, rng);
        }
        if let Some(own) = own {
            return self.own_casts(own, sight, cast, clear, rng);
        }
        if demon {
            let roll = rng.below(3);
            let way = clear();
            let spell = casts::big_demon_casts(roll, way, rng.below(3))?;
            return Some(Pursues::Casts { spell, variant: 0 });
        }
        // A dragon's and the fire ghoul's special standing off its target, its breath or its
        // fireball (`0x4D5C8F`…`0x4D5CC7`, #3263).
        if let Some(spell) = shot.filter(|_| dragon || self.creature == casts::FIRE_GHOUL) {
            let reach = reach_f32(self.size(), sight.hero_size);
            if casts::in_special_band(d, reach) {
                let special = casts::mark_4_special(rng.below(3), cast.ranged_target);
                return (special && !self.placed(sight))
                    .then_some(Pursues::Casts { spell, variant: 0 });
            }
        }
        if dragon {
            let reach = reach_f32(self.size(), sight.hero_size);
            if !casts::dragon_casts(d, reach, rng.below(2)) {
                return None;
            }
            return Some(Pursues::Casts {
                spell: casts::METEORS,
                variant: 0,
            });
        }
        let (spell, variant) = mark_1?;
        let passed = casts::deadline_passed(self.cast_deadline, cast.now);
        let renew = |mind: &mut Self, rng: &mut dyn FnMut(u32) -> u32| {
            let roll = rng(3);
            mind.cast_deadline = cast.now.floor()
                + f64::from(casts::deadline(mind.level, cast.elite, cast.hostiles, roll));
        };
        // The stone at the hero, the only target it holds.
        if cast.at_hero {
            let roll = rng.below(4 + cast.hostiles);
            if casts::holds(
                d,
                (roll, cast.hostiles),
                (self.level, cast.target_level),
                (cast.held, clear()),
            ) {
                renew(self, &mut |n| rng.below(n));
                return Some(hold(casts::STONE, cast.uncaged, rng));
            }
        }
        if !casts::casting(cast.crowded, cast.nearest, rng.below(3)) {
            return None;
        }
        self.stands = casts::STANDS;
        self.comes = self.comes.saturating_add(1);
        if casts::leaves_band(d, self.cast_ordered(), self.comes, sight.time) {
            let to = target + (here - target).unit() * casts::BAND_POINT;
            return Some(self.walks_into_band(to));
        }
        if casts::casts(rng.below(3), clear(), passed) {
            self.mirrors = ORDER_GIVEN;
            renew(self, &mut |n| rng.below(n));
            return Some(Pursues::Casts { spell, variant });
        }
        if rng.below(3) == 2 && sight.walk.is_none() && passed {
            renew(self, &mut |n| rng.below(n));
            return Some(self.runs_about(target, rng));
        }
        Some(Pursues::Faces)
    }

    /// The run of a caster of the mark 1 to a point [`casts::STROLL`] about its target at
    /// `target`, at a whole degree of a roll, at a walk whatever its type (the gait 1,
    /// `0x4D58B4`, `0x4D58DB`).
    fn runs_about(&self, target: Spot, rng: &mut impl Dice) -> Pursues {
        Self::runs(target, (casts::STROLL, false), rng)
    }

    /// A walk to a point `radius` about `target` at a whole degree of a roll, at a run where
    /// `runs`.
    fn runs(target: Spot, (radius, runs): (f32, bool), rng: &mut impl Dice) -> Pursues {
        Pursues::Strolls(Self::about_target(target, radius, rng), runs)
    }

    /// Whether the mark 8's run goes at a run, its gait `2 − 0x426A80(type)`: a walk for a type of
    /// the class 5 (`0x4D6C00`–`0x4D6C12`); the demon prince's run and the ice druid's stroll join
    /// its tail.
    fn tail_runs(&self) -> bool {
        self.class != 5
    }

    /// A point `radius` about `target` at a whole degree of a roll.
    fn about_target(target: Spot, radius: f32, rng: &mut impl Dice) -> Spot {
        let degrees = f32::from(u16::try_from(rng.below(360)).unwrap_or(0));
        let angle = degrees.to_radians();
        target + Spot::new(angle.cos(), angle.sin()) * radius
    }

    /// A decision of a caster of a mark of its own (`0x4D4E50`, #1855; [`Self::cast`]): none
    /// where it fights hand to hand.
    fn own_casts(
        &mut self,
        own: casts::OwnMark,
        sight: &Pursuit,
        cast: &CastSight,
        mut clear: impl FnMut() -> bool,
        rng: &mut impl Dice,
    ) -> Option<Pursues> {
        use casts::OwnMark;
        let (here, target) = (sight.here, sight.hero);
        let d = (target - here).length().round();
        let reach = reach_f32(self.size(), sight.hero_size);
        match own {
            // While another hornet of its mark is in the hero's list, it flanks the hero, at once
            // where one strikes, else by a roll of three for each (`0x4D89F2`).
            OwnMark::Hornet => {
                let (others, strikes) = cast.hornets;
                if !(strikes || (0..others).any(|_| rng.below(3) == 0)) {
                    return None;
                }
                return Some(Pursues::Strolls(flank(here, target, cast.id), true));
            }
            // It keeps its walk while its rounded distance to its way's next point is 100 or more;
            // else, while another hornet lives in the hero's list, it circles the hero
            // (`0x4DAB44`). Either deciding again at its next tick, its count set under no mode
            // (`0x4DABBC`, `0x4DAD36`; docs/decisions/ai.md, "The specials' walks run their counts
            // whatever the sub-state").
            OwnMark::Queen => {
                if sight
                    .walk
                    .is_some_and(|walk| (walk.next - here).length().round() >= casts::QUEEN_KEEPS)
                {
                    return Some(Pursues::Faces);
                }
                if !cast.hornet_lives {
                    return None;
                }
                return Some(Pursues::Strolls(circle(here, target, cast.id), true));
            }
            // Within its reach and 30, in one decision of three, the Dark Elf's `Attacke` or
            // `Hardhit` by a coin (`0x4D8133`).
            OwnMark::IceChampion => {
                if d > reach + casts::SPECIAL_ARTS_REACH || rng.below(3) != 0 {
                    return None;
                }
                let art = if rng.below(2) == 0 {
                    casts::DARK_ELFS_ATTACKE
                } else {
                    casts::DARK_ELFS_HARDHIT
                };
                return Some(self.ordered_art(art));
            }
            // By their rolls: the hell golems the Gladiator's `Attacke` (`0x4DAA8A`), the
            // queens the Dark Elf's (`0x4DA90D`).
            OwnMark::HellGolem | OwnMark::ArtQueen => {
                let (b, art) = if own == OwnMark::HellGolem {
                    (casts::GOLEMS_B, casts::GLADIATORS_ATTACKE)
                } else {
                    (casts::QUEENS_B, casts::DARK_ELFS_ATTACKE)
                };
                if !casts::special_passes(b, cast.difficulty, rng.below(100) + 1) {
                    return None;
                }
                return Some(self.ordered_art(art));
            }
            // A Fetzer chooses its phase once (`0x4D9A62`): `0x217` where no other Fetzer
            // fights the hero; where one does and its own target fights it, `0x21B` in one case of
            // three, else `0x217`, standing this decision and deciding anew at the next, its count
            // of 1 reaching no stand (`0x4D9B4B`, `0x4D9C0B`); where its own target fights another,
            // it stops, out of its fight, and takes the idle action, its mark kept (`0x4D9C19`,
            // `0x4D9C20`). Then the Dark Elf's `Attacke` by its phase's roll (`0x4DA90D`,
            // `0x4DA9EC`).
            OwnMark::Fetzer => {
                let b = match self.mark() {
                    casts::FETZER_CHOOSES => {
                        if !cast.fetzer {
                            self.phase = Some(casts::FETZER_PHASE);
                        } else if sight.targeted {
                            self.fetzer_struck(rng.below(3));
                        } else {
                            self.stops();
                            self.idle_asked = true;
                            return Some(Pursues::Idles);
                        }
                        return Some(Pursues::Faces);
                    }
                    casts::FETZER_FAST => casts::FETZERS_FAST_B,
                    _ if self.creature == 344 => casts::FETZER_344_B,
                    _ => casts::QUEENS_B,
                };
                if !casts::special_passes(b, cast.difficulty, rng.below(100) + 1) {
                    return None;
                }
                return Some(self.ordered_art(casts::DARK_ELFS_ATTACKE));
            }
            // By its roll, its deadline neither too far ahead nor running, with a straight line
            // to the hero, it stares by its strength; too weak, by a coin it fails, its deadline
            // renewed and standing, or fights in melee (`0x4D9C2F`).
            OwnMark::BrainFooter => {
                if !casts::special_passes(casts::STARE_B, cast.difficulty, rng.below(100) + 1)
                    || self.cast_deadline > cast.now + casts::STARE_AHEAD
                    || !clear()
                    || !casts::deadline_passed(self.cast_deadline, cast.now)
                {
                    return None;
                }
                let next = match cast.stare {
                    Some(strength) => Pursues::Stares { strength },
                    None if rng.below(2) == 0 => Pursues::Faces,
                    None => return None,
                };
                // Its deadline renewed as the casters' (`0x4D4670(1)`); its count stored under no
                // special mode (`0x4DA3B5`), it decides again at its next tick.
                let roll = rng.below(3);
                self.cast_deadline = cast.now.floor()
                    + f64::from(casts::deadline(self.level, cast.elite, cast.hostiles, roll));
                return Some(next);
            }
            // A minimummy walks on; a boss or Tuktuk blinks from near, by a coin once its
            // deadline passes (Tuktuk whatever it) takes a dagger into its empty hand or throws
            // the one it holds, else runs about the hero; a plain one runs round the hero once two
            // of its group strike, else makes the Gladiator's `Attacke` by its roll
            // (`0x4D8C4F`, `0x4D93C1`).
            OwnMark::Minimummy => {
                if sight.walk.is_some() {
                    return Some(Pursues::Faces);
                }
                let about = |rng: &mut dyn FnMut() -> u32, distance: f32| {
                    let degrees = f32::from(u16::try_from(rng()).unwrap_or(0)).to_radians();
                    target + Spot::new(degrees.cos(), degrees.sin()) * distance
                };
                if cast.elite || self.creature == casts::TUKTUK {
                    // Its deadline goes on only where the blink moves it ([`Self::mummy_blinked`]).
                    if d < (casts::MUMMY_NEAR * reach).floor() {
                        let to = about(&mut || rng.below(361), casts::MUMMY_FAR * reach);
                        return Some(Pursues::BlinksTo(to));
                    }
                    if (casts::deadline_passed(self.cast_deadline, cast.now)
                        || self.creature == casts::TUKTUK)
                        && rng.below(2) == 0
                    {
                        self.cast_deadline = cast.now.floor() + casts::MUMMY_DEADLINE;
                        if !cast.armed {
                            return Some(Pursues::TakesDagger);
                        }
                        // The art's order, its volley's count (`+0x2B3`).
                        self.ordered_art(casts::HURLED_BLADES);
                        return Some(Pursues::ThrowsDaggers {
                            more: casts::daggers_more(rng),
                        });
                    }
                    self.deciding = false;
                    self.stands = casts::MUMMY_STANDS;
                    let to = about(&mut || rng.below(361), casts::MUMMY_FAR * reach);
                    return Some(Pursues::Strolls(to, true));
                }
                if let Some(size) = cast.group_strike {
                    let round = (casts::MUMMY_NEAR * reach_f32(self.size(), size)).floor();
                    self.stands = casts::MUMMY_STANDS;
                    let to = about(&mut || rng.below(361), round);
                    return Some(Pursues::Strolls(to, true));
                }
                if !casts::special_passes(casts::MUMMIES_B, cast.difficulty, rng.below(100) + 1) {
                    return None;
                }
                self.cast_deadline = cast.now.floor() + casts::MUMMY_DEADLINE;
                return Some(self.ordered_art(casts::GLADIATORS_ATTACKE));
            }
            // A dryad of `0x20E` near its target, in one decision of three, leaps to the point
            // that its search found; far, in one of six, orders an art ([`dryads_far_art`]).
            // Of `0x210` far, it takes its bow where it has no ranged weapon; near, it is of
            // `0x20E` again (`0x4D8657`, `0x4D8980`).
            OwnMark::Dryad => {
                let reaches = d.floor() < 2.0 * reach.floor();
                if self.mark() == casts::DRYAD_LANDED {
                    if !reaches {
                        return (!self.ranged).then(|| self.takes_a_bow(rng));
                    }
                    self.phase = None;
                    return None;
                }
                if reaches {
                    if rng.below(casts::DRYADS_LEAP_ONE_IN) != 0 {
                        return None;
                    }
                    let to = cast.leap?;
                    // Its leap's end takes its melee up from its start, which clears the count its
                    // order stores (`0x4D896F`), as an ordered art's ([`Self::ordered_art`]).
                    self.cast_ends();
                    return Some(Pursues::Leaps(to));
                }
                // One with a bow orders it at its decision at range, before the band's test
                // ([`Self::at_range`]).
                if self.ranged {
                    return None;
                }
                return dryads_far_art(rng).map(|art| self.ordered_art(art));
            }
            // A lich or an animated conjurer, by a roll of three of 1 and its deadline below the
            // clock, throws its trap, its deadline renewed as the casters' (`0x4D4670(1)`), its
            // melee taken up again from its start at the cast's end ([`Self::cast_ends`]); else it
            // fights in melee (`0x4DB689`…`0x4DB7B1`, #2731). The trap is a pseudo-spell of its
            // casts, aimed at its own target (docs/decisions/fight.md, "The dark elves' and 701's
            // arts at their own target").
            OwnMark::Trapper => {
                if rng.below(3) != 1 || !casts::deadline_passed(self.cast_deadline, cast.now) {
                    return None;
                }
                let roll = rng.below(3);
                self.cast_deadline = cast.now.floor()
                    + f64::from(casts::deadline(self.level, cast.elite, cast.hostiles, roll));
                self.mirrors = ORDER_GIVEN;
                return Some(Pursues::Casts {
                    spell: casts::trap_of(self.creature),
                    variant: 0,
                });
            }
            // Within its reach and 30 of its target, in one decision of three with its deadline
            // passed, a dark elf or the elf magician orders the Dark Elf's kick or `Attacke`, or
            // throws a trap as a lich throws it, its deadline renewed as the casters'
            // (`0x4D4670(1)`), the art's end taking its melee up again from its start
            // (`0x4D7FBA`). Neither its order nor 701's below gives the flyer's bit.
            // Both aim the art at the creature's own target, not at the local hero
            // (docs/decisions/fight.md, "The dark elves' and 701's arts at their own target").
            OwnMark::DarkElves => {
                if d > reach + casts::SPECIAL_ARTS_REACH
                    || rng.below(3) != 0
                    || !casts::deadline_passed(self.cast_deadline, cast.now)
                {
                    return None;
                }
                let first = rng.below(3);
                let then = rng.below(if first != 0 { 2 } else { 3 });
                let art = casts::dark_elves_art(first, then);
                let roll = rng.below(3);
                self.cast_deadline = cast.now.floor()
                    + f64::from(casts::deadline(self.level, cast.elite, cast.hostiles, roll));
                if casts::throws_trap(art) {
                    self.mirrors = ORDER_GIVEN;
                    return Some(Pursues::Casts {
                        spell: art,
                        variant: 0,
                    });
                }
                return Some(self.ordered_art(art));
            }
            // Within its reach and 30 of its target, by a coin of 1, the type 701 orders the
            // generic `Hardhit` or `Attacke` by a second, with no deadline (`0x4D78E7`).
            OwnMark::GenericArts => {
                if d > reach + casts::SPECIAL_ARTS_REACH || rng.below(2) != 1 {
                    return None;
                }
                let art = casts::generic_art(self.creature, rng.below(2));
                return Some(self.ordered_art(art));
            }
            // Within twice the reach of the two the spider leaps at its target; farther, the
            // melee decides (`0x4D7660`–`0x4D78E2`).
            OwnMark::Spider => {
                if d > casts::SPIDER_LEAPS_WITHIN * reach {
                    return None;
                }
                let (velocity, spin) = casts::spider_leap(here, target, rng);
                return Some(Pursues::Hops { velocity, spin });
            }
            // It walks on or stands in one decision of three, leaves its fight where it has no
            // straight line to the hero, and within twice its reach hides by a coin or while the
            // hero attacks it (`0x4D9789`), its melee deciding at once where it finds nowhere to
            // hide ([`Pursues::Hides`]). Each decides again at its next tick, its count set under
            // no mode (`0x4D9A40`, `0x4D9A54`; docs/decisions/ai.md, "The specials' walks run their
            // counts whatever the sub-state").
            OwnMark::Larva => {
                if sight.walk.is_some() || rng.below(3) == 0 {
                    return (!self.placed(sight)).then_some(Pursues::Stays);
                }
                // Without a straight way to the hero it stops, out of its fight until its idle
                // handler takes it up again (`0x54E6D0(1, 0)`, `0x4D9A4F`).
                if !clear() {
                    self.leaves_fight();
                    return Some(Pursues::GivesUp);
                }
                if d >= 2.0 * reach {
                    return None;
                }
                if rng.below(2) == 1 || sight.targeted {
                    return Some(Pursues::Hides {
                        from: rng.below(360),
                    });
                }
                return None;
            }
            _ => {}
        }
        let passed = casts::deadline_passed(self.cast_deadline, cast.now);
        let casts = |spell: u16| Some(Pursues::Casts { spell, variant: 0 });
        let renew = |mind: &mut Self, roll: u32| {
            mind.cast_deadline = cast.now.floor()
                + f64::from(casts::deadline(mind.level, cast.elite, cast.hostiles, roll));
        };
        if own == OwnMark::AnducarsGuard {
            return self.anducars_guard(sight, cast, clear, rng);
        }
        // The plant cage of the mark 8 (Anducar's guard's fire on the same path, below).
        if matches!(own, OwnMark::IceDruid | OwnMark::PrincesGuard) && cast.at_hero {
            let roll = rng.below(4 + cast.hostiles);
            if casts::cages(
                self.creature,
                d,
                (roll, cast.hostiles),
                (self.level, cast.target_level),
                (cast.held, clear()),
            ) {
                renew(self, rng.below(3));
                return Some(hold(casts::CAGE, cast.uncaged, rng));
            }
        }
        match own {
            // Decided above.
            OwnMark::Hornet
            | OwnMark::Queen
            | OwnMark::Larva
            | OwnMark::IceChampion
            | OwnMark::HellGolem
            | OwnMark::ArtQueen
            | OwnMark::Fetzer
            | OwnMark::BrainFooter
            | OwnMark::Minimummy
            | OwnMark::Dryad
            | OwnMark::Trapper
            | OwnMark::DarkElves
            | OwnMark::GenericArts
            | OwnMark::Spider
            | OwnMark::AnducarsGuard => None,
            // A flower spits, leaps or stands beyond its melee, and fights in it (#2226).
            OwnMark::Flower => {
                if casts::flower_melee(d, reach) {
                    return None;
                }
                match casts::flower(d, rng.below(7)) {
                    casts::Flower::Spits => casts(casts::SPIT),
                    casts::Flower::Leaps => casts(casts::FLOWER_LEAP),
                    casts::Flower::Melee | casts::Flower::Stands => Some(Pursues::Faces),
                }
            }
            // Each decision stores its count with the special mode (`0x4D71BF`), so that it
            // stands after its band's walk or its turn, a blink that moves it standing nothing;
            // its splinters' end clears it ([`Self::cast_ends`]; docs/decisions/ai.md, "The
            // specials' walks run their counts whatever the sub-state").
            OwnMark::Blinker => {
                self.stands = casts::BLINKER_STANDS;
                self.comes = self.comes.saturating_add(1);
                let unslowed = casts::unslowed(sight.time);
                if d > casts::BLINKER_FAR && self.comes < casts::BAND_MOVES && unslowed {
                    if sight.walk.is_some() {
                        self.deciding = false;
                        return Some(Pursues::Faces);
                    }
                    if casts::band_walks(d, self.creature) {
                        return Some(
                            self.walks_into_band(
                                target + (here - target).unit() * casts::BAND_POINT,
                            ),
                        );
                    }
                }
                if d < casts::BLINKER_NEAR && unslowed {
                    return Some(Pursues::Blinks);
                }
                if rng.below(2) == 1 {
                    return casts(casts::SPLINTERS);
                }
                Some(Pursues::Faces)
            }
            OwnMark::IceElf => {
                let roll = rng.below(3);
                let spell = casts::ice_elf_casts(d, reach, (roll, rng.below(9)), passed)?;
                renew(self, rng.below(3));
                casts(spell)
            }
            // Its band as a magician's; then nearer than five times its reach, by a roll of 1 in
            // 3, its order of itself, the blades of light about itself or the Seraphim's art at
            // the hero, after which its melee starts anew; else a stroll about its target, after
            // whose start it stands 3 decisions, at the mark 8's run's gait by its tail
            // (`0x4D7C31`–`0x4D7E55`, #2899).
            OwnMark::IceDruid => {
                self.comes = self.comes.saturating_add(1);
                if let Some(band) = self.keeps_mages_band(sight) {
                    return Some(band);
                }
                if !casts::ice_druid_orders(d, reach, || rng.below(3)) {
                    self.deciding = false;
                    self.stands = casts::ICE_DRUID_STROLL_STANDS;
                    return Some(Self::runs(target, (casts::STROLL, self.tail_runs()), rng));
                }
                let blades = rng.below(3);
                match casts::ice_druid_order(blades, || rng.below(6)) {
                    casts::DruidOrder::Blades => {
                        self.mirrors = ORDER_GIVEN;
                        casts(casts::BLADES)
                    }
                    casts::DruidOrder::Art(art) => Some(self.ordered_art(art)),
                }
            }
            OwnMark::GodsChild => {
                let roll = rng.below(3);
                casts::gods_child_casts(d, reach, (roll, rng.below(4))).and_then(casts)
            }
            OwnMark::Prince => self.prince(sight, cast, rng),
            OwnMark::PrincesGuard => self.princes_guard(sight, cast),
        }
    }

    /// The demon prince's decision (`0x4D8385`–`0x4D8656`): in a group it calls its members
    /// ([`Call::Members`]); beyond its reach and 30 it casts its fan of flames by a coin, else
    /// stands where it counted a member near ([`GroupSight::near`]) and fights hand to hand where
    /// none; within them it fights hand to hand where none, and else runs about its target, to
    /// stand [`casts::PRINCE_RUN_STANDS`] decisions (docs/decisions/ai.md, "The demon prince's run
    /// stands its count"). Its mode is 0 at each decision, so that its answer 0 is the plain
    /// melee's.
    fn prince(
        &mut self,
        sight: &Pursuit,
        cast: &CastSight,
        rng: &mut impl Dice,
    ) -> Option<Pursues> {
        let (here, target) = (sight.here, sight.hero);
        let d = (target - here).length().round();
        let reach = reach_f32(self.size(), sight.hero_size);
        if self.group.is_some() {
            self.call = Some(Call::Members);
        }
        let counted = cast.group.near > 0;
        if casts::prince_far(d, reach) {
            if rng.below(2) == 0 {
                return Some(Pursues::Casts {
                    spell: casts::FAN_OF_FLAMES,
                    variant: 0,
                });
            }
            return (counted && !self.placed(sight)).then_some(Pursues::Stays);
        }
        if !counted {
            return None;
        }
        self.deciding = false;
        self.stands = casts::PRINCE_RUN_STANDS;
        Some(Self::runs(
            target,
            (casts::PRINCE_RUN, self.tail_runs()),
            rng,
        ))
    }

    /// Anducar's guard's decision (`0x4DAD41`–`0x4DB4B2`), a copy of the mark 8's whose spell is
    /// its fire: a move counted; its fire at its plant cage's path; its band's entry and its walk;
    /// its fire by the mark 8's rolls, after which it fights the hero where its target follows
    /// the hero ([`Self::turns_to_hero`]); where its target fights it, by a third roll, its
    /// group's marks set to 0 ([`Call::Unmarks`]) and the band's walk; else a run about its
    /// target, at its index's angle in its group's list ([`casts::guard_run_degrees`]), or a turn.
    /// Each of these ends in a roll of [`casts::GUARD_ANSWERS`] whose 0 answers 0: the band's walk,
    /// its run's walk going on near its target, or its fire's order dropped, the guard standing a
    /// tick or two before it decides again.
    fn anducars_guard(
        &mut self,
        sight: &Pursuit,
        cast: &CastSight,
        mut clear: impl FnMut() -> bool,
        rng: &mut impl Dice,
    ) -> Option<Pursues> {
        let (here, target) = (sight.here, sight.hero);
        let d = (target - here).length().round();
        let passed = casts::deadline_passed(self.cast_deadline, cast.now);
        let renew = |mind: &mut Self, roll: u32| {
            mind.cast_deadline = cast.now.floor()
                + f64::from(casts::deadline(mind.level, cast.elite, cast.hostiles, roll));
        };
        let fire = Pursues::Casts {
            spell: casts::GUARDS_FIRE,
            variant: 0,
        };
        // It counts a move under the special mode (`0x4DAD4D`–`0x4DAD64`).
        self.comes = self.comes.saturating_add(1);
        let decided = 'decided: {
            if cast.at_hero {
                let roll = rng.below(4 + cast.hostiles);
                if casts::cages(
                    self.creature,
                    d,
                    (roll, cast.hostiles),
                    (self.level, cast.target_level),
                    (cast.held, clear()),
                ) {
                    renew(self, rng.below(3));
                    break 'decided fire;
                }
            }
            if casts::mage_leaves_band(d, self.cast_ordered(), self.comes, sight.time) {
                break 'decided self.band_answer(sight);
            }
            if sight.walk.is_some() {
                self.deciding = false;
                break 'decided Pursues::Faces;
            }
            // Its moves go back to 0, and a deadline more than 100 s ahead to 0
            // (`0x4DAF56`–`0x4DAFF3`).
            self.comes = 0;
            if self.cast_deadline > cast.now + casts::GUARD_DEADLINE_RESET {
                self.cast_deadline = 0.0;
            }
            let roll = rng.below(3);
            if casts::mage_casts(roll, clear(), passed, sight.targeted, || rng.below(3)) {
                self.mirrors = ORDER_GIVEN;
                renew(self, rng.below(3));
                self.hero_after_cast = cast.target_led;
                break 'decided fire;
            }
            if sight.targeted && rng.below(3) == 2 {
                if self.group.is_some() {
                    self.call = Some(Call::Unmarks);
                }
                return Some(self.band_answer(sight));
            }
            let bound = casts::mage_stays_bound(passed);
            if casts::mage_stays(rng.below(bound), d, clear()) {
                break 'decided Pursues::Faces;
            }
            self.stands = casts::MAGE_RUN_STANDS;
            let degrees = casts::guard_run_degrees(cast.group.index, rng.below(360));
            let angle = f32::from(u16::try_from(degrees % 360).unwrap_or(0)).to_radians();
            let point = target + Spot::new(angle.cos(), angle.sin()) * casts::GUARD_RUN;
            if (point - here).length().round() <= casts::GUARD_RUN_NEAR {
                break 'decided Pursues::Faces;
            }
            break 'decided Pursues::Strolls(point, self.class != 5);
        };
        // Its run writes its melee's sub-state 6 (`0x4DB412`), whose decision after the run's end
        // stands out its count and then may dodge ([`Self::walk_goes_on`]); within
        // [`casts::GUARD_RUN_NEAR`] it stands, under no sub-state (docs/decisions/ai.md, "The
        // specials' walks run their counts whatever the sub-state").
        let run = matches!(decided, Pursues::Strolls(..));
        if run {
            self.deciding = false;
        }
        if rng.below(casts::GUARD_ANSWERS) != 0 {
            self.walks_on |= run;
            return Some(decided);
        }
        self.walks_on |= run && d <= casts::BAND_FAR;
        Some(match decided {
            // The fire's order dropped: it stands its state 6 out, a tick within its melee's band
            // on its layer and two outside it, and then fights again (`0x51CFD0`).
            Pursues::Casts { .. } => {
                self.deciding = false;
                let reach = reach_f32(self.size(), sight.hero_size);
                let in_melee = sight.levels_meet && d >= reach - BAND && d <= reach + BAND;
                self.band_waits = if in_melee { 1 } else { 2 };
                Pursues::Faces
            }
            // Its run's walk goes on nearer than the band's far bound (`0x4E1CC6`–`0x4E1DC2`).
            Pursues::Strolls(..) if d <= casts::BAND_FAR => decided,
            _ => self.band_answer(sight),
        })
    }

    /// A prince's guard's decision beyond its cage (`0x4DA3CE`–`0x4DA908`): far from a target that
    /// fights nothing and nearly whole, it leaves its fight; farther than twice its reach, in a
    /// group of more than one whose first member is another, it walks to its place by that member
    /// ([`casts::princes_guard_place`]) at that member's gait, or nearer than
    /// [`casts::PLACE_NEAR`] to it turns as that member faces; else it fights hand to hand.
    /// Either of the walk and the turn decides again at its next tick, its count set under no mode
    /// (`0x4DA7EC`, `0x4DA89D`; docs/re/ai.md, "The stand count's stores").
    fn princes_guard(&mut self, sight: &Pursuit, cast: &CastSight) -> Option<Pursues> {
        let (here, target) = (sight.here, sight.hero);
        let d = (target - here).length().round();
        let reach = reach_f32(self.size(), sight.hero_size);
        let whole = sight
            .health
            .is_some_and(|(current, most)| casts::nearly_whole(current, most));
        if d > casts::PRINCES_GUARD_LEAVES * reach && cast.target_idle && whole {
            self.leaves_fight();
            return Some(Pursues::GivesUp);
        }
        let group = cast.group;
        if d <= casts::PRINCES_GUARD_PLACES * reach || group.members < 2 {
            return None;
        }
        let (first, index) = (group.first?, group.index?);
        let place = casts::princes_guard_place(first.at, first.facing, index, self.size());
        if (place - here).length().round() < casts::PLACE_NEAR {
            return Some(Pursues::TurnsAs(first.facing));
        }
        Some(Pursues::Strolls(place, first.runs))
    }

    /// The band's walk that an answer 0 under the special mode takes (`0x4E1393`–`0x4E14F9`, the
    /// sub-states 1 and 2): walking, it faces its target as it goes; where [`casts::band_walks`],
    /// it walks to [`casts::BAND_POINT`] from its target; else it stands [`casts::BAND_WAITS`]
    /// ticks more before its next decision.
    fn band_answer(&mut self, sight: &Pursuit) -> Pursues {
        self.deciding = false;
        let (here, target) = (sight.here, sight.hero);
        let d = (target - here).length().round();
        if sight.walk.is_some() {
            return Pursues::Faces;
        }
        if !casts::band_walks(d, self.creature) {
            self.band_waits = casts::BAND_WAITS;
            return Pursues::Faces;
        }
        self.walks_into_band(target + (here - target).unit() * casts::BAND_POINT)
    }

    /// A magician's band (the mark 8's at `0x4D6203`, the ice druid's alike at `0x4D7C3C`), its
    /// caller having counted this decision's move: nearer than [`casts::MAGE_NEAR`] after a cast
    /// or farther than [`casts::MAGE_FAR`] while its decisions stay below [`casts::MAGE_MOVES`],
    /// it faces its target as it walks, else walks into its band where [`casts::band_walks`], and
    /// else stands [`casts::BAND_WAITS`] ticks more before its next decision (the sub-states 1 and
    /// 2, `0x4E1DC7`, `0x4E436F`); none where it decides on.
    fn keeps_mages_band(&mut self, sight: &Pursuit) -> Option<Pursues> {
        let (here, target) = (sight.here, sight.hero);
        let d = (target - here).length().round();
        if !casts::mage_leaves_band(d, self.cast_ordered(), self.comes, sight.time) {
            return None;
        }
        Some(self.band_answer(sight))
    }

    /// A magician's decision of the mark 8 (`0x4D5F33`; [`Self::cast`]), its stands counted down
    /// before: on its own walk, its plant cage and its band's entry alone; none where it fights
    /// hand to hand ([`casts::mage_turns`]).
    fn mage_casts(
        &mut self,
        sight: &Pursuit,
        cast: &CastSight,
        mut clear: impl FnMut() -> bool,
        rng: &mut impl Dice,
    ) -> Option<Pursues> {
        let (here, target) = (sight.here, sight.hero);
        let d = (target - here).length().round();
        let creature = self.creature;
        let passed = casts::deadline_passed(self.cast_deadline, cast.now);
        let renew = |mind: &mut Self, roll: u32, divisor: f64| {
            let sum = cast.now.floor()
                + f64::from(casts::deadline(mind.level, cast.elite, cast.hostiles, roll));
            mind.cast_deadline = (sum / divisor).floor();
        };
        // It counts a move first, its cage's decision too (`0x4D5F79`–`0x4D5F90`).
        self.comes = self.comes.saturating_add(1);
        // The plant cage at the hero, the only target it holds.
        if cast.at_hero {
            let roll = rng.below(4 + cast.hostiles);
            if casts::cages(
                creature,
                d,
                (roll, cast.hostiles),
                (self.level, cast.target_level),
                (cast.held, clear()),
            ) {
                renew(self, rng.below(3), 1.0);
                return Some(hold(casts::CAGE, cast.uncaged, rng));
            }
        }
        if let Some(band) = self.keeps_mages_band(sight) {
            return Some(band);
        }
        // Walking, it answers here and takes the band's sub-state 1 (Anducar's copy keeps its
        // own), its walk going on: it casts nothing until its walk ends (`0x4D6234`,
        // `0x4D6C82`–`0x4D6C9C`, `0x4D6D0A`).
        if sight.walk.is_some() {
            if !matches!(creature, casts::ANDUCAR | casts::ANDUCARS_DEMON) {
                self.deciding = false;
            }
            return Some(Pursues::Faces);
        }
        // Its moves go back to 0 (`0x4D625C`).
        self.comes = 0;
        // The dryad druid blinks about its target where it fights it, and sets thorns there
        // (`0x4D6350`): moved, it decides again 2 s after ([`Self::druid_blinked`]).
        if creature == casts::DRYAD_DRUID
            && casts::druid_blinks(rng.below(6), clear(), sight.targeted)
        {
            let reach = reach_f32(self.size(), sight.hero_size);
            let (x, y) = casts::druid_blink(rng.below(361), reach);
            return Some(Pursues::DruidBlinks {
                to: target + Spot::new(x, y),
                level: self.level,
            });
        }
        let roll = rng.below(3);
        if casts::mage_casts(roll, clear(), passed, sight.targeted, || rng.below(3)) {
            renew(self, rng.below(3), casts::mage_deadline_divisor(creature));
            let spell = casts::mage_spell(
                creature,
                cast.scripted,
                (cast.hero_low, cast.followers),
                rng,
            );
            // Its friend's heal or shield by its chance (#1854), its roll drawn also where its
            // type's choice is a heal or a shield, which gives the aid up and goes to a friend or
            // to itself, always cast (`0x4D36CD`–`0x4D36D5`).
            let aid = casts::aid_chance(creature, cast.scripted).and_then(|chance| {
                let roll = rng.below(101);
                casts::aid(roll, chance, cast.friends, rng.below(3))
            });
            let decided = match (spell, aid) {
                (Some(spell), _) if casts::on_a_friend(spell) => {
                    Pursues::Casts { spell, variant: 0 }
                }
                (_, Some(spell)) => Pursues::Aids { spell },
                (Some(spell), None) => Pursues::Casts { spell, variant: 0 },
                (None, None) => return Some(Pursues::Faces),
            };
            // Its order's mark comes with an order alone (`0x4D6A70`).
            self.mirrors = ORDER_GIVEN;
            return Some(decided);
        }
        // It turns to its target, and the god and Anducar's copy may fight hand to hand after the
        // turn (`0x4D6C22`–`0x4D6C7D`, `0x4D6B17`, `0x4D7152`–`0x4D71A0`).
        let turns = |rng: &mut _| {
            casts::mage_turns(creature, || Dice::below(rng, 4)).then_some(Pursues::Faces)
        };
        let bound = casts::mage_stays_bound(passed);
        if casts::mage_stays(rng.below(bound), d, clear()) {
            return turns(rng);
        }
        // Anducar's copy sets its count first (`0x4D7057`; docs/decisions/ai.md, "The specials'
        // walks run their counts whatever the sub-state").
        if matches!(creature, casts::ANDUCAR | casts::ANDUCARS_DEMON) {
            self.stands = casts::MAGE_RUN_STANDS;
        }
        // Anducar's demon beyond 400 stays in two cases of three, its count set, neither turning
        // nor walking (`0x4D706A`–`0x4D7097`).
        if creature == casts::ANDUCARS_DEMON && d > 400.0 && rng.below(3) < 2 {
            return Some(Pursues::Stays);
        }
        self.deciding = false;
        self.stands = casts::MAGE_RUN_STANDS;
        Some(Self::runs(
            target,
            (casts::mage_run(creature), self.tail_runs()),
            rng,
        ))
    }

    /// The end of the stand of a magician of the mark 8 whose target fights it, at its decision
    /// (`0x4E0A73`–`0x4E0B9D`; docs/re/fight.md, "The stand under the special mode"): it flees
    /// from its target as the wounded flee ([`runs_off`]), by a coin where it is no boss, has not fled in
    /// this fight, its target stands [`STAND_FLEES_ABOVE`] levels or more above it and makes no
    /// art nor spell, and [`casts::SHARIFO`] whatever else holds; else it strikes at once wherever
    /// it stands, which the attack's start refuses nearer than the band's lower bound to one not
    /// of the heroes' class, and on another level ([`Pursues::Refused`]).
    fn stand_ends(&mut self, sight: &Pursuit, cast: &CastSight, rng: &mut impl Dice) -> Pursues {
        let (here, target) = (sight.here, sight.hero);
        let may_flee = !sight.boss
            && !self.fled
            && cast.target_level >= self.level + STAND_FLEES_ABOVE
            && !sight.target_makes;
        if (may_flee && rng.below(2) == 1) || self.creature == casts::SHARIFO {
            self.fled = true;
            self.in_flight = true;
            return Pursues::Flees(runs_off(here, target, rng));
        }
        let lo = reach_f32(self.size(), sight.hero_size) - BAND;
        let near = self.class != HEROES_CLASS && (target - here).length().round() < lo;
        if near || !sight.levels_meet {
            return Pursues::Refused;
        }
        Pursues::Strikes(Some(rng.below(5)))
    }

    /// What a creature that fights the hero does next, by what it sees (`0x4E0300`): farther
    /// than 2,000 it gives up; wounded to a third, near the hero, it flees 700 from it at a run,
    /// or about itself on the hero's place ([`runs_off`]), once a fight (`flees`); farther than the band of its reach it comes on, at a run by its
    /// rolls ([`Self::comes_on_runs`]), after the hero as it moves; nearer, it steps back to the
    /// band's middle off its own place ([`step_off`]), steered by the hero as it goes, striking at
    /// once in the band, and strikes where it stops, the hero still nearer (the sub-state 2,
    /// [`Self::stepped`]); moving so after a tick of the mirror's and one beyond the band, it is
    /// steered to the band's middle by the step's counters, then strikes at once
    /// ([`Pursues::Steers`]); else it stands in the band, turned to the hero, where it strikes
    /// (#280), and decides again when the strike ends (`0x4E81EB`–`0x4E81FA`): at once when the
    /// strike chains, else once it has waited
    /// ([`Self::ends_strike`]). Deciding, the second, third or fourth of the hero's list of
    /// hostiles that stands nearer than `R − 15` to the first takes its place about the hero
    /// instead ([`place`], the sub-state 5): farther than the band from it, it walks there at a
    /// run in one case of two (never one of class 5), stopping within 40, for a tick, and is
    /// then steered by the hero alone, striking in the band, coming on beyond it and stepping
    /// back nearer. One that went to melee from its bow ([`Self::at_range`]) takes a bow again,
    /// deciding, coming on or in the band, for the hero beyond its reach + 100 (`0x4D4A80`, at
    /// `0x4E0C63`, `0x4E1B78` and `0x4E43C5`). One with a ranged weapon fights at range instead
    /// ([`Self::at_range`]), where a line of sight to the hero with the flyer's flag (`clear`)
    /// counts. `None` while it does not fight, or walks on. The leash, by which it goes home from
    /// too far and leaves the fight, is the caller's to ask before ([`Self::leash`]).
    pub fn pursue(
        &mut self,
        sight: &Pursuit,
        clear: impl FnMut() -> bool,
        rng: &mut impl Dice,
    ) -> Option<Pursues> {
        let asked = std::mem::take(&mut self.asked_first);
        if !self.fighting {
            return None;
        }
        let sixth = std::mem::take(&mut self.sixth);
        if self.ranged {
            return self.at_range(sight, clear, rng);
        }
        if sight.striking && self.mid_strike_4 {
            // Mid-strike AI state 4.0 (`0x4E0300`, #5909): clears step counters and shot chain,
            // checks give-up, bow switch (`0x4E0C63`) and wounded flight (`0x4E0EF9`–`0x4E1180`),
            // and otherwise stays in 4.0 leaving the strike playing.
            let d = (sight.hero - sight.here).length();
            let reach = reach_f32(self.size(), sight.hero_size);
            self.comes = 0;
            self.mirrors = 0;
            self.shots.reset();
            if d > GIVES_UP {
                self.leaves_fight();
                return Some(Pursues::GivesUp);
            }
            if self.takes_bow && d > reach + TAKES_BOW_BEYOND {
                return Some(self.takes_a_bow(rng));
            }
            if !asked && let Some(fled) = self.flight(sight, d, rng) {
                return Some(fled);
            }
            return None;
        }
        self.decides_in_melee(sight);
        let Pursuit {
            here,
            hero,
            walk,
            striking,
            target_makes,
            listed,
            hero_size,
            outdoors,
            ground,
            levels_meet,
            way,
            held,
            ..
        } = *sight;
        let reach = reach_f32(self.size(), hero_size);
        let (lo, hi) = (reach - BAND, reach + BAND);
        // A come-on's walk to the hero's place ends at its first update nearer than the reach,
        // the band's middle (`0x5987E8`–`0x5989C1`), where the band's test at a tick has not
        // ended it before (docs/re/fight.md, "Where a creature that comes on stops").
        let within = reach;
        let d = (hero - here).length();
        if d > GIVES_UP {
            self.leaves_fight();
            return Some(Pursues::GivesUp);
        }
        // From a player's hero held by a knock-back it stands off, the type 56 always and another
        // by the balance's roll in 1,000 at a tick: it stops, out of its fight, until its idle
        // state takes its target up again (`0x4E066C`–`0x4E069B`, `0x54E6D0(1, 0)` at
        // `0x4E4C69`; docs/re/ai.md, "A held creature").
        if let Some(chance) = held
            && (self.creature == DASHER || rng.below(1000) < chance)
        {
            self.stops();
            return Some(Pursues::StandsOff);
        }
        // The type 56's dash, a tick at a time until its target lies within its reach, where it
        // strikes it (the sub-state 13, `0x4E1522`–`0x4E1ADE`, #4133).
        if self.dashing {
            if d.round() <= reach {
                self.dashing = false;
                return Some(Pursues::DashStrikes);
            }
            return Some(Pursues::Dashes);
        }
        if self.creature == DASHER
            && !striking
            && d.round() > DASH_FROM
            && d.round() < DASH_TO
            && rng.below(DASH_ONE_IN) == 0
            && way
        {
            self.dashing = true;
            return Some(Pursues::Dashes);
        }
        // A flyer of the mark 2 on the ground outside a dungeon takes its swoop by its roll
        // (`0x4DB7E0`, `0x63D260` at `0x4D757F`, #3707).
        if outdoors && !self.flying && self.swoops_by_roll() && rng.below(4) == SWOOP_ROLL {
            self.flying = true;
            self.swoop = Swoop::Pass;
        }
        // A creature of a swooping mark on the ground, a dungeon's too, flies at its target and
        // swoops (`0x4D74F9`–`0x4D765B`, the sub-states 7 and 8; #3589); off it, it takes the
        // default.
        if ground && self.swoops() {
            self.flying = true;
            self.descends = false;
            return self.swoop((here, hero), walk, reach);
        }
        if self.takes_bow && !striking && d > reach + TAKES_BOW_BEYOND {
            return Some(self.takes_a_bow(rng));
        }
        // A riding black rider, or the hornet hunter by its special's roll (`0x4DB7B6`, #2562).
        if (self.rides && self.creature == BLACK_RIDER || self.creature == casts::HUNTER)
            && !striking
        {
            let charging = self.charge != Charge::None;
            if let Some(next) = self.charges((here, hero), walk.is_some(), reach, rng) {
                return Some(next);
            }
            if charging && walk.is_some() {
                return None;
            }
        }
        // Deciding nearer than the band, it steps off ([`step_off`]), and moving so near it is
        // steered by the mirror ([`Self::mirrored`]); either leaves it in the sub-state 2
        // (`0x4E210A`). The heroes' class never steps back: it strikes where it stands
        // (`0x4E1E33`).
        let heroes = self.class == HEROES_CLASS;
        let stepped = std::mem::take(&mut self.stepped);
        // Moving in the band's sub-state, coming on, stepping back, steered or to its place,
        // the step's counters come before the band's tests (`0x4E4404`–`0x4E4414`): both above
        // 0, it is steered to the band's middle ([`steered_to`]) for a tick, both raised, and
        // both above [`STEERS_FOR`] it strikes at once wherever its target stands, both set to 0.
        // Beyond the band, or its target on another level, it counts a tick of its come-on
        // (`0x4E478E`). That strike carries no mark of a near one, so that the attack's start
        // refuses it nearer than the band's lower bound to one not of the heroes' class, and on
        // another layer than its target's to every class (`0x4E51E3`–`0x4E51FB`,
        // [`Pursues::Refused`]).
        if let Some(moves) = walk.filter(|walk| walk.comes_on || stepped || self.placing.is_some())
        {
            if self.comes > 0 && self.mirrors > 0 {
                self.placing = None;
                if self.comes > STEERS_FOR && self.mirrors > STEERS_FOR {
                    self.comes = 0;
                    self.mirrors = 0;
                    if !striking && (!levels_meet || (!heroes && d.round() < lo)) {
                        self.deciding = true;
                        return Some(Pursues::Refused);
                    }
                    return Some(Pursues::Strikes((!striking).then(|| rng.below(5))));
                }
                self.comes = self.comes.wrapping_add(1);
                self.mirrors = self.mirrors.wrapping_add(1);
                self.stepped = true;
                return Some(Pursues::Steers {
                    to: steered_to(here, hero, reach),
                    runs: moves.runs,
                    backwards: d.round() <= hi,
                });
            }
            if d.round() > hi || !levels_meet {
                self.comes = self.comes.wrapping_add(1);
            }
        }
        // Its place held for a tick, it is steered by the hero alone, as the sub-state 2 steers
        // a creature that moves (`0x4E23A4`): beyond its band, or the hero on another level, it
        // comes on (`0x4E4709`).
        if let Some(runs) = self.placing.take() {
            return Some(if d > hi || !levels_meet {
                Pursues::ComesOn { runs, within }
            } else if d < lo && !heroes {
                self.mirrored(here, hero)
            } else {
                Pursues::Strikes((!striking).then(|| rng.below(5)))
            });
        }
        // Stopped after its step back, still in the sub-state 2 (`0x4E43C5`), it decides nothing
        // anew: the hero not beyond its band, it strikes where it stands, nearer than the band's
        // lower bound too, its strike marked so (`0x4E499F`); one that stood on the hero's own
        // point stepped off it in a direction rolled ([`step_off`]). On another layer than the
        // hero's the attack's start passes the mark alone, so that it refuses that strike at the
        // band's lower bound or farther (`0x4E51E3`–`0x4E51FB`).
        if stepped && walk.is_none() && d <= hi {
            if !striking && !levels_meet && d.round() >= lo {
                self.deciding = true;
                return Some(Pursues::Refused);
            }
            return Some(Pursues::Strikes((!striking).then(|| rng.below(5))));
        }
        // Where [`Self::decides_first`] did not ask them, a decision of the sub-state 6 flips its
        // dodge's bit and may dodge (`0x4E0C93`–`0x4E0EF4`, #4423), and a wounded one may flee.
        if !asked {
            if sixth && !striking && self.flips_dodge() {
                self.dodge_bit = !self.dodge_bit;
                if dodges(self, (d, sight.target_level, target_makes), rng) {
                    return Some(self.dodging((here, hero), sight.takes_wing(), rng));
                }
            }
            if let Some(fled) = self.flight(sight, d, rng) {
                return Some(fled);
            }
        }
        // Deciding, near the hero's nearest hostile, it takes its place (`0x4E1404`, `0x4E224E`).
        if walk.is_none()
            && !striking
            && let Some(to) = listed.and_then(|listed| place(here, hero, listed, reach))
        {
            let runs = self.class != 5 && rng.below(2) == 0;
            if (to - here).length() > hi {
                self.placing = Some(runs);
                return Some(Pursues::TakesPlace {
                    to,
                    runs,
                    within: PLACE_WITHIN,
                });
            }
        }
        match walk {
            // Coming on, at a tick that finds it in the band, its distance a whole number rounded
            // to the nearest, the hero on its level, it strikes at once where it stands (the
            // sub-state 2 of a creature that moves, `0x4E4540`–`0x4E4552`, `0x4B2350`, #4138).
            // The heroes' class, coming on nearer than the band, strikes at once and pushes its
            // target back to the band's lower bound (`0x4E4589`–`0x4E4672`, #4156).
            Some(walk) if walk.comes_on && levels_meet && heroes && d.round() < lo => {
                Some(Pursues::Pushes {
                    to: push_off(here, hero, reach),
                    choice: (!striking).then(|| rng.below(5)),
                })
            }
            Some(walk) if walk.comes_on && levels_meet && (lo..=hi).contains(&d.round()) => {
                Some(Pursues::Strikes((!striking).then(|| rng.below(5))))
            }
            // Coming on, it follows the hero as it moves; any other walk it ends first (#387).
            Some(walk) if walk.comes_on && (walk.target - hero).length() > BAND => {
                Some(Pursues::ComesOn {
                    runs: walk.runs,
                    within,
                })
            }
            // Stepping back, it is steered by the hero alone at each tick (the sub-state 2 of a
            // creature that moves, `0x4E4540`–`0x4E46BB`), its distance a whole number rounded to
            // the nearest: the hero on its level, in the band it strikes at once, and nearer it is
            // steered to its own place mirrored about the hero's; beyond the band, or the hero on
            // another level, it comes on.
            Some(walk) if stepped && (d.round() > hi || !levels_meet) => Some(Pursues::ComesOn {
                runs: walk.runs,
                within,
            }),
            Some(_) if stepped && d.round() >= lo => {
                Some(Pursues::Strikes((!striking).then(|| rng.below(5))))
            }
            Some(_) if stepped => Some(self.mirrored(here, hero)),
            // Any other walk runs on, of its sub-state 6 or its flight, and it decides after its
            // end ([`Self::walk_goes_on`], #4361); a come-on's end leaves it in the sub-state 2.
            Some(walk) => {
                self.stepped = stepped;
                self.walks_on = !walk.comes_on;
                None
            }
            // Its target on another level it does not strike, in its band or not: it comes on,
            // its way taking the door (`0x4E1DE8`–`0x4E1E12`, #3852), and not mirrored about its
            // target as the original's (docs/decisions/fight.md, "A target on another floor is
            // come at on its floor").
            None if d > hi || !levels_meet => Some(Pursues::ComesOn {
                runs: self.comes_on_runs(rng),
                within,
            }),
            None if d < lo && !heroes => {
                self.stepped = true;
                Some(Pursues::StepsBack(step_off(here, hero, reach, rng)))
            }
            None => Some(Pursues::Strikes((!striking).then(|| rng.below(5)))),
        }
    }

    /// Moving nearer than its band to the hero at `hero`, it is steered to its own place `here`
    /// mirrored about the hero's, as far again (twice its place less the target's), staying in
    /// the sub-state 2, and counts a tick of the mirror's (`+0x12B`, `0x4E4677`–`0x4E46BB`).
    fn mirrored(&mut self, here: Spot, hero: Spot) -> Pursues {
        self.stepped = true;
        self.mirrors = self.mirrors.wrapping_add(1);
        Pursues::StepsBack(here + (here - hero))
    }

    /// Whether it comes on at a run (#2489): where `rand() % 11` is above [`RUNS_ABOVE`] as it
    /// decides (`0x4E13C4`–`0x4E13E3`), and a type not of class 5 in two cases of three more as it
    /// sets out (`0x4E2102`–`0x4E215B`), a walk in some 4 of 33.
    pub fn comes_on_runs(&self, rng: &mut impl Dice) -> bool {
        rng.below(11) > RUNS_ABOVE || (self.class != 5 && rng.below(3) != 0)
    }

    /// Whether a caster walks to its band at a run, its target `d` from it (`0x4E1C80`–`0x4E1CB3`,
    /// #2489): nearer than [`casts::BAND_NEAR`] a type not of class 5 always, whatever its roll,
    /// farther as it comes on ([`Self::comes_on_runs`]).
    pub fn keeps_band_runs(&self, d: f32, rng: &mut impl Dice) -> bool {
        if d < casts::BAND_NEAR {
            if self.class == 5 {
                return false;
            }
            // The walk's end draws its roll of the run where it runs already
            // (`0x4E2119`–`0x4E215B`).
            rng.below(3);
            true
        } else {
            self.comes_on_runs(rng)
        }
    }

    /// Whether it steps back from too near at a run (the step back `0x4E1E22`–`0x4E1F57`, #2489):
    /// as it comes on ([`Self::comes_on_runs`]), the step back writing no gait of its own over its
    /// decision's roll before the upgrade of every move (`0x4E2102`, #4421).
    pub fn steps_back_runs(&self, rng: &mut impl Dice) -> bool {
        self.comes_on_runs(rng)
    }

    /// The leash (`0x4E4023`–`0x4E419C`, read whole for #2489): fighting in melee, not at range
    /// (the AI's state 4 alone), the hero or the hero's follower `d` from it, of the level
    /// `level`, at its full health `health`, of no master (`masterless`, `+0x251` 0 or below) and
    /// not of class 1, with its target farther than 533 and its home in another sector than its
    /// own (`home_elsewhere`), it leaves
    /// the fight and walks home where it stands more than 3 levels above its target and farther
    /// than 2,500 from home, or farther than 5,000 from home; whether it does. So the start's
    /// outlaws, of the hero's level, never go home in melee. Which targets hold it is the
    /// caller's to ask.
    pub fn leash(
        &mut self,
        here: Spot,
        (d, level): (f32, u32),
        (home_elsewhere, masterless): (bool, bool),
        health: Option<(u32, u32)>,
    ) -> bool {
        let from_home = (here - self.home).length();
        let goes = self.fighting
            && !self.ranged
            && health.is_some_and(|(current, most)| current >= most)
            && masterless
            && self.class != HEROES
            && d > LEASH_BEYOND
            && home_elsewhere
            && ((self.level > level + LEASH_LEVELS && from_home > LEASH) || from_home > LEASH_FAR);
        if goes {
            self.leaves_fight();
        }
        goes
    }

    /// A riding black rider's charge's next step from `here` at the hero at `hero`, moving or not,
    /// of the reach `reach` (the melee's sub-states 11 and 12, #2288): deciding, standing, it
    /// charges in one case of eleven; running at the hero while farther than the reach less 15,
    /// for 20 updates at most; then it strikes in passing and rides 400 beyond along its heading
    /// turned ±30° by a coin; within 300 of the hero it rides on while it moves and takes another
    /// leg as it stops, 10 at most; from 300 it charges again in one case of three, with the
    /// effect 24, else decides. The hornet hunter charges so by its special, in one decision of
    /// three whatever it does, and without the effect (`0x4DB7B6`, #2562). None where it decides
    /// as any other.
    fn charges(
        &mut self,
        (here, hero): (Spot, Spot),
        moving: bool,
        reach: f32,
        rng: &mut impl Dice,
    ) -> Option<Pursues> {
        let d = (hero - here).length();
        let turn = |rng: &mut dyn FnMut() -> u32| {
            if rng() == 0 {
                CHARGE_TURN
            } else {
                -CHARGE_TURN
            }
        };
        match self.charge {
            // In its decision, as a strike would start; the hornet hunter by its special, in one
            // decision of three whatever it does (`0x4DB7B6`).
            Charge::None => {
                let enters = if self.creature == casts::HUNTER {
                    rng.below(HUNTER_CHARGES_ONE_IN) == HUNTER_CHARGES_ONE_IN - 1
                } else {
                    !moving && rng.below(CHARGES_ONE_IN) == CHARGES_ONE_IN - 1
                };
                if !enters {
                    return None;
                }
                self.charge = Charge::Run(0);
                Some(Pursues::Charges {
                    to: hero,
                    again: false,
                })
            }
            Charge::Run(updates) if d > reach - CHARGE_SHORT && updates < CHARGE_UPDATES => {
                self.charge = Charge::Run(updates + 1);
                Some(Pursues::Charges {
                    to: hero,
                    again: false,
                })
            }
            Charge::Run(_) => {
                self.charge = Charge::Away(1);
                let heading = (hero - here).unit();
                let turned = turn(&mut || rng.below(2));
                Some(Pursues::Passes {
                    to: hero + (heading * CHARGE_AWAY).turned(turned),
                })
            }
            Charge::Away(_) if moving && d < CHARGE_LEAVES => None,
            Charge::Away(legs) if d < CHARGE_LEAVES => {
                if legs >= CHARGE_LEGS {
                    self.charge_ends();
                    return None;
                }
                self.charge = Charge::Away(legs + 1);
                let heading = (here - hero).unit();
                let turned = turn(&mut || rng.below(2));
                Some(Pursues::RidesAway {
                    to: here + (heading * CHARGE_AWAY).turned(turned),
                })
            }
            Charge::Away(_) => {
                if rng.below(3) == 2 {
                    self.charge = Charge::Run(0);
                    // The effect 24 the mark 10's alone, a riding black rider's (`0x4E33B5`).
                    return Some(Pursues::Charges {
                        to: hero,
                        again: self.rides,
                    });
                }
                self.charge_ends();
                None
            }
        }
    }

    /// Its charge over: its counts, which the original keeps in the step's counter `+0x12B`, end
    /// at 0 (`0x4E2EF9`, `0x4E2F01`, `0x4E3337`, `0x4E3349`, `0x4E337E`).
    fn charge_ends(&mut self) {
        self.charge = Charge::None;
        self.mirrors = 0;
    }

    /// What a creature fighting in melee does that comes on at the hero at `hero` with no
    /// straight line to it, in the band's sub-state, `standing` or not: it asks one way to the
    /// hero's own place (`reaches`, `0x4F7710` at `0x4E48F1`) and comes on along one, standing its
    /// counters cleared ([`Self::cast_ends`], `0x4E4921`); else it
    /// leaves the fight (`0x4E4940`), as the door search there finds no door or one that the
    /// melee drops as no creature (`0x4E4931`; docs/re/fight.md, "Melee: the AI's state 4").
    pub fn blocked(
        &mut self,
        hero: Spot,
        standing: bool,
        reaches: impl FnOnce(Spot) -> bool,
    ) -> Blocked {
        if reaches(hero) {
            // Standing, a way found takes the melee's sub-state 0, which clears the step's
            // counters (`0x4E4921`); the game asks it at a moving creature's re-steer too.
            if standing {
                self.cast_ends();
            }
            return Blocked::ComesOn;
        }
        self.leaves_fight();
        Blocked::GivesUp
    }

    /// What a creature with a ranged weapon that fights the hero does next, by what it sees and
    /// whether it has a line of sight to the hero with the flyer's flag (`clear`), as `0x4DBFC0`
    /// keeps it 300 to 800
    /// from the hero: while its shot plays it waits; deciding, it shoots from 250 to 650, else
    /// makes the far art that a dryad's specials ordered before ([`Self::orders_far_art`], #4930),
    /// else it orders nothing in that tick, a walk going on, and moves to its band from the next (docs/re/
    /// fight.md, "The tick between the decision and the move", #4306); moving, it gives up farther
    /// than 2,000; nearer than 300, up to ten times
    /// since it last decided and not fled, it backs off once it stands, as far again from the
    /// hero, at a walk backwards in one case of two, else at a run (a walk for one of class 5); farther than
    /// 800 it comes on, after the hero as it moves, stopping within 450; between, without that
    /// line, it goes round once it stands to its place turned about the hero by −30° to +30°,
    /// stopping within 25; else it shoots, whether it walks or not. A shot is one of its attack's
    /// clips (one of five) at its chain's factor (`+0x210`, [`Chain`]), which only a call to fight
    /// that reaches it mid-shot raises and its melee sets back, and it decides again after it: a
    /// shot ends in the AI's state 0, from which the idle handler takes the creature into the
    /// state 8 again only for a target within 800 in its line of sight (`0x542B20`), so that it
    /// leaves the fight for one gone farther or out of its line, and takes its idle action again
    /// (#972). A player's follower keeps fighting (docs/decisions/fight.md, "A player's follower
    /// keeps the archers' band"). A rider
    /// decides as any archer; moving, it gives up farther than 2,000, shoots nearer than 800
    /// whatever its walk and its line, and comes on at a run beyond, its horse standing between
    /// its shots (docs/re/fight.md, "A rider at range", #4310). One of the heroes' class decides
    /// as any archer, and then shoots wherever it and its target stand (#4403).
    ///
    /// It goes to melee (`0x4D4B70`, [`melee_switch`]) when the hero attacks it (`targeted`) from
    /// within 1.5 times the reach, in one case of two, as it decides not to shoot and as it would
    /// back off standing, unless it is a player's follower (`hired`, #4309): its bow put away, a sword, a dagger, a bastard sword or a mace in its
    /// right hand, and, by its type, the bit by which it takes a bow again
    /// ([`Self::pursue`]). Before all that, one of class 5 within 150 of the hero goes to melee in
    /// one case of four with its bow put away and no other weapon, unless its mark (`+0x25F`,
    /// [`Self::mark`]) is 10, the black rider's, who keeps his bow on foot too.
    fn at_range(
        &mut self,
        sight: &Pursuit,
        mut clear: impl FnMut() -> bool,
        rng: &mut impl Dice,
    ) -> Option<Pursues> {
        let Pursuit {
            here,
            hero,
            walk,
            striking,
            targeted,
            hero_size,
            hired,
            ..
        } = *sight;
        let within = SWITCHES_WITHIN * reach_f32(self.size(), hero_size);
        // A player's follower goes to no melee from its bow (`0x4D4BFC`–`0x4D4C06`, #4309).
        let targeted = targeted && !hired;
        // The shot's action plays while its AI is idle (the AI's state 0, `0x4DC9A3`).
        if striking {
            return None;
        }
        let d = (hero - here).length();
        if d < DROPS_BOW_WITHIN
            && self.class == 5
            && self.mark() != KEEPS_BOW_MARK
            && rng.below(4) == 0
        {
            return Some(self.goes_to_melee(None));
        }
        if self.deciding {
            // The state 8's decision clears the step's counters, its back-offs' among them
            // (`0x4DC4B5`–`0x4DC4C3`).
            self.comes = 0;
            self.mirrors = 0;
            if std::mem::take(&mut self.shot) && !hired && !(d < ATTACKS_WITHIN && clear()) {
                self.leaves_fight();
                return Some(Pursues::GivesUp);
            }
            self.decided = true;
            // A dryad's specials before the band's test (`0x4DC465`): its far art, which gives
            // way to the band's plain shot in the same update, and outside the band is made
            // from where it stands, its bow's shot (`0x4D88EA`–`0x4D8976`, `0x4DCB31`;
            // docs/re/fight.md, "The shots' chain").
            let art = self
                .orders_far_art(d, hero_size)
                .then(|| dryads_far_art(rng))
                .flatten();
            if (SHOOTS.0..=SHOOTS.1).contains(&d) {
                return Some(self.shoot(rng));
            }
            if let Some(art) = art {
                // Its art's end leaves it idle, as a shot's does.
                self.shot = true;
                return Some(self.ordered_art(art));
            }
            if let Some(switch) = self.switches(d, targeted, within, rng) {
                return Some(switch);
            }
            // Else it takes the sub-state 1 and orders nothing in that update: its move, or its
            // shot beyond 650, comes at its next, a walk going on meanwhile (`0x4DCB31`, #4306).
            self.deciding = false;
            return None;
        }
        // One of the heroes' class shoots from wherever it stands, walking or not, wherever its
        // target stands, with no give-up, no rider's test and no move (`0x4DC5FC`–`0x4DC627`,
        // #4403); a target of no object, the original's other case, no creature of the game takes.
        if self.class == HEROES_CLASS {
            return Some(self.shoot(rng));
        }
        if d > GIVES_UP {
            self.leaves_fight();
            return Some(Pursues::GivesUp);
        }
        // A rider shoots nearer than 800 at once, its shot cutting a walk, whatever its line: it
        // never backs off nor goes round (`0x4DC693`–`0x4DC698`, #4310).
        if self.rides && d < RIDER_SHOOTS {
            return Some(self.shoot(rng));
        }
        if d < KEEPS.0 && !self.fled && self.mirrors < BACKS_OFF {
            if walk.is_some() {
                return None;
            }
            if let Some(switch) = self.switches(d, targeted, within, rng) {
                return Some(switch);
            }
            self.mirrors += 1;
            let (runs, backwards) = backs_off_how(rng.below(2), self.class);
            self.runs_at_range = runs;
            return Some(Pursues::BacksOff {
                to: here + (here - hero),
                runs: self.runs_at_range,
                backwards,
            });
        }
        if d > KEEPS.1 {
            return match walk {
                Some(walk) if walk.comes_on && (walk.target - hero).length() <= BAND => None,
                // A rider's horse runs (`0x4F4C4D`).
                _ => Some(Pursues::ComesOn {
                    runs: self.runs_at_range || self.rides,
                    within: COMES_WITHIN,
                }),
            };
        }
        if d >= KEEPS.0 && !clear() {
            if walk.is_some() {
                return None;
            }
            let turn = f32::from(u16::try_from(rng.below(2 * GOES_ROUND + 1)).ok()?)
                - f32::from(u16::try_from(GOES_ROUND).ok()?);
            return Some(Pursues::GoesRound {
                to: hero + (here - hero).turned(turn),
                runs: self.runs_at_range,
                within: GOES_ROUND_WITHIN,
            });
        }
        Some(self.shoot(rng))
    }

    /// Whether its last pursuit made a decision at range, the state 8's sub-state 0
    /// (`0x4DBFC0`), before it read its band: the decision at which the original levels a boss or
    /// a champion still unfought by the local hero, whatever its target (`0x4DC48F`, `0x4DC4AC`;
    /// docs/re/fight.md, "Bosses and champions"). Taken, so that it tells each decision once.
    pub fn decided_at_range(&mut self) -> bool {
        std::mem::take(&mut self.decided)
    }

    /// Whether its specials at its decision at range, `d` from its target of the size
    /// `hero_size`, may order a far art: a dryad of the mark `0x20E`, its mark not set to 0,
    /// its target no nearer than twice their reach (`0x4D8657`, `0x4D88EA`).
    fn orders_far_art(&self, d: f32, hero_size: u32) -> bool {
        casts::own_mark(self.creature) == Some(casts::OwnMark::Dryad)
            && self.phase != Some(0)
            && self.mark() != casts::DRYAD_LANDED
            && d.floor() >= 2.0 * reach_f32(self.size(), hero_size).floor()
    }

    /// A shot (the action 5, `0x4DCB80`): the choice of its attack's clip and the factor of its
    /// speed by its chain; it decides again after it.
    fn shoot(&mut self, rng: &mut impl Dice) -> Pursues {
        self.deciding = true;
        self.shot = true;
        self.mirrors = 0;
        Pursues::Shoots {
            choice: rng.below(5),
            chain: self.shots.factor,
        }
    }

    /// Whether an archer `d` from the hero goes to melee (`0x4D4B70`): the hero attacking it
    /// (`targeted`) from within 1.5 times the reach (`within`), by [`melee_switch`]. The
    /// original's other conditions, its id above 16 and its `+0x1F0` not 12, hold for every
    /// creature of the game; a player's follower it refuses, for which [`Self::at_range`] gives
    /// no `targeted` (#4309).
    fn switches(
        &mut self,
        d: f32,
        targeted: bool,
        within: f32,
        rng: &mut impl Dice,
    ) -> Option<Pursues> {
        if !targeted || d > within {
            return None;
        }
        let (weapon, takes_bow) = melee_switch(self.creature, self.class, &mut |n| rng.below(n))?;
        self.takes_bow = takes_bow;
        Some(self.goes_to_melee(Some(weapon)))
    }

    /// It puts its bow away and fights in melee (the AI's state 4, deciding), with `weapon` in its
    /// right hand if it takes one: its melee decides at its next update and walks or strikes at
    /// the one after (`0x4D4B70`; docs/re/fight.md, "The decision's tick", #4308), through
    /// [`Self::takes_up`] from the next tick's, the switch coming in this tick's [`Self::pursue`].
    fn goes_to_melee(&mut self, weapon: Option<u32>) -> Pursues {
        self.ranged = false;
        self.taking_up = DECIDES_IN - 1;
        self.armed = weapon.is_some();
        self.deciding = true;
        self.placing = None;
        self.stepped = false;
        // The state 8's decision clears the step's counters (`0x4DC4B5`–`0x4DC4C3`).
        self.comes = 0;
        self.mirrors = 0;
        Pursues::ToMelee(weapon)
    }

    /// It takes a bow again (`0x4D4A80`), a landed dryad too (#2566): `BOW_LONG` or `BOW_SHORT`
    /// by one coin ([`bow`], #4400) in its left hand, its right hand emptied, the bit cleared, and
    /// it fights at range (the AI's state 8, deciding).
    fn takes_a_bow(&mut self, rng: &mut impl Dice) -> Pursues {
        self.takes_bow = false;
        self.ranged = true;
        self.armed = true;
        self.deciding = true;
        self.mid_strike_4 = false;
        self.placing = None;
        self.stepped = false;
        Pursues::TakesBow(bow(&mut |n| rng.below(n)))
    }

    /// Whether it went to melee from its bow and takes one again ([`Self::pursue`]).
    pub fn takes_bow(&self) -> bool {
        self.takes_bow
    }

    /// Where it parts to at this tick of the world, standing at `here`, given [`Parting`]
    /// (`0x544890`, `0x54FCB0`, `0x5454E5`–`0x545B2A`): unless it stays (`CreateNPC`'s tag `0x74`),
    /// has a dialogue, is a trader, fights, holds `+0x200` bit `0x10` (deaf or casting/making), is
    /// ridden, is the black horse ([`BLACK_HORSE`]), is one of the prince's guards
    /// ([`casts::PRINCES_GUARDS_MARK`]), or the local hero is in the AI's state 1 or 10 (going to a
    /// target or talking), in one tick of 6, to a point by [`parting`]. The parting wakes it: the
    /// AI's sub-state 1 written with its walk (`0x545CD2`–`0x545D0D`), it takes its awake part at
    /// its next tick as at any wake, its timer's count kept. A type that flies takes its flight to
    /// part where it stands `on_ground`, on no building's floor (`0x545D36`, #2569). A script's
    /// hold keeps none from parting (docs/decisions/ai.md, "A script's hold keeps none from
    /// parting").
    pub fn parts(&mut self, here: Spot, around: Parting, rng: &mut impl Dice) -> Option<Spot> {
        let to = (around.crowded
            && self.flags & STAYS == 0
            && !self.dialogue
            && !self.trader
            && !self.fighting
            && !self.deaf
            && !around.busy
            && !around.ridden
            && self.creature != BLACK_HORSE
            && self.mark() != casts::PRINCES_GUARDS_MARK
            && !around.hero_busy
            && rng.below(PARTS) == 0)
            .then(|| parting(self.home, here, rng));
        if to.is_some() {
            self.awake = true;
            if self.flies && around.on_ground {
                self.flying = true;
            }
        }
        to
    }

    /// How near `other` makes it flee or step away, if at all (`0x4EF150`, #1364): a wild animal
    /// flees one within 300 and a farm animal steps away from one within 200, either from one
    /// that attacks within 800; one that attacks nothing is feared by neither where it is an
    /// animal itself, nor by a farm animal where it is a townsperson (its flag 8).
    pub fn fears(&self, other: &Fearsome) -> Option<f32> {
        let wild = self.flags & (WILD | WILD_TOO) != 0;
        let farm = !wild && self.flags & (FARM | FARM_LOOSE) != 0;
        if !(wild || farm) {
            return None;
        }
        if !other.attacks && (other.animal || (farm && other.flags & TOWNSFOLK != 0)) {
            return None;
        }
        Some(match (other.attacks, wild) {
            (true, _) => FLEE_ATTACKER,
            (false, true) => FLEE,
            (false, false) => SHY,
        })
    }

    /// The nearest that it fears at `here` among `others`, each within its distance
    /// ([`Self::fears`]), as the behaviour walks its sector's creatures (`0x4EF150`): where it
    /// stands.
    pub fn nearest_feared(
        &self,
        here: Spot,
        others: impl IntoIterator<Item = Fearsome>,
    ) -> Option<Spot> {
        others
            .into_iter()
            .filter_map(|other| {
                let distance = (other.at - here).length();
                let within = self.fears(&other)?;
                (distance < within).then_some((distance, other))
            })
            .min_by(|(a, _), (b, _)| a.total_cmp(b))
            .map(|(_, other)| other.at)
    }

    /// What it does at this tick of the world by its behaviour, awake at `here`, `crowded` or
    /// not, walking to `walking` or standing, the nearest it fears at `fear` (`behaviour`): an
    /// animal strolls in one tick of 101 ([`STROLLS`]), or at once where another shares its cell,
    /// and a guard at the same chance; a wild animal flees whatever its fearer wears, the
    /// effect 855's and set 41's terror being a swooping flyer's (docs/re/ai.md, "The flyers",
    /// #3596). An animal of a type that flies ([`Self::flies`]), on the ground outside a
    /// dungeon (`outdoors`: `+0x24` 0, not a sector of `0x63D180`), takes off ([`Self::flying`])
    /// on a stroll and on its way home, a wild one on its flight from one nearer than 200, which
    /// then carries it farther ([`take_off`]), a farm one on its step away from one nearer than
    /// 231 (`0x4EF150`); fleeing from one farther, it walks
    /// ([`Self::gait`]).
    pub fn behaves(
        &mut self,
        here: Spot,
        fear: Option<Spot>,
        (crowded, walking, outdoors): (bool, Option<Spot>, bool),
        rng: &mut impl Dice,
    ) -> Option<(Spot, Why)> {
        // One that stays where it is made takes no behaviour (`0x4EE030`).
        if still(self.creature) {
            return None;
        }
        let strolls = rng.below(STROLLS) == 0 || (crowded && self.is_animal());
        let mut chosen = behaviour(self, here, fear, (strolls, walking), rng);
        // The animals' doings as they decide standing (`0x4F092A`, `0x4F0A5C`, `0x4F0457`,
        // `0x4F054C`, `0x4F058F`; #3424): a farm animal's step away and stroll, a wild one's
        // flight, its walk back or its stroll, and the wild one's 0 where it does none.
        if walking.is_none() {
            let why = chosen.map(|(_, why)| why);
            if self.flags & WILDS != 0 {
                self.activity = match why {
                    Some(Why::Flees) => activity::FLEES,
                    Some(Why::GoesBack | Why::Strolls) => activity::WILD_WALKS,
                    _ => activity::NONE,
                };
            } else if self.flags & FARMS != 0 {
                match why {
                    Some(Why::StepsAway) => self.activity = activity::STEPS_AWAY,
                    Some(Why::Strolls) => self.activity = activity::FARM_STROLLS,
                    _ => {}
                }
            }
        }
        if self.flies
            && outdoors
            && self.is_animal()
            && let Some((to, why)) = chosen.as_mut()
        {
            let near = |within| fear.filter(|&at| (here - at).length() < within);
            match *why {
                Why::Flees => {
                    if let Some(fear) = near(TAKES_OFF_WILD) {
                        *to = take_off(here, fear, rng);
                        self.flying = true;
                    }
                }
                Why::StepsAway => self.flying |= near(TAKES_OFF_FARM).is_some(),
                Why::Strolls | Why::GoesBack => self.flying = true,
                _ => {}
            }
        }
        chosen
    }

    /// The gait of the walk it takes for `why` by its behaviour, `outdoors` as for
    /// [`Self::behaves`]: aloft, it flies, at [`FLIES_AT`] by its pace (`0x4F75F0`); else a
    /// flight from what it fears goes at a run, but a flyer's on the ground outside a dungeon at a
    /// walk (`0x4F039B`), and the rest at a walk (`0x4EF150`).
    pub fn gait(&self, why: Why, outdoors: bool) -> Gait {
        if self.flying {
            Gait::Flies
        } else if why == Why::Flees && !(self.flies && outdoors) {
            Gait::Runs
        } else {
            Gait::Walks
        }
    }

    /// Where it steps aside to, walking at `here` under an order of its own (its AI's state and
    /// its action other than 0, which the caller tells), at the hero's look from `hero`, the
    /// hero's AI in its state 0 (`0x547070`): not hostile and within 91 of the hero, to the first
    /// of 10 points within 200 of itself that it `reaches`, where the original's look finds the
    /// point and stops the creature (docs/decisions/ai.md, "Creature walking by the standing hero
    /// steps aside").
    pub fn steps_aside(
        &self,
        here: Spot,
        hero: Spot,
        rng: &mut impl Dice,
        mut reaches: impl FnMut(Spot) -> bool,
    ) -> Option<Spot> {
        if self.hostile() || (here - hero).length().round() >= ASIDE_WITHIN {
            return None;
        }
        (0..ASIDE_TRIES)
            .map(|_| about(here, ASIDE, rng))
            .find(|&to| reaches(to))
    }

    /// Whether it stands where it was made (the flags `0x800` and `0x1000`, `CreateNPC`'s tags
    /// `0x43` and `0x44`), whose doing is its standing ([`activity::STANDS`], `0x4F46C9`).
    pub fn stands_by_flags(&self) -> bool {
        self.flags & STANDING != 0
    }

    /// What a townsperson that talks at a meeting shows (`0x4FC618`, `0x4FC646`): its talk, or in
    /// one case of two a topic of seven by `rand() % 7`.
    pub fn talks_of(&self, rng: &mut impl Dice) -> u16 {
        if rng.below(2) == 0 {
            activity::TOPICS + u16::try_from(rng.below(7)).unwrap_or(0)
        } else {
            activity::TALKS
        }
    }

    /// Whether it turns to the partner it meets and talks: an adult, in one case of two.
    pub fn talks_at_meeting(&self, rng: &mut impl Dice) -> bool {
        !self.is_child() && rng.below(2) == 0
    }

    /// Whether, talking at a meeting, it plays its attack's clip in place of its talk
    /// (`0x4FC490`, #2251; **hypothesis** for its sense: a slap): a woman ([`Self::woman`]), in
    /// one case of 11, its partner farther than 100 and nearer than 140 (`distance`).
    pub fn slaps(&self, distance: f32, rng: &mut impl Dice) -> bool {
        self.woman && rng.below(11) == 0 && distance > SLAPS_FROM && distance < SLAPS_TO
    }

    /// A juggler's instrument, if its hands are empty, at random (`0x4F29E2`), and whether it
    /// plays on and on: one of the flag `0x10000000`.
    pub fn juggles(&self, rng: &mut impl Dice) -> (usize, bool) {
        let instrument = usize::try_from(rng.below(4)).unwrap_or(0);
        (instrument, self.flags & JUGGLER != 0)
    }
}

/// The types whose category the items' loader sets to `0x20` as it reads `items.pak`, which holds
/// 3 for them (`0x42998D` to `0x4299A5`): the waters' crab and the three fish, `fisc_03.grn`'s
/// 166 among them, which the waters never make (`crate::spawning::CRAB`, `crate::spawning::FISH`).
const STILL: std::ops::RangeInclusive<u32> = 163..=166;

/// Whether a creature of the type `creature` stays where it is made (#967): one of the category
/// `0x20` ([`STILL`]) takes no behaviour, its AI's state 2 putting it back to idle (`0x4EE030`),
/// and its moving action stops as it starts, whoever orders the walk (`0x4F4770` at `0x4F47DA`).
pub fn still(creature: u32) -> bool {
    STILL.contains(&creature)
}

/// The flags the creature maker (`0x480D40`) gives a peaceful creature of type `creature` made
/// without flags, as a sector's fill makes them: the wild animals' to the wolves, the crows, the
/// bats, the first rabbit, the deer, the bears, the bulls and the wild boars; the farm animals'
/// to the pigs, the cows, the sheep, the horses and the chickens; none to the others, the two
/// other rabbits among them, which keep their constructor's critter bit alone
/// ([`crate::ways::constructed`]) and so take no behaviour. `CreateNPC` writes its own flags over
/// them (`0x4839F6`).
pub fn of_type(creature: u32) -> u32 {
    const WILD_TYPES: [u32; 25] = [
        512, 513, 514, 515, 516, 530, 531, 532, 533, 536, 537, 538, 540, 541, 543, 545, 567, 568,
        569, 570, 589, 590, 594, 595, 596,
    ];
    const FARM_TYPES: [u32; 25] = [
        520, 521, 522, 523, 524, 525, 526, 527, 528, 544, 550, 551, 552, 553, 554, 555, 556, 557,
        558, 560, 561, 562, 563, 565, 566,
    ];
    if WILD_TYPES.contains(&creature) {
        WILD
    } else if FARM_TYPES.contains(&creature) {
        FARM
    } else {
        0
    }
}

/// Runs a creature's timer (`+0x208` against its period `+0x204`, `0x5375C0`) on a tick: once
/// `clock` is above `period` the timer fires, taking periods off it while it stays above, so that
/// it keeps the remainder (none when that is above ten periods). Whether it fired.
fn fires(clock: &mut f32, period: f32) -> bool {
    if *clock <= period {
        return false;
    }
    while *clock > period {
        *clock -= period;
        if *clock > period * 10.0 {
            *clock = 0.0;
        }
    }
    true
}

/// The hero's look about, every 0.3 s (`0x547070`), its timer's.
#[derive(Clone, Copy, Debug, Default)]
pub struct Look {
    /// The time gathered toward the next look.
    clock: f32,
    /// Whether a hold of the hero held its timer back at the last tick.
    held: bool,
}

impl Look {
    /// Whether the hero looks in a tick of `dt` seconds, and if so whether it finds itself held:
    /// at the first tick that takes its timer above 0.3 s, which keeps what is above, so that the
    /// looks come 2 or 3 ticks apart (#617); none while a hold that sets its timer holds it,
    /// `held`, at whose end the timer fires anew, its look finding the hero held still
    /// (`0x531BB6`, `0x53918C` before `0x539538`; docs/re/ai.md, "Dormant and awake").
    pub fn looks(&mut self, dt: f32, held: bool) -> Option<bool> {
        if held {
            self.held = true;
            self.clock = 0.0;
            return None;
        }
        if std::mem::take(&mut self.held) {
            return Some(true);
        }
        self.clock += dt;
        fires(&mut self.clock, LOOK_EVERY).then_some(false)
    }
}

/// What a creature senses as it thinks ([`Mind::think`]): the time step in seconds; whether the
/// hero looked in this tick with the creature in the 3 × 3 sectors about it; where the creature
/// and the hero stand; whether the hero moves; whether the creature takes on the hero by the test
/// of the levels (`fight::takes_on`); whether it walks; and the creatures of its sector that it
/// may take for its foe instead of the hero, those that fight, of another side than its own,
/// alive and hostile to it (`0x54338B`); and the hero's list of hostiles but itself, each as a
/// foe and as the Underworld's pairs see it, with its own distance from the hero where it is in
/// the list, else the first's ([`underworld_foe`], #2905).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Senses<'a> {
    pub dt: f32,
    pub seen: bool,
    pub here: Spot,
    pub hero: Spot,
    pub hero_moves: bool,
    /// Whether the hero is held (`+0x200` bit `0x40000`, a knock-back's or a knock-down's hold):
    /// a take-up of it ends dormant (`0x543E93`).
    pub hero_held: bool,
    /// Whether the hero's look of this tick found it held, the first at its hold's end
    /// ([`Look::looks`]): it wakes no hostile creature then ([`passes_gate`]).
    pub looked_held: bool,
    /// Whether the hero's AI's state (`+0xFC`) was 0 at its look: the look wakes a creature not
    /// hostile only then (`0x547905`; docs/re/ai.md, "The hero's AI's state at the looks").
    pub hero_idle: bool,
    pub takes_on: bool,
    /// Whether it walks or its strike or its shot plays, its action not 0: it takes no idle
    /// action then (`0x54EAA3`–`0x54EAC5`).
    pub walking: bool,
    /// Whether its strike or its shot plays (the action 3 or 5): the hero's look wakes it not
    /// (`0x54782F`), and woken so it takes its behaviour or does nothing ([`Mind::think`]).
    pub striking: bool,
    /// Whether the local hero is no more there alive (its health `+0x4D8` 0, its AI's state 9
    /// or its action 6): a creature of bit 0 and of a behaviour loses its bit 0 at its wake
    /// ([`Mind::think`]).
    pub hero_down: bool,
    /// Whether it slides from a knockback (`+0x200` bit `0x20000`), which holds it on
    /// ([`Mind::knocked`]).
    pub sliding: bool,
    /// Whether it is in a throw's flight (`+0x14` bit `0x100000`), through which its timer counts
    /// no time ([`Mind::run_timer`]).
    pub flight: bool,
    /// The hero's size ([`size`]), of which and the creature's the reach is the mean.
    pub hero_size: u32,
    /// The living creatures of its sector hostile to it, which its look weighs
    /// ([`Mind::picks_foe`]).
    pub foes: &'a [Foe],
    pub listed: &'a [(Foe, Listed)],
    pub own: f32,
    /// Whether it is a boss (`+0x1F4` bit `0x80000`) or a champion of the mark (`+0x2B8` bit
    /// `0x40`, not of a champion's levelling alone), which a failed test of the levels spares
    /// outside a group ([`Mind::think`]).
    pub ranked: bool,
    /// Whether another member of its group fights (`0x46B370`): in the AI's state 4 or 8 with a
    /// target, or with its strike or its shot playing, whatever its place, which raises the
    /// group's alarm in its idle action's stead ([`Thought::alarm`]).
    pub fellow_fights: bool,
    /// Whether the local hero's list of followers holds one whose flags stop an idle hostile's
    /// look ([`stops_looks`]), which only those that look always take then
    /// ([`Mind::think`]).
    pub followed: bool,
    /// Whether its cell, its home's and the hero's are a settlement's, by which it leaves one
    /// ([`in_settlement`]).
    pub settled: Settled,
}

/// Whether the cells under a creature, under its home (`+0x2B9`) and under the hero bear the
/// settlement's flag (`+0x1E` bit 1, docs/02 §5.2), which `0x4D4DA0` reads.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Settled {
    /// Its own cell's.
    pub here: bool,
    /// Its home's cell's.
    pub home: bool,
    /// The hero's cell's.
    pub hero: bool,
}

/// A creature that an idle hostile creature may take for its foe ([`Senses::foes`]): where it
/// stands, whether the creature takes it on by the test of the levels, its own level against the
/// foe's (`fight::takes_on`, `0x542B20`), and its size ([`size`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foe {
    pub at: Spot,
    pub takes_on: bool,
    pub size: u32,
    /// Its type (`+0x10`), of which [`FOUGHT_WITH_NO_WAY`] is asked.
    pub creature: u32,
    /// Its side (`+0x1F0`), against the looker's.
    pub side: u8,
    /// Whether it fights: the AI's state 4 or 8 with a target, or its strike or its shot
    /// playing (the action 3 or 5), or the AI's state 6 or 11 with the action's target
    /// (`0x5434C2`–`0x543508`).
    pub fights: bool,
    /// Whether its flags hold the bit [`TAGGED`] or its sides are turned over (`+0x1F4` bits
    /// `0x50000`, `0x54349E`), which admit it to every look whatever its side, its fight and its
    /// distance against the hero's.
    pub marked: bool,
    /// Whether this entry is the hero herself, weighed in her place in the sector's list
    /// (`0x5433F2`–`0x54361A`; docs/re/ai.md, "Foes among the creatures").
    pub hero: bool,
}

/// What a creature's thought makes it do this tick ([`Mind::think`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Thought {
    /// It walks home, to this point.
    pub home: Option<Spot>,
    /// It stops where it stands, its walk ended (`0x54E6D0(1, 0)`).
    pub stops: bool,
    /// It comes at its target (the AI's state 4).
    pub attacks: bool,
    /// It raises its group's alarm (`0x46AE70`): at its target where it attacks, else standing
    /// by its idle action, which only wakes the group's idle members (`0x54EB19`).
    pub alarm: bool,
    /// Its target, the index of a creature of [`Senses::foes`], or `None` for the hero.
    pub foe: Option<usize>,
    /// The idle action's step: the point it walks to, its home for one of an `Enter` function.
    pub step: Option<Spot>,
    /// The idle action's fidget: the clip it plays once where it stands.
    pub fidget: Option<Fidget>,
    /// It goes for the door in its way that its thought found (the AI's state 1).
    pub door: bool,
}

/// The clip of an idle creature's fidget (`0x54EA30`): one of its model's `*_FUN_IDLE_*`, the
/// slot given, or its attack's, its action 4's first slot (`0x5467A0`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fidget {
    Fun(u16),
    Attack,
}

/// The first of the fidgets' slots, `*_FUN_IDLE_*`, and how many they are (180 to 192).
pub const FUN_SLOTS: u16 = 180;
pub const FUN_COUNT: u16 = 13;

/// What the idle action makes a creature do ([`idle_action`]): a step to a point, or a fidget.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Idle {
    Step(Spot),
    Fidget(Fidget),
    Alarm,
}

/// What the idle action makes a creature at `here` do (`0x54EA30`): nothing, before its rolls,
/// for a creature riding ([`Mind::rides`], its mount `+0x1EC`, `0x54EA53`), for a black horse
/// (`0x54EA61`, #4319), for one confused ([`Mind::confused`], `0x54EA6E`), for one of
/// `CreateNPC`'s tag `0x74` ([`STAYS`], `0x54EACB`) and for one that bears a name of its own
/// ([`Mind::named`], `0x54EADB`–`0x54EAE5`); its group's alarm,
/// before its rolls too, for a member of a group of which
/// another member fights (`fellow_fights`, `0x54EAEB`–`0x54EB1E`); else in one case of ten it
/// fidgets ([`fidget`]), else in one case of four it steps: within 150 along each axis, or home in
/// one case of four, for a creature of an `Init` function or the start script; its place turned
/// about the hero by −30° to +30°, for one of an `Enter` function; `None` otherwise.
fn idle_action(
    mind: &Mind,
    (here, hero): (Spot, Spot),
    fellow_fights: bool,
    rng: &mut impl Dice,
) -> Option<Idle> {
    if mind.rides
        || mind.creature == BLACK_HORSE
        || mind.confused
        || mind.flags & STAYS != 0
        || mind.named
    {
        return None;
    }
    if fellow_fights && mind.group.is_some() {
        return Some(Idle::Alarm);
    }
    if rng.below(10) == 0 {
        return Some(Idle::Fidget(fidget(mind.fun, rng)));
    }
    if rng.below(4) != 0 {
        return None;
    }
    if mind.enter {
        let degrees = f32::from(u16::try_from(rng.below(61)).ok()?) - 30.0;
        return Some(Idle::Step(hero + (here - hero).turned(degrees)));
    }
    if rng.below(4) == 0 {
        return Some(Idle::Step(mind.home));
    }
    Some(Idle::Step(about(here, STEP, rng)))
}

/// The clip of a fidget (`0x54EA30`, read 2026-11-07 for #1364): in one case of two the model's
/// `*_FUN_IDLE_*` slots that it has (`fun`, bit `i` the slot `180 + i`, `+0xF8`) are tried in
/// turn, each taken in one case of two, the first taken played; else, or where none is taken,
/// its attack's clip.
fn fidget(fun: u16, rng: &mut impl Dice) -> Fidget {
    if rng.below(2) == 0 {
        for i in 0..FUN_COUNT {
            if fun & (1 << i) != 0 && rng.below(2) != 0 {
                return Fidget::Fun(FUN_SLOTS + i);
            }
        }
    }
    Fidget::Attack
}

/// What a creature fighting the hero sees ([`Mind::pursue`]): where it and the hero stand, its
/// walk if it walks, whether it strikes, its health and its most if it has one, and where it
/// stands in the hero's list of hostiles if it is in it (`0xAD3CE0`,
/// nearest first, docs/re/motions.md, "The fight stance"): its index, 0 the nearest, and where
/// the nearest stands; and whether the hero attacks it, the creature the hero's attack's target
/// (`0x4D4B70`: the target's AI's state 4 or 8 with it as its target, or the target's strike or
/// shot at it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pursuit {
    pub here: Spot,
    pub hero: Spot,
    pub walk: Option<Walking>,
    pub striking: bool,
    pub health: Option<(u32, u32)>,
    /// Whether its target makes an art or a spell, which refuses its flight ([`flees`]).
    pub target_makes: bool,
    pub listed: Option<(usize, Spot)>,
    pub targeted: bool,
    /// The hero's size ([`size`]), of which and the creature's the reach is the mean.
    pub hero_size: u32,
    /// Whether it stands on the ground outside a dungeon (`+0x24` 0, not a sector of
    /// `0x63D180`), where a non-ghost creature with slot 179 takes wing on a wounded flight or a
    /// dodge and a flyer of the mark 2 takes its swoop by its roll (`0x63D260`).
    pub outdoors: bool,
    /// Whether its model has the flyer's slot 179 (`*_FLY_LOOP`, `0x426250`, `0x4117B0`).
    pub fly_slot: bool,
    /// Whether its `Creature.pak` flags hold the ghost bit `0x20` (`undead::GHOST_FLAG`,
    /// `0x43AD80`): a ghost never takes wing on a wounded flight or a dodge (`0x4E1336`).
    pub ghost: bool,
    /// Whether it stands on the ground (`+0x24` 0), a dungeon's too, where alone the fight's
    /// specials swoop (`0x4D74F9`–`0x4D74FE`).
    pub ground: bool,
    /// Whether its target strikes it down as it would flee wounded: the hero of set 58's six
    /// pieces ([`crate::set_bonuses::STRIKES_FLEEING`]) by the levels ([`struck_down`]).
    pub strikes_down: bool,
    /// Whether its target stands on its own level, the layer and the floor (`0x4E1DE8`–`0x4E1E12`):
    /// the melee's decision strikes it only so, and else comes on, its way through the door
    /// (docs/re/fight.md, "Across a building's levels", #3852).
    pub levels_meet: bool,
    /// Whether a straight way leads to its target tested with own id and flag 0 (terrain and
    /// triggers only, skipping creatures, `0x4D5B20`, `0x4FCC80`), which the dash's type alone
    /// asks ([`DASHER`], #4133).
    pub way: bool,
    /// Where its target is a player's hero held by a knock-back (`+0x200` bit `0x40000`), the
    /// chance in 1,000 at a tick that it stands off from it (`SleepIdleSetIdleChance`,
    /// [`crate::fight::Rules::stands_off`], #4147).
    pub held: Option<u32>,
    /// Whether it is a player's follower, its master the hero (`+0x251` from 1 to 16), the flag
    /// 4's followers, the summoned and the raised among them: its bow sends it to no melee
    /// (`0x4D4BFC`–`0x4D4C06`), and its shot ends no fight (docs/re/fight.md, "A player's
    /// follower at range", #4309).
    pub hired: bool,
    /// Whether it is a boss (`+0x1F4` bit `0x80000`), which never flees wounded ([`flees`]).
    pub boss: bool,
    /// Its target's level, against which its own weighs its dodge ([`dodges`]).
    pub target_level: u32,
    /// Its clips' factor (`+0x2C9`), its time's ([`crate::fight::time_factor`]), 1.0 where no
    /// effect 15 slows it: at [`casts::SLOWED_TO`] or below it takes no band's walk.
    pub time: f32,
}

impl Pursuit {
    /// Whether this creature takes wing on a wounded flight or a dodge (`0x4E1336`, `0x4E0E83`):
    /// on the ground outside a dungeon, its model has slot 179, and its type is no ghost.
    fn takes_wing(&self) -> bool {
        self.outdoors && self.fly_slot && !self.ghost
    }
}

/// The order of a hold at the hero, the stone or the plant cage: turned where its set 52 turns
/// it ([`casts::turned_hold`], #3437), else cast at the hero.
fn hold(spell: u16, uncaged: bool, rng: &mut impl Dice) -> Pursues {
    match casts::turned_hold(uncaged, rng) {
        Some(onto) => Pursues::HoldsTurned { spell, onto },
        None => Pursues::Casts { spell, variant: 0 },
    }
}

/// A member of a caster's group as the caster sees it: where it stands, its facing along the
/// grid, a unit, and whether its gait is a run (`+0x1F8`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Member {
    /// Where it stands.
    pub at: Spot,
    /// Its facing along the grid, a unit.
    pub facing: Spot,
    /// Whether its gait is a run.
    pub runs: bool,
}

/// What a caster sees of its group's list (the script manager's map `0xAB4490`; docs/re/ai.md,
/// "The group's list"), which Anducar's guard, the demon prince and the prince's guards read
/// (#4650, #4667, #4668).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GroupSight {
    /// Its index in its group's list, from 0, none where the list holds it not.
    pub index: Option<usize>,
    /// The members of its list, itself among them.
    pub members: usize,
    /// The list's first member where that is another, alive or not.
    pub first: Option<Member>,
    /// Its list's members within [`casts::PRINCE_CALLS`] of it that live and are hostile to the
    /// hero, itself among them.
    pub near: u32,
}

/// What a caster's decision asks of its group's list ([`Mind::takes_call`]), which the game
/// carries out once the tick's decisions are made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    /// The demon prince's event `0x100` at the local hero to each member within
    /// [`casts::PRINCE_CALLS`] of it that lives, is hostile to the hero and fights nothing
    /// (`0x4D8385`–`0x4D8656`).
    Members,
    /// Anducar's guard's third roll: the mark of each member of its list, its own among them,
    /// set to 0 ([`Mind::unmark`], `0x4DB1AB`–`0x4DB24C`).
    Unmarks,
}

/// What a caster sees beyond its [`Pursuit`] ([`Mind::cast`], #1852).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CastSight {
    /// The real clock's seconds, which a caster's deadline counts (`0x6413E0`).
    pub now: f64,
    /// Whether its target is the hero, its target's level (the hero's, or its foe's) and whether
    /// the hero is held already.
    pub at_hero: bool,
    pub target_level: u32,
    pub held: bool,
    /// Whether its target answers the query `0x4F` (set 52's six pieces), by which a hold at it
    /// may be turned ([`casts::turned_hold`], #3437).
    pub uncaged: bool,
    /// Whether it is a boss or a champion.
    pub elite: bool,
    /// The hero's hostiles of the marks 8 and `0x200` fighting hand to hand (`0x4D4670`).
    pub hostiles: u32,
    /// Whether the hero has more than one hostile, and whether it is the nearest of them.
    pub crowded: bool,
    pub nearest: bool,
    /// A magician's: its script's spell (`+0x2B6`, the tag `0x67`; 0 for none), and whether the
    /// hero's health is under a third of its most.
    pub scripted: u16,
    pub hero_low: bool,
    /// The living creatures that its summons made (its list `+0x39C`; **hypothesis**: those that
    /// a creature's summon makes, which it does not hire), by which a summon becomes another.
    pub followers: u32,
    /// A magician's friends, near enough ([`casts::friend_near`]): whether one is wounded
    /// ([`casts::wounded`]), and whether one fights.
    pub friends: (bool, bool),
    /// Its id, of which a hornet's flank and the queen's circle take its parity and its low bits
    /// (the original's object manager's; the game's stand-in its home cell's coordinates' sum,
    /// docs/decisions/ai.md, "The guards' torches").
    pub id: u32,
    /// The other hornets of the mark `0x20F` in the hero's list of hostiles: how many, and whether
    /// one strikes (its action 3, 5 or 10, `0x4D8A4A`); and whether another hornet of the three
    /// lives there ([`casts::HORNETS`], `0x4DABB0`).
    pub hornets: (u32, bool),
    pub hornet_lives: bool,
    /// Whether its target holds a ranged weapon in a hand (`0x54A2A0`) or is the Mage (the type 3),
    /// by which a creature of the mark 4 takes its special in the third decision too
    /// ([`casts::mark_4_special`], #3263).
    pub ranged_target: bool,
    /// How many the hero's list of hostiles holds (`0xAD3BC8`), which a boss's keep-back weighs
    /// ([`Mind::keeps_back`]).
    pub listed: u32,
    /// The game's difficulty, which the specials' rolls take ([`casts::special_passes`]).
    pub difficulty: Difficulty,
    /// Whether another Fetzer (202, 344) of the hero's list fights the hero, which a Fetzer's
    /// choice of its phase weighs with whether its own target fights it ([`Pursuit::targeted`],
    /// `0x4D9A62`, #2568).
    pub fetzer: bool,
    /// A brain-footer's strength against the hero by the levels ([`casts::stare_strength`]),
    /// none where it is too weak to stare (#2567).
    pub stare: Option<f32>,
    /// The size of the second of the other members of its group that strike (their action 3 or
    /// their art's), none where fewer strike (`0x4D8E3F`, #2565).
    pub group_strike: Option<u32>,
    /// The place and the size of the second of the other members of its group whose action is
    /// the strike (3), none where fewer strike (`0x4DB4B7`–`0x4DB65A`, #4666).
    pub striker: Option<(Spot, u32)>,
    /// Whether the walk of its group's list for `0x400` (`0x4DB4B7`) meets a member not striking
    /// (action other than 3), at which a medium spider turns its mark back to 4 (`0x4DB55C`).
    pub group_non_striker: bool,
    /// Whether its right hand holds an item (slot 13, `0x4EB870(13)`), which a minimummy throws
    /// (#2575).
    pub armed: bool,
    /// A dryad's point to leap to near its target, of the search a decision makes
    /// ([`casts::leap_point`], #2566), none where none fits or it is no dryad of `0x20E` near.
    pub leap: Option<Spot>,
    /// Its group's list as it sees it.
    pub group: GroupSight,
    /// Whether its target is a creature that follows the local hero (`+0x251`), not the hero.
    pub target_led: bool,
    /// Whether its target fights nothing (`0x4EB890` of 0).
    pub target_idle: bool,
}

/// What the world tells [`Mind::parts`] about a standing creature (`0x5454E5`–`0x545B2A`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Parting {
    /// Whether its cell is crowded (`0x54FCB0`).
    pub crowded: bool,
    /// Whether it stands on the ground, on no building's floor (`0x545D36`).
    pub on_ground: bool,
    /// Whether another creature rides it (`+0x1EC` not 0).
    pub ridden: bool,
    /// Whether it holds `+0x200` bit `0x10` in the world (casting or making an art that bars walks).
    pub busy: bool,
    /// Whether the local hero is in the AI's state 1 (going to a target) or 10 (talking).
    pub hero_busy: bool,
}

/// A hornet's flank (`0x4D89F2`, #2562): the point `50·((id & 3) + 8)` from the hero at `hero`
/// along the line from the hero to the hornet at `here`, turned 45° one way for an odd `id` and
/// the other way for an even one.
fn flank(here: Spot, hero: Spot, id: u32) -> Spot {
    let steps = u8::try_from(id % 4 + casts::FLANK_STEPS).unwrap_or(u8::MAX);
    let r = casts::FLANK_STEP * f32::from(steps);
    let turn = if id % 2 == 1 {
        casts::FLANK_TURN
    } else {
        -casts::FLANK_TURN
    };
    hero + ((here - hero).unit() * r).turned(turn)
}

/// The queen's circle (`0x4DAB44`, #2562): the point [`casts::QUEEN_CIRCLE`] from the hero at
/// `hero` at the queen's own angle from it turned by [`casts::QUEEN_TURN`] rad, one way for an odd
/// `id` and the other way for an even one.
fn circle(here: Spot, hero: Spot, id: u32) -> Spot {
    let turn = casts::QUEEN_TURN.to_degrees();
    let turn = if id % 2 == 1 { turn } else { -turn };
    hero + ((here - hero).unit() * casts::QUEEN_CIRCLE).turned(turn)
}

/// The points a larva at `here` tries to hide at, from the angle `from` in degrees
/// ([`Pursues::Hides`]): [`casts::HIDE_TRIES`] points [`casts::HIDES_AT`] from it,
/// [`casts::HIDE_STEP`] degrees apart.
pub fn hiding_points(here: Spot, from: u32) -> impl Iterator<Item = Spot> {
    (0..casts::HIDE_TRIES).map(move |k| {
        let k = f32::from(u16::try_from(k).unwrap_or(0));
        let from = f32::from(u16::try_from(from).unwrap_or(0));
        let degrees = (from + casts::HIDE_STEP * k).to_radians();
        here + Spot::new(degrees.cos(), degrees.sin()) * casts::HIDES_AT
    })
}

/// The place about the hero at `hero` of a creature at `here` that is the `index`-th of the
/// hero's list of hostiles, from 0, whose first stands at `first` (`0x4E1404`, `0x4E224E`): for
/// the second, third and fourth, nearer than `R − 15` to the first, the point `R − 15` from the
/// hero along the world's `+x`, `−y` and `+y`, the grid's axes, `R` the reach `reach`; `None`
/// for any other.
pub fn place(here: Spot, hero: Spot, (index, first): (usize, Spot), reach: f32) -> Option<Spot> {
    let along = *PLACES.get(index.checked_sub(1)?)?;
    ((here - first).length() < reach - BAND).then(|| hero + along * (reach - BAND))
}

/// The size of a creature of type `creature` (`0x4DBC60`, docs/re/fight.md, #642), `armed`
/// whether it holds something of a class other than 0 (`0x546F80(0)`): 70 for the Wood Elf, the
/// Vampiress by day and 333; 80, or 110 armed, for the Dark Elf and the types 274 to 303; 100 for
/// the Seraphim and others; 120 for the Gladiator and others; up to 480 for the great beasts;
/// [`SIZE`] for the Mage, the Vampiress by night, the Dwarf, the Daemon and every type without
/// one of its own.
pub fn size(creature: u32, armed: bool) -> u32 {
    match creature {
        5 | 6 | 333 => 70,
        4 | 274..=303 if armed => 110,
        4 | 274..=303 => 80,
        1 | 32..=34 | 38 | 45 | 48..=51 | 192 | 316 | 699 => 100,
        259 => 110,
        2 | 37 | 44 | 182 | 188 | 194 | 260 | 307 | 308 | 315 | 322 | 670 | 671 | 689 | 690 => 120,
        190 | 193 | 348 => 170,
        187 | 202..=208 | 253..=255 | 344 | 350..=352 | 359 => 200,
        183 => 300,
        55 => 420,
        52 | 74 | 88 | 100..=103 => 480,
        _ => SIZE,
    }
}

/// The share of its rate at which the Dwarf's strike that opens his attack with a weapon of the
/// class 2 plays its clip (the float `0x890F50`; [`strike_clip_share`]).
const DWARF_OPENING_SHARE: f32 = 0.65;

/// The share of its rate at which a strike's clip plays, of a creature of the type `creature`
/// holding what is of the class `class`, where `opens` the strike begins its attack (the attack
/// action's sub-state 0) rather than chaining onto one: the Dwarf's opening strike with a weapon
/// of the class 2 at [`DWARF_OPENING_SHARE`], every other opening strike at its whole rate
/// (`0x4E5229`–`0x4E5252`; docs/re/fight.md, "Melee: the AI's state 4", #3353); a chained strike
/// plays at its whole rate too, the original's for it not read.
pub fn strike_clip_share(creature: u32, class: u8, opens: bool) -> f32 {
    if opens && creature == crate::horses::DWARF && class == 2 {
        DWARF_OPENING_SHARE
    } else {
        1.0
    }
}

/// The blend asked for the clip of a strike that begins its attack, the attack action's
/// sub-state 0 (`0x4E526C`; also `0x4E7D90` and `0x4E83ED`).
const STRIKE_BLEND: f32 = 0.25;
/// The blend asked for the clip of an NPC's strike that chains onto the one before (`0x4E775A`).
const CHAINED_STRIKE_BLEND: f32 = 0.2;
/// The blend asked for a shot's clip, the BFG's too (`0x4DCB80`'s sub-state 0, `0x4DCCF7`).
const SHOT_BLEND: f32 = 0.25;
/// The blend asked for the clip of the railgun's shot (`0x4DCDA7`–`0x4DCDCA`).
const RAILGUN_SHOT_BLEND: f32 = 0.1;

/// The blend asked of the player for a strike's clip, which it turns into seconds over the rate
/// (`crate::arts::clip_blend`; docs/re/fight.md, "The strikes' blends"): [`STRIKE_BLEND`] for
/// one that `opens` its attack, the hero's every strike among them, and
/// [`CHAINED_STRIKE_BLEND`] for an NPC's that chains onto the one before.
pub fn strike_blend(opens: bool) -> f32 {
    if opens {
        STRIKE_BLEND
    } else {
        CHAINED_STRIKE_BLEND
    }
}

/// The blend asked of the player for a shot's clip (`0x4DCB80`'s sub-state 0; docs/re/fight.md,
/// "At range: the AI's state 8"): [`SHOT_BLEND`], the railgun's [`RAILGUN_SHOT_BLEND`] for a
/// shot of its `bolt`, and none for a `gun`'s shot where its shooter stands outside its
/// `stance` (`+0x200` bit `0x8000`, which no creature but the hero takes).
pub fn shot_blend(bolt: Option<crate::arts::Bolt>, gun: bool, stance: bool) -> f32 {
    match bolt {
        Some(crate::arts::Bolt::Railgun) => RAILGUN_SHOT_BLEND,
        Some(crate::arts::Bolt::Bfg) => SHOT_BLEND,
        None if gun && !stance => 0.0,
        None => SHOT_BLEND,
    }
}

/// The reach of two creatures of the sizes `size` and `other` ([`size`]): their mean, in whole
/// units (`0x4DBC60`).
pub fn reach(size: u32, other: u32) -> u32 {
    (size + other) / 2
}

/// The reach of two creatures of the sizes `size` and `other` ([`reach`]) as a distance.
pub fn reach_f32(size: u32, other: u32) -> f32 {
    units(reach(size, other))
}

/// A whole number of world units, a reach, as a distance.
fn units(value: u32) -> f32 {
    f32::from(u16::try_from(value).unwrap_or(u16::MAX))
}

/// A creature's walk: its target, its way's next point (point 1 after the place it searched from,
/// `0x4DAB44`), whether it comes on at the hero (a walk of [`Pursues::ComesOn`], which follows the
/// hero as it moves) rather than fleeing, stepping back or going about, and whether it runs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Walking {
    pub target: Spot,
    pub next: Spot,
    pub comes_on: bool,
    pub runs: bool,
}

/// What a creature fighting the hero does next ([`Mind::pursue`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pursues {
    /// Too far from the hero, a larva with no straight way to it, or a prince's guard far from
    /// its target that fights nothing, it leaves the fight.
    GivesUp,
    /// A Fetzer choosing its phase while its own target fights another stops, out of its fight,
    /// and takes the idle action at its next thought (`0x4D9C19`, `0x4D9C20`).
    Idles,
    /// Wounded, it runs to the point.
    Flees(Spot),
    /// It dodges from a target two levels or more above it to the point, at a run or a walk
    /// ([`dodges`]).
    Dodges { to: Spot, runs: bool },
    /// Wounded, it would flee, but its target, the hero of set 58, strikes it down: it stops
    /// what it does and takes the hero's sure strike of [`STRUCK_DOWN`] (`0x4E1095`–`0x4E115A`).
    StruckDown,
    /// It comes on at the hero, at a run or not, and stops within `within` of it.
    ComesOn { runs: bool, within: f32 },
    /// A riding black rider, or the hornet hunter, charges the hero at a run, the rider again
    /// with the effect 24 (#2288, #2562).
    Charges { to: Spot, again: bool },
    /// It strikes the hero in passing and rides on to the point (#2288).
    Passes { to: Spot },
    /// A swooping flyer flies to the point, striking its target first where `strikes`: its
    /// pass's strike as it flies on beyond it, or its turn back ([`Swoop`], #3589).
    Swoops { to: Spot, strikes: bool },
    /// It rides another leg of its charge away to the point (#2288).
    RidesAway { to: Spot },
    /// Too near the hero, it steps back to the point, walking backwards (`+0x200` bit `0x800`,
    /// `0x4E1E22`–`0x4E1F57`, its upgrade at `0x4E2102`; docs/re/movement.md, "The walk
    /// backwards").
    StepsBack(Spot),
    /// Moving in its band's sub-state with both of the step's counters above 0, it walks to the
    /// point at its gait, backwards where `backwards`, and stops within [`STEERED_WITHIN`] of it
    /// ([`steered_to`], `0x4E4474`–`0x4E4531`, #4401).
    Steers {
        to: Spot,
        runs: bool,
        backwards: bool,
    },
    /// Of the heroes' class, moving nearer than its band to its target, it strikes at once by
    /// the choice of its attack's clip, as [`Pursues::Strikes`] does, and sends its target an
    /// order to walk to the point ([`push_off`], `0x4E4589`–`0x4E4672`, #4156).
    Pushes { to: Spot, choice: Option<u32> },
    /// Too far from home, it walks home and leaves the fight ([`Mind::leash`], which the caller
    /// asks).
    GoesBack,
    /// In the band, turned to the hero, it strikes by the choice of its attack's clip (one of
    /// five), unless it strikes already.
    Strikes(Option<u32>),
    /// A caster casts its spell of the variant at its target (#1852, [`Mind::cast`]); a heal or a
    /// shield ([`casts::on_a_friend`]) of a magician's type's choice on the friend of the least
    /// share of health or of the greatest ([`casts::by_share`]).
    Casts { spell: u16, variant: u8 },
    /// A magician's aid of its chance ([`casts::aid`]), its heal on the first friend wounded or its
    /// shield on the last that fights (`0x4D36D5`–`0x4D37F7`).
    Aids { spell: u16 },
    /// A caster's hold at the hero, the stone or the plant cage, that the hero's set 52 turns
    /// onto another ([`casts::turned_hold`], #3437): cast toward the hero still, it holds `onto`.
    HoldsTurned { spell: u16, onto: casts::Turned },
    /// A caster stands facing its target, or walks on.
    Faces,
    /// It orders nothing: it keeps its facing, and walks on where it walks (Anducar's demon's
    /// stay, `0x4D706A`–`0x4D7097`).
    Stays,
    /// A prince's guard at its place turns at once to face along the grid's direction, its group's
    /// first member's facing (`0x44DBF0`, #4668).
    TurnsAs(Spot),
    /// A caster walks to the point of its band.
    KeepsBand(Spot),
    /// A caster goes to the point about its target, at a run or not.
    Strolls(Spot, bool),
    /// A caster blinks away from its target (the black magician 10's, #1855): to the first of
    /// [`casts::BLINK_TRIES`] points about it ([`casts::blink_try`]) that a straight way reaches.
    Blinks,
    /// The type 56 dashes a tick on at its target ([`dash_line`], #4133).
    Dashes,
    /// The type 56's dash reaches its target: a plain strike with no clip, the knock-back of
    /// [`DASH_KNOCKBACK`] and the green sparks at its target (`0x4E166B`–`0x4E1716`, #4133).
    DashStrikes,
    /// The step's counters' strike nearer than the band's lower bound, of a creature not of the
    /// heroes' class: the attack's start, where no parry takes it first, refuses it, the strike
    /// marked as no near one (`+0x164` not `0x6F`), so that the creature stands turned to its
    /// target and decides again at its next update (`0x4E51FD`–`0x4E5207`, `0x4E521C`,
    /// `0x4E6303`–`0x4E6324`; docs/re/fight.md, "Stepping off its target", #4582).
    Refused,
    /// It stands off from its target, a player's hero held by a knock-back: stopped, out of its
    /// fight, which its thought takes up again once the hero's look wakes it ([`Mind::think`]).
    StandsOff,
    /// It makes the weapon art `art` at its target, as a special orders it (the AI's state 11,
    /// #2564).
    MakesArt { art: u16 },
    /// A brain-footer stares at its target of the strength `strength` and stops (#2567).
    Stares { strength: f32 },
    /// A minimummy blinks to the point, a battle fog where it leaves and where it lands (#2565),
    /// its deadline renewed ([`Mind::mummy_blinked`]); where it may not stand there, its melee
    /// decides as though its special answered none, coming on and striking (`0x4D5F37`).
    BlinksTo(Spot),
    /// A minimummy takes a dagger ([`casts::DAGGER`]) into its empty right hand (#2575).
    TakesDagger,
    /// A minimummy throws the dagger in its hand at its target by the Gladiator's hurled blades,
    /// and `more` after it, each taken anew (#2575).
    ThrowsDaggers { more: u8 },
    /// A dryad leaps to the point by the art 1003 (#2566).
    Leaps(Spot),
    /// The spider 71 leaps at its target, thrown from the world's height
    /// [`casts::SPIDER_LEAP_HEIGHT`] at the velocity on the ground `velocity` and the rise
    /// [`casts::SPIDER_LEAP_RISE`], spinning by `spin` (#4686).
    Hops { velocity: [f32; 2], spin: [f32; 3] },
    /// A larva hides from its target (#2562): it runs to the first of [`casts::HIDE_TRIES`] points
    /// [`casts::HIDES_AT`] from it, from the angle `from` in degrees by [`casts::HIDE_STEP`], that
    /// it may stand on, with no straight line from its target and a path to it; with none it
    /// answers as no special does, and its melee decides at once (docs/re/ai.md, "The hornets and
    /// the larvae").
    Hides { from: u32 },
    /// The dryad druid blinks to the point about its target and sets thorns about the target
    /// ([`casts::druid_thorns`] of its level), its deadline renewed ([`Mind::druid_blinked`]),
    /// where it may stand there; else nothing (#1883).
    DruidBlinks { to: Spot, level: u32 },
    /// At range, too near the hero, it backs off to the point, at a run or not, at a walk
    /// backwards in one case of two (docs/re/movement.md, "The walk backwards").
    BacksOff {
        to: Spot,
        runs: bool,
        backwards: bool,
    },
    /// At range, without a straight line to the hero, it goes round to the point, at a run or
    /// not, stopping within `within` of it.
    GoesRound { to: Spot, runs: bool, within: f32 },
    /// At range, it stops, turns to the hero and shoots by the choice of its attack's clip (one
    /// of five), at its attack speed times `chain`.
    Shoots { choice: u32, chain: f32 },
    /// In melee, it walks to its place about the hero for a tick, at a run or not, stopping
    /// within `within` of it.
    TakesPlace { to: Spot, runs: bool, within: f32 },
    /// At range, it puts away the bow of its left hand and fights in melee, with this weapon in
    /// its right hand (`0x4D4B70`), or with none, one of class 5 near the hero (`0x4DBFC0`).
    ToMelee(Option<u32>),
    /// In melee, it puts away what its right hand holds, takes this bow in its left hand and
    /// fights at range (`0x4D4A80`).
    TakesBow(u32),
}

/// What a creature fighting in melee does that comes on at the hero without a straight line to
/// it ([`Mind::blocked`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocked {
    /// A way leads to the hero: it comes on.
    ComesOn,
    /// No way: it leaves the fight.
    GivesUp,
}

/// A door as a creature in its way sees it (`0x4D4800`): the door, where it stands, its layer (0
/// the ground, else a building's floor), whether it is open (its trigger's bit 0), barred (bit
/// 15, which keeps it from opening) and marked by a hero (its flags' bit `0x2000`, which the
/// door's handler sets at a hero's turn, `0x44BCD0`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorSeen<T> {
    pub door: T,
    pub at: Spot,
    pub layer: i32,
    pub open: bool,
    pub barred: bool,
    pub marked: bool,
}

/// Whether a creature's layer and a door's meet (`0x4D4800`, `0x53A170`): the same, or the ground
/// and the first floor either way.
pub fn meets(creature: i32, door: i32) -> bool {
    creature == door || matches!((creature, door), (0 | 1, 0 | 1))
}

/// The door in the way of a creature at `here` on `layer`, of its sector's `doors` (`0x4D4800`):
/// the nearest, straight from it, that is closed, not barred and marked by a hero, on its layer
/// or on the ground and the first floor either way; so a creature goes only for a closed door
/// that a hero has opened or closed before.
pub fn door_in_the_way<T>(
    here: Spot,
    layer: i32,
    doors: impl IntoIterator<Item = DoorSeen<T>>,
) -> Option<T> {
    doors
        .into_iter()
        .filter(|door| !door.open && !door.barred && door.marked && meets(layer, door.layer))
        .map(|door| ((door.at - here).length(), door.door))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, door)| door)
}

/// Whether a rider goes for a door of the type `door` in its way (`0x53A170`, a creature of
/// `+0x200` bit 2, the value 4, a rider in the saddle; #2293): the 19 gates, palisades, fences and
/// cages among the door types, 5674, 5676 to 5679, 5740 to 5750 and 5756 to 5758; before another
/// door it takes its mount (`+0x1EC`) for its target instead, which gets it off its horse.
pub fn rides_through(door: u32) -> bool {
    matches!(door, 5674 | 5676..=5679 | 5740..=5750 | 5756..=5758)
}

/// Whether a creature that went for a door, standing at `here` on `layer`, opens it, at `door`
/// on `door_layer` (`0x53A170`): within 300 of it ([`opens_within`]), on its layer or the ground
/// and the first floor either way.
pub fn opens(here: Spot, layer: i32, door: Spot, door_layer: i32) -> bool {
    opens_within((door - here).length()) && meets(layer, door_layer)
}

/// Whether one that went for a door or a container turns it from `distance` on the ground: that
/// distance rounded to the nearest (`0x4B2710`) at most [`OPENS_WITHIN`], so below 300.5
/// (`0x53BE70`–`0x53BE92`, #4424).
pub fn opens_within(distance: f32) -> bool {
    distance.round() <= OPENS_WITHIN
}

/// The switch to melee of an archer of type `creature` and class `class` whose target attacks it
/// from near (`0x4D4B70`), by the rolls of `roll`, each a number below its argument as the
/// original's `rand() % n`, in the original's order: in one case of two it goes, else `None`;
/// its weapon `SWORD` in one case of four, else `DAGGER` in one of three, else `STREITKOLBEN` or
/// `SWORD_BASTARD` by a coin; and whether it takes the bit back by which it takes a bow again, in
/// three cases of four, never for one of class 5 but the black rider, and for the goblin warrior
/// only in one case of three of those.
fn melee_switch(
    creature: u32,
    class: u8,
    roll: &mut impl FnMut(u32) -> u32,
) -> Option<(u32, bool)> {
    if roll(2) == 0 {
        return None;
    }
    let weapon = if roll(4) == 0 {
        SWORD
    } else if roll(3) == 0 {
        DAGGER
    } else if roll(2) != 0 {
        STREITKOLBEN
    } else {
        SWORD_BASTARD
    };
    let takes_bow = (class != 5 || creature == BLACK_RIDER)
        && (creature != GOBLIN_WARRIOR || roll(3) == 1)
        && roll(4) != 0;
    Some((weapon, takes_bow))
}

/// The bow a creature takes again (`0x4D4A80`), by the roll of `roll` as [`melee_switch`]'s:
/// `BOW_LONG` or `BOW_SHORT` by a coin.
fn bow(roll: &mut impl FnMut(u32) -> u32) -> u32 {
    if roll(2) != 0 { BOW_LONG } else { BOW_SHORT }
}

/// The fixed damages of the four kinds of the sure strike by which the hero of set 58 strikes
/// down a creature that would flee it (`0x4E10A1`–`0x4E10DE`: the record's first word 255, its
/// hit's kind and word `0xFF`, for which the strike's resolution sets the hit's sum to 100,000,
/// `0x56D0A3`–`0x56D0B9`).
pub const STRUCK_DOWN: [f32; 4] = [255.0, 0.0, 0.0, 0.0];

/// Whether the hero of set 58's six pieces, of level `hero_level`, strikes down a creature of
/// `level` on bronze's scale (`level_on_bronze`, `fight::Rules::on_bronze`, `0x5522D0`) that would
/// flee it wounded (`0x4E1061`–`0x4E108F`): the hero's level and twice the difficulty's index,
/// and 2, at least the creature's.
pub fn struck_down(hero_level: u32, difficulty: Difficulty, level_on_bronze: u32) -> bool {
    let d = u32::try_from(difficulty.index()).unwrap_or(0);
    hero_level + 2 * d + 2 >= level_on_bronze
}

/// How far beyond the hero a target of its attack stands for set 60's cages (`0x4E073F`, the
/// distance above 200), how many cages hold it, and the plant cage's level they hold by
/// (`0x4E07F4`–`0x4E09D1`: ten objects 849 by the event `0x49` of the spell 40's record at the
/// level 2).
pub const BINDS_BEYOND: f32 = 200.0;
pub const BIND_CAGES: u32 = 10;
pub const BIND_LEVEL: u32 = 2;

/// The marks of the casters among a target that set 60 cages (`0x4E07DD`: the mark's bits
/// `0x25`).
const BINDS_MARKS: u16 = 0x25;

/// Whether set 60's cages take a target: a ranged fighter, with a bow or a crossbow in a hand
/// (`ranged`, `0x54A2A0`), a creature of type `creature` whose mark has a bit of
/// [`BINDS_MARKS`] ([`casts::mark`]), or a magician of a script's spell (`spell`, `+0x2B6`).
pub fn bindable(ranged: bool, creature: u32, spell: u8) -> bool {
    ranged || casts::mark(creature) & BINDS_MARKS != 0 || spell != 0
}

/// The per cent of the attacks of the hero of set 60's flag ([`crate::set_bonuses::BINDS`]) that
/// cage their target: `⌊30·D⌋`, 30 on bronze to 70 on niobium (`0x4E074A`–`0x4E07A5`, the float
/// 30 at `0x890F18`).
pub fn bind_chance(difficulty: Difficulty) -> u32 {
    crate::fight::whole_part(30.0 * crate::set_bonuses::factor(difficulty))
}

/// Whether the hero of set 60's flag cages the target of an attack it starts in melee (the AI's
/// state 4, its sub-state 0, `0x4E06FD`): the target farther than [`BINDS_BEYOND`] and
/// [`bindable`], and `roll` (`rand() % 100`) below [`bind_chance`].
pub fn binds(distance: f32, bindable: bool, roll: u32, difficulty: Difficulty) -> bool {
    distance > BINDS_BEYOND && bindable && roll < bind_chance(difficulty)
}

/// Whether a creature fighting the hero flees (`0x4E0300`): at a third of its `health`'s most or
/// less, within 199 of the hero, no `boss` (`+0x1F4` bit `0x80000`) nor of the classes 1 and 5,
/// not fled yet in this fight, a levelled one counting as fled ([`Mind::levelled`]), while its
/// target makes no art nor spell (`makes`: its AI's state 11 or 6, or its action 4 or 8 to 15,
/// `0x4E0FB0`–`0x4E1020`; a plain strike, the action 3, refuses none, #2497), in one case of
/// eight a tick (`roll` of 0 to 7, `rand() & 7` at `0x4E0F67`; docs/re/fight.md, "Melee: the
/// AI's state 4").
fn flees(
    (current, most): (u32, u32),
    distance: f32,
    mind: &Mind,
    (makes, boss): (bool, bool),
    roll: u32,
) -> bool {
    current * 3 <= most
        && distance <= FLEES_WITHIN
        && !boss
        && !matches!(mind.class, 1 | 5)
        && !mind.fled
        && !makes
        && roll == 0
}

/// Whether a creature fighting in melee dodges at a decision of its sub-state 6, its dodge's bit
/// just flipped ([`Mind::pursue`]; docs/re/fight.md, "Melee: the AI's state 4"): the bit set,
/// its target `distance` from it nearer than [`DODGES_WITHIN`] (rounded to the nearest), the type
/// [`DODGES_BY_COIN`] then by a coin of 1 (`rand() % 2`, spent whatever follows), its target's
/// level `target_level` [`DODGES_BELOW`] or more above its own, and its target making no art nor
/// spell (`makes`, as [`flees`] asks; `0x4E0CB8`–`0x4E0DBC`).
fn dodges(
    mind: &Mind,
    (distance, target_level, makes): (f32, u32, bool),
    rng: &mut impl Dice,
) -> bool {
    if !mind.dodge_bit || distance.round() >= DODGES_WITHIN {
        return false;
    }
    if mind.creature == DODGES_BY_COIN && rng.below(2) != 1 {
        return false;
    }
    target_level >= mind.level + DODGES_BELOW && !makes
}

/// Where a struck creature at `here` runs off to from its target at `from` (the flight's order
/// `0x539F60(0)`, [`Mind::runs_off_struck`]; docs/re/ai.md, "Foes among the creatures"), and a
/// wounded one flees to (`0x4E115F`–`0x4E126E`; docs/re/fight.md, "Melee: the AI's state 4",
/// #4422): 700 beyond its place along the line from its target where it stands 10 to 1,000 off,
/// else a point within 400 of itself along each axis (`rand() % 801 − 400`).
pub fn runs_off(here: Spot, from: Spot, rng: &mut impl Dice) -> Spot {
    let away = here - from;
    if (RUNS_OFF_ALONG.0..=RUNS_OFF_ALONG.1).contains(&away.length()) {
        here + away.unit() * RUNS_OFF_FOR
    } else {
        about(here, RUNS_OFF_ABOUT, rng)
    }
}

/// A point within `within` of `at` along each axis, at random.
fn about(at: Spot, within: i32, rng: &mut impl Dice) -> Spot {
    let mut offset = || {
        let span = u32::try_from(2 * within + 1).unwrap_or(1);
        let d = i32::try_from(rng.below(span)).unwrap_or(within) - within;
        f32::from(i16::try_from(d).unwrap_or(0))
    };
    at + Spot::new(offset(), offset())
}

/// Why a creature walks by itself: it flees at a run, steps away, goes back home or to its post,
/// strolls, parts from another in its cell, or steps out of the hero's way; a townsperson visits
/// an animal, goes home, takes a partner, follows it, steps off from it, meets it, stands by it in
/// danger or forgets it, trades,
/// plays, gathers about another at play, goes in or out by a door, wanders, is put into a house,
/// juggles or walks up to the Daemon; a hostile creature attacks the hero or gives up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    Flees,
    StepsAway,
    GoesBack,
    Strolls,
    Parts,
    StepsAside,
    Visits,
    GoesHome,
    TakesPartner,
    Follows,
    StepsOff,
    /// Nearer than [`STEP_OFF_BELOW`] and farther than [`MEETS`].0: tries its step-off points
    /// first (`0x4EF565`–`0x4EF6AD`), meeting its partner if a point is reached and standing
    /// (or fleeing for a player partner in danger) if none is (`0x4F00B4`).
    StepsOffThenMeets,
    Meets,
    Stands,
    Forgets,
    Trades,
    Plays,
    Gathers,
    GoesIn,
    GoesOut,
    Wanders,
    PutIn,
    Juggles,
    WalksUp,
    Attacks,
    GivesUp,
}

/// A townsperson's roll of 26 (`0x4F22F0`): a child always rolls 20, a juggler of `0x10000000`
/// always 9, one of the jugglers' types 9 in one case of six, and anyone else's 9 counts as 10.
pub fn roll(mind: &Mind, rng: &mut impl Dice) -> u32 {
    if mind.is_child() {
        return 20;
    }
    let roll = rng.below(26);
    if mind.flags & JUGGLER != 0 || (JUGGLERS.contains(&mind.creature) && rng.below(6) == 0) {
        9
    } else if roll == 9 {
        10
    } else {
        roll
    }
}

/// What a townsperson decides by day, by its roll (`0x4F22F0`), about the creatures `T` near it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision<T> {
    /// It walks to the animal, which it does not go to next.
    Visits(T),
    /// It walks home.
    GoesHome,
    /// It takes the human for its partner, and walks home if `true`.
    Partner(T, bool),
    /// It walks to the trader and talks there.
    Trade(T),
    /// A child's play ([`child`]).
    Child,
    /// It goes into the nearest house.
    House,
    /// A juggler plays its instrument.
    Juggle,
    /// A field's roll that found no field (`0x4F22F0`): it returns without stopping, so it walks
    /// off no door's point.
    Again,
    Stop,
}

/// A townsperson's doings (`+0x261`; docs/re/interface.md, "The labels on Alt"), written by the
/// townsfolk's behaviour (`0x4EF150`) and the meetings (`0x4FC490`) as they take one up. None
/// takes a visit's barbecue, 19 (docs/decisions/ai.md, "A visit's barbecue left out"), or the
/// doors' retries, 20 and 21 (docs/decisions/ai.md, "Townsfolk's traders, doors and danger");
/// the fields' 28 and 29 the original writes only once its fields' branch finds a field, which it
/// never does (docs/re/interface.md, "The labels on Alt").
pub mod activity {
    /// None: its roll stopped (`0x4F31E5`), or a meeting starts (`0x4FC4DA`).
    pub const NONE: u16 = 0;
    /// It follows its partner (`0x4EF188`).
    pub const FOLLOWS: u16 = 1;
    /// It talks at a meeting, or listens (`0x4FC618`, `0x4FC650`).
    pub const TALKS: u16 = 2;
    pub const LISTENS: u16 = 3;
    /// A guard with a foe within 500, and one on its post (`0x4EFB31`, `0x4EFB03`).
    pub const FIGHTS: u16 = 4;
    pub const GUARDS: u16 = 5;
    /// A creature that stands (the flags `0x800` and `0x1000`, `0x4F46C9`).
    pub const STANDS: u16 = 6;
    /// The evening's way taken, 1 more in danger (`0x4F0F72`).
    pub const SLEEPS: u16 = 7;
    /// Outdoors, on its way to a door, 1 more in danger (`0x4F1037`).
    pub const TO_DOOR: u16 = 9;
    /// A walk without a door: within 400 of itself, and 1 more in danger (`0x4F2FEB`,
    /// `0x4F1875`).
    pub const WALKS: u16 = 11;
    /// Indoors by the evening's way (`0x4F1AAB`).
    pub const NERVOUS: u16 = 13;
    /// It leaves the house by day (`0x4F1B49`).
    pub const GOES_OUT: u16 = 14;
    /// It takes a partner (`0x4F237A`), walks to an animal (`0x4F2439`), walks home
    /// (`0x4F25EC`), goes into a house (`0x4F2603`) or visits a trader (`0x4F29D4`).
    pub const ROMANCE: u16 = 15;
    pub const ANIMAL: u16 = 16;
    pub const GOES_HOME: u16 = 18;
    /// A farm animal steps away from a creature, and strolls about home (`0x4F092A`,
    /// `0x4F0A5C`; #3424).
    pub const STEPS_AWAY: u16 = 22;
    pub const FARM_STROLLS: u16 = 23;
    /// A wild animal flees, and walks back home or strolls about it (`0x4F0457`, `0x4F054C`).
    pub const FLEES: u16 = 24;
    pub const WILD_WALKS: u16 = 25;
    pub const GOES_IN: u16 = 26;
    /// A townsperson whose roll stops by a door's point walks off (`0x4F332F`, #3424).
    pub const WALKS_OFF: u16 = 27;
    pub const TRADER: u16 = 37;
    /// The first of the meetings' seven topics (`0x4FC646`).
    pub const TOPICS: u16 = 30;
    /// A slap at a meeting, and its partner's (`0x4FC75E`, #2251).
    pub const SLAPS: u16 = 35;
    pub const SLAPPED: u16 = 30;
}

/// The icon of each doing ([`activity`], the table at `0x959830`), its index past the table's
/// 38 none.
const ACTIVITY_ICONS: [u8; 38] = [
    0, 0x5A, 0x40, 0x48, 0x49, 0x4A, 0x4B, 0x4C, 0x4D, 0x4E, 0x4F, 0x50, 0x50, 0x51, 0x50, 0x52,
    0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x50, 0x50, 0x50, 0x50, 0x54, 0x50, 0x59, 0x59, 0x41, 0x42,
    0x43, 0x44, 0x45, 0x46, 0x47, 0x21,
];

/// The behaviours' bits of `+0x1F4` (`0x1006DCF8`): the animals, the townsfolk, the jugglers,
/// the guards and those that stand, by which a creature shows its doings' icons (`0x599F5A`) and
/// is woken standing crowded (`0x54646C`, [`Mind::wakes_crowded`]).
const BEHAVIOURS_BITS: u32 = 0x1006_DCF8;
/// The flags of the creatures that stand (`CreateNPC`'s tags `0x43` and `0x44`).
const STANDING: u32 = 0x800 | 0x1000;
/// The icon over a creature of `mind` while Alt is held (`cCreature_render`, `0x599F4D`): its
/// doing's of [`ACTIVITY_ICONS`], where its flags are of [`BEHAVIOURS_BITS`], its `Creature.pak`
/// class is not [`ANIMAL_CLASS`] (6, so class 4/5 farm horses and cows with farm flags still show),
/// and the icon lies from 1 to `0x5A`; none else, and none where it shows a dialogue's or trade's.
pub fn activity_icon(mind: &Mind) -> Option<i32> {
    if mind.flags & BEHAVIOURS_BITS == 0 || mind.class == ANIMAL_CLASS {
        return None;
    }
    let icon = *ACTIVITY_ICONS.get(usize::from(mind.activity))?;
    (1..=0x5A).contains(&icon).then_some(i32::from(icon))
}

/// Where a townsperson at `here` whose roll stopped by a door's point walks off to (`0x4F332F`,
/// docs/re/ai.md, "The roll", #3424): within 250 of itself along each axis.
pub fn walks_off(here: Spot, rng: &mut impl Dice) -> Spot {
    about(here, WALKS_OFF, rng)
}

/// What a townsperson standing does when it decides by day, by its roll (`0x4F22F0`): 0 takes
/// the nearest human, `human`, for its partner, 2 too and walks home, 1 walks to the nearest
/// animal, `animal`, 3 walks home, 5 and 8 visit the trader `trader`, one of the flag 8 in one
/// case of three only (in the other two its field's branch finds no field and returns without
/// stopping, [`Decision::Again`], `0x4F2643`); 4, 6 and 7 go into a house (#248), 9 plays an
/// instrument (#253) and a child's 20 its play (#252); the rest stop.
pub fn townsperson<T>(
    mind: &Mind,
    human: Option<T>,
    animal: Option<T>,
    trader: Option<T>,
    rng: &mut impl Dice,
) -> Decision<T> {
    match (roll(mind, rng), human, animal) {
        (0, Some(human), _) => Decision::Partner(human, false),
        (2, Some(human), _) => Decision::Partner(human, true),
        (1, _, Some(animal)) => Decision::Visits(animal),
        (2 | 3, ..) => Decision::GoesHome,
        (4 | 6 | 7, ..) => Decision::House,
        (9, ..) => Decision::Juggle,
        // An adult's 20 stops (`0x4F231D`).
        (20, ..) if mind.is_child() => Decision::Child,
        (5 | 8, ..) => {
            if (mind.flags & TOWNSFOLK != 0 || mind.flags & TOWNSFOLK_TOO != 0) && rng.below(3) != 0
            {
                Decision::Again
            } else {
                trader.map_or(Decision::Stop, Decision::Trade)
            }
        }
        _ => Decision::Stop,
    }
}

/// The trader a townsperson at `here` visits among `traders`, each at its point (`0x4EE660`): the
/// second nearest when it is within 800, else the nearest.
pub fn trader_for<T: Copy>(here: Spot, mut traders: Vec<(T, Spot)>) -> Option<T> {
    let d = |at: Spot| (at - here).length();
    traders.sort_by(|a, b| d(a.1).total_cmp(&d(b.1)));
    match traders.as_slice() {
        [_, (second, at), ..] if d(*at) <= TRADER_WITHIN => Some(*second),
        [(nearest, _), ..] => Some(*nearest),
        [] => None,
    }
}

/// What a townsperson standing at `here` does about its partner at `partner`, whether that
/// partner is a player (`hero`) and whether it stands in danger (`danger`; [`in_danger`],
/// `0x4EF150` with the flag 4, `0x4FC490`; docs/re/ai.md, "Partners"):
/// - in danger farther than 500 it stands (`0x4F363D`);
/// - within 500 in danger, a follower of a creature partner stands except at meeting distance
///   (docs/decisions/ai.md, "A follower of a creature partner in danger stands");
/// - within 500 in danger, a follower of a player partner is ordered off first (`0x539F60(0)` at
///   `0x4EF479`), which stands from 200 to 240 (`Why::Flees`) and where no step-off point is
///   found within 150;
/// - from 80 to 150 it tries its step-off points first and meets only if one is reached
///   (`Why::StepsOffThenMeets`, `0x4EF565`–`0x4EF6AD`, `0x4F00B4`);
/// - from 150 to 200 it meets its partner (`0x4EF72B`–`0x4EF774`);
/// - farther than 900 it goes back to its own behaviour unless following a player (`0x4EF6AF`);
/// - farther than 240 it walks up to it (`Why::Follows`; [`forgets_on_its_way`]);
/// - within 80 it steps off to 220 from it (`Why::StepsOff`, [`steps_off`]);
/// - else (from 200 to 240 out of danger) it forgets it (`0x4EF949`–`0x4EF967`).
pub fn follow(here: Spot, partner: Spot, (hero, danger): (bool, bool)) -> Why {
    let d = (partner - here).length();
    if danger && d > STANDS_IN_DANGER {
        Why::Stands
    } else if d > MEETS.0 && d < STEP_OFF_BELOW {
        Why::StepsOffThenMeets
    } else if d >= STEP_OFF_BELOW && d < MEETS.1 {
        Why::Meets
    } else if danger && !hero {
        Why::Stands
    } else if d > FOLLOWS_WITHIN {
        if hero { Why::Follows } else { Why::GoesBack }
    } else if d > CATCHES_UP {
        Why::Follows
    } else if d <= MEETS.0 {
        Why::StepsOff
    } else if danger {
        Why::Flees
    } else {
        Why::Forgets
    }
}

/// What a townsperson standing at `here` while playing a clip once (`+0x152 >= 100`) does about
/// its partner at `partner` (`0x4EF4BD`; docs/re/ai.md, "Partners"): step 7 (the follow) is
/// skipped, while step 5 (danger) and step 8 (the meeting's test) still run — meeting from 80 to
/// 200, standing beyond 500 in danger, fleeing a player partner within 500 in danger, standing
/// for a creature partner within 500 in danger (docs/decisions/ai.md, "A follower of a creature
/// partner in danger stands"), and forgetting out of danger outside meeting distance.
pub fn follow_clip(here: Spot, partner: Spot, (hero, danger): (bool, bool)) -> Why {
    let d = (partner - here).length();
    if danger && d > STANDS_IN_DANGER {
        Why::Stands
    } else if d > MEETS.0 && d < MEETS.1 {
        Why::Meets
    } else if danger {
        if hero { Why::Flees } else { Why::Stands }
    } else {
        Why::Forgets
    }
}

/// The floor number a follower stepping off on its own floor `floor` takes after a step-off point
/// is reached (`0x4EF63C`–`0x4EF681`; docs/re/ai.md, "Partners", "The step-off"): 0 on the
/// ground, else `rand() % (floor + 1)`.
pub fn step_off_floor(floor: u8, rng: &mut impl Dice) -> u8 {
    match floor {
        0 => 0,
        f => u8::try_from(rng.below(u32::from(f) + 1)).unwrap_or(f),
    }
}

/// Whether a townsperson that follows its partner is in danger (`0x4EF356`–`0x4EF455`): the
/// nearest of the hero's hostiles as its last look found it (`hero_nearest`, none where it found
/// none) below 300 from the hero, or its partner fighting (`partner_fights`).
pub fn in_danger(hero_nearest: Option<f32>, partner_fights: bool) -> bool {
    hero_nearest.is_some_and(|d| d < DANGER_NEAR_HERO) || partner_fights
}

/// Whether a townsperson that walks after its partner `d` from it forgets it as it goes, at 1,380
/// or more (`0x4EF933`): so only the hero, a partner that [`follow`] does not forget beyond 900.
pub fn forgets_on_its_way(d: f32) -> bool {
    d >= FORGETS_FROM
}

/// Whether a townsperson walking at `here` after its partner at `partner` is re-aimed at the
/// partner's place, to stop within [`FOLLOWER_STOPS`] of it (`0x4F4C57`–`0x4F4F60`): the partner
/// farther than 270, the distance rounded to the nearest (`0x5370B0`, `0x4F4F09`), and a `player`
/// partner not while the hero's nearest hostile, at `nearest`, lies below 300
/// ([`escort_reaimed`]).
pub fn partner_reaimed(here: Spot, partner: Spot, player: bool, nearest: Option<f32>) -> bool {
    (partner - here).length().round() > HEADS_AGAIN && (!player || escort_reaimed(nearest))
}

/// Where a creature steps off to from its partner at `partner` (`0x4EF565`–`0x4EF6AD`): the first
/// of 10 points 220 from it that it `reaches`, each at an angle of `rand() % 361` whole radians,
/// its coordinates truncated toward 0 (`0x84A1F4`).
pub fn steps_off(
    partner: Spot,
    rng: &mut impl Dice,
    mut reaches: impl FnMut(Spot) -> bool,
) -> Option<Spot> {
    (0..STEP_OFF_TRIES)
        .map(|_| {
            let angle = f32::from(u16::try_from(rng.below(STEP_OFF_ANGLES)).unwrap_or(0));
            let (sin, cos) = angle.sin_cos();
            Spot::new(
                (partner.x + STEPS_OFF * cos).trunc(),
                (partner.y + STEPS_OFF * sin).trunc(),
            )
        })
        .find(|&to| reaches(to))
}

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
const HEADS_AGAIN: f32 = 270.0;
pub const ARRIVES: f32 = 170.0;
/// How near its master a creature that comes at the master sends a follower at it, from afar
/// farther ([`alerts_from_afar`], `0x4E0010`), and how near the master the second of the hero's
/// hostiles takes a follower's help (`0x4F4044`).
const DEFENDS: f32 = 350.0;
const DEFENDS_AT_RANGE: f32 = 600.0;
const HELPS_WITHIN: f32 = 350.0;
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
fn flight<D: Dice>(here: Spot, fear: Spot, rng: &mut D) -> Spot {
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
fn behaviour(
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
/// it (`0x6172C0`, the AI's state 4 for a hero): farther than its band about the reach `reach`,
/// or on another level than its target's (`levels_meet`, the layer and the floor, as the melee's
/// decision weighs them, `0x4E1DE8`–`0x4E1E12`; docs/re/fight.md, "Across a building's levels"),
/// unless it strikes at once, where it stands; else it stops, turns to it and strikes.
pub fn hero_comes_on(at_once: bool, distance: f32, reach: u32, levels_meet: bool) -> bool {
    !at_once && (distance > units(reach) + HERO_BAND || !levels_meet)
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
fn dryads_far_art(rng: &mut impl Dice) -> Option<u16> {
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

/// The chain of an archer's shots (`+0x210`; docs/re/fight.md, "The shots' chain"): the factor
/// of a shot's speed as the shot starts (`0x4DCCFD`), 1 as the creature is made (`0x52DFB6`),
/// raised by a call to fight or a strike of a mark's bit `0x80` that reaches it in mid-shot, and
/// by a shot that starts with its target farther than [`FAR_SHOT`] ([`Mind::starts_shot`]), and
/// set back by its melee and by its first decision at range in the walk's end
/// ([`Mind::takes_up`]), never by a shot's own decision (#3313). The awake idle handler's join raises it
/// too (`0x544303`), which reaches no archer of the campaign. The hero's strikes keep its attack
/// speed: its `+0x210` stays 1 in the original, its button held or clicked (#704).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct Chain {
    factor: f32,
}

impl Default for Chain {
    fn default() -> Self {
        Self { factor: 1.0 }
    }
}

impl Chain {
    /// A call to fight in mid-shot (`0x4DC51A`–`0x4DC577`), as a Ctrl click on the ground raises
    /// it ([`ground_shot_chain`]).
    fn raise(&mut self) {
        self.factor = ground_shot_chain(self.factor);
    }

    /// Its melee: back to 1 (`0x4E1443`, `0x4E14EF`, `0x4E0E45`, `0x4E12B3`, `0x4E728D`,
    /// `0x4E8203`).
    fn reset(&mut self) {
        self.factor = 1.0;
    }
}

#[cfg(test)]
mod tests;
