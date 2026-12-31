//! The taskbar's five weapon sets (#1347; docs/re/inventory.md, §5, and docs/re/interface.md,
//! "The bar"): two halves each, the left hand's and the right's (the inventory's entry from
//! `+0xC18`, `0x5D8700`), a new game's first holding the template's items in the hero's hands as
//! the templates keep them (docs/02 §9), the first selected.
//!
//! Each slot that the hero's level opens draws its set's two items as their 3D models in its orb
//! (`0x6E29E0`), over its ring: each model's origin at the slot's corner plus its type's offsets
//! (`0x434480`, `drops::Tables::in_slot`), 8 pixels apart either way where both halves hold a
//! weapon (`0x427A40`), at the scale 1.0 and turned by its backpack's pose, as the grid draws its
//! items (`0x40E9C0`, `backpack`); a camera of their own draws them into a picture over the bar's
//! left slots.
//!
//! A click on a shown slot, the cursor empty, or the keys 1 to 5 choose its set (`0x6E1690`,
//! #1348): the slot takes the selected orb and ring, and the set's items go into the hero's hands
//! (`sdk_EQUIP` of the slots 12 and 13), its arms made anew with them (`arsenal::Maker`): their
//! models, the clips of their class, its values and its weapons' sounds; a change of the class
//! stops the hero (`0x54E6D0`). A set of nothing leaves its hands empty. The Gladiator's 1013
//! takes the item it hurls out of the selected set's half (`0x556A30`, `hurled`, #4029): his
//! arms made anew without it and he not stopped, the half empty until an item goes in again, as
//! the bar's draw keeps the selected set to the hands (`0x6E29E0`).
//!
//! The inventory open, a click on a slot takes an item out of its set or puts the held one in by
//! the sets' rule (`0x6E09C0`), a second one-handed weapon into the left hand where the hero has
//! the skill of two weapons (`Wearer::two_weapons`, #2723).

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy::ui_render::prelude::MaterialNode;
use opensacred_data::heroes::Worn;
use opensacred_rules::drops::{Dropped, Kind};
use opensacred_rules::equipment::Wearer;
use opensacred_rules::sets as rule;

use crate::backpack::{self, Matte};
use crate::bar::{self, BarRoot};
use crate::choice::Layer;
use crate::drops::Tables;
use crate::fight;
use crate::fixed_step::LoadTracked as _;
use crate::game::AppState;
use crate::item_pictures::{self, WindowPixels};
use crate::npcs::Retexture;

/// The weapon sets, and the halves of each.
pub const SETS: usize = 5;
const HALVES: usize = 2;
/// The part of the original's screen that the sets' models are drawn in: the left slots, and
/// room above and below them for a long weapon, which overhangs its orb (seen: the Seraphim's
/// sword).
const AREA: Rect = Rect {
    min: Vec2::new(0.0, 640.0),
    max: Vec2::new(400.0, 768.0),
};
/// The render layer of the sets' models.
const MODELS: usize = 13;
/// How far apart the two halves' weapons are drawn (`0x6E29E0`).
const APART: f32 = 8.0;
/// How far toward the camera the right hand's model lies and away from it the left's, so that
/// the right's is drawn over the left's as the original draws them, one after the other (seen:
/// the Vampiress's sword over her shield).
const DEPTH: f32 = 500.0;
/// The weapons' category (`items.pak +0x2E`, `0x427A40`).
const WEAPON: u8 = 5;

/// The template's items in the hero's hands at a new game's start, its left hand's and its
/// right's, which `game` reads with the template.
#[derive(Resource, Default, Clone, Debug)]
pub struct Starting(pub [Option<Worn>; HALVES]);

/// The hero's weapon sets: each set's two halves, the left hand's and the right's, and the set
/// selected (`0x5D9BA0(0)`).
#[derive(Resource, Default, Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct WeaponSets {
    pub halves: [[Option<Dropped>; HALVES]; SETS],
    #[serde(with = "crate::saves::fixed::index")]
    pub selected: usize,
}

impl WeaponSets {
    /// Whether the Gladiator's 1013 finds what to hurl as it starts (`0x5031C6`): the item in
    /// his right hand, else in his left where the right is empty, a weapon (`0x427A40`), of the
    /// items' categories `category`; else it ends at once (`0x4FF82E`).
    pub fn hurls(&self, category: impl Fn(u32) -> u8) -> bool {
        self.halves.get(self.selected).is_some_and(|[left, right]| {
            right
                .as_ref()
                .or(left.as_ref())
                .is_some_and(|item| category(item.item) == WEAPON)
        })
    }

    /// The selected set's half whose item the Gladiator's 1013 hurls (`0x501D39`): the left
    /// hand's, whatever it holds, a shield too, else the right's (seen 2026-12-01, #4029).
    fn hurled_half(&self) -> Option<usize> {
        let hands = self.halves.get(self.selected)?;
        (0..HALVES).find(|&half| hands[half].is_some())
    }

    /// The item that the Gladiator's 1013 would hurl ([`Self::hurled_half`]).
    pub fn hurled(&self) -> Option<&Dropped> {
        let half = self.hurled_half()?;
        self.halves.get(self.selected)?[half].as_ref()
    }

    /// Takes the item that the Gladiator's 1013 hurls out of his hand (`0x556A30`, #4029): the
    /// selected set's half left empty, as the bar's draw empties it after the hand (`0x6E29E0`).
    pub fn hurl(&mut self) -> Option<Dropped> {
        let half = self.hurled_half()?;
        self.halves.get_mut(self.selected)?[half].take()
    }
}

/// Weapon-sets lock (`+0x1162` bit 0, `0x5D8FB0`/`0x5D8FD0`; docs/re/inventory.md, §5;
/// docs/re/interface.md, "Input (`0x6E1BC0`, `0x6DFD60`)"): while set, refuses puts into weapon
/// sets and skips unequipping/syncing hands when choosing or updating sets.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Locked(pub bool);

/// Taskbar message 9 (`0x6E26D7`, `0x5D8FB0`): value `0` locks weapon sets ([`Locked`] set to
/// `true`), any non-zero value unlocks them (`false`).
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SetLock(pub u32);

/// Applies taskbar message 9 ([`SetLock`]) to [`Locked`] (`0x5D8FB0`, `0x6E26D7`).
fn apply_lock(mut messages: MessageReader<SetLock>, mut locked: ResMut<Locked>) {
    for message in messages.read() {
        locked.0 = message.0 == 0;
    }
}

/// The hero's hand emptied by its hurled weapon (`0x556A30`, #4029), which takes no stop where
/// the class of what it holds changes, as a set chosen does (`0x6E1690`): it plays its art's clip
/// on.
#[derive(Message, Clone, Copy, Debug)]
pub struct Hurled;

/// A slot's side on the original's screen.
const SLOT: f32 = 64.0;

/// A set's half's model: its item, at its place in the picture.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
struct Model {
    item: u32,
    at: Vec3,
}

/// The sets' camera, light and picture.
#[derive(Component)]
struct Scene;

/// How a pending weapon-set re-equip evaluates socketless left-hand weapons in [`arm`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    /// Set selection, re-selection, active-set edit or exported-hero import (`0x6E1690`,
    /// `0x6E0070`): equips half 0 while slot 13 is empty, swapping halves whenever half 0 lacks
    /// `Bone_weapon_02`.
    Select,
    /// Save load (`0x6058A0`): all 19 saved slots are restored before attach, so half 0 moves
    /// into half 1 only when half 1 is empty.
    Loaded,
}

/// Pending socketless-weapon evaluation mode for [`arm`].
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Reequip(pub(crate) Option<Mode>);

impl Reequip {
    /// Creates a pending re-equip in `mode`.
    pub(crate) fn of(mode: Mode) -> Self {
        Self(Some(mode))
    }
}

/// Last armed state tracked by [`arm`], cleared on entering and leaving `InGame`.
#[derive(Resource, Default)]
struct ArmState {
    held: Option<([Option<Dropped>; HALVES], u8, usize)>,
    loading: Option<(u32, Handle<bevy::gltf::Gltf>)>,
}

/// Clears transient arming state when leaving `InGame` so a later game starts fresh.
fn leave(mut commands: Commands) {
    commands.insert_resource(ArmState::default());
    commands.insert_resource(Reequip::default());
}

/// The hero's weapon sets at each game's start: the template's items in its hands in the first
/// set, of their records' values, the first selected.
fn start(mut commands: Commands, starting: Option<Res<Starting>>, tables: Option<Res<Tables>>) {
    let mut sets = WeaponSets::default();
    for (half, worn) in starting
        .iter()
        .flat_map(|starting| starting.0.iter().enumerate())
    {
        let Some(worn) = worn else {
            continue;
        };
        let kind = tables
            .as_deref()
            .and_then(|tables| tables.catalogue().kind(worn.item))
            .unwrap_or(Kind::Weapon);
        sets.halves[0][half] = Some(Dropped {
            kind,
            item: worn.item,
            level: 0,
            key: 16,
            quality: 0,
            amount: 1,
            values: Some(fight::ItemValues::of_record(&worn.words)),
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        });
    }
    commands.insert_resource(sets);
    commands.insert_resource(Locked(false));
    commands.insert_resource(ArmState::default());
    commands.insert_resource(Reequip::default());
}

/// Makes the sets' camera and their picture over the bar's left slots once the bar is made.
fn show(
    mut commands: Commands,
    bars: Query<Entity, Added<BarRoot>>,
    olds: Query<Entity, With<Scene>>,
    mut targets: ResMut<Assets<Image>>,
    mut layers: ResMut<Assets<Layer>>,
    window: Option<Single<&Window>>,
) {
    let Ok(bar) = bars.single() else {
        return;
    };
    for old in &olds {
        commands.entity(old).despawn();
    }
    let size = AREA.size();
    let scale = window.map_or(1.0, |window| window.height() / bar::SCREEN.y);
    let target = targets.add(item_pictures::target(item_pictures::pixels(size, scale)));
    // Over the slots' orbs and rings, as the models are drawn after them.
    let picture = commands
        .spawn((
            Scene,
            bar::placed(AREA.min - bar::BAR.min, size),
            MaterialNode(layers.add(Layer {
                figures: target.clone(),
            })),
            ZIndex(bar::MODELS_Z),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(bar).add_child(picture);
    // The bar's picture lives as long as the bar: its target follows the window's size (#2697).
    commands.spawn((
        Scene,
        item_pictures::camera(target, (WindowPixels::Part(size), size), (-3, MODELS)),
    ));
}

/// Where a set's half's model lies in the picture: its slot's corner plus its type's offsets, 8
/// pixels to the right for the left hand and to the left for the right where both hold a weapon;
/// the right hand's before the left's.
fn origin(corner: Vec2, offset: Vec2, half: usize, both_weapons: bool) -> Vec3 {
    let apart = match (both_weapons, half) {
        (false, _) => 0.0,
        (true, 0) => APART,
        (true, _) => -APART,
    };
    let at = corner + offset + Vec2::new(apart, 0.0) - AREA.min;
    Vec3::new(at.x, -at.y, if half == 0 { -DEPTH } else { DEPTH })
}

/// The models that the shown sets' slots draw, each of its item at its place.
fn models_of(sets: &WeaponSets, shown: usize, tables: &Tables) -> Vec<Model> {
    let mut models = Vec::new();
    for (set, halves) in sets.halves.iter().enumerate().take(shown) {
        let both_weapons = halves.iter().all(|half| {
            half.as_ref()
                .is_some_and(|item| tables.category(item.item) == WEAPON)
        });
        let corner = bar::weapon_slot(set, shown);
        for (half, item) in halves.iter().enumerate() {
            let Some(item) = item else {
                continue;
            };
            models.push(Model {
                item: item.item,
                at: origin(corner, tables.in_slot(item.item), half, both_weapons),
            });
        }
    }
    models
}

/// The keys of the models of `had` that `wanted` no longer holds, and the models of `wanted` not
/// among `had`, which alone are made anew.
fn changed<K: Copy>(had: &[(K, Model)], mut wanted: Vec<Model>) -> (Vec<K>, Vec<Model>) {
    let mut gone = Vec::new();
    for &(key, model) in had {
        match wanted.iter().position(|&kept| kept == model) {
            Some(kept) => {
                wanted.swap_remove(kept);
            }
            None => gone.push(key),
        }
    }
    (gone, wanted)
}

/// Lays the shown sets' models out in their slots as the sets or the slots shown change: the
/// models of the items gone or moved despawned, those of the items come or moved spawned, the rest
/// left drawn, as a new model's scene takes frames to load (a set's choice moves none).
fn lay_out(
    mut commands: Commands,
    sets: Option<Res<WeaponSets>>,
    shown: Option<Res<bar::Shown>>,
    (tables, assets): (Option<Res<Tables>>, Res<AssetServer>),
    models: Query<(Entity, &Model)>,
) {
    let (Some(sets), Some(shown), Some(tables)) = (sets, shown, tables) else {
        return;
    };
    if !(sets.is_changed() || shown.is_changed()) {
        return;
    }
    let had: Vec<(Entity, Model)> = models
        .iter()
        .map(|(entity, &model)| (entity, model))
        .collect();
    let (gone, new) = changed(&had, models_of(&sets, shown.0, &tables));
    for entity in gone {
        commands.entity(entity).despawn();
    }
    for new in new {
        let Some((model, texture, pose)) = tables.look(new.item) else {
            continue;
        };
        let mut entity = commands.spawn((
            new,
            Matte,
            crate::model_effects::ItemType(new.item),
            crate::models::scene(&assets, model),
            backpack::posed(new.at, pose),
            RenderLayers::layer(MODELS),
            DespawnOnExit(AppState::InGame),
        ));
        if let Some(texture) = texture {
            entity.insert(Retexture::load(&assets, texture));
        }
    }
}

/// The set of the shown slot under the screen's point `at`, of `count` shown.
fn slot_at(at: Vec2, count: usize) -> Option<usize> {
    (0..count.min(SETS)).find(|&set| {
        let corner = bar::weapon_slot(set, count);
        Rect::from_corners(corner, corner + Vec2::splat(SLOT)).contains(at)
    })
}

/// Chooses a weapon set by a left click on its slot, or by its key while the console is closed
/// (`0x6E1690`; docs/decisions/interface.md, "Keys 1 to 5 choose no art slot"): one of the slots
/// shown alone. While the inventory shows, the click first puts the cursor's item into the set or
/// takes one out of it ([`edit`]), the sound `(9, 3)` where one moved. The bar holds the player's
/// control of the world back under the pointer (`frame::Control`), so the click is taken here.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn choose(
    keys: crate::controls::Keys,
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, ui_scale, console, inventory, modals): (
        Res<crate::hud::Pointer>,
        Res<UiScale>,
        Option<Res<crate::console::Console>>,
        Option<Res<crate::inventory::Shown>>,
        crate::inventory::Modals,
    ),
    windows: Query<&Window>,
    (shown, pack, sets, locked, tables, reequip): (
        Option<Res<bar::Shown>>,
        Option<ResMut<crate::pickup::Pack>>,
        Option<ResMut<WeaponSets>>,
        Option<Res<Locked>>,
        Option<Res<Tables>>,
        Option<ResMut<Reequip>>,
    ),
    (wearing, rules, heroes): (
        crate::equipment::Wearing,
        Res<crate::fight::Rules>,
        Query<&crate::fight::Health, (With<crate::hero::Body>, Without<crate::npcs::Dies>)>,
    ),
    (mut sounds, mut refusals): (
        MessageWriter<crate::sfx::Play>,
        MessageWriter<crate::voices::NotMine>,
    ),
) {
    if modals.blocks() {
        return;
    }
    let (Some(shown), Some(mut sets)) = (shown, sets) else {
        return;
    };
    // Not followed (#6668): in hardcore mode (0x182EE50) after a death (0x4246F0 != 0), ignore
    // inventory, equipment, gold-line and weapon-set clicks (0x6C01E7, 0x6B6B4D, 0x6A629E,
    // 0x6E1E0C).
    let locked = locked.is_some_and(|locked| locked.0);
    let alive = heroes.iter().any(|health| health.current > 0);
    let clicked = buttons
        .just_pressed(MouseButton::Left)
        .then(|| crate::inventory::screen_point(&pointer, &ui_scale, &windows))
        .flatten()
        .and_then(|at| Some((slot_at(at, shown.0)?, at)));
    let editing = inventory.is_some_and(|inventory| inventory.0);
    let edited = if let (Some((set, at)), true, Some(mut pack), Some(tables), Some(wearer)) =
        (clicked, editing, pack, tables, wearing.wearer())
        && edit(
            set,
            at,
            shown.0,
            &mut sets,
            locked || !alive,
            &mut pack,
            &tables,
            (&wearer, &rules),
            &mut refusals,
        ) {
        sounds.write(put_sound());
        Some(set)
    } else {
        None
    };
    // The keys that choose the weapon sets 1 to 5 (`0x6E1BC0`); clicking or keying the already
    // selected set also re-runs `0x6E1690`.
    let keyed = crate::controls::WEAPON_SETS
        .iter()
        .position(|&action| keys.just_pressed(action))
        .filter(|_| console.is_none_or(|console| !console.is_open()));
    if !locked
        && alive
        && let Some(set) = clicked
            .map(|(set, _)| set)
            .or(keyed)
            .filter(|&set| set < shown.0)
    {
        if set != sets.selected {
            sets.selected = set;
            info!("sets: the weapon set {} chosen", set + 1);
        }
        if let Some(mut reequip) = reequip {
            reequip.0 = Some(Mode::Select);
        }
    } else if edited == Some(sets.selected)
        && let Some(mut reequip) = reequip
    {
        reequip.0 = Some(Mode::Select);
    }
}

/// The categories that a weapon set takes (`items.pak +0x2E`, `0x6E09C0`): the weapons and the
/// shields.
const SHIELD: u8 = 13;
/// The key of a piece put into a set, beside its halves' 0 and 1.
const PUT: u32 = 2;

/// An item as a piece of a set of the key `key`: a shield, or a weapon of its kind's hands and
/// hold; none for any other.
fn piece(tables: &Tables, key: u32, item: u32) -> Option<rule::Piece> {
    match tables.category(item) {
        WEAPON => Some(rule::Piece::weapon(
            key,
            tables.weapon_kind(item),
            tables.grip_type(item),
        )),
        SHIELD => Some(rule::Piece::shield(key)),
        _ => None,
    }
}

/// A set's halves as the rule's pieces, keyed by their halves.
fn pieces(tables: &Tables, halves: &[Option<Dropped>; HALVES]) -> rule::Set {
    [0, 1].map(|half| {
        halves[half]
            .as_ref()
            .and_then(|item| piece(tables, u32::try_from(half).unwrap_or(0), item.item))
    })
}

/// The item of the piece `piece`: a half's of `halves` by its key, else `put`.
fn item_of(
    piece: rule::Piece,
    halves: &[Option<Dropped>; HALVES],
    put: Option<Dropped>,
) -> Option<Dropped> {
    match piece.key {
        PUT => put,
        key => halves[usize::try_from(key).unwrap_or(0).min(HALVES - 1)].clone(),
    }
}

/// What a set made of its rule's pieces holds.
fn halves_of(
    set: rule::Set,
    halves: &[Option<Dropped>; HALVES],
    put: Option<Dropped>,
) -> [Option<Dropped>; HALVES] {
    set.map(|piece| piece.and_then(|piece| item_of(piece, halves, put.clone())))
}

/// The halves `halves` with `put` dropped into the half `half`, else into the other, by the sets'
/// rule (`0x6E09C0`), and the item it replaced; none where the rule takes it into neither.
pub(crate) fn dropped_into(
    tables: &Tables,
    halves: &[Option<Dropped>; HALVES],
    half: usize,
    put: Dropped,
    two_weapons: bool,
) -> Option<([Option<Dropped>; HALVES], Option<Dropped>)> {
    let piece = piece(tables, PUT, put.item)?;
    dropped_as(
        halves,
        pieces(tables, halves),
        half,
        (put, piece),
        two_weapons,
    )
}

/// [`dropped_into`] of the halves `halves`, whose pieces are `set`, and `put` of the piece
/// `piece`.
fn dropped_as(
    halves: &[Option<Dropped>; HALVES],
    set: rule::Set,
    half: usize,
    (put, piece): (Dropped, rule::Piece),
    two_weapons: bool,
) -> Option<([Option<Dropped>; HALVES], Option<Dropped>)> {
    let (_, (made, replaced)) = rule::drop(set, half, piece, two_weapons)?;
    let replaced = replaced.and_then(|piece| item_of(piece, halves, None));
    Some((halves_of(made, halves, Some(put)), replaced))
}

/// The halves `halves` with the item of the half `half` taken out, the left hand's weapon moving
/// into the right hand where the right's goes (`0x6E0E30`), and that item; none where the half
/// holds nothing.
pub(crate) fn taken_out(
    tables: &Tables,
    halves: &[Option<Dropped>; HALVES],
    half: usize,
) -> Option<([Option<Dropped>; HALVES], Dropped)> {
    taken_as(halves, pieces(tables, halves), half)
}

/// [`taken_out`] of the halves `halves`, whose pieces are `set`.
fn taken_as(
    halves: &[Option<Dropped>; HALVES],
    set: rule::Set,
    half: usize,
) -> Option<([Option<Dropped>; HALVES], Dropped)> {
    let (left, taken) = rule::take(set, half);
    let taken = taken.and_then(|piece| item_of(piece, halves, None))?;
    Some((halves_of(left, halves, None), taken))
}

/// The item of the weapon set's slot under the point `at` of the original's screen, of `count`
/// slots shown (`0x6E4560`, #1689): its set, its half, the slot's corner and the item, the half
/// as a click tries them ([`halves_tried`]), the first that holds an item.
pub(crate) fn hovered(
    sets: &WeaponSets,
    count: usize,
    at: Vec2,
) -> Option<(usize, usize, Vec2, Dropped)> {
    (0..count.min(SETS)).find_map(|set| {
        let corner = bar::weapon_slot(set, count);
        if !Rect::from_corners(corner, corner + Vec2::splat(SLOT)).contains(at) {
            return None;
        }
        halves_tried(corner, at).into_iter().find_map(|half| {
            let item = sets.halves[set][half].clone()?;
            Some((set, half, corner, item))
        })
    })
}

/// The halves of a slot that a click on its point `at` tries, in order (`0x6E14C0`): the right
/// hand's first on the slot's left half, as its model lies there, else the left hand's.
fn halves_tried(corner: Vec2, at: Vec2) -> [usize; HALVES] {
    if at.x < corner.x + SLOT / 2.0 {
        [1, 0]
    } else {
        [0, 1]
    }
}

/// How a put of an item into a set was refused, by the hero's line (`0x6E14C0`, the message 5):
/// `NOTMYITEMLVL` where only what it asks of the hero refuses it (the level, the attributes, the
/// skill), else `NOTMYITEM`; or none where the hero that `wearer` tells of may use it.
fn refused(
    tables: &Tables,
    dropped: &Dropped,
    wearer: &Wearer,
    rules: &crate::fight::Rules,
) -> Option<bool> {
    let asks = tables.asks(dropped, rules);
    opensacred_rules::equipment::refusal(wearer, &asks)
        .map(|why| why == opensacred_rules::equipment::Refusal::Level)
}

/// A left click on a set's slot while the inventory shows (its edit mode, `0x6E14C0`): the cursor
/// empty, the item of the half under the click, else of the other, onto the cursor, the left
/// hand's weapon moving into the right hand where the right's goes (`0x6E0E30`); an item held,
/// put into the half under the click, else the other, by the rule (`0x6E09C0`), the item it
/// replaced onto the cursor, or refused by the hero's line. Success plays `(9, 3)` and selects
/// the set; refusal or an empty click plays no `(9, 3)` while `0x6E1BC0` (`0x6E1E94`) still
/// selects the clicked set. Returns whether anything moved.
#[expect(
    clippy::too_many_arguments,
    reason = "the click's set and place, the sets, the pack and what the rule and the use's test ask"
)]
fn edit(
    set: usize,
    at: Vec2,
    count: usize,
    sets: &mut WeaponSets,
    locked: bool,
    pack: &mut crate::pickup::Pack,
    tables: &Tables,
    (wearer, rules): (&Wearer, &crate::fight::Rules),
    refusals: &mut MessageWriter<crate::voices::NotMine>,
) -> bool {
    let tried = halves_tried(bar::weapon_slot(set, count), at);
    let halves = sets.halves[set].clone();
    // Cursor kind 5 (a held smith upgrade) acts as no incoming item (`0x6E1BC0` -> `0x6E14C0` ->
    // `0x6E0E30`; docs/re/blacksmith.md, "The window (`cUI_Blacksmith`)"): clicking an occupied
    // unlocked set lifts its weapon onto the cursor (discarding the upgrade), while an empty or
    // locked set keeps the upgrade and emits `NotMine { level: false }`.
    if crate::blacksmith::holds_upgrade(pack, tables) {
        if !locked
            && let Some(half) = tried.into_iter().find(|&half| halves[half].is_some())
            && let Some((left, taken)) = taken_out(tables, &halves, half)
        {
            sets.halves[set] = left;
            pack.held = None;
            pack.hold(taken.clone(), tables.size(taken.item));
            info!(
                "sets: {} taken out of the set {} over held upgrade",
                taken.item,
                set + 1
            );
            return true;
        }
        refusals.write(crate::voices::NotMine { level: false });
        return false;
    }
    let Some(held) = pack.held.clone() else {
        if locked {
            return false;
        }
        let Some(half) = tried.into_iter().find(|&half| halves[half].is_some()) else {
            return false;
        };
        let Some((left, taken)) = taken_out(tables, &halves, half) else {
            return false;
        };
        sets.halves[set] = left;
        pack.hold(taken.clone(), tables.size(taken.item));
        info!("sets: {} taken out of the set {}", taken.item, set + 1);
        return true;
    };
    if locked {
        let level_only = refused(tables, &held.dropped, wearer, rules) == Some(true);
        refusals.write(crate::voices::NotMine { level: level_only });
        return false;
    }
    if let Some(level_only) = refused(tables, &held.dropped, wearer, rules) {
        refusals.write(crate::voices::NotMine { level: level_only });
        return false;
    }
    let made = dropped_into(
        tables,
        &halves,
        tried[0],
        held.dropped.clone(),
        wearer.two_weapons(),
    );
    let Some((made, replaced)) = made else {
        refusals.write(crate::voices::NotMine { level: false });
        return false;
    };
    sets.halves[set] = made;
    pack.held = None;
    if let Some(replaced) = replaced {
        let size = tables.size(replaced.item);
        pack.hold(replaced, size);
    }
    info!("sets: {} put into the set {}", held.dropped.item, set + 1);
    true
}

/// The right button on a weapon or a shield of the grid while the inventory shows, the cursor
/// empty (`0x6C0150`, the taskbar's message 5, `0x6E09C0`): into the selected set, its left half
/// tried first, the item it replaced back into the grid at its first fit, with the sound `(9, 3)`;
/// else the hero's line, `CANTCARRYMORE` where it may use the item (`(8, 3)`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn send(
    (shown, page, modals): (
        Res<crate::inventory::Shown>,
        Res<crate::inventory::Page>,
        crate::inventory::Modals,
    ),
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, ui_scale): (Res<crate::hud::Pointer>, Res<UiScale>),
    windows: Query<&Window>,
    (pack, sets, locked, tables, reequip): (
        Option<ResMut<crate::pickup::Pack>>,
        Option<ResMut<WeaponSets>>,
        Option<Res<Locked>>,
        Option<Res<Tables>>,
        Option<ResMut<Reequip>>,
    ),
    (wearing, rules, heroes): (
        crate::equipment::Wearing,
        Res<crate::fight::Rules>,
        Query<&crate::fight::Health, (With<crate::hero::Body>, Without<crate::npcs::Dies>)>,
    ),
    (mut sounds, mut refusals, mut remarks): (
        MessageWriter<crate::sfx::Play>,
        MessageWriter<crate::voices::NotMine>,
        MessageWriter<crate::remarks::Remark>,
    ),
) {
    if modals.blocks()
        || locked.is_some_and(|locked| locked.0)
        || !heroes.iter().any(|health| health.current > 0)
    {
        return;
    }
    let (true, true, Some(mut pack), Some(mut sets), Some(tables), Some(wearer)) = (
        shown.0,
        buttons.just_pressed(MouseButton::Right),
        pack,
        sets,
        tables,
        wearing.wearer(),
    ) else {
        return;
    };
    let Some(cell) =
        backpack::on_grid(&pointer, &ui_scale, &windows, &page).and_then(backpack::cell_under)
    else {
        return;
    };
    let Some(placed) = pack.grid.at(cell).copied() else {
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
    if pack.held.is_some() || !matches!(tables.category(dropped.item), WEAPON | SHIELD) {
        return;
    }
    if let Some(level_only) = refused(&tables, &dropped, &wearer, &rules) {
        refusals.write(crate::voices::NotMine { level: level_only });
        return;
    }
    let set = sets.selected;
    let Some(halves) = sets.halves.get(set).cloned() else {
        return;
    };
    let made = dropped_into(&tables, &halves, 0, dropped.clone(), wearer.two_weapons());
    let Some((made, replaced)) = made else {
        remarks.write(crate::remarks::Remark::CantCarry);
        return;
    };
    if let Some(replaced) = &replaced {
        let mut probe = pack.grid.clone();
        probe.remove(placed.key);
        if probe.first_fit(tables.size(replaced.item)).is_none() {
            // No room for the item it replaced: nothing moves.
            return;
        }
    }
    pack.take_out(placed.key);
    if let Some(replaced) = replaced {
        let size = tables.size(replaced.item);
        pack.take(replaced, size);
    }
    let item = dropped.item;
    if let Some(slot) = sets.halves.get_mut(set) {
        *slot = made;
    }
    if let Some(mut reequip) = reequip {
        reequip.0 = Some(Mode::Select);
    }
    sounds.write(put_sound());
    info!("sets: {item} sent into the set {}", set + 1);
}

/// The halves' glow while the cursor holds an item that a half takes (`0x6E29E0`, docs/re/
/// interface.md, "The bar"): the selected set's left and right halves the images 531 and 532,
/// another set's 549 and 550; the slot's left half the right hand's.
const GLOWS: [[u32; HALVES]; 2] = [[531, 532], [549, 550]];

/// A half's glow over the bar.
#[derive(Component)]
struct Glow;

/// Lays the halves' glow over the shown slots while the inventory shows and the cursor holds an
/// item that a half takes by the rule (`0x6E09C0`'s test), the hero able to use it: the slot's
/// left half where the right hand takes it, its right half where the left hand does.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn glow(
    mut commands: Commands,
    inventory: Option<Res<crate::inventory::Shown>>,
    (pack, sets, locked, shown, tables): (
        Option<Res<crate::pickup::Pack>>,
        Option<Res<WeaponSets>>,
        Option<Res<Locked>>,
        Option<Res<bar::Shown>>,
        Option<Res<Tables>>,
    ),
    (wearing, rules): (crate::equipment::Wearing, Res<crate::fight::Rules>),
    (images, assets): (Res<bar::UiImages>, Res<AssetServer>),
    bars: Query<Entity, With<BarRoot>>,
    glows: Query<Entity, With<Glow>>,
    mut last: Local<Option<(Option<u32>, usize, usize, bool)>>,
) {
    let (Some(pack), Some(sets), Some(shown), Some(tables), Some(wearer), Ok(bar)) =
        (pack, sets, shown, tables, wearing.wearer(), bars.single())
    else {
        return;
    };
    let editing =
        inventory.is_some_and(|inventory| inventory.0) && !locked.is_some_and(|locked| locked.0);
    let held = pack.held.clone().filter(|_| editing);
    let now = (
        held.as_ref().map(|held| held.key),
        sets.selected,
        shown.0,
        sets.is_changed(),
    );
    if *last == Some(now) && !sets.is_changed() {
        return;
    }
    *last = Some((now.0, now.1, now.2, false));
    for glow in &glows {
        commands.entity(glow).despawn();
    }
    let Some(held) = held else {
        return;
    };
    if refused(&tables, &held.dropped, &wearer, &rules).is_some() {
        return;
    }
    let Some(piece) = piece(&tables, PUT, held.dropped.item) else {
        return;
    };
    for (set, halves) in sets.halves.iter().enumerate().take(shown.0) {
        let corner = bar::weapon_slot(set, shown.0);
        let images_of = GLOWS[usize::from(set != sets.selected)];
        for half in 0..HALVES {
            if rule::put(pieces(&tables, halves), half, piece, wearer.two_weapons()).is_none() {
                continue;
            }
            // The right hand's on the slot's left half.
            let (image, left) = if half == 1 {
                (images_of[0], 0.0)
            } else {
                (images_of[1], SLOT / 2.0)
            };
            let at = corner + Vec2::new(left, 0.0);
            let (node_image, node) = bar::piece(&images, &assets, image, at, bar::BAR.min);
            let child = commands
                .spawn((
                    Glow,
                    node_image,
                    node,
                    ZIndex(bar::RING_Z - 1),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(bar).add_child(child);
        }
    }
}

/// The sound `(9, 3)` of an item put into a set or taken out, in the middle: `UI_INV_PUTMETAL01`
/// at its rate of a metal item put down (`held::put_sound`).
fn put_sound() -> crate::sfx::Play {
    let (id, rate) = crate::held::put_sound(WEAPON);
    crate::sfx::Play {
        sound: crate::sfx::Of::Id(id),
        at: None,
        rate,
    }
}

/// Puts the selected set's items into the hero's hands as they change (`sdk_EQUIP`): its arms
/// made anew with them, the hero stopped where the class of what it holds changes (`0x54E6D0`),
/// but by its hurled weapon ([`Hurled`]). A set chosen puts its half 0 in first, its right hand
/// empty, so that a weapon there whose model lacks the left hand's socket goes into the right and
/// the half 1's into the left, and the bar's draw writes the hands back, the set's halves swapped
/// (`0x6E1690`, `0x5555D7`; docs/decisions/items.md, "Left hand's weapon moved without the kind's
/// write"; docs/decisions/items.md, "Moved left-hand weapon attaches to Bip01 R Hand"); its model
/// loads first where it is not in.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn arm(
    (sets, locked, reequip, state): (
        Option<ResMut<WeaponSets>>,
        Option<Res<Locked>>,
        Option<ResMut<Reequip>>,
        Option<ResMut<ArmState>>,
    ),
    maker: Option<Res<crate::arsenal::Maker>>,
    npcs: Option<Res<crate::npcs::Npcs>>,
    tables: Option<Res<Tables>>,
    mut rearms: MessageWriter<crate::arsenal::Rearm>,
    mut hurled: MessageReader<Hurled>,
    mut bodies: Query<&mut crate::hero::Body>,
    (assets, gltfs, nodes): (
        Res<AssetServer>,
        Res<Assets<bevy::gltf::Gltf>>,
        Res<Assets<bevy::gltf::GltfNode>>,
    ),
) {
    let thrown = hurled.read().count() > 0;
    if locked.is_some_and(|locked| locked.0) {
        return;
    }
    let (Some(mut sets), Some(maker), Some(npcs), Some(mut state)) = (sets, maker, npcs, state)
    else {
        return;
    };
    let selected = sets.selected;
    let Some(selected_halves) = sets.halves.get(selected) else {
        return;
    };
    let mode = reequip.as_deref().and_then(|r| r.0);
    let swap_allowed = match mode {
        Some(Mode::Select) => true,
        Some(Mode::Loaded) => selected_halves[1].is_none(),
        None => state.held.as_ref().is_some_and(|(before, _, before_sel)| {
            *before_sel != selected || before != selected_halves
        }),
    };
    if let Some(left) = selected_halves[0].as_ref().map(|left| left.item)
        && swap_allowed
        && npcs.moves_right(left)
        && let Some(model) = npcs.model_of(left)
    {
        if state.loading.as_ref().is_none_or(|(item, _)| *item != left) {
            state.loading = Some((left, assets.load_tracked(model.to_owned())));
        }
        let Some((_, handle)) = state.loading.as_ref() else {
            return;
        };
        match gltfs.get(handle) {
            Some(gltf) => {
                if !crate::npcs::has_left_socket(gltf, &nodes) {
                    info!("sets: the half 0's {left} lacks its socket; the set's halves swap");
                    if let Some(halves) = sets.halves.get_mut(selected) {
                        halves.swap(0, 1);
                    }
                }
            }
            // Its model still loading, the set waits for it.
            None if !matches!(assets.load_state(handle), bevy::asset::LoadState::Failed(_)) => {
                return;
            }
            None => {}
        }
    }
    state.loading = None;
    if let Some(mut reequip) = reequip {
        reequip.0 = None;
    }
    let Some(hands) = sets.halves.get(selected).cloned() else {
        return;
    };
    // An item with its sockets filled holds its values with theirs (#1661); each in its half's
    // hand (#3964).
    let items: Vec<(u8, u32, Option<fight::ItemValues>)> = hands
        .iter()
        .zip(0u8..)
        .filter_map(|(item, half)| Some((half, item.as_ref()?)))
        .map(|(half, item)| match tables.as_deref() {
            Some(tables) if !item.socketed.is_empty() => {
                (half, item.item, Some(tables.values(item)))
            }
            _ => (half, item.item, item.values),
        })
        .collect();
    let Some((before, class, _)) = state.held.clone() else {
        if mode.is_none() {
            // The game's start: the hero holds its first set's items as its template does.
            let (class, _) = maker.arms(&npcs, &items);
            state.held = Some((hands, class, selected));
            return;
        }
        let (now, mut arms) = maker.arms(&npcs, &items);
        arms.holds.items.extend(
            hands
                .iter()
                .flatten()
                .flat_map(|item| opensacred_rules::smith::bonuses(&item.socketed)),
        );
        rearms.write(crate::arsenal::Rearm(arms));
        state.held = Some((hands, now, selected));
        return;
    };
    if before == hands {
        state.held = Some((hands, class, selected));
        return;
    }
    let (now, mut arms) = maker.arms(&npcs, &items);
    // The bonus slots of the items in their sockets count after the hands' own (`0x5796A0`).
    arms.holds.items.extend(
        hands
            .iter()
            .flatten()
            .flat_map(|item| opensacred_rules::smith::bonuses(&item.socketed)),
    );
    info!(
        "sets: the hero's hands take {:?}, of the class {now}",
        items.iter().map(|&(_, item, _)| item).collect::<Vec<_>>()
    );
    rearms.write(crate::arsenal::Rearm(arms));
    if now != class && !thrown {
        for mut body in &mut bodies {
            body.halt();
        }
    }
    state.held = Some((hands, now, selected));
}

/// The taskbar's weapon sets.
pub struct SetsPlugin;

impl Plugin for SetsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Locked>()
            .init_resource::<ArmState>()
            .init_resource::<Reequip>()
            .add_message::<SetLock>()
            .add_message::<Hurled>()
            .add_systems(OnEnter(AppState::InGame), start)
            .add_systems(OnExit(AppState::InGame), leave)
            .add_systems(
                Update,
                apply_lock
                    .before(choose)
                    .before(send)
                    .before(glow)
                    .before(arm)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                Update,
                (show, lay_out, glow)
                    .chain()
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                Update,
                (choose, send)
                    .in_set(crate::frame::Unpaused)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                Update,
                arm.after(choose)
                    .before(crate::frame::Step::HeroSpawn)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_on_a_slots_left_half_tries_the_right_hand_first() {
        let corner = bar::weapon_slot(0, 1);
        assert_eq!(halves_tried(corner, Vec2::new(340.0, 723.0)), [1, 0]);
        assert_eq!(halves_tried(corner, Vec2::new(380.0, 723.0)), [0, 1]);
    }

    #[test]
    fn a_rules_pieces_go_back_to_their_items() {
        let item = |item| Dropped {
            kind: Kind::Weapon,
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
        let halves = [None, Some(item(7901))];
        let sword = rule::Piece::weapon(1, 1, 7901);
        let dagger = rule::Piece::weapon(PUT, 5, 1712);
        // The dagger put in the right hand, the sword it replaced given back.
        let (made, replaced) = rule::put([None, Some(sword)], 1, dagger, false).unwrap();
        assert_eq!(
            halves_of(made, &halves, Some(item(1712))),
            [None, Some(item(1712))]
        );
        assert_eq!(
            replaced.and_then(|piece| item_of(piece, &halves, None)),
            Some(item(7901))
        );
    }

    #[test]
    fn a_bow_dropped_into_a_hand_replaces_the_one_weapon_and_comes_out_again() {
        let item = |item| Dropped {
            kind: Kind::Weapon,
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
        // The sword 7901 of the kind 0 in the right hand; the bow 1732 of the kind 3, of the
        // left hand and two-handed; the shield 3096.
        let sword = |key| rule::Piece::weapon(key, 0, 7901);
        let bow = |key| rule::Piece::weapon(key, 3, 1732);
        let halves = [None, Some(item(7901))];
        let (made, replaced) = dropped_as(
            &halves,
            [None, Some(sword(1))],
            1,
            (item(1732), bow(PUT)),
            false,
        )
        .unwrap();
        assert_eq!(made, [Some(item(1732)), None]);
        assert_eq!(replaced, Some(item(7901)));
        assert_eq!(
            taken_as(&made, [Some(bow(0)), None], 1),
            None,
            "the right hand holds nothing"
        );
        assert_eq!(
            taken_as(&made, [Some(bow(0)), None], 0),
            Some(([None, None], item(1732)))
        );
        // Beside two items the bow is refused.
        let two = [Some(item(3096)), Some(item(7901))];
        let set = [Some(rule::Piece::shield(0)), Some(sword(1))];
        assert_eq!(
            dropped_as(&two, set, 1, (item(1732), bow(PUT)), false),
            None
        );
    }

    #[test]
    fn the_hurl_wants_a_weapon_in_the_right_hand_and_takes_the_left_hands_item_first() {
        let item = |item| Dropped {
            kind: Kind::Weapon,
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
        // The shield 3096 of the category 13, the swords 7900 and 7901 and the bow 1732 of the
        // category 5.
        let category = |item| if item == 3096 { 13 } else { WEAPON };
        let mut sets = WeaponSets::default();
        sets.halves[1] = [Some(item(3096)), Some(item(7900))];
        sets.halves[2] = [Some(item(7901)), Some(item(7900))];
        sets.halves[3] = [Some(item(1732)), None];
        sets.halves[4] = [Some(item(3096)), None];
        // The set chosen holds nothing to hurl.
        assert!(!sets.hurls(category));
        assert_eq!(sets.hurl(), None);
        // A sword in the right hand: the shield in the left goes, the sword stays (seen).
        sets.selected = 1;
        assert!(sets.hurls(category));
        assert_eq!(sets.hurled(), Some(&item(3096)));
        assert_eq!(sets.hurl(), Some(item(3096)));
        assert_eq!(sets.halves[1], [None, Some(item(7900))]);
        assert_eq!(sets.hurl(), Some(item(7900)));
        assert_eq!(sets.halves[1], [None, None]);
        assert!(!sets.hurls(category));
        // Of two blades, the left hand's first.
        sets.selected = 2;
        assert_eq!(sets.hurl(), Some(item(7901)));
        assert_eq!(sets.halves[2], [None, Some(item(7900))]);
        // A bow alone in the left hand is hurled; a shield alone is not.
        sets.selected = 3;
        assert!(sets.hurls(category));
        sets.selected = 4;
        assert!(!sets.hurls(category));
        // The other sets keep theirs.
        assert_eq!(sets.halves[3], [Some(item(1732)), None]);
    }

    #[test]
    fn the_models_that_stay_at_their_places_are_not_made_anew() {
        let model = |item: u32, x: f32| Model {
            item,
            at: Vec3::new(x, -40.0, DEPTH),
        };
        let had = [(1, model(7, 30.0)), (2, model(9, 96.0))];
        // Another set chosen: the same models at the same places.
        assert_eq!(
            changed(&had, vec![model(9, 96.0), model(7, 30.0)]),
            (vec![], vec![])
        );
        // An item put into the second set: its old model goes and the new one comes, the first
        // set's stays drawn.
        assert_eq!(
            changed(&had, vec![model(7, 30.0), model(4, 96.0)]),
            (vec![2], vec![model(4, 96.0)])
        );
        // The same item moved within its slot as a weapon joins it in the other hand.
        assert_eq!(
            changed(&had, vec![model(7, 38.0), model(9, 96.0)]),
            (vec![1], vec![model(7, 38.0)])
        );
    }

    #[test]
    fn a_click_chooses_the_shown_slot_under_it() {
        // Two slots shown at the level 2: the first from 262, the second from 328.
        assert_eq!(slot_at(Vec2::new(290.0, 723.0), 2), Some(0));
        assert_eq!(slot_at(Vec2::new(360.0, 723.0), 2), Some(1));
        // Between them, above them, or a slot not shown: none.
        assert_eq!(slot_at(Vec2::new(327.0, 723.0), 2), None);
        assert_eq!(slot_at(Vec2::new(360.0, 680.0), 2), None);
        assert_eq!(slot_at(Vec2::new(360.0, 723.0), 1), Some(0));
    }

    #[test]
    fn a_halfs_model_lies_at_its_slots_corner_and_offsets_apart_from_the_other_weapon() {
        let corner = bar::weapon_slot(0, 1);
        assert_eq!(corner, Vec2::new(328.0, 691.0));
        let offset = Vec2::new(18.0, 53.0);
        // Alone: the corner plus the offsets, in the picture of the area from its top left, the
        // right hand's before the left's.
        assert_eq!(
            origin(corner, offset, 1, false),
            Vec3::new(346.0, -104.0, DEPTH)
        );
        assert_eq!(origin(corner, offset, 0, false).z, -DEPTH);
        // Two weapons: the left hand's 8 to the right, the right hand's 8 to the left.
        assert_eq!(origin(corner, offset, 0, true).x, 354.0);
        assert_eq!(origin(corner, offset, 1, true).x, 338.0);
    }

    #[test]
    fn taskbar_message_9_lock_toggles_and_refuses_puts_while_locked() {
        let mut app = App::new();
        app.init_resource::<Locked>()
            .add_message::<SetLock>()
            .add_systems(Update, apply_lock);

        // Message 9 with value 0 sets lock; any non-zero value clears it (`0x5D8FB0`).
        assert!(!app.world().resource::<Locked>().0);
        app.world_mut().write_message(SetLock(0));
        app.update();
        assert!(app.world().resource::<Locked>().0);
        app.world_mut().write_message(SetLock(1));
        app.update();
        assert!(!app.world().resource::<Locked>().0);

        // `edit` refuses puts into weapon sets while locked without touching the set or cursor.
        let mut world = World::new();
        world.init_resource::<Messages<crate::voices::NotMine>>();
        let sword = Dropped {
            kind: opensacred_rules::drops::Kind::Weapon,
            item: 7900,
            level: 1,
            key: 1,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        };
        let mut sets = WeaponSets::default();
        let mut pack = crate::pickup::Pack::default();
        pack.hold(sword.clone(), (1, 2));
        let tables = Tables::of_items(&[(7900, WEAPON, 0)]);
        let wearer = Wearer::of(1, 1);
        let rules = crate::fight::Rules::default();
        let at = bar::weapon_slot(0, 1) + Vec2::splat(16.0);
        let (moved_locked, moved_unlocked) = {
            use bevy::ecs::system::RunSystemOnce;
            world
                .run_system_once(move |mut refusals: MessageWriter<crate::voices::NotMine>| {
                    let locked = edit(
                        0,
                        at,
                        1,
                        &mut sets,
                        true,
                        &mut pack,
                        &tables,
                        (&wearer, &rules),
                        &mut refusals,
                    );
                    assert!(pack.held.is_some());
                    assert!(sets.halves[0].iter().all(Option::is_none));
                    let unlocked = edit(
                        0,
                        at,
                        1,
                        &mut sets,
                        false,
                        &mut pack,
                        &tables,
                        (&wearer, &rules),
                        &mut refusals,
                    );
                    assert!(pack.held.is_none());
                    assert!(sets.halves[0][1].is_some());
                    // Empty-cursor take-out while locked does nothing and emits no refusal.
                    let taken_locked = edit(
                        0,
                        at,
                        1,
                        &mut sets,
                        true,
                        &mut pack,
                        &tables,
                        (&wearer, &rules),
                        &mut refusals,
                    );
                    assert!(!taken_locked);
                    assert!(pack.held.is_none());
                    assert!(sets.halves[0][1].is_some());
                    (locked, unlocked)
                })
                .unwrap()
        };
        assert!(!moved_locked);
        assert!(moved_unlocked);
        let refusals: Vec<_> = world
            .resource_mut::<Messages<crate::voices::NotMine>>()
            .drain()
            .collect();
        assert_eq!(refusals.len(), 1);
        assert!(!refusals[0].level);
    }

    fn weapon_dropped(item: u32) -> Dropped {
        Dropped {
            kind: opensacred_rules::drops::Kind::Weapon,
            item,
            level: 1,
            key: 1,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        }
    }

    fn test_hero(creature: u32) -> crate::hero::Hero {
        let mut hero = crate::hero::Hero::new(
            String::new(),
            [String::new(), String::new(), String::new()],
            Vec3::ZERO,
        );
        hero.creature = creature;
        hero
    }

    #[test]
    fn locked_weapon_sets_block_choose_send_and_glow() {
        let mut pack = crate::pickup::Pack::default();
        assert!(pack.put(weapon_dropped(7900), (0, 0), (1, 2)));
        let mut buttons = ButtonInput::<MouseButton>::default();
        buttons.press(MouseButton::Right);
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::Digit2);

        let mut app = App::new();
        app.add_plugins(AssetPlugin::default())
            .add_message::<crate::sfx::Play>()
            .add_message::<crate::voices::NotMine>()
            .add_message::<crate::remarks::Remark>()
            .insert_resource(crate::controls::Controls::default())
            .insert_resource(keys)
            .insert_resource(buttons)
            .insert_resource(crate::hud::Pointer(Some(
                backpack::GRID + Vec2::splat(16.0),
            )))
            .insert_resource(UiScale(1.0))
            .insert_resource(crate::inventory::Shown(true))
            .insert_resource(crate::inventory::Page(0))
            .insert_resource(bar::Shown(3))
            .insert_resource(Locked(true))
            .insert_resource(WeaponSets::default())
            .insert_resource(pack)
            .insert_resource(test_hero(1))
            .insert_resource(crate::fight::Rules::default())
            .insert_resource(crate::fight::Experience::default())
            .insert_resource(Tables::of_items(&[(7900, WEAPON, 0)]))
            .insert_resource(bar::UiImages::default())
            .add_systems(Update, (choose, send, glow));
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });
        app.world_mut().spawn(BarRoot);
        app.world_mut().spawn((
            crate::hero::Body::standing(),
            crate::fight::Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ));

        // Locked: hotkey 2 does not switch selected set, right-click send does not move weapon.
        app.update();
        assert_eq!(app.world().resource::<WeaponSets>().selected, 0);
        assert!(
            app.world().resource::<WeaponSets>().halves[0]
                .iter()
                .all(Option::is_none)
        );
        assert!(
            app.world()
                .resource::<crate::pickup::Pack>()
                .grid
                .at((0, 0))
                .is_some()
        );

        // Locked with held weapon: glow spawns zero Glow entities; unlocking spawns Glow entities.
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .clear();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        app.world_mut()
            .resource_mut::<crate::pickup::Pack>()
            .hold(weapon_dropped(7900), (1, 2));
        app.update();
        let locked_glows = app
            .world_mut()
            .query_filtered::<Entity, With<Glow>>()
            .iter(app.world())
            .count();
        assert_eq!(locked_glows, 0);

        app.world_mut().resource_mut::<Locked>().0 = false;
        app.update();
        let unlocked_glows = app
            .world_mut()
            .query_filtered::<Entity, With<Glow>>()
            .iter(app.world())
            .count();
        assert!(unlocked_glows > 0);
    }

    #[test]
    fn send_moves_without_sparkle_and_preserves_item_on_failed_swap() {
        let make_tables = || {
            Tables::of_items(&[
                (7900, WEAPON, 0), // 1x2 sword
                (7901, WEAPON, 0), // 1x2 sword
                (7902, WEAPON, 0), // 2x3 big weapon
                (5171, 9, 0),      // 1x1 filler
            ])
            .with_sizes(&[(7900, (1, 2)), (7901, (1, 2)), (7902, (2, 3))])
        };

        let run_send = |pack: crate::pickup::Pack, sets: WeaponSets| {
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Right);
            let mut app = App::new();
            app.add_message::<crate::sfx::Play>()
                .add_message::<crate::voices::NotMine>()
                .add_message::<crate::remarks::Remark>()
                .insert_resource(buttons)
                .insert_resource(crate::hud::Pointer(Some(
                    backpack::GRID + Vec2::splat(16.0),
                )))
                .insert_resource(UiScale(1.0))
                .insert_resource(crate::inventory::Shown(true))
                .insert_resource(crate::inventory::Page(0))
                .insert_resource(Locked(false))
                .insert_resource(sets)
                .insert_resource(pack)
                .insert_resource(test_hero(1))
                .insert_resource(crate::fight::Rules::default())
                .insert_resource(crate::fight::Experience::default())
                .insert_resource(make_tables())
                .add_systems(Update, send);
            app.world_mut().spawn(Window {
                resolution: (1024, 768).into(),
                ..default()
            });
            app.world_mut().spawn((
                crate::hero::Body::standing(),
                crate::fight::Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
            ));
            app.update();
            let world = app.world_mut();
            let pack = world.remove_resource::<crate::pickup::Pack>().unwrap();
            let sets = world.remove_resource::<WeaponSets>().unwrap();
            (pack, sets)
        };

        // 1. Right-click into empty weapon set: moves cleanly with no grid sparkle in `pack.used`.
        let mut pack = crate::pickup::Pack::default();
        assert!(pack.put(weapon_dropped(7900), (0, 0), (1, 2)));
        let (pack, sets) = run_send(pack, WeaponSets::default());
        assert!(pack.used.is_empty());
        assert!(pack.grid.at((0, 0)).is_none());
        assert_eq!(sets.halves[0][1].as_ref().map(|d| d.item), Some(7900));

        // 2. Full grid, same-size 1x2 swap: succeeds with no sparkle.
        let make_full = || {
            let mut full = crate::pickup::Pack::default();
            assert!(full.give_marked(weapon_dropped(7901), (1, 2), Some("use_sword".into())));
            while full.take(weapon_dropped(5171), (1, 1)) {}
            full
        };
        let mut sets = WeaponSets::default();
        sets.halves[0][1] = Some(weapon_dropped(7900));
        let (after_swap, sets_after) = run_send(make_full(), sets);
        assert!(after_swap.used.is_empty());
        assert_eq!(sets_after.halves[0][1].as_ref().map(|d| d.item), Some(7901));
        assert!(after_swap.items.iter().any(|(_, d)| d.item == 7900));

        // 3. Full grid, larger 2x3 replaced item: fails, keeping original key, cell, marked, uses.
        let full = make_full();
        let original = *full.grid.at((0, 0)).unwrap();
        assert!(full.marked(original.key));
        assert_eq!(full.use_of(original.key), Some("use_sword"));
        let mut big_sets = WeaponSets::default();
        big_sets.halves[0][1] = Some(weapon_dropped(7902));
        let (after_fail, sets_fail) = run_send(full, big_sets);
        assert!(after_fail.used.is_empty());
        assert_eq!(after_fail.grid.at((0, 0)).copied(), Some(original));
        assert!(after_fail.marked(original.key));
        assert_eq!(after_fail.use_of(original.key), Some("use_sword"));
        assert_eq!(sets_fail.halves[0][1].as_ref().map(|d| d.item), Some(7902));
    }

    #[test]
    fn dead_or_dying_hero_and_modals_block_choose_edit_and_send() {
        let run_choose = |health: u32, dies: bool, held: Option<Dropped>, asking: bool| {
            let mut pack = crate::pickup::Pack::default();
            if let Some(dropped) = held {
                pack.hold(dropped, (1, 2));
            }
            let mut sets = WeaponSets::default();
            sets.halves[0][1] = Some(weapon_dropped(7900));
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Left);
            let at = bar::weapon_slot(0, 3) + Vec2::splat(16.0);
            let mut app = App::new();
            app.add_message::<crate::sfx::Play>()
                .add_message::<crate::voices::NotMine>()
                .insert_resource(crate::controls::Controls::default())
                .insert_resource(ButtonInput::<KeyCode>::default())
                .insert_resource(buttons)
                .insert_resource(crate::hud::Pointer(Some(at)))
                .insert_resource(UiScale(1.0))
                .insert_resource(crate::inventory::Shown(true))
                .insert_resource(bar::Shown(3))
                .insert_resource(Locked(false))
                .insert_resource(sets)
                .insert_resource(pack)
                .insert_resource(test_hero(1))
                .insert_resource(crate::fight::Rules::default())
                .insert_resource(crate::fight::Experience::default())
                .insert_resource(crate::arts::HeroArts::default())
                .insert_resource(Tables::of_items(&[(7900, WEAPON, 0), (7901, WEAPON, 0)]))
                .add_systems(Update, choose);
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
            let mut body = app.world_mut().spawn((
                crate::hero::Body::standing(),
                crate::fight::Health {
                    current: health,
                    most: 100,
                    level: 1,
                },
            ));
            if dies {
                body.insert(crate::npcs::Dies::default());
            }
            app.update();
            let held_after = app.world().resource::<crate::pickup::Pack>().held.is_some();
            let slot_item = app.world().resource::<WeaponSets>().halves[0][1]
                .as_ref()
                .map(|d| d.item);
            let sounds = app.world().resource::<Messages<crate::sfx::Play>>().len();
            let refusals: Vec<bool> = app
                .world_mut()
                .resource_mut::<Messages<crate::voices::NotMine>>()
                .drain()
                .map(|r| r.level)
                .collect();
            (held_after, slot_item, sounds, refusals)
        };

        // Dead hero (health 0) and dying hero (Dies):
        // (1) empty cursor: no take-out, no sound, no refusal.
        assert_eq!(
            run_choose(0, false, None, false),
            (false, Some(7900), 0, vec![])
        );
        assert_eq!(
            run_choose(50, true, None, false),
            (false, Some(7900), 0, vec![])
        );
        // (2) usable held sword: stays held, slot unchanged, emits NotMine { level: false }.
        assert_eq!(
            run_choose(0, false, Some(weapon_dropped(7901)), false),
            (true, Some(7900), 0, vec![false])
        );
        assert_eq!(
            run_choose(50, true, Some(weapon_dropped(7901)), false),
            (true, Some(7900), 0, vec![false])
        );
        // (3) held sword failing requirements alone (skill level): emits NotMine { level: true }.
        let mut high_req = weapon_dropped(7901);
        high_req.values = Some(opensacred_rules::fight::ItemValues {
            skill: [5, 50],
            ..Default::default()
        });
        assert_eq!(
            run_choose(0, false, Some(high_req), false),
            (true, Some(7900), 0, vec![true])
        );
        // (4) Asking modal: blocked completely with no refusal sound.
        assert_eq!(
            run_choose(100, false, Some(weapon_dropped(7901)), true),
            (true, Some(7900), 0, vec![])
        );

        // (5) `send` is also blocked when hero is dead, dying, or under Asking.
        for (health, dies, asking) in [(0, false, false), (50, true, false), (100, false, true)] {
            let mut pack = crate::pickup::Pack::default();
            assert!(pack.put(weapon_dropped(7900), (0, 0), (1, 2)));
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Right);
            let mut app = App::new();
            app.add_message::<crate::sfx::Play>()
                .add_message::<crate::voices::NotMine>()
                .add_message::<crate::remarks::Remark>()
                .insert_resource(buttons)
                .insert_resource(crate::hud::Pointer(Some(
                    backpack::GRID + Vec2::splat(16.0),
                )))
                .insert_resource(UiScale(1.0))
                .insert_resource(crate::inventory::Shown(true))
                .insert_resource(crate::inventory::Page(0))
                .insert_resource(Locked(false))
                .insert_resource(WeaponSets::default())
                .insert_resource(pack)
                .insert_resource(test_hero(1))
                .insert_resource(crate::fight::Rules::default())
                .insert_resource(crate::fight::Experience::default())
                .insert_resource(Tables::of_items(&[(7900, WEAPON, 0)]))
                .add_systems(Update, send);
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
            let mut body = app.world_mut().spawn((
                crate::hero::Body::standing(),
                crate::fight::Health {
                    current: health,
                    most: 100,
                    level: 1,
                },
            ));
            if dies {
                body.insert(crate::npcs::Dies::default());
            }
            app.update();
            assert!(
                app.world()
                    .resource::<crate::pickup::Pack>()
                    .grid
                    .at((0, 0))
                    .is_some()
            );
            assert!(app.world().resource::<WeaponSets>().halves[0][1].is_none());
        }
    }

    #[test]
    fn arm_and_choose_handle_socketless_swaps_for_edit_reselect_load_and_import() {
        use bevy::asset::AssetApp;

        let make_app = || {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default()))
                .init_asset::<bevy::gltf::Gltf>()
                .init_asset::<bevy::gltf::GltfNode>()
                .add_message::<crate::arsenal::Rearm>()
                .add_message::<Hurled>()
                .add_message::<crate::sfx::Play>()
                .add_message::<crate::voices::NotMine>()
                .insert_resource(crate::controls::Controls::default())
                .insert_resource(ButtonInput::<KeyCode>::default())
                .insert_resource(ButtonInput::<MouseButton>::default())
                .insert_resource(crate::hud::Pointer(None))
                .insert_resource(UiScale(1.0))
                .insert_resource(bar::Shown(5))
                .insert_resource(Locked(false))
                .insert_resource(ArmState::default())
                .insert_resource(Reequip::default())
                .insert_resource(crate::fight::Rules::default())
                .insert_resource(crate::fight::Experience::default())
                .insert_resource(test_hero(4))
                .insert_resource(crate::npcs::Npcs::with_test_weapons(&[
                    (1711, 1, "models/dwarf_warhammer.glb"),
                    (7903, 1, "models/sword.glb"),
                ]))
                .insert_resource(crate::arsenal::Maker {
                    assets: std::path::PathBuf::new(),
                    model: String::new(),
                    presets: ["", "", ""],
                    kind: 4,
                    record: opensacred_data::tables::Creature {
                        id: 4,
                        class: 0,
                        flags: 0,
                        experience: [0, 0],
                        base: [0; 6],
                        skills: [0; 2],
                        skills_extra: [0; 16],
                        speed: [100, 200],
                        bonus: [[0; 2]; 6],
                        bonus_value: [0; 6],
                        bonus_class: [0; 6],
                        damping: [[0; 5]; 4],
                    },
                    hits: std::collections::HashMap::new(),
                    points: std::collections::HashMap::new(),
                    worn: Vec::new(),
                    words: std::collections::HashMap::new(),
                })
                .add_systems(Update, (choose, arm).chain());
            app.world_mut().spawn(Window {
                resolution: (1024, 768).into(),
                ..default()
            });
            app.world_mut().spawn((
                crate::hero::Body::standing(),
                crate::fight::Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
            ));
            let empty_gltf = app
                .world_mut()
                .resource_mut::<Assets<bevy::gltf::Gltf>>()
                .add(bevy::gltf::Gltf {
                    scenes: Vec::new(),
                    named_scenes: Default::default(),
                    meshes: Vec::new(),
                    named_meshes: Default::default(),
                    materials: Vec::new(),
                    named_materials: Default::default(),
                    nodes: Vec::new(),
                    named_nodes: Default::default(),
                    skins: Vec::new(),
                    named_skins: Default::default(),
                    default_scene: None,
                    animations: Vec::new(),
                    named_animations: Default::default(),
                    source: None,
                });
            (app, empty_gltf)
        };
        let ids = |sets: &WeaponSets, slot: usize| {
            [
                sets.halves[slot][0].as_ref().map(|d| d.item),
                sets.halves[slot][1].as_ref().map(|d| d.item),
            ]
        };

        // 1. Active-set edit (`sets.halves[0]` changed while `selected == 0`) swaps halves.
        let (mut app, socketless) = make_app();
        let mut init = WeaponSets::default();
        init.halves[0] = [None, Some(weapon_dropped(7903))];
        app.insert_resource(init);
        app.update(); // Initial template frame (`ArmState.held` initialized to set 0).
        app.world_mut().resource_mut::<WeaponSets>().halves[0] =
            [Some(weapon_dropped(1711)), Some(weapon_dropped(7903))];
        app.world_mut().resource_mut::<ArmState>().loading = Some((1711, socketless.clone()));
        app.update();
        assert_eq!(
            ids(app.world().resource::<WeaponSets>(), 0),
            [Some(7903), Some(1711)]
        );
        assert_eq!(
            app.world_mut()
                .resource_mut::<Messages<crate::arsenal::Rearm>>()
                .drain()
                .count(),
            1
        );

        // 2. Save load (`Mode::Loaded`) with `selected = 2` (`!= 0`) and both hands occupied
        //    does NOT swap, then pressing active-set key `3` (`choose`) re-runs `0x6E1690` and swaps.
        let (mut app, socketless) = make_app();
        let mut template = WeaponSets::default();
        template.halves[0] = [None, Some(weapon_dropped(7903))];
        app.insert_resource(template);
        app.update(); // `ArmState.held` now holds `(template, _, 0)` as before `HeroSpawn`.
        let mut loaded = WeaponSets {
            selected: 2,
            ..WeaponSets::default()
        };
        loaded.halves[2] = [Some(weapon_dropped(1711)), Some(weapon_dropped(7903))];
        app.insert_resource(loaded);
        app.insert_resource(Reequip::of(Mode::Loaded));
        app.world_mut().resource_mut::<ArmState>().loading = Some((1711, socketless.clone()));
        app.update();
        assert_eq!(
            ids(app.world().resource::<WeaponSets>(), 2),
            [Some(1711), Some(7903)]
        );
        // Active-set re-key `3` (`Digit3`) swaps set 2's halves.
        app.world_mut()
            .resource_mut::<Messages<crate::arsenal::Rearm>>()
            .clear();
        app.world_mut().resource_mut::<ArmState>().loading = Some((1711, socketless.clone()));
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Digit3);
        app.update();
        assert_eq!(
            ids(app.world().resource::<WeaponSets>(), 2),
            [Some(7903), Some(1711)]
        );
        assert_eq!(
            app.world_mut()
                .resource_mut::<Messages<crate::arsenal::Rearm>>()
                .drain()
                .count(),
            1
        );

        // 3. Save load (`Mode::Loaded`) with `selected = 0` and `[Some(1711), None]` moves 1711
        //    into half 1 so `WeaponSets` stays aligned with `0x555300`.
        let (mut app, socketless) = make_app();
        app.insert_resource(WeaponSets::default());
        app.update();
        let mut loaded_alone = WeaponSets::default();
        loaded_alone.halves[0] = [Some(weapon_dropped(1711)), None];
        app.insert_resource(loaded_alone);
        app.insert_resource(Reequip::of(Mode::Loaded));
        app.world_mut().resource_mut::<ArmState>().loading = Some((1711, socketless.clone()));
        app.update();
        assert_eq!(
            ids(app.world().resource::<WeaponSets>(), 0),
            [None, Some(1711)]
        );

        // 4. Exported-hero import (`Mode::Select`) with `selected = 0` and `[Some(1711), Some(7903)]`
        //    swaps halves (`0x6E0070` -> `0x6E1690`).
        let (mut app, socketless) = make_app();
        app.insert_resource(WeaponSets::default());
        app.update();
        let mut imported = WeaponSets::default();
        imported.halves[0] = [Some(weapon_dropped(1711)), Some(weapon_dropped(7903))];
        app.insert_resource(imported);
        app.insert_resource(Reequip::of(Mode::Select));
        app.world_mut().resource_mut::<ArmState>().loading = Some((1711, socketless));
        app.update();
        assert_eq!(
            ids(app.world().resource::<WeaponSets>(), 0),
            [Some(7903), Some(1711)]
        );
    }

    #[test]
    fn clicking_a_weapon_set_while_holding_a_smith_upgrade_lifts_occupied_and_refuses_empty_or_locked()
     {
        let make_item = |item| Dropped {
            kind: opensacred_rules::drops::Kind::Other,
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
        let tables =
            Tables::of_items(&[(1711, 5, 0), (8000, opensacred_rules::smith::UPGRADES, 0)])
                .with_requirements(&[(8000, [50, 0, 0, 0, 0, 50, 0, 0])]);
        let rules = crate::fight::Rules::default();
        let wearer = Wearer {
            creature: 1,
            level: 1,
            attributes: Some([10.0; 6]),
            skills: Some(&[]),
        };
        let mut world = World::new();
        world.init_resource::<Messages<crate::voices::NotMine>>();
        let run = |world: &mut World,
                   sets: &mut WeaponSets,
                   locked: bool,
                   pack: &mut crate::pickup::Pack| {
            let count = sets.halves.len();
            let slot = bar::weapon_slot(0, count);
            let at = slot + Vec2::splat(16.0);
            let mut state: bevy::ecs::system::SystemState<MessageWriter<crate::voices::NotMine>> =
                bevy::ecs::system::SystemState::new(world);
            let mut refusals = state.get_mut(world).expect("refusals");
            let moved = edit(
                0,
                at,
                count,
                sets,
                locked,
                pack,
                &tables,
                (&wearer, &rules),
                &mut refusals,
            );
            state.apply(world);
            let not_mine: Vec<crate::voices::NotMine> = world
                .resource_mut::<Messages<crate::voices::NotMine>>()
                .drain()
                .collect();
            (moved, not_mine)
        };

        // 1. Occupied unlocked set: lifts weapon onto cursor, discards upgrade, no NotMine.
        let mut sets = WeaponSets::default();
        sets.halves[0][1] = Some(make_item(1711));
        let mut pack = crate::pickup::Pack::default();
        pack.hold(make_item(8000), (1, 1));
        let (moved, refusals) = run(&mut world, &mut sets, false, &mut pack);
        assert!(moved);
        assert_eq!(pack.held.as_ref().map(|h| h.dropped.item), Some(1711));
        assert!(sets.halves[0][1].is_none());
        assert!(refusals.is_empty());

        // 2. Empty set while holding high-level upgrade: keeps upgrade, emits NotMine { level: false }.
        let mut pack = crate::pickup::Pack::default();
        pack.hold(make_item(8000), (1, 1));
        let (moved, refusals) = run(&mut world, &mut sets, false, &mut pack);
        assert!(!moved);
        assert_eq!(pack.held.as_ref().map(|h| h.dropped.item), Some(8000));
        assert_eq!(refusals, [crate::voices::NotMine { level: false }]);

        // 3. Locked occupied set while holding high-level upgrade: keeps upgrade, emits NotMine { level: false }.
        sets.halves[0][1] = Some(make_item(1711));
        let (moved, refusals) = run(&mut world, &mut sets, true, &mut pack);
        assert!(!moved);
        assert_eq!(pack.held.as_ref().map(|h| h.dropped.item), Some(8000));
        assert_eq!(sets.halves[0][1].as_ref().map(|d| d.item), Some(1711));
        assert_eq!(refusals, [crate::voices::NotMine { level: false }]);
    }

    #[test]
    fn arm_ignores_out_of_range_selected_set() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<bevy::gltf::Gltf>()
            .init_asset::<bevy::gltf::GltfNode>()
            .add_message::<crate::arsenal::Rearm>()
            .add_message::<Hurled>();
        let sets = WeaponSets {
            selected: SETS + 3,
            ..Default::default()
        };
        app.insert_resource(sets);
        app.insert_resource(ArmState::default());
        app.insert_resource(crate::npcs::Npcs::with_test_weapons(&[]));
        app.insert_resource(crate::arsenal::Maker {
            assets: std::path::PathBuf::new(),
            model: String::new(),
            presets: ["", "", ""],
            kind: 4,
            record: opensacred_data::tables::Creature {
                id: 4,
                class: 0,
                flags: 0,
                experience: [0, 0],
                base: [0; 6],
                skills: [0; 2],
                skills_extra: [0; 16],
                speed: [100, 200],
                bonus: [[0; 2]; 6],
                bonus_value: [0; 6],
                bonus_class: [0; 6],
                damping: [[0; 5]; 4],
            },
            hits: std::collections::HashMap::new(),
            points: std::collections::HashMap::new(),
            worn: Vec::new(),
            words: std::collections::HashMap::new(),
        });
        app.add_systems(Update, arm);

        app.update();
        assert_eq!(
            app.world()
                .resource::<Messages<crate::arsenal::Rearm>>()
                .len(),
            0
        );
    }
}
