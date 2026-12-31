//! The creatures' casts (docs/re/ai.md, "The creatures' spells"; #1852): which types cast which
//! spells by their marks (`0x43C540`, the fight's specials `0x4D4E50`), the band they keep from
//! their target, their deadline between two casts and the rolls of their decisions. A creature
//! does not choose from its arts' list, which `Creature.pak` leaves empty: its spells are its
//! type's. The mark 1: the mummies, the magic skeletons and the orc shaman; the mark 4's dragons
//! and big demons; the mark 8's magicians; the casters of marks of their own.
//! Here too are what the creatures of the mark 4 make as they come on (the spider's shot, the
//! dragons' fire, the spits, the giant spider's young, the crab queen's cages) and the fight's
//! other specials (docs/re/ai.md, "The Underworld's bosses' specials"): the weapon arts and the
//! traps they order, the hornets' flank and circle, the larvae's hiding, the minimummies' blink
//! and daggers, the dryads' leap, the brain-footers' stare, and the bosses' and champions'
//! keep-back.

use crate::minds::Spot;
use crate::spawning::Dice;
use crate::spells::{FIREBALL, WHIRLWIND};

/// `BLITZ_SERA`, the lightning of the mummy 03 (13).
pub const LIGHTNING: u16 = 13;
/// `METEORITENHAGEL`, the orc shaman's (26).
pub const METEORS: u16 = 26;
/// The flesh to stone (`FLEISCHSTEIN`, 25), which the mark 1's casters hold the hero with.
pub const STONE: u16 = 25;

/// What a caster of the mark 1 casts at its target (`0x4D51ED`'s path B): its spell and the
/// fireball's variant (`+0x13C`): the mummies 44, 64 and 65 `WIRBELWIND` (29), the mummy 03 (66)
/// the lightning (13), the magic skeletons 48 and 80 `FEUERBALL` (5) of the variants 1 and 2, the
/// orc shaman (67) `METEORITENHAGEL` (26); none for another type.
pub fn mark_1(creature: u32) -> Option<(u16, u8)> {
    Some(match creature {
        44 | 64 | 65 => (WHIRLWIND, 0),
        66 => (LIGHTNING, 0),
        48 => (FIREBALL, 1),
        80 => (FIREBALL, 2),
        67 => (METEORS, 0),
        _ => return None,
    })
}

/// Whether a creature of type `creature` is a dragon (`0x4D5B95`): of the mark 4 and of
/// `Creature.pak`'s class 10 (`0x426B70`), the types 52, 74, 88 and 100 to 103.
pub fn dragon(creature: u32) -> bool {
    matches!(creature, 52 | 74 | 88 | 100..=103)
}

/// How much farther than the two creatures' reach a creature of the mark 4 takes its special
/// standing (`0x4D5C9B`).
pub const SPECIAL_BAND: f32 = 400.0;

/// Whether a creature of the mark 4 standing `distance` from its target, of the two creatures'
/// reach `reach`, is within its special's band (`0x4D5C8F`): beyond the reach and nearer than
/// [`SPECIAL_BAND`] more.
pub fn in_special_band(distance: f32, reach: f32) -> bool {
    distance > reach && distance < reach + SPECIAL_BAND
}

/// Whether a creature of the mark 4 within its special's band ([`in_special_band`]) takes its
/// special, the melee's sub-state 9 (`0x4D5CA5`…`0x4D5CC7`): in two decisions of three
/// (`rand() % 3`, `roll`, not 0), and in the third where its target holds a ranged weapon or is
/// the Mage (`ranged_target`); else it fights hand to hand, too near for a dragon's meteors.
/// **Seen** for #2903: a dragon with the hero 9 cells off breathed again and again (#3263).
pub fn mark_4_special(roll: u32, ranged_target: bool) -> bool {
    !roll.is_multiple_of(3) || ranged_target
}

/// How much farther than its reach a dragon casts its meteors from.
pub const DRAGON_BEYOND: f32 = 500.0;

/// Whether a dragon casts `METEORITENHAGEL` (26) at a decision (`0x4D5B95`): farther than its
/// reach `reach` and [`DRAGON_BEYOND`] from its target, by a roll `rand() % 2` of 0 (**hypothesis**
/// for the value: one decision of two), with no deadline and no test of the way.
pub fn dragon_casts(distance: f32, reach: f32, roll: u32) -> bool {
    distance > reach + DRAGON_BEYOND && roll.is_multiple_of(2)
}

/// Whether a creature of type `creature` is a big demon (`TYPE_NPC_BIG_DEMON`, 53 and 94), of the
/// mark 4.
pub fn big_demon(creature: u32) -> bool {
    matches!(creature, 53 | 94)
}

/// The big demons' own spells (docs/re/arts.md, "The creatures' own spells"): the eye lasers
/// (49), which land the demon's own strike on its target from afar where a straight line of
/// cells reaches it, and the demon's fire (50), a homing fire whose burst lands its strike on what
/// it touches; their records hold no damage.
pub const EYE_LASERS: u16 = 49;
pub const DEMON_FIRE: u16 = 50;

/// What a big demon casts at a decision of its melee (`0x4D5B95`), standing: in one decision of
/// three (a roll `rand() % 3` of 0, `0x4D5D96`–`0x4D5E94`) with a straight way to its target
/// (`way`), the eye lasers in two cases of three (`choice`, a `rand() % 3` not 0) or the fire,
/// with no deadline; without the way, none, and it fights hand to hand at once, with no walk about
/// its target (`0x4D5E99`–`0x4D5F2D`; docs/decisions/ai.md, "A big demon without a way fights at
/// once").
pub fn big_demon_casts(roll: u32, way: bool, choice: u32) -> Option<u16> {
    (roll.is_multiple_of(3) && way).then_some(if !choice.is_multiple_of(3) {
        EYE_LASERS
    } else {
        DEMON_FIRE
    })
}

/// The distances of a big demon's casts as it comes on (`0x4E1F73`): from [`APPROACH_FROM`], the
/// eye lasers beyond [`LASERS_BEYOND`].
pub const APPROACH_FROM: f32 = 371.0;
pub const LASERS_BEYOND: f32 = 500.0;

/// What a big demon casts as it comes on to its target on its level (`0x4E0300`'s sub-state 1 at
/// `0x4E1F73`), at each tick: from [`APPROACH_FROM`] away, by a roll `rand() % 101` below 5, the
/// eye lasers beyond [`LASERS_BEYOND`], else the fire in four cases of five (`choice`, a
/// `rand() % 5` below 4) and the lasers in one.
pub fn big_demon_approaches(distance: f32, roll: u32, choice: u32) -> Option<u16> {
    approaches(distance, roll).then_some(if distance > LASERS_BEYOND || choice % 5 >= 4 {
        EYE_LASERS
    } else {
        DEMON_FIRE
    })
}

/// Whether a creature of the mark 4 that comes on to its target on its level makes its own at a
/// tick (`0x4E1F5C`): from [`APPROACH_FROM`] away, by a roll `rand() % 101` below 5.
pub fn approaches(distance: f32, roll: u32) -> bool {
    distance >= APPROACH_FROM && roll % 101 < 5
}

/// Whether a creature of type `creature` spits at the decisions of its melee too, the giant spider
/// and the killer crab queen (`0x4D5BB6`, #3706), on a roll `rand() % 3` of [`SPIT_ON`].
pub fn spits_at_decisions(creature: u32) -> bool {
    matches!(creature, GIANT_SPIDER | CRAB_QUEEN)
}
pub const SPIT_ON: u32 = 2;

/// What a creature of type `creature` makes as it comes on (`0x4E1FC4`, the melee's state 9 at
/// `0x4E3464`): the medium spider (75, `med_spider.grn`), of the mark 4, shoots the railgun's bolt
/// at its target ([`SPIDER_SHOT`], #2067), a dragon breathes its fire ([`DRAGON_FIRE`], #1964),
/// the giant spider (55) and the killer crab queen (348) spit ([`SPIT`], #2099), and the fire
/// ghoul (73) shoots a fireball ([`GHOUL_FIREBALL`], #3262).
pub fn coming_on(creature: u32) -> Option<u16> {
    if creature == crate::undead::MEDIUM_SPIDER {
        Some(SPIDER_SHOT)
    } else if creature == FIRE_GHOUL {
        Some(GHOUL_FIREBALL)
    } else if matches!(creature, GIANT_SPIDER | CRAB_QUEEN) {
        Some(SPIT)
    } else if dragon(creature) {
        Some(DRAGON_FIRE)
    } else {
        None
    }
}

/// A dragon's breath of fire as it comes on, a pseudo-spell of its FX type (`FX_DRAGONFIRE`, 852,
/// `0x4E3B40`), at the dragon's head (the FX event `0x4C`'s bone 20), of the variant of its type
/// (`particles::dragon_fire_variant`); `FIREGHUL_FLAMEBREATH` (11122) at it at a rate's factor of
/// 0.5 as it is made (`0x4E3DB9`), and again from its start (`0x77AF2D`).
pub const DRAGON_FIRE: u16 = 852;
pub const FLAME_BREATH: u32 = 11122;

/// The fire ghoul's fireball as it comes on, a pseudo-spell of the fireball's FX type (778,
/// `0x4E3A84`), and the ghoul's clip (`0x593320(0x50, …)` at `0x4E3493`): its system starts with
/// the variant 1 and the level of [`ghoul_fireball_level`], a creature's (#3262).
pub const GHOUL_FIREBALL: u16 = 778;
pub const FIRE_GHOUL: u32 = 73;
pub const GHOUL_CLIP: u16 = 0x50;

/// The level of the fire ghoul's fireball, of the ghoul's level `level`: a fifth of it, truncated,
/// none at 0 (**seen** in the running original for #3262: the ghouls of the levels 10, 30 and 60
/// shot it at 2, 6 and 12, and one of the level 1 shot none).
pub fn ghoul_fireball_level(level: u32) -> Option<u32> {
    Some(level / 5).filter(|&level| level > 0)
}

/// The spider's shot, a pseudo-spell of the railgun's FX type (`FX_RAILGUN`, 801), the clip's slot
/// it plays (`0x593320(0x4F, …)`, the dragons' fire's too), and its sounds as it shoots
/// (`0x4E369E`): in four cases of five
/// (`rand() % 5` below 4) one of `GIANTSPIDER_FOOTSTEPS01`, `02`, `03` and `04`, at a rate's factor
/// of 0.5.
pub const SPIDER_SHOT: u16 = 801;

/// How little of its standing clip's loop must be left at a world tick for the medium spider's
/// shot to end, and the ticks after it before it decides again (the attack action's sub-state 5,
/// `0x4E55FD`–`0x4E574D`, then the sub-states 10 and 6; docs/re/ai.md, "What paces its shots",
/// #3697).
pub const SHOT_ENDS_BELOW: f32 = 0.05;
pub const SHOT_TICKS_AFTER: u8 = 2;

/// Whether the medium spider's shot ends at a world tick at which `left` of its standing clip's
/// current loop is left, none where the clip has ended: below [`SHOT_ENDS_BELOW`] (**seen**: shots
/// in pairs some 0.32 s apart, then 0.85 to 10.5 s, about one in 1.4 s, #3697).
pub fn shot_ends(left: Option<f32>) -> bool {
    left.is_none_or(|left| left < SHOT_ENDS_BELOW)
}

/// The roll `rand() % 3` on which the medium spider of a group shoots [`SPIDER_SHOT`] at a decision
/// of its melee; one of no group shoots at each (`0x4D4E50`'s mark 4, its branch `0x4D5BD9`;
/// docs/re/ai.md, "Its melee is its shot", #3697).
pub const SPIDER_SHOOTS_ON: u32 = 2;
pub const SPIDER_SHOT_CLIP: u16 = 0x4F;
pub const SPIDER_SHOT_SOUNDS: [u32; 4] = [1248, 1249, 1242, 1243];

/// The sound of the spider's shot of the roll `roll` (`rand() % 5`), none for 4.
pub fn spider_shot_sound(roll: u32) -> Option<u32> {
    SPIDER_SHOT_SOUNDS
        .get(usize::try_from(roll % 5).ok()?)
        .copied()
}

/// The spit of the giant spider and the killer crab queen, a pseudo-spell of its FX type
/// (`FX_SPIDERPUKE`, 880, #2099; docs/re/effects.md, "The creatures' spit"): they take the melee's
/// state 9 as they come on, play [`SPIDER_SHOT_CLIP`] and spit once as the clip's share left falls
/// below 0.6 (`0x4E4CF0`'s sub-state 5, the double `0x890F48`), at [`SPIT_AT`] of it.
pub const SPIT: u16 = 880;
pub const GIANT_SPIDER: u32 = 55;
pub const CRAB_QUEEN: u32 = 348;
pub const SPIT_AT: f32 = 0.4;

/// Whether a creature of type `creature` is the eiterblume (186) or its spinneling (333).
pub fn flowers(creature: u32) -> bool {
    matches!(creature, 186 | 333)
}

/// The flowers' clip of their spit (`0x4E34D6`), and the share of it at which they spit: the
/// share left below 0.475 (the double `0x890F40`).
pub const FLOWERS_CLIP: u16 = 0x91;
const FLOWERS_SPIT_AT: f32 = 0.525;

/// The share of the clip at which a creature of type `creature` spits ([`SPIT_AT`], the
/// flowers' later).
pub fn spit_at(creature: u32) -> f32 {
    if flowers(creature) {
        FLOWERS_SPIT_AT
    } else {
        SPIT_AT
    }
}

/// What a flower does at a decision of its melee (the fight's specials `0x4D9674`), its target
/// `distance` away and its reach `reach`: nearer than one and a half reaches, truncated, it fights
/// in melee ([`Flower::Melee`]); else nearer than 400 it spits by a roll `rand() % 7` (`roll`) of 1,
/// and stands otherwise; nearer than 800 it leaps at its target by the same roll (the art 1043,
/// the Dark Elf's panther's leap), and stands otherwise; farther it stands. It never walks to its
/// target from beyond its melee.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flower {
    Melee,
    Spits,
    Leaps,
    Stands,
}

/// The flowers' leap, the Dark Elf's panther's leap (1043, `GUI_MOVE_PANTHER`) as a pseudo-spell of
/// their casts (#2231): ordered at the hero (`0x4D9674`), made by the Dark Elf's executor
/// (`0x506770`), its clip their slot 144 (`0x50A02D`, not the hero's 182), its leap as its clip's
/// share left falls below 0.7 (`arts::PANTHER_LEAPS`), along an arc three times as high as a
/// hero's (`0x507DC9`, the float `0x890768`) in half its clip's time, `SPELL_TURBOBOOST` at
/// the flower at the rate's factor 0.5; no strike.
pub const FLOWER_LEAP: u16 = 1043;
pub const FLOWER_LEAP_CLIP: u16 = 144;
pub const FLOWER_LEAP_HIGHER: f32 = 3.0;
pub const FLOWER_LEAP_SOUND: u32 = 2081;

/// The flowers' distances of the spit and of the leap (`0x4D9674`).
pub const FLOWER_SPITS_WITHIN: f32 = 400.0;
pub const FLOWER_LEAPS_WITHIN: f32 = 800.0;

/// Whether a flower `distance` from its target, of the reach `reach`, fights in melee, which
/// draws no roll.
pub fn flower_melee(distance: f32, reach: f32) -> bool {
    distance < (1.5 * reach).floor()
}

/// What a flower does beyond its melee by the roll `roll` (`rand() % 7`, [`Flower`]).
pub fn flower(distance: f32, roll: u32) -> Flower {
    let wins = roll % 7 == 1;
    if distance < FLOWER_SPITS_WITHIN && wins {
        Flower::Spits
    } else if (FLOWER_SPITS_WITHIN..FLOWER_LEAPS_WITHIN).contains(&distance) && wins {
        Flower::Leaps
    } else {
        Flower::Stands
    }
}

/// The killer crab queen's cages as it spits (`0x4E58EF`): by an odd `rand()` with a target, ten
/// objects 849 at the target's place, the plant cage (40) of the level `⌊L/3⌋`, at least 1, which
/// hold the target 3 s as a creature's cage does and strike nothing; `HELF_PFLANZENKONTROLLE` at
/// the first and the sixth.
pub const CRAB_CAGES: u32 = 10;
pub const CRAB_CAGES_HOLD: f32 = 3.0;

/// Whether the crab queen drops its cages on its target by the roll `roll` (`rand()`).
pub fn crab_cages(creature: u32, roll: u32) -> bool {
    creature == CRAB_QUEEN && roll & 1 == 1
}

/// The giant spider's young (`TYPE_NPC_MED_SPIDER`, 75), which it makes in place of its spit.
pub const YOUNG_SPIDER: u32 = 75;

/// Whether a spitter of type `creature` makes its young in place of its spit (`0x4E5A2A`): the
/// giant spider, where the spit's first roll `rand() % 3`, `roll`, is 2, in a game of one player.
pub fn bears_young(creature: u32, roll: u32) -> bool {
    creature == GIANT_SPIDER && roll % 3 == 2
}

/// How many young the giant spider makes (`0x4E5A2A`): a count from −1 rises by one at each, and
/// it stops once the count is above a roll `rand() % 3` (`roll`): two always, a third in two cases
/// of three, a fourth in one of three of those.
pub fn young(mut roll: impl FnMut() -> u32) -> u32 {
    let mut made = 0;
    loop {
        made += 1;
        if made > roll() % 3 + 1 {
            return made;
        }
    }
}

/// A young spider's level, of its mother's `level`: half of it, truncated, and one (`0x549500`).
pub fn young_level(level: u32) -> u32 {
    level / 2 + 1
}

/// How far ahead of the spitter, along its facing, its spit lands, in the models' units, of a
/// unit roll `unit` (`0x4E5B3B`): 300 + 100·U.
pub fn spit_reach(unit: f32) -> f32 {
    300.0 + 100.0 * unit
}

/// The spit's sounds as it is spat (`SOUND_FX_SPIDER_PUKE01` to `04`, its start `0x77B700`) and as
/// it lands (`SOUND_FX_SPIDER_PUKEIMPACT01` to `04`, its run `0x77B180`), each one of four by a
/// roll `rand() % 5` and none for 4, at the rate's factor `0.4 + 0.2·U`.
pub const SPIT_SOUNDS: [u32; 4] = [11227, 11228, 11229, 11230];
pub const SPIT_LANDS: [u32; 4] = [11231, 11232, 11233, 11234];

/// The sound of `sounds` of the roll `roll` (`rand() % 5`), none for 4.
pub fn spit_sound(sounds: [u32; 4], roll: u32) -> Option<u32> {
    sounds.get(usize::try_from(roll % 5).ok()?).copied()
}

/// The marks that a spit lays where it lands (779, `0x5B33AB`, `0x4271E0`): the green blood's of the
/// giant spider's gib set for the spiders' spit, the red blood's for the crab queen's, one of six
/// by a roll `rand() % 6`; each of a half side of 50, held 30 s.
pub const SPIT_MARKS: [[&str; 6]; 2] = [
    [
        "FX_BLOOD01_G",
        "FX_BLOOD02_G",
        "FX_BLOOD03_G",
        "FX_BLOOD04_G",
        "FX_BLOOD05_G",
        "FX_BLOOD06_G",
    ],
    [
        "FX_BLOOD01",
        "FX_BLOOD02",
        "FX_BLOOD03",
        "FX_BLOOD04",
        "FX_BLOOD05",
        "FX_BLOOD06",
    ],
];
pub const SPIT_MARK_HALF: f32 = 50.0;
pub const SPIT_MARK_HOLDS: f32 = 30.0;

/// The homing fires (docs/re/arts.md, "The creatures' own spells"; the object update's flag
/// `0x10000`): held at the caster's hand for their charge, then flying at [`HOMING_SPEED`] a second
/// toward their target for [`HOMING_FLIGHT`] seconds, turning by at most [`HOMING_TURN`] radians a
/// second; the demon's fire charges [`DEMON_FIRE_CHARGE`] seconds and is of the size
/// [`DEMON_FIRE_SIZE`].
pub const HOMING_SPEED: f32 = 250.0;
pub const HOMING_FLIGHT: f32 = 5.0;
pub const HOMING_TURN: f32 = 3.0;
pub const DEMON_FIRE_CHARGE: f32 = 2.5;
pub const DEMON_FIRE_SIZE: f32 = 70.0;

/// The slot of a spell's cast that no list names, Anducar's and his demon's always (`0x522030`).
pub const CAST_SLOT: u16 = 154;

/// The clip's slot that a creature of type `creature` casts the spell `spell` with, on foot
/// (`0x522030`): by the spell, a few types their own, the dragons (`dragon`, `Creature.pak`'s
/// class 10) always 81, Anducar (182) and his demon (183) always 154. A trap's is its model's
/// ([`trap_clip`]).
pub fn clip(spell: u16, creature: u32, dragon: bool) -> u16 {
    if spell == SPIT && flowers(creature) {
        return FLOWERS_CLIP;
    }
    if spell == FLOWER_LEAP {
        return FLOWER_LEAP_CLIP;
    }
    if spell == GHOUL_FIREBALL {
        return GHOUL_CLIP;
    }
    if matches!(spell, SPIDER_SHOT | DRAGON_FIRE | SPIT) {
        return SPIDER_SHOT_CLIP;
    }
    if dragon {
        return 81;
    }
    if matches!(creature, 182 | 183) {
        return CAST_SLOT;
    }
    let ice = matches!(creature, 140 | 146);
    match spell {
        1 | 2 | 4 | 16 | 18 | 27 | 35 => 163,
        3 | 8 | 14 | 42 => 160,
        5 | 29 | 33 | 37 | 41 | 58 | 59 | 61 | 64 | 65 => 155,
        6 => 164,
        7 | 12 | 36 => 161,
        11 | 55 => 156,
        13 | 15 | 22 if ice => 147,
        13 | 28 | 40 | 56 | 66 => 158,
        17 if creature == 141 => 154,
        26 if creature == 183 => 154,
        17 | 20 | 21 | 22 | 25 | 26 | 30..=32 | 34 => 157,
        19 | 39 => 159,
        24 | 38 => 162,
        49 => 144,
        50 => 145,
        53 => 84,
        _ => CAST_SLOT,
    }
}

/// The band a caster of the mark 1 keeps from its target (`0x4E0300`'s sub-state 1): it walks to
/// [`BAND_POINT`] from its target where it stands nearer than [`BAND_NEAR`] after it was ordered
/// a cast, or farther than [`BAND_FAR`], while its decisions on its casting path stay below
/// [`BAND_MOVES`] (`+0x12A`; the entry's `0x4D5508`, `0x4D5515`, the walk's `0x4E1BC7`).
pub const BAND_NEAR: f32 = 240.0;
pub const BAND_POINT: f32 = 270.0;
pub const BAND_FAR: f32 = 300.0;
pub const BAND_MOVES: u8 = 25;

/// Whether a caster at `distance` from its target walks back into its band, `ordered` a cast
/// before, `moves` its decisions on its casting path in this fight, this one counted, its clips'
/// factor `time` ([`unslowed`]).
pub fn leaves_band(distance: f32, ordered: bool, moves: u8, time: f32) -> bool {
    moves < BAND_MOVES
        && unslowed(time)
        && ((distance < BAND_NEAR && ordered) || distance > BAND_FAR)
}

/// The clips' factor (`+0x2C9`) at or below which a caster takes no band's walk, and the black
/// magician 10 no blink (the float at `0x8907DC`).
pub const SLOWED_TO: f32 = 0.1;

/// Whether a caster whose clips' factor (`+0x2C9`, its time's, `crate::fight::time_factor`) is
/// `time` stands above [`SLOWED_TO`], so that it may walk into its band or blink
/// (`0x4D54FD`–`0x4D5543`, `0x4D61F8`–`0x4D622E`, `0x4D71CB`–`0x4D71F9`, `0x4D7209`–`0x4D7225`).
pub fn unslowed(time: f32) -> bool {
    time > SLOWED_TO
}

/// How far about its target a caster runs to where it neither casts nor keeps its band.
pub const STROLL: f32 = 280.0;

/// How many world's ticks a caster of the mark 1 stands facing its target after a decision that
/// orders no cast (`+0x129`), before it decides again.
pub const STANDS: u8 = 10;

/// The seconds of the real clock until a caster may cast again (`0x4D4670(1)`, the deadline
/// `+0x24D`): `⌊(6 + roll + hostiles) · (1 − level / 300) · b⌋`, `roll` a `rand() % 3`,
/// `hostiles` the hero's hostiles of the marks 8 and `0x200` fighting hand to hand, `b` 0.8 for a
/// boss or a champion (`elite`), else 1.
pub fn deadline(level: u32, elite: bool, hostiles: u32, roll: u32) -> u32 {
    let base = f64::from(6 + roll % 3 + hostiles);
    let level = 1.0 - f64::from(level) / 300.0;
    let elite = if elite { 0.8 } else { 1.0 };
    whole((base * level * elite).floor())
}

/// The deadline a creature is made with (`0x52DFDF`) and that a knock's slide leaves at its end
/// (`0x594F02`): a second of the real clock before any, passed at once ([`deadline_passed`]).
pub const NO_DEADLINE: f64 = -1.0;

/// Whether a caster's deadline `deadline`, whole seconds of the real clock, has passed at `now`,
/// the real clock's seconds: below the whole seconds of the moment (`0x4D5622`, `0x4D57CF`,
/// `0x4D939B`), so that a wait of [`deadline`]'s `D` s passes `D` to `D + 1` s after its renewal.
pub fn deadline_passed(deadline: f64, now: f64) -> bool {
    deadline < now.floor()
}

/// Whether a caster of the mark 1 casts at a decision (`0x4D51ED`): a roll `rand() % 3` of 2, a
/// straight way to its target, and its deadline passed.
pub fn casts(roll: u32, way: bool, deadline_passed: bool) -> bool {
    roll % 3 == 2 && way && deadline_passed
}

/// Whether a caster of the mark 1 takes its casting path at a decision rather than fighting hand
/// to hand (`0x4D51ED`): where the hero has more than one hostile and it is not the nearest, or
/// else in two cases of three (`roll` a `rand() % 3` not 0).
pub fn casting(crowded: bool, nearest: bool, roll: u32) -> bool {
    (crowded && !nearest) || !roll.is_multiple_of(3)
}

/// The distances from which a caster of the mark 1 or 8 holds the hero (`0x4D51ED`'s path A).
pub const HOLD_FROM: f32 = 400.0;
pub const HOLD_TO: f32 = 1_500.0;

/// Whether a caster of the mark 1 casts the stone (25) at the hero (`0x4D51ED`'s path A): from
/// [`HOLD_FROM`] to [`HOLD_TO`] away, a roll `rand() % (n + 1)` of 2 with `n` 3 and the hero's
/// hostiles of the marks 8 and `0x200` fighting hand to hand (`0x4D4670(2)`), its level above 5
/// and at least the hero's, the hero not held already and a straight way to it.
pub fn holds(
    distance: f32,
    (roll, hostiles): (u32, u32),
    (level, hero_level): (u32, u32),
    (held, way): (bool, bool),
) -> bool {
    (HOLD_FROM..=HOLD_TO).contains(&distance)
        && roll % (4 + hostiles) == 2
        && level > 5
        && level >= hero_level
        && !held
        && way
}

/// The marks that the creature's maker gives the types (`0x43C540`, kept at `+0x25F`), which the
/// fight's specials switch on (`0x4D4E50`): each run of types with its mark, by the types; any
/// other type has none.
const MARKS: &[(std::ops::RangeInclusive<u32>, u16)] = &[
    (34..=34, 0x1000),
    (35..=35, 0x2),
    (41..=43, 0x800),
    (44..=44, 0x1),
    (45..=45, 0x2),
    (46..=46, 0x10),
    (47..=47, 0x2),
    (48..=48, 0x1),
    (52..=53, 0x4),
    (55..=55, 0x4),
    (56..=56, 0x9),
    (57..=62, 0x2),
    (63..=63, 0x10),
    (64..=67, 0x1),
    (68..=68, 0x2),
    (70..=70, 0x2),
    (71..=71, 0x40),
    (72..=72, 0x800),
    (73..=75, 0x4),
    (76..=76, 0x400),
    (80..=80, 0x1),
    (81..=81, 0x1000),
    (88..=88, 0x4),
    (94..=94, 0x4),
    (96..=98, 0x2),
    (100..=103, 0x4),
    (105..=105, 0x8),
    (118..=118, 0x400),
    (125..=126, 0x10),
    (127..=127, 0x8),
    (130..=130, 0x10),
    (133..=133, 0x1FF),
    (140..=140, 0x208),
    (141..=141, 0x209),
    (143..=144, 0x8),
    (145..=145, 0x20B),
    (146..=146, 0x20A),
    (182..=183, 0x8),
    (184..=184, 0x212),
    (185..=185, 0x20C),
    (186..=186, 0x211),
    (187..=187, 0x218),
    (190..=190, 0x20F),
    (191..=191, 0x215),
    (192..=192, 0x20D),
    (195..=195, 0x216),
    (202..=202, 0x21A),
    (203..=203, 0x219),
    (204..=204, 0x21C),
    (205..=208, 0x218),
    (212..=212, 0x8),
    (216..=216, 0x8),
    (218..=219, 0x20E),
    (247..=247, 0x217),
    (248..=248, 0x215),
    (249..=249, 0x212),
    (250..=252, 0x20C),
    (253..=255, 0x218),
    (256..=256, 0xA),
    (258..=258, 0x8),
    (262..=270, 0x8),
    (271..=271, 0x20),
    (304..=306, 0x10),
    (311..=312, 0x8),
    (319..=321, 0x1FF),
    (326..=326, 0x1FF),
    (329..=329, 0x20D),
    (330..=332, 0x218),
    (333..=333, 0x211),
    (335..=335, 0x213),
    (336..=336, 0x214),
    (342..=343, 0x20D),
    (344..=344, 0x21A),
    (348..=348, 0x4),
    (350..=350, 0x21C),
    (351..=352, 0x219),
    (353..=353, 0x216),
    (354..=354, 0x217),
    (363..=363, 0x20D),
    (512..=512, 0x400),
    (567..=568, 0x400),
    (569..=569, 0x10),
    (570..=571, 0x400),
    (573..=583, 0x400),
    (693..=693, 0x8),
    (697..=697, 0x8),
    (700..=700, 0x8),
    (701..=701, GENERIC_MARK),
];

/// The mark whose creatures cast, shoot or spit as they come on and at their decisions, the
/// dragons, the big demons, the spiders, the crab queen and the fire ghoul (`0x4E1F5C`,
/// `0x4D5B95`).
pub const MARK_4: u16 = 4;

/// The mark of a creature of type `creature` (`0x43C540`), 0 for none.
pub fn mark(creature: u32) -> u16 {
    MARKS
        .iter()
        .find(|(types, _)| types.contains(&creature))
        .map_or(0, |&(_, mark)| mark)
}

/// Whether a creature of type `creature` is of the mark 8 (`0x43C540`), a magician: the wood elf
/// 02 (105), the goblin mages (127, 143) and the god (144), Anducar (182) and his demon (183), the
/// terror sprinter mage (212), the dryad druid (216), the black magicians (258, 262 to 270), the
/// priestess (311) and the priest (312), the dark elf M 01 (693), Sharifa (697) and Sharifo (700).
pub fn mark_8(creature: u32) -> bool {
    matches!(
        creature,
        105 | 127 | 143 | 144 | 182 | 183 | 212 | 216 | 258 | 262
            ..=270 | 311 | 312 | 693 | 697 | 700
    )
}

/// `PLANTCAGE` (40), which the mark 8's magicians hold the hero with.
pub const CAGE: u16 = 40;

/// Onto whom a hold that set 52 turns goes (docs/re/sets.md, "The holds turned by set 52").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turned {
    /// The caster itself, by an odd coin (its own id `+0xC`).
    Caster,
    /// The first creature of the hero's list of hostiles (`0xAD3CE0`), the one nearest him, by
    /// an even coin.
    Nearest,
}

/// The faces of the die rolled when a hold targets a bearer of set 52 at 6 (`rand() % 3 == 0`
/// at `0x4D540A`, `0x4D61B1`, `0x4D7BE6`, `0x4DA6C4`).
const TURNED_HOLD_FACES: u32 = 3;

/// The whole per cent of enemy holds that set 52 at 6 turns away (`100 / 3 = 33`, `0x571710`'s
/// `33% {K:NOROOT}`).
pub const fn turned_hold_chance() -> u32 {
    100 / TURNED_HOLD_FACES
}

/// Whether a hold, the stone or the plant cage, ordered at a target that answers the query `0x4F`
/// (`uncaged`, set 52's six pieces) is turned, and onto whom: a roll `rand() % 3` of 0, then a
/// coin `rand() % 2`, odd for the caster (`0x4D540A`, `0x4D61B1`, `0x4D7BE6`, `0x4DA6C4`;
/// docs/re/sets.md, "The holds turned by set 52", #3437); a target without it costs no roll.
/// The order's point stays its first target's.
pub fn turned_hold(uncaged: bool, rng: &mut impl Dice) -> Option<Turned> {
    if !uncaged || rng.below(TURNED_HOLD_FACES) != 0 {
        return None;
    }
    Some(if rng.below(2) == 1 {
        Turned::Caster
    } else {
        Turned::Nearest
    })
}

/// Whether a magician of the mark 8 casts the plant cage at the hero (`0x4D5F33`): as the mark 1's
/// stone ([`holds`]), its level above 7; Anducar (182) and his demon (183) never.
pub fn cages(
    creature: u32,
    distance: f32,
    (roll, hostiles): (u32, u32),
    (level, hero_level): (u32, u32),
    (held, way): (bool, bool),
) -> bool {
    !matches!(creature, 182 | 183)
        && (HOLD_FROM..=HOLD_TO).contains(&distance)
        && roll % (4 + hostiles) == 2
        && level > 7
        && level >= hero_level
        && !held
        && way
}

/// The band a magician of the mark 8 keeps (`0x4D5F33`): it leaves its decision for its band's
/// walk where it stands nearer than [`MAGE_NEAR`] after it was ordered a cast, or farther than
/// [`MAGE_FAR`], while its decisions stay below [`MAGE_MOVES`] (`+0x12A`).
pub const MAGE_NEAR: f32 = 350.0;
pub const MAGE_FAR: f32 = 600.0;
pub const MAGE_MOVES: u8 = 20;

/// Whether a magician at `distance` from its target leaves its decision for its band's walk,
/// `ordered` a cast before, `moves` its decisions in this fight, this one counted, its clips'
/// factor `time` ([`unslowed`]).
pub fn mage_leaves_band(distance: f32, ordered: bool, moves: u8, time: f32) -> bool {
    moves < MAGE_MOVES
        && unslowed(time)
        && ((distance < MAGE_NEAR && ordered) || distance > MAGE_FAR)
}

/// Whether the band's walk (`0x4E0300`'s sub-state 1 in the special mode) walks a caster of type
/// `creature` at `distance` to [`BAND_POINT`] from its target: nearer than [`BAND_NEAR`], or
/// farther than [`BAND_FAR`] (800 for Anducar's demon, 183); between them it orders none.
pub fn band_walks(distance: f32, creature: u32) -> bool {
    let far = if creature == 183 { 800.0 } else { BAND_FAR };
    distance < BAND_NEAR || distance > far
}

/// The world's ticks a magician stands after the decision whose band's walk ordered none, before
/// it decides at the next: the sub-state 1's end writes the sub-state 2 (`0x4E1DC7`, `0x4E210A`),
/// which writes the sub-state 6 at once between the band's bounds (`0x4E436F`), whose tick decides.
pub const BAND_WAITS: u8 = 2;

/// Whether a magician of the mark 8 casts at a decision (`0x4D6834`–`0x4D68F3`; Anducar's copy
/// `0x4D6D93`–`0x4D6E48`), and Anducar's guard its fire (`0x212`, `0x4DB020`–`0x4DB0AE`): a roll
/// `rand() % 3` of 1 with a straight way to its target and its deadline passed, or else, where
/// its target fights it, a second roll `rand() % 3` of 0 (`second`, drawn then alone).
pub fn mage_casts(
    roll: u32,
    way: bool,
    passed: bool,
    fought: bool,
    second: impl FnOnce() -> u32,
) -> bool {
    (roll % 3 == 1 && way && passed) || (fought && second().is_multiple_of(3))
}

/// The god (144), a magician of the mark 8 whose turn to its target ([`mage_turns`]) is mostly
/// its melee's.
pub const GOD: u32 = 144;

/// Whether a magician of the mark 8 that turns to its target, casting nor running, decides that
/// turn alone (answers 1), else fights hand to hand at once (answers 0), by a roll of four faces
/// that `roll` draws: the god ([`GOD`]) in one case of four (`0x4D6C53`–`0x4D6C7D`), Anducar's
/// copy ([`ANDUCAR`], [`ANDUCARS_DEMON`]) in three (`0x4D7152`–`0x4D71A0`); any other always,
/// with no roll. Which face answers is not read: the god's 0, Anducar's copy's all but 0.
pub fn mage_turns(creature: u32, roll: impl FnOnce() -> u32) -> bool {
    match creature {
        GOD => roll() == 0,
        ANDUCAR | ANDUCARS_DEMON => roll() != 0,
        _ => true,
    }
}

/// Whether a magician that does not cast stays facing its target (`0x4D5F33`): a roll
/// `rand() % (k + 1)` not 1, `k` 9 while its deadline runs and 1 once it passed, farther than 399
/// with a straight way; else, standing, it runs about its target.
pub fn mage_stays(roll: u32, distance: f32, way: bool) -> bool {
    roll != 1 && distance > 399.0 && way
}

/// The roll's bound of [`mage_stays`]: `k + 1`.
pub fn mage_stays_bound(passed: bool) -> u32 {
    if passed { 2 } else { 10 }
}

/// How far about its target a magician runs (300; Anducar's demon 700), and the decisions it
/// stands facing it after (`+0x129`).
pub fn mage_run(creature: u32) -> f32 {
    if creature == 183 { 700.0 } else { 300.0 }
}
pub const MAGE_RUN_STANDS: u8 = 3;

/// The divisor of a magician's renewed deadline `⌊(n + D) / div⌋` on a cast (`0x4D6A12`,
/// `0x4D6A2F`, `0x4D6F42`, `0x4D6F5F`; docs/re/ai.md, "The casters' deadline"): 2 for the god
/// ([`GOD`]) and Anducar ([`ANDUCAR`]), 4 for Anducar's demon ([`ANDUCARS_DEMON`]), and 1 for any
/// other magician.
pub fn mage_deadline_divisor(creature: u32) -> f64 {
    match creature {
        GOD | ANDUCAR => 2.0,
        ANDUCARS_DEMON => 4.0,
        _ => 1.0,
    }
}

/// The raising (43) of the black magicians 263 and 264, Anducar's demon's rings of flames (69)
/// and the terror sprinter mage's aura (72), the creatures' own (docs/re/arts.md, "The creatures'
/// own spells").
pub const RAISING: u16 = 43;
pub const RINGS: u16 = 69;
pub const SPRINTERS_AURA: u16 = 72;

/// The flags word's bit of a creature that a raising stood up again (`+0x1F4` bit `0x100000`):
/// its next death gives no experience, and it may rise again.
pub const RAISED: u32 = 0x10_0000;

/// Where the goblin mage 127 throws its ball at a target at `target` (the chooser `0x4D31C0`):
/// the target's point moved by `jitter`, two whole numbers from −100 to 100 (`rand() % 201 −
/// 100`), where `stands` lets a creature stand on it; else the first of five points about the
/// target that it lets stand on, 10 aside along `x`, one side and the other, and from 10 short to
/// 10 beyond along `y` by fives; else, untested, the sixth, 10 aside and 15 beyond.
pub fn goblin_point(
    target: (f32, f32),
    jitter: (i16, i16),
    stands: impl Fn((f32, f32)) -> bool,
) -> (f32, f32) {
    let jittered = (
        target.0 + f32::from(jitter.0),
        target.1 + f32::from(jitter.1),
    );
    if stands(jittered) {
        return jittered;
    }
    let about = |k: u8| {
        let side = if k.is_multiple_of(2) { -10.0 } else { 10.0 };
        (target.0 + side, target.1 + f32::from(k) * 5.0 - 10.0)
    };
    (0..5)
        .map(about)
        .find(|&point| stands(point))
        .unwrap_or_else(|| about(5))
}

/// How near the hero a magician of the mark 8 stands for its cast at the hero's follower to be at
/// the hero instead (`0x4D695B`, the float `0x890EB0`).
const AT_THE_HERO_WITHIN: f32 = 750.0;

/// Whether a magician of the mark 8 that casts at a follower of the local hero casts at the hero
/// instead (`0x4D6939`), the hero at `distance` from it: nearer than 750 (`0x5370B0`).
pub fn at_the_hero(distance: f32) -> bool {
    distance < AT_THE_HERO_WITHIN
}

/// The summon (`SUMMONBEAR`, 3), the Wood Elf's of her unicorn among them (`0x523413`), its
/// creature's level held by the game's `followers::MOST_LEVEL`.
pub const SUMMON: u16 = 3;

/// The creature that a summon by a creature of type `creature` makes (`0x426F60`), `coin` a
/// `rand()` that chooses between two: the Wood Elf's unicorn 72, the Vampiress's wolf 588; for a
/// creature, by its type, 543 or 567 for the black magicians 258 and 262 to 271, 68 or 70 for the
/// priest 312, 76 or 118 for the goblin mage 127, 587 for the wood elf 02 (105) and 325, 142 for
/// 143 and 145 for the god (144), 545 for any other.
pub fn summoned(creature: u32, coin: u32) -> u32 {
    let odd = !coin.is_multiple_of(2);
    match creature {
        5 => 72,
        6 | 7 => 588,
        105 | 325 => 587,
        127 => {
            if odd {
                76
            } else {
                118
            }
        }
        143 => 142,
        144 => 145,
        258 | 262..=271 => {
            if odd {
                543
            } else {
                567
            }
        }
        312 => {
            if odd {
                68
            } else {
                70
            }
        }
        _ => 545,
    }
}

/// Where a creature's summon makes its creature (the chooser `0x4D31C0`'s spell 3,
/// `0x4D3927`–`0x4D3A23`): on the circle about the caster at `caster` through its target,
/// `radius` the rounded distance between the two, at the first whole degree from `start + 1` on, a
/// degree at a time modulo 360 until `start` comes again, `start` a `rand() % 361`, whose point,
/// each coordinate truncated, `stands` lets the caster stand on; none where none does. A start of
/// 360 goes round once from 1 (docs/decisions/ai.md, "A summon with no place to stand casts
/// nothing"). Its π is the original's 3.1415.
pub fn summon_point(
    caster: (f32, f32),
    radius: f32,
    start: u16,
    stands: impl Fn((f32, f32)) -> bool,
) -> Option<(f32, f32)> {
    let tries = if start < SUMMON_STARTS_ROUND {
        359
    } else {
        360
    };
    (1..=tries)
        .map(|step| {
            let radians = f32::from((start + step) % 360) * SUMMON_PI / 180.0;
            (
                (caster.0 + radius * radians.cos()).trunc(),
                (caster.1 + radius * radians.sin()).trunc(),
            )
        })
        .find(|&point| stands(point))
}

/// The summon's start of a search that meets no start again, `rand() % 361`'s last value: the
/// original's goes round without end (`0x4D391A`).
const SUMMON_STARTS_ROUND: u16 = 360;

/// The π of the summon's angles (the chooser `0x4D31C0`'s), short of the true one.
#[expect(
    clippy::approx_constant,
    reason = "the original's own approximation, which turns its angles so"
)]
const SUMMON_PI: f32 = 3.1415;

/// The mark of the prince's guards (`187`, `205..=208`, `253..=255`, `330..=332`; `0x43C540`),
/// which cast the plant cage and do not part (`0x5454E5`–`0x545B2A`).
pub const PRINCES_GUARDS_MARK: u16 = 0x218;

/// Whether a dead creature may be raised (`0x523220`): hostile to the hero, not of the black
/// magicians 263 and 264, not of the mark 8, not of `Creature.pak`'s class 10 (the dragons), and
/// without the script's raising spell [`RAISING`] (`+0x2B6`, `0x523252`–`0x5232ED`); a priest
/// (312) raises none.
pub fn raisable(caster: u32, (creature, class): (u32, u8), hostile: bool, spell: u8) -> bool {
    caster != 312
        && hostile
        && !matches!(creature, 263 | 264)
        && !mark_8(creature)
        && class != 10
        && u16::from(spell) != RAISING
}

/// Anducar's demon's rings of flames (`0x528B72`): their radii and counts about the target's
/// place, one at the centre, 8 at 160 and 12 at 320.
pub const RINGS_OF_FLAMES: [(f32, u16); 3] = [(0.0, 1), (160.0, 8), (320.0, 12)];
/// How fast the flames' wave goes out from the target's place, how long a flame rises, burns and
/// fades, and the reach of its strikes, once a second (`0x7C04B0`, `0x5B1947`).
pub const FLAMES_WAVE: f32 = 350.0;
pub const FLAMES_LIFE: f32 = 1.75;
pub const FLAMES_SIZE: f32 = 90.0;

/// The terror sprinter mage's aura (`0x7C1390`): its life, its reach, the sprinters it gives its
/// copy (211, 349), the effect it gives the mage for its life (35, keyed by 72) and the copy's
/// physical damage's effect (3 of 4.0).
pub const SPRINTERS_AURA_LIFE: f32 = 8.0;
pub const SPRINTERS_AURA_REACH: f32 = 270.0;
pub fn sprinter(creature: u32) -> bool {
    matches!(creature, 211 | 349)
}

/// The casters of marks of their own (`0x4D4E50`; docs/re/ai.md, "The creatures' spells").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnMark {
    /// The black magician 10 (271, `0x20`): the ice splinters, and a blink away from near.
    Blinker,
    /// The ice elf (140, `0x208`): the lightning, the holy light, the holy shield on itself.
    IceElf,
    /// The ice druid (141, `0x209`): the plant cage, the blades of light about itself, the
    /// Seraphim's arts 1018 and 1019.
    IceDruid,
    /// The god's child (145, `0x20B`): the chain lightning or the lightning.
    GodsChild,
    /// The demon prince (185, 250 to 252, `0x20C`): its fan of flames (71).
    Prince,
    /// Anducar's guard (184, 249, `0x212`): its homing fire (70).
    AnducarsGuard,
    /// The prince's guards (187, 205 to 208, 253 to 255, 330 to 332, `0x218`): the plant cage.
    PrincesGuard,
    /// The eiterblume and its spinneling (186, 333, `0x211`): the spit, and the panther's leap
    /// ([`flower`]).
    Flower,
    /// The hornet (190, `0x20F`): it flanks the hero while another hornet of its mark is in the
    /// hero's list (`0x4D89F2`, #2562).
    Hornet,
    /// The hornet queen (336, `0x214`): it circles the hero while another hornet lives in the
    /// hero's list (`0x4DAB44`, #2562).
    Queen,
    /// The insect larva and the small slime worm (191, 248, `0x215`): it dithers and hides from
    /// the hero (`0x4D9789`, #2562).
    Larva,
    /// The ice elf champion (146, `0x20A`): near the hero, the Dark Elf's `Attacke` or `Hardhit`
    /// (`0x4D8133`, #2564).
    IceChampion,
    /// The hell golems (204, 350, `0x21C`): the Gladiator's `Attacke` by its roll (`0x4DAA8A`,
    /// #2564).
    HellGolem,
    /// The queens of the mark `0x217` (247, 354): the Dark Elf's `Attacke` by its roll
    /// (`0x4DA90D`, #2564).
    ArtQueen,
    /// The Fetzers (202, 344, `0x21A`): a phase chosen once, `0x217` or `0x21B`, then the Dark
    /// Elf's `Attacke` by its roll (`0x4D9A62`, `0x4DA90D`, `0x4DA9EC`, #2568).
    Fetzer,
    /// The brain-footers (203, 351, 352, `0x219`): their stare at the hero, which lengthens and
    /// freezes the regeneration of its arts (`0x4D9C2F`, #2567).
    BrainFooter,
    /// The minimummies (192, 329, 342, 343) and Tuktuk (363) of `0x20D`: a boss's blink, daggers
    /// and runs about the hero, a plain one's run round it and the Gladiator's `Attacke`
    /// (`0x4D8C4F`, #2565).
    Minimummy,
    /// The dryads (218, 219) of `0x20E`: a leap away by the art 1003 near the hero, the arts
    /// 1062, 1004 or 1008 far from it, and once landed (`0x210`) the bow (`0x4D8657`,
    /// `0x4D8980`, #2566).
    Dryad,
    /// The lich (34) and the animated conjurer (81) of `0x1000`: the Dark Elf's trap thrown at
    /// the hero's place by a roll of three, its deadline passed ([`trap_of`], `0x4DB689`, #2731).
    Trapper,
    /// The dark elves (133, 319 to 321) and the elf magician (326) of `0x1FF`: near their target,
    /// by a roll of three and their deadline passed, the Dark Elf's kick, `Attacke` or traps
    /// ([`dark_elves_art`], `0x4D7FBA`, #4450).
    DarkElves,
    /// The type 701 and a boss of [`GENERIC_BOSS`], of [`GENERIC_MARK`]: near its target, by a
    /// coin, the generic `Hardhit` or `Attacke` ([`generic_art`], `0x4D78E7`, #4450, #4428).
    GenericArts,
    /// The spider 71 of `0x40`, the Wood Elf's spider arrow's: within twice its reach it leaps at
    /// its target ([`spider_leap`], `0x4D7660`, #4686).
    Spider,
}

/// The caster's mark of its own of a creature of type `creature`, if any.
pub fn own_mark(creature: u32) -> Option<OwnMark> {
    Some(match creature {
        271 => OwnMark::Blinker,
        140 => OwnMark::IceElf,
        141 => OwnMark::IceDruid,
        145 => OwnMark::GodsChild,
        185 | 250..=252 => OwnMark::Prince,
        184 | 249 => OwnMark::AnducarsGuard,
        187 | 205..=208 | 253..=255 | 330..=332 => OwnMark::PrincesGuard,
        186 | 333 => OwnMark::Flower,
        HORNET => OwnMark::Hornet,
        QUEEN => OwnMark::Queen,
        191 | 248 => OwnMark::Larva,
        146 => OwnMark::IceChampion,
        204 | 350 => OwnMark::HellGolem,
        247 | 354 => OwnMark::ArtQueen,
        202 | 344 => OwnMark::Fetzer,
        203 | 351 | 352 => OwnMark::BrainFooter,
        192 | 329 | 342 | 343 | TUKTUK => OwnMark::Minimummy,
        218 | 219 => OwnMark::Dryad,
        34 | 81 => OwnMark::Trapper,
        133 | 319..=321 | 326 => OwnMark::DarkElves,
        701 => OwnMark::GenericArts,
        crate::arts::SPIDER => OwnMark::Spider,
        _ => return None,
    })
}

/// The times the reach of the spider and its target within which it leaps (`0x4D76AB`).
pub const SPIDER_LEAPS_WITHIN: f32 = 2.0;
/// The world's height its model is set at as it leaps, not over the ground (`0x44D520(0, 15.0)`).
pub const SPIDER_LEAP_HEIGHT: f32 = 15.0;
/// Its throw's rise (`0x44DED0` from `0x4D76C8`–`0x4D78E2`).
pub const SPIDER_LEAP_RISE: f32 = 150.0;
/// The factor of the line to its target in its throw's velocity on the ground (the 10.0 of the
/// double `0x890C78` and the float `0x89076C`).
const SPIDER_LEAP_FACTOR: f32 = 10.0;
/// A part of that line shorter than this along an axis is a roll instead (the double
/// `0x890C78`'s other 10.0).
const SPIDER_LEAP_SHORT: f32 = 10.0;
/// That roll, `R(0, 100) − 50` (the float `0x8907D0`).
const SPIDER_LEAP_SPREAD: u32 = 101;
const SPIDER_LEAP_HALF: f32 = 50.0;
/// Its spin's roll about each of the three axes, `R(0, 30) − 15`.
const SPIDER_SPIN_SPREAD: u32 = 31;
const SPIDER_SPIN_HALF: f32 = 15.0;
/// The height over the ground above which, in its leap, it strikes its target and itself (the
/// float `0x890F18`, `0x4E3F78`).
pub const SPIDER_STRIKES_ABOVE: f32 = 30.0;

/// The spider's throw at its target from `here` to `target` (`0x4D76C8`–`0x4D78E2`): its velocity
/// on the ground, [`SPIDER_LEAP_FACTOR`] times the line to its target along each axis, a part
/// shorter than [`SPIDER_LEAP_SHORT`] rolled `R(0, 100) − 50` before; and its spin about the
/// world's three axes, `R(0, 30) − 15` each (**hypothesis**: radians a second).
pub fn spider_leap(here: Spot, target: Spot, rng: &mut impl Dice) -> ([f32; 2], [f32; 3]) {
    let mut part = |along: f32| {
        let along = if along.abs() < SPIDER_LEAP_SHORT {
            rolled(rng.below(SPIDER_LEAP_SPREAD)) - SPIDER_LEAP_HALF
        } else {
            along
        };
        SPIDER_LEAP_FACTOR * along
    };
    let velocity = [part(target.x - here.x), part(target.y - here.y)];
    let spin = [(); 3].map(|()| rolled(rng.below(SPIDER_SPIN_SPREAD)) - SPIDER_SPIN_HALF);
    (velocity, spin)
}

/// A roll as a float.
fn rolled(roll: u32) -> f32 {
    f32::from(u16::try_from(roll).unwrap_or(u16::MAX))
}

/// The Dark Elf's traps that the casters of `0x1000` throw (`0x4DB710`, #2731): the venom's
/// (1052) poison on the ground, and the animated conjurer's explosive charge (1049).
pub const VENOM: u16 = 1052;
pub const BOMB: u16 = 1049;

/// The trap that a caster of `0x1000` of type `creature` throws: the animated conjurer's (81)
/// [`BOMB`], any other's [`VENOM`].
pub fn trap_of(creature: u32) -> u16 {
    if creature == 81 { BOMB } else { VENOM }
}

/// Whether `spell` is a trap that a creature throws as a pseudo-spell of its casts, as the
/// flowers leap ([`FLOWER_LEAP`]): made as the Dark Elf's executor makes it (`0x4FD0F0`,
/// `0x506770`), at the creature's own target (docs/decisions/fight.md, "The dark elves' and
/// 701's arts at their own target").
pub fn throws_trap(spell: u16) -> bool {
    matches!(spell, VENOM | BOMB)
}

/// The slots that a creature throws its trap by, the first its model has (`0x50A0FA`…`0x50A1A1`):
/// 84 for the lich's and the animated conjurer's, which have no 109 (**seen**, #2731). It plays
/// it at the rate 1.0, the ball thrown once less than [`crate::arts::TRAPS`] of it is left, at the
/// share [`TRAP_THROWN`].
pub const TRAP_CLIPS: [u16; 3] = [109, 84, 79];
pub const TRAP_THROWN: f32 = 1.0 - crate::arts::TRAPS;

/// The slot of the clip that a creature whose model has the slots that `has` answers throws its
/// trap by: the first of [`TRAP_CLIPS`] it has, else the last, which it lacks, so that it throws
/// at once.
pub fn trap_clip(has: impl Fn(u16) -> bool) -> u16 {
    TRAP_CLIPS
        .into_iter()
        .find(|&slot| has(slot))
        .unwrap_or(TRAP_CLIPS[TRAP_CLIPS.len() - 1])
}

/// The kind of hero whose action of the arts a creature of type `creature` takes as it makes a
/// weapon art at a special's order (`0x5500D0`, the action of `0x95583C`; #2564, read whole for
/// #2731): a hero's type below 10 its own; the Gladiator's (2) for 192, 204, 329, 342, 343, 350
/// and 363; the Magician's (3) for 137 and 701; the Seraphim's (1) for 141; the Wood Elf's (5) for
/// 218 and 219; the Vampiress's by night (7) for 80; the Dark Elf's (4) for any other, 34, 48, 81,
/// 186 and 202 among them by name.
pub fn executor(creature: u32) -> Option<u32> {
    Some(match creature {
        0..=9 => creature,
        192 | 204 | 329 | 342 | 343 | 350 | 363 => 2,
        137 | 701 => 3,
        141 => 1,
        218 | 219 => 5,
        80 => 7,
        _ => 4,
    })
}

/// The weapon arts that the specials order (#2564, #4450): the Gladiator's `Attacke`, the Dark
/// Elf's `Hardhit`, `Attacke` and kick, and the generic `Hardhit` and `Attacke` of the executor
/// `0x50CD10`.
pub const GLADIATORS_ATTACKE: u16 = 1059;
pub const DARK_ELFS_HARDHIT: u16 = 1066;
pub const DARK_ELFS_ATTACKE: u16 = 1067;
pub const DARK_ELFS_KICK: u16 = 1068;
pub const GENERIC_HARDHIT: u16 = 1001;
pub const GENERIC_ATTACKE: u16 = 1002;

/// The type 701 ([`OwnMark::GenericArts`]), whose [`GENERIC_ATTACKE`] turns it off its target
/// ([`art_turn`]).
pub const GENERIC_ARTIST: u32 = 701;
/// The mark of [`GENERIC_ARTIST`] (`0x43C540`), which the specials give again at each call to it
/// and to a boss of [`GENERIC_BOSS`] (`0x4D4E88`–`0x4D4EBB`).
pub const GENERIC_MARK: u16 = 0x1FE;
/// The type whose boss takes [`GENERIC_MARK`] from the specials and so 701's own special.
pub const GENERIC_BOSS: u32 = 137;

/// The angle in radians by which [`GENERIC_ARTIST`]'s [`GENERIC_ATTACKE`] turns the line from it
/// to its target as the art starts, a positive one clockwise on the screen, as a rider's strike
/// turns its mount (`0x50E1C0`): its target then stands 45° off its facing.
pub const ATTACKE_TURN: f32 = -0.79;

/// The angle by which a creature of the type `creature` that starts the art `art` turns off the
/// line to its target (docs/re/arts.md, "The maker's turn"): [`ATTACKE_TURN`] for
/// [`GENERIC_ARTIST`]'s [`GENERIC_ATTACKE`], else none.
pub fn art_turn(creature: u32, art: u16) -> f32 {
    if creature == GENERIC_ARTIST && art == GENERIC_ATTACKE {
        ATTACKE_TURN
    } else {
        0.0
    }
}

/// How far beyond its reach a creature makes the arts of its special: the ice elf champion's
/// (`0x4D8133`), the dark elves' (`0x4D7FBA`) and the type 701's (`0x4D78E7`).
pub const SPECIAL_ARTS_REACH: f32 = 30.0;

/// The weapon art that a dark elf or the elf magician of `0x1FF` orders (`0x4D80BB`–`0x4D80FB`),
/// by its first roll `R(0, 2)` and the roll `then` after it: a first not 0 gives the kick
/// [`DARK_ELFS_KICK`] or the `Attacke` [`DARK_ELFS_ATTACKE`] by `then` a coin `R(0, 1)` of 1 or 0;
/// a first of 0 the explosive charge [`BOMB`] or the venom [`VENOM`] by `then` an `R(0, 2)` not 0
/// or 0.
pub fn dark_elves_art(first: u32, then: u32) -> u16 {
    match (first != 0, then != 0) {
        (true, true) => DARK_ELFS_KICK,
        (true, false) => DARK_ELFS_ATTACKE,
        (false, true) => BOMB,
        (false, false) => VENOM,
    }
}

/// The weapon art that a creature of type `creature` of `0x1FE` orders (`0x4D794B`–`0x4D79C0`):
/// a boss of 137 the `Hardhit` [`GENERIC_HARDHIT`] always, the type 701 by `coin`, an `R(0, 1)`,
/// the `Hardhit` of 1 and the `Attacke` [`GENERIC_ATTACKE`] of 0.
pub fn generic_art(creature: u32, coin: u32) -> u16 {
    if creature == GENERIC_BOSS || coin == 1 {
        GENERIC_HARDHIT
    } else {
        GENERIC_ATTACKE
    }
}
/// The specials' rolls' `b` (#2548): the hell golems' 15, the queens' of `0x217` 50.
pub const GOLEMS_B: u32 = 15;
pub const QUEENS_B: u32 = 50;
/// The Fetzers' marks (#2568): the one they start of, which chooses a phase, and the phases',
/// `0x217` by the roll of [`QUEENS_B`] (30 for the type 344) and `0x21B` by
/// [`FETZERS_FAST_B`].
pub const FETZER_CHOOSES: u16 = 0x21A;
pub const FETZER_PHASE: u16 = 0x217;
pub const FETZER_FAST: u16 = 0x21B;
pub const FETZER_344_B: u32 = 30;
pub const FETZERS_FAST_B: u32 = 15;

/// The minimummies' terms (`0x4D8C4F`, #2565): Tuktuk, a boss whatever its rank; the boss's
/// blink nearer than `⌊1.5·R⌋` to `3·R` from the hero, `R` the two creatures' reach, its run
/// about the hero at `3·R` and the plain one's round it at `⌊1.5·R'⌋`, `R'` its and the second
/// striker's of its group's; its deadline 2 s on; the hurled blades it throws; the plain one's
/// roll's `b` 40 (`0x4D2D90(40)`); and the decisions each run stands, 15.
pub const TUKTUK: u32 = 363;
pub const MUMMY_NEAR: f32 = 1.5;
pub const MUMMY_FAR: f32 = 3.0;
pub const MUMMY_DEADLINE: f64 = 2.0;
pub const HURLED_BLADES: u16 = 1013;
pub const MUMMIES_B: u32 = 40;
pub const MUMMY_STANDS: u8 = 15;

/// The goblins' run round a member of their group (`0x4DB4B7`–`0x4DB65A`, #4666): their mark,
/// the share of the reach `r` of the goblin and the second other member that strikes at which
/// it runs about that member, `⌊3·r/2⌋`, and the decisions the run stands (`0x4DB5A6`).
pub const GOBLINS_MARK: u16 = 0x400;
pub const GOBLINS_ROUND: f32 = 1.5;
pub const GOBLINS_STANDS: u8 = 15;

/// The minimummies' daggers (`0x4D93C1`, the runner `0x4FE870`, #2575): the dagger 1712 that one
/// takes into its empty right hand (slot 13), and the more it throws after the first, `R(2, 4)`
/// (`+0x2B3`), each taken anew as the one before strikes; how long after it holds a dagger it
/// throws it, by the strikes seen 0.67 to 0.77 s apart at 4 to 6 cells, each some 0.1 s after
/// its throw (**estimate**: the model has no clip of the throw, its slot 147).
pub const DAGGER: u32 = 1712;
pub const DAGGERS_MORE: (u32, u32) = (2, 4);
pub const DAGGER_THROWN_AFTER: f32 = 0.6;

/// The dryads' terms (`0x4D8657`, `0x4D8980`, #2566): the mark a leap leaves them of, whose
/// bow they take from twice their reach off; the leap's one decision in three near the hero
/// and the arts' one in six far from it; the leap's art 1003, its clip's slot (84, by the Wood Elf's executor `0x50AC00`), the shares of its clip
/// played at which it flies (less than 0.8 left) and ends (less than 0.6).
pub const DRYAD_LANDED: u16 = 0x210;
pub const DRYADS_LEAP_ONE_IN: u32 = 3;
pub const DRYADS_ART_ONE_IN: u32 = 6;
pub const LEAP: u16 = 1003;
pub const LEAP_SLOT: u16 = 84;
pub const LEAP_FLIES: f32 = 0.2;
pub const LEAP_ENDS: f32 = 0.4;
/// The arts a dryad far from the hero orders: 1062 in one case of three, else 1004 or 1008 by
/// a coin.
pub const DRYADS_ARTS: [u16; 3] = [1062, 1004, 1008];

/// The leap's search (`0x4D86BC`–`0x4D8879`): from the angle `R(0, 628)/100` radians, by 0.1 a
/// try while below that and 60.28, a point `R(300, 500)` from `here` along it, the first that
/// `fits`; none where none does, the dryad left where it stands (docs/decisions/ai.md, "The
/// dryads' leap's search").
pub fn leap_point(
    here: Spot,
    rng: &mut impl Dice,
    mut fits: impl FnMut(Spot) -> bool,
) -> Option<Spot> {
    let start = f32::from(u16::try_from(rng.below(629)).unwrap_or(0)) * 0.01;
    let end = start + 60.28;
    let mut angle = start;
    while angle < end {
        let distance = f32::from(u16::try_from(300 + rng.below(201)).unwrap_or(300));
        let to = Spot::new(
            here.x + angle.cos() * distance,
            here.y + angle.sin() * distance,
        );
        if fits(to) {
            return Some(to);
        }
        angle += 0.1;
    }
    None
}

/// The daggers a minimummy throws after the first of its volley, `R(2, 4)` ([`DAGGERS_MORE`]).
pub fn daggers_more(rng: &mut impl Dice) -> u8 {
    let (least, most) = DAGGERS_MORE;
    let more = least + rng.below(most + 1 - least);
    u8::try_from(more).unwrap_or(u8::MAX)
}

/// The seconds of a minimummy's blink's two battle fogs: the spell 46's value 0 at a third of its
/// level, `min(19 + ⌊L/3⌋, 60)`, times 0.1 (`0x4D8F49`; **hypothesis** for the factor's word).
pub fn blink_fog_seconds(level: u32) -> f32 {
    let value = (19 + level / 3).min(60);
    f32::from(u16::try_from(value).unwrap_or(60)) * 0.1
}

/// The brain-footers' stare (`0x4D9C2F`, #2567): its roll's `b`, how far ahead of the real clock a
/// deadline it waits for may stand, and the seconds of its drain and its freeze by its strength
/// `w`, `10·w`.
pub const STARE_B: u32 = 30;
pub const STARE_AHEAD: f64 = 100.0;
pub const STARE_SECONDS: f32 = 10.0;
/// The bone it stares from (24) and the bones of its target it takes one of (`rand() % 50`),
/// by `0x44CA30`; the brain-footer 203's sound at itself (`SPELL_LASER`, 2074).
pub const STARE_BONE: usize = 24;
pub const STARE_BONES: u32 = 50;
pub const STARE_SOUND: u32 = 2074;
/// The effect that freezes the regeneration of its bearer's arts and combos while it holds
/// (`0x582D50` of 57 sets `+0x200` bit `0x1000000`, which `0x562730` takes, #2567).
pub const FREEZES_REGENERATION: u32 = 57;

/// What a brain-footer's stare drains, by its type (`0x4D9C2F`): the beam's variant (203 red 10,
/// 351 blue 11, 352 yellow 12), the effect 57's whole value (2, 1, 3), and the kinds of arts
/// whose regeneration it lengthens: the spells, the weapon arts and the combos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stare {
    pub variant: u8,
    pub whole: i32,
    pub spells: bool,
    pub weapon_arts: bool,
    pub combos: bool,
}

/// The stare of a brain-footer of type `creature`, none for any other type.
pub fn stare(creature: u32) -> Option<Stare> {
    Some(match creature {
        203 => Stare {
            variant: 10,
            whole: 2,
            spells: true,
            weapon_arts: true,
            combos: true,
        },
        351 => Stare {
            variant: 11,
            whole: 1,
            spells: true,
            weapon_arts: false,
            combos: true,
        },
        352 => Stare {
            variant: 12,
            whole: 3,
            spells: false,
            weapon_arts: true,
            combos: true,
        },
        _ => return None,
    })
}

/// The strength `w` of a brain-footer's stare by the levels (`0x4D9C2F`, the weighing of
/// `0x551530` inlined): `r` of its level on bronze's scale against the hero's, against the
/// threshold `t` ([`crate::fight::levels_ratio`]); none where `r` is at most `t` or its share of
/// the way to `voll` at most 0.04; `0.1 + 0.2·(r − t)/(voll − t)` below `voll`,
/// `0.3 + 0.4·(r − voll)/(upper − voll)` up to `upper`, 1 above.
pub fn stare_strength(
    level_on_bronze: u32,
    hero: u32,
    (anteil, voll, upper): (f32, f32, f32),
) -> Option<f32> {
    let (r, t) = crate::fight::levels_ratio(level_on_bronze, hero, anteil);
    let share = (r - t) / (voll - t);
    if r <= t || share <= 0.04 {
        return None;
    }
    Some(if r < voll {
        0.1 + 0.2 * share
    } else if r <= upper {
        0.3 + 0.4 * (r - voll) / (upper - voll)
    } else {
        1.0
    })
}

/// The difficulty's `p` of the specials' rolls, bronze's first.
const SPECIAL_P: [u32; 5] = [20, 60, 80, 100, 130];

/// Whether a special's roll of `b` passes on `difficulty` (#2548): `roll`, `R(1, 100)`, below
/// `⌊b·p/100⌋`, `p` 20, 60, 80, 100 or 130 from bronze to niobium.
pub fn special_passes(b: u32, difficulty: crate::drops::Difficulty, roll: u32) -> bool {
    let p = SPECIAL_P.get(difficulty.index()).copied().unwrap_or(30);
    roll < b * p / 100
}

/// The marks whose bosses and champions keep back from the hero while nearly whole
/// (`0x4D4EF6`–`0x4D51AC`, #2563): none, `0x200`, `0x400`, `0x800`, `0x1000`, `0x212` and
/// `0x217`.
pub const KEEPS_BACK: [u16; 7] = [0, 0x200, 0x400, 0x800, 0x1000, 0x212, 0x217];
/// Its terms: whole while it misses less than a twelfth of its most health; it walks into its
/// band by the band's entry ([`leaves_band`], its own copy of the test at `0x4D501A`–`0x4D5054`);
/// else it walks to [`KEEP_BACK`] from the hero at a random angle and stands [`KEEP_STANDS`]
/// decisions; its band's walk and its turn stand [`KEEP_PAUSE`] after (`0x4D500F`).
pub const KEEP_SHARE: u32 = 12;
pub const KEEP_BACK: f32 = 280.0;
pub const KEEP_STANDS: u8 = 25;
pub const KEEP_PAUSE: u8 = 2;

/// The hornet (190), the hornet hunter (335) and the hornet queen (336), the hornets of the
/// Underworld, of the marks `0x20F`, `0x213` and `0x214`.
pub const HORNET: u32 = 190;
pub const HUNTER: u32 = 335;
pub const QUEEN: u32 = 336;
pub const HORNETS: [u32; 3] = [HORNET, HUNTER, QUEEN];

/// The hornet's flank (`0x4D89F2`): `50·((id & 3) + 8)` from the hero, 400 to 550 by its id,
/// along the line from the hero to it turned 45° one way for an odd id and the other for an even
/// one.
pub const FLANK_STEP: f32 = 50.0;
pub const FLANK_STEPS: u32 = 8;
pub const FLANK_TURN: f32 = 45.0;

/// The queen's circle (`0x4DAB44`): 480 from the hero, at its own angle from the hero turned by
/// 0.4 rad, one way for an odd id and the other for an even one; its walk kept while its rounded
/// distance to its way's next point is 100 or more.
pub const QUEEN_CIRCLE: f32 = 480.0;
pub const QUEEN_TURN: f32 = 0.4;
pub const QUEEN_KEEPS: f32 = 100.0;

/// The larva's hiding (`0x4D9789`): 800 from itself, the first of 18 points 20° apart from an
/// angle at random that it may stand on, out of the hero's straight line, with a path to it.
pub const HIDES_AT: f32 = 800.0;
pub const HIDE_TRIES: u32 = 18;
pub const HIDE_STEP: f32 = 20.0;

/// The holy light (15), the blades of light (17), the holy shield (22), the chain lightning (33),
/// the ice splinters (34), the guard's fire (70) and the prince's fan of flames (71).
pub const HOLY_LIGHT: u16 = 15;
pub const BLADES: u16 = 17;
pub const HOLY_SHIELD: u16 = 22;
pub const CHAIN: u16 = 33;
pub const SPLINTERS: u16 = 34;
pub const GUARDS_FIRE: u16 = 70;
pub const FAN_OF_FLAMES: u16 = 71;

/// The black magician 10's distances (`0x4D71A5`): its band's walk farther than 350, its blink
/// nearer than 200, and at most 15 tries of a point with a straight way (`0x4D722B`).
pub const BLINKER_FAR: f32 = 350.0;
pub const BLINKER_NEAR: f32 = 200.0;
pub const BLINK_TRIES: u32 = 15;
/// The ticks the black magician 10 stands after a decision, its count stored with the special
/// mode (`0x4D71BF`).
pub const BLINKER_STANDS: u8 = 10;
/// The colour of the sight it leaves where it stood (856, its event's `+0x38`).
pub const BLINK_COLOUR: u32 = 0xFF80_FF80;

/// A try of the black magician's blink (`0x4D722B`): the offset from it of `rand() % 1001 − 500`
/// world units along each axis, of the rolls `x_roll` and `y_roll`, a square of ±500.
pub fn blink_try(x_roll: u32, y_roll: u32) -> (f32, f32) {
    let offset = |roll: u32| f32::from(u16::try_from(roll % 1001).unwrap_or(0)) - 500.0;
    (offset(x_roll), offset(y_roll))
}

/// The dryad druid (216), whose decision of the mark 8 blinks about its target and sets thorns
/// (`0x4D6396`…`0x4D6824`, #1883).
pub const DRYAD_DRUID: u32 = 216;

/// Whether the dryad druid blinks at a decision (`0x4D5F33` at `0x4D6350`): a roll `rand() % 6` of
/// 0, with a straight way to its target (`0x4FCC80`), where its target fights it (`0x4EB890`).
pub fn druid_blinks(roll: u32, way: bool, fought: bool) -> bool {
    roll == 0 && way && fought
}

/// Where the dryad druid blinks: `angle_roll` (`rand() % 361`) degrees about its target, three
/// times the reach of the two (`0x4DBC60`) from it, as an offset from its target's point.
pub fn druid_blink(angle_roll: u32, reach: f32) -> (f32, f32) {
    let angle = f32::from(u16::try_from(angle_roll % 361).unwrap_or(0)).to_radians();
    let far = 3.0 * reach;
    (far * angle.cos(), far * angle.sin())
}

/// The thorns that the dryad druid sets as it blinks (`0x4D2E10`): a group at its target's point
/// at the spell's level `L/5 + 1` of its own level `L`, and five about it, 100 from it at 0, 72,
/// 144, 216 and 288 degrees, at `L/7 + 1`; each an offset of its centre and its spell's level.
pub fn druid_thorns(level: u32) -> Vec<((f32, f32), u32)> {
    let mut groups = vec![((0.0, 0.0), crate::fight::creature_spell_base(level))];
    groups.extend((0_u16..5).map(|k| {
        let angle = f32::from(k * 72).to_radians();
        (
            (DRUID_RING * angle.cos(), DRUID_RING * angle.sin()),
            level / 7 + 1,
        )
    }));
    groups
}

/// How far the dryad druid's ring of thorns stands from its target (the double at `0x890EB8`).
pub const DRUID_RING: f32 = 100.0;
/// Its deadline after a blink: the real clock's whole seconds and 2 (`0x4D6760`).
pub const DRUID_DEADLINE: f64 = 2.0;
/// The thorns' scatter of a creature's `0x4D2E10`: each `rand() % 101` beyond its centre along
/// both axes, where it may stand, else at the centre.
pub const DRUID_SCATTER: (f32, u32) = (0.0, 101);

/// What a caster of the spell `spell` casts it on: itself (the holy shield, the blades of light),
/// else its target.
pub fn on_itself(spell: u16) -> bool {
    matches!(spell, HOLY_SHIELD | BLADES)
}

/// What the ice elf casts within its reach and 30 (`0x4D4E50`, mark `0x208`), by a roll of 1 in 3
/// (`roll`, a `R(0, 2)` of 0; **hypothesis** for the value) with its deadline passed: of nine
/// (`choice`), the lightning at the hero in six, the holy light in two, the holy shield on itself
/// in one.
pub fn ice_elf_casts(
    distance: f32,
    reach: f32,
    (roll, choice): (u32, u32),
    passed: bool,
) -> Option<u16> {
    (distance <= reach + 30.0 && roll % 3 == 0 && passed).then_some(match choice % 9 {
        0..=5 => crate::spells::LIGHTNING,
        6 | 7 => HOLY_LIGHT,
        _ => HOLY_SHIELD,
    })
}

/// The Seraphim's arts that the ice druid orders itself (mark `0x209`): her BFG and her energy
/// bolts.
pub const ICE_DRUIDS_BFG: u16 = 1018;
pub const ICE_DRUIDS_BOLTS: u16 = 1019;

/// How many decisions the ice druid stands after it sets out on its stroll about its target
/// (`+0x129` 3, `0x4D7DC2`).
pub const ICE_DRUID_STROLL_STANDS: u8 = 3;

/// The ice druid's type, and the slot of the clip it plays for the Seraphim's 1018 and 1019 in
/// place of her 149 and 152 (the executor's type test at `0x506017` and `0x506137`; seen in the
/// original, both arts of a 141 playing 154).
pub const ICE_DRUID: u32 = 141;
pub const ICE_DRUIDS_ART_SLOT: u16 = 154;

/// The hell golems, whose Gladiator's `Attacke` plays their own slots ([`attacke_slot`]).
pub const HELL_GOLEMS: [u32; 2] = [204, 350];
/// The minimummies, likewise.
pub const MINIMUMMIES: [u32; 4] = [192, 329, 342, 343];

/// The slot that a creature of the type `creature`, holding what is of the class `class`, plays
/// for the Gladiator's `Attacke` ([`GLADIATORS_ATTACKE`]) in place of its class's, where it is one
/// of the six types that play their own (`0x502667`–`0x5028A5`; docs/re/arts.md, "The arts'
/// clips", #3428), by `dice`: a hell golem by a coin (`rand() % 2`) the `Attacke`'s slot by what
/// it holds, 212 for the class 2 and 211 for any other, or the first attack of its class, 89 for
/// the class 2, 79 bare-handed and 84 for any other; a minimummy, whatever it holds, 144 in one
/// case of three (`rand() % 3` of 0), else 145 or 146 by a coin. None for another type or art.
pub fn attacke_slot(
    creature: u32,
    class: u8,
    art: u16,
    dice: &mut impl crate::spawning::Dice,
) -> Option<u16> {
    if art != GLADIATORS_ATTACKE {
        return None;
    }
    if HELL_GOLEMS.contains(&creature) {
        let two_handed = class == 2;
        return Some(match (dice.below(2), two_handed, class) {
            (0, true, _) => 212,
            (0, false, _) => 211,
            (_, true, _) => 89,
            (_, false, 0) => 79,
            _ => 84,
        });
    }
    if MINIMUMMIES.contains(&creature) {
        return Some(if dice.below(3) == 0 {
            144
        } else {
            145 + u16::try_from(dice.below(2)).unwrap_or(0)
        });
    }
    None
}

/// The slot that the creature of the type `creature` plays for `art` in place of the Seraphim's
/// own ([`ICE_DRUIDS_ART_SLOT`]), where it has one.
pub fn ice_druids_slot(creature: u32, art: u16) -> Option<u16> {
    (creature == ICE_DRUID && matches!(art, ICE_DRUIDS_BFG | ICE_DRUIDS_BOLTS))
        .then_some(ICE_DRUIDS_ART_SLOT)
}

/// Whether the ice druid, `distance` from its target and `reach` the two's reach, orders itself
/// at a decision (mark `0x209`, `0x4D7D0C`–`0x4D7D23`): nearer than five times the reach, by a
/// roll `rand() % 3` of 0 (`roll`, rolled only there); else it strolls about its target.
pub fn ice_druid_orders(distance: f32, reach: f32, roll: impl FnOnce() -> u32) -> bool {
    distance < 5.0 * reach && roll().is_multiple_of(3)
}

/// What the ice druid orders itself (`0x4D7D47`–`0x4D7D82`): the blades of light about itself
/// by a roll `rand() % 3` not 0 (`blades`); else an art at the hero, [`ICE_DRUIDS_BFG`] by a roll
/// `rand() % 6` not 0 (`art`, rolled only then), else [`ICE_DRUIDS_BOLTS`].
pub fn ice_druid_order(blades: u32, art: impl FnOnce() -> u32) -> DruidOrder {
    if !blades.is_multiple_of(3) {
        DruidOrder::Blades
    } else if !art().is_multiple_of(6) {
        DruidOrder::Art(ICE_DRUIDS_BFG)
    } else {
        DruidOrder::Art(ICE_DRUIDS_BOLTS)
    }
}

/// The ice druid's order of itself ([`ice_druid_order`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DruidOrder {
    /// The blades of light ([`BLADES`]) about itself (the AI's state 6 at its own id).
    Blades,
    /// The weapon art at the hero (the AI's state 11).
    Art(u16),
}

/// What the god's child casts within its reach and 30 (mark `0x20B`), by a roll of 1 in 3: the
/// chain lightning at the hero in three cases of four (`choice`), else the lightning.
pub fn gods_child_casts(distance: f32, reach: f32, (roll, choice): (u32, u32)) -> Option<u16> {
    (distance <= reach + 30.0 && roll % 3 == 0).then_some(if choice % 4 < 3 {
        CHAIN
    } else {
        crate::spells::LIGHTNING
    })
}

/// Whether the demon prince stands beyond its reach and 30 of its target (mark `0x20C`,
/// `0x4D8578`), where it casts its fan of flames by a coin.
pub fn prince_far(distance: f32, reach: f32) -> bool {
    distance > reach + SPECIAL_ARTS_REACH
}

/// How far from the demon prince it calls and counts its group's members (`0x4D8385`–`0x4D8656`).
pub const PRINCE_CALLS: f32 = 1000.0;

/// How far about its target the demon prince runs within its reach and 30 (the float
/// `0x890EC0`), and the decisions it stands after (`0x4D85B5`).
pub const PRINCE_RUN: f32 = 280.0;
pub const PRINCE_RUN_STANDS: u8 = 3;

/// How far about its target Anducar's guard runs (the float `0x890E88`), the distance from its
/// point within which it orders no walk (`0x4B2350`), and the faces of its last roll, whose 0
/// answers 0 (`0x443B20(0, 10)` at `0x4DB4A0`).
pub const GUARD_RUN: f32 = 300.0;
pub const GUARD_RUN_NEAR: f32 = 80.0;
pub const GUARD_ANSWERS: u32 = 11;

/// How far ahead Anducar's guard's deadline may stand, in seconds, past which its decision sets
/// it to 0 (`0x4DAF56`–`0x4DAFF3`).
pub const GUARD_DEADLINE_RESET: f64 = 100.0;

/// The angle in whole degrees of the point that Anducar's guard runs to about its target
/// (`0x4DB2FB`–`0x4DB37F`): at its index `i` in its group's list `120·i` below 3 and `120·i + 60`
/// from 3, else its roll `rolled`.
pub fn guard_run_degrees(index: Option<usize>, rolled: u32) -> u32 {
    match index.and_then(|index| u32::try_from(index).ok()) {
        Some(i) if i < 3 => 120 * i,
        Some(i) => i.saturating_mul(120).saturating_add(60),
        None => rolled,
    }
}

/// The prince's guards' distances in their reach (`0x4DA3CE`–`0x4DA908`): beyond 7 of them from
/// a target that fights nothing, nearly whole ([`nearly_whole`]), they leave their fight; beyond
/// 2 they take their place by their group's first member ([`princes_guard_place`]).
pub const PRINCES_GUARD_LEAVES: f32 = 7.0;
pub const PRINCES_GUARD_PLACES: f32 = 2.0;

/// Whether `current` health of `most` is more than nine tenths of it (`0x4DA4A4`).
pub fn nearly_whole(current: u32, most: u32) -> bool {
    u64::from(current) * 10 > u64::from(most) * 9
}

/// The floats of a prince's guard's angle about its group's first member (`0x890E18`,
/// `0x890E14`, `0x890E90`): π as the original writes it, the degrees of a half turn and a quarter
/// turn in radians.
#[expect(
    clippy::approx_constant,
    reason = "the original's own π, which the place keeps"
)]
const PLACE_PI: f32 = 3.1415;
const HALF_TURN: f32 = 180.0;
const QUARTER_TURN: f32 = 1.57075;

/// The place of a prince's guard of size `size` at the index `index` of its group's list by the
/// list's first member at `first` facing `facing` along the grid (`0x4DA70B`–`0x4DA7E1`):
/// `⌊2·i·s/3⌋` from it at the angle `h·π/180 + π/2` on the grid's axes, `h` that member's heading
/// on the screen ([`crate::fight::split::screen_heading`]).
pub fn princes_guard_place(first: Spot, facing: Spot, index: usize, size: u32) -> Spot {
    let far = u64::try_from(index)
        .unwrap_or(u64::MAX)
        .saturating_mul(2 * u64::from(size))
        / 3;
    let far = u16::try_from(far).map_or(f32::from(u16::MAX), f32::from);
    let heading = crate::fight::split::screen_heading(facing);
    let heading = i16::try_from(heading).map_or(0.0, f32::from);
    let angle = heading * PLACE_PI / HALF_TURN + QUARTER_TURN;
    first + Spot::new(angle.cos(), angle.sin()) * far
}

/// How near its place a prince's guard turns as its group's first member faces, the rounded root
/// of the squares (`0x4DA88C`).
pub const PLACE_NEAR: f32 = 10.0;

/// The heal and the shields a magician casts on a friend (`0x4D31C0`): `HEILKRAFT` (7), the fire
/// skin (24) and the stone skin (2).
pub const HEAL: u16 = 7;
pub const FIRE_SKIN: u16 = 24;
pub const STONE_SKIN: u16 = 2;

/// Whether `spell` is cast on a friend of the caster's rather than on its target: the heal and the
/// shields.
pub fn on_a_friend(spell: u16) -> bool {
    matches!(spell, HEAL | FIRE_SKIN | STONE_SKIN)
}

/// How far a magician's friends are that it aids (`0x4D31C0`): the hero's hostiles nearer than
/// 700 ([`friend_near`]).
pub const FRIENDS_WITHIN: f32 = 700.0;

/// Whether a creature `distance` from a magician is near enough to be its friend: the distance
/// rounded, under [`FRIENDS_WITHIN`] (`0x4D360F`–`0x4D3614`).
pub fn friend_near(distance: f32) -> bool {
    distance.round() < FRIENDS_WITHIN
}

/// The chance of 101 by which a magician of type `creature` aids a friend instead of its type's
/// spell (`0x4D31C0`): 30, 60 for the priestess (311) and the priest (312) without a script's spell
/// (`scripted` 0, `0x4D33B2`, `0x4D3422`); none for the types of a choice of their own (183, 127,
/// 143, 144, 182, 212, 697).
pub fn aid_chance(creature: u32, scripted: u16) -> Option<u32> {
    match creature {
        183 | 127 | 143 | 144 | 182 | 212 | 697 => None,
        311 | 312 if scripted == 0 => Some(60),
        _ => Some(30),
    }
}

/// What a magician casts on a friend (`0x4D31C0`), with a roll `rand() % 101` below its chance
/// ([`aid_chance`]): the heal on a friend under three quarters of its health (`wounded`), else on
/// one that fights (`fighting`) the fire skin in two cases of three (`shield`, a `rand() % 3` not
/// 0) or the stone skin; none without such a friend.
pub fn aid(roll: u32, chance: u32, (wounded, fighting): (bool, bool), shield: u32) -> Option<u16> {
    if roll % 101 >= chance {
        return None;
    }
    if wounded {
        Some(HEAL)
    } else if fighting {
        Some(if !shield.is_multiple_of(3) {
            FIRE_SKIN
        } else {
            STONE_SKIN
        })
    } else {
        None
    }
}

/// Sharifa (697), who casts her heal where the hero is under a third of his health, on the
/// friend of the least share about her or on herself, never on the hero (`0x4D31C0`).
pub const SHARIFA: u32 = 697;
/// Sharifo (700), who flees a target that fights it at its stand's end whatever else holds
/// (`0x4E0B4C`).
pub const SHARIFO: u32 = 700;
/// Anducar (182) and his demon (183), who decide by a copy of the mark 8's decision of their own
/// (`0x4D6CA1`).
pub const ANDUCAR: u32 = 182;
pub const ANDUCARS_DEMON: u32 = 183;

/// Whether the local hero at `health` of `most` is low enough for Sharifa's heal (`0x4D31C0`):
/// his health under a third of his most, whole.
pub fn hero_low(health: u32, most: u32) -> bool {
    health < most / 3
}

/// The friend that the heal or a shield of a magician's type's own choice goes to
/// (`0x4D3580`…`0x4D36CD`): of `candidates`, each its health and its most, the caster's own first
/// in the list, the first of the least share of health for the heal ([`HEAL`]) and of the
/// greatest for a shield; none of an empty list.
pub fn by_share<T: Copy>(spell: u16, candidates: &[(T, u32, u32)]) -> Option<T> {
    let share = |health: u32, most: u32| f64::from(health) / f64::from(most.max(1));
    let heal = spell == HEAL;
    candidates
        .iter()
        .fold(None, |kept: Option<(T, f64)>, &(who, health, most)| {
            let this = share(health, most);
            match kept {
                Some((_, held)) if if heal { this >= held } else { this <= held } => kept,
                _ => Some((who, this)),
            }
        })
        .map(|(who, _)| who)
}

/// Whether a friend at `health` of `most` is wounded enough for a magician's heal: under three
/// quarters of its most.
pub fn wounded(health: u32, most: u32) -> bool {
    u64::from(health) * 4 < u64::from(most) * 3
}

/// The spell a magician of type `creature` casts (the chooser `0x4D31C0`): by its type, a script's
/// spell (`+0x2B6`, `scripted`) first for the others, `hero_low` whether the hero's health is under
/// a third of its most (Sharifa's heal), `followers` its followers; none, and it stops.
/// The spells 4, 30, 32 and 33 become 13 and 35 becomes 11; a type of no spell takes 5 in one case
/// of four, else 3 in one of five, else 34 or 43; the summon (3) while it has followers becomes 5
/// in four cases of five, else 43. The friends' heals and shields of the others' chance (30, 60
/// for the priestess and the priest) are not here. Which value of each roll is which is a
/// **hypothesis**: the first of the pair, or the larger share, the roll's lower values.
pub fn mage_spell(
    creature: u32,
    scripted: u16,
    (hero_low, followers): (bool, u32),
    rng: &mut impl Dice,
) -> Option<u16> {
    let mut half = |a: u16, b: u16| if rng.below(2) == 0 { a } else { b };
    let spell = match creature {
        183 => half(52, 69),
        127 | 143 | 144 => 53,
        182 => half(5, 52),
        212 => 72,
        697 if hero_low => 7,
        697 => match rng.below(21) {
            0..=4 => 5,
            5..=9 => 34,
            10..=13 => 40,
            14..=16 => 13,
            17..=19 => 39,
            _ => return None,
        },
        _ if scripted != 0 => scripted,
        267 | 270 => 26,
        105 => half(38, 34),
        216 | 265 => 39,
        258 => 5,
        262 => 34,
        263 => {
            if rng.below(5) < 4 {
                43
            } else {
                3
            }
        }
        264 => {
            if rng.below(5) < 4 {
                3
            } else {
                43
            }
        }
        266 => {
            if rng.below(3) < 2 {
                5
            } else {
                40
            }
        }
        268 => 23,
        269 => 13,
        311 => half(26, 34),
        312 => half(23, 34),
        693 => half(39, 5),
        700 => 52,
        _ => 0,
    };
    let spell = match spell {
        4 | 30 | 32 | 33 => 13,
        35 => 11,
        1..=72 => spell,
        _ if rng.below(4) == 0 => 5,
        _ if rng.below(5) == 0 => 3,
        _ => {
            if rng.below(2) == 0 {
                34
            } else {
                43
            }
        }
    };
    Some(if spell == 3 && (1..100).contains(&followers) {
        if rng.below(5) < 4 { 5 } else { 43 }
    } else {
        spell
    })
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a count of seconds, not negative, far below the integers' range"
)]
fn whole(value: f64) -> u32 {
    value.max(0.0) as u32
}

/// The rows of the demon prince's fan of flames, out from him (the count tested at `0x52929F`, in
/// the act's case `0x528FD9`).
const FAN_ROWS: u8 = 10;
/// The rows over which the fan widens by a flame on each side (the two divisions at
/// `0x52907B`–`0x52908B` and `0x52908D`–`0x5290A3`).
const FAN_WIDENS: u8 = 3;
/// The step between the fan's rows, in the world's units (the float `0x890998`, at `0x5290B3`).
const FAN_STEP: f32 = 100.0;
/// The turn between neighbouring flames of a row of the fan, in radians (the float `0x8907C4`, at
/// `0x529102`).
const FAN_TURN: f32 = 0.25;
/// The demon prince's fan's wave, its flames' life (rise, burn, fade) and their size
/// (`0x7C0CC0`).
const FAN_WAVE: f32 = 550.0;
pub const FAN_LIFE: f32 = 1.5;
pub const FAN_SIZE: f32 = 70.0;
/// The prince's types and the one kind of damage of each one's fan (the byte table `0x5B25BC`):
/// 185 poison, 250 fire, 251 magic, 252 physical.
const FAN_KINDS: [(u32, usize); 4] = [(185, 3), (250, 1), (251, 2), (252, 0)];

/// A flame of the demon prince's fan of flames (`0x528FD9`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FanFlame {
    /// Its turn from the line to the target, in radians.
    pub turn: f32,
    /// Its distance out from the prince along the turned line, in world units.
    pub along: f32,
    /// The seconds it waits for the wave from the prince to come to it.
    pub wait: f32,
}

/// The flames of the demon prince's fan, row by row out from him (`0x528FD9`; docs/re/arts.md,
/// "The creatures' own spells"): [`FAN_ROWS`] rows [`FAN_STEP`] apart, each widening by a flame on
/// either side every [`FAN_WIDENS`] rows, its flames [`FAN_TURN`] apart; each waits its distance
/// over [`FAN_WAVE`]. The caller lays one where it may be walked on.
pub fn fan_flames() -> impl Iterator<Item = FanFlame> {
    (0..FAN_ROWS).flat_map(|k| {
        let side = i8::try_from(k / FAN_WIDENS).unwrap_or(0);
        let along = f32::from(k) * FAN_STEP;
        (-side..=side).map(move |j| FanFlame {
            turn: FAN_TURN * f32::from(j),
            along,
            wait: along / FAN_WAVE,
        })
    })
}

/// The damages that the fan's flames of a prince of the type `creature` strike with, of its
/// `damages` (`0x5B1AF0`): those of the one kind of its type ([`FAN_KINDS`]), all four for any
/// other type.
pub fn fan_damages(creature: u32, damages: [f32; 4]) -> [f32; 4] {
    match FAN_KINDS.iter().find(|&&(of, _)| of == creature) {
        Some(&(_, kind)) => {
            let mut one = [0.0; 4];
            one[kind] = damages[kind];
            one
        }
        None => damages,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_princes_fan_lays_its_rows_widening_every_three_and_strikes_its_types_one_kind() {
        let flames: Vec<FanFlame> = super::fan_flames().collect();
        // 1, 1, 1, 3, 3, 3, 5, 5, 5 and 7 flames, out to 900.
        assert_eq!(flames.len(), 34);
        let row = |along: f32| flames.iter().filter(|f| f.along == along).count();
        assert_eq!(
            [0.0, 200.0, 300.0, 500.0, 600.0, 900.0].map(row),
            [1, 1, 3, 3, 5, 7]
        );
        let last = flames.last().copied().expect("a flame");
        assert!((last.turn - 0.75).abs() < 1e-6 && (last.along - 900.0).abs() < 1e-3);
        assert!((last.wait - 900.0 / super::FAN_WAVE).abs() < 1e-6);
        assert!(flames.iter().any(|f| (f.turn + 0.75).abs() < 1e-6));
        let damages = [1.0, 2.0, 3.0, 4.0];
        assert_eq!(super::fan_damages(185, damages), [0.0, 0.0, 0.0, 4.0]);
        assert_eq!(super::fan_damages(250, damages), [0.0, 2.0, 0.0, 0.0]);
        assert_eq!(super::fan_damages(251, damages), [0.0, 0.0, 3.0, 0.0]);
        assert_eq!(super::fan_damages(252, damages), [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(super::fan_damages(76, damages), damages);
    }

    #[test]
    fn the_marks_by_type() {
        assert!(super::mark(76) != 0 && super::mark(118) != 0);
        assert_eq!(super::mark(1), 0);
        assert_eq!(super::mark(44), 1);
        assert_eq!(super::mark(56), 9);
        assert_eq!(super::mark(271), 0x20);
        assert_eq!(super::mark(363), 0x20D);
        assert_eq!(super::mark(701), 0x1FE);
        assert_eq!(super::mark(1), 0);
    }

    use super::*;
    use crate::fight::{Rank, Rules};

    #[test]
    fn a_volley_throws_two_to_four_more_daggers() {
        let mut rng = crate::spawning::Rng::of(3, 5, 7);
        let mut seen = [0u32; 5];
        for _ in 0..300 {
            seen[usize::from(daggers_more(&mut rng))] += 1;
        }
        assert_eq!(seen[0] + seen[1], 0, "{seen:?}");
        assert!(seen[2..].iter().all(|&n| n > 60), "{seen:?}");
    }

    #[test]
    fn the_flowers_spit_or_leap_beyond_their_melee_and_the_crab_cages() {
        assert_eq!(own_mark(186), Some(OwnMark::Flower));
        assert_eq!(clip(SPIT, 333, false), FLOWERS_CLIP);
        assert_eq!(clip(FLOWER_LEAP, 186, false), FLOWER_LEAP_CLIP);
        assert!((spit_at(186) - 0.525).abs() < f32::EPSILON);
        assert!((spit_at(GIANT_SPIDER) - SPIT_AT).abs() < f32::EPSILON);
        // A reach of 75: melee within 112.
        assert!(flower_melee(111.0, 75.0) && !flower_melee(112.0, 75.0));
        assert_eq!(flower(300.0, 1), Flower::Spits);
        assert_eq!(flower(300.0, 2), Flower::Stands);
        assert_eq!(flower(400.0, 8), Flower::Leaps);
        assert_eq!(flower(800.0, 1), Flower::Stands);
        assert!(crab_cages(CRAB_QUEEN, 3) && !crab_cages(CRAB_QUEEN, 2));
        assert!(!crab_cages(GIANT_SPIDER, 3));
    }

    #[test]
    fn the_giant_spider_spits_or_bears_two_to_four_young() {
        assert_eq!(coming_on(GIANT_SPIDER), Some(SPIT));
        assert_eq!(coming_on(CRAB_QUEEN), Some(SPIT));
        assert_eq!(clip(SPIT, GIANT_SPIDER, false), SPIDER_SHOT_CLIP);
        // The giant spider alone bears young, on a first roll of 2.
        assert!(bears_young(GIANT_SPIDER, 2) && !bears_young(GIANT_SPIDER, 1));
        assert!(!bears_young(CRAB_QUEEN, 2));
        // Two young where the second roll is 0, three where the third is 0 or 1, else four.
        let young_of = |rolls: &[u32]| {
            let mut rolls = rolls.iter().copied();
            young(|| rolls.next().unwrap())
        };
        assert_eq!(young_of(&[2, 0]), 2);
        assert_eq!(young_of(&[0, 1, 1]), 3);
        assert_eq!(young_of(&[1, 2, 2, 0]), 4);
        assert_eq!(young_level(21), 11);
        assert_eq!(spit_sound(SPIT_LANDS, 3), Some(11234));
        assert_eq!(spit_sound(SPIT_SOUNDS, 4), None);
        assert!((spit_reach(1.0) - 400.0).abs() < f32::EPSILON);
    }

    #[test]
    fn the_goblin_mages_ball_lands_where_a_creature_may_stand() {
        let target = (1000.0, 2000.0);
        assert_eq!(goblin_point(target, (-100, 40), |_| true), (900.0, 2040.0));
        // The jittered point not stood on: the first of the five about the target.
        let not_jittered = |point: (f32, f32)| point != (900.0, 2040.0);
        assert_eq!(
            goblin_point(target, (-100, 40), not_jittered),
            (990.0, 1990.0)
        );
        let east = |point: (f32, f32)| point.0 > 1000.0 && point.1 > 2000.0;
        assert_eq!(goblin_point(target, (-100, 40), east), (1010.0, 2005.0));
        // None stood on: the sixth, untested.
        assert_eq!(goblin_point(target, (0, 0), |_| false), (1010.0, 2015.0));
    }

    #[test]
    fn a_cast_at_the_heros_follower_is_at_the_hero_within_750() {
        assert!(at_the_hero(749.0));
        assert!(!at_the_hero(750.0));
    }

    #[test]
    fn a_summon_makes_its_casters_creature_about_it_through_its_target() {
        // The black magician 264 of level 30 made a 567 (seen in the original).
        assert_eq!(summoned(264, 0), 567);
        assert_eq!(summoned(264, 1), 543);
        assert_eq!(summoned(312, 1), 68);
        assert_eq!(summoned(311, 0), 545);
        assert_eq!(summoned(5, 0), 72);
        // About the caster, the first point that stands a degree on from the start, each
        // coordinate truncated.
        let all = |_| true;
        assert_eq!(
            summon_point((1000.5, 1000.5), 200.0, 359, all),
            Some((1200.0, 1000.0))
        );
        // At 60 degrees of the original's π, 200 off: its cosine a little above a half.
        assert_eq!(
            summon_point((0.0, 0.0), 200.0, 59, all),
            Some((100.0, 173.0))
        );
        // Nothing stands on the side y above 1000: it turns on to the first that does.
        let below = |(_, y): (f32, f32)| y <= 1000.0;
        let (_, y) = summon_point((1000.0, 1000.0), 200.0, 0, below).unwrap_or_default();
        assert!(y <= 1000.0);
        assert_eq!(summon_point((0.0, 0.0), 100.0, 0, |_| false), None);
        // The start itself is left untested, but by a start of 360, which goes round once from 1.
        let east = |(x, y): (f32, f32)| x > 0.0 && y == 0.0;
        assert_eq!(summon_point((0.0, 0.0), 100.0, 0, east), None);
        assert_eq!(summon_point((0.0, 0.0), 100.0, 5, east), Some((100.0, 0.0)));
        assert_eq!(
            summon_point((0.0, 0.0), 100.0, 360, east),
            Some((100.0, 0.0))
        );
    }

    #[test]
    fn a_dragon_casts_its_meteors_from_beyond_its_reach_and_500_in_one_decision_of_two() {
        assert!(dragon(52) && dragon(101) && !dragon(53) && !dragon(94));
        // Its special's band (#3263): beyond its reach and nearer than 400 more.
        assert!(!in_special_band(250.0, 250.0) && in_special_band(251.0, 250.0));
        assert!(in_special_band(649.0, 250.0) && !in_special_band(650.0, 250.0));
        assert!(mark_4_special(1, false) && mark_4_special(5, false));
        assert!(!mark_4_special(0, false) && !mark_4_special(3, false));
        assert!(mark_4_special(0, true));
        assert!(dragon_casts(800.0, 250.0, 0));
        assert!(!dragon_casts(800.0, 250.0, 1));
        assert!(!dragon_casts(750.0, 250.0, 0));
    }

    #[test]
    fn the_spiders_shot_ends_with_less_than_a_twentieth_of_its_loop_left() {
        assert!(shot_ends(None));
        assert!(shot_ends(Some(0.0)));
        assert!(shot_ends(Some(0.049)));
        assert!(!shot_ends(Some(0.05)));
        assert!(!shot_ends(Some(0.68)));
        assert_eq!((SHOT_ENDS_BELOW, SHOT_TICKS_AFTER), (0.05, 2));
    }

    #[test]
    fn a_big_demon_casts_its_lasers_or_its_fire_standing_and_coming_on() {
        assert!(big_demon(53) && big_demon(94) && !big_demon(52));
        // Standing: one decision of three with a way, the lasers in two cases of three (`choice`
        // not 0 of 3, `0x4D5D96`–`0x4D5E94`, #5578).
        assert_eq!(big_demon_casts(0, true, 0), Some(DEMON_FIRE));
        assert_eq!(big_demon_casts(0, true, 1), Some(EYE_LASERS));
        assert_eq!(big_demon_casts(3, true, 2), Some(EYE_LASERS));
        assert_eq!(big_demon_casts(1, true, 0), None);
        assert_eq!(big_demon_casts(0, false, 0), None);
        // Coming on: from 371, by a roll below 5 of 101; beyond 500 the lasers, nearer the fire
        // in four cases of five.
        assert_eq!(big_demon_approaches(370.0, 0, 0), None);
        assert_eq!(big_demon_approaches(400.0, 5, 0), None);
        assert_eq!(big_demon_approaches(400.0, 4, 3), Some(DEMON_FIRE));
        assert_eq!(big_demon_approaches(400.0, 4, 4), Some(EYE_LASERS));
        assert_eq!(big_demon_approaches(600.0, 0, 0), Some(EYE_LASERS));
    }

    #[test]
    fn the_medium_spider_shoots_and_the_dragons_breathe_fire_as_they_come_on() {
        assert_eq!(coming_on(75), Some(SPIDER_SHOT));
        assert_eq!(coming_on(FIRE_GHOUL), Some(GHOUL_FIREBALL));
        assert_eq!(clip(GHOUL_FIREBALL, FIRE_GHOUL, false), GHOUL_CLIP);
        assert_eq!(
            [1, 4, 5, 10, 30, 60].map(ghoul_fireball_level),
            [None, None, Some(1), Some(2), Some(6), Some(12)]
        );
        assert_eq!(coming_on(88), Some(DRAGON_FIRE));
        assert_eq!(coming_on(76), None);
        // The dragons breathe by the clip of the state 9, not their casts' 81.
        assert_eq!(clip(DRAGON_FIRE, 88, true), SPIDER_SHOT_CLIP);
        assert_eq!(clip(METEORS, 88, true), 81);
        // As the big demons: from 371 away, by a roll below 5 of 101.
        assert!(!approaches(370.0, 0) && !approaches(400.0, 5) && approaches(400.0, 104));
        assert_eq!(clip(SPIDER_SHOT, 75, false), SPIDER_SHOT_CLIP);
        // One of its four sounds in four cases of five.
        assert_eq!(spider_shot_sound(0), Some(1248));
        assert_eq!(spider_shot_sound(3), Some(1243));
        assert_eq!(spider_shot_sound(4), None);
    }

    #[test]
    fn the_magicians_choose_their_spells_by_their_types() {
        use crate::spawning::Script;
        assert!(mark_8(127) && mark_8(266) && mark_8(312) && !mark_8(271) && !mark_8(48));
        let mut none = Script::new(Vec::new());
        assert_eq!(mage_spell(127, 0, (false, 0), &mut none), Some(53));
        assert_eq!(mage_spell(268, 0, (false, 0), &mut none), Some(23));
        // A script's spell first, 33 made 13.
        assert_eq!(mage_spell(268, 33, (false, 0), &mut none), Some(13));
        // The black magician 266: the fireball in two cases of three, else the cage.
        assert_eq!(
            mage_spell(266, 0, (false, 0), &mut Script::new(vec![1])),
            Some(5)
        );
        assert_eq!(
            mage_spell(266, 0, (false, 0), &mut Script::new(vec![2])),
            Some(40)
        );
        // The 264's summon becomes the fireball while it has a follower.
        assert_eq!(
            mage_spell(264, 0, (false, 1), &mut Script::new(vec![0, 0])),
            Some(5)
        );
        // Sharifa heals the hero under a third of his health, else rolls, once for nothing.
        assert_eq!(mage_spell(697, 0, (true, 0), &mut none), Some(7));
        assert_eq!(
            mage_spell(697, 0, (false, 0), &mut Script::new(vec![20])),
            None
        );
    }

    #[test]
    fn the_casters_of_marks_of_their_own_cast_their_spells() {
        assert_eq!(own_mark(271), Some(OwnMark::Blinker));
        assert_eq!(own_mark(251), Some(OwnMark::Prince));
        assert_eq!(own_mark(266), None);
        assert_eq!(
            ice_elf_casts(100.0, 90.0, (0, 5), true),
            Some(crate::spells::LIGHTNING)
        );
        assert_eq!(ice_elf_casts(100.0, 90.0, (0, 7), true), Some(HOLY_LIGHT));
        assert_eq!(ice_elf_casts(100.0, 90.0, (0, 8), true), Some(HOLY_SHIELD));
        assert_eq!(ice_elf_casts(100.0, 90.0, (0, 0), false), None);
        assert_eq!(ice_elf_casts(130.0, 90.0, (0, 0), true), None);
        assert!(ice_druid_orders(449.0, 90.0, || 3));
        let no_roll = || -> u32 { unreachable!("this roll is not rolled") };
        assert!(!ice_druid_orders(450.0, 90.0, no_roll));
        assert!(!ice_druid_orders(100.0, 90.0, || 1));
        assert!(!ice_druid_orders(100.0, 90.0, || 2));
        let no_art = no_roll;
        assert_eq!(ice_druid_order(1, no_art), DruidOrder::Blades);
        assert_eq!(ice_druid_order(2, no_art), DruidOrder::Blades);
        assert_eq!(ice_druid_order(3, || 5), DruidOrder::Art(ICE_DRUIDS_BFG));
        assert_eq!(ice_druid_order(0, || 1), DruidOrder::Art(ICE_DRUIDS_BFG));
        assert_eq!(ice_druid_order(0, || 6), DruidOrder::Art(ICE_DRUIDS_BOLTS));
        assert_eq!(ice_druids_slot(141, 1018), Some(154));
        assert_eq!(ice_druids_slot(141, 1019), Some(154));
        assert_eq!(ice_druids_slot(141, 1020), None);
        assert_eq!(ice_druids_slot(140, 1019), None);
        assert_eq!(gods_child_casts(100.0, 90.0, (0, 2)), Some(CHAIN));
        assert_eq!(
            gods_child_casts(100.0, 90.0, (0, 3)),
            Some(crate::spells::LIGHTNING)
        );
        assert!(prince_far(120.1, 90.0) && !prince_far(120.0, 90.0));
        assert!(on_itself(BLADES) && !on_itself(CHAIN));
    }

    #[test]
    fn the_spiders_throw_is_ten_times_the_line_to_its_target_or_a_roll_where_short() {
        assert_eq!(own_mark(crate::arts::SPIDER), Some(OwnMark::Spider));
        // Both parts long: no roll for them, then the spin's three.
        let mut rolls = Rolls(vec![0, 30, 15]);
        let (velocity, spin) = spider_leap(Spot::new(5.0, 5.0), Spot::new(25.0, -15.0), &mut rolls);
        assert_eq!(velocity, [200.0, -200.0]);
        assert_eq!(spin, [-15.0, 15.0, 0.0]);
        assert!(rolls.0.is_empty());
        // Shorter than 10 along an axis, by a hair either way: that part rolled 0 to 100, less 50.
        let mut rolls = Rolls(vec![100, 0, 7, 7, 7]);
        let (velocity, spin) = spider_leap(Spot::new(0.0, 0.0), Spot::new(9.9, -9.9), &mut rolls);
        assert_eq!(velocity, [500.0, -500.0]);
        assert_eq!(spin, [-8.0; 3]);
        let mut rolls = Rolls(vec![7, 7, 7]);
        let (velocity, _) = spider_leap(Spot::new(0.0, 0.0), Spot::new(10.0, -10.0), &mut rolls);
        assert_eq!(velocity, [100.0, -100.0]);
    }

    #[test]
    fn the_group_specials_take_their_points_by_the_list() {
        // Anducar's guard: 0°, 120°, 240°, then 60°, 180° and 300° on; none listed, its roll.
        let degrees: Vec<u32> = (0..7).map(|i| guard_run_degrees(Some(i), 7)).collect();
        assert_eq!(degrees, [0, 120, 240, 420, 540, 660, 780]);
        assert_eq!(guard_run_degrees(None, 7), 7);
        // More than nine tenths of its health.
        assert!(nearly_whole(91, 100) && !nearly_whole(90, 100) && !nearly_whole(0, 0));
        // The third of the list of size 100, by a first member facing along the grid's x: its
        // screen heading −26°, the angle 1.117, 133 off.
        let place = princes_guard_place(Spot::new(10.0, 20.0), Spot::new(1.0, 0.0), 2, 100);
        assert!((place.x - 68.307).abs() < 0.01 && (place.y - 139.538).abs() < 0.01);
        assert_eq!(
            princes_guard_place(Spot::new(10.0, 20.0), Spot::new(1.0, 0.0), 0, 100),
            Spot::new(10.0, 20.0)
        );
    }

    #[test]
    fn a_raising_stands_up_a_hostile_monster_of_no_magician_nor_dragon() {
        assert!(raisable(263, (36, 5), true, 0));
        assert!(raisable(263, (36, 5), true, 42));
        assert!(raisable(263, (36, 5), true, 44));
        assert!(!raisable(263, (36, 5), true, 43));
        assert!(!raisable(263, (36, 5), false, 0));
        assert!(!raisable(263, (264, 2), true, 0) && !raisable(263, (266, 2), true, 0));
        assert!(!raisable(263, (52, 10), true, 0) && !raisable(312, (36, 5), true, 0));
        assert!(sprinter(211) && sprinter(349) && !sprinter(212));
    }

    #[test]
    fn a_magician_aids_a_wounded_or_fighting_friend_by_its_chance() {
        assert_eq!(aid_chance(127, 0), None);
        assert_eq!(aid_chance(127, 5), None);
        assert_eq!(aid_chance(311, 0), Some(60));
        assert_eq!(aid_chance(312, 0), Some(60));
        assert_eq!(aid_chance(311, 5), Some(30));
        assert_eq!(aid_chance(312, 5), Some(30));
        assert_eq!(aid_chance(266, 0), Some(30));
        assert_eq!(aid_chance(266, 5), Some(30));
        assert_eq!(aid(29, 30, (true, true), 0), Some(HEAL));
        assert_eq!(aid(30, 30, (true, true), 0), None);
        assert_eq!(aid(0, 30, (false, true), 1), Some(FIRE_SKIN));
        assert_eq!(aid(0, 30, (false, true), 2), Some(FIRE_SKIN));
        assert_eq!(aid(0, 30, (false, true), 0), Some(STONE_SKIN));
        assert_eq!(aid(0, 30, (false, false), 0), None);
        assert!(wounded(74, 100) && !wounded(75, 100));
        assert!(on_a_friend(HEAL) && !on_a_friend(5));
    }

    #[test]
    fn a_magician_whose_target_fights_it_casts_by_a_second_roll() {
        // docs/re/ai.md, "The mark 8's decision" (`0x4D6834`–`0x4D68F3`).
        let never = || -> u32 { panic!("a second roll drawn") };
        assert!(mage_casts(1, true, true, false, never) && mage_casts(4, true, true, true, never));
        assert!(
            !mage_casts(1, true, false, false, never) && !mage_casts(1, false, true, false, never)
        );
        assert!(!mage_casts(0, true, true, false, never));
        assert!(
            mage_casts(0, false, false, true, || 3) && !mage_casts(1, false, false, true, || 2)
        );
        // Its target fighting it: with the way and the deadline passed in 5 decisions of 9,
        // without them in 3 of 9.
        let casts_of = |way: bool| {
            (0..3)
                .flat_map(|roll| (0..3).map(move |second| (roll, second)))
                .filter(|&(roll, second)| mage_casts(roll, way, way, true, || second))
                .count()
        };
        assert_eq!((casts_of(true), casts_of(false)), (5, 3));
    }

    #[test]
    fn a_magician_keeps_its_band_casts_and_stays() {
        assert!(mage_leaves_band(650.0, false, 1, 1.0) && !mage_leaves_band(650.0, false, 20, 1.0));
        assert!(mage_leaves_band(300.0, true, 1, 1.0) && !mage_leaves_band(300.0, false, 1, 1.0));
        assert!(!mage_leaves_band(MAGE_NEAR, true, 1, 1.0));
        // Slowed to 0.1 or less, it takes no band's walk (`0x4D61F8`–`0x4D622E`).
        assert!(mage_leaves_band(650.0, false, 1, 0.5) && !mage_leaves_band(650.0, false, 1, 0.1));
        assert!(band_walks(650.0, 266) && !band_walks(650.0, 183) && !band_walks(270.0, 266));
        assert!(mage_stays(0, 500.0, true) && !mage_stays(1, 500.0, true));
        assert!(!mage_stays(0, 399.0, true) && !mage_stays(0, 500.0, false));
        assert!(cages(266, 500.0, (2, 0), (8, 3), (false, true)));
        assert!(!cages(266, 500.0, (2, 0), (7, 3), (false, true)));
        assert!(!cages(182, 500.0, (2, 0), (30, 3), (false, true)));
    }

    #[test]
    fn the_mark_1s_casters_cast_their_types_spells() {
        assert_eq!(mark_1(48), Some((FIREBALL, 1)));
        assert_eq!(mark_1(80), Some((FIREBALL, 2)));
        assert_eq!(mark_1(64), Some((WHIRLWIND, 0)));
        assert_eq!(mark_1(66), Some((LIGHTNING, 0)));
        assert_eq!(mark_1(67), Some((METEORS, 0)));
        assert_eq!(mark_1(33), None);
    }

    #[test]
    fn a_creature_casts_with_its_spells_clip() {
        assert_eq!(clip(FIREBALL, 48, false), 155);
        assert_eq!(clip(WHIRLWIND, 64, false), 155);
        assert_eq!(clip(LIGHTNING, 66, false), 158);
        assert_eq!(clip(LIGHTNING, 140, false), 147);
        assert_eq!(clip(STONE, 44, false), 157);
        assert_eq!(clip(METEORS, 67, false), 157);
        assert_eq!(clip(METEORS, 52, true), 81);
        assert_eq!(clip(5, 182, false), 154);
        assert_eq!(clip(53, 127, false), 84);
    }

    #[test]
    fn a_caster_waits_five_to_seven_seconds_shorter_as_it_rises() {
        // 6 to 8 at the level 1, five to seven seconds; a boss four to five.
        assert_eq!(deadline(1, false, 0, 0), 5);
        assert_eq!(deadline(1, false, 0, 2), 7);
        assert_eq!(deadline(1, true, 0, 2), 6);
        assert_eq!(deadline(60, false, 0, 0), 4);
        // Each hostile of the magicians in the melee a second more.
        assert_eq!(deadline(1, false, 2, 0), 7);
    }

    #[test]
    fn a_caster_keeps_its_band_and_casts_by_its_rolls() {
        assert!(leaves_band(200.0, true, 0, 1.0) && !leaves_band(200.0, false, 0, 1.0));
        assert!(leaves_band(400.0, false, 0, 1.0) && !leaves_band(400.0, false, BAND_MOVES, 1.0));
        assert!(!leaves_band(270.0, true, 0, 1.0));
        // Slowed to 0.1 or less, it takes no band's walk (`0x4D54FD`–`0x4D5543`); the stone's 1e-4 neither.
        assert!(leaves_band(400.0, false, 0, 0.5) && !leaves_band(400.0, false, 0, SLOWED_TO));
        assert!(!leaves_band(200.0, true, 0, 1e-4));
        assert!(casts(2, true, true) && !casts(1, true, true) && !casts(2, false, true));
        assert!(!casts(2, true, false));
        // Alone or the nearest, it fights hand to hand in one decision of three.
        assert!(!casting(false, true, 0) && casting(false, true, 1));
        assert!(casting(true, false, 0));
        // The stone from 400 to 1,500, its level above 5 and at least the hero's.
        assert!(holds(800.0, (2, 0), (6, 6), (false, true)));
        assert!(!holds(300.0, (2, 0), (6, 6), (false, true)));
        assert!(!holds(800.0, (2, 0), (5, 1), (false, true)));
        assert!(!holds(800.0, (2, 0), (6, 7), (false, true)));
        assert!(!holds(800.0, (2, 0), (6, 6), (true, true)));
    }

    #[test]
    fn a_creatures_spell_is_of_its_fifth_level_and_its_damage_of_magie_all() {
        let rules = Rules::default();
        assert_eq!(rules.creature_spell_level(9, Rank::Common), 2);
        assert_eq!(rules.creature_spell_level(9, Rank::Boss), 2);
        // The balance's 1.4 a float a little below it: 5 · 1.4 falls short of 7 (a quirk).
        assert_eq!(rules.creature_spell_level(20, Rank::Boss), 6);
        assert_eq!(rules.creature_spell_level(25, Rank::Boss), 8);
        assert_eq!(rules.creature_spell_level(20, Rank::Champion), 6);
        let damage = |level| (rules.creature_spell_damage(level) * 1000.0).round();
        assert_eq!(
            [1, 2, 3, 4, 5, 6, 7].map(damage),
            [597.0, 642.0, 707.0, 690.0, 790.0, 771.0, 767.0]
        );
    }

    #[test]
    fn the_black_magicians_blink_tries_a_square_of_500_about_it() {
        assert_eq!(blink_try(0, 1000), (-500.0, 500.0));
        assert_eq!(blink_try(500, 1001), (0.0, -500.0));
        assert_eq!(blink_try(1500, 250), (-1.0, -250.0));
    }

    #[test]
    fn the_dryad_druid_blinks_three_reaches_off_and_sets_six_groups_of_thorns() {
        // One roll of six, a straight way, its target fighting it.
        assert!(druid_blinks(0, true, true));
        assert!(!druid_blinks(1, true, true) && !druid_blinks(0, false, true));
        assert!(!druid_blinks(0, true, false));
        // At 0 and 90 degrees, the reach 100: 300 off.
        let (x, y) = druid_blink(0, 100.0);
        assert!((x - 300.0).abs() < 1e-3 && y.abs() < 1e-3);
        let (x, y) = druid_blink(90, 100.0);
        assert!(x.abs() < 1e-3 && (y - 300.0).abs() < 1e-3);
        // A druid of level 21: the centre's at 5, the ring's five at 4, 100 off at 72 degrees.
        let groups = druid_thorns(21);
        assert_eq!(groups.len(), 6);
        assert_eq!(groups[0], ((0.0, 0.0), 5));
        assert!(groups[1..].iter().all(|&(_, level)| level == 4));
        let ((x, y), _) = groups[2];
        assert!((x.hypot(y) - DRUID_RING).abs() < 1e-3);
        assert!((y.atan2(x).to_degrees() - 72.0).abs() < 1e-3);
    }

    #[test]
    fn sharifas_heal_takes_the_least_share_once_the_hero_is_under_a_third() {
        assert!(hero_low(99, 300) && !hero_low(100, 300));
        // Sharifa at 90 of 100, the hero at 40 of 150, a follower at 50 of 60.
        assert_eq!(
            by_share(HEAL, &[(0, 90, 100), (1, 40, 150), (2, 50, 60)]),
            Some(1)
        );
        // None below the caster's own: herself.
        assert_eq!(by_share(HEAL, &[(0, 10, 100), (1, 40, 150)]), Some(0));
        assert_eq!(by_share::<u8>(HEAL, &[]), None);
    }

    #[test]
    fn a_magicians_own_shield_goes_to_the_friend_of_the_greatest_share_its_heal_to_the_least() {
        // The caster at 50 of 100, friends at 80 of 100, 40 of 50 and 30 of 100.
        let friends = [(0, 50, 100), (1, 80, 100), (2, 40, 50), (3, 30, 100)];
        assert_eq!(by_share(FIRE_SKIN, &friends), Some(1));
        assert_eq!(by_share(STONE_SKIN, &friends), Some(1));
        assert_eq!(by_share(HEAL, &friends), Some(3));
        // None above the caster's own share, or below it: itself.
        assert_eq!(by_share(FIRE_SKIN, &[(0, 90, 100), (1, 45, 50)]), Some(0));
        assert_eq!(by_share(HEAL, &[(0, 45, 50), (1, 90, 100)]), Some(0));
        assert!(friend_near(699.4) && !friend_near(699.5) && !friend_near(700.0));
    }

    /// Dice that answer `rolls` in turn, each below its `n`.
    struct Rolls(Vec<u32>);

    #[test]
    fn set_52_turns_a_hold_in_one_case_of_three_by_a_coin() {
        use super::{Turned, turned_hold};
        // No roll at all for a target without the flag.
        let mut rolls = Rolls(vec![0, 1]);
        assert_eq!(turned_hold(false, &mut rolls), None);
        assert_eq!(rolls.0, [0, 1]);
        // A roll of 0 turns it, the coin's 1 onto the caster, its 0 onto the nearest hostile.
        assert_eq!(
            turned_hold(true, &mut Rolls(vec![0, 1])),
            Some(Turned::Caster)
        );
        assert_eq!(
            turned_hold(true, &mut Rolls(vec![0, 0])),
            Some(Turned::Nearest)
        );
        // A roll of 1 or 2 leaves it, and draws no coin.
        for roll in [1, 2] {
            let mut rolls = Rolls(vec![roll, 1]);
            assert_eq!(turned_hold(true, &mut rolls), None);
            assert_eq!(rolls.0, [1]);
        }
    }

    impl crate::spawning::Dice for Rolls {
        fn below(&mut self, n: u32) -> u32 {
            let roll = if self.0.is_empty() {
                0
            } else {
                self.0.remove(0)
            };
            roll.min(n.saturating_sub(1))
        }
    }

    #[test]
    fn the_hell_golems_and_the_minimummies_play_their_own_attacke() {
        use super::{GLADIATORS_ATTACKE, attacke_slot};
        let slot = |creature, class, rolls: &[u32]| {
            attacke_slot(
                creature,
                class,
                GLADIATORS_ATTACKE,
                &mut Rolls(rolls.to_vec()),
            )
        };
        // A hell golem: by a coin the Attacke's slot by what it holds, or its first attack.
        assert_eq!(
            (slot(204, 2, &[0]), slot(204, 1, &[0]), slot(350, 0, &[0])),
            (Some(212), Some(211), Some(211))
        );
        assert_eq!(
            (slot(204, 2, &[1]), slot(204, 0, &[1]), slot(350, 1, &[1])),
            (Some(89), Some(79), Some(84))
        );
        // A minimummy: 144 in one case of three, else 145 or 146 by a coin, whatever it holds.
        assert_eq!(slot(192, 0, &[0]), Some(144));
        assert_eq!(
            (slot(329, 1, &[1, 0]), slot(343, 2, &[2, 1])),
            (Some(145), Some(146))
        );
        // Another type, or another art, none.
        assert_eq!(slot(76, 0, &[0]), None);
        assert_eq!(attacke_slot(204, 0, 1058, &mut Rolls(vec![0])), None);
    }

    #[test]
    fn the_type_701s_attacke_alone_turns_off_its_target() {
        use super::{ATTACKE_TURN, GENERIC_ATTACKE, GENERIC_HARDHIT, art_turn};
        assert_eq!(art_turn(701, GENERIC_ATTACKE), ATTACKE_TURN);
        // Some 45°, counter-clockwise on the screen.
        assert!((art_turn(701, GENERIC_ATTACKE).to_degrees() + 45.26).abs() < 0.01);
        assert_eq!(art_turn(701, GENERIC_HARDHIT), 0.0);
        assert_eq!(art_turn(127, GENERIC_ATTACKE), 0.0);
    }

    #[test]
    fn the_god_turns_alone_in_one_case_of_four_and_anducar_in_three() {
        use super::{ANDUCAR, ANDUCARS_DEMON, GOD, mage_turns};
        let faces = |creature| (0..4).filter(|&face| mage_turns(creature, || face)).count();
        assert_eq!(faces(GOD), 1);
        assert_eq!(faces(ANDUCAR), 3);
        assert_eq!(faces(ANDUCARS_DEMON), 3);
        assert!(mage_turns(127, || panic!("no roll for another magician")));
    }

    #[test]
    fn the_god_and_anducar_halve_and_his_demon_quarters_their_cast_deadline() {
        use super::{ANDUCAR, ANDUCARS_DEMON, GOD, mage_deadline_divisor};
        assert_eq!(mage_deadline_divisor(GOD), 2.0);
        assert_eq!(mage_deadline_divisor(ANDUCAR), 2.0);
        assert_eq!(mage_deadline_divisor(ANDUCARS_DEMON), 4.0);
        assert_eq!(mage_deadline_divisor(266), 1.0);
    }
}
