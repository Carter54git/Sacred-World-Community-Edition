//! The ways and the cells in the way (docs/re/movement.md): the search of the fewest steps over
//! the walkable cells of a 64 × 64 window (`0x421B90`), on a layer and, through the doors, the
//! others, and which changes of floor the search over floor numbers takes (`0x4F8AF0`, [`change`]);
//! the search's goal (`0x4F8560`, [`goal`]), its leg toward a far target (`0x4FABE0`, [`nearer`])
//! and its line where no way leads (`0x4FB44A`, [`no_way_end`]); the straight line's test of the
//! cells it crosses, and the original's test of a straight way by whole cells with its way round
//! a closed cell (`0x4FCC80`); a door's points ([`DoorPoints`]); and who stops whose step into a
//! cell that another creature holds (`0x4F7E10`, "The objects in the way"), with the creatures'
//! flags words that tell it, as the scripts' tags make them ([`flags_word`], [`state_word`]).
//! `opensacred-game` (`paths`, `crowd`) keeps the world's points, the cells that the creatures
//! stand on and the systems that walk them; this module is the rules alone.

use std::collections::HashSet;
use std::hash::Hash;

use crate::Cell;

/// The side of the window the search covers, in cells, around the start's cell (`0x421B90`): from
/// half of it before the start's cell to one less after it along each axis.
pub const WINDOW: i32 = 64;
/// The steps to a neighbour: the four sides, then the four corners.
pub const STEPS: [(i32, i32); 8] = [
    (1, 0),
    (0, 1),
    (-1, 0),
    (0, -1),
    (1, 1),
    (-1, 1),
    (-1, -1),
    (1, -1),
];

/// A point of the ground in cells: the cell `(x, y)` spans `x` to `x + 1` and `y` to `y + 1`.
pub type Point = (f32, f32);

/// The cell that holds `point`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the cell of a point in the world is a small whole number"
)]
pub fn cell_at(point: Point) -> Cell {
    (point.0.floor() as i32, point.1.floor() as i32)
}

/// As [`path_onto`], to a place in cell `to` on any layer.
pub fn path<L: Copy + Eq + Hash>(
    from: (Cell, L),
    to: Cell,
    neighbours: impl Fn((Cell, L)) -> Vec<(Cell, L)>,
) -> Option<Vec<(Cell, L)>> {
    path_onto(from, to, |_| true, neighbours)
}

/// The places from `from` to a place in cell `to` on a layer that `arrives` takes (the level that
/// a click chose, docs/re/movement.md, "The cursor's point"), both included, of the fewest steps
/// over the places `neighbours` gives (a cell on a layer: the walkable neighbours on its layer,
/// and the same cell on another layer through a door), within the window around `from`'s cell;
/// `None` when `to` lies outside the window or cannot be reached.
pub fn path_onto<L: Copy + Eq + Hash>(
    from: (Cell, L),
    to: Cell,
    arrives: impl Fn(L) -> bool,
    neighbours: impl Fn((Cell, L)) -> Vec<(Cell, L)>,
) -> Option<Vec<(Cell, L)>> {
    search(from, to, |cell| cell == to, arrives, neighbours)
}

/// As [`path_onto`], to the first place that the search reaches within a cell of `to` along each
/// axis, on a layer that `arrives` takes ([`Goal::Around`]): the target's cell, which the walker
/// may not step into, is reached beside it (`0x4F8AF0`, its test of `0xAD3BA5`).
pub fn path_beside<L: Copy + Eq + Hash>(
    from: (Cell, L),
    to: Cell,
    arrives: impl Fn(L) -> bool,
    neighbours: impl Fn((Cell, L)) -> Vec<(Cell, L)>,
) -> Option<Vec<(Cell, L)>> {
    let beside = |cell: Cell| (cell.0 - to.0).abs() <= 1 && (cell.1 - to.1).abs() <= 1;
    search(from, to, beside, arrives, neighbours)
}

/// The places from `from` to the first place in a cell that `ends` takes on a layer that `arrives`
/// takes, of the fewest steps, within the window around `from`'s cell; `None` where `to` lies
/// outside the window or none is reached.
fn search<L: Copy + Eq + Hash>(
    from: (Cell, L),
    to: Cell,
    ends: impl Fn(Cell) -> bool,
    arrives: impl Fn(L) -> bool,
    neighbours: impl Fn((Cell, L)) -> Vec<(Cell, L)>,
) -> Option<Vec<(Cell, L)>> {
    const SIDE: usize = WINDOW as usize;
    const NONE: usize = usize::MAX;
    let index = |cell: Cell| {
        let x = cell.0 - from.0.0 + WINDOW / 2;
        let y = cell.1 - from.0.1 + WINDOW / 2;
        if (0..WINDOW).contains(&x) && (0..WINDOW).contains(&y) {
            Some(usize::try_from(y).ok()? * SIDE + usize::try_from(x).ok()?)
        } else {
            None
        }
    };
    index(to)?;
    // The search window is fixed. Index each cell directly, keeping a chain
    // of distinct layers for stairs and doorways. The traversal vector doubles
    // as a FIFO and stores parent indices, preserving neighbour tie order.
    let mut heads = [NONE; SIDE * SIDE];
    heads[index(from.0)?] = 0;
    let mut visits = vec![(from, NONE, NONE)];
    let mut current = 0;
    while current < visits.len() {
        let place = visits[current].0;
        if ends(place.0) && arrives(place.1) {
            let mut way = Vec::new();
            while current != NONE {
                let (point, parent, _) = visits[current];
                way.push(point);
                current = parent;
            }
            way.reverse();
            return Some(way);
        }
        'next: for next in neighbours(place) {
            let Some(cell) = index(next.0) else { continue };
            let mut seen = heads[cell];
            while seen != NONE {
                let ((_, layer), _, previous) = visits[seen];
                if layer == next.1 {
                    continue 'next;
                }
                seen = previous;
            }
            let previous = heads[cell];
            heads[cell] = visits.len();
            visits.push((next, current, previous));
        }
        current += 1;
    }
    None
}

/// What a way's search over floor numbers makes of a cell where a change of floor lies (an
/// entrance, an exit, a stair), the walker's floor number `start` and the target's `target`, the
/// cell at the floor number `from` and the change leading to `to` (`0x4F8AF0` with `0x4F87C0`,
/// docs/re/movement.md, "The search").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// A cell like the others, at its floor number: the walker and the target are on one floor.
    Ordinary,
    /// The change taken: the search goes on from the floor it leads to.
    Taken,
    /// Closed: the change leads to the floor it leaves, to the walker's own floor, or away from
    /// the target's.
    Closed,
}

/// [`Change`] of a change of floor from the floor number `from` to `to`, for a walker on the floor
/// number `start` heading for the target's `target`.
pub fn change(start: usize, target: usize, from: usize, to: usize) -> Change {
    if start == target {
        Change::Ordinary
    } else if to == from
        || to == start
        || (from < target && to < from)
        || (target < from && from < to)
    {
        Change::Closed
    } else {
        Change::Taken
    }
}

/// How far along an axis a creature's way's search takes its target as it is (`0x4FABE0`).
const NEARER_THAN: i32 = 25;
/// The steps along the line that the leg is tried at, from the farthest (`0x4FABE0`).
const LEG_STEPS: std::ops::RangeInclusive<i32> = 2..=27;

/// The cell that a creature's way's search from `from` heads for, its target `to` (`0x4FABE0`,
/// docs/re/movement.md, "The way"): a target farther than 25 cells along an axis it first brings
/// nearer along the line to a leg, the first of the cells `from + ⌊span · k / d⌋` for `k` from
/// 27 down to 2 that it may stand on (`walkable`, the test of `0x4EBCA0` on the target's floor),
/// `d` the distance in cells rounded to the nearest, plus 1; where none may be, the cell of `k`
/// 2 all the same.
pub fn nearer(from: Cell, to: Cell, walkable: impl Fn(Cell) -> bool) -> Cell {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    if dx.abs().max(dy.abs()) <= NEARER_THAN {
        return to;
    }
    let d = rounded_root(i64::from(dx).pow(2) + i64::from(dy).pow(2)) + 1;
    let at = |k: i32| {
        let along = |span: i32| i32::try_from(i64::from(span) * i64::from(k) / d).unwrap_or(span);
        (from.0 + along(dx), from.1 + along(dy))
    };
    LEG_STEPS
        .rev()
        .map(at)
        .find(|&cell| walkable(cell))
        .unwrap_or_else(|| at(*LEG_STEPS.start()))
}

/// The square root of `n` rounded to the nearest whole number.
fn rounded_root(n: i64) -> i64 {
    let root = n.isqrt();
    if n - root * root > root {
        root + 1
    } else {
        root
    }
}

/// A cell's eight neighbours in the order the way's search tries them for a target it may not
/// step into (`0x890F70`): the four sides from the one at `y − 1` clockwise, then the four
/// corners from the one at `x − 1, y − 1` clockwise.
const BESIDE: [(i32, i32); 8] = [
    (0, -1),
    (1, 0),
    (0, 1),
    (-1, 0),
    (-1, -1),
    (1, -1),
    (1, 1),
    (-1, 1),
];

/// Where a way's search ends ([`goal`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goal {
    /// The search heads for the target's own cell, which the walker may step into.
    Cell(Cell),
    /// The search ends at the first place it reaches within a cell of the target, which the
    /// walker may not step into ([`path_beside`]).
    Around(Cell),
    /// The walker stands beside its target already, which it may not step into: no search.
    Beside,
}

/// Where a way's search from `from` ends for the target `to` (`0x4F8560`, which both of the
/// original's searches, `0x4F8AF0` and `0x4F9410`, ask first): the target's own cell where the
/// walker may step into it (`open`, the step's test `0x4F7E10` on the target's floor);
/// [`Goal::Beside`] where `from` is one of its neighbours ([`BESIDE`], tried in that order);
/// else [`Goal::Around`], the search ending at the first place it reaches beside the target
/// (`0xAD3BA5`, read in `0x4F8AF0`), so that a walker sent to a chest or a creature goes round
/// what is between them to the nearest cell beside it by its way, not by the straight distance:
/// sent from a pond's shore to a book stand on its island, over the bridge (#1877).
pub fn goal(from: Cell, to: Cell, open: impl Fn(Cell) -> bool) -> Goal {
    if open(to) {
        return Goal::Cell(to);
    }
    if BESIDE
        .iter()
        .any(|&(dx, dy)| (to.0 + dx, to.1 + dy) == from)
    {
        return Goal::Beside;
    }
    Goal::Around(to)
}

/// A cell's eight neighbours in a ring, clockwise from the one at `y − 1` (`0x955874`).
const RING: [(i32, i32); 8] = [
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
];

/// A line of whole cells as the original's test of a straight way walks it (`0x4FCC80`): a step
/// along `x` while the error is below `dx`, the error taking `dy` and a step along `y` with it
/// where it reaches `dx`; else a step along `y` alone, the error giving up `dx`.
struct Line {
    at: Cell,
    error: i32,
    span: (i32, i32),
    step: (i32, i32),
}

impl Line {
    fn new(from: Cell, to: Cell) -> Self {
        let span = ((to.0 - from.0).abs(), (to.1 - from.1).abs());
        Self {
            at: from,
            error: span.0.max(span.1) / 2,
            span,
            step: ((to.0 - from.0).signum(), (to.1 - from.1).signum()),
        }
    }

    fn advance(&mut self) -> Cell {
        if self.error < self.span.0 {
            self.error += self.span.1;
            self.at.0 += self.step.0;
            if self.error >= self.span.0 {
                self.error -= self.span.0;
                self.at.1 += self.step.1;
            }
        } else {
            self.error -= self.span.0;
            self.at.1 += self.step.1;
        }
        self.at
    }
}

/// The cells of the line that a search with no way walks at the most (`0x4FB44A`: its count of
/// steps ends the line as it reaches 15, untested).
pub const NO_WAY_STEPS: u8 = 14;

/// Where a walker in cell `from` heads for when no way leads to cell `to` (`0x4FB44A`, after
/// `0x4FABE0`'s search fails): along the line by whole cells ([`Line`]) toward `to`, up to
/// [`NO_WAY_STEPS`] cells, while each passes `passes` (`0x4FAA60` on the walker's floor), the last
/// that passed, `to` itself where the line reaches it, and `from` where the first fails. The
/// original then searches a way to that cell and, for a creature walking where it was sent and not
/// fighting, makes it the walk's target (`+0x158`, `+0x15C`).
pub fn no_way_end(from: Cell, to: Cell, passes: impl Fn(Cell) -> bool) -> Cell {
    let mut line = Line::new(from, to);
    let mut last = from;
    for _ in 0..NO_WAY_STEPS {
        if line.at == to {
            break;
        }
        let next = line.advance();
        if !passes(next) {
            break;
        }
        last = next;
    }
    last
}

/// The radius of a walker of the type `creature` (`+0x399`, set by `0x4FABE0` at `0x4FAF13`–
/// `0x4FAF3C`; docs/re/movement.md, "The wide walkers", #3359): 1 for the flight lizards 35, 57 to
/// 59 and 96 to 98, the ogres 39, 40 and 77, the trolls 49 and 51, the flight demon 54 and 56; 2
/// for the dragons 52, 74, 88 and 100 to 103, the big demon 53 and the giant spider 55; 0 for
/// every other.
pub fn radius(creature: u32) -> i32 {
    match creature {
        35 | 39 | 40 | 49 | 51 | 54 | 56..=59 | 77 | 96..=98 => 1,
        52 | 53 | 55 | 74 | 88 | 100..=103 => 2,
        _ => 0,
    }
}

/// The cells within `radius` of `cell` along both axes, its square (`0x4FAA60`).
fn square(cell: Cell, radius: i32) -> impl Iterator<Item = Cell> {
    (-radius..=radius)
        .flat_map(move |dy| (-radius..=radius).map(move |dx| (cell.0 + dx, cell.1 + dy)))
}

/// Whether a wide walker of the radius `radius` passes `cell` on its straight line (`0x4FAA60`):
/// every cell of its square passes `walkable`, so that it goes straight only along a lane three
/// cells wide for the radius 1, five for 2.
pub fn square_passes(cell: Cell, radius: i32, walkable: impl Fn(Cell) -> bool) -> bool {
    square(cell, radius).all(walkable)
}

/// Whether a wide walker's search takes a cell that its marks have not taken (`0x4F9410`, at
/// `0x4F977C`–`0x4F983A`): the cell passes `walkable`, and so does each cell within `radius` that
/// lies off both its row and its column, the four corner neighbours for the radius 1, sixteen
/// cells of the five by five for 2; the cells of its row and its column are not tested.
pub fn wide_passes(cell: Cell, radius: i32, walkable: impl Fn(Cell) -> bool) -> bool {
    walkable(cell)
        && square(cell, radius)
            .filter(|&(x, y)| x != cell.0 && y != cell.1)
            .all(walkable)
}

/// The steps that a wide walker's failed line is walked on to before its search
/// (`0x4FB20A`–`0x4FB280`).
const MARKED_STEPS: u32 = 4;

/// The cells that a wide walker of the radius `radius` in cell `from` has marked by the single
/// cell's test before its search toward `to` (`0x4FABE0`; docs/re/movement.md, "The wide
/// walkers"), which its search then takes by that test alone ([`wide_passes`] for the others):
/// the squares of its line's cells ([`square_passes`]) up to the first that fails; where that
/// line failed while its count of steps was below four (the first step and a diagonal one
/// counting two), the three by three cells about each of its next cells until the count is
/// four; and the five by five cells about `from`. With the line clear, none: it goes straight.
pub fn wide_marks(
    from: Cell,
    to: Cell,
    radius: i32,
    walkable: impl Fn(Cell) -> bool,
) -> HashSet<Cell> {
    let mut marks: HashSet<Cell> = square(from, 2).collect();
    let mut line = Line::new(from, to);
    let mut count = 0;
    let mut failed = false;
    while line.at != to {
        let before = line.at;
        let next = line.advance();
        let diagonal = next.0 != before.0 && next.1 != before.1;
        count += if count == 0 || diagonal { 2 } else { 1 };
        let cells: Vec<Cell> = square(next, radius).collect();
        let passes = cells.iter().all(|&cell| walkable(cell));
        marks.extend(cells);
        if !passes {
            failed = true;
            break;
        }
    }
    if !failed {
        return HashSet::new();
    }
    while count < MARKED_STEPS && line.at != to {
        let before = line.at;
        let next = line.advance();
        let diagonal = next.0 != before.0 && next.1 != before.1;
        count += if diagonal { 2 } else { 1 };
        marks.extend(square(next, 1));
    }
    marks
}

/// Whether a straight way leads from cell `from` to cell `to` by the original's test
/// (`0x4FCC80`, docs/re/containers.md, "The hero's order"): the cells of the line by whole cells
/// ([`Line`]) pass `walkable`, `to` passing whatever it is and `from` not; where one does not, the
/// next cell of the line must, and a way must lead round the closed cell from the cell before it
/// to that one through the closed cell's neighbours, one way round the ring and else the other,
/// every neighbour passing. A way round counts one cell of the two, so the line then walks a cell
/// past `to` and tests it too, as the original's does.
pub fn straight(from: Cell, to: Cell, walkable: impl Fn(Cell) -> bool) -> bool {
    let passes = |cell: Cell| cell == to || walkable(cell);
    if !walkable(from) {
        return false;
    }
    let mut line = Line::new(from, to);
    let steps = line.span.0.max(line.span.1);
    let mut counted = 0;
    while counted < steps {
        let before = line.at;
        let next = line.advance();
        if passes(next) {
            counted += 1;
            continue;
        }
        let beyond = line.advance();
        counted += 1;
        if !passes(beyond) || !round(before, next, beyond, passes) {
            return false;
        }
        if beyond == to {
            return true;
        }
    }
    true
}

/// How far from the hero the points lie that a place made at the hero may move to (`0x890DC8`),
/// in world units, and the degrees between them (`0x45FF80`).
const ABOUT_HERO: f32 = 60.0;
const ABOUT_HERO_STEP: usize = 30;
/// A degree in radians, as the float `0x890DC4` holds it.
const DEGREE: f32 = 0.017_453_292;

/// The place that `0x45FF80` gives a creature or an object made at the hero, who stands at the
/// whole world point `hero` (#2858; docs/re/netscript.md, "A creature's place"): for a hero on the
/// ground, the point `asked` where `free` takes it, else the first of twelve points 60 from the
/// hero, every 30 degrees from 0 (`x + 60·cos a` and `y + 60·sin a`, each truncated), that `free`
/// takes, else the hero's own point; the hero's own point for a hero on a floor. `free` tells
/// whether no other object stands first in a point's cell and a straight way leads there from the
/// hero (`0x634AF0`'s `+8`, `0x4FCC80`, [`straight`]). `CPOS:hero` asks for the hero's own point;
/// a grave's creature asks for none (the two values of `FillChest` that it passes, which no test
/// passes, `0x4A07D0`).
pub fn about_hero(
    hero: [i32; 2],
    on_ground: bool,
    asked: Option<[i32; 2]>,
    free: impl Fn([i32; 2]) -> bool,
) -> [i32; 2] {
    if !on_ground {
        return hero;
    }
    if let Some(asked) = asked.filter(|&asked| free(asked)) {
        return asked;
    }
    (0..360)
        .step_by(ABOUT_HERO_STEP)
        .map(|degrees| {
            let angle = f64::from(degrees) * f64::from(DEGREE);
            let along = |offset: f64, from: i32| {
                let at = f64::from(ABOUT_HERO) * offset + f64::from(from);
                // Truncated as `__ftol` truncates, far within the integers' range.
                i32::try_from(crate::fight::truncated(at)).unwrap_or(from)
            };
            [along(angle.cos(), hero[0]), along(angle.sin(), hero[1])]
        })
        .find(|&point| free(point))
        .unwrap_or(hero)
}

/// A laser beam's segment's length over the ground, a cell's (the argument of `0x604030`).
pub const LASER_SEGMENT: f32 = 53.665_63;

/// The world places that a laser beam's line tests, from `from` to `to` on the ground
/// (`createLaserbeam`, `0x604030`, #2123): the start of each of its `n` segments, `n` the whole
/// segments of the distance between the ends' whole places and at least 1, at `from + k·(Δ/n)`
/// for `k` below `n`, the division a whole one toward 0; the end's own place is not tested.
pub fn laser_places(from: (f32, f32), to: (f32, f32)) -> Vec<(f32, f32)> {
    let (fx, fy) = (from.0.trunc(), from.1.trunc());
    let (dx, dy) = (to.0.trunc() - fx, to.1.trunc() - fy);
    let length = f64::from(dx).hypot(f64::from(dy));
    let n = crate::fight::truncated(length / f64::from(LASER_SEGMENT)).max(1);
    let steps = u16::try_from(n).unwrap_or(u16::MAX);
    let n = f32::from(steps);
    let (sx, sy) = ((dx / n).trunc(), (dy / n).trunc());
    (0..steps)
        .map(|k| {
            let k = f32::from(k);
            (fx + k * sx, fy + k * sy)
        })
        .collect()
}

/// Whether a way leads round the closed cell `closed` from its neighbour `before` to its neighbour
/// `beyond` through its other neighbours, every one passing `passes`: clockwise round the ring
/// from `before`, else anticlockwise.
fn round(before: Cell, closed: Cell, beyond: Cell, passes: impl Fn(Cell) -> bool) -> bool {
    let offset = (before.0 - closed.0, before.1 - closed.1);
    let Some(start) = RING.iter().position(|&ring| ring == offset) else {
        return false;
    };
    let way = |turns: &mut dyn Iterator<Item = usize>| {
        for turn in turns {
            let (dx, dy) = RING[turn % RING.len()];
            let cell = (closed.0 + dx, closed.1 + dy);
            if !passes(cell) {
                return false;
            }
            if cell == beyond {
                return true;
            }
        }
        true
    };
    way(&mut (start..start + 8)) || way(&mut (start..start + 8).rev())
}

/// The walkable neighbours of `cell` on one layer, by `walkable`: round a corner, not between two
/// cells that touch at it.
pub fn around(cell: Cell, walkable: impl Fn(Cell) -> bool) -> impl Iterator<Item = Cell> {
    STEPS.iter().filter_map(move |&(dx, dy)| {
        let next = (cell.0 + dx, cell.1 + dy);
        let corner = dx != 0 && dy != 0;
        let between =
            corner && !(walkable((cell.0 + dx, cell.1)) && walkable((cell.0, cell.1 + dy)));
        (!between && walkable(next)).then_some(next)
    })
}

/// How near each other along a line, in cells, its crossings of a column's edge and of a row's
/// make it pass a corner: a point of the world in `f32` carries about 6·10⁻⁴ of a cell (a
/// coordinate of 300,000 units to 0.03), so that a line between two cells' centres along their
/// diagonal passes a hair beside the corners it runs through.
const CORNER: f32 = 2e-3;

/// Whether the straight line from `a` to `b` on the ground crosses walkable cells only, but
/// for the cell of `a`.
///
/// Every cell the line passes through counts, cell by cell along it, and where it passes a
/// corner, the two cells beside the corner too: a hero cannot slip between two cells that touch
/// at a corner.
pub fn clear(a: Point, b: Point, walkable: impl Fn(Cell) -> bool) -> bool {
    clear_by(a, b, &walkable, &walkable)
}

/// Whether the straight line from `a` to `b` crosses only cells that `crossed` takes, but for
/// the cell of `a`, and passes a corner only between two cells that `beside` takes: as
/// [`clear`], for a line that keeps to some cells, a way's, while a corner it passes needs only
/// cells that may be walked on beside it, as the way's own diagonal steps do ([`around`]).
pub fn clear_by(
    a: Point,
    b: Point,
    crossed: impl Fn(Cell) -> bool,
    beside: impl Fn(Cell) -> bool,
) -> bool {
    let (mut cell, end) = (cell_at(a), cell_at(b));
    let d = (b.0 - a.0, b.1 - a.1);
    let step = (sign(d.0), sign(d.1));
    // The line's parameter at its next crossing of a column's and of a row's edge, and between
    // two crossings.
    let next = |p: f32, d: f32| {
        if d > 0.0 {
            (p.floor() + 1.0 - p) / d
        } else if d < 0.0 {
            (p - p.floor()) / -d
        } else {
            f32::INFINITY
        }
    };
    let (mut tx, mut ty) = (next(a.0, d.0), next(a.1, d.1));
    let (dx, dy) = (1.0 / d.0.abs(), 1.0 / d.1.abs());
    let length = d.0.hypot(d.1);
    let cells = (end.0 - cell.0).abs() + (end.1 - cell.1).abs();
    for _ in 0..cells {
        if (tx - ty).abs() * length < CORNER {
            // Through a corner.
            if !beside((cell.0 + step.0, cell.1)) || !beside((cell.0, cell.1 + step.1)) {
                return false;
            }
            cell = (cell.0 + step.0, cell.1 + step.1);
            tx += dx;
            ty += dy;
        } else if tx < ty {
            cell.0 += step.0;
            tx += dx;
        } else {
            cell.1 += step.1;
            ty += dy;
        }
        if !crossed(cell) {
            return false;
        }
        if cell == end {
            break;
        }
    }
    true
}

/// A door's outer and inner points as cells (docs/re/ai.md, "Houses and doors"; #273, #431;
/// docs/decisions/fight.md, "Doors' measured points and giving up"),
/// measured from the doors' models, placements and the floors' grids rather than taken from the
/// client's table of its types (`0x43B290`): of the four cells that share a side with the door's
/// own, the one that lies the most along the door's normal on each side of its leaf.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorPoints {
    /// The door's cell, its trigger's, and its normal on the grid toward the floor's side:
    /// `(u_y, −u_x)` of its leaf's direction `u`, away from the viewer.
    door: Cell,
    normal: Point,
    /// The cell on the floor's side and the one on the other, each with whether it is walkable
    /// on the building's floor (`true`) or on the ground; `None` where no cell of the side is.
    pub inner: Option<(Cell, bool)>,
    pub outer: Option<(Cell, bool)>,
}

/// The four cells that share a side with a cell.
const SIDES: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

impl DoorPoints {
    /// The points of the door on cell `door` whose leaf runs along `along` on the grid (its
    /// type's heading, `items.pak +0x57`), by `walkable(cell, floor)`, a cell's walkability on the
    /// building's floor or on the ground: the inner point the cell of the floor's side walkable
    /// on the floor, else on the ground, and the outer the cell of the other side walkable on the
    /// ground, else on the floor; so that a house's door has its inner point on the floor and its
    /// outer on the ground, and a door with the same on both sides a point on each.
    pub fn of(door: Cell, along: Point, walkable: impl Fn(Cell, bool) -> bool) -> Self {
        let normal = (along.1, -along.0);
        #[expect(
            clippy::cast_precision_loss,
            reason = "a step of one cell along an axis"
        )]
        let best = |toward: f32, floor: bool| {
            SIDES
                .iter()
                .map(|&(dx, dy)| {
                    let lies = toward * (dx as f32 * normal.0 + dy as f32 * normal.1);
                    ((door.0 + dx, door.1 + dy), lies)
                })
                .filter(|&(cell, lies)| lies > 0.0 && walkable(cell, floor))
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(cell, _)| (cell, floor))
        };
        Self {
            door,
            normal,
            inner: best(1.0, true).or_else(|| best(1.0, false)),
            outer: best(-1.0, false).or_else(|| best(-1.0, true)),
        }
    }

    /// The point that a creature at `here` (in cells), on a building's floor or not (`on_floor`),
    /// walks to for the door (`0x53A170`): the inner point on the floor and the outer on the
    /// ground where one lies on the floor and the other on the ground, as the client's types of a
    /// pair give them; otherwise the one on its own side of the leaf, as its types of two points
    /// give the nearer; the other where its side has none.
    pub fn near(&self, here: Point, on_floor: bool) -> Option<Cell> {
        let cell = |point: Option<(Cell, bool)>| point.map(|(cell, _)| cell);
        if let (Some((inner, true)), Some((outer, false))) = (self.inner, self.outer) {
            return Some(if on_floor { inner } else { outer });
        }
        #[expect(
            clippy::cast_precision_loss,
            reason = "a global cell, below 6,400, is exact in an f32"
        )]
        let centre = (self.door.0 as f32 + 0.5, self.door.1 as f32 + 0.5);
        let side = (here.0 - centre.0) * self.normal.0 + (here.1 - centre.1) * self.normal.1;
        if side > 0.0 {
            cell(self.inner).or(cell(self.outer))
        } else {
            cell(self.outer).or(cell(self.inner))
        }
    }
}

/// -1, 0 or 1 by the sign of `v`.
fn sign(v: f32) -> i32 {
    if v > 0.0 {
        1
    } else if v < 0.0 {
        -1
    } else {
        0
    }
}

/// The bits of a creature's flags word (`+0x1F4`) that stop the hero: a hostile creature, awake
/// (bit 0) or of a dormant group (bit 1).
const STOPS_THE_HERO: u32 = 0x3;
/// The bit of the flags word that the creature maker sets on a hostile creature (`0x480D40`).
pub const HOSTILE: u32 = 0x1;
/// The bit of a creature's flags word that keeps it from stopping others: the critters', which
/// their constructor sets ([`constructed`]).
pub const CRITTER: u32 = 0x100_0000;
/// The bit of a `Creature.pak` record's flags of the big creatures, which stop no step by their
/// cell (`0x426CB0`).
pub const BIG: u8 = 0x02;
/// The bit of a `Creature.pak` record's flags of the types that fly (`0x426CF0`): the crows 513,
/// 589 and 590, the giant fly 193 and the hornets 190, 335 and 336.
pub const FLIES: u8 = 0x01;
/// The bit of a `Creature.pak` record's flags whose creatures the constructor makes critters
/// (`0x52DE40`).
const CRITTER_RECORD: u8 = 0x20;
/// The bit of a creature's flags word of a flyer aloft (`+0x1F4` bit `0x200000`), which lets it
/// through the creatures in its way (`0x4F7E10`) and raises it over the ground as it moves
/// (`0x5941A0`; docs/re/ai.md, "The flyers"); the constructor sets it on the hornets
/// ([`constructed`]).
pub const FLYING: u32 = 0x20_0000;
/// The types that the constructor makes flying: the hornets 190, 335 and 336 (`0x52E2DC`).
const BORN_FLYING: [u32; 3] = [190, 335, 336];

/// How a creature or an object stands in the others' way, as the client's test of a step has it
/// stop another's step into its cell (`0x4F7E10`, docs/re/movement.md, "The objects in the
/// way").
///
/// A creature stops others only when it is alive, not big (its `Creature.pak` flags' bit
/// `0x02`) and not a critter (its flags word's bit `0x1000000`, which only a fill's critters keep
/// from their constructor, [`constructed`]); and it stops the hero, of id 1,
/// only when its flags word has bit 0 or 1 (`CreateNPC`'s tags `0x12` and `0x13`: the monsters,
/// the start's captain), every other creature, of an id above 16, whatever its flags.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct InTheWay {
    /// Whether it stops the others' steps: not big, not a critter.
    pub stops: bool,
    /// Whether it stops the hero's too: its flags word has bit 0 or 1.
    pub hostile: bool,
    /// Whether it is a creature, which crowds another in its cell (`0x54FCB0` counts the types
    /// of the categories 2, 3 and `0x20`, `0x426610`); an object is not.
    pub creature: bool,
}

impl InTheWay {
    /// An object of category 4 (a chest, a barrel, a vase, a coffin, a cabinet, a book stand, a
    /// shrine), which `0x4F7E10` has stop a creature of id above 16 as a creature does, not the
    /// hero.
    pub fn object() -> Self {
        Self {
            stops: true,
            hostile: false,
            creature: false,
        }
    }

    /// A creature whose `Creature.pak` record has `record_flags` and whose flags word is `word`.
    pub fn of(record_flags: u8, word: u32) -> Self {
        Self {
            stops: record_flags & BIG == 0 && word & CRITTER == 0,
            hostile: word & STOPS_THE_HERO != 0,
            creature: true,
        }
    }

    /// Whether it stops a step into its cell (`0x4F7E10`): the hero's (`hero`) when it is
    /// hostile, another's whenever it stops the others' at all.
    pub fn stops_step(self, hero: bool) -> bool {
        self.stops && (self.hostile || !hero)
    }
}

/// The guards' mode of the flags word (`CreateNPC`'s tag `0x46`).
const GUARDS_MODE: u32 = 0x4000;
/// The soldiers' class (`Creature.pak +4`, `0x43ADC0`).
const SOLDIERS: u8 = 7;

/// Whether a follower in its master's list (`+0x39C`) stops its master's steps all the same
/// (`0x4F7E10`): only where it is hostile to the master (`hostile`, `0x548F60`), of the soldiers'
/// class 7 or of the guards' mode (its flags word `word`'s bit `0x4000`); else its master steps
/// through it whatever its flags, a summoned one's bit 0 among them (#1013).
pub fn stops_its_master(hostile: bool, class: u8, word: u32) -> bool {
    hostile || class == SOLDIERS || word & GUARDS_MODE != 0
}

/// The bits that the constructor (`0x52DE40`) sets on the flags word of a creature of type
/// `creature`, whose `Creature.pak` record has `record_flags`: [`CRITTER`] on the critters, some
/// types by their numbers and the types whose record has [`CRITTER_RECORD`], and [`FLYING`] on
/// the hornets ([`BORN_FLYING`]), which so fly from their making (#2569).
/// `CreateNPC` writes the whole word from its tags (`0x4839F6`), so that only a fill's creatures
/// keep them (a fill's rabbit `0x1000040`, `CreateNPC`'s chickens `0x20` alone).
pub fn constructed(creature: u32, record_flags: u8) -> u32 {
    let critter = matches!(
        creature,
        0x47 | 0x4B
            | 0x201..=0x204
            | 0x24D
            | 0x24E
            | 0x250..=0x254
            | 0x230..=0x233
            | 0x235
            | 0x236
    ) || record_flags & CRITTER_RECORD != 0;
    [
        (critter, CRITTER),
        (BORN_FLYING.contains(&creature), FLYING),
    ]
    .into_iter()
    .filter_map(|(set, bit)| set.then_some(bit))
    .sum()
}

/// The flags word (`+0x1F4`) that `CreateNPC` (`0x482510`) makes from a record's operand-less
/// tags, in order (docs/02 §7.3): one mode in the low 16 bits, the last of the mode tags; a few
/// tags add bits of their own, `0x45` its `0x2000` beside the mode and the others above it, and
/// `0x85` and `0x8A` clear the mode.
pub fn flags_word(tags: impl IntoIterator<Item = u8>) -> u32 {
    let (mut mode, mut more) = (0u32, 0u32);
    for tag in tags {
        match tag {
            0x12 => mode = 0x1,
            0x13 => mode = 0x2,
            0x14 => mode = 0,
            0x2B => mode = 0x8,
            0x2E => mode = 0x10,
            0x30 => mode = 0x20,
            0x2F | 0x31 => mode = 0x40,
            0x32 => mode = 0x80,
            0x42 => mode = 0x400,
            0x43 => mode = 0x800,
            0x44 => mode = 0x1000,
            0x46 => mode = 0x4000,
            0x4C => mode = 0x8000,
            0x45 => more |= 0x2000,
            0x50 => more |= 0x1_0000,
            0x74 => more |= 0x800_0000,
            0x85 => {
                mode = 0;
                more |= 0x200_0000;
            }
            0x8A => {
                mode = 0;
                more |= 0x1000_0000;
            }
            _ => {}
        }
    }
    mode | more
}

/// The flags word that a `SetNPCState` record's operand-less tags make, in order, 0 for none
/// (`0x48BB40`, docs/re/netscript.md, "`SetNPCState`"): the modes of [`flags_word`], each of which
/// replaces the low 16 bits, so that a mode after `0x45` takes its `0x2000` away, unlike
/// `CreateNPC`'s; `0x45`, `0x50` and `0x74` add their bits, `0x85` and `0x8A` clear the mode and
/// set theirs.
pub fn state_word(tags: impl IntoIterator<Item = u8>) -> u32 {
    let mut word = 0u32;
    for tag in tags {
        let mode = |value: u32| (word & 0xFFFF_0000) | value;
        word = match tag {
            0x12 => mode(0x1),
            0x13 => mode(0x2),
            0x14 => mode(0),
            0x2B => mode(0x8),
            0x2E => mode(0x10),
            0x30 => mode(0x20),
            0x2F | 0x31 => mode(0x40),
            0x32 => mode(0x80),
            0x42 => mode(0x400),
            0x43 => mode(0x800),
            0x44 => mode(0x1000),
            0x46 => mode(0x4000),
            0x4C => mode(0x8000),
            0x45 => word | 0x2000,
            0x50 => word | 0x1_0000,
            0x74 => word | 0x800_0000,
            0x85 => mode(0x200_0000),
            0x8A => mode(0x1000_0000),
            _ => word,
        };
    }
    word
}

/// The bits of a creature's flags word that a `SetNPCState`'s word leaves as they were
/// (`0x461540`): `0x2000` and the boss's `0x80000` among them.
const KEPT_BY_STATE: u32 = 0x668_2304;

/// The bits of a member's flags word that a `SetGroupState`'s word leaves as they were
/// (`0x49F0ED`): the boss's `0x80000`, the raised dead's `0x2000000` and others.
const KEPT_BY_GROUP: u32 = 0x668_2304;

/// A member's flags word `old` after a `SetGroupState` whose tags make `word` ([`state_word`],
/// `0x49E760`, #1021): the record's word with the old one's [`KEPT_BY_GROUP`] bits, or the old
/// word where the record makes none. The original carries each member's kept bits on to the
/// members after it, which the game does not follow (docs/re/netscript.md, "`SetGroupState`").
pub fn grouped_word(old: u32, word: u32) -> u32 {
    if word == 0 {
        old
    } else {
        word | (old & KEPT_BY_GROUP)
    }
}

/// Whether a flags word `word` has a creature stop the hero's steps ([`STOPS_THE_HERO`]).
pub fn stops_the_hero(word: u32) -> bool {
    word & STOPS_THE_HERO != 0
}

/// A creature's flags word `old` after a `SetNPCState` whose tags make `word` ([`state_word`])
/// (`0x461540`): the record's word with the old one's [`KEPT_BY_STATE`] bits, or the old word
/// where the record makes none.
pub fn stated_word(old: u32, word: u32) -> u32 {
    if word == 0 {
        old
    } else {
        word | (old & KEPT_BY_STATE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_big_types_walk_wide_by_their_radius() {
        for creature in [35, 39, 40, 49, 51, 54, 56, 57, 58, 59, 77, 96, 97, 98] {
            assert_eq!(radius(creature), 1, "{creature}");
        }
        for creature in [52, 53, 55, 74, 88, 100, 101, 102, 103] {
            assert_eq!(radius(creature), 2, "{creature}");
        }
        // The minotaurs, the second big demon, an orc, and the types above 103 walk narrow.
        for creature in [38, 41, 42, 43, 94, 104, 0] {
            assert_eq!(radius(creature), 0, "{creature}");
        }
    }

    /// A fence along the row 10, but the cell (13, 10), and a wall from the column 14 on.
    fn fenced(cell: Cell) -> bool {
        cell.0 < 14 && (cell.1 != 10 || cell.0 == 13)
    }

    #[test]
    fn a_wide_walkers_square_and_corners() {
        // The square takes the whole five by five, or three by three.
        assert!(square_passes((5, 5), 2, fenced) && !square_passes((5, 8), 2, fenced));
        assert!(square_passes((5, 8), 1, fenced) && !square_passes((5, 9), 1, fenced));
        assert!(square_passes((5, 9), 0, fenced));
        // The search's cell: the corners off its row and column, not the cells beside it.
        assert!(!wide_passes((13, 10), 1, fenced));
        assert!(!wide_passes((12, 11), 1, fenced));
        // A lone closed cell straight beside a cell closes nothing (the row's and the column's
        // cells are not tested), its corner does.
        let lone = |cell: Cell| cell != (6, 5);
        assert!(wide_passes((5, 5), 1, lone) && wide_passes((5, 5), 2, |c| c != (7, 5)));
        assert!(!wide_passes((5, 6), 1, lone) && !wide_passes((6, 5), 1, lone));
        assert!(
            !wide_passes((5, 5), 2, |c| c != (7, 7)) && wide_passes((5, 5), 1, |c| c != (7, 7))
        );
    }

    #[test]
    fn a_wide_walkers_marks_before_its_search() {
        // A clear line marks nothing.
        assert!(wide_marks((5, 4), (5, 2), 1, fenced).is_empty());
        // Failing at once by the fence: the squares of its line to the fence, the three by three
        // about its next cells to four steps, and the five by five about it.
        let marks = wide_marks((5, 8), (5, 14), 1, fenced);
        for cell in [(3, 6), (7, 10), (4, 9), (6, 9), (4, 11), (6, 12)] {
            assert!(marks.contains(&cell), "{cell:?}");
        }
        assert!(!marks.contains(&(5, 13)) && !marks.contains(&(8, 8)));
        // Failing far down its line: the squares to the fence, no three by three past it.
        let far = wide_marks((5, 2), (5, 14), 1, fenced);
        assert!(far.contains(&(6, 10)) && far.contains(&(3, 0)) && !far.contains(&(5, 11)));
        // A straight step after the first counts one: failing at the second, one cell more.
        assert!(wide_marks((5, 7), (5, 14), 1, fenced).contains(&(5, 11)));
        // Across, the same, the fence turned along a column.
        let turned = |(x, y): Cell| fenced((y, x));
        assert!(wide_marks((7, 5), (14, 5), 1, turned).contains(&(11, 5)));
        assert!(wide_marks((8, 5), (14, 5), 1, turned).contains(&(12, 5)));
        // A diagonal step counts two, before the line fails and after.
        let corner = |cell: Cell| cell != (8, 8);
        assert!(!wide_marks((5, 5), (11, 11), 1, corner).contains(&(9, 9)));
        let first = |cell: Cell| cell != (7, 7);
        let after = wide_marks((5, 5), (11, 11), 1, first);
        assert!(after.contains(&(8, 8)) && !after.contains(&(9, 9)));
    }

    #[test]
    fn a_place_at_the_hero_moves_to_the_first_free_point_about_it() {
        let hero = [1000, 2000];
        // Its own point where the hero's cell is free, as `CPOS:hero` asks.
        assert_eq!(about_hero(hero, true, Some(hero), |_| true), hero);
        // Its own point taken, the first of the twelve: 0 degrees, then 30 and 60 degrees.
        let taken = |point: [i32; 2]| point != hero;
        assert_eq!(about_hero(hero, true, Some(hero), taken), [1060, 2000]);
        let east = |point: [i32; 2]| point != hero && point[0] < 1059;
        assert_eq!(about_hero(hero, true, Some(hero), east), [1051, 2029]);
        let further = |point: [i32; 2]| point != hero && point[0] < 1051;
        assert_eq!(about_hero(hero, true, Some(hero), further), [1030, 2051]);
        // At 90 and 180 degrees, each truncated.
        let north = |point: [i32; 2]| point[1] > 2059;
        assert_eq!(about_hero(hero, true, None, north), [1000, 2060]);
        let west = |point: [i32; 2]| point[0] < 941;
        assert_eq!(about_hero(hero, true, None, west), [940, 2000]);
        // A grave's creature, of no point asked, takes the first free one; none free, the
        // hero's own; on a floor the hero's own whatever is free.
        assert_eq!(about_hero(hero, true, None, |_| true), [1060, 2000]);
        assert_eq!(about_hero(hero, true, None, |_| false), hero);
        assert_eq!(about_hero(hero, false, Some(hero), |_| false), hero);
        assert_eq!(about_hero(hero, false, None, |_| true), hero);
    }

    #[test]
    fn with_no_way_the_walker_heads_for_the_last_cell_of_its_line_that_passes() {
        // The start's novice outside the chapel, sent to its benches on the ground (#2481): her
        // line passes the porch and the door's entrance, and the chapel's mass ends it.
        let mass = |(_, y): Cell| y > 2518;
        assert_eq!(no_way_end((3239, 2524), (3237, 2514), mass), (3238, 2519));
        // An open line ends at its target, a long one after its fourteenth cell.
        let open = |_| true;
        assert_eq!(no_way_end((0, 0), (5, 0), open), (5, 0));
        assert_eq!(no_way_end((0, 0), (30, 0), open), (14, 0));
        assert_eq!(no_way_end((0, 0), (-30, -30), open), (-14, -14));
        // Its first cell closed, the walker's own.
        assert_eq!(no_way_end((0, 0), (5, 0), |(x, _)| x != 1), (0, 0));
        // Already there, there.
        assert_eq!(no_way_end((2, 2), (2, 2), open), (2, 2));
    }

    #[test]
    fn a_change_of_floor_is_a_cell_like_the_others_on_one_floor() {
        // The walker and the target on the ground: an entrance, an exit, a stair are crossed.
        assert_eq!(change(0, 0, 0, 1), Change::Ordinary);
        assert_eq!(change(1, 1, 1, 0), Change::Ordinary);
        assert_eq!(change(2, 2, 2, 3), Change::Ordinary);
    }

    #[test]
    fn a_change_of_floor_is_taken_only_toward_the_targets_floor() {
        // From the ground into a house's floor 2: in, then up.
        assert_eq!(change(0, 2, 0, 1), Change::Taken);
        assert_eq!(change(0, 2, 1, 2), Change::Taken);
        // Never back onto the walker's own floor: an exit on the way in is closed.
        assert_eq!(change(0, 2, 1, 0), Change::Closed);
        // Nor away from the target's floor.
        assert_eq!(change(1, 3, 2, 0), Change::Closed);
        assert_eq!(change(4, 1, 2, 3), Change::Closed);
        // From the target's floor itself the test lets a change on, as the original's does; the
        // search has ended there before.
        assert_eq!(change(0, 2, 2, 3), Change::Taken);
        // Down from floor 1 onto the ground, and down a stair toward it.
        assert_eq!(change(1, 0, 1, 0), Change::Taken);
        assert_eq!(change(2, 0, 2, 1), Change::Taken);
        // A change onto the floor it leaves is no change.
        assert_eq!(change(0, 1, 1, 1), Change::Closed);
    }

    #[test]
    fn a_laser_tests_the_start_of_each_whole_segment_but_not_its_end() {
        // Three cells and a half off along x: three segments of 62, from the start.
        assert_eq!(
            laser_places((100.7, 50.2), (288.0, 50.0)),
            vec![(100.0, 50.0), (162.0, 50.0), (224.0, 50.0)]
        );
        // Nearer than a cell: one segment, the start alone.
        assert_eq!(laser_places((0.0, 0.0), (20.0, 20.0)), vec![(0.0, 0.0)]);
        // Backward, the division toward 0.
        assert_eq!(
            laser_places((0.0, 0.0), (-110.0, 0.0)),
            vec![(0.0, 0.0), (-55.0, 0.0)]
        );
    }

    /// A wall along x = 5 from y = 0 to y = 8, the rest walkable.
    fn wall(cell: Cell) -> bool {
        !(cell.0 == 5 && (0..=8).contains(&cell.1))
    }

    /// One layer, the wall's.
    fn flat((cell, layer): (Cell, ())) -> Vec<(Cell, ())> {
        around(cell, wall).map(|next| (next, layer)).collect()
    }

    #[test]
    fn a_straight_way_walks_the_lines_whole_cells() {
        // Along x, then a step along y where the error reaches the span along x.
        let mut line = Line::new((0, 0), (4, 1));
        let cells: Vec<Cell> = (0..4).map(|_| line.advance()).collect();
        assert_eq!(cells, [(1, 0), (2, 1), (3, 1), (4, 1)]);
        let mut line = Line::new((0, 0), (1, -4));
        let cells: Vec<Cell> = (0..4).map(|_| line.advance()).collect();
        assert_eq!(cells, [(0, -1), (0, -2), (1, -3), (1, -4)]);
    }

    #[test]
    fn a_straight_way_lets_its_last_cell_through_but_not_its_first() {
        let open = |_| true;
        assert!(straight((0, 0), (5, 2), open));
        let closed_end = |cell: Cell| cell != (5, 2);
        assert!(straight((0, 0), (5, 2), closed_end));
        let closed_start = |cell: Cell| cell != (0, 0);
        assert!(!straight((0, 0), (5, 2), closed_start));
        // Across the wall along x = 5.
        assert!(!straight((2, 4), (8, 4), wall));
    }

    #[test]
    fn a_straight_way_goes_round_one_closed_cell_but_not_two() {
        let post = |cell: Cell| cell != (2, 0);
        assert!(straight((0, 0), (4, 0), post));
        let two = |cell: Cell| cell != (2, 0) && cell != (3, 0);
        assert!(!straight((0, 0), (4, 0), two));
        // The post with its neighbours above and below closed: both ways round meet one.
        let gate = |cell: Cell| cell.0 != 2 || cell.1.abs() > 1;
        assert!(!straight((0, 0), (4, 0), gate));
        // Only the neighbours above: the other way round.
        let above = |cell: Cell| cell != (2, 0) && cell != (2, -1) && cell != (1, -1);
        assert!(straight((0, 0), (4, 0), above));
    }

    #[test]
    fn after_a_way_round_a_straight_way_tests_a_cell_past_its_end() {
        // Two closed cells past the end stop it only where a way round came before.
        let past = |cell: Cell| cell != (5, 0) && cell != (6, 0);
        assert!(straight((0, 0), (4, 0), past));
        let both = |cell: Cell| past(cell) && cell != (2, 0);
        assert!(!straight((0, 0), (4, 0), both));
    }

    #[test]
    fn the_way_goes_round_a_wall() {
        let way: Vec<Cell> = path(((2, 4), ()), (8, 4), flat)
            .unwrap()
            .into_iter()
            .map(|(cell, _)| cell)
            .collect();
        assert_eq!(way.first(), Some(&(2, 4)));
        assert_eq!(way.last(), Some(&(8, 4)));
        assert!(way.iter().all(|&cell| wall(cell)));
        // Round the wall's end, steps of one cell.
        assert!(way.contains(&(5, 9)));
        assert!(
            way.windows(2)
                .all(|w| (w[0].0 - w[1].0).abs() <= 1 && (w[0].1 - w[1].1).abs() <= 1)
        );
        // Out of the window, or walled in.
        assert_eq!(path(((0, 0), ()), (40, 0), flat), None);
        assert_eq!(path(((2, 4), ()), (8, 4), |_| Vec::new()), None);
    }

    #[test]
    fn a_far_target_is_brought_nearer_along_the_line() {
        let open = |_: Cell| true;
        // Within 25 along each axis, as it is.
        assert_eq!(nearer((10, 10), (35, -15), open), (35, -15));
        // Farther, 27 steps of the distance plus 1 along the line: 40 cells off, 26 of them.
        assert_eq!(nearer((10, 10), (10, 50), open), (10, 36));
        assert_eq!(nearer((0, 0), (-60, 30), open), (-23, 11));
        // The chapel's walk of #1344, as the original took it.
        assert_eq!(nearer((3236, 2511), (3986, 1813), open), (3255, 2493));
        // The farthest of the line that may be stood on; none, the cell of 2 steps all the same.
        let wall = |cell: Cell| cell.1 < 30;
        assert_eq!(nearer((10, 10), (10, 50), wall), (10, 29));
        assert_eq!(nearer((10, 10), (10, 50), |_| false), (10, 11));
    }

    #[test]
    fn a_root_rounds_to_the_nearest() {
        let roots = [0, 1, 2, 3, 4, 6, 7, 1_049_704].map(rounded_root);
        assert_eq!(roots, [0, 1, 1, 2, 2, 2, 3, 1_025]);
    }

    #[test]
    fn a_target_it_may_not_step_into_is_reached_beside_it() {
        let chest = (5, 5);
        let closed = |cell: Cell| cell != chest;
        // A target it may step into stays.
        assert_eq!(goal((0, 0), (5, 6), closed), Goal::Cell((5, 6)));
        // A closed one is reached beside it, whichever side the way comes to first.
        assert_eq!(goal((0, 5), chest, closed), Goal::Around(chest));
        assert_eq!(goal((0, 5), chest, |_| false), Goal::Around(chest));
        // The walker beside it: no search, whatever comes before its cell in the order.
        assert_eq!(goal((6, 6), chest, closed), Goal::Beside);
        assert_eq!(goal((4, 4), chest, closed), Goal::Beside);
    }

    #[test]
    fn a_way_beside_a_closed_target_ends_where_the_search_first_comes_beside_it() {
        // The start's book stand: a pond between the shore and the stand's island, whose near
        // side is cut off by the stand itself; a bridge leads from the shore to the far side.
        // The nearest neighbour by distance, (5, 4), lies on the cut-off side.
        let stand = (5, 5);
        let open = |cell: Cell| match cell {
            (_, y) if y <= 0 => true,    // the shore
            (8, 1..=5) => true,          // the bridge
            (5..=7, 6) | (5, 4) => true, // the island's sides
            _ => false,
        };
        let neighbours = |(cell, ()): (Cell, ())| {
            STEPS
                .iter()
                .map(|&(dx, dy)| (cell.0 + dx, cell.1 + dy))
                .filter(|&next| open(next))
                .map(|next| (next, ()))
                .collect::<Vec<_>>()
        };
        let way = path_beside(((5, 0), ()), stand, |()| true, neighbours).unwrap_or_default();
        assert_eq!(way.last().map(|place| place.0), Some((6, 6)));
        assert!(way.iter().any(|place| place.0 == (8, 3)));
        // To the cut-off cell itself, no way.
        assert_eq!(path(((5, 0), ()), (5, 4), neighbours), None);
    }

    #[test]
    fn no_way_slips_between_two_cells_that_touch_at_a_corner() {
        let walkable = |cell: Cell| cell != (5, 5) && cell != (6, 6);
        // From the centre of (5, 6) to that of (6, 5).
        assert!(!clear((5.5, 6.5), (6.5, 5.5), walkable));
        let way = path(((5, 6), ()), (6, 5), |(cell, layer)| {
            around(cell, walkable)
                .map(|next| (next, layer))
                .collect::<Vec<_>>()
        })
        .unwrap();
        assert!(way.len() > 3, "{way:?}");
        // Along a row, and past a single corner.
        assert!(clear((2.5, 2.5), (9.5, 2.5), walkable));
        assert!(clear((4.5, 4.5), (5.5, 3.5), walkable));
        // Not through the wall; a point's cell is the one it lies in.
        assert!(!clear((2.5, 4.5), (8.5, 4.5), wall));
        assert_eq!(cell_at((5.99, -0.01)), (5, -1));
    }

    #[test]
    fn a_line_a_hair_beside_a_corner_passes_the_corner() {
        // Two cells' centres far out in the world, as they come back from its `f32` coordinates,
        // a few ten-thousandths of a cell off: the line between them on their diagonal crosses
        // the two cells alone and asks only the cells beside the corner (#981).
        let (a, b) = ((5940.5004, 403.4996), (5939.4997, 404.5003));
        let ends = |cell: Cell| cell == (5940, 403) || cell == (5939, 404);
        assert!(clear_by(a, b, ends, |_| true));
        assert!(!clear_by(a, b, ends, |cell| cell != (5940, 404)));
        // A line that passes a tenth of a cell beside it crosses a third cell.
        assert!(!clear_by((5940.6, 403.5), (5939.5, 404.5), ends, |_| true));
    }

    #[test]
    fn a_door_leads_onto_the_inside_layer() {
        // The ground: a house of cells x 4..=6, y 4..=6 with its door at (5, 6); the house's
        // layer: its inside, the same cells, the door again.
        let walkable = |(x, y): Cell, inside: bool| {
            let house = (4..=6).contains(&x) && (4..=6).contains(&y);
            (x, y) == (5, 6) || if inside { house } else { !house }
        };
        let neighbours = |(cell, inside): (Cell, bool)| {
            let mut out: Vec<(Cell, bool)> = around(cell, |c| walkable(c, inside))
                .map(|c| (c, inside))
                .collect();
            if cell == (5, 6) {
                out.push((cell, !inside));
            }
            out
        };
        let way = path(((5, 9), false), (5, 4), neighbours).unwrap();
        assert_eq!(way.last(), Some(&((5, 4), true)));
        let through = way.windows(2).find(|w| w[0].1 != w[1].1).unwrap();
        assert_eq!(through, [((5, 6), false), ((5, 6), true)]);
        // The door's cell lies on both layers: the way to it ends on the level asked for, and on
        // the nearer when none is (#208).
        let to_door = |arrives: fn(bool) -> bool| {
            path_onto(((5, 9), false), (5, 6), arrives, neighbours)
                .and_then(|way| way.last().copied())
        };
        assert_eq!(to_door(|_| true), Some(((5, 6), false)));
        assert_eq!(to_door(|inside| inside), Some(((5, 6), true)));
    }

    #[test]
    fn set_npc_state_tags_make_a_word_that_replaces_the_creatures_but_its_kept_bits() {
        assert_eq!(state_word([]), 0);
        assert_eq!(state_word([0x12]), 0x1);
        assert_eq!(state_word([0x46]), 0x4000);
        assert_eq!(state_word([0x74, 0x2B]), 0x800_0008);
        // A mode after `0x45` takes its bit away, unlike `CreateNPC`'s word.
        assert_eq!(state_word([0x45, 0x12]), 0x1);
        assert_eq!(flags_word([0x45, 0x12]), 0x2001);
        assert_eq!(state_word([0x12, 0x45]), 0x2001);
        assert_eq!(state_word([0x50, 0x85]), 0x201_0000);
        assert_eq!(state_word([0x13, 0x14]), 0);
        // The captain of 52,39 (`0E 46 13`) made a guard: its mode is replaced, a boss's bit
        // and the bit `0x2000` stay.
        let captain = flags_word([0x0E, 0x46, 0x13]) | 0x8_0000 | 0x2000;
        assert_eq!(stated_word(captain, state_word([0x46])), 0x8_6000);
        assert_eq!(stated_word(captain, 0), captain);
    }

    #[test]
    fn create_npc_tags_make_the_flags_word() {
        // The guards (`0E 46`), the captain (`0E 46 13`), the monsters (`08 12`).
        assert_eq!(flags_word([0x0E, 0x46]), 0x4000);
        assert_eq!(flags_word([0x0E, 0x46, 0x13]), 0x2);
        assert_eq!(flags_word([0x08, 0x12]), 0x1);
        assert_eq!(flags_word([0x12, 0x45, 0x85]), 0x200_2000);
    }

    #[test]
    fn the_hero_is_stopped_by_the_hostile_alone_and_the_others_by_all() {
        let guard = InTheWay::of(0, flags_word([0x0E, 0x46]));
        let captain = InTheWay::of(0, flags_word([0x0E, 0x46, 0x13]));
        let hero = InTheWay::of(0, 0);
        let chest = InTheWay::object();
        // The hero walks through the guard and past the chest, not through the captain.
        assert!(!guard.stops_step(true) && !chest.stops_step(true));
        assert!(captain.stops_step(true));
        // An NPC is stopped by the guard, the captain, the hero and the chest.
        assert!(
            [guard, captain, hero, chest]
                .iter()
                .all(|way| way.stops_step(false))
        );
        // A fill's critter, by its type or its record, keeps its constructor's bit, and it and a
        // big creature stop no one; they crowd another all the same, a chest does not.
        let critters = [
            InTheWay::of(0, flags_word([0x12]) | constructed(0x4B, 0)),
            InTheWay::of(CRITTER_RECORD, HOSTILE | constructed(295, CRITTER_RECORD)),
        ];
        let troll = InTheWay::of(BIG, flags_word([0x12]));
        for way in critters.iter().chain([&troll]) {
            assert!(!way.stops_step(false) && !way.stops_step(true), "{way:?}");
            assert!(way.creature);
        }
        assert!(!chest.creature);
        // `CreateNPC`'s chicken, its word written from its tags, stops the others, not the hero.
        let chicken = InTheWay::of(0, flags_word([0x30]));
        assert!(chicken.stops_step(false) && !chicken.stops_step(true));
    }

    #[test]
    fn a_follower_stops_its_master_only_hostile_a_soldier_or_a_guard() {
        // The Vampiress's wolf, of class 6 and the flags `0x101`, would stop her by its bit 0,
        // but not as her follower.
        assert!(InTheWay::of(0, 0x101).stops_step(true));
        assert!(!stops_its_master(false, 6, 0x101));
        assert!(stops_its_master(true, 6, 0x101));
        assert!(stops_its_master(false, SOLDIERS, 0x100));
        assert!(stops_its_master(false, 3, flags_word([0x46])));
    }

    #[test]
    fn the_constructor_marks_the_critters_by_their_types_and_records() {
        // The rabbits, their variants among them, the chickens, the small spiders: critters.
        for creature in [516, 592, 593, 560, 0x47] {
            assert_eq!(constructed(creature, 0), CRITTER, "{creature}");
        }
        // A pig and a soldier are not, unless the soldier's record says so.
        assert_eq!(constructed(520, 0) | constructed(295, 0), 0);
        assert_eq!(constructed(295, CRITTER_RECORD), CRITTER);
        // The hornets fly from their making, the crows and the giant fly not (#2569).
        for creature in [190, 335, 336] {
            assert_eq!(constructed(creature, FLIES), FLYING, "{creature}");
        }
        for creature in [513, 193] {
            assert_eq!(constructed(creature, FLIES) & FLYING, 0, "{creature}");
        }
    }

    #[test]
    fn a_houses_door_has_its_inner_point_on_the_floor_and_its_outer_on_the_ground() {
        let door = (10, 10);
        // A door of 28°, its leaf along the grid's +x: the floor up the grid's −y, the ground
        // down it.
        let floor = |cell: Cell| cell.1 < 10;
        let walkable = |cell: Cell, on_floor: bool| on_floor == floor(cell) && cell.1 != 10;
        let points = DoorPoints::of(door, (1.0, 0.0), walkable);
        assert_eq!(points.inner, Some(((10, 9), true)));
        assert_eq!(points.outer, Some(((10, 11), false)));
        assert_eq!(points.near((10.5, 14.0), false), Some((10, 11)));
        assert_eq!(points.near((10.5, 7.0), true), Some((10, 9)));
        // A door of 333°, its leaf along −y: the floor along −x.
        let floor = |cell: Cell| cell.0 < 10;
        let walkable = |cell: Cell, on_floor: bool| on_floor == floor(cell) && cell.0 != 10;
        let points = DoorPoints::of(door, (0.0, -1.0), walkable);
        assert_eq!(points.inner, Some(((9, 10), true)));
        assert_eq!(points.outer, Some(((11, 10), false)));
    }

    #[test]
    fn a_door_of_17_degrees_whose_cell_across_is_a_walls_has_its_outer_point_beside() {
        // Its leaf 13.5° off +x toward −y; the cell across on the ground's side a wall's.
        let along = (13.5_f32.to_radians().cos(), -13.5_f32.to_radians().sin());
        let walkable = |cell: Cell, on_floor: bool| match cell {
            (10, 9) => on_floor,
            (11, 10) | (9, 10) => !on_floor,
            _ => false,
        };
        let points = DoorPoints::of((10, 10), along, walkable);
        assert_eq!(points.inner, Some(((10, 9), true)));
        // Of the ground's cells beside, the one on the heading's side, the ground's side of the
        // leaf by a little.
        assert_eq!(points.outer, Some(((11, 10), false)));
    }

    #[test]
    fn at_a_door_with_ground_on_both_sides_a_creature_takes_the_point_on_its_own_side() {
        let walkable = |cell: Cell, on_floor: bool| !on_floor && cell != (10, 10);
        let points = DoorPoints::of((10, 10), (1.0, 0.0), walkable);
        assert_eq!(points.inner, Some(((10, 9), false)));
        assert_eq!(points.outer, Some(((10, 11), false)));
        assert_eq!(points.near((10.5, 6.0), false), Some((10, 9)));
        assert_eq!(points.near((12.0, 13.0), false), Some((10, 11)));
        // A side without a cell to stand on gives the other's.
        let one_side = |cell: Cell, on_floor: bool| !on_floor && cell == (10, 11);
        let points = DoorPoints::of((10, 10), (1.0, 0.0), one_side);
        assert_eq!(points.near((10.5, 6.0), false), Some((10, 11)));
    }

    #[test]
    fn revisiting_one_cell_on_another_floor_keeps_the_first_parent() {
        let route = path_onto(((0, 0), 0), (0, 0), |level| level == 2, |place| {
            match place {
                ((0, 0), 0) => vec![((1, 0), 0), ((0, 1), 0)],
                ((1, 0) | (0, 1), 0) => vec![((0, 0), 1)],
                ((0, 0), 1) => vec![((0, 0), 0), ((0, 0), 1), ((0, 0), 2)],
                _ => vec![],
            }
        });
        assert_eq!(route, Some(vec![((0, 0), 0), ((1, 0), 0), ((0, 0), 1), ((0, 0), 2)]));
    }

}
