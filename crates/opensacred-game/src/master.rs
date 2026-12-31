//! The combat master's window (#1540; docs/re/arts.md, "The combat master"): a creature of
//! `+0x200` bit `0x4000` (`quests::WIZARD`) without a dialogue shows, as the hero speaks to it
//! (`talk`, `0x52AB70`), the inventory and the master's window (`cUI_Master`, `UI_WND_MASTER`) at
//! the screen's top left, 640 × 336, its left panel overhanging it to 342: its two panels tinted
//! `0x9F000000` in the trade windows' frame (`trade_frame`, #2940), the master's portrait
//! and title (the text 1198), and its tab sheet's tabs COMBO and EXCHANGE over its COMBO page
//! (`cUI_MasterCombo`, `0x6D1DA0`), the inventory's combos page selected; the inventory's hide
//! hides it.
//!
//! On the COMBO page a combo dropped on the symbol's frame takes its place with its steps, the
//! spells page selected; a press on the frame gives it back. A left press on a step swaps its art
//! with the art on the cursor, at the hero's level of it with its bonus, a right press empties
//! it. Each changed step's price shows under it, the total under the button, in red where the
//! gold is not above the cost, and the count of the steps that hold an art where more than one
//! does; the button lights while a step holds an art and the gold is above the cost, where its
//! press makes the combo (`0x6D22A0`; the original's lights with the gold equal to the cost too,
//! `0x6D26D0`: docs/decisions/arts.md, "Combat master's button lit where a press makes the
//! combo"): the combo set, the gold taken, the page cleared and the combos page selected
//! (`opensacred_rules::combos`).
//!
//! The window and its combos page play the combo master's sound as they show (#1722).
//!
//! The EXCHANGE page (`cUI_MasterLotto`, #1895; `opensacred_rules::exchange`), shown by its tab
//! with the combo master's sound and the inventory's items page: four slots take runes off the
//! cursor; with two to four of them the button, where the gold pays the balance's price of the
//! count, takes it and makes a rune of every class's (two), of the hero's class's (three) or
//! the one of the hero's class's that the arrows beside the result's slot choose (four), the
//! slots emptied; the rune made waits in the result's slot until the left button takes it onto
//! the cursor or the right puts it into the backpack. As the inventory hides, the runes go back
//! into the backpack.
//!
//! A press on an exchange's slot with an item that is no rune on the cursor does nothing, where
//! the original's loses the item (docs/decisions/arts.md, "Exchange slot keeps an item that is no
//! rune"); its controls make no sound of their own, as the original's statics do not.
//!
//! A combo dropped on the symbol selects the spells page, which plays its `UI_CLICK01` every time,
//! where that page shows already too (#3467).

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use opensacred_rules::combos::{self, STEPS, Step};
use opensacred_rules::drops::{Dropped, Kind};
use opensacred_rules::exchange;

use crate::art_slots::HeldArt;
use crate::arts::HeroArts;
use crate::bar::{self, UiImages};
use crate::choice::Layer;
use crate::combos::HeroCombos;
use crate::drops::Tables;
use crate::fixed_step::LoadTracked as _;
use crate::game::{AppState, FONT};
use crate::hud::Pointer;
use crate::inventory::{Page, Shown};
use crate::lines::Texts;
use crate::pickup::{Held, Pack};
use crate::tooltip::{Rest, TipRoot, argb, spawn_tip};

/// The area that the window's two panels cover on the original's screen, the window's 640 × 336
/// (`0x6D1460`) and its left panel's overhang to 342, and the two panels and their tint
/// (`UI_STATIC_BG`, `0x9F000000`): the right one of `(W − 128, 16, 128, H − 12)`, the left one
/// of `(0, 50, 512, 292)`.
pub(crate) const WINDOW: Rect = Rect {
    min: Vec2::ZERO,
    max: Vec2::new(640.0, 342.0),
};
const RIGHT_PANEL: Rect = Rect {
    min: Vec2::new(512.0, 16.0),
    max: Vec2::new(640.0, 340.0),
};
const LEFT_PANEL: Rect = Rect {
    min: Vec2::new(0.0, 50.0),
    max: Vec2::new(512.0, 342.0),
};
const PANEL: Color = Color::srgba(0.0, 0.0, 0.0, 159.0 / 255.0);
/// The portrait's corner in the right panel (the control `+0x158`, `0x6D1460`; **seen**: the
/// image 833 there to the pixel), the title's line and colour (`0xFF0050FF`).
const PORTRAIT: Vec2 = Vec2::new(524.0, 26.0);
/// The masters' types with an interface image of their own for a portrait (`0x6D1180`): the type
/// 317's (`TYPE_NPC_WIZARD`) the image 833, a bald old man (`gui_portraitx01`), and the type 84's
/// (`TYPE_NPC_ORC_CHAMP_2`) 896 (`gui_portraitx17`).
const OWN_PORTRAITS: [(u32, u32); 2] = [(317, 833), (84, 896)];
const TITLE: &str = "1198";
const TITLE_AT: Vec2 = Vec2::new(512.0, 192.0);
const TITLE_COLOUR: u32 = 0xFF00_50FF;
/// The tab sheet's corner (`UI_TABSHEET_MASTER`) and its tabs' texts, the COMBO page's first.
const SHEET: Vec2 = Vec2::new(0.0, 44.0);
const TABS: [&str; 2] = ["UI_MASTER_COMBO", "UI_MASTER_LOTTO"];
/// The COMBO page's title (`UI_COMBO_MAKE`) and its colour.
const MAKE_TITLE: &str = "UI_COMBO_MAKE";
const MAKE_TITLE_AT: Vec2 = Vec2::new(16.0, 62.0);
const YELLOW: u32 = 0xFFFF_FF80;
const WHITE: u32 = 0xFFFF_FFFF;
const RED: u32 = 0xFFFF_0020;
/// The symbol's frame (246, 247 while a combo is on the cursor) and the symbol in it.
const SYMBOL_FRAME: Rect = Rect {
    min: Vec2::new(16.0, 92.0),
    max: Vec2::new(105.0, 180.0),
};
const FRAME: u32 = 246;
const FRAME_LIT: u32 = 247;
const SYMBOL_AT: Vec2 = Vec2::new(27.0, 103.0);
const SYMBOL: f32 = 64.0;
/// The combos' symbol textures (`UI_COMBO1` to `4`, the table's `+0x20`, `0x4D2B10`).
const SYMBOLS: [&str; combos::COMBOS] = ["ui_combo1", "ui_combo2", "ui_combo3", "ui_combo4"];
/// The steps' frames (202), 88 apart from (16, 212), and the arrows between them (251).
const STEP_FRAME: u32 = 202;
const STEPS_FROM: Vec2 = Vec2::new(16.0, 212.0);
const STEP_APART: f32 = 88.0;
const ARROW: u32 = 251;
const ARROWS_FROM: Vec2 = Vec2::new(88.0, 236.0);
/// The button (`+0x884`): 255 grey, 253 lit.
const BUTTON: Rect = Rect {
    min: Vec2::new(432.0, 212.0),
    max: Vec2::new(493.0, 272.0),
};
const BUTTON_GREY: u32 = 255;
const BUTTON_LIT: u32 = 253;
/// The art lines (`name - level`), 24 apart from (144, 92).
const LINES_FROM: Vec2 = Vec2::new(144.0, 92.0);
const LINE_APART: f32 = 24.0;
const LEVEL: &str = "1070";
/// Each changed step's price under it, from (14, 276) 88 apart, the total under the button and
/// the count, with the word of the gold (1082) a line below.
const PRICES_FROM: Vec2 = Vec2::new(14.0, 276.0);
const PRICE_WIDTH: f32 = 68.0;
const TOTAL_AT: Vec2 = Vec2::new(429.0, 276.0);
const TOTAL_WIDTH: f32 = 64.0;
const COUNT_AT: Vec2 = Vec2::new(370.0, 280.0);
const GOLD: &str = "1082";
const GOLD_BELOW: f32 = 16.0;
const FONT_SIZE: f32 = 20.0;
const SMALL: f32 = 17.0;
/// The tooltips: the symbol's frame's while no combo stands in it, an empty step's and the
/// button's, centred 32 along and 80 below their controls' corners.
const TIP_FRAME: &str = "9936";
const TIP_STEP: &str = "9938";
const TIP_BUTTON: &str = "9939";
const TIP_FROM: Vec2 = Vec2::new(32.0, 80.0);

/// The pages of the tab sheet.
const COMBO_PAGE: u8 = 0;
const EXCHANGE_PAGE: u8 = 1;
/// The EXCHANGE page (`cUI_MasterLotto`, #1895; its layout `0x6D5B80`, its draw `0x6D49A0`):
/// its title (the text 9970) where the COMBO page's stands; four slots of the runes from
/// (16, 92), each the image 247 empty and 246 holding a rune, 16 apart; the result's slot (246)
/// at (168, 200) with the arrows 357 and 358 either side of it, the left one's right edge at
/// 169, the right one at the slot's width and 167, each centred down the slot; the button at
/// the COMBO page's; and a rune drawn at its slot's centre 1.5 times its size.
const EXCHANGE_TITLE: &str = "9970";
const SLOTS_FROM: Vec2 = Vec2::new(16.0, 92.0);
const SLOT_GAP: f32 = 16.0;
const SLOT_EMPTY: u32 = 247;
const SLOT_FILLED: u32 = 246;
const RESULT_AT: Vec2 = Vec2::new(168.0, 200.0);
const ARROW_LEFT: u32 = 357;
const ARROW_RIGHT: u32 = 358;
const ARROW_LEFT_EDGE: f32 = 169.0;
const ARROW_RIGHT_FROM: f32 = 167.0;
const RUNE_SCALE: f32 = 1.5;
/// The price where it is not 0: the word of the gold (1082) and the price under it, centred in
/// a rectangle left of the button, yellow or red where the gold falls short (**measured**: their
/// letters from 229 and from 248, centred on 346).
const EXCHANGE_PRICE: Rect = Rect {
    min: Vec2::new(300.0, 225.0),
    max: Vec2::new(392.0, 244.0),
};
/// The hints (the style `0x209`) of an empty slot (9974), of the button (9975) and of the empty
/// result's slot (9976), centred 256 along and 108 below their controls' corners (**seen**), and
/// a rune's tooltip at its slot's corner and 92 along, 16 down (`0x6D49A0`).
const TIP_SLOT: &str = "9974";
const TIP_EXCHANGE: &str = "9975";
const TIP_RESULT: &str = "9976";
const HINT_FROM: Vec2 = Vec2::new(256.0, 108.0);
const RUNE_TIP_FROM: Vec2 = Vec2::new(92.0, 16.0);
/// The render layer of the runes' models.
const RUNES_LAYER: usize = 20;
/// The runes' category, the only items that the slots take (`0x6D5760`: the cursor's kind 1 of
/// the category `0x1C`).
const RUNES: u8 = 28;

/// The files of the combos' symbol textures, found once (`+0x808`, `UI_COMBO1` to `4`).
#[derive(Resource, Default)]
struct Symbols([Option<String>; combos::COMBOS]);

/// Finds the files of the combos' symbol textures once the assets are known.
fn load_symbols(mut commands: Commands, data: Option<Res<crate::game::Data>>) {
    let Some(data) = data else {
        return;
    };
    let mut found = crate::hud::find_textures(&data.0.assets, &SYMBOLS).into_iter();
    commands.insert_resource(Symbols(std::array::from_fn(|_| found.next().flatten())));
}

/// The EXCHANGE page's runes: those in its four slots, as they came off the cursor, and the rune
/// made, waiting in the result's slot.
#[derive(Clone, Debug, Default, PartialEq)]
struct Exchange {
    slots: [Option<Held>; exchange::SLOTS],
    result: Option<Dropped>,
}

impl Exchange {
    /// How many runes the slots hold.
    fn count(&self) -> usize {
        self.slots.iter().flatten().count()
    }

    /// Takes every rune out: those of the slots and the result.
    fn take_all(&mut self) -> Vec<(Dropped, (u8, u8))> {
        let mut all: Vec<(Dropped, (u8, u8))> = self
            .slots
            .iter_mut()
            .filter_map(Option::take)
            .map(|held| (held.dropped, held.size))
            .collect();
        all.extend(self.result.take().map(|dropped| (dropped, (1, 1))));
        all
    }
}

/// The choice of the arrows, kept through the game (`0x17EA250`).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct RuneChoice(exchange::Choice);

/// The master whose window shows, and its pages: the COMBO page's combo dropped on it, its steps
/// as they stood and as they are made; the EXCHANGE page's runes; the page showing.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct Master {
    pub creature: Entity,
    /// Its creature type, whose portrait the window shows (the event `0x2F` (8, id)).
    kind: u32,
    combo: Option<u16>,
    old: [Step; STEPS],
    steps: [Step; STEPS],
    /// Whether the window has just opened: the combos page is then selected.
    opened: bool,
    page: u8,
    exchange: Exchange,
}

impl Master {
    /// Whether the window shows its EXCHANGE page, else its COMBO page.
    pub(crate) fn exchanging(&self) -> bool {
        self.page == EXCHANGE_PAGE
    }

    /// The window of the master `creature` showing its COMBO page with no combo dropped on it,
    /// for the other modules' tests.
    #[cfg(test)]
    pub(crate) fn showing(creature: Entity) -> Self {
        Self {
            creature,
            kind: 317,
            combo: None,
            old: [None; STEPS],
            steps: [None; STEPS],
            opened: false,
            page: COMBO_PAGE,
            exchange: Exchange::default(),
        }
    }
}

/// A rune of the type `rune` as the page makes it (`sdk_OBJ_CREATE_NPOS`): a plain item of it.
fn rune_item(rune: u32) -> Dropped {
    Dropped {
        kind: Kind::Rune,
        item: rune,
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

/// The corner of the slot `k` of the runes, `width` the slot's image's.
fn slot_at(k: usize, width: f32) -> Vec2 {
    SLOTS_FROM
        + Vec2::new(
            (width + SLOT_GAP) * f32::from(u8::try_from(k).unwrap_or(0)),
            0.0,
        )
}

/// The rectangle of the image `index` at `at`.
fn control(images: &UiImages, index: u32, at: Vec2) -> Rect {
    Rect::from_corners(at, at + images.size(index))
}

/// The arrows' rectangles, the left's and the right's, either side of the result's slot.
fn arrows(images: &UiImages) -> (Rect, Rect) {
    let slot = images.size(SLOT_FILLED);
    let (left, right) = (images.size(ARROW_LEFT), images.size(ARROW_RIGHT));
    let down = |size: Vec2| RESULT_AT.y + (slot.y / 2.0).floor() - (size.y / 2.0).floor();
    let left_at = Vec2::new(ARROW_LEFT_EDGE - right.x, down(left));
    let right_at = Vec2::new(slot.x + ARROW_RIGHT_FROM, down(right));
    (
        Rect::from_corners(left_at, left_at + left),
        Rect::from_corners(right_at, right_at + right),
    )
}

/// The rune that four runes would make and the arrows choose, of the hero's class's list.
fn chosen(tables: &Tables, arts: &HeroArts, choice: exchange::Choice) -> Option<u32> {
    let list = exchange::list(Some(arts.kind), &arts.tables, |rune| tables.rune_art(rune));
    choice.of(&list)
}

/// The rune that the result's slot shows: the one made, else with four runes in the slots the
/// one the arrows choose (`0x6D3FD0`, the preview `+0x7B0`).
fn preview(
    master: &Master,
    tables: &Tables,
    arts: &HeroArts,
    choice: exchange::Choice,
) -> Option<u32> {
    master.exchange.result.as_ref().map(|d| d.item).or_else(|| {
        (master.exchange.count() == exchange::SLOTS)
            .then(|| chosen(tables, arts, choice))
            .flatten()
    })
}

/// The window's container.
#[derive(Component)]
struct WindowRoot;

/// The combo master's sound (7110), which the window and its combos page play as they show.
const SHOW_SOUND: u32 = 7110;

/// Shows the master's window for `creature` with the inventory (`0x52AB70`), with its sounds.
pub fn open(world: &mut World, creature: Entity) {
    let kind = world
        .get::<crate::ai::Mind>(creature)
        .map_or(0, |mind| mind.creature);
    info!("master: {creature}, a {kind}, shows its window");
    // The combo master's sound as the window shows (`0x6D1360`: the event (14, 2, `0x20`)) and
    // again as its combos page shows with it (`0x6D24A0`: (14, 2, `0x21`)), #1722.
    for _ in 0..2 {
        world.write_message(crate::sfx::Play {
            sound: crate::sfx::Of::Id(SHOW_SOUND),
            at: None,
            rate: (0.5, crate::sfx::Roll::None),
        });
    }
    world.insert_resource(Master {
        creature,
        kind,
        combo: None,
        old: [None; STEPS],
        steps: [None; STEPS],
        opened: true,
        page: COMBO_PAGE,
        exchange: Exchange::default(),
    });
    if let Some(mut shown) = world.get_resource_mut::<Shown>()
        && !shown.0
    {
        shown.0 = true;
    }
}

/// A text of `global.res` without the colour's tag it may start with (`<colorl=FFFFFF80>`), and
/// that colour, an ARGB word.
pub(crate) fn tagged(text: &str) -> (&str, Option<u32>) {
    let Some(rest) = text.strip_prefix("<color") else {
        return (text, None);
    };
    let Some((tag, words)) = rest.split_once('>') else {
        return (text, None);
    };
    let colour = tag
        .split_once('=')
        .and_then(|(_, hex)| u32::from_str_radix(hex, 16).ok());
    (words, colour)
}

/// The corner of the step `k`.
fn step_at(k: usize) -> Vec2 {
    STEPS_FROM + Vec2::new(STEP_APART * f32::from(u8::try_from(k).unwrap_or(0)), 0.0)
}

/// The step under the point `at`.
fn step_under(at: Vec2) -> Option<usize> {
    (0..STEPS).find(|&k| {
        let corner = step_at(k);
        Rect::from_corners(corner, corner + Vec2::splat(SYMBOL)).contains(at)
    })
}

/// The hero's level of the art `art` with its bonus (`0x580A10`: `u16`, up to 510), none for an
/// art it lacks.
fn level_of(arts: &HeroArts, art: u16) -> Option<u16> {
    let entry = arts.arts.get(art)?;
    Some(u16::from(entry.level) + u16::from(entry.bonus))
}

/// What the cost of `master`'s steps is, and whether the button lights, as a press makes the
/// combo, at `gold` (`0x6D23E0`, `combos::affordable`).
fn priced(master: &Master, gold: u32) -> (u32, bool) {
    let cost = combos::cost(&master.old, &master.steps);
    let lit = master.combo.is_some() && combos::affordable(&master.steps, cost, gold);
    (cost, lit)
}

/// Keeps the window with the inventory: the combos page selected as it opens, the master gone
/// as the inventory hides, the EXCHANGE page's runes back into the backpack (**seen**: the runes
/// of the slots and the result's), those without room dropped at the master's feet (not seen).
fn follow(
    mut commands: Commands,
    shown: Res<Shown>,
    master: Option<ResMut<Master>>,
    (mut page, mut pack): (ResMut<Page>, ResMut<Pack>),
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
    let Some(mut master) = master else {
        return;
    };
    if !shown.0 {
        let runes = master.exchange.take_all();
        let left: Vec<Dropped> = runes
            .into_iter()
            .filter_map(|(dropped, size)| (!pack.take(dropped.clone(), size)).then_some(dropped))
            .collect();
        if let (Some(tables), Ok(at), Some(body)) = (
            tables.as_deref(),
            creatures.get(master.creature),
            heroes.iter().next(),
        ) {
            let cell = crate::paths::cell_of(at.translation.x, at.translation.z);
            for dropped in left {
                info!("master: no room for the rune {}, dropped", dropped.item);
                crate::drops::drop_at(
                    &mut commands,
                    (&assets, tables, heights.as_deref(), &mut dice),
                    (cell, body.level()),
                    dropped,
                );
            }
        }
        commands.remove_resource::<Master>();
        return;
    }
    if master.page != COMBO_PAGE {
        return;
    }
    // The inventory's show selects its items' page: the master's selects the combos' after it.
    if master.opened || shown.is_changed() {
        master.opened = false;
        page.0 = crate::combos_page::PAGE;
    }
}

/// The presses on the COMBO page (`0x6D26D0`): either button on the symbol's frame or the button;
/// left sets and right clears a step.
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources as arguments"
)]
fn press(
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    master: Option<ResMut<Master>>,
    (mut held, mut page): (ResMut<HeldArt>, ResMut<Page>),
    (arts, mut combos): (Option<Res<HeroArts>>, ResMut<HeroCombos>),
    mut pack: ResMut<Pack>,
    modals: crate::inventory::Modals,
    mut sounds: MessageWriter<crate::sfx::Play>,
) {
    if modals.blocks() {
        return;
    }
    let (left, right) = (
        buttons.just_pressed(MouseButton::Left),
        buttons.just_pressed(MouseButton::Right),
    );
    let (Some(mut master), Some(arts)) = (master, arts) else {
        return;
    };
    if !(left || right) || master.page != COMBO_PAGE {
        return;
    }
    let Some(at) = crate::inventory::screen_point(&pointer, &ui_scale, &windows) else {
        return;
    };
    if SYMBOL_FRAME.contains(at) {
        match (held.0, master.combo) {
            // A combo dropped on the frame takes its place with its steps, the spells page
            // selected, which clicks every time (seen, #3118): where it shows already, here, as
            // no page changes (`inventory::page_sounds` clicks for a page that changes).
            (Some(id), _) if crate::combos::is_combo(id) => {
                let steps = combos.get(id).map_or([None; STEPS], |combo| combo.steps);
                master.combo = Some(id);
                master.old = steps;
                master.steps = steps;
                held.0 = None;
                if page.0 == crate::spells_page::PAGE {
                    crate::inventory::play(&mut sounds, crate::inventory::CLICK);
                }
                page.0 = crate::spells_page::PAGE;
            }
            // A press on the symbol gives it back while no item is held on the cursor
            // (docs/decisions/arts.md, "Master's frame keeps what the cursor holds", #5913).
            (None, Some(id)) if pack.held.is_none() => {
                held.0 = Some(id);
                master.combo = None;
                master.old = [None; STEPS];
                master.steps = [None; STEPS];
            }
            // An item or an art on the cursor stays there (docs/decisions/arts.md, "Master's
            // frame keeps what the cursor holds").
            _ => {}
        }
        return;
    }
    if let Some(k) = step_under(at).filter(|_| master.combo.is_some()) {
        if right {
            master.steps[k] = None;
        } else if pack.held.is_none() && held.0.is_none_or(|art| !crate::combos::is_combo(art)) {
            // The step's art onto the cursor, the cursor's into the step at the hero's level,
            // doing nothing while an item is held (docs/decisions/arts.md, "Master's frame keeps
            // what the cursor holds", #5913).
            let into = held.0.and_then(|art| Some((art, level_of(&arts, art)?)));
            if held.0.is_some() && into.is_none() {
                return;
            }
            held.0 = master.steps[k].map(|(art, _)| art);
            master.steps[k] = into;
        }
        return;
    }
    if BUTTON.contains(at) && held.0.is_none() && pack.held.is_none() {
        let (cost, lit) = priced(&master, pack.gold);
        let Some(index) = master.combo.and_then(combos::index_of).filter(|_| lit) else {
            return;
        };
        let steps = master.steps;
        combos.0[index].set(steps, &arts.tables);
        pack.add_gold(-i64::from(cost));
        info!(
            "master: combo {} made of {:?} for {cost} gold, {} left",
            index + 1,
            steps,
            pack.gold
        );
        master.combo = None;
        master.old = [None; STEPS];
        master.steps = [None; STEPS];
        page.0 = crate::combos_page::PAGE;
    }
}

/// A tab of the master's tab sheet, by its page.
#[derive(Component)]
struct MasterTab(u8);

/// A left or right press on a tab shows its page (`cUI_TabControl`, `0x728350`, `0x729260`) with
/// its show's sound, the combo master's (**seen**: the EXCHANGE page's (14, 2, `0x22`)), and
/// selects the inventory's page that goes with it, the combos' or the items' (whose own sound
/// follows, **seen**).
fn select_tab(
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, windows): (Res<Pointer>, Query<&Window>),
    (master, mut page): (Option<ResMut<Master>>, ResMut<Page>),
    tabs: Query<(&MasterTab, &ComputedNode, &UiGlobalTransform)>,
    modals: crate::inventory::Modals,
    mut sounds: MessageWriter<crate::sfx::Play>,
) {
    if modals.blocks() {
        return;
    }
    let Some(mut master) = master else {
        return;
    };
    if !crate::inventory::tab_pressed(&buttons) {
        return;
    }
    let (Some(at), Ok(window)) = (pointer.0, windows.single()) else {
        return;
    };
    let point = at * window.scale_factor();
    let Some(tab) = tabs
        .iter()
        .find(|(_, node, transform)| crate::inventory::tab_clicked(node, transform, point))
        .map(|(tab, ..)| tab.0)
    else {
        return;
    };
    if master.page == tab {
        return;
    }
    master.page = tab;
    crate::inventory::play(&mut sounds, SHOW_SOUND);
    page.0 = if tab == EXCHANGE_PAGE {
        0
    } else {
        crate::combos_page::PAGE
    };
}

/// Marks the master's tab of the page shown the selected one, whose label is white
/// (`inventory::tint_tabs`).
fn choose_tab(
    master: Option<Res<Master>>,
    mut tabs: Query<(&MasterTab, &mut crate::inventory::SheetTab)>,
) {
    let Some(master) = master else {
        return;
    };
    for (tab, mut sheet) in &mut tabs {
        sheet.set_if_neq(crate::inventory::SheetTab::of(tab.0 == master.page));
    }
}

/// The presses on the EXCHANGE page (`0x6D5760`): a slot's swaps its rune with a rune on the
/// cursor, or gives it onto the empty cursor; an arrow's chooses the next or the rune before of
/// the hero's class's list; the button's, with no rune made yet and the gold for the count's
/// price, takes the price and makes the count's rune of the slots' runes; the result's slot's
/// gives the rune made onto the empty cursor by the left button, into the backpack by the right.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn press_exchange(
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (master, mut pack, held): (Option<ResMut<Master>>, ResMut<Pack>, Res<HeldArt>),
    (tables, arts, rules, images): (
        Option<Res<Tables>>,
        Option<Res<HeroArts>>,
        Res<crate::fight::Rules>,
        Res<UiImages>,
    ),
    modals: crate::inventory::Modals,
    (mut choice, mut dice): (ResMut<RuneChoice>, ResMut<crate::drops::Dice>),
) {
    if modals.blocks() {
        return;
    }
    let (Some(mut master), Some(tables), Some(arts)) = (master, tables, arts) else {
        return;
    };
    let (left, right) = (
        buttons.just_pressed(MouseButton::Left),
        buttons.just_pressed(MouseButton::Right),
    );
    if !(left || right) || master.page != EXCHANGE_PAGE {
        return;
    }
    let Some(at) = crate::inventory::screen_point(&pointer, &ui_scale, &windows) else {
        return;
    };
    let width = images.size(SLOT_FILLED).x;
    let runes = &mut master.exchange;
    if let Some(k) = (0..exchange::SLOTS)
        .find(|&k| control(&images, SLOT_FILLED, slot_at(k, width)).contains(at))
    {
        if held.0.is_some() {
            return;
        }
        let rune_held = pack
            .held
            .as_ref()
            .is_some_and(|held| tables.category(held.dropped.item) == RUNES);
        if pack.held.is_some() && !rune_held {
            return;
        }
        let out = runes.slots[k].take();
        runes.slots[k] = pack.held.take();
        pack.held = out;
        return;
    }
    let result = control(&images, SLOT_FILLED, RESULT_AT);
    if result.contains(at) {
        if pack.held.is_some() || held.0.is_some() {
            return;
        }
        let Some(dropped) = runes.result.take() else {
            return;
        };
        let size = tables.size(dropped.item);
        if left {
            pack.hold(dropped, size);
        } else if !pack.take(dropped.clone(), size) {
            runes.result = Some(dropped);
        }
        return;
    }
    let (back, next) = arrows(&images);
    if runes.count() == exchange::SLOTS
        && runes.result.is_none()
        && (back.contains(at) || next.contains(at))
    {
        let count =
            exchange::list(Some(arts.kind), &arts.tables, |rune| tables.rune_art(rune)).len();
        choice.0 = if next.contains(at) {
            choice.0.next(count)
        } else {
            choice.0.previous(count)
        };
        return;
    }
    if !BUTTON.contains(at) || runes.result.is_some() {
        return;
    }
    let count = runes.count();
    let price = rules.0.exchange_price(count);
    if price > pack.gold {
        return;
    }
    // The gold's handler's sound whatever the price, 0 below two runes (`0x57FD80`).
    pack.add_gold(-i64::from(price));
    let art_of = |rune: u32| tables.rune_art(rune);
    let made = match exchange::made(count) {
        exchange::Made::Nothing => None,
        exchange::Made::AnyClass => Some(exchange::draw(
            &exchange::list(None, &arts.tables, art_of),
            &mut dice.0,
        )),
        exchange::Made::OwnClass => Some(exchange::draw(
            &exchange::list(Some(arts.kind), &arts.tables, art_of),
            &mut dice.0,
        )),
        exchange::Made::Chosen => chosen(&tables, &arts, choice.0),
    };
    let Some(rune) = made else {
        return;
    };
    info!("master: {count} runes exchanged for {rune}, {price} gold");
    runes.slots = Default::default();
    runes.result = Some(rune_item(rune));
}

/// What the window shows, made again as it changes.
#[derive(Clone, Debug, PartialEq)]
struct Look {
    master: Master,
    gold: u32,
    combo_held: bool,
    /// The file of the combo symbol currently in the frame (`UI_COMBO<n>`).
    symbol: Option<String>,
    /// The rune that the result's slot shows, made or chosen.
    preview: Option<u32>,
}

/// Makes the window as the master shows it and as it changes, and takes it away as it goes.
#[expect(
    clippy::too_many_lines,
    reason = "the window's pieces read best in their order"
)]
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn show(
    mut commands: Commands,
    (master, pack, held): (Option<Res<Master>>, Res<Pack>, Res<HeldArt>),
    (images, assets, texts): (Res<UiImages>, Res<AssetServer>, Option<Res<Texts>>),
    (arts, portraits, foot, symbols): (
        Option<Res<HeroArts>>,
        Option<Res<crate::talk::Portraits>>,
        Res<crate::trade_frame::Foot>,
        Option<Res<Symbols>>,
    ),
    (tables, choice, rules): (
        Option<Res<Tables>>,
        Res<RuneChoice>,
        Res<crate::fight::Rules>,
    ),
    (mut targets, mut layers, window): (
        ResMut<Assets<Image>>,
        ResMut<Assets<Layer>>,
        Option<Single<&Window>>,
    ),
    roots: Query<Entity, Or<(With<WindowRoot>, With<RuneScene>)>>,
    mut was: Local<Option<Look>>,
) {
    let now = master.as_deref().map(|master| Look {
        master: master.clone(),
        gold: pack.gold,
        combo_held: held.0.is_some_and(crate::combos::is_combo),
        symbol: master
            .combo
            .and_then(combos::index_of)
            .and_then(|index| symbols.as_deref()?.0[index].clone()),
        preview: tables
            .as_deref()
            .zip(arts.as_deref())
            .and_then(|(tables, arts)| preview(master, tables, arts, choice.0)),
    });
    if *was == now {
        return;
    }
    *was = now.clone();
    for root in &roots {
        commands.entity(root).despawn();
    }
    let Some(look) = now else {
        return;
    };
    let master = &look.master;
    let said = |key: &str| {
        texts
            .as_deref()
            .and_then(|texts| texts.named(key))
            .unwrap_or(key)
            .to_owned()
    };
    let font: Handle<Font> = assets.load_tracked(FONT);
    let root = commands
        .spawn((
            WindowRoot,
            crate::cinema::Interface,
            crate::backpack::screen(),
            GlobalZIndex(-1),
        ))
        .id();
    let add = |commands: &mut Commands, bundle: (Node, ImageNode)| {
        let child = commands.spawn((bundle, Pickable::IGNORE)).id();
        commands.entity(root).add_child(child);
    };
    for panel in [RIGHT_PANEL, LEFT_PANEL] {
        let child = commands
            .spawn((
                bar::placed(panel.min, panel.size()),
                BackgroundColor(PANEL),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(root).add_child(child);
    }
    // The frame's pieces over the panels and along the window (`0x6D1460`, as the merchant's,
    // #2940).
    crate::trade_frame::spawn(&mut commands, root, (&images, &assets), &foot);
    // The master's portrait by its type (`0x6D1180`): an interface image of its own, else its
    // dialogue's portrait; and its title.
    if let Some(&(_, index)) = OWN_PORTRAITS.iter().find(|(kind, _)| *kind == master.kind) {
        let (image, node) = bar::piece(&images, &assets, index, PORTRAIT, Vec2::ZERO);
        add(&mut commands, (node, image));
    } else if let Some((file, rect)) = portraits.as_deref().and_then(|p| p.of(master.kind)) {
        let [x, y, w, h] = rect.map(f32::from);
        let mut image = ImageNode::new(crate::hud::image(&assets, file.to_owned()));
        image.rect = Some(Rect::new(x, y, x + w, y + h));
        add(
            &mut commands,
            (bar::placed(PORTRAIT, Vec2::new(w, h)), image),
        );
    }
    let write = |commands: &mut Commands,
                 (text, at, width): (&str, Vec2, f32),
                 (colour, size, justify): (u32, f32, JustifyContent)| {
        let mut node = bar::placed(at, Vec2::new(width, size + 4.0));
        node.flex_direction = FlexDirection::Row;
        node.justify_content = justify;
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
    let (left, centre) = (JustifyContent::FlexStart, JustifyContent::Center);
    write(
        &mut commands,
        (&said(TITLE), TITLE_AT, RIGHT_PANEL.width()),
        (TITLE_COLOUR, FONT_SIZE, centre),
    );
    // The tab sheet's tabs, each marked with its page.
    let labels: Vec<String> = TABS.iter().map(|key| said(key)).collect();
    let sheet = commands
        .spawn((
            bar::placed(SHEET, Vec2::new(640.0, 256.0)),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(sheet);
    let (tabs, each) =
        crate::inventory::spawn_tabs(&mut commands, (&images, &assets), &font, &labels);
    commands.entity(sheet).add_child(tabs);
    for (tab, page) in each.into_iter().zip(0_u8..) {
        commands.entity(tab).insert(MasterTab(page));
    }
    if master.page == EXCHANGE_PAGE {
        let scale = window.map_or(1.0, |window| window.height() / bar::SCREEN.y);
        let page = ExchangeLook {
            look: &look,
            tables: tables.as_deref(),
            price: rules.0.exchange_price(master.exchange.count()),
        };
        show_exchange(
            &mut commands,
            (root, &font, scale),
            (&images, &assets, texts.as_deref()),
            (&mut targets, &mut layers),
            &page,
        );
        return;
    }
    // The COMBO page, its title in its text's own colour.
    let make_title = said(MAKE_TITLE);
    let (make_title, colour) = tagged(&make_title);
    write(
        &mut commands,
        (make_title, MAKE_TITLE_AT, 256.0),
        (colour.unwrap_or(YELLOW), FONT_SIZE, left),
    );
    let piece = |index: u32, at: Vec2| {
        let (image, node) = bar::piece(&images, &assets, index, at, Vec2::ZERO);
        (node, image)
    };
    let frame = if look.combo_held { FRAME_LIT } else { FRAME };
    add(&mut commands, piece(frame, SYMBOL_FRAME.min));
    if master.combo.is_none() {
        return;
    }
    if let Some(file) = look.symbol.as_ref() {
        let mut image = ImageNode::new(crate::hud::image(&assets, file.clone()));
        image.image_mode = NodeImageMode::Stretch;
        add(
            &mut commands,
            (bar::placed(SYMBOL_AT, Vec2::splat(SYMBOL)), image),
        );
    }
    let gold = said(GOLD);
    for k in 0..STEPS {
        let at = step_at(k);
        add(&mut commands, piece(STEP_FRAME, at));
        let step = master.steps[k];
        if let Some(sprites) = step.and_then(|(art, _)| {
            arts.as_deref()
                .and_then(|arts| crate::spells_page::sprites(arts, art))
        }) {
            let (mut node, mut image) = piece(sprites[2], at);
            node.width = Val::Px(SYMBOL);
            node.height = Val::Px(SYMBOL);
            image.image_mode = NodeImageMode::Stretch;
            add(&mut commands, (node, image));
        }
        if k + 1 < STEPS {
            let arrow =
                ARROWS_FROM + Vec2::new(STEP_APART * f32::from(u8::try_from(k).unwrap_or(0)), 0.0);
            add(&mut commands, piece(ARROW, arrow));
        }
        // A changed step's price under it.
        if let Some((_, level)) = step.filter(|_| step != master.old[k]) {
            let place =
                PRICES_FROM + Vec2::new(STEP_APART * f32::from(u8::try_from(k).unwrap_or(0)), 0.0);
            let price = opensacred_rules::combos::step_price(level).to_string();
            write(
                &mut commands,
                (&price, place, PRICE_WIDTH),
                (WHITE, SMALL, centre),
            );
            write(
                &mut commands,
                (&gold, place + Vec2::new(0.0, GOLD_BELOW), PRICE_WIDTH),
                (WHITE, SMALL, centre),
            );
        }
    }
    // The art lines.
    if let (Some(arts), Some(texts)) = (arts.as_deref(), texts.as_deref()) {
        let level = said(LEVEL);
        for (row, &(art, step_level)) in master.steps.iter().flatten().enumerate() {
            let name = crate::combos::art_name(art, arts, texts)
                .map_or_else(|| art.to_string(), str::to_owned);
            let line = format!("{name} - {level} {step_level}");
            let y = LINE_APART * f32::from(u8::try_from(row).unwrap_or(0));
            write(
                &mut commands,
                (&line, LINES_FROM + Vec2::new(0.0, y), 340.0),
                (WHITE, FONT_SIZE, left),
            );
        }
    }
    // The button, the total and the count.
    let (cost, lit) = priced(master, look.gold);
    add(
        &mut commands,
        piece(if lit { BUTTON_LIT } else { BUTTON_GREY }, BUTTON.min),
    );
    let held_steps = master.steps.iter().flatten().count();
    if held_steps > 0 {
        // Yellow where a press makes the combo, where the original's is yellow at the cost too.
        let colour = if combos::makes(cost, look.gold) {
            YELLOW
        } else {
            RED
        };
        write(
            &mut commands,
            (&cost.to_string(), TOTAL_AT, TOTAL_WIDTH),
            (colour, SMALL, centre),
        );
        write(
            &mut commands,
            (&gold, TOTAL_AT + Vec2::new(0.0, GOLD_BELOW), TOTAL_WIDTH),
            (colour, SMALL, centre),
        );
    }
    if held_steps > 1 {
        write(
            &mut commands,
            (&format!("x{held_steps}"), COUNT_AT, 32.0),
            (WHITE, SMALL, left),
        );
    }
}

/// The runes' camera, light and models.
#[derive(Component, Clone)]
struct RuneScene;

/// What the EXCHANGE page shows: the window's look, the items' tables and the count's price.
struct ExchangeLook<'a> {
    look: &'a Look,
    tables: Option<&'a Tables>,
    price: u32,
}

/// A line of `runs` of text and colour in a row from `at`, `width` wide, its texts `justify`d.
fn write_runs(
    commands: &mut Commands,
    (root, font): (Entity, &Handle<Font>),
    (runs, at, width): (&[(String, u32)], Vec2, f32),
    (size, justify): (f32, JustifyContent),
) {
    let mut node = bar::placed(at, Vec2::new(width, size + 4.0));
    node.flex_direction = FlexDirection::Row;
    node.justify_content = justify;
    let line = commands.spawn((node, Pickable::IGNORE)).id();
    for (text, colour) in runs {
        let child = commands
            .spawn((
                Text::new(text.clone()),
                TextFont {
                    font: font.clone().into(),
                    font_size: FontSize::Px(size),
                    ..default()
                },
                TextLayout {
                    linebreak: LineBreak::NoWrap,
                    ..default()
                },
                TextColor(argb(*colour)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(line).add_child(child);
    }
    commands.entity(root).add_child(line);
}

/// Makes the EXCHANGE page (`0x6D49A0`): its title in its text's colours, the slots with their
/// runes, the result's slot with the rune made or chosen, the arrows where four runes wait and
/// none is made, the button lit where a press makes a rune (`0x6D4610`: none made, two runes or
/// more, the price within the gold), and the price where it is not 0.
fn show_exchange(
    commands: &mut Commands,
    (root, font, scale): (Entity, &Handle<Font>, f32),
    (images, assets, texts): (&UiImages, &AssetServer, Option<&Texts>),
    (targets, layers): (&mut Assets<Image>, &mut Assets<Layer>),
    page: &ExchangeLook,
) {
    let master = &page.look.master;
    let runes = &master.exchange;
    let add = |commands: &mut Commands, index: u32, at: Vec2| {
        let piece = commands
            .spawn((
                bar::piece(images, assets, index, at, Vec2::ZERO),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(root).add_child(piece);
    };
    if let Some(title) = texts.and_then(|texts| texts.named(EXCHANGE_TITLE)) {
        write_runs(
            commands,
            (root, font),
            (
                &crate::tooltip::coloured(title),
                MAKE_TITLE_AT,
                RIGHT_PANEL.min.x,
            ),
            (FONT_SIZE, JustifyContent::FlexStart),
        );
    }
    let width = images.size(SLOT_FILLED).x;
    let mut models: Vec<(u32, Vec2)> = Vec::new();
    for (k, slot) in runes.slots.iter().enumerate() {
        let at = slot_at(k, width);
        add(
            commands,
            if slot.is_some() {
                SLOT_FILLED
            } else {
                SLOT_EMPTY
            },
            at,
        );
        if let Some(held) = slot {
            models.push((held.dropped.item, control(images, SLOT_FILLED, at).center()));
        }
    }
    add(commands, SLOT_FILLED, RESULT_AT);
    if let Some(rune) = page.look.preview {
        models.push((rune, control(images, SLOT_FILLED, RESULT_AT).center()));
    }
    // The arrows glow under the pointer (`0x6D5D2D`, `0x6D5DB9`; #3103).
    if runes.count() == exchange::SLOTS && runes.result.is_none() {
        let (back, next) = arrows(images);
        for (index, at) in [(ARROW_LEFT, back.min), (ARROW_RIGHT, next.min)] {
            let arrow = commands
                .spawn((
                    bar::piece(images, assets, index, at, Vec2::ZERO),
                    Pickable::IGNORE,
                    crate::control_glow::Glows,
                ))
                .id();
            commands.entity(root).add_child(arrow);
        }
    }
    let gold = page.look.gold;
    let lit = runes.result.is_none() && runes.count() > 1 && page.price <= gold;
    add(
        commands,
        if lit { BUTTON_LIT } else { BUTTON_GREY },
        BUTTON.min,
    );
    if page.price != 0 {
        let colour = if page.price <= gold { YELLOW } else { RED };
        let word = texts
            .and_then(|texts| texts.named(GOLD))
            .unwrap_or(GOLD)
            .to_owned();
        for (line, at) in [
            (word, EXCHANGE_PRICE.min),
            (
                page.price.to_string(),
                EXCHANGE_PRICE.min + Vec2::new(0.0, EXCHANGE_PRICE.height()),
            ),
        ] {
            write_runs(
                commands,
                (root, font),
                (&[(line, colour)], at, EXCHANGE_PRICE.width()),
                (SMALL, JustifyContent::Center),
            );
        }
    }
    let Some(tables) = page.tables.filter(|_| !models.is_empty()) else {
        return;
    };
    // The runes' models over the whole window, each at its slot's centre.
    let picture = commands
        .spawn((bar::placed(Vec2::ZERO, WINDOW.size()), Pickable::IGNORE))
        .id();
    commands.entity(root).add_child(picture);
    crate::backpack::spawn_picture(
        commands,
        (targets, layers),
        scale,
        (picture, WINDOW.size()),
        (RUNES_LAYER, RuneScene),
    );
    for (rune, centre) in models {
        let Some((model, texture, pose)) = tables.look(rune) else {
            continue;
        };
        let mut at = crate::backpack::posed(Vec3::new(centre.x, -centre.y, 0.0), pose);
        at.scale *= RUNE_SCALE;
        let mut entity = commands.spawn((
            RuneScene,
            crate::backpack::Matte,
            crate::model_effects::ItemType(rune),
            crate::models::scene(assets, model),
            at,
            RenderLayers::layer(RUNES_LAYER),
            DespawnOnExit(AppState::InGame),
        ));
        if let Some(texture) = texture {
            entity.insert(crate::npcs::Retexture::load(assets, texture));
        }
    }
}

/// The rune under the point `at` whose tooltip the EXCHANGE page shows (`0x6D49A0`): a slot's
/// rune, or the result's slot's rune made or chosen, each at its slot's corner and 92 along, 16
/// down: its key there, the corner and the rune.
pub(crate) fn hovered(
    master: &Master,
    (tables, arts, choice): (&Tables, &HeroArts, &RuneChoice),
    images: &UiImages,
    at: Vec2,
) -> Option<(u32, Vec2, Dropped)> {
    if master.page != EXCHANGE_PAGE {
        return None;
    }
    let width = images.size(SLOT_FILLED).x;
    for (k, slot) in (0_u32..).zip(&master.exchange.slots) {
        let corner = slot_at(usize::try_from(k).ok()?, width);
        if control(images, SLOT_FILLED, corner).contains(at) {
            return slot
                .as_ref()
                .map(|held| (k, corner + RUNE_TIP_FROM, held.dropped.clone()));
        }
    }
    if control(images, SLOT_FILLED, RESULT_AT).contains(at) {
        let rune = master
            .exchange
            .result
            .clone()
            .or_else(|| preview(master, tables, arts, choice.0).map(rune_item))?;
        return Some((0x10 + rune.item, RESULT_AT + RUNE_TIP_FROM, rune));
    }
    None
}

/// The controls' tooltips (the style `0x209`): the symbol's frame's while no combo stands in it,
/// an empty step's and the button's.
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn tooltip(
    mut commands: Commands,
    time: Res<Time<Real>>,
    master: Option<Res<Master>>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (assets, texts, images): (Res<AssetServer>, Option<Res<Texts>>, Res<UiImages>),
    (tables, arts, choice): (Option<Res<Tables>>, Option<Res<HeroArts>>, Res<RuneChoice>),
    tips: Query<Entity, With<TipRoot>>,
    mut rest: Local<Rest>,
) {
    let at = master
        .as_deref()
        .and_then(|_| crate::inventory::screen_point(&pointer, &ui_scale, &windows));
    // The EXCHANGE page's: an empty slot's, the button's and the empty result's slot's, by
    // number from 10; a slot's rune's and the result's tooltip are the items' (`tooltip`).
    let exchange_hint = |master: &Master, at: Vec2| {
        let width = images.size(SLOT_FILLED).x;
        if BUTTON.contains(at) {
            return Some(10);
        }
        if control(&images, SLOT_FILLED, RESULT_AT).contains(at) {
            let shown = master.exchange.result.is_some()
                || tables
                    .as_deref()
                    .zip(arts.as_deref())
                    .and_then(|(tables, arts)| preview(master, tables, arts, choice.0))
                    .is_some();
            return (!shown).then_some(11);
        }
        (0..exchange::SLOTS)
            .find(|&k| control(&images, SLOT_FILLED, slot_at(k, width)).contains(at))
            .filter(|&k| master.exchange.slots[k].is_none())
            .and_then(|k| u32::try_from(k + 12).ok())
    };
    // The controls by number: 0 the frame, 1 the button, 2 and on the steps.
    let over = master.as_deref().zip(at).and_then(|(master, at)| {
        if master.page == EXCHANGE_PAGE {
            exchange_hint(master, at)
        } else if SYMBOL_FRAME.contains(at) && master.combo.is_none() {
            Some(0)
        } else if BUTTON.contains(at) {
            Some(1)
        } else {
            step_under(at)
                .filter(|&k| master.combo.is_some() && master.steps[k].is_none())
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
    let width = images.size(SLOT_FILLED).x;
    let (key, corner) = match control {
        0 => (TIP_FRAME, SYMBOL_FRAME.min + TIP_FROM),
        1 => (TIP_BUTTON, BUTTON.min + TIP_FROM),
        10 => (TIP_EXCHANGE, BUTTON.min + HINT_FROM),
        11 => (TIP_RESULT, RESULT_AT + HINT_FROM),
        k @ 12.. => (
            TIP_SLOT,
            slot_at(usize::try_from(k - 12).unwrap_or(0), width) + HINT_FROM,
        ),
        k => (
            TIP_STEP,
            step_at(usize::try_from(k - 2).unwrap_or(0)) + TIP_FROM,
        ),
    };
    if let Some(text) = texts.as_deref().and_then(|texts| texts.named(key)) {
        spawn_tip(&mut commands, &assets, text, corner);
    }
}

/// The combat master's window.
pub struct MasterPlugin;

impl Plugin for MasterPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            load_symbols
                .run_if(resource_exists::<crate::game::Data>)
                .run_if(not(resource_exists::<Symbols>)),
        )
        .add_systems(
            Update,
            (
                follow,
                select_tab,
                choose_tab,
                press,
                press_exchange,
                show,
                tooltip,
            )
                .chain()
                .after(crate::inventory::Opened)
                .run_if(in_state(AppState::InGame)),
        )
        .init_resource::<RuneChoice>()
        .add_systems(
            OnExit(AppState::InGame),
            |mut commands: Commands, mut choice: ResMut<RuneChoice>| {
                commands.remove_resource::<Master>();
                *choice = RuneChoice::default();
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn master(old: [Step; STEPS], steps: [Step; STEPS]) -> Master {
        Master {
            creature: Entity::PLACEHOLDER,
            kind: 317,
            combo: Some(0x200),
            old,
            steps,
            opened: false,
            page: COMBO_PAGE,
            exchange: Exchange::default(),
        }
    }

    #[test]
    fn the_button_lights_where_a_press_makes_the_combo_above_the_cost() {
        let made = master(
            [None; STEPS],
            [Some((1070, 3)), Some((18, 2)), Some((1020, 1)), None],
        );
        // Three steps, each changed: 3 · (300 + 200 + 100) = 1,800 (seen). The gold equal to
        // the cost makes nothing, so the button stays grey (#1743), where the original's lights.
        assert_eq!(priced(&made, 5_000), (1_800, true));
        assert_eq!(priced(&made, 1_801), (1_800, true));
        assert_eq!(priced(&made, 1_800), (1_800, false));
        let empty = master([None; STEPS], [None; STEPS]);
        assert_eq!(priced(&empty, 5_000), (0, false));
    }

    #[test]
    fn a_texts_colour_tag_gives_its_colour() {
        assert_eq!(
            tagged("<colorl=FFFFFF80>Words"),
            ("Words", Some(0xFFFF_FF80))
        );
        assert_eq!(tagged("Words"), ("Words", None));
    }

    #[test]
    fn the_steps_stand_88_apart() {
        assert_eq!(step_under(Vec2::new(20.0, 220.0)), Some(0));
        assert_eq!(step_under(Vec2::new(280.0, 270.0)), Some(3));
        assert_eq!(step_under(Vec2::new(85.0, 220.0)), None);
    }

    /// The hero's entry of `art` at the level `level` with the bonus `bonus`.
    fn entry(art: u16, level: u8, bonus: u8) -> opensacred_rules::arts::Entry {
        opensacred_rules::arts::Entry {
            table: if art < 1000 {
                opensacred_rules::arts::Table::Spells
            } else {
                opensacred_rules::arts::Table::WeaponArts
            },
            art,
            level,
            bonus,
            flags: 0,
            time: 10.0,
            factor: 1.0,
            remaining: 0.0,
        }
    }

    /// The COMBO page of `master` shown on the spells page, the Vampiress holding the arts
    /// `held` (art, level, bonus), `gold` in her pack, a new hero's combos, the cursor holding
    /// `on_cursor` and the button `button` pressed at the point `at` of the original's screen.
    fn pressed(
        master: Master,
        held: &[(u16, u8, u8)],
        (gold, on_cursor): (u32, Option<u16>),
        button: MouseButton,
        at: Vec2,
    ) -> World {
        let mut world = World::new();
        let window = Window::default();
        let offset = (window.width() - bar::SCREEN.x) / 2.0;
        world.spawn(window);
        world.insert_resource(Pointer(Some(at + Vec2::new(offset, 0.0))));
        world.init_resource::<UiScale>();
        let mut buttons = ButtonInput::<MouseButton>::default();
        buttons.press(button);
        world.insert_resource(buttons);
        world.insert_resource(master);
        world.insert_resource(HeldArt(on_cursor));
        world.insert_resource(Page(crate::spells_page::PAGE));
        world.insert_resource(HeroArts {
            kind: 6,
            arts: opensacred_rules::arts::Arts {
                entries: held
                    .iter()
                    .map(|&(art, level, bonus)| entry(art, level, bonus))
                    .collect(),
            },
            ..default()
        });
        world.init_resource::<HeroCombos>();
        let mut pack = Pack::default();
        pack.gold = gold;
        world.insert_resource(pack);
        world.init_resource::<bevy::ecs::message::Messages<crate::sfx::Play>>();
        world
    }

    /// Runs the page's presses once over `world`.
    fn run_press(world: &mut World) {
        use bevy::ecs::system::RunSystemOnce;
        world.run_system_once(press).unwrap();
    }

    /// The sounds of ids that the presses wrote.
    fn played(world: &World) -> Vec<u32> {
        world
            .resource::<bevy::ecs::message::Messages<crate::sfx::Play>>()
            .iter_current_update_messages()
            .filter_map(|play| match play.sound {
                crate::sfx::Of::Id(id) => Some(id),
                crate::sfx::Of::Profile(..) => None,
            })
            .collect()
    }

    /// The middle of the step `k`.
    fn step_middle(k: usize) -> Vec2 {
        step_at(k) + Vec2::splat(SYMBOL / 2.0)
    }

    #[test]
    fn a_combo_dropped_on_the_frame_takes_its_place_with_its_steps_and_clicks_once() {
        // docs/re/arts.md, "The combat master", its flow and its controls' sounds.
        let steps = [Some((1022, 2)), None, Some((1030, 1)), None];
        let id = HeroCombos::default().0[1].id;
        for page in [crate::combos_page::PAGE, crate::spells_page::PAGE] {
            let mut world = pressed(
                Master::showing(Entity::PLACEHOLDER),
                &[],
                (0, Some(id)),
                MouseButton::Left,
                SYMBOL_FRAME.center(),
            );
            world.resource_mut::<HeroCombos>().0[1].steps = steps;
            world.resource_mut::<Page>().0 = page;
            run_press(&mut world);
            let master = world.resource::<Master>();
            assert_eq!(
                (master.combo, master.old, master.steps),
                (Some(id), steps, steps)
            );
            assert_eq!(world.resource::<HeldArt>().0, None);
            assert_eq!(world.resource::<Page>().0, crate::spells_page::PAGE);
            // The spells page's show clicks where it is selected anew, so that the press itself
            // clicks only where it shows already.
            let clicks = if page == crate::spells_page::PAGE {
                vec![crate::inventory::CLICK]
            } else {
                vec![]
            };
            assert_eq!(played(&world), clicks);
        }
    }

    #[test]
    fn a_press_on_the_frame_gives_its_symbol_back_and_clears_the_steps() {
        // docs/re/arts.md, "The combat master", its flow.
        let steps = [Some((1022, 2)), None, None, None];
        let mut world = pressed(
            master(steps, steps),
            &[(1022, 2, 0)],
            (0, None),
            MouseButton::Left,
            SYMBOL_FRAME.center(),
        );
        run_press(&mut world);
        let master = world.resource::<Master>();
        assert_eq!(
            (master.combo, master.old, master.steps),
            (None, [None; STEPS], [None; STEPS])
        );
        assert_eq!(world.resource::<HeldArt>().0, Some(0x200));
    }

    #[test]
    fn a_press_on_the_frame_leaves_an_art_on_the_cursor_and_the_combo_on_the_frame() {
        // docs/decisions/arts.md, "Master's frame keeps what the cursor holds".
        let steps = [Some((1022, 2)), None, None, None];
        let mut world = pressed(
            master(steps, steps),
            &[(1022, 2, 0), (1030, 1, 0)],
            (0, Some(1030)),
            MouseButton::Left,
            SYMBOL_FRAME.center(),
        );
        run_press(&mut world);
        assert_eq!(*world.resource::<Master>(), master(steps, steps));
        assert_eq!(world.resource::<HeldArt>().0, Some(1030));
    }

    #[test]
    fn a_left_press_on_a_step_swaps_its_art_with_the_cursors_at_the_heros_level_and_bonus() {
        // docs/re/arts.md, "The combat master", its flow.
        let steps = [Some((1022, 1)), None, None, None];
        let held = [(1022, 1, 0), (1030, 2, 1)];
        let mut world = pressed(
            master(steps, steps),
            &held,
            (0, Some(1030)),
            MouseButton::Left,
            step_middle(0),
        );
        run_press(&mut world);
        assert_eq!(
            world.resource::<Master>().steps,
            [Some((1030, 3)), None, None, None]
        );
        assert_eq!(world.resource::<HeldArt>().0, Some(1022));
        // The cursor empty, the step's art comes onto it and the step empties.
        let mut world = pressed(
            master(steps, steps),
            &held,
            (0, None),
            MouseButton::Left,
            step_middle(0),
        );
        run_press(&mut world);
        assert_eq!(world.resource::<Master>().steps, [None; STEPS]);
        assert_eq!(world.resource::<HeldArt>().0, Some(1022));
        // An empty step takes the cursor's art.
        let mut world = pressed(
            master(steps, steps),
            &held,
            (0, Some(1030)),
            MouseButton::Left,
            step_middle(3),
        );
        run_press(&mut world);
        assert_eq!(
            world.resource::<Master>().steps,
            [Some((1022, 1)), None, None, Some((1030, 3))]
        );
        assert_eq!(world.resource::<HeldArt>().0, None);
    }

    #[test]
    fn a_right_press_on_a_step_empties_it_and_leaves_the_cursor() {
        // docs/re/arts.md, "The combat master", its flow.
        let steps = [Some((1022, 1)), Some((1030, 2)), None, None];
        let mut world = pressed(
            master(steps, steps),
            &[(1022, 1, 0), (1030, 2, 0)],
            (0, Some(1030)),
            MouseButton::Right,
            step_middle(1),
        );
        run_press(&mut world);
        assert_eq!(
            world.resource::<Master>().steps,
            [Some((1022, 1)), None, None, None]
        );
        assert_eq!(world.resource::<HeldArt>().0, Some(1030));
    }

    #[test]
    fn the_steps_take_no_combo_and_answer_nothing_with_no_combo_on_the_frame() {
        // docs/re/arts.md, "The combat master": the steps take a spell or a weapon art, and
        // their frames show while a symbol is set.
        let steps = [Some((1022, 1)), None, None, None];
        let mut world = pressed(
            master(steps, steps),
            &[(1022, 1, 0)],
            (0, Some(0x201)),
            MouseButton::Left,
            step_middle(0),
        );
        run_press(&mut world);
        assert_eq!(world.resource::<Master>().steps, steps);
        assert_eq!(world.resource::<HeldArt>().0, Some(0x201));
        let mut world = pressed(
            Master::showing(Entity::PLACEHOLDER),
            &[(1022, 1, 0)],
            (0, Some(1022)),
            MouseButton::Left,
            step_middle(0),
        );
        run_press(&mut world);
        assert_eq!(world.resource::<Master>().steps, [None; STEPS]);
        assert_eq!(world.resource::<HeldArt>().0, Some(1022));
    }

    /// The gold, the first combo's steps and whether the master's page still holds its combo
    /// after a left press on the button, the steps 1070 at 3, 18 at 2 and 1020 at 1 made anew
    /// for 1,800 gold, `gold` in the pack and the cursor holding `on_cursor`.
    fn made(gold: u32, on_cursor: Option<u16>, button: MouseButton) -> (u32, [Step; STEPS], bool) {
        let steps = [Some((1070, 3)), Some((18, 2)), Some((1020, 1)), None];
        let mut world = pressed(
            master([None; STEPS], steps),
            &[],
            (gold, on_cursor),
            button,
            BUTTON.center(),
        );
        run_press(&mut world);
        (
            world.resource::<Pack>().gold,
            world.resource::<HeroCombos>().0[0].steps,
            world.resource::<Master>().combo.is_some(),
        )
    }

    #[test]
    fn the_buttons_press_makes_the_combo_for_its_cost_where_the_gold_is_above_it() {
        // docs/re/arts.md, "The combat master": seen, 5,000 gold to 3,200 for a cost of 1,800,
        // the gold equal to the cost making nothing; one above it leaves 1.
        let steps = [Some((1070, 3)), Some((18, 2)), Some((1020, 1)), None];
        let left = MouseButton::Left;
        assert_eq!(made(5_000, None, left), (3_200, steps, false));
        assert_eq!(made(1_801, None, left).0, 1);
        assert_eq!(made(1_800, None, left), (1_800, [None; STEPS], true));
        // Only with the cursor empty.
        assert_eq!(made(5_000, Some(1070), left), (5_000, [None; STEPS], true));
        let mut world = pressed(
            master([None; STEPS], steps),
            &[],
            (5_000, None),
            left,
            BUTTON.center(),
        );
        run_press(&mut world);
        let master = world.resource::<Master>();
        assert_eq!((master.old, master.steps), ([None; STEPS], [None; STEPS]));
        assert_eq!(world.resource::<Page>().0, crate::combos_page::PAGE);
    }

    /// The runes of the exchange's tests by the arts they name: the Vampiress's 1022 and 1023,
    /// and the Seraphim's 1059.
    const RUNE_ARTS: [(u32, u16); 3] = [(5375, 1022), (5376, 1059), (5377, 1023)];

    /// An item that is no rune.
    const SWORD: u32 = 2013;

    /// The item `item` held on the cursor or in a slot.
    fn held_item(item: u32) -> Held {
        Held {
            key: item,
            dropped: Dropped {
                kind: if item == SWORD {
                    Kind::Weapon
                } else {
                    Kind::Rune
                },
                ..rune_item(item)
            },
            size: (1, 1),
        }
    }

    /// What the exchange shows: the slots' runes, the result's, the cursor's item and the gold.
    type Exchanged = (
        [Option<u32>; exchange::SLOTS],
        Option<u32>,
        Option<u32>,
        u32,
    );

    /// The EXCHANGE page with the runes `slots` and the result `result`, the Vampiress's
    /// [`RUNE_ARTS`] and [`SWORD`] in the tables, `gold` in the pack, the cursor holding
    /// `on_cursor`, the arrows' choice `choice` and the dice of `seed`, after a press of `button`
    /// at the point `at` of the original's screen. The interface's images have no table, so that
    /// each control is the point of its corner.
    fn exchanged(
        (slots, result): ([Option<u32>; exchange::SLOTS], Option<u32>),
        (gold, on_cursor): (u32, Option<u32>),
        (choice, seed): (usize, usize),
        button: MouseButton,
        at: Vec2,
    ) -> (Exchanged, World) {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = pressed(
            Master::showing(Entity::PLACEHOLDER),
            &[],
            (gold, None),
            button,
            at,
        );
        {
            let mut master = world.resource_mut::<Master>();
            master.page = EXCHANGE_PAGE;
            master.exchange = Exchange {
                slots: slots.map(|slot| slot.map(held_item)),
                result: result.map(rune_item),
            };
        }
        world.resource_mut::<Pack>().held = on_cursor.map(held_item);
        let weapon_art = |id, classes| opensacred_data::tables::WeaponArt {
            id,
            name: 0,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            value_3c: 0,
            regeneration: [4.0, 0.5],
            distance: 0,
            launch: 1,
            factor: [1.0, 0.0],
            value_58: [0.0, 0.0],
            value_60: [0, 0],
            value_68: [0, 0],
            classes,
            flags: 0,
        };
        world.resource_mut::<HeroArts>().tables =
            std::sync::Arc::new(opensacred_data::tables::Arts {
                spells: Vec::new(),
                weapon_arts: vec![
                    weapon_art(1022, opensacred_rules::arts::class_mask(6)),
                    weapon_art(1023, opensacred_rules::arts::class_mask(6)),
                    weapon_art(1059, opensacred_rules::arts::class_mask(1)),
                ],
            });
        let mut items: Vec<(u32, u8, u16)> = RUNE_ARTS
            .iter()
            .map(|&(rune, art)| (rune, RUNES, art))
            .collect();
        items.push((SWORD, 5, 0));
        world.insert_resource(Tables::of_items(&items));
        world.insert_resource(crate::fight::Rules(opensacred_rules::fight::Rules::of(
            None,
        )));
        world.init_resource::<UiImages>();
        world.insert_resource(RuneChoice(exchange::Choice(choice)));
        world.insert_resource(crate::drops::Dice(opensacred_rules::spawning::Rng::of(
            0, 0, seed,
        )));
        world.run_system_once(press_exchange).unwrap();
        let master = world.resource::<Master>();
        let pack = world.resource::<Pack>();
        let shown = (
            master
                .exchange
                .slots
                .each_ref()
                .map(|slot| slot.as_ref().map(|held| held.dropped.item)),
            master.exchange.result.as_ref().map(|dropped| dropped.item),
            pack.held.as_ref().map(|held| held.dropped.item),
            pack.gold,
        );
        (shown, world)
    }

    /// The corner of the exchange's slot `k`, its image of no size.
    fn slot(k: usize) -> Vec2 {
        slot_at(k, 0.0)
    }

    #[test]
    fn a_slot_takes_the_cursors_rune_and_gives_its_own_by_either_button() {
        // docs/re/arts.md, "The combat master's exchange": the input tests no button on the
        // slots.
        for button in [MouseButton::Left, MouseButton::Right] {
            let full = [Some(5375), None, None, None];
            let press =
                |on_cursor, at| exchanged((full, None), (0, on_cursor), (0, 0), button, at).0;
            assert_eq!(
                press(Some(5376), slot(0)),
                ([Some(5376), None, None, None], None, Some(5375), 0)
            );
            assert_eq!(
                press(None, slot(0)),
                ([None; exchange::SLOTS], None, Some(5375), 0)
            );
            assert_eq!(
                press(Some(5377), slot(2)),
                ([Some(5375), None, Some(5377), None], None, None, 0)
            );
        }
    }

    #[test]
    fn an_item_that_is_no_rune_stays_on_the_cursor_over_the_slots() {
        // docs/decisions/arts.md, "Exchange slot keeps an item that is no rune".
        let full = [Some(5375), None, None, None];
        for at in [slot(0), slot(1)] {
            let (shown, _) = exchanged(
                (full, None),
                (0, Some(SWORD)),
                (0, 0),
                MouseButton::Left,
                at,
            );
            assert_eq!(shown, (full, None, Some(SWORD), 0));
        }
    }

    #[test]
    fn the_rune_made_goes_onto_the_cursor_by_the_left_button_and_into_the_backpack_by_the_right() {
        // docs/re/arts.md, "The combat master's exchange": with the cursor empty.
        let empty = [None; exchange::SLOTS];
        let (shown, _) = exchanged(
            (empty, Some(5377)),
            (0, None),
            (0, 0),
            MouseButton::Left,
            RESULT_AT,
        );
        assert_eq!(shown, (empty, None, Some(5377), 0));
        let (shown, world) = exchanged(
            (empty, Some(5377)),
            (0, None),
            (0, 0),
            MouseButton::Right,
            RESULT_AT,
        );
        assert_eq!(shown, (empty, None, None, 0));
        let pack = world.resource::<Pack>();
        assert_eq!(
            pack.items.iter().map(|(_, d)| d.item).collect::<Vec<_>>(),
            [5377]
        );
        // A rune on the cursor keeps the rune made in its slot.
        let (shown, _) = exchanged(
            (empty, Some(5377)),
            (0, Some(5375)),
            (0, 0),
            MouseButton::Left,
            RESULT_AT,
        );
        assert_eq!(shown, (empty, Some(5377), Some(5375), 0));
    }

    #[test]
    fn the_arrows_turn_the_choice_round_the_classes_list_only_while_four_runes_wait() {
        // docs/re/arts.md, "The combat master's exchange": the right arrow raises the index into
        // the hero's class's list and the left lowers it, each round the list's ends; shown while
        // four runes wait and no rune is made.
        let four = [Some(5375), Some(5375), Some(5376), Some(5377)];
        let (back, next) = arrows(&UiImages::default());
        let choice = |slots, result, choice, at| {
            let (_, world) = exchanged(
                (slots, result),
                (0, None),
                (choice, 0),
                MouseButton::Left,
                at,
            );
            world.resource::<RuneChoice>().0.0
        };
        // The Vampiress's list holds her two runes.
        assert_eq!(choice(four, None, 0, next.min), 1);
        assert_eq!(choice(four, None, 1, next.min), 0);
        assert_eq!(choice(four, None, 0, back.min), 1);
        assert_eq!(choice(four, None, 1, back.min), 0);
        let three = [Some(5375), Some(5375), Some(5376), None];
        assert_eq!(choice(three, None, 0, next.min), 0);
        assert_eq!(choice(four, Some(5375), 0, next.min), 0);
    }

    #[test]
    fn the_buttons_press_takes_the_runes_price_and_makes_a_rune_of_their_counts_list() {
        // docs/re/arts.md, "The combat master's exchange": two runes make one of every class's
        // list, three one of the hero's class's, four the one that the arrows chose; the slots'
        // runes destroyed, the rune made waiting in the result's slot.
        let rules = opensacred_rules::fight::Rules::of(None);
        let runes = |count: usize| -> [Option<u32>; exchange::SLOTS] {
            std::array::from_fn(|k| (k < count).then_some(5375))
        };
        let made = |count, gold, (choice, seed)| {
            exchanged(
                (runes(count), None),
                (gold, None),
                (choice, seed),
                MouseButton::Left,
                BUTTON.center(),
            )
            .0
        };
        let empty = [None; exchange::SLOTS];
        let mut drawn = std::collections::BTreeSet::new();
        for seed in 0..32 {
            let price = rules.exchange_price(2);
            let (slots, result, cursor, gold) = made(2, price + 7, (0, seed));
            assert_eq!((slots, cursor, gold), (empty, None, 7));
            drawn.insert(result.unwrap());
            let price = rules.exchange_price(3);
            let (_, result, _, gold) = made(3, price, (0, seed));
            assert!(matches!(result, Some(5375 | 5377)), "{result:?}");
            assert_eq!(gold, 0);
        }
        assert_eq!(drawn, [5375, 5376, 5377].into());
        let price = rules.exchange_price(4);
        assert_eq!(made(4, price, (1, 0)), (empty, Some(5377), None, 0));
        // The gold short of the price makes nothing, and one rune nothing for nothing.
        let short = rules.exchange_price(4) - 1;
        assert_eq!(made(4, short, (1, 0)), (runes(4), None, None, short));
        assert_eq!(made(1, 50, (0, 0)), (runes(1), None, None, 50));
    }

    #[test]
    fn the_button_makes_nothing_with_an_item_on_the_cursor() {
        // docs/re/arts.md, "The combat master" (#5358): the button makes the combo only with the
        // cursor empty (no art and no item held).
        let steps = [Some((1022, 2)), None, None, None];
        let mut world = pressed(
            master([None; STEPS], steps),
            &[(1022, 2, 0)],
            (5_000, None),
            MouseButton::Left,
            BUTTON.center(),
        );
        world.resource_mut::<Pack>().held = Some(Held {
            key: 1,
            dropped: Dropped {
                kind: Kind::Other,
                item: 100,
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
        run_press(&mut world);
        assert_eq!(world.resource::<Pack>().gold, 5_000);
        assert_eq!(world.resource::<Master>().combo, Some(0x200));
        assert_eq!(world.resource::<HeroCombos>().0[0].steps, [None; STEPS]);
    }

    #[test]
    fn a_right_press_on_the_frame_drops_and_gives_back_the_combo() {
        // docs/re/arts.md, "The combat master": either button on the symbol's frame drops a held
        // combo or gives back the one there, and either button on the lit button makes the combo.
        let steps = [Some((1070, 3)), Some((18, 2)), Some((1020, 1)), None];
        let mut world = pressed(
            Master::showing(Entity::PLACEHOLDER),
            &[],
            (5_000, Some(0x200)),
            MouseButton::Right,
            SYMBOL_FRAME.center(),
        );
        world.resource_mut::<HeroCombos>().0[0].steps = steps;
        run_press(&mut world);
        assert_eq!(world.resource::<Master>().combo, Some(0x200));
        assert_eq!(world.resource::<Master>().steps, steps);
        assert_eq!(world.resource::<HeldArt>().0, None);
        // A second right press gives the combo back onto the cursor and clears the steps.
        let mut buttons = world.resource_mut::<ButtonInput<MouseButton>>();
        buttons.reset_all();
        buttons.press(MouseButton::Right);
        run_press(&mut world);
        assert_eq!(world.resource::<Master>().combo, None);
        assert_eq!(world.resource::<Master>().steps, [None; STEPS]);
        assert_eq!(world.resource::<HeldArt>().0, Some(0x200));
        // A right press on the lit button makes the combo, taking its cost.
        assert_eq!(made(5_000, None, MouseButton::Right), (3_200, steps, false));
    }

    #[test]
    fn the_combo_symbol_draws_from_its_symbol_texture() {
        // docs/re/arts.md, "The combat master" (#5358): the symbol in the frame uses the record's
        // `+0x20` texture (`UI_COMBO<n>`) rather than the vivid sprite from `gui_combo01`.
        let mut app = App::new();
        app.add_plugins((bevy::app::TaskPoolPlugin::default(), AssetPlugin::default()))
            .init_asset::<Font>()
            .init_asset::<Image>()
            .init_asset::<Layer>()
            .init_resource::<UiImages>()
            .init_resource::<Pack>()
            .init_resource::<HeldArt>()
            .init_resource::<crate::trade_frame::Foot>()
            .init_resource::<RuneChoice>()
            .init_resource::<crate::fight::Rules>()
            .insert_resource(Symbols([
                None,
                Some("textures/ui_combo2.png".to_owned()),
                None,
                None,
            ]))
            .insert_resource(Master {
                combo: Some(0x201),
                ..Master::showing(Entity::PLACEHOLDER)
            })
            .add_systems(Update, show);
        app.update();
        let expected = crate::hud::image(
            app.world().resource::<AssetServer>(),
            "textures/ui_combo2.png",
        );
        let world = app.world_mut();
        let drawn = world
            .query::<(&Node, &ImageNode)>()
            .iter(world)
            .any(|(node, image)| {
                node.left == Val::Px(SYMBOL_AT.x)
                    && node.top == Val::Px(SYMBOL_AT.y)
                    && node.width == Val::Px(SYMBOL)
                    && node.height == Val::Px(SYMBOL)
                    && image.image == expected
            });
        assert!(drawn);
    }

    #[test]
    fn a_step_level_above_255_is_preserved_without_saturating_at_u8_max() {
        // docs/re/arts.md, "A creature's arts" (`0x580A10`, #5886): base level `u8` plus bonus
        // `u8` is stored and priced as `u16` (up to 510).
        let mut world = pressed(
            master([None; STEPS], [None; STEPS]),
            &[(1070, 200, 100)],
            (50_000, Some(1070)),
            MouseButton::Left,
            step_middle(0),
        );
        assert_eq!(level_of(world.resource::<HeroArts>(), 1070), Some(300));
        run_press(&mut world);
        assert_eq!(world.resource::<Master>().steps[0], Some((1070, 300)));
        assert_eq!(priced(world.resource::<Master>(), 50_000), (30_000, true));
    }

    #[test]
    fn an_item_on_the_cursor_keeps_the_combo_and_steps_from_picking_up() {
        // docs/decisions/arts.md, "Master's frame keeps what the cursor holds" (#5913): holding an
        // inventory item leaves the symbol frame and filled steps untouched so the cursor cannot
        // hold both an item and an art or combo.
        let steps = [Some((1022, 2)), None, None, None];
        for (button, at) in [
            (MouseButton::Left, SYMBOL_FRAME.center()),
            (MouseButton::Right, SYMBOL_FRAME.center()),
            (MouseButton::Left, step_middle(0)),
        ] {
            let mut world = pressed(
                master(steps, steps),
                &[(1022, 2, 0)],
                (5_000, None),
                button,
                at,
            );
            world.resource_mut::<Pack>().held = Some(held_item(SWORD));
            run_press(&mut world);
            assert_eq!(world.resource::<Master>().combo, Some(0x200));
            assert_eq!(world.resource::<Master>().steps, steps);
            assert_eq!(world.resource::<HeldArt>().0, None);
            assert_eq!(
                world
                    .resource::<Pack>()
                    .held
                    .as_ref()
                    .map(|held| held.dropped.item),
                Some(SWORD)
            );
        }
    }

    #[test]
    fn exchange_arrows_and_button_work_while_an_art_is_held_but_slots_ignore_presses() {
        // docs/re/arts.md, "The combat master's exchange" (#5914): holding an art or combo on the
        // cursor does not block the preview arrows or the exchange button, while the input and
        // result slots still refuse clicks to avoid dual-cursor holds.
        use bevy::ecs::system::RunSystemOnce;
        let rules = opensacred_rules::fight::Rules::of(None);
        let four = [Some(5375), Some(5375), Some(5376), Some(5377)];
        let (_, next) = arrows(&UiImages::default());
        let with_art = |slots: [Option<u32>; exchange::SLOTS], result: Option<u32>, gold, at| {
            let mut world = pressed(
                Master::showing(Entity::PLACEHOLDER),
                &[],
                (gold, Some(1022)),
                MouseButton::Left,
                at,
            );
            {
                let mut master = world.resource_mut::<Master>();
                master.page = EXCHANGE_PAGE;
                master.exchange = Exchange {
                    slots: slots.map(|slot: Option<u32>| slot.map(held_item)),
                    result: result.map(rune_item),
                };
            }
            let weapon_art = |id, classes| opensacred_data::tables::WeaponArt {
                id,
                name: 0,
                description: 0,
                short_description: 0,
                icon: String::new(),
                sprites: [0; 3],
                value_3c: 0,
                regeneration: [4.0, 0.5],
                distance: 0,
                launch: 1,
                factor: [1.0, 0.0],
                value_58: [0.0, 0.0],
                value_60: [0, 0],
                value_68: [0, 0],
                classes,
                flags: 0,
            };
            world.resource_mut::<HeroArts>().tables =
                std::sync::Arc::new(opensacred_data::tables::Arts {
                    spells: Vec::new(),
                    weapon_arts: vec![
                        weapon_art(1022, opensacred_rules::arts::class_mask(6)),
                        weapon_art(1023, opensacred_rules::arts::class_mask(6)),
                        weapon_art(1059, opensacred_rules::arts::class_mask(1)),
                    ],
                });
            let items: Vec<(u32, u8, u16)> = RUNE_ARTS
                .iter()
                .map(|&(rune, art)| (rune, RUNES, art))
                .collect();
            world.insert_resource(Tables::of_items(&items));
            world.insert_resource(crate::fight::Rules(opensacred_rules::fight::Rules::of(
                None,
            )));
            world.init_resource::<UiImages>();
            world.insert_resource(RuneChoice(exchange::Choice(0)));
            world.insert_resource(crate::drops::Dice(opensacred_rules::spawning::Rng::of(
                0, 0, 0,
            )));
            world.run_system_once(press_exchange).unwrap();
            world
        };
        // Arrow cycles the preview choice while keeping the held art.
        let world = with_art(four, None, 0, next.min);
        assert_eq!(world.resource::<RuneChoice>().0.0, 1);
        assert_eq!(world.resource::<HeldArt>().0, Some(1022));
        // Exchange button crafts the rune and deducts gold while keeping the held art.
        let price = rules.exchange_price(4);
        let world = with_art(four, None, price, BUTTON.center());
        assert_eq!(
            world
                .resource::<Master>()
                .exchange
                .result
                .as_ref()
                .map(|d| d.item),
            Some(5375)
        );
        assert_eq!(world.resource::<Pack>().gold, 0);
        assert_eq!(world.resource::<HeldArt>().0, Some(1022));
        // Input slot and result slot ignore presses while an art is held.
        let world = with_art(four, None, 0, slot(0));
        assert_eq!(
            world.resource::<Master>().exchange.slots[0]
                .as_ref()
                .map(|h| h.dropped.item),
            Some(5375)
        );
        assert!(world.resource::<Pack>().held.is_none());
        let world = with_art([None; exchange::SLOTS], Some(5377), 0, RESULT_AT);
        assert_eq!(
            world
                .resource::<Master>()
                .exchange
                .result
                .as_ref()
                .map(|d| d.item),
            Some(5377)
        );
        assert!(world.resource::<Pack>().held.is_none());
    }

    #[test]
    fn master_tab_select_accepts_right_click_with_four_px_shift() {
        let mut app = App::new();
        app.insert_resource(Master::showing(Entity::PLACEHOLDER))
            .insert_resource(Page(crate::combos_page::PAGE))
            .insert_resource(Pointer(Some(Vec2::new(200.0, 59.0))))
            .add_message::<crate::sfx::Play>();
        let mut buttons = ButtonInput::<MouseButton>::default();
        buttons.press(MouseButton::Right);
        app.insert_resource(buttons);
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..Window::default()
        });
        // Tab at (144, 57) size 128x19 -> click rect y is 61..80.
        app.world_mut().spawn((
            MasterTab(EXCHANGE_PAGE),
            ComputedNode {
                size: Vec2::new(128.0, 19.0),
                inverse_scale_factor: 1.0,
                ..ComputedNode::DEFAULT
            },
            UiGlobalTransform::from_xy(208.0, 66.5),
        ));

        // y = 59 is above y + 4 (61): ignored.
        app.world_mut().run_system_cached(select_tab).unwrap();
        assert_eq!(app.world().resource::<Master>().page, COMBO_PAGE);

        // y = 78 is inside [61, 80]: right-click switches to EXCHANGE_PAGE and items page 0.
        app.world_mut()
            .insert_resource(Pointer(Some(Vec2::new(200.0, 78.0))));
        app.world_mut().run_system_cached(select_tab).unwrap();
        assert_eq!(app.world().resource::<Master>().page, EXCHANGE_PAGE);
        assert_eq!(app.world().resource::<Page>().0, 0);
    }

    #[test]
    fn covering_modals_block_master_press_tab_and_exchange() {
        type Case = (&'static str, fn(&mut World));
        let cases: [Case; 8] = [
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
        ];

        // 1. `select_tab`
        let run_tab = |setup: fn(&mut World)| -> u8 {
            let mut app = App::new();
            app.add_message::<crate::sfx::Play>()
                .insert_resource(Master::showing(Entity::PLACEHOLDER))
                .insert_resource(Page(crate::combos_page::PAGE))
                .insert_resource(Pointer(Some(Vec2::new(200.0, 78.0))));
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Left);
            app.insert_resource(buttons);
            app.world_mut().spawn(Window {
                resolution: (1024, 768).into(),
                ..Window::default()
            });
            app.world_mut().spawn((
                MasterTab(EXCHANGE_PAGE),
                ComputedNode {
                    size: Vec2::new(128.0, 19.0),
                    inverse_scale_factor: 1.0,
                    ..ComputedNode::DEFAULT
                },
                UiGlobalTransform::from_xy(208.0, 66.5),
            ));
            setup(app.world_mut());
            app.world_mut().run_system_cached(select_tab).unwrap();
            app.world().resource::<Master>().page
        };
        for (name, setup) in cases {
            assert_eq!(run_tab(setup), COMBO_PAGE, "{name} must block select_tab");
        }
        assert_eq!(run_tab(|_| {}), EXCHANGE_PAGE);

        // 2. `press` (dropping held combo onto SYMBOL_FRAME)
        let run_press = |setup: fn(&mut World)| -> Option<u16> {
            let mut app = App::new();
            app.add_message::<crate::sfx::Play>()
                .insert_resource(Master::showing(Entity::PLACEHOLDER))
                .insert_resource(HeldArt(Some(0x200)))
                .insert_resource(Page(crate::combos_page::PAGE))
                .insert_resource(HeroArts::default())
                .insert_resource(HeroCombos::default())
                .insert_resource(Pack::default())
                .insert_resource(UiScale(1.0))
                .insert_resource(Pointer(Some(SYMBOL_FRAME.center())));
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Left);
            app.insert_resource(buttons);
            app.world_mut().spawn(Window {
                resolution: (1024, 768).into(),
                ..Window::default()
            });
            setup(app.world_mut());
            app.world_mut().run_system_cached(press).unwrap();
            app.world().resource::<Master>().combo
        };
        for (name, setup) in cases {
            assert_eq!(run_press(setup), None, "{name} must block master::press");
        }
        assert_eq!(run_press(|_| {}), Some(0x200));

        // 3. `press_exchange` (dropping held rune into slot 0)
        let run_exchange = |setup: fn(&mut World)| -> bool {
            let mut app = App::new();
            let mut master = Master::showing(Entity::PLACEHOLDER);
            master.page = EXCHANGE_PAGE;
            let images = UiImages::for_test_entries(&[(
                usize::try_from(SLOT_FILLED).unwrap(),
                [0, 0, 32, 32],
                [false; 2],
            )]);
            let slot0 = control(&images, SLOT_FILLED, slot_at(0, 32.0));
            let mut pack = Pack::default();
            assert!(pack.hold(
                opensacred_rules::drops::Dropped {
                    kind: opensacred_rules::drops::Kind::Other,
                    item: 5600,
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
                (1, 1),
            ));
            app.insert_resource(master)
                .insert_resource(pack)
                .insert_resource(HeldArt::default())
                .insert_resource(Tables::of_items(&[(5600, RUNES, 1071)]))
                .insert_resource(HeroArts::default())
                .insert_resource(crate::fight::Rules::default())
                .insert_resource(images)
                .insert_resource(RuneChoice::default())
                .insert_resource(crate::drops::Dice(crate::spawning::Rng::of(1, 2, 3)))
                .insert_resource(UiScale(1.0))
                .insert_resource(Pointer(Some(slot0.center())));
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Left);
            app.insert_resource(buttons);
            app.world_mut().spawn(Window {
                resolution: (1024, 768).into(),
                ..Window::default()
            });
            setup(app.world_mut());
            app.world_mut().run_system_cached(press_exchange).unwrap();
            app.world().resource::<Master>().exchange.slots[0].is_some()
        };
        for (name, setup) in cases {
            assert!(!run_exchange(setup), "{name} must block press_exchange");
        }
        assert!(run_exchange(|_| {}));
    }
}
