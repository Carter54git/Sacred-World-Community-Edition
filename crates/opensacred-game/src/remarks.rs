//! The hero's remarks outside the fight (#1176; docs/re/sound.md, "The hero's comments"): lines
//! by name that the sound manager's event 9 and its `0x696060` play as the scripts, the world and
//! the player give them cause (`0x693FE0`), at the hero in the middle, at the sample's own rate.
//!
//! On the quests and on idling (#1246), each stopping the line by name that plays, the comments'
//! clock left alone: `GETNQ` as a side quest is taken in a talk (`0x46C160`), `REJECTNQ` at the
//! scripts' `RejectQuest`, and `CANCELMYIDLE` once the play has run 120 s without the player's
//! input (`0x424A60`).
//!
//! On the land (#1247), each case with its timer (`+0x14`, by the event's sub-command), which every
//! frame runs on: `REGIONTOOSTRONG` or `REGIONTOOWEAK` as the hero crosses into another area of a
//! level 5 above its own or 3 below (`0x6263B0`), stopping the line by name; `REGIONPACIFIED`, out
//! of the fight, at the same crossing into an area pacified and at the scripts' `RegionFrei`; and
//! `COMEINTOTOWN` or `COMEINTOVILLAGE`, out of the fight and once in 300 s, as it steps onto a
//! settlement's ground outside the dungeons (`0x593CE0`), waiting for silence and for its line's
//! wait, setting the clock back and making the line wait 60 s.
//!
//! On the quests' places (#1563): `APPROACHQLOC` as the hero walks within 1,500 world units
//! (strictly `< 1500`) on both axes of the centre of the newest main quest's target's cell, else
//! the newest side quest's, posted once until it is near neither (a latch of the entry's index,
//! which the log's first entry never holds, so that it posts at every step, `0x593CE0`); its case
//! out of the fight, every post setting its timer back, speaking past 180 s one time in four
//! (`0x67D1D0`), waiting for silence and for its line's wait as the settlement's.
//!
//! On the strikes (#1673): `NOARMOR<kind>` as the hero takes a strike that its armour did not
//! resist and `NOWEAPON<kind>` as its weak strike does not get through (`fight`'s resolution,
//! `0x56DE0C`, `0x56DF73`), lost within 400 s of the last comment, else said with no roll and the
//! comments' clock set back (`0x67F38B`, `0x67EF8C`).
//!
//! On a hireling's hands (#1733): the hireling given an item through its portrait says one of its
//! four lines of an item worse than its hands' old ones, or of one better, by its name's key
//! (`mercenaries`, the event (8, `0x10`)), while no line by name plays, the comments' clock set
//! back.
//!
//! On a full backpack (#1324): `CANTCARRYMORE` as an item picked up finds no room in the backpack
//! (`pickup`, `0x558080`) or one sent into a weapon set finds no half (`sets`), the event (8, 3),
//! in the fight or out of it, its case's timer made at 2.1 s and letting it speak past 2.0 s,
//! stopping the line by name.
//!
//! On a click (#1674): a press of the left or the right button on a living hired follower — a
//! hireling of the types 361, 368 and 224, or a companion by the beginning of its name's text —
//! that the cursor picks, says one of that creature's four click lines (the event (9, `0x5C`),
//! `0x67E645`), while no line by name plays.

use crate::sfx::PlayMiles;
use std::collections::HashMap;

use bevy::input::keyboard::KeyboardInput;
use bevy::input::mouse::{MouseButtonInput, MouseWheel};
use bevy::log::debug;
use bevy::prelude::{
    App, AssetServer, Assets, ButtonInput, CursorMoved, Entity, GlobalTransform,
    IntoScheduleConfigs, Message, MessageReader, MessageWriter, MouseButton, NonSend, OnEnter,
    Plugin, Query, Res, ResMut, Resource, Time, Transform, Update, Vec2, Vec3, With, Without,
};
use bevy_kira_audio::prelude::{AudioChannel, AudioInstance};
use opensacred_rules::quests::{self, Marker};
use opensacred_rules::spawning::Rng;

use crate::ai::Mind;
use crate::daynight::Dungeons;
use crate::events::{PlayNoted, Played};
use crate::fight::Health;
use crate::frame::{Playing, Unpaused};
use crate::game::{AppState, Data};
use crate::hero::{self, Body};
use crate::npcs::{Dies, Npcs};
use crate::sfx::{self, Sfx};
use crate::terrain::Heights;
use crate::voices::{self, NamedLine, Voices};
use crate::{music, paths, scripts};

/// A remark of the hero's, which a module asks for.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Remark {
    /// `GETNQ` (9, `0x40`): a side quest entered in a talk.
    TakesQuest,
    /// `REJECTNQ`: the scripts' `RejectQuest` (126, `0x696060`).
    RejectsQuest,
    /// `CANCELMYIDLE` (9, `0x100`): 120 s of play without the player's input.
    Idles,
    /// `REGIONTOOSTRONG` or `REGIONTOOWEAK` (9, `0x30`): an area's border crossed into a land too
    /// strong or too weak for the hero.
    Region { strong: bool },
    /// `REGIONPACIFIED` (9, `0x35`): an area pacified come into, or one that the scripts'
    /// `RegionFrei` pacifies, `forced` past the case's timer.
    Pacified { forced: bool },
    /// `COMEINTOTOWN` or `COMEINTOVILLAGE` (9, `0xCC`): a settlement's ground entered, or left.
    Settlement { entering: bool },
    /// `CANTCARRYMORE` (8, 3): an item picked up that finds no room in the backpack (`0x558080`,
    /// #1324).
    CantCarry,
    /// `APPROACHQLOC` (9, `0x3F`): the hero come near the newest quests' places (#1563).
    Approach,
    /// `NOARMOR<kind>` (9, `0xCA`): a strike that the hero's armour did not resist, of the kind 1
    /// normal, 2 fire, 3 magic or 4 poison (`0x56DE0C`, #1673).
    Armour { kind: u8 },
    /// `NOWEAPON<kind>` (9, `0xCB`): the hero's strike that its weapon's kind did not drive
    /// through (`0x56DF73`, #1673).
    Weapon { kind: u8 },
    /// A creature of the type `creature` clicked on (9, `0x5C`, from the mouse handler
    /// `0x6172C0`, #1674): a hireling's or a companion's click line.
    Click { creature: u32, entity: Entity },
    /// A hireling of the name's key `key` (`sdk_REFKEY`) given an item through its portrait,
    /// which compares with its hands' old ones as `value` hundredths (8, `0x10`, from `0x6D6760`,
    /// `opensacred_rules::equipment::compared`; #1733).
    Equipment { key: u32, value: u32 },
}

/// The hirelings whose clicks speak by their types, and the stems of their lines (`0x67E645`).
const CLICKED_TYPES: [(u32, &str); 3] = [(361, "GARGADUKNQ"), (368, "PRUTUKNQ"), (224, "VILYANQ")];
/// The companions whose clicks speak by their names: the key of a text that begins with the
/// name the original compares, that name's count of characters, and the stem of their lines. The
/// original compares the beginning of the creature's name, of that count, with the name
/// (`basic_string::compare(0, n, name)`, `0x691460`, from `0x67E83F`), so that a longer name that
/// begins with it speaks too, as the Wood Elf's companion's of the keys 17443 and 17459 (#2860);
/// the game takes the name from the key's text, and holds none of its own.
const CLICKED_NAMES: [(&str, usize, &str); 7] = [
    ("699", 14, "VILYA"),
    ("697", 8, "SHAREEFA"),
    ("17442", 10, "LAURELIN"),
    ("17443", 6, "MAEGAL"),
    ("77", 6, "GLUBBA"),
    ("323", 9, "ROCHEFORD"),
    ("83", 6, "WILBUR"),
];
/// The companions whose names the original compares in German, "Novizin" and "Prinz Valor", which
/// match no English text, so that it never plays their lines (#2652): the texts of the keys of
/// those names compared instead, the novice's 677 to 679 (her lines of an item given are of those
/// keys, [`EQUIPMENT_LINES`]) and Prince Valor's 322 (**hypothesis**: no German texts to compare;
/// docs/decisions/sound.md, "Companions' click lines by their names' keys").
const CLICKED_KEYS: [(&str, &str); 4] = [
    ("677", "NOVIZIN"),
    ("678", "NOVIZIN"),
    ("679", "NOVIZIN"),
    ("322", "VALOR"),
];

/// The line `n`, from 0, of the four that a click on a creature of the type `creature` and of the
/// name's text `name` says (`0x67E645`): a hireling's by its type, else a companion's by the
/// beginning of its name, a key's text's of [`CLICKED_NAMES`], or by the whole text of a key of
/// [`CLICKED_KEYS`] (`named` gives a key's text); none of another. The companion 83's first is its
/// sample's name, `SFX_CLICKMYSHWILBUR_1`, where the original's code writes it with an underscore
/// that no sample has, `SFX_CLICKMYSH_WILBUR_1`, and never plays it (#2684; docs/decisions/sound.md,
/// "Wilbur's first click line named right").
fn click_line(
    creature: u32,
    name: Option<&str>,
    n: u32,
    named: &dyn Fn(&str) -> Option<String>,
) -> Option<String> {
    let n = n + 1;
    if let Some((_, stem)) = CLICKED_TYPES.iter().find(|&&(kind, _)| kind == creature) {
        return Some(format!("SOUND_FX_{stem}_HIRELING_ONCLICK{n:02}"));
    }
    let name = name?;
    let keyed = CLICKED_KEYS
        .iter()
        .find(|&&(key, _)| named(key).as_deref() == Some(name))
        .map(|&(_, stem)| stem);
    let stem = CLICKED_NAMES
        .iter()
        .find(|&&(key, count, _)| named(key).is_some_and(|text| begins(name, &text, count)))
        .map(|&(_, _, stem)| stem)
        .or(keyed)?;
    Some(format!("SOUND_FX_SFX_CLICKMYSH{stem}_{n}"))
}

/// Whether `name` begins with the first `count` characters of `text`, which holds that many.
fn begins(name: &str, text: &str, count: usize) -> bool {
    let mut head = text.chars();
    let mut name = name.chars();
    (0..count).all(|_| matches!((head.next(), name.next()), (Some(a), Some(b)) if a == b))
}

/// The hirelings' lines of an item given (the case of (8, `0x10`)): by the keys of their names
/// from the first to the last, the first sound id of their four lines of an item worse than their
/// hands' old ones and of their four of one better, each four in a row.
const EQUIPMENT_LINES: [(u32, u32, u32, u32); 10] = [
    (77, 77, 19243, 19271),
    (83, 83, 19267, 19295),
    (224, 224, 20842, 20846),
    (322, 322, 19259, 19287),
    (323, 323, 19251, 19279),
    (361, 361, 20704, 20708),
    (368, 368, 20781, 20785),
    (677, 679, 19247, 19275),
    (697, 697, 19255, 19283),
    (699, 699, 19263, 19291),
];
/// The values below which an item given is worse, and from which it is better; between them the
/// hireling says nothing.
const WORSE_BELOW: u32 = 41;
const BETTER_FROM: u32 = 70;

/// The sound id of the line `n`, from 0, of the four that a hireling of the name's key `key` says
/// of an item given that compares as `value` (the case of (8, `0x10`)); none between the bands or
/// for another key.
fn equipment_line(key: u32, value: u32, n: u32) -> Option<u32> {
    let &(.., worse, better) = EQUIPMENT_LINES
        .iter()
        .find(|&&(first, last, ..)| (first..=last).contains(&key))?;
    let first = match value {
        v if v < WORSE_BELOW => worse,
        v if v >= BETTER_FROM => better,
        _ => return None,
    };
    Some(first + n)
}

/// The kinds' words of the `NOARMOR` and `NOWEAPON` lines, from the kind 1.
const KIND_WORDS: [&str; 4] = ["NORMAL", "FIRE", "MAGIC", "POISON"];
/// The seconds since the last comment below which the strike's comments are lost (`0x67F38B`,
/// the double 400 at `0x891A50`).
const DAMAGE_COMMENT_AFTER: f64 = 400.0;

impl Remark {
    /// How many lines a class has, one of which `rand() %` this picks.
    fn count(self) -> u32 {
        match self {
            Self::TakesQuest | Self::RejectsQuest => 11,
            Self::Idles => 14,
            Self::Region { .. } => 6,
            Self::Pacified { .. } => 1,
            Self::Settlement { .. } => 12,
            Self::CantCarry => 11,
            Self::Approach => 6,
            Self::Armour { .. } | Self::Weapon { .. } => 1,
            Self::Click { .. } | Self::Equipment { .. } => 4,
        }
    }

    /// The name of the line `n`, from 0, of the hero of the type `creature`: none of
    /// `REJECTNQ` for the Dwarf and the Daemon, whose lines `0x696060`'s table of seven classes
    /// leaves out.
    fn name(self, creature: u32, n: u32) -> Option<String> {
        let class = voices::class(creature)?;
        let n = n + 1;
        Some(match self {
            Self::TakesQuest => format!("SOUND_FX_GETNQ{class}{n:02}"),
            Self::RejectsQuest if creature > 7 => return None,
            Self::RejectsQuest => format!("SOUND_FX_REJECTNQ{class}{n:02}"),
            Self::Idles => format!("SOUND_FX_CANCELMYIDLE_{n:02}_{class}"),
            // The Gladiator's first too weak line is his own, where the original's merged tails
            // play his first too strong one (`0x67C9F6`; docs/decisions/sound.md, "Gladiator's
            // first too weak line his own").
            Self::Region { strong } => {
                let stem = if strong { "STRONG" } else { "WEAK" };
                format!("SOUND_FX_REGIONTOO{stem}_{n:02}_{class}")
            }
            Self::Pacified { .. } => format!("SOUND_FX_REGIONPACIFIED01_{class}"),
            // The Dwarf's table names a tenth and an eleventh that the sound data lacks, silent.
            Self::CantCarry => format!("SOUND_FX_CANTCARRYMORE{n:02}_{class}"),
            Self::Approach => format!("SOUND_FX_APPROACHQLOC{n:02}_{class}"),
            // One line of each kind for each class (`0x67F38B`, `0x67EF8C`).
            Self::Armour { kind } | Self::Weapon { kind } => {
                let word = KIND_WORDS.get(usize::from(kind.checked_sub(1)?))?;
                let stem = if matches!(self, Self::Armour { .. }) {
                    "NOARMOR"
                } else {
                    "NOWEAPON"
                };
                format!("SOUND_FX_{stem}{word}_{class}")
            }
            // The clicked creature's own line, of its type or its name ([`click_line`]), and the
            // hireling's by its sound id ([`equipment_line`]).
            Self::Click { .. } | Self::Equipment { .. } => return None,
            // Six of the town, then six of the village, by consecutive ids: the Wood Elf, who
            // lacks her fifth of the village, says her fourth for it.
            Self::Settlement { .. } if n <= 6 => format!("SOUND_FX_COMEINTOTOWN_{n:02}_{class}"),
            Self::Settlement { .. } => {
                let n = if creature == WOOD_ELF && n == 11 {
                    4
                } else {
                    n - 6
                };
                format!("SOUND_FX_COMEINTOVILLAGE_{n:02}_{class}")
            }
        })
    }

    /// The key of its case's timer, the event's sub-command, if it has one.
    fn timer(self) -> Option<u8> {
        match self {
            Self::Region { .. } => Some(REGION),
            Self::Pacified { .. } => Some(PACIFIED),
            Self::Settlement { .. } => Some(SETTLEMENT),
            Self::CantCarry => Some(CANT_CARRY),
            Self::Approach => Some(APPROACH),
            _ => None,
        }
    }
}

/// The type of the Wood Elf.
const WOOD_ELF: u32 = 5;
/// The cases' timers, by the event's sub-command.
const REGION: u8 = 0x30;
const PACIFIED: u8 = 0x35;
const SETTLEMENT: u8 = 0xCC;
/// The timer of the event (8, 3), its sub-command.
const CANT_CARRY: u8 = 3;
const APPROACH: u8 = 0x3F;
/// How near a quest's place the hero comes, in world units on both axes (`0x593CE0`), and the
/// seconds its case waits since its last post (`0x67D1D0`).
const NEAR_QUEST: f32 = 1_500.0;
const APPROACH_AFTER: f64 = 180.0;
/// How long the play runs without the player's input before the hero remarks on it, in seconds
/// (`0x424A60`).
const IDLE: f64 = 120.0;
/// How far a hostile creature stands from the hero, in the place's pixels, for the hero to be in a
/// fight (`0x678F80`).
const FIGHT_WITHIN: i32 = 800;
/// The flag of a settlement's ground in a cell's flags (`+0x1E` bit 1, docs/02 §5.2).
const SETTLED: u8 = 2;

/// The seconds of play since the player's last input or the last idle remark (`cStatsManager`'s
/// clock `+0x56F8` against its stamp `+0x5714`), the cases' timers, the sectors' areas, the
/// sector and the cell the hero stood in at the last frame, and the remarks' rolls.
#[derive(Resource)]
struct Remarks {
    idle: f64,
    timers: HashMap<u8, f64>,
    areas: HashMap<(u32, u32), u8>,
    sector: Option<(u32, u32)>,
    /// The hero's cell as last seen, and how many times it had been put somewhere then
    /// (`hero::Body::placed`).
    cell: Option<(paths::Cell, u32)>,
    /// The index of the entry whose place the hero came near (`0xAD4400`), 0 for none.
    near: usize,
    dice: Rng,
}

impl Default for Remarks {
    fn default() -> Self {
        Self {
            idle: 0.0,
            timers: HashMap::new(),
            areas: HashMap::new(),
            sector: None,
            cell: None,
            near: 0,
            dice: crate::seed::dice(0x1246),
        }
    }
}

impl Remarks {
    /// `0x691700(key, limit, made, 1)`: whether the timer `key`, made at `made`, is past
    /// `limit`, which then starts it again.
    fn passes(&mut self, key: u8, limit: f64, made: f64) -> bool {
        let timer = self.timers.entry(key).or_insert(made);
        if *timer > limit {
            *timer = 0.0;
            return true;
        }
        false
    }

    /// Whether the case of `remark` lets it speak, its timers moved as the case moves them; a
    /// case out of the fight's only `calm`.
    fn lets(&mut self, remark: Remark, calm: bool) -> bool {
        match remark {
            Remark::Region { .. } => self.passes(REGION, 40.0, 41.0),
            Remark::Pacified { forced } => {
                if !calm {
                    return false;
                }
                let timer = *self.timers.entry(PACIFIED).or_insert(0.0);
                if !(forced || timer > 40.0) {
                    return false;
                }
                self.timers.insert(PACIFIED, 0.0);
                self.timers.insert(REGION, 30.0);
                true
            }
            Remark::Settlement { entering } => {
                calm && self.passes(SETTLEMENT, 300.0, 41.0) && entering
            }
            // Made at 2.1 s, past 2.0 s (`0x691610(3, 2.1)`), then 0.
            Remark::CantCarry => self.passes(CANT_CARRY, 2.0, 2.1),
            // Out of the fight, every post setting the timer back, made at 0; past 180 s one
            // time in four (`0x67D1D0`).
            Remark::Approach => {
                if !calm {
                    return false;
                }
                let timer = self.timers.insert(APPROACH, 0.0).unwrap_or(0.0);
                timer > APPROACH_AFTER && self.dice.below(4) == 0
            }
            _ => true,
        }
    }
}

/// Sets the idle clock back at every key, mouse button, wheel and motion of the cursor
/// (`0x423FD0`, which the engine's events of the kinds 1 to 4 and two input handlers call;
/// **hypothesis**: the keys and the mouse, its motion among them).
fn input(
    mut remarks: ResMut<Remarks>,
    mut keys: MessageReader<KeyboardInput>,
    mut buttons: MessageReader<MouseButtonInput>,
    mut wheel: MessageReader<MouseWheel>,
    mut moved: MessageReader<CursorMoved>,
) {
    let any = keys.read().count() + buttons.read().count() + wheel.read().count();
    if any + moved.read().count() > 0 {
        remarks.idle = 0.0;
    }
}

/// Starts the idle clock and the hero's places with each game, and takes the sectors' areas. The
/// remarks' timers and the latch of the place come near stay from a game before, as the
/// original's do: only the approach writes the latch (`0xAD4400` at `0x59410A` and `0x594174`,
/// read 2026-11-18 for #2829), and the timers are the sound manager's (`0x691700`; **hypothesis**:
/// it keeps them through the games of a run).
fn begin(mut remarks: ResMut<Remarks>, data: Option<Res<Data>>) {
    remarks.idle = 0.0;
    remarks.sector = None;
    remarks.cell = None;
    if let Some(data) = data {
        remarks.areas = data
            .0
            .world
            .sectors
            .iter()
            .map(|s| ((s.x, s.y), s.area))
            .collect();
    }
}

/// Runs the idle clock while the play runs with a hero, and past [`IDLE`] asks for the remark
/// and starts it again (`0x424A60`).
fn idle(
    mut remarks: ResMut<Remarks>,
    time: Res<Time>,
    heroes: Query<(), With<Body>>,
    mut posts: MessageWriter<Remark>,
) {
    if !heroes.is_empty() && idles(&mut remarks.idle, f64::from(time.delta_secs())) {
        posts.write(Remark::Idles);
    }
}

/// A frame of `seconds` on the idle clock `idle`: whether it passed [`IDLE`], the clock then
/// started again.
fn idles(idle: &mut f64, seconds: f64) -> bool {
    *idle += seconds;
    if *idle > IDLE {
        *idle = 0.0;
        return true;
    }
    false
}

/// The remark of a crossing from an area of the level `before` into one of the level `after` by a
/// hero of the level `hero` (`0x62686D`–`0x6268A3`): too strong where the new level stands above
/// the hero's plus 5 and the one before did not reach it, else too weak where the new stands below
/// the hero's less 3 and the one before above it, never for a hero below the level 3.
fn region(before: u32, after: u32, hero: u32) -> Option<Remark> {
    if before < hero + 5 && after > hero + 5 {
        return Some(Remark::Region { strong: true });
    }
    let weak = hero.checked_sub(3)?;
    (before > weak && after < weak).then_some(Remark::Region { strong: false })
}

/// The areas' table's entry that tells whether the area `area` stands pacified: its region's,
/// the number that the scripts' `RegionFrei` pacifies, none for an area of no region; the
/// original's pass looks the table up by the area itself, so that its remark tells another
/// land's peace (`0x6268B5`; docs/decisions/sound.md, "Pacified land told by its region").
fn pacified_entry(area: u8) -> Option<u8> {
    u8::try_from(quests::region(area))
        .ok()
        .filter(|&region| region != 0)
}

/// Asks for the land's remarks as the hero moves (#1247): at a sector of another area, the
/// region's by the two sectors' levels against the hero's, then the pacified area's where the new
/// area is pacified and the one before not (`0x6263B0`, the world view's centre sector, here the
/// hero's); at a cell stepped into near the newest quests' places, the approach's, once until
/// it is near neither (#1563); at a cell that comes onto a settlement's ground or leaves it,
/// outside the dungeons, the settlement's (`0x593CE0`); neither where it was put rather than
/// walked, a teleport's landing being no step.
fn land(
    mut remarks: ResMut<Remarks>,
    heroes: Query<(&Transform, &Body, Option<&Health>)>,
    (npcs, dungeons, heights): (Option<Res<Npcs>>, Option<Res<Dungeons>>, Res<Heights>),
    (scripts, seek): (Option<NonSend<scripts::Live>>, crate::compass::Seek),
    mut posts: MessageWriter<Remark>,
) {
    let Ok((at, body, health)) = heroes.single() else {
        return;
    };
    let (x, z) = (at.translation.x, at.translation.z);
    let sector = music::sector_of(x, z);
    if let Some(before) = remarks.sector.replace(sector)
        && before != sector
    {
        let area = |sector| remarks.areas.get(&sector).copied().unwrap_or(0);
        let (was, is) = (area(before), area(sector));
        if was != is {
            let level = |sector| npcs.as_ref().map_or(0, |npcs| npcs.level(sector));
            let hero = health.map_or(1, |health| health.level);
            debug!(
                "remarks: the hero of the level {hero} crosses from the area {was} of the level {}                  into the area {is} of the level {}",
                level(before),
                level(sector)
            );
            if let Some(remark) = region(level(before), level(sector), hero) {
                posts.write(remark);
            }
            let pacified = |area| {
                pacified_entry(area)
                    .is_some_and(|entry| scripts.as_ref().is_some_and(|live| live.pacified(entry)))
            };
            if pacified(is) && !pacified(was) {
                posts.write(Remark::Pacified { forced: false });
            }
        }
    }
    let cell = paths::cell_of(x, z);
    // A cell walked into from another, not one it was put on.
    let stepped = remarks
        .cell
        .replace((cell, body.placed()))
        .filter(|&(before, placed)| before != cell && placed == body.placed())
        .map(|(before, _)| before);
    // The newest quests' places (`0x593CE0`, `0x4A61A1`): checked on walk steps (including
    // sub-cell and post-teleport steps), aiming directly at the target inside a hidden sector so
    // an outside target never triggers at the dungeon exit, and via `shown_at` outside; strictly
    // `< NEAR_QUEST` on both axes, skipping finished and unpinned quests
    // (docs/decisions/sound.md, "Quest approach remarks skip finished and unpinned quests");
    // posted while the latch holds no entry, which the log's first entry leaves so.
    if body.moving().is_some() {
        let inside = dungeons.as_deref().is_some_and(|dungeons| {
            let (Ok(sx), Ok(sy)) = (i32::try_from(sector.0), i32::try_from(sector.1)) else {
                return false;
            };
            dungeons.hides((sx, sy))
        });
        let near = scripts.as_ref().and_then(|live| {
            [Marker::Main, Marker::Side].into_iter().find_map(|marker| {
                let (entry, compass) = live.marked_entry(marker)?;
                let (quest, _) = live.quests().marked(marker)?;
                let target = if inside {
                    seek.target_of(compass)?
                } else {
                    seek.shown_at(live, quest, compass)?
                };
                near_quest(target, (x, z)).then_some(entry)
            })
        });
        match near {
            Some(entry) if remarks.near == 0 => {
                debug!("remarks: the hero comes near the place of the log's entry {entry}");
                remarks.near = entry;
                posts.write(Remark::Approach);
            }
            Some(_) => {}
            None => remarks.near = 0,
        }
    }
    if let Some(before) = stepped
        && !dungeons.is_some_and(|dungeons| dungeons.sector(sector))
    {
        let settled = |cell| {
            heights
                .flags(cell)
                .is_some_and(|flags| flags & SETTLED != 0)
        };
        let entering = settled(cell);
        if settled(before) != entering {
            debug!(
                "remarks: the hero {} a settlement's ground at {cell:?}",
                if entering { "comes onto" } else { "leaves" }
            );
            posts.write(Remark::Settlement { entering });
        }
    }
}

/// Whether the hero at `at` stands out of the fight (`0x678F80`): `engaged == 0` and no living
/// hostile non-follower record within [`FIGHT_WITHIN`] (unless dying, state 6) nor in an active
/// fight state (1 striking, 3 coming, 4 following) at any distance.
pub(crate) fn calm<'a>(
    engaged: usize,
    at: Vec3,
    creatures: impl IntoIterator<Item = (&'a GlobalTransform, &'a Mind, Option<&'a voices::Motions>)>,
) -> bool {
    if engaged != 0 {
        return false;
    }
    !creatures.into_iter().any(|(place, mind, motions)| {
        if !mind.hostile() || mind.flags & opensacred_rules::minds::FOLLOWS != 0 {
            return false;
        }
        let dying = motions.is_some_and(voices::Motions::is_dying);
        let active = motions.is_some_and(voices::Motions::is_active_fight);
        active || (!dying && sfx::screen_distance(place.translation(), at) < FIGHT_WITHIN)
    })
}

/// Plays the remarks asked for, each as its case lets it (`Remarks::lets`): one of the class's
/// lines by `rand()`, by name, at the hero; the settlement's and the approach's waiting for
/// silence and for their line's wait, setting the comments' clock back and making the line wait
/// 60 s; a click's and a hireling's only while no line by name plays; the others stopping the
/// line by name that plays (`0x693FE0`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries with their filters"
)]
fn remark(
    mut posts: MessageReader<Remark>,
    (mut remarks, mut voices, engaged, time): (
        ResMut<Remarks>,
        Option<ResMut<Voices>>,
        Option<Res<voices::Engaged>>,
        Res<Time>,
    ),
    (hero, mut sfx, played): (Option<Res<hero::Hero>>, ResMut<Sfx>, Res<Played>),
    (heroes, creatures): (
        Query<&GlobalTransform, With<Body>>,
        Query<(&GlobalTransform, &Mind, Option<&voices::Motions>), (Without<Body>, Without<Dies>)>,
    ),
    (assets, audio, mut instances, (mut named, mut sounding)): (
        Res<AssetServer>,
        // The lines by name, at the speech's volume (`volumes`).
        Res<AudioChannel<crate::volumes::Speech>>,
        ResMut<Assets<AudioInstance>>,
        (ResMut<NamedLine>, ResMut<crate::sounding::Sounding>),
    ),
    (names, texts, settings): (
        Query<&crate::npcs::TextName>,
        Option<Res<crate::lines::Texts>>,
        Option<Res<crate::settings::Settings>>,
    ),
) {
    let seconds = f64::from(time.delta_secs());
    for timer in remarks.timers.values_mut() {
        *timer += seconds;
    }
    let now = time.elapsed_secs_f64();
    let hero_at = heroes.single().ok().map(GlobalTransform::translation);
    let engaged = engaged.map_or(0, |engaged| engaged.0);
    for &post in posts.read() {
        // `REJECTNQ` none at the lowest sound quality (`0x6960A4`).
        if post == Remark::RejectsQuest && crate::settings::low_sound(settings.as_deref()) {
            continue;
        }
        // The strike's comments: lost within 400 s of the last comment, else the clock set back
        // whether a line plays or not, with no roll, no test of the fight and no wait
        // (`0x67F38B`, `0x67EF8C`).
        if matches!(post, Remark::Armour { .. } | Remark::Weapon { .. }) {
            let Some(voices) = voices.as_mut() else {
                continue;
            };
            if voices.since_comment(now) < DAMAGE_COMMENT_AFTER {
                continue;
            }
            voices.clock_back(now);
        }
        // A click speaks only while no line by name plays, before its roll (`0x67E691`).
        if matches!(post, Remark::Click { .. }) && named.plays(&sounding, &audio) {
            continue;
        }
        let quiet = post.timer().is_none()
            || matches!(post, Remark::Region { .. })
            || hero_at.is_some_and(|at| calm(engaged, at, creatures.iter()));
        // The roll first, as the cases draw it, but the approach's after its one in four, and
        // none for the strike's comments.
        let first = post != Remark::Approach;
        let rolls = !matches!(post, Remark::Armour { .. } | Remark::Weapon { .. });
        let mut n = if first && rolls {
            remarks.dice.below(post.count())
        } else {
            0
        };
        if !remarks.lets(post, quiet) {
            continue;
        }
        if !first {
            n = remarks.dice.below(post.count());
        }
        let (Some(hero), Ok(_)) = (hero.as_ref(), heroes.single()) else {
            continue;
        };
        let name = match post {
            Remark::Click { creature, entity } => {
                let text = names.get(entity).ok().and_then(|name| {
                    texts
                        .as_deref()
                        .and_then(|texts| texts.named(&name.0))
                        .map(str::to_owned)
                });
                let named = |key: &str| {
                    texts
                        .as_deref()
                        .and_then(|texts| texts.named(key))
                        .map(str::to_owned)
                };
                click_line(creature, text.as_deref(), n, &named)
            }
            _ => post.name(hero.creature, n),
        };
        let line = match (post, &name) {
            (_, Some(name)) => sfx.named(name),
            // A hireling's line, by its sound id, while no line by name plays; the comments' clock
            // set back as it plays (`0x6821E0`).
            (Remark::Equipment { key, value }, None) => {
                let Some(id) = equipment_line(key, value, n) else {
                    continue;
                };
                if named.plays(&sounding, &audio) {
                    continue;
                }
                if let Some(voices) = voices.as_mut() {
                    voices.clock_back(now);
                }
                sfx.with_id(id)
            }
            (_, None) => continue,
        };
        let Some((id, file)) = line else {
            debug!("remarks: no line {name:?} of {post:?}");
            continue;
        };
        let waits = matches!(post, Remark::Settlement { .. } | Remark::Approach);
        if waits
            && (named.plays(&sounding, &audio)
                || voices
                    .as_ref()
                    .is_some_and(|voices| voices.waiting(id, now)))
        {
            continue;
        }
        // A line by name in the middle, at the speech's level alone (#4009; music kept at its
        // level, docs/decisions/sound.md, "Music kept under lines by name").
        let (volume, pan) = sfx::IN_THE_MIDDLE;
        debug!(
            "remarks: {post:?} says {}",
            name.as_deref().unwrap_or(&file)
        );
        let sample = sfx.sample(id, file, &assets);
        let instance = audio
            .play_noted(sample.clone(), &played)
            .miles(volume, pan)
            .handle();
        sounding.keep::<crate::volumes::Speech>(&instance, &sample, 1.0, now);
        if waits && let Some(voices) = voices.as_mut() {
            voices.commented(id, now, 60.0);
        }
        // The hero's own, but a companion's click or equipment line.
        let hero = !matches!(post, Remark::Click { .. } | Remark::Equipment { .. });
        named.name((&mut instances, &mut sounding), Some(instance), hero);
    }
}

/// A press of the left or the right button on a living hired follower that the cursor picks
/// (`under_cursor`, whose pick takes a living foe before it) posts its click (the mouse handler
/// `0x6172C0`'s event (9, `0x5C`) at `0x617536`, filtered by `0x67E6C2`, #1674), none in the
/// scripts' cinema (`frame::OnWorld`).
fn clicked(
    buttons: Res<ButtonInput<MouseButton>>,
    (pointer, under): (
        Res<crate::hud::Pointer>,
        Res<crate::under_cursor::UnderCursor>,
    ),
    creatures: Query<(&Mind, Option<&Health>), Without<Dies>>,
    mut posts: MessageWriter<Remark>,
) {
    if !buttons.any_just_pressed([MouseButton::Left, MouseButton::Right]) || pointer.0.is_none() {
        return;
    }
    let picked = under.0.and_then(|entity| {
        let (mind, health) = creatures.get(entity).ok()?;
        let hired = mind.flags & opensacred_rules::minds::FOLLOWS != 0;
        let alive = health.is_none_or(|health| health.current > 0);
        (hired && alive).then_some((entity, mind.creature))
    });
    if let Some((entity, creature)) = picked {
        posts.write(Remark::Click { creature, entity });
    }
}

/// Whether the hero at `x`, `z` stands near a quest's target at `target`, on the ground: strictly
/// within [`NEAR_QUEST`] on both axes of the centre of the target's cell, which the step reads
/// (`0x497540`, `0x593CE0`).
fn near_quest(target: Vec2, (x, z): (f32, f32)) -> bool {
    let place = paths::centre(paths::cell_of(target.x, target.y));
    (place.x - x).abs() < NEAR_QUEST && (place.y - z).abs() < NEAR_QUEST
}

/// The hero's remarks, the idle clock and the land's.
pub struct RemarksPlugin;

impl Plugin for RemarksPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<crate::events::Played>();
        app.add_message::<Remark>()
            .init_resource::<Remarks>()
            .add_systems(OnEnter(AppState::InGame), begin)
            .add_systems(Update, input.in_set(Playing))
            .add_systems(
                Update,
                (
                    clicked
                        .in_set(crate::frame::Control)
                        .in_set(crate::frame::OnWorld),
                    (idle, land, remark)
                        .chain()
                        .after(input)
                        .after(clicked)
                        // Each step as the hero takes it, before its cell's trigger runs and may
                        // put it elsewhere (`0x593CE0` before `0x597E2C`).
                        .after(crate::frame::Step::HeroMove)
                        .before(scripts::Steps),
                )
                    .in_set(Unpaused),
            );
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Messages, World};

    use super::*;

    #[test]
    fn a_hero_put_on_a_settlements_ground_says_nothing_and_one_who_walks_onto_it_does() {
        // docs/re/sound.md, "The hero's comments": the step of a walk posts (`0x593CE0`), a
        // teleport's landing tests no step.
        use opensacred_data::world::{Cell, SIDE, Sector};
        let cell = |flags| Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags,
            ground: 0x40,
        };
        let at = |column: f32| {
            Vec3::new(
                (column + 0.5) * crate::iso::CELL,
                0.0,
                10.5 * crate::iso::CELL,
            )
        };
        let mut world = World::new();
        // The sector (0, 0), a settlement's ground from its column 2 on.
        let mut heights = Heights::default();
        heights.add(&Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells: (0..SIDE * SIDE)
                .map(|k| cell(if k % SIDE >= 2 { SETTLED } else { 0 }))
                .collect(),
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        });
        world.insert_resource(heights);
        world.init_resource::<Remarks>();
        world.init_resource::<Messages<Remark>>();
        let hero = world
            .spawn((Body::standing(), Transform::from_translation(at(1.0))))
            .id();
        let said = |world: &mut World| {
            world.run_system_once(land).unwrap();
            world
                .resource_mut::<Messages<Remark>>()
                .drain()
                .collect::<Vec<Remark>>()
        };
        assert_eq!(said(&mut world), []);
        // Put onto the settlement's ground: no step.
        let mut place = *world.get::<Transform>(hero).unwrap();
        world
            .get_mut::<Body>(hero)
            .unwrap()
            .teleport(&mut place, at(2.0));
        world.entity_mut(hero).insert(place);
        assert_eq!(said(&mut world), []);
        // Off it and onto it again by steps.
        world
            .entity_mut(hero)
            .insert(Transform::from_translation(at(1.0)));
        assert_eq!(said(&mut world), [Remark::Settlement { entering: false }]);
        world
            .entity_mut(hero)
            .insert(Transform::from_translation(at(2.0)));
        assert_eq!(said(&mut world), [Remark::Settlement { entering: true }]);
    }

    #[test]
    fn a_quests_target_is_near_by_its_cells_centre() {
        let centre = paths::centre((100, 200));
        // A target off its cell's centre measures strictly `< NEAR_QUEST` from the centre.
        let target = centre + Vec2::new(20.0, -15.0);
        assert!(near_quest(target, (centre.x + NEAR_QUEST - 1.0, centre.y)));
        assert!(!near_quest(target, (centre.x + NEAR_QUEST, centre.y)));
        assert!(near_quest(target, (centre.x, centre.y - NEAR_QUEST + 1.0)));
        assert!(!near_quest(target, (centre.x, centre.y - NEAR_QUEST)));
    }

    #[test]
    fn a_left_or_right_press_on_a_living_hired_follower_posts_its_click() {
        let clicks = |button, dead| {
            let mut world = World::new();
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(button);
            world.insert_resource(buttons);
            world.insert_resource(crate::hud::Pointer(Some(Vec2::new(512.0, 384.0))));
            world.init_resource::<Messages<Remark>>();
            let mind = Mind::new(
                Vec3::ZERO,
                opensacred_rules::minds::FOLLOWS,
                (false, false),
                None,
                [70.0, 180.0],
                (361, 2),
            );
            let creature = world
                .spawn((
                    mind,
                    Health {
                        current: 50,
                        most: 50,
                        level: 2,
                    },
                ))
                .id();
            if dead {
                world.entity_mut(creature).insert(Dies::default());
            }
            world.insert_resource(crate::under_cursor::UnderCursor(Some(creature)));
            world.run_system_once(clicked).unwrap();
            let posted: Vec<_> = world.resource_mut::<Messages<Remark>>().drain().collect();
            (posted, creature)
        };
        for button in [MouseButton::Left, MouseButton::Right] {
            let (posted, entity) = clicks(button, false);
            assert_eq!(
                posted,
                [Remark::Click {
                    creature: 361,
                    entity
                }]
            );
        }
        assert!(clicks(MouseButton::Left, true).0.is_empty());
        assert!(clicks(MouseButton::Middle, false).0.is_empty());
    }

    #[test]
    fn the_idle_clock_speaks_past_120_s_and_starts_again() {
        let mut idle = 0.0;
        let frames = |idle: &mut f64, count: u32| (0..count).filter(|_| idles(idle, 0.5)).count();
        assert_eq!(frames(&mut idle, 240), 0);
        assert_eq!(frames(&mut idle, 1), 1);
        assert_eq!(frames(&mut idle, 240), 0);
        assert_eq!(frames(&mut idle, 1), 1);
    }

    #[test]
    fn a_remark_names_the_line_of_the_heros_class() {
        assert_eq!(
            Remark::TakesQuest.name(1, 0).as_deref(),
            Some("SOUND_FX_GETNQSERA01")
        );
        assert_eq!(
            Remark::Idles.name(7, 13).as_deref(),
            Some("SOUND_FX_CANCELMYIDLE_14_VAMP")
        );
        assert_eq!(
            Remark::RejectsQuest.name(5, 10).as_deref(),
            Some("SOUND_FX_REJECTNQHELF11")
        );
        // The Dwarf and the Daemon reject in silence.
        assert_eq!(Remark::RejectsQuest.name(8, 0), None);
        assert_eq!(Remark::RejectsQuest.name(9, 0), None);
        // An area's peace is told by its region's entry (#1739): the area 5 is the region 7's,
        // the area 9 the region 111's, the areas 0 and 12 of none.
        assert_eq!(pacified_entry(5), Some(7));
        assert_eq!(pacified_entry(9), Some(111));
        assert_eq!(pacified_entry(0), None);
        assert_eq!(pacified_entry(12), None);
        // The Gladiator's first too weak line his own (#1739), and the Wood Elf's fifth of the
        // village.
        let gladiator = 2;
        let weak = Remark::Region { strong: false };
        assert_eq!(
            weak.name(gladiator, 0).as_deref(),
            Some("SOUND_FX_REGIONTOOWEAK_01_GLAD")
        );
        assert_eq!(
            weak.name(gladiator, 1).as_deref(),
            Some("SOUND_FX_REGIONTOOWEAK_02_GLAD")
        );
        let village = Remark::Settlement { entering: true };
        assert_eq!(
            village.name(1, 5).as_deref(),
            Some("SOUND_FX_COMEINTOTOWN_06_SERA")
        );
        assert_eq!(
            village.name(WOOD_ELF, 10).as_deref(),
            Some("SOUND_FX_COMEINTOVILLAGE_04_HELF")
        );
        assert_eq!(
            village.name(WOOD_ELF, 11).as_deref(),
            Some("SOUND_FX_COMEINTOVILLAGE_06_HELF")
        );
    }

    #[test]
    fn a_crossing_weighs_the_two_areas_levels_against_the_heros() {
        // A hero of level 10: past 15 too strong, below 7 too weak.
        assert_eq!(region(12, 16, 10), Some(Remark::Region { strong: true }));
        assert_eq!(region(16, 20, 10), None);
        assert_eq!(region(9, 6, 10), Some(Remark::Region { strong: false }));
        assert_eq!(region(6, 2, 10), None);
        assert_eq!(region(9, 9, 10), None);
        // No land too weak for a hero below the level 3.
        assert_eq!(region(5, 0, 2), None);
    }

    #[test]
    fn the_cases_timers_space_the_land_remarks() {
        let mut remarks = Remarks::default();
        let strong = Remark::Region { strong: true };
        // The first crossing speaks; the next within 40 s does not.
        assert!(remarks.lets(strong, false));
        assert!(!remarks.lets(strong, false));
        // A pacified area out of the fight, forced or past 40 s, holds the region's 10 s more.
        assert!(!remarks.lets(Remark::Pacified { forced: true }, false));
        assert!(remarks.lets(Remark::Pacified { forced: true }, true));
        assert!(!remarks.lets(Remark::Pacified { forced: false }, true));
        for timer in remarks.timers.values_mut() {
            *timer += 10.5;
        }
        assert!(remarks.lets(strong, false));
        // The settlement: once in 300 s, its first post making the timer at 41 s; a leaving that
        // passes the gate silent.
        let entering = Remark::Settlement { entering: true };
        assert!(!remarks.lets(entering, true));
        assert!(remarks.timers.get(&SETTLEMENT).is_some_and(|&t| t > 40.0));
        remarks.timers.insert(SETTLEMENT, 301.0);
        assert!(!remarks.lets(Remark::Settlement { entering: false }, true));
        assert!(!remarks.lets(entering, true));
        remarks.timers.insert(SETTLEMENT, 301.0);
        assert!(remarks.lets(entering, true));
    }

    #[test]
    fn the_approach_speaks_past_180_s_one_time_in_four_every_post_setting_it_back() {
        let mut remarks = Remarks::default();
        // Made at 0 by the first post, and set back by every post.
        assert!(!remarks.lets(Remark::Approach, true));
        remarks.timers.insert(APPROACH, 100.0);
        assert!(!remarks.lets(Remark::Approach, true));
        assert_eq!(remarks.timers[&APPROACH], 0.0);
        // In a fight nothing, the timer kept.
        remarks.timers.insert(APPROACH, 200.0);
        assert!(!remarks.lets(Remark::Approach, false));
        assert_eq!(remarks.timers[&APPROACH], 200.0);
        // Past 180 s about one time in four.
        let spoke = (0..400)
            .filter(|_| {
                remarks.timers.insert(APPROACH, 200.0);
                remarks.lets(Remark::Approach, true)
            })
            .count();
        assert!((60..140).contains(&spoke), "{spoke}");
        assert_eq!(
            Remark::Approach.name(1, 5).as_deref(),
            Some("SOUND_FX_APPROACHQLOC06_SERA")
        );
    }

    #[test]
    fn a_hireling_given_an_item_says_a_line_of_its_band_by_its_key() {
        // The hireling 322's fourth line of an item worse, its first of one better; nothing
        // between the bands nor for a key without lines.
        assert_eq!(equipment_line(322, 40, 3), Some(19262));
        assert_eq!(equipment_line(322, 70, 0), Some(19287));
        assert_eq!(equipment_line(322, 41, 0), None);
        assert_eq!(equipment_line(322, 69, 0), None);
        assert_eq!(equipment_line(678, 100, 1), Some(19276));
        assert_eq!(equipment_line(76, 100, 1), None);
    }

    #[test]
    fn a_click_names_a_hirelings_line_by_its_type_and_a_companions_by_its_name() {
        // Texts of the companions' keys, as names would stand: the key 17443's longer than the
        // six characters that the original compares, the key 77's shorter than its six, and the
        // keys 678's and 322's, which are compared whole.
        let named = |key: &str| match key {
            "697" => Some("Healer of the sands".to_owned()),
            "17443" => Some("Archeress".to_owned()),
            "83" => Some("Squire".to_owned()),
            "77" => Some("Ogre".to_owned()),
            "678" => Some("A novice".to_owned()),
            "322" => Some("A prince".to_owned()),
            _ => None,
        };
        let click_line = |creature, name, n| click_line(creature, name, n, &named);
        assert_eq!(
            click_line(361, None, 0).as_deref(),
            Some("SOUND_FX_GARGADUKNQ_HIRELING_ONCLICK01")
        );
        assert_eq!(
            click_line(224, Some("Anyone"), 3).as_deref(),
            Some("SOUND_FX_VILYANQ_HIRELING_ONCLICK04")
        );
        // A companion by the beginning of its name: as many characters of its key's text as
        // the name that the original compares has (#2860), the key 697's eight.
        assert_eq!(
            click_line(1, Some("Healer of the sands"), 1).as_deref(),
            Some("SOUND_FX_SFX_CLICKMYSHSHAREEFA_2")
        );
        assert_eq!(
            click_line(1, Some("Healer or not"), 1).as_deref(),
            Some("SOUND_FX_SFX_CLICKMYSHSHAREEFA_2")
        );
        assert_eq!(click_line(1, Some("Healer"), 1), None);
        // The key 17443's six: its whole text, its beginning alone, and another beginning.
        assert_eq!(
            click_line(1, Some("Archeress"), 0).as_deref(),
            Some("SOUND_FX_SFX_CLICKMYSHMAEGAL_1")
        );
        assert_eq!(
            click_line(1, Some("Archer"), 3).as_deref(),
            Some("SOUND_FX_SFX_CLICKMYSHMAEGAL_4")
        );
        assert_eq!(click_line(1, Some("Arched"), 0), None);
        // A key whose text is shorter than the name's count names no line.
        assert_eq!(click_line(1, Some("Ogre"), 0), None);
        // The companion 83's first by its sample's name, as its others (#2684).
        assert_eq!(
            click_line(1, Some("Squire"), 0).as_deref(),
            Some("SOUND_FX_SFX_CLICKMYSHWILBUR_1")
        );
        assert_eq!(
            click_line(1, Some("Squire"), 2).as_deref(),
            Some("SOUND_FX_SFX_CLICKMYSHWILBUR_3")
        );
        // The companions whose names the original compares in German, by their keys' texts
        // (#2652).
        assert_eq!(
            click_line(677, Some("A novice"), 3).as_deref(),
            Some("SOUND_FX_SFX_CLICKMYSHNOVIZIN_4")
        );
        assert_eq!(
            click_line(1, Some("A prince"), 0).as_deref(),
            Some("SOUND_FX_SFX_CLICKMYSHVALOR_1")
        );
        // Another creature says nothing.
        assert_eq!(click_line(677, Some("Novice Imue"), 0), None);
        assert_eq!(click_line(677, None, 0), None);
    }

    #[test]
    fn the_strikes_comments_name_their_kinds_lines() {
        assert_eq!(
            Remark::Armour { kind: 1 }.name(1, 0).as_deref(),
            Some("SOUND_FX_NOARMORNORMAL_SERA")
        );
        assert_eq!(
            Remark::Weapon { kind: 4 }.name(2, 0).as_deref(),
            Some("SOUND_FX_NOWEAPONPOISON_GLAD")
        );
        assert_eq!(Remark::Armour { kind: 5 }.name(1, 0), None);
        assert_eq!(Remark::Weapon { kind: 0 }.name(1, 0), None);
    }

    #[test]
    fn a_full_backpack_is_remarked_on_once_in_two_seconds() {
        assert_eq!(
            Remark::CantCarry.name(1, 10).as_deref(),
            Some("SOUND_FX_CANTCARRYMORE11_SERA")
        );
        let mut remarks = Remarks::default();
        // Made at 2.1 s, the first passes, fight or not; the next within 2 s does not.
        assert!(remarks.lets(Remark::CantCarry, false));
        assert!(!remarks.lets(Remark::CantCarry, true));
        remarks.timers.insert(CANT_CARRY, 2.05);
        assert!(remarks.lets(Remark::CantCarry, true));
    }

    #[test]
    fn pacified_in_fight_does_not_insert_timer() {
        let mut remarks = Remarks::default();
        assert!(!remarks.lets(Remark::Pacified { forced: false }, false));
        assert!(!remarks.timers.contains_key(&PACIFIED));
        assert!(!remarks.lets(Remark::Pacified { forced: true }, false));
        assert!(!remarks.timers.contains_key(&PACIFIED));
    }

    #[test]
    fn clicked_emits_only_for_living_hired_followers() {
        let mut world = World::new();
        world.init_resource::<Messages<Remark>>();
        world.insert_resource(crate::hud::Pointer(Some(Vec2::new(100.0, 100.0))));

        let mk_mind = |flags| {
            Mind::new(
                Vec3::ZERO,
                flags,
                (false, false),
                None,
                [70.0, 180.0],
                (361, 1),
            )
        };
        let living_hired = world
            .spawn((
                mk_mind(opensacred_rules::minds::FOLLOWS),
                Health {
                    current: 50,
                    most: 50,
                    level: 1,
                },
            ))
            .id();
        let unhired = world
            .spawn((
                mk_mind(0),
                Health {
                    current: 50,
                    most: 50,
                    level: 1,
                },
            ))
            .id();
        let dying_hired = world
            .spawn((
                mk_mind(opensacred_rules::minds::FOLLOWS),
                Health {
                    current: 50,
                    most: 50,
                    level: 1,
                },
                Dies::default(),
            ))
            .id();
        let zero_hp_hired = world
            .spawn((
                mk_mind(opensacred_rules::minds::FOLLOWS),
                Health {
                    current: 0,
                    most: 50,
                    level: 1,
                },
            ))
            .id();
        let corpse = world
            .spawn(crate::npcs::Corpse {
                creature: 361,
                class: 0,
                dialogue: false,
                level: None,
                hostile: false,
                flags: opensacred_rules::minds::FOLLOWS,
                spell: 0,
            })
            .id();

        let click_entity = |world: &mut World, entity: Entity| -> Vec<Remark> {
            let mut buttons = ButtonInput::<MouseButton>::default();
            buttons.press(MouseButton::Left);
            world.insert_resource(buttons);
            world.insert_resource(crate::under_cursor::UnderCursor(Some(entity)));
            world.run_system_cached(clicked).unwrap();
            world.resource_mut::<Messages<Remark>>().drain().collect()
        };

        assert_eq!(
            click_entity(&mut world, living_hired),
            [Remark::Click {
                creature: 361,
                entity: living_hired,
            }]
        );
        assert!(click_entity(&mut world, unhired).is_empty());
        assert!(click_entity(&mut world, dying_hired).is_empty());
        assert!(click_entity(&mut world, zero_hp_hired).is_empty());
        assert!(click_entity(&mut world, corpse).is_empty());
    }

    #[test]
    fn calm_checks_engaged_and_sound_record_states_1_3_4_and_dying() {
        let hostile = Mind::new(
            Vec3::ZERO,
            0x1,
            (false, false),
            None,
            [70.0, 180.0],
            (76, 1),
        );
        assert!(!hostile.fighting());
        let follower = Mind::new(
            Vec3::ZERO,
            0x1 | opensacred_rules::minds::FOLLOWS,
            (false, false),
            None,
            [70.0, 180.0],
            (76, 1),
        );
        let far = GlobalTransform::from_xyz(1200.0, 0.0, 0.0);
        let near = GlobalTransform::from_xyz(100.0, 0.0, 0.0);
        assert!(sfx::screen_distance(far.translation(), Vec3::ZERO) > FIGHT_WITHIN);
        assert!(sfx::screen_distance(near.translation(), Vec3::ZERO) < FIGHT_WITHIN);

        // `Engaged(1)` is never calm, even with no listed creatures.
        assert!(!calm(1, Vec3::ZERO, []));
        assert!(calm(0, Vec3::ZERO, []));

        // Far hostile in states 1 (striking), 3 (coming), 4 (following) breaks calm even when
        // `!mind.fighting()`.
        for state in [1_u8, 3, 4] {
            let m = voices::Motions::with_state(state);
            assert!(
                !calm(0, Vec3::ZERO, [(&far, &hostile, Some(&m))]),
                "state {state}"
            );
        }
        // Far hostile at rest (0) or fleeing (5) stays calm.
        for state in [0_u8, 5] {
            let m = voices::Motions::with_state(state);
            assert!(
                calm(0, Vec3::ZERO, [(&far, &hostile, Some(&m))]),
                "state {state}"
            );
        }
        // Near hostile in dying state (6) stays calm; near hostile at rest (0) breaks calm.
        let dying = voices::Motions::with_state(6);
        let resting = voices::Motions::with_state(0);
        assert!(calm(0, Vec3::ZERO, [(&near, &hostile, Some(&dying))]));
        assert!(!calm(0, Vec3::ZERO, [(&near, &hostile, Some(&resting))]));
        // Hired follower within 800 stays calm.
        assert!(calm(0, Vec3::ZERO, [(&near, &follower, Some(&resting))]));
    }

    #[test]
    fn approach_aims_at_target_inside_hidden_sector_on_walk_steps_with_strict_boundary() {
        // Strict `< NEAR_QUEST` boundary.
        let target = paths::centre((10, 10));
        assert!(!near_quest(target, (target.x + NEAR_QUEST, target.y)));
        assert!(near_quest(target, (target.x + NEAR_QUEST - 0.5, target.y)));

        // Hero inside hidden sector (1, 0): walking checks `APPROACHQLOC` on sub-cell steps and
        // aims at `target_of` (never substituting a dungeon exit for an outside target).
        let sector = (1_u32, 0_u32);
        let hero_cell = (i32::try_from(sector.0 * 32 + 10).unwrap(), 10);
        let hero_at = paths::centre(hero_cell);
        let outside_cell = (320, 10);
        let outside_at = paths::centre(outside_cell);
        let inside_near_cell = (hero_cell.0 + 2, hero_cell.1);
        let inside_near_at = paths::centre(inside_near_cell);

        let run_land = |body: Body, target_at: Vec2| -> Vec<Remark> {
            let mut app = App::new();
            app.add_plugins(bevy::prelude::MinimalPlugins)
                .insert_resource(Remarks::default())
                .insert_resource(Heights::default())
                .insert_resource(Dungeons::with_sectors([sector]))
                .add_message::<Remark>()
                .insert_non_send(scripts::live_of(&[
                    (
                        "start.luau",
                        "local F = {}\n\
                         F[\"StartCode\"] = function()\n\
                           quest_compass_obj { _01 = \"TARGET\", _0B = 1 }\n\
                           set_up_quest { _0B = 1 }\n\
                           trigger_quest { _0B = 1 }\n\
                           return true\n\
                         end\n\
                         return F",
                    ),
                    (
                        "quests/1.luau",
                        "local F = {}\n\
                         F[\"QIS_Trigger1\"] = function() return true end\n\
                         F[\"QIS_OnEnter1\"] = function() return true end\n\
                         return F",
                    ),
                ]));
            // Seed `remarks.cell` to the hero's exact current cell so `stepped` is `None`,
            // testing sub-cell / post-teleport walk steps.
            app.world_mut().resource_mut::<Remarks>().cell = Some((hero_cell, body.placed()));
            app.world_mut()
                .spawn((Transform::from_xyz(hero_at.x, 0.0, hero_at.y), body));
            app.world_mut().spawn((
                crate::npcs::ScriptName("target".into()),
                GlobalTransform::from_xyz(target_at.x, 0.0, target_at.y),
            ));
            app.world_mut().run_system_cached(land).unwrap();
            app.world_mut()
                .resource_mut::<Messages<Remark>>()
                .drain()
                .collect()
        };

        // Walking inside hidden sector near an interior target posts `Approach` on a sub-cell step.
        assert_eq!(
            run_land(Body::moving_with(hero::Gait::Walk), inside_near_at),
            [Remark::Approach]
        );
        // Standing still does not post `Approach`.
        assert!(run_land(Body::standing(), inside_near_at).is_empty());
        // Walking inside hidden sector with an outside target does not falsely trigger.
        assert!(run_land(Body::moving_with(hero::Gait::Walk), outside_at).is_empty());
    }
}
