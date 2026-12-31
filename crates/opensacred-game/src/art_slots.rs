//! The bar's art slots (#1529; docs/re/interface.md, "Input"): each of the five slots at
//! the right holds an art (the inventory entry's records at `+0xC90`), the selected one's the art
//! that the right button makes (`0x5D9860`, `cEngine +0x5A`; `making::Selected`); a slot is
//! selected by a click, the right button's or, outside the edit mode, the left's (`0x6E1BC0`), and
//! by the keys 6 to 9 and 0; the weapon sets' keys 1 to 5 choose none (#1597).
//! While the inventory shows, the bar is in its edit mode (the taskbar's message 2): the left button
//! drops the art that the cursor holds into a slot, or clears an empty or the selected slot. The
//! spells page's arts go onto the cursor (`spells_page`, the cursor's kinds 2 and 3) and the right
//! button puts one into the selected slot (the messages 3 and 4); an art on the cursor shows its
//! vivid picture at the cursor, and goes as the inventory hides. A combo comes onto the cursor
//! from the combos page (the kind 4) and into a slot as an art does (the message 6, `combos_page`);
//! a slot that holds one runs it with the right button (`combos`, #1531). The keys F1 to F6 put
//! the arts bound to them into the selected slot (`spells_page`, #1536). A save keeps the slots
//! (`saves`), and an installation's hero brings its file's (`shipped_heroes`, #2370).
//!
//! The slots are kept twice, a bank for each of the Vampiress's forms (`+0xC90`, the slot `s` of
//! the bank `b` at `20·(2s + b)`): her change of form turns the bank (`0x557040` calls
//! `0x5D9240`, the bit 1 of `+0x1162` her night's flag), her day's arts standing in the slots in
//! her human form and her night's in her vampire's, the same slot selected (`0x5D9860`; **seen**,
//! #2928). A load gives back the day's bank (`0x6058A0` at `0x60618E`). A slot's tooltip is
//! `tooltip::art`'s (#1694).

use bevy::prelude::*;

use crate::arts::HeroArts;
use crate::bar::{self, UiImages};
use crate::game::AppState;
use crate::hud::Pointer;
use crate::inventory::Shown;
use crate::making::Selected;

/// The slots at the right.
pub(crate) const SLOTS: usize = 5;
/// An art's picture on the cursor, its side and its corner from the pointer (`0x6C1930`).
const ON_CURSOR: f32 = 64.0;

/// The slots' arts, each slot's art if it holds one, those of the other bank, whether the slots
/// shown are the night's bank (`+0x1162` bit 1), the slot selected, and whether a new game's first
/// slot took the hero's first art.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ArtSlots {
    pub arts: [Option<u16>; SLOTS],
    other: [Option<u16>; SLOTS],
    night: bool,
    #[serde(with = "crate::saves::fixed::index")]
    pub selected: usize,
    seeded: bool,
}

impl ArtSlots {
    /// The slots of a hero carried from its file (#2370): its day's bank `day` in its slots, its
    /// night's `night` kept for the Vampiress's other form, the slot `selected` selected, which no
    /// new game's seeding fills again.
    pub fn carried(
        day: [Option<u16>; SLOTS],
        night: [Option<u16>; SLOTS],
        selected: usize,
    ) -> Self {
        Self {
            arts: day,
            other: night,
            night: false,
            selected: selected.min(SLOTS - 1),
            seeded: true,
        }
    }

    /// The selected slot's art.
    pub fn selected_art(&self) -> Option<u16> {
        self.arts.get(self.selected).copied().flatten()
    }

    /// The bank of the form `night` shown (`0x5D9240`): the other bank's arts into the slots, the
    /// slots' kept for the change back, the slot selected the same.
    pub fn turn(&mut self, night: bool) {
        if self.night != night {
            std::mem::swap(&mut self.arts, &mut self.other);
            self.night = night;
        }
    }
}

/// The art on the cursor (the cursor's kind 2, a spell, 3, a weapon art, or 4, a combo; `cMouse
/// +0x68`).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeldArt(pub Option<u16>);

/// The slot of `count` a side under the point `at` of the original's screen that holds an art:
/// the slot, its corner and its art (`0x6E4560`'s step 9, #1694).
pub(crate) fn hovered(slots: &ArtSlots, count: usize, at: Vec2) -> Option<(usize, Vec2, u16)> {
    let slot = slot_at(at, count)?;
    Some((
        slot,
        bar::art_slot(slot),
        slots.arts.get(slot).copied().flatten()?,
    ))
}

/// Whether the art `art` is a spell (the first table) rather than a weapon art or a combo.
pub(crate) fn is_spell(art: u16) -> bool {
    art < 1000 && !crate::combos::is_combo(art)
}

/// What a click on the slot `slot` does (`0x6E1BC0`): the slots afterwards, and whether the art on
/// the cursor went into it. The right button selects the slot; the left, outside the edit mode,
/// too; in the edit mode with an art on the cursor, the art goes into the slot, which is selected;
/// with the cursor empty, an empty or the selected slot is cleared, then selected.
fn clicked(
    slots: &ArtSlots,
    slot: usize,
    (right, editing): (bool, bool),
    held: Option<u16>,
) -> (ArtSlots, bool) {
    let mut after = slots.clone();
    let mut dropped = false;
    if !right && editing {
        match held {
            Some(art) => {
                after.arts[slot] = Some(art);
                dropped = true;
            }
            None if after.arts[slot].is_none() || slot == slots.selected => {
                after.arts[slot] = None;
            }
            None => {}
        }
    }
    after.selected = slot;
    (after, dropped)
}

/// The art slot under the point `at` of the original's screen, of `count` shown.
fn slot_at(at: Vec2, count: usize) -> Option<usize> {
    (0..count.min(SLOTS)).find(|&slot| {
        let corner = bar::art_slot(slot);
        Rect::from_corners(corner, corner + Vec2::splat(64.0)).contains(at)
    })
}

/// Keeps the right button's art the selected slot's, and a slot the console's choice: as a game
/// starts, the first slot holds the hero's first art (`making::first_art`).
fn sync(mut slots: ResMut<ArtSlots>, mut selected: ResMut<Selected>, arts: Option<Res<HeroArts>>) {
    if !slots.seeded {
        let Some(arts) = arts else {
            return;
        };
        slots.arts[0] = crate::making::first_art(&arts);
        slots.selected = 0;
        slots.seeded = true;
    } else if selected.is_changed() && !slots.is_changed() {
        // The console's `arts select` names an art: it goes into the selected slot.
        let slot = slots.selected;
        if let Some(entry) = slots.arts.get_mut(slot)
            && *entry != selected.0
        {
            *entry = selected.0;
        }
    }
    // A combo's slot runs it (`combos`, #1531).
    let art = slots.selected_art();
    if selected.0 != art {
        selected.0 = art;
    }
}

/// The clicks on the art slots and their keys (`0x6E1BC0`, `0x757840`, `0x75893C`–`0x758A9D`;
/// docs/re/maps.md, "The window"; docs/re/window.md, "A press's way through the windows").
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn choose(
    (keys, buttons): (crate::controls::Keys, Res<ButtonInput<MouseButton>>),
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (shown, inventory, console): (
        Option<Res<bar::Shown>>,
        Option<Res<Shown>>,
        Option<Res<crate::console::Console>>,
    ),
    modals: crate::inventory::Modals,
    map: Option<Res<crate::world_map::Map>>,
    (mut slots, mut held): (ResMut<ArtSlots>, ResMut<HeldArt>),
) {
    if modals.blocks()
        || map.is_some_and(|map| map.shown)
        || console.is_some_and(|console| console.is_open())
    {
        return;
    }
    let count = shown.map_or(0, |shown| shown.0);
    let editing = inventory.is_some_and(|inventory| inventory.0);
    let pressed = if buttons.just_pressed(MouseButton::Right) {
        Some(true)
    } else if buttons.just_pressed(MouseButton::Left) {
        Some(false)
    } else {
        None
    };
    if let Some(right) = pressed
        && let Some(slot) = crate::inventory::screen_point(&pointer, &ui_scale, &windows)
            .and_then(|at| slot_at(at, count))
    {
        let (after, dropped) = clicked(&slots, slot, (right, editing), held.0);
        if dropped {
            held.0 = None;
        }
        if *slots != after {
            info!(
                "art slots: the slot {} holds {:?}",
                slot + 1,
                after.arts[slot]
            );
            *slots = after;
        }
        return;
    }
    if let Some(slot) = keyed(|action| keys.just_pressed(action)).filter(|&slot| slot < count)
        && slots.selected != slot
    {
        slots.selected = slot;
    }
}

/// The slot that the keys pressed choose: the art slots' keys alone, the weapon sets' choosing
/// none, as the original's after the first press that writes `COMBINE_SLOTS` 0 where its
/// `Settings.cfg` lacks it (`0x81CF80`; docs/decisions/interface.md, "Keys 1 to 5 choose no art
/// slot").
fn keyed(pressed: impl Fn(crate::controls::Action) -> bool) -> Option<usize> {
    crate::controls::ART_SLOTS
        .iter()
        .position(|&action| pressed(action))
}

/// The inventory's hide lets go of the art on the cursor (`0x6C5A50`).
fn let_go(shown: Res<Shown>, mut held: ResMut<HeldArt>) {
    if shown.is_changed() && !shown.0 && held.0.is_some() {
        held.0 = None;
    }
}

/// Browser alternative to holding the pointer over a target and right-clicking.
/// Route a single world click through the same combat systems as a physical right
/// click. Inventory editing and buttons that own the pointer take precedence.
#[cfg(target_arch = "wasm32")]
#[derive(Resource, Default)]
struct WebAim(Option<u16>);

#[cfg(target_arch = "wasm32")]
fn web_aim(
    mut aim: ResMut<WebAim>,
    mut buttons: ResMut<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    slots: Res<ArtSlots>,
    inventory: Option<Res<Shown>>,
    bar: Option<Res<bar::Shown>>,
    (pointer, scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    held: Res<crate::frame::HeldBack>,
) {
    if inventory.is_some_and(|s| s.0)
        || keys.get_just_pressed().next().is_some()
        || buttons.just_pressed(MouseButton::Right)
        || windows.single().is_ok_and(|w| !w.focused)
    {
        aim.0 = None;
        return;
    }
    if aim.0 != slots.selected_art() {
        aim.0 = None;
    }
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let count = bar.map_or(0, |s| s.0);
    let slot =
        crate::inventory::screen_point(&pointer, &scale, &windows).and_then(|p| slot_at(p, count));
    if let Some(i) = slot {
        let art = slots.arts[i];
        aim.0 = if aim.0 == art { None } else { art };
    } else if aim.0.take().is_some() && crate::frame::free(held) && pointer.0.is_some() {
        buttons.reset(MouseButton::Left);
        buttons.press(MouseButton::Right);
        buttons.release(MouseButton::Right);
    }
}

/// The picture of the art on the cursor.
#[derive(Component)]
struct OnCursor(u16);

/// The art on the cursor drawn at the cursor, its vivid picture (`0x6C1930`), a combo's of its
/// three, made as an art comes onto it and taken away as it goes.
fn draw(
    mut commands: Commands,
    held: Res<HeldArt>,
    (images, assets, arts): (Res<UiImages>, Res<AssetServer>, Option<Res<HeroArts>>),
    (pointer, ui_scale): (Res<Pointer>, Res<UiScale>),
    mut pictures: Query<(Entity, &OnCursor, &mut Node)>,
    #[cfg(target_arch = "wasm32")] aim: Res<WebAim>,
) {
    let picture = held.0;
    #[cfg(target_arch = "wasm32")]
    let picture = picture.or(aim.0);
    for (entity, on, _) in &pictures {
        if picture != Some(on.0) {
            commands.entity(entity).despawn();
        }
    }
    let Some(art) = picture else {
        return;
    };
    let scale = ui_scale.0.max(0.01);
    let at = pointer
        .0
        .map(|at| at / scale - Vec2::splat(ON_CURSOR / 2.0));
    #[cfg(target_arch = "wasm32")]
    let at = at.map(|p| {
        if aim.0.is_some() {
            p + Vec2::splat(ON_CURSOR * 0.65)
        } else {
            p
        }
    });
    if let Some((_, _, mut node)) = pictures.iter_mut().find(|(_, on, _)| on.0 == art) {
        if let Some(at) = at {
            node.left = Val::Px(at.x);
            node.top = Val::Px(at.y);
        }
        return;
    }
    let Some(vivid) = crate::combos::sprites(art)
        .or_else(|| {
            arts.as_deref()
                .and_then(|arts| crate::spells_page::sprites(arts, art))
        })
        .map(|[_, _, vivid]| vivid)
    else {
        return;
    };
    let (mut image, mut node) =
        bar::piece(&images, &assets, vivid, at.unwrap_or_default(), Vec2::ZERO);
    image.image_mode = NodeImageMode::Stretch;
    node.width = Val::Px(ON_CURSOR);
    node.height = Val::Px(ON_CURSOR);
    commands.spawn((
        OnCursor(art),
        image,
        node,
        // Over the windows as the cursor's item, under the movies (#2831).
        GlobalZIndex(crate::held::OVER_ALL),
        Pickable::IGNORE,
        DespawnOnExit(AppState::InGame),
    ));
}

/// A new game's slots empty, the cursor's art gone.
fn reset(mut slots: ResMut<ArtSlots>, mut held: ResMut<HeldArt>) {
    *slots = ArtSlots::default();
    held.0 = None;
}

/// The bar's art slots.
pub struct ArtSlotsPlugin;

impl Plugin for ArtSlotsPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(target_arch = "wasm32")]
        app.init_resource::<WebAim>()
            .add_systems(OnEnter(AppState::InGame), |mut aim: ResMut<WebAim>| {
                aim.0 = None
            })
            .add_systems(
                PreUpdate,
                web_aim
                    .after(crate::frame::Hold)
                    .run_if(in_state(AppState::InGame)),
            );
        app.init_resource::<ArtSlots>()
            .init_resource::<HeldArt>()
            .add_systems(OnEnter(AppState::InGame), reset)
            .add_systems(
                Update,
                (let_go, choose, sync, draw)
                    .chain()
                    .after(crate::inventory::Opened)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_selects_drops_or_clears_a_slot() {
        let slots = ArtSlots {
            arts: [Some(1071), None, Some(13), None, None],
            selected: 0,
            seeded: true,
            ..ArtSlots::default()
        };
        // The right button selects, the art kept, the cursor's art not dropped.
        let (after, dropped) = clicked(&slots, 2, (true, true), Some(20));
        assert_eq!(
            (after.selected, after.arts[2], dropped),
            (2, Some(13), false)
        );
        // The left outside the edit mode selects.
        let (after, _) = clicked(&slots, 2, (false, false), None);
        assert_eq!((after.selected, after.arts[2]), (2, Some(13)));
        // In the edit mode the cursor's art goes in.
        let (after, dropped) = clicked(&slots, 1, (false, true), Some(20));
        assert_eq!(
            (after.selected, after.arts[1], dropped),
            (1, Some(20), true)
        );
        // With the cursor empty the selected slot is cleared, another holding an art only
        // selected.
        let (after, _) = clicked(&slots, 0, (false, true), None);
        assert_eq!((after.selected, after.arts[0]), (0, None));
        let (after, _) = clicked(&slots, 2, (false, true), None);
        assert_eq!((after.selected, after.arts[2]), (2, Some(13)));
    }

    #[test]
    fn the_form_turns_the_bank() {
        let mut slots = ArtSlots::carried(
            [Some(1022), Some(1022), None, None, None],
            [None, None, Some(1023), None, None],
            2,
        );
        assert_eq!(slots.selected_art(), None);
        // By night the night's bank, the same slot selected.
        slots.turn(true);
        assert_eq!(
            (slots.arts, slots.selected, slots.selected_art()),
            ([None, None, Some(1023), None, None], 2, Some(1023))
        );
        // A turn to the bank shown changes nothing.
        let night = slots.clone();
        slots.turn(true);
        assert_eq!(slots, night);
        // An art put by night stays in the night's bank, the day's coming back.
        slots.arts[4] = Some(1023);
        slots.turn(false);
        assert_eq!(slots.arts, [Some(1022), Some(1022), None, None, None]);
        slots.turn(true);
        assert_eq!(slots.arts, [None, None, Some(1023), None, Some(1023)]);
    }

    #[test]
    fn the_weapon_sets_keys_choose_no_slot() {
        use crate::controls::{ART_SLOTS, WEAPON_SETS};
        for (slot, (&set, &art)) in WEAPON_SETS.iter().zip(&ART_SLOTS).enumerate() {
            assert_eq!(keyed(|action| action == set), None);
            assert_eq!(keyed(|action| action == art), Some(slot));
        }
    }

    #[test]
    fn clicks_and_hotkeys_do_not_act_through_world_map_modals_portals_or_console() {
        let slot1_point = bar::art_slot(1) + Vec2::splat(32.0);
        let initial = ArtSlots {
            arts: [Some(1071), None, None, None, None],
            selected: 0,
            seeded: true,
            ..ArtSlots::default()
        };
        let run_case = |setup: fn(&mut App),
                        button: Option<MouseButton>,
                        key: Option<KeyCode>|
         -> (ArtSlots, HeldArt) {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
                .init_state::<AppState>()
                .add_sub_state::<crate::pause::Play>()
                .add_sub_state::<crate::pause::Exporting>()
                .init_resource::<ButtonInput<KeyCode>>()
                .init_resource::<ButtonInput<MouseButton>>()
                .insert_resource(crate::controls::Controls::default())
                .insert_resource(Pointer(Some(slot1_point)))
                .insert_resource(UiScale(1.0))
                .insert_resource(bar::Shown(SLOTS))
                .insert_resource(Shown(true))
                .insert_resource(initial.clone())
                .insert_resource(HeldArt(Some(20)))
                .add_systems(Update, choose);
            app.world_mut().spawn(Window {
                resolution: (1024, 768).into(),
                ..default()
            });
            app.world_mut()
                .resource_mut::<NextState<AppState>>()
                .set(AppState::InGame);
            app.update();
            setup(&mut app);
            if let Some(button) = button {
                app.world_mut()
                    .resource_mut::<ButtonInput<MouseButton>>()
                    .press(button);
            }
            if let Some(key) = key {
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .press(key);
            }
            app.update();
            (
                app.world().resource::<ArtSlots>().clone(),
                *app.world().resource::<HeldArt>(),
            )
        };

        type Setup = fn(&mut App);
        let blockers: [(&str, Setup); 10] = [
            ("Play::Paused", |app| {
                app.world_mut()
                    .resource_mut::<NextState<crate::pause::Play>>()
                    .set(crate::pause::Play::Paused);
                app.update();
            }),
            ("Map::shown", |app| {
                let mut map = crate::world_map::Map::default();
                map.shown = true;
                app.insert_resource(map);
            }),
            ("Busy", |app| {
                app.insert_resource(crate::pause::Busy(true));
            }),
            ("Exporting::Shown", |app| {
                app.world_mut()
                    .resource_mut::<NextState<crate::pause::Play>>()
                    .set(crate::pause::Play::Paused);
                app.update();
                app.world_mut()
                    .resource_mut::<NextState<crate::pause::Exporting>>()
                    .set(crate::pause::Exporting::Shown);
                app.update();
            }),
            ("purchase::Asking", |app| {
                app.insert_resource(crate::purchase::Asking {
                    ask: crate::purchase::Ask::Buy,
                    price: 100,
                });
            }),
            ("stables::Opened", |app| {
                let opened = crate::stables::opened(app.world_mut(), None, None);
                app.insert_resource(opened);
            }),
            ("Halt", |app| {
                app.insert_resource(crate::pause::Halt::for_test_held());
            }),
            ("portals::Menu", |app| {
                app.insert_resource(crate::portals::Menu(Some(
                    opensacred_rules::portals::Mode::Ancaria,
                )));
            }),
            ("Console", |app| {
                let mut console = crate::console::Console::default();
                console.set_open(true);
                app.insert_resource(console);
            }),
            ("EscMenu", |app| {
                app.world_mut().spawn(crate::esc_menu::Window);
            }),
        ];

        for (label, setup) in blockers {
            for (input, button, key) in [
                ("left-click", Some(MouseButton::Left), None),
                ("right-click", Some(MouseButton::Right), None),
                ("hotkey", None, Some(KeyCode::Digit7)),
            ] {
                let (slots, held) = run_case(setup, button, key);
                assert_eq!(slots, initial, "{label} must block {input}");
                assert_eq!(
                    held,
                    HeldArt(Some(20)),
                    "{label} must keep HeldArt on {input}"
                );
            }
        }

        // Control: with no blocker, left-click drops HeldArt into slot 1 and selects it.
        let (slots, held) = run_case(|_| {}, Some(MouseButton::Left), None);
        assert_eq!(slots.selected, 1);
        assert_eq!(slots.arts[1], Some(20));
        assert_eq!(held, HeldArt(None));
    }

    #[test]
    fn sync_ignores_out_of_range_selected_slot() {
        let mut app = App::new();
        let mut slots = ArtSlots::carried([Some(13), None, None, None, None], [None; SLOTS], 0);
        slots.selected = SLOTS + 3;
        app.insert_resource(slots);
        app.insert_resource(Selected(Some(20)));
        app.add_systems(Update, sync);

        app.update();
        app.world_mut().resource_mut::<Selected>().0 = Some(25);
        app.update();

        assert_eq!(app.world().resource::<Selected>().0, None);
    }
}
