//! The ways across a dungeon's mouth that the compass's markers point at (#3419; docs/re/
//! interface.md, "The markers (`sdk_MARKER_RESOLVE`, `0x4A5980`)"): [`way_in`] finds a hidden
//! target's entrance (`0x4A5420`, with [`fixed_way`] for quest 61), [`way_out`] finds a hidden
//! hero's exit trigger (`0x4A4E20`, repaired to seek nearest and return at every call;
//! docs/decisions/interface.md, "Compass points at the way out of a dungeon"), [`Ways`] caches
//! both per sector, and [`surface_exit`] resolves a hidden dungeon's overworld entrance for the
//! world map (docs/decisions/interface.md, "World map centres on dungeon entrance in hidden
//! sectors").

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

use crate::quests::Triggers;

/// A global cell, or a sector of 64 × 64 of them.
pub type Cell = (i32, i32);

/// The cells of a sector's side.
const SIDE: i32 = 64;

/// How far from the cell it starts from a way seeks its sectors, in cells, by the distance of
/// their first cells, and the distance it starts from (`0x4A5420`, `0x4A4E20`).
pub const WITHIN: i64 = 25_000;

/// The quest whose way into a hidden sector is a fixed cell while the hero's main quest's items
/// hold the air's and the fire's elements and not the earth's (`0x5D8490`), the cell
/// (**hypothesis**: the earth element's place), and the three elements.
pub const FIXED_QUEST: u32 = 61;
pub const FIXED_WAY: Cell = (3174, 1145);
const AIR: u32 = 6105;
const EARTH: u32 = 6106;
const FIRE: u32 = 6108;

/// The sector of the global cell `cell`.
pub fn sector_of((x, y): Cell) -> Cell {
    (x.div_euclid(SIDE), y.div_euclid(SIDE))
}

/// The distance of two cells, the root of the squares rounded to the nearest whole (`0x4B2710`).
fn distance(a: Cell, b: Cell) -> i64 {
    let (dx, dy) = (
        i64::from(a.0) - i64::from(b.0),
        i64::from(a.1) - i64::from(b.1),
    );
    let squares = dx * dx + dy * dy;
    let root = squares.isqrt();
    if squares - root * root > root {
        root + 1
    } else {
        root
    }
}

/// The sectors that hold a base trigger within [`WITHIN`] of the cell `cell`, nearest it first by
/// the distance of their first cells, two alike in the sectors' numbering, row by row (the keyx
/// ids, which a way walks with a strict test against the nearest so far).
fn nearest(triggers: &Triggers, cell: Cell) -> Vec<(Cell, &[crate::quests::TriggerBox])> {
    let mut sectors: Vec<(i64, Cell, &[crate::quests::TriggerBox])> = triggers
        .sectors()
        .map(|(sector, boxes)| {
            let first = (sector.0 * SIDE, sector.1 * SIDE);
            (distance(first, cell), sector, boxes)
        })
        .filter(|&(d, _, _)| d < WITHIN)
        .collect();
    sectors.sort_by_key(|&(d, (x, y), _)| (d, y, x));
    sectors
        .into_iter()
        .map(|(_, sector, boxes)| (sector, boxes))
        .collect()
}

/// The way into the hidden sector of the target `target` (`0x4A5420`): of the sectors within
/// [`WITHIN`] of it, the nearest that holds a base trigger whose function begins with a
/// `Teleport`, where the last such of its triggers leads; `leads` answers where a trigger's
/// function's `Teleport` leads.
pub fn way_in(
    triggers: &Triggers,
    target: Cell,
    leads: impl Fn(&str) -> Option<Cell>,
) -> Option<Cell> {
    nearest(triggers, target)
        .into_iter()
        .find_map(|(_, boxes)| boxes.iter().rev().find_map(|b| leads(&b.name)))
}

/// The way out of the dungeons from the hero's cell `hero`, sought as the way in is: of the
/// sectors within [`WITHIN`] of it, the nearest that holds a base trigger whose function begins
/// with a `Teleport` to a place in no dungeon's sector, the last such trigger's own cell, the
/// lower corner of its box's part in that sector (`0x4A4E20`'s answer, the walk it was evidently
/// meant to make); `leads` answers where a trigger's function's `Teleport` leads, `dungeon`
/// whether a sector is a dungeon's.
pub fn way_out(
    triggers: &Triggers,
    hero: Cell,
    leads: impl Fn(&str) -> Option<Cell>,
    dungeon: impl Fn(Cell) -> bool,
) -> Option<Cell> {
    nearest(triggers, hero).into_iter().find_map(|(_, boxes)| {
        boxes
            .iter()
            .rev()
            .find(|b| leads(&b.name).is_some_and(|to| !dungeon(sector_of(to))))
            .map(|b| b.from)
    })
}

/// Quest 61's fixed way into a hidden sector, for the marker of the quest `quest` while the
/// hero's main quest's items `items` hold the air's and the fire's elements and not the earth's
/// (`0x5D8490`): [`FIXED_WAY`], tested at every call after the way kept.
pub fn fixed_way(quest: Option<u32>, items: &[u32]) -> Option<Cell> {
    let holds = |item| items.contains(&item);
    (quest == Some(FIXED_QUEST) && holds(AIR) && holds(FIRE) && !holds(EARTH)).then_some(FIXED_WAY)
}

/// Maximum number of distinct sectors a base trigger may span to count as a local dungeon
/// entrance or exit (excludes world-spanning script triggers such as `teleportTrigger11_rg1`).
const MAX_TRIGGER_SECTORS: usize = 4;

/// Squared Euclidean distance between two cells, for exact distance ordering without rounding.
fn distance_sq(a: Cell, b: Cell) -> i64 {
    let (dx, dy) = (
        i64::from(a.0) - i64::from(b.0),
        i64::from(a.1) - i64::from(b.1),
    );
    dx * dx + dy * dy
}

/// 4-connected hidden sectors of the same `world.ron` area as `seed` (keeping unrelated dungeons
/// that share a sector edge separated).
fn hidden_floor(
    seed: Cell,
    hidden: &impl Fn(Cell) -> bool,
    area: &impl Fn(Cell) -> Option<u8>,
) -> BTreeSet<Cell> {
    let mut visited = BTreeSet::from([seed]);
    let Some(seed_area) = area(seed) else {
        return visited;
    };
    let mut queue = VecDeque::from([seed]);
    while let Some((sx, sy)) = queue.pop_front() {
        for next in [(sx - 1, sy), (sx + 1, sy), (sx, sy - 1), (sx, sy + 1)] {
            if visited.contains(&next) {
                continue;
            }
            if hidden(next) && area(next) == Some(seed_area) {
                visited.insert(next);
                queue.push_back(next);
            }
        }
    }
    visited
}

/// Lowercased names of base triggers spanning at most [`MAX_TRIGGER_SECTORS`] distinct sectors.
fn local_triggers(triggers: &Triggers) -> BTreeSet<String> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for (_, boxes) in triggers.sectors() {
        let mut seen = BTreeSet::new();
        for b in boxes {
            let name = b.name.to_ascii_lowercase();
            if seen.insert(name.clone()) {
                *counts.entry(name).or_default() += 1;
            }
        }
    }
    counts
        .into_iter()
        .filter_map(|(name, sectors)| (sectors <= MAX_TRIGGER_SECTORS).then_some(name))
        .collect()
}

/// The non-hidden overworld cell where the hero's hidden dungeon exits onto the world map
/// (docs/decisions/interface.md, "World map centres on dungeon entrance in hidden sectors");
/// `None` outside a hidden sector or where no reachable exit or entrance trigger exists.
///
/// Flood-fills the hero's current 4-connected same-area hidden floor, then runs breadth-first
/// search by teleport-hop count across `hidden -> hidden` local base triggers until a floor holds
/// a local base trigger leading to a non-hidden sector, choosing the exit whose trigger cell is
/// closest to the floor's reference cell (`hero` on the starting floor, or the teleport arrival
/// cell on deeper floors). If no forward exit exists (such as a conditional exit script), falls
/// back to the nearest local non-hidden entrance trigger whose teleport lands on any visited
/// floor.
pub fn surface_exit(
    triggers: &Triggers,
    hero: Cell,
    (hidden, area): (impl Fn(Cell) -> bool, impl Fn(Cell) -> Option<u8>),
    leads: impl Fn(&str) -> Option<Cell>,
) -> Option<Cell> {
    let start_sector = sector_of(hero);
    if !hidden(start_sector) {
        return None;
    }
    let local = local_triggers(triggers);
    let is_local = |name: &str| local.contains(&name.to_ascii_lowercase());

    let first_floor = hidden_floor(start_sector, &hidden, &area);
    let mut visited: BTreeSet<Cell> = first_floor.clone();
    let mut frontier: Vec<(BTreeSet<Cell>, Cell)> = vec![(first_floor, hero)];

    while !frontier.is_empty() {
        let mut best_exit: Option<(i64, Cell, Cell)> = None;
        let mut next_hops: Vec<(Cell, Cell)> = Vec::new();
        for (floor, reference) in &frontier {
            for &sector in floor {
                for b in triggers.in_sector(sector) {
                    if !is_local(&b.name) {
                        continue;
                    }
                    let Some(dst) = leads(&b.name) else {
                        continue;
                    };
                    let dst_sector = sector_of(dst);
                    if !hidden(dst_sector) {
                        let key = (distance_sq(b.from, *reference), b.from, dst);
                        best_exit = Some(best_exit.map_or(key, |best| best.min(key)));
                    } else {
                        next_hops.push((dst_sector, dst));
                    }
                }
            }
        }
        if let Some((_, _, dst)) = best_exit {
            return Some(dst);
        }
        let mut next_frontier = Vec::new();
        for (dst_sector, dst_cell) in next_hops {
            if visited.contains(&dst_sector) {
                continue;
            }
            let floor = hidden_floor(dst_sector, &hidden, &area);
            visited.extend(&floor);
            next_frontier.push((floor, dst_cell));
        }
        frontier = next_frontier;
    }

    let mut best_entrance: Option<(i64, Cell, Cell)> = None;
    for (sector, boxes) in triggers.sectors() {
        if hidden(sector) {
            continue;
        }
        for b in boxes {
            if !is_local(&b.name) {
                continue;
            }
            let Some(dst) = leads(&b.name) else {
                continue;
            };
            if visited.contains(&sector_of(dst)) {
                let key = (distance_sq(dst, hero), b.from, dst);
                best_entrance = Some(best_entrance.map_or(key, |best| best.min(key)));
            }
        }
    }
    best_entrance.map(|(_, from, _)| from)
}

/// The ways that the markers keep, each by its sector, for the game: the way in by the target's
/// sector (`0x4A5420`'s map `0xAB7848`) and the way out by the hero's (`0x4A4E20`'s
/// `0xAACF68`), a sector of none kept as such. The original's are kept for the run, across new
/// games and loads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ways {
    into: HashMap<Cell, Option<Cell>>,
    out: HashMap<Cell, Option<Cell>>,
}

impl Ways {
    /// Where a marker points from the hero's cell `hero` toward its target's cell `target`
    /// (`0x4A5980`; docs/decisions/interface.md, "Compass points at the way out of a dungeon"):
    /// the way in where the target's sector is hidden and the hero's is not, or `fixed` in its
    /// place where given ([`fixed_way`]), the way out where the hero's is hidden and the target's
    /// is not, the target itself otherwise or where no way is found; `hidden` answers whether a
    /// sector is hidden (`crate::explored::hidden`), `dungeon` whether it is a dungeon's.
    pub fn toward(
        &mut self,
        triggers: &Triggers,
        (hero, target): (Cell, Cell),
        (hidden, dungeon): (impl Fn(Cell) -> bool, impl Fn(Cell) -> bool),
        leads: impl Fn(&str) -> Option<Cell>,
        fixed: Option<Cell>,
    ) -> Cell {
        let way = match (hidden(sector_of(hero)), hidden(sector_of(target))) {
            (false, true) => self.inward(triggers, target, leads, fixed),
            (true, false) => *self
                .out
                .entry(sector_of(hero))
                .or_insert_with(|| way_out(triggers, hero, leads, dungeon)),
            _ => None,
        };
        way.unwrap_or(target)
    }

    /// The way into the hidden sector of the target `target`, kept by its sector ([`way_in`]),
    /// or `fixed` in its place where given.
    pub fn inward(
        &mut self,
        triggers: &Triggers,
        target: Cell,
        leads: impl Fn(&str) -> Option<Cell>,
        fixed: Option<Cell>,
    ) -> Option<Cell> {
        let kept = *self
            .into
            .entry(sector_of(target))
            .or_insert_with(|| way_in(triggers, target, leads));
        fixed.or(kept)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The dungeons' sectors of the tests: the column 50 from the row 0 to 9.
    fn dungeon((x, y): Cell) -> bool {
        x == 50 && (0..10).contains(&y)
    }

    /// Where the tests' triggers lead.
    fn leads(name: &str) -> Option<Cell> {
        match name {
            // Out of the dungeon, by its mouth in the sector 52,12.
            "out" => Some((3340, 800)),
            // From one of the dungeon's sectors into another.
            "deeper" => Some((3210, 300)),
            // From outside into the dungeon.
            "in" => Some((3215, 90)),
            _ => None,
        }
    }

    fn triggers() -> Triggers {
        let mut triggers = Triggers::default();
        // The dungeon's exit in its sector 50,1, then a teleport deeper set after it there.
        triggers.set("out", (3205, 70, 0), Some((3206, 71)));
        triggers.set("deeper", (3220, 80, 0), None);
        // The dungeon's mouth outside, in the sector 52,12, and a trigger of no teleport.
        triggers.set("in", (3340, 801, 0), None);
        triggers.set("talk", (3341, 802, 0), None);
        triggers
    }

    #[test]
    fn the_way_in_is_where_the_nearest_sectors_last_teleport_leads() {
        let triggers = triggers();
        // A target in the dungeon's sector 50,1: its own sector's last teleport, the deeper one.
        assert_eq!(way_in(&triggers, (3230, 100), leads), Some((3210, 300)));
        // A target nearer the mouth's sector: the mouth's teleport into the dungeon.
        assert_eq!(way_in(&triggers, (3330, 790), leads), Some((3215, 90)));
        // No sector within 25,000 cells.
        let mut far = Triggers::default();
        far.set("out", (30_000, 30_000, 0), None);
        assert_eq!(way_in(&far, (0, 0), leads), None);
    }

    #[test]
    fn the_way_out_is_the_nearest_trigger_that_leads_out_of_the_dungeons() {
        let triggers = triggers();
        // The deeper teleport stands last in the hero's sector and leads into a dungeon: the
        // exit's own cell instead, the lower corner of its box.
        assert_eq!(
            way_out(&triggers, (3230, 100), leads, dungeon),
            Some((3205, 70))
        );
        let mut none = Triggers::default();
        none.set("deeper", (3220, 80, 0), None);
        assert_eq!(way_out(&none, (3230, 100), leads, dungeon), None);
    }

    #[test]
    fn the_distance_rounds_to_the_nearest_whole_and_ties_go_by_the_sectors_numbering() {
        assert_eq!(distance((0, 0), (1, 1)), 1);
        assert_eq!(distance((0, 0), (1, 2)), 2);
        assert_eq!(distance((0, 0), (2, 2)), 3);
        assert_eq!(distance((0, 0), (3, 4)), 5);
        // Two sectors as far from the target, 10,1 and 9,2: the one of the earlier row, its
        // number the lower, though its column is the later.
        let mut triggers = Triggers::default();
        triggers.set("in", (9 * 64, 2 * 64, 0), None);
        triggers.set("out", (10 * 64, 64, 0), None);
        let target = (9 * 64 + 32, 64 + 32);
        let first = |sector: Cell| (sector.0 * SIDE, sector.1 * SIDE);
        assert_eq!(
            distance(first((10, 1)), target),
            distance(first((9, 2)), target)
        );
        assert_eq!(way_in(&triggers, target, leads), leads("out"));
    }

    #[test]
    fn the_sectors_are_measured_from_their_first_cells_and_below_25000_alone() {
        let way = |sectors: &[Cell], target| {
            let mut triggers = Triggers::default();
            for (n, &(x, y)) in sectors.iter().enumerate() {
                let name = ["out", "deeper"][n];
                triggers.set(name, (x * SIDE, y * SIDE, 0), None);
            }
            way_in(&triggers, target, leads)
        };
        // The first cells (64, 0) and (192, 0), (128, 0) and (640, 0), (0, 64) and (0, 192).
        assert_eq!(way(&[(1, 0), (3, 0)], (180, 0)), leads("deeper"));
        assert_eq!(way(&[(2, 0), (10, 0)], (300, 0)), leads("out"));
        assert_eq!(way(&[(0, 1), (0, 3)], (0, 180)), leads("deeper"));
        // The sector 390,0's first cell lies 25,000 cells from (−40, 0), 24,999 from (−39, 0).
        assert_eq!(way(&[(390, 0)], (-40, 0)), None);
        assert_eq!(way(&[(390, 0)], (-39, 0)), leads("out"));
    }

    #[test]
    fn quest_61_takes_its_fixed_way_while_the_hero_holds_the_air_and_the_fire() {
        assert_eq!(fixed_way(Some(61), &[AIR, FIRE]), Some(FIXED_WAY));
        assert_eq!(fixed_way(Some(61), &[FIRE, 1, AIR]), Some(FIXED_WAY));
        assert_eq!(fixed_way(Some(61), &[AIR, FIRE, EARTH]), None);
        assert_eq!(fixed_way(Some(61), &[AIR]), None);
        assert_eq!(fixed_way(Some(60), &[AIR, FIRE]), None);
        assert_eq!(fixed_way(None, &[AIR, FIRE]), None);
    }

    #[test]
    fn a_marker_points_across_the_mouth_at_the_way_kept_for_each_sector() {
        let triggers = triggers();
        let hidden = |(x, y): Cell| {
            u32::try_from(x)
                .ok()
                .zip(u32::try_from(y).ok())
                .is_some_and(|sector| crate::explored::hidden(sector, dungeon((x, y))))
        };
        let mut ways = Ways::default();
        let mut toward = |triggers: &Triggers, cells, fixed| {
            ways.toward(triggers, cells, (hidden, dungeon), leads, fixed)
        };
        // The hero inside, the target outside: the way out, at every call (the repair of the
        // original's first call alone).
        for _ in 0..3 {
            assert_eq!(
                toward(&triggers, ((3230, 100), (3000, 2000)), None),
                (3205, 70)
            );
        }
        // The hero outside, the target inside: the way in.
        assert_eq!(
            toward(&triggers, ((3000, 2000), (3230, 100)), None),
            (3210, 300)
        );
        // Kept by the target's sector: another target in it takes the same way, whatever the
        // triggers have become.
        assert_eq!(
            toward(&Triggers::default(), ((3000, 2000), (3250, 120)), None),
            (3210, 300)
        );
        // Quest 61's fixed way at its call, the kept way at the next.
        assert_eq!(
            toward(&triggers, ((3000, 2000), (3230, 100)), Some(FIXED_WAY)),
            FIXED_WAY
        );
        assert_eq!(
            toward(&triggers, ((3000, 2000), (3230, 100)), None),
            (3210, 300)
        );
        // Both inside, or both outside: the target itself.
        assert_eq!(
            toward(&triggers, ((3230, 100), (3240, 400)), None),
            (3240, 400)
        );
        assert_eq!(
            toward(&triggers, ((3000, 2000), (3100, 2100)), Some(FIXED_WAY)),
            (3100, 2100)
        );
    }

    #[test]
    fn surface_exit_returns_none_outside_hidden_sectors_and_isolates_adjacent_areas() {
        let mut triggers = Triggers::default();
        // Dungeon A: 4-connected sectors (50, 50), (49, 50), (51, 50), (50, 49), (50, 51) in area 2.
        // Exit in (50, 49) leads to overworld (2846, 2990); second exit in (51, 50) further away.
        triggers.set("exit_north", (50 * SIDE + 10, 49 * SIDE + 10, 0), None);
        triggers.set("exit_east", (51 * SIDE + 50, 50 * SIDE + 30, 0), None);
        // Unrelated Dungeon B in area 34 touches (50, 51) directly at (50, 52), and another
        // same-area sector (48, 49) touches (49, 50) only diagonally (must not connect).
        triggers.set("exit_b", (50 * SIDE + 10, 52 * SIDE + 1, 0), None);
        triggers.set("exit_diag", (48 * SIDE + 60, 49 * SIDE + 60, 0), None);
        // Overworld sector (44, 46) also has a trigger, which must be ignored when hero is outside.
        triggers.set("enter_a", (44 * SIDE + 30, 46 * SIDE + 40, 0), None);

        let hidden = |s: Cell| {
            matches!(
                s,
                (50, 50) | (49, 50) | (51, 50) | (50, 49) | (50, 51) | (50, 52) | (48, 49)
            )
        };
        let area = |s: Cell| match s {
            (50, 50) | (49, 50) | (51, 50) | (50, 49) | (50, 51) | (48, 49) => Some(2),
            (50, 52) => Some(34),
            _ => None,
        };
        let leads = |name: &str| match name {
            "exit_north" => Some((2846, 2990)),
            "exit_east" => Some((3100, 3200)),
            "exit_b" => Some((1200, 1500)),
            "exit_diag" => Some((1900, 1900)),
            "enter_a" => Some((50 * SIDE + 10, 50 * SIDE + 10)),
            _ => None,
        };

        // Outside hidden sectors: None.
        assert_eq!(
            surface_exit(
                &triggers,
                (44 * SIDE + 30, 46 * SIDE + 40),
                (hidden, area),
                leads
            ),
            None
        );
        // Standing in (50, 51) 5 cells north of area-34 exit_b: does NOT cross into area 34, walks
        // north through (50, 50) to find Dungeon A's exits; exit_east is closer than exit_north.
        assert_eq!(
            surface_exit(
                &triggers,
                (50 * SIDE + 10, 51 * SIDE + 60),
                (hidden, area),
                leads
            ),
            Some((3100, 3200))
        );
        // Standing in (49, 50) (tests -x -> +x and -y expansion) near north exit: does NOT cross
        // diagonally to (49, 49) and picks exit_north over exit_east.
        assert_eq!(
            surface_exit(
                &triggers,
                (49 * SIDE + 50, 50 * SIDE + 5),
                (hidden, area),
                leads
            ),
            Some((2846, 2990))
        );
        // Standing in (51, 50) (tests -x expansion into (50, 50) and -y to (50, 49)): if east
        // exit is absent, still finds exit_north.
        let mut no_east = triggers.clone();
        no_east.delete("exit_east", None);
        assert_eq!(
            surface_exit(
                &no_east,
                (51 * SIDE + 5, 50 * SIDE + 5),
                (hidden, area),
                leads
            ),
            Some((2846, 2990))
        );
        // Standing in (50, 49) (tests +y expansion into (50, 50) -> (51, 50)): if north exit is
        // absent, still finds exit_east.
        let mut no_north = triggers.clone();
        no_north.delete("exit_north", None);
        assert_eq!(
            surface_exit(
                &no_north,
                (50 * SIDE + 5, 49 * SIDE + 5),
                (hidden, area),
                leads
            ),
            Some((3100, 3200))
        );
        // Sector with `area == None` does not flood-fill to neighbouring `None`-area sectors.
        let none_area = |_: Cell| None;
        assert_eq!(
            surface_exit(
                &triggers,
                (50 * SIDE + 5, 50 * SIDE + 5),
                (hidden, none_area),
                leads
            ),
            Some((44 * SIDE + 30, 46 * SIDE + 40))
        );
    }

    #[test]
    fn surface_exit_follows_multi_level_hops_skips_giant_triggers_and_uses_arrival_distance() {
        let mut triggers = Triggers::default();
        // Level 3 at (80, 80) -> stair to Level 2 (70, 70); also a cyclic stair back from Level 2
        // to Level 3, and a giant 5-sector trigger box that must be ignored.
        triggers.set("l3_to_l2", (80 * SIDE + 10, 80 * SIDE + 10, 0), None);
        triggers.set("l2_to_l3", (70 * SIDE + 5, 70 * SIDE + 5, 0), None);
        triggers.set("l2_to_l1", (70 * SIDE + 20, 70 * SIDE + 20, 0), None);
        // Giant 5-sector trigger spanning (80, 80)..(84, 80) leading straight outside: ignored.
        triggers.set(
            "giant_box",
            (80 * SIDE + 1, 80 * SIDE + 1, 0),
            Some((84 * SIDE + 1, 80 * SIDE + 1)),
        );
        // Level 1 at (60, 60) has two exits: `near_arrival` is 5 cells from the stair arrival
        // (60*64+10, 60*64+10), while `near_raw_hero` is further from arrival (dx=30, dy=40) even
        // though closer in raw grid coords to (80*64, 80*64).
        // Also put `near_arrival` across 4 sectors (2x2 corner) AND twice in one sector to verify
        // `<= MAX_TRIGGER_SECTORS` and per-sector dedup.
        triggers.set(
            "Near_Arrival",
            (60 * SIDE + 15, 60 * SIDE + 10, 0),
            Some((61 * SIDE + 1, 61 * SIDE + 1)),
        );
        triggers.set("near_arrival", (60 * SIDE + 16, 60 * SIDE + 10, 0), None);
        triggers.set("near_raw_hero", (60 * SIDE + 40, 60 * SIDE + 50, 0), None);

        let hidden = |s: Cell| {
            matches!(
                s,
                (80, 80) | (70, 70) | (60, 60) | (61, 60) | (60, 61) | (61, 61)
            )
        };
        let area = |s: Cell| hidden(s).then_some(5);
        let leads = |name: &str| match name.to_ascii_lowercase().as_str() {
            "l3_to_l2" => Some((70 * SIDE + 10, 70 * SIDE + 10)),
            "l2_to_l3" => Some((80 * SIDE + 10, 80 * SIDE + 10)),
            "l2_to_l1" => Some((60 * SIDE + 10, 60 * SIDE + 10)),
            "giant_box" => Some((999, 999)),
            "near_arrival" => Some((2506, 2196)),
            "near_raw_hero" => Some((4000, 4000)),
            _ => None,
        };

        assert_eq!(
            surface_exit(
                &triggers,
                (80 * SIDE + 30, 80 * SIDE + 30),
                (hidden, area),
                leads
            ),
            Some((2506, 2196))
        );
        // Same dungeon, standing on Level 1 near `near_raw_hero` (checks distance_sq dx/dy sign):
        assert_eq!(
            surface_exit(
                &triggers,
                (60 * SIDE + 42, 60 * SIDE + 48),
                (hidden, area),
                leads
            ),
            Some((4000, 4000))
        );
        // Kills `dx² * dy²` mutant in `distance_sq`: diagonal (4, 4) has `dx² + dy² = 32 < 100`
        // for axis-aligned (10, 0), whereas `dx² * dy²` would give `256 > 0`.
        let mut metric = Triggers::default();
        metric.set("diag_near", (60 * SIDE + 14, 60 * SIDE + 14, 0), None);
        metric.set("axis_far", (60 * SIDE + 20, 60 * SIDE + 10, 0), None);
        let metric_leads = |name: &str| match name {
            "diag_near" => Some((111, 222)),
            "axis_far" => Some((333, 444)),
            _ => None,
        };
        assert_eq!(
            surface_exit(
                &metric,
                (60 * SIDE + 10, 60 * SIDE + 10),
                (hidden, area),
                metric_leads
            ),
            Some((111, 222))
        );
    }

    #[test]
    fn surface_exit_falls_back_to_nearest_non_hidden_entrance_and_handles_cycles() {
        let mut triggers = Triggers::default();
        // Cycle between hidden floors (90, 90) and (91, 91) with no forward exit.
        triggers.set("a_to_b", (90 * SIDE + 5, 90 * SIDE + 5, 0), None);
        triggers.set("b_to_a", (91 * SIDE + 5, 91 * SIDE + 5, 0), None);
        // Non-leading trigger (e.g. conditional exit) ignored cleanly.
        triggers.set("cond_exit", (90 * SIDE + 1, 90 * SIDE + 1, 0), None);
        // Two non-hidden entrances into (90, 90) + one hidden unvisited trigger + one 5-sector
        // giant trigger: must pick the local non-hidden entrance whose destination is closest to
        // hero.
        triggers.set("enter_far", (10 * SIDE + 5, 10 * SIDE + 5, 0), None);
        triggers.set("enter_near", (20 * SIDE + 7, 20 * SIDE + 9, 0), None);
        triggers.set("hidden_other", (95 * SIDE + 1, 95 * SIDE + 1, 0), None);
        triggers.set(
            "giant_enter",
            (30 * SIDE + 1, 30 * SIDE + 1, 0),
            Some((34 * SIDE + 1, 30 * SIDE + 1)),
        );

        let hidden = |s: Cell| matches!(s, (90, 90) | (91, 91) | (95, 95));
        let area = |s: Cell| hidden(s).then_some(7);
        let leads = |name: &str| match name {
            "a_to_b" => Some((91 * SIDE + 10, 91 * SIDE + 10)),
            "b_to_a" => Some((90 * SIDE + 10, 90 * SIDE + 10)),
            "enter_far" => Some((90 * SIDE + 60, 90 * SIDE + 60)),
            "enter_near" => Some((90 * SIDE + 12, 90 * SIDE + 14)),
            "hidden_other" => Some((90 * SIDE + 11, 90 * SIDE + 11)),
            "giant_enter" => Some((90 * SIDE + 11, 90 * SIDE + 11)),
            _ => None,
        };

        assert_eq!(
            surface_exit(
                &triggers,
                (90 * SIDE + 11, 90 * SIDE + 11),
                (hidden, area),
                leads
            ),
            Some((20 * SIDE + 7, 20 * SIDE + 9))
        );
        // No entrance either: returns None.
        let mut isolated = Triggers::default();
        isolated.set("a_to_b", (90 * SIDE + 5, 90 * SIDE + 5, 0), None);
        isolated.set("b_to_a", (91 * SIDE + 5, 91 * SIDE + 5, 0), None);
        assert_eq!(
            surface_exit(
                &isolated,
                (90 * SIDE + 11, 90 * SIDE + 11),
                (hidden, area),
                leads
            ),
            None
        );
    }
}
