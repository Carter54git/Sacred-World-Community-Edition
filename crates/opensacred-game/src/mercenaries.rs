//! The followers' entries of the portraits' column take a weapon or a shield from the cursor and
//! give back what the hero gave them ([`Given`]; `cUI_Mercenary`, `0x6D6C70`, `0x6D6760`; #1771;
//! docs/re/ai.md, "A hireling's hands", "A hireling's own items"). A press with the cursor empty
//! takes off the right hand's item, else the left's ([`HandsOf::emptied`]); an item held that the follower
//! takes (`0x6D6B90`) and may use (`0x54ABE0`) goes into a hand by
//! `opensacred_rules::equipment::handed`, its hands made anew (`npcs::Rearms`). A given item comes
//! off onto the cursor, its own onto nothing ([`Own`]), back on once both hands are empty and as
//! it is let go ([`let_go`]); a letting go and a death throw the given ones down
//! ([`dismiss_dead`]). An item that it may use makes it remark how it compares with its hands'
//! (`remarks::Remark::Equipment`, #1733). A potion held it drinks, the potion gone from the
//! cursor whatever it does ([`gives_potion`], #2904).

use bevy::prelude::*;
use opensacred_rules::drops::Dropped;
use opensacred_rules::equipment::{self, Hands, LEFT_HAND, RIGHT_HAND};
use opensacred_rules::fight::ItemValues;
use opensacred_rules::potions;
use opensacred_rules::spawning::Rng;

use crate::ai::Mind;
use crate::bar::{self, Entries};
use crate::drops::Tables;
use crate::fight::{Health, Rules};
use crate::followers::Follower;
use crate::game::AppState;
use crate::hud::Pointer;
use crate::npcs::{Arms, Dies, Npcs, Rearms, RisesAgain, ScriptName};
use crate::pickup::Pack;
use crate::remarks::Remark;

/// The items that the hero gave a follower, by its hands' slots (12 the left, 13 the right), so
/// that one taken back is the item given, its own values, sockets and name.
#[derive(Component, Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Given([Option<Dropped>; 2]);

impl Given {
    /// The item given into the hand of the slot `slot`, taken out of the list.
    fn take(&mut self, slot: u8) -> Option<Dropped> {
        self.0
            .get_mut(usize::from(slot.checked_sub(LEFT_HAND)?))?
            .take()
    }

    /// Keeps `dropped` as the item given into the hand of the slot `slot`.
    fn put(&mut self, slot: u8, dropped: Dropped) {
        if let Some(hand) = slot
            .checked_sub(LEFT_HAND)
            .and_then(|hand| self.0.get_mut(usize::from(hand)))
        {
            *hand = Some(dropped);
        }
    }

    /// The item given into the hand of the slot `slot`.
    fn get(&self, slot: u8) -> Option<&Dropped> {
        self.0
            .get(usize::from(slot.checked_sub(LEFT_HAND)?))?
            .as_ref()
    }
}

/// A follower's own items of its hands, those it wore as it was hired, that came off it, by the
/// hands' slots they came off (12 the left, 13 the right), each its type, its values and the
/// slot of the hand it goes back into (`opensacred_rules::equipment::first_hand`): held by their
/// records alone until a put-back puts them on again (its own list `+0x39C`'s records of the kind
/// 100, `0x54B200`; the items' `+0xB0` bit 8; `0x5563D0`).
#[derive(Component, Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Own([Option<(u32, Option<ItemValues>, u8)>; 2]);

impl Own {
    /// Keeps `item`, come off the hand of the slot `slot`, aside.
    fn put(&mut self, slot: u8, item: (u32, Option<ItemValues>, u8)) {
        if let Some(hand) = slot
            .checked_sub(LEFT_HAND)
            .and_then(|hand| self.0.get_mut(usize::from(hand)))
        {
            *hand = Some(item);
        }
    }

    /// Its own items that came off, each with the slot of the hand it goes into, out of the
    /// list: what a put-back puts on again by `sdk_EQUIP`, in the order the hire listed them, the
    /// left hand's first (`0x5563D0` at `0x556791`). Of two for one hand the later takes the
    /// earlier off onto nothing (`0x556A30(slot, 0)` at `0x55605B`), which no put-back puts on
    /// for good, so that it goes.
    fn back(&mut self) -> Vec<(u32, u8, Option<ItemValues>)> {
        let mut back: Vec<(u32, u8, Option<ItemValues>)> = Vec::new();
        for (item, values, into) in self.0.iter_mut().filter_map(Option::take) {
            back.retain(|&(_, slot, _)| slot != into);
            back.push((item, into, values));
        }
        back
    }
}

/// What a hand's slot holds: the item's type and its values, if any.
type Held = Option<(u32, Option<ItemValues>)>;

/// A follower's hands: what each hand's slot holds, and the hand that an item of a type goes
/// back into ([`Own`]).
struct HandsOf<H: Fn(u8) -> Held, F: Fn(u32) -> Option<u8>> {
    held: H,
    first_hand: F,
}

impl<H: Fn(u8) -> Held, F: Fn(u32) -> Option<u8>> HandsOf<H, F> {
    /// Takes the item off the hand of the slot `slot` (`0x556A30(slot, 1)`): the item given into
    /// it for the cursor, else its own put aside into `own`, as its take-off answers nothing for
    /// an item of `+0xB0` bit 8 (`0x556E91`).
    fn take_off(&self, slot: u8, given: &mut Given, own: &mut Own) -> Option<Dropped> {
        let (item, values) = (self.held)(slot)?;
        let dropped = given.take(slot);
        if dropped.is_none() {
            own.put(
                slot,
                (item, values, (self.first_hand)(item).unwrap_or(slot)),
            );
        }
        dropped
    }

    /// What a press with the cursor empty takes off (`0x6D6760`): the right hand's item, then the
    /// left's where the right held its own or none (`0x556A30(13)`, then `(12)`), each by
    /// [`Self::take_off`]. The slots emptied, and the given item for the cursor, if one came off.
    fn emptied(&self, given: &mut Given, own: &mut Own) -> (Vec<u8>, Option<Dropped>) {
        let mut off = Vec::new();
        for slot in [RIGHT_HAND, LEFT_HAND] {
            if (self.held)(slot).is_none() {
                continue;
            }
            off.push(slot);
            if let Some(dropped) = self.take_off(slot, given, own) {
                return (off, Some(dropped));
            }
        }
        (off, None)
    }

    /// The own items that the follower's update puts back on after the slots `off` came off,
    /// out of `own` (`0x53954F`–`0x539597`): where both its hands are then empty, all those off
    /// ([`Own::back`]), else none.
    fn put_back(&self, off: &[u8], own: &mut Own) -> Vec<(u32, u8, Option<ItemValues>)> {
        let both = [LEFT_HAND, RIGHT_HAND]
            .into_iter()
            .all(|slot| (self.held)(slot).is_none() || off.contains(&slot));
        if both { own.back() } else { Vec::new() }
    }

    /// Whether the hands hold after a press what they held before it: the items `back` put on
    /// again are those of the slots `off`, each in its hand.
    fn unchanged(&self, off: &[u8], back: &[(u32, u8, Option<ItemValues>)]) -> bool {
        off.len() == back.len()
            && back.iter().all(|&(item, slot, _)| {
                off.contains(&slot) && (self.held)(slot).is_some_and(|(held, _)| held == item)
            })
    }
}

/// Throws down from `follower`'s place each item given into its hands, out of its [`Given`], as a
/// put-back's first step does (`0x5563D0`, [`crate::drops::throw_given`]): the slots of the hands
/// they were in.
fn throw_given(world: &mut World, follower: Entity) -> Vec<u8> {
    let Some(mut given) = world.get_mut::<Given>(follower) else {
        return Vec::new();
    };
    let thrown: Vec<(u8, Dropped)> = [LEFT_HAND, RIGHT_HAND]
        .into_iter()
        .filter_map(|slot| Some((slot, given.take(slot)?)))
        .collect();
    let at = world
        .get::<GlobalTransform>(follower)
        .map(GlobalTransform::translation);
    let floor = world
        .get::<crate::crowd::InTheWay>(follower)
        .and_then(|way| way.level);
    // Without the drops' tables (the tests' worlds), the items leave the list unlaid.
    if let Some(at) = at.filter(|_| world.contains_resource::<Tables>()) {
        for (_, dropped) in &thrown {
            info!("mercenaries: {follower} throws {} down", dropped.item);
            if let Err(error) = world
                .run_system_cached_with(crate::drops::throw_given, (dropped.clone(), (at, floor)))
            {
                warn!(
                    "mercenaries: {follower}'s {} is not thrown: {error}",
                    dropped.item
                );
            }
        }
    }
    thrown.into_iter().map(|(slot, _)| slot).collect()
}

/// Puts back the items of `follower` as it is let go (`sdk_PARTY_REMOVE` at `0x551389`,
/// `0x5563D0`): each item given into its hands thrown down from its place, and its own items that
/// came off put on again into the hands they came off.
pub(crate) fn let_go(world: &mut World, follower: Entity) {
    let away = throw_given(world, follower);
    let back = world
        .get_mut::<Own>(follower)
        .map(|mut own| own.back())
        .unwrap_or_default();
    if !away.is_empty() || !back.is_empty() {
        world
            .entity_mut(follower)
            .insert(Rearms::handing(&away, &back));
    }
}

/// Each follower that dies: its own items that came off lost, as its dying state's first run
/// drops their records (`0x53E7C0` at `0x53EAD6`–`0x53EBFE`); and but for one that the scripts
/// keep to rise, its dismissal (`0x54D380` at `0x54D471`, from the death's step `0x53FB40`), each
/// item given into its hands thrown down from its place and gone from its body
/// ([`crate::npcs::unwield`]). One kept to rise wears its own items on as its own
/// (docs/decisions/ai.md, "A risen follower's own items").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's query carries its filters"
)]
fn dismiss_dead(
    mut commands: Commands,
    fallen: Query<
        (Entity, Has<RisesAgain>),
        (Added<Dies>, With<Follower>, Or<(With<Given>, With<Own>)>),
    >,
) {
    for (follower, rises) in &fallen {
        commands.queue(move |world: &mut World| {
            if let Ok(mut creature) = world.get_entity_mut(follower) {
                creature.remove::<Own>();
            }
            if rises {
                return;
            }
            for slot in throw_given(world, follower) {
                crate::npcs::unwield(world, follower, slot);
            }
        });
    }
}

/// The key of a creature's name (`sdk_REFKEY`, `0x44A1C0`): the number of its `CreateNPC`'s name
/// of the prefix `res:` (docs/re/netscript.md), else its [`crate::npcs::Called`] key, else its
/// type.
fn name_key(name: Option<&ScriptName>, called: Option<&crate::npcs::Called>, creature: u32) -> u32 {
    name.and_then(|name| name.0.strip_prefix("res:")?.parse().ok())
        .or_else(|| called.map(|called| called.0))
        .unwrap_or(creature)
}

/// Gives the potion held on the cursor to `follower` to drink, as the belt's are drunk
/// (`belt::drunk`), the potion leaving the cursor used up whatever it does (`0x6D6C70`,
/// `0x54AA80` on the follower; docs/re/ai.md, "A hireling's hands"), except yellow combo-refill
/// potions which a follower ignores with no sound and no consumption
/// (docs/decisions/items.md, "Follower ignores yellow potion"). Returns whether the cursor held
/// a potion that was consumed.
fn gives_potion(
    commands: &mut Commands,
    (follower, health): (Entity, &mut Health),
    pack: &mut Pack,
    (healing, sounds, dice): (
        &potions::Potions,
        &mut MessageWriter<crate::sfx::Play>,
        &mut Rng,
    ),
) -> bool {
    let Some(item) = pack
        .held
        .as_ref()
        .map(|held| held.dropped.item)
        .filter(|&item| healing.drink(item).is_some())
    else {
        return false;
    };
    if matches!(healing.drink(item), Some(potions::Drink::Refills(_))) {
        return false;
    }
    crate::belt::drunk(
        commands,
        (follower, false),
        (health, None),
        (item, healing),
        (None, sounds, dice),
    );
    pack.held = None;
    crate::belt::used_up(sounds);
    true
}
/// A left click on a follower's entry of the column (`0x6D6C70`'s entries 1 to 4).
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn press(
    mut commands: Commands,
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    entries: Option<Res<Entries>>,
    mut pack: ResMut<Pack>,
    (npcs, tables, rules): (Option<Res<Npcs>>, Option<Res<Tables>>, Res<Rules>),
    mut followers: Query<
        (
            (&Arms, &Mind, &mut Health, &crate::fight::Combat),
            (Option<&Given>, Option<&Own>),
            (Option<&ScriptName>, Option<&crate::npcs::Called>),
        ),
        With<Follower>,
    >,
    mut remarks: MessageWriter<Remark>,
    (healing, mut sounds, mut spent, mut dice): (
        Option<Res<crate::belt::Potions>>,
        MessageWriter<crate::sfx::Play>,
        MessageWriter<crate::pickup::Spent>,
        Local<Option<Rng>>,
    ),
    (modals, cinema): (crate::inventory::Modals, Option<Res<crate::cinema::Look>>),
) {
    if modals.blocks()
        || cinema.is_some_and(|cinema| cinema.shown())
        || !buttons.just_pressed(MouseButton::Left)
    {
        return;
    }
    let (Some(entries), Some(npcs), Some(tables)) = (entries, npcs, tables) else {
        return;
    };
    let Some(k) = bar::column_point(&pointer, &ui_scale, &windows)
        .and_then(|at| bar::entry_under(at, entries.0.len() + 1))
    else {
        return;
    };
    let Some(&follower) = k.checked_sub(1).and_then(|k| entries.0.get(k)) else {
        return;
    };
    let Ok(((arms, mind, mut health, combat), (given, own), (name, called))) =
        followers.get_mut(follower)
    else {
        return;
    };
    let healing = healing.map(|h| h.0).unwrap_or_default();
    let dice = dice.get_or_insert_with(|| crate::seed::dice(2904));
    let held = pack.held.as_ref().map(|held| held.dropped.item);
    if held.is_some_and(|item| matches!(healing.drink(item), Some(potions::Drink::Refills(_)))) {
        return;
    }
    if gives_potion(
        &mut commands,
        (follower, &mut health),
        &mut pack,
        (&healing, &mut sounds, dice),
    ) {
        spent.write_batch(held.map(crate::pickup::Spent));
        return;
    }
    let health = &*health;
    debug!(
        "mercenaries: {follower} of type {} pressed, the cursor holding {:?}",
        mind.creature,
        pack.held.as_ref().map(|held| held.dropped.item)
    );
    let mut given = given.cloned().unwrap_or_default();
    let mut own = own.cloned().unwrap_or_default();
    let onto_cursor = |dropped: Dropped, pack: &mut Pack| {
        info!("mercenaries: {follower} gives {} back", dropped.item);
        let size = tables.size(dropped.item);
        pack.hold(dropped, size);
    };
    let wielded = HandsOf {
        held: |slot| arms.in_hand(slot),
        first_hand: |item| npcs.first_hand(item),
    };
    let Some(held) = pack.held.as_ref() else {
        let (off, onto) = wielded.emptied(&mut given, &mut own);
        // Its update puts its own items back on in the same frame.
        let back = wielded.put_back(&off, &mut own);
        if off.is_empty() || (onto.is_none() && wielded.unchanged(&off, &back)) {
            return;
        }
        if let Some(dropped) = onto {
            onto_cursor(dropped, &mut pack);
        }
        commands
            .entity(follower)
            .insert((Rearms::handing(&off, &back), given, own));
        return;
    };
    let item = held.dropped.item;
    if !npcs.takes_through_portrait(arms, item) {
        debug!("mercenaries: {follower} takes no {item} through its portrait");
        return;
    }
    let asks = tables.asks(&held.dropped, &rules.0);
    // Its own attributes with its items' and its skills as its fight counts them (`0x54ABE0` on
    // the follower, #2411).
    let skills = arms.skills(health.level);
    let wearer = equipment::Wearer {
        creature: mind.creature,
        level: health.level,
        attributes: Some(combat.0.attributes),
        skills: Some(&skills),
    };
    if !equipment::may_use(&wearer, &asks) {
        info!(
            "mercenaries: {follower} of type {} at level {} may not use {item}",
            mind.creature, health.level
        );
        return;
    }
    // How it compares with the hands' old items, as the remark tells (`0x6D6660`).
    let worth = |slot: u8| {
        let old = given
            .get(slot)
            .map(|dropped| tables.values(dropped))
            .or_else(|| {
                arms.in_hand(slot).map(|(item, values)| {
                    tables.values(&tables.held_item(item, health.level, values))
                })
            });
        old.map_or(0, |values| equipment::hand_worth(&values))
    };
    let value = equipment::compared(
        equipment::hand_worth(&tables.values(&held.dropped)),
        worth(LEFT_HAND),
        worth(RIGHT_HAND),
    );
    remarks.write(Remark::Equipment {
        key: name_key(name, called, mind.creature),
        value,
    });
    let Some(grip) = npcs.grip(item) else {
        return;
    };
    let both = |slot: u8| {
        arms.in_hand(slot)
            .map(|(item, _)| npcs.grip(item).is_some_and(|grip| grip.both))
    };
    let hands = Hands {
        left: both(LEFT_HAND),
        right: both(RIGHT_HAND),
    };
    let Some(handing) = equipment::handed(grip, hands, arms.two_weapons(health.level)) else {
        info!("mercenaries: {follower}'s hands are full for {item}, which takes both");
        return;
    };
    let Some(held) = pack.held.take() else {
        return;
    };
    let values = tables.values(&held.dropped);
    if let Some(dropped) = handing
        .off
        .and_then(|off| wielded.take_off(off, &mut given, &mut own))
    {
        onto_cursor(dropped, &mut pack);
    }
    info!(
        "mercenaries: {follower} takes {item} into its hand {}, {:?} off",
        handing.into, handing.off
    );
    given.put(handing.into, held.dropped);
    let off: Vec<u8> = handing.off.into_iter().collect();
    commands.entity(follower).insert((
        Rearms::handing(&off, &[(item, handing.into, Some(values))]),
        given,
        own,
    ));
}

/// The followers' entries' clicks.
pub struct MercenariesPlugin;

impl Plugin for MercenariesPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<crate::pickup::Spent>()
            .add_systems(
                Update,
                press
                    .after(crate::frame::Step::Models)
                    .run_if(in_state(AppState::InGame))
                    .run_if(crate::cinema::free),
            )
            .add_systems(Update, dismiss_dead.run_if(in_state(AppState::InGame)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An item of the type `item` as the hero gives one.
    fn dropped(item: u32) -> Dropped {
        Dropped {
            kind: opensacred_rules::drops::Kind::Other,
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
        }
    }

    /// The shield 4000, the crossbow 1731, the swords 1711 and 1712 and the axe 1720.
    const SHIELD: u32 = 4000;
    const CROSSBOW: u32 = 1731;
    const SWORD: u32 = 1711;
    const SWORD_2: u32 = 1712;
    const AXE: u32 = 1720;

    /// Hands that hold `left` and `right`, the shield and the crossbow going back into the left
    /// and the rest into the right.
    fn hands(
        left: Option<u32>,
        right: Option<u32>,
    ) -> HandsOf<impl Fn(u8) -> Held, impl Fn(u32) -> Option<u8>> {
        HandsOf {
            held: move |slot| {
                match slot {
                    LEFT_HAND => left,
                    RIGHT_HAND => right,
                    _ => None,
                }
                .map(|item| (item, None))
            },
            first_hand: |item| {
                Some(if matches!(item, SHIELD | CROSSBOW) {
                    LEFT_HAND
                } else {
                    RIGHT_HAND
                })
            },
        }
    }

    /// A [`Given`] of `item` in the hand of `slot`.
    fn given(slot: u8, item: u32) -> Given {
        let mut given = Given::default();
        given.put(slot, dropped(item));
        given
    }

    #[test]
    fn a_press_with_the_cursor_empty_gives_back_a_given_item_and_never_an_own_one() {
        // docs/re/ai.md, "A hireling's hands", "A hireling's own items" (`0x6D6760`,
        // `0x53954F`).
        let mut own = Own::default();
        // Its own crossbow alone: off onto nothing and back on at once, as it was (seen).
        let bowman = hands(Some(CROSSBOW), None);
        let mut none = Given::default();
        let (off, onto) = bowman.emptied(&mut none, &mut own);
        assert_eq!((off.as_slice(), onto), (&[LEFT_HAND][..], None));
        let back = bowman.put_back(&off, &mut own);
        assert_eq!(back, [(CROSSBOW, LEFT_HAND, None)]);
        assert!(bowman.unchanged(&off, &back));
        assert_eq!(own, Own::default());
        // A sword given into its right hand beside its own shield: the sword onto the cursor,
        // the shield kept on.
        let guard = hands(Some(SHIELD), Some(SWORD));
        let mut sword = given(RIGHT_HAND, SWORD);
        let (off, onto) = guard.emptied(&mut sword, &mut own);
        assert_eq!(off, [RIGHT_HAND]);
        assert_eq!(onto.map(|dropped| dropped.item), Some(SWORD));
        assert!(guard.put_back(&off, &mut own).is_empty());
        assert_eq!((sword, &own), (Given::default(), &Own::default()));
        // Its own axe over a given shield: the axe off onto nothing, then the shield onto the
        // cursor, and the axe back on as both hands are empty.
        let fighter = hands(Some(SHIELD), Some(AXE));
        let mut shield = given(LEFT_HAND, SHIELD);
        let (off, onto) = fighter.emptied(&mut shield, &mut own);
        assert_eq!(off, [RIGHT_HAND, LEFT_HAND]);
        assert_eq!(onto.map(|dropped| dropped.item), Some(SHIELD));
        let back = fighter.put_back(&off, &mut own);
        assert_eq!(back, [(AXE, RIGHT_HAND, None)]);
        assert!(!fighter.unchanged(&off, &back));
        // Empty hands: nothing.
        let (off, onto) = hands(None, None).emptied(&mut Given::default(), &mut own);
        assert!(off.is_empty() && onto.is_none());
    }

    #[test]
    fn an_own_item_given_way_to_stays_off_until_both_hands_are_empty() {
        // docs/re/ai.md, "A hireling's own items" (`0x55633D`, `0x5563D0`).
        let mut given = Given::default();
        let mut own = Own::default();
        // A sword given to an archer: its own crossbow of both hands off its left onto nothing
        // (seen), while a given item comes off onto the cursor.
        let archer = hands(Some(CROSSBOW), None);
        assert_eq!(archer.take_off(LEFT_HAND, &mut given, &mut own), None);
        assert_eq!(archer.take_off(RIGHT_HAND, &mut given, &mut own), None);
        given.put(RIGHT_HAND, dropped(SWORD));
        let armed = hands(None, Some(SWORD));
        let mut again = given.clone();
        assert_eq!(
            armed
                .take_off(RIGHT_HAND, &mut again, &mut Own::default())
                .map(|dropped| dropped.item),
            Some(SWORD)
        );
        // The sword pressed off onto the cursor: both hands empty, the crossbow goes back on.
        let (off, onto) = armed.emptied(&mut given, &mut own);
        assert_eq!(onto.map(|dropped| dropped.item), Some(SWORD));
        assert_eq!(
            armed.put_back(&off, &mut own),
            [(CROSSBOW, LEFT_HAND, None)]
        );
        // Two own swords both go back into the right hand, the right one's last: the left's
        // goes (`0x55605B`).
        let twin = hands(Some(SWORD_2), Some(SWORD));
        let (off, onto) = twin.emptied(&mut Given::default(), &mut own);
        assert_eq!((off.len(), onto), (2, None));
        let back = twin.put_back(&off, &mut own);
        assert_eq!(back, [(SWORD, RIGHT_HAND, None)]);
        assert!(!twin.unchanged(&off, &back));
        assert_eq!(own, Own::default());
    }

    #[test]
    fn a_follower_let_go_throws_its_given_items_down_and_puts_its_own_back_on() {
        // docs/re/ai.md, "A hireling's own items" (`0x551389`, `0x5563D0`).
        let mut world = World::new();
        let mut own = Own::default();
        own.put(LEFT_HAND, (CROSSBOW, None, LEFT_HAND));
        let follower = world
            .spawn((given(RIGHT_HAND, SWORD), own, GlobalTransform::default()))
            .id();
        let_go(&mut world, follower);
        assert_eq!(world.get::<Given>(follower), Some(&Given::default()));
        assert_eq!(world.get::<Own>(follower), Some(&Own::default()));
        assert_eq!(
            world.get::<Rearms>(follower),
            Some(&Rearms::handing(
                &[RIGHT_HAND],
                &[(CROSSBOW, LEFT_HAND, None)]
            ))
        );
        // One given nothing and with nothing off keeps its hands.
        let plain = world.spawn(GlobalTransform::default()).id();
        let_go(&mut world, plain);
        assert!(world.get::<Rearms>(plain).is_none());
    }

    #[test]
    fn a_dead_follower_throws_its_given_items_down_and_loses_its_own_off() {
        // docs/re/ai.md, "A hireling's own items", "Its death" (`0x53E7C0`, `0x54D380`).
        let mut app = App::new();
        app.add_systems(Update, dismiss_dead);
        let hero = app.world_mut().spawn_empty().id();
        let mut own = Own::default();
        own.put(RIGHT_HAND, (SWORD, None, RIGHT_HAND));
        let shield = given(LEFT_HAND, SHIELD);
        let at = GlobalTransform::default();
        let parts = (Follower::of(hero), shield.clone(), own, at);
        let dead = app.world_mut().spawn((parts.clone(), Dies::default())).id();
        let rises = app
            .world_mut()
            .spawn((parts.clone(), Dies::default(), RisesAgain))
            .id();
        let living = app.world_mut().spawn(parts).id();
        app.update();
        let world = app.world();
        assert_eq!(world.get::<Given>(dead), Some(&Given::default()));
        assert!(world.get::<Own>(dead).is_none());
        // One that the scripts keep to rise keeps the items given it, and loses its own off.
        assert_eq!(world.get::<Given>(rises), Some(&shield));
        assert!(world.get::<Own>(rises).is_none());
        assert_eq!(world.get::<Given>(living), Some(&shield));
        assert!(world.get::<Own>(living).is_some());
    }

    #[test]
    fn a_creatures_name_key_is_its_res_number_else_its_called_else_its_type() {
        let named = ScriptName("res:17095".to_owned());
        let called = crate::npcs::Called(17190);
        assert_eq!(name_key(Some(&named), Some(&called), 322), 17095);
        let scripted = ScriptName("merc_1".to_owned());
        assert_eq!(name_key(Some(&scripted), Some(&called), 322), 17190);
        assert_eq!(name_key(Some(&scripted), None, 322), 322);
        assert_eq!(name_key(None, Some(&called), 77), 17190);
        assert_eq!(name_key(None, None, 77), 77);
    }

    #[test]
    fn a_potion_pressed_on_a_follower_leaves_the_cursor_whatever_it_does() {
        // docs/re/ai.md, "A hireling's hands" (`0x6D6C70`, `0x54AA80`).
        use bevy::ecs::system::RunSystemOnce;

        let mut world = World::new();
        world.init_resource::<Messages<crate::sfx::Play>>();
        world.init_resource::<Messages<crate::knockouts::KnockOut>>();
        world.init_resource::<Pack>();
        let follower = world.spawn_empty().id();
        // The small healing potion and the drivers' combo cocktail, which no follower drinks
        // to any end (`belt::drunk`), and a sword.
        let (heals, cocktail, sword) = (5171, 5172, 1711);
        let mut press = |item: u32, current: u32| {
            world.resource_mut::<Pack>().held = Some(crate::pickup::Held {
                key: 0,
                dropped: Dropped {
                    kind: opensacred_rules::drops::Kind::Other,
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
                },
                size: (1, 1),
            });
            world
                .run_system_once(
                    move |mut commands: Commands,
                          mut pack: ResMut<Pack>,
                          mut sounds: MessageWriter<crate::sfx::Play>| {
                        let mut health = Health {
                            current,
                            most: 48,
                            level: 1,
                        };
                        let healing = potions::Potions::new([30, 60, 100], 1);
                        let given = gives_potion(
                            &mut commands,
                            (follower, &mut health),
                            &mut pack,
                            (&healing, &mut sounds, &mut Rng::of(1, 2, 3)),
                        );
                        (given, health.current, pack.held.is_none())
                    },
                )
                .unwrap()
        };
        // Wounded, it heals; whole, the healing potion is spent all the same.
        assert_eq!(press(heals, 10), (true, 24, true));
        assert_eq!(press(heals, 48), (true, 48, true));
        // Not a potion: it stays on the cursor for the hands.
        assert_eq!(press(sword, 10), (false, 10, false));
        // Knock-out potions 6081 and 6094 (no belt slot) are also accepted and fire KnockOut.
        assert_eq!(press(6081, 48), (true, 48, true));
        assert_eq!(press(6094, 48), (true, 48, true));
        let knockouts: Vec<_> = world
            .resource_mut::<Messages<crate::knockouts::KnockOut>>()
            .drain()
            .collect();
        assert_eq!(knockouts.len(), 2);
        assert!(knockouts.iter().all(|ko| ko.creature == Some(follower)));
        // Yellow combo-refill potions are refused with no sound and stay on the cursor
        // (docs/decisions/items.md, "Follower ignores yellow potion").
        world.resource_mut::<Messages<crate::sfx::Play>>().clear();
        for yellow in [5141, 5146, cocktail] {
            world.resource_mut::<Pack>().held = Some(crate::pickup::Held {
                key: 0,
                dropped: Dropped {
                    kind: opensacred_rules::drops::Kind::Other,
                    item: yellow,
                    level: 0,
                    key: 16,
                    quality: 0,
                    amount: 1,
                    values: None,
                    named: None,
                    socketed: Vec::new(),
                    name_key: 0,
                    script: None,
                },
                size: (1, 1),
            });
            let result = world
                .run_system_once(
                    move |mut commands: Commands,
                          mut pack: ResMut<Pack>,
                          mut sounds: MessageWriter<crate::sfx::Play>| {
                        let mut health = Health {
                            current: 10,
                            most: 48,
                            level: 1,
                        };
                        let healing = potions::Potions::new([30, 60, 100], 1);
                        let given = gives_potion(
                            &mut commands,
                            (follower, &mut health),
                            &mut pack,
                            (&healing, &mut sounds, &mut Rng::of(1, 2, 3)),
                        );
                        (given, health.current, pack.held.is_none())
                    },
                )
                .unwrap();
            assert_eq!(result, (false, 10, false));
        }
        assert_eq!(world.resource::<Messages<crate::sfx::Play>>().len(), 0);
    }

    #[test]
    fn covering_modals_and_cinema_block_mercenaries_press() {
        use bevy::ecs::system::RunSystemOnce;

        let run = |setup: fn(&mut World)| -> u32 {
            let mut world = World::new();
            world.init_resource::<Messages<Remark>>();
            world.init_resource::<Messages<crate::sfx::Play>>();
            world.init_resource::<Messages<crate::pickup::Spent>>();
            world.insert_resource(Rules::default());
            world.insert_resource(Npcs::bare(&[]));
            world.insert_resource(Tables::of_items(&[(5171, 9, 0)]));
            world.insert_resource(crate::belt::Potions(potions::Potions::new(
                [30, 60, 100],
                1,
            )));
            let mut pack = Pack::default();
            assert!(pack.hold(dropped(5171), (1, 1)));
            world.insert_resource(pack);
            let follower = world
                .spawn((
                    Follower::of(Entity::PLACEHOLDER),
                    Arms::for_test(opensacred_rules::fight::Base::default(), &[], &[]),
                    Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 140.0], (76, 1)),
                    Health {
                        current: 10,
                        most: 100,
                        level: 1,
                    },
                    crate::fight::Combat(opensacred_rules::fight::combat(
                        &opensacred_rules::fight::Base::default(),
                        1,
                        Default::default(),
                        &[],
                        &opensacred_rules::fight::Rules::default(),
                    )),
                ))
                .id();
            world.insert_resource(Entries(vec![follower]));
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Left);
            world.insert_resource(buttons);
            world.spawn(Window {
                resolution: (1024, 768).into(),
                ..Window::default()
            });
            world.insert_resource(UiScale(1.0));
            // Entry 1 (first follower) sits in the portraits column below entry 0.
            world.insert_resource(Pointer(Some(
                bar::PORTRAIT_AT + Vec2::new(32.0, bar::ENTRY_STEP + 32.0),
            )));
            setup(&mut world);
            world.run_system_once(press).unwrap();
            world.get::<Health>(follower).unwrap().current
        };

        type Case = (&'static str, fn(&mut World));
        let cases: [Case; 9] = [
            ("paused", |w| {
                w.insert_resource(State::new(crate::pause::Play::Paused));
            }),
            ("esc_menu", |w| {
                w.spawn(crate::esc_menu::Window);
            }),
            ("busy", |w| {
                w.insert_resource(crate::pause::Busy(true));
            }),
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
            ("halt", |w| {
                w.insert_resource(crate::pause::Halt::for_test_held());
            }),
            ("cinema", |w| {
                w.insert_resource(crate::cinema::Look::for_test_shown());
            }),
        ];
        for (name, setup) in cases {
            assert_eq!(run(setup), 10, "{name} must block mercenaries::press");
        }
        assert!(run(|_| {}) > 10, "unblocked click heals follower");
    }
}
