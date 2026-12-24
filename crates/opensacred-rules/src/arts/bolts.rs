//! The Seraphim's bolts, the objects 801 and 875 of her shots under her effects [`RAILGUN`] and
//! [`BFG`] (docs/re/arts.md, "Her shots with 1018's and 1019's effects", "The Seraphim's bolts"):
//! which shot plays which clip and looses which bolts ([`Bolt::of`], [`Bolt::fired`]), the tick of
//! the railgun's second ([`second_bolt_due`]) and their damages ([`bolt_damages`]).

use opensacred_data::tables::Spell;

use super::{BFG, RAILGUN, narrow};

/// How far her target lies beyond which a creature with the effect [`BFG`] shoots (`0x53A170` at
/// `0x53AACE`).
pub const BFG_BEYOND: f32 = 200.0;

/// The share of its clip's loop left at most at which a shot's second [`Bolt::Railgun`] leaves
/// where the slot's second fraction (`MotionDesc +0xA4`) is 0 or less (`0x4DE20A`; docs/re/fight.md,
/// "The archers").
pub const SECOND_BOLT_LEFT: f32 = 0.4;

/// Whether a shot looses its second railgun bolt at a tick where its clip, or the clip in play
/// where it plays none, has played `share` of its loop: once what is left is at most the slot's
/// second fraction `second`, [`SECOND_BOLT_LEFT`] where that is 0 or less (`0x4DE20A`; seen of a
/// stance through 106 pairs, the least share at a second bolt 0.6056 and the greatest at a tick
/// before one 0.5982).
pub fn second_bolt_due(share: f32, second: f32) -> bool {
    1.0 - share
        <= if second > 0.0 {
            second
        } else {
            SECOND_BOLT_LEFT
        }
}

/// A bolt of the Seraphim's shots, the objects 801 (`FX_RAILGUN`) and 875 (`FX_BFG`)
/// (docs/re/arts.md, "The Seraphim's bolts"): it leaves where she stands along the line to her
/// target, flies straight at its speed for its time at most (`0x5A6680`), ends at a cell of the
/// kinds 3 or 5 to 10, at one that may not be walked on unless of the kind 2, or where it leaves
/// the loaded sectors, and hits each hostile creature alive nearer it than the sum of their sizes
/// (`0x5AB490`) with its damages ([`bolt_damages`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Bolt {
    /// The effect [`RAILGUN`]'s, two a shot: it hits every creature it finds in a frame, once,
    /// and goes (`0x5ABD80` at `0x5AC24D`).
    Railgun,
    /// The effect [`BFG`]'s, one a shot: it hits every creature it touches once a second, flying
    /// on through them (`0x5ABD80` at `0x5AC485`).
    Bfg,
}

impl Bolt {
    /// The bolt whose clip and rate the shot of a creature with the effect [`BFG`] (`bfg`) or
    /// [`RAILGUN`] (`railgun`) plays, its target at `distance`, or none: it shoots with the
    /// railgun's at any distance and with the BFG's beyond [`BFG_BEYOND`] or without a target
    /// (the bits `0x200000` and `0x400000` of `+0x200`, `0x53A170` at `0x53AACE`), the BFG's
    /// clip wherever its effect holds (the test at `0x4DCD70` before the one at `0x4DCDA7`);
    /// none, a strike, otherwise. What the shot looses is [`Self::fired`].
    pub fn of(bfg: bool, railgun: bool, distance: Option<f32>) -> Option<Self> {
        let shoots = railgun || (bfg && distance.is_none_or(|distance| distance > BFG_BEYOND));
        if !shoots {
            None
        } else if bfg {
            Some(Self::Bfg)
        } else {
            Some(Self::Railgun)
        }
    }

    /// The bolts that a shot of bolts looses where it would loose arrows, as it looses them: the
    /// railgun's while the effect [`RAILGUN`] holds (`railgun`), else the BFG's while the effect
    /// [`BFG`] holds (`bfg`) and its staff is in the shooter's right hand (`staff`), else none,
    /// the shot playing and loosing nothing (`0x4DD92F` before `0x4DE253`, `0x556F50(13)` at
    /// `0x4DE38C`).
    pub fn fired(bfg: bool, railgun: bool, staff: bool) -> Option<Self> {
        if railgun {
            Some(Self::Railgun)
        } else if bfg && staff {
            Some(Self::Bfg)
        } else {
            None
        }
    }

    /// The effect that enables this bolt ([`RAILGUN`] for 801, [`BFG`] for 875).
    pub fn effect(self) -> u32 {
        match self {
            Self::Railgun => RAILGUN,
            Self::Bfg => BFG,
        }
    }

    /// The art whose level in play (`0x580A10`) gives this bolt's level ([`Self::level`]):
    /// 1019 for 801, 1018 for 875.
    pub fn art(self) -> u16 {
        match self {
            Self::Railgun => 1019,
            Self::Bfg => 1018,
        }
    }

    /// The level `L` of the bolt's damages (`0x4DDE67`, `0x4DE2B0`–`0x4DE2FE`; docs/re/arts.md,
    /// "The Seraphim's bolts"):
    /// - [`Self::Railgun`] (801) takes the shooter's level in play of 1019 (`art_level`, 1 where
    ///   missing), ignoring the effect's whole value;
    /// - [`Self::Bfg`] (875) takes the whole value of [`BFG`] (`effect_whole`) where it is at
    ///   least 2, else the shooter's level in play of 1018 (`art_level`, 1 where missing).
    pub fn level(self, effect_whole: Option<i32>, art_level: Option<u32>) -> i32 {
        let fallback = art_level.and_then(|l| i32::try_from(l).ok()).unwrap_or(1);
        match self {
            Self::Railgun => fallback,
            Self::Bfg => match effect_whole {
                Some(whole) if whole >= 2 => whole,
                _ => fallback,
            },
        }
    }

    /// Its record of the first table, whose damages it deals (`0x4D2310`).
    pub fn spell(self) -> u16 {
        match self {
            Self::Railgun => 51,
            Self::Bfg => 8,
        }
    }

    /// How many a shot makes (`0x4DCB80`).
    pub fn count(self) -> u32 {
        match self {
            Self::Railgun => 2,
            Self::Bfg => 1,
        }
    }

    /// At which world's tick after its last bolt a shot of bolts ends, its clip's or the clip in
    /// play's (`0x4DCB80`'s sub-state 2): the railgun's at the first, its second bolt taking the
    /// sub-state 2 in its own call (`0x4DE20A`), the BFG's at the second, as a plain shot's after
    /// its arrow (`0x4DF08F`–`0x4DF099`; seen 359 times of 359 on the ice druid;
    /// docs/re/fight.md, "The archers").
    pub fn ends_after(self) -> u8 {
        match self {
            Self::Railgun => 1,
            Self::Bfg => 2,
        }
    }

    /// Its speed in units of the effects' frame a second, which the game takes into world units by
    /// its heading (docs/re/effects.md, "Their flight"), and its most time in seconds, its particle
    /// system's (`0x5A0C50`).
    pub fn flight(self) -> (f32, f32) {
        match self {
            Self::Railgun => (400.0, 2.0),
            Self::Bfg => (200.0, 3.0),
        }
    }

    /// The slot of its shot's clip on foot (`0x4DCB80`; mounted 169): the railgun's 164, the BFG's
    /// 145.
    pub fn slot(self) -> u16 {
        match self {
            Self::Railgun => 164,
            Self::Bfg => 145,
        }
    }

    /// The rate its shot plays at by its shooter's `attack`, its attack speed over 100 times its
    /// chain (`+0x210`; `0x4DCB80` at `0x4DCCF7`–`0x4DCDE3`): the railgun's slot 164 at 1.0, the
    /// BFG's slot 145 at 1.5 times `attack`.
    pub fn rate(self, attack: f32) -> f32 {
        match self {
            Self::Railgun => 1.0,
            Self::Bfg => 1.5 * attack,
        }
    }

    /// Whether it goes as it hits (the railgun's), rather than flying on through what it hits.
    pub fn goes(self) -> bool {
        self == Self::Railgun
    }

    /// Whether its damages grow by its shooter's spells' multipliers, the stats' `+0x96` with
    /// `+0xB6` (`fight::Combat::spells`, the railgun's), rather than its weapons', `+0x96` with
    /// `+0xA6` (`fight::Combat::multipliers`, the BFG's; `0x4D2310`).
    pub fn spells(self) -> bool {
        self == Self::Railgun
    }
}

/// The damages that a bolt of the first table's record `spell` deals, its shooter's effect of the
/// whole value `level` and its shooter's damage multipliers `multipliers` (its spells' or its
/// weapons', [`Bolt::spells`]; `0x4D2310`), a hero's: [`bolt_damages_by`] of the factor 1.
pub fn bolt_damages(spell: &Spell, level: i32, multipliers: [f32; 4]) -> [f32; 4] {
    bolt_damages_by(spell, level, multipliers, 1.0)
}

/// [`bolt_damages`] of a shooter of the spell factor `factor`, a creature's
/// (`fight::Rules::creature_spell_damage`, `0x56A800`): each kind's `base + step·L` times its
/// multiplier and the factor, truncated once and held at 65,534 (`0x5ABF21`–`0x5ABFD6`).
pub fn bolt_damages_by(spell: &Spell, level: i32, multipliers: [f32; 4], factor: f64) -> [f32; 4] {
    std::array::from_fn(|kind| {
        let [base, step] = spell.effects[kind].map(f64::from);
        let value = f64::from(level).mul_add(step, base) * f64::from(multipliers[kind]) * factor;
        narrow(value.trunc().clamp(0.0, 65_534.0))
    })
}
