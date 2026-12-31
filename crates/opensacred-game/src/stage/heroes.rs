//! The stand's heroes (#5751): a class's hero is a creature of its type ([`Class::creature`]),
//! shown by its weapon sets, the classes of what it holds by which its model picks its clips
//! ([`motions::class`]): the clips that it plays in each set ([`HeroListing`], [`list_hero`]),
//! as the game's hero picks them ([`crate::game::clips_of`]), the weapons that hold each
//! ([`holders`]), and what `stage hero` puts up ([`hero`]).

use std::collections::HashMap;

use clap::ValueEnum;
use serde_json::{Value, json};

use super::{Listing, Subject};
use crate::game::Class;
use crate::motions::{self, Action, OwnIdle, OwnStance, Slots};
use crate::sectors::Shared;

/// The last weapon set, the class 13 of slots of its own; the set 0 is bare hands.
pub const LAST_SET: u8 = 13;

/// The set of a weapon in each hand, the left no shield ([`motions::class`]).
const TWO_WEAPONS: u8 = 8;

/// The kind of the weapons that the set [`TWO_WEAPONS`] holds, one in each hand: the
/// one-handed weapons' (`Weapon.pak +0x1E`).
const ONE_HANDED: u8 = 1;

/// The clips that a class's hero plays in one of its weapon sets, as its model fills its slots.
#[derive(Clone, Debug, PartialEq)]
pub struct SetClips {
    /// The set, 0 to [`LAST_SET`].
    pub set: u8,
    /// The weapons that hold it, by their types ([`holders`]), empty for bare hands; none where
    /// no weapon is of its kind.
    pub items: Option<Vec<u32>>,
    /// Its standing clip: the hero's own case's where its model has it ([`motions::own_idle`]),
    /// else the slot's that the model fills or falls back to ([`Slots::clip`]).
    pub stand: Option<String>,
    /// Its fight stance's clip, the hero's own case's where its model has it
    /// ([`motions::own_stance`]), else the set's ([`Slots::stance`]).
    pub stance: Option<String>,
    /// Its walk's clip, or the one that it falls back to.
    pub walk: Option<String>,
    /// Its run's clip, or the one that it falls back to.
    pub run: Option<String>,
    /// Its attacks' clips in their order, or the stand-in of the first ([`Slots::hero_attacks`]).
    pub attacks: Vec<String>,
    /// Its defending clip, where the model has its slot ([`Slots::defend_slot`]).
    pub defend: Option<String>,
}

/// The clips of the weapon set `set` of the hero of the type `creature`, of a model of the slots
/// `slots`, held by the weapons `items`.
fn set_clips(creature: u32, slots: &Slots, set: u8, items: Option<Vec<u32>>) -> SetClips {
    let owned = |name: Option<&str>| name.map(str::to_owned);
    let stance = match motions::own_stance(creature, set) {
        Some(OwnStance::Slot(slot)) => owned(slots.slot(slot).or_else(|| slots.stance(set))),
        Some(OwnStance::Stand) => None,
        None => owned(slots.stance(set)),
    };
    let own = match motions::own_idle(creature, set) {
        Some(OwnIdle::Stance) => stance.clone(),
        Some(OwnIdle::Slot(slot)) => owned(slots.slot(slot)),
        None => None,
    };
    SetClips {
        set,
        items,
        stand: own.or_else(|| owned(slots.clip(Action::Stand, set).map(|(name, _)| name))),
        stance,
        walk: owned(slots.clip(Action::Walk, set).map(|(name, _)| name)),
        run: owned(slots.clip(Action::Run, set).map(|(name, _)| name)),
        attacks: slots.hero_attacks(set).clips,
        defend: owned(slots.defend_slot(set).and_then(|slot| slots.slot(slot))),
    }
}

/// A class's hero's clips by its weapon sets, as `stage list hero` gives them ([`list_hero`]).
#[derive(Clone, Debug, PartialEq)]
pub struct HeroListing {
    /// The class.
    pub class: Class,
    /// Its model's file, as the assets name it.
    pub model: String,
    /// Its sets, 0 to [`LAST_SET`] in order.
    pub sets: Vec<SetClips>,
}

/// A class's name as the command line takes it (`wood-elf`).
fn named(class: Class) -> String {
    class
        .to_possible_value()
        .map_or_else(String::new, |value| value.get_name().to_owned())
}

impl HeroListing {
    /// The listing of the hero of `class`, of a model `model` of the slots `slots`, each set held
    /// by the weapons that `items` gives it.
    pub fn of(
        class: Class,
        model: String,
        slots: &Slots,
        items: impl Fn(u8) -> Option<Vec<u32>>,
    ) -> Self {
        let creature = class.creature();
        Self {
            class,
            model,
            sets: (0..=LAST_SET)
                .map(|set| set_clips(creature, slots, set, items(set)))
                .collect(),
        }
    }

    /// The clips of its set `set`.
    pub fn set(&self, set: u8) -> Option<&SetClips> {
        self.sets.iter().find(|clips| clips.set == set)
    }

    /// The listing's lines: a head of the class, its type and its model, then a line a set of
    /// the weapons that hold it and its clips by their actions, `none` for an action of no clip.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = vec![format!(
            "{} (creature {}): {}, {} weapon sets",
            named(self.class),
            self.class.creature(),
            self.model,
            self.sets.len()
        )];
        for clips in &self.sets {
            let shown = |clip: &Option<String>| clip.as_deref().unwrap_or("none").to_owned();
            let items = match &clips.items {
                None => "no weapon of its kind".to_owned(),
                Some(items) if items.is_empty() => "bare hands".to_owned(),
                Some(items) => {
                    let items: Vec<String> = items.iter().map(u32::to_string).collect();
                    format!("holding {}", items.join(", "))
                }
            };
            let attacks = if clips.attacks.is_empty() {
                "none".to_owned()
            } else {
                clips.attacks.join(" ")
            };
            lines.push(format!(
                "  set {}, {items}: stand {}, stance {}, walk {}, run {}, attacks {attacks}, defend {}",
                clips.set,
                shown(&clips.stand),
                shown(&clips.stance),
                shown(&clips.walk),
                shown(&clips.run),
                shown(&clips.defend)
            ));
        }
        lines
    }

    /// The listing as the format `json` gives it: `class` (as the command line names it),
    /// `creature`, `model` and `sets`, each of `set`, `items` (null where no weapon is of its
    /// kind), `stand`, `stance`, `walk`, `run`, `attacks` and `defend`, null for an action of no
    /// clip.
    pub fn json(&self) -> Value {
        json!({
            "class": named(self.class),
            "creature": self.class.creature(),
            "model": self.model,
            "sets": self
                .sets
                .iter()
                .map(|clips| json!({
                    "set": clips.set,
                    "items": clips.items,
                    "stand": clips.stand,
                    "stance": clips.stance,
                    "walk": clips.walk,
                    "run": clips.run,
                    "attacks": clips.attacks,
                    "defend": clips.defend,
                }))
                .collect::<Vec<_>>(),
        })
    }
}

/// The weapons that hold the weapon set `set`, of the weapons `weapons`, each its type and its
/// kind (`Weapon.pak +0x1E`), in their order: none for the set 0, bare hands; the first
/// one-handed weapon in each hand for [`TWO_WEAPONS`]; the first weapon of the set's kind for
/// another; none at all where no weapon is of that kind.
pub fn holders(set: u8, weapons: &[(u32, u8)]) -> Option<Vec<u32>> {
    let first = |kind: u8| {
        weapons
            .iter()
            .find(|&&(_, of)| of == kind)
            .map(|&(item, _)| item)
    };
    match set {
        0 => Some(Vec::new()),
        TWO_WEAPONS => first(ONE_HANDED).map(|weapon| vec![weapon, weapon]),
        kind => first(kind).map(|weapon| vec![weapon]),
    }
}

/// The weapons that the stand can put in a hand, each its type and its kind (`Weapon.pak
/// +0x1E`): those whose resolved `Items.pak` record
/// (`opensacred_rules::drops::resolve_item_slots`, `0x4257A0`) is a weapon's
/// ([`crate::npcs::WEAPON`]) with a model; the types of no parent first, then the derived ones,
/// each by its type.
fn shown_weapons(data: &Shared) -> Result<Vec<(u32, u8)>, String> {
    let error = |e: anyhow::Error| format!("{e:#}");
    let items = data.tables.items().map_err(error)?;
    let models = crate::npcs::model_files(&data.assets).map_err(error)?;
    let weapons = data.tables.weapons().map_err(error)?;
    let records: HashMap<u32, &opensacred_data::tables::Item> =
        items.iter().map(|item| (item.slot, item)).collect();
    let resolved =
        opensacred_rules::drops::resolve_item_slots(items.iter().map(|i| i.slot), weapons);
    let mut shown: Vec<(bool, u32, u8)> = weapons
        .iter()
        .filter(|weapon| {
            resolved
                .get(&weapon.id)
                .and_then(|root| records.get(root))
                .is_some_and(|item| {
                    item.category() == crate::npcs::WEAPON
                        && models.contains_key(&item.name.to_ascii_uppercase())
                })
        })
        .map(|weapon| (weapon.parent != 0, weapon.id, weapon.bytes_1c[2]))
        .collect();
    shown.sort_unstable();
    Ok(shown
        .into_iter()
        .map(|(_, item, kind)| (item, kind))
        .collect())
}

/// The clips of the hero of `class` by its weapon sets: its type's model's slots
/// ([`Slots::read`]) and the weapons of each set ([`holders`]) among those that the stand can put
/// in a hand.
pub fn list_hero(data: &Shared, class: Class) -> Result<HeroListing, String> {
    let listing = super::list(data, class.creature())?;
    hero_listing(data, class, &listing)
}

/// The hero listing of `class`, whose type's clips are `listing` ([`list_hero`]).
fn hero_listing(data: &Shared, class: Class, listing: &Listing) -> Result<HeroListing, String> {
    let slots = Slots::read(&data.assets.join(&listing.model)).map_err(|e| format!("{e:#}"))?;
    let weapons = shown_weapons(data)?;
    Ok(HeroListing::of(
        class,
        listing.model.clone(),
        &slots,
        |set| holders(set, &weapons),
    ))
}

/// Why `stage hero` shows nothing ([`hero`]).
#[derive(Clone, Debug, PartialEq)]
pub enum Unshown {
    /// The hero's model has not the clip: the name asked, empty for the set's standing clip.
    Missing(String),
    /// Another reason, which the command tells.
    Refused(String),
}

/// What `stage hero` puts up for the hero of `class` in its weapon set `set`, facing `heading`
/// (#5751), as [`hero_of`] gives it from its type's clips and its hero listing.
pub fn hero(
    data: &Shared,
    class: Class,
    set: u8,
    asked: Option<&str>,
    heading: f32,
) -> Result<Subject, Unshown> {
    let listing = super::list(data, class.creature()).map_err(Unshown::Refused)?;
    let heroes = hero_listing(data, class, &listing).map_err(Unshown::Refused)?;
    hero_of(&listing, &heroes, set, asked, heading)
}

/// What `stage hero` puts up of the hero whose type's clips are `listing` and whose sets are
/// `heroes`, in its weapon set `set`, facing `heading`: its type holding the set's weapons
/// ([`holders`]), playing the clip `asked`, by its name in the model case aside, else the set's
/// standing clip ([`SetClips::stand`]).
pub fn hero_of(
    listing: &Listing,
    heroes: &HeroListing,
    set: u8,
    asked: Option<&str>,
    heading: f32,
) -> Result<Subject, Unshown> {
    let clips = heroes
        .set(set)
        .ok_or_else(|| Unshown::Refused(format!("a hero has the weapon sets 0 to {LAST_SET}")))?;
    let items = clips.items.clone().ok_or_else(|| {
        Unshown::Refused(format!(
            "no weapon that the stand shows is of the set {set}'s kind"
        ))
    })?;
    let clip = match asked {
        Some(asked) => listing
            .clip(asked)
            .map(str::to_owned)
            .ok_or_else(|| Unshown::Missing(asked.to_owned()))?,
        // As a creature's standing clip missing is told, by no name.
        None => clips
            .stand
            .clone()
            .ok_or_else(|| Unshown::Missing(String::new()))?,
    };
    Ok(Subject::Creature {
        creature: heroes.class.creature(),
        clip: Some(clip),
        heading,
        items,
    })
}

#[cfg(test)]
mod tests;
