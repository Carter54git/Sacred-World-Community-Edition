//! The prices (#1273; docs/re/inventory.md, §9, the price): what an item fetches as the hero sells
//! it and costs as the hero buys it (`0x43C350`), by its price, the hero's level, its trading
//! (skill 21), its charisma, the balance's sale-cap variables ([`Caps`]) and the factor of the
//! place; the merchants' stock (`stock`, #1617); and the worth of an item (`worth`, #1621).

use opensacred_data::tables::Balance;

pub mod stock;
pub mod worth;

/// Default values of `Balance.bin`'s `GoldXLev` and `GoldX2Lev`, which cap what a sale fetches.
const GOLD_BY_LEVEL: f64 = 300.0;
const GOLD_BY_SQUARE: f64 = 0.6;

/// `Balance.bin`'s sale-cap parameters (`GoldXLev`, `GoldX2Lev`, `0x43C350`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caps {
    /// Gold per hero level (`GoldXLev`, default `300.0`).
    pub by_level: f64,
    /// Gold per squared hero level (`GoldX2Lev`, default `0.6`).
    pub by_square: f64,
}

impl Default for Caps {
    fn default() -> Self {
        Self {
            by_level: GOLD_BY_LEVEL,
            by_square: GOLD_BY_SQUARE,
        }
    }
}

impl Caps {
    /// Reads `GoldXLev` and `GoldX2Lev` from `balance`, keeping the original's defaults where
    /// absent.
    pub fn of(balance: Option<&Balance>) -> Self {
        let default = Self::default();
        let Some(b) = balance else {
            return default;
        };
        Self {
            by_level: b.f32("GoldXLev").map_or(default.by_level, f64::from),
            by_square: b.f32("GoldX2Lev").map_or(default.by_square, f64::from),
        }
    }
}

/// The trading skill's id (text 9420).
pub const TRADING: u8 = 21;

/// What an item of the price `price` fetches as the hero sells it (`buying` false) or costs as it
/// buys it, the hero of the level `level`, the trading skill's level `skill` and the charisma
/// `charisma`, at a place of the factor `factor` (1 but where the scripts change it), under the
/// balance's sale caps `caps`: the price over the factor `B`; the trade's cut
/// `k = 1 − (1 + t)^−e`, `t` 1/skill (10 without the skill) and `e = −ln 0.9 / ln 1.5`, so 0.46
/// untrained, 0.16 at the first level; a purchase `⌊(1 + k)·B⌋`; a sale `S = ⌊(1 − k)·B⌋` held
/// under `M = GoldX2Lev·(10·charisma/(level + 9))·level²/15 + 0.05·GoldXLev·level·(skill + 20)` as
/// `⌊S·M/(S + M)⌋`.
pub fn shown(
    price: i64,
    level: u32,
    skill: u32,
    charisma: f64,
    buying: bool,
    factor: f64,
    caps: Caps,
) -> i64 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a price of a few millions at most, which an f64 holds whole"
    )]
    let price = price as f64;
    let b = (price / factor).trunc();
    let t = if skill == 0 {
        10.0
    } else {
        1.0 / f64::from(skill)
    };
    // The single-precision 0.9 of the original's constant.
    let e = -f64::from(0.9_f32).ln() / 1.5_f64.ln();
    let k = 1.0 - (1.0 + t).powf(-e);
    let whole = |x: f64| {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a price truncated as the original's `_ftol` does"
        )]
        let x = x.trunc() as i64;
        x
    };
    if buying {
        return whole((1.0 + k) * b);
    }
    let sold = ((1.0 - k) * b).trunc();
    let (level, skill) = (f64::from(level), f64::from(skill));
    let most = caps.by_square * (10.0 * charisma / (level + 9.0)) * level * level / 15.0
        + (skill + 20.0) * level * caps.by_level * 0.05;
    let r = if sold.abs() <= 0.001 {
        10_000.0
    } else {
        most / sold
    };
    whole(sold * (1.0 - 1.0 / (r + 1.0)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use opensacred_data::tables::{BalanceValue, BalanceVariable};

    #[test]
    fn a_new_hero_sells_as_the_original_shows() {
        // Seen 2026-10-30 at the Seraphim's start (level 1, no trading): the small healing potion
        // of 400 at 125, the sword 7901 of 1120 at 200, the scroll 4097 of 600 at 155 and the rune
        // 5375 of 6 at 2.
        let caps = Caps::default();
        for (price, seen) in [(400, 125), (1120, 200), (600, 155), (6, 2)] {
            assert_eq!(shown(price, 1, 0, 15.0, false, 1.0, caps), seen, "{price}");
        }
        // The potion stands on an edge: a charisma of 10 fetches one less.
        assert_eq!(shown(400, 1, 0, 10.0, false, 1.0, caps), 124);
    }

    #[test]
    fn buying_costs_more_and_trading_narrows_the_cut() {
        let caps = Caps::default();
        assert_eq!(shown(400, 1, 0, 15.0, true, 1.0, caps), 585);
        assert!(shown(400, 10, 5, 20.0, true, 1.0, caps) < 585);
        assert!(
            shown(400, 10, 5, 20.0, false, 1.0, caps) > shown(400, 10, 0, 20.0, false, 1.0, caps)
        );
    }

    #[test]
    fn sale_caps_follow_gold_x_lev_and_gold_x2_lev_from_balance() {
        let mut bal_lev = Balance::default();
        bal_lev.variables.push(BalanceVariable {
            name: "GoldXLev".into(),
            offset: 0,
            value: BalanceValue::F32(600.0),
        });
        let mut bal_sq = Balance::default();
        bal_sq.variables.push(BalanceVariable {
            name: "GoldX2Lev".into(),
            offset: 0,
            value: BalanceValue::F32(2.4),
        });
        let caps_lev = Caps::of(Some(&bal_lev));
        let caps_sq = Caps::of(Some(&bal_sq));
        assert_eq!(caps_lev.by_level, 600.0);
        assert_eq!(caps_lev.by_square, 0.6);
        assert_eq!(caps_sq.by_level, 300.0);
        assert!((caps_sq.by_square - f64::from(2.4_f32)).abs() < 1e-9);
        assert_eq!(Caps::of(None), Caps::default());
        let base_sale = shown(50_000, 10, 0, 20.0, false, 1.0, Caps::default());
        let lev_sale = shown(50_000, 10, 0, 20.0, false, 1.0, caps_lev);
        let sq_sale = shown(50_000, 10, 0, 20.0, false, 1.0, caps_sq);
        assert_eq!(base_sale, 2732);
        assert_eq!(lev_sale, 4930);
        assert_eq!(sq_sale, 2833);
    }
}
