//! The creatures' drops (#415; docs/re/items.md, "Drops"): as an NPC dies, a hostile creature
//! killed by the living hero asks the rules for its drops (`opensacred_rules::drops`), and each
//! drop becomes its item's model with its texture (`items.pak +0x70`, `+0x08`), thrown from the
//! creature's place at the world's height 0 and flying by the rules (`opensacred_rules::drops::Flight`)
//! until it lies on the ground, where it stays until the hero picks it up (`pickup`, #911),
//! wherever the hero goes, as the original's (#2871; one in flight out of the loaded sectors
//! lands at the height 0, docs/decisions/items.md, "A drop's flight out of the loaded
//! sectors"), and its saves keep it (#1959); the labels on Alt are `labels`'. The `state` command lists the nearest drops, the
//! command `drop` makes the nearest hostile creature drop, and the command `item` throws an item.
//!
//! The module makes and lays the world's other items too: a container's contents ([`contained`],
//! [`throw_to`]), a script's item ([`scripted`]), a quest's reward ([`lay_reward`]), a skeleton
//! warrior's head ([`fling_head`]), a disarmed weapon ([`throw_disarmed`]), the gold pile of a
//! hit ([`PileFromHit`]) and the item dropped off the cursor ([`drop_at`]). And [`Tables`] holds
//! what the game reads of the items' types and of a made item (its values, its level, its price,
//! its sockets, its set and what it asks of its user), which the inventory, the tooltips, the
//! merchants and the smith read too.

use std::collections::HashMap;
use std::ops::Deref;

use anyhow::Result;
use bevy::prelude::*;
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use opensacred_rules::drops::{
    self, Dead, Death, Dropped, Flight, Hero, ItemRecord, ItemTables, ItemTablesInput, Kill, Kind,
    PLAIN_KEY, RUNE_CATEGORY,
};
#[cfg(test)]
use opensacred_rules::drops::{Catalogue, Rules};
use opensacred_rules::spawning::Rng;

use crate::fixed_step::HoldsSteps;
use crate::frame::{Playing, Step, Unpaused};
use crate::game::{AppState, Data};
use crate::hero::Body;
use crate::lines::Texts;
use crate::npcs::{Dies, Retexture};
use crate::terrain::{Heights, Level};
use crate::{ai, crowd, fight, iso, models, npcs, sectors};

/// What the drops read: the engine-free item tables ([`ItemTables`]) composed with each item
/// type's rendering data (model, texture, backpack pose, bar-slot offset, ground glitter, and
/// model glow effect).
#[derive(Resource)]
pub struct Tables {
    items: ItemTables,
    looks: HashMap<u32, (String, Option<String>)>,
    poses: HashMap<u32, Pose>,
    /// Where each type's model lies in a weapon set's slot of the bar, from the slot's corner
    /// (`0x434480`, #1347).
    in_slot: HashMap<u32, Vec2>,
    /// The types that glitter lying on the ground: their `items.pak` record's first word's bit
    /// 19, the byte `+0x02` bit 3 (`0x428460`; #1382, `glitter`).
    glittering: std::collections::HashSet<u32>,
    /// Each slot's effect of the second model renderer (`Item::model_effect`'s kind), by which an
    /// item's model draws its own glows (`own_glows`, #2091).
    effects: HashMap<u32, u8>,
}

impl Deref for Tables {
    type Target = ItemTables;

    fn deref(&self) -> &Self::Target {
        &self.items
    }
}

/// Alias for [`ItemRecord`] kept for callers inside `opensacred-game`.
pub(crate) type Record = ItemRecord;

/// The bit of an `items.pak` record's byte `+0x02` of a type that glitters on the ground, its
/// first word's bit 19 (`0x428460`).
const GLITTERS: u8 = 0x08;

/// `DROPRUNE`, a rune's drop's sound (docs/re/sound.md, "Items, gold and levels").
const DROP_RUNE: u32 = 7028;

/// How an item's model lies in the backpack's grid (`0x434270`, its `Weapon.pak` record's floats
/// `+0x00` to `+0x18`): a scale, three turns in radians and two offsets (docs/re/inventory.md,
/// "Drawing it").
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub scale: f32,
    pub turns: [f32; 3],
    pub offsets: [f32; 2],
}

impl Tables {
    /// Tables of no files but the types `items`, each of its category and the art that it names
    /// as a rune (none for 0), for the other modules' tests.
    #[cfg(test)]
    pub(crate) fn of_items(items: &[(u32, u8, u16)]) -> Self {
        let inner = ItemTables {
            categories: items
                .iter()
                .map(|&(item, category, _)| (item, category))
                .collect(),
            rune_arts: items
                .iter()
                .filter(|&&(.., art)| art != 0)
                .map(|&(item, _, art)| (item, art))
                .collect(),
            ..ItemTables::default()
        };
        Self {
            items: inner,
            looks: HashMap::new(),
            poses: HashMap::new(),
            in_slot: HashMap::new(),
            glittering: std::collections::HashSet::new(),
            effects: HashMap::new(),
        }
    }

    /// Forwards [`ItemTables::item_level`].
    pub(crate) fn item_level(
        &self,
        dropped: &Dropped,
        rules: &opensacred_rules::fight::Rules,
    ) -> u32 {
        self.items.item_level(dropped, rules)
    }

    /// Forwards [`ItemTables::asked_level`].
    pub(crate) fn asked_level(
        &self,
        dropped: &Dropped,
        rules: &opensacred_rules::fight::Rules,
    ) -> u32 {
        self.items.asked_level(dropped, rules)
    }

    /// Forwards [`ItemTables::record_of`].
    pub(crate) fn record_of(&self, dropped: &Dropped) -> Record {
        self.items.record_of(dropped)
    }

    /// Forwards [`ItemTables::set_name`].
    pub(crate) fn set_name(&self, item: u32) -> Option<u32> {
        self.items.set_name(item)
    }

    /// Forwards [`ItemTables::set_name_of`].
    pub(crate) fn set_name_of(&self, set: u8) -> Option<u32> {
        self.items.set_name_of(set)
    }

    /// Forwards [`ItemTables::set_of`].
    pub(crate) fn set_of(&self, item: u32) -> Option<u8> {
        self.items.set_of(item)
    }

    /// Forwards [`ItemTables::plain`].
    pub(crate) fn plain(&self, item: u32) -> Option<Dropped> {
        self.items.plain(item)
    }

    /// Sets each `(item, model)`'s model look, for tests that exercise [`Self::look`].
    #[cfg(test)]
    pub(crate) fn with_looks(mut self, looks: &[(u32, &str)]) -> Self {
        for &(item, model) in looks {
            self.looks.insert(item, (model.to_owned(), None));
        }
        self
    }

    /// Replaces the catalogue from `items`, for tests that exercise `catalogue()` directly.
    #[cfg(test)]
    pub(crate) fn with_catalogue(mut self, items: &[opensacred_data::tables::Item]) -> Self {
        self.items.catalogue = Catalogue::new(items, &[], &[], &self.items.templates);
        self
    }

    /// Sets each `(item, kind)`'s weapon kind (`Weapon.pak +0x1E`), for other modules' tests.
    #[cfg(test)]
    pub(crate) fn with_weapon_kinds(mut self, kinds: &[(u32, u8)]) -> Self {
        for &(item, kind) in kinds {
            self.items
                .records
                .insert(item, (0, kind, fight::ItemValues::default()));
        }
        self
    }

    /// Sets each `(item, size)`'s backpack grid footprint (`0x428D60`), for other modules' tests.
    #[cfg(test)]
    pub(crate) fn with_sizes(mut self, sizes: &[(u32, (u8, u8))]) -> Self {
        self.items.sizes.extend(sizes.iter().copied());
        self
    }

    /// Sets each `(item, set)`'s set number (`Weapon.pak +0x23`), for other modules' tests.
    #[cfg(test)]
    pub(crate) fn with_sets(mut self, sets: &[(u32, u8)]) -> Self {
        for &(item, set) in sets {
            self.items.set_numbers.insert(item, set);
        }
        self
    }

    /// Sets each `(item, values)`'s base item values, for other modules' tests.
    #[cfg(test)]
    pub(crate) fn with_record_values(mut self, values: &[(u32, fight::ItemValues)]) -> Self {
        for &(item, item_values) in values {
            let entry = self
                .items
                .records
                .entry(item)
                .or_insert_with(|| (0, 0, fight::ItemValues::default()));
            entry.2 = item_values;
        }
        self
    }

    /// Sets each `(item, word)`'s flags word (`Weapon.pak +0x84..+0x87`), for other modules' tests.
    #[cfg(test)]
    pub(crate) fn with_record_words(mut self, words: &[(u32, u32)]) -> Self {
        for &(item, word) in words {
            self.items
                .records
                .insert(item, (word, 0, fight::ItemValues::default()));
        }
        self
    }

    /// Marks `items` as glittering (`items.pak +0x38` bit `0x1000`), for other modules' tests.
    #[cfg(test)]
    pub(crate) fn with_glittering(mut self, items: impl IntoIterator<Item = u32>) -> Self {
        self.glittering.extend(items);
        self
    }

    /// Marks each `item` as belonging to a set, for other modules' tests.
    #[cfg(test)]
    pub(crate) fn with_set_items(mut self, items: &[u32]) -> Self {
        for &item in items {
            self.items.set_names.insert(item, 1);
        }
        self
    }

    /// Populates `set_names`, `set_hashes`, `set_numbers`, and `set_pieces` from `sets`, for
    /// other modules' tests.
    #[cfg(test)]
    pub(crate) fn with_item_sets(mut self, sets: &[opensacred_data::tables::ItemSet]) -> Self {
        let (set_names, set_hashes, set_numbers, set_pieces) = ItemTables::set_maps(sets);
        self.items.set_names.extend(set_names);
        self.items.set_hashes.extend(set_hashes);
        self.items.set_numbers.extend(set_numbers);
        self.items.set_pieces.extend(set_pieces);
        self
    }

    /// Marks each `item` as an element stone (`0x428680`), for other modules' tests.
    #[cfg(test)]
    pub(crate) fn with_element_stones(mut self, stones: &[u32]) -> Self {
        self.items.element_stones.extend(stones.iter().copied());
        self
    }

    /// Sets explicit `items.pak +0x20` name keys for unit tests.
    #[cfg(test)]
    pub(crate) fn with_name_keys(mut self, keys: &[(u32, u32)]) -> Self {
        self.items.name_keys.extend(keys.iter().copied());
        self
    }

    /// Sets explicit `Weapon.pak +0x14..=+0x1B` requirement bytes for unit tests.
    #[cfg(test)]
    pub(crate) fn with_requirements(mut self, reqs: &[(u32, [u8; 8])]) -> Self {
        self.items.requirements.extend(reqs.iter().copied());
        self
    }

    /// Sets explicit item prices for unit tests.
    #[cfg(test)]
    pub(crate) fn with_prices(mut self, prices: &[(u32, i64)]) -> Self {
        self.items.prices.extend(prices.iter().copied());
        self
    }

    /// The tables of `tables/` (the balance's values the original's where `balance.ron` lacks
    /// them) and the models and textures of the converted items.
    fn read(shared: &sectors::Shared) -> Result<Self> {
        let assets = &shared.assets;
        let items = shared.tables.items()?;
        let weapons = shared.tables.weapons()?;
        let sets = shared.tables.item_sets()?;
        let modifiers = shared.tables.weapon_modifiers()?;
        let balance = shared.tables.balance().ok();
        // The runes that the drops draw from (#1183), none from assets made before them.
        let runes: &[u32] = shared.tables.runes().unwrap_or_else(|e| {
            warn!("drops: {e}; no runes drop");
            &[]
        });
        let type_names = shared.tables.type_names().unwrap_or_else(|e| {
            warn!("drops: {e}; using items.pak model names");
            &[]
        });
        // The classes' variants (#1516), none from assets made before them.
        let switches: &[opensacred_data::tables::ArmourSwitch] =
            shared.tables.armour_switches().unwrap_or_else(|e| {
                warn!("drops: {e}; no item has a class's variant");
                &[]
            });
        // The bosses' drops by their type (#2269), none from assets converted before them.
        let boss_drops = shared.tables.boss_drops().unwrap_or_default();
        let inner = ItemTables::new(ItemTablesInput {
            items,
            weapons,
            sets,
            modifiers,
            balance,
            runes,
            type_names,
            switches,
            boss_drops,
        });
        let models = npcs::model_files(assets)?;
        let textures = npcs::texture_files(assets)?;
        let glittering = items
            .iter()
            .filter(|item| item.subclass & GLITTERS != 0)
            .map(|item| item.slot)
            .collect();
        let effects = items
            .iter()
            .filter_map(|item| Some((item.slot, item.model_effect()?.0)))
            .collect();
        let looks = items
            .iter()
            .filter_map(|item| {
                let model = models.get(&item.name.to_ascii_uppercase())?.clone();
                let texture = match item.words_08[0] {
                    0 => None,
                    number => textures.get(&number).cloned(),
                };
                Some((item.slot, (model, texture)))
            })
            .collect();
        let poses = weapons
            .iter()
            .map(|weapon| {
                let [scale, a, b, c, first] = weapon.floats_00;
                (
                    weapon.id,
                    Pose {
                        scale,
                        turns: [a, b, c],
                        offsets: [first, weapon.float_18],
                    },
                )
            })
            .collect();
        // A model in a weapon set's slot (`0x434480`): the record's cells' half sizes (`+0x1C`,
        // `+0x1D`, 16 pixels a cell) less its signed bytes `+0x14` and `+0x15`, and 2 and 5.
        let in_slot = weapons
            .iter()
            .map(|weapon| {
                let [width, height, ..] = weapon.bytes_1c;
                let [x, y, ..] = weapon.bytes_14.map(|byte| f32::from(byte.cast_signed()));
                (
                    weapon.id,
                    Vec2::new(
                        f32::from(width) * 16.0 - x + 2.0,
                        f32::from(height) * 16.0 - y + 5.0,
                    ),
                )
            })
            .collect();
        Ok(Self {
            items: inner,
            looks,
            poses,
            in_slot,
            glittering,
            effects,
        })
    }

    /// The key of the name that the item maker gave `dropped`, where it made it, of the names
    /// that `texts` holds a text for (`opensacred_rules::drops::name`, `0x5C3130`; #1424): the
    /// words of its quality, its element, its class and its bonuses, else its family's.
    pub fn made_name(&self, texts: &Texts, dropped: &Dropped) -> Option<String> {
        self.items.made_name(dropped, |key| {
            texts.named(key).is_some_and(|t| !t.is_empty())
        })
    }

    /// Whether an item of the type `item` glitters lying on the ground, by its derived type's
    /// root's record.
    pub fn glitters(&self, item: u32) -> bool {
        let slot = self.items.catalogue.slot(item).unwrap_or(item);
        self.glittering.contains(&item) || self.glittering.contains(&slot)
    }

    /// What the model of an item of the type `item` draws of its own
    /// (`opensacred_rules::particles::own_glows`, `0x5BEE90`): by its own weapon record's parent,
    /// and by the effect of its entry, its derived type's root's.
    pub fn own_glows(&self, item: u32) -> opensacred_rules::particles::OwnGlows {
        let slot = self.items.catalogue.slot(item).unwrap_or(item);
        opensacred_rules::particles::own_glows(
            item,
            self.items.parent(item),
            self.effects.get(&slot).copied(),
        )
    }

    /// Where the model of an item of the type `item` lies in a weapon set's slot of the bar, from
    /// the slot's corner (`0x434480`), of its derived type's root; the corner for a type of no
    /// record.
    pub fn in_slot(&self, item: u32) -> Vec2 {
        let slot = self.items.catalogue.slot(item).unwrap_or(item);
        self.in_slot
            .get(&item)
            .or_else(|| self.in_slot.get(&slot))
            .copied()
            .unwrap_or(Vec2::ZERO)
    }

    /// The model, the texture and the backpack's pose of an item of the type `item`, of its
    /// derived type's root.
    pub fn look(&self, item: u32) -> Option<(&str, Option<&str>, Pose)> {
        let slot = self.items.catalogue.slot(item).unwrap_or(item);
        let (model, texture) = self.looks.get(&slot)?;
        let pose = self
            .poses
            .get(&item)
            .or_else(|| self.poses.get(&slot))
            .copied()
            .unwrap_or(Pose {
                scale: 1.0,
                ..Pose::default()
            });
        Some((model.as_str(), texture.as_deref(), pose))
    }
}

/// The tables being read, at the start, off the main thread.
#[derive(Resource)]
struct Reading(Task<Result<Tables>>);

/// The rolls of the drops and their flights, from the game's own generator rather than the C
/// library's `rand()` (docs/decisions/items.md, "Drops rolled by the game's generator").
#[derive(Resource)]
pub(crate) struct Dice(pub(crate) Rng);

/// The creatures that made the last jewel and the last rune, each of which makes no other until
/// another creature makes one (#610, #1183).
#[derive(Resource, Default)]
struct LastJewel(drops::LastJewel);

/// The survival counter's upper limit, in seconds (`0x424A60`).
const SURVIVAL_CAP: f64 = 2_147_483.646;

/// The survival counter, in seconds: the time the hero has stood in its fight stance since its
/// last death, which the survival bonus, a kill's bonus, a container's key and the level of a
/// script's creature read in whole minutes, as the original's statistics' counter `+0x570C`
/// (docs/re/questbook.md, "The statistics' book"; #3785): it counts while a hostile is in the
/// fight's reach of the hero ([`survive`]), the hero's fall clears it, a save keeps it. It counts
/// the world's time whole, where the original adds each frame's milliseconds truncated
/// (docs/decisions/fight.md, "Survival counter by the world's time").
#[derive(Resource, Default)]
pub(crate) struct Survival(f64);

impl Survival {
    /// The counter of a save (`saves`), in seconds, clamped to [`SURVIVAL_CAP`].
    pub(crate) fn of(seconds: f64) -> Self {
        Self(if seconds.is_finite() {
            seconds.clamp(0.0, SURVIVAL_CAP)
        } else {
            0.0
        })
    }

    /// The seconds counted, as a save keeps them.
    pub(crate) fn seconds(&self) -> f64 {
        self.0
    }

    /// The whole minutes counted, as the original reads them for a script's creature's level
    /// (`0x424650`, its seconds over 60, at `0x48463A`).
    pub(crate) fn minutes(&self) -> u32 {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "whole minutes, positive, far below the integers' range"
        )]
        let minutes = (self.0 / 60.0).floor().max(0.0) as u32;
        minutes
    }

    /// The counter as the creatures' levels take it, with the part of the sets of the hero
    /// that holds `holding` (`opensacred_rules::fight::Played`, M12).
    pub(crate) fn time(&self, holding: Option<&crate::fight::Holding>) -> crate::fight::Played {
        crate::fight::Played {
            minutes: self.minutes(),
            sets: holding.map_or(0, |holding| holding.0.sets.played_part()),
        }
    }
}

/// A drop: what it is, whether it rests on the ground, and the layer it lies on (`+0x21` /
/// `0x53A170`).
#[derive(Component, Clone, Debug)]
pub struct Lying {
    /// The dropped item's data.
    pub dropped: Dropped,
    /// Whether the drop's flight has come to rest.
    pub resting: bool,
    /// The terrain or building-floor layer the drop lies on (`None` for ground).
    pub level: Level,
}

/// A drop in flight, the level it flies on, whether it stays upright, and whether it is the
/// hero's marked item (`+0xB0` bit `0x8000000`, which a container's throw `0x5C9BA0` sets),
/// which lands within the hero's reach.
#[derive(Component)]
pub(crate) struct Flying {
    flight: Flight,
    level: Level,
    upright: bool,
    marked: bool,
}

impl Flying {
    /// The level it flies on, on which it lands.
    pub(crate) fn level(&self) -> Level {
        self.level
    }

    /// Whether the drop carries `+0xB0` bit `0x8000000` (a container throw's reachability mark).
    #[cfg(test)]
    pub(crate) fn is_marked(&self) -> bool {
        self.marked
    }

    /// The arc destination on the ground, when flying along [`Flight::to_point`].
    #[cfg(test)]
    pub(crate) fn arc_to(&self) -> Option<[f32; 2]> {
        self.flight.arc.map(|arc| arc.to)
    }
}

/// World units of the height of `height` units of the models' height (`terrain`).
fn up(height: f32) -> f32 {
    iso::height(height * iso::PIXELS_PER_MODEL_HEIGHT)
}

/// The world point of a flight's point.
fn world([x, y, z]: [f32; 3]) -> Vec3 {
    Vec3::new(x, up(z), y)
}

/// The turn of a drop's model by its flight's angles about the original's axes: x, the ground's
/// y (the world's z) and the height (the world's y).
fn turn([x, y, z]: [f32; 3]) -> Quat {
    Quat::from_euler(EulerRot::YZX, z, y, x)
}

/// What the hero is to the drops, if it lives: its type, its level and its effective skills
/// (base plus worn item and set bonuses, `0x582450(skill, 0)`).
fn hero_of(
    base: &fight::Base,
    health: &fight::Health,
    level: u32,
    holding: Option<&fight::Holding>,
) -> Option<Hero> {
    (health.current > 0).then(|| hero(base, level, holding))
}

/// What the hero of the values `base` at the level `level` is to the choice of an item's type:
/// its type, its level and its effective skills (`0x582450(skill, 0)` when `holding` is present,
/// else base skills).
pub(crate) fn hero(base: &fight::Base, level: u32, holding: Option<&fight::Holding>) -> Hero {
    let skills = match holding {
        Some(holding) => fight::hero_skills(base, level, &holding.0),
        None => fight::skills(base, level, true),
    };
    Hero {
        creature: base.id,
        level,
        skills,
        ..Hero::default()
    }
}

/// Gives `hero` the runes it carries in `pack` and stores in the town `chest` (`0x5DEBC0`,
/// `0x5DEC90`) and its arts' levels of `arts`, by which a rune's chance goes (`0x5598B0`,
/// `0x5595A0`), and the types it wears across all worn slots including the active weapon-set hands
/// (`sets`, slots 12–13; `0x55A8E7`–`0x55B2CB`).
pub(crate) fn carrying(
    hero: &mut Hero,
    (pack, chest, sets): (
        &crate::pickup::Pack,
        Option<&crate::town_stash::Chest>,
        Option<&crate::sets::WeaponSets>,
    ),
    arts: Option<&crate::arts::HeroArts>,
    tables: &Tables,
) {
    let runes = pack
        .items
        .iter()
        .chain(chest.into_iter().flat_map(|chest| &chest.items))
        .filter(|(_, dropped)| tables.category(dropped.item) == RUNE_CATEGORY)
        .count();
    hero.runes = u32::try_from(runes).unwrap_or(u32::MAX);
    hero.arts = arts.map_or(0, |arts| arts.arts.levels());
    // The types it wears, including the active weapon-set hands, which weigh the choice of a set's
    // piece (#2268).
    let active_hands = sets
        .and_then(|sets| sets.halves.get(sets.selected))
        .into_iter()
        .flatten()
        .flatten()
        .map(|dropped| dropped.item);
    hero.worn = pack
        .worn
        .iter()
        .flatten()
        .map(|(_, dropped)| dropped.item)
        .chain(active_hands)
        .collect();
}

/// Throws `dropped` from a container at `from` to `to` on `level` (`0x5C9BA0`), along the arc of
/// [`Flight::to_point`], marked as the hero's: where it lands out of the hero's reach it is
/// moved to the hero ([`fly`]).
pub(crate) fn throw_to(
    commands: &mut Commands,
    (assets, tables): (&AssetServer, &Tables),
    (from, to, level): (Vec3, Vec3, Level),
    dropped: Dropped,
) {
    let flight = Flight::to_point([from.x, from.z], [to.x, to.z]);
    lay(commands, (assets, tables), (flight, level, true), dropped);
}

/// Lays `dropped` at rest at `at` on `level` with no flight ([`Flight::laid`]) and unmarked
/// (`marked = false`), as a script's `CreateObj` lays a random item at `CPOS:HERO` (`0x4863D4`,
/// `0x45FF80`).
pub(crate) fn lay_at(
    commands: &mut Commands,
    (assets, tables): (&AssetServer, &Tables),
    (at, level): (Vec2, Level),
    dropped: Dropped,
) {
    let flight = Flight::laid([at.x, at.y]);
    lay(commands, (assets, tables), (flight, level, false), dropped);
}

/// Makes the item of a container's contents, `item` at `level` by the item maker's key `key`
/// (`0x5D57C0` as `FillChest` calls it, `opensacred_rules::drops::contained`; #1381, #2858) on
/// `difficulty`; none of a type the table does not hold. Gold, potions and runes come as their
/// records hold them, and so does an item that the maker has no template for: by the key 0, the
/// fall-back of a hidden stash's item that `CreateObj`'s maker leaves as it is.
pub(crate) fn contained(
    tables: &Tables,
    (dice, difficulty): (&mut Dice, drops::Difficulty),
    (item, level, key): (u32, u32, u8),
) -> Option<Dropped> {
    contained_with(tables, (&mut dice.0, difficulty), (item, level, key))
}

/// [`contained`] drawing from an arbitrary `dice` (such as a container's chest-seeded `Rng`,
/// `0x4A0705`, `0x5D57C0`).
pub(crate) fn contained_with(
    tables: &Tables,
    (dice, difficulty): (
        &mut impl opensacred_rules::spawning::Dice,
        drops::Difficulty,
    ),
    (item, level, key): (u32, u32, u8),
) -> Option<Dropped> {
    drops::contained(
        (&tables.catalogue, &tables.templates),
        (tables.rules.sockets(), difficulty),
        (item, level, key),
        dice,
    )
}

/// The bonus that the hero holding `holding` gives the quality keys of a container's items after
/// the survival counter `played` (`opensacred_rules::drops::Rules::opener_bonus`, `0x5D57C0`,
/// #2858): of its whole minutes and its luck.
pub(crate) fn opener_bonus(
    tables: &Tables,
    played: &Survival,
    holder: u32,
    (holding, combat): (Option<&fight::Holding>, Option<&fight::Combat>),
) -> Option<u32> {
    let (luck, _) = luck_of(holder, holding, combat);
    tables.rules.opener_bonus(played.minutes(), luck)
}

/// What a script's `CreateObj` makes of the item of type `item` that it lays at `level` on
/// `difficulty`, only raised where `raised` (`opensacred_rules::drops::scripted`, #1125); none
/// where it leaves the item as its type's record holds it.
pub(crate) fn scripted(
    tables: &Tables,
    difficulty: drops::Difficulty,
    (item, level, raised): (u32, u32, bool),
    dice: &mut impl opensacred_rules::spawning::Dice,
) -> Option<Dropped> {
    drops::scripted(
        (&tables.catalogue, &tables.templates),
        (&tables.rules, difficulty),
        (item, level, raised),
        dice,
    )
}

/// Lays a quest's reward, an item of type `item`, at `at` on `level` (`0x4AC940`, `0x45FC60`:
/// made before the hero), at rest on the ground there with no flight ([`Flight::laid`], #2872),
/// its values made at `made_at` of the item maker's key `quality` (`16 − key`, 0 for none) on
/// `difficulty`; the line of what it laid, none for a type the table does not hold.
pub(crate) fn lay_reward(
    commands: &mut Commands,
    (assets, tables, dice, difficulty): (&AssetServer, &Tables, &mut Dice, drops::Difficulty),
    (at, level): (Vec3, Level),
    (item, made_at, quality): (u32, u32, i64),
) -> Option<String> {
    let key = match u8::try_from(quality) {
        Ok(quality @ 1..=14) => 16 - quality,
        _ => 16,
    };
    let dropped = drops::thrown(
        (&tables.catalogue, &tables.templates),
        (tables.rules.sockets(), difficulty),
        (item, made_at, key, 1),
        &mut dice.0,
    )?;
    let line = listed(std::slice::from_ref(&dropped));
    let flight = Flight::laid([at.x, at.z]);
    lay(commands, (assets, tables), (flight, level, false), dropped);
    Some(line)
}

/// Why a creature drops nothing as it dies (`0x533BA8`; docs/re/items.md, "Who drops"), or `None`
/// when it drops: the hero dead, a player's companion (`+0x251` `1..=16`), not hostile to the
/// hero, side 7 (`+0x1F0 == 7`), or of the types 71 or 75.
fn kept(mind: &ai::Mind, follower: bool, hero: Option<&Hero>) -> Option<&'static str> {
    if hero.is_none() {
        Some("the hero is dead")
    } else if follower {
        Some("a player's companion")
    } else if !mind.hostile() {
        Some("not hostile to the hero")
    } else if drops::never_drops(mind.creature, mind.side, follower) {
        Some("of a type or side that drops nothing")
    } else {
        None
    }
}

/// The drops' `s` of the hero's kills: the record 55's value 1 at the level of the greed's effect
/// that holds on it, 0 without (`0x53464E`, `opensacred_rules::spells::treasure`).
fn treasure(
    effects: Option<&crate::effects::Effects>,
    arts: Option<&crate::arts::HeroArts>,
) -> u32 {
    let level = effects.and_then(|held| {
        held.timed()
            .iter()
            .find(|timed| timed.effect.id == opensacred_rules::spells::GREEDY)
            .map(|timed| u32::try_from(timed.effect.whole).unwrap_or(0))
    });
    let greed = arts.and_then(|arts| {
        let spells = arts.tables.spells.iter();
        spells
            .clone()
            .find(|spell| spell.id == opensacred_rules::spells::GREED)
    });
    match (level, greed) {
        (Some(level), Some(greed)) => opensacred_rules::spells::treasure(greed, level),
        _ => 0,
    }
}

/// The luck of a killer without items or sets (`0x564A60`).
const LUCK: f32 = 100.0;

/// The stored attributes of the hero of `combat`, by which its items' rare effects grow
/// (`0x568C40`, #3484); none without it.
pub(crate) fn attributes_of(combat: Option<&fight::Combat>) -> [f32; 6] {
    combat.map_or([0.0; 6], |combat| combat.0.attributes)
}

/// The luck of the hero of type `holder`, `holding` and `combat`, 100 plus its items' effect 840
/// raised by its sets in turn (`0x564A60`, `opensacred_rules::fight::items_luck`,
/// `set_bonuses::Stats::luck`, #1727), and whether its kills drop set 22's potions.
fn luck_of(
    holder: u32,
    holding: Option<&fight::Holding>,
    combat: Option<&fight::Combat>,
) -> (f32, bool) {
    holding.map_or((LUCK, false), |holding| {
        let luck =
            opensacred_rules::fight::items_luck(&holding.0.items, holder, attributes_of(combat));
        (holding.0.sets.luck(luck), holding.0.sets.potions())
    })
}

/// The alchemy of the hero of type `holder`, `holding` and `combat`, its items' effect 868, and
/// the balance's parameters of it in `rules` (#1802); none without the hero's items or the rules.
fn alchemy_of(
    holder: u32,
    (holding, combat): (Option<&fight::Holding>, Option<&fight::Combat>),
    rules: Option<&fight::Rules>,
) -> Option<(f32, [f32; 3])> {
    let (holding, rules) = (holding?, rules?);
    let value = opensacred_rules::fight::item_effect(
        &holding.0.items,
        holder,
        opensacred_rules::fight::ALCHEMY,
        attributes_of(combat),
        None,
    );
    Some((value, rules.rare(opensacred_rules::fight::ALCHEMY)))
}

/// The killer's values of a death's drops: its greed's `s`, its luck and set 22's potions, and
/// its alchemy.
type Killer = (u32, (f32, bool), Option<(f32, [f32; 3])>);

/// Whether a player made the kill that `dies` tells, and the killer's values of its drops, of
/// `heros` the hero's: the hero's own kill, or a non-player killer that counts as the local hero
/// (`dies.drop_as_hero`, `0x533BA8`: effect 14 `+0x1F4` bit `0x40000` or type 71 on side 7); else
/// the kill of the hero's follower, hired or summoned, which the original drops for (the hero's
/// list `+0x39C`, `0x4FC900`; seen, #2804) as no player's (no bonus of the survival counter or the
/// luck) and of the follower's values, no greed and no alchemy, the local hero's set 22 still
/// counted (`0x559CA9`); none where another creature killed it, which drops nothing (`0x533BA8`,
/// #630).
fn killer(dies: &Dies, heros: Killer) -> Option<(bool, Killer)> {
    if !dies.by_creature || dies.drop_as_hero {
        Some((true, heros))
    } else if dies.by_follower {
        let (_, (_, potions), _) = heros;
        Some((false, (0, (LUCK, potions), None)))
    } else {
        None
    }
}

/// A creature's death as its drops take it: its type, class, level, worth and rank, the hero,
/// the survival counter in whole minutes (`0x5345B6`, `Survival::minutes`), its greed's `s` and
/// its luck, on the game's difficulty.
fn death(
    entity: Entity,
    mind: &ai::Mind,
    health: &fight::Health,
    rank: fight::Rank,
    worth: &fight::Worth,
    hero: Hero,
    (minutes, (treasure, (luck, potions), alchemy), difficulty): (u32, Killer, drops::Difficulty),
) -> Death {
    Death {
        dead: Dead {
            id: entity.to_bits(),
            creature: mind.creature,
            class: mind.class,
            level: health.level,
            worth: worth.0[1],
            rank,
            is_player: false,
        },
        hero,
        kill: Kill {
            minutes: f32::from(u16::try_from(minutes).unwrap_or(u16::MAX)),
            treasure,
            luck,
            potions,
            alchemy,
            ..Kill::default()
        },
        difficulty,
        doll: false,
    }
}

/// The doll that the Medusa and the troll make where none is in the world (#2269).
const DOLL: u32 = 3140;

/// Throws the drops of a creature at `at`, on `level`: each its model, if it was converted, with
/// its texture, at the throw's height and turn (`Flight::treasure` for a boss treasure's two keyed
/// items, `Flight::thrown` for the rest).
fn throw(
    commands: &mut Commands,
    assets: &AssetServer,
    tables: &Tables,
    dice: &mut Rng,
    (at, level): (Vec3, Level),
    made: Vec<drops::Thrown>,
) {
    for thrown in made {
        let flight = if thrown.treasure {
            Flight::treasure(at.x, at.z, dice)
        } else {
            Flight::thrown(at.x, at.z, dice)
        };
        lay(
            commands,
            (assets, tables),
            (flight, level, false),
            thrown.dropped,
        );
    }
}

/// Throws what the hero `hero` standing at `at` on `level` drops by a call of the drop whose type
/// `item` is forced (`opensacred_rules::drops::forced`, `0x559BF0(T, 0, 0, 0)` on the hero) on
/// `difficulty`, as a quest's reward has it drop a set's piece (`0x4AC940`, #2886): from its
/// place as a creature's drop is thrown; the types it made.
pub(crate) fn hero_forced(
    commands: &mut Commands,
    (assets, tables, dice, difficulty): (&AssetServer, &Tables, &mut Dice, drops::Difficulty),
    (hero, at, level): (&Hero, Vec3, Level),
    item: u32,
) -> Vec<u32> {
    let death = Death {
        dead: Dead {
            id: 0,
            creature: hero.creature,
            class: 0,
            level: hero.level,
            worth: 0,
            rank: fight::Rank::Common,
            is_player: true,
        },
        hero: hero.clone(),
        kill: Kill::default(),
        difficulty,
        doll: false,
    };
    let made = drops::forced(
        &death,
        (&tables.rules, &tables.catalogue, &tables.templates),
        item,
        &mut drops::LastJewel::default(),
        &mut dice.0,
    );
    let types = made.iter().map(|dropped| dropped.item).collect();
    let made = made
        .into_iter()
        .map(|dropped| drops::Thrown {
            dropped,
            treasure: false,
        })
        .collect();
    throw(commands, assets, tables, &mut dice.0, (at, level), made);
    types
}

/// Throws off a skeleton warrior's head (`opensacred_rules::undead::HEAD`) from `at` on `level`,
/// the warrior of the level `grade` (`0x550580`, [`Flight::flung`]): a plain item of no level
/// (`sdk_OBJ_CREATE_NPOS`) whose damages the warrior's level rolls (`fight::Rules::head_damage`,
/// #2730), its worth, level and asked level by them, as its tooltip shows and a socket takes
/// them; none where the table does not hold the type.
pub(crate) fn fling_head(
    In((grade, at, level)): In<(u32, Vec3, Level)>,
    mut commands: Commands,
    (tables, rules): (Option<Res<Tables>>, Option<Res<crate::fight::Rules>>),
    mut dice: ResMut<Dice>,
    assets: Res<AssetServer>,
) {
    let Some(tables) = tables else {
        return;
    };
    let item = opensacred_rules::undead::HEAD;
    let Some(mut dropped) = drops::thrown(
        (&tables.catalogue, &tables.templates),
        (tables.rules.sockets(), drops::Difficulty::default()),
        (item, 0, PLAIN_KEY, 1),
        &mut dice.0,
    ) else {
        return;
    };
    // Its damages, before the flight's rolls (`0x55070A`…`0x550929`).
    if let Some(rules) = rules {
        let mut values = tables.own_values(&dropped);
        values.damage = rules.head_damage(grade, &mut dice.0);
        values.scale = tables.template_scale(item);
        dropped.values = Some(values);
    }
    let flight = Flight::flung(at.x, at.z, &mut dice.0);
    lay(
        &mut commands,
        (&assets, &tables),
        (flight, level, false),
        dropped,
    );
}

/// Throws down the weapon of the type `item` that a creature of level `level` held with its
/// `values`, from the point `at` of its model on `floor` (`npcs::disarm`, `0x4E9900`, #2298): a
/// plain item made at the creature's level, its values the creature's own where it had some, on
/// the disarmed weapon's flight ([`Flight::disarmed`]).
#[expect(
    clippy::type_complexity,
    reason = "a system run with its input, the item and the place"
)]
pub(crate) fn throw_disarmed(
    In(((item, level, values), (at, floor))): In<(
        (u32, u32, Option<fight::ItemValues>),
        (Vec3, Level),
    )>,
    mut commands: Commands,
    tables: Option<Res<Tables>>,
    mut dice: ResMut<Dice>,
    assets: Res<AssetServer>,
) -> Option<Entity> {
    let tables = tables?;
    let mut dropped = drops::thrown(
        (&tables.catalogue, &tables.templates),
        (tables.rules.sockets(), drops::Difficulty::default()),
        (item, level, PLAIN_KEY, 1),
        &mut dice.0,
    )?;
    if values.is_some() {
        dropped.values = values;
    }
    let flight = Flight::disarmed([at.x, at.z, at.y / up(1.0)], &mut dice.0);
    Some(lay(
        &mut commands,
        (&assets, &tables),
        (flight, floor, false),
        dropped,
    ))
}

/// Throws `dropped`, an item a creature wore, down from the point `at` on `floor`, as a disarmed
/// weapon flies (`0x4E9900`): a horse let go throwing its bridle down (`riding::own`, #2910).
pub(crate) fn throw_down(
    In((dropped, (at, floor))): In<(Dropped, (Vec3, Level))>,
    mut commands: Commands,
    tables: Option<Res<Tables>>,
    mut dice: ResMut<Dice>,
    assets: Res<AssetServer>,
) {
    let Some(tables) = tables else {
        return;
    };
    let flight = Flight::disarmed([at.x, at.z, at.y / up(1.0)], &mut dice.0);
    lay(
        &mut commands,
        (&assets, &tables),
        (flight, floor, false),
        dropped,
    );
}

/// Throws `dropped`, an item the hero gave a follower, down from the follower's place `at` on
/// `floor` as a put-back throws it (`0x5563D0`, [`Flight::put_back`]), marked as the hero's: where
/// it lands out of the hero's reach it is moved to the hero ([`fly`]).
pub(crate) fn throw_given(
    In((dropped, (at, floor))): In<(Dropped, (Vec3, Level))>,
    mut commands: Commands,
    tables: Option<Res<Tables>>,
    mut dice: ResMut<Dice>,
    assets: Res<AssetServer>,
) {
    let Some(tables) = tables else {
        return;
    };
    let flight = Flight::put_back(at.x, at.z, &mut dice.0);
    lay(
        &mut commands,
        (&assets, &tables),
        (flight, floor, true),
        dropped,
    );
}

/// An item lying that the hero took without room in its backpack (`pickup`, `0x5592B0`), which
/// jumps where it lies ([`jump`]).
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct Jump(pub(crate) Entity);

/// Starts the jump of each item that found no room ([`Jump`]): on its ground there on the hero's
/// level, raised 40 to 70, straight up and spinning ([`Flight::jumped`]), marked as the hero's
/// (`+0xB0` bit `0x8000000`), so that where it lands out of the hero's reach it is moved to the
/// hero ([`fly`]). It jumps once per pick-up clip rather than restarting repeatedly while the
/// clip plays (docs/decisions/items.md, "No-room item jumps once per pick-up clip").
fn jump(
    mut commands: Commands,
    mut jumps: MessageReader<Jump>,
    (heights, buildings, mut dice): (
        Option<Res<Heights>>,
        Option<Res<crate::buildings::Buildings>>,
        ResMut<Dice>,
    ),
    heroes: Query<&Body>,
    mut lying: Query<(&mut Lying, &Transform)>,
) {
    let level = heroes.iter().next().and_then(Body::level);
    for &Jump(item) in jumps.read() {
        let Ok((mut lying, transform)) = lying.get_mut(item) else {
            continue;
        };
        let at = transform.translation;
        let ground = heights
            .as_deref()
            .and_then(|heights| heights.standing(at.x, at.z, level))
            .unwrap_or(at.y)
            / up(1.0);
        let flight = Flight::jumped([at.x, at.z, ground], &mut dice.0);
        debug!(
            "drops: {} jumps from {:.0} over its ground",
            lying.dropped.item,
            flight.at[2] - ground
        );
        lying.resting = false;
        lying.level = level;
        let mut entity = commands.entity(item);
        entity.remove::<models::Sinks>().insert(Flying {
            flight,
            level,
            upright: drops::upright(lying.dropped.item),
            marked: true,
        });
        if let Some(heights) = heights.as_deref() {
            let layered = crate::buildings::Layered::at(heights, at.x, at.z, level);
            let visibility = buildings
                .as_deref()
                .map_or(Visibility::Inherited, |b| layered.visibility(b));
            entity.insert((layered, visibility));
        }
    }
}

/// Puts `dropped` into the world on its `flight` on `level`, marked as the hero's or not, its
/// model, if it was converted, with its texture.
fn lay(
    commands: &mut Commands,
    (assets, tables): (&AssetServer, &Tables),
    (flight, level, marked): (Flight, Level, bool),
    dropped: Dropped,
) -> Entity {
    let upright = drops::upright(dropped.item);
    let transform =
        Transform::from_translation(world(flight.at)).with_scale(Vec3::splat(iso::MODEL_SCALE));
    let lying = Lying {
        dropped,
        resting: false,
        level,
    };
    let entity = put(commands, (assets, tables), transform, lying);
    commands.entity(entity).insert(Flying {
        flight,
        level,
        upright,
        marked,
    });
    entity
}

/// Puts the drop `lying` into the world at `transform`, its model, if it was converted, with its
/// texture. An item, of a `Weapon.pak` record, is drawn under the surface of a liquid cell
/// (`0x434070`, [`models::Sinks`]) once it rests: the flight (`0x44DED0`) sets the object's
/// `+0x14` bit `0x100000`, which keeps it out of the liquid cells' objects (`0x62AE90`, #3065).
fn put(
    commands: &mut Commands,
    (assets, tables): (&AssetServer, &Tables),
    transform: Transform,
    lying: Lying,
) -> Entity {
    let item = lying.dropped.item;
    let resting = lying.resting;
    let at = transform.translation;
    let level = lying.level;
    let mut entity = commands.spawn((
        transform,
        lying,
        Visibility::default(),
        DespawnOnExit(AppState::InGame),
    ));
    // A derived type shows its root's model and texture, the items table's entry it holds
    // (#596).
    let slot = tables.catalogue.slot(item).unwrap_or(item);
    if let Some((model, texture)) = tables.looks.get(&slot) {
        entity.insert((models::scene(assets, model), models::Ordered::default()));
        if resting {
            entity.insert(models::Sinks);
        }
        if let Some(texture) = texture {
            entity.insert(Retexture::load(assets, texture));
        }
    }
    let id = entity.id();
    // Tracks the building floor it lies on (`0x62AE90`, `0x5FBA40`; docs/re/drawing.md,
    // "Buildings: masks and layers") so closed roofs hide items on upper floors.
    commands.queue(move |world: &mut World| {
        let Some(heights) = world.get_resource::<Heights>() else {
            return;
        };
        let layered = crate::buildings::Layered::at(heights, at.x, at.z, level);
        let visibility = world
            .get_resource::<crate::buildings::Buildings>()
            .map_or(Visibility::Inherited, |buildings| {
                layered.visibility(buildings)
            });
        if let Ok(mut entity) = world.get_entity_mut(id) {
            entity.insert((layered, visibility));
        }
    });
    id
}

/// A drop as a save keeps it (#1959; the original's object manager keeps the items lying,
/// `0x602300`): what it is, where it is and how it is turned, and, flying still, its flight, its
/// floor and whether it is the hero's marked item.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Laid {
    dropped: Dropped,
    at: Vec3,
    turn: Quat,
    flight: Option<(Flight, u8, bool)>,
    /// The `Use:` function that it keeps from the pack (`pickup::KeptUse`, #3099).
    kept_use: Option<String>,
}

/// The drops as a save keeps them ([`Laid`]), but the scripts' items, which their placements lay
/// again (`npcs::QuestItem`, `npcs::ScriptItem`).
pub fn laid(world: &mut World) -> Vec<Laid> {
    let mut drops = world.query_filtered::<(
        Entity,
        &Transform,
        &Lying,
        Option<&Flying>,
        Option<&crate::pickup::KeptUse>,
    ), (Without<npcs::QuestItem>, Without<npcs::ScriptItem>)>();
    let entities: Vec<Entity> = drops.iter(world).map(|(entity, ..)| entity).collect();
    // Each named by its place in the list, by which a save's orders refer to it (#3763).
    for (index, &entity) in entities.iter().enumerate() {
        if let Ok(index) = u32::try_from(index) {
            world
                .entity_mut(entity)
                .insert(crate::names::Named(crate::names::Id::Drop(index)));
        }
    }
    let world = &*world;
    let heights = world.get_resource::<Heights>();
    drops
        .iter(world)
        .map(|(_, transform, lying, flying, kept)| Laid {
            kept_use: kept.map(|kept| kept.0.clone()),
            dropped: lying.dropped.clone(),
            at: transform.translation,
            turn: transform.rotation,
            flight: flying.map(|flying| {
                let floor = heights.and_then(|heights| heights.floor(flying.level));
                (
                    flying.flight,
                    floor.map_or(0, |(_, floor)| floor),
                    flying.marked,
                )
            }),
        })
        .collect()
}

/// A loaded save's drops, which [`lay_again`] lays once the tables are read.
#[derive(Resource)]
pub struct Again(pub Vec<Laid>);

/// Lays a loaded save's drops again (#1959): each where it lay, turned as it was, its model as a
/// drop's ([`put`]); one that flew flies on from where it was, on its floor's level.
fn lay_again(
    mut commands: Commands,
    again: Option<Res<Again>>,
    tables: Option<Res<Tables>>,
    heights: Option<Res<Heights>>,
    assets: Res<AssetServer>,
) {
    let (Some(again), Some(tables)) = (again, tables) else {
        return;
    };
    commands.remove_resource::<Again>();
    let mut skipped = 0usize;
    for (index, laid) in again.0.iter().enumerate() {
        // Older saves may still contain non-working runes dropped by the converter
        // (docs/decisions/items.md, "Non-working runes removed").
        if !tables.catalogue().is_empty() && tables.catalogue().slot(laid.dropped.item).is_none() {
            warn!(
                "drops: skipping saved drop of unknown item {}",
                laid.dropped.item
            );
            skipped += 1;
            continue;
        }
        let transform = Transform::from_translation(laid.at)
            .with_rotation(laid.turn)
            .with_scale(Vec3::splat(iso::MODEL_SCALE));
        let level = match laid.flight {
            Some((_, floor, _)) => heights
                .as_deref()
                .and_then(|heights| level_on(heights, laid.at, floor)),
            None => heights
                .as_deref()
                .and_then(|heights| resting_level(heights, laid.at)),
        };
        let lying = Lying {
            dropped: laid.dropped.clone(),
            resting: laid.flight.is_none(),
            level,
        };
        let entity = put(&mut commands, (&assets, &tables), transform, lying);
        // Its name in the save's list, by which the save's orders find it (#3763).
        if let Ok(index) = u32::try_from(index) {
            commands
                .entity(entity)
                .insert(crate::names::Named(crate::names::Id::Drop(index)));
        }
        if let Some(function) = &laid.kept_use {
            commands
                .entity(entity)
                .insert(crate::pickup::KeptUse(function.clone()));
        }
        if let Some((flight, _, marked)) = laid.flight {
            commands.entity(entity).insert(Flying {
                flight,
                level,
                upright: drops::upright(laid.dropped.item),
                marked,
            });
        }
    }
    info!(
        "drops: the save's {} drops laid again",
        again.0.len() - skipped
    );
}

/// The level of the floor `floor` at `at`: the ground's for 0, else the floor of the building that
/// holds its cell, as the hero lands on one (`hero`).
fn level_on(heights: &Heights, at: Vec3, floor: u8) -> Level {
    if floor == 0 {
        return None;
    }
    let cell = crate::paths::cell_of(at.x, at.z);
    heights.on_floor(cell, usize::from(floor))
}

/// Recovers a resting drop's layer from its saved height `at.y` when it lies on a building cell:
/// picks the building floor (or ground) whose standing height is closest to `at.y`.
fn resting_level(heights: &Heights, at: Vec3) -> Level {
    let cell = crate::paths::cell_of(at.x, at.z);
    let building = heights.building_at(cell)?;
    let floors = heights.floor_count(building);
    std::iter::once(None)
        .chain((1..=floors).filter_map(|floor| heights.floor_level(building, floor).map(Some)))
        .filter_map(|level| {
            let standing = heights.standing(at.x, at.z, level)?;
            Some((level, (standing - at.y).abs()))
        })
        .min_by(|(_, a), (_, b)| a.total_cmp(b))
        .and_then(|(level, _)| level)
}

/// Drops `dropped` off the cursor at the centre of the cell `cell` on `level`
/// (`cEngine::dropItem`, `0x611620`; docs/re/items.md, "On the ground"): it rises from 60 over
/// the ground (`ground + 60`) on [`Flight::dropped`].
pub(crate) fn drop_at(
    commands: &mut Commands,
    (assets, tables, heights, dice): (&AssetServer, &Tables, Option<&Heights>, &mut Dice),
    (cell, level): ((i32, i32), Level),
    dropped: Dropped,
) -> Entity {
    let at = crate::paths::centre(cell);
    let ground = heights
        .and_then(|heights| heights.standing(at.x, at.y, level))
        .unwrap_or(0.0)
        / up(1.0);
    let flight = Flight::dropped([at.x, at.y, ground], &mut dice.0);
    lay(commands, (assets, tables), (flight, level, false), dropped)
}

/// The line of the log of a creature's drops, a made item's sockets' kinds with it.
fn listed<'a>(made: impl IntoIterator<Item = &'a Dropped>) -> String {
    made.into_iter()
        .map(|d| match d.kind {
            Kind::Gold => format!("gold {} x{}", d.item, d.amount),
            kind => {
                let quality = d.values.map_or(String::new(), |values| {
                    format!(" quality {}", values.quality)
                });
                let line = format!(
                    "{kind:?} {} level {} key {}{quality}",
                    d.item, d.level, d.key
                );
                let sockets: Vec<String> = d
                    .values
                    .iter()
                    .flat_map(|values| values.sockets)
                    .filter(|&socket| socket != 0)
                    .map(|socket| socket.to_string())
                    .collect();
                if sockets.is_empty() {
                    line.to_lowercase()
                } else {
                    format!("{line} sockets {}", sockets.join(" ")).to_lowercase()
                }
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Makes the drops of each NPC that dies (`0x533BA8`, the AI's state 9), before its dying clip:
/// a hostile creature killed by the living hero or its follower drops ([`killer`]), one that
/// another creature killed nothing.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "an observer takes its resources and queries as arguments, its queries with their filters"
)]
fn dies(
    died: On<Add<Dies>>,
    mut commands: Commands,
    tables: Option<Res<Tables>>,
    mut dice: ResMut<Dice>,
    mut last: ResMut<LastJewel>,
    (played, difficulty, rules): (
        Res<Survival>,
        Option<Res<crate::game::Difficulty>>,
        Option<Res<fight::Rules>>,
    ),
    experience: Res<fight::Experience>,
    assets: Res<AssetServer>,
    creatures: Query<(
        &ai::Mind,
        &fight::Health,
        &fight::Ranked,
        &fight::Worth,
        &Transform,
        Option<&crowd::InTheWay>,
        &Dies,
        Option<&crate::spells::StandsIn>,
        Has<crate::followers::Follower>,
    )>,
    heroes: Query<
        (
            &fight::Base,
            &fight::Health,
            Option<&crate::effects::Effects>,
            (Option<&fight::Holding>, Option<&fight::Combat>),
        ),
        (With<Body>, Without<Dies>),
    >,
    hero_arts: Option<Res<crate::arts::HeroArts>>,
    scripted: Option<Res<crate::scripts::ScriptState>>,
    (pack, chest, sets, mut sounds, lying): (
        Res<crate::pickup::Pack>,
        Option<Res<crate::town_stash::Chest>>,
        Option<Res<crate::sets::WeaponSets>>,
        MessageWriter<crate::sfx::Play>,
        Query<&Lying>,
    ),
) {
    let Ok((mind, health, rank, worth, transform, way, dies, stands_in, follower)) =
        creatures.get(died.entity)
    else {
        return;
    };
    // A changeling's animal drops by its own type's worth, not by its creature's that its kill
    // earns (`0x43AD80` at `0x559FAE`, #4057).
    let worth = stands_in
        .and_then(|stands_in| stands_in.own.as_ref())
        .unwrap_or(worth);
    let Some(tables) = tables else {
        return;
    };
    // An undead that rises again drops nothing at this death (`0x533C7F`, #1199).
    if dies.rises {
        debug!("drops: {} drops nothing: it rises again", died.entity);
        return;
    }
    // Nor does a sudden death, which calls no drop (`0x52F3C3`, #4044).
    if dies.sudden {
        debug!("drops: {} drops nothing: it died suddenly", died.entity);
        return;
    }
    let hero = heroes
        .iter()
        .next()
        .and_then(|(base, health, _, (holding, _))| {
            hero_of(base, health, experience.level, holding)
        });
    if let Some(why) = kept(mind, follower, hero.as_ref()) {
        debug!("drops: {} drops nothing: {why}", died.entity);
        return;
    }
    // `DropAll` (`0x533BA8`, `0x4E9900`): runs after the companion/hostility/side/spider/rising
    // guards and before the killer check, throwing up to three held or worn items.
    if tables.rules.drop_all(&mut dice.0) {
        let entity = died.entity;
        commands.queue(move |world: &mut World| {
            for _ in 0..3 {
                crate::npcs::disarm(world, entity);
            }
        });
    }
    let treasure = heroes.iter().next().map_or(0, |(_, _, effects, _)| {
        treasure(effects, hero_arts.as_deref())
    });
    let luck = heroes
        .iter()
        .next()
        .map_or((LUCK, false), |(base, _, _, (holding, combat))| {
            luck_of(base.id, holding, combat)
        });
    let alchemy = heroes
        .iter()
        .next()
        .and_then(|(base, _, _, held)| alchemy_of(base.id, held, rules.as_deref()));
    let Some((by_player, killer)) = killer(dies, (treasure, luck, alchemy)) else {
        debug!("drops: {} drops nothing: a creature killed it", died.entity);
        return;
    };
    let Some(mut hero) = hero else {
        return;
    };
    carrying(
        &mut hero,
        (&pack, chest.as_deref(), sets.as_deref()),
        hero_arts.as_deref(),
        &tables,
    );
    let mut death = death(
        died.entity,
        mind,
        health,
        rank.0,
        worth,
        hero,
        (
            played.minutes(),
            killer,
            difficulty.map_or_else(Default::default, |difficulty| difficulty.0),
        ),
    );
    death.kill.by_player = by_player;
    death.kill.killer = if by_player { None } else { dies.killed_by };
    // A doll lying in the world or carried keeps the Medusa and the troll from making another
    // (#2269; **hypothesis** that the object manager's scan counts the carried ones).
    death.doll = lying.iter().any(|lying| lying.dropped.item == DOLL)
        || pack.items.iter().any(|(_, dropped)| dropped.item == DOLL);
    // The scripts' drops of its type (`SetDrop`, #930).
    let scripted: Vec<(u32, u32)> = scripted
        .map(|scripted| scripted.drops().of(mind.creature).collect())
        .unwrap_or_default();
    let (made, random_runes) = drops::drops_with_random_runes(
        &death,
        (&tables.rules, &tables.catalogue, &tables.templates),
        &scripted,
        &mut last.0,
        &mut dice.0,
    );
    if made.is_empty() {
        debug!(
            "drops: {} of type {} and level {} drops nothing",
            died.entity, mind.creature, health.level
        );
    } else {
        info!(
            "drops: {} of type {} and level {} drops {}",
            died.entity,
            mind.creature,
            health.level,
            listed(made.iter().map(|thrown| &thrown.dropped))
        );
    }
    // Only randomly rolled runes sound `DROPRUNE` (`0x559BF0` at `0x55A4BD`; #1167), never forced
    // `SetDrop` runes.
    for _ in 0..random_runes {
        sounds.write(crate::sfx::Play {
            sound: crate::sfx::Of::Id(DROP_RUNE),
            at: Some(died.entity),
            rate: (0.5, crate::sfx::Roll::None),
        });
    }
    let level = way.and_then(|way| way.level);
    throw(
        &mut commands,
        &assets,
        &tables,
        &mut dice.0,
        (transform.translation, level),
        made,
    );
}

/// A gold pile that a hit makes its defender drop by the attacker's effect 856
/// (`opensacred_rules::fight::gold_pile`, #1779): the creature struck, the pile's type, and the
/// most its amount may be.
#[derive(Message, Clone, Copy, Debug)]
pub struct PileFromHit {
    pub creature: Entity,
    pub item: u32,
    pub most: u32,
}

/// Throws each pile of [`PileFromHit`] at its creature (`0x559BF0` of a forced type): its amount
/// the gold drop's at the creature's level (`Rules::gold`), held at the hit's most.
fn piles_from_hits(
    mut commands: Commands,
    mut piles: MessageReader<PileFromHit>,
    creatures: Query<(&Transform, &fight::Health, Option<&crowd::InTheWay>)>,
    (assets, tables, mut dice): (Res<AssetServer>, Option<Res<Tables>>, ResMut<Dice>),
) {
    let Some(tables) = tables else {
        piles.clear();
        return;
    };
    for pile in piles.read() {
        let Ok((transform, health, way)) = creatures.get(pile.creature) else {
            continue;
        };
        let amount = tables.rules.gold(health.level, &mut dice.0).min(pile.most);
        let dropped = Dropped {
            item: pile.item,
            ..drops::gold_pile(amount)
        };
        debug!(
            "drops: a hit makes {} drop {} of {amount} gold",
            pile.creature, pile.item
        );
        throw(
            &mut commands,
            &assets,
            &tables,
            &mut dice.0,
            (transform.translation, way.and_then(|way| way.level)),
            vec![drops::Thrown {
                dropped,
                treasure: false,
            }],
        );
    }
}

/// Flies each drop a frame on by the world's time, on the screen or off it (`0x44DFE0`;
/// docs/decisions/items.md, "Drops fly by the world's time", "A drop's flight out of the loaded
/// sectors"): it rises and falls about where it
/// was thrown, its velocity along the ground turning back at every frame as the original's
/// (#478), and lies at the height a creature stands at there; the gold piles and the runes stay
/// upright. The hero's marked item that lands out of its reach ([`out_of_reach`]) is moved to the
/// hero's point (`0x44F4D0`: `0x5FC8B0`, then `0x5FCCB0` with the hero's place), so that the hero
/// can pick it up; the original's network game leaves it where another player within 2,000 on its
/// level reaches it.
pub(crate) fn fly(
    mut commands: Commands,
    time: Res<Time>,
    (heights, buildings): (
        Option<Res<Heights>>,
        Option<Res<crate::buildings::Buildings>>,
    ),
    (crowd, passes): (Option<Res<crowd::Crowd>>, crate::hero::HeroPasses),
    heroes: Query<(Entity, &Transform, &Body), Without<Flying>>,
    mut flying: Query<(Entity, &mut Flying, &mut Lying, &mut Transform)>,
) {
    let Some(heights) = heights else {
        return;
    };
    let dt = time.delta_secs();
    for (entity, mut flying, mut lying, mut transform) in &mut flying {
        let level = flying.level;
        let ground = |x: f32, y: f32| {
            heights
                .standing(x, y, level)
                .map_or(0.0, |height| height / up(1.0))
        };
        flying.flight.step(dt, ground, |x, y| {
            heights.walkable_on(crate::paths::cell_of(x, y), level)
        });
        transform.translation = world(flying.flight.at);
        transform.rotation = if flying.upright {
            Quat::IDENTITY
        } else {
            turn(flying.flight.angles)
        };
        if flying.flight.resting {
            lying.resting = true;
            lying.level = level;
            if flying.marked
                && let Some((the_hero, hero, body)) = heroes.iter().next()
                && {
                    let pass = passes.of(the_hero);
                    let hero_level = body.level();
                    // Terrain/triggers alone on the item's cell on its own layer (`0x4EBCA0`,
                    // `+0x2C`); creatures on the line stop it per the hero's step rules
                    // (`0x44F6C6`).
                    out_of_reach(
                        hero.translation.xz(),
                        transform.translation.xz(),
                        |cell| pass.open(&heights, cell, level),
                        |cell| {
                            heights
                                .straight_level(cell, hero_level)
                                .is_some_and(|at| pass.passes(&heights, crowd.as_deref(), cell, at))
                        },
                    )
                }
            {
                let at = transform.translation;
                debug!(
                    "drops: {} lands at {:.0},{:.0} out of the hero's reach and is moved to it",
                    lying.dropped.item, at.x, at.z
                );
                transform.translation = hero.translation;
                lying.level = body.level();
            }
            let at = transform.translation;
            debug!(
                "drops: {} lies at {:.0},{:.0},{:.0}",
                lying.dropped.item, at.x, at.y, at.z
            );
            // At rest, it sinks under a liquid's surface ([`put`], #3065), and carries the
            // building layer of its landing cell (`0x5FCCB0`, `0x62AE90`).
            let layered = crate::buildings::Layered::at(&heights, at.x, at.z, lying.level);
            let visibility = buildings
                .as_deref()
                .map_or(Visibility::Inherited, |b| layered.visibility(b));
            commands
                .entity(entity)
                .remove::<Flying>()
                .insert((models::Sinks, layered, visibility));
        }
    }
}

/// Whether an item at `item` lies out of the reach of the hero at `hero` (`0x44F4D0`): on a cell
/// that the hero may not stand on (`stands`, `0x4EBCA0`, ignoring creatures on the item's cell),
/// or with no straight line of passable cells to it from the hero (`passes`, `0x4FCC80`).
fn out_of_reach(
    hero: Vec2,
    item: Vec2,
    stands: impl Fn(crate::paths::Cell) -> bool,
    passes: impl Fn(crate::paths::Cell) -> bool,
) -> bool {
    !stands(crate::paths::cell_of(item.x, item.y)) || !crate::paths::straight(hero, item, passes)
}

/// Counts the survival counter's time while the hero stands in its fight stance: while the last
/// look found a hostile within the fight's reach, 350, 1,000 with a ranged weapon (the original's
/// `+0x200` bit `0x8000`, `0x547070`, which `0x424A60` counts; `crowd::Nearest`), on the game's
/// time, which a pause stands.
fn survive(
    time: Res<Time>,
    nearest: Res<crate::crowd::Nearest>,
    heroes: Query<Option<&crate::fight::Holding>, (With<crate::hero::Body>, Without<Dies>)>,
    mut survival: ResMut<Survival>,
) {
    let Some(holding) = heroes.iter().next() else {
        return;
    };
    let ranged = holding.is_some_and(|holding| holding.0.ranged);
    if nearest.found && nearest.distance < opensacred_rules::fight::in_fight_within(ranged) {
        survival.0 = (survival.0 + time.delta_secs_f64()).min(SURVIVAL_CAP);
    }
}

/// Clears the survival counter and counts the hero's resurrection as the hero falls dead
/// (`0x4246D0`, at the death of a player's hero, `0x5335F1`).
fn clear(
    fallen: Query<(), Added<crate::hero::Fallen>>,
    mut survival: ResMut<Survival>,
    mut tally: Option<ResMut<crate::statistics::Tally>>,
) {
    if !fallen.is_empty() {
        survival.0 = 0.0;
        if let Some(tally) = tally.as_deref_mut() {
            tally.rose();
        }
    }
}

/// Starts reading the tables.
fn begin(mut commands: Commands, data: Option<Res<Data>>) {
    let Some(data) = data else {
        return;
    };
    let shared = data.0.clone();
    let task = AsyncComputeTaskPool::get().spawn(async move { Tables::read(&shared) });
    commands.insert_resource(Reading(task));
}

/// Takes the tables once they are read; without them nothing drops.
fn read(mut commands: Commands, reading: Option<ResMut<Reading>>) {
    let Some(mut reading) = reading else {
        return;
    };
    let Some(result) = check_ready(&mut reading.0) else {
        return;
    };
    commands.remove_resource::<Reading>();
    match result {
        Ok(tables) => {
            info!(
                "drops: {} weapons, {} rings and {} amulets to drop",
                tables.catalogue.list(5).len(),
                tables.catalogue.list(8).len(),
                tables.catalogue.list(20).len()
            );
            commands.insert_resource(tables);
        }
        Err(e) => warn!("drops: nothing drops: {e:#}"),
    }
}

/// The drops nearest the hero, at most `n`: what each is, its item, its amount, how far it is,
/// and whether it rests (`state`).
pub fn nearest(
    hero: Vec3,
    drops: impl Iterator<Item = (Vec3, Lying)>,
    n: usize,
) -> Vec<(String, u32, u32, f32, bool)> {
    let mut found: Vec<_> = drops
        .map(|(at, lying)| {
            let d = lying.dropped;
            let kind = format!("{:?}", d.kind).to_lowercase();
            (
                kind,
                d.item,
                d.amount,
                (at - hero).xz().length(),
                lying.resting,
            )
        })
        .collect();
    found.sort_by(|a, b| a.3.total_cmp(&b.3));
    found.truncate(n);
    found
}

/// An item that the command `item` throws (#525).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Throw {
    /// Its type, an `items.pak` slot.
    pub item: u32,
    /// The point it is thrown from, on a level.
    pub at: (Vec3, Level),
    /// The level the item maker makes it at, the hero's by default; the pass's quality key; the
    /// pieces of gold, a pile's by its level by default.
    pub level: Option<u32>,
    pub key: u8,
    pub amount: Option<u32>,
    /// As its type's record holds it, made by no item maker (a script's item, #2743).
    pub plain: bool,
}

/// Throws the item of `throw` as a death's drop is thrown (the command `item`, #525); a line of
/// what it threw.
pub fn throw_item(
    In(request): In<Throw>,
    mut commands: Commands,
    tables: Option<Res<Tables>>,
    mut dice: ResMut<Dice>,
    (experience, difficulty): (Res<fight::Experience>, Option<Res<crate::game::Difficulty>>),
    assets: Res<AssetServer>,
) -> Result<String, String> {
    let tables = tables.ok_or("the drops' tables are not read yet")?;
    let level = request.level.unwrap_or(experience.level);
    let amount = match request.amount {
        Some(amount) => amount,
        None => tables.rules.gold(level, &mut dice.0),
    };
    let dropped = if request.plain {
        tables.plain(request.item)
    } else {
        drops::thrown(
            (&tables.catalogue, &tables.templates),
            (
                tables.rules.sockets(),
                difficulty.map(|d| d.0).unwrap_or_default(),
            ),
            (request.item, level, request.key, amount),
            &mut dice.0,
        )
    }
    .ok_or_else(|| format!("item {} is not in the items' table", request.item))?;
    let line = format!("thrown: {}", listed(std::slice::from_ref(&dropped)));
    throw(
        &mut commands,
        &assets,
        &tables,
        &mut dice.0,
        request.at,
        vec![drops::Thrown {
            dropped,
            treasure: false,
        }],
    );
    Ok(line)
}

/// Builds an item of `item` for commands (`pack give`, `socket`, `use`): plain from the tables
/// when `plain` is true, else rolled through `opensacred_rules::drops::thrown` at `level` (the
/// hero's level by default) and quality pass `key`.
pub(crate) fn make_item(
    world: &mut World,
    item: u32,
    level: Option<u32>,
    key: u8,
    plain: bool,
) -> Result<Dropped, String> {
    let hero_level = world
        .get_resource::<fight::Experience>()
        .map_or(1, |experience| experience.level);
    let difficulty = world
        .get_resource::<crate::game::Difficulty>()
        .map(|d| d.0)
        .unwrap_or_default();
    let level = level.unwrap_or(hero_level);
    let mut state =
        bevy::ecs::system::SystemState::<(Option<Res<Tables>>, Option<ResMut<Dice>>)>::new(world);
    let (tables, mut dice) = state
        .get_mut(world)
        .map_err(|error| format!("item tables: {error}"))?;
    let tables = tables.ok_or("the drops' tables are not read yet")?;
    if plain {
        return tables
            .plain(item)
            .ok_or_else(|| format!("item {item} is not in the items' table"));
    }
    let mut fallback = crate::seed::dice(1);
    let rng = match dice.as_deref_mut() {
        Some(dice) => &mut dice.0,
        None => &mut fallback,
    };
    let amount = tables.rules.gold(level, rng);
    drops::thrown(
        (&tables.catalogue, &tables.templates),
        (tables.rules.sockets(), difficulty),
        (item, level, key, amount),
        rng,
    )
    .ok_or_else(|| format!("item {item} is not in the items' table"))
}

/// Makes the hostile creature nearest the hero drop `times` times as if the hero killed it,
/// leaving it alive (the command `drop`); a line of what dropped.
pub fn drop_nearest(world: &mut World, times: u32) -> Result<String, String> {
    world
        .run_system_cached_with(make_nearest, times)
        .map_err(|e| e.to_string())?
}

#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, its queries with their filters"
)]
fn make_nearest(
    times: In<u32>,
    mut commands: Commands,
    tables: Option<Res<Tables>>,
    mut dice: ResMut<Dice>,
    mut last: ResMut<LastJewel>,
    (played, difficulty): (Res<Survival>, Option<Res<crate::game::Difficulty>>),
    experience: Res<fight::Experience>,
    assets: Res<AssetServer>,
    creatures: Query<
        (
            Entity,
            &ai::Mind,
            &fight::Health,
            &fight::Ranked,
            &fight::Worth,
            &Transform,
            Option<&crowd::InTheWay>,
            Has<crate::followers::Follower>,
        ),
        Without<Dies>,
    >,
    heroes: Query<
        (
            &fight::Base,
            &fight::Health,
            &Transform,
            (Option<&fight::Holding>, Option<&fight::Combat>),
        ),
        (With<Body>, Without<Dies>),
    >,
) -> Result<String, String> {
    let tables = tables.ok_or("the drops' tables are not read")?;
    let (base, hero_health, at, (holding, combat)) = heroes.iter().next().ok_or("no hero")?;
    let hero = hero_of(base, hero_health, experience.level, holding);
    let (entity, mind, health, rank, worth, transform, way, follower) = creatures
        .iter()
        .filter(|(_, mind, ..)| mind.hostile())
        .min_by(|a, b| {
            let d = |t: &Transform| (t.translation - at.translation).length_squared();
            d(a.5).total_cmp(&d(b.5))
        })
        .ok_or("no hostile creature")?;
    if let Some(why) = kept(mind, follower, hero.as_ref()) {
        return Ok(format!("creature {} drops nothing: {why}", mind.creature));
    }
    let hero = hero.ok_or("the hero is dead")?;
    let difficulty = difficulty.map_or_else(Default::default, |difficulty| difficulty.0);
    let hero_id = hero.creature;
    let death = death(
        entity,
        mind,
        health,
        rank.0,
        worth,
        hero,
        (
            played.minutes(),
            (0, luck_of(hero_id, holding, combat), None),
            difficulty,
        ),
    );
    let mut made = Vec::new();
    for _ in 0..times.0 {
        made.extend(
            drops::drops_with_random_runes(
                &death,
                (&tables.rules, &tables.catalogue, &tables.templates),
                &[],
                &mut last.0,
                &mut dice.0,
            )
            .0,
        );
    }
    let line = format!(
        "creature {} of level {} drops {} in {} deaths{}{}",
        mind.creature,
        health.level,
        made.len(),
        times.0,
        if made.is_empty() { "" } else { ": " },
        listed(made.iter().map(|thrown| &thrown.dropped))
    );
    let level = way.and_then(|way| way.level);
    throw(
        &mut commands,
        &assets,
        &tables,
        &mut dice.0,
        (transform.translation, level),
        made,
    );
    Ok(line)
}

/// The drops.
pub struct DropsPlugin;

impl Plugin for DropsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Dice(crate::seed::dice(415)))
            .init_resource::<LastJewel>()
            .init_resource::<Survival>()
            .add_message::<PileFromHit>()
            .add_message::<Jump>()
            .add_observer(dies)
            .add_systems(Startup, begin)
            .add_systems(Update, read.in_set(crate::fixed_step::Builds))
            .hold_steps("the drops' tables reading", resource_exists::<Reading>)
            .add_systems(
                Update,
                lay_again
                    .run_if(in_state(AppState::InGame))
                    .run_if(resource_exists::<Again>),
            )
            .add_systems(
                OnEnter(AppState::InGame),
                |mut survival: ResMut<Survival>| survival.0 = 0.0,
            )
            .add_systems(OnExit(AppState::InGame), |mut last: ResMut<LastJewel>| {
                *last = LastJewel::default()
            })
            .add_systems(
                Update,
                (survive, clear, jump, fly, piles_from_hits)
                    .chain()
                    .after(Step::Npcs)
                    .in_set(Playing)
                    .in_set(Unpaused),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saves_drops_are_named_by_their_places_in_its_list() {
        let mut app = App::new();
        app.add_plugins(crate::names::NamesPlugin);
        let world = app.world_mut();
        let lying = |amount| Lying {
            dropped: drops::gold_pile(amount),
            resting: true,
            level: None,
        };
        world.spawn((Transform::default(), lying(5)));
        world.spawn((Transform::default(), lying(9)));
        let laid = laid(world);
        assert_eq!(laid.len(), 2);
        let mut named = world.query::<(&crate::names::Named, &Lying)>();
        for (crate::names::Named(id), lying) in named.iter(world) {
            let crate::names::Id::Drop(index) = *id else {
                panic!("{id:?}");
            };
            assert_eq!(laid[usize::try_from(index).unwrap()].dropped, lying.dropped);
        }
    }

    #[test]
    fn the_survival_counter_counts_the_fight_stance_and_a_fall_clears_it() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(Time::<()>::default());
        world.insert_resource(crate::crowd::Nearest::default());
        world.insert_resource(Survival::default());
        let hero = world.spawn(crate::hero::Body::standing()).id();
        let step = |world: &mut World, seconds: f32| {
            world
                .resource_mut::<Time>()
                .advance_by(std::time::Duration::from_secs_f32(seconds));
            world.run_system_once(survive).unwrap();
            world.run_system_once(clear).unwrap();
        };
        // No hostile near: nothing counts.
        step(&mut world, 2.0);
        assert_eq!(world.resource::<Survival>().seconds(), 0.0);
        // A hostile within 350: its stance counts; beyond, with a melee weapon, nothing.
        {
            let mut nearest = world.resource_mut::<crate::crowd::Nearest>();
            nearest.found = true;
            nearest.distance = 300.0;
        }
        step(&mut world, 2.0);
        assert!((world.resource::<Survival>().seconds() - 2.0).abs() < 1e-4);
        world.resource_mut::<crate::crowd::Nearest>().distance = 500.0;
        step(&mut world, 2.0);
        assert!((world.resource::<Survival>().seconds() - 2.0).abs() < 1e-4);
        // The hero's fall clears it.
        world.entity_mut(hero).insert(crate::hero::Fallen::now());
        step(&mut world, 0.5);
        assert_eq!(world.resource::<Survival>().seconds(), 0.0);
    }

    #[test]
    fn hero_death_clears_survival_and_increments_tally_rises_once_before_respawn() {
        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .init_resource::<crate::hero::GameSpeed>()
            .init_resource::<crate::statistics::Tally>()
            .insert_resource(Survival::of(34.0))
            .insert_resource(crate::hero::Hero::new(
                String::new(),
                Default::default(),
                Vec3::ZERO,
            ));
        let player = app
            .world_mut()
            .spawn((AnimationPlayer::default(), AnimationTransitions::new()))
            .id();
        app.insert_resource(crate::hero::Clips::played_by(player));
        let hero = app
            .world_mut()
            .spawn((
                Transform::default(),
                crate::hero::Body::standing(),
                Dies::unkilled(),
            ))
            .id();
        app.add_systems(Update, (crate::hero::fall, clear).chain());

        // Death entry inserts `Fallen`; `clear` zeroes `Survival` and counts the rise at once.
        app.update();
        assert!(app.world().get::<crate::hero::Fallen>(hero).is_some());
        assert_eq!(app.world().resource::<Survival>().seconds(), 0.0);
        assert_eq!(app.world().resource::<crate::statistics::Tally>().rises, 1);

        // While lying dead (`lain < LIES`), `rises` stays 1.
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(2));
        app.update();
        assert!(app.world().get::<crate::hero::Fallen>(hero).is_some());
        assert_eq!(app.world().resource::<crate::statistics::Tally>().rises, 1);

        // Rising after `LIES` removes `Fallen` without incrementing `rises` a second time.
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(4));
        app.update();
        assert!(app.world().get::<crate::hero::Fallen>(hero).is_none());
        assert_eq!(app.world().resource::<crate::statistics::Tally>().rises, 1);
    }

    #[test]
    fn survival_counter_accumulates_in_f64_past_f32_stall_and_caps_at_original_limit() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(Time::<()>::default());
        let mut nearest = crate::crowd::Nearest::default();
        nearest.found = true;
        nearest.distance = 100.0;
        world.insert_resource(nearest);
        world.insert_resource(Survival::of(262_144.0));
        world.spawn(crate::hero::Body::standing());

        // At 262_144 s, `f32` stalls completely at 120 fps (`1/120 < 2^-6`); `f64` advances.
        world
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f64(1.0 / 120.0));
        world.run_system_once(survive).unwrap();
        assert!(world.resource::<Survival>().seconds() > 262_144.0);

        // Stepping past `0x424A60`'s upper bound caps cleanly at `SURVIVAL_CAP`.
        world.insert_resource(Survival::of(SURVIVAL_CAP - 0.5));
        world
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(2));
        world.run_system_once(survive).unwrap();
        assert_eq!(world.resource::<Survival>().seconds(), SURVIVAL_CAP);
    }

    fn mind(creature: u32, flags: u32) -> ai::Mind {
        ai::Mind::new(
            Vec3::ZERO,
            flags,
            (false, false),
            None,
            [70.0, 180.0],
            (creature, 3),
        )
    }

    /// Tables of no files but the type `item`'s record of the category `category`, as
    /// [`Tables::read`] gives it: its word `+0x04`, its values at the scale of its template, of
    /// the scale `scale`, and the bytes `+0x14` to `+0x1B` that its file holds.
    fn tables_of(
        (item, word, category): (u32, u32, u8),
        values: fight::ItemValues,
        bytes: [u8; 8],
        scale: u32,
    ) -> Tables {
        let mut words = vec![0; 53];
        words[0] = item;
        words[5] = 1;
        words[6] = scale;
        let modifiers = [opensacred_data::tables::WeaponModifier {
            id: 0,
            words,
            entries: Vec::new(),
        }];
        let mut inner = ItemTables::new(ItemTablesInput {
            modifiers: &modifiers,
            ..ItemTablesInput::default()
        });
        let values = fight::ItemValues {
            scale: inner.templates.scale(item),
            ..values
        };
        inner.categories.insert(item, category);
        inner.records.insert(item, (word, 0, values));
        inner.requirements.insert(item, bytes);
        Tables {
            items: inner,
            looks: HashMap::new(),
            poses: HashMap::new(),
            in_slot: HashMap::new(),
            glittering: std::collections::HashSet::new(),
            effects: HashMap::new(),
        }
    }

    #[test]
    fn the_use_asks_the_level_that_the_tooltip_tells() {
        let rules = opensacred_rules::fight::Rules::of(None);
        // A dagger worth 21, the level 9 and asking 4 as its file holds them, but the level 18 at
        // its template's scale 30 (`100·21/30` 70, `(70 − 25)·100/250` 18) and asking 13
        // (`⌊27·0.8 − 8.5⌋`), as the client works them out as it loads the types (#2742, #2743).
        let values = fight::ItemValues {
            damage: [[20.0, 22.0], [0.0; 2], [0.0; 2], [0.0; 2]],
            ..fight::ItemValues::default()
        };
        let bytes = [4, 0, 0, 0, 0, 9, 0, 0];
        // A unique (its quality bits all set) and another item of no values of its own, as the
        // console or a script gives them: the level of the template's scale, in the tooltip and in
        // the use's test alike, the values at that scale for the pace's slowing.
        for word in [0xF << 16, 0] {
            let tables = tables_of((2013, word, 5), values, bytes, 30);
            let dropped = tables.held_item(2013, 0, None);
            assert_eq!(tables.item_level(&dropped, &rules), 18);
            assert_eq!(tables.asked_level(&dropped, &rules), 13);
            assert_eq!(tables.asks(&dropped, &rules).level, 13);
            assert_eq!(tables.values(&dropped).scale, 30);
        }
        // A potion's as its file holds them, none.
        let potion = tables_of((5171, 0, 9), values, [0; 8], 30);
        let dropped = potion.held_item(5171, 0, None);
        assert_eq!(potion.item_level(&dropped, &rules), 0);
        assert_eq!(potion.asked_level(&dropped, &rules), 0);
        // A made item, of its maker's values at their scale.
        let tables = tables_of((2013, 0, 5), values, bytes, 0);
        let made = tables.held_item(
            2013,
            5,
            Some(fight::ItemValues {
                scale: 30,
                ..values
            }),
        );
        assert_eq!(tables.asked_level(&made, &rules), 13);
        assert_eq!(tables.asks(&made, &rules).level, 13);
    }

    #[test]
    fn a_drop_reads_back_from_a_save_as_it_lay_or_flew() {
        let lying = Laid {
            dropped: drops::gold_pile(40),
            at: Vec3::new(100.0, 5.0, 30.0),
            turn: Quat::from_rotation_y(1.0),
            flight: None,
            kept_use: Some("Fass_gesoffen".into()),
        };
        let flight = Flight::dropped([100.0, 30.0, 0.0], &mut Rng::of(1, 2, 3));
        let flying = Laid {
            flight: Some((flight, 1, true)),
            ..lying.clone()
        };
        for laid in [lying, flying] {
            let text = crate::saves::text_of(&laid).unwrap();
            assert_eq!(ron::from_str::<Laid>(&text).unwrap(), laid);
        }
    }

    #[test]
    fn a_hostile_creature_drops_for_a_living_hero() {
        let hero = Hero {
            creature: 1,
            level: 1,
            ..Hero::default()
        };
        assert_eq!(kept(&mind(76, 0x1), false, Some(&hero)), None);
        assert_eq!(
            kept(&mind(76, 0), false, Some(&hero)),
            Some("not hostile to the hero")
        );
        assert_eq!(
            kept(&mind(71, 0x1), false, Some(&hero)),
            Some("of a type or side that drops nothing")
        );
        // A player's companion (`Follower`) drops nothing even if hostile.
        assert_eq!(
            kept(&mind(76, 0x1), true, Some(&hero)),
            Some("a player's companion")
        );
        // A provoked or turned creature on side 7 (guards) drops nothing (`0x533BA8`).
        let mut guard = mind(274, 0x1);
        guard.side = opensacred_rules::minds::SOLDIERS;
        guard.turned = true;
        assert_eq!(
            kept(&guard, false, Some(&hero)),
            Some("of a type or side that drops nothing")
        );
        assert_eq!(kept(&mind(76, 0x1), false, None), Some("the hero is dead"));
        // A dead hero is no hero to the drops.
        let base = fight::Base::default();
        let dead = fight::Health {
            current: 0,
            most: 100,
            level: 1,
        };
        assert!(hero_of(&base, &dead, 1, None).is_none());

        // Worn item/set +Trading bonus is reflected in `drops::hero` and `Buyer::keys()`.
        let mut trader_base = fight::Base::default();
        trader_base.0.skills[2] = opensacred_rules::trade::TRADING;
        trader_base.0.levels[2] = 1;
        let mut item_vals = opensacred_rules::fight::ItemValues::default();
        item_vals.bonuses[0] = opensacred_rules::fight::Bonus {
            condition: 0,
            effect: 599 + u32::from(opensacred_rules::trade::TRADING),
            value: 6,
        };
        let mut holds = opensacred_rules::fight::Holds {
            items: vec![item_vals],
            ..opensacred_rules::fight::Holds::default()
        };
        holds
            .sets
            .skills
            .push((opensacred_rules::trade::TRADING, 3));
        let holding = fight::Holding(holds);
        let with_bonus = super::hero(&trader_base, 9, Some(&holding));
        assert!(
            with_bonus
                .skills
                .contains(&(opensacred_rules::trade::TRADING, 10))
        );
        let buyer_with = opensacred_rules::trade::stock::Buyer {
            hero: &with_bonus,
            difficulty: opensacred_rules::drops::Difficulty::Bronze,
            weapons: &[],
        };
        assert_eq!(buyer_with.keys(), (3, 12));
        let without_bonus = super::hero(&trader_base, 9, None);
        assert!(
            without_bonus
                .skills
                .contains(&(opensacred_rules::trade::TRADING, 1))
        );
        let buyer_without = opensacred_rules::trade::stock::Buyer {
            hero: &without_bonus,
            difficulty: opensacred_rules::drops::Difficulty::Bronze,
            weapons: &[],
        };
        assert_eq!(buyer_without.keys(), (0, 3));
    }

    #[test]
    fn a_followers_kill_drops_as_no_players_and_another_creatures_drops_nothing() {
        let heros: Killer = (7, (125.0, true), Some((5.0, [500.0, 502.0, 25.0])));
        assert_eq!(killer(&Dies::default(), heros), Some((true, heros)));
        // The follower's kill: no player's, of no greed and no alchemy, set 22's potions still
        // the local hero's.
        let mut by_follower = Dies::by_creature();
        by_follower.by_follower = true;
        assert_eq!(
            killer(&by_follower, heros),
            Some((false, (0, (LUCK, true), None)))
        );
        // An effect-14-turned killer or side-7 type-71 spider counts as the local hero (`0x533BA8`).
        let mut as_hero = Dies::by_creature();
        as_hero.drop_as_hero = true;
        assert_eq!(killer(&as_hero, heros), Some((true, heros)));
        assert_eq!(killer(&Dies::by_creature(), heros), None);
        assert_eq!(killer(&Dies::unkilled(), heros), None);
    }

    #[test]
    fn a_drops_height_and_the_nearest_drops() {
        // 60 units of the models' height are about 94 world units.
        assert!((world([1.0, 2.0, 60.0]) - Vec3::new(1.0, 94.06, 2.0)).length() < 0.1);
        let lying = |item, amount| Lying {
            dropped: Dropped {
                kind: Kind::Gold,
                item,
                level: 0,
                key: 16,
                quality: 0,
                amount,
                values: None,
                named: None,
                socketed: Vec::new(),
                name_key: 0,
                script: None,
            },
            resting: true,
            level: None,
        };
        let near = nearest(
            Vec3::ZERO,
            [
                (Vec3::new(100.0, 5.0, 0.0), lying(5133, 40)),
                (Vec3::new(0.0, 0.0, 30.0), lying(5132, 17)),
            ]
            .into_iter(),
            1,
        );
        assert_eq!(near, [("gold".to_owned(), 5132, 17, 30.0, true)]);
    }

    #[test]
    fn carrying_counts_runes_in_both_pack_and_town_chest() {
        const RUNE: u32 = 5400;
        const DAGGER: u32 = 2013;
        let mut tables = tables_of(
            (RUNE, 0, RUNE_CATEGORY),
            fight::ItemValues::default(),
            [0; 8],
            0,
        );
        tables.items.categories.insert(DAGGER, 5);
        let dropped = |item, kind| Dropped {
            kind,
            item,
            level: 1,
            key: 16,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        };
        let mut pack = crate::pickup::Pack::default();
        pack.items.push((1, dropped(RUNE, Kind::Rune)));
        pack.items.push((2, dropped(DAGGER, Kind::Weapon)));
        let mut chest = crate::town_stash::Chest::default();
        chest.items.push((3, dropped(RUNE, Kind::Rune)));
        chest.items.push((4, dropped(RUNE, Kind::Rune)));
        chest.items.push((5, dropped(DAGGER, Kind::Weapon)));
        let mut hero = Hero::default();
        carrying(&mut hero, (&pack, None, None), None, &tables);
        assert_eq!(hero.runes, 1);
        carrying(&mut hero, (&pack, Some(&chest), None), None, &tables);
        assert_eq!(hero.runes, 3);
        let mut sets = crate::sets::WeaponSets::default();
        sets.halves[0][0] = Some(dropped(4001, Kind::Armour));
        sets.halves[0][1] = Some(dropped(1712, Kind::Weapon));
        sets.halves[1][1] = Some(dropped(1853, Kind::Weapon));
        carrying(&mut hero, (&pack, Some(&chest), Some(&sets)), None, &tables);
        assert_eq!(hero.worn, vec![4001, 1712]);
        sets.selected = 1;
        carrying(&mut hero, (&pack, Some(&chest), Some(&sets)), None, &tables);
        assert_eq!(hero.worn, vec![1853]);
    }

    #[test]
    fn the_heros_marked_item_lies_out_of_its_reach_on_or_beyond_a_closed_cell() {
        // A wall of closed cells across the cells' column 5.
        let walkable = |(x, _): crate::paths::Cell| x != 5;
        let hero = crate::paths::centre((2, 2));
        let at = |x, y| crate::paths::centre((x, y));
        assert!(!out_of_reach(hero, at(3, 4), walkable, walkable));
        assert!(out_of_reach(hero, at(5, 3), walkable, walkable));
        assert!(out_of_reach(hero, at(7, 2), walkable, walkable));
    }

    #[test]
    fn drops_fly_keeps_item_on_hostile_occupied_landing_cell_but_moves_when_line_blocked() {
        use bevy::ecs::system::RunSystemOnce;
        let run_case = |hostile_cells: &[(i32, i32)]| {
            let mut world = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_millis(16));
            world.insert_resource(time);
            world.insert_resource(Heights::row(&[0x40; 10]));
            let hero_pos = crate::iso::ground(1.5, 0.5);
            let item_pos = crate::iso::ground(5.5, 0.5);
            let hero = world
                .spawn((Transform::from_translation(hero_pos), Body::standing()))
                .id();
            let mut crowd = crowd::Crowd::default();
            crowd.add((1, 0), hero, crowd::InTheWay::of(0, 0, None));
            for &cell in hostile_cells {
                let foe = world.spawn_empty().id();
                crowd.add(
                    cell,
                    foe,
                    crowd::InTheWay::of(0, crowd::flags_word([0x12]), None),
                );
            }
            world.insert_resource(crowd);
            let dropped = Dropped {
                kind: Kind::Gold,
                item: 1,
                level: 1,
                key: 0,
                quality: 0,
                amount: 10,
                values: None,
                named: None,
                socketed: Vec::new(),
                name_key: 0,
                script: None,
            };
            let drop_entity = world
                .spawn((
                    Flying {
                        flight: Flight::laid([item_pos.x, item_pos.z]),
                        level: None,
                        upright: true,
                        marked: true,
                    },
                    Lying {
                        dropped,
                        resting: false,
                        level: None,
                    },
                    Transform::from_translation(item_pos),
                ))
                .id();
            world.run_system_once(fly).unwrap();
            world.get::<Transform>(drop_entity).unwrap().translation
        };
        let hero_x = crate::iso::ground(1.5, 0.5).x;
        let item_x = crate::iso::ground(5.5, 0.5).x;
        // Hostile standing on the item's own walkable cell `(5, 0)`: item stays at `(5, 0)`.
        assert!((run_case(&[(5, 0)]).x - item_x).abs() < 1e-2);
        // Hostiles across intermediate cells `(3, 0)` and `(3, 1)` (with `y = -1` unloaded so
        // `ways::straight` cannot route round a single isolated cell): item teleports to hero.
        assert!((run_case(&[(3, 0), (3, 1)]).x - hero_x).abs() < 1e-2);
    }

    #[test]
    fn worth_defaults_recordless_book_to_600() {
        let mut tables = tables_of((4097, 0, 16), fight::ItemValues::default(), [0; 8], 0);
        tables.items.records.clear();
        let book = Dropped {
            kind: Kind::Other,
            item: 4097,
            level: 1,
            key: 16,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        };
        assert_eq!(tables.worth(&book), opensacred_rules::drops::DEFAULT_PRICE);
    }

    #[test]
    fn record_of_clears_static_requirements_and_updates_quality_and_family_on_made_items() {
        // Non-worked-out category (potion, category 9) keeps static requirements in both
        // `record_of` and `asks`.
        let rules = fight::Rules::default();
        let potion_tables = tables_of(
            (5171, 0x000F_0901, 9),
            fight::ItemValues::default(),
            [10, 20, 30, 40, 50, 12, 7, 15],
            30,
        );
        let potion = potion_tables.held_item(5171, 0, None);
        let potion_rec = potion_tables.record_of(&potion);
        assert_eq!(potion_rec.requirements, [20, 30, 40, 50, 7, 15]);
        assert_eq!(
            potion_tables.asks(&potion, &rules).attributes,
            [20, 30, 40, 50]
        );

        // Static Weapon.pak record (worked-out category 5) with non-zero requirements, quality 15,
        // and family 9: `record_of` and `asks` both clear static attributes while keeping static
        // skill, quality, and family on an unmade item.
        let static_word = 0x000F_0901;
        let tables = tables_of(
            (1712, static_word, 5),
            fight::ItemValues::default(),
            [10, 20, 30, 40, 50, 12, 7, 15],
            30,
        );
        let plain = tables.held_item(1712, 0, None);
        let plain_rec = tables.record_of(&plain);
        assert_eq!(plain_rec.requirements, [0, 0, 0, 0, 7, 15]);
        assert_eq!(tables.asks(&plain, &rules).attributes, [0, 0, 0, 0]);
        assert_eq!(tables.asks(&plain, &rules).skill, [7, 15]);
        assert_eq!((plain_rec.word >> 8) & 0xFF, 9);
        assert_eq!((plain_rec.word >> 16) & 0xF, 15);
        // Types 1820 and 3268 also clear static skill id on worked-out items in `record_of`.
        let cleared_tables = tables_of(
            (1820, static_word, 5),
            fight::ItemValues::default(),
            [10, 20, 30, 40, 50, 12, 7, 15],
            30,
        );
        let cleared = cleared_tables.held_item(1820, 0, None);
        assert_eq!(cleared_tables.record_of(&cleared).requirements[4], 0);
        assert_eq!(cleared_tables.asks(&cleared, &rules).skill[0], 0);
        // Made item with `skill == [0, 0]` clears static requirements and takes quality/family
        // from `values`.
        let made_values = fight::ItemValues {
            family: 31,
            quality: 4,
            skill: [0, 0],
            ..fight::ItemValues::default()
        };
        let made = tables.held_item(1712, 10, Some(made_values));
        assert_eq!(made.quality, 4);
        let made_rec = tables.record_of(&made);
        assert_eq!(made_rec.requirements, [0, 0, 0, 0, 0, 0]);
        assert_eq!((made_rec.word >> 8) & 0xFF, 31);
        assert_eq!((made_rec.word >> 16) & 0xF, 4);
    }

    #[test]
    fn record_of_and_asks_recurse_into_made_socketed_items() {
        let rules = fight::Rules::default();
        let mut tables = Tables::of_items(&[(1712, 5, 0), (3500, 8, 0), (3501, 8, 0)]);
        // Ring 3500 has no static skill; ring 3501 has static skill [7, 15].
        tables
            .items
            .requirements
            .insert(3500, [0, 0, 0, 0, 0, 1, 0, 0]);
        tables
            .items
            .requirements
            .insert(3501, [0, 0, 0, 0, 0, 1, 7, 15]);

        // 1. Socketed made ring with `values.skill = [11, 5]` propagates into host `record_of` and
        // `asks`.
        let made_ring = Dropped {
            kind: Kind::Other,
            item: 3500,
            level: 5,
            key: 16,
            quality: 1,
            amount: 1,
            values: Some(fight::ItemValues {
                skill: [11, 5],
                ..fight::ItemValues::default()
            }),
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        };
        let mut sword = tables.held_item(1712, 10, Some(fight::ItemValues::default()));
        sword.socketed.push(opensacred_rules::smith::Socketed {
            item: made_ring,
            values: fight::ItemValues::default(),
            tier: 1,
        });
        assert_eq!(tables.record_of(&sword).requirements[4..6], [11, 5]);
        assert_eq!(tables.asks(&sword, &rules).skill, [11, 5]);

        // 2. Socketed made ring whose static skill `[7, 15]` was cleared to `[0, 0]` does not leak
        // its static skill back onto the host.
        let cleared_ring = Dropped {
            kind: Kind::Other,
            item: 3501,
            level: 5,
            key: 16,
            quality: 1,
            amount: 1,
            values: Some(fight::ItemValues {
                skill: [0, 0],
                ..fight::ItemValues::default()
            }),
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        };
        let mut sword_cleared = tables.held_item(1712, 10, Some(fight::ItemValues::default()));
        sword_cleared
            .socketed
            .push(opensacred_rules::smith::Socketed {
                item: cleared_ring,
                values: fight::ItemValues::default(),
                tier: 1,
            });
        assert_eq!(tables.record_of(&sword_cleared).requirements[4..6], [0, 0]);
        assert_eq!(tables.asks(&sword_cleared, &rules).skill, [0, 0]);
    }

    #[test]
    fn alchemy_of_requires_a_valid_marking_bonus_and_4053_is_recategorised_to_6() {
        let rules = fight::Rules::default();
        // Unmarked alchemy (868) alone yields 0.0.
        let mut only_alchemy = fight::ItemValues::default();
        only_alchemy.bonuses[0] = opensacred_rules::fight::Bonus {
            condition: 0,
            effect: opensacred_rules::fight::ALCHEMY,
            value: 25,
        };
        let holding = fight::Holding(opensacred_rules::fight::Holds {
            items: vec![only_alchemy],
            ..Default::default()
        });
        assert_eq!(
            alchemy_of(1, (Some(&holding), None), Some(&rules))
                .unwrap()
                .0,
            0.0
        );
        // Opponent-classed or wrong-class 840 still leaves alchemy unmarked.
        let mut bad_mark = only_alchemy;
        bad_mark.bonuses[1] = opensacred_rules::fight::Bonus {
            condition: 5,
            effect: opensacred_rules::fight::LUCK,
            value: 10,
        };
        bad_mark.bonuses[2] = opensacred_rules::fight::Bonus {
            condition: 0x0200,
            effect: opensacred_rules::fight::LUCK,
            value: 10,
        };
        let bad_holding = fight::Holding(opensacred_rules::fight::Holds {
            items: vec![bad_mark],
            ..Default::default()
        });
        assert_eq!(
            alchemy_of(1, (Some(&bad_holding), None), Some(&rules))
                .unwrap()
                .0,
            0.0
        );
        // Matching-class non-opponent 840 marks alchemy so it returns 25.0.
        let mut marked = bad_mark;
        marked.bonuses[3] = opensacred_rules::fight::Bonus {
            condition: 0x0100,
            effect: opensacred_rules::fight::LUCK,
            value: 10,
        };
        let good_holding = fight::Holding(opensacred_rules::fight::Holds {
            items: vec![marked],
            ..Default::default()
        });
        assert_eq!(
            alchemy_of(1, (Some(&good_holding), None), Some(&rules))
                .unwrap()
                .0,
            25.0
        );

        // Type 4053 (`gladarmor01.grn`) is recategorised from 21 to 6 in Tables::read & category.
        let raw_4053 = opensacred_data::tables::Item {
            slot: 4053,
            kind: 2,
            class: 0,
            subclass: 0,
            name: String::new(),
            texture: 0,
            sprite: 0,
            byte_03: 0,
            words_08: [0; 2],
            words_14: [0, 0, 0, 0, 0, 0, 21 << 16, 0],
            bytes_34: [0; 3],
            byte_57: 0,
            words_58: [0; 10],
        };
        let mut tables = tables_of((4053, 0, 21), fight::ItemValues::default(), [0; 8], 0);
        assert_eq!(tables.category(4053), 6);
        // Also verify Tables::read's fallback size uses category 6 (2x3) rather than 21 (2x2).
        tables.items.sizes.insert(
            4053,
            opensacred_rules::inventory::size(
                raw_4053.slot,
                [0, 0],
                opensacred_rules::drops::RECATEGORISED.1,
            ),
        );
        assert_eq!(
            tables.size(4053),
            opensacred_rules::inventory::size(4053, [0, 0], 6)
        );
    }

    #[test]
    fn survival_minutes_truncates_and_jump_restarts_flying_item() {
        // 1. `Survival(119.0)` truncates to whole minute `1.0` (`0x5345B6`), not `119.0 / 60.0`.
        let survival = Survival::of(119.0);
        assert_eq!(survival.minutes(), 1);
        let mind = ai::Mind::new(Vec3::ZERO, 1, (false, false), None, [70.0, 180.0], (76, 2));
        let health = fight::Health {
            current: 1,
            most: 1,
            level: 5,
        };
        let d = death(
            Entity::PLACEHOLDER,
            &mind,
            &health,
            fight::Rank::Common,
            &fight::Worth([10, 10]),
            Hero::default(),
            (
                survival.minutes(),
                (0, (LUCK, false), None),
                drops::Difficulty::Bronze,
            ),
        );
        assert_eq!(d.kill.minutes, 1.0);

        // 2. `jump` restarts `Flight::jumped` even when the item already carries `Flying`.
        let mut app = App::new();
        app.insert_resource(Dice(Rng::of(1, 2, 3)))
            .add_message::<Jump>()
            .add_systems(Update, jump);
        let mut existing = Flight::thrown(10.0, 20.0, &mut Rng::of(1, 2, 3));
        existing.velocity = [50.0, -50.0, -25.0];
        let item = app
            .world_mut()
            .spawn((
                Lying {
                    dropped: drops::gold_pile(10),
                    resting: false,
                    level: None,
                },
                Flying {
                    flight: existing,
                    level: None,
                    upright: false,
                    marked: false,
                },
                Transform::from_xyz(10.0, 0.0, 20.0),
            ))
            .id();
        app.world_mut().write_message(Jump(item));
        app.update();
        let flying = app
            .world()
            .get::<Flying>(item)
            .expect("item still flying after restarted jump");
        assert_eq!(flying.flight.velocity, [0.0, 0.0, 100.0]);
        assert!(flying.marked);
    }

    #[test]
    fn item_level_sockets_level_and_asks_apply_0x5d3ab0_overrides() {
        let mut custom_bal = opensacred_data::tables::Balance::default();
        custom_bal
            .variables
            .push(opensacred_data::tables::BalanceVariable {
                name: "MinLevelFactor".into(),
                offset: 0,
                value: opensacred_data::tables::BalanceValue::F32(1.5),
            });
        let high_rules = opensacred_rules::fight::Rules::of(Some(&custom_bal));
        let default_rules = opensacred_rules::fight::Rules::of(None);

        // 1. Category-28 rune forces level 1 in `item_level`, `asked_level` (even with
        // MinLevelFactor = 1.5), and `sockets_level` when socketed into another item.
        let high_vals = fight::ItemValues {
            damage: [[80.0, 100.0], [0.0; 2], [0.0; 2], [0.0; 2]],
            scale: 50,
            ..fight::ItemValues::default()
        };
        let mut tables = tables_of(
            (5400, 0, RUNE_CATEGORY),
            high_vals,
            [20, 0, 0, 0, 0, 30, 0, 0],
            50,
        );
        tables.items.categories.insert(1712, 5);
        let rune = tables.held_item(5400, 0, None);
        assert_eq!(tables.item_level(&rune, &high_rules), 1);
        assert_eq!(tables.asked_level(&rune, &high_rules), 1);

        let mut sword = tables.held_item(1712, 1, None);
        sword.socketed.push(opensacred_rules::smith::Socketed {
            item: rune.clone(),
            values: high_vals,
            tier: 1,
        });
        assert_eq!(tables.sockets_level(&sword, &default_rules), 1);

        // 2. Worked-out items clear asked attributes (+0x15..+0x18), while potions keep theirs;
        // types 1820 and 3268 also clear asked skill (+0x1A) while other weapons keep theirs.
        let attrs_and_skill = [10, 20, 30, 40, 50, 12, 7, 15];
        for special in [1820_u32, 3268] {
            let t = tables_of((special, 0, 5), high_vals, attrs_and_skill, 50);
            let dropped = t.held_item(special, 0, None);
            let asks = t.asks(&dropped, &default_rules);
            assert_eq!(asks.attributes, [0, 0, 0, 0]);
            assert_eq!(asks.skill[0], 0);
        }
        let normal = tables_of((1712, 0, 5), high_vals, attrs_and_skill, 50);
        let normal_asks = normal.asks(&normal.held_item(1712, 0, None), &default_rules);
        assert_eq!(normal_asks.attributes, [0, 0, 0, 0]);
        assert_eq!(normal_asks.skill, [7, 15]);

        let potion = tables_of((5171, 0, 9), high_vals, attrs_and_skill, 50);
        let potion_asks = potion.asks(&potion.held_item(5171, 0, None), &default_rules);
        assert_eq!(potion_asks.attributes, [20, 30, 40, 50]);
        assert_eq!(potion_asks.skill, [7, 15]);
    }

    #[test]
    fn drop_all_throws_up_to_three_held_or_worn_items_on_death() {
        let run = |drop_all_val: i32, by_creature: bool| -> Vec<u32> {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default()));
            let mut bal = opensacred_data::tables::Balance::default();
            bal.variables
                .push(opensacred_data::tables::BalanceVariable {
                    name: "DropAll".into(),
                    offset: 0,
                    value: opensacred_data::tables::BalanceValue::I32(drop_all_val),
                });
            let mut tables =
                Tables::of_items(&[(1712, 5, 0), (1200, 13, 0), (4001, 6, 0), (4002, 17, 0)]);
            tables.items.rules = Rules::of(Some(&bal));
            let items = [
                opensacred_data::tables::Item {
                    slot: 1712,
                    kind: 2,
                    class: 0,
                    subclass: 0,
                    name: String::new(),
                    texture: 0,
                    sprite: 0,
                    byte_03: 0,
                    words_08: [0; 2],
                    words_14: [0, 0, 0, 0, 0, 0, 5 << 16, 0],
                    bytes_34: [0; 3],
                    byte_57: 0,
                    words_58: [0; 10],
                },
                opensacred_data::tables::Item {
                    slot: 1200,
                    kind: 2,
                    class: 0,
                    subclass: 0,
                    name: String::new(),
                    texture: 0,
                    sprite: 0,
                    byte_03: 0,
                    words_08: [0; 2],
                    words_14: [0, 0, 0, 0, 0, 0, 13 << 16, 0],
                    bytes_34: [0; 3],
                    byte_57: 0,
                    words_58: [0; 10],
                },
                opensacred_data::tables::Item {
                    slot: 4001,
                    kind: 2,
                    class: 0,
                    subclass: 0,
                    name: String::new(),
                    texture: 0,
                    sprite: 0,
                    byte_03: 0,
                    words_08: [0; 2],
                    words_14: [0, 0, 0, 0, 0, 0, 6 << 16, 0],
                    bytes_34: [0; 3],
                    byte_57: 0,
                    words_58: [0; 10],
                },
                opensacred_data::tables::Item {
                    slot: 4002,
                    kind: 2,
                    class: 0,
                    subclass: 0,
                    name: String::new(),
                    texture: 0,
                    sprite: 0,
                    byte_03: 0,
                    words_08: [0; 2],
                    words_14: [0, 0, 0, 0, 0, 0, 17 << 16, 0],
                    bytes_34: [0; 3],
                    byte_57: 0,
                    words_58: [0; 10],
                },
            ];
            tables.items.catalogue = Catalogue::new(&items, &[], &[], &tables.items.templates);
            app.insert_resource(tables)
                .insert_resource(Dice(Rng::of(1, 2, 3)))
                .init_resource::<LastJewel>()
                .init_resource::<Survival>()
                .init_resource::<fight::Experience>()
                .init_resource::<crate::pickup::Pack>()
                .add_message::<crate::sfx::Play>()
                .add_observer(dies);
            // Spawn a living hero.
            app.world_mut().spawn((
                Body::standing(),
                fight::Base::default(),
                fight::Health {
                    current: 100,
                    most: 100,
                    level: 5,
                },
            ));
            // Spawn a hostile NPC holding right sword (1712), left shield (1200), armour (4001,
            // slot 1) and helmet (4002, slot 0): 4 items total, so 3 disarm calls throw 1712, 1200,
            // and 4001 while leaving 4002.
            let npc = app
                .world_mut()
                .spawn((
                    mind(76, 0x1),
                    fight::Health {
                        current: 0,
                        most: 100,
                        level: 5,
                    },
                    fight::Ranked(fight::Rank::Common),
                    fight::Worth([10, 10]),
                    Transform::from_xyz(100.0, 0.0, 100.0),
                    GlobalTransform::from_xyz(100.0, 0.0, 100.0),
                    crate::npcs::Arms::for_test(
                        opensacred_rules::fight::Base::default(),
                        &[(1712, 5, Some(1)), (1200, 13, None)],
                        &[(4001, 6), (4002, 17)],
                    ),
                ))
                .id();
            let death_mark = if by_creature {
                Dies::by_creature()
            } else {
                Dies::default()
            };
            app.world_mut().entity_mut(npc).insert(death_mark);
            app.update();
            let mut thrown: Vec<u32> = app
                .world_mut()
                .query::<&Lying>()
                .iter(app.world())
                .map(|lying| lying.dropped.item)
                .collect();
            thrown.sort_unstable();
            thrown
        };

        // Default `DropAll = 0` (killed by creature so no normal drops): nothing thrown.
        assert!(run(0, true).is_empty());
        // `DropAll = 1001` fires BEFORE killer check: even when killed by another creature, throws
        // slots 13 (1712), 12 (1200), and 1 (4001), leaving slot 0 (4002) untouched.
        assert_eq!(run(1001, true), vec![1200, 1712, 4001]);
    }

    #[test]
    fn dropped_items_on_building_floor_carry_layered_and_toggle_visibility() {
        // docs/re/drawing.md, "Buildings: masks and layers" (`0x62AE90`, `0x5FBA40`, `0x5FCCB0`):
        // items dropped on floor 1 carry `Layered` and `Visibility`, hiding while the building is
        // in state `OUTSIDE` and showing when the hero enters floor 1 (`INSIDE`).
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .insert_resource(Heights::built_house())
            .init_resource::<crate::buildings::Buildings>()
            .insert_resource(Tables::of_items(&[]))
            .insert_resource(Dice(crate::seed::dice(1)))
            .add_systems(Update, (fly, crate::buildings::enter).chain());

        let floor1 = app
            .world()
            .resource::<Heights>()
            .on_floor((5, 5), 1)
            .expect("built_house has floor 1 at (5, 5)");
        let at = iso::ground(5.5, 5.5);
        let item_entity = {
            let assets = app.world().resource::<AssetServer>().clone();
            let mut commands = app.world_mut().commands();
            let tables = Tables::of_items(&[]);
            let mut dice = Dice(crate::seed::dice(1));
            let heights = Heights::built_house();
            drop_at(
                &mut commands,
                (&assets, &tables, Some(&heights), &mut dice),
                ((5, 5), Some(floor1)),
                Dropped {
                    kind: Kind::Other,
                    item: 1,
                    level: 1,
                    key: 0,
                    quality: 0,
                    amount: 1,
                    values: None,
                    named: None,
                    socketed: Vec::new(),
                    name_key: 0,
                    script: None,
                },
            )
        };
        app.world_mut().flush();

        // Starts hidden while building state is OUTSIDE.
        let layered = app
            .world()
            .get::<crate::buildings::Layered>(item_entity)
            .copied()
            .expect("dropped item has Layered");
        assert_eq!(layered.building, Some((4, 4)));
        assert_eq!(layered.layer, 1);
        assert_eq!(
            app.world().get::<Visibility>(item_entity).copied(),
            Some(Visibility::Hidden)
        );

        // Hero standing outside keeps it hidden through `buildings::enter`.
        let hero = app
            .world_mut()
            .spawn((
                Transform::from_translation(iso::ground(1.5, 1.5)),
                Body::standing(),
            ))
            .id();
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(item_entity).copied(),
            Some(Visibility::Hidden)
        );

        // Hero enters floor 1: building flips to INSIDE and item becomes visible.
        app.world_mut().entity_mut(hero).insert((
            Transform::from_translation(at),
            Body::standing_on(Some(floor1)),
        ));
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(item_entity).copied(),
            Some(Visibility::Inherited)
        );
    }

    #[test]
    fn eleven_piece_item_set_exposes_all_pieces_ignoring_bytes_zero_count() {
        let pieces: Vec<u32> = (4001..=4011).collect();
        let mut items = pieces.clone();
        items.push(0);
        let set = opensacred_data::tables::ItemSet {
            slot: 66,
            items,
            hash: 0x8000_2345,
            bytes: [5, 66, 0, 0],
        };
        let tables = Tables::of_items(&[]).with_item_sets(&[set]);
        assert_eq!(tables.set_pieces(66), pieces.as_slice());
        assert_eq!(tables.set_name_of(66), Some(0x2345));
        for &piece in &pieces {
            assert_eq!(tables.set_of(piece), Some(66));
            assert_eq!(tables.set_name(piece), Some(0x2345));
        }
        assert_eq!(tables.set_of(0), None);
    }

    #[test]
    fn lay_again_skips_saved_drops_missing_from_tables() {
        let valid_item = opensacred_data::tables::Item {
            slot: 5767,
            kind: 34,
            class: 1,
            subclass: 8,
            name: String::new(),
            texture: 0,
            sprite: 0,
            byte_03: 0,
            words_08: [0; 2],
            words_14: [0, 0, 0, 0, 0, 0, 28 << 16, 0],
            bytes_34: [0; 3],
            byte_57: 0,
            words_58: [0, 0, 0, 0, 1085 << 16, 0, 0, 0, 0, 0],
        };
        let make_laid = |item: u32| Laid {
            dropped: Dropped {
                kind: Kind::Rune,
                item,
                level: 1,
                key: 0,
                quality: 0,
                amount: 1,
                values: None,
                named: None,
                socketed: Vec::new(),
                name_key: 0,
                script: None,
            },
            at: Vec3::ZERO,
            turn: Quat::IDENTITY,
            kept_use: None,
            flight: None,
        };
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .insert_resource(Tables::of_items(&[]).with_catalogue(&[valid_item]))
            .insert_resource(Again(vec![make_laid(5776), make_laid(5767)]))
            .add_systems(Update, lay_again);
        app.update();
        let mut lying = app.world_mut().query::<(&Lying, &crate::names::Named)>();
        let kept: Vec<(u32, crate::names::Id)> = lying
            .iter(app.world())
            .map(|(l, n)| (l.dropped.item, n.0))
            .collect();
        // 5776 (removed dead rune) is skipped; 5767 keeps its saved Drop(1) index.
        assert_eq!(kept, vec![(5767, crate::names::Id::Drop(1))]);
    }

    #[test]
    fn marked_landing_checks_open_cell_on_items_own_layer_not_hero_layer() {
        // `0x4EBCA0` (#6790): marked landing tests the item's cell on its own layer (`+0x2C`),
        // not on `hero_level`. When `(7, 5)` is occupied on `floor1` (`level`) yet open on ground
        // (`hero_level == None`), the landing item is out of reach and moves to the hero on ground.
        let mut heights = Heights::built_house();
        let floor1 = heights
            .on_floor((5, 5), 1)
            .expect("built_house has floor 1 at (5, 5)");
        heights.occupy((7, 5), Some(floor1));
        assert!(!heights.walkable_on((7, 5), Some(floor1)));
        assert!(heights.walkable_on((7, 5), None));

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(250),
            ))
            .insert_resource(heights)
            .init_resource::<crate::buildings::Buildings>()
            .add_systems(Update, fly);

        let hero_at = iso::ground(8.5, 5.5);
        app.world_mut()
            .spawn((Transform::from_translation(hero_at), Body::standing()));

        let land_at = iso::ground(7.5, 5.5);
        let item = app
            .world_mut()
            .spawn((
                Flying {
                    flight: opensacred_rules::drops::Flight::to_point(
                        [land_at.x, land_at.z],
                        [land_at.x, land_at.z],
                    ),
                    level: Some(floor1),
                    upright: false,
                    marked: true,
                },
                Lying {
                    dropped: Dropped {
                        kind: Kind::Other,
                        item: 1,
                        level: 1,
                        key: 0,
                        quality: 0,
                        amount: 1,
                        values: None,
                        named: None,
                        socketed: Vec::new(),
                        name_key: 0,
                        script: None,
                    },
                    resting: false,
                    level: Some(floor1),
                },
                Transform::from_translation(land_at),
            ))
            .id();

        // Virtual time clamps each tick to 250 ms; five ticks cover the 0.9 s flight.
        for _ in 0..5 {
            app.update();
        }

        let lying = app.world().get::<Lying>(item).unwrap();
        let transform = app.world().get::<Transform>(item).unwrap();
        assert!(lying.resting);
        assert_eq!(lying.level, None);
        assert!((transform.translation - hero_at).length() < 1e-3);
    }
}
