//! What the hero's spells do as they act (#872, #873; docs/re/arts.md, "The spells' cast", "The
//! objects' actions", "The Mage's spells"): `making` casts a spell and, once the share of its
//! clip still to play falls below the spell's, sends [`Acts`]. The fireball leaves for its
//! target's place as a bolt (`bolts`); the regeneration gives its bearer its record's effects
//! (`opensacred_rules::spells::effects`) at once, and the stone skin as its shield's clock passes
//! [`SHIELD_TIME`] at the cast's rate, and the crusader's strength after [`STRENGTH_TIME`]; the
//! holy shield turns arrows aside (`arrows`); the irritation and the conversion hold a hostile
//! creature with the effect 13, under which it leaves the hero alone (`ai`), and 14, which turns
//! its sides over (`effects`); the healing adds its health to its bearer's, its most at most. A
//! spell that lasts on its bearer gives it the effect `0x22` too. The Seraphim's
//! lightning strikes its target at once; her holy light stands at its point, and her blades of
//! light and her light go with their bearer, each striking about itself once a second for its
//! time ([`Aura`]). Each one's sight is its own module's (#1092): the stone skin's, the water
//! form's, the quickening's and the crusader's strength's strikes of light `light_strikes`'.
//!
//! The other spells act here too (docs/re/arts.md, "The Mage's other spells", "The Wood Elf's
//! spells", "The Dwarf's spells", "The Daemon's spells"): the Mage's teleport, water form
//! ([`Unseen`]), flesh to stone, ring of frost, banishing circle, hail of meteors, whirlwind, ice
//! splinters, chain lightning, fire spiral, purgatory, fire skin, quickening, gust, shield wall
//! and mana's spring; the Wood Elf's summoning (`followers`), changeling, speed, bubble, thorns,
//! plant cage, lost souls and plants' healing; the Dwarf's greed, mines, burrowing, armour and
//! steel; the Daemon's hell disk, call of death, force of hell, hellfire, tentacles, choir and
//! fear, a kill under her tentacles' effect raising a tentacle and one under her call's raising
//! its value ([`killed`]). Two of the weapon arts' objects fly and act here, as `making` sends
//! them: the Dark Elf's traps' ball, which lands as its explosion, pentagram, confusion, ground's
//! poison or fog ([`throw_trap()`]), and the Vampiress's death's kiss's skull ([`kiss()`]). A
//! creature's cast makes the same objects (`creature_casts`; [`meteors()`], [`thorns()`],
//! [`purgatory()`], [`skin()`], [`strikes_about()`], [`throw_trap()`]), which then strike the
//! caster's foes, the hero and its followers among them (`fight::object_foes`).

use bevy::prelude::*;
use opensacred_rules::arts::bolt_damages;
use opensacred_rules::fight::Effect;
use opensacred_rules::flight;
use opensacred_rules::particles::{
    CHAIN_LEAP_SEGMENTS, CHAIN_SEGMENTS, ChainBolt, Regen, StrikeKind,
};
use opensacred_rules::spells::{
    self, BEAT, BORNE, CONVERSION, CRUSADERS_STRENGTH, FIRE_SKIN, FIREBALL, HEALING, HOLY_SHIELD,
    IRRITATION, LIGHTNING, QUICKENING, REIKI, SHIELD_TIME, SHIELD_WALL, SPRING, STONE_SKIN,
    STRENGTH_TIME, WALL_TIME,
};

use crate::crowd::InTheWay;
use crate::effects::Effects;
use crate::fight::{self, Combat, Health};
use crate::frame::{Playing, Step};
use crate::game::AppState;
use crate::hero::Body;
use crate::npcs::Dies;
use crate::terrain::Level;
use crate::{ai, arrows, iso};

mod acting;
mod auras;
mod blasts;
mod chains;
mod changelings;
mod disks;
mod kills;
mod meteors;
mod mines;
mod saves;
mod sets;
mod shields;
mod skulls;
mod spirals;
mod teleporting;
mod thorns;
mod traps;
mod zones;

use acting::*;
pub(crate) use auras::*;
pub(crate) use blasts::*;
pub(crate) use chains::*;
pub use changelings::*;
// Named, as the glob of `bevy::prelude` brings its query filter of this name too.
pub(crate) use changelings::Changed;
pub(crate) use disks::*;
pub(crate) use kills::*;
pub(crate) use meteors::*;
pub(crate) use mines::*;
pub use saves::*;
use sets::*;
pub(crate) use shields::*;
pub use skulls::*;
pub(crate) use spirals::*;
pub(crate) use teleporting::*;
pub(crate) use thorns::*;
pub use traps::*;
pub(crate) use zones::Banished;
use zones::*;

/// A spell acting: its caster, the spell, its target (the caster for one on itself), the point
/// it was aimed at, and its level in play.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Acts {
    pub caster: Entity,
    pub spell: u16,
    pub target: Entity,
    pub point: Vec3,
    pub level: u32,
}

/// The homing souls' loop, `HELF_AHNEN_LOOP` from each one's start while it flies: the lost
/// souls' (850 `FX_LOSTSOULS`, `0x79D36C`) and the death's kiss's skull's (905
/// `FX_FLYINGSKULL`, `0x7A6399`).
const SOULS_LOOP: u32 = 2058;
/// The Daemon's objects' loops from their starts while they live: the hell disk's
/// `DEMON_HOELLENDISK_LOOP` (1005, `0x7AE040`), the demon fire's `DEMON_HOELLENFEUER` (1015,
/// `0x7B3110`) and the tentacles' `DEMON_TENTAKEL_LOOP` (1013, `0x7B1990`).
const HELL_DISK_LOOP: u32 = 2119;
/// The Daemon's other two loops ([`HELL_DISK_LOOP`]): the demon fire's and the tentacles'.
const DEMON_FIRE_LOOP: u32 = 2124;
const TENTACLES_LOOP: u32 = 2123;
/// The call of death's object at each kill (1010, the particle system `callofdeath`, made at the
/// corpse at `0x533ABD`), whose sight is `doom_signs`': its `VAMP_SHORTCAST` once as it starts
/// (`0x7AFD9E`).
const DOOM_KILL_SOUND: u32 = 2078;

/// The hero in its water form, which no creature takes for its target (`0x54A6D0`; docs/re/
/// arts.md, "The Mage's other spells"; docs/decisions/spawning.md, "Following effects go with their
/// bearers"): the seconds until it starts, 1.6 over the cast's rate
/// after the act (its system's action 6), and how long it lasts then.
#[derive(Component, Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Unseen {
    pub after: f32,
    pub left: f32,
}

impl bevy::ecs::entity::MapEntities for Unseen {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, _: &mut E) {}
}

/// The hero's water form, which a save keeps (#3767).
impl crate::doings::Saves for Unseen {
    type Saved = Unseen;

    fn saved(&self, _: &crate::doings::Moment) -> Option<Self> {
        Some(*self)
    }

    fn again(saved: Self, _: &crate::doings::Moment) -> Option<Self> {
        Some(saved)
    }
}

impl Unseen {
    /// Whether it holds now.
    pub fn holds(self) -> bool {
        self.after <= 0.0
    }
}

/// The dice of the spells' choices at random.
#[derive(Resource)]
pub(crate) struct Dice(pub(crate) crate::spawning::Rng);

/// A sight that goes after its time.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Fades(pub(crate) f32);

/// The demon fire's object (1015, `0x528566`): until when it strikes and how long it lives
/// (`opensacred_rules::spells::hellfire_times`); its look is `demon_fires`'.
#[derive(Component, Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[require(crate::sectors::EndsIdle)]
// Named apart from the particles' demon fire (`opensacred_rules::particles::DemonFire`), which the
// saves' layouts trace by name (#4097); RON writes no names.
#[serde(rename = "SpellDemonFire")]
pub(crate) struct DemonFire {
    pub(crate) times: (f32, f32),
}

/// A whole number of seconds as a float.
pub(crate) fn fight_seconds(seconds: u32) -> f32 {
    u16::try_from(seconds).map_or(f32::MAX, f32::from)
}

/// Whether a creature of the rank `rank` is a boss (`+0x1F4` bit `0x80000`) or a champion
/// (`+0x2B8` bit `0x40`), whom the confusion, the fog and the banishing circle pass over
/// (docs/re/arts.md; #2826).
fn proof(rank: Option<&fight::Ranked>) -> bool {
    rank.is_some_and(|rank| matches!(rank.0, fight::Rank::Boss | fight::Rank::Champion))
}

/// Shares a spell of the damages `damages` that the spellproof of the value `value` on `bearer`
/// turned aside (`0x561860`, #2945): each creature hostile to the hero within
/// [`opensacred_rules::spells::SHARED_WITHIN`] of the bearer, alive and not the bearer, takes a
/// sure strike from the bearer of its share (`opensacred_rules::spells::spellproof_share`), and
/// the symbol of the spell's largest kind fades under it, placed once (the object 864 of the event
/// 1046, `dark_sights`).
pub(crate) fn share_turned(world: &mut World, bearer: Entity, damages: [f32; 4], value: f32) {
    let Some(at) = world
        .get::<GlobalTransform>(bearer)
        .map(GlobalTransform::translation)
    else {
        return;
    };
    let mut creatures =
        world.query_filtered::<(Entity, &GlobalTransform, &ai::Mind, &Health), Without<Dies>>();
    let struck: Vec<Entity> = creatures
        .iter(world)
        .filter(|&(entity, there, mind, health)| {
            entity != bearer
                && mind.hostile()
                && health.current > 0
                && (there.translation() - at).xz().length() < spells::SHARED_WITHIN
        })
        .map(|(entity, ..)| entity)
        .collect();
    let Some(share) = spells::spellproof_share(damages, value, struck.len()) else {
        return;
    };
    let symbol = opensacred_rules::particles::DarkSightKind::turned(damages);
    for target in struck {
        world.spawn(crate::dark_sights::sight(crate::dark_sights::Sight {
            bearer: target,
            kind: symbol,
            seconds: 0.0,
            bone: None,
            follows: false,
        }));
        world.write_message(fight::Hit {
            attacker: bearer,
            target,
            share: 1.0,
            ranged: false,
            art: None,
            fixed: Some(share),
            kind: fight::Kind::Plain,
            word: fight::Word::None,
            ward: false,
            object: false,
            weapon: None,
        });
    }
}

/// The direction on the ground of a fan's bolt at `angle` off the line `base`, turned in the
/// effects' frame ([`opensacred_rules::flight::fanned`]).
pub(crate) fn fanned(base: Vec2, angle: f32) -> Vec2 {
    iso::from_spot(flight::fanned(iso::fx_frame(), iso::spot(base), angle))
}

/// The effects' frame's vector of the ground's `line` (the world's x and z), in which the makers
/// of the fans measure the distance to the aim and turn the line
/// ([`opensacred_rules::flight::in_frame`]).
pub(crate) fn in_frame(line: Vec2) -> Vec2 {
    iso::from_spot(flight::in_frame(iso::fx_frame(), iso::spot(line)))
}

/// Takes each sight away after its time.
fn fade(time: Res<Time>, mut commands: Commands, mut sights: Query<(Entity, &mut Fades)>) {
    for (entity, mut fades) in &mut sights {
        fades.0 -= time.delta_secs();
        if fades.0 <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

/// The spells' chained systems, which run after [`Step::Npcs`] and before [`Step::Models`] so
/// changeling despawns flush before downstream systems run.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Updated;

/// The spells' acts.
pub struct SpellsPlugin;

impl Plugin for SpellsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Acts>()
            .add_observer(killed)
            .insert_resource(Dice(crate::seed::dice(64)))
            .add_systems(
                Update,
                (
                    act,
                    shield,
                    strike,
                    mine,
                    (disk, quench).chain(),
                    meteor,
                    chain,
                    spiral,
                    banish,
                    frost,
                    (stand_in, changelings).chain(),
                    (balls, pentagrams, confusions, fogs),
                    blasts,
                    skulls,
                    teleport,
                    doom,
                    (
                        fade,
                        set_spring,
                        set_boon,
                        (set_fireballs, set_bolts).chain(),
                    ),
                )
                    .chain()
                    .in_set(Updated)
                    .after(Step::Npcs)
                    .before(Step::Models)
                    .in_set(Playing)
                    .in_set(crate::frame::Unpaused),
            );
    }
}

#[cfg(test)]
mod tests;
