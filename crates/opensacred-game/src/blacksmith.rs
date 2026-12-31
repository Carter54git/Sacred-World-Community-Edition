//! The blacksmith's window (#1662; docs/re/blacksmith.md): a creature of `+0x200` bit `0x1000`
//! (`quests::SMITH`) without a dialogue shows, as the hero speaks to it (`talk`, `0x52AB70`), the
//! inventory and the smith's window (`cUI_Blacksmith`, `UI_WND_BLACKSMITH`) at the screen's top
//! left, 640 × 352 (`0x6A4F30`, `0x6A33A0`): its panel tinted `0x9F000000` within its frame, the
//! text `UI_BLACKSMITH_MAKE`, a grid of 3 × 5 cells over the image 169 that takes one weapon,
//! shield or piece of armour, the smith's portrait, the three buttons of his upgrades (259, 260
//! and 261), the item's first four sockets (249 empty, 250 filled, the arrows 251 between them)
//! with the items in them or waiting for them as their models, an upgrade's 1.9 times its size,
//! the work's button (258, 256 lit) and the price under it, red where the gold falls short.
//!
//! Its presses (`0x6A4380`): an item of the cursor that the smith works, a weapon, a shield or a
//! piece of armour with a socket (`smith::worked`, #1821), goes into the grid at the cell under
//! it, the item there before onto the cursor; the grid's item onto the empty cursor;
//! either way what waited for the sockets goes back into the backpack, an upgrade lost (`0x6A3080`).
//! A button puts an upgrade of the smith's tier onto a cursor that holds nothing or another upgrade
//! (`opensacred_rules::smith::upgrade`), which no grid takes and a press on the window's ground
//! drops. A press on an empty socket swaps what waits there with the cursor's item where it may go
//! into a socket; a press on a filled one with the cursor empty takes its item out onto the cursor,
//! every socket emptied and what waited forgotten (`0x6A27B0`, `smith::take_out`). The work's
//! button, where something waits and the hero has the price, takes the gold and puts each waiting
//! item into the next socket by the smith's tier (`0x6A2660`, `smith::fill`), with the smith's
//! sound; the window's other presses are silent (#1821). As the inventory hides, the grid's item
//! and what waits go back into the backpack, those without room dropped at the smith's feet
//! (`0x6A3080`).
//!
//! Its tooltips (#1821): a button's upgrade's, a socket's item's and the grid's item's under the
//! pointer, which the tooltips show ([`hovered`]); and beside the grid the lines of what waits
//! ([`waiting`]).
//!
//! The Dwarf smiths by his skill 33 (#1820): his button of the equipment window (`forge`) shows
//! the window with him as the smith ([`open_own`]), of his tier and his price's factor, his third
//! button's picture 1606 and its upgrades; his check of the levels refuses an item above his
//! level and a quarter of his skill (`opensacred_rules::smith::Smith::allows`), so that nothing
//! waits for its work, and the grid's refused item's tooltip shows its level red.

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use opensacred_rules::drops::{Dropped, Kind};
use opensacred_rules::fight::Rules;
use opensacred_rules::inventory::{Grid, held_at};
use opensacred_rules::smith::{self, Button, Smith, Waiting};

use crate::backpack;
use crate::bar::{self, UiImages};
use crate::choice::Layer;
use crate::drops::Tables;
use crate::fixed_step::LoadTracked as _;
use crate::game::{AppState, FONT};
use crate::hud::Pointer;
use crate::inventory::{Shown, screen_point};
use crate::lines::Texts;
use crate::pickup::{Held, Pack};
use crate::tooltip::{Line, Rest, TipRoot, argb, spawn_tip};

/// The window on the original's screen, whose presses do not reach the world.
pub(crate) const WINDOW: Rect = Rect {
    min: Vec2::ZERO,
    max: Vec2::new(640.0, 352.0),
};
/// The panel (`UI_STATIC_BG`: `(0, 16)`, width `640`, height `352 − 28 = 324`, `y = 16..340`)
/// and its tint (`0x6A4F30`).
const PANEL: Rect = Rect {
    min: Vec2::new(0.0, 16.0),
    max: Vec2::new(640.0, 340.0),
};
const PANEL_TINT: Color = Color::srgba(0.0, 0.0, 0.0, 159.0 / 255.0);
/// The frame (`0x6A4F30`): ten pieces of the image 34 down the divider, each at its third anchor
/// right of 502, from 22; twenty along the top at 32 apart, the first 54, the last 55 and the rest
/// 21, each at its second anchor above 18; twenty of the image 14 along the bottom at 340 minus
/// its second anchor (0 in the stock table, so 340); and ten down each side from 20, the image 34
/// and the last 56 on the left at its third anchor less one, 34 and the last 57 on the right at
/// its third anchor from the window's right edge.
const EDGE: u32 = 34;
const DIVIDER_AT: f32 = 502.0;
const DIVIDER_FROM: f32 = 22.0;
const TOP: (u32, u32, u32) = (54, 21, 55);
const TOP_AT: f32 = 18.0;
const BOTTOM: u32 = 14;
const BOTTOM_AT: f32 = 340.0;
const SIDES_LAST: (u32, u32) = (56, 57);
const SIDES_FROM: f32 = 20.0;
const PIECES: u8 = 10;
const ALONG: u8 = 20;
const ALONG_APART: f32 = 32.0;
/// The title (`UI_BLACKSMITH_MAKE` in the font 1), in its rectangle (docs/decisions/interface.md,
/// "Texts placed by Bevy's layout").
const MAKE: &str = "UI_BLACKSMITH_MAKE";
const TITLE: Rect = Rect {
    min: Vec2::new(16.0, 32.0),
    max: Vec2::new(272.0, 56.0),
};
const FONT_SIZE: f32 = 20.0;
const WHITE: u32 = 0xFFFF_FFFF;
/// The grid (the inventory entry `0x5DEC90`): its corner, its columns and rows, and its picture.
pub(crate) const GRID: Vec2 = Vec2::new(16.0, 64.0);
const COLUMNS: u8 = 3;
const ROWS: u8 = 5;
const GRID_IMAGE: u32 = 169;
/// The smith's portrait by his type, else the image 839.
const PORTRAIT: Vec2 = Vec2::new(524.0, 42.0);
const PORTRAIT_DEFAULT: u32 = 839;
/// The three buttons, each with the picture of the upgrade it gives.
const BUTTONS: [(Button, Vec2, u32); 3] = [
    (Button::Grinding, Vec2::new(512.0, 192.0), 259),
    (Button::Hardening, Vec2::new(576.0, 192.0), 260),
    (Button::Refining, Vec2::new(544.0, 256.0), 261),
];
/// The work's button (258, 256 lit) and the price under it (`0xFFFFFF80`, `0xFFFF0020` short).
const WORK: Vec2 = Vec2::new(432.0, 232.0);
const WORK_DARK: u32 = 258;
const WORK_LIT: u32 = 256;
const PRICE: Rect = Rect {
    min: Vec2::new(429.0, 296.0),
    max: Vec2::new(493.0, 320.0),
};
const YELLOW: u32 = 0xFFFF_FF80;
const RED: u32 = 0xFFFF_0020;
const SMALL: f32 = 17.0;
/// The first four sockets, 88 apart from (16, 232), each 249 empty or 250 filled, the arrows 251
/// between them, and an item in one drawn at its centre, 32 along and down.
const SOCKETS: usize = 4;
const SOCKETS_FROM: Vec2 = Vec2::new(16.0, 232.0);
const SOCKET_APART: f32 = 88.0;
const EMPTY: u32 = 249;
const FILLED: u32 = 250;
const ARROW: u32 = 251;
const ARROWS_FROM: Vec2 = Vec2::new(88.0, 256.0);
const SOCKET_CENTRE: Vec2 = Vec2::new(32.0, 32.0);
/// An upgrade's model in a socket, times its size (the float `0x3FF33333`).
const UPGRADE_SCALE: f32 = 1.9;
/// The hints (the style `0x209`): the empty grid's (`0x26DC`), an empty socket's (`0x26DD`) and
/// the work's button's (`0x26D8`), each at its point from its control's corner.
const TIP_GRID: (&str, Vec2) = ("9948", Vec2::new(256.0, 92.0));
const TIP_SOCKET: (&str, Vec2) = ("9949", Vec2::new(48.0, 80.0));
const TIP_WORK: (&str, Vec2) = ("9944", Vec2::new(32.0, 80.0));
/// The render layer of the items' models.
const ITEMS: usize = 18;

/// What waits for an empty socket: an item from the cursor, or an upgrade of a type.
#[derive(Clone, Debug, PartialEq)]
enum Wait {
    Item(Box<Held>),
    Upgrade(u32),
}

/// The smith whose window shows, and what it holds: the item in its grid, by its key and place,
/// and what waits for each of the item's first four sockets.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct Blacksmith {
    pub creature: Entity,
    /// Its creature type, whose portrait the window shows (the event `0x30` (8, id)).
    kind: u32,
    /// Who smiths: the creature, or the Dwarf hero by his skill 33.
    smith: Smith,
    /// The smith's level (`+0x3FE`), which the Dwarf's check of the items takes.
    level: u32,
    /// Its tier (`0x6A2230`), 0 to 5.
    tier: u8,
    /// Whether the Dwarf's button hides the window (the UI event `0x12`), the inventory staying.
    pub(crate) closing: bool,
    /// Pending open sounds (`[ITEMS_PAGE, SMITH_SOUND]`), emitted after `inventory::Opened` so
    /// opening from closed plays them after `SHEET_SHOWS` (`0x6A41F0`, `0x6A42FC`).
    announce: bool,
    items: Vec<(u32, Dropped)>,
    grid: Grid,
    waiting: [Option<Wait>; SOCKETS],
    /// What went back from the sockets and found no room in the backpack, to drop at the smith's
    /// feet (`0x6A3080`).
    fallen: Vec<Dropped>,
}

impl Blacksmith {
    /// The item in the grid.
    fn item(&self) -> Option<&Dropped> {
        self.items.first().map(|(_, dropped)| dropped)
    }

    /// Who smiths.
    pub(crate) fn smith(&self) -> Smith {
        self.smith
    }

    /// Whether the smith works an item of `level` (`0x5C8E90`, `0x6A2DF0`).
    pub(crate) fn allows_level(&self, level: u32) -> bool {
        self.smith.allows(level, self.level)
    }

    /// Whether the smith works the grid's item (`0x6A2DF0`): the Dwarf's check of its level, each
    /// item's by `level_of` (`drops::Tables::item_level`).
    pub(crate) fn allows_item(&self, level_of: impl Fn(&Dropped) -> u32) -> bool {
        self.item()
            .is_none_or(|item| self.allows_level(level_of(item)))
    }

    /// Whether anything waits for the sockets (`0x6A2DF0`), the Dwarf's check allowing the grid's
    /// item and every waiting item or upgrade (`0x5C8E90`).
    fn waits(&self, level_of: impl Fn(&Dropped) -> u32) -> bool {
        let allowed = self.allows_item(&level_of)
            && self.waiting.iter().flatten().all(|wait| match wait {
                Wait::Item(held) => self.smith.allows(level_of(&held.dropped), self.level),
                Wait::Upgrade(kind) => self
                    .smith
                    .allows(level_of(&upgrade_item(*kind)), self.level),
            });
        allowed && self.waiting.iter().any(Option::is_some)
    }

    /// Builds a smith with a single grid item and a waiting item in socket 0 for unit tests.
    #[cfg(test)]
    pub(crate) fn for_test_waiting(grid_item: Dropped, waiting_item: Dropped) -> Self {
        Self::for_test_smith_waiting(Smith::Creature { kind: 688 }, 1, grid_item, waiting_item)
    }

    /// Builds a Dwarf smith at `skill` and `level` with a grid item and a waiting item in socket 0
    /// for unit tests.
    #[cfg(test)]
    pub(crate) fn for_test_dwarf_waiting(
        skill: u8,
        level: u32,
        grid_item: Dropped,
        waiting_item: Dropped,
    ) -> Self {
        Self::for_test_smith_waiting(Smith::Dwarf { skill }, level, grid_item, waiting_item)
    }

    #[cfg(test)]
    fn for_test_smith_waiting(
        smith: Smith,
        level: u32,
        grid_item: Dropped,
        waiting_item: Dropped,
    ) -> Self {
        let mut grid = Grid::new(COLUMNS, ROWS);
        grid.put(1, (0, 0), (1, 1));
        Self {
            creature: Entity::PLACEHOLDER,
            kind: 688,
            smith,
            level,
            tier: 0,
            closing: false,
            announce: false,
            items: vec![(1, grid_item)],
            grid,
            waiting: [
                Some(Wait::Item(Box::new(Held {
                    key: 2,
                    dropped: waiting_item,
                    size: (1, 1),
                }))),
                None,
                None,
                None,
            ],
            fallen: Vec::new(),
        }
    }

    /// The three buttons with their pictures, the Dwarf's third his own (`0xA0DDA8`, the event
    /// `0x30` 8 of a smith of class 8).
    fn buttons(&self) -> [(Button, Vec2, u32); 3] {
        let mut buttons = BUTTONS;
        if matches!(self.smith, Smith::Dwarf { .. }) {
            buttons[2].2 = DWARF_REFINING;
        }
        buttons
    }

    /// The price of putting what waits into the item's sockets (`0x6A2B20`), none where nothing
    /// waits or the grid is empty.
    fn price(&self, (tables, rules): (&Tables, &Rules)) -> Option<i64> {
        let item = self
            .item()
            .filter(|_| self.waits(|dropped| tables.item_level(dropped, rules)))?;
        let waiting: Vec<Waiting> = self
            .waiting
            .iter()
            .flatten()
            .map(|wait| match wait {
                Wait::Item(held) if tables.category(held.dropped.item) == RUNES => Waiting::Rune,
                Wait::Item(held) => Waiting::Worth(tables.worth(&held.dropped)),
                Wait::Upgrade(kind) => Waiting::Worth(tables.price(*kind)),
            })
            .collect();
        Some(smith::price(
            self.smith(),
            tables.worth(item),
            tables.sockets(item),
            &waiting,
        ))
    }

    /// The sockets the window shows of the item, its first four (`0x5BE9C0`).
    fn shown(&self, tables: &Tables) -> usize {
        self.item()
            .map_or(0, |item| tables.sockets(item).min(SOCKETS))
    }

    /// Whether the work's button lights (`0x6A33A0`): the item has a socket, something waits and
    /// the hero has its price.
    fn lit(&self, (tables, rules): (&Tables, &Rules), gold: u32) -> bool {
        self.shown(tables) > 0
            && self
                .price((tables, rules))
                .is_some_and(|price| price <= i64::from(gold))
    }

    /// Takes what waits for the sockets away: the items, the upgrades lost.
    fn forget(&mut self) -> Vec<Held> {
        self.waiting
            .iter_mut()
            .filter_map(Option::take)
            .filter_map(|wait| match wait {
                Wait::Item(held) => Some(*held),
                Wait::Upgrade(_) => None,
            })
            .collect()
    }
}

/// The runes' category, which counts 2,000 in the price as it waits.
const RUNES: u8 = 28;

/// An upgrade of the type `kind` as an item, which the window makes as it goes into a socket.
fn upgrade_item(kind: u32) -> Dropped {
    Dropped {
        kind: Kind::Other,
        item: kind,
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

/// Whether the cursor holds an upgrade (the cursor's kind 5), which only the smith's sockets take.
pub(crate) fn holds_upgrade(pack: &Pack, tables: &Tables) -> bool {
    pack.held
        .as_ref()
        .is_some_and(|held| tables.category(held.dropped.item) == smith::UPGRADES)
}

/// The smith's sound (7108), which the window plays as it shows and as the work is done.
const SMITH_SOUND: u32 = 7108;

/// Shows the smith's window for `creature` with the inventory (`0x52AB70`), his tier by his type
/// and the difficulty, with its sounds.
pub fn open(world: &mut World, creature: Entity) {
    let kind = world
        .get::<crate::ai::Mind>(creature)
        .map_or(0, |mind| mind.creature);
    show_window(world, creature, kind, (Smith::Creature { kind }, 0));
}

/// Shows the smith's window with the Dwarf hero `hero` of type `kind` and level `level` as the
/// smith by his skill 33's value `skill` (his button of the equipment window, `0x6B6890`: the UI
/// events `0x11` and `0x30` 8 with his id).
pub(crate) fn open_own(world: &mut World, hero: Entity, kind: u32, (skill, level): (u8, u32)) {
    show_window(world, hero, kind, (Smith::Dwarf { skill }, level));
}

/// Shows the window of the smith `creature` of type `kind`, who smiths as `smith` at the level
/// `level`, with its sounds.
fn show_window(world: &mut World, creature: Entity, kind: u32, (smith, level): (Smith, u32)) {
    let difficulty = world
        .get_resource::<crate::game::Difficulty>()
        .map(|d| d.0)
        .unwrap_or_default();
    let tier = smith.tier(u8::try_from(difficulty.index()).unwrap_or(0));
    info!("blacksmith: {creature}, a {kind}, shows its window as {smith:?}, of the tier {tier}");
    // The window's show (`0x6A41F0`, `0x6A42FC`) selects the items page (0) of the inventory's tab
    // sheet and plays `[ITEMS_PAGE, SMITH_SOUND]` after the inventory's own `SHEET_SHOWS` (via
    // [`announce`] after `inventory::Opened`), suppressing `inventory::page_sounds` so `7112` is
    // not played twice when switching from Spells or Combos.
    world.insert_resource(Blacksmith {
        creature,
        kind,
        smith,
        level,
        tier,
        closing: false,
        announce: true,
        items: Vec::new(),
        grid: Grid::new(COLUMNS, ROWS),
        waiting: [const { None }; SOCKETS],
        fallen: Vec::new(),
    });
    if let Some(mut opening) = world.get_resource_mut::<crate::inventory::Opening>() {
        opening.0 = None;
    }
    if let Some(mut page) = world.get_resource_mut::<crate::inventory::Page>() {
        page.0 = 0;
    }
    if let Some(mut suppress) = world.get_resource_mut::<crate::inventory::SuppressPageSound>() {
        suppress.0 = true;
    } else {
        world.insert_resource(crate::inventory::SuppressPageSound(true));
    }
    if let Some(mut shown) = world.get_resource_mut::<Shown>()
        && !shown.0
    {
        shown.0 = true;
    }
}

/// Keeps an open Dwarf smith's live effective skill 33 (`HeroArts::skills`, defaulting to `0` and
/// clamped to `255`) and hero level (`Experience.level`) current while keeping the cached `tier`
/// fixed (`0x6A2B20`, `0x6A2DF0`, `0x6A33A0`; docs/re/blacksmith.md, "The Dwarf's smithing").
fn sync_dwarf(
    smith: Option<ResMut<Blacksmith>>,
    arts: Option<Res<crate::arts::HeroArts>>,
    experience: Option<Res<crate::fight::Experience>>,
) {
    let Some(mut smith) = smith else {
        return;
    };
    let Smith::Dwarf { skill } = smith.smith else {
        return;
    };
    let live_skill = arts.map_or(skill, |arts| {
        let value = arts
            .skills
            .iter()
            .find(|&&(id, _)| id == crate::forge::FORGE_LORE)
            .map_or(0, |&(_, value)| value);
        u8::try_from(value.min(255)).unwrap_or(255)
    });
    let live_level = experience.map_or(smith.level, |exp| exp.level);
    if skill != live_skill || smith.level != live_level {
        smith.smith = Smith::Dwarf { skill: live_skill };
        smith.level = live_level;
    }
}

/// Emits the blacksmith window's open sounds (`[ITEMS_PAGE, SMITH_SOUND]`) after
/// `inventory::Opened` so they follow `SHEET_SHOWS` when opening from closed (`0x6A41F0`).
fn announce(smith: Option<ResMut<Blacksmith>>, mut sounds: MessageWriter<crate::sfx::Play>) {
    let Some(mut smith) = smith else {
        return;
    };
    if !std::mem::take(&mut smith.announce) {
        return;
    }
    for sound in [crate::inventory::ITEMS_PAGE, SMITH_SOUND] {
        sounds.write(crate::sfx::Play {
            sound: crate::sfx::Of::Id(sound),
            at: None,
            rate: (0.5, crate::sfx::Roll::None),
        });
    }
}

/// Puts `items` into the backpack at their first fits, giving back those without room.
fn into_backpack(pack: &mut Pack, items: Vec<Held>) -> Vec<Dropped> {
    items
        .into_iter()
        .filter_map(|held| {
            let size = held.size;
            (!pack.take(held.dropped.clone(), size)).then_some(held.dropped)
        })
        .collect()
}

/// Takes the window away with the inventory (`0x6A3080`): the grid's item and what waits back
/// into the backpack, an upgrade lost and the cursor's too, those without room dropped at the
/// smith's feet.
fn follow(
    mut commands: Commands,
    shown: Res<Shown>,
    smith: Option<ResMut<Blacksmith>>,
    mut pack: ResMut<Pack>,
    (tables, assets, mut dice): (
        Option<Res<Tables>>,
        Res<AssetServer>,
        ResMut<crate::drops::Dice>,
    ),
    heights: Option<Res<crate::terrain::Heights>>,
    (creatures, heroes): (
        Query<&Transform>,
        Query<&crate::hero::Body, Without<crate::npcs::Dies>>,
    ),
) {
    let (Some(mut smith), Some(tables)) = (smith, tables) else {
        return;
    };
    if !shown.0 || smith.closing {
        let smith = &mut *smith;
        let mut back: Vec<Held> = std::mem::take(&mut smith.items)
            .into_iter()
            .map(|(key, dropped)| {
                let size = smith.grid.remove(key).map_or((1, 1), |placed| placed.size);
                Held { key, dropped, size }
            })
            .collect();
        back.extend(smith.forget());
        if holds_upgrade(&pack, &tables) {
            pack.held = None;
        }
        let left = into_backpack(&mut pack, back);
        smith.fallen.extend(left);
        commands.remove_resource::<Blacksmith>();
    }
    if smith.fallen.is_empty() {
        return;
    }
    let fallen = std::mem::take(&mut smith.fallen);
    let (Ok(at), Some(body)) = (creatures.get(smith.creature), heroes.iter().next()) else {
        return;
    };
    let cell = crate::paths::cell_of(at.translation.x, at.translation.z);
    for dropped in fallen {
        info!("blacksmith: no room for {}, dropped", dropped.item);
        crate::drops::drop_at(
            &mut commands,
            (&assets, &tables, heights.as_deref(), &mut dice),
            (cell, body.level()),
            dropped,
        );
    }
}

/// The corner of the socket `k`.
pub(crate) fn socket_at(k: usize) -> Vec2 {
    SOCKETS_FROM + Vec2::new(SOCKET_APART * f32::from(u8::try_from(k).unwrap_or(0)), 0.0)
}

/// The rectangle of a control of the image `index` at `at`.
fn control(images: &UiImages, index: u32, at: Vec2) -> Rect {
    Rect::from_corners(at, at + images.size(index))
}

/// The socket of the `shown` under the point `at`.
fn socket_under(images: &UiImages, at: Vec2, shown: usize) -> Option<usize> {
    (0..shown).find(|&k| control(images, EMPTY, socket_at(k)).contains(at))
}

/// An item's tooltip's corner from its control's, or from the grid's cell under the pointer
/// (`0x6A33A0`: 48 along and 16 down, the style `0xB`).
const TIP_FROM: Vec2 = Vec2::new(48.0, 16.0);

/// An item whose tooltip the window shows under the pointer: which control's (a grid's cell, a
/// socket, a button), its tooltip's corner, the item, and whether the window's view of an item
/// tells it (`cBsItem3D`) rather than the item's own class, with no row of sockets.
pub(crate) struct Hovered {
    pub key: u32,
    pub corner: Vec2,
    pub dropped: Dropped,
    pub view: bool,
}

/// The item under the point `at` whose tooltip the window shows (`0x6A33A0`): a button's upgrade
/// of the smith's tier, as the view of its type; a filled socket's item, as the view of its type
/// with that socket's values; a waiting item's own, an upgrade's as its view; the grid's item's
/// own with its sockets, at the cell under the pointer.
pub(crate) fn hovered(
    smith: &Blacksmith,
    tables: &Tables,
    images: &UiImages,
    at: Vec2,
) -> Option<Hovered> {
    if let Some((b, &(button, corner, _))) = (0_u32..)
        .zip(&smith.buttons())
        .find(|(_, (_, corner, index))| control(images, *index, *corner).contains(at))
    {
        return Some(Hovered {
            key: 0x200 + b,
            corner: corner + TIP_FROM,
            dropped: upgrade_item(smith::upgrade(button, smith.tier, smith.smith())),
            view: true,
        });
    }
    if let Some(k) = socket_under(images, at, smith.shown(tables)) {
        let filled = smith.item().and_then(|item| item.socketed.get(k));
        let (dropped, view) = match (filled, &smith.waiting[k]) {
            (Some(socket), _) => (socket.item.clone(), true),
            (None, Some(Wait::Item(held))) => (held.dropped.clone(), false),
            (None, Some(Wait::Upgrade(kind))) => (upgrade_item(*kind), true),
            (None, None) => return None,
        };
        return Some(Hovered {
            key: 0x100 + u32::try_from(k).ok()?,
            corner: socket_at(k) + TIP_FROM,
            dropped,
            view,
        });
    }
    let (column, row) = backpack::cell_in(at - GRID, (COLUMNS, ROWS))?;
    let placed = smith.grid.at((column, row))?;
    let (_, dropped) = smith.items.iter().find(|(key, _)| *key == placed.key)?;
    Some(Hovered {
        key: u32::from(row) * u32::from(COLUMNS) + u32::from(column),
        corner: GRID + Vec2::new(f32::from(column), f32::from(row)) * backpack::CELL + TIP_FROM,
        dropped: dropped.clone(),
        view: false,
    })
}

/// What waits for the sockets, in their order, each with whether the window's view of an item
/// tells it (an upgrade), whose lines the window shows beside the grid.
pub(crate) fn waiting(smith: &Blacksmith) -> Vec<(Dropped, bool)> {
    smith
        .waiting
        .iter()
        .flatten()
        .map(|wait| match wait {
            Wait::Item(held) => (held.dropped.clone(), false),
            Wait::Upgrade(kind) => (upgrade_item(*kind), true),
        })
        .collect()
}

/// The presses on the window (`0x6A4380`), in its order: the grid, the sockets, the buttons, the
/// work's button, the window's ground; the right button's press does the work alone, on the work's
/// button, where the gold pays its price (`0x6A4D76`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn press(
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (smith, mut pack, tables, images): (
        Option<ResMut<Blacksmith>>,
        ResMut<Pack>,
        Option<Res<Tables>>,
        Res<UiImages>,
    ),
    (modals, rules): (crate::inventory::Modals, Res<crate::fight::Rules>),
    mut sounds: MessageWriter<crate::sfx::Play>,
) {
    let (Some(mut smith), Some(tables)) = (smith, tables) else {
        return;
    };
    let (left, right) = (
        buttons.just_pressed(MouseButton::Left),
        buttons.just_pressed(MouseButton::Right),
    );
    if modals.blocks() || !(left || right) {
        return;
    }
    let Some(at) = screen_point(&pointer, &ui_scale, &windows).filter(|&at| WINDOW.contains(at))
    else {
        return;
    };
    let smith = &mut *smith;
    if !left {
        if smith.item().is_some()
            && control(&images, WORK_DARK, WORK).contains(at)
            && smith
                .price((&tables, &rules.0))
                .is_some_and(|price| price <= i64::from(pack.gold))
        {
            work(smith, &mut pack, (&tables, &rules.0), &mut sounds);
        }
        return;
    }
    if let Some(cell) = backpack::cell_in(at - GRID, (COLUMNS, ROWS)) {
        press_grid(smith, &mut pack, &tables, (at - GRID, cell));
        return;
    }
    if let Some(k) = socket_under(&images, at, smith.shown(&tables)) {
        press_socket(smith, &mut pack, &tables, k);
        return;
    }
    if let Some(&(button, ..)) = smith
        .buttons()
        .iter()
        .find(|(_, corner, index)| control(&images, *index, *corner).contains(at))
    {
        // An upgrade of the smith's tier onto a cursor that holds nothing or another upgrade.
        if holds_upgrade(&pack, &tables) {
            pack.held = None;
        }
        let kind = smith::upgrade(button, smith.tier, smith.smith());
        if pack.hold(upgrade_item(kind), tables.size(kind)) {
            debug!("blacksmith: the upgrade {kind} onto the cursor");
        }
        return;
    }
    if smith.item().is_some() && control(&images, WORK_DARK, WORK).contains(at) {
        if smith
            .price((&tables, &rules.0))
            .is_some_and(|price| price <= i64::from(pack.gold))
        {
            work(smith, &mut pack, (&tables, &rules.0), &mut sounds);
        }
    } else if holds_upgrade(&pack, &tables) {
        // A press on the window's ground drops the upgrade off the cursor.
        pack.held = None;
    }
}

/// A press on the grid at the point `at` of its cell `cell`: the cursor's item that the smith
/// works into the grid where it fits at the cell, the item there before onto the cursor; else the
/// grid's item onto the empty cursor; either way what waited goes back into the backpack.
fn press_grid(
    smith: &mut Blacksmith,
    pack: &mut Pack,
    tables: &Tables,
    (at, cell): (Vec2, (u8, u8)),
) {
    let Some(held) = pack.held.clone() else {
        if smith.grid.at(cell).is_none() {
            return;
        }
        if let Some((key, dropped)) = smith.items.pop() {
            let size = smith.grid.remove(key).map_or((1, 1), |placed| placed.size);
            debug!("blacksmith: {} out of the grid", dropped.item);
            pack.held = Some(Held { key, dropped, size });
            let waited = smith.forget();
            let left = into_backpack(pack, waited);
            smith.fallen.extend(left);
        }
        return;
    };
    if !smith::worked(
        tables.category(held.dropped.item),
        tables.sockets(&held.dropped),
    ) {
        return;
    }
    let (column, row) = held_at((at.x, at.y), held.size);
    let (Ok(column), Ok(row)) = (u8::try_from(column), u8::try_from(row)) else {
        return;
    };
    let mut grid = Grid::new(COLUMNS, ROWS);
    if !grid.place(held.key, (column, row), held.size) {
        return;
    }
    let old = smith.items.pop().map(|(key, dropped)| {
        let size = smith.grid.remove(key).map_or((1, 1), |placed| placed.size);
        Held { key, dropped, size }
    });
    let waited = smith.forget();
    let left = into_backpack(pack, waited);
    smith.fallen.extend(left);
    info!(
        "blacksmith: {} into the grid, of {} sockets",
        held.dropped.item,
        tables.sockets(&held.dropped)
    );
    smith.grid = grid;
    smith.items.push((held.key, held.dropped));
    pack.held = old;
}

/// A press on the socket `k`: a filled one gives its item back onto the empty cursor, every
/// socket emptied and what waited forgotten (`0x6A27B0`); an empty one swaps what waits there with
/// the cursor's item where it may go into a socket.
fn press_socket(smith: &mut Blacksmith, pack: &mut Pack, tables: &Tables, k: usize) {
    let filled = smith.item().map_or(0, |item| item.socketed.len());
    if k < filled {
        if pack.held.is_some() {
            return;
        }
        let Some((_, item)) = smith.items.first_mut() else {
            return;
        };
        let taken = smith::take_out(item, k);
        smith.waiting = [const { None }; SOCKETS];
        info!(
            "blacksmith: the sockets emptied, {:?} back",
            taken.as_ref().map(|d| d.item)
        );
        if let Some(taken) = taken.filter(|d| tables.category(d.item) != smith::UPGRADES) {
            let size = tables.size(taken.item);
            pack.hold(taken, size);
        }
        return;
    }
    let into = match pack.held.clone() {
        Some(held) => {
            let category = tables.category(held.dropped.item);
            if !smith::socketable(held.dropped.item, category) {
                return;
            }
            Some(if category == smith::UPGRADES {
                Wait::Upgrade(held.dropped.item)
            } else {
                Wait::Item(Box::new(held))
            })
        }
        None => None,
    };
    let out = std::mem::replace(&mut smith.waiting[k], into);
    pack.held = None;
    match out {
        Some(Wait::Item(held)) => pack.held = Some(*held),
        Some(Wait::Upgrade(kind)) => {
            pack.hold(upgrade_item(kind), tables.size(kind));
        }
        None => {}
    }
}

/// The work (`0x6A2660`): the price taken, each waiting item into the item's next socket by the
/// smith's tier, then the smith's sound (the event (14, 2, `0x1E`), `0x6A2789`).
fn work(
    smith: &mut Blacksmith,
    pack: &mut Pack,
    (tables, rules): (&Tables, &Rules),
    sounds: &mut MessageWriter<crate::sfx::Play>,
) {
    let Some(price) = smith.price((tables, rules)) else {
        return;
    };
    let waiting: Vec<Dropped> = smith
        .waiting
        .iter_mut()
        .filter_map(Option::take)
        .map(|wait| match wait {
            Wait::Item(held) => held.dropped,
            Wait::Upgrade(kind) => upgrade_item(kind),
        })
        .collect();
    let tier = smith.tier;
    let Some((_, item)) = smith.items.first_mut() else {
        return;
    };
    pack.add_gold(-price);
    for socket in waiting {
        // Not followed (#6969): in a network game, filling a socket sends event 0x16C (0x5C0810).
        if let Some(refused) = tables.fill(item, socket, tier) {
            info!("blacksmith: {} refused by the sockets", refused.item);
        }
    }
    info!(
        "blacksmith: {} worked for {price} gold, {} left, its sockets {:?}",
        item.item,
        pack.gold,
        item.socketed
            .iter()
            .map(|socket| socket.item.item)
            .collect::<Vec<_>>()
    );
    crate::inventory::play(sounds, SMITH_SOUND);
}

/// The window's container.
#[derive(Component)]
struct Root;

/// The items' models (despawned and respawned on window rebuilds; the persistent camera stays).
#[derive(Component, Clone)]
struct Scene;

/// The persistent camera and render target for the blacksmith window's items.
#[derive(Resource)]
struct Picture {
    /// Material referencing the offscreen render target.
    layer: Handle<Layer>,
    /// Persistent `Camera3d` rendering `ITEMS`, auto-idled by `item_pictures::DrawnOnChange`.
    camera: Entity,
}

/// A grid cell's tint, at its column and row.
#[derive(Component)]
struct Tint((u8, u8));

/// What the window shows, made again as it changes: the lines of what waits too.
#[derive(Clone, Debug, PartialEq)]
struct Look {
    smith: Blacksmith,
    gold: u32,
    waiting: Vec<Line>,
}

/// The lines of what waits beside the grid (`0x6A33A0`): from (124, 58) in a rectangle 160 high,
/// up to seven in the font 1, more in the font 7 in two columns 180 apart, the first as many as
/// the rectangle holds. The font 1's lines step 20 (seen), its text as the title's in its
/// rectangle; the font 7's line and size are its `tmHeight` (`0x64DCB0`, docs/re/interface.md,
/// "The wrapped texts' lines (`cFontTTF2`)").
const WAITING_AT: Vec2 = Vec2::new(124.0, 58.0);
const WAITING_HIGH: f32 = 160.0;
const WAITING_APART: f32 = 180.0;
const WAITING_IN_FONT_1: usize = 7;
const WAITING_LINE: f32 = 20.0;
const WAITING_SMALL: (f32, f32) = (13.0, 13.0);

/// Where each of `count` lines of what waits goes from the corner of the lines, and their font's
/// size: one column in the font 1, or two in the font 7, the second's lines those that the
/// rectangle's height leaves to it.
fn waiting_places(count: usize) -> (Vec<Vec2>, f32) {
    let (step, size) = if count <= WAITING_IN_FONT_1 {
        (WAITING_LINE, FONT_SIZE)
    } else {
        WAITING_SMALL
    };
    let held = (WAITING_HIGH / step).floor();
    let places = (0_u16..)
        .take(count)
        .map(f32::from)
        .map(|k| {
            if k < held || count <= WAITING_IN_FONT_1 {
                Vec2::new(0.0, k * step)
            } else {
                Vec2::new(WAITING_APART, (k - held) * step)
            }
        })
        .collect();
    (places, size)
}

/// The images and places of the window's frame (`0x6A4F30`), by `anchors` and `size` of an image.
fn frame(anchors: impl Fn(u32) -> [f32; 4], size: impl Fn(u32) -> Vec2) -> Vec<(u32, Vec2)> {
    let mut pieces = Vec::new();
    let mut y = DIVIDER_FROM;
    for _ in 0..PIECES {
        pieces.push((EDGE, Vec2::new(DIVIDER_AT + anchors(EDGE)[2], y)));
        y += size(EDGE).y;
    }
    let mut x = 0.0;
    for k in 0..ALONG {
        let piece = match k {
            0 => TOP.0,
            k if k + 1 == ALONG => TOP.2,
            _ => TOP.1,
        };
        pieces.push((piece, Vec2::new(x, TOP_AT - anchors(piece)[1])));
        pieces.push((BOTTOM, Vec2::new(x, BOTTOM_AT - anchors(BOTTOM)[1])));
        x += ALONG_APART;
    }
    let mut y = SIDES_FROM;
    for k in 0..PIECES {
        let (left, right) = if k + 1 == PIECES {
            SIDES_LAST
        } else {
            (EDGE, EDGE)
        };
        pieces.push((left, Vec2::new(anchors(left)[2] - 1.0, y)));
        pieces.push((right, Vec2::new(WINDOW.width() - anchors(right)[2], y)));
        y += size(right).y;
    }
    pieces
}

/// Makes the window as the smith shows it and as it changes, and takes it away as it goes.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn show(
    mut commands: Commands,
    (smith, pack, tables): (Option<Res<Blacksmith>>, Res<Pack>, Option<Res<Tables>>),
    (images, assets, texts): (Res<UiImages>, Res<AssetServer>, Option<Res<Texts>>),
    portraits: Option<Res<crate::talk::Portraits>>,
    (mut targets, mut layers): (ResMut<Assets<Image>>, ResMut<Assets<Layer>>),
    (window, weighing): (Option<Single<&Window>>, crate::tooltip::Weighing),
    (olds, cameras): (
        Query<Entity, Or<(With<Root>, With<Scene>)>>,
        Query<(), With<Camera>>,
    ),
    mut picture_res: Option<ResMut<Picture>>,
    mut was: Local<Option<Look>>,
) {
    let now = smith.as_deref().map(|smith| Look {
        smith: smith.clone(),
        gold: pack.gold,
        waiting: weighing.waiting_lines(&waiting(smith), texts.as_deref()),
    });
    if *was == now {
        return;
    }
    *was = now.clone();
    for old in &olds {
        commands.entity(old).despawn();
    }
    let (Some(look), Some(tables)) = (now, tables) else {
        return;
    };
    let smith = &look.smith;
    let font: Handle<Font> = assets.load_tracked(FONT);
    let root = commands
        .spawn((
            Root,
            crate::cinema::Interface,
            backpack::screen(),
            GlobalZIndex(-1),
        ))
        .id();
    let panel = commands
        .spawn((
            bar::placed(PANEL.min, PANEL.size()),
            BackgroundColor(PANEL_TINT),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(panel);
    let add = |commands: &mut Commands, index: u32, at: Vec2| {
        let piece = commands
            .spawn((
                bar::piece(&images, &assets, index, at, Vec2::ZERO),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(root).add_child(piece);
    };
    for (index, at) in frame(|i| images.anchors(i), |i| images.size(i)) {
        add(&mut commands, index, at);
    }
    // A line of text in its rectangle, centred down it.
    let write = |commands: &mut Commands,
                 (text, rect): (&str, Rect),
                 (colour, size, justify): (u32, f32, JustifyContent)| {
        let mut node = bar::placed(rect.min, rect.size());
        node.justify_content = justify;
        node.align_items = AlignItems::Center;
        let child = commands
            .spawn((node, Pickable::IGNORE))
            .with_child((
                Text::new(text),
                TextFont {
                    font: font.clone().into(),
                    font_size: FontSize::Px(size),
                    ..default()
                },
                TextLayout {
                    linebreak: LineBreak::NoWrap,
                    ..default()
                },
                TextColor(argb(colour)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(root).add_child(child);
    };
    // The title in its text's own colour.
    let title = texts
        .as_deref()
        .and_then(|texts| texts.named(MAKE))
        .unwrap_or(MAKE);
    let (title, colour) = crate::master::tagged(title);
    write(
        &mut commands,
        (title, TITLE),
        (
            colour.unwrap_or(WHITE),
            FONT_SIZE,
            JustifyContent::FlexStart,
        ),
    );
    // The smith's portrait by his type, else the default.
    match portraits.as_deref().and_then(|p| p.of(smith.kind)) {
        Some((file, rect)) => {
            let [x, y, w, h] = rect.map(f32::from);
            let mut image = ImageNode::new(crate::hud::image(&assets, file.to_owned()));
            image.rect = Some(Rect::new(x, y, x + w, y + h));
            let portrait = commands
                .spawn((
                    bar::placed(PORTRAIT, Vec2::new(w, h)),
                    image,
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(root).add_child(portrait);
        }
        None => add(&mut commands, PORTRAIT_DEFAULT, PORTRAIT),
    }
    for (_, at, index) in smith.buttons() {
        add(&mut commands, index, at);
    }
    // The grid's picture and its cells' tints.
    add(&mut commands, GRID_IMAGE, GRID);
    for column in 0..COLUMNS {
        for row in 0..ROWS {
            let at = GRID + Vec2::new(f32::from(column), f32::from(row)) * backpack::CELL;
            let cell = commands
                .spawn((
                    bar::placed(at, Vec2::splat(backpack::CELL)),
                    BackgroundColor(Color::NONE),
                    Tint((column, row)),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(root).add_child(cell);
        }
    }
    // The sockets, the arrows between them, the work's button and the price.
    let shown = smith.shown(&tables);
    let filled = smith.item().map_or(0, |item| item.socketed.len());
    for k in 0..shown {
        add(
            &mut commands,
            if k < filled { FILLED } else { EMPTY },
            socket_at(k),
        );
        if k + 1 < shown {
            let arrow = ARROWS_FROM
                + Vec2::new(SOCKET_APART * f32::from(u8::try_from(k).unwrap_or(0)), 0.0);
            add(&mut commands, ARROW, arrow);
        }
    }
    // The work's button with an item in the grid alone.
    if smith.item().is_some() {
        let lit = smith.lit((&tables, weighing.rules()), look.gold);
        add(&mut commands, if lit { WORK_LIT } else { WORK_DARK }, WORK);
    }
    if let Some(price) = smith.price((&tables, weighing.rules())) {
        let colour = if price <= i64::from(look.gold) {
            YELLOW
        } else {
            RED
        };
        write(
            &mut commands,
            (&price.to_string(), PRICE),
            (colour, SMALL, JustifyContent::Center),
        );
    }
    // The lines of what waits, each in a row as high as the title's rectangle
    // (docs/decisions/interface.md, "Texts placed by Bevy's layout").
    let (places, size) = waiting_places(look.waiting.len());
    let high = TITLE.height();
    for (line, at) in look.waiting.iter().zip(places) {
        let place = commands
            .spawn((
                bar::placed(WAITING_AT + at, Vec2::new(WAITING_APART, high)),
                Pickable::IGNORE,
            ))
            .id();
        let row =
            crate::tooltip::line_row(&mut commands, (&images, &assets), &font, line, (high, size));
        commands.entity(place).add_child(row);
        commands.entity(root).add_child(place);
    }
    // The items' picture over the whole window, reusing a persistent camera and render target.
    let scale = window.map_or(1.0, |window| window.height() / bar::SCREEN.y);
    let layer = match picture_res
        .as_deref()
        .filter(|pic| cameras.contains(pic.camera))
    {
        Some(pic) => pic.layer.clone(),
        None => {
            let size = WINDOW.size();
            let target = targets.add(crate::item_pictures::target(crate::item_pictures::pixels(
                size, scale,
            )));
            let layer = layers.add(Layer {
                figures: target.clone(),
            });
            let camera = commands
                .spawn(crate::item_pictures::camera(
                    target,
                    (crate::item_pictures::WindowPixels::Part(size), size),
                    (-2, ITEMS),
                ))
                .id();
            if let Some(ref mut pic) = picture_res {
                pic.layer = layer.clone();
                pic.camera = camera;
            } else {
                commands.insert_resource(Picture {
                    layer: layer.clone(),
                    camera,
                });
            }
            layer
        }
    };
    let picture = commands
        .spawn((
            bar::placed(Vec2::ZERO, WINDOW.size()),
            bevy::ui_render::prelude::MaterialNode(layer),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(picture);
    // The grid's item and the sockets' items, filled or waiting, as their models.
    let mut models: Vec<(u32, Transform)> = Vec::new();
    for placed in &smith.grid.items {
        let Some((_, dropped)) = smith.items.iter().find(|(key, _)| *key == placed.key) else {
            continue;
        };
        if let Some((.., pose)) = tables.look(dropped.item) {
            let mut at = backpack::placement(placed.at, placed.size, pose);
            at.translation += Vec3::new(GRID.x, -GRID.y, 0.0);
            models.push((dropped.item, at));
        }
    }
    let socketed = smith
        .item()
        .map(|item| {
            item.socketed
                .iter()
                .map(|s| s.item.item)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    for (k, waiting) in smith.waiting.iter().enumerate().take(shown) {
        let kind = socketed.get(k).copied().or(match waiting {
            Some(Wait::Item(held)) => Some(held.dropped.item),
            Some(Wait::Upgrade(kind)) => Some(*kind),
            None => None,
        });
        let Some(kind) = kind else {
            continue;
        };
        let Some((.., pose)) = tables.look(kind) else {
            continue;
        };
        let centre = socket_at(k) + SOCKET_CENTRE;
        let mut at = backpack::posed(Vec3::new(centre.x, -centre.y, 0.0), pose);
        if tables.category(kind) == smith::UPGRADES {
            at.scale *= UPGRADE_SCALE;
        }
        models.push((kind, at));
    }
    // The grid's item's sockets' icons over the picture, as the backpack's (`0x5DC430`, the
    // grid's entry 18; seen, #3096).
    for placed in &smith.grid.items {
        if let Some((_, dropped)) = smith.items.iter().find(|(key, _)| *key == placed.key) {
            let at =
                GRID + Vec2::new(f32::from(placed.at.0), f32::from(placed.at.1)) * backpack::CELL;
            let cells =
                Vec2::new(f32::from(placed.size.0), f32::from(placed.size.1)) * backpack::CELL;
            backpack::spawn_item_icons(
                &mut commands,
                (&tables, &images, &assets),
                (dropped, Rect::from_corners(at, at + cells)),
                root,
            );
        }
    }
    for (kind, at) in models {
        let Some((model, texture, _)) = tables.look(kind) else {
            continue;
        };
        let mut entity = commands.spawn((
            Scene,
            backpack::Matte,
            crate::model_effects::ItemType(kind),
            crate::models::scene(&assets, model),
            at,
            RenderLayers::layer(ITEMS),
            DespawnOnExit(AppState::InGame),
        ));
        if let Some(texture) = texture {
            entity.insert(crate::npcs::Retexture::load(&assets, texture));
        }
    }
}

/// Tints the grid's cells as the backpack's (`0x5DC430`): under an item held over the grid by
/// where it would go, green, purple, or red where it would not or the smith works no such item
/// (seen: a torch and a bow of no socket red under the pointer, #1821); else under an item blue,
/// or red where the hero may not use it.
fn tint(
    (smith, pack): (Option<Res<Blacksmith>>, Res<Pack>),
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (wearing, rules, tables): (
        crate::equipment::Wearing,
        Res<crate::fight::Rules>,
        Option<Res<Tables>>,
    ),
    mut tints: Query<(&Tint, &mut BackgroundColor)>,
) {
    let Some(smith) = smith else {
        return;
    };
    let held = pack
        .held
        .as_ref()
        .filter(|_| {
            tables
                .as_deref()
                .is_none_or(|tables| !holds_upgrade(&pack, tables))
        })
        .and_then(|held| {
            let at = screen_point(&pointer, &ui_scale, &windows)? - GRID;
            let worked = tables.as_deref().is_some_and(|tables| {
                smith::worked(
                    tables.category(held.dropped.item),
                    tables.sockets(&held.dropped),
                )
            });
            let (cell, highlight) = smith.grid.held_highlight((at.x, at.y), held.size, worked)?;
            Some((cell, held.size, highlight))
        });
    let wearer = wearing.wearer();
    let refused = |key: u32| {
        smith
            .items
            .iter()
            .find(|(k, _)| *k == key)
            .is_some_and(|(_, dropped)| {
                backpack::refuses(wearer.as_ref(), (&rules, tables.as_deref()), dropped)
            })
    };
    for (tint, mut colour) in &mut tints {
        let wanted = backpack::cell_tint(&smith.grid, held, tint.0, refused, |_| false);
        colour.set_if_neq(BackgroundColor(wanted));
    }
}

/// The controls' hints (the style `0x209`): the empty grid's, an empty socket's with nothing
/// waiting, and the work's button's.
fn tooltip(
    mut commands: Commands,
    time: Res<Time<Real>>,
    (smith, tables, images): (Option<Res<Blacksmith>>, Option<Res<Tables>>, Res<UiImages>),
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (assets, texts): (Res<AssetServer>, Option<Res<Texts>>),
    tips: Query<Entity, With<TipRoot>>,
    mut rest: Local<Rest>,
) {
    let at = smith
        .as_deref()
        .and_then(|_| screen_point(&pointer, &ui_scale, &windows));
    // The controls by number: 0 the grid, 1 the work's button, 2 and on the sockets.
    let over = smith
        .as_deref()
        .zip(tables.as_deref())
        .zip(at)
        .and_then(|((smith, tables), at)| {
            if smith.item().is_none() && backpack::cell_in(at - GRID, (COLUMNS, ROWS)).is_some() {
                Some(0)
            } else if smith.item().is_some() && control(&images, WORK_DARK, WORK).contains(at) {
                Some(1)
            } else {
                let filled = smith.item().map_or(0, |item| item.socketed.len());
                socket_under(&images, at, smith.shown(tables))
                    .filter(|&k| k >= filled && smith.waiting[k].is_none())
                    .and_then(|k| u32::try_from(k + 2).ok())
            }
        });
    let (gone, due) = rest.step(over, time.elapsed_secs());
    if gone {
        for tip in &tips {
            commands.entity(tip).despawn();
        }
    }
    let Some(control) = due else {
        return;
    };
    let ((key, from), corner) = match control {
        0 => (TIP_GRID, GRID),
        1 => (TIP_WORK, WORK),
        k => (TIP_SOCKET, socket_at(usize::try_from(k - 2).unwrap_or(0))),
    };
    if let Some(text) = texts.as_deref().and_then(|texts| texts.named(key)) {
        spawn_tip(&mut commands, &assets, text, corner + from);
    }
}

/// The picture of the button that gives the upgrade of the type `kind` (`0x6A4380`: the cursor of
/// the kind 5 takes the button's image), none for an upgrade that no button gives.
fn picture_of(kind: u32) -> Option<u32> {
    match kind {
        8000..=8005 => Some(BUTTONS[0].2),
        8020..=8025 => Some(BUTTONS[1].2),
        8030..=8035 => Some(BUTTONS[2].2),
        8042..=8047 => Some(DWARF_REFINING),
        _ => None,
    }
}

/// The Dwarf's refining button's picture (`0xA0DDA8`).
const DWARF_REFINING: u32 = 1606;
/// The cursor's upgrade's picture, its centre on the pointer (the hot spot at −32, −32).
const CURSOR_HOT_SPOT: Vec2 = Vec2::new(32.0, 32.0);

/// The cursor's upgrade's picture.
#[derive(Component)]
struct CursorPicture(u32);

/// Shows an upgrade on the cursor as its button's picture, centred on the pointer, over every
/// window; takes it away as the cursor lets it go.
fn cursor_picture(
    mut commands: Commands,
    (pack, tables, images, assets): (
        Res<Pack>,
        Option<Res<Tables>>,
        Res<UiImages>,
        Res<AssetServer>,
    ),
    (pointer, ui_scale): (Res<Pointer>, Res<UiScale>),
    mut pictures: Query<(Entity, &CursorPicture, &mut Node, &mut Visibility)>,
) {
    let wanted = tables
        .as_deref()
        .filter(|tables| holds_upgrade(&pack, tables))
        .and_then(|_| pack.held.as_ref())
        .and_then(|held| picture_of(held.dropped.item));
    for (entity, picture, mut node, mut visibility) in &mut pictures {
        if Some(picture.0) != wanted {
            commands.entity(entity).despawn();
            continue;
        }
        match pointer.0 {
            Some(at) => {
                let corner = at / ui_scale.0.max(0.01) - CURSOR_HOT_SPOT;
                node.left = Val::Px(corner.x);
                node.top = Val::Px(corner.y);
                visibility.set_if_neq(Visibility::Inherited);
            }
            None => {
                visibility.set_if_neq(Visibility::Hidden);
            }
        }
    }
    let Some(index) = wanted.filter(|&index| pictures.iter().all(|(_, p, ..)| p.0 != index)) else {
        return;
    };
    commands.spawn((
        CursorPicture(index),
        bar::piece(&images, &assets, index, Vec2::ZERO, Vec2::ZERO),
        Visibility::Hidden,
        GlobalZIndex(crate::held::OVER_ALL),
        Pickable::IGNORE,
        DespawnOnExit(AppState::InGame),
    ));
}

/// The blacksmith's window.
pub struct BlacksmithPlugin;

impl Plugin for BlacksmithPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                follow,
                sync_dwarf,
                announce,
                press.in_set(crate::frame::Unpaused),
                show,
                tint,
                tooltip,
                cursor_picture,
            )
                .chain()
                .after(crate::inventory::Opened)
                .run_if(in_state(AppState::InGame)),
        )
        .add_systems(OnExit(AppState::InGame), |mut commands: Commands| {
            commands.remove_resource::<Blacksmith>();
            commands.remove_resource::<Picture>();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dwarf_works_what_his_level_and_skill_allow() {
        let item = |level| Dropped {
            level,
            ..upgrade_item(1)
        };
        let dwarf = |grid: u32, waiting: u32| Blacksmith {
            creature: Entity::PLACEHOLDER,
            kind: 8,
            smith: Smith::Dwarf { skill: 5 },
            level: 1,
            tier: 0,
            closing: false,
            announce: false,
            items: vec![(0, item(grid))],
            grid: Grid::new(COLUMNS, ROWS),
            waiting: [
                Some(Wait::Upgrade(8000)),
                Some(Wait::Item(Box::new(Held {
                    key: 1,
                    dropped: item(waiting),
                    size: (1, 1),
                }))),
                None,
                None,
            ],
            fallen: Vec::new(),
        };
        // At level 1 with the skill 5 the most is 2 (`1 + 5/4`), for the grid's item and those
        // that wait.
        let level = |dropped: &Dropped| dropped.level;
        assert!(dwarf(2, 2).waits(level));
        assert!(!dwarf(3, 2).waits(level));
        assert!(!dwarf(3, 2).allows_item(level));
        assert!(!dwarf(2, 3).waits(level));
        assert!(dwarf(2, 3).allows_item(level));
        let mut smith = dwarf(3, 3);
        smith.smith = Smith::Creature { kind: 688 };
        assert!(smith.waits(level));
        assert_eq!(dwarf(2, 2).buttons()[2].2, DWARF_REFINING);
        assert_eq!(smith.buttons()[2].2, 261);
    }

    #[test]
    fn the_frame_runs_round_the_window_and_down_its_divider() {
        let pieces = frame(|_| [0.0, 4.0, 8.0, 0.0], |_| Vec2::new(32.0, 32.0));
        assert_eq!(pieces.len(), 10 + 40 + 20);
        // The divider of 34 from 22 down at 502 and its third anchor.
        assert_eq!(pieces[0], (34, Vec2::new(510.0, 22.0)));
        assert_eq!(pieces[9], (34, Vec2::new(510.0, 310.0)));
        // The top's first 54 and the bottom's 14 at 32 apart, the top's last 55.
        assert_eq!(pieces[10], (54, Vec2::new(0.0, 14.0)));
        assert_eq!(pieces[11], (14, Vec2::new(0.0, 336.0)));
        assert_eq!(pieces[12], (21, Vec2::new(32.0, 14.0)));
        assert_eq!(pieces[48], (55, Vec2::new(608.0, 14.0)));
        // The sides from 20, the last 56 and 57.
        assert_eq!(pieces[50], (34, Vec2::new(7.0, 20.0)));
        assert_eq!(pieces[51], (34, Vec2::new(632.0, 20.0)));
        assert_eq!(pieces[68], (56, Vec2::new(7.0, 308.0)));
        assert_eq!(pieces[69], (57, Vec2::new(632.0, 308.0)));
    }

    #[test]
    fn the_sockets_stand_88_apart() {
        assert_eq!(socket_at(0), Vec2::new(16.0, 232.0));
        assert_eq!(socket_at(3), Vec2::new(280.0, 232.0));
    }

    #[test]
    fn up_to_seven_lines_wait_in_one_column_more_in_two() {
        let (places, size) = waiting_places(5);
        assert_eq!(size, FONT_SIZE);
        assert_eq!(places[4], Vec2::new(0.0, 80.0));
        // The font 7's twelve lines in 160 pixels, the rest 180 along.
        let (places, size) = waiting_places(14);
        assert_eq!(size, 13.0);
        assert_eq!(places[11], Vec2::new(0.0, 143.0));
        assert_eq!(places[12], Vec2::new(180.0, 0.0));
        assert_eq!(places[13], Vec2::new(180.0, 13.0));
    }

    #[test]
    fn the_window_selects_the_items_page_then_sounds_the_smith() {
        let collect_sounds = |app: &mut App| -> Vec<u32> {
            app.world_mut()
                .resource_mut::<bevy::ecs::message::Messages<crate::sfx::Play>>()
                .drain()
                .filter_map(|play| match play.sound {
                    crate::sfx::Of::Id(id) => Some(id),
                    _ => None,
                })
                .collect()
        };

        // 1. Opening from closed plays `[7112, 7000, 7000, 7112]` then `[7112, 7108]`.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Font>()
            .init_asset::<Image>()
            .add_message::<crate::sfx::Play>()
            .init_resource::<Shown>()
            .init_resource::<crate::inventory::Page>()
            .init_resource::<crate::inventory::Opening>()
            .init_resource::<crate::inventory::PendingPageSound>()
            .init_resource::<crate::inventory::SuppressPageSound>()
            .init_resource::<crate::inventory::SortByRows>()
            .init_resource::<UiImages>()
            .add_systems(
                Update,
                (
                    crate::inventory::show.in_set(crate::inventory::Opened),
                    crate::inventory::page_sounds.after(crate::inventory::Opened),
                    announce.after(crate::inventory::Opened),
                ),
            );
        let creature = app.world_mut().spawn_empty().id();
        open(app.world_mut(), creature);
        app.update();
        assert_eq!(
            collect_sounds(&mut app),
            [7112, 7000, 7000, 7112, 7112, 7108]
        );
        assert!(app.world().resource::<Shown>().0);
        assert_eq!(app.world().resource::<crate::inventory::Page>().0, 0);
        assert!(app.world().contains_resource::<Blacksmith>());

        // 2. Opening while Shown(true) on Spells page (1) switches to Page(0) and plays `[7112, 7108]`
        //    without double-playing `7112` via `inventory::page_sounds`.
        app.world_mut().resource_mut::<crate::inventory::Page>().0 = 1;
        app.update();
        let _ = collect_sounds(&mut app);
        open_own(app.world_mut(), creature, 8, (10, 1));
        app.update();
        assert_eq!(app.world().resource::<crate::inventory::Page>().0, 0);
        assert_eq!(collect_sounds(&mut app), [7112, 7108]);

        // 3. Opening while already on Items page (0) still plays `[7112, 7108]`.
        app.update();
        let _ = collect_sounds(&mut app);
        open_own(app.world_mut(), creature, 8, (10, 1));
        app.update();
        assert_eq!(app.world().resource::<crate::inventory::Page>().0, 0);
        assert_eq!(collect_sounds(&mut app), [7112, 7108]);
    }

    #[test]
    fn blacksmith_tint_leaves_overhanging_unworked_item_untinted_and_tints_in_bounds_red() {
        let run_at = |offset: Vec2| {
            let mut pack = Pack::default();
            // Unworked 2x2 item (potion category 9, 0 sockets).
            pack.hold(
                Dropped {
                    kind: opensacred_rules::drops::Kind::Other,
                    item: 5171,
                    level: 1,
                    key: 16,
                    quality: 0,
                    amount: 1,
                    values: None,
                    named: None,
                    socketed: Vec::new(),
                    name_key: 0,
                    script: None,
                },
                (2, 2),
            );
            let mut app = App::new();
            app.insert_resource(Blacksmith {
                creature: Entity::PLACEHOLDER,
                kind: 0,
                smith: Smith::Creature { kind: 0 },
                level: 1,
                tier: 0,
                closing: false,
                announce: false,
                items: Vec::new(),
                grid: Grid::new(COLUMNS, ROWS),
                waiting: [const { None }; SOCKETS],
                fallen: Vec::new(),
            })
            .insert_resource(pack)
            .insert_resource(Pointer(Some(GRID + offset)))
            .insert_resource(UiScale(1.0))
            .insert_resource(crate::fight::Rules::default())
            .insert_resource(crate::fight::Experience::default())
            .insert_resource(Tables::of_items(&[(5171, 9, 0)]))
            .add_systems(Update, tint);
            app.world_mut().spawn(Window {
                resolution: (1024, 768).into(),
                ..default()
            });
            let c0 = app
                .world_mut()
                .spawn((Tint((0, 0)), BackgroundColor(Color::NONE)))
                .id();
            let c_edge = app
                .world_mut()
                .spawn((Tint((COLUMNS - 1, 0)), BackgroundColor(Color::NONE)))
                .id();
            app.update();
            (
                app.world().get::<BackgroundColor>(c0).unwrap().0,
                app.world().get::<BackgroundColor>(c_edge).unwrap().0,
            )
        };

        // In-bounds 2x2 at (0, 0) (offset (16, 16) -> cursor at (24, 24)): tints footprint red.
        let (in_c0, in_edge) = run_at(Vec2::new(24.0, 24.0));
        assert_ne!(in_c0, Color::NONE);
        assert_eq!(in_edge, Color::NONE);

        // Overhanging right edge (col = COLUMNS - 1, width 2): stays completely untinted.
        let edge_x = f32::from(COLUMNS - 1) * crate::backpack::CELL + 24.0;
        let (over_c0, over_edge) = run_at(Vec2::new(edge_x, 24.0));
        assert_eq!(over_c0, Color::NONE);
        assert_eq!(over_edge, Color::NONE);
    }

    #[test]
    fn held_upgrade_does_not_tint_smith_grid_cells_red() {
        let mut pack = Pack::default();
        pack.hold(upgrade_item(8000), (1, 1));
        let mut app = App::new();
        app.insert_resource(Blacksmith {
            creature: Entity::PLACEHOLDER,
            kind: 0,
            smith: Smith::Creature { kind: 0 },
            level: 1,
            tier: 0,
            closing: false,
            announce: false,
            items: Vec::new(),
            grid: Grid::new(COLUMNS, ROWS),
            waiting: [const { None }; SOCKETS],
            fallen: Vec::new(),
        })
        .insert_resource(pack)
        .insert_resource(Pointer(Some(GRID + Vec2::splat(16.0))))
        .insert_resource(UiScale(1.0))
        .insert_resource(crate::fight::Rules::default())
        .insert_resource(crate::fight::Experience::default())
        .insert_resource(Tables::of_items(&[(8000, smith::UPGRADES, 0)]))
        .add_systems(Update, tint);
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });
        let c0 = app
            .world_mut()
            .spawn((Tint((0, 0)), BackgroundColor(Color::NONE)))
            .id();
        app.update();
        assert_eq!(
            app.world().get::<BackgroundColor>(c0).unwrap().0,
            Color::NONE
        );
    }

    #[test]
    fn press_is_blocked_under_modals_and_pause_and_works_when_clear() {
        let run = |paused: bool, busy: bool, halt: bool, esc: bool| {
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Left);
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
                .insert_state(AppState::InGame)
                .add_sub_state::<crate::pause::Play>()
                .add_message::<crate::sfx::Play>()
                .insert_resource(Blacksmith {
                    creature: Entity::PLACEHOLDER,
                    kind: 688,
                    smith: Smith::Creature { kind: 688 },
                    level: 1,
                    tier: 0,
                    closing: false,
                    announce: false,
                    items: Vec::new(),
                    grid: Grid::new(COLUMNS, ROWS),
                    waiting: [const { None }; SOCKETS],
                    fallen: Vec::new(),
                })
                .insert_resource(Pack::default())
                .insert_resource(buttons)
                .insert_resource(Pointer(Some(Vec2::new(512.0, 192.0))))
                .insert_resource(UiScale(1.0))
                .insert_resource(crate::fight::Rules::default())
                .insert_resource(Tables::of_items(&[(8000, smith::UPGRADES, 0)]))
                .insert_resource(UiImages::for_test_entries(&[(
                    usize::try_from(BUTTONS[0].2).unwrap(),
                    [0, 0, 64, 64],
                    [false, false],
                )]))
                .add_systems(Update, press);
            if paused {
                app.world_mut()
                    .resource_mut::<NextState<crate::pause::Play>>()
                    .set(crate::pause::Play::Paused);
                app.update();
                // Re-press after the state transition frame.
                app.world_mut()
                    .resource_mut::<ButtonInput<MouseButton>>()
                    .clear();
                app.world_mut()
                    .resource_mut::<ButtonInput<MouseButton>>()
                    .press(MouseButton::Left);
            }
            if busy {
                app.insert_resource(crate::pause::Busy(true));
            }
            if halt {
                app.insert_resource(crate::pause::Halt::for_test_held());
            }
            if esc {
                app.world_mut().spawn(crate::esc_menu::Window);
            }
            app.world_mut().spawn(Window {
                resolution: (1024, 768).into(),
                ..default()
            });
            app.update();
            app.world().resource::<Pack>().held.is_some()
        };

        assert!(!run(true, false, false, false));
        assert!(!run(false, true, false, false));
        assert!(!run(false, false, true, false));
        assert!(!run(false, false, false, true));
        assert!(run(false, false, false, false));
    }

    #[test]
    fn hidden_work_button_shows_no_tooltip_and_drops_held_upgrade_on_empty_grid() {
        use opensacred_data::text::message;
        // 1. Tooltip hidden when grid is empty, shown when an item is in the grid.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Font>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_secs(1),
            ))
            .insert_resource(Blacksmith {
                creature: Entity::PLACEHOLDER,
                kind: 688,
                smith: Smith::Creature { kind: 688 },
                level: 1,
                tier: 0,
                closing: false,
                announce: false,
                items: Vec::new(),
                grid: Grid::new(COLUMNS, ROWS),
                waiting: [const { None }; SOCKETS],
                fallen: Vec::new(),
            })
            .insert_resource(Tables::of_items(&[(8000, smith::UPGRADES, 0)]))
            .insert_resource(UiImages::for_test_entries(&[(
                usize::try_from(WORK_DARK).unwrap(),
                [0, 0, 64, 64],
                [false, false],
            )]))
            .insert_resource(Texts::of(&format!("{} = Forge\n", message(TIP_WORK.0))))
            .insert_resource(Pointer(Some(WORK + Vec2::splat(10.0))))
            .insert_resource(UiScale(1.0))
            .add_systems(Update, tooltip);
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });
        app.update();
        app.update();
        let count = |app: &mut App| {
            let world = app.world_mut();
            world
                .query_filtered::<Entity, With<TipRoot>>()
                .iter(world)
                .count()
        };
        assert_eq!(count(&mut app), 0);

        app.world_mut()
            .resource_mut::<Blacksmith>()
            .items
            .push((1, upgrade_item(100)));
        app.update();
        app.update();
        assert_eq!(count(&mut app), 1);

        // 2. Left-clicking the hidden work button area with an empty grid drops a held upgrade.
        let mut buttons = ButtonInput::<MouseButton>::default();
        buttons.press(MouseButton::Left);
        let mut pack = Pack::default();
        pack.hold(upgrade_item(8000), (1, 1));
        let mut press_app = App::new();
        press_app
            .add_message::<crate::sfx::Play>()
            .insert_resource(Blacksmith {
                creature: Entity::PLACEHOLDER,
                kind: 688,
                smith: Smith::Creature { kind: 688 },
                level: 1,
                tier: 0,
                closing: false,
                announce: false,
                items: Vec::new(),
                grid: Grid::new(COLUMNS, ROWS),
                waiting: [const { None }; SOCKETS],
                fallen: Vec::new(),
            })
            .insert_resource(pack)
            .insert_resource(buttons)
            .insert_resource(Pointer(Some(WORK + Vec2::splat(10.0))))
            .insert_resource(UiScale(1.0))
            .insert_resource(crate::fight::Rules::default())
            .insert_resource(Tables::of_items(&[(8000, smith::UPGRADES, 0)]))
            .insert_resource(UiImages::for_test_entries(&[(
                usize::try_from(WORK_DARK).unwrap(),
                [0, 0, 64, 64],
                [false, false],
            )]))
            .add_systems(Update, press);
        press_app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });
        press_app.update();
        assert!(press_app.world().resource::<Pack>().held.is_none());
    }

    #[test]
    fn dwarf_syncs_live_skill_33_and_level_while_keeping_cached_tier() {
        let mut item = upgrade_item(100);
        // `damage = [20, 22]` at `scale = 40` computes `item_level == 11`.
        let mut values = opensacred_rules::fight::ItemValues {
            damage: [[20.0, 22.0], [0.0; 2], [0.0; 2], [0.0; 2]],
            scale: 40,
            ..opensacred_rules::fight::ItemValues::default()
        };
        values.sockets[0] = 1;
        item.values = Some(values);
        let mut app = App::new();
        let mut arts = crate::arts::HeroArts {
            arts: opensacred_rules::arts::Arts::default(),
            kind: 8,
            tables: std::sync::Arc::new(opensacred_data::tables::Arts::default()),
            skills: vec![(crate::forge::FORGE_LORE, 25)],
            shortening: opensacred_rules::arts::Shortening::default(),
            combo_uses: None,
            speeds: opensacred_rules::arts::Speeds::default(),
        };
        let tables = Tables::of_items(&[(100, 5, 0), (8000, smith::UPGRADES, 0)])
            .with_prices(&[(100, 1000), (8000, 500)]);
        let rules = crate::fight::Rules::default();
        assert_eq!(tables.item_level(&item, &rules.0), 11);
        let exp = crate::fight::Experience::default();
        assert_eq!(exp.level, 1);
        app.insert_resource(Blacksmith {
            creature: Entity::PLACEHOLDER,
            kind: 8,
            smith: Smith::Dwarf { skill: 25 },
            level: 1,
            tier: 1,
            closing: false,
            announce: false,
            items: vec![(1, item.clone())],
            grid: Grid::new(COLUMNS, ROWS),
            waiting: [Some(Wait::Upgrade(8000)), None, None, None],
            fallen: Vec::new(),
        })
        .insert_resource(arts.clone())
        .insert_resource(exp)
        .add_systems(Update, sync_dwarf);

        let level_of = |d: &Dropped| tables.item_level(d, &rules.0);

        // 1. Level 1, skill 25 -> cap 7 < item level 10.
        app.update();
        let smith = app.world().resource::<Blacksmith>();
        assert!(!smith.allows_item(level_of));
        assert!(smith.price((&tables, &rules.0)).is_none());
        assert_eq!(smith.tier, 1);

        // 2. Raise live skill 33 to 65 (cap 17 >= 10): allowed, price computed at 65, tier still 1.
        arts.skills = vec![(crate::forge::FORGE_LORE, 65)];
        app.insert_resource(arts.clone());
        app.update();
        let p65 = {
            let smith = app.world().resource::<Blacksmith>();
            assert!(smith.allows_item(level_of));
            assert_eq!(smith.tier, 1);
            assert_eq!(smith.smith, Smith::Dwarf { skill: 65 });
            smith.price((&tables, &rules.0)).expect("price at 65")
        };

        // Raise to 105: price strictly drops while cached tier stays 1.
        arts.skills = vec![(crate::forge::FORGE_LORE, 105)];
        app.insert_resource(arts.clone());
        app.update();
        {
            let smith = app.world().resource::<Blacksmith>();
            assert_eq!(smith.tier, 1);
            assert_eq!(smith.smith, Smith::Dwarf { skill: 105 });
            assert!(smith.price((&tables, &rules.0)).expect("price at 105") < p65);
        }

        // 3. Drop skill 33 to 0 while open: window stays open with skill = 0, tier still 1.
        arts.skills.clear();
        app.insert_resource(arts);
        app.update();
        {
            let smith = app.world().resource::<Blacksmith>();
            assert_eq!(smith.tier, 1);
            assert_eq!(smith.smith, Smith::Dwarf { skill: 0 });
            assert!(!smith.allows_item(level_of));
        }

        // 4. Raise hero level to 11 at skill 0: allows_item flips to true.
        app.world_mut()
            .resource_mut::<crate::fight::Experience>()
            .level = 11;
        app.update();
        let smith = app.world().resource::<Blacksmith>();
        assert!(smith.allows_item(level_of));
        assert_eq!(smith.tier, 1);
    }

    #[test]
    fn dwarf_waits_checks_level_of_waiting_upgrades() {
        let mut grid_item = upgrade_item(100);
        grid_item.level = 1;
        let smith = Blacksmith {
            creature: Entity::PLACEHOLDER,
            kind: 8,
            smith: Smith::Dwarf { skill: 0 },
            level: 1,
            tier: 0,
            closing: false,
            announce: false,
            items: vec![(1, grid_item)],
            grid: Grid::new(COLUMNS, ROWS),
            waiting: [Some(Wait::Upgrade(8000)), None, None, None],
            fallen: Vec::new(),
        };
        assert!(!smith.waits(|d| if d.item == 8000 { 5 } else { d.level }));
        assert!(smith.waits(|d| if d.item == 8000 { 1 } else { d.level }));
    }
}
