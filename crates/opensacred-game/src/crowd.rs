//! The creatures in one another's way, as the client's test of a step has a creature in a cell
//! stop another's step into it (`0x4F7E10`, docs/re/movement.md, "The objects in the way"): the
//! cells the creatures stand on, at their levels, which the hero's and the walking NPCs' steps
//! and ways go round. Who stops whose step is the rules' (`opensacred_rules::ways::InTheWay`).
//! Beside them, the hero's list of its hostile creatures, nearest first, which its look about
//! makes anew every 0.3 s of the world's ticks ([`Nearest`]).

use std::collections::HashMap;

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

/// The creatures standing in each cell at each level, this frame.
#[derive(Resource, Default)]
pub struct Crowd {
    cells: HashMap<(Cell, Level), Vec<Standing>>,
}

impl Crowd {
    /// Whether a creature stops `stepper`'s step into `cell` at `level`: for the hero (`hero`),
    /// a hostile one; for another, any that stops the others; never the stepper itself, nor its
    /// followers but those that stop it all the same.
    pub fn stops(&self, cell: Cell, level: Level, stepper: Entity, hero: bool) -> bool {
        self.cells.get(&(cell, level)).is_some_and(|here| {
            here.iter().any(|standing| {
                standing.entity != stepper
                    && standing.spares != Some(stepper)
                    && standing.way.stops_step(hero)
            })
        })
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
        self.cells.get(&(cell, level)).is_some_and(|here| {
            here.iter().any(|standing| {
                standing.entity != stepper
                    && standing.entity != goal
                    && standing.spares != Some(stepper)
                    && standing.way.stops_step(hero)
            })
        })
    }

    /// Whether another creature than `entity` stands in `cell` at `level`, the hero among them
    /// (`0x54FCB0`): its own cell alone (docs/decisions/ai.md, "Parting and stepping aside by a
    /// creature's own cell").
    pub fn crowded(&self, cell: Cell, level: Level, entity: Entity) -> bool {
        self.cells.get(&(cell, level)).is_some_and(|here| {
            here.iter()
                .any(|standing| standing.entity != entity && standing.way.creature)
        })
    }

    #[cfg(test)]
    pub(crate) fn add(&mut self, cell: Cell, entity: Entity, way: InTheWay) {
        self.spare(cell, entity, way, None);
    }

    /// Adds a creature standing in `cell`, which does not stop `master`'s steps.
    fn spare(&mut self, cell: Cell, entity: Entity, way: InTheWay, master: Option<Entity>) {
        self.cells
            .entry((cell, way.level))
            .or_default()
            .push(Standing {
                entity,
                way,
                spares: master,
            });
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
        ),
    >,
) {
    crowd.cells.clear();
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
/// [`minds::RANGE`], at most 55, nearest first.
/// The distance to the nearest is kept as it was while none is found, 0 before any is, as the
/// client's is when the process starts.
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

/// At a tick of the world whose time takes the look's timer above 0.3 s (`0x5375C0`, #617), looks
/// for the hero's hostile creatures: those alive that are hostile to the hero by their sides and
/// types (`0x548F30`, `ai::Mind::hostile`), or whose sides are turned over (the effect 14,
/// `0x5472FB`, #3976), in the 3 × 3 sectors about the hero and within [`minds::RANGE`]; not by
/// their flags word, whose bits 0 and 1 a summoned follower has too (#1013); none while the hero
/// is knocked back or lies knocked down ([`minds::Look::looks`]).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub(crate) fn look(
    tick: Res<WorldTick>,
    mut nearest: ResMut<Nearest>,
    hero: Query<(
        &Transform,
        &Body,
        Has<crate::knock_down::KnockHeld>,
        Has<crate::fight::Downed>,
        Option<&crate::riding::Seat>,
    )>,
    busy: Query<(), (With<Body>, Busy)>,
    creatures: Query<(Entity, &Transform, &crate::ai::Mind), Without<Dies>>,
) {
    let nearest = &mut *nearest;
    let hero = hero.iter().next();
    // Knocked back or lying knocked down, the hero is held (`+0x200` bit `0x40000`).
    let held = hero.is_some_and(|(_, _, knocked, downed, _)| knocked || downed);
    let look = nearest.look.looks(tick.seconds.unwrap_or_default(), held);
    nearest.looked = look.is_some();
    nearest.looked_held = look == Some(true);
    let (Some((hero, body, _, _, seat)), true) = (hero, nearest.looked) else {
        return;
    };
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
        .filter(|(_, _, mind)| mind.hostile() || mind.turned)
        .filter(|(_, t, _)| {
            let (x, y) = sector(t.translation);
            (x - sx).abs() <= 1.0 && (y - sy).abs() <= 1.0
        })
        .map(|(entity, t, _)| ((t.translation - hero.translation).xz().length(), entity))
        .filter(|&(d, _)| d < minds::RANGE)
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.truncate(LISTED);
    nearest.found = !found.is_empty();
    if let Some(&(distance, _)) = found.first() {
        nearest.distance = distance;
    }
    nearest.hostiles = found.into_iter().map(|(_, entity)| entity).collect();
}

/// The cells the creatures stand on, taken before the hero and the NPCs move, and the hero's
/// list of hostiles.
pub struct CrowdPlugin;

impl Plugin for CrowdPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Crowd>()
            .init_resource::<Nearest>()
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
}
