//! Sorting modes for the backpack and town stash grids (docs/decisions/interface.md, "Town stash
//! sort button and right-click sort modes"): the original category sort (`0x5DB6B0`,
//! [`SortMode::Category`]) plus seven player-selectable modes ([`SortMode`]), rune grouping by
//! hero class and combat art, and largest-area-first fallback packing ([`Grid::sorted_by`]).

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use super::{Grid, Placed, SORT_ORDER};

/// The category of combat art runes (`items.pak +0x2E`).
pub const RUNE_CATEGORY: u8 = 28;

/// Categories treated as consumables or non-equipment utilities in [`RarityTier`]: gold/misc (0),
/// potions (9), keys (14), quest items (15), books (16), and combat art runes (28).
const CONSUMABLE_CATEGORIES: [u8; 6] = [0, 9, 14, 15, 16, RUNE_CATEGORY];

/// Weapon categories sorted by average total damage in [`SortMode::Power`]: weapons (5) and
/// dwarf cannons (33).
const WEAPON_CATEGORIES: [u8; 2] = [5, 33];

/// Armour and shield categories sorted by total resistances plus defence in [`SortMode::Power`].
const PROTECTION_CATEGORIES: [u8; 10] = [6, 13, 17, 18, 19, 21, 22, 23, 24, 25];

/// The selectable sorting modes for the backpack (`20 × 8`) and town stash (`20 × 10`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortMode {
    /// Exact original Sacred Gold 2.28 sort (`0x5DB6B0`: [`SORT_ORDER`] with ascending area).
    #[default]
    Category,
    /// Set items grouped by set id, then unique, rare, magic, common, and consumables/runes.
    Rarity,
    /// Highest required or item level first, tie-broken by category and rarity.
    Level,
    /// Grouped by category: weapons by average damage, armour/shields by resistances plus defence.
    Power,
    /// Highest sell value in gold first, tie-broken by category and rarity.
    Value,
    /// Usable now by the hero, then own class above hero level, then other classes.
    Usable,
    /// Highest socket count and socket tier (gold, silver, bronze, none), tie-broken by rarity.
    Sockets,
    /// Largest grid area (`w × h`) first to pack tight grids cleanly.
    Compact,
}

impl SortMode {
    /// All eight modes in popup-menu display order.
    pub const ALL: [Self; 8] = [
        Self::Category,
        Self::Rarity,
        Self::Level,
        Self::Power,
        Self::Value,
        Self::Usable,
        Self::Sockets,
        Self::Compact,
    ];

    /// The Fluent message key naming this mode in `text/en-US/sort.ftl`.
    pub const fn text_key(self) -> &'static str {
        match self {
            Self::Category => "sort-mode-category",
            Self::Rarity => "sort-mode-rarity",
            Self::Level => "sort-mode-level",
            Self::Power => "sort-mode-power",
            Self::Value => "sort-mode-value",
            Self::Usable => "sort-mode-usable",
            Self::Sockets => "sort-mode-sockets",
            Self::Compact => "sort-mode-compact",
        }
    }

    /// The canonical `settings.toml` string value for this mode.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Category => "category",
            Self::Rarity => "rarity",
            Self::Level => "level",
            Self::Power => "power",
            Self::Value => "value",
            Self::Usable => "usable",
            Self::Sockets => "sockets",
            Self::Compact => "compact",
        }
    }
}

/// Rarity grouping used by [`SortMode::Rarity`] and tie-breakers, ordered best-first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum RarityTier {
    /// Part of an item set (`set_id` present).
    Set = 0,
    /// Unique equipment (`quality == 15`).
    Unique = 1,
    /// Rare equipment (`quality` 12..=14).
    Rare = 2,
    /// Magic equipment (`quality` 5..=11).
    Magic = 3,
    /// Common equipment (`quality` 0..=4).
    #[default]
    Common = 4,
    /// Potions, runes, books, keys, quest items, and misc non-equipment.
    Consumable = 5,
}

/// Hero usability grouping used by [`SortMode::Usable`], ordered best-first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Usability {
    /// Usable right now by the current hero (matches non-red grid tint).
    #[default]
    Now = 0,
    /// Allowed for the hero's class, but level or another requirement is not yet met.
    OwnClassHighLevel = 1,
    /// Restricted to classes other than the hero's.
    OtherClass = 2,
}

/// Per-item sorting attributes supplied by the caller for [`Grid::sorted_by`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SortItem {
    /// `items.pak +0x2E` category byte.
    pub category: u8,
    /// Item rarity bucket ([`rarity_tier`]).
    pub rarity: RarityTier,
    /// Item set id when the item belongs to a set (`ItemTables::set_of`).
    pub set_id: Option<u8>,
    /// Required level (`equipment::asked_level`) or `Dropped::level` when no requirement applies.
    pub level: u32,
    /// Twice the weapon's average total damage across all four damage types ([`weapon_damage_x2`]).
    pub damage_x2: u32,
    /// Scaled total resistances plus defence for armour and shields ([`armour_protection`]).
    pub protection: u32,
    /// Sell price in gold (`trade::shown` with `buying = false`).
    pub sell_value: i64,
    /// Usability tier for the current hero ([`Usability`]).
    pub usability: Usability,
    /// Socket slot kinds (`0` none, `1` bronze, `2` silver, `3` gold).
    pub sockets: [u8; crate::fight::SOCKETS],
    /// Combat art rune grouping key `(class_mask, art_id)` for category [`RUNE_CATEGORY`].
    pub rune: Option<(u32, u16)>,
    /// `items.pak` item type id used as a deterministic final tie-breaker.
    pub item_id: u32,
}

/// Classifies an item's [`RarityTier`] from whether it belongs to a set, its category, and its
/// effective quality (`0..=15`, matching `tooltip::lines::name_colour_of`).
pub fn rarity_tier(in_set: bool, category: u8, quality: u8) -> RarityTier {
    if in_set {
        return RarityTier::Set;
    }
    if CONSUMABLE_CATEGORIES.contains(&category) {
        return RarityTier::Consumable;
    }
    match quality {
        15 => RarityTier::Unique,
        12..=14 => RarityTier::Rare,
        5..=11 => RarityTier::Magic,
        _ => RarityTier::Common,
    }
}

/// Computes twice the average total damage across all four damage kinds (`physical`, `fire`,
/// `magic`, `poison`), rounded to an integer so weapon comparisons need no floating-point `Ord`.
pub fn weapon_damage_x2(damage: [[f32; 2]; 4]) -> u32 {
    let total_x2: f64 = damage
        .into_iter()
        .map(|[low, high]| f64::from(low.max(0.0)) + f64::from(high.max(0.0)))
        .sum();
    if !total_x2.is_finite() || total_x2 <= 0.0 {
        return 0;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped non-negative finite damage sum fits in u32"
    )]
    let rounded = total_x2.round().min(f64::from(u32::MAX)) as u32;
    rounded
}

/// Computes `(sum(resistance) + defence) * 100`, rounded to an integer for deterministic armour
/// and shield comparisons.
pub fn armour_protection(resistance: [f32; 4], defence: f32) -> u32 {
    let total: f64 = resistance
        .into_iter()
        .map(|r| f64::from(r.max(0.0)))
        .sum::<f64>()
        + f64::from(defence.max(0.0));
    if !total.is_finite() || total <= 0.0 {
        return 0;
    }
    let scaled = total * 100.0;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped non-negative finite protection sum fits in u32"
    )]
    let rounded = scaled.round().min(f64::from(u32::MAX)) as u32;
    rounded
}

/// Computes the socket ranking tuple `(total_sockets, gold, silver, bronze)` so sorting
/// descending orders by socket count first, then gold over silver over bronze.
pub fn socket_score(sockets: &[u8]) -> (u8, u8, u8, u8) {
    let (mut total, mut gold, mut silver, mut bronze) = (0_u8, 0_u8, 0_u8, 0_u8);
    for &kind in sockets {
        match kind {
            3 => {
                total += 1;
                gold += 1;
            }
            2 => {
                total += 1;
                silver += 1;
            }
            1 => {
                total += 1;
                bronze += 1;
            }
            _ => {}
        }
    }
    (total, gold, silver, bronze)
}

/// Position of `category` in [`SORT_ORDER`], placing unlisted categories last.
pub fn category_rank(category: u8) -> usize {
    SORT_ORDER
        .iter()
        .position(|&c| c == category)
        .unwrap_or(SORT_ORDER.len())
}

/// Sub-order within category [`RUNE_CATEGORY`] grouping combat art runes by hero class mask and
/// art id; called after `category_rank` compares equal so both items share the rune category.
fn rune_order(a: &SortItem, b: &SortItem) -> Ordering {
    if a.category == RUNE_CATEGORY {
        a.rune
            .unwrap_or((u32::MAX, u16::MAX))
            .cmp(&b.rune.unwrap_or((u32::MAX, u16::MAX)))
    } else {
        Ordering::Equal
    }
}

/// Area of a placed item in cells (`width * height`).
fn cell_area(item: &Placed) -> u16 {
    u16::from(item.size.0) * u16::from(item.size.1)
}

/// Compares two items under a non-default [`SortMode`].
fn compare_mode(mode: SortMode, a: (&Placed, &SortItem), b: (&Placed, &SortItem)) -> Ordering {
    let (pa, ia) = a;
    let (pb, ib) = b;
    let cat = || category_rank(ia.category).cmp(&category_rank(ib.category));
    let rar = || {
        ia.rarity
            .cmp(&ib.rarity)
            .then_with(|| ia.set_id.cmp(&ib.set_id))
    };
    let lvl_desc = || ib.level.cmp(&ia.level);
    let primary = match mode {
        SortMode::Category => Ordering::Equal,
        SortMode::Rarity => rar()
            .then_with(cat)
            .then_with(|| rune_order(ia, ib))
            .then_with(lvl_desc),
        SortMode::Level => lvl_desc()
            .then_with(cat)
            .then_with(|| rune_order(ia, ib))
            .then_with(rar),
        SortMode::Power => cat()
            .then_with(|| {
                if WEAPON_CATEGORIES.contains(&ia.category) {
                    ib.damage_x2.cmp(&ia.damage_x2)
                } else if PROTECTION_CATEGORIES.contains(&ia.category) {
                    ib.protection.cmp(&ia.protection)
                } else {
                    Ordering::Equal
                }
            })
            .then_with(|| rune_order(ia, ib))
            .then_with(rar)
            .then_with(lvl_desc),
        SortMode::Value => ib
            .sell_value
            .cmp(&ia.sell_value)
            .then_with(cat)
            .then_with(|| rune_order(ia, ib))
            .then_with(rar),
        SortMode::Usable => ia
            .usability
            .cmp(&ib.usability)
            .then_with(cat)
            .then_with(|| rune_order(ia, ib))
            .then_with(rar),
        SortMode::Sockets => socket_score(&ib.sockets)
            .cmp(&socket_score(&ia.sockets))
            .then_with(rar)
            .then_with(lvl_desc)
            .then_with(cat)
            .then_with(|| rune_order(ia, ib)),
        SortMode::Compact => cell_area(pb)
            .cmp(&cell_area(pa))
            .then_with(cat)
            .then_with(|| rune_order(ia, ib))
            .then_with(rar),
    };
    primary.then_with(|| ia.item_id.cmp(&ib.item_id))
}

impl Grid {
    /// Sorts the grid using `mode` (`by_rows` controls row-first vs column-first placement):
    /// - [`SortMode::Category`] delegates to [`Self::sorted`] (`0x5DB6B0`) unchanged.
    /// - All other modes sort by `mode`'s comparator (grouping category `28` runes by hero class
    ///   and combat art), and if strict-order placement cannot fit every item, fall back to
    ///   largest-area-first packing (`w × h` descending with `mode`'s comparator as tie-breaker)
    ///   before returning `None` to leave the grid unchanged.
    pub fn sorted_by(
        &self,
        mode: SortMode,
        info: impl Fn(u32) -> SortItem,
        by_rows: bool,
    ) -> Option<Grid> {
        if mode == SortMode::Category {
            return self.sorted(|key| info(key).category, by_rows);
        }
        let mut entries: Vec<(Placed, SortItem)> = self
            .items
            .iter()
            .copied()
            .map(|placed| (placed, info(placed.key)))
            .collect();
        // Deterministic starting order by current grid row, then column.
        entries.sort_by_key(|(placed, _)| (placed.at.1, placed.at.0));
        entries.sort_by(|(pa, ia), (pb, ib)| compare_mode(mode, (pa, ia), (pb, ib)));
        let place = |order: &[(Placed, SortItem)]| {
            let mut grid = Grid::new(self.width, self.height);
            for (item, _) in order {
                let at = grid.first_fit_by(item.size, by_rows)?;
                grid.place(item.key, at, item.size);
            }
            Some(grid)
        };
        place(&entries).or_else(|| {
            entries.sort_by(|(pa, ia), (pb, ib)| {
                cell_area(pb)
                    .cmp(&cell_area(pa))
                    .then_with(|| compare_mode(mode, (pa, ia), (pb, ib)))
            });
            place(&entries)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placed(key: u32, at: (u8, u8), size: (u8, u8)) -> Placed {
        Placed { key, at, size }
    }

    fn order_of(grid: &Grid) -> Vec<u32> {
        grid.items.iter().map(|item| item.key).collect()
    }

    #[test]
    fn category_mode_matches_original_sorted_identically() {
        let mut grid = Grid::new(6, 4);
        grid.items = vec![
            placed(1, (0, 0), (2, 3)),
            placed(2, (2, 0), (1, 1)),
            placed(3, (3, 0), (1, 3)),
            placed(4, (4, 0), (1, 1)),
        ];
        let cat = |key| match key {
            1 => 6,
            2 => 9,
            3 => 5,
            _ => 28,
        };
        for by_rows in [false, true] {
            let expected = grid.sorted(cat, by_rows);
            let actual = grid.sorted_by(
                SortMode::Category,
                |key| SortItem {
                    category: cat(key),
                    ..SortItem::default()
                },
                by_rows,
            );
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn rarity_mode_groups_sets_then_tiers_then_category_runes_and_level() {
        let mut grid = Grid::new(10, 2);
        for (i, key) in (1_u32..=9).enumerate() {
            let col = u8::try_from(i).unwrap();
            grid.items.push(placed(key, (col, 0), (1, 1)));
        }
        let info = |key| match key {
            1 => SortItem {
                category: 9,
                rarity: rarity_tier(false, 9, 0),
                ..SortItem::default()
            },
            2 => SortItem {
                category: 5,
                rarity: rarity_tier(false, 5, 3),
                level: 10,
                ..SortItem::default()
            },
            3 => SortItem {
                category: 5,
                rarity: rarity_tier(false, 5, 8),
                level: 12,
                ..SortItem::default()
            },
            4 => SortItem {
                category: 5,
                rarity: rarity_tier(false, 5, 13),
                level: 15,
                ..SortItem::default()
            },
            5 => SortItem {
                category: 5,
                rarity: rarity_tier(false, 5, 15),
                level: 20,
                ..SortItem::default()
            },
            6 => SortItem {
                category: 6,
                rarity: rarity_tier(true, 6, 15),
                set_id: Some(7),
                level: 18,
                ..SortItem::default()
            },
            7 => SortItem {
                category: 5,
                rarity: rarity_tier(true, 5, 15),
                set_id: Some(2),
                level: 14,
                ..SortItem::default()
            },
            8 => SortItem {
                category: 17,
                rarity: rarity_tier(true, 17, 15),
                set_id: Some(2),
                level: 19,
                ..SortItem::default()
            },
            _ => SortItem {
                category: 5,
                rarity: rarity_tier(false, 5, 13),
                level: 25,
                ..SortItem::default()
            },
        };
        let sorted = grid.sorted_by(SortMode::Rarity, info, true).unwrap();
        // Set 2 (weapon cat 5 before helmet cat 17), Set 7, Unique (5), Rare lvl 25 (9) before lvl 15 (4),
        // Magic (3), Common (2), Consumable potion (1).
        assert_eq!(order_of(&sorted), vec![7, 8, 6, 5, 9, 4, 3, 2, 1]);
    }

    #[test]
    fn level_value_usable_sockets_power_and_compact_order_as_specified() {
        let mut grid = Grid::new(10, 4);
        grid.items = vec![
            placed(1, (0, 0), (1, 1)),
            placed(2, (1, 0), (2, 3)),
            placed(3, (3, 0), (1, 3)),
            placed(4, (4, 0), (2, 2)),
        ];
        // Level: descending level, tie-break category then rarity.
        let by_level = grid
            .sorted_by(
                SortMode::Level,
                |k| match k {
                    1 => SortItem {
                        level: 5,
                        category: 5,
                        rarity: RarityTier::Unique,
                        ..SortItem::default()
                    },
                    2 => SortItem {
                        level: 20,
                        category: 6,
                        rarity: RarityTier::Common,
                        ..SortItem::default()
                    },
                    3 => SortItem {
                        level: 20,
                        category: 5,
                        rarity: RarityTier::Rare,
                        ..SortItem::default()
                    },
                    _ => SortItem {
                        level: 20,
                        category: 5,
                        rarity: RarityTier::Magic,
                        ..SortItem::default()
                    },
                },
                true,
            )
            .unwrap();
        assert_eq!(order_of(&by_level), vec![3, 4, 2, 1]);

        // Value: highest sell_value first.
        let by_value = grid
            .sorted_by(
                SortMode::Value,
                |k| SortItem {
                    sell_value: match k {
                        1 => 100,
                        2 => 900,
                        3 => 500,
                        _ => 500,
                    },
                    category: if k == 3 { 6 } else { 5 },
                    ..SortItem::default()
                },
                true,
            )
            .unwrap();
        assert_eq!(order_of(&by_value), vec![2, 4, 3, 1]);

        // Usable: Now -> OwnClassHighLevel -> OtherClass.
        let by_usable = grid
            .sorted_by(
                SortMode::Usable,
                |k| SortItem {
                    usability: match k {
                        1 => Usability::OtherClass,
                        2 => Usability::OwnClassHighLevel,
                        3 => Usability::Now,
                        _ => Usability::Now,
                    },
                    category: if k == 4 { 28 } else { 5 },
                    ..SortItem::default()
                },
                true,
            )
            .unwrap();
        assert_eq!(order_of(&by_usable), vec![4, 3, 2, 1]);

        // Sockets: count first, then gold > silver > bronze > none.
        let by_sockets = grid
            .sorted_by(
                SortMode::Sockets,
                |k| SortItem {
                    sockets: match k {
                        1 => [0; 8],
                        2 => [1, 1, 0, 0, 0, 0, 0, 0],
                        3 => [3, 0, 0, 0, 0, 0, 0, 0],
                        _ => [3, 2, 0, 0, 0, 0, 0, 0],
                    },
                    ..SortItem::default()
                },
                true,
            )
            .unwrap();
        assert_eq!(order_of(&by_sockets), vec![4, 2, 3, 1]);

        // Power: grouped by category; weapons by avg damage, armour/shields by res + def.
        let by_power = grid
            .sorted_by(
                SortMode::Power,
                |k| match k {
                    1 => SortItem {
                        category: 5,
                        damage_x2: weapon_damage_x2([[10.0, 20.0], [5.0, 5.0], [0.0; 2], [0.0; 2]]),
                        ..SortItem::default()
                    },
                    2 => SortItem {
                        category: 6,
                        protection: armour_protection([10.0, 5.0, 0.0, 0.0], 20.0),
                        ..SortItem::default()
                    },
                    3 => SortItem {
                        category: 5,
                        damage_x2: weapon_damage_x2([[30.0, 40.0], [0.0; 2], [0.0; 2], [0.0; 2]]),
                        ..SortItem::default()
                    },
                    _ => SortItem {
                        category: 6,
                        protection: armour_protection([25.0, 10.0, 10.0, 0.0], 40.0),
                        ..SortItem::default()
                    },
                },
                true,
            )
            .unwrap();
        assert_eq!(order_of(&by_power), vec![3, 1, 4, 2]);

        // Compact: largest area first (6 -> 4 -> 3 -> 1).
        let by_compact = grid
            .sorted_by(SortMode::Compact, |_| SortItem::default(), true)
            .unwrap();
        assert_eq!(order_of(&by_compact), vec![2, 4, 3, 1]);
    }

    #[test]
    fn runes_group_by_hero_class_and_combat_art() {
        let mut grid = Grid::new(6, 2);
        for i in 0_u8..4 {
            grid.items.push(placed(u32::from(i + 1), (i, 0), (1, 1)));
        }
        let info = |k| SortItem {
            category: RUNE_CATEGORY,
            rarity: RarityTier::Consumable,
            rune: Some(match k {
                1 => (0x04, 1020),
                2 => (0x01, 1005),
                3 => (0x04, 1002),
                _ => (0x01, 1005),
            }),
            ..SortItem::default()
        };
        let sorted = grid.sorted_by(SortMode::Rarity, info, true).unwrap();
        // Class 0x01 art 1005 duplicates adjacent, then class 0x04 art 1002, then 1020.
        assert_eq!(order_of(&sorted), vec![2, 4, 3, 1]);
    }

    #[test]
    fn non_default_mode_falls_back_to_largest_area_packing_when_strict_order_overflows() {
        // 3 × 3 grid: one 1 × 1 (high value), two 2 × 2? No, make an exact tight 3 × 3 fit:
        // one 2 × 2 (area 4), one 1 × 3 (area 3), two 1 × 1 (area 1 each) = 9 cells.
        // If 1 × 1 items are placed first in row-major order at (0,0) and (1,0), the 2 × 2 and
        // 1 × 3 cannot both fit, whereas placing largest-first (2 × 2, 1 × 3, 1 × 1, 1 × 1) fits all 4!
        let mut grid = Grid::new(3, 3);
        grid.items = vec![
            placed(1, (0, 0), (2, 2)),
            placed(2, (2, 0), (1, 3)),
            placed(3, (0, 2), (1, 1)),
            placed(4, (1, 2), (1, 1)),
        ];
        let info = |k| SortItem {
            sell_value: match k {
                3 => 1000,
                4 => 900,
                1 => 100,
                _ => 50,
            },
            ..SortItem::default()
        };
        let sorted = grid
            .sorted_by(SortMode::Value, info, true)
            .expect("largest-area fallback packs all 4 items cleanly");
        assert_eq!(sorted.items.len(), 4);
        let mut keys = order_of(&sorted);
        keys.sort_unstable();
        assert_eq!(keys, vec![1, 2, 3, 4]);
    }

    #[test]
    fn helpers_handle_edge_cases_and_mode_metadata() {
        assert_eq!(
            weapon_damage_x2([[-5.0, 0.0], [f32::INFINITY, 1.0], [0.0; 2], [0.0; 2]]),
            0
        );
        assert_eq!(
            weapon_damage_x2([[-5.0, 0.0], [0.0, 0.0], [0.0; 2], [0.0; 2]]),
            0
        );
        assert_eq!(
            weapon_damage_x2([[10.0, 20.0], [5.0, 5.0], [1.0, 2.0], [0.5, 0.5]]),
            44
        );
        assert_eq!(armour_protection([0.0; 4], -2.0), 0);
        assert_eq!(armour_protection([f32::INFINITY, 0.0, 0.0, 0.0], 0.0), 0);
        assert_eq!(armour_protection([10.0, 5.0, 2.5, 0.0], 12.5), 3000);
        assert_eq!(socket_score(&[3, 2, 1, 0, 0, 0, 0, 0]), (3, 1, 1, 1));
        assert_eq!(socket_score(&[3, 3, 0, 0, 0, 0, 0, 0]), (2, 2, 0, 0));
        assert_eq!(socket_score(&[0; 8]), (0, 0, 0, 0));
        assert_eq!(rarity_tier(true, 28, 0), RarityTier::Set);
        assert_eq!(rarity_tier(false, 28, 15), RarityTier::Consumable);
        assert_eq!(rarity_tier(false, 5, 4), RarityTier::Common);
        assert_eq!(rarity_tier(false, 5, 5), RarityTier::Magic);
        assert_eq!(rarity_tier(false, 5, 11), RarityTier::Magic);
        assert_eq!(rarity_tier(false, 5, 12), RarityTier::Rare);
        assert_eq!(rarity_tier(false, 5, 14), RarityTier::Rare);
        assert_eq!(rarity_tier(false, 5, 15), RarityTier::Unique);
        assert_eq!(category_rank(28), 0);
        assert_eq!(category_rank(255), SORT_ORDER.len());
        assert_eq!(SortMode::ALL.len(), 8);
        let expected = [
            (SortMode::Category, "sort-mode-category", "category"),
            (SortMode::Rarity, "sort-mode-rarity", "rarity"),
            (SortMode::Level, "sort-mode-level", "level"),
            (SortMode::Power, "sort-mode-power", "power"),
            (SortMode::Value, "sort-mode-value", "value"),
            (SortMode::Usable, "sort-mode-usable", "usable"),
            (SortMode::Sockets, "sort-mode-sockets", "sockets"),
            (SortMode::Compact, "sort-mode-compact", "compact"),
        ];
        for (mode, key, name) in expected {
            assert_eq!(mode.text_key(), key);
            assert_eq!(mode.as_str(), name);
        }
    }

    #[test]
    fn tie_breakers_and_non_fitting_grid_return_expected_results() {
        let mut grid = Grid::new(6, 2);
        grid.items = vec![
            placed(1, (0, 0), (1, 1)),
            placed(2, (1, 0), (1, 1)),
            placed(3, (2, 0), (1, 1)),
        ];
        // Power mode on rings (category 8, neither weapon nor armour): falls back to rarity then level.
        let by_power_rings = grid
            .sorted_by(
                SortMode::Power,
                |k| match k {
                    1 => SortItem {
                        category: 8,
                        rarity: RarityTier::Common,
                        level: 50,
                        item_id: 10,
                        ..SortItem::default()
                    },
                    2 => SortItem {
                        category: 8,
                        rarity: RarityTier::Unique,
                        level: 5,
                        item_id: 20,
                        ..SortItem::default()
                    },
                    _ => SortItem {
                        category: 8,
                        rarity: RarityTier::Unique,
                        level: 30,
                        item_id: 30,
                        ..SortItem::default()
                    },
                },
                true,
            )
            .unwrap();
        assert_eq!(order_of(&by_power_rings), vec![3, 2, 1]);

        // Equal primary/secondary keys break deterministically by item_id.
        let by_id = grid
            .sorted_by(
                SortMode::Level,
                |k| SortItem {
                    category: 5,
                    level: 10,
                    item_id: match k {
                        1 => 300,
                        2 => 100,
                        _ => 200,
                    },
                    ..SortItem::default()
                },
                false,
            )
            .unwrap();
        assert_eq!(order_of(&by_id), vec![2, 3, 1]);

        // Grid with an oversized item that cannot fit anywhere returns None.
        let mut impossible = Grid::new(2, 2);
        impossible.items = vec![placed(1, (0, 0), (3, 3))];
        assert_eq!(
            impossible.sorted_by(SortMode::Value, |_| SortItem::default(), true),
            None
        );
    }
}
