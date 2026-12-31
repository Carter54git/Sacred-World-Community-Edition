//! The land explored (docs/re/maps.md, "The lens and the fog of war"; #1568): each sector's
//! bitmap of 32 × 32 bits, a bit for 2 × 2 of its cells (the sector's `+0x180`), which the lens
//! of the world map and the overview map show as their fog of war, and the stamps of cells about
//! the hero that set its bits as it steps into a cell (`0x5997C0`): a disc 29 cells across by
//! day, 15 at night, and a smaller patch in a dungeon. And the sectors that the world map's
//! layers follow ([`Sectors`]): those seen and those entered, and the frontier of the land walked.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

/// A sector's cells along each side, and its bitmap's bytes: 32 rows of 4 (`0x622B10`).
pub const SECTOR_CELLS: i32 = 64;
const ROW_BYTES: usize = 4;
pub const BYTES: usize = 32 * ROW_BYTES;
/// The world's cells along each side, below which a cell is explored (`0x638E00`).
const WORLD_CELLS: i32 = 8192;

/// A stamp of cells about the hero (`0x5997C0`): by day (`0x8915CC`, 616 cells), at night, 22:21
/// to 03:19 (`0x41BAB0`, `0x891328`, 145 cells), or in a dungeon (`0x891409`, 67 cells).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stamp {
    Day,
    Night,
    Dungeon,
}

/// Each stamp's rows from its first row's offset down, each its first and last cells' offsets
/// across, as the original's masks hold them (rasterised discs with their own unevenness).
const DAY: (i32, [(i8, i8); 29]) = (
    -14,
    [
        (-4, 4),
        (-6, 6),
        (-7, 7),
        (-8, 8),
        (-9, 9),
        (-10, 10),
        (-10, 10),
        (-11, 11),
        (-11, 11),
        (-12, 12),
        (-12, 12),
        (-13, 13),
        (-13, 13),
        (-14, 14),
        (-14, 14),
        (-14, 14),
        (-13, 13),
        (-13, 13),
        (-12, 12),
        (-12, 12),
        (-11, 11),
        (-11, 10),
        (-11, 10),
        (-10, 10),
        (-9, 9),
        (-8, 8),
        (-7, 6),
        (-6, 6),
        (-4, 4),
    ],
);
const NIGHT: (i32, [(i8, i8); 15]) = (
    -7,
    [
        (0, 0),
        (-3, 3),
        (-4, 4),
        (-5, 5),
        (-5, 5),
        (-6, 6),
        (-6, 6),
        (-7, 7),
        (-6, 6),
        (-6, 6),
        (-5, 5),
        (-5, 5),
        (-4, 4),
        (-3, 3),
        (0, 0),
    ],
);
const DUNGEON: (i32, [(i8, i8); 10]) = (
    -5,
    [
        (0, 1),
        (-2, 3),
        (-3, 3),
        (-3, 4),
        (-4, 5),
        (-4, 5),
        (-3, 4),
        (-3, 4),
        (-2, 3),
        (0, 1),
    ],
);

impl Stamp {
    /// The stamp at the minute of the day `minute` (`0x41BAB0`: night from 22:21 to 03:19,
    /// `t < 200` or `t > 1340`), or in a dungeon (the renderer's `+0x9E0C`).
    pub fn at(minute: u32, dungeon: bool) -> Self {
        if dungeon {
            Self::Dungeon
        } else if !(200..=1340).contains(&(minute % 1440)) {
            Self::Night
        } else {
            Self::Day
        }
    }

    /// Its rows: the first row's offset and each row's first and last cells' offsets.
    fn rows(self) -> (i32, &'static [(i8, i8)]) {
        match self {
            Self::Day => (DAY.0, &DAY.1),
            Self::Night => (NIGHT.0, &NIGHT.1),
            Self::Dungeon => (DUNGEON.0, &DUNGEON.1),
        }
    }

    /// The cells' offsets it covers.
    pub fn cells(self) -> impl Iterator<Item = (i32, i32)> {
        let (first, rows) = self.rows();
        rows.iter()
            .zip(first..)
            .flat_map(|(&(from, to), dy)| (i32::from(from)..=i32::from(to)).map(move |dx| (dx, dy)))
    }
}

/// The sector of a cell, and the cell's bit in its bitmap: its byte and its bit (`0x622B10`: the
/// bit `(dx >> 1) & 7` of the byte `(dy >> 1) · 4 + (dx >> 4)`).
fn place((x, y): (i32, i32)) -> Option<((u16, u16), usize, u8)> {
    if !(0..WORLD_CELLS).contains(&x) || !(0..WORLD_CELLS).contains(&y) {
        return None;
    }
    let sector = (
        u16::try_from(x / SECTOR_CELLS).ok()?,
        u16::try_from(y / SECTOR_CELLS).ok()?,
    );
    let (dx, dy) = (
        usize::try_from(x % SECTOR_CELLS).ok()?,
        usize::try_from(y % SECTOR_CELLS).ok()?,
    );
    let byte = (dy >> 1) * ROW_BYTES + (dx >> 4);
    let bit = u8::try_from((dx >> 1) & 7).ok()?;
    Some((sector, byte, bit))
}

/// The sectors' bitmaps of the land explored, by sector; a sector never stamped holds none.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Explored(BTreeMap<(u16, u16), Vec<u8>>);

impl Explored {
    /// The cells of `stamp` about the cell `cell` explored (`0x5997C0`).
    pub fn stamp(&mut self, cell: (i32, i32), stamp: Stamp) {
        for (dx, dy) in stamp.cells() {
            let Some((sector, byte, bit)) = place((cell.0 + dx, cell.1 + dy)) else {
                continue;
            };
            let bits = self.0.entry(sector).or_insert_with(|| vec![0; BYTES]);
            if let Some(byte) = bits.get_mut(byte) {
                *byte |= 1 << bit;
            }
        }
    }

    /// Whether the cell `cell` is explored (`0x638E60`).
    pub fn explored(&self, cell: (i32, i32)) -> bool {
        place(cell).is_some_and(|(sector, byte, bit)| {
            self.0
                .get(&sector)
                .and_then(|bits| bits.get(byte))
                .is_some_and(|byte| byte & (1 << bit) != 0)
        })
    }

    /// Whether the bit (`column`, `row`), 2 × 2 cells, of the sector `sector`'s bitmap is set:
    /// the texel of its fog (`0x638F30`).
    pub fn bit(&self, sector: (u16, u16), column: usize, row: usize) -> bool {
        self.0
            .get(&sector)
            .and_then(|bits| bits.get(row * ROW_BYTES + column / 8))
            .is_some_and(|byte| byte & (1 << (column % 8)) != 0)
    }

    /// Whether the sector `sector` holds a bitmap.
    pub fn holds(&self, sector: (u16, u16)) -> bool {
        self.0.contains_key(&sector)
    }

    /// The sector `sector`'s explored bitmap of [`BYTES`] bytes, if any cell in it has been
    /// stamped.
    pub fn bits(&self, sector: (u16, u16)) -> Option<&[u8]> {
        self.0.get(&sector).map(Vec::as_slice)
    }

    /// Merges a raw [`BYTES`]-byte explored bitmap for `sector` (`0x622BA0`, `0x606A80`;
    /// docs/re/underworld.md, "What the hero's file carries"), keeping any already-explored bits.
    /// Returns `true` when `bits` has length [`BYTES`] and carries at least one non-zero byte.
    pub fn insert_sector(&mut self, sector: (u16, u16), bits: &[u8]) -> bool {
        if bits.len() != BYTES || !bits.iter().any(|&b| b != 0) {
            return false;
        }
        let dst = self.0.entry(sector).or_insert_with(|| vec![0; BYTES]);
        for (d, &s) in dst.iter_mut().zip(bits) {
            *d |= s;
        }
        true
    }

    /// Merges every non-zero sector bitmap from `other` into `self` (`0x622BA0`).
    pub fn merge(&mut self, other: &Self) {
        for (&sector, bits) in &other.0 {
            self.insert_sector(sector, bits);
        }
    }

    /// Marks every cell of `sector` explored (all [`BYTES`] bytes `0xFF`).
    pub fn reveal_sector(&mut self, sector: (u16, u16)) {
        self.0.insert(sector, vec![0xFF; BYTES]);
    }

    /// Every stored sector and its [`BYTES`]-byte explored bitmap.
    pub fn sectors(&self) -> impl Iterator<Item = ((u16, u16), &[u8])> + '_ {
        self.0
            .iter()
            .map(|(&sector, bits)| (sector, bits.as_slice()))
    }
}

/// The blocks of dungeon sectors that are not hidden, their columns' and rows' bounds (`0x6238C0`;
/// docs/re/interface.md, "The markers"): the columns 2 to 11 of the rows 26 to 33, and 40 to 47 of
/// the rows 1 to 8.
const SHOWN_BLOCKS: [((u32, u32), (u32, u32)); 2] = [((2, 11), (26, 33)), ((40, 47), (1, 8))];

/// Whether the sector `sector`, a dungeon's where `dungeon` (its `+0x2E` bit 2, `sectors.keyx`'s
/// `+0x1CC`), is hidden (`0x6238C0`): every dungeon's sector outside the two [`SHOWN_BLOCKS`],
/// 2,359 of the world's 2,428 (docs/re/interface.md, "The markers"), which the world map's lens
/// draws black (docs/re/questbook.md, "The lens's ground", #3479).
pub fn hidden((x, y): (u32, u32), dungeon: bool) -> bool {
    dungeon
        && !SHOWN_BLOCKS.iter().any(|&((left, right), (top, bottom))| {
            (left..=right).contains(&x) && (top..=bottom).contains(&y)
        })
}

/// The frontier's grid's sectors along each side (the world's `+0xB73C`, 100 × 100).
const GRID: i32 = 100;
/// A sector's eight neighbours in the frontier's order, (x, y) offsets: the row above from the
/// left, the row's two, the row below (`0x6333F0`).
pub const NEIGHBOURS: [(i32, i32); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

/// The sector of the world's default view, about which a new game's first walk runs before the
/// walk about the hero (`sectors.keyx`'s header `+0x10`, `+0x14`, kept by `0x638160`; `0x60DB60`,
/// `0x62A5C0`; docs/re/spawning.md, "The new game's first walk").
pub const DEFAULT_VIEW: (u16, u16) = (33, 39);

/// The sectors that the world map's layers follow (the sector's `+0x30`): seen (`0x400`), set on
/// the sector the hero enters and its eight neighbours (`0x6263B0`), entered (`0x20000`), set on
/// the sector the hero walks into, and visited (`0x1000`), set both on entry and when importing a
/// hero's `0xCD` explored bitmaps (`0x622BA0`, `0x4249C0`; docs/re/underworld.md, "What the
/// hero's file carries").
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sectors {
    seen: BTreeSet<(u16, u16)>,
    entered: BTreeSet<(u16, u16)>,
    #[serde(default)]
    visited: BTreeSet<(u16, u16)>,
}

impl Sectors {
    /// A new game's, whose first walk has entered the sector of the world's default view
    /// ([`DEFAULT_VIEW`]).
    pub fn new_game() -> Self {
        let mut sectors = Self::default();
        sectors.enter(DEFAULT_VIEW);
        sectors
    }

    /// The hero entering the sector `sector`.
    pub fn enter(&mut self, sector: (u16, u16)) {
        self.entered.insert(sector);
        self.visited.insert(sector);
        let (x, y) = (i32::from(sector.0), i32::from(sector.1));
        for dy in -1..=1 {
            for dx in -1..=1 {
                if let (Ok(x), Ok(y)) = (u16::try_from(x + dx), u16::try_from(y + dy)) {
                    self.seen.insert((x, y));
                }
            }
        }
    }

    /// Marks `sector` visited (`+0x30 |= 0x1000`, `0x622BA0`) without marking it seen (`0x400`)
    /// or entered (`0x20000`), as importing section `0xCD` does.
    pub fn visit(&mut self, sector: (u16, u16)) {
        self.visited.insert(sector);
    }

    /// Whether `sector` has its visited bit (`0x1000`) set, either by entering it or by
    /// importing explored land from a hero file.
    pub fn visited(&self, sector: (u16, u16)) -> bool {
        self.visited.contains(&sector) || self.entered.contains(&sector)
    }

    /// Whether the sector `sector` has been seen.
    pub fn seen(&self, sector: (u16, u16)) -> bool {
        self.seen.contains(&sector)
    }

    /// The areas initialised, whose people the world map and the lens show (the areas' table's
    /// `+8` bit 0, which `0x61DED0` sets as a sector of the area first runs its `Init`): the area
    /// of each sector seen, by `area`.
    pub fn initialised(&self, area: impl Fn((u16, u16)) -> Option<u8>) -> BTreeSet<u8> {
        self.seen
            .iter()
            .filter_map(|&sector| area(sector))
            .collect()
    }

    /// Whether the sector `sector` has been entered.
    pub fn entered(&self, sector: (u16, u16)) -> bool {
        self.entered.contains(&sector)
    }

    /// How many sectors have been visited: the player's statistics' sectors visited (`+0x56EC`,
    /// one more as a sector is first visited, `0x4249C0` from `0x622AE0` and `0x622BA0`).
    pub fn entered_count(&self) -> usize {
        self.entered.union(&self.visited).count()
    }

    /// The frontier of the land walked (`0x6331D0`, `0x6333F0`): each sector not entered beside
    /// one entered, its row from 1 and its column from 0 below 100, and the bits of its entered
    /// neighbours in [`NEIGHBOURS`]' order.
    pub fn frontier(&self) -> Vec<((u16, u16), u8)> {
        self.frontier_filtered(|_| false, |_| true)
    }

    /// The frontier of the land walked (`0x6331D0`, `0x6333F0`), filtered by the world's sectors:
    /// dungeon sectors (`dungeon`, `0x622E20`, `0x6332A2`–`0x6332A9`) do not contribute to the
    /// frontier, and non-existent neighbour sectors (`!exists`, `0x633367`–`0x63338A`) are
    /// omitted.
    pub fn frontier_filtered(
        &self,
        dungeon: impl Fn((u16, u16)) -> bool,
        exists: impl Fn((u16, u16)) -> bool,
    ) -> Vec<((u16, u16), u8)> {
        let mut sectors = std::collections::BTreeSet::new();
        for &(x, y) in &self.entered {
            if dungeon((x, y)) {
                continue;
            }
            for (dx, dy) in NEIGHBOURS {
                let (nx, ny) = (i32::from(x) + dx, i32::from(y) + dy);
                if (0..GRID).contains(&nx) && (1..GRID).contains(&ny) {
                    let (Ok(nx), Ok(ny)) = (u16::try_from(nx), u16::try_from(ny)) else {
                        continue;
                    };
                    if exists((nx, ny)) {
                        sectors.insert((nx, ny));
                    }
                }
            }
        }
        sectors
            .into_iter()
            .filter_map(|sector @ (x, y)| {
                if self.entered(sector) {
                    return None;
                }
                let (x, y) = (i32::from(x), i32::from(y));
                let bits = NEIGHBOURS
                    .iter()
                    .enumerate()
                    .filter(|&(_, &(dx, dy))| {
                        let (nx, ny) = (x + dx, y + dy);
                        u16::try_from(nx)
                            .ok()
                            .zip(u16::try_from(ny).ok())
                            .is_some_and(|neighbour| !dungeon(neighbour) && self.entered(neighbour))
                    })
                    .fold(0_u8, |bits, (k, _)| bits | 1 << k);
                Some((sector, bits))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dungeons_sector_is_hidden_but_in_the_two_blocks() {
        assert!(hidden((92, 16), true));
        assert!(!hidden((92, 16), false));
        // The blocks' corners and their sides' neighbours.
        for shown in [(2, 26), (11, 33), (40, 1), (47, 8)] {
            assert!(!hidden(shown, true), "{shown:?}");
        }
        for beside in [
            (1, 26),
            (12, 33),
            (2, 25),
            (11, 34),
            (39, 1),
            (48, 8),
            (40, 0),
            (47, 9),
        ] {
            assert!(hidden(beside, true), "{beside:?}");
        }
    }

    #[test]
    fn a_sector_entered_is_seen_with_its_neighbours_and_its_frontier_points_at_it() {
        let mut sectors = Sectors::default();
        sectors.enter((50, 39));
        assert!(sectors.entered((50, 39)) && !sectors.entered((51, 39)));
        assert!(sectors.seen((49, 38)) && sectors.seen((51, 40)) && !sectors.seen((52, 39)));
        let frontier = sectors.frontier();
        assert_eq!(frontier.len(), 8);
        // The sector right of it sees it as its neighbour on the left (the bit 3); the one below
        // and right as its neighbour above and left (the bit 0).
        assert!(frontier.contains(&((51, 39), 1 << 3)));
        assert!(frontier.contains(&((51, 40), 1)));
        // A second sector entered beside it: neither is on the frontier, the shared neighbours
        // see both.
        sectors.enter((51, 39));
        let frontier = sectors.frontier();
        assert!(!frontier.iter().any(|(sector, _)| *sector == (51, 39)));
        assert!(frontier.contains(&((51, 40), 1 | 1 << 1)));
    }

    #[test]
    fn frontier_filtered_skips_dungeon_sectors_and_missing_neighbours() {
        let mut sectors = Sectors::default();
        // Entering a dungeon sector emits no frontier entries.
        sectors.enter((40, 2));
        assert!(
            sectors
                .frontier_filtered(|s| s == (40, 2), |_| true)
                .is_empty()
        );

        // Entering an overworld sector emits frontier entries only for existing neighbours, and
        // an adjacent entered dungeon sector contributes no bit to shared neighbours.
        sectors.enter((50, 39));
        sectors.enter((52, 39));
        let is_dungeon = |s| s == (40, 2) || s == (52, 39);
        let exists = |s| s != (49, 39);
        let frontier = sectors.frontier_filtered(is_dungeon, exists);
        assert!(!frontier.iter().any(|(s, _)| *s == (49, 39)));
        assert!(!frontier.iter().any(|(s, _)| s.0 == 40 || s.0 == 41));
        assert_eq!(
            frontier.iter().find(|(s, _)| *s == (51, 39)).copied(),
            Some(((51, 39), 1 << 3)),
            "only the overworld neighbour (50, 39), not dungeon (52, 39), sets a bit on (51, 39)"
        );

        // Grid boundaries: row 0 and columns/rows >= 100 are excluded even when `exists` is true.
        let mut edge = Sectors::default();
        edge.enter((0, 1));
        edge.enter((99, 99));
        let edge_frontier = edge.frontier_filtered(|_| false, |_| true);
        assert!(
            edge_frontier
                .iter()
                .all(|&((x, y), _)| x < 100 && (1..100).contains(&y)),
            "{edge_frontier:?}"
        );
        assert!(!edge_frontier.iter().any(|(s, _)| s.1 == 0));
        assert!(!edge_frontier.iter().any(|(s, _)| s.0 >= 100 || s.1 >= 100));
    }

    #[test]
    fn the_areas_initialised_are_those_of_the_sectors_seen() {
        // Two areas split at the column 50, and the sectors below the row 40 of none.
        let area = |(x, y): (u16, u16)| (y <= 40).then_some(if x < 50 { 3 } else { 7 });
        let mut sectors = Sectors::default();
        sectors.enter((48, 42));
        assert!(sectors.initialised(area).is_empty());
        sectors.enter((48, 40));
        assert_eq!(sectors.initialised(area), [3].into());
        sectors.enter((50, 38));
        assert_eq!(sectors.initialised(area), [3, 7].into());
    }

    #[test]
    fn a_new_games_first_walk_enters_the_default_views_sector() {
        let sectors = Sectors::new_game();
        assert!(sectors.entered(DEFAULT_VIEW) && sectors.entered_count() == 1);
        assert!(sectors.seen((32, 38)) && sectors.seen((34, 40)) && !sectors.seen((35, 39)));
    }

    #[test]
    fn the_stamps_cover_their_cells() {
        assert_eq!(Stamp::Day.cells().count(), 616);
        assert_eq!(Stamp::Night.cells().count(), 145);
        assert_eq!(Stamp::Dungeon.cells().count(), 67);
        assert!(Stamp::Day.cells().any(|cell| cell == (14, 0)));
        assert!(!Stamp::Day.cells().any(|cell| cell == (14, -14)));
    }

    #[test]
    fn night_runs_from_22_21_to_3_19() {
        assert_eq!(Stamp::at(22 * 60 + 20, false), Stamp::Day);
        assert_eq!(Stamp::at(22 * 60 + 21, false), Stamp::Night);
        assert_eq!(Stamp::at(3 * 60 + 19, false), Stamp::Night);
        assert_eq!(Stamp::at(3 * 60 + 20, false), Stamp::Day);
        assert_eq!(Stamp::at(1440 + 22 * 60 + 20, false), Stamp::Day);
        assert_eq!(Stamp::at(1440 + 22 * 60 + 21, false), Stamp::Night);
        assert_eq!(Stamp::at(12 * 60, true), Stamp::Dungeon);
    }

    #[test]
    fn a_stamp_sets_its_cells_bits_by_two_by_two() {
        let mut explored = Explored::default();
        explored.stamp((3236, 2511), Stamp::Night);
        // Within the disc, and its 2 × 2 neighbour sharing the bit.
        assert!(explored.explored((3236, 2511)));
        assert!(explored.explored((3243, 2511)));
        assert!(explored.explored((3237, 2510)));
        assert!(!explored.explored((3250, 2511)));
        // The cell (3236, 2511) is the sector (50, 39)'s (36, 15): the bit 18 of the row 7.
        assert!(explored.bit((50, 39), 18, 7));
        assert!(!explored.bit((50, 39), 0, 0));
        assert!(explored.holds((50, 39)) && !explored.holds((0, 0)));
        assert_eq!(explored.bits((0, 0)), None);
        let bits = explored.bits((50, 39)).expect("stamped sector holds bits");
        assert_eq!(bits.len(), BYTES);
        assert_ne!(bits[7 * ROW_BYTES + 18 / 8] & (1 << (18 % 8)), 0);
        // Off the world, nothing.
        explored.stamp((-100, 5), Stamp::Day);
        assert!(!explored.explored((-100, 5)));
    }

    #[test]
    fn explored_insert_merge_and_sectors_visit_keep_visited_distinct_from_seen_and_frontier() {
        let mut explored = Explored::default();
        // Wrong length or all-zero slices are rejected.
        assert!(!explored.insert_sector((53, 39), &[1; BYTES - 1]));
        assert!(!explored.insert_sector((53, 39), &[0; BYTES]));
        assert!(!explored.holds((53, 39)));

        // Non-zero bitmap inserts and merges via bitwise OR without erasing existing bits.
        let mut first = [0u8; BYTES];
        first[0] = 0b0000_0001;
        assert!(explored.insert_sector((53, 39), &first));
        let mut second = [0u8; BYTES];
        second[0] = 0b0000_0010;
        second[BYTES - 1] = 0x80;
        let mut imported = Explored::default();
        assert!(imported.insert_sector((53, 39), &second));
        let mut other = [0u8; BYTES];
        other[10] = 0x42;
        assert!(imported.insert_sector((41, 48), &other));

        explored.merge(&imported);
        let merged = explored.bits((53, 39)).unwrap();
        assert_eq!(merged[0], 0b0000_0011);
        assert_eq!(merged[BYTES - 1], 0x80);
        assert_eq!(explored.bits((41, 48)).unwrap()[10], 0x42);
        let listed: Vec<((u16, u16), usize)> = explored
            .sectors()
            .map(|(sector, bits)| (sector, bits.len()))
            .collect();
        assert_eq!(listed, [((41, 48), BYTES), ((53, 39), BYTES)]);

        // `visit` sets visited and counts toward `entered_count`, without setting `seen`,
        // `entered`, or adding frontier entries.
        let mut sectors = Sectors::new_game();
        assert_eq!(sectors.entered_count(), 1);
        assert!(sectors.visited(DEFAULT_VIEW));
        assert!(!sectors.visited((53, 39)));
        let base_frontier = sectors.frontier();

        sectors.visit((53, 39));
        sectors.visit(DEFAULT_VIEW); // already entered: must not double-count
        assert!(sectors.visited((53, 39)));
        assert!(!sectors.entered((53, 39)));
        assert!(!sectors.seen((53, 39)));
        assert_eq!(sectors.entered_count(), 2);
        assert_eq!(sectors.frontier(), base_frontier);

        // Legacy `Sectors` with empty `visited` (e.g. deserialized from an older save) still
        // counts `entered` as visited.
        let legacy = Sectors {
            seen: [(33, 39)].into(),
            entered: [(33, 39)].into(),
            visited: BTreeSet::new(),
        };
        assert!(legacy.visited((33, 39)));
        assert_eq!(legacy.entered_count(), 1);
    }

    #[test]
    fn reveal_sector_marks_every_cell_and_bit_explored() {
        let mut explored = Explored::default();
        explored.reveal_sector((50, 39));
        assert!(explored.holds((50, 39)));
        assert!(!explored.holds((51, 39)));
        assert_eq!(explored.bits((50, 39)), Some([0xFF; BYTES].as_slice()));
        assert!(explored.bit((50, 39), 0, 0));
        assert!(explored.bit((50, 39), 31, 31));
        assert!(explored.explored((50 * SECTOR_CELLS, 39 * SECTOR_CELLS)));
        assert!(explored.explored((50 * SECTOR_CELLS + 63, 39 * SECTOR_CELLS + 63)));
        assert!(!explored.explored((51 * SECTOR_CELLS, 39 * SECTOR_CELLS)));
    }
}
