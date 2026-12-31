//! The hero's followers (docs/re/ai.md, "Followers"): the creatures that its summonings make and
//! hire (`sdk_HIRE`, `0x54CF70`), the Wood Elf's unicorn (the spell 3) and the Vampiress's wolf
//! (1026 and 1027). A follower keeps the band of 150 to 240 about its master: farther it walks or
//! runs to it as the master goes, nearer it steps off, and farther than 1,500 it is put near it
//! (`0x4EF150` with the flag `0x100`, `0x4F4770`, `0x4EBF20`). It fights for its master: out of
//! its band the second of the hero's hostiles near the master while the master fights, else the
//! master's target, a creature that comes at the master (`0x4F4044`, `0x4E0010`), and as the master is
//! struck the second of the hero's hostiles near it, else its attacker (`0x535E8F`,
//! [`answer_strikes`]), as any creature fights another (`ai::pursue`, #630), and no leash sends
//! it home. No sector keeps it (`npcs::Spawn::roams`); it stays by a fallen hero and takes its health back as the hero rises
//! (`0x53E460`). The decisions are `opensacred_rules::minds`'.
//!
//! The Vampiress's arts make followers too: her awakening (1034) raises a dead creature for its
//! seconds (`raise`), whose kills raise their victims in one case of two (`chain`), and which go
//! in black smoke as her night form ends and as the dead hero is brought home (`end_raised`,
//! #4047), and her bats (1035 to 1037) come beside her and never step off (`bats`). The spider
//! arrow's spiders (1006, `spiders`) are made here as well, though they follow no one. A follower
//! of the hero takes the hero's pace (`paces`), and a dead one that a script keeps to rise
//! stands again 20 s later (`rise_again`, #2459).
//!
//! The scripts hire too (#657, docs/re/ai.md, "The scripts' hired followers"): a `CreateNPC` or
//! a `SetNPCState` of the tag `0x4B` a follower as above, of `0x37` or `0x71` one of the flag 4,
//! which never fights, runs from a creature that comes at its master, and in the hero's danger
//! stands far from it (#1061) and flees near it, and `0x39` and `0x65` let it go; `0x71`'s mark in its quest
//! and the quests' hook of the letting go serve the dynamic quests alone, which never run.
//!
//! A follower that its `CreateNPC`'s `0x67` marks as a healer (`ECS_HEALING`, the spell 7), as the
//! Vampiress's novice of her first main quests, casts the heal at its master standing nearer than
//! 350 out of its band, the master at two thirds of its health or less, and again as its cast ends
//! while that holds; it never stands for the danger (`0x4EF486`, `0x4F3E73`, #2895).

use bevy::prelude::*;
use opensacred_rules::minds::{self, Keeps, OnTheWay, Spot};

use crate::ai::Mind;
use crate::crowd::{InTheWay, Nearest};
use crate::fight::Health;
use crate::frame::Step;
use crate::game::AppState;
use crate::hero::{Body, Gait};
use crate::npcs::{Dies, PutAt, RisesAgain, Stashed, Walk, lift};
use crate::spawning::Rng;
use crate::terrain::Heights;

/// A creature hired by its master, the hero, whether it steps off from it (the walk's mode 3,
/// `+0x164`), and whether it is of the flag 4, which seeks no fight of its own but fights where a
/// blow turns it on its attacker (the scripts' `0x37` and `0x71`).
#[derive(Component, Clone, Copy, Debug)]
pub struct Follower {
    pub master: Entity,
    stepping_off: bool,
    escorted: bool,
    /// The byte `+8` of its entry in its master's list (`sdk_HIRE`'s third argument): set for a
    /// hire of the scripts and a saved party's, by which it has an entry in the portraits'
    /// column; clear for the summoned, the Vampiress's arts' and the raised (#3102).
    listed: bool,
    /// The count of its master's engine's teleports it has seen (`hero::Body::engine_puts`), none
    /// before its first tick.
    puts_seen: Option<u32>,
    /// Whether its master's teleport carries it (`+0x2B8` bit 2), until it is put by him.
    carried: bool,
}

/// A follower's doing as a save keeps it (#3767): whether it steps off from its master; its
/// master, its flag and its entry are its party's (`npcs::Following`), which a load hires again.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedFollower {
    stepping_off: bool,
}

/// The doing of the follower `entity`, if it follows.
pub(crate) fn saved_follower(world: &World, entity: Entity) -> Option<SavedFollower> {
    world.get::<Follower>(entity).map(|follower| SavedFollower {
        stepping_off: follower.stepping_off,
    })
}

/// Gives a loaded follower its doing again.
pub(crate) fn follow_again(creature: &mut EntityWorldMut<'_>, saved: SavedFollower) {
    if let Some(mut follower) = creature.get_mut::<Follower>() {
        follower.stepping_off = saved.stepping_off;
    }
}

impl Follower {
    /// Whether it is of the flag 4, which never fights.
    pub fn escorted(&self) -> bool {
        self.escorted
    }

    /// Whether it has an entry in the portraits' column (`0x6D70F0`, the byte `+8`).
    pub fn listed(&self) -> bool {
        self.listed
    }

    /// A follower of `master` that fights, listed, for a test.
    #[cfg(test)]
    pub(crate) fn of(master: Entity) -> Self {
        Self {
            master,
            stepping_off: false,
            escorted: false,
            listed: true,
            puts_seen: None,
            carried: false,
        }
    }
}

/// The hero's list of followers (`+0x39C`) in its order (docs/re/interface.md, "The followers'
/// entries", #3102): a hire appends its creature (`sdk_HIRE`, `0x54CF70`), and one that leaves,
/// dying or let go, gives its place to the list's last (`0x54D380`); a dead one kept to rise
/// again stays. The portraits' column shows its listed ones in that order (`bar`).
#[derive(Resource, Default, Debug)]
pub(crate) struct List(pub(crate) Vec<Entity>);

/// The sort key of `entity` in `list` ([`List`]), placing unlisted followers after listed ones by
/// their entity index (`0x50E6C0`; docs/re/arts.md, "The Vampiress's").
pub(crate) fn order(list: Option<&List>, entity: Entity) -> (usize, u32) {
    let at = list
        .and_then(|list| list.0.iter().position(|&listed| listed == entity))
        .unwrap_or(usize::MAX);
    (at, entity.index_u32())
}

/// Keeps the list `list` in step with the followers `theirs`: each that left gives its place to
/// the list's last, in the list's order, and the newcomers come after by their entities' indices.
pub(crate) fn kept_list(list: &mut Vec<Entity>, mut theirs: Vec<Entity>) {
    let mut at = 0;
    while at < list.len() {
        if theirs.contains(&list[at]) {
            at += 1;
        } else {
            list.swap_remove(at);
        }
    }
    theirs.sort_unstable_by_key(|entity| entity.index_u32());
    for entity in theirs {
        if !list.contains(&entity) {
            list.push(entity);
        }
    }
}

/// The hero's list kept in step with its followers ([`List`]): those that live, and the dead kept
/// to rise again (`npcs::RisesAgain`, #2459).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
pub(crate) fn keep_list(
    mut list: ResMut<List>,
    heroes: Query<Entity, With<Body>>,
    followers: Query<(
        Entity,
        &Follower,
        Option<&Mind>,
        Option<&Stashed>,
        Has<RisesAgain>,
    )>,
) {
    let Some(hero) = heroes.iter().next() else {
        return;
    };
    let theirs = followers
        .iter()
        .filter(|(_, follower, mind, stashed, rises)| {
            follower.master == hero && (mind.is_some() || (stashed.is_some() && *rises))
        })
        .map(|(entity, ..)| entity)
        .collect();
    let mut kept = list.0.clone();
    kept_list(&mut kept, theirs);
    if kept != list.0 {
        list.0 = kept;
    }
}

/// What a script's `CreateNPC` or `SetNPCState` does to its creature (#657): hires it as the
/// hero's follower (`0x4B`), or as one of the flag 4 (`0x37`, `0x71`), or lets it go (`0x39`,
/// `0x65`).
pub use opensacred_rules::quests::npcs::Hire;

/// A creature that a script hires or lets go, which [`take_hires`] carries out.
#[derive(Component, Clone, Copy, Debug)]
pub struct Hired(pub Hire);

/// A hire that a `SetNPCState` asks, which sets its creature's level whatever its flag
/// (`sdk_HIRE` at `0x462A1F`), where a `CreateNPC`'s of `0x37` or `0x71` leaves it (the event
/// `0x10B`, `0x484774`; #2896).
#[derive(Component, Clone, Copy, Debug)]
pub struct ByState;

/// How near its master a follower of the flag 4 runs from a creature that comes at the master,
/// and how far beyond its own place, along the line from the master; with the master nearer than
/// 10 or farther than 1,000, it runs to a point within 400 of itself along each axis
/// (`0x4E0010`, `0x539F60`).
const RUNS_WITHIN: f32 = 400.0;
const RUNS_BEYOND: f32 = 700.0;
const RUNS_ALONG: (f32, f32) = (10.0, 1_000.0);
const RUNS_ABOUT: u32 = 400;

/// A summoning (the object 777, `FX_BIGSUMMON`, `cParticleSystem_bigsummon`): its master, the
/// creature it makes and its level, and the time until it makes it; one whose sector leaves the
/// 3 × 3 about the hero first makes none, as the original's 777 ends there (`EndsIdle`).
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[require(crate::sectors::EndsIdle)]
#[serde(rename = "FollowersSummoning")]
pub struct Summoning {
    #[serde(with = "crate::names::required")]
    master: Entity,
    creature: u32,
    level: u32,
    left: f32,
}

#[cfg(test)]
impl Summoning {
    /// Its master, the creature it makes and that creature's level, for the other modules' tests.
    pub(crate) fn makes(&self) -> (Entity, u32, u32) {
        (self.master, self.creature, self.level)
    }
}

impl bevy::ecs::entity::MapEntities for Summoning {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.master = mapper.get_mapped(self.master);
    }
}

/// A summoning as a save keeps it (#3769): its master by its name, its creature, its level and
/// its time left, and its place; a load makes it again there, its look left to its looks.
#[derive(
    Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, bevy::ecs::entity::MapEntities,
)]
pub struct SavedSummoning {
    #[entities]
    summoning: Summoning,
    at: Vec3,
}

/// The summonings in `world` as a save keeps them (#3769).
pub(crate) fn saved_summonings(world: &mut World) -> Vec<SavedSummoning> {
    let mut summonings = world.query::<(&Summoning, &Transform)>();
    summonings
        .iter(world)
        .map(|(summoning, at)| SavedSummoning {
            summoning: *summoning,
            at: at.translation,
        })
        .collect()
}

/// Makes a loaded save's summonings again (#3769); one whose master the load finds not is left
/// out.
pub(crate) fn summonings_again(world: &mut World, summonings: Vec<SavedSummoning>) {
    for saved in summonings {
        if crate::names::found(Some(saved.summoning.master)).is_none() {
            continue;
        }
        world.spawn((
            saved.summoning,
            Transform::from_translation(saved.at),
            DespawnOnExit(AppState::InGame),
        ));
    }
}

use opensacred_rules::fight::MOST_LEVEL;
/// How long a summoning takes to make its creature: its phase, at 2 a second, passing 3.0
/// (`0x769C60`).
const SUMMONS: f32 = 1.5;
/// The side a hiring gives a follower of the animals' side 6 or hostile to its master, a friend
/// of the heroes' (`0x54CF70`).
pub(crate) const HIRED_SIDE: u8 = 3;

/// The followers' generator for their steps off.
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x100))
    }
}

/// The summoning's object's sound as it starts (`cParticleSystem_bigsummon`, 777, `0x76A440`),
/// once at its place.
const SUMMON_SOUND: u32 = 2002;

/// Plays a summoning's sound at `at`, as its object 777 starts there (#1173).
pub(crate) fn summoning_sound(commands: &mut Commands, at: Vec3) {
    commands.queue(move |world: &mut World| {
        world.write_message(crate::sfx::PlayAt {
            sound: crate::sfx::Of::Id(SUMMON_SOUND),
            point: at,
            rate: (0.5, crate::sfx::Roll::None),
            factor: 1.0,
        });
    });
}

/// Starts a summoning at `at` for `master` that makes `creature` of `level`, at most 250, some
/// 1.5 s later, with its sound.
pub fn summon(commands: &mut Commands, master: Entity, creature: u32, level: u32, at: Vec3) {
    info!("followers: {master} summons a {creature} of level {level} at {at}");
    summoning_sound(commands, at);
    crate::summon_looks::spawn(commands, at, master);
    commands.spawn((
        Summoning {
            master,
            creature,
            level: level.clamp(1, MOST_LEVEL),
            left: SUMMONS,
        },
        Transform::from_translation(at),
        DespawnOnExit(AppState::InGame),
    ));
}

/// Makes the creature of each summoning whose time is up, as the hero's follower (the action 1,
/// `0x5B2600` at `0x5B4216`).
fn make(
    mut commands: Commands,
    time: Res<Time>,
    mut summonings: Query<(Entity, &mut Summoning, &Transform)>,
) {
    for (entity, mut summoning, at) in &mut summonings {
        summoning.left -= time.delta_secs();
        if summoning.left > 0.0 {
            continue;
        }
        commands.entity(entity).despawn();
        let (summoning, at) = (*summoning, at.translation);
        commands.queue(move |world: &mut World| hire_summoned(world, summoning, at));
    }
}

/// Makes `summoning`'s creature at `at` on its master's floor, its master's other followers of
/// that type dying first (their health 0, `0x549480(0, 2)`), and hires it.
fn hire_summoned(world: &mut World, summoning: Summoning, at: Vec3) {
    let mut old = world.query_filtered::<(Entity, &Follower, &Mind, &mut Health), Without<Dies>>();
    let gone: Vec<Entity> = old
        .iter_mut(world)
        .filter(|(_, follower, mind, _)| {
            follower.master == summoning.master && mind.creature == summoning.creature
        })
        .map(|(entity, .., mut health)| {
            health.current = 0;
            entity
        })
        .collect();
    for entity in gone {
        info!("followers: {entity} goes for the new one");
        world.entity_mut(entity).insert(Dies::unkilled());
    }
    let level = world.get::<Body>(summoning.master).map(Body::level);
    let floor = world
        .get_resource::<Heights>()
        .zip(level)
        .and_then(|(heights, level)| heights.floor(level))
        .map_or(0, |(_, floor)| i32::from(floor));
    let (x, y) = crate::paths::cell_of(at.x, at.z);
    let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
        return;
    };
    let request = crate::npcs::Spawn {
        creature: summoning.creature,
        cells: vec![(x, y)],
        floor,
        level: Some(summoning.level),
        rank: crate::fight::Rank::Common,
        hostile: Some(false),
        immortal: false,
        roams: true,
        heading: None,
        items: Vec::new(),
    };
    let made = match world.run_system_cached_with(crate::npcs::spawn_creatures, request) {
        Ok(Ok(made)) => made,
        Ok(Err(e)) => {
            warn!("followers: no {} is made: {e}", summoning.creature);
            return;
        }
        Err(e) => {
            warn!("followers: no {} is made: {e}", summoning.creature);
            return;
        }
    };
    for entity in made {
        // A summoned follower has no entry in the column (`0x5B4680`'s hire of the byte 0).
        hire(world, entity, summoning.master, false);
        summoned(world, entity);
    }
}

/// A summoned follower's flags word takes bit 0 after its hiring (`0x5B4216`; docs/re/movement.md,
/// "The objects in the way"); `Crowd::stops` still spares the hero's own followers (`+0x39C`
/// pointing to the stepper). The hero's hostiles are taken by their sides (`crowd::look`), which
/// it is not of.
fn summoned(world: &mut World, entity: Entity) {
    let Ok(mut creature) = world.get_entity_mut(entity) else {
        return;
    };
    if let Some(mut mind) = creature.get_mut::<Mind>() {
        mind.flags |= crate::crowd::HOSTILE;
    }
    if let Some(mut way) = creature.get_mut::<InTheWay>() {
        way.stands.hostile = true;
    }
}

/// Hires `entity` as `master`'s follower (`sdk_HIRE`, `0x54CF70`): its flags word kept to the
/// follower's behaviour and the bits the hire keeps (`opensacred_rules::minds::hired_flags`, the
/// kept body's, a sight pending, the raised dead's and the parting's hold among them, #4279), its
/// side 3 where it was the animals' or hostile to its master, out of the hero's hostiles; with an
/// entry in the portraits' column where `listed` (the hire's third argument, #3102).
fn hire(world: &mut World, entity: Entity, master: Entity, listed: bool) {
    let Ok(mut creature) = world.get_entity_mut(entity) else {
        return;
    };
    if let Some(mut mind) = creature.get_mut::<Mind>() {
        mind.flags = minds::hired_flags(mind.flags);
        if mind.side == 6 || mind.hostile() {
            mind.side = HIRED_SIDE;
        }
        mind.wake();
    }
    if let Some(mut way) = creature.get_mut::<InTheWay>() {
        way.stands.hostile = false;
    }
    // Woken as it is hired, its sight running where it sees the hero (`sdk_HIRE`: `0x54D0BB` for
    // a hero's hire, `0x54CFD6` for a creature's; #3149).
    creature.insert((
        Follower {
            master,
            stepping_off: false,
            escorted: false,
            listed,
            puts_seen: None,
            carried: false,
        },
        crate::ai::Woken,
    ));
    info!("followers: {master} hires {entity}");
}

/// Hires a loaded save's follower `entity` by `master` again (#1959, `npcs::follow_again`), as
/// [`hire`] does, of the flag 4 where it was `escorted` ([`escort`]), listed where it was.
pub(crate) fn rehire(
    world: &mut World,
    entity: Entity,
    master: Entity,
    (escorted, listed): (bool, bool),
) {
    hire(world, entity, master, listed);
    if escorted {
        escort(world, entity);
    }
}

/// Makes `entity` an escort by `CreateNPC`'s event `0x10B` (`0x530415`; docs/re/ai.md, "The
/// scripts' hired followers"): sets its master, ORs the flag 4 into its own word without masking
/// other bits, wakes it, and lists it as kept; its side and level stay as they were.
fn escort_event(world: &mut World, entity: Entity, master: Entity) {
    let Ok(mut creature) = world.get_entity_mut(entity) else {
        return;
    };
    if let Some(mut mind) = creature.get_mut::<Mind>() {
        mind.flags |= minds::ESCORTED;
        mind.wake();
    }
    creature.insert((
        Follower {
            master,
            stepping_off: false,
            escorted: true,
            listed: true,
            puts_seen: None,
            carried: false,
        },
        crate::ai::Woken,
    ));
    info!("followers: {master} escorts {entity}");
}

/// Makes the hired `entity` an escort, a follower of the flag 4 in place of the follower's flag
/// (`minds::escorted_flags`, `0x462A99`–`0x462AAC`).
fn escort(world: &mut World, entity: Entity) {
    if let Some(mut follower) = world.get_mut::<Follower>(entity) {
        follower.escorted = true;
    }
    if let Some(mut mind) = world.get_mut::<Mind>(entity) {
        mind.flags = minds::escorted_flags(mind.flags);
    }
}

/// Lets the follower `entity` go, out of its master's list already (the event `0x10B`'s handler
/// without a master; docs/re/ai.md, "Letting go"): the items the hero gave it thrown down and its
/// own put back on (`crate::mercenaries::let_go`), its flags word's bits 4 and `0x100` cleared,
/// its side and home kept. One that a script keeps to rise ([`RisesAgain`], `+0x2B7` bit 8)
/// rises where it stands, dead or alive, its health full, its bleeding, poison and knock-out
/// ended and out of its fight (`0x53E460(0)`); any other alive stops where it stands, its walk,
/// strike and cast ended (`0x54E6D0(1, 0)`), and a dead one lies on.
fn let_go(world: &mut World, entity: Entity) {
    crate::mercenaries::let_go(world, entity);
    let Ok(mut creature) = world.get_entity_mut(entity) else {
        return;
    };
    let unbound = |flags: &mut u32| *flags &= !(minds::FOLLOWS | minds::ESCORTED);
    if let Some(mut mind) = creature.get_mut::<Mind>() {
        unbound(&mut mind.flags);
    }
    if let Some(mut stashed) = creature.get_mut::<Stashed>() {
        unbound(&mut stashed.mind.flags);
    }
    let rises = creature.contains::<RisesAgain>();
    if !creature.contains::<Dies>() {
        creature.remove::<(Walk, crate::npcs::Strikes, crate::creature_casts::Casting)>();
        if let Some(mut mind) = creature.get_mut::<Mind>() {
            if rises {
                mind.rises();
            } else {
                mind.stopped();
            }
        }
    }
    if !rises {
        return;
    }
    if let Some(mut health) = creature.get_mut::<Health>() {
        health.current = health.most;
    }
    if let Some(mut effects) = creature.get_mut::<crate::effects::Effects>() {
        effects.rise();
    }
    if let Some(stashed) = creature.take::<Stashed>() {
        info!(
            "followers: {entity}, a {}, rises as it is let go",
            stashed.mind.creature
        );
        lift(&mut world.commands(), entity, &stashed);
        world.flush();
    }
}

/// Carries out the scripts' hires and lettings go (#657): a hire by the local hero
/// (`sdk_HIRE`, [`hire`]), of the flag 4 for `0x37` and `0x71` ([`escort`]), the follower's
/// level set by the hero's for `0x4B` and for any of a `SetNPCState` ([`ByState`],
/// `npcs::level_follower`, #2896); a letting go (`0x462BB9`, the event `0x10B` without a
/// master): out of the hero's list, its master −1 ([`let_go`]).
fn take_hires(world: &mut World) {
    let hires: Vec<(Entity, Hire)> = world
        .query::<(Entity, &Hired)>()
        .iter(world)
        .map(|(entity, hired)| (entity, hired.0))
        .collect();
    let hero = world
        .query_filtered::<Entity, With<Body>>()
        .iter(world)
        .next();
    for (entity, hire_of) in hires {
        let Ok(mut creature) = world.get_entity_mut(entity) else {
            continue;
        };
        creature.remove::<Hired>();
        let by_state = creature.take::<ByState>().is_some();
        match (hire_of, hero) {
            (Hire::LetsGo, _) => {
                if creature.take::<Follower>().is_some() {
                    let_go(world, entity);
                    info!("followers: {entity} is let go");
                }
            }
            (_, Some(hero)) => {
                // No sector keeps it any longer: it goes with the hero, and with the game alone.
                creature.insert(DespawnOnExit(AppState::InGame));
                if let Some(mut streamer) = world.get_resource_mut::<crate::sectors::Streamer>() {
                    streamer.disown(entity);
                }
                if hire_of == Hire::Escorts && !by_state {
                    escort_event(world, entity, hero);
                } else {
                    hire(world, entity, hero, true);
                    if hire_of == Hire::Escorts {
                        escort(world, entity);
                    }
                    if world.contains_resource::<crate::npcs::Npcs>() {
                        let level = world
                            .get_resource::<crate::fight::Experience>()
                            .map_or(1, |experience| experience.level);
                        crate::npcs::level_follower(world, entity, level, true);
                    }
                }
            }
            (_, None) => {}
        }
    }
}

/// The bats' types, which never step off from their master (`0x4F3E65`).
const BATS: [u32; 5] = [514, 515, 594, 595, 596];

/// Calls a bat of type `bat` beside `master`, the Vampiress's 1035 to 1037 (`0x50E6C0`): her
/// oldest bats of that type killed while they and the new one pass `most` (their health 0,
/// `0x549480(0, 2)`), the new one at `opensacred_rules::arts::bat_level` hired with the critter's
/// flags and its art's mark (`opensacred_rules::arts::bat_mark`), sent at no foe: it takes one as
/// a follower does (docs/re/arts.md, "The Vampiress's", the bats; #4101, #4103).
pub fn bats(commands: &mut Commands, master: Entity, bat: u32, most: u32) {
    commands.queue(move |world: &mut World| call_bat(world, master, (bat, most)));
}

/// Calls a bat ([`bats`]).
fn call_bat(world: &mut World, master: Entity, (bat, most): (u32, u32)) {
    let mut kept = world.query_filtered::<(Entity, &Follower, &Mind, &mut Health), Without<Dies>>();
    let mut theirs: Vec<Entity> = kept
        .iter(world)
        .filter(|(_, follower, mind, _)| follower.master == master && mind.creature == bat)
        .map(|(entity, ..)| entity)
        .collect();
    // Her list's order, the oldest first (`0x50E6C0`; docs/re/arts.md, "The Vampiress's").
    let list = world.get_resource::<List>();
    theirs.sort_unstable_by_key(|&entity| order(list, entity));
    let gone = (theirs.len() + 1).saturating_sub(usize::try_from(most).unwrap_or(1));
    for &entity in theirs.iter().take(gone) {
        info!("followers: {entity} goes for {master}'s new bat");
        if let Ok((.., mut health)) = kept.get_mut(world, entity) {
            health.current = 0;
        }
        world.entity_mut(entity).insert(Dies::unkilled());
    }
    let (Some(at), Some(on)) = (
        world.get::<Transform>(master).map(|at| at.translation),
        world.get::<Body>(master).map(Body::level),
    ) else {
        return;
    };
    let cell = crate::paths::cell_of(at.x, at.z);
    let hero = world
        .get_resource::<crate::fight::Experience>()
        .map_or(1, |experience| experience.level);
    let middle = world.get_resource::<crate::npcs::Npcs>().and_then(|npcs| {
        let (x, y) = (u32::try_from(cell.0).ok()?, u32::try_from(cell.1).ok()?);
        let (lo, hi) = npcs.level_range((x, y))?;
        Some(opensacred_rules::arts::hire_middle(lo, hi))
    });
    let Some(heights) = world.get_resource::<Heights>() else {
        return;
    };
    let floor = heights.floor(on).map_or(0, |(_, floor)| i32::from(floor));
    // The nearest cell beside hers that a creature may step into
    // (docs/decisions/arts.md, "A bat comes on a cell about her").
    let cells: Vec<(u32, u32)> = crate::debug::cells_about(heights, cell, on, 1, cell)
        .into_iter()
        .filter_map(|(x, y)| Some((u32::try_from(x).ok()?, u32::try_from(y).ok()?)))
        .collect();
    let level = opensacred_rules::arts::bat_level(hero, middle.unwrap_or(hero));
    let request = crate::npcs::Spawn {
        creature: bat,
        cells,
        floor,
        level: Some(level),
        rank: crate::fight::Rank::Common,
        hostile: Some(false),
        immortal: false,
        roams: true,
        heading: None,
        items: Vec::new(),
    };
    let made = match world.run_system_cached_with(crate::npcs::spawn_creatures, request) {
        Ok(Ok(made)) => made,
        Ok(Err(e)) => {
            warn!("followers: no bat {bat} is made: {e}");
            return;
        }
        Err(e) => {
            warn!("followers: no bat {bat} is made: {e}");
            return;
        }
    };
    // Its sight at its place as it comes (863, the case 1, `0x510B89`; `vamp_casts`).
    if let Some(place) = made
        .first()
        .and_then(|&bat| world.get::<Transform>(bat))
        .map(|at| at.translation)
    {
        crate::vamp_casts::bats_in(world, place);
    }
    for entity in made {
        // The Vampiress's arts' hires have no entry in the column (`0x50E6C0`, the byte 0).
        hire(world, entity, master, false);
        let Ok(mut called) = world.get_entity_mut(entity) else {
            continue;
        };
        if let Some(mut mind) = called.get_mut::<Mind>() {
            mark_bat(&mut mind, bat);
        }
        if let Some(mut way) = called.get_mut::<InTheWay>() {
            way.stands.stops = false;
        }
        info!("followers: a bat {bat} of level {level}, {entity}, for {master}");
    }
}

/// Gives a called bat `mind` of type `bat` its flags, unconditional side 3, and its art's mark:
/// the blood bat feeds her, the distracting bat swoops, the guarding bat guards her (`0x511FB4`,
/// `0x5116A0`, `0x51092F`; docs/re/arts.md, "The Vampiress's", the bats).
fn mark_bat(mind: &mut Mind, bat: u32) {
    mind.flags |= opensacred_rules::arts::BATS_FLAGS;
    mind.side = HIRED_SIDE;
    mind.bat_marked(opensacred_rules::arts::bat_mark(bat));
}

/// The flags word's bit of a raised dead creature (`+0x1F4` bit `0x2000000`, `0x511088`), by
/// which its body vanishes in black smoke (`bodies`, #2514).
pub(crate) const RAISED: u32 = opensacred_rules::undead::RAISED_DEAD;

/// The end of the raised dead of the master `0` (#4047; docs/re/fight.md, "The senders of the
/// event 9"): as the Vampiress's night form ends, by her 1023 or her effect 22's end (`forms`,
/// `0x530972`), and as the dead hero is brought home (`hero::fall`, `0x54134E`).
#[derive(Event, Clone, Copy, Debug)]
pub(crate) struct RaisedEnd(pub(crate) Entity);

/// Ends each raised dead follower of the master of a [`RaisedEnd`] that lives (its followers of
/// the flags' bits `0x100` and `0x2000000`, the chain's too, `0x5307A6`–`0x530C9A`): its figure in
/// black smoke at its vertices (781 of the variant 1, `bodies::ends`), let go, and dead at
/// nobody's hands at once, of no strike, gone with no body, drop or experience
/// (`fight::SuddenDeath`, the event 9 at `0x530C6C`).
fn end_raised(
    end: On<RaisedEnd>,
    mut commands: Commands,
    mut raised: Query<(Entity, &Follower, &mut Mind, &GlobalTransform), Without<Dies>>,
    mut deaths: MessageWriter<crate::fight::SuddenDeath>,
) {
    for (entity, follower, mut mind, at) in &mut raised {
        if follower.master != end.0 || mind.flags & RAISED == 0 {
            continue;
        }
        info!("followers: {}'s raised dead {entity} goes", end.0);
        crate::bodies::ends(
            &mut commands,
            entity,
            at.translation(),
            opensacred_rules::particles::BodyEnd::Smoke,
        );
        commands.entity(entity).remove::<Follower>();
        mind.flags &= !minds::FOLLOWS;
        deaths.write(crate::fight::SuddenDeath {
            killer: None,
            target: entity,
        });
    }
}

/// Raises the dead creature `corpse` as `master`'s follower (the Vampiress's awakening 1034,
/// `0x511088`): the corpse itself stands where it lies at `level`, hired, its mark cleared to its
/// `0xF000` bits, of the flags' bit `0x2000000`, given the effect 29 for `seconds`, at whose
/// going it dies (`effects::LIFETIME`); its value, its most health over the art's factor, is read
/// by nothing (**hypothesis**). One that a raised dead creature's kill raises has no time
/// (`0x52F4CD`).
pub fn raise(
    commands: &mut Commands,
    master: Entity,
    corpse: Entity,
    level: u32,
    seconds: Option<f32>,
) {
    commands.queue(move |world: &mut World| raise_dead(world, master, corpse, level, seconds));
}

/// A creature that a raised dead follower of `master` killed, which rises at `level` once it
/// lies dead ([`chain`]).
#[derive(Component, Clone, Copy, Debug)]
struct Rising {
    master: Entity,
    level: u32,
}

/// Each kill of a raised dead follower raises its victim as the same master's follower in one
/// case of two (`0x52F4CD`, `0x443B20(0, 1)`): at the killer's level less 1, without the effect
/// 29, so that the raising chains; it rises once it lies dead.
fn chain(
    mut commands: Commands,
    mut kills: MessageReader<crate::fight::Kill>,
    mut dice: ResMut<Dice>,
    killers: Query<(&Follower, &Mind)>,
    rising: Query<(Entity, &Rising, &Transform), With<crate::npcs::Corpse>>,
) {
    // A player's hero killed rises by its own way (`hero::Fallen`).
    for kill in kills.read().filter(|kill| kill.fixed.is_none()) {
        let Ok((follower, mind)) = killers.get(kill.killer) else {
            continue;
        };
        if mind.flags & RAISED == 0 || dice.0.below(2) != 0 {
            continue;
        }
        debug!("followers: {}'s kill of {} rises", kill.killer, kill.victim);
        commands.entity(kill.victim).try_insert(Rising {
            master: follower.master,
            level: mind.level.saturating_sub(1).max(1),
        });
    }
    for (corpse, rises, at) in &rising {
        commands.entity(corpse).remove::<Rising>();
        // Its raising's pentagram where it lay (866, `0x52F606`, #3447).
        crate::vamp_sights::raise(&mut commands, corpse, at.translation);
        raise(&mut commands, rises.master, corpse, rises.level, None);
    }
}

/// Raises a dead creature ([`raise`]): the corpse itself where its mind was kept aside as it
/// died ([`stand_up`]); else, a body put back without it, the corpse goes and a creature of its
/// type of the common rank stands there.
fn raise_dead(world: &mut World, master: Entity, corpse: Entity, level: u32, seconds: Option<f32>) {
    if let Some(stashed) = world.get::<Stashed>(corpse).cloned() {
        stand_up(world, (master, corpse), stashed, level, seconds);
        return;
    }
    let (Some(at), Some(dead)) = (
        world.get::<Transform>(corpse).map(|at| at.translation),
        world.get::<crate::npcs::Corpse>(corpse).copied(),
    ) else {
        return;
    };
    let Some(heights) = world.get_resource::<Heights>() else {
        return;
    };
    let floor = heights
        .floor(dead.level)
        .map_or(0, |(_, floor)| i32::from(floor));
    let (x, y) = crate::paths::cell_of(at.x, at.z);
    let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
        return;
    };
    world.entity_mut(corpse).despawn();
    let request = crate::npcs::Spawn {
        creature: dead.creature,
        cells: vec![(x, y)],
        floor,
        level: Some(level.clamp(1, MOST_LEVEL)),
        rank: crate::fight::Rank::Common,
        hostile: Some(false),
        immortal: false,
        roams: true,
        heading: None,
        items: Vec::new(),
    };
    let made = match world.run_system_cached_with(crate::npcs::spawn_creatures, request) {
        Ok(Ok(made)) => made,
        Ok(Err(e)) => {
            warn!("followers: {corpse} does not rise: {e}");
            return;
        }
        Err(e) => {
            warn!("followers: {corpse} does not rise: {e}");
            return;
        }
    };
    for entity in made {
        info!("followers: {corpse} rises as {entity} of level {level} for {seconds:?} s");
        // The raised have no entry in the column (`0x52F545`, the byte 0).
        hire(world, entity, master, false);
        let Ok(mut raised) = world.get_entity_mut(entity) else {
            continue;
        };
        if let Some(mut mind) = raised.get_mut::<Mind>() {
            mind.flags |= RAISED;
            mind.side = HIRED_SIDE;
        }
        if let Some(seconds) = seconds {
            let mut effects = crate::effects::Effects::default();
            effects.add(
                opensacred_rules::fight::Effect::new(crate::effects::LIFETIME, 0.0),
                seconds,
            );
            raised.insert(effects);
        }
    }
}

/// The corpse itself rises as `master`'s follower (`sdk_HIRE(target, 0, 1)` at `0x5110E1`): its
/// mind and place in the way back from what it kept aside, out of its fight, its mark cleared to
/// its `0xF000` bits (`opensacred_rules::minds::Mind::raised`); its level set to `level` clamped
/// to `1..=opensacred_rules::fight::MOST_LEVEL`, a boss common, a champion still one, its type's
/// arms, items and look its own still (`npcs::raised_level`); hired with no entry in the column,
/// of the flags' bit `0x2000000`, and the effect 29 for `seconds` where given.
fn stand_up(
    world: &mut World,
    (master, corpse): (Entity, Entity),
    stashed: Stashed,
    level: u32,
    seconds: Option<f32>,
) {
    let mut mind = stashed.mind;
    mind.rises();
    mind.raised();
    world
        .entity_mut(corpse)
        .remove::<(Dies, crate::npcs::Corpse, Stashed)>()
        .insert((mind, stashed.way));
    if world.contains_resource::<crate::npcs::Npcs>() {
        crate::npcs::raised_level(world, corpse, level.clamp(1, MOST_LEVEL));
    }
    hire(world, corpse, master, false);
    let Ok(mut raised) = world.get_entity_mut(corpse) else {
        return;
    };
    if let Some(mut mind) = raised.get_mut::<Mind>() {
        mind.flags |= RAISED;
        mind.side = HIRED_SIDE;
    }
    if let Some(seconds) = seconds {
        let lifetime = opensacred_rules::fight::Effect::new(crate::effects::LIFETIME, 0.0);
        match raised.get_mut::<crate::effects::Effects>() {
            Some(mut effects) => effects.add(lifetime, seconds),
            None => {
                let mut effects = crate::effects::Effects::default();
                effects.add(lifetime, seconds);
                raised.insert(effects);
            }
        }
    }
    info!("followers: {corpse} rises itself at level {level} for {seconds:?} s");
}

/// Makes `count` spiders of `level` about `target`, the spider arrow's (1006, `0x5BB010`): no
/// followers, but of the side 7, a friend of the heroes', with the guards' flags, each sent at
/// `target` and given the effect 29 for 15 s, at whose going it dies (`effects::LIFETIME`).
pub fn spiders(commands: &mut Commands, target: Entity, count: u32, level: u32) {
    commands.queue(move |world: &mut World| make_spiders(world, target, count, level));
}

/// Makes the spider arrow's spiders ([`spiders`]).
fn make_spiders(world: &mut World, target: Entity, count: u32, level: u32) {
    use opensacred_rules::arts::{SPIDER, SPIDERS_LIVE, SPIDERS_SIDE, spiders_word};
    let (Some(at), Some(way)) = (
        world.get::<Transform>(target).map(|at| at.translation),
        world.get::<InTheWay>(target).map(|way| way.level),
    ) else {
        return;
    };
    let mut heroes = world.query_filtered::<&Transform, With<Body>>();
    let hero = heroes
        .iter(world)
        .next()
        .map_or((i32::MIN, i32::MIN), |hero| {
            crate::paths::cell_of(hero.translation.x, hero.translation.z)
        });
    let Some(heights) = world.get_resource::<Heights>() else {
        return;
    };
    let floor = heights.floor(way).map_or(0, |(_, floor)| i32::from(floor));
    let centre = crate::paths::cell_of(at.x, at.z);
    let count = usize::try_from(count).unwrap_or(1);
    let cells: Vec<(u32, u32)> = crate::debug::cells_about(heights, centre, way, count, hero)
        .into_iter()
        .filter_map(|(x, y)| Some((u32::try_from(x).ok()?, u32::try_from(y).ok()?)))
        .collect();
    let request = crate::npcs::Spawn {
        creature: SPIDER,
        cells,
        floor,
        level: Some(level),
        rank: crate::fight::Rank::Common,
        hostile: Some(false),
        immortal: false,
        roams: true,
        heading: None,
        items: Vec::new(),
    };
    let made = match world.run_system_cached_with(crate::npcs::spawn_creatures, request) {
        Ok(Ok(made)) => made,
        Ok(Err(e)) => {
            warn!("followers: no spider is made: {e}");
            return;
        }
        Err(e) => {
            warn!("followers: no spider is made: {e}");
            return;
        }
    };
    info!(
        "followers: {} spiders of level {level} at {target}",
        made.len()
    );
    for entity in made {
        let Ok(mut spider) = world.get_entity_mut(entity) else {
            continue;
        };
        if let Some(mut mind) = spider.get_mut::<Mind>() {
            mind.flags = spiders_word(mind.flags);
            mind.side = SPIDERS_SIDE;
            mind.send_at(target);
        }
        if let Some(mut way) = spider.get_mut::<InTheWay>() {
            way.stands.hostile = false;
        }
        let mut effects = crate::effects::Effects::default();
        effects.add(
            opensacred_rules::fight::Effect::new(crate::effects::LIFETIME, 15.0),
            SPIDERS_LIVE,
        );
        spider.insert(effects);
    }
}

/// The heading of `transform`, of a model facing +X (`hero::facing`), in radians from the grid's
/// x toward its y.
pub(crate) fn heading(transform: &Transform) -> f32 {
    let ahead = transform.rotation * Vec3::X;
    ahead.z.atan2(ahead.x)
}

/// The zoom of the world's view, 1 where it has none: the radius of a put near a master is
/// over it (`0x4EBF20`).
pub(crate) fn view_zoom(cameras: &Query<&Projection, crate::iso::Eye>) -> f32 {
    cameras
        .iter()
        .find_map(|projection| match projection {
            Projection::Orthographic(ortho) => Some(ortho.scale),
            _ => None,
        })
        .unwrap_or(1.0)
}

/// The first point behind a master at `master` of the heading `heading`, round about it at
/// [`minds::put_near`]'s points at `radius` ([`minds::put_radius`]), where a follower or a horse
/// may stand on the master's floor number `on` there, with the level of its own floor number `own` there, where the put moves it,
/// and a way from it to the master (`0x4EBF20`, `sdk_ENGINE_TP`; docs/re/ai.md, "Followers"); a
/// floor that the point's building lacks is the ground ([`Heights::on_floor`]). None where no
/// point serves.
/// Departs by docs/decisions/ai.md, "A follower's put passes a point its move refuses".
pub(crate) fn near_master(
    master: Vec3,
    heading: f32,
    (on, own): (usize, usize),
    radius: f32,
    heights: &Heights,
) -> Option<(Vec3, crate::terrain::Level)> {
    minds::put_near(spot(master), heading, radius).find_map(|to| {
        let cell = crate::paths::cell_of(to.x, to.y);
        let tested = heights.on_floor(cell, on);
        let level = heights.on_floor(cell, own);
        let at = Vec3::new(to.x, master.y, to.y);
        (heights.walkable_on(cell, tested)
            && heights.standing(to.x, to.y, tested).is_some()
            && heights.walkable_on(cell, level)
            && crate::ai::way_to(at, level, spot(master), heights))
        .then_some((at, level))
    })
}

/// The rules' point of the ground under world point `point`.
pub(crate) fn spot(point: Vec3) -> Spot {
    Spot::new(point.x, point.z)
}

/// A follower as its master's alert finds it (`0x4E0010`).
#[derive(Clone, Copy)]
struct Alerted {
    /// The follower.
    entity: Entity,
    /// Its master.
    master: Entity,
    /// Where it stands.
    at: Vec3,
    /// Whether it is of the flag 4 ([`Follower::escorted`]).
    escorts: bool,
    /// Whether it is the Vampiress's guarding bat (the mark `0x200`, `0x4E0183`), which the alert
    /// passes over.
    guards: bool,
    /// The creature it fights, where it fights one.
    foe: Option<Entity>,
    /// Whether it fights, or casts (the AI's state 6).
    busy: bool,
    /// Whether it moves (`+0x150` 1).
    moves: bool,
}

/// What the alerts of the creatures `comers` that come at the masters (each with where it stands
/// and whether from afar, [`minds::defends`]) do to the followers `listed`, in their masters'
/// lists' order (`0x4E0010`; docs/re/ai.md, "Followers", "Its foes", "Its flight"): each walks its
/// master's list, which
/// - a follower that fights the comer already ends;
/// - a follower that fights another, or casts, is passed by;
/// - a follower hostile to the comer by `hates` (`0x548F60`) is sent at it, which ends the alert;
/// - one of the flag 4 standing within 400 of its master runs, the alert going on, and one farther
///   or moving ends it;
/// - the guarding bat and the rest are passed by.
///
/// Returns the followers sent, each with its comer, and the followers of the flag 4 that run.
fn alerts(
    listed: &[Alerted],
    comers: &[(Entity, Vec3, bool)],
    master_at: impl Fn(Entity) -> Option<Vec3>,
    hates: impl Fn(Entity, Entity) -> bool,
) -> (Vec<(Entity, Entity)>, Vec<Entity>) {
    let mut sent: Vec<(Entity, Entity)> = Vec::new();
    let mut runs: Vec<Entity> = Vec::new();
    let mut masters: Vec<Entity> = Vec::new();
    for one in listed {
        if !masters.contains(&one.master) {
            masters.push(one.master);
        }
    }
    for master in masters {
        let Some(at) = master_at(master) else {
            continue;
        };
        for &(comer, comer_at, afar) in comers {
            if !minds::defends(spot(at), spot(comer_at), afar) {
                continue;
            }
            for one in listed.iter().filter(|one| one.master == master) {
                if one.escorts {
                    if (one.at - at).xz().length().round() > RUNS_WITHIN || one.moves {
                        break;
                    }
                    if !runs.contains(&one.entity) {
                        runs.push(one.entity);
                    }
                    continue;
                }
                if one.guards {
                    continue;
                }
                let foe = sent
                    .iter()
                    .find(|&&(sent, _)| sent == one.entity)
                    .map(|&(_, foe)| foe)
                    .or(one.foe);
                if foe == Some(comer) {
                    break;
                }
                if one.busy || foe.is_some() {
                    continue;
                }
                if hates(one.entity, comer) {
                    sent.push((one.entity, comer));
                    break;
                }
            }
        }
    }
    (sent, runs)
}

/// The flight of a follower of the flag 4 at `here` on `level`, from its master at `master` of
/// the floor number `floor`, at the run `run` (`0x539F60(0)`; docs/re/ai.md, "Followers", "Its
/// flight"): 700 beyond itself along the line from the master where it stands 10 to 1,000 off,
/// else to a point within 400 of itself along each axis, onto the master's floor number there.
fn flight(
    here: Vec3,
    master: Vec3,
    (level, floor): (crate::terrain::Level, usize),
    run: f32,
    (heights, rng): (&Heights, &mut Rng),
) -> Walk {
    let from = (here - master).xz();
    let to = if (RUNS_ALONG.0..=RUNS_ALONG.1).contains(&from.length()) {
        here.xz() + from.normalize() * RUNS_BEYOND
    } else {
        let mut about = || {
            f32::from(u16::try_from(rng.below(2 * RUNS_ABOUT + 1)).unwrap_or(0))
                - f32::from(u16::try_from(RUNS_ABOUT).unwrap_or(0))
        };
        here.xz() + Vec2::new(about(), about())
    };
    let onto = heights.on_floor(crate::paths::cell_of(to.x, to.y), floor);
    Walk::run(Vec3::new(to.x, here.y, to.y), level, run).onto(onto)
}

/// Distance beyond which a mounted follower's horse starts walking to its master (`0x4F4770`;
/// docs/re/horses.md, "The control and the gait").
const MOUNTED_FOLLOWS_FROM: f32 = 270.0;

/// Distance within which a mounted follower's horse stops when following its master (`0x4F4770`;
/// docs/re/horses.md, "The control and the gait").
const MOUNTED_ARRIVES: f32 = 200.0;

/// Each follower that does not fight keeps by its master, at every tick of the world, as the
/// rules decide (`opensacred_rules::minds::keeps`, `on_the_way`, `Mind::helps`), its home kept:
/// it is sent at a creature that comes at the master within 350 (600 at range), else, standing while the master attacks, at the second of the hero's hostiles near the
/// master or at the master's target; else it is put near the master from farther than 1,500,
/// walks or runs to it from farther than 240 as the master goes, and steps off from nearer than
/// 150, on its way heading for the master again from farther than 270 and stopping within 170;
/// a mounted follower's horse walks to its master once farther than [`MOUNTED_FOLLOWS_FROM`], to
/// within [`MOUNTED_ARRIVES`], at the master's gait (`0x4F4770`).
#[expect(
    clippy::type_complexity,
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their \
              filters"
)]
fn keep(
    mut commands: Commands,
    mut dice: ResMut<Dice>,
    heights: Res<Heights>,
    nearest: Res<Nearest>,
    cameras: Query<&Projection, crate::iso::Eye>,
    masters: Query<
        (
            &Transform,
            &Body,
            Option<&crate::attack::Attack>,
            Option<&crate::making::Making>,
            Option<&crate::making::Playing>,
            Option<&Health>,
        ),
        Without<Follower>,
    >,
    others: Query<(Entity, &GlobalTransform, &Mind), (Without<Follower>, Without<Dies>)>,
    list: Res<List>,
    mut followers: Query<
        (
            Entity,
            &Transform,
            &InTheWay,
            &mut Mind,
            &mut Follower,
            Option<&Walk>,
            (
                Has<crate::creature_casts::Casting>,
                Option<&crate::riding::Seat>,
            ),
        ),
        (Without<Body>, Without<Dies>),
    >,
) {
    let zoom = view_zoom(&cameras);
    // The creatures that fight the hero, which come at it, and whether each alerts from afar.
    let attackers: Vec<(Entity, Vec3, bool)> = others
        .iter()
        .filter(|(_, _, mind)| mind.hostile() && mind.fighting() && mind.foe().is_none())
        .map(|(entity, at, mind)| {
            let afar = minds::alerts_from_afar(mind.ranged, mind.mark(), mind.spell);
            (entity, at.translation(), afar)
        })
        .collect();
    // The alerts of the creatures that come at the masters, each walking its master's list in
    // its order, the hero's followers' list's (`0x4E0010`).
    let mut listed: Vec<Alerted> = followers
        .iter()
        .map(
            |(entity, transform, _, mind, follower, walk, (casting, _))| Alerted {
                entity,
                master: follower.master,
                at: transform.translation,
                escorts: follower.escorted,
                guards: mind.mark() & opensacred_rules::arts::BAT_GUARDS != 0,
                foe: mind.foe(),
                busy: mind.fighting() || casting,
                moves: walk.is_some(),
            },
        )
        .collect();
    listed.sort_by_key(|one| {
        list.0
            .iter()
            .position(|&entity| entity == one.entity)
            .unwrap_or(usize::MAX)
    });
    let (sent, runs) = alerts(
        &listed,
        &attackers,
        |master| masters.get(master).ok().map(|(at, ..)| at.translation),
        |one, comer| {
            followers
                .get(one)
                .ok()
                .zip(others.get(comer).ok())
                .is_some_and(|((_, _, _, mind, ..), (_, _, comer))| mind.hates(comer))
        },
    );
    for (entity, transform, way, mut mind, mut follower, walk, (casting, seat)) in &mut followers {
        let Ok((master_at, body, attack, making, playing, wounds)) = masters.get(follower.master)
        else {
            continue;
        };
        // Its master's teleport carries it, fighting or casting, once he has landed
        // (`sdk_ENGINE_TP`, `0x54D9D0`; docs/re/ai.md, "Followers", "The hero").
        let puts = body.engine_puts();
        if follower
            .puts_seen
            .replace(puts)
            .is_some_and(|seen| seen != puts)
        {
            follower.carried = true;
        }
        if follower.carried && body.landing() {
            continue;
        }
        let carried = std::mem::take(&mut follower.carried);
        let master = master_at.translation;
        let here = transform.translation;
        // The first point behind the master, round about it, where it may stand on the master's
        // floor, put there on its own with a way to the master; else it stays (`0x4EBF20`).
        let level = body.level();
        let of = follower.master;
        let floors = (heights.floor_number(level), heights.floor_number(way.level));
        let radius = minds::put_radius(zoom, carried.then(|| mind.size()));
        let put_near = |commands: &mut Commands| {
            let put = near_master(master, heading(master_at), floors, radius, &heights);
            if let Some((at, level)) = put {
                debug!("followers: {entity} is put near {} at {at:?}", of);
                commands
                    .entity(entity)
                    .remove::<Walk>()
                    .insert((PutAt { at, level }, crate::npcs::JustPlaced));
            }
            if put.is_none() {
                debug!("followers: {entity} finds no point near {of} to be put at");
            }
            put.is_some()
        };
        // Carried, its home is the master's new place, and it is put near him, else on his place
        // with his floor (`0x4EC21A`–`0x4EC234`).
        if carried {
            mind.home = spot(master);
            if !put_near(&mut commands) {
                debug!("followers: {entity} is put on {of}'s place");
                commands
                    .entity(entity)
                    .remove::<Walk>()
                    .insert((PutAt { at: master, level }, crate::npcs::JustPlaced));
            }
            continue;
        }
        // Its cast runs its course (the AI's state 6).
        if casting {
            continue;
        }
        // Farther than 2,000 it leaves its fight to be put near the master that stands, no walk
        // of its (`0x545E0E`).
        if minds::pulled(spot(here), spot(master), body.moving().is_none()) {
            if put_near(&mut commands) {
                mind.called_off();
            }
            continue;
        }
        if mind.fighting() {
            continue;
        }
        // One of the flag 4 seeks no fight: within 400 of its master and standing, it runs from a
        // creature that comes at the master as the alert reaches it (`0x4E0010`, `0x539F60`).
        if follower.escorted && runs.contains(&entity) {
            debug!("followers: {entity} runs from the fight");
            let walk = flight(
                here,
                master,
                (way.level, floors.0),
                mind.run,
                (&heights, &mut dice.0),
            );
            follower.stepping_off = false;
            commands.entity(entity).insert(walk);
            continue;
        }
        // A creature that comes at the master sends the follower its alert reaches
        // ([`alerts`]).
        let defends = sent
            .iter()
            .find(|&&(one, _)| one == entity)
            .map(|&(_, foe)| foe);
        // While the master attacks: the second of the hero's hostiles near the master, else the
        // master's target (`0x4F4044`).
        let target = attack
            .and_then(crate::attack::Attack::target)
            .or(playing.map(crate::making::Playing::target))
            .or(making.map(|making| making.target))
            .filter(|&target| target != follower.master && others.contains(target));
        let second = nearest
            .hostiles
            .get(1)
            .and_then(|&second| others.get(second).ok())
            .map(|(second, at, _)| (second, spot(at.translation())));
        // The alert comes in the update of the creature that comes at the master; the follower's
        // own behaviour takes its master's target, both after the tick's fight (#4300).
        let entry = if defends.is_some() {
            minds::Entry::Sent
        } else {
            minds::Entry::Own
        };
        // Its behaviour, which takes them, runs walking or standing, but not within the band of
        // 150 to 240 about the master, where it stands until an alert or a blow (`0x5445E6`,
        // `0x4EE030`; docs/re/ai.md, "Followers").
        let behaves = minds::keeps(spot(here), spot(master)) != Keeps::Stands;
        let foe = defends
            .or_else(|| {
                behaves
                    .then(|| mind.helps(spot(master), target, second))
                    .flatten()
            })
            .filter(|_| !follower.escorted);
        if let Some(foe) = foe
            && mind.send_at(foe)
        {
            mind.enters(entry, false);
            debug!("followers: {entity} goes at {foe} for {}", follower.master);
            follower.stepping_off = false;
            commands.entity(entity).remove::<Walk>();
            continue;
        }
        // At the master's gait, its last step's as it stands, and a run before its first
        // (`0x4F6100`). Its walk stops within `minds::ARRIVES` (170) of its master on the
        // master's floor (`+0x160 == +0x24`, `0x4F4770`, `0x5987E8`), or for a mounted follower
        // once farther than [`MOUNTED_FOLLOWS_FROM`] (270) to within [`MOUNTED_ARRIVES`] (200)
        // (`0x4F4770`; docs/re/horses.md, "The control and the gait").
        let runs = body.gait() != Some(Gait::Walk);
        let master_entity = follower.master;
        let master_level = body.level();
        let same_floor = way.level == master_level;
        let mounted = seat.and_then(crate::riding::Seat::ridden).is_some();
        if mounted {
            let d = (master - here).xz().length();
            let to_master_mounted = || {
                let walk = if runs {
                    Walk::run(master, way.level, mind.run)
                } else {
                    Walk::to(master, way.level, mind.speed)
                };
                walk.onto(master_level)
                    .within(MOUNTED_ARRIVES)
                    .tracking(master_entity)
            };
            let nearest_hostile = (!nearest.hostiles.is_empty()).then_some(nearest.distance);
            let reaims = !follower.escorted || minds::escort_reaimed(nearest_hostile);
            if minds::keeps(spot(here), spot(master)) == Keeps::PutNear {
                if follower.escorted && mind.is_child() {
                    mind.partner_far(d, &mut dice.0);
                } else {
                    put_near(&mut commands);
                }
            } else if walk.is_some() {
                if d <= MOUNTED_ARRIVES && same_floor {
                    commands.entity(entity).remove::<Walk>();
                } else if (d > MOUNTED_FOLLOWS_FROM || !same_floor) && reaims {
                    commands.entity(entity).insert(to_master_mounted());
                }
            } else if d > MOUNTED_FOLLOWS_FROM || !same_floor {
                debug!(
                    "followers: mounted {entity} walks to {} from {d:.0}",
                    follower.master
                );
                commands.entity(entity).insert(to_master_mounted());
            }
            continue;
        }
        let to_master = || {
            let walk = if runs {
                Walk::run(master, way.level, mind.run)
            } else {
                Walk::to(master, way.level, mind.speed)
            };
            walk.onto(master_level)
                .within(minds::ARRIVES)
                .tracking(master_entity)
        };
        let nearest_hostile = (!nearest.hostiles.is_empty()).then_some(nearest.distance);
        if walk.is_some() {
            // One of the flag 4 heads again but while a hostile is near the hero (`0x4F4F10`).
            let reaims = !follower.escorted || minds::escort_reaimed(nearest_hostile);
            match minds::on_the_way(
                spot(here),
                spot(master),
                same_floor,
                follower.stepping_off,
                reaims,
            ) {
                Some(OnTheWay::PutNear) => {
                    put_near(&mut commands);
                }
                Some(OnTheWay::HeadsAgain) => {
                    commands.entity(entity).insert(to_master());
                }
                Some(OnTheWay::Stops) => {
                    commands.entity(entity).remove::<Walk>();
                }
                None => {}
            }
            continue;
        }
        follower.stepping_off = false;
        // A healer standing by its wounded master heals it, before it follows (#2895).
        if let Some(health) = wounds
            && minds::heals_master(
                mind.spell,
                spot(here),
                spot(master),
                (health.current, health.most),
            )
        {
            debug!(
                "followers: {entity} heals {} at {}/{}",
                follower.master, health.current, health.most
            );
            commands
                .entity(entity)
                .insert(crate::creature_casts::Casting::new(
                    opensacred_rules::casts::HEAL,
                    0,
                    follower.master,
                    master,
                ));
            continue;
        }
        // One of the flag 4 in the hero's danger, after its put from farther than 1,500 and but a
        // healer (`0x4EF2E8`): farther than 500 from the master it stands (`0x4F363D`); nearer
        // it is ordered off, which its step off or its walk to the master overwrites
        // (`0x539F60`).
        let fighting = attack.and_then(crate::attack::Attack::target).is_some()
            || playing.is_some()
            || making.is_some();
        let keeps = minds::keeps(spot(here), spot(master));
        let danger = follower.escorted
            && keeps != Keeps::PutNear
            && u16::from(mind.spell) != opensacred_rules::casts::HEAL
            && minds::escort_danger(nearest_hostile, fighting);
        if minds::escort_stands(spot(here), spot(master), danger) {
            continue;
        }
        let flees = minds::escort_flees(spot(here), spot(master), danger);
        match keeps {
            // A child escort of the flag 4 goes dormant farther than 1,500 instead of being put
            // near the hero (`0x4EF3BC`–`0x4EF448`; docs/re/ai.md, "The scripts' hired followers").
            Keeps::PutNear if follower.escorted && mind.is_child() => {
                mind.partner_far((master - here).xz().length(), &mut dice.0);
            }
            Keeps::PutNear => {
                put_near(&mut commands);
            }
            Keeps::Walks => {
                let d = (master - here).xz().length();
                debug!(
                    "followers: {entity} walks to {} from {d:.0}",
                    follower.master
                );
                commands.entity(entity).insert(to_master());
            }
            Keeps::Stands => {}
            // The bats never step off.
            Keeps::StepsOff if BATS.contains(&mind.creature) => {}
            Keeps::StepsOff => {
                // The first of its points with a way to it on its floor, else the last
                // (`0x4F7710`): the ground, or a floor of its building up to its own; on an inside
                // whose floors are not known, its own.
                let floor = heights.floor(way.level);
                let onto = |on: u8| match floor {
                    None => way.level,
                    Some(_) if on == 0 => None,
                    Some((building, _)) => {
                        heights.floor_level(building, usize::from(on)).or(way.level)
                    }
                };
                let on_floor = floor.map_or(0, |(_, floor)| floor);
                let radius = opensacred_rules::ways::radius(mind.creature);
                let reaches = |&(to, on): &(minds::Spot, u8)| {
                    crate::ai::way_onto_wide(
                        here,
                        way.level,
                        (to, Some(onto(on))),
                        radius,
                        &heights,
                    )
                };
                // One of the flag 4 tries its ten points 220 off at random, testing each by the
                // straight way on its own floor (`0x4EF613`, `0x4FCC80` with own id and flag 0),
                // and where it reaches none stands, or flees in danger, its flight's order left.
                let straight = |&(to, _): &(minds::Spot, u8)| {
                    crate::paths::straight(here.xz(), Vec2::new(to.x, to.y), |cell| {
                        heights
                            .line_level(cell, usize::from(on_floor))
                            .is_some_and(|at| heights.walkable_on(cell, at))
                    })
                };
                let (to, on) = if follower.escorted {
                    let points = minds::escort_stepping_off(spot(master), on_floor, &mut dice.0);
                    match points.iter().copied().find(straight) {
                        Some(point) => point,
                        None => {
                            if flees {
                                debug!("followers: {entity} flees in its master's danger");
                                let walk = flight(
                                    here,
                                    master,
                                    (way.level, floors.0),
                                    mind.run,
                                    (&heights, &mut dice.0),
                                );
                                commands.entity(entity).insert(walk);
                            }
                            continue;
                        }
                    }
                } else {
                    let points = minds::stepping_off(
                        spot(master),
                        heading(master_at),
                        on_floor,
                        &mut dice.0,
                    );
                    points.iter().copied().find(reaches).unwrap_or(points[3])
                };
                debug!("followers: {entity} steps off to {to:?} on floor {on}");
                follower.stepping_off = true;
                let to = Vec3::new(to.x, here.y, to.y);
                let walk = if runs {
                    Walk::run(to, way.level, mind.run)
                } else {
                    Walk::to(to, way.level, mind.speed)
                };
                commands
                    .entity(entity)
                    .insert(walk.onto(onto(on)).stepping_off());
            }
        }
    }
}

/// A follower of the hero walks and runs at the hero's pace, its walk's and run's clips with it
/// (`0x585070`: a creature of the flags `0x104` whose master lists it takes its master's pace),
/// times its own time's factor, the effect 15's (`0x537160`); the mounted, which
/// keep their own, are not followers of the game.
fn paces(
    hero: Option<Res<crate::hero::Hero>>,
    heroes: Query<(), With<Body>>,
    mut followers: Query<
        (
            &Follower,
            &mut Mind,
            &mut crate::npcs::Npc,
            Option<&crate::effects::Effects>,
        ),
        Without<Dies>,
    >,
) {
    let Some(hero) = hero else {
        return;
    };
    for (follower, mut mind, mut npc, effects) in &mut followers {
        if !heroes.contains(follower.master) {
            continue;
        }
        let time = effects.map_or(1.0, |effects| {
            opensacred_rules::fight::time_factor(&effects.list())
        });
        let pace = hero.pace;
        if (npc.pace() - pace).abs() > PACE_DIFFERS || (npc.time() - time).abs() > PACE_DIFFERS {
            debug!(
                "followers: {} keeps its master's pace {pace:.2} (time {time:.2})",
                mind.creature
            );
            crate::npcs::repace(&mut mind, &mut npc, pace, time);
        }
    }
}

/// How far a follower's pace may stand off its master's before it takes it again.
const PACE_DIFFERS: f32 = 1e-4;

/// As the fallen hero rises, each follower of its takes its health back (`0x53E460`).
fn risen(
    rose: On<Remove<Dies>>,
    heroes: Query<(), With<Body>>,
    mut followers: Query<(&Follower, &mut Health), Without<Dies>>,
) {
    if !heroes.contains(rose.entity) {
        return;
    }
    for (follower, mut health) in &mut followers {
        if follower.master == rose.entity {
            health.current = health.most;
        }
    }
}

/// Each follower of the hero that a script keeps to rise again (`npcs::RisesAgain`), as it falls
/// unconscious (the AI's dying state `0x53E7C0`, its block `0x53E9FA`–`0x53EAD1`; #3087): white
/// butterflies circle its head for its 20 s of lying (`knockouts::fainted`) and it speaks its line
/// of one that falls unconscious (`voices::FAINTS`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn faint(
    mut commands: Commands,
    mut lines: MessageWriter<crate::voices::Speak>,
    heroes: Query<(), With<Body>>,
    fallen: Query<(Entity, &Follower, &Dies), (Added<Dies>, With<RisesAgain>)>,
) {
    for (entity, follower, dies) in &fallen {
        if dies.fallen || dies.sudden || !heroes.contains(follower.master) {
            continue;
        }
        debug!("followers: {entity} falls unconscious");
        crate::knockouts::fainted(&mut commands, entity);
        lines.write(crate::voices::Speak {
            speaker: entity,
            group: crate::voices::FAINTS,
        });
    }
}

/// How long a follower that rises again lies dead, in seconds (`0x53FB40`: 20.0 at `0x890798`).
const LIES_BEFORE_RISING: f32 = 20.0;

/// Raises each dead follower of the hero that a script keeps to rise (`npcs::RisesAgain`,
/// `+0x2B7` bit 8, #2459) once it has lain 20 s (the dying action's lying step `0x53FB40`, then
/// `0x53E460`): its mind and its place in the way back, out of its fight, its health full, and its
/// bleeding, poison and knock-out ended;
/// it stays in the hero's list throughout. A follower of a creature does not rise.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn rise_again(
    mut commands: Commands,
    time: Res<Time>,
    heroes: Query<(), With<Body>>,
    mut dead: Query<
        (
            Entity,
            &Follower,
            &mut Stashed,
            &mut Health,
            Option<&mut crate::effects::Effects>,
        ),
        (With<Dies>, With<RisesAgain>),
    >,
) {
    for (entity, follower, mut stashed, mut health, effects) in &mut dead {
        if !heroes.contains(follower.master) {
            continue;
        }
        stashed.lain += time.delta_secs();
        if stashed.lain < LIES_BEFORE_RISING {
            continue;
        }
        health.current = health.most;
        if let Some(mut effects) = effects {
            effects.rise();
        }
        info!(
            "followers: {entity}, a {}, rises at {}/{}",
            stashed.mind.creature, health.current, health.most
        );
        lift(&mut commands, entity, &stashed);
    }
}

/// Raises each kept follower of the hero `hero` ([`Follower::listed`], not the summoned nor the
/// raised), whose level stands below the hero's new level `level` scaled, as the hero's own
/// setting of its level raises those of its list it keeps (`0x564D60` at its end;
/// `npcs::level_follower`).
pub(crate) fn rise_with(world: &mut World, hero: Entity, level: u32) {
    let followers: Vec<Entity> = world
        .query::<(Entity, &Follower)>()
        .iter(world)
        .filter(|(_, follower)| follower.master == hero && follower.listed)
        .map(|(entity, _)| entity)
        .collect();
    for follower in followers {
        crate::npcs::level_follower(world, follower, level, false);
    }
}

/// Sends each follower not fighting of a master struck by a creature at a foe (the event 5's
/// handler's tail, `0x535E8F`; docs/re/ai.md, "Its foes", #4131): the second nearest of the hero's
/// hostiles where it stands within 300 of the master, else the attacker
/// (`opensacred_rules::minds::answers_strike`). It sends none of the flag 4, not being of the flag
/// `0x100`, nor the Vampiress's guarding bat, which takes her strikes on itself instead (`+0x260`
/// bit 2, #4103). One of the flag 4 of a script's spell near its master it stops and wakes
/// instead (`opensacred_rules::minds::escort_woken`), so that a healer walking by its master
/// heals it at once. None while the master makes an art that sets its `+0x200` bit `0x10`
/// (`0x534FB2`; docs/re/fight.md, "A strike at a holder of the bit `0x10`").
fn answer_strikes(
    mut commands: Commands,
    mut hits: MessageReader<crate::fight::Hit>,
    nearest: Res<Nearest>,
    places: Query<&GlobalTransform>,
    foes: Query<(), (With<Mind>, Without<Dies>)>,
    mut followers: Query<(Entity, &mut Mind, &mut Follower), Without<Dies>>,
    arts: Query<(&crate::making::Making, &crate::making::Playing)>,
) {
    for hit in hits.read() {
        if hit.attacker == hit.target || !foes.contains(hit.attacker) {
            continue;
        }
        if arts
            .get(hit.target)
            .is_ok_and(|(making, playing)| playing.holds_bit(making.art))
        {
            continue;
        }
        let Ok(master) = places.get(hit.target).map(GlobalTransform::translation) else {
            continue;
        };
        let second = nearest
            .hostiles
            .get(1)
            .filter(|&&second| foes.contains(second))
            .and_then(|&second| Some((second, spot(places.get(second).ok()?.translation()))));
        let foe = minds::answers_strike(spot(master), hit.attacker, second);
        for (entity, mut mind, mut follower) in &mut followers {
            if follower.master != hit.target {
                continue;
            }
            if follower.escorted {
                let here = places.get(entity).map(GlobalTransform::translation);
                if here.is_ok_and(|here| minds::escort_woken(mind.spell, spot(here), spot(master)))
                {
                    debug!(
                        "followers: {entity} stops and wakes, as {} struck {}",
                        hit.attacker, hit.target
                    );
                    mind.wake();
                    follower.stepping_off = false;
                    commands.entity(entity).remove::<Walk>();
                }
                continue;
            }
            // One that fights sends itself nothing (`0x4EB890` of 0 at `0x535E8F`).
            let guards = mind.mark() & opensacred_rules::arts::BAT_GUARDS != 0;
            if guards || mind.fighting() || !mind.send_at(foe) {
                continue;
            }
            // In the update of its master's striker, or between two ticks for a missile, after
            // the tick's fight (#4300); no creature holds a gun.
            mind.enters(crate::ai::hit_entry(hit, false), false);
            debug!(
                "followers: {entity} goes at {foe}, as {} struck {}",
                hit.attacker, hit.target
            );
            follower.stepping_off = false;
            commands.entity(entity).remove::<Walk>();
        }
    }
}

/// The followers' post-[`Step::Npcs`] systems, including chained corpse raising, ordered after
/// [`crate::spells::Updated`] and before [`Step::Models`].
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Updated;

/// The followers and the summonings that make them.
pub struct FollowersPlugin;

impl Plugin for FollowersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Dice>()
            .init_resource::<List>()
            .add_systems(OnEnter(AppState::InGame), |mut list: ResMut<List>| {
                list.0.clear();
            })
            .add_systems(Update, keep_list.in_set(crate::frame::Playing))
            .add_systems(
                Update,
                (
                    (make, chain, faint, rise_again)
                        .chain()
                        .in_set(crate::frame::Playing),
                    take_hires.run_if(any_with_component::<Hired>),
                )
                    .chain()
                    .in_set(Updated)
                    .after(crate::spells::Updated)
                    .after(Step::Npcs)
                    .before(Step::Models),
            )
            .add_systems(
                Update,
                keep.after(crate::ai::Thinks)
                    .in_set(Step::Crowd)
                    .run_if(crate::frame::ticked),
            )
            .add_systems(Update, paces.in_set(Step::Crowd))
            .add_systems(
                Update,
                answer_strikes.in_set(Step::Crowd).before(crate::ai::Thinks),
            )
            .add_observer(risen)
            .add_observer(end_raised);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn a_scripts_escort_takes_the_flag_4_in_place_of_the_followers_and_keeps_it_hired_again() {
        let mut world = World::new();
        let hero = world.spawn(Body::standing()).id();
        let creature = |flags, side| {
            let mut mind = Mind::new(
                Vec3::ZERO,
                flags,
                (false, false),
                None,
                [70.0, 180.0],
                (76, 2),
            );
            mind.side = side;
            mind
        };
        // A `CreateNPC` escort (`0x10B`, #5575) ORs flag 4 alone without masking other bits or
        // changing its side.
        let create_escort = world
            .spawn((creature(0x4001, 6), Hired(Hire::Escorts)))
            .id();
        // A `SetNPCState` escort (`ByState`) goes through `sdk_HIRE` first: masked flags, side 3.
        let state_escort = world
            .spawn((creature(0x4001, 6), Hired(Hire::Escorts), ByState))
            .id();
        take_hires(&mut world);
        let mind = world.get::<Mind>(create_escort).unwrap();
        assert!(!mind.follows());
        assert_eq!(mind.flags, 0x4001 | minds::ESCORTED);
        assert_eq!(mind.side, 6);
        assert!(world.get::<Follower>(create_escort).unwrap().escorted());
        let mind = world.get::<Mind>(state_escort).unwrap();
        assert!(!mind.follows());
        assert_eq!(mind.flags, minds::ESCORTED);
        assert_eq!(mind.side, HIRED_SIDE);
        assert!(world.get::<Follower>(state_escort).unwrap().escorted());
        // A load's party hires its escort again with the mask (`0x60BB41`), and its other
        // followers as followers.
        let again = world.spawn(creature(0x2001, 3)).id();
        rehire(&mut world, again, hero, (true, true));
        assert_eq!(
            world.get::<Mind>(again).unwrap().flags,
            0x2000 | minds::ESCORTED
        );
        let hired = world.spawn(creature(0x2001, 3)).id();
        rehire(&mut world, hired, hero, (false, true));
        assert_eq!(
            world.get::<Mind>(hired).unwrap().flags,
            0x2000 | minds::FOLLOWS
        );
    }

    #[test]
    fn the_list_appends_a_hire_and_gives_a_leavers_place_to_its_last() {
        let e = |n: u32| Entity::from_raw_u32(n).expect("an entity");
        let mut list = Vec::new();
        // Hired in one frame: by their indices.
        kept_list(&mut list, vec![e(9), e(3)]);
        assert_eq!(list, [e(3), e(9)]);
        // Hired later, whatever its index: after them.
        kept_list(&mut list, vec![e(3), e(9), e(1)]);
        assert_eq!(list, [e(3), e(9), e(1)]);
        // The first leaves: the last takes its place.
        kept_list(&mut list, vec![e(9), e(1)]);
        assert_eq!(list, [e(1), e(9)]);
        // Two leave at once, the last among them: each place taken in turn.
        let mut list = vec![e(1), e(2), e(3), e(4)];
        kept_list(&mut list, vec![e(2), e(3)]);
        assert_eq!(list, [e(3), e(2)]);
        // Nothing changes: nothing moves.
        kept_list(&mut list, vec![e(2), e(3)]);
        assert_eq!(list, [e(3), e(2)]);
    }

    #[test]
    fn a_struck_masters_followers_go_at_the_second_hostile_near_it_else_at_the_attacker() {
        use bevy::ecs::system::RunSystemOnce;

        let mut world = World::new();
        world.init_resource::<Messages<crate::fight::Hit>>();
        world.init_resource::<Nearest>();
        let at = |x: f32| GlobalTransform::from_translation(Vec3::new(x, 0.0, 0.0));
        let creature = |kind| {
            Mind::new(
                Vec3::ZERO,
                0,
                (false, false),
                None,
                [70.0, 180.0],
                (kind, 2),
            )
        };
        let follower = |kind| {
            let mut mind = creature(kind);
            mind.flags = minds::FOLLOWS;
            mind.side = HIRED_SIDE;
            mind
        };
        let hero = world.spawn(at(0.0)).id();
        let far_master = world.spawn(at(1_000.0)).id();
        let goblin = world.spawn((creature(76), at(100.0))).id();
        let second = world.spawn((creature(76), at(250.0))).id();
        world.resource_mut::<Nearest>().hostiles = vec![goblin, second];
        // Hers, free; hers, fighting another; her escort of the flag 4; her guarding bat; the far
        // master's, free.
        let free = world
            .spawn((follower(76), Follower::of(hero), at(50.0)))
            .id();
        let busy = world
            .spawn((follower(76), Follower::of(hero), at(50.0)))
            .id();
        // Fighting, and decided since, so that the event would take it.
        let sight = opensacred_rules::minds::Pursuit {
            here: minds::Spot::new(50.0, 0.0),
            hero: minds::Spot::new(0.0, 0.0),
            walk: None,
            striking: false,
            health: Some((100, 100)),
            target_makes: false,
            listed: None,
            targeted: false,
            hero_size: 20,
            outdoors: true,
            fly_slot: false,
            ghost: false,
            ground: true,
            strikes_down: false,
            levels_meet: true,
            way: true,
            held: None,
            hired: false,
            boss: false,
            target_level: 1,
            time: 1.0,
        };
        let mut mind = world.get_mut::<Mind>(busy).unwrap();
        assert!(mind.send_at(hero));
        mind.thinks
            .pursue(&sight, || true, &mut crate::spawning::Rng::of(1, 2, 3));
        let escort = Follower {
            escorted: true,
            ..Follower::of(hero)
        };
        let escort = world.spawn((follower(76), escort, at(50.0))).id();
        let mut bat = follower(596);
        bat.bat_marked(opensacred_rules::arts::bat_mark(596));
        let bat = world.spawn((bat, Follower::of(hero), at(50.0))).id();
        let theirs = world
            .spawn((follower(76), Follower::of(far_master), at(950.0)))
            .id();
        let hit = |attacker, target| crate::fight::Hit {
            attacker,
            target,
            share: 1.0,
            ranged: false,
            art: None,
            fixed: None,
            kind: crate::fight::Kind::Plain,
            word: crate::fight::Word::None,
            ward: false,
            object: false,
            weapon: None,
        };
        world.write_message(hit(goblin, hero));
        world.write_message(hit(goblin, far_master));
        world.run_system_once(answer_strikes).unwrap();
        let foe = |entity| world.get::<Mind>(entity).unwrap().foe();
        // Hers at the second hostile, 250 from her; the far master's at its attacker.
        assert_eq!(foe(free), Some(second));
        assert_eq!(foe(theirs), Some(goblin));
        // The busy one keeps its fight; the escort and the guarding bat go at none.
        assert_eq!(foe(busy), Some(hero));
        assert_eq!(foe(escort), None);
        assert_eq!(foe(bat), None);
        // Struck while she makes the Seraphim's 1018, which sets her bit `0x10`, they answer not.
        world.get_mut::<Mind>(free).unwrap().called_off();
        world.entity_mut(hero).insert((
            crate::making::Making {
                art: 1018,
                target: goblin,
                point: None,
                level: None,
            },
            crate::making::Playing::stand_in(goblin),
        ));
        world.write_message(hit(goblin, hero));
        world.run_system_once(answer_strikes).unwrap();
        assert_eq!(world.get::<Mind>(free).unwrap().foe(), None);
    }

    #[test]
    fn an_alert_walks_its_masters_list_ended_by_a_follower_at_its_comer_or_a_far_or_moving_escort()
    {
        // docs/re/ai.md, "Followers", "Its flight" (`0x4E0010`).
        let mut world = World::new();
        let [master, comer, other, a, b, c] = [(); 6].map(|()| world.spawn_empty().id());
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        let one = |entity, x: f32| Alerted {
            entity,
            master,
            at: at(x),
            escorts: false,
            guards: false,
            foe: None,
            busy: false,
            moves: false,
        };
        let comers = [(comer, at(100.0), false)];
        let alert = |listed: &[Alerted], hostile: &[Entity]| {
            alerts(
                listed,
                &comers,
                |_| Some(at(0.0)),
                |one, _| hostile.contains(&one),
            )
        };
        let hostile = [a, b, c];
        // The first idle one hostile to the comer is sent, and the alert ends there.
        assert_eq!(
            alert(&[one(a, 50.0), one(b, 50.0)], &hostile),
            (vec![(a, comer)], vec![])
        );
        // One that fights the comer already ends it before the next; one that fights another is
        // passed by, as one not hostile to the comer is.
        let at_comer = Alerted {
            foe: Some(comer),
            busy: true,
            ..one(a, 50.0)
        };
        let at_other = Alerted {
            foe: Some(other),
            busy: true,
            ..one(a, 50.0)
        };
        assert_eq!(alert(&[at_comer, one(b, 50.0)], &hostile), (vec![], vec![]));
        assert_eq!(
            alert(&[one(b, 50.0), at_comer], &hostile),
            (vec![(b, comer)], vec![])
        );
        assert_eq!(
            alert(&[at_other, one(b, 50.0)], &hostile),
            (vec![(b, comer)], vec![])
        );
        assert_eq!(
            alert(&[one(a, 50.0), one(b, 50.0)], &[b]),
            (vec![(b, comer)], vec![])
        );
        // The guarding bat is passed by.
        let bat = Alerted {
            guards: true,
            ..one(a, 50.0)
        };
        assert_eq!(
            alert(&[bat, one(b, 50.0)], &hostile),
            (vec![(b, comer)], vec![])
        );
        // Escorts within 400 run, the alert going on; a moving one or one beyond 400 ends it.
        let escort = |entity, x| Alerted {
            escorts: true,
            ..one(entity, x)
        };
        assert_eq!(
            alert(
                &[escort(a, 300.0), escort(b, 400.4), one(c, 50.0)],
                &hostile
            ),
            (vec![(c, comer)], vec![a, b])
        );
        let walking = Alerted {
            moves: true,
            ..escort(a, 50.0)
        };
        assert_eq!(
            alert(&[walking, escort(b, 50.0)], &hostile),
            (vec![], vec![])
        );
        assert_eq!(
            alert(&[escort(a, 401.0), escort(b, 50.0), one(c, 50.0)], &hostile),
            (vec![], vec![])
        );
        // A comer beyond 350 of the master raises no alert.
        let far = [(comer, at(400.0), false)];
        assert_eq!(
            alerts(&[one(a, 50.0)], &far, |_| Some(at(0.0)), |_, _| true),
            (vec![], vec![])
        );
    }

    #[test]
    fn a_put_takes_the_masters_floor_number_and_its_own_at_the_point_the_ground_where_none() {
        // docs/re/ai.md, "Followers", "Put near the master" (`0x4EBF20`, `0x6354D0`).
        let heights = crate::terrain::tests::two_floors();
        let first = Some((0, 0, 1));
        let cell = |at: Vec3| crate::paths::cell_of(at.x, at.z);
        // A master upstairs puts a follower on the ground about him, off the house, his floor's
        // number naming the ground there.
        let upstairs = crate::iso::ground(5.5, 4.5);
        let (at, level) = near_master(
            upstairs,
            0.0,
            (2, 0),
            minds::put_radius(1.0, None),
            &heights,
        )
        .unwrap();
        assert_eq!(level, None);
        assert_eq!(heights.building_at(cell(at)), None);
        // A follower upstairs is put on the ground about a master outside.
        let outside = crate::iso::ground(5.5, 30.5);
        let (at, level) =
            near_master(outside, 0.0, (0, 1), minds::put_radius(1.0, None), &heights).unwrap();
        assert_eq!(level, None);
        assert!(heights.walkable_on(cell(at), None));
        // Near a master on floor 1, one on floor 1 too stands on it over the house's mass; one on
        // the ground passes that point, which its own floor refuses, for one it may stand on.
        let inside = crate::iso::ground(5.5, 5.5);
        let (over, level) =
            near_master(inside, 4.0, (1, 1), minds::put_radius(10.0, None), &heights).unwrap();
        assert_eq!(level, first);
        assert!(!heights.walkable_on(cell(over), None));
        let (beside, level) =
            near_master(inside, 4.0, (1, 0), minds::put_radius(10.0, None), &heights).unwrap();
        assert_eq!(level, None);
        assert!(
            heights.walkable_on(cell(beside), None) && heights.walkable_on(cell(beside), first)
        );
        assert_ne!(cell(beside), cell(over));
    }

    #[test]
    fn an_escorts_flight_goes_onto_its_masters_floor_number_at_its_point() {
        // docs/re/ai.md, "Followers", "Its flight" (`0x539F60`, `0x53A0F7`).
        use bevy::ecs::system::RunSystemOnce;

        let mut world = World::new();
        world.insert_resource(Dice(Rng::of(1, 2, 3)));
        world.insert_resource(crate::terrain::tests::two_floors());
        world.init_resource::<Nearest>();
        world.init_resource::<List>();
        let master = crate::iso::ground(5.5, 5.5);
        let here = crate::iso::ground(5.5, 8.5);
        // A goblin of the side 2, hostile, that fights the hero.
        let mut goblin = Mind::new(Vec3::ZERO, 1, (false, false), None, [70.0, 180.0], (76, 2));
        goblin.side = 2;
        assert!(goblin.sent_at() && goblin.hostile());
        world.spawn((
            goblin,
            GlobalTransform::from_translation(crate::iso::ground(6.5, 8.5)),
        ));
        let hero = world
            .spawn((
                Transform::from_translation(master),
                Body::standing_on(Some((0, 0, 1))),
            ))
            .id();
        let mut mind = Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (76, 2));
        mind.flags = minds::ESCORTED;
        mind.side = HIRED_SIDE;
        let run = mind.run;
        let escort = world
            .spawn((
                mind,
                Follower {
                    escorted: true,
                    ..Follower::of(hero)
                },
                Transform::from_translation(here),
                InTheWay::of(0, 0, None),
            ))
            .id();
        world.run_system_once(keep).unwrap();
        let from = (here - master).xz();
        let to = here.xz() + from.normalize() * RUNS_BEYOND;
        let to = Vec3::new(to.x, here.y, to.y);
        let moment = crate::doings::Moment::default();
        let saved = |walk: &Walk| crate::doings::Saves::saved(walk, &moment);
        // Off the house his floor 1 names the ground there.
        assert_eq!(
            world.get::<Walk>(escort).and_then(saved),
            saved(&Walk::run(to, None, run).onto(None))
        );
    }

    /// A world of `heights` with the hero standing at the origin and an escort of his at `x`,
    /// walking to `walks` where given, the hero's nearest hostile at `hostile` where given;
    /// the escort after a tick of [`keep`].
    fn escort_after(
        heights: Heights,
        x: f32,
        walks: Option<Vec3>,
        hostile: Option<f32>,
    ) -> (World, Entity) {
        use bevy::ecs::system::RunSystemOnce;

        let mut world = World::new();
        world.insert_resource(Dice(Rng::of(1, 2, 3)));
        world.insert_resource(heights);
        world.init_resource::<List>();
        let mut nearest = Nearest::default();
        if let Some(d) = hostile {
            nearest.hostiles = vec![world.spawn_empty().id()];
            nearest.distance = d;
        }
        world.insert_resource(nearest);
        let hero = world
            .spawn((Transform::from_translation(Vec3::ZERO), Body::standing()))
            .id();
        let mut mind = Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (76, 2));
        mind.flags = minds::ESCORTED;
        mind.side = HIRED_SIDE;
        let mut escort = world.spawn((
            mind,
            Follower {
                escorted: true,
                ..Follower::of(hero)
            },
            Transform::from_translation(Vec3::new(x, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
        ));
        if let Some(to) = walks {
            escort.insert(Walk::run(to, None, 180.0));
        }
        let escort = escort.id();
        world.run_system_once(keep).unwrap();
        (world, escort)
    }

    #[test]
    fn an_escort_in_danger_flees_on_unaimed_and_is_put_near_from_afar() {
        // docs/re/ai.md, "The scripts' hired followers" (`0x4F4F10`, `0x4EF2E8`, `0x539F60`).
        let away = Vec3::new(1_000.0, 0.0, 0.0);
        let target = |(world, escort): (World, Entity)| world.get::<Walk>(escort).map(Walk::target);
        // Fleeing 300 off while a hostile is near the hero, it runs on; with none it heads for
        // its master again.
        let field = crate::ai::tests::open_field;
        assert_eq!(
            target(escort_after(field(), 300.0, Some(away), Some(200.0))),
            Some(away)
        );
        assert_eq!(
            target(escort_after(field(), 300.0, Some(away), None)),
            Some(Vec3::ZERO)
        );
        // Standing 1,600 off in danger, it is put near its master.
        let (world, escort) = escort_after(field(), 1_600.0, None, Some(200.0));
        assert!(world.get::<PutAt>(escort).is_some());
        // Standing 100 off in danger with no point to step off to, it flees from its master;
        // out of danger it stands.
        let (world, escort) = escort_after(Heights::default(), 100.0, None, Some(200.0));
        let walk = world.get::<Walk>(escort).unwrap();
        assert!(
            walk.runs() && walk.target().x > 100.0,
            "{:?}",
            walk.target()
        );
        let (world, escort) = escort_after(Heights::default(), 100.0, None, None);
        assert!(world.get::<Walk>(escort).is_none());
    }

    #[test]
    fn a_hired_creature_keeps_its_home_as_its_master_walks_and_once_let_go() {
        // docs/re/ai.md, "The scripts' hired followers": the hire and the letting go keep its
        // home (`+0x2B9`).
        use bevy::ecs::system::RunSystemOnce;

        let mut world = World::new();
        world.insert_resource(Dice(Rng::of(1, 2, 3)));
        world.init_resource::<Heights>();
        world.init_resource::<Nearest>();
        world.init_resource::<List>();
        let at = Vec3::new(300.0, 0.0, 0.0);
        let hero = world.spawn((Transform::default(), Body::standing())).id();
        let mind = Mind::new(at, 0x2001, (false, false), None, [70.0, 180.0], (76, 2));
        let home = mind.home;
        let hired = world
            .spawn((
                mind,
                Transform::from_translation(at),
                InTheWay::of(0, 0, None),
            ))
            .id();
        hire(&mut world, hired, hero, true);
        for x in [0.0, 1_000.0, 2_000.0] {
            world.get_mut::<Transform>(hero).unwrap().translation.x = x;
            world.run_system_once(keep).unwrap();
            assert_eq!(world.get::<Mind>(hired).unwrap().home, home);
        }
        world.entity_mut(hired).insert(Hired(Hire::LetsGo));
        take_hires(&mut world);
        assert!(world.get::<Follower>(hired).is_none());
        assert_eq!(world.get::<Mind>(hired).unwrap().home, home);
    }

    #[test]
    fn the_heros_teleport_puts_its_followers_near_it_at_their_size_once_it_has_landed() {
        // docs/re/ai.md, "Followers", "The hero" and "Put near the master" (`sdk_ENGINE_TP`,
        // `0x54D9D0`, `0x4EBFD7`–`0x4EC001`, `0x4EC21A`–`0x4EC234`).
        use bevy::ecs::system::RunSystemOnce;

        let carried = |heights: Heights| {
            let mut world = World::new();
            world.insert_resource(Dice(Rng::of(1, 2, 3)));
            world.insert_resource(heights);
            world.init_resource::<Nearest>();
            world.init_resource::<List>();
            let start = crate::iso::ground(10.5, 10.5);
            let hero = world
                .spawn((Transform::from_translation(start), Body::standing()))
                .id();
            let at = crate::iso::ground(14.5, 10.5);
            let mind = Mind::new(at, 0x2001, (false, false), None, [70.0, 180.0], (76, 2));
            let size = mind.size();
            let hired = world
                .spawn((
                    mind,
                    Transform::from_translation(at),
                    InTheWay::of(0, 0, None),
                ))
                .id();
            hire(&mut world, hired, hero, true);
            world.run_system_once(keep).unwrap();
            world.flush();
            assert!(world.get::<PutAt>(hired).is_none());
            // Put far off, the hero carries it once it has landed.
            let to = crate::iso::ground(100.5, 30.5);
            let mut transform = *world.get::<Transform>(hero).unwrap();
            world.get_mut::<Body>(hero).unwrap().put(
                &mut transform,
                to,
                crate::hero::Arrival::On(Some(0)),
            );
            world.entity_mut(hero).insert(transform);
            world.run_system_once(keep).unwrap();
            world.flush();
            assert!(world.get::<PutAt>(hired).is_none());
            world.get_mut::<Body>(hero).unwrap().landed();
            world.run_system_once(keep).unwrap();
            world.flush();
            assert_eq!(world.get::<Mind>(hired).unwrap().home, spot(to));
            let put = world.get::<PutAt>(hired).unwrap().at;
            (
                (put - to).xz().length(),
                f32::from(u16::try_from(size).unwrap()),
            )
        };
        // On an open field at its own size from the hero, else on the hero's place.
        let (off, size) = carried(crate::ai::tests::open_field());
        assert!((off - size).abs() < 0.01, "{off} for {size}");
        assert_eq!(carried(Heights::default()).0, 0.0);
    }

    #[test]
    fn a_follower_goes_to_its_master_at_its_last_steps_gait_and_at_a_run_before_its_first() {
        // docs/re/ai.md, "Followers", "Moving" (`0x4F6100`).
        use bevy::ecs::system::RunSystemOnce;

        let mut world = World::new();
        world.insert_resource(Dice(Rng::of(1, 2, 3)));
        world.init_resource::<Heights>();
        world.init_resource::<Nearest>();
        world.init_resource::<List>();
        let mut mind = Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (76, 2));
        mind.flags = minds::FOLLOWS;
        mind.side = HIRED_SIDE;
        let (speed, run) = (mind.speed, mind.run);
        let mut follower = |z: f32, body: Body| {
            let master = Vec3::new(0.0, 0.0, z);
            let hero = world
                .spawn((Transform::from_translation(master), body))
                .id();
            let at = Transform::from_translation(master + Vec3::X * 300.0);
            let entity = (
                mind.clone(),
                Follower::of(hero),
                at,
                InTheWay::of(0, 0, None),
            );
            (world.spawn(entity).id(), master)
        };
        let after_a_run = follower(0.0, Body::stood_after(Gait::Run));
        let after_a_walk = follower(5_000.0, Body::stood_after(Gait::Walk));
        let before_a_step = follower(10_000.0, Body::standing());
        world.run_system_once(keep).unwrap();
        let moment = crate::doings::Moment::default();
        let saved = |walk: &Walk| crate::doings::Saves::saved(walk, &moment);
        let walk = |(entity, _): (Entity, Vec3)| world.get::<Walk>(entity).and_then(saved);
        let goes = |walk: Walk| saved(&walk.onto(None).within(minds::ARRIVES));
        assert_eq!(walk(after_a_run), goes(Walk::run(after_a_run.1, None, run)));
        assert_eq!(
            walk(after_a_walk),
            goes(Walk::to(after_a_walk.1, None, speed))
        );
        assert_eq!(
            walk(before_a_step),
            goes(Walk::run(before_a_step.1, None, run))
        );
    }

    #[test]
    fn a_follower_takes_its_masters_target_walking_or_standing_but_in_its_band() {
        // docs/re/ai.md, "Followers": its behaviour runs whatever its action, out of the band of
        // 150 to 240 about the master alone (`0x5445E6`, `0x4F4044`).
        use bevy::ecs::system::RunSystemOnce;

        let mut world = World::new();
        world.insert_resource(Dice(Rng::of(1, 2, 3)));
        world.init_resource::<Heights>();
        world.init_resource::<Nearest>();
        world.init_resource::<List>();
        let at = |x: f32| Transform::from_translation(Vec3::new(x, 0.0, 0.0));
        let goblin = world
            .spawn((
                Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (76, 2)),
                GlobalTransform::from_translation(Vec3::new(400.0, 0.0, 0.0)),
            ))
            .id();
        let hero = world
            .spawn((
                at(0.0),
                Body::standing(),
                crate::making::Making {
                    art: 0,
                    target: goblin,
                    point: None,
                    level: None,
                },
            ))
            .id();
        let mut follower = |x: f32, walks: bool| {
            let mut mind = Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (76, 2));
            mind.flags = minds::FOLLOWS;
            mind.side = HIRED_SIDE;
            let mut entity =
                world.spawn((mind, Follower::of(hero), at(x), InTheWay::of(0, 0, None)));
            if walks {
                entity.insert(Walk::to(Vec3::ZERO, None, 70.0));
            }
            entity.id()
        };
        let in_band = follower(200.0, false);
        let walking_in_band = follower(220.0, true);
        let walking = follower(300.0, true);
        let near = follower(100.0, false);
        world.run_system_once(keep).unwrap();
        let foe = |entity| world.get::<Mind>(entity).unwrap().foe();
        assert_eq!(foe(in_band), None);
        assert_eq!(foe(walking_in_band), None);
        assert_eq!(foe(walking), Some(goblin));
        assert_eq!(foe(near), Some(goblin));
    }

    #[test]
    fn a_masters_raised_dead_go_in_smoke_at_their_end_dead_at_nobodys_hands() {
        let mut world = World::new();
        world.init_resource::<Messages<crate::fight::SuddenDeath>>();
        world.add_observer(end_raised);
        let hero = world.spawn(Body::standing()).id();
        let creature = world.spawn_empty().id();
        let follower = |master| Follower {
            master,
            stepping_off: false,
            escorted: false,
            listed: false,
            puts_seen: None,
            carried: false,
        };
        let mind = |flags| {
            Mind::new(
                Vec3::ZERO,
                flags,
                (false, true),
                None,
                [70.0, 180.0],
                (76, 3),
            )
        };
        let raised = minds::FOLLOWS | RAISED;
        let at = GlobalTransform::default();
        // Hers, raised; hers, hired; a creature's, raised; hers, raised and lying dead.
        let gone = world.spawn((follower(hero), mind(raised), at)).id();
        let hired = world.spawn((follower(hero), mind(minds::FOLLOWS), at)).id();
        let theirs = world.spawn((follower(creature), mind(raised), at)).id();
        let dead = world
            .spawn((follower(hero), mind(raised), at, Dies::default()))
            .id();
        world.trigger(RaisedEnd(hero));
        world.flush();
        let deaths: Vec<(Option<Entity>, Entity)> = world
            .resource_mut::<Messages<crate::fight::SuddenDeath>>()
            .drain()
            .map(|death| (death.killer, death.target))
            .collect();
        assert_eq!(deaths, [(None, gone)]);
        assert!(world.get::<Follower>(gone).is_none());
        assert_eq!(world.get::<Mind>(gone).unwrap().flags & minds::FOLLOWS, 0);
        for kept in [hired, theirs, dead] {
            assert!(world.get::<Follower>(kept).is_some());
        }
        // Its black smoke at its vertices, once.
        assert_eq!(
            world.query::<&crate::bodies::Ends>().iter(&world).count(),
            1
        );
    }

    #[test]
    fn a_follower_kept_to_rise_falls_unconscious_under_butterflies_and_speaks() {
        let mut world = World::new();
        world.init_resource::<Messages<crate::voices::Speak>>();
        let hero = world.spawn(Body::standing()).id();
        let creature = world.spawn_empty().id();
        let follower = |master| Follower {
            master,
            stepping_off: false,
            escorted: false,
            listed: true,
            puts_seen: None,
            carried: false,
        };
        // Quest 59's companion, kept to rise; one of no `0x6B`; one of a creature's; a body put
        // back lying.
        let shareefa = world
            .spawn((follower(hero), RisesAgain, Dies::default()))
            .id();
        world.spawn((follower(hero), Dies::default()));
        world.spawn((follower(creature), RisesAgain, Dies::default()));
        world.spawn((follower(hero), RisesAgain, Dies::fallen()));
        world.run_system_cached(faint).unwrap();
        world.flush();
        let speaks: Vec<(Entity, u8)> = world
            .resource_mut::<Messages<crate::voices::Speak>>()
            .drain()
            .map(|line| (line.speaker, line.group))
            .collect();
        assert_eq!(speaks, [(shareefa, crate::voices::FAINTS)]);
        // One system of butterflies, over her head alone.
        let butterflies = world
            .query::<&crate::knockouts::Unmade>()
            .iter(&world)
            .map(|unmade| unmade.bearer)
            .collect::<Vec<_>>();
        assert_eq!(butterflies, [shareefa]);
        // Once alone, at her fall.
        world.run_system_cached(faint).unwrap();
        world.flush();
        assert_eq!(
            world
                .query::<&crate::knockouts::Unmade>()
                .iter(&world)
                .count(),
            1
        );
    }

    #[test]
    fn a_let_go_follower_stops_and_one_kept_to_rise_rises_at_once_dead_or_alive() {
        // docs/re/ai.md, "Letting go" (`0x53E460(0)`, `0x54E6D0(1, 0)`).
        use crate::effects::Effects;
        use crate::npcs::Strikes;

        let mut world = World::new();
        let hero = world.spawn(Body::standing()).id();
        let goblin = world.spawn_empty().id();
        let health = |current| Health {
            current,
            most: 539,
            level: 11,
        };
        let bleeding = || {
            let mut effects = Effects::default();
            effects.bleed_by_script(5.0, 10.0);
            effects
        };
        let mut fighter = Mind::new(
            Vec3::ZERO,
            minds::FOLLOWS,
            (false, true),
            None,
            [70.0, 180.0],
            (697, 3),
        );
        fighter.side = HIRED_SIDE;
        assert!(fighter.send_at(goblin) && fighter.fighting());
        let alive = |world: &mut World, rises: bool| {
            let mut entity = world.spawn((
                fighter.clone(),
                Follower::of(hero),
                health(100),
                bleeding(),
                Walk::to(Vec3::X, None, 70.0),
                Strikes::at(goblin, 0),
                Hired(Hire::LetsGo),
            ));
            if rises {
                entity.insert(RisesAgain);
            }
            entity.id()
        };
        let dead = |world: &mut World, rises: bool| {
            let stashed = Stashed {
                mind: fighter.clone(),
                way: InTheWay::of(0, 0, None),
                lain: 3.0,
            };
            let mut entity = world.spawn((
                Follower::of(hero),
                health(0),
                bleeding(),
                Dies::default(),
                stashed,
                Hired(Hire::LetsGo),
            ));
            if rises {
                entity.insert(RisesAgain);
            }
            entity.id()
        };
        let stops = alive(&mut world, false);
        let rises = alive(&mut world, true);
        let lies = dead(&mut world, false);
        let rises_dead = dead(&mut world, true);
        take_hires(&mut world);
        for entity in [stops, rises, rises_dead] {
            assert!(world.get::<Follower>(entity).is_none());
            assert!(world.get::<Walk>(entity).is_none());
            assert!(world.get::<Strikes>(entity).is_none());
            let mind = world.get::<Mind>(entity).unwrap();
            assert!(!mind.fighting() && !mind.follows());
        }
        // Stopped, it keeps its wounds; risen, it is whole, its bleeding ended.
        assert_eq!(world.get::<Health>(stops).unwrap().current, 100);
        assert!(world.get::<Effects>(stops).unwrap().bleeds());
        for entity in [rises, rises_dead] {
            assert_eq!(world.get::<Health>(entity).unwrap().current, 539);
            assert!(!world.get::<Effects>(entity).unwrap().bleeds());
        }
        assert!(world.get::<Dies>(rises_dead).is_none());
        assert!(world.get::<InTheWay>(rises_dead).is_some());
        // A dead one not kept to rise lies on, let go.
        assert!(world.get::<Dies>(lies).is_some());
        assert!(!world.get::<Stashed>(lies).unwrap().mind.follows());
    }

    #[test]
    fn a_follower_kept_to_rise_stands_again_20_s_after_its_death() {
        let mut world = World::new();
        world.insert_resource(Time::<()>::default());
        let hero = world.spawn(Body::standing()).id();
        let mind = Mind::new(
            Vec3::ZERO,
            minds::FOLLOWS,
            (false, true),
            None,
            [70.0, 180.0],
            (697, 3),
        );
        let way = InTheWay::of(0, 0, None);
        let follower = |master| Follower {
            master,
            stepping_off: false,
            escorted: false,
            listed: true,
            puts_seen: None,
            carried: false,
        };
        let dead = |world: &mut World, master, rises: bool| {
            let mut bleeding = crate::effects::Effects::default();
            bleeding.bleed_by_script(5.0, 10.0);
            let mut entity = world.spawn((
                follower(master),
                Health {
                    current: 0,
                    most: 539,
                    level: 11,
                },
                bleeding,
                Dies::default(),
                Stashed {
                    mind: mind.clone(),
                    way,
                    lain: 0.0,
                },
            ));
            if rises {
                entity.insert(RisesAgain);
            }
            entity.id()
        };
        // Quest 59's companion, hired with `0x6B` 1 (#2459); one of no `0x6B`; one of a creature's.
        let shareefa = dead(&mut world, hero, true);
        let plain = dead(&mut world, hero, false);
        let creature = world.spawn_empty().id();
        let theirs = dead(&mut world, creature, true);
        let lie = |world: &mut World, seconds: f32| {
            world
                .resource_mut::<Time>()
                .advance_by(Duration::from_secs_f32(seconds));
            world.run_system_cached(rise_again).unwrap();
            world.flush();
        };
        lie(&mut world, 19.5);
        assert!(world.get::<Dies>(shareefa).is_some());
        lie(&mut world, 0.5);
        assert!(world.get::<Dies>(shareefa).is_none());
        assert!(world.get::<Stashed>(shareefa).is_none());
        assert!(world.get::<Mind>(shareefa).is_some());
        assert!(world.get::<InTheWay>(shareefa).is_some());
        assert_eq!(world.get::<Health>(shareefa).map(|h| h.current), Some(539));
        let effects = world.get::<crate::effects::Effects>(shareefa);
        assert!(!effects.unwrap().bleeds());
        assert!(world.get::<Follower>(shareefa).is_some());
        lie(&mut world, 60.0);
        assert!(world.get::<Dies>(plain).is_some());
        assert!(world.get::<Dies>(theirs).is_some());
    }

    #[test]
    fn a_raised_deads_kill_raises_its_victim_in_one_case_of_two_a_level_below_it() {
        let mind = |flags, level| {
            let mut mind = Mind::new(
                Vec3::ZERO,
                flags,
                (false, true),
                None,
                [70.0, 180.0],
                (76, 3),
            );
            mind.level = level;
            mind
        };
        let follower = |master| Follower {
            master,
            stepping_off: false,
            escorted: false,
            listed: false,
            puts_seen: None,
            carried: false,
        };
        let mut rose = [false; 2];
        for seed in 0..32 {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .add_message::<crate::fight::Kill>()
                .insert_resource(Dice(Rng::of(seed, 0, 0)))
                .add_systems(Update, chain);
            let world = app.world_mut();
            let hero = world.spawn_empty().id();
            let raised = world
                .spawn((follower(hero), mind(minds::FOLLOWS | RAISED, 10)))
                .id();
            let hired = world.spawn((follower(hero), mind(minds::FOLLOWS, 10))).id();
            let [first, second] = [(); 2].map(|()| world.spawn_empty().id());
            // A strike's kill by the hero's follower, which earns it nothing, raises as well.
            for (killer, victim) in [(raised, first), (hired, second)] {
                world.write_message(crate::fight::Kill {
                    killer,
                    victim,
                    worth: crate::fight::Worth([10, 0]),
                    level: 3,
                    rank: crate::fight::Rank::Common,
                    earns: false,
                    fixed: None,
                });
            }
            let rises = Rng::of(seed, 0, 0).below(2) == 0;
            app.update();
            let world = app.world();
            let rising = world.get::<Rising>(first);
            assert_eq!(rising.is_some(), rises, "{seed}");
            if let Some(rising) = rising {
                assert_eq!((rising.master, rising.level), (hero, 9));
            }
            // A hired follower's kill raises none.
            assert!(world.get::<Rising>(second).is_none());
            rose[usize::from(rises)] = true;
        }
        assert_eq!(rose, [true, true]);
    }

    /// A world of three bats of the type 596 of `her`, one of 595 of hers and one of 596 of
    /// another, spawned in that order, after a call of a bat of 596 of the number `most`: whether
    /// each died, its health 0.
    fn bats_after_a_call(most: u32) -> Vec<bool> {
        let mut world = World::new();
        let her = world.spawn_empty().id();
        let another = world.spawn_empty().id();
        let mut bat = |kind: u32, master: Entity| {
            let mind = Mind::new(
                Vec3::ZERO,
                minds::FOLLOWS,
                (false, false),
                None,
                [70.0, 180.0],
                (kind, 0),
            );
            let health = Health {
                current: 50,
                most: 50,
                level: 1,
            };
            world.spawn((mind, Follower::of(master), health)).id()
        };
        let bats = [
            bat(596, her),
            bat(596, her),
            bat(596, her),
            bat(595, her),
            bat(596, another),
        ];
        call_bat(&mut world, her, (596, most));
        bats.iter()
            .map(|&bat| {
                world.get::<Dies>(bat).is_some()
                    && world
                        .get::<Health>(bat)
                        .is_some_and(|health| health.current == 0)
            })
            .collect()
    }

    #[test]
    fn a_called_bat_kills_as_many_of_hers_of_its_type_as_pass_its_number_and_no_other() {
        // docs/re/arts.md, "The Vampiress's", the bats: the case counts the bats of its type in
        // her list and adds 1 for the new one, and while that passes the number it sets the
        // health of the list's ones to 0: they die.
        let killed = |most| {
            let died = bats_after_a_call(most);
            assert_eq!(died[3..], [false, false]);
            died.iter().filter(|&&died| died).count()
        };
        assert_eq!(killed(2), 2);
        assert_eq!(killed(4), 0);
    }

    #[test]
    fn a_called_bat_kills_the_first_of_her_list() {
        assert_eq!(bats_after_a_call(2), [true, true, false, false, false]);
        // When `List` holds a custom order (as after a swap-remove), `call_bat` follows `List`.
        let mut world = World::new();
        let her = world.spawn_empty().id();
        let mut bat = || {
            let mind = Mind::new(
                Vec3::ZERO,
                minds::FOLLOWS,
                (false, false),
                None,
                [70.0, 180.0],
                (596, 0),
            );
            let health = Health {
                current: 50,
                most: 50,
                level: 1,
            };
            world.spawn((mind, Follower::of(her), health)).id()
        };
        let bats = [bat(), bat(), bat()];
        world.insert_resource(List(vec![bats[2], bats[0], bats[1]]));
        call_bat(&mut world, her, (596, 2));
        let died: Vec<bool> = bats
            .iter()
            .map(|&entity| world.get::<Dies>(entity).is_some())
            .collect();
        assert_eq!(died, [true, false, true]);
    }

    #[test]
    fn a_raised_peaceful_corpse_and_a_called_bat_take_the_hired_side_3() {
        // docs/re/arts.md, "The Vampiress's", 1034 and the bats: both set side 3 unconditionally,
        // even when the corpse or bat had another non-hostile side.
        let mut world = World::new();
        let master = world.spawn_empty().id();
        let mut peaceful = Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (76, 8));
        peaceful.side = 7;
        assert!(!peaceful.hostile());
        let stashed = Stashed {
            mind: peaceful,
            way: InTheWay::of(0, 0, None),
            lain: 0.0,
        };
        let corpse = world.spawn((Dies::unkilled(), stashed.clone())).id();
        stand_up(&mut world, (master, corpse), stashed, 5, Some(60.0));
        let mind = world.get::<Mind>(corpse).expect("raised mind");
        assert_eq!(mind.side, HIRED_SIDE);
        assert_ne!(mind.flags & RAISED, 0);

        let mut bat = Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (596, 0));
        bat.side = 7;
        mark_bat(&mut bat, 596);
        assert_eq!(bat.side, HIRED_SIDE);
        assert_ne!(bat.flags & opensacred_rules::arts::BATS_FLAGS, 0);
    }

    #[test]
    fn rise_with_levels_kept_followers_and_not_unkept_placed_ones() {
        // docs/re/ai.md, "Followers" (`0x564D60`): a hero's level-up raises followers with the
        // keep byte (`Follower::listed`), not raised or summoned creatures that happen to carry
        // `Placed`.
        let mut world = World::new();
        world.insert_resource(crate::npcs::Npcs::bare(&[]));
        let hero = world.spawn_empty().id();
        let mut spawn_follower = |listed: bool, placed: bool| {
            let mut mind = Mind::new(
                Vec3::ZERO,
                minds::FOLLOWS,
                (false, false),
                None,
                [70.0, 180.0],
                (76, 2),
            );
            mind.level = 1;
            let mut follower = Follower::of(hero);
            follower.listed = listed;
            let mut entity = world.spawn((
                Transform::default(),
                mind,
                follower,
                Health {
                    current: 50,
                    most: 50,
                    level: 1,
                },
                crate::fight::Combat(opensacred_rules::fight::Combat {
                    attack: 10.0,
                    defence: 10.0,
                    damage: [[0.0; 2]; 4],
                    resistance: [0.0; 4],
                    damping: [0; 4],
                    speed: 100.0,
                    pace: 100.0,
                    multipliers: [1.0; 4],
                    resistance_factors: [1.0; 4],
                    spells: [1.0; 4],
                    cast: opensacred_rules::fight::CAST_SPEED,
                    attributes: [0.0; 6],
                    attribute_blue: 0,
                    attack_factor: 1.0,
                    defence_factor: 1.0,
                    attack_base: 10.0,
                    defence_base: 10.0,
                }),
                crate::npcs::Arms::wearing_values(opensacred_rules::fight::ItemValues::default()),
                crate::npcs::Npc::with_player(Entity::PLACEHOLDER),
            ));
            if placed {
                entity.insert(crate::npcs::Placed::test_kept());
            }
            entity.id()
        };
        let kept = spawn_follower(true, false);
        let raised_placed = spawn_follower(false, true);
        rise_with(&mut world, hero, 20);
        assert!(world.get::<Health>(kept).unwrap().level > 1);
        assert_eq!(world.get::<Health>(raised_placed).unwrap().level, 1);
    }

    #[test]
    fn follower_stops_at_170_on_masters_floor_not_200_or_another_floor() {
        // #6135: a follower walking to its master keeps walking at 185 until < 170 on the
        // master's floor, and does not stop at 100 while on another floor.
        let mut app = App::new();
        app.add_plugins(bevy::prelude::MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(16),
            ))
            .insert_resource(Dice(Rng::of(1, 2, 3)))
            .insert_resource(Heights::house())
            .init_resource::<Nearest>()
            .init_resource::<List>()
            .init_resource::<crate::crowd::Crowd>()
            .init_resource::<crate::hero::GameSpeed>()
            .init_resource::<crate::frame::WorldTick>()
            .add_systems(Update, (keep, crate::npcs::walk).chain());
        let cell_pt = |c: (i32, i32)| {
            let p = crate::paths::centre(c);
            Vec3::new(p.x, 0.0, p.y)
        };
        // Master stands on pure grass at (5, 8) outside the house (cells 4..=6, rows 4..=6).
        let master_pos = cell_pt((5, 8));
        let hero = app
            .world_mut()
            .spawn((Transform::from_translation(master_pos), Body::standing()))
            .id();
        let make_mind = || {
            Mind::new(
                master_pos,
                minds::FOLLOWS,
                (false, false),
                None,
                [70.0, 200.0],
                (76, 2),
            )
        };
        let npc = || crate::npcs::Npc::with_player(Entity::PLACEHOLDER);
        let layered = |level: crate::terrain::Level| crate::buildings::Layered {
            building: None,
            layer: i32::from(level.is_some()),
            open: false,
        };
        // 1. Same floor at distance 185: keeps walking (does not stop at 200), stops once < 170.
        let same_floor = app
            .world_mut()
            .spawn((
                make_mind(),
                Follower::of(hero),
                Transform::from_translation(master_pos + Vec3::X * 185.0),
                InTheWay::of(0, 0, None),
                layered(None),
                npc(),
                Walk::run(master_pos, None, 200.0)
                    .onto(None)
                    .within(minds::ARRIVES)
                    .tracking(hero),
            ))
            .id();
        // 2. Different floor (house inside at (5, 5), distance ~161 < 170): does NOT stop while
        // on another floor.
        let inside = Some((0, 0, 1));
        let other_pos = cell_pt((5, 5));
        assert!((other_pos - master_pos).xz().length() < minds::ARRIVES);
        let other_floor = app
            .world_mut()
            .spawn((
                make_mind(),
                Follower::of(hero),
                Transform::from_translation(other_pos),
                InTheWay::of(0, 0, inside),
                layered(inside),
                npc(),
                Walk::run(master_pos, inside, 200.0)
                    .onto(None)
                    .within(minds::ARRIVES)
                    .tracking(hero),
            ))
            .id();
        app.update();
        app.update();
        assert!(app.world().get::<Walk>(same_floor).is_some());
        assert!(app.world().get::<Walk>(other_floor).is_some());
        // Step `same_floor` until distance drops below 170: walk ends there.
        for _ in 0..20 {
            app.update();
            if app.world().get::<Walk>(same_floor).is_none() {
                break;
            }
        }
        assert!(app.world().get::<Walk>(same_floor).is_none());
        let final_d = (app
            .world()
            .get::<Transform>(same_floor)
            .unwrap()
            .translation
            - master_pos)
            .xz()
            .length();
        assert!(final_d < minds::ARRIVES, "{final_d}");
        // Once `other_floor` reaches master's floor at distance < 170, it stops.
        app.world_mut()
            .get_mut::<Transform>(other_floor)
            .unwrap()
            .translation = master_pos + Vec3::X * 100.0;
        app.world_mut()
            .get_mut::<InTheWay>(other_floor)
            .unwrap()
            .level = None;
        app.world_mut().entity_mut(other_floor).insert(
            Walk::run(master_pos, None, 200.0)
                .onto(None)
                .within(minds::ARRIVES)
                .tracking(hero),
        );
        app.update();
        assert!(app.world().get::<Walk>(other_floor).is_none());
    }

    #[test]
    fn escorted_follower_step_off_requires_straight_way_not_bfs_detour() {
        // #6149 (`0x4EF613`): flag-4 escorted follower step-off tests candidate points with
        // `paths::straight` (`0x4FCC80`) on the follower's own floor, not `ai::way_onto` (BFS).
        // A 2-cell-thick horizontal corridor (`y = 30`, walled at `y = 28..=29`, `y = 31..=32`,
        // and `x = 28..=29`, opening east past `x = 37`) blocks every straight line except due
        // east while leaving all exterior points reachable by BFS around the east mouth.
        use opensacred_data::world::{Cell, SIDE, Sector};
        let grass = Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags: 0,
            ground: 0x40,
        };
        let wall = Cell {
            ground: 0x41,
            ..grass.clone()
        };
        let mut cells = vec![grass; SIDE * SIDE];
        for x in 25..=37_usize {
            for y in [28_usize, 29, 31, 32] {
                cells[y * SIDE + x] = wall.clone();
            }
        }
        for y in 28..=32_usize {
            for x in [28_usize, 29] {
                cells[y * SIDE + x] = wall.clone();
            }
        }
        let mut heights = Heights::default();
        heights.add(&Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells,
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        });
        let center = {
            let p = crate::paths::centre((30, 30));
            Vec3::new(p.x, 0.0, p.y)
        };
        let escort_pos = center + Vec3::X * 20.0;
        let straight = |to: minds::Spot| {
            crate::paths::straight(escort_pos.xz(), Vec2::new(to.x, to.y), |c| {
                heights
                    .line_level(c, 0)
                    .is_some_and(|at| heights.walkable_on(c, at))
            })
        };
        let seed = (0_u32..500)
            .find(|&s| {
                let candidates = minds::escort_stepping_off(spot(center), 0, &mut Rng::of(s, 2, 3));
                candidates.iter().any(|&(to, _)| {
                    crate::ai::way_onto(escort_pos, None, (to, Some(None)), &heights)
                }) && candidates.iter().all(|&(to, _)| !straight(to))
            })
            .expect("seed with BFS-reachable but straight-blocked step-off candidates");
        let mut app = App::new();
        app.add_plugins(bevy::prelude::MinimalPlugins)
            .insert_resource(Dice(Rng::of(seed, 2, 3)))
            .insert_resource(heights)
            .init_resource::<Nearest>()
            .init_resource::<List>()
            .add_systems(Update, keep);
        let hero = app
            .world_mut()
            .spawn((Transform::from_translation(center), Body::standing()))
            .id();
        let escort = app
            .world_mut()
            .spawn((
                Mind::new(
                    center,
                    minds::ESCORTED,
                    (false, false),
                    None,
                    [70.0, 200.0],
                    (76, 2),
                ),
                Follower {
                    escorted: true,
                    ..Follower::of(hero)
                },
                Transform::from_translation(escort_pos),
                InTheWay::of(0, 0, None),
            ))
            .id();
        app.update();
        assert!(
            app.world().get::<Walk>(escort).is_none(),
            "escorted follower must not step off when only a BFS detour exists"
        );
    }

    #[test]
    fn sudden_death_of_rising_follower_plays_no_faint_or_butterflies() {
        let mut app = App::new();
        app.add_message::<crate::voices::Speak>()
            .add_systems(Update, faint);
        let hero = app.world_mut().spawn(Body::standing()).id();
        let mut dies = Dies::default();
        dies.sudden = true;
        let sudden = app
            .world_mut()
            .spawn((Follower::of(hero), RisesAgain, dies))
            .id();
        app.update();
        let spoken: Vec<_> = app
            .world_mut()
            .resource_mut::<bevy::prelude::Messages<crate::voices::Speak>>()
            .drain()
            .collect();
        assert!(spoken.is_empty(), "sudden death spoke: {spoken:?}");
        assert_eq!(
            app.world_mut()
                .query::<&crate::knockouts::Unmade>()
                .iter(app.world())
                .count(),
            0,
            "sudden death spawned knockout butterflies for {sudden}"
        );
    }

    #[test]
    fn mounted_follower_walks_to_master_past_270_to_within_200_at_masters_gait() {
        // docs/re/horses.md, "The control and the gait" (`0x4F4770`): a mounted follower's horse
        // follows its master once farther than 270, stopping within 200, at the master's gait.
        let run_case = |distance: f32, walk_gait: bool, already_walking: bool| -> Option<bool> {
            let mut app = App::new();
            app.add_plugins(bevy::prelude::MinimalPlugins)
                .insert_resource(Dice(Rng::of(0, 0, 1)))
                .insert_resource(Heights::default())
                .init_resource::<Nearest>()
                .init_resource::<List>()
                .add_systems(Update, keep);
            let body = if walk_gait {
                Body::stood_after(Gait::Walk)
            } else {
                Body::stood_after(Gait::Run)
            };
            let hero = app
                .world_mut()
                .spawn((Transform::from_translation(Vec3::ZERO), body))
                .id();
            let horse = app
                .world_mut()
                .spawn(Transform::from_xyz(distance, 0.0, 0.0))
                .id();
            let mut cmd = app.world_mut().spawn((
                Mind::new(
                    Vec3::new(distance, 0.0, 0.0),
                    0,
                    (false, false),
                    None,
                    [110.0, 220.0],
                    (256, 2),
                ),
                Follower::of(hero),
                Transform::from_xyz(distance, 0.0, 0.0),
                InTheWay::of(0, 0, None),
                crate::riding::Seat::Riding {
                    horse,
                    speeds: [110.0, 220.0],
                    offset: Vec3::ZERO,
                },
            ));
            if already_walking {
                cmd.insert(Walk::run(Vec3::ZERO, None, 220.0).within(MOUNTED_ARRIVES));
            }
            let follower = cmd.id();
            app.update();
            app.world().get::<Walk>(follower).map(Walk::runs)
        };

        // At 260 (<= 270): stands still, does not start walking.
        assert_eq!(run_case(260.0, false, false), None);
        // At 280 (> 270), master running: starts running walk.
        assert_eq!(run_case(280.0, false, false), Some(true));
        // At 280 (> 270), master walking: walks at master's walk gait.
        assert_eq!(run_case(280.0, true, false), Some(false));
        // Walking at 195 (<= 200): stops on arrival within 200.
        assert_eq!(run_case(195.0, false, true), None);
        // Walking at 220 (> 200, <= 270): continues walking until within 200.
        assert!(run_case(220.0, false, true).is_some());
    }

    #[test]
    fn chain_skips_despawned_kill_victim_without_panicking() {
        let mut app = App::new();
        app.init_resource::<Dice>()
            .add_message::<crate::fight::Kill>()
            .add_systems(Update, chain);
        let master = app.world_mut().spawn_empty().id();
        let killer = app
            .world_mut()
            .spawn((
                Follower::of(master),
                Mind::new(
                    Vec3::ZERO,
                    RAISED,
                    (false, false),
                    None,
                    [70.0, 180.0],
                    (76, 2),
                ),
            ))
            .id();
        let victim = app.world_mut().spawn_empty().id();
        app.world_mut().despawn(victim);
        // Send several kills so the 1-in-2 coin flip triggers `try_insert(Rising)` on `victim`.
        for _ in 0..16 {
            app.world_mut().write_message(crate::fight::Kill {
                killer,
                victim,
                worth: crate::fight::Worth([0, 0]),
                level: 1,
                rank: opensacred_rules::fight::Rank::Common,
                earns: false,
                fixed: None,
            });
        }
        app.update();
        assert!(app.world().get_entity(victim).is_err());
    }
}
