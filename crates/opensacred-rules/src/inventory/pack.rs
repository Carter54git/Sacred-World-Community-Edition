//! The hero's carried pack state machine ([`Pack`]), its saved snapshot ([`Kept`]), the cursor
//! item ([`Held`]), and grid transfer operations ([`lift_from`], [`put_into`];
//! docs/re/items.md, docs/re/inventory.md, docs/re/saves.md).

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::{Grid, Placed, Put};
use crate::drops::{Dropped, Kind};
use crate::equipment::SLOTS;

/// Maximum gold held by the gold handler (`0x57FD80`).
pub const MOST_GOLD: i64 = 0x7FFF_FFFE;

/// Maximum entries in the player's category-14 keys list (`cInventoryEntry +0xD5C`, `0x5DB030`).
pub const MAX_KEYS: usize = 256;

/// An item on the cursor: its key in the grid, the item and its size in cells (`cMouse +0x68`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
// Named apart from `npcs::Held`, which the save-layout test traces by struct name.
#[serde(rename = "CursorItem")]
pub struct Held {
    /// Unique pack key assigned to this item.
    pub key: u32,
    /// Item payload.
    pub dropped: Dropped,
    /// Footprint in grid cells `(columns, rows)`.
    pub size: (u8, u8),
}

/// What a save keeps of [`Pack`] (docs/re/saves.md, "The file"): gold, backpack items and grid,
/// next key, main quest items, cursor item, worn equipment, books read, script `Use:` bindings,
/// and script-placed grid marks.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Kept {
    gold: u32,
    items: Vec<(u32, Dropped)>,
    grid: Grid,
    next: u32,
    quest: Vec<Dropped>,
    held: Option<Held>,
    worn: [Option<(u32, Dropped)>; SLOTS as usize],
    books: Vec<u32>,
    uses: Vec<(u32, String)>,
    marked: Vec<u32>,
}

impl Kept {
    /// Worn equipment slots as `(slot_index, item_type)` pairs, excluding weapon-set hands.
    pub fn equipment(&self) -> Vec<(u8, u32)> {
        (0_u8..)
            .zip(&self.worn)
            .filter_map(|(slot, worn)| worn.as_ref().map(|(_, item)| (slot, item.item)))
            .collect()
    }

    /// Clears any item held on the cursor.
    pub fn clear_held(&mut self) {
        self.held = None;
    }

    /// Returns whether an item is currently held on the cursor.
    pub fn has_held(&self) -> bool {
        self.held.is_some()
    }
}

/// What the hero carries: gold (`+0x46`), backpack items and grid, main quest items, cursor item
/// (`cMouse +0x68`), worn equipment, books read (`+0xC`, `0x5DD5D0`), script `Use:` bindings
/// (`+0x358`), script-placed marks (`0x40`, `0x5D9F00`), and category-14 keys (`+0xD5C`,
/// `0x5DB030`).
#[derive(Default, Debug)]
pub struct Pack {
    /// Gold carried in the purse (`0x57FD80`).
    pub gold: u32,
    /// Items in the backpack grid, keyed by pack key, in insertion order.
    pub items: Vec<(u32, Dropped)>,
    /// Backpack spatial grid.
    pub grid: Grid,
    /// Next monotonically allocated pack key.
    next: u32,
    /// Main quest items collected or granted directly by scripts.
    pub quest: Vec<Dropped>,
    /// Item currently held on the cursor.
    pub held: Option<Held>,
    /// Worn equipment items indexed by equipment slot (`0..SLOTS`).
    pub worn: [Option<(u32, Dropped)>; SLOTS as usize],
    /// Distinct book item types read, in order of first reading (`0x5DD5D0`).
    pub books: Vec<u32>,
    /// Script `Use:` callback functions bound by pack item key (`CreateObj` `0x83`).
    pub uses: Vec<(u32, String)>,
    /// Pack keys of items placed into the grid by scripts, cleared once moved (`0x5D9F00`).
    marked: Vec<u32>,
    /// Category-14 key item types carried, up to [`MAX_KEYS`] (`0x5DB030`).
    pub keys: Vec<u32>,
}

/// Whether `item` carries the lowercase script name `name`.
fn named(item: &Dropped, name: &str) -> bool {
    item.script.as_deref() == Some(name)
}

/// Lifts the item covering `cell` out of `(items, grid)` onto `held` when the cursor is empty
/// (`0x5DA3D0`), returning whether an item moved.
pub fn lift_from(
    (items, grid): (&mut Vec<(u32, Dropped)>, &mut Grid),
    held: &mut Option<Held>,
    cell: (u8, u8),
) -> bool {
    if held.is_some() {
        return false;
    }
    let Some(placed) = grid.at(cell).copied() else {
        return false;
    };
    let Some(index) = items.iter().position(|(key, _)| *key == placed.key) else {
        return false;
    };
    grid.remove(placed.key);
    let (key, dropped) = items.remove(index);
    *held = Some(Held {
        key,
        dropped,
        size: placed.size,
    });
    true
}

/// Places the cursor item `held` into `(items, grid)` at `at` (`0x6C0150`, `0x6ACFC0`): clears
/// the cursor when placed cleanly, swaps the single overlapped item onto the cursor, or refuses.
pub fn put_into(
    (items, grid): (&mut Vec<(u32, Dropped)>, &mut Grid),
    held: &mut Option<Held>,
    at: (i32, i32),
) -> Put {
    let Some(holding) = held.clone() else {
        return Put::Refused;
    };
    // Capture item sizes before `grid.put` removes any swapped occupant.
    let sizes: Vec<(u32, (u8, u8))> = grid
        .items
        .iter()
        .map(|placed| (placed.key, placed.size))
        .collect();
    let put = grid.put(holding.key, at, holding.size);
    match put {
        Put::Placed => {
            items.push((holding.key, holding.dropped));
            *held = None;
        }
        Put::Swapped(other) => {
            items.push((holding.key, holding.dropped));
            *held = None;
            if let Some(index) = items.iter().position(|(key, _)| *key == other) {
                let (key, dropped) = items.remove(index);
                let size = sizes
                    .iter()
                    .find(|(key, _)| *key == other)
                    .map_or((1, 1), |&(_, size)| size);
                *held = Some(Held { key, dropped, size });
            }
        }
        Put::Refused => {}
    }
    put
}

impl Pack {
    /// Captures a serializable save snapshot of this pack.
    pub fn kept(&self) -> Kept {
        Kept {
            gold: self.gold,
            items: self.items.clone(),
            grid: self.grid.clone(),
            next: self.next,
            quest: self.quest.clone(),
            held: self.held.clone(),
            worn: self.worn.clone(),
            books: self.books.clone(),
            uses: self.uses.clone(),
            marked: self.marked.clone(),
        }
    }

    /// Replaces this pack's contents with a saved snapshot `kept`, clearing transient keys.
    pub fn restore(&mut self, kept: Kept) {
        self.gold = kept.gold;
        self.items = kept.items;
        self.grid = kept.grid;
        self.next = kept.next;
        self.quest = kept.quest;
        self.held = kept.held;
        self.worn = kept.worn;
        self.books = kept.books;
        self.uses = kept.uses;
        self.marked = kept.marked;
        self.keys.clear();
    }

    /// Appends a category-14 key type to the [`MAX_KEYS`]-entry keys list (`+0xD5C`, `0x5DB030`),
    /// returning `true` when space remained.
    pub fn add_key(&mut self, item: u32) -> bool {
        if self.keys.len() >= MAX_KEYS {
            return false;
        }
        self.keys.push(item);
        true
    }

    /// Removes every item whose type fails `known` from the backpack, cursor, and worn slots
    /// (docs/decisions/items.md, "Non-working runes removed"), returning the count removed.
    pub fn prune_unknown(&mut self, known: impl Fn(u32) -> bool) -> usize {
        let mut removed = 0;
        let mut drop_keys = Vec::new();
        self.items.retain(|&(key, ref dropped)| {
            if known(dropped.item) {
                true
            } else {
                drop_keys.push(key);
                removed += 1;
                false
            }
        });
        for key in &drop_keys {
            self.grid.remove(*key);
        }
        if !drop_keys.is_empty() {
            self.uses.retain(|(key, _)| !drop_keys.contains(key));
            self.marked.retain(|key| !drop_keys.contains(key));
        }
        if self.held.as_ref().is_some_and(|h| !known(h.dropped.item)) {
            if let Some(held) = self.held.take() {
                self.uses.retain(|(key, _)| *key != held.key);
                self.marked.retain(|key| *key != held.key);
            }
            removed += 1;
        }
        for slot in &mut self.worn {
            if slot.as_ref().is_some_and(|(_, d)| !known(d.item)) {
                if let Some((key, _)) = slot.take() {
                    self.uses.retain(|(k, _)| *k != key);
                    self.marked.retain(|k| *k != key);
                }
                removed += 1;
            }
        }
        removed
    }

    /// Takes `dropped`: gold enters the purse (`0x57FD80`), any other item of `size` enters the
    /// backpack grid at its first column-major fit (`0x5DABA0`, `0x5592B0`).
    pub fn take(&mut self, dropped: Dropped, size: (u8, u8)) -> bool {
        if dropped.kind == Kind::Gold {
            self.add_gold(i64::from(dropped.amount));
            return true;
        }
        let key = self.next;
        if self.grid.take(key, size).is_none() {
            return false;
        }
        self.next += 1;
        self.items.push((key, dropped));
        true
    }

    /// Lists potions in the backpack grid as `(key, item_type)` in row-major order (top row, then
    /// left column) as scanned by the belt (`0x5DA8C0`).
    pub fn potions(&self) -> Vec<(u32, u32)> {
        let mut placed: Vec<_> = self
            .grid
            .items
            .iter()
            .filter_map(|placed| {
                let (_, dropped) = self.items.iter().find(|(key, _)| *key == placed.key)?;
                crate::potions::kind(dropped.item)?;
                Some(((placed.at.1, placed.at.0), (placed.key, dropped.item)))
            })
            .collect();
        placed.sort_by_key(|&(at, _)| at);
        placed.into_iter().map(|(_, potion)| potion).collect()
    }

    /// Removes the item `key` from the grid permanently and clears its `Use:` binding (`0x5DA630`).
    pub fn take_out(&mut self, key: u32) -> Option<(Placed, Dropped)> {
        self.uses.retain(|(k, _)| *k != key);
        self.move_out(key)
    }

    /// Removes the item `key` from the grid while preserving any `Use:` binding (for transfers).
    pub fn move_out(&mut self, key: u32) -> Option<(Placed, Dropped)> {
        let index = self.items.iter().position(|(k, _)| *k == key)?;
        let placed = self.grid.remove(key)?;
        self.marked.retain(|&k| k != key);
        Some((placed, self.items.remove(index).1))
    }

    /// Inserts `dropped` of `size` at its first fit keeping `key`, or rebinding any `Use:` entry
    /// to a fresh key if `key` is already occupied in the grid.
    pub fn take_with_key(&mut self, key: u32, dropped: Dropped, size: (u8, u8)) -> bool {
        let colliding = self.items.iter().any(|(k, _)| *k == key);
        let target = if colliding { self.next } else { key };
        if self.grid.take(target, size).is_none() {
            return false;
        }
        if colliding {
            self.next += 1;
            for (k, _) in &mut self.uses {
                if *k == key {
                    *k = target;
                }
            }
        } else {
            self.next = self.next.max(key.saturating_add(1));
        }
        self.items.push((target, dropped));
        true
    }

    /// Restores a previously held item onto the cursor preserving its key and `Use:` binding, or
    /// falls back to the backpack grid when the cursor is already occupied.
    pub fn restore_held(&mut self, held: Held) {
        self.next = self.next.max(held.key.saturating_add(1));
        if self.held.is_none() {
            self.held = Some(held);
        } else {
            let _ = self.take_with_key(held.key, held.dropped, held.size);
        }
    }

    /// Iterates every item carried in the grid, worn slots, or cursor as `(key, &Dropped)`.
    fn carried(&self) -> impl Iterator<Item = (u32, &Dropped)> {
        self.items
            .iter()
            .chain(self.worn.iter().flatten())
            .map(|(key, item)| (*key, item))
            .chain(self.held.iter().map(|held| (held.key, &held.dropped)))
    }

    /// Collects the script names of every item carried in the pack plus any `extra` carried items
    /// (such as weapon-set halves), for NetScript condition `0x3A`.
    pub fn carried_names<'a>(
        &self,
        extra: impl IntoIterator<Item = &'a Dropped>,
    ) -> HashSet<String> {
        self.carried()
            .filter_map(|(_, item)| item.script.clone())
            .chain(extra.into_iter().filter_map(|item| item.script.clone()))
            .collect()
    }

    /// Removes the carried item matching lowercase script `name` from the grid, worn slots, or
    /// cursor (`DelNPC`, `0x497F80`), returning its item type.
    pub fn take_named(&mut self, name: &str) -> Option<u32> {
        let key = self
            .carried()
            .find(|(_, item)| named(item, name))
            .map(|(key, _)| key)?;
        self.uses.retain(|(k, _)| *k != key);
        if let Some((_, dropped)) = self.take_out(key) {
            return Some(dropped.item);
        }
        if let Some(worn) = self
            .worn
            .iter_mut()
            .find(|worn| worn.as_ref().is_some_and(|(k, _)| *k == key))
        {
            return worn.take().map(|(_, dropped)| dropped.item);
        }
        self.held
            .take_if(|held| held.key == key)
            .map(|held| held.dropped.item)
    }

    /// Detaches and returns the `Use:` function bound to `key` when the item leaves the pack.
    pub fn release_use(&mut self, key: u32) -> Option<String> {
        let index = self.uses.iter().position(|(k, _)| *k == key)?;
        Some(self.uses.remove(index).1)
    }

    /// Binds `function` as the `Use:` callback of the most recently allocated item key.
    pub fn bind_use(&mut self, function: String) {
        if let Some(key) = self.next.checked_sub(1) {
            self.uses.push((key, function));
        }
    }

    /// Returns the `Use:` callback bound to `key`, if any.
    pub fn use_of(&self, key: u32) -> Option<&str> {
        self.uses
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, function)| function.as_str())
    }

    /// Records `item` in `books` if not already present (`0x5DD5D0`), returning whether it was new.
    pub fn read(&mut self, item: u32) -> bool {
        if self.books.contains(&item) {
            return false;
        }
        self.books.push(item);
        true
    }

    /// Equips a picked-up `dropped` item into an empty `slot` (`sdk_EQUIP`, `0x558080`),
    /// returning whether it was equipped.
    pub fn wear_picked(&mut self, dropped: Dropped, slot: u8) -> bool {
        let Some(worn @ None) = self.worn.get_mut(usize::from(slot)) else {
            return false;
        };
        *worn = Some((self.next, dropped));
        self.next += 1;
        true
    }

    /// Adds `amount` to `gold`, clamping to `0..=MOST_GOLD` (`0x57FD80`).
    pub fn add_gold(&mut self, amount: i64) {
        let gold = i64::from(self.gold).saturating_add(amount);
        self.gold = u32::try_from(gold.clamp(0, MOST_GOLD)).unwrap_or(self.gold);
    }

    /// Places `dropped` of `size` onto an empty cursor (`0x5D9060`, `0x655580`), returning
    /// whether it was taken.
    pub fn hold(&mut self, dropped: Dropped, size: (u8, u8)) -> bool {
        if self.held.is_some() {
            return false;
        }
        self.held = Some(Held {
            key: self.next,
            dropped,
            size,
        });
        self.next += 1;
        true
    }

    /// Lifts the item at `cell` from the backpack grid onto an empty cursor (`0x5DA3D0`),
    /// clearing its script-placed mark (`0x5D9F00`).
    pub fn lift(&mut self, cell: (u8, u8)) -> bool {
        let key = self.grid.at(cell).map(|placed| placed.key);
        let lifted = lift_from((&mut self.items, &mut self.grid), &mut self.held, cell);
        if lifted {
            self.marked.retain(|&k| Some(k) != key);
        }
        lifted
    }

    /// Inserts `dropped` of `size` into the grid marked until moved (`CreateObj` `0x3F`,
    /// `0x48862D`–`0x48873E`, `0x5D9F00`) with optional `Use:` callback `uses`.
    pub fn give_marked(&mut self, dropped: Dropped, size: (u8, u8), uses: Option<String>) -> bool {
        if !self.take(dropped, size) {
            return false;
        }
        if let Some(key) = self.next.checked_sub(1) {
            self.marked.push(key);
        }
        if let Some(function) = uses {
            self.bind_use(function);
        }
        true
    }

    /// Returns whether `key` carries a script-placed highlight mark ([`Self::give_marked`]).
    pub fn marked(&self, key: u32) -> bool {
        self.marked.contains(&key)
    }

    /// Clears marks whose items are no longer present in the grid, returning whether any mark was
    /// removed.
    pub fn unmark_moved(&mut self) -> bool {
        let grid = &self.grid;
        let before = self.marked.len();
        self.marked
            .retain(|&key| grid.items.iter().any(|placed| placed.key == key));
        self.marked.len() != before
    }

    /// Places the cursor item into the backpack grid at `at` (`0x6C0150`).
    pub fn put_held(&mut self, at: (i32, i32)) -> Put {
        put_into((&mut self.items, &mut self.grid), &mut self.held, at)
    }

    /// Moves the item worn in `slot` onto an empty cursor with grid `size` (`0x556A30`).
    pub fn take_off(&mut self, slot: u8, size: (u8, u8)) -> bool {
        if self.held.is_some() {
            return false;
        }
        let Some((key, dropped)) = self.worn.get_mut(usize::from(slot)).and_then(Option::take)
        else {
            return false;
        };
        self.held = Some(Held { key, dropped, size });
        true
    }

    /// Equips the cursor item into `slot` (`sdk_EQUIP`), placing any previously worn item onto
    /// the cursor with grid `size`.
    pub fn put_on(&mut self, slot: u8, size: (u8, u8)) -> bool {
        let (Some(held), Some(worn)) = (self.held.clone(), self.worn.get_mut(usize::from(slot)))
        else {
            return false;
        };
        let old = worn.replace((held.key, held.dropped));
        self.held = old.map(|(key, dropped)| Held { key, dropped, size });
        true
    }

    /// Moves the item worn in `slot` of `size` into the grid at its first fit (UI event `0x2C`
    /// sub-kind 2).
    pub fn unwear(&mut self, slot: u8, size: (u8, u8)) -> bool {
        let Some(Some((key, dropped))) = self.worn.get(usize::from(slot)).cloned() else {
            return false;
        };
        if self.grid.take(key, size).is_none() {
            return false;
        }
        self.items.push((key, dropped));
        self.worn[usize::from(slot)] = None;
        true
    }

    /// Equips grid item `key` into `slot` (UI event `0x2C` sub-kind 1/3), moving any previously
    /// worn item of `old_size` into the vacated cell or its first fit, rolling back if no room.
    pub fn wear(&mut self, key: u32, slot: u8, old_size: (u8, u8)) -> bool {
        let Some(index) = self.items.iter().position(|(held, _)| *held == key) else {
            return false;
        };
        let Some(placed) = self.grid.remove(key) else {
            return false;
        };
        if let Some(&Some((old, _))) = self.worn.get(usize::from(slot))
            && !self.grid.place(old, placed.at, old_size)
            && self.grid.take(old, old_size).is_none()
        {
            self.grid.place(key, placed.at, placed.size);
            return false;
        }
        let (_, dropped) = self.items.remove(index);
        if let Some(old) = self.worn[usize::from(slot)].replace((key, dropped)) {
            self.items.push(old);
        }
        true
    }

    /// Places `dropped` of `size` directly into the grid at `at`, returning whether it fit.
    pub fn put(&mut self, dropped: Dropped, at: (u8, u8), size: (u8, u8)) -> bool {
        let key = self.next;
        if !self.grid.place(key, at, size) {
            return false;
        }
        self.next += 1;
        self.items.push((key, dropped));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dropped(kind: Kind, item: u32, amount: u32) -> Dropped {
        Dropped {
            kind,
            item,
            level: 0,
            key: 0,
            quality: 0,
            amount,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        }
    }

    fn named(item: u32, script: &str) -> Dropped {
        Dropped {
            script: Some(script.to_owned()),
            ..dropped(Kind::Other, item, 1)
        }
    }

    #[test]
    fn gold_clamps_and_non_gold_fills_grid() {
        let mut pack = Pack::default();
        assert!(pack.take(dropped(Kind::Gold, 5133, 37), (1, 1)));
        assert!(pack.take(dropped(Kind::Weapon, 1712, 1), (1, 3)));
        assert!(pack.take(dropped(Kind::Gold, 5132, 5), (1, 1)));
        assert!(pack.take(dropped(Kind::Other, 6005, 1), (1, 1)));
        assert_eq!(pack.gold, 42);
        assert_eq!(
            pack.items.iter().map(|(_, d)| d.item).collect::<Vec<_>>(),
            [1712, 6005]
        );
        assert_eq!(
            pack.grid.items.iter().map(|p| p.at).collect::<Vec<_>>(),
            [(0, 0), (0, 3)]
        );
        pack.gold = 0x7FFF_FFF0;
        pack.add_gold(1000);
        assert_eq!(pack.gold, 0x7FFF_FFFE);
        pack.add_gold(-0x7FFF_FFFF);
        assert_eq!(pack.gold, 0);

        let mut full = Pack::default();
        for _ in 0..160 {
            assert!(full.take(dropped(Kind::Other, 5171, 1), (1, 1)));
        }
        assert!(!full.take(dropped(Kind::Other, 5171, 1), (1, 1)));
    }

    #[test]
    fn potions_scan_row_major_and_skip_non_potions() {
        let mut pack = Pack::default();
        // Non-potion at (0,0); potions at (3,0), (0,1), (1,0).
        assert!(pack.put(dropped(Kind::Other, 6005, 1), (0, 0), (1, 1)));
        assert!(pack.put(dropped(Kind::Potion, 5171, 1), (3, 0), (1, 1)));
        assert!(pack.put(dropped(Kind::Potion, 5172, 1), (0, 1), (1, 1)));
        assert!(pack.put(dropped(Kind::Potion, 5170, 1), (1, 0), (1, 1)));
        let list = pack.potions();
        assert_eq!(
            list.iter().map(|&(_, item)| item).collect::<Vec<_>>(),
            [5170, 5171, 5172]
        );
        // Keys match the placed items.
        assert_eq!(list[0].0, pack.grid.at((1, 0)).unwrap().key);
        assert_eq!(list[1].0, pack.grid.at((3, 0)).unwrap().key);
        assert_eq!(list[2].0, pack.grid.at((0, 1)).unwrap().key);
    }

    #[test]
    fn kept_roundtrip_equipment_held_and_keys_cap() {
        let mut pack = Pack::default();
        assert!(pack.put(dropped(Kind::Potion, 5171, 1), (0, 0), (1, 1)));
        assert!(pack.put(dropped(Kind::Weapon, 1712, 1), (2, 0), (1, 3)));
        assert!(pack.wear_picked(dropped(Kind::Armour, 3005, 1), 2));
        assert!(pack.lift((2, 1)));
        assert!(pack.add_key(9001));

        let mut kept = pack.kept();
        assert!(kept.has_held());
        assert_eq!(kept.equipment(), [(2, 3005)]);

        let mut restored = Pack::default();
        restored.add_key(9999);
        restored.restore(kept.clone());
        assert_eq!(restored.held, pack.held);
        assert!(restored.keys.is_empty());
        assert_eq!(restored.put_held((2, 0)), Put::Placed);
        assert_eq!(restored.items.len(), 2);

        kept.clear_held();
        assert!(!kept.has_held());

        // Keys list caps at MAX_KEYS (256).
        let mut keys_pack = Pack::default();
        for i in 0..256 {
            assert!(keys_pack.add_key(i));
        }
        assert!(!keys_pack.add_key(999));
        assert_eq!(keys_pack.keys.len(), MAX_KEYS);
    }

    #[test]
    fn lift_from_and_put_into_handle_swap_sizes_and_refusals() {
        let mut items = vec![
            (10, dropped(Kind::Weapon, 1712, 1)),
            (20, dropped(Kind::Armour, 3005, 1)),
        ];
        let mut grid = Grid::default();
        assert!(grid.place(10, (0, 0), (1, 3)));
        assert!(grid.place(20, (2, 0), (2, 3)));
        let mut held = None;

        // Empty cell refuses lift; orphaned grid entry without matching `items` entry refuses lift.
        assert!(!lift_from((&mut items, &mut grid), &mut held, (9, 7)));
        assert!(grid.place(999, (10, 0), (1, 1)));
        assert!(!lift_from((&mut items, &mut grid), &mut held, (10, 0)));
        grid.remove(999);

        // Putting with empty cursor refuses.
        assert_eq!(
            put_into((&mut items, &mut grid), &mut held, (5, 0)),
            Put::Refused
        );

        // Lift weapon (1x3), refuse second lift while cursor full.
        assert!(lift_from((&mut items, &mut grid), &mut held, (0, 1)));
        assert!(!lift_from((&mut items, &mut grid), &mut held, (2, 0)));
        assert_eq!(held.as_ref().map(|h| (h.key, h.size)), Some((10, (1, 3))));

        // Swap onto armour (2x3): swapped cursor item preserves its 2x3 size!
        assert_eq!(
            put_into((&mut items, &mut grid), &mut held, (2, 0)),
            Put::Swapped(20)
        );
        assert_eq!(held.as_ref().map(|h| (h.key, h.size)), Some((20, (2, 3))));

        // Out-of-bounds put refuses without disturbing cursor.
        assert_eq!(
            put_into((&mut items, &mut grid), &mut held, (19, 6)),
            Put::Refused
        );
        assert_eq!(held.as_ref().map(|h| h.key), Some(20));

        // Clean placement empties cursor.
        assert_eq!(
            put_into((&mut items, &mut grid), &mut held, (5, 0)),
            Put::Placed
        );
        assert!(held.is_none());
        assert_eq!(items.len(), 2);
    }

    #[test]
    fn uses_marks_books_keys_and_restore_held() {
        let mut pack = Pack::default();
        // `bind_use` before any item is a no-op.
        pack.bind_use("orphan".into());
        assert!(pack.uses.is_empty());

        assert!(pack.give_marked(
            dropped(Kind::Other, 6080, 1),
            (1, 1),
            Some("heilung".into())
        ));
        assert!(pack.give_marked(dropped(Kind::Other, 6081, 1), (1, 1), None));
        let k0 = pack.items[0].0;
        let k1 = pack.items[1].0;
        assert!(pack.marked(k0) && pack.marked(k1));
        assert_eq!(pack.use_of(k0), Some("heilung"));
        assert_eq!(pack.use_of(k1), None);
        assert!(!pack.unmark_moved());

        // Lifting k0 clears only k0's mark; k1 stays marked.
        assert!(pack.lift((0, 0)));
        assert!(!pack.marked(k0) && pack.marked(k1));
        assert_eq!(pack.put_held((0, 0)), Put::Placed);

        // `move_out` keeps `uses` while removing item + mark; `take_out` clears `uses`.
        let (placed, item0) = pack.move_out(k0).unwrap();
        assert_eq!(placed.at, (0, 0));
        assert_eq!(pack.use_of(k0), Some("heilung"));
        assert!(pack.move_out(999).is_none());

        // `take_with_key` keeps an unused key and advances `next`; on collision rebinds `uses`.
        assert!(pack.take_with_key(50, dropped(Kind::Other, 6082, 1), (1, 1)));
        assert!(pack.take(dropped(Kind::Other, 6083, 1), (1, 1)));
        assert_eq!(pack.items.last().unwrap().0, 51);
        pack.uses.push((50, "use_50".into()));
        assert!(pack.take_with_key(50, item0, (1, 1)));
        assert_eq!(pack.items.last().unwrap().0, 52);
        // Subsequent allocation observes the incremented `next` (53).
        assert!(pack.take(dropped(Kind::Other, 6084, 1), (1, 1)));
        assert_eq!(pack.items.last().unwrap().0, 53);
        assert_eq!(pack.use_of(50), None);
        assert_eq!(pack.use_of(52), Some("use_50"));
        assert_eq!(pack.release_use(52).as_deref(), Some("use_50"));
        assert_eq!(pack.release_use(52), None);
        // `take_out` drops only its own `Use:` binding.
        pack.uses.push((51, "keep_51".into()));
        pack.uses.push((52, "drop_52".into()));
        assert!(pack.take_out(52).is_some());
        assert_eq!(pack.use_of(51), Some("keep_51"));
        assert_eq!(pack.use_of(52), None);

        // `unmark_moved` removes marks for items that left the grid (e.g. via `wear`).
        assert!(pack.wear(k1, 0, (1, 1)));
        assert!(pack.unmark_moved());
        assert!(!pack.marked(k1));
        assert!(!pack.unmark_moved());

        // `restore_held` puts onto empty cursor and advances `next`; when occupied, puts in grid.
        pack.restore_held(Held {
            key: 80,
            dropped: dropped(Kind::Other, 6090, 1),
            size: (1, 1),
        });
        assert_eq!(pack.held.as_ref().map(|h| h.key), Some(80));
        assert!(pack.take(dropped(Kind::Other, 6091, 1), (1, 1)));
        assert_eq!(pack.items.last().unwrap().0, 81);
        pack.restore_held(Held {
            key: 82,
            dropped: dropped(Kind::Other, 6092, 1),
            size: (1, 1),
        });
        assert!(pack.items.iter().any(|&(k, _)| k == 82));

        // Books deduplicate.
        assert!(pack.read(4097));
        assert!(pack.read(4125));
        assert!(!pack.read(4097));
        assert_eq!(pack.books, [4097, 4125]);

        // Full grid rejects `give_marked`, `take_with_key`, and `put`.
        let mut full = Pack::default();
        for _ in 0..160 {
            assert!(full.take(dropped(Kind::Other, 1, 1), (1, 1)));
        }
        assert!(!full.give_marked(dropped(Kind::Other, 2, 1), (1, 1), Some("u".into())));
        assert!(full.marked.is_empty() && full.uses.is_empty());
        assert!(!full.take_with_key(0, dropped(Kind::Other, 2, 1), (1, 1)));
        assert!(!full.put(dropped(Kind::Other, 2, 1), (0, 0), (1, 1)));
    }

    #[test]
    fn carried_names_take_named_and_prune_unknown_cover_grid_worn_and_cursor() {
        let mut pack = Pack::default();
        // Put an unrelated item first so `named` cannot spuriously match the first element.
        assert!(pack.give_marked(dropped(Kind::Other, 5, 1), (1, 1), Some("u_keep".into())));
        let keep_key = pack.items[0].0;
        assert!(pack.give_marked(named(10, "res:grid"), (1, 1), Some("u_grid".into())));
        assert!(pack.wear_picked(named(20, "res:worn"), 3));
        assert!(pack.hold(named(30, "res:held"), (1, 1)));
        let held_key = pack.held.as_ref().unwrap().key;
        pack.uses.push((held_key, "u_held".into()));
        // Verify `hold` incremented `next` past `held_key`.
        assert!(pack.take(dropped(Kind::Other, 6, 1), (1, 1)));
        assert_eq!(pack.items.last().unwrap().0, held_key + 1);
        let extra = [named(40, "res:set")];

        let names = pack.carried_names(&extra);
        assert_eq!(
            names,
            HashSet::from([
                "res:grid".to_owned(),
                "res:worn".to_owned(),
                "res:held".to_owned(),
                "res:set".to_owned(),
            ])
        );

        // Take cursor and worn before grid; unrelated `u_keep` binding must survive.
        assert_eq!(pack.take_named("res:missing"), None);
        assert_eq!(pack.take_named("res:held"), Some(30));
        assert_eq!(pack.use_of(keep_key), Some("u_keep"));
        assert_eq!(pack.use_of(held_key), None);
        assert_eq!(pack.take_named("res:worn"), Some(20));
        assert_eq!(pack.use_of(keep_key), Some("u_keep"));
        assert_eq!(pack.take_named("res:grid"), Some(10));
        assert_eq!(pack.use_of(keep_key), Some("u_keep"));
        assert!(pack.worn.iter().all(Option::is_none) && pack.held.is_none());
        assert_eq!(pack.items.len(), 2);

        // `prune_unknown` strips bad items from grid, cursor, and worn while keeping known ones.
        let mut p = Pack::default();
        assert!(p.give_marked(
            dropped(Kind::Other, 100, 1),
            (1, 1),
            Some("keep_grid".into())
        ));
        assert!(p.give_marked(
            dropped(Kind::Other, 200, 1),
            (1, 1),
            Some("bad_grid".into())
        ));
        let keep_grid_k = p.items[0].0;
        let bad_grid_k = p.items[1].0;
        assert!(p.wear_picked(dropped(Kind::Armour, 101, 1), 0));
        let keep_worn_k = p.worn[0].as_ref().unwrap().0;
        p.uses.push((keep_worn_k, "keep_worn".into()));
        p.marked.push(keep_worn_k);
        assert!(p.wear_picked(dropped(Kind::Armour, 201, 1), 1));
        let bad_worn_k = p.worn[1].as_ref().unwrap().0;
        p.uses.push((bad_worn_k, "bad_worn".into()));
        p.marked.push(bad_worn_k);
        assert!(p.hold(dropped(Kind::Other, 202, 1), (1, 1)));
        let bad_held_k = p.held.as_ref().unwrap().key;
        p.uses.push((bad_held_k, "bad_held".into()));
        p.marked.push(bad_held_k);

        assert_eq!(p.prune_unknown(|id| id < 200), 3);
        assert_eq!(p.items.len(), 1);
        assert_eq!(p.items[0].0, keep_grid_k);
        assert!(p.grid.items.len() == 1 && p.grid.items[0].key == keep_grid_k);
        assert!(p.held.is_none());
        assert!(p.worn[0].is_some() && p.worn[1].is_none());
        assert_eq!(p.use_of(keep_grid_k), Some("keep_grid"));
        assert_eq!(p.use_of(keep_worn_k), Some("keep_worn"));
        assert_eq!(p.use_of(bad_grid_k), None);
        assert_eq!(p.use_of(bad_worn_k), None);
        assert_eq!(p.use_of(bad_held_k), None);
        assert!(p.marked(keep_grid_k) && p.marked(keep_worn_k));
        assert!(!p.marked(bad_grid_k) && !p.marked(bad_worn_k) && !p.marked(bad_held_k));

        // Known cursor item is preserved.
        assert!(p.hold(dropped(Kind::Other, 102, 1), (1, 1)));
        assert_eq!(p.prune_unknown(|id| id < 200), 0);
        assert!(p.held.is_some());
    }

    #[test]
    fn wear_unwear_put_on_take_off_and_rollback_when_full() {
        let mut pack = Pack::default();
        assert!(pack.put(dropped(Kind::Armour, 3005, 1), (0, 0), (2, 2)));
        assert!(pack.put(dropped(Kind::Armour, 3006, 1), (4, 0), (1, 1)));

        // Out-of-range and empty-cursor guards.
        assert!(!pack.wear_picked(dropped(Kind::Armour, 1, 1), SLOTS));
        assert!(!pack.put_on(0, (2, 2)));
        assert!(!pack.take_off(0, (2, 2)));
        assert!(!pack.unwear(0, (2, 2)));
        assert!(!pack.wear(999, 0, (2, 2)));

        // Lift, put_on (invalid slot refused, valid slot equips), swap on cursor, take_off.
        assert!(pack.lift((0, 0)));
        assert!(!pack.put_on(SLOTS, (2, 2)));
        assert!(pack.put_on(0, (2, 2)));
        assert!(pack.held.is_none());
        assert_eq!(pack.worn[0].as_ref().map(|(_, d)| d.item), Some(3005));

        // Lift second, put_on swaps first onto cursor with provided size.
        assert!(pack.lift((4, 0)));
        assert!(!pack.take_off(0, (2, 2))); // cursor full
        assert!(pack.put_on(0, (2, 2)));
        assert_eq!(
            pack.held.as_ref().map(|h| (h.dropped.item, h.size)),
            Some((3005, (2, 2)))
        );
        assert_eq!(pack.put_held((0, 0)), Put::Placed);

        // `wear` from grid swaps into slot; when old item (1x1) doesn't fit in vacated 1x1 cell
        // vs bigger old item (2x2) falling back to `first_fit`.
        let k3005 = pack.grid.at((0, 0)).unwrap().key;
        assert!(pack.wear(k3005, 0, (1, 1)));
        assert_eq!(pack.worn[0].as_ref().map(|(_, d)| d.item), Some(3005));
        assert_eq!(pack.grid.at((0, 0)).map(|p| p.size), Some((1, 1)));

        // Surround (0, 0) so swapping a 1x1 into slot 0 (which holds 2x2) must fall back to first_fit.
        assert!(pack.put(dropped(Kind::Other, 99, 1), (1, 0), (1, 1)));
        let k3006 = pack.grid.at((0, 0)).unwrap().key;
        assert!(pack.wear(k3006, 0, (2, 2)));
        assert_eq!(pack.worn[0].as_ref().map(|(_, d)| d.item), Some(3006));
        assert!(
            pack.grid
                .items
                .iter()
                .any(|p| p.key == k3005 && p.size == (2, 2))
        );

        // `take_off` + `put_on` + `unwear`.
        assert!(pack.take_off(0, (1, 1)));
        assert_eq!(pack.held.as_ref().map(|h| h.dropped.item), Some(3006));
        assert!(pack.put_on(0, (1, 1)));
        assert!(pack.unwear(0, (1, 1)));
        assert!(pack.worn[0].is_none());

        // Full grid causes both `unwear` failure and `wear` swap rollback.
        let mut full = Pack::default();
        assert!(full.wear_picked(dropped(Kind::Armour, 3010, 1), 0));
        for _ in 0..160 {
            assert!(full.take(dropped(Kind::Other, 1, 1), (1, 1)));
        }
        assert!(!full.unwear(0, (2, 2)));
        assert_eq!(full.worn[0].as_ref().map(|(_, d)| d.item), Some(3010));
        let swap_key = full.grid.at((0, 0)).unwrap().key;
        assert!(!full.wear(swap_key, 0, (2, 2)));
        // Rollback kept the 1x1 item at (0,0) and the 2x2 item in slot 0.
        assert_eq!(full.grid.at((0, 0)).map(|p| p.key), Some(swap_key));
        assert_eq!(full.worn[0].as_ref().map(|(_, d)| d.item), Some(3010));
    }
}
