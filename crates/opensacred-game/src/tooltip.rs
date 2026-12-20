//! The items' tooltip (#1273; docs/re/inventory.md, §9; docs/re/interface.md, "The tooltip"): as
//! the pointer rests on an item of the backpack's grid, its tooltip shows at the item's right edge
//! and 16 and its top and 16 (`0x6C1480`, the manager's tooltip of the style `0xB`), kept 16
//! pixels within the screen (`0x6E7AF0`, the style's bit 8), until the pointer leaves the item.
//! The same window tells the items of a merchant's page (#1618), of the bar's weapon sets (#1689),
//! of the equipment window (#1704), of the smith's window (#1821), of the combat master's
//! EXCHANGE page (#1895) and of the town stash's window (#3085), and the arts of the bar's art slots (#1694) and of the spells page
//! (#1696, `art`), each at its own place (`grid`).
//!
//! The window (`cUI_Tooltip`, `0x6E76C0`, `0x6E7AF0`, its border `0x727B30`): a black panel at
//! half alpha (**measured**), its text 4 pixels in, a line of 20 pixels, the font's height; its
//! width the text's and 8, its height the lines' and 4; and its border of `UI_STATIC_BORDER`s
//! about it: the image 21 (32 × 6) along its top from (4, −4) and its bottom from (4, H − 3), the
//! image 34 (6 × 32) down its left at −4 and its right at W, and the image 55 (38 × 18) at its
//! corners, the top right's at (W − 24, −11) as stored and the others turned about across, along
//! or both at (−13, −11), (W − 24, H − 8) and (−13, H − 8).
//!
//! An item's sockets (#1691, `0x5C0A70`): the window 40 pixels higher and at least 40 a socket
//! and 16 wide, and at its bottom left, 8 in and 40 up, a square of 32 for each socket 40 apart,
//! its kind's colour at the alpha `0x8F` under the image 171 tinted by it at `0x5F`, and a filled
//! socket's item's model at its centre, which a camera of their own draws into a picture over the
//! row.
//!
//! The equipment window's set icon under the pointer shows the list of the sets worn (#1670,
//! `0x6B7F0F`, `set`) with its top left at (512, 256), of the style `0x8B`.
//!
//! The controls' tooltips (docs/re/interface.md, "The bar's and the column's tooltips"): a
//! control's text in the same panel, which the control's own module shows once the pointer has
//! rested on it (`Rest`, `spawn_tip` and its kin), and which `centre_tips` centres on its point or
//! puts at its corner, by its style, 16 pixels within the screen.

pub(crate) mod art;
pub(crate) mod lines;
mod set;

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use opensacred_rules::drops::Dropped;

use crate::arts::HeroArts;
use crate::backpack::{self, CELL, GRID, cell_under, on_grid};
use crate::bar::{self, UiImages};
use crate::choice::Layer;
use crate::cursors::item_name;
use crate::drops::Tables;
use crate::fight::{Combat, Experience, Rules};
use crate::game::{AppState, FONT};
use crate::hero::Body;
use crate::hud::Pointer;
use crate::inventory::Shown;
use crate::lines::Texts;
use crate::pickup::Pack;

/// The panel's colour (**measured** 2026-10-30: black at half alpha), its text's inset and line,
/// and the font's size that fills the line (**estimate**).
pub(crate) const PANEL: Color = Color::linear_rgba(0.0, 0.0, 0.0, 0.5);
pub(crate) const INSET: f32 = 4.0;
const LINE: f32 = 20.0;
pub(crate) const FONT_SIZE: f32 = 20.0;
/// The tooltip's place from the item's top right, and how far it keeps within the screen.
const FROM_ITEM: Vec2 = Vec2::new(16.0, 16.0);
pub(crate) const MARGIN: f32 = 16.0;
/// The border's images: the edges along and down, and the corner.
const EDGE_ALONG: u32 = 21;
const EDGE_DOWN: u32 = 34;
const CORNER: u32 = 55;
/// A socket's square in an item's tooltip (`0x5C0A70`): its side, how far apart the squares stand
/// along their row, the row's corner from the window's bottom left, in and up, and the room the
/// window grows by for it (`0x6E7AF0`, `0x6E76C0`).
const SOCKET: f32 = 32.0;
const SOCKETS_APART: f32 = 40.0;
const SOCKETS_IN: f32 = 8.0;
const SOCKETS_ROOM: f32 = 40.0;
/// What a window with sockets is at least wider than its sockets' 40 each (`0x6E7AF0`).
const SOCKETS_WIDER: f32 = 16.0;
/// The image over a socket's square, the colours of the sockets' kinds 1 to 4 (any other white),
/// and the alphas of the square and of the image tinted by its colour.
const SOCKET_IMAGE: u32 = 171;
const SOCKET_COLOURS: [u32; 4] = [0x00B1_4910, 0x00A1_A1A1, 0x00D8_AB30, 0x0000_9F00];
const SQUARE_ALPHA: u32 = 0x8F;
const IMAGE_ALPHA: u32 = 0x5F;
/// The render layer of the sockets' items' models.
const MODELS: usize = 19;

/// The colour of `dropped`'s name, as its tooltip's first line and the name beside the cursor
/// take it (`0x5C13C0`, the item's query 2; #1777): its set's, its rune's class's or its
/// quality's, its record's quality where it holds none of its own.
pub(crate) fn name_colour(tables: &Tables, dropped: &Dropped) -> u32 {
    let record = tables.record_of(dropped);
    let quality = if dropped.quality != 0 {
        dropped.quality
    } else {
        u8::try_from((record.word >> 16) & 0xF).unwrap_or(0)
    };
    lines::name_colour_of(
        tables.set_name(dropped.item).is_some(),
        tables.category(dropped.item),
        record.word,
        quality,
    )
}

/// A colour of an ARGB word, in the frame's sRGB values (`hud`).
pub(crate) fn argb(colour: u32) -> Color {
    let [a, r, g, b] = colour.to_be_bytes().map(|c| f32::from(c) / 255.0);
    Color::linear_rgba(r, g, b, a)
}

/// A piece of a tooltip's line: a text in its colour (`\c`, `\w`), or an image of the
/// interface tinted by a colour with its alpha (`\g`, the line advancing by its width).
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Piece {
    Text(String, u32),
    Image(u32, u32),
}

/// A line of a tooltip: its pieces.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Line(pub Vec<Piece>);

impl Line {
    /// A line of one text in one colour.
    pub(crate) fn of(text: impl Into<String>, colour: u32) -> Self {
        Self(vec![Piece::Text(text.into(), colour)])
    }
}

/// What the tooltip weighs an item against: the hero's arts' table and skills, its level and its
/// fight's values, the items' tables, the fight's rules and the potions.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Weighing<'w, 's> {
    tables: Option<Res<'w, Tables>>,
    rules: Res<'w, Rules>,
    arts: Option<Res<'w, HeroArts>>,
    experience: Res<'w, Experience>,
    potions: Option<Res<'w, crate::belt::Potions>>,
    heroes: Query<'w, 's, &'static Combat, With<Body>>,
    /// The hero's points spent on its attributes (`fight::Base::extras`).
    bases: Query<'w, 's, &'static crate::fight::Base, With<Body>>,
    holding: Query<'w, 's, &'static crate::fight::Holding, With<Body>>,
    difficulty: Option<Res<'w, crate::game::Difficulty>>,
    clips: Option<Res<'w, crate::hero::Clips>>,
    clock: Option<Res<'w, crate::daynight::Clock>>,
    forms: Option<Res<'w, crate::forms::Forms>>,
    sets: Option<Res<'w, crate::sets::WeaponSets>>,
    combos: Option<Res<'w, crate::combos::HeroCombos>>,
}

impl Weighing<'_, '_> {
    /// The fight's rules, by which an item's level goes (`drops::Tables::item_level`).
    pub(crate) fn rules(&self) -> &opensacred_rules::fight::Rules {
        &self.rules.0
    }

    /// The name of the art `id` of the texts `texts`, a spell's or a weapon art's.
    fn art_name(&self, texts: Option<&Texts>, id: u32) -> Option<String> {
        let arts = self.arts.as_deref()?;
        let id = u16::try_from(id).ok()?;
        let name = arts
            .tables
            .spells
            .iter()
            .find(|spell| spell.id == id)
            .map(|spell| spell.name)
            .or_else(|| {
                arts.tables
                    .weapon_arts
                    .iter()
                    .find(|art| art.id == id)
                    .map(|art| art.name)
            })?;
        texts?.id(name).map(str::to_owned)
    }

    /// The list of the sets that the hero wears, of the texts `texts` (#1670, `0x5711F0`).
    fn set_lines(&self, texts: Option<&Texts>) -> Vec<Line> {
        let (Some(tables), Some(holding), Some(combat)) = (
            self.tables.as_deref(),
            self.holding.iter().next(),
            self.heroes.iter().next(),
        ) else {
            return Vec::new();
        };
        let text = |name: &str| texts.and_then(|texts| texts.named(name)).map(str::to_owned);
        let art = |id: u32| self.art_name(texts, id);
        let words = lines::Words {
            text: &text,
            art: &art,
        };
        let wearer = set::Wearer {
            level: self.experience.0.level,
            attributes: combat.attributes,
            rules: &self.rules.0,
            night: self
                .arts
                .as_deref()
                .is_some_and(|arts| arts.kind == opensacred_rules::arts::VAMPIRESS_BY_NIGHT),
        };
        let difficulty = self.difficulty.as_deref().map(|d| d.0).unwrap_or_default();
        set::lines(
            (&holding.0.sets.worn, holding.0.sets.dominance),
            difficulty,
            &|set| tables.set_pieces(set),
            &wearer,
            &words,
        )
    }

    /// The tooltip's lines of the combo `art` in a slot of the texts `texts` (`0x581550`'s mode 3,
    /// #3114): a line for each step that holds an art, its name and its level, then its time over
    /// its speed between the regeneration's label and its unit, all white; none for another art.
    fn combo_lines(&self, art: u16, texts: Option<&Texts>) -> Vec<Line> {
        let (Some(combo), Some(arts), Some(texts)) = (
            self.combos.as_deref().and_then(|combos| combos.get(art)),
            self.arts.as_deref(),
            texts,
        ) else {
            return Vec::new();
        };
        let label = |name: &str| texts.named(name).unwrap_or_default();
        crate::combos::step_lines(combo, arts, texts)
            .into_iter()
            .chain([format!(
                "{}: {:.1}{}",
                label("1107"),
                combo.shown_time(),
                label("1146")
            )])
            .map(|line| Line::of(line, WHITE))
            .collect()
    }

    /// The tooltip's lines of the art `art` of the texts `texts` (`0x5893B0`, #1694), and with
    /// `next` a held art's next level (the spells page's, #1696).
    fn art_lines(&self, art: u16, texts: Option<&Texts>, next: bool) -> Vec<Line> {
        let (Some(arts), Some(combat)) = (self.arts.as_deref(), self.heroes.iter().next()) else {
            return Vec::new();
        };
        // The day of the original's renderer, 05:20 to 20:20.
        let day = self
            .clock
            .as_deref()
            .is_none_or(|clock| (320..1220).contains(&clock.minute()));
        let hero = art::Hero {
            kind: arts.kind,
            level: self.experience.0.level,
            arts: &arts.arts,
            speeds: arts.speeds,
            multipliers: combat.multipliers,
            spells: combat.spells,
            attributes: combat.attributes,
            spent: self.bases.iter().next().map_or([0; 6], |base| base.extras),
            skills: &arts.skills,
            ranged: self
                .holding
                .iter()
                .next()
                .is_some_and(|holding| holding.0.ranged),
            day,
            rules: &self.rules,
            halved: self
                .clips
                .as_deref()
                .is_some_and(|clips| clips.arts.iter().any(|art| art.halved)),
            thrown: art::Thrown {
                strike: self
                    .holding
                    .iter()
                    .next()
                    .is_some_and(|holding| holding.0.weapon)
                    .then_some(combat.damage),
                hurled: self.tables.as_deref().zip(self.sets.as_deref()).and_then(
                    |(tables, sets)| {
                        let item = sets.hurled()?;
                        Some(
                            tables
                                .own_values(item)
                                .hurled_damage(combat.attributes, None),
                        )
                    },
                ),
            },
            night_times: self
                .holding
                .iter()
                .next()
                .map_or(1.0, |holding| holding.0.sets.night_form_times()),
            flight_times: self
                .holding
                .iter()
                .next()
                .map_or(1.0, |holding| holding.0.sets.flight_times()),
        };
        let text = |name: &str| texts.and_then(|texts| texts.named(name)).map(str::to_owned);
        let id = |id: u32| texts.and_then(|texts| texts.id(id)).map(str::to_owned);
        let words = art::Words {
            text: &text,
            id: &id,
        };
        art::lines(art, &hero, &arts.tables, &words, next)
    }

    /// The lines of what waits for the smith's sockets, of the texts `texts` (`0x6A33A0`): each
    /// item's text of the flags `0x11` in turn, an upgrade's as the smith's view of it tells it.
    pub(crate) fn waiting_lines(
        &self,
        waiting: &[(Dropped, bool)],
        texts: Option<&Texts>,
    ) -> Vec<Line> {
        waiting
            .iter()
            .flat_map(|(dropped, view)| {
                let ask = Ask {
                    flags: lines::WAITING_ASK,
                    view: *view,
                };
                self.lines(dropped, "", texts, (false, ask))
            })
            .collect()
    }

    /// The tooltip's lines of `dropped`, named `name`, of the texts `texts`, those that `ask`
    /// asks for, its price as the hero would buy it where `buying` (a merchant's, #1618), else as
    /// it would sell it.
    fn lines(
        &self,
        dropped: &Dropped,
        name: &str,
        texts: Option<&Texts>,
        (buying, ask): (bool, Ask),
    ) -> Vec<Line> {
        let Some(tables) = self.tables.as_deref() else {
            return vec![Line::of(name, WHITE)];
        };
        // The smith's view of an item, and an upgrade, of the view's class (`cBsItem3D`,
        // `0x5C95C0`): its name plain on a line of its own, then the item's lines without the
        // flag 4, the price and the damage's and the protection's lines.
        let view = ask.view || tables.category(dropped.item) == opensacred_rules::smith::UPGRADES;
        let flags = if view {
            ask.flags & !(lines::NAME | lines::PRICE)
        } else {
            ask.flags
        };
        let named = (view && ask.flags & lines::NAME != 0).then(|| Line::of(name, WHITE));
        let record = tables.record_of(dropped);
        // Its values with its sockets' items' bonuses merged into its own where they are alike,
        // and what is left of theirs (`0x5C4220`); a record's at its template's scale, which the
        // pace's slowing reads (#2743).
        let mut values = tables.values(dropped);
        let (bonuses, left) =
            opensacred_rules::smith::shown_bonuses(values.bonuses, &dropped.socketed);
        values.bonuses = bonuses;
        // Its level (`drops::Tables::item_level`) and the level asked of it, which the use's test
        // weighs (`drops::Tables::asked_level`, #2742): of its values, a record's at its
        // template's scale as the client works them out as it loads the types (#2743), a
        // potion's none, a scroll's level none, as their files hold them (seen, #1273); with its
        // sockets filled, of its level (`0x5C0810`, #1661).
        let level = tables.item_level(dropped, &self.rules);
        let asked = tables.asked_level(dropped, &self.rules);
        let quality = if dropped.quality != 0 {
            dropped.quality
        } else {
            u8::try_from((record.word >> 16) & 0xF).unwrap_or(0)
        };
        let item = lines::Item {
            item: dropped.item,
            name,
            category: tables.category(dropped.item),
            record,
            price: tables.trade_price(dropped),
            buying,
            quality,
            values,
            level,
            asked,
            drink: self
                .potions
                .as_deref()
                .and_then(|potions| potions.0.drink(dropped.item)),
            sockets: (dropped.socketed.len(), tables.sockets(dropped)),
            set: tables
                .set_name(dropped.item)
                .and_then(|id| texts.and_then(|texts| texts.id(id)))
                .map(str::to_owned),
            takers: tables.asks(dropped, &self.rules).takers,
        };
        let skills = self.arts.as_deref().map_or(&[][..], |arts| &arts.skills);
        // Whether what the hero holds and wears marks it for the getter of the special effects
        // (`fight::marks`), and the life leech's factor of the game's difficulty (#1759).
        let marked = self.holding.iter().next().is_some_and(|holding| {
            holding
                .0
                .items
                .iter()
                .flat_map(|item| item.bonuses)
                .any(|bonus| opensacred_rules::fight::marks(bonus.effect & 0xFFFF))
        });
        let leech = self.difficulty.as_deref().map_or(1.0, |d| d.0.leech());
        let hero = self.heroes.iter().next().map(|combat| lines::Hero {
            creature: self.arts.as_deref().map_or(1, |arts| arts.kind),
            level: self.experience.0.level,
            attributes: combat.attributes,
            skills,
            multipliers: combat.multipliers,
            resistance_factors: combat.resistance_factors,
            marked,
            leech,
        });
        let text = |name: &str| texts.and_then(|texts| texts.named(name)).map(str::to_owned);
        let art = |id: u32| self.art_name(texts, id);
        let words = lines::Words {
            text: &text,
            art: &art,
        };
        let mut shown: Vec<Line> = named
            .into_iter()
            .chain(lines::lines(&item, hero.as_ref(), &words, flags))
            .collect();
        // Each socket's item's own lines after them: its record's class, its bonuses that were
        // not merged, its other values and requirements cleared (`0x5C4220`, `0x5C5360`).
        let Some(hero) = hero else {
            return shown;
        };
        for (socket, bonuses) in dropped.socketed.iter().zip(left) {
            let kind = socket.item.item;
            let item = lines::Item {
                item: kind,
                name: "",
                category: tables.category(kind),
                record: crate::drops::Record {
                    word: tables.record(kind).word,
                    ..crate::drops::Record::default()
                },
                price: 0,
                buying: false,
                quality: 0,
                values: opensacred_rules::fight::ItemValues {
                    bonuses,
                    ..opensacred_rules::fight::ItemValues::default()
                },
                level: 0,
                asked: 0,
                drink: None,
                sockets: (0, 0),
                takers: None,
                set: None,
            };
            shown.extend(lines::socket_lines(&item, &hero, &words));
        }
        shown
    }
}

/// White, the lines' default (`0xFFFFFFFF`).
pub(crate) const WHITE: u32 = 0xFFFF_FFFF;

/// The tooltips' container: the original's screen centred along the window's width, over the
/// windows.
#[derive(Component)]
struct Root;

/// The camera, the light and the models of a tooltip's sockets' items.
#[derive(Component, Clone)]
struct Scene;

/// Where the item that a tooltip shows lies: the backpack's grid, a page of a merchant's (#1618),
/// a weapon set's slot of the bar (#1689), a slot of the equipment window (#1704), the smith's
/// window (#1821), the combat master's EXCHANGE page (#1895) or the town stash's window (#3085);
/// or the art slot of the bar
/// (#1694) or the spells page's icon (#1696) whose art it shows; or the equipment window's set
/// icon, whose list of the sets worn it shows (#1670).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    Backpack,
    Merchant(opensacred_rules::trade::stock::Page),
    WeaponSet,
    Worn,
    ArtSlot,
    SpellsPage,
    SetIcon,
    Smith,
    Master,
    Stash,
}

/// What a tooltip shows: an item, as its own class or the smith's view of it tells it, an art, or
/// the sets worn.
enum Shows {
    Item(Dropped),
    Viewed(Dropped),
    Art(u16),
    Sets,
}

/// How a tooltip asks for an item's lines: their flags (`lines::GRID_ASK`, …), and whether the
/// smith's view of an item tells them (`cBsItem3D`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ask {
    flags: u16,
    view: bool,
}

/// The list of the sets worn's top left on the original's screen (`0x6B7F0F`, the style `0x8B`).
const SETS_AT: Vec2 = Vec2::new(512.0, 256.0);

/// An art slot's tooltip's corner from the slot's (`0x6E4560`, the style `0x8B`).
const FROM_ART_SLOT: Vec2 = Vec2::new(-92.0, -92.0);
/// A spells page's art's tooltip's corner from its icon's (`0x6C25A0`, the style `0x8B`).
const FROM_ICON: Vec2 = Vec2::new(70.0, 32.0);

/// A weapon set's slot's item's tooltip's corner from the slot's, as the taskbar shows it
/// (`0x6E4560`): its middle less 64 along, 128 up.
const FROM_SLOT: Vec2 = Vec2::new(32.0 - 64.0, -128.0);

/// A worn item's tooltip's corner from its frame's top right (`0x6B7700`, the style `0xA`).
const FROM_FRAME: f32 = 8.0;

/// The tooltip shown: what it shows (the grid's item by its key), its place on the original's
/// screen before it is kept within it.
#[derive(Component)]
struct Panel {
    source: Source,
    key: u32,
    at: Vec2,
}

/// The merchant's window's page and its stock, whose items show their tooltips too.
type Merchant<'w> = (
    Option<Res<'w, crate::merchant::Merchant>>,
    Res<'w, crate::merchant::Showing>,
    Res<'w, crate::merchant::Wares>,
);

/// The tooltip of the grid's item under the pointer while the items' page shows, or of a
/// merchant's page's item with its price as bought (`0x6DAA70`), made as the pointer comes to an
/// item and taken away as it leaves it (`0x6C1480`); and of a weapon set's slot's item of the
/// bar, the hand by the half the pointer is on, whether the inventory shows or not (`0x6E4560`,
/// #1689); of an item worn in the equipment window (`0x6B7700`, #1704); of the sets worn, over
/// the equipment window's set icon (`0x6B7F0F`, #1670); of an art slot's art (`0x5893B0`, #1694)
/// and of a spells page's art with its next level (`0x6C25A0`, #1696); and of the smith's
/// window's grid's item, buttons' upgrades and sockets' items (`0x6A33A0`, #1821); and of the
/// combat master's EXCHANGE page's runes (`0x6D49A0`, #1895); and of the town stash's window's
/// grid's item as the backpack's (`0x75B390`, #3085).
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn grid(
    mut commands: Commands,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (shown, page): (Option<Res<Shown>>, Res<crate::inventory::Page>),
    (pack, (merchant, showing, wares), (smith, master, choice), (chest, opened)): (
        Res<Pack>,
        Merchant,
        (
            Option<Res<crate::blacksmith::Blacksmith>>,
            Option<Res<crate::master::Master>>,
            Res<crate::master::RuneChoice>,
        ),
        (
            Option<Res<crate::town_stash::Chest>>,
            Option<Res<crate::town_stash::Opened>>,
        ),
    ),
    (sets, slots, art_slots): (
        Option<Res<crate::sets::WeaponSets>>,
        Option<Res<bar::Shown>>,
        Option<Res<crate::art_slots::ArtSlots>>,
    ),
    texts: Option<Res<Texts>>,
    (weighing, sheet): (Weighing, crate::riding::HorseSheet),
    (images, assets): (Res<UiImages>, Res<AssetServer>),
    (mut targets, mut layers): (ResMut<Assets<Image>>, ResMut<Assets<Layer>>),
    (panels, scenes): (Query<(Entity, &Panel)>, Query<Entity, With<Scene>>),
    (roots, frames): (
        Query<Entity, With<Root>>,
        Query<&crate::equipment::SlotFrame>,
    ),
) {
    let shown_page = shown;
    let shown = shown_page.as_ref().is_some_and(|shown| shown.0);
    // Each source's item under the pointer: where it is, its key there, its tooltip's corner.
    let at_item = |origin: Vec2, placed: opensacred_rules::inventory::Placed| {
        origin
            + Vec2::new(
                f32::from(placed.at.0 + placed.size.0),
                f32::from(placed.at.1),
            ) * CELL
            + FROM_ITEM
    };
    let sold = || {
        let (placed, dropped) = crate::merchant::hovered(
            (merchant.as_deref(), &showing, &wares),
            (&pointer, &ui_scale, &windows),
        )?;
        Some((
            Source::Merchant(showing.0),
            placed.key,
            at_item(crate::merchant::GRID, placed),
            Shows::Item(dropped),
        ))
    };
    let smithed = || {
        let at = crate::inventory::screen_point(&pointer, &ui_scale, &windows)?;
        let hovered = crate::blacksmith::hovered(
            smith.as_deref()?,
            weighing.tables.as_deref()?,
            &images,
            at,
        )?;
        let shows = if hovered.view {
            Shows::Viewed(hovered.dropped)
        } else {
            Shows::Item(hovered.dropped)
        };
        Some((Source::Smith, hovered.key, hovered.corner, shows))
    };
    let exchanged = || {
        let at = crate::inventory::screen_point(&pointer, &ui_scale, &windows)?;
        let (key, corner, dropped) = crate::master::hovered(
            master.as_deref()?,
            (
                weighing.tables.as_deref()?,
                weighing.arts.as_deref()?,
                &choice,
            ),
            &images,
            at,
        )?;
        Some((Source::Master, key, corner, Shows::Item(dropped)))
    };
    // The town stash's window's item, as the backpack's (#3085).
    let stashed = || {
        let (placed, dropped, origin) = crate::town_stash::hovered(
            (
                shown_page.as_deref()?,
                opened.as_deref()?,
                chest.as_deref()?,
            ),
            (&pointer, &ui_scale, &windows),
        )?;
        Some((
            Source::Stash,
            placed.key,
            at_item(origin, placed),
            Shows::Item(dropped),
        ))
    };
    let carried = || {
        let at = on_grid(&pointer, &ui_scale, &windows, &page)?;
        let placed = *pack.grid.at(cell_under(at)?)?;
        let dropped = pack
            .items
            .iter()
            .find(|(key, _)| *key == placed.key)?
            .1
            .clone();
        Some((
            Source::Backpack,
            placed.key,
            at_item(GRID, placed),
            Shows::Item(dropped),
        ))
    };
    // A worn item's at its frame's right edge and 8 and its top (`0x6B7700`).
    let worn = || {
        let at = crate::inventory::screen_point(&pointer, &ui_scale, &windows)?;
        let (slot, rect) = crate::equipment::under(frames, at)?;
        let (key, dropped) = pack.worn.get(usize::from(slot))?.clone()?;
        Some((
            Source::Worn,
            key,
            Vec2::new(rect.max.x + FROM_FRAME, rect.min.y),
            Shows::Item(dropped),
        ))
    };
    // The list of the sets worn over the equipment window's set icon (`0x6B7F0F`).
    let sets_worn = || {
        let at = crate::inventory::screen_point(&pointer, &ui_scale, &windows)?;
        let holding = weighing.holding.iter().next()?;
        (crate::set_icon::over(at) && crate::set_icon::shows(holding)).then_some((
            Source::SetIcon,
            0,
            SETS_AT,
            Shows::Sets,
        ))
    };
    let held_by_set = || {
        let at = crate::inventory::screen_point(&pointer, &ui_scale, &windows)?;
        let count = slots.as_deref()?.0;
        let (set, half, corner, dropped) = crate::sets::hovered(sets.as_deref()?, count, at)?;
        let key = u32::try_from(set * 2 + half).ok()?;
        Some((
            Source::WeaponSet,
            key,
            corner + FROM_SLOT,
            Shows::Item(dropped),
        ))
    };
    let art_in_slot = || {
        let at = crate::inventory::screen_point(&pointer, &ui_scale, &windows)?;
        let count = slots.as_deref()?.0;
        let (slot, corner, art) = crate::art_slots::hovered(art_slots.as_deref()?, count, at)?;
        let key = u32::try_from(slot).ok()? << 16 | u32::from(art);
        Some((
            Source::ArtSlot,
            key,
            corner + FROM_ART_SLOT,
            Shows::Art(art),
        ))
    };
    let on_page = || {
        let at = crate::inventory::screen_point(&pointer, &ui_scale, &windows)?;
        let night = weighing
            .forms
            .as_deref()
            .is_some_and(crate::forms::Forms::by_night);
        let (art, corner) = crate::spells_page::hovered(
            (shown_page.as_deref()?, &page),
            weighing.arts.as_deref()?,
            night,
            at,
        )?;
        Some((
            Source::SpellsPage,
            u32::from(art),
            corner + FROM_ICON,
            Shows::Art(art),
        ))
    };
    let under = shown
        .then(|| {
            smithed()
                .or_else(exchanged)
                .or_else(sold)
                .or_else(stashed)
                .or_else(carried)
                .or_else(worn)
                .or_else(sets_worn)
                .or_else(on_page)
        })
        .flatten()
        .or_else(held_by_set)
        .or_else(art_in_slot);
    let current = panels.iter().next();
    if current.map(|(_, panel)| (panel.source, panel.key))
        == under.as_ref().map(|(source, key, ..)| (*source, *key))
    {
        return;
    }
    if let Some((entity, _)) = current {
        commands.entity(entity).despawn();
    }
    for scene in &scenes {
        commands.entity(scene).despawn();
    }
    let Some((source, key, corner, shows)) = under else {
        return;
    };
    let root = roots
        .iter()
        .next()
        .unwrap_or_else(|| commands.spawn(root()).id());
    let (dropped, view) = match shows {
        Shows::Item(dropped) => (dropped, false),
        Shows::Viewed(dropped) => (dropped, true),
        Shows::Art(_) | Shows::Sets => {
            let lines = match shows {
                Shows::Art(art) => {
                    // From the saddle a slot's art that may not be made on horseback, or its
                    // combo whatever it is, tells the horse's description instead (`0x6E4560`
                    // before `0x6E4BC1`, `0x55C9F0`; #3114).
                    let combo = crate::combos::is_combo(art);
                    let horse = (source == Source::ArtSlot)
                        .then(|| sheet.ridden())
                        .flatten()
                        .filter(|&(_, bow)| {
                            combo
                                || weighing
                                    .arts
                                    .as_deref()
                                    .is_some_and(|arts| !arts.on_horseback(art, bow))
                        })
                        .and_then(|(horse, _)| sheet.lines(horse, texts.as_deref()));
                    horse.unwrap_or_else(|| {
                        if combo {
                            weighing.combo_lines(art, texts.as_deref())
                        } else {
                            let next = source == Source::SpellsPage;
                            weighing.art_lines(art, texts.as_deref(), next)
                        }
                    })
                }
                _ => weighing.set_lines(texts.as_deref()),
            };
            if lines.is_empty() {
                return;
            }
            let (panel, _) = spawn(&mut commands, (&images, &assets), corner, (&lines, &[]));
            commands.entity(panel).insert(Panel {
                source,
                key,
                at: corner,
            });
            commands.entity(root).add_child(panel);
            return;
        }
    };
    // The smith's view's name is the text of its type's number, its key unset (`0x44A250`; seen
    // empty for the upgrades, **hypothesis** for the other items in a socket).
    let name = texts
        .as_deref()
        .and_then(|texts| {
            if view {
                texts.id(dropped.item)
            } else {
                item_name(texts, weighing.tables.as_deref(), &dropped, None)
            }
        })
        .unwrap_or_default();
    let buying = matches!(source, Source::Merchant(_));
    // The smith's grid's item that the Dwarf's check refuses shows its level red (`0x15F`).
    let refused = source == Source::Smith
        && key < 0x100
        && smith
            .as_deref()
            .zip(weighing.tables.as_deref())
            .is_some_and(|(smith, tables)| {
                !smith.allows_item(|dropped| tables.item_level(dropped, weighing.rules()))
            });
    let ask = Ask {
        flags: lines::GRID_ASK | if refused { lines::LEVEL_RED } else { 0 },
        view,
    };
    let lines = weighing.lines(&dropped, name, texts.as_deref(), (buying, ask));
    // The sockets' kinds from the first, of a kind other than 0 (`0x5BE9C0`); none of the smith's
    // view, whose tooltip names no item (`0x6A33A0`).
    let kinds: Vec<u8> =
        weighing
            .tables
            .as_deref()
            .filter(|_| !view)
            .map_or_else(Vec::new, |tables| {
                let kinds = tables.own_values(&dropped).sockets;
                let count = tables.sockets(&dropped);
                kinds.into_iter().take(count).collect()
            });
    let (panel, row) = spawn(&mut commands, (&images, &assets), corner, (&lines, &kinds));
    commands.entity(panel).insert(Panel {
        source,
        key,
        at: corner,
    });
    commands.entity(root).add_child(panel);
    // The sockets' items' models at their squares' centres, over the squares.
    if let (Some(row), Some(tables)) = (row, weighing.tables.as_deref()) {
        let scale = windows
            .iter()
            .next()
            .map_or(1.0, |window| window.height() / bar::SCREEN.y);
        backpack::spawn_picture(
            &mut commands,
            (&mut targets, &mut layers),
            scale,
            (row, sockets_size(kinds.len())),
            (MODELS, Scene),
        );
        for (k, socket) in (0_u8..).zip(&dropped.socketed).take(kinds.len()) {
            let kind = socket.item.item;
            let Some((model, texture, pose)) = tables.look(kind) else {
                continue;
            };
            let centre = Vec2::new(f32::from(k) * SOCKETS_APART, 0.0) + Vec2::splat(SOCKET / 2.0);
            let mut entity = commands.spawn((
                Scene,
                backpack::Matte,
                crate::models::scene(&assets, model),
                backpack::posed(Vec3::new(centre.x, -centre.y, 0.0), pose),
                RenderLayers::layer(MODELS),
                DespawnOnExit(AppState::InGame),
            ));
            if let Some(texture) = texture {
                entity.insert(crate::npcs::Retexture::load(&assets, texture));
            }
        }
    }
}

/// The size of the row of `count` sockets' squares.
fn sockets_size(count: usize) -> Vec2 {
    let count = f32::from(u8::try_from(count).unwrap_or(u8::MAX));
    Vec2::new(count * SOCKETS_APART - (SOCKETS_APART - SOCKET), SOCKET)
}

/// The least width of a tooltip's window with `count` sockets (`0x6E7AF0`): 40 a socket and 16.
fn sockets_least(count: usize) -> f32 {
    f32::from(u8::try_from(count).unwrap_or(u8::MAX)) * SOCKETS_APART + SOCKETS_WIDER
}

/// The tooltips' container.
fn root() -> impl Bundle {
    (
        Root,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Px(0.0),
            margin: UiRect::left(Val::Px(-bar::SCREEN.x / 2.0)),
            width: Val::Px(bar::SCREEN.x),
            height: Val::Px(bar::SCREEN.y),
            ..default()
        },
        GlobalZIndex(2),
        Pickable::IGNORE,
        DespawnOnExit(AppState::InGame),
    )
}

/// A tooltip's window of `lines` at `at` of the original's screen: its panel, its lines and its
/// border; and with the sockets of the kinds `sockets` their row of squares (`0x5C0A70`), the
/// window [`SOCKETS_ROOM`] higher and at least 40 a socket and 16 wide ([`sockets_least`],
/// `0x6E7AF0`). The panel, and the row that the sockets' items' models go into.
fn spawn(
    commands: &mut Commands,
    (images, assets): (&UiImages, &AssetServer),
    at: Vec2,
    (lines, sockets): (&[Line], &[u8]),
) -> (Entity, Option<Entity>) {
    let font = assets.load(FONT);
    let row_size = sockets_size(sockets.len());
    let panel = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(at.x),
                top: Val::Px(at.y),
                padding: UiRect::axes(Val::Px(INSET), Val::Px(INSET / 2.0)),
                flex_direction: FlexDirection::Column,
                min_width: if sockets.is_empty() {
                    Val::Auto
                } else {
                    Val::Px(sockets_least(sockets.len()))
                },
                ..default()
            },
            BackgroundColor(PANEL),
            Pickable::IGNORE,
        ))
        .id();
    for line in lines {
        let row = line_row(commands, (images, assets), &font, line, (LINE, FONT_SIZE));
        commands.entity(panel).add_child(row);
    }
    let sockets_row = (!sockets.is_empty()).then(|| {
        // The room below the lines, and the row at the panel's bottom left over it: each socket a
        // square of its kind's colour, and the image 171 tinted by it.
        let room = commands
            .spawn((
                Node {
                    height: Val::Px(SOCKETS_ROOM),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(panel).add_child(room);
        let row_node = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(SOCKETS_IN),
                    bottom: Val::Px(SOCKETS_IN),
                    width: Val::Px(row_size.x),
                    height: Val::Px(row_size.y),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        for (k, &kind) in (0_u8..).zip(sockets) {
            let colour = usize::from(kind)
                .checked_sub(1)
                .and_then(|k| SOCKET_COLOURS.get(k))
                .copied()
                .unwrap_or(0x00FF_FFFF);
            let at = Vec2::new(f32::from(k) * SOCKETS_APART, 0.0);
            let (image, mut node) = bar::piece(images, assets, SOCKET_IMAGE, at, Vec2::ZERO);
            node.width = Val::Px(SOCKET);
            node.height = Val::Px(SOCKET);
            let square = commands
                .spawn((
                    bar::placed(at, Vec2::splat(SOCKET)),
                    BackgroundColor(argb((SQUARE_ALPHA << 24) | colour)),
                    Pickable::IGNORE,
                ))
                .id();
            let over = commands
                .spawn((
                    ImageNode {
                        color: argb((IMAGE_ALPHA << 24) | colour),
                        ..image
                    },
                    node,
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(row_node).add_children(&[square, over]);
        }
        commands.entity(panel).add_child(row_node);
        row_node
    });
    add_border(commands, (images, assets), panel);
    (panel, sockets_row)
}

/// A row of `line`'s texts and images, `height` high, its texts in `font` of `size`: an image as
/// wide as it is and as high as the line at most; a run of spaces draws as one across its texts,
/// as the control's tooltips' ([`spawn_tip_in`]), the row keeping the width of the line as
/// written (#1909: the bonus lines of 809 and 810, whose format writes two spaces where the
/// original shows one gap).
pub(crate) fn line_row(
    commands: &mut Commands,
    (images, assets): (&UiImages, &AssetServer),
    font: &Handle<Font>,
    line: &Line,
    (height, size): (f32, f32),
) -> Entity {
    let (pieces, left_out) = one_space_pieces(line);
    let row = commands
        .spawn((
            Node {
                height: Val::Px(height),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                padding: UiRect::right(Val::Px(
                    SPACE * f32::from(u16::try_from(left_out).unwrap_or(u16::MAX)),
                )),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for piece in &pieces {
        let child = match piece {
            Piece::Text(text, colour) => commands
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
                .id(),
            Piece::Image(index, colour) => {
                let (image, mut node) = bar::piece(images, assets, *index, Vec2::ZERO, Vec2::ZERO);
                node.position_type = PositionType::Relative;
                commands
                    .spawn((
                        ImageNode {
                            color: argb(*colour),
                            ..image
                        },
                        node,
                        Pickable::IGNORE,
                    ))
                    .id()
            }
        };
        commands.entity(row).add_child(child);
    }
    row
}

/// Puts the tooltip's border about `panel` (`0x727B30`), as the purchase window's too.
pub(crate) fn add_border(
    commands: &mut Commands,
    (images, assets): (&UiImages, &AssetServer),
    panel: Entity,
) {
    for (index, place, turned) in border() {
        let Some((file, rect, _)) = images.turned_part(index) else {
            continue;
        };
        let piece = commands
            .spawn((
                ImageNode {
                    rect: Some(rect),
                    flip_x: turned[0],
                    flip_y: turned[1],
                    image_mode: NodeImageMode::Stretch,
                    ..ImageNode::new(crate::hud::image(assets, file.to_owned()))
                },
                place,
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(panel).add_child(piece);
    }
}

/// The border's pieces: each image, its node about the panel, and whether it is turned about
/// across and along (`0x727B30`).
fn border() -> [(u32, Node, [bool; 2]); 8] {
    let node = |left: Option<f32>, right: Option<f32>, top: Option<f32>, bottom: Option<f32>| {
        let px = |v: Option<f32>| v.map_or(Val::Auto, Val::Px);
        Node {
            position_type: PositionType::Absolute,
            left: px(left),
            right: px(right),
            top: px(top),
            bottom: px(bottom),
            ..default()
        }
    };
    let sized = |mut node: Node, width: Option<f32>, height: Option<f32>| {
        if let Some(width) = width {
            node.width = Val::Px(width);
        }
        if let Some(height) = height {
            node.height = Val::Px(height);
        }
        node
    };
    [
        // The top and the bottom from 4 to the right edge, 6 high.
        (
            EDGE_ALONG,
            sized(
                node(Some(4.0), Some(0.0), Some(-4.0), None),
                None,
                Some(6.0),
            ),
            [false, false],
        ),
        (
            EDGE_ALONG,
            sized(
                node(Some(4.0), Some(0.0), None, Some(-3.0)),
                None,
                Some(6.0),
            ),
            [false, false],
        ),
        // The left and the right down the whole height, 6 wide.
        (
            EDGE_DOWN,
            sized(
                node(Some(-4.0), None, Some(0.0), Some(0.0)),
                Some(6.0),
                None,
            ),
            [false, false],
        ),
        (
            EDGE_DOWN,
            sized(
                node(None, Some(-6.0), Some(0.0), Some(0.0)),
                Some(6.0),
                None,
            ),
            [false, false],
        ),
        // The corners, 38 × 18: the top right as stored, the others turned about.
        (
            CORNER,
            sized(
                node(None, Some(-14.0), Some(-11.0), None),
                Some(38.0),
                Some(18.0),
            ),
            [false, false],
        ),
        (
            CORNER,
            sized(
                node(Some(-13.0), None, Some(-11.0), None),
                Some(38.0),
                Some(18.0),
            ),
            [true, false],
        ),
        (
            CORNER,
            sized(
                node(None, Some(-14.0), None, Some(-10.0)),
                Some(38.0),
                Some(18.0),
            ),
            [false, true],
        ),
        (
            CORNER,
            sized(
                node(Some(-13.0), None, None, Some(-10.0)),
                Some(38.0),
                Some(18.0),
            ),
            [true, true],
        ),
    ]
}

/// Each tooltip kept 16 pixels within the original's screen by its size as laid out
/// (`0x6E7AF0`, the style's bit 8).
fn keep_within(mut panels: Query<(&Panel, &ComputedNode, &mut Node)>) {
    for (panel, computed, mut node) in &mut panels {
        let size = computed.size() * computed.inverse_scale_factor();
        let at = kept(panel.at, size);
        if node.left != Val::Px(at.x) {
            node.left = Val::Px(at.x);
        }
        if node.top != Val::Px(at.y) {
            node.top = Val::Px(at.y);
        }
    }
}

/// The place `at` of a window of `size` kept 16 pixels within the original's screen: no nearer
/// its left and top, and moved back from its right and bottom.
fn kept(at: Vec2, size: Vec2) -> Vec2 {
    let mut at = at.max(Vec2::splat(MARGIN));
    if at.x + size.x + MARGIN > bar::SCREEN.x {
        at.x = bar::SCREEN.x - MARGIN - size.x;
    }
    if at.y + size.y + MARGIN > bar::SCREEN.y {
        at.y = bar::SCREEN.y - MARGIN - size.y;
    }
    at
}

/// A control's tooltip of the style `0x209` (the combos page's symbols, the master's controls):
/// its window, and its centre on the original's screen.
#[derive(Component)]
struct Tip(Vec2);

/// A control's tooltip of the style `0x20B` (the horse's button's own text, `0x6D7AB4`): the
/// top right corner of its window on the original's screen, kept 16 pixels within it (#2301).
#[derive(Component)]
struct TipRight(Vec2);

/// [`spawn_tip_in`] of the style `0x20B`: the text's panel with its top right corner at `corner`.
pub(crate) fn spawn_tip_right_in(
    commands: &mut Commands,
    assets: &AssetServer,
    (text, corner): (&str, Vec2),
    frame: Frame,
) -> Entity {
    let panel = spawn_tip_in(commands, assets, (text, corner), frame);
    commands
        .entity(panel)
        .remove::<Tip>()
        .insert(TipRight(corner));
    panel
}

/// A control's tooltip of the style `0xB` (the inventory's sort button's, `0x6C63C0`): the top
/// left corner of its window on the original's screen, kept 16 pixels within it (#2772).
#[derive(Component)]
struct TipLeft(Vec2);

/// A tooltip beside the cursor (a horse's description, `0x611E70`, #2936): the middle of its
/// window's left side, kept 16 pixels within the screen.
#[derive(Component)]
struct TipBeside(Vec2);

/// [`spawn_lines_tip_in`] beside the cursor: the panel's left side's middle at `point`.
pub(crate) fn spawn_lines_tip_beside(
    commands: &mut Commands,
    (images, assets): (&UiImages, &AssetServer),
    (lines, point): (&[Line], Vec2),
) -> Entity {
    let panel = spawn_lines_tip_in(commands, (images, assets), (lines, point), Frame::Screen);
    commands
        .entity(panel)
        .remove::<Tip>()
        .insert(TipBeside(point));
    panel
}

/// [`spawn_tip_in`] of the style `0xB`: the text's panel with its top left corner at `corner`;
/// the style's border is the caller's to add ([`add_border`]).
pub(crate) fn spawn_tip_left_in(
    commands: &mut Commands,
    assets: &AssetServer,
    (text, corner): (&str, Vec2),
    frame: Frame,
) -> Entity {
    let panel = spawn_tip_in(commands, assets, (text, corner), frame);
    commands
        .entity(panel)
        .remove::<Tip>()
        .insert(TipLeft(corner));
    panel
}

/// A control's tooltip's container.
#[derive(Component)]
pub(crate) struct TipRoot;

/// The rest before a control's tooltip shows (`0x7327B0`, `0x9E52AC`).
pub(crate) const TIP_AFTER: f32 = 1.0 / 3.0;

/// The control that the pointer rests on, the time it came onto it and whether its tooltip
/// shows.
#[derive(Default)]
pub(crate) struct Rest(Option<(u32, f32, bool)>);

impl Rest {
    /// The pointer over the control `over` at `now`: whether the tooltip that shows goes (the
    /// control left or another's), and the control whose tooltip is due, once, after
    /// [`TIP_AFTER`].
    pub(crate) fn step(&mut self, over: Option<u32>, now: f32) -> (bool, Option<u32>) {
        let gone = match (over, self.0) {
            (Some(control), Some((was, ..))) if control == was => false,
            (Some(control), _) => {
                self.0 = Some((control, now, false));
                true
            }
            (None, rest) => {
                self.0 = None;
                rest.is_some()
            }
        };
        let due = match self.0 {
            Some((control, since, false)) if now - since >= TIP_AFTER => {
                self.0 = Some((control, since, true));
                Some(control)
            }
            _ => None,
        };
        (gone, due)
    }
}

/// Where a control's tooltip stands: on the original's screen centred along the window, as the
/// bar and the windows lie, or as the portraits' column lies, at the window's right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Frame {
    Screen,
    Column,
    /// The original's screen over the world map (#2933).
    OverMap,
}

/// A control's tooltip of `text` on the original's screen centred on `centre` (the style `0x209`,
/// whose point is its centre), a panel of the items' tooltip's look without its border, kept 16
/// pixels within the screen by [`centre_tips`].
pub(crate) fn spawn_tip(commands: &mut Commands, assets: &AssetServer, text: &str, centre: Vec2) {
    spawn_tip_in(commands, assets, (text, centre), Frame::Screen);
}

/// [`spawn_tip`] in the frame `frame`, the text's colours' tags ([`coloured`]) followed: its
/// panel, to which a style without the bit `0x200` adds the border ([`add_border`]).
pub(crate) fn spawn_tip_in(
    commands: &mut Commands,
    assets: &AssetServer,
    (text, centre): (&str, Vec2),
    frame: Frame,
) -> Entity {
    let font = TextFont {
        font: assets.load(FONT).into(),
        font_size: FontSize::Px(FONT_SIZE),
        ..default()
    };
    // A run of spaces draws as one, as the original's padded numbers show ("0/ 300" of
    // `%6d/%6d`), while the panel keeps the width of the text as written, each space left out
    // widening it by the original's space (**hypothesis** and **estimate** by the frames of the
    // health's and the experience's tooltips).
    let (drawn, left_out) = one_space(text);
    let widened = INSET + SPACE * f32::from(u16::try_from(left_out).unwrap_or(u16::MAX));
    let panel = commands
        .spawn((
            Tip(centre),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(centre.x),
                top: Val::Px(centre.y),
                padding: UiRect {
                    left: Val::Px(INSET),
                    right: Val::Px(widened),
                    top: Val::Px(INSET / 2.0),
                    bottom: Val::Px(INSET / 2.0),
                },
                ..default()
            },
            BackgroundColor(PANEL),
            // Shown once laid out and placed (`centre_tips`).
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .with_children(|panel| {
            panel
                .spawn((
                    Text::default(),
                    font.clone(),
                    TextLayout {
                        linebreak: LineBreak::NoWrap,
                        ..default()
                    },
                    TextColor(argb(WHITE)),
                    Pickable::IGNORE,
                ))
                .with_children(|line| {
                    for (words, colour) in coloured(&drawn) {
                        line.spawn((TextSpan::new(words), font.clone(), TextColor(argb(colour))));
                    }
                });
        })
        .id();
    let root = tip_root(commands, frame);
    commands.entity(root).add_child(panel);
    panel
}

/// The root of a control's tooltip in `frame`: the original's screen, or the column's along the
/// window's right edge.
fn tip_root(commands: &mut Commands, frame: Frame) -> Entity {
    match frame {
        Frame::Screen => commands
            .spawn((TipRoot, crate::backpack::screen(), GlobalZIndex(2)))
            .id(),
        Frame::OverMap => commands
            .spawn((TipRoot, crate::backpack::screen(), GlobalZIndex(4)))
            .id(),
        Frame::Column => commands
            .spawn((
                TipRoot,
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Px(bar::SCREEN.x),
                    height: Val::Px(bar::SCREEN.y),
                    ..default()
                },
                Pickable::IGNORE,
                DespawnOnExit(AppState::InGame),
                GlobalZIndex(2),
            ))
            .id(),
    }
}

/// [`spawn_tip_in`] of lines with images (`\g`, [`line_row`]), the horse's description (#2301):
/// a panel of the control's tooltips' look centred on `centre` in `frame`.
pub(crate) fn spawn_lines_tip_in(
    commands: &mut Commands,
    (images, assets): (&UiImages, &AssetServer),
    (lines, centre): (&[Line], Vec2),
    frame: Frame,
) -> Entity {
    let font = assets.load(FONT);
    let panel = commands
        .spawn((
            Tip(centre),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(centre.x),
                top: Val::Px(centre.y),
                padding: UiRect::axes(Val::Px(INSET), Val::Px(INSET / 2.0)),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(PANEL),
            // Shown once laid out and placed (`centre_tips`).
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .id();
    for line in lines {
        let row = line_row(commands, (images, assets), &font, line, (LINE, FONT_SIZE));
        commands.entity(panel).add_child(row);
    }
    let root = tip_root(commands, frame);
    commands.entity(root).add_child(panel);
    panel
}

/// The width that the original's tooltip measures a space at (**estimate**).
const SPACE: f32 = 6.5;

/// The pieces of `line` with each run of spaces as one, across its texts, an image ending a run,
/// and how many spaces it left out.
fn one_space_pieces(line: &Line) -> (Vec<Piece>, usize) {
    let mut left_out = 0;
    let mut after_space = false;
    let pieces = line
        .0
        .iter()
        .map(|piece| match piece {
            Piece::Text(text, colour) => {
                let mut drawn = String::with_capacity(text.len());
                for c in text.chars() {
                    if c == ' ' && after_space {
                        left_out += 1;
                    } else {
                        drawn.push(c);
                        after_space = c == ' ';
                    }
                }
                Piece::Text(drawn, *colour)
            }
            Piece::Image(..) => {
                after_space = false;
                piece.clone()
            }
        })
        .collect();
    (pieces, left_out)
}

/// `text` with each run of spaces as one, and how many spaces it left out.
fn one_space(text: &str) -> (String, usize) {
    let mut drawn = String::with_capacity(text.len());
    let mut left_out = 0;
    for c in text.chars() {
        if c == ' ' && drawn.ends_with(' ') {
            left_out += 1;
        } else {
            drawn.push(c);
        }
    }
    (drawn, left_out)
}

/// A text of `global.res` as its colours' tags paint it: `<colorw=AARRGGBB>` the word after it,
/// `<color=…>` and `<colorl=…>` the rest of its line, white else; `<n>` a line's break, the other
/// tags left out.
pub(crate) fn coloured(text: &str) -> Vec<(String, u32)> {
    let mut runs: Vec<(String, u32)> = Vec::new();
    let mut push = |words: &str, colour: u32| {
        if words.is_empty() {
            return;
        }
        match runs.last_mut() {
            Some((last, was)) if *was == colour => last.push_str(words),
            _ => runs.push((words.to_owned(), colour)),
        }
    };
    let (mut word, mut line) = (None, None);
    let mut rest = text;
    while !rest.is_empty() {
        let open = rest.find('<').unwrap_or(rest.len());
        let mut words = &rest[..open];
        if let Some(colour) = word.take() {
            let end = words.find(char::is_whitespace).unwrap_or(words.len());
            push(&words[..end], colour);
            words = &words[end..];
        }
        push(words, line.unwrap_or(WHITE));
        let Some(close) = rest[open..].find('>') else {
            break;
        };
        let tag = &rest[open + 1..open + close];
        rest = &rest[open + close + 1..];
        let colour = |prefix: &str| {
            tag.strip_prefix(prefix)
                .and_then(|hex| u32::from_str_radix(hex, 16).ok())
        };
        if tag == "n" {
            push("\n", WHITE);
            line = None;
        } else if let Some(colour) = colour("colorw=") {
            word = Some(colour);
        } else if let Some(colour) = colour("colorl=").or_else(|| colour("color=")) {
            line = Some(colour);
        }
    }
    runs
}

/// Each control's tooltip centred on its place by its size as laid out, kept 16 pixels within
/// the screen, and shown from the frame it is laid out in.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn centre_tips(
    mut tips: Query<(
        Option<&Tip>,
        Option<&TipRight>,
        Option<&TipLeft>,
        Option<&TipBeside>,
        &ComputedNode,
        &mut Node,
        &mut Visibility,
    )>,
) {
    for (tip, right, left, beside, computed, mut node, mut visibility) in &mut tips {
        // The layout's size before its rounding to the window's pixels, which does not change
        // with the panel's place: the rounded one did, by a pixel, and the panel placed by it
        // moved back and forth a pixel every frame (#3993).
        let size = computed.unrounded_size * computed.inverse_scale_factor();
        if size == Vec2::ZERO {
            // Not laid out yet, its first frame: kept hidden rather than shown at its point and
            // moved the frame after (#3993).
            continue;
        }
        let corner = match (tip, right, left, beside) {
            (Some(tip), ..) => tip_corner(tip.0, size),
            (None, Some(right), ..) => kept_corner(right.0 - Vec2::new(size.x, 0.0), size),
            (None, None, Some(left), _) => kept_corner(left.0, size),
            (None, None, None, Some(beside)) => {
                kept_corner(beside.0 - Vec2::new(0.0, size.y / 2.0), size)
            }
            (None, None, None, None) => continue,
        };
        if node.left != Val::Px(corner.x) {
            node.left = Val::Px(corner.x);
        }
        if node.top != Val::Px(corner.y) {
            node.top = Val::Px(corner.y);
        }
        visibility.set_if_neq(Visibility::Inherited);
    }
}

/// The top left of a tooltip of `size` centred on `centre`, kept 16 pixels within the screen.
fn tip_corner(centre: Vec2, size: Vec2) -> Vec2 {
    kept_corner(centre - size / 2.0, size)
}

/// The top left `corner` of a tooltip of `size`, kept 16 pixels within the screen.
fn kept_corner(corner: Vec2, size: Vec2) -> Vec2 {
    corner
        .min(bar::SCREEN - Vec2::splat(MARGIN) - size)
        .max(Vec2::splat(MARGIN))
}

/// The items' and the arts' tooltip, and the controls' tooltips' places.
pub struct TooltipPlugin;

impl Plugin for TooltipPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (grid, keep_within, centre_tips)
                .chain()
                // The menus' controls' tooltips too: the choice's erase button's (#2556).
                .run_if(|state: Option<Res<State<AppState>>>| {
                    state.is_some_and(|state| {
                        matches!(state.get(), AppState::InGame | AppState::Menu)
                    })
                }),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tooltip shows from the frame it is laid out in, centred by its size before the layout's
    /// rounding: hidden at its point in its first frame, it no longer jumps to its place (#3993).
    #[test]
    fn a_tooltip_shows_once_laid_out_and_centred() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let tip = world
            .spawn((
                Tip(Vec2::new(500.0, 300.0)),
                Node::default(),
                ComputedNode::DEFAULT,
                Visibility::Hidden,
            ))
            .id();
        world
            .run_system_once(centre_tips)
            .expect("the tooltips' system runs");
        assert_eq!(world.get::<Visibility>(tip), Some(&Visibility::Hidden));
        world.entity_mut(tip).insert(ComputedNode {
            unrounded_size: Vec2::new(100.0, 40.0),
            size: Vec2::new(101.0, 40.0),
            inverse_scale_factor: 1.0,
            ..ComputedNode::DEFAULT
        });
        world
            .run_system_once(centre_tips)
            .expect("the tooltips' system runs");
        assert_eq!(world.get::<Visibility>(tip), Some(&Visibility::Inherited));
        let node = world.get::<Node>(tip).expect("the tip's node");
        assert_eq!((node.left, node.top), (Val::Px(450.0), Val::Px(280.0)));
    }

    #[test]
    fn a_tooltip_with_sockets_is_40_a_socket_and_16_wide_at_least() {
        assert_eq!(sockets_least(1), 56.0);
        assert_eq!(sockets_least(3), 136.0);
        // Wider than its row of squares and their inset at each side.
        assert!(sockets_least(2) > sockets_size(2).x + 2.0 * SOCKETS_IN);
    }

    #[test]
    fn a_controls_tooltip_is_centred_and_kept_on_the_screen() {
        let line = Vec2::new(200.0, 24.0);
        assert_eq!(
            tip_corner(Vec2::new(400.0, 300.0), line),
            Vec2::new(300.0, 288.0)
        );
        // The combos page's first symbol's, as wide as the original's line, moved to the margin.
        assert_eq!(
            tip_corner(Vec2::new(80.0, 300.0), Vec2::new(340.0, 24.0)),
            Vec2::new(16.0, 288.0)
        );
        // The portrait's health over the top's margin, the experience's off the right.
        assert_eq!(
            tip_corner(Vec2::new(868.0, 16.0), line),
            Vec2::new(768.0, 16.0)
        );
        assert_eq!(
            tip_corner(Vec2::new(916.0, 122.0), line).x,
            1024.0 - 16.0 - 200.0
        );
    }

    #[test]
    fn a_texts_tags_colour_a_word_or_the_rest_of_its_line() {
        const YELLOW: u32 = 0xFFFF_FF80;
        assert_eq!(
            coloured("<colorw=FFFFFF80>Inventory [I]"),
            [("Inventory".to_owned(), YELLOW), (" [I]".to_owned(), WHITE)]
        );
        assert_eq!(
            coloured("<colorw=FFFFFF80>Collect <colorw=FFFFFF80>all [A]"),
            [
                ("Collect".to_owned(), YELLOW),
                (" ".to_owned(), WHITE),
                ("all".to_owned(), YELLOW),
                (" [A]".to_owned(), WHITE),
            ]
        );
        assert_eq!(
            coloured("<color=FFFFFF80> Day<n>Night <unknown>x"),
            [(" Day".to_owned(), YELLOW), ("\nNight x".to_owned(), WHITE)]
        );
        assert_eq!(coloured("plain"), [("plain".to_owned(), WHITE)]);
        assert_eq!(
            one_space("Experience:      0/   300"),
            ("Experience: 0/ 300".to_owned(), 7)
        );
    }

    #[test]
    fn an_items_line_draws_a_run_of_spaces_as_one_across_its_texts() {
        // The bonus of 809 without an attribute, `+%d%% %s%s %s %s` of two empty strings (#1909).
        let line = Line(vec![
            Piece::Text("+12%  to Attack ".into(), WHITE),
            Piece::Text(" more".into(), RED_TEST),
            Piece::Image(205, WHITE),
            Piece::Text(" x".into(), WHITE),
        ]);
        let (pieces, left_out) = one_space_pieces(&line);
        assert_eq!(
            pieces,
            [
                Piece::Text("+12% to Attack ".into(), WHITE),
                Piece::Text("more".into(), RED_TEST),
                Piece::Image(205, WHITE),
                Piece::Text(" x".into(), WHITE),
            ]
        );
        assert_eq!(left_out, 2);
    }

    const RED_TEST: u32 = 0xFFFF_0000;

    #[test]
    fn a_tooltip_shows_once_after_its_rest() {
        let mut rest = Rest::default();
        assert_eq!(rest.step(Some(1), 0.0), (true, None));
        assert_eq!(rest.step(Some(1), 0.2), (false, None));
        assert_eq!(rest.step(Some(1), 0.4), (false, Some(1)));
        assert_eq!(rest.step(Some(1), 0.9), (false, None));
        // Another control's starts its own rest, the one shown going.
        assert_eq!(rest.step(Some(2), 1.0), (true, None));
        assert_eq!(rest.step(None, 1.1), (true, None));
        assert_eq!(rest.step(None, 1.2), (false, None));
    }

    #[test]
    fn a_tooltip_keeps_16_pixels_within_the_screen() {
        let size = Vec2::new(280.0, 84.0);
        assert_eq!(kept(Vec2::new(48.0, 408.0), size), Vec2::new(48.0, 408.0));
        assert_eq!(kept(Vec2::new(4.0, 2.0), size), Vec2::new(16.0, 16.0));
        assert_eq!(
            kept(Vec2::new(900.0, 700.0), size),
            Vec2::new(1024.0 - 16.0 - 280.0, 768.0 - 16.0 - 84.0)
        );
    }

    #[test]
    fn a_colour_is_its_word_as_the_frame_holds_it() {
        assert_eq!(
            argb(0xFFAF_AFAF),
            Color::linear_rgba(175.0 / 255.0, 175.0 / 255.0, 175.0 / 255.0, 1.0)
        );
    }
}
