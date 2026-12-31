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
/// Delay in seconds between melee disarm (`0x4EA7DD`–`0x4EA855`) and event `0x214` weapon
/// recovery (`0x531D23`; docs/re/ai.md, "The writers of bit 0").
pub const DISARM_RECOVERY_DELAY: f32 = 2.0;
/// Reach in world units within which AI state 13 picks up its thrown weapon (`0x531D23`).
pub const DISARM_PICKUP_REACH: f32 = 80.0;

/// What event `0x214` (`0x531D23`; docs/re/ai.md, "The writers of bit 0") orders a disarmed
/// creature to do once its 2 s recovery delay elapses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisarmRecovery {
    /// Left hand (slot 12) is empty and right hand (slot 13) holds a weapon: move slot 13 into
    /// slot 12 (AI state 13 sub-state 4).
    SwapRightToLeft,
    /// Otherwise set `+0x1F4` bit 0 and enter AI state 13 sub-state 0 to walk back and pick up
    /// the thrown weapon.
    RecoverDropped,
}

/// Decides event `0x214`'s recovery action (`0x531D23`): move right hand (slot 13) into empty
/// left hand (slot 12), or walk back to recover the thrown item.
pub fn disarm_recovery(left_occupied: bool, right_occupied: bool) -> DisarmRecovery {
    if !left_occupied && right_occupied {
        DisarmRecovery::SwapRightToLeft
    } else {
        DisarmRecovery::RecoverDropped
    }
}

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
    /// Whether its `items.pak` category is [`STILL_CATEGORY`] (`0x20`, `0x42998D`–`0x4299A5`):
    /// takes no behaviour (`0x4EE030`), takes no torches (`0x434070`), shows no activity icon,
    /// and stops any walk as it starts (`0x4F47DA`).
    #[serde(default)]
    pub still: bool,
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
    /// from its horse's place, never reaches (docs/re/fight.md, "A rider at range";
    /// docs/decisions/spawning.md, "Black riders carried by their horses", #2288, #4310). Saved
    /// as the older saves hold it ([`saved_rides`]).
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
            still: false,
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

    /// Enters AI state 13 sub-state 0 weapon recovery (`0x531D88` in `0x531D23`; docs/re/ai.md,
    /// "The writers of bit 0"): sets `+0x1F4` bit 0 (`ways::HOSTILE`) and wakes the creature.
    pub fn wake_for_recovery(&mut self) {
        self.flags |= crate::ways::HOSTILE;
        self.awake = true;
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

mod casting;
mod idle;
mod pursue;
mod senses;

/// The flags of the creatures that stand (`CreateNPC`'s tags `0x43` and `0x44`).
const STANDING: u32 = 0x800 | 0x1000;

pub use casting::*;
pub use idle::*;
#[cfg(test)]
use idle::{Idle, fidget, fires, idle_action};
pub use pursue::*;
use pursue::{about, circle, dodges, flank, flees, hold, units};
#[cfg(test)]
use pursue::{bow, melee_switch};
#[cfg(test)]
use senses::flight;
pub use senses::*;
use senses::{HEADS_AGAIN, HELPS_WITHIN, behaviour, dryads_far_art};

#[cfg(test)]
mod tests;
