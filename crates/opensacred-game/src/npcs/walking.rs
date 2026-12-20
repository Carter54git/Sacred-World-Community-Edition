//! An NPC's walk where a script or its mind sends it ([`Walk`], [`walk`]): along the hero's way, with
//! its walk clip at its creature's walk speed, or its run's where its model has no walk, then its
//! stance ([`stance`]); a creature that stays where it is made ([`Still`]), one carried under its
//! rider ([`Steered`]) and one that a far shot halted ([`Halted`]); docs/decisions/netscript.md,
//! "NPCs sent by scripts walk the hero's way".
//!
//! A walking NPC changes layers as the hero does, onto a building's inside through its entrance and
//! out at an exit (`buildings::Layered`); its first step after a placement is tested as the hero's
//! ([`JustPlaced`]).

use super::*;

/// An NPC walking where a script sent it (`NPC_Goto`, `0x49E210`, which orders the creature to
/// walk there) or where its mind orders it (`ai`, `followers`, `flight`): the point, the level it
/// walks on, and its speed in world units a second, before the game's speed.
#[derive(Component)]
pub struct Walk {
    pub(super) target: Vec3,
    pub(super) level: Level,
    pub(super) speed: f32,
    /// Whether it runs, playing its run clip, and whether it flies (`+0x1F4` bit `0x200000`,
    /// #2250), playing its flight's: aloft no creature stops it, and it passes over the low
    /// cells of the nibble 2 and the closed doors (`0x4F7E10`, `0x4EBCA0`).
    pub(super) runs: bool,
    pub(super) flies: bool,
    /// Whether it stands on a stair it has climbed already or arrived on.
    pub(super) climbed: bool,
    /// Whether it has stepped yet: its walk clip plays from then on.
    pub(super) moved: bool,
    /// How long it still stands where a walk that could not start left it, in seconds of the
    /// game: the walk ends then, so that no behaviour orders it again at every frame.
    pub(super) balked: f32,
    /// How near its target it stops, in world units.
    pub(super) within: f32,
    /// Whether it comes on at the hero in a fight (`ai::pursue`), which follows the hero as it
    /// moves, rather than a flight, a step back or a walk about (#387).
    pub(super) comes_on: bool,
    /// Whether it walks with the AI's state 0 (`0x542B20`) rather than under an order of its own
    /// (a behaviour, a fight, a door, a master): a script's `NPC_Goto` (seen as the action 1 with
    /// the AI's state 0, #977), the idle action's step, a parting or a step aside. One that walks
    /// so does not step aside for the hero (`0x547070`, `ai::aside`).
    pub(super) idle: bool,
    /// The leg it heads for and its course there, found as it set out on the leg and again as it
    /// moves (`paths::Planned`, `0x4F7710`, `0x4F4770`, #2175).
    pub(super) course: Option<paths::Planned<Floored>>,
    /// The level it walks onto, where it is given (`0x4F7710`'s position's floor): a follower's
    /// step off's (#1013); else any its way reaches the target's cell on.
    pub(super) onto: Option<Level>,
    /// Whether it walks backwards, facing away from its way, its clip played backwards: a step
    /// back from the hero or an archer's back-off (`+0x200` bit `0x800`; docs/re/movement.md, "The
    /// walk backwards", #3948). A save keeps it not: a walk loaded walks on facing its way.
    pub(super) backwards: bool,
}

/// A walk as a save keeps it (#3758; the original's creature's moving action, `+0x150` to
/// `+0x1A3`, docs/re/saves.md, "A creature's record"): where it goes, on what level, how, and how
/// near it stops; its course is found anew from where it stands, as its search runs again as it
/// moves (`paths::Planned`).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedWalk {
    pub(super) target: Vec3,
    pub(super) level: Level,
    pub(super) speed: f32,
    pub(super) runs: bool,
    pub(super) flies: bool,
    pub(super) climbed: bool,
    pub(super) moved: bool,
    pub(super) balked: f32,
    pub(super) within: f32,
    pub(super) comes_on: bool,
    pub(super) idle: bool,
    pub(super) onto: Option<Level>,
}

impl MapEntities for SavedWalk {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

impl crate::doings::Saves for Walk {
    type Saved = SavedWalk;

    fn saved(&self, _: &crate::doings::Moment) -> Option<SavedWalk> {
        Some(SavedWalk {
            target: self.target,
            level: self.level,
            speed: self.speed,
            runs: self.runs,
            flies: self.flies,
            climbed: self.climbed,
            moved: self.moved,
            balked: self.balked,
            within: self.within,
            comes_on: self.comes_on,
            idle: self.idle,
            onto: self.onto,
        })
    }

    fn again(saved: SavedWalk, _: &crate::doings::Moment) -> Option<Self> {
        Some(Self {
            target: saved.target,
            level: saved.level,
            speed: saved.speed,
            runs: saved.runs,
            flies: saved.flies,
            climbed: saved.climbed,
            moved: saved.moved,
            balked: saved.balked,
            within: saved.within,
            comes_on: saved.comes_on,
            idle: saved.idle,
            course: None,
            onto: saved.onto,
            backwards: false,
        })
    }
}

/// How long a creature whose walk could not start stands before its walk ends, in seconds.
pub(super) const BALKS: f32 = 1.0;

/// How near the end of a leg short of its target a walker sets out on the next leg, in world
/// units: its last step lands on the leg's point.
pub(super) const AT_LEG: f32 = 1.0;

/// A creature put where it stands rather than stepping there: by a teleport (`sdk_ENGINE_TP`, the
/// scripts' `Teleport`), by `CreateNPC`, or by a move into another building, layer or floor. Its
/// next step is then tested and the mark goes ([`walk`]; the walker's flag `+0x14` `0x40000000`,
/// docs/re/movement.md, "The first step after a placement"). A save keeps it not.
#[derive(Component)]
pub struct JustPlaced;

/// A creature that stays where it is made, the waters' crab and fish (`minds::still`): a walk
/// that anything orders it ends as it starts (`0x4F4770` at `0x4F47DA`, #967).
#[derive(Component)]
pub struct Still;

impl Walk {
    /// Its course found again from where it stands at its next step, where it heads for a leg
    /// short of its target: a queue's walk sets its target again at each tick of the world while
    /// it moves, which its moving action takes for a new one and searches again (`0x59A885`,
    /// `0x4F5EFF`; docs/re/movement.md, "Searching again"), so that the leg moves on with it.
    pub fn steer(&mut self) {
        if self
            .course
            .as_ref()
            .is_some_and(|planned| planned.leg != self.target)
        {
            self.course = None;
        }
    }

    /// A walk to `target` from `level` at `speed`, in world units a second before the game's
    /// speed.
    pub fn to(target: Vec3, level: Level, speed: f32) -> Self {
        Self {
            target,
            level,
            speed,
            runs: false,
            flies: false,
            climbed: false,
            moved: false,
            balked: 0.0,
            within: hero::ARRIVED,
            comes_on: false,
            idle: false,
            course: None,
            onto: None,
            backwards: false,
        }
    }

    /// The walk onto the level `level`, its way to the target's cell on it.
    pub fn onto(self, level: Level) -> Self {
        Self {
            onto: Some(level),
            ..self
        }
    }

    /// The walk, one with the AI's state 0, which does not step aside for the hero.
    pub fn idle(self) -> Self {
        Self { idle: true, ..self }
    }

    /// Whether it walks with the AI's state 0.
    pub fn is_idle(&self) -> bool {
        self.idle
    }

    /// The walk, stopping within `within` of its target.
    pub fn within(self, within: f32) -> Self {
        Self { within, ..self }
    }

    /// Its target.
    pub fn target(&self) -> Vec3 {
        self.target
    }

    /// Whether it runs.
    pub fn runs(&self) -> bool {
        self.runs
    }

    /// The walk, backwards ([`Walk::backwards`]'s field).
    pub fn backwards(self) -> Self {
        Self {
            backwards: true,
            ..self
        }
    }

    /// Whether it walks backwards.
    pub fn is_backwards(&self) -> bool {
        self.backwards
    }

    /// The walk, one that comes on at the hero in a fight (#387, `ai::pursue`).
    pub fn coming_on(self) -> Self {
        Self {
            comes_on: true,
            ..self
        }
    }

    /// Whether it comes on at the hero in a fight.
    pub fn comes_on(&self) -> bool {
        self.comes_on
    }

    /// A run to `target` from `level` at `speed`.
    pub fn run(target: Vec3, level: Level, speed: f32) -> Self {
        Self {
            runs: true,
            ..Self::to(target, level, speed)
        }
    }

    /// A flight to `target` from `level` at `speed`, a flyer's aloft (`minds::Gait::Flies`).
    pub fn fly(target: Vec3, level: Level, speed: f32) -> Self {
        Self {
            runs: true,
            flies: true,
            ..Self::to(target, level, speed)
        }
    }

    /// Whether it flies.
    pub fn flies(&self) -> bool {
        self.flies
    }

    /// The walk flown instead, at `speed`, the walker aloft (`flight::take_wing`).
    pub fn take_wing(&mut self, speed: f32) {
        self.runs = true;
        self.flies = true;
        self.speed = speed;
    }
}

/// Walks each walking NPC toward its target as the hero walks (`hero::run`): round what blocks
/// the way and through the doors, at its walk speed times the game's, facing its way; at the
/// target it stands, its idle clip playing. A target beyond 25 cells along an axis it heads for
/// a leg at a time, its way searched to the cell brought nearer along the line (`paths::leg`,
/// `0x4FABE0`, #425). A target it cannot reach it walks straight toward, up to what blocks it,
/// and stands there; one whose first step is blocked stands a second in its idle before its walk
/// ends (#258). The first step after a placement ([`JustPlaced`]) onto a cell of a building's mass
/// or a wall, a teleport or the stairs ([`Heights::refuses_placed`]) is refused, and its walk ends.
/// A walker in a sector outside the 3 × 3 about the hero (`sectors::active`) stands, its walk
/// ended at once (docs/re/movement.md, "No step in an idle sector"), and one in the 3 × 3 walks
/// drawn or not (docs/decisions/movement.md, "Creatures walk before they are first drawn").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub fn walk(
    mut commands: Commands,
    (time, tick): (Res<Time>, Res<WorldTick>),
    (heights, dungeons): (Res<Heights>, Option<Res<crate::daynight::Dungeons>>),
    // Who stands in the way, and who stays where it is made; the riders' seats and the horses
    // that charge (#2338).
    (crowd, still, seats, tramplers): (
        Res<crowd::Crowd>,
        Query<(), With<Still>>,
        Query<&crate::riding::Seat>,
        Query<(), With<crate::trample::Trampling>>,
    ),
    // The game's speed, and where the hero stands, whose 3 × 3 sectors its walkers step in.
    (speed, bodies, hero): (
        Res<hero::GameSpeed>,
        Query<&Transform, With<hero::Body>>,
        Option<Res<hero::Hero>>,
    ),
    mut walkers: Query<
        (
            Entity,
            &mut Transform,
            &mut Walk,
            &mut buildings::Layered,
            &mut crowd::InTheWay,
            (&Npc, Option<&crate::ai::Mind>, Has<JustPlaced>),
            Has<crate::followers::Follower>,
        ),
        (Without<crate::sectors::OffTimer>, Without<hero::Body>),
    >,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    let point = crate::sectors::hero_point(bodies.iter().map(|at| at.translation), hero.as_deref());
    for (entity, mut transform, mut walk, mut layered, mut way, (npc, mind, marked), follows) in
        &mut walkers
    {
        if still.contains(entity) {
            commands.entity(entity).remove::<Walk>();
            continue;
        }
        if walk.balked > 0.0 {
            walk.balked -= time.delta_secs();
            if walk.balked <= 0.0 {
                commands.entity(entity).remove::<Walk>();
            }
            continue;
        }
        // Held, its moving action takes no step until its timer fires, its walk ordered standing
        // (`0x4F479E`; docs/re/ai.md, "A held creature", #3622); a flyer's flight, a swoop's
        // among them, goes on (**hypothesis**: the swoop flies not by the moving action).
        if mind.is_some_and(|mind| mind.thinks.held()) && !walk.flies() {
            continue;
        }
        // In an idle sector the objects' update takes its model away, and its moving action stops
        // a creature without one at once (`0x44BA12`, `0x4F47BB`, `0x4F731F`; docs/re/movement.md,
        // "No step in an idle sector"); a flyer's flight goes on, as under a hold.
        if !walk.flies()
            && point.is_some_and(|point| !crate::sectors::active(point, transform.translation))
        {
            commands.entity(entity).remove::<Walk>();
            stand(npc, &mut players, speed.0);
            continue;
        }
        let mut here = transform.translation;
        let cell = paths::cell_of(here.x, here.z);
        if walk.level.is_none() && !heights.walkable(cell) {
            walk.level = heights.lifted_onto(cell);
        }
        // Taken in or out by an entrance or an exit, or up or down a stair, it was put there
        // (`0x5FCCB0`), its next step tested, in this frame or a later one.
        let lifted = walk.level;
        walk.level = heights.transition(cell, walk.level);
        let mut placed = marked || walk.level != lifted;
        // Up or down a stair it stepped onto from off the stairs (`0x5FCCB0`).
        if !heights.on_stairs(cell, walk.level) {
            walk.climbed = false;
        }
        if !walk.climbed
            && let Some((to, level)) = heights.climb(cell, walk.level)
        {
            here += iso::ground((to.0 - cell.0) as f32, (to.1 - cell.1) as f32).with_y(0.0);
            if let Some(y) = heights.standing(here.x, here.z, level) {
                here.y = y;
            }
            transform.translation = here;
            walk.level = level;
            walk.climbed = true;
            walk.moved = true;
            placed = true;
        }
        if placed && !marked {
            commands.entity(entity).insert(JustPlaced);
        }
        // In the layer of its level, at the cell it stands on: it stays there once it stands.
        layered.set_if_neq(buildings::Layered::at(&heights, here.x, here.z, walk.level));
        way.level = walk.level;
        let level = walk.level;
        let target = walk.target;
        // The level it walks onto, as it will stand on it: on the ground of an entrance, the
        // building's inside, and on an exit, the ground, which the cell takes it onto as it
        // steps there (`0x5FCCB0`). Sent onto the ground of the chapel's door, the novice had
        // stepped onto it, inside, and gone back out through the exit before it, round at every
        // frame (#1438).
        let onto = walk
            .onto
            .map(|onto| heights.transition(paths::cell_of(target.x, target.z), onto));
        // A cell it may step into: walkable, no object and no other creature in it (`0x4F7E10`:
        // an NPC, of an id above 16, is stopped by any); aloft, any it flies onto, whoever stands
        // in it (`0x4EBCA0`, `0x4F7E10` for `+0x1F4` bit `0x200000`, #2250).
        let flies = walk.flies;
        let dungeon = dungeons.as_deref().is_some_and(|dungeons| {
            dungeons.holds(transform.translation.x, transform.translation.z)
        });
        let open = |cell: (i32, i32), at: Level| {
            if flies {
                heights.flown_onto(cell, at, dungeon)
            } else {
                heights.walkable_on(cell, at)
            }
        };
        // A rider whose horse charges, the effect 24 on it, is stopped by no living creature, as
        // the hero's trampling horse is (`0x4F803E`, `0x4F82AE`, #2338).
        let charging = seats
            .get(entity)
            .ok()
            .and_then(crate::riding::Seat::ridden)
            .is_some_and(|horse| tramplers.contains(horse));
        let passes = flies || charging;
        let free = |cell, at| open(cell, at) && (passes || !crowd.stops(cell, at, entity, false));
        // A wide walker's radius by its type: its line along a lane of its square, its search
        // through cells whose corners within the radius pass too, but those it marked before
        // (`0x4FAA60`, `0x4F9410`, `0x4FB20A`–`0x4FB2CC`; #3359).
        let radius = mind.map_or(0, |mind| ways::radius(mind.creature));
        // Its leg and its course there, found as it sets out on the leg, anew off it (a stair's
        // landing) and at the leg's end short of its target, and again as it moves (#2175). The
        // leg is tested on the target's floor of the building there, else on the ground
        // (`0x4FABE0`'s test `0x4EBCA0` of `0x6354D0`'s floor), as the hero's (`hero::run`,
        // #1344, #2011).
        let floor = heights.floor_number(onto.unwrap_or(level));
        // Its place on its way, at its level and its floor number.
        let start = (level, heights.floor_number(level), false);
        // Searched again, for the point that `old` was searched for, `old` kept where the search
        // finds one alike (`paths::Planned::again`).
        let plan = |here: Vec3, old: Option<paths::Planned<Floored>>| {
            let leg = old.as_ref().map_or_else(
                || {
                    paths::leg(here, target, |cell| {
                        open(cell, heights.on_floor(cell, floor))
                    })
                },
                |old| old.sought,
            );
            let line = old.as_ref().is_none_or(|old| !old.searched());
            let end = paths::cell_of(leg.x, leg.z);
            // The goal's floor of the search over floor numbers, that of the level the leg's end
            // is at, as the hero's (`hero::run`, #2013).
            let goal = heights.floor_number(if leg == target {
                onto.unwrap_or(level)
            } else {
                heights.on_floor(end, floor)
            });
            let marks =
                (radius > 0).then(|| ways::wide_marks(cell, end, radius, |at| free(at, level)));
            let wide = |place: &((i32, i32), Floored)| {
                let (cell, (at, ..)) = *place;
                marks.as_ref().is_none_or(|marks| {
                    marks.contains(&cell)
                        || ways::wide_passes(cell, radius, |other| open(other, at))
                })
            };
            let neighbours = |place| {
                let mut next = heights.floored_neighbours(place, (start.1, goal), open);
                next.retain(|place| wide(place));
                paths::passable(next, end, |cell, (at, ..)| {
                    !passes && crowd.stops(cell, at, entity, false)
                })
            };
            let lane = |cell, at| {
                if radius == 0 {
                    free(cell, at)
                } else {
                    ways::square_passes(cell, radius, |other| free(other, at))
                }
            };
            let found = paths::course(
                here,
                start,
                leg,
                Some(goal),
                line,
                |cell, (at, ..)| lane(cell, at),
                neighbours,
                |(_, floor, _)| floor,
            )
            .map(|course| paths::Planned::new(leg, leg, course, here));
            match old {
                Some(old) => old.again(
                    found,
                    here,
                    start,
                    |cell, (at, ..)| lane(cell, at),
                    neighbours,
                    |(_, floor, _)| floor,
                ),
                None => found,
            }
        };
        let follow = |planned: &mut Option<paths::Planned<Floored>>| {
            planned.as_mut().and_then(|planned| {
                paths::follow(
                    &mut planned.course,
                    here,
                    start,
                    planned.leg,
                    |cell, (at, ..)| free(cell, at),
                    |(_, floor, _)| floor,
                )
            })
        };
        let at_leg = |planned: &Option<paths::Planned<Floored>>| {
            planned.as_ref().is_some_and(|planned| {
                (planned.leg - here).with_y(0.0).length() <= AT_LEG
                    && (planned.leg - target).length() > 0.0
            })
        };
        // Searched again at the world's ticks as it moves, every half second at the longest for
        // the hero's follower, every two and a half for the others (`0x4F4770`, #2175).
        let every = if follows {
            paths::PLAYERS_AGAIN
        } else {
            paths::OTHERS_AGAIN
        };
        if walk.course.is_none() || at_leg(&walk.course) {
            walk.course = plan(here, None);
            // No way to its target: one walking where it was sent heads for the last cell of the
            // line toward it that it may step into on its level, up to 14, which becomes its
            // target on that level (`0x4FB44A`, `+0x158`, `+0x15C`), and stands there. So the
            // start's novice, sent to the chapel's benches on the ground, stops inside its door,
            // where the chapel's mass ends her line (#2481).
            if walk.course.is_none() && walk.idle && !flies {
                let to = paths::cell_of(target.x, target.z);
                let end = ways::no_way_end(cell, to, |c| free(c, level));
                if end != to {
                    let point = paths::centre(end);
                    walk.target = Vec3::new(point.x, here.y, point.y);
                    walk.onto = Some(level);
                    bevy::log::debug!("npcs: {entity} finds no way to {to:?}, heads for {end:?}");
                    continue;
                }
            }
        } else if let (Some(seconds), Some(planned)) = (tick.seconds, walk.course.as_mut())
            && planned.due(paths::cell_of(here.x, here.z), seconds, every)
        {
            walk.course = plan(here, walk.course.take());
        }
        let mut step = follow(&mut walk.course);
        if step.is_none() && walk.course.is_some() {
            walk.course = plan(here, None);
            step = follow(&mut walk.course);
        }
        let (from, toward) = match step {
            Some(paths::Step::Through((next, ..))) => {
                if next != walk.level && !placed {
                    commands.entity(entity).insert(JustPlaced);
                }
                walk.level = next;
                continue;
            }
            Some(paths::Step::Toward(from, point)) => (from, point),
            // Its way's next step no longer clear: it stands, as at a creature in its way.
            Some(paths::Step::Blocked) => (here.xz(), here),
            None => (here.xz(), target),
        };
        let to = (toward - here).with_y(0.0);
        let distance = to.length();
        let left = (target - here).with_y(0.0).length();
        let mut position =
            paths::advance(from, toward, here, walk.speed * speed.0 * time.delta_secs());
        let into = paths::cell_of(position.x, position.z);
        // A step it may not take ends its walk, as quest 1's novice stopped at the hero put in
        // her way and stood there (seen in the original, #227's check 1).
        let blocked = into != cell && !free(into, walk.level) && open(cell, walk.level);
        // Within its target's reach, on the level it walks onto unless its way found none.
        let there = left <= walk.within
            && (onto.is_none_or(|onto| onto == walk.level) || walk.course.is_none());
        let stands = there || blocked || distance <= f32::EPSILON;
        // Its first step after a placement takes the mark, and onto such a cell is refused and
        // ends its walk (`0x593DA9`, `0x593DC9`, `0x54E6D0(1, 0)`); a step the closed cell
        // refused leaves the mark to the next, and so does a frame of no time, which steps not.
        let first = placed && !stands && position.xz() != here.xz();
        if first {
            commands.entity(entity).remove::<JustPlaced>();
        }
        let refused = first && heights.refuses_placed(into, walk.level);
        if stands || refused {
            // There, or as near as it gets: it stands; held from its first step, a while.
            if walk.moved || there || refused {
                commands.entity(entity).remove::<Walk>();
            } else {
                walk.balked = BALKS;
            }
            // A flyer comes down in its flight's clip (`flight`, `stance`).
            if !flies {
                stand(npc, &mut players, speed.0);
            }
            continue;
        }
        // On its level's heights: a bridge's deck, a building's floor.
        if let Some(y) = heights.standing(position.x, position.z, walk.level) {
            position.y = y;
        }
        transform.translation = position;
        // Backwards, it faces away from its way (`0x5958DE`–`0x5958F4`).
        transform.rotation = hero::facing(if walk.backwards { -to } else { to });
        walk.moved = true;
    }
}

/// Puts `npc` in its idle clip at the game's speed `speed`, blending over [`BLEND`], as its walk
/// ends.
fn stand(
    npc: &Npc,
    players: &mut Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    speed: f32,
) {
    if let Some(clips) = &npc.graph
        && let Some((mut player, mut transitions)) =
            npc.player.and_then(|p| players.get_mut(p).ok())
    {
        transitions
            .play(&mut player, clips.idle, BLEND)
            .repeat()
            .set_speed(speed);
    }
}

/// A creature carried where another goes, a horse under its rider (`riding`, #2299): its walk
/// or its run playing (`Some(true)` the run), or standing.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Steered(pub Option<bool>);

/// An NPC whose walk a far shot stopped (`hit_clips`), which stands blending over
/// [`HALT_BLEND`].
#[derive(Component)]
pub(crate) struct Halted;

/// How long a standing creature's clip blends into the next (`0x593320`), its gaits' too
/// (docs/decisions/motions.md, "Gaits' and stances' clips blended over 0.15 s").
pub(super) const BLEND: Duration = Duration::from_millis(150);
/// How long the standing clip blends in where a far shot stops a walk, the blend that the stop
/// asks of `0x593320` (`0x5358E0`–`0x53594E`).
pub(super) const HALT_BLEND: Duration = Duration::from_millis(200);

/// The speed of a put back body's dying clip, which it runs through in a frame (#2457): a frame of
/// 1/60 s runs 16 s of it, more than any dying clip lasts.
pub(super) const FALLEN_SPEED: f32 = 1000.0;
/// How near the hero's nearest hostile puts the standing creatures in their fight stance, in
/// world units (`0x546A7E`).
pub(super) const STANCE_WITHIN: f32 = 550.0;

/// Puts each walking NPC in its walk or run clip, and each standing NPC whose model has a fight
/// stance into it while the hero's nearest hostile is within 550 units, wherever the NPC stands,
/// and back into its idle otherwise, blending over 0.15 s (`0x5467A0`, which a standing creature
/// asks at every update, `0x544890`; docs/re/motions.md, "The fight stance"), over 0.2 s where a
/// far shot stopped its walk ([`Halted`]). One knocked back keeps a standing clip in play, its
/// standing action refused while it is held (`0x5448CA`), and takes it at once, with no blend,
/// where its stop ended another (`crate::making::stop`, `0x54E778`). A standing one that talks ([`Talks`]) or plays its
/// instrument ([`Plays`]) plays that clip first, a flyer aloft its flight's, and a horse under its
/// rider its walk or its run as [`Steered`] tells.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub fn stance(
    mut commands: Commands,
    nearest: Res<crowd::Nearest>,
    npcs: Query<
        (
            Entity,
            &Npc,
            Option<&Walk>,
            Has<Talks>,
            Option<&Plays>,
            (
                Has<crate::flight::Aloft>,
                Option<&Steered>,
                Has<Halted>,
                Has<crate::making::Knocked>,
            ),
        ),
        (Without<Strikes>, Without<Dies>, Without<ScriptClip>),
    >,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    speed: Res<hero::GameSpeed>,
) {
    let fight = nearest.distance < STANCE_WITHIN;
    for (entity, npc, walk, talks, plays, (aloft, steered, halted, knocked)) in &npcs {
        if halted {
            commands.entity(entity).remove::<Halted>();
        }
        let (Some(clips), Some(player)) = (&npc.graph, npc.player) else {
            continue;
        };
        let Ok((mut player, mut transitions)) = players.get_mut(player) else {
            continue;
        };
        // A standing NPC that talks plays its talk once, then stands as before.
        if talks {
            match (walk, clips.talk) {
                (None, Some(talk)) if transitions.get_main_animation() != Some(talk) => {
                    transitions
                        .play(&mut player, talk, BLEND)
                        .set_speed(speed.0);
                    continue;
                }
                (None, Some(talk)) if !player.animation(talk).is_some_and(|a| a.is_finished()) => {
                    continue;
                }
                _ => {
                    commands.entity(entity).remove::<Talks>();
                }
            }
        }
        // A standing juggler plays its instrument's clip, once or on and on.
        if let Some(plays) = plays {
            let slot = npc.instrument.map_or(FUN, |i| INSTRUMENTS[i].1);
            let node = usize::from(slot - FUN);
            match (walk, clips.fun.get(node).copied().flatten()) {
                (None, Some(fun)) if transitions.get_main_animation() != Some(fun) => {
                    let active = transitions.play(&mut player, fun, BLEND);
                    if plays.on {
                        active.repeat();
                    }
                    active.set_speed(speed.0);
                    continue;
                }
                (None, Some(fun))
                    if plays.on || !player.animation(fun).is_some_and(|a| a.is_finished()) =>
                {
                    continue;
                }
                _ => {
                    commands.entity(entity).remove::<Plays>();
                }
            }
        }
        // A walking NPC walks; a standing one stands, in its stance where it fights; a flyer
        // aloft comes down in its flight's clip (`0x598F44`).
        // A horse carried under its rider walks or runs as the rider does (`riding`, #2299).
        let moving = match steered.map(|steered| steered.0) {
            Some(Some(true)) => clips.run.or(clips.walk),
            Some(Some(false)) => clips.walk,
            Some(None) => None,
            None => walk.and_then(|walk| clips.moving(walk)),
        };
        let flying = clips.fly.filter(|_| aloft);
        let wanted = match (moving, flying, fight, clips.stance) {
            (Some(moving), ..) => moving,
            (None, Some(fly), ..) => fly,
            (None, None, true, Some(stance)) => stance,
            _ => clips.idle,
        };
        // Backwards, its walk's clip plays backwards (`0x59579D`–`0x5958DC`, #3948).
        let reversed = moving.is_some() && walk.is_some_and(Walk::is_backwards);
        let playing = transitions.get_main_animation().filter(|&main| {
            clips.same(main, wanted)
                && player
                    .animation(main)
                    .is_none_or(|active| (active.speed() < 0.0) == reversed)
        });
        if playing.is_none() {
            let standing = transitions.get_main_animation().is_some_and(|main| {
                clips.same(main, clips.idle)
                    || clips.stance.is_some_and(|stance| clips.same(main, stance))
            });
            if knocked && standing {
                continue;
            }
            let rate = if moving.is_some() { npc.pace } else { 1.0 };
            let rate = if reversed { -rate } else { rate };
            let blend = if knocked {
                Duration::ZERO
            } else if halted {
                HALT_BLEND
            } else {
                BLEND
            };
            transitions
                .play(&mut player, wanted, blend)
                .repeat()
                .set_speed(speed.0 * rate);
        }
    }
}

/// How a scripts' clip blends in and back to standing (`0x544B6A`, `0x544F06`, `0x545204`).
pub(super) const CLIP_IN: Duration = Duration::from_millis(250);
pub(super) const DEFENDING_BACK: f32 = 0.2;
