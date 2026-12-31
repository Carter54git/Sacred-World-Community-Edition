//! The creatures' life and their way of fighting (docs/re/ai.md): each is dormant until its own
//! timer or the hero's look wakes it, and dormant again farther from the hero than its range
//! (`Mind::range`: the townsfolk's by the zoom, the others' 1,500); a
//! hostile creature in the hero's reach steps about by the idle action (`0x54EA30`), a group's
//! members together; a peaceful animal awake flees, steps away and strolls about home, and a
//! guard keeps its post, and a townsperson rolls what it does next at each of the hero's looks,
//! by their behaviours (`0x4EF150`); a creature that shares its cell with another parts from it,
//! and one that walks into the hero's way steps aside. An awake hostile creature that the test of
//! the levels sends at the hero, or that has the hero within its reach, comes at it from up to
//! 800 along a straight line of walkable cells and keeps the band of its reach, where it strikes;
//! wounded it flees, and too far from home it goes back ([`pursue`],
//! docs/decisions/fight.md, "Pursuit's chain and wait"); the second to the fourth of the
//! hero's hostiles beside the nearest take their places about the hero for a tick; one with a
//! ranged weapon keeps 300 to 800 from the hero and shoots, goes to melee when the hero attacks it
//! from near and takes a bow again beyond its reach (`npcs::Rearms`, docs/decisions/fight.md,
//! "Archers' melee switch and rearming"); one that the test holds back goes dormant again and steps
//! about as one beyond it.
//! Without a straight line or a way to the hero, a creature goes for the nearest closed door of
//! its sector that a hero turned, and opens it ([`open`], docs/decisions/fight.md, "Doors' measured
//! points and giving up").
//! The creatures of hostile sides fight one another (#630): a guard awake attacks the nearest
//! creature hostile to it within 500, and an idle hostile creature's look may take for its foe
//! instead of the hero a creature of its sector (`minds::Mind::think`); they fight as they fight
//! the hero, in melee or at range (#670; docs/re/ai.md, "Foes among the creatures").
//! By night the guards and the townsfolk take torches into their left hands, and put them away by
//! day (#61; docs/re/ai.md, "The torches by night").
//! A caster decides its cast before its pursuit (`minds::Mind::cast`, #1852): `creature_casts`
//! casts its spell, `creature_arts` makes its art, its leap, its daggers and its stare, and its
//! blink moves it here.
//! A struck creature raises its group's alarm ([`raise_alarms`], #669), a creature that first sees the
//! hero runs its sight function ([`sight`], #2475), and one of a dialogue that stands turns to
//! the hero ([`face`], #2543).
//! The decisions are the rules' (`opensacred_rules::minds`); this module keeps the minds as
//! components, reads the world for them and carries them out: the walks, the strikes, the shots,
//! the doors, the lines and the turns. They decide at each of the world's ticks alone
//! (`frame::WorldTick`, `0x5375C0`, #617), as the original's creatures' updates run, while their
//! walks and clips go on at every frame.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
pub use opensacred_rules::minds::of_type;
use opensacred_rules::minds::{
    self, AT_THE_DOOR, AT_THE_DOOR_POINT, BEHAVES_WITHIN, Blocked, Child, Decision, DoorSeen,
    Entry, Evening, Foe, Onlooks, Pursues, Pursuit, Senses, Settled, Shade, Spot, TakeUp, Walking,
    Why, activity, child, daemon_danger, daemon_near, door_in_the_way, evening_way, follow,
    follow_clip, leaves_by_day, onlooks, opens, runs_from, runs_off, step_off_floor, steps_off,
    townsperson, trader_for,
};
use opensacred_rules::ways::DoorPoints;

use crate::buildings::Layered;
use crate::crowd::{Crowd, InTheWay, Nearest};
use crate::daynight::{Clock, Phase};
use crate::frame::Step;
use crate::hero::Body;
use crate::lines::Says;
use crate::npcs::{Door, Npcs, Object, Plays, PutAt, Rearms, Strikes, Swing, Talks, Walk};
use crate::paths;
use crate::spawning::Rng;
use crate::terrain::{Heights, Level};
use behaviours::*;
use houses::*;
pub use partners::Ran;
use partners::*;
use pursuit::*;
use struck::turn_on_attackers;

/// The sparks of a flyer's swoop and a rider's pass at their target: the object 842 made there
/// with the art 1002, whose start bursts its plain 600 green sparks at the target's neck and
/// lights the night at it (`0x4E28A4`, `0x4E2FE6`; docs/re/effects.md, "The hit sparks"), as
/// `hit_sparks` bursts the Gladiator's awe's (the trample's); not 1002, whose strikes `hit_sparks`
/// bursts as the Wood Elf's.
const PASS_SPARKS: u16 = crate::trample::TRAMPLE_SPARKS;
/// How near a trader a townsperson that visits it stops (`0x4EE660`, `+0x176`).
const AT_THE_TRADER: f32 = 150.0;
/// How near a child at play the other idle children follow it (`0x4F2AD7`, `0x4EE820`).
const PLAYMATES: f32 = 600.0;
/// The cells' flag of a settlement's ground (`+0x1E` bit 1, docs/02 §5.2).
const SETTLEMENT: u8 = 0x2;

/// Whether the cell under the world point `(x, z)` is a settlement's ([`SETTLEMENT`]).
pub(crate) fn settled(heights: &Heights, (x, z): (f32, f32)) -> bool {
    heights
        .flags(paths::cell_of(x, z))
        .is_some_and(|flags| flags & SETTLEMENT != 0)
}
/// How near a hostile of the hero's puts a townsperson in danger (`0x4F0BDA`).
const DANGER: f32 = 800.0;
/// How far a townsperson takes the nearest door, on the evening's way, going in and going dormant
/// in a house (`0x4F1068`, `0x4F39BF`, `0x4EEFCB`), and the cells about a door it goes in to and
/// out to, in how many tries (`0x4EE300`, `0x4F1AB9`).
const DOOR_WITHIN: f32 = 1_500.0;
/// How near a townsperson the nearest door of its own sector is taken before those of the
/// sectors about it (`0x4EE4AE`–`0x4EE4C1`).
const OWN_SECTORS_DOOR: f32 = 300.0;
const INDOORS: (i32, i32) = (2, 9);
const OUTDOORS: (i32, i32) = (-4, 5);
const DOOR_TRIES: usize = 15;
/// The shade of the children's lines, green (**hypothesis**).
const CHILD_GREEN: Color = Color::srgb(0.19, 1.0, 0.19);
/// The shades of the townsfolk's lines before the Daemon, red, yellow and green (`0x4F0EA0`,
/// `0x4F13C6`, `0x4F149B`).
const ONLOOKERS_RED: Color = Color::srgb(1.0, 0.19, 0.19);
const ONLOOKERS_YELLOW: Color = Color::srgb(1.0, 1.0, 0.19);
const ONLOOKERS_GREEN: Color = Color::srgb(0.19, 1.0, 0.19);

/// Whether the hero is the Daemon, its type 9, before whom the townsfolk look on, in danger while
/// her count of quests' rewards is low, and the children flee (docs/re/ai.md, "Danger and the
/// Daemon").
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Daemon(pub bool);

/// A creature's mind (`opensacred_rules::minds::Mind`), and the creatures it goes to.
#[derive(Component, Clone, Debug, Deref, DerefMut)]
#[require(crate::groups::Listed)]
pub struct Mind {
    /// Its home, its flags word, its kind and speeds, its level, and its thought and its fight.
    #[deref]
    pub thinks: minds::Mind,
    /// The creature it went to last, which it does not go to next (`+0x24D`).
    last: Option<Entity>,
    /// The partner it follows (`+0x251`, the flag 4).
    partner: Option<Entity>,
    /// The trader it walks to, at which it talks.
    visiting: Option<Entity>,
    /// The door it goes through, which it closes behind it (`+0x124`).
    door: Option<Entity>,
    /// The door in its way that it goes to open (the AI's state 1, `0x53A170`).
    opening: Option<Entity>,
    /// The door it goes into a house by, from its outer point, where the door stands, and the
    /// inner point it walks to once it opens it (the sub-states 8, 9 and 7, #431).
    entering: Option<(Entity, Vec3, Vec3)>,
    /// The creature it fights, its target (`+0x104`), while it fights one rather than the hero
    /// (#630).
    foe: Option<Entity>,
    /// Its script's spell (`+0x2B6`, its `CreateNPC`'s `0x67`), which a magician's chooser takes
    /// first (`0x4D31C0`, #1869); 0 for none.
    pub spell: u8,
    /// Whether its next strike in melee chains on the one that ended (`Mind::ends_strike`, #466),
    /// which an order other than that strike ends ([`chain_goes_on`]).
    chains: bool,
}

/// A creature's mind as a save keeps it (#3757; the original's creature's AI's state and order,
/// `+0xFC` to `+0x14F`, docs/re/saves.md, "A creature's record"): its thought whole, its clock of
/// the real time from the save's time ([`minds::Mind::rebase`]; docs/decisions/ai.md, "A caster's
/// deadline put on the load's clock"), and the creatures and doors it goes to by their names
/// (`names`), none where a load finds none.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedMind {
    thinks: minds::Mind,
    #[serde(with = "crate::names::optional")]
    last: Option<Entity>,
    #[serde(with = "crate::names::optional")]
    partner: Option<Entity>,
    #[serde(with = "crate::names::optional")]
    visiting: Option<Entity>,
    #[serde(with = "crate::names::optional")]
    door: Option<Entity>,
    #[serde(with = "crate::names::optional")]
    opening: Option<Entity>,
    entering: Option<SavedEntering>,
    #[serde(with = "crate::names::optional")]
    foe: Option<Entity>,
    spell: u8,
    chains: bool,
}

/// The door a creature goes into a house by, as a save keeps it, and its outer and inner points.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct SavedEntering {
    #[serde(with = "crate::names::required")]
    door: Entity,
    outer: Vec3,
    inner: Vec3,
}

impl bevy::ecs::entity::MapEntities for SavedMind {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        for entity in [
            &mut self.last,
            &mut self.partner,
            &mut self.visiting,
            &mut self.door,
            &mut self.opening,
            &mut self.foe,
        ]
        .into_iter()
        .flatten()
        {
            *entity = mapper.get_mapped(*entity);
        }
        if let Some(entering) = &mut self.entering {
            entering.door = mapper.get_mapped(entering.door);
        }
    }
}

impl crate::doings::Saves for Mind {
    type Saved = SavedMind;

    fn saved(&self, at: &crate::doings::Moment) -> Option<SavedMind> {
        let mut thinks = self.thinks.clone();
        thinks.rebase(-at.now);
        Some(SavedMind {
            thinks,
            last: self.last,
            partner: self.partner,
            visiting: self.visiting,
            door: self.door,
            opening: self.opening,
            entering: self.entering.map(|(door, outer, inner)| SavedEntering {
                door,
                outer,
                inner,
            }),
            foe: self.foe,
            spell: self.spell,
            chains: self.chains,
        })
    }

    fn again(saved: SavedMind, at: &crate::doings::Moment) -> Option<Self> {
        use crate::names::found;
        let mut thinks = saved.thinks;
        thinks.rebase(at.now);
        Some(Self {
            thinks,
            last: found(saved.last),
            partner: found(saved.partner),
            visiting: found(saved.visiting),
            door: found(saved.door),
            opening: found(saved.opening),
            entering: saved
                .entering
                .filter(|entering| entering.door != Entity::PLACEHOLDER)
                .map(|entering| (entering.door, entering.outer, entering.inner)),
            foe: found(saved.foe),
            spell: saved.spell,
            chains: saved.chains,
        })
    }
}

impl Mind {
    /// The mind of a creature made at `home` with the flags word `flags`, by an `Enter` function
    /// or not, by `CreateNPC` or a fill (`opensacred_rules::minds::Mind::new`).
    pub fn new(
        home: Vec3,
        flags: u32,
        made: (bool, bool),
        group: Option<u32>,
        speeds: [f32; 2],
        kind: (u32, u8),
    ) -> Self {
        Self {
            thinks: minds::Mind::new(spot(home), flags, made, group, speeds, kind),
            last: None,
            partner: None,
            visiting: None,
            door: None,
            opening: None,
            entering: None,
            foe: None,
            spell: 0,
            chains: false,
        }
    }

    /// The creature it fights, while it fights one rather than the hero (#630).
    pub fn foe(&self) -> Option<Entity> {
        self.foe.filter(|_| self.fighting())
    }

    /// Whether it is currently going to open a door (AI state 1, `0x53A170`).
    pub(crate) fn is_opening_door(&self) -> bool {
        self.opening.is_some()
    }

    /// Marks the mind as currently opening `door` (AI state 1, test helper).
    #[cfg(test)]
    pub(crate) fn opening_door_for_test(mut self, door: Entity) -> Self {
        self.opening = Some(door);
        self
    }

    /// Whether it is walking through a door into or out of a building (AI sub-states 2 and 3,
    /// `0x4F3356` / `0x4F34B9`; docs/re/movement.md, "Searching again (`0x4F4770`)").
    pub(crate) fn in_door_substate(&self) -> bool {
        self.door.is_some() && self.entering.is_none()
    }

    /// Its foe `from` handed to `to`, the same creature in another entity (`spells`'
    /// changeling).
    pub(crate) fn hand_foe(&mut self, from: Entity, to: Entity) {
        if self.foe == Some(from) {
            self.foe = Some(to);
        }
    }

    /// A follower called off its fight, its foe forgotten, to be put near its master
    /// (`followers`).
    pub fn called_off(&mut self) {
        self.thinks.loses_foe();
        self.foe = None;
    }

    /// A follower sent at `foe` (`minds::Mind::sent_at`, the event `0x100`); whether it goes.
    pub fn send_at(&mut self, foe: Entity) -> bool {
        let goes = self.thinks.sent_at();
        if goes {
            self.foe = Some(foe);
        }
        goes
    }

    /// A creature struck turns on its attacker, the hero where `attacker` is none, unless it is
    /// held or `flying` in a throw's flight (`minds::Mind::turns_on`, #3470, #3622); whether it
    /// does.
    pub fn turns_on(
        &mut self,
        attacker: Option<Entity>,
        busy: bool,
        striking: bool,
        flying: bool,
    ) -> bool {
        let turns = self
            .thinks
            .turns_on(busy || self.opening.is_some(), striking, flying);
        if turns {
            self.foe = attacker;
        }
        turns
    }

    /// It fights the hero rather than its foe, as Anducar's guard after its fire at a follower of
    /// the hero (`minds::Mind::turns_to_hero`).
    pub(crate) fn takes_hero(&mut self) {
        self.foe = None;
    }

    /// A creature sent at the hero (the event `0x100` of a script's `Attack`, #1830); whether it
    /// goes.
    pub fn send_at_hero(&mut self) -> bool {
        let goes = self.thinks.sent_at();
        if goes {
            self.foe = None;
        }
        goes
    }

    /// A queued entry done with more waiting clears AI states 1, 2, 4 and 8
    /// ([`minds::Mind::queue_goes_on`]), dropping any door, house-entry, trader-visit or foe
    /// target.
    pub fn queue_goes_on(&mut self) {
        self.thinks.queue_goes_on();
        self.opening = None;
        self.entering = None;
        self.visiting = None;
        self.foe = None;
    }

    /// Stops the creature where it stands (`0x54E6D0`, [`minds::Mind::stopped`]), dropping its
    /// door, house-entry, trader-visit and foe targets.
    pub fn stop(&mut self) {
        self.thinks.stopped();
        self.opening = None;
        self.entering = None;
        self.visiting = None;
        self.foe = None;
    }

    /// Stops the creature and backs off its AI timer by 5 s when a hero starts walking to speak
    /// to it (`0x529C60`, `0x54E6D0`, [`minds::Mind::awaited_for_talk`]).
    pub fn stop_for_talk(&mut self) {
        self.thinks.awaited_for_talk();
        self.opening = None;
        self.entering = None;
        self.visiting = None;
        self.foe = None;
    }

    /// A queued `Wait` sets or clears `deaf` and stops any non-zero AI state
    /// ([`minds::Mind::waits`]), dropping its door, house-entry, trader-visit and foe targets when
    /// it stops a busy state.
    pub fn waits(&mut self, deaf: bool, walks: bool) {
        let busy = !self.thinks.idle();
        self.thinks.waits(deaf, walks);
        if deaf && busy {
            self.opening = None;
            self.entering = None;
            self.visiting = None;
            self.foe = None;
        }
    }
}

/// The Mage's hero type, a target that a creature of the mark 4 takes its special at the more
/// (`0x4D5CC1`, #3263).
const MAGE: u32 = 3;

/// A creature as another sees it for the fights between them (#630): its entity, where it
/// stands, its side and type, by which they are hostile or not (`minds::hostile`), and its level.
#[derive(Clone, Copy, Debug)]
struct Other {
    entity: Entity,
    at: Vec3,
    side: u8,
    creature: u32,
    /// Its `Creature.pak` class.
    class: u8,
    level: u32,
    /// Its size, of which and another's the reach is the mean (`minds::size`).
    size: u32,
    /// Whether its sides are turned over (`minds::Mind::turned`).
    turned: bool,
    /// Whether it fights, the AI's state 4 or 8 (`minds::Mind::fighting`).
    fighting: bool,
    /// Whether its flags hold the scripts' tag `0x50` (`minds::TAGGED`).
    tagged: bool,
}

impl Other {
    fn of(entity: Entity, at: Vec3, mind: &Mind) -> Self {
        Self {
            entity,
            at,
            side: mind.side,
            creature: mind.creature,
            class: mind.class,
            level: mind.level,
            size: mind.size(),
            turned: mind.turned,
            fighting: mind.fighting(),
            tagged: mind.flags & minds::TAGGED != 0,
        }
    }

    /// Whether `mind` is hostile to it (`0x549000`), the other way about where either's sides
    /// are turned over (`0x423580` at `0x4238C6`).
    fn hated_by(&self, mind: &Mind) -> bool {
        minds::hostile(mind.side, mind.creature, self.side, self.creature)
            != (self.turned || mind.turned)
    }

    /// Whether it is hostile to `mind`, so turned over too.
    fn hates(&self, mind: &Mind) -> bool {
        minds::hostile(self.side, self.creature, mind.side, mind.creature)
            != (self.turned || mind.turned)
    }
}

/// The rules' point of the ground under world point `point`.
fn spot(point: Vec3) -> Spot {
    Spot::new(point.x, point.z)
}

/// The world point over the rules' point of the ground `spot`, at height `y`.
fn point(spot: Spot, y: f32) -> Vec3 {
    Vec3::new(spot.x, y, spot.y)
}

/// Whether a guard's id is odd, which takes it a torch by night (`0x4EFA50`): the game, whose
/// creatures have no ids of the original's object manager, takes the cell of its home, the sum
/// of its coordinates odd (docs/decisions/ai.md, "The guards' torches").
fn odd(home: Spot) -> bool {
    let (x, y) = paths::cell_of(home.x, home.y);
    (x + y).rem_euclid(2) == 1
}

/// Where in the world's tick the hit `hit` sends its target into its fight (docs/re/ai.md, "The
/// ticks before a fight acts", #4300): between two ticks for an arrow's, a bolt's, a hurled
/// item's or an effect's object's, which land in no creature's update; in its attacker's update
/// for a strike's and for the hero's gun's shot (`gun`), which strikes as its clip begins.
pub(crate) fn hit_entry(hit: &crate::fight::Hit, gun: bool) -> Entry {
    if hit.object || hit.hurled().is_some() || (hit.ranged && !gun) {
        Entry::Between
    } else {
        Entry::Sent
    }
}

/// An order to walk that a creature of the heroes' class sends the target it walks into as it
/// strikes at once, the hero's or another's (the event 4 of the mode 1 and the walk's mode
/// `0x11`, `0x4E4589`–`0x4E4672`; docs/re/fight.md, "Stepping off its target", #4156): the
/// target and the point.
#[derive(Message, Clone, Copy, Debug)]
pub struct Push {
    pub creature: Entity,
    pub to: Vec3,
}

/// Each creature pushed ([`Push`]) takes its order to walk as the creatures' handler takes the
/// event 4 (`0x52EE60`–`0x52F201`; docs/re/ai.md, "An order to walk: the event 4", #4156): one
/// making an art that bars walks, or deaf (`+0x200` bit `0x10`), drops it (`0x52EE6B`); one that moves, or whose point lies
/// farther than 30 from it along an axis, its strike or its art cut off, walks there backwards
/// (the walk's mode `0x11`, `0x4F4F88`) at the gait it had, its fight given up until its walk
/// ends and its fight takes its target again ([`pursue`]); a nearer one that stands or strikes
/// only turns to face the point (`0x52F07A`–`0x52F0E9`). A rider walks as its horse would
/// (`0x52EF87`), the two moving as one. A player's hero is not pushed (docs/decisions/fight.md,
/// "A player's hero pushed").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn take_pushes(
    mut commands: Commands,
    mut pushes: MessageReader<Push>,
    mut creatures: Query<
        (
            &mut Mind,
            &mut Transform,
            &InTheWay,
            Option<&Walk>,
            Has<partners::Ran>,
            Option<&crate::creature_arts::Makes>,
        ),
        (Without<crate::npcs::Dies>, Without<Body>),
    >,
) {
    for push in pushes.read() {
        let Ok((mut mind, mut transform, way, walk, ran, makes)) = creatures.get_mut(push.creature)
        else {
            debug!(
                "ai: {} is not pushed: a player's hero, or gone",
                push.creature
            );
            continue;
        };
        if makes.is_some_and(crate::creature_arts::Makes::bars_walks) || mind.thinks.deaf() {
            debug!("ai: {} drops its push", push.creature);
            continue;
        }
        let here = transform.translation;
        if !minds::walks_to_order(walk.is_some(), spot(here), spot(push.to)) {
            debug!("ai: {} is pushed and turns", push.creature);
            transform.rotation = crate::hero::facing(push.to - here);
            continue;
        }
        debug!(
            "ai: {} is pushed and walks back to {}",
            push.creature, push.to
        );
        // Walks back at its current gait, or the gait its last walk left (`+0x1F8`, `Ran`).
        let walk = if walk.map_or(ran, Walk::runs) {
            Walk::run(push.to, way.level, mind.run)
        } else {
            Walk::to(push.to, way.level, mind.speed)
        };
        mind.ordered_off();
        let mut pushed = commands.entity(push.creature);
        pushed.remove::<Strikes>();
        if makes.is_some() {
            pushed.remove::<(crate::creature_arts::Makes, crate::npcs::ScriptClip)>();
        }
        pushed.insert(walk.backwards());
    }
}

/// Sends off each struck creature neither hostile to the hero nor her follower that fights a
/// living creature, at every blow, a hit or a miss, whatever it does: its own strike in play cut
/// off, it runs 700 beyond its place away from its own target, its fight's flight, and its fight
/// takes it back once its run ends ([`pursue`]; the event 5's tail, `0x535DDA`–`0x535DE8`, and
/// the flight's order `0x539F60(0)`; docs/re/ai.md, "Foes among the creatures", "What the order
/// comes to", #3591). A horse, an animal and one with no living target stand, as the original's
/// melee state stops them at once (`opensacred_rules::minds::Mind::runs_off_struck`); one in a
/// throw's flight takes its throw first, and a holder of its `+0x200` bit `0x10`, a cast's or a
/// deaf mind's, is spared (`0x534FB2`; docs/re/fight.md, "A strike at a holder of the bit
/// `0x10`").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn run_off(
    mut commands: Commands,
    mut hits: MessageReader<crate::fight::Hit>,
    mut rolls: ResMut<Minds>,
    heroes: Query<(), With<Body>>,
    stabled: Query<&crate::stables::Stabled>,
    mut minds: Query<
        (
            &mut Mind,
            &Transform,
            &InTheWay,
            Option<&crate::followers::Follower>,
            Has<crate::riding::Horse>,
            Option<&crate::npcs::ScriptName>,
            (
                Option<&crate::making::Knocked>,
                Has<crate::backbreaker::Flung>,
                Has<crate::creature_casts::Casting>,
                Option<&crate::creature_arts::Makes>,
            ),
        ),
        (
            Without<crate::npcs::Dies>,
            Without<crate::riding::Ridden>,
            Without<crate::carried::Carried>,
        ),
    >,
    foes: Query<(&Transform, &crate::fight::Health), Without<crate::npcs::Dies>>,
) {
    for hit in hits.read() {
        if hit.attacker == hit.target {
            continue;
        }
        let Ok((mut mind, at, way, follower, horse, name, (knocked, flung, casting, makes))) =
            minds.get_mut(hit.target)
        else {
            continue;
        };
        if flung || knocked.is_some_and(|knock| knock.throw.is_some()) {
            continue;
        }
        if casting
            || makes.is_some_and(crate::creature_arts::Makes::bars_walks)
            || mind.thinks.deaf()
        {
            continue;
        }
        let follows_hero = follower.is_some_and(|follower| heroes.contains(follower.master));
        let owns_horse = name.is_some_and(|name| {
            stabled
                .iter()
                .any(|horse| horse.trader.eq_ignore_ascii_case(&name.0))
        });
        let foe = mind
            .foe()
            .and_then(|foe| foes.get(foe).ok())
            .filter(|(_, health)| health.current > 0);
        if !mind.runs_off_struck(follows_hero, (horse, owns_horse), foe.is_some()) {
            continue;
        }
        let Some((from, _)) = foe else {
            continue;
        };
        let here = at.translation;
        let to = minds::runs_off(spot(here), spot(from.translation), &mut rolls.rng);
        debug!(
            "ai: {} is struck and runs off from its target to {:.0},{:.0}",
            hit.target, to.x, to.y
        );
        mind.ordered_off();
        commands
            .entity(hit.target)
            .remove::<Strikes>()
            .insert(Walk::run(point(to, here.y), way.level, mind.run));
    }
}

/// A swooping flyer that a blow turned on its attacker aloft, the attacker, whose blow's damage
/// may fell it ([`swoop_falls`]): the fall is the turn's, which precedes it in the event 5's
/// handler's tail (`0x535C89`).
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct TurnedAloft(pub(crate) Entity);

/// Fells each swooping flyer that a blow of some damage struck aloft as it turned it on its
/// attacker ([`TurnedAloft`]), by a roll of 0 to 100 below `⌊100·d/(h + d)⌋` of the blow's damage
/// `d` and its health left `h` (the event 5's handler's tail, `0x535C89`–`0x535D89`; docs/re/ai.md,
/// "Foes among the creatures", #3589): it stops, out of its fight, and is held as a knock-back
/// holds, its timer set to fire in [`minds::SWOOP_FALL_HOLD`] (`minds::Mind::falls_from_swoop`),
/// and plays its slot 173 once, its flyer's bit kept; and it hops from where it is, thrown by
/// [`minds::SWOOP_FALL_HOP`] and [`minds::SWOOP_FALL_RISE`] (`backbreaker::Flung`).
fn swoop_falls(
    mut commands: Commands,
    mut blows: MessageReader<crate::fight::Struck>,
    mut rolls: ResMut<Minds>,
    mut minds: Query<
        (&mut Mind, &crate::fight::Health, Option<&TurnedAloft>),
        Without<crate::npcs::Dies>,
    >,
) {
    for blow in blows.read() {
        let Ok((mut mind, health, aloft)) = minds.get_mut(blow.target) else {
            continue;
        };
        // Its blow's turn read, a hit or a miss.
        if aloft.is_none_or(|aloft| Some(aloft.0) != blow.attacker) {
            continue;
        }
        commands.entity(blow.target).remove::<TurnedAloft>();
        if !mind.swooping() || blow.damage == 0 {
            continue;
        }
        let chance = minds::swoop_fall_chance(blow.damage, health.current);
        let roll = rolls.rng.below(101);
        if !minds::swoop_falls(roll, chance) {
            continue;
        }
        debug!(
            "ai: {} falls from its swoop, {roll} below {chance}",
            blow.target
        );
        mind.falls_from_swoop();
        // Stopped first (docs/re/ai.md, "The holds that stop").
        commands
            .entity(blow.target)
            .queue(crate::making::stop)
            .insert((
                crate::npcs::ScriptClip::fidget(SWOOP_FALL_SLOT),
                crate::backbreaker::Flung::new(opensacred_rules::arts::Flight::new(
                    minds::SWOOP_FALL_HOP,
                    minds::SWOOP_FALL_RISE,
                )),
            ));
    }
}

/// The clip a felled swooping flyer plays once (`*_DYING_A`, `0x535D60`).
const SWOOP_FALL_SLOT: u16 = 173;

/// A swooping flyer's pass that struck its target ([`pass_terror`]).
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct SwoopPassed {
    flyer: Entity,
    target: Entity,
}

/// The hold of a creature's plant cage, in seconds, where its caster is no hero (`0x5B5CC8`).
const CREATURES_CAGE_HOLDS: f32 = 3.0;

/// The terror of each swooping flyer's pass on its target after its strike (`0x4E25E0`–`0x4E28A4`;
/// docs/re/ai.md, "The flyers", docs/re/items.md, "The bonus effects that the code reads", #3597;
/// [`minds::pass_terror`]): checks both hero [`crate::fight::Holding`] and NPC [`crate::npcs::Arms`];
/// where the target's items give the effect 855, or set 41's four pieces on it make `R(0, 100)`
/// fall below `⌊20·D⌋` (M16), the flyer stops what it does and is set down at once
/// ([`minds::Mind::set_down`], `flight`); with 855 a second `R(0, 100)` below its value makes ten
/// plant cages about it, silent, their caster the target: a hero's of the spell 40's value 0 at a
/// third of its level, else 3 s (`plant_cages`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn pass_terror(
    mut commands: Commands,
    mut passes: MessageReader<SwoopPassed>,
    mut rolls: ResMut<Minds>,
    arts: Option<Res<crate::arts::HeroArts>>,
    targets: Query<(
        Option<&crate::fight::Base>,
        Option<&crate::fight::Holding>,
        Option<&crate::npcs::Arms>,
        Option<&crate::fight::Combat>,
        Option<&crate::fight::Health>,
        Has<Body>,
    )>,
    mut flyers: Query<&mut Mind, Without<crate::npcs::Dies>>,
) {
    for pass in passes.read() {
        let Ok((base, holding, arms, combat, health, hero)) = targets.get(pass.target) else {
            continue;
        };
        let Ok(mut mind) = flyers.get_mut(pass.flyer) else {
            continue;
        };
        let npc_items;
        let (items, faces) = if let Some(holding) = holding {
            (holding.0.items.as_slice(), holding.0.sets.terror_faces())
        } else if let Some(arms) = arms {
            npc_items = arms.item_values();
            (npc_items.as_slice(), 0)
        } else {
            continue;
        };
        let holder = base.map_or_else(
            || {
                if hero {
                    arts.as_deref().map_or(0, |arts| arts.kind)
                } else {
                    0
                }
            },
            |base| base.id,
        );
        let caging = opensacred_rules::fight::item_effect(
            items,
            holder,
            opensacred_rules::fight::CAGING,
            crate::drops::attributes_of(combat),
            None,
        );
        let terror = if caging > 0.0 {
            0
        } else {
            rolls.rng.below(101)
        };
        let cage = if caging > 0.0 {
            rolls.rng.below(101)
        } else {
            0
        };
        let done = minds::pass_terror(caging, faces, [terror, cage]);
        if done == minds::PassTerror::Flies {
            continue;
        }
        debug!(
            "ai: {} set down by its pass at {}, {done:?}",
            pass.flyer, pass.target
        );
        mind.set_down();
        commands.entity(pass.flyer).remove::<(Walk, Strikes)>();
        if done != minds::PassTerror::Caged {
            continue;
        }
        let seconds = if hero {
            let level = health.map_or(1, |health| health.level) / 3;
            arts.as_deref()
                .and_then(|arts| {
                    arts.tables
                        .spells
                        .iter()
                        .find(|spell| spell.id == opensacred_rules::spells::CAGE)
                })
                .map_or(CREATURES_CAGE_HOLDS, |record| {
                    crate::spells::fight_seconds(opensacred_rules::spells::value(record, 0, level))
                })
        } else {
            CREATURES_CAGE_HOLDS
        };
        crate::plant_cages::cage_silently(
            &mut commands,
            pass.flyer,
            minds::PASS_CAGES,
            (hero, seconds),
        );
    }
}

/// A creature's stand-in for the original's object id, which a hornet's flank and the queen's
/// circle take (#2562): the sum of its home cell's coordinates, as for the guards' torches
/// (docs/decisions/ai.md, "The guards' torches").
fn stand_in_id(home: Spot) -> u32 {
    let (x, y) = paths::cell_of(home.x, home.y);
    u32::try_from((x + y).rem_euclid(1 << 16)).unwrap_or(0)
}

/// The game's generator for the creatures' chances, and the real time at the first run of the
/// specials in a run of the game (`0xAB80B4`; `0x4D4EC0`–`0x4D4EF1`, docs/re/ai.md, "The casters'
/// deadline").
#[derive(Resource)]
pub(crate) struct Minds {
    rng: Rng,
    /// `Time<Real>` seconds at the first specials decision of the run, none before it.
    specials_origin: Option<f64>,
}

impl Default for Minds {
    fn default() -> Self {
        Self {
            rng: crate::seed::dice(0),
            specials_origin: None,
        }
    }
}

impl Minds {
    /// Seconds since the run's first specials decision (`0x4D4EC0`–`0x4D4EF1`), recording `real`
    /// as the origin on the first call.
    pub(crate) fn specials_clock(&mut self, real: f64) -> f64 {
        let origin = *self.specials_origin.get_or_insert(real);
        (real - origin).max(0.0)
    }

    /// Seconds since the run's first specials decision at `real`, or `0.0` before any specials
    /// decision has run (`doings::Moment::of`).
    pub(crate) fn specials_elapsed(&self, real: f64) -> f64 {
        self.specials_origin
            .map_or(0.0, |origin| (real - origin).max(0.0))
    }
}

/// A step to `target` on `way`'s level at `speed`, the idle action's, with the AI's state 0.
fn walk(target: Vec3, speed: f32, way: &InTheWay) -> Walk {
    Walk::to(target, way.level, speed).idle()
}

/// The sector of world point `p`.
fn sector_of(p: Vec3) -> (f32, f32) {
    let side = crate::iso::CELL * 64.0;
    ((p.x / side).floor(), (p.z / side).floor())
}

/// A door as a creature in its way sees it, with its entity, its world point, its points and
/// its type.
type Seen = DoorSeen<(Entity, Vec3, Option<DoorPoints>, u32)>;

/// The doors that the creatures in their way look at (`0x4D4800`), at their logical positions
/// (`npcs::Object`), and the hero's marks on them.
#[derive(SystemParam)]
struct Doors<'w, 's> {
    #[expect(
        clippy::type_complexity,
        reason = "a Bevy query's components and filters"
    )]
    doors: Query<
        'w,
        's,
        (
            Entity,
            &'static Object,
            &'static Door,
            Option<&'static Swing>,
            &'static Layered,
        ),
        Without<Mind>,
    >,
    npcs: Option<Res<'w, Npcs>>,
    /// The riders' seats, by which a rider goes for a gate alone (#2293).
    seats: Query<'w, 's, &'static crate::riding::Seat>,
    /// Cached door points keyed by door entity, invalidated when [`Heights::generation`] changes.
    cache: Local<'s, (u64, std::collections::HashMap<Entity, Option<DoorPoints>>)>,
}

impl Doors<'_, '_> {
    /// Whether `creature` rides a horse.
    fn rides(&self, creature: Entity) -> bool {
        self.seats
            .get(creature)
            .is_ok_and(|seat| seat.ridden().is_some())
    }

    /// Each door, where it stands and on which layer, its points ([`door_points`]), whether it
    /// is open, a door turned this tick as it will stand (`npcs::swing` turns it later in the
    /// frame), whether its trigger is barred, the bit 15 that the scripts' `SetObjState` sets
    /// (`npcs::Npcs::locked`, #1369), and whether a hero marked it.
    fn seen(&mut self, heights: &Heights) -> Vec<Seen> {
        if self.cache.0 != heights.generation() {
            self.cache.0 = heights.generation();
            self.cache.1.clear();
        }
        let npcs = self.npcs.as_deref();
        let cache = &mut self.cache.1;
        self.doors
            .iter()
            .map(|(entity, object, door, swing, layered)| DoorSeen {
                door: (
                    entity,
                    object.at,
                    npcs.and_then(|npcs| {
                        *cache
                            .entry(entity)
                            .or_insert_with(|| door_points(door, npcs.door_cell(door), heights))
                    }),
                    door.kind(),
                ),
                at: spot(object.at),
                layer: layered.layer,
                open: swing.map_or(door.open, |swing| swing.open),
                barred: npcs.is_some_and(|npcs| npcs.locked(door)),
                marked: npcs.is_some_and(|npcs| npcs.marked(door)),
            })
            .collect()
    }
}

/// The door in the way of a creature at `here` on `layer`, of the doors of its sector, as the
/// rules choose it (`opensacred_rules::minds::door_in_the_way`, `0x4D4800`).
fn door_in_way(
    here: Vec3,
    layer: i32,
    doors: &[Seen],
) -> Option<(Entity, Vec3, Option<DoorPoints>, u32)> {
    let sector = sector_of(here);
    let ours = doors
        .iter()
        .copied()
        .filter(|door| sector_of(door.door.1) == sector);
    door_in_the_way(spot(here), layer, ours)
}

/// The points of `door` (`opensacred_rules::ways::DoorPoints`, docs/re/ai.md, "Houses and
/// doors", #431), from its trigger's cell `spot` and its leaf's direction: the cells beside it
/// walkable on its building's floor and on the ground; a door on a floor above the first has that
/// floor on both sides.
pub(crate) fn door_points(
    door: &Door,
    spot: Option<(i32, i32, i32)>,
    heights: &Heights,
) -> Option<DoorPoints> {
    let (x, y, floor) = spot?;
    let floor = usize::try_from(floor).unwrap_or(0).max(1);
    let walkable = |cell: (i32, i32), on_floor: bool| {
        if on_floor {
            heights
                .building_on_floor(cell, floor)
                .map(|building| heights.floor_level(building, floor))
                .is_some_and(|level| level.is_some() && heights.walkable_on(cell, level))
        } else {
            floor == 1 && heights.walkable_on(cell, None)
        }
    };
    let along = (door.along.x, door.along.y);
    Some(DoorPoints::of((x, y), along, walkable))
}

/// The point at which a creature at `here` on `level` stands to open a door (`0x53A170`,
/// `0x43B290`): its outer point on the ground and its inner on a building's floor, or the one on
/// its own side of a door with the same on both (`points`, #431); where the door has none, the
/// cell beside the door's that may be walked on at the creature's level, the nearest to it, or
/// the door itself where there is none.
pub(crate) fn door_point(
    points: Option<DoorPoints>,
    door: Vec3,
    here: Vec3,
    level: Level,
    heights: &Heights,
) -> Vec3 {
    let cell = crate::iso::CELL;
    points
        .and_then(|points| points.near((here.x / cell, here.z / cell), level.is_some()))
        .and_then(centre)
        .map_or_else(
            || beside(door, here, level, heights),
            |at| at.with_y(here.y),
        )
}

/// The cell beside the door at `door` that may be walked on at `level`, the nearest to a creature
/// at `here`, or the door itself where there is none: where a door has no points.
fn beside(door: Vec3, here: Vec3, level: Level, heights: &Heights) -> Vec3 {
    let (x, y) = paths::cell_of(door.x, door.z);
    opensacred_rules::ways::STEPS
        .iter()
        .map(|&(dx, dy)| (x + dx, y + dy))
        .filter(|&cell| heights.walkable_on(cell, level))
        .filter_map(centre)
        .min_by(|a, b| {
            let (da, db) = ((*a - here).xz().length(), (*b - here).xz().length());
            da.total_cmp(&db)
        })
        .unwrap_or(door)
        .with_y(here.y)
}

/// Sends the creature `entity` at `here` to the door in its way, `door` at `at` with its
/// `points` (the event 7 with the door, the AI's state 1, `0x53A170`): it walks to the door's
/// point on its side ([`door_point`]), stopping within 20, or stands where it is within 25 of
/// it along each axis, and opens it standing ([`open`]; docs/decisions/fight.md, "Doors' measured
/// points and giving up").
fn go_for_door(
    commands: &mut Commands,
    (entity, here, way, rides): (Entity, Vec3, &InTheWay, bool),
    mind: &mut Mind,
    (door, at, points, kind): (Entity, Vec3, Option<DoorPoints>, u32),
    heights: &Heights,
) {
    // A rider goes for a gate alone; another door gets it off its horse, its mount its target
    // (`0x53A170`, #2293), as a rider's click on its own horse gets it off, its dismount played
    // (`crate::npcs::GetsOff`, #4405); on foot it goes for the door at its next decision.
    if rides && !opensacred_rules::minds::rides_through(kind) {
        debug!("ai: {entity} rides to {door} in its way and gets off its horse");
        // A rider that is not made again on foot (a script's, of no fill) keeps its mind.
        mind.gets_off_for_door();
        commands.entity(entity).insert(crate::npcs::GetsOff);
        return;
    }
    let target = door_point(points, at, here, way.level, heights);
    mind.opening = Some(door);
    let off = (target - here).abs();
    if off.x <= AT_THE_DOOR_POINT && off.z <= AT_THE_DOOR_POINT {
        debug!("ai: {entity} stands at its point of {door} in its way");
        return;
    }
    debug!(
        "ai: {entity} goes for {door} in its way, from {:.0},{:.0} to {:.0},{:.0}",
        here.x, here.z, target.x, target.z
    );
    commands
        .entity(entity)
        .insert(Walk::to(target, way.level, mind.speed).within(AT_THE_DOOR));
}

/// Whether a way leads from a creature at `here` on `level` to the cell of `to` on any level,
/// round the cells that may not be walked on and through the doors, the creatures not counted
/// (`opensacred_rules::ways::path_onto`, `0x4F7710`): to a cell brought nearer along the line
/// where `to` lies farther than 25 cells along an axis (`opensacred_rules::ways::nearer`,
/// `0x4FABE0`).
pub(crate) fn way_to(here: Vec3, level: Level, to: Spot, heights: &Heights) -> bool {
    way_onto(here, level, (to, None), heights)
}

/// [`way_to`], onto the level `onto` where it is given: a follower's step off's floor (#1013).
pub(crate) fn way_onto(
    here: Vec3,
    level: Level,
    (to, onto): (Spot, Option<Level>),
    heights: &Heights,
) -> bool {
    way_onto_wide(here, level, (to, onto), 0, heights)
}

/// Order-time `0x4F7710` gates for an NPC (`id > 16`; docs/re/movement.md, "Searching again
/// (`0x4F4770`)"): when `+0x152` is 0, non-follower unowned NPCs whose own cell fails `0x4EBCA0`
/// get no way (`0x4F7750`–`0x4F77E1`); non-follower townsfolk (`+0x1F4 & 0x408`) ordered beyond
/// 1,300 get no way. Standing probes (`0x544217`, `0x4E48F1`) normally run with `+0x152` 1 and
/// pass `exempt_start: true`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct WayGate {
    /// Whether the creature bypasses the own-cell `0x4EBCA0` check (local player's follower,
    /// owned creature, or `+0x152 != 0`).
    pub(crate) exempt_start: bool,
    /// Whether the creature is a follower of the local player (exempt from the 1,300-unit
    /// townsperson limit).
    pub(crate) hero_follower: bool,
    /// Creature flags word (`+0x1F4`).
    pub(crate) flags: u32,
}

/// [`way_onto_wide`] with `0x4F7710`'s NPC unwalkable-start and 1,300-unit townsperson order
/// gates applied via `gate`, and optional `crowd` occupancy (`+0x259 = 0` for standing probes
/// `0x544217` and `0x4E48F1`).
pub(crate) fn way_onto_gated(
    here: Vec3,
    level: Level,
    (to, onto): (Spot, Option<Level>),
    radius: i32,
    gate: WayGate,
    heights: &Heights,
    crowd: Option<(&Crowd, Entity)>,
) -> bool {
    let from = paths::cell_of(here.x, here.z);
    if !gate.exempt_start && !heights.walkable_on(from, level) {
        return false;
    }
    let distance = (Vec2::new(to.x, to.y) - here.xz()).length();
    if opensacred_rules::ways::townsperson_order_too_far(gate.flags, gate.hero_follower, distance) {
        return false;
    }
    way_onto_wide_with(here, level, (to, onto), radius, heights, crowd)
}

/// [`way_onto`] for a walker of wide radius `radius` (`ways::radius`, `0x4FABE0`, `0x4F9410`):
/// tests `ways::nearer` on the target's floor (`heights.on_floor(cell, floor)`) and applies
/// wide-walker marks, `0x4F8560` goal marks (`opensacred_rules::ways::goal_bypasses_wide`), and
/// corner checks when `radius > 0`.
pub(crate) fn way_onto_wide(
    here: Vec3,
    level: Level,
    (to, onto): (Spot, Option<Level>),
    radius: i32,
    heights: &Heights,
) -> bool {
    way_onto_wide_with(here, level, (to, onto), radius, heights, None)
}

/// [`way_onto_wide`] with optional `crowd` occupancy (`0x4F7E10` with `+0x259 = 0`).
fn way_onto_wide_with(
    here: Vec3,
    level: Level,
    (to, onto): (Spot, Option<Level>),
    radius: i32,
    heights: &Heights,
    crowd: Option<(&Crowd, Entity)>,
) -> bool {
    let from = paths::cell_of(here.x, here.z);
    let target_cell = paths::cell_of(to.x, to.y);
    if !opensacred_rules::ways::in_world(from) || !opensacred_rules::ways::in_world(target_cell) {
        return false;
    }
    let floor = heights.floor_number(onto.unwrap_or(level));
    let to = opensacred_rules::ways::nearer(from, target_cell, |cell| {
        heights.walkable_on(cell, heights.on_floor(cell, floor))
    });
    let start_floor = heights.floor_number(level);
    let goal = heights.floor_number(heights.on_floor(to, floor));
    let at_floor = |other, at: Level| {
        if heights.floor(at).is_some() {
            heights.on_floor(other, heights.floor_number(at))
        } else {
            at
        }
    };
    let free = |other, at: Level| {
        heights.walkable_on(other, at)
            && crowd.is_none_or(|(crowd, stepper)| !crowd.stops(other, at, stepper, false))
    };
    let marks = (radius > 0).then(|| {
        opensacred_rules::ways::wide_marks(
            from,
            to,
            radius,
            start_floor == goal,
            |other| free(other, at_floor(other, level)),
            |other| heights.floor_change(other, start_floor).is_some(),
        )
    });
    if let Some(marks) = &marks
        && marks.is_empty()
        && start_floor == goal
        && onto.is_none_or(|onto| heights.on_floor(to, floor) == onto)
    {
        return true;
    }
    let end_level = heights.on_floor(to, floor);
    let arrives = |(at, _): (Level, bool)| onto.is_none_or(|onto| at == onto);
    // `0x4F8560`: a closed target cell paths beside it (`Goal::Around`) or succeeds immediately
    // when already adjacent on the same floor (`Goal::Beside`), and its marked goal cell or
    // walkable neighbours bypass `0x4F9410`'s wide corner check (`goal_bypasses_wide`).
    let goal_kind = paths::goal(from, to, start_floor == goal, |cell| free(cell, end_level));
    let neighbours = |place| {
        let mut next = heights.neighbours(place);
        if let Some(marks) = &marks {
            next.retain(|&(cell, (at, _))| {
                marks.contains(&cell)
                    || (heights.floor_number(at) == goal
                        && opensacred_rules::ways::goal_bypasses_wide(goal_kind, cell))
                    || opensacred_rules::ways::wide_passes(cell, radius, |other| {
                        free(other, at_floor(other, at))
                    })
            });
        }
        if let Some((crowd, stepper)) = crowd {
            next.retain(|&(cell, (at, _))| !crowd.stops(cell, at, stepper, false));
        }
        next
    };
    match goal_kind {
        paths::Goal::Cell(_) => {
            paths::path_onto((from, (level, false)), to, arrives, neighbours).is_some()
        }
        paths::Goal::Around(_) => {
            paths::path_beside((from, (level, false)), to, arrives, neighbours).is_some()
        }
        paths::Goal::Beside => arrives((level, false)),
    }
}

/// A creature whose cast (`cast`) or weapon art the launch test refused: it stops and leaves its
/// fight, awake after a cast, dormant after an art (`minds::Mind::cast_refused`,
/// `minds::Mind::art_refused`, #4381).
fn refused(commands: &mut Commands, entity: Entity, mind: &mut Mind, cast: bool) {
    if cast {
        mind.cast_refused();
    } else {
        mind.art_refused();
    }
    mind.foe = None;
    commands.entity(entity).remove::<Walk>();
}

/// A creature that its blink moved (`sdk_ENGINE_TP`, [`minds::Mind::teleported`]) stops and leaves its
/// fight, dormant, its target taken up again by its idle handler; its next step is tested
/// ([`crate::npcs::JustPlaced`], `0x54DE34`).
fn teleported(commands: &mut Commands, entity: Entity, mind: &mut Mind) {
    mind.teleported();
    mind.foe = None;
    commands
        .entity(entity)
        .remove::<Walk>()
        .insert(crate::npcs::JustPlaced);
}

/// Whether the launch test refuses a creature's spell or art of the launch type `launch` made from
/// the level `maker` at its decision's target on the level `target`
/// (`opensacred_rules::arts::launch_refused`): one on a friend (2) is tested once the cast chooses
/// its friend (#3857), not at the decision, whose target is its foe.
fn decision_refused<L: PartialEq>(launch: u16, maker: L, target: L) -> bool {
    launch != 2
        && u8::try_from(launch)
            .is_ok_and(|launch| opensacred_rules::arts::launch_refused(launch, maker, Some(target)))
}

/// Whether a straight line of a creature on the floor number `floor` passes `cell` by `test`, the
/// walker's or the flyer's, on the level that the original's line tests there: that floor of the
/// building of the cell on the ground, the ground where the cell is no building's, closed where
/// the building has no such floor (`terrain::Heights::line_level`, `0x4F7DD0`; docs/re/fight.md,
/// "Across a building's levels", #3852). So a line from a floor passes out through an open door
/// onto the ground beyond, and over a floor's grid above ground of no building it tests the
/// ground.
fn line_passes(
    heights: &Heights,
    floor: usize,
    cell: (i32, i32),
    test: impl Fn((i32, i32), Level) -> bool,
) -> bool {
    heights
        .line_level(cell, floor)
        .is_some_and(|at| test(cell, at))
}

/// Each creature that went for a door in its way, once it stands, opens it within 300 of it on
/// its layer or the ground and the first floor either way (`opensacred_rules::minds::opens`):
/// the event `0x21` of a creature that is no hero (`Swing::to`), which opens the closed door
/// that a hero marked; then it takes the AI's state 0 again, whose choice looks for the hero
/// anew (`0x53A170`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn open(
    mut commands: Commands,
    doors: Query<(&Object, &Layered), With<Door>>,
    mut creatures: Query<
        (Entity, &Transform, &Layered, &mut Mind),
        (Without<Walk>, Without<crate::sectors::OffTimer>),
    >,
) {
    for (entity, transform, layered, mut mind) in &mut creatures {
        let Some(door) = mind.opening.take() else {
            continue;
        };
        mind.left_door();
        let Ok((at, door_layer)) = doors.get(door) else {
            continue;
        };
        let here = transform.translation;
        if opens(spot(here), layered.layer, spot(at.at), door_layer.layer) {
            debug!("ai: {entity} opens {door} in its way");
            commands.entity(door).insert(Swing::to(true));
        } else {
            let d = (at.at - here).xz().length();
            debug!("ai: {entity} stands {d:.0} from {door}, too far to open it");
        }
    }
}

/// Summarizes what the hero is currently doing for `0x54A6D0` ([`unseen_hero`]): an attack or
/// strike (including Ctrl-click attacks with no target), a spell cast ordered (`art < 1000`), a
/// weapon art ordered (`art >= 1000`), a playing art/spell clip, and a dialogue (`Talking`).
pub(crate) fn hero_activity(
    striking: bool,
    attack: Option<&crate::attack::Attack>,
    making: Option<&crate::making::Making>,
    playing: bool,
    talking: Option<&crate::talk::Talking>,
) -> opensacred_rules::ways::UnseenActivity {
    opensacred_rules::ways::UnseenActivity {
        attacking: striking || attack.is_some(),
        casting: making.is_some_and(|making| making.art < 1000),
        ordering_art: making.is_some_and(|making| making.art >= 1000),
        playing,
        talking: talking.and_then(crate::talk::Talking::listener).is_some(),
    }
}

/// Whether the hero of the type `kind` goes unseen by the creatures and steps through them
/// (`0x54A6D0`; docs/re/movement.md, "The unseen walker", #3084): in the water form
/// (`spells::Unseen`), or the Dark Elf of seven pieces of set 26 (`set_bonuses::Stats::unseen`,
/// #1727's M9) that `holding` gives, gated by `activity` (`opensacred_rules::ways::unseen_hero`).
pub(crate) fn unseen_hero(
    kind: Option<u32>,
    (unseen, holding): (
        Option<&crate::spells::Unseen>,
        Option<&crate::fight::Holding>,
    ),
    activity: opensacred_rules::ways::UnseenActivity,
) -> bool {
    opensacred_rules::ways::unseen_hero(
        unseen.is_some_and(|unseen| unseen.holds()),
        kind,
        holding.is_some_and(|holding| holding.0.sets.unseen()),
        activity,
    )
}

/// Runs the creatures' timers, the wakes of the hero's look (`crowd::look`), and the awake
/// creatures' thought (`opensacred_rules::minds::Mind::think`), and walks them where it sends
/// them: a creature without a straight line to the hero to the door in its way, if it finds one.
/// It raises the groups' alarms that the thought raises: one that takes its target up sends the
/// group's members that the alarm reaches at it ([`sent_by_alarm`]), and one that stands while a
/// fellow fights wakes them ([`woken_by_alarm`], #4639).
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their filters"
)]
fn think(
    mut commands: Commands,
    tick: Res<crate::frame::WorldTick>,
    mut minds: ResMut<Minds>,
    nearest: Res<Nearest>,
    (heights, dungeons, lists, crowd): (
        Res<Heights>,
        Option<Res<crate::daynight::Dungeons>>,
        Option<Res<crate::groups::Lists>>,
        Option<Res<Crowd>>,
    ),
    (balance, rules): (Res<FightRules>, Option<Res<crate::fight::Rules>>),
    experience: Res<crate::fight::Experience>,
    mut doors: Doors,
    hero: Query<
        (
            &Transform,
            Option<&crate::hero::Size>,
            Option<&crate::spells::Unseen>,
            (
                Has<crate::attack::Striking>,
                Option<&crate::attack::Attack>,
                Option<&crate::fight::Holding>,
                Has<crate::making::Playing>,
                Option<&crate::making::Making>,
                Option<&crate::talk::Talking>,
            ),
            (
                Has<crate::knock_down::KnockHeld>,
                Has<crate::fight::Downed>,
                Has<crate::hero::Fallen>,
            ),
        ),
        With<Body>,
    >,
    kind: Option<Res<crate::hero::Hero>>,
    mut creatures: Query<
        (
            Entity,
            &Transform,
            &InTheWay,
            &mut Mind,
            Has<Walk>,
            &Layered,
            (
                Option<&crate::making::Knocked>,
                Has<crate::backbreaker::Flung>,
                Option<&crate::followers::Follower>,
            ),
            Option<&crate::fight::Ranked>,
        ),
        (
            Without<Body>,
            Without<crate::npcs::Dies>,
            Without<crate::carried::Carried>,
            Without<crate::sectors::OffTimer>,
        ),
    >,
    acting: Query<
        (),
        Or<(
            With<Strikes>,
            With<crate::creature_casts::Casting>,
            With<crate::creature_arts::Ordered>,
        )>,
    >,
    (queued, npcs, mut shots, heroes, mut waits): (
        Query<
            Option<&crate::npcs::ScriptClip>,
            Or<(
                With<crate::npcs::ScriptQueue>,
                With<crate::npcs::ScriptClip>,
            )>,
        >,
        Query<&crate::npcs::Npc>,
        Query<&mut Strikes>,
        Query<Entity, With<Body>>,
        Query<&mut crate::npcs::ShotEnded>,
    ),
) {
    let Some((
        hero,
        size,
        unseen,
        (striking, attack, holding, hero_playing, hero_making, hero_talking),
        (knock_held, downed, fallen),
    )) = hero.iter().next()
    else {
        return;
    };
    // The hero held, by a knock-back or lying knocked down (`+0x200` bit `0x40000`).
    let hero_held = knock_held || downed;
    let activity = hero_activity(striking, attack, hero_making, hero_playing, hero_talking);
    let hero_fights =
        activity.attacking || activity.casting || activity.ordering_art || activity.playing;
    let hero_creature = kind.as_deref().map_or(1, |hero| hero.creature);
    let unseen = unseen_hero(
        kind.as_deref().map(|hero| hero.creature),
        (unseen, holding),
        activity,
    );
    // The creatures that an idle hostile creature of their sector weighs for its foe
    // (`0x5433F2`–`0x54361A`).
    let others: Vec<Other> = creatures
        .iter()
        .map(|(entity, transform, _, mind, ..)| Other::of(entity, transform.translation, mind))
        .collect();
    // Whether the hero's list of followers holds one that stops the plain looks
    // (`0x543278`–`0x543387`).
    let followed = creatures
        .iter()
        .any(|(_, _, _, mind, _, _, (.., follower), _)| {
            follower.is_some_and(|follower| heroes.contains(follower.master))
                && minds::stops_looks(mind.flags)
        });
    // As the look weighs it: it fights in the AI's state 4 or 8, with its strike or its shot
    // playing, or in a cast or a weapon art that a special orders (the AI's states 6 and 11),
    // its target any (`0x5434C2`–`0x543508`).
    let looked = |other: &Other, takes_on| Foe {
        at: spot(other.at),
        takes_on,
        size: other.size,
        creature: other.creature,
        side: other.side,
        fights: other.fighting || acting.contains(other.entity),
        marked: other.tagged || other.turned,
        hero: false,
    };
    // The creatures that fight, with their current groups: in the AI's state 4 or 8, or their
    // strike or shot playing, but none dormant after its shot's end, which stands in the AI's
    // state 0 and its action 0 (`0x46B370`).
    let fighters: Vec<(Option<u32>, Entity)> = creatures
        .iter()
        .filter(|&(entity, _, _, mind, ..)| {
            mind.fighting() && !waits.get(entity).is_ok_and(crate::npcs::ShotEnded::dormant)
        })
        .map(|(entity, _, _, mind, ..)| (mind.group, entity))
        .collect();
    // The hero's list of hostiles, nearest first, among which the Underworld's pairs look for
    // each other (`0xAD3CE0`, #2905).
    let listed_others: Vec<Other> = nearest
        .hostiles
        .iter()
        .filter_map(|&other| creatures.get(other).ok())
        .map(|(entity, transform, _, mind, ..)| Other::of(entity, transform.translation, mind))
        .collect();
    let hero = hero.translation;
    let hero_size = size.map_or(opensacred_rules::minds::SIZE, |size| size.0);
    let dt = tick.seconds.unwrap_or_default();
    let minds = &mut *minds;
    let look = nearest.looked;
    let side = crate::iso::CELL * 64.0;
    let sector = |p: Vec3| ((p.x / side).floor(), (p.z / side).floor());
    let (sx, sy) = sector(hero);
    let hero_moves = nearest.hero_moves;
    // The steps taken this tick: a creature, its target, and its group's step to share; the
    // groups whose alarm goes, each with its raiser and the raiser's target, a creature or the
    // hero (none); and those whose alarm a standing member raises, with that member.
    let mut steps: Vec<(Entity, Vec3)> = Vec::new();
    let mut fidgets: Vec<(Entity, minds::Fidget)> = Vec::new();
    let mut alarms: Vec<(Entity, u32, Option<Entity>)> = Vec::new();
    let mut wakes: Vec<(Entity, u32)> = Vec::new();
    let mut grouped: Vec<(u32, Vec3)> = Vec::new();
    let seen = doors.seen(&heights);
    // A creature's level on bronze's scale, which it weighs against its foe's (`0x5522D0`).
    let on_bronze = |level| rules.as_ref().map_or(level, |rules| rules.on_bronze(level));
    for (entity, transform, way, mut mind, walking, layered, (knocked, flung, follower), ranked) in
        &mut creatures
    {
        // Knocked, it slides; thrown by the Dwarf's 1083 or let go by the backbreaker, it is in a
        // throw's flight, which its timer counts not (`+0x14` bit `0x100000`, #4115).
        let sliding = knocked.is_some();
        let flight = flung || knocked.is_some_and(|knocked| knocked.throw.is_some());
        // A knocked creature thinks nothing while it slides, but for its timer and the hero's
        // look's idle action while it is held (`opensacred_rules::minds::Mind::knocked`).
        if sliding && !mind.held() {
            continue;
        }
        // One whose script's queue runs or whose script's clip plays leaves its idle thought,
        // fighting still where it fights (`0x542B20` at `0x542D9E`, #1220); its timer runs on all
        // the same, as the creatures' update runs it, so that a hold ends while a clip plays
        // (`0x53947B`, #3628). A wake that finds it in any script or fidget clip (the standing
        // action's sub-state 100 or more, `0x542CAE`, `0x5445DF`) is lost; a script's walk keeps
        // it.
        if let Ok(clip) = queued.get(entity)
            && !mind.fighting()
        {
            mind.run_timer(dt, (sliding, flight), &mut minds.rng);
            if clip.is_some() {
                mind.loses_wake();
            }
            continue;
        }
        let here = transform.translation;
        let (x, y) = sector(here);
        // The living creatures of its sector hostile to it, the sides turned over by either
        // turning the answer, which an idle hostile creature weighs for its foe, and whether it
        // takes each on by its level.
        let candidates: Vec<&Other> = if (mind.hostile() || mind.turned) && !mind.fighting() {
            others
                .iter()
                .filter(|other| {
                    other.entity != entity && sector(other.at) == (x, y) && other.hated_by(&mind)
                })
                .collect()
        } else {
            Vec::new()
        };
        let takes_on = |other: &Other| {
            crate::fight::takes_on(on_bronze(mind.level), other.level, balance.experience)
        };
        let hero_takes_on =
            crate::fight::takes_on(on_bronze(mind.level), experience.level, balance.experience);
        let mut foes: Vec<Foe> = candidates
            .iter()
            .map(|other| looked(other, takes_on(other)))
            .collect();
        // The hero is weighed as any creature of the sector (`0x5433F2`–`0x54361A`; docs/re/ai.md,
        // "Foes among the creatures").
        if (mind.hostile() || mind.turned)
            && !mind.fighting()
            && !fallen
            && (sx, sy) == (x, y)
            && (minds::hostile(mind.side, mind.creature, 1, hero_creature) != mind.turned)
        {
            foes.push(Foe {
                at: spot(hero),
                takes_on: hero_takes_on,
                size: hero_size,
                creature: hero_creature,
                side: 1,
                fights: hero_fights,
                marked: false,
                hero: true,
            });
        }
        // The hero's hostiles but itself, as foes and as the Underworld's pairs see them, and its
        // own distance from the hero, where it is in the list, else the first's.
        let hostiles: Vec<&Other> = if (mind.hostile() || mind.turned) && !mind.fighting() {
            listed_others
                .iter()
                .filter(|other| other.entity != entity)
                .collect()
        } else {
            Vec::new()
        };
        let listed: Vec<(Foe, minds::Listed)> = hostiles
            .iter()
            .map(|other| {
                (
                    looked(other, takes_on(other)),
                    minds::Listed {
                        creature: other.creature,
                        class: other.class,
                        hostile: other.hated_by(&mind) || other.hates(&mind),
                        distance: (other.at - here).xz().length(),
                    },
                )
            })
            .collect();
        let own = listed_others
            .iter()
            .find(|other| other.entity == entity)
            .or(listed_others.first())
            .map_or(0.0, |other| (other.at - hero).xz().length());
        // No creature sees the hero in its water form for a foe (`0x54A6D0`); one confused by
        // the effect 13 sees it, takes it for its target and stands in its melee (`pursue`).
        let senses = Senses {
            dt,
            seen: look && (x - sx).abs() <= 1.0 && (y - sy).abs() <= 1.0 && !unseen,
            here: spot(here),
            hero: spot(hero),
            hero_moves,
            hero_held,
            looked_held: nearest.looked_held,
            hero_idle: nearest.hero_idle,
            takes_on: hero_takes_on,
            // Its strike or its shot playing, it stands not, as when it walks (the action not 0).
            walking: walking || shots.contains(entity),
            striking: shots.contains(entity),
            // The hero fallen, dead until it rises.
            hero_down: fallen,
            sliding,
            flight,
            hero_size,
            foes: &foes,
            listed: &listed,
            own,
            // A boss or a champion of the mark, not of a champion's levelling alone.
            ranked: ranked.is_some_and(|ranked| {
                matches!(
                    ranked.0,
                    crate::fight::Rank::Boss | crate::fight::Rank::Champion
                )
            }),
            fellow_fights: mind.group.is_some_and(|group| {
                fighters.iter().any(|&(fellow_group, fellow)| {
                    fellow != entity
                        && (lists
                            .as_deref()
                            .is_some_and(|lists| lists.holds(group, fellow))
                            || fellow_group == Some(group))
                })
            }),
            followed,
            settled: Settled {
                here: settled(&heights, (here.x, here.z)),
                home: settled(&heights, (mind.home.x, mind.home.y)),
                hero: settled(&heights, (hero.x, hero.z)),
            },
        };
        // A line of sight to its target, the straight way's test with the flyer's flag, over the
        // water and the fences (`0x4FCC80` from `0x544138`, #3358), on its floor of the building
        // at each cell (#3852).
        let floor = heights.floor_number(way.level);
        let dungeon = dungeons
            .as_deref()
            .is_some_and(|dungeons| dungeons.holds(here.x, here.z));
        let clear = |to: Spot| {
            paths::straight(here.xz(), Vec2::new(to.x, to.y), |cell| {
                line_passes(&heights, floor, cell, |cell, at| {
                    heights.flown_onto(cell, at, dungeon)
                })
            })
        };
        // The door in its way, if no straight line leads to the hero (`0x5442E8`).
        let mut found = None;
        let door = || {
            found = door_in_way(here, layered.layer, &seen);
            found.is_some()
        };
        // A way to its target, round the cells that may not be walked on and through the doors
        // (`0x4F7710` at `0x544217`). Standing in action 0 leaves `+0x152` 1, bypassing `0x4F7750`'s
        // own-cell `0x4EBCA0` check (docs/re/movement.md, "Searching again (`0x4F4770`)").
        let radius = opensacred_rules::ways::radius(mind.creature);
        let hero_follower = follower.is_some_and(|follower| heroes.contains(follower.master));
        let gate = WayGate {
            exempt_start: true,
            hero_follower,
            flags: mind.flags,
        };
        let probe_crowd = (!mind.flying)
            .then_some(crowd.as_deref().map(|crowd| (crowd, entity)))
            .flatten();
        let reached = |to: Spot| {
            way_onto_gated(
                here,
                way.level,
                (to, None),
                radius,
                gate,
                &heights,
                probe_crowd,
            )
        };
        let thought = mind.think(&senses, clear, door, reached, &mut minds.rng);
        if let (true, Some(found)) = (thought.door, found) {
            go_for_door(
                &mut commands,
                (entity, here, way, doors.rides(entity)),
                &mut mind,
                found,
                &heights,
            );
        }
        // Its walk home out of a settlement, or its stop near its home, is ordered into its moving
        // action itself, not by the event 4, so that one deaf to steps takes it too
        // (`0x543125`–`0x543272`; docs/re/ai.md, "Dormant and awake").
        if let Some(home) = thought.home {
            debug!("ai: {entity} walks home, leaving the settlement");
            commands
                .entity(entity)
                .insert(walk(point(home, here.y), mind.speed, way));
        }
        if thought.stops {
            debug!("ai: {entity} stops near its home, leaving the settlement");
            commands.entity(entity).remove::<Walk>();
        }
        if thought.attacks {
            // A fighter, else one of the hero's hostiles, its index after the fighters' (and the
            // hero entry in `foes`, which `picks_foe` returns as `None`).
            let picked = thought.foe.and_then(|index| {
                candidates
                    .get(index)
                    .or_else(|| hostiles.get(index.checked_sub(foes.len())?))
                    .copied()
            });
            mind.foe = picked.map(|other| other.entity);
            match picked {
                Some(foe) => {
                    let distance = (here - foe.at).xz().length();
                    debug!(
                        "ai: {entity} {:?} {}, a {} that fights, from {distance:.0}",
                        Why::Attacks,
                        foe.entity,
                        foe.creature
                    );
                }
                None => {
                    let distance = (here - hero).xz().length();
                    debug!(
                        "ai: {entity} {:?} the hero from {distance:.0}",
                        Why::Attacks
                    );
                }
            }
            if let (true, Some(group)) = (thought.alarm, mind.group) {
                alarms.push((entity, group, mind.foe));
            }
        } else if let (true, Some(group)) = (thought.alarm, mind.group) {
            // Standing, its idle action raises its group's alarm while a fellow fights
            // (`0x54EB19`).
            wakes.push((entity, group));
        }
        // A step of a group's member of an `Enter` function moves the whole group, the stepper
        // among them, below (`0x54F2AE`).
        if let Some(fidget) = thought.fidget {
            fidgets.push((entity, fidget));
        }
        // `0x54EA30` tests a straight way (`0x4FCC80` at `0x54F261`, own id, flag 0) before
        // ordering an idle stroll (preceding the group stroll `0x54F2AE`).
        if let Some(step) = thought.step {
            let clear_stroll = paths::straight(here.xz(), Vec2::new(step.x, step.y), |cell| {
                line_passes(&heights, floor, cell, |cell, at| {
                    heights.walkable_on(cell, at)
                        && crowd
                            .as_deref()
                            .is_none_or(|crowd| !crowd.stops_object(cell, at))
                })
            });
            if clear_stroll {
                let target = point(step, here.y);
                match (mind.group, mind.enter) {
                    (Some(group), true) => grouped.push((group, target - here)),
                    _ => steps.push((entity, target)),
                }
            }
        }
    }
    // A group's members, the stepper among them, step by the same step, each within 50 more and
    // its home within 50 of its target; a walking member is sent anew (`0x54F2AE` to `0x54F725`).
    for (group, step) in grouped {
        for (entity, transform, _, mut mind, ..) in &mut creatures {
            if !in_group(lists.as_deref(), group, entity, &mind) {
                continue;
            }
            let here = transform.translation;
            let target = mind.fellow_steps(spot(here), spot(step), &mut minds.rng);
            // A confused one is sent nothing, its home moved all the same (`0x54F436`); a hostile
            // one of the guards' mode takes its behaviour instead, its home moved (#3073).
            if mind.confused || mind.guards_instead() {
                continue;
            }
            // The event 4 takes it whatever it does (`0x52F13D`): one going for a door leaves it,
            // and one held or knocked walks as its hold ends, its walk waiting (`npcs::walking`),
            // without waiting for a first draw to load the model (docs/decisions/ai.md,
            // "Off-screen creatures walk without waiting for a loaded model").
            mind.opening = None;
            mind.takes_order();
            steps.push((entity, point(target, here.y)));
        }
    }
    // A fidget plays its clip once where it stands (the standing action's sub-state `0x65`,
    // `0x54EA30`, #1364): its model's fun clip, or its attack's.
    for (entity, fidget) in fidgets {
        if let Ok(npc) = npcs.get(entity) {
            let slot = npc.fidget_slot(fidget);
            debug!("ai: {entity} fidgets with the slot {slot}");
            commands
                .entity(entity)
                .insert(crate::npcs::ScriptClip::fidget(slot));
        }
    }
    // A step is the event 4, which a deaf one drops, its home moved all the same
    // (`0x52EE6B`, `0x54F772`–`0x54F7F4`; docs/re/ai.md, "The bit `0x10` of `+0x200`"); it walks
    // in this update (docs/decisions/ai.md, "A step from a creature's own idle handler walks in
    // that tick").
    for (entity, target) in steps {
        if let Ok((_, _, way, mind, ..)) = creatures.get(entity) {
            if mind.thinks.deaf() {
                debug!("ai: {entity} is deaf to its step");
                continue;
            }
            commands
                .entity(entity)
                .insert(walk(target, mind.speed, way));
        }
    }
    // The alarm sends a group's members that it reaches at its raiser's target, the event
    // `0x100` carrying it (`0x46AE70`, `0x4DC503`–`0x4DC577`; `minds::Mind::joins`): at a
    // creature any of them, at the hero the hostile ones; a member in mid-shot takes it in its
    // shots' chain and aims its playing shot at that target (docs/re/fight.md, "The shots'
    // chain", #3313); one dormant after its shot decides at once (#4370), and one whose strike
    // plays takes the target as its strike goes on.
    let the_hero = heroes.iter().next();
    for (raiser, group, foe) in alarms {
        for (entity, _, _, mut mind, ..) in &mut creatures {
            if entity == raiser || !in_group(lists.as_deref(), group, entity, &mind) {
                continue;
            }
            let member = mind.group.unwrap_or(group);
            let striking = shots.contains(entity);
            if let Ok(mut strikes) = shots.get_mut(entity)
                && strikes.is_shot()
            {
                if let Some(target) = foe.or(the_hero).filter(|&target| target != entity)
                    && mind.called_mid_shot(member)
                {
                    debug!(
                        "ai: {entity} is called in mid-shot at {target}, its chain {}",
                        mind.chain()
                    );
                    strikes.retarget(target);
                }
            } else if (!mind.fighting()
                || striking
                || waits.get(entity).is_ok_and(crate::npcs::ShotEnded::dormant))
                // In the update of its raiser, before the tick's fight (#4300;
                // docs/decisions/ai.md, "The creatures' updates in no order within a tick").
                && sent_by_alarm(
                    &mut mind,
                    entity,
                    (member, foe, striking),
                    (Entry::Sent, true),
                )
            {
                commands.entity(entity).remove::<crate::npcs::ShotEnded>();
            }
        }
    }
    // The alarm of a member that stands, which fights no one, wakes the group's members that it
    // reaches, each to decide at its next tick (`0x46AE70`, `sdk_WAKE` from `0x46B336`;
    // docs/decisions/ai.md, "The creatures' updates in no order within a tick").
    for (raiser, group) in wakes {
        let mut woken = 0;
        for (entity, _, _, mut mind, ..) in &mut creatures {
            if entity != raiser && in_group(lists.as_deref(), group, entity, &mind) {
                let member = mind.group.unwrap_or(group);
                let wait = waits.get_mut(entity).ok();
                woken += usize::from(woken_by_alarm(
                    &mut commands,
                    entity,
                    &mut mind,
                    wait,
                    (member, shots.contains(entity)),
                ));
            }
        }
        if woken > 0 {
            debug!("ai: {raiser} stands while its group {group} fights, {woken} woken");
        }
    }
}

/// The balance's values of the fight that the AI takes: the threshold of the test of the levels
/// and its full share (`UnterExpAnteil`, `UnterExpVoll`).
#[derive(Resource, Clone, Copy, Debug)]
pub struct FightRules {
    pub experience: (f32, f32),
}

impl Default for FightRules {
    /// The original's values of bronze, where the balance lacks them (docs/re/fight.md).
    fn default() -> Self {
        Self {
            experience: (0.85, 1.0),
        }
    }
}

/// Sends the creatures not hostile that walk under an order of their own within 91 of the hero,
/// at its look, to a point within 200 of themselves that they reach, the first of 10 tries
/// (`opensacred_rules::minds::Mind::steps_aside`, `0x547070`): only while the look finds the
/// hero's AI's state 0 (`crowd::Nearest::hero_idle`), and only a creature whose AI is not, whose
/// walk is not one of the AI's state 0 (`Walk::is_idle`). A script's walk, the original's `NPC_Goto`, stops at the hero
/// instead, whom the step's test does not let it pass (#977). The original's look stops such a
/// creature and uses its point for nothing (docs/decisions/ai.md, "Creature walking by the
/// standing hero steps aside"); a deaf one drops that stop, the event 4 (`0x52EE6B`), and walks
/// on.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn aside(
    mut commands: Commands,
    mut minds: ResMut<Minds>,
    nearest: Res<Nearest>,
    heights: Res<Heights>,
    crowd: Res<Crowd>,
    hero: Query<&Transform, With<Body>>,
    creatures: Query<
        (Entity, &Transform, &InTheWay, &Mind, &Walk),
        (Without<Body>, Without<crate::sectors::OffTimer>),
    >,
) {
    let (Some(hero), true) = (hero.iter().next(), nearest.looked && nearest.hero_idle) else {
        return;
    };
    let hero = hero.translation;
    for (entity, transform, way, mind, walk) in &creatures {
        if walk.is_idle() || mind.thinks.deaf() {
            continue;
        }
        let here = transform.translation;
        let from = (paths::cell_of(here.x, here.z), (way.level, false));
        let reaches = |to: Spot| {
            paths::path_onto(
                from,
                paths::cell_of(to.x, to.y),
                |_| true,
                |place| {
                    let mut next = heights.neighbours(place);
                    next.retain(|&(cell, (at, _))| !crowd.stops(cell, at, entity, false));
                    next
                },
            )
            .is_some()
        };
        let Some(target) = mind.steps_aside(spot(here), spot(hero), &mut minds.rng, reaches) else {
            continue;
        };
        let target = point(target, here.y);
        debug!(
            "ai: {entity} {:?} from {:.0},{:.0} to {:.0},{:.0}",
            Why::StepsAside,
            here.x,
            here.z,
            target.x,
            target.z
        );
        commands
            .entity(entity)
            .insert(Walk::to(target, way.level, mind.speed));
    }
}

/// The hero's stance's bit of a shoo (`0x4F2C8C`; docs/re/ai.md, "Children and jugglers",
/// #3150): it faces the child that it shooed last, `toward`, at once (`0x44DD90`), and its stance
/// and ring hold until the hero's next look clears it (`crowd::look`).
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Shoos {
    pub toward: Vec3,
}

/// Turns the hero to the child it shoos at once, no clip turning it.
fn face_shooed(mut heroes: Query<(&mut Transform, Ref<Shoos>), With<Body>>) {
    for (mut transform, shoos) in &mut heroes {
        if shoos.is_changed() {
            let to = (shoos.toward - transform.translation).with_y(0.0);
            if to.length_squared() > 0.0 {
                transform.rotation = crate::hero::facing(to);
            }
        }
    }
}

/// The member `entity` of the group `group`, its strike or shot playing where `striking`, sent
/// at the raiser's target `foe`, a creature or the hero (none), which the event `0x100` carries
/// (`0x46AE70`, `0x52FA63`): at a creature it joins whatever its side where the alarm reaches it
/// ([`minds::Mind::joins`]), never at itself (docs/decisions/ai.md, "No alarm sends a member, nor
/// a ridden horse its rider, at itself"); at the hero it comes if it hears the alarm, hostile
/// ([`minds::Mind::hears_alarm`]; docs/decisions/ai.md, "A group's alarm at the hero sends its
/// hostile members alone"), and any other, a follower among them, keeps its foe (#1638).
/// Sent, it enters its fight by `entry` ([`minds::Mind::enters`]). Whether it goes.
fn sent_by_alarm(
    mind: &mut Mind,
    entity: Entity,
    (group, foe, striking): (u32, Option<Entity>, bool),
    (entry, before): (Entry, bool),
) -> bool {
    let sent = match foe {
        Some(foe) if foe == entity => false,
        Some(_) => mind.joins(group, striking),
        None => mind.hears_alarm(group, striking),
    };
    if sent {
        mind.foe = foe;
        mind.enters(entry, before);
    }
    sent
}

/// The member `entity` of the group `group`, its strike or shot playing where `striking`, that
/// the group's alarm reaches from a raiser that fights no one and lives (`0x46AE70`, `sdk_WAKE`
/// from `0x46B336`): one dormant after its shot (`wait`) is roused, to take its target up at the
/// next tick as the hero's look does; one that has taken its target up again after its shot is
/// passed by; any other wakes where the alarm reaches it ([`minds::Mind::wakes`]), its sight
/// running where it sees the hero ([`Woken`], #3149). Whether it hears the alarm.
fn woken_by_alarm(
    commands: &mut Commands,
    entity: Entity,
    mind: &mut Mind,
    wait: Option<Mut<crate::npcs::ShotEnded>>,
    (group, striking): (u32, bool),
) -> bool {
    match wait {
        Some(wait) if !wait.dormant() => false,
        Some(mut wait) if mind.group == Some(group) => {
            wait.roused = true;
            true
        }
        _ => {
            let wakes = mind.wakes(group, striking);
            if wakes {
                commands.entity(entity).insert(Woken);
            }
            wakes
        }
    }
}

/// A strike at a creature of a group, noted as its event comes ([`note_hits`]) and waiting for
/// its resolution ([`raise_alarms`]).
#[derive(Clone, Copy, Debug)]
struct Alarming {
    /// The struck creature.
    struck: Entity,
    /// Its group.
    group: u32,
    /// The strike's attacker.
    attacker: Entity,
    /// Where in the tick the hit sends the alarm's members ([`hit_entry`]).
    entry: Entry,
    /// Whom its death's alarm sends its members at ([`death_alarm_foe`]): a creature, or the hero
    /// (none).
    dying: Option<Entity>,
    /// The frames it has waited.
    frames: u8,
}

/// The strikes at creatures of groups that wait for their resolution ([`Alarming`]).
#[derive(Resource, Default)]
struct Alarmings(Vec<Alarming>);

/// The frames that a strike at a creature of a group waits for its resolution, past which one
/// that its target ignored raises no alarm.
const ALARM_WAITS: u8 = 4;

/// The roll of the event 5's tail by which a struck creature of a group that lives raises its
/// group's alarm after its turn, and the draw that raises it: 2 of `rand() % 3` (`0x443B20(0, 2)`
/// in `0x535DA6`–`0x535DD3`).
const TAIL_ALARM: (u32, u32) = (3, 2);

/// Whom the death of `mind`, its strike or shot playing where `striking`, sends its group's
/// members at (`0x5337CE`, its raiser dead in the AI's state 9; docs/re/ai.md, "Groups"): the
/// target of the strike or shot it was killed in, a creature or the hero (none), else the hero
/// (`0x549080` finding its fight lost).
fn death_alarm_foe(mind: &Mind, striking: bool) -> Option<Entity> {
    if striking && mind.fighting() {
        mind.foe()
    } else {
        None
    }
}

/// A group's alarm: its raiser, the group, whom the raiser fights (a creature, the hero, or no
/// one) and where in the tick the hit sends its members.
#[derive(Clone, Copy, Debug)]
struct Alarm {
    /// The raiser.
    struck: Entity,
    /// Its group.
    group: u32,
    /// Whom it fights: a creature, the hero (none), or no one (none).
    fights: Option<Option<Entity>>,
    /// Where in the tick the hit sends the members.
    entry: Entry,
}

/// Whether `entity` belongs to `group`'s list (`0xAB4490`, `0x4A9EF0`, `0x4629EF`), keeping a
/// creature moved to another group in its old list, or falls back to `mind.group` where `Lists`
/// is absent.
fn in_group(lists: Option<&crate::groups::Lists>, group: u32, entity: Entity, mind: &Mind) -> bool {
    lists.is_some_and(|lists| lists.holds(group, entity)) || mind.group == Some(group)
}

/// What a group's alarm reaches (`0x46AE70`): the creatures, the ridden horses, the strikes that
/// play, the heroes, the archers that stand after their shots and the groups' lists.
#[derive(SystemParam)]
struct Members<'w, 's> {
    /// The commands, for the members woken.
    commands: Commands<'w, 's>,
    /// The creatures and their minds.
    creatures: Query<'w, 's, (Entity, &'static mut Mind)>,
    /// The ridden horses' riders.
    ridden: Query<'w, 's, &'static crate::riding::Ridden>,
    /// The strikes and shots that play.
    shots: Query<'w, 's, &'static mut Strikes>,
    /// The heroes.
    heroes: Query<'w, 's, Entity, With<Body>>,
    /// The archers that stand after their shots.
    waits: Query<'w, 's, &'static mut crate::npcs::ShotEnded>,
    /// The groups' lists, which keep a member moved by `SetNPCState` in its old group's list.
    lists: Option<Res<'w, crate::groups::Lists>>,
}

impl Members<'_, '_> {
    /// Raises the group's alarm `alarm` (`0x46AE70`): the group's other members that it reaches
    /// (`minds::Mind::joins`), a striker's among them, take the raiser's foe for theirs where it
    /// fights a creature, come at the hero where it fights the hero, and else wake, to decide at
    /// their next tick (#669); so the start's bears by the boss 689, hostile guards without the
    /// flags' bit 0 that the hero's look does not wake, wake as the boss strikes one of them and
    /// take their guards' behaviour. A member in mid-shot that the alarm of a member that fights
    /// reaches takes it in its shots' chain and aims its playing shot at that member's foe
    /// (docs/re/fight.md, "The shots' chain", #3313); one dormant after its shot
    /// ([`crate::npcs::ShotEnded`]) is sent as an idle one is, or woken as the hero's look wakes
    /// it (#4370). A member sent at a foe stands the ticks of the hit's entry ([`hit_entry`],
    /// `minds::Mind::enters`, #4300). The members that answer.
    fn raise(&mut self, alarm: Alarm) -> usize {
        let Alarm {
            struck,
            group,
            fights,
            entry,
        } = alarm;
        let the_hero = self.heroes.iter().next();
        let mut woken = 0;
        // The riders that their horses send the event `0x100` on to, and whom at.
        let mut forwarded: Vec<(Entity, Option<Entity>)> = Vec::new();
        for (entity, mut mind) in &mut self.creatures {
            if entity == struck || !in_group(self.lists.as_deref(), group, entity, &mind) {
                continue;
            }
            let member = mind.group.unwrap_or(group);
            let striking = self.shots.contains(entity);
            if let (Some(foe), Ok(mut strikes)) = (fights, self.shots.get_mut(entity))
                && strikes.is_shot()
            {
                if let Some(target) = foe.or(the_hero).filter(|&target| target != entity)
                    && mind.called_mid_shot(member)
                {
                    debug!(
                        "ai: {entity} is called in mid-shot, its chain {}",
                        mind.chain()
                    );
                    strikes.retarget(target);
                }
                continue;
            }
            // A ridden horse in the world sends the event `0x100` on to its rider, a creature
            // that is no horse (`0x52FA63`), which takes it as any creature does; but to the
            // player's hero (docs/decisions/ai.md, "A ridden horse's alarm passes the player's
            // hero by"), the raiser and the alarm's foe (docs/decisions/ai.md, "No alarm sends a
            // member, nor a ridden horse its rider, at itself").
            if let (Some(foe), Ok(ridden)) = (fights, self.ridden.get(entity))
                && mind.idle()
            {
                let hero = Some(ridden.rider) == the_hero;
                if !hero && ridden.rider != struck && foe != Some(ridden.rider) {
                    forwarded.push((ridden.rider, foe));
                }
                continue;
            }
            // One that its timer or the hero's look woke after its shot has taken its target up
            // again, in the AI's state 8, which the alarm passes by (`0x46B17F`).
            let wait = self.waits.get_mut(entity).ok();
            if wait.as_ref().is_some_and(|wait| !wait.dormant()) {
                continue;
            }
            let heard = match (fights, wait) {
                (Some(foe), wait) => {
                    let sent =
                        sent_by_alarm(&mut mind, entity, (member, foe, striking), (entry, false));
                    if sent && wait.is_some() {
                        self.commands
                            .entity(entity)
                            .remove::<crate::npcs::ShotEnded>();
                    }
                    sent
                }
                (None, wait) => woken_by_alarm(
                    &mut self.commands,
                    entity,
                    &mut mind,
                    wait,
                    (member, striking),
                ),
            };
            woken += usize::from(heard);
        }
        for (rider, foe) in forwarded {
            if let Ok((_, mut mind)) = self.creatures.get_mut(rider) {
                let goes = match foe {
                    Some(foe) => mind.send_at(foe),
                    None => mind.send_at_hero(),
                };
                if goes {
                    mind.enters(entry, false);
                    debug!(
                        "ai: {rider}'s horse sends it its group {group}'s alarm against {foe:?}"
                    );
                }
                woken += usize::from(goes);
            }
        }
        woken
    }
}

/// Notes each strike at a creature of a group as its event comes, before the tail's turn, to
/// wait for its resolution ([`raise_alarms`]): its attacker, its hit's entry and whom its death
/// would send the members at, read from the struck one as the strike finds it.
fn note_hits(
    mut hits: MessageReader<crate::fight::Hit>,
    creatures: Query<(&Mind, Has<Strikes>)>,
    heroes: Query<Option<&crate::fight::Holding>, With<Body>>,
    mut waiting: ResMut<Alarmings>,
) {
    for hit in hits.read() {
        let Ok((mind, striking)) = creatures.get(hit.target) else {
            continue;
        };
        let Some(group) = mind.group else {
            continue;
        };
        let gun = heroes
            .get(hit.attacker)
            .is_ok_and(|holding| holding.is_some_and(|holding| holding.0.gun));
        waiting.0.push(Alarming {
            struck: hit.target,
            group,
            attacker: hit.attacker,
            entry: hit_entry(hit, gun),
            dying: death_alarm_foe(mind, striking),
            frames: 0,
        });
    }
}

/// Raises the alarm of each noted strike at a creature of a group as its resolution comes, one
/// a strike (docs/re/ai.md, "Groups", "The strikes' alarms"): where it killed, the death's alarm
/// (`0x5337CE`), at whom its death sends the members ([`death_alarm_foe`]); where the struck one
/// lives, a hit or a miss, the tail's in one roll of three ([`TAIL_ALARM`], `0x535DA6`–
/// `0x535DD3`), after its turn ([`turn_on_attackers`]) and by whom it fights then, raised by one
/// hostile to the hero or the hero's follower, no horse, deaf to none (`0x535A83`–`0x535AAD`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn raise_alarms(
    mut struck: MessageReader<crate::fight::Struck>,
    (mut waiting, mut rolls): (ResMut<Alarmings>, ResMut<Minds>),
    tails: Query<
        (
            Option<&crate::followers::Follower>,
            Has<crate::riding::Horse>,
            Has<crate::creature_casts::Casting>,
            Option<&crate::creature_arts::Makes>,
        ),
        Without<crate::npcs::Dies>,
    >,
    mut members: Members,
) {
    let mut alarms: Vec<Alarm> = Vec::new();
    for resolved in struck.read() {
        let Some(attacker) = resolved.attacker else {
            continue;
        };
        let Some(at) = waiting
            .0
            .iter()
            .position(|noted| noted.struck == resolved.target && noted.attacker == attacker)
        else {
            continue;
        };
        let noted = waiting.0.remove(at);
        let fights = if resolved.health == 0 {
            Some(noted.dying)
        } else {
            let Ok((_, mind)) = members.creatures.get(noted.struck) else {
                continue;
            };
            let Ok((follower, horse, casting, makes)) = tails.get(noted.struck) else {
                continue;
            };
            let follows_hero =
                follower.is_some_and(|follower| members.heroes.contains(follower.master));
            if horse
                || casting
                || makes.is_some_and(crate::creature_arts::Makes::bars_walks)
                || mind.thinks.deaf()
                || !(mind.hostile() || follows_hero)
            {
                continue;
            }
            if rolls.rng.below(TAIL_ALARM.0) != TAIL_ALARM.1 {
                continue;
            }
            mind.fighting().then(|| mind.foe())
        };
        alarms.push(Alarm {
            struck: noted.struck,
            group: noted.group,
            fights,
            entry: noted.entry,
        });
    }
    waiting.0.retain_mut(|noted| {
        noted.frames += 1;
        noted.frames <= ALARM_WAITS
    });
    for alarm in alarms {
        let woken = members.raise(alarm);
        if woken > 0 {
            debug!(
                "ai: {} is struck and raises its group {}'s alarm, {woken} answer",
                alarm.struck, alarm.group
            );
        }
    }
}

/// The nearest creature to `here` of the 3 × 3 sectors about it, of `others`, that the creature
/// `entity` of `mind` is hostile to (`0x4EEE40`, a guard's foe), straight from it.
fn nearest_foe(entity: Entity, here: Vec3, mind: &Mind, others: &[Other]) -> Option<Other> {
    let (x, y) = sector_of(here);
    others
        .iter()
        .filter(|other| {
            let (ox, oy) = sector_of(other.at);
            other.entity != entity
                && (ox - x).abs() <= 1.0
                && (oy - y).abs() <= 1.0
                && other.hated_by(mind)
        })
        .min_by(|a, b| {
            let (da, db) = ((a.at - here).xz().length(), (b.at - here).xz().length());
            da.total_cmp(&db)
        })
        .copied()
}

/// The creatures' thoughts, behaviours and fights at a tick of the world, after which the
/// followers keep by their masters (`followers`).
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Thinks;

/// The creatures' life and their way of fighting.
pub struct AiPlugin;

/// Turns each creature of a dialogue that stands to the hero at each tick, wherever the hero is
/// (the standing action `0x544890` at `0x5464C4`–`0x546565`, #2543): one of a dialogue below
/// 100,000 (`Talk`; the stables' and the trader's stamps are none), no horse (`0x4266F0`, the
/// class 4), in the world, turned at once along the line to the hero (`0x44DD90`). One that
/// walks, strikes, plays a talk of its own or dies stands no more.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn face(
    heroes: Query<&Transform, With<Body>>,
    mut talkers: Query<
        (&mut Transform, &Mind),
        (
            With<crate::npcs::Talk>,
            Without<Body>,
            Without<Walk>,
            Without<Strikes>,
            Without<Talks>,
            Without<crate::npcs::ScriptQueue>,
            Without<crate::npcs::Dies>,
            Without<crate::sectors::OffTimer>,
        ),
    >,
) {
    let Ok(hero) = heroes.single() else {
        return;
    };
    for (mut transform, mind) in &mut talkers {
        if mind.class == opensacred_rules::horses::CLASS {
            continue;
        }
        let to = hero.translation - transform.translation;
        if to.xz().length_squared() > f32::EPSILON {
            transform.rotation = crate::hero::facing(to);
        }
    }
}

/// A creature that a wake other than the hero's look woke this frame (`sdk_WAKE`'s other callers;
/// docs/re/ai.md, "Dormant and awake", #3149): `CreateNPC`'s of the flags' bit 0 as it is made,
/// `SetNPCState`'s writing that bit, the group's alarm at an idle member, the hiring and the
/// undead's rising; its sight runs where it sees the hero ([`sight`]), and the mark goes.
#[derive(
    Component, Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize,
)]
pub struct Woken;

impl bevy::ecs::entity::MapEntities for Woken {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

impl crate::doings::Saves for Woken {
    type Saved = Woken;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

impl bevy::ecs::entity::MapEntities for Shoos {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

impl crate::doings::Saves for Shoos {
    type Saved = Shoos;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

/// Runs each creature's sight function as it first sees the hero (`sdk_WAKE` `0x59F580`, #2475;
/// docs/re/ai.md, "Dormant and awake"): at each of the hero's looks, a creature of a sight
/// pending (`minds::SIGHT`) that the look wakes (`minds::look_wakes`), and at each of the other
/// wakes a creature [`Woken`] that fights no one (#3149), that sees the hero within 600 along x
/// and 400 along y and within 1 rad of its heading on the screen (`minds::sees`), by a straight
/// way (`0x4FCC80`), runs its first `See:` function, and its bit clears, its kept placement's
/// with it (`0x59F78F`), whether it had one or not. Quest 11 of the Underworld is entered so, as
/// its guards see the hero come through the gate.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn sight(
    mut commands: Commands,
    nearest: Res<Nearest>,
    heroes: Query<&Transform, With<Body>>,
    mut creatures: Query<
        (
            Entity,
            &Transform,
            &mut Mind,
            &InTheWay,
            (Option<&crate::npcs::OnDeath>, Option<&crate::npcs::Placed>),
            Has<Woken>,
        ),
        (
            Without<crate::npcs::Dies>,
            Without<crate::sectors::OffTimer>,
        ),
    >,
    (heights, dungeons): (Res<Heights>, Option<Res<crate::daynight::Dungeons>>),
    mut npcs: ResMut<Npcs>,
) {
    let Ok(hero) = heroes.single() else {
        return;
    };
    let at = spot(hero.translation);
    // No look comes while the hero is held, and the first at its hold's end finds it held.
    let (moves, held, idle) = (nearest.hero_moves, nearest.looked_held, nearest.hero_idle);
    for (entity, transform, mut mind, way, (on_death, placed), woken) in &mut creatures {
        if woken {
            commands.entity(entity).remove::<Woken>();
        }
        if mind.flags & minds::SIGHT == 0 {
            continue;
        }
        let here = spot(transform.translation);
        let (hostile, fighting) = (mind.hostile(), mind.fighting());
        // The look's wake, or another's of one that fights no one (`0x59F580`).
        let looks = nearest.looked
            && minds::look_wakes(
                hostile,
                (mind.flags, fighting),
                (here - at).length(),
                (moves, held, idle),
            );
        if !looks && !(woken && !fighting) {
            continue;
        }
        let heading = transform.rotation * Vec3::X;
        let dungeon = dungeons.as_deref().is_some_and(|dungeons| {
            dungeons.holds(transform.translation.x, transform.translation.z)
        });
        if !minds::sees(here, Spot::new(heading.x, heading.z), at)
            // A line of sight, over the water and the fences (`0x59F6B2`, #3358), on its floor of
            // the building at each cell (#3852).
            || !paths::straight(transform.translation.xz(), hero.translation.xz(), |cell| {
                let floor = heights.floor_number(way.level);
                line_passes(&heights, floor, cell, |cell, at| {
                    heights.flown_onto(cell, at, dungeon)
                })
            })
        {
            continue;
        }
        mind.flags &= !minds::SIGHT;
        if let Some(index) = placed.and_then(crate::npcs::Placed::kept) {
            npcs.sighted(index);
        }
        let Some(function) = on_death
            .and_then(|on_death| on_death.0.sight())
            .map(str::to_owned)
        else {
            continue;
        };
        info!(
            "ai: {entity}, a {}, sees the hero and runs {function}",
            mind.creature
        );
        commands.queue(move |world: &mut World| {
            if let Err(e) = crate::scripts::run_function(world, &function) {
                warn!("ai: {e}");
            }
        });
    }
}

/// The knock-back of a creature that a dash reached, waiting in its frame for the dash's strike's
/// reaction ([`crate::hit_clips`]): the strike's event 5 is handled before the knock's event 3
/// (`0x4E15BA`, `0x4E15BF`; docs/re/fight.md, "The struck creature's hit clip").
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub(crate) struct DashKnock(pub(crate) crate::making::Knocked);

/// Knocks back each creature that a dash reached, once its strike's reaction has played: the event
/// 3 of the strength 60 holds it and plays no clip (`0x4E15BF`–`0x4E165B`).
pub(crate) fn dash_knocks(mut commands: Commands, dashed: Query<(Entity, &DashKnock)>) {
    for (entity, knock) in &dashed {
        commands
            .entity(entity)
            .remove::<DashKnock>()
            .queue(crate::making::stop)
            .insert(knock.0);
    }
}

/// Gives each creature's mind whether it bears a name of its own
/// (`opensacred_rules::minds::Mind::named`, its key `+0x3C`): a `CreateNPC`'s name of the prefix
/// `res:`, or a fill's rule's or a `SetGroupState`'s key ([`crate::npcs::Called`]).
fn names(
    mut creatures: Query<(
        &mut Mind,
        Option<&crate::npcs::ScriptName>,
        Has<crate::npcs::Called>,
    )>,
) {
    for (mut mind, script, called) in &mut creatures {
        let named = called || script.is_some_and(|name| name.0.starts_with("res:"));
        if mind.named != named {
            mind.named = named;
        }
    }
}

/// Delayed event `0x214` / AI state 13 weapon recovery after melee disarming
/// (`0x4EA7DD`–`0x4EA855`, `0x531D23`; docs/re/ai.md, "The writers of bit 0"): waits
/// `minds::DISARM_RECOVERY_DELAY` (2 s), then either moves slot 13 into empty slot 12 (AI state
/// 13 sub-state 4) or sets `+0x1F4` bit 0 and walks back to pick up `item` (sub-state 0).
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub(crate) struct DisarmRecovery {
    /// Virtual seconds remaining before event `0x214` fires.
    pub(crate) delay: f32,
    /// Thrown ground item entity to recover if slot 13 is not moved into empty slot 12.
    pub(crate) item: Entity,
    /// Whether event `0x214` has fired and the creature is walking to recover `item`.
    pub(crate) walking: bool,
}

impl DisarmRecovery {
    /// Queues a 2,000 ms delayed `0x214` recovery event for `item` (`0x4EA7DD`–`0x4EA855`).
    pub(crate) fn pending(item: Entity) -> Self {
        Self {
            delay: minds::DISARM_RECOVERY_DELAY,
            item,
            walking: false,
        }
    }
}

/// Marker held while a disarmed creature is actively walking in AI state 13 sub-state 0 to pick
/// up its thrown weapon (`0x531D23`), keeping [`pursue`] from overwriting its walk.
#[derive(Component)]
pub(super) struct RecoveringWeapon;

/// Advances delayed `0x214` weapon recovery (`0x531D23`; docs/re/ai.md, "The writers of bit 0"):
/// after 2 s moves slot 13 to empty slot 12, or sets `+0x1F4` bit 0 and walks to pick up the
/// thrown weapon, re-equipping it once within [`minds::DISARM_PICKUP_REACH`].
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn recover_weapon(
    mut commands: Commands,
    time: Res<Time<Virtual>>,
    tables: Option<Res<crate::drops::Tables>>,
    mut creatures: Query<
        (
            Entity,
            &mut DisarmRecovery,
            &Transform,
            &InTheWay,
            &mut Mind,
            &crate::npcs::Arms,
            Option<&Walk>,
        ),
        Without<crate::npcs::Dies>,
    >,
    items: Query<(
        &Transform,
        &crate::drops::Lying,
        Option<&crate::drops::Flying>,
    )>,
) {
    let dt = time.delta_secs();
    for (entity, mut recovery, at, way, mut mind, arms, walk) in &mut creatures {
        if !recovery.walking {
            recovery.delay -= dt;
            if recovery.delay > 0.0 {
                continue;
            }
            match minds::disarm_recovery(arms.left().is_some(), arms.right().is_some()) {
                minds::DisarmRecovery::SwapRightToLeft => {
                    if let Some((item, values)) = arms.right() {
                        commands
                            .entity(entity)
                            .remove::<(DisarmRecovery, RecoveringWeapon)>()
                            .insert(Rearms::move_right_to_left(item, values));
                    } else {
                        commands
                            .entity(entity)
                            .remove::<(DisarmRecovery, RecoveringWeapon)>();
                    }
                    continue;
                }
                minds::DisarmRecovery::RecoverDropped => {
                    mind.thinks.wake_for_recovery();
                    recovery.walking = true;
                    commands.entity(entity).insert(RecoveringWeapon);
                }
            }
        }
        let Ok((item_at, lying, flying)) = items.get(recovery.item) else {
            commands
                .entity(entity)
                .remove::<(DisarmRecovery, RecoveringWeapon)>();
            continue;
        };
        let distance = (item_at.translation - at.translation).xz().length();
        if flying.is_none() && distance <= minds::DISARM_PICKUP_REACH {
            let values = lying
                .dropped
                .values
                .or_else(|| tables.as_deref().map(|t| t.values(&lying.dropped)));
            let rearm = tables
                .as_deref()
                .and_then(|tables| {
                    let category = tables.category(lying.dropped.item);
                    let kind = Some(tables.weapon_kind(lying.dropped.item));
                    Rearms::equip_picked(
                        lying.dropped.item,
                        category,
                        kind,
                        values,
                        (arms.left().is_some(), arms.right().is_some()),
                    )
                })
                .unwrap_or_else(|| {
                    let left = arms.right().is_some() && arms.left().is_none();
                    Rearms::equip_hand(lying.dropped.item, left, values)
                });
            commands
                .entity(entity)
                .remove::<(Walk, DisarmRecovery, RecoveringWeapon)>()
                .insert(rearm);
            commands.entity(recovery.item).despawn();
        } else if walk.is_none() {
            commands
                .entity(entity)
                .insert(Walk::to(item_at.translation, way.level, mind.speed));
        }
    }
}

/// The struck creatures' answers to the tick's hits, in the order of the original's handler of a
/// strike's event: the strikes at a group's members noted as they come ([`note_hits`]), the
/// tail's turn on the attacker ([`turn_on_attackers`], `0x535A72`–`0x535C45`), a swooping flyer's
/// fall that the turn makes ([`swoop_falls`], `0x535C89`–`0x535D89`), the groups' alarms of the
/// strikes resolved, the death's or the tail's ([`raise_alarms`]), and the run off
/// ([`run_off`]).
fn struck_answers() -> bevy::ecs::schedule::ScheduleConfigs<bevy::ecs::system::ScheduleSystem> {
    (
        note_hits,
        turn_on_attackers,
        swoop_falls,
        raise_alarms,
        run_off,
    )
        .chain()
}

impl Plugin for AiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Minds>()
            .init_resource::<Alarmings>()
            .init_resource::<Daemon>()
            .init_resource::<FightRules>()
            .add_systems(
                Update,
                (
                    open, names, sight, think, aside, gaits, behave, reaim, pursue, face,
                )
                    .chain()
                    .in_set(Thinks)
                    .after(crate::crowd::gather)
                    .after(crate::crowd::look)
                    .in_set(Step::Crowd)
                    .run_if(crate::frame::ticked),
            )
            .add_systems(Update, recover_weapon.in_set(Step::Crowd).before(think))
            .add_systems(
                Update,
                struck_answers()
                    .in_set(Step::Crowd)
                    .in_set(crate::frame::Unpaused)
                    .before(think),
            )
            .add_message::<SwoopPassed>()
            .add_message::<Push>()
            .add_systems(Update, take_pushes.in_set(Step::Crowd).after(pursue))
            .add_systems(
                Update,
                pass_terror
                    .after(pursue)
                    .in_set(Step::Crowd)
                    .run_if(crate::frame::ticked),
            )
            .add_systems(Update, face_shooed.in_set(Step::Crowd).after(behave))
            .add_systems(
                Update,
                dash_knocks
                    .after(crate::hit_clips::ask)
                    .before(Step::Sectors),
            )
            .add_systems(
                OnExit(crate::game::AppState::InGame),
                |mut alarmings: ResMut<Alarmings>| alarmings.0.clear(),
            );
    }
}

mod behaviours;
mod houses;
mod partners;
mod pursuit;
mod struck;
#[cfg(test)]
pub(crate) mod tests;
