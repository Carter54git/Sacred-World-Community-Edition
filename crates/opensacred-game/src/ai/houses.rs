//! The townsfolk's houses and doors: the nearest door they take ([`nearest_door`]), their way
//! into a house by its points ([`entering`]), the cells they go in to and out to ([`indoors`],
//! [`outdoors`]) and their gait ([`townsfolk_walk`]), following docs/re/ai.md, "Houses and doors";
//! their departures are docs/decisions/ai.md, "Townsfolk walk through a near door at once" and
//! "Townsfolk's traders, doors and danger".

use super::*;

/// The nearest door of a townsperson at `here` of `doors` (`0x4EE300`; docs/re/ai.md, "Houses and
/// doors"), none whose trigger's bar keeps it from opening (`barred`, `+0x0A` bit 15): its own
/// sector's nearest where it lies within [`OWN_SECTORS_DOOR`], else the nearest of the 3 × 3
/// sectors about it, in a straight line on the ground, the first found of equals; none without
/// one. Its callers bound it.
pub(super) fn nearest_door(
    here: Vec3,
    doors: &[(Entity, Vec3, Option<DoorPoints>)],
    barred: impl Fn(Entity) -> bool,
) -> Option<(Entity, Vec3, Option<DoorPoints>)> {
    let (x, y) = sector_of(here);
    let distance = |at: Vec3| (at - here).xz().length();
    let nearest = |own: bool| {
        doors
            .iter()
            .copied()
            .filter(|&(door, at, _)| {
                let (ax, ay) = sector_of(at);
                if barred(door) {
                    false
                } else if own {
                    (ax, ay) == (x, y)
                } else {
                    (ax - x).abs() <= 1.0 && (ay - y).abs() <= 1.0
                }
            })
            .min_by(|a, b| distance(a.1).total_cmp(&distance(b.1)))
    };
    nearest(true)
        .filter(|&(_, at, _)| distance(at) < OWN_SECTORS_DOOR)
        .or_else(|| nearest(false))
}

/// A townsperson's walk to `target` on its level `level`, at a run where it `runs`, the gait 2 of
/// its ways in danger before the Daemon (`0x4F1691`, `0x4F396D`), else at a walk.
pub(super) fn townsfolk_walk(target: Vec3, level: Level, mind: &minds::Mind, runs: bool) -> Walk {
    if runs {
        Walk::run(target, level, mind.run)
    } else {
        Walk::to(target, level, mind.speed)
    }
}

/// The world point at the centre of global cell `cell`, on the ground plane.
pub(super) fn centre((x, y): (i32, i32)) -> Option<Vec3> {
    let (x, y) = (
        f32::from(i16::try_from(x).ok()?),
        f32::from(i16::try_from(y).ok()?),
    );
    Some(crate::iso::ground(x + 0.5, y + 0.5))
}

/// A whole number at random from `low` to `high`, both included.
pub(super) fn among(low: i32, high: i32, rng: &mut Rng) -> i32 {
    let span = u32::try_from(high - low + 1).unwrap_or(1);
    low + i32::try_from(rng.below(span)).unwrap_or(0)
}

/// How near its door a townsperson going in opens it and walks through (`0x4F0F5E`).
pub(super) const OPENS_WITHIN: f32 = 350.0;

/// The way a townsperson at `here` on the ground goes into a house by the door `door` at `at`
/// with its `points` (the sub-states 8, 9 and 7, docs/re/ai.md, "Houses and doors", #431):
/// farther than 350 from the door, to its outer point, from which it goes on ([`Entering`]);
/// within 350, through the door to its inner point on the building's floor, opening it, with no
/// tick toward the outer point first (docs/decisions/ai.md, "Townsfolk walk through a near door
/// at once"). `None` where the door has no inner point on a floor or no outer one on the ground.
pub(super) fn entering(
    (door, at, points): (Entity, Vec3, Option<DoorPoints>),
    here: Vec3,
    heights: &Heights,
) -> Option<Entering> {
    let points = points?;
    let ((inner, true), (outer, false)) = (points.inner?, points.outer?) else {
        return None;
    };
    let inner = centre(inner)?;
    let level = heights.level_of(paths::cell_of(inner.x, inner.z));
    let inner = inner.with_y(heights.standing(inner.x, inner.z, level).unwrap_or(here.y));
    if (at - here).xz().length() > OPENS_WITHIN {
        Some(Entering::ToDoor(
            centre(outer)?.with_y(here.y),
            (door, at, inner),
        ))
    } else {
        Some(Entering::Through(door, inner, level))
    }
}

/// How near a door's point a townsperson whose roll stops walks off (`0x4F332F`).
pub(super) const BY_DOOR_POINT: f32 = 24.0;

/// Whether a townsperson at `here` stands within [`BY_DOOR_POINT`] of a point of the door
/// `door`, its inner or its outer one (`0x4F332F`).
pub(super) fn by_door_point(door: Option<(Entity, Vec3, Option<DoorPoints>)>, here: Vec3) -> bool {
    door.and_then(|(_, _, points)| points)
        .is_some_and(|points| {
            [points.inner, points.outer]
                .into_iter()
                .flatten()
                .filter_map(|(cell, _)| centre(cell))
                .any(|point| (point - here).xz().length() <= BY_DOOR_POINT)
        })
}

/// A stage of a townsperson's going in ([`entering`]).
pub(super) enum Entering {
    /// To the door's outer point, the door, where it stands and its inner point to go on to.
    ToDoor(Vec3, (Entity, Vec3, Vec3)),
    /// Through the door to its inner point and its level.
    Through(Entity, Vec3, Level),
}

/// The cell a townsperson goes in to by the door at `door` (`0x4EEFA0`): of 15 cells 2 to 9
/// cells from the door's along each axis, either way, that a building's ground floor holds and
/// that one may stand on, the farthest from the door; and its level.
pub(super) fn indoors(
    door: Vec3,
    heights: &Heights,
    rng: &mut Rng,
) -> Option<(Vec3, crate::terrain::Level)> {
    let (dx, dy) = paths::cell_of(door.x, door.z);
    (0..DOOR_TRIES)
        .filter_map(|_| {
            let mut offset = || {
                let d = among(INDOORS.0, INDOORS.1, rng);
                if rng.below(2) == 0 { -d } else { d }
            };
            let cell = (dx + offset(), dy + offset());
            let level = heights.level_of(cell)?;
            heights
                .walkable_on(cell, Some(level))
                .then_some((centre(cell)?, Some(level)))
        })
        .max_by(|a, b| {
            let (da, db) = ((a.0 - door).length_squared(), (b.0 - door).length_squared());
            da.total_cmp(&db)
        })
}

/// The cell a townsperson goes out to by the door at `door` (`0x4F1AB9`): the first of 15 cells
/// -4 to 5 cells from the door's along each axis that no building covers and that one may walk
/// on.
pub(super) fn outdoors(door: Vec3, heights: &Heights, rng: &mut Rng) -> Option<Vec3> {
    let (dx, dy) = paths::cell_of(door.x, door.z);
    (0..DOOR_TRIES).find_map(|_| {
        let cell = (
            dx + among(OUTDOORS.0, OUTDOORS.1, rng),
            dy + among(OUTDOORS.0, OUTDOORS.1, rng),
        );
        let at = centre(cell)?;
        (heights.building(at.x, at.z).is_none() && heights.walkable_on(cell, None)).then_some(at)
    })
}
