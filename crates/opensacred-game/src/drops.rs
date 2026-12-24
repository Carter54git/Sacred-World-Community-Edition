//! The creatures' drops (#415; docs/re/items.md, "Drops"): as an NPC dies, a hostile creature
//! killed by the living hero asks the rules for its drops (`opensacred_rules::drops`), and each
//! drop becomes its item's model with its texture (`items.pak +0x70`, `+0x08`), thrown from the
//! creature's place at the height 60 and flying by the rules (`opensacred_rules::drops::Flight`)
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

use anyhow::Result;
use bevy::prelude::*;
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use opensacred_rules::drops::{
    self, Catalogue, Dead, Death, Dropped, Flight, Hero, Kill, Kind, Rules,
};
use opensacred_rules::spawning::Rng;

use crate::fixed_step::HoldsSteps;
use crate::frame::{Playing, Step, Unpaused};
use crate::game::{AppState, Data};
use crate::hero::Body;
use crate::lines::Texts;
use crate::npcs::{Dies, Retexture};
use crate::terrain::{Heights, Level};
use crate::{ai, crowd, fight, iso, models, npcs, sectors};

/// What the drops read: the balance's values, the item types to choose from, the templates that
/// make the items, each item type's model and texture, relative to the asset directory, its size
/// in the backpack's cells and its inventory's transform (#1268), and its category (#1269).
#[derive(Resource)]
pub struct Tables {
    rules: Rules,
    catalogue: Catalogue,
    templates: fight::Templates,
    looks: HashMap<u32, (String, Option<String>)>,
    sizes: HashMap<u32, (u8, u8)>,
    poses: HashMap<u32, Pose>,
    /// Where each type's model lies in a weapon set's slot of the bar, from the slot's corner
    /// (`0x434480`, #1347).
    in_slot: HashMap<u32, Vec2>,
    categories: HashMap<u32, u8>,
    /// The combat art that each rune teaches (`items.pak +0x6A`, `0x43AF10`; #1315).
    rune_arts: HashMap<u32, u16>,
    /// Each type's record's classes' bits (`+0x04`), weapon's kind (`+0x1E`) and values, which
    /// the use's test asks (#1288).
    records: HashMap<u32, (u32, u8, fight::ItemValues)>,
    /// Each type's price, its record's `+0x08` (`Weapon.pak +0x88`), which a container's run of
    /// items takes off its value (`0x4A0C42`; #1381).
    prices: HashMap<u32, i64>,
    /// The types that glitter lying on the ground: their `items.pak` record's first word's bit
    /// 19, the byte `+0x02` bit 3 (`0x428460`; #1382, `glitter`).
    glittering: std::collections::HashSet<u32>,
    /// Each weapon's record's parent (`Weapon.pak +0x24`) and each slot's effect of the second
    /// model renderer (`Item::model_effect`'s kind), by which an item's model draws its own glows
    /// (`own_glows`, #2091).
    parents: HashMap<u32, u32>,
    effects: HashMap<u32, u8>,
    /// Each type's record's bytes `+0x14` to `+0x1B` as the file holds them: the level it asks,
    /// the strength, the dexterity, the charisma and the endurance it asks, its own level, and its
    /// skill and the skill's level, which the tooltip names (#1273).
    requirements: HashMap<u32, [u8; 8]>,
    /// The balance's prices of the items' values, by which a made item's worth goes (#1621).
    worths: opensacred_rules::trade::worth::Prices,
    /// The balance's lists of the weapon skills' weapons (its tail's sixth table), of which a
    /// merchant offers one (#1618).
    weapon_lists: Vec<(u32, Vec<u32>)>,
    /// The `global.res` id of the name of each set's piece's set, by the piece's type (`sets.bin`,
    /// its hash's low 31 bits; #1700).
    set_names: HashMap<u32, u32>,
    /// The number of each set's piece's set, by the piece's type (`sets.bin`'s byte 1, which the
    /// loader `0x42C3E0` writes to the piece's `Weapon.pak +0x23`; #1727).
    set_numbers: HashMap<u32, u8>,
    /// The groups of the items' classes' variants (`bin/Rust.bin`, #1516), and each variant's
    /// group, the last that lists it, as the loader gives it `+0x74` (`0x42FAB0`).
    switches: Vec<Vec<[u32; 2]>>,
    switch_of: HashMap<u32, u16>,
    /// Each set's pieces' types by its number, in its record's order, which the list of the sets
    /// worn names (`0x571710`'s text, #1670).
    set_pieces: HashMap<u8, Vec<u32>>,
}

/// The classes' bits of a record's word `+0x04`, which a made item keeps of its type's (`0x5D5080`,
/// docs/re/items.md).
const CLASS_BITS: u32 = 0x00C0_003F;

/// The bits of a record's word `+0x04` of the difficulty plus one that a made item was made on
/// (`0x5D5080`).
const DIFFICULTY_BITS: u32 = 0x0F00_0000;

/// The bits of a record's word `+0x04` that a made item holds of its own: the classes' and the bit
/// `0x40`, no class (`opensacred_rules::fight::ItemValues::classes`).
const OWN_CLASSES: u32 = CLASS_BITS | opensacred_rules::equipment::NO_CLASS;

/// What a tooltip tells of an item's type (#1273): its record's word `+0x04` (its classes, its
/// quality and its difficulty), its weapon's kind and its record's parent, the level it asks and
/// its own (`+0x14`, `+0x19`, as the file holds them), its other requirements (the strength, the
/// dexterity, the charisma, the endurance, the skill and its level) and its price.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Record {
    pub word: u32,
    pub kind: u8,
    /// Its weapon's record's parent (`Weapon.pak +0x24`), 0 for none, by which a fist weapon of
    /// a derived type is told ([`opensacred_rules::sets::grip_type`]).
    pub parent: u32,
    pub asked: u8,
    pub level: u8,
    pub requirements: [u8; 6],
    pub price: i64,
}

/// The bit of an `items.pak` record's byte `+0x02` of a type that glitters on the ground, its
/// first word's bit 19 (`0x428460`).
const GLITTERS: u8 = 0x08;

/// The price of a type without a record (`0x5D3D36`).
const DEFAULT_PRICE: i64 = 600;

/// The combat arts' runes' category (`items.pak +0x2E`), whose items the hero carries weigh
/// against a rune's drop (`0x5598B0`).
const RUNE_CATEGORY: u8 = 28;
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
        let templates = fight::Templates::new(&[], &[]);
        Self {
            rules: Rules::of(None),
            catalogue: Catalogue::new(&[], &[], &[], &templates),
            templates,
            looks: HashMap::new(),
            sizes: HashMap::new(),
            poses: HashMap::new(),
            in_slot: HashMap::new(),
            categories: items
                .iter()
                .map(|&(item, category, _)| (item, category))
                .collect(),
            rune_arts: items
                .iter()
                .filter(|&&(.., art)| art != 0)
                .map(|&(item, _, art)| (item, art))
                .collect(),
            records: HashMap::new(),
            prices: HashMap::new(),
            glittering: std::collections::HashSet::new(),
            parents: HashMap::new(),
            effects: HashMap::new(),
            requirements: HashMap::new(),
            worths: opensacred_rules::trade::worth::Prices::of(None),
            weapon_lists: Vec::new(),
            set_names: HashMap::new(),
            set_numbers: HashMap::new(),
            switches: Vec::new(),
            switch_of: HashMap::new(),
            set_pieces: HashMap::new(),
        }
    }

    /// Sets each `(item, kind)`'s weapon kind (`Weapon.pak +0x1E`), for other modules' tests.
    #[cfg(test)]
    pub(crate) fn with_weapon_kinds(mut self, kinds: &[(u32, u8)]) -> Self {
        for &(item, kind) in kinds {
            self.records
                .insert(item, (0, kind, fight::ItemValues::default()));
        }
        self
    }

    /// Sets each `(item, word)`'s flags word (`Weapon.pak +0x84..+0x87`), for other modules' tests.
    #[cfg(test)]
    pub(crate) fn with_record_words(mut self, words: &[(u32, u32)]) -> Self {
        for &(item, word) in words {
            self.records
                .insert(item, (word, 0, fight::ItemValues::default()));
        }
        self
    }

    /// Marks each `item` as belonging to a set, for other modules' tests.
    #[cfg(test)]
    pub(crate) fn with_set_items(mut self, items: &[u32]) -> Self {
        for &item in items {
            self.set_names.insert(item, 1);
        }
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
        let worths = opensacred_rules::trade::worth::Prices::of(balance);
        let weapon_lists = balance
            .map(|balance| {
                balance
                    .item_lists
                    .iter()
                    .map(|list| (list.key, list.items.clone()))
                    .collect()
            })
            .unwrap_or_default();
        let templates = fight::Templates::new(modifiers, weapons).with_balance(balance);
        // The runes that the drops draw from (#1183), none from assets made before them.
        let runes: Vec<u32> = shared
            .tables
            .runes()
            .map(<[u32]>::to_vec)
            .unwrap_or_else(|e| {
                warn!("drops: {e}; no runes drop");
                Vec::new()
            });
        let catalogue = Catalogue::new(items, weapons, sets, &templates).with_runes(runes);
        let set_names = sets
            .iter()
            .flat_map(|set| {
                set.items
                    .into_iter()
                    .filter(|&item| item != 0)
                    .map(move |item| (item, set.hash & 0x7FFF_FFFF))
            })
            .collect();
        // The classes' variants (#1516), none from assets made before them.
        let switches: Vec<Vec<[u32; 2]>> = shared
            .tables
            .armour_switches()
            .map(<[Vec<[u32; 2]>]>::to_vec)
            .unwrap_or_else(|e| {
                warn!("drops: {e}; no item has a class's variant");
                Vec::new()
            });
        let switch_of: HashMap<u32, u16> = switches
            .iter()
            .enumerate()
            .flat_map(|(group, pairs)| {
                let group = u16::try_from(group).unwrap_or(0);
                pairs.iter().map(move |&[_, variant]| (variant, group))
            })
            .collect();
        // Each type's group of the classes' variants, a fixed item's its root's (`0x43CA20`, as
        // `Self::asks` finds it), which the drops' use's test asks (#3091).
        let takers = weapons
            .iter()
            .filter_map(|weapon| {
                let item = weapon.id;
                let fixed = (2000..=2999).contains(&item) || (6500..=7999).contains(&item);
                let switched = if fixed {
                    catalogue.slot(item).unwrap_or(item)
                } else {
                    item
                };
                let group = switch_of.get(&switched).copied()?;
                let category = catalogue.category(item)?;
                let takers = opensacred_rules::equipment::takers_of(category, group, &switches)?;
                Some((item, takers))
            })
            .collect();
        let catalogue = catalogue.with_takers(takers);
        let set_numbers = sets
            .iter()
            .filter(|set| set.bytes[1] != 0)
            .flat_map(|set| {
                set.items
                    .into_iter()
                    .filter(|&item| item != 0)
                    .map(move |item| (item, set.bytes[1]))
            })
            .collect();
        let set_pieces = sets
            .iter()
            .filter(|set| set.bytes[1] != 0)
            .map(|set| {
                let pieces = set.items.into_iter().filter(|&item| item != 0).collect();
                (set.bytes[1], pieces)
            })
            .collect();
        let models = npcs::model_files(assets)?;
        let textures = npcs::texture_files(assets)?;
        let glittering = items
            .iter()
            .filter(|item| item.subclass & GLITTERS != 0)
            .map(|item| item.slot)
            .collect();
        let parents = weapons
            .iter()
            .filter(|weapon| weapon.parent != 0)
            .map(|weapon| (weapon.id, weapon.parent))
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
        // The items' sizes and poses in the backpack by their types' `Weapon.pak` records
        // (`0x428D60`, `0x434270`).
        let records: HashMap<u32, &opensacred_data::tables::Weapon> =
            weapons.iter().map(|weapon| (weapon.id, weapon)).collect();
        let sizes = items
            .iter()
            .map(|item| {
                let record = records
                    .get(&item.slot)
                    .map_or([0; 2], |weapon| [weapon.bytes_1c[0], weapon.bytes_1c[1]]);
                let category = item.words_14[6].to_le_bytes()[2];
                (
                    item.slot,
                    opensacred_rules::inventory::size(item.slot, record, category),
                )
            })
            .collect();
        // Each record's price its worth, as the client works it out anew as it loads the types
        // (`0x5D3AB0` at `0x425B2C`, #1621): the file's but for 8 records.
        let prices = records
            .iter()
            .map(|(&id, weapon)| {
                let word = |k: usize| u32::from(weapon.words_84.get(k).copied().unwrap_or(0));
                let values = fight::ItemValues::of_record(&weapon.words_84);
                let item = opensacred_rules::trade::worth::Item {
                    item: id,
                    category: catalogue.category(id).unwrap_or(0),
                    values: &values,
                    flags: word(0) | word(1) << 16,
                    price: i64::from(word(2) | word(3) << 16),
                };
                (id, opensacred_rules::trade::worth::worth(&worths, &item))
            })
            .collect();
        // Each record's values at its template's scale (`0x42CA70`, after the chain of parents),
        // by which the client works out its level as it loads the types (`0x5D3AB0` at
        // `0x425AEB`, #2743) and the pace's slowing reads.
        let used = records
            .iter()
            .map(|(&id, weapon)| {
                let word = |k: usize| u32::from(weapon.words_84.get(k).copied().unwrap_or(0));
                (
                    id,
                    (
                        word(0) | word(1) << 16,
                        weapon.bytes_1c[2],
                        fight::ItemValues {
                            scale: templates.scale(id),
                            ..fight::ItemValues::of_record(&weapon.words_84)
                        },
                    ),
                )
            })
            .collect();
        let requirements = records
            .iter()
            .map(|(&id, weapon)| {
                let bytes = |k: usize| weapon.words_84.get(k).copied().unwrap_or(0).to_le_bytes();
                let [a, b] = bytes(8);
                let [c, d] = bytes(9);
                let [e, f] = bytes(10);
                let [g, h] = bytes(11);
                (id, [a, b, c, d, e, f, g, h])
            })
            .collect();
        let rune_arts = items
            .iter()
            .filter_map(|item| {
                let art = u16::try_from(item.words_58[4] >> 16).ok()?;
                (art != 0).then_some((item.slot, art))
            })
            .collect();
        let categories = items
            .iter()
            .map(|item| (item.slot, item.words_14[6].to_le_bytes()[2]))
            .collect();
        let poses = records
            .iter()
            .map(|(&id, weapon)| {
                let [scale, a, b, c, first] = weapon.floats_00;
                (
                    id,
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
        let in_slot = records
            .iter()
            .map(|(&id, weapon)| {
                let [width, height, ..] = weapon.bytes_1c;
                let [x, y, ..] = weapon.bytes_14.map(|byte| f32::from(byte.cast_signed()));
                (
                    id,
                    Vec2::new(
                        f32::from(width) * 16.0 - x + 2.0,
                        f32::from(height) * 16.0 - y + 5.0,
                    ),
                )
            })
            .collect();
        Ok(Self {
            // The bosses' drops by their type (#2269), none from assets converted before them.
            rules: Rules::of(balance)
                .with_bosses(shared.tables.boss_drops().unwrap_or_default(), balance),
            catalogue,
            templates,
            looks,
            sizes,
            poses,
            in_slot,
            categories,
            rune_arts,
            records: used,
            requirements,
            worths,
            set_names,
            set_numbers,
            switches,
            switch_of,
            set_pieces,
            weapon_lists,
            prices,
            glittering,
            parents,
            effects,
        })
    }

    /// The key of the name that the item maker gave `dropped`, where it made it, of the names
    /// that `texts` holds a text for (`opensacred_rules::drops::name`, `0x5C3130`; #1424): the
    /// words of its quality, its element, its class and its bonuses, else its family's.
    pub fn made_name(&self, texts: &Texts, dropped: &Dropped) -> Option<String> {
        drops::name(
            dropped,
            (&self.rules, &self.catalogue, &self.templates),
            |key| texts.named(key).is_some_and(|text| !text.is_empty()),
        )
    }

    /// Whether an item of the type `item` glitters lying on the ground, by its derived type's
    /// root's record.
    pub fn glitters(&self, item: u32) -> bool {
        let slot = self.catalogue.slot(item).unwrap_or(item);
        self.glittering.contains(&item) || self.glittering.contains(&slot)
    }

    /// What the model of an item of the type `item` draws of its own
    /// (`opensacred_rules::particles::own_glows`, `0x5BEE90`): by its own weapon record's parent,
    /// and by the effect of its entry, its derived type's root's.
    pub fn own_glows(&self, item: u32) -> opensacred_rules::particles::OwnGlows {
        let slot = self.catalogue.slot(item).unwrap_or(item);
        opensacred_rules::particles::own_glows(
            item,
            self.parents.get(&item).copied().unwrap_or(0),
            self.effects.get(&slot).copied(),
        )
    }

    /// The values of `dropped` of its own, its sockets' items' shares left out: its maker's where
    /// it gave it some, else its type's record's, of its type's category.
    pub fn own_values(&self, dropped: &Dropped) -> fight::ItemValues {
        let slot = self.catalogue.slot(dropped.item).unwrap_or(dropped.item);
        let record = self
            .records
            .get(&dropped.item)
            .or_else(|| self.records.get(&slot))
            .map(|&(_, _, values)| values)
            .unwrap_or_default();
        fight::ItemValues {
            class: self.category(dropped.item),
            ..dropped.values.unwrap_or(record)
        }
    }

    /// An item of the type `item` that a creature held in its hand, its values `values` made at
    /// its level `level` (`npcs::Arms`), as the cursor takes it off a hireling (#1771): of its
    /// kind, at that level by the item maker's key 0 where it has values, else as its type is.
    pub fn held_item(&self, item: u32, level: u32, values: Option<fight::ItemValues>) -> Dropped {
        let made = values.is_some();
        Dropped {
            kind: self.catalogue.kind(item).unwrap_or(Kind::Other),
            item,
            level: if made { level.max(1) } else { 0 },
            key: 0,
            quality: if made { 14 } else { 0 },
            amount: 1,
            values,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        }
    }

    /// An item of the type `item` as its type's record holds it, made by no item maker: a
    /// script's item (#2743), as the commands `item --plain` and `wear` make one (#4110); none
    /// where the tables know no such type.
    pub fn plain(&self, item: u32) -> Option<Dropped> {
        let known = self.catalogue.kind(item).is_some() || self.categories.contains_key(&item);
        known.then(|| Dropped {
            key: PLAIN_KEY,
            ..self.held_item(item, 0, None)
        })
    }

    /// The values of `dropped` that its wearer's fight takes (#1290): its own
    /// ([`Self::own_values`]) with what the items in its sockets add (#1661, `0x5BFB60`).
    pub fn values(&self, dropped: &Dropped) -> fight::ItemValues {
        opensacred_rules::smith::with_sockets(&self.own_values(dropped), &dropped.socketed)
    }

    /// Puts `socket` into the next empty socket of `item` by a smith of tier `tier` (`0x5BFF60`,
    /// #1661): `socket` given back where it is refused, `item`'s sockets all filled or `socket`
    /// going into none.
    pub fn fill(&self, item: &mut Dropped, socket: Dropped, tier: u8) -> Option<Dropped> {
        let kinds = self.own_values(item).sockets;
        let values = self.values(&socket);
        let category = self.category(socket.item);
        opensacred_rules::smith::fill(item, &kinds, (socket, values, category), tier)
    }

    /// How many sockets `dropped` has, of a kind other than 0 among its eight (`0x5BE9C0`).
    pub fn sockets(&self, dropped: &Dropped) -> usize {
        self.own_values(dropped)
            .sockets
            .iter()
            .filter(|&&kind| kind != 0)
            .count()
    }

    /// The highest level of the items in the sockets of `dropped`, each of its values as it went
    /// in (`0x5D3AB0` with the item's object, which works them out anew of their records); 0
    /// with its sockets empty. An item's level is at least it (#1661).
    pub fn sockets_level(&self, dropped: &Dropped, rules: &opensacred_rules::fight::Rules) -> u32 {
        dropped
            .socketed
            .iter()
            .map(|socket| opensacred_rules::fight::item_level(&socket.values, rules))
            .max()
            .unwrap_or(0)
    }

    /// Whether the level of `dropped` and the level it asks are worked out of its values: a made
    /// item's or one whose sockets hold items, else every type's that the client works out as it
    /// loads the types (`opensacred_rules::equipment::worked_out`, #2743).
    fn worked_out(&self, dropped: &Dropped) -> bool {
        dropped.values.is_some()
            || !dropped.socketed.is_empty()
            || opensacred_rules::equipment::worked_out(dropped.item, self.category(dropped.item))
    }

    /// The level of `dropped`, its object's `+0x131` (its record's `+0x19`), which its tooltip
    /// tells and the Dwarf's check of the smithing takes (`0x5C8E90`): a made item's by its own
    /// values (`0x5D3AB0` at `0x5D56FA`), another's by its record's values at its template's
    /// scale, as the client works them out as it loads the types (seen: the set 1's arm
    /// protectors 4050 of the level 9, #1701; the sword 1712 of the level 30, #1709; the sword
    /// 1764 of 29 and the shield 1202 of 10, #2743), a potion's, a book's and a gold pile's as its
    /// file holds it; with its sockets filled, at least theirs (`0x5C0810`, #1661).
    pub(crate) fn item_level(
        &self,
        dropped: &Dropped,
        rules: &opensacred_rules::fight::Rules,
    ) -> u32 {
        let own = if self.worked_out(dropped) {
            opensacred_rules::fight::item_level(&self.own_values(dropped), rules)
        } else {
            u32::from(self.record_of(dropped).level)
        };
        own.max(self.sockets_level(dropped, rules))
    }

    /// The level that `dropped` asks of the hero that would use it, its object's `+0x14`, which the
    /// use's test weighs (`0x5BEB30`) and its tooltip tells, the one of the other (#2742): of its
    /// level ([`Self::item_level`], `0x5D3AB0`, #1303; seen: the sword 1712 of the level 30 asked
    /// 22, #1709; the sword 1764 asked 21 and the shield 1202 asked 6 where their files hold 5 and
    /// 1, #2743), a potion's, a book's and a gold pile's as its file holds it.
    pub(crate) fn asked_level(
        &self,
        dropped: &Dropped,
        rules: &opensacred_rules::fight::Rules,
    ) -> u32 {
        if self.worked_out(dropped) {
            opensacred_rules::equipment::asked_level(self.item_level(dropped, rules))
        } else {
            u32::from(self.record_of(dropped).asked)
        }
    }

    /// What `dropped` asks of the hero that would use it (#1288): the classes' bits of its record
    /// as the tooltip tells them, a made item's its maker's ([`Self::record_of`], #2266), its
    /// type's weapon's kind, its category, the level it asks as its tooltip tells it
    /// ([`Self::asked_level`], #2742), the attributes that its type's record asks, the skill that
    /// the tooltip tells at its level (#2410), and the group of its class's variants (#1516), a
    /// fixed item's (the types 2000 to 2999 and 6500 to 7999) its root's (`0x43CA20`).
    pub fn asks(
        &self,
        dropped: &Dropped,
        rules: &opensacred_rules::fight::Rules,
    ) -> opensacred_rules::equipment::Asks {
        let slot = self.catalogue.slot(dropped.item).unwrap_or(dropped.item);
        let kind = self
            .records
            .get(&dropped.item)
            .or_else(|| self.records.get(&slot))
            .map_or(0, |&(_, kind, _)| kind);
        let record = self.record_of(dropped);
        let [strength, dexterity, charisma, endurance, ..] = self.record(dropped.item).requirements;
        let [.., skill, skill_level] = record.requirements;
        let fixed = (2000..=2999).contains(&dropped.item) || (6500..=7999).contains(&dropped.item);
        let switched = if fixed { slot } else { dropped.item };
        opensacred_rules::equipment::Asks {
            item: dropped.item,
            category: self.category(dropped.item),
            kind,
            classes: record.word,
            level: self.asked_level(dropped, rules),
            attributes: [strength, dexterity, charisma, endurance],
            skill: [skill, skill_level],
            takers: opensacred_rules::equipment::takers_of(
                self.category(dropped.item),
                self.switch_of.get(&switched).copied().unwrap_or(0),
                &self.switches,
            ),
        }
    }

    /// The price of `dropped` that the trade goes by (`0x5BEC70`, #1621): its record's `+0x08`
    /// ([`Self::worth`]) and its sockets' items' (#1661).
    pub fn trade_price(&self, dropped: &Dropped) -> i64 {
        let sockets: i64 = dropped
            .socketed
            .iter()
            .map(|socket| self.trade_price(&socket.item))
            .sum();
        self.worth(dropped) + sockets
    }

    /// The worth of `dropped` that its record keeps (`+0x08`), which the smith's price takes
    /// (`0x6A2B20`, #1662): the worth of its values with its sockets' (`0x5D3AB0` as the item
    /// maker or the socket's filling `0x5C0810` calls it), a made item's quality its maker's
    /// quality pass's (#2267) and its difficulty its maker's (#2807); its type's price otherwise,
    /// its record's worth.
    pub fn worth(&self, dropped: &Dropped) -> i64 {
        let record = self.record(dropped.item);
        if dropped.values.is_none() && dropped.socketed.is_empty() {
            return record.price;
        }
        let values = self.values(dropped);
        opensacred_rules::trade::worth::worth(
            &self.worths,
            &opensacred_rules::trade::worth::Item {
                item: dropped.item,
                category: self.category(dropped.item),
                values: &values,
                // A made item's quality as its maker's quality pass gave it (#2267), and the
                // difficulty it was made on (#2807).
                flags: (record.word & CLASS_BITS)
                    | (u32::from(values.quality) << 16)
                    | (u32::from(values.difficulty) << 24),
                price: record.price,
            },
        )
    }

    /// The scale of the type `item`'s template, 0 without one, which the estimate of its level
    /// takes (`fight::item_level`, #1701).
    pub(crate) fn template_scale(&self, item: u32) -> u32 {
        self.templates.scale(item)
    }

    /// The `global.res` id of the name of the set whose piece the type `item` is, none of a type
    /// of no set (`SetName<n>`, the set's number `n` at its pieces' `Weapon.pak +0x23`; #1700).
    pub(crate) fn set_name(&self, item: u32) -> Option<u32> {
        self.set_names.get(&item).copied()
    }

    /// The number of the set whose piece `item` is, none for an item of no set (#1727).
    pub(crate) fn set_of(&self, item: u32) -> Option<u8> {
        self.set_numbers.get(&item).copied()
    }

    /// The types of the set `set`'s pieces, in its record's order, none of a set of no record
    /// (#1670).
    pub(crate) fn set_pieces(&self, set: u8) -> Vec<u32> {
        self.set_pieces.get(&set).cloned().unwrap_or_default()
    }

    /// What a tooltip tells of `dropped`'s record, and what the use's test weighs (#2410): its
    /// type's ([`Self::record`]) with a made item's own classes (the item's `+0x04` that its
    /// maker worked out, #2266), the difficulty it was made on (its bits 24 to 27, #2807) and the
    /// skill it asks of its own values (`+0x1A`, `+0x1B`: its record's, or what its maker's
    /// triples wrote), as the original's tooltip (`0x5C12F0`,
    /// `0x5C14C0`) and its test (`0x54ABE0`) read the item's own record at `+0x118`; the skill
    /// with its level raised to the highest of its sockets' items' (`0x5BFF60`, #1661), and each
    /// attribute it asks to the highest of theirs, as the tooltip merges their records into its
    /// own (`0x5C4220`, #1691). The attributes' bytes that `0x5BFF60` raises too, `0x5D3AB0`
    /// clears again as the filling ends (`0x5C0810`), and the level asked follows the levels
    /// ([`Self::asks`]).
    pub(crate) fn record_of(&self, dropped: &Dropped) -> Record {
        let mut record = self.record(dropped.item);
        if let Some(values) = dropped.values {
            // An old save's value of none keeps its type's record's (#2266).
            if values.classes != 0 {
                record.word = (record.word & !OWN_CLASSES) | (values.classes & OWN_CLASSES);
            }
            if values.skill != [0, 0] {
                [record.requirements[4], record.requirements[5]] = values.skill;
            }
            // The difficulty it was made on, whose icon its tooltip shows (#2807).
            if values.difficulty != 0 {
                record.word = (record.word & !DIFFICULTY_BITS)
                    | (u32::from(values.difficulty) << 24 & DIFFICULTY_BITS);
            }
        }
        for socket in &dropped.socketed {
            let asked = self.record(socket.item.item).requirements;
            for (own, other) in record.requirements.iter_mut().zip(asked).take(4) {
                *own = (*own).max(other);
            }
            let [.., skill, level] = asked;
            if level > record.requirements[5] {
                record.requirements[4] = skill;
                record.requirements[5] = level;
            }
        }
        record
    }

    /// What a tooltip tells of the type `item`'s record, of its derived type's root (#1273).
    pub(crate) fn record(&self, item: u32) -> Record {
        let slot = self.catalogue.slot(item).unwrap_or(item);
        let of = |item: u32| {
            let (word, kind, _) = self.records.get(&item)?;
            let [
                asked,
                strength,
                dexterity,
                charisma,
                endurance,
                level,
                skill,
                skill_level,
            ] = self.requirements.get(&item).copied().unwrap_or_default();
            Some(Record {
                word: *word,
                kind: *kind,
                parent: self.parents.get(&item).copied().unwrap_or(0),
                asked,
                level,
                requirements: [strength, dexterity, charisma, endurance, skill, skill_level],
                price: self.prices.get(&item).copied().unwrap_or_default(),
            })
        };
        of(item).or_else(|| of(slot)).unwrap_or_default()
    }

    /// The category of an item of the type `item` (`items.pak +0x2E`, `0x426220`), of its derived
    /// type's root; 0 for a type of none.
    pub fn category(&self, item: u32) -> u8 {
        let slot = self.catalogue.slot(item).unwrap_or(item);
        self.categories
            .get(&item)
            .or_else(|| self.categories.get(&slot))
            .copied()
            .unwrap_or(0)
    }

    /// The combat art that a rune of the type `item` teaches, of its derived type's root
    /// (`0x43AF10`); none for a type of no art.
    pub fn rune_art(&self, item: u32) -> Option<u16> {
        let slot = self.catalogue.slot(item).unwrap_or(item);
        self.rune_arts
            .get(&item)
            .or_else(|| self.rune_arts.get(&slot))
            .copied()
    }

    /// The size in the backpack's cells of an item of the type `item` (`0x428D60`), of its
    /// derived type's root (#596); 1 × 1 for a type of none.
    pub fn size(&self, item: u32) -> (u8, u8) {
        let slot = self.catalogue.slot(item).unwrap_or(item);
        self.sizes
            .get(&item)
            .or_else(|| self.sizes.get(&slot))
            .copied()
            .unwrap_or((1, 1))
    }

    /// The weapon's kind of an item of the type `item` (`Weapon.pak +0x1E`), by which its hands go
    /// (`0x5CEC00`, #1349), of its derived type's root; 0 for a type of no record.
    pub fn weapon_kind(&self, item: u32) -> u8 {
        let slot = self.catalogue.slot(item).unwrap_or(item);
        self.records
            .get(&item)
            .or_else(|| self.records.get(&slot))
            .map_or(0, |&(_, kind, _)| kind)
    }

    /// The type by which a weapon of the type `item` is told a fist weapon: its record's parent
    /// where it has one, else `item` ([`opensacred_rules::sets::grip_type`]).
    pub fn grip_type(&self, item: u32) -> u32 {
        opensacred_rules::sets::grip_type(item, self.parents.get(&item).copied().unwrap_or(0))
    }

    /// Where the model of an item of the type `item` lies in a weapon set's slot of the bar, from
    /// the slot's corner (`0x434480`), of its derived type's root; the corner for a type of no
    /// record.
    pub fn in_slot(&self, item: u32) -> Vec2 {
        let slot = self.catalogue.slot(item).unwrap_or(item);
        self.in_slot
            .get(&item)
            .or_else(|| self.in_slot.get(&slot))
            .copied()
            .unwrap_or(Vec2::ZERO)
    }

    /// The model, the texture and the backpack's pose of an item of the type `item`, of its
    /// derived type's root.
    pub fn look(&self, item: u32) -> Option<(&str, Option<&str>, Pose)> {
        let slot = self.catalogue.slot(item).unwrap_or(item);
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

    /// The item types to choose from, which the creatures' weapons are chosen anew from too
    /// (`npcs`, #1217).
    pub(crate) fn catalogue(&self) -> &Catalogue {
        &self.catalogue
    }

    /// The price of an item of type `item`, its record's (`+0x08`); 600, the default of
    /// `0x5D3AB0`, for a type without a record.
    pub(crate) fn price(&self, item: u32) -> i64 {
        self.prices.get(&item).copied().unwrap_or(DEFAULT_PRICE)
    }

    /// The items' tables as a merchant's stock takes them (#1618): the catalogue, the templates
    /// and the items' sizes, and the sockets' rules with the difficulty `difficulty` (#1660).
    pub(crate) fn supply(
        &self,
        difficulty: drops::Difficulty,
    ) -> opensacred_rules::trade::stock::Tables<'_, impl Fn(u32) -> (u8, u8) + '_> {
        opensacred_rules::trade::stock::Tables {
            catalogue: &self.catalogue,
            templates: &self.templates,
            size: |item| self.size(item),
            sockets: self.rules.sockets(),
            difficulty,
        }
    }

    /// The balance's lists of the weapon skills' weapons, by their skills.
    pub(crate) fn weapon_lists(&self) -> &[(u32, Vec<u32>)] {
        &self.weapon_lists
    }

    /// The drops' balance's values, which the quests' rewards take too (`rewards`, #1386).
    pub(crate) fn rules(&self) -> &Rules {
        &self.rules
    }
}

/// The tables being read, at the start, off the main thread.
#[derive(Resource)]
struct Reading(Task<Result<Tables>>);

/// The rolls of the drops and their flights.
#[derive(Resource)]
pub(crate) struct Dice(pub(crate) Rng);

/// The creatures that made the last jewel and the last rune, each of which makes no other until
/// another creature makes one (#610, #1183).
#[derive(Resource, Default)]
struct LastJewel(drops::LastJewel);

/// The survival counter, in seconds: the time the hero has stood in its fight stance since its
/// last death, which the survival bonus, a kill's bonus, a container's key and the level of a
/// script's creature read in whole minutes, as the original's statistics' counter `+0x570C`
/// (docs/re/questbook.md, "The statistics' book"; #3785): it counts while a hostile is in the
/// fight's reach of the hero ([`survive`]), the hero's fall clears it, a save keeps it. It counts
/// the world's time whole, where the original adds each frame's milliseconds truncated
/// (docs/decisions/fight.md, "Survival counter by the world's time").
#[derive(Resource, Default)]
pub(crate) struct Survival(f32);

impl Survival {
    /// The counter of a save (`saves`), in seconds.
    pub(crate) fn of(seconds: f32) -> Self {
        Self(seconds)
    }

    /// The seconds counted, as a save keeps them.
    pub(crate) fn seconds(&self) -> f32 {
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

/// A drop: what it is, and whether it rests on the ground.
#[derive(Component, Clone, Debug)]
pub struct Lying {
    pub dropped: Dropped,
    pub resting: bool,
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

/// What the hero is to the drops, if it lives: its type, its level and its skills.
fn hero_of(base: &fight::Base, health: &fight::Health, level: u32) -> Option<Hero> {
    (health.current > 0).then(|| hero(base, level))
}

/// What the hero of the values `base` at the level `level` is to the choice of an item's type:
/// its type, its level and its skills.
pub(crate) fn hero(base: &fight::Base, level: u32) -> Hero {
    Hero {
        creature: base.id,
        level,
        skills: fight::skills(base, level, true),
        ..Hero::default()
    }
}

/// Gives `hero` the runes it carries in `pack` and stores in the town `chest` (`0x5DEBC0`,
/// `0x5DEC90`) and its arts' levels of `arts`, by which a rune's chance goes (`0x5598B0`,
/// `0x5595A0`), and the types it wears.
pub(crate) fn carrying(
    hero: &mut Hero,
    (pack, chest): (&crate::pickup::Pack, Option<&crate::town_stash::Chest>),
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
    // The types it wears, which weigh the choice of a set's piece (#2268).
    hero.worn = pack
        .worn
        .iter()
        .flatten()
        .map(|(_, dropped)| dropped.item)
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
    drops::contained(
        (&tables.catalogue, &tables.templates),
        (tables.rules.sockets(), difficulty),
        (item, level, key),
        &mut dice.0,
    )
}

/// The bonus that the hero holding `holding` gives the quality keys of a container's items after
/// the survival counter `played` (`opensacred_rules::drops::Rules::opener_bonus`, `0x5D57C0`,
/// #2858): of its whole minutes and its luck.
pub(crate) fn opener_bonus(
    tables: &Tables,
    played: &Survival,
    (holding, combat): (Option<&fight::Holding>, Option<&fight::Combat>),
) -> Option<u32> {
    let (luck, _) = luck_of(holding, combat);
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

/// Why a creature drops nothing as it dies (docs/re/items.md, "Who drops"), or `None` when it
/// drops: not hostile to the hero, of the types 71 or 75; the hero dead.
fn kept(mind: &ai::Mind, hero: Option<&Hero>) -> Option<&'static str> {
    if hero.is_none() {
        Some("the hero is dead")
    } else if !mind.hostile() {
        Some("not hostile to the hero")
    } else if drops::never_drops(mind.creature) {
        Some("of a type that drops nothing")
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

/// The luck of the hero of `holding` and `combat`, 100 plus its items' effect 840 raised by its
/// sets in turn (`0x564A60`, `opensacred_rules::fight::items_luck`, `set_bonuses::Stats::luck`,
/// #1727), and whether its kills drop set 22's potions.
fn luck_of(holding: Option<&fight::Holding>, combat: Option<&fight::Combat>) -> (f32, bool) {
    holding.map_or((LUCK, false), |holding| {
        let luck = opensacred_rules::fight::items_luck(&holding.0.items, attributes_of(combat));
        (holding.0.sets.luck(luck), holding.0.sets.potions())
    })
}

/// The alchemy of the hero of `holding` and `combat`, its items' effect 868, and the balance's
/// parameters of it in `rules` (#1802); none without the hero's items or the rules.
fn alchemy_of(
    (holding, combat): (Option<&fight::Holding>, Option<&fight::Combat>),
    rules: Option<&fight::Rules>,
) -> Option<(f32, [f32; 3])> {
    let (holding, rules) = (holding?, rules?);
    let value = opensacred_rules::fight::item_effect(
        &holding.0.items,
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
/// `heros` the hero's: the hero's own kill; else the kill of the hero's follower, hired or
/// summoned, which the original drops for (the hero's list `+0x39C`, `0x4FC900`; seen, #2804) as no
/// player's (no bonus of the survival counter or the luck) and of the follower's values, no greed
/// and no alchemy, the local hero's set 22 still counted (`0x559CA9`); none where another creature
/// killed it, which drops nothing (`0x533BA8`, #630).
fn killer(dies: &Dies, heros: Killer) -> Option<(bool, Killer)> {
    if !dies.by_creature {
        Some((true, heros))
    } else if dies.by_follower {
        let (_, (_, potions), _) = heros;
        Some((false, (0, (LUCK, potions), None)))
    } else {
        None
    }
}

/// A creature's death as its drops take it: its type, class, level, worth and rank, the hero,
/// the survival counter, its greed's `s` and its luck, on the game's difficulty.
fn death(
    entity: Entity,
    mind: &ai::Mind,
    health: &fight::Health,
    rank: fight::Rank,
    worth: &fight::Worth,
    hero: Hero,
    (played, (treasure, (luck, potions), alchemy), difficulty): (f32, Killer, drops::Difficulty),
) -> Death {
    Death {
        dead: Dead {
            id: entity.to_bits(),
            creature: mind.creature,
            class: mind.class,
            level: health.level,
            worth: worth.0[1],
            rank,
        },
        hero,
        kill: Kill {
            minutes: played / 60.0,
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
/// its texture, at the throw's height and turn.
fn throw(
    commands: &mut Commands,
    assets: &AssetServer,
    tables: &Tables,
    dice: &mut Rng,
    (at, level): (Vec3, Level),
    made: Vec<Dropped>,
) {
    for dropped in made {
        let flight = Flight::thrown(at.x, at.z, dice);
        lay(commands, (assets, tables), (flight, level, false), dropped);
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
    throw(commands, assets, tables, &mut dice.0, (at, level), made);
    types
}

/// The quality key of a plain item, of no pass (docs/re/items.md).
const PLAIN_KEY: u8 = 16;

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
) {
    let Some(tables) = tables else {
        return;
    };
    let Some(mut dropped) = drops::thrown(
        (&tables.catalogue, &tables.templates),
        (tables.rules.sockets(), drops::Difficulty::default()),
        (item, level, PLAIN_KEY, 1),
        &mut dice.0,
    ) else {
        return;
    };
    if values.is_some() {
        dropped.values = values;
    }
    let flight = Flight::disarmed([at.x, at.z, at.y / up(1.0)], &mut dice.0);
    lay(
        &mut commands,
        (&assets, &tables),
        (flight, floor, false),
        dropped,
    );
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
/// hero ([`fly`]). It jumps once a take, where the original's take runs again as the clip goes on
/// and starts it anew (**hypothesis**, docs/re/items.md, "Without room").
fn jump(
    mut commands: Commands,
    mut jumps: MessageReader<Jump>,
    (heights, mut dice): (Option<Res<Heights>>, ResMut<Dice>),
    heroes: Query<&Body>,
    mut lying: Query<(&mut Lying, &Transform), Without<Flying>>,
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
        commands
            .entity(item)
            .remove::<models::Sinks>()
            .insert(Flying {
                flight,
                level,
                upright: drops::upright(lying.dropped.item),
                marked: true,
            });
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
    let mut entity = commands.spawn((transform, lying, DespawnOnExit(AppState::InGame)));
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
    entity.id()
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
    for (index, laid) in again.0.iter().enumerate() {
        let transform = Transform::from_translation(laid.at)
            .with_rotation(laid.turn)
            .with_scale(Vec3::splat(iso::MODEL_SCALE));
        let lying = Lying {
            dropped: laid.dropped.clone(),
            resting: laid.flight.is_none(),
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
        if let Some((flight, floor, marked)) = laid.flight {
            let level = heights
                .as_deref()
                .and_then(|heights| level_on(heights, laid.at, floor));
            commands.entity(entity).insert(Flying {
                flight,
                level,
                upright: drops::upright(laid.dropped.item),
                marked,
            });
        }
    }
    info!("drops: the save's {} drops laid again", again.0.len());
}

/// The level of the floor `floor` at `at`: the ground's for 0, else the floor of the building that
/// holds its cell, as the hero lands on one (`hero`).
fn level_on(heights: &Heights, at: Vec3, floor: u8) -> Level {
    if floor == 0 {
        return None;
    }
    let cell = crate::paths::cell_of(at.x, at.z);
    let floor = usize::from(floor);
    heights
        .building_on_floor(cell, floor)
        .and_then(|building| heights.floor_level(building, floor))
}

/// Drops `dropped` off the cursor at the centre of the cell `cell` on `level`
/// (`cEngine::dropItem`, `0x611620`): it rises from 60 over the ground on [`Flight::dropped`].
pub(crate) fn drop_at(
    commands: &mut Commands,
    (assets, tables, dice): (&AssetServer, &Tables, &mut Dice),
    (cell, level): ((i32, i32), Level),
    dropped: Dropped,
) -> Entity {
    let at = crate::paths::centre(cell);
    let flight = Flight::dropped(at.x, at.y, &mut dice.0);
    lay(commands, (assets, tables), (flight, level, false), dropped)
}

/// The line of the log of a creature's drops, a made item's sockets' kinds with it.
fn listed(made: &[Dropped]) -> String {
    made.iter()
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
    scripted: Option<Res<crate::scripts::ScriptDrops>>,
    (pack, chest, mut sounds, lying): (
        Res<crate::pickup::Pack>,
        Option<Res<crate::town_stash::Chest>>,
        MessageWriter<crate::sfx::Play>,
        Query<&Lying>,
    ),
) {
    let Ok((mind, health, rank, worth, transform, way, dies, stands_in)) =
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
    let treasure = heroes.iter().next().map_or(0, |(_, _, effects, _)| {
        treasure(effects, hero_arts.as_deref())
    });
    let luck = heroes
        .iter()
        .next()
        .map_or((LUCK, false), |(.., (holding, combat))| {
            luck_of(holding, combat)
        });
    let alchemy = heroes
        .iter()
        .next()
        .and_then(|(.., held)| alchemy_of(held, rules.as_deref()));
    let Some((by_player, killer)) = killer(dies, (treasure, luck, alchemy)) else {
        debug!("drops: {} drops nothing: a creature killed it", died.entity);
        return;
    };
    let hero = heroes
        .iter()
        .next()
        .and_then(|(base, health, ..)| hero_of(base, health, experience.level));
    if let Some(why) = kept(mind, hero.as_ref()) {
        debug!("drops: {} drops nothing: {why}", died.entity);
        return;
    }
    let Some(mut hero) = hero else {
        return;
    };
    carrying(
        &mut hero,
        (&pack, chest.as_deref()),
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
            played.0,
            killer,
            difficulty.map_or_else(Default::default, |difficulty| difficulty.0),
        ),
    );
    death.kill.by_player = by_player;
    // A doll lying in the world or carried keeps the Medusa and the troll from making another
    // (#2269; **hypothesis** that the object manager's scan counts the carried ones).
    death.doll = lying.iter().any(|lying| lying.dropped.item == DOLL)
        || pack.items.iter().any(|(_, dropped)| dropped.item == DOLL);
    // The scripts' drops of its type (`SetDrop`, #930).
    let scripted: Vec<(u32, u32)> = scripted
        .map(|scripted| scripted.0.of(mind.creature).collect())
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
            listed(&made)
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
            vec![dropped],
        );
    }
}

/// Flies each drop a frame on by the world's time, on the screen or off it (`0x44DFE0`;
/// docs/decisions/items.md, "Drops fly by the world's time"): it rises and falls about where it
/// was thrown, its velocity along the ground turning back at every frame as the original's
/// (#478), and lies at the height a creature stands at there; the gold piles and the runes stay
/// upright. The hero's marked item that lands out of its reach ([`out_of_reach`]) is moved to the
/// hero's point (`0x44F4D0`: `0x5FC8B0`, then `0x5FCCB0` with the hero's place), so that the hero
/// can pick it up; the original's network game leaves it where another player within 2,000 on its
/// level reaches it.
fn fly(
    mut commands: Commands,
    time: Res<Time>,
    (heights, crowd, passes): (
        Option<Res<Heights>>,
        Option<Res<crowd::Crowd>>,
        crate::hero::HeroPasses,
    ),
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
        flying.flight.step(dt, ground);
        transform.translation = world(flying.flight.at);
        transform.rotation = if flying.upright {
            Quat::IDENTITY
        } else {
            turn(flying.flight.angles)
        };
        if flying.flight.resting {
            lying.resting = true;
            if flying.marked
                && let Some((the_hero, hero, body)) = heroes.iter().next()
                && {
                    let pass = passes.of(the_hero);
                    let hero_level = body.level();
                    // Terrain/triggers alone on the item's cell (`0x4EBCA0`); creatures on the
                    // line stop it per the hero's step rules (`0x44F6C6`).
                    out_of_reach(
                        hero.translation.xz(),
                        transform.translation.xz(),
                        |cell| pass.open(&heights, cell, hero_level),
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
            }
            let at = transform.translation;
            debug!(
                "drops: {} lies at {:.0},{:.0},{:.0}",
                lying.dropped.item, at.x, at.y, at.z
            );
            // At rest, it sinks under a liquid's surface ([`put`], #3065).
            commands
                .entity(entity)
                .remove::<Flying>()
                .insert(models::Sinks);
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
        survival.0 += time.delta_secs();
    }
}

/// Clears the survival counter as the hero falls dead (`0x4246D0`, which counts the
/// resurrection too, at the death of a player's hero, `0x5335F1`).
fn clear(fallen: Query<(), Added<crate::hero::Fallen>>, mut survival: ResMut<Survival>) {
    if !fallen.is_empty() {
        survival.0 = 0.0;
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
        vec![dropped],
    );
    Ok(line)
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
    let hero = hero_of(base, hero_health, experience.level);
    let (entity, mind, health, rank, worth, transform, way) = creatures
        .iter()
        .filter(|(_, mind, ..)| mind.hostile())
        .min_by(|a, b| {
            let d = |t: &Transform| (t.translation - at.translation).length_squared();
            d(a.5).total_cmp(&d(b.5))
        })
        .ok_or("no hostile creature")?;
    if let Some(why) = kept(mind, hero.as_ref()) {
        return Ok(format!("creature {} drops nothing: {why}", mind.creature));
    }
    let hero = hero.ok_or("the hero is dead")?;
    let difficulty = difficulty.map_or_else(Default::default, |difficulty| difficulty.0);
    let death = death(
        entity,
        mind,
        health,
        rank.0,
        worth,
        hero,
        (played.0, (0, luck_of(holding, combat), None), difficulty),
    );
    let mut made = Vec::new();
    for _ in 0..times.0 {
        made.extend(drops::drops(
            &death,
            (&tables.rules, &tables.catalogue, &tables.templates),
            &[],
            &mut last.0,
            &mut dice.0,
        ));
    }
    let line = format!(
        "creature {} of level {} drops {} in {} deaths{}{}",
        mind.creature,
        health.level,
        made.len(),
        times.0,
        if made.is_empty() { "" } else { ": " },
        listed(&made)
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
            words,
            entries: Vec::new(),
        }];
        let templates = fight::Templates::new(&modifiers, &[]);
        let values = fight::ItemValues {
            scale: templates.scale(item),
            ..values
        };
        Tables {
            rules: Rules::of(None),
            catalogue: Catalogue::new(&[], &[], &[], &templates),
            templates,
            looks: HashMap::new(),
            sizes: HashMap::new(),
            poses: HashMap::new(),
            in_slot: HashMap::new(),
            categories: HashMap::from([(item, category)]),
            rune_arts: HashMap::new(),
            records: HashMap::from([(item, (word, 0, values))]),
            prices: HashMap::new(),
            glittering: std::collections::HashSet::new(),
            parents: HashMap::new(),
            effects: HashMap::new(),
            requirements: HashMap::from([(item, bytes)]),
            worths: opensacred_rules::trade::worth::Prices::of(None),
            weapon_lists: Vec::new(),
            set_names: HashMap::new(),
            set_numbers: HashMap::new(),
            switches: Vec::new(),
            switch_of: HashMap::new(),
            set_pieces: HashMap::new(),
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
        let flight = Flight::dropped(100.0, 30.0, &mut Rng::of(1, 2, 3));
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
        assert_eq!(kept(&mind(76, 0x1), Some(&hero)), None);
        assert_eq!(
            kept(&mind(76, 0), Some(&hero)),
            Some("not hostile to the hero")
        );
        assert_eq!(
            kept(&mind(71, 0x1), Some(&hero)),
            Some("of a type that drops nothing")
        );
        assert_eq!(kept(&mind(76, 0x1), None), Some("the hero is dead"));
        // A dead hero is no hero to the drops.
        let base = fight::Base::default();
        let dead = fight::Health {
            current: 0,
            most: 100,
            level: 1,
        };
        assert!(hero_of(&base, &dead, 1).is_none());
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
        tables.categories.insert(DAGGER, 5);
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
        carrying(&mut hero, (&pack, None), None, &tables);
        assert_eq!(hero.runes, 1);
        carrying(&mut hero, (&pack, Some(&chest)), None, &tables);
        assert_eq!(hero.runes, 3);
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
}
