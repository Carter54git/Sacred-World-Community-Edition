//! The hero picks up the items on the ground (#911; docs/re/items.md, "Picking up"). A press of
//! the left button that goes to no attack, on an item lying under the cursor, sends the hero to
//! the item's point and 25 along both axes, as the AI's state 1 walks a creature to an item
//! (`0x53A170`); standing, within a hero's reach of 100 and with a straight line of walkable
//! cells to it (`0x4FCC80`), the hero turns to it and plays its pick-up, taking it once half the
//! clip has played (#1219), else it gives up. Gold goes into the hero's purse (`0x57FD80`), a
//! weapon that the hero may use into its hand, a half of the selected weapon set, where both
//! halves are empty (#1608), another item that it may use into the first empty slot of its class
//! that takes it (#1601), and any other item into its pack, or onto the empty cursor while the
//! items' page shows (#1269).
//!
//! The bar's Collect button and the key A send the hero collecting (the creature event `0x113`,
//! the AI's state 12 without a target, `0x4EC560`; #1408, #1591): it walks to the first item about
//! it that it may carry,
//! by square rings of cells out to 19, plays its pick-up there and takes every item on the 3 × 3
//! cells about it at the clip's half, and looks again as the clip ends, until nothing is left;
//! the items still in flight among them, out of the air (#1646).
//!
//! What the hero carries is kept here too ([`Pack`]): its gold, the backpack's items and their
//! grid, the main quest's items, the item on the cursor, the items worn, the books read and the
//! laid items' `Use:` functions, and what a save keeps of them ([`Kept`]).

use std::collections::HashMap;
use std::time::Duration;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use opensacred_data::heroes::Carried;
use opensacred_rules::drops::{Dropped, Kind};
use opensacred_rules::equipment::{BOW, CROSSBOW, TORCHES};
use opensacred_rules::inventory::{Grid, Placed, Put};

use crate::attack::{self, Aim};
use crate::doors::Opens;
use crate::drops::{Flying, Lying};
use crate::fight;
use crate::frame::{Control, Step, Unpaused};
use crate::game::AppState;
use crate::hero::{self, Body};
use crate::hud::Pointer;
use crate::npcs::QuestItem;
use crate::paths;
use crate::sfx;
use crate::terrain::{Heights, Level};

/// How far along both axes from the item's point the hero walks to (`+0x158`, `+0x15C`).
const BESIDE: f32 = 25.0;
/// A hero's reach of an item it takes (`0x53A170`: 100 for an id up to 16).
const REACH: f32 = 100.0;
/// The sounds of the items taken (docs/re/sound.md, "Items, gold and levels"): gold
/// (`GOLD01`), an item into the pack (`PICKUP01`) and a quest's item (`UI_QUESTBOOK_WRITING`);
/// an item put on in a hand or a slot sounds its category's put (`held::put_sound`).
const GOLD: u32 = 7100;
pub const INTO_THE_PACK: u32 = 7103;
pub const QUESTS_ITEM: u32 = 7117;

/// The most gold the handler keeps (`0x57FD80`).
const MOST_GOLD: i64 = 0x7FFF_FFFE;

/// Plays the gold's sounds that the gold's changes owe ([`Pack::add_gold`], #1792). The pack is
/// written only where sounds are owed: written at every frame, it was changed at every frame,
/// and the backpack laid its items and their sockets' icons out anew at every frame (#2718).
fn gold_sounds(mut pack: ResMut<Pack>, mut sounds: MessageWriter<sfx::Play>) {
    if pack.gold_sounds == 0 {
        return;
    }
    for _ in 0..std::mem::take(&mut pack.gold_sounds) {
        sounds.write(gold_sound());
    }
}

/// The gold's sound, as the gold adder plays it (`0x57FD80`, the event (9, `0x83`)): `GOLD01` at a
/// rate factor of 0.3 + 0.4 `rand()`/32767, not at a place.
pub(crate) fn gold_sound() -> sfx::Play {
    sfx::Play {
        sound: sfx::Of::Id(GOLD),
        at: None,
        rate: (0.3, sfx::Roll::Share(0.4)),
    }
}

/// The item that the hero was sent to by a click, which it takes as it stands near.
#[derive(Component)]
pub struct Picks(Entity);

impl Picks {
    /// The hero sent to take `item`, for the other modules' tests.
    #[cfg(test)]
    pub(crate) fn of(item: Entity) -> Self {
        Self(item)
    }
}

/// The hero's walk to take an item as a save keeps it (#3763): the item by its name.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedPicks {
    #[serde(with = "crate::names::required")]
    target: Entity,
}

impl bevy::ecs::entity::MapEntities for SavedPicks {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.target = mapper.get_mapped(self.target);
    }
}

impl crate::doings::Saves for Picks {
    type Saved = SavedPicks;

    fn saved(&self, _: &crate::doings::Moment) -> Option<SavedPicks> {
        Some(SavedPicks { target: self.0 })
    }

    fn again(saved: SavedPicks, _: &crate::doings::Moment) -> Option<Self> {
        Some(Self(crate::names::found(Some(saved.target))?))
    }
}

/// A pick-up under way, which a save keeps as the walk to its item where it has not taken it
/// yet, and none once taken: its load takes it from the walk again (#3763).
impl crate::doings::Saves for Picking {
    type Saved = SavedPicks;

    fn saved(&self, _: &crate::doings::Moment) -> Option<SavedPicks> {
        (!self.taken).then_some(SavedPicks { target: self.item })
    }

    fn again(_: SavedPicks, _: &crate::doings::Moment) -> Option<Self> {
        None
    }
}

/// The hero playing its pick-up of `item` (the motion 172, `0x53A170`'s sub-state 3): the clip's
/// node and length, and whether it took the item, which it does at the clip's half
/// (`cCreature::pickupItem`, `0x558080`); the order ends with the clip (#1219).
#[derive(Component)]
pub struct Picking {
    item: Entity,
    node: AnimationNodeIndex,
    length: f32,
    taken: bool,
}

/// The pick-up's clip's rate over the attack speed's, which the other motions of the standing
/// action's order play at alone (`0x544BD2`, #1255).
const RATE: f32 = 1.8;
/// The blend into the pick-up's clip, over its rate (`0x593320`'s 0.25, seen in the original,
/// #1255; **hypothesis**: seconds, as for the arts).
const BLEND: f32 = 0.25;
/// The longest clip that the pick-up waits for: a clip of times longer, or negative, takes the
/// item at once (`0x558080`).
const SANE: f32 = 10.0;

/// The rings of cells about the hero's cell that the collecting searches, 0 to 19 (`0x4EC560`).
const COLLECTS_WITHIN: i32 = 19;
/// How near an item's point the collecting hero stops (`+0x176`).
const COLLECT_STOP: f32 = 20.0;
/// How long before its pick-up's clip ends the collecting hero looks again, in seconds of the
/// game (`0x4EC560`'s sub-state 3; **hypothesis**: of the clip's time at its rate).
const LOOKS_AGAIN: f32 = 0.2;
/// How far an item may lie above or below the height that the hero's level gives at its point and
/// still lie on the hero's layer, which the collecting searches (**estimate**: well within a
/// floor's height; the items at rest keep no layer of their own, [`on_layer`]).
const SAME_LAYER: f32 = 20.0;

/// The hero collecting the items about it (the AI's state 12 without a target, `0x4EC560`), as the
/// bar's Collect button, the key A or the command `collect` sends it ([`collect`]).
#[derive(Component, Clone, Copy, Debug)]
pub struct Collects(Collecting);

/// The hero's collecting as a save keeps it (#3763): looking for its next item, or walking to it
/// by its name; a pick-up under way looks again.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedCollects {
    #[serde(with = "crate::names::optional")]
    walking: Option<Entity>,
}

impl bevy::ecs::entity::MapEntities for SavedCollects {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.walking = self.walking.map(|item| mapper.get_mapped(item));
    }
}

impl crate::doings::Saves for Collects {
    type Saved = SavedCollects;

    fn saved(&self, _: &crate::doings::Moment) -> Option<SavedCollects> {
        Some(SavedCollects {
            walking: match self.0 {
                Collecting::Walking(item) => Some(item),
                _ => None,
            },
        })
    }

    fn again(saved: SavedCollects, _: &crate::doings::Moment) -> Option<Self> {
        Some(Self(match crate::names::found(saved.walking) {
            Some(item) => Collecting::Walking(item),
            None => Collecting::Seeking,
        }))
    }
}

impl Collects {
    /// Whether it plays its pick-up, whose clip the hero's walk leaves alone (`hero::run`).
    pub fn picks_up(&self) -> bool {
        matches!(self.0, Collecting::Picking { .. })
    }

    /// A seeking collect state (AI state 12) for tests.
    #[cfg(test)]
    pub(crate) fn seeking() -> Self {
        Self(Collecting::Seeking)
    }
}

/// Where the collecting stands.
#[derive(Clone, Copy, Debug)]
enum Collecting {
    /// It looks for the next item (the sub-state 0).
    Seeking,
    /// It walks to the item.
    Walking(Entity),
    /// It plays its pick-up (the sub-state 3): the clip's node, its length and rate, and whether
    /// it took the items about it at the clip's half, once a clip (`+0x134`).
    Picking {
        node: AnimationNodeIndex,
        length: f32,
        rate: f32,
        taken: bool,
    },
}

/// What the hero carries: its gold (the stats' word `+0x46`), and the items it picked up, in the
/// order taken.
#[derive(Resource, Default, Debug)]
pub struct Pack {
    pub gold: u32,
    /// The items in the backpack, each by its key in the grid, in the order taken, and the grid
    /// (#1268), and the next key.
    pub items: Vec<(u32, Dropped)>,
    pub grid: Grid,
    next: u32,
    /// The main quest's items, which the scripts' collecting keeps (`SetOnCollect`, #1021), the
    /// quests' items that the scripts laid and the hero took, and those they gave it (#1256).
    pub quest: Vec<Dropped>,
    /// The item on the cursor (`cMouse +0x68`, #1269).
    pub held: Option<Held>,
    /// The items worn in the equipment window's slots, each by its key (#1289); the classes'
    /// default items, which the window does not show, not among them.
    pub worn: [Option<(u32, Dropped)>; opensacred_rules::equipment::SLOTS as usize],
    /// The gold's sounds that its changes owe ([`Pack::add_gold`]).
    gold_sounds: u32,
    /// The types of the books read, each once, in the order read (the inventory entry's list at
    /// `+0xC`, `0x5DD5D0`; #1358), which the quest book's window shows (#1091).
    pub books: Vec<u32>,
    /// The `Use:` functions of the items that the scripts laid, by their keys (`CreateObj`'s
    /// `0x83`, the script manager's list at `+0x358`; #1272).
    pub uses: Vec<(u32, String)>,
    /// The items used up since `sparkles` last looked, their places in the grid and their types,
    /// each of which sparkles (`0x5D8000`, #1272).
    pub used: Vec<(Placed, u32)>,
    /// The keys of the items that the scripts put into the grid, marked until they are moved (the
    /// cells' mark `0x40`, `0x5D9F00`; [`Pack::give_marked`], #3543).
    marked: Vec<u32>,
}

/// What a save keeps of the pack (`saves`, #1957): the gold, the backpack's items and grid and
/// its next key, the quests' items, the item on the cursor, which the load puts back on the
/// cursor as the original's does (docs/re/saves.md, "The file", #2822), the items worn, the
/// books read and the laid items' functions.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Kept {
    gold: u32,
    items: Vec<(u32, Dropped)>,
    grid: Grid,
    next: u32,
    quest: Vec<Dropped>,
    held: Option<Held>,
    worn: [Option<(u32, Dropped)>; opensacred_rules::equipment::SLOTS as usize],
    books: Vec<u32>,
    uses: Vec<(u32, String)>,
    marked: Vec<u32>,
}

impl Kept {
    /// The items it wears in the equipment's slots by the slots, the hands' not among them, which
    /// the weapon sets hold (`saves::Character::equipment` adds them, #2551).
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

    /// Whether an item is held on the cursor.
    #[cfg(test)]
    pub(crate) fn has_held(&self) -> bool {
        self.held.is_some()
    }
}

impl Pack {
    /// What a save keeps of it.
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

    /// The pack of a save, in place of this one.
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
        self.used.clear();
    }
}

/// Takes the item over the cell `cell` of a grid and its items onto the cursor `held` where it
/// holds nothing (`0x5DA3D0`): whether one went. The backpack's and a town stash's alike.
pub(crate) fn lift_from(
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

/// Puts the item on the cursor `held` at the cell `at` of a grid and its items (`0x6C0150`,
/// `0x6ACFC0`): where it fits, the cursor emptied; over exactly one item, that one onto the cursor
/// in its place; else nothing.
pub(crate) fn put_into(
    (items, grid): (&mut Vec<(u32, Dropped)>, &mut Grid),
    held: &mut Option<Held>,
    at: (i32, i32),
) -> Put {
    let Some(holding) = held.clone() else {
        return Put::Refused;
    };
    // The sizes of the items in the grid, before the put takes one out.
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

/// An item on the cursor: its key in the grid, the item and its size in cells. Its name in the
/// saves' layout is its own, apart from `npcs::Held`'s, as the layout's test tells the structures
/// by their names (`saves`, #2306); RON writes no struct names.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename = "CursorItem")]
pub struct Held {
    pub key: u32,
    pub dropped: Dropped,
    pub size: (u8, u8),
}

/// An item that the hero picked up (or received into its backpack via `CreateObj` `0x3F`), its
/// type, for the events' channel (`events`, #5758).
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Taken(pub u32);

/// Marks a lying item that has already passed `cCreature::pickupItem`'s `SetOnCollect` check
/// without being counted (`+0x14` bit `0x4000`, `0x558175`; docs/re/items.md, "What becomes of
/// the item"), including items dropped from the backpack or cursor (`held`).
#[derive(Component, Clone, Copy, Debug)]
pub struct Counted;

/// The item types that active `SetOnCollect` counts want, paired with the count left on each
/// entry (`0x4AAAE0`, `scripts::Live::wanted_collect`): a creature-typed count lists every active
/// `SetDrop` item of that creature. Checked in [`Taking::take`] before `QuestItem`, equipment,
/// cursor and backpack (`0x558175`).
#[derive(Resource, Default, Clone, Debug, PartialEq, Eq)]
pub struct Wanted(pub Vec<(Vec<u32>, u32)>);

impl Wanted {
    /// Whether an active `SetOnCollect` entry wants `item`.
    pub fn wants(&self, item: u32) -> bool {
        self.0
            .iter()
            .any(|(items, left)| *left > 0 && items.contains(&item))
    }

    /// Claims one unit of `item` from the first matching entry, removing it at 0: whether an
    /// entry claimed it.
    pub fn claim(&mut self, item: u32) -> bool {
        let Some(at) = self
            .0
            .iter()
            .position(|(items, left)| *left > 0 && items.contains(&item))
        else {
            return false;
        };
        self.0[at].1 -= 1;
        if self.0[at].1 == 0 {
            self.0.remove(at);
        }
        true
    }
}

/// A lying item claimed by an active `SetOnCollect` count before the other pickup branches
/// (`cCreature::pickupItem` at `0x558175`, `0x4AAAE0`), for `scripts::collect` to count, record in
/// the main quest items list (`0x5D8280`), and run any `Take:` function (`0x4A71F0`).
#[derive(Message, Clone, Debug)]
pub struct TakenForCollect {
    /// The item's type.
    pub item: u32,
    /// Its script name, if any, by whose key it enters the main quest items list.
    pub name: Option<String>,
    /// Its `Take:` function, if any, run after `SetOnCollect` and `addMainQuestItem`.
    pub take: Option<String>,
}

/// An item that the hero used, its type: a potion drunk from the pack or given to a follower, a
/// book or a rune read, an item whose `Use:` function the scripts run (`belt`, `mercenaries`,
/// `runes`), which the events' channel tells (`events`, #5758).
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spent(pub u32);

/// A quest's item that the scripts laid in the world and the hero took (`npcs::QuestItem`,
/// #1256): its type, the function its taking runs, which `scripts` runs, and its placement, which
/// `npcs` places no more.
#[derive(Message, Clone, Debug)]
pub struct TakenForQuest {
    pub item: u32,
    pub take: Option<String>,
    pub index: Option<usize>,
    /// Its script name, by whose key it enters the hero's list of the main quest's items
    /// (#1257).
    pub name: Option<String>,
}

/// An item that the scripts' `CreateObj` laid and the hero took (`npcs::ScriptItem`, #1296): its
/// placement, which `npcs` places no more.
#[derive(Message, Clone, Copy, Debug)]
pub struct TakenPlaced(pub usize);

/// The function of its taking that an item the scripts laid, no quest's, names, which `scripts`
/// runs as the hero takes the item (`Take:`; the pick-up, `0x558080`, runs it whichever way the
/// item goes, into the backpack, the hand or onto the cursor; seen in the original, #2891).
#[derive(Message, Clone, Debug)]
pub struct TakenToRun(pub String);

/// A drop that keeps the `Use:` function of the pack's item that it was, dropped beside the
/// hero, which it gives the pack again as the hero takes it (#3099): the original drops the
/// same item, of the same id, so the script manager's entry of its id stays (`0x611620`).
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct KeptUse(pub String);

/// Takes the item of the script name `name` out of the hero's slots, as a `DelNPC` of the name
/// does (`0x497F80`, #3147): out of its pack ([`Pack::take_named`]), else out of its weapon sets
/// (#3217).
pub(crate) fn take_named(world: &mut World, name: &str) {
    let name = name.to_lowercase();
    if let Some(mut pack) = world.get_resource_mut::<Pack>()
        && let Some(item) = pack.take_named(&name)
    {
        info!("pickup: the scripts take {name}, a {item}, out of the hero's pack");
        return;
    }
    if let Some(mut sets) = world.get_resource_mut::<crate::sets::WeaponSets>()
        && let Some(half) = sets
            .halves
            .iter_mut()
            .flatten()
            .find(|half| half.as_ref().is_some_and(|item| named(item, &name)))
        && let Some(item) = half.take()
    {
        info!(
            "pickup: the scripts take {name}, a {}, out of the hero's weapon sets",
            item.item
        );
    }
}

/// Whether `item` is of the script name `name`, lower case.
fn named(item: &Dropped, name: &str) -> bool {
    item.script.as_deref() == Some(name)
}

/// An item that the scripts give the hero straight among the main quest's items, its type
/// (`CreateObj` of `0x61` or `0x62` without `0x8E`, `0x4868F6`; #1256).
#[derive(Message, Clone, Copy, Debug)]
pub struct Given(pub u32);

impl Pack {
    /// Takes `dropped`: gold into the purse, held below `0x7FFFFFFF` (`0x57FD80`), any other item
    /// of `size` into the backpack's grid at its first fit by columns (`0x5DABA0`): whether it
    /// did, none without room (`0x5592B0`).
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

    /// The potions in the grid by their keys and types, in its order row by row, as the belt
    /// looks for them (`0x5DA8C0`, #1311): by their top rows, then their left columns.
    pub fn potions(&self) -> Vec<(u32, u32)> {
        let mut placed: Vec<_> = self
            .grid
            .items
            .iter()
            .filter_map(|placed| {
                let (_, dropped) = self.items.iter().find(|(key, _)| *key == placed.key)?;
                opensacred_rules::potions::kind(dropped.item)?;
                Some(((placed.at.1, placed.at.0), (placed.key, dropped.item)))
            })
            .collect();
        placed.sort_by_key(|&(at, _)| at);
        placed.into_iter().map(|(_, potion)| potion).collect()
    }

    /// Takes the item of the key `key` out of the grid for good, as a potion drunk is used up
    /// (`0x5DEBC0`, #1311), to sparkle where it was (`0x5D8000`, #1272): the item, none where the
    /// grid holds no such key.
    pub fn use_up(&mut self, key: u32) -> Option<Dropped> {
        let (placed, dropped) = self.take_out(key)?;
        self.used.push((placed, dropped.item));
        Some(dropped)
    }

    /// Takes the item of the key `key` out of the grid for good with no sparkle, as a `Use:`
    /// function's item leaves it (`0x5DA630`, #1272): its place and the item.
    pub fn take_out(&mut self, key: u32) -> Option<(Placed, Dropped)> {
        let index = self.items.iter().position(|(k, _)| *k == key)?;
        let placed = self.grid.remove(key)?;
        self.uses.retain(|(k, _)| *k != key);
        self.marked.retain(|&k| k != key);
        Some((placed, self.items.remove(index).1))
    }

    /// The items that the pack holds: in the grid, worn, or on the cursor.
    fn carried(&self) -> impl Iterator<Item = (u32, &Dropped)> {
        self.items
            .iter()
            .chain(self.worn.iter().flatten())
            .map(|(key, item)| (*key, item))
            .chain(self.held.iter().map(|held| (held.key, &held.dropped)))
    }

    /// The script names of the items that the hero carries, in the pack and in `sets`, by which
    /// the test `0x3A` answers (#3147, #3217): each item keeps its own wherever it goes.
    pub fn carried_names(
        &self,
        sets: Option<&crate::sets::WeaponSets>,
    ) -> std::collections::HashSet<String> {
        let in_sets = sets
            .into_iter()
            .flat_map(|sets| sets.halves.iter().flatten().flatten());
        self.carried()
            .map(|(_, item)| item)
            .chain(in_sets)
            .filter_map(|item| item.script.clone())
            .collect()
    }

    /// Takes the item of the script name `name`, lower case, out of the pack for good, as a
    /// `DelNPC` of the name takes it out of the hero's slots (`0x497F80`, #3147): from the grid, a
    /// worn slot or the cursor; its type, none where the pack holds none of the name.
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

    /// Lets go the `Use:` function of the item of the key `key` as the item leaves the pack for
    /// the world, the function itself, which its drop keeps ([`KeptUse`], #3099).
    pub fn release_use(&mut self, key: u32) -> Option<String> {
        let index = self.uses.iter().position(|(k, _)| *k == key)?;
        Some(self.uses.remove(index).1)
    }

    /// Gives the item taken last, into the grid or onto the cursor, the `Use:` function
    /// `function` (#1272).
    pub fn bind_use(&mut self, function: String) {
        if let Some(key) = self.next.checked_sub(1) {
            self.uses.push((key, function));
        }
    }

    /// The `Use:` function of the item of the key `key`, none for an item without one.
    pub fn use_of(&self, key: u32) -> Option<&str> {
        self.uses
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, function)| function.as_str())
    }

    /// Adds the book of the type `item` to the books read where it is not among them
    /// (`0x5DD5D0`): whether it was new.
    pub fn read(&mut self, item: u32) -> bool {
        if self.books.contains(&item) {
            return false;
        }
        self.books.push(item);
        true
    }

    /// Puts `dropped`, picked up, on in `slot` where nothing is worn there (`sdk_EQUIP` of
    /// `0x558080`, #1601): whether it went.
    pub fn wear_picked(&mut self, dropped: Dropped, slot: u8) -> bool {
        let Some(worn @ None) = self.worn.get_mut(usize::from(slot)) else {
            return false;
        };
        *worn = Some((self.next, dropped));
        self.next += 1;
        true
    }

    /// Adds `amount` to the gold as the gold's handler does (`0x57FD80`): a loss held at the gold
    /// held, a gain held at `0x7FFF_FFFE`; and the handler's gold's sound for the local hero at
    /// each call, whatever the amount (the event (9, `0x83`), #1792), which [`gold_sounds`]
    /// plays.
    pub fn add_gold(&mut self, amount: i64) {
        let gold = i64::from(self.gold).saturating_add(amount);
        self.gold = u32::try_from(gold.clamp(0, MOST_GOLD)).unwrap_or(self.gold);
        self.gold_sounds += 1;
    }

    /// Takes `dropped` of `size` onto the cursor where it holds nothing, as an item picked up
    /// while the items' page shows goes (`0x5D9060`, `0x655580`): whether it did.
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

    /// Takes the item over the cell `cell` out of the grid onto the cursor where it holds nothing
    /// (`0x5DA3D0`): whether one went.
    pub fn lift(&mut self, cell: (u8, u8)) -> bool {
        let key = self.grid.at(cell).map(|placed| placed.key);
        let lifted = lift_from((&mut self.items, &mut self.grid), &mut self.held, cell);
        // Its mark goes as it is moved (`0x5D9F00` clears the bit as it places an item).
        if lifted {
            self.marked.retain(|&k| Some(k) != key);
        }
        lifted
    }

    /// Takes `dropped` of `size` into the grid at its first fit by columns, marked until it is
    /// moved, with its `Use:` function `uses`, as a `CreateObj` of the tag `0x3F` gives its item
    /// straight into the backpack (`0x48862D` to `0x48873E`, `0x5D9F00`; #3543): whether it
    /// found room.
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

    /// Whether the item of the key `key` is marked as the scripts put it into the grid
    /// ([`Pack::give_marked`]).
    pub fn marked(&self, key: u32) -> bool {
        self.marked.contains(&key)
    }

    /// Takes the marks of the items that left the grid off: an item worn, sold or used keeps its
    /// key, and its mark goes with its move, so that it comes back unmarked (#3543); whether one
    /// went.
    pub fn unmark_moved(&mut self) -> bool {
        let grid = &self.grid;
        let before = self.marked.len();
        self.marked
            .retain(|&key| grid.items.iter().any(|placed| placed.key == key));
        self.marked.len() != before
    }

    /// Puts the item on the cursor at the cell `at` of the grid (`0x6C0150`): where it fits, the
    /// cursor emptied; over exactly one item, that one onto the cursor in its place; else
    /// nothing.
    pub fn put_held(&mut self, at: (i32, i32)) -> Put {
        put_into((&mut self.items, &mut self.grid), &mut self.held, at)
    }

    /// Takes the item worn in `slot` off onto the empty cursor, of `size` in the grid (`0x556A30`):
    /// whether one went.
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

    /// Puts the held item on in `slot` (`sdk_EQUIP`), the item worn there before onto the cursor,
    /// of `size` in the grid: whether it went.
    pub fn put_on(&mut self, slot: u8, size: (u8, u8)) -> bool {
        let (Some(held), Some(worn)) = (self.held.clone(), self.worn.get_mut(usize::from(slot)))
        else {
            return false;
        };
        let old = worn.replace((held.key, held.dropped));
        self.held = old.map(|(key, dropped)| Held { key, dropped, size });
        true
    }

    /// Takes the item worn in `slot`, of `size`, into the grid at its first fit (the right
    /// button, the UI event `0x2C` of the sub-kind 2): whether it went.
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

    /// Puts the grid's item `key` on in `slot` (the UI event `0x2C` of the sub-kind 1), the item
    /// worn there before, of `old_size`, into the cell that the new one left, else at its first
    /// fit (the sub-kind 3): whether it went; nothing moves where the old one finds no room.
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

    /// Puts `dropped` of `size` into the grid at the cell `at` where it fits: whether it did.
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

/// Takes the marks of the items that left the backpack's grid off ([`Pack::unmark_moved`]),
/// touching the pack only where one went.
fn unmark_moved(mut pack: ResMut<Pack>) {
    if pack.bypass_change_detection().unmark_moved() {
        pack.set_changed();
    }
}

/// On a press of the left button that went to no attack, the item that the cursor picks
/// (`under_cursor`, `0x626C50`), its own or its label's with Alt held (`0x6270A0`), becomes the
/// hero's to take, and the hero walks to it; any press ends the last such order. An item still in
/// flight is picked where it flies, as the original picks among the rectangles drawn in the frame
/// (#1647).
/// A [`crate::hero::Deaf`] hero loses the press, its last order kept.
pub(crate) fn pick(
    mut commands: Commands,
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, under): (Res<Pointer>, Res<crate::under_cursor::UnderCursor>),
    aim: Res<Aim>,
    items: Query<&GlobalTransform, With<Lying>>,
    mut heroes: Query<(Entity, &mut Body), Without<crate::hero::Deaf>>,
) {
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    // Any press ends the order, a pick-up under way with it: its clip given up, the item left
    // lying where the clip had not reached its half; and the collecting.
    for (hero, _) in &heroes {
        commands.entity(hero).remove::<(Picks, Picking, Collects)>();
    }
    if pointer.0.is_none() || aim.0 {
        return;
    }
    let Some((item, at)) = under
        .0
        .and_then(|item| Some((item, items.get(item).ok()?.translation())))
    else {
        return;
    };
    for (hero, mut body) in &mut heroes {
        debug!("pickup: the hero goes to take {item}");
        body.send(at + Vec3::new(BESIDE, 0.0, BESIDE));
        commands.entity(hero).remove::<Opens>().insert(Picks(item));
    }
}

/// Sends the hero to take the item nearest it, lying or still in flight (the command `take`), as
/// a click on it does: a line of which item.
pub fn take_nearest(world: &mut World) -> Result<String, String> {
    let mut heroes = world.query_filtered::<(Entity, &Transform), With<Body>>();
    let (hero, here) = heroes
        .iter(world)
        .next()
        .map(|(hero, transform)| (hero, transform.translation))
        .ok_or("the hero is not in the world yet")?;
    let mut items = world.query::<(Entity, &GlobalTransform, &Lying)>();
    let (item, at, lying) = items
        .iter(world)
        .map(|(item, at, lying)| (item, at.translation(), lying.clone()))
        .min_by(|a, b| {
            let d = |at: Vec3| (at - here).xz().length_squared();
            d(a.1).total_cmp(&d(b.1))
        })
        .ok_or("no item lies on the ground or flies")?;
    let mut body = world
        .get_mut::<Body>(hero)
        .ok_or("the hero is not in the world yet")?;
    body.send(at + Vec3::new(BESIDE, 0.0, BESIDE));
    world
        .entity_mut(hero)
        .remove::<(Opens, Collects)>()
        .insert(Picks(item));
    Ok(format!(
        "the hero goes to take {:?} {} x{}, {:.0} away",
        lying.dropped.kind,
        lying.dropped.item,
        lying.dropped.amount,
        (at - here).xz().length()
    ))
}

/// A drop as the taking reads it: what it is, and a quest's item's, a script's item's or a
/// dropped item's ways of the scripts.
type LyingItem<'a> = (
    &'a Lying,
    Option<&'a QuestItem>,
    Option<&'a crate::npcs::ScriptItem>,
    Option<&'a KeptUse>,
    Option<&'a crate::npcs::TextName>,
    Has<Counted>,
);

/// The colours of a pick-up's line over its picker (docs/re/ai.md, "The lines' senders"): a
/// pile's gold and an item that it may use (`0xFFFFFF80`), an item onto the cursor or into the
/// backpack that it may not use (`0xFFFF0000`, `0x558B27`, `0x559005`), and a quest's item into
/// the main quest's list (`0xFFFF80FF`, `0x5591D4`).
const TAKEN_LINE: u32 = 0xFFFF_FF80;
const REFUSED_LINE: u32 = 0xFFFF_0000;
const LISTED_LINE: u32 = 0xFFFF_80FF;

/// Who takes an item: the hero's entity, over which its line shows, and the level it stands on,
/// whose floor raises the line ([`crate::lines::floor_higher`]).
pub(crate) type Picker = (Entity, Level);

/// What takes an item off the ground into the hero's purse, pack or hand.
#[derive(SystemParam)]
pub(crate) struct Taking<'w, 's> {
    commands: Commands<'w, 's>,
    pack: ResMut<'w, Pack>,
    taken: MessageWriter<'w, Taken>,
    sounds: MessageWriter<'w, sfx::Play>,
    items: Query<'w, 's, LyingItem<'static>>,
    placed: MessageWriter<'w, TakenPlaced>,
    to_run: MessageWriter<'w, TakenToRun>,
    for_quest: MessageWriter<'w, TakenForQuest>,
    for_collect: MessageWriter<'w, TakenForCollect>,
    wanted: Option<ResMut<'w, Wanted>>,
    tables: Option<Res<'w, crate::drops::Tables>>,
    shown: Option<Res<'w, crate::inventory::Shown>>,
    remarks: MessageWriter<'w, crate::remarks::Remark>,
    jumps: MessageWriter<'w, crate::drops::Jump>,
    wearer: Wearing<'w, 's>,
    sets: Option<ResMut<'w, crate::sets::WeaponSets>>,
    settings: Option<Res<'w, crate::settings::Settings>>,
    experience: Option<Res<'w, crate::fight::Experience>>,
    /// The game's texts, the items' names and the gold's word of the pick-ups' lines.
    texts: Option<Res<'w, crate::lines::Texts>>,
    /// The levels' floors, by which a pick-up's line starts higher.
    heights: Option<Res<'w, Heights>>,
    /// The hero's effects, of which the Seraphim's 16 and 17 keep a picked item out of her hands
    /// and slots (#3094).
    hero_effects: Query<'w, 's, &'static crate::effects::Effects, With<crate::hero::Body>>,
}

impl Taking<'_, '_> {
    /// Whether the hero holds the Seraphim's effect 16 or 17, which set its `+0x200` bits
    /// `0x200000` and `0x400000`: a picked item then goes into no hand and no slot, onto the
    /// cursor or into the backpack (`0x558080`'s branch 5; #3094).
    fn formed(&self) -> bool {
        self.hero_effects.iter().next().is_some_and(|effects| {
            effects.holds(opensacred_rules::arts::BFG)
                || effects.holds(opensacred_rules::arts::RAILGUN)
        })
    }

    /// Whether the options' collect mode lets the collecting take `item` (`PICKUPAUTO`,
    /// `0x4EC330`, `opensacred_rules::drops::collects`), by the hero's level; a quest's item that
    /// the scripts laid or an item wanted by `SetOnCollect` always passes.
    fn passes(&self, item: Entity) -> bool {
        let Ok((lying, quest, _, _, _, counted)) = self.items.get(item) else {
            return false;
        };
        let wanted = !counted
            && self
                .wanted
                .as_deref()
                .is_some_and(|wanted| wanted.wants(lying.dropped.item));
        let (Some(tables), false) = (self.tables.as_deref(), quest.is_some() || wanted) else {
            return true;
        };
        let mode = match self
            .settings
            .as_deref()
            .map_or(crate::settings::Collect::All, |settings| {
                settings.gameplay.collect
            }) {
            crate::settings::Collect::All => 0,
            crate::settings::Collect::Valuables => 1,
            crate::settings::Collect::Gold => 2,
        };
        let values = tables.values(&lying.dropped);
        let level = self
            .experience
            .as_deref()
            .map_or(1, |experience| experience.level);
        opensacred_rules::drops::collects(
            mode,
            (lying.dropped.item, tables.category(lying.dropped.item)),
            (values.quality, values.sockets),
            level,
        )
    }

    /// Whether the hero may carry `item`, as the collecting asks before it walks to one
    /// (`0x4EC560`): gold, a quest's item that the scripts laid, an item wanted by `SetOnCollect`,
    /// or an item for which the backpack's grid has room (`0x5DABA0`).
    fn carries(&self, item: Entity) -> bool {
        let Ok((lying, quest, _, _, _, counted)) = self.items.get(item) else {
            return false;
        };
        let wanted = !counted
            && self
                .wanted
                .as_deref()
                .is_some_and(|wanted| wanted.wants(lying.dropped.item));
        let size = self
            .tables
            .as_deref()
            .map_or((1, 1), |tables| tables.size(lying.dropped.item));
        lying.dropped.kind == Kind::Gold
            || quest.is_some()
            || opensacred_rules::drops::ELEMENT_STONES.contains(&lying.dropped.item)
            || wanted
            || self.pack.grid.first_fit(size).is_some()
    }

    /// Takes `item` (`cCreature::pickupItem`, `0x558080`), if it still lies there, for `picker`:
    /// branch 1 claims an uncounted item matching `SetOnCollect` (`0x558175`, `QUESTS_ITEM`, no
    /// rising line, before `QuestItem`, equipment, cursor or pack); otherwise marks [`Counted`]
    /// (`+0x14` bit `0x4000`) and proceeds to `QuestItem` (`0x8E`, `QUESTS_ITEM` and
    /// `LISTED_LINE`), gold (`GOLD01`), equipment (`put_on` with its category's put sound and
    /// `TAKEN_LINE`), cursor or backpack (`INTO_THE_PACK` and `TAKEN_LINE`/`REFUSED_LINE`). Each
    /// take but branch 1 and one that finds no room shows its line over the picker
    /// ([`Taking::line`]).
    fn take(&mut self, item: Entity, picker: Picker) {
        let Ok((lying, quest, script_item, kept, text, counted)) = self.items.get(item) else {
            return;
        };
        let name = self.texts.as_deref().and_then(|texts| {
            crate::cursors::item_name(
                texts,
                self.tables.as_deref(),
                &lying.dropped,
                text.map(|text| text.0.as_str()),
            )
            .map(str::to_owned)
        });
        info!(
            "pickup: the hero takes {:?} {} x{}",
            lying.dropped.kind, lying.dropped.item, lying.dropped.amount
        );
        // Branch 1 (`0x558175`): an item without `+0x14` bit `0x4000` claimed by `SetOnCollect`
        // goes straight into the main quest items list with `UI_QUESTBOOK_WRITING` and no rising
        // line, bypassing `QuestItem`, equipment, cursor and backpack.
        if !counted
            && self
                .wanted
                .as_deref_mut()
                .is_some_and(|wanted| wanted.claim(lying.dropped.item))
        {
            self.for_collect.write(TakenForCollect {
                item: lying.dropped.item,
                name: quest
                    .and_then(|q| q.name.clone())
                    .or_else(|| lying.dropped.script.clone()),
                take: quest
                    .and_then(|q| q.take.clone())
                    .or_else(|| script_item.and_then(|s| s.take.clone())),
            });
            self.sounds.write(sfx::Play {
                sound: sfx::Of::Id(QUESTS_ITEM),
                at: None,
                rate: (0.4, sfx::Roll::Share(0.2)),
            });
            self.pack.quest.push(lying.dropped.clone());
            self.taken.write(Taken(lying.dropped.item));
            if let Some(index) = quest
                .map(|q| q.index)
                .or_else(|| script_item.map(|s| s.index))
            {
                self.placed.write(TakenPlaced(index));
            }
            self.commands.entity(item).despawn();
            return;
        }
        // Branch 2 sets `+0x14` bit `0x4000` before testing `0x8E` or room, so an item left on the
        // ground when the backpack is full never triggers `SetOnCollect` on a later pickup.
        self.commands.entity(item).insert(Counted);
        // `cCreature::pickupItem` (`0x558080`) routes `0x8E` quest items and element stones
        // passing `0x428680` (`6008..=6017`) straight into the main quest items list.
        if quest.is_some() || opensacred_rules::drops::ELEMENT_STONES.contains(&lying.dropped.item)
        {
            // Its line before it goes into the list (`0x5591D4`).
            if let Some((picker, says)) = self.line(picker, name.as_deref(), LISTED_LINE) {
                crate::lines::Says::add(&mut self.commands, picker, says);
            }
            self.for_quest.write(TakenForQuest {
                item: lying.dropped.item,
                take: quest
                    .and_then(|q| q.take.clone())
                    .or_else(|| script_item.and_then(|s| s.take.clone())),
                index: quest
                    .map(|q| q.index)
                    .or_else(|| script_item.map(|s| s.index)),
                name: quest
                    .and_then(|q| q.name.clone())
                    .or_else(|| lying.dropped.script.clone()),
            });
            self.sounds.write(sfx::Play {
                sound: sfx::Of::Id(QUESTS_ITEM),
                at: None,
                rate: (0.4, sfx::Roll::Share(0.2)),
            });
            self.pack.quest.push(lying.dropped.clone());
            self.taken.write(Taken(lying.dropped.item));
            self.commands.entity(item).despawn();
            return;
        } else if !self.formed()
            && put_on(
                (&mut self.pack, self.sets.as_deref_mut()),
                (self.tables.as_deref(), &self.wearer),
                &mut self.sounds,
                &lying.dropped,
            )
        {
            if let Some((picker, says)) = self.line(picker, name.as_deref(), TAKEN_LINE) {
                crate::lines::Says::add(&mut self.commands, picker, says);
            }
            self.taken.write(Taken(lying.dropped.item));
        } else {
            let size = self
                .tables
                .as_deref()
                .map_or((1, 1), |tables| tables.size(lying.dropped.item));
            // While the items' page shows, onto the empty cursor (#1269).
            let onto_the_cursor = lying.dropped.kind != Kind::Gold
                && self.shown.as_deref().is_some_and(|shown| shown.0)
                && self.pack.hold(lying.dropped.clone(), size);
            // Without room it jumps where it lies (`0x5592B0`, `drops::Jump`, #3093), the hero
            // saying so (the event (8, 3), #1324).
            if !onto_the_cursor && !self.pack.take(lying.dropped.clone(), size) {
                info!(
                    "pickup: no room in the backpack for {} of {size:?}",
                    lying.dropped.item
                );
                self.remarks.write(crate::remarks::Remark::CantCarry);
                self.jumps.write(crate::drops::Jump(item));
                return;
            }
            // Gold sounds through the gold's handler (`Pack::add_gold`).
            if lying.dropped.kind == Kind::Gold {
                let says = crate::lines::Says::gold(
                    i64::from(lying.dropped.amount),
                    self.texts.as_deref(),
                    crate::tooltip::argb(TAKEN_LINE),
                )
                .higher(self.floor_higher(picker));
                crate::lines::Says::add(&mut self.commands, picker.0, says);
            } else {
                // Red where the hero may not use it (`0x54ABE0` at `0x558B27` and `0x559005`).
                let colour = if self.may_use(&lying.dropped) {
                    TAKEN_LINE
                } else {
                    REFUSED_LINE
                };
                if let Some((picker, says)) = self.line(picker, name.as_deref(), colour) {
                    crate::lines::Says::add(&mut self.commands, picker, says);
                }
                self.sounds.write(sfx::Play {
                    sound: sfx::Of::Id(INTO_THE_PACK),
                    at: None,
                    rate: (0.4, sfx::Roll::Share(0.2)),
                });
                self.taken.write(Taken(lying.dropped.item));
                // A `CreateObj`'s item keeps its use's function in the backpack (#1272), and
                // one dropped and taken again its own (#3099).
                let function = script_item
                    .and_then(|item| item.uses.clone())
                    .or_else(|| kept.map(|kept| kept.0.clone()));
                if let Some(function) = function {
                    self.pack.bind_use(function);
                }
            }
        }
        // A `CreateObj`'s item taken is not laid again as its sector comes back (#1296), and its
        // taking's function runs (#2891).
        if let Some(script_item) = script_item {
            self.placed.write(TakenPlaced(script_item.index));
            if let Some(take) = &script_item.take {
                self.to_run.write(TakenToRun(take.clone()));
            }
        }
        self.commands.entity(item).despawn();
    }

    /// The line of the item's name `name` over `picker` in `colour` (the engine's event of the
    /// kind 6 of `0x558080`, `0x4FC760`), higher by the picker's floor, with the picker it shows
    /// over; none for an item of no name.
    fn line(
        &self,
        picker: Picker,
        name: Option<&str>,
        colour: u32,
    ) -> Option<(Entity, crate::lines::Says)> {
        let says = crate::lines::Says::own(name?, crate::tooltip::argb(colour))
            .higher(self.floor_higher(picker));
        Some((picker.0, says))
    }

    /// How much higher a line over `picker` starts by its floor (its position's byte `+0x24`).
    fn floor_higher(&self, picker: Picker) -> f32 {
        let floor = self
            .heights
            .as_deref()
            .and_then(|heights| heights.floor(picker.1))
            .map_or(0, |(_, floor)| floor);
        crate::lines::floor_higher(floor)
    }

    /// Whether the hero may use `dropped` (`0x54ABE0` with its second argument 0), as a line's
    /// colour asks; where the tables or the hero are not there yet, it may.
    fn may_use(&self, dropped: &Dropped) -> bool {
        let (Some(tables), Some(wearer)) = (self.tables.as_deref(), self.wearer.0.wearer()) else {
            return true;
        };
        opensacred_rules::equipment::may_use(&wearer, &tables.asks(dropped, &self.wearer.1))
    }
}

/// The hero that wears what it picks up, as the use's test weighs it, and the balance.
type Wearing<'w, 's> = (
    crate::equipment::Wearing<'w, 's>,
    Res<'w, crate::fight::Rules>,
);

/// Puts `dropped` on where the hero may use it (`0x558080`'s branch before the cursor and the
/// grid), with its category's sound (the event `(9, 5)`): a weapon into the half of the selected
/// weapon set of the hand its kind gives (`0x54ACC0`: the bows and the crossbows the left, any
/// other the right) where both halves are empty (#1608), which the sets' `arm` puts into the
/// hero's hands; another item in the first empty slot of the hero's class that takes it
/// (`opensacred_rules::equipment::slot_on_pickup`, #1601), whose put-on the equipment's `refit`
/// and `dress` make the hero's values and look anew with. Whether it went.
fn put_on(
    (pack, sets): (&mut Pack, Option<&mut crate::sets::WeaponSets>),
    (tables, (wearing, rules)): (Option<&crate::drops::Tables>, &Wearing),
    sounds: &mut MessageWriter<sfx::Play>,
    dropped: &Dropped,
) -> bool {
    let (Some(tables), Some(wearer)) = (tables, wearing.wearer()) else {
        return false;
    };
    if dropped.kind == Kind::Gold {
        return false;
    }
    let asks = tables.asks(dropped, rules);
    if asks.category == WEAPON {
        let Some(sets) = sets else {
            return false;
        };
        let half = into_hands(&sets.halves[sets.selected], &wearer, &asks);
        let Some(half) = half else {
            return false;
        };
        let selected = sets.selected;
        sets.halves[selected][half] = Some(dropped.clone());
        info!("pickup: the hero takes {} into its hand", dropped.item);
        let (id, rate) = crate::held::put_sound(asks.category);
        sounds.write(sfx::Play {
            sound: sfx::Of::Id(id),
            at: None,
            rate,
        });
        return true;
    }
    let Some(slot) = opensacred_rules::equipment::slot_on_pickup(&wearer, &asks, |slot| {
        pack.worn
            .get(usize::from(slot))
            .is_some_and(Option::is_none)
    }) else {
        return false;
    };
    if !pack.wear_picked(dropped.clone(), slot) {
        return false;
    }
    info!("pickup: the hero puts {} on in {slot}", dropped.item);
    let (id, rate) = crate::held::put_sound(asks.category);
    sounds.write(sfx::Play {
        sound: sfx::Of::Id(id),
        at: None,
        rate,
    });
    true
}

/// The weapons' category (`items.pak +0x2E`).
const WEAPON: u8 = 5;

/// The half of the selected weapon set `halves` (the left hand's and the right's) that a weapon
/// that `asks` so goes into as the hero that `wearer` tells of picks it up (`0x558080`'s branch
/// 5, `0x54ACC0`): the left for the torches, the bows and the crossbows (the kinds 7 and 12), the
/// right for any other; none where the hero may not use it or a half holds an item.
fn into_hands(
    halves: &[Option<Dropped>],
    wearer: &opensacred_rules::equipment::Wearer,
    asks: &opensacred_rules::equipment::Asks,
) -> Option<usize> {
    if halves.iter().any(Option::is_some) || !opensacred_rules::equipment::may_use(wearer, asks) {
        return None;
    }
    let left = TORCHES.contains(&asks.item) || matches!(asks.kind, BOW | CROSSBOW);
    Some(if left { 0 } else { 1 })
}

/// The rate of the pick-up's clip of a hero of the attack speed `attack_speed` (`0x584FE0`, the
/// Dwarf's frenzy in it): its hundredth, times [`RATE`] (`0x544BCC`), times the creature's
/// `+0x2C9`, a hero's 1.0 always (docs/re/items.md, "The take"). The Seraphim's 154 plays it at
/// 2.772 (seen, #1255).
fn rate(attack_speed: f32) -> f32 {
    attack_speed / 100.0 * RATE
}

/// The blend into the pick-up's clip at the rate `rate`: [`BLEND`] over it, at most the clips'
/// longest (`opensacred_rules::arts::clip_blend`).
fn blend(rate: f32) -> Duration {
    Duration::from_secs_f32(opensacred_rules::arts::clip_blend(BLEND, rate))
}

/// The hero that stands, once its way to an item it was sent to ends: within its reach of the
/// item, with a straight line of walkable cells to it, it turns to it and plays its pick-up
/// (the motion 172, `MOTION_PICKUP`) at the game's speed times its [`rate`] ([`picking`]), or
/// takes it at once where its model has none or the clip's time is not sane; else it gives up.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
pub(crate) fn take(
    mut taking: Taking,
    (heights, settings, crowd, passes): (
        Res<Heights>,
        Option<Res<crate::settings::Settings>>,
        Option<Res<crate::crowd::Crowd>>,
        hero::HeroPasses,
    ),
    (clips, speed, animations, the_hero, rules): (
        Option<Res<hero::Clips>>,
        Res<hero::GameSpeed>,
        Res<Assets<AnimationClip>>,
        Option<Res<hero::Hero>>,
        Option<Res<fight::Rules>>,
    ),
    places: Query<&GlobalTransform, With<Lying>>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    mut heroes: Query<(
        Entity,
        &mut Transform,
        &Body,
        &Picks,
        Option<&fight::Combat>,
        Option<&fight::Frenzy>,
        Option<&crate::effects::Effects>,
    )>,
) {
    let kind = the_hero.as_deref().map_or(0, |hero| hero.creature);
    for (hero, mut transform, body, picks, combat, frenzy, effects) in &mut heroes {
        // Its order to the item taken at a tick of the world first (`hero::take_orders`).
        if body.target().is_some() || body.ordered() {
            continue;
        }
        taking.commands.entity(hero).remove::<Picks>();
        let Ok(at) = places.get(picks.0) else {
            continue;
        };
        let (here, at) = (transform.translation, at.translation());
        let level = body.level();
        let pass = passes.of(hero);
        if !takes(here, at)
            // The creatures on the line stop it per the hero's step rules (`0x53C97D`).
            || !paths::straight(here.xz(), at.xz(), |cell| {
                heights
                    .straight_level(cell, level)
                    .is_some_and(|at| pass.passes(&heights, crowd.as_deref(), cell, at))
            })
        {
            debug!("pickup: the hero cannot reach {}", picks.0);
            continue;
        }
        // It turns to the item and plays its pick-up, taking the item at the clip's half
        // (`0x44DD90`, `0x53A170`'s sub-state 3), at its attack speed, quickened by the
        // Dwarf's frenzy (`0x584FE0`).
        transform.rotation = hero::facing((at - here).with_y(0.0));
        let rate = hero_rate(combat, frenzy, (kind, effects, rules.as_deref()));
        let clips = clips.as_deref().filter(|_| animated(settings.as_deref()));
        if let Some((node, length)) = play_pickup(clips, &mut players, &animations, (speed.0, rate))
        {
            taking.commands.entity(hero).insert(Picking {
                item: picks.0,
                node,
                length,
                taken: false,
            });
            continue;
        }
        taking.take(picks.0, (hero, level));
    }
}

/// The rate of the hero's pick-up's clip, by its attack speed quickened by the Dwarf's frenzy and
/// braked by `Kampfdaemonbremse` (`0x584FE0`).
fn hero_rate(
    combat: Option<&fight::Combat>,
    frenzy: Option<&fight::Frenzy>,
    daemon: (u32, Option<&crate::effects::Effects>, Option<&fight::Rules>),
) -> f32 {
    rate(fight::attack_speed(combat, frenzy, daemon))
}

/// Whether the hero plays its pick-up, mount and dismount: the options' atmospheric animation
/// (`PICKUPANIM`, `0x81A690`, on by default); without it the items are taken at once and the
/// mount and the dismount end at once.
pub(crate) fn animated(settings: Option<&crate::settings::Settings>) -> bool {
    settings.is_none_or(|settings| settings.gameplay.pickup_animation)
}

/// Plays the hero's pick-up (the motion 172, `MOTION_PICKUP`) at the game's speed `speed` times its
/// rate `rate`: the clip's node and length, none where its model has none or the clip's time is
/// not sane, where the item is taken at once.
fn play_pickup(
    clips: Option<&hero::Clips>,
    players: &mut Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    animations: &Assets<AnimationClip>,
    (speed, rate): (f32, f32),
) -> Option<(AnimationNodeIndex, f32)> {
    let ((node, clip), player) =
        clips.and_then(|clips| Some((clips.pickup.clone()?, clips.player?)))?;
    let (mut player, mut transitions) = players.get_mut(player).ok()?;
    let length = animations.get(&clip).map_or(0.0, AnimationClip::duration);
    if length <= 0.0 || length > SANE {
        return None;
    }
    transitions
        .play(&mut player, node, blend(rate))
        .set_speed(speed * rate);
    Some((node, length))
}

/// A hero that plays its pick-up's clip with no item to take, a statue's power-up (the clip 172
/// that `Partikel`'s two-number form orders, `0x4A9560`; #1846).
#[derive(Component)]
pub(crate) struct Kneels;

/// Plays each [`Kneels`] hero's pick-up as [`take`] plays it, with nothing to take: it stops where
/// it stands and plays the clip, which [`picking`] ends; one that plays a pick-up already waits
/// for that one's end.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
pub(crate) fn kneel(
    mut commands: Commands,
    (clips, speed, animations, the_hero, rules): (
        Option<Res<hero::Clips>>,
        Res<hero::GameSpeed>,
        Res<Assets<AnimationClip>>,
        Option<Res<hero::Hero>>,
        Option<Res<fight::Rules>>,
    ),
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    mut heroes: Query<
        (
            Entity,
            &mut Body,
            Option<&fight::Combat>,
            Option<&fight::Frenzy>,
            Option<&crate::effects::Effects>,
        ),
        (With<Kneels>, Without<Picking>),
    >,
) {
    let kind = the_hero.as_deref().map_or(0, |hero| hero.creature);
    for (hero, mut body, combat, frenzy, effects) in &mut heroes {
        commands.entity(hero).remove::<Kneels>();
        body.stop();
        let rate = hero_rate(combat, frenzy, (kind, effects, rules.as_deref()));
        if let Some((node, length)) =
            play_pickup(clips.as_deref(), &mut players, &animations, (speed.0, rate))
        {
            commands.entity(hero).insert(Picking {
                item: Entity::PLACEHOLDER,
                node,
                length,
                taken: true,
            });
        }
    }
}

/// Where the clip of `node` stands while it is the main one: its time, and whether it ended.
fn playing(
    player: &AnimationPlayer,
    transitions: &AnimationTransitions,
    node: AnimationNodeIndex,
) -> Option<(f32, bool)> {
    if transitions.get_main_animation() != Some(node) {
        return None;
    }
    let active = player.animation(node)?;
    Some((active.seek_time(), active.is_finished()))
}

/// Plays each hero's pick-up on: it takes the item once half the clip has played
/// (`cCreature::pickupItem`, `0x558080`), and its order ends as the clip ends, or as another
/// clip takes the pick-up's place (a strike, a fall).
pub(crate) fn picking(
    mut taking: Taking,
    clips: Option<Res<hero::Clips>>,
    players: Query<(&AnimationPlayer, &AnimationTransitions)>,
    mut heroes: Query<(Entity, &mut Picking, Option<&Body>)>,
) {
    for (hero, mut picking, body) in &mut heroes {
        let active = clips
            .as_deref()
            .and_then(|clips| clips.player)
            .and_then(|player| players.get(player).ok())
            .and_then(|(player, transitions)| playing(player, transitions, picking.node));
        let Some((time, finished)) = active else {
            taking.commands.entity(hero).remove::<Picking>();
            continue;
        };
        if !picking.taken && time >= picking.length / 2.0 {
            picking.taken = true;
            taking.take(picking.item, (hero, body.and_then(Body::level)));
        }
        if finished {
            taking.commands.entity(hero).remove::<Picking>();
        }
    }
}

/// A hero that fights, shoots or makes an art, for which the collecting does not start and ends
/// (`0x530C9F`: the AI's states 4, 6, 8, 10 and 11 and the action 7), or that dies.
type Busy = Or<(
    With<attack::Attack>,
    With<attack::Striking>,
    With<crate::making::Making>,
    With<crate::making::Playing>,
    With<crate::npcs::Dies>,
)>;

/// A left click on the bar's Collect button (`UI_TB_COLLECT`), or the key A (`cEngine_receiveEvent`,
/// `0x618090`, #1591), sends the hero collecting: the creature event `0x113`, which the hero takes
/// as the AI's state 12 without a target (`0x530C9F`), unless it is [`Busy`]. The click holds the
/// button down (`bar::CollectDown`), the key leaves it be. The key works over the interface too,
/// so it is not of `frame::Control`; the open console takes it (#1554).
fn send_collecting(
    mut commands: Commands,
    (buttons, keys, console): (
        Res<ButtonInput<MouseButton>>,
        crate::controls::Keys,
        Option<Res<crate::console::Console>>,
    ),
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (images, real, down): (
        Res<crate::bar::UiImages>,
        Res<Time<Real>>,
        Option<ResMut<crate::bar::CollectDown>>,
    ),
    heroes: Query<Entity, With<Body>>,
    busy: Query<(), Busy>,
    mut sounds: MessageWriter<crate::sfx::Play>,
) {
    let clicked = buttons.just_pressed(MouseButton::Left)
        && crate::inventory::screen_point(&pointer, &ui_scale, &windows).is_some_and(|at| {
            let (index, corner) = crate::bar::COLLECT_BUTTON;
            Rect::from_corners(corner, corner + images.size(index)).contains(at)
        });
    if clicked {
        // The button's click (seen, #1767).
        crate::inventory::play(&mut sounds, crate::inventory::CLICK);
        if let Some(mut down) = down {
            down.press(real.elapsed());
        }
    }
    let keyed = keys.just_pressed(crate::controls::Action::Collect)
        && !console.is_some_and(|console| console.is_open());
    if !(clicked || keyed) {
        return;
    }
    for hero in &heroes {
        if busy.contains(hero) {
            debug!("pickup: the hero fights and collects nothing");
            continue;
        }
        info!("pickup: the hero collects the items about it");
        commands
            .entity(hero)
            .remove::<(Picks, Picking, Opens)>()
            .insert(Collects(Collecting::Seeking));
    }
}

/// Sends the hero collecting (the command `collect`), as the bar's Collect button does: a line of
/// what it does.
pub fn start_collecting(world: &mut World) -> Result<String, String> {
    let mut heroes = world.query_filtered::<Entity, With<Body>>();
    let hero = heroes
        .iter(world)
        .next()
        .ok_or("the hero is not in the world yet")?;
    let mut busy = world.query_filtered::<(), Busy>();
    if busy.get(world, hero).is_ok() {
        return Err("the hero fights, makes an art or dies, and collects nothing".into());
    }
    world
        .entity_mut(hero)
        .remove::<(Picks, Picking, Opens)>()
        .insert(Collects(Collecting::Seeking));
    Ok("the hero collects the items about it".into())
}

/// Steps each collecting hero on (`0x4EC560` without a target). Looking, it finds the first item
/// on its layer that it may carry ([`Taking::carries`]) by the square rings of cells about its
/// cell ([`next_item`]) and walks to the item's point, stopping within [`COLLECT_STOP`]; nothing
/// found, it goes idle (`0x54E6D0`). Standing, it plays its pick-up, takes every item of the
/// 3 × 3 cells about it at the clip's half (`cCreature::pickupItem`, `0x558080`), or at once
/// without a clip, and looks again [`LOOKS_AGAIN`] before the clip's end; nothing about it at
/// the half, it goes idle. A fight, an art or another clip in its pick-up's place ends it. The
/// items still in flight count as those at rest: neither the state 12 nor `0x558080` asks after
/// the flight (`+0x14` bit `0x100000`, which `0x558080` clears as it takes the item; #1646). It
/// neither seeks nor takes an item that the options' collect mode leaves ([`Taking::passes`]).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
pub(crate) fn collect(
    mut taking: Taking,
    (heights, settings): (Res<Heights>, Option<Res<crate::settings::Settings>>),
    (clips, speed, animations, the_hero, rules): (
        Option<Res<hero::Clips>>,
        Res<hero::GameSpeed>,
        Res<Assets<AnimationClip>>,
        Option<Res<hero::Hero>>,
        Option<Res<fight::Rules>>,
    ),
    lying: Query<(Entity, &GlobalTransform, Option<&Flying>), With<Lying>>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    busy: Query<(), Busy>,
    mut heroes: Query<(
        Entity,
        &Transform,
        &mut Body,
        &mut Collects,
        Option<&fight::Combat>,
        Option<&fight::Frenzy>,
        Option<&crate::effects::Effects>,
    )>,
) {
    let kind = the_hero.as_deref().map_or(0, |hero| hero.creature);
    for (hero, transform, mut body, mut collects, combat, frenzy, effects) in &mut heroes {
        if busy.contains(hero) {
            taking.commands.entity(hero).remove::<Collects>();
            continue;
        }
        let here = transform.translation;
        let level = body.level();
        let on_layer_items = || {
            lying
                .iter()
                .map(|(item, at, flying)| (item, at.translation(), flying))
                .filter(|&(_, at, flying)| on_layer(&heights, level, at, flying.map(Flying::level)))
                .map(|(item, at, _)| (item, at))
                .collect::<Vec<_>>()
        };
        let rate = hero_rate(combat, frenzy, (kind, effects, rules.as_deref()));
        match collects.0 {
            Collecting::Seeking => match next_item(
                here,
                on_layer_items()
                    .into_iter()
                    .filter(|&(item, _)| taking.carries(item) && taking.passes(item)),
            ) {
                Some((item, at)) => {
                    debug!("pickup: the hero collects {item}");
                    body.send_onto(at, level);
                    collects.0 = Collecting::Walking(item);
                }
                None => {
                    info!("pickup: the hero finds nothing more to collect");
                    body.halt();
                    taking.commands.entity(hero).remove::<Collects>();
                }
            },
            Collecting::Walking(item) => {
                let Some(at) = lying.get(item).ok().map(|(_, at, _)| at.translation()) else {
                    collects.0 = Collecting::Seeking;
                    continue;
                };
                if (at - here).xz().length() <= COLLECT_STOP {
                    body.stop();
                } else if body.target().is_some() || body.ordered() {
                    continue;
                }
                debug!(
                    "pickup: the hero stands {:.0} from {item} and picks up",
                    (at - here).xz().length()
                );
                let clips = clips.as_deref().filter(|_| animated(settings.as_deref()));
                match play_pickup(clips, &mut players, &animations, (speed.0, rate)) {
                    Some((node, length)) => {
                        collects.0 = Collecting::Picking {
                            node,
                            length,
                            rate,
                            taken: false,
                        };
                    }
                    None if take_about(
                        &mut taking,
                        (here, (hero, body.level())),
                        on_layer_items(),
                    ) =>
                    {
                        collects.0 = Collecting::Seeking;
                    }
                    None => {
                        taking.commands.entity(hero).remove::<Collects>();
                    }
                }
            }
            Collecting::Picking {
                node,
                length,
                rate,
                taken,
            } => {
                let active = clips
                    .as_deref()
                    .and_then(|clips| clips.player)
                    .and_then(|player| players.get(player).ok())
                    .and_then(|(player, transitions)| playing(player, transitions, node));
                let Some((time, finished)) = active else {
                    debug!("pickup: another clip takes the collecting's pick-up's place");
                    taking.commands.entity(hero).remove::<Collects>();
                    continue;
                };
                if !taken && (finished || time >= length / 2.0) {
                    collects.0 = Collecting::Picking {
                        node,
                        length,
                        rate,
                        taken: true,
                    };
                    if !take_about(&mut taking, (here, (hero, body.level())), on_layer_items()) {
                        info!("pickup: the hero finds nothing about it to collect");
                        body.halt();
                        taking.commands.entity(hero).remove::<Collects>();
                        continue;
                    }
                }
                if matches!(collects.0, Collecting::Picking { taken: true, .. })
                    && (finished || time >= length - LOOKS_AGAIN * speed.0 * rate)
                {
                    collects.0 = Collecting::Seeking;
                }
            }
        }
    }
}

/// The cells of the square ring `radius` about the cell `centre`, by its rows from the least y to
/// the greatest, each from the least x (`0x4EC560`).
fn ring((x, y): paths::Cell, radius: i32) -> impl Iterator<Item = paths::Cell> {
    (-radius..=radius).flat_map(move |dy| {
        let edge = dy.abs() == radius;
        (-radius..=radius)
            .filter(move |&dx| edge || dx.abs() == radius)
            .map(move |dx| (x + dx, y + dy))
    })
}

/// The item that the collecting hero at `here` goes for among `items`, each at its point: of the
/// first cell that holds one by the rings 0 to [`COLLECTS_WITHIN`] about the hero's cell
/// ([`ring`]), the one nearest the hero (**hypothesis**: the original takes the first of the
/// cell's chain).
fn next_item<T: Copy>(here: Vec3, items: impl IntoIterator<Item = (T, Vec3)>) -> Option<(T, Vec3)> {
    let centre = paths::cell_of(here.x, here.z);
    let mut by_cell: HashMap<paths::Cell, Vec<(T, Vec3)>> = HashMap::new();
    for (item, at) in items {
        let cell = paths::cell_of(at.x, at.z);
        if (cell.0 - centre.0).abs() <= COLLECTS_WITHIN
            && (cell.1 - centre.1).abs() <= COLLECTS_WITHIN
        {
            by_cell.entry(cell).or_default().push((item, at));
        }
    }
    (0..=COLLECTS_WITHIN)
        .flat_map(|radius| ring(centre, radius))
        .find_map(|cell| {
            by_cell.get(&cell)?.iter().copied().min_by(|a, b| {
                let d = |at: Vec3| (at - here).xz().length_squared();
                d(a.1).total_cmp(&d(b.1))
            })
        })
}

/// Whether an item at `at` lies on the layer of the hero's `level`, as the collecting takes the
/// cells' chains of the hero's layer (`0x4EC560`): the height where it lies, at rest its own and
/// in flight on `flies_on` the height at which it lands, within [`SAME_LAYER`] of the height that
/// the hero's level gives at its point.
fn on_layer(heights: &Heights, level: Level, at: Vec3, flies_on: Option<Level>) -> bool {
    let lies = flies_on.map_or(Some(at.y), |flies_on| {
        heights.standing(at.x, at.z, flies_on)
    });
    heights
        .standing(at.x, at.z, level)
        .zip(lies)
        .is_some_and(|(layer, lies)| (layer - lies).abs() <= SAME_LAYER)
}

/// Takes every item of `items` that lies on the 3 × 3 cells about the hero at `here` and passes
/// the options' collect mode (`0x4EC560`'s sub-state 3): whether any lay there.
fn take_about(
    taking: &mut Taking,
    (here, picker): (Vec3, Picker),
    items: Vec<(Entity, Vec3)>,
) -> bool {
    let centre = paths::cell_of(here.x, here.z);
    let about: Vec<Entity> = items
        .into_iter()
        .filter(|&(item, at)| {
            let cell = paths::cell_of(at.x, at.z);
            (cell.0 - centre.0).abs() <= 1 && (cell.1 - centre.1).abs() <= 1 && taking.passes(item)
        })
        .map(|(item, _)| item)
        .collect();
    for &item in &about {
        taking.take(item, picker);
    }
    !about.is_empty()
}

/// Whether a hero standing at `hero` takes the item at `item`: within [`REACH`] of it on the
/// ground, the integer root rounded to the nearest (`0x53A170`, `0x53C8E5`–`0x53C934`).
fn takes(hero: Vec3, item: Vec3) -> bool {
    (item - hero).xz().length().round() <= REACH
}

/// The items that the hero's template carries in its backpack at the start (`heroes.ron`,
/// #1285), which `game` reads with the template.
#[derive(Resource, Default, Clone, Debug)]
pub struct Starting(pub Vec<Carried>);

/// The hero's pack at each game's start: no gold, and its template's items in their cells, each
/// of its type's kind, as the scripts give an item (`receive`).
fn start(
    mut commands: Commands,
    starting: Option<Res<Starting>>,
    tables: Option<Res<crate::drops::Tables>>,
) {
    let mut pack = Pack::default();
    for carried in starting.iter().flat_map(|starting| &starting.0) {
        let kind = tables
            .as_deref()
            .and_then(|tables| tables.catalogue().kind(carried.item))
            .unwrap_or(Kind::Other);
        let dropped = Dropped {
            kind,
            item: carried.item,
            level: 0,
            key: 16,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        };
        if !pack.put(dropped, carried.at, carried.size) {
            warn!(
                "pickup: the template's item {} does not fit at {:?}",
                carried.item, carried.at
            );
        }
    }
    commands.insert_resource(pack);
}

/// Keeps each item that the scripts give the hero among the main quest's items (#1256).
fn receive(mut given: MessageReader<Given>, mut pack: ResMut<Pack>) {
    for &Given(item) in given.read() {
        info!("pickup: the scripts give the hero {item} among the quest's items");
        pack.quest.push(Dropped {
            kind: Kind::Other,
            item,
            level: 0,
            key: 16,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        });
    }
}

/// The items that the hero picks up.
pub struct PickupPlugin;

impl Plugin for PickupPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Pack>()
            .init_resource::<Wanted>()
            .add_message::<Taken>()
            .add_message::<Spent>()
            .add_message::<TakenForQuest>()
            .add_message::<TakenForCollect>()
            .add_message::<TakenPlaced>()
            .add_message::<TakenToRun>()
            .add_message::<Given>()
            .add_systems(OnEnter(AppState::InGame), start)
            .add_systems(
                Update,
                (receive, gold_sounds, unmark_moved).run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                Update,
                (
                    pick.in_set(Control)
                        .in_set(crate::frame::OnWorld)
                        .after(attack::aim)
                        .after(hero::steer)
                        .after(crate::doors::pick),
                    take.after(hero::run),
                    picking.after(take),
                    kneel.after(take).before(picking),
                    send_collecting.before(collect),
                    collect.after(picking),
                )
                    .in_set(Unpaused)
                    .in_set(Step::HeroMove),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_heros_walk_to_an_item_goes_on_to_the_item_of_its_name_after_a_load() {
        use crate::doings::{Moment, Saves};
        use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
        let mut saved = App::new();
        saved.add_plugins(NamesPlugin);
        let item = saved.world_mut().spawn(Named(Id::Drop(3))).id();
        let mut refs = Refs::default();
        let kept = mapped(
            Picks(item).saved(&Moment::default()).unwrap(),
            &mut Saving {
                world: saved.world(),
                refs: &mut refs,
            },
        );
        let mut loaded = App::new();
        loaded.add_plugins(NamesPlugin);
        loaded.world_mut().spawn_batch((0..2).map(|_| ()));
        let again = loaded.world_mut().spawn(Named(Id::Drop(3))).id();
        let names = loaded.world().resource::<Names>();
        let back = Picks::again(
            mapped(
                kept,
                &mut Loading {
                    refs: &refs,
                    names,
                    lost: 0,
                },
            ),
            &Moment::default(),
        )
        .unwrap();
        assert_eq!(back.0, again);
        // A pick-up under way goes on as its walk where it has not taken the item yet.
        let picking = Picking {
            item,
            node: AnimationNodeIndex::new(1),
            length: 1.0,
            taken: false,
        };
        assert_eq!(
            picking.saved(&Moment::default()).map(|saved| saved.target),
            Some(item)
        );
        let taken = Picking {
            taken: true,
            ..picking
        };
        assert!(taken.saved(&Moment::default()).is_none());
    }
    use opensacred_rules::drops::Dropped;

    fn dropped(kind: Kind, item: u32, amount: u32) -> Dropped {
        Dropped {
            kind,
            item,
            level: 1,
            key: 16,
            quality: 0,
            amount,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        }
    }

    #[test]
    fn a_scripts_item_given_into_the_pack_is_marked_until_it_is_moved() {
        let mut pack = Pack::default();
        assert!(pack.give_marked(dropped(Kind::Other, 5775, 1), (1, 2), Some("use_it".into())));
        let key = pack.items[0].0;
        assert!(pack.marked(key));
        assert_eq!(pack.use_of(key), Some("use_it"));
        // Kept through a save.
        let mut loaded = Pack::default();
        loaded.restore(pack.kept());
        assert!(loaded.marked(key));
        // Lifted onto the cursor and put back in its place, it is marked no more.
        assert!(pack.lift((0, 0)));
        assert!(!pack.marked(key));
        assert_eq!(pack.put_held((0, 0)), Put::Placed);
        assert!(!pack.marked(key));
        // Worn, its mark goes, and it comes back from the slot unmarked.
        assert!(loaded.marked(key) && loaded.wear(key, 0, (1, 1)));
        assert!(loaded.unmark_moved() && !loaded.marked(key));
        assert!(loaded.unwear(0, (1, 2)) && !loaded.marked(key));
        assert!(!loaded.unmark_moved());
        // A pack without room takes none and marks nothing.
        let mut full = Pack::default();
        while full.take(dropped(Kind::Other, 1, 1), (1, 1)) {}
        assert!(!full.give_marked(dropped(Kind::Other, 5775, 1), (1, 1), None));
        assert!(full.marked.is_empty());
    }

    #[test]
    fn the_hero_takes_an_item_within_its_reach() {
        let item = Vec3::new(1000.0, 0.0, 1000.0);
        assert!(takes(item + Vec3::new(BESIDE, 30.0, BESIDE), item));
        assert!(takes(item + Vec3::new(100.0, 0.0, 0.0), item));
        assert!(takes(item + Vec3::new(70.0, 0.0, 71.0), item));
        // 71 and 71 lie 100.41 off, within; 71 and 72 lie 101.12 off, beyond.
        assert!(takes(item + Vec3::new(71.0, 0.0, 71.0), item));
        assert!(!takes(item + Vec3::new(71.0, 0.0, 72.0), item));
        // 100.4 off is 100, rounded to the nearest; 100.6 is 101.
        assert!(takes(item + Vec3::new(100.4, 0.0, 0.0), item));
        assert!(!takes(item + Vec3::new(100.6, 0.0, 0.0), item));
    }

    #[test]
    fn a_ring_goes_by_its_rows_from_the_least_y_each_from_the_least_x() {
        assert_eq!(ring((10, 20), 0).collect::<Vec<_>>(), [(10, 20)]);
        assert_eq!(
            ring((10, 20), 1).collect::<Vec<_>>(),
            [
                (9, 19),
                (10, 19),
                (11, 19),
                (9, 20),
                (11, 20),
                (9, 21),
                (10, 21),
                (11, 21)
            ]
        );
        assert_eq!(ring((0, 0), 19).count(), 8 * 19);
    }

    #[test]
    fn the_collecting_goes_for_the_first_ring_that_holds_an_item() {
        let cell = |x: i32, y: i32| {
            let centre = paths::centre((x, y));
            Vec3::new(centre.x, 0.0, centre.y)
        };
        let here = cell(100, 100);
        // The nearer ring wins over a nearer point of a farther one, and within the ring the
        // row of the least y; nothing beyond 19 rings.
        let items = [
            (1, cell(102, 99)),
            (2, cell(99, 101)),
            (3, cell(101, 98)),
            (4, cell(100, 120)),
        ];
        assert_eq!(next_item(here, items).map(|(item, _)| item), Some(2));
        assert_eq!(next_item(here, [(4, cell(100, 120))]), None);
        assert_eq!(
            next_item(here, [(5, cell(100, 119))]).map(|(item, _)| item),
            Some(5)
        );
        assert_eq!(
            next_item(here, items[..1].iter().copied()).map(|(item, _)| item),
            Some(1)
        );
        // In one ring, the row of the least y first, however near the other.
        assert_eq!(
            next_item(here, [items[0], items[2]]).map(|(item, _)| item),
            Some(3)
        );
        let on_its_cell = [(6, cell(101, 101)), (7, here + Vec3::new(5.0, 0.0, 5.0))];
        assert_eq!(next_item(here, on_its_cell).map(|(item, _)| item), Some(7));
    }

    #[test]
    fn an_item_in_flight_lies_on_the_layer_it_lands_on() {
        use opensacred_data::world::{Cell, SIDE, Sector};
        let ground = Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags: 0,
            ground: 0x40,
        };
        let mut heights = Heights::default();
        heights.add(&Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells: vec![ground; SIDE * SIDE],
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        });
        let centre = paths::centre((10, 10));
        let at = |height| Vec3::new(centre.x, height, centre.y);
        // At rest by its own height: on the ground, not 60 over it.
        assert!(on_layer(&heights, None, at(0.0), None));
        assert!(!on_layer(&heights, None, at(60.0), None));
        // In flight 60 over the ground, by the ground it lands on (#1646).
        assert!(on_layer(&heights, None, at(60.0), Some(None)));
        // Nothing to stand on: on no layer.
        let far = Vec3::new(-1000.0, 0.0, -1000.0);
        assert!(!on_layer(&heights, None, far, Some(None)));
    }

    #[test]
    fn a_weapon_picked_up_goes_into_the_empty_hand_of_its_kind() {
        let sword = opensacred_rules::equipment::Asks {
            item: 1711,
            category: WEAPON,
            kind: 1,
            classes: 0,
            level: 1,
            ..opensacred_rules::equipment::Asks::default()
        };
        let bow = opensacred_rules::equipment::Asks {
            item: 1732,
            kind: 7,
            ..sword
        };
        // Seen in the original: the sword into the slot 13, the bow into 12, each kept by its
        // set.
        let seraphim = opensacred_rules::equipment::Wearer::of(1, 1);
        assert_eq!(into_hands(&[None, None], &seraphim, &sword), Some(1));
        assert_eq!(into_hands(&[None, None], &seraphim, &bow), Some(0));
        // A torch, of the kind 1, into the left hand (`0x54ACC0`, #3094).
        for torch in TORCHES {
            let torch = opensacred_rules::equipment::Asks {
                item: torch,
                ..sword
            };
            assert_eq!(into_hands(&[None, None], &seraphim, &torch), Some(0));
        }
        let held = Dropped {
            kind: Kind::Weapon,
            item: 1712,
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
        assert_eq!(into_hands(&[Some(held), None], &seraphim, &sword), None);
        // A level above the hero's keeps it out, and a skill it lacks (#2410).
        let heavy = opensacred_rules::equipment::Asks { level: 5, ..sword };
        assert_eq!(into_hands(&[None, None], &seraphim, &heavy), None);
        let skilled = opensacred_rules::equipment::Asks {
            skill: [13, 1],
            ..sword
        };
        let lacking = opensacred_rules::equipment::Wearer {
            skills: Some(&[]),
            ..seraphim
        };
        assert_eq!(into_hands(&[None, None], &lacking, &skilled), None);
        assert_eq!(into_hands(&[None, None], &seraphim, &skilled), Some(1));
    }

    #[test]
    fn the_pick_up_plays_at_the_attack_speed_times_its_own_rate() {
        // The Seraphim's 154, as the original played it (#1255): 2.772, blended in over 0.09 s.
        assert!((rate(154.0) - 2.772).abs() < 1e-5);
        assert_eq!(blend(rate(154.0)).as_millis(), 90);
        // A slow hero's blend held to 0.2 s.
        assert!((rate(100.0) - 1.8).abs() < 1e-6);
        assert_eq!(blend(1.0).as_millis(), 200);
    }

    #[test]
    fn the_belt_finds_the_potions_row_by_row_and_a_drink_uses_one_up() {
        let mut pack = Pack::default();
        // Taken by columns: the sword down the first, the potions after it.
        assert!(pack.take(dropped(Kind::Weapon, 1712, 1), (1, 3)));
        assert!(pack.put(dropped(Kind::Potion, 5171, 1), (2, 0), (1, 1)));
        assert!(pack.put(dropped(Kind::Potion, 5145, 1), (1, 1), (1, 1)));
        assert!(pack.put(dropped(Kind::Potion, 5172, 1), (1, 0), (1, 1)));
        let potions = pack.potions();
        let types: Vec<u32> = potions.iter().map(|&(_, item)| item).collect();
        assert_eq!(types, [5172, 5171, 5145]);
        let (key, _) = potions[1];
        assert_eq!(pack.use_up(key).map(|d| d.item), Some(5171));
        assert_eq!(pack.use_up(key), None);
        assert_eq!(pack.potions().len(), 2);
        assert!(pack.grid.at((2, 0)).is_none());
        // It sparkles where it lay.
        let sparkles: Vec<_> = pack.used.iter().map(|(p, item)| (p.at, *item)).collect();
        assert_eq!(sparkles, [((2, 0), 5171)]);
    }

    #[test]
    fn an_item_picked_up_goes_on_only_in_an_empty_slot() {
        let mut pack = Pack::default();
        let ring = dropped(Kind::Jewel, 4876, 1);
        assert!(pack.wear_picked(ring.clone(), 8));
        assert!(!pack.wear_picked(ring.clone(), 8));
        assert!(pack.wear_picked(ring.clone(), 9));
        assert!(!pack.wear_picked(ring.clone(), opensacred_rules::equipment::SLOTS));
        // Each its own key, the backpack untouched.
        assert_ne!(
            pack.worn[8].as_ref().map(|(key, _)| key),
            pack.worn[9].as_ref().map(|(key, _)| key)
        );
        assert!(pack.items.is_empty());
    }

    #[test]
    fn a_scripts_item_keeps_its_use_and_leaves_without_a_sparkle() {
        let mut pack = Pack::default();
        assert!(pack.take(dropped(Kind::Other, 6080, 1), (1, 1)));
        pack.bind_use("heilung".into());
        assert!(pack.take(dropped(Kind::Potion, 5171, 1), (1, 1)));
        let (first, second) = (pack.items[0].0, pack.items[1].0);
        assert_eq!(pack.use_of(first), Some("heilung"));
        assert_eq!(pack.use_of(second), None);
        // Lifted and put back, it keeps its key and its use.
        assert!(pack.lift((0, 0)));
        assert_eq!(pack.put_held((0, 0)), Put::Placed);
        assert_eq!(pack.use_of(first), Some("heilung"));
        let (placed, dropped) = pack.take_out(first).unwrap();
        assert_eq!((placed.at, dropped.item), ((0, 0), 6080));
        assert_eq!(pack.use_of(first), None);
        assert!(pack.used.is_empty());
        // Dropped into the world, its use goes with it, and taken again it binds it anew
        // (#3099).
        assert!(pack.take(dropped, (1, 1)));
        pack.bind_use("heilung".into());
        let again = pack.items.last().unwrap().0;
        assert_eq!(pack.release_use(again).as_deref(), Some("heilung"));
        assert_eq!(pack.use_of(again), None);
        assert_eq!(pack.release_use(second), None);
    }

    #[test]
    fn a_scripts_item_is_carried_by_its_name_until_it_leaves_or_a_del_npc_takes_it() {
        let named = |item, name: &str| Dropped {
            script: Some(name.to_owned()),
            ..dropped(Kind::Other, item, 1)
        };
        let mut pack = Pack::default();
        assert!(pack.take(named(6080, "res:17580"), (1, 1)));
        assert!(pack.carried_names(None).contains("res:17580"));
        // On the cursor it is carried still.
        assert!(pack.lift((0, 0)));
        assert!(pack.carried_names(None).contains("res:17580"));
        assert_eq!(pack.put_held((0, 0)), Put::Placed);
        // Taken out, its name goes with it, and the hero carries it no more.
        let key = pack.items[0].0;
        let (_, out) = pack.take_out(key).unwrap();
        assert_eq!(out.script.as_deref(), Some("res:17580"));
        assert!(pack.carried_names(None).is_empty());
        assert!(pack.take(out, (1, 1)));
        // A `DelNPC` of its name takes it out of the pack.
        assert_eq!(pack.take_named("res:17580"), Some(6080));
        assert!(pack.items.is_empty() && pack.carried_names(None).is_empty());
        assert_eq!(pack.take_named("res:17580"), None);
        // Worn, it is carried and taken alike.
        assert!(pack.wear_picked(named(6081, "res:17562"), 3));
        assert!(pack.carried_names(None).contains("res:17562"));
        assert_eq!(pack.take_named("res:17562"), Some(6081));
        assert!(pack.worn.iter().all(Option::is_none));
        // In a weapon set's half it is carried too (#3217).
        let mut sets = crate::sets::WeaponSets::default();
        sets.halves[0][1] = Some(named(1724, "res:17599"));
        assert!(pack.carried_names(Some(&sets)).contains("res:17599"));
    }

    #[test]
    fn a_del_npc_takes_a_scripts_weapon_out_of_the_weapon_sets() {
        let mut world = World::new();
        world.init_resource::<Pack>();
        let mut sets = crate::sets::WeaponSets::default();
        sets.halves[2][0] = Some(Dropped {
            script: Some("res:17599".into()),
            ..dropped(Kind::Weapon, 1724, 1)
        });
        world.insert_resource(sets);
        take_named(&mut world, "RES:17599");
        let sets = world.resource::<crate::sets::WeaponSets>();
        assert!(sets.halves.iter().flatten().all(Option::is_none));
    }

    #[test]
    fn a_book_joins_the_books_read_once() {
        let mut pack = Pack::default();
        assert!(pack.read(4097));
        assert!(pack.read(4125));
        assert!(!pack.read(4097));
        assert_eq!(pack.books, [4097, 4125]);
    }

    #[test]
    fn gold_goes_into_the_purse_and_the_rest_into_the_pack() {
        let mut pack = Pack::default();
        assert!(pack.take(dropped(Kind::Gold, 5133, 37), (1, 1)));
        assert!(pack.take(dropped(Kind::Weapon, 1712, 1), (1, 3)));
        assert!(pack.take(dropped(Kind::Gold, 5132, 5), (1, 1)));
        assert!(pack.take(dropped(Kind::Other, 6005, 1), (1, 1)));
        assert_eq!(pack.gold, 42);
        let items: Vec<u32> = pack.items.iter().map(|(_, d)| d.item).collect();
        assert_eq!(items, [1712, 6005]);
        // The sword down the first column, the stone under it (#1268).
        let places: Vec<(u8, u8)> = pack.grid.items.iter().map(|item| item.at).collect();
        assert_eq!(places, [(0, 0), (0, 3)]);
        pack.gold = 0x7FFF_FFF0;
        assert!(pack.take(dropped(Kind::Gold, 5135, 1000), (1, 1)));
        assert_eq!(pack.gold, 0x7FFF_FFFE);
        // Through the gold's handler: a loss held at the gold, each change a sound (#1792).
        let owed = pack.gold_sounds;
        pack.add_gold(-0x7FFF_FFFF);
        pack.add_gold(0);
        assert_eq!((pack.gold, pack.gold_sounds - owed), (0, 2));
        // A full grid takes nothing more.
        let mut full = Pack::default();
        for _ in 0..160 {
            assert!(full.take(dropped(Kind::Other, 5171, 1), (1, 1)));
        }
        assert!(!full.take(dropped(Kind::Other, 5171, 1), (1, 1)));
    }

    #[test]
    fn an_item_goes_onto_the_cursor_and_back_into_the_grid_or_in_place_of_another() {
        let mut pack = Pack::default();
        assert!(pack.put(dropped(Kind::Potion, 5171, 1), (0, 0), (1, 1)));
        assert!(pack.put(dropped(Kind::Weapon, 1712, 1), (2, 0), (1, 3)));
        // Nothing under the cell: nothing taken.
        assert!(!pack.lift((5, 5)));
        assert!(pack.lift((2, 1)));
        assert_eq!(
            pack.held
                .as_ref()
                .map(|held| (held.dropped.item, held.size)),
            Some((1712, (1, 3)))
        );
        assert_eq!(pack.items.len(), 1);
        // A second item does not go onto the full cursor.
        assert!(!pack.lift((0, 0)));
        assert!(!pack.hold(dropped(Kind::Other, 6005, 1), (1, 1)));
        // Out of the grid: refused; over the potion: swapped.
        assert_eq!(pack.put_held((19, 6)), Put::Refused);
        assert!(matches!(pack.put_held((0, 0)), Put::Swapped(_)));
        assert_eq!(
            pack.held
                .as_ref()
                .map(|held| (held.dropped.item, held.size)),
            Some((5171, (1, 1)))
        );
        assert_eq!(pack.grid.at((0, 2)).map(|placed| placed.size), Some((1, 3)));
        assert_eq!(pack.put_held((5, 5)), Put::Placed);
        assert!(pack.held.is_none());
        assert_eq!(pack.items.len(), 2);
        assert!(pack.hold(dropped(Kind::Other, 6005, 1), (1, 1)));
    }

    #[test]
    fn a_save_keeps_the_item_on_the_cursor_on_the_cursor() {
        let mut pack = Pack::default();
        assert!(pack.put(dropped(Kind::Potion, 5171, 1), (0, 0), (1, 1)));
        assert!(pack.put(dropped(Kind::Weapon, 1712, 1), (2, 0), (1, 3)));
        assert!(pack.lift((2, 1)));
        let held = pack.held.clone();
        assert!(held.is_some());
        // Through the save's format and back, into a pack that held something else.
        let kept: Kept = ron::from_str(&crate::saves::text_of(&pack.kept()).unwrap()).unwrap();
        let mut loaded = Pack::default();
        assert!(loaded.hold(dropped(Kind::Other, 6005, 1), (1, 1)));
        loaded.restore(kept);
        assert_eq!(loaded.held, held);
        // Out of the grid, as it was, and put back where it fits, by its own key.
        assert_eq!(loaded.items.len(), 1);
        assert!(loaded.grid.at((2, 1)).is_none());
        assert_eq!(loaded.put_held((2, 0)), Put::Placed);
        assert_eq!(loaded.items.len(), 2);
        // A save with nothing on the cursor loads with nothing on it.
        let mut empty = Pack::default();
        assert!(empty.hold(dropped(Kind::Other, 6005, 1), (1, 1)));
        empty.restore(Pack::default().kept());
        assert!(empty.held.is_none());
    }

    #[test]
    fn an_item_is_put_on_taken_off_and_worn_from_the_grid() {
        let mut pack = Pack::default();
        assert!(pack.put(dropped(Kind::Armour, 3005, 1), (0, 0), (2, 2)));
        assert!(pack.put(dropped(Kind::Armour, 3006, 1), (4, 0), (2, 2)));
        // Lifted onto the cursor and put on: worn, the cursor empty.
        assert!(pack.lift((0, 0)));
        assert!(pack.put_on(0, (2, 2)));
        assert!(pack.held.is_none());
        assert_eq!(pack.worn[0].as_ref().map(|(_, d)| d.item), Some(3005));
        // The other worn from the grid in its place: the first back where the second lay.
        let second = pack.grid.at((4, 0)).map(|placed| placed.key).unwrap();
        assert!(pack.wear(second, 0, (2, 2)));
        assert_eq!(pack.worn[0].as_ref().map(|(_, d)| d.item), Some(3006));
        assert_eq!(pack.grid.at((4, 0)).map(|placed| placed.size), Some((2, 2)));
        // Taken off onto the cursor, then by the right button into the grid.
        assert!(pack.take_off(0, (2, 2)));
        assert_eq!(pack.held.as_ref().map(|held| held.dropped.item), Some(3006));
        assert!(pack.put_on(0, (2, 2)));
        assert!(pack.unwear(0, (2, 2)));
        assert!(pack.worn[0].is_none());
        assert_eq!(pack.items.len(), 2);
    }

    #[test]
    fn the_templates_items_lie_in_their_cells_and_a_pick_up_goes_below_them() {
        let mut pack = Pack::default();
        for row in 0..3 {
            assert!(pack.put(dropped(Kind::Potion, 5171, 1), (0, row), (1, 1)));
        }
        assert!(pack.put(dropped(Kind::Other, 5633, 1), (0, 3), (1, 2)));
        assert!(!pack.put(dropped(Kind::Other, 5633, 1), (0, 4), (1, 1)));
        assert!(pack.take(dropped(Kind::Potion, 5171, 1), (1, 1)));
        let places: Vec<(u8, u8)> = pack.grid.items.iter().map(|item| item.at).collect();
        assert_eq!(places, [(0, 0), (0, 1), (0, 2), (0, 3), (0, 5)]);
        assert_eq!(pack.items.len(), 5);
    }

    /// A pick-up shows its line over the picker (docs/re/ai.md, "The lines' senders"): a pile's
    /// amount and the gold's word, [`crate::lines::GOLD_HIGHER`] higher, and an item's name, which
    /// goes with its [`Taken`] for the collecting to show, both pale yellow; an item that finds no
    /// room shows none.
    #[test]
    fn a_pick_up_shows_its_gold_or_its_items_name_over_the_picker() {
        fn take_all(
            mut taking: Taking,
            items: Query<Entity, With<Lying>>,
            heroes: Query<Entity, With<Body>>,
        ) {
            let Some(hero) = heroes.iter().next() else {
                return;
            };
            let mut items: Vec<Entity> = items.iter().collect();
            items.sort();
            for item in items {
                taking.take(item, (hero, None));
            }
        }
        let hash = |name: &str| opensacred_data::text::sacred_hash(name.as_bytes());
        let ftl = format!(
            "id-{} = Gold\nid-{} = Short Sword\n",
            hash("1004"),
            hash("1711")
        );
        let mut app = App::new();
        app.init_resource::<Pack>()
            .init_resource::<Wanted>()
            .init_resource::<fight::Experience>()
            .init_resource::<fight::Rules>()
            .insert_resource(crate::lines::Texts::of(&ftl))
            .add_message::<Taken>()
            .add_message::<sfx::Play>()
            .add_message::<TakenPlaced>()
            .add_message::<TakenToRun>()
            .add_message::<TakenForQuest>()
            .add_message::<TakenForCollect>()
            .add_message::<crate::remarks::Remark>()
            .add_message::<crate::drops::Jump>()
            .add_systems(Update, take_all);
        let lies = |dropped: Dropped| Lying {
            dropped,
            resting: true,
        };
        let hero = app.world_mut().spawn(Body::standing()).id();
        app.world_mut().spawn(lies(dropped(Kind::Gold, 5132, 250)));
        app.world_mut().spawn(lies(dropped(Kind::Other, 1711, 1)));
        app.update();
        let shown = |app: &App| {
            app.world()
                .get::<crate::lines::Says>(hero)
                .map(crate::lines::Says::shown)
                .map(|mut shown| {
                    shown.sort_by(|a, b| a.0.cmp(&b.0));
                    shown
                })
                .unwrap_or_default()
        };
        let taken = |app: &mut App| {
            let mut taken = app.world_mut().resource_mut::<Messages<Taken>>();
            taken.drain().map(|Taken(item)| item).collect::<Vec<_>>()
        };
        let yellow = crate::tooltip::argb(TAKEN_LINE);
        assert_eq!(
            shown(&app),
            [
                ("250 Gold".to_owned(), crate::lines::GOLD_HIGHER, yellow),
                ("Short Sword".to_owned(), 0.0, yellow),
            ]
        );
        assert_eq!(taken(&mut app), [1711]);
        assert_eq!(app.world().resource::<Pack>().gold, 250);
        // With the backpack full, an ordinary item stays (marked `Counted`), and no new line comes.
        let mut pack = app.world_mut().resource_mut::<Pack>();
        while pack.take(dropped(Kind::Other, 1, 1), (1, 1)) {}
        let rejected = app
            .world_mut()
            .spawn(lies(dropped(Kind::Other, 1711, 1)))
            .id();
        app.update();
        assert_eq!(shown(&app).len(), 2);
        assert!(taken(&mut app).is_empty());
        assert!(app.world().get::<Counted>(rejected).is_some());
        // A `SetOnCollect` item is claimed even with a full backpack or `0x8E`, playing
        // `QUESTS_ITEM` alone with no rising line; the already-`Counted` item is skipped and
        // stays on the ground.
        app.world_mut()
            .resource_mut::<Messages<sfx::Play>>()
            .clear();
        app.world_mut().resource_mut::<Wanted>().0 = vec![(vec![1711], 2)];
        let quest_collect = app
            .world_mut()
            .spawn((
                lies(dropped(Kind::Other, 1711, 1)),
                QuestItem {
                    name: Some("res:1711".into()),
                    take: Some("on_take".into()),
                    index: 7,
                },
            ))
            .id();
        app.update();
        // `rejected` stays because it already carries `Counted` (`+0x14` bit `0x4000`).
        assert!(app.world().get_entity(rejected).is_ok());
        assert!(app.world().get_entity(quest_collect).is_err());
        assert_eq!(app.world().resource::<Pack>().quest.len(), 1);
        assert_eq!(shown(&app).len(), 2);
        let sounds: Vec<u32> = app
            .world_mut()
            .resource_mut::<Messages<sfx::Play>>()
            .drain()
            .filter_map(|play| match play.sound {
                sfx::Of::Id(id) => Some(id),
                _ => None,
            })
            .collect();
        assert_eq!(sounds, [QUESTS_ITEM]);
        let collected: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<TakenForCollect>>()
            .drain()
            .map(|msg| (msg.item, msg.name, msg.take))
            .collect();
        assert_eq!(
            collected,
            [(1711, Some("res:1711".into()), Some("on_take".into()))]
        );
        let placed: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<TakenPlaced>>()
            .drain()
            .map(|TakenPlaced(index)| index)
            .collect();
        assert_eq!(placed, [7]);
        // With inventory open and cursor empty, a `SetOnCollect` item still goes to `pack.quest`
        // (not onto the cursor), while `rejected` (carrying `Counted`) falls through to the cursor.
        app.world_mut()
            .insert_resource(crate::inventory::Shown(true));
        let open_collect = app
            .world_mut()
            .spawn(lies(dropped(Kind::Other, 1711, 1)))
            .id();
        app.update();
        assert!(app.world().get_entity(open_collect).is_err());
        assert_eq!(app.world().resource::<Pack>().quest.len(), 2);
        assert_eq!(
            app.world()
                .resource::<Pack>()
                .held
                .as_ref()
                .map(|held| held.dropped.item),
            Some(1711)
        );
    }

    #[test]
    fn put_on_plays_category_put_sound_without_into_the_pack() {
        fn take_all(
            mut taking: Taking,
            items: Query<Entity, With<Lying>>,
            heroes: Query<Entity, With<Body>>,
        ) {
            let Some(hero) = heroes.iter().next() else {
                return;
            };
            for item in &items {
                taking.take(item, (hero, None));
            }
        }
        let tables = crate::drops::Tables::of_items(&[(1711, WEAPON, 0)]);
        let mut hero = crate::hero::Hero::new(
            String::new(),
            [String::new(), String::new(), String::new()],
            Vec3::ZERO,
        );
        hero.creature = 1;
        let mut app = App::new();
        app.init_resource::<Pack>()
            .init_resource::<Wanted>()
            .init_resource::<crate::sets::WeaponSets>()
            .init_resource::<fight::Experience>()
            .init_resource::<fight::Rules>()
            .insert_resource(tables)
            .insert_resource(hero)
            .add_message::<Taken>()
            .add_message::<sfx::Play>()
            .add_message::<TakenPlaced>()
            .add_message::<TakenToRun>()
            .add_message::<TakenForQuest>()
            .add_message::<TakenForCollect>()
            .add_message::<crate::remarks::Remark>()
            .add_message::<crate::drops::Jump>()
            .add_systems(Update, take_all);
        app.world_mut().spawn(Body::standing());
        app.world_mut().spawn(Lying {
            dropped: dropped(Kind::Weapon, 1711, 1),
            resting: true,
        });
        app.update();
        let sets = app.world().resource::<crate::sets::WeaponSets>();
        assert_eq!(sets.halves[0][1].as_ref().map(|d| d.item), Some(1711));
        let sounds: Vec<u32> = app
            .world_mut()
            .resource_mut::<Messages<sfx::Play>>()
            .drain()
            .filter_map(|play| match play.sound {
                sfx::Of::Id(id) => Some(id),
                _ => None,
            })
            .collect();
        assert_eq!(sounds, [crate::held::put_sound(WEAPON).0]);
        assert!(!sounds.contains(&INTO_THE_PACK));
    }

    /// The gold's sounds leave the pack unchanged where none are owed: changed at every frame, it
    /// had the backpack lay its sockets' icons out anew at every frame (#2718).
    #[test]
    fn the_gold_sounds_change_the_pack_only_where_owed() {
        let mut app = App::new();
        app.add_message::<sfx::Play>()
            .init_resource::<Pack>()
            .add_systems(Update, gold_sounds);
        app.update();
        app.update();
        let before = app.world().resource_ref::<Pack>().last_changed();
        app.update();
        assert_eq!(app.world().resource_ref::<Pack>().last_changed(), before);
        app.world_mut().resource_mut::<Pack>().gold_sounds = 2;
        let owed = app.world().resource_ref::<Pack>().last_changed();
        app.update();
        assert_ne!(app.world().resource_ref::<Pack>().last_changed(), owed);
        assert_eq!(app.world().resource::<Pack>().gold_sounds, 0);
    }

    #[test]
    fn element_stones_without_0x8e_route_into_main_quest_items_bypassing_full_backpack() {
        fn take_all(
            mut taking: Taking,
            items: Query<Entity, With<Lying>>,
            heroes: Query<Entity, With<Body>>,
        ) {
            let Some(hero) = heroes.iter().next() else {
                return;
            };
            for item in &items {
                assert!(taking.carries(item));
                taking.take(item, (hero, None));
            }
        }
        let mut pack = Pack::default();
        // Fill the backpack completely so a normal item cannot fit.
        while pack.take(dropped(Kind::Other, 100, 1), (1, 1)) {}
        let mut app = App::new();
        app.insert_resource(pack)
            .init_resource::<Wanted>()
            .init_resource::<fight::Experience>()
            .init_resource::<fight::Rules>()
            .add_message::<Taken>()
            .add_message::<sfx::Play>()
            .add_message::<TakenPlaced>()
            .add_message::<TakenToRun>()
            .add_message::<TakenForQuest>()
            .add_message::<TakenForCollect>()
            .add_message::<crate::remarks::Remark>()
            .add_message::<crate::drops::Jump>()
            .add_systems(Update, take_all);
        app.world_mut().spawn(Body::standing());
        let mut stone = dropped(Kind::Other, 6008, 1);
        stone.script = Some("res:stone_fire".into());
        let stone_ent = app
            .world_mut()
            .spawn((
                Lying {
                    dropped: stone,
                    resting: true,
                },
                crate::npcs::ScriptItem {
                    index: 42,
                    uses: None,
                    take: Some("take_stone".into()),
                },
            ))
            .id();
        app.update();

        assert!(app.world().get_entity(stone_ent).is_err());
        let pack = app.world().resource::<Pack>();
        assert_eq!(pack.quest.len(), 1);
        assert_eq!(pack.quest[0].item, 6008);
        let for_quest: Vec<TakenForQuest> = app
            .world_mut()
            .resource_mut::<Messages<TakenForQuest>>()
            .drain()
            .collect();
        assert_eq!(for_quest.len(), 1);
        assert_eq!(for_quest[0].item, 6008);
        assert_eq!(for_quest[0].index, Some(42));
        assert_eq!(for_quest[0].take.as_deref(), Some("take_stone"));
        assert_eq!(for_quest[0].name.as_deref(), Some("res:stone_fire"));
        // `ScriptItem.take` must not be dispatched a second time via `TakenToRun`.
        let to_run: Vec<TakenToRun> = app
            .world_mut()
            .resource_mut::<Messages<TakenToRun>>()
            .drain()
            .collect();
        assert!(to_run.is_empty());
    }
}
