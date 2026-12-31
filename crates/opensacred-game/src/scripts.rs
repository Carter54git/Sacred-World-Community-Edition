//! The scripts run in Luau (#726, part of #720; ADR-13): the hero's tree's start script, then, all
//! at the load, its sectors' `Init` and `Enter` functions, each sector's `Init` before its `Enter`,
//! and its regions' `Init` functions, each before the first `Init` of a sector of its region (#585,
//! `0x492880`; docs/decisions/netscript.md, "Sectors' and regions' functions run at the load"), as
//! the converter translates them (`netscript/<tree>/`), run by `opensacred_scripts`, their records
//! handed back as the records they were (`opensacred_scripts::record`) to the readers of `npcs`,
//! which place what they make as before. The game keeps the scripts' state
//! (`opensacred_rules::quests::Scripts`): the variables that `SetVar`, `SetVarBit`, `UnsetVarBit`,
//! `IncVar` and `RndVar` set, which an `IF`'s tests read (`0x48`, `0x49`, `0x4A`, `0x6D`, `0x6E`;
//! docs/re/netscript.md, "Variables and groups"), and the quests' flags, whose transitions
//! `SetUpQuest` and `TriggerQuest` run their sections in their middle, as the client's do
//! (`0x48F7F0`, `0x48F030`). A condition of anything else fails, an action the readers do not take
//! passes.
//!
//! The scripts run on through the play (#1002): the load leaves their state ([`Started`]), which
//! splits into the `Send + Sync` resource [`ScriptState`] and the main-thread [`ScriptVm`]
//! (`mlua`'s Luau being `!Send`), with the places of `DefPos` and the base triggers of
//! `SetBaseTrigger` and `DelBaseTrigger`. As the hero's cell changes, the base trigger of its cell
//! and level runs its functions, `OMO<quest><name>`, each of a quest only while that quest is set
//! up (`0x5941A0`, `0x46BA90`), and their `Teleport`s of the hero put it where they name
//! (`0x491D40`); their `CreateNPC`s and `CreateObj`s go to `npcs` ([`WorldRecords`], #1014). As
//! the hero's sector changes, the regions' `Enter` and `Exit` run ([`ScriptState::walk`]). The
//! timers of `SetTimer` and `DelTimer` count the game's minutes (#933, docs/decisions/netscript.md,
//! "Scripts' timers in elapsed minutes"): at each minute of the clock but the one that ends a day
//! the timers due run their functions in turn, but those of a finished quest, as the client's
//! calendar runs them (`0x416F00`). `SetDrop` keeps the scripts' drops by the creature type and
//! the item (#930, docs/decisions/netscript.md, "Scripts' drops per creature and item"), which the
//! deaths' drops read directly from [`ScriptState::drops`]. `SetObjState` bars, unbars, opens and
//! closes the trigger of the object it names ([`ObjStates`], which `npcs` carries out), the state
//! kept by the trigger while the object is gone (#952, docs/decisions/netscript.md, "Object states
//! kept for a gone object's name"). `SetHP` sets a creature's health to a share of its most
//! ([`Healths`], #1001). `RegionChange` keeps its pairs of types by area, a record replacing its
//! area's list while a function runs and adding to it once a function it called has ended
//! (`0x4ABFE0`), which the later `CreateNPC`s of the area that carry `0x6B` of 0 take
//! (`npcs::AREA_TURN`, [`ScriptState::area_types`], #1063, #1102).
//!
//! What a run did beyond the state goes on to the modules that carry it out ([`Effects`]): a
//! dialogue's window ([`Window`], [`speak`], [`answer`]; #1028), the talks of `Popup` and
//! `NPC_TalkTo` and the texts and movies of `InfoPlayer` ([`Popups`], [`Infos`]), the music and
//! the lines by name ([`ScriptSound`], [`ScriptLine`]), the `Partikel`s ([`Partikel`]), the
//! hero's home ([`HeroHome`]), the side quests won, the autosaves and `GameActive`. A creature's
//! death runs its death's function and counts on `SetOnKill` (#656, #1021), an item picked up
//! counts on `SetOnCollect`, and an item taken or used runs its `Take:` or `Use:` function
//! (#1256, #1272). The anim and the cinema modes hold from one run to the next ([`Mode`], #1892),
//! and a `CallFunktion` that waits its turn in a creature's queue runs as `npcs` tells it due
//! ([`Due`], #1278). The quest book, the compass, the world map, pickup, drops, NPC placement and
//! the hidden stashes read the state directly through [`ScriptState`].
//!
//! A save keeps the scripts as they stand ([`Saved`], #1958; the original's `sdk_SAVELOAD_SERIAL`,
//! docs/re/saves.md): a load runs the saved game's start again, of its seed, for the tree and the
//! placements it made, and its state, its functions done and its `rand()` are the save's
//! ([`Started::resume`]).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use web_time::Instant;

use anyhow::{Context, Result};
use bevy::ecs::system::SystemParam;
use bevy::prelude::{
    Added, App, Changed, Commands, DetectChanges, DetectChangesMut, Entity, IntoScheduleConfigs,
    Local, Message, MessageReader, MessageWriter, Mut, NonSend, OnEnter, OnExit, Or, Plugin,
    PostUpdate, PreUpdate, Query, RemovedComponents, Res, ResMut, Resource, Transform, Update,
    Vec3, With, Without, World,
};
use opensacred_data::luau::{BYTECODE, CALLS, INDEX, Index, Lead, calls, differing_calls};
use opensacred_data::netscript::{self, Function, Record, Tree, Value};
use opensacred_rules::quests::{self, Counted, Transition};
use opensacred_rules::spawning::Rng;
use opensacred_scripts::{Handled, Host, Operand, Outcome, Runtime};

use crate::ai::Mind;
use crate::daynight::Clock;
use crate::fight::Health;
use crate::frame::{Playing, Step, Unpaused};
use crate::game::AppState;
use crate::hero::{Arrival, Body};
use crate::npcs::{Dies, OnDeath, ScriptName};
use crate::remarks::Remark;
use crate::terrain::Heights;
use crate::{files, iso, npcs, paths};

/// The minutes of a day of the game's clock.
const DAY: u16 = opensacred_rules::quests::eval::DAY_MINUTES;

/// The start script's function in a tree (`opensacred-convert`'s `luau::START`).
const START: &str = "StartCode";

/// The constant of the scripts' `rand()` in a new game, which `RndVar` draws from, the game's
/// seed mixed in (`seed::Game`).
const SEED: usize = 0x5C;

/// What the scripts ran as a new game loads ([`run`]): their records, which `npcs` places, and
/// the state they left, which the play takes on.
pub struct Ran {
    pub tree: Tree,
    pub started: Started,
}

/// The scripts as the load leaves them, which [`ScriptState`] and [`ScriptVm`] take on as the play
/// starts: the tree, its index, the scripts' state (including functions marked done), the scripts'
/// `rand()` and the creatures' types.
#[derive(Resource)]
pub struct Started {
    assets: PathBuf,
    tree: String,
    index: Index,
    state: quests::Scripts,
    rng: Rng,
    creatures: HashSet<u32>,
    /// The talks that the start script's `Popup`s begin and the texts its `InfoPlayer`s show,
    /// which the play takes on as it begins: the new game's first window (`Dialog:Pre_Tutorial`
    /// of every hero's start, #1343).
    begins: Vec<Begins>,
    infos: Vec<(i32, String)>,
    /// The modes that the scripts run in from the start, a loaded save's.
    mode: Mode,
    /// Whether the game is a loaded save's, whose first sight of the hero's sector runs no
    /// region's `Enter` ([`ScriptState::walk`]).
    resumed: bool,
    /// The functions that the load ran, by their names in the order they began, which the
    /// events tell ([`ScriptState::take_loaded`]).
    ran: Vec<String>,
}

impl Started {
    /// The places that the tree's load knows before any record runs ([`Index::places`]).
    pub fn loaded_places(&self) -> quests::Positions {
        let mut places = quests::Positions::default();
        places.underlay(loaded_places(&self.index));
        places
    }

    /// The tree's preloaded index (`Index`), holding dialogues and `TriggerPatch` cells from all
    /// `StartCode` + `FunkCode` records (`0x46F9B0`).
    pub fn index(&self) -> &Index {
        &self.index
    }

    /// The scripts as a loaded save left them, in place of the start's run (#1958): its state, its
    /// places over those that the tree's load knows, its functions done and its `rand()`, and none
    /// of the start's talks and texts, which the saved game showed as it began.
    pub fn resume(&mut self, saved: Saved) {
        self.state = saved.state;
        self.state.done.extend(saved.done);
        // The tree's load fills its places as a save loads too; those that the save's runs
        // defined lie over them (docs/decisions/netscript.md, "Places kept whole through a save").
        self.state.positions.underlay(loaded_places(&self.index));
        self.rng = saved.rng;
        self.mode = saved.mode;
        self.begins.clear();
        self.infos.clear();
        self.resumed = true;
    }
}

/// The scripts as a save keeps them (#1958): their state (including functions marked done), their
/// `rand()`, and their modes, which a run left on for the creatures' queues that the save keeps
/// (`npcs::SavedQueue`, #2890).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Saved {
    pub state: quests::Scripts,
    /// Legacy functions marked done from saves written before `done` moved into
    /// [`quests::Scripts`]; merged into `state.done` on [`Started::resume`] and written empty by
    /// [`ScriptState::saved`].
    #[serde(default)]
    pub done: Vec<opensacred_scripts::Done>,
    pub rng: Rng,
    pub mode: Mode,
}

/// A `SetObjState` (2, `0x48AE90`) of the object named `name` (its ASCII lower-cased, as `npcs`
/// keeps the objects' names): its trigger's bar (`0x8000`; `0x06` sets it, `0x07` clears it) and
/// open bit (bit 0; `0x0F` sets it, `0x10` clears it), each where the record gives it; and
/// whether it carries the tag `0x3C`, the signal of an FX object of the name (`0x48B8C4`: the
/// event of the object's own kind with its `+0x3C` 1, by which the forge's elements fade,
/// `forge_elements`). A `SetTriggerState` (49, `0x4968A0`) names a trigger itself (`trigger`)
/// and gives it a whole state, its bar and its open bit both ([`trigger_state`], #2450).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjState {
    pub name: String,
    pub barred: Option<bool>,
    pub open: Option<bool>,
    pub signal: bool,
    pub trigger: bool,
}

/// The `SetObjState`s that the scripts ran, in order, which `npcs` carries out on the objects'
/// triggers.
#[derive(Resource, Default)]
pub struct ObjStates(pub Vec<ObjState>);

/// The buildings' states that the scripts' `SetTriggerState`s of a cell gave, in order: the
/// global cell and the state's word, which `buildings` gives the building there (`0x4968A0`, the
/// trigger of the building at the cell's `+0x27`, #2888).
#[derive(Resource, Default)]
pub struct BuildingStates(pub Vec<((i32, i32), u16)>);

/// A `SetHP` (52, `0x48E280`): the creature named `name` (its ASCII lower-cased), the hero for
/// none or `hero`, takes `share` per cent (0 to 100) of its most health, truncated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetHealth {
    pub name: Option<String>,
    pub share: u32,
}

/// The `SetHP`s that the scripts ran, in order, which `npcs` carries out on the creatures.
#[derive(Resource, Default)]
pub struct Healths(pub Vec<SetHealth>);

/// What the scripts' `InfoPlayer`s show the player (132, `0x4AE350`; #1033), by their mode and
/// their text's name (none for a mode without one), in order: the texts, which `talk` shows, and
/// the movies, which `movies` plays, with `GameEnd`'s ([`GAME_END`]).
#[derive(Resource, Default)]
pub struct Infos(pub Vec<(i32, String)>);

/// The mode under which a script's `GameEnd` (120) joins the `InfoPlayer`s' [`Infos`]: it shows the
/// player the extro (`0x475C3A`) and does nothing else, as an `InfoPlayer` of the mode 23 shows the
/// intro; no `InfoPlayer` has a mode below 0.
pub const GAME_END: i32 = -120;

/// The talks that the scripts begin, in order, which `talk` runs.
#[derive(Resource, Default)]
pub struct Popups(pub Vec<Begins>);

/// A script's `Partikel` (99, `0x4A8BB0`; #1828): the generic system 856 started by its FX
/// event `0x50` at the creature of its first `0x01` (`hero` the hero), else at its cell on its
/// floor (`n4`, `0x4A8CEE`–`0x4A8D5E`, `0x4A9351`), the first two of its `0x0B` where both are
/// above 0, in its colour (`0xAARRGGBB`, the alpha forced opaque) and of its variant, which
/// `script_particles` makes.
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct Partikel {
    pub at: Option<String>,
    pub cell: Option<(i32, i32)>,
    /// Floor/layer index (`0` ground, `> 0` building floor) on the world-point path (`n4`,
    /// `0x4A8CEE`–`0x4A8D5E`, `0x4A9351`; `CreateNPC`/`CreateObj` tag `0x79` spot floor).
    pub floor: u8,
    pub colour: u32,
    pub variant: u8,
    /// The statues' power-up of the record's two numbers and no name: the hero's effect 33 of
    /// the whole value of the first for the seconds of the second (#1846).
    pub power_up: Option<(i32, i32)>,
}

impl Partikel {
    /// The generic system that a `CreateNPC`'s or a `CreateObj`'s `0x79` starts, its colour and
    /// its variant, at the place that its `0x04` makes the creature or the object at: a creature's
    /// (`CPOS:`, the hero's for `CPOS:HERO`), a `DefPos`'s or a cell with its floor (`0x48371D`,
    /// `0x4878CA`; #1838); none without one or of the variant 0, nor for a `CreateObj` without a
    /// random item's `0x54`, which the original tests before the system (`0x4878CA`, `0x486FA1`;
    /// #1888).
    fn made(object: bool, tags: &Tags, positions: &quests::Positions) -> Option<Self> {
        let &[colour, variant, ..] = tags.numbers("_79").as_slice() else {
            return None;
        };
        if object && !tags.numbers("_54").first().is_some_and(|&n| n >= 0) {
            return None;
        }
        let variant = u8::try_from(variant).ok().filter(|&variant| variant > 0)?;
        let colour = u32::from_ne_bytes(colour.to_ne_bytes()) | 0xFF00_0000;
        let creature = tags.texts("_04").first().and_then(|place| {
            let place = place.to_ascii_lowercase();
            place.strip_prefix("cpos:").map(str::to_owned)
        });
        let (at, cell, floor) = match creature {
            Some(creature) => (Some(creature), None, 0),
            None => {
                let (x, y, layer) = tags.spot("_04", positions, None)?;
                (None, Some((x, y)), layer.to_le_bytes()[0])
            }
        };
        Some(Self {
            at,
            cell,
            floor,
            colour,
            variant,
            power_up: None,
        })
    }

    /// The `Partikel` of the names `names` and the numbers `numbers` (`0x4A8BB0`): the numbers
    /// the cell, the colour, the variant and the floor (`n4`, `0x4A8CEE`–`0x4A8D5E`, `0x4A9351`),
    /// −1, −1, −1, 0 and 0 where they are missing. Of fewer than three numbers only two and no
    /// name do anything, the statues' power-up (`statue_ok`, `0x4A9502`): the gold sparks of the
    /// variant 2 on the hero with its effect 33 (#1846); a second name's label and its removal do
    /// nothing (docs/decisions/netscript.md, "Partikel non-creature label and removal omitted").
    pub fn of(names: &[&str], numbers: &[i32]) -> Option<Self> {
        if let &[whole, seconds] = numbers
            && names.iter().all(|name| name.is_empty())
        {
            return Some(Self {
                at: Some("hero".to_owned()),
                cell: None,
                floor: 0,
                colour: opensacred_rules::particles::STATUE_COLOUR,
                variant: opensacred_rules::particles::STATUE_SPARKS,
                power_up: Some((whole, seconds)),
            });
        }
        if numbers.len() < 3 {
            return None;
        }
        let number = |k: usize, default: i32| numbers.get(k).copied().unwrap_or(default);
        let (x, y) = (number(0, -1), number(1, -1));
        Some(Self {
            at: names
                .first()
                .filter(|name| !name.is_empty())
                .map(|name| name.to_ascii_lowercase()),
            cell: (x > 0 && y > 0).then_some((x, y)),
            floor: number(4, 0).to_le_bytes()[0],
            colour: u32::from_ne_bytes(number(2, -1).to_ne_bytes()) | 0xFF00_0000,
            variant: number(3, 0).to_le_bytes()[0],
            power_up: None,
        })
    }
}

/// A sound that a `PlaySound` plays at once as the line by name (104, `0x4A9730` calling
/// `0x693FE0`; #1826), by the name its record gives, outside a dialogue's window, whose own
/// sounds play as it opens: the scripts' announcements (`Audio`, the `*_audiomeldungen`), a
/// button's function's, which `talk` plays.
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct ScriptLine(pub String);

/// What the scripts' records play on the music's streams, in order, which `music` carries out
/// (#1243, docs/re/sound.md, "Scripts and notices").
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub enum ScriptSound {
    /// `PlayMusic` (127, `0x4ADAA0`): a music by its name, crossfaded onto the peace stream.
    Music(String),
    /// `PlayJingle` (128, `0x4ADD60`): a music by its name, once on the once-stream.
    Jingle(String),
    /// `SetScriptSoundControle` (129, `0x6791C0`): the scripts take the stream, or give it back.
    Control(bool),
    /// The fanfare of an `ExitQuest` of a quest numbered 100 or more, a side quest (`0x46CBE0`,
    /// the sound manager's event (9, `0x42`) with the value 0).
    Fanfare,
}

/// The quests from which an `ExitQuest` sounds its fanfare: those numbered 100 or more, the main
/// quests' below (`0x46CC43`).
const FANFARES_FROM: u32 = 100;

/// A talk that a script begins: the hero's own, of a dialogue that a `Popup` gives it (95,
/// `0x4A7760`; #1033), or the hero's with the creature of a script's name, which an
/// `NPC_TalkTo` gives a dialogue (71, `0x49DCF0`; #1037).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Begins {
    Own(String),
    With { creature: String, dialogue: String },
}

/// The hero's home, where it rises after its death (`+0x2BD` to `+0x2C5`, #974): the cell and the
/// floor that the play's `SetNPCState`s of the tag `0x4D` naming the hero and its `StartPosition`s
/// give, none before, the game's start then.
#[derive(Resource, Default)]
pub struct HeroHome(pub Option<Teleport>);

/// The records of the world that the scripts ran during the play, in order, which `npcs` places
/// (`CreateNPC`, `CreateObj` and the `DefPos`s and `SetNPCState`s with them, #1014); the
/// rewards' go to `rewards::Owed` instead ([`hand_records`]).
#[derive(Resource, Default)]
pub struct WorldRecords(pub Vec<Record>);

/// The scripts' modes, the bits of the script manager's mode word (`0xAB73DC`): the anim mode's,
/// under which the records that name a creature wait their turns in its queue, and the cinema's,
/// under which the world takes none of the player's clicks and the hero is stopped (`0x6172ED`,
/// `0x539613`). `SetAnimMode` turns the first on, `SetCinemaMode` both, and `SetPlayMode` of no
/// creature both off (`0x4A4040`), whichever run of the scripts comes to them: a mode that a
/// function leaves on holds through the runs after it (#1892).
#[derive(
    Resource, Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Mode {
    pub anim: bool,
    pub cinema: bool,
}

impl Mode {
    /// The mode after the record `name` of the operands `tags`.
    fn after(self, name: &str, tags: &Tags) -> Self {
        match name {
            "set_anim_mode" => Self { anim: true, ..self },
            "set_cinema_mode" => Self {
                anim: true,
                cinema: true,
            },
            _ if self.plays(name, tags) => Self::default(),
            _ => self,
        }
    }

    /// Whether the record `name` is a `SetPlayMode` that ends both modes at once and posts the
    /// interface its flag 0 (`0x4A4040`; docs/decisions/netscript.md, "SetPlayMode ends modes
    /// immediately regardless of creature name").
    fn plays(self, name: &str, _tags: &Tags) -> bool {
        name == "set_play_mode"
    }
}

/// A `SetAnimMode` or `SetCinemaMode` (true) or a `SetPlayMode` that ends the modes (false), as
/// the scripts run them, in order: the engine's event `0x13` of the subtype 3 that they post to
/// the interface, which follows them whatever the modes were (`0x47738B`, `0x47740E`, `0x757840`'s
/// case 5, `cinema`, #2393).
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CinemaFlag(pub bool);

/// The systems of the hero's step onto a trigger's cell and its walk across the regions, which
/// may put it elsewhere ([`step_on`], [`walk`]).
#[derive(bevy::ecs::schedule::SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Steps;

/// Whether the scripts' cinema lets the player's clicks reach the world (`0x6172ED`): the
/// condition of `frame::OnWorld`.
pub fn no_cinema(mode: Res<Mode>) -> bool {
    !mode.cinema
}

/// The scripts' modes as their last run left them, for the systems that follow them, none out of
/// a game, and the flags their runs posted to the interface.
fn hold_mode(
    state: Option<ResMut<ScriptState>>,
    mut mode: ResMut<Mode>,
    mut flags: MessageWriter<CinemaFlag>,
) {
    let Some(mut state) = state else {
        mode.set_if_neq(Mode::default());
        return;
    };
    mode.set_if_neq(state.mode());
    flags.write_batch(state.flags.drain(..).map(CinemaFlag));
}

/// What a dialogue's function gives its window (#1028, docs/re/netscript.md, "Dialogues"): its
/// texts' keys in order, its buttons' labels and functions, the sounds it plays, and whether it
/// takes its speaker's dialogue away (`DelDlg`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Window {
    pub texts: Vec<String>,
    pub buttons: Vec<(String, String)>,
    pub sounds: Vec<String>,
    pub untalks: bool,
}

/// How many buttons a dialogue keeps (`+0x9A00`); the window shows the first [`SHOWN`].
const BUTTONS: usize = 5;
pub const SHOWN: usize = 4;

/// The record kind of `SetIcon` (86, `0x4A1A50`).
const SET_ICON: u16 = 86;
/// The record kind of `Morph` (79, `0x4A15A0`).
const MORPH: u16 = 79;

/// Rewrites `Morph` (`0x4A15A0`) `0x01` operands naming `DLGNPC` (case aside) to the current
/// dialogue speaker's script name (`+0x75C0`, `0x465590`, `0x499DA0`), or empties them when no
/// speaker is active.
fn resolve_dlgnpc(dlgnpc: Option<&str>, records: &mut [Record]) {
    for record in records.iter_mut().filter(|r| r.kind == MORPH) {
        let netscript::Body::Operands(ops) = &mut record.body else {
            continue;
        };
        for op in ops {
            if op.tag == 0x01
                && let Value::Str(name) = &mut op.value
                && name.eq_ignore_ascii_case("dlgnpc")
            {
                *name = dlgnpc.unwrap_or_default().to_owned();
            }
        }
    }
}

/// What a run of the scripts did to the world beyond their state: the hero's teleports and the
/// objects' states, in order.
#[derive(Debug, Default, PartialEq)]
pub struct Effects {
    pub teleports: Vec<Teleport>,
    pub states: Vec<ObjState>,
    pub buildings: Vec<((i32, i32), u16)>,
    pub healths: Vec<SetHealth>,
    pub records: Vec<Record>,
    /// The hero's home, as the last record that sets it gives it.
    pub home: Option<Teleport>,
    /// What a dialogue's records gave its window.
    pub window: Window,
    /// The texts its `InfoPlayer`s show and the talks its `Popup`s and `NPC_TalkTo`s begin.
    pub infos: Vec<(i32, String)>,
    pub popups: Vec<Begins>,
    /// What it plays on the music's streams.
    pub sounds: Vec<ScriptSound>,
    /// The hero's remarks it gives cause to.
    pub remarks: Vec<Remark>,
    /// The items it gave the hero straight among the main quest's items (#1256).
    pub given: Vec<u32>,
    /// The random items that its `CreateObj`s of `0x54` and no type make for the hero (#1518).
    pub random_items: u32,
    /// The generic systems that its `Partikel`s start (#1828).
    pub particles: Vec<Partikel>,
    /// The butterflies' effects that its `SetNPCState`s of `0x8C` give the hero (#3023).
    pub knock_outs: Vec<crate::knockouts::KnockOut>,
    /// The bleedings that its `SetNPCState`s of `0x84` give the hero or end (#3444).
    pub bleedings: Vec<crate::effects::ScriptBleeding>,
    /// The groups that its `GroupIsDead`s asked of and whether each was dead (`0x48C860`), by
    /// which the compass's blinking pin goes (`compass::GroupAsked`, #3104).
    pub groups: Vec<crate::compass::GroupAsked>,
    /// The side quests that its `ExitQuest`s won, each of which may give the hero a rune of its
    /// class (`0x46D362`, `rewards`; #1386).
    pub won: Vec<u32>,
    /// The numbers of its `AutoSave`s, each a save's name among the game's texts (`saves`,
    /// #1989).
    pub autosaves: Vec<u32>,
    /// Whether its last `GameActive` lets the game's time run, none without one (131,
    /// `0x475D50`; `pause::Halt`, #2425).
    pub active: Option<bool>,
    /// Quick-travel portal unlocks and menu openings emitted by `Teleporter` (130, `0x4AE040`).
    pub portals: Vec<crate::portals::Triggered>,
}

impl Effects {
    fn extend(&mut self, other: Effects) {
        self.teleports.extend(other.teleports);
        self.states.extend(other.states);
        self.buildings.extend(other.buildings);
        self.healths.extend(other.healths);
        self.records.extend(other.records);
        self.home = other.home.or(self.home);
        self.window.texts.extend(other.window.texts);
        self.window.buttons.extend(other.window.buttons);
        self.window.sounds.extend(other.window.sounds);
        self.window.untalks |= other.window.untalks;
        self.infos.extend(other.infos);
        self.popups.extend(other.popups);
        self.sounds.extend(other.sounds);
        self.remarks.extend(other.remarks);
        self.given.extend(other.given);
        self.random_items += other.random_items;
        self.particles.extend(other.particles);
        self.knock_outs.extend(other.knock_outs);
        self.bleedings.extend(other.bleedings);
        self.groups.extend(other.groups);
        self.won.extend(other.won);
        self.autosaves.extend(other.autosaves);
        self.active = other.active.or(self.active);
        self.portals.extend(other.portals);
    }
}

/// What the scripts ran: the tree's start script's records, with those of the quests' sections
/// that its transitions ran in their middle, and each sector function's records and each region
/// function's (`Region<n>Init`) before the first sector of its region, as a tree, and the state
/// they left; `area` the area of a sector of the world (`world.ron`), which makes its region, and
/// `creatures` the types of the creatures, the `items.pak` slots of the categories 2, 3 and 32
/// (`0x426610`), by which `SetDrop` tells its creature from its item; `seed` the game's, which
/// their `rand()` starts from. `quest_bits`, where given (an imported hero, `0x60DB60` →
/// `0x6058A0` before `0x46F9B0`; docs/re/underworld.md, "The engine's start"), seeds the hero's
/// quest bits before `StartCode` runs.
pub fn run(
    assets: &Path,
    (tree, difficulty): (&str, u8),
    area: impl Fn((u32, u32)) -> Option<u8>,
    creatures: HashSet<u32>,
    seed: crate::seed::Game,
    quest_bits: Option<quests::QuestBits>,
) -> Result<Ran> {
    let started = Instant::now();
    let dir = assets.join("netscript").join(tree);
    let index_path = dir.join(INDEX);
    let index: Index = ron::from_str(
        &files::read_to_string(&index_path)
            .with_context(|| format!("reading {}", index_path.display()))?,
    )
    .with_context(|| format!("reading {}", index_path.display()))?;
    // Every sector's `Init`, then its `Enter`, in the order of a sector that first comes near
    // (docs/re/spawning.md, "The sectors' functions"), all at the load
    // (docs/decisions/netscript.md, "Sectors' and regions' functions run at the load").
    let mut sectors: Vec<((u32, u32), bool, String)> = index
        .functions
        .keys()
        .filter_map(|name| {
            let sector = npcs::sector_function(name)?;
            Some((sector, name.ends_with("Enter"), name.clone()))
        })
        .collect();
    sectors.sort();
    let runtime = runtime(assets, tree, index)?;
    let mut state = new_state(difficulty, runtime.index());
    if let Some(bits) = quest_bits {
        state.quest_bits = bits;
    }
    let mut rng = seed.dice(SEED);
    let (start, begins, infos, mut ran) = {
        let mut recorder = Recorder::new((tree, &creatures), runtime.index(), &mut state, &mut rng);
        if let Err(e) = runtime.call_entry(START, 0, &mut recorder) {
            bevy::log::warn!("scripts: {e}");
        }
        (
            recorder.records,
            recorder.popups,
            recorder.infos,
            recorder.ran,
        )
    };
    let mut functions = Vec::new();
    let mut regions = 0;
    for (sector, enter, name) in sectors {
        let region = quests::region(area(sector).unwrap_or(0));
        let init = format!("Region{region}Init");
        let entries = runtime.entries(&init);
        if !enter && entries > 0 && state.regions.init(region) {
            bevy::log::debug!("scripts: initRegion({region}) before {name}");
            let mut made = Vec::new();
            for entry in region_entries(entries) {
                made.extend(records(
                    &runtime,
                    (tree, &creatures),
                    (&init, entry),
                    &mut state,
                    &mut rng,
                    &mut ran,
                ));
            }
            functions.push(Function {
                name: init,
                records: made,
                quest: -1,
                region: 0,
            });
            regions += 1;
        }
        functions.push(Function {
            records: records(
                &runtime,
                (tree, &creatures),
                (&name, 0),
                &mut state,
                &mut rng,
                &mut ran,
            ),
            name,
            quest: -1,
            region: 0,
        });
    }
    bevy::log::info!(
        "scripts: {tree}'s start, {regions} region and {} sector functions ran in {:.2} s, {} \
         files loaded; the records without a meaning yet: {}",
        functions.len() - regions,
        started.elapsed().as_secs_f64(),
        runtime.files(),
        runtime.unknown().join(" "),
    );
    Ok(Ran {
        tree: Tree {
            start,
            quest: Vec::new(),
            functions,
            quests: Vec::new(),
            regions: Vec::new(),
        },
        started: Started {
            assets: assets.to_owned(),
            tree: tree.to_owned(),
            index: runtime.index().clone(),
            state,
            rng,
            creatures,
            begins,
            infos,
            mode: Mode::default(),
            resumed: false,
            ran,
        },
    })
}

/// The scripts of a bare game, the stand's (`stage`): the tree `tree` over an empty index, so
/// that no start, sector, region, quest or timer's function runs and no file of the tree is read,
/// with a new game's state on the difficulty `difficulty`; the assets `assets`, the creatures'
/// types `creatures` and the game's seed `seed` as [`run`] takes them.
pub fn bare(
    assets: &Path,
    (tree, difficulty): (&str, u8),
    creatures: HashSet<u32>,
    seed: crate::seed::Game,
) -> Ran {
    let index = Index::default();
    Ran {
        tree: Tree {
            start: Vec::new(),
            quest: Vec::new(),
            functions: Vec::new(),
            quests: Vec::new(),
            regions: Vec::new(),
        },
        started: Started {
            assets: assets.to_owned(),
            tree: tree.to_owned(),
            state: new_state(difficulty, &index),
            index,
            rng: seed.dice(SEED),
            creatures,
            begins: Vec::new(),
            infos: Vec::new(),
            mode: Mode::default(),
            resumed: false,
            ran: Vec::new(),
        },
    }
}

/// The scripts' state of a new game on the difficulty `difficulty` as its start begins, the
/// places that the tree of `index` defines known ([`loaded_places`]).
fn new_state(difficulty: u8, index: &Index) -> quests::Scripts {
    let mut state = quests::Scripts {
        difficulty,
        ..quests::Scripts::default()
    };
    state.positions.underlay(loaded_places(index));
    state
}

/// The places that the tree of `index` defines, as its load keeps them before any record runs
/// (`Index::places`; docs/re/netscript.md, "The tree's load and its tables").
fn loaded_places(index: &Index) -> impl Iterator<Item = (&str, &[i32])> {
    index
        .places
        .iter()
        .map(|(name, numbers)| (name.as_str(), numbers.as_slice()))
}

/// Whether the scripts in `assets` were translated with this game's calls (#1399): the converter
/// lists the calls it translated with beside the trees, and a game of another commit would run
/// them only in part, its host knowing other calls than theirs (#1393's English names).
fn check_calls(assets: &Path) -> Result<()> {
    const AGAIN: &str = "make the assets again (opensacred-convert netscript, then build), or \
                         run the game of the commit that made them";
    let path = assets.join("netscript").join(CALLS);
    let text = files::read_to_string(&path).with_context(|| {
        format!(
            "reading {}: the scripts were translated before their calls were listed (#1399); \
             {AGAIN}",
            path.display()
        )
    })?;
    let theirs: BTreeMap<u16, String> =
        ron::from_str(&text).with_context(|| format!("reading {}", path.display()))?;
    let ours = calls();
    let differing = differing_calls(&ours, &theirs);
    if differing.is_empty() {
        return Ok(());
    }
    let listed: Vec<String> = differing
        .iter()
        .take(8)
        .map(|&(kind, here, there)| {
            format!(
                "type {kind}: {} here, {} there",
                here.unwrap_or("none"),
                there.unwrap_or("none")
            )
        })
        .collect();
    anyhow::bail!(
        "the scripts in {} were translated with other calls than this game's, {} of them ({}); \
         {AGAIN}",
        path.parent().unwrap_or(&path).display(),
        differing.len(),
        listed.join("; ")
    )
}

/// The runtime of the tree `tree` of the index `index`, which loads its files' bytecode from
/// `assets` (`netscript/<tree>/`, or another tree's directory for a file that the index names as
/// shared with it, #2648), once the scripts' calls are this game's ([`check_calls`]).
fn runtime(assets: &Path, tree: &str, index: Index) -> Result<Runtime> {
    check_calls(assets)?;
    let dir = assets.join("netscript");
    let (own, shared) = (tree.to_owned(), index.shared.clone());
    Runtime::new(tree, index, move |file| {
        let stem = file.strip_suffix(".luau").unwrap_or(file);
        let holder = shared.get(file).unwrap_or(&own);
        files::read(dir.join(holder).join(format!("{stem}.{BYTECODE}"))).ok()
    })
    .with_context(|| format!("starting the scripts of {tree}"))
}

/// The index's function names by their ASCII lower-cased form, keeping the first in index order
/// where two differ only by case (`0x859690`).
fn names_of(index: &Index) -> HashMap<String, String> {
    let mut names = HashMap::new();
    for name in index.functions.keys() {
        names
            .entry(name.to_ascii_lowercase())
            .or_insert_with(|| name.clone());
    }
    names
}

/// The main-thread Luau virtual machine for the active script tree (`mlua`'s [`Runtime`] is
/// `!Send`). Systems that only inspect or update [`ScriptState`] do not borrow this resource and
/// schedule off the main thread.
pub struct ScriptVm {
    runtime: Runtime,
}

impl ScriptVm {
    /// Wraps `runtime` as the active main-thread script VM.
    pub(crate) fn new(runtime: Runtime) -> Self {
        Self { runtime }
    }
}

/// The scripts' `Send + Sync` gameplay state through the play: the tree's name and index, the
/// persistent [`quests::Scripts`] state (including functions marked done), their `rand()`, the
/// base triggers' functions by trigger name, and the live world facts cached for `IF` tests and
/// markers. Paired with [`ScriptVm`] only when executing Luau.
#[derive(Resource)]
pub struct ScriptState {
    tree: String,
    index: Arc<Index>,
    /// The index's function names by ASCII lower-cased key (`0x859690`).
    names: HashMap<String, String>,
    state: quests::Scripts,
    rng: Rng,
    /// Each base trigger's functions, by the trigger's name lower-cased: the functions
    /// `OMO<quest><name>` of the tree, which the client's cache of the triggers' functions names
    /// (the start script's records of type 39, `0x4918B0`; in every tree each of their names has
    /// the one function of that name, two in one where it is written twice).
    triggered: HashMap<String, Vec<String>>,
    at: Option<paths::Cell>,
    /// The hero's sector as last seen, whose change walks the regions ([`Self::walk`]).
    sector: Option<(u32, u32)>,
    /// Whether the game is a loaded save's ([`Started`]).
    resumed: bool,
    /// The minute of the clock's day last seen.
    minute: Option<u16>,
    creatures: HashSet<u32>,
    /// The scripts' groups that hold a living creature, wherever it stands, by which
    /// `GroupIsDead` answers (`0x48C860`, [`living_groups`]), taken before each run.
    living: HashSet<u32>,
    /// The scripts' names of the creatures that follow the hero and of its own horse, by which
    /// `0x40` answers ([`party`]), taken at each frame.
    party: HashSet<String>,
    /// The script names of the items that the hero carries, by which `0x3A` answers besides the
    /// list of the main quest's items ([`carried`], #3147), taken at each frame.
    carried: HashSet<String>,
    /// Lower-cased script names of objects whose `IF` `0x81` (`IsLocked`) test holds
    /// (`npcs::Npcs::locked_objects`, [`locked_objects`]), updated when `npcs` or live objects
    /// change.
    locked_objects: HashSet<String>,
    /// Gold carried by the local hero for `IF` tag `0x93` ([`WorldFacts::gold`]), synced from
    /// `pickup::Pack` by [`carried`] and refreshed on demand by [`speak`], [`answer`] and
    /// [`carry_out_json`].
    gold: u32,
    /// The world cells and floors of `"hero"`, named creatures (`ScriptName`), and named
    /// non-creature objects (`ObjectName`) for `CPOS:<name>` operands (`0x474222`, `0x474295`),
    /// taken on demand before each script run.
    spots: HashMap<String, (i32, i32, i32)>,
    /// Remaining `SetOnCollect` counts after `pickup::Taking` claims items in the current frame,
    /// before `scripts::collect` decrements `state.collecting`; `None` means in sync with
    /// `state.collecting` and `state.drops`.
    pending_collect: Option<Vec<(Vec<u32>, u32)>>,
    /// Whether a talk's dialogue function runs ([`Self::talk_as`]).
    talking: bool,
    /// The script name (lower-cased) of the creature whose talk opened last (`+0x75C0`,
    /// `0x465590`, `0x499DA0`), kept across its dialogue and button functions so `Morph`
    /// (`0x4A15A0`) resolves `DLGNPC`.
    dlgnpc: Option<String>,
    /// The scripts' modes as the last run left them, which the next begins in ([`Mode`], #1892).
    mode: Mode,
    /// The flags its runs posted to the interface, not yet handed on ([`CinemaFlag`]).
    flags: Vec<bool>,
    /// The ways across the dungeons' mouths that the markers keep by their sectors for the run
    /// ([`Self::toward`], #3419), synchronized across parallel read systems.
    ways: Mutex<opensacred_rules::mouths::Ways>,
    /// The functions that the load ran, until the events take them ([`Self::take_loaded`]).
    loaded: Vec<String>,
    /// The functions that began since the events last took them, by their names in the order they
    /// began ([`Self::take_ran`]).
    ran: Vec<String>,
}

const _: fn() = || {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<ScriptState>();
};

/// A `Teleport` of the hero (`0x491D40`): the global cell and the layer it is put on, and the
/// heading in degrees it is turned to (`03`), if the record gives one (#1372).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Teleport {
    pub cell: (i32, i32),
    pub layer: u8,
    #[serde(default)]
    pub heading: Option<u16>,
}

impl ScriptState {
    /// Minimal [`ScriptState`] with pre-populated quests and optional dungeon-mouth trigger leads
    /// `(trigger, cell, function, destination)`, for unit tests.
    #[cfg(test)]
    pub(crate) fn for_test_quests_with_leads(
        quests: quests::Quests,
        leads: &[(&str, paths::Cell, &str, paths::Cell)],
    ) -> Self {
        let mut index = Index::default();
        let mut triggered: HashMap<String, Vec<String>> = HashMap::new();
        let mut triggers = quests::Triggers::default();
        for &(trigger, at, function, to) in leads {
            triggers.set(trigger, (at.0, at.1, 0), None);
            triggered
                .entry(trigger.to_lowercase())
                .or_default()
                .push(function.to_owned());
            index
                .leads
                .insert(function.to_owned(), Lead::Cell(to.0, to.1, 0));
        }
        let state = quests::Scripts {
            quests,
            triggers,
            ..quests::Scripts::default()
        };
        let names = names_of(&index);
        Self {
            tree: "test".to_owned(),
            index: Arc::new(index),
            names,
            state,
            rng: Rng::of(0, 0, 0),
            triggered,
            at: None,
            sector: None,
            resumed: false,
            minute: None,
            creatures: HashSet::new(),
            living: HashSet::new(),
            party: HashSet::new(),
            carried: HashSet::new(),
            locked_objects: HashSet::new(),
            gold: 0,
            spots: HashMap::new(),
            pending_collect: None,
            talking: false,
            dlgnpc: None,
            mode: Mode::default(),
            flags: Vec::new(),
            ways: Mutex::default(),
            loaded: Vec::new(),
            ran: Vec::new(),
        }
    }

    /// Minimal [`ScriptState`] with pre-populated quests, for unit tests.
    #[cfg(test)]
    pub(crate) fn for_test_quests(quests: quests::Quests) -> Self {
        Self::for_test_quests_with_leads(quests, &[])
    }

    /// Minimal [`ScriptState`] with pre-populated `SetOnCollect` `(item, count)` entries, for
    /// unit tests.
    #[cfg(test)]
    pub(crate) fn for_test_collect(wanted: &[(u32, u32)]) -> Self {
        let mut state = Self::for_test_quests(quests::Quests::default());
        for &(item, count) in wanted {
            state.state.collecting.set(item, count, Some("on_collect"));
        }
        state
    }

    /// The scripts' state taking on what `started` left.
    fn new(started: Started) -> Self {
        let mut triggered: HashMap<String, Vec<String>> = HashMap::new();
        // `0xAB44AC` keeps `StartCode` type-39 order (`0x4918B0`, `0x4C5DB0`); indices built
        // before `Index::triggers` fall back to `OMO*` function names.
        if !started.index.triggers.is_empty() {
            for (trigger, function) in &started.index.triggers {
                triggered
                    .entry(trigger.to_lowercase())
                    .or_default()
                    .push(function.clone());
            }
        } else {
            for name in started.index.functions.keys() {
                if let Some((_, trigger)) = quests::trigger_function(name) {
                    triggered
                        .entry(trigger.to_lowercase())
                        .or_default()
                        .push(name.clone());
                }
            }
        }
        let names = names_of(&started.index);
        Self {
            tree: started.tree,
            index: Arc::new(started.index),
            names,
            state: started.state,
            rng: started.rng,
            triggered,
            at: None,
            sector: None,
            resumed: started.resumed,
            minute: None,
            creatures: started.creatures,
            living: HashSet::new(),
            party: HashSet::new(),
            carried: HashSet::new(),
            locked_objects: HashSet::new(),
            gold: 0,
            spots: HashMap::new(),
            pending_collect: None,
            talking: false,
            dlgnpc: None,
            mode: started.mode,
            flags: Vec::new(),
            ways: Mutex::default(),
            loaded: started.ran,
            ran: Vec::new(),
        }
    }

    /// The canonical name in the tree's index of the function matching `function`, case aside
    /// (`0x859690`), none where the tree lacks it.
    fn canonical(&self, function: &str) -> Option<&str> {
        let functions = &self.index.functions;
        functions
            .get_key_value(function)
            .or_else(|| {
                let name = self.names.get(&function.to_ascii_lowercase())?;
                functions.get_key_value(name)
            })
            .map(|(name, _)| name.as_str())
    }

    /// How many functions of the name `function` the tree holds, case aside, 0 for none.
    fn entries(&self, function: &str) -> usize {
        self.canonical(function)
            .and_then(|name| self.index.functions.get(name))
            .map_or(0, Vec::len)
    }

    /// The scripts' drops (`SetDrop`, #930), read directly by `drops`.
    pub fn drops(&self) -> &quests::Drops {
        &self.state.drops
    }

    /// The scripts' `ReplaceSpawn`s (#55), read directly by `npcs::place`.
    pub fn replacements(&self) -> &quests::Replacements {
        &self.state.replacements
    }

    /// The scripts' `RegionChange` lists (#1063), read directly by `npcs::place`.
    pub fn area_types(&self) -> &quests::AreaTypes {
        &self.state.area_types
    }

    /// Whether an active `SetOnCollect` entry wants `item`, accounting for items already claimed
    /// earlier in the current frame (`0x4AAAE0`, `0x558175`).
    pub fn wants_collect(&self, item: u32) -> bool {
        if let Some(pending) = &self.pending_collect {
            return pending
                .iter()
                .any(|(items, left)| *left > 0 && items.contains(&item));
        }
        self.state.collecting.entries().any(|(kind, left)| {
            left > 0
                && if self.creatures.contains(&kind) {
                    self.state.drops.of(kind).any(|(drop, _)| drop == item)
                } else {
                    kind == item
                }
        })
    }

    /// Claims one unit of `item` for `SetOnCollect` during `pickup::Taking::take` before
    /// `scripts::collect` runs `TakenForCollect` messages: whether an active entry claimed it.
    pub fn claim_collect(&mut self, item: u32) -> bool {
        if !self.wants_collect(item) {
            return false;
        }
        if self.pending_collect.is_none() {
            self.pending_collect = Some(self.wanted_collect());
        }
        let Some(pending) = self.pending_collect.as_mut() else {
            return false;
        };
        let Some(at) = pending
            .iter()
            .position(|(items, left)| *left > 0 && items.contains(&item))
        else {
            return false;
        };
        pending[at].1 -= 1;
        if pending[at].1 == 0 {
            pending.remove(at);
        }
        true
    }

    /// The functions that the load ran, by their names in the order they began, at the first take
    /// and none after (`events`' kind `script`, #5759).
    pub fn take_loaded(&mut self) -> Vec<String> {
        std::mem::take(&mut self.loaded)
    }

    /// The functions that began in the play since the last take, by their names in the order they
    /// began (`events`' kind `script`, #5759).
    pub fn take_ran(&mut self) -> Vec<String> {
        std::mem::take(&mut self.ran)
    }

    /// Whether the game is a loaded save's ([`Started`]).
    pub fn resumed(&self) -> bool {
        self.resumed
    }

    /// The quests of the tree played, those whose files (`quests/<n>.luau`) hold their triggers
    /// ([`quests::Section::Trigger`]), each with whether it has its `OnLose`
    /// ([`quests::Section::OnLose`]): the coverage's quests (#5761). A file of no trigger is no
    /// quest's: the tree's quest 0 holds a function of no name alone.
    pub fn quests_held(&self) -> BTreeMap<u32, bool> {
        let index = &self.index;
        let has = |section: quests::Section, quest| {
            index.functions.contains_key(&section.function(quest))
        };
        index
            .functions
            .values()
            .flatten()
            .filter_map(|entry| quest_file(&entry.file))
            .filter(|&quest| has(quests::Section::Trigger, quest))
            .map(|quest| (quest, has(quests::Section::OnLose, quest)))
            .collect()
    }

    /// The names of the tree's functions that the runner may run: the index's, but those it
    /// refuses ([`opensacred_scripts::refused`]), the coverage's functions (#5759).
    pub fn functions(&self) -> impl Iterator<Item = &str> {
        self.index
            .functions
            .keys()
            .map(String::as_str)
            .filter(|name| !opensacred_scripts::refused(name))
    }

    /// Live `BalanceSpawnItem` (107, `0x475EBE`) weights for container fills (`containers::fill`).
    pub fn spawn_item(&self) -> [i64; 8] {
        self.state.spawn_item.0
    }

    /// Where the base trigger `trigger` leads, where its function begins with a `Teleport`
    /// (`Index::leads`, #3419): the first of its functions, as the markers' ways read it from
    /// the map of the triggers' functions by the name, case aside (`0x4C5DB0`); a place's name
    /// by the scripts' places, a place in world units by the cell nearest it (`0x4A576A`).
    fn lead(&self, trigger: &str) -> Option<paths::Cell> {
        let function = self.triggered.get(&trigger.to_lowercase())?.first()?;
        match self.index.leads.get(function)? {
            Lead::Cell(x, y, _) => Some((*x, *y)),
            Lead::Place(name) => self.state.positions.place(name).map(|place| place.cell),
            Lead::Point(x, y, _) => {
                let half = crate::iso::CELL / 2.0;
                Some(paths::cell_of(*x as f32 + half, *y as f32 + half))
            }
        }
    }

    /// Quest 61's fixed way into a hidden sector for the marker of the quest `quest`, while the
    /// hero's main quest's items hold two of its elements (`opensacred_rules::mouths::fixed_way`).
    fn fixed_way(&self, quest: Option<u32>) -> Option<paths::Cell> {
        let items: Vec<u32> = self.quests_items().iter().map(|(item, _)| *item).collect();
        opensacred_rules::mouths::fixed_way(quest, &items)
    }

    /// Where a marker of the quest `quest`, if a quest's, points from the hero's cell `hero`
    /// toward its target's cell `target` (`0x4A5980`): across a dungeon's mouth between them, at
    /// the way in or the way out, kept by its sector, the way out at every call where the
    /// original's returns it at its first alone (`opensacred_rules::mouths::Ways::toward`,
    /// #3419); else the target.
    pub fn toward(
        &self,
        (hero, target): (paths::Cell, paths::Cell),
        quest: Option<u32>,
        dungeons: &crate::daynight::Dungeons,
    ) -> paths::Cell {
        let Ok(mut ways) = self.ways.lock() else {
            return target;
        };
        ways.toward(
            &self.state.triggers,
            (hero, target),
            (
                |sector| dungeons.hides(sector),
                |sector| dungeons.holds_sector(sector),
            ),
            |trigger| self.lead(trigger),
            self.fixed_way(quest),
        )
    }

    /// Where the world map's icons and the quest book's picture show the quest `quest`'s target
    /// of the cell `target`: in a hidden sector, the way into it, as the original's markers write
    /// it into the quest's entry (`0x4A61A1`, docs/decisions/interface.md, "Every quest in a
    /// dungeon shown at its way in"); else the target.
    pub fn shown_at(
        &self,
        target: paths::Cell,
        quest: u32,
        dungeons: &crate::daynight::Dungeons,
    ) -> paths::Cell {
        if !dungeons.hides(opensacred_rules::mouths::sector_of(target)) {
            return target;
        }
        let Ok(mut ways) = self.ways.lock() else {
            return target;
        };
        ways.inward(
            &self.state.triggers,
            target,
            |trigger| self.lead(trigger),
            self.fixed_way(Some(quest)),
        )
        .unwrap_or(target)
    }

    /// The non-hidden overworld cell where the hero's hidden dungeon exits onto the world map
    /// (`opensacred_rules::mouths::surface_exit`; docs/decisions/interface.md, "World map centres
    /// on dungeon entrance in hidden sectors"); `None` outside a hidden sector or where no
    /// reachable exit or entrance trigger exists.
    pub fn surface_exit(
        &self,
        hero: paths::Cell,
        dungeons: &crate::daynight::Dungeons,
    ) -> Option<paths::Cell> {
        opensacred_rules::mouths::surface_exit(
            &self.state.triggers,
            hero,
            (
                |sector| dungeons.hides(sector),
                |sector| dungeons.area(sector),
            ),
            |trigger| self.lead(trigger),
        )
    }

    /// The scripts' modes as the last run left them.
    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// The function of the name `name` as the client's search of its table finds it by name
    /// (`0x46BF40`): of a length from 1 to 63, its canonical name in the tree's index, case aside
    /// (`0x859690`).
    fn named(&self, name: &str) -> Option<String> {
        if name.is_empty() || name.len() >= 64 {
            return None;
        }
        self.canonical(name).map(str::to_owned)
    }

    /// Whether the areas' table's entry `entry` stands pacified (`0x61DB10`), the number that the
    /// scripts' `RegionFrei` pacifies: a region's (`opensacred_rules::quests::region`).
    pub fn pacified(&self, entry: u8) -> bool {
        self.state.pacified.holds(entry)
    }

    /// The scripts as a save keeps them ([`Saved`]).
    pub fn saved(&self) -> Saved {
        Saved {
            state: self.state.clone(),
            done: Vec::new(),
            rng: self.rng.clone(),
            mode: self.mode,
        }
    }

    /// The clock put back, as a loaded save puts it ([`Self::clock`]): its next minute is the
    /// last seen, and none between counts on the timers.
    pub fn clock_set(&mut self) {
        self.minute = None;
    }

    /// The hero's quest bits, which its character carries.
    pub fn quest_bits(&self) -> quests::QuestBits {
        self.state.quest_bits
    }

    /// Puts the quest bits of the hero's character on the scripts.
    pub fn put_quest_bits(&mut self, bits: quests::QuestBits) {
        self.state.quest_bits = bits;
    }

    /// The value of the scripts' variable `name`, 0 for one never set (`this+0x7550`).
    pub fn variable(&self, name: &str) -> i32 {
        self.state.variables.value(name)
    }

    /// The main quest's items and their keys (`cInventoryEntry::addMainQuestItem`), which the quest
    /// book's hero's book lists (#1565).
    pub fn quests_items(&self) -> &[(u32, String)] {
        self.state.items.list()
    }

    /// The quests' state: the log's entries, their compasses, the side quest tracked.
    pub fn quests(&self) -> &quests::Quests {
        &self.state.quests
    }

    /// The side quest `quest` tracked, as a click on its row of the quest book makes it
    /// (`quests::Quests::track`); whether it is.
    pub fn track(&mut self, quest: u32) -> bool {
        self.state.quests.track(quest)
    }

    /// The log's index of the entry of the marker `marker`'s quest, with its compass.
    pub fn marked_entry(&self, marker: quests::Marker) -> Option<(usize, &quests::Compass)> {
        let (quest, compass) = self.state.quests.marked(marker)?;
        Some((self.state.quests.entry(quest)?, compass))
    }

    /// Whether a marker was set anew since the last call, for the bar's sonar (#1462).
    pub fn take_fresh_marker(&mut self) -> bool {
        self.state.quests.take_fresh()
    }

    /// The places' names that the world map writes (`SetMapIcon`, #1577).
    pub fn map_names(&self) -> &[quests::MapName] {
        &self.state.map_names.0
    }

    /// The places that the maps' lens draws (`SetMapIcon` of a kind, #2932).
    pub fn map_places(&self) -> &[quests::MapPlace] {
        &self.state.map_places.0
    }

    /// The mouse events with uses left: the hidden stashes not searched yet (`MachVersteck`,
    /// #1518) and the `MouseEvent` records' (#1584).
    pub fn stashes(&self) -> &[quests::Stash] {
        &self.state.stashes.0
    }

    /// The event at `cell` on `floor` used as the hero arrives: a use spent, the event gone with
    /// none left (`0x53BA29`, `0x4AB640`; #1518, #1584).
    pub fn search_stash(&mut self, cell: (i32, i32), floor: i32) -> Option<quests::Stash> {
        self.state.stashes.search(cell, floor)
    }

    /// Runs the function `function` found by its name case aside (`0x46BF40`, `0x460590`), as
    /// the runner runs one (`0x46BA90`), a quest's only while the quest is set up: a creature's
    /// death's function, a count's: what it did to the world, nothing where the tree has no such
    /// function.
    pub fn run_named(&mut self, vm: &ScriptVm, function: &str) -> Effects {
        match self.named(function) {
            Some(name) => self.run(vm, &name, 0),
            None => {
                bevy::log::warn!("scripts: no function {function} in {}", self.tree);
                Effects::default()
            }
        }
    }

    /// Runs the dialogue `dialogue`'s function as a creature's talk runs it (`0x46B480`,
    /// `0x46BA90`; #1028): `Dialog:<name>`, else the name itself, found case aside; what it did,
    /// its window's contents among it; none where the tree has no such function.
    #[cfg(test)]
    pub fn talk(&mut self, vm: &ScriptVm, dialogue: &str) -> Option<Effects> {
        self.talk_as(vm, dialogue, None)
    }

    /// Runs the dialogue `dialogue`'s function as a creature's talk runs it (`0x46B480`,
    /// `0x46BA90`; #1028), setting `DLGNPC` (`+0x75C0`, `0x465590`, `0x499DA0`) to `speaker`
    /// (lower-cased) for the dialogue and any subsequent button function ([`Self::answer`]), so
    /// `Morph` (`0x4A15A0`) resolves `DLGNPC`: `Dialog:<name>`, else the name itself, found case
    /// aside; what it did, its window's contents among it; none where the tree has no such
    /// function.
    pub fn talk_as(
        &mut self,
        vm: &ScriptVm,
        dialogue: &str,
        speaker: Option<&str>,
    ) -> Option<Effects> {
        let function = self
            .named(&format!("Dialog:{dialogue}"))
            .or_else(|| self.named(dialogue))?;
        self.dlgnpc = speaker.map(str::to_ascii_lowercase);
        // The talk's function runs with the hero in its talk.
        self.talking = true;
        let mut effects = self.run(vm, &function, 0);
        self.talking = false;
        // A `SetIcon` without a name changes the running dialogue's icon (`+0xA458`,
        // `0x4A1A50`; #1039), which `npcs` finds by its name.
        for record in &mut effects.records {
            if record.kind == SET_ICON
                && let netscript::Body::Operands(ops) = &mut record.body
                && !ops.iter().any(|o| o.tag == 0x01)
            {
                ops.push(netscript::Operand {
                    tag: 0x01,
                    value: Value::Str(dialogue.to_owned()),
                });
            }
        }
        Some(effects)
    }

    /// Runs a dialogue's button's function `function` as [`Self::run_named`] does, the hero still
    /// in its talk: the click sends the talks' end, whose handler leaves the hero's AI state as it
    /// is, and runs the function at once (`0x499DA0`, `0x5304EE`; #1253).
    pub fn answer(&mut self, vm: &ScriptVm, function: &str) -> Effects {
        self.talking = true;
        let effects = self.run_named(vm, function);
        self.talking = false;
        effects
    }

    /// Counts a kill of a creature of the type `creature` (`SetOnKill`, `0x4AA630`; #1021): the
    /// function of its count once done, what it did to the world.
    pub fn kill(&mut self, vm: &ScriptVm, creature: u32) -> Effects {
        match self.state.kills.count(creature) {
            Some(Counted::Done(function)) => {
                bevy::log::info!("scripts: the kills of {creature} are done and run {function}");
                let mut effects = Effects::default();
                effects.infos.push((COUNT_MODE, KILLS_DONE.to_owned()));
                effects.extend(self.run_named(vm, &function));
                effects
            }
            Some(Counted::Goes { counted, asked }) => {
                bevy::log::info!("scripts: {counted} of {asked} kills of {creature}");
                let mut effects = Effects::default();
                effects
                    .infos
                    .push((COUNT_MODE, count_key(creature, counted, asked)));
                effects
            }
            None => Effects::default(),
        }
    }

    /// The item types wanted by active `SetOnCollect` entries and the count left on each
    /// (`0x4AAAE0`): a creature-typed entry lists every active `SetDrop` item of that creature.
    pub fn wanted_collect(&self) -> Vec<(Vec<u32>, u32)> {
        self.state
            .collecting
            .entries()
            .filter_map(|(kind, left)| {
                if left == 0 {
                    return None;
                }
                let items: Vec<u32> = if self.creatures.contains(&kind) {
                    self.state.drops.of(kind).map(|(item, _)| item).collect()
                } else {
                    vec![kind]
                };
                (!items.is_empty()).then_some((items, left))
            })
            .collect()
    }

    /// Counts an item of the type `item` that the hero picks up (`SetOnCollect`, `0x4AAAE0`;
    /// #1021), matching creature-typed entries against every active `SetDrop` item of that
    /// creature: what the count's function did to the world where one counts it, none where none
    /// counts it.
    pub fn collect(&mut self, vm: &ScriptVm, item: u32) -> Option<Effects> {
        let quests::Scripts {
            collecting, drops, ..
        } = &mut self.state;
        let creatures = &self.creatures;
        let counted = collecting.count_matching(|kind| {
            if creatures.contains(&kind) {
                drops.of(kind).any(|(drop, _)| drop == item)
            } else {
                kind == item
            }
        })?;
        self.pending_collect = None;
        match counted {
            Counted::Done(function) => {
                bevy::log::info!("scripts: the items {item} are collected and run {function}");
                let mut effects = Effects::default();
                effects.infos.push((COUNT_MODE, ITEMS_DONE.to_owned()));
                effects.extend(self.run_named(vm, &function));
                Some(effects)
            }
            Counted::Goes { counted, asked } => {
                bevy::log::info!("scripts: {counted} of {asked} items {item} collected");
                let mut effects = Effects::default();
                effects
                    .infos
                    .push((COUNT_MODE, count_key(item, counted, asked)));
                Some(effects)
            }
        }
    }

    /// The quest of the function `function` ([`quest_of`]).
    fn quest_of(&self, function: &str) -> Option<u32> {
        quest_of(&self.index, function)
    }

    /// Runs the `entry`-th function of the name `function` as the client's runner does
    /// (`0x46BA90`), a function of a quest only while the quest is set up: what it did to the
    /// world.
    fn run(&mut self, vm: &ScriptVm, function: &str, entry: usize) -> Effects {
        self.call(vm, function, entry).0
    }

    /// Records `cell` as the hero's last seen base-trigger cell so a portal landing does not
    /// re-trigger the destination waypoint (`sdk_ENGINE_TP`, `0x54D9D0`).
    pub(crate) fn set_at(&mut self, cell: (i32, i32)) {
        self.at = Some(cell);
    }

    /// Runs the `entry`-th function of the name `function` as [`Self::run`] does: what it did to
    /// the world and how it ended, none where its quest is not set up.
    fn call(&mut self, vm: &ScriptVm, function: &str, entry: usize) -> (Effects, Option<Outcome>) {
        let canonical = self.canonical(function).unwrap_or(function).to_owned();
        if let Some(quest) = self.quest_of(&canonical)
            && self.state.quests.flags(quest) & quests::SET_UP == 0
        {
            bevy::log::debug!("scripts: {canonical} waits for its quest {quest}");
            return (Effects::default(), None);
        }
        let mut recorder = Recorder::new(
            (&self.tree, &self.creatures),
            &self.index,
            &mut self.state,
            &mut self.rng,
        );
        recorder.living = Some(&self.living);
        recorder.party = Some(&self.party);
        recorder.carried = Some(&self.carried);
        recorder.locked_objects = Some(&self.locked_objects);
        recorder.gold = Some(self.gold);
        recorder.spots = Some(&self.spots);
        recorder.talking = self.talking;
        recorder.mode = self.mode;
        let outcome = match vm.runtime.call_entry(&canonical, entry, &mut recorder) {
            Ok(outcome) => Some(outcome),
            Err(e) => {
                bevy::log::warn!("scripts: {e}");
                Some(Outcome::Stopped)
            }
        };
        self.ran.append(&mut recorder.ran);
        // A run that begins under the anim mode another left on queues its records as the
        // mode's own (#1892): `npcs` reads the mode from the records it is handed.
        let mut records = recorder.records;
        resolve_dlgnpc(self.dlgnpc.as_deref(), &mut records);
        if self.mode.anim && !records.is_empty() {
            records.insert(
                0,
                Record {
                    kind: npcs::SET_ANIM_MODE,
                    body: netscript::Body::Operands(Vec::new()),
                },
            );
        }
        if recorder.mode != self.mode {
            bevy::log::info!("scripts: {function} leaves the modes {:?}", recorder.mode);
        }
        self.mode = recorder.mode;
        self.flags.extend(recorder.flags);
        if !recorder.triggers.is_empty() {
            for (trigger, function) in recorder.triggers {
                self.triggered.entry(trigger).or_default().push(function);
            }
            if let Ok(mut ways) = self.ways.lock() {
                *ways = opensacred_rules::mouths::Ways::default();
            }
        }
        self.pending_collect = None;
        let effects = Effects {
            teleports: recorder.teleports,
            states: recorder.states,
            buildings: recorder.buildings,
            healths: recorder.healths,
            records,
            home: recorder.home,
            window: recorder.window,
            infos: recorder.infos,
            popups: recorder.popups,
            sounds: recorder.sounds,
            remarks: recorder.remarks,
            given: recorder.given,
            random_items: recorder.random_items,
            particles: recorder.particles,
            knock_outs: recorder.knock_outs,
            bleedings: recorder.bleedings,
            groups: recorder.groups,
            won: recorder.won,
            autosaves: recorder.autosaves,
            active: recorder.active,
            portals: recorder.portals,
        };
        (effects, outcome)
    }

    /// A quest's transition, as its record runs it (`SetUpQuest`, `TriggerQuest`, `ExitQuest`,
    /// `LoseQuest`; `quests::Quests::step`), its sections run in turn: what they did to the world.
    pub fn transition(&mut self, vm: &ScriptVm, transition: Transition, quest: u32) -> Effects {
        let mut ran = Vec::new();
        let mut effects = Effects::default();
        if transition == Transition::Exit && quest >= FANFARES_FROM {
            effects.sounds.push(ScriptSound::Fanfare);
        }
        while let Some(section) = self.state.quests.step(transition, quest, &ran) {
            if section == quests::Section::OnExit && ran.is_empty() && quest >= FANFARES_FROM {
                effects.won.push(quest);
            }
            let function = section.function(quest);
            let through = self.entries(&function) > 0 && {
                let (done, outcome) = self.call(vm, &function, 0);
                effects.extend(done);
                outcome.is_some_and(Outcome::ran)
            };
            ran.push(through);
        }
        effects
    }

    /// Whether advancing the clock to `now` will fire at least one due timer (`0x416F00`),
    /// letting [`timers`] skip building `living_groups` and `CPOS` maps on quiet minute ticks.
    pub fn has_due_timer(&self, now: u16) -> bool {
        quests::eval::has_due_timer(&self.state.timers, self.minute, now)
    }

    /// The game's clock at the minute `now` of its day (`0x416F00`): each minute completed since
    /// it was last seen counts on the timers, and at each but the one that ends a day the timers
    /// due run in turn, each the first due of the list as it stands, its function run unless the
    /// function's quest is finished (`0x41715F`), and every timer of its id taken out after
    /// (docs/decisions/netscript.md, "Creature-id timers omitted"); what they did to the world.
    pub fn clock(&mut self, vm: &ScriptVm, now: u16) -> Effects {
        let Some(last) = self.minute.replace(now) else {
            return Effects::default();
        };
        let passed = (now + DAY - last % DAY) % DAY;
        let mut effects = Effects::default();
        for minute in 1..=passed {
            self.state.timers.tick();
            if (last + minute) % DAY == 0 {
                continue;
            }
            while let Some(timer) = self.state.timers.due().cloned() {
                let canonical = self.named(&timer.function);
                let finished = canonical
                    .as_deref()
                    .and_then(|name| self.quest_of(name))
                    .is_some_and(|quest| self.state.quests.flags(quest) & quests::FINISHED != 0);
                if finished {
                    bevy::log::debug!(
                        "scripts: the timer {} of {}, its quest finished, runs nothing",
                        timer.id,
                        timer.function
                    );
                } else if let Some(name) = canonical {
                    bevy::log::info!(
                        "scripts: the timer {} runs {} after {} minutes",
                        timer.id,
                        name,
                        timer.time
                    );
                    effects.extend(self.run(vm, &name, 0));
                } else {
                    bevy::log::warn!(
                        "scripts: the timer {} names no function {} in {}",
                        timer.id,
                        timer.function,
                        self.tree
                    );
                }
                self.state.timers.ran(timer.id);
            }
        }
        effects
    }

    /// Whether stepping onto `(cell, layer)` matches a base trigger with at least one bound
    /// function, letting [`step_on`] skip building `living_groups` and `CPOS` maps on ordinary
    /// cell crossings.
    pub fn has_trigger(&self, cell: (i32, i32), layer: u8) -> bool {
        self.state.triggers.at(cell, layer).is_some_and(|trigger| {
            self.triggered
                .get(&trigger.to_lowercase())
                .is_some_and(|functions| !functions.is_empty())
        })
    }

    /// The hero steps onto the global cell `cell` on the layer `layer` (`0x5941A0`, at
    /// `0x597E2C`): the base trigger that holds it runs its functions in order, each of a quest
    /// only while the quest is set up and each of a name written again as often (`0x46BA90`);
    /// what they did to the world, the hero's teleports among it.
    pub fn step_on(&mut self, vm: &ScriptVm, cell: (i32, i32), layer: u8) -> Effects {
        let Some(trigger) = self.state.triggers.at(cell, layer).map(str::to_owned) else {
            return Effects::default();
        };
        let functions = self
            .triggered
            .get(&trigger.to_lowercase())
            .cloned()
            .unwrap_or_default();
        let mut effects = Effects::default();
        for function in functions {
            bevy::log::info!(
                "scripts: the hero steps on {trigger} at {},{}: {function}",
                cell.0,
                cell.1
            );
            for entry in 0..self.entries(&function) {
                effects.extend(self.run(vm, &function, entry));
            }
        }
        effects
    }

    /// Whether the base trigger that holds the global cell `cell` on the layer `layer` in `from`'s
    /// sector (`+0x18`, `0x6230C0`) has functions, its name a key of the triggers' functions
    /// (`0xAB44AC`, case aside), whatever they would run: the hero's first step after a placement
    /// onto it is refused (`0x593CE0`; docs/re/movement.md, "The first step after a placement").
    pub fn keyed(&self, from: (i32, i32), cell: (i32, i32), layer: u8) -> bool {
        let side = i32::try_from(opensacred_data::world::SIDE).unwrap_or(64);
        let sector = (from.0.div_euclid(side), from.1.div_euclid(side));
        self.state
            .triggers
            .at_in_sector(sector, cell, layer)
            .is_some_and(|trigger| self.triggered.contains_key(&trigger.to_lowercase()))
    }

    /// The hero's sector is `sector`, of the region `region`: where it changed, the walk of the
    /// 3 × 3 runs the regions' `Enter` and `Exit` (`0x492C90`, `0x493040`; docs/re/spawning.md,
    /// "The regions' `Enter` and `Exit`"; `quests::Entered::walk`), each function of a name
    /// written again its last and then its first ([`region_entries`]); what they did to the
    /// world. The first sight comes from afar in a new game and runs nothing after a load, which
    /// restores the 3 × 3 of the save without a walk.
    pub fn walk(&mut self, vm: &ScriptVm, sector: (u32, u32), region: u16) -> Effects {
        let from = self.sector.replace(sector);
        if from == Some(sector) || (from.is_none() && self.resumed) {
            return Effects::default();
        }
        let signed = |(x, y): (u32, u32)| {
            (
                i32::try_from(x).unwrap_or(i32::MAX),
                i32::try_from(y).unwrap_or(i32::MAX),
            )
        };
        let runs = self
            .state
            .entered
            .walk(from.map(signed), signed(sector), region);
        let mut effects = Effects::default();
        for run in runs {
            let (function, logged) = match run {
                quests::RegionRun::Enter(region) => (
                    format!("Region{region}Enter"),
                    format!("enterRegion({region})"),
                ),
                quests::RegionRun::Exit(region) => (
                    format!("Region{region}Exit"),
                    format!("exitRegion({region})"),
                ),
            };
            bevy::log::info!("scripts: {logged} at {},{}", sector.0, sector.1);
            for entry in region_entries(self.entries(&function)) {
                effects.extend(self.run(vm, &function, entry));
            }
        }
        effects
    }
}

/// The quest of the function `function` of the tree of the index `index`, the first of its name:
/// the quest whose file of the tree holds it (`quests/<n>.luau`, the function's quest of
/// `Vectoren.bin`, `+0x48` of its entry), none for another.
fn quest_of(index: &Index, function: &str) -> Option<u32> {
    quest_file(&index.functions.get(function)?.first()?.file)
}

/// The quest whose file `file` is, `quests/<n>.luau` with `n > 0` (`+0x48 != 0`, `0x46BA90`),
/// none for another.
fn quest_file(file: &str) -> Option<u32> {
    file.strip_prefix("quests/")?
        .strip_suffix(".luau")?
        .parse()
        .ok()
        .filter(|&quest| quest > 0)
}

/// The records of the function `function` of the tree of `of`, the `entry`-th of its name, as it
/// runs, the scripts' state `state` with it; those before its failure where it fails, which the
/// log tells.
fn records(
    runtime: &Runtime,
    of: (&str, &HashSet<u32>),
    (function, entry): (&str, usize),
    state: &mut quests::Scripts,
    rng: &mut Rng,
    ran: &mut Vec<String>,
) -> Vec<Record> {
    let mut recorder = Recorder::new(of, runtime.index(), state, rng);
    if let Err(e) = runtime.call_entry(function, entry, &mut recorder) {
        bevy::log::warn!("scripts: {e}");
    }
    ran.append(&mut recorder.ran);
    recorder.records
}

/// The host of a run: the hero's tree, the creatures' types, the tree's index, the scripts' state,
/// their `rand()`, the records in the order run, the hero's teleports and the objects' states.
struct Recorder<'a> {
    tree: &'a str,
    creatures: &'a HashSet<u32>,
    index: &'a Index,
    state: &'a mut quests::Scripts,
    rng: &'a mut Rng,
    records: Vec<Record>,
    teleports: Vec<Teleport>,
    states: Vec<ObjState>,
    buildings: Vec<((i32, i32), u16)>,
    healths: Vec<SetHealth>,
    home: Option<Teleport>,
    /// The scripts' groups that hold a living creature, in the play; at the start, none known.
    living: Option<&'a HashSet<u32>>,
    /// The scripts' names of the hero's followers and its horse, in the play; at the start, none
    /// known.
    party: Option<&'a HashSet<String>>,
    /// The script names of the items that the hero carries, in the play; at the start, none.
    carried: Option<&'a HashSet<String>>,
    /// Lower-cased names of objects answering `true` to `IF` `0x81` (`IsLocked`), in play; at the
    /// start, none.
    locked_objects: Option<&'a HashSet<String>>,
    /// Gold carried by the local hero (`WorldFacts::gold`), in play; at the start, none.
    gold: Option<u32>,
    /// The cells and floors of `"hero"`, creatures, and non-creature objects for `CPOS:<name>`.
    spots: Option<&'a HashMap<String, (i32, i32, i32)>>,
    window: Window,
    infos: Vec<(i32, String)>,
    popups: Vec<Begins>,
    sounds: Vec<ScriptSound>,
    remarks: Vec<Remark>,
    /// Whether the run is a talk's, a dialogue's function as the talk opens, with the hero in its
    /// AI state 10.
    talking: bool,
    /// Whether no function runs, the runner's index of the running function at −1 (`0x94E07C`):
    /// before the first begins, and after any ends, until the next begins ([`Host::ends`]).
    between: bool,
    /// The quests of the functions that run, the innermost last, each as the record walker takes
    /// its function's (`+0x48`, `0x46BA90`, `DAT_00aacf98`), and their names.
    running: Vec<Option<u32>>,
    names: Vec<String>,
    /// The functions that began, by their names in the order they began ([`Host::begins`]).
    ran: Vec<String>,
    /// The items that its `CreateObj`s gave the hero straight among the main quest's items
    /// ([`Recorder::given`], #1256).
    given: Vec<u32>,
    /// The random items that its `CreateObj`s of `0x54` and no type make ([`Effects::random_items`]).
    random_items: u32,
    /// The generic systems that its `Partikel`s start ([`Effects::particles`]).
    particles: Vec<Partikel>,
    knock_outs: Vec<crate::knockouts::KnockOut>,
    /// The bleedings its `SetNPCState`s of `0x84` give or end ([`Effects::bleedings`]).
    bleedings: Vec<crate::effects::ScriptBleeding>,
    /// The groups its `GroupIsDead`s asked of ([`Effects::groups`]).
    groups: Vec<crate::compass::GroupAsked>,
    /// The side quests that its `ExitQuest`s won ([`Effects::won`]).
    won: Vec<u32>,
    /// The numbers of its `AutoSave`s ([`Effects::autosaves`]).
    autosaves: Vec<u32>,
    /// What its last `GameActive` asked ([`Effects::active`]).
    active: Option<bool>,
    /// Quick-travel portal triggers emitted by `Teleporter` ([`Effects::portals`]).
    portals: Vec<crate::portals::Triggered>,
    /// The scripts' modes as the run goes, from those it began in ([`Mode`]; #1278, #1892).
    mode: Mode,
    /// The flags its `SetAnimMode`s, `SetCinemaMode`s and `SetPlayMode`s posted to the interface
    /// ([`CinemaFlag`]).
    flags: Vec<bool>,
    /// Runtime `MoveOver` (record 16, `0x4915A0`) trigger bindings added during the call:
    /// `(lower_cased_trigger, SelfTriggerQuest<quest>)`.
    triggers: Vec<(String, String)>,
}

/// The kind of a `CallFunktion` record (22), which a deferred call hands to the world as
/// (`Recorder::defer`, #1278): its first `0x01` the function, its second the creature.
pub const CALL_FUNCTION: u16 = 22;

/// The functions whose turns came in their creatures' queues (`npcs`, #1278), which `run_due`
/// runs.
#[derive(Resource, Default, Debug)]
pub struct Due(pub Vec<String>);

/// The records of the rewards, `AddExp`, `AddGold` and `Gewinn`, which `rewards` carries out:
/// none inside a function whose quest is finished or not set up (`0x48D480`, `0x48DA40`,
/// `0x4AC940`; #1162), their variables' values read as they run.
const REWARDS: [&str; 3] = ["add_exp", "add_gold", "prize"];

impl<'a> Recorder<'a> {
    fn new(
        (tree, creatures): (&'a str, &'a HashSet<u32>),
        index: &'a Index,
        state: &'a mut quests::Scripts,
        rng: &'a mut Rng,
    ) -> Self {
        Self {
            tree,
            creatures,
            index,
            state,
            rng,
            records: Vec::new(),
            teleports: Vec::new(),
            states: Vec::new(),
            buildings: Vec::new(),
            healths: Vec::new(),
            home: None,
            living: None,
            party: None,
            carried: None,
            locked_objects: None,
            gold: None,
            spots: None,
            window: Window::default(),
            infos: Vec::new(),
            popups: Vec::new(),
            sounds: Vec::new(),
            remarks: Vec::new(),
            talking: false,
            between: true,
            running: Vec::new(),
            names: Vec::new(),
            ran: Vec::new(),
            given: Vec::new(),
            random_items: 0,
            particles: Vec::new(),
            knock_outs: Vec::new(),
            bleedings: Vec::new(),
            groups: Vec::new(),
            won: Vec::new(),
            autosaves: Vec::new(),
            active: None,
            portals: Vec::new(),
            mode: Mode::default(),
            flags: Vec::new(),
            triggers: Vec::new(),
        }
    }

    /// The quest that an `ExitQuest` or a `LoseQuest` of the operands `tags` ends (`0x48EE20`):
    /// scanning all `0x0B` quest numbers and `0x01` quest names (`index.quest_names`, ignoring
    /// quest 0) before falling back to the quest of the function that runs.
    fn ending(&self, tags: &Tags) -> Option<u32> {
        let by_number = tags
            .numbers("_0B")
            .into_iter()
            .filter_map(|quest| u32::try_from(quest).ok())
            .find(|&quest| self.has_quest(quest));
        let by_name = || {
            tags.texts("_01").into_iter().find_map(|name| {
                self.index
                    .quest_names
                    .get(&name.to_lowercase())
                    .copied()
                    .filter(|&quest| quest != 0)
            })
        };
        by_number
            .or_else(by_name)
            .or_else(|| self.running.last().copied().flatten())
    }

    /// Whether the tree has the quest `quest`: a non-zero quest whose functions file exists
    /// (`0xAABF18`'s records, index 0 unused; **hypothesis**: a quest of none is not one of them).
    fn has_quest(&self, quest: u32) -> bool {
        if quest == 0 {
            return false;
        }
        let file = format!("quests/{quest}.luau");
        self.index
            .functions
            .values()
            .flatten()
            .any(|entry| entry.file == file)
    }

    /// The quest of the function the runner's index (`0x94E07C`) currently names, or `None`
    /// between calls (`self.between`, `0x94E07C == -1`) or for a non-quest function (`+0x48 == 0`).
    fn active_quest(&self) -> Option<u32> {
        (!self.between)
            .then(|| self.running.last().copied().flatten())
            .flatten()
    }

    /// Whether a reward or `CreateObj` may act (`0x48D480`, `0x48DA40`, `0x4AC940`, `0x485D9C`):
    /// no active function's quest (`0x94E07C == -1` or `+0x48 == 0`), or one set up and not
    /// finished.
    fn rewards(&self) -> bool {
        self.active_quest().is_none_or(|quest| {
            let flags = self.state.quests.flags(quest);
            flags & quests::SET_UP != 0 && flags & quests::FINISHED == 0
        })
    }

    /// A `CreateObj` of the operands `tags` that gives its item straight to the hero, as the
    /// answers so far `ran` find it (`0x485C10`, docs/re/netscript.md, "The log's quest items";
    /// #1256): one of `0x61` or `0x62`, an item type and no `0x8E` makes no object and gives the
    /// item among the main quest's items, then runs its `0x41` function, unless that very
    /// function is currently named by `0x94E07C` (`!self.between`), where `0x48680B` skips
    /// `addMainQuestItem` and makes the object in the world instead (its record kept for `npcs`).
    /// None for any other `CreateObj`.
    fn given(&mut self, tags: &Tags, operands: &[Operand], ran: &[bool]) -> Option<Handled> {
        let marked = |key: &str| matches!(tags.values(key).first(), Some(Operand::Bool(true)));
        if !(marked("_61") || marked("_62")) || marked("_8E") {
            return None;
        }
        let item = tags
            .numbers("_02")
            .first()
            .and_then(|&item| u32::try_from(item).ok())?;
        if !ran.is_empty() {
            return Some(Handled::Done);
        }
        let take = tags.texts("_41").first().map(|&take| take.to_owned());
        if let Some(ref take) = take
            && !self.between
            && self
                .names
                .last()
                .is_some_and(|running| running.eq_ignore_ascii_case(take))
        {
            if let Some(record) = opensacred_scripts::record("create_obj", operands) {
                self.records.push(record);
            }
            return Some(Handled::Done);
        }
        bevy::log::info!("scripts: CreateObj gives the hero {item}");
        self.given.push(item);
        // Into its list by the key of the record's first name, the key 0 for none (`0x4868DB`).
        let key = tags.texts("_01").first().map_or("", |name| name);
        self.state.items.add(item, key);
        match take {
            Some(take) => Some(Handled::Run(take)),
            None => Some(Handled::Done),
        }
    }
}

impl Host for Recorder<'_> {
    /// A `CallFunktion` naming a creature under the anim mode waits its turn in that creature's
    /// queue (`0x4813D0`, the step `0x59CE5B`): handed to the world as a record of the function and
    /// the creature, which `npcs` queues and whose function `run_due` runs at its turn.
    fn defer(&mut self, function: &str, operands: &[Operand]) -> bool {
        let tags = match operands.first() {
            Some(Operand::Tags(tags)) => Tags(Some(tags)),
            _ => Tags(None),
        };
        let Some(creature) = tags
            .texts("_01")
            .first()
            .map(|&c| expand(c, &self.state.variables))
        else {
            return false;
        };
        if !self.mode.anim {
            return false;
        }
        let name = |text: &str| netscript::Operand {
            tag: 0x01,
            value: Value::Str(text.to_owned()),
        };
        self.records.push(Record {
            kind: CALL_FUNCTION,
            body: netscript::Body::Operands(vec![name(function), name(&creature)]),
        });
        bevy::log::debug!("scripts: {function} waits for {creature}'s turn");
        true
    }

    fn record(&mut self, name: &str, operands: &[Operand], ran: &[bool]) -> Handled {
        let expanded = match operands.first() {
            Some(Operand::Tags(tags)) => {
                expanded_tags(tags, &self.state.variables).map(Operand::Tags)
            }
            _ => None,
        };
        let effective: &[Operand] = match &expanded {
            Some(one) => std::slice::from_ref(one),
            None => operands,
        };
        let tags = match effective.first() {
            Some(Operand::Tags(tags)) => Tags(Some(tags)),
            _ => Tags(None),
        };
        if matches!(name, "set_anim_mode" | "set_cinema_mode") {
            self.flags.push(true);
        } else if self.mode.plays(name, &tags) {
            self.flags.push(false);
        }
        self.mode = self.mode.after(name, &tags);
        // A condition: every test of an `IF` holds (`0x4987B0`).
        if name == "test" {
            return match tags.test(
                self.tree,
                self.state,
                WorldFacts {
                    party: self.party,
                    carried: self.carried,
                    locked: self.locked_objects,
                    gold: self.gold,
                },
            ) {
                Condition::Hold => Handled::Answer(true),
                Condition::Fail => Handled::Answer(false),
                Condition::Unknown => Handled::Unknown,
            };
        }
        // A guard: whether no creature of the group lives, wherever it stands (`0x48C860`); a
        // group never made is dead. At the start, before the world, not known.
        if name == "group_is_dead" {
            return match (self.living, tags.numbers("_0B").last()) {
                (Some(living), Some(&group)) => {
                    let group = u32::try_from(group).ok();
                    let dead =
                        group.is_none_or(|group| !living.contains(&(npcs::SCRIPT_GROUP | group)));
                    // The compass's blinking pin toward its nearest member, or none (#3104).
                    if let Some(group) = group.filter(|_| ran.is_empty()) {
                        self.groups.push(crate::compass::GroupAsked {
                            group: npcs::SCRIPT_GROUP | group,
                            dead,
                        });
                    }
                    Handled::Answer(dead)
                }
                _ => Handled::Unknown,
            };
        }
        // An autosave (121, `0x4AC740`; #1989): its number, a field of the tags `0x16`, `0x1D` or
        // `0x1E`, the last read in record stream order, where not 0, whose text the engine names
        // the save by.
        if name == "auto_save" {
            if ran.is_empty()
                && let Some(number) = auto_save_number(&tags)
            {
                self.autosaves.push(number);
            }
            return Handled::Done;
        }
        if REWARDS.contains(&name) && !self.rewards() {
            bevy::log::debug!("scripts: {name} inside a finished quest gives nothing");
            return Handled::Done;
        }
        // `CreateObj` (`0x485D9C`) does nothing inside a function whose quest is finished or not
        // set up, while `0x94E07C` names one (`!self.between`).
        if name == "create_obj" && !self.rewards() {
            bevy::log::debug!("scripts: create_obj inside a finished quest makes nothing");
            return Handled::Done;
        }
        // The generic system that its colour and variant start where it makes its creature or
        // random item (`0x48371D`, `0x4878CA`; #1838, #1888): under anim mode a `CreateObj` with a
        // second `_01` queues its sparks as kind 13 alongside the deferred object (`0x486FA1`).
        let deferred_obj = name == "create_obj"
            && self.mode.anim
            && !tags.numbers("_02").is_empty()
            && tags
                .texts("_01")
                .get(1)
                .is_some_and(|s| !s.is_empty() && !s.eq_ignore_ascii_case("hero"));
        if matches!(name, "create_npc" | "create_obj")
            && !deferred_obj
            && ran.is_empty()
            && let Some(sparks) = Partikel::made(name == "create_obj", &tags, &self.state.positions)
        {
            self.particles.push(sparks);
        }
        // A `CreateObj` that gives its item straight to the hero (#1256).
        if name == "create_obj"
            && let Some(handled) = self.given(&tags, effective, ran)
        {
            return handled;
        }
        // A `CreateObj` of `0x54` and no type, which makes a random item for the local hero
        // (`0x4863D4`, docs/re/containers.md, "The hidden stashes"; #1518).
        if name == "create_obj"
            && tags.numbers("_02").is_empty()
            && tags.numbers("_54").first().is_some_and(|&n| n >= 0)
        {
            if ran.is_empty() {
                self.random_items += 1;
            }
            return Handled::Done;
        }
        if ran.is_empty()
            && let Some(mut record) = opensacred_scripts::record(name, effective)
        {
            // A reward's numbers as its variables hold them now (`+0xA860`): `0x9F` (`0xFEEDBEEF`,
            // expanded via `ConstructVar`) and `0x0B`/`0x38`/`0x5F` (`0xFFED2979`, direct
            // case-insensitive lookup in `+0x7550`, `0x47487C`–`0x4749A7`).
            if REWARDS.contains(&name)
                && let netscript::Body::Operands(ops) = &mut record.body
            {
                for op in ops.iter_mut() {
                    match &op.value {
                        Value::Variable(variable) => {
                            let value = self
                                .state
                                .variables
                                .value(&expand(variable, &self.state.variables));
                            op.value = Value::I32(value);
                        }
                        Value::Name(variable) if matches!(op.tag, 0x0B | 0x38 | 0x5F) => {
                            let value = self.state.variables.value(variable);
                            op.value = Value::I32(value);
                        }
                        _ => {}
                    }
                }
            }
            // A `CreateNPC` takes the pair of its cell's area's `RegionChange` list as it runs
            // (`0x482F41`, #1063): each area's that turns its type, which `npcs` picks by its
            // cell.
            if name == "create_npc"
                && let Some(creature) = tags.numbers("_02").first()
                && let Ok(creature) = u32::try_from(*creature)
                && let netscript::Body::Operands(ops) = &mut record.body
            {
                for (area, turn) in self.state.area_types.turns(creature) {
                    let Ok(to) = i32::try_from(turn.to) else {
                        continue;
                    };
                    ops.push(netscript::Operand {
                        tag: npcs::AREA_TURN,
                        value: Value::I32x3([i32::from(area), to, i32::from(turn.flags)]),
                    });
                }
            }
            self.records.push(record);
        }
        let mut opcode_ctx = OpcodeContext {
            creatures: self.creatures,
            spots: self.spots,
            running_quest: self.running.last().copied().flatten(),
            rng: &mut *self.rng,
        };
        if apply_state_opcode(name, &tags, self.state, &mut opcode_ctx) {
            return Handled::Done;
        }
        match name {
            "set_up_quest" | "trigger_quest" | "exit_quest" | "lose_quest" => {
                let transition = match name {
                    "set_up_quest" => Transition::SetUp,
                    "trigger_quest" => Transition::Trigger,
                    "exit_quest" => Transition::Exit,
                    _ => Transition::Lose,
                };
                let quest = if matches!(transition, Transition::Exit | Transition::Lose) {
                    self.ending(&tags)
                } else {
                    tags.numbers("_0B")
                        .first()
                        .and_then(|&q| u32::try_from(q).ok())
                };
                let Some(quest) = quest else {
                    return Handled::Done;
                };
                // The fanfare comes first, whatever the quest's flags (`0x46CC4D`).
                if transition == Transition::Exit && ran.is_empty() && quest >= FANFARES_FROM {
                    self.sounds.push(ScriptSound::Fanfare);
                }
                let section = self.state.quests.step(transition, quest, ran);
                // A side quest won, after its `OnExit` (`0x46D362`).
                if section == Some(quests::Section::OnExit)
                    && ran.is_empty()
                    && quest >= FANFARES_FROM
                {
                    self.won.push(quest);
                }
                // A side quest entered in a talk, before its `OnEnter` (`0x46C58D`).
                if section == Some(quests::Section::OnEnter)
                    && self.talking
                    && quest >= FANFARES_FROM
                {
                    self.remarks.push(Remark::TakesQuest);
                }
                match section {
                    Some(section) => Handled::Run(section.function(quest)),
                    None => Handled::Done,
                }
            }
            // The areas' entry of its last number pacified, and the hero's remark on it, out of
            // the fight (`0x475C70`).
            "free_region" => {
                let n = tags.numbers("_0B").last().copied().unwrap_or(0);
                let entry = self.state.pacified.pacify(n);
                bevy::log::debug!("scripts: the area {entry} is pacified");
                self.remarks.push(Remark::Pacified { forced: true });
                Handled::Done
            }
            // Its operands are read and ignored (`0x47603D`).
            "reject_quest" => {
                self.remarks.push(Remark::RejectsQuest);
                Handled::Done
            }
            // `MoveOver` (16, `0x4915A0`): binds `SelfTriggerQuest<quest>` of the running function's
            // quest under the trigger's name in `0xAB44AC` (docs/re/netscript.md, "The talks' binds
            // and `SelfTriggerQuest<n>`").
            "move_over" => {
                if let (Some(trigger), Some(quest)) = (
                    tags.texts("_01").first(),
                    self.running.last().copied().flatten(),
                ) {
                    self.triggers
                        .push((trigger.to_lowercase(), format!("SelfTriggerQuest{quest}")));
                }
                Handled::Done
            }
            // The hero's immediate teleport lands on its cell (docs/decisions/netscript.md,
            // "Hero's script teleports land on their cell").
            "teleport" => {
                // The hero, named `hero` or not at all; another creature's is `npcs`', by its
                // record.
                let hero = tags
                    .texts("_01")
                    .first()
                    .is_none_or(|name| name.eq_ignore_ascii_case("hero"));
                let positions = &self.state.positions;
                // `Teleport` (`0x491D40`) accepts cell/place tags `0x04`/`0x0C`/`0x0D` or raw
                // world coordinates `0x20` (`0x491E3B`–`0x491E75`).
                let spot = ["_04", "_0C", "_0D"]
                    .iter()
                    .find_map(|key| tags.spot(key, positions, self.spots))
                    .or_else(|| {
                        tags.tuples("_20")
                            .first()
                            .and_then(|coords| match *coords.as_slice() {
                                [x, y, layer, ..] => Some(crate::npcs::world_to_cell(x, y, layer)),
                                [x, y] => Some(crate::npcs::world_to_cell(x, y, 0)),
                                _ => None,
                            })
                    });
                match spot {
                    // Under the anim mode it waits its turn in the hero's queue, which `npcs`
                    // keeps (seen: `annehmen2003`'s after its walk, #1280).
                    Some((x, y, layer)) if hero => {
                        if !self.mode.anim {
                            // Its heading, where the record gives one not below 0: the
                            // creature is turned to it as it lands (`0x44DDC0`).
                            let heading = tags
                                .numbers("_03")
                                .first()
                                .and_then(|&degrees| u16::try_from(degrees).ok());
                            self.teleports.push(Teleport {
                                cell: (x, y),
                                layer: u8::try_from(layer).unwrap_or(0),
                                heading,
                            });
                        }
                        Handled::Done
                    }
                    // Another creature's, which `npcs` carries out by its record.
                    _ if !hero => Handled::Done,
                    _ => Handled::Unknown,
                }
            }
            "set_obj_state" => {
                let has = |key: &str| matches!(tags.values(key).first(), Some(Operand::Bool(true)));
                let barred = if has("_06") {
                    Some(true)
                } else if has("_07") {
                    Some(false)
                } else {
                    None
                };
                let open = if has("_0F") {
                    Some(true)
                } else if has("_10") {
                    Some(false)
                } else {
                    None
                };
                let signal = !tags.values("_3C").is_empty();
                if let Some(name) = tags.texts("_01").first()
                    && (barred.is_some() || open.is_some() || signal)
                {
                    self.states.push(ObjState {
                        name: name.to_ascii_lowercase(),
                        barred,
                        open,
                        signal,
                        trigger: false,
                    });
                }
                Handled::Done
            }
            // A trigger's whole state by its name (#2450), a building's by a cell (`0x04`, #2888).
            "set_trigger_state" => {
                if tags.0.is_none() {
                    return Handled::Unknown;
                }
                let word = trigger_state(&tags);
                if let (Some(word), Some(name), true) = (
                    word,
                    tags.texts("_01").first(),
                    tags.values("_04").is_empty(),
                ) {
                    self.states.push(ObjState {
                        name: name.to_ascii_lowercase(),
                        barred: Some(word & 0x8000 != 0),
                        open: Some(word & 1 != 0),
                        signal: false,
                        trigger: true,
                    });
                }
                if let (Some(word), Some((x, y, _))) =
                    (word, tags.spot("_04", &self.state.positions, self.spots))
                {
                    self.buildings.push(((x, y), word));
                }
                Handled::Done
            }
            // The hero's home: a `SetNPCState` of the tag `0x4D` naming the hero (`0x461540`,
            // `+0x2B9`), and a `StartPosition`, which teleports the hero in a game of one player
            // and copies its position into its home (45, `0x491B30`; #974); and its `0x8C` of a
            // number above 0, the butterflies' effect 31 of that art (`0x46217B`, #3023).
            "set_npc_state" => {
                let hero = tags
                    .texts("_01")
                    .last()
                    .is_some_and(|name| name.eq_ignore_ascii_case("hero"));
                // `0x8C` and `0x84` apply to the hero alone (docs/decisions/netscript.md,
                // "SetNPCState 0x84, 0x8C and 0x63 hero branches omitted").
                if hero
                    && let Some(&art) = tags.numbers("_8C").last()
                    && let Ok(art @ 1..) = u32::try_from(art)
                {
                    self.knock_outs.push(crate::knockouts::KnockOut {
                        creature: None,
                        art,
                    });
                }
                // `0x84 (v, s)`: the effect 23 of the value `v` for `s` seconds with no source,
                // both above 0; `(0, 0)` ends every effect 23 (`0x461D1F`–`0x461DBD`, #3444).
                if hero
                    && let Some(pair) = tags.tuples("_84").last()
                    && let [value, seconds, ..] = pair.as_slice()
                {
                    let bleeding = match (*value, *seconds) {
                        (0, 0) => Some(crate::effects::ScriptBleeding(None)),
                        (1.., 1..) => Some(crate::effects::ScriptBleeding(Some((
                            f32::from(u16::try_from(*value).unwrap_or(u16::MAX)),
                            f32::from(u16::try_from(*seconds).unwrap_or(u16::MAX)),
                        )))),
                        _ => None,
                    };
                    self.bleedings.extend(bleeding);
                }
                if hero
                    && let Some(home) = tags.tuples("_4D").last()
                    && let [x, y, rest @ ..] = home.as_slice()
                {
                    self.home = Some(Teleport {
                        cell: (*x, *y),
                        layer: rest
                            .first()
                            .and_then(|&l| u8::try_from(l).ok())
                            .unwrap_or(0),
                        heading: None,
                    });
                }
                Handled::Done
            }
            "start_position" => {
                if let [x, y, rest @ ..] = tags.numbers("_0B").as_slice() {
                    let spot = Teleport {
                        cell: (*x, *y),
                        layer: rest
                            .first()
                            .and_then(|&l| u8::try_from(l).ok())
                            .unwrap_or(0),
                        heading: None,
                    };
                    self.teleports.push(spot);
                    self.home = Some(spot);
                }
                Handled::Done
            }
            // The groups' changes and the removals, which `npcs` carries out (#1021).
            "set_group_state" | "del_npc" => Handled::Done,
            // A dialogue's window (#1028): a text replaces the window's, or with `0x7C` adds to
            // it (`0x80EAA0`); a button its label and function, five kept (`0x499BA0`); a sound
            // played as the window opens (`0x4A9730`).
            "text" => {
                if let Some(key) = tags.texts("_1E").first() {
                    if tags.values("_7C").is_empty() {
                        self.window.texts.clear();
                    }
                    self.window.texts.push((*key).to_owned());
                }
                Handled::Done
            }
            "set_button" => {
                if let [label, function, ..] = tags.texts("_01").as_slice()
                    && label.len() >= 2
                    && self.window.buttons.len() < BUTTONS
                {
                    self.window
                        .buttons
                        .push(((*label).to_owned(), (*function).to_owned()));
                }
                Handled::Done
            }
            // At once, but under the anim mode one of a second name, which waits its turn in that
            // one's queue (the kind 13), `npcs` making it at once where it finds none
            // (`0x4A8BB0`, #1890).
            "particles" => {
                let names = tags.texts("_01");
                let queued = self.mode.anim && names.get(1).is_some_and(|name| !name.is_empty());
                if !queued && let Some(particles) = Partikel::of(&names, &tags.numbers("_0B")) {
                    self.particles.push(particles);
                }
                Handled::Done
            }
            // At once as the line by name, outside the anim mode whatever its second name; under
            // it, a second name of the hero or of a creature waits its turn in that one's queue
            // (the kind 14), which `npcs` follows, playing the line at once where it finds none
            // (`0x4A9730`; #1826). Tag `0x16` (`0x4A97AD`) replaces any `0x01` name via
            // `0xAB4974`.
            "play_sound" => {
                let names = tags.texts("_01");
                if let Some(sound) = tags.texts("_16").last().or_else(|| names.first())
                    && !(self.mode.anim && names.get(1).is_some_and(|name| !name.is_empty()))
                {
                    self.window.sounds.push((*sound).to_owned());
                }
                Handled::Done
            }
            // A music by its name, crossfaded onto the peace stream or played once (`0x4ADAA0`,
            // `0x4ADD60`); `PlayMusic`'s first `0x0B` is unread and a second `0x0B` (absent in
            // release trees) sets `playMusic`'s cut flag (`0x4ADD24`).
            "play_music" | "play_jingle" => {
                if let Some(&music) = tags.texts("_01").first() {
                    let music = music.to_owned();
                    self.sounds.push(if name == "play_music" {
                        ScriptSound::Music(music)
                    } else {
                        ScriptSound::Jingle(music)
                    });
                }
                Handled::Done
            }
            // The control by its last number's low 16 bits, 0 without one (`0x4760C4`).
            "set_script_sound_controle" => {
                let on = tags
                    .numbers("_0B")
                    .last()
                    .is_some_and(|&on| on & 0xFFFF != 0);
                self.sounds.push(ScriptSound::Control(on));
                Handled::Done
            }
            // The speaker's dialogue taken away, and the function stopped (`0x477CA7`).
            "del_dlg" => {
                self.window.untalks = true;
                Handled::Answer(false)
            }
            "exit_dlg" => Handled::Done,
            // What is shown to the player: its mode, its first `0x0B`, and its text's name from
            // `0x01`, `0x1E`, `0x16` or `0x1D` (`0x4AE350`, `0x4AE3E2`–`0x4AE424`; #1033, #1946).
            "info_player" => {
                if let Some(&mode) = tags.numbers("_0B").first() {
                    let text = tags
                        .texts("_01")
                        .first()
                        .copied()
                        .or_else(|| tags.texts("_1E").first().copied())
                        .or_else(|| tags.texts("_16").first().copied())
                        .map(str::to_owned)
                        .or_else(|| tags.numbers("_1D").first().map(i32::to_string))
                        .unwrap_or_default();
                    self.infos.push((mode, text));
                }
                Handled::Done
            }
            // The extro, and nothing else (`0x475C3A`, #1946).
            "game_end" => {
                self.infos.push((GAME_END, String::new()));
                Handled::Done
            }
            // The game's time stood by 0 and let run by any other value, 1 without one, in the
            // record walker itself (`0x475D50`, #2425).
            "game_active" => {
                let value = tags.numbers("_0B").last().copied().unwrap_or(1);
                self.active = Some(value != 0);
                Handled::Done
            }
            // The hero's own talk of the named dialogue (`0x4A7760`, #1033).
            "popup" => {
                if let Some(dialogue) = tags.texts("_01").first() {
                    self.popups.push(Begins::Own((*dialogue).to_owned()));
                }
                Handled::Done
            }
            // A creature's talk with the hero, the creature taking the dialogue (`0x49DCF0`,
            // #1037): its first name the creature's, its second `HERO`; a record without both
            // names does nothing, nor a talk between two creatures, which no record asks.
            "npc_talk_to" => {
                if let ([creature, partner, ..], Some(dialogue)) =
                    (tags.texts("_01").as_slice(), tags.texts("_09").first())
                    && partner.eq_ignore_ascii_case("hero")
                {
                    self.popups.push(Begins::With {
                        creature: creature.to_ascii_lowercase(),
                        dialogue: (*dialogue).to_owned(),
                    });
                }
                Handled::Done
            }
            "set_hp" => {
                // Its last name and number, the number held to 0..100 (`0x48E280`).
                let name = tags
                    .texts("_01")
                    .last()
                    .filter(|name| !name.eq_ignore_ascii_case("hero"))
                    .map(|name| name.to_ascii_lowercase());
                if let Some(&share) = tags.numbers("_0B").last() {
                    self.healths.push(SetHealth {
                        name,
                        share: u32::try_from(share.clamp(0, 100)).unwrap_or(0),
                    });
                }
                Handled::Done
            }
            // The pairs of types of an area for its later `CreateNPC`s (`0x4ABB60`,
            // `0x4ABFE0`; #1063); its change of the creatures that exist is `npcs`' (#1064).
            "region_change" => {
                if let Some(record) = opensacred_scripts::record(name, effective)
                    && let netscript::Body::Operands(ops) = &record.body
                    && let Some(change) = quests::AreaChange::of(ops)
                {
                    self.state.area_types.add(
                        change.area,
                        &change.types,
                        change.word,
                        self.between,
                    );
                }
                Handled::Done
            }
            "teleporter" => {
                // Record 130 (`cInterpretSQW::Teleporter`, `0x4AE040`; docs/re/netscript.md,
                // "Quick-travel portals (`Teleporter`, `EE_USEPORTAL`)"): each `0x0B` ORs
                // `1u << (idx & 0x1F)` into hero `+0x578`, stops the hero, and opens
                // `DEFAULT_BUSYDLG` mode 5 (`0..14`) or mode 6 (`>= 14`) by the last `0x0B`.
                let mut bits = 0_u32;
                let mut last = -1_i32;
                for idx in tags.numbers("_0B") {
                    bits |= opensacred_rules::portals::unlock_bit(idx);
                    last = idx;
                }
                self.portals.push(crate::portals::Triggered {
                    bits,
                    mode: opensacred_rules::portals::mode_for(last),
                });
                Handled::Done
            }
            _ => Handled::Done,
        }
    }

    fn var(&mut self, name: &str) -> Option<i32> {
        self.state.variables.get(name)
    }

    fn may_run(&mut self, function: &str) -> bool {
        if let Some(quest) = quest_of(self.index, function)
            && self.state.quests.flags(quest) & quests::SET_UP == 0
        {
            bevy::log::debug!("scripts: {function} waits for its quest {quest}");
            return false;
        }
        true
    }

    fn begins(&mut self, function: &str) {
        self.between = false;
        self.running.push(quest_of(self.index, function));
        self.names.push(function.to_owned());
        self.ran.push(function.to_owned());
    }

    fn ends(&mut self) {
        self.between = true;
        self.running.pop();
        self.names.pop();
    }

    fn is_done(&self, done: &opensacred_scripts::Done) -> bool {
        self.state.done.contains(done)
    }

    fn mark_done(&mut self, done: opensacred_scripts::Done) {
        self.state.done.insert(done);
    }
}

/// Takes on the scripts' state that the load left as the play starts, inserting the `Send + Sync`
/// [`ScriptState`] resource and the main-thread [`ScriptVm`].
pub(crate) fn begin(world: &mut World) {
    let Some(mut started) = world.remove_resource::<Started>() else {
        return;
    };
    // The start script's talks and texts, as its run left them: every hero's start ends on the
    // `Popup` of `Pre_Tutorial`, the new game's first window (#1343).
    let (begins, infos) = (
        std::mem::take(&mut started.begins),
        std::mem::take(&mut started.infos),
    );
    if let Some(mut popups) = world.get_resource_mut::<Popups>() {
        popups.0 = begins;
    }
    if let Some(mut shown) = world.get_resource_mut::<Infos>() {
        shown.0 = infos;
    }
    world.insert_resource(HeroHome::default());
    match runtime(&started.assets, &started.tree, started.index.clone()) {
        Ok(runtime) => {
            let mut state = ScriptState::new(started);
            if let Some(pack) = world.get_resource::<crate::pickup::Pack>() {
                state.gold = pack.gold;
            }
            world.insert_resource(state);
            world.insert_non_send(ScriptVm::new(runtime));
        }
        Err(e) => bevy::log::warn!("scripts: {e:#}; the scripts do not run on"),
    }
}

/// Drops the scripts and queued script command resources of the game left.
fn end(world: &mut World) {
    world.remove_resource::<ScriptState>();
    world.remove_non_send::<ScriptVm>();
    world.insert_resource(Mode::default());
    world.insert_resource(ObjStates::default());
    world.insert_resource(BuildingStates::default());
    world.insert_resource(Healths::default());
    world.insert_resource(WorldRecords::default());
    world.insert_resource(HeroHome::default());
    world.insert_resource(Infos::default());
    world.insert_resource(Popups::default());
    world.insert_resource(Due::default());
}

/// A cell tested by the local hero's teleport (`0x522742`, message `0x45`), whose base trigger
/// runs as if stepped on.
#[derive(bevy::prelude::Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellTrigger {
    /// The global cell tested along the teleport line.
    pub cell: (i32, i32),
    /// The floor layer of the test.
    pub layer: u8,
}

/// Runs the base trigger of the hero's cell as the cell changes on its way, not by a teleport,
/// puts the hero where its functions teleport it, on its level (`Arrival::On`, as the command
/// `cell` does, as the scripts' `Teleport` puts a player), and hands on the rest of what they did.
/// Also runs base triggers sent for cells tested along a local hero's teleport (`CellTrigger`).
fn step_on(
    (state, vm): (Option<ResMut<ScriptState>>, Option<NonSend<ScriptVm>>),
    mut heroes: Query<(Entity, &mut Transform, &mut Body)>,
    mut queues: Queues,
    (npcs, minds, spots): (Option<Res<npcs::Npcs>>, Query<&Mind, Without<Dies>>, Spots),
    cell_triggers: Option<bevy::prelude::MessageReader<CellTrigger>>,
) {
    let (Some(mut state), Some(vm), Some(heights)) = (state, vm, spots.heights.as_deref()) else {
        return;
    };
    let Ok((hero_entity, mut transform, mut body)) = heroes.single_mut() else {
        return;
    };
    if let Some(mut triggers) = cell_triggers {
        let queued: Vec<CellTrigger> = triggers.read().copied().collect();
        if queued
            .iter()
            .any(|trigger| state.has_trigger(trigger.cell, trigger.layer))
        {
            state.living = living_groups(npcs.as_deref(), minds.iter());
            state.spots = spots.gather(Some((hero_entity, transform.translation, body.level())));
            for CellTrigger { cell, layer } in queued {
                if !state.has_trigger(cell, layer) {
                    continue;
                }
                let effects = state.step_on(&vm, cell, layer);
                put(&mut state, &effects.teleports, &mut transform, &mut body);
                queues.hand(effects);
            }
        }
    }
    let cell = paths::cell_of(transform.translation.x, transform.translation.z);
    let before = state.at.replace(cell);
    // A teleport onto a trigger's cell runs nothing (seen: the original's `cell` onto one called
    // no lookup of `0x6230C0`, which every step of a walk calls).
    if body.landing() || before.is_none_or(|before| before == cell) {
        return;
    }
    let layer = heights.floor(body.level()).map_or(0, |(_, floor)| floor);
    if !state.has_trigger(cell, layer) {
        return;
    }
    state.living = living_groups(npcs.as_deref(), minds.iter());
    state.spots = spots.gather(Some((hero_entity, transform.translation, body.level())));
    let effects = state.step_on(&vm, cell, layer);
    put(&mut state, &effects.teleports, &mut transform, &mut body);
    // Everything else its functions did, their `Popup`s and `InfoPlayer`s among it (#2421).
    queues.hand(effects);
}

/// Walks the regions as the hero's sector changes ([`ScriptState::walk`]), puts the hero where
/// their functions teleport it, and hands on the rest of what they did.
fn walk(
    (state, vm): (Option<ResMut<ScriptState>>, Option<NonSend<ScriptVm>>),
    streamer: Res<crate::sectors::Streamer>,
    mut heroes: Query<(Entity, &mut Transform, &mut Body)>,
    mut queues: Queues,
    (npcs, minds, spots): (Option<Res<npcs::Npcs>>, Query<&Mind, Without<Dies>>, Spots),
) {
    let (Some(mut state), Some(vm)) = (state, vm) else {
        return;
    };
    let Ok((hero_entity, mut transform, mut body)) = heroes.single_mut() else {
        return;
    };
    let sector = crate::music::sector_of(transform.translation.x, transform.translation.z);
    if state.sector == Some(sector) {
        return;
    }
    let region = quests::region(streamer.area(sector).unwrap_or(0));
    if !(state.sector.is_none() && state.resumed) {
        state.living = living_groups(npcs.as_deref(), minds.iter());
        state.spots = spots.gather(Some((hero_entity, transform.translation, body.level())));
    }
    let effects = state.walk(&vm, sector, region);
    put(&mut state, &effects.teleports, &mut transform, &mut body);
    queues.hand(effects);
}

/// Counts the clock's minutes on the timers, which run their functions as they are due, puts the
/// hero where they teleport it, and hands on the rest of what they did.
fn timers(
    (state, vm): (Option<ResMut<ScriptState>>, Option<NonSend<ScriptVm>>),
    clock: Option<Res<Clock>>,
    mut heroes: Query<(Entity, &mut Transform, &mut Body)>,
    mut queues: Queues,
    (npcs, minds, spots): (Option<Res<npcs::Npcs>>, Query<&Mind, Without<Dies>>, Spots),
) {
    let (Some(mut state), Some(vm), Some(clock)) = (state, vm, clock) else {
        return;
    };
    let minute = clock.minute();
    if state.minute == Some(minute) {
        return;
    }
    if state.has_due_timer(minute) {
        state.living = living_groups(npcs.as_deref(), minds.iter());
        let hero = heroes
            .iter()
            .next()
            .map(|(entity, at, body)| (entity, at.translation, body.level()));
        state.spots = spots.gather(hero);
    }
    let effects = state.clock(&vm, minute);
    if let Ok((_, mut transform, mut body)) = heroes.single_mut() {
        put(&mut state, &effects.teleports, &mut transform, &mut body);
    }
    // Everything else their functions did, their `Popup`s and `InfoPlayer`s among it (#2421).
    queues.hand(effects);
}

/// Runs the function `function` of the hero's tree as the scripts run one (`ScriptState::run`, the
/// command `script`), the hero put where it teleports it: a line of what it did, and one of each
/// timer, its id, its function and the minutes it has still to run.
/// Structured output of `script`, `quest`, `quests` and `vars` console commands.
pub struct ScriptOutcome {
    /// Human-readable console lines.
    pub lines: Vec<String>,
    /// JSON value for the remote protocol's `format: "json"`.
    pub json: serde_json::Value,
}

/// Runs `function` (the command `script`), returning text lines and structured JSON.
pub fn run_function_json(world: &mut World, function: &str) -> Result<ScriptOutcome, String> {
    let run = |state: &mut ScriptState, vm: &ScriptVm| {
        let Some(canonical) = state.canonical(function).map(str::to_owned) else {
            return Err(format!("no function {function} in {}", state.tree));
        };
        let (effects, outcome) = state.call(vm, &canonical, 0);
        let ran = outcome.is_some();
        let waiting_quest = state.quest_of(&canonical);
        let line = match (outcome, waiting_quest) {
            (Some(outcome), _) => format!("{canonical} ran: {outcome:?}"),
            (None, Some(quest)) => format!("{canonical} waits for its quest {quest}, not set up"),
            (None, None) => format!("{canonical} did not run"),
        };
        let meta = serde_json::json!({
            "function": canonical,
            "ran": ran,
            "waiting_quest": (!ran).then_some(waiting_quest).flatten(),
        });
        Ok((effects, line, meta))
    };
    carry_out_json(world, run)
}

/// Runs `function` (the command `script`) and returns text lines alone.
pub fn run_function(world: &mut World, function: &str) -> Result<Vec<String>, String> {
    Ok(run_function_json(world, function)?.lines)
}

/// Sets the quest `quest` up, triggers it, exits it or loses it, as its records do, its sections
/// run in turn (the command `quest`), returning text lines and structured JSON.
pub fn run_transition_json(
    world: &mut World,
    transition: Transition,
    quest: u32,
) -> Result<ScriptOutcome, String> {
    let run = |state: &mut ScriptState, vm: &ScriptVm| {
        let effects = state.transition(vm, transition, quest);
        let flags = state.state.quests.flags(quest);
        let in_log = state.state.quests.in_log(quest);
        let line = format!(
            "quest {quest}: flags {flags:#x}{}",
            if in_log { ", in the log" } else { "" }
        );
        let meta = serde_json::json!({
            "quest": quest,
            "flags": flags,
            "in_log": in_log,
        });
        Ok((effects, line, meta))
    };
    carry_out_json(world, run)
}

/// Lists every quest of the active script tree with its current flags, log membership and active
/// timers (the command `quests`).
pub fn quests_command(world: &mut World) -> Result<ScriptOutcome, String> {
    let Some(state) = world.get_resource::<ScriptState>() else {
        return Err("the scripts do not run".to_owned());
    };
    let held = state.quests_held();
    let mut ids: std::collections::BTreeSet<u32> = held.keys().copied().collect();
    ids.extend(state.state.quests.all_flags().map(|(quest, _)| quest));
    let standing: std::collections::HashMap<u32, quests::Standing> = state
        .state
        .quests
        .book()
        .iter()
        .map(|entry| (entry.quest, entry.standing))
        .collect();
    let mut lines = Vec::new();
    let mut quests_json = Vec::with_capacity(ids.len());
    for quest in ids {
        let flags = state.state.quests.flags(quest);
        let in_log = state.state.quests.in_log(quest);
        let losable = held.get(&quest).copied().unwrap_or(false);
        let set_up = flags & quests::SET_UP != 0;
        let entered = flags & quests::ENTERED != 0;
        let done = flags & quests::FINISHED != 0;
        let won = standing.get(&quest) == Some(&quests::Standing::Won);
        let lost = standing.get(&quest) == Some(&quests::Standing::Lost);
        let active = in_log && !done;
        if flags != 0 || in_log {
            lines.push(format!(
                "quest {quest}: flags {flags:#x}{}",
                if in_log { ", in the log" } else { "" }
            ));
        }
        quests_json.push(serde_json::json!({
            "quest": quest,
            "flags": flags,
            "set_up": set_up,
            "entered": entered,
            "active": active,
            "done": done,
            "won": won,
            "lost": lost,
            "in_log": in_log,
            "losable": losable,
        }));
    }
    let now = state.state.timers.minutes();
    let mut timers_json = Vec::new();
    for timer in state.state.timers.list() {
        let due = (timer.set + u64::try_from(timer.time).unwrap_or(0)).saturating_sub(now);
        lines.push(format!(
            "timer {} runs {} in {due} minutes",
            timer.id, timer.function
        ));
        timers_json.push(serde_json::json!({
            "id": timer.id,
            "function": timer.function,
            "due_minutes": due,
        }));
    }
    if lines.is_empty() {
        lines.push(format!(
            "{} quests in {} (none started)",
            quests_json.len(),
            state.tree
        ));
    }
    let json = serde_json::json!({
        "tree": state.tree,
        "minutes": now,
        "quests": quests_json,
        "timers": timers_json,
    });
    Ok(ScriptOutcome { lines, json })
}

/// Lists script variables, or queries one variable by `name` (the command `vars`).
pub fn vars_command(world: &mut World, name: Option<&str>) -> Result<ScriptOutcome, String> {
    let Some(state) = world.get_resource::<ScriptState>() else {
        return Err("the scripts do not run".to_owned());
    };
    if let Some(name) = name {
        let value = state.state.variables.get(name);
        let line = match value {
            Some(v) => format!("{name} = {v}"),
            None => format!("{name} is not set"),
        };
        let json = serde_json::json!({
            "name": name,
            "set": value.is_some(),
            "value": value,
        });
        return Ok(ScriptOutcome {
            lines: vec![line],
            json,
        });
    }
    let raw = serde_json::to_value(&state.state.variables)
        .map_err(|e| format!("reading script variables: {e}"))?;
    let map = raw.as_object().cloned().unwrap_or_default();
    let mut lines: Vec<String> = map.iter().map(|(k, v)| format!("{k} = {v}")).collect();
    if lines.is_empty() {
        lines.push("no script variables set".to_owned());
    }
    let json = serde_json::json!({ "variables": map });
    Ok(ScriptOutcome { lines, json })
}

/// Runs `run` on the scripts, the hero put where it teleports it and the objects' states handed
/// to `npcs`, returning both text lines and structured JSON.
fn carry_out_json(
    world: &mut World,
    run: impl FnOnce(
        &mut ScriptState,
        &ScriptVm,
    ) -> Result<(Effects, String, serde_json::Value), String>,
) -> Result<ScriptOutcome, String> {
    if !world.contains_resource::<ScriptState>() || world.get_non_send::<ScriptVm>().is_none() {
        return Err("the scripts do not run".to_owned());
    }
    let living = living_in(world);
    let spots = spots_in(world);
    let gold = world
        .get_resource::<crate::pickup::Pack>()
        .map(|pack| pack.gold);
    let (effects, first, mut meta, timers, timers_json) =
        world.resource_scope(|world, mut state: Mut<ScriptState>| {
            let vm = world.non_send::<ScriptVm>();
            state.living = living;
            state.spots = spots;
            if let Some(gold) = gold {
                state.gold = gold;
            }
            let (effects, first, meta) = run(&mut state, vm)?;
            let now = state.state.timers.minutes();
            let mut timers = Vec::new();
            let mut timers_json = Vec::new();
            for t in state.state.timers.list() {
                let due = (t.set + u64::try_from(t.time).unwrap_or(0)).saturating_sub(now);
                timers.push(format!(
                    "timer {} runs {} in {due} minutes",
                    t.id, t.function
                ));
                timers_json.push(serde_json::json!({
                    "id": t.id,
                    "function": t.function,
                    "due_minutes": due,
                }));
            }
            Ok::<_, String>((effects, first, meta, timers, timers_json))
        })?;
    let world_lines = hand_world(world, effects);
    let mut lines = vec![first.clone()];
    lines.extend(world_lines.iter().cloned());
    lines.extend(timers);
    if let Some(obj) = meta.as_object_mut() {
        obj.insert("result".to_owned(), serde_json::Value::String(first));
        obj.insert("world".to_owned(), serde_json::json!(world_lines));
        obj.insert("timers".to_owned(), serde_json::Value::Array(timers_json));
    }
    Ok(ScriptOutcome { lines, json: meta })
}

/// The scripts' groups that hold a living creature, of the world `world` ([`living_groups`]).
fn living_in(world: &mut World) -> HashSet<u32> {
    let mut minds = world.query_filtered::<&Mind, Without<Dies>>();
    let minds: Vec<Mind> = minds.iter(world).cloned().collect();
    living_groups(world.get_resource::<npcs::Npcs>(), minds.iter())
}

/// The current world cells and floors of `"hero"`, named creatures (`ScriptName`), and named
/// non-creature objects (`ObjectName`) for `CPOS:<name>` operands (`0x474222`, `0x474295`).
fn spots_in(world: &mut World) -> HashMap<String, (i32, i32, i32)> {
    let mut out = HashMap::new();
    let hero = {
        let mut heroes = world.query::<(Entity, &Transform, &Body)>();
        heroes
            .iter(world)
            .next()
            .map(|(entity, at, body)| (entity, at.translation, body.level()))
    };
    let floor_of = |world: &World, level| {
        world
            .get_resource::<Heights>()
            .and_then(|heights| heights.floor(level))
            .map_or(0, |(_, floor)| i32::from(floor))
    };
    if let Some((entity, pos, level)) = hero {
        let spot = match world.get_resource::<Heights>() {
            Some(heights) => {
                let crowd = world.get_resource::<crate::crowd::Crowd>();
                let pass = crate::hero::HeroPass::from_world(world, entity);
                let ((x, y), floor) =
                    crate::paths::about_hero((pass, pos, level), (heights, crowd), true);
                (x, y, floor)
            }
            None => {
                let (x, y) = paths::cell_of(pos.x, pos.z);
                (x, y, 0)
            }
        };
        out.insert("hero".to_owned(), spot);
    }
    let named_creatures: Vec<(
        String,
        bevy::prelude::Vec3,
        crate::terrain::Level,
        Option<i32>,
    )> = {
        let mut q = world.query::<(
            &ScriptName,
            &Transform,
            Option<&crate::crowd::InTheWay>,
            Option<&crate::buildings::Layered>,
        )>();
        q.iter(world)
            .map(|(name, at, way, layered)| {
                (
                    name.0.to_ascii_lowercase(),
                    at.translation,
                    way.and_then(|way| way.level),
                    layered.map(|layered| layered.layer),
                )
            })
            .collect()
    };
    for (name, pos, level, layer) in named_creatures {
        let (x, y) = paths::cell_of(pos.x, pos.z);
        let floor = layer.unwrap_or_else(|| floor_of(world, level));
        out.entry(name).or_insert((x, y, floor));
    }
    let named_objects: Vec<(
        String,
        bevy::prelude::Vec3,
        crate::terrain::Level,
        Option<i32>,
    )> = {
        let mut q = world.query::<(
            &npcs::ObjectName,
            Option<&Transform>,
            Option<&npcs::Object>,
            Option<&crate::buildings::Layered>,
        )>();
        q.iter(world)
            .filter_map(|(name, at, object, layered)| {
                let pos = at
                    .map(|at| at.translation)
                    .or_else(|| object.map(|object| object.at))?;
                Some((
                    name.0.to_ascii_lowercase(),
                    pos,
                    object.and_then(|object| object.level),
                    layered.map(|layered| layered.layer),
                ))
            })
            .collect()
    };
    for (name, pos, level, layer) in named_objects {
        let (x, y) = paths::cell_of(pos.x, pos.z);
        let floor = layer.unwrap_or_else(|| floor_of(world, level));
        out.entry(name).or_insert((x, y, floor));
    }
    out
}

/// Hands `effects` on to the modules that carry them out, the hero put where the last teleport
/// names: a line of the teleport, if any.
fn hand_world(world: &mut World, effects: Effects) -> Option<String> {
    let Effects {
        teleports,
        states,
        buildings,
        healths,
        records,
        home,
        infos,
        popups,
        sounds,
        remarks,
        given,
        random_items,
        won,
        window,
        particles,
        knock_outs,
        bleedings,
        groups,
        autosaves,
        active,
        portals,
        ..
    } = effects;
    world.write_message_batch(groups);
    if let Some(mut saves) = world.get_resource_mut::<crate::saves::AutoSaves>() {
        saves.0.extend(autosaves);
    }
    if let (Some(mut halt), Some(active)) = (world.get_resource_mut::<crate::pause::Halt>(), active)
    {
        halt.asked = Some(active);
    }
    if let Some(mut pending) = world.get_resource_mut::<crate::portals::Pending>() {
        pending.0.extend(portals);
    }
    world.write_message_batch(particles);
    world.write_message_batch(knock_outs);
    world.write_message_batch(bleedings);
    world.write_message_batch(window.sounds.into_iter().map(ScriptLine));
    world.write_message_batch(sounds);
    world.write_message_batch(remarks);
    world.write_message_batch(given.into_iter().map(crate::pickup::Given));
    world.write_message_batch((0..random_items).map(|_| crate::stashes::RandomItem));
    world.write_message_batch(won.into_iter().map(crate::rewards::QuestWon));
    world.resource_mut::<Infos>().0.extend(infos);
    world.resource_mut::<Popups>().0.extend(popups);
    world.resource_mut::<ObjStates>().0.extend(states);
    world.resource_mut::<BuildingStates>().0.extend(buildings);
    world.resource_mut::<Healths>().0.extend(healths);
    let (rewards, records) = hand_records(records);
    world.resource_mut::<WorldRecords>().0.extend(records);
    if let Some(mut owed) = world.get_resource_mut::<crate::rewards::Owed>() {
        owed.0.extend(rewards);
    }
    if let Some(spot) = home {
        world.resource_mut::<HeroHome>().0 = Some(spot);
    }
    // Lands on the teleport's cell (docs/decisions/netscript.md, "Hero's script teleports land on
    // their cell").
    let &Teleport {
        cell: (x, y),
        layer,
        heading,
    } = teleports.last()?;
    let mut heroes = world.query::<(&mut Transform, &mut Body)>();
    let mut trigger_finale = false;
    let line = heroes
        .iter_mut(world)
        .next()
        .map(|(mut transform, mut body)| {
            body.put(
                &mut transform,
                iso::ground(x as f32 + 0.5, y as f32 + 0.5),
                Arrival::On(Some(layer)),
            );
            trigger_finale = body.take_finale_shaddar();
            // Turned to the record's heading, as `put` turns it (#1372).
            if let Some(degrees) = heading {
                transform.rotation = crate::hero::facing(crate::npcs::heading(f32::from(degrees)));
            }
            format!("the hero teleports to {x},{y} on layer {layer}, turned to {heading:?}")
        });
    if trigger_finale {
        crate::npcs::ensure_finale_shaddar(world);
    }
    if let Some(mut state) = world.get_resource_mut::<ScriptState>() {
        state.at = Some((x, y));
    }
    line
}

/// Runs the dialogue `dialogue`'s function for a talk (#1028, [`ScriptState::talk_as`]), with
/// `speaker` as `DLGNPC` (`+0x75C0`, `0x465590`), what it did to the world carried out: its
/// window's contents, none where the scripts do not run or have no such function.
pub fn speak(world: &mut World, dialogue: &str, speaker: Option<&str>) -> Option<Window> {
    if !world.contains_resource::<ScriptState>() || world.get_non_send::<ScriptVm>().is_none() {
        return None;
    }
    let living = living_in(world);
    let spots = spots_in(world);
    let gold = world
        .get_resource::<crate::pickup::Pack>()
        .map(|pack| pack.gold);
    let effects = world.resource_scope(|world, mut state: Mut<ScriptState>| {
        let vm = world.non_send::<ScriptVm>();
        state.living = living;
        state.spots = spots;
        if let Some(gold) = gold {
            state.gold = gold;
        }
        state.talk_as(vm, dialogue, speaker)
    })?;
    // Its sounds play as its window opens (`talk`).
    let mut effects = effects;
    let window = std::mem::take(&mut effects.window);
    hand_world(world, effects);
    Some(window)
}

/// Runs a dialogue's button's function `function`, found by its name case aside, with no
/// creature (`0x499DA0`, `0x46BA90(index, 0, 0)`; #1028), what it did to the world carried out.
pub fn answer(world: &mut World, function: &str) {
    if !world.contains_resource::<ScriptState>() || world.get_non_send::<ScriptVm>().is_none() {
        return;
    }
    let living = living_in(world);
    let spots = spots_in(world);
    let gold = world
        .get_resource::<crate::pickup::Pack>()
        .map(|pack| pack.gold);
    let effects = world.resource_scope(|world, mut state: Mut<ScriptState>| {
        let vm = world.non_send::<ScriptVm>();
        state.living = living;
        state.spots = spots;
        if let Some(gold) = gold {
            state.gold = gold;
        }
        state.answer(vm, function)
    });
    hand_world(world, effects);
}

/// The records that a run of the scripts handed on, parted: the rewards' (`rewards::owed`), and
/// the world's.
fn hand_records(records: Vec<Record>) -> (Vec<Record>, Vec<Record>) {
    records.into_iter().partition(crate::rewards::owed)
}

/// The queues that hand what the scripts did to the world on to the modules that carry it out:
/// the objects' states, the healths, the records of the world and the rewards', and the hero's
/// home.
#[derive(SystemParam)]
struct Queues<'w> {
    states: ResMut<'w, ObjStates>,
    buildings: ResMut<'w, BuildingStates>,
    healths: ResMut<'w, Healths>,
    world: ResMut<'w, WorldRecords>,
    owed: Option<ResMut<'w, crate::rewards::Owed>>,
    home: ResMut<'w, HeroHome>,
    infos: ResMut<'w, Infos>,
    popups: ResMut<'w, Popups>,
    sounds: MessageWriter<'w, ScriptSound>,
    lines: MessageWriter<'w, ScriptLine>,
    remarks: MessageWriter<'w, Remark>,
    given: MessageWriter<'w, crate::pickup::Given>,
    random_items: MessageWriter<'w, crate::stashes::RandomItem>,
    particles: MessageWriter<'w, Partikel>,
    knock_outs: MessageWriter<'w, crate::knockouts::KnockOut>,
    bleedings: MessageWriter<'w, crate::effects::ScriptBleeding>,
    groups: MessageWriter<'w, crate::compass::GroupAsked>,
    won: MessageWriter<'w, crate::rewards::QuestWon>,
    autosaves: Option<ResMut<'w, crate::saves::AutoSaves>>,
    halt: Option<ResMut<'w, crate::pause::Halt>>,
    portals: Option<ResMut<'w, crate::portals::Pending>>,
}

impl Queues<'_> {
    /// Hands `effects` on, but the hero's teleports, which the caller carries out.
    fn hand(&mut self, effects: Effects) {
        self.states.0.extend(effects.states);
        self.buildings.0.extend(effects.buildings);
        self.healths.0.extend(effects.healths);
        let (rewards, records) = hand_records(effects.records);
        self.world.0.extend(records);
        if let Some(owed) = self.owed.as_deref_mut() {
            owed.0.extend(rewards);
        }
        if let Some(spot) = effects.home {
            self.home.0 = Some(spot);
        }
        self.infos.0.extend(effects.infos);
        self.popups.0.extend(effects.popups);
        self.lines
            .write_batch(effects.window.sounds.into_iter().map(ScriptLine));
        self.sounds.write_batch(effects.sounds);
        self.remarks.write_batch(effects.remarks);
        self.given
            .write_batch(effects.given.into_iter().map(crate::pickup::Given));
        self.random_items
            .write_batch((0..effects.random_items).map(|_| crate::stashes::RandomItem));
        self.particles.write_batch(effects.particles);
        self.knock_outs.write_batch(effects.knock_outs);
        self.bleedings.write_batch(effects.bleedings);
        self.groups.write_batch(effects.groups);
        self.won
            .write_batch(effects.won.into_iter().map(crate::rewards::QuestWon));
        if let Some(saves) = self.autosaves.as_mut() {
            saves.0.extend(effects.autosaves);
        }
        if let (Some(halt), Some(active)) = (self.halt.as_mut(), effects.active) {
            halt.asked = Some(active);
        }
        if let Some(pending) = self.portals.as_mut() {
            pending.0.extend(effects.portals);
        }
    }
}

/// The info lines of the counts of `SetOnKill` and `SetOnCollect` (`0x4AA630`, `0x4AAAE0`;
/// docs/re/netscript.md, "`SetGroupState`, `DelNPC`, `SetOnKill` and `SetOnCollect`", #3448):
/// pushed to [`Infos`] under a negative synthetic mode ([`COUNT_MODE`]) because no `InfoPlayer`
/// uses a negative mode and the original's event `0xB` of `+0xC` `0x80000003` / `(0xB, 0x10, 3)`
/// shows the text silently without playing `UI_CLICK01`; the end's of the text 17631 for the kills
/// and 17643 for the items, and the key by which a count that goes on asks its line
/// ([`count_line`]).
pub(crate) const COUNT_MODE: i32 = -3;
const KILLS_DONE: &str = "res:17631";
const ITEMS_DONE: &str = "res:17643";
const COUNT_KEY: &str = "count:";

/// The key of the line of a count that goes on, of the type `kind`, `counted` of `asked`.
fn count_key(kind: u32, counted: u32, asked: u32) -> String {
    format!("{COUNT_KEY}{kind}:{counted}:{asked}")
}

/// The line that a count's key asks ([`count_key`]): `%s:%d %s %d` (`0x94F6D8`), the type's name,
/// a colon and the count done, the text `COUNT_MIDDLE` and the count asked, of the texts
/// `texts`; none for another key or a type of no name.
pub(crate) fn count_line(key: &str, texts: &crate::lines::Texts) -> Option<String> {
    let rest = key.strip_prefix(COUNT_KEY)?;
    let mut parts = rest.split(':');
    let (kind, counted, asked) = (parts.next()?, parts.next()?, parts.next()?);
    let name = texts.named(kind)?;
    let middle = texts.named("COUNT_MIDDLE").unwrap_or("of");
    Some(format!("{name}:{counted} {middle} {asked}"))
}

/// The scripts' groups that hold a living creature, wherever it stands (`GroupIsDead`,
/// `0x48C860`): the world's creatures alive, but the raised dead (`+0x1F4` bit `0x2000000`), and
/// those that live away from it (`npcs::Npcs::living_groups`); `groups::prune` trims each asked
/// group's list and clears the removed members' group (`0x48CAE8`, `0x48CB10`).
fn living_groups<'a>(
    npcs: Option<&npcs::Npcs>,
    minds: impl Iterator<Item = &'a Mind>,
) -> HashSet<u32> {
    let mut living = npcs.map(npcs::Npcs::living_groups).unwrap_or_default();
    living.extend(
        minds
            .filter(|mind| mind.flags & crate::followers::RAISED == 0)
            .filter_map(|mind| mind.group),
    );
    living
}

/// The scripts' names of the creatures that `0x40` finds with the hero (`0x4987B0`, #2440): of
/// `followers`, each one's master and name, those whose master is `hero` (its list `+0x39C`),
/// and its own horse's name, `horse` (`+0x570`, `0x55C630`).
fn party_of<'a>(
    hero: Entity,
    followers: impl Iterator<Item = (Entity, &'a str)>,
    horse: Option<&str>,
) -> HashSet<String> {
    followers
        .filter(|&(master, _)| master == hero)
        .map(|(_, name)| name)
        .chain(horse)
        .map(str::to_lowercase)
        .collect()
}

/// Takes the hero's followers and horse for the scripts' `0x40` when followers, their names,
/// deaths, or owned horse change ([`party_of`]).
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "a Bevy system takes its change-detection queries and removal readers as arguments"
)]
fn party(
    state: Option<ResMut<ScriptState>>,
    heroes: Query<Entity, With<Body>>,
    followers: Query<(&crate::followers::Follower, &ScriptName), Without<Dies>>,
    names: Query<&ScriptName>,
    owned: Option<Res<crate::riding::Owned>>,
    changed: Query<
        (),
        Or<(
            Changed<crate::followers::Follower>,
            Changed<ScriptName>,
            Added<Dies>,
        )>,
    >,
    (mut dropped_followers, mut dropped_names, mut dropped_dies): (
        RemovedComponents<crate::followers::Follower>,
        RemovedComponents<ScriptName>,
        RemovedComponents<Dies>,
    ),
    mut seen_hero: Local<Option<Entity>>,
) {
    let (Some(mut state), Ok(hero)) = (state, heroes.single()) else {
        *seen_hero = None;
        return;
    };
    let dirty = *seen_hero != Some(hero)
        || !changed.is_empty()
        || dropped_followers.read().next().is_some()
        || dropped_names.read().next().is_some()
        || dropped_dies.read().next().is_some()
        || owned.as_ref().is_some_and(|owned| owned.is_changed());
    if !dirty {
        return;
    }
    *seen_hero = Some(hero);
    let horse = owned
        .and_then(|owned| owned.0)
        .and_then(|horse| names.get(horse).ok());
    let party = party_of(
        hero,
        followers
            .iter()
            .map(|(follower, name)| (follower.master, name.0.as_str())),
        horse.map(|name| name.0.as_str()),
    );
    if state.party != party {
        state.party = party;
    }
}

/// Takes the script names of the items that the hero carries for `0x3A`
/// (`pickup::Pack::carried_names`, #3147, #3217) and the hero's gold for `0x93`
/// ([`WorldFacts::gold`]) whenever the pack or weapon sets change.
fn carried(
    state: Option<ResMut<ScriptState>>,
    pack: Option<Res<crate::pickup::Pack>>,
    sets: Option<Res<crate::sets::WeaponSets>>,
    mut initialized: Local<bool>,
) {
    let (Some(mut state), Some(pack)) = (state, pack) else {
        *initialized = false;
        return;
    };
    if *initialized && !pack.is_changed() && !sets.as_ref().is_some_and(|sets| sets.is_changed()) {
        return;
    }
    *initialized = true;
    let carried = pack.carried_names(sets.as_deref());
    if state.carried != carried {
        state.carried = carried;
    }
    if state.gold != pack.gold {
        state.gold = pack.gold;
    }
}

/// Syncs the lower-cased names of locked objects (`npcs::Npcs::locked_objects`) onto
/// [`ScriptState`] for `IF` test `0x81` (`IsLocked`, `0x4987B0`) whenever `npcs` or live
/// [`npcs::ObjectName`] entities change.
fn locked_objects(
    state: Option<ResMut<ScriptState>>,
    npcs: Option<Res<npcs::Npcs>>,
    objects: Query<&npcs::ObjectName>,
    changed_objects: Query<(), Changed<npcs::ObjectName>>,
    mut dropped_objects: RemovedComponents<npcs::ObjectName>,
    mut initialized: Local<bool>,
) {
    let (Some(mut state), Some(npcs)) = (state, npcs) else {
        *initialized = false;
        return;
    };
    let dirty = !*initialized
        || npcs.is_changed()
        || !changed_objects.is_empty()
        || dropped_objects.read().next().is_some();
    if !dirty {
        return;
    }
    *initialized = true;
    let locked = npcs.locked_objects(objects.iter().map(|name| name.0.as_str()));
    if state.locked_objects != locked {
        state.locked_objects = locked;
    }
}

/// Gathers the cells and floors of `"hero"`, named creatures (`ScriptName`), and named
/// non-creature objects (`ObjectName`) for `CPOS:<name>` operands (`0x474222`, `0x474295`) on
/// demand right before a script runs, instead of rebuilding the map every frame in `PreUpdate`.
#[derive(bevy::ecs::system::SystemParam)]
struct Spots<'w, 's> {
    heights: Option<Res<'w, Heights>>,
    crowd: Option<Res<'w, crate::crowd::Crowd>>,
    passes: crate::hero::HeroPasses<'w, 's>,
    #[expect(
        clippy::type_complexity,
        reason = "a SystemParam query carries its component tuple and disjoint filter"
    )]
    creatures: Query<
        'w,
        's,
        (
            &'static ScriptName,
            &'static Transform,
            Option<&'static crate::crowd::InTheWay>,
            Option<&'static crate::buildings::Layered>,
        ),
        Without<Body>,
    >,
    #[expect(
        clippy::type_complexity,
        reason = "a SystemParam query carries its component tuple and disjoint filter"
    )]
    objects: Query<
        'w,
        's,
        (
            &'static npcs::ObjectName,
            Option<&'static Transform>,
            Option<&'static npcs::Object>,
            Option<&'static crate::buildings::Layered>,
        ),
        Without<Body>,
    >,
}

impl Spots<'_, '_> {
    /// Collects the live `CPOS:<name>` table for a script invocation.
    fn gather(
        &self,
        hero: Option<(Entity, Vec3, crate::terrain::Level)>,
    ) -> HashMap<String, (i32, i32, i32)> {
        let floor_of = |level| {
            self.heights
                .as_deref()
                .and_then(|heights| heights.floor(level))
                .map_or(0, |(_, floor)| i32::from(floor))
        };
        let mut next = HashMap::new();
        if let Some((entity, translation, level)) = hero {
            let spot = match self.heights.as_deref() {
                Some(heights) => {
                    let ((x, y), floor) = crate::paths::about_hero(
                        (self.passes.of(entity), translation, level),
                        (heights, self.crowd.as_deref()),
                        true,
                    );
                    (x, y, floor)
                }
                None => {
                    let (x, y) = paths::cell_of(translation.x, translation.z);
                    (x, y, 0)
                }
            };
            next.insert("hero".to_owned(), spot);
        }
        for (name, at, way, layered) in &self.creatures {
            let (x, y) = paths::cell_of(at.translation.x, at.translation.z);
            let floor = layered
                .map(|layered| layered.layer)
                .unwrap_or_else(|| floor_of(way.and_then(|way| way.level)));
            next.entry(name.0.to_ascii_lowercase())
                .or_insert((x, y, floor));
        }
        for (name, at, object, layered) in &self.objects {
            let Some(pos) = at
                .map(|at| at.translation)
                .or_else(|| object.map(|object| object.at))
            else {
                continue;
            };
            let (x, y) = paths::cell_of(pos.x, pos.z);
            let floor = layered
                .map(|layered| layered.layer)
                .unwrap_or_else(|| floor_of(object.and_then(|object| object.level)));
            next.entry(name.0.to_ascii_lowercase())
                .or_insert((x, y, floor));
        }
        next
    }
}

/// Runs the death's function of each creature that dies (the AI's state 9, `0x53E7C0`, and the
/// death's event at `0x52F769`; #656): `SetOnKill` counts first for killed non-rising creatures
/// (`0x534795`, `0x52F453`), then the first of its death functions that is no item's runs
/// ([`quests::DeathFunctions::take`], including class-5 rising undead on their first death,
/// `0x533BAC`, `0x53E915`), the hero put where it teleports it. A creature whose function leaves
/// `⌊most · share / 100⌋ > 0` (`0x53E93C`) rises through `0x53E460(1)`: effects 23, 30 and 31 are
/// cleared (`effects::Effects::rise`), health refills to 100%, its AI and actions are reset to
/// idle (`Mind::stop`, clearing walk, strike, shot wait, and cast), `Dies` and `undead::Rises` are
/// removed, and its `SetHealth` entries are consumed so `npcs::script_healths` does not replay
/// them.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn deaths(
    mut commands: Commands,
    (state, vm): (Option<ResMut<ScriptState>>, Option<NonSend<ScriptVm>>),
    mut dying: Query<
        (
            Entity,
            Option<&mut OnDeath>,
            Option<&ScriptName>,
            &mut Health,
            &Dies,
            Option<&mut Mind>,
            Option<&mut crate::effects::Effects>,
        ),
        (Added<Dies>, Without<Body>),
    >,
    mut heroes: Query<(Entity, &mut Transform, &mut Body), With<Body>>,
    mut queues: Queues,
    (npcs, minds, spots): (Option<Res<npcs::Npcs>>, Query<&Mind, Without<Dies>>, Spots),
) {
    let (Some(mut state), Some(vm)) = (state, vm) else {
        return;
    };
    let mut taken = false;
    for (entity, on_death, name, mut health, dies, mind, creature_effects) in &mut dying {
        // A body put back lying (#2457) died before.
        if dies.fallen {
            continue;
        }
        if !taken {
            state.living = living_groups(npcs.as_deref(), minds.iter());
            let hero = heroes
                .iter()
                .next()
                .map(|(entity, at, body)| (entity, at.translation, body.level()));
            state.spots = spots.gather(hero);
            taken = true;
        }
        // `SetOnKill` runs before the death function (`0x534795`, `0x52F453`) whenever the
        // creature was killed and is not a class-5 rising undead (`0x5337AB`), even if the death
        // function lifts it.
        let mut effects = match mind.as_deref().filter(|_| dies.killed && !dies.rises) {
            Some(mind) => state.kill(&vm, mind.creature),
            None => Effects::default(),
        };
        if let Some(function) = on_death.and_then(|mut on_death| on_death.0.take()) {
            bevy::log::info!(
                "scripts: {} dies and runs {function}",
                name.map_or("a creature", |name| name.0.as_str())
            );
            let mut death = state.run_named(&vm, &function);
            // The last `SetHP` of its own name decides whether it rises (`0x53E93C`).
            let rises = name
                .and_then(|name| {
                    death
                        .healths
                        .iter()
                        .rev()
                        .find(|set| set.name.as_deref() == Some(name.0.as_str()))
                })
                .is_some_and(|set| u64::from(health.most) * u64::from(set.share) / 100 > 0);
            // Consume all `SetHP` entries targeting this dying creature so `script_healths` does
            // not replay them (overwriting the 100% refill or re-killing a low-health creature).
            if let Some(name) = name {
                death
                    .healths
                    .retain(|set| set.name.as_deref() != Some(name.0.as_str()));
            }
            if rises {
                health.current = health.most;
                if let Some(mut creature_effects) = creature_effects {
                    creature_effects.rise();
                }
                if let Some(mut mind) = mind {
                    mind.stop();
                }
                commands.entity(entity).remove::<(
                    Dies,
                    crate::undead::Rises,
                    crate::npcs::Walk,
                    crate::npcs::Strikes,
                    crate::npcs::ShotEnded,
                    crate::npcs::StrikeEnded,
                    crate::creature_casts::Casting,
                )>();
                commands.trigger(crate::blood_stains::Wash(entity));
                bevy::log::info!(
                    "scripts: {} rises at {}/{}",
                    name.map_or("a creature", |name| name.0.as_str()),
                    health.current,
                    health.most
                );
            }
            effects.extend(death);
        }
        if let Ok((_, mut transform, mut body)) = heroes.single_mut() {
            put(&mut state, &effects.teleports, &mut transform, &mut body);
        }
        queues.hand(effects);
    }
}

/// Counts each item that `pickup` claimed for `SetOnCollect` (`0x4AAAE0`, `0x558175`; #1021),
/// records it in the hero's main quest items list (`0x5D8280`), and runs any `Take:` function
/// (`0x4A71F0`) afterward.
fn collect(
    (mut state, vm): (Option<ResMut<ScriptState>>, Option<NonSend<ScriptVm>>),
    mut taken: MessageReader<crate::pickup::TakenForCollect>,
    mut heroes: Query<(Entity, &mut Transform, &mut Body)>,
    mut queues: Queues,
    (npcs, minds, spots): (Option<Res<npcs::Npcs>>, Query<&Mind, Without<Dies>>, Spots),
) {
    let (Some(state), Some(vm)) = (state.as_deref_mut(), vm) else {
        return;
    };
    let mut ran = false;
    for crate::pickup::TakenForCollect { item, name, take } in taken.read() {
        ran = true;
        state.living = living_groups(npcs.as_deref(), minds.iter());
        let hero = heroes
            .iter()
            .next()
            .map(|(entity, at, body)| (entity, at.translation, body.level()));
        state.spots = spots.gather(hero);
        let mut effects = state.collect(&vm, *item).unwrap_or_default();
        // Into the list by its script name's key, else `"-1"` so `quest_book` resolves its type's
        // name and description without triggering key 0's lockup (`QuestItems::add`, `0x5D8280`).
        let key = name.as_deref().unwrap_or("-1");
        let added = state.state.items.add(*item, key);
        bevy::log::debug!(
            "scripts: collected {item} of the key {key} into the hero's list: {added}"
        );
        if let Some(take) = take {
            bevy::log::info!("scripts: the hero collects {item} and runs {take}");
            effects.extend(state.run_named(&vm, take));
        }
        if let Ok((_, mut transform, mut body)) = heroes.single_mut() {
            put(state, &effects.teleports, &mut transform, &mut body);
        }
        queues.hand(effects);
    }
    if ran {
        state.pending_collect = None;
    }
}

/// Runs the taking's function of each quest's item that the scripts laid and the hero took
/// (`Take:`, `0x4A71F0`, `0x46BF40`; docs/re/items.md, "What becomes of the item (`0x558080`)",
/// #1256), without invoking `SetOnCollect` (`0x4AAAE0`, which belongs to branch 1's [`collect`]),
/// the hero put where it teleports it.
fn take_for_quest(
    (mut state, vm): (Option<ResMut<ScriptState>>, Option<NonSend<ScriptVm>>),
    mut taken: MessageReader<crate::pickup::TakenForQuest>,
    mut heroes: Query<(Entity, &mut Transform, &mut Body)>,
    mut queues: Queues,
    (npcs, minds, spots): (Option<Res<npcs::Npcs>>, Query<&Mind, Without<Dies>>, Spots),
) {
    let (Some(state), Some(vm)) = (state.as_deref_mut(), vm) else {
        return;
    };
    for crate::pickup::TakenForQuest {
        item, take, name, ..
    } in taken.read()
    {
        // Into the list by its script name's key, else `"-1"` so `quest_book` resolves its type's
        // name and description without triggering key 0's lockup (`QuestItems::add`, `0x5D8280`).
        let key = name.as_deref().unwrap_or("-1");
        let added = state.state.items.add(*item, key);
        bevy::log::debug!("scripts: {item} of the key {key} into the hero's list: {added}");
        state.living = living_groups(npcs.as_deref(), minds.iter());
        let hero = heroes
            .iter()
            .next()
            .map(|(entity, at, body)| (entity, at.translation, body.level()));
        state.spots = spots.gather(hero);
        let mut effects = Effects::default();
        if let Some(take) = take {
            bevy::log::info!("scripts: the hero takes {item} and runs {take}");
            effects.extend(state.run_named(&vm, take));
        }
        if let Ok((_, mut transform, mut body)) = heroes.single_mut() {
            put(state, &effects.teleports, &mut transform, &mut body);
        }
        queues.hand(effects);
    }
}

/// Runs the taking's function of each item, no quest's, that the scripts laid and the hero
/// took (`Take:`, `0x558080`, `0x46BF40`; #2891), the hero put where they teleport it: quest
/// 10254's note makes its giver so.
fn take_items(
    (mut state, vm): (Option<ResMut<ScriptState>>, Option<NonSend<ScriptVm>>),
    mut taken: MessageReader<crate::pickup::TakenToRun>,
    mut heroes: Query<(Entity, &mut Transform, &mut Body)>,
    mut queues: Queues,
    (npcs, minds, spots): (Option<Res<npcs::Npcs>>, Query<&Mind, Without<Dies>>, Spots),
) {
    let (Some(state), Some(vm)) = (state.as_deref_mut(), vm) else {
        return;
    };
    for crate::pickup::TakenToRun(take) in taken.read() {
        bevy::log::info!("scripts: the hero takes an item and runs {take}");
        state.living = living_groups(npcs.as_deref(), minds.iter());
        let hero = heroes
            .iter()
            .next()
            .map(|(entity, at, body)| (entity, at.translation, body.level()));
        state.spots = spots.gather(hero);
        let effects = state.run_named(&vm, take);
        if let Ok((_, mut transform, mut body)) = heroes.single_mut() {
            put(state, &effects.teleports, &mut transform, &mut body);
        }
        queues.hand(effects);
    }
}

/// Runs the `Use:` function of each item that the hero used from the backpack (`0x46BF40`,
/// #1272), the hero put where they teleport it.
fn use_items(
    (mut state, vm): (Option<ResMut<ScriptState>>, Option<NonSend<ScriptVm>>),
    mut used: MessageReader<crate::runes::Used>,
    mut heroes: Query<(Entity, &mut Transform, &mut Body)>,
    mut queues: Queues,
    (npcs, minds, spots): (Option<Res<npcs::Npcs>>, Query<&Mind, Without<Dies>>, Spots),
) {
    let (Some(state), Some(vm)) = (state.as_deref_mut(), vm) else {
        return;
    };
    for crate::runes::Used(function) in used.read() {
        bevy::log::info!("scripts: the hero uses an item, which runs {function}");
        state.living = living_groups(npcs.as_deref(), minds.iter());
        let hero = heroes
            .iter()
            .next()
            .map(|(entity, at, body)| (entity, at.translation, body.level()));
        state.spots = spots.gather(hero);
        let effects = state.run_named(&vm, function);
        if let Ok((_, mut transform, mut body)) = heroes.single_mut() {
            put(state, &effects.teleports, &mut transform, &mut body);
        }
        queues.hand(effects);
    }
}

/// Runs the functions whose turns came in their creatures' queues (#1278), each found by its
/// name as the scripts run one, its records handed to the world.
fn run_due(world: &mut World) {
    let due = std::mem::take(&mut world.resource_mut::<Due>().0);
    for function in due {
        let run = |state: &mut ScriptState, vm: &ScriptVm| {
            let effects = state.run_named(vm, &function);
            Ok((
                effects,
                format!("{function} ran at its turn"),
                serde_json::Value::Null,
            ))
        };
        match carry_out_json(world, run) {
            Ok(outcome) => bevy::log::info!("scripts: {}", outcome.lines.join("; ")),
            Err(e) => bevy::log::warn!("scripts: {function} at its turn: {e}"),
        }
    }
}

/// Puts the hero where the last of `teleports` names, on its level, turned to its heading where
/// it gives one (`0x44DDC0`, #1372; docs/decisions/netscript.md, "Hero's script teleports land on
/// their cell").
fn put(
    state: &mut ScriptState,
    teleports: &[Teleport],
    transform: &mut Transform,
    body: &mut Body,
) {
    if let Some(&Teleport {
        cell: (x, y),
        layer,
        heading,
    }) = teleports.last()
    {
        bevy::log::info!(
            "scripts: the hero teleports to {x},{y} on layer {layer}, turned to {heading:?}"
        );
        body.put(
            transform,
            iso::ground(x as f32 + 0.5, y as f32 + 0.5),
            Arrival::On(Some(layer)),
        );
        if let Some(degrees) = heading {
            transform.rotation = crate::hero::facing(crate::npcs::heading(f32::from(degrees)));
        }
        state.at = Some((x, y));
    }
}

/// The scripts through the play.
pub struct ScriptsPlugin;

impl Plugin for ScriptsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ObjStates>()
            .init_resource::<BuildingStates>()
            .init_resource::<Healths>()
            .init_resource::<WorldRecords>()
            .init_resource::<HeroHome>()
            .init_resource::<Infos>()
            .init_resource::<Popups>()
            .init_resource::<Due>()
            .add_message::<ScriptSound>()
            .add_message::<ScriptLine>()
            .add_message::<Partikel>()
            .add_message::<CellTrigger>()
            .add_message::<crate::knockouts::KnockOut>()
            .add_message::<crate::effects::ScriptBleeding>()
            .add_message::<crate::compass::GroupAsked>()
            .add_message::<Remark>()
            .add_message::<crate::pickup::Given>()
            .add_message::<crate::stashes::RandomItem>()
            .add_message::<crate::rewards::QuestWon>()
            .add_systems(OnEnter(AppState::InGame), begin)
            .add_systems(OnExit(AppState::InGame), end)
            .init_resource::<Mode>()
            .add_message::<CinemaFlag>()
            .configure_sets(Update, crate::frame::OnWorld.run_if(no_cinema))
            .add_systems(PostUpdate, hold_mode)
            .add_systems(PreUpdate, (party, carried, locked_objects))
            .add_systems(
                Update,
                run_due
                    .after(Step::Npcs)
                    .in_set(Playing)
                    .run_if(|due: Res<Due>| !due.0.is_empty()),
            )
            .add_systems(
                Update,
                (step_on, walk, timers)
                    .chain()
                    .in_set(Steps)
                    .after(Step::HeroMove)
                    // A teleport's place comes in whole in its frame (#1650).
                    .before(Step::Sectors)
                    .in_set(Playing)
                    .in_set(Unpaused),
            )
            .add_systems(
                Update,
                deaths
                    .after(crate::fight::resolve)
                    .after(crate::fight::die_suddenly)
                    .after(npcs::script_healths)
                    .before(npcs::die)
                    .in_set(Playing),
            )
            .add_systems(
                Update,
                (collect, take_for_quest, take_items, use_items)
                    .chain()
                    .after(crate::pickup::picking)
                    .after(crate::pickup::collect)
                    .in_set(Playing)
                    .in_set(Unpaused),
            );
    }
}

pub(crate) use opensacred_rules::quests::eval::QUEST_BITS;
use opensacred_rules::quests::eval::{
    Condition, OpcodeContext, Tags, WorldFacts, apply_state_opcode, auto_save_number, expand,
    expanded_tags, region_entries, trigger_state,
};

#[cfg(test)]
pub(crate) use tests::{insert_test_scripts, scripts_of, scripts_of_index};

#[cfg(test)]
mod tests;
