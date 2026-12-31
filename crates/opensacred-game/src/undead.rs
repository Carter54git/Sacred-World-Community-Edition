//! The undead that rise again (#1199, `opensacred_rules::undead`; docs/re/fight.md, "The undead
//! that rise again"): a magic skeleton or an undead goblin that falls to a strike, not risen yet
//! nor a boss or a champion, rises in most cases (`0x52E590` at `0x532BD6`), its first death
//! giving no drop, no experience and no kill; it lies 4 s and stands again where it fell with a
//! half, a third or a quarter of its most health, and its next death is its last
//! (`0x53ECA0`'s cases 3 and 5). A magic skeleton that rises drains a lower killer's health as it
//! falls. A skeleton warrior that rises changes its type as it falls, the body of the new type,
//! an arm or the head lost, playing its dying clip in its place, until its last death (#1260).
//! At its last death a creature of the class 5 plays no dying clip: the magic skeletons and the
//! undead goblins burn away a moment later, `DIEFLAMES` at them, the skeleton warriors, the
//! zombies 33 and 34 and the ghouls 36 and 50 burst at once with `CHAR_SPLASH`, and the others
//! vanish; the fire ghoul burns away once its clip has played (`0x541653`'s cases). Their
//! bodies are hidden. A ring rises about an undead that stands again and a dust leaves a corpse
//! that vanishes (781's variants 3 and 4, `puffs`, #1261); the burning ones' flames are the
//! effect 856's (`fx::last_burning`, #1262); a skeleton warrior that loses its head throws it off,
//! an item that lies where it lands (#1202). A burst makes its cloud in its gib set's colour
//! (#1264), and under `[gameplay] violence` its body parts and its blood (`body_parts`, #1935);
//! an arm that a warrior loses shows no bone, as in the original (#3082). A body
//! hidden so, or one that vanishes as it has lain its time (`bodies`, #2501), goes 25, 10 or 7 s
//! after its death by the options' detail (`0x553DC0`, #2352), unless its flags' `LIES_ON`, a
//! death's function or a dialogue holds it.

use crate::buildings::Layered;
use bevy::prelude::*;
use opensacred_rules::particles;
use opensacred_rules::undead::{self, End, LIES, LIES_ON, RISEN};

use crate::ai::Mind;
use crate::crowd::InTheWay;
use crate::fight::{Health, Rank};
use crate::frame::{Playing, Step};
use crate::npcs::{Corpse, Dies, Npc, OnDeath, ScriptName, Talk, Trades};
use crate::sfx::{DIES_IN_FLAMES, Of, Play, PlayAt, Roll, SPLASH};
use crate::spawning::Rng;
use crate::terrain::{Heights, Level};

/// An undead that lies dead before it rises ([`rise`]): whether it was hostile to the hero, the
/// seconds it still lies, and the type that a skeleton warrior changes into as it falls.
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Rises {
    hostile: bool,
    lies: f32,
    into: Option<u32>,
}

impl Rises {
    /// The type that a skeleton warrior changes into as it falls ([`change`]).
    pub fn changes_into(&self) -> Option<u32> {
        self.into
    }

    /// A hostile undead's rising after 4 s, into the type `into` where it changes, for the tests
    /// of other modules.
    #[cfg(test)]
    pub(crate) fn of(into: Option<u32>) -> Self {
        Self {
            hostile: true,
            lies: 4.0,
            into,
        }
    }
}

/// An undead at its last death, the seconds before it burns away ([`burn`]).
#[derive(Component, Clone, Copy, Debug)]
struct Burns(f32);

/// An undead's state of its death as a save keeps it (#3762): its rising, or the seconds before
/// it burns away.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum SavedUndead {
    Rises(Rises),
    Burns(f32),
}

/// The undead's state of the dead creature `entity`, if any.
pub(crate) fn saved(world: &World, entity: Entity) -> Option<SavedUndead> {
    world
        .get::<Rises>(entity)
        .map(|rises| SavedUndead::Rises(*rises))
        .or_else(|| {
            world
                .get::<Burns>(entity)
                .map(|burns| SavedUndead::Burns(burns.0))
        })
}

/// Gives a loaded save's body its undead's state again.
pub(crate) fn again(creature: &mut EntityWorldMut<'_>, saved: SavedUndead) {
    match saved {
        SavedUndead::Rises(rises) => {
            creature.insert(rises);
        }
        SavedUndead::Burns(left) => {
            creature.insert(Burns(left));
        }
    }
}

/// A fire ghoul that burns away once its dying clip has played ([`burn_after_clip`]).
#[derive(Component, Clone, Copy, Debug)]
struct BurnsAfterClip;

/// A creature at its last death whose body is hidden, the seconds left before it is destroyed
/// ([`destroy`]).
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct Destroyed(pub(crate) f32);

/// A creature of any class that bursts as it lies dead ([`last`]), with its head's and its arms'
/// parts beside the rest (`0x4E8DA0(1, 2)`): the corpse of a tentacle's (`0x53382F`, #2104), or
/// a whole skeleton warrior whose rise's roll at a strike's death failed ([`Fate::Bursts`]).
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct Bursts;

/// What a strike's death makes of its creature by its rolls ([`rolls`]).
#[derive(Clone, Copy, Debug)]
pub enum Fate {
    /// It rises again.
    Rises(Rises),
    /// Its roll failed, the whole skeleton warrior, which bursts at once at its type's switch
    /// (`opensacred_rules::undead::bursts_whole`, [`Bursts`], #4397).
    Bursts,
    /// It dies, its last death where it is of the class 5.
    Dies,
}

impl Fate {
    /// Its rising, where it rises again.
    pub fn rises(self) -> Option<Rises> {
        match self {
            Self::Rises(rises) => Some(rises),
            Self::Bursts | Self::Dies => None,
        }
    }

    /// Its fate at the kill of a killer under the tentacles' effect, `tentacled`, which bursts it
    /// at once (`spells::kills`, `0x53382F`): a rise rolled is its last death, its rewards given
    /// (docs/decisions/fight.md, "The undead's death under the tentacles is its last").
    pub fn last_under_tentacles(self, tentacled: bool) -> Self {
        match self {
            Self::Rises(_) if tentacled => Self::Dies,
            fate => fate,
        }
    }
}

/// An undead that a bonus against the undead marked (`+0x2B7` bit `0x80`; `fight` marks it,
/// `opensacred_rules::fight::marks_undead`, #3385): the chance of its rise halved ([`rolls`]),
/// kept as it goes with its sector and in the saves (`npcs`), and as it rises or changes its type
/// ([`remake`]).
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Marked;

/// The undead's dice for the health they rise with and the sparks they burn away in.
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x1199))
    }
}

/// The [`Fate`] of `mind`'s creature of `rank` falling to a strike (`plain`: of the record's kind
/// 0): whether it rises again, by a roll of `R(0, 100)` on `dice`, and, a skeleton warrior, the type it changes
/// into, by two draws (`opensacred_rules::undead::change_faces`: `rand() % 3` each, the
/// headless 112's first at even odds): a magic skeleton or an undead goblin not risen yet and
/// neither a boss nor a champion, which its first fight marks as a rise does (`0x532E5A`,
/// `0x532E8D`), or a skeleton warrior of any rank that has a part to lose (`0x532E3C`'s cases,
/// #1260, none of which tests the mark, #3386); never where its killer is `banished`,
/// under a purple potion's effect (#1353); the chance cut by the hero's `sets` where it kills
/// (`set_bonuses::Stats::rising`, #1727); and never where the killer's exorcism of the value and
/// the parameters `exorcism` lays it to rest for good first (`undead::exorcised`, a roll of
/// `R(0, 99)`, #1727's M20). Before the sets cut it, the chance is halved where the fire's part of
/// the killing `blow`, its whole damage and its fire's part, wins its roll, drawn first
/// (`undead::fire_halves`), and again where the dead is [`Marked`] (`undead::halved`, #3385). The
/// fire's and the exorcism's rolls are drawn for those types alone (docs/decisions/fight.md, "The
/// undead's dice drawn only for a type that may rise"). A whole skeleton warrior whose roll fails
/// bursts at once ([`Fate::Bursts`]); one laid to rest by the exorcism dies as the others.
pub fn rolls(
    dice: &mut Rng,
    mind: &Mind,
    rank: Rank,
    (plain, banished, marked): (bool, bool, bool),
    blow: (u32, u32),
    (sets, exorcism): (
        Option<&opensacred_rules::set_bonuses::Stats>,
        (f32, [f32; 3]),
    ),
) -> Fate {
    let kind = mind.creature;
    let warrior = undead::warrior(kind);
    if !(warrior || rank == Rank::Common && undead::rises(kind) && mind.flags & RISEN == 0) {
        return Fate::Dies;
    }
    let fire = undead::fire_halves(blow.0, blow.1, dice);
    let chance = undead::halved(undead::chance(plain, banished), (fire, marked));
    let chance = sets.map_or(chance, |sets| sets.rising(chance));
    let (value, params) = exorcism;
    // Laid to rest, it jumps past its type's switch (`0x532D39`–`0x532E36`).
    if undead::exorcised(value, params, dice.below(undead::EXORCISM_FACES)) {
        return Fate::Dies;
    }
    if !undead::rolls(dice.below(101), chance) {
        return if undead::bursts_whole(kind) {
            Fate::Bursts
        } else {
            Fate::Dies
        };
    }
    let into = if warrior {
        let [first, second] = undead::change_faces(kind);
        let Some(into) = undead::changes(kind, [dice.below(first), dice.below(second)]) else {
            return Fate::Dies;
        };
        Some(into)
    } else {
        None
    };
    Fate::Rises(Rises {
        hostile: mind.hostile(),
        lies: LIES,
        into,
    })
}

/// A magic skeleton `skeleton` of the type `kind` and of the level `level` on bronze's scale
/// (`0x5522D0`) that rises drains `killer` of the level `by` (`0x532E8D`,
/// `opensacred_rules::undead::drained`) by its health as it stands after the strike, and where
/// that drains any, draws its beam from it (`0x533029`, `beams`, #1263).
pub fn drain(
    commands: &mut Commands,
    (killer, skeleton): (Entity, Entity),
    (kind, level): (u32, u32),
    by: u32,
) {
    commands.queue(move |world: &mut World| {
        let Some(mut health) = world.get_mut::<Health>(killer) else {
            return;
        };
        let drained = undead::drained(kind, level, by, health.current);
        if drained == 0 {
            return;
        }
        health.current -= drained;
        info!("undead: the {kind} of level {level} drains {killer} of {drained}");
        crate::beams::lay_in(
            world,
            (
                crate::beams::End::spine(killer),
                crate::beams::End::spine(skeleton),
            ),
            opensacred_rules::particles::DRAIN_BEAM,
        );
    });
}

/// Each undead that lies its time stands again ([`stand`]), once its dying clip has played: 4 s
/// after its death, sooner where its stamp was put back beside a soulcatcher, as soon as its clip
/// ends at the detail 2 (`crate::bodies::PutBack`, #3387; docs/re/fight.md, "The bodies' end").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn rise(
    mut commands: Commands,
    time: Res<Time>,
    mut lying: Query<
        (
            Entity,
            &mut Rises,
            (Option<&crate::bodies::PutBack>, Option<&Npc>, Option<&Dies>),
        ),
        (With<Corpse>, Without<crate::sectors::OffTimer>),
    >,
    players: Query<&AnimationPlayer>,
) {
    for (corpse, mut rises, (put_back, npc, dies)) in &mut lying {
        rises.lies -= time.delta_secs();
        if rises.lies > crate::bodies::PutBack::of(put_back) {
            continue;
        }
        let played = match (npc, dies) {
            (Some(npc), Some(dies)) => crate::npcs::dying_ended(npc, dies, &players),
            _ => true,
        };
        if !played {
            continue;
        }
        let hostile = rises.hostile;
        commands.entity(corpse).remove::<Rises>();
        commands.queue(move |world: &mut World| stand(world, corpse, hostile));
    }
}

/// Makes a creature of the type `kind` and the level `level`, hostile as `hostile`, where `old`
/// stands on the level `on`, facing its way, with `old`'s names, dialogue, trades and death's
/// functions, and takes `old` away, its look lingering until the one made shows
/// (`models::linger`): the creatures made, none where `old` is gone. Its place and facing are the
/// original's object's, which rises, changes its type or is raised itself (docs/re/fight.md, "The
/// undead that rise again"; docs/re/arts.md, "The creatures' own spells"; #4938). Where it is the
/// `same` object as `old`, an undead that rises or changes its type (`0x541E8D`, `0x532E3C`) or a
/// dead raised by the black magicians (`0x523220`), it keeps `old`'s rank, most health, flags
/// word, mark ([`Marked`]) and items too, as the original's object keeps its own (#3386, #3385).
pub(crate) fn remake(
    world: &mut World,
    old: Entity,
    (kind, level, hostile): (u32, u32, bool),
    (on, same): (Level, bool),
) -> Vec<Entity> {
    Remade::of(world, old, (kind, level, hostile), (on, same))
        .map_or_else(Vec::new, |remade| remade.make(world))
}

/// A creature to be made in the place of another ([`remake`]): what it is made as, where the one
/// it replaces stood, and what it keeps of it.
pub(crate) struct Remade {
    /// The one it replaces, taken away as it is made.
    old: Entity,
    /// What it is made as: its type, level, rank, side, cell and floor.
    pub(crate) request: crate::npcs::Spawn,
    /// Where `old` stood in its cell and its way.
    stood: Transform,
    /// `old`'s names, dialogue, trades and death's functions.
    kept: (
        Option<ScriptName>,
        Option<Talk>,
        Option<Trades>,
        Option<OnDeath>,
    ),
    /// What `old` keeps of itself, where the one made is the same object.
    itself: Option<Itself>,
    /// What `old` holds and wears, where the one made is the same object.
    pub(crate) carried: Option<crate::npcs::KeptItems>,
}

impl Remade {
    /// What a creature of the type `kind` and the level `level`, hostile as `hostile`, is made as
    /// in the place of `old` on the level `on`, and what it keeps of `old`, the more where it is
    /// the `same` object ([`remake`]); none where `old` is gone.
    pub(crate) fn of(
        world: &mut World,
        old: Entity,
        (kind, level, hostile): (u32, u32, bool),
        (on, same): (Level, bool),
    ) -> Option<Self> {
        let stood = world.get::<Transform>(old).copied()?;
        let at = stood.translation;
        let heights = world.get_resource::<Heights>()?;
        let floor = heights.floor(on).map_or(0, |(_, floor)| i32::from(floor));
        let (x, y) = crate::paths::cell_of(at.x, at.z);
        let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
            return None;
        };
        let kept = (
            world.get::<ScriptName>(old).cloned(),
            world.get::<Talk>(old).cloned(),
            world.get::<Trades>(old).copied(),
            world.get::<OnDeath>(old).cloned(),
        );
        let itself = same.then(|| itself(world, old));
        // What it holds and wears, kept as its object is in the original, given back to the one
        // made in place of its type's (#3402, #3477).
        let carried = same.then(|| crate::npcs::KeptItems::of(world, old));
        let request = crate::npcs::Spawn {
            creature: kind,
            cells: vec![(x, y)],
            floor,
            level: Some(level),
            rank: itself.map_or(Rank::Common, |itself| itself.rank),
            hostile: Some(hostile),
            immortal: false,
            roams: false,
            heading: None,
            items: Vec::new(),
        };
        Some(Self {
            old,
            request,
            stood,
            kept,
            itself,
            carried,
        })
    }

    /// Makes the creature and takes `old` away ([`remake`]): the creatures made.
    pub(crate) fn make(self, world: &mut World) -> Vec<Entity> {
        let Self {
            old,
            request,
            stood,
            kept,
            itself,
            carried,
        } = self;
        let kind = request.creature;
        crate::models::keep_look(world, old);
        let made = match world.run_system_cached_with(crate::npcs::spawn_creatures, request) {
            Ok(Ok(made)) => made,
            Ok(Err(e)) => {
                warn!("undead: no {kind} in the place of {old}: {e}");
                crate::models::linger(world, old, None);
                return Vec::new();
            }
            Err(e) => {
                warn!("undead: no {kind} in the place of {old}: {e}");
                crate::models::linger(world, old, None);
                return Vec::new();
            }
        };
        crate::models::linger(world, old, made.first().copied());
        for &entity in &made {
            if let Some(carried) = &carried {
                carried.give(world, entity);
            }
            let Ok(mut new) = world.get_entity_mut(entity) else {
                continue;
            };
            // Where `old` stood in its cell and its way, from which it rose: the made one is made
            // on its cell's centre, facing its placement's way.
            if let Some(mut transform) = new.get_mut::<Transform>() {
                transform.translation = stood.translation;
                transform.rotation = stood.rotation;
            }
            let (name, talk, trades, on_death) = kept.clone();
            if let Some(name) = name {
                new.insert(name);
            }
            if let Some(talk) = talk {
                new.insert(talk);
            }
            if let Some(trades) = trades {
                new.insert(trades);
            }
            if let Some(on_death) = on_death {
                new.insert(on_death);
            }
            let Some(itself) = itself else {
                continue;
            };
            if let (Some(most), Some(mut health)) = (itself.most, new.get_mut::<Health>()) {
                health.current = most;
                health.most = most;
            }
            if let (Some(flags), Some(mut mind)) = (itself.flags, new.get_mut::<Mind>()) {
                mind.flags = flags;
            }
            if itself.marked {
                new.insert(Marked);
            }
        }
        made
    }

    /// The most health it keeps of the one it replaces, where it is the same object.
    #[cfg(test)]
    pub(crate) fn most(&self) -> Option<u32> {
        self.itself.and_then(|itself| itself.most)
    }
}

/// What an undead keeps of itself as it rises or changes its type, or a dead as the black
/// magicians raise it ([`remake`]): its rank, its most health, its flags word, the last its mind's
/// while it lives, else its body's, and the mark of a bonus against the undead ([`Marked`],
/// #3385).
#[derive(Clone, Copy, Debug)]
struct Itself {
    rank: Rank,
    most: Option<u32>,
    flags: Option<u32>,
    marked: bool,
}

/// What `old` keeps of itself ([`Itself`]).
fn itself(world: &World, old: Entity) -> Itself {
    Itself {
        rank: world
            .get::<crate::fight::Ranked>(old)
            .map_or(Rank::Common, |ranked| ranked.0),
        most: world.get::<Health>(old).map(|health| health.most),
        flags: world
            .get::<Mind>(old)
            .map(|mind| mind.flags)
            .or_else(|| world.get::<Corpse>(old).map(|corpse| corpse.flags)),
        marked: world.get::<Marked>(old).is_some(),
    }
}

/// Raises the undead `corpse` (`0x541E8D`, `0x541A0D`): the corpse goes and a creature of its
/// type and level stands on its cell, hostile as it was, with its names, its dialogue, its trades
/// and its death's functions, a half, a third or a quarter of its most health and the mark that
/// its next death is its last; a ring rises about it (781's variant 3, `puffs`, #1261). It
/// fades from the pose its body lay in into its standing clip ([`crate::npcs::Lay`], #4411).
fn stand(world: &mut World, corpse: Entity, hostile: bool) {
    let (Some(dead), Some(level)) = (
        world.get::<Corpse>(corpse).copied(),
        world.get::<Health>(corpse).map(|health| health.level),
    ) else {
        return;
    };
    let lay = world
        .get::<Npc>(corpse)
        .zip(world.get::<Dies>(corpse))
        .and_then(|(npc, dies)| npc.dying_slot(dies.choice));
    for entity in remake(
        world,
        corpse,
        (dead.creature, level, hostile),
        (dead.level, true),
    ) {
        let roll = world
            .get_resource_mut::<Dice>()
            .map_or(0, |mut dice| dice.0.below(3));
        let Ok(mut risen) = world.get_entity_mut(entity) else {
            continue;
        };
        if let Some(mut mind) = risen.get_mut::<Mind>() {
            mind.flags |= RISEN;
            mind.wake();
        }
        // Woken as it rises, its sight running where it sees the hero (`0x541A8F`, #3149).
        risen.insert(crate::ai::Woken);
        if let Some(slot) = lay {
            risen.insert(crate::npcs::Lay(slot));
        }
        if let Some(mut health) = risen.get_mut::<Health>() {
            health.current = undead::risen_health(health.most, roll).max(1);
            info!(
                "undead: {corpse}, a {}, rises as {entity} at {}/{}",
                dead.creature, health.current, health.most
            );
        }
        if let Some(at) = risen.get::<Transform>().map(|at| at.translation) {
            crate::puffs::spawn_in(
                world,
                particles::rise_ring(),
                at,
                crate::puffs::On::Follows(entity),
            );
        }
    }
}

/// Changes the skeleton warrior `fallen`, which falls and `rises`, into the type of the change
/// (`0x532E3C`'s cases 0 and 2 to 5, #1260): a body of that type, which lacks an arm or the head,
/// takes its place on its cell and plays the dying clip that `npcs::die` rolls (a death at a
/// creature's hands where `by_creature`), to lie and rise as [`rise`] raises it; a head
/// it loses it throws off as an item of damages rolled by its level (`0x550580`, `undead::HEAD`,
/// `crate::drops::fling_head`), from its place (**hypothesis** for its neck's point); an arm's bone
/// the original never makes whole, an object of no model that nothing draws (#3082).
pub fn change(world: &mut World, fallen: Entity, rises: Rises, by_creature: bool) {
    let Some(into) = rises.into else {
        return;
    };
    let (Some(level), Some(on)) = (
        world.get::<Health>(fallen).map(|health| health.level),
        world.get::<InTheWay>(fallen).map(|way| way.level),
    ) else {
        return;
    };
    let kind = world.get::<Mind>(fallen).map_or(0, |mind| mind.creature);
    if undead::loses_head(kind, into)
        && let Some(at) = world.get::<Transform>(fallen).map(|at| at.translation)
    {
        info!("undead: {fallen}, a {kind}, throws off its head");
        if let Err(e) = world.run_system_cached_with(crate::drops::fling_head, (level, at, on)) {
            warn!("undead: no head thrown off: {e}");
        }
    }
    // An arm lost lets its hand's item go, as a disarming throws it (`0x550580`, #3402).
    let coin = world.resource_mut::<Dice>().0.below(2);
    if let Some(slot) = undead::arm_lost(kind, into, coin) {
        crate::npcs::throw_hand(world, fallen, slot);
    }
    // A burst its kill gave it, under the tentacles, is its new body's, which never lies
    // (docs/re/fight.md, "The kill under the tentacles").
    let bursts = world
        .get_entity_mut(fallen)
        .is_ok_and(|mut fallen| fallen.take::<Bursts>().is_some());
    for entity in remake(world, fallen, (into, level, rises.hostile), (on, true)) {
        let Ok(mut changed) = world.get_entity_mut(entity) else {
            continue;
        };
        if let Some(mut health) = changed.get_mut::<Health>() {
            health.current = 0;
        }
        let mut dies = if by_creature {
            Dies::by_creature()
        } else {
            Dies::default()
        };
        dies.rises = true;
        changed.insert((dies, rises));
        if bursts {
            changed.insert(Bursts);
        }
        info!("undead: {fallen}, a {kind}, falls as {entity}, a {into}");
    }
}

/// What becomes of each creature of the class 5 that lies at its last death (`0x541653`'s cases,
/// #1260): an undead that rises burns away a moment later ([`burn`]), a skeleton warrior, a
/// zombie or a ghoul bursts at once, with `CHAR_SPLASH` at it (`0x4E8DA0`), and any other
/// vanishes at once in a dust that leaves its vertices (781's variant 4, `bodies::ends`,
/// #1261); the fire ghoul burns away once its clip has played ([`burn_after_clip`]). One that
/// rises lies on. A creature of any class that [`Bursts`] bursts as they do, in its type's gib
/// set's colour, one that would rise too.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn last(
    mut commands: Commands,
    lying: Query<
        (
            Entity,
            &Corpse,
            &Dies,
            &GlobalTransform,
            (
                Has<Bursts>,
                Option<&crate::bodies::PutBack>,
                Option<&OnDeath>,
                Has<Talk>,
            ),
        ),
        Added<Corpse>,
    >,
    settings: Option<Res<crate::settings::Settings>>,
    (mut sounds, gibs, mut thrown): (
        MessageWriter<Play>,
        Option<Res<crate::blood_fountains::Gibs>>,
        MessageWriter<crate::body_parts::Burst>,
    ),
) {
    for (entity, corpse, dies, at, (bursts, put_back, on_death, talks)) in &lying {
        let held = talks || on_death.is_some_and(|on_death| on_death.0.holds());
        if bursts {
            let set = gibs.as_ref().map_or(0, |gibs| gibs.of(corpse.creature));
            burst(
                &mut commands,
                (&mut sounds, &mut thrown),
                (entity, corpse, at),
                (set, 2),
                held,
            );
            continue;
        }
        if dies.rises {
            continue;
        }
        // Destroyed so long after the death, its stamp put back beside a soulcatcher (#3387).
        let destroyed = Destroyed(
            undead::destroyed_after(crate::settings::detail(settings.as_deref()))
                - crate::bodies::PutBack::of(put_back),
        );
        if corpse.creature == undead::FIRE_GHOUL {
            // A fire ghoul kept by `LIES_ON` (`0x2000`, `0x53ECA0`, `0x542A14`) lies on without
            // burning away.
            if corpse.flags & LIES_ON != 0 {
                commands.entity(entity).insert(destroyed);
                debug!("undead: {entity}, a fire ghoul, lies on");
            } else {
                commands.entity(entity).insert((BurnsAfterClip, destroyed));
            }
            continue;
        }
        if corpse.class != undead::CLASS {
            continue;
        }
        commands.entity(entity).insert(destroyed);
        match undead::end(corpse.creature) {
            // A corpse kept (its flags' `LIES_ON`) burns not, and lies on (docs/re/fight.md, "The
            // undead that rise again", #4397).
            End::Burns if corpse.flags & LIES_ON != 0 => {
                debug!("undead: {entity}, a {}, lies on", corpse.creature);
            }
            End::Burns => {
                // At its first tick of lying, whose case burns it (seen: 0.23 to 0.33 s after the
                // kill).
                commands
                    .entity(entity)
                    .insert(Burns(undead::FIRST_LYING_TICK));
            }
            End::Bursts => {
                let set = undead::gib_set(corpse.creature);
                burst(
                    &mut commands,
                    (&mut sounds, &mut thrown),
                    (entity, corpse, at),
                    (set, 1),
                    held,
                );
            }
            End::Vanishes => {
                debug!("undead: {entity}, a {}, vanishes", corpse.creature);
                crate::bodies::ends(
                    &mut commands,
                    entity,
                    at.translation(),
                    particles::BodyEnd::Dust,
                );
                gone(&mut commands, entity);
            }
        }
    }
}

/// The points that a corpse's sparks leave as it burns, in the frame of a burst at `origin`
/// (`puffs::local`): its model's skinned vertices as last posed, every `⌊V/500⌋`th, as the 856's
/// burst takes them (`0x796E86`, `0x44FC30`; `vertices::ModelPoints::picked`, #2859), else its
/// root.
fn sparks_from(
    corpse: Entity,
    origin: Vec3,
    (shapes, meshes): (&crate::vertices::ModelPoints, &Assets<Mesh>),
) -> Vec<[f32; 3]> {
    let points: Vec<[f32; 3]> = shapes
        .picked(corpse, meshes)
        .into_iter()
        .map(|point| crate::puffs::local(point, origin))
        .collect();
    // A model not loaded yet bursts the whole count at its place.
    if points.is_empty() {
        vec![[0.0; 3]; particles::GENERIC_PARTICLES]
    } else {
        points
    }
}

/// Bursts a corpse at once (`0x4E8DA0`): its cloud in its gib set `set`'s colour (809) and
/// `CHAR_SPLASH` at it, and under the violence its `parts` and its blood decal (`body_parts`).
/// Where `held` (a dialogue or a script holds it, `0x4E9869`), the body stays visible and lies on,
/// rising where a rise was rolled; else it is hidden and destroyed at once (`0x4E989D`), never to
/// rise.
fn burst(
    commands: &mut Commands,
    (sounds, bursts): (
        &mut MessageWriter<Play>,
        &mut MessageWriter<crate::body_parts::Burst>,
    ),
    (entity, corpse, at): (Entity, &Corpse, &GlobalTransform),
    (set, parts): (u8, u8),
    held: bool,
) {
    debug!("undead: {entity}, a {}, bursts", corpse.creature);
    bursts.write(crate::body_parts::Burst {
        at: at.translation(),
        level: corpse.level,
        set,
        parts,
    });
    crate::puffs::spawn(
        commands,
        particles::burst_cloud(particles::burst_colour(set)),
        at.translation(),
        crate::puffs::On::Level(corpse.level),
    );
    sounds.write(Play {
        sound: Of::Id(SPLASH),
        at: Some(entity),
        rate: (0.5, Roll::None),
    });
    if held {
        commands.entity(entity).remove::<Bursts>();
        return;
    }
    gone(commands, entity);
    commands
        .entity(entity)
        .remove::<Rises>()
        .insert(Destroyed(0.0));
}

/// Bursts a living creature of the type `creature` that stands at `at` on `level`, as a
/// `DelNPC` of the tag `0x51` does (`0x4E8DA0(1, 2)` at `0x49809C`; docs/re/fight.md, "The
/// senders of the event 9"): its cloud in its type's gib set's colour (809) and `CHAR_SPLASH`
/// there, and under the violence its parts and its blood decal (`body_parts`). Its body is the
/// caller's to take away, with no death.
pub(crate) fn burst_living(world: &mut World, at: Vec3, creature: u32, level: Level) {
    let set = world
        .get_resource::<crate::blood_fountains::Gibs>()
        .map_or(0, |gibs| gibs.of(creature));
    debug!("undead: a {creature} bursts living at {at}");
    world.write_message(crate::body_parts::Burst {
        at,
        level,
        set,
        parts: 2,
    });
    crate::puffs::spawn_in(
        world,
        particles::burst_cloud(particles::burst_colour(set)),
        at,
        crate::puffs::On::Level(level),
    );
    world.write_message(PlayAt {
        sound: Of::Id(SPLASH),
        point: at,
        rate: (0.5, Roll::None),
        factor: 1.0,
    });
}

/// Hides the body of `entity` and leaves no corpse to raise (`+0x14` bit `0x10000000`, out of
/// its sector's lists).
pub(crate) fn gone(commands: &mut Commands, entity: Entity) {
    commands
        .entity(entity)
        .remove::<(Burns, BurnsAfterClip, Corpse)>()
        .insert(Visibility::Hidden);
}

/// The burning of a creature at its last death (`0x53ECA0`'s cases 3 to 5, #1262): its 856 by
/// its type's variant, the goblins' red sparks from its vertices drawn over it (`puffs`, a light
/// of 100) or the
/// ghoul's and the skeletons' flames over a scorch at its place (`fx::last_burning`); then `DIEFLAMES` at
/// it.
fn burn_out(
    commands: &mut Commands,
    (entity, creature, at, layered): (Entity, u32, Vec3, Option<Layered>),
    shapes: (&crate::vertices::ModelPoints, &Assets<Mesh>),
    (sounds, dice): (&mut MessageWriter<Play>, &mut Dice),
) {
    match particles::burn_variant(creature) {
        Some(0) => {
            let points = sparks_from(entity, at, shapes);
            crate::puffs::spawn_over(
                commands,
                particles::generic_sparks(&points, particles::BURN_SPARKS, &mut dice.0),
                at,
                entity,
            );
        }
        Some(variant) => crate::fx::last_burning(commands, variant, at, layered),
        None => {}
    }
    sounds.write(Play {
        sound: Of::Id(DIES_IN_FLAMES),
        at: Some(entity),
        rate: (0.5, Roll::None),
    });
}

/// Burns each undead away whose moment came (`0x542015`, `0x541B95`): its burning ([`burn_out`])
/// and its body gone ([`gone`]), unless a death's function still stands for it or it has a
/// dialogue, which keep its body shown where it lies (#4397).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn burn(
    mut commands: Commands,
    time: Res<Time>,
    mut burning: Query<(
        Entity,
        &mut Burns,
        &Corpse,
        &GlobalTransform,
        Option<&Layered>,
        (Option<&OnDeath>, Has<Talk>),
    )>,
    (shapes, meshes): (crate::vertices::ModelPoints, Res<Assets<Mesh>>),
    (mut sounds, mut dice): (MessageWriter<Play>, ResMut<Dice>),
) {
    for (entity, mut burns, corpse, at, layered, (on_death, talks)) in &mut burning {
        burns.0 -= time.delta_secs();
        if burns.0 > 0.0 {
            continue;
        }
        debug!("undead: {entity} burns away");
        burn_out(
            &mut commands,
            (entity, corpse.creature, at.translation(), layered.copied()),
            (&shapes, &meshes),
            (&mut sounds, &mut dice),
        );
        if talks || on_death.is_some_and(|on_death| on_death.0.holds()) {
            commands.entity(entity).remove::<Burns>();
        } else {
            gone(&mut commands, entity);
        }
    }
}

/// Burns each fire ghoul away once its dying clip has played (`0x541653`'s case 4, `0x5416DD`):
/// its flames, its `DIEFLAMES` and its body gone in one step, as the original's.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries in groups"
)]
fn burn_after_clip(
    mut commands: Commands,
    burning: Query<(Entity, &Npc, &Dies, &GlobalTransform, Option<&Layered>), With<BurnsAfterClip>>,
    players: Query<&AnimationPlayer>,
    (shapes, meshes): (crate::vertices::ModelPoints, Res<Assets<Mesh>>),
    (mut sounds, mut dice): (MessageWriter<Play>, ResMut<Dice>),
) {
    for (entity, npc, dies, at, layered) in &burning {
        if dies.clipless || npc.died(dies.choice, &players) {
            debug!("undead: {entity}, a fire ghoul, burns away");
            burn_out(
                &mut commands,
                (
                    entity,
                    undead::FIRE_GHOUL,
                    at.translation(),
                    layered.copied(),
                ),
                (&shapes, &meshes),
                (&mut sounds, &mut dice),
            );
            gone(&mut commands, entity);
        }
    }
}

/// Destroys each hidden body of a last death once its seconds have run out (`0x553DC0`), out of
/// its sector's entities: a body still lying waits until it is hidden, and one kept by its flags
/// word's `LIES_ON`, for which a death's function still stands or that has a dialogue stays
/// (`0x542937`'s holds, #2501, #4397).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub(crate) fn destroy(
    mut commands: Commands,
    mut hidden: Query<
        (
            Entity,
            &mut Destroyed,
            Has<Corpse>,
            Option<&OnDeath>,
            Has<Talk>,
            Option<&crate::npcs::Stashed>,
        ),
        Without<Rises>,
    >,
    mut streamer: ResMut<crate::sectors::Streamer>,
    mut owned: Option<ResMut<crate::riding::Owned>>,
    time: Res<Time>,
) {
    for (entity, mut destroyed, lying, on_death, talks, stashed) in &mut hidden {
        destroyed.0 -= time.delta_secs();
        let held = on_death.is_some_and(|on_death| on_death.0.holds())
            || stashed.is_some_and(|stashed| stashed.mind.flags & LIES_ON != 0);
        if destroyed.0 > 0.0 || lying || held || talks {
            continue;
        }
        debug!("undead: {entity}'s hidden body is destroyed");
        if let Some(owned) = owned.as_deref_mut()
            && owned.0 == Some(entity)
        {
            owned.0 = None;
        }
        streamer.disown(entity);
        commands.entity(entity).despawn();
    }
}

/// The undead's rise, change, burn, burst and vanishing.
pub struct UndeadPlugin;

impl Plugin for UndeadPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Dice>().add_systems(
            Update,
            (last, rise, burn, burn_after_clip, destroy)
                .chain()
                .after(crate::bodies::Updated)
                .after(Step::Npcs)
                .before(Step::Models)
                .in_set(Playing),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_living_creature_bursts_in_its_sets_cloud_with_its_parts_and_its_splash_where_it_stood() {
        // Quest 11110's `QNPC_TBAUR`, of the type 131 and the gib set 3 (docs/re/fight.md, "The
        // senders of the event 9").
        let mut world = World::new();
        world.init_resource::<Messages<crate::body_parts::Burst>>();
        world.init_resource::<Messages<PlayAt>>();
        world.insert_resource(crate::blood_fountains::Gibs::of_types([(131, 3)]));
        let at = Vec3::new(10.0, 2.0, 30.0);
        burst_living(&mut world, at, 131, None);
        let parts: Vec<_> = world
            .resource_mut::<Messages<crate::body_parts::Burst>>()
            .drain()
            .collect();
        assert_eq!(
            parts,
            [crate::body_parts::Burst {
                at,
                level: None,
                set: 3,
                parts: 2,
            }]
        );
        let sounds: Vec<_> = world.resource_mut::<Messages<PlayAt>>().drain().collect();
        assert!(matches!(
            sounds.as_slice(),
            [PlayAt { sound: Of::Id(id), point, .. }] if *id == SPLASH && *point == at
        ));
        let clouds: Vec<_> = world
            .query::<(&crate::puffs::Unmade, &Transform)>()
            .iter(&world)
            .map(|(cloud, place)| (cloud.burst().clone(), place.translation))
            .collect();
        assert_eq!(
            clouds,
            [(particles::burst_cloud(particles::burst_colour(3)), at)]
        );
    }

    #[test]
    fn a_skeletons_drain_takes_a_lower_killers_health_and_draws_its_beam_only_where_it_drains() {
        // docs/re/fight.md, "The undead that rise again", the drain (#4396): the magic skeleton
        // 48 of level 30 on bronze's scale, killers of level 10.
        let mut world = World::new();
        let skeleton = world.spawn_empty().id();
        let killer = |world: &mut World, current| {
            world
                .spawn(Health {
                    current,
                    most: 1_000,
                    level: 10,
                })
                .id()
        };
        let beams = |world: &mut World| world.query::<&Transform>().iter(world).count();
        let drained = |world: &mut World, killer| {
            let mut queue = bevy::ecs::world::CommandQueue::default();
            let mut commands = Commands::new(&mut queue, world);
            drain(&mut commands, (killer, skeleton), (48, 30), 10);
            queue.apply(world);
            world.get::<Health>(killer).unwrap().current
        };
        // Of 10 health it takes nothing, and no beam shows.
        let weak = killer(&mut world, 10);
        assert_eq!(drained(&mut world, weak), 10);
        assert_eq!(beams(&mut world), 0);
        // Of 100, `⌊100 · min(50/30 − 1, 0.5)⌋` = 50, and the beam shows.
        let strong = killer(&mut world, 100);
        assert_eq!(drained(&mut world, strong), 50);
        assert_eq!(beams(&mut world), 1);
    }

    /// The mind of a creature of the type `kind` and the class 5.
    fn undead(kind: u32) -> Mind {
        Mind::new(
            Vec3::ZERO,
            0,
            (false, true),
            None,
            [70.0, 180.0],
            (kind, undead::CLASS),
        )
    }

    /// Whether `kind` of `rank` rises at a strike's death in any of twenty games' dice.
    fn ever_rises(kind: u32, rank: Rank) -> bool {
        (0..20).any(|game| {
            let mut dice = Rng::of(game, 0, 0x1199);
            rolls(
                &mut dice,
                &undead(kind),
                rank,
                (true, false, false),
                (0, 0),
                (None, (0.0, [0.0; 3])),
            )
            .rises()
            .is_some()
        })
    }

    /// The bursts' parts, as they were sent.
    #[derive(Resource, Default)]
    struct Parts(Vec<u8>);

    fn parts(mut bursts: MessageReader<crate::body_parts::Burst>, mut seen: ResMut<Parts>) {
        seen.0.extend(bursts.read().map(|burst| burst.parts));
    }

    #[test]
    fn a_last_death_burns_bursts_or_lies_on_by_its_holds() {
        // docs/re/fight.md, "The undead that rise again" (#4397): a magic skeleton's last death
        // burns it, its body hidden but where its dialogue holds it, and not at all where its
        // flags' `LIES_ON` keeps its corpse; a whole warrior that `Bursts` bursts with its head and
        // its arms (`0x4E8DA0(1, 2)`), a headless one with its bones alone (`0x4E8DA0(1, 1)`).
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )))
            .init_resource::<Dice>()
            .init_resource::<Parts>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>()
            .add_message::<Play>()
            .add_message::<crate::body_parts::Burst>()
            .add_systems(Update, (last, burn, parts).chain());
        let corpse = |creature, flags| Corpse {
            creature,
            class: undead::CLASS,
            dialogue: false,
            level: None,
            hostile: true,
            flags,
            spell: 0,
        };
        let mut spawn = |bundle| {
            app.world_mut()
                .spawn((bundle, Dies::default(), GlobalTransform::default()))
                .id()
        };
        let plain = spawn(corpse(48, 0));
        let kept = spawn(corpse(48, LIES_ON));
        let talks = app
            .world_mut()
            .spawn((
                corpse(48, 0),
                Dies::default(),
                GlobalTransform::default(),
                Talk("held".into()),
            ))
            .id();
        app.world_mut().spawn((
            corpse(32, 0),
            Dies::default(),
            GlobalTransform::default(),
            Bursts,
        ));
        app.world_mut()
            .spawn((corpse(112, 0), Dies::default(), GlobalTransform::default()));
        for _ in 0..6 {
            app.update();
        }
        let hidden =
            |app: &App, body| app.world().get::<Visibility>(body) == Some(&Visibility::Hidden);
        assert!(hidden(&app, plain));
        assert!(!hidden(&app, talks));
        assert!(app.world().get::<Corpse>(talks).is_some());
        assert!(app.world().get::<Burns>(talks).is_none());
        assert!(!hidden(&app, kept));
        assert!(app.world().get::<Burns>(kept).is_none());
        let mut seen = app.world().resource::<Parts>().0.clone();
        seen.sort_unstable();
        assert_eq!(seen, [1, 2]);
    }

    #[test]
    fn an_undead_that_would_rise_and_bursts_goes_with_its_rise() {
        // docs/re/fight.md, "The kill under the tentacles": the burst destroys it at once, so
        // that it never rises: its corpse and its rising gone, its body destroyed.
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<Messages<Play>>();
        world.init_resource::<Messages<crate::body_parts::Burst>>();
        let mut dies = Dies::default();
        dies.rises = true;
        let undead = world
            .spawn((
                Corpse {
                    creature: 48,
                    class: undead::CLASS,
                    dialogue: false,
                    level: None,
                    hostile: true,
                    flags: 0,
                    spell: 0,
                },
                dies,
                GlobalTransform::default(),
                Rises::of(None),
                Bursts,
            ))
            .id();
        world.run_system_once(last).expect("the last deaths run");
        let left = (
            world.get::<Corpse>(undead).is_some(),
            world.get::<Rises>(undead).is_some(),
            world.get::<Destroyed>(undead).map(|destroyed| destroyed.0),
        );
        assert_eq!(left, (false, false, Some(0.0)));
    }

    #[test]
    fn a_whole_skeleton_warrior_whose_roll_fails_bursts_with_its_head_and_its_arms() {
        // `0x53305B` (#4397): the whole warrior 32's failed roll bursts it at once, `0x4E8DA0(1,
        // 2)`; a headless one's dies, to burst as it lies; the exorcism lays the whole one to
        // rest past its switch, so that it dies too.
        let fate = |kind, game, exorcism| {
            rolls(
                &mut Rng::of(game, 0, 0x1199),
                &undead(kind),
                Rank::Common,
                (true, false, false),
                (0, 0),
                (None, (exorcism, [100.0, 100.0, 98.0])),
            )
        };
        let whole: Vec<Fate> = (0..100).map(|game| fate(32, game, 0.0)).collect();
        assert!(whole.iter().any(|fate| matches!(fate, Fate::Bursts)));
        assert!(whole.iter().all(|fate| !matches!(fate, Fate::Dies)));
        assert!((0..100).any(|game| matches!(fate(32, game, 1_000.0), Fate::Dies)));
        let headless: Vec<Fate> = (0..100).map(|game| fate(112, game, 0.0)).collect();
        assert!(headless.iter().any(|fate| matches!(fate, Fate::Dies)));
        assert!(headless.iter().all(|fate| !matches!(fate, Fate::Bursts)));
    }

    #[test]
    fn a_skeleton_warrior_changes_whatever_its_rank_and_a_magic_skeleton_only_common() {
        // None of the warriors' cases of `0x532E3C` tests the mark of a boss's or a champion's
        // first fight, which keeps a magic skeleton and an undead goblin from rising (#3386).
        for rank in [Rank::Common, Rank::Champion, Rank::Boss] {
            assert!(ever_rises(32, rank), "{rank:?}");
            assert!(ever_rises(113, rank), "{rank:?}");
        }
        assert!(ever_rises(48, Rank::Common));
        assert!(ever_rises(142, Rank::Common));
        for rank in [Rank::Champion, Rank::Boss] {
            assert!(!ever_rises(48, rank), "{rank:?}");
            assert!(!ever_rises(142, rank), "{rank:?}");
        }
        // The last of the warriors' changes, 115, has no part left to lose.
        assert!(!ever_rises(115, Rank::Boss));
    }

    #[test]
    fn a_held_body_that_bursts_makes_its_cloud_and_lies_on_and_a_held_undead_rises() {
        // docs/re/fight.md, "The burst" (`0x4E9869`, #5607): a body held by a dialogue or a
        // script's death function makes its cloud, sound and parts, stays visible and lies on; a
        // held undead whose rise was rolled keeps its rise.
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<Messages<Play>>();
        world.init_resource::<Messages<crate::body_parts::Burst>>();
        let corpse = |creature, class| Corpse {
            creature,
            class,
            dialogue: false,
            level: None,
            hostile: true,
            flags: 0,
            spell: 0,
        };
        let talker = world
            .spawn((
                corpse(76, 2),
                Dies::default(),
                GlobalTransform::default(),
                Talk("quest".into()),
                Bursts,
            ))
            .id();
        let mut deaths = opensacred_rules::quests::DeathFunctions::default();
        deaths.add("on_kill");
        let mut rising_dies = Dies::default();
        rising_dies.rises = true;
        let held_undead = world
            .spawn((
                corpse(48, undead::CLASS),
                rising_dies,
                GlobalTransform::default(),
                OnDeath(deaths),
                Rises::of(None),
                Bursts,
            ))
            .id();
        let plain = world
            .spawn((
                corpse(76, 2),
                Dies::default(),
                GlobalTransform::default(),
                Bursts,
            ))
            .id();
        world.run_system_once(last).expect("last deaths run");
        // All three made their splash sound and burst parts/cloud.
        assert_eq!(world.resource::<Messages<Play>>().len(), 3);
        assert_eq!(
            world.resource::<Messages<crate::body_parts::Burst>>().len(),
            3
        );
        // The two held bodies stay visible and keep their Corpse (and Rises for the undead).
        for kept in [talker, held_undead] {
            assert!(world.get::<Corpse>(kept).is_some());
            assert!(world.get::<Visibility>(kept).is_none());
            assert!(world.get::<Destroyed>(kept).is_none());
            assert!(world.get::<Bursts>(kept).is_none());
        }
        assert!(world.get::<Rises>(held_undead).is_some());
        // The unheld body is hidden and destroyed.
        assert!(world.get::<Corpse>(plain).is_none());
        assert_eq!(world.get::<Visibility>(plain), Some(&Visibility::Hidden));
        assert_eq!(world.get::<Destroyed>(plain).map(|d| d.0), Some(0.0));
    }

    #[test]
    fn fire_ghoul_with_lies_on_flag_does_not_burn_after_clip() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<Messages<Play>>();
        world.init_resource::<Messages<crate::body_parts::Burst>>();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>();
        world.insert_resource(Dice(crate::seed::dice(0)));
        let corpse = |flags| Corpse {
            creature: undead::FIRE_GHOUL,
            class: 2,
            dialogue: false,
            level: None,
            hostile: true,
            flags,
            spell: 0,
        };
        let clipless = || {
            let mut dies = Dies::default();
            dies.clipless = true;
            dies
        };
        let kept = world
            .spawn((
                corpse(LIES_ON),
                clipless(),
                GlobalTransform::default(),
                Npc::with_player(Entity::PLACEHOLDER),
            ))
            .id();
        let burns = world
            .spawn((
                corpse(0),
                clipless(),
                GlobalTransform::default(),
                Npc::with_player(Entity::PLACEHOLDER),
            ))
            .id();
        world.run_system_once(last).expect("last deaths run");
        assert!(world.get::<BurnsAfterClip>(kept).is_none());
        assert!(world.get::<Destroyed>(kept).is_some());
        assert!(world.get::<BurnsAfterClip>(burns).is_some());

        world
            .run_system_once(burn_after_clip)
            .expect("burn_after_clip runs");
        let played: Vec<_> = world
            .resource_mut::<Messages<Play>>()
            .drain()
            .map(|p| (p.sound, p.at))
            .collect();
        assert_eq!(played, [(Of::Id(DIES_IN_FLAMES), Some(burns))]);
        assert!(world.get::<Corpse>(kept).is_some());
        assert!(world.get::<Corpse>(burns).is_none());
    }

    #[test]
    fn destroying_a_dead_owned_horse_clears_riding_owned() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let streamer =
            crate::sectors::Streamer::empty(std::sync::Arc::new(crate::sectors::Shared {
                assets: std::path::PathBuf::new(),
                world: opensacred_data::world::World {
                    sectors: Vec::new(),
                    sheets: Vec::new(),
                    atlases: Vec::new(),
                    assembled_from: Vec::new(),
                },
                sprites: opensacred_data::world::Sprites {
                    sprites: Vec::new(),
                },
                tables: crate::tables::Tables::new(&std::path::PathBuf::new()),
                shadows: None,
            }));
        world.insert_resource(streamer);
        world.insert_resource(Time::<()>::default());
        let horse = world.spawn(Destroyed(0.0)).id();
        world.insert_resource(crate::riding::Owned(Some(horse)));
        world.run_system_once(destroy).expect("destroy runs");
        assert_eq!(world.resource::<crate::riding::Owned>().0, None);
        assert!(world.get_entity(horse).is_err());
    }
}
