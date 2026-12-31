//! The creatures' effects (#763; docs/re/arts.md, "The effects"): what the combat arts and the
//! spells give a creature for a time. Each is added as `0x582D50` adds it, at the list's end, so
//! that two of one id stack, and counted down on the world's tick; whenever the list changes the
//! creature's fight values are made anew with it (`0x5796A0`, `opensacred_rules::fight::Effect`):
//! the hero's attack, defence, damage, resistances, attack speed and regeneration, an NPC's with
//! its pace and its hits' share too. Of the adder's own cases by the effect's id (#761), the
//! module follows the poison's merging (30, #1354) and its cure, the potions' 33 held alone
//! (#1353), the ids held alone, renewed or refused (`opensacred_rules::fight::alone`), and the
//! conversion's turn of sides (14); the
//! others are followed where a feature reads them. At each tick an NPC's bleeding (23), a
//! creature's poison (30) and sets 27 and 31's burn (38) strike their bearer, and an NPC whose
//! time (29) is out dies.

use bevy::ecs::entity::MapEntities;
use bevy::prelude::*;
use opensacred_rules::fight::{Effect, TimedEffect, combat_with, regeneration_with};

use crate::fight::{self, Base, Combat, Experience, Holding, Regenerates, Rules};
use crate::frame::{Step, WorldTick};
use crate::hero::Body;
use crate::npcs::{self, Arms, Npc};

/// An effect, the seconds it still holds, and the creature that gave it where that counts: a
/// poison's (the adder's word, first in the entry's list at `+0x08`).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize, MapEntities)]
pub struct Timed {
    pub effect: Effect,
    pub left: f32,
    /// A save keeps it by its name (`names`, #3755), and a load the creature that bears the name
    /// then, none where none does ([`Effects::forget_lost`]).
    #[entities]
    #[serde(with = "crate::names::optional")]
    pub source: Option<Entity>,
}

impl TimedEffect for Timed {
    type Source = Entity;

    fn new(effect: Effect, left: f32, source: Option<Entity>) -> Self {
        Self {
            effect,
            left,
            source,
        }
    }

    fn effect(&self) -> &Effect {
        &self.effect
    }

    fn effect_mut(&mut self) -> &mut Effect {
        &mut self.effect
    }

    fn left(&self) -> f32 {
        self.left
    }

    fn left_mut(&mut self) -> &mut f32 {
        &mut self.left
    }

    fn source(&self) -> Option<Entity> {
        self.source
    }

    fn source_mut(&mut self) -> &mut Option<Entity> {
        &mut self.source
    }
}

/// The effects that a rise takes off: the bleeding (23), the poison (30) and the knock-out (31)
/// (`0x582BBC`).
const RISE_ENDS: [u32; 3] = [
    opensacred_rules::arts::BLEEDS,
    opensacred_rules::fight::effects::SLOWS,
    opensacred_rules::fight::effects::KNOCKOUT,
];

/// A creature's effects, in the order they were added.
#[derive(
    Component, Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize, MapEntities,
)]
pub struct Effects(#[entities] Vec<Timed>);

impl Effects {
    /// Takes the sources that a load's mapping found no creature for (`names::Loading`) for
    /// none: their effects go on from nobody, as one of no source.
    pub fn forget_lost(&mut self) {
        for timed in &mut self.0 {
            if timed.source == Some(Entity::PLACEHOLDER) {
                timed.source = None;
            }
        }
    }

    /// Clears every effect's source entity (used when exporting a hero into a standalone character
    /// file that carries no world entity references).
    pub fn clear_sources(&mut self) {
        for timed in &mut self.0 {
            timed.source = None;
        }
    }

    /// Removes all active timed effects (the command `effect --clear`).
    pub fn clear(&mut self) -> usize {
        let count = self.0.len();
        self.0.clear();
        count
    }

    /// Adds `effect` from `source` for `seconds` at the list's end, held alone as
    /// [`opensacred_rules::fight::add_effect`] holds it.
    pub fn add_from(&mut self, effect: Effect, seconds: f32, source: Entity) {
        opensacred_rules::fight::add_effect(&mut self.0, effect, seconds, Some(source));
    }

    /// Adds `effect` for `seconds` at the list's end, held alone as
    /// [`opensacred_rules::fight::add_effect`] holds it: so that a creature frozen by the frost's
    /// 15 that a bite 1030, a stone or a cage holds keeps the frost's value for the hold's
    /// seconds, and 1094's two 50s leave one, whose countdown comes in the form's last seconds
    /// (docs/re/arts.md, "The effects").
    pub fn add(&mut self, effect: Effect, seconds: f32) {
        opensacred_rules::fight::add_effect(&mut self.0, effect, seconds, None);
    }

    /// Adds a strike's poison from `source` ([`opensacred_rules::fight::add_poison`], #1354).
    /// Whether it changed the list. The caller leaves out a bearer whose sets refuse the poison
    /// (`opensacred_rules::set_bonuses::Stats::refuses_poison`).
    pub fn poison(&mut self, poison: opensacred_rules::fight::Poison, source: Entity) -> bool {
        opensacred_rules::fight::add_poison(&mut self.0, poison, source)
    }

    /// Whether it bleeds, an effect 23 holding.
    pub fn bleeds(&self) -> bool {
        self.0
            .iter()
            .any(|timed| timed.effect.id == opensacred_rules::arts::BLEEDS)
    }

    /// Adds a script's bleeding (`SetNPCState`'s `0x84`, `0x461D1F`, #3444): the effect 23 of the
    /// whole value 1 and the value `value` for `seconds`, keyed by no art and with no source, by
    /// which its bearer strikes itself ([`bleed`]).
    pub fn bleed_by_script(&mut self, value: f32, seconds: f32) {
        self.0.push(Timed {
            effect: Effect {
                whole: 1,
                ..Effect::new(opensacred_rules::arts::BLEEDS, value)
            },
            left: seconds,
            source: None,
        });
    }

    /// Ends every bleeding (`SetNPCState`'s `0x84 (0, 0)`, `0x461D29`–`0x461DBD`): their seconds
    /// set to 0.001.
    pub fn stop_bleeding(&mut self) {
        for timed in &mut self.0 {
            if timed.effect.id == opensacred_rules::arts::BLEEDS {
                timed.left = CURED_LEFT;
            }
        }
    }

    /// Adds a strike's open wound from `source` ([`opensacred_rules::fight::add_wound`], #1727):
    /// the effect 23 of the value `value` for `seconds`, unless it bleeds already. Whether it went.
    pub fn wound(&mut self, value: f32, seconds: f32, source: Entity) -> bool {
        opensacred_rules::fight::add_wound(&mut self.0, value, seconds, source)
    }

    /// Adds a strike's effect 38 from `source` ([`opensacred_rules::fight::add_spare`];
    /// docs/re/sets.md, "Sets 27 and 31's burn (effect 38)"). Whether it changed the list.
    pub fn spare(&mut self, spare: opensacred_rules::fight::Spared, source: Entity) -> bool {
        opensacred_rules::fight::add_spare(&mut self.0, spare, source)
    }

    /// Adds a potion's effect 33 for `seconds` ([`opensacred_rules::fight::add_alone`]).
    pub fn add_alone(&mut self, effect: Effect, seconds: f32) {
        opensacred_rules::fight::add_alone(&mut self.0, effect, seconds);
    }

    /// Adds the butterflies' effect 31 `effect` for `seconds`
    /// ([`opensacred_rules::fight::add_knock_out`], #3023).
    pub fn knock_out(&mut self, effect: Effect, seconds: f32) -> u32 {
        opensacred_rules::fight::add_knock_out(&mut self.0, effect, seconds)
    }

    /// A green potion's cure of `per_cent` (`0x582D50` at `0x583F1B`): each effect 30 keeps the
    /// value `potions::cured` leaves it, or ends at once.
    pub fn cure(&mut self, per_cent: u32) {
        for timed in &mut self.0 {
            if timed.effect.id != opensacred_rules::fight::effects::SLOWS {
                continue;
            }
            match opensacred_rules::potions::cured(timed.effect.value, per_cent) {
                Some(value) => timed.effect.value = value,
                None => {
                    timed.effect.value = 0.0;
                    timed.left = CURED_LEFT;
                }
            }
        }
    }

    /// Whether an effect keyed by one of `arts` holds (`0x582B00`).
    pub fn holds_any(&self, arts: &[u16]) -> bool {
        self.0
            .iter()
            .any(|timed| arts.iter().any(|&art| timed.effect.art == u32::from(art)))
    }

    /// Raises the value of the first effect of each of `given`'s ids and keys to the one given
    /// where it is the lower, adding none and renewing no seconds, so that each ends when it
    /// would have (`0x5904E0`; docs/re/arts.md, "The Dwarf's").
    pub fn raise_keyed(&mut self, given: &[Effect]) {
        for effect in given {
            if let Some(timed) = self
                .0
                .iter_mut()
                .find(|timed| timed.effect.id == effect.id && timed.effect.art == effect.art)
            {
                timed.effect.value = timed.effect.value.max(effect.value);
            }
        }
    }

    /// The first effect of `id` that holds, changed by `change`; whether one holds.
    pub fn change(&mut self, id: u32, change: impl FnOnce(&mut Effect)) -> bool {
        match self.0.iter_mut().find(|timed| timed.effect.id == id) {
            Some(timed) => {
                change(&mut timed.effect);
                true
            }
            None => false,
        }
    }

    /// The place of the last effect of `id` keyed by `art` ([`opensacred_rules::fight::last_keyed`]).
    fn last_keyed(&self, id: u32, art: u32) -> Option<usize> {
        opensacred_rules::fight::last_keyed(&self.0, id, art)
    }

    /// Whether an effect of `id` keyed by `art` holds.
    pub fn holds_keyed(&self, id: u32, art: u32) -> bool {
        self.last_keyed(id, art).is_some()
    }

    /// The last effect of `id` keyed by `art` held at `seconds` left; whether one holds.
    pub fn hold_last(&mut self, id: u32, art: u32, seconds: f32) -> bool {
        match self.last_keyed(id, art) {
            Some(at) => {
                self.0[at].left = seconds;
                true
            }
            None => false,
        }
    }

    /// The last effect of `id` keyed by `art` given the value `value` and held at `seconds` left;
    /// whether one holds.
    pub fn keep_last(&mut self, id: u32, art: u32, value: f32, seconds: f32) -> bool {
        match self.last_keyed(id, art) {
            Some(at) => {
                self.0[at].effect.value = value;
                self.0[at].left = seconds;
                true
            }
            None => false,
        }
    }

    /// Takes off the last effect of `id` keyed by `art`.
    pub fn remove_last(&mut self, id: u32, art: u32) {
        if let Some(at) = self.last_keyed(id, art) {
            self.0.remove(at);
        }
    }

    /// Whether an effect of `id` holds.
    pub fn holds(&self, id: u32) -> bool {
        self.0.iter().any(|timed| timed.effect.id == id)
    }

    /// The seconds the first effect of `id` still holds.
    pub fn left(&self, id: u32) -> Option<f32> {
        self.0
            .iter()
            .find(|timed| timed.effect.id == id)
            .map(|timed| timed.left)
    }

    /// Gives the first effect of `id` `seconds` more; whether one holds.
    pub fn prolong(&mut self, id: u32, seconds: f32) -> bool {
        match self.0.iter_mut().find(|timed| timed.effect.id == id) {
            Some(timed) => {
                timed.left += seconds;
                true
            }
            None => false,
        }
    }

    /// A rise's end of its bleeding, poison and knock-out: every effect of [`RISE_ENDS`] taken
    /// off (`0x582B30(0)`, from `0x53E460` at `0x53E545`; docs/re/ai.md, "Letting go").
    pub fn rise(&mut self) {
        self.0.retain(|timed| !RISE_ENDS.contains(&timed.effect.id));
    }

    /// Takes off every effect of `id`.
    pub fn remove(&mut self, id: u32) {
        self.0.retain(|timed| timed.effect.id != id);
    }

    /// Takes off every effect keyed by one of `arts` (`0x5888F0`).
    pub fn take_off(&mut self, arts: &[u32]) {
        self.0.retain(|timed| !arts.contains(&timed.effect.art));
    }

    /// Ends every effect keyed by one of `arts` at the tick's wear, its seconds set to 0, as
    /// `0x5888F0` does, so that what its end does follows (the Daemon's form's, `daemon`).
    pub fn end(&mut self, arts: &[u32]) {
        for timed in &mut self.0 {
            if arts.contains(&timed.effect.art) {
                timed.left = 0.0;
            }
        }
    }

    /// The effects and their seconds, in their order.
    pub fn timed(&self) -> &[Timed] {
        &self.0
    }

    /// The effects themselves, as the recomputation takes them.
    pub fn list(&self) -> Vec<Effect> {
        self.0.iter().map(|timed| timed.effect).collect()
    }

    /// A step of `seconds` of each bleeding (the effect 23, `opensacred_rules::arts::bleed`): each
    /// strike's physical damage, the creature that gave its bleeding, none for the scripts'
    /// (`0x5604F5`–`0x560501`), and whether it strikes as an effect's tick, every one but the
    /// kiss's (`opensacred_rules::arts::bleed_ticks`).
    fn bleed(&mut self, seconds: f32) -> Vec<(u32, Option<Entity>, bool)> {
        let mut strikes = Vec::new();
        for timed in &mut self.0 {
            if timed.effect.id == opensacred_rules::arts::BLEEDS {
                let (whole, strike) =
                    opensacred_rules::arts::bleed(timed.effect.whole, timed.effect.value, seconds);
                timed.effect.whole = whole;
                let ticks = opensacred_rules::arts::bleed_ticks(timed.effect.art);
                strikes.extend(strike.map(|strike| (strike, timed.source, ticks)));
            }
        }
        strikes
    }

    /// A step of `seconds` of each poison (the effect 30, `opensacred_rules::fight::poison_tick`):
    /// the poison's damage of each strike and the creature that gave the poison; on a bearer that
    /// is dead, `dead`, each ends at once instead (`0x5605E9`).
    fn poison_step(&mut self, seconds: f32, dead: bool) -> Vec<(u32, Option<Entity>)> {
        let mut strikes = Vec::new();
        for timed in &mut self.0 {
            if timed.effect.id != opensacred_rules::fight::effects::SLOWS {
                continue;
            }
            // Ended without a last gathering (docs/decisions/drawing.md, "A poison's last glow at
            // its bearer's death left out").
            if dead {
                timed.left = CURED_LEFT;
                continue;
            }
            let (gathered, strike) =
                opensacred_rules::fight::poison_tick(timed.effect.art, timed.effect.value, seconds);
            timed.effect.art = gathered;
            strikes.extend(strike.map(|strike| (strike, timed.source)));
        }
        strikes
    }

    /// A step of `seconds` of each effect 38 (`SPARED_BY_FIRE`, `0x560DAD`–`0x561045`;
    /// docs/re/sets.md, "Sets 27 and 31's burn (effect 38)"): the fire damage of each strike and
    /// the creature that gave the burn, using [`opensacred_rules::fight::poison_tick`]; on a dead
    /// bearer, `dead`, each sets its seconds to [`CURED_LEFT`] (`0x560DE6`) and strikes nothing.
    fn fire_burn_step(&mut self, seconds: f32, dead: bool) -> Vec<(u32, Option<Entity>)> {
        let mut strikes = Vec::new();
        for timed in &mut self.0 {
            if timed.effect.id != opensacred_rules::fight::SPARED_BY_FIRE {
                continue;
            }
            if dead {
                timed.left = CURED_LEFT;
                continue;
            }
            let (gathered, strike) =
                opensacred_rules::fight::poison_tick(timed.effect.art, timed.effect.value, seconds);
            timed.effect.art = gathered;
            strikes.extend(strike.map(|strike| (strike, timed.source)));
        }
        strikes
    }

    /// A step of `seconds` of each effect 22's gatherer (its key, `+0x1C`,
    /// `opensacred_rules::arts::sun_tick`): how many marked, each a test of the sun's burn of
    /// the Vampiress's night form (`forms::sunburn`).
    pub fn sun_marks(&mut self, seconds: f32) -> usize {
        let mut marks = 0;
        for timed in &mut self.0 {
            if timed.effect.id == opensacred_rules::arts::NIGHT_FORM {
                let (gathered, marked) =
                    opensacred_rules::arts::sun_tick(timed.effect.art, seconds);
                timed.effect.art = gathered;
                marks += usize::from(marked);
            }
        }
        marks
    }

    /// Takes `seconds` off each effect's time and those whose time is out off the list, then
    /// passes over each effect 31 as the stats' update does
    /// (`opensacred_rules::fight::knockout_pass`): whether one went, and whether a pass made the
    /// poison's glow (`opensacred_rules::fight::knockout_glows`).
    fn wear(&mut self, seconds: f32) -> Worn {
        let before = self.0.len();
        for timed in &mut self.0 {
            timed.left -= seconds;
        }
        self.0.retain(|timed| timed.left > 0.0);
        // The stats' update's pass over each effect 31, after its taker (`0x562E84`).
        let mut glows = false;
        for timed in &mut self.0 {
            if timed.effect.id == opensacred_rules::fight::effects::KNOCKOUT {
                timed.left = opensacred_rules::fight::knockout_pass(&mut timed.effect);
                glows |= opensacred_rules::fight::knockout_glows(&timed.effect);
            }
        }
        Worn {
            went: self.0.len() != before,
            glows,
        }
    }
}

/// What a tick's wear of a creature's effects did ([`Effects::wear`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Worn {
    /// Whether an effect's time ran out.
    went: bool,
    /// Whether an effect 31's pass made the poison's glow at its bearer (`0x562F0B`).
    glows: bool,
}

/// The seconds that an effect 30 cured wholly keeps (the float `0x3A83126F`), so that it goes at
/// the next tick.
const CURED_LEFT: f32 = 0.001;

/// The key of the effect 30 that a heal gives its target with its health, the creature's event 6
/// of the sub-kind 3 (the healing's action 3, `0x5B53A3`; a soul's, `0x5ABD80`'s case `0x30C`):
/// of the whole value and the value 0 for 1 s, a cure of its key's per cent, so every poison's
/// value 0, its key of 90 and above (the adder's row 30, #3139).
pub(crate) const HEAL_CURES: u32 = 100;

/// Cures the poisons of `target` as a heal's effect 30 does ([`HEAL_CURES`]) and washes any
/// per-vertex blood stains off it (`0x52EE43`, `0x402490`).
pub(crate) fn heal_cures(commands: &mut Commands, target: Entity) {
    commands
        .entity(target)
        .entry::<Effects>()
        .and_modify(|mut effects| effects.cure(HEAL_CURES));
    commands.trigger(crate::blood_stains::Wash(target));
}

/// The effect whose going kills an NPC: the raised dead's and the spiders' time (`0x586D80`).
pub const LIFETIME: u32 = 29;

/// Counts each creature's effects down by the tick's seconds; the list counts as changed only
/// when one runs out, so that the values are made anew then. An NPC whose effect 29 goes dies,
/// its health set to 0 (`0x586D80`). An effect 31's pass makes the poison's glow at its living
/// bearer where `opensacred_rules::fight::knockout_glows` holds (`0x562F0B`;
/// `group_looks::poison_glow`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn wear(
    mut commands: Commands,
    tick: Res<WorldTick>,
    mut creatures: Query<
        (
            Entity,
            &mut Effects,
            Option<&mut fight::Health>,
            Has<Body>,
            Has<npcs::Dies>,
        ),
        Without<crate::sectors::OffTimer>,
    >,
) {
    let Some(seconds) = tick.seconds else {
        return;
    };
    for (entity, mut effects, health, hero, dead) in &mut creatures {
        let lived = effects.holds(LIFETIME);
        let worn = effects.bypass_change_detection().wear(seconds);
        if worn.glows && !dead {
            // At the bearer alone, not at its horse as a poison's strike (`0x562F0B`).
            commands.queue(move |world: &mut World| {
                crate::group_looks::poison_glow(world, entity);
            });
        }
        if worn.went {
            effects.set_changed();
            if lived && !effects.holds(LIFETIME) && !hero && !dead {
                debug!("effects: {entity}'s time is out");
                if let Some(mut health) = health {
                    health.current = 0;
                }
                commands.entity(entity).insert(npcs::Dies::unkilled());
            }
        }
    }
}

/// The most of a tick's time that the bleeding, the poison and the night form's gatherer take
/// (`0x5375C0`).
pub(crate) const STEP_AT_MOST: f32 = 0.3;

/// A script's bleeding of the hero (`SetNPCState`'s `0x84`): its value and seconds, or none to
/// end every bleeding (#3444).
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct ScriptBleeding(pub Option<(f32, f32)>);

/// Gives the hero the scripts' bleedings, or ends them ([`ScriptBleeding`]).
fn script_bleedings(
    mut commands: Commands,
    mut bleedings: MessageReader<ScriptBleeding>,
    heroes: Query<Entity, With<Body>>,
) {
    let Some(hero) = heroes.iter().next() else {
        bleedings.clear();
        return;
    };
    for &ScriptBleeding(bleeding) in bleedings.read() {
        debug!("effects: the scripts bleed the hero: {bleeding:?}");
        commands
            .entity(hero)
            .entry::<Effects>()
            .or_default()
            .and_modify(move |mut effects| match bleeding {
                Some((value, seconds)) => effects.bleed_by_script(value, seconds),
                None => effects.stop_bleeding(),
            });
    }
}

/// The strike of a bleeding's `damage`, fixed and physical, which rolls no hit (the event 5), from
/// `attacker`, an effect's tick of the second word 17 where `ticks` (`0x56052C`).
fn bled(attacker: Entity, target: Entity, damage: u32, ticks: bool) -> fight::Hit {
    fight::Hit {
        attacker,
        target,
        share: 1.0,
        ranged: false,
        art: None,
        fixed: Some([
            f32::from(u16::try_from(damage).unwrap_or(u16::MAX)),
            0.0,
            0.0,
            0.0,
        ]),
        kind: fight::Kind::Plain,
        word: if ticks {
            fight::Word::Tick
        } else {
            fight::Word::None
        },
        ward: false,
        object: false,
        weapon: None,
    }
}

/// Each creature's bleeding at each tick of the world (the creature's update `0x5375C0` at
/// `0x537F07`, `0x560340`): each bleeding's strike of its physical damage goes from the creature
/// that gave it, an open wound's striker or the death's kiss's giver, else from the bearer itself,
/// as a script's (`0x5604F5`–`0x560501`, #3444); an effect's tick of the second word 17, which
/// meets no resistance and leeches nothing, but the kiss's (`0x560528`–`0x560538`; docs/re/
/// fight.md, "The rare effects"). Each rolls no hit.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn bleed(
    tick: Res<WorldTick>,
    mut hits: MessageWriter<fight::Hit>,
    mut creatures: Query<
        (Entity, &mut Effects),
        (Without<npcs::Dies>, Without<crate::sectors::OffTimer>),
    >,
) {
    let Some(seconds) = tick.seconds else {
        return;
    };
    for (entity, mut effects) in &mut creatures {
        let strikes = effects
            .bypass_change_detection()
            .bleed(seconds.min(STEP_AT_MOST));
        for (strike, source, ticks) in strikes {
            let attacker = source.unwrap_or(entity);
            debug!("effects: {entity} bleeds {strike} from {attacker}");
            hits.write(bled(attacker, entity, strike, ticks));
        }
    }
}

/// Each creature's poisons at each tick of the world (`0x560340` at `0x5605D3`, the hero's too;
/// #1354): each strike sends its bearer the strike of its poison's damage from the creature that
/// poisoned it as it stands, dying or gone too, or from itself where none is (`0x56070D`–
/// `0x560776`), the event 5 of the kind 0 whose second word is 17, of fixed damage, which rolls no
/// hit and poisons no more (`0x5607C3`), so that a death of the poison is its poisoner's kill,
/// a dead one's too while its body lies within reach; a poisoner gone strikes nothing, its
/// strike's entry finding no attacker (`fight::resolve`, `0x5370B0` at `0x531E1C`; docs/re/
/// fight.md, "The poison"). A dead or dying bearer's poisons end at once
/// ([`Effects::poison_step`]), so that one raised or risen again bears none. Each strike makes the generic
/// system's variant 6 at its bearer, green glows rising about its figure, and at the horse of a
/// riding one (`0x560872`, `0x560968`; `group_looks::poison_glows`, #3081).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn poison(
    mut commands: Commands,
    tick: Res<WorldTick>,
    mut hits: MessageWriter<fight::Hit>,
    mut creatures: Query<
        (
            Entity,
            &mut Effects,
            Option<&fight::Health>,
            Has<npcs::Dies>,
        ),
        Without<crate::sectors::OffTimer>,
    >,
) {
    let Some(seconds) = tick.seconds else {
        return;
    };
    for (entity, mut effects, health, dies) in &mut creatures {
        if !effects.holds(opensacred_rules::fight::effects::SLOWS) {
            continue;
        }
        let dead = dies || health.is_none_or(|health| health.current == 0);
        let strikes = effects
            .bypass_change_detection()
            .poison_step(seconds.min(STEP_AT_MOST), dead);
        for (strike, source) in strikes {
            let attacker = source.unwrap_or(entity);
            debug!("effects: the poison of {attacker} strikes {entity} for {strike}");
            commands.queue(move |world: &mut World| {
                crate::group_looks::poison_glows(world, entity);
            });
            hits.write(fight::Hit {
                attacker,
                target: entity,
                share: 1.0,
                ranged: false,
                art: None,
                fixed: Some([
                    0.0,
                    0.0,
                    0.0,
                    f32::from(u16::try_from(strike).unwrap_or(u16::MAX)),
                ]),
                kind: fight::Kind::Plain,
                word: fight::Word::Tick,
                ward: false,
                object: false,
                weapon: None,
            });
        }
    }
}

/// Each creature's sets 27 and 31 burn (effect 38, `SPARED_BY_FIRE`) at each tick of the world
/// (`0x560340` at `0x560DAD`–`0x561045`; docs/re/sets.md, "Sets 27 and 31's burn (effect 38)"):
/// each strike sends fixed fire damage from the creature that gave the effect (or the bearer
/// itself when none is stored), of kind 0 and second word 17 (`fight::Word::Tick`), bypassing
/// resistances and triggering neither poison 30 nor effect 38; on a dead or dying bearer the
/// effect ends at the next wear (`CURED_LEFT`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn fire_burn(
    tick: Res<WorldTick>,
    mut hits: MessageWriter<fight::Hit>,
    mut creatures: Query<
        (
            Entity,
            &mut Effects,
            Option<&fight::Health>,
            Has<npcs::Dies>,
        ),
        Without<crate::sectors::OffTimer>,
    >,
) {
    let Some(seconds) = tick.seconds else {
        return;
    };
    for (entity, mut effects, health, dies) in &mut creatures {
        if !effects.holds(opensacred_rules::fight::SPARED_BY_FIRE) {
            continue;
        }
        let dead = dies || health.is_none_or(|health| health.current == 0);
        let strikes = effects
            .bypass_change_detection()
            .fire_burn_step(seconds.min(STEP_AT_MOST), dead);
        for (strike, source) in strikes {
            let attacker = source.unwrap_or(entity);
            debug!("effects: effect 38 of {attacker} burns {entity} for {strike} fire");
            hits.write(fight::Hit {
                attacker,
                target: entity,
                share: 1.0,
                ranged: false,
                art: None,
                fixed: Some([
                    0.0,
                    f32::from(u16::try_from(strike).unwrap_or(u16::MAX)),
                    0.0,
                    0.0,
                ]),
                kind: fight::Kind::Plain,
                word: fight::Word::Tick,
                ward: false,
                object: false,
                weapon: None,
            });
        }
    }
}

/// Makes the hero's attack, defence, damage, resistances, attack speed and regeneration anew with
/// its effects whenever they change, at its level and with what it holds and wears, as its
/// level-up makes them (`fight::level_up`); and as the right button's art changes, which its
/// holds take for the art of the bar's right selected slot, whose arts' skills raise its casts'
/// rate (`opensacred_rules::fight::Holds::art`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn refit_hero(
    experience: Res<Experience>,
    rules: Res<Rules>,
    selected: Option<Res<crate::making::Selected>>,
    mut hero: Option<ResMut<crate::hero::Hero>>,
    mut heroes: Query<
        (
            &Base,
            Option<&mut Holding>,
            Ref<Effects>,
            &mut Combat,
            &mut Regenerates,
        ),
        With<Body>,
    >,
) {
    let art = selected.and_then(|selected| selected.0).map(u32::from);
    for (base, mut holding, effects, mut combat, mut regenerates) in &mut heroes {
        let reselected = holding
            .as_deref()
            .is_some_and(|holding| holding.0.art != art);
        if !effects.is_changed() && !reselected {
            continue;
        }
        if reselected && let Some(holding) = holding.as_mut() {
            holding.0.art = art;
        }
        let level = experience.level;
        let holds = holding.map(|holding| holding.0.clone()).unwrap_or_default();
        let skills = fight::hero_skills(base, level, &holds);
        let list = effects.list();
        *combat = Combat(combat_with(base, level, holds, &skills, &list, &rules));
        regenerates.value = regeneration_with(base, level, &skills, &list, &rules);
        // Its walk and run at its pace's factor, which the effects 28, 30, 52 and 58 change.
        if let Some(hero) = hero.as_mut() {
            hero.set_pace(combat.pace_factor_for(base.id, &list, &rules));
        }
    }
}

/// Makes an NPC's fight values anew with its effects whenever they change, at its level
/// (`npcs::refit`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn refit_npcs(
    rules: Res<Rules>,
    mut creatures: Query<
        (
            &Effects,
            &Arms,
            &fight::Health,
            &mut crate::ai::Mind,
            &mut Combat,
            &mut Npc,
            &mut Regenerates,
        ),
        (Without<Body>, Changed<Effects>),
    >,
) {
    for (effects, arms, health, mut mind, mut combat, mut npc, mut regenerates) in &mut creatures {
        // The effect 13 confuses it while it holds (`+0x1F4` bit `0x20000`).
        mind.confused = effects.holds(opensacred_rules::arts::DOMINATED);
        // The effect 14 turns its sides over while it holds (its adder sets `+0x1F4` bit
        // `0x40000`, its taker clears it).
        let turned = effects.holds(opensacred_rules::spells::CONVERTED);
        if mind.turned != turned {
            mind.turned = turned;
            // Its fight with the hero, a friend now, it leaves (**hypothesis**).
            if turned && mind.fighting() && mind.foe().is_none() {
                mind.loses_foe();
            }
        }
        regenerates.value = npcs::refit(
            arms,
            health.level,
            &rules,
            &effects.list(),
            (&mut mind, &mut combat, &mut npc),
        );
    }
}

/// The tick's wear of the effects, which a system that sees an effect's end before it goes runs
/// before.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Wears;

/// The creatures' effects.
pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<ScriptBleeding>().add_systems(
            Update,
            (
                wear.run_if(crate::frame::ticked).in_set(Wears),
                script_bleedings,
                bleed.run_if(crate::frame::ticked),
                poison.run_if(crate::frame::ticked),
                fire_burn.run_if(crate::frame::ticked),
                refit_hero,
                refit_npcs,
            )
                .chain()
                .in_set(crate::frame::Unpaused)
                .in_set(Step::Crowd),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_heros_holds_take_the_right_buttons_art_as_it_changes() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Experience>()
            .init_resource::<Rules>()
            .insert_resource(crate::making::Selected(Some(13)))
            .add_systems(Update, refit_hero);
        let base = opensacred_rules::fight::Base::default();
        let holds = opensacred_rules::fight::Holds::default();
        let rules = opensacred_rules::fight::Rules::default();
        let hero = app
            .world_mut()
            .spawn((
                Body::standing(),
                Base(base),
                Holding(holds.clone()),
                Effects::default(),
                Combat(opensacred_rules::fight::combat(
                    &base,
                    1,
                    holds,
                    &[],
                    &rules,
                )),
                Regenerates(opensacred_rules::fight::Regenerates::new(0.0)),
            ))
            .id();
        let art = |app: &App| {
            app.world()
                .get::<Holding>(hero)
                .map(|holding| holding.0.art)
        };
        app.update();
        assert_eq!(art(&app), Some(Some(13)));
        app.world_mut().resource_mut::<crate::making::Selected>().0 = Some(200);
        app.update();
        assert_eq!(art(&app), Some(Some(200)));
        app.world_mut().resource_mut::<crate::making::Selected>().0 = None;
        app.update();
        assert_eq!(art(&app), Some(None));
    }

    #[test]
    fn a_creature_off_the_timer_keeps_its_effects_seconds_and_bleeds_none_until_it_runs_again() {
        // docs/re/movement.md, "The active sectors": the update that counts its effects down and
        // strikes their ticks stands.
        #[derive(Resource, Default)]
        struct Struck(usize);
        fn collect(mut hits: MessageReader<fight::Hit>, mut struck: ResMut<Struck>) {
            struck.0 += hits.read().count();
        }
        let mut app = App::new();
        let mut tick = WorldTick::default();
        tick.seconds = Some(1.0);
        app.add_plugins(MinimalPlugins)
            .insert_resource(tick)
            .init_resource::<Struck>()
            .add_message::<fight::Hit>()
            .add_systems(Update, (wear, bleed, poison, collect).chain());
        let world = app.world_mut();
        let source = world.spawn_empty().id();
        let mut effects = Effects::default();
        assert!(effects.poison(
            opensacred_rules::fight::Poison {
                whole: 10,
                value: 2.0,
                seconds: 30.0,
                gathered: 0,
            },
            source,
        ));
        assert!(effects.wound(2.0, 30.0, source));
        let health = fight::Health {
            current: 50,
            most: 100,
            level: 1,
        };
        let creature = world
            .spawn((effects, health, crate::sectors::OffTimer))
            .id();
        let poisoned = |app: &App| {
            app.world()
                .get::<Effects>(creature)
                .and_then(|effects| effects.left(opensacred_rules::fight::effects::SLOWS))
        };
        for _ in 0..40 {
            app.update();
        }
        assert_eq!(poisoned(&app), Some(30.0));
        assert_eq!(app.world().resource::<Struck>().0, 0);
        app.world_mut()
            .entity_mut(creature)
            .remove::<crate::sectors::OffTimer>();
        for _ in 0..10 {
            app.update();
        }
        let left = poisoned(&app).expect("the poison goes on");
        assert!((left - 20.0).abs() < 1e-3, "{left}");
        assert!(app.world().resource::<Struck>().0 > 0);
    }

    #[test]
    fn a_dead_or_dying_bearers_poison_ends_at_once_and_a_living_ones_goes_on() {
        let mut app = App::new();
        let mut tick = WorldTick::default();
        tick.seconds = Some(0.1);
        app.add_plugins(MinimalPlugins)
            .insert_resource(tick)
            .add_message::<fight::Hit>()
            .add_systems(Update, (wear, poison).chain());
        let world = app.world_mut();
        let poisoner = world.spawn_empty().id();
        let poisoned = || {
            let mut effects = Effects::default();
            assert!(effects.poison(
                opensacred_rules::fight::Poison {
                    whole: 10,
                    value: 2.0,
                    seconds: 30.0,
                    gathered: 0,
                },
                poisoner,
            ));
            effects
        };
        let health = |current| fight::Health {
            current,
            most: 100,
            level: 1,
        };
        let living = world.spawn((poisoned(), health(50))).id();
        let dead = world.spawn((poisoned(), health(0))).id();
        // Struck down and dying, whose body a raising may stand up again (`followers::stand_up`).
        let dying = world
            .spawn((poisoned(), health(0), npcs::Dies::unkilled()))
            .id();
        app.update();
        app.update();
        let slowed = |entity| {
            app.world()
                .get::<Effects>(entity)
                .unwrap()
                .holds(opensacred_rules::fight::effects::SLOWS)
        };
        assert!(slowed(living));
        assert!(!slowed(dead));
        assert!(!slowed(dying));
    }

    #[test]
    fn a_poisons_tick_strikes_from_its_poisoner_dying_or_gone_and_from_its_bearer_of_none() {
        #[derive(Resource, Default)]
        struct Struck(Vec<(Entity, Entity)>);
        fn collect(mut hits: MessageReader<fight::Hit>, mut struck: ResMut<Struck>) {
            struck
                .0
                .extend(hits.read().map(|hit| (hit.attacker, hit.target)));
        }
        let mut app = App::new();
        let mut tick = WorldTick::default();
        tick.seconds = Some(1.0);
        app.add_plugins(MinimalPlugins)
            .insert_resource(tick)
            .init_resource::<Struck>()
            .add_message::<fight::Hit>()
            .add_systems(Update, (poison, collect).chain());
        let world = app.world_mut();
        let dying = world.spawn(npcs::Dies::default()).id();
        let gone = world.spawn_empty().id();
        world.despawn(gone);
        let poisoned = |source| {
            let mut effects = Effects::default();
            assert!(effects.poison(
                opensacred_rules::fight::Poison {
                    whole: 10,
                    value: 20.0,
                    seconds: 30.0,
                    gathered: 0,
                },
                source,
            ));
            effects
        };
        let health = fight::Health {
            current: 50,
            most: 100,
            level: 1,
        };
        let by_dying = world.spawn((poisoned(dying), health)).id();
        let by_gone = world.spawn((poisoned(gone), health)).id();
        let mut sourceless = poisoned(dying);
        sourceless.0[0].source = None;
        let by_none = world.spawn((sourceless, health)).id();
        for _ in 0..10 {
            app.update();
        }
        let struck = &app.world().resource::<Struck>().0;
        let from = |target| {
            struck
                .iter()
                .find(|&&(_, struck)| struck == target)
                .map(|&(attacker, _)| attacker)
        };
        assert_eq!(from(by_dying), Some(dying));
        assert_eq!(from(by_gone), Some(gone));
        assert_eq!(from(by_none), Some(by_none));
    }

    #[test]
    fn the_daemons_form_holds_one_effect_50_whose_seconds_a_second_renews() {
        use opensacred_rules::arts::{DAEMON_FORM, FORM, FORMED};
        let mut effects = Effects::default();
        let mut started = Effect::new(FORMED, 0.0);
        started.art = u32::from(FORM);
        effects.add(started, 10.0);
        effects.add(Effect::new(2, 0.35), 34.0);
        let mut formed = Effect::new(FORMED, 0.0);
        formed.art = DAEMON_FORM;
        effects.add(formed, 34.0);
        // One effect 50, the first, its seconds the second's; the others stack as they come.
        let fifty: Vec<&Timed> = effects.0.iter().filter(|t| t.effect.id == FORMED).collect();
        assert_eq!(fifty.len(), 1);
        assert_eq!(fifty[0].effect.art, u32::from(FORM));
        assert_eq!(effects.left(FORMED), Some(34.0));
        effects.add(Effect::new(2, 0.35), 34.0);
        assert_eq!(effects.0.len(), 3);
    }

    #[test]
    fn the_adder_renews_or_refuses_the_ids_it_holds_alone() {
        // docs/re/arts.md, "The effects": the adder's one-alone cases (#5411).
        use opensacred_rules::fight::effects::{KEPT, SPEEDS};
        use opensacred_rules::fight::{TIME, time_factor};
        let keyed = |id, value, art| Effect {
            art,
            ..Effect::new(id, value)
        };
        // A creature under the frost's 15 of 0.5, bitten by 1030: one 15, the frost's value and
        // key, its seconds the bite's.
        let mut effects = Effects::default();
        effects.add(keyed(TIME, 0.5, 47), 5.0);
        effects.add(keyed(TIME, 0.0, 1030), 3.0);
        assert_eq!(effects.0.len(), 1);
        assert_eq!(effects.0[0].effect.art, 47);
        assert_eq!(effects.left(TIME), Some(3.0));
        assert!((time_factor(&effects.list()) - 0.5).abs() < 1e-6);
        // The mark 32 and the kept boon 40 renewed so too, from a source as well.
        effects.add(Effect::new(32, 0.0), 2.0);
        effects.add_from(Effect::new(32, 0.0), 6.0, Entity::PLACEHOLDER);
        effects.add(Effect::new(KEPT, 0.2), 1.0);
        effects.add(Effect::new(KEPT, 0.4), 4.0);
        assert_eq!(effects.0.len(), 3);
        assert_eq!(effects.left(32), Some(6.0));
        assert_eq!(effects.left(KEPT), Some(4.0));
        // A second 28, 37 or 61 refused, the first's seconds kept.
        for id in [SPEEDS, 37, 61] {
            effects.add(Effect::new(id, 1.5), 8.0);
            effects.add(Effect::new(id, 2.0), 20.0);
            assert_eq!(effects.left(id), Some(8.0));
        }
        assert_eq!(effects.0.len(), 6);
        // A first 40 of less than a second refused; others stack as they come.
        let mut fresh = Effects::default();
        fresh.add(Effect::new(KEPT, 0.2), 0.9);
        assert!(!fresh.holds(KEPT));
        fresh.add(Effect::new(2, 0.35), 34.0);
        fresh.add(Effect::new(2, 0.35), 34.0);
        assert_eq!(fresh.0.len(), 2);
    }

    #[test]
    fn a_scripts_bleeding_strikes_its_bearer_itself_until_it_is_ended() {
        let mut effects = Effects::default();
        effects.bleed_by_script(10.0, 600.0);
        // From the whole 1, 300 gathered each 0.3 s: the fourth step passes 990 and strikes 12,
        // of no source, a tick.
        let steps: Vec<_> = (0..4).map(|_| effects.bleed(0.3)).collect();
        assert_eq!(steps, [vec![], vec![], vec![], vec![(12, None, true)]]);
        // A strike's wound strikes from its giver, a tick too; the kiss's from its giver, no tick.
        let giver = Entity::from_raw_u32(7).expect("an entity");
        let mut wounded = Effects::default();
        assert!(wounded.wound(10.0, 5.0, giver));
        let kiss = Effect {
            art: opensacred_rules::arts::KISS,
            ..Effect::new(opensacred_rules::arts::BLEEDS, 10.0)
        };
        wounded.add_from(kiss, 5.0, giver);
        let strikes: Vec<_> = (0..4).flat_map(|_| wounded.bleed(0.3)).collect();
        assert_eq!(strikes, [(12, Some(giver), true), (12, Some(giver), false)]);
        // `(0, 0)` ends every bleeding, the wound's too.
        effects.stop_bleeding();
        wounded.stop_bleeding();
        assert!(effects.left(opensacred_rules::arts::BLEEDS) == Some(CURED_LEFT));
        assert!(wounded.left(opensacred_rules::arts::BLEEDS) == Some(CURED_LEFT));
    }

    #[test]
    fn the_butterflies_effect_renews_its_seconds_and_grows_its_art() {
        let of = |art| Effect {
            art,
            ..Effect::new(opensacred_rules::fight::effects::KNOCKOUT, 0.0)
        };
        let mut effects = Effects::default();
        assert_eq!(effects.knock_out(of(500), 10.0), 500);
        // A smaller art renews the seconds alone; a larger one grows the held art by itself.
        effects.0[0].left = 3.0;
        assert_eq!(effects.knock_out(of(400), 10.0), 500);
        assert_eq!(effects.0[0].left, 10.0);
        assert_eq!(effects.knock_out(of(600), 10.0), 1100);
        assert_eq!(effects.0.len(), 1);
    }

    #[test]
    fn the_butterflies_effect_ends_at_the_second_tick_after_its_adding() {
        let of = |art| Effect {
            art,
            ..Effect::new(opensacred_rules::fight::effects::KNOCKOUT, 0.0)
        };
        let mut effects = Effects::default();
        effects.knock_out(of(500), 10.0);
        assert_eq!(effects.0[0].effect.whole, 0);
        // The first tick leaves it its whole value 1 for a moment; the second takes it off.
        assert!(!effects.wear(0.1).went);
        assert_eq!(effects.0[0].effect.whole, 1);
        assert!(effects.wear(0.1).went);
        assert!(!effects.holds(opensacred_rules::fight::effects::KNOCKOUT));
        // A renewal between the two gives it one tick more.
        effects.knock_out(of(500), 10.0);
        effects.wear(0.1);
        effects.knock_out(of(500), 10.0);
        effects.wear(0.1);
        assert!(effects.holds(opensacred_rules::fight::effects::KNOCKOUT));
        effects.wear(0.1);
        assert!(!effects.holds(opensacred_rules::fight::effects::KNOCKOUT));
    }

    #[test]
    fn the_butterflies_effect_of_the_art_1_glows_at_its_living_bearer_alone_at_its_one_pass() {
        // `0x562F0B`: the pass that leaves its whole value 0 makes the poison's glow at the
        // bearer, not at its horse; one of the art 500 leaves 1 and makes none, and a dying
        // bearer none.
        let mut app = App::new();
        let mut tick = WorldTick::default();
        tick.seconds = Some(0.1);
        app.add_plugins(MinimalPlugins)
            .insert_resource(tick)
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>()
            .add_systems(Update, wear);
        let knocked = |art| {
            let mut effects = Effects::default();
            effects.knock_out(
                Effect {
                    art,
                    ..Effect::new(opensacred_rules::fight::effects::KNOCKOUT, 0.0)
                },
                10.0,
            );
            effects
        };
        let world = app.world_mut();
        let horse = world.spawn(GlobalTransform::from_xyz(0.0, 0.0, 0.0)).id();
        let rider = world
            .spawn((
                knocked(1),
                GlobalTransform::from_xyz(0.0, 40.0, 0.0),
                crate::riding::Seat::Riding {
                    horse,
                    speeds: [0.0; 2],
                    offset: Vec3::ZERO,
                },
            ))
            .id();
        let lasting = world
            .spawn((knocked(500), GlobalTransform::from_xyz(5.0, 0.0, 0.0)))
            .id();
        let dying = world
            .spawn((
                knocked(1),
                GlobalTransform::from_xyz(9.0, 0.0, 0.0),
                npcs::Dies::unkilled(),
            ))
            .id();
        app.update();
        let world = app.world_mut();
        let over: Vec<Option<Entity>> = world
            .query::<&crate::puffs::Unmade>()
            .iter(world)
            .map(crate::puffs::Unmade::over)
            .collect();
        assert_eq!(over, [Some(rider)]);
        assert!(!over.contains(&Some(lasting)) && !over.contains(&Some(dying)));
    }

    #[test]
    fn a_saved_poison_keeps_its_dose_and_its_source_by_its_name() {
        use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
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
        assert!(effects.poison(poison, spider));
        effects.add(Effect::new(1, 0.5), 30.0);
        let mut refs = Refs::default();
        let kept = mapped(
            effects.clone(),
            &mut Saving {
                world: saved.world(),
                refs: &mut refs,
            },
        );
        let text = crate::saves::text_of(&(&refs, &kept)).unwrap();
        let (refs, read): (Refs, Effects) = ron::from_str(&text).unwrap();
        // The loaded world's spider, at another slot, gives the poison; where it is not there
        // yet, nobody.
        let mut loaded = App::new();
        loaded.add_plugins(NamesPlugin);
        loaded.world_mut().spawn_batch((0..3).map(|_| ()));
        let again = loaded.world_mut().spawn(Named(Id::Born(4))).id();
        let names = loaded.world().resource::<Names>();
        let mut back = mapped(
            read.clone(),
            &mut Loading {
                refs: &refs,
                names,
                lost: 0,
            },
        );
        back.forget_lost();
        assert_eq!(back.timed()[0].source, Some(again));
        assert_eq!(back.timed()[0].effect, effects.timed()[0].effect);
        assert!((back.timed()[0].left - 12.0).abs() < f32::EPSILON);
        assert_eq!(back.timed()[1].source, None);
        let names = Names::default();
        let mut lost = mapped(
            read,
            &mut Loading {
                refs: &refs,
                names: &names,
                lost: 0,
            },
        );
        lost.forget_lost();
        assert_eq!(lost.timed()[0].source, None);
    }

    #[test]
    fn effects_stack_and_wear_off_with_their_time() {
        let mut effects = Effects::default();
        effects.add(Effect::new(1, 0.2), 0.25);
        effects.add(Effect::new(1, 0.2), 1.0);
        assert_eq!(effects.list(), vec![Effect::new(1, 0.2); 2]);
        // A tick takes its seconds off each; the first runs out at its third.
        assert!(!effects.wear(0.1).went);
        assert!(!effects.wear(0.1).went);
        assert!(effects.wear(0.1).went);
        assert_eq!(effects.timed().len(), 1);
        assert!((effects.timed()[0].left - 0.7).abs() < 1e-6);
    }

    #[test]
    fn a_potions_effect_holds_alone_by_its_whole_value_and_a_cure_eases_the_poison() {
        let potion = |whole, value| Effect {
            whole,
            ..Effect::new(33, value)
        };
        let mut effects = Effects::default();
        effects.add_alone(potion(5, 0.5), 60.0);
        effects.add_alone(potion(4, 0.8), 30.0);
        // A second of a whole value held only lengthens the first to the longer time.
        effects.add_alone(potion(5, 0.9), 90.0);
        effects.add_alone(potion(4, 0.9), 10.0);
        let held: Vec<_> = effects
            .timed()
            .iter()
            .map(|timed| (timed.effect.whole, timed.effect.value, timed.left))
            .collect();
        assert_eq!(held, vec![(5, 0.5, 90.0), (4, 0.8, 30.0)]);
        let poison = Effect {
            whole: 20,
            ..Effect::new(30, 8.0)
        };
        effects.add(poison, 20.0);
        effects.cure(50);
        assert_eq!(effects.timed()[2].effect.value, 4.0);
        effects.cure(100);
        assert_eq!(effects.timed()[2].effect.value, 0.0);
        assert!(effects.wear(0.1).went);
        assert!(!effects.holds(30));
    }

    #[test]
    fn a_poison_joins_anothers_but_not_its_own_and_strikes_from_its_poisoner() {
        let poison = |value, seconds| opensacred_rules::fight::Poison {
            whole: 10,
            value,
            seconds,
            gathered: 0,
        };
        let (a, b) = (
            Entity::from_raw_u32(1).unwrap(),
            Entity::from_raw_u32(2).unwrap(),
        );
        let mut effects = Effects::default();
        assert!(effects.poison(poison(2.0, 3.0), a));
        // The same poisoner's again adds nothing.
        assert!(!effects.poison(poison(9.0, 9.0), a));
        // Another's: both doses over the longer time, the larger dose's poisoner.
        assert!(effects.poison(poison(4.0, 6.0), b));
        let held = effects.timed()[0];
        assert_eq!(
            (held.effect.value, held.left, held.source),
            (5.0, 6.0, Some(b))
        );
        assert_eq!((held.effect.whole, effects.timed().len()), (10, 1));
        // It strikes from its poisoner once it has gathered enough, and ends on a dead bearer.
        let mut strikes = Vec::new();
        for _ in 0..10 {
            strikes.extend(effects.poison_step(0.3, false));
        }
        assert!(!strikes.is_empty());
        assert!(strikes.iter().all(|&(_, source)| source == Some(b)));
        assert!(effects.poison_step(0.3, true).is_empty());
        assert!(effects.wear(0.01).went);
        assert!(!effects.holds(30));
    }

    #[test]
    fn refit_hero_recomputes_speeds_on_pace_change_and_daemon_battle_form_brake() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        let balance = opensacred_data::tables::Balance {
            variables: vec![opensacred_data::tables::BalanceVariable {
                name: "Kampfdaemonbremse".to_owned(),
                offset: 0,
                value: opensacred_data::tables::BalanceValue::F32(0.75),
            }],
            ..Default::default()
        };
        let rules = opensacred_rules::fight::Rules::of(Some(&balance));
        let mut hero = crate::hero::Hero::new(
            String::new(),
            [String::new(), String::new(), String::new()],
            Vec3::ZERO,
        );
        hero.creature = 9;
        hero.set_speeds([70, 180], 1.25, 1.30);
        assert!((hero.speeds[1] - 180.0 * 1.25 * 1.30).abs() < 1e-4);

        let base = Base(opensacred_rules::fight::Base {
            id: 9,
            ..Default::default()
        });
        let initial = opensacred_rules::fight::combat(
            &base.0,
            1,
            opensacred_rules::fight::Holds::default(),
            &[],
            &rules,
        );

        app.insert_resource(Rules(rules))
            .insert_resource(Experience::default())
            .insert_resource(hero)
            .add_systems(Update, refit_hero);

        let mut effects = Effects::default();
        // Effect 28 scales pace by 1.2 (130 * 1.2 = 156, pace_factor 1.56).
        effects.add(Effect::new(28, 1.2), 30.0);
        let entity = app
            .world_mut()
            .spawn((
                Body::standing(),
                effects,
                base,
                Combat(initial),
                Regenerates::new(0.0),
                Holding(opensacred_rules::fight::Holds::default()),
            ))
            .id();

        app.update();
        let hero = app.world().resource::<crate::hero::Hero>();
        assert!((hero.pace - 1.56).abs() < 1e-6, "pace={}", hero.pace);
        assert!(
            (hero.speeds[1] - 180.0 * 1.25 * 1.56).abs() < 1e-3,
            "speeds={:?}",
            hero.speeds
        );

        // Replace with Daemon Battle Form 1097 (`0x449`): pace 130 * 0.75 = 97.5 -> trunc 97 -> 0.97.
        let mut form_effects = Effects::default();
        form_effects.add(
            Effect {
                art: u32::from(opensacred_rules::arts::BATTLE_FORM),
                ..Effect::new(50, 0.0)
            },
            30.0,
        );
        app.world_mut().entity_mut(entity).insert(form_effects);
        app.update();
        let hero = app.world().resource::<crate::hero::Hero>();
        assert!((hero.pace - 0.97).abs() < 1e-6, "braked pace={}", hero.pace);
        assert!(
            (hero.speeds[1] - 180.0 * 1.25 * 0.97).abs() < 1e-3,
            "braked speeds={:?}",
            hero.speeds
        );
    }

    #[test]
    fn effect_38_ticks_fire_damage_with_word_tick_and_ends_on_dead_bearer() {
        #[derive(Resource, Default)]
        struct Fired(Vec<fight::Hit>);
        fn collect(mut hits: MessageReader<fight::Hit>, mut fired: ResMut<Fired>) {
            fired.0.extend(hits.read().copied());
        }
        let mut app = App::new();
        let mut tick = WorldTick::default();
        tick.seconds = Some(0.3);
        app.add_plugins(MinimalPlugins)
            .insert_resource(tick)
            .init_resource::<Fired>()
            .add_message::<fight::Hit>()
            .add_systems(Update, (wear, fire_burn, collect).chain());
        let world = app.world_mut();
        let attacker = world.spawn_empty().id();
        let burn = opensacred_rules::fight::Spared {
            whole: 18,
            value: 2.5,
            seconds: 4.0,
            gathered: 3,
        };
        let mut live_effects = Effects::default();
        assert!(live_effects.spare(burn, attacker));
        // Same source discarded.
        assert!(!live_effects.spare(
            opensacred_rules::fight::Spared {
                seconds: 10.0,
                ..burn
            },
            attacker,
        ));
        let mut dead_effects = Effects::default();
        assert!(dead_effects.spare(burn, attacker));
        let mut sourceless = Effects::default();
        assert!(sourceless.spare(burn, attacker));
        sourceless.0[0].source = None;
        let health = |current| fight::Health {
            current,
            most: 100,
            level: 1,
        };
        let living = world.spawn((live_effects, health(50))).id();
        let dead = world.spawn((dead_effects, health(0))).id();
        let self_burnt = world.spawn((sourceless, health(50))).id();

        // After 4 ticks (1.2 s), gathered 3 + 4 * 75 = 303 > 99 * 2.5 (247.5) -> 3 fire damage!
        for _ in 0..4 {
            app.update();
        }
        let fired = &app.world().resource::<Fired>().0;
        let living_hits: Vec<_> = fired.iter().filter(|h| h.target == living).collect();
        assert_eq!(living_hits.len(), 1);
        assert_eq!(living_hits[0].attacker, attacker);
        assert_eq!(living_hits[0].fixed, Some([0.0, 3.0, 0.0, 0.0]));
        assert_eq!(living_hits[0].kind, fight::Kind::Plain);
        assert_eq!(living_hits[0].word, fight::Word::Tick);
        // Remainder 303 % 100 = 3 kept in `art`.
        assert_eq!(
            app.world().get::<Effects>(living).unwrap().timed()[0]
                .effect
                .art,
            3
        );
        // Sourceless entry strikes from its bearer itself.
        let self_hits: Vec<_> = fired.iter().filter(|h| h.target == self_burnt).collect();
        assert_eq!(self_hits.len(), 1);
        assert_eq!(self_hits[0].attacker, self_burnt);
        // Dead bearer emitted no fire strike and had effect 38 cleared on next wear.
        assert!(fired.iter().all(|h| h.target != dead));
        assert!(
            !app.world()
                .get::<Effects>(dead)
                .unwrap()
                .holds(opensacred_rules::fight::SPARED_BY_FIRE)
        );
    }
}
