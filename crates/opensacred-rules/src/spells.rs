//! The spells' cast and their objects (docs/re/arts.md, "The spells' cast", "The objects'
//! systems", "The objects' actions", "The Mage's spells", "The Seraphim's spells"; #672, #872 to
//! #874): the clip that a spell plays, the share of it at which the spell acts, the fireball's
//! flight, the effects that an object's action 6 gives, the healing's health, and the objects
//! that strike about themselves once a second. A spell's damages are the bolts' of its
//! record ([`crate::arts::bolt_damages`]) by the caster's spells' multipliers
//! ([`crate::fight::Combat::spells`]), and its regeneration starts as it acts.
//!
//! Also the rest of the heroes' spells (docs/re/arts.md, "The Mage's other spells", "The Wood
//! Elf's spells", "The Dwarf's spells", "The Daemon's spells"): their objects' numbers, places,
//! reaches and times, the tests of what they take, the effects they give, the skins that the
//! spells draw over their bearers and the visions' looks, the spells that the game makes
//! ([`MADE`]), those that an effect of their own locks ([`locked_by`]) and those whose objects
//! ask their target's magic defence ([`warded`]).

use opensacred_data::tables::Spell;

use crate::fight::{Effect, Rank, to_f32};
use crate::spawning::Dice;
pub use daemon::*;
pub use dwarf::*;
pub use mage::*;
pub use skins::*;
pub use wood_elf::*;

/// The Mage's spells: the stone skin, `STEINHAUT`; the fireball, `FEUERBALL`, his first; the
/// healing, `HEILKRAFT`; and the regeneration, `REIKI`.
pub const STONE_SKIN: u16 = 2;
pub const FIREBALL: u16 = 5;
pub const HEALING: u16 = 7;
pub const REIKI: u16 = 32;

/// The Seraphim's striking spells: the lightning, `BLITZ_SERA`; the holy light,
/// `HIMMELSLEUCHTEN`; the blades of light, `LICHTKLINGEN`; and the light, `LICHT`.
pub const LIGHTNING: u16 = 13;
pub const HOLY_LIGHT: u16 = 15;
pub const BLADES_OF_LIGHT: u16 = 17;
pub const LIGHT: u16 = 20;

/// The Seraphim's strengthening spells: the crusader's strength, `GLAUBENSSTAERKE`, and the
/// holy shield, `LICHTSCHILD`.
pub const CRUSADERS_STRENGTH: u16 = 21;
pub const HOLY_SHIELD: u16 = 22;

/// The Seraphim's holding spells: the irritation, `IRRITATION`, and the conversion,
/// `BEKEHRUNG`.
pub const IRRITATION: u16 = 18;
pub const CONVERSION: u16 = 19;

/// The Mage's attacking spells: the fire spiral, `FEUERSPIRALE`, and the purgatory, `FEGEFEUER`;
/// the others stand below ([`METEORS`]).
pub const SPIRAL: u16 = 11;
pub const PURGATORY: u16 = 23;
/// The Mage's other spells: the teleport, `PHASEN`; the water form, `WASSERFORM`; the flesh to
/// stone, `FLEISCHSTEIN`; and the ring of frost, `FROSTRING`.
pub const TELEPORT: u16 = 1;
pub const WATER_FORM: u16 = 4;
pub const STONE: u16 = 25;
pub const FROST_RING: u16 = 35;
/// The Mage's banishing circle (`BANNKREIS`, `0x522DE3`).
pub const BANISHING: u16 = 16;

/// The Wood Elf's spells: the speed, the bubble, the thorns, the plant cage, the lost souls and
/// the plants' healing.
pub const SPEED: u16 = 37;
pub const BUBBLE: u16 = 38;
pub const THORNS: u16 = 39;
pub const CAGE: u16 = 40;
pub const SOULS: u16 = 41;
pub const PLANT_HEAL: u16 = 42;

/// The Mage's other attacking spells: the hail of meteors, `METEORITENHAGEL`; the whirlwind,
/// `WIRBELWIND`; the chain lightning, `BLITZSCHLAG`; and the ice splinters, `EISSPLITTER`.
pub const METEORS: u16 = 26;
pub const WHIRLWIND: u16 = 29;
pub const CHAIN: u16 = 33;
pub const SPLINTERS: u16 = 34;

/// How many objects of `spell` at the level `level` (`0x4D26E0`, the factor 1): the meteors' and
/// the splinters' ratio of their values 0 and 1, the whirlwind's value 0, each from 1 to 20.
pub fn count(spell: &Spell, level: u32) -> u32 {
    let n = match spell.id {
        METEORS | SPLINTERS => ratio(spell, 0, 1, level),
        // The thorns' and the souls' value 0 over their value 2, held at 10 and 8.
        THORNS | SOULS => ratio(spell, 0, 2, level),
        // A cage for five of the value 0's seconds (`0x52634B`).
        CAGE => value(spell, 0, level).min(20) / 5,
        _ => value(spell, 0, level),
    };
    n.clamp(1, 20)
}

/// The Mage's skins and shields: the fire skin, `FLAMMENHAUT`; the quickening, `KATARAKT`; and
/// the gust, `WINDBOE`; the others stand below ([`SHIELD_WALL`]).
pub const FIRE_SKIN: u16 = 24;
pub const QUICKENING: u16 = 27;
pub const GUST: u16 = 28;

/// The Mage's other shields: the shield wall, `SCHILDWALL`, and the mana's spring, `AUE`.
pub const SHIELD_WALL: u16 = 30;
pub const SPRING: u16 = 31;

/// The Dwarf's spells: the greed, the mines, the burrowing, the dwarven armour and the dwarven
/// steel.
pub const GREED: u16 = 55;
pub const MINES: u16 = 56;
pub const BURROWING: u16 = 57;
pub const ARMOUR: u16 = 58;
pub const STEEL: u16 = 59;

/// The Daemon's spells: the hell disk, the call of death, the force of hell, the hellfire, the
/// tentacles, the choir and the fear.
pub const DISK: u16 = 60;
pub const DOOM: u16 = 62;
pub const FORCE: u16 = 63;
pub const HELLFIRE: u16 = 64;
pub const TENTACLES: u16 = 65;
pub const CHOIR: u16 = 66;
pub const FEAR: u16 = 67;

/// Whether the objects of the spell or the art `key` ask their target's magic defence before they
/// strike it (`0x561860`, the sets' M17, #2277; docs/re/fight.md, "The rare effects"): the
/// objects' strikes of `0x5ABD80` whose cases call it, of the types 778, 790, 792, 794, 801, 804,
/// 814, 817, 820, 821, 823, 826, 831, 838, 839, 840, 847, 848, 850, 855, 867, 875, 906, 1005,
/// 1012, 1013, 1015 and 1020, and the action 2 of the objects 798, 872 and 909 (`0x5B52EE`), by
/// the spell or the art that makes them: the fireball (5, 778), the lightning (8 and 13, 798),
/// the fire spiral (11, 790), the acid (12, 792), the holy light (15, 804), the blades of light
/// (17, 814), the light (20, 817), the purgatory (23, 820), the fire skin (24, 821), the meteors
/// (26, 823), the twister (28, 826), the whirlwind (29, 831), the chain lightning (33, 872), the
/// ice splinters (34, 839), the frost ring (35, 840), the bubble (38, 847 and its burst 906), the
/// thorns (39, 848), the lost souls (41, 850), the big demons' lasers (49, 909), the goblin mages'
/// ball (53, 867), the Dwarf's mines (56, the blast 794), the hell disk (60, 1005), the demon fire
/// (64, 1015), the tentacles (65, 1013), the fear (67, 1012), the Dark Elf's bomb and poison traps
/// (1049, 794; 1052, 792) and the Dwarf's mortar (1086, the impact 1020).
/// Not the others': the pentagram (6, 782), the plant cage (40, 849), the big demons' fire (50,
/// 910 and 878), the fire bolt (52, 922), the songs from hell (66, 1011), the flames of 69 to 72,
/// the dragons' fire (923), the spit (880), the Daemon's walls of fire (1006 to 1008) and blast
/// (1168), the Dwarf's cannon's impact (1151) and the fires and smokes of the world.
pub fn warded(key: u16) -> bool {
    // The objects 838 and 855, whose cases would ask it too, strike nothing in play
    // (docs/re/arts.md, "The flash 838 and the spider arrow's smoke 855").
    matches!(
        key,
        FIREBALL
            | 8
            | LIGHTNING
            | SPIRAL
            | 12
            | HOLY_LIGHT
            | BLADES_OF_LIGHT
            | LIGHT
            | PURGATORY
            | 24
            | METEORS
            | 28
            | WHIRLWIND
            | CHAIN
            | SPLINTERS
            | FROST_RING
            | BUBBLE
            | THORNS
            | SOULS
            | 49
            | 53
            | MINES
            | DISK
            | HELLFIRE
            | TENTACLES
            | FEAR
            | 1049
            | 1052
            | 1086
    )
}

/// The effect by which spells are turned aside (`0x1A`; docs/re/fight.md).
pub const TURNS_SPELLS: u32 = 0x1A;

/// The Dark Elf's spellproof, whose effect [`TURNS_SPELLS`] shares a spell it turns aside among
/// the creatures hostile to its bearer ([`spellproof_share`]); any other key's only flashes.
pub const SPELLPROOF: u32 = 1046;

/// How near its bearer the creatures stand that a spellproof's spell turned aside strikes:
/// within √30,000 (`0x561860`).
pub const SHARED_WITHIN: f32 = 173.205_08;

/// What each of `count` creatures takes of a spell of the damages `damages` that a spellproof of
/// the value `value` turned aside (`0x561860` at `0x561BB5`–`0x5622DB`, #2945): the spell's
/// damages times the value shared out among them, truncated, of the kind of the largest, the
/// first of two alike (**hypothesis**: the kinds summed); none for none.
pub fn spellproof_share(damages: [f32; 4], value: f32, count: usize) -> Option<[f32; 4]> {
    let count = u16::try_from(count).ok().filter(|&n| n > 0)?;
    let kind = (0..4).fold(0, |best, kind| {
        if damages[kind] > damages[best] {
            kind
        } else {
            best
        }
    });
    let share = (damages.iter().sum::<f32>() * value / f32::from(count)).trunc();
    let mut each = [0.0; 4];
    each[kind] = share;
    Some(each)
}

/// How long the shield wall's object runs before it gives its effects, in seconds (at the
/// world's time).
pub const WALL_TIME: f32 = 1.0;

/// The effect by which the conversion holds its target (the action 7, `0x5B5BB3`), which turns
/// its sides over (`+0x1F4` bit `0x40000`, `crate::minds::Mind::turned`); the irritation's is
/// [`crate::arts::DOMINATED`].
pub const CONVERTED: u32 = 14;

/// The spells that the game makes.
pub const MADE: [u16; 48] = [
    STONE_SKIN,
    FIREBALL,
    HEALING,
    REIKI,
    SPIRAL,
    PURGATORY,
    TELEPORT,
    WATER_FORM,
    STONE,
    FROST_RING,
    BANISHING,
    crate::casts::SUMMON,
    CHANGELING,
    SPEED,
    BUBBLE,
    THORNS,
    CAGE,
    SOULS,
    PLANT_HEAL,
    METEORS,
    WHIRLWIND,
    CHAIN,
    SPLINTERS,
    LIGHTNING,
    HOLY_LIGHT,
    BLADES_OF_LIGHT,
    LIGHT,
    CRUSADERS_STRENGTH,
    HOLY_SHIELD,
    IRRITATION,
    CONVERSION,
    FIRE_SKIN,
    QUICKENING,
    GUST,
    SHIELD_WALL,
    SPRING,
    GREED,
    MINES,
    BURROWING,
    ARMOUR,
    STEEL,
    DISK,
    DOOM,
    FORCE,
    HELLFIRE,
    TENTACLES,
    CHOIR,
    FEAR,
];

/// The spells that a cast refuses while an effect keyed by the spell holds on its target, the
/// caster for the launch types 0 and 5 or without a creature for its target (`0x51D840` at
/// `0x51DA76`, `0x582B00`), a hero's or a creature's alike: their effect `0x22` among them (the
/// spells 2 to 37 by the byte table `0x51E040`, 47 to 63 by `0x51E06C`, 40, 41, 65 and 72 by
/// their own tests; #3237).
const LOCKED: [u16; 28] = [
    2, 3, 17, 18, 19, 20, 21, 22, 24, 25, 27, 28, 30, 31, 32, 37, 40, 41, 47, 55, 56, 57, 58, 59,
    62, 63, 65, 72,
];

/// The arts whose launch test asks their target's level, at the order's own target of the
/// launch type 1 (`0x51D840` at `0x51D90D`): the spells 19, the flesh to stone 25, 36 and the
/// plant cage 40, and the Vampiress's master's bite 1031.
const LEVEL_TESTED: [u16; 5] = [19, STONE, 36, CAGE, 1031];
/// That test's factor of a boss's level (`0x8910C8`) and of the caster's (`0x890E94`).
const LEVEL_TEST_BOSS: f32 = 1.3;
const LEVEL_TEST_CASTER: f32 = 0.4;

/// Whether the launch test admits the art `spell` of the level `level`, made by a caster of the
/// level `caster`, at a target of the level `target`, a boss or not (`0x51D840` at
/// `0x51D90D`–`0x51D9DD`, #3239): for the arts [`LEVEL_TESTED`], the target's level, a boss's
/// times 1.3 and truncated, at most `0.4·caster + 5·level`; any other art always.
pub fn level_admits(spell: u16, (target, boss): (u32, bool), (caster, level): (u32, u32)) -> bool {
    if !LEVEL_TESTED.contains(&spell) {
        return true;
    }
    let target = if boss {
        (f64::from(target) * f64::from(LEVEL_TEST_BOSS)).trunc()
    } else {
        f64::from(target)
    };
    target <= f64::from(caster).mul_add(f64::from(LEVEL_TEST_CASTER), f64::from(5 * level))
}

/// The keys whose effects refuse a cast of `spell` while one holds on its target: the spell
/// itself, for the spells that last; none for another.
pub fn locked_by(spell: u16) -> &'static [u16] {
    match LOCKED.iter().position(|&locked| locked == spell) {
        Some(at) => &LOCKED[at..=at],
        None => &[],
    }
}

/// How long the crusader's strength's object runs before it gives its effects, in seconds
/// (its update `0x7853E0`, then the action 6): the stone skin's float ([`SHIELD_TIME`]), at the
/// world's time, as its clock takes no cast's rate.
pub const STRENGTH_TIME: f32 = SHIELD_TIME;

/// The effect that the objects of 17 and 20 give their bearer for their time, the Dwarf's
/// armour 58 its target and the mines' sign 56 its caster for the sign's life ([`MINES_LOCK`]),
/// keyed by the spell (`0x784C90`, `0x7850D0`, `0x5A5848`): a lock that the order's test reads
/// (docs/re/arts.md, "The effects", 35); and the Dark Elf's object 869 his, keyed by 1044, for
/// its life (`GUI_MOVE_SOULCATCHER`, [`crate::arts::soulcatcher`]).
pub const BORNE: u32 = 35;

/// How long the mines' sign gives its caster [`BORNE`] keyed by [`MINES`], in seconds
/// (`0x5A5848`): longer than any sign lives, its going taking it off (`sdk_DESTROY`, `0x5FBDB0`
/// at `0x5FBE91`).
pub const MINES_LOCK: f32 = 10_000.0;

/// How often an object that strikes about itself strikes, in seconds: the cooldown its case of
/// the hits sets (`+0x11C`, counted down by the update).
pub const BEAT: f32 = 1.0;

/// An object that strikes about itself once a [`BEAT`] while it lives: the creatures hostile to
/// its caster, alive, nearer it than its reach and their size, and of the `Creature.pak` classes
/// `classes` where it names some.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub reach: f32,
    pub classes: &'static [u8],
    /// Whether it follows its bearer, else stands where it was made.
    pub follows: bool,
}

/// The object of `spell` that strikes about itself (`0x5ABD80`): the holy light's 804 at its
/// point within 150 (`0x5AC972`), the blades of light's 814 about its bearer within 110
/// (`0x5ACCB1`), the light's 817 about its bearer within 200, of the classes 5, 9 and 11 alone,
/// the undead, the demons and the ghosts by their models' names (`0x5ADA5F`).
pub fn area(spell: u16) -> Option<Area> {
    match spell {
        HOLY_LIGHT => Some(Area {
            reach: 150.0,
            classes: &[],
            follows: false,
        }),
        BLADES_OF_LIGHT => Some(Area {
            reach: 110.0,
            classes: &[],
            follows: true,
        }),
        LIGHT => Some(Area {
            reach: 200.0,
            classes: &[5, 9, 11],
            follows: true,
        }),
        // The fire skin's 821 about its bearer within its size, 120 (`0x5AD3E1`), and the
        // gust's 826 within 125 (`0x5ACEBA`).
        FIRE_SKIN => Some(Area {
            reach: 120.0,
            classes: &[],
            follows: true,
        }),
        GUST => Some(Area {
            reach: 125.0,
            classes: &[],
            follows: true,
        }),
        _ => None,
    }
}

/// The effects that turn arrows and spells aside, which the objects of the fire skin, the gust
/// and the shield wall give their bearer as they start, keyed by the spell, of the level `level`,
/// for the value 0 at its level ([`crate::arrows::DEFLECTION`] for the three, and
/// [`TURNS_SPELLS`] for the shield wall; `0x78BE10`, `0x788D90`, `0x78B040`); none for another
/// spell. Their whole value, the system's `+0xAC`, is left out (**hypothesis**: the object's id).
pub fn turning(spell: &Spell, level: u32) -> Vec<(Effect, f32)> {
    let ids: &[u32] = match spell.id {
        FIRE_SKIN | GUST => &[crate::arrows::DEFLECTION],
        SHIELD_WALL => &[crate::arrows::DEFLECTION, TURNS_SPELLS],
        _ => &[],
    };
    let seconds = to_f32(value(spell, 0, level));
    ids.iter()
        .map(|&id| {
            let effect = Effect {
                id,
                whole: 0,
                value: 0.0,
                art: u32::from(spell.id),
                level: u16::try_from(level).unwrap_or(u16::MAX),
            };
            (effect, seconds)
        })
        .collect()
}

/// Whether the object of `spell` gives its bearer the effect [`BORNE`].
pub fn borne(spell: u16) -> bool {
    matches!(spell, BLADES_OF_LIGHT | LIGHT)
}

/// How long the lightning's sight lasts, in seconds (its particles, **estimate**).
pub const LIGHTNING_SHOWS: f32 = 0.25;

/// The effect by which the executor marks a spell that lasts on its bearer (`0x22`,
/// `0x539E70`), of no value, keyed by the spell, for its value 0 at its level; no code reads it
/// by its id: it acts by its key alone.
pub const LASTS: u32 = 0x22;

/// How long the stone skin's shield runs before it gives its effects, in seconds of its clock,
/// which runs at the frame's time times the cast's rate (its system's update, the action 6), and
/// the water form's and the quickening's (`0x8912CC`; their strikes of light,
/// `particles::LightStrike`).
pub const SHIELD_TIME: f32 = 1.6;

/// Whether the game makes the spell `spell`.
pub fn made(spell: u16) -> bool {
    MADE.contains(&spell)
}

/// The slot of the clip that a hero on foot plays for the spell `spell` (`0x522030`): its list's,
/// 154 to 164, as a creature's of no type of its own casts it ([`crate::casts::clip`], #2324).
pub fn slot(spell: u16) -> u16 {
    crate::casts::clip(spell, 0, false)
}

/// The slot of the clip that a rider plays for the spell `spell` (`0x522030`, a creature of
/// `+0x14` bit 2 with a mount): 199 for the spells 1, 2, 4, 7, 21, 22, 24, 27, 30 to 32, 37 and
/// 42, 197 for every other (#2302).
pub fn riding_slot(spell: u16) -> u16 {
    match spell {
        1 | 2 | 4 | 7 | 21 | 22 | 24 | 27 | 30..=32 | 37 | 42 => 199,
        _ => 197,
    }
}

/// The share of its clip still to play below which the spell `spell` acts (`0x521D60`, its
/// doubles by the spell): 0.66 for the fireball, 0.56 for the stone skin (2), 0.5 for the
/// healing (7), 0.35 for the regeneration (32); none for 9 and 10, whose case acts otherwise
/// (not read), nor for the spells it does not know (44 to 48, 51, 54 and 68).
pub fn share(spell: u16) -> Option<f32> {
    Some(match spell {
        1 => 1.0,
        3 | 42 | 43 | 57 => 0.9,
        14 | 35 | 37 | 39 | 40 => 0.8,
        50 => 0.78,
        34 => 0.73,
        11 | 24 | 38 => 0.7,
        5 | 29 | 52 | 53 => 0.66,
        15 | 33 => 0.65,
        49 => 0.64,
        6 | 23 => 0.6,
        2 | 4 | 16 | 18 | 19 | 27 => 0.56,
        7 | 8 | 12 | 13 | 26 | 28 | 41 | 55 | 56 | 58 | 61 | 63..=67 | 72 => 0.5,
        69 => 0.44,
        17 | 20 | 21 | 22 | 25 | 30 | 31 | 32 | 36 => 0.35,
        59 | 60 | 71 => 0.2,
        62 => 0.1,
        70 => 0.95,
        _ => return None,
    })
}

/// How much of its clip still to play at which a cast that has acted goes back to standing, in
/// seconds (`0x521D60`'s sub-state 4).
pub const STANDS_WITHIN: f32 = 0.3;

/// What a spell's cast turns its caster to as it starts, at once and before its clip
/// ([`turn`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    /// The order's target where it has one, at its place of that tick, else the order's point.
    Target,
    /// The order's point, whatever the target.
    Point,
}

/// What the spell `spell`'s cast turns its caster to as it starts, each in its own case of the
/// cast before its clip (`0x51E110`, its jump table `0x521C34`; docs/re/arts.md, "The spells'
/// cast"): the fireball, 8, the whirlwind 29 and 52 to the target, else the point; 3, 6, 12, 13,
/// 15, 18, 19, 23, 25, 26, 33, 34, 38 to 40, 42, 43, 49, 50, 53 and 69 to 71 to the point, 13 and
/// 33 only with a target, which their launch type 1 asks; every other none, its caster left
/// facing as it faced.
pub fn turn(spell: u16) -> Option<Turn> {
    match spell {
        5 | 8 | 29 | 52 => Some(Turn::Target),
        3
        | 6
        | 12
        | 13
        | 15
        | 18
        | 19
        | 23
        | 25
        | 26
        | 33
        | 34
        | 38..=40
        | 42
        | 43
        | 49
        | 50
        | 53
        | 69..=71 => Some(Turn::Point),
        _ => None,
    }
}

/// Whether the spell `spell` turns its caster again as it acts, to its target's place of that
/// tick where the order has a target (`0x522480`, its case at `0x5235D1`): the fireball alone.
pub fn turns_at_act(spell: u16) -> bool {
    spell == FIREBALL
}

/// The most objects' ids that a spell reserves, the count of an id that no case of `0x4D2350`
/// names, and the size of the list that holds them (`+0x263`).
pub const MOST_OBJECTS: u32 = 20;

/// The count of objects' ids that the spell or art `id` reserves as it starts, by its id alone
/// (`0x4D2350`, its jump table `0x4D239C`; docs/re/arts.md, "The spells' cast"), which a creature
/// keeps as its dodge's word ([`crate::minds::Mind::counts`]): of the arts of 1000 or more, 1 for
/// the Seraphim's 1018 and 0 for the others; [`MOST_OBJECTS`] for 0, 73 to 999 and the spells
/// that make many.
pub fn objects(id: u16) -> u32 {
    match id {
        1018 => 1,
        4 | 25 | 27 | 28 | 1000.. => 0,
        2 | 3 | 6..=8 | 12 | 13 | 15 | 17..=24 | 30..=32 | 38 | 42 | 52 | 53 | 55..=60 | 64 => 1,
        1 | 37 | 63 => 2,
        5 => 3,
        11 => 5,
        16 | 35 => 9,
        _ => MOST_OBJECTS,
    }
}

/// The fireball's speed in units a second at its level `level` (its particle system's start,
/// `0x76BE80`): 150 + 10·L for a `hero`'s cast (`+0xA9` 0, `0x76BEF0`), 130 + 8·L for any other
/// caster's (`0x76BF05`, #3259), at most 500.
pub fn fireball_speed(level: u32, hero: bool) -> f32 {
    let level = to_f32(level);
    let speed = if hero {
        150.0 + 10.0 * level
    } else {
        130.0 + 8.0 * level
    };
    speed.min(500.0)
}

/// The fireball's most time in seconds at its level `level` (`0x76BE80`): 2 + 0.5·L.
pub fn fireball_life(level: u32) -> f32 {
    2.0 + 0.5 * to_f32(level)
}

/// Whether the executor gives the bearer of the spell `spell` the effect [`LASTS`] (`0x522480`;
/// docs/re/arts.md, "The spells' executor").
pub fn lasts(spell: u16) -> bool {
    matches!(
        spell,
        2 | 17 | 21 | 22 | 24 | 27 | 28 | 30 | 31 | 32 | 37 | 41
    )
}

/// The record's value `a` at the level `level` over its value `b`, truncated and held at the cap
/// of `a`, or the value `a` alone where `b` is 0 (`0x4D26E0`): how many objects some spells make.
pub fn ratio(spell: &Spell, a: usize, b: usize, level: u32) -> u32 {
    let raw = |j: usize| {
        let [base, step] = spell.values[j].map(u32::from);
        base + step * level
    };
    let whole = match raw(b) {
        0 => raw(a),
        b => raw(a) / b,
    };
    match spell.caps[a] {
        0 => whole,
        cap => whole.min(u32::from(cap)),
    }
}

/// The record's value `j` at the level `level`, `base + step·L`, held at its cap where it has
/// one (`0x4D26B0`).
pub fn value(spell: &Spell, j: usize, level: u32) -> u32 {
    let ([base, step], cap) = (spell.values[j], spell.caps[j]);
    let value = u32::from(base) + u32::from(step) * level;
    if cap > 0 {
        value.min(u32::from(cap))
    } else {
        value
    }
}

/// How long a thorn of the spell `spell` at the level `level` stands after its rise, a hero's or
/// a creature's: the record's value 1 at the level, or [`CREATURE_THORNS`] (`0x799640`).
pub fn thorn_stands(spell: &Spell, level: u32, hero: bool) -> f32 {
    if hero {
        to_f32(value(spell, 1, level))
    } else {
        CREATURE_THORNS
    }
}

/// How long the flesh to stone or the plant cage of the record `spell` at the level `level`
/// holds its target in whole seconds, a hero's or a creature's: the record's value 0 at the
/// level, or [`CREATURE_HOLDS`] (the action 7, `0x5B5CC8`).
pub fn holds(spell: &Spell, level: u32, hero: bool) -> u32 {
    if hero {
        value(spell, 0, level)
    } else {
        CREATURE_HOLDS
    }
}

/// How long a thorn of the spell `spell` at the level `level` strikes, a hero's or a creature's:
/// its rise, its seconds ([`thorn_stands`]) and its sink (`0x798E50`).
pub fn thorn_seconds(spell: &Spell, level: u32, hero: bool) -> f32 {
    thorn_stands(spell, level, hero) + 2.0 * THORN_RISES
}

/// How long a tentacle of the spell `spell` at the level `level` strikes: the record's value 1 at
/// the level, then its sink (`0x7B1990`, `0x7B1480`).
pub fn tentacle_seconds(spell: &Spell, level: u32) -> f32 {
    to_f32(value(spell, 1, level)) + TENTACLE_SINKS
}

/// The effect [`LASTS`] of the spell `spell` at the level `level`, with its seconds.
pub fn lasting(spell: &Spell, level: u32) -> (Effect, f32) {
    let effect = Effect {
        id: LASTS,
        whole: 0,
        value: 0.0,
        art: u32::from(spell.id),
        level: 0,
    };
    (effect, to_f32(value(spell, 0, level)))
}

/// What an object's action 6 gives its target (`0x5B2600`; docs/re/arts.md, "The objects'
/// actions"): each of the record's pairs from the attack's on whose `base + step·L` is not 0, an
/// effect for the value 0 at the level in seconds, keyed by the spell: the attack's and the
/// defence's multipliers (the effects 1 and 2) of a hundredth of it, the four resistances (7 to
/// 10) of it, the speeds (28) of 1 plus a hundredth, the arts' regeneration speeds (11) and the
/// regeneration (12) of a hundredth.
pub fn effects(spell: &Spell, level: u32) -> Vec<(Effect, f32)> {
    let seconds = to_f32(value(spell, 0, level));
    (4..13)
        .filter_map(|pair| {
            let [base, step] = spell.effects[pair].map(u32::from);
            let of = to_f32(base + step * level);
            if of == 0.0 {
                return None;
            }
            let (id, value) = match pair {
                4 => (1, of / 100.0),
                5 => (2, of / 100.0),
                6..=9 => (u32::try_from(pair).ok()? + 1, of),
                10 => (28, 1.0 + of / 100.0),
                11 => (11, of / 100.0),
                _ => (12, of / 100.0),
            };
            let effect = Effect {
                id,
                whole: 0,
                value,
                art: u32::from(spell.id),
                level: 0,
            };
            Some((effect, seconds))
        })
        .collect()
}

/// The holy shield's effect on its bearer (its system's start `0x785DE0`, at `0x785EB8`): the
/// arrows turned aside ([`crate::arrows::DEFLECTION`]) of the level `level`, keyed by the spell,
/// for its value 0 at its level, 43 + 2·L at most 120; its whole value, the system's `+0xAC`, is
/// left out (**hypothesis**: the object's id).
pub fn holy_shield(spell: &Spell, level: u32) -> (Effect, f32) {
    let effect = Effect {
        id: crate::arrows::DEFLECTION,
        whole: 0,
        value: 0.0,
        art: u32::from(spell.id),
        level: u16::try_from(level).unwrap_or(u16::MAX),
    };
    (effect, to_f32(value(spell, 0, level)))
}

/// How long the sight of the holding spell `spell` shows on its target of the level `target`, cast
/// at the level `level` by a caster of the level `caster`: the value 0 at its level times the
/// irritation's factor of [`holding`], untruncated and not scaled by `5L/M` (816's and 806's
/// starts, `0x77FA60`, `0x782EF0`).
pub fn holding_sight(spell: &Spell, level: u32, caster: u32, target: u32) -> f32 {
    let factor = if spell.id == IRRITATION && caster < target {
        1.0 / to_f32(target - caster)
    } else {
        1.0
    };
    to_f32(value(spell, 0, level)) * factor
}

/// Whether the irritation or the conversion `spell` holds its target, hostile (`hostile`) and
/// alive (`alive`), of the rank `rank` and of a big type or not (`big`) (`0x524196`, `0x5242D3`):
/// neither a boss nor a champion (`+0x2B8` bit `0x40`), nor of a big type for the conversion.
pub fn holds_target(spell: u16, (hostile, alive): (bool, bool), rank: Rank, big: bool) -> bool {
    hostile
        && alive
        && !matches!(rank, Rank::Boss | Rank::Champion)
        && !(spell == CONVERSION && big)
}

/// What the holding spell `spell` gives its target of the level `target`, cast at the level `level`
/// by a caster of the level `caster` (the action 7, `0x5B5BB3` and `0x5B5EE2`): the effect
/// [`crate::arts::DOMINATED`] for the irritation, [`CONVERTED`] for the conversion, of the whole value the
/// caster's level, keyed by the spell, for `trunc(v₀·f)·min(1, 5L/M)` seconds, `v₀` the value 0
/// at its level, `M` the target's level and `f` the irritation's factor `1/(t − c)` where the
/// caster's level `c` is below the target's `t` (`0x524196`; **hypothesis**: `t` the target's
/// level), else 1; none for another spell.
pub fn holding(spell: &Spell, level: u32, caster: u32, target: u32) -> Option<(Effect, f32)> {
    let id = match spell.id {
        IRRITATION => crate::arts::DOMINATED,
        CONVERSION => CONVERTED,
        _ => return None,
    };
    let factor = if spell.id == IRRITATION && caster < target {
        1.0 / f64::from(target - caster)
    } else {
        1.0
    };
    let whole = (f64::from(value(spell, 0, level)) * factor).trunc();
    let share = (5.0 * f64::from(level) / f64::from(target.max(1))).min(1.0);
    let effect = Effect {
        id,
        whole: i32::try_from(caster).unwrap_or(i32::MAX),
        value: 0.0,
        art: u32::from(spell.id),
        level: 0,
    };
    Some((effect, narrow(whole * share)))
}

/// A number of seconds as the float the effects keep.
#[expect(
    clippy::cast_possible_truncation,
    reason = "an effect's seconds, a few hundred at most"
)]
fn narrow(seconds: f64) -> f32 {
    seconds as f32
}

/// The health that the healing's action 3 gives its target (`0x5B2600`): its value 0, 10 + 50·L,
/// times `1 + v/100`, `v` the caster's magic lore's per cent ([`crate::fight::magic_lore`]),
/// taken whole (**hypothesis**: the health added, as the record's label says).
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a health, whole and not negative, far below the integers' range"
)]
pub fn healing(spell: &Spell, level: u32, lore: f32) -> u32 {
    let health = f64::from(value(spell, 0, level)) * (1.0 + f64::from(lore) / 100.0);
    health.max(0.0) as u32
}

mod daemon;
mod dwarf;
mod mage;
mod skins;
#[cfg(test)]
mod tests;
mod wood_elf;
