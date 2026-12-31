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
    /// Whether [`Self::steer`] cleared a searched course (`>= 3` cells) so the next leg search
    /// forces window search (`0x4FABE0` last argument 1) instead of retrying a straight line. A
    /// save keeps it not.
    pub(super) steered_searched: bool,
    /// The level it walks onto, where it is given (`0x4F7710`'s position's floor): a follower's
    /// step off's (#1013); else any its way reaches the target's cell on.
    pub(super) onto: Option<Level>,
    /// Whether it walks backwards, facing away from its way, its clip played backwards: a step
    /// back from the hero or an archer's back-off (`+0x200` bit `0x800`; docs/re/movement.md, "The
    /// walk backwards"). A save drops it (docs/decisions/movement.md, "Loads drop backwards gait
    /// and NPC placement marks").
    pub(super) backwards: bool,
    /// Whether it steps off from its partner, the walk's mode 3 (`+0x164`), which its moving
    /// action does not re-aim at the partner (`ai::reaim`; docs/re/ai.md, "Partners").
    pub(super) steps_off: bool,
    /// Whether the moving action ran a new search for its way since the partner system last read
    /// it (`0x4F6073`–`0x4F61D9`; docs/re/ai.md, "Partners", "The gait"). A save keeps it not.
    pub(super) searched: bool,
    /// The live target entity whose distance ends the walk (`+0x17E`, mode 15 in `0x5987E8`–
    /// `0x598915` for melee come-on and mirrored step-back, and a follower's master `+0x251`):
    /// forward stops nearer than `within` (requiring `onto == level` when `onto` is set),
    /// backwards stops farther than `within`. A save keeps it not.
    pub(super) tracks: Option<Entity>,
}

/// A walk as a save keeps it (the original's creature's moving action, `+0x150` to `+0x1A3`,
/// docs/re/saves.md, "A creature's record"): where it goes, on what level, how, and how near it
/// stops; its course is found anew from where it stands (docs/decisions/movement.md, "Way found
/// anew at a load", "Loads drop backwards gait and NPC placement marks", "Loaded NPC walks drop
/// live-target tracking and search flags").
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
    #[serde(default)]
    pub(super) steps_off: bool,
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
            steps_off: self.steps_off,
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
            steered_searched: false,
            onto: saved.onto,
            backwards: false,
            steps_off: saved.steps_off,
            searched: false,
            tracks: None,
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
/// docs/re/movement.md, "The first step after a placement"). A save drops it
/// (docs/decisions/movement.md, "Loads drop backwards gait and NPC placement marks").
#[derive(Component)]
pub struct JustPlaced;

/// A creature that stays where it is made (`minds::STILL_CATEGORY`, `0x20`, e.g. the waters'
/// crab and fish): a walk that anything orders it ends as it starts (`0x4F4770` at `0x4F47DA`,
/// #967).
#[derive(Component)]
pub struct Still;

impl Walk {
    /// Its course found again from where it stands at its next step, where it heads for a leg
    /// short of its target: a queue's walk sets its target again at each tick of the world while
    /// it moves, which its moving action takes for a new one and searches again (`0x59A885`,
    /// `0x4F5EFF`; docs/re/movement.md, "Searching again"), so that the leg moves on with it.
    /// Preserves [`paths::Planned::searched`] so a 3+-cell course keeps forcing window search
    /// (`0x4FABE0` last argument 1).
    pub fn steer(&mut self) {
        if let Some(planned) = self.course.as_ref()
            && planned.leg != self.target
        {
            self.steered_searched |= planned.searched();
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
            steered_searched: false,
            onto: None,
            backwards: false,
            steps_off: false,
            searched: false,
            tracks: None,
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

    /// Its stop distance in world units (`+0x176`).
    pub fn within_distance(&self) -> f32 {
        self.within
    }

    /// The walk, measuring its stop distance against the live position of `target` (`+0x17E`,
    /// mode 15, `0x5987E8`–`0x598915`; or a follower's master `+0x251`).
    pub fn tracking(self, target: Entity) -> Self {
        Self {
            tracks: Some(target),
            ..self
        }
    }

    /// The live target entity whose distance ends this walk, if any.
    pub fn tracks(&self) -> Option<Entity> {
        self.tracks
    }

    /// Its target.
    pub fn target(&self) -> Vec3 {
        self.target
    }

    /// Its way's next point, point 1 after the place it searched from (`0x4DAB44`), or its target
    /// where its course is straight or not yet planned.
    pub fn next_point(&self) -> Vec3 {
        self.course
            .as_ref()
            .map_or(self.target, paths::Planned::next_point)
    }

    /// Sets a planned course on this walk (test helper).
    #[cfg(test)]
    pub(crate) fn with_course(self, course: paths::Planned<Floored>) -> Self {
        Self {
            course: Some(course),
            ..self
        }
    }

    /// Its level.
    pub(crate) fn level(&self) -> Level {
        self.level
    }

    /// The level it walks onto.
    pub(crate) fn onto_level(&self) -> Option<Level> {
        self.onto
    }

    /// Its target stop distance (`+0x176`).
    pub(crate) fn stop_within(&self) -> f32 {
        self.within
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

    /// The walk, a step-off from its partner ([`Walk::steps_off`]'s field).
    pub fn stepping_off(self) -> Self {
        Self {
            steps_off: true,
            ..self
        }
    }

    /// Whether it steps off from its partner.
    pub fn steps_off(&self) -> bool {
        self.steps_off
    }

    /// The walk re-aimed at `target` on `onto`, to stop within `within` of it, its course found
    /// again (`0x4F4F09`, [`Walk::steer`]).
    pub fn aim(&mut self, target: Vec3, onto: Level, within: f32) {
        let onto_changed = self.onto != Some(onto);
        let target_changed = (self.target - target).xz().length_squared() > f32::EPSILON;
        self.target = target;
        self.onto = Some(onto);
        self.within = within;
        if onto_changed {
            self.course = None;
            self.steered_searched = false;
        } else if target_changed {
            self.steer();
        }
    }

    /// Sets the walk's gait and speed (`0x4F6073`–`0x4F61D9`; docs/re/ai.md, "Partners", "The
    /// gait").
    pub fn set_gait(&mut self, runs: bool, speed: f32) {
        self.runs = runs;
        self.speed = speed;
    }

    /// Takes and clears whether the walk ran a new search (`0x4F6073`–`0x4F61D9`).
    pub fn take_searched(&mut self) -> bool {
        std::mem::take(&mut self.searched)
    }

    /// Marks the walk as having just run a new search (test helper).
    #[cfg(test)]
    pub(crate) fn mark_searched(&mut self) {
        self.searched = true;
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
/// a leg at a time, chaining legs to the target (`paths::leg`; docs/decisions/movement.md, "Walks
/// beyond 25 cells chain their legs"). A target it cannot reach it walks straight toward, up to
/// what blocks it, and stands there; one whose first step is blocked stands a second in its idle
/// before its walk ends (docs/decisions/movement.md, "Walk ends at any step into a closed cell"). The first step after a placement ([`JustPlaced`]) onto a cell of a building's mass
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
    (heights, dungeons, owned_horse): (
        Res<Heights>,
        Option<Res<crate::daynight::Dungeons>>,
        Option<Res<crate::riding::Owned>>,
    ),
    // Who stands in the way, and who stays where it is made; the riders' seats and the horses
    // that charge (#2338).
    (crowd, still, seats, tramplers): (
        Res<crowd::Crowd>,
        Query<(), With<Still>>,
        Query<&crate::riding::Seat>,
        Query<(), With<crate::trample::Trampling>>,
    ),
    // The game's speed, where the hero stands (whose 3 × 3 sectors its walkers step in), the
    // PRNG for the ±50 order-search retry jitter (`0x4F562E`), and clip motion factors.
    (speed, hero, mut retry_rng, graphs, factors): (
        Res<hero::GameSpeed>,
        Option<Res<hero::Hero>>,
        bevy::prelude::Local<Option<opensacred_rules::spawning::Rng>>,
        Option<Res<Assets<AnimationGraph>>>,
        Option<Res<crate::motions::Factors>>,
    ),
    mut transforms: bevy::ecs::system::ParamSet<(
        Query<
            (
                Entity,
                &mut Transform,
                &mut Walk,
                &mut buildings::Layered,
                &mut crowd::InTheWay,
                (
                    &Npc,
                    Option<&mut crate::ai::Mind>,
                    Has<JustPlaced>,
                    Has<crate::riding::Horse>,
                ),
                Option<&crate::followers::Follower>,
            ),
            (Without<crate::sectors::OffTimer>, Without<hero::Body>),
        >,
        Query<(Entity, &Transform), With<hero::Body>>,
        Query<&Transform>,
    )>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    let retry_rng = retry_rng.get_or_insert_with(|| crate::seed::dice(0x6161));
    let point = {
        let heroes = transforms.p1();
        crate::sectors::hero_point(heroes.iter().map(|(_, at)| at.translation), hero.as_deref())
    };
    let hero_ids: HashSet<Entity> = transforms.p1().iter().map(|(entity, _)| entity).collect();
    let tracked_ids: Vec<Entity> = transforms
        .p0()
        .iter()
        .filter_map(|(_, _, walk, ..)| walk.tracks)
        .collect();
    let tracked: HashMap<Entity, Vec3> = if tracked_ids.is_empty() {
        HashMap::new()
    } else {
        let all = transforms.p2();
        tracked_ids
            .into_iter()
            .filter_map(|e| all.get(e).ok().map(|at| (e, at.translation)))
            .collect()
    };
    for (
        entity,
        mut transform,
        mut walk,
        mut layered,
        mut way,
        (npc, mut mind, marked, horse),
        follower,
    ) in &mut transforms.p0()
    {
        let hero_follower = follower.is_some_and(|f| hero_ids.contains(&f.master));
        let owned = owned_horse.as_deref().and_then(|owned| owned.0) == Some(entity);
        let is_horse = horse || mind.as_deref().is_some_and(|mind| mind.class == 4);
        let ridden = seats.get(entity).ok().and_then(crate::riding::Seat::ridden);
        let mounted = ridden.is_some();
        let flags = mind.as_deref().map_or(0, |mind| mind.flags);
        let barred_from_stairs = ways::barred_from_stairs(is_horse, mounted, flags);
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
        if mind.as_deref().is_some_and(|mind| mind.thinks.held()) && !walk.flies() {
            continue;
        }
        // In an idle sector the objects' update takes its model away, and its moving action stops
        // a creature without one at once, resetting its AI state to 0 (`0x44BA12`, `0x4F47BB`,
        // `0x4F731F`, `0x54E6D0(1, 0)`; docs/re/movement.md, "No step in an idle sector").
        if point.is_some_and(|point| !crate::sectors::active(point, transform.translation)) {
            commands.entity(entity).remove::<Walk>();
            if let Some(mind) = mind.as_deref_mut() {
                mind.stop();
            }
            stand(
                npc,
                &mut players,
                speed.0,
                graphs.as_deref(),
                factors.as_deref(),
            );
            continue;
        }
        let mut here = transform.translation;
        let cell = paths::cell_of(here.x, here.z);
        if heights.loaded(cell) {
            walk.level = heights.flown_level(cell, walk.level);
        }
        // Taken in or out by an entrance or an exit, or up or down a stair, it was put there
        // (`0x5FCCB0`), its next step tested, in this frame or a later one; horses and mounted
        // creatures never transition between floors (`0x5FCCB0`; docs/re/horses.md, "The cells
        // and the buildings").
        let mut placed = marked;
        if !(is_horse || mounted) {
            let lifted = walk.level;
            walk.level = heights.transition(cell, walk.level);
            placed |= walk.level != lifted;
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
        }
        if placed && !marked {
            commands.entity(entity).insert(JustPlaced);
        }
        // In the layer of its level, at the cell it stands on: it stays there once it stands.
        layered.set_if_neq(buildings::Layered::at(&heights, here.x, here.z, walk.level));
        way.level = walk.level;
        let level = walk.level;
        let mut target = walk.target;
        // The level it walks onto, as it will stand on it: on the ground of an entrance, the
        // building's inside, and on an exit, the ground, which the cell takes it onto as it
        // steps there (`0x5FCCB0`); horses and mounted creatures never transition floors. Sent
        // onto the ground of the chapel's door, the novice had stepped onto it, inside, and gone
        // back out through the exit before it, round at every frame (#1438).
        let target_cell = paths::cell_of(target.x, target.z);
        let mut onto = walk.onto.map(|onto| {
            if is_horse || mounted {
                return onto;
            }
            let at = heights.transition(target_cell, onto);
            if heights.floor(at).is_some() {
                heights.on_floor(target_cell, heights.floor_number(at))
            } else {
                at
            }
        });
        // A cell it may step into: walkable, no object and no other creature in it (`0x4F7E10`:
        // an NPC, of an id above 16, is stopped by any); aloft, any it flies onto, whoever stands
        // in it (`0x4EBCA0`, `0x4F7E10` for `+0x1F4` bit `0x200000`, #2250).
        let flies = walk.flies;
        let dungeon = dungeons.as_deref().is_some_and(|dungeons| {
            dungeons.holds(transform.translation.x, transform.translation.z)
        });
        let cell_passable = |cell: (i32, i32), at: Level| {
            if flies {
                heights.flown_onto(cell, at, dungeon)
            } else {
                heights.walkable_on(cell, at)
            }
        };
        // `0x4F7E10` refuses teleport (3) and stair (5–8) cells to NPC horses, mounted NPCs, and
        // creatures with `+0x1F4 & 0xF0` (docs/re/movement.md, "The objects in the way").
        let open = |cell: (i32, i32), at: Level| {
            cell_passable(cell, at)
                && !(!flies && barred_from_stairs && heights.barred_to_riders(cell, at))
        };
        // `0x4F7710`: stops a non-follower townsperson (`+0x1F4 & 0x408`) ordered beyond 1,300
        // (`0x54E6D0(1, 0)`; docs/re/movement.md, "Searching again (`0x4F4770`)").
        if walk.course.is_none()
            && ways::townsperson_order_too_far(flags, hero_follower, (target - here).xz().length())
        {
            commands.entity(entity).remove::<Walk>();
            if let Some(mind) = mind.as_deref_mut() {
                mind.stop();
            }
            if !flies {
                stand(
                    npc,
                    &mut players,
                    speed.0,
                    graphs.as_deref(),
                    factors.as_deref(),
                );
            }
            continue;
        }
        // A rider whose horse charges, the effect 24 on it, is stopped by no living creature, as
        // the hero's trampling horse is (`0x4F803E`, `0x4F82AE`, #2338).
        let charging = ridden.is_some_and(|horse| tramplers.contains(horse));
        let passes = flies || charging;
        let free = |cell, at| open(cell, at) && (passes || !crowd.stops(cell, at, entity, false));
        // A wide walker's radius by its type: its line along a lane of its square, its search
        // through cells whose corners within the radius pass too, but those it marked before
        // (`0x4FAA60`, `0x4F9410`, `0x4FB20A`–`0x4FB2CC`; #3359).
        let radius = mind
            .as_deref()
            .map_or(0, |mind| ways::radius(mind.creature));
        // Its leg and its course there, found as it sets out on the leg, anew off it (a stair's
        // landing) and at the leg's end short of its target, and again as it moves (#2175). The
        // leg is tested on the target's floor of the building there, else on the ground
        // (`0x4FABE0`'s test `0x4EBCA0` of `0x6354D0`'s floor), as the hero's (`hero::run`,
        // #1344, #2011).
        let floor = heights.floor_number(onto.unwrap_or(level));
        // Its place on its way, at its level and its floor number.
        let start = (level, heights.floor_number(level), false);
        let tracks = walk.tracks;
        // Searched again, for the point that `old` was searched for, `old` kept where the search
        // finds one alike (`paths::Planned::again`). `spared` is the target id held in `+0x259`
        // during the search (`0x4F7E10`): the tracked target on an initial melee order (`0x4E20A9`,
        // `0x4E1F14`) and a follower's master on orders and re-searches (`0x4F4999`–`0x4F60D0`),
        // cleared to `None` on moving melee re-searches (`0x4F6090`–`0x4F609B`) and the AI-2/4
        // same-frame retry (`0x4F53A9`–`0x4F5408`).
        let plan = |here: Vec3,
                    target: Vec3,
                    old: Option<paths::Planned<Floored>>,
                    force_window: bool,
                    check_start: bool,
                    spared: Option<Entity>| {
            let from_cell = paths::cell_of(here.x, here.z);
            let target_cell = paths::cell_of(target.x, target.z);
            if !ways::in_world(from_cell) || !ways::in_world(target_cell) {
                return None;
            }
            if check_start && !hero_follower && !owned && !cell_passable(from_cell, level) {
                return None;
            }
            if ways::townsperson_order_too_far(flags, hero_follower, (target - here).xz().length())
            {
                return None;
            }
            let leg = old.as_ref().map_or_else(
                || {
                    paths::leg(here, target, |cell| {
                        open(cell, heights.on_floor(cell, floor))
                    })
                },
                |old| old.sought,
            );
            let line = !force_window && old.as_ref().is_none_or(|old| !old.searched());
            let end = paths::cell_of(leg.x, leg.z);
            // The goal's floor of the search over floor numbers, that of the level the leg's end
            // is at, as the hero's (`hero::run`; docs/decisions/movement.md, "The search's goal on
            // the ground").
            let end_level = heights.on_floor(end, floor);
            let goal = heights.floor_number(end_level);
            let start_floor = start.1;
            let stops_for_search = |c, at| {
                !passes
                    && match spared {
                        Some(spared) => crowd.stops_but(c, at, (entity, false), spared),
                        None => crowd.stops(c, at, entity, false),
                    }
            };
            let search_free = |c, at| open(c, at) && !stops_for_search(c, at);
            // `0x4F8560`: an NPC ordered to a closed cell paths beside it (`Goal::Around`), or
            // stops in place when already adjacent on the same floor (`Goal::Beside`), marking the
            // target cell (`Goal::Cell`) or its walkable neighbours (`Goal::Around`) passable so
            // `0x4F9410` skips its wide corner check there (`ways::goal_bypasses_wide`).
            let goal_kind = paths::goal(cell, end, start_floor == goal, |c| {
                search_free(c, end_level)
            });
            let marks = (radius > 0).then(|| {
                ways::wide_marks(
                    cell,
                    end,
                    radius,
                    line && start_floor == goal,
                    |at| search_free(at, heights.on_floor(at, start_floor)),
                    |at| heights.floor_change(at, start_floor).is_some(),
                )
            });
            let wide = |place: &((i32, i32), Floored)| {
                let (cell, (_, place_floor, _)) = *place;
                marks.as_ref().is_none_or(|marks| {
                    marks.contains(&cell)
                        || (place_floor == goal && ways::goal_bypasses_wide(goal_kind, cell))
                        || ways::wide_passes(cell, radius, |other| {
                            search_free(other, heights.on_floor(other, place_floor))
                        })
                })
            };
            let neighbours = |place| {
                // `0x4F9410` keeps away-from-target floor changes open for wide walkers; fire-spiral
                // cost 200, Ring of Frost scaling and `0xAD2510`/`0xAD2530` zone avoidance are
                // omitted (docs/decisions/movement.md, "Way searched by the fewest steps").
                let mut next = if radius > 0 {
                    heights.floored_neighbours_wide(place, (start.1, goal), open)
                } else {
                    heights.floored_neighbours(place, (start.1, goal), open)
                };
                next.retain(|place| {
                    let (cell, (at, ..)) = *place;
                    wide(place) && !stops_for_search(cell, at)
                });
                next
            };
            let lane = |cell, (at, place_floor, _): Floored| {
                if radius == 0 {
                    search_free(cell, at)
                } else {
                    ways::square_passes(cell, radius, |other| {
                        search_free(other, heights.on_floor(other, place_floor))
                    })
                }
            };
            let found = match goal_kind {
                paths::Goal::Cell(_) => paths::course(
                    here,
                    start,
                    leg,
                    Some(goal),
                    line,
                    lane,
                    neighbours,
                    |(_, floor, _)| floor,
                )
                .map(|course| paths::Planned::new(leg, leg, course, here)),
                paths::Goal::Around(_) => paths::course_beside(
                    here,
                    start,
                    leg,
                    Some(goal),
                    neighbours,
                    |(_, floor, _)| floor,
                )
                .map(|(beside, course)| paths::Planned::new(leg, beside, course, here)),
                paths::Goal::Beside => Some(paths::Planned::new(
                    leg,
                    here,
                    paths::Course::Way(vec![(cell, start)], None),
                    here,
                )),
            };
            match old {
                Some(old) => old.again(found, here, start, lane, neighbours, |(_, floor, _)| floor),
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
        let at_leg = |planned: &Option<paths::Planned<Floored>>, target: Vec3| {
            planned.as_ref().is_some_and(|planned| {
                !planned.fallback
                    && (planned.leg - here).with_y(0.0).length() <= AT_LEG
                    && (planned.sought - target).length() > 0.0
            })
        };
        // No way to its target: a non-flying walker heads for the last cell of the narrow
        // (`radius = 0`) line toward `target` on its floor byte (`start.1`), up to 14 cells, and
        // searches narrowly (`0x4F8AF0` at `0x4FB698`, `0x4FB44A`). Non-fighting walks (`!fighting`)
        // write that cell back as their target and onto level (`0x4FB710`–`0x4FB741`); melee/AI-4
        // fights keep `walk.target` intact. When even that yields no way, `Course::Unreachable`
        // prevents repeating 64×64 BFS on every frame.
        let fighting = walk.comes_on || mind.as_deref().is_some_and(|mind| mind.fighting());
        let no_way_fallback = |here: Vec3,
                               walk: &mut Walk,
                               target: &mut Vec3,
                               onto: &mut Option<Level>|
         -> paths::Planned<Floored> {
            if flies {
                return paths::Planned::unreachable(*target, here);
            }
            let to = paths::cell_of(target.x, target.z);
            let end = ways::no_way_end(cell, to, |c| free(c, heights.on_floor(c, start.1)));
            // `0x4F8AF0` / `0x4F9F20` returns a fallback way only for more than one step
            // (`end != cell`): stopping on the walker's own cell leaves `walk.target` intact and
            // caches `Course::Unreachable` instead of ending the walk immediately (#6194).
            if end == cell {
                return paths::Planned::unreachable(*target, here);
            }
            let end_level = heights.on_floor(end, start.1);
            let fallback_goal = heights.floor_number(end_level);
            let point = paths::centre(end);
            let point = Vec3::new(point.x, here.y, point.y);
            let narrow_neighbours = |place| {
                let next = heights.floored_neighbours(place, (start.1, fallback_goal), open);
                paths::passable(next, end, |c, (at, ..)| {
                    !passes && crowd.stops(c, at, entity, false)
                })
            };
            let narrow = paths::course(
                here,
                start,
                point,
                Some(fallback_goal),
                true,
                |c, (at, ..)| free(c, at),
                narrow_neighbours,
                |(_, floor, _)| floor,
            );
            let Some(course) = narrow else {
                return paths::Planned::unreachable(*target, here);
            };
            bevy::log::debug!("npcs: {entity} finds no way to {to:?}, heads narrowly for {end:?}");
            if !fighting {
                walk.target = point;
                walk.onto = Some(end_level);
                *target = point;
                *onto = Some(end_level);
            }
            paths::Planned::fallback(point, point, course, here)
        };
        // Searched again at the world's ticks as it moves, every half second at the longest for
        // the hero's follower, every two and a half for the others (`0x4F4770`;
        // docs/decisions/movement.md, "Walking the way by straight lines", "Walks beyond 25 cells
        // chain their legs").
        let every = if hero_follower {
            paths::PLAYERS_AGAIN
        } else {
            paths::OTHERS_AGAIN
        };
        let research = at_leg(&walk.course, target);
        let unwalkable_start = !hero_follower && !owned && !cell_passable(cell, level);
        let research_spared = hero_follower.then_some(tracks).flatten();
        if walk.course.is_none() || research {
            let force_window = std::mem::take(&mut walk.steered_searched);
            if research || walk.moved {
                walk.searched = true;
            }
            // `0x4F7750`–`0x4F77E1`: only an initial order (`+0x152 == 0`, `!research`) enforces
            // the own-cell `0x4EBCA0` check; leg re-searches (`+0x152 == 1`) and the AI-2/4
            // same-frame retry (`0x4F53A9`–`0x4F5408`, `+0x152 == 2`) bypass it.
            let initial_spared = if research { research_spared } else { tracks };
            let mut found = plan(here, target, None, force_window, !research, initial_spared);
            // `0x4F53A9`–`0x4F5408`: on initial order search failure in AI states 2 and 4
            // (`!walk.idle`, neither opening a door nor fighting at range), retry once in the
            // same frame with `+0x152 = 2` (bypassing `0x4F7750`) and `+0x259 = 0` (`None`). An
            // unwalkable-start refusal retries the original target (`0x4F4F9C`); a walkable-start
            // failure shifts the target by `rand() % 101 - 50` along each axis.
            let retry_eligible = !research
                && !walk.idle
                && mind
                    .as_deref()
                    .is_none_or(|m| !m.is_opening_door() && (!m.fighting() || !m.thinks.ranged));
            if found.is_none() && retry_eligible {
                if unwalkable_start {
                    found = plan(here, target, None, force_window, false, None);
                } else {
                    let (dx, dz) =
                        ways::order_retry_offset(retry_rng.below(101), retry_rng.below(101));
                    let jittered = Vec3::new(target.x + dx, target.y, target.z + dz);
                    if let Some(retried) = plan(here, jittered, None, force_window, false, None) {
                        walk.target = jittered;
                        target = jittered;
                        found = Some(retried);
                    }
                }
            }
            if !research && unwalkable_start && found.is_none() {
                // Non-AI-2/4 refusal (`0x4F53B2` to `0x4F56F0`) or boxed-in AI-2/4 double
                // failure (`0x4F562E`): end the walk without stepping.
                commands.entity(entity).remove::<Walk>();
                if !flies {
                    stand(
                        npc,
                        &mut players,
                        speed.0,
                        graphs.as_deref(),
                        factors.as_deref(),
                    );
                }
                continue;
            }
            walk.course = Some(
                found.unwrap_or_else(|| no_way_fallback(here, &mut walk, &mut target, &mut onto)),
            );
        } else if let (Some(seconds), Some(planned)) = (tick.seconds, walk.course.as_mut())
            && planned.due(paths::cell_of(here.x, here.z), seconds, every)
        {
            let fallback = planned.fallback;
            walk.searched = true;
            let old = (!fallback).then(|| walk.course.take()).flatten();
            let found = plan(here, target, old, false, false, research_spared);
            walk.course = Some(
                found.unwrap_or_else(|| no_way_fallback(here, &mut walk, &mut target, &mut onto)),
            );
        }
        let mut step = follow(&mut walk.course);
        if step.is_none()
            && walk
                .course
                .as_ref()
                .is_some_and(|planned| !planned.is_unreachable())
        {
            walk.searched = true;
            let found = plan(here, target, None, false, false, research_spared);
            walk.course = Some(
                found.unwrap_or_else(|| no_way_fallback(here, &mut walk, &mut target, &mut onto)),
            );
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
        let stop_at = walk
            .course
            .as_ref()
            .filter(|planned| !planned.fallback && planned.sought == target)
            .map_or(target, |planned| planned.leg);
        let left = (stop_at - here).with_y(0.0).length();
        // Frame delta is capped globally at 0.25 s and speeds stay floating-point
        // (docs/decisions/movement.md, "Frame delta capped globally at 0.25 s", "Walk and run
        // speeds kept as floats").
        let mut position =
            paths::advance(from, toward, here, walk.speed * speed.0 * time.delta_secs());
        let mut into = paths::cell_of(position.x, position.z);
        // Any step into a closed cell ends the walk regardless of direction
        // (docs/decisions/movement.md, "Walk ends at any step into a closed cell"); diagonal and
        // >1-cell steps walk every intermediate cell (`0x5961F5`, `0x4F7DD0`) and stop at the
        // centre of any teleport or floor-change cell (`0x596340`).
        let step_level = |c| {
            heights
                .floor(walk.level)
                .map_or(Some(walk.level), |(_, f)| {
                    heights.line_level(c, usize::from(f))
                })
        };
        let step_check = ways::step_cells(
            cell,
            into,
            |c| step_level(c).is_some_and(|at| free(c, at)),
            |c| {
                step_level(c)
                    .and_then(|at| heights.nibble(c, at))
                    .is_some_and(|n| matches!(n, 3 | 5..=10))
            },
        );
        if let ways::StepCheck::StopAt(stop) = step_check {
            let p = paths::centre(stop);
            position = Vec3::new(p.x, here.y, p.y);
            into = stop;
        }
        let blocked = matches!(step_check, ways::StepCheck::Blocked(_));
        // Within its target's reach, on the level it walks onto unless its way found none.
        // Mode 15 (`walk.tracks`, `0x5987E8`–`0x598915`) and a follower's walk to its master
        // measure the live distance to the tracked entity: forward stops nearer than `within`
        // (requiring `onto == walk.level` when `onto` is set), backwards stops farther than
        // `within` (or at the mirrored point).
        let unreachable = walk
            .course
            .as_ref()
            .is_none_or(paths::Planned::is_unreachable);
        let there = match walk.tracks.and_then(|e| tracked.get(&e).copied()) {
            Some(live_target) if walk.backwards => {
                let d = (live_target - here).xz().length();
                (walk.within > 0.0 && d > walk.within) || left <= hero::ARRIVED
            }
            Some(live_target) => {
                let d = (live_target - here).xz().length();
                let on_floor = onto.is_none_or(|onto| onto == walk.level);
                (walk.within > 0.0 && d < walk.within && on_floor)
                    || (left <= hero::ARRIVED && (on_floor || unreachable))
            }
            None => {
                left <= walk.within && (onto.is_none_or(|onto| onto == walk.level) || unreachable)
            }
        };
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
            // A hero's follower keeps its place and its walk on closed-cell refusal (`0x596394`,
            // docs/re/movement.md, "The walk's step into a closed cell").
            if blocked && !there && !refused && hero_follower {
                continue;
            }
            // There, or as near as it gets: it stands; held from its first step, a while.
            if walk.moved || there || refused {
                commands.entity(entity).remove::<Walk>();
                if ((blocked && !there) || refused)
                    && let Some(mind) = mind.as_deref_mut()
                {
                    mind.stop();
                }
            } else {
                walk.balked = if unreachable { every } else { BALKS };
            }
            // A flyer comes down in its flight's clip (`flight`, `stance`).
            if !flies {
                stand(
                    npc,
                    &mut players,
                    speed.0,
                    graphs.as_deref(),
                    factors.as_deref(),
                );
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
        walk.moved |= position.xz() != here.xz();
    }
}

/// Puts `npc` in its idle clip at the game's speed `speed` times the clip's own motion factor in
/// `[0.8, 5)` (`0x413610`), blending over [`BLEND`], as its walk ends.
fn stand(
    npc: &Npc,
    players: &mut Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    speed: f32,
    graphs: Option<&Assets<AnimationGraph>>,
    factors: Option<&crate::motions::Factors>,
) {
    if let Some(clips) = &npc.graph
        && let Some((mut player, mut transitions)) =
            npc.player.and_then(|p| players.get_mut(p).ok())
    {
        let factor = factors.map_or(1.0, |factors| {
            factors.of_node(graphs, &clips.graph, clips.idle)
        });
        transitions
            .play(&mut player, clips.idle, BLEND)
            .repeat()
            .set_speed(speed * factor);
    }
}

/// A creature carried where another goes, a horse under its rider (`riding`;
/// docs/decisions/movement.md, "Riding hero steers its horse"): its walk or its run playing
/// (`Some(true)` the run), or standing.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Steered(pub Option<bool>);

/// An NPC whose walk a far shot stopped (`hit_clips`), which stands blending over
/// [`HALT_BLEND`].
#[derive(Component)]
pub(crate) struct Halted;

/// Marks an NPC whose non-defending standing-action [`ScriptClip`] just ended, so that its next
/// [`stance`] blends back into standing over [`CLIP_BACK`] (`0x544F06`, 0.05 s).
#[derive(Component)]
pub struct ClipEnded;

/// Marks an NPC whose shot clip just ended (`0x4DCB80` sub-state 2), so that its next [`stance`]
/// blends back into standing over [`minds::SHOT_END_BLEND`] (`0.2 s`).
#[derive(Component)]
pub struct ShotClipEnded;

/// How long a standing creature's clip blends into the next (`0x593320`), its gaits' too
/// (docs/decisions/motions.md, "Gaits' and stances' clips blended over 0.15 s").
pub(super) const BLEND: Duration = Duration::from_millis(150);
/// How long the standing clip blends in where a far shot stops a walk, the blend that the stop
/// asks of `0x593320` (`0x5358E0`–`0x53594E`).
pub(super) const HALT_BLEND: Duration = Duration::from_millis(200);
/// How long a non-defending standing-action script clip blends back into standing (`0x544F06`).
pub(super) const CLIP_BACK: Duration = Duration::from_millis(50);

/// The speed of a put back body's dying clip, which it runs through in a frame (#2457): a frame of
/// 1/60 s runs 16 s of it, more than any dying clip lasts.
pub(super) const FALLEN_SPEED: f32 = 1000.0;
/// How near the hero's nearest hostile puts the standing creatures in their fight stance, in
/// world units (`0x546A7E`).
pub(super) const STANCE_WITHIN: f32 = 550.0;

/// Puts each walking NPC in its walk or run clip, and each standing NPC whose model has a fight
/// stance into it while the hero's nearest hostile is within [`STANCE_WITHIN`] units, wherever
/// the NPC stands, and back into its idle otherwise, blending over [`BLEND`] (`0x5467A0`, which a
/// standing creature asks at every update, `0x544890`; docs/re/motions.md, "The fight stance"),
/// over [`HALT_BLEND`] where a far shot stopped its walk ([`Halted`]). One knocked back keeps a standing clip in play, its
/// standing action refused while it is held (`0x5448CA`), and takes it at once, with no blend,
/// where its stop ended another (`crate::making::stop`, `0x54E778`). A standing one that talks ([`Talks`]) or plays its
/// instrument ([`Plays`]) plays that clip first, a flyer aloft or with its flying bit set
/// (`opensacred_rules::minds::Mind::flying`, non-hornets) its flight's, and a horse under its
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
                Option<&crate::ai::Mind>,
                Option<&Steered>,
                Has<Halted>,
                Has<ClipEnded>,
                Has<ShotClipEnded>,
                Has<crate::making::Knocked>,
            ),
        ),
        (Without<Strikes>, Without<Dies>, Without<ScriptClip>),
    >,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    (speed, graphs, factors): (
        Res<hero::GameSpeed>,
        Option<Res<Assets<AnimationGraph>>>,
        Option<Res<crate::motions::Factors>>,
    ),
) {
    let fight = nearest.distance < STANCE_WITHIN;
    for (
        entity,
        npc,
        walk,
        talks,
        plays,
        (aloft, mind, steered, halted, clip_ended, shot_ended, knocked),
    ) in &npcs
    {
        if halted {
            commands.entity(entity).remove::<Halted>();
        }
        if clip_ended {
            commands.entity(entity).remove::<ClipEnded>();
        }
        if shot_ended {
            commands.entity(entity).remove::<ShotClipEnded>();
        }
        let (Some(clips), Some(player)) = (&npc.graph, npc.player) else {
            continue;
        };
        let Ok((mut player, mut transitions)) = players.get_mut(player) else {
            continue;
        };
        let clip_factor = |node| {
            factors.as_deref().map_or(1.0, |factors| {
                factors.of_node(graphs.as_deref(), &clips.graph, node)
            })
        };
        // A standing NPC that talks plays its talk once, then stands as before.
        if talks {
            match (walk, clips.talk) {
                (None, Some(talk)) if transitions.get_main_animation() != Some(talk) => {
                    transitions
                        .play(&mut player, talk, BLEND)
                        .set_speed(speed.0 * clip_factor(talk));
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
                    active.set_speed(speed.0 * clip_factor(fun));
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
        // A standing flyer whose flying bit is set (`+0x1F4` bit `0x200000`, e.g. bats on the
        // ground; `0x5467A0`) or that is still coming down aloft (`0x598F44`) plays its flight's
        // clip (hornets 190, 335 and 336 never play slot 179).
        let hornet =
            mind.is_some_and(|mind| opensacred_rules::casts::HORNETS.contains(&mind.creature));
        let flying = clips
            .fly
            .filter(|_| !hornet && (aloft || mind.is_some_and(|mind| mind.flying)));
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
            } else if clip_ended {
                CLIP_BACK
            } else if shot_ended {
                Duration::from_secs_f32(minds::SHOT_END_BLEND)
            } else if halted {
                HALT_BLEND
            } else {
                BLEND
            };
            // Outgoing clip keeps its own speed during the fade (docs/decisions/motions.md,
            // "Outgoing clip keeps its speed during a blend").
            transitions
                .play(&mut player, wanted, blend)
                .repeat()
                .set_speed(speed.0 * rate * clip_factor(wanted));
        }
    }
}

/// How a scripts' clip blends in and back to standing (`0x544B6A`, `0x544F06`, `0x545204`), its
/// maximum remaining seconds before ending at once (`0x544C58`), and the pick-up slot 172's 1.8×
/// rate multiplier (`0x544B6A`, docs/re/netscript.md, "`PlayAnim`").
pub(super) const CLIP_IN: Duration = Duration::from_millis(250);
pub(super) const DEFENDING_BACK: f32 = 0.2;
pub(super) const CLIP_MAX_LEFT: f32 = 150.0;
pub(super) const DEFENDING_MAX_LEFT: f32 = 50.0;
pub(super) const PICKUP_SLOT: u16 = 172;
pub(super) const PICKUP_RATE: f32 = 1.8;
