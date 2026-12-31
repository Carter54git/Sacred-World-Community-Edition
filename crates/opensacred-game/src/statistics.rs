//! The statistics window beside the inventory (#1521; docs/re/character.md): the original's
//! `UI_WND_STATS_CHAR` (`cUI_StatisticsChar`, `0x6A5D70`) at (656, 0), 256 × 388, shown with the
//! inventory (`0x6C5A50`), read here: its two backgrounds and its frame (`0x6AC470`), the hero's
//! name and level, the header bar that turns its upper panel from the skills to the attributes
//! and back, the skills with their levels and the points to spend (`0x6A9790`) or the attributes,
//! the experience and the next level's (`0x6A8DF0`), the health, the experience still to gain,
//! `A` and `D` with the hit chance against the last foe and its portrait, the weapon's damage
//! raised by the survival bonus with its kinds' icons, the resistances with theirs, and the gold
//! (`0x6A9F20`); the "+" buttons while points wait, which spend them (`0x6A6110`, #1522): an
//! attribute point on an attribute, a skill point on a skill below the hero's level, or the
//! learning mode's list of the skills to learn, one of which a "+" learns; and a hovered skill's,
//! skill to learn's or attribute's description in the lower panel's place (#1714).
//!
//! The skills' levels take their items' bonuses (#1717), blue where they raise one, and a hovered
//! skill's level shows its effects at it and at the next (#1715); the selected art's line shows
//! its damage and its panel each kind's (#1545).
//!
//! A portrait of the column under the mouse shows its creature (#1546, `0x75B340`): a follower's
//! own values, the list that the header did not choose, and four fills; the hero's own portrait
//! its values so. A click on the gold's line drops gold (#1665).
//!
//! The player's statistics' records live in [`opensacred_rules::statistics`] and are held here as
//! Bevy resources: the counters ([`Tally`]), the kills ([`Kills`]), whose latest record the
//! window's last foe panel and the quest book's statistics tab both read, the game's history
//! ([`History`]) and the wins of each difficulty ([`Wins`]).
//!
//! A follower's points of the levels it reaches are not shown (docs/decisions/interface.md, "A
//! follower's points not shown").

use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::prelude::*;
use opensacred_rules::fight::EffectLine;

use crate::arts::HeroArts;
use crate::bar::{self, UiImages};
use crate::effects::Effects;
use crate::fight::{Base, Combat, Experience, Health, Holding, Regenerates, Rules};
use crate::fixed_step::LoadTracked as _;
use crate::game::{AppState, FONT};
use crate::hero::{Body, Hero};
use crate::hud::Pointer;
use crate::inventory::{Shown, screen_point};
use crate::lines::Texts;
use crate::pickup::Pack;
use crate::tooltip::argb;
use crate::ui_tree::UiName;

/// The window on the original's screen (`0x6A5D70`).
pub(crate) const WINDOW: Rect = Rect {
    min: Vec2::new(656.0, 0.0),
    max: Vec2::new(912.0, 388.0),
};
/// The backgrounds: each image, its place and its size in the window, at the alpha `0x9F`.
const BACKGROUNDS: [(u32, Vec2, Vec2); 2] = [
    (376, Vec2::new(0.0, 20.0), Vec2::new(256.0, 286.0)),
    (380, Vec2::new(0.0, 306.0), Vec2::new(256.0, 256.0)),
];
const BACKGROUND_TINT: u32 = 0x9FFF_FFFF;
/// The frame: the top edge's pieces, 32 apart from −4, the first's and the last's images and the
/// others', at their heights; the sides' image, its rows from 28 and its places; the last row's
/// images at 348.
const TOP: (u32, u32, u32) = (54, 21, 55);
const TOP_Y: (f32, f32, f32) = (11.0, 17.0, 10.0);
const SIDE: u32 = 34;
const SIDE_ROWS: u8 = 10;
const SIDE_X: (f32, f32) = (-4.0, 255.0);
const LAST_ROW: (u32, u32, f32, f32) = (52, 53, 348.0, 251.0);
/// The button that closes the inventory (`UI_STAT_BTN_BASE`) and the header bar, the skills' and
/// the attributes' images.
const CLOSE: (u32, Vec2) = (132, Vec2::new(242.0, 10.0));
const HEADER: Rect = Rect {
    min: Vec2::new(9.0, 49.0),
    max: Vec2::new(212.0, 70.0),
};
const HEADER_SKILLS: u32 = 1605;
const HEADER_ATTRIBUTES: u32 = 1604;
/// The "+" buttons' image and their places, 19 apart.
const PLUS: u32 = 110;
const PLUS_AT: Vec2 = Vec2::new(232.0, 72.0);
/// The separators' heights and colour.
const SEPARATORS: [f32; 5] = [48.0, 222.0, 263.0, 305.0, 365.0];
const SEPARATOR: u32 = 0xFFAC_8A67;
/// The lists' rows' step, the font's size (**estimate**, as the tooltip's).
const ROW: f32 = 19.0;
const FONT_SIZE: f32 = 20.0;
/// The colours: the window's, the name's, the headers' and their points', a skill above its
/// base, at the hero's level, the skills to learn.
const WHITE: u32 = 0xFFFF_FFFF;
const NAME: u32 = 0xFF00_EF00;
const HEADER_TEXT: u32 = 0xFFFF_FF80;
/// The header bar text's colour under the mouse (`0x6A9F20`).
const HEADER_HOVER: u32 = 0xFFFF_FF10;
const RAISED: u32 = 0xFF41_A4FF;
const AT_LEVEL: u32 = 0xFFFF_6347;
const TO_LEARN: u32 = 0xFFFF_FF00;
/// The kinds' icons of the damage and of the resistances, their places, and the portrait's box.
const DAMAGE_ICONS: (u32, Vec2) = (205, Vec2::new(154.0, 308.0));
/// The selected art's line's icons' corner (`0x6ABA79`: `0x6A7140` at (154, 327)).
const ART_ICONS: Vec2 = Vec2::new(154.0, 327.0);
const RESISTANCE_ICONS: (u32, Vec2) = (209, Vec2::new(154.0, 347.0));
const PORTRAIT: Rect = Rect {
    min: Vec2::new(148.0, 264.0),
    max: Vec2::new(188.0, 304.0),
};

pub use opensacred_rules::statistics::{Foe, LevelRecord, WIN, chance};

/// The player's statistics' counters resource ([`opensacred_rules::statistics::Tally`]).
#[derive(
    Resource,
    Deref,
    DerefMut,
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
)]
#[serde(transparent)]
pub struct Tally(pub opensacred_rules::statistics::Tally);

/// The hero's kill records resource ([`opensacred_rules::statistics::Kills`]).
#[derive(
    Resource,
    Deref,
    DerefMut,
    Clone,
    Debug,
    Default,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
)]
#[serde(transparent)]
pub struct Kills(pub opensacred_rules::statistics::Kills);

/// The hero's level-up history resource ([`opensacred_rules::statistics::History`]).
#[derive(
    Resource,
    Deref,
    DerefMut,
    Clone,
    Debug,
    Default,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
)]
#[serde(transparent)]
pub struct History(pub opensacred_rules::statistics::History);

/// Adds the frame's time of the game to the time played (docs/decisions/interface.md, "Time
/// played by the world's time").
fn play(time: Res<Time>, mut tally: ResMut<Tally>) {
    tally.played += f64::from(time.delta_secs());
}

/// A new game's counters and records, from nothing.
fn start(
    mut tally: ResMut<Tally>,
    mut kills: ResMut<Kills>,
    mut history: ResMut<History>,
    mut wins: ResMut<Wins>,
) {
    *tally = Tally::default();
    *kills = Kills::default();
    *history = History::default();
    *wins = Wins::default();
}

/// The hero's difficulty wins resource ([`opensacred_rules::statistics::Wins`]).
#[derive(
    Resource,
    Deref,
    DerefMut,
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
)]
#[serde(transparent)]
pub struct Wins(pub opensacred_rules::statistics::Wins);

/// Counts the scripts' wins (`InfoPlayer` of the mode [`WIN`]) on the game's difficulty, taking
/// them from the `InfoPlayer`s before their texts are shown.
fn count_wins(
    mut infos: ResMut<crate::scripts::Infos>,
    difficulty: Option<Res<crate::game::Difficulty>>,
    mut wins: ResMut<Wins>,
) {
    let difficulty = difficulty.map_or_else(Default::default, |difficulty| difficulty.0);
    infos.0.retain(|(mode, _)| {
        if *mode != WIN {
            return true;
        }
        wins.win(difficulty);
        info!(
            "statistics: the hero wins on {difficulty:?}: {:?}",
            wins.0.0
        );
        false
    });
}

/// Resolves a creature's custom `sdk_REFKEY` text hash (`0x44A1C0`): its `ScriptName` resource
/// key hash if present, else its `Called` text hash, else `0` (falling back to the creature type
/// name at display time).
pub(crate) fn foe_refkey(
    script: Option<&crate::npcs::ScriptName>,
    called: Option<&crate::npcs::Called>,
) -> u32 {
    script
        .map(|key| opensacred_data::text::sacred_hash(crate::talk::resource(&key.0).as_bytes()))
        .or_else(|| called.map(|called| called.0))
        .unwrap_or(0)
}

/// Displays `foe`'s custom name key (`0x44A1C0`) if stored and resolved, else its creature type's
/// name.
pub(crate) fn foe_display_name<'a>(foe: &Foe, texts: &'a Texts) -> Option<&'a str> {
    (foe.name != 0)
        .then(|| texts.id(foe.name))
        .flatten()
        .or_else(|| texts.named(&foe.creature.to_string()))
}

/// Builds a [`Foe`] record from a creature's `health`, `combat`, getter factors, and `rules`
/// ([`Foe::of`]).
pub(crate) fn foe_of(
    creature: u32,
    name: u32,
    health: &Health,
    combat: &opensacred_rules::fight::Combat,
    getters: [f32; 2],
    rules: &opensacred_rules::fight::Rules,
) -> Foe {
    Foe::of(
        creature,
        name,
        (health.level, health.most),
        combat,
        getters,
        rules,
    )
}

/// A line of the lower panel under the mouse (`0x6AA169`, its zones over x 2 to 248, both edges
/// in): C the health's and the next level's, D the attack's and the defence's, E the weapon's
/// damage, F the art's, G the resistances'.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Block {
    C,
    D,
    E,
    F,
    G,
}

/// What the mouse is over in the window: a line of the lower panel, or a row of the upper panel's
/// list, a skill's name or its level, an attribute, or a skill to learn (`0x6A72F0`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Hover {
    #[default]
    None,
    Block(Block),
    Attribute(u8),
    SkillName(u8),
    SkillLevel(u8),
    Learn(u8),
}

/// The hovered fills' colour (`0x6A72F0`, an untextured quad).
const FILL: u32 = 0x60FF_FF80;
/// A follower's portrait's fills' colour, and the four rectangles that a portrait's hover fills:
/// the upper panel, C, D and E to G as one (`0x6AA5A5`–`0x6AA6D0`, #1546).
const FOLLOWER_FILL: u32 = 0x605F_FF80;
const PORTRAIT_FILLS: [Rect; 4] = [
    Rect {
        min: Vec2::new(3.0, 50.0),
        max: Vec2::new(254.0, 221.0),
    },
    Rect {
        min: Vec2::new(3.0, 224.0),
        max: Vec2::new(254.0, 262.0),
    },
    Rect {
        min: Vec2::new(3.0, 265.0),
        max: Vec2::new(254.0, 304.0),
    },
    Rect {
        min: Vec2::new(3.0, 307.0),
        max: Vec2::new(254.0, 364.0),
    },
];
/// The upper panel's fill while a line of the lower panel is under the mouse.
const UPPER_FILL: Rect = Rect {
    min: Vec2::new(3.0, 50.0),
    max: Vec2::new(254.0, 221.0),
};

/// The rows of a list that the upper panel shows, as many as the original's eight skill slots
/// fill: the skills' list's (`69 + 19i`) and the learning list's below its header (`67 + 19i`).
const SHOWN_ROWS: usize = 8;

/// The first row that the skills' list and the learning list show, where they hold more rows than
/// [`SHOWN_ROWS`]: the mouse's wheel over the upper panel moves the list shown a row in each
/// frame that it turns in, whatever its delta, as the saves' list scrolls
/// (`saves_window::wheel`), and both go back to their first rows as the window shows.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Scroll {
    /// The skills' list's first row shown.
    skills: u8,
    /// The learning list's first row shown.
    learning: u8,
}

/// The rows of `sheet`'s skills' list, a slot's each and the line of the skills to learn below
/// them while any wait, and of its learning list, the skills to learn while any wait.
fn list_rows(sheet: &Sheet) -> (usize, usize) {
    let waits = sheet.to_learn > 0;
    let learning = if waits { sheet.candidates.len() } else { 0 };
    (sheet.skills.len() + usize::from(waits), learning)
}

/// The first rows that `sheet`'s lists show from `scroll`, each kept to where its last row shows,
/// the list shown moved a row by the wheel's turn `notch` of this frame, whatever its size (up
/// toward its first row where it is above 0), while the mouse is over the upper panel.
fn scrolled(sheet: &Sheet, scroll: Scroll, notch: Option<f32>) -> Scroll {
    let (skills, learning) = list_rows(sheet);
    let last = |rows: usize| u8::try_from(rows.saturating_sub(SHOWN_ROWS)).unwrap_or(u8::MAX);
    let mut first = Scroll {
        skills: scroll.skills.min(last(skills)),
        learning: scroll.learning.min(last(learning)),
    };
    if let Some(notch) = notch.filter(|&notch| notch != 0.0 && !sheet.attributes) {
        let (row, rows) = if sheet.learning {
            (&mut first.learning, learning)
        } else {
            (&mut first.skills, skills)
        };
        *row = if notch > 0.0 {
            row.saturating_sub(1)
        } else {
            row.saturating_add(1).min(last(rows))
        };
    }
    first
}

/// The rows of a list of `count` rows that the upper panel shows from the row `first`: each one's
/// index in the list and its place among those shown.
fn shown_rows(first: u8, count: usize) -> impl Iterator<Item = (u8, f32)> {
    (0_u8..)
        .zip(usize::from(first)..count)
        .take(SHOWN_ROWS)
        .filter_map(|(place, row)| Some((u8::try_from(row).ok()?, f32::from(place))))
}

/// The places among the rows shown from the row `first` of the list's rows `pluses` that show.
fn shown_pluses(pluses: &[u8], first: u8) -> Vec<u8> {
    pluses
        .iter()
        .filter_map(|&row| row.checked_sub(first))
        .filter(|&place| usize::from(place) < SHOWN_ROWS)
        .collect()
}

/// What the mouse at `at`, in the window's pixels, is over of `sheet`'s window.
fn hover_at(at: Vec2, sheet: &Sheet) -> Hover {
    let within =
        |x0: f32, x1: f32, y0: f32, y1: f32| (x0..=x1).contains(&at.x) && (y0..=y1).contains(&at.y);
    for (block, (y0, y1)) in [
        (Block::C, (222.0, 263.0)),
        (Block::D, (264.0, 305.0)),
        (Block::E, (306.0, 325.0)),
        (Block::F, (326.0, 346.0)),
        (Block::G, (347.0, 366.0)),
    ] {
        if within(2.0, 248.0, y0, y1) {
            return Hover::Block(block);
        }
    }
    let rows = |count: usize| (0..count).filter_map(|i| u8::try_from(i).ok());
    if sheet.learning && !sheet.attributes {
        let shown = if sheet.to_learn > 0 {
            sheet.candidates.len()
        } else {
            0
        };
        return shown_rows(sheet.first.learning, shown)
            .find(|&(_, place)| {
                let y = 67.0 + ROW * place;
                within(8.0, 252.0, y, y + 18.0)
            })
            .map_or(Hover::None, |(i, _)| Hover::Learn(i));
    }
    if sheet.attributes {
        let width = if sheet.attribute_points > 0 {
            240.0
        } else {
            220.0
        };
        return rows(sheet.attribute_rows.len())
            .find(|&k| {
                let y = 67.0 + ROW * f32::from(k);
                within(8.0, 8.0 + width, y, y + 16.0)
            })
            .map_or(Hover::None, Hover::Attribute);
    }
    for (i, place) in shown_rows(sheet.first.skills, sheet.skills.len()) {
        let y = 69.0 + ROW * place;
        if within(8.0, 188.0, y, y + 18.0) {
            return Hover::SkillName(i);
        }
        if within(189.0, 248.0, y, y + 18.0) {
            return Hover::SkillLevel(i);
        }
    }
    Hover::None
}

/// The fills that the hover `hover` of `sheet` draws, in the window's pixels.
fn fills(hover: Hover, sheet: &Sheet) -> Vec<Rect> {
    let rect = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::new(x0, y0, x1, y1);
    let place = |i: u8, first: u8| f32::from(i.saturating_sub(first));
    match hover {
        Hover::None => Vec::new(),
        Hover::Block(block) => {
            let lower = match block {
                Block::C => rect(3.0, 224.0, 254.0, 262.0),
                Block::D => rect(3.0, 265.0, 254.0, 304.0),
                Block::E => rect(3.0, 307.0, 254.0, 326.0),
                Block::F => rect(3.0, 326.0, 254.0, 346.0),
                Block::G => rect(3.0, 346.0, 254.0, 365.0),
            };
            vec![UPPER_FILL, lower]
        }
        Hover::Attribute(k) => {
            let y = 67.0 + ROW * f32::from(k);
            let width = if sheet.attribute_points > 0 {
                240.0
            } else {
                220.0
            };
            vec![rect(6.0, y + 4.0, 12.0 + width, y + 21.0)]
        }
        Hover::SkillName(i) => {
            let y = 69.0 + ROW * place(i, sheet.first.skills);
            vec![rect(6.0, y + 2.0, 188.0, y + 19.0)]
        }
        Hover::SkillLevel(i) => {
            let y = 69.0 + ROW * place(i, sheet.first.skills);
            vec![rect(189.0, y + 2.0, 230.0, y + 19.0)]
        }
        Hover::Learn(i) => {
            let y = 67.0 + ROW * place(i, sheet.first.learning);
            vec![rect(6.0, y, 228.0, y + 24.0)]
        }
    }
}

/// The last foe's portrait in its panel, stretched (`0x6A7390`).
const FOE_PORTRAIT: Rect = Rect {
    min: Vec2::new(8.0, 56.0),
    max: Vec2::new(72.0, 120.0),
};
/// The panels' first line's colour, the last foe's header's.
const PANEL_HEADER: u32 = 0xFFFF_FF80;

/// A row of kinds' icons that the panel draws: the first image, its place (the image 1 lower),
/// and each kind's alpha, each the next to the left of the last by its width less 4 (`0x6A7140`).
type Icons = (u32, Vec2, [u32; 4]);

/// The panel that takes the upper panel's place while the line `block` of the lower panel is under
/// the mouse (`0x6AA7D2`): the last foe's (D, `0x6A7390`), the weapon's kinds (E, `0x6A7C60`), the
/// selected art's (F, `0x6A82F0`) or the resistances' (G, `0x6A8A00`), and below the weapon's, the
/// art's and the resistances' the four more lines (`0x6AAA6E`); its texts by `write` and its icons
/// into `icons`.
fn upper_panel(
    sheet: &Sheet,
    block: Option<Block>,
    write: &mut impl FnMut(&str, Vec2, f32, (u32, JustifyContent), bool),
    icons: &mut Vec<Icons>,
) {
    let (left, right) = (JustifyContent::FlexStart, JustifyContent::FlexEnd);
    let row = |i: u8| 48.0 + ROW * f32::from(i);
    let kind_texts = ["1078", "1079", "1080", "1081"];
    match block {
        Some(Block::D) => {
            let foe = &sheet.foe_panel;
            write(
                said(sheet, "1120"),
                Vec2::new(78.0, row(0)),
                170.0,
                (PANEL_HEADER, left),
                false,
            );
            // Clipped to its 170 px box (`78 + 170 = 248 < SIDE_X.1`, `0x6A7390`).
            write(
                &foe.name,
                Vec2::new(78.0, row(1)),
                170.0,
                (WHITE, left),
                true,
            );
            write(
                said(sheet, "1070"),
                Vec2::new(78.0, row(2)),
                170.0,
                (WHITE, left),
                false,
            );
            write(
                &foe.level.to_string(),
                Vec2::new(78.0, row(2)),
                170.0,
                (WHITE, right),
                false,
            );
            write(
                said(sheet, "1073"),
                Vec2::new(78.0, row(3)),
                170.0,
                (WHITE, left),
                false,
            );
            write(
                &foe.health.to_string(),
                Vec2::new(78.0, row(3)),
                170.0,
                (WHITE, right),
                false,
            );
            for (i, name, chance) in [(4, "1121", foe.hit), (5, "1122", foe.its_hit)] {
                write(
                    said(sheet, name),
                    Vec2::new(8.0, row(i)),
                    240.0,
                    (WHITE, left),
                    false,
                );
                write(
                    &format!("{chance}%"),
                    Vec2::new(8.0, row(i)),
                    240.0,
                    (WHITE, right),
                    false,
                );
            }
            write(
                said(sheet, "1076"),
                Vec2::new(8.0, row(7)),
                240.0,
                (WHITE, left),
                false,
            );
            write(
                &foe.damage.to_string(),
                Vec2::new(8.0, row(7)),
                240.0,
                (WHITE, right),
                false,
            );
            icons.push((
                DAMAGE_ICONS.0,
                Vec2::new(154.0, row(7) + 1.0),
                foe.damage_shares,
            ));
            write(
                said(sheet, "1077"),
                Vec2::new(8.0, row(8)),
                240.0,
                (WHITE, left),
                false,
            );
            write(
                &foe.resistance.to_string(),
                Vec2::new(8.0, row(8)),
                240.0,
                (WHITE, right),
                false,
            );
            icons.push((
                RESISTANCE_ICONS.0,
                Vec2::new(154.0, row(8) + 1.0),
                foe.resistance_shares,
            ));
        }
        Some(Block::E) => {
            write(
                said(sheet, "1087"),
                Vec2::new(8.0, row(0)),
                240.0,
                (WHITE, left),
                false,
            );
            let total = format!("{}-{}", sheet.weapon.0, sheet.weapon.1);
            write(&total, Vec2::new(8.0, row(0)), 240.0, (WHITE, right), false);
            for (k, (name, ends)) in (0_u8..).zip(kind_texts.iter().zip(sheet.kinds)) {
                let y = row(k + 1);
                write(
                    said(sheet, name),
                    Vec2::new(24.0, y),
                    216.0,
                    (WHITE, left),
                    false,
                );
                let value = format!("{}-{}", ends.0, ends.1);
                write(&value, Vec2::new(8.0, y), 240.0, (WHITE, right), false);
                icons.push((
                    DAMAGE_ICONS.0 + u32::from(k),
                    Vec2::new(4.0, y + 2.0),
                    [255, 0, 0, 0],
                ));
            }
            more_lines(sheet, sheet.art.bonus, "1152", &mut |t, a, w, s| {
                write(t, a, w, s, false);
            });
        }
        // The selected art's panel (`0x6A82F0`): its total, each kind's least and most raised by
        // half the survival curve plus set 28's `10·D` whole (`survival_share`), `-` for none,
        // all four icons, then the weapon's four lines.
        Some(Block::F) => {
            let ends = |value: Option<(i64, i64)>| {
                value.map_or_else(|| "-".to_owned(), |(least, most)| format!("{least}-{most}"))
            };
            write(
                said(sheet, "1089"),
                Vec2::new(8.0, row(0)),
                240.0,
                (WHITE, left),
                false,
            );
            write(
                &ends(sheet.art.total),
                Vec2::new(8.0, row(0)),
                240.0,
                (WHITE, right),
                false,
            );
            for (k, (name, value)) in (0_u8..).zip(kind_texts.iter().zip(sheet.art.rows)) {
                let y = row(k + 1);
                write(
                    said(sheet, name),
                    Vec2::new(24.0, y),
                    216.0,
                    (WHITE, left),
                    false,
                );
                write(
                    &ends(value),
                    Vec2::new(8.0, y),
                    240.0,
                    (WHITE, right),
                    false,
                );
                icons.push((
                    DAMAGE_ICONS.0 + u32::from(k),
                    Vec2::new(4.0, y + 2.0),
                    [255, 0, 0, 0],
                ));
            }
            more_lines(sheet, sheet.art.bonus, "1152", &mut |t, a, w, s| {
                write(t, a, w, s, false);
            });
        }
        // Resistances' rows use the final per-kind values after their factors
        // (docs/decisions/interface.md, "Resistances' rows after their factors").
        Some(Block::G) => {
            write(
                said(sheet, "1077"),
                Vec2::new(8.0, row(0)),
                240.0,
                (WHITE, left),
                false,
            );
            let total: i64 = sheet.resistances.iter().sum();
            write(
                &total.to_string(),
                Vec2::new(8.0, row(0)),
                240.0,
                (WHITE, right),
                false,
            );
            for (k, (name, value)) in (0_u8..).zip(kind_texts.iter().zip(sheet.resistances)) {
                let y = row(k + 1);
                write(
                    said(sheet, name),
                    Vec2::new(24.0, y),
                    216.0,
                    (WHITE, left),
                    false,
                );
                write(
                    &value.to_string(),
                    Vec2::new(8.0, y),
                    240.0,
                    (WHITE, right),
                    false,
                );
                icons.push((
                    RESISTANCE_ICONS.0 + u32::from(k),
                    Vec2::new(4.0, y + 2.0),
                    [255, 0, 0, 0],
                ));
            }
            more_lines(sheet, sheet.bonuses.1, "1153", &mut |t, a, w, s| {
                write(t, a, w, s, false);
            });
        }
        _ => {}
    }
}

/// The four more lines under the weapon's, the art's and the resistances' panels (`0x6AAA6E`):
/// the bonus `bonus` of the text `name`, the pace, the attack speed and the survival bonus.
fn more_lines(
    sheet: &Sheet,
    bonus: i64,
    name: &str,
    write: &mut impl FnMut(&str, Vec2, f32, (u32, JustifyContent)),
) {
    let (left, right) = (JustifyContent::FlexStart, JustifyContent::FlexEnd);
    let lines = [
        (name, format!("{bonus}%"), 143.0),
        ("1101", sheet.pace.to_string(), 162.0),
        ("1100", sheet.speed.to_string(), 181.0),
        ("1159", format!("{}%", sheet.survival), 200.0),
    ];
    for (label, value, y) in lines {
        write(said(sheet, label), Vec2::new(8.0, y), 240.0, (WHITE, left));
        write(&value, Vec2::new(8.0, y), 240.0, (WHITE, right));
    }
}

/// What the last foe's panel shows (`0x6A7390`), its labels and zeros before a foe is kept.
#[derive(Clone, Debug, Default, PartialEq)]
struct FoePanel {
    name: String,
    level: u32,
    health: u32,
    /// The hero's chance to hit it and its chance to hit the hero, in per cent.
    hit: u32,
    its_hit: u32,
    damage: u32,
    resistance: u32,
    damage_shares: [u32; 4],
    resistance_shares: [u32; 4],
}

/// The damage's bonus in per cent (`0x5642A0`): each kind's most before its multiplier, or its
/// least where the most is 0, against itself times the multiplier.
fn damage_bonus(combat: &Combat) -> i64 {
    let (plain, raised) = combat.damage.iter().zip(combat.multipliers).fold(
        (0.0_f64, 0.0_f64),
        |(plain, raised), (&[least, most], m)| {
            let end = if most <= 0.001 { least } else { most };
            let own = if m > 0.001 {
                f64::from(end) / f64::from(m)
            } else {
                0.0
            };
            (plain + own, raised + own * f64::from(m))
        },
    );
    bonus(plain, raised)
}

/// The spell damage's bonus in per cent for a selected spell whose `window_damage` takes
/// `Combat::spells` (`Block::F`; docs/decisions/interface.md, "Statistics art line and panel match
/// executed art"): weights `spells` multipliers by the spell's own base damages.
fn spell_damage_bonus(damage: [[f64; 2]; 4], spells: [f32; 4]) -> i64 {
    let (plain, raised) = damage.iter().zip(spells).fold(
        (0.0_f64, 0.0_f64),
        |(plain, raised), (&[least, most], m)| {
            let end = if most <= 0.001 { least } else { most };
            let own = if m > 0.001 { end / f64::from(m) } else { 0.0 };
            (plain + own, raised + own * f64::from(m))
        },
    );
    bonus(plain, raised)
}

/// The resistances' bonus in per cent (`0x564250`): each resistance before its factor against
/// itself times the factor.
fn resistance_bonus(combat: &Combat) -> i64 {
    let (plain, raised) = combat
        .resistance
        .iter()
        .zip(combat.resistance_factors)
        .fold((0.0_f64, 0.0_f64), |(plain, raised), (&r, m)| {
            let own = if m > 0.001 {
                f64::from(r) / f64::from(m)
            } else {
                0.0
            };
            (plain + own, raised + own * f64::from(m))
        });
    bonus(plain, raised)
}

/// The survival bonus's whole per cent, truncated (`%d`, `0x6AAA6E`).
fn per_cent(sb: f64) -> u32 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a non-negative per cent, far below u32::MAX"
    )]
    let whole = sb.max(0.0) as u32;
    whole
}

/// `(raised − plain)·100/plain` truncated, 0 where `plain` is 0.
fn bonus(plain: f64, raised: f64) -> i64 {
    if plain <= 0.0 {
        return 0;
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a per cent, far below the integers' range"
    )]
    let bonus = ((raised - plain) * 100.0 / plain).trunc() as i64;
    bonus
}

/// Which list the upper panel shows: the attributes where the header bar is pressed.
#[derive(Resource, Default)]
struct Attributes(bool);

/// The learning mode (`+0xF84`): the skills' list gives way to the skills to learn, left as the
/// window shows (`0x6A5FA0`) and as a skill is learnt.
#[derive(Resource, Default)]
struct Learning(bool);

/// The window's container.
#[derive(Component)]
struct StatsWindow;

/// The lower panel's hero/follower health value (`current/most`), updated in place when only
/// health changes (e.g. 10 Hz HP regeneration) instead of rebuilding the whole window.
#[derive(Component)]
struct HealthText;

/// Whether `now` differs from `was` only in [`Sheet::health`] while the lower panel is shown.
fn health_only_change(was: &Sheet, now: &Sheet) -> bool {
    was.health != now.health
        && now.effects.is_none()
        && now.description.is_none()
        && Sheet {
            health: now.health,
            ..was.clone()
        } == *now
}

/// What the window shows, made again as it changes.
#[derive(Clone, Debug, Default, PartialEq)]
struct Sheet {
    name: String,
    level: u32,
    attributes: bool,
    skills: Vec<(String, u32, u32)>,
    skill_points: u32,
    to_learn: u32,
    learning: bool,
    candidates: Vec<String>,
    pluses: Vec<u8>,
    attribute_rows: Vec<(String, u32, bool)>,
    attribute_points: u32,
    experience: u64,
    next: u64,
    health: (u32, u32),
    attack: u32,
    defence: u32,
    hit: u32,
    foe: Option<u32>,
    weapon: (i64, i64),
    damage_shares: [u32; 4],
    resistance: i64,
    resistance_shares: [u32; 4],
    gold: u32,
    texts: Vec<String>,
    /// What the mouse is over, whether the header bar text is hovered (`0x6A9F20`), the last
    /// foe's panel, each kind's raised damage and resistance, and the four more lines: the
    /// damage's and the resistances' bonuses, the pace, the attack speed and the survival bonus.
    hover: Hover,
    header_hovered: bool,
    foe_panel: FoePanel,
    kinds: [(i64, i64); 4],
    resistances: [i64; 4],
    bonuses: (i64, i64),
    pace: u32,
    speed: u32,
    survival: u32,
    /// The skills held and those to learn, by their slots and rows, and the description that a
    /// hovered row shows in the lower panel's place: its name and its text.
    skill_ids: Vec<u8>,
    candidate_ids: Vec<u8>,
    description: Option<(String, String)>,
    /// Whether a shield is in the hero's hands, which the parry's effects take (`0x54A660`), and
    /// the panel of a hovered skill's level: its lines and their colours.
    shield: bool,
    effects: Option<Vec<(String, u32)>>,
    /// Whether the hovered skill's effects panel takes the smaller font 7 ([`effects_small`]);
    /// none while no effects panel shows or before the font loads to measure its lines' widths.
    effects_small: Option<bool>,
    /// The selected art's line and panel.
    art: ArtValues,
    /// While a portrait of the column is under the mouse (`0x75B340`, #1546): whether it is the
    /// hero's own.
    portrait: Option<bool>,
    /// The first rows that the skills' list and the learning list show.
    first: Scroll,
}

/// The attributes' descriptions (`0x6AC14E`).
const ATTRIBUTE_TEXTS: [&str; 6] = [
    "UI_ATTRIB_STRENGTH",
    "UI_ATTRIB_RESISTANCE",
    "UI_ATTRIB_GESCHICK",
    "UI_ATTRIB_PHYREG",
    "UI_ATTRIB_MAGREG",
    "UI_ATTRIB_CHARISMA",
];
/// The description's box in the window, its name's colour and its fill in the lower panel's place
/// (`0x6ABDC6`).
const DESCRIPTION: Rect = Rect {
    min: Vec2::new(8.0, 224.0),
    max: Vec2::new(242.0, 382.0),
};
const DESCRIPTION_NAME: u32 = 0xFFFF_FF80;
const DESCRIPTION_FILL: Rect = Rect {
    min: Vec2::new(3.0, 224.0),
    max: Vec2::new(254.0, 379.0),
};

/// The panel of a hovered skill's level (`0x6A9F20` at `0x6ABF7C`, `\cFFFFFF80%s - %s: %d\n%s\n
/// \cFFFFFF80%s:\n%s`): its name, text 1070 and its level in yellow, its effects at that level,
/// text 1072 in yellow and its effects at the next (`0x566070`'s text mode,
/// `opensacred_rules::fight::skill_effects`), each line with its colour.
fn effects(texts: &Texts, sheet: &Sheet, rules: &Rules) -> Option<Vec<(String, u32)>> {
    let Hover::SkillLevel(i) = sheet.hover else {
        return None;
    };
    let i = usize::from(i);
    let skill = *sheet.skill_ids.get(i)?;
    let (name, level, _) = sheet.skills.get(i)?;
    let text = |name: &str| {
        texts
            .named(name)
            .or_else(|| crate::own_texts::get(name))
            .unwrap_or_default()
            .to_owned()
    };
    let line = |effect: EffectLine| match effect {
        EffectLine::Text(name) => text(&name),
        EffectLine::Value(names, value) => {
            let mut parts: Vec<String> = names.iter().map(|name| text(name)).collect();
            parts.push(value);
            parts.join(" ")
        }
        EffectLine::Colon(name, value) => format!("{}: {value}", text(&name)),
    };
    let at = |level: u32| {
        opensacred_rules::fight::skill_effects(skill, level, sheet.level, sheet.shield, rules)
            .into_iter()
            .map(|effect| (line(effect), WHITE))
            .collect::<Vec<_>>()
    };
    let mut lines = vec![(
        format!("{name} - {}: {level}", text("1070")),
        DESCRIPTION_NAME,
    )];
    lines.extend(at(*level));
    // Skills cannot advance beyond level 255 (docs/decisions/interface.md, "Skill effects panel
    // stops at cap 255").
    if *level < 255 {
        lines.push((format!("{}:", text("1072")), DESCRIPTION_NAME));
        lines.extend(at(level + 1));
    }
    Some(lines)
}

/// Whether the skill-level effects panel needs the smaller font 7 (`0x6ABEA3`–`0x6AC0D0`): font 7
/// whenever the lines' height in font 1 (`0x6AC07D`, [`FONT_1_HEIGHT`]) exceeds the lower panel's
/// height (`0x017EA03E`, [`DESCRIPTION`]) or their widest line (`0x650F70`, `widest`) exceeds its
/// un-inset width (`0x017EA03C`, [`EFFECTS_MAX_WIDTH`]); none while height fits and the font has
/// not loaded yet to measure `widest`.
fn effects_small(lines: usize, widest: Option<f32>) -> Option<bool> {
    let rows = f32::from(u8::try_from(lines).unwrap_or(u8::MAX));
    if rows * FONT_1_HEIGHT > DESCRIPTION.height() {
        return Some(true);
    }
    widest.map(|width| width > EFFECTS_MAX_WIDTH)
}

/// The effects panel's line step and font size: font 7 ([`SMALL_ROW`], [`SMALL_FONT_SIZE`]) where
/// `small` holds, else font 1 ([`FONT_1_HEIGHT`], [`FONT_SIZE`], `0x651780`).
fn effects_lettering(small: bool) -> (f32, f32) {
    if small {
        (SMALL_ROW, SMALL_FONT_SIZE)
    } else {
        (FONT_1_HEIGHT, FONT_SIZE)
    }
}

/// The body rectangle of a skill/attribute description below its title line (`0x6ABDC6`,
/// `0x6AC14E`), stepped down by font 1's `tmHeight` ([`FONT_1_HEIGHT`]).
fn description_body_rect() -> Rect {
    Rect::from_corners(
        DESCRIPTION.min + Vec2::new(0.0, FONT_1_HEIGHT),
        DESCRIPTION.max,
    )
}

/// The widest line of `lines` in `font` at `size` pixels an em, unkerned as Bevy's shaper lays
/// out the game's texts (`kerning`; docs/decisions/interface.md, "Wrapped lines by Bevy's
/// glyphs"), or none where `font` does not parse.
fn widest_line(font: &[u8], lines: &[(String, u32)], size: f32) -> Option<f32> {
    let face = swash::FontRef::from_index(font, 0)?;
    let metrics = face.glyph_metrics(&[]).scale(size);
    let charmap = face.charmap();
    let widest = lines
        .iter()
        .map(|(line, _)| {
            line.chars()
                .map(|c| metrics.advance_width(charmap.map(c)))
                .sum::<f32>()
        })
        .fold(0.0_f32, f32::max);
    Some(widest)
}

/// Font 1's `tmHeight` (`0x651780`) that `0x6AC07D` multiplies the skill-effects lines by.
const FONT_1_HEIGHT: f32 = 20.0;
/// The lower panel's un-inset width (`0x017EA03C`) that `0x6AC08E` compares the measured skill
/// effects' widest line against, reaching the fill's right edge from [`DESCRIPTION`]'s left.
const EFFECTS_MAX_WIDTH: f32 = 246.0;
/// Font 7's (`AntiquaSSK 8`, `0xA1CDB4`) `tmHeight` (`0x64DCB0`) and size in Bevy, as the
/// options' and the saves' windows' labels use it (docs/re/interface.md, "The wrapped texts'
/// lines (`cFontTTF2`)").
const SMALL_ROW: f32 = 13.0;
const SMALL_FONT_SIZE: f32 = 13.0;

/// The description of the row that the mouse is over in `sheet` (`0x6ABDC6`, `0x6AC14E`): a
/// skill's name, or a skill to learn, its name (9399 + the skill) and its text (9499 + the
/// skill); an attribute's name (1090 + k) and its `UI_ATTRIB_*` text, with `global.res`'s `<n>`
/// line breaks expanded (`crate::talk::shown_text`). A skill's level has none: its effects are a
/// panel of their own ([`effects()`], #1715).
fn description(texts: &Texts, sheet: &Sheet) -> Option<(String, String)> {
    let text = |name: &str| {
        texts
            .named(name)
            .map_or_else(String::new, crate::talk::shown_text)
    };
    let skill = |id: u8| {
        let id = u32::from(id);
        (
            text(&(9399 + id).to_string()),
            text(&(9499 + id).to_string()),
        )
    };
    match sheet.hover {
        Hover::SkillName(i) => sheet.skill_ids.get(usize::from(i)).map(|&id| skill(id)),
        Hover::Learn(i) => sheet.candidate_ids.get(usize::from(i)).map(|&id| skill(id)),
        Hover::Attribute(k) => ATTRIBUTE_TEXTS
            .get(usize::from(k))
            .map(|key| (text(&(1090 + u32::from(k)).to_string()), text(key))),
        _ => None,
    }
}

/// The selected art's line and panel (`0x6AB808`, `0x6A82F0`, #1545): the line's least and most,
/// its kinds' alphas and whether its icons show; the panel's rows by kind, none for a kind of no
/// damage (`-`), their total, and the damage bonus shown in `Block::F`.
#[derive(Clone, Debug, Default, PartialEq)]
struct ArtValues {
    line: (i64, i64),
    shares: [u32; 4],
    icons: bool,
    rows: [Option<(i64, i64)>; 4],
    total: Option<(i64, i64)>,
    bonus: i64,
}

/// The selected art's values of its damage's ends `damage` (zeros where it has none), the
/// survival bonus's share `sb` of the damage (`art_survival_share`), and the panel's damage bonus
/// `bonus`: the panel's rows each end `⌊sb·d·0.01 + d⌋`, and the line's totals equal their sum
/// without the original's `+ 0.5` drift (docs/decisions/interface.md, "Art damage's survival share
/// as the fight takes it", "Statistics art line and panel match executed art"); its icons show
/// below a raised most of 10,000 at the alphas of the kinds' mosts.
fn art_values(damage: [[f64; 2]; 4], sb: f64, bonus: i64) -> ArtValues {
    let floor = |value: f64| {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a shown damage, far below the integers' range, truncated as the client's"
        )]
        let whole = value as f32 as i64;
        whole
    };
    let rows = damage.map(|[least, most]| {
        let (least, most) = (sb * least * 0.01 + least, sb * most * 0.01 + most);
        (least != 0.0 || most != 0.0).then(|| (floor(least), floor(most)))
    });
    let (low, high) = rows
        .iter()
        .flatten()
        .fold((0, 0), |(l, h), &(least, most)| (l + least, h + most));
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a damage's end, far below a float's range"
    )]
    let mosts = damage.map(|[_, most]| most as f32);
    ArtValues {
        line: (low, high),
        shares: shares(mosts),
        icons: high < 10_000,
        rows,
        total: (low != 0 || high != 0).then_some((low, high)),
        bonus,
    }
}

/// The active combat art evaluated by the statistics window for the selected slot `selected`
/// (`arts::right_button`; docs/decisions/interface.md, "Statistics art line and panel match
/// executed art"): maps Vampiress day/night arts and active Daemon form pairs so the window shows
/// the art that right-click will execute.
fn active_art(arts: &HeroArts, selected: Option<u16>, effects: Option<&Effects>) -> Option<u16> {
    selected.map(|art| {
        opensacred_rules::arts::right_button(art, arts.kind, |key| {
            effects.is_some_and(|effects| effects.holds_any(&[key]))
        })
    })
}

/// The survival bonus share applied to the selected combat art `art`: `0.0` for Gladiator Hurled
/// Weapon `1013` (`Kind::Hurled` takes no survival bonus in `0x56A50F`;
/// docs/decisions/interface.md, "Statistics art line and panel match executed art"), otherwise
/// [`survival_share`].
fn art_survival_share(art: Option<u16>, minutes: u32, set: f32, factor: f32) -> f64 {
    if art == Some(1013) {
        0.0
    } else {
        survival_share(minutes, set, factor)
    }
}

/// The selected art's damage of the hero (`0x6A6550`): the right button's art `selected` at the
/// hero's level of it, by the arts' tooltip's values (`tooltip::art::window_damage`); none
/// without one.
fn art_damage(
    (arts, selected): (&HeroArts, Option<u16>),
    (combat, holding, spent): (&Combat, Option<&Holding>, [u8; 6]),
    (halved, thrown): (bool, crate::tooltip::art::Thrown),
    level: u32,
    rules: &Rules,
) -> Option<[[f64; 2]; 4]> {
    let hero = crate::tooltip::art::Hero {
        kind: arts.kind,
        level,
        arts: &arts.arts,
        speeds: arts.speeds,
        multipliers: combat.multipliers,
        spells: combat.spells,
        attributes: combat.attributes,
        spent,
        skills: &arts.skills,
        ranged: holding.is_some_and(|holding| holding.0.ranged && !holding.0.gun),
        gun: holding.is_some_and(|holding| holding.0.gun),
        day: true,
        rules,
        halved,
        thrown,
        night_times: 1.0,
        flight_times: 1.0,
    };
    crate::tooltip::art::window_damage(selected?, &hero, &arts.tables, combat.damage)
}

/// The share in per cent by which the survival bonus raises the hero's damages after `minutes`
/// played, with `factor` (`LongivityCombatFactor`, `0xAD56B0`) and its sets' part `set`, as the
/// fight takes it (`fight::survival_share`; docs/decisions/interface.md, "Art damage's survival
/// share as the fight takes it", "Weapon damage's survival share as the fight takes it").
fn survival_share(minutes: u32, set: f32, factor: f32) -> f64 {
    opensacred_rules::fight::survival_share(minutes, set, factor)
}

/// A damage `d` raised by the survival bonus's share `share` of it: `⌊d·share·0.01 + d + 0.5⌋`
/// stored as a float.
fn raised(d: f32, share: f64) -> i64 {
    let d = f64::from(d);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a damage, far below the integers' range"
    )]
    let raised = (d * share * 0.01 + d + 0.5) as f32;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a damage, far below the integers' range"
    )]
    let whole = raised.trunc() as i64;
    whole
}

/// The shares of `values` of the greatest, `⌊v/m·255⌋` at most 255.
fn shares(values: [f32; 4]) -> [u32; 4] {
    let most = values.iter().copied().fold(0.0_f32, f32::max);
    values.map(|v| {
        if most <= 0.0 {
            return 0;
        }
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a share of 0 to 255"
        )]
        let share = (v / most * 255.0).clamp(0.0, 255.0) as u32;
        share
    })
}

/// A whole number of a value, truncated.
fn whole(value: f32) -> u32 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a value of the fight's, far below the integers' range"
    )]
    let whole = value.max(0.0) as u32;
    whole
}

/// The creature's live movement pace (`0x585070`): a mounted hero reads its horse's pace
/// (`+0x40`, `0x585155`–`0x585181`), and the Daemon (type 9) holding Battle Form 1097 truncates by
/// `Kampfdaemonbremse` (`0x585181`–`0x5851CD`).
fn live_pace(
    combat: &Combat,
    mount: Option<&Combat>,
    (kind, effects, rules): (u32, Option<&Effects>, &Rules),
) -> u32 {
    let source = mount.unwrap_or(combat);
    let holds_form =
        effects.is_some_and(|effects| effects.holds_any(&[opensacred_rules::arts::BATTLE_FORM]));
    let brake = opensacred_rules::arts::daemon_brake(kind, holds_form, rules.daemon_brake());
    let pace = match brake {
        Some(factor) => (source.pace * factor).trunc(),
        None => source.pace,
    };
    whole(pace)
}

/// The creature's live attack speed (`0x584FE0`), quickened by Dwarf frenzy and scaled by Daemon
/// `Kampfdaemonbremse`, capped at [`opensacred_rules::fight::SPEED_MOST`].
fn live_speed(
    combat: &Combat,
    frenzy: Option<&crate::fight::Frenzy>,
    (kind, effects, rules): (u32, Option<&Effects>, &Rules),
) -> u32 {
    whole(crate::fight::attack_speed(
        Some(combat),
        frenzy,
        (kind, effects, Some(rules)),
    ))
}

/// What the window shows of the hero now, its learning mode offering offered skills
/// (`opensacred_rules::fight::Rules::offered`).
fn sheet(
    texts: &Texts,
    name: &str,
    (experience, offered): (&opensacred_rules::fight::Experience, usize),
    (base, combat, health): (&Base, &Combat, &Health),
    (pack, holds): (&Pack, &opensacred_rules::fight::Holds),
    (foe, minutes, longevity_combat): (Option<Foe>, u32, f32),
    (attributes, learning, hero): (bool, bool, bool),
) -> Sheet {
    let text = |name: &str| texts.named(name).unwrap_or_default().to_owned();
    let skill_name = |id: u8| text(&(9399 + u32::from(id)).to_string());
    let level = experience.level;
    // The skills by their slots, each at its base level and its items' and sets' bonus (#1717,
    // #1727), its base kept for its colour; a creature that is no hero every slot that holds one
    // at the level's setter's levels (#1546).
    let (held, totals) = if hero {
        (
            opensacred_rules::fight::skills(base, level, true),
            opensacred_rules::fight::hero_skills(base, level, holds),
        )
    } else {
        (
            opensacred_rules::fight::listed_skills(base, level),
            opensacred_rules::fight::listed_skills_held(base, level, holds),
        )
    };
    let skills: Vec<(String, u32, u32)> = held
        .iter()
        .zip(&totals)
        .map(|(&(id, at), &(_, total))| (skill_name(id), total, at))
        .collect();
    let candidate_ids = base.learnable_now(offered);
    let candidates: Vec<String> = candidate_ids.iter().copied().map(skill_name).collect();
    let pluses = pluses(
        experience,
        (skills.len(), candidates.len()),
        (attributes, learning),
    );
    // An attribute carrying its `+0x22` blue highlight bit (`0x5796A0`, `0x6A8DF0`).
    let attribute_rows = (0..6)
        .map(|k| {
            let value = whole(combat.attributes[k]);
            (
                text(&(1090 + k).to_string()),
                value,
                combat.attribute_is_blue(k),
            )
        })
        .collect();
    let sb = survival_share(minutes, holds.sets.survival, longevity_combat);
    // A hit's damage, a half of the strike's with two weapons, as the strike deals it (`0x563FD0`
    // to `0x5641B0`, `Holds::share`; docs/decisions/interface.md, "Damage whole where a strike
    // deals it whole", "Weapon damage's survival share as the fight takes it").
    let share = holds.share();
    let per_hit = |d: f32| raised(d * share, sb);
    let (least, most) = combat.damage.iter().fold((0, 0), |(l, m), &[least, most]| {
        (l + per_hit(least), m + per_hit(most))
    });
    let resistance = combat
        .resistance
        .iter()
        .map(|&r| i64::from(whole(r + 0.5)))
        .sum();
    let hit = foe.map_or(0, |foe| chance(combat.attack, foe.defence));
    // The last foe's panel: its custom name key before its type's text (`0x44A1C0`).
    let foe_panel = foe.map_or_else(FoePanel::default, |foe| FoePanel {
        name: foe_display_name(&foe, texts).unwrap_or_default().to_owned(),
        level: foe.level,
        health: foe.health,
        hit,
        its_hit: chance(foe.attack, combat.defence),
        damage: whole(foe.damage),
        resistance: whole(foe.resistance),
        damage_shares: foe.damage_shares,
        resistance_shares: foe.resistance_shares,
    });
    // Each kind's damage raised by the survival bonus; its ends raised by a half are never 0.0,
    // so that a kind of none shows `0-0` (**seen**), not the `-` of the code.
    let kinds = combat
        .damage
        .map(|[least, most]| (per_hit(least), per_hit(most)));
    Sheet {
        name: name.to_owned(),
        level,
        attributes,
        skills,
        skill_points: experience.skill_points,
        to_learn: experience.to_learn(),
        learning,
        candidates,
        pluses,
        attribute_rows,
        attribute_points: experience.attribute_points,
        experience: experience.points,
        next: opensacred_rules::fight::level_end(level),
        health: (health.current, health.most),
        attack: whole(combat.attack),
        defence: whole(combat.defence),
        hit,
        foe: foe.map(|foe| foe.creature),
        weapon: (least, most),
        damage_shares: shares(combat.damage.map(|[_, most]| most)),
        resistance,
        resistance_shares: shares(combat.resistance),
        // A creature that is no hero holds no gold (its `+0x46`, which nothing writes).
        gold: if hero { pack.gold } else { 0 },
        texts: TEXTS
            .iter()
            .chain(&MORE_TEXTS)
            .map(|name| text(name))
            .collect(),
        hover: Hover::None,
        header_hovered: false,
        foe_panel,
        kinds,
        // Per-kind resistances after their factors (docs/decisions/interface.md, "Resistances'
        // rows after their factors").
        resistances: combat.resistance.map(|r| i64::from(whole(r + 0.5))),
        bonuses: (damage_bonus(combat), resistance_bonus(combat)),
        pace: whole(combat.pace),
        speed: whole(combat.speed.min(opensacred_rules::fight::SPEED_MOST)),
        // The share of the damage that the bonus raises (half the survival curve plus set 28's
        // `10·D` whole), as the fight takes it, where `0x6AAA6E` prints the whole curve plus set
        // 28's `10·D` whole (docs/decisions/interface.md, "Survival bonus at its share of the
        // damage").
        survival: per_cent(sb),
        skill_ids: held.iter().map(|&(id, _)| id).collect(),
        candidate_ids,
        description: None,
        shield: false,
        effects: None,
        effects_small: None,
        art: ArtValues::default(),
        portrait: None,
        first: Scroll::default(),
    }
}

/// The texts that the window shows, by their names.
const TEXTS: [&str; 26] = [
    "1070", "1096", "1145", "1099", "1071", "1072", "1073", "1119", "1074", "1117", "1075", "1087",
    "1089", "1077", "1082", "1120", "1121", "1122", "1076", "1078", "1079", "1080", "1081", "1152",
    "1153", "1101",
];
/// The texts of the four more lines' last two (the attack speed and the survival bonus).
const MORE_TEXTS: [&str; 2] = ["1100", "1159"];

/// The rows whose "+" the window draws (`0x6A8DF0`, `0x6A9790`), while points wait or the learning
/// mode is on (`0x6AC310`): the attributes' six with attribute points, the learning mode's skills
/// to learn, else the skills held; and the first empty slot's while skills wait to be learnt,
/// whatever points wait (`0x6A9EFE`).
fn pluses(
    experience: &opensacred_rules::fight::Experience,
    (held, candidates): (usize, usize),
    (attributes, learning): (bool, bool),
) -> Vec<u8> {
    let points = (
        experience.attribute_points,
        experience.skill_points,
        experience.to_learn(),
    );
    pluses_of(points, (held, candidates), (attributes, learning))
}

/// [`pluses`] of the attribute points, the skill points and the skills to learn `points`.
fn pluses_of(
    (attribute_points, skill_points, to_learn): (u32, u32, u32),
    (held, candidates): (usize, usize),
    (attributes, learning): (bool, bool),
) -> Vec<u8> {
    let rows = if attributes {
        if attribute_points > 0 { 6 } else { 0 }
    } else if learning {
        if to_learn > 0 { candidates } else { 0 }
    } else if attribute_points > 0 || skill_points > 0 {
        held
    } else {
        0
    };
    let mut pluses: Vec<u8> = (0..rows).filter_map(|row| u8::try_from(row).ok()).collect();
    if !(attributes || learning) && to_learn > 0 && held < opensacred_rules::fight::SLOTS {
        pluses.push(u8::try_from(held).unwrap_or(u8::MAX));
    }
    pluses
}

/// Whether a click on the "+" of the row `row` is taken (`0x6AC310`, `0x6A9E22`, `0x6A9EFE`):
/// every "+" while the learning mode is on or on the attributes panel with points waiting; on the
/// skills panel with points waiting, held slots alone while no skills wait to be learnt
/// (`0x6A9E22` hides every empty slot) or all rows while skills wait (`0x6A9EFE`); with no points
/// waiting, the first empty slot's alone while skills wait to be learnt.
fn takes_click(
    (points, learning, attributes): (bool, bool, bool),
    to_learn: u32,
    (row, first_empty): (usize, Option<usize>),
) -> bool {
    if learning {
        return true;
    }
    if attributes {
        return points;
    }
    if points && to_learn == 0 {
        return first_empty.is_none_or(|empty| row < empty);
    }
    points || (to_learn > 0 && first_empty == Some(row))
}

/// The header bar text's colour (`0x6A9F20`): [`HEADER_HOVER`] while the cursor hovers
/// [`HEADER`], else [`HEADER_TEXT`].
fn header_text_colour(hovered: bool) -> u32 {
    if hovered { HEADER_HOVER } else { HEADER_TEXT }
}

/// The text of `sheet` of the name `name` among those it keeps.
fn said<'a>(sheet: &'a Sheet, name: &str) -> &'a str {
    TEXTS
        .iter()
        .chain(&MORE_TEXTS)
        .position(|&n| n == name)
        .and_then(|at| sheet.texts.get(at))
        .map_or("", String::as_str)
}

/// The window made again as it shows and as what it shows changes; taken away as the inventory
/// hides.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn show(
    mut commands: Commands,
    shown: Option<Res<Shown>>,
    (images, assets, typefaces, texts): (
        Res<UiImages>,
        Res<AssetServer>,
        Res<Assets<Font>>,
        Option<Res<Texts>>,
    ),
    (experience, arts, pack, kills, played): (
        Res<Experience>,
        Option<Res<HeroArts>>,
        Res<Pack>,
        Res<Kills>,
        Res<crate::drops::Survival>,
    ),
    (attributes, learning, portraits, rules, selected, clips, tables, sets): (
        Res<Attributes>,
        Res<Learning>,
        Res<crate::talk::Portraits>,
        Res<Rules>,
        Res<crate::making::Selected>,
        Option<Res<crate::hero::Clips>>,
        Option<Res<crate::drops::Tables>>,
        Option<Res<crate::sets::WeaponSets>>,
    ),
    heroes: Query<
        (
            &Base,
            &Combat,
            &Health,
            Option<&Holding>,
            Option<&crate::riding::Seat>,
            Option<&crate::fight::Frenzy>,
            Option<&Effects>,
        ),
        With<Body>,
    >,
    (followers, mounts, entries, data, request): (
        Query<
            (
                &Combat,
                &Health,
                &crate::ai::Mind,
                Option<&crate::fight::Points>,
                Option<&crate::npcs::ScriptName>,
                Option<&crate::npcs::Called>,
                Option<&crate::npcs::Arms>,
            ),
            Without<Body>,
        >,
        Query<&Combat, Without<Body>>,
        Option<Res<bar::Entries>>,
        Option<Res<crate::game::Data>>,
        Option<Res<crate::game::Request>>,
    ),
    (pointer, ui_scale, screens): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (wheel, mut scroll): (Res<AccumulatedMouseScroll>, ResMut<Scroll>),
    windows: Query<Entity, With<StatsWindow>>,
    mut health_texts: Query<&mut Text, With<HealthText>>,
    mut last: Local<Option<Sheet>>,
    mut measured: Local<Option<(bool, Vec<(String, u32)>, Option<bool>)>>,
) {
    let on = shown.is_some_and(|shown| shown.0);
    // The portrait of the column under the mouse, the hero's own first (`0x75B340`, #1546).
    let entries = entries.as_deref().map_or(&[][..], |entries| &entries.0[..]);
    let portrait = bar::column_point(&pointer, &ui_scale, &screens)
        .and_then(|at| bar::entry_under(at, entries.len() + 1));
    let last_foe = kills.last_foe();
    // A follower's: its own values, the player's last foe and none of the hero's own (`0x75B340`).
    let follower = portrait
        .and_then(|k| entries.get(k.checked_sub(1)?))
        .and_then(|&entity| followers.get(entity).ok())
        .zip(texts.as_deref())
        .filter(|_| on)
        .and_then(
            |((combat, health, mind, points, script, called, arms), texts)| {
                let base = arms.map(|arms| Base(*arms.base())).or_else(|| {
                    let record =
                        crate::game::record(&data.as_deref()?.0.tables, mind.creature).ok()?;
                    Some(Base::of(&record))
                })?;
                let holds = arms.map(crate::npcs::Arms::holds).unwrap_or_default();
                let level = health.level;
                let experience = opensacred_rules::fight::Experience::of_creature(
                    points.map_or_else(|| opensacred_rules::fight::level_start(level), |p| p.0),
                    level,
                );
                let name = crate::npcs::name_of_creature(texts, (script, called), mind.creature)
                    .unwrap_or_default();
                // No survival bonus raises its damages, which the fight raises for the hero alone
                // (docs/decisions/interface.md, "A follower's damage unraised"), and it has no art.
                let mut sheet = sheet(
                    texts,
                    name,
                    (&experience, rules.offered()),
                    (&base, combat, health),
                    (&pack, &holds),
                    (last_foe, 0, rules.longevity_combat()),
                    (attributes.0, false, false),
                );
                sheet.art = art_values([[0.0; 2]; 4], 0.0, sheet.bonuses.0);
                sheet.portrait = Some(false);
                Some(sheet)
            },
        );
    let current = follower
        .or_else(|| {
            texts
                .as_deref()
                .zip(heroes.iter().next())
                .filter(|_| on)
                .map(
                    |(texts, (base, combat, health, holding, seat, frenzy, effects))| {
                        // The hero's name: the player's own, typed at the choice of the hero, else
                        // its class's, as its label's (the creature's key `+0x3C`; **seen** in the
                        // original, #2934).
                        let class = arts.as_deref().map_or(1, |arts| arts.kind);
                        let name = crate::labels::hero_name(texts, request.as_deref(), class)
                            .unwrap_or_default();
                        let holds = holding.map(|holding| holding.0.clone()).unwrap_or_default();
                        let shield = holding.is_some_and(|holding| holding.0.shield);
                        let mut sheet = sheet(
                            texts,
                            &name,
                            (&experience.0, rules.offered()),
                            (base, combat, health),
                            (&pack, &holds),
                            (last_foe, played.minutes(), rules.longevity_combat()),
                            (attributes.0, learning.0, true),
                        );
                        let mount = seat
                            .and_then(crate::riding::Seat::ridden)
                            .and_then(|horse| mounts.get(horse).ok());
                        sheet.pace = live_pace(combat, mount, (class, effects, &rules));
                        sheet.speed = live_speed(combat, frenzy, (class, effects, &rules));
                        sheet.shield = shield;
                        if portrait == Some(0) {
                            sheet.portrait = Some(true);
                        }
                        let halved = clips
                            .as_deref()
                            .is_some_and(|clips| clips.arts.iter().any(|art| art.halved));
                        let thrown = crate::tooltip::thrown(
                            holding,
                            combat,
                            tables.as_deref(),
                            sets.as_deref(),
                        );
                        let selected_art = arts
                            .as_deref()
                            .and_then(|arts| active_art(arts, selected.0, effects));
                        let damage = arts
                            .as_deref()
                            .and_then(|arts| {
                                art_damage(
                                    (arts, selected_art),
                                    (combat, holding, base.extras),
                                    (halved, thrown),
                                    experience.0.level,
                                    &rules,
                                )
                            })
                            .unwrap_or_default();
                        let set = holding.map_or(0.0, |holding| holding.0.sets.survival);
                        let sb = art_survival_share(
                            selected_art,
                            played.minutes(),
                            set,
                            rules.longevity_combat(),
                        );
                        let ranged =
                            holding.is_some_and(|holding| holding.0.ranged && !holding.0.gun);
                        let art_bonus = if selected_art.is_some_and(|art| {
                            arts.as_deref().is_some_and(|arts| {
                                crate::tooltip::art::uses_spell_multipliers(
                                    art,
                                    ranged,
                                    &arts.tables,
                                )
                            })
                        }) {
                            spell_damage_bonus(damage, combat.spells)
                        } else {
                            sheet.bonuses.0
                        };
                        sheet.art = art_values(damage, sb, art_bonus);
                        sheet
                    },
                )
        })
        .map(|mut sheet| {
            let at = screen_point(&pointer, &ui_scale, &screens).map(|at| at - WINDOW.min);
            let over = at.is_some_and(|at| UPPER_FILL.contains(at));
            sheet.first = scrolled(&sheet, *scroll, over.then_some(wheel.delta.y));
            // The hero's lists keep their rows, which a click on a "+" takes; a follower's
            // shows from the hero's rows kept to its own.
            if sheet.portrait != Some(false) && *scroll != sheet.first {
                *scroll = sheet.first;
            }
            if let Some(at) = at {
                sheet.hover = hover_at(at, &sheet);
                sheet.header_hovered =
                    !sheet.learning && sheet.portrait.is_none() && HEADER.contains(at);
            }
            // The other list under C or a portrait, out of the learning mode, its "+" by the
            // shown creature's points (`0x6AAA1C`, `0x6AC310`, #1546).
            let other = sheet.hover == Hover::Block(Block::C) || sheet.portrait.is_some();
            if other {
                sheet.pluses = pluses_of(
                    (sheet.attribute_points, sheet.skill_points, sheet.to_learn),
                    (sheet.skills.len(), sheet.candidates.len()),
                    (!sheet.attributes, false),
                );
            }
            let first = if sheet.attributes != other {
                0
            } else if sheet.learning && !other {
                sheet.first.learning
            } else {
                sheet.first.skills
            };
            sheet.pluses = shown_pluses(&sheet.pluses, first);
            sheet.description = texts
                .as_deref()
                .and_then(|texts| description(texts, &sheet));
            sheet.effects = texts
                .as_deref()
                .and_then(|texts| effects(texts, &sheet, &rules));
            sheet.effects_small = sheet.effects.as_deref().and_then(|lines| {
                let handle: Handle<Font> = assets.load_tracked(FONT);
                let loaded = typefaces.get(&handle).is_some();
                if let Some((was_loaded, cached_lines, cached_small)) = measured.as_ref()
                    && *was_loaded == loaded
                    && cached_lines.as_slice() == lines
                {
                    return *cached_small;
                }
                let widest = typefaces
                    .get(&handle)
                    .and_then(|face| widest_line(face.data.as_ref(), lines, FONT_SIZE));
                let small = effects_small(lines.len(), widest);
                *measured = Some((loaded, lines.to_vec(), small));
                small
            });
            sheet
        });
    if *last == current {
        return;
    }
    if let (Some(was), Some(now)) = (last.as_ref(), current.as_ref())
        && health_only_change(was, now)
        && !health_texts.is_empty()
    {
        let text = format!("{}/{}", now.health.0, now.health.1);
        for mut value in &mut health_texts {
            value.0.clone_from(&text);
        }
        *last = current;
        return;
    }
    for window in &windows {
        commands.entity(window).despawn();
    }
    *last = current.clone();
    let Some(sheet) = current else {
        return;
    };
    let font: Handle<Font> = assets.load_tracked(FONT);
    let window = commands
        .spawn((
            StatsWindow,
            UiName::new(crate::ui_tree::STATISTICS),
            crate::cinema::Interface,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Px(WINDOW.min.y),
                margin: UiRect::left(Val::Px(WINDOW.min.x - bar::SCREEN.x / 2.0)),
                width: Val::Px(WINDOW.width()),
                height: Val::Px(WINDOW.height()),
                ..default()
            },
            // Under the other windows: its lower background reaches past its 388 rows over the
            // equipment window's top frame, and a root made anew, as this window is at each
            // change of its hover, took another place among the roots of one `ZIndex`, its
            // overhang over the frame in one frame and under it in the next (#2710).
            ZIndex(-1),
            Pickable::IGNORE,
            DespawnOnExit(AppState::InGame),
        ))
        .id();
    let add = |bundle: (ImageNode, Node), tint: Option<u32>, commands: &mut Commands| {
        let (mut image, node) = bundle;
        if let Some(tint) = tint {
            image.color = argb(tint);
        }
        let child = commands.spawn((image, node, Pickable::IGNORE)).id();
        commands.entity(window).add_child(child);
    };
    let piece = |index: u32, at: Vec2| bar::piece(&images, &assets, index, at, Vec2::ZERO);
    let sized = |index: u32, at: Vec2, size: Vec2| {
        let (image, mut node) = piece(index, at);
        node.width = Val::Px(size.x);
        node.height = Val::Px(size.y);
        (image, node)
    };
    for (index, at, size) in BACKGROUNDS {
        add(sized(index, at, size), Some(BACKGROUND_TINT), &mut commands);
    }
    // The frame: the top's eight pieces, the sides' ten rows and their last.
    for i in 0..8_u8 {
        let x = -4.0 + 32.0 * f32::from(i);
        let (index, y) = match i {
            0 => (TOP.0, TOP_Y.0),
            7 => (TOP.2, TOP_Y.2),
            _ => (TOP.1, TOP_Y.1),
        };
        add(piece(index, Vec2::new(x, y)), None, &mut commands);
    }
    let side_height = images.size(SIDE).y;
    for row in 0..SIDE_ROWS {
        let y = 28.0 + side_height * f32::from(row);
        for x in [SIDE_X.0, SIDE_X.1] {
            add(piece(SIDE, Vec2::new(x, y)), None, &mut commands);
        }
    }
    add(
        piece(LAST_ROW.0, Vec2::new(SIDE_X.0, LAST_ROW.2)),
        None,
        &mut commands,
    );
    add(
        piece(LAST_ROW.1, Vec2::new(LAST_ROW.3, LAST_ROW.2)),
        None,
        &mut commands,
    );
    // The separators, a pixel across the window; a description takes the lower panel's.
    let described = sheet.description.is_some() || sheet.effects.is_some();
    for y in SEPARATORS
        .into_iter()
        .filter(|&y| !described || y <= DESCRIPTION.min.y)
    {
        let line = commands
            .spawn((
                bar::placed(Vec2::new(0.0, y), Vec2::new(WINDOW.width(), 1.0)),
                BackgroundColor(argb(SEPARATOR)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(window).add_child(line);
    }
    // The hovered fills, under what they light (`0x6A72F0`), and a description's.
    let description_fill = described.then_some(DESCRIPTION_FILL);
    // A portrait's hover fills the upper panel, C, D and E to G, the hero's own in the window's
    // fill and a follower's in its other (`0x6AA5A5`–`0x6AA6D0`, #1546).
    let portrait_fills = sheet.portrait.map(|own| {
        let colour = if own { FILL } else { FOLLOWER_FILL };
        PORTRAIT_FILLS.map(|fill| (fill, colour))
    });
    for (fill, colour) in fills(sheet.hover, &sheet)
        .into_iter()
        .chain(description_fill)
        .map(|fill| (fill, FILL))
        .chain(portrait_fills.into_iter().flatten())
    {
        let quad = commands
            .spawn((
                bar::placed(fill.min, fill.size()),
                BackgroundColor(argb(colour)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(window).add_child(quad);
    }
    let block = match sheet.hover {
        Hover::Block(block) => Some(block),
        _ => None,
    };
    // The header bar, under its text, but in the learning mode, under a hovered line of the
    // lower panel and while a portrait is under the mouse (`0x6AA993`).
    // It glows under the pointer, its control at the window's `+0x154` (`0x6AC927`, #3103).
    if !sheet.learning && block.is_none() && sheet.portrait.is_none() {
        let header = piece(
            if sheet.attributes {
                HEADER_ATTRIBUTES
            } else {
                HEADER_SKILLS
            },
            HEADER.min,
        );
        let child = commands
            .spawn((header, Pickable::IGNORE, crate::control_glow::Glows))
            .id();
        commands.entity(window).add_child(child);
    }
    // A text in its box, at its left, its right or its middle (the font's flags 0, 4 and 1).
    let mut write_box = |text: &str,
                         at: Vec2,
                         width: f32,
                         (colour, justify): (u32, JustifyContent),
                         clip_x: bool| {
        let mut boxed = bar::placed(at, Vec2::new(width, 18.0));
        boxed.flex_direction = FlexDirection::Row;
        boxed.justify_content = justify;
        if clip_x {
            boxed.overflow = Overflow::clip_x();
        }
        let child = commands
            .spawn((boxed, Pickable::IGNORE))
            .with_child((
                Text::new(text),
                TextFont {
                    font: font.clone().into(),
                    font_size: FontSize::Px(FONT_SIZE),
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
        commands.entity(window).add_child(child);
    };
    let (left, right, centre) = (
        JustifyContent::FlexStart,
        JustifyContent::FlexEnd,
        JustifyContent::Center,
    );
    write_box(
        &sheet.name,
        Vec2::new(8.0, 24.0),
        180.0,
        (NAME, left),
        false,
    );
    write_box(
        said(&sheet, "1070"),
        Vec2::new(8.0, 24.0),
        188.0,
        (WHITE, right),
        false,
    );
    write_box(
        &sheet.level.to_string(),
        Vec2::new(8.0, 24.0),
        220.0,
        (WHITE, right),
        false,
    );
    // The upper panel: the header and its points, then the list; under the health's and the next
    // level's lines and under a portrait the list that the header did not choose, out of the
    // learning mode (`0x6AAA1C`; **seen** with the skills chosen, #1546).
    let other = block == Some(Block::C) || sheet.portrait.is_some();
    let attributes = sheet.attributes != other;
    let (header, points) = if attributes {
        (said(&sheet, "1145"), sheet.attribute_points)
    } else {
        (said(&sheet, "1096"), sheet.skill_points)
    };
    let learning = sheet.learning && !attributes && !other;
    let panel = matches!(block, Some(Block::D | Block::E | Block::F | Block::G));
    let mut panel_icons: Vec<Icons> = Vec::new();
    if panel {
        upper_panel(&sheet, block, &mut write_box, &mut panel_icons);
    }
    let mut write = |text: &str, at: Vec2, width: f32, style: (u32, JustifyContent)| {
        write_box(text, at, width, style, false);
    };
    if !panel && !learning {
        write(header, Vec2::new(28.0, 49.0), 180.0, (0xA000_0000, centre));
        write(
            header,
            Vec2::new(26.0, 47.0),
            180.0,
            (header_text_colour(sheet.header_hovered), centre),
        );
        write(
            &points.to_string(),
            Vec2::new(8.0, 48.0),
            236.0,
            (HEADER_TEXT, right),
        );
    }
    if panel {
        // The panel stands in the list's place.
    } else if learning {
        // The learning mode: its header in yellow, the skills to learn below.
        if sheet.to_learn > 0 {
            write(
                said(&sheet, "1099"),
                Vec2::new(8.0, 48.0),
                220.0,
                (TO_LEARN, left),
            );
            let shown = sheet
                .candidates
                .iter()
                .skip(usize::from(sheet.first.learning))
                .take(SHOWN_ROWS);
            for (row, name) in (1_u8..).zip(shown) {
                let y = 48.0 + ROW * f32::from(row);
                write(name, Vec2::new(8.0, y), 220.0, (WHITE, left));
            }
        }
    } else if attributes {
        for (k, (label, value, raised)) in (0_u8..).zip(&sheet.attribute_rows) {
            let y = 67.0 + ROW * f32::from(k);
            write(label, Vec2::new(8.0, y), 220.0, (WHITE, left));
            let colour = if *raised { RAISED } else { WHITE };
            write(
                &value.to_string(),
                Vec2::new(8.0, y),
                220.0,
                (colour, right),
            );
        }
        let rows = [
            (said(&sheet, "1071"), sheet.experience),
            (said(&sheet, "1072"), sheet.next),
        ];
        for ((label, value), y) in rows.into_iter().zip([181.0, 200.0]) {
            write(label, Vec2::new(8.0, y), 220.0, (WHITE, left));
            write(&value.to_string(), Vec2::new(8.0, y), 220.0, (WHITE, right));
        }
    } else {
        let first = usize::from(sheet.first.skills);
        let shown = sheet.skills.iter().skip(first).take(SHOWN_ROWS);
        for ((name, total, base), row) in shown.zip(0_u8..) {
            let y = 69.0 + ROW * f32::from(row);
            write(name, Vec2::new(8.0, y), 180.0, (WHITE, left));
            let colour = if *base >= sheet.level {
                AT_LEVEL
            } else if total > base {
                RAISED
            } else {
                WHITE
            };
            write(
                &total.to_string(),
                Vec2::new(189.0, y),
                39.0,
                (colour, right),
            );
        }
        // The line of the skills to learn, the row below the last slot's, while it shows.
        let line = sheet
            .skills
            .len()
            .checked_sub(first)
            .filter(|&place| place < SHOWN_ROWS)
            .and_then(|place| u8::try_from(place).ok());
        if let Some(place) = line.filter(|_| sheet.to_learn > 0) {
            let y = 48.0 + ROW * f32::from(place + 1);
            write(
                said(&sheet, "1099"),
                Vec2::new(8.0, y),
                220.0,
                (TO_LEARN, left),
            );
            write(
                &sheet.to_learn.to_string(),
                Vec2::new(8.0, y),
                220.0,
                (TO_LEARN, right),
            );
        }
    }
    // A skill's level's panel in the box, in font 7 where it does not fit font 1 by height or
    // width (`0x6ABEA3`–`0x6AC0D0`); font 7 wraps at word boundaries up to `EFFECTS_MAX_WIDTH`
    // (docs/decisions/interface.md, "Skill-level effects panel wrapped in font 7").
    if let Some(lines) = &sheet.effects {
        let small = sheet.effects_small.unwrap_or(false);
        let (step, size) = effects_lettering(small);
        let text_font = TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(size),
            ..default()
        };
        let linebreak = if small {
            LineBreak::WordBoundary
        } else {
            LineBreak::NoWrap
        };
        let block = commands
            .spawn((
                Text::default(),
                text_font.clone(),
                bevy::text::LineHeight::Px(step),
                TextLayout::new(bevy::text::Justify::Left, linebreak),
                TextColor(argb(WHITE)),
                bar::placed(
                    DESCRIPTION.min,
                    Vec2::new(EFFECTS_MAX_WIDTH, DESCRIPTION.height()),
                ),
                Pickable::IGNORE,
            ))
            .with_children(|block| {
                let last = lines.len().saturating_sub(1);
                for (k, (line, colour)) in lines.iter().enumerate() {
                    let words = if k < last {
                        format!("{line}\n")
                    } else {
                        line.clone()
                    };
                    block.spawn((
                        TextSpan::new(words),
                        text_font.clone(),
                        bevy::text::LineHeight::Px(step),
                        TextColor(argb(*colour)),
                    ));
                }
            })
            .id();
        commands.entity(window).add_child(block);
        finish(&mut commands, window, (&images, &assets), &sheet);
        return;
    }
    if let Some((name, text)) = &sheet.description {
        write(
            name,
            DESCRIPTION.min,
            DESCRIPTION.width(),
            (DESCRIPTION_NAME, left),
        );
        let body = description_body_rect();
        let block = commands
            .spawn((
                Text::new(text.clone()),
                TextFont {
                    font: font.clone().into(),
                    font_size: FontSize::Px(FONT_SIZE),
                    ..default()
                },
                bevy::text::LineHeight::Px(FONT_1_HEIGHT),
                // Wrapped and justified by Bevy's glyphs (docs/decisions/interface.md, "Wrapped
                // lines by Bevy's glyphs").
                TextLayout::new(bevy::text::Justify::Justified, LineBreak::WordBoundary),
                TextColor(argb(WHITE)),
                bar::placed(body.min, body.size()),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(window).add_child(block);
        finish(&mut commands, window, (&images, &assets), &sheet);
        return;
    }
    // The lower panel.
    write(
        said(&sheet, "1073"),
        Vec2::new(8.0, 222.0),
        240.0,
        (WHITE, left),
    );
    let lines = [
        (
            241.0,
            said(&sheet, "1119"),
            sheet.next.saturating_sub(sheet.experience).to_string(),
        ),
        (
            306.0,
            said(&sheet, "1087"),
            format!("{}-{}", sheet.weapon.0, sheet.weapon.1),
        ),
        (
            325.0,
            said(&sheet, "1089"),
            format!("{}-{}", sheet.art.line.0, sheet.art.line.1),
        ),
        (344.0, said(&sheet, "1077"), sheet.resistance.to_string()),
    ];
    for (y, label, value) in lines {
        write(label, Vec2::new(8.0, y), 240.0, (WHITE, left));
        write(&value, Vec2::new(8.0, y), 240.0, (WHITE, right));
    }
    write(
        said(&sheet, "1074"),
        Vec2::new(8.0, 264.0),
        135.0,
        (WHITE, left),
    );
    write(
        &sheet.attack.to_string(),
        Vec2::new(8.0, 264.0),
        135.0,
        (WHITE, right),
    );
    write(
        said(&sheet, "1117"),
        Vec2::new(8.0, 264.0),
        240.0,
        (WHITE, right),
    );
    write(
        said(&sheet, "1075"),
        Vec2::new(8.0, 283.0),
        135.0,
        (WHITE, left),
    );
    write(
        &sheet.defence.to_string(),
        Vec2::new(8.0, 283.0),
        135.0,
        (WHITE, right),
    );
    write(
        &format!("{}%", sheet.hit),
        Vec2::new(8.0, 283.0),
        240.0,
        (WHITE, right),
    );
    write(
        &format!("{} {:8}", said(&sheet, "1082"), sheet.gold),
        Vec2::new(8.0, 365.0),
        240.0,
        (WHITE, centre),
    );
    let mut health_box = bar::placed(Vec2::new(8.0, 222.0), Vec2::new(240.0, 18.0));
    health_box.flex_direction = FlexDirection::Row;
    health_box.justify_content = right;
    let health_child = commands
        .spawn((health_box, Pickable::IGNORE))
        .with_child((
            HealthText,
            Text::new(format!("{}/{}", sheet.health.0, sheet.health.1)),
            TextFont {
                font: font.clone().into(),
                font_size: FontSize::Px(FONT_SIZE),
                ..default()
            },
            TextLayout {
                linebreak: LineBreak::NoWrap,
                ..default()
            },
            TextColor(argb(WHITE)),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(window).add_child(health_child);
    // The kinds' icons, each the next to the left of the last, at its share's alpha; the panel's
    // its image 1 lower.
    let art_icons = sheet
        .art
        .icons
        .then_some(((DAMAGE_ICONS.0, ART_ICONS), sheet.art.shares));
    let rows = [
        (DAMAGE_ICONS, sheet.damage_shares),
        (RESISTANCE_ICONS, sheet.resistance_shares),
    ]
    .into_iter()
    .chain(art_icons)
    .chain(
        panel_icons
            .into_iter()
            .map(|(first, at, alphas)| ((first, at + Vec2::Y), alphas)),
    );
    for ((first, at), alphas) in rows {
        let mut x = at.x;
        for (index, alpha) in (first..).zip(alphas) {
            if alpha == 0 {
                continue;
            }
            add(
                piece(index, Vec2::new(x, at.y)),
                Some((alpha << 24) | 0x00FF_FFFF),
                &mut commands,
            );
            x -= images.size(index).x - 4.0;
        }
    }
    // Before the portraits, which draw at the window's pixels (`ui_layers::sharper_apart`) and
    // overlap neither: after them the close button, alone without the list's "+", took no band
    // of its own, and the window drew it a pixel aside of its place in the window's band (#2726).
    finish(&mut commands, window, (&images, &assets), &sheet);
    // The last foe's portrait.
    if let Some((file, [x, y, w, h])) = sheet.foe.and_then(|foe| portraits.of(foe)) {
        let rect = Rect::new(
            f32::from(x),
            f32::from(y),
            f32::from(x) + f32::from(w),
            f32::from(y) + f32::from(h),
        );
        let child = commands
            .spawn((
                ImageNode {
                    rect: Some(rect),
                    ..ImageNode::new(crate::hud::image(&assets, file.to_owned()))
                },
                bar::placed(PORTRAIT.min, PORTRAIT.size()),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(window).add_child(child);
    }
    if block == Some(Block::D)
        && let Some((file, [x, y, w, h])) = sheet.foe.and_then(|foe| portraits.of(foe))
    {
        let rect = Rect::new(
            f32::from(x),
            f32::from(y),
            f32::from(x) + f32::from(w),
            f32::from(y) + f32::from(h),
        );
        let child = commands
            .spawn((
                ImageNode {
                    rect: Some(rect),
                    image_mode: NodeImageMode::Stretch,
                    ..ImageNode::new(crate::hud::image(&assets, file.to_owned()))
                },
                bar::placed(FOE_PORTRAIT.min, FOE_PORTRAIT.size()),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(window).add_child(child);
    }
}

/// The window's last pieces over the rest: the close button, which glows under the pointer
/// (#1595), and the "+" of `sheet`'s list where it shows; but the portraits, which overlap
/// neither, after them, so that the close button stays in the window's band (#2726).
fn finish(
    commands: &mut Commands,
    window: Entity,
    (images, assets): (&UiImages, &AssetServer),
    sheet: &Sheet,
) {
    let piece = |index: u32, at: Vec2| bar::piece(images, assets, index, at, Vec2::ZERO);
    let close = commands
        .spawn((
            piece(CLOSE.0, CLOSE.1),
            Pickable::IGNORE,
            crate::control_glow::Glows,
        ))
        .id();
    commands.entity(window).add_child(close);
    // The list's `+`, none while a panel takes the upper panel's place (`0x6AA7D2`).
    let panel = matches!(
        sheet.hover,
        Hover::Block(Block::D | Block::E | Block::F | Block::G)
    );
    for &i in sheet.pluses.iter().filter(|_| !panel) {
        let plus = commands
            .spawn((piece(PLUS, plus_at(i)), Pickable::IGNORE))
            .id();
        commands.entity(window).add_child(plus);
    }
}

/// The "+" `i`'s corner in the window.
fn plus_at(i: u8) -> Vec2 {
    PLUS_AT + Vec2::new(0.0, ROW * f32::from(i))
}

/// The hero's values made anew after a point spent or a skill learnt (`0x5796A0(0, 1)`), as its
/// effects' change makes them (`effects::refit_hero`): its attack, defence, damage and
/// resistances, its regeneration, its pace, its most health with its health held below it, and
/// its arts' skills.
pub(crate) fn refit(
    level: u32,
    rules: &Rules,
    (base, holding, effects, saddle): (
        &Base,
        Option<&Holding>,
        Option<&Effects>,
        Option<&crate::riding::Saddle>,
    ),
    (combat, regenerates, health): (&mut Combat, &mut Regenerates, &mut Health),
    (arts, hero): (Option<&mut HeroArts>, Option<&mut Hero>),
) {
    let holds = holding.map(|holding| holding.0.clone()).unwrap_or_default();
    let skills = opensacred_rules::fight::hero_skills(base, level, &holds);
    let list = effects.map(Effects::list).unwrap_or_default();
    *combat = Combat(opensacred_rules::fight::combat_with(
        base,
        level,
        holds.clone(),
        &skills,
        &list,
        rules,
    ));
    regenerates.value =
        opensacred_rules::fight::regeneration_with(base, level, &skills, &list, rules);
    let most = crate::riding::Saddle::raise(
        saddle,
        opensacred_rules::fight::hero_health_held(base, level, &holds, &skills, rules),
        level,
    );
    health.most = most;
    health.current = health.current.min(most);
    if let Some(hero) = hero {
        hero.set_pace(combat.pace_factor_for(base.id, &list, rules));
    }
    if let Some(arts) = arts {
        arts.refit(base, level, &holds, &list, rules);
    }
}

/// A left click on a shown "+" spends a point (`0x6A6110`): in the attributes' list with attribute
/// points it raises the attribute (`0x580E90`); in the skills' list, on a slot that holds a skill
/// with skill points left, it raises the skill where its base is below the hero's level
/// (`0x5824A0`), else, with skills to learn, it turns the learning mode on; in the learning mode
/// it learns the skill of its row into the first empty slot (`0x581070`, `0x581120`) and leaves
/// the mode. Any stops the taskbar's "+"'s glow (its message 7 with 2). The sounds it asks for,
/// (9, `0x13`) and (9, `0x14`), play none (docs/re/sound.md).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn spend(
    buttons: Res<ButtonInput<MouseButton>>,
    (shown, modals): (Option<Res<Shown>>, crate::inventory::Modals),
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (mut experience, mut learning, attributes, rules, scroll): (
        ResMut<Experience>,
        ResMut<Learning>,
        Res<Attributes>,
        Res<Rules>,
        Res<Scroll>,
    ),
    (mut plus, mut arts, mut hero): (
        ResMut<crate::points::Plus>,
        Option<ResMut<HeroArts>>,
        Option<ResMut<Hero>>,
    ),
    mut heroes: Query<
        (
            &mut Base,
            Option<&Holding>,
            Option<&Effects>,
            &mut Combat,
            &mut Regenerates,
            &mut Health,
            Option<&crate::riding::Saddle>,
        ),
        With<Body>,
    >,
) {
    if modals.blocks()
        || !shown.is_some_and(|shown| shown.0)
        || !buttons.just_pressed(MouseButton::Left)
    {
        return;
    }
    let points = experience.attribute_points > 0 || experience.skill_points > 0;
    if !(points || learning.0 || experience.to_learn() > 0) {
        return;
    }
    let Some(at) = screen_point(&pointer, &ui_scale, &windows) else {
        return;
    };
    let Some(i) = (0_u8..).take(SHOWN_ROWS).find(|&i| {
        let corner = WINDOW.min + plus_at(i);
        Rect::from_corners(corner, corner + Vec2::splat(16.0)).contains(at)
    }) else {
        return;
    };
    let Some((mut base, holding, effects, mut combat, mut regenerates, mut health, saddle)) =
        heroes.iter_mut().next()
    else {
        return;
    };
    // The row of the list that the "+" stands at, from the first that the list shows.
    let first = if attributes.0 {
        0
    } else if learning.0 {
        scroll.learning
    } else {
        scroll.skills
    };
    let slot = usize::from(first) + usize::from(i);
    let first_empty = base.skills.iter().position(|&skill| skill == 0);
    if !takes_click(
        (points, learning.0, attributes.0),
        experience.to_learn(),
        (slot, first_empty),
    ) {
        return;
    }
    plus.glowing = false;
    let level = experience.level;
    let spent = if experience.attribute_points > 0 && i <= 5 && attributes.0 {
        base.0.raise_attribute(slot, &mut experience.0)
    } else if !learning.0 {
        if attributes.0 {
            false
        } else if base.skills.get(slot).is_some_and(|&skill| skill != 0)
            && experience.skill_points > 0
        {
            base.0.raise_skill(slot, level, &mut experience.0)
        } else {
            if experience.to_learn() > 0 {
                learning.0 = true;
            }
            false
        }
    } else if !attributes.0 {
        learning.0 = false;
        base.learnable_now(rules.offered())
            .get(slot)
            .is_some_and(|&skill| base.0.learn(skill, &mut experience.0))
    } else {
        false
    };
    if !spent {
        return;
    }
    info!(
        "statistics: a point spent: attributes {:?}, skills {:?} at {:?}, points left {} and {}, \
         {} to learn",
        base.extras,
        base.skills,
        base.levels,
        experience.attribute_points,
        experience.skill_points,
        experience.to_learn()
    );
    refit(
        level,
        &rules,
        (&base, holding, effects, saddle),
        (&mut combat, &mut regenerates, &mut health),
        (arts.as_deref_mut(), hero.as_deref_mut()),
    );
}

/// A skill slot that holds a skill, as `skills` lists it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SkillSlot {
    /// The slot, from 0.
    pub slot: usize,
    /// The skill it holds.
    pub skill: u8,
    /// Its base, at least 1.
    pub base: u8,
    /// The items' bonus to it.
    pub bonus: u8,
}

/// The hero's skills as the console's `skills` lists them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SkillsListed {
    /// The slots that hold a skill, in their order.
    pub slots: Vec<SkillSlot>,
    /// The skill points to spend.
    pub points: u32,
    /// The skills still to learn.
    pub to_learn: u32,
}

impl SkillsListed {
    /// Its lines, as the original's driver answers its `skills`: a slot a line, then the points
    /// and the skills to learn.
    pub fn lines(&self) -> Vec<String> {
        let mut lines: Vec<String> = self
            .slots
            .iter()
            .map(|slot| {
                let bonus = match slot.bonus {
                    0 => String::new(),
                    bonus => format!("+{bonus}"),
                };
                format!(
                    "slot {}: skill {} base {}{bonus}",
                    slot.slot, slot.skill, slot.base
                )
            })
            .collect();
        lines.push(format!(
            "skill points {}, skills to learn {}",
            self.points, self.to_learn
        ));
        lines
    }

    /// Its JSON, of the values of its lines ([`Self::lines`]).
    pub fn json(&self) -> serde_json::Value {
        let slots: Vec<serde_json::Value> = self
            .slots
            .iter()
            .map(|slot| {
                serde_json::json!({
                    "slot": slot.slot,
                    "skill": slot.skill,
                    "base": slot.base,
                    "bonus": slot.bonus,
                })
            })
            .collect();
        serde_json::json!({
            "skills": slots,
            "points": self.points,
            "to_learn": self.to_learn,
        })
    }
}

/// A change requested by the console's `skills` command before listing slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SkillsChange {
    /// Learns `skill` into the first empty slot (or raises it) to at least `base`.
    Learn(u8, u8),
    /// Clears all learned skill slots on the hero.
    Clear,
}

/// The console's `skills` (#1925), as the original's driver answers it: the hero's skill slots
/// that hold one, each one's skill, base and the items' bonus, then its skill points and skills
/// to learn; with `change`, either teaches a skill (`Base::give_skill`) or clears all learned
/// skills, then recomputes the hero's values.
pub(crate) fn skills_command(
    world: &mut World,
    change: Option<SkillsChange>,
) -> Result<SkillsListed, String> {
    let mut state = bevy::ecs::system::SystemState::<(
        Option<ResMut<Experience>>,
        Option<Res<Rules>>,
        Option<ResMut<HeroArts>>,
        Option<ResMut<Hero>>,
        Query<
            (
                &mut Base,
                Option<&Holding>,
                Option<&Effects>,
                &mut Combat,
                &mut Regenerates,
                &mut Health,
                Option<&crate::riding::Saddle>,
            ),
            With<Body>,
        >,
    )>::new(world);
    let (experience, rules, mut arts, mut hero, mut heroes) = state
        .get_mut(world)
        .map_err(|error| format!("the hero's values: {error}"))?;
    let (Some(mut experience), Some(rules)) = (experience, rules) else {
        return Err("no game is played".into());
    };
    let (mut base, holding, effects, mut combat, mut regenerates, mut health, saddle) =
        heroes.iter_mut().next().ok_or("no hero")?;
    let mut changed = false;
    match change {
        Some(SkillsChange::Learn(skill, at)) => {
            if !base.0.give_skill(skill, at, &mut experience.0) {
                return Err(format!("no empty skill slot for the skill {skill}"));
            }
            changed = true;
        }
        Some(SkillsChange::Clear) => {
            base.0.skills = [0; opensacred_rules::fight::SLOTS];
            base.0.levels = [0; opensacred_rules::fight::SLOTS];
            experience.0 = experience.0.holding(&base.0);
            changed = true;
        }
        None => {}
    }
    if changed {
        refit(
            experience.level,
            &rules,
            (&base, holding, effects, saddle),
            (&mut combat, &mut regenerates, &mut health),
            (arts.as_deref_mut(), hero.as_deref_mut()),
        );
    }
    let holds = holding.map(|holding| holding.0.clone()).unwrap_or_default();
    let bonuses = opensacred_rules::fight::skill_bonuses(&base, experience.level, &holds);
    let slots = (0..opensacred_rules::fight::SLOTS)
        .filter(|&slot| base.skills[slot] != 0)
        .map(|slot| SkillSlot {
            slot,
            skill: base.skills[slot],
            base: base.levels[slot].max(1),
            bonus: bonuses[slot],
        })
        .collect();
    Ok(SkillsListed {
        slots,
        points: experience.skill_points,
        to_learn: experience.to_learn(),
    })
}

/// Formatted tooltip content of a skill as the statistics window displays it (the `tooltip skill`
/// command, #7215).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SkillTooltip {
    /// Skill id (`1..=33`).
    pub skill: u8,
    /// Localized skill name (`global.res` key `9399 + skill`).
    pub name: String,
    /// Localized skill description (`global.res` key `9499 + skill`).
    pub description: String,
    /// Skill level evaluated for [`Self::current`].
    pub level: u32,
    /// Effect lines at [`Self::level`].
    pub current: Vec<String>,
    /// Effect lines at `level + 1` (empty at cap 255).
    pub next: Vec<String>,
    /// Localized heading for the current-level block (`{name} - {1070}: {level}`).
    pub heading: String,
    /// Localized heading for the next-level block (`{1072}:`), if `level < 255`.
    pub next_heading: Option<String>,
}

/// Builds the statistics window's description and level-effects lines for `skill` at `level` (or
/// the hero's current total level of `skill`, falling back to `1` when unheld; #7215).
pub(crate) fn skill_tooltip_for_world(
    world: &mut World,
    skill: u8,
    level: Option<u32>,
) -> Result<SkillTooltip, String> {
    let mut state = bevy::ecs::system::SystemState::<(
        Option<Res<Texts>>,
        Option<Res<Experience>>,
        Option<Res<Rules>>,
        Option<Res<HeroArts>>,
        Query<Option<&Holding>, With<Body>>,
    )>::new(world);
    let (texts, experience, rules, arts, heroes) = state.get(world).map_err(|e| e.to_string())?;
    let (Some(experience), Some(rules)) = (experience, rules) else {
        return Err("no game is played".into());
    };
    let shield = heroes
        .iter()
        .next()
        .flatten()
        .is_some_and(|holding| holding.0.shield);
    let at = level.unwrap_or_else(|| {
        arts.as_deref()
            .and_then(|arts| {
                arts.skills
                    .iter()
                    .find(|&&(id, _)| id == skill)
                    .map(|&(_, lvl)| lvl)
            })
            .unwrap_or(1)
    });
    let text = |name: &str| {
        texts
            .as_deref()
            .and_then(|texts| texts.named(name))
            .or_else(|| crate::own_texts::get(name))
            .unwrap_or_default()
            .to_owned()
    };
    let shown = |name: &str| {
        texts
            .as_deref()
            .and_then(|texts| texts.named(name))
            .map_or_else(String::new, crate::talk::shown_text)
    };
    let id = u32::from(skill);
    let name = shown(&(9399 + id).to_string());
    let description = shown(&(9499 + id).to_string());
    let format_effect = |effect: EffectLine| match effect {
        EffectLine::Text(name) => text(&name),
        EffectLine::Value(names, value) => {
            let mut parts: Vec<String> = names.iter().map(|name| text(name)).collect();
            parts.push(value);
            parts.join(" ")
        }
        EffectLine::Colon(name, value) => format!("{}: {value}", text(&name)),
    };
    let lines_at = |lvl: u32| {
        opensacred_rules::fight::skill_effects(skill, lvl, experience.level, shield, &rules.0)
            .into_iter()
            .map(format_effect)
            .collect::<Vec<_>>()
    };
    let heading = format!("{name} - {}: {at}", text("1070"));
    let current = lines_at(at);
    let (next_heading, next) = if at < 255 {
        (Some(format!("{}:", text("1072"))), lines_at(at + 1))
    } else {
        (None, Vec::new())
    };
    Ok(SkillTooltip {
        skill,
        name,
        description,
        level: at,
        current,
        next,
        heading,
        next_heading,
    })
}

/// The learning mode left as the window shows (`0x6A5FA0`), and the lists back at their first
/// rows ([`Scroll`]).
fn leave_learning(
    shown: Option<Res<Shown>>,
    mut learning: ResMut<Learning>,
    mut scroll: ResMut<Scroll>,
) {
    if shown.is_some_and(|shown| shown.is_changed() && shown.0) {
        learning.0 = false;
        *scroll = Scroll::default();
    }
}

/// A left click on the header bar turns the upper panel between the skills and the attributes
/// (its flag `0x10`, `0x72B560`; docs/decisions/interface.md, "Header bar toggled by left click
/// alone"), with the bar's click.
fn toggle(
    buttons: Res<ButtonInput<MouseButton>>,
    (shown, modals): (Option<Res<Shown>>, crate::inventory::Modals),
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    mut attributes: ResMut<Attributes>,
    mut sounds: MessageWriter<crate::sfx::Play>,
) {
    if modals.blocks()
        || !shown.is_some_and(|shown| shown.0)
        || !buttons.just_pressed(MouseButton::Left)
    {
        return;
    }
    let Some(at) = screen_point(&pointer, &ui_scale, &windows) else {
        return;
    };
    let header = Rect::from_corners(WINDOW.min + HEADER.min, WINDOW.min + HEADER.max);
    if header.contains(at) {
        attributes.0 = !attributes.0;
        crate::inventory::play(&mut sounds, crate::inventory::CLICK);
    }
}

/// The close button's rectangle on the original's screen, which stands out of the window's right
/// edge (#1593).
pub(crate) fn close_button(images: &UiImages) -> Rect {
    let corner = WINDOW.min + CLOSE.1;
    Rect::from_corners(corner, corner + images.size(CLOSE.0))
}

/// A left click on the close button (`UI_STAT_BTN_BASE`, `cCommand_onInvClose`, `0x756870`)
/// closes the inventory's windows, with the button's click alone (seen, #1767).
fn close(
    buttons: Res<ButtonInput<MouseButton>>,
    shown: Option<ResMut<Shown>>,
    modals: crate::inventory::Modals,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    images: Res<UiImages>,
    mut sounds: MessageWriter<crate::sfx::Play>,
) {
    let Some(mut shown) = shown.filter(|shown| shown.0) else {
        return;
    };
    if modals.blocks() || !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let button = close_button(&images);
    if screen_point(&pointer, &ui_scale, &windows).is_some_and(|at| button.contains(at)) {
        shown.0 = false;
        crate::inventory::play(&mut sounds, crate::inventory::CLICK);
    }
}

/// The rectangle on the original's screen of a click that drops gold (`0x6A6110`), within the
/// window its last row from x 723: the gold's line.
const GOLD_LINE: Rect = Rect {
    min: Vec2::new(723.0, 368.0),
    max: Vec2::new(1567.0, 753.0),
};
/// How far the dropped gold flies along either axis of the ground, `20 + R(0, 30)` to either side
/// (`0x4AEBD0`).
const GOLD_THROW: (u32, u32) = (20, 31);

/// A left click on the gold's line drops gold (`0x6A6110`): all of the hero's below 1,000, else a
/// tenth, none below 10 ([`opensacred_rules::inventory::gold_to_drop`]), taken from the hero and
/// thrown from it to 20 to 50 units off along each axis of the ground, each to either side at
/// random, in the pile of its amount (`0x4AEBD0`, [`opensacred_rules::drops::gold_pile`]).
fn drop_gold(
    mut commands: Commands,
    buttons: Res<ButtonInput<MouseButton>>,
    (shown, modals): (Option<Res<Shown>>, crate::inventory::Modals),
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    mut pack: ResMut<Pack>,
    heroes: Query<(&Transform, &Body)>,
    (assets, tables, mut dice): (
        Res<AssetServer>,
        Option<Res<crate::drops::Tables>>,
        ResMut<crate::drops::Dice>,
    ),
) {
    if modals.blocks()
        || !shown.is_some_and(|shown| shown.0)
        || !buttons.just_pressed(MouseButton::Left)
    {
        return;
    }
    let Some(at) = screen_point(&pointer, &ui_scale, &windows) else {
        return;
    };
    if !WINDOW.contains(at) || !GOLD_LINE.contains(at) {
        return;
    }
    // Not followed (#6662): clicking the gold line drops no gold while UI_WND_TRADE shows
    // (0x6A6110, 0x75AA30).
    // Not followed (#6668): in hardcore mode (0x182EE50) after a death (0x4246F0 != 0), ignore
    // inventory, equipment, gold-line and weapon-set clicks (0x6C01E7, 0x6B6B4D, 0x6A629E,
    // 0x6E1E0C).
    let amount = opensacred_rules::inventory::gold_to_drop(pack.gold);
    let (Some(tables), Some((transform, body))) = (tables, heroes.iter().next()) else {
        return;
    };
    if amount == 0 {
        return;
    }
    let dropped = opensacred_rules::drops::gold_pile(amount);
    pack.add_gold(-i64::from(amount));
    let mut off = || {
        let far = GOLD_THROW.0 + dice.0.below(GOLD_THROW.1);
        let far = f32::from(u16::try_from(far).unwrap_or(u16::MAX));
        if dice.0.below(2) == 0 { far } else { -far }
    };
    let from = transform.translation;
    let to = from + Vec3::new(off(), 0.0, off());
    info!(
        "statistics: {amount} gold dropped of {}",
        pack.gold + amount
    );
    crate::drops::throw_to(
        &mut commands,
        (&assets, &tables),
        (from, to, body.level()),
        dropped,
    );
}

/// The statistics window.
pub struct StatisticsPlugin;

impl Plugin for StatisticsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Attributes>()
            .init_resource::<Learning>()
            .init_resource::<Scroll>()
            .init_resource::<Tally>()
            .init_resource::<Kills>()
            .init_resource::<History>()
            .init_resource::<Wins>()
            .add_systems(OnEnter(AppState::InGame), start)
            .add_systems(
                Update,
                count_wins
                    .after(crate::talk::popups)
                    .before(crate::talk::notices)
                    .in_set(crate::frame::Playing),
            )
            .add_systems(
                Update,
                (
                    (
                        leave_learning,
                        close.in_set(crate::frame::Unpaused),
                        toggle
                            .in_set(crate::frame::Unpaused)
                            .run_if(crate::cinema::free),
                        spend
                            .in_set(crate::frame::Unpaused)
                            .run_if(crate::cinema::free),
                        drop_gold.in_set(crate::frame::Unpaused),
                        show,
                    )
                        .chain(),
                    play.in_set(crate::frame::Playing),
                )
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_only_change_detects_in_place_updates() {
        let was = Sheet {
            health: (50, 100),
            ..Sheet::default()
        };
        let mut now = was.clone();
        assert!(!health_only_change(&was, &now));
        now.health = (51, 100);
        assert!(health_only_change(&was, &now));
        // Another field changing requires a full rebuild.
        now.gold = 10;
        assert!(!health_only_change(&was, &now));
        // Hidden lower panel (effects or description shown) requires a full rebuild.
        let mut described = was.clone();
        described.health = (51, 100);
        described.description = Some(("Skill".into(), "Text".into()));
        assert!(!health_only_change(&was, &described));
    }

    #[test]
    fn the_skills_print_as_the_original_drivers_and_give_the_same_values_as_json() {
        let listed = SkillsListed {
            slots: vec![
                SkillSlot {
                    slot: 0,
                    skill: 4,
                    base: 3,
                    bonus: 0,
                },
                SkillSlot {
                    slot: 2,
                    skill: 14,
                    base: 1,
                    bonus: 5,
                },
            ],
            points: 6,
            to_learn: 1,
        };
        assert_eq!(
            listed.lines(),
            [
                "slot 0: skill 4 base 3",
                "slot 2: skill 14 base 1+5",
                "skill points 6, skills to learn 1"
            ]
        );
        assert_eq!(
            listed.json(),
            serde_json::json!({
                "skills": [
                    { "slot": 0, "skill": 4, "base": 3, "bonus": 0 },
                    { "slot": 2, "skill": 14, "base": 1, "bonus": 5 },
                ],
                "points": 6,
                "to_learn": 1,
            })
        );
    }

    #[test]
    fn a_win_counts_on_its_difficulty_up_to_254_and_the_scripts_mode_27_gives_one() {
        use opensacred_rules::drops::Difficulty;
        // The mode 27 is taken and counted on the game's difficulty; the others stay.
        let mut app = App::new();
        app.insert_resource(crate::scripts::Infos(vec![
            (WIN, String::new()),
            (1, "res:1".to_owned()),
        ]))
        .insert_resource(crate::game::Difficulty(Difficulty::Gold))
        .init_resource::<Wins>()
        .add_systems(Update, count_wins);
        app.update();
        assert_eq!(app.world().resource::<Wins>().0.0, [0, 0, 1, 0, 0]);
        assert_eq!(
            app.world().resource::<crate::scripts::Infos>().0,
            [(1, "res:1".to_owned())]
        );
    }

    #[test]
    fn the_mouse_finds_its_line_or_row() {
        let sheet = Sheet {
            skills: vec![("a".into(), 3, 3), ("b".into(), 1, 1)],
            ..Sheet::default()
        };
        let at = |x: f32, y: f32| hover_at(Vec2::new(x, y), &sheet);
        // The lower panel's lines, their zones' edges in.
        assert_eq!(at(2.0, 222.0), Hover::Block(Block::C));
        assert_eq!(at(248.0, 305.0), Hover::Block(Block::D));
        assert_eq!(at(100.0, 306.0), Hover::Block(Block::E));
        assert_eq!(at(100.0, 346.0), Hover::Block(Block::F));
        assert_eq!(at(100.0, 366.0), Hover::Block(Block::G));
        assert_eq!(at(1.0, 300.0), Hover::None);
        // The skills' names and levels, the second slot's at 88.
        assert_eq!(at(20.0, 70.0), Hover::SkillName(0));
        assert_eq!(at(200.0, 90.0), Hover::SkillLevel(1));
        assert_eq!(at(200.0, 120.0), Hover::None);
        // A hovered line lights the upper panel and itself.
        assert_eq!(
            fills(Hover::Block(Block::E), &sheet),
            [UPPER_FILL, Rect::new(3.0, 307.0, 254.0, 326.0)]
        );
        assert_eq!(
            fills(Hover::SkillLevel(1), &sheet),
            [Rect::new(189.0, 90.0, 230.0, 107.0)]
        );
        let attributes = Sheet {
            attributes: true,
            attribute_rows: vec![("s".into(), 10, false); 6],
            ..Sheet::default()
        };
        assert_eq!(
            hover_at(Vec2::new(200.0, 86.0), &attributes),
            Hover::Attribute(1)
        );
        assert_eq!(hover_at(Vec2::new(240.0, 86.0), &attributes), Hover::None);
    }

    #[test]
    fn a_list_longer_than_the_panel_scrolls_a_row_a_notch_its_rows_and_pluses_with_it() {
        // Fifteen slots held and a skill to learn: sixteen rows, eight shown.
        let mut sheet = Sheet {
            skills: vec![("a".into(), 1, 1); 15],
            to_learn: 1,
            candidates: vec!["c".into(); 10],
            ..Sheet::default()
        };
        assert_eq!(list_rows(&sheet), (16, 10));
        let skills = |skills| Scroll {
            skills,
            learning: 0,
        };
        let down = |sheet: &Sheet, notches: usize| {
            (0..notches).fold(Scroll::default(), |scroll, _| {
                scrolled(sheet, scroll, Some(-1.0))
            })
        };
        assert_eq!(down(&sheet, 3), skills(3));
        assert_eq!(down(&sheet, 20), skills(8));
        assert_eq!(scrolled(&sheet, skills(8), Some(1.0)), skills(7));
        assert_eq!(
            scrolled(&sheet, Scroll::default(), Some(1.0)),
            Scroll::default()
        );
        // Off the panel, or with no notch, the rows stay, each kept to where its list's last
        // row shows.
        assert_eq!(scrolled(&sheet, skills(5), None), skills(5));
        let beyond = Scroll {
            skills: 12,
            learning: 9,
        };
        let kept = Scroll {
            skills: 8,
            learning: 2,
        };
        assert_eq!(scrolled(&sheet, beyond, Some(0.0)), kept);
        // The attributes' list does not scroll; the learning mode scrolls its own list.
        sheet.attributes = true;
        assert_eq!(scrolled(&sheet, skills(5), Some(-1.0)), skills(5));
        sheet.attributes = false;
        sheet.learning = true;
        let learning = Scroll {
            skills: 5,
            learning: 1,
        };
        assert_eq!(scrolled(&sheet, skills(5), Some(-1.0)), learning);
        // The base's eight slots, all held, do not scroll.
        let eight = Sheet {
            skills: vec![("a".into(), 1, 1); 8],
            ..Sheet::default()
        };
        assert_eq!(
            scrolled(&eight, Scroll::default(), Some(-1.0)),
            Scroll::default()
        );
        // Scrolled by three, the first row shown is the fourth slot's, its fill at the first
        // row's place, and the last shown the eleventh's.
        sheet.learning = false;
        sheet.first = skills(3);
        assert_eq!(hover_at(Vec2::new(20.0, 70.0), &sheet), Hover::SkillName(3));
        assert_eq!(
            hover_at(Vec2::new(200.0, 90.0), &sheet),
            Hover::SkillLevel(4)
        );
        assert_eq!(
            fills(Hover::SkillLevel(4), &sheet),
            [Rect::new(189.0, 90.0, 230.0, 107.0)]
        );
        assert_eq!(
            hover_at(Vec2::new(20.0, 202.0), &sheet),
            Hover::SkillName(10)
        );
        sheet.learning = true;
        sheet.first = Scroll {
            skills: 0,
            learning: 2,
        };
        assert_eq!(hover_at(Vec2::new(20.0, 68.0), &sheet), Hover::Learn(2));
        assert_eq!(
            fills(Hover::Learn(2), &sheet),
            [Rect::new(6.0, 67.0, 228.0, 91.0)]
        );
        // Every row's "+", the first empty slot's beyond the eighth too, each shown at its
        // place among the rows shown.
        let pluses: Vec<u8> = (0..15).collect();
        assert_eq!(pluses_of((0, 1, 0), (15, 3), (false, false)), pluses);
        assert_eq!(pluses_of((0, 0, 1), (15, 3), (false, false)), [15]);
        assert_eq!(shown_pluses(&[15], 8), [7]);
        assert_eq!(shown_pluses(&[0, 1, 2, 3, 10, 11, 15], 3), [0, 7]);
    }

    #[test]
    fn the_selected_arts_line_raises_its_totals_and_its_panel_its_kinds() {
        // A single-element weapon art: exact line equals panel total, zero kinds stay None (`-`).
        let weapon = art_values([[10.0, 18.0], [0.0; 2], [0.0; 2], [0.0; 2]], 0.0, 25);
        assert_eq!(weapon.line, (10, 18));
        assert_eq!(weapon.rows, [Some((10, 18)), None, None, None]);
        assert_eq!(weapon.total, Some((10, 18)));
        assert_eq!(weapon.shares, [255, 0, 0, 0]);
        assert_eq!(weapon.bonus, 25);
        assert!(weapon.icons);
        // A spell's: its kinds of no damage `-`, its line equals the sum of its rows.
        let spell = art_values([[57.0, 57.0], [0.0; 2], [22.0, 22.0], [0.0; 2]], 0.0, 40);
        assert_eq!(spell.line, (79, 79));
        assert_eq!(spell.rows, [Some((57, 57)), None, Some((22, 22)), None]);
        assert_eq!(spell.shares, [255, 0, 98, 0]);
        // Zero-damage art: `0-0` on the line, `-` in the panel, no element icons lit.
        let none = art_values([[0.0; 2]; 4], 10.0, 0);
        assert_eq!((none.line, none.total, none.shares), ((0, 0), None, [0; 4]));
        // The survival bonus's share of the damage, as the fight takes it, on the line and the
        // panel alike (#1761): a curve of 20 raises by 10.
        let raised = art_values([[100.0, 100.0], [0.0; 2], [0.0; 2], [0.0; 2]], 10.0, 0);
        assert_eq!(raised.line, (110, 110));
        assert_eq!(raised.rows[0], Some((110, 110)));
        // Icons hide at 10,000 and above.
        let huge = art_values([[10_000.0, 10_000.0], [0.0; 2], [0.0; 2], [0.0; 2]], 0.0, 0);
        assert!(!huge.icons);
    }

    #[test]
    fn active_art_maps_forms_1013_skips_survival_and_spells_use_spell_bonus() {
        // Daemon Poison Form (1099): inactive stays 1099, active maps to Poison Ring 1101.
        let daemon_arts = HeroArts {
            kind: 9,
            ..default()
        };
        let mut effects = Effects::default();
        assert_eq!(
            active_art(&daemon_arts, Some(1099), Some(&effects)),
            Some(1099)
        );
        effects.add(
            opensacred_rules::fight::Effect {
                art: 1099,
                ..opensacred_rules::fight::Effect::new(opensacred_rules::arts::DAEMON_FORM, 0.0)
            },
            60.0,
        );
        assert_eq!(
            active_art(&daemon_arts, Some(1099), Some(&effects)),
            Some(1101)
        );
        // Vampiress by night (7) maps day art 1073 to night art 1038.
        let vamp_arts = HeroArts {
            kind: 7,
            ..default()
        };
        assert_eq!(active_art(&vamp_arts, Some(1073), None), Some(1038));

        // Hurled Weapon 1013 takes no survival bonus; other arts do.
        assert_eq!(art_survival_share(Some(1013), 120, 10.0, 0.5), 0.0);
        assert!(art_survival_share(Some(1001), 120, 10.0, 0.5) > 0.0);

        // Spell damage bonus reflects `Combat::spells`, not `Combat::multipliers`.
        assert_eq!(
            spell_damage_bonus(
                [[0.0; 2], [150.0, 150.0], [0.0; 2], [0.0; 2]],
                [1.0, 1.5, 1.0, 1.0],
            ),
            50
        );
        assert_eq!(spell_damage_bonus([[0.0; 2]; 4], [1.0, 1.5, 1.0, 1.0]), 0);
    }

    #[test]
    fn skill_effects_panel_omits_next_level_at_cap_255() {
        let texts = Texts::of(&format!(
            "{} = Level\n{} = Next level\n",
            opensacred_data::text::message("1070"),
            opensacred_data::text::message("1072"),
        ));
        let rules = Rules::default();
        let make_sheet = |level: u32| Sheet {
            level: 50,
            skills: vec![("Weapon Lore".into(), level, level)],
            skill_ids: vec![2],
            hover: Hover::SkillLevel(0),
            ..Sheet::default()
        };
        let below = effects(&texts, &make_sheet(254), &rules).unwrap();
        assert!(
            below.iter().any(|(line, _)| line == "Next level:"),
            "{below:?}"
        );
        let at_cap = effects(&texts, &make_sheet(255), &rules).unwrap();
        assert!(
            !at_cap.iter().any(|(line, _)| line == "Next level:"),
            "{at_cap:?}"
        );
    }

    #[test]
    fn the_statistics_art_damage_of_1013_passes_the_hurled_damages() {
        // docs/decisions/arts.md, "Arts' tooltips' numbers from their code": `art_damage` forwards
        // `Thrown` to `window_damage` so 1013 takes the hurled weapon's damages rather than the
        // strike's `combat.damage`.
        let rules = Rules::default();
        let mut combat = Combat(opensacred_rules::fight::combat_with(
            &opensacred_rules::fight::Base::default(),
            4,
            Default::default(),
            &[],
            &[],
            &rules,
        ));
        combat.0.damage = [[99.0, 99.0]; 4];
        combat.0.attributes = [10.0; 6];
        let mut tables = opensacred_data::tables::Arts::default();
        tables.weapon_arts.push(opensacred_data::tables::WeaponArt {
            id: 1013,
            name: 0,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            value_3c: 0,
            regeneration: [4.0, 0.5],
            distance: 0,
            launch: 1,
            factor: [1.2, 0.1],
            value_58: [0.0; 2],
            value_60: [0; 2],
            value_68: [0; 2],
            classes: 2,
            flags: 0,
        });
        let mut arts = HeroArts {
            kind: 2,
            tables: std::sync::Arc::new(tables),
            ..default()
        };
        arts.learn(1013, 1).unwrap();
        let hurled = [[8.0, 12.0], [0.0, 0.0], [0.0, 0.0], [2.0, 4.0]];
        let thrown = crate::tooltip::art::Thrown {
            strike: Some(combat.damage),
            hurled: Some(hurled),
        };
        let damage = art_damage(
            (&arts, Some(1013)),
            (&combat, None, [0; 6]),
            (false, thrown),
            4,
            &rules,
        );
        let factor = rules.glance_factor(&[], 10.0) * f64::from(1.2_f32 + 0.1_f32);
        let expected = hurled.map(|ends| ends.map(|e| factor * f64::from(e)));
        assert_eq!(damage, Some(expected));
    }

    #[test]
    fn dwarf_gun_art_damage_does_not_remap_1078_or_1079_to_bow_arts() {
        // docs/decisions/arts.md, "Dwarf gun arts keep their own tooltips": holding a pistol/musket
        // (`ranged: true, gun: true`) keeps 1078 and 1079 on their own records in `art_damage`.
        let rules = Rules::default();
        let mut combat = Combat(opensacred_rules::fight::combat_with(
            &opensacred_rules::fight::Base {
                id: 8,
                ..opensacred_rules::fight::Base::default()
            },
            10,
            Default::default(),
            &[],
            &[],
            &rules,
        ));
        combat.0.damage = [[100.0, 100.0], [0.0, 0.0], [0.0, 0.0], [0.0, 0.0]];
        let art_rec = |id, factor| opensacred_data::tables::WeaponArt {
            id,
            name: 0,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            value_3c: 0,
            regeneration: [5.0, 3.0],
            distance: 130,
            launch: 1,
            factor,
            value_58: [0.0; 2],
            value_60: [160, 20],
            value_68: [0; 2],
            classes: 1 << 22,
            flags: 1,
        };
        let tables = opensacred_data::tables::Arts {
            spells: Vec::new(),
            weapon_arts: vec![
                art_rec(1078, [0.8, 0.1]),
                art_rec(1079, [1.4, 0.2]),
                art_rec(1061, [0.7, 0.05]),
                art_rec(1062, [1.2, 0.1]),
            ],
        };
        let mut arts = HeroArts {
            kind: 8,
            tables: std::sync::Arc::new(tables),
            ..default()
        };
        arts.learn(1078, 1).unwrap();
        arts.learn(1079, 1).unwrap();
        let gun = Holding(opensacred_rules::fight::Holds {
            ranged: true,
            gun: true,
            ..opensacred_rules::fight::Holds::default()
        });
        let d_1078 = art_damage(
            (&arts, Some(1078)),
            (&combat, Some(&gun), [0; 6]),
            (false, crate::tooltip::art::Thrown::default()),
            10,
            &rules,
        )
        .unwrap();
        let d_1079 = art_damage(
            (&arts, Some(1079)),
            (&combat, Some(&gun), [0; 6]),
            (false, crate::tooltip::art::Thrown::default()),
            10,
            &rules,
        )
        .unwrap();
        // Level 1: 1078 factor = 0.9 -> 90.0 (not 1061's 0.75 -> 75.0);
        // 1079 factor = 1.6 -> 160.0 (not 1062's 1.3 -> 130.0).
        assert!((d_1078[0][0] - 90.0).abs() < 1e-4, "{d_1078:?}");
        assert!((d_1079[0][0] - 160.0).abs() < 1e-4, "{d_1079:?}");
    }

    #[test]
    fn a_hovered_row_describes_its_skill_or_attribute() {
        let ftl: String = [
            ("9413", "Magic Lore"),
            ("9513", "About magic"),
            ("9410", "Concentration"),
            ("9510", "About concentration"),
            ("1090", "Strength"),
            ("UI_ATTRIB_STRENGTH", "About strength"),
        ]
        .iter()
        .map(|(name, text)| format!("{} = {text}\n", opensacred_data::text::message(name)))
        .collect();
        let texts = Texts::of(&ftl);
        let sheet = |hover| Sheet {
            hover,
            skill_ids: vec![14, 13],
            candidate_ids: vec![12, 11],
            ..Sheet::default()
        };
        let pair = |name: &str, text: &str| Some((name.to_owned(), text.to_owned()));
        assert_eq!(
            description(&texts, &sheet(Hover::SkillName(0))),
            pair("Magic Lore", "About magic")
        );
        assert_eq!(
            description(&texts, &sheet(Hover::Learn(1))),
            pair("Concentration", "About concentration")
        );
        assert_eq!(
            description(&texts, &sheet(Hover::Attribute(0))),
            pair("Strength", "About strength")
        );
        // A skill's level has no description, its effects a panel of their own (#1715), nor has
        // a row past the list.
        assert_eq!(description(&texts, &sheet(Hover::SkillLevel(1))), None);
        assert_eq!(description(&texts, &sheet(Hover::SkillName(5))), None);
    }

    #[test]
    fn a_hovered_description_expands_n_tags_and_strips_colours() {
        let ftl: String = [
            ("9420", "Trading"),
            ("9520", "First part.<n>Second part."),
            ("1095", "Charisma"),
            ("UI_ATTRIB_CHARISMA", "<color=FFFFFF80>Line one<n>Line two"),
        ]
        .iter()
        .map(|(name, text)| format!("{} = {text}\n", opensacred_data::text::message(name)))
        .collect();
        let texts = Texts::of(&ftl);
        let sheet = |hover| Sheet {
            hover,
            skill_ids: vec![21],
            candidate_ids: vec![21],
            ..Sheet::default()
        };
        assert_eq!(
            description(&texts, &sheet(Hover::SkillName(0))),
            Some(("Trading".to_owned(), "First part.\nSecond part.".to_owned()))
        );
        assert_eq!(
            description(&texts, &sheet(Hover::Learn(0))),
            Some(("Trading".to_owned(), "First part.\nSecond part.".to_owned()))
        );
        assert_eq!(
            description(&texts, &sheet(Hover::Attribute(5))),
            Some(("Charisma".to_owned(), "Line one\nLine two".to_owned()))
        );
    }

    #[test]
    fn bonus_percent_computes_raised_over_plain() {
        // The bonus of a multiplier of 1.5 on one kind and 1 on another of the same own value.
        assert_eq!(bonus(20.0, 25.0), 25);
        assert_eq!(bonus(0.0, 5.0), 0);
        assert_eq!(bonus(20.0, 19.9), 0);
    }

    #[test]
    fn new_game_clears_statistics_resources() {
        let mut kills = Kills::default();
        kills.record(
            Foe {
                creature: 40,
                level: 4,
                ..Foe::default()
            },
            (60, 40),
        );
        // Starting a new game clears the kills, and with them the last foe.
        let mut world = World::new();
        world.insert_resource(Tally(opensacred_rules::statistics::Tally {
            kills: 2,
            rises: 1,
            played: 12.0,
        }));
        world.insert_resource(kills);
        world.init_resource::<History>();
        world.init_resource::<Wins>();
        world.run_system_cached(start).unwrap();
        assert_eq!(world.resource::<Kills>().last_foe(), None);
        assert_eq!(world.resource::<Tally>().kills, 0);
    }

    #[test]
    fn the_survival_bonus_grows_with_the_minutes_played() {
        let survival = opensacred_rules::fight::survival;
        assert!(survival(0).abs() < 1e-9);
        assert!(survival(1).abs() < 1e-9);
        assert!((survival(121) - 50.0).abs() < 1e-9);
        // A damage of 30 after 121 minutes: the fight's half of 50, 30·25·0.01 + 30 + 0.5;
        // with set 28 whole on bronze 10 more, and doubled when `LongivityCombatFactor = 1.0`.
        let default = opensacred_rules::fight::LONGEVITY;
        assert_eq!(raised(30.0, survival_share(121, 0.0, default)), 38);
        assert_eq!(raised(30.0, survival_share(121, 10.0, default)), 41);
        assert_eq!(raised(30.0, survival_share(121, 0.0, 1.0)), 45);
        assert_eq!(raised(30.0, 0.0), 30);
    }

    #[test]
    fn the_pluses_follow_the_points_and_the_list() {
        let rules = opensacred_rules::fight::Rules::default();
        let mut experience = opensacred_rules::fight::Experience::default();
        assert!(pluses(&experience, (2, 6), (false, false)).is_empty());
        // Level 3: attribute points, skill points and a skill to learn.
        experience.add(1200, &rules);
        assert_eq!(
            pluses(&experience, (2, 6), (true, false)),
            [0, 1, 2, 3, 4, 5]
        );
        assert_eq!(pluses(&experience, (2, 6), (false, false)), [0, 1, 2]);
        assert_eq!(
            pluses(&experience, (2, 6), (false, true)),
            [0, 1, 2, 3, 4, 5]
        );
        experience.attribute_points = 0;
        assert!(pluses(&experience, (2, 6), (true, false)).is_empty());
        // Its points spent, the first empty slot's "+" alone while the skill waits to be learnt
        // (`0x6A9EFE`), and its click alone taken.
        experience.skill_points = 0;
        assert_eq!(pluses(&experience, (2, 6), (false, false)), [2]);
        let taken = |row| takes_click((false, false, false), 1, (row, Some(2)));
        assert_eq!((taken(0), taken(1), taken(2)), (false, false, true));
        assert!(!takes_click((false, false, true), 1, (2, Some(2))));
        assert!(!takes_click((false, false, false), 0, (2, Some(2))));
        assert!(takes_click((true, false, false), 0, (0, Some(2))));
        // A new hero holds none, its "+" 0 open to the learning mode at the level 1.
        let new = opensacred_rules::fight::Experience::starting(rules.skills());
        assert_eq!(pluses(&new, (0, 8), (false, false)), [0]);
        assert_eq!(
            pluses(&new, (0, 8), (false, true)),
            [0, 1, 2, 3, 4, 5, 6, 7]
        );
    }

    #[test]
    fn the_effects_panel_takes_font_7_when_height_or_width_exceeds_the_panel() {
        // Up to 7 lines and at most the lower panel's width stay in font 1 (`FONT_1_HEIGHT = 20`).
        assert_eq!(effects_small(4, Some(200.0)), Some(false));
        assert_eq!(effects_small(7, Some(EFFECTS_MAX_WIDTH)), Some(false));
        assert_eq!(effects_lettering(false), (FONT_1_HEIGHT, FONT_SIZE));
        assert_eq!(effects_lettering(false), (20.0, 20.0));
        let body = description_body_rect();
        assert_eq!(body.min.y, DESCRIPTION.min.y + FONT_1_HEIGHT);
        assert_eq!(body.height(), DESCRIPTION.height() - FONT_1_HEIGHT);
        // A wide short panel (such as Disarming's 4 lines) switches to font 7.
        assert_eq!(effects_small(4, Some(EFFECTS_MAX_WIDTH + 0.5)), Some(true));
        // Eight lines exceed the lower panel's height in font 1 even before width is known.
        assert_eq!(effects_small(8, Some(100.0)), Some(true));
        assert_eq!(effects_small(8, None), Some(true));
        // Before the font loads, a short panel waits to measure its width.
        assert_eq!(effects_small(4, None), None);
        // Armor's 12 lines fit inside the lower panel's height in font 7.
        let (step, size) = effects_lettering(true);
        assert_eq!((step, size), (SMALL_ROW, SMALL_FONT_SIZE));
        assert!(12.0 * step <= DESCRIPTION.height());
        // Invalid font bytes yield no width.
        assert_eq!(widest_line(&[], &[("abc".into(), WHITE)], FONT_SIZE), None);
    }

    #[test]
    fn the_shares_are_of_the_greatest() {
        assert_eq!(shares([3.0, 2.0, 0.0, 0.0]), [255, 170, 0, 0]);
        assert_eq!(shares([0.0; 4]), [0; 4]);
    }

    #[test]
    fn close_button_is_ignored_while_purchase_asking_is_open() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin))
            .add_message::<crate::sfx::Play>()
            .init_resource::<UiScale>()
            .init_resource::<UiImages>()
            .insert_resource(Shown(true))
            .insert_resource(crate::purchase::Asking {
                ask: crate::purchase::Ask::Sell,
                price: 10,
            })
            .add_systems(Update, close);
        app.world_mut().spawn(Window::default());
        let target = WINDOW.min + CLOSE.1 + Vec2::splat(2.0);
        app.insert_resource(Pointer(Some(target)));
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(app.world().resource::<Shown>().0);
    }

    #[test]
    fn modals_block_drop_gold() {
        let mut pack = Pack::default();
        pack.gold = 500;
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::input::InputPlugin,
        ))
        .init_resource::<UiScale>()
        .insert_resource(Shown(true))
        .insert_resource(pack)
        .insert_resource(crate::drops::Tables::of_items(&[]))
        .insert_resource(crate::drops::Dice(opensacred_rules::spawning::Rng::of(
            0, 0, 1,
        )))
        .insert_resource(crate::purchase::Asking {
            ask: crate::purchase::Ask::Sell,
            price: 10,
        })
        .add_systems(Update, drop_gold);
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });
        app.world_mut()
            .spawn((Transform::default(), Body::standing()));
        app.insert_resource(Pointer(Some(Vec2::new(760.0, 375.0))));
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert_eq!(app.world().resource::<Pack>().gold, 500);
    }

    #[test]
    fn foe_of_converts_level_to_bronze_scale_and_resolves_custom_name_keys() {
        use opensacred_data::tables::{Balance, BalanceValue, BalanceVariable};
        use opensacred_data::text::{message, sacred_hash};
        use opensacred_rules::drops::Difficulty;

        let balance = Balance {
            variables: vec![
                BalanceVariable {
                    name: "BaseOffLevel".to_owned(),
                    offset: 0,
                    value: BalanceValue::I32s(vec![1, 3, 5, 8, 8, 0]),
                },
                BalanceVariable {
                    name: "OffLevelProz".to_owned(),
                    offset: 0,
                    value: BalanceValue::I32s(vec![9, 14, 20, 25, 25, 0]),
                },
            ],
            ..Balance::default()
        };
        let bronze = opensacred_rules::fight::Rules::at(Some(&balance), Difficulty::Bronze);
        let silver = opensacred_rules::fight::Rules::at(Some(&balance), Difficulty::Silver);
        assert_eq!(silver.on_bronze(5), 4);

        let health = Health {
            current: 0,
            most: 120,
            level: 5,
        };
        let base = opensacred_rules::fight::Base::default();
        let combat = opensacred_rules::fight::combat(&base, 1, Default::default(), &[], &bronze);
        let script = crate::npcs::ScriptName("res:BOSS_CUSTOM".to_owned());
        let called = crate::npcs::Called(sacred_hash(b"CALLED_FOE"));

        // `ScriptName` wins over `Called`, `Called` over type fallback `0`.
        assert_eq!(
            foe_refkey(Some(&script), Some(&called)),
            sacred_hash(b"BOSS_CUSTOM")
        );
        assert_eq!(foe_refkey(None, Some(&called)), sacred_hash(b"CALLED_FOE"));
        assert_eq!(foe_refkey(None, None), 0);

        let on_bronze = foe_of(76, 0, &health, &combat, [1.0, 1.0], &bronze);
        let on_silver = foe_of(
            76,
            foe_refkey(Some(&script), Some(&called)),
            &health,
            &combat,
            [1.0, 1.0],
            &silver,
        );
        assert_eq!(on_bronze.level, 5);
        assert_eq!(on_silver.level, 4);
        assert_eq!(on_silver.name, sacred_hash(b"BOSS_CUSTOM"));

        let ftl = format!(
            "{} = Goblin\n{} = Boss Custom\n{} = Called Foe\n",
            message("76"),
            message("BOSS_CUSTOM"),
            message("CALLED_FOE"),
        );
        let texts = Texts::of(&ftl);
        assert_eq!(foe_display_name(&on_bronze, &texts), Some("Goblin"));
        assert_eq!(foe_display_name(&on_silver, &texts), Some("Boss Custom"));
        let called_foe = Foe {
            creature: 76,
            name: sacred_hash(b"CALLED_FOE"),
            ..Foe::default()
        };
        assert_eq!(foe_display_name(&called_foe, &texts), Some("Called Foe"));
        let unknown_name = Foe {
            creature: 76,
            name: sacred_hash(b"MISSING_KEY"),
            ..Foe::default()
        };
        assert_eq!(foe_display_name(&unknown_name, &texts), Some("Goblin"));

        // `sheet` puts the custom name on the last-foe panel instead of the creature type name.
        let mut kills = Kills::default();
        kills.record(on_silver, (70, 30));
        let built = sheet(
            &texts,
            "Hero",
            (&opensacred_rules::fight::Experience::default(), 0),
            (&Base(base), &Combat(combat), &health),
            (&Pack::default(), &opensacred_rules::fight::Holds::default()),
            (kills.last_foe(), 0, silver.longevity_combat()),
            (false, false, true),
        );
        assert_eq!(built.foe_panel.name, "Boss Custom");
        assert_eq!(built.foe_panel.level, 4);
    }

    #[test]
    fn modals_and_pause_block_spend_and_toggle() {
        let mut experience = opensacred_rules::fight::Experience::default();
        experience.attribute_points = 1;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<MouseButton>>()
            .add_message::<crate::sfx::Play>()
            .init_resource::<UiScale>()
            .insert_resource(Shown(true))
            .insert_resource(Experience(experience))
            .insert_resource(Attributes(true))
            .init_resource::<Learning>()
            .init_resource::<Rules>()
            .init_resource::<Scroll>()
            .insert_resource(crate::points::Plus {
                shown: true,
                glowing: true,
            })
            .add_systems(Update, (toggle, spend));
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });
        let base = opensacred_rules::fight::Base::default();
        let rules = opensacred_rules::fight::Rules::default();
        let combat = opensacred_rules::fight::combat(&base, 1, Default::default(), &[], &rules);
        app.world_mut().spawn((
            Body::standing(),
            Base(base),
            Combat(combat),
            Regenerates(opensacred_rules::fight::Regenerates::new(0.0)),
            Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ));
        let header_at = WINDOW.min + HEADER.min + Vec2::splat(4.0);
        let plus0_at = WINDOW.min + plus_at(0) + Vec2::splat(4.0);
        let click_at = |app: &mut App, at: Vec2| {
            let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
            buttons.clear();
            buttons.reset(MouseButton::Left);
            buttons.press(MouseButton::Left);
            app.insert_resource(Pointer(Some(at)));
            app.update();
        };

        // Covering modal (`purchase::Asking`) blocks both header toggle and point spend.
        app.insert_resource(crate::purchase::Asking {
            ask: crate::purchase::Ask::Sell,
            price: 10,
        });
        click_at(&mut app, header_at);
        assert!(app.world().resource::<Attributes>().0);
        click_at(&mut app, plus0_at);
        assert_eq!(app.world().resource::<Experience>().attribute_points, 1);
        app.world_mut().remove_resource::<crate::purchase::Asking>();

        // Paused play state also blocks both toggle and spend.
        app.insert_resource(State::new(crate::pause::Play::Paused));
        click_at(&mut app, header_at);
        assert!(app.world().resource::<Attributes>().0);
        click_at(&mut app, plus0_at);
        assert_eq!(app.world().resource::<Experience>().attribute_points, 1);
        app.world_mut()
            .remove_resource::<State<crate::pause::Play>>();

        // Once clear, clicking `+` spends the point and clicking header flips `Attributes`.
        click_at(&mut app, plus0_at);
        assert_eq!(app.world().resource::<Experience>().attribute_points, 0);
        click_at(&mut app, header_at);
        assert!(!app.world().resource::<Attributes>().0);
    }

    #[test]
    fn live_pace_and_speed_follow_mount_frenzy_and_daemon_brake() {
        use opensacred_data::tables::{Balance, BalanceValue, BalanceVariable};
        use opensacred_rules::drops::Difficulty;

        let balance = Balance {
            variables: vec![BalanceVariable {
                name: "Kampfdaemonbremse".to_owned(),
                offset: 0,
                value: BalanceValue::F32(0.8),
            }],
            ..Balance::default()
        };
        let rules = Rules(opensacred_rules::fight::Rules::at(
            Some(&balance),
            Difficulty::Bronze,
        ));
        let base = opensacred_rules::fight::Base::default();
        let mut hero = opensacred_rules::fight::combat(&base, 1, Default::default(), &[], &rules);
        hero.pace = 132.0;
        hero.speed = 140.0;
        let hero = Combat(hero);
        let mut horse = opensacred_rules::fight::combat(&base, 1, Default::default(), &[], &rules);
        horse.pace = 200.0;
        let horse = Combat(horse);

        // Mounted hero shows its horse's pace instead of its own.
        assert_eq!(live_pace(&hero, None, (1, None, &rules)), 132);
        assert_eq!(live_pace(&hero, Some(&horse), (1, None, &rules)), 200);

        // Dwarf frenzy quickens attack speed and caps at SPEED_MOST (220).
        let frenzy = crate::fight::Frenzy(25.0);
        let huge = crate::fight::Frenzy(100.0);
        assert_eq!(live_speed(&hero, Some(&frenzy), (8, None, &rules)), 165);
        assert_eq!(live_speed(&hero, Some(&huge), (8, None, &rules)), 220);

        // Daemon (type 9) holding Battle Form 1097 applies Kampfdaemonbremse to pace and speed.
        let mut effects = Effects::default();
        effects.add(
            opensacred_rules::fight::Effect {
                art: u32::from(opensacred_rules::arts::BATTLE_FORM),
                ..opensacred_rules::fight::Effect::new(0, 0.0)
            },
            10.0,
        );
        // 132 * 0.8 = 105.6 -> truncated 105; 140 * 0.8 = 112.
        assert_eq!(live_pace(&hero, None, (9, Some(&effects), &rules)), 105);
        assert_eq!(live_speed(&hero, None, (9, Some(&effects), &rules)), 112);
        // Mounted Daemon in Battle Form brakes its horse's pace too (`0x585181`).
        assert_eq!(
            live_pace(&hero, Some(&horse), (9, Some(&effects), &rules)),
            160
        );
        // Non-Daemon with the same effect is unaffected.
        assert_eq!(live_pace(&hero, None, (1, Some(&effects), &rules)), 132);
        assert_eq!(live_speed(&hero, None, (1, Some(&effects), &rules)), 140);
    }

    #[test]
    fn show_renders_live_pace_speed_and_clips_long_foe_name() {
        use opensacred_data::text::{message, sacred_hash};

        let long_name = "Arch-Commander of the Endless Obsidian Citadel";
        let ftl = format!(
            "{} = Hero\n{} = {long_name}\n",
            message("1"),
            message("LONG_FOE"),
        );
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Font>()
            .init_resource::<UiImages>()
            .init_resource::<UiScale>()
            .init_resource::<AccumulatedMouseScroll>()
            .insert_resource(Shown(true))
            .insert_resource(Texts::of(&ftl))
            .init_resource::<Experience>()
            .init_resource::<Pack>()
            .init_resource::<crate::drops::Survival>()
            .init_resource::<Attributes>()
            .init_resource::<Learning>()
            .init_resource::<crate::talk::Portraits>()
            .init_resource::<Rules>()
            .init_resource::<crate::making::Selected>()
            .init_resource::<Scroll>()
            .add_systems(Update, show);
        let mut kills = Kills::default();
        kills.record(
            Foe {
                creature: 76,
                name: sacred_hash(b"LONG_FOE"),
                level: 10,
                health: 250,
                ..Foe::default()
            },
            (75, 25),
        );
        app.insert_resource(kills);
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });
        let base = opensacred_rules::fight::Base::default();
        let default_rules = opensacred_rules::fight::Rules::default();
        let mut horse_combat =
            opensacred_rules::fight::combat(&base, 1, Default::default(), &[], &default_rules);
        horse_combat.pace = 204.0;
        let horse = app.world_mut().spawn(Combat(horse_combat)).id();
        let mut hero_combat =
            opensacred_rules::fight::combat(&base, 1, Default::default(), &[], &default_rules);
        hero_combat.pace = 130.0;
        hero_combat.speed = 140.0;
        app.world_mut().spawn((
            Body::standing(),
            Base(base),
            Combat(hero_combat),
            Health {
                current: 100,
                most: 100,
                level: 1,
            },
            crate::riding::Seat::Riding {
                horse,
                speeds: [0.0; 2],
                offset: Vec3::ZERO,
            },
            crate::fight::Frenzy(25.0),
        ));

        // Hover Block::D: long foe name box clips horizontally inside SIDE_X.1 (255).
        app.insert_resource(Pointer(Some(WINDOW.min + Vec2::new(40.0, 275.0))));
        app.update();
        let mut clipped = None;
        for (text, child_of) in app
            .world_mut()
            .query::<(&Text, &ChildOf)>()
            .iter(app.world())
        {
            if text.0 == long_name {
                let parent = app.world().get::<Node>(child_of.parent()).unwrap();
                clipped = Some((parent.left, parent.width, parent.overflow));
            }
        }
        assert_eq!(
            clipped,
            Some((Val::Px(78.0), Val::Px(170.0), Overflow::clip_x()))
        );
        assert!(78.0 + 170.0 < SIDE_X.1);

        // Hover Block::E: rendered pace and attack speed reflect horse pace (204) and frenzy (165).
        app.insert_resource(Pointer(Some(WINDOW.min + Vec2::new(40.0, 315.0))));
        app.update();
        let texts: Vec<String> = app
            .world_mut()
            .query::<&Text>()
            .iter(app.world())
            .map(|t| t.0.clone())
            .collect();
        assert!(texts.iter().any(|t| t == "204"), "texts: {texts:?}");
        assert!(texts.iter().any(|t| t == "165"), "texts: {texts:?}");
    }

    #[test]
    fn per_cent_and_sheet_do_not_clamp_survival_bonus_at_100() {
        assert_eq!(per_cent(115.7), 115);
        assert_eq!(per_cent(-3.0), 0);
        let texts = Texts::of("");
        let base = opensacred_rules::fight::Base::default();
        let rules = opensacred_rules::fight::Rules::default();
        let combat = opensacred_rules::fight::combat(&base, 1, Default::default(), &[], &rules);
        let health = Health {
            current: 100,
            most: 100,
            level: 1,
        };
        let mut holds = opensacred_rules::fight::Holds::default();
        holds.sets.survival = 10.0;
        let built = sheet(
            &texts,
            "Hero",
            (&opensacred_rules::fight::Experience::default(), 0),
            (&Base(base), &Combat(combat), &health),
            (&Pack::default(), &holds),
            (None, 10_000, 1.0),
            (false, false, true),
        );
        assert_eq!(built.survival, 108);
    }

    #[test]
    fn empty_skill_slot_clicks_while_points_wait_do_not_clear_taskbar_glow() {
        // On skills panel with points waiting and `to_learn == 0`, only held slots take clicks
        // (`0x6A9E22`); empty slots `>= first_empty` are ignored.
        assert!(takes_click((true, false, false), 0, (0, Some(2))));
        assert!(takes_click((true, false, false), 0, (1, Some(2))));
        assert!(!takes_click((true, false, false), 0, (2, Some(2))));
        assert!(!takes_click((true, false, false), 0, (5, Some(2))));
        // All 8 slots full (`first_empty == None`) still take clicks.
        assert!(takes_click((true, false, false), 0, (7, None)));
        // Attributes panel and learning mode still accept clicks while points/learning hold.
        assert!(takes_click((true, false, true), 0, (2, Some(2))));
        assert!(takes_click((false, true, false), 0, (2, Some(2))));

        // End-to-end `spend`: clicking row 2's `+` at level 2 (`to_learn == 0`, `points == true`)
        // leaves `plus.glowing == true` and skill points untouched.
        let mut experience = opensacred_rules::fight::Experience::default();
        experience.level = 2;
        experience.skill_points = 1;
        let mut skills = [0; opensacred_rules::fight::SLOTS];
        skills[0] = 12;
        skills[1] = 25;
        let base = opensacred_rules::fight::Base {
            skills,
            ..opensacred_rules::fight::Base::default()
        };
        let rules = opensacred_rules::fight::Rules::default();
        let combat = opensacred_rules::fight::combat(&base, 2, Default::default(), &[], &rules);
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<UiScale>()
            .insert_resource(Shown(true))
            .insert_resource(Experience(experience))
            .insert_resource(Attributes(false))
            .init_resource::<Learning>()
            .init_resource::<Rules>()
            .init_resource::<Scroll>()
            .insert_resource(crate::points::Plus {
                shown: true,
                glowing: true,
            })
            .add_systems(Update, spend);
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });
        app.world_mut().spawn((
            Body::standing(),
            Base(base),
            Combat(combat),
            Regenerates(opensacred_rules::fight::Regenerates::new(0.0)),
            Health {
                current: 100,
                most: 100,
                level: 2,
            },
        ));
        let empty_row_plus = WINDOW.min + plus_at(2) + Vec2::splat(4.0);
        app.insert_resource(Pointer(Some(empty_row_plus)));
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(app.world().resource::<crate::points::Plus>().glowing);
        assert_eq!(app.world().resource::<Experience>().skill_points, 1);
    }

    #[test]
    fn header_bar_text_changes_colour_to_hover_under_mouse() {
        use opensacred_data::text::message;

        assert_eq!(header_text_colour(false), HEADER_TEXT);
        assert_eq!(header_text_colour(true), HEADER_HOVER);

        let ftl = format!(
            "{} = Hero\n{} = Skills\n{} = Attributes\n",
            message("1"),
            message("1096"),
            message("1145"),
        );
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Font>()
            .init_resource::<UiImages>()
            .init_resource::<UiScale>()
            .init_resource::<AccumulatedMouseScroll>()
            .insert_resource(Shown(true))
            .insert_resource(Texts::of(&ftl))
            .init_resource::<Experience>()
            .init_resource::<Pack>()
            .init_resource::<Kills>()
            .init_resource::<crate::drops::Survival>()
            .insert_resource(Attributes(false))
            .init_resource::<Learning>()
            .init_resource::<crate::talk::Portraits>()
            .init_resource::<Rules>()
            .init_resource::<crate::making::Selected>()
            .init_resource::<Scroll>()
            .add_systems(Update, show);
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });
        let base = opensacred_rules::fight::Base::default();
        let rules = opensacred_rules::fight::Rules::default();
        let combat = opensacred_rules::fight::combat(&base, 1, Default::default(), &[], &rules);
        app.world_mut().spawn((
            Body::standing(),
            Base(base),
            Combat(combat),
            Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ));
        let header_colours = |app: &mut App| -> Vec<Color> {
            app.world_mut()
                .query::<(&Text, &TextColor)>()
                .iter(app.world())
                .filter(|(text, _)| text.0 == "Skills")
                .map(|(_, colour)| colour.0)
                .collect()
        };

        // Outside HEADER: foreground text uses HEADER_TEXT (0xFFFFFF80).
        app.insert_resource(Pointer(Some(Vec2::new(100.0, 100.0))));
        app.update();
        let away = header_colours(&mut app);
        assert!(away.contains(&argb(HEADER_TEXT)), "away: {away:?}");
        assert!(!away.contains(&argb(HEADER_HOVER)), "away: {away:?}");

        // Inside HEADER: foreground text switches to HEADER_HOVER (0xFFFFFF10).
        app.insert_resource(Pointer(Some(WINDOW.min + HEADER.center())));
        app.update();
        let over = header_colours(&mut app);
        assert!(over.contains(&argb(HEADER_HOVER)), "over: {over:?}");
        assert!(!over.contains(&argb(HEADER_TEXT)), "over: {over:?}");
    }

    #[test]
    fn hovered_follower_shows_refkey_dual_wield_halving_skill_bonuses_and_blue_attributes() {
        use opensacred_data::text::{message, sacred_hash};
        use opensacred_rules::fight::{Bonus, Hardened, ItemValues, SLOTS};

        let ftl = format!(
            "{} = GenericMerc\n{} = NamedMerc\n{} = CalledMerc\n{} = TwoWeapons\n{} = MagicLore\n",
            message("76"),
            message("NAMED_MERC"),
            message("CALLED_MERC"),
            message("9405"),
            message("9413"),
        );
        let texts = Texts::of(&ftl);
        let rules = opensacred_rules::fight::Rules::default();
        let mut skills = [0; SLOTS];
        skills[0] = 6;
        skills[1] = 14;
        // Include Niobium `b3` hardening (must NOT falsely highlight a3 without items) and a
        // SetCV-raised `attributes[0]` (must NOT falsely highlight a0 without items).
        let base = opensacred_rules::fight::Base {
            attributes: [25, 20, 20, 20, 20, 20],
            skills,
            hardened: Hardened::Niobium,
            ..opensacred_rules::fight::Base::default()
        };
        let mut weapon = ItemValues::default();
        weapon.damage[0] = [40.0, 60.0];
        let mut ring = ItemValues::default();
        // Effect 613 -> skill 14 (+4 on unraised slot 1); effect 815 -> a0 (+5 blue).
        ring.bonuses[0] = Bonus {
            condition: 0,
            effect: 613,
            value: 4,
        };
        ring.bonuses[1] = Bonus {
            condition: 0,
            effect: 815,
            value: 5,
        };
        // Two one-handed weapons (`WEAPON = 5`, kind 1) -> `Holds::two == true` (`share() == 0.5`).
        let arms = crate::npcs::Arms::for_test_valued(
            base,
            &[
                (10, crate::npcs::WEAPON, Some(1), Some(weapon)),
                (11, crate::npcs::WEAPON, Some(1), Some(weapon)),
            ],
            &[(20, 8, Some(ring))],
        );
        let holds = arms.holds();
        assert_eq!(holds.share(), 0.5);
        let level = 6;
        let follower_combat = opensacred_rules::fight::combat(
            arms.base(),
            level,
            holds.clone(),
            &arms.skills(level),
            &rules,
        );
        let single_combat = opensacred_rules::fight::combat(
            &base,
            level,
            opensacred_rules::fight::Holds {
                two: false,
                ..holds.clone()
            },
            &arms.skills(level),
            &rules,
        );
        let exp = opensacred_rules::fight::Experience::of_creature(0, level);
        let health = Health {
            current: 200,
            most: 200,
            level,
        };

        // `sheet` halves weapon damage with two weapons, adds item skill bonuses, and reads
        // `combat.attribute_is_blue` without false blue on hardened `a3`.
        let dual_sheet = sheet(
            &texts,
            "NamedMerc",
            (&exp, 0),
            (&Base(base), &Combat(follower_combat), &health),
            (&Pack::default(), &holds),
            (None, 0, rules.longevity_combat()),
            (false, false, false),
        );
        let single_sheet = sheet(
            &texts,
            "NamedMerc",
            (&exp, 0),
            (&Base(base), &Combat(single_combat), &health),
            (
                &Pack::default(),
                &opensacred_rules::fight::Holds {
                    two: false,
                    ..holds.clone()
                },
            ),
            (None, 0, rules.longevity_combat()),
            (false, false, false),
        );
        assert!(dual_sheet.weapon.0 < single_sheet.weapon.0);
        assert_eq!(dual_sheet.weapon.0, (single_sheet.weapon.0) / 2);
        assert_eq!(
            dual_sheet.skills,
            vec![
                ("TwoWeapons".to_owned(), 2, 2),
                ("MagicLore".to_owned(), 4, 0),
            ]
        );
        assert!(dual_sheet.attribute_rows[0].2);
        assert!(!dual_sheet.attribute_rows[1].2);
        assert!(!dual_sheet.attribute_rows[3].2);

        // No items on hardened / SetCV base -> zero blue attributes.
        let bare_combat =
            opensacred_rules::fight::combat(&base, level, Default::default(), &[], &rules);
        let bare_sheet = sheet(
            &texts,
            "GenericMerc",
            (&exp, 0),
            (&Base(base), &Combat(bare_combat), &health),
            (&Pack::default(), &Default::default()),
            (None, 0, rules.longevity_combat()),
            (false, false, false),
        );
        assert!(bare_sheet.attribute_rows.iter().all(|row| !row.2));

        // Level 0 escort with `+1` `815` item shows blue a0 (`grown_by(25, 0) == 23`, `+1 -> 24`).
        let mut small_ring = ItemValues::default();
        small_ring.bonuses[0] = Bonus {
            condition: 0,
            effect: 815,
            value: 1,
        };
        let escort_holds = opensacred_rules::fight::Holds {
            items: vec![small_ring],
            ..Default::default()
        };
        let escort_combat =
            opensacred_rules::fight::combat(&base, 0, escort_holds.clone(), &[], &rules);
        let escort_sheet = sheet(
            &texts,
            "Escort",
            (&opensacred_rules::fight::Experience::of_creature(0, 0), 0),
            (&Base(base), &Combat(escort_combat), &health),
            (&Pack::default(), &escort_holds),
            (None, 0, rules.longevity_combat()),
            (false, false, false),
        );
        assert!(escort_sheet.attribute_rows[0].2);
        assert!(!escort_sheet.attribute_rows[1].2);

        // End-to-end `show`: hovering follower portrait resolves `ScriptName` before `Called`
        // before creature type, halves dual-wield damage, shows skill bonus `4` in `RAISED` blue,
        // and draws `a0` in `RAISED` blue.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Font>()
            .init_resource::<UiImages>()
            .init_resource::<UiScale>()
            .init_resource::<AccumulatedMouseScroll>()
            .insert_resource(Shown(true))
            .insert_resource(texts)
            .init_resource::<Experience>()
            .init_resource::<Pack>()
            .init_resource::<Kills>()
            .init_resource::<crate::drops::Survival>()
            .insert_resource(Attributes(true))
            .init_resource::<Learning>()
            .init_resource::<crate::talk::Portraits>()
            .init_resource::<Rules>()
            .init_resource::<crate::making::Selected>()
            .init_resource::<Scroll>()
            .add_systems(Update, show);
        app.world_mut().spawn(Window {
            resolution: (1024, 768).into(),
            ..default()
        });
        let follower = app
            .world_mut()
            .spawn((
                Combat(follower_combat),
                health,
                crate::ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [100.0, 200.0], (76, 1)),
                crate::npcs::ScriptName("res:NAMED_MERC".to_owned()),
                crate::npcs::Called(sacred_hash(b"CALLED_MERC")),
                arms,
            ))
            .id();
        app.insert_resource(bar::Entries(vec![follower]));
        // Hover portrait slot 1 (first follower below hero portrait 0 in right column).
        let follower_portrait = bar::PORTRAIT_AT + Vec2::new(20.0, bar::ENTRY_STEP + 20.0);
        app.insert_resource(Pointer(Some(follower_portrait)));
        app.update();

        let rendered: Vec<(String, Color)> = app
            .world_mut()
            .query::<(&Text, &TextColor)>()
            .iter(app.world())
            .map(|(t, c)| (t.0.clone(), c.0))
            .collect();
        assert!(
            rendered.iter().any(|(t, _)| t == "NamedMerc"),
            "rendered: {rendered:?}"
        );
        assert!(
            rendered.iter().any(|(t, c)| t == "4" && *c == argb(RAISED)),
            "expected raised skill bonus 4 in blue: {rendered:?}"
        );
        let halved_line = format!("{}-{}", dual_sheet.weapon.0, dual_sheet.weapon.1);
        assert!(
            rendered.iter().any(|(t, _)| t == &halved_line),
            "expected halved dual-wield weapon line {halved_line}: {rendered:?}"
        );

        // Flip `Attributes(false)` so portrait hover shows the attributes list (`other == true`),
        // verifying `a0` renders in `RAISED` blue.
        app.world_mut().resource_mut::<Attributes>().0 = false;
        app.update();
        let attr_rendered: Vec<(String, Color)> = app
            .world_mut()
            .query::<(&Text, &TextColor)>()
            .iter(app.world())
            .map(|(t, c)| (t.0.clone(), c.0))
            .collect();
        let raised_a0 = dual_sheet.attribute_rows[0].1.to_string();
        assert!(
            attr_rendered
                .iter()
                .any(|(t, c)| t == &raised_a0 && *c == argb(RAISED)),
            "expected follower a0 ({raised_a0}) in RAISED blue: {attr_rendered:?}"
        );
    }
}
