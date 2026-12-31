//! The potions' belt (#1311; docs/re/inventory.md, §7, docs/re/interface.md, "The bar"): its
//! five slots lit in their kinds' colours while the backpack's grid holds a potion of the kind
//! (`0x5DA8C0`), else the empty flask. The left button on a slot drinks its potion, Space the
//! healing one of the kind 1 (whose key the original's tooltip names), and the right button on a
//! potion of the grid, the cursor empty, drinks that one (`0x6C0150`, the hero's event `0x10`).
//! With Shift, Space drinks the yellow potion of the kind 5; the right button on a slot of the
//! kinds 1, 2 or 4 gives its potion to the hero's follower of the lowest most health among those
//! below 99 % of their health (`0x612FA0`, #1313), as Shift with the right button on a potion of
//! the grid gives that one (`0x6C0150`, #1272).
//! The keys Q, W, E and R drink the purple, blue, green and yellow potions, and B gives the healing
//! one to that follower (`cEngine_receiveEvent`, `0x618090`, #1536): on their characters, which
//! repeat while a key is held, where Space drinks once a press (its latch `+0x1C8`, which the
//! key's release clears). The open console holds them back with the clicks (#1554).
//! A drink (`0x54AA80`, `cPotion3D`'s `0x5CAA60`) plays one of the three drinking sounds, and by
//! its kind (`opensacred_rules::potions::Drink`, #1353): a healing potion, where the drinker's
//! health is below its most, gives back its share of the most health; a purple or a blue one gives
//! the drinker its effect 33, one alone of its whole value; a green one cures its effects 30; a
//! yellow one sets every combo's regeneration to its cocktail's factor of the combo's time
//! (#1531); 6081 and 6094 give the butterflies' effect 31 (`knockouts`, #3023). Each is then used
//! up, with the sound of an item used up (`0x5D8000`); a healing potion at full health is not. A
//! healing potion that heals a rider heals the horse under it by the same share (`0x5CAC1E`,
//! #3097).
//!
//! The slots' sparkles are `sparkles`' (#1272), their tooltips `bar_tips`' (#1684).

use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;
use opensacred_rules::potions::{self, Drink, choose, healed, missing};
use opensacred_rules::spawning::Rng;

use crate::backpack::{cell_under, on_grid};
use crate::bar::{self, EMPTY_FLASK, UiImages};
use crate::controls::{Action, Keys};
use crate::effects::Effects;
use crate::fight::Health;
use crate::followers::Follower;
use crate::game::{AppState, Data, Difficulty};
use crate::hero::Body;
use crate::hud::Pointer;
use crate::inventory::{Shown, screen_point};
use crate::pickup::Pack;
use crate::sfx;

/// The belt's lit flasks by their kinds 1 to 5: red, purple, blue, green and yellow
/// (`GUI_main_05`).
const FILLED: [u32; 5] = [176, 179, 177, 178, 180];

/// The drinking sounds, `DRINK_POTION01` to `03`, one at random (`0x5CAA60`), and the sound of an
/// item used up, `UI_INV_USEITEM01` (`0x5D8000`).
const DRINKS: [u32; 3] = [7003, 7001, 7008];
const USED_UP: u32 = 7006;

/// A flask of the belt: its kind, 1 to 5, and the image it shows.
#[derive(Component, Debug)]
pub struct Flask {
    kind: u8,
    shown: u32,
}

impl Flask {
    pub fn new(kind: u8) -> Self {
        Self {
            kind,
            shown: EMPTY_FLASK,
        }
    }
}

/// What the potions do on the game's difficulty.
#[derive(Resource, Debug, Default)]
pub(crate) struct Potions(pub(crate) potions::Potions);

/// Takes the potions' values of the balance on the game's difficulty.
fn begin(mut commands: Commands, data: Option<Res<Data>>, difficulty: Option<Res<Difficulty>>) {
    let balance = data.as_ref().and_then(|data| data.0.tables.balance().ok());
    let difficulty = difficulty.map(|d| d.0).unwrap_or_default();
    commands.insert_resource(Potions(potions::Potions::at(balance, difficulty)));
}

/// Lights each flask while the grid holds a potion of its kind.
fn light(
    pack: Res<Pack>,
    healing: Option<Res<Potions>>,
    (images, assets): (Res<UiImages>, Res<AssetServer>),
    mut flasks: Query<(&mut Flask, &mut ImageNode)>,
) {
    let healing = healing.map(|h| h.0).unwrap_or_default();
    let potions = pack.potions();
    for (mut flask, mut image) in &mut flasks {
        if !pack.is_changed() && !flask.is_added() {
            continue;
        }
        let lit = choose(potions.iter().copied(), flask.kind, None, &healing).is_some();
        let index = match (lit, usize::from(flask.kind).checked_sub(1)) {
            (true, Some(kind)) => FILLED.get(kind).copied().unwrap_or(EMPTY_FLASK),
            _ => EMPTY_FLASK,
        };
        if index != flask.shown {
            *image = bar::piece(&images, &assets, index, Vec2::ZERO, Vec2::ZERO).0;
            flask.shown = index;
        }
    }
}

/// The followers whose health over their most is below this share are given the belt's potions
/// (`0x612FA0`).
const HURT: f64 = 0.99;

/// The potions' keys by their characters, without Control: the kind each drinks, and whether
/// it gives it to a follower (`0x618090`).
const LETTERS: [(Action, u8, bool); 5] = [
    (Action::PurplePotion, 2, false),
    (Action::BluePotion, 3, false),
    (Action::GreenPotion, 4, false),
    (Action::YellowPotion, 5, false),
    (Action::FollowerPotion, 1, true),
];

/// The left button on a slot of the belt, Space (with Shift the yellow potion), Q, W, E or R, or
/// the right button on a potion of the grid: the hero drinks the potion (`0x612FA0`, `0x54AA80`).
/// The right button on a slot of the kinds 1, 2 or 4, or B for the kind 1: its potion, chosen as
/// for the hero, goes to the hero's follower of the lowest most health among those below 99 % of
/// their health, who drinks it. What the drink does goes by the potion's kind; the belt is always
/// shown (docs/decisions/interface.md, "Potions' belt always shown").
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system's parameters are its inputs, its queries with their filters"
)]
fn drink(
    mut commands: Commands,
    (keys, mut letters, console): (
        Keys,
        MessageReader<KeyboardInput>,
        Option<Res<crate::console::Console>>,
    ),
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (shown, page, modals): (
        Res<Shown>,
        Res<crate::inventory::Page>,
        crate::inventory::Modals,
    ),
    mut pack: ResMut<Pack>,
    (healing, mut combos): (
        Option<Res<Potions>>,
        Option<ResMut<crate::combos::HeroCombos>>,
    ),
    mut heroes: Query<
        (Entity, &mut Health, Option<&crate::riding::Seat>),
        (With<Body>, Without<crate::npcs::Dies>),
    >,
    mut followers: Query<
        (Entity, &Follower, &mut Health),
        (
            Without<Body>,
            Without<crate::riding::Horse>,
            Without<crate::npcs::Dies>,
        ),
    >,
    mut horses: Query<&mut Health, (With<crate::riding::Horse>, Without<Body>)>,
    (mut sounds, mut spent): (
        MessageWriter<sfx::Play>,
        MessageWriter<crate::pickup::Spent>,
    ),
    (mut dice, mut was_blocked): (Local<Option<Rng>>, Local<bool>),
) {
    // A character's press or its repeat, the first of the frame's (`0x618090`).
    let held = keys.modifiers();
    let lettered = letters
        .read()
        .filter(|key| key.state == ButtonState::Pressed && !held.control)
        .filter_map(|key| {
            LETTERS
                .iter()
                .find(|&&(action, ..)| keys.controls().is(action, key, held))
        })
        .map(|&(_, kind, given)| (kind, given))
        .reduce(|first, _| first);
    let blocked = modals.blocks() || console.is_some_and(|console| console.is_open());
    let resuming = std::mem::replace(&mut *was_blocked, blocked);
    // Covering modals, pauses, the open console, and the frame a pause or modal ends take the
    // keys and the clicks (#1554): `PreUpdate` input on the closing frame still arrived while
    // paused or inside the modal.
    if blocked || resuming {
        return;
    }
    let Ok((hero, health, seat)) = heroes.single_mut() else {
        return;
    };
    if health.current == 0 {
        return;
    }
    let healing = healing.map(|h| h.0).unwrap_or_default();
    let wound = Some(missing(health.current, health.most));
    let slot = || screen_point(&pointer, &ui_scale, &windows).and_then(bar::belt_slot);
    // The belt's key, Space, drinks the kind 6: the healing potion, with Shift the yellow
    // (`0x612FA0` reads Shift itself).
    let (kind, given) = if keys.just_pressed(Action::BeltPotion) {
        (Some(if held.shift { 5 } else { 1 }), false)
    } else if let Some((kind, given)) = lettered {
        (Some(kind), given)
    } else if buttons.just_pressed(MouseButton::Left) {
        (slot(), false)
    } else if buttons.just_pressed(MouseButton::Right) {
        (slot().filter(|kind| matches!(kind, 1 | 2 | 4)), true)
    } else {
        (None, false)
    };
    let (chosen, given) = match kind {
        Some(kind) => (
            choose(pack.potions(), kind, wound, &healing).and_then(|key| {
                pack.items
                    .iter()
                    .find(|(k, _)| *k == key)
                    .map(|(k, dropped)| (*k, dropped.item))
            }),
            given,
        ),
        // The right button on a potion of the grid, the cursor empty; with Shift, to the weakest
        // follower (`0x6C0150`). Accepts any drinkable category-9 potion (`0x5CAA60`, `0x5CB8A4`),
        // including 6081 and 6094 which have no belt slot.
        None if shown.0 && pack.held.is_none() && buttons.just_pressed(MouseButton::Right) => {
            let found = on_grid(&pointer, &ui_scale, &windows, &page)
                .and_then(cell_under)
                .and_then(|cell| pack.grid.at(cell))
                .and_then(|placed| {
                    pack.items
                        .iter()
                        .find(|(k, _)| *k == placed.key)
                        .map(|(k, dropped)| (*k, dropped.item))
                })
                .filter(|&(_, item)| healing.drink(item).is_some());
            (found, keys.pressed(Action::SendItem))
        }
        None => (None, false),
    };
    let Some((key, item)) = chosen else {
        return;
    };
    let follower = if given {
        let hers = followers
            .iter()
            .filter(|(_, of, _)| of.master == hero)
            .map(|(entity, _, health)| (entity, health.current, health.most));
        let Some(follower) = weakest(hers) else {
            return;
        };
        Some(follower)
    } else {
        None
    };
    let mut drinker = match follower.and_then(|f| followers.get_mut(f).ok()) {
        Some((_, _, health)) => health,
        None => health,
    };
    let drinking = (follower.unwrap_or(hero), follower.is_none());
    // The hero's horse under it, healed with it.
    let ridden_horse = seat
        .and_then(crate::riding::Seat::ridden)
        .filter(|_| follower.is_none());
    let mut horse = ridden_horse.and_then(|horse| horses.get_mut(horse).ok());
    let dice = dice.get_or_insert_with(|| crate::seed::dice(1311));
    if drunk(
        &mut commands,
        drinking,
        (&mut drinker, horse.as_deref_mut()),
        (item, &healing),
        (combos.as_deref_mut(), &mut sounds, dice),
    ) {
        if let Some(horse_entity) = ridden_horse
            && matches!(healing.drink(item), Some(Drink::Heals(_)))
        {
            commands.trigger(crate::blood_stains::Wash(horse_entity));
        }
        pack.use_up(key);
        spent.write(crate::pickup::Spent(item));
        play(&mut sounds, USED_UP);
    }
}

/// Plays the sound `id` in the middle (`at: None`).
fn play(sounds: &mut MessageWriter<sfx::Play>, id: u32) {
    sounds.write(sfx::Play {
        sound: sfx::Of::Id(id),
        at: None,
        rate: (0.5, sfx::Roll::None),
    });
}

/// `drinker`, the hero or a creature (`hero`), of the health `health`, drinks the potion `item`
/// (`0x54AA80`, the potion's event `0x10`): a drink's sound by a roll of three, and what the drink
/// does by the potion's kind (#1353), the combos refilled for the hero alone; whether it did
/// anything, so that the potion is used up, a heal of one at its whole health doing nothing. A
/// follower ignores yellow combo-refill potions without sound or consumption
/// (docs/decisions/items.md, "Follower ignores yellow potion"). A heal heals the horse of the
/// health `horse` under a rider by the same share where it lives and is hurt (`0x5CAC1E`, #3097),
/// and none where the rider is whole.
pub(crate) fn drunk(
    commands: &mut Commands,
    (drinker, hero): (Entity, bool),
    (health, horse): (&mut Health, Option<&mut Health>),
    (item, healing): (u32, &potions::Potions),
    (combos, sounds, dice): (
        Option<&mut crate::combos::HeroCombos>,
        &mut MessageWriter<sfx::Play>,
        &mut Rng,
    ),
) -> bool {
    if !hero && matches!(healing.drink(item), Some(Drink::Refills(_))) {
        debug!("belt: {drinker} ignores yellow potion {item}");
        return false;
    }
    let roll = usize::try_from(dice.below(3)).unwrap_or(0);
    play(sounds, DRINKS.get(roll).copied().unwrap_or(DRINKS[0]));
    let who = if hero {
        "the hero".to_owned()
    } else {
        format!("{drinker}")
    };
    match healing.drink(item) {
        Some(Drink::Heals(share)) if health.current < health.most => {
            health.current = healed(health.current, health.most, share);
            if let Some(horse) = horse.filter(|horse| horse.current > 0) {
                horse.current = healed(horse.current, horse.most, share);
                info!(
                    "belt: the horse under {who}: health {} of {}",
                    horse.current, horse.most
                );
            }
            info!(
                "belt: {who} drinks {item}: health {} of {}",
                health.current, health.most
            );
        }
        Some(Drink::Lasts(effect, seconds)) => {
            affect(commands, drinker, move |effects| {
                effects.add_alone(effect, seconds);
            });
            info!(
                "belt: {who} drinks {item}: the effect {} of the whole value {} for {seconds} s",
                effect.id, effect.whole
            );
        }
        Some(Drink::Cures(per_cent)) => {
            affect(commands, drinker, move |effects| effects.cure(per_cent));
            info!("belt: {who} drinks {item}: the poison cured by {per_cent} %");
        }
        // The butterflies' effect 31 (#3023).
        Some(Drink::KnocksOut) => {
            let art = crate::knockouts::potion_art(dice);
            commands.write_message(crate::knockouts::KnockOut {
                creature: Some(drinker),
                art,
            });
            info!("belt: {who} drinks {item}: the effect 31 of the art {art}");
        }
        // The combos' regeneration set to the cocktail's factor of their times (#1531).
        Some(Drink::Refills(factor)) if hero => {
            if let Some(combos) = combos {
                opensacred_rules::combos::refilled(&mut combos.0, factor);
            }
            info!("belt: {who} drinks {item}: the combos refilled by {factor} times");
        }
        _ => {
            debug!("belt: {who} drinks {item} to no effect");
            return false;
        }
    }
    // Every creature event 6 sub-kind washes per-vertex blood stains off (`0x52EE43`, `0x402490`).
    commands.trigger(crate::blood_stains::Wash(drinker));
    true
}

/// The sound of a potion used up (`0x5D8000`).
pub(crate) fn used_up(sounds: &mut MessageWriter<sfx::Play>) {
    play(sounds, USED_UP);
}

/// Changes the effects of `drinker` by `change`, its list made where it has none.
fn affect(
    commands: &mut Commands,
    drinker: Entity,
    change: impl FnOnce(&mut Effects) + Send + Sync + 'static,
) {
    commands
        .entity(drinker)
        .entry::<Effects>()
        .or_default()
        .and_modify(move |mut effects| change(&mut effects));
}

/// The follower given a belt's potion, of `followers` by their healths and most healths
/// (`0x612FA0`): of those alive and below 99 % of their health, the one of the lowest most health,
/// the first of equal ones, below 99,999.
fn weakest<T>(followers: impl IntoIterator<Item = (T, u32, u32)>) -> Option<T> {
    let mut lowest = 99_999;
    let mut weakest = None;
    for (follower, current, most) in followers {
        let hurt = current > 0 && f64::from(current) < HURT * f64::from(most);
        if most < lowest && hurt {
            lowest = most;
            weakest = Some(follower);
        }
    }
    weakest
}

/// The potions' belt.
pub struct BeltPlugin;

impl Plugin for BeltPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<crate::pickup::Spent>()
            .add_systems(OnEnter(AppState::InGame), begin)
            .add_systems(
                Update,
                // `drink` runs while paused too so its `MessageReader<KeyboardInput>` drains keys
                // typed in the saves window, menus, or pause dialogs instead of replaying them on
                // resume; `modals.blocks()` holds back every pause and modal state.
                (light, drink).run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_potion_goes_to_the_weakest_follower_that_is_hurt() {
        // A wolf at full health, a unicorn of 166 at 20, a skeleton of 90 at 89 (98.9 %).
        let followers = [
            ("wolf", 120, 120),
            ("unicorn", 20, 166),
            ("skeleton", 89, 90),
        ];
        assert_eq!(weakest(followers), Some("skeleton"));
        // At 99 % and above, none.
        assert_eq!(weakest([("skeleton", 99, 100), ("wolf", 120, 120)]), None);
        // Of equal most healths the first.
        assert_eq!(weakest([("a", 1, 50), ("b", 2, 50)]), Some("a"));
        // Dead followers (`current == 0`) are excluded.
        assert_eq!(
            weakest([("dead", 0, 50), ("alive", 40, 100)]),
            Some("alive")
        );
        assert_eq!(weakest([("dead", 0, 50)]), None);
        assert_eq!(weakest::<&str>([]), None);
    }

    #[derive(Resource, Default)]
    struct Drunk(Vec<bool>);

    /// Each of the potions `items` drunk in turn by a follower of the health `health`.
    fn drinks(items: Vec<u32>, health: Health) -> (Vec<bool>, Health) {
        let (did, health, _) = rides(items, health, None);
        (did, health)
    }

    /// Each of the potions `items` drunk in turn by a creature of the health `health` riding a
    /// horse of the health `horse`, if any.
    fn rides(
        items: Vec<u32>,
        health: Health,
        horse: Option<Health>,
    ) -> (Vec<bool>, Health, Option<Health>) {
        let mut app = App::new();
        app.add_message::<sfx::Play>().init_resource::<Drunk>();
        let follower = app.world_mut().spawn(health).id();
        let mount = horse.map(|horse| app.world_mut().spawn(horse).id());
        app.add_systems(
            Update,
            move |mut commands: Commands,
                  mut healths: Query<&mut Health>,
                  mut sounds: MessageWriter<sfx::Play>,
                  mut done: ResMut<Drunk>| {
                let mut dice = Rng::of(1, 2, 3);
                for &item in &items {
                    let mut horse = mount.map(|mount| *healths.get(mount).unwrap());
                    let mut health = healths.get_mut(follower).unwrap();
                    let did = drunk(
                        &mut commands,
                        (follower, false),
                        (&mut health, horse.as_mut()),
                        (item, &potions::Potions::default()),
                        (None, &mut sounds, &mut dice),
                    );
                    if let (Some(mount), Some(horse)) = (mount, horse) {
                        *healths.get_mut(mount).unwrap() = horse;
                    }
                    done.0.push(did);
                }
            },
        );
        app.update();
        let health = *app.world().get::<Health>(follower).unwrap();
        let horse = mount.map(|mount| *app.world().get::<Health>(mount).unwrap());
        (app.world().resource::<Drunk>().0.clone(), health, horse)
    }

    #[test]
    fn a_riders_healing_potion_heals_its_horse_by_the_same_share() {
        let rider = Health {
            current: 10,
            most: 100,
            level: 1,
        };
        let horse = Health {
            current: 20,
            most: 200,
            level: 1,
        };
        let (did, rider_after, horse_after) = rides(vec![5171], rider, Some(horse));
        assert_eq!(did, vec![true]);
        assert!(rider_after.current > rider.current);
        let Some(Drink::Heals(share)) = potions::Potions::default().drink(5171) else {
            panic!("5171 heals");
        };
        let horse_after = horse_after.unwrap();
        assert_eq!(
            horse_after.current,
            healed(20, 200, share),
            "{horse_after:?}"
        );
        assert!(horse_after.current > 20);
        // At the rider's whole health nothing is drunk, and the horse is not healed.
        let whole = Health {
            current: 100,
            ..rider
        };
        let (did, _, kept) = rides(vec![5171], whole, Some(horse));
        assert_eq!((did, kept), (vec![false], Some(horse)));
        // A dead horse stays dead.
        let dead = Health {
            current: 0,
            ..horse
        };
        assert_eq!(rides(vec![5171], rider, Some(dead)).2, Some(dead));
    }

    #[test]
    fn a_follower_drinks_a_potion_given_it_and_no_yellow_one() {
        let wounded = Health {
            current: 10,
            most: 48,
            level: 1,
        };
        // The small healing potion heals the novice; the yellow one does nothing for a follower.
        let (did, health) = drinks(vec![5171, 5172], wounded);
        assert_eq!(did, vec![true, false]);
        assert!(health.current > 10 && health.current <= 48, "{health:?}");
        // At its whole health a healing potion does nothing, so that it is not used up.
        let whole = Health {
            current: 48,
            ..wounded
        };
        assert_eq!(drinks(vec![5171], whole).0, vec![false]);
    }

    #[test]
    fn shift_right_click_yellow_potion_plays_no_sound_and_keeps_potion_for_follower() {
        for yellow in [5141, 5146, 5172] {
            let mut pack = Pack::default();
            assert!(pack.put(potion_dropped(yellow), (0, 0), (1, 1)));

            let mut key_codes = ButtonInput::<KeyCode>::default();
            key_codes.press(KeyCode::ShiftLeft);
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Right);

            let mut app = App::new();
            app.add_message::<KeyboardInput>()
                .add_message::<sfx::Play>()
                .add_message::<crate::pickup::Spent>()
                .insert_resource(key_codes)
                .insert_resource(crate::controls::Controls::default())
                .insert_resource(buttons)
                .insert_resource(Pointer(Some(crate::backpack::GRID + Vec2::splat(16.0))))
                .insert_resource(UiScale(1.0))
                .insert_resource(Shown(true))
                .insert_resource(crate::inventory::Page(0))
                .insert_resource(pack)
                .insert_resource(Potions(potions::Potions::default()))
                .add_systems(Update, drink);
            app.world_mut().spawn(Window {
                resolution: (1024, 768).into(),
                ..default()
            });
            let hero = app
                .world_mut()
                .spawn((
                    Body::standing(),
                    Health {
                        current: 100,
                        most: 100,
                        level: 1,
                    },
                ))
                .id();
            app.world_mut().spawn((
                Follower::of(hero),
                Health {
                    current: 20,
                    most: 100,
                    level: 1,
                },
            ));
            app.update();

            let pack = app.world().resource::<Pack>();
            assert!(pack.grid.at((0, 0)).is_some(), "{yellow} must stay in grid");
            assert!(pack.used.is_empty(), "{yellow} must not sparkle");
            assert_eq!(
                app.world().resource::<Messages<sfx::Play>>().len(),
                0,
                "{yellow} must play no drink or use-up sound"
            );
            assert_eq!(
                app.world()
                    .resource::<Messages<crate::pickup::Spent>>()
                    .len(),
                0
            );
        }
    }

    fn potion_dropped(item: u32) -> opensacred_rules::drops::Dropped {
        opensacred_rules::drops::Dropped {
            kind: opensacred_rules::drops::Kind::Other,
            item,
            level: 0,
            key: 0,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        }
    }

    #[test]
    fn grid_right_click_drinks_knockout_potions_6081_and_6094() {
        for potion in [6081, 6094] {
            let mut pack = Pack::default();
            assert!(pack.put(potion_dropped(potion), (0, 0), (1, 1)));

            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Right);

            let mut app = App::new();
            app.add_message::<KeyboardInput>()
                .add_message::<sfx::Play>()
                .add_message::<crate::pickup::Spent>()
                .add_message::<crate::knockouts::KnockOut>()
                .insert_resource(ButtonInput::<KeyCode>::default())
                .insert_resource(crate::controls::Controls::default())
                .insert_resource(buttons)
                .insert_resource(Pointer(Some(crate::backpack::GRID + Vec2::splat(16.0))))
                .insert_resource(UiScale(1.0))
                .insert_resource(Shown(true))
                .insert_resource(crate::inventory::Page(0))
                .insert_resource(pack)
                .insert_resource(Potions(potions::Potions::default()))
                .add_systems(Update, drink);
            app.world_mut().spawn(Window {
                resolution: (1024, 768).into(),
                ..default()
            });
            let hero = app
                .world_mut()
                .spawn((
                    Body::standing(),
                    Health {
                        current: 100,
                        most: 100,
                        level: 1,
                    },
                ))
                .id();
            app.update();

            let pack = app.world().resource::<Pack>();
            assert!(pack.grid.at((0, 0)).is_none(), "{potion} should leave grid");
            assert_eq!(pack.used.len(), 1, "{potion} should queue grid sparkle");
            let knockouts: Vec<_> = app
                .world_mut()
                .resource_mut::<Messages<crate::knockouts::KnockOut>>()
                .drain()
                .collect();
            assert_eq!(knockouts.len(), 1, "{potion} should fire KnockOut");
            assert_eq!(knockouts[0].creature, Some(hero));
            let sounds: Vec<_> = app
                .world_mut()
                .resource_mut::<Messages<sfx::Play>>()
                .drain()
                .collect();
            assert!(
                sounds
                    .iter()
                    .any(|play| matches!(play.sound, sfx::Of::Id(USED_UP))),
                "{potion} should play USED_UP"
            );
            let spent: Vec<_> = app
                .world_mut()
                .resource_mut::<Messages<crate::pickup::Spent>>()
                .drain()
                .collect();
            assert_eq!(spent.len(), 1);
            assert_eq!(spent[0].0, potion);
        }
    }

    #[test]
    fn drink_skips_dead_and_dying_followers() {
        let mut pack = Pack::default();
        assert!(pack.put(potion_dropped(5171), (0, 0), (1, 1)));

        let mut key_codes = ButtonInput::<KeyCode>::default();
        key_codes.press(KeyCode::ShiftLeft);
        let mut buttons = ButtonInput::<MouseButton>::default();
        buttons.press(MouseButton::Right);

        let mut app = App::new();
        app.add_message::<KeyboardInput>()
            .add_message::<sfx::Play>()
            .add_message::<crate::pickup::Spent>()
            .insert_resource(key_codes)
            .insert_resource(crate::controls::Controls::default())
            .insert_resource(buttons)
            .insert_resource(Pointer(Some(crate::backpack::GRID + Vec2::splat(16.0))))
            .insert_resource(UiScale(1.0))
            .insert_resource(Shown(true))
            .insert_resource(crate::inventory::Page(0))
            .insert_resource(pack)
            .insert_resource(Potions(potions::Potions::default()))
            .add_systems(Update, drink);
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });
        let hero = app
            .world_mut()
            .spawn((
                Body::standing(),
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
            ))
            .id();
        let dying = app
            .world_mut()
            .spawn((
                Follower::of(hero),
                Health {
                    current: 50,
                    most: 100,
                    level: 1,
                },
                crate::npcs::Dies::default(),
            ))
            .id();
        let dead = app
            .world_mut()
            .spawn((
                Follower::of(hero),
                Health {
                    current: 0,
                    most: 100,
                    level: 1,
                },
            ))
            .id();
        app.update();

        let pack = app.world().resource::<Pack>();
        assert!(pack.grid.at((0, 0)).is_some());
        assert!(pack.used.is_empty());
        assert_eq!(app.world().get::<Health>(dying).unwrap().current, 50);
        assert_eq!(app.world().get::<Health>(dead).unwrap().current, 0);
    }

    #[test]
    fn drink_requires_living_hero_and_yields_to_asking() {
        let run = |health: u32, dies: bool, asking: bool| {
            let mut pack = Pack::default();
            assert!(pack.put(potion_dropped(5171), (0, 0), (1, 1)));
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Right);
            let mut app = App::new();
            app.add_message::<KeyboardInput>()
                .add_message::<sfx::Play>()
                .add_message::<crate::pickup::Spent>()
                .insert_resource(ButtonInput::<KeyCode>::default())
                .insert_resource(crate::controls::Controls::default())
                .insert_resource(buttons)
                .insert_resource(Pointer(Some(crate::backpack::GRID + Vec2::splat(16.0))))
                .insert_resource(UiScale(1.0))
                .insert_resource(Shown(true))
                .insert_resource(crate::inventory::Page(0))
                .insert_resource(pack)
                .insert_resource(Potions(potions::Potions::default()))
                .add_systems(Update, drink);
            if asking {
                app.insert_resource(crate::purchase::Asking {
                    ask: crate::purchase::Ask::Buy,
                    price: 5,
                });
            }
            app.world_mut().spawn(Window {
                resolution: (1024, 768).into(),
                ..default()
            });
            let mut entity = app.world_mut().spawn((
                Body::standing(),
                Health {
                    current: health,
                    most: 100,
                    level: 1,
                },
            ));
            if dies {
                entity.insert(crate::npcs::Dies::default());
            }
            app.update();
            app.world().resource::<Pack>().grid.at((0, 0)).is_some()
        };

        assert!(run(0, false, false));
        assert!(run(50, true, false));
        assert!(run(50, false, true));
        assert!(!run(50, false, false));
    }

    #[test]
    fn potion_hotkeys_during_pause_focus_loss_or_resume_frame_do_not_drink() {
        use bevy::input::keyboard::Key;
        use bevy::window::WindowFocused;

        let mut pack = Pack::default();
        assert!(pack.put(potion_dropped(5168), (0, 0), (1, 1)));
        assert!(pack.put(potion_dropped(5169), (1, 0), (1, 1)));
        assert!(pack.put(potion_dropped(5170), (2, 0), (1, 1)));
        assert!(pack.put(potion_dropped(5172), (3, 0), (1, 1)));

        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::input::InputPlugin,
            bevy::state::app::StatesPlugin,
            AssetPlugin::default(),
        ))
        .init_asset::<Image>()
        .insert_state(AppState::InGame)
        .add_plugins((crate::pause::PausePlugin, BeltPlugin))
        .add_message::<sfx::Play>()
        .insert_resource(crate::controls::Controls::default())
        .insert_resource(UiImages::default())
        .insert_resource(Pointer::default())
        .insert_resource(UiScale(1.0))
        .insert_resource(Shown(false))
        .insert_resource(crate::inventory::Page(0))
        .insert_resource(pack)
        .insert_resource(crate::pause::FocusPause::interactive());
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });
        app.world_mut().spawn((
            Body::standing(),
            Health {
                current: 50,
                most: 100,
                level: 1,
            },
        ));
        app.update();

        let send_key = |app: &mut App, key_code: KeyCode, ch: &str| {
            app.world_mut().write_message(KeyboardInput {
                key_code,
                logical_key: Key::Character(ch.into()),
                state: ButtonState::Pressed,
                text: Some(ch.into()),
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
            app.update();
            app.world_mut().write_message(KeyboardInput {
                key_code,
                logical_key: Key::Character(ch.into()),
                state: ButtonState::Released,
                text: None,
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
            app.update();
        };

        // Enter pause with the saves window open and type Q and W across several paused frames.
        app.world_mut()
            .resource_mut::<NextState<crate::pause::Play>>()
            .set(crate::pause::Play::Paused);
        app.update();
        app.insert_resource(crate::saves_window::Listing::for_test());
        send_key(&mut app, KeyCode::KeyQ, "q");
        send_key(&mut app, KeyCode::KeyW, "w");
        for _ in 0..5 {
            app.update();
        }

        // Queue resume (`Play::Running`) and also inject E in the closing frame's `PreUpdate`
        // before `StateTransition` removes `Play::Paused` and `Listing`.
        app.world_mut()
            .resource_mut::<NextState<crate::pause::Play>>()
            .set(crate::pause::Play::Running);
        app.world_mut()
            .remove_resource::<crate::saves_window::Listing>();
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::KeyE,
            logical_key: Key::Character("e".into()),
            state: ButtonState::Pressed,
            text: Some("e".into()),
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::KeyE,
            logical_key: Key::Character("e".into()),
            state: ButtonState::Released,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();

        // Focus-loss pause must also block and drain R.
        app.world_mut().write_message(WindowFocused {
            window: Entity::PLACEHOLDER,
            focused: false,
        });
        app.update();
        send_key(&mut app, KeyCode::KeyR, "r");
        app.world_mut().write_message(WindowFocused {
            window: Entity::PLACEHOLDER,
            focused: true,
        });
        app.update();
        app.update();

        let pack = app.world().resource::<Pack>();
        assert!(pack.grid.at((0, 0)).is_some(), "Q potion must remain");
        assert!(pack.grid.at((1, 0)).is_some(), "W potion must remain");
        assert!(pack.grid.at((2, 0)).is_some(), "E potion must remain");
        assert!(pack.grid.at((3, 0)).is_some(), "R potion must remain");

        // Pressing Q once running normally drinks the purple potion as expected.
        send_key(&mut app, KeyCode::KeyQ, "q");
        assert!(app.world().resource::<Pack>().grid.at((0, 0)).is_none());
    }
}
