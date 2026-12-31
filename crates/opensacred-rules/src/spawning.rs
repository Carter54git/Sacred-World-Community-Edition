//! The creatures that the sectors' `FillSector` records make at random as their sectors come
//! near (`0x47C610`, docs/re/spawning.md, "`FillSector`"): how many a record makes, of which
//! types by their weights, and on which cells. `opensacred-game` (`npcs`) reads the records and
//! places what they make; this module is the rule alone.
//!
//! The original rolls with the C library's `rand()` at every `Enter` and keeps the living
//! creatures while the area is the same (`+0xD7`, `0x47CCEC`–`0x47CDEF`); the game rolls with a
//! generator seeded by the sector and the record, so that a sector that comes back has the same
//! creatures where they were (docs/decisions/spawning.md, "Sectors' creatures kept and seeded"),
//! and skips small enclosed walkable pockets ([`is_open`]; docs/decisions/spawning.md, "Fills skip
//! isolated walkable pockets").
//!
//! Also the crabs and fish that a sector entered with no creatures kept puts in its waters
//! (`0x4939F0`, docs/re/spawning.md, "The waters' crabs and fish"): [`swimmers`].

use crate::Cell;

/// The tries at a cell for each creature (`0x47C610`).
const TRIES: u32 = 50;
/// The walkable cells in a row along an axis that a creature's cell needs after its own
/// (`0x45EF70`).
const ROW: i32 = 3;
/// The cell flag that refuses a creature, a settlement's ground (`+0x1E` bit 1, docs/02 §5.2).
const REFUSED: u8 = 0x2;
/// Minimum size of a 4-connected walkable component for a fill creature to spawn in it
/// (docs/decisions/spawning.md, "Fills skip isolated walkable pockets").
pub const MIN_OPEN_CELLS: usize = 160;
/// The `Creature.pak` classes whose records' density takes `SpawnAnimalsSP` rather than
/// `SpawnEnemysSP`.
const ANIMALS: [u8; 3] = [3, 4, 6];

/// A `FillSector` record of a sector's `Enter` function.
#[derive(Clone, Debug, PartialEq)]
pub struct Fill {
    /// `35:(a, b, area)`: `a` to `b` creatures per `area` cells.
    pub per_area: (u32, u32, u32),
    /// The `19:(type, weight, hostile)` entries, a bare `02:type` weighing 100, peaceful;
    /// `08` and `0E` already applied.
    pub entries: Vec<Entry>,
    /// Whether the record has `08`, every entry hostile, which keeps its animals at the detail 0
    /// ([`at_detail`]).
    pub hostile: bool,
    /// The flags word that its creatures take, 0 for none: no `FillSector` carries one, a
    /// `ReplaceSpawn` that changes the run gives it its own ([`crate::quests::Replacement`];
    /// `0x47D096`, `0x480FBE`; #3073).
    pub word: u32,
}

/// The farm and wild animals that a fill leaves out at the detail 0 (`DETAILLEVEL`, the table at
/// `0x47F774` over the types 513 to 593, `0x47CADD`): crows, bats, rabbits, pigs, cows, deer,
/// bulls, sheep and chickens.
const LEFT_OUT_AT_LOW_DETAIL: [u32; 30] = [
    513, 514, 515, 516, 520, 521, 522, 523, 524, 525, 526, 527, 528, 530, 531, 532, 533, 540, 541,
    544, 560, 561, 562, 563, 565, 566, 589, 590, 592, 593,
];

/// `fill` at the detail `detail` (0 to 2) of a game of one player: at 0 its entries of the
/// animals [`LEFT_OUT_AT_LOW_DETAIL`] are gone unless the record has `08` (`0x47CADD`).
pub fn at_detail(fill: &Fill, detail: u8) -> std::borrow::Cow<'_, Fill> {
    if detail > 0 || fill.hostile {
        return std::borrow::Cow::Borrowed(fill);
    }
    let mut kept = fill.clone();
    kept.entries
        .retain(|entry| !LEFT_OUT_AT_LOW_DETAIL.contains(&entry.creature));
    std::borrow::Cow::Owned(kept)
}

/// A type that a fill may make, its weight, and whether it is made hostile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub creature: u32,
    pub weight: u32,
    pub hostile: bool,
}

/// A sector's `SpawnValues`: its density in percent and its creatures' lowest and highest levels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpawnValues {
    pub density: u32,
    pub lowest: u32,
    pub highest: u32,
}

impl Default for SpawnValues {
    /// A sector without its record: no density added, levels from 1 up.
    fn default() -> Self {
        Self {
            density: 0,
            lowest: 1,
            highest: u32::MAX,
        }
    }
}

/// The balance's factors of the density: `SpawnAnimalsSP` for the animals' records, else
/// `SpawnEnemysSP`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Factors {
    pub animals: f32,
    pub enemies: f32,
}

/// Whether a record's density takes the animals' factor: its first type's class (the
/// `Creature.pak` record's `+4`) is 3, 4 or 6.
pub fn animals(first_class: Option<u8>) -> bool {
    first_class.is_some_and(|class| ANIMALS.contains(&class))
}

/// How many creatures a fill makes over a sector of 4,096 cells for a hero of `level`: its
/// `a` to `b` raised by the sector's density (`b` by all of it, `a` by all of it or by half when
/// `a = b`), the lower for a hero at or below the sector's lowest level, the higher at or above
/// its highest, one between at random otherwise; times the balance's factor (truncated), over
/// the record's area; at least 1.
pub fn count(
    fill: &Fill,
    values: SpawnValues,
    level: u32,
    factor: f32,
    rng: &mut impl Dice,
) -> u32 {
    count_in(fill, 4096, values, level, factor, rng)
}

/// How many creatures a `FillSector` or `FillRegion` (`0x47C610`) makes over `cells` cells for a
/// hero of `level`: as [`count`], scaled by `cells` in place of a sector's 4,096; at least 1.
pub fn count_in(
    fill: &Fill,
    cells: u32,
    values: SpawnValues,
    level: u32,
    factor: f32,
    rng: &mut impl Dice,
) -> u32 {
    let (a, b, area) = fill.per_area;
    let (a, b) = (a.min(b), a.max(b));
    let raised_a = if a == b {
        a + a * values.density / 200
    } else {
        a + a * values.density / 100
    };
    let raised_b = b + b * values.density / 100;
    let density = if level <= values.lowest {
        raised_a
    } else if level >= values.highest {
        raised_b
    } else {
        raised_a + rng.below(raised_b - raised_a + 1)
    };
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "a few dozen creatures, truncated as the client's integer density is"
    )]
    let density = (density as f32 * factor) as u32;
    let total = u64::from(cells) * u64::from(density) / u64::from(area.max(1));
    u32::try_from(total).unwrap_or(u32::MAX).max(1)
}

/// A type by the entries' weights, as the client picks it (`0x47C610`): `r` at random below the
/// weights' sum, then the first entry whose sum of weights so far reaches `r`, which gives the
/// first one more chance than its weight; `None` when they weigh nothing.
pub fn choose(entries: &[Entry], rng: &mut impl Dice) -> Option<Entry> {
    let total: u32 = entries.iter().map(|e| e.weight).sum();
    if total == 0 {
        return None;
    }
    let pick = rng.below(total);
    let mut sum = 0;
    entries.iter().copied().find(|e| {
        sum += e.weight;
        sum >= pick
    })
}

/// The directions of the row of walkable cells after a creature's cell, in the order tried
/// (`0x45EF70`).
const ROWS: [Cell; 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// Whether a creature of `class` may stand on `cell` by its flags: a cell of bit 1 refuses
/// every class whose low nibble is not 0 (`0x47C610`).
fn allowed(cell: Cell, class: u8, flags: &impl Fn(Cell) -> Option<u8>) -> bool {
    flags(cell).is_some_and(|f| f & REFUSED == 0 || class & 0xF == 0)
}

/// Whether `start` is walkable and belongs to a 4-connected walkable region of at least
/// [`MIN_OPEN_CELLS`] cells rather than an enclosed pocket (docs/decisions/spawning.md,
/// "Fills skip isolated walkable pockets").
pub fn is_open(start: Cell, walkable: &impl Fn(Cell) -> bool) -> bool {
    if !walkable(start) {
        return false;
    }
    let mut visited = std::collections::HashSet::with_capacity(MIN_OPEN_CELLS);
    visited.insert(start);
    let mut stack = vec![start];
    while let Some((x, y)) = stack.pop() {
        for next in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            if walkable(next) && visited.insert(next) {
                if visited.len() == MIN_OPEN_CELLS {
                    return true;
                }
                stack.push(next);
            }
        }
    }
    false
}

/// A cell at random inside the box of origin `(x0, y0)` and dimensions `(w, h)`.
fn anywhere_in((x0, y0): Cell, (w, h): (u32, u32), rng: &mut impl Dice) -> Option<Cell> {
    if w == 0 || h == 0 {
        return None;
    }
    Some((
        x0 + i32::try_from(rng.below(w)).ok()?,
        y0 + i32::try_from(rng.below(h)).ok()?,
    ))
}

/// A cell of the box of origin `origin` and dimensions `size` for a creature of `class`, of up to
/// 50 tried at random: one that `walkable` takes with three more in a row after it, along `+x`,
/// `-x`, `+y` or `-y`, that its flags allow, and that `free` takes.
fn spot_in(
    origin: Cell,
    size: (u32, u32),
    class: u8,
    rng: &mut impl Dice,
    walkable: &impl Fn(Cell) -> bool,
    flags: &impl Fn(Cell) -> Option<u8>,
    free: impl Fn(Cell) -> bool,
) -> Option<Cell> {
    (0..TRIES).find_map(|_| {
        let cell = anywhere_in(origin, size, rng)?;
        let row = |(dx, dy): Cell| (0..=ROW).all(|k| walkable((cell.0 + k * dx, cell.1 + k * dy)));
        (ROWS.into_iter().any(row) && allowed(cell, class, flags) && free(cell)).then_some(cell)
    })
}

/// A cell of the sector of origin `origin` for a creature of `class` ([`spot_in`] over 64 × 64).
#[cfg(test)]
fn spot(
    origin: Cell,
    class: u8,
    rng: &mut impl Dice,
    walkable: &impl Fn(Cell) -> bool,
    flags: &impl Fn(Cell) -> Option<u8>,
    free: impl Fn(Cell) -> bool,
) -> Option<Cell> {
    spot_in(origin, (64, 64), class, rng, walkable, flags, free)
}

/// A creature that a fill makes: its type, its cell, and whether it is hostile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Made {
    pub creature: u32,
    pub cell: Cell,
    pub hostile: bool,
    /// Its pack, by the place of its leader among the run's creatures, if it is in one.
    pub pack: Option<usize>,
}

/// What a creature of a fill is in its pack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Alone,
    /// A leader, with the slots left for its followers.
    Leader(u32),
    /// A follower, by its leader's place among the run's creatures.
    Follower(usize),
}

/// The types that lead every few of their kind under the run's second counter (`0x47C610`):
/// the dark elves and the ice elves, then the goblin warriors.
const ELVES: [u32; 6] = [319, 320, 321, 327, 140, 141];
const GOBLINS: [u32; 2] = [76, 118];
/// Under the third: the wolves.
const WOLVES: [u32; 4] = [512, 568, 569, 570];
/// The types that always lead: the champions of the elves, the wolf, and some others.
const CHAMPIONS: [u32; 2] = [326, 146];
const WOLF: u32 = 567;
const ALWAYS: [u32; 9] = [37, 43, 48, 67, 258, 342, 343, 349, 212];
/// How near, in cells, an earlier leader of the run keeps a leader off a cell (`0x47DEE5`): more
/// than a sector is wide, so a run places its first leader alone.
const LEADERS_APART: f32 = 2000.0;

/// The run's counters of the creatures that lead every few of their kind.
#[derive(Default)]
struct Counters([i32; 3]);

impl Counters {
    /// Counts a creature of counter `k` down, and when the counter was spent makes it a leader of
    /// `slots` followers and sets the counter to them.
    fn count(&mut self, k: usize, slots: u32) -> Option<u32> {
        let old = self.0[k];
        self.0[k] -= 1;
        (old <= 0).then(|| {
            self.0[k] = i32::try_from(slots).unwrap_or(0);
            slots
        })
    }
}

/// Whether a creature of `creature`, of `class`, leads a pack, and its slots (`0x47D755` to
/// `0x47DD6B`): under the run's three counters, each counting down the creatures of its kinds and
/// making a leader of the one that finds it spent (the classes 9 and 14 every three or four, the
/// elves every four to eight, the goblin warriors every four or five, the wolves every two to
/// four), or always (the champions); in a dungeon, the slots and the counter halved.
fn lead(
    creature: u32,
    class: Option<u8>,
    counters: &mut Counters,
    dungeon: bool,
    rng: &mut impl Dice,
) -> Option<u32> {
    let halve = |slots: u32| if dungeon { slots / 2 } else { slots };
    let mut leader = None;
    if matches!(class, Some(9 | 14)) {
        let slots = halve(rng.below(2) + 3);
        leader = counters.count(0, slots);
    }
    if ELVES.contains(&creature) {
        let slots = halve(rng.below(5) + 4);
        leader = counters.count(1, slots);
    } else if GOBLINS.contains(&creature) {
        let slots = halve(rng.below(2) + 4);
        leader = counters.count(1, slots);
    }
    if WOLVES.contains(&creature) {
        let slots = halve(rng.below(3) + 2);
        leader = counters.count(2, slots);
    }
    if CHAMPIONS.contains(&creature) {
        leader = Some(halve(rng.below(5) + 4));
    } else if creature == WOLF {
        leader = Some(halve(rng.below(2) + 3));
    } else if ALWAYS.contains(&creature) {
        leader = Some(halve(rng.below(4) + 3));
    }
    leader
}

/// What a fill's run takes of the world: the sector's origin, whether it is a dungeon, each
/// type's `Creature.pak` class, and the cells' walkability and flags.
pub struct Ground<C, W, F> {
    pub origin: Cell,
    pub dungeon: bool,
    pub class: C,
    pub walkable: W,
    pub flags: F,
}

/// The creatures a fill makes in a 64 × 64 sector, `count` of them (`0x47C610`): see
/// [`make_in`].
pub fn make<C, W, F>(
    fill: &Fill,
    count: u32,
    ground: &Ground<C, W, F>,
    rng: &mut impl Dice,
) -> Vec<Made>
where
    C: Fn(u32) -> Option<u8>,
    W: Fn(Cell) -> bool,
    F: Fn(Cell) -> Option<u8>,
{
    make_in(fill, count, (64, 64), ground, rng)
}

/// The creatures a `FillSector` or `FillRegion` makes in the box of origin `ground.origin` and
/// dimensions `size` (`(width, height)` in cells), `count` of them (`0x47C610`;
/// docs/decisions/spawning.md, "Fills skip isolated walkable pockets"): first each one's
/// type by the weights, whether it leads a pack ([`lead`]), and an open cell ([`spot_in`] and
/// [`is_open`]; a leader's also no nearer an earlier leader than [`LEADERS_APART`]), a creature
/// without one dropped; then each one that does not lead put by the first leader of its class with
/// slots left, within two cells of it on an open cell its flags allow, and joined to its pack, or
/// else on any open cell of the box that its flags allow, or else left where it was; last, some of
/// them made of their type's variants ([`variant`]).
pub fn make_in<C, W, F>(
    fill: &Fill,
    count: u32,
    size: (u32, u32),
    ground: &Ground<C, W, F>,
    rng: &mut impl Dice,
) -> Vec<Made>
where
    C: Fn(u32) -> Option<u8>,
    W: Fn(Cell) -> bool,
    F: Fn(Cell) -> Option<u8>,
{
    if size.0 == 0 || size.1 == 0 {
        return Vec::new();
    }
    let mut placed: Vec<(Entry, Cell, Role)> = Vec::new();
    let mut counters = Counters::default();
    for _ in 0..count {
        let Some(entry) = choose(&fill.entries, rng) else {
            break;
        };
        let class = (ground.class)(entry.creature);
        let leads = lead(entry.creature, class, &mut counters, ground.dungeon, rng);
        let apart = |cell: Cell| {
            leads.is_none()
                || placed.iter().all(|&(_, at, role)| {
                    !matches!(role, Role::Leader(_)) || distance(at, cell) >= LEADERS_APART
                })
        };
        let cell = spot_in(
            ground.origin,
            size,
            class.unwrap_or(0),
            rng,
            &ground.walkable,
            &ground.flags,
            |cell| apart(cell) && is_open(cell, &ground.walkable),
        );
        if let Some(cell) = cell {
            placed.push((entry, cell, leads.map_or(Role::Alone, Role::Leader)));
        }
    }
    for index in 0..placed.len() {
        let (entry, _, role) = placed[index];
        if role != Role::Alone {
            continue;
        }
        let class = (ground.class)(entry.creature);
        let leader = placed.iter().position(|&(other, _, role)| {
            matches!(role, Role::Leader(slots) if slots > 0)
                && (ground.class)(other.creature) == class
        });
        let near = leader.and_then(|leader| {
            let (_, at, _) = placed[leader];
            (0..TRIES).find_map(|_| {
                let dx = i32::try_from(rng.below(5)).ok()? - 2;
                let dy = i32::try_from(rng.below(5)).ok()? - 2;
                let cell = (at.0 + dx, at.1 + dy);
                (allowed(cell, class.unwrap_or(0), &ground.flags)
                    && is_open(cell, &ground.walkable))
                .then_some((leader, cell))
            })
        });
        if let Some((leader, cell)) = near {
            if let (_, _, Role::Leader(slots)) = &mut placed[leader] {
                *slots -= 1;
            }
            placed[index] = (entry, cell, Role::Follower(leader));
        } else if let Some(cell) = (0..TRIES).find_map(|_| {
            anywhere_in(ground.origin, size, rng).filter(|&cell| {
                allowed(cell, class.unwrap_or(0), &ground.flags) && is_open(cell, &ground.walkable)
            })
        }) {
            placed[index].1 = cell;
        }
    }
    placed
        .into_iter()
        .enumerate()
        .map(|(index, (entry, cell, role))| Made {
            creature: made_variant(variant(entry.creature, rng), rng),
            cell,
            hostile: entry.hostile,
            pack: match role {
                Role::Leader(_) => Some(index),
                Role::Follower(leader) => Some(leader),
                Role::Alone => None,
            },
        })
        .collect()
}

/// The distance between two cells, in cells.
#[expect(
    clippy::cast_precision_loss,
    reason = "cells of the world, below 6,400, are exact in an f32"
)]
fn distance(a: Cell, b: Cell) -> f32 {
    let (dx, dy) = ((a.0 - b.0) as f32, (a.1 - b.1) as f32);
    (dx * dx + dy * dy).sqrt()
}

/// The type a creature of `creature` is made of (`0x47E551`): a quarter of the rabbits (516) of
/// one of their variants 592 and 593, a sixth of those of another of the three, a ninth of the
/// crows (513) of their variants 589 and 590.
pub fn variant(creature: u32, rng: &mut impl Dice) -> u32 {
    let mut pick = |chance: u32, even: u32, odd: u32| {
        (rng.below(chance) == 1).then(|| if rng.below(2) == 0 { even } else { odd })
    };
    let made = match creature {
        516 => pick(4, 593, 592),
        592 => pick(6, 593, 516),
        593 => pick(6, 516, 592),
        513 => pick(9, 590, 589),
        _ => None,
    };
    made.unwrap_or(creature)
}

/// The type a creature of `creature` takes in the creature maker (`0x480D40`, at `0x480D68`), a
/// fill's and a `CreateNPC`'s alike: the type 344 its variant 359 where `rand() % 5` gives 0, a
/// fifth of them (#1370); any other type as it is.
pub fn made_variant(creature: u32, rng: &mut impl Dice) -> u32 {
    if creature == 344 && rng.below(5) == 0 {
        359
    } else {
        creature
    }
}

/// The crab, of `krabbe.grn`, which no `Creature.pak` record describes, and the two fish that
/// the waters take (`0x4939F0`); `fisc_03.grn`'s 166 they never make.
pub const CRAB: u32 = 163;
pub const FISH: [u32; 2] = [164, 165];
/// The areas (the sector's keyx `+0x2C0`) whose waters take crabs, in a dungeon only crabs.
const COASTS: [u8; 4] = [13, 16, 17, 55];
/// The liquid materials of a sector that keep its waters empty: `A_LAVA`, `B_LAVA` and `C_LAVA`
/// (docs/02 §5.2), in either of its slots.
const LAVAS: std::ops::RangeInclusive<u8> = 4..=6;
/// A cell's bed corners between which a crab or a fish swims, exclusive: its own between −14 and
/// −2 (−5 or −10, the heights being multiples of 5), its eight neighbours' between −25 and −2.
const SHALLOW: (i8, i8) = (-14, -2);
const WATER: (i8, i8) = (-25, -2);
/// Of the 16 cells two away about it, at most 13 water: a cell near a shore.
const SHORE: usize = 14;

/// What a cell holds under [`Waters::bed`]: a loaded liquid cell's four first corner heights
/// (`+0x10`), loaded dry land (or drained liquid), or a cell outside the loaded sectors (which
/// [`swimmers`] never mistakes for a dry shore; docs/decisions/spawning.md, "Crabs and fish by
/// the loaded sectors").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bed {
    /// The cell's sector is not loaded.
    Unloaded,
    /// The cell is loaded dry land (or drained liquid).
    Dry,
    /// The cell is loaded under a liquid with these four first corner heights.
    Water([i8; 4]),
}

/// What a sector's waters are made of for [`swimmers`]: its first cell, its two liquid materials
/// (docs/02 §5.1), its area, whether it is a dungeon (`0x622E20`), and what each cell holds
/// ([`Bed`]).
pub struct Waters<B> {
    pub origin: Cell,
    pub liquids: [u8; 2],
    pub area: u8,
    pub dungeon: bool,
    pub bed: B,
}

/// A crab or a fish: its cell, its type, and the direction it faces on the grid, `(x, y)` with
/// each between −1 and 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Swimmer {
    pub cell: Cell,
    pub creature: u32,
    pub facing: (f32, f32),
}

/// The crabs and fish of a sector entered with no creatures kept (`0x4939F0`), none in a sector
/// of a lava: every other row from 0, 1 or 2 at random, in each every other cell from 0, 1 or 2
/// anew, a cell of shallow water ([`SHALLOW`]) takes one in 11 when its eight neighbours are water
/// ([`WATER`]) and fewer than 14 of the 16 cells about them are, near a shore. In a coast's area
/// one in three is a crab, in its dungeon every one; out of the coasts a dungeon takes none, and
/// a fish is a 164 in three, else a 165. Each faces `((s − 50)/50, (r − 50)/50)` of two rolls of
/// 0 to 100. The cells may lie in the next sectors, as the original's position names them.
pub fn swimmers<B, D>(waters: &Waters<B>, rng: &mut D) -> Vec<Swimmer>
where
    B: Fn(Cell) -> Bed,
    D: Dice,
{
    let mut made = Vec::new();
    if waters.liquids.iter().any(|liquid| LAVAS.contains(liquid)) {
        return made;
    }
    let between = |cell: Cell, (low, high): (i8, i8)| {
        matches!(
            (waters.bed)(cell),
            Bed::Water(bed) if bed.iter().all(|&h| low < h && h < high)
        )
    };
    let coast = COASTS.contains(&waters.area);
    let (x0, y0) = waters.origin;
    let mut row = rng.below(3);
    while row < 64 {
        let first = rng.below(3);
        for column in (first..64).step_by(2) {
            let (Ok(dx), Ok(dy)) = (i32::try_from(column), i32::try_from(row)) else {
                continue;
            };
            let (x, y) = (x0 + dx, y0 + dy);
            if !between((x, y), SHALLOW) || rng.below(11) != 0 {
                continue;
            }
            let about1 = ((y - 1)..=(y + 1))
                .flat_map(|cy| ((x - 1)..=(x + 1)).map(move |cx| (cx, cy)))
                .filter(|&(cx, cy)| (cx, cy) != (x, y))
                .filter(|&cell| between(cell, WATER))
                .count();
            let ring2: Option<usize> = ((y - 2)..=(y + 2))
                .flat_map(|cy| ((x - 2)..=(x + 2)).map(move |cx| (cx, cy)))
                .filter(|&(cx, cy)| (cx - x).abs().max((cy - y).abs()) == 2)
                .try_fold(0usize, |water, cell| match (waters.bed)(cell) {
                    Bed::Unloaded => None,
                    Bed::Water(bed) if bed.iter().all(|&h| WATER.0 < h && h < WATER.1) => {
                        Some(water + 1)
                    }
                    Bed::Water(_) | Bed::Dry => Some(water),
                });
            if about1 != 8 || ring2.is_none_or(|water| water >= SHORE) {
                continue;
            }
            if waters.dungeon && !coast {
                continue;
            }
            let mut creature = if rng.below(3) == 0 { FISH[0] } else { FISH[1] };
            if coast && (waters.dungeon || rng.below(3) == 0) {
                creature = CRAB;
            }
            // The direction's rolls, the second of them its `x`.
            let first = rng.below(101);
            let second = rng.below(101);
            let unit = |roll: u32| (f32::from(u8::try_from(roll).unwrap_or(50)) - 50.0) * 0.02;
            made.push(Swimmer {
                cell: (x, y),
                creature,
                facing: (unit(second), unit(first)),
            });
        }
        row += 2;
    }
    made
}

/// The types a fill may make, its entries', their variants, and a black horse's rider (`256`).
pub fn types(fill: &Fill) -> impl Iterator<Item = u32> + '_ {
    fill.entries.iter().flat_map(|entry| match entry.creature {
        516 | 592 | 593 => vec![516, 592, 593],
        513 => vec![513, 589, 590],
        344 => vec![344, 359],
        crate::minds::BLACK_HORSE => vec![crate::minds::BLACK_HORSE, crate::minds::BLACK_RIDER],
        other => vec![other],
    })
}

/// The weapon kinds (`Weapon.pak +0x1E`) of the crossbows and the muskets (`0x427E80`), which a
/// model shoots with the motion slot `0x8B`.
const CROSSBOWS: [u8; 2] = [12, 14];
/// The weapon kinds that a creature's weapon that its model cannot shoot becomes: a bow, or a
/// weapon of kind 1 (the swords and the axes).
pub const BOW: u8 = 7;
pub const BLADE: u8 = 1;
/// The motion slots of a crossbow's shot and of a bow's (the attack slots of the classes 12 and
/// 7, `motions`).
pub const CROSSBOW_SHOT: u16 = 0x8B;
pub const BOW_SHOT: u16 = 0x72;
/// The quality of the weapons' choice that gives a creature a weapon anew (`0x5C7FA0`'s last
/// argument).
pub const REARMED_QUALITY: i64 = 14;

/// The shots of a creature's model: whether it has the clip of a crossbow's ([`CROSSBOW_SHOT`])
/// and of a bow's ([`BOW_SHOT`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shots {
    pub crossbow: bool,
    pub bow: bool,
}

/// The kind of the weapon that the first item of a `MakeGroup` rule asks for in its place, an
/// item of the weapon kind `kind` held by a model of the shots `shots` (`0x47F8E0` at
/// `0x480547`, #1217): a crossbow or a musket that the model cannot shoot asks for a bow where it
/// shoots a bow, else for a weapon of kind 1; `None` keeps the item. The weapon comes of the
/// weapons' choice at the fill's level ([`crate::drops::Catalogue::choose`]), and the second item
/// is made by the new first's kind.
pub fn filled_weapon(kind: Option<u8>, shots: Shots) -> Option<u8> {
    let crossbow = kind.is_some_and(|kind| CROSSBOWS.contains(&kind));
    (crossbow && !shots.crossbow).then_some(if shots.bow { BOW } else { BLADE })
}

/// The ogres' weapons, 1800 to 1804 (`TYPE_WEAPON_AXE_OGRE`, `_CLUB_OGRE`, `_MACE_OGRE`,
/// `_SWORD01_OGRE`, `_SWORD02_OGRE`), and what each becomes as the first item of a creature of a
/// type with no list of its own ([`own_items`]): 1723, 1720, 1759, 1729 and 1752.
pub const OGRES_WEAPONS: [u32; 5] = [1800, 1801, 1802, 1803, 1804];
pub const PLAIN_FOR_OGRES: [u32; 5] = [1723, 1720, 1759, 1729, 1752];
/// The ogres, 39 and 40, whose first item is any of [`OGRES_WEAPONS`]; the trolls, 49 and 51,
/// whose is the club or the mace; the Fetzer and its champions, 202, 344 and 359, whose is the
/// axe or a sword of [`FETZERS_WEAPONS`] (`0x47F8E0`, #3070).
const OGRES: [u32; 2] = [39, 40];
const TROLLS: [u32; 2] = [49, 51];
const FETZERS: [u32; 3] = [202, 344, 359];
const FETZERS_WEAPONS: [u32; 3] = [1800, 1803, 1804];
/// The Fetzer (`TYPE_NPC_FETZER`), whose list draws once more before it chooses.
const FETZER: u32 = 202;
/// The princes' guards and the hell golem (187, 204 to 208, 253 to 255, 330 to 332), whose first
/// item is one of the guards' weapons (3651, 3652, 3655 to 3657) and whose second one of their
/// shields (3653, 3654): an item already of the list is kept.
const GUARDS: [u32; 12] = [187, 204, 205, 206, 207, 208, 253, 254, 255, 330, 331, 332];
const GUARDS_WEAPONS: [u32; 5] = [3651, 3652, 3655, 3656, 3657];
const GUARDS_SHIELDS: [u32; 2] = [3653, 3654];
/// The goblins (76, 118, 127 to 129), whose items stay as their rule gives them.
const GOBLINS_KEEPING: [u32; 5] = [76, 118, 127, 128, 129];

/// The first and the second item of a creature of the type `creature` made by a `MakeGroup` rule,
/// `first` and `second` as the rule and the crossbows' change ([`filled_weapon`]) leave them, as
/// its type's own list makes them, each choice `rng`'s (`0x47F8E0` at `0x4805E0`–`0x480787`;
/// docs/re/spawning.md, "`MakeGroup`"; #3070): the ogres', the trolls', the Fetzers' and the
/// guards' lists choose theirs, the goblins keep theirs, and every other type's ogres' weapon
/// becomes a plain one ([`PLAIN_FOR_OGRES`]).
pub fn own_items(
    creature: u32,
    (first, second): (u32, Option<u32>),
    rng: &mut Rng,
) -> (u32, Option<u32>) {
    let mut pick = |list: &[u32]| {
        let n = u32::try_from(list.len()).unwrap_or(1);
        list[usize::try_from(rng.below(n)).unwrap_or(0)]
    };
    if OGRES.contains(&creature) {
        (pick(&OGRES_WEAPONS), second)
    } else if TROLLS.contains(&creature) {
        // The club where the draw is odd, else the mace.
        (pick(&[1802, 1801]), second)
    } else if FETZERS.contains(&creature) {
        if creature == FETZER {
            pick(&[0, 1]);
        }
        (pick(&FETZERS_WEAPONS), second)
    } else if GUARDS.contains(&creature) {
        let first = if GUARDS_WEAPONS.contains(&first) {
            first
        } else {
            pick(&GUARDS_WEAPONS)
        };
        let second = second.map(|item| {
            if GUARDS_SHIELDS.contains(&item) {
                item
            } else {
                pick(&GUARDS_SHIELDS)
            }
        });
        (first, second)
    } else if GOBLINS_KEEPING.contains(&creature) {
        (first, second)
    } else {
        let first = OGRES_WEAPONS
            .iter()
            .position(|&weapon| weapon == first)
            .map_or(first, |index| PLAIN_FOR_OGRES[index]);
        (first, second)
    }
}

/// The motion slots that the general maker asks of a creature's model (`0x47F8E0`,
/// `0x4117B0`): the first attacks of the classes 12 (the crossbow's), 1, 2, 3, 5, 6, 7 (the
/// bow's) and 8 (docs/re/spawning.md, "The general maker").
pub const GENERAL_CROSSBOW: u16 = 0x8B;
pub const GENERAL_ONE_HANDED: u16 = 0x54;
pub const GENERAL_TWO_HANDED: u16 = 0x59;
pub const GENERAL_STAFF: u16 = 0x5E;
pub const GENERAL_CLASS_5: u16 = 0x68;
pub const GENERAL_CLASS_6: u16 = 0x6D;
pub const GENERAL_BOW: u16 = 0x72;
pub const GENERAL_TWO_WEAPONS: u16 = 0x77;

/// The weapon kinds that the general maker chooses: the crossbows, the bows, 1, 2, 3, 5, and two
/// weapons (8).
pub const KIND_CROSSBOW: u8 = 12;
pub const KIND_TWO_WEAPONS: u8 = 8;

/// Whether a creature type's name from the types' catalogue (`0x43CED0`, `tables/type_names.ron`)
/// contains `ELVE`, so the general maker gives its model's bow an odd draw first (`0x47FD20`;
/// docs/re/spawning.md, "The general maker").
pub fn is_named_elf(type_name: &str) -> bool {
    type_name.contains("ELVE")
}

/// The weapon kind that the general maker chooses for a creature whose type no rule names, `elf`
/// whether its catalogue name holds `ELVE` ([`is_named_elf`]), its model of the slots that `has`
/// answers (`0x47F8E0` from `0x47FD20`; docs/re/spawning.md, "The general maker"), each draw
/// taken only where its slot asks it, the first that holds winning: a crossbow at a `% 7` of 2; a
/// bow at an odd draw for an elf, then at a `% 7` of 2; the kind 1 at a `% 5` of 2; else with the
/// two-handed slot the kind 2 at a `% 5` of 2, else the kind 1 at a `% 3` of 2 where the
/// one-handed slot is; the two weapons, the staff or the kind 5 each at an odd draw; else none.
pub fn general_kind(elf: bool, has: impl Fn(u16) -> bool, dice: &mut impl Dice) -> Option<u8> {
    if has(GENERAL_CROSSBOW) && dice.below(7) == 2 {
        return Some(KIND_CROSSBOW);
    }
    if has(GENERAL_BOW) {
        if elf && dice.below(2) == 1 {
            return Some(BOW);
        }
        if dice.below(7) == 2 {
            return Some(BOW);
        }
    }
    if has(GENERAL_ONE_HANDED) && dice.below(5) == 2 {
        return Some(BLADE);
    }
    if has(GENERAL_TWO_HANDED) {
        if dice.below(5) == 2 {
            return Some(2);
        }
        if dice.below(3) == 2 && has(GENERAL_ONE_HANDED) {
            return Some(BLADE);
        }
    }
    if has(GENERAL_TWO_WEAPONS) && dice.below(2) == 1 {
        return Some(KIND_TWO_WEAPONS);
    }
    if has(GENERAL_STAFF) && dice.below(2) == 1 {
        return Some(3);
    }
    if has(GENERAL_CLASS_5) && dice.below(2) == 1 {
        return Some(5);
    }
    if has(GENERAL_CLASS_6) && dice.below(2) == 1 {
        return Some(5);
    }
    None
}

/// The items' level that `CreateNPC` passes the rules' maker (`0x4848AB`–`0x4848E9`): its tag
/// `0x33`'s pair at its default (`0x4825F3`), which no record of the trees changes, gives it
/// against any hero's level.
pub const CREATE_NPC_ITEMS_LEVEL: u32 = 0;

/// Whether the general maker gives a weapon of the kind 1 a shield too (`0x5C7FA0` of the
/// category 13), its items' level `level` and the hero's `hero`: where `rand() % 4` is 1, else
/// where `level` is below `hero` and a second `rand()` is odd (`0x47FFDF`–`0x480017`).
pub fn general_shield(level: u32, hero: u32, dice: &mut impl Dice) -> bool {
    dice.below(4) == 1 || (level < hero && dice.below(2) == 1)
}

/// A type's own list of worn pieces: its types, its pieces' first range and a second one.
type WornList = (&'static [u32], (u32, u32), Option<(u32, u32)>);

/// The worn pieces of the types' own lists that the general maker draws among (`rand() % 21`, the
/// rest of the 21 none): the thieves', the bandits', the elves', the ogres' and the goblins'.
const GENERAL_WORN: [WornList; 6] = [
    (&[259, 304, 305, 306], (3810, 3825), None),
    (&[260, 307, 308], (3826, 3836), None),
    (&[4, 319, 320, 321], (3754, 3761), Some((3160, 3164))),
    (&[38], (3785, 3792), None),
    (&[39, 40], (3776, 3784), None),
    (&[76, 118, 127, 128, 129], (3089, 3094), None),
];

/// The worn piece that the general maker gives a creature of the type `creature`, by a draw of
/// `rand() % 21` among its type's own list's pieces, none past them, and none for a type of no
/// list (no draw taken).
pub fn general_worn(creature: u32, dice: &mut impl Dice) -> Option<u32> {
    let (_, (a, b), more) = GENERAL_WORN
        .iter()
        .find(|(types, ..)| types.contains(&creature))?;
    let pieces: Vec<u32> = (*a..=*b)
        .chain(more.iter().flat_map(|&(c, d)| c..=d))
        .collect();
    let roll = usize::try_from(dice.below(21)).ok()?;
    pieces.get(roll).copied()
}

/// The kind of the weapon that an item of a `CreateNPC` record asks for in its place, an item of
/// the weapon kind `kind` held by a model of the shots `shots`, at each of the two steps of
/// `sdk_CREATENPC` (`0x484C44`, `0x484C93`; #1217): first a crossbow or a musket that the model
/// cannot shoot asks for a bow; then a ranged weapon, the bow among them, that it cannot shoot as
/// a bow asks for a weapon of kind 1. `None` keeps the item.
pub fn created_weapon(step: Step, kind: Option<u8>, shots: Shots) -> Option<u8> {
    let of = |kinds: &[u8]| kind.is_some_and(|kind| kinds.contains(&kind));
    match step {
        Step::Crossbow => (of(&CROSSBOWS) && !shots.crossbow).then_some(BOW),
        Step::Ranged => (of(&crate::equipment::RANGED) && !shots.bow).then_some(BLADE),
    }
}

/// The steps of `sdk_CREATENPC` that change an item its model cannot shoot ([`created_weapon`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Crossbow,
    Ranged,
}

/// A small generator of the game's own (SplitMix64), seeded by a sector and a record; a save
/// keeps the scripts' as it stands (#1958).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Rng(u64);

impl Rng {
    /// The generator of record `record` of sector `(x, y)`'s fills.
    pub fn of(x: u32, y: u32, record: usize) -> Self {
        let record = u64::try_from(record).unwrap_or(u64::MAX);
        Self(u64::from(x) << 40 ^ u64::from(y) << 20 ^ record ^ 0x05EE_D0F5_ACE5)
    }

    /// This generator with `seed` mixed into its state, a run's or a game's (#1644): the same
    /// for the seed 0.
    #[must_use]
    pub fn mixed(self, seed: u64) -> Self {
        Self(self.0 ^ seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number below `n`, 0 for `n` 0.
    pub fn below(&mut self, n: u32) -> u32 {
        if n == 0 {
            return 0;
        }
        u32::try_from(self.next() % u64::from(n)).unwrap_or(0)
    }

    /// A share of 0 to 1 by one roll ([`Dice::unit`]).
    pub fn unit(&mut self) -> f32 {
        Dice::unit(self)
    }
}

/// The largest value of the client's `rand()` (`0x849B40`), by which the original scales a roll
/// to a share.
pub const RAND_MAX: u16 = 0x7FFF;

/// A source of the rolls, which the original takes from the C library's `rand()`, `below(n)` as
/// its `rand() % n`: the game's [`Rng`], or the values of `rand()` of a [`Script`] in the tests and
/// the oracle (#1433).
pub trait Dice {
    /// A number below `n`, 0 for `n` 0.
    fn below(&mut self, n: u32) -> u32;

    /// A share of 0 to 1 by one roll, as the client's `rand()` over [`RAND_MAX`]: 1 for the
    /// largest roll alone.
    fn unit(&mut self) -> f32 {
        let roll = self.below(u32::from(RAND_MAX) + 1);
        f32::from(u16::try_from(roll).unwrap_or(0)) / f32::from(RAND_MAX)
    }

    /// A share of −1 to 1 by one roll, the client's [`Dice::unit`] stretched over the range.
    fn signed(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }
}

impl Dice for Rng {
    fn below(&mut self, n: u32) -> u32 {
        Rng::below(self, n)
    }
}

/// The values that the original's `rand()` (`0x849B40`, 0 to 32,767) answers in turn, as dice:
/// `below(n)` takes the next as `rand() % n` does, 0 once they are spent, no value for `n` 0. It
/// counts the values taken, so that a test, or `opensacred-oracle` that answers the same values
/// to the original's calls of `rand()`, compares how many rolls each side took (#1433).
#[derive(Clone, Debug, Default)]
pub struct Script {
    values: Vec<u32>,
    taken: usize,
}

impl Script {
    pub fn new(values: Vec<u32>) -> Self {
        Self { values, taken: 0 }
    }

    /// The values taken so far, those past the last among them.
    pub fn taken(&self) -> usize {
        self.taken
    }
}

impl Dice for Script {
    fn below(&mut self, n: u32) -> u32 {
        if n == 0 {
            return 0;
        }
        let value = self.values.get(self.taken).copied().unwrap_or(0);
        self.taken += 1;
        value % n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_share_is_its_roll_of_rand_over_rand_max() {
        struct Roll(u32);
        impl Dice for Roll {
            fn below(&mut self, n: u32) -> u32 {
                assert_eq!(n, 0x8000);
                self.0
            }
        }
        assert_eq!(Roll(0).unit(), 0.0);
        assert_eq!(Roll(0x7FFF).unit(), 1.0);
        assert_eq!(Roll(0).signed(), -1.0);
        assert_eq!(Roll(0x7FFF).signed(), 1.0);
        // A generator's own share is the trait's of its next roll.
        let (mut own, mut traits) = (Rng::of(1, 2, 3), Rng::of(1, 2, 3));
        for _ in 0..4 {
            let share = own.unit();
            assert!(share > 0.0 && share < 1.0);
            assert_eq!(share, Dice::unit(&mut traits));
        }
    }

    #[test]
    fn the_general_maker_draws_a_kind_by_its_models_slots() {
        let all = |_: u16| true;
        let only = |slots: &'static [u16]| move |slot: u16| slots.contains(&slot);
        let kind = |elf, has: &dyn Fn(u16) -> bool, values: Vec<u32>| {
            let mut dice = Script::new(values);
            let kind = general_kind(elf, has, &mut dice);
            (kind, dice.taken())
        };
        assert!(is_named_elf("TYPE_NPC_DARK_ELVE"));
        assert!(!is_named_elf("TYPE_NPC_GOBLIN"));
        assert!(!is_named_elf("type_npc_elve"));
        // A crossbow at a % 7 of 2.
        assert_eq!(kind(false, &all, vec![2]), (Some(12), 1));
        // An elf's bow at an odd draw, another's at a % 7 of 2.
        assert_eq!(kind(true, &all, vec![0, 1]), (Some(7), 2));
        assert_eq!(kind(true, &all, vec![0, 0, 2]), (Some(7), 3));
        assert_eq!(kind(false, &all, vec![0, 2]), (Some(7), 2));
        // The kind 1, then the two-handed slot's 2 or 1.
        assert_eq!(kind(false, &all, vec![0, 0, 2]), (Some(1), 3));
        assert_eq!(kind(false, &all, vec![0, 0, 0, 2]), (Some(2), 4));
        assert_eq!(kind(false, &all, vec![0, 0, 0, 0, 2]), (Some(1), 5));
        let two_handed = only(&[GENERAL_TWO_HANDED]);
        assert_eq!(kind(false, &two_handed, vec![0, 2]), (None, 2));
        // The two weapons, the staff and the kind 5 at odd draws.
        assert_eq!(kind(false, &all, vec![0, 0, 0, 0, 0, 1]), (Some(8), 6));
        assert_eq!(kind(false, &all, vec![0, 0, 0, 0, 0, 0, 1]), (Some(3), 7));
        assert_eq!(
            kind(false, &all, vec![0, 0, 0, 0, 0, 0, 0, 1]),
            (Some(5), 8)
        );
        assert_eq!(
            kind(false, &all, vec![0, 0, 0, 0, 0, 0, 0, 0, 1]),
            (Some(5), 9)
        );
        assert_eq!(kind(false, &all, vec![0; 9]), (None, 9));
        // A slot that is not there takes no draw.
        assert_eq!(
            kind(false, &only(&[GENERAL_CLASS_6]), vec![1]),
            (Some(5), 1)
        );
        assert_eq!(kind(false, &only(&[GENERAL_STAFF]), vec![1]), (Some(3), 1));
        assert_eq!(
            kind(false, &only(&[GENERAL_CLASS_5]), vec![1]),
            (Some(5), 1)
        );
        assert_eq!(
            kind(false, &only(&[GENERAL_TWO_WEAPONS]), vec![1]),
            (Some(8), 1)
        );
        assert_eq!(
            kind(false, &only(&[GENERAL_ONE_HANDED]), vec![2]),
            (Some(1), 1)
        );
        assert_eq!(kind(false, &only(&[GENERAL_BOW]), vec![2]), (Some(7), 1));
        assert_eq!(kind(false, &|_| false, vec![]), (None, 0));
        // A shield at a draw % 4 of 1; else, the items' level below the hero's, at an odd second.
        assert!(general_shield(300, 40, &mut Script::new(vec![1])));
        assert!(!general_shield(300, 40, &mut Script::new(vec![2, 1])));
        assert!(!general_shield(40, 40, &mut Script::new(vec![2, 1])));
        assert!(general_shield(0, 40, &mut Script::new(vec![2, 1])));
        assert!(!general_shield(0, 40, &mut Script::new(vec![2, 2])));
        // A worn piece of its type's list, none past it, none for another type.
        assert_eq!(general_worn(305, &mut Script::new(vec![15])), Some(3825));
        assert_eq!(general_worn(305, &mut Script::new(vec![16])), None);
        assert_eq!(general_worn(319, &mut Script::new(vec![8])), Some(3160));
        assert_eq!(general_worn(319, &mut Script::new(vec![12])), Some(3164));
        assert_eq!(general_worn(129, &mut Script::new(vec![0])), Some(3089));
        let mut none = Script::new(vec![0]);
        assert_eq!(general_worn(313, &mut none), None);
        assert_eq!(none.taken(), 0);
    }

    #[test]
    fn a_script_answers_each_value_modulo_its_bound_and_counts_them() {
        let mut script = Script::new(vec![7, 32_767, 10]);
        assert_eq!(script.below(5), 2);
        assert_eq!(script.below(0x8000), 32_767);
        // No value for a bound of 0.
        assert_eq!(script.below(0), 0);
        assert_eq!(script.below(3), 1);
        // 0 once the values are spent, each roll counted all the same.
        assert_eq!(script.below(9), 0);
        assert_eq!(script.taken(), 4);
    }

    fn rabbits() -> Fill {
        Fill {
            per_area: (6, 6, 4096),
            entries: vec![Entry {
                creature: 516,
                weight: 100,
                hostile: false,
            }],
            hostile: false,
            word: 0,
        }
    }

    #[test]
    fn the_lowest_detail_leaves_the_animals_out_but_of_a_hostile_record() {
        let mut fill = rabbits();
        fill.entries.push(Entry {
            creature: 76,
            weight: 50,
            hostile: false,
        });
        assert_eq!(at_detail(&fill, 1).entries.len(), 2);
        let low = at_detail(&fill, 0);
        assert_eq!(low.entries.len(), 1);
        assert_eq!(low.entries[0].creature, 76);
        fill.hostile = true;
        assert_eq!(at_detail(&fill, 0).entries.len(), 2);
    }

    #[test]
    fn the_starts_rabbits_are_five_a_record() {
        // The start's sectors: density 50 %, levels 1 to 4; a hero of level 1; the animals'
        // factor 0.8: 6 raised by a quarter is 7, times 0.8 is 5 (docs/re/spawning.md).
        let values = SpawnValues {
            density: 50,
            lowest: 1,
            highest: 4,
        };
        let mut rng = Rng::of(50, 39, 0);
        assert_eq!(count(&rabbits(), values, 1, 0.8, &mut rng), 5);
        // A hero above the highest level gets the higher, 9, times 1.2 for monsters: 10.
        let fill = Fill {
            per_area: (4, 6, 4096),
            ..rabbits()
        };
        assert_eq!(count(&fill, values, 9, 1.2, &mut rng), 10);
        // Between the levels, between the two.
        let n = count(&fill, values, 2, 1.0, &mut rng);
        assert!((6..=9).contains(&n), "{n}");
        // At least one.
        let few = Fill {
            per_area: (0, 0, 4096),
            ..rabbits()
        };
        assert_eq!(count(&few, values, 1, 0.8, &mut rng), 1);
        assert!(animals(Some(4)) && !animals(Some(14)) && !animals(None));
    }

    /// Every roll the same, held below its bound.
    struct Fixed(u32);

    impl Dice for Fixed {
        fn below(&mut self, n: u32) -> u32 {
            self.0.min(n.saturating_sub(1))
        }
    }

    /// A river three cells wide across the sector of origin `(0, 0)`, the rows 21 to 23, its bed
    /// at `deep` in the middle row and −10 in the others, with loaded dry land around.
    fn river(deep: i8) -> impl Fn(Cell) -> Bed {
        move |(_, y)| match y {
            22 => Bed::Water([deep; 4]),
            21 | 23 => Bed::Water([-10; 4]),
            _ => Bed::Dry,
        }
    }

    #[test]
    fn the_waters_take_fish_in_shallow_water_near_a_shore() {
        let waters = |liquids, area, dungeon| Waters {
            origin: (0, 0),
            liquids,
            area,
            dungeon,
            bed: river(-10),
        };
        // Every roll 0: the even rows and columns, every cell that fits; out of the coasts a
        // 164, facing `(−1, −1)`; the middle row alone, whose neighbours are all water and the
        // cells two away mostly land.
        let made = swimmers(&waters([0, 11], 1, false), &mut Fixed(0));
        assert_eq!(made.len(), 32);
        assert!(made.iter().enumerate().all(|(i, swimmer)| {
            swimmer.cell == (i32::try_from(2 * i).unwrap(), 22)
                && swimmer.creature == FISH[0]
                && swimmer.facing == (-1.0, -1.0)
        }));
        // A roll of 1 starts on the odd rows, which the river's middle is not: none.
        assert!(swimmers(&waters([0, 0], 1, false), &mut Fixed(1)).is_empty());
        // In a sector of a lava, or a dungeon out of the coasts, none.
        assert!(swimmers(&waters([5, 0], 1, false), &mut Fixed(0)).is_empty());
        assert!(swimmers(&waters([0, 4], 1, false), &mut Fixed(0)).is_empty());
        assert!(swimmers(&waters([0, 0], 1, true), &mut Fixed(0)).is_empty());
        // On a coast a crab in three (the roll 0), in its dungeon every one.
        for (area, dungeon) in [(13, false), (55, true)] {
            let made = swimmers(&waters([0, 0], area, dungeon), &mut Fixed(0));
            assert!(made.len() == 32 && made.iter().all(|s| s.creature == CRAB));
        }
    }

    #[test]
    fn a_fish_needs_shallow_water_and_water_about_it_and_a_shore_near() {
        let made = |bed| {
            let waters = Waters {
                origin: (64, 0),
                liquids: [0, 0],
                area: 1,
                dungeon: false,
                bed,
            };
            swimmers(&waters, &mut Fixed(0)).len()
        };
        // A bed of −5 fits as −10 does; −15 or −2 is out, and −20 only about it.
        assert_eq!(made(Box::new(river(-5)) as Box<dyn Fn(Cell) -> Bed>), 32);
        assert_eq!(made(Box::new(river(-15))), 0);
        assert_eq!(made(Box::new(river(-2))), 0);
        // Its neighbours down to −20: a middle row of −10 between rows of −20 fits.
        assert_eq!(
            made(Box::new(|(_, y): Cell| match y {
                22 => Bed::Water([-10; 4]),
                21 | 23 => Bed::Water([-20; 4]),
                _ => Bed::Dry,
            })),
            32
        );
        // Open water: a lake whose every cell is −10 has no shore near, and takes none; a river
        // four wide, 21 to 24, has 11 of the 16 cells two away from its row 22 in water.
        assert_eq!(made(Box::new(|_: Cell| Bed::Water([-10; 4]))), 0);
        assert_eq!(
            made(Box::new(|(_, y): Cell| if (21..=24).contains(&y) {
                Bed::Water([-10; 4])
            } else {
                Bed::Dry
            })),
            32
        );
        // One corner too deep is enough to refuse a cell.
        assert_eq!(
            made(Box::new(|(_, y): Cell| match y {
                22 => Bed::Water([-10, -10, -15, -10]),
                21 | 23 => Bed::Water([-10; 4]),
                _ => Bed::Dry,
            })),
            0
        );
        // Open-water border rows next to unloaded neighbouring sectors spawn nothing (`#6499`):
        // ring-2 cells outside `64..128 × 0..64` are `Unloaded`, never mistaken for dry land.
        let open_water = |outside: Bed| Waters {
            origin: (64, 0),
            liquids: [0, 0],
            area: 1,
            dungeon: false,
            bed: move |(x, y): Cell| {
                if (64..128).contains(&x) && (0..64).contains(&y) {
                    Bed::Water([-5; 4])
                } else {
                    outside
                }
            },
        };
        assert!(swimmers(&open_water(Bed::Unloaded), &mut Rng::of(1, 0, 0)).is_empty());
        assert!(
            swimmers(
                &open_water(Bed::Unloaded),
                &mut Script::new(vec![1, 1, 0, 0, 0, 0])
            )
            .is_empty()
        );
        // Loaded dry shore around the same open-water sector allows swimmers on row/col 1 and 62.
        let near_shore = swimmers(
            &open_water(Bed::Dry),
            &mut Script::new(vec![1, 1, 0, 0, 0, 0]),
        );
        assert!(near_shore.iter().any(|s| s.cell == (65, 1)));
        assert!(!swimmers(&open_water(Bed::Dry), &mut Rng::of(1, 0, 0)).is_empty());
        // Exact ring-2 shore threshold (`SHORE = 14`) and `Unloaded` / non-water ring-2 handling:
        // for candidate `(70, 10)`, ring-2 has 16 cells; 13 water + 3 dry spawns (13 < 14),
        // 14 water + 2 dry rejects (14 >= 14), 13 water + 2 dry + 1 unloaded rejects, and
        // 13 water + 3 too-deep/too-shallow (`-25`, `-2`) spawns.
        let single_candidate = |ring2_tail: [Bed; 3]| {
            let w = Waters {
                origin: (64, 0),
                liquids: [0, 0],
                area: 1,
                dungeon: false,
                bed: move |(x, y): Cell| {
                    if (x, y) == (70, 10) || ((x - 70).abs() <= 1 && (y - 10).abs() <= 1) {
                        Bed::Water([-5; 4])
                    } else if (x, y) == (68, 8) {
                        ring2_tail[0]
                    } else if (x, y) == (69, 8) {
                        ring2_tail[1]
                    } else if (x, y) == (70, 8) {
                        ring2_tail[2]
                    } else {
                        Bed::Water([-5; 4])
                    }
                },
            };
            swimmers(&w, &mut Fixed(0))
                .into_iter()
                .filter(|s| s.cell == (70, 10))
                .count()
        };
        assert_eq!(single_candidate([Bed::Dry, Bed::Dry, Bed::Dry]), 1);
        assert_eq!(
            single_candidate([Bed::Water([-5; 4]), Bed::Dry, Bed::Dry]),
            0
        );
        assert_eq!(single_candidate([Bed::Unloaded, Bed::Dry, Bed::Dry]), 0);
        assert_eq!(
            single_candidate([Bed::Water([-25; 4]), Bed::Water([-2; 4]), Bed::Dry]),
            1
        );
        // Endless water at `(0, 0)` spawns nothing even on `x = 0` or `y = 0`.
        let all_water = Waters {
            origin: (0, 0),
            liquids: [0, 0],
            area: 1,
            dungeon: false,
            bed: |_| Bed::Water([-5; 4]),
        };
        assert!(swimmers(&all_water, &mut Fixed(0)).is_empty());
    }

    #[test]
    fn types_includes_black_rider_for_black_horse() {
        let fill = Fill {
            per_area: (1, 1, 4096),
            entries: vec![Entry {
                creature: crate::minds::BLACK_HORSE,
                weight: 100,
                hostile: true,
            }],
            hostile: true,
            word: 0,
        };
        let list: Vec<u32> = types(&fill).collect();
        assert_eq!(
            list,
            vec![crate::minds::BLACK_HORSE, crate::minds::BLACK_RIDER]
        );
    }

    #[test]
    fn the_types_come_by_their_weights() {
        let entries = [
            Entry {
                creature: 1,
                weight: 75,
                hostile: true,
            },
            Entry {
                creature: 2,
                weight: 25,
                hostile: true,
            },
            Entry {
                creature: 3,
                weight: 0,
                hostile: true,
            },
        ];
        let mut rng = Rng::of(48, 39, 3);
        let mut made = [0; 4];
        for _ in 0..4000 {
            let entry = choose(&entries, &mut rng).unwrap();
            made[usize::try_from(entry.creature).unwrap()] += 1;
        }
        assert_eq!(made[3], 0);
        assert!((2800..3200).contains(&made[1]), "{made:?}");
        assert_eq!(choose(&entries[2..], &mut rng), None);
    }

    #[test]
    fn a_creature_stands_where_four_cells_in_a_row_are_free() {
        // Only the cells of row 10 are walkable, x 20 to 23: the spots are its ends, (20, 10)
        // with the row along +x and (23, 10) along -x.
        let walkable = |(x, y): Cell| y == 10 && (20..=23).contains(&x);
        let flags = |_| Some(0);
        let mut found = std::collections::BTreeSet::new();
        for record in 0..800 {
            let mut rng = Rng::of(0, 0, record);
            if let Some(cell) = spot((0, 0), 1, &mut rng, &walkable, &flags, |_| true) {
                found.insert(cell);
            }
        }
        assert_eq!(found.into_iter().collect::<Vec<_>>(), [(20, 10), (23, 10)]);
        // A cell of flag bit 1 refuses a creature of a class of a low nibble, not of class 0.
        let mut rng = Rng::of(0, 0, 1);
        let refused = |_| Some(REFUSED);
        assert_eq!(
            spot((0, 0), 3, &mut rng, &|_| true, &refused, |_| true),
            None
        );
        assert!(spot((0, 0), 0, &mut rng, &|_| true, &refused, |_| true).is_some());
        let (mut a, mut b) = (Rng::of(5, 6, 7), Rng::of(5, 6, 7));
        assert_eq!(a.below(1000), b.below(1000));
    }

    #[test]
    fn a_seed_mixed_in_changes_the_rolls_and_none_leaves_them() {
        let rolls = |mut rng: Rng| (0..8).map(|_| rng.below(1000)).collect::<Vec<_>>();
        let constant = Rng::of(0, 0, 415);
        assert_eq!(rolls(constant.clone().mixed(0)), rolls(constant.clone()));
        assert_ne!(rolls(constant.clone().mixed(1)), rolls(constant.clone()));
        assert_ne!(rolls(constant.clone().mixed(1)), rolls(constant.mixed(2)));
    }

    /// A sector of origin (0, 0), all walkable, of creatures all of one class.
    type Open = Ground<Box<dyn Fn(u32) -> Option<u8>>, fn(Cell) -> bool, fn(Cell) -> Option<u8>>;

    fn open_ground(class: u8) -> Open {
        Ground {
            origin: (0, 0),
            dungeon: false,
            class: Box::new(move |_| Some(class)),
            walkable: |(x, y)| (0..64).contains(&x) && (0..64).contains(&y),
            flags: |_| Some(0),
        }
    }

    #[test]
    fn a_run_places_its_first_leader_and_gathers_its_kind_about_it() {
        // Thieves (class 14): a leader every three or four; the run keeps its first leader alone
        // and drops the later ones, whose cells are all within 2,000 cells of it.
        let thieves = Fill {
            per_area: (12, 12, 4096),
            entries: vec![Entry {
                creature: 304,
                weight: 100,
                hostile: true,
            }],
            hostile: true,
            word: 0,
        };
        let mut rng = Rng::of(48, 39, 0);
        let made = make(&thieves, 12, &open_ground(14), &mut rng);
        assert!(made.len() < 12 && made.len() >= 4, "{}", made.len());
        // The followers stand within two cells of the leader, up to its slots (three or four).
        let near = |a: Cell, b: Cell| (a.0 - b.0).abs() <= 2 && (a.1 - b.1).abs() <= 2;
        let leader = made[0].cell;
        let gathered = made[1..].iter().filter(|m| near(m.cell, leader)).count();
        assert!((3..=4).contains(&gathered), "{gathered} of {made:?}");
        assert!(made.iter().all(|m| m.hostile && m.creature == 304));
        // Rabbits lead no pack: all are made, each on a cell of its own choosing.
        let mut rng = Rng::of(50, 39, 0);
        let made = make(&rabbits(), 10, &open_ground(4), &mut rng);
        assert_eq!(made.len(), 10);
    }

    #[test]
    fn some_rabbits_and_crows_are_made_of_their_variants() {
        let mut rng = Rng::of(1, 2, 3);
        let mut made = std::collections::HashMap::new();
        for _ in 0..8000 {
            *made.entry(variant(516, &mut rng)).or_insert(0) += 1;
        }
        // Three quarters stay rabbits, an eighth each of 592 and 593.
        assert!((5700..6300).contains(&made[&516]), "{made:?}");
        assert!((800..1200).contains(&made[&592]) && (800..1200).contains(&made[&593]));
        assert_eq!(variant(76, &mut rng), 76);
        assert_eq!(types(&rabbits()).collect::<Vec<_>>(), [516, 592, 593]);
        // The creature maker's: a fifth of the 344 its 359, no other type (#1370).
        let turned = (0..5000)
            .filter(|_| made_variant(344, &mut rng) == 359)
            .count();
        assert!((850..1150).contains(&turned), "{turned}");
        assert_eq!(made_variant(343, &mut rng), 343);
    }

    #[test]
    fn a_weapon_that_its_model_cannot_shoot_asks_for_another() {
        // A thief's model shoots a bow and no crossbow; a soldier's both; a beast's neither.
        let thief = Shots {
            crossbow: false,
            bow: true,
        };
        let soldier = Shots {
            crossbow: true,
            bow: true,
        };
        let beast = Shots {
            crossbow: false,
            bow: false,
        };
        // A fill's crossbow (12) or musket (14): a bow for the thief, a blade for the beast.
        assert_eq!(filled_weapon(Some(12), thief), Some(BOW));
        assert_eq!(filled_weapon(Some(14), beast), Some(BLADE));
        assert_eq!(filled_weapon(Some(12), soldier), None);
        // A fill's bow, sword or cannon stays, whatever the model.
        assert_eq!(filled_weapon(Some(7), beast), None);
        assert_eq!(filled_weapon(Some(1), beast), None);
        assert_eq!(filled_weapon(Some(13), beast), None);
        assert_eq!(filled_weapon(None, beast), None);
        // `CreateNPC`'s crossbow: a bow first, which a model without a bow's shot then gives up
        // for a blade, as it does a bow or a cannon of the record.
        assert_eq!(created_weapon(Step::Crossbow, Some(12), thief), Some(BOW));
        assert_eq!(created_weapon(Step::Ranged, Some(BOW), thief), None);
        assert_eq!(created_weapon(Step::Crossbow, Some(12), beast), Some(BOW));
        assert_eq!(created_weapon(Step::Ranged, Some(BOW), beast), Some(BLADE));
        assert_eq!(created_weapon(Step::Ranged, Some(13), beast), Some(BLADE));
        assert_eq!(created_weapon(Step::Crossbow, Some(12), soldier), None);
        assert_eq!(created_weapon(Step::Ranged, Some(12), soldier), None);
        assert_eq!(created_weapon(Step::Ranged, Some(1), beast), None);
    }

    #[test]
    fn a_types_own_list_makes_its_first_two_items() {
        // The draws of the same generator as the lists', to tell what each chose.
        let rng = || Rng::of(18, 40, 2);
        let draws = |ns: &[u32]| {
            let mut rng = rng();
            ns.iter()
                .map(|&n| usize::try_from(rng.below(n)).expect("an index"))
                .collect::<Vec<_>>()
        };
        let own = |creature, items| own_items(creature, items, &mut rng());
        // An ogre's first item, whatever it is, becomes the ogres' weapon of the draw; its second
        // stays.
        let ogre = OGRES_WEAPONS[draws(&[5])[0]];
        assert_eq!(own(39, (1729, Some(1213))), (ogre, Some(1213)));
        assert_eq!(own(40, (1803, None)), (ogre, None));
        // A troll's the club for an odd draw, else the mace.
        let troll = if draws(&[2])[0] == 1 { 1801 } else { 1802 };
        assert_eq!(own(49, (1800, None)), (troll, None));
        assert_eq!(own(51, (1720, Some(7))), (troll, Some(7)));
        // A Fetzer's champion's the axe or a sword; the Fetzer draws once before it chooses, on a
        // generator whose draw so differs.
        let pair = |record: usize| {
            let mut once = Rng::of(18, 40, record);
            let mut twice = Rng::of(18, 40, record);
            twice.below(2);
            (once.below(3), twice.below(3))
        };
        let record = (0..)
            .find(|&record| pair(record).0 != pair(record).1)
            .expect("a record");
        let (once, twice) = pair(record);
        let fetzer = |creature| own_items(creature, (1729, None), &mut Rng::of(18, 40, record)).0;
        let weapon = |draw: u32| FETZERS_WEAPONS[usize::try_from(draw).expect("an index")];
        assert_eq!(fetzer(344), weapon(once));
        assert_eq!(fetzer(359), weapon(once));
        assert_eq!(fetzer(202), weapon(twice));
        // A guard keeps a weapon and a shield of its lists, and takes them for others.
        assert_eq!(own(187, (3656, Some(3654))), (3656, Some(3654)));
        assert_eq!(
            own(205, (1729, None)),
            (GUARDS_WEAPONS[draws(&[5])[0]], None)
        );
        assert_eq!(
            own(332, (3651, Some(1213))),
            (3651, Some(GUARDS_SHIELDS[draws(&[2])[0]]))
        );
        let both = draws(&[5, 2]);
        assert_eq!(
            own(204, (1729, Some(1213))),
            (GUARDS_WEAPONS[both[0]], Some(GUARDS_SHIELDS[both[1]]))
        );
        // A goblin keeps the ogres' weapon of its rule.
        assert_eq!(own(76, (1801, Some(1213))), (1801, Some(1213)));
        assert_eq!(own(129, (1804, None)), (1804, None));
        // Any other type takes the plain weapons for the ogres', and keeps any other item.
        for (ogres, plain) in OGRES_WEAPONS.into_iter().zip(PLAIN_FOR_OGRES) {
            assert_eq!(own(260, (ogres, Some(1213))), (plain, Some(1213)));
        }
        assert_eq!(own(260, (1729, None)), (1729, None));
        // A list that keeps its items draws nothing.
        let mut kept = rng();
        own_items(260, (1800, None), &mut kept);
        own_items(76, (1800, None), &mut kept);
        own_items(187, (3651, Some(3653)), &mut kept);
        assert_eq!(kept, rng());
    }

    #[test]
    fn fill_region_count_in_and_make_in_bound_creatures_to_box() {
        // `Region20Init`'s box is 89 × 62 = 5,518 cells with `35:(1, 1, 200)` -> 27 creatures
        // at factor 1.0 and density 0 (`0x47C610`).
        let region_fill = Fill {
            per_area: (1, 1, 200),
            entries: vec![
                Entry {
                    creature: 32,
                    weight: 20,
                    hostile: true,
                },
                Entry {
                    creature: 48,
                    weight: 4,
                    hostile: true,
                },
                Entry {
                    creature: 33,
                    weight: 5,
                    hostile: true,
                },
            ],
            hostile: true,
            word: 1,
        };
        let values = SpawnValues {
            density: 0,
            lowest: 1,
            highest: 3,
        };
        let mut rng = Rng::of(76, 22, 0);
        assert_eq!(count_in(&region_fill, 5518, values, 1, 1.0, &mut rng), 27);
        // Smaller clipped box scales down linearly, floored at 1.
        assert_eq!(count_in(&region_fill, 100, values, 1, 1.0, &mut rng), 1);
        assert_eq!(count_in(&region_fill, 600, values, 1, 1.0, &mut rng), 3);
        // `make_in` stays strictly inside `(origin .. origin + size)`.
        let ground = Ground {
            origin: (100, 200),
            dungeon: false,
            class: |_| Some(1),
            walkable: |_| true,
            flags: |_| Some(0),
        };
        let made = make_in(&rabbits(), 25, (10, 8), &ground, &mut rng);
        assert_eq!(made.len(), 25);
        assert!(
            made.iter()
                .all(|m| (100..110).contains(&m.cell.0) && (200..208).contains(&m.cell.1))
        );
        // Zero width or height yields nothing without drawing from `rng`.
        let mut s0 = Script::new(vec![1, 2, 3]);
        assert!(make_in(&rabbits(), 5, (0, 8), &ground, &mut s0).is_empty());
        assert_eq!(s0.taken(), 0);
        let mut s1 = Script::new(vec![1, 2, 3]);
        assert!(make_in(&rabbits(), 5, (10, 0), &ground, &mut s1).is_empty());
        assert_eq!(s1.taken(), 0);
        assert_eq!(anywhere_in((10, 20), (0, 5), &mut rng), None);
        assert_eq!(anywhere_in((10, 20), (5, 0), &mut rng), None);
    }

    #[test]
    fn pass_two_fallback_respects_settlement_flag_bit_one() {
        // Non-leader creature (type 275, class 7: low nibble != 0).
        let fill = Fill {
            per_area: (1, 1, 4096),
            entries: vec![Entry {
                creature: 275,
                weight: 100,
                hostile: true,
            }],
            hostile: true,
            word: 0,
        };
        // Only (0..4, 0) and (20, 20) lack settlement bit 1; (10, 10) carries REFUSED (0x2).
        let flags = |cell: Cell| {
            if (cell.1 == 0 && (0..4).contains(&cell.0)) || cell == (20, 20) {
                Some(0)
            } else {
                Some(REFUSED)
            }
        };
        let ground = Ground {
            origin: (0, 0),
            dungeon: false,
            class: |_| Some(7),
            walkable: |_| true,
            flags,
        };
        // Rolls: choose=0; pass-1 spot=(0, 0); pass-2 fallback tries (10, 10) [refused],
        // then (20, 20) [allowed].
        let mut dice = Script::new(vec![0, 0, 0, 10, 10, 20, 20]);
        let made = make(&fill, 1, &ground, &mut dice);
        assert_eq!(made.len(), 1);
        assert_eq!(made[0].cell, (20, 20));
        // When every fallback try lands on a refused cell, pass 2 keeps the pass-1 cell.
        let mut refused_all = vec![0, 0, 0];
        refused_all.extend(std::iter::repeat_n(10, 100));
        let made = make(&fill, 1, &ground, &mut Script::new(refused_all));
        assert_eq!(made[0].cell, (0, 0));
        // A creature with unknown class (`None`, defaulted to 0) has low nibble 0 and accepts
        // a refused settlement cell in pass 2.
        let classless = Ground {
            origin: (0, 0),
            dungeon: false,
            class: |_| None,
            walkable: |_| true,
            flags,
        };
        let made = make(
            &fill,
            1,
            &classless,
            &mut Script::new(vec![0, 0, 0, 10, 10]),
        );
        assert_eq!(made[0].cell, (10, 10));
    }

    #[test]
    fn is_open_distinguishes_enclosed_pockets_from_open_areas() {
        let span = i32::try_from(MIN_OPEN_CELLS).expect("fits in i32");
        // Unwalkable start next to an open area returns false.
        assert!(!is_open((0, 0), &|cell| cell != (0, 0)));
        // Exact boundary: MIN_OPEN_CELLS - 1 cells fails; MIN_OPEN_CELLS cells passes.
        assert!(!is_open((0, 0), &|(x, y)| y == 0 && (0..(span - 1)).contains(&x)));
        assert!(is_open((0, 0), &|(x, y)| y == 0 && (0..span).contains(&x)));
        // A 4 × 4 enclosed pocket (like sector 27,47's pine forest hole) fails even though
        // its 12 perimeter cells have 4 walkable cells in a row.
        assert!(!is_open((24, 20), &|(x, y)| {
            (24..28).contains(&x) && (20..24).contains(&y)
        }));
        // A 2-cell pocket fails (kills `==` -> `!=` mutation on MIN_OPEN_CELLS).
        assert!(!is_open((0, 0), &|(x, y)| y == 0 && (0..=1).contains(&x)));
        // Four directional 1-wide corridors of length MIN_OPEN_CELLS starting at (0, 0) verify
        // every orthogonal neighbour step (+x, -x, +y, -y).
        assert!(is_open((0, 0), &|(x, y)| y == 0 && (0..span).contains(&x)));
        assert!(is_open((0, 0), &|(x, y)| y == 0 && (1 - span..=0).contains(&x)));
        assert!(is_open((0, 0), &|(x, y)| x == 0 && (0..span).contains(&y)));
        assert!(is_open((0, 0), &|(x, y)| x == 0 && (1 - span..=0).contains(&y)));
    }

    #[test]
    fn make_in_skips_isolated_pockets_in_every_pass() {
        // Layout in sector (0, 0):
        // - Open area: x in 40..60, y in 0..10 (200 walkable cells >= MIN_OPEN_CELLS).
        // - Isolated 4 × 4 forest pocket: x in 24..28, y in 20..24 (16 walkable cells, passes
        //   4-in-a-row on its perimeter, completely enclosed).
        // - Isolated 1-cell pocket at (38, 5), across a 1-cell wall (x = 39) from open cell
        //   (40, 5), within ±2 of a leader standing at (40, 5).
        let is_pocket =
            |(x, y): Cell| ((24..28).contains(&x) && (20..24).contains(&y)) || (x, y) == (38, 5);
        let is_open_area = |(x, y): Cell| (40..60).contains(&x) && (0..10).contains(&y);
        let walkable = move |cell: Cell| is_open_area(cell) || is_pocket(cell);

        // Pass 1 and pass-2 fallback (non-leader class 7, type 275):
        // Rolls: choose=0; pass-1 tries pocket (24, 20) [rejected] then open (40, 0) [accepted];
        // pass-2 fallback tries pocket (24, 20) [rejected], pocket (27, 23) [rejected], then open
        // (45, 5) [accepted].
        let non_leader = Fill {
            per_area: (1, 1, 4096),
            entries: vec![Entry {
                creature: 275,
                weight: 100,
                hostile: true,
            }],
            hostile: true,
            word: 0,
        };
        let ground_non_leader = Ground {
            origin: (0, 0),
            dungeon: false,
            class: |_| Some(7),
            walkable,
            flags: |_| Some(0),
        };
        let mut dice = Script::new(vec![0, 24, 20, 40, 0, 24, 20, 27, 23, 45, 5]);
        let made = make(&non_leader, 1, &ground_non_leader, &mut dice);
        assert_eq!(made.len(), 1);
        assert_eq!(made[0].cell, (45, 5));

        // When only the 4 × 4 pocket is walkable, pass 1 drops the creature.
        let pocket_only = Ground {
            origin: (0, 0),
            dungeon: false,
            class: |_| Some(7),
            walkable: is_pocket,
            flags: |_| Some(0),
        };
        assert!(make(&non_leader, 3, &pocket_only, &mut Rng::of(27, 47, 0)).is_empty());

        // Pass-2 follower near an open leader at (40, 5) must reject both:
        // - the 1-cell pocket at (38, 5) (dx=-2, dy=0 -> rolls 0, 2), and
        // - a settlement-refused open cell at (41, 5) (dx=+1, dy=0 -> rolls 3, 2),
        // before accepting open allowed cell (40, 6) (dx=0, dy=+1 -> rolls 2, 3).
        let pack_fill = Fill {
            per_area: (2, 2, 4096),
            entries: vec![Entry {
                creature: 304,
                weight: 100,
                hostile: true,
            }],
            hostile: true,
            word: 0,
        };
        let ground_pack = Ground {
            origin: (0, 0),
            dungeon: false,
            class: |_| Some(14),
            walkable,
            flags: |cell| Some(if cell == (41, 5) { REFUSED } else { 0 }),
        };
        // Rolls:
        // creature 0 (leader, class 14): choose=0, slots_roll=0 (3 slots), pass-1 cell=(40, 5)
        // creature 1 (non-leader): choose=0, slots_roll=0 (counter>0), pass-1 cell=(40, 0)
        // pass-2 near leader (40, 5):
        //   try 0: dx=0-2=-2, dy=2-2=0 -> (38, 5) [pocket, rejected]
        //   try 1: dx=3-2=+1, dy=2-2=0 -> (41, 5) [refused, rejected]
        //   try 2: dx=2-2=0,  dy=3-2=+1 -> (40, 6) [open & allowed, accepted]
        let mut pack_dice = Script::new(vec![0, 0, 40, 5, 0, 0, 40, 0, 0, 2, 3, 2, 2, 3]);
        let pack = make(&pack_fill, 2, &ground_pack, &mut pack_dice);
        assert_eq!(pack.len(), 2);
        assert_eq!(pack[0].cell, (40, 5));
        assert_eq!(pack[1].cell, (40, 6));
        assert_eq!(pack[1].pack, Some(0));
    }
}
