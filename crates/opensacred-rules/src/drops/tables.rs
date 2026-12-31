//! Engine-free item tables, resolution, requirements, levels, sets and pricing
//! ([`ItemTables`], [`ItemRecord`], [`ItemTablesInput`]; docs/re/items.md, "The item maker
//! `0x5D5080`"; docs/re/trade.md; docs/re/inventory.md; docs/decisions/items.md,
//! "Emptied sockets keep their item's level", "Emptied sockets priced anew";
//! docs/decisions/interface.md, "Set names resolved from item_sets.ron hash").

use std::collections::{HashMap, HashSet};

use opensacred_data::tables::{
    ArmourSwitch, Balance, BossDrop, Item, ItemSet, TypeName, Weapon, WeaponModifier,
};

use super::{Catalogue, Difficulty, Dropped, Kind, RECATEGORISED, RUNES, Rules};
use crate::fight;

/// The classes' bits of a record's word `+0x04`, which a made item keeps of its type's except for
/// weapons, shields and rings (`0x5D5080`, docs/re/items.md, "The item maker `0x5D5080`").
const CLASS_BITS: u32 = 0x00C0_003F;

/// The bits of a record's word `+0x04` of the family (`Weapon.pak +0x85`, `0x5D5080`).
const FAMILY_BITS: u32 = 0x0000_FF00;

/// The bits of a record's word `+0x04` of the quality (`0x5D2E40`, `0x5D5080`).
const QUALITY_BITS: u32 = 0x000F_0000;

/// The bits of a record's word `+0x04` of the difficulty plus one that a made item was made on
/// (`0x5D5080`).
const DIFFICULTY_BITS: u32 = 0x0F00_0000;

/// The bits of a record's word `+0x04` that a made item holds of its own: the classes' and the bit
/// `0x40`, no class (`crate::fight::ItemValues::classes`).
const OWN_CLASSES: u32 = CLASS_BITS | crate::equipment::NO_CLASS;

/// The price of a type without a record (`0x5D3D36`, the default of `0x5D3AB0` for books of
/// category 16).
pub const DEFAULT_PRICE: i64 = 600;

/// The combat arts' runes' category (`items.pak +0x2E`), whose items the hero carries weigh
/// against a rune's drop (`0x5598B0`).
pub const RUNE_CATEGORY: u8 = RUNES;

/// The item maker's key of a plain item, made by no quality pass (`0x5D5080`).
pub const PLAIN_KEY: u8 = 16;

/// What a tooltip tells of an item's type (#1273): its record's word `+0x04` (its classes, its
/// quality and its difficulty), its weapon's kind and its record's parent, the level it asks and
/// its own (`+0x14`, `+0x19`, as the file holds them), its other requirements (the strength, the
/// dexterity, the charisma, the endurance, the skill and its level) and its price.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ItemRecord {
    /// Its record's flags word (`Weapon.pak +0x84..+0x87`: classes, family, quality, difficulty).
    pub word: u32,
    /// Its weapon's kind (`Weapon.pak +0x1E`), by which its hands go (`0x5CEC00`).
    pub kind: u8,
    /// Its weapon's record's parent (`Weapon.pak +0x24`), 0 for none, by which a fist weapon of
    /// a derived type is told ([`crate::sets::grip_type`]).
    pub parent: u32,
    /// The hero level it asks as the file holds it (`Weapon.pak +0x14`).
    pub asked: u8,
    /// Its own level as the file holds it (`Weapon.pak +0x19`).
    pub level: u8,
    /// Strength, dexterity, charisma, endurance, skill id and skill level (`+0x15..=+0x1B`).
    pub requirements: [u8; 6],
    /// Its base price (`Weapon.pak +0x88`, worked out by `0x5D3AB0` at load).
    pub price: i64,
}

/// The raw converted tables fed into [`ItemTables::new`].
#[derive(Clone, Copy, Debug, Default)]
pub struct ItemTablesInput<'a> {
    /// Records from `tables/items.ron`.
    pub items: &'a [Item],
    /// Records from `tables/weapons.ron`.
    pub weapons: &'a [Weapon],
    /// Records from `tables/item_sets.ron`.
    pub sets: &'a [ItemSet],
    /// Records from `tables/weapon_modifiers.ron`.
    pub modifiers: &'a [WeaponModifier],
    /// Optional `tables/balance.ron`.
    pub balance: Option<&'a Balance>,
    /// Drop-pool rune item ids from `tables/runes.ron`.
    pub runes: &'a [u32],
    /// Model type names from `tables/type_names.ron`.
    pub type_names: &'a [TypeName],
    /// Armour class-variant switch groups from `tables/armour_switches.ron`.
    pub switches: &'a [ArmourSwitch],
    /// Boss drop definitions from `tables/boss_drops.ron`.
    pub boss_drops: &'a [BossDrop],
}

/// The four lookup maps built from `tables/item_sets.ron`.
type SetMaps = (
    HashMap<u32, u32>,
    HashMap<u8, u32>,
    HashMap<u32, u8>,
    HashMap<u8, Vec<u32>>,
);

/// Engine-free item tables: drop rules, item catalogue, templates, sizes, categories, rune arts,
/// name keys, weapon records, requirements, worths, sets and class-variant switches.
#[derive(Clone, Debug)]
pub struct ItemTables {
    /// Balance drop rules and boss drops.
    pub rules: Rules,
    /// Item catalogue for type selection and slot resolution.
    pub catalogue: Catalogue,
    /// Item-maker modifier templates.
    pub templates: fight::Templates,
    /// Each item slot's backpack footprint `(width, height)` (`0x428D60`).
    pub sizes: HashMap<u32, (u8, u8)>,
    /// Each item slot's category (`items.pak +0x2E`, with `RECATEGORISED` applied).
    pub categories: HashMap<u32, u8>,
    /// The combat art that each rune teaches (`items.pak +0x6A`, `0x43AF10`).
    pub rune_arts: HashMap<u32, u16>,
    /// Each slot's `items.pak +0x20` name key (`Item::words_14[3]`, `0x428830`), stored verbatim
    /// including explicit `0` entries (such as upgrades `8000..=8047`) so they stay blank in smith
    /// views rather than falling back to a parent key.
    pub name_keys: HashMap<u32, u32>,
    /// Each type's record's classes' bits (`+0x04`), weapon's kind (`+0x1E`) and values, which
    /// the use's test asks (#1288).
    pub records: HashMap<u32, (u32, u8, fight::ItemValues)>,
    /// Each type's base price worked out at load (`0x5D3AB0`).
    pub prices: HashMap<u32, i64>,
    /// The item slots that pass the element-stone predicate (`0x428680`,
    /// [`Item::is_element_stone`]), routing into main quest items on pick-up and passing every
    /// collect mode.
    pub element_stones: HashSet<u32>,
    /// Each weapon's record's parent (`Weapon.pak +0x24`).
    pub parents: HashMap<u32, u32>,
    /// Each type's record's bytes `+0x14` to `+0x1B` as the file holds them: asked level,
    /// strength, dexterity, charisma, endurance, own level, skill and skill level.
    pub requirements: HashMap<u32, [u8; 8]>,
    /// The balance's prices of the items' values, by which a made item's worth goes (#1621).
    pub worths: crate::trade::worth::Prices,
    /// The balance's lists of the weapon skills' weapons (its tail's sixth table), of which a
    /// merchant offers one (#1618).
    pub weapon_lists: Vec<(u32, Vec<u32>)>,
    /// The `global.res` id of the name of each set's piece's set, by the piece's type (`sets.bin`,
    /// its hash's low 31 bits; #1700).
    pub set_names: HashMap<u32, u32>,
    /// The `global.res` id of each set's name, by its set number (`sets.bin`, its hash's low 31
    /// bits).
    pub set_hashes: HashMap<u8, u32>,
    /// The number of each set's piece's set, by the piece's type (`sets.bin`'s byte 1, which the
    /// loader `0x42C3E0` writes to the piece's `Weapon.pak +0x23`; #1727).
    pub set_numbers: HashMap<u32, u8>,
    /// The groups of the items' classes' variants (`bin/Rust.bin`, #1516).
    pub switches: Vec<ArmourSwitch>,
    /// Each variant's group, the last that lists it, as the loader gives it `+0x74` (`0x42FAB0`).
    pub switch_of: HashMap<u32, u16>,
    /// Each set's pieces' types by its number, in its record's order, which the list of the sets
    /// worn names (`0x571710`'s text, #1670).
    pub set_pieces: HashMap<u8, Vec<u32>>,
}

impl Default for ItemTables {
    fn default() -> Self {
        Self::new(ItemTablesInput::default())
    }
}

impl ItemTables {
    /// Extracts the four set lookup maps (`set_names`, `set_hashes`, `set_numbers`, `set_pieces`)
    /// from `sets` (`tables/item_sets.ron`), using `ItemSet::hash & 0x7FFF_FFFF` for every name id.
    pub fn set_maps(sets: &[ItemSet]) -> SetMaps {
        let set_names = sets
            .iter()
            .flat_map(|set| {
                set.items
                    .iter()
                    .copied()
                    .filter(|&item| item != 0)
                    .map(move |item| (item, set.hash & 0x7FFF_FFFF))
            })
            .collect();
        let set_hashes = sets
            .iter()
            .filter(|set| set.bytes[1] != 0)
            .map(|set| (set.bytes[1], set.hash & 0x7FFF_FFFF))
            .collect();
        let set_numbers = sets
            .iter()
            .filter(|set| set.bytes[1] != 0)
            .flat_map(|set| {
                set.items
                    .iter()
                    .copied()
                    .filter(|&item| item != 0)
                    .map(move |item| (item, set.bytes[1]))
            })
            .collect();
        let set_pieces = sets
            .iter()
            .filter(|set| set.bytes[1] != 0)
            .map(|set| {
                let pieces = set
                    .items
                    .iter()
                    .copied()
                    .filter(|&item| item != 0)
                    .collect();
                (set.bytes[1], pieces)
            })
            .collect();
        (set_names, set_hashes, set_numbers, set_pieces)
    }

    /// Builds the engine-free item tables from converted `tables/` records.
    pub fn new(input: ItemTablesInput<'_>) -> Self {
        let worths = crate::trade::worth::Prices::of(input.balance);
        let weapon_lists = input
            .balance
            .map(|balance| {
                balance
                    .item_lists
                    .iter()
                    .map(|list| (list.key, list.items.clone()))
                    .collect()
            })
            .unwrap_or_default();
        let templates = fight::Templates::new(input.modifiers, input.weapons)
            .with_balance(input.balance)
            .with_items(input.items);
        let catalogue = Catalogue::new(input.items, input.weapons, input.sets, &templates)
            .with_type_names(input.type_names)
            .with_runes(input.runes.to_vec());
        let (set_names, set_hashes, set_numbers, set_pieces) = Self::set_maps(input.sets);
        let switches = input.switches.to_vec();
        let switch_of: HashMap<u32, u16> = switches
            .iter()
            .flat_map(|entry| {
                entry
                    .variants
                    .iter()
                    .map(move |&[_, variant]| (variant, entry.group))
            })
            .collect();
        // Each type's group of the classes' variants, a fixed item's its root's (`0x43CA20`, as
        // `Self::asks` finds it), which the drops' use's test asks (#3091).
        let takers = input
            .weapons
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
                let takers = crate::equipment::takers_of(category, group, &switches)?;
                Some((item, takers))
            })
            .collect();
        let catalogue = catalogue.with_takers(takers);
        let element_stones = input
            .items
            .iter()
            .filter(|item| item.is_element_stone())
            .map(|item| item.slot)
            .collect();
        let parents = input
            .weapons
            .iter()
            .filter(|weapon| weapon.parent != 0)
            .map(|weapon| (weapon.id, weapon.parent))
            .collect();
        let records: HashMap<u32, &Weapon> = input
            .weapons
            .iter()
            .map(|weapon| (weapon.id, weapon))
            .collect();
        let recategorised = |slot: u32, raw: u8| {
            if slot == RECATEGORISED.0 {
                RECATEGORISED.1
            } else {
                raw
            }
        };
        let sizes = input
            .items
            .iter()
            .map(|item| {
                let record = records
                    .get(&item.slot)
                    .map_or([0; 2], |weapon| [weapon.bytes_1c[0], weapon.bytes_1c[1]]);
                let category = recategorised(item.slot, item.words_14[6].to_le_bytes()[2]);
                (
                    item.slot,
                    crate::inventory::size(item.slot, record, category),
                )
            })
            .collect();
        // Each record's price its worth, as the client works it out anew as it loads the types
        // (`0x5D3AB0`, #1621): the file's but for 8 records.
        let prices = records
            .iter()
            .map(|(&id, weapon)| {
                let word = |k: usize| u32::from(weapon.words_84.get(k).copied().unwrap_or(0));
                let values = fight::ItemValues::of_record(&weapon.words_84);
                let item = crate::trade::worth::Item {
                    item: id,
                    category: catalogue.category(id).unwrap_or(0),
                    values: &values,
                    flags: word(0) | word(1) << 16,
                    price: i64::from(word(2) | word(3) << 16),
                };
                (id, crate::trade::worth::worth(&worths, &item))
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
        let rune_arts = input
            .items
            .iter()
            .filter_map(|item| {
                let art = u16::try_from(item.words_58[4] >> 16).ok()?;
                (art != 0).then_some((item.slot, art))
            })
            .collect();
        let categories = input
            .items
            .iter()
            .map(|item| {
                (
                    item.slot,
                    recategorised(item.slot, item.words_14[6].to_le_bytes()[2]),
                )
            })
            .collect();
        let name_keys = input
            .items
            .iter()
            .map(|item| (item.slot, item.words_14[3]))
            .collect();
        Self {
            rules: Rules::of(input.balance).with_bosses(input.boss_drops, input.balance),
            catalogue,
            templates,
            sizes,
            categories,
            rune_arts,
            name_keys,
            records: used,
            prices,
            element_stones,
            parents,
            requirements,
            worths,
            weapon_lists,
            set_names,
            set_hashes,
            set_numbers,
            switches,
            switch_of,
            set_pieces,
        }
    }

    /// The `items.pak +0x20` name key (`Item::words_14[3]`, `0x428830`) of `item`, keeping
    /// explicit `0` entries (all 36 upgrades) without falling back to a parent.
    pub fn name_key(&self, item: u32) -> u32 {
        if let Some(&key) = self.name_keys.get(&item) {
            return key;
        }
        let slot = self.catalogue.slot(item).unwrap_or(item);
        if let Some(&key) = self.name_keys.get(&slot) {
            return key;
        }
        if self.categories.get(&item) == Some(&crate::smith::UPGRADES) {
            0
        } else {
            item
        }
    }

    /// The key of the name that the item maker gave `dropped`, where it made it, of the names
    /// that `has_text` confirms non-empty ([`super::name`], `0x5C3130`; #1424): the words of its
    /// quality, its element, its class and its bonuses, else its family's.
    pub fn made_name(&self, dropped: &Dropped, has_text: impl Fn(&str) -> bool) -> Option<String> {
        super::name(
            dropped,
            (&self.rules, &self.catalogue, &self.templates),
            has_text,
        )
    }

    /// Whether an item of the type `item` is an element stone (`0x428680`), by its own or its
    /// derived type's root `items.pak` record.
    pub fn is_element_stone(&self, item: u32) -> bool {
        let slot = self.catalogue.slot(item).unwrap_or(item);
        self.element_stones.contains(&item) || self.element_stones.contains(&slot)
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
            quality: values.map_or(0, |values| values.quality),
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
        crate::smith::with_sockets(&self.own_values(dropped), &dropped.socketed)
    }

    /// Puts `socket` into the next empty socket of `item` by a smith of tier `tier` (`0x5BFF60`,
    /// #1661): `socket` given back where it is refused, `item`'s sockets all filled or `socket`
    /// going into none.
    pub fn fill(&self, item: &mut Dropped, socket: Dropped, tier: u8) -> Option<Dropped> {
        let kinds = self.own_values(item).sockets;
        let values = self.values(&socket);
        let category = self.category(socket.item);
        crate::smith::fill(item, &kinds, (socket, values, category), tier)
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
    /// in (`0x5D3AB0` with the item's object, which works them out anew of their records and
    /// forces category-28 runes to level 1); 0 with its sockets empty. An item's level is at least
    /// it (#1661).
    pub fn sockets_level(&self, dropped: &Dropped, rules: &fight::Rules) -> u32 {
        dropped
            .socketed
            .iter()
            .map(|socket| {
                if self.category(socket.item.item) == RUNE_CATEGORY {
                    1
                } else {
                    fight::item_level(&socket.values, rules)
                }
            })
            .max()
            .unwrap_or(0)
    }

    /// Whether the level of `dropped` and the level it asks are worked out of its values: a made
    /// item's or one whose sockets hold items, else every type's that the client works out as it
    /// loads the types (`crate::equipment::worked_out`, #2743).
    fn worked_out(&self, dropped: &Dropped) -> bool {
        dropped.values.is_some()
            || !dropped.socketed.is_empty()
            || crate::equipment::worked_out(dropped.item, self.category(dropped.item))
    }

    /// The level of `dropped`, its object's `+0x131` (its record's `+0x19`), which its tooltip
    /// tells and the Dwarf's check of the smithing takes (`0x5C8E90`): a made item's by its own
    /// values (`0x5D3AB0` at `0x5D56FA`), another's by its record's values at its template's
    /// scale, a potion's, a book's and a gold pile's as its file holds it; with its sockets
    /// filled, at least theirs (`0x5C0810`, #1661), and when emptied, its own level again rather
    /// than `0x5C0430`'s lossy level inverse (docs/decisions/items.md, "Emptied sockets keep
    /// their item's level").
    pub fn item_level(&self, dropped: &Dropped, rules: &fight::Rules) -> u32 {
        if self.category(dropped.item) == RUNE_CATEGORY {
            return 1;
        }
        let own = if self.worked_out(dropped) {
            fight::item_level(&self.own_values(dropped), rules)
        } else {
            u32::from(self.record_of(dropped).level)
        };
        own.max(self.sockets_level(dropped, rules))
    }

    /// The level that `dropped` asks of the hero that would use it, its object's `+0x14`, which the
    /// use's test weighs (`0x5BEB30`) and its tooltip tells, the one of the other (#2742): of its
    /// level ([`Self::item_level`], `0x5D3AB0`), a rune's forced to 1, and a potion's, a book's
    /// and a gold pile's as its file holds it.
    pub fn asked_level(&self, dropped: &Dropped, rules: &fight::Rules) -> u32 {
        if self.category(dropped.item) == RUNE_CATEGORY {
            return 1;
        }
        if self.worked_out(dropped) {
            crate::equipment::asked_level(self.item_level(dropped, rules), rules.min_level_factor())
        } else {
            u32::from(self.record_of(dropped).asked)
        }
    }

    /// What `dropped` asks of the hero that would use it (#1288): the classes' bits of its record
    /// as the tooltip tells them, a made item's its maker's ([`Self::record_of`], #2266), its
    /// type's weapon's kind, its category, the level it asks as its tooltip tells it
    /// ([`Self::asked_level`], #2742), the attributes that its type's record asks (cleared by
    /// `0x5D3AB0` on every worked-out item), the skill that the tooltip tells at its level
    /// (#2410, cleared on types 1820 and 3268 by `0x5D3AB0`), and the group of its class's
    /// variants (#1516), a fixed item's (the types 2000 to 2999 and 6500 to 7999) its root's
    /// (`0x43CA20`).
    pub fn asks(&self, dropped: &Dropped, rules: &fight::Rules) -> crate::equipment::Asks {
        let slot = self.catalogue.slot(dropped.item).unwrap_or(dropped.item);
        let kind = self
            .records
            .get(&dropped.item)
            .or_else(|| self.records.get(&slot))
            .map_or(0, |&(_, kind, _)| kind);
        let record = self.record_of(dropped);
        let [strength, dexterity, charisma, endurance, skill, skill_level] = record.requirements;
        let fixed = (2000..=2999).contains(&dropped.item) || (6500..=7999).contains(&dropped.item);
        let switched = if fixed { slot } else { dropped.item };
        crate::equipment::Asks {
            item: dropped.item,
            category: self.category(dropped.item),
            kind,
            classes: record.word,
            level: self.asked_level(dropped, rules),
            attributes: [strength, dexterity, charisma, endurance],
            skill: [skill, skill_level],
            takers: crate::equipment::takers_of(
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
    /// its record's worth. Emptied sockets price by the item's own values again rather than keeping
    /// the last filled price (docs/decisions/items.md, "Emptied sockets priced anew").
    pub fn worth(&self, dropped: &Dropped) -> i64 {
        let record = self.record(dropped.item);
        if dropped.values.is_none() && dropped.socketed.is_empty() {
            if record.price == 0 && self.category(dropped.item) == 16 {
                return DEFAULT_PRICE;
            }
            return record.price;
        }
        let values = self.values(dropped);
        crate::trade::worth::worth(
            &self.worths,
            &crate::trade::worth::Item {
                item: dropped.item,
                category: self.category(dropped.item),
                values: &values,
                // A made item's quality as its maker's quality pass gave it (#2267), and the
                // difficulty it was made on (#2807); `trade::worth::worth` reads only those two
                // nibbles of `flags`.
                flags: (u32::from(values.quality) << 16) | (u32::from(values.difficulty) << 24),
                price: record.price,
            },
        )
    }

    /// The scale of the type `item`'s template, 0 without one, which the estimate of its level
    /// takes (`fight::item_level`, #1701).
    pub fn template_scale(&self, item: u32) -> u32 {
        self.templates.scale(item)
    }

    /// The `global.res` id of the name of the set whose piece the type `item` is, none of a type
    /// of no set (`ItemSet::hash`'s low 31 bits from `tables/item_sets.ron`;
    /// docs/decisions/interface.md, "Set names resolved from item_sets.ron hash").
    pub fn set_name(&self, item: u32) -> Option<u32> {
        self.set_names.get(&item).copied()
    }

    /// The `global.res` id of the name of the set `set` (`ItemSet::hash`'s low 31 bits from
    /// `tables/item_sets.ron`; docs/decisions/interface.md, "Set names resolved from
    /// item_sets.ron hash"), none where no set record has that number.
    pub fn set_name_of(&self, set: u8) -> Option<u32> {
        self.set_hashes.get(&set).copied()
    }

    /// The number of the set whose piece `item` is, none for an item of no set (#1727).
    pub fn set_of(&self, item: u32) -> Option<u8> {
        self.set_numbers.get(&item).copied()
    }

    /// The types of the set `set`'s pieces, in its record's order, none of a set of no record
    /// (#1670).
    pub fn set_pieces(&self, set: u8) -> Vec<u32> {
        self.set_pieces.get(&set).cloned().unwrap_or_default()
    }

    /// What a tooltip tells of `dropped`'s record, and what the use's test weighs (#2410): its
    /// type's ([`Self::record`]) with a made item's own classes (the item's `+0x04` that its
    /// maker worked out, #2266), the difficulty it was made on (its bits 24 to 27, #2807) and the
    /// skill it asks of its own values (`+0x1A`, `+0x1B`: its record's, or what its maker's
    /// triples wrote), as the original's tooltip (`0x5C12F0`, `0x5C14C0`) and its test
    /// (`0x54ABE0`) read the item's own record at `+0x118`; the skill with its level raised to
    /// the highest of its sockets' items' (`0x5BFF60`, #1661), and each attribute it asks to the
    /// highest of theirs, as the tooltip merges their records into its own (`0x5C4220`, #1691).
    pub fn record_of(&self, dropped: &Dropped) -> ItemRecord {
        let mut record = self.record(dropped.item);
        if let Some(values) = dropped.values {
            // `0x5D5080` step 3 clears the item's record before writing the made item's flags,
            // family, quality, difficulty and skill triple (while `ItemValues::of_record`
            // preserves static skill, quality and family on raised uniques and set pieces).
            record.requirements = [0, 0, 0, 0, values.skill[0], values.skill[1]];
            // An old save's value of none keeps its type's record's (#2266).
            if values.classes != 0 {
                record.word = (record.word & !OWN_CLASSES) | (values.classes & OWN_CLASSES);
            }
            record.word = (record.word & !FAMILY_BITS) | (u32::from(values.family) << 8);
            record.word = (record.word & !QUALITY_BITS) | (u32::from(values.quality & 0xF) << 16);
            // The difficulty it was made on, whose icon its tooltip shows (#2807).
            if values.difficulty != 0 {
                record.word = (record.word & !DIFFICULTY_BITS)
                    | (u32::from(values.difficulty) << 24 & DIFFICULTY_BITS);
            }
        }
        for socket in &dropped.socketed {
            let asked = self.record_of(&socket.item).requirements;
            for (own, other) in record.requirements.iter_mut().zip(asked).take(4) {
                *own = (*own).max(other);
            }
            let [.., skill, level] = asked;
            if level > record.requirements[5] {
                record.requirements[4] = skill;
                record.requirements[5] = level;
            }
        }
        // `0x5D3AB0` clears static attribute requirements (and types 1820/3268's skill) on every
        // worked-out item, after socket merging (`0x5C0810`), so tooltips and `asks` agree.
        if self.worked_out(dropped) {
            record.requirements[..4].fill(0);
            if matches!(dropped.item, 1820 | 3268) {
                record.requirements[4] = 0;
            }
        }
        record
    }

    /// What a tooltip tells of the type `item`'s record, of its derived type's root (#1273).
    pub fn record(&self, item: u32) -> ItemRecord {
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
            Some(ItemRecord {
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

    /// The category of an item of the type `item` (`items.pak +0x2E`, `0x426220`, with `0x434100`'s
    /// recategorisation of 4053 from 21 to 6), of its derived type's root; 0 for a type of none.
    pub fn category(&self, item: u32) -> u8 {
        let slot = self.catalogue.slot(item).unwrap_or(item);
        if item == RECATEGORISED.0 || slot == RECATEGORISED.0 {
            return RECATEGORISED.1;
        }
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
    /// where it has one, else `item` ([`crate::sets::grip_type`]).
    pub fn grip_type(&self, item: u32) -> u32 {
        crate::sets::grip_type(item, self.parents.get(&item).copied().unwrap_or(0))
    }

    /// The weapon record's parent id (`Weapon.pak +0x24`), or 0 when absent.
    pub fn parent(&self, item: u32) -> u32 {
        self.parents.get(&item).copied().unwrap_or(0)
    }

    /// The item types to choose from, which the creatures' weapons are chosen anew from too
    /// (`npcs`, #1217).
    pub fn catalogue(&self) -> &Catalogue {
        &self.catalogue
    }

    /// The item-maker templates.
    pub fn templates(&self) -> &fight::Templates {
        &self.templates
    }

    /// The price of an item of type `item`, its record's (`+0x08`); 600 (`0x5D3D36`, the default
    /// of `0x5D3AB0` for books of category 16) when absent from the table.
    pub fn price(&self, item: u32) -> i64 {
        self.prices.get(&item).copied().unwrap_or(DEFAULT_PRICE)
    }

    /// The items' tables as a merchant's stock takes them (#1618): the catalogue, the templates
    /// and the items' sizes, and the sockets' rules with the difficulty `difficulty` (#1660).
    pub fn supply(
        &self,
        difficulty: Difficulty,
    ) -> crate::trade::stock::Tables<'_, impl Fn(u32) -> (u8, u8) + '_> {
        crate::trade::stock::Tables {
            catalogue: &self.catalogue,
            templates: &self.templates,
            size: |item| self.size(item),
            sockets: self.rules.sockets(),
            difficulty,
        }
    }

    /// The balance's lists of the weapon skills' weapons, by their skills.
    pub fn weapon_lists(&self) -> &[(u32, Vec<u32>)] {
        &self.weapon_lists
    }

    /// The drops' balance's values, which the quests' rewards take too (`rewards`, #1386).
    pub fn rules(&self) -> &Rules {
        &self.rules
    }
}

#[cfg(test)]
mod tests {
    use opensacred_data::tables::{
        BalanceItems, BalanceValue, BalanceVariable, BossBonus, BossSpecial,
    };

    use super::*;
    use crate::smith::Socketed;

    fn item_rec(slot: u32, category: u8) -> Item {
        Item {
            slot,
            kind: 2,
            class: 0,
            subclass: 0,
            name: String::new(),
            texture: 0,
            sprite: 0,
            byte_03: 0,
            words_08: [0; 2],
            words_14: [0, 0, 0, slot + 10_000, 0, 0, u32::from(category) << 16, 0],
            bytes_34: [0; 3],
            byte_57: 0,
            words_58: [0; 10],
        }
    }

    fn weapon_rec(
        id: u32,
        parent: u32,
        kind: u8,
        dims: [u8; 2],
        flags: u32,
        price: u32,
        req_bytes: [u8; 8],
    ) -> Weapon {
        let mut words_84 = vec![0_u16; 12];
        words_84[0] = (flags & 0xFFFF) as u16;
        words_84[1] = (flags >> 16) as u16;
        words_84[2] = (price & 0xFFFF) as u16;
        words_84[3] = (price >> 16) as u16;
        words_84[8] = u16::from_le_bytes([req_bytes[0], req_bytes[1]]);
        words_84[9] = u16::from_le_bytes([req_bytes[2], req_bytes[3]]);
        words_84[10] = u16::from_le_bytes([req_bytes[4], req_bytes[5]]);
        words_84[11] = u16::from_le_bytes([req_bytes[6], req_bytes[7]]);
        Weapon {
            id,
            parent,
            name: String::new(),
            floats_00: [0.0; 5],
            bytes_14: [0; 4],
            float_18: 0.0,
            bytes_1c: [dims[0], dims[1], kind, 0, 0, 0, 0, 0],
            words_84,
        }
    }

    fn modifier_with_scale(item: u32, scale: u32) -> WeaponModifier {
        let mut words = vec![0; 53];
        words[0] = item;
        words[5] = 1;
        words[6] = scale;
        WeaponModifier {
            id: 0,
            words,
            entries: Vec::new(),
        }
    }

    fn tables_of(
        (item, word, category): (u32, u32, u8),
        values: fight::ItemValues,
        bytes: [u8; 8],
        scale: u32,
    ) -> ItemTables {
        let modifiers = [modifier_with_scale(item, scale)];
        let mut tables = ItemTables::new(ItemTablesInput {
            modifiers: &modifiers,
            ..ItemTablesInput::default()
        });
        let values = fight::ItemValues {
            scale: tables.templates.scale(item),
            ..values
        };
        tables.categories.insert(item, category);
        tables.records.insert(item, (word, 0, values));
        tables.requirements.insert(item, bytes);
        tables
    }

    #[test]
    fn builds_full_tables_from_converted_inputs() {
        let mut sword = item_rec(1712, 5);
        sword.words_14[3] = 777;
        let mut rune = item_rec(5400, RUNE_CATEGORY);
        rune.words_58[4] = 1042 << 16;
        let mut stone = item_rec(3001, 1);
        stone.byte_03 = 1;
        stone.words_14[2] = 1;
        let mut upgrade = item_rec(8000, crate::smith::UPGRADES);
        upgrade.words_14[3] = 0;
        let armor_4053 = item_rec(RECATEGORISED.0, 21);
        let armor_root = item_rec(1000, 6);
        let fixed_root = item_rec(1001, 6);
        let items = [
            sword, rune, stone, upgrade, armor_4053, armor_root, fixed_root,
        ];

        let mut w_sword = weapon_rec(
            1712,
            0,
            3,
            [2, 3],
            0x0003_0501,
            150,
            [4, 10, 20, 30, 40, 9, 7, 12],
        );
        w_sword.words_84.resize(40, 0);
        // Weapon derived from sword (inherits root slot 1712)
        let w_derived = weapon_rec(
            2500,
            1712,
            4,
            [1, 2],
            0x0001_0202,
            200,
            [5, 0, 0, 0, 0, 8, 0, 0],
        );
        // Fixed-range armour derived from fixed_root (uses root slot for switch group)
        let w_fixed = weapon_rec(
            2100,
            1001,
            0,
            [2, 2],
            0x0000_0001,
            50,
            [1, 0, 0, 0, 0, 1, 0, 0],
        );
        let w_fixed_hi = weapon_rec(
            7000,
            1001,
            0,
            [2, 2],
            0x0000_0001,
            50,
            [1, 0, 0, 0, 0, 1, 0, 0],
        );
        let w_nonfixed = weapon_rec(
            3100,
            1000,
            0,
            [2, 2],
            0x0000_0001,
            50,
            [1, 0, 0, 0, 0, 1, 0, 0],
        );
        let weapons = [w_sword, w_derived, w_fixed, w_fixed_hi, w_nonfixed];

        let sets = [
            ItemSet {
                slot: 1,
                items: vec![4001, 0, 4002],
                hash: 0x8000_1234,
                bytes: [2, 5, 0, 0],
            },
            ItemSet {
                slot: 2,
                items: vec![4099],
                hash: 0x0000_9999,
                bytes: [1, 0, 0, 0],
            },
        ];
        let modifiers = [modifier_with_scale(1712, 30)];
        let balance = Balance {
            item_lists: vec![BalanceItems {
                key: 11,
                items: vec![1712, 2500],
            }],
            variables: vec![BalanceVariable {
                name: "DropAll".into(),
                offset: 0,
                value: BalanceValue::I32(0),
            }],
            queen_boss_bonus: Some(25),
            ..Balance::default()
        };
        let switches = vec![
            ArmourSwitch {
                group: 0,
                variants: vec![[0, 1000]],
            },
            ArmourSwitch {
                group: 1,
                variants: vec![[1, 1001], [2, 3100]],
            },
        ];
        let boss_drops = [
            BossDrop {
                creature: 99,
                bonus: Some(BossBonus::Key("DropAll".into())),
                more: None,
                treasure: None,
                special: Some(BossSpecial::Doll),
            },
            BossDrop {
                creature: 247,
                bonus: Some(BossBonus::Queen),
                more: Some([1, 2]),
                treasure: None,
                special: None,
            },
            BossDrop {
                creature: 354,
                bonus: Some(BossBonus::Queen),
                more: Some([1, 2]),
                treasure: None,
                special: None,
            },
        ];
        let type_names = [TypeName {
            kind: 1712,
            name: "SWORD".into(),
        }];
        let runes = [5400];

        let tables = ItemTables::new(ItemTablesInput {
            items: &items,
            weapons: &weapons,
            sets: &sets,
            modifiers: &modifiers,
            balance: Some(&balance),
            runes: &runes,
            type_names: &type_names,
            switches: &switches,
            boss_drops: &boss_drops,
        });

        assert_eq!(tables.weapon_lists(), &[(11, vec![1712, 2500])]);
        assert_eq!(tables.template_scale(1712), 30);
        assert_eq!(tables.name_key(1712), 777);
        assert_eq!(tables.name_key(2500), 777);
        assert_eq!(tables.name_key(8000), 0);
        assert_eq!(tables.name_key(9999), 9999);
        assert_eq!(tables.rune_art(5400), Some(1042));
        assert_eq!(tables.rune_art(1712), None);
        assert!(tables.is_element_stone(3001));
        assert!(!tables.is_element_stone(1712));
        assert_eq!(tables.category(RECATEGORISED.0), RECATEGORISED.1);
        assert_eq!(
            tables.size(RECATEGORISED.0),
            crate::inventory::size(RECATEGORISED.0, [0, 0], 6)
        );
        assert_eq!(tables.size(1712), (2, 3));
        assert_eq!(tables.size(2500), (2, 3));
        assert_eq!(tables.size(9999), (1, 1));
        assert_eq!(tables.weapon_kind(1712), 3);
        assert_eq!(tables.weapon_kind(2500), 4);
        assert_eq!(tables.weapon_kind(9999), 0);
        assert_eq!(tables.parent(2500), 1712);
        assert_eq!(tables.parent(1712), 0);
        assert_eq!(tables.grip_type(2500), crate::sets::grip_type(2500, 1712));
        assert_eq!(tables.grip_type(1712), 1712);
        assert_eq!(tables.set_name(4001), Some(0x1234));
        assert_eq!(tables.set_name(4099), Some(0x9999));
        assert_eq!(tables.set_name_of(5), Some(0x1234));
        assert_eq!(tables.set_name_of(0), None);
        assert_eq!(tables.set_of(4001), Some(5));
        assert_eq!(tables.set_of(4099), None);
        assert_eq!(tables.set_pieces(5), vec![4001, 4002]);
        assert!(tables.set_pieces(99).is_empty());
        assert_eq!(tables.price(9999), DEFAULT_PRICE);
        assert!(tables.price(1712) != DEFAULT_PRICE || tables.prices.contains_key(&1712));
        assert!(tables.plain(1712).is_some_and(|d| d.key == PLAIN_KEY));
        assert!(tables.plain(9999).is_none());
        assert_eq!(tables.catalogue().slot(2500), Some(1712));
        assert_eq!(tables.templates().scale(1712), 30);
        assert!(!tables.rules().bosses_empty_for_test(99));

        // Switch group lookup: fixed range (2000..=2999, 6500..=7999) resolves via root slot 1001,
        // non-fixed 3100 resolves directly to group 1.
        let rules = fight::Rules::default();
        assert_eq!(
            tables.asks(&tables.held_item(2100, 0, None), &rules).takers,
            crate::equipment::takers_of(6, 1, &switches)
        );
        assert_eq!(
            tables.asks(&tables.held_item(7000, 0, None), &rules).takers,
            crate::equipment::takers_of(6, 1, &switches)
        );
        assert_eq!(
            tables.asks(&tables.held_item(3100, 0, None), &rules).takers,
            crate::equipment::takers_of(6, 1, &switches)
        );

        // Supply helper forwards size & difficulty cleanly.
        let supply = tables.supply(Difficulty::Gold);
        assert_eq!((supply.size)(1712), (2, 3));
        assert_eq!(supply.difficulty, Difficulty::Gold);

        // Upgrade category without explicit name_key entry returns 0.
        let mut upg_only = ItemTables::default();
        upg_only.categories.insert(8050, crate::smith::UPGRADES);
        assert_eq!(upg_only.name_key(8050), 0);

        // Derived item inherits element_stone, weapon_kind, and recategorisation from root slot.
        let mut derived = ItemTables::new(ItemTablesInput {
            items: &[item_rec(3001, 5), item_rec(RECATEGORISED.0, 21)],
            weapons: &[
                weapon_rec(3001, 0, 5, [1, 1], 0, 10, [0; 8]),
                weapon_rec(3002, 3001, 0, [1, 1], 0, 10, [0; 8]),
                weapon_rec(4054, RECATEGORISED.0, 0, [1, 1], 0, 10, [0; 8]),
            ],
            ..ItemTablesInput::default()
        });
        derived.element_stones.insert(3001);
        derived.records.remove(&3002);
        // Put the original raw category 21 in `categories` so `category(4054)` relies on the
        // `slot == RECATEGORISED.0` override rather than the pre-recategorised table value.
        derived.categories.insert(RECATEGORISED.0, 21);
        assert!(derived.is_element_stone(3002));
        assert_eq!(derived.weapon_kind(3002), 5);
        assert_eq!(derived.category(4054), RECATEGORISED.1);
        assert!(derived.plain(3001).is_some());

        // `plain` also accepts a type present only in `categories` (not in `catalogue`).
        let mut cat_only = ItemTables::default();
        cat_only.categories.insert(9100, 5);
        assert!(cat_only.plain(9100).is_some());
    }

    #[test]
    fn levels_requirements_sockets_worth_and_made_name() {
        let rules = fight::Rules::of(None);
        let values = fight::ItemValues {
            damage: [[20.0, 22.0], [0.0; 2], [0.0; 2], [0.0; 2]],
            sockets: [1, 2, 0, 0, 0, 0, 0, 0],
            ..fight::ItemValues::default()
        };
        let bytes = [4, 20, 30, 40, 50, 9, 7, 15];
        let mut tables = tables_of((2013, 0x000F_0901, 5), values, bytes, 30);
        tables.categories.insert(5400, RUNE_CATEGORY);
        tables.categories.insert(5171, 9);
        tables
            .requirements
            .insert(5171, [4, 20, 30, 40, 50, 9, 7, 15]);
        tables
            .records
            .insert(5171, (0x000F_0901, 0, fight::ItemValues::default()));
        tables.categories.insert(3500, 8);
        tables.requirements.insert(3500, [0, 0, 0, 0, 0, 1, 0, 0]);
        tables
            .records
            .insert(3500, (0, 0, fight::ItemValues::default()));
        tables.prices.insert(3500, 120);
        tables.categories.insert(4097, 16);
        tables.prices.insert(2013, 500);

        let plain = tables.held_item(2013, 0, None);
        assert_eq!(tables.sockets(&plain), 2);
        assert_eq!(tables.own_values(&plain).class, 5);
        assert_eq!(tables.item_level(&plain, &rules), 18);
        assert_eq!(tables.asked_level(&plain, &rules), 13);
        assert_eq!(tables.asks(&plain, &rules).level, 13);
        assert_eq!(tables.values(&plain).scale, 30);
        assert_eq!(tables.record_of(&plain).requirements, [0, 0, 0, 0, 7, 15]);
        assert_eq!(tables.worth(&plain), 500);
        assert_eq!(tables.trade_price(&plain), 500);

        // Book without price defaults to DEFAULT_PRICE; priced book keeps its price; zero-price
        // non-book keeps 0; potion uses file level/asked/attributes.
        let book = tables.held_item(4097, 0, None);
        assert_eq!(tables.worth(&book), DEFAULT_PRICE);
        tables.categories.insert(4098, 16);
        tables
            .records
            .insert(4098, (0, 0, fight::ItemValues::default()));
        tables.prices.insert(4098, 250);
        let priced_book = tables.held_item(4098, 0, None);
        assert_eq!(tables.worth(&priced_book), 250);
        tables.categories.insert(4099, 5);
        let zero_weapon = tables.held_item(4099, 0, None);
        assert_eq!(tables.worth(&zero_weapon), 0);
        let potion = tables.held_item(5171, 0, None);
        assert_eq!(tables.item_level(&potion, &rules), 9);
        assert_eq!(tables.asked_level(&potion, &rules), 4);
        assert_eq!(
            tables.record_of(&potion).requirements,
            [20, 30, 40, 50, 7, 15]
        );
        assert_eq!(tables.asks(&potion, &rules).attributes, [20, 30, 40, 50]);

        // Rune forces level 1 and asked_level 1, and sockets_level 1 when socketed.
        let rune = tables.held_item(5400, 0, None);
        assert_eq!(tables.item_level(&rune, &rules), 1);
        assert_eq!(tables.asked_level(&rune, &rules), 1);

        // Made item updates classes, family, quality, difficulty, skill, level >= 1, and worth.
        let made_values = fight::ItemValues {
            damage: [[20.0, 22.0], [0.0; 2], [0.0; 2], [0.0; 2]],
            scale: 30,
            classes: 0x0000_0004,
            family: 12,
            quality: 3,
            difficulty: 2,
            skill: [11, 6],
            sockets: [1, 0, 0, 0, 0, 0, 0, 0],
            ..fight::ItemValues::default()
        };
        let mut made = tables.held_item(2013, 0, Some(made_values));
        made.named = Some(true);
        assert_eq!(made.level, 1);
        assert_eq!(made.quality, 3);
        assert_eq!(tables.own_values(&made).class, 5);
        let rec = tables.record_of(&made);
        assert_eq!(rec.word & OWN_CLASSES, 0x0000_0004);
        assert_eq!((rec.word & FAMILY_BITS) >> 8, 12);
        assert_eq!((rec.word & QUALITY_BITS) >> 16, 3);
        assert_eq!((rec.word & DIFFICULTY_BITS) >> 24, 2);
        assert_eq!(rec.requirements, [0, 0, 0, 0, 11, 6]);
        let made_worth = tables.worth(&made);
        assert!(made_worth > 0 && made_worth != 500);
        // `made_name` returns None when no text matches, and Some when text matches.
        let named_tables = ItemTables::new(ItemTablesInput {
            weapons: &[
                weapon_rec(1712, 0, 1, [1, 1], 0, 0, [0; 8]),
                weapon_rec(2013, 1712, 1, [1, 1], 0, 0, [0; 8]),
            ],
            modifiers: &[modifier_with_scale(1712, 30)],
            ..ItemTablesInput::default()
        });
        assert_eq!(named_tables.made_name(&made, |_| false), None);
        assert_eq!(
            named_tables.made_name(&made, |_| true).as_deref(),
            Some("Gen_st_ph_Schwert1")
        );

        // `worth` reflects both `quality` (bits 16..19) and `difficulty` (bits 24..27) in flags,
        // and runs the values path when `values` is `None` but `socketed` is non-empty.
        let norm_balance = Balance {
            effect_norms: vec![opensacred_data::tables::EffectNorm {
                slot: 70,
                values: [0.0, 0.0, 0.0, 10.0, 1.0, 1.0],
            }],
            ..Balance::default()
        };
        let mut norm_tables = ItemTables::new(ItemTablesInput {
            balance: Some(&norm_balance),
            ..ItemTablesInput::default()
        });
        norm_tables.categories.insert(2013, 5);
        norm_tables.prices.insert(2013, 500);
        norm_tables.records.insert(2013, (0, 0, values));
        let mut bonuses = [fight::Bonus::default(); 8];
        bonuses[0] = fight::Bonus {
            effect: 0x0001_0001,
            value: 10,
            condition: 0,
        };
        let q3_d4 = norm_tables.held_item(
            2013,
            1,
            Some(fight::ItemValues {
                damage: [[20.0, 22.0], [0.0; 2], [0.0; 2], [0.0; 2]],
                quality: 3,
                difficulty: 4,
                bonuses,
                ..fight::ItemValues::default()
            }),
        );
        let q0_d4 = norm_tables.held_item(
            2013,
            1,
            Some(fight::ItemValues {
                damage: [[20.0, 22.0], [0.0; 2], [0.0; 2], [0.0; 2]],
                quality: 0,
                difficulty: 4,
                bonuses,
                ..fight::ItemValues::default()
            }),
        );
        let q3_d1 = norm_tables.held_item(
            2013,
            1,
            Some(fight::ItemValues {
                damage: [[20.0, 22.0], [0.0; 2], [0.0; 2], [0.0; 2]],
                quality: 3,
                difficulty: 1,
                bonuses,
                ..fight::ItemValues::default()
            }),
        );
        assert!(norm_tables.worth(&q3_d4) > norm_tables.worth(&q0_d4));
        assert!(norm_tables.worth(&q3_d1) > norm_tables.worth(&q3_d4));

        // Socket with equal skill level does not overwrite the host's skill id (`>` not `>=`).
        let mut equal_host = made.clone();
        let equal_ring = tables.held_item(
            3500,
            1,
            Some(fight::ItemValues {
                skill: [9, 6],
                ..fight::ItemValues::default()
            }),
        );
        assert!(tables.fill(&mut equal_host, equal_ring, 1).is_none());
        assert_eq!(tables.record_of(&equal_host).requirements[4..6], [11, 6]);

        // Plain item (`values: None`) with a socketed item uses values worth, not `record.price`.
        let mut plain_sock = tables.held_item(2013, 0, None);
        plain_sock.socketed.push(Socketed {
            item: tables.held_item(3500, 1, None),
            values: fight::ItemValues {
                damage: [[40.0, 44.0], [0.0; 2], [0.0; 2], [0.0; 2]],
                ..fight::ItemValues::default()
            },
            tier: 1,
        });
        assert_ne!(tables.worth(&plain_sock), 500);

        // Fill a socket and check sockets_level, trade_price, and skill propagation.
        let ring = tables.held_item(
            3500,
            5,
            Some(fight::ItemValues {
                skill: [9, 14],
                damage: [[80.0, 100.0], [0.0; 2], [0.0; 2], [0.0; 2]],
                scale: 30,
                ..fight::ItemValues::default()
            }),
        );
        let leftover = tables.fill(&mut made, ring, 1);
        assert!(leftover.is_none());
        assert_eq!(made.socketed.len(), 1);
        assert_eq!(tables.record_of(&made).requirements[4..6], [9, 14]);
        assert!(tables.sockets_level(&made, &rules) > 18);
        assert!(tables.item_level(&made, &rules) >= tables.sockets_level(&made, &rules));
        assert!(tables.trade_price(&made) > tables.worth(&made));
        // Second fill into 1-socket item returns the socket item back.
        let extra = tables.held_item(3500, 1, None);
        assert!(tables.fill(&mut made, extra, 1).is_some());

        // Socketed rune contributes level 1 to sockets_level.
        let mut with_rune = tables.held_item(2013, 1, None);
        with_rune.socketed.push(Socketed {
            item: rune,
            values: fight::ItemValues {
                damage: [[90.0, 100.0], [0.0; 2], [0.0; 2], [0.0; 2]],
                scale: 10,
                ..fight::ItemValues::default()
            },
            tier: 1,
        });
        assert_eq!(tables.sockets_level(&with_rune, &rules), 1);

        // Types 1820 and 3268 clear static skill id on worked-out items.
        for special in [1820_u32, 3268] {
            let t = tables_of((special, 0, 5), values, bytes, 30);
            let item = t.held_item(special, 0, None);
            assert_eq!(t.record_of(&item).requirements[4], 0);
            assert_eq!(t.asks(&item, &rules).skill[0], 0);
        }

        // Socket merging on a non-worked-out host preserves max attributes across sockets.
        let mut potion_sock = potion.clone();
        let mut sock_ring = tables.held_item(5171, 0, None);
        tables
            .requirements
            .insert(5172, [0, 25, 10, 45, 55, 1, 2, 1]);
        tables.categories.insert(5172, 9);
        tables
            .records
            .insert(5172, (0, 0, fight::ItemValues::default()));
        sock_ring.item = 5172;
        potion_sock.socketed.push(Socketed {
            item: sock_ring,
            values: fight::ItemValues::default(),
            tier: 1,
        });
        // Worked-out becomes true because `socketed` is non-empty, clearing attributes to 0.
        assert_eq!(
            tables.record_of(&potion_sock).requirements[..4],
            [0, 0, 0, 0]
        );
    }
}
