//! What the creatures are doing, as a save keeps it (#3756, the epic #3753): a creature's record
//! of the original's save (`cCreature`'s `0x54B3D0`; docs/re/saves.md, "A creature's record"),
//! each creature's [`Doing`], which a load gives back to the creature that bears its name
//! (`names`) once the loaded scene is whole (`saves`' resume).
//!
//! A module gives and takes the state of its own components through [`Saves`], and [`Doing`]
//! lists them, a field each, given back in the order of the mind, the body and the action
//! ([`SAVED`] names them): the mind (`ai::Mind`, #3757) with its wake and its shooing, its walk
//! and its height aloft (#3758), its action under way (a strike, a shot, the scripts' clip, a
//! juggler's play, a rearming, the hero's attack, a pick-up, a talk, an opening, a ride, an art,
//! a combo, a creature's cast; #3759–#3766), the spells' states and a follower's step (#3767),
//! the effects, whose sources go by their names, and the knock-downs' marks.
//!
//! The commands `doings` and `unsaved` show each named creature's doing and the components of
//! the game that neither a save keeps nor a load makes again ([`DERIVED`]).

use bevy::ecs::entity::{EntityMapper, MapEntities};
use bevy::prelude::*;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::effects::Effects;
use crate::fight::KnockMarks;
use crate::names::{Id, Named};

/// A component that a save keeps and a load gives back: its saved form, which keeps its entities
/// by their names (`names`) and its clocks of the real time from the save's time, and the
/// component again of that form.
pub trait Saves: Component + Sized {
    type Saved: Serialize + DeserializeOwned + MapEntities;

    /// Its saved form at the moment `at`, none where it keeps nothing worth a save.
    fn saved(&self, at: &Moment) -> Option<Self::Saved>;

    /// The component of its saved form at the moment `at`, none where it makes none.
    fn again(saved: Self::Saved, at: &Moment) -> Option<Self>;
}

/// The moment of a save or of a load: the seconds since the run's first specials decision
/// (`ai::Minds::specials_elapsed`, or `Time<Real>` where no `ai::Minds` resource is present), from
/// which a saved form keeps its clocks of the real time and on which a load puts them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Moment {
    pub now: f64,
}

impl Moment {
    /// The moment of `world` now.
    pub fn of(world: &World) -> Self {
        let real = world
            .get_resource::<Time<bevy::time::Real>>()
            .map_or(0.0, Time::<bevy::time::Real>::elapsed_secs_f64);
        let now = world
            .get_resource::<crate::ai::Minds>()
            .map_or(real, |minds| minds.specials_elapsed(real));
        Self { now }
    }
}

impl Saves for Effects {
    type Saved = Effects;

    fn saved(&self, _: &Moment) -> Option<Effects> {
        (!self.timed().is_empty()).then(|| self.clone())
    }

    fn again(mut saved: Effects, _: &Moment) -> Option<Self> {
        saved.forget_lost();
        Some(saved)
    }
}

impl Saves for KnockMarks {
    type Saved = Marks;

    fn saved(&self, _: &Moment) -> Option<Marks> {
        (self.0 != 0).then_some(Marks(self.0))
    }

    fn again(saved: Marks, _: &Moment) -> Option<Self> {
        Some(Self(saved.0))
    }
}

/// The knock-downs' marks as a save keeps them (`fight::KnockMarks`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Marks(u8);

impl MapEntities for Marks {
    fn map_entities<E: EntityMapper>(&mut self, _: &mut E) {}
}

/// What a creature is doing, as a save keeps it: a field each of the components that make it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, MapEntities)]
pub struct Doing {
    /// Its mind, the creatures and doors it goes to by their names (#3757), whether a wake waits
    /// for its sight, and the child it shoos.
    #[entities]
    mind: Option<crate::ai::SavedMind>,
    woken: Option<crate::ai::Woken>,
    /// Whether its last walk ran, the gait it keeps standing.
    #[serde(default)]
    ran: Option<crate::ai::Ran>,
    shoos: Option<crate::ai::Shoos>,
    /// Its body: where it walks and how (#3758), and its height aloft.
    walk: Option<crate::npcs::SavedWalk>,
    aloft: Option<crate::flight::Aloft>,
    /// Its action (#3759): a strike or a shot, its target by its name, played again from its
    /// start with the hits it has struck; the scripts' clip, and whether it acts; a juggler's
    /// play; its rearming; the hero's attack and strike.
    #[entities]
    strikes: Option<crate::npcs::SavedStrikes>,
    clip: Option<crate::npcs::SavedScriptClip>,
    acts: Option<crate::npcs::ClipActs>,
    plays: Option<crate::npcs::Plays>,
    rearms: Option<crate::npcs::Rearms>,
    #[entities]
    attack: Option<crate::attack::SavedAttack>,
    striking: Option<crate::attack::SavedStriking>,
    /// The hero's orders (#3763): to take an item, to collect, to talk, to open a container or a
    /// door, to search a stash, to mount; held by a script; knocked down or pushed.
    #[entities]
    picks: Option<crate::pickup::SavedPicks>,
    #[entities]
    collects: Option<crate::pickup::SavedCollects>,
    #[entities]
    talking: Option<crate::talk::SavedTalking>,
    #[entities]
    opens: Option<crate::containers::SavedOpens>,
    #[entities]
    door: Option<crate::doors::SavedOpens>,
    #[entities]
    searches: Option<crate::stashes::SavedSearches>,
    #[entities]
    seat: Option<crate::riding::SavedSeat>,
    held: Option<crate::hero_held::HeroHeld>,
    downed: Option<crate::fight::Downed>,
    #[entities]
    pushed: Option<crate::fight::Pushed>,
    /// The hero's arts (#3764): its order to make one, the one playing, a leap in its flight, a
    /// creature knocked back by one, and the combo that runs.
    #[entities]
    making: Option<crate::making::SavedMaking>,
    #[entities]
    playing: Option<crate::making::SavedPlaying>,
    leap: Option<crate::making::Leap>,
    #[entities]
    knocked: Option<crate::making::Knocked>,
    #[entities]
    /// The hero's combo under way (docs/decisions/saves.md, "Combo order target and ground kept
    /// through a save").
    combo: Option<crate::combos::ComboRun>,
    /// The special arts' states (#3765): a hurl, a creature taken up or flung, a trample, a
    /// script's attack's phase, the glances' counts.
    hurls: Option<crate::hurled::Hurls>,
    #[entities]
    taken_up: Option<crate::backbreaker::TakenUp>,
    flung: Option<crate::backbreaker::Flung>,
    /// A creature that another carries in its hand (#3959).
    #[entities]
    carried: Option<crate::carried::Carried>,
    #[entities]
    trampling: Option<crate::trample::Trampling>,
    phase: Option<crate::script_attacks::Phase>,
    glances: Option<crate::glance::Counts>,
    /// The creatures' casts and arts (#3766): a cast under way, a shot held, the summoner of a
    /// summoned one and its hire, an order to make an art, the art in course, a leap, a volley.
    #[entities]
    casting: Option<crate::creature_casts::Casting>,
    shot_held: Option<crate::creature_casts::ShotHeld>,
    #[entities]
    summoned: Option<crate::creature_casts::Summoned>,
    hired: Option<crate::creature_casts::Hired>,
    #[entities]
    ordered: Option<crate::creature_arts::Ordered>,
    #[entities]
    makes: Option<crate::creature_arts::Makes>,
    leaps: Option<crate::creature_arts::Leaps>,
    #[entities]
    volley: Option<crate::creature_arts::Volley>,
    /// The spider's leap (#4686).
    #[entities]
    hops: Option<crate::spider_leaps::Hops>,
    /// The spells' states (#3767): a creature changed into an animal, an animal's change, the
    /// hero's water form and teleport, a spell's shield waiting, and the Dwarf's frenzy, the
    /// Vampiress's bloodlust and a levelling that waits for its first fight.
    #[entities]
    changed: Option<crate::spells::SavedChanged>,
    #[entities]
    changeling: Option<crate::spells::Changeling>,
    unseen: Option<crate::spells::Unseen>,
    teleporting: Option<crate::spells::Teleporting>,
    shielding: Option<crate::spells::Shielding>,
    frenzy: Option<crate::fight::Frenzy>,
    bloodlust: Option<crate::fight::Bloodlust>,
    unfought: Option<crate::fight::Unfought>,
    /// A follower's step off from its master (#3767).
    follows: Option<crate::followers::SavedFollower>,
    /// A dryad ghost's dummy's ghost (#3768).
    #[entities]
    ghost: Option<crate::dryad_ghosts::SavedGhost>,
    /// Its effects, their sources by their names.
    #[entities]
    effects: Option<Effects>,
    marks: Option<Marks>,
    /// Its health ring's timer while it shows (#3780).
    ring: Option<crate::health_rings::RingTimer>,
    /// The seconds left of its emerging glow (`skins::emerging_left`, #4882).
    #[serde(default)]
    glow: Option<f32>,
    /// Whether it already wore the raised dead's blood lines (`skins::bloodlined`, #6019).
    #[serde(default)]
    bloodlined: bool,
}

impl Doing {
    /// The doing of `entity` as it stands, none where it does nothing that a save keeps.
    pub fn of(world: &World, entity: Entity) -> Option<Self> {
        let at = Moment::of(world);
        let is_hero = world.get::<crate::hero::Body>(entity).is_some();
        let doing = Self {
            mind: saved::<crate::ai::Mind>(world, entity, &at),
            woken: saved::<crate::ai::Woken>(world, entity, &at),
            ran: saved::<crate::ai::Ran>(world, entity, &at),
            shoos: saved::<crate::ai::Shoos>(world, entity, &at),
            walk: saved::<crate::npcs::Walk>(world, entity, &at),
            aloft: saved::<crate::flight::Aloft>(world, entity, &at),
            strikes: saved::<crate::npcs::Strikes>(world, entity, &at),
            clip: saved::<crate::npcs::ScriptClip>(world, entity, &at),
            acts: saved::<crate::npcs::ClipActs>(world, entity, &at),
            plays: saved::<crate::npcs::Plays>(world, entity, &at),
            rearms: saved::<crate::npcs::Rearms>(world, entity, &at),
            attack: saved::<crate::attack::Attack>(world, entity, &at),
            striking: saved::<crate::attack::Striking>(world, entity, &at),
            picks: saved::<crate::pickup::Picks>(world, entity, &at)
                .or_else(|| saved::<crate::pickup::Picking>(world, entity, &at)),
            collects: saved::<crate::pickup::Collects>(world, entity, &at),
            talking: saved::<crate::talk::Talking>(world, entity, &at),
            opens: saved::<crate::containers::Opens>(world, entity, &at),
            door: saved::<crate::doors::Opens>(world, entity, &at),
            searches: saved::<crate::stashes::Searches>(world, entity, &at),
            seat: saved::<crate::riding::Seat>(world, entity, &at),
            held: saved::<crate::hero_held::HeroHeld>(world, entity, &at),
            downed: saved::<crate::fight::Downed>(world, entity, &at),
            pushed: saved::<crate::fight::Pushed>(world, entity, &at),
            making: saved::<crate::making::Making>(world, entity, &at),
            playing: saved::<crate::making::Playing>(world, entity, &at),
            leap: saved::<crate::making::Leap>(world, entity, &at),
            knocked: saved::<crate::making::Knocked>(world, entity, &at),
            hurls: saved::<crate::hurled::Hurls>(world, entity, &at),
            taken_up: saved::<crate::backbreaker::TakenUp>(world, entity, &at),
            flung: saved::<crate::backbreaker::Flung>(world, entity, &at),
            carried: saved::<crate::carried::Carried>(world, entity, &at),
            trampling: saved::<crate::trample::Trampling>(world, entity, &at),
            phase: saved::<crate::script_attacks::Phase>(world, entity, &at),
            glances: saved::<crate::glance::Counts>(world, entity, &at),
            casting: saved::<crate::creature_casts::Casting>(world, entity, &at),
            shot_held: saved::<crate::creature_casts::ShotHeld>(world, entity, &at),
            summoned: saved::<crate::creature_casts::Summoned>(world, entity, &at),
            hired: saved::<crate::creature_casts::Hired>(world, entity, &at),
            ordered: saved::<crate::creature_arts::Ordered>(world, entity, &at),
            makes: saved::<crate::creature_arts::Makes>(world, entity, &at),
            leaps: saved::<crate::creature_arts::Leaps>(world, entity, &at),
            hops: saved::<crate::spider_leaps::Hops>(world, entity, &at),
            volley: saved::<crate::creature_arts::Volley>(world, entity, &at),
            changed: crate::spells::saved_changed(world, entity, &at),
            changeling: saved::<crate::spells::Changeling>(world, entity, &at),
            unseen: saved::<crate::spells::Unseen>(world, entity, &at),
            teleporting: saved::<crate::spells::Teleporting>(world, entity, &at),
            shielding: saved::<crate::spells::Shielding>(world, entity, &at),
            frenzy: saved::<crate::fight::Frenzy>(world, entity, &at),
            bloodlust: saved::<crate::fight::Bloodlust>(world, entity, &at),
            unfought: saved::<crate::fight::Unfought>(world, entity, &at),
            follows: crate::followers::saved_follower(world, entity),
            ghost: crate::dryad_ghosts::saved_ghost(world, entity),
            combo: world
                .get::<crate::hero::Body>(entity)
                .and_then(|_| world.get_resource::<crate::combos::ComboRun>())
                .copied()
                .filter(|run| *run != crate::combos::ComboRun::default()),
            // The hero's effects and knock-downs' marks live in `saves::Hero` alone so `resume`
            // resolves and cleans them once without `doings::give` overwriting them.
            effects: (!is_hero)
                .then(|| saved::<Effects>(world, entity, &at))
                .flatten(),
            marks: (!is_hero)
                .then(|| saved::<KnockMarks>(world, entity, &at))
                .flatten(),
            ring: saved::<crate::health_rings::Ring>(world, entity, &at),
            glow: crate::skins::emerging_left(world, entity),
            bloodlined: crate::skins::bloodlined(world, entity),
        };
        (doing != Self::default()).then_some(doing)
    }

    /// This doing without the parts whose other half is another creature made with it, which a
    /// creature that goes alone leaves behind: its change into an animal, its being carried, a
    /// dryad ghost's dummy's ghost (`npcs::Left`).
    pub fn alone(self) -> Self {
        Self {
            changed: None,
            carried: None,
            ghost: None,
            ..self
        }
    }

    /// A synthetic doing with explicit `effects` and `marks`, for tests of older `live.ron` files.
    #[cfg(test)]
    pub(crate) fn with_effects_and_marks(effects: Option<Effects>, marks: Option<u8>) -> Self {
        Self {
            effects,
            marks: marks.map(Marks),
            ..Self::default()
        }
    }

    /// Gives `entity` this doing, in place of what it did since it was made: in the order of the
    /// mind, the body and the action.
    pub fn give(self, world: &mut World, entity: Entity) {
        let at = Moment::of(world);
        let Ok(mut creature) = world.get_entity_mut(entity) else {
            return;
        };
        put::<crate::ai::Mind>(&mut creature, self.mind, &at);
        put::<crate::ai::Woken>(&mut creature, self.woken, &at);
        put::<crate::ai::Ran>(&mut creature, self.ran, &at);
        put::<crate::ai::Shoos>(&mut creature, self.shoos, &at);
        put::<crate::npcs::Walk>(&mut creature, self.walk, &at);
        put::<crate::flight::Aloft>(&mut creature, self.aloft, &at);
        put::<crate::npcs::Strikes>(&mut creature, self.strikes, &at);
        put::<crate::npcs::ScriptClip>(&mut creature, self.clip, &at);
        put::<crate::npcs::ClipActs>(&mut creature, self.acts, &at);
        put::<crate::npcs::Plays>(&mut creature, self.plays, &at);
        put::<crate::npcs::Rearms>(&mut creature, self.rearms, &at);
        put::<crate::attack::Attack>(&mut creature, self.attack, &at);
        put::<crate::attack::Striking>(&mut creature, self.striking, &at);
        // A pick-up under way is taken again from its walk (#3763).
        creature.remove::<crate::pickup::Picking>();
        put::<crate::pickup::Picks>(&mut creature, self.picks, &at);
        put::<crate::pickup::Collects>(&mut creature, self.collects, &at);
        put::<crate::talk::Talking>(&mut creature, self.talking, &at);
        put::<crate::containers::Opens>(&mut creature, self.opens, &at);
        put::<crate::doors::Opens>(&mut creature, self.door, &at);
        put::<crate::stashes::Searches>(&mut creature, self.searches, &at);
        put::<crate::hero_held::HeroHeld>(&mut creature, self.held, &at);
        put::<crate::fight::Downed>(&mut creature, self.downed, &at);
        put::<crate::fight::Pushed>(&mut creature, self.pushed, &at);
        put::<crate::making::Making>(&mut creature, self.making, &at);
        put::<crate::making::Playing>(&mut creature, self.playing, &at);
        put::<crate::making::Leap>(&mut creature, self.leap, &at);
        put::<crate::making::Knocked>(&mut creature, self.knocked, &at);
        put::<crate::hurled::Hurls>(&mut creature, self.hurls, &at);
        put::<crate::backbreaker::TakenUp>(&mut creature, self.taken_up, &at);
        put::<crate::backbreaker::Flung>(&mut creature, self.flung, &at);
        put::<crate::carried::Carried>(&mut creature, self.carried, &at);
        put::<crate::trample::Trampling>(&mut creature, self.trampling, &at);
        put::<crate::script_attacks::Phase>(&mut creature, self.phase, &at);
        put::<crate::glance::Counts>(&mut creature, self.glances, &at);
        put::<crate::creature_casts::Casting>(&mut creature, self.casting, &at);
        put::<crate::creature_casts::ShotHeld>(&mut creature, self.shot_held, &at);
        put::<crate::creature_casts::Summoned>(&mut creature, self.summoned, &at);
        put::<crate::creature_casts::Hired>(&mut creature, self.hired, &at);
        put::<crate::creature_arts::Ordered>(&mut creature, self.ordered, &at);
        put::<crate::creature_arts::Makes>(&mut creature, self.makes, &at);
        put::<crate::creature_arts::Leaps>(&mut creature, self.leaps, &at);
        put::<crate::spider_leaps::Hops>(&mut creature, self.hops, &at);
        put::<crate::creature_arts::Volley>(&mut creature, self.volley, &at);
        put::<crate::spells::Changeling>(&mut creature, self.changeling, &at);
        put::<crate::spells::Unseen>(&mut creature, self.unseen, &at);
        put::<crate::spells::Teleporting>(&mut creature, self.teleporting, &at);
        put::<crate::spells::Shielding>(&mut creature, self.shielding, &at);
        put::<crate::fight::Frenzy>(&mut creature, self.frenzy, &at);
        put::<crate::fight::Bloodlust>(&mut creature, self.bloodlust, &at);
        put::<crate::fight::Unfought>(&mut creature, self.unfought, &at);
        if let Some(follows) = self.follows {
            crate::followers::follow_again(&mut creature, follows);
        }
        let hero = creature.contains::<crate::hero::Body>();
        // The ride itself is the save's world's (#3743): a walk to a horse or a dismount under
        // way goes on, a mount ends at once, seated as a loaded rider is.
        let mounting = match self.seat {
            Some(crate::riding::SavedSeat::Mounting { horse, .. }) => {
                crate::names::found(Some(horse))
            }
            Some(seat) => {
                if let Some(seat) = <crate::riding::Seat as Saves>::again(seat, &at) {
                    creature.insert(seat);
                }
                None
            }
            None => None,
        };
        if !hero {
            put::<Effects>(&mut creature, self.effects, &at);
            put::<KnockMarks>(&mut creature, self.marks, &at);
        }
        put::<crate::health_rings::Ring>(&mut creature, self.ring, &at);
        crate::skins::emerge_again(&mut creature, self.glow);
        crate::skins::bloodline_again(&mut creature, self.bloodlined);
        if let Some(horse) = mounting {
            crate::riding::seat_again(world, entity, horse);
        }
        // A creature changed into an animal is hidden again, its mind kept for its change back.
        if let Some(changed) = self.changed {
            crate::spells::change_again(world, entity, changed, &at);
        }
        if let Some(ghost) = self.ghost {
            crate::dryad_ghosts::again(world, entity, ghost);
        }
        if hero {
            world.insert_resource(
                self.combo
                    .map(crate::combos::ComboRun::found)
                    .unwrap_or_default(),
            );
        }
    }
}

/// The saved form of `entity`'s component `T`, if it bears one worth a save.
fn saved<T: Saves>(world: &World, entity: Entity, at: &Moment) -> Option<T::Saved> {
    world
        .get::<T>(entity)
        .and_then(|component| component.saved(at))
}

/// The named creatures' doings as a save keeps them, by their names.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Doings(pub Vec<(Id, Doing)>);

impl Doings {
    /// The names of the creatures whose doings these are.
    pub fn owners(&self) -> impl Iterator<Item = Id> + '_ {
        self.0.iter().map(|&(id, _)| id)
    }
}

impl MapEntities for Doings {
    fn map_entities<E: EntityMapper>(&mut self, mapper: &mut E) {
        for (_, doing) in &mut self.0 {
            doing.map_entities(mapper);
        }
    }
}

/// Puts the component of `saved` on `creature`, or takes away the one it has where the save kept
/// none.
fn put<T: Saves>(creature: &mut EntityWorldMut<'_>, saved: Option<T::Saved>, at: &Moment) {
    match saved.and_then(|saved| T::again(saved, at)) {
        Some(component) => {
            creature.insert(component);
        }
        None => {
            creature.remove::<T>();
        }
    }
}

/// Each named creature's doing, the hero's among them, by name, in the order of their names
/// (`names::Id`), its references kept by their names in `refs`: of the creatures that the sectors
/// a load brings in about the hero bring back ([`brought_back`]), whose coming its resume waits
/// for, and of the hero's followers, which it puts back beside the hero; a kept creature of a
/// sector beyond them takes its doing up as its sector brings it back (`npcs::Creatures`), any
/// other comes back standing (#3820; docs/decisions/ai.md, "Doings kept within the sectors a load
/// brings in").
pub fn gather(world: &mut World, refs: &mut crate::names::Refs) -> Doings {
    let hero = hero_at(world);
    let mut named = world.query_filtered::<(
        Entity,
        &Named,
        Option<&Transform>,
        Has<crate::followers::Follower>,
    ), bevy::ecs::query::Or<(
        With<crate::ai::Mind>,
        With<crate::hero::Body>,
        With<crate::spells::Changed>,
    )>>();
    let world = &*world;
    let mut creatures: Vec<(Id, Entity)> = named
        .iter(world)
        .filter(|&(entity, _, at, follows)| follows || brought_back(world, entity, (hero, at)))
        .map(|(entity, named, ..)| (named.0, entity))
        .collect();
    creatures.sort_by_key(|&(id, _)| order(id));
    let doings = creatures
        .into_iter()
        .filter_map(|(id, entity)| {
            let doing = Doing::of(world, entity)?;
            let mut saving = crate::names::Saving { world, refs };
            Some((id, crate::names::mapped(doing, &mut saving)))
        })
        .collect();
    Doings(doings)
}

/// Where the hero stands, the first `hero::Body`'s place.
pub fn hero_at(world: &mut World) -> Option<Vec3> {
    let mut heroes = world.query_filtered::<&Transform, With<crate::hero::Body>>();
    heroes.iter(world).next().map(|at| at.translation)
}

/// Whether a load brings back `entity`, which stands `at`, with the sectors it brings in about
/// the hero `hero`, its resume waiting for it ([`gather`]): by the sector that brings it back
/// (`npcs::brought_back_with`, #4061), else by the one it stands in; any where either place is
/// unknown.
pub fn brought_back(
    world: &World,
    entity: Entity,
    (hero, at): (Option<Vec3>, Option<&Transform>),
) -> bool {
    hero.zip(at).is_none_or(|(hero, at)| {
        crate::npcs::brought_back_with(world, entity).map_or_else(
            || crate::sectors::brought_in(hero, at.translation),
            |sector| crate::sectors::sector_brought_in(hero, sector),
        )
    })
}

/// A name's place in a save's order: the placements, then the creatures made in play.
fn order(id: Id) -> (u8, u32) {
    match id {
        Id::Hero => (0, 0),
        Id::Placed(index) => (1, index),
        Id::Born(serial) => (2, serial),
        Id::Drop(index) => (3, index),
    }
}

/// Gives each saved doing, its references mapped to the loaded world's entities already
/// (`names::Loading`), to the creature that bears its name; the count of those given and of those
/// whose creature is not in the world.
pub fn give(world: &mut World, doings: Doings) -> (usize, usize) {
    let (mut given, mut missing) = (0, 0);
    for (id, doing) in doings.0 {
        let entity = world
            .get_resource::<crate::names::Names>()
            .and_then(|names| names.get(id));
        let Some(entity) = entity else {
            debug!("doings: {id:?} is not in the world");
            missing += 1;
            continue;
        };
        doing.give(world, entity);
        given += 1;
    }
    (given, missing)
}

/// The components of the game that a load makes again of what a save keeps otherwise (the
/// placements, the types' tables, the scripts' state, the ranks), that last a frame or a few, or
/// that the development's commands give (`fight::Immortal`), by their types' paths: the command
/// `unsaved` leaves them out.
pub const DERIVED: &[&str] = &[
    "opensacred_game::names::Named",
    "opensacred_game::npcs::Placed",
    "opensacred_game::npcs::PlacementIndex",
    "opensacred_game::npcs::Npc",
    "opensacred_game::npcs::Arms",
    "opensacred_game::fight::Health",
    "opensacred_game::fight::Combat",
    "opensacred_game::fight::Regenerates",
    "opensacred_game::crowd::InTheWay",
    "opensacred_game::models::Ordered",
    "opensacred_game::models::Source",
    "opensacred_game::shadows::Casts",
    "opensacred_game::arrows::Size",
    "opensacred_game::buildings::Layered",
    "opensacred_game::sectors::InSector",
    "opensacred_game::sectors::OffTimer",
    "opensacred_game::fight::Ranked",
    "opensacred_game::fight::Worth",
    "opensacred_game::icons::Icon",
    "opensacred_game::npcs::ScriptName",
    "opensacred_game::npcs::Talk",
    "opensacred_game::npcs::Talks",
    "opensacred_game::pickup::Kneels",
    "opensacred_game::npcs::RisesAgain",
    "opensacred_game::steps::Stepped",
    "opensacred_game::voices::Speaking",
    "opensacred_game::voices::IdleSpeaking",
    "opensacred_game::creature_arts::Bolted",
    "opensacred_game::creature_casts::DruidThorns",
    "opensacred_game::spells::Banished",
    "opensacred_game::dryad_ghosts::Dummy",
    "opensacred_game::shaddar_slaves::Wears",
    "opensacred_game::npcs::Remakes",
    "opensacred_game::npcs::Retexture",
    "opensacred_game::npcs::OnDeath",
    "opensacred_game::rank_symbols::Symbol",
    "opensacred_game::voices::Motions",
    "opensacred_game::fight::Immortal",
    "opensacred_game::blood_stains::PendingStains",
];

/// The components that a creature's [`Doing`] keeps, by their types' paths.
pub const SAVED: &[&str] = &[
    "opensacred_game::ai::Mind",
    "opensacred_game::ai::Woken",
    "opensacred_game::ai::partners::Ran",
    "opensacred_game::ai::Shoos",
    "opensacred_game::npcs::Walk",
    "opensacred_game::flight::Aloft",
    "opensacred_game::npcs::Strikes",
    "opensacred_game::npcs::ScriptClip",
    "opensacred_game::npcs::ClipActs",
    "opensacred_game::npcs::Plays",
    "opensacred_game::npcs::Rearms",
    "opensacred_game::attack::Attack",
    "opensacred_game::attack::Striking",
    "opensacred_game::pickup::Picks",
    "opensacred_game::pickup::Picking",
    "opensacred_game::pickup::Collects",
    "opensacred_game::talk::Talking",
    "opensacred_game::containers::Opens",
    "opensacred_game::doors::Opens",
    "opensacred_game::stashes::Searches",
    "opensacred_game::riding::Seat",
    "opensacred_game::hero_held::HeroHeld",
    "opensacred_game::fight::Downed",
    "opensacred_game::fight::Pushed",
    "opensacred_game::making::Making",
    "opensacred_game::making::Playing",
    "opensacred_game::making::Leap",
    "opensacred_game::making::Knocked",
    "opensacred_game::hurled::Hurls",
    "opensacred_game::backbreaker::TakenUp",
    "opensacred_game::backbreaker::Flung",
    "opensacred_game::carried::Carried",
    "opensacred_game::trample::Trampling",
    "opensacred_game::script_attacks::Phase",
    "opensacred_game::glance::Counts",
    "opensacred_game::creature_casts::Casting",
    "opensacred_game::creature_casts::ShotHeld",
    "opensacred_game::creature_casts::Summoned",
    "opensacred_game::creature_casts::Hired",
    "opensacred_game::creature_arts::Ordered",
    "opensacred_game::creature_arts::Makes",
    "opensacred_game::creature_arts::Leaps",
    "opensacred_game::spider_leaps::Hops",
    "opensacred_game::creature_arts::Volley",
    "opensacred_game::spells::Changed",
    "opensacred_game::spells::Changeling",
    "opensacred_game::spells::Unseen",
    "opensacred_game::spells::Teleporting",
    "opensacred_game::spells::Shielding",
    "opensacred_game::fight::Frenzy",
    "opensacred_game::fight::Bloodlust",
    "opensacred_game::fight::Unfought",
    "opensacred_game::followers::Follower",
    "opensacred_game::dryad_ghosts::Ghost",
    "opensacred_game::effects::Effects",
    "opensacred_game::fight::KnockMarks",
    "opensacred_game::health_rings::Ring",
    "opensacred_game::blood_stains::BloodStains",
];

/// A named creature near the hero and what it is doing, as the command `doings` lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct Listed {
    /// Its entity.
    pub entity: Entity,
    /// The name a save refers to it by.
    pub id: Id,
    /// Its distance from the hero in cells, along the farther axis.
    pub cells: u32,
    /// What it is doing as a save keeps it, none where it does nothing a save keeps.
    pub doing: Option<Doing>,
}

impl Listed {
    /// Its line: its entity, its name, its distance and its doing, as Rust's debug prints them.
    pub fn line(&self) -> String {
        format!(
            "{} {:?} at {} cells: {:?}",
            self.entity, self.id, self.cells, self.doing
        )
    }

    /// Its JSON, of the values of its line ([`Self::line`]): the doing as a save's serde writes
    /// it, its entities as their bits.
    pub fn json(&self) -> Result<serde_json::Value, String> {
        let doing = serde_json::to_value(&self.doing)
            .map_err(|error| format!("the doing of {}: {error}", self.entity))?;
        let id = serde_json::to_value(self.id)
            .map_err(|error| format!("the name of {}: {error}", self.entity))?;
        Ok(serde_json::json!({
            "id": self.entity.to_string(),
            "name": id,
            "cells": self.cells,
            "doing": doing,
        }))
    }
}

/// The named creatures within `radius` cells of the hero, the nearest first, each with what it
/// is doing as a save keeps it (the command `doings`).
pub fn dump(world: &mut World, radius: u32) -> Vec<Listed> {
    near(world, radius)
        .into_iter()
        .map(|(id, entity, cells)| Listed {
            entity,
            id,
            cells,
            doing: Doing::of(world, entity),
        })
        .collect()
}

/// The named creatures within `radius` cells of the hero, the nearest first, each with the
/// components of the game that it bears and that neither its doing keeps nor [`DERIVED`] names
/// (the command `unsaved`).
pub fn unsaved(world: &mut World, radius: u32) -> Vec<String> {
    near(world, radius)
        .into_iter()
        .map(|(id, entity, _)| {
            let mut names: Vec<String> = world
                .inspect_entity(entity)
                .map(|infos| {
                    infos
                        .map(|(_, info)| info.name().to_string())
                        .filter(|name| name.starts_with("opensacred_game::"))
                        .filter(|name| !SAVED.contains(&name.as_str()))
                        .filter(|name| !DERIVED.contains(&name.as_str()))
                        .collect()
                })
                .unwrap_or_default();
            names.sort();
            format!("{entity} {id:?}: {}", names.join(", "))
        })
        .collect()
}

/// The named creatures within `radius` cells of the hero, the nearest first, with their
/// distances in cells.
fn near(world: &mut World, radius: u32) -> Vec<(Id, Entity, u32)> {
    let mut heroes = world.query_filtered::<&Transform, With<crate::hero::Body>>();
    let Some(hero) = heroes.iter(world).next().map(|at| at.translation) else {
        return Vec::new();
    };
    let (hx, hy) = crate::paths::cell_of(hero.x, hero.z);
    let mut named = world.query_filtered::<(Entity, &Named, &Transform), With<crate::ai::Mind>>();
    let mut found: Vec<(Id, Entity, u32)> = named
        .iter(world)
        .map(|(entity, named, at)| {
            let (x, y) = crate::paths::cell_of(at.translation.x, at.translation.z);
            (named.0, entity, x.abs_diff(hx).max(y.abs_diff(hy)))
        })
        .filter(|&(.., cells)| cells <= radius)
        .collect();
    found.sort_by_key(|&(.., cells)| cells);
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::names::{Loading, Names, NamesPlugin, Refs};

    /// A creature's mind, which the doings' creatures bear.
    fn mind() -> crate::ai::Mind {
        crate::ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (76, 2))
    }

    #[test]
    fn the_doings_listed_print_and_give_the_same_values_as_json() {
        let mut world = World::new();
        world.spawn((
            Named(Id::Hero),
            crate::hero::Body::standing(),
            KnockMarks(KnockMarks::SECOND),
            Transform::default(),
        ));
        let wolf = world
            .spawn((
                Named(Id::Placed(30)),
                mind(),
                Transform::from_xyz(300.0, 0.0, 0.0),
            ))
            .id();
        let listed = dump(&mut world, 20);
        let found = listed.iter().find(|listed| listed.entity == wolf).unwrap();
        assert_eq!(found.id, Id::Placed(30));
        let doing = found.doing.as_ref().unwrap();
        assert_eq!(
            found.line(),
            format!(
                "{wolf} Placed(30) at {} cells: Some({doing:?})",
                found.cells
            )
        );
        let json = found.json().unwrap();
        assert_eq!(json["id"], wolf.to_string());
        assert_eq!(json["name"], serde_json::json!({ "Placed": 30 }));
        assert_eq!(json["cells"], found.cells);
        assert_eq!(json["doing"], serde_json::to_value(doing).unwrap());
        assert!(json["doing"]["mind"].is_object());
    }

    #[test]
    fn a_save_keeps_the_doings_within_the_sectors_a_load_brings_in() {
        let mut world = World::new();
        world.spawn((
            Named(Id::Hero),
            crate::hero::Body::standing(),
            crate::fight::Frenzy(10.0),
            Transform::default(),
        ));
        world.spawn((
            Named(Id::Born(1)),
            mind(),
            Transform::from_xyz(500.0, 0.0, 500.0),
        ));
        // A creature of a sector kept beyond them, which a load does not bring in.
        world.spawn((
            Named(Id::Born(2)),
            mind(),
            Transform::from_xyz(100_000.0, 0.0, 0.0),
        ));
        let doings = gather(&mut world, &mut Refs::default());
        assert_eq!(doings.owners().collect::<Vec<_>>(), [Id::Hero, Id::Born(1)]);
    }

    #[test]
    fn a_creatures_doing_goes_back_to_the_creature_of_its_name() {
        let mut saved = App::new();
        saved.add_plugins(NamesPlugin);
        let spider = saved.world_mut().spawn(Named(Id::Born(4))).id();
        let mut effects = Effects::default();
        let poison = opensacred_rules::fight::Poison {
            whole: 4,
            value: 0.4,
            seconds: 12.0,
            gathered: 3,
        };
        effects.poison(poison, spider);
        saved.world_mut().spawn((
            Named(Id::Placed(30)),
            mind(),
            effects,
            KnockMarks(KnockMarks::SECOND),
        ));
        // One doing nothing but its mind, and the hero.
        saved.world_mut().spawn((Named(Id::Born(9)), mind()));
        saved
            .world_mut()
            .spawn((Named(Id::Hero), mind(), KnockMarks(KnockMarks::SECOND)));
        let mut refs = Refs::default();
        let doings = gather(saved.world_mut(), &mut refs);
        // Each creature's mind, and the hero's marks.
        assert_eq!(
            doings.owners().collect::<Vec<_>>(),
            [Id::Hero, Id::Placed(30), Id::Born(9)]
        );
        let text = crate::saves::text_of(&(&refs, &doings)).unwrap();
        let (refs, doings): (Refs, Doings) = ron::from_str(&text).unwrap();
        // The loaded world makes them anew at other slots, the wolf with a mark of its own.
        let mut loaded = App::new();
        loaded.add_plugins(NamesPlugin);
        loaded.world_mut().spawn_batch((0..4).map(|_| ()));
        let spider = loaded.world_mut().spawn(Named(Id::Born(4))).id();
        let wolf = loaded
            .world_mut()
            .spawn((Named(Id::Placed(30)), mind()))
            .id();
        let doings = crate::names::mapped(
            doings,
            &mut Loading {
                refs: &refs,
                names: loaded.world().resource::<Names>(),
                lost: 0,
            },
        );
        assert_eq!(give(loaded.world_mut(), doings), (1, 2));
        let world = loaded.world();
        assert_eq!(
            world.get::<Effects>(wolf).unwrap().timed()[0].source,
            Some(spider)
        );
        assert_eq!(
            world.get::<KnockMarks>(wolf).map(|marks| marks.0),
            Some(KnockMarks::SECOND)
        );
    }

    #[test]
    fn a_doing_takes_away_what_the_creature_did_since_it_was_made() {
        let mut world = World::new();
        let wolf = world.spawn(KnockMarks(KnockMarks::SECOND)).id();
        let mut effects = Effects::default();
        effects.add(opensacred_rules::fight::Effect::new(1, 0.5), 30.0);
        world.entity_mut(wolf).insert(effects);
        Doing::default().give(&mut world, wolf);
        assert!(world.get::<KnockMarks>(wolf).is_none());
        assert!(world.get::<Effects>(wolf).is_none());
    }
}
