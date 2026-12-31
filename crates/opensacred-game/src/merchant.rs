//! The merchant's window (#1618; docs/re/trade.md, "The merchant's window"): a creature of
//! `+0x200` bit `0x2000` (`quests::MERCHANT`) without a dialogue shows, as the hero speaks to it
//! (`talk`, `0x52AB70`), the inventory and the merchant's window (`cUI_Merchant`,
//! `UI_WND_MERCHANT`) at the screen's top left, 640 × 336: its panel tinted `0x9F000000` with the
//! merchant's portrait and the text 1197, and its tab sheet of three pages (`cUI_Merchandise`),
//! the weapons, the armour and the rest, each a grid of 16 × 9 cells of the stock
//! (`opensacred_rules::trade::stock`), which the window fills for the merchant as it opens: anew
//! for another merchant than the last, thinned and refilled for the same. The cells are tinted
//! as the backpack's, and yellow under an item that costs more than the hero's gold; a hovered
//! item's tooltip tells its price as bought (`tooltip`). The inventory's hide hides it.
//!
//! The trade (#1619, `0x6DAD90`): a left press on an item asks, in the purchase window
//! (`purchase`), whether to buy it at its price, or tells that the backpack has no room for it
//! or the gold is short; a right press buys it at once where it may. An item on the cursor put
//! onto the page asks whether to sell it at its price as sold, No putting it back onto the
//! cursor; Shift with a left press on the backpack's item sells it at once (`0x75A9B0`). A
//! purchase takes the price off the gold and the item into the backpack at its first fit; a sale
//! adds the price and puts the item onto the page of its category, where the hero may buy it
//! back at its price as bought.
//!
//! Each tab click plays the trader's sound (14, 2, `0x1F`; 7109) twice and auto-sorts the shown
//! page in mode 0 (`0x6DAC40`, `0x5DB6B0`).
//!
//! A save keeps the stock (#1959), its merchant known by its placement (`npcs::PlacementIndex`),
//! which a load makes again, rather than by its entity, which a load does not keep.
//!
//! The frame's pieces about its panel and along the window are `trade_frame`'s (#2940).

use bevy::prelude::*;
use opensacred_rules::drops::Dropped;
use opensacred_rules::trade::stock::{self, Buyer, COLUMNS, Page, ROWS, Stock};

use crate::backpack;
use crate::bar::{self, UiImages};
use crate::choice::Layer;
use crate::drops::Tables;
use crate::fixed_step::LoadTracked as _;
use crate::game::{AppState, FONT};
use crate::hud::Pointer;
use crate::inventory::{Shown, screen_point};
use crate::lines::Texts;
use crate::pickup::Pack;
use crate::purchase::{Answered, Ask, Asking};
use crate::tooltip::argb;

/// The panel (`UI_STATIC_BG`, 128 wide and 12 less than the window high) and its tint.
const PANEL: Rect = Rect {
    min: Vec2::new(512.0, 16.0),
    max: Vec2::new(640.0, 340.0),
};
const PANEL_TINT: Color = Color::srgba(0.0, 0.0, 0.0, 159.0 / 255.0);
/// The portrait's corner (`+0x17C`, `+0x180`), the title's line and colour (the text 1197 in
/// `0xFF0050FF`, **seen** centred in the panel at 214 to 229).
const PORTRAIT: Vec2 = Vec2::new(524.0, 42.0);
const TITLE: &str = "1197";
const TITLE_AT: Vec2 = Vec2::new(512.0, 208.0);
const TITLE_COLOUR: u32 = 0xFF00_50FF;
const FONT_SIZE: f32 = 20.0;
/// The tab sheet's corner (`UI_TABSHEET_MERCHANT`), where each page's grid starts, and its tabs'
/// texts (`UI_TABPAGE_WEAPONS`, `_ARMORS`, `_VARIOUS`).
pub(crate) const GRID: Vec2 = Vec2::new(0.0, 52.0);
const TABS: [&str; 3] = ["1057", "1058", "1059"];
/// The cells of an item that costs more than the hero's gold (`0xFFFF00` at `0x40`).
const DEAR_TINT: Color = backpack::tinted(0xFF, 0xFF, 0x00);
/// The render layer of the items' models.
const ITEMS: usize = 17;

/// The merchant whose window shows: its creature, its stock's key ([`key_of`]), its type (its
/// portrait's) and its level.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct Merchant {
    pub creature: Entity,
    key: u64,
    kind: u32,
    level: u32,
    /// Whether its stock waits to be made for it.
    visiting: bool,
}

/// The merchants' stock, one for every merchant: the last one's.
#[derive(Resource, Default)]
pub struct Wares(pub Stock);

/// The page that the window shows.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Showing(pub Page);

impl Default for Showing {
    fn default() -> Self {
        Self(Page::Weapons)
    }
}

/// The window's container.
#[derive(Component)]
struct Root;

/// The items' camera, light and models.
#[derive(Component, Clone)]
struct Scene;

/// A cell's tint, at its column and row.
#[derive(Component)]
struct Tint((u8, u8));

/// An item's model, by its key in the page.
#[derive(Component)]
struct Model(u32);

/// A tab of the sheet and its page.
#[derive(Component)]
struct Tab(Page);

/// The trader's sound (7109), emitted twice by each tab click (`0x6DAC40`, `0x6DAC77`).
const SHOW_SOUND: u32 = 7109;

/// The mark of a stock's key that is a merchant's placement ([`key_of`]), apart from the
/// entities' bits.
const PLACED: u64 = 1 << 63;

/// The key of the stock of the merchant `creature` (`Stock::merchant`, each page's `+0x3E8`): its
/// placement's, the same in a loaded save's game, else its entity's, which a load does not keep
/// (#1959).
fn key_of(world: &World, creature: Entity) -> u64 {
    world
        .get::<crate::npcs::PlacementIndex>(creature)
        .and_then(|placed| u64::try_from(placed.0).ok())
        .map_or_else(|| creature.to_bits(), |index| PLACED | index)
}

/// Shows the merchant's window for `creature` with the inventory (`0x52AB70`), its stock made
/// for it; opening emits no `7109` (`0x6DBB70` does not call `0x6DAC40`).
pub fn open(world: &mut World, creature: Entity) {
    let kind = world
        .get::<crate::ai::Mind>(creature)
        .map_or(0, |mind| mind.creature);
    let level = world
        .get::<crate::fight::Health>(creature)
        .map_or(1, |health| health.level);
    info!("merchant: {creature}, a {kind} of level {level}, shows its window");
    let key = key_of(world, creature);
    world.insert_resource(Merchant {
        creature,
        key,
        kind,
        level,
        visiting: true,
    });
    if let Some(mut shown) = world.get_resource_mut::<Shown>()
        && !shown.0
    {
        shown.0 = true;
    }
}

/// The stock made for the merchant as its window opens (the pages' event `0x2E` 8): by its
/// creature's id and level, for the hero of its level, class, effective skills and difficulty.
fn visit(
    merchant: Option<ResMut<Merchant>>,
    (mut wares, mut dice): (ResMut<Wares>, ResMut<crate::drops::Dice>),
    (tables, experience, difficulty): (
        Option<Res<Tables>>,
        Res<crate::fight::Experience>,
        Option<Res<crate::game::Difficulty>>,
    ),
    heroes: Query<(&crate::fight::Base, Option<&crate::fight::Holding>), With<crate::hero::Body>>,
) {
    let (Some(mut merchant), Some(tables), Some((base, holding))) =
        (merchant, tables, heroes.iter().next())
    else {
        return;
    };
    if !merchant.visiting {
        return;
    }
    merchant.visiting = false;
    let hero = crate::drops::hero(base, experience.0.level, holding);
    let difficulty = difficulty.map(|d| d.0).unwrap_or_default();
    let buyer = Buyer {
        hero: &hero,
        difficulty,
        weapons: tables.weapon_lists(),
    };
    let supply = tables.supply(difficulty);
    wares
        .0
        .visit(merchant.key, merchant.level, &buyer, &supply, &mut dice.0);
    let counts: Vec<usize> = wares.0.shelves.iter().map(|s| s.items.len()).collect();
    info!(
        "merchant: the stock for a merchant of level {}: {counts:?} items",
        merchant.level
    );
}

/// Takes the window away with the inventory.
fn follow(mut commands: Commands, shown: Res<Shown>, merchant: Option<Res<Merchant>>) {
    if merchant.is_some() && !shown.0 {
        commands.remove_resource::<Merchant>();
    }
}

/// What the window shows, made again as it changes.
#[derive(Clone, Debug, PartialEq)]
struct Look {
    merchant: Merchant,
    page: Page,
}

/// Makes the window as the merchant shows it and as its page changes, and takes it away as it
/// goes.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn show(
    mut commands: Commands,
    (merchant, showing): (Option<Res<Merchant>>, Res<Showing>),
    (images, assets, texts): (Res<UiImages>, Res<AssetServer>, Option<Res<Texts>>),
    (portraits, foot): (
        Option<Res<crate::talk::Portraits>>,
        Res<crate::trade_frame::Foot>,
    ),
    (mut targets, mut layers): (ResMut<Assets<Image>>, ResMut<Assets<Layer>>),
    window: Option<Single<&Window>>,
    olds: Query<Entity, Or<(With<Root>, With<Scene>)>>,
    mut was: Local<Option<Look>>,
) {
    let now = merchant.as_deref().map(|merchant| Look {
        merchant: merchant.clone(),
        page: showing.0,
    });
    if *was == now {
        return;
    }
    *was = now.clone();
    for old in &olds {
        commands.entity(old).despawn();
    }
    let Some(look) = now else {
        return;
    };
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
    // The frame's pieces over the panel and along the window (`0x6DC010`, #2940).
    crate::trade_frame::spawn(&mut commands, root, (&images, &assets), &foot);
    // The merchant's portrait by its type, and the title.
    if let Some((file, rect)) = portraits.as_deref().and_then(|p| p.of(look.merchant.kind)) {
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
    let mut title = bar::placed(TITLE_AT, Vec2::new(PANEL.width(), FONT_SIZE + 4.0));
    title.justify_content = JustifyContent::Center;
    let title = commands
        .spawn((title, Pickable::IGNORE))
        .with_child((
            Text::new(said(TITLE)),
            TextFont {
                font: font.clone().into(),
                font_size: FontSize::Px(FONT_SIZE),
                ..default()
            },
            TextLayout {
                linebreak: LineBreak::NoWrap,
                ..default()
            },
            TextColor(argb(TITLE_COLOUR)),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(title);
    // The tab sheet's tabs, and the page's grid.
    let labels: Vec<String> = TABS.iter().map(|key| said(key)).collect();
    let sheet = commands
        .spawn((bar::placed(GRID, Vec2::new(640.0, 288.0)), Pickable::IGNORE))
        .id();
    commands.entity(root).add_child(sheet);
    let (tabs, each) =
        crate::inventory::spawn_tabs(&mut commands, (&images, &assets), &font, &labels);
    commands.entity(sheet).add_child(tabs);
    for (tab, page) in each.into_iter().zip(Page::ALL) {
        commands.entity(tab).insert(Tab(page));
    }
    let scale = window.map_or(1.0, |window| window.height() / bar::SCREEN.y);
    backpack::spawn_grid(
        &mut commands,
        (&images, &assets),
        (&mut targets, &mut layers),
        scale,
        (root, GRID, (COLUMNS, ROWS)),
        (ITEMS, Tint, Scene),
    );
}

/// The page's shelf of `wares` that the window shows.
fn shelf(wares: &Wares, page: Page) -> &stock::Shelf {
    let index = Page::ALL.iter().position(|&p| p == page).unwrap_or(0);
    &wares.0.shelves[index]
}

/// Lays the page's items' models out while the window shows, and their sockets' icons over them.
fn lay_out(
    mut commands: Commands,
    (merchant, showing, wares): (Option<Res<Merchant>>, Res<Showing>, Res<Wares>),
    (tables, images, assets): backpack::Looks,
    mut models: Query<(Entity, &Model, &mut Transform)>,
    added: Query<(), Added<Tint>>,
    mut icons: Query<(Entity, &mut backpack::Icons)>,
) {
    if merchant.is_none() || !(wares.is_changed() || showing.is_changed() || !added.is_empty()) {
        return;
    }
    let Some(tables) = tables else {
        return;
    };
    let shelf = shelf(&wares, showing.0);
    let laid = models
        .iter_mut()
        .map(|(entity, model, transform)| (entity, model.0, transform))
        .collect();
    backpack::lay_models(
        &mut commands,
        (&tables, &assets),
        (&shelf.items, &shelf.grid),
        laid,
        (ITEMS, |key| (Scene, Model(key))),
    );
    backpack::lay_icons(
        &mut commands,
        (&tables, &images, &assets),
        (&shelf.items, &shelf.grid),
        (&mut icons, ITEMS),
    );
}

/// What an item of the stock costs the hero (`0x5DEE60(item, 1)`): its price as bought by its
/// level, its trading and its charisma.
pub(crate) fn cost(tables: &Tables, dropped: &Dropped, hero: (u32, u32, f32)) -> i64 {
    let (level, trading, charisma) = hero;
    opensacred_rules::trade::shown(
        tables.trade_price(dropped),
        level,
        trading,
        f64::from(charisma),
        true,
        1.0,
        tables.rules().trade_caps(),
    )
}

/// The hero's level, trading and charisma, by which the trade prices.
pub(crate) fn trader(
    experience: &crate::fight::Experience,
    arts: Option<&crate::arts::HeroArts>,
    combat: Option<&crate::fight::Combat>,
) -> (u32, u32, f32) {
    let trading = arts
        .and_then(|arts| {
            arts.skills
                .iter()
                .find(|&&(skill, _)| skill == opensacred_rules::trade::TRADING)
        })
        .map_or(0, |&(_, level)| level);
    let charisma = combat.map_or(0.0, |combat| combat.0.attributes[5]);
    (experience.0.level, trading, charisma)
}

/// Tints the page's cells: an item's blue, red where the hero may not use it, yellow where it
/// costs more than the hero's gold.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources, queries and locals as arguments, grouped"
)]
fn tint(
    (merchant, showing, wares, pack): (Option<Res<Merchant>>, Res<Showing>, Res<Wares>, Res<Pack>),
    (hero, experience, rules, tables, arts): (
        Option<Res<crate::hero::Hero>>,
        Res<crate::fight::Experience>,
        Res<crate::fight::Rules>,
        Option<Res<Tables>>,
        Option<Res<crate::arts::HeroArts>>,
    ),
    (combats, changed_combats, added): (
        Query<&crate::fight::Combat, With<crate::hero::Body>>,
        Query<(), (With<crate::hero::Body>, Changed<crate::fight::Combat>)>,
        Query<(), Added<Tint>>,
    ),
    mut tints: Query<(&Tint, &mut BackgroundColor)>,
    (mut last_gold, mut item_tints): (
        Local<Option<u32>>,
        Local<std::collections::HashMap<u32, Color>>,
    ),
) {
    let Some(merchant) = merchant else {
        *last_gold = None;
        return;
    };
    let dirty = last_gold.is_none()
        || *last_gold != Some(pack.gold)
        || merchant.is_changed()
        || showing.is_changed()
        || wares.is_changed()
        || rules.is_changed()
        || experience.is_changed()
        || hero.as_ref().is_some_and(|hero| hero.is_changed())
        || arts.as_ref().is_some_and(|arts| arts.is_changed())
        || !changed_combats.is_empty()
        || !added.is_empty();
    if !dirty {
        return;
    }
    *last_gold = Some(pack.gold);
    let shelf = shelf(&wares, showing.0);
    let buyer = trader(&experience, arts.as_deref(), combats.iter().next());
    let wearer = hero.as_deref().map(|hero| {
        crate::equipment::wearer(
            hero.creature,
            experience.0.level,
            combats.iter().next(),
            arts.as_deref(),
        )
    });
    item_tints.clear();
    for (key, dropped) in &shelf.items {
        let tint = if backpack::refuses(wearer.as_ref(), (&rules, tables.as_deref()), dropped) {
            backpack::REFUSED_TINT
        } else if tables
            .as_deref()
            .is_some_and(|t| cost(t, dropped, buyer) > i64::from(pack.gold))
        {
            DEAR_TINT
        } else {
            backpack::ITEM_TINT
        };
        item_tints.insert(*key, tint);
    }
    for (tint, mut colour) in &mut tints {
        let wanted = shelf
            .grid
            .at(tint.0)
            .and_then(|placed| item_tints.get(&placed.key).copied())
            .unwrap_or(Color::NONE);
        colour.set_if_neq(BackgroundColor(wanted));
    }
}

/// A left or right click on a tab (even the active one) switches to its page, emits `7109` twice
/// (`0x729260` -> `0x6DAC40(old, 0)` + `0x6DAC40(new, 1)`, `0x6DAC77`), and auto-sorts the shown
/// shelf in mode 0 (`0x5DB6B0`).
fn select(
    buttons: Res<ButtonInput<MouseButton>>,
    (merchant, mut showing, mut wares): (Option<Res<Merchant>>, ResMut<Showing>, ResMut<Wares>),
    (pointer, windows, tables): (Res<Pointer>, Query<&Window>, Option<Res<Tables>>),
    tabs: Query<(&Tab, &ComputedNode, &UiGlobalTransform)>,
    (asking, modals): (Option<Res<Asking>>, crate::inventory::Modals),
    mut sounds: MessageWriter<crate::sfx::Play>,
) {
    if modals.blocks()
        || merchant.is_none()
        || asking.is_some()
        || !crate::inventory::tab_pressed(&buttons)
    {
        return;
    }
    let (Some(at), Ok(window)) = (pointer.0, windows.single()) else {
        return;
    };
    let point = at * window.scale_factor();
    if let Some(page) = tabs
        .iter()
        .find(|(_, node, transform)| crate::inventory::tab_clicked(node, transform, point))
        .map(|(tab, ..)| tab.0)
    {
        for _ in 0..2 {
            crate::inventory::play(&mut sounds, SHOW_SOUND);
        }
        showing.set_if_neq(Showing(page));
        wares
            .0
            .shelf(page)
            .auto_sort(|item| tables.as_deref().map_or(0, |tables| tables.category(item)));
    }
}

/// Marks the tab of the page shown the selected one, whose label is white
/// (`inventory::tint_tabs`).
fn choose_tab(showing: Res<Showing>, mut tabs: Query<(&Tab, &mut crate::inventory::SheetTab)>) {
    for (tab, mut sheet) in &mut tabs {
        sheet.set_if_neq(crate::inventory::SheetTab::of(tab.0 == showing.0));
    }
}

/// The item of the page that the window shows under the pointer: its key, its place and its
/// item, for the tooltip, which sets it from where the grid starts ([`GRID`]).
pub(crate) fn hovered(
    (merchant, showing, wares): (Option<&Merchant>, &Showing, &Wares),
    (pointer, ui_scale, windows): (&Pointer, &UiScale, &Query<&Window>),
) -> Option<(opensacred_rules::inventory::Placed, Dropped)> {
    merchant?;
    let at = screen_point(pointer, ui_scale, windows)? - GRID;
    let cell = backpack::cell_in(at, (COLUMNS, ROWS))?;
    let shelf = shelf(wares, showing.0);
    let placed = *shelf.grid.at(cell)?;
    let dropped = shelf
        .items
        .iter()
        .find(|(k, _)| *k == placed.key)?
        .1
        .clone();
    Some((placed, dropped))
}

/// A purchase or a sale that waits for the purchase window's answer (`+0x3DC`, `+0x3E0`).
#[derive(Resource, Clone, Debug, PartialEq)]
enum Pending {
    /// The item of `key` on the page `page`, at `price`.
    Buy { page: Page, key: u32, price: i64 },
    /// The item taken off the cursor, keeping its pack `key`, of `size`, at `price`.
    Sell {
        key: u32,
        dropped: Box<Dropped>,
        size: (u8, u8),
        price: i64,
    },
}

/// What the trade asks of the world: the items' tables, the hero's level, its skills and its
/// fight's values.
#[derive(bevy::ecs::system::SystemParam)]
struct Trading<'w, 's> {
    tables: Option<Res<'w, Tables>>,
    experience: Res<'w, crate::fight::Experience>,
    arts: Option<Res<'w, crate::arts::HeroArts>>,
    combats: Query<'w, 's, &'static crate::fight::Combat, With<crate::hero::Body>>,
}

impl Trading<'_, '_> {
    /// The hero's level, trading and charisma.
    fn trader(&self) -> (u32, u32, f32) {
        trader(
            &self.experience,
            self.arts.as_deref(),
            self.combats.iter().next(),
        )
    }

    /// What `dropped` fetches as the hero sells it (`0x5DEE60(item, 0)`).
    fn fetches(&self, dropped: &Dropped) -> i64 {
        let Some(tables) = self.tables.as_deref() else {
            return 0;
        };
        let (level, trading, charisma) = self.trader();
        opensacred_rules::trade::shown(
            tables.trade_price(dropped),
            level,
            trading,
            f64::from(charisma),
            false,
            1.0,
            tables.rules().trade_caps(),
        )
    }

    /// What `dropped` costs the hero (`0x5DEE60(item, 1)`).
    fn costs(&self, dropped: &Dropped) -> i64 {
        self.tables
            .as_deref()
            .map_or(i64::MAX, |tables| cost(tables, dropped, self.trader()))
    }

    /// The page that an item of `dropped`'s category goes onto as the hero sells it.
    fn page_of(&self, dropped: &Dropped) -> Option<Page> {
        let tables = self.tables.as_deref()?;
        Page::of(tables.category(dropped.item))
    }
}

/// Buys the item `key` of the page `page` at `price` (`0x6D9840`; docs/decisions/items.md,
/// "Unbought merchant items need no magic-record bit 0x200000"): off the page, its price off the
/// gold, into the backpack at its first fit; whether it went.
fn buy(wares: &mut Wares, pack: &mut Pack, (page, key, price): (Page, u32, i64)) -> bool {
    let shelf = wares.0.shelf(page);
    let Some(placed) = shelf.grid.items.iter().find(|p| p.key == key).copied() else {
        return false;
    };
    let gold = i64::from(pack.gold);
    if price > gold || pack.grid.first_fit(placed.size).is_none() {
        return false;
    }
    let Some(dropped) = shelf.take(key) else {
        return false;
    };
    let item = dropped.item;
    if !pack.take(dropped.clone(), placed.size) {
        shelf.put(dropped, placed.size);
        return false;
    }
    pack.add_gold(-price);
    info!(
        "merchant: the hero buys {} for {price} gold, {} left",
        item, pack.gold
    );
    true
}

/// Sells `dropped` of `size` at `price` (the merchant's event `0x2E` 7): the price into the
/// gold, the item onto the page of its category at its first fit, destroyed where it fits
/// nowhere or no page takes it.
fn sell(
    wares: &mut Wares,
    pack: &mut Pack,
    (dropped, size, price, page): (Dropped, (u8, u8), i64, Option<Page>),
) {
    pack.add_gold(price.max(0));
    let item = dropped.item;
    let kept = page.and_then(|page| wares.0.shelf(page).put(dropped, size));
    info!(
        "merchant: the hero sells {} for {price} gold, {} now{}",
        item,
        pack.gold,
        if kept.is_some() {
            ""
        } else {
            "; the item is gone"
        }
    );
}

/// The presses on the page (`0x6DAD90`): an item on the cursor taken off it and asked for sale;
/// else on an item, the backpack without room for it or the gold short of its price told, a right
/// press buying it at once, a left asking. Holding an art, combo, or blacksmith upgrade (cursor
/// kinds 2–5) does nothing silently.
fn press_page(
    mut commands: Commands,
    buttons: Res<ButtonInput<MouseButton>>,
    (merchant, showing, mut wares, mut pack): (
        Option<Res<Merchant>>,
        Res<Showing>,
        ResMut<Wares>,
        ResMut<Pack>,
    ),
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (asking, art, mut answered): (
        Option<Res<Asking>>,
        Option<Res<crate::art_slots::HeldArt>>,
        MessageReader<Answered>,
    ),
    modals: crate::inventory::Modals,
    trading: Trading,
) {
    let (left, right) = (
        buttons.just_pressed(MouseButton::Left),
        buttons.just_pressed(MouseButton::Right),
    );
    // The press that answered the purchase window goes no further.
    let answering = !answered.is_empty();
    answered.clear();
    if modals.blocks() || merchant.is_none() || asking.is_some() || answering || !(left || right) {
        return;
    }
    let Some(at) = screen_point(&pointer, &ui_scale, &windows) else {
        return;
    };
    let Some(cell) = backpack::cell_in(at - GRID, (COLUMNS, ROWS)) else {
        return;
    };
    if art.is_some_and(|art| art.0.is_some())
        || trading
            .tables
            .as_deref()
            .is_some_and(|tables| crate::blacksmith::holds_upgrade(&pack, tables))
    {
        return;
    }
    if let Some(held) = pack.held.clone() {
        if !left {
            return;
        }
        pack.held = None;
        let price = trading.fetches(&held.dropped);
        commands.insert_resource(Pending::Sell {
            key: held.key,
            dropped: Box::new(held.dropped),
            size: held.size,
            price,
        });
        commands.insert_resource(Asking {
            ask: Ask::Sell,
            price,
        });
        return;
    }
    let shelf = shelf(&wares, showing.0);
    let Some(placed) = shelf.grid.at(cell).copied() else {
        return;
    };
    let Some(dropped) = shelf
        .items
        .iter()
        .find(|(k, _)| *k == placed.key)
        .map(|(_, d)| d.clone())
    else {
        return;
    };
    let price = trading.costs(&dropped);
    let ask = if pack.grid.first_fit(placed.size).is_none() {
        Ask::Full
    } else if price > i64::from(pack.gold) {
        Ask::Poor
    } else if right {
        buy(&mut wares, &mut pack, (showing.0, placed.key, price));
        return;
    } else {
        commands.insert_resource(Pending::Buy {
            page: showing.0,
            key: placed.key,
            price,
        });
        Ask::Buy
    };
    commands.insert_resource(Asking { ask, price });
}

/// The purchase window's answer (the merchant's event `0x2E` 1 and 3): Yes buys or sells what
/// waits; No to a sale puts the item back onto the cursor.
fn answer(
    mut commands: Commands,
    mut answers: MessageReader<Answered>,
    pending: Option<Res<Pending>>,
    (mut wares, mut pack): (ResMut<Wares>, ResMut<Pack>),
    trading: Trading,
) {
    for answer in answers.read() {
        let Some(pending) = pending.as_deref().cloned() else {
            continue;
        };
        commands.remove_resource::<Pending>();
        match (pending, answer.yes) {
            (Pending::Buy { page, key, price }, true) => {
                buy(&mut wares, &mut pack, (page, key, price));
            }
            (
                Pending::Sell {
                    key,
                    dropped,
                    size,
                    price,
                },
                true,
            ) => {
                pack.release_use(key);
                let page = trading.page_of(&dropped);
                sell(&mut wares, &mut pack, (*dropped, size, price, page));
            }
            (
                Pending::Sell {
                    key, dropped, size, ..
                },
                false,
            ) => {
                pack.restore_held(crate::pickup::Held {
                    key,
                    dropped: *dropped,
                    size,
                });
            }
            (Pending::Buy { .. }, false) => {}
        }
    }
}

/// Shift with a left press on the backpack's item while the window shows sells it at once
/// (`0x6C0150`, `0x75A9B0`) regardless of what the cursor holds, before the backpack's own press
/// inspects the cursor.
fn sell_shifted(
    (buttons, keys): (Res<ButtonInput<MouseButton>>, crate::controls::Keys),
    (merchant, page): (Option<Res<Merchant>>, Res<crate::inventory::Page>),
    (mut wares, mut pack): (ResMut<Wares>, ResMut<Pack>),
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (asking, modals): (Option<Res<Asking>>, crate::inventory::Modals),
    trading: Trading,
) {
    if modals.blocks()
        || merchant.is_none()
        || asking.is_some()
        || !buttons.just_pressed(MouseButton::Left)
        || !keys.pressed(crate::controls::Action::SendItem)
    {
        return;
    }
    let Some(cell) =
        backpack::on_grid(&pointer, &ui_scale, &windows, &page).and_then(backpack::cell_under)
    else {
        return;
    };
    let Some(placed) = pack.grid.at(cell).copied() else {
        return;
    };
    let Some((_, dropped)) = pack.take_out(placed.key) else {
        return;
    };
    let price = trading.fetches(&dropped);
    let page = trading.page_of(&dropped);
    sell(&mut wares, &mut pack, (dropped, placed.size, price, page));
}

/// Forgets a trade that waits as the window goes, returning any pending sold item to the pack
/// and closing any stranded purchase dialog (`0x6C5A50`).
fn forget(
    mut commands: Commands,
    merchant: Option<Res<Merchant>>,
    pending: Option<Res<Pending>>,
    asking: Option<Res<Asking>>,
    mut pack: ResMut<Pack>,
) {
    if merchant.is_some() {
        return;
    }
    if let Some(pending) = pending {
        if let Pending::Sell {
            key, dropped, size, ..
        } = pending.as_ref()
        {
            pack.restore_held(crate::pickup::Held {
                key: *key,
                dropped: (**dropped).clone(),
                size: *size,
            });
        }
        commands.remove_resource::<Pending>();
    }
    if asking.is_some() {
        commands.remove_resource::<Asking>();
    }
}

/// Clears merchant session state when leaving a game so nothing leaks into menus or the next
/// game (`docs/re/trade.md, "The merchant's window"`).
fn leave(mut commands: Commands) {
    commands.remove_resource::<Merchant>();
    commands.remove_resource::<Pending>();
    commands.insert_resource(Showing::default());
}

/// The merchant's window.
pub struct MerchantPlugin;

impl Plugin for MerchantPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Wares>()
            .init_resource::<Showing>()
            .add_systems(OnEnter(AppState::InGame), |mut commands: Commands| {
                commands.insert_resource(Wares::default());
            })
            .add_systems(OnExit(AppState::InGame), leave)
            .add_systems(
                Update,
                (
                    visit, follow, show, select, choose_tab, answer, press_page, forget, lay_out,
                    tint,
                )
                    .chain()
                    .after(crate::inventory::Opened)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                Update,
                sell_shifted
                    .before(crate::held::Click)
                    .after(crate::inventory::Opened)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_dropped(item: u32) -> Dropped {
        Dropped {
            kind: opensacred_rules::drops::Kind::Weapon,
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
        }
    }

    #[test]
    fn forgetting_merchant_restores_pending_sell_with_use_and_clears_asking() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        let mut pack = Pack::default();
        assert!(pack.hold(sample_dropped(6081), (1, 1)));
        pack.bind_use("use_barrel".into());
        let held = pack.held.take().unwrap();
        let key = held.key;
        app.insert_resource(pack);
        app.insert_resource(Pending::Sell {
            key,
            dropped: Box::new(held.dropped),
            size: held.size,
            price: 15,
        });
        app.insert_resource(Asking {
            ask: Ask::Sell,
            price: 15,
        });
        app.add_systems(Update, forget);
        app.update();

        assert!(app.world().get_resource::<Pending>().is_none());
        assert!(app.world().get_resource::<Asking>().is_none());
        let pack = app.world().resource::<Pack>();
        let restored = pack.held.as_ref().expect("pending item restored to cursor");
        assert_eq!(restored.key, key);
        assert_eq!(restored.dropped.item, 6081);
        assert_eq!(pack.use_of(key), Some("use_barrel"));
    }

    #[test]
    fn pending_sell_cancel_keeps_use_and_accept_or_shift_sell_clears_uses() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<Answered>()
            .init_resource::<Wares>()
            .init_resource::<crate::fight::Experience>();
        let mut pack = Pack::default();
        assert!(pack.hold(sample_dropped(6081), (1, 1)));
        pack.bind_use("use_barrel".into());
        let held = pack.held.take().unwrap();
        let key = held.key;
        app.insert_resource(pack);
        app.insert_resource(Pending::Sell {
            key,
            dropped: Box::new(held.dropped),
            size: held.size,
            price: 25,
        });
        app.add_systems(Update, answer);

        // Answering No returns the item to `pack.held` keeping its key and `Use:` binding.
        app.world_mut().write_message(Answered {
            ask: Ask::Sell,
            yes: false,
        });
        app.update();
        {
            let pack = app.world().resource::<Pack>();
            let held = pack.held.as_ref().expect("item returned on No");
            assert_eq!(held.key, key);
            assert_eq!(pack.use_of(key), Some("use_barrel"));
        }

        // Answering Yes completes the sale and removes the `pack.uses` entry.
        let held = app.world_mut().resource_mut::<Pack>().held.take().unwrap();
        app.insert_resource(Pending::Sell {
            key: held.key,
            dropped: Box::new(held.dropped),
            size: held.size,
            price: 25,
        });
        app.world_mut().write_message(Answered {
            ask: Ask::Sell,
            yes: true,
        });
        app.update();
        let pack = app.world().resource::<Pack>();
        assert!(pack.held.is_none());
        assert_eq!(pack.gold, 25);
        assert!(pack.uses.is_empty());

        // `Pack::take_out` (used by `sell_shifted`) clears `pack.uses` immediately too.
        let mut pack = Pack::default();
        assert!(pack.take(sample_dropped(6081), (1, 1)));
        pack.bind_use("use_shifted".into());
        let k = pack.items[0].0;
        assert!(pack.take_out(k).is_some());
        assert!(pack.uses.is_empty());
    }

    #[test]
    fn merchant_tab_select_accepts_right_click_with_four_px_shift() {
        let mut app = App::new();
        app.insert_resource(Merchant {
            creature: Entity::PLACEHOLDER,
            key: 0,
            kind: 0,
            level: 1,
            visiting: false,
        })
        .init_resource::<Wares>()
        .add_message::<crate::sfx::Play>()
        .insert_resource(Showing(Page::Weapons))
        .insert_resource(Pointer(Some(Vec2::new(200.0, 21.0))));
        let mut buttons = ButtonInput::<MouseButton>::default();
        buttons.press(MouseButton::Right);
        app.insert_resource(buttons);
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..Window::default()
        });
        // Tab at (144, 19) size 128x19 -> click rect y is 23..42.
        app.world_mut().spawn((
            Tab(Page::Armour),
            ComputedNode {
                size: Vec2::new(128.0, 19.0),
                inverse_scale_factor: 1.0,
                ..ComputedNode::DEFAULT
            },
            UiGlobalTransform::from_xy(208.0, 28.5),
        ));

        // y = 21 is above y + 4 (23): ignored.
        app.world_mut().run_system_cached(select).unwrap();
        assert_eq!(app.world().resource::<Showing>().0, Page::Weapons);

        // y = 40 is inside [23, 42]: right-click selects Page::Armour.
        app.world_mut()
            .insert_resource(Pointer(Some(Vec2::new(200.0, 40.0))));
        app.world_mut().run_system_cached(select).unwrap();
        assert_eq!(app.world().resource::<Showing>().0, Page::Armour);
    }

    #[test]
    fn leaving_in_game_clears_merchant_pending_and_showing_without_leaking_held_item() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .insert_state(AppState::InGame)
            .init_resource::<Shown>()
            .init_resource::<Pack>()
            .init_resource::<Showing>()
            .add_systems(OnExit(AppState::InGame), leave)
            .add_systems(
                Update,
                (follow, forget).chain().run_if(in_state(AppState::InGame)),
            );
        app.insert_resource(Merchant {
            creature: Entity::PLACEHOLDER,
            key: 1,
            kind: 100,
            level: 5,
            visiting: false,
        });
        app.insert_resource(Pending::Sell {
            key: 9,
            dropped: Box::new(sample_dropped(1711)),
            size: (1, 1),
            price: 50,
        });
        app.insert_resource(Showing(Page::Armour));
        app.update();

        // Exit InGame -> Menu clears Merchant, Pending, and resets Showing to Weapons.
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Menu);
        app.update();
        assert!(app.world().get_resource::<Merchant>().is_none());
        assert!(app.world().get_resource::<Pending>().is_none());
        assert_eq!(app.world().resource::<Showing>().0, Page::Weapons);

        // Entering a new game leaves Pack::held empty.
        app.insert_resource(Shown(false));
        app.insert_resource(Pack::default());
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::InGame);
        app.update();
        assert!(app.world().resource::<Pack>().held.is_none());
    }

    #[test]
    fn open_emits_no_7109_while_tab_clicks_emit_7109_twice_and_auto_sort_shelf() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<crate::sfx::Play>()
            .init_resource::<Shown>()
            .init_resource::<Wares>()
            .insert_resource(Showing(Page::Weapons))
            .insert_resource(Tables::of_items(&[(100, 5, 0), (200, 9, 0)]));
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..Window::default()
        });
        let trader = app.world_mut().spawn_empty().id();
        open(app.world_mut(), trader);
        assert!(
            app.world_mut()
                .resource_mut::<Messages<crate::sfx::Play>>()
                .drain()
                .next()
                .is_none(),
            "merchant::open must not emit 7109"
        );

        // Spawn Weapons tab at x=16..144, Armour tab at x=144..272, y=19..38 (click y=23..42).
        app.world_mut().spawn((
            Tab(Page::Weapons),
            ComputedNode {
                size: Vec2::new(128.0, 19.0),
                inverse_scale_factor: 1.0,
                ..ComputedNode::DEFAULT
            },
            UiGlobalTransform::from_xy(80.0, 28.5),
        ));
        app.world_mut().spawn((
            Tab(Page::Armour),
            ComputedNode {
                size: Vec2::new(128.0, 19.0),
                inverse_scale_factor: 1.0,
                ..ComputedNode::DEFAULT
            },
            UiGlobalTransform::from_xy(208.0, 28.5),
        ));

        let click_tab = |app: &mut App, x: f32| {
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Left);
            app.insert_resource(buttons);
            app.insert_resource(Pointer(Some(Vec2::new(x, 32.0))));
            app.world_mut().run_system_cached(select).unwrap();
            app.world_mut()
                .resource_mut::<Messages<crate::sfx::Play>>()
                .drain()
                .map(|p| p.sound)
                .collect::<Vec<_>>()
        };

        // Clicking Armors, then re-clicking Armors, emits [7109, 7109] each time.
        let twice = [
            crate::sfx::Of::Id(SHOW_SOUND),
            crate::sfx::Of::Id(SHOW_SOUND),
        ];
        assert_eq!(click_tab(&mut app, 208.0), twice);
        assert_eq!(app.world().resource::<Showing>().0, Page::Armour);
        assert_eq!(click_tab(&mut app, 208.0), twice);

        // Put a gap at (0, 0) on Page::Weapons, switch to Weapons, and re-click: compacts in mode 0.
        let (k_weapon, k_potion) = {
            let mut wares = app.world_mut().resource_mut::<Wares>();
            let shelf = wares.0.shelf(Page::Weapons);
            let filler = shelf.put(sample_dropped(100), (1, 1)).unwrap();
            let k_weapon = shelf.put(sample_dropped(100), (1, 1)).unwrap();
            let k_potion = shelf.put(sample_dropped(200), (1, 1)).unwrap();
            assert!(shelf.take(filler).is_some());
            (k_weapon, k_potion)
        };
        assert_eq!(click_tab(&mut app, 80.0), twice);
        let shelf = app.world().resource::<Wares>().0.shelves[0].clone();
        assert_eq!(shelf.grid.at((0, 0)).map(|p| p.key), Some(k_potion));
        assert_eq!(shelf.grid.at((0, 1)).map(|p| p.key), Some(k_weapon));
    }

    #[test]
    fn press_page_ignores_held_art_and_upgrade_and_shift_sell_keeps_cursor_silent() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::state::app::StatesPlugin,
        ))
        .insert_state(AppState::InGame)
        .add_message::<Answered>()
        .add_message::<crate::sfx::Play>()
        .init_resource::<crate::controls::Controls>()
        .init_resource::<crate::fight::Experience>()
        .insert_resource(Shown(true))
        .insert_resource(crate::inventory::Page(0))
        .insert_resource(Showing(Page::Weapons))
        .insert_resource(UiScale(1.0))
        .insert_resource(
            Tables::of_items(&[
                (1711, 5, 0),
                (1712, 5, 0),
                (8000, opensacred_rules::smith::UPGRADES, 0),
            ])
            .with_prices(&[(1711, 200), (1712, 200), (8000, 100)]),
        )
        .insert_resource(Merchant {
            creature: Entity::PLACEHOLDER,
            key: 1,
            kind: 100,
            level: 1,
            visiting: false,
        });
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..Window::default()
        });
        let mut wares = Wares::default();
        wares
            .0
            .shelf(Page::Weapons)
            .put(sample_dropped(1711), (1, 1));
        app.insert_resource(wares);
        let mut pack = Pack::default();
        pack.gold = 5_000;
        app.insert_resource(pack);

        // 1a. Holding an art/combo ignores left and right clicks on merchant items.
        app.insert_resource(crate::art_slots::HeldArt(Some(1)));
        for btn in [MouseButton::Left, MouseButton::Right] {
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(btn);
            app.insert_resource(buttons);
            app.insert_resource(Pointer(Some(GRID + Vec2::splat(10.0))));
            app.world_mut().run_system_cached(press_page).unwrap();
            assert!(app.world().get_resource::<Asking>().is_none());
            assert_eq!(app.world().resource::<Wares>().0.shelves[0].items.len(), 1);
        }
        app.insert_resource(crate::art_slots::HeldArt(None));

        // 1b. Holding a smith upgrade ignores clicks on merchant items without prompting to sell.
        assert!(
            app.world_mut()
                .resource_mut::<Pack>()
                .hold(sample_dropped(8000), (1, 1))
        );
        for btn in [MouseButton::Left, MouseButton::Right] {
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(btn);
            app.insert_resource(buttons);
            app.insert_resource(Pointer(Some(GRID + Vec2::splat(10.0))));
            app.world_mut().run_system_cached(press_page).unwrap();
            assert!(app.world().get_resource::<Asking>().is_none());
            assert!(app.world().resource::<Pack>().held.is_some());
        }
        app.world_mut().resource_mut::<Pack>().held = None;

        // 2a. Shift+left sells backpack (0, 0) while holding another item without dropping it or
        // playing put_sound.
        app.add_systems(
            Update,
            (
                sell_shifted.before(crate::held::Click),
                crate::held::click.in_set(crate::held::Click),
            ),
        );
        {
            let mut pack = app.world_mut().resource_mut::<Pack>();
            assert!(pack.put(sample_dropped(1711), (0, 0), (1, 1)));
            assert!(pack.hold(sample_dropped(1712), (1, 1)));
        }
        let mut buttons = ButtonInput::<MouseButton>::default();
        buttons.press(MouseButton::Left);
        app.insert_resource(buttons);
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::ShiftLeft);
        app.insert_resource(keys);
        app.insert_resource(Pointer(Some(crate::backpack::GRID + Vec2::splat(10.0))));
        app.update();
        assert!(app.world().resource::<Pack>().grid.at((0, 0)).is_none());
        assert_eq!(
            app.world()
                .resource::<Pack>()
                .held
                .as_ref()
                .map(|h| h.dropped.item),
            Some(1712)
        );
        assert!(
            app.world_mut()
                .resource_mut::<Messages<crate::sfx::Play>>()
                .drain()
                .next()
                .is_none()
        );

        // 2b. Shift+left sells backpack (0, 0) while holding an art without playing PUT_FAILED.
        {
            let mut pack = app.world_mut().resource_mut::<Pack>();
            pack.held = None;
            assert!(pack.put(sample_dropped(1711), (0, 0), (1, 1)));
        }
        app.insert_resource(crate::art_slots::HeldArt(Some(1)));
        let mut buttons = ButtonInput::<MouseButton>::default();
        buttons.press(MouseButton::Left);
        app.insert_resource(buttons);
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::ShiftLeft);
        app.insert_resource(keys);
        app.update();
        assert!(app.world().resource::<Pack>().grid.at((0, 0)).is_none());
        assert!(
            app.world()
                .resource::<crate::art_slots::HeldArt>()
                .0
                .is_some()
        );
        assert!(
            app.world_mut()
                .resource_mut::<Messages<crate::sfx::Play>>()
                .drain()
                .next()
                .is_none()
        );
    }

    #[test]
    fn covering_modals_block_merchant_select_press_page_and_sell_shifted() {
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
                w.insert_resource(Asking {
                    ask: Ask::Buy,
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

        // 1. `select` (tab click)
        let run_select = |setup: fn(&mut World)| -> Page {
            let mut app = App::new();
            app.add_message::<crate::sfx::Play>()
                .insert_resource(Merchant {
                    creature: Entity::PLACEHOLDER,
                    key: 1,
                    kind: 76,
                    level: 1,
                    visiting: false,
                })
                .insert_resource(Showing(Page::Weapons))
                .insert_resource(Wares::default())
                .insert_resource(Pointer(Some(Vec2::new(200.0, 40.0))));
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Left);
            app.insert_resource(buttons);
            app.world_mut().spawn(Window {
                resolution: (1024, 768).into(),
                ..Window::default()
            });
            app.world_mut().spawn((
                Tab(Page::Armour),
                ComputedNode {
                    size: Vec2::new(128.0, 20.0),
                    inverse_scale_factor: 1.0,
                    ..ComputedNode::DEFAULT
                },
                UiGlobalTransform::from_xy(200.0, 36.0),
            ));
            setup(app.world_mut());
            app.world_mut().run_system_cached(select).unwrap();
            app.world().resource::<Showing>().0
        };
        for (name, setup) in cases {
            assert_eq!(run_select(setup), Page::Weapons, "{name} must block select");
        }
        assert_eq!(run_select(|_| {}), Page::Armour);

        // 2. `press_page` (left-click with held item asks to sell; drains Answered even when blocked)
        let run_page = |setup: fn(&mut World)| -> (bool, usize) {
            let mut app = App::new();
            app.add_message::<Answered>()
                .insert_resource(Merchant {
                    creature: Entity::PLACEHOLDER,
                    key: 1,
                    kind: 76,
                    level: 1,
                    visiting: false,
                })
                .insert_resource(Showing(Page::Weapons))
                .insert_resource(Wares::default())
                .insert_resource(crate::fight::Experience::default())
                .insert_resource(UiScale(1.0))
                .insert_resource(Pointer(Some(GRID + Vec2::new(16.0, 16.0))));
            let mut pack = Pack::default();
            assert!(pack.hold(sample_dropped(1711), (1, 1)));
            app.insert_resource(pack);
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Left);
            app.insert_resource(buttons);
            app.world_mut().spawn(Window {
                resolution: (1024, 768).into(),
                ..Window::default()
            });
            setup(app.world_mut());
            app.world_mut().run_system_cached(press_page).unwrap();
            let pending = app.world().contains_resource::<Pending>();
            let left_answers = app.world().resource::<Messages<Answered>>().len();
            (pending, left_answers)
        };
        for (name, setup) in cases {
            assert!(!run_page(setup).0, "{name} must block press_page");
        }
        assert!(run_page(|_| {}).0);

        // 3. `sell_shifted` (Shift+left sells backpack (0, 0))
        let run_shift = |setup: fn(&mut World)| -> bool {
            let mut app = App::new();
            app.insert_resource(Merchant {
                creature: Entity::PLACEHOLDER,
                key: 1,
                kind: 76,
                level: 1,
                visiting: false,
            })
            .insert_resource(crate::inventory::Page(0))
            .insert_resource(Wares::default())
            .insert_resource(crate::fight::Experience::default())
            .insert_resource(crate::controls::Controls::default())
            .insert_resource(UiScale(1.0))
            .insert_resource(Pointer(Some(backpack::GRID + Vec2::new(16.0, 16.0))));
            let mut pack = Pack::default();
            assert!(pack.put(sample_dropped(1711), (0, 0), (1, 1)));
            app.insert_resource(pack);
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Left);
            app.insert_resource(buttons);
            let mut keys = ButtonInput::<KeyCode>::default();
            keys.press(KeyCode::ShiftLeft);
            app.insert_resource(keys);
            app.world_mut().spawn(Window {
                resolution: (1024, 768).into(),
                ..Window::default()
            });
            setup(app.world_mut());
            app.world_mut().run_system_cached(sell_shifted).unwrap();
            app.world().resource::<Pack>().grid.at((0, 0)).is_none()
        };
        for (name, setup) in cases {
            assert!(!run_shift(setup), "{name} must block sell_shifted");
        }
        assert!(run_shift(|_| {}));
    }
}
