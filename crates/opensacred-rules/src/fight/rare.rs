//! The values of a strike's rare effects on its whole damage ([`Rare::of`]): the wounds', the
//! critical hit's, the split's, the gold pile's, the effect 842's and the life leech's, of the
//! attacker's items and sets, which the resolution applies in that order (`0x56E15D`–`0x570A80`; docs/re/fight.md,
//! "The rare effects").

use super::split::SPLIT;
use super::{CRITICAL, GOLD_PILE, HurledAt, ItemValues, LEECH, PAINKILLER, WOUNDS, item_effect};
use crate::set_bonuses::Stats;

/// The values of an attacker's rare effects on a strike, each its items' sum of the effect
/// ([`item_effect`]) grown by its sets' terms.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rare {
    /// The wounds' per cent (867, [`super::wounded`]), with the berserk's.
    pub wounds: f32,
    /// The critical hit's value (859, [`super::critical`]), the slots against the struck one's
    /// class counted.
    pub critical: f32,
    /// The split's value (846, [`super::split::splits`]), against no opponent, which no set
    /// raises.
    pub split: f32,
    /// The gold pile's value (856, [`super::gold_pile`]).
    pub gold_pile: f32,
    /// The value of the effect 842 ([`super::painkiller`]).
    pub painkiller: f32,
    /// The life leech's value (841, [`super::leech`]), which no set raises.
    pub leech: f32,
}

impl Rare {
    /// The rare values of an attacker of type `holder`, items `items`, stored attributes
    /// `attributes` and sets `sets` (the hero's; none for a creature), its berserk's per cent
    /// `berserk` (its effect [`crate::arts::FRENZY`]'s list word, `0x56E165`), striking the
    /// opponent `struck` (`0x570ED0`, #3484).
    pub fn of(
        items: &[ItemValues],
        holder: u32,
        attributes: [f32; 6],
        sets: Option<&Stats>,
        berserk: f32,
        struck: HurledAt,
    ) -> Self {
        let effect = |id, against| item_effect(items, holder, id, attributes, against);
        let grown =
            |value: f32, grow: fn(&Stats, f32) -> f32| sets.map_or(value, |sets| grow(sets, value));
        Self {
            wounds: grown(effect(WOUNDS, None), Stats::wounds) + berserk,
            critical: grown(effect(CRITICAL, Some(struck)), Stats::critical),
            split: effect(SPLIT, None),
            gold_pile: grown(effect(GOLD_PILE, None), Stats::gold_pile),
            painkiller: grown(effect(PAINKILLER, None), Stats::painkiller),
            leech: effect(LEECH, None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drops::Difficulty;
    use crate::fight::{BONUSES, Bonus};
    use crate::set_bonuses::{Worn, stats};

    fn items() -> [ItemValues; 1] {
        let mut bonuses = [Bonus::default(); BONUSES];
        for (slot, (effect, value)) in [
            (WOUNDS, 20),
            (CRITICAL, 12),
            (GOLD_PILE, 7),
            (PAINKILLER, 4),
            (LEECH, 9),
            (SPLIT, 6),
        ]
        .into_iter()
        .enumerate()
        {
            bonuses[slot] = Bonus {
                condition: 0,
                effect,
                value,
            };
        }
        // A critical hit's slot against the side 7 alone.
        bonuses[6] = Bonus {
            condition: 7,
            effect: CRITICAL,
            value: 30,
        };
        [ItemValues {
            bonuses,
            ..ItemValues::default()
        }]
    }

    fn against(side: u8) -> HurledAt {
        HurledAt {
            side,
            ..HurledAt::default()
        }
    }

    #[test]
    fn a_creatures_rare_values_are_its_items_and_its_berserk() {
        let rare = Rare::of(&items(), 1, [0.0; 6], None, 0.0, against(3));
        assert_eq!(
            rare,
            Rare {
                wounds: 20.0,
                critical: 12.0,
                split: 6.0,
                gold_pile: 7.0,
                painkiller: 4.0,
                leech: 9.0,
            }
        );
        // The slot against the struck one's class counts; the berserk adds to the wounds.
        let rare = Rare::of(&items(), 1, [0.0; 6], None, 33.0, against(7));
        assert_eq!(rare.critical, 42.0);
        assert_eq!(rare.wounds, 53.0);
        assert_eq!(
            Rare::of(&[], 1, [0.0; 6], None, 0.0, against(3)),
            Rare::default()
        );
    }

    #[test]
    fn the_heros_sets_grow_each_value_but_the_leech() {
        // Sets 4 at four pieces (critical 5), 62 at four (wounds 0.2), 30 at five (gold pile
        // 10) and 19 at two (effect 842, 3), on bronze.
        let pieces = [(4, 4), (62, 4), (30, 5), (19, 2)];
        let worn = Worn::of(pieces.into_iter().enumerate().flat_map(|(set, (id, n))| {
            let first = 7000 + 100 * u32::try_from(set).unwrap_or(0);
            (0..n).map(move |i| (first + i, id))
        }));
        let sets = stats(&worn, Difficulty::Bronze, false);
        let rare = Rare::of(&items(), 1, [0.0; 6], Some(&sets), 1.0, against(3));
        assert!((rare.critical - 17.0).abs() < 1e-4);
        assert!((rare.wounds - 21.2).abs() < 1e-4);
        assert!((rare.gold_pile - 17.0).abs() < 1e-4);
        assert!((rare.painkiller - 7.0).abs() < 1e-4);
        assert_eq!(rare.leech, 9.0);
        assert_eq!(rare.split, 6.0);
    }
}
