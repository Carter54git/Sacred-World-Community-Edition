//! The scripts' state (#724, part of #720; docs/re/netscript.md, "Quests" and "`SetNPCState`"),
//! apart from Luau and from the engine: the quests' flags and the transitions of `SetUpQuest`,
//! `TriggerQuest`, `ExitQuest`, `LoseQuest` and `UnTriggerQuest`, the variables by name, the
//! regions that have run
//! their `Region<n>Init` and those entered ([`Entered`]), each of a sector's area ([`region`]), the places that `DefPos` names,
//! the icons over the creatures of a dialogue or a trade ([`icon`]), the base triggers' boxes,
//! which run their functions as the hero steps on them (#1002), the timers, which run theirs as
//! the game's minutes pass (#933), the scripts' drops of the creatures' types (#930), the quest
//! log's entries and their compasses, the creatures' death's and sight functions, the counts of
//! the kills and of the items collected, the fills' replacements of `ReplaceSpawn` and the lists
//! of `RegionChange`, the areas that `RegionFrei` pacified, the pools of `AddPoolPos`, the mouse
//! events, the hidden stashes of `MachVersteck` among them, the main quest's items, the
//! places' names on the world map and the hero's quest bits ([`QuestBits`]). A transition names the section functions it runs for its
//! caller, the scripts' runtime, to run, and takes each one's answer, whether its body ran to its
//! end (`0x46BA90`); all of it serializes, for the saves.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::spawning::{Dice, Fill};

pub mod eval;
pub mod npcs;

/// A quest's flags (`+0x120` of its record of 0x124 bytes, `0xAABF18`): set up, finished,
/// entered, and while it is being set up.
pub const SET_UP: u32 = 1;
pub const FINISHED: u32 = 2;
pub const ENTERED: u32 = 4;
pub const SETTING_UP: u32 = 8;

/// A quest's section function (`0x465690`: the indices at `+0x10C` to `+0x11C`), named by the
/// compiler for its quest's number (`0x45A370`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Section {
    Trigger,
    OnSetUp,
    OnEnter,
    OnExit,
    OnLose,
}

impl Section {
    /// The name of the section function of the quest `quest`: `QIS_Trigger<n>` and the others.
    pub fn function(self, quest: u32) -> String {
        let name = match self {
            Self::Trigger => "QIS_Trigger",
            Self::OnSetUp => "QIS_OnSetUp",
            Self::OnEnter => "QIS_OnEnter",
            Self::OnExit => "QIS_OnExit",
            Self::OnLose => "QIS_OnLose",
        };
        format!("{name}{quest}")
    }
}

/// A quest's transition that runs its sections in the middle of its record, step by step
/// ([`Quests::step`]), for a runtime that runs each section and comes back with its answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Transition {
    /// `SetUpQuest` ([`Quests::set_up`]).
    SetUp,
    /// `TriggerQuest` ([`Quests::trigger`]).
    Trigger,
    /// `ExitQuest` ([`Quests::exit`]).
    Exit,
    /// `LoseQuest` ([`Quests::lose`]).
    Lose,
}

/// The first side quest's number: below it, from 1, the main quests (`0x46C160`).
pub const SIDE_FROM: u32 = 100;

/// The radius of a compass that names none (`0x49A4B0`, `0x49AC80`: 1,200 world units).
pub const COMPASS_RADIUS: u32 = 1200;

/// Where a quest's compass points (the log entry's `+0x10` and `+0x14`, docs/re/interface.md,
/// "The markers (`sdk_MARKER_RESOLVE`, `0x4A5980`)"): a cell, or an object of the world by its
/// name, which the game finds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Target {
    Cell(i32, i32),
    Named(String),
}

impl Target {
    /// Whether this target clears the marker (`(0, 0)` hides the marker in `sdk_MARKER_RESOLVE`,
    /// `0x4A5980`).
    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Cell(0, 0))
    }
}

/// A quest's compass: its target and its radius (`+0x20`), of which the resolver makes the side
/// quest's pin's alpha, a colour that the compass's draw never reads (`0x4A5980`; docs/re/
/// interface.md, "The compass", #3535).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Compass {
    pub target: Target,
    pub radius: u32,
}

/// The compass's markers that the quests set (`sdk_MARKER_RESOLVE`, `0x4A5980`): the needle, the
/// newest main quest's, and the inner pin, the newest side quest's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marker {
    Main,
    Side,
}

/// The lines of a quest log entry (`+0x28`, ten).
pub const LINES: usize = 10;

/// Whether the compass's inner pin may follow the side quest `quest`: `quest >= SIDE_FROM`
/// outside 9000 to 9499, which the markers' resolver gives none (`sdk_MARKER_RESOLVE`, `0x4A5980`).
pub fn pinned(quest: u32) -> bool {
    quest >= SIDE_FROM && !(9000..9500).contains(&quest)
}

/// How a quest log entry stands (`+4`): entered (2, `0x46C160`), won (100) or lost (101), as
/// `ExitQuest` or `LoseQuest` ends it (`0x46CBE0`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Standing {
    #[default]
    Entered,
    Won,
    Lost,
}

/// A quest log entry (`0x174` bytes at the script manager's `+0x424`), as the quest book shows
/// it (docs/re/questbook.md): its quest (`+8`), its title (`+0x24`) and its
/// lines (`+0x28`) as `QuestBook` writes them, the texts' ids
/// (`opensacred_data::text::sacred_hash`), its chapter (`+0x16C`), how it stands, and whether
/// it was entered since the game began (`+0xC` bit 0, which no save keeps).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
// Named apart from another saved type of its name, which the saves' layout test traces by
// name (#2306); RON writes no struct names.
#[serde(rename = "BookEntry")]
pub struct Entry {
    pub quest: u32,
    pub title: Option<u32>,
    pub lines: Vec<u32>,
    pub chapter: i32,
    pub standing: Standing,
    #[serde(skip)]
    pub new: bool,
}

impl Entry {
    /// Whether its quest is a main one (`0x46C160`: 1 to 99, the entry's kind 3; else 4).
    pub fn main(&self) -> bool {
        (1..SIDE_FROM).contains(&self.quest)
    }
}

/// The quests' flags by number, and the quests in the quest log, and their compasses.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quests {
    flags: BTreeMap<u32, u32>,
    log: BTreeSet<u32>,
    /// The log's entries in the order the quests entered it, by which an entry has its index
    /// (the vector at the script manager's `+0x424`).
    #[serde(default)]
    book: Vec<Entry>,
    /// The compasses that `QuestKompassPos` and `QuestKompassObj` set, by the quest whose log
    /// entry holds them.
    #[serde(default)]
    compasses: BTreeMap<u32, Compass>,
    /// A compass set for a quest not in the log, which the next quest entered takes
    /// (`0xAB782C`).
    #[serde(default)]
    pending: Option<Compass>,
    /// The newest main quest and side quest entered, whose compasses the markers show (the
    /// quest manager's `+0x3A4` and `+0x3A8` by the player).
    #[serde(default)]
    newest: [Option<u32>; 2],
    /// Whether a marker was set anew since [`Quests::take_fresh`]: the taskbar's message `0x34`,
    /// by which the bar starts a sonar.
    #[serde(default)]
    fresh: bool,
}

impl Quests {
    /// The flags of the quest `quest`, 0 for one never set up.
    pub fn flags(&self, quest: u32) -> u32 {
        self.flags.get(&quest).copied().unwrap_or(0)
    }

    /// Every quest set up, with its flags, by its number.
    pub fn all_flags(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.flags.iter().map(|(&quest, &flags)| (quest, flags))
    }

    /// Whether the quest `quest` is in the quest log.
    pub fn in_log(&self, quest: u32) -> bool {
        self.log.contains(&quest)
    }

    /// `SetUpQuest` (21, `0x48F7F0`, `0x46DB20`): once, the flags 1 and 8, its `OnSetUp`, its
    /// trigger, whose answer it ignores, then the flag 8 off; it does not enter the quest.
    pub fn set_up(&mut self, quest: u32, run: &mut impl FnMut(&str) -> bool) {
        self.steps(Transition::SetUp, quest, run);
    }

    /// `TriggerQuest` (20, `0x48F030`): for a quest set up, its trigger, and where that runs
    /// through, its entry (`0x46C160`): unless it is entered already, a quest log entry, the flag
    /// 4 and its `OnEnter`. Whether it entered the quest now.
    pub fn trigger(&mut self, quest: u32, run: &mut impl FnMut(&str) -> bool) -> bool {
        self.steps(Transition::Trigger, quest, run).len() > 1
    }

    /// A transition through, its sections run by `run`: their answers.
    fn steps(
        &mut self,
        transition: Transition,
        quest: u32,
        run: &mut impl FnMut(&str) -> bool,
    ) -> Vec<bool> {
        let mut ran = Vec::new();
        while let Some(section) = self.step(transition, quest, &ran) {
            ran.push(run(&section.function(quest)));
        }
        ran
    }

    /// The next section that the transition `transition` of the quest `quest` runs, its sections
    /// so far having answered `ran`, and the flags it sets on the way; none once it is through.
    /// `SetUpQuest` sets a quest not yet set up up, the flags 1 and 8, runs its `OnSetUp` and its
    /// trigger whatever they answer, then takes the flag 8 off. `TriggerQuest` runs the trigger of
    /// a quest set up, and where that runs through, enters the quest unless it is entered already
    /// (`0x46C160`): a quest log entry, the flag 4 and its `OnEnter`. `ExitQuest` and `LoseQuest`
    /// run the `OnExit` or the `OnLose` of a quest entered and not finished, then set the flag 2
    /// (`0x46CBE0`).
    pub fn step(&mut self, transition: Transition, quest: u32, ran: &[bool]) -> Option<Section> {
        let flags = self.flags(quest);
        let set_up = flags & SET_UP != 0;
        match (transition, ran) {
            (Transition::SetUp, []) => {
                if set_up {
                    return None;
                }
                *self.flags.entry(quest).or_default() |= SET_UP | SETTING_UP;
                Some(Section::OnSetUp)
            }
            (Transition::SetUp, [_]) => Some(Section::Trigger),
            (Transition::SetUp, _) => {
                if let Some(flags) = self.flags.get_mut(&quest) {
                    *flags &= !SETTING_UP;
                }
                None
            }
            (Transition::Trigger, []) => set_up.then_some(Section::Trigger),
            (Transition::Trigger, [true]) => {
                // The entry (`0x46C160`) ends a compass waiting, whether it enters or not.
                if flags & ENTERED != 0 {
                    self.pending = None;
                    return None;
                }
                // The entry takes the chapter of the newest main quest's.
                if self.log.insert(quest) {
                    let chapter = self.newest[0]
                        .and_then(|main| self.book.iter().find(|entry| entry.quest == main))
                        .map_or(0, |entry| entry.chapter);
                    self.book.push(Entry {
                        quest,
                        chapter,
                        new: true,
                        ..Entry::default()
                    });
                }
                *self.flags.entry(quest).or_default() |= ENTERED;
                // The newest main (`1..SIDE_FROM`, `0x46C160`) or side quest, and the compass that
                // waited for it, a main quest's a new marker.
                let main = (1..SIDE_FROM).contains(&quest);
                self.newest[usize::from(!main)] = Some(quest);
                if let Some(compass) = self.pending.take() {
                    self.compasses.insert(quest, compass);
                    self.fresh |= main;
                }
                Some(Section::OnEnter)
            }
            (Transition::Trigger, [true, _]) => {
                self.pending = None;
                None
            }
            (Transition::Trigger, _) => None,
            (Transition::Exit | Transition::Lose, []) => {
                if flags & ENTERED == 0 || flags & FINISHED != 0 {
                    return None;
                }
                Some(if transition == Transition::Exit {
                    Section::OnExit
                } else {
                    Section::OnLose
                })
            }
            (Transition::Exit | Transition::Lose, _) => {
                *self.flags.entry(quest).or_default() |= FINISHED;
                if let Some(entry) = self.book.iter_mut().find(|entry| entry.quest == quest) {
                    entry.standing = if transition == Transition::Exit {
                        Standing::Won
                    } else {
                        Standing::Lost
                    };
                }
                // `0x46CBE0` (`0x46CD96`–`0x46CDD2`) clears the tracked side-quest slot `+0x3A8`
                // on exit or loss while leaving `+0x3A4` (newest main quest) intact.
                if self.newest[1] == Some(quest) {
                    self.newest[1] = None;
                }
                None
            }
        }
    }

    /// `ExitQuest` (15, `0x48EE20`, `0x46CBE0`): for a quest entered and not finished, its
    /// `OnExit` and the flag 2; whether it did.
    pub fn exit(&mut self, quest: u32, run: &mut impl FnMut(&str) -> bool) -> bool {
        !self.steps(Transition::Exit, quest, run).is_empty()
    }

    /// `LoseQuest` (54): as `ExitQuest`, its `OnLose`; whether it did.
    pub fn lose(&mut self, quest: u32, run: &mut impl FnMut(&str) -> bool) -> bool {
        !self.steps(Transition::Lose, quest, run).is_empty()
    }

    /// `UnTriggerQuest` (77, `0x48E600`): the flag 4 off and the quest log's entry out.
    pub fn untrigger(&mut self, quest: u32) {
        if let Some(flags) = self.flags.get_mut(&quest) {
            *flags &= !ENTERED;
        }
        self.log.remove(&quest);
        self.book.retain(|entry| entry.quest != quest);
        self.compasses.remove(&quest);
    }

    /// `QuestKompassPos` (63, `0x49A4B0`) and `QuestKompassObj` (64, `0x49AC80`): the compass of
    /// the quest `quest`'s log entry; for a quest not in the log, or none, the compass waits for
    /// the next quest entered. A main quest's compass, or the newest side quest's, that changed
    /// sets a new marker (the taskbar's message `0x34`).
    pub fn set_compass(&mut self, quest: Option<u32>, compass: Compass) {
        let Some(quest) = quest.filter(|quest| self.log.contains(quest)) else {
            self.pending = Some(compass);
            return;
        };
        let shown =
            (1..SIDE_FROM).contains(&quest) || (pinned(quest) && self.newest[1] == Some(quest));
        let changed = self.compasses.get(&quest).map(|old| &old.target) != Some(&compass.target);
        self.fresh |= shown && changed && !compass.target.is_empty();
        self.compasses.insert(quest, compass);
    }

    /// The compass that the marker `marker` shows (`sdk_MARKER_RESOLVE`, `0x4A5980`): the newest
    /// main quest's, or the newest side quest's but those of 9000 to 9499; none for a quest out of
    /// the log or finished (the entry's `+0x4` from 100), without a compass, or with `(0, 0)`.
    pub fn marker(&self, marker: Marker) -> Option<&Compass> {
        let quest = match marker {
            Marker::Main => self.newest[0],
            Marker::Side => self.newest[1].filter(|&quest| pinned(quest)),
        }?;
        (self.log.contains(&quest) && self.flags(quest) & FINISHED == 0)
            .then(|| self.compasses.get(&quest))
            .flatten()
            .filter(|compass| !compass.target.is_empty())
    }

    /// The quest of the marker `marker` with its compass, as [`Quests::marker`] gives it.
    pub fn marked(&self, marker: Marker) -> Option<(u32, &Compass)> {
        let quest = match marker {
            Marker::Main => self.newest[0],
            Marker::Side => self.newest[1],
        }?;
        self.marker(marker).map(|compass| (quest, compass))
    }

    /// The index of the quest `quest`'s entry in the log, the order the quests entered it.
    pub fn entry(&self, quest: u32) -> Option<usize> {
        self.book.iter().position(|entry| entry.quest == quest)
    }

    /// The log's entries in the order the quests entered it.
    pub fn book(&self) -> &[Entry] {
        &self.book
    }

    /// The compass of the quest `quest`'s entry.
    pub fn compass(&self, quest: u32) -> Option<&Compass> {
        self.compasses.get(&quest)
    }

    /// `QuestBook` (53, `0x496080`): the text `text` into the quest `quest`'s entry, its title
    /// for a `line` divisible by 10, written over the one before, else its first line of ten
    /// still free; nothing for no text, a line below 0, a quest out of the log, or ten lines
    /// taken.
    pub fn write(&mut self, quest: u32, line: i32, text: u32) {
        let Some(entry) = self.book.iter_mut().find(|entry| entry.quest == quest) else {
            return;
        };
        if text == 0 || line < 0 {
            return;
        }
        if line % 10 == 0 {
            entry.title = Some(text);
        } else if entry.lines.len() < LINES {
            entry.lines.push(text);
        }
    }

    /// `SetQuestInfo` (87, `0x4A6EA0`): the chapter of the quest `quest`'s entry, the quest of
    /// the function that runs.
    pub fn set_chapter(&mut self, quest: u32, chapter: i32) {
        if let Some(entry) = self.book.iter_mut().find(|entry| entry.quest == quest) {
            entry.chapter = chapter;
        }
    }

    /// The side quest `quest` made the one the inner pin follows, as a click on its row of the
    /// quest book makes it (`0x49DAB0`, the manager's `+0x3A8`): one in the log, not ended, that
    /// the pin may follow ([`pinned`]); whether it is. The original's click tracks one of 9000
    /// to 9499 too, its pin then showing nothing (docs/decisions/interface.md, "Quest book tracks
    /// what the pin follows").
    pub fn track(&mut self, quest: u32) -> bool {
        let tracks = pinned(quest)
            && self.book.iter().any(|entry| {
                entry.quest == quest && !entry.main() && entry.standing == Standing::Entered
            });
        if tracks {
            self.newest[1] = Some(quest);
        }
        tracks
    }

    /// The side quest that the inner pin follows, the newest entered or the one tracked, none of
    /// one that it may not follow ([`pinned`]).
    pub fn tracked(&self) -> Option<u32> {
        self.newest[1].filter(|&quest| pinned(quest))
    }

    /// Whether a marker was set anew since the last call, for the bar's sonar.
    pub fn take_fresh(&mut self) -> bool {
        std::mem::take(&mut self.fresh)
    }
}

/// The longest name of a variable, its record's `char name[32]` with its end (`this+0x7550`).
pub const VARIABLE_NAME: usize = 31;

/// The scripts' variables by name (`this+0x7550`, records of `{char name[32]; i32 value}`,
/// docs/re/netscript.md, "Variables and groups"), a name kept to its first 31 bytes and found
/// without regard to case (`0x859690`, #1054).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Variables(BTreeMap<String, i32>);

impl Variables {
    /// The name as its record keeps it, lower-cased, as it is found case aside.
    fn key(name: &str) -> String {
        let mut end = name.len().min(VARIABLE_NAME);
        while !name.is_char_boundary(end) {
            end -= 1;
        }
        name[..end].to_ascii_lowercase()
    }

    /// The value of the variable `name`, if one was set (an `IF` condition on a variable never set
    /// is false, `0x4987B0`; docs/re/netscript.md, "Variables and groups").
    pub fn get(&self, name: &str) -> Option<i32> {
        self.0.get(&Self::key(name)).copied()
    }

    /// The value of the variable `name`, 0 for one never set.
    pub fn value(&self, name: &str) -> i32 {
        self.get(name).unwrap_or(0)
    }

    /// `SetVar`: the variable `name` set to `value`, made where it is new.
    pub fn set(&mut self, name: &str, value: i32) {
        self.0.insert(Self::key(name), value);
    }
}

/// The trades of a creature (`+0x200`, docs/re/ai.md, "The roll"): a smith (`CreateNPC`'s tag
/// `0x23`), a merchant (`0x24`), a wizard (`0x25`) and the trader of the tag `0x64`, whose talk
/// the tag stamps [`TRADER_TALK`] (`0x4843AF`, `SetNPCState`'s `0x462487`).
pub const SMITH: u32 = 0x1000;
pub const MERCHANT: u32 = 0x2000;
pub const WIZARD: u32 = 0x4000;
pub const TRADER: u32 = 0x400_0000;
pub const TRADER_TALK: u32 = 180_000;

/// The icon over a creature of a talk `talk` (`+0x245`, a dialogue's index or a stamp), of the
/// trades `trades`, whose dialogue's entry holds the icon `entry` (`+0x48`, the type-40 body's
/// second value, as `SetIcon` changes it), `0x499E90`: 4 for a stamp of 160,000 or more (the
/// trader of the tag `0x64`, the stables' horses), else a trade's own (`0x20` to `0x23`), else the
/// entry's, else 0.
pub fn icon(talk: u32, trades: u32, entry: Option<i32>) -> i32 {
    if talk >= 160_000 {
        return 4;
    }
    let traded = [
        (SMITH, 0x20),
        (MERCHANT, 0x21),
        (WIZARD, 0x22),
        (TRADER, 0x23),
    ];
    match traded.iter().find(|(bit, _)| trades & bit != 0) {
        Some(&(_, icon)) => icon,
        None => entry.unwrap_or(0),
    }
}

/// The region of each area, the table of 69 signed bytes at `0x95CBFC`, constant data of the
/// client: the areas 0 to 49 by the list, 50 to 68 the regions 51 to 69 (docs/re/sound.md, "The
/// region's music").
const REGIONS: [u8; 69] = [
    0, 1, 2, 3, 4, 7, 10, 9, 8, 111, 6, 5, 0, 25, 26, 24, 24, 24, 24, 0, 15, 12, 13, 0, 110, 0, 0,
    25, 0, 0, 13, 17, 16, 18, 19, 0, 19, 20, 21, 23, 0, 0, 22, 22, 25, 27, 14, 28, 20, 26, 51, 52,
    53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69,
];

/// The region of a sector of the area `area` (the world record's `+0x2C0`, `world.ron`'s `area`),
/// as `0x602250` turns one into the other; 0, no region, past the table, which the client reads
/// on without a bound (no area of the world is past it).
pub fn region(area: u8) -> u16 {
    REGIONS.get(usize::from(area)).copied().map_or(0, u16::from)
}

/// The regions of the Underworld whose townsfolk say a generic line (`0x549920`).
pub const UNDERWORLD: std::ops::RangeInclusive<u16> = 50..=69;
/// The kinds of the townsfolk by which the generic lines go (`0x549920`'s switches and
/// `0x549610`, `0x549630`, `0x549660`).
const FARMERS: [u32; 8] = [220, 221, 242, 243, 244, 361, 362, 368];
const SEVENS: [u32; 6] = [232, 233, 239, 240, 241, 364];
const NINES: [u32; 16] = [
    170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 214, 215, 356, 357,
];
const EIGHTS: [u32; 5] = [192, 329, 342, 343, 363];
const AS: [u32; 5] = [216, 217, 218, 219, 238];
const BS: [u32; 9] = [34, 131, 355, 709, 710, 711, 712, 713, 714];
/// The regions whose atmospheres mark the chapters of the generic lines (`0x549AA1`…).
const CHAPTERS: [u16; 4] = [52, 53, 54, 57];

/// A line of `R(1, 5)` of a group's name: `NPCUWR_<group><n>`, as the formats at `0x95641C` on
/// write it.
fn line(group: &str, dice: &mut impl Dice) -> String {
    format!("NPCUWR_{group}{}", dice.below(5) + 1)
}

/// The generic line that a townsperson of the kind `kind` in the region `region` of the
/// Underworld says, of the regions' atmospheres `atmosphere` (the interpreter's `+0x7750`, kept
/// strictly for `atmo_rg<n>` rather than the original's inverted `_strnicmp` at `0x49CAB8`:
/// docs/decisions/sound.md, "Underworld atmospheres keep to atmo_rg alone"), drawn
/// by `dice`, which the original seeds with the creature's id at each query so that it says the
/// same line while the atmospheres stand (`0x549920`, docs/re/netscript.md, "Dialogues"): none
/// outside the regions 50 to 69. In a case of 3 a line of the chapter, the first of the regions
/// 52, 53, 54 and 57 whose atmosphere is 0: of the farmers `11` else `12`; of the region 55 `21`
/// else `22`; of the kinds of the nines `31` else `12` or `22`; of the kinds of the `a`s `41`
/// else `12` or `22`; after them all `51`. Else in a case of 2 a line of the region, `52` to `58`
/// of the regions 51, 52, 55, 53, 54, 56 and 57 on, none of the region 50; else a line of the
/// kind and of the region's atmosphere `k`, 1 below 1, 2 at 1, 3 above: `6k` of the farmers,
/// `7k`, `9k`, `8k`, `ak` and `bk` of their kinds, none of another kind. Each line's number is
/// `R(1, 5)`.
pub fn underworld_line(
    kind: u32,
    region: u16,
    atmosphere: impl Fn(u16) -> i32,
    dice: &mut impl Dice,
) -> Option<String> {
    if !UNDERWORLD.contains(&region) {
        return None;
    }
    if dice.below(3) == 0 {
        let chapter = CHAPTERS.iter().position(|&region| atmosphere(region) == 0);
        let either = |dice: &mut _| {
            let number = dice_below(dice, 5) + 1;
            let first = dice_below(dice, 2) + 1;
            format!("NPCUWR_{first}2{number}")
        };
        return Some(match chapter {
            Some(0) if FARMERS.contains(&kind) => line("11", dice),
            Some(0) => line("12", dice),
            Some(1) if region == 55 => line("21", dice),
            Some(1) => line("22", dice),
            Some(2) if NINES.contains(&kind) => line("31", dice),
            Some(3) if AS.contains(&kind) => line("41", dice),
            Some(2 | 3) => either(dice),
            _ => line("51", dice),
        });
    }
    if dice.below(2) != 0 {
        let group = match region {
            51 => "52",
            52 => "53",
            55 => "54",
            53 => "55",
            54 => "56",
            56 => "57",
            57.. => "58",
            _ => return None,
        };
        return Some(line(group, dice));
    }
    let k = match atmosphere(region) {
        ..1 => 1,
        1 => 2,
        _ => 3,
    };
    let group = if FARMERS.contains(&kind) {
        '6'
    } else if SEVENS.contains(&kind) {
        '7'
    } else if NINES.contains(&kind) {
        '9'
    } else if EIGHTS.contains(&kind) {
        '8'
    } else if AS.contains(&kind) {
        'a'
    } else if BS.contains(&kind) {
        'b'
    } else {
        return None;
    };
    Some(line(&format!("{group}{k}"), dice))
}

/// A roll of `dice` below `n`, as a closure's argument takes it.
fn dice_below(dice: &mut impl Dice, n: u32) -> u32 {
    dice.below(n)
}

/// The regions whose `Region<n>Init` has run (the interpreter's tree at `+0x350`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Regions(BTreeSet<u16>);

impl Regions {
    /// Whether the `Init` of the region `region` runs as a sector of the region runs its own
    /// `Init` (`0x492880`, which the sector's runner `0x493680` calls before it): the first time
    /// alone, the region marked run then whether or not the tree holds a `Region<n>Init` for it.
    /// In a game of one player a region runs its `Init` once, whichever of its areas' sectors
    /// comes first.
    pub fn init(&mut self, region: u16) -> bool {
        self.0.insert(region)
    }

    /// Whether the region `region` has run its `Init`.
    pub fn ran(&self, region: u16) -> bool {
        self.0.contains(&region)
    }
}

/// The regions entered and the current region, by which the regions' `Enter` and `Exit` run
/// (docs/re/spawning.md, "The regions' `Enter` and `Exit`"): each region whose `Region<n>Enter`
/// has run since its last `Region<n>Exit` (the byte entered, `+5` of its entry of the
/// interpreter's tree at `+0x350`), which a save keeps, and the region whose `Exit` runs next
/// (`0x94E088`), which it does not, none at a new game and at a load.
///
/// In a game of one player the hero's region has run its `Init` by the time its `Enter` runs,
/// the walk's first pass running it, so the tree's tests of a region's `Init` pass here.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entered {
    regions: BTreeSet<u16>,
    #[serde(skip)]
    current: Option<u16>,
}

/// A region's function that a walk runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionRun {
    /// `Region<n>Enter` of the region.
    Enter(u16),
    /// `Region<n>Exit` of the region.
    Exit(u16),
}

impl Entered {
    /// A sector's `Enter` with the hero in the region `hero` (`0x492C90`): whether the region's
    /// `Enter` runs, which it does once an entry. Before the region counts as entered, where there
    /// is no current region, the lowest-numbered region entered becomes the current one.
    pub fn enter(&mut self, hero: u16) -> bool {
        if self.regions.contains(&hero) {
            return false;
        }
        if self.current.is_none() {
            self.current = self.regions.first().copied();
        }
        self.regions.insert(hero);
        true
    }

    /// A sector's exit with the hero in the region `hero` (`0x493040`): the current region, whose
    /// `Exit` runs, where it is not the hero's; it counts as entered no more, and the hero's
    /// region becomes the current one.
    pub fn exit(&mut self, hero: u16) -> Option<u16> {
        let current = self.current.filter(|&current| current != hero)?;
        self.regions.remove(&current);
        self.current = Some(hero);
        Some(current)
    }

    /// The walk of the 3 × 3 from the sector `from` to the sector `to`, the hero in the region
    /// `hero` (`0x6263B0`): the regions' functions it runs, in order, the region's `Enter` at the
    /// walk's first sector to enter and the `Exit` at its first to leave ([`enters_first`]);
    /// `from` none for the new game's walk about the hero's sector, which comes from afar.
    pub fn walk(&mut self, from: Option<(i32, i32)>, to: (i32, i32), hero: u16) -> Vec<RegionRun> {
        let first = match from {
            Some(from) => enters_first(from, to),
            None => Some(true),
        };
        let Some(enter_first) = first else {
            return Vec::new();
        };
        let mut runs = Vec::new();
        for enter in [enter_first, !enter_first] {
            if enter {
                if self.enter(hero) {
                    runs.push(RegionRun::Enter(hero));
                }
            } else if let Some(left) = self.exit(hero) {
                runs.push(RegionRun::Exit(left));
            }
        }
        runs
    }

    /// Whether the region `region` counts as entered.
    pub fn entered(&self, region: u16) -> bool {
        self.regions.contains(&region)
    }
}

/// Whether the walk of the 3 × 3 from about the sector `from` to about `to` has a sector enter
/// before one leaves (`0x6263B0`'s second pass), none where it does not move. The pass takes the
/// places in the order of a sector's neighbours (docs/02 §5.1), (x − 1, y − 1) first, where the
/// new 3 × 3's sector enters unless the old holds it, and else the old one's leaves, which it
/// then always does: so a walk enters first unless it moves by 0 to 2 sectors along both axes.
pub fn enters_first(from: (i32, i32), to: (i32, i32)) -> Option<bool> {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    if (dx, dy) == (0, 0) {
        return None;
    }
    let leaves = (0..=2).contains(&dx) && (0..=2).contains(&dy);
    Some(!leaves)
}

/// The entries of the areas' table (`0x61D450`, 256 of 24 bytes) that stand pacified, `+2` above
/// `+3` (`0x61DB10`): those that the scripts' `RegionFrei` (124, `0x475C70`) set to 100
/// (`0x61D540(N, 1, 100.0, 1)`), by their number, which the hero's remark at an area's border
/// looks up by the sector's region (docs/decisions/sound.md, "Pacified land told by its region";
/// docs/re/sound.md, "The hero's comments"; **hypothesis**: `+3`, which nothing is found to write,
/// is 0).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pacified(BTreeSet<u8>);

impl Pacified {
    /// `RegionFrei`'s number `n`, held to 0 to 255, pacified: the entry's number.
    pub fn pacify(&mut self, n: i32) -> u8 {
        let entry = u8::try_from(n.clamp(0, 255)).unwrap_or(u8::MAX);
        self.0.insert(entry);
        entry
    }

    /// Whether the entry `entry` stands pacified.
    pub fn holds(&self, entry: u8) -> bool {
        self.0.contains(&entry)
    }
}

/// The places that the scripts name (`DefPos`, 23, `0x478780`): a name and up to four numbers,
/// the first two a global cell, the third a radius and the fourth the level, as a record's field
/// of a cell takes the place by its name ([`Place::of`]); a name defined again replaces its entry.
/// The names are kept lower-cased, as `opensacred-game` looks them up.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Positions(BTreeMap<String, Vec<i32>>);

impl Positions {
    /// `DefPos`: the place `name` at the first four of `numbers` other than −1, each of which
    /// fills the first of the place's four still −1; nothing of fewer than two, its x and its y
    /// (`0x478780`; docs/re/netscript.md, "Spawns and markers").
    pub fn define(&mut self, name: &str, numbers: &[i32]) {
        if let Some(numbers) = kept(numbers) {
            self.0.insert(name.to_lowercase(), numbers);
        }
    }

    /// `DefPos` of a second name `like`: the place `name` at the place `like`'s first three
    /// numbers, a number that it lacks and the level −1; nothing where no place is named `like`
    /// (`0x478780`; docs/re/netscript.md, "Spawns and markers").
    pub fn define_like(&mut self, name: &str, like: &str) {
        let Some(numbers) = self.get(like) else {
            return;
        };
        let numbers = (0..3)
            .map(|i| numbers.get(i).copied().unwrap_or(-1))
            .chain([-1])
            .collect();
        self.0.insert(name.to_lowercase(), numbers);
    }

    /// The numbers of the place `name`, whatever its case.
    pub fn get(&self, name: &str) -> Option<&[i32]> {
        self.0.get(&name.to_lowercase()).map(Vec::as_slice)
    }

    /// The place `name` as a record's field of a cell takes it ([`Place::of`]).
    pub fn place(&self, name: &str) -> Option<Place> {
        Place::of(self.get(name)?)
    }

    /// The places of `loaded`, each a name and its numbers, that it does not name yet, each as
    /// [`Self::define`] takes it: the table that the tree's load fills before any record runs
    /// (`0x46F9B0`; docs/re/netscript.md, "The tree's load and its tables"), under the places
    /// that the runs defined.
    pub fn underlay<'a>(&mut self, loaded: impl IntoIterator<Item = (&'a str, &'a [i32])>) {
        for (name, numbers) in loaded {
            if let (std::collections::btree_map::Entry::Vacant(entry), Some(numbers)) =
                (self.0.entry(name.to_lowercase()), kept(numbers))
            {
                entry.insert(numbers);
            }
        }
    }

    /// Each name lower-cased and its place, as a record's field of a cell takes it, of the
    /// names whose numbers make one ([`Place::of`]).
    pub fn places(&self) -> impl Iterator<Item = (&str, Place)> {
        self.0
            .iter()
            .filter_map(|(name, numbers)| Some((name.as_str(), Place::of(numbers)?)))
    }
}

/// The numbers that a `DefPos` keeps of `numbers` ([`Positions::define`]), none of fewer than two.
fn kept(numbers: &[i32]) -> Option<Vec<i32>> {
    let kept: Vec<i32> = numbers
        .iter()
        .copied()
        .filter(|&n| n != -1)
        .take(4)
        .collect();
    (kept.len() >= 2).then_some(kept)
}

/// A `DefPos`'s place as the field reader takes it for a record's cell by its name (`0x04`,
/// `0x0C`, `0x0D`; `0x472BC0` at `0x474528` to `0x47463A`; docs/decisions/netscript.md, "Places'
/// cells drawn by their records"): its cell, its third number a radius in cells about it, and its
/// fourth the level, 0 for one below 0 or none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    pub cell: (i32, i32),
    pub radius: i32,
    pub level: i32,
}

impl Place {
    /// The place of a `DefPos`'s numbers, none without two.
    pub fn of(numbers: &[i32]) -> Option<Self> {
        let [x, y, rest @ ..] = numbers else {
            return None;
        };
        Some(Self {
            cell: (*x, *y),
            radius: rest.first().copied().unwrap_or(0),
            level: rest.get(1).copied().unwrap_or(0).max(0),
        })
    }

    /// The cell that a record's field takes of it: the cell itself for a radius of 0 or less;
    /// else up to [`SPREAD_TRIES`] cells drawn about it, each `rand() % (2r + 1)` less the radius
    /// along x and then along y, the first where `free` holds, else the last drawn (`0x474528`;
    /// `free` the test of `0x472AF0`, which a cell of no sector passes). The scripts' creatures
    /// made at one place so stand apart, each at its own cell (seen in the original: the start's
    /// soldiers of `posSoldatenDMG`, of the radius 6, on cells of their own about it, other cells
    /// at each new game).
    pub fn drawn(
        &self,
        dice: &mut impl crate::spawning::Dice,
        free: impl Fn((i32, i32)) -> bool,
    ) -> (i32, i32) {
        let span = self
            .radius
            .checked_mul(2)
            .and_then(|d| d.checked_add(1))
            .and_then(|span| u32::try_from(span).ok());
        let Some(span) = span.filter(|_| self.radius > 0) else {
            return self.cell;
        };
        let mut cell = self.cell;
        for _ in 0..SPREAD_TRIES {
            let mut along =
                |centre: i32| centre - self.radius + i32::try_from(dice.below(span)).unwrap_or(0);
            let x = along(self.cell.0);
            let y = along(self.cell.1);
            cell = (x, y);
            if free(cell) {
                break;
            }
        }
        cell
    }
}

/// The cells that [`Place::drawn`] tries at most (`0x474528`).
pub const SPREAD_TRIES: u32 = 10;

/// The cells of a sector's side, by which the client splits a base trigger's box (`>> 6`).
const SIDE: i32 = 64;

/// A part of a base trigger's box within one sector (`0x622E80`: an entry of 0x4C bytes of the
/// sector's list at `+0x204`): its name, its layer, and its corners, the lower first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TriggerBox {
    pub name: String,
    pub layer: u8,
    pub from: (i32, i32),
    pub to: (i32, i32),
}

/// The layer as a base trigger's lookup takes it: the layers 0 and 1, the ground and a
/// building's ground floor, alike (`0x6230C0`).
fn trigger_layer(layer: u8) -> u8 {
    if layer < 2 { 0 } else { layer }
}

/// The base triggers (`SetBaseTrigger`, 4, `0x4819A0`), each sector's parts of their boxes in the
/// order they were set (`0x63C970`, `0x622E80`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Triggers(BTreeMap<(i32, i32), Vec<TriggerBox>>);

impl Triggers {
    /// `SetBaseTrigger`: the trigger `name` on the box from the corner `first`, a global cell and
    /// a layer, to the cell `second`, one cell where it is missing; the corners ordered, the
    /// layer in 0..=16 else 0, and the box split at the sectors' edges, each sector's part
    /// appended to its list.
    pub fn set(&mut self, name: &str, first: (i32, i32, i32), second: Option<(i32, i32)>) {
        let (x0, y0, layer) = first;
        let (x1, y1) = second.unwrap_or((x0, y0));
        let layer = u8::try_from(layer).ok().filter(|&l| l <= 16).unwrap_or(0);
        let (left, right) = (x0.min(x1), x0.max(x1));
        let (top, bottom) = (y0.min(y1), y0.max(y1));
        for sx in left.div_euclid(SIDE)..=right.div_euclid(SIDE) {
            for sy in top.div_euclid(SIDE)..=bottom.div_euclid(SIDE) {
                let from = (left.max(sx * SIDE), top.max(sy * SIDE));
                let to = (
                    right.min(sx * SIDE + SIDE - 1),
                    bottom.min(sy * SIDE + SIDE - 1),
                );
                self.0.entry((sx, sy)).or_default().push(TriggerBox {
                    name: name.to_owned(),
                    layer,
                    from,
                    to,
                });
            }
        }
    }

    /// `DelBaseTrigger` (5, `0x4817F0`, `0x63CB10`): the boxes of the trigger `name`, whatever its
    /// case, taken out of every sector, or with a corner `about` (the lower of its record's two)
    /// out of that corner's sector and its eight neighbours; each taken out as the client takes
    /// it, the sector's last box moved into its place (`0x622FA0`).
    pub fn delete(&mut self, name: &str, about: Option<(i32, i32)>) {
        let sectors: Vec<(i32, i32)> = match about {
            None => self.0.keys().copied().collect(),
            Some((x, y)) => {
                let (sx, sy) = (x.div_euclid(SIDE), y.div_euclid(SIDE));
                (sx - 1..=sx + 1)
                    .flat_map(|x| (sy - 1..=sy + 1).map(move |y| (x, y)))
                    .collect()
            }
        };
        for sector in sectors {
            if let Some(boxes) = self.0.get_mut(&sector) {
                while let Some(at) = boxes.iter().position(|b| b.name.eq_ignore_ascii_case(name)) {
                    boxes.swap_remove(at);
                }
            }
        }
    }

    /// The trigger of the global cell `cell` on the layer `layer` in `sector`'s trigger list
    /// (`0x6230C0`): the first box of `sector` that holds `cell` on `layer`, the layers 0 and 1
    /// alike. Used by the first-step placement guard (`0x593CE0`), which searches the walker's
    /// sector before the step (`+0x18`) rather than `cell`'s sector.
    pub fn at_in_sector(&self, sector: (i32, i32), (x, y): (i32, i32), layer: u8) -> Option<&str> {
        let layer = trigger_layer(layer);
        self.0
            .get(&sector)?
            .iter()
            .find(|b| {
                trigger_layer(b.layer) == layer
                    && (b.from.0..=b.to.0).contains(&x)
                    && (b.from.1..=b.to.1).contains(&y)
            })
            .map(|b| b.name.as_str())
    }

    /// The trigger of the global cell `cell` on the layer `layer`: the first of its sector's
    /// boxes that holds it on its layer, the layers 0 and 1 alike (`0x6230C0`).
    pub fn at(&self, (x, y): (i32, i32), layer: u8) -> Option<&str> {
        self.at_in_sector((x.div_euclid(SIDE), y.div_euclid(SIDE)), (x, y), layer)
    }

    /// The base trigger boxes registered in `sector`, in the order they were set.
    pub fn in_sector(&self, sector: (i32, i32)) -> &[TriggerBox] {
        self.0.get(&sector).map_or(&[], Vec::as_slice)
    }

    /// Each sector that holds a part of a base trigger's box, and its parts in their order.
    pub fn sectors(&self) -> impl Iterator<Item = ((i32, i32), &[TriggerBox])> {
        self.0
            .iter()
            .map(|(&sector, boxes)| (sector, boxes.as_slice()))
    }
}

/// The quest and the trigger of a base trigger's function (`OMO<quest><name>`, the compiler's
/// `OMO%d%s` at `0x45C192`): the quest −1 for none.
pub fn trigger_function(name: &str) -> Option<(i32, &str)> {
    let rest = name.strip_prefix("OMO")?;
    let digits = rest.strip_prefix('-').unwrap_or(rest);
    let end = digits
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(digits.len());
    if end == 0 {
        return None;
    }
    let split = rest.len() - digits.len() + end;
    let quest = rest[..split].parse().ok()?;
    Some((quest, &rest[split..]))
}

/// A scripts' timer (`SetTimer`, 56, `0x4982D0`; an entry of 0x4C bytes of the calendar's list):
/// its id, the function it runs, its time in the game's minutes, and the minute it was set, of
/// the game's minutes elapsed since the new game (docs/decisions/netscript.md, "Scripts' timers in
/// elapsed minutes").
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Timer {
    pub id: i32,
    pub function: String,
    pub time: i32,
    pub set: u64,
}

/// The scripts' timers in their order, and the game's minutes elapsed since the new game, which
/// they count by (the client counts by its calendar, whose months drift, #933).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Timers {
    list: Vec<Timer>,
    minutes: u64,
}

impl Timers {
    /// `SetTimer`: the timer `id` (0 or more) runs `function` (a name) after `time` minutes
    /// (above 0), counted from now; a timer of that id already set takes the new function, time
    /// and moment in its place, which starts it anew (`0x417710`), and the others are appended.
    pub fn set(&mut self, id: i32, function: &str, time: i32) {
        if id < 0 || time <= 0 || function.is_empty() {
            return;
        }
        let timer = Timer {
            id,
            function: function.to_owned(),
            time,
            set: self.minutes,
        };
        match self.list.iter_mut().find(|t| t.id == id) {
            Some(old) => *old = timer,
            None => self.list.push(timer),
        }
    }

    /// `DelTimer` (57, `0x4985E0`, `0x4177E0`): the first timer of the id `id` taken out, the
    /// list's last moved into its place.
    pub fn delete(&mut self, id: i32) {
        if let Some(at) = self.list.iter().position(|t| t.id == id) {
            self.list.swap_remove(at);
        }
    }

    /// A minute of the game's clock completed.
    pub fn tick(&mut self) {
        self.minutes += 1;
    }

    /// The game's minutes elapsed since the new game.
    pub fn minutes(&self) -> u64 {
        self.minutes
    }

    /// The first timer of the list whose time has passed since it was set (`0x416F00`), which
    /// runs its function; [`Self::ran`] takes it out after.
    pub fn due(&self) -> Option<&Timer> {
        self.list.iter().find(|t| {
            u64::try_from(t.time).is_ok_and(|time| t.set.saturating_add(time) <= self.minutes)
        })
    }

    /// Every timer of the id `id` taken out, as one of it has run, each as the list's last
    /// moved into its place (`0x4171B0`).
    pub fn ran(&mut self, id: i32) {
        while let Some(at) = self.list.iter().position(|t| t.id == id) {
            self.list.swap_remove(at);
        }
    }

    /// The timers in their order.
    pub fn list(&self) -> &[Timer] {
        &self.list
    }
}

/// A scripts' drop (`SetDrop`): the creature type that drops the item, and its chance in per
/// cent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScriptDrop {
    pub creature: u32,
    pub item: u32,
    pub chance: u32,
}

/// The scripts' drops (`SetDrop`, 137, `0x4AFFF0`; docs/re/items.md, "The scripts' drops"), kept
/// by the creature type and the item in the order they were set, where the client keeps one
/// entry per creature type (docs/decisions/netscript.md, "Scripts' drops per creature and item",
/// #930).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Drops(Vec<ScriptDrop>);

impl Drops {
    /// `SetDrop`: the creature type `creature` drops the item `item` at `chance` per cent; a pair
    /// set again takes its new chance in its place, and a chance of 0 takes the pair out.
    pub fn set(&mut self, creature: u32, item: u32, chance: u32) {
        let at = self
            .0
            .iter()
            .position(|d| d.creature == creature && d.item == item);
        match (at, chance) {
            (Some(at), 0) => {
                self.0.remove(at);
            }
            (Some(at), chance) => self.0[at].chance = chance,
            (None, 0) => {}
            (None, chance) => self.0.push(ScriptDrop {
                creature,
                item,
                chance,
            }),
        }
    }

    /// The items that the creature type `creature` drops and their chances, in their order.
    pub fn of(&self, creature: u32) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.0
            .iter()
            .filter(move |d| d.creature == creature)
            .map(|d| (d.item, d.chance))
    }
}

/// The prefixes of the names in the script manager's list (`+0x358`) that are no creature's death
/// function: an item's taking and use, and a sight (`0x4A71F0`, `0x94E1CC`, `0x94E1C4`,
/// `0x94E1D4`).
const NOT_DEATHS: [&str; 3] = ["Take:", "Use:", SIGHT];
/// The prefix of a sight function's entry, which `CreateNPC`'s, `SetNPCState`'s and
/// `SetGroupState`'s `0x60` keep (`0x94E1D4`, #1025).
const SIGHT: &str = "See:";
/// The prefix of the names that a death or a `SetNPCState` leaves in the list (`0x94E1BC`).
const KEPT: &str = "wegw";

/// A creature's functions in the script manager's list (`+0x358`, entries of its id and a name
/// of 64 bytes; docs/re/netscript.md, "The deaths' functions"), in their order: those of its
/// `CreateNPC`'s and its `SetNPCState`s' tags `0x05`, of which its death runs one, and its sight
/// functions of their `0x60`, which it does not.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeathFunctions(Vec<String>);

impl DeathFunctions {
    /// `CreateNPC`'s `0x05`: the death's function `name` added (`0x4B9740`).
    pub fn add(&mut self, name: &str) {
        self.0.push(name.to_owned());
    }

    /// `CreateNPC`'s and `SetNPCState`'s `0x60`: the sight function `name` added, its entry's
    /// name prefixed `See:` (`0x94E1D4`), so that no death runs it (#1025).
    pub fn see(&mut self, name: &str) {
        self.0.push(format!("{SIGHT}{name}"));
    }

    /// `SetNPCState`'s `0x05`: the entries that a death takes out taken out first
    /// ([`Self::take_out`], `0x464330(id, 0, 1)` at `0x461FBC`), then `name` added.
    pub fn set(&mut self, name: &str) {
        self.take_out();
        self.add(name);
    }

    /// The function that the creature's death runs, taken out with the others of its kind: the
    /// first entry of no item's prefix nor a sight's (`0x4A71F0` with an empty name), then each
    /// entry of no `:` or of `See:` but those of [`KEPT`] (`0x464330(id, 1, 1)`); none where the
    /// list holds no such first entry (`0x53E915`, `0x52F769`).
    pub fn take(&mut self) -> Option<String> {
        let first = self
            .0
            .iter()
            .find(|name| !NOT_DEATHS.iter().any(|prefix| name.starts_with(prefix)))
            .cloned()?;
        self.take_out();
        Some(first)
    }

    /// The sight function that the creature's sight runs (`sdk_WAKE` `0x59F580`, `0x4A71F0` with
    /// `See:`; #2475): the first `See:` entry's name, which stays in the list.
    pub fn sight(&self) -> Option<&str> {
        self.0.iter().find_map(|name| name.strip_prefix(SIGHT))
    }

    /// Takes out the entries of no `:` or of `See:`, but those of [`KEPT`] (`0x464330` with its
    /// fourth argument 1).
    fn take_out(&mut self) {
        self.0.retain(|name| {
            let taken = !name.contains(':') || name.starts_with(SIGHT);
            !taken || name.starts_with(KEPT)
        });
    }

    /// Whether it holds no function.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether it holds an entry of no item's prefix nor a sight's, by which its creature's body
    /// lies on (`0x4A71F0` with an empty name, `0x53ECA0`'s lying step; #2501): after the death
    /// took its functions out ([`Self::take`]), a [`KEPT`] one or one a script added again.
    pub fn holds(&self) -> bool {
        self.0
            .iter()
            .any(|name| !NOT_DEATHS.iter().any(|prefix| name.starts_with(prefix)))
    }
}

/// A count of the scripts (`SetOnKill`, `SetOnCollect`; entries of 76 bytes): a creature's or an
/// item's type, the count left and the count asked, and the function that runs once it is done.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Count {
    pub kind: u32,
    pub left: u32,
    pub asked: u32,
    pub function: String,
}

/// What a count does as a type is counted ([`Counts::count`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Counted {
    /// Its count goes on: so many counted of so many asked (the engine's event `0xB` with the
    /// line of the type's name and the counts, `scripts::count_line` in the game, #3448).
    Goes { counted: u32, asked: u32 },
    /// It is done: its function runs, the entry taken out.
    Done(String),
}

/// The scripts' counts by type (`SetOnKill`, 135, `0x4AF190`, at `+0x7614`; `SetOnCollect`, 136,
/// `0x4AF8C0`, at `+0x7620`; docs/re/netscript.md, "`SetGroupState`, `DelNPC`, `SetOnKill` and
/// `SetOnCollect`"), in the order set.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counts(Vec<Count>);

impl Counts {
    /// A record's count of `count` for the type `kind`, with the function `function` where it
    /// names one: a type counted already starts again at the new count, and takes the new
    /// function if any; a count of 0 takes it out; a new type is kept only with a function.
    pub fn set(&mut self, kind: u32, count: u32, function: Option<&str>) {
        let at = self.0.iter().position(|c| c.kind == kind);
        match (at, count, function) {
            (Some(at), 0, _) => {
                self.0.remove(at);
            }
            (Some(at), count, function) => {
                let entry = &mut self.0[at];
                entry.left = count;
                entry.asked = count;
                if let Some(function) = function {
                    function.clone_into(&mut entry.function);
                }
            }
            (None, 0, _) | (None, _, None) => {}
            (None, count, Some(function)) => self.0.push(Count {
                kind,
                left: count,
                asked: count,
                function: function.to_owned(),
            }),
        }
    }

    /// Counts one of the type `kind` on the first entry of that type (`0x4AA630`, `0x4AAAE0`);
    /// none where no entry counts it.
    pub fn count(&mut self, kind: u32) -> Option<Counted> {
        self.count_matching(|entry| entry == kind)
    }

    /// Counts one on the first entry whose stored type satisfies `matches`, decrementing it and
    /// removing it at 0 (`0x4AA630`, `0x4AAAE0`): used by `SetOnCollect` so a creature-typed entry
    /// matches every active `SetDrop` item of that creature without overwriting its stored type.
    pub fn count_matching(&mut self, mut matches: impl FnMut(u32) -> bool) -> Option<Counted> {
        let at = self.0.iter().position(|c| matches(c.kind))?;
        let entry = &mut self.0[at];
        entry.left = entry.left.saturating_sub(1);
        if entry.left > 0 {
            return Some(Counted::Goes {
                counted: entry.asked - entry.left,
                asked: entry.asked,
            });
        }
        Some(Counted::Done(self.0.remove(at).function))
    }

    /// The active counts as `(kind, left)` pairs, in the order set.
    pub fn entries(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.0.iter().map(|c| (c.kind, c.left))
    }
}

/// An entry of `ReplaceSpawn` (96, `0x4A79D0`; docs/re/netscript.md, "`ReplaceSpawn`: the fills
/// of an area"): the fills of an area that it changes, its pairs of types, each a type replaced
/// and its replacement, the side it gives the runs it changes, hostile with `0x08`, and the flags
/// word it gives their creatures ([`spawn_word`], `+0x34`; #3073).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Replacement {
    pub area: u8,
    pub pairs: Vec<(u32, u32)>,
    pub hostile: bool,
    #[serde(default)]
    pub word: u32,
}

/// The flags word of a `ReplaceSpawn` record of the tags `tags` (`0x4A7B1D`–`0x4A7B8B`): each tag's
/// bit OR'd in, `0x46` the guards' mode `0x4000` and `0x12` 1 among them, the only two that the
/// trees' records carry; `0x14`, which clears the bits of the low half taken before it, is left
/// out (docs/decisions/netscript.md, "ReplaceSpawn ignores tags 0x14, 0x04 and 0x19").
pub fn spawn_word(tags: impl IntoIterator<Item = u8>) -> u32 {
    tags.into_iter()
        .map(|tag| match tag {
            0x12 => 0x1,
            0x13 => 0x2,
            0x2B => 0x8,
            0x2E => 0x10,
            0x30 => 0x20,
            0x2F | 0x31 => 0x40,
            0x32 => 0x80,
            0x42 => 0x400,
            0x43 => 0x800,
            0x44 => 0x1000,
            0x45 => 0x2000,
            0x46 => 0x4000,
            0x4C => 0x8000,
            0x50 => 0x1_0000,
            0x85 => 0x200_0000,
            0x74 => 0x800_0000,
            _ => 0,
        })
        .fold(0, |word, bit| word | bit)
}

/// The tags whose bits [`spawn_word`] takes.
pub const SPAWN_WORD_TAGS: [u8; 17] = [
    0x12, 0x13, 0x2B, 0x2E, 0x30, 0x2F, 0x31, 0x32, 0x42, 0x43, 0x44, 0x45, 0x46, 0x4C, 0x50, 0x85,
    0x74,
];

/// The entries of the scripts' `ReplaceSpawn`s, in order (the interpreter's vector `+0x394`),
/// which the fills of the sectors read as they come in (#55). Nothing takes one out.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Replacements(Vec<Replacement>);

impl Replacements {
    /// Adds `entry`, as `0x4A79D0` does: every entry of its area and its types first takes its
    /// place, and it is appended all the same.
    pub fn add(&mut self, entry: Replacement) {
        let types = |entry: &Replacement| {
            entry
                .pairs
                .iter()
                .map(|&(from, _)| from)
                .collect::<Vec<_>>()
        };
        let replaced = types(&entry);
        for kept in &mut self.0 {
            if kept.area == entry.area && types(kept) == replaced {
                *kept = entry.clone();
            }
        }
        self.0.push(entry);
    }

    /// The fill `fill` of a sector of the area `area` as the entries change it, in their order
    /// (`0x47C610`, while an `Enter` runs): each line of a type that an entry of the area replaces
    /// takes the new type, its weight and hostility kept, and a run where a line was replaced
    /// takes the entry's side for all its lines and its flags word for its creatures, the last
    /// such entry's (`0x47D096`–`0x47D152`, #3073).
    pub fn fill(&self, area: u8, fill: &Fill) -> Fill {
        let mut fill = fill.clone();
        for entry in self.0.iter().filter(|entry| entry.area == area) {
            let mut changed = false;
            for line in &mut fill.entries {
                if let Some(&(_, to)) = entry.pairs.iter().find(|&&(from, _)| from == line.creature)
                {
                    line.creature = to;
                    changed = true;
                }
            }
            if changed {
                for line in &mut fill.entries {
                    line.hostile = entry.hostile;
                }
                fill.word = entry.word;
            }
        }
        fill
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// The areas whose lists `RegionChange` keeps (`+0x1048`, 50 lists of `0xAC` bytes): 0 to 49.
pub const AREAS: u8 = 50;

/// A pair of a `RegionChange`'s list (`0x4ABFE0`): the type turned, its new type, and the low
/// half of its record's flags word, which the list keeps in the new type's high half.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Turn {
    pub from: u32,
    pub to: u32,
    pub flags: u16,
}

impl Turn {
    /// The type and the flags word of a `CreateNPC` of the flags word `word` that the pair turns
    /// (`0x482F41`): its new type, and where the pair's flags are not 0, the word's low half
    /// replaced by them, their top bit spread over the high half (`SAR 0x10`).
    pub fn of(self, word: u32) -> (u32, u32) {
        let word = match self.flags {
            0 => word,
            flags => {
                let spread = i32::from(i16::from_ne_bytes(flags.to_ne_bytes()));
                word & 0xFFFF_0000 | u32::from_ne_bytes(spread.to_ne_bytes())
            }
        };
        (self.to, word)
    }
}

/// The lists of `RegionChange` (116, `0x4ABB60`; docs/re/netscript.md, "`ReplaceSpawn` and
/// `RegionChange`"), one by area (`+0x1048`), which a later `CreateNPC` of a cell of the area
/// reads where it carries `0x6B` of 0 (`0x482F41`, #1063, #1102). Only the interpreter's reset
/// empties them (`0x461040`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AreaTypes(BTreeMap<u8, Vec<Turn>>);

impl AreaTypes {
    /// A `RegionChange` of the area `area`, its types `types` taken in pairs (an odd last one
    /// left) and its flags word `word` (`0x4ABFE0`): while a function runs, its record replaces
    /// the area's list; once a function that it called has ended, the runner's index of the
    /// running function at −1 (`0x94E07C`; `appends`), it adds its pairs to the list, past the
    /// list's 20 slots too, where the original writes on over the next area's list. An area
    /// above 49 keeps nothing.
    pub fn add(&mut self, area: u8, types: &[u32], word: u32, appends: bool) {
        if area >= AREAS {
            return;
        }
        let flags = u16::try_from(word & 0xFFFF).unwrap_or(0);
        let pairs = types.as_chunks::<2>().0.iter().map(|&[from, to]| Turn {
            from,
            to: to & 0xFFFF,
            flags,
        });
        let list = self.0.entry(area).or_default();
        if !appends {
            list.clear();
        }
        list.extend(pairs);
    }

    /// The pair of the area `area`'s list that turns a `CreateNPC` of the type `creature`, its
    /// first of that type (`0x482F41`), none where the list holds none.
    pub fn turn(&self, area: u8, creature: u32) -> Option<Turn> {
        self.0
            .get(&area)?
            .iter()
            .find(|turn| turn.from == creature)
            .copied()
    }

    /// The areas whose lists turn the type `creature`, each with its pair ([`Self::turn`]).
    pub fn turns(&self, creature: u32) -> impl Iterator<Item = (u8, Turn)> + '_ {
        self.0
            .keys()
            .filter_map(move |&area| Some((area, self.turn(area, creature)?)))
    }

    /// Whether no list holds a pair.
    pub fn is_empty(&self) -> bool {
        self.0.values().all(Vec::is_empty)
    }
}

/// The flags word of a `RegionChange`'s operand-less tags `tags`, in order (`0x4ABB60`): each
/// tag adds its bit, unlike `CreateNPC`'s modes, and `0x14` clears the low half.
pub fn region_change_word(tags: impl IntoIterator<Item = u8>) -> u32 {
    tags.into_iter().fold(0, |word, tag| match tag {
        0x12 => word | 0x1,
        0x13 => word | 0x2,
        0x14 => word & 0xFFFF_0000,
        0x2B => word | 0x8,
        0x2E => word | 0x10,
        0x30 => word | 0x20,
        0x2F | 0x31 => word | 0x40,
        0x32 => word | 0x80,
        0x42 => word | 0x400,
        0x43 => word | 0x800,
        0x44 => word | 0x1000,
        0x45 => word | 0x2000,
        0x46 => word | 0x4000,
        0x4C => word | 0x8000,
        0x50 => word | 0x1_0000,
        0x74 => word | 0x800_0000,
        0x85 => word | 0x200_0000,
        _ => word,
    })
}

/// A `RegionChange` (116, `0x4ABB60`) as its record reads: its area (`0x69`'s number, 0 without
/// one), its types (`0x02`), its flags word ([`region_change_word`]) and its side, hostile with
/// `0x08` and peaceful with `0x0E`, the last of them, else neither. It changes the creatures that
/// exist in its area (`0x4ABFE0`, #1064; docs/re/netscript.md, "The NPCs that later events
/// remove") and keeps its pairs for the later `CreateNPC`s ([`AreaTypes`], #1063).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AreaChange {
    pub area: u8,
    pub types: Vec<u32>,
    pub word: u32,
    pub hostile: Option<bool>,
}

impl AreaChange {
    /// The `RegionChange` of the operands `ops`, none where its area is not one of the 50
    /// ([`AREAS`]): the applier then does nothing.
    pub fn of(ops: &[opensacred_data::netscript::Operand]) -> Option<Self> {
        use opensacred_data::netscript::Value;
        let mut area = 0;
        let mut types = Vec::new();
        let mut marks = Vec::new();
        let mut hostile = None;
        for op in ops {
            match (op.tag, &op.value) {
                (0x02, Value::I32(creature)) => types.extend(u32::try_from(*creature).ok()),
                // The number of its text, as the C library reads one, 0 for none.
                (0x69, Value::Str(text) | Value::Name(text)) => {
                    area = text.trim().parse::<i32>().unwrap_or(0);
                }
                (0x69, Value::I32(number)) => area = *number,
                (tag, Value::Marker) => {
                    match tag {
                        0x08 => hostile = Some(true),
                        0x0E => hostile = Some(false),
                        _ => {}
                    }
                    marks.push(tag);
                }
                _ => {}
            }
        }
        let area = u8::try_from(area).ok().filter(|&area| area < AREAS)?;
        Some(Self {
            area,
            types,
            word: region_change_word(marks),
            hostile,
        })
    }

    /// Its pairs of types, an odd last one left.
    pub fn pairs(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.types
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&[from, to]| (from, to))
    }

    /// The type that a creature of the type `creature` takes (`0x4AC1A0` to `0x4AC2B5`): each
    /// pair in order whose new type is not 0 turns the type it has then, and how many turned it;
    /// none where none did.
    pub fn creature(&self, creature: u32) -> Option<(u32, usize)> {
        let (mut now, mut turned) = (creature, 0);
        for (from, to) in self.pairs() {
            if to & 0xFFFF != 0 && from == now {
                now = to & 0xFFFF;
                turned += 1;
            }
        }
        (turned > 0).then_some((now, turned))
    }

    /// The type that an item of the type `item` of a creature turned `times` times takes: at each
    /// turn, each pair in order turns the type it has then (`0x4AC2D0` to `0x4AC3CB`).
    pub fn item(&self, item: u32, times: usize) -> u32 {
        let mut now = item;
        for _ in 0..times {
            for (from, to) in self.pairs() {
                if now == from {
                    now = to & 0xFFFF;
                }
            }
        }
        now
    }

    /// The flags word that a turned creature of the word `word` takes: the record's, the old
    /// word's `0x2000` kept, where the record's is not 0.
    pub fn word(&self, word: u32) -> u32 {
        match self.word {
            0 => word,
            changed => word & 0x2000 | changed,
        }
    }

    /// The side that a turned creature of the side `side` and the new type `creature` takes
    /// (`sdk_STANCE`): a hostile record's makes one not hostile to the heroes hostile, 2, or 14
    /// of the side 7; a peaceful record's makes a hostile one peaceful, 3, or 7 where the
    /// record's word has the guards' mode `0x4000`; any other keeps its side.
    pub fn side(&self, side: u8, creature: u32) -> u8 {
        let against = crate::minds::hostile_to_heroes(side, creature);
        match self.hostile {
            Some(true) if !against => {
                if side == 7 {
                    14
                } else {
                    2
                }
            }
            Some(false) if against => {
                if self.word & 0x4000 != 0 {
                    7
                } else {
                    3
                }
            }
            _ => side,
        }
    }
}

/// The scripts' whole state, as a save keeps it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scripts {
    pub quests: Quests,
    pub variables: Variables,
    pub regions: Regions,
    /// The regions entered (#5146).
    #[serde(default)]
    pub entered: Entered,
    pub positions: Positions,
    pub triggers: Triggers,
    pub timers: Timers,
    pub drops: Drops,
    /// The fills' replacements of the `ReplaceSpawn`s (#55).
    pub replacements: Replacements,
    /// The lists of the `RegionChange`s, by area (#1063).
    pub area_types: AreaTypes,
    /// The kills counted (`SetOnKill`) and the items collected (`SetOnCollect`).
    pub kills: Counts,
    pub collecting: Counts,
    /// The areas' entries that the scripts' `RegionFrei`s pacified (#1247).
    #[serde(default)]
    pub pacified: Pacified,
    /// The local hero's list of the main quest's items, by which `0x3A` finds an item (#1257).
    #[serde(default)]
    pub items: QuestItems,
    /// The game's difficulty, 0 bronze to 4 niobium (`0x182EE44`), which the `IF`s' tags `0x96`
    /// to `0x9A` test (`0x4987B0`; docs/re/fight.md, "The difficulty"; #1125).
    #[serde(default)]
    pub difficulty: u8,
    /// The pools of places that `AddPoolPos` fills (#1518).
    #[serde(default)]
    pub pools: Pools,
    /// The mouse events with uses left: the hidden stashes that `MachVersteck` lays and the hero
    /// has not searched yet (#1518), and the `MouseEvent` records' (#1584).
    #[serde(default)]
    pub stashes: Stashes,
    /// The places' names that the world map writes (`SetMapIcon` with a text, #1577).
    #[serde(default)]
    pub map_names: MapNames,
    /// The places that the maps' lens draws (`SetMapIcon` of a kind, #2932).
    #[serde(default)]
    pub map_places: MapPlaces,
    /// Container-fill balance weights initialized at `0x4614CB` and updated by `BalanceSpawnItem`
    /// (107, `0x475EBE`; docs/re/containers.md, "The contents (`FillChest`)").
    #[serde(default)]
    pub spawn_item: SpawnItem,
    /// Functions marked done by `DeleteFunktionBlock` (`0x46BA90`, `0x46BD87`), keyed by
    /// `(file, key)` so namesakes in separate files stay independent (#2810).
    #[serde(default)]
    pub done: BTreeSet<(String, String)>,
    /// The hero's quest bits, which `HeroQBit` sets and clears and the `IF`s' tags `0x9B` and
    /// `0x9C` test at [`Self::difficulty`]: its character's, which carries them from game to game
    /// and keeps them in a save, not the scripts'.
    #[serde(skip)]
    pub quest_bits: QuestBits,
}

/// Live `BalanceSpawnItem` (107, `0x475EBE`) weights, defaulting to `0x4614CB`'s
/// [`crate::containers::DEFAULT_SPAWN_ITEM`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpawnItem(pub [i64; 8]);

impl Default for SpawnItem {
    fn default() -> Self {
        Self(crate::containers::DEFAULT_SPAWN_ITEM)
    }
}

impl SpawnItem {
    /// Updates the eight balance weights in order from `BalanceSpawnItem`'s `0x0B` operands
    /// (`0x475EBE`).
    pub fn set(&mut self, values: &[i32]) {
        for (slot, &value) in self.0.iter_mut().zip(values) {
            *slot = i64::from(value);
        }
    }
}

/// The hero's quest bits (the statistics' `+0x5724`; docs/re/saves.md, "The hero's quest bits"):
/// a set of [`QUEST_BITS`] bits for each of the five difficulties from bronze, each set in words
/// of 32 bits, the lowest bit first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestBits(pub [[u32; QUEST_WORDS]; DIFFICULTIES]);

/// The quest bits of a difficulty (`0x424D50`, `0x424DA0`).
pub const QUEST_BITS: u32 = 160;
/// The words of a difficulty's quest bits.
const QUEST_WORDS: usize = 5;
/// The difficulties that hold quest bits, bronze to niobium.
const DIFFICULTIES: usize = 5;

impl QuestBits {
    /// Whether the bit `bit` of the difficulty `difficulty` (0 bronze) is set (`0x424D50`): false
    /// for a bit outside 0 to [`QUEST_BITS`] or a difficulty past niobium.
    pub fn holds(&self, difficulty: u8, bit: i32) -> bool {
        Self::place(difficulty, bit).is_some_and(|(set, word, mask)| self.0[set][word] & mask != 0)
    }

    /// Sets the bit `bit` of the difficulty `difficulty`, or clears it (`0x424DA0`); nothing for
    /// a bit or a difficulty that [`Self::holds`] answers false for.
    pub fn set(&mut self, difficulty: u8, bit: i32, on: bool) {
        if let Some((set, word, mask)) = Self::place(difficulty, bit) {
            if on {
                self.0[set][word] |= mask;
            } else {
                self.0[set][word] &= !mask;
            }
        }
    }

    /// The bits of a save of the version 98 or older, whose scripts kept them as the variable
    /// `HeroQBit` of the difficulty played: that word as the bits 0 to 31 of `difficulty`.
    pub fn of_word(difficulty: u8, word: u32) -> Self {
        let mut bits = Self::default();
        if let Some(set) = bits.0.get_mut(usize::from(difficulty)) {
            set[0] = word;
        }
        bits
    }

    /// The set, the word and the mask of the bit `bit` of `difficulty` (`0x424D6B`–`0x424D7D`):
    /// the bit `bit mod 32` of the word `bit / 32`.
    fn place(difficulty: u8, bit: i32) -> Option<(usize, usize, u32)> {
        let set = usize::from(difficulty);
        let bit = u32::try_from(bit).ok().filter(|&bit| bit < QUEST_BITS)?;
        let word = usize::try_from(bit / 32).ok()?;
        (set < DIFFICULTIES).then_some((set, word, 1 << (bit % 32)))
    }
}

/// The scripts' pools of places (`AddPoolPos`, 108; the interpreter's list at `+0x334`, entries
/// of 100 bytes of the kind 2; docs/re/containers.md, "The hidden stashes"): each pool's cells in
/// the order added.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pools(BTreeMap<String, Vec<(i32, i32)>>);

/// The most places of a pool that a pick weighs (`0x4B0C00`).
const MOST_CANDIDATES: usize = 100;

impl Pools {
    /// `AddPoolPos`: the cell `cell` into the pool `name`.
    pub fn add(&mut self, name: &str, cell: (i32, i32)) {
        self.0.entry(name.to_owned()).or_default().push(cell);
    }

    /// One of the pool `name`'s first 100 places at random (`rand() % n`), which leaves the pool;
    /// none of an empty pool.
    pub fn take(
        &mut self,
        name: &str,
        dice: &mut impl crate::spawning::Dice,
    ) -> Option<(i32, i32)> {
        let places = self.0.get_mut(name)?;
        let candidates = places.len().min(MOST_CANDIDATES);
        if candidates == 0 {
            return None;
        }
        let at = if candidates == 1 {
            0
        } else {
            usize::try_from(dice.below(u32::try_from(candidates).unwrap_or(1))).unwrap_or(0)
        };
        Some(places.remove(at))
    }

    /// The places left in the pool `name`.
    pub fn len(&self, name: &str) -> usize {
        self.0.get(name).map_or(0, Vec::len)
    }
}

/// The uses of a mouse event that never run out (`0x4A6950`'s 16,000, which a use leaves as it
/// is, `0x53BA29`).
pub const ENDLESS: u16 = 16_000;

/// How a mouse event shows in the world (`cWorldView_renderTileRow`, `0x62CF12`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Look {
    /// The hidden stash's blink (the flags 2, `0x40A230`).
    #[default]
    Blink,
    /// The sparks of `0x409D00` (neither flag).
    Sparks,
    /// Nothing (the flags 1).
    Hidden,
}

/// A mouse event of `0x4AB160`: a hidden stash (`MachVersteck`) or a `MouseEvent` record's. Its
/// cell and floor, the function that a click runs as the hero arrives, the name of the text the
/// cursor shows over it, its uses left (of [`ENDLESS`] none is spent), how it shows, and its box
/// where it has one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stash {
    pub cell: (i32, i32),
    pub floor: i32,
    pub function: String,
    pub text: String,
    pub uses: u16,
    pub look: Look,
    /// Its box (`0x0C` and `0x0D`, the entry's `+8` to `+0xE`): the corners `x0`, `y0`, `x1`,
    /// `y1` in the original's pixels at the zoom 1 from its cell's point on the screen, edges in,
    /// by which alone the cursor and the click reach it (`0x62CF20`; docs/re/containers.md).
    #[serde(default)]
    pub boxed: Option<[i16; 4]>,
}

impl Default for Stash {
    fn default() -> Self {
        Self {
            cell: (0, 0),
            floor: 0,
            function: String::new(),
            text: String::new(),
            uses: 1,
            look: Look::Blink,
            boxed: None,
        }
    }
}

/// The text's name of a `res:` name.
fn text_key(text: &str) -> &str {
    text.strip_prefix("res:")
        .or_else(|| text.strip_prefix("RES:"))
        .unwrap_or(text)
}

/// The mouse events with uses left, the hidden stashes among them, in the order laid.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stashes(pub Vec<Stash>);

impl Stashes {
    /// Adds `event` (`0x4AB160`) unless an event holds its cell and floor already: whether it did.
    pub fn add(&mut self, event: Stash) -> bool {
        let held = self
            .0
            .iter()
            .any(|other| other.cell == event.cell && other.floor == event.floor);
        if !held {
            self.0.push(event);
        }
        !held
    }

    /// `MouseEvent` (94, `0x4A6950`): an event at the cell (`x`, `y`) and the floor `floor` of the
    /// function `function` and the text `text` (a `res:` name's key, none where empty), of one
    /// use where `once` (`0x66`), else endless; the flags 1 (`0x10`) show nothing, the flags 2
    /// (`0x0F`) the stash's blink, neither the sparks; of the box `boxed` whenever any of its four
    /// numbers (`x0`, `y0`, `x1`, `y1`) is non-zero (`0x4A6560`; screen pick-box emission tests
    /// `x0 != 0 || x1 != 0` at `0x62CF8D`).
    pub fn mouse_event(
        &mut self,
        (x, y, floor): (i32, i32, i32),
        (function, text): (&str, &str),
        (flags, once, boxed): (Option<u8>, bool, [i16; 4]),
    ) {
        if x < 0 || y < 0 || floor < 0 || (function.is_empty() && text.is_empty()) {
            return;
        }
        let look = match flags {
            Some(1) => Look::Hidden,
            Some(_) => Look::Blink,
            None => Look::Sparks,
        };
        self.add(Stash {
            cell: (x, y),
            floor,
            function: function.to_owned(),
            text: text_key(text).to_owned(),
            uses: if once { 1 } else { ENDLESS },
            look,
            boxed: boxed.iter().any(|&v| v != 0).then_some(boxed),
        });
    }

    /// `MachVersteck` (140, `0x4B0C00`): `count` places taken at random from the pool `pool`, each
    /// a stash of the function `function` and the text `text` (a `res:` name's key), as many as
    /// the pool holds.
    pub fn lay(
        &mut self,
        pools: &mut Pools,
        (text, pool, function): (&str, &str, &str),
        count: u32,
        dice: &mut impl crate::spawning::Dice,
    ) {
        for _ in 0..count {
            let Some(cell) = pools.take(pool, dice) else {
                break;
            };
            self.add(Stash {
                cell,
                function: function.to_owned(),
                text: text_key(text).to_owned(),
                ..Stash::default()
            });
        }
    }

    /// The event at `cell` on `floor` used as the hero arrives (`0x53BA29`): it loses a use unless
    /// endless, and leaves the list with none left (`0x4AB640`); the event as it stood before.
    pub fn search(&mut self, cell: (i32, i32), floor: i32) -> Option<Stash> {
        let at = self
            .0
            .iter()
            .position(|stash| stash.cell == cell && stash.floor == floor)?;
        let event = self.0[at].clone();
        let left = &mut self.0[at].uses;
        if *left < ENDLESS {
            *left = left.saturating_sub(1);
        }
        if *left == 0 || *left > ENDLESS {
            self.0.remove(at);
        }
        Some(event)
    }
}

/// The local hero's list of the main quest's items (its inventory entry's, `0x5D8280`): pairs
/// of an item type and a key, the key of the object's script name, which the test `0x3A` asks
/// for (`0x4987B0`; docs/re/netscript.md, "The log's quest items"; #1257). An empty key stands
/// for the key 0.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct QuestItems(Vec<(u32, String)>);

impl QuestItems {
    /// The items and their keys in the order they joined the list.
    pub fn list(&self) -> &[(u32, String)] {
        &self.0
    }

    /// Adds `item` of the key `key` (`cInventoryEntry::addMainQuestItem`, `0x5D8280`): unless an
    /// entry has its type already, or any entry has the key 0: whether it did.
    pub fn add(&mut self, item: u32, key: &str) -> bool {
        if self
            .0
            .iter()
            .any(|(held, held_key)| *held == item || held_key.is_empty())
        {
            return false;
        }
        self.0.push((item, key.to_ascii_lowercase()));
        true
    }

    /// Whether the list holds the key `name`, case aside (`0x4987B0`'s `0x3A` on the list). The
    /// original's branch of an existing object whose type is in the list, or of any entry of the
    /// key 0 (`0x498860`, `0x4988B4`), is repaired away (docs/decisions/netscript.md, "Only a held
    /// item answers 0x3A", #3147).
    pub fn holds(&self, name: &str) -> bool {
        let name = name.to_ascii_lowercase();
        self.0.iter().any(|(_, key)| *key == name)
    }
}

/// A place's name on the world map (`SetMapIcon`'s entry of a text, `0x4A81F0`; docs/re/maps.md,
/// "The places, the people, the portals, the frontier and the pacified areas"): its text (a
/// `res:` name's key), its cell, and the curvature and the angle in degrees of the arc it is
/// written on, the entry's bytes `+0x10` and `+0x11`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapName {
    pub text: String,
    pub cell: (i32, i32),
    pub curvature: i8,
    pub angle: i8,
}

/// The places' names in the order the scripts set them (the script manager's vector `+0x430`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapNames(pub Vec<MapName>);

impl MapNames {
    /// `SetMapIcon` (97) with the text `text` and four numbers: the cell, and the curvature and
    /// the angle kept as their low bytes (`0x499F80`, no test of repeats). An entry of three
    /// numbers, a kind of the lens's places, has no text and is not one of them.
    pub fn add(&mut self, text: &str, [x, y, curvature, angle]: [i32; 4]) {
        let byte = |value: i32| i8::from_le_bytes([value.to_le_bytes()[0]]);
        self.0.push(MapName {
            text: text_key(text).to_owned(),
            cell: (x, y),
            curvature: byte(curvature),
            angle: byte(angle),
        });
    }
}

/// A place that the maps' lens draws (`SetMapIcon`'s entry of no text, `0x4A81F0`; docs/re/maps.md,
/// "The places, the people, the portals, the frontier and the pacified areas"): its cell and its
/// kind, the entry's byte `+0x10`, 1 to 4 drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapPlace {
    pub cell: (i32, i32),
    pub kind: u8,
}

/// The lens's places in the order the scripts set them (the script manager's vector `+0x430`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapPlaces(pub Vec<MapPlace>);

/// What a `SetMapIcon` (97, `0x4A81F0`) makes of its text `text` and its numbers `numbers`: none
/// without a cell of two numbers of 0 and above and a third; a place's name of a text and four
/// numbers, the curvature and the angle the third and the fourth; else, of three numbers, a lens's
/// place of the kind the third's low byte, whatever text it has (an entry of four numbers and no
/// text keeps a text that names nothing, and is neither).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MapIcon<'a> {
    Name(&'a str, [i32; 4]),
    Place(MapPlace),
}

pub fn map_icon<'a>(text: Option<&'a str>, numbers: &[i32]) -> Option<MapIcon<'a>> {
    let &[x, y, third, ref rest @ ..] = numbers else {
        return None;
    };
    if x < 0 || y < 0 {
        return None;
    }
    match (text, rest.first()) {
        (Some(text), Some(&fourth)) => Some(MapIcon::Name(text, [x, y, third, fourth])),
        (None, Some(_)) => None,
        (_, None) => Some(MapIcon::Place(MapPlace {
            cell: (x, y),
            kind: third.to_le_bytes()[0],
        })),
    }
}

#[cfg(test)]
mod tests;
