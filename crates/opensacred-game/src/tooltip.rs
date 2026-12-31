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
use bevy::text::LineHeight;
use opensacred_rules::drops::Dropped;

use crate::arts::HeroArts;
use crate::backpack::{self, CELL, GRID, cell_under, on_grid};
use crate::bar::{self, UiImages};
use crate::choice::Layer;
use crate::cursors::item_name;
use crate::drops::Tables;
use crate::fight::{Combat, Experience, Rules};
use crate::fixed_step::LoadTracked as _;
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
/// Font 7 (AntiquaSSK 8, `tmHeight` 13, `0x64DD1C`–`0x64DD38`) used by style bit `0x8000`
/// (`0x75B390`) when the bonuses list (`0x8009`, `0x6D7B80`) or set list (`0x808B`, `0x6B7F0F`)
/// exceeds [`SHRINK_OVER`] characters.
const SMALL_LINE: f32 = 13.0;
const SMALL_FONT_SIZE: f32 = 13.0;
const SHRINK_OVER: usize = 700;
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
/// quality's (`values.quality` for a made item, `record.word` bits 16–19 otherwise).
pub(crate) fn name_colour(tables: &Tables, dropped: &Dropped) -> u32 {
    let record = tables.record_of(dropped);
    let quality = dropped.values.map_or_else(
        || u8::try_from((record.word >> 16) & 0xF).unwrap_or(0),
        |values| values.quality,
    );
    lines::name_colour_of(
        tables.set_name(dropped.item).is_some(),
        tables.category(dropped.item),
        record.word,
        quality,
    )
}

/// The colour of an object of type `item` without a dropped instance (`0x5C13C0`), derived from
/// its `weapons.ron` / `items.ron` / `item_sets.ron` record ([`lines::name_colour_of`]).
pub(crate) fn type_colour(tables: &Tables, item: u32) -> u32 {
    let record = tables.record(item);
    let quality = u8::try_from((record.word >> 16) & 0xF).unwrap_or(0);
    lines::name_colour_of(
        tables.set_name(item).is_some(),
        tables.category(item),
        record.word,
        quality,
    )
}

/// A colour of an ARGB word, in the frame's sRGB values (`hud`).
pub(crate) fn argb(colour: u32) -> Color {
    let [a, r, g, b] = colour.to_be_bytes().map(|c| f32::from(c) / 255.0);
    Color::linear_rgba(r, g, b, a)
}

/// The strike and hurled damages of the hero's weapons for 1013 and 1054 (`art::Thrown`), shared
/// by the art's tooltip and the statistics window (`0x56ACD0`).
pub(crate) fn thrown(
    holding: Option<&crate::fight::Holding>,
    combat: &crate::fight::Combat,
    tables: Option<&Tables>,
    sets: Option<&crate::sets::WeaponSets>,
) -> art::Thrown {
    art::Thrown {
        strike: holding
            .is_some_and(|holding| holding.0.weapon)
            .then_some(combat.damage),
        hurled: tables.zip(sets).and_then(|(tables, sets)| {
            let item = sets.hurled()?;
            Some(
                tables
                    .own_values(item)
                    .hurled_damage(combat.attributes, None),
            )
        }),
    }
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
    effects: Query<'w, 's, &'static crate::effects::Effects, With<Body>>,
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
        // Sets 33–38 (`Special::Festive`) apply pre-815/817 attributes (`base + spent + lower sets`,
        // `0x57AE80` before `0x57B09B`); tell the applied values here (#1737).
        let attributes = match self.bases.iter().next() {
            Some(base) => {
                let mut a =
                    opensacred_rules::fight::grown_attributes(base, self.experience.0.level);
                a[0] = (a[0] + holding.0.sets.festive_attributes[0]).max(0.0);
                a[1] = (a[1] + holding.0.sets.festive_attributes[1]).max(0.0);
                a
            }
            None => combat.attributes,
        };
        let creature = self.arts.as_deref().map_or(1, |arts| arts.kind);
        let skills = self.arts.as_deref().map_or(&[][..], |arts| &arts.skills);
        let (uses_spell_regen, uses_spell_damage) =
            self.arts.as_deref().map_or((true, true), |arts| {
                (
                    opensacred_rules::arts::uses_spell_regeneration(arts.kind, &arts.tables),
                    opensacred_rules::arts::uses_spell_damage(arts.kind, &arts.tables),
                )
            });
        let wearer = set::Wearer {
            creature,
            level: self.experience.0.level,
            attributes,
            skills,
            rules: &self.rules.0,
            night: creature == opensacred_rules::arts::VAMPIRESS_BY_NIGHT,
            uses_spell_regen,
            uses_spell_damage,
        };
        let difficulty = self.difficulty.as_deref().map(|d| d.0).unwrap_or_default();
        set::lines(
            (&holding.0.sets.worn, holding.0.sets.dominance),
            difficulty,
            &|set| tables.set_pieces(set),
            &|set| {
                tables
                    .set_name_of(set)
                    .and_then(|id| texts.and_then(|texts| texts.id(id)))
                    .map(str::to_owned)
            },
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
        let effects = self.effects.iter().next();
        let ranged = self
            .holding
            .iter()
            .next()
            .is_some_and(|holding| holding.0.ranged && !holding.0.gun);
        let label = |name: &str| texts.named(name).unwrap_or_default();
        crate::combos::step_lines(combo, arts, effects, ranged, texts)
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

    /// The panel key and mapped art of a taskbar art slot (`art` mapped for the hero's form via
    /// [`opensacred_rules::arts::right_button`]; docs/re/arts.md, "The parameters and the
    /// callers"): the Vampiress's day/night counterpart and the Daemon's form pair.
    fn art_in_slot(&self, slot: usize, art: u16) -> Option<(u32, u16)> {
        let art = self.arts.as_deref().map_or(art, |arts| {
            let effects = self.effects.iter().next();
            opensacred_rules::arts::right_button(art, arts.kind, |key| {
                effects.is_some_and(|effects| effects.holds_any(&[key]))
            })
        });
        let key = u32::try_from(slot).ok()? << 16 | u32::from(art);
        Some((key, art))
    }

    /// The tooltip's lines of the art `art` of the texts `texts` (`0x5893B0`, #1694), and with
    /// `next` a held art's next level (the spells page's, #1696).
    fn art_lines(&self, art: u16, texts: Option<&Texts>, next: bool) -> Vec<Line> {
        let (Some(arts), Some(combat)) = (self.arts.as_deref(), self.heroes.iter().next()) else {
            return Vec::new();
        };
        // The day of the original's renderer (`0x41BA60`: strictly between 05:20 and 20:20).
        let day = self
            .clock
            .as_deref()
            .is_none_or(crate::daynight::Clock::is_day);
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
                .is_some_and(|holding| holding.0.ranged && !holding.0.gun),
            gun: self
                .holding
                .iter()
                .next()
                .is_some_and(|holding| holding.0.gun),
            day,
            rules: &self.rules,
            halved: self
                .clips
                .as_deref()
                .is_some_and(|clips| clips.arts.iter().any(|art| art.halved)),
            thrown: thrown(
                self.holding.iter().next(),
                combat,
                self.tables.as_deref(),
                self.sets.as_deref(),
            ),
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
        let quality = dropped.values.map_or_else(
            || u8::try_from((record.word >> 16) & 0xF).unwrap_or(0),
            |values| values.quality,
        );
        let creature = self.arts.as_deref().map_or(1, |arts| arts.kind);
        let socket_marks_undead = left
            .iter()
            .any(|bonuses| opensacred_rules::fight::bonuses_mark_undead(bonuses, creature));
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
            set_number: tables.set_of(dropped.item),
            takers: tables.asks(dropped, &self.rules).takers,
            socket_marks_undead,
        };
        let skills = self.arts.as_deref().map_or(&[][..], |arts| &arts.skills);
        // Whether what the hero holds and wears, or any bonus across the hovered host item and its
        // unmerged sockets, marks the hero for the special effects' getter (`fight::is_marked`,
        // `0x57A5AC`), and the life leech's factor of the game's difficulty (#1759).
        let bonuses_mark = |bonuses: &[opensacred_rules::fight::Bonus]| {
            bonuses.iter().any(|bonus| {
                bonus.holds(creature) && opensacred_rules::fight::marks(bonus.effect & 0xFFFF)
            })
        };
        let marked =
            self.holding.iter().next().is_some_and(|holding| {
                opensacred_rules::fight::is_marked(&holding.0.items, creature)
            }) || bonuses_mark(&item.values.bonuses)
                || left.iter().any(|bonuses| bonuses_mark(bonuses));
        let leech = self.difficulty.as_deref().map_or(1.0, |d| d.0.leech());
        let base = self.bases.iter().next();
        let learnable_skills = base.map(|base| &base.learnable[..]);
        let art_tables = self.arts.as_deref().map(|arts| arts.tables.as_ref());
        let hero = self.heroes.iter().next().map(|combat| {
            let grown_attributes = base.map_or(combat.attributes, |base| {
                opensacred_rules::fight::grown_attributes(base, self.experience.0.level)
            });
            lines::Hero {
                creature,
                level: self.experience.0.level,
                attributes: combat.attributes,
                grown_attributes,
                skills,
                learnable_skills,
                arts: art_tables,
                rules: Some(&self.rules.0),
                multipliers: combat.multipliers,
                resistance_factors: combat.resistance_factors,
                marked,
                leech,
                trade_caps: tables.rules().trade_caps(),
            }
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
            let socket_record = tables.record_of(&socket.item);
            let item = lines::Item {
                item: kind,
                name: "",
                category: tables.category(kind),
                record: crate::drops::Record {
                    word: socket_record.word,
                    kind: socket_record.kind,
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
                takers: tables.asks(&socket.item, &self.rules).takers,
                set: None,
                set_number: None,
                socket_marks_undead: false,
            };
            shown.extend(lines::socket_lines(&item, &hero, &words));
        }
        shown
    }
}

/// Builds the tooltip lines for `dropped` using the active runtime [`Weighing`] (the `tooltip`
/// command, #7215).
pub(crate) fn item_lines_for_world(
    world: &mut World,
    dropped: &Dropped,
    buying: bool,
) -> Result<Vec<Line>, String> {
    let mut state = bevy::ecs::system::SystemState::<(Option<Res<Texts>>, Weighing)>::new(world);
    let (texts, weighing) = state.get(world).map_err(|e| e.to_string())?;
    let name = texts
        .as_deref()
        .and_then(|texts| item_name(texts, weighing.tables.as_deref(), dropped, None))
        .unwrap_or_default();
    let ask = Ask {
        flags: lines::GRID_ASK,
        view: false,
    };
    Ok(weighing.lines(dropped, name, texts.as_deref(), (buying, ask)))
}

/// Builds the tooltip lines for combat art or combo `art` using the active runtime [`Weighing`]
/// (the `tooltip art` command, #7215).
pub(crate) fn art_lines_for_world(
    world: &mut World,
    art: u16,
    next: bool,
) -> Result<Vec<Line>, String> {
    let mut state = bevy::ecs::system::SystemState::<(Option<Res<Texts>>, Weighing)>::new(world);
    let (texts, weighing) = state.get(world).map_err(|e| e.to_string())?;
    if crate::combos::is_combo(art) {
        Ok(weighing.combo_lines(art, texts.as_deref()))
    } else {
        Ok(weighing.art_lines(art, texts.as_deref(), next))
    }
}

/// Builds the worn item-sets tooltip lines using the active runtime [`Weighing`] (the `tooltip
/// sets` command, #7215).
pub(crate) fn set_lines_for_world(world: &mut World) -> Result<Vec<Line>, String> {
    let mut state = bevy::ecs::system::SystemState::<(Option<Res<Texts>>, Weighing)>::new(world);
    let (texts, weighing) = state.get(world).map_err(|e| e.to_string())?;
    Ok(weighing.set_lines(texts.as_deref()))
}

/// White, the lines' default (`0xFFFFFFFF`).
pub(crate) const WHITE: u32 = 0xFFFF_FFFF;

/// The tooltips' container: the original's screen centred along the window's width, over the
/// windows.
#[derive(Component)]
struct Root;

/// The models of a tooltip's sockets' items (despawned on hover change; the camera stays).
#[derive(Component, Clone)]
struct Scene;

/// Persistent camera and render target for tooltip socket item models.
#[derive(Resource)]
struct SocketPicture {
    /// Offscreen render target resized when the hovered item's socket count changes.
    target: Handle<Image>,
    /// Material referencing [`Self::target`].
    layer: Handle<Layer>,
    /// Persistent `Camera3d` rendering `MODELS`, auto-idled by `item_pictures::DrawnOnChange`.
    camera: Entity,
    /// Last logical socket row size configured on [`Self::camera`].
    size: Vec2,
}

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
/// screen before it is kept within it, and its live content container refreshed when dynamic
/// lines change while hovered (`0x6E8876`).
#[derive(Component)]
struct Panel {
    source: Source,
    key: u32,
    at: Vec2,
    /// Child column holding the tooltip's line rows, cleared in place when lines change.
    lines_box: Entity,
    /// Lines currently drawn in [`Self::lines_box`].
    lines: Vec<Line>,
    /// Socket kinds currently drawn below [`Self::lines_box`]; a change rebuilds the panel.
    kinds: Vec<u8>,
    /// Socketed item types currently drawn in [`Scene`]; a change rebuilds the panel.
    socketed: Vec<u32>,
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
/// Base-type name for a smith-view tooltip (`0x5C95C0` -> `0x44A250` -> `0x428830`, `0x672C90`;
/// docs/re/blacksmith.md, "The window (`cUI_Blacksmith`)"): reads `items.pak +0x20`
/// (`Tables::name_key`): `0` is blank (all 36 upgrades), bit 31 set looks up raw hash
/// `key & 0x7FFF_FFFF`, and bit 31 clear hashes the decimal string.
fn smith_view_name<'a>(texts: &'a Texts, tables: Option<&Tables>, item: u32) -> Option<&'a str> {
    let key = tables.map_or(item, |tables| tables.name_key(item));
    if key == 0 {
        return None;
    }
    if key & 0x8000_0000 != 0 {
        texts.id(key & 0x7FFF_FFFF)
    } else {
        texts.named(&key.to_string())
    }
}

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
    mut socket_picture: Option<ResMut<SocketPicture>>,
    mut socket_cameras: Query<(
        &mut crate::item_pictures::WindowPixels,
        &mut Projection,
        &mut Transform,
    )>,
    (mut panels, scenes): (Query<(Entity, &mut Panel)>, Query<Entity, With<Scene>>),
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
        let (key, art) = weighing.art_in_slot(slot, art)?;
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
    let current = panels.iter_mut().next();
    let Some((source, key, corner, shows)) = under else {
        if let Some((entity, _)) = current {
            commands.entity(entity).despawn();
        }
        for scene in &scenes {
            commands.entity(scene).despawn();
        }
        return;
    };
    let same_target = current
        .as_ref()
        .is_some_and(|(_, panel)| (panel.source, panel.key) == (source, key));
    let (dropped, view) = match shows {
        Shows::Item(dropped) => (dropped, false),
        Shows::Viewed(dropped) => (dropped, true),
        Shows::Art(_) | Shows::Sets => {
            let shrink = matches!(shows, Shows::Sets);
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
                if let Some((entity, _)) = current {
                    commands.entity(entity).despawn();
                }
                for scene in &scenes {
                    commands.entity(scene).despawn();
                }
                return;
            }
            if let Some((entity, mut panel)) = current {
                if same_target {
                    if panel.lines != lines {
                        commands.entity(panel.lines_box).despawn_children();
                        add_line_rows(
                            &mut commands,
                            (&images, &assets),
                            panel.lines_box,
                            &lines,
                            shrink,
                        );
                        panel.lines = lines;
                        panel.at = corner;
                    }
                    return;
                }
                commands.entity(entity).despawn();
            }
            for scene in &scenes {
                commands.entity(scene).despawn();
            }
            let root = roots
                .iter()
                .next()
                .unwrap_or_else(|| commands.spawn(root()).id());
            let (panel, lines_box, _) = spawn(
                &mut commands,
                (&images, &assets),
                corner,
                (&lines, &[]),
                shrink,
            );
            commands.entity(panel).insert(Panel {
                source,
                key,
                at: corner,
                lines_box,
                lines,
                kinds: Vec::new(),
                socketed: Vec::new(),
            });
            commands.entity(root).add_child(panel);
            return;
        }
    };
    // The smith's view's name comes from `items.pak +0x20` (`0x44A250` -> `0x428830`, `0x672C90`):
    // blank for upgrades (`key == 0`), base-type name for filled sockets.
    let name = texts
        .as_deref()
        .and_then(|texts| {
            if view {
                smith_view_name(texts, weighing.tables.as_deref(), dropped.item)
            } else {
                item_name(texts, weighing.tables.as_deref(), &dropped, None)
            }
        })
        .unwrap_or_default();
    let buying = matches!(source, Source::Merchant(_));
    // Any grid host item or waiting socket item (`!view`) that exceeds the Dwarf's smithing level
    // cap shows its level red (`0x15F`), matching `Blacksmith::waits` (docs/decisions/interface.md,
    // "Blacksmith waiting item level marked red").
    let refused = source == Source::Smith
        && !view
        && smith
            .as_deref()
            .zip(weighing.tables.as_deref())
            .is_some_and(|(smith, tables)| {
                !smith.allows_level(tables.item_level(&dropped, weighing.rules()))
            });
    let ask = Ask {
        flags: lines::GRID_ASK | if refused { lines::LEVEL_RED } else { 0 },
        view,
    };
    let lines = weighing.lines(&dropped, name, texts.as_deref(), (buying, ask));
    // The sockets' kinds from the first, of a kind other than 0 (`0x5BE9C0`); none for any
    // blacksmith upgrade button or socket slot (filled or waiting, `0x6A33A0`, `0x6A3C26`),
    // whose tooltip passes item id 0 to `0x75B390`.
    let suppress_sockets = view || (source == Source::Smith && key >= 0x100);
    let kinds: Vec<u8> = weighing
        .tables
        .as_deref()
        .filter(|_| !suppress_sockets)
        .map_or_else(Vec::new, |tables| {
            let kinds = tables.own_values(&dropped).sockets;
            let count = tables.sockets(&dropped);
            kinds.into_iter().take(count).collect()
        });
    let socketed: Vec<u32> = dropped
        .socketed
        .iter()
        .take(kinds.len())
        .map(|socket| socket.item.item)
        .collect();
    if let Some((entity, mut panel)) = current {
        if same_target && panel.kinds == kinds && panel.socketed == socketed {
            if panel.lines != lines {
                commands.entity(panel.lines_box).despawn_children();
                add_line_rows(
                    &mut commands,
                    (&images, &assets),
                    panel.lines_box,
                    &lines,
                    false,
                );
                panel.lines = lines;
                panel.at = corner;
            }
            return;
        }
        commands.entity(entity).despawn();
    }
    for scene in &scenes {
        commands.entity(scene).despawn();
    }
    let root = roots
        .iter()
        .next()
        .unwrap_or_else(|| commands.spawn(root()).id());
    let (panel, lines_box, row) = spawn(
        &mut commands,
        (&images, &assets),
        corner,
        (&lines, &kinds),
        false,
    );
    commands.entity(panel).insert(Panel {
        source,
        key,
        at: corner,
        lines_box,
        lines,
        kinds: kinds.clone(),
        socketed,
    });
    commands.entity(root).add_child(panel);
    // The sockets' items' models at their squares' centres, over the squares.
    if let (Some(row), Some(tables)) = (row, weighing.tables.as_deref())
        && !dropped.socketed.is_empty()
    {
        let size = sockets_size(kinds.len());
        let scale = windows
            .iter()
            .next()
            .map_or(1.0, |window| window.height() / bar::SCREEN.y);
        let layer = match socket_picture.as_deref_mut().and_then(|pic| {
            socket_cameras
                .get_mut(pic.camera)
                .ok()
                .map(|cam| (pic, cam))
        }) {
            Some((pic, (mut window_pixels, mut projection, mut place))) => {
                if pic.size != size {
                    pic.size = size;
                    *window_pixels = crate::item_pictures::WindowPixels::Part(size);
                    crate::item_pictures::resize(
                        &pic.target,
                        crate::item_pictures::pixels(size, scale),
                        (&mut targets, &mut layers),
                    );
                    (*projection, *place) = crate::item_pictures::view(size);
                }
                pic.layer.clone()
            }
            None => {
                let target = targets.add(crate::item_pictures::target(
                    crate::item_pictures::pixels(size, scale),
                ));
                let layer = layers.add(Layer {
                    figures: target.clone(),
                });
                let camera = commands
                    .spawn(crate::item_pictures::camera(
                        target.clone(),
                        (crate::item_pictures::WindowPixels::Part(size), size),
                        (-2, MODELS),
                    ))
                    .id();
                if let Some(ref mut pic) = socket_picture {
                    pic.target = target;
                    pic.layer = layer.clone();
                    pic.camera = camera;
                    pic.size = size;
                } else {
                    commands.insert_resource(SocketPicture {
                        target,
                        layer: layer.clone(),
                        camera,
                        size,
                    });
                }
                layer
            }
        };
        let picture = commands
            .spawn((
                bar::placed(Vec2::ZERO, size),
                bevy::ui_render::prelude::MaterialNode(layer),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(row).add_child(picture);
        for (k, socket) in (0_u8..).zip(&dropped.socketed).take(kinds.len()) {
            let kind = socket.item.item;
            let Some((model, texture, pose)) = tables.look(kind) else {
                continue;
            };
            let centre = Vec2::new(f32::from(k) * SOCKETS_APART, 0.0) + Vec2::splat(SOCKET / 2.0);
            let mut entity = commands.spawn((
                Scene,
                backpack::Matte,
                crate::model_effects::ItemType(kind),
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

/// Line height and font size for a tooltip: font 7 (`SMALL_LINE`, `SMALL_FONT_SIZE`,
/// `0x64DD1C`–`0x64DD38`) when style bit `0x8000` is enabled (`shrink`) and character count
/// exceeds [`SHRINK_OVER`] (`0x75B390`, `0x6D7B80`, `0x6B7F0F`), else font 1 (`LINE`, `FONT_SIZE`).
fn tooltip_metrics(chars: usize, shrink: bool) -> (f32, f32) {
    if shrink && chars > SHRINK_OVER {
        (SMALL_LINE, SMALL_FONT_SIZE)
    } else {
        (LINE, FONT_SIZE)
    }
}

/// Rendered character count of `lines`, including one line break between consecutive lines, for
/// style bit `0x8000`'s [`SHRINK_OVER`] threshold (`0x6B7F0F`; docs/decisions/interface.md,
/// "Tooltip shrink threshold counts rendered characters").
fn lines_chars(lines: &[Line]) -> usize {
    let text: usize = lines
        .iter()
        .flat_map(|line| &line.0)
        .map(|piece| match piece {
            Piece::Text(text, _) => text.chars().count(),
            Piece::Image(..) => 0,
        })
        .sum();
    text + lines.len().saturating_sub(1)
}

/// Rendered character count of `runs` (from [`coloured`]), for style bit `0x8000`'s
/// [`SHRINK_OVER`] threshold (`0x6D7B80`; docs/decisions/interface.md, "Tooltip shrink threshold
/// counts rendered characters").
fn runs_chars(runs: &[(String, u32)]) -> usize {
    runs.iter().map(|(words, _)| words.chars().count()).sum()
}

/// Spawns `lines` as [`line_row`] children inside `container`, shrinking to font 7 when `shrink`
/// is set and the rendered text exceeds [`SHRINK_OVER`] characters (`0x75B390`, `0x6B7F0F`).
fn add_line_rows(
    commands: &mut Commands,
    (images, assets): (&UiImages, &AssetServer),
    container: Entity,
    lines: &[Line],
    shrink: bool,
) {
    let font = assets.load_tracked(FONT);
    let metrics = tooltip_metrics(lines_chars(lines), shrink);
    for line in lines {
        let row = line_row(commands, (images, assets), &font, line, metrics);
        commands.entity(container).add_child(row);
    }
}

/// A tooltip's window of `lines` at `at` of the original's screen: its panel, its lines' column,
/// and its border; with `shrink` set (style bit `0x8000`, `0x75B390`), text longer than
/// [`SHRINK_OVER`] characters switches to font 7 (`SMALL_LINE`, `SMALL_FONT_SIZE`); and with the
/// sockets of the kinds `sockets` their row of squares (`0x5C0A70`), the window [`SOCKETS_ROOM`]
/// higher and at least 40 a socket and 16 wide ([`sockets_least`], `0x6E7AF0`). Returns the panel,
/// its replaceable lines container, and the row that the sockets' items' models go into.
fn spawn(
    commands: &mut Commands,
    (images, assets): (&UiImages, &AssetServer),
    at: Vec2,
    (lines, sockets): (&[Line], &[u8]),
    shrink: bool,
) -> (Entity, Entity, Option<Entity>) {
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
    let lines_box = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    add_line_rows(commands, (images, assets), lines_box, lines, shrink);
    commands.entity(panel).add_child(lines_box);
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
    (panel, lines_box, sockets_row)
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
                    font_space(size) * f32::from(u16::try_from(left_out).unwrap_or(u16::MAX)),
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
            [false, true],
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
pub(crate) struct Tip(Vec2);

#[cfg(test)]
impl Tip {
    /// Its anchor centre on the original's screen, for unit tests.
    pub(crate) fn centre(&self) -> Vec2 {
        self.0
    }
}

/// A control's tooltip anchored by its top right corner on the original's screen (the horse's
/// button's own text, `0x6D7AB4`), kept 16 pixels within it (#2301).
#[derive(Component)]
struct TipRight(Vec2);

/// [`spawn_live_tip_in`] with its top right corner at `corner`.
pub(crate) fn spawn_live_tip_right_in(
    commands: &mut Commands,
    assets: &AssetServer,
    (text, corner): (&str, Vec2),
    frame: Frame,
) -> LiveTip {
    let tip = spawn_live_tip_in(commands, assets, (text, corner), frame, false);
    commands
        .entity(tip.panel)
        .remove::<Tip>()
        .insert(TipRight(corner));
    tip
}

/// A control's tooltip of the styles `0xB` (the inventory's sort button's, `0x6C63C0`) and `0x20B`
/// (the quest book's main tabs, `0x6AED40`; the horse description, `0x611E70`, `0x75B390`): the
/// top left corner of its window on the original's screen, kept 16 pixels within it (#2772).
#[derive(Component)]
struct TipLeft(Vec2);

/// [`spawn_lines_tip_in`] of the style `0x20B`: the panel with its top left corner at `corner`,
/// kept 16 pixels within the original's screen (`0x75B390`).
pub(crate) fn spawn_lines_tip_left(
    commands: &mut Commands,
    (images, assets): (&UiImages, &AssetServer),
    (lines, corner): (&[Line], Vec2),
) -> Entity {
    let panel = spawn_lines_tip_in(commands, (images, assets), (lines, corner), Frame::Screen);
    commands
        .entity(panel)
        .remove::<Tip>()
        .insert(TipLeft(corner));
    panel
}

/// [`spawn_tip_in`] of the styles `0xB` and `0x20B`: the text's panel with its top left corner at
/// `corner`; a style without bit `0x200` adds the border ([`add_border`]).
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

    /// The control whose tooltip is showing, once [`TIP_AFTER`] has passed and until the pointer
    /// leaves it (`0x7327B0`, `0x6E8876`).
    pub(crate) fn showing(&self) -> Option<u32> {
        match self.0 {
            Some((control, _, true)) => Some(control),
            _ => None,
        }
    }
}

/// A control's tooltip spawned with a replaceable body node so callers can refresh live text or
/// lines in place while hovered (`0x6E8876`, `0x6D7B80`) without hiding or moving the panel.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LiveTip {
    /// Container [`TipRoot`] despawned when hover leaves.
    pub(crate) root: Entity,
    /// Panel holding [`Tip`] (or [`TipRight`]), padding and optional border.
    pub(crate) panel: Entity,
    /// Child container holding text or line rows, cleared on refresh.
    body: Entity,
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
    spawn_live_tip_in(commands, assets, (text, centre), frame, false).panel
}

/// Spawns a styled text node for `text` inside `body` and returns the panel's right padding
/// widened by collapsed consecutive spaces.
fn add_tip_text(
    commands: &mut Commands,
    assets: &AssetServer,
    body: Entity,
    text: &str,
    shrink: bool,
) -> f32 {
    // A run of spaces draws as one, as the original's padded numbers show ("0/ 300" of
    // `%6d/%6d`), while the panel keeps the width of the text as written, each space left out
    // widening it by the font's space width (`tmHeight >> 2`, `0x64DEF5`–`0x64DF05`).
    let (drawn, left_out) = one_space(text);
    let runs = coloured(&drawn);
    let (line_height, size) = tooltip_metrics(runs_chars(&runs), shrink);
    let font = TextFont {
        font: assets.load_tracked(FONT).into(),
        font_size: FontSize::Px(size),
        ..default()
    };
    let text_node = commands
        .spawn((
            Text::default(),
            font.clone(),
            LineHeight::Px(line_height),
            TextLayout {
                linebreak: LineBreak::NoWrap,
                ..default()
            },
            TextColor(argb(WHITE)),
            Pickable::IGNORE,
        ))
        .with_children(|line| {
            for (words, colour) in runs {
                line.spawn((TextSpan::new(words), font.clone(), TextColor(argb(colour))));
            }
        })
        .id();
    commands.entity(body).add_child(text_node);
    INSET + font_space(size) * f32::from(u16::try_from(left_out).unwrap_or(u16::MAX))
}

/// [`spawn_tip_in`] returning a [`LiveTip`] that can be refreshed in place via
/// [`update_live_tip_text`]; when `shrink` is set (style bit `0x8000`, `0x6D7B80`), text longer
/// than [`SHRINK_OVER`] characters switches to font 7 (`SMALL_LINE`, `SMALL_FONT_SIZE`).
pub(crate) fn spawn_live_tip_in(
    commands: &mut Commands,
    assets: &AssetServer,
    (text, centre): (&str, Vec2),
    frame: Frame,
    shrink: bool,
) -> LiveTip {
    let body = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let widened = add_tip_text(commands, assets, body, text, shrink);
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
        .id();
    commands.entity(panel).add_child(body);
    let root = tip_root(commands, frame);
    commands.entity(root).add_child(panel);
    LiveTip { root, panel, body }
}

/// Replaces the text inside an already-shown [`LiveTip`] without hiding or moving its panel
/// (`0x6E8876`, `0x6D7B80`), updating the panel's right padding and font size.
pub(crate) fn update_live_tip_text(
    commands: &mut Commands,
    assets: &AssetServer,
    tip: &LiveTip,
    panel_node: &mut Node,
    text: &str,
    shrink: bool,
) {
    commands.entity(tip.body).despawn_children();
    let widened = add_tip_text(commands, assets, tip.body, text, shrink);
    panel_node.padding.right = Val::Px(widened);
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
    spawn_live_lines_tip_in(commands, (images, assets), (lines, centre), frame).panel
}

/// [`spawn_lines_tip_in`] returning a [`LiveTip`] whose rows can be refreshed in place via
/// [`update_live_lines_tip`] while hovered (`0x6E8876`, `0x6D7B80`).
pub(crate) fn spawn_live_lines_tip_in(
    commands: &mut Commands,
    (images, assets): (&UiImages, &AssetServer),
    (lines, centre): (&[Line], Vec2),
    frame: Frame,
) -> LiveTip {
    let body = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    add_line_rows(commands, (images, assets), body, lines, false);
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
    commands.entity(panel).add_child(body);
    let root = tip_root(commands, frame);
    commands.entity(root).add_child(panel);
    LiveTip { root, panel, body }
}

/// Replaces the line rows inside an already-shown [`LiveTip`] without hiding or moving its panel
/// (`0x6E8876`, `0x6D7B80`).
pub(crate) fn update_live_lines_tip(
    commands: &mut Commands,
    (images, assets): (&UiImages, &AssetServer),
    tip: &LiveTip,
    lines: &[Line],
) {
    commands.entity(tip.body).despawn_children();
    add_line_rows(commands, (images, assets), tip.body, lines, false);
}

/// Space width (`tmHeight >> 2`, `0x64DEF5`–`0x64DF05`, `0x651810`): 5 px for font 1
/// (`tmHeight` 20), 6 for font 3 (25), 7 for font 6 (28), and 3 for font 7 (13).
fn font_space(size: f32) -> f32 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "font pixel height is a small positive integer (13..=28)"
    )]
    let height = size.round().max(0.0) as u32;
    f32::from(u16::try_from(height >> 2).unwrap_or(u16::MAX))
}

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

/// A text of `global.res` as its colours' tags paint it (`0x673AD0`, `0x64E9C0`): `<color=…>`
/// sets the persistent base colour across line breaks until another `<color=…>`, `<colorl=…>`
/// overrides until `<n>` and restores the base colour, `<colorw=AARRGGBB>` overrides the next
/// word and restores the active colour, white initially; `<n>` is a line break and other tags are
/// left out.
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
    let (mut base, mut line, mut word) = (WHITE, None::<u32>, None::<u32>);
    let mut rest = text;
    while !rest.is_empty() {
        let open = rest.find('<').unwrap_or(rest.len());
        let mut words = &rest[..open];
        if let Some(colour) = word.take() {
            let end = words.find(char::is_whitespace).unwrap_or(words.len());
            push(&words[..end], colour);
            words = &words[end..];
        }
        push(words, line.unwrap_or(base));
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
            line = None;
            push("\n", base);
        } else if let Some(colour) = colour("colorw=") {
            word = Some(colour);
        } else if let Some(colour) = colour("colorl=") {
            line = Some(colour);
        } else if let Some(colour) = colour("color=") {
            base = colour;
            line = None;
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
        &ComputedNode,
        &mut Node,
        &mut Visibility,
    )>,
) {
    for (tip, right, left, computed, mut node, mut visibility) in &mut tips {
        // The layout's size before its rounding to the window's pixels, which does not change
        // with the panel's place: the rounded one did, by a pixel, and the panel placed by it
        // moved back and forth a pixel every frame (#3993).
        let size = computed.unrounded_size * computed.inverse_scale_factor();
        if size == Vec2::ZERO {
            // Not laid out yet, its first frame: kept hidden rather than shown at its point and
            // moved the frame after (#3993).
            continue;
        }
        let corner = match (tip, right, left) {
            (Some(tip), ..) => tip_corner(tip.0, size),
            (None, Some(right), ..) => kept_corner(right.0 - Vec2::new(size.x, 0.0), size),
            (None, None, Some(left)) => kept_corner(left.0, size),
            (None, None, None) => continue,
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

#[cfg(test)]
pub(crate) fn run_centre_tips(world: &mut World) {
    world
        .run_system_cached(centre_tips)
        .expect("centre_tips runs");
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
        )
        .add_systems(OnExit(AppState::InGame), |mut commands: Commands| {
            commands.remove_resource::<SocketPicture>();
        });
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
    fn a_texts_tags_colour_a_word_a_line_or_persist_across_line_breaks() {
        const YELLOW: u32 = 0xFFFF_FF80;
        const GREEN: u32 = 0xFF00_FF00;
        const RED: u32 = 0xFFFF_0000;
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
            [(" Day\nNight x".to_owned(), YELLOW)]
        );
        assert_eq!(
            coloured("<colorl=FFFFFF80> Day<n>Night <unknown>x"),
            [(" Day".to_owned(), YELLOW), ("\nNight x".to_owned(), WHITE)]
        );
        assert_eq!(
            coloured("<color=FFFFFF80>a<n>b <colorw=FF00FF00>c d<n><colorl=FFFF0000>e<n>f"),
            [
                ("a\nb ".to_owned(), YELLOW),
                ("c".to_owned(), GREEN),
                (" d\n".to_owned(), YELLOW),
                ("e".to_owned(), RED),
                ("\nf".to_owned(), YELLOW),
            ]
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
        assert_eq!(rest.showing(), None);
        assert_eq!(rest.step(Some(1), 0.0), (true, None));
        assert_eq!(rest.showing(), None);
        assert_eq!(rest.step(Some(1), 0.2), (false, None));
        assert_eq!(rest.showing(), None);
        assert_eq!(rest.step(Some(1), 0.4), (false, Some(1)));
        assert_eq!(rest.showing(), Some(1));
        assert_eq!(rest.step(Some(1), 0.9), (false, None));
        assert_eq!(rest.showing(), Some(1));
        // Another control's starts its own rest, the one shown going.
        assert_eq!(rest.step(Some(2), 1.0), (true, None));
        assert_eq!(rest.showing(), None);
        assert_eq!(rest.step(None, 1.1), (true, None));
        assert_eq!(rest.showing(), None);
        assert_eq!(rest.step(None, 1.2), (false, None));
    }

    #[test]
    fn style_bit_8000_switches_to_font_7_strictly_above_700_chars() {
        assert_eq!(tooltip_metrics(700, true), (LINE, FONT_SIZE));
        assert_eq!(tooltip_metrics(701, true), (SMALL_LINE, SMALL_FONT_SIZE));
        assert_eq!(tooltip_metrics(701, false), (LINE, FONT_SIZE));
        // `lines_chars` counts characters across lines plus line breaks between them.
        let at_limit = vec![
            Line::of("a".repeat(350), WHITE),
            Line::of("b".repeat(349), WHITE),
        ];
        assert_eq!(lines_chars(&at_limit), 700);
        assert_eq!(
            tooltip_metrics(lines_chars(&at_limit), true),
            (LINE, FONT_SIZE)
        );
        let over_limit = vec![
            Line::of("a".repeat(350), WHITE),
            Line::of("b".repeat(350), WHITE),
        ];
        assert_eq!(lines_chars(&over_limit), 701);
        assert_eq!(
            tooltip_metrics(lines_chars(&over_limit), true),
            (SMALL_LINE, SMALL_FONT_SIZE)
        );
        // `runs_chars` counts rendered characters without markup tags, counting `<n>` as 1.
        let tagged = format!(
            "<colorl=FF449BEA>{}<n><colorl=FFD8AB30>{}",
            "a".repeat(350),
            "b".repeat(350)
        );
        assert_eq!(runs_chars(&coloured(&tagged)), 701);
        assert_eq!(
            tooltip_metrics(runs_chars(&coloured(&tagged)), true),
            (SMALL_LINE, SMALL_FONT_SIZE)
        );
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

    #[test]
    fn a_combos_slot_tells_its_steps_then_its_time_over_its_speed_all_white() {
        // docs/re/arts.md, "A combo's description", the mode 3.
        use bevy::ecs::system::RunSystemOnce;
        use opensacred_data::text::message;
        let weapon_art = opensacred_data::tables::WeaponArt {
            id: 1059,
            name: 1590,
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
            classes: 1,
            flags: 0,
        };
        let mut world = World::new();
        world.init_resource::<Rules>();
        world.init_resource::<Experience>();
        world.insert_resource(HeroArts {
            tables: std::sync::Arc::new(opensacred_data::tables::Arts {
                spells: Vec::new(),
                weapon_arts: vec![weapon_art],
            }),
            ..default()
        });
        world.insert_resource(Texts::of(&format!(
            "id-1590 = Art\n{} = Time\n{} = s\n",
            message("1107"),
            message("1146")
        )));
        let mut combos = crate::combos::HeroCombos::default();
        combos.0[0].steps[0] = Some((1059, 2));
        combos.0[0].time = 30.0;
        combos.0[0].speed = 2.0;
        // The third empty, its time 1.0 at the speed 1.0; the fourth's speed 0, its time alone.
        combos.0[3].time = 7.0;
        combos.0[3].speed = 0.0;
        let ids = combos.0.map(|combo| combo.id);
        world.insert_resource(combos);
        let mut lines = |art: u16| {
            world
                .run_system_once(move |weighing: Weighing, texts: Res<Texts>| {
                    weighing.combo_lines(art, Some(&texts))
                })
                .unwrap()
        };
        let white = |texts: &[&str]| -> Vec<Line> {
            texts.iter().map(|text| Line::of(*text, WHITE)).collect()
        };
        assert_eq!(lines(ids[0]), white(&["Art: 2", "Time: 15.0s"]));
        assert_eq!(lines(ids[2]), white(&["Time: 1.0s"]));
        assert_eq!(lines(ids[3]), white(&["Time: 7.0s"]));
        // None for an art that is no combo.
        assert_eq!(lines(1059), []);
    }

    #[test]
    fn a_taskbar_art_slots_tooltip_maps_to_the_heros_form_and_changes_its_key() {
        // docs/re/arts.md, "The parameters and the callers" (`Weighing::art_in_slot`).
        use bevy::ecs::system::RunSystemOnce;
        use opensacred_rules::fight::{Effect, effects::KEPT};
        let weapon_art = |id: u16, name: u32| opensacred_data::tables::WeaponArt {
            id,
            name,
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
            classes: 1,
            flags: 0,
        };
        let mut world = World::new();
        world.init_resource::<Rules>();
        world.init_resource::<Experience>();
        world.insert_resource(Texts::of(
            "id-9001 = Art1091\nid-9002 = Art1094\nid-9003 = Art1073\nid-9004 = Art1038\n",
        ));
        let tables = std::sync::Arc::new(opensacred_data::tables::Arts {
            spells: Vec::new(),
            weapon_arts: vec![
                weapon_art(1091, 9001),
                weapon_art(1094, 9002),
                weapon_art(1073, 9003),
                weapon_art(1038, 9004),
            ],
        });
        let hero = world
            .spawn((
                Body::standing(),
                Combat(opensacred_rules::fight::Combat {
                    attack: 0.0,
                    defence: 0.0,
                    damage: [[0.0; 2]; 4],
                    resistance: [0.0; 4],
                    damping: [0; 4],
                    speed: 100.0,
                    pace: 130.0,
                    multipliers: [1.0; 4],
                    resistance_factors: [1.0; 4],
                    spells: [1.0; 4],
                    cast: 100.0,
                    attributes: [0.0; 6],
                    attribute_blue: 0,
                    attack_factor: 1.0,
                    defence_factor: 1.0,
                    attack_base: 0.0,
                    defence_base: 0.0,
                }),
                crate::effects::Effects::default(),
            ))
            .id();
        world.insert_resource(HeroArts {
            kind: 9,
            tables: tables.clone(),
            ..default()
        });
        let probe = |world: &mut World, slot: usize, art: u16| -> (u32, u16, String) {
            world
                .run_system_once(move |weighing: Weighing, texts: Res<Texts>| {
                    let (key, mapped) = weighing
                        .art_in_slot(slot, art)
                        .expect("slot maps to a panel key");
                    let lines = weighing.art_lines(mapped, Some(&texts), false);
                    let first = match lines.first().and_then(|line| line.0.first()) {
                        Some(Piece::Text(text, _)) => text.clone(),
                        other => panic!("expected first text piece, got {other:?}"),
                    };
                    (key, mapped, first)
                })
                .unwrap()
        };
        // Daemon without 1094's effect: slot 1091 shows 1094's lines and key.
        let (key_off, mapped_off, title_off) = probe(&mut world, 0, 1091);
        assert_eq!(
            (key_off, mapped_off, title_off.as_str()),
            (1094, 1094, "Art1094")
        );
        // Once the Daemon holds an effect keyed by 1094, the same slot maps to 1091 and its key changes.
        world
            .entity_mut(hero)
            .get_mut::<crate::effects::Effects>()
            .unwrap()
            .add(
                Effect {
                    id: KEPT,
                    whole: 0,
                    value: 0.0,
                    art: 1094,
                    level: 0,
                },
                30.0,
            );
        let (key_on, mapped_on, title_on) = probe(&mut world, 0, 1091);
        assert_eq!(
            (key_on, mapped_on, title_on.as_str()),
            (1091, 1091, "Art1091")
        );
        assert_ne!(key_off, key_on);
        // Vampiress by day vs by night: slot 1073 maps to 1073 by day and 1038 by night, changing its key.
        world.resource_mut::<HeroArts>().kind = 6;
        let (day_key, day_mapped, day_title) = probe(&mut world, 2, 1073);
        assert_eq!(
            (day_key, day_mapped, day_title.as_str()),
            ((2 << 16) | 1073, 1073, "Art1073")
        );
        world.resource_mut::<HeroArts>().kind = opensacred_rules::arts::VAMPIRESS_BY_NIGHT;
        let (night_key, night_mapped, night_title) = probe(&mut world, 2, 1073);
        assert_eq!(
            (night_key, night_mapped, night_title.as_str()),
            ((2 << 16) | 1038, 1038, "Art1038")
        );
        assert_ne!(day_key, night_key);
    }

    #[test]
    fn art_tooltip_treats_minute_320_as_not_day_like_clock_is_day() {
        // docs/re/daynight.md (`0x41BA60`, #5885): day is strictly `320 < t < 1220`, so 05:20
        // (minute 320) uses the night wolf multiplier, while 05:21 (minute 321) uses the day one.
        use crate::daynight::Clock;
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<Experience>();
        world.init_resource::<Rules>();
        world.insert_resource(Texts::of("id-1070 = Level\nid-9026 = Wolf\n"));
        let wolf = opensacred_data::tables::WeaponArt {
            id: 1026,
            name: 9026,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            value_3c: 0,
            regeneration: [10.0, 0.5],
            distance: 0,
            launch: 1,
            factor: [1.0, 0.0],
            value_58: [0.0, 0.0],
            value_60: [0, 0],
            value_68: [0, 0],
            classes: 1,
            flags: 0,
        };
        let tables = std::sync::Arc::new(opensacred_data::tables::Arts {
            spells: Vec::new(),
            weapon_arts: vec![wolf],
        });
        let arts = opensacred_rules::arts::Arts {
            entries: vec![opensacred_rules::arts::Entry {
                table: opensacred_rules::arts::Table::WeaponArts,
                art: 1026,
                level: 10,
                bonus: 0,
                flags: 0,
                time: 10.0,
                factor: 1.0,
                remaining: 0.0,
            }],
        };
        world.insert_resource(HeroArts {
            kind: 6,
            arts,
            tables,
            ..default()
        });
        world.spawn((
            Body::standing(),
            Combat(opensacred_rules::fight::Combat {
                attack: 0.0,
                defence: 0.0,
                damage: [[0.0; 2]; 4],
                resistance: [0.0; 4],
                damping: [0; 4],
                speed: 100.0,
                pace: 130.0,
                multipliers: [1.0; 4],
                resistance_factors: [1.0; 4],
                spells: [1.0; 4],
                cast: 100.0,
                attributes: [0.0; 6],
                attribute_blue: 0,
                attack_factor: 1.0,
                defence_factor: 1.0,
                attack_base: 0.0,
                defence_base: 0.0,
            }),
            crate::effects::Effects::default(),
        ));
        let lines_at = |world: &mut World, clock: Clock| -> Vec<String> {
            world.insert_resource(clock);
            world
                .run_system_once(|weighing: Weighing, texts: Res<Texts>| {
                    weighing
                        .art_lines(1026, Some(&texts), false)
                        .into_iter()
                        .map(|line| {
                            line.0
                                .into_iter()
                                .filter_map(|piece| match piece {
                                    Piece::Text(text, _) => Some(text),
                                    Piece::Image(..) => None,
                                })
                                .collect::<String>()
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap()
        };
        let at_320 = lines_at(&mut world, Clock::at(5, 20));
        let at_321 = lines_at(&mut world, Clock::at(5, 21));
        let at_night = lines_at(&mut world, Clock::at(0, 0));
        assert_eq!(at_320, at_night);
        assert_ne!(at_320, at_321);
    }

    #[test]
    fn tooltip_border_flips_bottom_bar_vertically() {
        let pieces = border();
        assert_eq!(pieces[0].2, [false, false]);
        assert_eq!(pieces[1].2, [false, true]);
    }

    #[test]
    fn live_tip_updates_text_and_switches_to_font_7_in_place_without_hiding() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Font>();
        let assets = app.world().resource::<AssetServer>().clone();
        let mut commands = app.world_mut().commands();
        let tip = spawn_live_tip_in(
            &mut commands,
            &assets,
            ("Health:  100/ 120", Vec2::new(400.0, 200.0)),
            Frame::Column,
            true,
        );
        app.world_mut().flush();
        // Simulate layout completion (`centre_tips` unhiding the panel).
        *app.world_mut().get_mut::<Visibility>(tip.panel).unwrap() = Visibility::Inherited;
        let first_span_text = |world: &mut World| -> (String, FontSize, LineHeight) {
            let text_entity = world.get::<Children>(tip.body).unwrap()[0];
            let font = world.get::<TextFont>(text_entity).unwrap().font_size;
            let line = *world.get::<LineHeight>(text_entity).unwrap();
            let span_entity = world.get::<Children>(text_entity).unwrap()[0];
            let text = world.get::<TextSpan>(span_entity).unwrap().0.clone();
            (text, font, line)
        };
        assert_eq!(
            first_span_text(app.world_mut()),
            (
                "Health: 100/ 120".to_owned(),
                FontSize::Px(FONT_SIZE),
                LineHeight::Px(LINE)
            )
        );
        // Live update in place keeps the panel visible and switches font above 700 chars.
        let long = "x".repeat(701);
        let mut panel_node = app.world().get::<Node>(tip.panel).unwrap().clone();
        let mut commands = app.world_mut().commands();
        update_live_tip_text(&mut commands, &assets, &tip, &mut panel_node, &long, true);
        app.world_mut().flush();
        *app.world_mut().get_mut::<Node>(tip.panel).unwrap() = panel_node;
        assert_eq!(
            app.world().get::<Visibility>(tip.panel),
            Some(&Visibility::Inherited)
        );
        assert_eq!(
            first_span_text(app.world_mut()),
            (
                long,
                FontSize::Px(SMALL_FONT_SIZE),
                LineHeight::Px(SMALL_LINE)
            )
        );
    }

    #[test]
    fn grid_refreshes_art_slot_tooltip_in_place_when_lines_change() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Font>();
        app.init_asset::<Image>();
        let images = UiImages::default();
        let assets = app.world().resource::<AssetServer>().clone();
        let initial = vec![Line::of("Attack: 10", WHITE)];
        let (panel, lines_box, _) = {
            let mut commands = app.world_mut().commands();
            spawn(
                &mut commands,
                (&images, &assets),
                Vec2::new(500.0, 500.0),
                (&initial, &[]),
                true,
            )
        };
        app.world_mut().flush();
        let font_size_of = |world: &mut World| -> (String, FontSize) {
            let row = world.get::<Children>(lines_box).unwrap()[0];
            let text_entity = world.get::<Children>(row).unwrap()[0];
            let text = world.get::<Text>(text_entity).unwrap().0.clone();
            let size = world.get::<TextFont>(text_entity).unwrap().font_size;
            (text, size)
        };
        assert_eq!(
            font_size_of(app.world_mut()),
            ("Attack: 10".to_owned(), FontSize::Px(FONT_SIZE))
        );
        let updated = vec![Line::of("a".repeat(701), WHITE)];
        {
            let mut commands = app.world_mut().commands();
            commands.entity(lines_box).despawn_children();
            add_line_rows(&mut commands, (&images, &assets), lines_box, &updated, true);
        }
        app.world_mut().flush();
        assert!(app.world().get_entity(panel).is_ok());
        assert_eq!(
            font_size_of(app.world_mut()),
            ("a".repeat(701), FontSize::Px(SMALL_FONT_SIZE))
        );
    }

    #[test]
    fn collapsed_space_padding_uses_font_space_width() {
        assert_eq!(font_space(FONT_SIZE), 5.0);
        assert_eq!(font_space(SMALL_FONT_SIZE), 3.0);
        assert_eq!(font_space(25.0), 6.0);
        assert_eq!(font_space(28.0), 7.0);

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Font>();
        let images = UiImages::default();
        let assets = app.world().resource::<AssetServer>().clone();
        let font = assets.load_tracked(FONT);

        // `spawn_tip_in` (font 1): 7 collapsed spaces -> INSET + 7 * 5.0 = 39.0.
        let panel_f1 = {
            let mut commands = app.world_mut().commands();
            spawn_tip_in(
                &mut commands,
                &assets,
                ("Experience:      0/   300", Vec2::ZERO),
                Frame::Column,
            )
        };
        // `spawn_live_tip_in` over 700 chars (font 7): 2 collapsed spaces -> INSET + 2 * 3.0 = 10.0.
        let long = format!("{}   x", "a".repeat(700));
        let tip_f7 = {
            let mut commands = app.world_mut().commands();
            spawn_live_tip_in(
                &mut commands,
                &assets,
                (&long, Vec2::ZERO),
                Frame::Screen,
                true,
            )
        };
        // `line_row` for font 1 (size 20) and blacksmith-style font 7 (size 13, taller row height).
        let line = Line::of("a   b", WHITE); // 2 collapsed spaces.
        let (row_f1, row_f7) = {
            let mut commands = app.world_mut().commands();
            let f1 = line_row(
                &mut commands,
                (&images, &assets),
                &font,
                &line,
                (LINE, FONT_SIZE),
            );
            let f7 = line_row(
                &mut commands,
                (&images, &assets),
                &font,
                &line,
                (20.0, SMALL_FONT_SIZE),
            );
            (f1, f7)
        };
        app.world_mut().flush();

        assert_eq!(
            app.world().get::<Node>(panel_f1).unwrap().padding.right,
            Val::Px(INSET + 7.0 * 5.0)
        );
        assert_eq!(
            app.world().get::<Node>(tip_f7.panel).unwrap().padding.right,
            Val::Px(INSET + 2.0 * 3.0)
        );
        assert_eq!(
            app.world().get::<Node>(row_f1).unwrap().padding.right,
            Val::Px(2.0 * 5.0)
        );
        assert_eq!(
            app.world().get::<Node>(row_f7).unwrap().padding.right,
            Val::Px(2.0 * 3.0)
        );
    }

    #[test]
    fn type_colour_uses_record_quality_and_set_without_dropped_instance() {
        // Plain container/object with no quality bits -> `PLAIN` (`0xFFEFEFEF`).
        // Quality 15 (unique) -> `0xFFC19A33`.
        // Set item -> `SET_PIECE` (`0xFF15FF25`).
        let tables = Tables::of_items(&[(100, 0, 0), (101, 0, 0), (102, 0, 0)])
            .with_record_words(&[(100, 0), (101, 15 << 16)])
            .with_set_items(&[102]);
        assert_eq!(type_colour(&tables, 100), lines::PLAIN);
        assert_eq!(type_colour(&tables, 101), 0xFFC1_9A33);
        assert_eq!(type_colour(&tables, 102), lines::SET_PIECE);
    }

    #[test]
    fn name_colour_reads_values_quality_and_lines_gate_alchemy_by_bonus_holds() {
        let tables = Tables::of_items(&[(1712, 5, 0)]).with_record_words(&[(1712, 15 << 16)]);
        let mut made_six = tables.held_item(
            1712,
            10,
            Some(opensacred_rules::fight::ItemValues {
                quality: 6,
                ..Default::default()
            }),
        );
        made_six.quality = 0;
        assert_eq!(
            name_colour(&tables, &made_six),
            lines::name_colour_of(false, 5, 0, 6)
        );
        let mut made_two = tables.held_item(
            1712,
            10,
            Some(opensacred_rules::fight::ItemValues {
                quality: 2,
                ..Default::default()
            }),
        );
        made_two.quality = 14;
        assert_eq!(
            name_colour(&tables, &made_two),
            lines::name_colour_of(false, 5, 0, 2)
        );

        // `tooltip::lines` must NOT mark alchemy (868) via opponent-classed or wrong-class 840.
        let mut values = opensacred_rules::fight::ItemValues::default();
        values.bonuses[0] = opensacred_rules::fight::Bonus {
            condition: 0,
            effect: opensacred_rules::fight::ALCHEMY,
            value: 15,
        };
        values.bonuses[1] = opensacred_rules::fight::Bonus {
            condition: 5,
            effect: opensacred_rules::fight::LUCK,
            value: 10,
        };
        values.bonuses[2] = opensacred_rules::fight::Bonus {
            condition: 0x0200,
            effect: opensacred_rules::fight::LUCK,
            value: 10,
        };
        let item = lines::Item {
            item: 1712,
            name: "Blade",
            category: 5,
            record: crate::drops::Record::default(),
            price: 100,
            buying: false,
            quality: 2,
            values,
            level: 1,
            asked: 1,
            drink: None,
            sockets: (0, 0),
            set: None,
            set_number: None,
            takers: None,
            socket_marks_undead: false,
        };
        let seraphim = lines::Hero {
            creature: 1,
            level: 1,
            attributes: [0.0; 6],
            grown_attributes: [0.0; 6],
            skills: &[],
            learnable_skills: None,
            arts: None,
            rules: None,
            multipliers: [1.0; 4],
            resistance_factors: [1.0; 4],
            marked: false,
            leech: 1.0,
            trade_caps: opensacred_rules::trade::Caps::default(),
        };
        let text = |name: &str| Some(format!("[{name}]"));
        let art = |id: u32| Some(format!("[art {id}]"));
        let words = lines::Words {
            text: &text,
            art: &art,
        };
        let shown_seraphim = lines::lines(&item, Some(&seraphim), &words, 0x5F);
        assert!(
            !shown_seraphim
                .iter()
                .any(|line| format!("{line:?}").contains("UI_RARE_ALCHEMIE")),
            "alchemy must stay hidden for Seraphim when only opponent/wrong-class 840 present: {shown_seraphim:?}"
        );
        // For Gladiator (creature 2), `condition = 0x0200` passes `Bonus::holds(2)`, marking 868.
        let gladiator = lines::Hero {
            creature: 2,
            ..seraphim
        };
        let shown_gladiator = lines::lines(&item, Some(&gladiator), &words, 0x5F);
        assert!(
            shown_gladiator
                .iter()
                .any(|line| format!("{line:?}").contains("UI_RARE_ALCHEMIE")),
            "alchemy must show for Gladiator when 0x0200 840 marks it: {shown_gladiator:?}"
        );
    }

    #[test]
    fn set_header_and_item_tooltip_both_resolve_from_item_set_hash() {
        use bevy::ecs::system::RunSystemOnce;

        let default_hash = opensacred_data::text::sacred_hash(b"SetName3");
        let patched_id = 7777;
        assert_ne!(patched_id, default_hash);
        let item_set = opensacred_data::tables::ItemSet {
            slot: 3,
            items: vec![4066],
            hash: 0x8000_0000 | patched_id,
            bytes: [1, 3, 0, 0],
        };
        let tables = Tables::of_items(&[(4066, 5, 0)]).with_item_sets(&[item_set]);
        let dropped = tables.held_item(4066, 1, None);
        let texts = Texts::of(&format!(
            "id-{default_hash} = Default SetName3\nid-{patched_id} = Patched Set\nid-4066 = Piece\n"
        ));
        let worn = opensacred_rules::set_bonuses::Worn::of([(4066, 3)]);
        let holding = opensacred_rules::fight::Holds {
            sets: opensacred_rules::set_bonuses::stats(
                &worn,
                opensacred_rules::drops::Difficulty::Bronze,
                false,
            ),
            ..Default::default()
        };

        let mut world = World::new();
        world.insert_resource(tables);
        world.insert_resource(Rules::default());
        world.insert_resource(Experience::default());
        world.spawn((
            Body::standing(),
            Combat(opensacred_rules::fight::Combat {
                attack: 100.0,
                defence: 10.0,
                damage: [[0.0; 2]; 4],
                resistance: [0.0; 4],
                damping: [0; 4],
                speed: 140.0,
                pace: 130.0,
                multipliers: [1.0; 4],
                resistance_factors: [1.0; 4],
                spells: [1.0; 4],
                cast: opensacred_rules::fight::CAST_SPEED,
                attributes: [0.0; 6],
                attribute_blue: 0,
                attack_factor: 1.0,
                defence_factor: 1.0,
                attack_base: 100.0,
                defence_base: 10.0,
            }),
            crate::fight::Holding(holding),
        ));

        let (set_lines, item_lines) = world
            .run_system_once(move |weighing: Weighing| {
                let set_lines = weighing.set_lines(Some(&texts));
                let item_lines = weighing.lines(
                    &dropped,
                    "Piece",
                    Some(&texts),
                    (
                        false,
                        Ask {
                            flags: 0x5F,
                            view: false,
                        },
                    ),
                );
                (set_lines, item_lines)
            })
            .expect("Weighing runs");

        assert_eq!(set_lines[0], Line::of("Patched Set", lines::SET_NAME));
        assert!(
            item_lines.contains(&Line::of("Patched Set", lines::SET_NAME)),
            "item tooltip should resolve set name from ItemSet::hash: {item_lines:?}"
        );
    }

    #[test]
    fn festive_set_tooltip_shows_pre_item_and_prior_set_attributes() {
        use bevy::ecs::system::RunSystemOnce;

        // Set 8@3 grants +10 Str (a0) and +8 Con (a1) before Festive set 33@3; set 55@6 grants
        // +10 Str after set 33; worn items also add +50 Str/Con into `combat.attributes`.
        let worn = opensacred_rules::set_bonuses::Worn::of([
            (1, 8),
            (2, 8),
            (3, 8),
            (10, 33),
            (11, 33),
            (12, 33),
            (20, 55),
            (21, 55),
            (22, 55),
            (23, 55),
            (24, 55),
            (25, 55),
        ]);
        let sets = opensacred_rules::set_bonuses::stats(
            &worn,
            opensacred_rules::drops::Difficulty::Bronze,
            false,
        );
        let holding = opensacred_rules::fight::Holds {
            sets,
            ..Default::default()
        };
        let base = crate::fight::Base(opensacred_rules::fight::Base {
            attributes: [40, 30, 0, 0, 0, 0],
            ..Default::default()
        });
        // Post-item attributes include +50 item 815/817 and set 55's +10 Str -> [110, 88, ...].
        let combat = Combat(opensacred_rules::fight::Combat {
            attack: 100.0,
            defence: 10.0,
            damage: [[0.0; 2]; 4],
            resistance: [0.0; 4],
            damping: [0; 4],
            speed: 140.0,
            pace: 130.0,
            multipliers: [1.0; 4],
            resistance_factors: [1.0; 4],
            spells: [1.0; 4],
            cast: opensacred_rules::fight::CAST_SPEED,
            attributes: [110.0, 88.0, 0.0, 0.0, 0.0, 0.0],
            attribute_blue: 0,
            attack_factor: 1.0,
            defence_factor: 1.0,
            attack_base: 100.0,
            defence_base: 10.0,
        });
        let texts = Texts::of(&format!(
            "{} = Physical\n{} = ResPhys\n",
            lines::KIND_TEXTS[0],
            lines::RESISTANCE_KEYS[0],
        ));
        let mut world = World::new();
        world.insert_resource(Tables::of_items(&[]));
        world.insert_resource(Rules::default());
        world.insert_resource(Experience::default());
        world.spawn((
            Body::standing(),
            base,
            combat,
            crate::fight::Holding(holding),
        ));

        let shown = world
            .run_system_once(move |weighing: Weighing| weighing.set_lines(Some(&texts)))
            .expect("Weighing runs");
        let strings: Vec<String> = shown
            .iter()
            .map(|line| {
                line.0
                    .iter()
                    .map(|piece| match piece {
                        Piece::Text(text, _) => text.as_str(),
                        Piece::Image(..) => "",
                    })
                    .collect()
            })
            .collect();
        // Applied pre-815/817 attributes for set 33: a0 = 40 + 10 = 50 -> 25-50 (4 damage kinds),
        // a1 = 30 + 8 = 38 (4 resistance kinds), excluding item +50/+50 and set 55's +10 Str.
        assert_eq!(
            strings.iter().filter(|s| s.ends_with(": 25-50")).count(),
            4,
            "expected four pre-815/817 damage 25-50 lines, got {strings:?}"
        );
        assert_eq!(
            strings.iter().filter(|s| s.ends_with(": 38")).count(),
            4,
            "expected four pre-815/817 resistance 38 lines, got {strings:?}"
        );
        assert!(!strings.iter().any(|s| s.ends_with(": 55-110")));
        assert!(!strings.iter().any(|s| s.ends_with(": 88")));
    }

    #[test]
    fn socketed_tooltip_checks_made_classes_takers_and_combined_alchemy_marking() {
        use bevy::ecs::system::RunSystemOnce;
        use opensacred_rules::fight::{ALCHEMY, Bonus, ItemValues};

        let make_bonus = |effect: u32, value: i16| Bonus {
            condition: 0,
            effect,
            value,
        };
        let fill = |effects: &[(u32, i16)]| {
            let mut bonuses = [Bonus::default(); 8];
            for (slot, &(effect, value)) in bonuses.iter_mut().zip(effects) {
                *slot = make_bonus(effect, value);
            }
            ItemValues {
                bonuses,
                ..ItemValues::default()
            }
        };
        // Fill all 8 distinct non-merging bonus slots on the host so socket bonuses overflow into
        // `left`.
        let host_fillers = [
            (809, 1),
            (810, 1),
            (811, 1),
            (812, 1),
            (813, 1),
            (814, 1),
            (815, 1),
            (816, 1),
        ];
        let mark_effect = 843; // marks the hero for the special effects getter

        let run_case = |host_values: ItemValues,
                        sockets: Vec<opensacred_rules::smith::Socketed>,
                        tables: Tables| {
            let mut dropped = tables.held_item(1712, 10, Some(host_values));
            dropped.socketed = sockets;
            let texts = Texts::of(&format!(
                "{} = Cannot use\n{} = Alchemy\n",
                opensacred_data::text::message("UI_ITEM_CANTUSE"),
                opensacred_data::text::message("UI_RARE_ALCHEMIE"),
            ));
            let mut world = World::new();
            world.insert_resource(tables);
            world.insert_resource(Rules::default());
            world.insert_resource(Experience::default());
            world.spawn((
                Body::standing(),
                Combat(opensacred_rules::fight::Combat {
                    attack: 100.0,
                    defence: 10.0,
                    damage: [[0.0; 2]; 4],
                    resistance: [0.0; 4],
                    damping: [0; 4],
                    speed: 140.0,
                    pace: 130.0,
                    multipliers: [1.0; 4],
                    resistance_factors: [1.0; 4],
                    spells: [1.0; 4],
                    cast: opensacred_rules::fight::CAST_SPEED,
                    attributes: [0.0; 6],
                    attribute_blue: 0,
                    attack_factor: 1.0,
                    defence_factor: 1.0,
                    attack_base: 100.0,
                    defence_base: 10.0,
                }),
                crate::fight::Holding(opensacred_rules::fight::Holds::default()),
            ));
            let lines = world
                .run_system_once(move |weighing: Weighing| {
                    weighing.lines(
                        &dropped,
                        "Sword",
                        Some(&texts),
                        (
                            false,
                            Ask {
                                flags: 0x5F,
                                view: false,
                            },
                        ),
                    )
                })
                .expect("Weighing runs");
            lines
                .iter()
                .map(|line| {
                    line.0
                        .iter()
                        .map(|piece| match piece {
                            Piece::Text(text, _) => text.as_str(),
                            Piece::Image(..) => "",
                        })
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
        };

        let make_tables = || Tables::of_items(&[(1712, 5, 0), (3500, 8, 0), (3501, 8, 0)]);
        let make_ring = |item: u32, classes: u32, sock_values: ItemValues| {
            let mut ring = make_tables().held_item(
                item,
                5,
                Some(ItemValues {
                    classes,
                    ..ItemValues::default()
                }),
            );
            ring.values.as_mut().unwrap().classes = classes;
            opensacred_rules::smith::Socketed {
                item: ring,
                values: sock_values,
                tier: 1,
            }
        };

        // 1. Socketed made ring with Gladiator-only `values.classes = 1 << 1` (static word == 0)
        // viewed by Seraphim (1), with marking bonus (843) on host and alchemy (868) overflowing
        // into `left[0]`: emits UI_RARE_ALCHEMIE and does NOT emit false UI_ITEM_CANTUSE
        // (`0x5C5652`–`0x5C5708`; docs/decisions/interface.md, "Class refusal as the slots refuse").
        let host_marked = fill(&[
            (mark_effect, 5),
            (810, 1),
            (811, 1),
            (812, 1),
            (813, 1),
            (814, 1),
            (815, 1),
            (816, 1),
        ]);
        let sock_alch = make_ring(3500, 1 << 1, fill(&[(ALCHEMY, 10)]));
        let out = run_case(host_marked, vec![sock_alch], make_tables());
        assert!(
            !out.iter().any(|s| s == "Cannot use"),
            "cross-class socketed item in usable host must not emit UI_ITEM_CANTUSE: {out:?}"
        );
        assert!(
            out.iter().any(|s| s.contains("Alchemy")),
            "alchemy line should show when host marks and socket holds alchemy: {out:?}"
        );

        // 2. Reverse: alchemy (868) on host and marking bonus (843) in `left[0]`.
        let host_alch = fill(&[
            (ALCHEMY, 10),
            (810, 1),
            (811, 1),
            (812, 1),
            (813, 1),
            (814, 1),
            (815, 1),
            (816, 1),
        ]);
        let sock_mark = make_ring(3500, 0, fill(&[(mark_effect, 5)]));
        let out_rev = run_case(host_alch, vec![sock_mark], make_tables());
        assert!(
            out_rev.iter().any(|s| s.contains("Alchemy")),
            "alchemy line should show when socket marks and host holds alchemy: {out_rev:?}"
        );

        // 3. Across two sockets: marking bonus in `left[0]` and alchemy in `left[1]`.
        let host_full = fill(&host_fillers);
        let s0 = make_ring(3500, 0, fill(&[(mark_effect, 5)]));
        let s1 = make_ring(3501, 0, fill(&[(ALCHEMY, 10)]));
        let out_two = run_case(host_full, vec![s0, s1], make_tables());
        assert!(
            out_two.iter().any(|s| s.contains("Alchemy")),
            "alchemy line should show when one socket marks and another holds alchemy: {out_two:?}"
        );
    }

    #[test]
    fn smith_view_name_reads_items_pak_name_key_with_blank_upgrades_and_bit_31_raw_hash() {
        use opensacred_data::text::{message, sacred_key};
        let raw_hash = sacred_key(b"CUSTOM_RING");
        let texts = Texts::of(&format!(
            "{} = Ring A\n{} = Ring B\n{} = Upgrade Text\n{} = Custom Ring\n",
            message("4864"),
            message("4871"),
            message("8000"),
            message("CUSTOM_RING"),
        ));
        let tables = Tables::of_items(&[
            (4864, 21, 0),
            (4872, 21, 0),
            (8000, opensacred_rules::smith::UPGRADES, 0),
            (9000, 21, 0),
        ])
        .with_name_keys(&[
            (4864, 4864),
            (4872, 4871),
            (8000, 0),
            (9000, 0x8000_0000 | raw_hash),
        ]);
        assert_eq!(smith_view_name(&texts, Some(&tables), 4864), Some("Ring A"));
        assert_eq!(smith_view_name(&texts, Some(&tables), 4872), Some("Ring B"));
        assert_eq!(smith_view_name(&texts, Some(&tables), 8000), None);
        assert_eq!(
            smith_view_name(&texts, Some(&tables), 9000),
            Some("Custom Ring")
        );
    }

    #[test]
    fn smith_waiting_socket_tooltip_suppresses_sockets_while_grid_item_keeps_them() {
        let socketed_item = |item| {
            let mut values = opensacred_rules::fight::ItemValues::default();
            values.sockets[0] = 1;
            Dropped {
                kind: opensacred_rules::drops::Kind::Other,
                item,
                level: 1,
                key: 16,
                quality: 0,
                amount: 1,
                values: Some(values),
                named: None,
                socketed: Vec::new(),
                name_key: 0,
                script: None,
            }
        };
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Font>()
            .init_asset::<Image>()
            .init_asset::<crate::choice::Layer>()
            .init_asset::<bevy::gltf::Gltf>()
            .init_asset::<bevy::world_serialization::WorldAsset>()
            .insert_resource(crate::bar::UiImages::for_test_entries(&[(
                249,
                [0, 0, 64, 64],
                [false, false],
            )]))
            .insert_resource(Shown(true))
            .init_resource::<crate::inventory::Page>()
            .init_resource::<Pack>()
            .init_resource::<crate::merchant::Showing>()
            .init_resource::<crate::merchant::Wares>()
            .init_resource::<crate::master::RuneChoice>()
            .init_resource::<crate::town_stash::Chest>()
            .init_resource::<crate::town_stash::Opened>()
            .init_resource::<crate::fight::Rules>()
            .init_resource::<crate::fight::Experience>()
            .insert_resource(crate::hero::Hero::new(
                String::new(),
                Default::default(),
                Vec3::ZERO,
            ))
            .insert_resource(Tables::of_items(&[(1001, 5, 0), (1002, 21, 0)]))
            .insert_resource(crate::blacksmith::Blacksmith::for_test_waiting(
                socketed_item(1001),
                socketed_item(1002),
            ))
            .insert_resource(Pointer(Some(
                crate::blacksmith::socket_at(0) + Vec2::splat(10.0),
            )))
            .insert_resource(UiScale(1.0))
            .add_systems(Update, grid);
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });

        // Waiting socket (Source::Smith, key >= 0x100, view = false): socket row suppressed.
        app.update();
        let waiting_kinds = {
            let world = app.world_mut();
            world
                .query::<&Panel>()
                .single(world)
                .expect("waiting panel")
                .kinds
                .clone()
        };
        assert!(waiting_kinds.is_empty());

        // Grid item (Source::Smith, key < 0x100, view = false): socket row still populated.
        app.world_mut().resource_mut::<Pointer>().0 =
            Some(crate::blacksmith::GRID + Vec2::splat(10.0));
        app.update();
        let grid_kinds = {
            let world = app.world_mut();
            world
                .query::<&Panel>()
                .single(world)
                .expect("grid panel")
                .kinds
                .clone()
        };
        assert_eq!(grid_kinds, [1]);
    }

    #[test]
    fn dwarf_blacksmith_marks_over_level_waiting_socket_item_red() {
        let item_of = |item: u32, level: u32| opensacred_rules::drops::Dropped {
            kind: opensacred_rules::drops::Kind::Other,
            item,
            level,
            key: 16,
            quality: 0,
            amount: 1,
            values: Some(opensacred_rules::fight::ItemValues {
                sockets: [1, 0, 0, 0, 0, 0, 0, 0],
                damage: [
                    [f32::from(u16::try_from(level).unwrap()) * 10.0; 2],
                    [0.0; 2],
                    [0.0; 2],
                    [0.0; 2],
                ],
                ..opensacred_rules::fight::ItemValues::default()
            }),
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        };
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Font>()
            .init_asset::<Image>()
            .init_asset::<crate::choice::Layer>()
            .init_asset::<bevy::gltf::Gltf>()
            .init_asset::<bevy::world_serialization::WorldAsset>()
            .insert_resource(crate::bar::UiImages::for_test_entries(&[(
                249,
                [0, 0, 64, 64],
                [false, false],
            )]))
            .insert_resource(Shown(true))
            .init_resource::<crate::inventory::Page>()
            .init_resource::<Pack>()
            .init_resource::<crate::merchant::Showing>()
            .init_resource::<crate::merchant::Wares>()
            .init_resource::<crate::master::RuneChoice>()
            .init_resource::<crate::town_stash::Chest>()
            .init_resource::<crate::town_stash::Opened>()
            .init_resource::<crate::fight::Rules>()
            .init_resource::<crate::fight::Experience>()
            .insert_resource(crate::hero::Hero::new(
                String::new(),
                Default::default(),
                Vec3::ZERO,
            ))
            .insert_resource(crate::lines::Texts::of(&format!(
                "{} = Level\n",
                opensacred_data::text::message("1070"),
            )))
            .insert_resource(Tables::of_items(&[(1001, 5, 0), (1002, 8, 0)]))
            // Dwarf at level 5, skill 0: max_item_level = 5. Grid item level 1 (allowed), waiting
            // ring level 20 (refused -> red level line).
            .insert_resource(crate::blacksmith::Blacksmith::for_test_dwarf_waiting(
                0,
                5,
                item_of(1001, 1),
                item_of(1002, 20),
            ))
            .insert_resource(Pointer(Some(
                crate::blacksmith::socket_at(0) + Vec2::splat(10.0),
            )))
            .insert_resource(UiScale(1.0))
            .add_systems(Update, grid);
        app.world_mut().spawn((
            Body::standing(),
            Combat(opensacred_rules::fight::Combat {
                attack: 100.0,
                defence: 10.0,
                damage: [[0.0; 2]; 4],
                resistance: [0.0; 4],
                damping: [0; 4],
                speed: 140.0,
                pace: 130.0,
                multipliers: [1.0; 4],
                resistance_factors: [1.0; 4],
                spells: [1.0; 4],
                cast: opensacred_rules::fight::CAST_SPEED,
                attributes: [0.0; 6],
                attribute_blue: 0,
                attack_factor: 1.0,
                defence_factor: 1.0,
                attack_base: 100.0,
                defence_base: 10.0,
            }),
            crate::fight::Holding(opensacred_rules::fight::Holds::default()),
        ));
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });
        app.update();
        let level_colour = |world: &mut World| {
            let panel = world.query::<&Panel>().single(world).expect("panel");
            panel.lines.iter().find_map(|line| {
                line.0.iter().find_map(|piece| match piece {
                    Piece::Text(text, colour) if text.starts_with("Level:") => Some(*colour),
                    _ => None,
                })
            })
        };
        // Waiting socket item (level > max 5): red level line.
        assert_eq!(level_colour(app.world_mut()), Some(lines::RED));
        // Grid host item (level 1 <= max 5): white level line.
        app.world_mut().resource_mut::<Pointer>().0 =
            Some(crate::blacksmith::GRID + Vec2::splat(10.0));
        app.update();
        assert_eq!(level_colour(app.world_mut()), Some(WHITE));
    }
}
