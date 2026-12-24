//! The Wood Elf's spells' objects (docs/re/arts.md, "The Wood Elf's spells"): the changeling's
//! choice ([`changes`], [`changed`], [`Changeable`]), and the bubble's, the thorns' and the souls'
//! courses and reaches ([`BUBBLE_COURSE`], [`THORN_RISES`], [`SOULS_FROM`]).

use super::*;

/// The Wood Elf's changeling (`MOUSE`, `0x525C8C`): the creatures it changes stand within a
/// squared 32,000 of her (`0x600730`), the first 20; each turns into one of 14 animals at random
/// (`0x795E20`): a rabbit, three pigs, three deer, a sheep and six chickens.
pub const CHANGELING: u16 = 36;
pub const CHANGES_WITHIN: f32 = 178.885;
pub const CHANGES_MOST: usize = 20;
pub const ANIMALS: [u32; 14] = [
    516, 520, 521, 522, 531, 532, 533, 544, 560, 561, 562, 563, 565, 566,
];
/// A boss's level's factor in the changeling's test (`0x795E20`).
pub(super) const CHANGES_BOSS: f32 = 1.3;

/// Whether the changeling at the level `level` of the Wood Elf of level `hero` changes a
/// creature of `Creature.pak` class `class`, of a big type or not, of the level `creature`, of
/// the rank `rank` (`0x525C8C`, `0x795E20`): of no big type nor the class 10, its level, a
/// boss's times 1.3 truncated (`0x525DCE`), below `0.4·l + 5·L`.
pub fn changes(class: u8, big: bool, creature: u32, rank: Rank, hero: u32, level: u32) -> bool {
    let creature = if rank == Rank::Boss {
        (to_f32(creature) * CHANGES_BOSS).trunc()
    } else {
        to_f32(creature)
    };
    class != 10 && !big && creature < 0.4 * to_f32(hero) + 5.0 * to_f32(level)
}

/// A hostile creature that the changeling may change, as [`changed`] weighs it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Changeable<T> {
    /// The creature.
    pub id: T,
    /// Its distance from the Wood Elf.
    pub distance: f32,
    /// Its `Creature.pak` class.
    pub class: u8,
    /// Whether its type is big.
    pub big: bool,
    /// Its level.
    pub level: u32,
    /// Its rank.
    pub rank: Rank,
}

/// The creatures of `hostiles` that the changeling at the level `level` of the Wood Elf of level
/// `hero` changes, nearest first, each with the animal it becomes by a roll (`0x525C8C`,
/// `0x795E20`): those within [`CHANGES_WITHIN`] that it [`changes`], the nearest [`CHANGES_MOST`]
/// of them (docs/decisions/arts.md, "The changeling takes the nearest 20").
pub fn changed<T>(
    hostiles: impl IntoIterator<Item = Changeable<T>>,
    (hero, level): (u32, u32),
    dice: &mut impl Dice,
) -> Vec<(Changeable<T>, u32)> {
    let mut changed: Vec<Changeable<T>> = hostiles
        .into_iter()
        .filter(|c| {
            c.distance < CHANGES_WITHIN && changes(c.class, c.big, c.level, c.rank, hero, level)
        })
        .collect();
    changed.sort_by(|a, b| a.distance.total_cmp(&b.distance));
    changed.truncate(CHANGES_MOST);
    changed
        .into_iter()
        .map(|c| {
            let roll = dice.below(u32::try_from(ANIMALS.len()).unwrap_or(1));
            (c, ANIMALS[usize::try_from(roll).unwrap_or(0)])
        })
        .collect()
}

/// How long the changeling of `spell` at the level `level` keeps a creature of the rank `rank`
/// changed (`0x795E20`): `v₀` seconds, a third for a boss or a champion.
pub fn changed_seconds(spell: &Spell, level: u32, rank: Rank) -> f32 {
    let seconds = to_f32(value(spell, 0, level));
    if matches!(rank, Rank::Boss | Rank::Champion) {
        seconds / 3.0
    } else {
        seconds
    }
}

/// The bubble (`0x798380`, `0x5AC138`): its speed, its time (its controlled animation's
/// length, **hypothesis**: its clip `FX_C_IDLE_BH`'s 7.35 s, #2128), how often and how near it
/// strikes, and its burst's reach and factor (906, `0x5AEE99`), which an arrow coming on it
/// makes (`0x5BD149`–`0x5BD180`), not a cell that stops it.
pub const BUBBLE_COURSE: (f32, f32, f32) = (100.0, 7.35, 25.0);
pub const BUBBLE_BEAT: f32 = 0.5;
pub const BURST: (f32, f32) = (300.0, 2.0);
/// The thorns about their centre along each axis, and their reach (`0x5260CB`, `0x5ADBCF`).
pub const THORNS_SCATTER: u32 = 75;
pub const THORNS_REACH: f32 = 50.0;
/// A thorn rises for a second before it stands and sinks for one after, striking the while
/// (`0x798E50`: its rise from −3 to 0 and back at 3 a second); a creature's stands 3 s whatever
/// its level (`0x799640`, its owner not a player).
pub const THORN_RISES: f32 = 1.0;
pub const CREATURE_THORNS: f32 = 3.0;
/// How long a creature's flesh to stone or plant cage holds its target, whatever its level: the
/// hold's action 7 gives a caster above the id 16 3 s (`0x5B5CC8`), as their sights live (822,
/// `0x786120`; 849, `0x79A610`).
pub const CREATURE_HOLDS: u32 = 3;
/// Every fifth thorn of a cast plays `HELF_PFLANZENKONTROLLE` at its place, from the first
/// (`0x52632A`, `0x4D309E`).
pub const THORNS_SOUNDED: u32 = 5;
pub const THORNS_SOUND: u32 = 2061;
/// The souls about the Wood Elf (`0x5268E5`, `0x79D310`, `0x5AEAC4`): their distance from her
/// along the world's sin and cos of their angles; their first angle, their speed and their reach
/// stand below ([`SOULS_ANGLE`]).
pub const SOULS_FROM: f32 = 50.0;
/// How fast a soul's heading turns toward its target, in radians a second (`+0xE0`, `0x5A8204`);
/// it heads straight up at its start (the FX event `0x4A`, `0x5A4D2D`).
pub const SOULS_TURN: f32 = 3.0;
/// The souls' first angle, their speed and their reach.
pub const SOULS_ANGLE: f32 = 2.6416;
pub const SOULS_SPEED: f32 = 150.0;
pub const SOULS_REACH: f32 = 20.0;
