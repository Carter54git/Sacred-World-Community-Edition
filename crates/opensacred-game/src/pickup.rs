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
use opensacred_rules::inventory::Placed;
#[cfg(test)]
use opensacred_rules::inventory::Put;
pub use opensacred_rules::inventory::{Held, Kept, MOST_GOLD, lift_from, put_into};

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
/// How near `item + (25, 25)` the pick-up walk stops (`0x53A170`, `+0x176`).
const PICK_STOP: f32 = 50.0;
/// A hero's reach of an item it takes (`0x53A170`: 100 for an id up to 16).
const REACH: f32 = 100.0;
/// A non-hero creature's reach of an item it takes (`0x53A170`: 200 for an id above 16).
const NPC_REACH: f32 = 200.0;
/// Category 14 (`0x558080` branch 8), skipped by creatures without an inventory entry.
const CATEGORY_14: u8 = 14;
/// The sounds of the items taken (docs/re/sound.md, "Items, gold and levels"): gold
/// (`GOLD01`), an item into the pack (`PICKUP01`) and a quest's item (`UI_QUESTBOOK_WRITING`);
/// an item put on in a hand or a slot sounds its category's put (`held::put_sound`).
const GOLD: u32 = 7100;
pub const INTO_THE_PACK: u32 = 7103;
pub const QUESTS_ITEM: u32 = 7117;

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

/// The item that a creature was sent to take, which it picks up once it stands near.
#[derive(Component)]
pub struct Picks(Entity);

/// A queued AI state-1 target (`+0x138` with `+0x13C == 1234`, `0x53A170`; docs/re/items.md,
/// "The take"): when a mounted hero clicks an item with `PICKUPANIM` on, it dismounts first with
/// the item queued and its horse saved in `then`, then picks up the item and hands the horse back
/// to state 1 when the pick-up clip ends.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct QueuedTarget {
    /// The target handed back to state 1 next (`+0x138`).
    pub(crate) target: Entity,
    /// While waiting for dismount to end, the horse that becomes [`Self::target`] once the queued
    /// item's pick-up starts.
    pub(crate) then: Option<Entity>,
}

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

/// What the hero carries: [`opensacred_rules::inventory::Pack`] wrapped as a Bevy resource with
/// its transient gold-sound and grid-sparkle queues.
#[derive(Resource, Deref, DerefMut, Default, Debug)]
pub struct Pack {
    /// Pure inventory state machine.
    #[deref]
    pub pack: opensacred_rules::inventory::Pack,
    /// The gold's sounds that its changes owe ([`Pack::add_gold`]).
    gold_sounds: u32,
    /// The items used up since `sparkles` last looked, their places in the grid and their types,
    /// each of which sparkles (`0x5D8000`, #1272).
    pub used: Vec<(Placed, u32)>,
}

impl Pack {
    /// Replaces the pack from a save snapshot `kept` and clears transient grid sparkles.
    pub fn restore(&mut self, kept: Kept) {
        self.pack.restore(kept);
        self.used.clear();
    }

    /// Takes `dropped`: gold into the purse (with its gold sound), any other item of `size` into
    /// the backpack grid at its first fit by columns (`0x5DABA0`).
    pub fn take(&mut self, dropped: Dropped, size: (u8, u8)) -> bool {
        if dropped.kind == Kind::Gold {
            self.add_gold(i64::from(dropped.amount));
            return true;
        }
        self.pack.take(dropped, size)
    }

    /// Adds `amount` to the gold (`0x57FD80`) and queues one gold sound (`0x83`, #1792).
    pub fn add_gold(&mut self, amount: i64) {
        self.pack.add_gold(amount);
        self.gold_sounds += 1;
    }

    /// Takes the item of `key` out of the grid permanently (`0x5DA630`) and queues its sparkle
    /// (`0x5D8000`, #1272).
    pub fn use_up(&mut self, key: u32) -> Option<Dropped> {
        let (placed, dropped) = self.pack.take_out(key)?;
        self.used.push((placed, dropped.item));
        Some(dropped)
    }

    /// The script names of the items that the hero carries, in the pack and in `sets`, by which
    /// the test `0x3A` answers (#3147, #3217).
    pub fn carried_names(
        &self,
        sets: Option<&crate::sets::WeaponSets>,
    ) -> std::collections::HashSet<String> {
        let in_sets = sets
            .into_iter()
            .flat_map(|sets| sets.halves.iter().flatten().flatten());
        self.pack.carried_names(in_sets)
    }

    /// Takes `dropped` of `size` into the grid marked until moved (`CreateObj` `0x3F`), queuing
    /// the gold sound if `dropped` is gold.
    pub fn give_marked(&mut self, dropped: Dropped, size: (u8, u8), uses: Option<String>) -> bool {
        let gold = dropped.kind == Kind::Gold;
        let ok = self.pack.give_marked(dropped, size, uses);
        if ok && gold {
            self.gold_sounds += 1;
        }
        ok
    }

    /// Empties the backpack grid, cursor item and transient sparkles while leaving worn equipment,
    /// gold, books and quest items intact (the command `pack clear`).
    pub fn clear_grid(&mut self) -> usize {
        let keys: Vec<u32> = self.pack.items.iter().map(|(key, _)| *key).collect();
        let count = keys.len();
        for key in keys {
            self.pack.take_out(key);
        }
        self.pack.held = None;
        self.used.clear();
        count
    }

    /// Removes and returns the worn item in `slot` without placing it in the backpack (`wear
    /// --discard`).
    pub fn discard_worn(&mut self, slot: u8) -> Option<(u32, Dropped)> {
        self.pack.worn.get_mut(usize::from(slot))?.take()
    }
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
/// does (`0x497F80`, #3147): out of its pack ([`opensacred_rules::inventory::Pack::take_named`]),
/// else out of its weapon sets (#3217).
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

/// Takes the marks of the items that left the backpack's grid off
/// ([`opensacred_rules::inventory::Pack::unmark_moved`]), touching the pack only where one went.
fn unmark_moved(mut pack: ResMut<Pack>) {
    if pack.bypass_change_detection().unmark_moved() {
        pack.set_changed();
    }
}

/// Target layer for `0x53A170` pick-up walk (docs/re/items.md, "The walk"): under a building
/// footprint (`0x635240`, `Heights::is_building_cell`), resolves the building's active floor from
/// its state (`0x416570`, `buildings::layer(buildings.state(anchor))`); outside a building, keeps
/// the item's own layer (`+0x24`, `item_level`).
pub(crate) fn walk_level(
    heights: Option<&Heights>,
    buildings: Option<&crate::buildings::Buildings>,
    at: Vec3,
    item_level: Level,
) -> Level {
    let Some(heights) = heights else {
        return item_level;
    };
    let cell = paths::cell_of(at.x, at.z);
    if !heights.is_building_cell(cell) {
        return item_level;
    }
    let anchor = heights.building_at(cell)?;
    let state = buildings.map_or(0, |b| b.state(anchor));
    let floor = crate::buildings::layer(state);
    usize::try_from(floor)
        .ok()
        .filter(|&f| f > 0)
        .and_then(|f| heights.floor_level(anchor, f))
}

/// On a press of the left button that went to no attack, the item that the cursor picks
/// (`under_cursor`, `0x626C50`), its own or its label's with Alt held (`0x6270A0`), becomes the
/// hero's to take, and the hero walks to it; any press ends the last such order, except a click on
/// a lying item while Shift (`Action::Walk`) is held, which sends nothing (`0x6172C0`;
/// docs/re/items.md, "The click"). An item still in flight is picked where it flies, as the
/// original picks among the rectangles drawn in the frame (#1647).
/// A [`crate::hero::Deaf`] hero loses the press, its last order kept.
pub(crate) fn pick(
    mut commands: Commands,
    (buttons, keys): (Res<ButtonInput<MouseButton>>, crate::controls::Keys),
    (pointer, under): (Res<Pointer>, Res<crate::under_cursor::UnderCursor>),
    (aim, settings): (Res<Aim>, Option<Res<crate::settings::Settings>>),
    (heights, buildings): (
        Option<Res<Heights>>,
        Option<Res<crate::buildings::Buildings>>,
    ),
    items: Query<(&GlobalTransform, &Lying)>,
    mut heroes: Query<
        (Entity, &mut Body, Option<&crate::riding::Seat>),
        Without<crate::hero::Deaf>,
    >,
) {
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    if pointer.0.is_some()
        && !aim.0
        && keys.pressed(crate::controls::Action::Walk)
        && under.0.is_some_and(|item| items.contains(item))
    {
        return;
    }
    // Any press ends the order, a pick-up under way with it: its clip given up, the item left
    // lying where the clip had not reached its half; and the collecting.
    for (hero, ..) in &heroes {
        commands
            .entity(hero)
            .remove::<(Picks, Picking, Collects, QueuedTarget)>();
    }
    if pointer.0.is_none() || aim.0 {
        return;
    }
    let Some((item, at, item_level)) = under.0.and_then(|item| {
        let (transform, lying) = items.get(item).ok()?;
        Some((item, transform.translation(), lying.level))
    }) else {
        return;
    };
    let target_level = walk_level(heights.as_deref(), buildings.as_deref(), at, item_level);
    for (hero, mut body, seat) in &mut heroes {
        if let Some(crate::riding::Seat::Riding { horse, .. }) = seat
            && animated(settings.as_deref())
        {
            let horse = *horse;
            debug!("pickup: mounted hero dismounts from {horse} to take {item}");
            commands.queue(move |world: &mut World| {
                crate::riding::get_off(world, hero, (true, true));
            });
            commands
                .entity(hero)
                .remove::<Opens>()
                .insert(QueuedTarget {
                    target: item,
                    then: Some(horse),
                });
            continue;
        }
        debug!("pickup: the hero goes to take {item}");
        body.send_onto(at + Vec3::new(BESIDE, 0.0, BESIDE), target_level);
        commands.entity(hero).remove::<Opens>().insert(Picks(item));
    }
}

/// After a mounted hero finishes dismounting for a queued pick-up (`0x53A170`), sends the hero to
/// the queued item and moves its horse into [`QueuedTarget::target`] so [`picking`] hands the
/// horse back to state 1 at the clip's end.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub(crate) fn resume_queued(
    mut commands: Commands,
    (heights, buildings): (
        Option<Res<Heights>>,
        Option<Res<crate::buildings::Buildings>>,
    ),
    items: Query<(&GlobalTransform, &Lying)>,
    mut heroes: Query<
        (
            Entity,
            &mut Body,
            &mut QueuedTarget,
            Option<&crate::riding::Seat>,
        ),
        (Without<Picks>, Without<Picking>),
    >,
) {
    for (hero, mut body, mut queued, seat) in &mut heroes {
        let Some(next) = queued.then else {
            continue;
        };
        if seat.is_some() {
            continue;
        }
        let item = queued.target;
        let Ok((at, lying)) = items.get(item) else {
            commands.entity(hero).remove::<QueuedTarget>();
            continue;
        };
        let at = at.translation();
        let target_level = walk_level(heights.as_deref(), buildings.as_deref(), at, lying.level);
        debug!("pickup: dismount finished; the hero goes to take {item}");
        body.send_onto(at + Vec3::new(BESIDE, 0.0, BESIDE), target_level);
        queued.target = next;
        queued.then = None;
        commands.entity(hero).insert(Picks(item));
    }
}

/// Hands a queued state-1 target (`+0x138` with `+0x13C == 1234`, `0x53A170`) back to AI state 1
/// when a pick-up finishes: remounts a living un-ridden horse (`riding::ride`), or walks to a
/// lying item (`Picks`); goes idle when the target is gone.
fn hand_to_state_one(world: &mut World, hero: Entity, target: Entity) {
    let is_horse = world.get::<crate::riding::Horse>(target).is_some()
        && world.get::<crate::npcs::Dies>(target).is_none()
        && world.get::<crate::riding::Ridden>(target).is_none();
    if is_horse {
        let _ = crate::riding::ride(world, Some(target));
        return;
    }
    if let Some(item_level) = world.get::<Lying>(target).map(|lying| lying.level)
        && let Some(at) = world
            .get::<GlobalTransform>(target)
            .map(GlobalTransform::translation)
    {
        let target_level = walk_level(
            world.get_resource::<Heights>(),
            world.get_resource::<crate::buildings::Buildings>(),
            at,
            item_level,
        );
        if let Some(mut body) = world.get_mut::<Body>(hero) {
            body.send_onto(at + Vec3::new(BESIDE, 0.0, BESIDE), target_level);
        }
        if let Ok(mut entity) = world.get_entity_mut(hero) {
            entity.insert(Picks(target));
        }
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
    let target_level = walk_level(
        world.get_resource::<Heights>(),
        world.get_resource::<crate::buildings::Buildings>(),
        at,
        lying.level,
    );
    let mut body = world
        .get_mut::<Body>(hero)
        .ok_or("the hero is not in the world yet")?;
    body.send_onto(at + Vec3::new(BESIDE, 0.0, BESIDE), target_level);
    world
        .entity_mut(hero)
        .remove::<(Opens, Collects, QueuedTarget, crate::signposts::Reads)>()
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
    scripts: Option<ResMut<'w, crate::scripts::ScriptState>>,
    tables: Option<Res<'w, crate::drops::Tables>>,
    shown: Option<Res<'w, crate::inventory::Shown>>,
    page: Option<Res<'w, crate::inventory::Page>>,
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
                .scripts
                .as_deref()
                .is_some_and(|scripts| scripts.wants_collect(lying.dropped.item));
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
            (
                lying.dropped.item,
                tables.category(lying.dropped.item),
                tables.is_element_stone(lying.dropped.item),
            ),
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
                .scripts
                .as_deref()
                .is_some_and(|scripts| scripts.wants_collect(lying.dropped.item));
        let size = self
            .tables
            .as_deref()
            .map_or((1, 1), |tables| tables.size(lying.dropped.item));
        let element_stone = self
            .tables
            .as_deref()
            .is_some_and(|tables| tables.is_element_stone(lying.dropped.item));
        let key_item = self
            .tables
            .as_deref()
            .is_some_and(|tables| tables.category(lying.dropped.item) == CATEGORY_14);
        lying.dropped.kind == Kind::Gold
            || quest.is_some()
            || element_stone
            || key_item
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
                .scripts
                .as_deref_mut()
                .is_some_and(|scripts| scripts.claim_collect(lying.dropped.item))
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
        // passing `0x428680` (`Tables::is_element_stone`) straight into the main quest items list.
        let element_stone = self
            .tables
            .as_deref()
            .is_some_and(|tables| tables.is_element_stone(lying.dropped.item));
        if quest.is_some() || element_stone {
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
            // While the items' page (`Page(0)`, `+0x1162` bit 3, `0x5D9060`) shows, onto the empty
            // cursor (#1269).
            let onto_the_cursor = lying.dropped.kind != Kind::Gold
                && self.shown.as_deref().is_some_and(|shown| shown.0)
                && self.page.as_deref().is_none_or(|page| page.0 == 0)
                && self.pack.hold(lying.dropped.clone(), size);
            // Branch 8 (`0x558D76`): category-14 keys go to the player's 256-entry keys list
            // (`+0xD5C`, `0x5DB030`) after their rising line, play no sound (`(9, 0x82)` has no
            // case in `0x67A7A0`), and destroy the object without touching the backpack grid.
            let is_key = !onto_the_cursor
                && self
                    .tables
                    .as_deref()
                    .is_some_and(|tables| tables.category(lying.dropped.item) == CATEGORY_14);
            if is_key {
                if let Some((picker, says)) = self.line(picker, name.as_deref(), TAKEN_LINE) {
                    crate::lines::Says::add(&mut self.commands, picker, says);
                }
                self.pack.add_key(lying.dropped.item);
                self.taken.write(Taken(lying.dropped.item));
            } else if !onto_the_cursor && !self.pack.take(lying.dropped.clone(), size) {
                // Without room it jumps where it lies (`0x5592B0`, `drops::Jump`, #3093), the hero
                // saying so (the event (8, 3), #1324).
                info!(
                    "pickup: no room in the backpack for {} of {size:?}",
                    lying.dropped.item
                );
                self.remarks.write(crate::remarks::Remark::CantCarry);
                self.jumps.write(crate::drops::Jump(item));
                return;
            } else if lying.dropped.kind == Kind::Gold {
                // Gold sounds through the gold's handler (`Pack::add_gold`).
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
/// weapon set of the hand its kind gives (`0x54ACC0`: the bows, the crossbows and the torches
/// `5632` and `5633` the left, any other the right) where both halves are empty (#1608), which
/// the sets' `arm` puts into the hero's hands; another item in the first empty slot of the hero's class that takes it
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
        let Some(halves) = sets.halves.get_mut(sets.selected) else {
            return false;
        };
        let half = into_hands(halves, &wearer, &asks);
        let Some(half) = half else {
            return false;
        };
        halves[half] = Some(dropped.clone());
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
/// takes it at once while riding ([`crate::riding::Seat::ridden`]), without `PICKUPANIM`, or
/// where its model has none or the clip's time is not sane; else it gives up.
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
    (clips, speed, animations, the_hero, rules, factors): (
        Option<Res<hero::Clips>>,
        Res<hero::GameSpeed>,
        Res<Assets<AnimationClip>>,
        Option<Res<hero::Hero>>,
        Option<Res<fight::Rules>>,
        Option<Res<crate::motions::Factors>>,
    ),
    places: Query<&GlobalTransform, With<Lying>>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    mut heroes: Query<(
        Entity,
        &mut Transform,
        &mut Body,
        &Picks,
        Option<&QueuedTarget>,
        Option<&crate::riding::Seat>,
        (
            Option<&fight::Combat>,
            Option<&fight::Frenzy>,
            Option<&crate::effects::Effects>,
        ),
    )>,
) {
    let kind = the_hero.as_deref().map_or(0, |hero| hero.creature);
    for (hero, mut transform, mut body, picks, queued, seat, (combat, frenzy, effects)) in
        &mut heroes
    {
        let Ok(at) = places.get(picks.0) else {
            if body.target().is_none() && !body.ordered() {
                taking
                    .commands
                    .entity(hero)
                    .remove::<(Picks, QueuedTarget)>();
            }
            continue;
        };
        let (here, at) = (transform.translation, at.translation());
        let aim = at + Vec3::new(BESIDE, 0.0, BESIDE);
        // `0x53A170` stops the pick-up walk once within 50 (`+0x176`, [`PICK_STOP`]) of
        // `item + (25, 25)`.
        if (aim - here).xz().length() <= PICK_STOP {
            body.stop();
        } else if body.target().is_some() || body.ordered() {
            continue;
        }
        taking.commands.entity(hero).remove::<Picks>();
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
            taking.commands.entity(hero).remove::<QueuedTarget>();
            continue;
        }
        // It turns to the item and plays its pick-up, taking the item at the clip's half
        // (`0x44DD90`, `0x53A170`'s sub-state 3), at its attack speed, quickened by the
        // Dwarf's frenzy (`0x584FE0`); while riding it skips the on-foot clip and takes at once.
        transform.rotation = hero::facing((at - here).with_y(0.0));
        let rate = hero_rate(combat, frenzy, (kind, effects, rules.as_deref()));
        let riding = seat.and_then(crate::riding::Seat::ridden).is_some();
        let clips = clips
            .as_deref()
            .filter(|_| !riding && animated(settings.as_deref()));
        if let Some((node, length)) = play_pickup(
            clips,
            &mut players,
            &animations,
            factors.as_deref(),
            (speed.0, rate),
        ) {
            taking.commands.entity(hero).insert(Picking {
                item: picks.0,
                node,
                length,
                taken: false,
            });
            continue;
        }
        taking.take(picks.0, (hero, level));
        if let Some(queued) = queued.filter(|queued| queued.then.is_none()) {
            let target = queued.target;
            taking.commands.entity(hero).remove::<QueuedTarget>();
            taking
                .commands
                .queue(move |world: &mut World| hand_to_state_one(world, hero, target));
        }
    }
}

/// Equips `item` directly onto a non-hero creature (`0x54ACC0`, `sdk_EQUIP`; docs/re/items.md,
/// "The take"), despawning the ground item without `0x558080`, clips, or floating lines; returns
/// the [`crate::npcs::Rearms`] change when the item fit an equipment hand or slot.
fn equip_npc_item(
    commands: &mut Commands,
    tables: &crate::drops::Tables,
    (item, dropped): (Entity, &Dropped),
    occupied: &mut (bool, bool),
) -> Option<crate::npcs::Rearms> {
    let category = tables.category(dropped.item);
    let kind = Some(tables.weapon_kind(dropped.item));
    let values = Some(tables.values(dropped));
    let rearms =
        crate::npcs::Rearms::equip_picked(dropped.item, category, kind, values, *occupied)?;
    if category == WEAPON || category == 13 {
        let prefers_left = category == 13
            || TORCHES.contains(&dropped.item)
            || matches!(kind, Some(BOW | CROSSBOW));
        if prefers_left {
            occupied.0 = true;
        } else if !occupied.1 {
            occupied.1 = true;
        } else if !occupied.0 {
            occupied.0 = true;
        } else {
            occupied.1 = true;
        }
    }
    commands.entity(item).despawn();
    Some(rearms)
}

/// Non-hero creatures standing after walking to a target item (AI state 1 sub-state 3, `0x53A170`;
/// docs/re/items.md, "The take"): within [`NPC_REACH`] (200, no straight-line check), equips the
/// item directly via `0x54ACC0` / `sdk_EQUIP` without playing a clip or posting a rising line.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub(crate) fn take_npcs(
    mut commands: Commands,
    tables: Option<Res<crate::drops::Tables>>,
    items: Query<(&GlobalTransform, &Lying)>,
    mut npcs: Query<
        (
            Entity,
            &mut Transform,
            &crate::npcs::Arms,
            Option<&crate::npcs::Walk>,
            &Picks,
        ),
        (Without<Body>, Without<crate::npcs::Dies>),
    >,
) {
    let Some(tables) = tables else {
        return;
    };
    for (npc, mut transform, arms, walk, picks) in &mut npcs {
        if walk.is_some() {
            continue;
        }
        commands.entity(npc).remove::<Picks>();
        let Ok((at, lying)) = items.get(picks.0) else {
            continue;
        };
        let (here, at) = (transform.translation, at.translation());
        if !takes_within(here, at, NPC_REACH) {
            continue;
        }
        transform.rotation = hero::facing((at - here).with_y(0.0));
        let mut occupied = (arms.left().is_some(), arms.right().is_some());
        if let Some(rearms) = equip_npc_item(
            &mut commands,
            &tables,
            (picks.0, &lying.dropped),
            &mut occupied,
        ) {
            commands.entity(npc).insert(rearms);
        }
    }
}

/// Outcome of `cCreature::pickupItem` (`0x558080`) for a creature without an inventory entry
/// (`id >= 32`; docs/re/items.md, "What becomes of the item (`0x558080`)").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NoInventoryOutcome {
    /// Took a gold pile into the creature's purse (`0x57FD80`).
    Gold(u32),
    /// Equipped a usable item into an empty hand or class slot (hero-type creature).
    Equipped,
    /// Left a `SetOnCollect`, quest, element-stone, or category-14 item on the ground.
    LeftOnGround,
    /// Had no inventory entry to hold the item: jumped it where it lies (`0x5592B0`).
    Jumped,
}

/// A creature's gold purse when it has no player inventory entry (`id >= 32`, stats word `+0x46`,
/// `0x57FD80`).
#[derive(Component, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Purse(pub u32);

/// Delivers `cCreature::pickupItem` (`0x558080`) for a non-hero creature without an inventory
/// entry (`id >= 32`, docs/re/items.md, "What becomes of the item (`0x558080`)").
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct NpcPickup {
    pub creature: Entity,
    pub item: Entity,
}

/// Runs `cCreature::pickupItem` (`0x558080`) for a creature without an inventory entry
/// (`id >= 32`): takes gold into `gold` (clamped to [`MOST_GOLD`]), equips a usable item into an
/// empty hand or class slot when the creature is of a hero's class (`1..=9`), leaves
/// `SetOnCollect`, quest, element-stone, and category-14 items on the ground, and jumps any other
/// item (`drops::Jump`).
pub(crate) fn take_no_inventory(
    commands: &mut Commands,
    jumps: &mut MessageWriter<crate::drops::Jump>,
    (tables, rules, scripts): (
        &crate::drops::Tables,
        &opensacred_rules::fight::Rules,
        Option<&crate::scripts::ScriptState>,
    ),
    (npc, arms, level, gold, formed): (Entity, &crate::npcs::Arms, u32, &mut u32, bool),
    (item, lying, quest, counted): (Entity, &Lying, bool, bool),
) -> NoInventoryOutcome {
    let dropped = &lying.dropped;
    // Branch 1: `SetOnCollect` requires an inventory entry; an inventoryless creature skips it.
    if !counted && scripts.is_some_and(|scripts| scripts.wants_collect(dropped.item)) {
        return NoInventoryOutcome::LeftOnGround;
    }
    commands.entity(item).insert(Counted);
    let category = tables.category(dropped.item);
    // Branches 2 & 8: quest items, element stones, and category 14 require an inventory entry.
    if quest || tables.is_element_stone(dropped.item) || category == CATEGORY_14 {
        return NoInventoryOutcome::LeftOnGround;
    }
    // Branch 4: gold (`0x57FD80`), held below `0x7FFF_FFFF`.
    if dropped.kind == Kind::Gold {
        let next = i64::from(*gold).saturating_add(i64::from(dropped.amount));
        *gold = u32::try_from(next.clamp(0, MOST_GOLD)).unwrap_or(*gold);
        commands.entity(item).despawn();
        return NoInventoryOutcome::Gold(dropped.amount);
    }
    // Branch 5: hero-type creatures (`1..=9`, `0x426650`) may equip usable items into an empty hand
    // or class slot when not transformed (`+0x200` lacks `0x600000`).
    let creature = arms.creature_id();
    if !formed && (1..=9).contains(&creature) {
        let skills = arms.skills(level);
        let wearer = opensacred_rules::equipment::Wearer {
            creature,
            level,
            attributes: None,
            skills: Some(&skills),
        };
        let asks = tables.asks(dropped, rules);
        let values = Some(tables.values(dropped));
        if asks.category == WEAPON {
            let hands_empty = arms.left().is_none() && arms.right().is_none();
            if hands_empty && opensacred_rules::equipment::may_use(&wearer, &asks) {
                let left = TORCHES.contains(&asks.item) || matches!(asks.kind, BOW | CROSSBOW);
                commands.entity(npc).insert(crate::npcs::Rearms::equip_hand(
                    dropped.item,
                    left,
                    values,
                ));
                commands.entity(item).despawn();
                return NoInventoryOutcome::Equipped;
            }
        } else if opensacred_rules::equipment::slot_on_pickup(&wearer, &asks, |slot| {
            !arms.wears_in_slot(slot)
        })
        .is_some()
        {
            commands.entity(npc).insert(crate::npcs::Rearms::equip_worn(
                dropped.item,
                asks.category,
                values,
            ));
            commands.entity(item).despawn();
            return NoInventoryOutcome::Equipped;
        }
    }
    // Branch 10: no inventory entry — item jumps where it lies (`0x5592B0`).
    jumps.write(crate::drops::Jump(item));
    NoInventoryOutcome::Jumped
}

/// Handles [`NpcPickup`] messages for non-hero creatures without an inventory entry (`id >= 32`),
/// routing each through [`take_no_inventory`].
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn npc_pickup(
    mut commands: Commands,
    mut messages: MessageReader<NpcPickup>,
    mut jumps: MessageWriter<crate::drops::Jump>,
    (tables, rules, scripts): (
        Option<Res<crate::drops::Tables>>,
        Option<Res<crate::fight::Rules>>,
        Option<Res<crate::scripts::ScriptState>>,
    ),
    items: Query<(&Lying, Has<QuestItem>, Has<Counted>)>,
    mut npcs: Query<
        (
            &crate::npcs::Arms,
            &crate::ai::Mind,
            Option<&mut Purse>,
            Option<&crate::effects::Effects>,
        ),
        (Without<Body>, Without<crate::npcs::Dies>),
    >,
) {
    let (Some(tables), Some(rules)) = (tables, rules) else {
        messages.clear();
        return;
    };
    for &NpcPickup { creature, item } in messages.read() {
        let Ok((arms, mind, mut purse, effects)) = npcs.get_mut(creature) else {
            continue;
        };
        let Ok((lying, quest, counted)) = items.get(item) else {
            continue;
        };
        let formed = effects.is_some_and(|effects| {
            effects.holds(opensacred_rules::arts::BFG)
                || effects.holds(opensacred_rules::arts::RAILGUN)
        });
        let mut fallback = 0_u32;
        let gold = purse
            .as_deref_mut()
            .map_or(&mut fallback, |purse| &mut purse.0);
        let outcome = take_no_inventory(
            &mut commands,
            &mut jumps,
            (&tables, &rules, scripts.as_deref()),
            (creature, arms, mind.level, gold, formed),
            (item, lying, quest, counted),
        );
        debug!("pickup: inventoryless {creature} on {item}: {outcome:?}");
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
    factors: Option<&crate::motions::Factors>,
    (speed, rate): (f32, f32),
) -> Option<(AnimationNodeIndex, f32)> {
    let ((node, clip), player) =
        clips.and_then(|clips| Some((clips.pickup.clone()?, clips.player?)))?;
    let (mut player, mut transitions) = players.get_mut(player).ok()?;
    let length = animations.get(&clip).map_or(0.0, AnimationClip::duration);
    if length <= 0.0 || length > SANE {
        return None;
    }
    let factor = factors.map_or(1.0, |factors| factors.of(&clip));
    transitions
        .play(&mut player, node, blend(rate))
        .set_speed(speed * rate * factor);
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
    (clips, speed, animations, the_hero, rules, factors): (
        Option<Res<hero::Clips>>,
        Res<hero::GameSpeed>,
        Res<Assets<AnimationClip>>,
        Option<Res<hero::Hero>>,
        Option<Res<fight::Rules>>,
        Option<Res<crate::motions::Factors>>,
    ),
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    mut heroes: Query<
        (
            Entity,
            &mut Body,
            Option<&crate::riding::Seat>,
            Option<&fight::Combat>,
            Option<&fight::Frenzy>,
            Option<&crate::effects::Effects>,
        ),
        (With<Kneels>, Without<Picking>),
    >,
) {
    let kind = the_hero.as_deref().map_or(0, |hero| hero.creature);
    for (hero, mut body, seat, combat, frenzy, effects) in &mut heroes {
        commands.entity(hero).remove::<Kneels>();
        // Statue power-ups (`0x4A9555`–`0x4A9573`) skip stopping and on-foot clip 172 while
        // riding (`+0x14` bit 2).
        if seat.and_then(crate::riding::Seat::ridden).is_some() {
            continue;
        }
        body.stop();
        let rate = hero_rate(combat, frenzy, (kind, effects, rules.as_deref()));
        if let Some((node, length)) = play_pickup(
            clips.as_deref(),
            &mut players,
            &animations,
            factors.as_deref(),
            (speed.0, rate),
        ) {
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
/// (`cCreature::pickupItem`, `0x558080`; docs/decisions/items.md, "No-room item jumps once per
/// pick-up clip"), and its order ends as the clip ends, or as another
/// clip takes the pick-up's place (a strike, a fall).
pub(crate) fn picking(
    mut taking: Taking,
    clips: Option<Res<hero::Clips>>,
    players: Query<(&AnimationPlayer, &AnimationTransitions)>,
    mut heroes: Query<(Entity, &mut Picking, Option<&Body>, Option<&QueuedTarget>)>,
) {
    for (hero, mut picking, body, queued) in &mut heroes {
        let active = clips
            .as_deref()
            .and_then(|clips| clips.player)
            .and_then(|player| players.get(player).ok())
            .and_then(|(player, transitions)| playing(player, transitions, picking.node));
        let Some((time, finished)) = active else {
            taking
                .commands
                .entity(hero)
                .remove::<(Picking, QueuedTarget)>();
            continue;
        };
        if !picking.taken && time >= picking.length / 2.0 {
            picking.taken = true;
            taking.take(picking.item, (hero, body.and_then(Body::level)));
        }
        if finished {
            taking
                .commands
                .entity(hero)
                .remove::<(Picking, QueuedTarget)>();
            if let Some(queued) = queued.filter(|queued| queued.then.is_none()) {
                let target = queued.target;
                taking
                    .commands
                    .queue(move |world: &mut World| hand_to_state_one(world, hero, target));
            }
        }
    }
}

/// A hero that fights, shoots, makes an art or talks, for which the collecting does not start and
/// ends (`0x530C9F`: the AI's states 4, 6, 8, 10 and 11 and the action 7), or that dies.
type Busy = Or<(
    With<attack::Attack>,
    With<attack::Striking>,
    With<crate::making::Making>,
    With<crate::making::Playing>,
    With<crate::talk::Talking>,
    With<crate::npcs::Dies>,
)>;

/// A left click on the bar's Collect button (`UI_TB_COLLECT`), or the key A (`cEngine_receiveEvent`,
/// `0x618090`, #1591), sends the hero collecting: the creature event `0x113`, which the hero takes
/// as the AI's state 12 without a target (`0x530C9F`), unless it is [`Busy`]. The click holds the
/// button down (`bar::CollectDown`), the key leaves it be. The key works over the interface too,
/// so it is not of `frame::Control`; the open console takes it (#1554).
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources, queries and system params as arguments"
)]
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
    (modals, cinema): (crate::inventory::Modals, Option<Res<crate::cinema::Look>>),
    heroes: Query<Entity, With<Body>>,
    busy: Query<(), Busy>,
    mut sounds: MessageWriter<crate::sfx::Play>,
) {
    if modals.blocks() || cinema.is_some_and(|cinema| cinema.shown()) {
        return;
    }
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
    // `0x618090` triggers Collect on `A` without Control (docs/re/window.md).
    let keyed = keys.just_pressed(crate::controls::Action::Collect)
        && !keys.modifiers().control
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
            .remove::<(Picks, Picking, Opens, QueuedTarget, crate::signposts::Reads)>()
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
        .remove::<(Picks, Picking, Opens, QueuedTarget, crate::signposts::Reads)>()
        .insert(Collects(Collecting::Seeking));
    Ok("the hero collects the items about it".into())
}

/// Steps each collecting hero on (`0x4EC560` without a target). Looking, it finds the first item
/// on its layer that it may carry ([`Taking::carries`]) by the square rings of cells about its
/// cell ([`next_item`]) and walks to the item's point, stopping within [`COLLECT_STOP`]; nothing
/// found, it goes idle (`0x54E6D0`). Standing, it plays its pick-up, takes every item of the
/// 3 × 3 cells about it at the clip's half (`cCreature::pickupItem`, `0x558080`), or at once
/// while riding ([`crate::riding::Seat::ridden`], `0x4ECC71`–`0x4ECC77`) or without a clip, and
/// looks again [`LOOKS_AGAIN`] before the clip's end; nothing about it at the half, it goes idle.
/// A fight, an art or another clip in its pick-up's place ends it. The items still in flight count
/// as those at rest: neither the state 12 nor `0x558080` asks after the flight (`+0x14` bit
/// `0x100000`, which `0x558080` clears as it takes the item; #1646). It neither seeks nor takes an
/// item that the options' collect mode leaves ([`Taking::passes`]).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
pub(crate) fn collect(
    mut taking: Taking,
    (heights, settings): (Res<Heights>, Option<Res<crate::settings::Settings>>),
    (clips, speed, animations, the_hero, rules, factors): (
        Option<Res<hero::Clips>>,
        Res<hero::GameSpeed>,
        Res<Assets<AnimationClip>>,
        Option<Res<hero::Hero>>,
        Option<Res<fight::Rules>>,
        Option<Res<crate::motions::Factors>>,
    ),
    lying: Query<(Entity, &GlobalTransform, Option<&Flying>), With<Lying>>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    busy: Query<(), Busy>,
    mut heroes: Query<(
        Entity,
        &Transform,
        &mut Body,
        &mut Collects,
        Option<&crate::riding::Seat>,
        (
            Option<&fight::Combat>,
            Option<&fight::Frenzy>,
            Option<&crate::effects::Effects>,
        ),
    )>,
) {
    let kind = the_hero.as_deref().map_or(0, |hero| hero.creature);
    for (hero, transform, mut body, mut collects, seat, (combat, frenzy, effects)) in &mut heroes {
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
                // Targetless AI state 12 (`0x4EC560`) skips on-foot clip 172 while mounted
                // (`0x4ECC71`–`0x4ECC77`), collecting immediately from horseback regardless of
                // `PICKUPANIM`.
                let riding = seat.and_then(crate::riding::Seat::ridden).is_some();
                let clips = clips
                    .as_deref()
                    .filter(|_| !riding && animated(settings.as_deref()));
                match play_pickup(
                    clips,
                    &mut players,
                    &animations,
                    factors.as_deref(),
                    (speed.0, rate),
                ) {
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

/// Steps each collecting non-hero creature on (AI state 12, `0x4EC560`, `Without<Body>`;
/// docs/re/items.md, "The automatic pick-up (the AI's state 12)"): searches square rings out to
/// [`COLLECTS_WITHIN`] on its layer for equippable items, walks within [`COLLECT_STOP`], and
/// equips every equippable item on the 3 × 3 cells about it directly via `0x54ACC0` / `sdk_EQUIP`
/// with no clip or rising line.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
pub(crate) fn collect_npcs(
    mut commands: Commands,
    (heights, tables): (Res<Heights>, Option<Res<crate::drops::Tables>>),
    lying: Query<(Entity, &GlobalTransform, &Lying, Option<&Flying>)>,
    mut npcs: Query<
        (
            Entity,
            &Transform,
            &crate::ai::Mind,
            &crate::npcs::Arms,
            Option<&crate::crowd::InTheWay>,
            Option<&crate::npcs::Walk>,
            &mut Collects,
            Has<crate::npcs::Dies>,
        ),
        Without<Body>,
    >,
) {
    let Some(tables) = tables else {
        return;
    };
    for (npc, transform, mind, arms, way, walk, mut collects, dying) in &mut npcs {
        if dying {
            commands.entity(npc).remove::<Collects>();
            continue;
        }
        let here = transform.translation;
        let level = way.and_then(|way| way.level);
        let occupied = (arms.left().is_some(), arms.right().is_some());
        let equippable = |dropped: &Dropped| {
            crate::npcs::Rearms::equip_picked(
                dropped.item,
                tables.category(dropped.item),
                Some(tables.weapon_kind(dropped.item)),
                None,
                occupied,
            )
            .is_some()
        };
        let on_layer_items = || {
            lying
                .iter()
                .map(|(item, at, lying, flying)| (item, at.translation(), lying, flying))
                .filter(|&(_, at, _, flying)| {
                    on_layer(&heights, level, at, flying.map(Flying::level))
                })
                .map(|(item, at, lying, _)| (item, at, lying))
                .collect::<Vec<_>>()
        };
        match collects.0 {
            Collecting::Seeking => match next_item(
                here,
                on_layer_items()
                    .into_iter()
                    .filter(|(_, _, lying)| equippable(&lying.dropped))
                    .map(|(item, at, _)| (item, at)),
            ) {
                Some((item, at)) => {
                    commands
                        .entity(npc)
                        .insert(crate::npcs::Walk::to(at, level, mind.speed).within(COLLECT_STOP));
                    collects.0 = Collecting::Walking(item);
                }
                None => {
                    commands.entity(npc).remove::<Collects>();
                }
            },
            Collecting::Walking(item) => {
                let Ok((at, ..)) = lying.get(item).map(|(_, at, ..)| (at.translation(),)) else {
                    collects.0 = Collecting::Seeking;
                    continue;
                };
                if (at - here).xz().length() <= COLLECT_STOP {
                    commands.entity(npc).remove::<crate::npcs::Walk>();
                } else if walk.is_some() {
                    continue;
                }
                let centre = paths::cell_of(here.x, here.z);
                let mut hands = occupied;
                let mut pending: Option<crate::npcs::Rearms> = None;
                for (nearby, at, lying) in on_layer_items() {
                    let cell = paths::cell_of(at.x, at.z);
                    if (cell.0 - centre.0).abs() <= 1
                        && (cell.1 - centre.1).abs() <= 1
                        && let Some(rearms) = equip_npc_item(
                            &mut commands,
                            &tables,
                            (nearby, &lying.dropped),
                            &mut hands,
                        )
                    {
                        match &mut pending {
                            Some(merged) => merged.merge(rearms),
                            None => pending = Some(rearms),
                        }
                    }
                }
                if let Some(rearms) = pending {
                    commands.entity(npc).insert(rearms);
                    collects.0 = Collecting::Seeking;
                } else {
                    commands.entity(npc).remove::<Collects>();
                }
            }
            Collecting::Picking { .. } => {
                collects.0 = Collecting::Seeking;
            }
        }
    }
}

/// Whether a creature standing at `picker` takes the item at `item`: within `reach` on the ground,
/// the integer root rounded to the nearest (`0x53A170`, `0x53C8E5`–`0x53C934`).
fn takes_within(picker: Vec3, item: Vec3, reach: f32) -> bool {
    (item - picker).xz().length().round() <= reach
}

/// Whether a hero standing at `hero` takes the item at `item`: within [`REACH`] of it on the
/// ground, the integer root rounded to the nearest (`0x53A170`, `0x53C8E5`–`0x53C934`).
fn takes(hero: Vec3, item: Vec3) -> bool {
    takes_within(hero, item, REACH)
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
            .add_message::<Taken>()
            .add_message::<Spent>()
            .add_message::<TakenForQuest>()
            .add_message::<TakenForCollect>()
            .add_message::<TakenPlaced>()
            .add_message::<TakenToRun>()
            .add_message::<Given>()
            .add_message::<NpcPickup>()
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
                    resume_queued.after(hero::run).before(take),
                    take.after(hero::run),
                    take_npcs.after(hero::run),
                    npc_pickup.after(take_npcs),
                    picking.after(take),
                    kneel.after(take).before(picking),
                    send_collecting.before(collect),
                    collect.after(picking),
                    collect_npcs.after(take_npcs),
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
        assert!(full.items.iter().all(|&(key, _)| !full.marked(key)));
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
            level: None,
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
        app.world_mut()
            .insert_resource(crate::scripts::ScriptState::for_test_collect(&[(1711, 2)]));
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
            level: None,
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
        let tables = crate::drops::Tables::of_items(&[]).with_element_stones(&[6008, 9999]);
        let mut app = App::new();
        app.insert_resource(pack)
            .insert_resource(tables)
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
        let mut stone = dropped(Kind::Other, 9999, 1);
        stone.script = Some("res:stone_fire".into());
        let stone_ent = app
            .world_mut()
            .spawn((
                Lying {
                    dropped: stone,
                    resting: true,
                    level: None,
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
        assert_eq!(pack.quest[0].item, 9999);
        let for_quest: Vec<TakenForQuest> = app
            .world_mut()
            .resource_mut::<Messages<TakenForQuest>>()
            .drain()
            .collect();
        assert_eq!(for_quest.len(), 1);
        assert_eq!(for_quest[0].item, 9999);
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

    #[test]
    fn category_14_key_routes_to_keys_list_bypassing_full_pack_without_sound() {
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
        let pack_count = pack.items.len();
        let tables = crate::drops::Tables::of_items(&[(9876, CATEGORY_14, 0)]);
        let mut app = App::new();
        app.insert_resource(pack)
            .insert_resource(tables)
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
        let key_ent = app
            .world_mut()
            .spawn((
                Lying {
                    dropped: dropped(Kind::Other, 9876, 1),
                    resting: true,
                    level: None,
                },
                crate::npcs::ScriptItem {
                    index: 7,
                    uses: None,
                    take: Some("take_key".into()),
                },
            ))
            .id();
        app.update();

        assert!(app.world().get_entity(key_ent).is_err());
        let pack = app.world().resource::<Pack>();
        assert_eq!(pack.keys, vec![9876]);
        assert_eq!(pack.items.len(), pack_count);
        assert!(pack.held.is_none());
        let taken: Vec<Taken> = app
            .world_mut()
            .resource_mut::<Messages<Taken>>()
            .drain()
            .collect();
        assert_eq!(taken.len(), 1);
        assert_eq!(taken[0].0, 9876);
        let sounds: Vec<sfx::Play> = app
            .world_mut()
            .resource_mut::<Messages<sfx::Play>>()
            .drain()
            .collect();
        assert!(sounds.is_empty(), "category-14 key pickup plays no sound");
        let placed: Vec<TakenPlaced> = app
            .world_mut()
            .resource_mut::<Messages<TakenPlaced>>()
            .drain()
            .collect();
        assert_eq!(placed.len(), 1);
        assert_eq!(placed[0].0, 7);
        let to_run: Vec<TakenToRun> = app
            .world_mut()
            .resource_mut::<Messages<TakenToRun>>()
            .drain()
            .collect();
        assert_eq!(to_run.len(), 1);
        assert_eq!(to_run[0].0, "take_key");

        // `Pack::add_key` caps at 256 entries (`+0xD5C`, `0x5DB030`).
        let mut cap = Pack::default();
        for id in 0..256_u32 {
            assert!(cap.add_key(id));
        }
        assert!(!cap.add_key(999));
        assert_eq!(cap.keys.len(), 256);
    }

    #[test]
    fn shift_clicking_a_lying_item_neither_picks_nor_steers() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Aim>()
            .init_resource::<Heights>()
            .init_resource::<crate::buildings::Buildings>()
            .insert_resource(Pointer(Some(Vec2::new(100.0, 100.0))))
            .init_resource::<crate::under_cursor::UnderCursor>()
            .add_systems(Update, (hero::steer, pick.after(hero::steer)));
        let mut camera = Camera::default();
        camera.computed.clip_from_view =
            Projection::Orthographic(OrthographicProjection::default_3d()).get_clip_from_view();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(800, 600),
            scale_factor: 1.0,
        });
        app.world_mut().spawn((
            camera,
            GlobalTransform::from(
                Transform::from_translation(Vec3::new(0.0, 200.0, 200.0))
                    .looking_at(Vec3::ZERO, Vec3::Y),
            ),
        ));
        let hero = app
            .world_mut()
            .spawn((Transform::default(), Body::standing()))
            .id();
        let item = app
            .world_mut()
            .spawn((
                Lying {
                    dropped: dropped(Kind::Other, 100, 1),
                    resting: true,
                    level: None,
                },
                GlobalTransform::from_translation(Vec3::new(150.0, 0.0, 150.0)),
            ))
            .id();
        app.world_mut()
            .resource_mut::<crate::under_cursor::UnderCursor>()
            .0 = Some(item);
        // With Shift (`Action::Walk`) held, clicking a lying item sends neither walk nor pickup.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ShiftLeft);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(app.world().get::<Picks>(hero).is_none());
        assert!(!app.world().get::<Body>(hero).unwrap().ordered());
        // With Shift held and nothing under cursor, clicking empty ground still steers.
        app.world_mut()
            .resource_mut::<crate::under_cursor::UnderCursor>()
            .0 = None;
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .reset(MouseButton::Left);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(app.world().get::<Picks>(hero).is_none());
        assert!(app.world().get::<Body>(hero).unwrap().ordered());
        // Releasing Shift and clicking the lying item orders the pick-up walk.
        app.world_mut()
            .resource_mut::<crate::under_cursor::UnderCursor>()
            .0 = Some(item);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::ShiftLeft);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .reset(MouseButton::Left);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(app.world().get::<Picks>(hero).is_some());
        assert!(app.world().get::<Body>(hero).unwrap().ordered());
    }

    #[test]
    fn picking_up_puts_item_onto_cursor_only_on_items_page() {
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
        let run = |page: u8| {
            let mut app = App::new();
            app.init_resource::<Pack>()
                .init_resource::<fight::Experience>()
                .init_resource::<fight::Rules>()
                .insert_resource(crate::inventory::Shown(true))
                .insert_resource(crate::inventory::Page(page))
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
                dropped: dropped(Kind::Other, 100, 1),
                resting: true,
                level: None,
            });
            app.update();
            let pack = app.world().resource::<Pack>();
            (pack.held.as_ref().map(|h| h.dropped.item), pack.items.len())
        };
        assert_eq!(run(0), (Some(100), 0));
        assert_eq!(run(1), (None, 1));
        assert_eq!(run(2), (None, 1));
    }

    #[test]
    fn collect_does_not_start_while_talking() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Pointer>()
            .init_resource::<UiScale>()
            .init_resource::<crate::bar::UiImages>()
            .init_resource::<Time<Real>>()
            .add_message::<sfx::Play>()
            .add_systems(Update, send_collecting);
        let npc = app.world_mut().spawn_empty().id();
        let hero = app
            .world_mut()
            .spawn((Body::standing(), crate::talk::Talking::with(npc, false)))
            .id();
        // Walking to talk: pressing Collect (`A`) does not insert `Collects`.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyA);
        app.update();
        assert!(app.world().get::<Collects>(hero).is_none());
        assert!(start_collecting(app.world_mut()).is_err());
        // In open dialogue: still refused.
        app.world_mut()
            .entity_mut(hero)
            .insert(crate::talk::Talking::with(npc, true));
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset(KeyCode::KeyA);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyA);
        app.update();
        assert!(app.world().get::<Collects>(hero).is_none());
        // Once dialogue ends, Collect starts normally.
        app.world_mut()
            .entity_mut(hero)
            .remove::<crate::talk::Talking>();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset(KeyCode::KeyA);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyA);
        app.update();
        assert!(app.world().get::<Collects>(hero).is_some());
    }

    #[test]
    fn take_stops_walking_hero_within_50_of_offset_target_and_walk_level_follows_building_floor() {
        use opensacred_data::world::{Building, Cell, Layer, LayerCell, SIDE, Sector};
        // 1. `take` stops a walking hero once within `PICK_STOP` (50) of `item + (25, 25)` and
        // takes the item immediately (without clips); farther than 50, the hero keeps walking.
        let run_take = |hero_x: f32| {
            let mut app = App::new();
            app.insert_resource(Heights::row(&[0x40; 10]))
                .init_resource::<Pack>()
                .init_resource::<fight::Experience>()
                .init_resource::<fight::Rules>()
                .init_resource::<hero::GameSpeed>()
                .init_resource::<Assets<AnimationClip>>()
                .add_message::<Taken>()
                .add_message::<sfx::Play>()
                .add_message::<TakenPlaced>()
                .add_message::<TakenToRun>()
                .add_message::<TakenForQuest>()
                .add_message::<TakenForCollect>()
                .add_message::<crate::remarks::Remark>()
                .add_message::<crate::drops::Jump>()
                .add_systems(Update, take);
            let item_pos = crate::iso::ground(5.5, 0.5);
            let item = app
                .world_mut()
                .spawn((
                    Lying {
                        dropped: dropped(Kind::Gold, 5132, 10),
                        resting: true,
                        level: None,
                    },
                    GlobalTransform::from_translation(item_pos),
                ))
                .id();
            let mut body = Body::standing();
            body.send(item_pos + Vec3::new(BESIDE, 0.0, BESIDE));
            let hero = app
                .world_mut()
                .spawn((
                    Transform::from_xyz(hero_x, item_pos.y, item_pos.z + BESIDE),
                    body,
                    Picks(item),
                ))
                .id();
            app.update();
            (
                app.world().resource::<Pack>().gold,
                app.world().get::<Picks>(hero).is_some(),
            )
        };
        let aim_x = crate::iso::ground(5.5, 0.5).x + BESIDE;
        // 60 units away (> PICK_STOP = 50): hero keeps walking with `Picks` still set.
        assert_eq!(run_take(aim_x - 60.0), (0, true));
        // 40 units away (<= PICK_STOP = 50): hero stops and takes the gold immediately.
        assert_eq!(run_take(aim_x - 40.0), (10, false));

        // 2. `walk_level` returns the active building floor under a building cell and `item_level`
        // outside a building footprint.
        let base_cell = Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags: 0,
            ground: 0x40,
        };
        let mut cells = vec![base_cell.clone(); SIDE * SIDE];
        // Mark cell (5, 5) as part of the building anchored at (4, 4).
        cells[5 * SIDE + 5].flags = crate::buildings::BUILDING_CELL;
        cells[5 * SIDE + 5].offsets = [-1, -1];
        let floor_cell = LayerCell {
            ground: 0x40,
            flags: 0,
            heights2: [0; 4],
            offsets: [0, 0],
        };
        let layer = Layer {
            x: 4,
            y: 4,
            width: 3,
            height: 3,
            cells: vec![floor_cell; 9],
        };
        let sector = Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells,
            statics: Vec::new(),
            layers: vec![layer.clone(), layer],
            buildings: vec![Building {
                cell: u16::try_from(4 * SIDE + 4).unwrap(),
                floors: vec![1, 2],
                heights: vec![0, 112],
                open: false,
            }],
        };
        let mut heights = Heights::default();
        heights.add(&sector);
        let first = heights.floor_level((4, 4), 1);
        let second = heights.floor_level((4, 4), 2);
        assert!(first.is_some() && second.is_some());
        let inside_pos = crate::iso::ground(5.5, 5.5);
        let outside_pos = crate::iso::ground(1.5, 1.5);
        // Outside a building cell: preserves item's own layer.
        assert_eq!(walk_level(Some(&heights), None, outside_pos, first), first);
        // Inside building cell while outside (state 1 -> floor 0): walks on ground (`None`).
        let closed = crate::buildings::Buildings::default();
        assert_eq!(
            walk_level(Some(&heights), Some(&closed), inside_pos, second),
            None
        );
        // Inside building cell with floor 1 active (state 2 -> floor 1): targets floor 1 even if
        // item was tagged with floor 2.
        let on_first = crate::buildings::Buildings::inside((4, 4), 1);
        assert_eq!(
            walk_level(Some(&heights), Some(&on_first), inside_pos, second),
            first
        );
        // Inside building cell with floor 2 active (state 4 -> floor 2): targets floor 2.
        let on_second = crate::buildings::Buildings::inside((4, 4), 2);
        assert_eq!(
            walk_level(Some(&heights), Some(&on_second), inside_pos, first),
            second
        );
    }

    #[test]
    fn mounted_pick_dismounts_and_picking_hands_queued_target_back_to_state_one() {
        // 1. Mounted hero clicking a lying item with `PICKUPANIM` on queues the item with its
        // horse saved in `then`, dismounts, then `resume_queued` starts `Picks(item)` keeping
        // `QueuedTarget { target: horse, then: None }`.
        let mut app = App::new();
        app.init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Aim>()
            .insert_resource(Pointer(Some(Vec2::new(100.0, 100.0))))
            .init_resource::<crate::under_cursor::UnderCursor>()
            .add_systems(Update, (pick, resume_queued.after(pick)));
        let horse = app
            .world_mut()
            .spawn((
                Transform::default(),
                GlobalTransform::default(),
                crate::riding::Horse { class: 1 },
                fight::Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
            ))
            .id();
        let hero = app
            .world_mut()
            .spawn((
                Transform::default(),
                Body::standing(),
                crate::riding::Seat::Riding {
                    horse,
                    speeds: [100.0, 200.0],
                    offset: Vec3::ZERO,
                },
            ))
            .id();
        let item = app
            .world_mut()
            .spawn((
                Lying {
                    dropped: dropped(Kind::Gold, 5132, 10),
                    resting: true,
                    level: None,
                },
                GlobalTransform::from_xyz(80.0, 0.0, 0.0),
            ))
            .id();
        app.world_mut()
            .resource_mut::<crate::under_cursor::UnderCursor>()
            .0 = Some(item);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        // `get_off` has no dismount clip here, so `Seat` was removed when queued commands ran on
        // the first frame; next frame `resume_queued` starts `Picks(item)` and moves `horse` into
        // `QueuedTarget::target`.
        assert!(app.world().get::<crate::riding::Seat>(hero).is_none());
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .reset(MouseButton::Left);
        app.update();
        assert_eq!(
            app.world().get::<Picks>(hero).map(|picks| picks.0),
            Some(item)
        );
        assert_eq!(
            app.world().get::<QueuedTarget>(hero).copied(),
            Some(QueuedTarget {
                target: horse,
                then: None,
            })
        );

        // 2. At `picking` clip end, a queued state-1 target (`+0x138`, `+0x13C == 1234`) is handed
        // back to state 1 (`Picks(second_item)`).
        let mut pick_app = App::new();
        pick_app
            .add_plugins((
                MinimalPlugins,
                bevy::asset::AssetPlugin::default(),
                bevy::animation::AnimationPlugin,
            ))
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(600),
            ))
            .init_resource::<Pack>()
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
            .add_systems(Update, picking);
        let mut clip = AnimationClip::default();
        clip.set_duration(0.4);
        let clip_handle = pick_app
            .world_mut()
            .resource_mut::<Assets<AnimationClip>>()
            .add(clip);
        let (graph, graph_node) = AnimationGraph::from_clip(clip_handle.clone());
        let graph_handle = pick_app
            .world_mut()
            .resource_mut::<Assets<AnimationGraph>>()
            .add(graph);
        let mut player = AnimationPlayer::default();
        let mut trans = AnimationTransitions::new();
        trans.play(&mut player, graph_node, Duration::ZERO);
        let player_ent = pick_app
            .world_mut()
            .spawn((player, trans, AnimationGraphHandle(graph_handle)))
            .id();
        let mut hero_clips = hero::Clips::played_by(player_ent);
        hero_clips.pickup = Some((graph_node, clip_handle));
        pick_app.insert_resource(hero_clips);
        let first_item = pick_app
            .world_mut()
            .spawn((
                Lying {
                    dropped: dropped(Kind::Gold, 5132, 25),
                    resting: true,
                    level: None,
                },
                GlobalTransform::from_xyz(10.0, 0.0, 0.0),
            ))
            .id();
        let second_item = pick_app
            .world_mut()
            .spawn((
                Lying {
                    dropped: dropped(Kind::Gold, 5132, 50),
                    resting: true,
                    level: None,
                },
                GlobalTransform::from_xyz(60.0, 0.0, 0.0),
            ))
            .id();
        let hero2 = pick_app
            .world_mut()
            .spawn((
                Transform::default(),
                Body::standing(),
                Picking {
                    item: first_item,
                    node: graph_node,
                    length: 0.4,
                    taken: false,
                },
                QueuedTarget {
                    target: second_item,
                    then: None,
                },
            ))
            .id();
        // `Time<Virtual>` caps `dt` at 0.25s: tick 1 dt=0; tick 2 PostUpdate -> 0.25s (>= half
        // 0.2s, not finished); tick 3 Update takes gold (25), PostUpdate -> 0.4s (finished);
        // tick 4 Update sees `is_finished` and hands `second_item` back to state 1.
        pick_app.update();
        pick_app.update();
        pick_app.update();
        assert_eq!(pick_app.world().resource::<Pack>().gold, 25);
        assert!(pick_app.world().get::<Picking>(hero2).is_some());
        pick_app.update();
        assert!(pick_app.world().get::<Picking>(hero2).is_none());
        assert!(pick_app.world().get::<QueuedTarget>(hero2).is_none());
        assert_eq!(
            pick_app.world().get::<Picks>(hero2).map(|picks| picks.0),
            Some(second_item)
        );
        assert!(pick_app.world().get::<Body>(hero2).unwrap().ordered());
    }

    #[test]
    fn non_hero_creatures_equip_items_and_inventoryless_pickup_follows_0x558080() {
        // 1. State 1 sub-state 3 (`take_npcs`): non-hero within `NPC_REACH` (150 <= 200) equips
        // directly via `Rearms` without clip/line; beyond `NPC_REACH` (205 > 200) leaves it.
        let mut app = App::new();
        let tables = crate::drops::Tables::of_items(&[
            (1712, WEAPON, 0),
            (1200, 13, 0),
            (4001, 6, 0),
            (5132, 0, 0),
            (9999, CATEGORY_14, 0),
        ])
        .with_weapon_kinds(&[(1712, 1)]);
        app.insert_resource(tables)
            .insert_resource(Heights::row(&[0x40; 20]))
            .add_systems(Update, (take_npcs, collect_npcs.after(take_npcs)));

        let sword_near = app
            .world_mut()
            .spawn((
                Lying {
                    dropped: dropped(Kind::Weapon, 1712, 1),
                    resting: true,
                    level: None,
                },
                GlobalTransform::from_xyz(150.0, 0.0, 0.0),
            ))
            .id();
        let sword_far = app
            .world_mut()
            .spawn((
                Lying {
                    dropped: dropped(Kind::Weapon, 1712, 1),
                    resting: true,
                    level: None,
                },
                GlobalTransform::from_xyz(205.0, 0.0, 0.0),
            ))
            .id();
        let npc_near = app
            .world_mut()
            .spawn((
                Transform::default(),
                crate::npcs::Arms::for_test(opensacred_rules::fight::Base::default(), &[], &[]),
                Picks(sword_near),
            ))
            .id();
        let npc_far = app
            .world_mut()
            .spawn((
                Transform::default(),
                crate::npcs::Arms::for_test(opensacred_rules::fight::Base::default(), &[], &[]),
                Picks(sword_far),
            ))
            .id();
        app.update();
        assert!(app.world().get::<crate::npcs::Rearms>(npc_near).is_some());
        assert!(app.world().get_entity(sword_near).is_err());
        assert!(app.world().get::<crate::npcs::Rearms>(npc_far).is_none());
        assert!(app.world().get_entity(sword_far).is_ok());

        // 2. State 12 (`collect_npcs`): seeks equippable item, walks to it, and equips both a
        // sword and armour on the 3x3 cells about it in one merged `Rearms`.
        let cell_pos = crate::iso::ground(5.5, 0.5);
        let c_sword = app
            .world_mut()
            .spawn((
                Lying {
                    dropped: dropped(Kind::Weapon, 1712, 1),
                    resting: true,
                    level: None,
                },
                GlobalTransform::from_translation(cell_pos),
            ))
            .id();
        let c_armour = app
            .world_mut()
            .spawn((
                Lying {
                    dropped: dropped(Kind::Armour, 4001, 1),
                    resting: true,
                    level: None,
                },
                GlobalTransform::from_translation(cell_pos + Vec3::new(10.0, 0.0, 0.0)),
            ))
            .id();
        let collector = app
            .world_mut()
            .spawn((
                Transform::from_translation(cell_pos),
                crate::ai::Mind::new(cell_pos, 0, (false, false), None, [70.0, 180.0], (76, 2)),
                crate::npcs::Arms::for_test(opensacred_rules::fight::Base::default(), &[], &[]),
                Collects::seeking(),
            ))
            .id();
        // Tick 1: Seeking -> Walking; Tick 2: already within COLLECT_STOP -> equips both!
        app.update();
        app.update();
        assert!(app.world().get::<crate::npcs::Rearms>(collector).is_some());
        assert!(app.world().get_entity(c_sword).is_err());
        assert!(app.world().get_entity(c_armour).is_err());

        // 3. `take_no_inventory` (`0x558080` for creatures with `id >= 32`):
        // - takes gold into purse
        // - equips usable weapon for hero-class creature (id 1) into empty hand
        // - leaves `SetOnCollect`, quest, element stone, and category 14 on ground
        // - jumps items that cannot be equipped (e.g., non-hero creature or hands full)
        let mut inv_app = App::new();
        inv_app
            .add_message::<crate::drops::Jump>()
            .insert_resource(
                crate::drops::Tables::of_items(&[
                    (1712, WEAPON, 0),
                    (5132, 0, 0),
                    (9999, CATEGORY_14, 0),
                    (6008, 15, 0),
                ])
                .with_weapon_kinds(&[(1712, 1)])
                .with_element_stones(&[6008]),
            )
            .insert_resource(fight::Rules::default())
            .insert_resource(crate::scripts::ScriptState::for_test_collect(&[(1712, 1)]));

        #[derive(Resource, Default)]
        struct Results(Vec<NoInventoryOutcome>, u32);
        inv_app.init_resource::<Results>();

        fn run_no_inv(
            mut commands: Commands,
            mut jumps: MessageWriter<crate::drops::Jump>,
            tables: Res<crate::drops::Tables>,
            rules: Res<fight::Rules>,
            scripts: Res<crate::scripts::ScriptState>,
            mut out: ResMut<Results>,
        ) {
            let hero_base = opensacred_rules::fight::Base {
                id: 1,
                ..Default::default()
            };
            let goblin_base = opensacred_rules::fight::Base {
                id: 76,
                ..Default::default()
            };
            let hero_arms = crate::npcs::Arms::for_test(hero_base, &[], &[]);
            let goblin_arms = crate::npcs::Arms::for_test(goblin_base, &[], &[]);
            let npc_h = commands.spawn_empty().id();
            let npc_g = commands.spawn_empty().id();
            let mut gold = 0_u32;

            // Gold -> Gold(75)
            let g_ent = commands.spawn_empty().id();
            let g_lying = Lying {
                dropped: dropped(Kind::Gold, 5132, 75),
                resting: true,
                level: None,
            };
            out.0.push(take_no_inventory(
                &mut commands,
                &mut jumps,
                (&tables, &rules, Some(&scripts)),
                (npc_g, &goblin_arms, 5, &mut gold, false),
                (g_ent, &g_lying, false, false),
            ));

            // SetOnCollect wanted item -> LeftOnGround
            let w_ent = commands.spawn_empty().id();
            let w_lying = Lying {
                dropped: dropped(Kind::Weapon, 1712, 1),
                resting: true,
                level: None,
            };
            out.0.push(take_no_inventory(
                &mut commands,
                &mut jumps,
                (&tables, &rules, Some(&scripts)),
                (npc_h, &hero_arms, 5, &mut gold, false),
                (w_ent, &w_lying, false, false),
            ));

            // Category 14 -> LeftOnGround
            let c14_ent = commands.spawn_empty().id();
            let c14_lying = Lying {
                dropped: dropped(Kind::Other, 9999, 1),
                resting: true,
                level: None,
            };
            out.0.push(take_no_inventory(
                &mut commands,
                &mut jumps,
                (&tables, &rules, None),
                (npc_h, &hero_arms, 5, &mut gold, false),
                (c14_ent, &c14_lying, false, false),
            ));

            // Element stone -> LeftOnGround
            let es_ent = commands.spawn_empty().id();
            let es_lying = Lying {
                dropped: dropped(Kind::Other, 6008, 1),
                resting: true,
                level: None,
            };
            out.0.push(take_no_inventory(
                &mut commands,
                &mut jumps,
                (&tables, &rules, None),
                (npc_h, &hero_arms, 5, &mut gold, false),
                (es_ent, &es_lying, false, false),
            ));

            // Hero-class creature with empty hands takes usable sword -> Equipped
            let eq_ent = commands.spawn_empty().id();
            out.0.push(take_no_inventory(
                &mut commands,
                &mut jumps,
                (&tables, &rules, None),
                (npc_h, &hero_arms, 5, &mut gold, false),
                (eq_ent, &w_lying, false, false),
            ));

            // Non-hero creature (goblin 76) cannot equip via branch 5 -> Jumped
            let jp_ent = commands.spawn_empty().id();
            out.0.push(take_no_inventory(
                &mut commands,
                &mut jumps,
                (&tables, &rules, None),
                (npc_g, &goblin_arms, 5, &mut gold, false),
                (jp_ent, &w_lying, false, false),
            ));
            out.1 = gold;
        }
        inv_app.add_systems(Update, run_no_inv);
        inv_app.update();
        let res = inv_app.world().resource::<Results>();
        assert_eq!(
            res.0,
            vec![
                NoInventoryOutcome::Gold(75),
                NoInventoryOutcome::LeftOnGround,
                NoInventoryOutcome::LeftOnGround,
                NoInventoryOutcome::LeftOnGround,
                NoInventoryOutcome::Equipped,
                NoInventoryOutcome::Jumped,
            ]
        );
        assert_eq!(res.1, 75);
        assert_eq!(
            inv_app
                .world_mut()
                .resource_mut::<Messages<crate::drops::Jump>>()
                .drain()
                .count(),
            1
        );
    }

    #[test]
    fn kneel_skips_stopping_and_pickup_clip_while_mounted() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            bevy::animation::AnimationPlugin,
        ))
        .init_resource::<hero::GameSpeed>()
        .add_systems(Update, kneel);

        let mut clip = AnimationClip::default();
        clip.set_duration(0.4);
        let clip_handle = app
            .world_mut()
            .resource_mut::<Assets<AnimationClip>>()
            .add(clip);
        let (graph, graph_node) = AnimationGraph::from_clip(clip_handle.clone());
        let graph_handle = app
            .world_mut()
            .resource_mut::<Assets<AnimationGraph>>()
            .add(graph);
        let player_ent = app
            .world_mut()
            .spawn((
                AnimationPlayer::default(),
                AnimationTransitions::new(),
                AnimationGraphHandle(graph_handle),
            ))
            .id();
        let mut hero_clips = hero::Clips::played_by(player_ent);
        hero_clips.pickup = Some((graph_node, clip_handle));
        app.insert_resource(hero_clips);

        // Mounted hero: Kneels is cleared without stopping movement or starting Picking.
        let horse = app.world_mut().spawn_empty().id();
        let mut mounted_body = Body::standing();
        mounted_body.send_onto(Vec3::new(400.0, 0.0, 400.0), None);
        let mounted = app
            .world_mut()
            .spawn((
                mounted_body,
                crate::riding::Seat::Riding {
                    horse,
                    speeds: [200.0, 400.0],
                    offset: Vec3::ZERO,
                },
                Kneels,
            ))
            .id();
        app.update();
        assert!(app.world().get::<Kneels>(mounted).is_none());
        assert!(app.world().get::<Picking>(mounted).is_none());
        assert!(app.world().get::<Body>(mounted).unwrap().ordered());

        // Unmounted hero: Kneels stops movement and spawns Picking.
        let mut foot_body = Body::standing();
        foot_body.send_onto(Vec3::new(400.0, 0.0, 400.0), None);
        let on_foot = app.world_mut().spawn((foot_body, Kneels)).id();
        app.update();
        assert!(app.world().get::<Kneels>(on_foot).is_none());
        assert!(app.world().get::<Picking>(on_foot).is_some());
        assert!(!app.world().get::<Body>(on_foot).unwrap().ordered());
    }

    #[test]
    fn collect_blocks_under_modals_and_cinema_and_rejects_control_a() {
        let run = |click: bool, keys_pressed: &[KeyCode], setup: fn(&mut World)| -> (bool, usize) {
            let mut app = App::new();
            let (btn_idx, btn_corner) = crate::bar::COLLECT_BUTTON;
            let images = crate::bar::UiImages::for_test_entries(&[(
                usize::try_from(btn_idx).unwrap(),
                [0, 0, 34, 34],
                [false; 2],
            )]);
            app.add_plugins(MinimalPlugins)
                .add_message::<crate::sfx::Play>()
                .insert_resource(images)
                .insert_resource(crate::controls::Controls::default())
                .insert_resource(UiScale(1.0))
                .insert_resource(Pointer(Some(btn_corner + Vec2::new(10.0, 10.0))))
                .add_systems(Update, send_collecting);
            let mut buttons = ButtonInput::<MouseButton>::default();
            if click {
                buttons.press(MouseButton::Left);
            }
            app.insert_resource(buttons);
            let mut keys = ButtonInput::<KeyCode>::default();
            for &code in keys_pressed {
                keys.press(code);
            }
            app.insert_resource(keys);
            app.world_mut().spawn(Window {
                resolution: (1024, 768).into(),
                ..Window::default()
            });
            let hero = app.world_mut().spawn(Body::standing()).id();
            setup(app.world_mut());
            app.update();
            let collecting = app.world().get::<Collects>(hero).is_some();
            let clicks = app
                .world_mut()
                .resource_mut::<Messages<crate::sfx::Play>>()
                .drain()
                .count();
            (collecting, clicks)
        };

        type Case = (&'static str, fn(&mut World));
        let cases: [Case; 5] = [
            ("portals", |w| {
                w.insert_resource(crate::portals::Menu(Some(
                    opensacred_rules::portals::Mode::Ancaria,
                )));
            }),
            ("purchase", |w| {
                w.insert_resource(crate::purchase::Asking {
                    ask: crate::purchase::Ask::Buy,
                    price: 10,
                });
            }),
            ("stables", |w| {
                w.insert_resource(crate::stables::Opened::for_test(
                    Entity::PLACEHOLDER,
                    Entity::PLACEHOLDER,
                ));
            }),
            ("exporting", |w| {
                w.insert_resource(State::new(crate::pause::Exporting::Shown));
            }),
            ("cinema", |w| {
                w.insert_resource(crate::cinema::Look::for_test_shown());
            }),
        ];

        for (name, setup) in cases {
            assert_eq!(run(true, &[], setup), (false, 0), "{name} blocks click");
            assert_eq!(
                run(false, &[KeyCode::KeyA], setup),
                (false, 0),
                "{name} blocks A"
            );
        }

        // Control+A must not trigger Collect, while plain A and unblocked click do.
        assert_eq!(
            run(false, &[KeyCode::ControlLeft, KeyCode::KeyA], |_| {}),
            (false, 0)
        );
        assert_eq!(run(false, &[KeyCode::KeyA], |_| {}), (true, 0));
        assert_eq!(run(true, &[], |_| {}), (true, 1));
    }

    #[test]
    fn mounted_collect_and_take_skip_on_foot_pickup_clip_with_pickup_animation_on() {
        let setup_app = |system: fn(&mut App)| {
            let mut app = App::new();
            app.add_plugins((
                MinimalPlugins,
                bevy::asset::AssetPlugin::default(),
                bevy::animation::AnimationPlugin,
            ))
            .insert_resource(Heights::row(&[0x40; 10]))
            .insert_resource(crate::settings::Settings::default())
            .init_resource::<Pack>()
            .init_resource::<fight::Experience>()
            .init_resource::<fight::Rules>()
            .init_resource::<hero::GameSpeed>()
            .add_message::<Taken>()
            .add_message::<sfx::Play>()
            .add_message::<TakenPlaced>()
            .add_message::<TakenToRun>()
            .add_message::<TakenForQuest>()
            .add_message::<TakenForCollect>()
            .add_message::<crate::remarks::Remark>()
            .add_message::<crate::drops::Jump>();
            let mut clip = AnimationClip::default();
            clip.set_duration(0.4);
            let clip_handle = app
                .world_mut()
                .resource_mut::<Assets<AnimationClip>>()
                .add(clip);
            let (graph, graph_node) = AnimationGraph::from_clip(clip_handle.clone());
            let graph_handle = app
                .world_mut()
                .resource_mut::<Assets<AnimationGraph>>()
                .add(graph);
            let player_ent = app
                .world_mut()
                .spawn((
                    AnimationPlayer::default(),
                    AnimationTransitions::new(),
                    AnimationGraphHandle(graph_handle),
                ))
                .id();
            let mut hero_clips = hero::Clips::played_by(player_ent);
            hero_clips.pickup = Some((graph_node, clip_handle));
            app.insert_resource(hero_clips);
            system(&mut app);
            (app, player_ent, graph_node)
        };

        let item_pos = crate::iso::ground(5.5, 0.5);

        // 1. Mounted Collect with `pickup_animation = true` skips `MOTION_PICKUP` (`0x4ECC71`)
        // and takes the gold immediately from horseback, returning to `Seeking`.
        let (mut app, player_ent, pickup_node) = setup_app(|app| {
            app.add_systems(Update, collect);
        });
        let horse = app.world_mut().spawn_empty().id();
        let item = app
            .world_mut()
            .spawn((
                Lying {
                    dropped: dropped(Kind::Gold, 5132, 30),
                    resting: true,
                    level: None,
                },
                GlobalTransform::from_translation(item_pos),
            ))
            .id();
        let hero = app
            .world_mut()
            .spawn((
                Transform::from_translation(item_pos),
                Body::standing(),
                Collects(Collecting::Walking(item)),
                crate::riding::Seat::Riding {
                    horse,
                    speeds: [200.0, 400.0],
                    offset: Vec3::ZERO,
                },
            ))
            .id();
        app.update();
        assert_eq!(app.world().resource::<Pack>().gold, 30);
        assert!(matches!(
            app.world().get::<Collects>(hero).map(|c| c.0),
            Some(Collecting::Seeking)
        ));
        assert!(app.world().get::<crate::riding::Seat>(hero).is_some());
        assert_eq!(
            app.world()
                .get::<AnimationTransitions>(player_ent)
                .unwrap()
                .get_main_animation(),
            None
        );

        // On foot with `pickup_animation = true`, Collect plays `MOTION_PICKUP` first.
        let (mut foot_app, foot_player, foot_pickup) = setup_app(|app| {
            app.add_systems(Update, collect);
        });
        let foot_item = foot_app
            .world_mut()
            .spawn((
                Lying {
                    dropped: dropped(Kind::Gold, 5132, 30),
                    resting: true,
                    level: None,
                },
                GlobalTransform::from_translation(item_pos),
            ))
            .id();
        let foot_hero = foot_app
            .world_mut()
            .spawn((
                Transform::from_translation(item_pos),
                Body::standing(),
                Collects(Collecting::Walking(foot_item)),
            ))
            .id();
        foot_app.update();
        assert_eq!(foot_app.world().resource::<Pack>().gold, 0);
        assert!(
            foot_app
                .world()
                .get::<Collects>(foot_hero)
                .is_some_and(Collects::picks_up)
        );
        assert_eq!(
            foot_app
                .world()
                .get::<AnimationTransitions>(foot_player)
                .unwrap()
                .get_main_animation(),
            Some(foot_pickup)
        );
        let _ = pickup_node;

        // 2. Mounted `take` with `pickup_animation = true` skips `MOTION_PICKUP` and takes
        // immediately from horseback without inserting `Picking`.
        let (mut take_app, take_player, _) = setup_app(|app| {
            app.add_systems(Update, take);
        });
        let take_horse = take_app.world_mut().spawn_empty().id();
        let take_item = take_app
            .world_mut()
            .spawn((
                Lying {
                    dropped: dropped(Kind::Gold, 5132, 45),
                    resting: true,
                    level: None,
                },
                GlobalTransform::from_translation(item_pos),
            ))
            .id();
        let take_hero = take_app
            .world_mut()
            .spawn((
                Transform::from_translation(item_pos),
                Body::standing(),
                Picks(take_item),
                crate::riding::Seat::Riding {
                    horse: take_horse,
                    speeds: [200.0, 400.0],
                    offset: Vec3::ZERO,
                },
            ))
            .id();
        take_app.update();
        assert_eq!(take_app.world().resource::<Pack>().gold, 45);
        assert!(take_app.world().get::<Picks>(take_hero).is_none());
        assert!(take_app.world().get::<Picking>(take_hero).is_none());
        assert_eq!(
            take_app
                .world()
                .get::<AnimationTransitions>(take_player)
                .unwrap()
                .get_main_animation(),
            None
        );

        // On foot with `pickup_animation = true`, `take` plays `MOTION_PICKUP` and inserts
        // `Picking`.
        let (mut foot_take_app, foot_take_player, foot_take_pickup) = setup_app(|app| {
            app.add_systems(Update, take);
        });
        let foot_take_item = foot_take_app
            .world_mut()
            .spawn((
                Lying {
                    dropped: dropped(Kind::Gold, 5132, 45),
                    resting: true,
                    level: None,
                },
                GlobalTransform::from_translation(item_pos),
            ))
            .id();
        let foot_take_hero = foot_take_app
            .world_mut()
            .spawn((
                Transform::from_translation(item_pos),
                Body::standing(),
                Picks(foot_take_item),
            ))
            .id();
        foot_take_app.update();
        assert_eq!(foot_take_app.world().resource::<Pack>().gold, 0);
        assert!(
            foot_take_app
                .world()
                .get::<Picking>(foot_take_hero)
                .is_some()
        );
        assert_eq!(
            foot_take_app
                .world()
                .get::<AnimationTransitions>(foot_take_player)
                .unwrap()
                .get_main_animation(),
            Some(foot_take_pickup)
        );
    }
}
