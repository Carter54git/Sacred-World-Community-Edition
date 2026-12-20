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
//! The player's statistics' records are kept here too: the last foe the hero struck
//! ([`LastFoe`]), whose panel the window shows; what the quest book's statistics tab shows, the
//! counters ([`Tally`], #1611), the kills ([`Kills`], #1612) and the game's history ([`History`],
//! #1613); and the wins of each difficulty ([`Wins`], #2464).
//!
//! A follower's points of the levels it reaches are not shown (docs/decisions/interface.md, "A
//! follower's points not shown").

use bevy::prelude::*;
use opensacred_rules::fight::EffectLine;

use crate::arts::HeroArts;
use crate::bar::{self, UiImages};
use crate::effects::Effects;
use crate::fight::{Base, Combat, Experience, Health, Holding, Regenerates, Rules};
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

/// The last foe the hero struck (the player's statistics' record, `0x424700`; **hypothesis**:
/// the foe the hero struck last): its defence gives the window's hit chance, its type the
/// portrait, and the whole the foe's panel.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct LastFoe(pub Option<Foe>);

/// The player's statistics' counters that the quest book's statistics tab shows (the statistics
/// object's `+0x56F0` to `+0x5700`, #1611): the foes the hero defeated, one more at each kill's
/// record (`0x424250`); its resurrections (`0x4246D0`); and the seconds played, which the render
/// thread adds at each frame (`0x424A60`; here the game's time, which stands while it is paused,
/// **hypothesis**). Each count stops at `0x7FFFFFFF`.
#[derive(
    Resource, Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct Tally {
    pub kills: u32,
    pub rises: u32,
    pub played: f64,
}

/// The counts' most (`0x7FFFFFFF`).
const MOST: u32 = 0x7FFF_FFFF;

impl Tally {
    /// A foe the hero defeated.
    pub fn killed(&mut self) {
        self.kills = (self.kills + 1).min(MOST);
    }

    /// The hero's resurrection.
    pub fn rose(&mut self) {
        self.rises = (self.rises + 1).min(MOST);
    }

    /// The time played as the tab writes it (`%d:%.2d:%.2d`): the hours, the minutes and the
    /// seconds.
    pub fn played(&self) -> String {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "whole seconds played, positive, far below the integers' range"
        )]
        let seconds = self.played.max(0.0).floor() as u64;
        format!(
            "{}:{:02}:{:02}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        )
    }
}

/// The kills' records that the quest book's statistics tab shows (the statistics object's
/// `+0x30A4` and its counts by type from `+0`, `0x424250`, #1612): the latest foes, the newest
/// last, and by each type below 768 the kills, the highest level killed and the two hit chances
/// at its first kill of that level.
#[derive(Resource, Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
// Named apart from the regions' kills (`opensacred_rules::regions::Kills`), which the saves'
// layouts trace by name (#4097); RON writes no names.
#[serde(rename = "HeroKills", default)]
pub struct Kills {
    latest: std::collections::VecDeque<Foe>,
    types: std::collections::BTreeMap<u32, Kind>,
}

/// A type's kills: their count, the highest level killed, and the hero's chance to hit it and its
/// chance to hit the hero at that level's first kill, in per cent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
// Named apart from another saved type of its name, which the saves' layout test traces by
// name (#2306); postcard writes no names.
#[serde(rename = "KillsOfType")]
pub struct Kind {
    pub count: u32,
    pub level: u32,
    pub hit: u32,
    pub its_hit: u32,
}

/// The latest kills kept (`+0x30A4`, 16 records), and those the tab lists, the newest first.
const LATEST: usize = 16;
const LISTED: usize = 10;
/// The types that have counts (`0x300`), and those the tab lists, of the ten that the counts'
/// cache keeps (`0x424560`).
const TYPES: u32 = 0x300;
const FREQUENT: usize = 4;

impl Kills {
    /// The kill of `foe`, the hero's chance to hit it `hit` and its chance to hit the hero
    /// `its_hit` at the kill (`0x424250`).
    pub(crate) fn record(&mut self, foe: Foe, (hit, its_hit): (u32, u32)) {
        if self.latest.len() == LATEST {
            self.latest.pop_front();
        }
        self.latest.push_back(foe);
        if foe.creature < TYPES {
            let kind = self.types.entry(foe.creature).or_default();
            kind.count = (kind.count + 1).min(MOST);
            if kind.level < foe.level {
                *kind = Kind {
                    level: foe.level,
                    hit,
                    its_hit,
                    ..*kind
                };
            }
        }
    }

    /// The latest foes the tab lists, the newest first (`0x6DDCC0`, the records 15 down to 6).
    pub(crate) fn latest(&self) -> impl Iterator<Item = &Foe> {
        self.latest.iter().rev().take(LISTED)
    }

    /// The types killed most that the tab lists, by their counts, the lower type first among
    /// equals (`0x424560`'s cache, `0x6DE2B0`), the type 0 left out.
    pub fn frequent(&self) -> Vec<(u32, Kind)> {
        let mut kinds: Vec<(u32, Kind)> = self
            .types
            .iter()
            .filter(|&(&creature, _)| creature != 0)
            .map(|(&creature, &kind)| (creature, kind))
            .collect();
        kinds.sort_by_key(|&(creature, kind)| (std::cmp::Reverse(kind.count), creature));
        kinds.truncate(FREQUENT);
        kinds
    }
}

/// A level's record of the game's history (`0x424CA0`, 36 bytes, #1613): the gold, each damage
/// kind's mean and each resistance, whole.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LevelRecord {
    pub gold: u32,
    pub damages: [u32; 4],
    pub resistances: [u32; 4],
}

impl LevelRecord {
    /// The record of the hero's damages `damage` (each kind's least and most), its resistances
    /// `resistance` and its gold `gold`: each kind's least and most rounded and their mean cut,
    /// `⌊(l + m)/2⌋`, and each resistance cut (`0x57E160` at `0x57F1D5`…`0x57F35D`, `0x424870` for
    /// the values now), each damage a hit's, times the hero's `share` of a strike: a half with two
    /// weapons, as the strike deals it (#3279), a right hand's item of the class 0 alone keeping
    /// its whole by choice (docs/decisions/interface.md, "Damage whole where a strike deals it
    /// whole").
    pub fn of(damage: [[f32; 2]; 4], resistance: [f32; 4], gold: u32, share: f32) -> Self {
        let round = |value: f32| whole(value * share + 0.5);
        Self {
            gold,
            damages: damage.map(|[least, most]| (round(least) + round(most)) / 2),
            resistances: resistance.map(whole),
        }
    }

    /// The damages' sum, the graph's red line.
    pub fn damage(&self) -> u32 {
        self.damages.iter().sum()
    }

    /// The resistances' sum, the graph's blue line.
    pub fn resistance(&self) -> u32 {
        self.resistances.iter().sum()
    }
}

/// The game's history (the statistics object's records from `+0x32E4`, one a level from 1, and
/// `+0x56E8` the highest kept, #1613): as the hero rises, the record of the moment for each level
/// it passes, from its old level up to the new one less 1 (`0x424CA0`).
#[derive(Resource, Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct History {
    levels: Vec<LevelRecord>,
    /// The hero's level last seen, none before the game's first.
    seen: Option<u32>,
}

/// The levels a history keeps (`0x424CA0`: below 256).
const LEVELS: u32 = 0x100;

impl History {
    /// The hero risen from the level `from` to `to` with `record`.
    pub fn rise(&mut self, from: u32, to: u32, record: LevelRecord) {
        for level in from.max(1)..to.min(LEVELS) {
            let Ok(index) = usize::try_from(level - 1) else {
                continue;
            };
            if self.levels.len() <= index {
                self.levels.resize(index + 1, LevelRecord::default());
            }
            self.levels[index] = record;
        }
    }

    /// The graph's points: the records of the levels 1 to the highest kept, then `now`, the
    /// values now (`0x6DE710`, `0x424870` of 1000).
    pub fn points(&self, now: LevelRecord) -> Vec<LevelRecord> {
        let mut points = self.levels.clone();
        points.push(now);
        points
    }
}

/// Keeps a record of the game's history for each level the hero passes as it rises.
fn record_levels(
    experience: Res<crate::fight::Experience>,
    pack: Option<Res<crate::pickup::Pack>>,
    heroes: Query<(&crate::fight::Combat, Option<&crate::fight::Holding>), With<crate::hero::Body>>,
    mut history: ResMut<History>,
) {
    let level = experience.level;
    match history.seen {
        Some(seen) if seen < level => {
            let Some((combat, holding)) = heroes.iter().next() else {
                return;
            };
            let gold = pack.as_deref().map_or(0, |pack| pack.gold);
            let share = holding.map_or(1.0, |holding| holding.0.share());
            history.rise(
                seen,
                level,
                LevelRecord::of(combat.damage, combat.resistance, gold, share),
            );
            history.seen = Some(level);
        }
        Some(_) => {}
        None => history.seen = Some(level),
    }
}

/// The chance in per cent of an attack `attack` to hit a defence `defence`, whole, at most 100
/// (`0x56AA10`, `0x43EEE0`).
pub(crate) fn chance(attack: f32, defence: f32) -> u32 {
    whole((opensacred_rules::fight::hit_chance(attack, defence) * 100.0).min(100.0))
}

/// Adds the frame's time of the game to the time played.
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

/// The hero's wins of each difficulty, bronze's first (the player's statistics record's bytes
/// `+0x5704 + d`, #2464): `0x424CF0` adds one to the game's difficulty's at the scripts'
/// `InfoPlayer` of the mode 27 (the Ancaria campaign's before Shaddar, the Underworld's at its
/// last boss's death) and at the console's `win` (`0x615550`), at most 254. A save keeps them;
/// the choice of the hero offers a hero the difficulties up to one past the highest won
/// (`0x6F4F20`).
#[derive(
    Resource, Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Wins(pub [u8; 5]);

/// The most a difficulty's count of wins reaches (`0x424CF0`).
const WINS_MOST: u8 = 254;

/// The scripts' `InfoPlayer` mode that counts a win (`0x4AE350`'s case 27).
pub(crate) const WIN: i32 = 27;

impl Wins {
    /// A win of `difficulty` (`0x424CF0`).
    pub fn win(&mut self, difficulty: opensacred_rules::drops::Difficulty) {
        if let Some(count) = self.0.get_mut(difficulty.index()) {
            *count = count.saturating_add(1).min(WINS_MOST);
        }
    }
}

/// Counts the scripts' wins (`InfoPlayer` of the mode 27) on the game's difficulty, taking them
/// from the `InfoPlayer`s before their texts are shown.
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
        info!("statistics: the hero wins on {difficulty:?}: {:?}", wins.0);
        false
    });
}

/// A foe as the player's statistics keep it (`0x424250`, a record of `0x24` bytes of the 16 at
/// `+0x30A4`): its type, level and health, its attack and defence, its damage (`0x564800`: each
/// kind's most, or its least where the most is 0) and its resistances' sum (`0x553A00`), and each
/// kind's share of those times 255 (`0x564470`, `0x564740`), the icons' alphas.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Foe {
    pub creature: u32,
    pub level: u32,
    pub health: u32,
    pub attack: f32,
    pub defence: f32,
    pub damage: f32,
    pub resistance: f32,
    pub damage_shares: [u32; 4],
    pub resistance_shares: [u32; 4],
}

impl Foe {
    /// The record of a foe of the type `creature`, of `health` and its own values `combat`, as the
    /// hero kills it: its most health (**seen**), and its attack and defence as the getters give
    /// them, times their factors `getters` (`ProzAW` and its rank's,
    /// `opensacred_rules::fight::Rules::getters`) and cut to whole numbers (`0x5348D7`, the
    /// record's words).
    pub(crate) fn of(
        creature: u32,
        health: &Health,
        combat: &opensacred_rules::fight::Combat,
        [aw, vw]: [f32; 2],
    ) -> Self {
        let damages = combat
            .damage
            .map(|[least, most]| if most <= 0.001 { least } else { most });
        Self {
            creature,
            level: health.level,
            health: health.most,
            attack: (combat.attack * aw).trunc(),
            defence: (combat.defence * vw).trunc(),
            damage: damages.iter().sum(),
            resistance: combat.resistance.iter().sum(),
            damage_shares: of_total(damages),
            resistance_shares: of_total(combat.resistance),
        }
    }
}

/// The shares of `values` of their sum, `⌊v/s·255⌋` (`0x564470`, the float 255 at `0x890908`).
fn of_total(values: [f32; 4]) -> [u32; 4] {
    let sum: f32 = values.iter().sum();
    values.map(|v| {
        if sum <= 0.0 {
            return 0;
        }
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a share of 0 to 255"
        )]
        let share = (v / sum * 255.0).clamp(0.0, 255.0) as u32;
        share
    })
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
        return rows(shown)
            .find(|&i| {
                let y = 67.0 + ROW * f32::from(i);
                within(8.0, 252.0, y, y + 18.0)
            })
            .map_or(Hover::None, Hover::Learn);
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
    for i in rows(sheet.skills.len()) {
        let y = 69.0 + ROW * f32::from(i);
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
            let y = 69.0 + ROW * f32::from(i);
            vec![rect(6.0, y + 2.0, 188.0, y + 19.0)]
        }
        Hover::SkillLevel(i) => {
            let y = 69.0 + ROW * f32::from(i);
            vec![rect(189.0, y + 2.0, 230.0, y + 19.0)]
        }
        Hover::Learn(i) => {
            let y = 67.0 + ROW * f32::from(i);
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
    write: &mut impl FnMut(&str, Vec2, f32, (u32, JustifyContent)),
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
                240.0,
                (PANEL_HEADER, left),
            );
            write(&foe.name, Vec2::new(78.0, row(1)), 170.0, (WHITE, left));
            write(
                said(sheet, "1070"),
                Vec2::new(78.0, row(2)),
                170.0,
                (WHITE, left),
            );
            write(
                &foe.level.to_string(),
                Vec2::new(78.0, row(2)),
                170.0,
                (WHITE, right),
            );
            write(
                said(sheet, "1073"),
                Vec2::new(78.0, row(3)),
                170.0,
                (WHITE, left),
            );
            write(
                &foe.health.to_string(),
                Vec2::new(78.0, row(3)),
                170.0,
                (WHITE, right),
            );
            for (i, name, chance) in [(4, "1121", foe.hit), (5, "1122", foe.its_hit)] {
                write(
                    said(sheet, name),
                    Vec2::new(8.0, row(i)),
                    240.0,
                    (WHITE, left),
                );
                write(
                    &format!("{chance}%"),
                    Vec2::new(8.0, row(i)),
                    240.0,
                    (WHITE, right),
                );
            }
            write(
                said(sheet, "1076"),
                Vec2::new(8.0, row(7)),
                240.0,
                (WHITE, left),
            );
            write(
                &foe.damage.to_string(),
                Vec2::new(8.0, row(7)),
                240.0,
                (WHITE, right),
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
            );
            write(
                &foe.resistance.to_string(),
                Vec2::new(8.0, row(8)),
                240.0,
                (WHITE, right),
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
            );
            let total = format!("{}-{}", sheet.weapon.0, sheet.weapon.1);
            write(&total, Vec2::new(8.0, row(0)), 240.0, (WHITE, right));
            for (k, (name, ends)) in (0_u8..).zip(kind_texts.iter().zip(sheet.kinds)) {
                let y = row(k + 1);
                write(said(sheet, name), Vec2::new(24.0, y), 216.0, (WHITE, left));
                let value = format!("{}-{}", ends.0, ends.1);
                write(&value, Vec2::new(8.0, y), 240.0, (WHITE, right));
                icons.push((
                    DAMAGE_ICONS.0 + u32::from(k),
                    Vec2::new(4.0, y + 2.0),
                    [255, 0, 0, 0],
                ));
            }
            more_lines(sheet, sheet.bonuses.0, "1152", write);
        }
        // The selected art's panel (`0x6A82F0`): its total, each kind's least and most raised by
        // half the survival bonus, `-` for none, all four icons, then the weapon's four lines.
        Some(Block::F) => {
            let ends = |value: Option<(i64, i64)>| {
                value.map_or_else(|| "-".to_owned(), |(least, most)| format!("{least}-{most}"))
            };
            write(
                said(sheet, "1089"),
                Vec2::new(8.0, row(0)),
                240.0,
                (WHITE, left),
            );
            write(
                &ends(sheet.art.total),
                Vec2::new(8.0, row(0)),
                240.0,
                (WHITE, right),
            );
            for (k, (name, value)) in (0_u8..).zip(kind_texts.iter().zip(sheet.art.rows)) {
                let y = row(k + 1);
                write(said(sheet, name), Vec2::new(24.0, y), 216.0, (WHITE, left));
                write(&ends(value), Vec2::new(8.0, y), 240.0, (WHITE, right));
                icons.push((
                    DAMAGE_ICONS.0 + u32::from(k),
                    Vec2::new(4.0, y + 2.0),
                    [255, 0, 0, 0],
                ));
            }
            more_lines(sheet, sheet.bonuses.0, "1152", write);
        }
        Some(Block::G) => {
            write(
                said(sheet, "1077"),
                Vec2::new(8.0, row(0)),
                240.0,
                (WHITE, left),
            );
            let total: i64 = sheet.resistances.iter().sum();
            write(
                &total.to_string(),
                Vec2::new(8.0, row(0)),
                240.0,
                (WHITE, right),
            );
            for (k, (name, value)) in (0_u8..).zip(kind_texts.iter().zip(sheet.resistances)) {
                let y = row(k + 1);
                write(said(sheet, name), Vec2::new(24.0, y), 216.0, (WHITE, left));
                write(&value.to_string(), Vec2::new(8.0, y), 240.0, (WHITE, right));
                icons.push((
                    RESISTANCE_ICONS.0 + u32::from(k),
                    Vec2::new(4.0, y + 2.0),
                    [255, 0, 0, 0],
                ));
            }
            more_lines(sheet, sheet.bonuses.1, "1153", write);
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

/// The survival bonus's whole per cent, truncated (`%d`).
fn per_cent(sb: f64) -> u32 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a per cent of 0 to 100"
    )]
    let whole = sb.clamp(0.0, 100.0) as u32;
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
    /// What the mouse is over, the last foe's panel, each kind's raised damage and resistance,
    /// and the four more lines: the damage's and the
    /// resistances' bonuses, the pace, the attack speed and the survival bonus.
    hover: Hover,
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
    /// The selected art's line and panel.
    art: ArtValues,
    /// While a portrait of the column is under the mouse (`0x75B340`, #1546): whether it is the
    /// hero's own.
    portrait: Option<bool>,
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
    let text = |name: &str| texts.named(name).unwrap_or_default().to_owned();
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
    lines.push((format!("{}:", text("1072")), DESCRIPTION_NAME));
    lines.extend(at(level + 1));
    Some(lines)
}

/// The panel's lines' step and font's size: the window's where they fit the description's box,
/// else the smaller font 7's (**estimate** by the original's frame of ten lines in 152 pixels).
fn effects_lettering(lines: usize) -> (f32, f32) {
    let rows = f32::from(u8::try_from(lines).unwrap_or(u8::MAX));
    if rows * ROW <= DESCRIPTION_FILL.height() {
        (ROW, FONT_SIZE)
    } else {
        (SMALL_ROW, SMALL_FONT_SIZE)
    }
}

/// The font 7's line and size (**estimate**).
const SMALL_ROW: f32 = 15.0;
const SMALL_FONT_SIZE: f32 = 16.0;

/// The description of the row that the mouse is over in `sheet` (`0x6ABDC6`, `0x6AC14E`): a
/// skill's name, or a skill to learn, its name (9399 + the skill) and its text (9499 + the
/// skill); an attribute's name (1090 + k) and its `UI_ATTRIB_*` text. A skill's level has none:
/// its effects are a panel of their own ([`effects()`], #1715).
fn description(texts: &Texts, sheet: &Sheet) -> Option<(String, String)> {
    let text = |name: &str| texts.named(name).unwrap_or_default().to_owned();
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
/// damage (`-`), and their total.
#[derive(Clone, Debug, Default, PartialEq)]
struct ArtValues {
    line: (i64, i64),
    shares: [u32; 4],
    icons: bool,
    rows: [Option<(i64, i64)>; 4],
    total: Option<(i64, i64)>,
}

/// The selected art's values of its damage's ends `damage` (zeros where it has none) and the
/// survival bonus's share `sb` of the damage (`survival_share`, the set's part with it): the
/// line's totals each `T·sb·0.01 + T + 0.5` stored as a float, its icons below a raised most of
/// 10,000 at the alphas of the kinds' mosts; the panel's rows each end `sb·d·0.01 + d`, the
/// share the fight takes, where the original's line takes the set's part halved and its panel
/// whole (#1761).
fn art_values(damage: [[f64; 2]; 4], sb: f64) -> ArtValues {
    let floor = |value: f64| {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a shown damage, far below the integers' range, truncated as the client's"
        )]
        let whole = value as f32 as i64;
        whole
    };
    let raise = |total: f64| total * sb * 0.01 + total + 0.5;
    let (least, most) = damage
        .iter()
        .fold((0.0, 0.0), |(l, m), &[least, most]| (l + least, m + most));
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
        line: (floor(raise(least)), floor(raise(most))),
        shares: shares(mosts),
        icons: raise(most) < 10_000.0,
        rows,
        total: (low != 0 || high != 0).then_some((low, high)),
    }
}

/// The selected art's damage of the hero (`0x6A6550`): the right button's art `selected` at the
/// hero's level of it, by the arts' tooltip's values (`tooltip::art::window_damage`); none
/// without one.
fn art_damage(
    (arts, selected): (&HeroArts, Option<u16>),
    (combat, holding, spent): (&Combat, Option<&Holding>, [u8; 6]),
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
        ranged: holding.is_some_and(|holding| holding.0.ranged),
        day: true,
        rules,
        halved: false,
        thrown: crate::tooltip::art::Thrown::default(),
        night_times: 1.0,
        flight_times: 1.0,
    };
    crate::tooltip::art::window_damage(selected?, &hero, &arts.tables, combat.damage)
}

/// The share in per cent by which the survival bonus raises the hero's damages after `minutes`
/// played, its sets' part `set` with it: half the curve (`opensacred_rules::fight::LONGEVITY`,
/// `survival`) and set 28's `10·D`, as the fight takes it (`fight::survival_raise`, #1761).
fn survival_share(minutes: u32, set: f32) -> f64 {
    opensacred_rules::fight::LONGEVITY * opensacred_rules::fight::survival(minutes) + f64::from(set)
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

/// What the window shows of the hero now.
fn sheet(
    texts: &Texts,
    name: &str,
    experience: &opensacred_rules::fight::Experience,
    (base, combat, health): (&Base, &Combat, &Health),
    (pack, holds): (&Pack, &opensacred_rules::fight::Holds),
    (foe, minutes): (Option<Foe>, u32),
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
        let listed = opensacred_rules::fight::listed_skills(base, level);
        (listed.clone(), listed)
    };
    let skills: Vec<(String, u32, u32)> = held
        .iter()
        .zip(&totals)
        .map(|(&(id, at), &(_, total))| (skill_name(id), total, at))
        .collect();
    let candidate_ids = base.learnable_now();
    let candidates: Vec<String> = candidate_ids.iter().copied().map(skill_name).collect();
    let pluses = pluses(
        experience,
        (skills.len(), candidates.len()),
        (attributes, learning),
    );
    // An attribute that the items raise above its own (`+0x22`): above the base grown by the level
    // with the points spent on it.
    let attribute_rows = (0..6)
        .map(|k| {
            let own = u32::from(base.attributes[k]);
            let grown = own + own * level.saturating_sub(1) / 10 + u32::from(base.extras[k]);
            let value = whole(combat.attributes[k]);
            // A creature that is no hero holds none of the bits (`+0x22`, 0 from `0x586C00`).
            (text(&(1090 + k).to_string()), value, hero && value > grown)
        })
        .collect();
    let sb = survival_share(minutes, holds.sets.survival);
    // A hit's damage, a half of the strike's with two weapons, as the strike deals it (`0x563FD0`
    // to `0x5641B0`, `Holds::share`, #3279).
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
    // The last foe's panel: its name its type's text (`0x44A1C0`).
    let foe_panel = foe.map_or_else(FoePanel::default, |foe| FoePanel {
        name: text(&foe.creature.to_string()),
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
        foe_panel,
        kinds,
        resistances: combat.resistance.map(|r| i64::from(whole(r + 0.5))),
        bonuses: (damage_bonus(combat), resistance_bonus(combat)),
        pace: whole(combat.pace),
        speed: whole(combat.speed.min(220.0)),
        // The share of the damage that the bonus raises, as the fight takes it, where the
        // original's line prints the whole curve (#1759; docs/decisions/interface.md, "Survival
        // bonus at its share of the damage").
        survival: per_cent(sb),
        skill_ids: held.iter().map(|&(id, _)| id).collect(),
        candidate_ids,
        description: None,
        shield: false,
        effects: None,
        art: ArtValues::default(),
        portrait: None,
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
/// to learn, else the skills held and the first empty slot while skills wait to be learnt.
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
    let shown = attribute_points > 0 || skill_points > 0 || learning;
    let rows = if !shown {
        0
    } else if attributes {
        if attribute_points > 0 { 6 } else { 0 }
    } else if learning {
        if to_learn > 0 { candidates } else { 0 }
    } else {
        held + usize::from(to_learn > 0 && held < 8)
    };
    (0..8).take(rows).collect()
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
    (images, assets, texts): (Res<UiImages>, Res<AssetServer>, Option<Res<Texts>>),
    (experience, arts, pack, foe, played): (
        Res<Experience>,
        Option<Res<HeroArts>>,
        Res<Pack>,
        Res<LastFoe>,
        Res<crate::drops::Survival>,
    ),
    (attributes, learning, portraits, rules, selected): (
        Res<Attributes>,
        Res<Learning>,
        Res<crate::talk::Portraits>,
        Res<Rules>,
        Res<crate::making::Selected>,
    ),
    heroes: Query<(&Base, &Combat, &Health, Option<&Holding>), With<Body>>,
    (followers, entries, data, request): (
        Query<
            (
                &Combat,
                &Health,
                &crate::ai::Mind,
                Option<&crate::fight::Points>,
            ),
            Without<Body>,
        >,
        Option<Res<bar::Entries>>,
        Option<Res<crate::game::Data>>,
        Option<Res<crate::game::Request>>,
    ),
    (pointer, ui_scale, screens): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    windows: Query<Entity, With<StatsWindow>>,
    mut last: Local<Option<Sheet>>,
) {
    let on = shown.is_some_and(|shown| shown.0);
    // The portrait of the column under the mouse, the hero's own first (`0x75B340`, #1546).
    let entries = entries.as_deref().map_or(&[][..], |entries| &entries.0[..]);
    let portrait = bar::column_point(&pointer, &ui_scale, &screens)
        .and_then(|at| bar::entry_under(at, entries.len() + 1));
    // A follower's: its own values, the player's last foe and none of the hero's own (#1546).
    let follower = portrait
        .and_then(|k| entries.get(k.checked_sub(1)?))
        .and_then(|&entity| followers.get(entity).ok())
        .zip(texts.as_deref().zip(data.as_deref()))
        .filter(|_| on)
        .and_then(|((combat, health, mind, points), (texts, data))| {
            let record = crate::game::record(&data.0.tables, mind.creature).ok()?;
            let base = Base::of(&record);
            let level = health.level;
            let experience = opensacred_rules::fight::Experience::of_creature(
                points.map_or_else(|| opensacred_rules::fight::level_start(level), |p| p.0),
                level,
            );
            let name = texts.named(&mind.creature.to_string()).unwrap_or_default();
            // No survival bonus raises its damages, which the fight raises for the hero alone
            // (docs/decisions/interface.md, "A follower's damage unraised"), and it has no art.
            let mut sheet = sheet(
                texts,
                name,
                &experience,
                (&base, combat, health),
                (&pack, &opensacred_rules::fight::Holds::default()),
                (foe.0, 0),
                (attributes.0, false, false),
            );
            sheet.art = art_values([[0.0; 2]; 4], 0.0);
            sheet.portrait = Some(false);
            Some(sheet)
        });
    let current = follower
        .or_else(|| {
            texts
                .as_deref()
                .zip(heroes.iter().next())
                .filter(|_| on)
                .map(|(texts, (base, combat, health, holding))| {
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
                        &experience.0,
                        (base, combat, health),
                        (&pack, &holds),
                        (foe.0, played.minutes()),
                        (attributes.0, learning.0, true),
                    );
                    sheet.shield = shield;
                    if portrait == Some(0) {
                        sheet.portrait = Some(true);
                    }
                    let damage = arts.as_deref().and_then(|arts| {
                        art_damage(
                            (arts, selected.0),
                            (combat, holding, base.extras),
                            experience.0.level,
                            &rules,
                        )
                    });
                    let set = holding.map_or(0.0, |holding| holding.0.sets.survival);
                    sheet.art = art_values(
                        damage.unwrap_or_default(),
                        survival_share(played.minutes(), set),
                    );
                    sheet
                })
        })
        .map(|mut sheet| {
            if let Some(at) = screen_point(&pointer, &ui_scale, &screens) {
                sheet.hover = hover_at(at - WINDOW.min, &sheet);
            }
            // The other list under C or a portrait, out of the learning mode, its "+" by the
            // shown creature's points (`0x6AAA1C`, `0x6AC310`, #1546).
            if sheet.hover == Hover::Block(Block::C) || sheet.portrait.is_some() {
                sheet.pluses = pluses_of(
                    (sheet.attribute_points, sheet.skill_points, sheet.to_learn),
                    (sheet.skills.len(), sheet.candidates.len()),
                    (!sheet.attributes, false),
                );
            }
            sheet.description = texts
                .as_deref()
                .and_then(|texts| description(texts, &sheet));
            sheet.effects = texts
                .as_deref()
                .and_then(|texts| effects(texts, &sheet, &rules));
            sheet
        });
    if *last == current {
        return;
    }
    for window in &windows {
        commands.entity(window).despawn();
    }
    *last = current.clone();
    let Some(sheet) = current else {
        return;
    };
    let font: Handle<Font> = assets.load(FONT);
    let window = commands
        .spawn((
            StatsWindow,
            UiName::new("UI_WND_STATS_CHAR"),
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
    let mut write = |text: &str, at: Vec2, width: f32, (colour, justify): (u32, JustifyContent)| {
        let mut boxed = bar::placed(at, Vec2::new(width, 18.0));
        boxed.flex_direction = FlexDirection::Row;
        boxed.justify_content = justify;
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
    write(&sheet.name, Vec2::new(8.0, 24.0), 180.0, (NAME, left));
    write(
        said(&sheet, "1070"),
        Vec2::new(8.0, 24.0),
        188.0,
        (WHITE, right),
    );
    write(
        &sheet.level.to_string(),
        Vec2::new(8.0, 24.0),
        220.0,
        (WHITE, right),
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
        upper_panel(&sheet, block, &mut write, &mut panel_icons);
    } else if !learning {
        write(header, Vec2::new(28.0, 49.0), 180.0, (0xA000_0000, centre));
        write(header, Vec2::new(26.0, 47.0), 180.0, (HEADER_TEXT, centre));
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
            for (row, name) in (1_u8..).zip(&sheet.candidates) {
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
        let mut row = 0_u8;
        for (name, total, base) in &sheet.skills {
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
            row += 1;
        }
        if sheet.to_learn > 0 {
            let y = 48.0 + ROW * f32::from(row + 1);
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
    // A skill's level's panel, line by line in the box, in the smaller font where they do not fit.
    if let Some(lines) = &sheet.effects {
        let (step, size) = effects_lettering(lines.len());
        for (k, (line, colour)) in (0_u8..).zip(lines) {
            let child = commands
                .spawn((
                    Text::new(line.clone()),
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
                    bar::placed(
                        DESCRIPTION.min + Vec2::new(0.0, step * f32::from(k)),
                        Vec2::new(DESCRIPTION.width(), step),
                    ),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(window).add_child(child);
        }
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
        let block = commands
            .spawn((
                Text::new(text.clone()),
                TextFont {
                    font: font.clone().into(),
                    font_size: FontSize::Px(FONT_SIZE),
                    ..default()
                },
                bevy::text::LineHeight::Px(ROW),
                TextLayout::new(bevy::text::Justify::Justified, LineBreak::WordBoundary),
                TextColor(argb(WHITE)),
                bar::placed(
                    DESCRIPTION.min + Vec2::new(0.0, ROW),
                    DESCRIPTION.size() - Vec2::new(0.0, ROW),
                ),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(window).add_child(block);
        finish(&mut commands, window, (&images, &assets), &sheet);
        return;
    }
    // The lower panel.
    let lines = [
        (
            222.0,
            said(&sheet, "1073"),
            format!("{}/{}", sheet.health.0, sheet.health.1),
        ),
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
        hero.pace = combat.pace_factor();
    }
    if let Some(arts) = arts {
        arts.skills = skills;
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
    shown: Option<Res<Shown>>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    (mut experience, mut learning, attributes, rules): (
        ResMut<Experience>,
        ResMut<Learning>,
        Res<Attributes>,
        Res<Rules>,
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
    if !shown.is_some_and(|shown| shown.0) || !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let points = experience.attribute_points > 0 || experience.skill_points > 0;
    if !(points || learning.0) {
        return;
    }
    let Some(at) = screen_point(&pointer, &ui_scale, &windows) else {
        return;
    };
    let Some(i) = (0_u8..8).find(|&i| {
        let corner = WINDOW.min + plus_at(i);
        Rect::from_corners(corner, corner + Vec2::splat(16.0)).contains(at)
    }) else {
        return;
    };
    plus.glowing = false;
    let Some((mut base, holding, effects, mut combat, mut regenerates, mut health, saddle)) =
        heroes.iter_mut().next()
    else {
        return;
    };
    let slot = usize::from(i);
    let level = experience.level;
    let spent = if experience.attribute_points > 0 && i <= 5 && attributes.0 {
        base.0.raise_attribute(slot, &mut experience.0)
    } else if !learning.0 {
        if attributes.0 {
            false
        } else if base.skills[slot] != 0 && experience.skill_points > 0 {
            base.0.raise_skill(slot, level, &mut experience.0)
        } else {
            if experience.to_learn() > 0 {
                learning.0 = true;
            }
            false
        }
    } else if !attributes.0 {
        learning.0 = false;
        base.learnable_now()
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

/// The console's `skills` (#1925), as the original's driver answers it: the hero's skill slots
/// that hold one, each one's skill, base and the items' bonus, then its skill points and skills
/// to learn; with `give`, the skill given first at its base whatever the points and the level
/// (`Base::give_skill`) and the hero's values made anew.
pub(crate) fn skills_command(
    world: &mut World,
    give: Option<(u8, u8)>,
) -> Result<Vec<String>, String> {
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
    if let Some((skill, at)) = give {
        if !base.0.give_skill(skill, at, &mut experience.0) {
            return Err(format!("no empty skill slot for the skill {skill}"));
        }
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
    let mut lines: Vec<String> = (0..8)
        .filter(|&slot| base.skills[slot] != 0)
        .map(|slot| {
            let bonus = match bonuses[slot] {
                0 => String::new(),
                bonus => format!("+{bonus}"),
            };
            format!(
                "slot {slot}: skill {} base {}{bonus}",
                base.skills[slot],
                base.levels[slot].max(1)
            )
        })
        .collect();
    lines.push(format!(
        "skill points {}, skills to learn {}",
        experience.skill_points,
        experience.to_learn()
    ));
    Ok(lines)
}

/// The learning mode left as the window shows (`0x6A5FA0`).
fn leave_learning(shown: Option<Res<Shown>>, mut learning: ResMut<Learning>) {
    if shown.is_some_and(|shown| shown.is_changed() && shown.0) {
        learning.0 = false;
    }
}

/// A left click on the header bar turns the upper panel between the skills and the attributes
/// (its flag `0x10`, `0x72B560`), with the bar's click (seen, #1671).
fn toggle(
    buttons: Res<ButtonInput<MouseButton>>,
    shown: Option<Res<Shown>>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    mut attributes: ResMut<Attributes>,
    mut sounds: MessageWriter<crate::sfx::Play>,
) {
    if !shown.is_some_and(|shown| shown.0) || !buttons.just_pressed(MouseButton::Left) {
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
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    images: Res<UiImages>,
    mut sounds: MessageWriter<crate::sfx::Play>,
) {
    let Some(mut shown) = shown.filter(|shown| shown.0) else {
        return;
    };
    if !buttons.just_pressed(MouseButton::Left) {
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
    shown: Option<Res<Shown>>,
    (pointer, ui_scale, windows): (Res<Pointer>, Res<UiScale>, Query<&Window>),
    mut pack: ResMut<Pack>,
    heroes: Query<(&Transform, &Body)>,
    (assets, tables, mut dice): (
        Res<AssetServer>,
        Option<Res<crate::drops::Tables>>,
        ResMut<crate::drops::Dice>,
    ),
) {
    if !shown.is_some_and(|shown| shown.0) || !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let Some(at) = screen_point(&pointer, &ui_scale, &windows) else {
        return;
    };
    if !WINDOW.contains(at) || !GOLD_LINE.contains(at) {
        return;
    }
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
            .init_resource::<LastFoe>()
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
                        close,
                        toggle.run_if(crate::cinema::free),
                        spend,
                        drop_gold,
                        show,
                    )
                        .chain(),
                    (play, record_levels).in_set(crate::frame::Playing),
                )
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_win_counts_on_its_difficulty_up_to_254_and_the_scripts_mode_27_gives_one() {
        use opensacred_rules::drops::Difficulty;
        let mut wins = Wins::default();
        wins.win(Difficulty::Silver);
        wins.win(Difficulty::Silver);
        wins.win(Difficulty::Niobium);
        assert_eq!(wins.0, [0, 2, 0, 0, 1]);
        let mut most = Wins([253, 0, 0, 0, 0]);
        most.win(Difficulty::Bronze);
        most.win(Difficulty::Bronze);
        assert_eq!(most.0[0], 254);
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
        assert_eq!(app.world().resource::<Wins>().0, [0, 0, 1, 0, 0]);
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
    fn the_selected_arts_line_raises_its_totals_and_its_panel_its_kinds() {
        // A weapon art's: each kind's ends `f·d + 0.5`, the kinds of no damage 0.5 each.
        let weapon = art_values([[10.5, 18.5], [0.5, 0.5], [0.5, 0.5], [0.5, 0.5]], 0.0);
        assert_eq!(weapon.line, (12, 20));
        assert_eq!(
            weapon.rows,
            [Some((10, 18)), Some((0, 0)), Some((0, 0)), Some((0, 0))]
        );
        assert_eq!(weapon.total, Some((10, 18)));
        assert!(weapon.icons);
        // A spell's: its kinds of no damage `-`, its line half up.
        let spell = art_values([[57.0, 57.0], [0.0; 2], [22.0, 22.0], [0.0; 2]], 0.0);
        assert_eq!(spell.line, (79, 79));
        assert_eq!(spell.rows, [Some((57, 57)), None, Some((22, 22)), None]);
        assert_eq!(spell.shares, [255, 0, 98, 0]);
        // No art: `0-0` on the line, `-` in the panel.
        let none = art_values([[0.0; 2]; 4], 10.0);
        assert_eq!((none.line, none.total), ((0, 0), None));
        // The survival bonus's share of the damage, as the fight takes it, on the line and the
        // panel alike (#1761): a curve of 20 raises by 10.
        let raised = art_values([[100.0, 100.0], [0.0; 2], [0.0; 2], [0.0; 2]], 10.0);
        assert_eq!(raised.line, (110, 110));
        assert_eq!(raised.rows[0], Some((110, 110)));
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
    fn a_foes_kinds_take_their_shares_of_the_sum() {
        assert_eq!(of_total([30.0, 10.0, 0.0, 0.0]), [191, 63, 0, 0]);
        assert_eq!(of_total([0.0; 4]), [0; 4]);
        // The bonus of a multiplier of 1.5 on one kind and 1 on another of the same own value.
        assert_eq!(bonus(20.0, 25.0), 25);
        assert_eq!(bonus(0.0, 5.0), 0);
        assert_eq!(bonus(20.0, 19.9), 0);
    }

    #[test]
    fn the_history_keeps_a_record_for_each_level_passed() {
        let record = |gold| LevelRecord {
            gold,
            damages: [31, 0, 0, 0],
            resistances: [2, 2, 1, 0],
        };
        let mut history = History::default();
        // From 1 to 3: the levels 1 and 2, alike.
        history.rise(1, 3, record(10));
        history.rise(3, 4, record(20));
        let points = history.points(record(30));
        assert_eq!(
            points.iter().map(|p| p.gold).collect::<Vec<_>>(),
            [10, 10, 20, 30]
        );
        assert_eq!((points[0].damage(), points[0].resistance()), (31, 5));
        let now = LevelRecord::of(
            [[30.2, 33.0], [0.0; 2], [0.0; 2], [0.0; 2]],
            [2.65, 2.14, 1.82, 2.07],
            0,
            1.0,
        );
        assert_eq!((now.damage(), now.resistance()), (31, 7));
        // With two weapons a hit's half: 15.1 and 16.5 rounded, 15 and 17, their mean 16 (#3279).
        let two = LevelRecord::of(
            [[30.2, 33.0], [0.0; 2], [0.0; 2], [0.0; 2]],
            [2.65, 2.14, 1.82, 2.07],
            0,
            0.5,
        );
        assert_eq!((two.damage(), two.resistance()), (16, 7));
    }

    #[test]
    fn the_kills_keep_the_latest_sixteen_and_the_counts_by_type() {
        let foe = |creature, level| Foe {
            creature,
            level,
            ..Foe::default()
        };
        let mut kills = Kills::default();
        kills.record(foe(76, 2), (70, 27));
        kills.record(foe(76, 3), (66, 32));
        kills.record(foe(76, 3), (60, 40));
        kills.record(foe(50, 1), (90, 10));
        kills.record(foe(40, 1), (90, 10));
        // The level's first kill keeps its chances.
        assert_eq!(
            kills.frequent()[0],
            (
                76,
                Kind {
                    count: 3,
                    level: 3,
                    hit: 66,
                    its_hit: 32,
                }
            )
        );
        // Among equal counts the lower type first.
        assert_eq!(kills.frequent()[1].0, 40);
        assert_eq!(kills.latest().next().map(|foe| foe.creature), Some(40));
        for i in 0..20 {
            kills.record(foe(100 + i, 1), (50, 50));
        }
        assert_eq!(kills.latest.len(), LATEST);
        assert_eq!(kills.latest().count(), LISTED);
        assert_eq!(kills.frequent().len(), FREQUENT);
        // No counts for the types from 768 on.
        kills.record(foe(800, 1), (50, 50));
        assert!(!kills.types.contains_key(&800));
    }

    #[test]
    fn the_tally_counts_up_to_its_most_and_writes_the_time_played() {
        let mut tally = Tally {
            kills: MOST - 1,
            ..Tally::default()
        };
        tally.killed();
        tally.killed();
        tally.rose();
        assert_eq!((tally.kills, tally.rises), (MOST, 1));
        tally.played = 30.9;
        assert_eq!(tally.played(), "0:00:30");
        tally.played = 3.0 * 3600.0 + 7.0 * 60.0 + 5.0;
        assert_eq!(tally.played(), "3:07:05");
    }

    #[test]
    fn the_survival_bonus_grows_with_the_minutes_played() {
        let survival = opensacred_rules::fight::survival;
        assert!(survival(0).abs() < 1e-9);
        assert!(survival(1).abs() < 1e-9);
        assert!((survival(121) - 50.0).abs() < 1e-9);
        // A damage of 30 after 121 minutes: the fight's half of 50, 30·25·0.01 + 30 + 0.5;
        // with set 28 whole on bronze 10 more.
        assert_eq!(raised(30.0, survival_share(121, 0.0)), 38);
        assert_eq!(raised(30.0, survival_share(121, 10.0)), 41);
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
    }

    #[test]
    fn the_shares_are_of_the_greatest() {
        assert_eq!(shares([3.0, 2.0, 0.0, 0.0]), [255, 170, 0, 0]);
        assert_eq!(shares([0.0; 4]), [0; 4]);
    }
}
