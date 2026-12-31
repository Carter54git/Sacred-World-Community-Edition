//! The creatures' ranks (docs/re/fight.md, "Bosses and champions"): a common creature, a champion
//! or a boss and what each changes ([`Rank`]), and the balance's tables of them ([`Ranks`]).

use super::*;

/// A creature's rank (docs/re/fight.md, "Bosses and champions"): a boss (`+0x1F4` bit
/// `0x80000`), a champion (`+0x2B8` bit `0x40`, with a champion's levelling, `+0xB0` bit
/// `0x400`), a champion's levelling alone, or neither.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Rank {
    #[default]
    Common,
    Boss,
    Champion,
    /// A champion's levelling without the champion's mark (#621): a fill's 343 or 212, made at
    /// the marker level 1 and levelled at its first fight as a champion is, with the champions'
    /// drops' bonus and none of the factors of the levels (#615); the factors of its health, its
    /// attack and defence and the drop's chance, which the mark gates, are a common creature's.
    Levelled,
}

impl Rank {
    /// The rank of a fill's creature of type `creature` (`FillSector`, `0x47E6B7`): the types
    /// 203, 342 and 349 champions; 343 and 212 a champion's levelling alone (`0x47E6F3`, after a
    /// roll of 5 for 343 that changes nothing); 37, 48, 55 and 84 a boss or a champion by a coin,
    /// 127 and 49 so in one case of two; else, `hostile` to the hero, a champion when a roll of 0
    /// to 1,000 is below `HarteSau`.
    pub fn of_fill<D: Dice>(creature: u32, hostile: bool, rng: &mut D, rules: &Rules) -> Self {
        let coin = |rng: &mut D| {
            if rng.below(2) == 1 {
                Self::Boss
            } else {
                Self::Champion
            }
        };
        match creature {
            203 | 342 | 349 => Self::Champion,
            343 | 212 => Self::Levelled,
            37 | 48 | 55 | 84 => coin(rng),
            127 | 49 if rng.below(2) == 0 => coin(rng),
            _ if hostile && to_f32(rng.below(1001)) < rules.ranks.champions => Self::Champion,
            _ => Self::Common,
        }
    }

    /// The rank of a `CreateNPC`'s creature of the level tag `0x1F`, `tag` (`0x4843C9`): a boss
    /// for [`BOSS_TAG`], else common.
    pub fn of_tag(tag: u32) -> Self {
        // The tag `0x72` makes a boss only of a running dynamic quest's target, which no game
        // of the release runs (docs/re/fight.md, "Bosses and champions").
        if tag == BOSS_TAG {
            Self::Boss
        } else {
            Self::Common
        }
    }

    /// Its level, made at the hero's level `hero` after the survival counter `played` (`0x550E50`):
    /// the hero's plus `LevelUpBoss` or `LevelUpChamp` (a champion's levelling alone too, which
    /// the strike levels as it does a champion, `0x56B682`), at least `OffLevel` plus the
    /// sector's lowest, and unless its type is big at most `LevelKap` plus the sector's highest
    /// plus the same; then through the difficulty's scaling of the levels with the survival counter
    /// (`0x5510C5`–`0x55122C`, [`played_level`]), which the original takes where its opponent is a
    /// player; a common creature's `level`.
    pub fn level(
        self,
        level: u32,
        (hero, played): (u32, Played),
        values: &SpawnValues,
        big: bool,
        rules: &Rules,
    ) -> u32 {
        let up = match self {
            Self::Common => return level,
            Self::Boss => rules.ranks.level_up[0],
            Self::Champion | Self::Levelled => rules.ranks.level_up[1],
        };
        let mut target = hero + up;
        // A sector without its record has no highest (`SpawnValues::default`): no top.
        let top = rules
            .ranks
            .cap
            .saturating_add(values.highest)
            .saturating_add(up);
        if !big && target > top {
            target = top;
        }
        played_level(
            target.max(rules.ranks.off + values.lowest).max(1),
            played,
            rules,
        )
    }

    /// The level that the level's setter gives a creature of this rank and of type `creature`,
    /// which is no horse, asked for `level` without the difficulty's raise (`0x564D60` with `a` 1
    /// and `b` 0, as `addExperience` calls it, #690), in a sector of `values`: a common creature's
    /// held as [`held_level`] holds it; a boss's or a champion's, marked, at `LevelUpBoss` or
    /// `LevelUpChamp` more, and not at all for a big type.
    pub fn held(
        self,
        level: u32,
        values: Option<&SpawnValues>,
        creature: u32,
        big: bool,
        rules: &Rules,
    ) -> u32 {
        let up = match self {
            Self::Common | Self::Levelled => {
                return held_level(level, values, creature, false, rules);
            }
            Self::Boss => rules.ranks.level_up[0],
            Self::Champion => rules.ranks.level_up[1],
        };
        if big {
            return level;
        }
        level.min(most_level(values, creature, rules).saturating_add(up))
    }

    /// The level that `CreateNPC` or `SetNPCState`'s level tag `0x1F`, `tag`, gives a creature of
    /// this rank (`0x4843C2`, `0x46213D` -> `0x564D60(tag, 0, 0)`; docs/re/spawning.md,
    /// "`CreateNPC`'s level", "`SetNPCState`'s level"), or `None` for `0`: [`BOSS_TAG`] yields
    /// marker level `1`; a horse keeps `tag.min(250)` unscaled on every difficulty (`0x5654EB`);
    /// any other creature scales via `OffLevel` and `0x552230` (skipped for a boss or champion
    /// passed `1`, `0x564D60`) and is held by [`Self::held`] (adding `LevelUpBoss` or
    /// `LevelUpChamp`, or uncapped when `big`).
    pub fn tagged(
        self,
        tag: u32,
        values: Option<&SpawnValues>,
        creature: u32,
        (horse, big): (bool, bool),
        rules: &Rules,
    ) -> Option<u32> {
        match tag {
            0 => None,
            BOSS_TAG => Some(1),
            level if horse => Some(level.min(MOST_LEVEL)),
            level => {
                let scaled = if matches!(self, Self::Boss | Self::Champion) && level == 1 {
                    1
                } else {
                    played_level(
                        level.saturating_add(rules.ranks.off),
                        Played::default(),
                        rules,
                    )
                };
                Some(self.held(scaled, values, creature, big, rules))
            }
        }
    }

    /// The factor of its most health (`0x5658F0`): `HPFakBoss` or `HPFakChamp`, times
    /// [`THRICE_HEALTH`] for the types [`THRICE_HEALTHY`], and for a creature of class 10 times
    /// its difficulty's factor ([`FLYERS_HEALTH`]).
    pub fn health(self, creature: u32, class: u8, rules: &Rules) -> f32 {
        let factor = match self {
            Self::Common | Self::Levelled => return 1.0,
            Self::Boss => rules.ranks.health[0],
            Self::Champion => rules.ranks.health[1],
        };
        match (creature, class) {
            _ if THRICE_HEALTHY.contains(&creature) => THRICE_HEALTH * factor,
            (_, 10) => FLYERS_HEALTH[rules.of.index().min(2)] * factor,
            _ => factor,
        }
    }

    /// Its attack's and its defence's factors (`0x56B9AC`): `AWFak…` and `VWFak…`, which the
    /// strike's resolution takes after the two's records and the defending clip, and the getters
    /// too ([`Rules::getters`]).
    pub fn fight(self, rules: &Rules) -> [f32; 2] {
        match self {
            Self::Common | Self::Levelled => [1.0, 1.0],
            Self::Boss => rules.ranks.fight[0],
            Self::Champion => rules.ranks.fight[1],
        }
    }

    /// Its kill's factor of the experience (`0x57D860`), which [`experience_with`] takes after
    /// the killer's bonuses and before the levels' weighing: [`BOSS_EXPERIENCE`] for a boss,
    /// [`CHAMPION_EXPERIENCE`] for a champion; a champion's levelling alone a common creature's
    /// (**hypothesis**: which bit gives the factor is not read, #621).
    pub fn experience(self) -> f32 {
        match self {
            Self::Common | Self::Levelled => 1.0,
            Self::Boss => BOSS_EXPERIENCE,
            Self::Champion => CHAMPION_EXPERIENCE,
        }
    }

    /// Whether it bears a boss's bit or a champion's mark, which a champion's levelling alone
    /// lacks.
    pub fn marked(self) -> bool {
        matches!(self, Self::Boss | Self::Champion)
    }
}

/// The balance's values of the bosses and the champions: the chance in 1,001 of a champion
/// (`HarteSau`), the levels above the hero's (`LevelUpBoss`, `LevelUpChamp`), the difficulty's
/// `OffLevel` and `LevelKap` by its column, and the factors of the health (`HPFak…`) and of the
/// attack and the defence (`AWFak…`, `VWFak…`), the boss's first.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Ranks {
    pub(super) champions: f32,
    pub(super) level_up: [u32; 2],
    pub(super) off: u32,
    pub(super) cap: u32,
    pub(super) health: [f32; 2],
    pub(super) fight: [[f32; 2]; 2],
}

impl Default for Ranks {
    /// The original's values.
    fn default() -> Self {
        Self {
            champions: 20.0,
            level_up: [2, 2],
            off: 0,
            cap: 0,
            health: [2.5, 2.0],
            fight: [[1.5, 2.0], [1.3, 1.5]],
        }
    }
}

impl Ranks {
    pub(super) fn of(b: &Balance, column: usize) -> Self {
        let default = Self::default();
        let f = |name: &str, or: f32| b.f32(name).unwrap_or(or);
        let u = |name: &str, or: u32| {
            b.i32(name)
                .and_then(|v| u32::try_from(v).ok())
                .unwrap_or(or)
        };
        let row = |name: &str, or: u32| {
            b.row_i32(name, column)
                .and_then(|v| u32::try_from(v).ok())
                .unwrap_or(or)
        };
        Self {
            champions: f("HarteSau", default.champions),
            level_up: [u("LevelUpBoss", 2), u("LevelUpChamp", 2)],
            off: row("OffLevel", default.off),
            cap: row("LevelKap", default.cap),
            health: [f("HPFakBoss", 2.5), f("HPFakChamp", 2.0)],
            fight: [
                [f("AWFakBoss", 1.5), f("VWFakBoss", 2.0)],
                [f("AWFakChamp", 1.3), f("VWFakChamp", 1.5)],
            ],
        }
    }
}
