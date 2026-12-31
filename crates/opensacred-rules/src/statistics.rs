//! The hero's progression statistics and kill records (docs/re/character.md,
//! "The hovered lines and their panels"; docs/re/questbook.md, "The statistics' book"): the
//! play counters ([`Tally`]), the latest kills and per-type counts ([`Kills`], [`Kind`], [`Foe`]),
//! the level-up history ([`History`], [`LevelRecord`]), the difficulty wins ([`Wins`]), and the
//! hit-chance and share calculations ([`chance`], [`of_total`]).

use std::collections::{BTreeMap, VecDeque};

use serde::{Deserialize, Serialize};

use crate::drops::Difficulty;
use crate::fight::{Combat, Rules, hit_chance};

/// The counts' upper bound (`0x7FFFFFFF`, `0x424250`, `0x4246D0`).
pub const MOST: u32 = 0x7FFF_FFFF;

/// The latest kills kept (`+0x30A4`, 16 records).
pub const LATEST: usize = 16;

/// The latest kills listed in the statistics tab, newest first (`0x6DDCC0`, records 15 down to 6).
pub const LISTED: usize = 10;

/// The creature-type upper bound for per-type kill counts (`0x300`, `0x424250`).
pub const TYPES: u32 = 0x300;

/// The most-frequent creature types listed in the statistics tab (`0x424560`, `0x6DE2B0`).
pub const FREQUENT: usize = 4;

/// The exclusive level bound kept by a game's history (`0x424CA0`: levels 1 through 255).
pub const LEVELS: u32 = 0x100;

/// The upper bound on wins recorded per difficulty (`0x424CF0`).
pub const WINS_MOST: u8 = 254;

/// The scripts' `InfoPlayer` mode that counts a difficulty win (`0x4AE350` case 27).
pub const WIN: i32 = 27;

/// The player's statistics counters (`+0x56F0` to `+0x5700`): foes defeated (`0x424250`),
/// resurrections (`0x4246D0`), and seconds played while unpaused (`0x424A60`;
/// docs/decisions/interface.md, "Time played by the world's time"). Each count stops at [`MOST`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tally {
    /// Foes defeated by the hero or a hero-owned killer.
    pub kills: u32,
    /// Hero resurrections.
    pub rises: u32,
    /// Seconds played while unpaused.
    pub played: f64,
}

impl Tally {
    /// Records a foe defeated by the hero (`0x424250`), saturating at [`MOST`].
    pub fn killed(&mut self) {
        self.kills = self.kills.saturating_add(1).min(MOST);
    }

    /// Records a hero resurrection (`0x4246D0`), saturating at [`MOST`].
    pub fn rose(&mut self) {
        self.rises = self.rises.saturating_add(1).min(MOST);
    }

    /// Formats the time played as `H:MM:SS` (`%d:%.2d:%.2d`).
    pub fn played(&self) -> String {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "whole seconds played, positive, far below the integers' range"
        )]
        let seconds = self.played.max(0.0).floor() as u64;
        format!(
            "{}:{:02}:{:02}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        )
    }
}

/// The hero's kill records (`+0x30A4` and per-type counts from `+0`, `0x424250`): the latest
/// [`LATEST`] foes (newest last) and, for each creature type below [`TYPES`], its kill count,
/// highest level killed, and the hit chances at that level's first kill.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
// Named apart from `crate::regions::Kills`, which the save-layout test traces by struct name.
#[serde(rename = "HeroKills", default)]
pub struct Kills {
    latest: VecDeque<Foe>,
    types: BTreeMap<u32, Kind>,
}

/// Per-creature-type kill summary (`0x424250`): total count, highest level killed, and hit
/// chances in per cent at the first kill of that highest level.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
// Named apart from other saved `Kind` types, which the save-layout test traces by struct name.
#[serde(rename = "KillsOfType")]
pub struct Kind {
    /// Total kills of this creature type, up to [`MOST`].
    pub count: u32,
    /// Highest bronze-scale level killed.
    pub level: u32,
    /// Hero's chance to hit this creature at the first kill of `level`, in per cent.
    pub hit: u32,
    /// Creature's chance to hit the hero at the first kill of `level`, in per cent.
    pub its_hit: u32,
}

impl Kills {
    /// Records the kill of `foe` along with the hero's chance to hit (`hit`) and the foe's
    /// chance to hit (`its_hit`) at the kill (`0x424250`).
    pub fn record(&mut self, foe: Foe, (hit, its_hit): (u32, u32)) {
        if self.latest.len() == LATEST {
            self.latest.pop_front();
        }
        self.latest.push_back(foe);
        if foe.creature < TYPES {
            let kind = self.types.entry(foe.creature).or_default();
            kind.count = kind.count.saturating_add(1).min(MOST);
            if kind.level < foe.level {
                *kind = Kind {
                    level: foe.level,
                    hit,
                    its_hit,
                    ..*kind
                };
            }
        }
    }

    /// Returns the newest killed foe whose creature type is non-zero (`0x6A7390`, `0x424700`;
    /// docs/re/character.md, "The hovered lines and their panels").
    pub fn last_foe(&self) -> Option<Foe> {
        self.latest
            .iter()
            .rev()
            .find(|foe| foe.creature != 0)
            .copied()
    }

    /// Iterates up to [`LISTED`] newest foes, stopping at the first empty (`creature == 0`)
    /// record (`0x6DDCC0`, `0x6DDF8D`).
    pub fn latest(&self) -> impl Iterator<Item = &Foe> {
        self.latest
            .iter()
            .rev()
            .take(LISTED)
            .take_while(|foe| foe.creature != 0)
    }

    /// Returns up to [`FREQUENT`] most-killed non-zero creature types, sorted by descending count
    /// with lower creature type breaking ties (`0x424560`, `0x6DE2B0`).
    pub fn frequent(&self) -> Vec<(u32, Kind)> {
        let mut kinds: Vec<(u32, Kind)> = self
            .types
            .iter()
            .filter(|&(&creature, _)| creature != 0)
            .map(|(&creature, &kind)| (creature, kind))
            .collect();
        kinds.sort_by_key(|&(creature, kind)| (std::cmp::Reverse(kind.count), creature));
        kinds.truncate(FREQUENT);
        kinds
    }
}

/// A single level's snapshot in the hero's history (`0x424CA0`, 36 bytes): gold, each damage
/// kind's whole mean, and each whole resistance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelRecord {
    /// Gold carried at the snapshot.
    pub gold: u32,
    /// Whole mean per-hit damage for each of the four damage kinds.
    pub damages: [u32; 4],
    /// Whole resistance for each of the four damage kinds.
    pub resistances: [u32; 4],
}

impl LevelRecord {
    /// Snapshots `damage` (each kind's least and most), `resistance`, and `gold`: each damage
    /// bound is multiplied by `share` (a half with two weapons, whole otherwise;
    /// docs/decisions/interface.md, "Damage whole where a strike deals it whole"), rounded with
    /// `+ 0.5` and truncated, then averaged by integer division (`⌊(l + m)/2⌋`); each resistance
    /// is truncated (`0x57E160`, `0x57F150`–`0x57F3AF`, `0x424870`).
    pub fn of(damage: [[f32; 2]; 4], resistance: [f32; 4], gold: u32, share: f32) -> Self {
        let round = |value: f32| whole(value * share + 0.5);
        Self {
            gold,
            damages: damage.map(|[least, most]| (round(least) + round(most)) / 2),
            resistances: resistance.map(whole),
        }
    }

    /// Sum of all four damage kinds (the history graph's red line).
    pub fn damage(&self) -> u32 {
        self.damages.iter().sum()
    }

    /// Sum of all four resistances (the history graph's blue line).
    pub fn resistance(&self) -> u32 {
        self.resistances.iter().sum()
    }
}

/// The hero's per-level progression history (`+0x32E4` and highest count `+0x56E8`, `0x424CA0`,
/// `0x57F150`–`0x57F3AF`): records one [`LevelRecord`] per level passed from `1` up to
/// [`LEVELS`] − 1.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct History {
    levels: Vec<LevelRecord>,
}

impl History {
    /// Records `record` for every level in `from.max(1)..to.min(LEVELS)` (`0x424CA0`).
    pub fn rise(&mut self, from: u32, to: u32, record: LevelRecord) {
        for level in from.max(1)..to.min(LEVELS) {
            let Ok(index) = usize::try_from(level - 1) else {
                continue;
            };
            if self.levels.len() <= index {
                self.levels.resize(index + 1, LevelRecord::default());
            }
            self.levels[index] = record;
        }
    }

    /// Returns the graph points: all kept level records followed by the current snapshot `now`
    /// (`0x6DE710`, `0x424870`).
    pub fn points(&self, now: LevelRecord) -> Vec<LevelRecord> {
        let mut points = self.levels.clone();
        points.push(now);
        points
    }
}

/// The hero's win counts per difficulty, bronze first (`+0x5704 + d`, `0x424CF0`, `0x615550`,
/// `0x6F4F20`; docs/re/fight.md, "What opens the levels"), each capped at [`WINS_MOST`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wins(pub [u8; 5]);

impl Wins {
    /// Increments the win count for `difficulty`, capping at [`WINS_MOST`] (`0x424CF0`).
    pub fn win(&mut self, difficulty: Difficulty) {
        if let Some(count) = self.0.get_mut(difficulty.index()) {
            *count = count.saturating_add(1).min(WINS_MOST);
        }
    }
}

/// A killed foe record kept in [`Kills`] (`0x424250`, `0x24` bytes at `+0x30A4`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Foe {
    /// Creature type id (`0` marks an empty sentinel slot).
    pub creature: u32,
    /// Custom `sdk_REFKEY` text hash (`+0x04`, `0x44A1C0`), or `0` to fall back to `creature`.
    #[serde(default)]
    pub name: u32,
    /// Level mapped onto the bronze difficulty scale (`0x5522D0`).
    pub level: u32,
    /// Maximum health at the time of the kill (**seen**).
    pub health: u32,
    /// Attack value scaled by its getter factor and truncated (`0x424250`, `0x5348BA`).
    pub attack: f32,
    /// Defence value scaled by its getter factor and truncated (`0x424250`, `0x5348BA`).
    pub defence: f32,
    /// Sum of each kind's upper damage (or lower where upper is at most `0.001`, `0x564800`).
    pub damage: f32,
    /// Sum of all four resistances (`0x553A00`).
    pub resistance: f32,
    /// Each damage kind's share of `damage` scaled to `0..=255` (`0x564470`).
    pub damage_shares: [u32; 4],
    /// Each resistance kind's share of `resistance` scaled to `0..=255` (`0x564740`).
    pub resistance_shares: [u32; 4],
}

impl Foe {
    /// Builds a killed-foe record from `creature`, custom `name` key, `(level, most_health)`,
    /// its `combat` snapshot, its getter multipliers `[aw, vw]` (`Rules::getters`), and `rules`
    /// (`0x424250`, `0x5348BA`, `0x5522D0`, `0x553A00`, `0x564800`).
    pub fn of(
        creature: u32,
        name: u32,
        (level, most): (u32, u32),
        combat: &Combat,
        [aw, vw]: [f32; 2],
        rules: &Rules,
    ) -> Self {
        let damages = combat
            .damage
            .map(|[least, most]| if most <= 0.001 { least } else { most });
        Self {
            creature,
            name,
            level: rules.on_bronze(level),
            health: most,
            attack: (combat.attack * aw).trunc(),
            defence: (combat.defence * vw).trunc(),
            damage: damages.iter().sum(),
            resistance: combat.resistance.iter().sum(),
            damage_shares: of_total(damages),
            resistance_shares: of_total(combat.resistance),
        }
    }
}

/// Whole hit chance in per cent of `attack` against `defence`, capped at 100 (`0x424000`,
/// `0x43EEE0`).
pub fn chance(attack: f32, defence: f32) -> u32 {
    whole((hit_chance(attack, defence) * 100.0).min(100.0))
}

/// Each element's share of `values`'s sum scaled to `0..=255`, `⌊v/s·255⌋` (`0x564470`, float
/// `255.0` at `0x890908`), or all zeros when the sum is at most zero.
pub fn of_total(values: [f32; 4]) -> [u32; 4] {
    let sum: f32 = values.iter().sum();
    values.map(|v| {
        if sum <= 0.0 {
            return 0;
        }
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a share of 0 to 255"
        )]
        let share = (v / sum * 255.0).clamp(0.0, 255.0) as u32;
        share
    })
}

/// Truncates a non-negative `f32` to `u32`, clamping negatives to `0`.
fn whole(value: f32) -> u32 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a fight statistic, non-negative and far below u32::MAX"
    )]
    let whole = value.max(0.0) as u32;
    whole
}

#[cfg(test)]
mod tests {
    use opensacred_data::tables::{Balance, BalanceValue, BalanceVariable};

    use super::*;

    fn foe(creature: u32, level: u32) -> Foe {
        Foe {
            creature,
            level,
            ..Foe::default()
        }
    }

    #[test]
    fn tally_saturates_at_most_and_formats_playtime() {
        let mut tally = Tally {
            kills: MOST - 1,
            rises: MOST - 1,
            played: -10.0,
        };
        assert_eq!(tally.played(), "0:00:00");
        tally.killed();
        assert_eq!(tally.kills, MOST);
        tally.killed();
        assert_eq!(tally.kills, MOST);
        tally.rose();
        assert_eq!(tally.rises, MOST);
        tally.rose();
        assert_eq!(tally.rises, MOST);

        let mut fresh = Tally::default();
        fresh.killed();
        fresh.rose();
        assert_eq!((fresh.kills, fresh.rises), (1, 1));
        fresh.played = 30.9;
        assert_eq!(fresh.played(), "0:00:30");
        fresh.played = 2.0 * 3600.0 + 15.0 * 60.0 + 42.0;
        assert_eq!(fresh.played(), "2:15:42");
        fresh.played = 3.0 * 3600.0 + 7.0 * 60.0 + 5.0;
        assert_eq!(fresh.played(), "3:07:05");
    }

    #[test]
    fn kills_track_latest_sentinel_type_bounds_and_frequent_order() {
        let mut kills = Kills::default();
        assert_eq!(kills.last_foe(), None);

        // Creature 0 is recorded in the ring but ignored by `last_foe` and `frequent`.
        kills.record(foe(0, 1), (50, 50));
        assert_eq!(kills.last_foe(), None);
        assert!(kills.frequent().is_empty());

        let goblin = foe(76, 2);
        kills.record(goblin, (70, 27));
        assert_eq!(kills.last_foe(), Some(goblin));
        // Higher level replaces level and hit chances; equal or lower level keeps first kill.
        kills.record(foe(76, 3), (66, 32));
        kills.record(foe(76, 3), (60, 40));
        kills.record(foe(76, 1), (99, 1));
        // Creature 0 after a real kill leaves `last_foe` intact.
        kills.record(foe(0, 5), (50, 50));
        assert_eq!(kills.last_foe(), Some(foe(76, 1)));

        kills.record(foe(50, 1), (90, 10));
        kills.record(foe(40, 1), (90, 10));
        assert_eq!(
            kills.frequent()[0],
            (
                76,
                Kind {
                    count: 4,
                    level: 3,
                    hit: 66,
                    its_hit: 32,
                }
            )
        );
        // Tie-break by lower creature id first.
        assert_eq!(kills.frequent()[1].0, 40);
        assert_eq!(kills.frequent()[2].0, 50);
        // `latest` stops at the creature-0 sentinel between 76 and 50/40.
        let latest_ids: Vec<u32> = kills.latest().map(|f| f.creature).collect();
        assert_eq!(latest_ids, [40, 50]);

        // Boundary at `TYPES`: 767 is counted, 768 is not.
        kills.record(foe(TYPES - 1, 1), (55, 45));
        kills.record(foe(TYPES, 1), (55, 45));
        assert!(kills.types.contains_key(&(TYPES - 1)));
        assert!(!kills.types.contains_key(&TYPES));

        // Ring caps at `LATEST` (16) and `latest()` yields `LISTED` (10), `frequent()` caps at 4.
        for i in 0..20 {
            kills.record(foe(100 + i, 1), (50, 50));
        }
        assert_eq!(kills.latest.len(), LATEST);
        assert_eq!(kills.latest.front().map(|f| f.creature), Some(104));
        assert_eq!(kills.latest().count(), LISTED);
        assert_eq!(kills.frequent().len(), FREQUENT);

        // Per-type count saturates at `MOST`.
        kills.types.insert(
            77,
            Kind {
                count: MOST - 1,
                level: 1,
                hit: 50,
                its_hit: 50,
            },
        );
        kills.record(foe(77, 1), (50, 50));
        assert_eq!(kills.types[&77].count, MOST);
        kills.record(foe(77, 1), (50, 50));
        assert_eq!(kills.types[&77].count, MOST);
    }

    #[test]
    fn level_record_and_history_bounds_match_original() {
        let now = LevelRecord::of(
            [[30.2, 33.0], [10.6, 12.4], [0.0; 2], [0.0; 2]],
            [2.65, 2.14, 1.82, 2.07],
            99,
            1.0,
        );
        // Kind 0: (30 + 33) / 2 = 31; Kind 1: (11 + 12) / 2 = 11; gold = 99; resistances = [2,2,1,2].
        assert_eq!(now.gold, 99);
        assert_eq!(now.damages, [31, 11, 0, 0]);
        assert_eq!(now.resistances, [2, 2, 1, 2]);
        assert_eq!((now.damage(), now.resistance()), (42, 7));

        // Dual-wield share 0.5: 15.1 -> 15, 16.5 -> 17, mean 16; negative values clamp to 0.
        let two = LevelRecord::of(
            [[30.2, 33.0], [-5.0, -2.0], [0.0; 2], [0.0; 2]],
            [-1.5, 2.9, 0.0, 0.0],
            0,
            0.5,
        );
        assert_eq!(two.damages, [16, 0, 0, 0]);
        assert_eq!(two.resistances, [0, 2, 0, 0]);

        let rec = |gold| LevelRecord {
            gold,
            damages: [31, 0, 0, 0],
            resistances: [2, 2, 1, 0],
        };
        let mut history = History::default();
        assert_eq!(history.points(rec(1)), [rec(1)]);
        // `from = 0` clamps to level 1; levels 1 and 2 receive rec(10).
        history.rise(0, 3, rec(10));
        history.rise(3, 4, rec(20));
        assert_eq!(
            history
                .points(rec(30))
                .iter()
                .map(|p| p.gold)
                .collect::<Vec<_>>(),
            [10, 10, 20, 30]
        );
        // Overwriting an earlier slot does not shrink `levels`.
        history.rise(1, 2, rec(15));
        assert_eq!(
            history
                .points(rec(30))
                .iter()
                .map(|p| p.gold)
                .collect::<Vec<_>>(),
            [15, 10, 20, 30]
        );
        // Levels >= 256 are never written (`LEVELS = 256` -> max index 254, len 255).
        history.rise(254, 260, rec(99));
        assert_eq!(history.levels.len(), 255);
        assert_eq!(history.levels[253].gold, 99);
        assert_eq!(history.levels[254].gold, 99);
    }

    #[test]
    fn wins_increment_per_difficulty_up_to_254() {
        let mut wins = Wins::default();
        wins.win(Difficulty::Silver);
        wins.win(Difficulty::Silver);
        wins.win(Difficulty::Gold);
        wins.win(Difficulty::Platinum);
        wins.win(Difficulty::Niobium);
        assert_eq!(wins.0, [0, 2, 1, 1, 1]);

        let mut capped = Wins([WINS_MOST - 1, 0, 0, 0, 0]);
        capped.win(Difficulty::Bronze);
        assert_eq!(capped.0[0], WINS_MOST);
        capped.win(Difficulty::Bronze);
        assert_eq!(capped.0[0], WINS_MOST);
    }

    #[test]
    fn foe_of_chance_and_of_total_match_original_formulas() {
        let balance = Balance {
            variables: vec![
                BalanceVariable {
                    name: "BaseOffLevel".to_owned(),
                    offset: 0,
                    value: BalanceValue::I32s(vec![1, 3, 5, 8, 8, 0]),
                },
                BalanceVariable {
                    name: "OffLevelProz".to_owned(),
                    offset: 24,
                    value: BalanceValue::I32s(vec![9, 14, 20, 25, 25, 0]),
                },
            ],
            ..Balance::default()
        };
        let silver = Rules::at(Some(&balance), Difficulty::Silver);
        let mut combat = crate::fight::combat(
            &crate::fight::Base::default(),
            1,
            Default::default(),
            &[],
            &silver,
        );
        combat.attack = 25.5;
        combat.defence = 18.4;
        // Kind 0 uses upper (`> 0.001`), kind 1 hits exact boundary `0.001` -> uses lower,
        // kind 2 has `0.002` -> uses upper (`0.002`), kind 3 is zero.
        combat.damage = [[10.0, 30.0], [10.0, 0.001], [50.0, 0.002], [0.0, 0.0]];
        combat.resistance = [20.0, 60.0, 0.0, 0.0];
        let recorded = Foe::of(76, 1234, (5, 120), &combat, [1.5, 1.25], &silver);
        assert_eq!(recorded.creature, 76);
        assert_eq!(recorded.name, 1234);
        assert_eq!(recorded.level, silver.on_bronze(5));
        assert_eq!(recorded.health, 120);
        // 25.5 * 1.5 = 38.25 -> 38.0; 18.4 * 1.25 = 23.0.
        assert_eq!(recorded.attack, 38.0);
        assert_eq!(recorded.defence, 23.0);
        // damages = [30.0, 10.0, 0.002, 0.0] -> sum 40.002.
        assert!((recorded.damage - 40.002).abs() < 1e-4);
        assert_eq!(recorded.resistance, 80.0);
        assert_eq!(recorded.damage_shares, of_total([30.0, 10.0, 0.002, 0.0]));
        assert_eq!(recorded.resistance_shares, [63, 191, 0, 0]);

        assert_eq!(of_total([30.0, 10.0, 0.0, 0.0]), [191, 63, 0, 0]);
        assert_eq!(of_total([0.0; 4]), [0; 4]);
        assert_eq!(of_total([-10.0, 0.0, 0.0, 0.0]), [0; 4]);
        assert_eq!(of_total([-5.0, 10.0, 0.0, 0.0]), [0, 255, 0, 0]);

        assert_eq!(chance(50.0, 50.0), 50);
        assert_eq!(chance(100.0, 0.0), 99);
        assert_eq!(chance(1_000_000.0, 0.002), 100);
        assert_eq!(chance(-10.0, 5.0), 100);
        assert_eq!(chance(0.0, 100.0), 0);
    }
}
