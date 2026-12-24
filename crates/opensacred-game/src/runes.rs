//! The runes read from the backpack (#1315; docs/re/inventory.md, §3 and §7): the right button on
//! a rune of the grid, the cursor empty, teaches the hero the rune's combat art or raises it a
//! level (`cItemUpgrade`, `0x5CD100`), where the hero may use the rune (`0x54ABE0`: its classes,
//! its weapon's kind and the level it asks); the rune is then used up, with the sound of an item
//! used up (`0x5D8000`). A rune the hero may not use, or of no art, is left as it is; one of an
//! art that no record holds or whose classes lack the hero's is left with `UPGRADE_MOVE01`
//! (#1672).
//!
//! A book or a scroll (the category 16) read the same way (#1358, the book's handler at
//! `0x5CBFC0`) joins the hero's books read, once (`pickup::Pack::read`, `0x5DD5D0`), and is used
//! up with the same sound, read before or not; the sound event `(9, 0x11)` of a book new to the
//! list plays nothing (`0x67A7A0`).
//!
//! An item that the scripts laid with a `Use:` function (`CreateObj`'s `0x83`, #1272) runs that
//! function instead, before anything else takes the click (`0x6C0150` at `0x6C0A49`), and leaves
//! the grid (`0x5DA630`), with no sound.
//!
//! A rune that taught or raised an art flashes the spells page's tab (`UI_TABPAGE_SPELLS`), and a
//! book new to the list sparkles the bar's book button (`UI_TB_BOOK`; `sparkles::Told`, #3095).

use bevy::prelude::*;
use opensacred_rules::arts::Refusal;
use opensacred_rules::equipment::may_use;

use crate::arts::HeroArts;
use crate::backpack::{cell_under, on_grid};
use crate::drops::Tables;
use crate::fight::{Experience, Rules};
use crate::frame::Unpaused;
use crate::game::AppState;
use crate::hero::Hero;
use crate::hud::Pointer;
use crate::inventory::Shown;
use crate::pickup::Pack;
use crate::sfx;

/// `UI_INV_USEITEM01`, an item used up (`0x5D8000`).
const USED_UP: u32 = 7006;
/// `UPGRADE_MOVE01`, a rune's art that the hero's class cannot learn (the event (7, 2)).
const REFUSED: u32 = 7010;

/// The category of the books and the scrolls (`items.pak +0x2E`).
const BOOK: u8 = 16;

/// An item of the backpack used by the scripts: its `Use:` function, which `scripts` runs.
#[derive(Message, Clone, Debug)]
pub struct Used(pub String);

/// The right button on an item of the grid with a `Use:` function, the cursor empty: the function
/// runs and the item leaves the grid, the click taken from the other uses of the right button
/// (the potions, the runes, the equipment and the weapon sets), which read it later.
fn use_scripted(
    mut buttons: ResMut<ButtonInput<MouseButton>>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (shown, page): (Option<Res<Shown>>, Res<crate::inventory::Page>),
    mut pack: ResMut<Pack>,
    (mut used, mut spent): (MessageWriter<Used>, MessageWriter<crate::pickup::Spent>),
) {
    if !shown.is_some_and(|shown| shown.0)
        || pack.held.is_some()
        || !buttons.just_pressed(MouseButton::Right)
    {
        return;
    }
    let Some(key) = on_grid(&pointer, &ui_scale, &windows, &page)
        .and_then(cell_under)
        .and_then(|cell| pack.grid.at(cell))
        .map(|placed| placed.key)
    else {
        return;
    };
    let Some(function) = pack.use_of(key).map(str::to_owned) else {
        return;
    };
    buttons.clear_just_pressed(MouseButton::Right);
    let item = pack.take_out(key).map_or(0, |(_, dropped)| dropped.item);
    info!("runes: the hero uses {item}, which runs {function}");
    used.write(Used(function));
    spent.write_batch((item != 0).then_some(crate::pickup::Spent(item)));
}

/// The right button on a rune or a book of the grid, the cursor empty: the hero reads it.
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system's parameters are its inputs"
)]
fn read(
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (shown, page): (Res<Shown>, Res<crate::inventory::Page>),
    mut pack: ResMut<Pack>,
    (tables, rules, experience): (Option<Res<Tables>>, Res<Rules>, Res<Experience>),
    hero: Option<Res<Hero>>,
    arts: Option<ResMut<HeroArts>>,
    combats: Query<&crate::fight::Combat, With<crate::hero::Body>>,
    (mut sounds, mut told, mut spent): (
        MessageWriter<sfx::Play>,
        MessageWriter<crate::sparkles::Told>,
        MessageWriter<crate::pickup::Spent>,
    ),
) {
    if !shown.0 || pack.held.is_some() || !buttons.just_pressed(MouseButton::Right) {
        return;
    }
    let Some(tables) = tables else {
        return;
    };
    let used_up = |sounds: &mut MessageWriter<sfx::Play>| {
        sounds.write(sfx::Play {
            sound: sfx::Of::Id(USED_UP),
            at: None,
            rate: (0.5, sfx::Roll::None),
        });
    };
    let Some(placed) = on_grid(&pointer, &ui_scale, &windows, &page)
        .and_then(cell_under)
        .and_then(|cell| pack.grid.at(cell).copied())
    else {
        return;
    };
    let Some(dropped) = pack
        .items
        .iter()
        .find(|(key, _)| *key == placed.key)
        .map(|(_, dropped)| dropped.clone())
    else {
        return;
    };
    if tables.category(dropped.item) == BOOK {
        let new = pack.read(dropped.item);
        pack.use_up(placed.key);
        spent.write(crate::pickup::Spent(dropped.item));
        used_up(&mut sounds);
        if new {
            told.write(crate::sparkles::Told::BookButton);
        }
        let before = if new { "" } else { ", read before" };
        info!("runes: the hero reads the book {}{before}", dropped.item);
        return;
    }
    let (Some(hero), Some(mut arts)) = (hero, arts) else {
        return;
    };
    let Some(art) = tables.rune_art(dropped.item) else {
        return;
    };
    let asks = tables.asks(&dropped, &rules);
    let wearer = crate::equipment::wearer(
        hero.creature,
        experience.level,
        combats.iter().next(),
        Some(&arts),
    );
    if !may_use(&wearer, &asks) {
        debug!("runes: the hero may not read {}", dropped.item);
        return;
    }
    // An art neither table holds for the hero's class is refused with `UPGRADE_MOVE01` and the
    // rune kept (the event (7, 2) at `0x5CD46C`, `0x5CD100`).
    match arts.read_rune(art) {
        Ok(()) => {
            told.write(crate::sparkles::Told::SpellsTab);
            pack.use_up(placed.key);
            spent.write(crate::pickup::Spent(dropped.item));
            used_up(&mut sounds);
            info!("runes: the hero reads {}: the art {art}", dropped.item);
        }
        Err(Refusal::NotForClass) => {
            sounds.write(sfx::Play {
                sound: sfx::Of::Id(REFUSED),
                at: None,
                rate: (0.5, sfx::Roll::None),
            });
            debug!(
                "runes: the hero's class cannot learn {art} of {}",
                dropped.item
            );
        }
        Err(e) => debug!("runes: {}: {e:?}", dropped.item),
    }
}

/// The runes and the books read, and the items that the scripts use.
pub struct RunesPlugin;

impl Plugin for RunesPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Used>()
            .add_message::<crate::pickup::Spent>()
            .add_systems(
                PreUpdate,
                use_scripted
                    .after(bevy::input::InputSystems)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                Update,
                read.in_set(Unpaused).run_if(in_state(AppState::InGame)),
            );
    }
}
