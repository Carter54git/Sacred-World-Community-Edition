//! The sets' bonuses (docs/re/sets.md, #1727): what wearing pieces of an item set gives its
//! wearer, as the client's `0x571710` applies them in its switch over the set's number, each
//! bonus from a count of the set's pieces on, its value scaled by the difficulty's factor `D`.
//!
//! [`TABLE`] holds the bonuses that the switch writes into the stats, and [`READERS`] those that
//! other code applies by the counts (the strike, the luck, the death, docs/re/sets.md §4).
//! [`told`] gives the lines of the equipment window's list of the sets (#1670) from the same
//! values that [`stats`] applies (docs/decisions/interface.md, "Set list of what the code
//! applies").

use std::collections::BTreeMap;

use opensacred_data::tables::WeaponArt;

use crate::arts::ArtBonus;
use crate::drops::Difficulty;
use crate::fight::{Effect, ItemValues, KINDS};

/// The kinds of damage and resistance, in the stats' order.
const PHYSICAL: usize = 0;
const FIRE: usize = 1;
const MAGIC: usize = 2;
const POISON: usize = 3;

/// The difficulty's factor `D` that the sets' bonuses take (`0x51CEF0`, `0x55E070`,
/// `0x55E0F0`): 1.0, 1.34, 1.67, 2.0 and 2.34 from bronze to niobium.
pub fn factor(difficulty: Difficulty) -> f32 {
    match difficulty {
        Difficulty::Bronze => 1.0,
        Difficulty::Silver => 1.34,
        Difficulty::Gold => 1.67,
        Difficulty::Platinum => 2.0,
        Difficulty::Niobium => 2.34,
    }
}

/// One of the stats' three arrays of damage multipliers (docs/re/fight.md): the first (`+0x96`),
/// the weapons' second (`+0xA6`) and the spells' (`+0xB6`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Array {
    Damage,
    Weapon,
    Spells,
}

/// What a set's bonus gives, its number `c` scaled by `D`: whole, `⌊c·D⌋` (`0x55E070`), or a
/// float, `c·D` (`0x55E0F0`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Give {
    /// The attribute `a_i` (the stats' `+0x10 + 2i`), `⌊c·D⌋`.
    Attribute(usize, f32),
    /// The skill's bonus, `⌊c·D⌋`, in the first of the stats' slots that holds the skill, none
    /// where none does (`0x5827E0`, `0x5824A0`).
    Skill(u8, f32),
    /// Each of these arts' bonus byte, `⌊c·D⌋` (`0x581F80`), a bonus that would pass 255
    /// refused.
    Arts(&'static [u16], f32),
    /// Every art the wearer holds, `⌊c·D⌋`.
    AllArts(f32),
    /// These arts' bonus byte as [`Give::Arts`] by day, and every art the wearer holds as
    /// [`Give::AllArts`] while its creature's `+0x14` bit `0x2000` is set, the Vampiress's night
    /// form (set 42 at 4, `0x571710`; docs/re/sets.md §3, #2930).
    DayArts(&'static [u16], f32),
    /// A damage multiplier of these kinds in an array, `c·D`.
    Multiplier(Array, &'static [usize], f32),
    /// A kind's resistance factor (`+0xD6…`), `c·D`.
    ResistanceFactor(usize, f32),
    /// A kind's resistance (`+0x66…`), `⌊c·D⌋`.
    Resistance(usize, f32),
    /// The attack speed (`+0x3C`), `⌊c·D⌋`.
    AttackSpeed(f32),
    /// `A`'s and `D`'s multipliers (`+0xE6`, `+0xEA`), `c·D`.
    AttackTimes(f32),
    DefenceTimes(f32),
    /// The spells' regeneration speed (`+0xEE`), `c·D`.
    ArtsSpeed(f32),
    /// The pace (`+0x40`) times `c·D`, truncated (`0x55E0F0(1.15)`).
    PaceTimes(f32),
    /// A bit of the stats' flags `+0x148`, which other code reads (docs/re/sets.md §5).
    Flag(u32),
    /// A bit of the creature's `+0x1FC`.
    CreatureFlag(u32),
    /// The sets 33 to 38's: each kind's most damage the attribute `a0`, its least `⌊a0/2⌋`, and
    /// each resistance `a1`, set in place of what the items gave (`0x575CA3`, `0x575F32`).
    Festive,
    /// Set 24's: the physical least and most each `+⌊a0·⌊c·D⌋/100⌋`.
    StrengthPart(f32),
    /// Set 46's: the four resistance factors by the Resistance skill's (11) curves at the level
    /// `max(1, ⌊level/4⌋)`, over 100, and the pace by its pace's curve, truncated.
    ResistanceCurves,
    /// Set 48's: with a ranged weapon in hand (`0x54A2A0`, weapon kinds 7, 12, 13 or 14;
    /// docs/re/fight.md), `A`'s multiplier by the Ranged Combat skill's (7) curve at the level
    /// `max(1, ⌊level/3⌋)`, over 100, and the attack speed by its speed's curve, truncated.
    RangedCurves,
    /// A [`Give::Flag`] only while the set's three first sockets of one of its pieces each hold
    /// another piece of it (the stats' byte `+0x154 + set` at 7).
    FlagWhenFilled(u32),
    /// A [`Give::AttackSpeed`] only so.
    AttackSpeedWhenFilled(f32),
    /// A [`Give::ArtsSpeed`] only so.
    ArtsSpeedWhenFilled(f32),
}

/// A set's bonus from a count of its worn pieces on (each case tests `count ≥ pieces`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Entry {
    pub set: u8,
    pub pieces: u8,
    pub gives: Give,
}

const fn at(set: u8, pieces: u8, gives: Give) -> Entry {
    Entry { set, pieces, gives }
}

use Array::{Damage, Spells, Weapon};
use Give::{
    AllArts, ArtsSpeed, ArtsSpeedWhenFilled, AttackSpeed, AttackSpeedWhenFilled, AttackTimes,
    Attribute, CreatureFlag, DayArts, DefenceTimes, Festive, Flag, FlagWhenFilled, Multiplier,
    PaceTimes, RangedCurves, Resistance, ResistanceCurves, ResistanceFactor, Skill, StrengthPart,
};

const ALL_KINDS: &[usize] = &[PHYSICAL, FIRE, MAGIC, POISON];

/// The bonuses that `0x571710` writes into the stats, by set and pieces (docs/re/sets.md §3);
/// the switch's text-only rows, and the bonuses that other code applies by the counts, are not
/// here. Set 42's arts at 4 are 1030 to 1037 by day, and every art of its wearer by night
/// ([`Give::DayArts`]).
pub const TABLE: &[Entry] = &[
    at(1, 6, ResistanceFactor(POISON, 0.6)),
    at(2, 3, Attribute(1, 10.0)),
    at(2, 3, Attribute(3, 10.0)),
    at(2, 4, Skill(9, 3.0)),
    at(2, 4, Skill(11, 3.0)),
    at(2, 5, Skill(10, 2.0)),
    at(3, 3, Give::Arts(&[1014, 1015, 1016], 2.0)),
    at(3, 4, Flag(KNOW_ENEMY)),
    at(4, 2, Skill(5, 4.0)),
    at(4, 3, Skill(2, 4.0)),
    at(5, 3, Multiplier(Damage, &[MAGIC], 0.5)),
    at(5, 5, ResistanceFactor(FIRE, 1.0)),
    at(6, 3, Attribute(4, 5.0)),
    at(6, 4, Attribute(3, 5.0)),
    at(6, 5, Attribute(0, 10.0)),
    at(6, 5, Attribute(2, 10.0)),
    at(6, 5, Attribute(3, 10.0)),
    at(6, 8, Give::Arts(&[15, 18, 20, 22], 2.0)),
    at(6, 9, Give::Arts(&[13, 17, 19, 21, 1019], 2.0)),
    at(7, 3, AttackSpeed(20.0)),
    at(7, 5, Skill(25, 3.0)),
    at(7, 5, AttackTimes(0.15)),
    at(8, 3, Attribute(0, 10.0)),
    at(8, 3, Attribute(1, 8.0)),
    at(8, 5, Skill(4, 3.0)),
    at(9, 4, Skill(2, 3.0)),
    at(9, 4, Skill(9, 3.0)),
    at(9, 4, Skill(10, 3.0)),
    at(10, 3, Skill(7, 3.0)),
    at(10, 3, Attribute(2, 10.0)),
    at(10, 5, Give::Arts(&[1004, 1005, 1006, 1007, 1008], 2.0)),
    at(11, 3, Skill(2, 3.0)),
    at(11, 3, Skill(3, 3.0)),
    at(11, 5, Attribute(0, 20.0)),
    at(11, 5, Attribute(1, 10.0)),
    at(12, 2, Skill(14, 3.0)),
    at(12, 4, Skill(19, 2.0)),
    at(12, 4, Attribute(4, 10.0)),
    at(13, 3, Attribute(2, 15.0)),
    at(13, 5, Skill(26, 2.0)),
    at(13, 5, Skill(27, 2.0)),
    at(13, 7, Give::Arts(&[1049, 1050, 1051, 1052, 1053], 2.0)),
    at(14, 3, Attribute(2, 10.0)),
    at(14, 4, Attribute(0, 10.0)),
    at(14, 5, Skill(25, 3.0)),
    at(14, 6, Skill(2, 3.0)),
    at(15, 3, Attribute(1, 10.0)),
    at(15, 3, Attribute(2, 10.0)),
    at(15, 5, Skill(8, 2.0)),
    at(15, 5, Skill(27, 2.0)),
    at(16, 3, Skill(12, 3.0)),
    at(16, 3, Skill(14, 3.0)),
    at(16, 5, ResistanceFactor(PHYSICAL, 0.15)),
    at(17, 2, Skill(2, 4.0)),
    at(17, 2, Skill(4, 4.0)),
    at(17, 4, AttackSpeed(30.0)),
    at(18, 3, Attribute(0, 10.0)),
    at(18, 5, Skill(2, 3.0)),
    at(18, 5, Skill(3, 3.0)),
    at(18, 7, Skill(11, 3.0)),
    at(19, 5, AllArts(2.0)),
    at(20, 3, Skill(9, 3.0)),
    at(20, 3, Skill(11, 3.0)),
    at(20, 7, AttackTimes(0.3)),
    at(20, 7, DefenceTimes(0.3)),
    at(21, 3, Skill(9, 3.0)),
    at(21, 3, Skill(20, 3.0)),
    at(22, 3, Resistance(FIRE, 30.0)),
    at(22, 5, Multiplier(Weapon, &[FIRE], 1.0)),
    at(22, 5, ResistanceFactor(FIRE, 1.0)),
    at(24, 3, Multiplier(Spells, ALL_KINDS, 0.3)),
    at(24, 5, StrengthPart(40.0)),
    at(24, 6, ArtsSpeed(0.2)),
    at(24, 6, Give::Arts(&[13], 10.0)),
    at(25, 3, Multiplier(Spells, ALL_KINDS, 0.2)),
    at(25, 4, ArtsSpeed(0.1)),
    at(25, 4, Give::Arts(&[17], 10.0)),
    at(26, 3, Skill(2, 5.0)),
    at(26, 4, DefenceTimes(0.3)),
    at(26, 5, Multiplier(Damage, &[POISON], 0.4)),
    at(27, 3, Give::Arts(&[1049], 6.0)),
    at(27, 4, Multiplier(Damage, &[FIRE], 0.5)),
    at(27, 6, CreatureFlag(MARKS_FOR_FIRE)),
    at(28, 3, Skill(9, 7.0)),
    at(28, 5, Multiplier(Damage, &[POISON], 0.4)),
    at(29, 2, Skill(7, 8.0)),
    at(29, 4, Multiplier(Damage, &[FIRE], 0.5)),
    at(30, 2, Skill(21, 10.0)),
    at(30, 3, Give::Arts(&[25], 4.0)),
    at(30, 4, Multiplier(Damage, &[MAGIC], 0.25)),
    at(31, 2, Skill(17, 6.0)),
    at(31, 3, Skill(15, 6.0)),
    at(31, 4, Multiplier(Damage, &[FIRE], 0.3)),
    at(31, 5, CreatureFlag(MARKS_FOR_FIRE)),
    at(32, 3, Skill(16, 6.0)),
    at(32, 4, Skill(18, 6.0)),
    at(32, 5, Multiplier(Damage, &[MAGIC], 0.4)),
    at(32, 7, CreatureFlag(SPRING_FLAG)),
    at(33, 3, Festive),
    at(34, 3, Festive),
    at(35, 3, Festive),
    at(36, 3, Festive),
    at(37, 3, Festive),
    at(38, 5, Festive),
    at(39, 2, Skill(14, 5.0)),
    at(39, 4, Attribute(4, 10.0)),
    at(39, 6, Flag(0x2)),
    at(40, 4, Flag(0x2000)),
    at(40, 6, Flag(0x8_0000)),
    at(41, 2, Skill(22, 5.0)),
    at(41, 5, Flag(0x10_0000)),
    at(41, 6, Flag(0x400)),
    at(42, 2, Skill(28, 5.0)),
    at(
        42,
        4,
        Give::DayArts(&[1030, 1031, 1032, 1033, 1034, 1035, 1036, 1037], 3.0),
    ),
    at(42, 5, Flag(0x20_0000)),
    at(42, 6, Flag(0x40_0000)),
    at(43, 2, Skill(2, 5.0)),
    at(43, 5, Flag(0x80_0000)),
    at(43, 6, Flag(KEEPS_BOON)),
    at(44, 2, Skill(5, 5.0)),
    at(44, 3, Flag(0x10_0000)),
    at(44, 5, Flag(0x40)),
    at(45, 2, DefenceTimes(0.3)),
    at(45, 3, Attribute(4, 10.0)),
    at(45, 5, Flag(0x200)),
    at(46, 2, Skill(2, 5.0)),
    at(46, 3, Attribute(0, 10.0)),
    at(46, 4, ResistanceCurves),
    at(46, 5, Flag(0x1)),
    at(47, 2, Skill(26, 5.0)),
    at(47, 3, Attribute(3, 10.0)),
    at(47, 4, AllArts(3.0)),
    at(47, 5, Flag(0x100)),
    at(48, 2, Skill(2, 5.0)),
    at(48, 3, Attribute(2, 10.0)),
    at(48, 6, RangedCurves),
    at(49, 2, Skill(2, 5.0)),
    at(49, 3, Attribute(0, 10.0)),
    at(49, 4, Flag(0x20_0000)),
    at(49, 6, Flag(0x80)),
    at(50, 2, Skill(5, 5.0)),
    at(50, 3, Give::Arts(&[1083, 1084], 2.0)),
    at(50, 6, Flag(0x20_0000)),
    at(51, 2, Skill(2, 5.0)),
    at(51, 3, AttackTimes(0.15)),
    at(51, 4, PaceTimes(1.15)),
    at(51, 6, Flag(FASTER)),
    at(52, 2, Skill(31, 5.0)),
    at(52, 3, Attribute(3, 10.0)),
    at(52, 6, Flag(UNCAGED)),
    at(53, 2, Skill(33, 5.0)),
    at(53, 3, Give::Arts(&[55], 3.0)),
    at(54, 2, Skill(11, 5.0)),
    at(54, 3, Attribute(2, 10.0)),
    at(54, 6, ResistanceFactor(POISON, 0.25)),
    at(55, 2, Skill(2, 3.0)),
    at(55, 3, Skill(25, 5.0)),
    at(55, 4, AttackTimes(0.15)),
    at(55, 6, Attribute(0, 10.0)),
    at(55, 8, Flag(STEADY)),
    at(55, 10, Flag(KEEPS_FORM)),
    at(56, 2, Skill(25, 5.0)),
    at(56, 4, Attribute(3, 10.0)),
    at(56, 6, ResistanceFactor(POISON, 0.25)),
    at(56, 7, Flag(NO_POISON)),
    at(57, 2, Skill(11, 5.0)),
    at(57, 3, DefenceTimes(0.15)),
    at(57, 4, Attribute(1, 10.0)),
    at(58, 2, Skill(32, 5.0)),
    at(58, 3, Skill(25, 5.0)),
    at(58, 4, Attribute(2, 10.0)),
    at(58, 6, Flag(STRIKES_FLEEING)),
    at(59, 2, Skill(14, 5.0)),
    at(59, 3, Flag(0x10_0000)),
    at(59, 4, Attribute(4, 10.0)),
    at(59, 6, Flag(0x8000)),
    at(60, 2, Skill(4, 5.0)),
    at(60, 4, FlagWhenFilled(BINDS)),
    at(61, 2, Skill(5, 5.0)),
    at(61, 4, Flag(0x200_0000)),
    at(61, 4, FlagWhenFilled(FIREBALLS)),
    at(62, 2, Attribute(2, 6.0)),
    at(62, 3, Multiplier(Weapon, &[PHYSICAL], 0.15)),
    at(62, 4, FlagWhenFilled(0x800_0000)),
    at(63, 2, Skill(7, 5.0)),
    at(63, 4, Flag(0x1000_0000)),
    at(63, 4, AttackSpeedWhenFilled(10.0)),
    at(64, 2, Skill(3, 5.0)),
    at(64, 3, Flag(0x20_0000)),
    at(64, 4, Flag(0x80_0000)),
    at(64, 4, FlagWhenFilled(BOLTS)),
    at(65, 2, Skill(14, 5.0)),
    at(65, 3, Flag(0x10_0000)),
    at(65, 4, Multiplier(Spells, ALL_KINDS, 0.15)),
    at(65, 4, ArtsSpeedWhenFilled(0.15)),
];

/// If `set` has a bonus gated on filling sockets 0 to 2 with pieces of the same set ([`FILLED`],
/// `0x571710`: sets 60 to 65), returns `(pieces, required_sockets)` derived directly from
/// [`TABLE`] and [`FILLED`].
pub fn filled_socket_requirement(set: u8) -> Option<(u8, u32)> {
    TABLE.iter().find_map(|entry| {
        (entry.set == set
            && matches!(
                entry.gives,
                FlagWhenFilled(_) | AttackSpeedWhenFilled(_) | ArtsSpeedWhenFilled(_)
            ))
        .then_some((entry.pieces, FILLED.count_ones()))
    })
}

/// The bits of a set's sockets that its filled bonuses ask (`0x571710`'s test of the byte
/// `+0x154 + set` for 7): the sockets 0, 1 and 2 of its pieces holding pieces of it.
pub const FILLED: u8 = 7;

/// The pieces of the sets that a wearer wears (`0x5796A0`'s item loop, `0x5711F0`): by set, the
/// distinct types of its pieces (the list `0xAD4224`), those in the items' sockets among them,
/// and the sets whose pieces' sockets 0, 1 and 2 hold pieces of the set ([`Worn::of_items`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Worn {
    types: BTreeMap<u8, Vec<u32>>,
    filled: Vec<u8>,
}

impl Worn {
    /// The pieces of `pieces`, each an item's type and its set's number (`Weapon.pak +0x23`, 0
    /// for none): the distinct types of each set, as the recomputation lists them once each.
    pub fn of(pieces: impl IntoIterator<Item = (u32, u8)>) -> Self {
        let mut types: BTreeMap<u8, Vec<u32>> = BTreeMap::new();
        for (item, set) in pieces.into_iter().filter(|&(_, set)| set != 0) {
            let of_set = types.entry(set).or_default();
            if !of_set.contains(&item) {
                of_set.push(item);
            }
        }
        Self {
            types,
            filled: Vec::new(),
        }
    }

    /// The pieces of the items `items` worn and held, each an item's type and set (0 for none)
    /// with the types and sets of the items in its sockets, in its sockets' order (`0x5796A0`'s
    /// item loop, docs/re/sets.md §1): the item and each item in its sockets a piece, and a set
    /// filled where the sockets 0, 1 and 2 of its pieces hold pieces of it, of one piece or of
    /// several together (the byte `+0x154 + set` takes the bit `1 << k` of each such socket `k`,
    /// which the sets 60 to 65 test for [`FILLED`]).
    pub fn of_items<S>(items: impl IntoIterator<Item = ((u32, u8), S)>) -> Self
    where
        S: IntoIterator<Item = (u32, u8)>,
    {
        let mut pieces = Vec::new();
        let mut masks: BTreeMap<u8, u8> = BTreeMap::new();
        for ((item, set), sockets) in items {
            pieces.push((item, set));
            for (k, (socketed, of)) in (0..u8::BITS).zip(sockets) {
                pieces.push((socketed, of));
                if set != 0 && of == set {
                    *masks.entry(set).or_default() |= 1 << k;
                }
            }
        }
        let mut worn = Self::of(pieces);
        worn.filled = masks
            .into_iter()
            .filter(|&(_, mask)| mask == FILLED)
            .map(|(set, _)| set)
            .collect();
        worn
    }

    /// Whether a piece of the type `item` is worn, which the list colours (`0x571710`'s text).
    pub fn wears(&self, item: u32) -> bool {
        self.types.values().any(|types| types.contains(&item))
    }

    /// With the set `set` filled: its pieces' sockets 0, 1 and 2 hold pieces of it.
    pub fn filled(mut self, set: u8) -> Self {
        if !self.filled.contains(&set) {
            self.filled.push(set);
        }
        self
    }

    /// How many distinct pieces of the set `set` are worn.
    pub fn count(&self, set: u8) -> u8 {
        self.types
            .get(&set)
            .map_or(0, |types| u8::try_from(types.len()).unwrap_or(u8::MAX))
    }

    /// The sets worn, each with its count, by their numbers.
    pub fn sets(&self) -> impl Iterator<Item = (u8, u8)> + '_ {
        self.types.keys().map(|&set| (set, self.count(set)))
    }

    /// Whether `set`'s worn pieces hold pieces of the same set across sockets 0 to 2 ([`FILLED`]).
    pub fn is_filled(&self, set: u8) -> bool {
        self.filled.contains(&set)
    }

    /// The entries of [`TABLE`] that the counts reach, those of a filled set's sockets only
    /// where it is filled.
    pub fn reached(&self) -> impl Iterator<Item = &'static Entry> + '_ {
        TABLE.iter().filter(move |entry| {
            let filled = matches!(
                entry.gives,
                FlagWhenFilled(_) | AttackSpeedWhenFilled(_) | ArtsSpeedWhenFilled(_)
            );
            self.count(entry.set) >= entry.pieces && (!filled || self.is_filled(entry.set))
        })
    }
}

/// The special bonuses that the wearer's own values, or its level, its skills' curves and what it
/// holds, turn into numbers ([`Give::Festive`], [`Give::StrengthPart`] at its `⌊c·D⌋`,
/// [`Give::ResistanceCurves`], [`Give::RangedCurves`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Special {
    Festive,
    StrengthPart(f32),
    ResistanceCurves,
    RangedCurves,
}

/// A set's bonus valued at the difficulty's factor as the switch values it: a [`Give`] whose
/// number is `⌊c·D⌋` or `c·D`, both [`stats`] and [`told`] taking it from [`valued`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bonus {
    Attribute(usize, f32),
    Skill(u8, u32),
    Arts(&'static [u16], u32),
    AllArts(u32),
    Multiplier(Array, &'static [usize], f32),
    ResistanceFactor(usize, f32),
    Resistance(usize, f32),
    AttackSpeed(f32),
    AttackTimes(f32),
    DefenceTimes(f32),
    ArtsSpeed(f32),
    PaceTimes(f32),
    Flag(u32),
    CreatureFlag(u32),
    Special(Special),
}

/// What the sets worn give the stats, summed over the entries reached, each number scaled by
/// the difficulty's factor as the switch scales it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stats {
    /// The pieces worn, whose counts the readers of the sets test and whose list the equipment
    /// window's set icon shows (#1670).
    pub worn: Worn,
    /// The attributes `a0` to `a5`.
    pub attributes: [f32; 6],
    /// The skills' bonuses, by skill.
    pub skills: Vec<(u8, u32)>,
    /// The sets' art-bonus steps in ascending set order (`0x5711F0` through `0x571710`), kept
    /// separate per set entry so each call to `0x581F80` checks the 255 ceiling on its own.
    pub art_bonuses: Vec<ArtBonus>,
    /// The three arrays of damage multipliers.
    pub damage: [f32; KINDS],
    pub weapon: [f32; KINDS],
    pub spells: [f32; KINDS],
    /// The resistances' factors and the resistances.
    pub resistance_factors: [f32; KINDS],
    pub resistances: [f32; KINDS],
    /// The attack speed, added whole.
    pub attack_speed: f32,
    /// `A`'s and `D`'s multipliers.
    pub attack_times: f32,
    pub defence_times: f32,
    /// The spells' regeneration speed.
    pub arts_speed: f32,
    /// The pace's factor, where a set gives one.
    pub pace_times: Option<f32>,
    /// The bits of the stats' flags `+0x148` and of the creature's `+0x1FC`.
    pub flags: u32,
    pub creature_flags: u32,
    pub specials: Vec<Special>,
    /// Attribute bonuses (`a0` Strength, `a1` Constitution) added by worn sets strictly before
    /// sets 33–38 (`Special::Festive`, `0x575CA3`, `0x575F32`), read before `0x57B09B` adds
    /// items' 815–820.
    pub festive_attributes: [f32; 2],
    /// Strength bonus (`a0`) added by worn sets strictly before set 24 (`Special::StrengthPart`,
    /// `0x574B61`), read before `0x57B09B` adds items' 815.
    pub strength_part_attribute: f32,
    /// The factor of a strike's whole damage, `D`, where a bit of [`WHOLE_DAMAGE`] is set (the
    /// strike's resolution `0x56B130`, at `0x56D0C9`; the maintainer's decision keeps it, #1727).
    pub whole_damage: Option<f32>,
    /// The survival bonus's part of the whole set 28, `10·D`, which its readers add to the
    /// fight's share of the curve (docs/re/sets.md §4, M12; #1761).
    pub survival: f32,
    /// The difficulty's factor `D` of these values, which the readers of the counts take
    /// ([`Self::luck`], [`Self::rising`], [`Self::experience`]).
    pub factor: f32,
    /// The kinds whose dominance bonus the wearer's items reach ([`dominance`]), each adding
    /// [`DOMINANCE`] to its resistance's factor.
    pub dominance: [bool; KINDS],
}

/// What the dominance bonus adds to a kind's resistance factor, not times the difficulty's `D`
/// (`0x5711F0`, the float at `0x8907E8`).
pub const DOMINANCE: f32 = 0.15;
/// The items of one kind above which its dominance holds: the physical above 7, the fire, the
/// magic and the poison above 5 (`0x5711F0`).
const DOMINATES: [u8; KINDS] = [7, 5, 5, 5];

/// The kind of `values` that is not 0 and strictly above the three others, if one is (a tie
/// gives none).
fn dominant(values: [f32; KINDS]) -> Option<usize> {
    (0..KINDS).find(|&kind| {
        values[kind] != 0.0
            && (0..KINDS)
                .filter(|&other| other != kind)
                .all(|other| values[kind] > values[other])
    })
}

/// The kinds whose dominance bonus a player's worn items `items` reach (`0x5796A0`'s item loop,
/// `0x57A1A7`–`0x57A2C3`; `0x5711F0`): each item, not the items in its sockets, adds 1 to the
/// count of the kind whose most damage is not 0 and strictly above the three others', and 1
/// again to that of its resistances; a count above [`DOMINATES`] reaches its kind's.
pub fn dominance<'a>(items: impl IntoIterator<Item = &'a ItemValues>) -> [bool; KINDS] {
    let mut counts = [0_u8; KINDS];
    for item in items {
        let most = item.damage.map(|[_, most]| most);
        for kind in [dominant(most), dominant(item.resistance)]
            .into_iter()
            .flatten()
        {
            counts[kind] = counts[kind].saturating_add(1);
        }
    }
    std::array::from_fn(|kind| counts[kind] > DOMINATES[kind])
}

/// The flags of `+0x148` under which a strike's whole damage is times the difficulty's factor:
/// the last bonuses of the sets 39, 41, 44, 45, 47 and 49.
pub const WHOLE_DAMAGE: u32 = 0x7C2;
/// The stats' flag `+0x148` bit `0x1` (set 46): the bearer's teleport at a creature sends that
/// creature along the line from him instead (`0x52278F`; docs/re/sets.md, "Set 46's teleport").
pub const SENDS_AWAY: u32 = 0x1;

/// Whether the teleport of a bearer of [`SENDS_AWAY`] sends a creature of a big type or not
/// (`big`), of the rank `rank`, away (`0x52278F`): neither big, nor a boss, nor a champion.
pub fn sends_away(big: bool, rank: crate::fight::Rank) -> bool {
    !big && !matches!(
        rank,
        crate::fight::Rank::Boss | crate::fight::Rank::Champion
    )
}
/// The bits of [`WHOLE_DAMAGE`] in the order in which the handler of a blow's number seeks the
/// one that colours its second number (`0x5321AD`–`0x532571`; docs/re/sets.md, "The damage's two
/// numbers").
pub const SPLIT_BITS: [u32; 6] = [0x2, 0x40, 0x80, 0x100, 0x200, 0x400];
/// The least damage whose number such a bit splits (`0x5321AD`).
pub const SPLIT_FROM: u32 = 10;
/// The textures of the overlay that a split lights its struck creature with, by the bits of
/// [`SPLIT_BITS`]: the states 16, 17, 18, 21, 20 and 19, in each its model drawn again as the stone
/// skin's glow (`0x44AC76`, `0x44AC42`, `0x44AC0E`, `0x44ABDA`, `0x44ABA6`, `0x44AB72`;
/// docs/re/sets.md, "The damage's two numbers").
pub const SPLIT_SKINS: [&str; 6] = [
    "FX_MULTITEXBASE02",
    "FX_MULTITEXBASE03",
    "FX_MULTITEXBASE06",
    "FX_NOISE",
    "FX_MULTITEXGLOW02",
    "FX_MULTITEXGLOW01",
];
/// The seconds of a split's overlay, its timer `+0x68`, which the handler sets only where the
/// struck creature's overlay state is 0 (`0x5321AD`–`0x532571`).
pub const SPLIT_SKIN_SECONDS: f32 = 0.3;

/// The two numbers of a blow's damage `damage` from an attacker of the stats' flags `flags`:
/// `⌊9x/10⌋` and `⌊x/10⌋`, and the index in [`SPLIT_BITS`] of the first bit it holds; none below
/// [`SPLIT_FROM`] or without one, its number then the damage alone (`0x5321AD`–`0x532571`).
pub fn split_number(flags: u32, damage: u32) -> Option<([u32; 2], usize)> {
    if damage < SPLIT_FROM {
        return None;
    }
    let bit = SPLIT_BITS.iter().position(|&bit| flags & bit != 0)?;
    Some(([damage * 9 / 10, damage / 10], bit))
}
/// The stats' flag `+0x148` bit `0x200000` (sets 42, 49, 50 and 64), by which the strike grows the
/// stun's value (M18, `0x56D4D6`; [`Stats::stun`]).
pub const STUNS: u32 = 0x20_0000;
/// The stats' flag `+0x148` bit `0x80000000` (set 3 at 4 pieces, `UI_KNOW_ENEMY`), by which the
/// label of the hostile creature that the cursor picks tells its values while Alt is held
/// (`0x627180` at `0x62737F` and `0x6279E8`; [`Stats::knows_enemies`]).
pub const KNOW_ENEMY: u32 = 0x8000_0000;
/// Set 23's pieces, the dragon's six statues, which count carried as well as worn (`0x57AD5B`:
/// the types 5101 to 5106 searched in the hero's inventory, each once).
pub const CARRIED: [u32; 6] = [5101, 5102, 5103, 5104, 5105, 5106];
/// The stats' flag `+0x148` bit `0x100000` (sets 41, 44, 59 and 65), by which the magic defence
/// grows (M17, `0x5618A1`; [`Stats::magic_defence`]).
pub const WARDS: u32 = 0x10_0000;
/// The stats' flag `+0x148` bit `0x10000` (set 51 at 6), by which its wearer's stored speeds
/// reach 260 in place of 220 (`0x57D14E`–`0x57D1AD`; [`Stats::faster`],
/// `crate::fight::bounded`).
pub const FASTER: u32 = 0x1_0000;
/// The stats' flag `+0x148` bit `0x80000` (set 40 at 6), by which its wearer's most health is
/// [`crate::fight::SET_HEALTH`] per cent of it, on every difficulty (`0x565B51`;
/// [`Stats::healthier`]).
pub const HEALTHIER: u32 = 0x8_0000;
/// The stats' flag `+0x148` bit `0x800000` (set 43 at 5, set 64 at 4), by which its wearer's
/// kills earn more ([`kill_share`], `0x57DC05`–`0x57DC5E`; [`Stats::kill_share`]).
pub const EXPERIENCED: u32 = 0x80_0000;
/// The share of a kill's base experience that [`EXPERIENCED`] adds for each unit of the
/// difficulty's factor (the float at `0x8912E4`).
const KILL_SHARE: f32 = 0.06;
/// The stats' flag `+0x148` bit `0x8000000` (set 62 at 4 with its sockets filled), by which its
/// wearer's strikes cut their defender's physical resistance ([`physical_cut`], `0x56C825`;
/// [`Stats::physical_cut`]).
pub const CUTS_PHYSICAL: u32 = 0x800_0000;
/// The share of the defender's physical resistance that [`CUTS_PHYSICAL`] cuts for each unit of
/// the difficulty's factor (the float at `0x890E94`).
const CUT_SHARE: f32 = 0.4;

/// The share of a kill's base experience that [`EXPERIENCED`] adds on the difficulty's factor
/// `d`: `0.06·d` (`0x57DC05`–`0x57DC5E`).
pub fn kill_share(d: f32) -> f32 {
    KILL_SHARE * d
}

/// The factor of a struck defender's physical resistance under [`CUTS_PHYSICAL`] on the
/// difficulty's factor `d`: `max(0, 1 − 0.4·d)` (`0x56C825`–`0x56C89A`).
pub fn physical_cut(d: f32) -> f64 {
    (1.0 - f64::from(CUT_SHARE) * f64::from(d)).max(0.0)
}

/// The stats' flag `+0x148` bit `0x4000` (set 58 at 6, `UI_SET_FLUCHT`), by which a creature that
/// would flee its wearer wounded is struck down instead where its level allows (`0x4E1052`;
/// [`Stats::strikes_fleeing`], `crate::minds::struck_down`).
pub const STRIKES_FLEEING: u32 = 0x4000;

/// The stats' flag `+0x148` bit `0x2` (set 39 at 6), by which the weather snows at 100 as it
/// comes, again at each change of sector while it holds, and stops as it goes (`0x57D362`,
/// `0x5FCB70`; [`Stats::snows`], #2911).
pub const SNOWS: u32 = 0x2;
/// The stats' flag `+0x148` bit `0x1000000` (set 60 at 4 with its sockets filled,
/// `UI_SET_ROOTEN`), by which its wearer's attack may cage a ranged fighter or a mage
/// (`0x4E0713`; [`Stats::binds`], `crate::minds::binds`), and its own plant cage takes a level of
/// its own (`0x526367`; [`Stats::own_cage_level`]).
pub const BINDS: u32 = 0x100_0000;
/// The stats' flag `+0x148` bit `0x10000000` (set 63 at 4, `UI_SET_DURCHBOHREN`), by which its
/// wearer's arrows pass through what they hit (`0x5BBD87`; [`Stats::pierces`],
/// `crate::arrows::passes`).
pub const PIERCES: u32 = 0x1000_0000;
/// The creature's flag `+0x1FC` bit 4 (sets 27 at 6 and 31 at 5), by which the creatures its
/// wearer's strikes reach take the effect 38, which the Daemon's breath's fires spare
/// (`0x56E0A4`; `crate::fight::spared_by_fire`, #3438).
pub const MARKS_FOR_FIRE: u32 = 0x4;
/// The creature's flag `+0x1FC` bit 8 (set 32 at 7), by which its Mage keeps the mana's spring
/// going for as long as he wears the set ([`keeps_spring`]; docs/re/sets.md, "Set 32's spring",
/// #3634).
pub const SPRING_FLAG: u32 = 0x8;
/// The Mage's type, the one whose spring set 32 keeps (`0x57AF1E`).
const MAGE: u32 = 3;
/// The spring's spell, by which set 32's effects are keyed, so that its cast is refused while
/// they hold (`0x51D840`, `0x582B00`).
pub const SPRING: u32 = 31;
/// Set 32's marker of the spring it keeps, an effect 40 keyed by [`SPRING`], which adds nothing
/// to the stats (`0x582D50(40, …, 31)` at `0x57AF53`).
pub const SPRING_MARK: u32 = 40;
/// The seconds at which the marker's taker holds it (`0x587378`) and holds the first effect 11,
/// the spring's (`0x58736A`, `0x57AF9B`), at every second while the set is whole.
pub const SPRING_MARK_HELD: f32 = 1.0;
pub const SPRING_HELD: f32 = 10.0;

/// Whether a creature of type `creature`, whose items' sets give it the creature's flags `flags`,
/// keeps the mana's spring going: a Mage of [`SPRING_FLAG`] (`0x57AF1E`; **seen**: the seventh
/// piece put on gave the spring with no cast, which held 170 s, #3634).
pub fn keeps_spring(creature: u32, flags: u32) -> bool {
    creature == MAGE && flags & SPRING_FLAG != 0
}
/// The stats' flag `+0x148` bit `0x20000` (set 43 at 6), by which a Gladiator keeps his 1015's
/// bonus to `A`'s and `D`'s multipliers for as long as he wears the set, whether he makes the
/// art or not ([`keeps_boon`]; docs/re/sets.md, "Set 43's 1015").
pub const KEEPS_BOON: u32 = 0x2_0000;
/// The Gladiator's type, the one whose 1015 set 43 keeps (`0x57B010`).
const GLADIATOR: u32 = 2;
/// The art whose bonus set 43 keeps, by which the effect 40 that keeps it is keyed
/// (`0x582D50(40, 0, 0, 1.5, 1015, …)` at `0x57B025`; `crate::fight::effects::KEPT`).
pub const KEPT_ART: u32 = 1015;
/// The most level of [`KEPT_ART`] that the kept boon takes (`0x57C481`–`0x57C522`).
const KEPT_LEVEL_MOST: u32 = 100;
/// The seconds at which the effects' taker holds the kept boon's effect at every second while
/// the set is worn (`0x587378`).
pub const KEPT_HELD: f32 = 1.0;

/// Whether a creature of type `creature`, whose items' sets give its stats the flags `flags`,
/// keeps its [`KEPT_ART`]'s bonus: a Gladiator of [`KEEPS_BOON`] (`0x57B010`–`0x57B085`).
pub fn keeps_boon(creature: u32, flags: u32) -> bool {
    creature == GLADIATOR && flags & KEEPS_BOON != 0
}

/// The kept boon's value, which the recomputation adds to `A`'s and `D`'s multipliers: the art
/// `record`'s factor `L·[+0x54] + [+0x50]` at the wearer's level of it `level`, held from 1 to
/// [`KEPT_LEVEL_MOST`], 1 where it has not learnt it (`0x57C481`–`0x57C522`, `0x580A10`).
pub fn kept_boon(record: &WeaponArt, level: Option<u32>) -> f32 {
    crate::arts::factor(record, level.unwrap_or(1).clamp(1, KEPT_LEVEL_MOST))
}
/// The stats' flag `+0x148` bit `0x10` (set 56 at 7), by which the effects' adder refuses its
/// wearer an effect 30, a poison, but a cure (`0x582DA6` in `0x582D50`; docs/re/sets.md §5;
/// [`Stats::refuses_poison`]).
pub const NO_POISON: u32 = 0x10;
/// The stats' flag `+0x148` (the creature's `+0x4F0`) bit `0x1000` (set 55 at 8), by which its
/// wearer refuses a knock-back in two cases of three (`0x55D260`'s query `0x50`;
/// docs/re/sets.md §5, #3437).
pub const STEADY: u32 = 0x1000;
/// The divisor of `rand() % 3 != 0` in `0x55D260`'s query `0x50` for [`STEADY`].
const KNOCK_FACES: u32 = 3;

/// The whole per cent of knock-backs that [`STEADY`] refuses (`2 * 100 / 3 = 66`, `0x571710`'s
/// `66% {K:NOSTUNN}`).
const fn steady_chance() -> u32 {
    (KNOCK_FACES - 1) * 100 / KNOCK_FACES
}
/// The stats' flag `+0x148` bit `0x400000` (set 42 at 6), by which the Vampiress's night form
/// 1022 lasts [`night_times`] as long (`0x5128D6`; [`Stats::night_form_times`], #3136).
pub const LONGER_NIGHT: u32 = 0x40_0000;
/// The stats' flag `+0x148` (the creature's `+0x4F0`) bit `0x8000` (set 59 at 6,
/// `UI_SET_FLIEGEN`), by which the Daemon's 1094 lasts [`flight_times`] as long (`0x519A5E`;
/// [`Stats::flight_times`], #3136).
pub const LONGER_FLIGHT: u32 = 0x8000;

/// How many times as long set 42 makes the Vampiress's night form last on the difficulty's
/// factor `d`: `1.4·d` (`0x5128D6`, the float 1.4 at `0x8910AC`), where the original's tooltip
/// and the set's line tell `1 + 0.4·d` (`0x58DE2B`; docs/decisions/arts.md, "Vampiress's form's
/// time with set 42 told as applied").
pub fn night_times(d: f32) -> f32 {
    1.4 * d
}

/// How many times as long set 59 makes the Daemon's 1094 last on the difficulty's factor `d`:
/// `1 + 0.4·d` (`0x519A5E`).
pub fn flight_times(d: f32) -> f32 {
    0.4_f32.mul_add(d, 1.0)
}

/// The stats' flag `+0x148` bit `0x4000000` (set 61 at 4, its sockets filled), by which a blow
/// that its struck one lives through makes a fireball at it in [`Stats::blows_chance`] of 100
/// (`0x53533D`–`0x535555`; docs/re/sets.md, "The blows' fireball and bolts";
/// [`Stats::fireball_on_blow`]).
pub const FIREBALLS: u32 = 0x400_0000;
/// The stats' flag `+0x148` bit `0x20000000` (set 64 at 4, its sockets filled), by which a blow
/// that its struck one lives through makes the Daemon's 1103's bolts from the bearer's right hand
/// in [`Stats::blows_chance`] of 100 (`0x535560`–`0x535883`; docs/re/sets.md, "The blows'
/// fireball and bolts"; [`Stats::bolts_on_blow`]), fanned at the struck one where the original's
/// stay at the hand (docs/decisions/arts.md, "Set 64's bolts fly at the struck creature").
pub const BOLTS: u32 = 0x2000_0000;
/// The Daemon's art whose record gives set 64's bolts their count on each side
/// (`0x5537B0` at `0x535560`; `crate::arts::daemon_ratio`).
pub const BOLTS_ART: u16 = 1103;
/// The per cent of the blows by which sets 61 and 64 act, times `D` (`0x890948`).
const BLOWS_SHARE: f32 = 15.0;

/// The level of the fireball or the bolts that a blow at a struck one of the level `level` makes
/// (`0x53533D`, `0x535560`): `max(1, ⌊level/3⌋)`.
pub fn blows_level(level: u32) -> u32 {
    (level / 3).max(1)
}

/// The stats' flag `+0x148` bit `0x40000000` (set 55 at 10), by which the Daemon is kept in her
/// form [`KEPT_FORM`] while she holds no other (`0x563C29`; docs/re/sets.md, "Set 55's form";
/// [`Stats::keeps_form`]).
pub const KEEPS_FORM: u32 = 0x4000_0000;
/// The form that set 55 keeps its wearer in (`0x563C29`).
pub const KEPT_FORM: u16 = 1097;
/// The seconds of the kept form's effects and of its look (`0x563C29`).
pub const KEPT_FORM_HELD: f32 = 1_000_000.0;
/// The mark, in its level, of the kept form's effect keyed by [`KEPT_FORM`], by which a piece
/// taken off finds the set's form and leaves a cast one (`0x57C237`).
pub const KEPT_FORM_MARK: u16 = 0x1234;

/// The effects of the form that set 55 keeps, of its `record` at the level `level`
/// (`0x563C29`–`0x563E95`): the form's own ([`crate::arts::form`]) but the effect 60, its effects
/// 3 and 1 keyed by [`crate::arts::DAEMON_FORM`] as the form's are and its effect 7 marked by
/// [`KEPT_FORM_MARK`], each for [`KEPT_FORM_HELD`]; none for a record of another form.
pub fn kept_form(record: &WeaponArt, level: u32) -> Vec<(Effect, f32)> {
    if record.id != KEPT_FORM {
        return Vec::new();
    }
    let Some(boon) = crate::arts::form(record, level) else {
        return Vec::new();
    };
    boon.effects
        .into_iter()
        .filter_map(|(effect, _)| {
            let kept = match effect.id {
                1 | 3 => effect,
                7 => Effect {
                    level: KEPT_FORM_MARK,
                    ..effect
                },
                _ => return None,
            };
            Some((kept, KEPT_FORM_HELD))
        })
        .collect()
}

/// Whether `effect` is the marked one of the form that set 55 keeps ([`kept_form`], `0x57C237`).
pub fn kept_form_mark(effect: &Effect) -> bool {
    effect.art == u32::from(KEPT_FORM) && effect.level == KEPT_FORM_MARK
}

/// The stats' flag `+0x148` (the creature's `+0x4F0`) bit `0x800` (set 52 at 6), by which a
/// creature's hold ordered at its wearer, the stone or the plant cage, is turned one cast in three
/// (`0x55D260`'s query `0x4F`, [`crate::casts::turned_hold`], #3437).
pub const UNCAGED: u32 = 0x800;

/// The magic defence's terms while the flag [`WARDS`] holds, each `c·D` where its set reaches
/// its count, added in turn (M17, `0x561897`–`0x561A68`).
const WARD_TERMS: [(u8, u8, f32); 4] = [(41, 5, 15.0), (44, 3, 10.0), (59, 3, 15.0), (65, 3, 10.0)];

/// The term by which a set of the flag [`WARDS`] grows the magic defence, times `D` (M17): its
/// own of [`WARD_TERMS`], 0 for a set of none.
fn ward_term(set: u8) -> f32 {
    WARD_TERMS
        .iter()
        .find(|&&(of, ..)| of == set)
        .map_or(0.0, |&(.., c)| c)
}

/// The term by which a set of the flag [`STUNS`] grows the stun's value, times `D` (M18): set 64's
/// 0.9, sets 49's and 50's 0.15, any other's 0.05.
fn stun_term(set: u8) -> f32 {
    match set {
        64 => 0.9,
        49 | 50 => 0.15,
        _ => 0.05,
    }
}

/// The single set whose [`STUNS`] term [`Stats::stun`] applies for `worn` (`64` at 3+ wins over
/// `49` at 4+, `50` at 6+ and `42` at 5+), or `None` if no worn set sets [`STUNS`].
fn winning_stun_set(worn: &Worn) -> Option<u8> {
    [(64, 3), (49, 4), (50, 6), (42, 5)]
        .into_iter()
        .find(|&(set, need)| worn.count(set) >= need)
        .map(|(set, _)| set)
}

/// A bonus that other code applies by the counts of the sets worn (docs/re/sets.md §4), its
/// number `c` scaled by `D`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reader {
    /// The luck `ℓ` becomes `⌊ℓ·(1 + c·D) + 0.5⌋`, each set in turn (M2, `0x564A60`).
    Luck(f32),
    /// The undead's rising chance `p` becomes `⌊p·(100 − 100c·D)·0.01⌋`, at least 0, each set in
    /// turn (M5, `0x532C6F`, `0x532CD6`).
    Exorcism(f32),
    /// A kill's experience times `1 + c·D`, after the levels' weighing (M6, `0x57DDE3`).
    Experience(f32),
    /// The survival bonus's part `c·D` (M12).
    Survival(f32),
    /// Shift with a left click on a backpack's item turns it into its worth in gold (the query
    /// `0x51`, `0x55DE75`; M19; docs/re/inventory.md, §3).
    IntoGold,
    /// The hero's strike at a creature of the `Creature.pak` class `class` (its byte `+4`: 5 the
    /// undead, 10 the dragons, 9 the demons; `0x426A80`, `0x426B70`, `0x426B20`) lets these kinds'
    /// damages through its resistances times `1 + c·D` (M1, `0x56CA85`…).
    Against(u8, &'static [usize], f32),
    /// A drop's call of no type makes a potion in one case of ten (M7, `0x559CA9`;
    /// `drops::Kill::potions`); no text of the original's list tells it, and the list tells it in
    /// the words that the converter adds ([`Told::Potions`], #1823).
    Potions,
    /// The hero's sight on the maps' lens grows by `c·D` world units, once a group of its
    /// readers, the first that holds (M13, `0x6CE9B0`, `0x6CEA26`; docs/re/maps.md).
    Sight(f32, u8),
    /// The struck hero's defence `D` (its attack record's `+0x54`) times `1 + c·D` against an
    /// attacker that holds a ranged weapon or shoots (M11, `0x56B6D1`).
    RangedDefence(f32),
    /// The hero's critical hit's value (the effect 859) grows by `c·D`, each in turn (M3,
    /// `0x56E8CC`…; `fight::critical`).
    Critical(f32),
    /// The wounds' damage's value (the effect 867, a per cent) grows by `c·D` (M10, `0x56E178`,
    /// `0x56E1F4`; `fight::wounded`).
    Wounds(f32),
    /// The struck hero's effect 866's value grows by `c·D` (M4, `0x56D83F`;
    /// `fight::gold_for_health`).
    GoldForHealth(f32),
    /// The effect 856's value of a hit grows by `c·D` (M14, `0x56F68F`; `fight::gold_pile`).
    GoldPile(f32),
    /// The hero's effect 842's value grows by `c·D` while it is the local player (M21,
    /// `0x570721`–`0x57076A`; `fight::painkiller`).
    Painkiller(f32),
    /// The Dark Elf goes unseen by the creatures while it stands, walks or runs out of a fight
    /// (M9, the query `0x54A6D0`), and is drawn then in the water form's look, the one effect of
    /// the effect 63 that the update `0x5396DB` gives it (docs/re/sets.md, "The effect 63"; the
    /// game's `skins`).
    Unseen,
    /// The wearer's steps leave small fires (M8, the creature's `+0x1FC` bit 1, `0x63918C`;
    /// [`Stats::fiery_steps`]), which no text of the original's list tells.
    FierySteps,
    /// A flyer that swoops at the wearer is set down after its pass's strike in `⌊c·D⌋` rolls of
    /// `R(0, 100)`, where the wearer's items give no effect 855 (M16, `0x4E263D`; docs/re/sets.md;
    /// [`Stats::terror_faces`], `crate::minds::pass_terror`, #3597).
    Terror(f32),
    /// The killer's effect 863, the exorcism, grows by `c·D` at an undead's death (M20,
    /// `0x532D77`, `0x532D9F`; `undead::exorcised`): set 61's flag `0x2000000` first, then set 54.
    Exorcist(f32),
    /// A struck creature that lives on is wounded (the effect 23) where `R(0, 100)` comes at most
    /// to `⌊c·D⌋`, one roll for each `c` reached (M15, `0x535183`, `0x535261`;
    /// `fight::open_wound`).
    OpenWounds(f32),
}

/// The `Creature.pak` classes that the strike's readers test (M1).
pub const UNDEAD: u8 = 5;
pub const DEMONS: u8 = 9;
pub const DRAGONS: u8 = 10;

/// A reader of a set's count, from a count of its pieces on (each tests `count ≥ pieces`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Read {
    pub set: u8,
    pub pieces: u8,
    pub reads: Reader,
}

const fn read(set: u8, pieces: u8, reads: Reader) -> Read {
    Read { set, pieces, reads }
}

/// The readers of the counts that the game follows, each kind in the order its code reads them
/// (docs/re/sets.md §4); set 21's luck asks six of its five pieces and set 18's exorcism eight of
/// its seven, so that neither ever holds.
pub const READERS: &[Read] = &[
    read(1, 2, Reader::Against(UNDEAD, &[FIRE], 0.6)),
    read(1, 5, Reader::Against(UNDEAD, ALL_KINDS, 0.3)),
    read(5, 5, Reader::Against(DRAGONS, ALL_KINDS, 0.3)),
    read(54, 5, Reader::Against(UNDEAD, &[POISON], 0.5)),
    read(58, 5, Reader::Against(DEMONS, ALL_KINDS, 0.5)),
    read(3, 8, Reader::Luck(0.2)),
    read(9, 7, Reader::Luck(0.2)),
    read(21, 6, Reader::Luck(0.2)),
    read(53, 7, Reader::Luck(0.2)),
    read(1, 6, Reader::Exorcism(0.3)),
    read(18, 8, Reader::Exorcism(0.3)),
    read(19, 5, Reader::Experience(0.1)),
    read(22, 5, Reader::Potions),
    read(28, 4, Reader::RangedDefence(0.5)),
    read(4, 4, Reader::Critical(5.0)),
    read(44, 4, Reader::Critical(9.0)),
    read(50, 4, Reader::Critical(15.0)),
    read(56, 5, Reader::Critical(9.0)),
    read(61, 3, Reader::Critical(6.0)),
    read(63, 3, Reader::Critical(6.0)),
    read(7, 7, Reader::Critical(10.0)),
    read(20, 4, Reader::Critical(10.0)),
    read(27, 5, Reader::Critical(5.0)),
    read(29, 5, Reader::Critical(6.0)),
    read(26, 6, Reader::Wounds(0.1)),
    read(62, 4, Reader::Wounds(0.2)),
    read(16, 6, Reader::GoldForHealth(30.0)),
    read(30, 5, Reader::GoldPile(10.0)),
    read(19, 2, Reader::Painkiller(3.0)),
    read(26, 7, Reader::Unseen),
    read(41, 4, Reader::Terror(20.0)),
    read(23, 6, Reader::FierySteps),
    read(61, 4, Reader::Exorcist(0.15)),
    read(54, 7, Reader::Exorcist(0.3)),
    read(31, 5, Reader::OpenWounds(10.0)),
    read(60, 3, Reader::OpenWounds(10.0)),
    read(40, 2, Reader::OpenWounds(6.0)),
    read(48, 4, Reader::OpenWounds(6.0)),
    read(29, 3, Reader::Sight(50.0, 0)),
    read(52, 4, Reader::Sight(100.0, 1)),
    read(57, 6, Reader::Sight(100.0, 1)),
    read(28, 6, Reader::Survival(10.0)),
    read(53, 7, Reader::IntoGold),
];

impl Worn {
    /// The readers of [`READERS`] that the counts reach.
    pub fn reads(&self) -> impl Iterator<Item = &'static Read> + '_ {
        READERS
            .iter()
            .filter(move |read| self.count(read.set) >= read.pieces)
    }
}

/// Whether the wearer of `worn` answers the query `0x51` ([`Reader::IntoGold`]).
pub fn into_gold(worn: &Worn) -> bool {
    worn.reads().any(|read| read.reads == Reader::IntoGold)
}

impl Stats {
    /// The luck `luck` of the wearer, raised by its sets in turn ([`Reader::Luck`]).
    pub fn luck(&self, luck: f32) -> f32 {
        let d = self.factor;
        self.worn.reads().fold(luck, |luck, read| match read.reads {
            Reader::Luck(c) => (luck * (1.0 + c * d) + 0.5).floor(),
            _ => luck,
        })
    }

    /// The undead's rising chance `chance` in per cent where the wearer kills, cut by its sets in
    /// turn ([`Reader::Exorcism`]).
    pub fn rising(&self, chance: u32) -> u32 {
        let d = f64::from(self.factor);
        self.worn
            .reads()
            .fold(chance, |chance, read| match read.reads {
                Reader::Exorcism(c) => {
                    let cut = f64::from(chance) * (100.0 - 100.0 * f64::from(c) * d) * 0.01;
                    u32::try_from(whole_of(cut)).unwrap_or(0)
                }
                _ => chance,
            })
    }

    /// The factors of each kind's damage let through the resistances of a creature of the class
    /// `class` that the wearer strikes ([`Reader::Against`]), 1 where none.
    pub fn against(&self, class: u8) -> [f32; KINDS] {
        let mut times = [1.0; KINDS];
        for read in self.worn.reads() {
            if let Reader::Against(of, kinds, c) = read.reads
                && of == class
            {
                for &kind in kinds {
                    times[kind] *= 1.0 + c * self.factor;
                }
            }
        }
        times
    }

    /// The world units that the wearer's sight on the maps' lens grows by ([`Reader::Sight`]),
    /// each group's first reader that holds.
    pub fn sight(&self) -> f32 {
        let mut groups: Vec<u8> = Vec::new();
        let mut sight = 0.0;
        for read in self.worn.reads() {
            if let Reader::Sight(c, group) = read.reads
                && !groups.contains(&group)
            {
                groups.push(group);
                sight += c * self.factor;
            }
        }
        sight
    }

    /// The factor of the wearer's defence against a ranged attacker ([`Reader::RangedDefence`]),
    /// 1 where none.
    pub fn ranged_defence(&self) -> f32 {
        self.worn.reads().fold(1.0, |times, read| match read.reads {
            Reader::RangedDefence(c) => times * (1.0 + c * self.factor),
            _ => times,
        })
    }

    /// The critical hit's value `value` of the wearer's items, grown by its sets' terms in turn,
    /// each stored as a float ([`Reader::Critical`]).
    pub fn critical(&self, value: f32) -> f32 {
        self.worn
            .reads()
            .fold(value, |value, read| match read.reads {
                Reader::Critical(c) => value + c * self.factor,
                _ => value,
            })
    }

    /// The wounds' value `value` of the wearer's items, grown by its sets' terms
    /// ([`Reader::Wounds`]).
    pub fn wounds(&self, value: f32) -> f32 {
        self.worn
            .reads()
            .fold(value, |value, read| match read.reads {
                Reader::Wounds(c) => value + c * self.factor,
                _ => value,
            })
    }

    /// The effect 866's value `value` of the wearer's items, grown by its sets
    /// ([`Reader::GoldForHealth`]).
    pub fn gold_for_health(&self, value: f32) -> f32 {
        self.worn
            .reads()
            .fold(value, |value, read| match read.reads {
                Reader::GoldForHealth(c) => value + c * self.factor,
                _ => value,
            })
    }

    /// Whether the wearer's steps leave small fires: six pieces of set 23 ([`Reader::FierySteps`]).
    pub fn fiery_steps(&self) -> bool {
        self.worn
            .reads()
            .any(|read| matches!(read.reads, Reader::FierySteps))
    }

    /// Whether the wearer's flag [`KNOW_ENEMY`] holds, by which a foe's label tells its values.
    pub fn knows_enemies(&self) -> bool {
        self.flags & KNOW_ENEMY != 0
    }

    /// Whether the wearer's flag [`PIERCES`] holds, by which its arrows pass through what they
    /// hit.
    pub fn pierces(&self) -> bool {
        self.flags & PIERCES != 0
    }

    /// Whether the wearer's flag [`STRIKES_FLEEING`] holds, by which a creature that would flee
    /// it may be struck down instead.
    pub fn strikes_fleeing(&self) -> bool {
        self.flags & STRIKES_FLEEING != 0
    }

    /// Whether the wearer refuses `poison`, an effect 30: its flag [`NO_POISON`], unless the
    /// poison's whole value and its value are both 0, a cure.
    pub fn refuses_poison(&self, poison: &crate::fight::Poison) -> bool {
        self.flags & NO_POISON != 0 && (poison.whole != 0 || poison.value != 0.0)
    }

    /// Whether the wearer refuses a knock-back of the roll `roll` (`rand()`): its flag [`STEADY`]
    /// and the roll's rest of [`KNOCK_FACES`] not 0.
    pub fn refuses_knock(&self, roll: u32) -> bool {
        self.flags & STEADY != 0 && !roll.is_multiple_of(KNOCK_FACES)
    }

    /// Whether the wearer's strikes mark their creatures for the breath's fires to spare: its
    /// creature's flag [`MARKS_FOR_FIRE`].
    pub fn marks_for_fire(&self) -> bool {
        self.creature_flags & MARKS_FOR_FIRE != 0
    }

    /// Whether the wearer answers the query `0x4F`, by which the creatures' holds ordered at it
    /// may be turned: its flag [`UNCAGED`].
    pub fn turns_holds(&self) -> bool {
        self.flags & UNCAGED != 0
    }

    /// How many times as long the wearer's night form lasts: [`night_times`] of its `D` where
    /// the flag [`LONGER_NIGHT`] holds, else 1.
    pub fn night_form_times(&self) -> f32 {
        if self.flags & LONGER_NIGHT == 0 {
            1.0
        } else {
            night_times(self.factor)
        }
    }

    /// How many times as long the wearer's 1094 lasts: [`flight_times`] of its `D` where the
    /// flag [`LONGER_FLIGHT`] holds, else 1.
    pub fn flight_times(&self) -> f32 {
        if self.flags & LONGER_FLIGHT == 0 {
            1.0
        } else {
            flight_times(self.factor)
        }
    }

    /// Whether the wearer's flag [`KEEPS_FORM`] holds, by which the Daemon is kept in her form.
    pub fn keeps_form(&self) -> bool {
        self.flags & KEEPS_FORM != 0
    }

    /// Whether the wearer's flag [`SNOWS`] holds, by which the weather snows.
    pub fn snows(&self) -> bool {
        self.flags & SNOWS != 0
    }

    /// Whether the wearer's flag [`FASTER`] holds, by which its stored speeds reach 260.
    pub fn faster(&self) -> bool {
        self.flags & FASTER != 0
    }

    /// The blows of 100 by which sets 61 and 64 act on the wearer's factor `D`: `⌊15·D⌋`.
    pub fn blows_chance(&self) -> u32 {
        count(whole(BLOWS_SHARE, self.factor))
    }

    /// Whether a blow of the wearer's that its struck one lives through makes a fireball at it,
    /// at the roll `roll` (`R(0, 99)`): its flag [`FIREBALLS`] and the roll below
    /// [`Stats::blows_chance`].
    pub fn fireball_on_blow(&self, roll: u32) -> bool {
        self.flags & FIREBALLS != 0 && roll < self.blows_chance()
    }

    /// Whether a blow of the wearer's that its struck one lives through makes the bolts at it,
    /// at the roll `roll` (`R(0, 99)`), a roll of its own after the fireball's: its flag
    /// [`BOLTS`] and the roll below [`Stats::blows_chance`].
    pub fn bolts_on_blow(&self, roll: u32) -> bool {
        self.flags & BOLTS != 0 && roll < self.blows_chance()
    }

    /// Whether the wearer's flag [`BINDS`] holds, by which its attack may cage its target.
    pub fn binds(&self) -> bool {
        self.flags & BINDS != 0
    }

    /// The level at which the wearer's own plant cage of the spell's level `spell` takes its
    /// cages' count and seconds, the wearer of the level `level`: where its flag [`BINDS`] holds,
    /// `max(1, ⌊level/3⌋)` in place of the spell's (`0x526373`–`0x5263A9` in the cage's act
    /// `0x52634B`; docs/re/sets.md §5).
    pub fn own_cage_level(&self, spell: u32, level: u32) -> u32 {
        if self.binds() {
            (level / 3).max(1)
        } else {
            spell
        }
    }

    /// The effect 858's value `value` of the target's own items, the magic defence, grown while
    /// its flag [`WARDS`] holds by each term whose set reaches its count, in turn (M17,
    /// `0x561897`–`0x561A68`): `15·D` for set 41 at 5, `10·D` for set 44 at 3, `15·D` for set 59
    /// at 3 and `10·D` for set 65 at 3.
    pub fn magic_defence(&self, value: f32) -> f32 {
        if self.flags & WARDS == 0 {
            return value;
        }
        WARD_TERMS
            .iter()
            .filter(|&&(set, pieces, _)| self.worn.count(set) >= pieces)
            .fold(value, |value, &(_, _, c)| value + c * self.factor)
    }

    /// The effect 862's value `value` of the attacker's items, the stun, grown while its flag
    /// [`STUNS`] holds by one term alone (M18, `0x56D4D6`): `0.9·D` for set 64 at 3, else
    /// `0.15·D` for set 49 at 4 or set 50 at 5, else `0.05·D`.
    pub fn stun(&self, value: f32) -> f32 {
        if self.flags & STUNS == 0 {
            return value;
        }
        let term = if self.worn.count(64) >= 3 {
            stun_term(64)
        } else if self.worn.count(49) >= 4 || self.worn.count(50) >= 5 {
            stun_term(49)
        } else {
            stun_term(42)
        };
        value + term * self.factor
    }

    /// Whether its sets let the Dark Elf go unseen out of a fight ([`Reader::Unseen`]).
    pub fn unseen(&self) -> bool {
        self.worn
            .reads()
            .any(|read| matches!(read.reads, Reader::Unseen))
    }

    /// The part that six pieces of set 28 add to the survival counter's per cent of the creatures'
    /// levels (M12, `0x47D2C3`, `0x48468C`, `0x551126`): the difficulty's factor added to the
    /// whole per cent and truncated, 1 to gold and 2 above; 0 without them.
    pub fn played_part(&self) -> u32 {
        let whole = self
            .worn
            .reads()
            .any(|read| matches!(read.reads, Reader::Survival(_)));
        match self.factor {
            _ if !whole => 0,
            d if d >= 2.0 => 2,
            _ => 1,
        }
    }

    /// The effect 863's value `value` of the killer's items, grown by its sets in turn
    /// ([`Reader::Exorcist`]).
    pub fn exorcist(&self, value: f32) -> f32 {
        self.worn
            .reads()
            .fold(value, |value, read| match read.reads {
                Reader::Exorcist(c) => value + c * self.factor,
                _ => value,
            })
    }

    /// The rolls of the open wounds that the wearer's strikes give (M15, [`Reader::OpenWounds`]):
    /// a bound's factor for each of the two blocks reached, `10` by sets 31 and 60, `6` by sets
    /// 40 and 48, in that order, each block one roll however many of its sets hold.
    pub fn open_wounds(&self) -> [Option<f32>; 2] {
        let reached = |c: f32| {
            self.worn
                .reads()
                .any(|read| matches!(read.reads, Reader::OpenWounds(of) if of == c))
                .then_some(c)
        };
        [reached(10.0), reached(6.0)]
    }

    /// The faces of `R(0, 100)` below which a swooping flyer's pass at the wearer sets it down,
    /// `⌊c·D⌋` ([`Reader::Terror`], M16), none without set 41's four pieces.
    pub fn terror_faces(&self) -> u32 {
        self.worn
            .reads()
            .map(|read| match read.reads {
                Reader::Terror(c) => crate::fight::whole_part(c * self.factor),
                _ => 0,
            })
            .sum()
    }

    /// The effect 856's value `value` of the wearer's items, grown by its sets
    /// ([`Reader::GoldPile`]).
    pub fn gold_pile(&self, value: f32) -> f32 {
        self.worn
            .reads()
            .fold(value, |value, read| match read.reads {
                Reader::GoldPile(c) => value + c * self.factor,
                _ => value,
            })
    }

    /// The effect 842's value `value` of the wearer's items, grown by its sets
    /// ([`Reader::Painkiller`]).
    pub fn painkiller(&self, value: f32) -> f32 {
        self.worn
            .reads()
            .fold(value, |value, read| match read.reads {
                Reader::Painkiller(c) => value + c * self.factor,
                _ => value,
            })
    }

    /// Whether the wearer's kills drop potions ([`Reader::Potions`]).
    pub fn potions(&self) -> bool {
        self.worn.reads().any(|read| read.reads == Reader::Potions)
    }

    /// Whether the wearer's most health takes set 40's raise ([`HEALTHIER`]).
    pub fn healthier(&self) -> bool {
        self.flags & HEALTHIER != 0
    }

    /// The share of a kill's base experience that [`EXPERIENCED`] adds among the killer's
    /// bonuses ([`kill_share`]), 0 without it.
    pub fn kill_share(&self) -> f32 {
        if self.flags & EXPERIENCED == 0 {
            0.0
        } else {
            kill_share(self.factor)
        }
    }

    /// The factor of the physical resistance of a defender that the wearer strikes
    /// ([`physical_cut`] under [`CUTS_PHYSICAL`]), 1 without it.
    pub fn physical_cut(&self) -> f64 {
        if self.flags & CUTS_PHYSICAL == 0 {
            1.0
        } else {
            physical_cut(self.factor)
        }
    }

    /// The share of a kill's experience that the wearer earns more ([`Reader::Experience`]).
    pub fn experience(&self) -> f32 {
        self.worn
            .reads()
            .map(|read| match read.reads {
                Reader::Experience(c) => c * self.factor,
                _ => 0.0,
            })
            .sum()
    }
}

/// `x` truncated toward zero and held at 0 and above.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a chance in per cent, well within an i64"
)]
fn whole_of(x: f64) -> i64 {
    x.trunc().max(0.0) as i64
}

/// `⌊c·D⌋`, the float product truncated (`0x55E070`).
fn whole(c: f32, d: f32) -> f32 {
    (c * d).trunc()
}

/// A whole bonus as a count, 0 for none.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a bonus of a few tens, whole and not negative"
)]
fn count(value: f32) -> u32 {
    value.max(0.0) as u32
}

/// The bonus that `gives` gives at the difficulty's factor `d`, to a wearer in its night form
/// or not (`night`, the Vampiress's).
pub fn valued(gives: Give, d: f32, night: bool) -> Bonus {
    match gives {
        Attribute(i, c) => Bonus::Attribute(i, whole(c, d)),
        Skill(skill, c) => Bonus::Skill(skill, count(whole(c, d))),
        Give::Arts(arts, c) => Bonus::Arts(arts, count(whole(c, d))),
        DayArts(_, c) if night => Bonus::AllArts(count(whole(c, d))),
        DayArts(arts, c) => Bonus::Arts(arts, count(whole(c, d))),
        AllArts(c) => Bonus::AllArts(count(whole(c, d))),
        Multiplier(array, kinds, c) => Bonus::Multiplier(array, kinds, c * d),
        ResistanceFactor(kind, c) => Bonus::ResistanceFactor(kind, c * d),
        Resistance(kind, c) => Bonus::Resistance(kind, whole(c, d)),
        AttackSpeed(c) | AttackSpeedWhenFilled(c) => Bonus::AttackSpeed(whole(c, d)),
        AttackTimes(c) => Bonus::AttackTimes(c * d),
        DefenceTimes(c) => Bonus::DefenceTimes(c * d),
        ArtsSpeed(c) | ArtsSpeedWhenFilled(c) => Bonus::ArtsSpeed(c * d),
        PaceTimes(c) => Bonus::PaceTimes(c * d),
        Flag(bit) | FlagWhenFilled(bit) => Bonus::Flag(bit),
        CreatureFlag(bit) => Bonus::CreatureFlag(bit),
        Festive => Bonus::Special(Special::Festive),
        StrengthPart(c) => Bonus::Special(Special::StrengthPart(whole(c, d))),
        ResistanceCurves => Bonus::Special(Special::ResistanceCurves),
        RangedCurves => Bonus::Special(Special::RangedCurves),
    }
}

/// The survival bonus's part that the sets of `worn` add at the factor `d` ([`Reader::Survival`]).
fn survival(worn: &Worn, d: f32) -> f32 {
    worn.reads()
        .map(|read| match read.reads {
            Reader::Survival(c) => c * d,
            _ => 0.0,
        })
        .sum()
}

/// What the sets of `worn` give on the difficulty `difficulty` (`0x571710` over the sets worn),
/// to a wearer in its night form or not (`night`, the Vampiress's, [`Give::DayArts`]).
pub fn stats(worn: &Worn, difficulty: Difficulty, night: bool) -> Stats {
    let d = factor(difficulty);
    let mut stats = Stats {
        worn: worn.clone(),
        factor: d,
        ..Stats::default()
    };
    let add_skill = |stats: &mut Stats, skill: u8, value: u32| match stats
        .skills
        .iter_mut()
        .find(|(id, _)| *id == skill)
    {
        Some((_, bonus)) => *bonus += value,
        None => stats.skills.push((skill, value)),
    };
    for entry in worn.reached() {
        match valued(entry.gives, d, night) {
            Bonus::Attribute(i, value) => stats.attributes[i] += value,
            Bonus::Skill(skill, value) => add_skill(&mut stats, skill, value),
            Bonus::Arts(arts, value) => {
                let value = u16::try_from(value).unwrap_or(u16::MAX);
                for &art in arts {
                    stats.art_bonuses.push(ArtBonus::Single(art, value));
                }
            }
            Bonus::AllArts(value) => {
                let value = u16::try_from(value).unwrap_or(u16::MAX);
                stats.art_bonuses.push(ArtBonus::All(value));
            }
            Bonus::Multiplier(array, kinds, value) => {
                let to = match array {
                    Damage => &mut stats.damage,
                    Weapon => &mut stats.weapon,
                    Spells => &mut stats.spells,
                };
                for &kind in kinds {
                    to[kind] += value;
                }
            }
            Bonus::ResistanceFactor(kind, value) => stats.resistance_factors[kind] += value,
            Bonus::Resistance(kind, value) => stats.resistances[kind] += value,
            Bonus::AttackSpeed(value) => stats.attack_speed += value,
            Bonus::AttackTimes(value) => stats.attack_times += value,
            Bonus::DefenceTimes(value) => stats.defence_times += value,
            Bonus::ArtsSpeed(value) => stats.arts_speed += value,
            Bonus::PaceTimes(times) => stats.pace_times = Some(times),
            Bonus::Flag(bit) => stats.flags |= bit,
            Bonus::CreatureFlag(bit) => stats.creature_flags |= bit,
            Bonus::Special(special) => {
                match special {
                    Special::Festive => {
                        stats.festive_attributes = [stats.attributes[0], stats.attributes[1]];
                    }
                    Special::StrengthPart(_) => {
                        stats.strength_part_attribute = stats.attributes[0];
                    }
                    Special::ResistanceCurves | Special::RangedCurves => {}
                }
                stats.specials.push(special);
            }
        }
    }
    if stats.flags & WHOLE_DAMAGE != 0 {
        stats.whole_damage = Some(d);
    }
    stats.survival = survival(worn, d);
    stats
}

/// A line of a set's list in the equipment window's tooltip (#1670): a bonus that its pieces
/// worn reach, told as the game applies it (the rule of #1737; docs/decisions/interface.md,
/// "Set list of what the code applies").
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Told {
    /// A bonus of the stats, valued.
    Bonus(Bonus),
    /// A strike's whole damage's share more, `D − 1`.
    WholeDamage(f32),
    /// The per cent more of the most health ([`HEALTHIER`]).
    Health(u32),
    /// The share more of a kill's experience ([`EXPERIENCED`]).
    KillExperience(f32),
    /// The share of a struck defender's physical resistance cut away ([`CUTS_PHYSICAL`]).
    CutsPhysical(f32),
    /// The base speed cap and lifted pace/cast speed cap ([`FASTER`]):
    /// `(`[`crate::fight::SPEED_MOST`]`, `[`crate::fight::SPEED_MOST_FASTER`]`)`.
    FasterCap(f32, f32),
    /// The survival bonus's part, in per cent.
    Survival(f32),
    /// The backpack's items turned into gold ([`into_gold`]).
    IntoGold,
    /// The luck's share more, `c·D` ([`Reader::Luck`]).
    Luck(f32),
    /// The share cut off the undead's rising chance, `c·D` ([`Reader::Exorcism`]).
    Exorcism(f32),
    /// A kill's experience's share more, `c·D` ([`Reader::Experience`]).
    Experience(f32),
    /// These kinds' damages' share more, `c·D`, against a creature of the class
    /// ([`Reader::Against`]).
    Against(u8, &'static [usize], f32),
    /// The sight on the maps' lens's world units more, `c·D` ([`Reader::Sight`]).
    Sight(f32),
    /// The defence's share more against a ranged attacker, `c·D` ([`Reader::RangedDefence`]).
    RangedDefence(f32),
    /// The critical hit's value more, `c·D` ([`Reader::Critical`]).
    Critical(f32),
    /// The wounds' value's per cent more, `c·D` ([`Reader::Wounds`]).
    Wounds(f32),
    /// The effect 866's value more, `c·D` held at the difficulty's most of it
    /// ([`Reader::GoldForHealth`], `fight::gold_for_health_cap`): the per cent chance that a hit
    /// is paid from the gold.
    GoldForHealth(f32),
    /// The effect 856's value more, `c·D` ([`Reader::GoldPile`]): the per cent chance that a hit
    /// makes its defender drop a gold pile.
    GoldPile(f32),
    /// The effect 842's value more, `c·D` ([`Reader::Painkiller`]): the per cent of a strike's
    /// damage that the hero pays of its own health to add to it.
    Painkiller(f32),
    /// The chance, a share of 1, that a strike wounds the struck one ([`Reader::OpenWounds`]):
    /// `(⌊c·D⌋ + 1)/101`.
    OpenWounds(f32),
    /// The chance, a share of 1, that a swooping flyer's pass at the wearer sets it down
    /// ([`Reader::Terror`]): `⌊c·D⌋/101`.
    Terror(f32),
    /// The effect 863's value more, `c·D` ([`Reader::Exorcist`]).
    Exorcist(f32),
    /// The stun's value more, the set's own term times `D` ([`Stats::stun`]); one set's term
    /// alone holds where several are worn.
    Stun(f32),
    /// The magic defence's value more, the set's own term times `D` ([`Stats::magic_defence`]):
    /// the effect 858's, which turns a spell object's strike aside against its caster's level.
    MagicDefence(f32),
    /// The wearer's arrows passing through what they hit ([`PIERCES`]).
    Pierces,
    /// The per cent of the wearer's attacks in melee that cage a ranged fighter or a mage
    /// ([`BINDS`], `crate::minds::bind_chance`).
    Binds(u32),
    /// The per cent of the blows that make a fireball at the struck one ([`FIREBALLS`],
    /// [`Stats::blows_chance`]).
    Fireballs(u32),
    /// The per cent of the blows that make the Daemon's bolts at the struck one ([`BOLTS`],
    /// [`Stats::blows_chance`]).
    Bolts(u32),
    /// The Dark Elf unseen out of a fight ([`Reader::Unseen`]).
    Unseen,
    /// The values of a foe on its label ([`KNOW_ENEMY`]).
    KnowEnemy,
    /// A wounded creature that would flee the wearer struck down ([`STRIKES_FLEEING`]).
    StrikesFleeing,
    /// The Daemon kept in her form [`KEPT_FORM`] ([`KEEPS_FORM`]).
    KeptForm,
    /// The Vampiress's night form's time's share more ([`LONGER_NIGHT`], [`night_times`]).
    NightForm(f32),
    /// The Daemon's 1094's time's share more ([`LONGER_FLIGHT`], [`flight_times`]).
    Flight(f32),
    /// The per cent of a slain foe's drops of no type that are a potion ([`Reader::Potions`]).
    Potions(f32),
    /// The wearer's steps leaving small fires ([`Reader::FierySteps`]).
    FierySteps,
    /// The wearer's teleport at a creature sending that creature away ([`SENDS_AWAY`]).
    SendsAway,
    /// The weather snowing while worn ([`SNOWS`]).
    Snows,
    /// Poisons other than cures refused ([`NO_POISON`]).
    NoPoison,
    /// The per cent of enemy holds turned away ([`UNCAGED`], `crate::casts::turned_hold_chance`).
    Uncaged(u32),
    /// The per cent of knock-backs refused ([`STEADY`], [`Stats::refuses_knock`]).
    Steady(u32),
    /// The Gladiator's 1015 bonus kept while worn ([`KEEPS_BOON`]).
    KeepsBoon,
    /// Strikes marking creatures with effect 38 ([`MARKS_FOR_FIRE`]).
    MarksForFire,
    /// The Mage's mana spring kept while worn ([`SPRING_FLAG`]).
    KeepsSpring,
}

/// The lines of the set `set` of `worn` on the difficulty `difficulty`, in the order of the pieces
/// they ask, a count's bonuses before its readers': each bonus of [`TABLE`] reached, valued as
/// [`stats`] values it; the six sets' flag of the whole damage as its share more, none on bronze,
/// where `D` changes nothing (set 39's snow line before it on every difficulty); no line of a flag
/// whose reader changes nothing or that [`READERS`] tells; and each reader of [`READERS`] reached;
/// to a wearer in its night form or not (`night`).
pub fn told(set: u8, worn: &Worn, difficulty: Difficulty, night: bool) -> Vec<Told> {
    let d = factor(difficulty);
    let stun_winner = winning_stun_set(worn);
    let experienced_winner = worn
        .reached()
        .find(|entry| entry.gives == Flag(EXPERIENCED))
        .map(|entry| entry.set);
    let bonuses = worn
        .reached()
        .filter(|entry| entry.set == set)
        .flat_map(|entry| {
            let mut out = [None, None];
            let line = match valued(entry.gives, d, night) {
                Bonus::Flag(bit) if bit & WHOLE_DAMAGE != 0 => {
                    out[0] = (bit == SNOWS).then_some((entry.pieces, Told::Snows));
                    out[1] = (d > 1.0).then_some((entry.pieces, Told::WholeDamage(d - 1.0)));
                    return out.into_iter().flatten();
                }
                Bonus::Flag(SENDS_AWAY) => Told::SendsAway,
                Bonus::Flag(NO_POISON) => Told::NoPoison,
                Bonus::Flag(UNCAGED) => Told::Uncaged(crate::casts::turned_hold_chance()),
                Bonus::Flag(STEADY) => Told::Steady(steady_chance()),
                Bonus::Flag(KEEPS_BOON) => Told::KeepsBoon,
                Bonus::Flag(STUNS) if stun_winner == Some(entry.set) => {
                    Told::Stun(stun_term(entry.set) * d)
                }
                Bonus::Flag(WARDS) => Told::MagicDefence(ward_term(entry.set) * d),
                Bonus::Flag(PIERCES) => Told::Pierces,
                Bonus::Flag(BINDS) => Told::Binds(crate::minds::bind_chance(difficulty)),
                Bonus::Flag(FIREBALLS) => Told::Fireballs(count(whole(BLOWS_SHARE, d))),
                Bonus::Flag(BOLTS) => Told::Bolts(count(whole(BLOWS_SHARE, d))),
                Bonus::Flag(KNOW_ENEMY) => Told::KnowEnemy,
                Bonus::Flag(STRIKES_FLEEING) => Told::StrikesFleeing,
                Bonus::Flag(KEEPS_FORM) => Told::KeptForm,
                Bonus::Flag(LONGER_NIGHT) => Told::NightForm(night_times(d) - 1.0),
                Bonus::Flag(LONGER_FLIGHT) => Told::Flight(flight_times(d) - 1.0),
                Bonus::Flag(HEALTHIER) => Told::Health(crate::fight::SET_HEALTH - 100),
                Bonus::Flag(EXPERIENCED) if experienced_winner == Some(entry.set) => {
                    Told::KillExperience(kill_share(d))
                }
                Bonus::Flag(CUTS_PHYSICAL) => {
                    Told::CutsPhysical(crate::fight::stored(1.0 - physical_cut(d)))
                }
                Bonus::Flag(FASTER) => {
                    Told::FasterCap(crate::fight::SPEED_MOST, crate::fight::SPEED_MOST_FASTER)
                }
                Bonus::CreatureFlag(MARKS_FOR_FIRE) => Told::MarksForFire,
                Bonus::CreatureFlag(SPRING_FLAG) => Told::KeepsSpring,
                // Dead flags (`0x2000` `TIERSCHRECK`), superseded non-stacking flags (`STUNS`,
                // `EXPERIENCED`), and flags told via `READERS` (`0x200_0000`, `Reader::Exorcist`)
                // emit no line here.
                Bonus::Flag(_) | Bonus::CreatureFlag(_) => return out.into_iter().flatten(),
                bonus => Told::Bonus(bonus),
            };
            out[0] = Some((entry.pieces, line));
            out.into_iter().flatten()
        });
    let readers = worn
        .reads()
        .filter(|read| read.set == set)
        .filter_map(|read| {
            let line = match read.reads {
                Reader::Luck(c) => Told::Luck(c * d),
                Reader::Exorcism(c) => Told::Exorcism(c * d),
                Reader::Experience(c) => Told::Experience(c * d),
                Reader::Survival(c) => Told::Survival(c * d),
                Reader::IntoGold => Told::IntoGold,
                Reader::Against(class, kinds, c) => Told::Against(class, kinds, c * d),
                Reader::Potions => Told::Potions(crate::drops::set_potion_chance()),
                Reader::Sight(c, group) => {
                    let first = worn
                        .reads()
                        .find(|r| matches!(r.reads, Reader::Sight(_, g) if g == group))
                        .map(|r| r.set);
                    (first == Some(set)).then_some(Told::Sight(c * d))?
                }
                Reader::RangedDefence(c) => Told::RangedDefence(c * d),
                Reader::Critical(c) => Told::Critical(c * d),
                Reader::Wounds(c) => Told::Wounds(c * d),
                Reader::GoldForHealth(c) => {
                    Told::GoldForHealth((c * d).min(crate::fight::gold_for_health_cap(difficulty)))
                }
                Reader::GoldPile(c) => Told::GoldPile(c * d),
                Reader::Painkiller(c) => Told::Painkiller(c * d),
                Reader::Exorcist(c) => Told::Exorcist(c * d),
                Reader::Unseen => Told::Unseen,
                Reader::Terror(c) => Told::Terror(
                    crate::fight::to_f32(crate::fight::whole_part(c * d))
                        / crate::fight::to_f32(crate::fight::CRITICAL_FACES),
                ),
                Reader::OpenWounds(c) => {
                    let first = worn
                        .reads()
                        .find(|r| matches!(r.reads, Reader::OpenWounds(of) if of == c))
                        .map(|r| r.set);
                    (first == Some(set))
                        .then_some(Told::OpenWounds(crate::fight::wound_chance(c, d)))?
                }
                Reader::FierySteps => Told::FierySteps,
            };
            Some((read.pieces, line))
        });
    let mut lines: Vec<(u8, Told)> = bonuses.chain(readers).collect();
    lines.sort_by_key(|&(pieces, _)| pieces);
    lines.into_iter().map(|(_, line)| line).collect()
}

#[cfg(test)]
mod tests;
