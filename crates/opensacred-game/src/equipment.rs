//! The equipment window's slots (#1288, #1289; docs/re/inventory.md, §4): each class's frames of
//! its slots at their places in the window (`opensacred_rules::equipment::frames`), drawn white at
//! the alpha `0xAF`, and their glow while the cursor holds an item: green where the slot takes it
//! and the hero may use it, red otherwise (`0xAF00FF00`, `0xAFFF0000`; seen in the original with a
//! potion held, every slot red).
//!
//! The clicks (`0x6B6690`): the left button on a worn item takes it off onto the empty cursor;
//! with an item held, a slot that takes it puts it on with its category's sound (`(9, 5)`), the old
//! item onto the cursor, where the hero may use it, else the hero refuses it by its line
//! (`NOTMYITEM`, `NOTMYITEMLVL`); the right button on a worn item puts it into the grid at its
//! first fit, and on an item of the grid puts it on in the first empty slot that takes it, else
//! the first, the old item into the cell it left; a bridle of the grid, which no slot takes, goes
//! onto the hero's own horse (`riding::PutBridle`, #2316). The worn items are their 3D models
//! centred in their frames, drawn by a camera of their own as the grid's are (`backpack`).
//!
//! The tooltips (#1704, `0x6B7700`): an empty slot's its control's text ([`tips`]), a worn
//! item's its lines at the frame's right (`tooltip`).
//!
//! The hero's fight takes the worn items' values (#1290, `0x5796A0`): its attack, defence,
//! damage, resistances and regeneration made anew with them, its effects, at its level, as its
//! level-up makes them. With them go the bonuses of the items in their sockets (#1661), the
//! ridden horse's bridle (#2316) and what the sets of the pieces worn, held in the hands and
//! carried give (#1727, #1808; `opensacred_rules::set_bonuses`).
//!
//! The hero wears them (#1307, `GrannyWearSequence`): their models on its skeleton, the wings on
//! its back, each taking off its template's item in its slot, a class's default, which comes back
//! as the slot empties (`0x556A30`); the window does not show the defaults. The items in its hands
//! are the weapon sets' (#1271), so that its clips do not change by the window.
//!
//! The rings on its fingers are not drawn, the original showing nothing of them (seen, #1334).

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy::ui_render::prelude::MaterialNode;
use opensacred_rules::equipment::{
    Glow, LEFT_HAND, RIGHT_HAND, Refusal, Wearer, frames, glow, refusal, slot_for, takes,
};
use opensacred_rules::fight::{combat_with, regeneration_with};
use opensacred_rules::{horses, set_bonuses};

use crate::backpack::{self, Matte, cell_under, on_grid};
use crate::bar::{self, UiImages};
use crate::choice::Layer;
use crate::drops::Tables;
use crate::effects::Effects;
use crate::fight::{self, Base, Combat, Experience, Holding, Regenerates, Rules};
use crate::game::AppState;
use crate::hero::Body;
use crate::hero::Hero;
use crate::hud::Pointer;
use crate::inventory::{EQUIPMENT, EquipmentWindow, Shown};
use crate::item_pictures;
use crate::npcs::Retexture;
use crate::pickup::Pack;
use crate::sfx;
use crate::ui_tree::UiName;
use crate::voices::NotMine;

/// The frames' alpha (`0xAF`).
const ALPHA: f32 = 175.0 / 255.0;
/// The render layer of the worn items' models.
const WORN: usize = 12;

/// A slot's frame, of its slot, and its rectangle in the window.
#[derive(Component)]
pub(crate) struct SlotFrame(u8, Rect);

/// The container of the worn items' sockets' icons, over their picture ([`lay_icons`]); remembers
/// the icons last laid out so unrelated `Pack` mutations (such as gold pickups) skip rebuilding.
#[derive(Component, Default)]
struct WornIcons(Option<Vec<(u32, Vec2)>>);

/// The hero as the use's test of an item weighs it (`0x54ABE0`, #2410): its type, its level, its
/// attributes with its items' bonuses and its skills' levels with theirs.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Wearing<'w, 's> {
    hero: Option<Res<'w, Hero>>,
    experience: Res<'w, Experience>,
    arts: Option<Res<'w, crate::arts::HeroArts>>,
    combats: Query<'w, 's, &'static Combat, With<Body>>,
    changed_combats: Query<'w, 's, (), (With<Body>, Changed<Combat>)>,
}

impl Wearing<'_, '_> {
    /// The hero's, none before it is made.
    pub(crate) fn wearer(&self) -> Option<Wearer<'_>> {
        let hero = self.hero.as_deref()?;
        Some(wearer(
            hero.creature,
            self.experience.0.level,
            self.combats.iter().next(),
            self.arts.as_deref(),
        ))
    }

    /// Whether any input to [`Self::wearer`] changed this frame.
    pub(crate) fn is_changed(&self) -> bool {
        self.hero.as_ref().is_some_and(|hero| hero.is_changed())
            || self.experience.is_changed()
            || self.arts.as_ref().is_some_and(|arts| arts.is_changed())
            || !self.changed_combats.is_empty()
    }
}

/// The hero of the type `creature` and the level `level` as the use's test weighs it: its
/// attributes of `combat` (the stats' words `+0x10`…, with its items' bonuses) and its skills of
/// `arts` (`fight::hero_skills`, with theirs); either none where it is missing.
pub(crate) fn wearer<'a>(
    creature: u32,
    level: u32,
    combat: Option<&Combat>,
    arts: Option<&'a crate::arts::HeroArts>,
) -> Wearer<'a> {
    Wearer {
        creature,
        level,
        attributes: combat.map(|combat| combat.0.attributes),
        skills: arts.map(|arts| arts.skills.as_slice()),
    }
}

/// The slot whose frame holds the point `at` of the original's screen, and the frame's rectangle
/// on the screen.
pub(crate) fn under<'a>(
    frames: impl IntoIterator<Item = &'a SlotFrame>,
    at: Vec2,
) -> Option<(u8, Rect)> {
    let local = at - EQUIPMENT.min;
    frames
        .into_iter()
        .find(|frame| frame.1.contains(local))
        .map(|frame| {
            (
                frame.0,
                Rect::from_corners(frame.1.min + EQUIPMENT.min, frame.1.max + EQUIPMENT.min),
            )
        })
}

/// The name of the slot `slot`'s control in the window of the hero's type `creature`, as the
/// original's driver's `ui` gives it (docs/re/inventory.md, §4): the Dwarf's shoulder's its own.
fn control_name(slot: u8, creature: u32) -> Option<&'static str> {
    Some(match slot {
        0 => "UI_EQ_HELMET",
        1 => "UI_EQ_ARMOR",
        2 => "UI_EQ_BELT",
        3 => "UI_EQ_BOOTS",
        4 => "UI_EQ_GLOVE",
        5 => "UI_EQ_ARMS",
        6 => "UI_EQ_AMULET1",
        7 => "UI_EQ_AMULET2",
        8 => "UI_EQ_RING1",
        9 => "UI_EQ_RING2",
        10 => "UI_EQ_RING3",
        11 => "UI_EQ_RING4",
        14 => "UI_EQ_CANON",
        15 if creature == horses::DWARF => "UI_EQ_SHOULDER_R",
        15 => "UI_EQ_SHOULDERR",
        16 => "UI_EQ_GREAVES",
        17 => "UI_EQ_WINGS",
        _ => return None,
    })
}

/// The text of the tooltip of the slot `slot`'s control, which an empty slot shows (the class's
/// builder, as `0x6B97D0`, `0x7327A0`): every class's ring, amulet and shoulder slots one text
/// each, the Dwarf's shoulder control's other name among them.
fn slot_text(slot: u8) -> Option<&'static str> {
    Some(match slot {
        0 => "UI_SLOT_HELMET",
        1 => "UI_SLOT_ARMOR",
        2 => "UI_SLOT_BELT",
        3 => "UI_SLOT_BOOTS",
        4 => "UI_SLOT_GLOVES",
        5 => "UI_SLOT_BRACERS",
        6 | 7 => "UI_SLOT_AMULETT",
        8..=11 => "UI_SLOT_RING",
        14 => "UI_SLOT_CANON",
        15 => "UI_SLOT_SHOULDER",
        16 => "UI_SLOT_GREAVES",
        17 => "UI_SLOT_WINGS",
        _ => return None,
    })
}

/// An empty slot's tooltip (`0x6B7700`): its control's text after the rest, of the style `0x209`
/// centred on the frame's top left (seen: the Seraphim's helmet's and cuirass's), taken away as
/// the pointer leaves it or an item fills it. A worn item's tooltip is the items' (`tooltip`).
fn tips(
    mut commands: Commands,
    time: Res<Time<Real>>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (pack, frames): (Res<Pack>, Query<&SlotFrame>),
    (assets, texts): (Res<AssetServer>, Option<Res<crate::lines::Texts>>),
    tips: Query<Entity, With<crate::tooltip::TipRoot>>,
    mut rest: Local<crate::tooltip::Rest>,
) {
    let under = crate::inventory::screen_point(&pointer, &ui_scale, &windows)
        .and_then(|at| under(frames, at))
        .filter(|&(slot, _)| {
            pack.worn
                .get(usize::from(slot))
                .is_some_and(Option::is_none)
        });
    let (gone, due) = rest.step(under.map(|(slot, _)| u32::from(slot)), time.elapsed_secs());
    if gone {
        for tip in &tips {
            commands.entity(tip).despawn();
        }
    }
    let (Some(_), Some((slot, rect))) = (due, under) else {
        return;
    };
    if let Some(text) = slot_text(slot).and_then(|key| texts.as_deref()?.named(key)) {
        crate::tooltip::spawn_tip(&mut commands, &assets, text, rect.min);
    }
}

/// The worn items' camera, light and models.
#[derive(Component)]
struct Scene;

/// A worn item's model, by its key and its slot.
#[derive(Component)]
struct Model(u32, u8);

/// Gives the equipment window its class's frames as it is made, and the picture that its worn
/// items' camera draws, over them.
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn show(
    mut commands: Commands,
    windows: Query<Entity, Added<EquipmentWindow>>,
    hero: Option<Res<Hero>>,
    (images, assets): (Res<UiImages>, Res<AssetServer>),
    mut targets: ResMut<Assets<Image>>,
    mut layers: ResMut<Assets<Layer>>,
    window: Option<Single<&Window>>,
    olds: Query<Entity, With<Scene>>,
) {
    let Some(hero) = hero else {
        return;
    };
    for equipment in &windows {
        for old in &olds {
            commands.entity(old).despawn();
        }
        for frame in frames(hero.creature) {
            let at = Vec2::new(f32::from(frame.at.0), f32::from(frame.at.1));
            let (mut image, node) = bar::piece(&images, &assets, frame.image, at, Vec2::ZERO);
            let size = match (node.width, node.height) {
                (Val::Px(width), Val::Px(height)) => Vec2::new(width, height),
                _ => Vec2::splat(64.0),
            };
            image.color = Color::srgba(1.0, 1.0, 1.0, ALPHA);
            let child = commands
                .spawn((
                    image,
                    node,
                    SlotFrame(frame.slot, Rect::from_corners(at, at + size)),
                    Pickable::IGNORE,
                ))
                .id();
            if let Some(name) = control_name(frame.slot, hero.creature) {
                commands.entity(child).insert(UiName::new(name));
            }
            commands.entity(equipment).add_child(child);
        }
        // The worn items' picture, of the window's pixels, over the frames.
        let size = EQUIPMENT.size();
        let scale = window
            .as_ref()
            .map_or(1.0, |window| window.height() / bar::SCREEN.y);
        let target = targets.add(item_pictures::target(item_pictures::pixels(size, scale)));
        let picture = commands
            .spawn((
                bar::placed(Vec2::ZERO, size),
                MaterialNode(layers.add(Layer {
                    figures: target.clone(),
                })),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(equipment).add_child(picture);
        let icons = commands
            .spawn((
                WornIcons::default(),
                bar::placed(Vec2::ZERO, size),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(equipment).add_child(icons);
        commands.spawn((
            Scene,
            item_pictures::camera(
                target,
                (item_pictures::WindowPixels::Part(size), size),
                (-4, WORN),
            ),
        ));
    }
}

/// Takes the worn items' camera and models away as the window goes.
fn hide(
    mut commands: Commands,
    windows: Query<(), With<EquipmentWindow>>,
    scenes: Query<Entity, With<Scene>>,
) {
    if !windows.is_empty() {
        return;
    }
    for scene in &scenes {
        commands.entity(scene).despawn();
    }
}

/// Lays the worn items' models out in their frames as the pack holds them: each centred in its
/// frame, turned by its type's pose.
fn lay_out(
    mut commands: Commands,
    pack: Res<Pack>,
    (tables, assets): (Option<Res<Tables>>, Res<AssetServer>),
    frames: Query<&SlotFrame>,
    models: Query<(Entity, &Model)>,
    camera: Query<(), (With<Scene>, With<Camera>)>,
) {
    let (Some(tables), false) = (tables, camera.is_empty()) else {
        return;
    };
    let worn: Vec<(u32, u8, u32)> = pack
        .worn
        .iter()
        .enumerate()
        .filter_map(|(slot, worn)| {
            let (key, dropped) = worn.as_ref()?;
            Some((*key, u8::try_from(slot).ok()?, dropped.item))
        })
        .collect();
    for (entity, model) in &models {
        if !worn
            .iter()
            .any(|&(key, slot, _)| key == model.0 && slot == model.1)
        {
            commands.entity(entity).despawn();
        }
    }
    for (key, slot, item) in worn {
        if models
            .iter()
            .any(|(_, model)| model.0 == key && model.1 == slot)
        {
            continue;
        }
        let Some(frame) = frames.iter().find(|frame| frame.0 == slot) else {
            continue;
        };
        let Some((model, texture, pose)) = tables.look(item) else {
            continue;
        };
        let centre = frame.1.center();
        // The pose about the model's origin, its rectangle's centre at the frame's.
        let placed = Transform::from_xyz(
            centre.x - backpack::CELL / 2.0,
            -(centre.y - backpack::CELL / 2.0),
            0.0,
        ) * backpack::placement((0, 0), (1, 1), pose);
        let mut entity = commands.spawn((
            Scene,
            Model(key, slot),
            Matte,
            crate::models::scene(&assets, model),
            placed,
            RenderLayers::layer(WORN),
            DespawnOnExit(AppState::InGame),
        ));
        if let Some(texture) = texture {
            entity.insert(Retexture::load(&assets, texture));
        }
    }
}

/// Lays the worn items' sockets' icons in their frames anew as the window shows or the pack
/// changes: each as a grid's item's along its frame's bottom from its left (§4,
/// `backpack::spawn_item_icons`; seen at a worn helmet's frame's bottom left, #3096).
fn lay_icons(
    mut commands: Commands,
    pack: Res<Pack>,
    (tables, images, assets): (Option<Res<Tables>>, Res<UiImages>, Res<AssetServer>),
    frames: Query<&SlotFrame>,
    mut icons: Query<(Entity, &mut WornIcons)>,
) {
    let Some(tables) = tables else {
        return;
    };
    for (container, mut state) in &mut icons {
        if !(state.is_added() || pack.is_changed()) {
            continue;
        }
        let mut next = Vec::new();
        for (slot, worn) in (0_u8..).zip(&pack.worn) {
            let Some((_, dropped)) = worn else {
                continue;
            };
            let Some(frame) = frames.iter().find(|frame| frame.0 == slot) else {
                continue;
            };
            let kinds = tables.own_values(dropped).sockets;
            next.extend(backpack::item_icons(dropped, kinds, frame.1, |index| {
                images.size(index)
            }));
        }
        if state.0.as_deref() == Some(next.as_slice()) {
            continue;
        }
        commands.entity(container).despawn_children();
        for &(index, at) in &next {
            let icon = commands
                .spawn((
                    crate::bar::piece(&images, &assets, index, at, Vec2::ZERO),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(container).add_child(icon);
        }
        state.0 = Some(next);
    }
}

/// Tints each frame by its glow for the item the cursor holds, as the hero may use it.
fn tint(
    pack: Res<Pack>,
    wearing: Wearing,
    (rules, tables): (Res<Rules>, Option<Res<Tables>>),
    mut frames: Query<(&SlotFrame, &mut ImageNode)>,
) {
    let Some(wearer) = wearing.wearer() else {
        return;
    };
    let asks = pack
        .held
        .as_ref()
        .zip(tables.as_deref())
        .map(|(held, tables)| tables.asks(&held.dropped, &rules));
    for (frame, mut image) in &mut frames {
        let wanted = match glow(frame.0, asks.as_ref(), &wearer) {
            Glow::White => Color::srgba(1.0, 1.0, 1.0, ALPHA),
            Glow::Green => Color::srgba(0.0, 1.0, 0.0, ALPHA),
            Glow::Red => Color::srgba(1.0, 0.0, 0.0, ALPHA),
        };
        if image.color != wanted {
            image.color = wanted;
        }
    }
}

/// The clicks on the equipment window and the right button on the grid (`0x6B6690`, the UI event
/// `0x2C`).
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn click(
    (shown, page): (Res<Shown>, Res<crate::inventory::Page>),
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, ui_scale): (Res<Pointer>, Res<UiScale>),
    windows: Query<&Window>,
    mut pack: ResMut<Pack>,
    (wearing, rules, tables): (Wearing, Res<Rules>, Option<Res<Tables>>),
    frames: Query<&SlotFrame>,
    (mut sounds, mut refusals, mut bridles): (
        MessageWriter<sfx::Play>,
        MessageWriter<NotMine>,
        MessageWriter<crate::riding::PutBridle>,
    ),
) {
    let (left, right) = (
        buttons.just_pressed(MouseButton::Left),
        buttons.just_pressed(MouseButton::Right),
    );
    let (true, true, Some(wearer), Some(tables)) =
        (shown.0, left || right, wearing.wearer(), tables)
    else {
        return;
    };
    let size = |item: u32| tables.size(item);
    let put = |sounds: &mut MessageWriter<sfx::Play>, item: u32| {
        let (id, rate) = crate::held::put_sound(tables.category(item));
        sounds.write(sfx::Play {
            sound: sfx::Of::Id(id),
            at: None,
            rate,
        });
    };
    // The right button on an item of the grid puts it on, the cursor empty; a bridle, which no
    // slot takes, goes onto the hero's own horse where the hero may use it (`0x6C0D96`).
    if right
        && pack.held.is_none()
        && let Some(cell) = on_grid(&pointer, &ui_scale, &windows, &page).and_then(cell_under)
    {
        let Some(&placed) = pack.grid.at(cell) else {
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
        let asks = tables.asks(&dropped, &rules);
        let slot = slot_for(asks.category, |slot| {
            pack.worn
                .get(usize::from(slot))
                .is_some_and(Option::is_none)
                && frames.iter().any(|frame| frame.0 == slot)
        });
        if slot.is_none() && asks.category == crate::riding::BRIDLES {
            match refusal(&wearer, &asks) {
                Some(why) => {
                    refusals.write(NotMine {
                        level: why == Refusal::Level,
                    });
                }
                None => {
                    bridles.write(crate::riding::PutBridle(placed.key));
                }
            }
            return;
        }
        let Some(slot) = slot else {
            return;
        };
        if let Some(why) = refusal(&wearer, &asks) {
            debug!("equipment: {} refused: {why:?}", dropped.item);
            refusals.write(NotMine {
                level: why == Refusal::Level,
            });
            return;
        }
        let old_size = pack
            .worn
            .get(usize::from(slot))
            .cloned()
            .flatten()
            .map_or((1, 1), |(_, old)| size(old.item));
        if pack.wear(placed.key, slot, old_size) {
            debug!("equipment: {} put on in {slot}", dropped.item);
            put(&mut sounds, dropped.item);
        }
        return;
    }
    // A click on a slot of the window.
    let Some(at) = crate::inventory::screen_point(&pointer, &ui_scale, &windows) else {
        return;
    };
    let Some((slot, _)) = under(frames, at) else {
        return;
    };
    let worn = pack.worn.get(usize::from(slot)).cloned().flatten();
    if right {
        if let Some((_, dropped)) = worn
            && pack.unwear(slot, size(dropped.item))
        {
            debug!("equipment: {} taken off into the grid", dropped.item);
        }
        return;
    }
    let Some(held) = pack.held.clone() else {
        if let Some((_, dropped)) = worn
            && pack.take_off(slot, size(dropped.item))
        {
            debug!("equipment: {} taken off onto the cursor", dropped.item);
        }
        return;
    };
    let asks = tables.asks(&held.dropped, &rules);
    if let Some(why) = refusal(&wearer, &asks) {
        debug!("equipment: {} refused: {why:?}", held.dropped.item);
        refusals.write(NotMine {
            level: why == Refusal::Level,
        });
        return;
    }
    if !takes(slot, asks.category) {
        return;
    }
    let old_size = worn.map_or((1, 1), |(_, old)| size(old.item));
    if pack.put_on(slot, old_size) {
        debug!("equipment: {} put on in {slot}", held.dropped.item);
        put(&mut sounds, held.dropped.item);
    }
}

/// What the command `wear` does (#4110).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dress {
    /// Lists what the hero holds and wears.
    List,
    /// Puts an item of the type `item` on, in the slot `slot` or in its own.
    On { item: u32, slot: Option<u8> },
    /// Takes the item worn in the slot off into the backpack.
    Off(u8),
}

/// The command `wear` (#4110), as the original's driver's (#973): an item of a type as
/// `item --plain` makes it ([`Tables::plain`]) put on in the slot asked where the class has it
/// and it takes the item, else in a hand of the selected weapon set ([`hold`]) for a weapon or a
/// shield (`opensacred_rules::equipment::first_hand`, #5807) or in the slot that the right button
/// sends it to from the grid ([`slot_for`]), the class's and the level's refusals kept and what
/// the slot held put into the backpack, a hand's slot asked filling the selected weapon set
/// ([`hold`]); or the item of a slot put into the backpack ([`unhold`] of a hand). Its lines tell
/// what it did, then what the hero holds and wears by the original's slots ([`dressed`]).
pub(crate) fn dress_by_command(
    In(dress): In<Dress>,
    mut pack: ResMut<Pack>,
    (wearing, rules, tables): (Wearing, Res<Rules>, Option<Res<Tables>>),
    mut weapon_sets: Option<ResMut<crate::sets::WeaponSets>>,
) -> Result<Wear, String> {
    let tables = tables.ok_or("the items' tables are not read yet")?;
    let wearer = wearing.wearer().ok_or("no hero")?;
    let class: Vec<u8> = frames(wearer.creature)
        .iter()
        .map(|frame| frame.slot)
        .collect();
    let worn = |pack: &Pack, slot: u8| pack.worn.get(usize::from(slot)).cloned().flatten();
    let mut lines = Vec::new();
    match dress {
        Dress::List => {}
        Dress::On {
            item,
            slot: Some(slot @ (LEFT_HAND | RIGHT_HAND)),
        } => {
            let sets = weapon_sets.as_deref_mut().ok_or("no weapon sets")?;
            lines.extend(hold(
                sets,
                &mut pack,
                &tables,
                (&wearer, &rules),
                item,
                slot,
            )?);
        }
        Dress::Off(slot @ (LEFT_HAND | RIGHT_HAND)) => {
            let sets = weapon_sets.as_deref_mut().ok_or("no weapon sets")?;
            lines.extend(unhold(sets, &mut pack, &tables, slot)?);
        }
        Dress::Off(slot) => {
            let (key, old) =
                worn(&pack, slot).ok_or_else(|| format!("slot {slot} holds nothing"))?;
            if !pack.unwear(slot, tables.size(old.item)) {
                return Err(format!(
                    "no room in the backpack for {key} type {}",
                    old.item
                ));
            }
            lines.push(format!(
                "took {key} type {} off slot {slot} into the backpack",
                old.item
            ));
        }
        Dress::On { item, slot } => {
            let dropped = tables
                .plain(item)
                .ok_or_else(|| format!("item {item} is not in the items' table"))?;
            let asks = tables.asks(&dropped, &rules);
            if slot.is_none()
                && let Some(hand) =
                    opensacred_rules::equipment::first_hand(asks.category, asks.kind, item)
            {
                let sets = weapon_sets.as_deref_mut().ok_or("no weapon sets")?;
                lines.extend(hold(
                    sets,
                    &mut pack,
                    &tables,
                    (&wearer, &rules),
                    item,
                    hand,
                )?);
            } else {
                let fits = |slot: u8| class.contains(&slot) && takes(slot, asks.category);
                let slot = match slot {
                    Some(slot) if fits(slot) => slot,
                    Some(slot) => {
                        return Err(format!("slot {slot} of the class takes no item {item}"));
                    }
                    None => slot_for(asks.category, |slot| {
                        class.contains(&slot) && worn(&pack, slot).is_none()
                    })
                    .filter(|&slot| fits(slot))
                    .ok_or_else(|| format!("no slot of the class takes item {item}"))?,
                };
                if let Some(why) = refusal(&wearer, &asks) {
                    return Err(format!("the hero may not use item {item}: {why:?}"));
                }
                if let Some((key, old)) = worn(&pack, slot) {
                    if !pack.unwear(slot, tables.size(old.item)) {
                        return Err(format!(
                            "no room in the backpack for {key} type {}",
                            old.item
                        ));
                    }
                    lines.push(format!(
                        "took {key} type {} off slot {slot} into the backpack",
                        old.item
                    ));
                }
                if !pack.wear_picked(dropped, slot) {
                    return Err(format!("slot {slot} takes nothing"));
                }
                if let Some((key, _)) = worn(&pack, slot) {
                    lines.push(format!("put {key} type {item} into slot {slot}"));
                }
            }
        }
    }
    Ok(Wear {
        did: lines,
        worn: dressed(&pack, weapon_sets.as_deref()),
    })
}

/// What the command `wear` did and what the hero then holds and wears.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Wear {
    /// A line each of what it did: the items taken off and put on.
    pub did: Vec<String>,
    /// What the hero holds and wears by the original's slots ([`dressed`]).
    pub worn: Vec<Dressed>,
}

impl Wear {
    /// Its lines: what it did, then a line each of what the hero holds and wears, or that it
    /// wears nothing.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = self.did.clone();
        if self.worn.is_empty() {
            lines.push("nothing worn".to_owned());
        }
        lines.extend(self.worn.iter().map(Dressed::line));
        lines
    }

    /// Its JSON, of the values of its lines ([`Self::lines`]).
    pub fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "did": self.did,
            "worn": self.worn.iter().map(Dressed::json).collect::<Vec<_>>(),
        })
    }
}

/// An item that the hero holds or wears in one of the original's slots, as `wear` lists it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Dressed {
    /// The original's slot, 0 to 18.
    pub slot: u8,
    /// Its key in the pack, none for the selected weapon set's half held.
    pub key: Option<u32>,
    /// Its type.
    pub item: u32,
}

impl Dressed {
    /// Its line, as the original's driver's `wear` prints it: `slot N: KEY type T`, or
    /// `slot N: held type T` for a weapon set's half.
    pub fn line(&self) -> String {
        match self.key {
            Some(key) => format!("slot {}: {key} type {}", self.slot, self.item),
            None => format!("slot {}: held type {}", self.slot, self.item),
        }
    }

    /// Its JSON, of the values of its line ([`Self::line`]).
    pub fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "slot": self.slot,
            "key": self.key,
            "held": self.key.is_none(),
            "type": self.item,
        })
    }
}

/// The command `wear`'s item of the type `item` put into the hand `slot` (#5063): the selected
/// weapon set's half of that hand tried first, else the other, by the sets' rule as a drop on
/// the bar puts it ([`crate::sets::dropped_into`]), the class's and the level's refusals kept
/// and the item it replaced put into the backpack. The hero's arms take it at the next frame.
fn hold(
    sets: &mut crate::sets::WeaponSets,
    pack: &mut Pack,
    tables: &Tables,
    (wearer, rules): (&Wearer, &Rules),
    item: u32,
    slot: u8,
) -> Result<Vec<String>, String> {
    let dropped = tables
        .plain(item)
        .ok_or_else(|| format!("item {item} is not in the items' table"))?;
    if let Some(why) = refusal(wearer, &tables.asks(&dropped, rules)) {
        return Err(format!("the hero may not use item {item}: {why:?}"));
    }
    let selected = sets.selected;
    let halves = sets.halves.get(selected).ok_or("no weapon set selected")?;
    let half = usize::from(slot - LEFT_HAND);
    let (made, replaced) =
        crate::sets::dropped_into(tables, halves, half, dropped, wearer.two_weapons()).ok_or_else(
            || format!("neither hand takes item {item} beside what they hold (--off 12, --off 13)"),
        )?;
    let mut lines = Vec::new();
    if let Some(replaced) = replaced {
        if !pack.take(replaced.clone(), tables.size(replaced.item)) {
            return Err(format!(
                "no room in the backpack for type {}",
                replaced.item
            ));
        }
        lines.push(format!(
            "took type {} out of the hands into the backpack",
            replaced.item
        ));
    }
    sets.halves[selected] = made;
    lines.push(format!(
        "put type {item} into the hands of the set {}",
        selected + 1
    ));
    Ok(lines)
}

/// The command `wear --off`'s hand `slot` emptied into the backpack (#5063): its item taken out
/// of the selected weapon set ([`crate::sets::taken_out`]).
fn unhold(
    sets: &mut crate::sets::WeaponSets,
    pack: &mut Pack,
    tables: &Tables,
    slot: u8,
) -> Result<Vec<String>, String> {
    let selected = sets.selected;
    let halves = sets.halves.get(selected).ok_or("no weapon set selected")?;
    let (left, taken) = crate::sets::taken_out(tables, halves, usize::from(slot - LEFT_HAND))
        .ok_or_else(|| format!("slot {slot} holds nothing"))?;
    if !pack.take(taken.clone(), tables.size(taken.item)) {
        return Err(format!("no room in the backpack for type {}", taken.item));
    }
    sets.halves[selected] = left;
    Ok(vec![format!(
        "took type {} out of slot {slot} into the backpack",
        taken.item
    )])
}

/// What the hero holds and wears by the original's slots 0 to 18 (docs/re/equipment.md): each
/// item worn in the window by its key in the pack, and the selected weapon set's halves held,
/// the left hand's in 12 and the right's in 13.
fn dressed(pack: &Pack, weapon_sets: Option<&crate::sets::WeaponSets>) -> Vec<Dressed> {
    let hands = weapon_sets.and_then(|sets| sets.halves.get(sets.selected));
    (0_u8..)
        .zip(&pack.worn)
        .filter_map(|(slot, worn)| {
            let (key, item) = match (slot, worn, hands) {
                (_, Some((key, dropped)), _) => (Some(*key), dropped.item),
                (12 | 13, None, Some(hands)) => {
                    (None, hands.get(usize::from(slot - 12))?.as_ref()?.item)
                }
                _ => return None,
            };
            Some(Dressed { slot, key, item })
        })
        .collect()
}

/// Makes the hero's fight anew at once with the items it wears ([`refit`]), as the next frame
/// would, so that a command's `stats` tell them (#4110).
pub(crate) fn refit_now(world: &mut World) -> Result<(), String> {
    world.run_system_cached(refit).map_err(|e| e.to_string())
}

/// The values of the items that the hero wears in the window (#1290), the last of its
/// `Holding`'s items, after those of its arms: what a change of its arms keeps (`arsenal`).
#[derive(Component, Clone, Debug, Default)]
pub struct Worn(pub Vec<fight::ItemValues>);

/// Makes the hero's fight anew as the items it wears in the window change (`0x5796A0`): its
/// arms' items and the worn ones' values, its effects, at its level.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn refit(
    mut commands: Commands,
    pack: Res<Pack>,
    (experience, rules, tables): (Res<Experience>, Res<Rules>, Option<Res<Tables>>),
    (weapon_sets, difficulty): (
        Option<Res<crate::sets::WeaponSets>>,
        Option<Res<crate::game::Difficulty>>,
    ),
    mut hero: Option<ResMut<Hero>>,
    mut heroes: Query<
        (
            Entity,
            &Base,
            &mut Holding,
            &mut Combat,
            &mut Regenerates,
            Option<&Effects>,
            Option<&Worn>,
            Option<&crate::riding::Seat>,
        ),
        With<Body>,
    >,
    (bridles, mut seen, mut carried, mut scratch): (
        Query<&crate::riding::Bridle>,
        Local<Vec<(u32, usize)>>,
        Local<Vec<u32>>,
        Local<Vec<(u32, usize)>>,
    ),
) {
    let Some(tables) = tables else {
        return;
    };
    // The Vampiress by night, her type 7, whose set 42 raises every art she holds; her change of
    // form makes her values anew, as the original's (#2930).
    let night = hero
        .as_deref()
        .is_some_and(|hero| hero.creature == opensacred_rules::arts::VAMPIRESS_BY_NIGHT);
    // The ridden horse (`0x552660`), its slot 0, its bridle, the first of the rider's items.
    let ridden = heroes.iter().next().and_then(|(.., seat)| match seat {
        Some(&crate::riding::Seat::Riding { horse, .. }) => Some(horse),
        _ => None,
    });
    let bridle = ridden
        .and_then(|horse| bridles.get(horse).ok())
        .map(|bridle| &bridle.0);
    // The items in the hands, the selected weapon set's halves, whose sets count (#1727).
    let hands_iter = || {
        weapon_sets
            .as_deref()
            .and_then(|sets| sets.halves.get(sets.selected))
            .into_iter()
            .flat_map(|halves| halves.iter().flatten())
    };
    // Set 23's statues carried in the pack, each once (`0x57AD5B`, #1808).
    carried.clear();
    carried.extend(
        pack.items
            .iter()
            .map(|(_, d)| d.item)
            .chain(pack.quest.iter().map(|d| d.item))
            .filter(|item| set_bonuses::CARRIED.contains(item)),
    );
    carried.sort_unstable();
    carried.dedup();
    // The worn items by their keys and their sockets filled, the hands' items, the statues
    // carried, the ridden horse's bridle and the ride itself, which a change of any makes anew.
    scratch.clear();
    scratch.extend(
        pack.worn
            .iter()
            .flatten()
            .map(|(key, d)| (*key, d.socketed.len()))
            .chain(hands_iter().map(|d| (d.item, usize::MAX - d.socketed.len())))
            .chain(carried.iter().map(|&item| (item, usize::MAX - 1)))
            .chain(bridle.iter().map(|d| (d.item, usize::MAX - 2)))
            .chain(ridden.map(|_| (0, usize::MAX - 3)))
            .chain(night.then_some((0, usize::MAX - 4))),
    );
    if *seen == *scratch {
        return;
    }
    // What the sets of the pieces worn and held give the hero, the items in their sockets pieces
    // too, and the sets whose sockets they fill (`0x5796A0`'s item loop, `0x5711F0`,
    // `0x571710`; #2813).
    let set_of = |item: u32| tables.set_of(item).unwrap_or(0);
    let items = bridle
        .into_iter()
        .chain(pack.worn.iter().flatten().map(|(_, d)| d))
        .chain(hands_iter())
        .map(|d| {
            let sockets: Vec<(u32, u8)> = d
                .socketed
                .iter()
                .map(|socket| (socket.item.item, set_of(socket.item.item)))
                .collect();
            ((d.item, set_of(d.item)), sockets)
        })
        .chain(
            carried
                .iter()
                .map(|&item| ((item, set_of(item)), Vec::new())),
        );
    let difficulty = difficulty.map(|d| d.0).unwrap_or_default();
    let mut set_stats = set_bonuses::stats(&set_bonuses::Worn::of_items(items), difficulty, night);
    // The dominance bonus of the items themselves (`0x57A1A7`, #2931): the ridden horse's bridle,
    // the worn ones and those in the hands, each with what its sockets' items add to it.
    let own: Vec<fight::ItemValues> = bridle
        .into_iter()
        .chain(pack.worn.iter().flatten().map(|(_, d)| d))
        .chain(hands_iter())
        .map(|d| tables.values(d))
        .collect();
    set_stats.dominance = set_bonuses::dominance(&own);
    for (entity, base, mut holding, mut combat, mut regenerates, effects, old, _) in &mut heroes {
        // Each item's values with its sockets', then the bonus slots of the items in its
        // sockets, as the stats take each item's record and then theirs (`0x5796A0`, #1661);
        // the ridden horse's bridle first, its slot −1.
        // Each item's level its tooltip's, its own raised to its sockets', by which the speeds
        // fall; its sockets' bonus slots of none (#3080).
        let (values, levels): (Vec<fight::ItemValues>, Vec<u32>) = bridle
            .into_iter()
            .chain(pack.worn.iter().flatten().map(|(_, d)| d))
            .flat_map(|d| {
                std::iter::once((tables.values(d), tables.item_level(d, &rules.0)))
                    .chain(opensacred_rules::smith::bonuses(&d.socketed).map(|values| (values, 0)))
            })
            .unzip();
        let mut holds = holding.0.clone();
        let arms = holds
            .items
            .len()
            .saturating_sub(old.map_or(0, |old| old.0.len()));
        holds.items.truncate(arms);
        holds.items.extend(values.iter().cloned());
        // The levels by the items' places: those of the arms' part worked out (0).
        holds.levels = std::iter::repeat_n(0, arms).chain(levels).collect();
        holds.sets = set_stats.clone();
        holds.mounted = ridden.is_some();
        commands.entity(entity).insert(Worn(values));
        let level = experience.level;
        let skills = fight::hero_skills(base, level, &holds);
        let list = effects.map(Effects::list).unwrap_or_default();
        *combat = Combat(combat_with(
            base,
            level,
            holds.clone(),
            &skills,
            &list,
            &rules,
        ));
        regenerates.value = regeneration_with(base, level, &skills, &list, &rules);
        holding.0 = holds;
        if let Some(hero) = hero.as_mut() {
            hero.set_pace(combat.pace_factor_for(base.id, &list, &rules));
        }
        info!(
            "equipment: the hero wears {} items: attack {:.2}, defence {:.2}, resistances {:?}",
            scratch.len(),
            combat.attack,
            combat.defence,
            combat.resistance
        );
    }
    seen.clone_from(&scratch);
}

/// Whether the hero shows the item worn in the slot `slot` of its equipment (#1307): those of
/// the slots 0 to 7 and 14 to 16 on its skeleton, the amulets of 6 and 7 among them (#1334), and
/// the wings of 17 on its back; the rings (8 to 11), which the original carries on its fingers,
/// not.
fn shows(slot: u8) -> bool {
    matches!(slot, 0..=7 | 14..=17)
}

/// Dresses the hero in the items it wears in the window as they change (#1307): each one's model
/// and texture on it ([`shows`]), its template's items in their slots taken off and given back
/// as the slots empty, as the classes' defaults are (`0x556A30`).
fn dress(
    pack: Res<Pack>,
    tables: Option<Res<Tables>>,
    hero: Option<ResMut<Hero>>,
    assets: Res<AssetServer>,
    mut seen: Local<Vec<(u8, u32)>>,
) {
    let (Some(tables), Some(mut hero)) = (tables, hero) else {
        return;
    };
    let worn: Vec<(u8, u32)> = pack
        .worn
        .iter()
        .zip(0u8..)
        .filter(|&(_, slot)| shows(slot))
        .filter_map(|(worn, slot)| Some((slot, worn.as_ref()?.1.item)))
        .collect();
    if *seen == worn {
        return;
    }
    let wears = worn
        .iter()
        .filter_map(|&(slot, item)| {
            let (model, texture, _) = tables.look(item)?;
            Some(crate::npcs::Held::worn(
                slot,
                item,
                model.to_owned(),
                texture.map(str::to_owned),
            ))
        })
        .collect();
    debug!("equipment: the hero is dressed in {worn:?}");
    hero.dress(wears, &assets);
    *seen = worn;
}

/// The equipment window's slots.
pub struct EquipmentPlugin;

impl Plugin for EquipmentPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                (show, hide, click, lay_out, lay_icons, tint)
                    .chain()
                    .after(crate::inventory::Opened)
                    .before(backpack::layer),
                (refit, dress).after(click),
                tips.after(click),
            )
                .run_if(in_state(AppState::InGame)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_classs_slot_has_its_text_and_is_found_on_the_screen() {
        for hero in 1..=9 {
            assert!(
                frames(hero)
                    .iter()
                    .all(|frame| slot_text(frame.slot).is_some())
            );
        }
        assert_eq!(slot_text(12), None);
        assert_eq!(slot_text(10), Some("UI_SLOT_RING"));
        // The Seraphim's helmet at (96, 6) of the window, 64 × 64.
        let helmet = SlotFrame(0, Rect::new(96.0, 6.0, 160.0, 70.0));
        let rect = Rect::new(752.0, 394.0, 816.0, 458.0);
        assert_eq!(under([&helmet], Vec2::new(784.0, 425.0)), Some((0, rect)));
        assert_eq!(under([&helmet], Vec2::new(700.0, 425.0)), None);
    }

    #[test]
    fn the_hero_shows_the_worn_slots_and_the_amulets_but_not_the_rings() {
        assert!((0..=7).all(shows) && (14..=17).all(shows));
        assert!(!(8..=13).any(shows) && !shows(18));
    }

    fn plain(item: u32) -> opensacred_rules::drops::Dropped {
        opensacred_rules::drops::Dropped {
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

    #[test]
    fn the_listing_tells_the_worn_items_by_their_keys_and_the_hands_by_the_set() {
        let mut pack = Pack::default();
        let listed = |pack: &Pack, sets| {
            Wear {
                did: Vec::new(),
                worn: dressed(pack, sets),
            }
            .lines()
        };
        assert_eq!(listed(&pack, None), ["nothing worn"]);
        assert!(pack.wear_picked(plain(3847), 1));
        let mut sets = crate::sets::WeaponSets {
            selected: 1,
            ..Default::default()
        };
        sets.halves[0][0] = Some(plain(7902));
        sets.halves[1][1] = Some(plain(7900));
        assert_eq!(
            listed(&pack, Some(&sets)),
            ["slot 1: 0 type 3847", "slot 13: held type 7900"]
        );
        let wear = Wear {
            did: vec!["put 0 type 3847 into slot 1".into()],
            worn: dressed(&pack, Some(&sets)),
        };
        assert_eq!(
            wear.json(),
            serde_json::json!({
                "did": ["put 0 type 3847 into slot 1"],
                "worn": [
                    { "slot": 1, "key": 0, "held": false, "type": 3847 },
                    { "slot": 13, "key": null, "held": true, "type": 7900 },
                ],
            })
        );
    }

    #[test]
    fn wear_without_a_slot_puts_weapons_and_shields_into_the_selected_weapon_set() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(Pack::default());
        world.insert_resource(Rules::default());
        world.insert_resource(Experience::default());
        world.insert_resource(crate::sets::WeaponSets::default());
        world.insert_resource(
            Tables::of_items(&[
                (1853, 5, 0),  // musket (kind 14)
                (1855, 5, 0),  // pistol (kind 13)
                (1204, 13, 0), // shield
                (7909, 5, 0),  // one-handed weapon (kind 1)
            ])
            .with_weapon_kinds(&[(1853, 14), (1855, 13), (7909, 1)]),
        );
        let mut hero = crate::hero::Hero::new(
            String::new(),
            [String::new(), String::new(), String::new()],
            Vec3::ZERO,
        );
        hero.creature = 8;
        world.insert_resource(hero);
        let wear = |world: &mut World, item| {
            world
                .run_system_once_with(dress_by_command, Dress::On { item, slot: None })
                .unwrap()
        };
        let musket = wear(&mut world, 1853).expect("wear 1853 without --slot succeeds");
        assert_eq!(
            musket.worn,
            [Dressed {
                slot: RIGHT_HAND,
                key: None,
                item: 1853,
            }]
        );
        let shield = wear(&mut world, 1204).expect("wear 1204 without --slot replaces musket");
        assert_eq!(
            shield.worn,
            [Dressed {
                slot: LEFT_HAND,
                key: None,
                item: 1204,
            }]
        );
        let pistol = wear(&mut world, 1855).expect("wear 1855 without --slot goes into right hand");
        assert_eq!(
            pistol.worn,
            [
                Dressed {
                    slot: LEFT_HAND,
                    key: None,
                    item: 1204,
                },
                Dressed {
                    slot: RIGHT_HAND,
                    key: None,
                    item: 1855,
                },
            ]
        );
        let sword = wear(&mut world, 7909).expect("wear 7909 without --slot replaces right hand");
        assert_eq!(
            sword.worn,
            [
                Dressed {
                    slot: LEFT_HAND,
                    key: None,
                    item: 1204,
                },
                Dressed {
                    slot: RIGHT_HAND,
                    key: None,
                    item: 7909,
                },
            ]
        );
    }
}
