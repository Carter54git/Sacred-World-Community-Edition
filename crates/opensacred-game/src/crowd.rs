//! The creatures in one another's way, as the client's test of a step has a creature in a cell
//! stop another's step into it (`0x4F7E10`, docs/re/movement.md, "The objects in the way"): the
//! cells the creatures stand on, at their levels, which the hero's and the walking NPCs' steps
//! and ways go round. Who stops whose step is the rules' (`opensacred_rules::ways::InTheWay`).
//! Beside them, the hero's list of its hostile creatures, nearest first, which its look about
//! makes anew every 0.3 s of the world's ticks ([`Nearest`]).

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
pub use opensacred_rules::ways::{BIG, HOSTILE, constructed, flags_word};
use opensacred_rules::{minds, ways};

use crate::frame::{Step, WorldTick};
use crate::hero::Body;
use crate::npcs::{Dies, Object};
use crate::paths::Cell;
use crate::terrain::Level;

/// How a creature stands in the others' way (`opensacred_rules::ways::InTheWay`), and the level
/// it stands on.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Deref)]
pub struct InTheWay {
    /// Whether it stops the others' steps, whether it stops the hero's too, and whether it
    /// crowds another in its cell.
    #[deref]
    pub stands: ways::InTheWay,
    /// The level it stands on; the hero's is its `Body`'s.
    pub level: Level,
}

impl InTheWay {
    /// An object of category 4 (a chest, a barrel, a vase, a coffin, a cabinet, a book stand, a
    /// shrine) on `level`, which `0x4F7E10` has stop a creature of id above 16 as a creature
    /// does, not the hero.
    pub fn object(level: Level) -> Self {
        Self {
            stands: ways::InTheWay::object(),
            level,
        }
    }

    /// A creature whose `Creature.pak` record has `record_flags` and whose flags word is `word`,
    /// standing on `level`.
    pub fn of(record_flags: u8, word: u32, level: Level) -> Self {
        Self {
            stands: ways::InTheWay::of(record_flags, word),
            level,
        }
    }
}

/// A creature standing in a cell: how it stands in the way, and the master whose steps it does
/// not stop, its follower's ([`ways::stops_its_master`]).
#[derive(Clone, Copy, Debug)]
struct Standing {
    entity: Entity,
    way: InTheWay,
    spares: Option<Entity>,
}

/// Sentinel index terminating an intrusive [`Crowd`] cell chain.
const NONE: usize = usize::MAX;

/// The creatures standing in each cell at each level, this frame.
///
/// Occupants are stored in a flat vector (`entries`) chained per `(Cell, Level)` through `heads`
/// so clearing every frame reuses backing memory without per-cell `Vec` reallocations.
#[derive(Resource, Default)]
pub struct Crowd {
    /// Head index into [`Self::entries`] for each occupied `(Cell, Level)`.
    heads: HashMap<(Cell, Level), usize>,
    /// Flat backing storage of `(standing, next_index)` pairs reused across frames.
    entries: Vec<(Standing, usize)>,
    /// Each gathered creature's own cell, spared by `0x4F7E10` (`stops`/`stops_but`).
    own: HashMap<Entity, Cell>,
}

impl Crowd {
    /// Iterates every [`Standing`] occupant at `(cell, level)`.
    fn at(&self, cell: Cell, level: Level) -> impl Iterator<Item = &Standing> {
        let mut cursor = self.heads.get(&(cell, level)).copied().unwrap_or(NONE);
        std::iter::from_fn(move || {
            if cursor == NONE {
                return None;
            }
            let (standing, next) = &self.entries[cursor];
            cursor = *next;
            Some(standing)
        })
    }

    /// Core `0x4F7E10` cell-occupancy check: spares the stepper's own cell (`self.own`), the
    /// stepper itself, an optional `goal`, and (when `spares_followers`) the stepper's
    /// non-blocking followers (omitted for a mounted hero, whose horse's `+0x39C` has none).
    /// When `hero` and `popup_stamped` (`+0x245 > 0`, `0x5498F0`), every live non-big non-critter
    /// creature blocks the hero while category-4 objects still do not (`InTheWay::stops_hero_step`).
    /// Checks every occupant on the stepper's own `(cell, level)` alone
    /// (docs/decisions/movement.md, "Step collision isolated per level on building cells").
    fn stops_inner(
        &self,
        cell: Cell,
        level: Level,
        (stepper, hero, spares_followers, popup_stamped): (Entity, bool, bool, bool),
        goal: Option<Entity>,
    ) -> bool {
        if self.own.get(&stepper) == Some(&cell) {
            return false;
        }
        self.at(cell, level).any(|standing| {
            standing.entity != stepper
                && Some(standing.entity) != goal
                && (!spares_followers || standing.spares != Some(stepper))
                && if hero {
                    standing.way.stops_hero_step(popup_stamped)
                } else {
                    standing.way.stops_step(false)
                }
        })
    }

    /// Whether a creature stops `stepper`'s step into `cell` at `level`: for the hero (`hero`),
    /// a hostile one; for another, any that stops the others; never the stepper itself, its own
    /// cell (`0x4F7E10`), nor its followers but those that stop it all the same.
    pub fn stops(&self, cell: Cell, level: Level, stepper: Entity, hero: bool) -> bool {
        self.stops_inner(cell, level, (stepper, hero, true, false), None)
    }

    /// [`Self::stops`] but for the creature `goal` that the straight way's test names, its
    /// target's (`0x4FCC80`'s id at `+0x259`, `0x4F823D`–`0x4F824D`; #3360): that one stops no
    /// step, and every other that stops the stepper's does.
    pub fn stops_but(
        &self,
        cell: Cell,
        level: Level,
        (stepper, hero): (Entity, bool),
        goal: Entity,
    ) -> bool {
        self.stops_inner(cell, level, (stepper, hero, true, false), Some(goal))
    }

    /// Whether an unpatched category-4 object in `cell` at `level` stops an NPC's own-id
    /// straight-way test (`0x4F7E10`, `0x4F823D`–`0x4F824D`; docs/re/movement.md, "The straight
    /// way (`0x4FCC80`)"): creatures are skipped, category-4 objects still stop.
    pub fn stops_object(&self, cell: Cell, level: Level) -> bool {
        self.at(cell, level)
            .any(|standing| standing.way.stops_object())
    }

    /// Whether a creature stops the hero `hero` into `cell` at `level`, mounted when `riding`
    /// (`0x4F7E10`; docs/decisions/movement.md, "Riding hero steers its horse"): on foot, only
    /// hostile creatures (sparing own followers); mounted, every creature including the hero's
    /// own followers (since the horse's `+0x39C` has none), while still sparing `hero`
    /// itself and its own cell.
    #[cfg(test)]
    pub fn stops_hero(&self, cell: Cell, level: Level, hero: Entity, riding: bool) -> bool {
        self.stops_hero_stamped(cell, level, hero, (riding, false))
    }

    /// Whether a creature stops the hero `hero` into `cell` at `level`, mounted when `riding`
    /// (`0x4F7E10`; docs/decisions/movement.md, "Riding hero steers its horse"), also applying the
    /// stamped `Popup` dialogue gate (`+0x245 > 0`, `0x5498F0`; docs/re/movement.md, "The objects
    /// in the way"): on foot with `popup_stamped`, every live non-big non-critter creature stops
    /// the hero while category-4 objects still do not.
    pub fn stops_hero_stamped(
        &self,
        cell: Cell,
        level: Level,
        hero: Entity,
        (riding, popup_stamped): (bool, bool),
    ) -> bool {
        self.stops_inner(cell, level, (hero, !riding, !riding, popup_stamped), None)
    }

    /// [`Self::stops_hero_but_stamped`] without a stamped `Popup` dialogue (`0x4FCC80` with target
    /// id at `+0x259`).
    #[cfg(test)]
    pub fn stops_hero_but(
        &self,
        cell: Cell,
        level: Level,
        (hero, riding): (Entity, bool),
        goal: Entity,
    ) -> bool {
        self.stops_hero_but_stamped(cell, level, (hero, riding, false), goal)
    }

    /// [`Self::stops_hero_stamped`] sparing `goal` (`0x4FCC80` with target id at `+0x259`).
    pub fn stops_hero_but_stamped(
        &self,
        cell: Cell,
        level: Level,
        (hero, riding, popup_stamped): (Entity, bool, bool),
        goal: Entity,
    ) -> bool {
        self.stops_inner(
            cell,
            level,
            (hero, !riding, !riding, popup_stamped),
            Some(goal),
        )
    }

    /// Whether another creature than `entity` stands in `cell` at `level`, the hero among them: a
    /// place free of the creatures, as the places about the hero and the fills' ask it.
    pub fn crowded(&self, cell: Cell, level: Level, entity: Entity) -> bool {
        self.crowds((cell, level, false), (entity, None), false)
    }

    /// Whether another creature crowds `entity`, standing in `cell` at `level` (`0x54FCB0`;
    /// docs/re/ai.md, "The peaceful creatures' behaviours"): one other than it and its link `link`
    /// (`+0x570`, the hero for its own horse) in its cell, and in the eight cells about it where it
    /// is `wide` (`opensacred_rules::ways::crowded_about`); on a building's floor 1 (`floor_one`),
    /// in the ground's same cell and the eight about it too, whatever its size (`0x634AF0`).
    pub fn crowds(
        &self,
        (cell, level, floor_one): (Cell, Level, bool),
        (entity, link): (Entity, Option<Entity>),
        wide: bool,
    ) -> bool {
        let about = |level: Level, wide: bool| {
            let steps: &[(i32, i32)] = if wide { &ways::STEPS } else { &[] };
            std::iter::once((0, 0))
                .chain(steps.iter().copied())
                .any(|(dx, dy)| {
                    self.at((cell.0 + dx, cell.1 + dy), level).any(|standing| {
                        standing.entity != entity
                            && Some(standing.entity) != link
                            && standing.way.creature
                    })
                })
        };
        about(level, wide) || (floor_one && about(None, true))
    }

    #[cfg(test)]
    pub(crate) fn add(&mut self, cell: Cell, entity: Entity, way: InTheWay) {
        self.spare(cell, entity, way, None);
    }

    /// Adds a creature standing in `cell`, which does not stop `master`'s steps.
    pub(crate) fn spare(
        &mut self,
        cell: Cell,
        entity: Entity,
        way: InTheWay,
        master: Option<Entity>,
    ) {
        self.own.insert(entity, cell);
        let index = self.entries.len();
        let prev = self.heads.insert((cell, way.level), index).unwrap_or(NONE);
        self.entries.push((
            Standing {
                entity,
                way,
                spares: master,
            },
            prev,
        ));
    }
}

/// Takes the cells the creatures stand on, the hero's at its level of now, and an object's its
/// logical position's, its `0x04` cell, wherever its model is drawn (`npcs::Object`); a creature
/// that another carries or holds stands on none (`0x5FC8B0`, `carried`, `backbreaker`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub fn gather(
    mut crowd: ResMut<Crowd>,
    creatures: Query<
        (
            Entity,
            &Transform,
            &InTheWay,
            Option<&Body>,
            Option<&Object>,
            Option<(&crate::followers::Follower, &crate::ai::Mind)>,
        ),
        (
            Without<crate::carried::Carried>,
            Without<crate::backbreaker::TakenUp>,
            Without<crate::sectors::Unlinked>,
        ),
    >,
) {
    crowd.heads.clear();
    crowd.entries.clear();
    crowd.own.clear();
    for (entity, transform, way, body, object, follower) in &creatures {
        let mut way = *way;
        if let Some(body) = body {
            way.level = body.level();
        }
        let p = object.map_or(transform.translation, |object| object.at);
        // A follower does not stop its master's steps, its master the hero, unless it is hostile
        // to it, a soldier or a guard.
        let spares = follower
            .filter(|(_, mind)| !ways::stops_its_master(mind.hostile(), mind.class, mind.flags))
            .map(|(follower, _)| follower.master);
        crowd.spare(crate::paths::cell_of(p.x, p.z), entity, way, spares);
    }
}

/// The hero's list of its hostile creatures, as the client keeps it for the fight stance and the
/// places about the hero (`0xAD3CE0`, filled by `0x547070`, docs/re/motions.md, "The fight
/// stance"; docs/re/fight.md, "Melee: the AI's state 4"): looked for every 0.3 s of the world's
/// ticks (`minds::Look`, #617) among the creatures of the 3 × 3 sectors about the hero within
/// [`minds::RANGE`] (docs/decisions/fight.md, "The hero's look reaches a fixed 2,625"), at most
/// 55, nearest first.
/// The distance to the nearest is kept as it was while none is found, 0 before any is, as the
/// client's is when the process starts; rebuilt after a load (docs/decisions/saves.md, "Hero's
/// nearby hostiles list rebuilt at a load").
#[derive(Resource, Default)]
pub struct Nearest {
    pub distance: f32,
    /// Whether the last look found one: the hero's own stance asks it (`0x547070` sets the
    /// hero's bit `0x8000` only then).
    pub found: bool,
    /// The hostiles that the last look found, nearest first: none when it found none, as the
    /// list's count (`0xAD3BC8`) is then 0.
    pub hostiles: Vec<Entity>,
    /// Whether the hero looked at this tick: the creatures' thought asks it too, as the same
    /// look wakes them (`ai`).
    pub looked: bool,
    /// Whether that look found the hero held, the first at its hold's end (`minds::Look::looks`),
    /// whose gate wakes no hostile creature and whose terror fells none (`0x5474AB`).
    pub looked_held: bool,
    /// Whether that look found the hero walking, its moving clip playing (`hero::Body::moving`)
    /// through the two ticks after it arrives: the look's gate and its terror reach 400 then
    /// (its action 1 in any sub-state, `0x5474D4`).
    pub hero_moves: bool,
    /// Whether that look found the hero's AI's state 0, as what the hero does stands for it: no
    /// order of a click or a held button to take at the tick ([`Body::ordered`]), no walk to a
    /// horse (`riding::Seat`) and nothing of [`Busy`] (docs/decisions/ai.md, "The hero's AI's
    /// state at the looks stood in by what she does"). The look wakes and stops a creature not
    /// hostile only then (`0x547905`; docs/re/ai.md, "The hero's AI's state at the looks").
    pub hero_idle: bool,
    /// The look's timer.
    look: minds::Look,
}
/// How many hostiles the list keeps.
const LISTED: usize = 55;

/// A hero whose AI's state is not 0, by what it does (docs/re/ai.md, "The hero's AI's state at
/// the looks"): an attack whose strike or shot does not play, deciding or coming on (the states
/// 1, 4 and 8); a spell or an art ordered or made (`making::Making`, the states 6 and 11); a talk,
/// its walk and its window (10); a walk to an item, a container, a door or a stash, and an
/// item's pick-up (1); the collecting (12).
type Busy = Or<(
    (
        With<crate::attack::Attack>,
        Without<crate::attack::Striking>,
    ),
    With<crate::making::Making>,
    With<crate::talk::Talking>,
    With<crate::pickup::Picks>,
    With<crate::pickup::Picking>,
    With<crate::pickup::Collects>,
    With<crate::containers::Opens>,
    With<crate::doors::Opens>,
    With<crate::stashes::Searches>,
)>;

/// Ground distance between two points rounded to the nearest integer (`0x4B2710` in `0x547070`;
/// docs/re/ai.md, "Dormant and awake"), clamped to `32_000` when either axis exceeds `32_000`.
fn rounded_distance(a: Vec3, b: Vec3) -> f32 {
    const AXIS_CLAMP: f32 = 32_000.0;
    let delta = (a - b).xz();
    if delta.x.abs() > AXIS_CLAMP || delta.y.abs() > AXIS_CLAMP {
        return AXIS_CLAMP;
    }
    let rounded = f64::from(delta.x).hypot(f64::from(delta.y)).round();
    let mut units = 0u16;
    for bit in (0..16).rev() {
        let candidate = units | (1u16 << bit);
        if f64::from(candidate) <= rounded {
            units = candidate;
        }
    }
    f32::from(units)
}

/// Resets [`Nearest`] when leaving play so no hostile list or distance carries across sessions.
fn reset_nearest(mut nearest: ResMut<Nearest>) {
    *nearest = Nearest::default();
}

/// At a tick of the world whose time takes the look's timer above 0.3 s (`0x5375C0`, #617), looks
/// for the hero's hostile creatures: those alive and active (not queued under a script's
/// [`ScriptQueue`](crate::npcs::ScriptQueue), carried, taken up or unlinked) that are hostile to
/// the hero by their sides and types (`0x548F30`, `ai::Mind::hostile`), or whose sides are turned
/// over (the effect 14, `0x5472FB`, #3976), in the 3 × 3 sectors about the hero and within
/// [`minds::RANGE`] by rounded integer distance (`0x4B2710`); not by their flags word, whose bits
/// 0 and 1 a summoned follower has too (#1013); none while the hero is dead (`0xAD3BC8` is 0),
/// knocked back or lying knocked down ([`minds::Look::looks`]). Each look clears a shoo's stance
/// bit (`ai::Shoos`, `0x547070`; docs/re/ai.md, "Children and jugglers").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub(crate) fn look(
    mut commands: Commands,
    tick: Res<WorldTick>,
    mut nearest: ResMut<Nearest>,
    hero: Query<(
        Entity,
        &Transform,
        &Body,
        Has<Dies>,
        Has<crate::knock_down::KnockHeld>,
        Has<crate::fight::Downed>,
        Option<&crate::riding::Seat>,
        Has<crate::ai::Shoos>,
    )>,
    busy: Query<(), (With<Body>, Busy)>,
    creatures: Query<
        (
            Entity,
            &Transform,
            &crate::ai::Mind,
            Option<&crate::npcs::ScriptQueue>,
        ),
        (
            Without<Dies>,
            Without<crate::carried::Carried>,
            Without<crate::backbreaker::TakenUp>,
            Without<crate::sectors::Unlinked>,
        ),
    >,
) {
    let nearest = &mut *nearest;
    let hero = hero.iter().next();
    if hero.is_some_and(|(_, _, _, dead, ..)| dead) {
        nearest.looked = false;
        nearest.looked_held = false;
        nearest.found = false;
        nearest.hostiles.clear();
        return;
    }
    // Knocked back or lying knocked down, the hero is held (`+0x200` bit `0x40000`).
    let held = hero.is_some_and(|(_, _, _, _, knocked, downed, _, _)| knocked || downed);
    let look = nearest.look.looks(tick.seconds.unwrap_or_default(), held);
    nearest.looked = look.is_some();
    nearest.looked_held = look == Some(true);
    let (Some((the_hero, hero, body, _, _, _, seat, shooed)), true) = (hero, nearest.looked) else {
        return;
    };
    if shooed {
        commands.entity(the_hero).remove::<crate::ai::Shoos>();
    }
    nearest.hero_moves = body.moving().is_some();
    // The look comes before the hero's orders are taken in its tick: an order of this tick is
    // the AI's state 2 that a click or a held button writes, which stands until that update.
    nearest.hero_idle = !body.ordered()
        && !matches!(seat, Some(crate::riding::Seat::Approaching { .. }))
        && busy.is_empty();
    let sector = |p: Vec3| {
        let side = crate::iso::CELL * 64.0;
        ((p.x / side).floor(), (p.z / side).floor())
    };
    let (sx, sy) = sector(hero.translation);
    let mut found: Vec<(f32, Entity)> = creatures
        .iter()
        .filter(|(_, _, mind, queue)| {
            (mind.hostile() || mind.turned) && queue.is_none_or(crate::npcs::ScriptQueue::is_empty)
        })
        .filter(|(_, t, _, _)| {
            let (x, y) = sector(t.translation);
            (x - sx).abs() <= 1.0 && (y - sy).abs() <= 1.0
        })
        .map(|(entity, t, _, _)| (rounded_distance(t.translation, hero.translation), entity))
        .filter(|&(d, _)| d < minds::RANGE)
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.truncate(LISTED);
    nearest.found = !found.is_empty();
    if let Some(&(distance, _)) = found.first() {
        nearest.distance = distance;
    }
    // Replaces the list even when empty, leaving no stale id from a prior scan (docs/decisions/ai.md,
    // "Set 52's turned hold reads current hostiles without stale list entries").
    nearest.hostiles = found.into_iter().map(|(_, entity)| entity).collect();
}

/// The cells the creatures stand on, taken before the hero and the NPCs move, and the hero's
/// list of hostiles.
pub struct CrowdPlugin;

impl Plugin for CrowdPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Crowd>()
            .init_resource::<Nearest>()
            .add_systems(OnExit(crate::game::AppState::InGame), reset_nearest)
            .add_systems(
                Update,
                (gather, look.run_if(crate::frame::ticked)).in_set(Step::Crowd),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hero_is_stopped_by_the_hostile_alone_and_the_others_by_all() {
        let mut world = World::new();
        let (hero, guard, captain, rabbit, troll) = (
            world.spawn_empty().id(),
            world.spawn_empty().id(),
            world.spawn_empty().id(),
            world.spawn_empty().id(),
            world.spawn_empty().id(),
        );
        let mut crowd = Crowd::default();
        crowd.add(
            (1, 1),
            guard,
            InTheWay::of(0, flags_word([0x0E, 0x46]), None),
        );
        crowd.add(
            (2, 2),
            captain,
            InTheWay::of(0, flags_word([0x0E, 0x46, 0x13]), None),
        );
        // A fill's critter, by its constructor's bit, and a big creature, stop no one.
        crowd.add((3, 3), rabbit, InTheWay::of(0, constructed(516, 0), None));
        crowd.add((4, 4), troll, InTheWay::of(BIG, flags_word([0x12]), None));
        crowd.add((5, 5), hero, InTheWay::of(0, 0, None));
        // A summoned wolf, of bit 0, stops others, not its master.
        let wolf = world.spawn_empty().id();
        crowd.spare((7, 7), wolf, InTheWay::of(0, 0x101, None), Some(hero));
        assert!(!crowd.stops((7, 7), None, hero, true));
        assert!(crowd.stops((7, 7), None, guard, false));
        // The hero walks through the guard, not through the captain.
        assert!(!crowd.stops((1, 1), None, hero, true));
        assert!(crowd.stops((2, 2), None, hero, true));
        // An NPC is stopped by the guard, the captain and the hero, not by itself.
        assert!(crowd.stops((1, 1), None, captain, false));
        assert!(crowd.stops((5, 5), None, guard, false));
        assert!(!crowd.stops((1, 1), None, guard, false));
        // Nobody by the rabbit or the troll; nothing on another level.
        assert!(!crowd.stops((3, 3), None, guard, false) && !crowd.stops((4, 4), None, hero, true));
        assert!(!crowd.stops((1, 1), Some((0, 0, 1)), captain, false));
        // The hero's cell is crowded for another, the rabbit's too, not a chest's.
        assert!(crowd.crowded((5, 5), None, guard) && !crowd.crowded((5, 5), None, hero));
        assert!(crowd.crowded((3, 3), None, troll));
        let chest = world.spawn_empty().id();
        crowd.add((6, 6), chest, InTheWay::object(None));
        assert!(!crowd.crowded((6, 6), None, guard));
        // The line's target stops no step on it, every other as ever (#3360).
        assert!(!crowd.stops_but((5, 5), None, (guard, false), hero));
        assert!(crowd.stops_but((5, 5), None, (guard, false), captain));
        assert!(!crowd.stops_but((1, 1), None, (guard, false), captain));
        assert!(crowd.stops_but((1, 1), None, (captain, false), hero));
    }

    /// A creature is crowded by another in its cell, by one in the eight cells about it where it
    /// is wide, never by its link, and on a building's floor 1 by one on the ground's cells about
    /// it too, whatever its size (docs/re/ai.md, "The peaceful creatures' behaviours").
    #[test]
    fn a_wide_creature_is_crowded_about_its_cell_and_one_on_the_floor_one_by_the_grounds() {
        let mut world = World::new();
        let mut crowd = Crowd::default();
        let [goblin, other, hero, horse] = [(); 4].map(|_| world.spawn_empty().id());
        let floor = Some((0, 0, 1));
        crowd.add((5, 5), goblin, InTheWay::of(0, 0, None));
        crowd.add((6, 6), other, InTheWay::of(0, 0, None));
        // Wide, it is crowded by the corner's creature; narrow, by none.
        assert!(crowd.crowds(((5, 5), None, false), (goblin, None), true));
        assert!(!crowd.crowds(((5, 5), None, false), (goblin, None), false));
        // Two cells off, nobody crowds it, nor on another level.
        assert!(!crowd.crowds(((3, 3), None, false), (other, None), true));
        assert!(!crowd.crowds(((6, 6), floor, false), (horse, None), true));
        // The hero's own horse beside the hero, its link, is not crowded by it.
        crowd.add((1, 1), hero, InTheWay::of(0, 0, None));
        crowd.add((1, 2), horse, InTheWay::of(0, 0, None));
        assert!(!crowd.crowds(((1, 2), None, false), (horse, Some(hero)), true));
        assert!(crowd.crowds(((1, 2), None, false), (horse, None), true));
        // On the floor 1, a narrow creature counts the ground's cells about it; on another floor,
        // its own layer's alone.
        crowd.add((6, 5), horse, InTheWay::of(0, 0, floor));
        assert!(crowd.crowds(((6, 5), floor, true), (horse, None), false));
        assert!(!crowd.crowds(((6, 5), floor, false), (horse, None), false));
        // A creature's own place on the ground does not crowd it from the floor.
        assert!(!crowd.crowds(((7, 7), floor, true), (other, None), false));
    }

    #[test]
    fn the_hero_held_makes_no_look_and_its_first_at_the_holds_end_finds_it_held() {
        // docs/re/ai.md, "Dormant and awake": a knock-back's 3 s, then the looks of the ticks.
        let mut app = App::new();
        app.init_resource::<Nearest>()
            .init_resource::<WorldTick>()
            .add_systems(Update, look);
        let hero = app
            .world_mut()
            .spawn((
                Transform::default(),
                Body::standing(),
                crate::knock_down::KnockHeld(3.0),
            ))
            .id();
        let tick = |app: &mut App| {
            app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.125);
            app.update();
            let nearest = app.world().resource::<Nearest>();
            (nearest.looked, nearest.looked_held)
        };
        for _ in 0..24 {
            assert_eq!(tick(&mut app), (false, false));
        }
        app.world_mut()
            .entity_mut(hero)
            .remove::<crate::knock_down::KnockHeld>();
        assert_eq!(tick(&mut app), (true, true));
        assert_eq!(tick(&mut app), (false, false));
        assert_eq!(tick(&mut app), (false, false));
        assert_eq!(tick(&mut app), (true, false));
    }

    #[test]
    fn the_look_finds_the_hero_walking_to_its_stopping_ticks_and_its_ai_state_by_its_doings() {
        // docs/re/ai.md, "Dormant and awake" and "The hero's AI's state at the looks".
        let mut app = App::new();
        app.init_resource::<Nearest>()
            .init_resource::<WorldTick>()
            .add_systems(Update, look);
        let hero = app
            .world_mut()
            .spawn((Transform::default(), Body::arrived()))
            .id();
        let foe = app.world_mut().spawn_empty().id();
        // Each tick of 0.35 s takes the look's timer above its period.
        let look = |app: &mut App| {
            app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.35);
            app.update();
            let nearest = app.world().resource::<Nearest>();
            assert!(nearest.looked);
            (nearest.hero_moves, nearest.hero_idle)
        };
        // Arrived, its walk's clip playing on: it walks for the gate, in the AI's state 0.
        assert_eq!(look(&mut app), (true, true));
        // A click's order to take at the tick: the AI's state 2.
        let mut body = Body::standing();
        body.send(Vec3::X);
        app.world_mut().entity_mut(hero).insert(body);
        assert_eq!(look(&mut app), (false, false));
        // An attack deciding or coming on, then its strike playing.
        app.world_mut()
            .entity_mut(hero)
            .insert((Body::standing(), crate::attack::Attack::ordered(foe)));
        assert_eq!(look(&mut app), (false, false));
        app.world_mut()
            .entity_mut(hero)
            .insert(crate::attack::Striking::stand_in());
        assert_eq!(look(&mut app), (false, true));
        // A walk to a horse.
        app.world_mut()
            .entity_mut(hero)
            .remove::<(crate::attack::Attack, crate::attack::Striking)>()
            .insert(crate::riding::Seat::Approaching {
                horse: foe,
                point: Vec3::ZERO,
                heading: Vec3::X,
                tries: 0,
            });
        assert_eq!(look(&mut app), (false, false));
        app.world_mut()
            .entity_mut(hero)
            .remove::<crate::riding::Seat>();
        assert_eq!(look(&mut app), (false, true));
    }

    #[test]
    fn an_object_takes_its_cell_wherever_its_model_is_drawn() {
        let mut app = App::new();
        app.init_resource::<Crowd>().add_systems(Update, gather);
        // A chest of cell (6, 6) whose model is drawn in cell (9, 6).
        app.world_mut().spawn((
            Transform::from_translation(crate::iso::ground(9.5, 6.5)),
            InTheWay::object(None),
            Object {
                at: crate::iso::ground(6.5, 6.5),
                level: None,
            },
        ));
        let walker = app.world_mut().spawn_empty().id();
        app.update();
        let crowd = app.world().resource::<Crowd>();
        assert!(crowd.stops((6, 6), None, walker, false));
        assert!(!crowd.stops((9, 6), None, walker, false));
    }

    #[test]
    fn a_shoo_clears_at_the_heros_next_look() {
        // docs/re/ai.md, "Children and jugglers": a shoo's stance bit holds until the hero's next
        // look, not a fixed timer (#5514).
        let mut app = App::new();
        app.init_resource::<Nearest>()
            .init_resource::<WorldTick>()
            .add_systems(Update, look);
        let hero = app
            .world_mut()
            .spawn((Transform::default(), Body::standing()))
            .id();
        // Advance the look timer by 0.25 s (0.05 s shy of the 0.3 s look period).
        app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.25);
        app.update();
        assert!(!app.world().resource::<Nearest>().looked);
        // A child shoo inserts `Shoos`; a tick of 0.04 s before the look keeps it.
        app.world_mut()
            .entity_mut(hero)
            .insert(crate::ai::Shoos { toward: Vec3::X });
        app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.04);
        app.update();
        assert!(!app.world().resource::<Nearest>().looked);
        assert!(app.world().get::<crate::ai::Shoos>(hero).is_some());
        // The next tick reaches the look (0.1 s after the shoo) with no hostile within 350 and
        // clears `Shoos` at that look.
        app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.06);
        app.update();
        let nearest = app.world().resource::<Nearest>();
        assert!(nearest.looked && !nearest.found);
        assert!(app.world().get::<crate::ai::Shoos>(hero).is_none());
    }

    #[test]
    fn stops_and_stops_but_spare_steppers_own_cell_and_mounted_blocks_followers() {
        let mut world = World::new();
        let [hero, hostile, other, follower] = std::array::from_fn(|_| world.spawn_empty().id());
        let mut crowd = Crowd::default();
        crowd.add((5, 5), hero, InTheWay::of(0, 0, None));
        // Another hostile sharing stepper's own cell `(5, 5)` does not stop tests of `(5, 5)`.
        crowd.add((5, 5), hostile, InTheWay::of(0, flags_word([0x12]), None));
        crowd.add((6, 5), other, InTheWay::of(0, flags_word([0x12]), None));
        crowd.spare((7, 5), follower, InTheWay::of(0, 0x101, None), Some(hero));

        assert!(!crowd.stops((5, 5), None, hero, true));
        assert!(!crowd.stops_but((5, 5), None, (hero, true), other));
        assert!(!crowd.stops_hero((5, 5), None, hero, true));
        assert!(crowd.stops((6, 5), None, hero, true));

        // On foot hero passes own follower; mounted hero is stopped by own follower.
        assert!(!crowd.stops_hero((7, 5), None, hero, false));
        assert!(crowd.stops_hero((7, 5), None, hero, true));
        assert!(crowd.stops_hero_but((7, 5), None, (hero, true), other));
        assert!(!crowd.stops_hero_but((7, 5), None, (hero, true), follower));
    }

    #[test]
    fn gather_reuses_flat_entries_and_preserves_multi_occupant_cells() {
        let mut app = App::new();
        app.init_resource::<Crowd>().add_systems(Update, gather);
        let hero = app.world_mut().spawn_empty().id();
        let other = app.world_mut().spawn_empty().id();
        let guard = app
            .world_mut()
            .spawn((
                Transform::from_translation(crate::iso::ground(5.5, 5.5)),
                InTheWay::of(0, flags_word([0x0E, 0x46]), None),
            ))
            .id();
        let captain = app
            .world_mut()
            .spawn((
                Transform::from_translation(crate::iso::ground(5.5, 5.5)),
                InTheWay::of(0, flags_word([0x0E, 0x46, 0x13]), None),
            ))
            .id();
        app.update();
        let cap_before = {
            let crowd = app.world().resource::<Crowd>();
            // Both occupants of `(5, 5)` are linked: hostile captain stops hero while friendly
            // guard still stops another NPC even when captain is spared.
            assert!(crowd.stops((5, 5), None, hero, true));
            assert!(!crowd.stops_but((5, 5), None, (guard, false), captain));
            assert!(crowd.stops_but((5, 5), None, (other, false), captain));
            assert!(crowd.stops_but((5, 5), None, (other, false), guard));
            crowd.entries.capacity()
        };
        assert!(cap_before >= 2);

        // Move captain to `(7, 5)` and verify flat storage is reused without reallocation.
        app.world_mut()
            .get_mut::<Transform>(captain)
            .unwrap()
            .translation = crate::iso::ground(7.5, 5.5);
        app.update();
        let crowd = app.world().resource::<Crowd>();
        assert!(!crowd.stops((5, 5), None, hero, true));
        assert!(crowd.stops((7, 5), None, hero, true));
        assert_eq!(crowd.entries.capacity(), cap_before);
    }

    #[test]
    fn unlinked_creatures_are_omitted_until_relinked() {
        let mut app = App::new();
        app.init_resource::<Crowd>().add_systems(Update, gather);
        let hero = app.world_mut().spawn_empty().id();
        let hostile = app
            .world_mut()
            .spawn((
                Transform::from_translation(crate::iso::ground(5.5, 5.5)),
                InTheWay::of(0, flags_word([0x08, 0x12]), None),
                crate::sectors::Unlinked,
            ))
            .id();
        app.update();
        assert!(
            !app.world()
                .resource::<Crowd>()
                .stops((5, 5), None, hero, true)
        );
        app.world_mut()
            .entity_mut(hostile)
            .remove::<crate::sectors::Unlinked>();
        app.update();
        assert!(
            app.world()
                .resource::<Crowd>()
                .stops((5, 5), None, hero, true)
        );
    }

    #[test]
    fn stops_object_checks_only_category_4_objects_and_popup_hero_blocks_only_creatures() {
        let mut world = World::new();
        let (hero, guard, troll, rabbit, barrel) = (
            world.spawn_empty().id(),
            world.spawn_empty().id(),
            world.spawn_empty().id(),
            world.spawn_empty().id(),
            world.spawn_empty().id(),
        );
        let mut crowd = Crowd::default();
        crowd.add(
            (1, 1),
            guard,
            InTheWay::of(0, flags_word([0x0E, 0x46]), None),
        );
        crowd.add((2, 1), troll, InTheWay::of(BIG, 0, None));
        crowd.add((3, 1), rabbit, InTheWay::of(0, ways::CRITTER, None));
        crowd.add((4, 1), barrel, InTheWay::object(None));

        // Own-id NPC straight-way check skips creatures and stops only at category-4 objects.
        assert!(!crowd.stops_object((1, 1), None));
        assert!(!crowd.stops_object((2, 1), None));
        assert!(crowd.stops_object((4, 1), None));

        // Without Popup stamp, peaceful guard does not block hero; with Popup stamp (+0x245 > 0),
        // peaceful live non-big non-critter guard blocks hero while big, critter and category-4
        // objects still do not.
        assert!(!crowd.stops_hero_stamped((1, 1), None, hero, (false, false)));
        assert!(crowd.stops_hero_stamped((1, 1), None, hero, (false, true)));
        assert!(!crowd.stops_hero_stamped((2, 1), None, hero, (false, true)));
        assert!(!crowd.stops_hero_stamped((3, 1), None, hero, (false, true)));
        assert!(!crowd.stops_hero_stamped((4, 1), None, hero, (false, true)));
    }

    #[test]
    fn look_filters_dead_hero_queued_carried_taken_up_and_unlinked_creatures() {
        // docs/re/motions.md, "The fight stance" (`0x547070`, `0xAD3BC8`): dead hero clears the
        // hostile list, and creatures with a non-empty `ScriptQueue`, `Carried`, `TakenUp`, or
        // `Unlinked` are excluded.
        let mut app = App::new();
        app.init_resource::<Nearest>()
            .init_resource::<WorldTick>()
            .add_systems(Update, look);
        let hero = app
            .world_mut()
            .spawn((Transform::default(), Body::standing()))
            .id();
        let hostile_mind =
            || crate::ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (76, 2));
        let active = app
            .world_mut()
            .spawn((Transform::from_xyz(120.0, 0.0, 0.0), hostile_mind()))
            .id();
        // Empty ScriptQueue is still listed.
        let empty_queue = app
            .world_mut()
            .spawn((
                Transform::from_xyz(150.0, 0.0, 0.0),
                hostile_mind(),
                crate::npcs::ScriptQueue::default(),
            ))
            .id();
        // Non-empty ScriptQueue, Carried, TakenUp, and Unlinked are excluded.
        let _queued = app
            .world_mut()
            .spawn((
                Transform::from_xyz(80.0, 0.0, 0.0),
                hostile_mind(),
                crate::npcs::ScriptQueue::non_empty(),
            ))
            .id();
        let _carried = app
            .world_mut()
            .spawn((
                Transform::from_xyz(90.0, 0.0, 0.0),
                hostile_mind(),
                crate::carried::Carried::for_test(hero),
            ))
            .id();
        let _taken = app
            .world_mut()
            .spawn((
                Transform::from_xyz(100.0, 0.0, 0.0),
                hostile_mind(),
                crate::backbreaker::TakenUp::for_test(hero),
            ))
            .id();
        let _unlinked = app
            .world_mut()
            .spawn((
                Transform::from_xyz(110.0, 0.0, 0.0),
                hostile_mind(),
                crate::sectors::Unlinked,
            ))
            .id();

        app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.35);
        app.update();
        let nearest = app.world().resource::<Nearest>();
        assert!(nearest.found);
        assert_eq!(nearest.hostiles, vec![active, empty_queue]);
        assert_eq!(nearest.distance, 120.0);

        // Killing the hero empties the list (`0xAD3BC8 == 0`) while leaving prior distance intact.
        app.world_mut().entity_mut(hero).insert(Dies::default());
        app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.35);
        app.update();
        let nearest = app.world().resource::<Nearest>();
        assert!(!nearest.found);
        assert!(nearest.hostiles.is_empty());
        assert_eq!(nearest.distance, 120.0);
    }

    #[test]
    fn look_rounds_distances_to_nearest_integer_and_resets_nearest_on_exit() {
        // docs/re/ai.md, "Dormant and awake" (`0x547070`, `0x4B2710`): distances round to the
        // nearest integer before range filtering (`< 2625`) and storage at `0xAD3CE4`, and leaving
        // play resets `Nearest` to its default.
        let mut app = App::new();
        app.add_plugins(bevy::state::app::StatesPlugin)
            .init_state::<crate::game::AppState>()
            .init_resource::<WorldTick>()
            .add_plugins(CrowdPlugin);
        app.world_mut()
            .resource_mut::<NextState<crate::game::AppState>>()
            .set(crate::game::AppState::InGame);
        app.update();

        let _hero = app
            .world_mut()
            .spawn((Transform::default(), Body::standing()))
            .id();
        let hostile_mind =
            || crate::ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (76, 2));
        // 2624.6 rounds up to 2625 -> excluded by `< minds::RANGE` (2625).
        let _outside = app
            .world_mut()
            .spawn((Transform::from_xyz(2624.6, 0.0, 0.0), hostile_mind()))
            .id();
        // 299.6 rounds up to 300.
        let near = app
            .world_mut()
            .spawn((Transform::from_xyz(299.6, 0.0, 0.0), hostile_mind()))
            .id();

        app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.35);
        app.update();
        let nearest = app.world().resource::<Nearest>();
        assert!(nearest.found);
        assert_eq!(nearest.hostiles, vec![near]);
        assert_eq!(nearest.distance, 300.0);

        // Exiting InGame resets Nearest back to default (with no world tick running in Menu).
        app.world_mut().resource_mut::<WorldTick>().seconds = None;
        app.world_mut()
            .resource_mut::<NextState<crate::game::AppState>>()
            .set(crate::game::AppState::Menu);
        app.update();
        let nearest = app.world().resource::<Nearest>();
        assert!(!nearest.found);
        assert!(nearest.hostiles.is_empty());
        assert_eq!(nearest.distance, 0.0);
    }
}
