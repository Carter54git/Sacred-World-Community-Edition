//! The game's commands (docs/10 §6): one set that scripts, the console and the remote protocol run
//! alike, each giving lines of output or an error. A line is split at its blanks, quotes keeping
//! them within a word and a backslash a plain character (`words`), and parsed by clap as a REPL
//! (`multicall`), so that a command takes the options of the command line and has `help`; it runs
//! between frames with the whole world at hand.
//!
//! A script is lines of commands: `--exec "A; B"`, `--script FILE` or the command `exec`. Its
//! `wait` holds the next line until a game is ready, the hero has arrived, or some frames or
//! seconds have passed; its output goes to the log, and with each line's to the events' channel
//! ([`record`]).

use std::collections::VecDeque;
use std::path::PathBuf;
use std::time::Duration;

use bevy::prelude::*;
use clap::error::ErrorKind;
use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use opensacred_rules::weather::Event;

use crate::benchmark::Benchmark;
use crate::console::Console;
use crate::daynight::{self, Clock};
use crate::events::{Events, Kind};
use crate::fixed_step::{Stepping, Steps, on_step};
use crate::game::{AppState, Data, NewGame, Request, Shows};
use crate::help::Help;
use crate::hero::{Arrival, Body, Flies, Gait, Hero, Ready};
use crate::overlay::Probe;
use crate::pause::{Play, Still};
use crate::screenshot::{self, Recording};
use crate::sectors::Streamer;
use crate::settings::{Mode, Settings, SettingsFile};
use crate::terrain::{About, Heights, LANDING_REACH, Landing, NATURES};
use crate::{ai, atmosphere, crowd, debug, fight, iso, music, npcs, paths};

mod inspect;
mod sweep;

/// A line: one command.
#[derive(Parser, Debug)]
#[command(multicall = true)]
struct Line {
    #[command(subcommand)]
    command: Command,
}

/// Every command, as clap knows them: their names, arguments and help, which `reference` writes
/// into the generated reference.
#[cfg(test)]
pub fn registry() -> clap::Command {
    Line::command()
}

// Replaces the original console's internal developer tools and code-gated cheats with open tool
// commands (docs/decisions/interface.md, "Console commands replace the original's cheats").
#[derive(Subcommand, Debug)]
enum Command {
    /// End the game, if any, and start a new one, with the command line's options of a game
    NewGame(NewGame),
    /// Back to the main menu
    Menu,
    /// Save the game as NAME, as the saves' window does: over the slot's save of that name, else
    /// into the first free slot, its picture taken first (#1957, #4019)
    ///
    /// A script waits until the save is written; a remote client waits for the log's `saved in`.
    Save { name: String },
    /// Load the save NAME, a slot's by its name or a file's: a game of its hero starts, the hero
    /// where it was saved
    ///
    /// Its scripts and its world stand as they were saved: the creatures, the followers, the drops,
    /// the town stash, the merchants' stock, the map and the weather.
    Load { name: String },
    /// The saves, the newest first: each its name, its hero, class, level and difficulty
    ///
    /// In the remote protocol's format `json` (docs/10 §8) an object of `saves`, each of `file`,
    /// `name`, `hero`, `class`, `level` and `difficulty`.
    Saves,
    /// End the process
    Quit,
    /// Put the hero at the centre of sector X,Y of the 100 x 100 grid, on the ground or in a room
    /// of a building there, or on the ground nearest it where it cannot stand and walk there; the
    /// sectors stream around it
    Sector {
        #[arg(value_parser = parse_position, value_name = "X,Y")]
        at: (u32, u32),
    },
    /// Put the hero on global cell X,Y, or +DX,+DY cells from its own, whatever the cell: on the
    /// ground, or on floor FLOOR of a building there, 0 the ground even within its walls
    Cell {
        #[arg(value_parser = parse_at, value_name = "X,Y", allow_hyphen_values = true)]
        at: At,
        floor: Option<u8>,
    },
    /// What a cell of the loaded sectors is, the hero's by default (X,Y or +DX,+DY): its
    /// ground, the floors over it, what stands in it, and whether it is a pocket
    ///
    /// In the remote protocol's format `json` (docs/10 §8) an object of `cell`, `sector` and
    /// `in_sector` (each [x, y]), `ground` (its nature), `ground_byte`, `flags`, `walkable`,
    /// `flown_over`, `entrance`, `bridged`, `closed`, `heights` and `standing` (each the four
    /// corners), `building` ([x, y], or null), `inside` (each of `layer`, `floor` (`building` and
    /// `floor`, or null), `walkable`, `room`, `exit`, `stair` (`floors` and `by`, or null),
    /// `flown_over` and `closed`), `pocket` (its places, or null) and `occupants` (each of `id`
    /// (null for the hero), `hero`, `type`, `level` and `hostile` (or nulls), `object`, `health`
    /// ([current, most], or null), `door` (open, closed or null), `place` and `model`).
    CellInfo {
        #[arg(value_parser = parse_at, value_name = "X,Y", allow_hyphen_values = true)]
        at: Option<At>,
    },
    /// Where `sector` would land the hero for a cell, the hero's by default (X,Y or +DX,+DY):
    /// the cell itself, a room of a building's floor, or the nearest cell of the ground that it
    /// can walk on from
    Nearest {
        #[arg(value_parser = parse_at, value_name = "X,Y", allow_hyphen_values = true)]
        at: Option<At>,
    },
    /// Send the hero to cell X,Y, or by +DX,+DY cells along X,Y (screen right-down, left-down),
    /// as a click does
    Go {
        #[arg(value_parser = parse_goal, value_name = "X,Y", allow_hyphen_values = true)]
        to: Goal,
    },
    /// Walk as though Shift were held, or run
    Gait { gait: GaitArg },
    /// The camera's zoom, 0.5 to 2 as in the original: 2 shows twice the world
    Zoom { zoom: f32 },
    /// Set the clock, as HH:MM
    Time {
        #[arg(value_parser = daynight::parse_time, value_name = "HH:MM")]
        time: Clock,
    },
    /// Start the rain of intensity N, 1 to 100, or stop it with 0, as the original's `setrain`
    Setrain {
        #[arg(value_name = "N")]
        value: u32,
    },
    /// Start the fog of intensity N, 1 to 100, or stop it with 0, as `setfog`
    Setfog {
        #[arg(value_name = "N")]
        value: u32,
    },
    /// Start the snow of intensity N, 1 to 100, or stop it with 0, as `setsnow`
    Setsnow {
        #[arg(value_name = "N")]
        value: u32,
    },
    /// Shake the screen by a third of N pixels, 1 to 100, falling by 10 a second, as `setquake`
    Setquake {
        #[arg(value_name = "N")]
        value: u32,
    },
    /// The music and the ambient loops
    Music { on: Switch },
    /// Play the movie NAME (intro, extro, introuw, extrouw, act1 to act4, ascaron, oem) as the
    /// original's player does: Escape, Space or either mouse button stops it; more NAMEs one after
    /// another, as one request plays them (the start's logos: ascaron oem)
    ///
    /// The movie plays over everything, the game standing, until it ends or is stopped; `state`
    /// names it while it plays.
    Movie {
        #[arg(required = true, value_name = "NAME")]
        names: Vec<String>,
    },
    /// The movies that play by themselves (the start's logos, the scripts', GameEnd's) for this
    /// run, as the settings' `[movies] show` says, which a driven run leaves off
    Movies { on: Switch },
    /// Pause the game without the pause's menu, for a still frame, or go on
    Pause { on: Switch },
    /// In a paused game, run the game's time for N steps, each rendered, as N frames of a game
    /// that goes on would: the player's keys and clicks and the sounds' starts stand with the
    /// pause. A script waits for them.
    Step {
        #[arg(value_parser = clap::value_parser!(u32).range(1..))]
        n: u32,
    },
    /// Save the next frame to FILE, a PNG, or a raw PPM where FILE ends in .ppm, and go on
    Screenshot { file: PathBuf },
    /// Save N frames to DIR/frame-NNNN.png, or into FILE.mkv (FFV1 with the frames' times, through
    /// FFmpeg), and go on, in a menu too
    ///
    /// In a game the frames start once its scene is ready, in a menu with the next frame. FILE.mkv
    /// holds each frame at its time to the microsecond, the times in a text track, the game's sound
    /// in FLAC and the run's tags; the game's end finishes it with the frames it has, and a change
    /// of the window's size ends it with the frames before.
    Record {
        #[arg(value_name = "DIR|FILE.mkv")]
        dir: PathBuf,
        #[arg(value_name = "N")]
        frames: u32,
    },
    /// Measure the frame rate for SECONDS, print it and go on
    Benchmark { seconds: f32 },
    /// Take the game's events of each KIND, all by default, into the channel that remote
    /// control's `opensacred/events` reads, or stop taking them, and name the kinds taken; remote
    /// control takes fight, quest and streaming as it starts
    Events {
        on: Switch,
        #[arg(value_name = "KIND")]
        kinds: Vec<crate::events::Kind>,
    },
    /// The coverage of the content run: turn its counting on or off, then report each category's
    /// ids run of all the assets' tables name, those excluded, and those not run (#5756)
    ///
    /// The counting reads the events' channel, whose kinds fight, streaming, art, effect, item,
    /// window, script, clip, quest and sound it takes as it turns on; the categories are the
    /// creature types killed, the sectors spawned, the arts and the spells made, the effects given,
    /// of the ids that the original's content gives, the items' kinds picked up, worn
    /// or used, the equipment's slots worn, the interface's windows shown, the scripts' functions
    /// run, those of the tree played, the clips that each creature type began, of its model's (as
    /// `stage list TYPE` lists them), the stages that the quests of the tree played reached, set
    /// up, triggered and won, and lost where a quest has its `OnLose`, and the sounds' files played,
    /// of the sound index's samples and music that the assets hold. A content that cannot be
    /// reached is excluded with its reason in `coverage-exclusions.ron`. Under `--coverage FILE` the counting is on from the start and
    /// the ids run are those that FILE held as the game started with the run's, which the game
    /// merges into FILE as it ends. In the remote protocol's format `json` (docs/10 §8) an object
    /// of `on` and `categories`, each of `category`, `run` (its ids), `all` (their count),
    /// `not_run` (its ids) and `excluded` (each of `id` and `reason`).
    Coverage { on: Option<Switch> },
    /// The stand of the animations (#5748): end the game played, if any, and start a bare one,
    /// with no script, sector, music or interface, held still on a backdrop of its own, the hero
    /// hidden at its centre; with a TYPE, a creature of that type on it, playing a clip and
    /// holding the weapons asked; or what an action does
    ///
    /// The creature stands at the stand's centre, peaceful and common, turned to the heading,
    /// and plays the clip CLIP looping, its standing clip without one, by the real time, the
    /// game's speed and its motion's own factor; on a stand already up it takes the place of the
    /// one shown, with no load. Each `--weapon` puts a weapon or a shield in its hands, in their
    /// order, as a script's `CreateNPC` gives a creature its items: its clips then those of what
    /// it holds. A clip that `stage list TYPE` does not list goes to the events' channel as
    /// `clip missing` (its `creature` and `clip`), and the stand shows nothing; `wait staged`
    /// waits until the creature is drawn.
    #[command(args_conflicts_with_subcommands = true)]
    Stage {
        #[arg(value_name = "TYPE")]
        creature: Option<u32>,
        /// The clip, by its name in the model as `stage list` gives it, case aside
        #[arg(long)]
        clip: Option<String>,
        /// The heading that the creature faces, in degrees on the screen: 0 to the right, 90 down
        #[arg(long, default_value_t = 0.0, allow_hyphen_values = true)]
        heading: f32,
        /// A weapon or a shield that the creature holds, by its item type; again for another
        #[arg(long = "weapon", value_name = "ITEM")]
        weapons: Vec<u32>,
        #[command(subcommand)]
        action: Option<StageAction>,
    },
    /// Borderless full screen, or a window of WIDTH x HEIGHT; kept in the settings
    Window {
        mode: Mode,
        width: Option<u32>,
        height: Option<u32>,
    },
    /// Show or hide the debug overlay (F7), toggled without a switch; kept in the settings
    Overlay { on: Option<Switch> },
    /// Show or hide the log's panel (F12), toggled without a switch; kept in the settings
    Log { on: Option<Switch> },
    /// Open or close the console (the key under Esc), toggled without a switch
    Console { on: Option<Switch> },
    /// Show or hide the keys' help (H), toggled without a switch
    Keys { on: Option<Switch> },
    /// The interface's windows and controls shown, as the original's driver lists the
    /// original's: each named as it names the original's where it has a name, under the one it
    /// stands within, with what it draws and its rectangle in the original's screen's pixels
    Ui {
        #[command(subcommand)]
        action: Option<UiAction>,
    },
    /// The state of the process, the game, the hero, the clock and the frames, the drops nearest
    /// the hero and the compass's targets: the overlay's values
    ///
    /// In the remote protocol's format `json` (docs/10 §8) the object that `opensacred/state`
    /// gives.
    State,
    /// The seed of the run's rolls, which --seed gives again, and the game's
    Seed,
    /// The creatures within RADIUS cells of the hero (20 by default), the nearest first, as the
    /// original's driver lists them: each one's id, type, cell (and floor inside), health and
    /// level, and whether it is hostile or peaceful, awake, fighting, a champion or a boss, dying,
    /// or of a dialogue
    ///
    /// In the remote protocol's format `json` (docs/10 §8) an object of `radius` and `creatures`,
    /// the nearest first, each of `id` (as the lines print it), `type`, `cell` ([x, y]), `inside`
    /// (the floor or the inside layer, or null), `health` ([current, most], or null), `level`,
    /// `hostile`, `awake`, `fighting`, `rank` (common, champion, boss or levelled), `dying`,
    /// `dialogue` and `target` (an id, or null).
    Creatures { radius: Option<u32> },
    /// The named creatures within RADIUS cells of the hero (20 by default), the nearest first, each
    /// with its id, the name a save refers to it by, its distance in cells and what it is doing as
    /// a save keeps it (#3756)
    ///
    /// In the remote protocol's format `json` (docs/10 §8) an object of `creatures`, the nearest
    /// first, each of `id` (as the lines print it), `name` (`"Hero"`, or `{"Placed": N}`,
    /// `{"Born": N}`), `cells` and `doing` (null, or its fields as a save writes them, its
    /// entities as their bits).
    Doings { radius: Option<u32> },
    /// The named creatures within RADIUS cells of the hero (20 by default), the nearest first,
    /// each with the components of the game that neither a save keeps nor a load makes again
    /// (#3756)
    ///
    /// In the remote protocol's format `json` (docs/10 §8) an object of `radius` and `creatures`,
    /// each of `id`, `name` and `components`.
    Unsaved { radius: Option<u32> },
    /// The hidden stashes and the scripts' mouse events within RADIUS cells of the hero (20 by
    /// default), the nearest first: each its cell, its function, its text's name, its uses and its
    /// look, and their count in all
    ///
    /// In the remote protocol's format `json` (docs/10 §8) an object of `radius`, `total` and
    /// `stashes`, the nearest first, each of `cell` ([x, y]), `function`, `text`, `uses`,
    /// `endless` and `look` (blink, sparks or hidden).
    Stashes { radius: Option<u32> },
    /// A creature's fight values, the hero's by default; ID as `creatures` prints it, or its index
    ///
    /// Its type, level and health, the hero's base attributes, its attack and defence values, each
    /// kind's least and most damage, its resistances and its attack speed, each already multiplied
    /// where the original's driver prints them raw with their multipliers.
    ///
    /// In the remote protocol's format `json` (docs/10 §8) an object of `id` (null for the hero),
    /// `type`, `level`, `health` ([current, most]), `rank` (as `creatures` gives it), `attributes`
    /// (the six base ones, or null), `combat` (null where it has no fight values: else `attack`,
    /// `defence`, `damage` (each kind's [least, most]), `resistances`, `multipliers` (`damage`,
    /// `resistances` and `spells`, each kind's) and `speed`) and `effects` (each of `id`,
    /// `value`, `whole`, `art` and `left`, its seconds), the values unrounded and the kinds in
    /// the lines' order.
    Stats { id: Option<String> },
    /// Make COUNT creatures of type TYPE (as `creatures` prints it) on a cell and the rings about
    /// it, whatever the cells are but the hero's, as the original's driver makes them, the hero's
    /// cell by default, at their sector's level for the hero's or at LEVEL; hostile or peaceful by
    /// their class unless told
    ///
    /// They stand on the hero's floor, row by row, made as `CreateNPC` makes them, awake when
    /// hostile; their sectors keep them as a fill's creatures.
    ///
    /// In the remote protocol's format `json` (docs/10 §8) an object of `made` (their ids, as the
    /// line prints them and `creatures` lists them), `type`, `cell` (the middle's [x, y]) and
    /// `levels` (each one's, in the order of `made`).
    Spawn {
        #[arg(value_name = "TYPE")]
        creature: u32,
        /// The cell, X,Y or +DX,+DY from the hero's
        #[arg(long, value_parser = parse_at, value_name = "X,Y", allow_hyphen_values = true)]
        at: Option<At>,
        #[arg(long, default_value_t = 1)]
        count: usize,
        #[arg(long)]
        level: Option<u32>,
        #[arg(long, value_enum)]
        rank: Option<RankArg>,
        #[arg(long, conflicts_with = "peaceful")]
        hostile: bool,
        #[arg(long)]
        peaceful: bool,
        /// They take no damage: a target for measuring the hero's hits
        #[arg(long)]
        immortal: bool,
    },
    /// Fell the hostile creatures within RADIUS cells of the hero (5 by default), as if it
    /// killed them: they drop and give it their experience
    Kill { radius: Option<u32> },
    /// Throw an item of type ITEM (an `items.pak` slot) about a cell, the hero's by default, as a
    /// death's drop is thrown
    ///
    /// Gold comes as a pile, a potion as it is, a weapon, an armour or a jewel from the item maker;
    /// a type of no drop's kind (a book, a quest's item, an upgrade) as it is; a type that the
    /// items' table does not hold is refused.
    Item {
        item: u32,
        /// The cell, X,Y or +DX,+DY from the hero's
        #[arg(long, value_parser = parse_at, value_name = "X,Y", allow_hyphen_values = true)]
        at: Option<At>,
        /// The level the item maker makes it at, the hero's by default
        #[arg(long)]
        level: Option<u32>,
        /// The pass's quality key, 0 to 17 (docs/re/items.md): 16 a plain item, 2 to 15 one of
        /// the maker's key 16 - KEY, 0 its 14
        #[arg(long, default_value_t = 16)]
        key: u8,
        /// Gold's pieces, a pile's by the level by default
        #[arg(long)]
        amount: Option<u32>,
        /// As its type's record holds it, made by no item maker, as a script's item or the
        /// original's driver's `wear` makes one
        #[arg(long)]
        plain: bool,
    },
    /// What the hero holds and wears by the original's slots 0 to 18, as the original's driver's
    /// `wear` prints them; with ITEM, an item of that type as `item --plain` makes it put on in its
    /// slot, or in SLOT, as a click in the inventory puts it on, what the slot held put into the
    /// backpack; with --off SLOT, the item of SLOT put into the backpack; after either, the hero's
    /// `stats` (#4110)
    ///
    /// A slot prints as `slot N: KEY type T`, the key the pack's, and the hands, 12 the left and 13
    /// the right, as the selected weapon set's `held type T`. A slot the class has not, or one that
    /// takes no such item, is refused, as the class's and the level's refusals are; the hero's
    /// fight is made anew. A weapon or a shield given SLOT 12 or 13 goes into the selected weapon
    /// set, that hand tried first, else the other, as a drop on the bar's slot puts it, what it
    /// replaced put into the backpack, and the hero holds it from the next frame; --off 12 or 13
    /// takes a hand's item out of the set (#5063).
    ///
    /// In the remote protocol's format `json` (docs/10 §8) an object of `did` (the lines of what
    /// it did), `worn` (each of `slot`, `key` (null for a weapon set's half held), `held` and
    /// `type`) and `stats` (the hero's `stats` after a change, or null).
    Wear {
        item: Option<u32>,
        /// The slot, 0 to 18, that the item goes into
        #[arg(long, requires = "item")]
        slot: Option<u8>,
        /// The slot, 0 to 18, whose item goes into the backpack
        #[arg(long, value_name = "SLOT", conflicts_with = "item")]
        off: Option<u8>,
        /// Discard any replaced or removed item instead of placing it into the backpack
        #[arg(long)]
        discard: bool,
    },
    /// The hero's backpack items, gold, books and quest items; `pack clear` empties the backpack
    /// grid and cursor, and `pack give ITEM` adds an item directly to the backpack
    ///
    /// In the remote protocol's format `json` (docs/10 §8) an object of `did`, `gold`, `held`,
    /// `items` (each of `key`, `type`, `level`, `amount`, `sockets`, `at` and `size`), `books`
    /// and `quest`.
    Pack {
        #[command(subcommand)]
        action: Option<PackAction>,
    },
    /// Insert a socketable item into a worn slot (0..18) or backpack item (`--pack KEY`), or empty
    /// all sockets with `--clear`, recomputing hero combat stats when worn
    ///
    /// In the remote protocol's format `json` (docs/10 §8) an object of `did`, `slot`,
    /// `pack_key`, `item`, `sockets_filled`, `sockets_total` and `stats`.
    Socket {
        /// Worn slot (0 to 18, hands 12 and 13)
        #[arg(value_name = "SLOT")]
        slot: Option<u8>,
        /// Socketable item type to insert (ring, amulet, rune, smith upgrade)
        #[arg(value_name = "ITEM")]
        item: Option<u32>,
        /// Target an item in the backpack by its key instead of a worn slot
        #[arg(long, value_name = "KEY", conflicts_with = "slot")]
        pack: Option<u32>,
        /// Level passed to the item maker (hero level by default)
        #[arg(long)]
        level: Option<u32>,
        /// Quality key for the item maker, 0 to 17 (16 plain roll by default)
        #[arg(long, default_value_t = 16, value_parser = clap::value_parser!(u8).range(0..=17))]
        key: u8,
        /// Use the plain table record for the socketable item
        #[arg(long)]
        plain: bool,
        /// Blacksmith tier, 0 to 5
        #[arg(long, default_value_t = 0, value_parser = clap::value_parser!(u8).range(0..=5))]
        tier: u8,
        /// Empty all sockets on the target item instead of inserting
        #[arg(long, conflicts_with = "item")]
        clear: bool,
    },
    /// Use a potion, rune, book or scripted `Use:` item by type or backpack key (`--key KEY`),
    /// optionally giving a potion to the weakest hurt follower (`--follower`)
    ///
    /// In the remote protocol's format `json` (docs/10 §8) an object of `item`, `kind`, `consumed`
    /// and `detail`.
    #[command(name = "use")]
    UseItem {
        /// Item type in `items.ron`
        item: Option<u32>,
        /// Backpack item key to use instead of spawning a plain item by type
        #[arg(long, value_name = "KEY", conflicts_with = "item")]
        key: Option<u32>,
        /// Give a potion to the weakest hurt follower instead of the hero
        #[arg(long)]
        follower: bool,
    },
    /// The hero's level, its experience at the level's start: its health, values and points follow
    /// as at a level-up
    ///
    /// A rise adds the points of the difference, so that those spent stay spent; a fall starts them
    /// again from none. Its health is refilled.
    Level { level: u32 },
    /// A win of the game's difficulty for the hero, as the original's console's `win` and the
    /// scripts' `InfoPlayer` 27 count one (#2464)
    Win,
    /// Export the hero to the slot SLOT of the choice's pedestals, 0 to 7, over what it held
    /// (#2551)
    Export { slot: u8 },
    /// The heroes of the heroes' folder, each slot's: its name, class, level, experience and wins
    /// of each difficulty (#2551); `restore` first writes the installation's two heroes into
    /// their slots again where those are free (#4193)
    Exports {
        #[command(subcommand)]
        action: Option<ExportsAction>,
    },
    /// Set the hero's experience to N, or add N to it with +N: its level follows as its kills raise
    /// it, and its points, health and values as `level` makes them
    Experience {
        #[arg(value_name = "N|+N")]
        points: String,
    },
    /// The hero attacks the hostile creature ID, or the nearest, as a left click on it does: it
    /// comes into its band and strikes once, or shoots with a bow or a crossbow; ID as
    /// `creatures` prints it
    Attack { id: Option<String> },
    /// The hero goes to take the item lying nearest it, as a left click on it does, and takes it
    /// once it stands within its reach
    ///
    /// It plays its pick-up and takes the item at the clip's half: gold into its purse, which
    /// `state` shows, the rest into its pack.
    Take,
    /// The hero goes to mount the horse ID, or the nearest, as a left click on it does, and gets
    /// off where it rides; ID as `creatures` prints it
    Ride { id: Option<String> },
    /// The hero collects the items lying about it, as the bar's Collect button sends it: it walks
    /// to each that it may carry within 19 cells and picks up those on the 3 x 3 cells about it,
    /// until none is left
    Collect,
    /// The hero goes to speak to the creature ID, or to the nearest of a dialogue or a combat
    /// master, as a left click on it does; ID as `creatures` prints it
    ///
    /// Within its reach the creature's dialogue runs and its window shows, or a combat master
    /// without one shows its window beside the inventory.
    Talk { id: Option<String> },
    /// The dialogue's window shown: its button N (from 1) chosen, as a click on it does, which
    /// closes it and runs the button's function; without N, its name, texts and buttons
    ///
    /// In the remote protocol's format `json` (docs/10 §8) an object of `text`, `buttons` (each of
    /// `index`, `label` and `function`) and `chosen` (null, or `index` and `function`).
    Answer {
        #[arg(value_name = "N")]
        button: Option<usize>,
    },
    /// Hire the creature ID as the hero's follower, its entry in the portraits' column, as a
    /// script's `0x4B` hires it (`sdk_HIRE`); ID as `creatures` prints it
    Hire { id: String },
    /// A creature's health to its most, or to N (1 to its most), the hero's by default; ID as
    /// `creatures` prints it
    Heal {
        id: Option<String>,
        #[arg(long, value_name = "N")]
        to: Option<u32>,
    },
    /// Give a creature, the hero by default, the effect EFFECT of the value VALUE for SECONDS
    /// (60), as the combat arts and the spells give them (`0x582D50`), or clear all active effects
    /// with `--clear`: its fight values follow from the next frame (`stats`); ID as `creatures`
    /// prints it
    Effect {
        effect: Option<u32>,
        #[arg(allow_hyphen_values = true)]
        value: Option<f32>,
        /// Clear every active timed effect on the creature
        #[arg(long, conflicts_with_all = ["effect", "value"])]
        clear: bool,
        /// Its whole value
        #[arg(long, default_value_t = 0, allow_hyphen_values = true)]
        whole: i32,
        #[arg(long, default_value_t = 60.0)]
        seconds: f32,
        /// The art it is keyed by
        #[arg(long, default_value_t = 0)]
        art: u32,
        /// The level it carries (the arrowproof's, which its deflection reads)
        #[arg(long, default_value_t = 0)]
        level: u16,
        #[arg(long)]
        id: Option<String>,
    },
    /// Hold the creature ID still as a knock-back holds it, for SECONDS (150, the most a hold
    /// lasts), or let it go at its next frame: out of its fight, no step and no strike of its own
    /// until its timer fires, as the original's driver's `hold` holds one (#4116); ID as
    /// `creatures` prints it
    ///
    /// A hold takes off its walk and its strikes and plays no hit clip; `off` puts its timer's
    /// count to its period.
    Hold {
        id: String,
        on: Option<Switch>,
        #[arg(long, default_value_t = HOLD_SECONDS)]
        seconds: f32,
    },
    /// The hero takes no damage, or takes it again; without a switch, toggles
    ///
    /// A hit still lands and shows; the health stays.
    God { on: Option<Switch> },
    /// The hero goes straight where it is sent, through walls and over water, on the ground's
    /// level, through no door and up no stair, or walks again; without a switch, toggles
    Fly { on: Option<Switch> },
    /// Reveal the fog of war and every world-map layer across all sectors of the world, bringing
    /// the statistics' explored share to 100 % without unlocking portals or changing scripts
    RevealMap,
    /// Make the hostile creature nearest the hero drop, as if the hero killed it, TIMES times, and
    /// list what fell
    Drop { times: Option<u32> },
    /// Run the function FUNCTION of the hero's tree as the scripts run one, a function of a quest
    /// only while the quest is set up, the hero put where it teleports it; then list the scripts'
    /// timers
    ///
    /// Each timer prints its id, its function and its minutes still to run; a function that waits
    /// for its quest says so. In the remote protocol's format `json` (docs/10 §8) an object of
    /// `function`, `ran`, `waiting_quest`, `result`, `world` and `timers`.
    Script { function: String },
    /// Set the quest QUEST up, trigger it, entering it where its trigger runs through, or exit or
    /// lose a quest entered and not finished, as the scripts' `SetUpQuest`, `TriggerQuest`,
    /// `ExitQuest` and `LoseQuest` do, its sections run in turn and the hero put where they
    /// teleport it; then list the quest's flags and the scripts' timers
    ///
    /// In the remote protocol's format `json` (docs/10 §8) an object of `quest`, `flags`,
    /// `in_log`, `result`, `world` and `timers`.
    Quest { action: QuestAction, quest: u32 },
    /// List every quest of the active script tree with its flags, log state and active timers
    ///
    /// In the remote protocol's format `json` (docs/10 §8) an object of `tree`, `minutes`,
    /// `quests` (each of `quest`, `flags`, `set_up`, `active`, `done`, `lost`, `in_log` and
    /// `losable`) and `timers`.
    Quests,
    /// List all script variables set in the active game, or query one variable by NAME
    ///
    /// In the remote protocol's format `json` (docs/10 §8) either `{"variables": {…}}` or
    /// `{"name": …, "set": …, "value": …}`.
    Vars { name: Option<String> },
    /// Inspect the formatted tooltip lines for an item, worn slot, combat art, skill or worn item
    /// sets without hovering the cursor
    ///
    /// In the remote protocol's format `json` (docs/10 §8) an object of `kind`, `lines` (each of
    /// `text` and coloured `pieces`) and `plain`.
    Tooltip {
        #[command(subcommand)]
        target: TooltipAction,
    },
    /// Inspect the hero's formatted `+` bonuses list directly
    ///
    /// In the remote protocol's format `json` (docs/10 §8) an object of `raw`, `entries` (each of
    /// `text` and `colour`) and `plain`.
    BonusList,
    /// The hero's combat arts, as the original's driver lists them: each one's table, id, level and
    /// bonus, whether it is new to the spells page, its time, its factor and what is still to run,
    /// which runs down as they regenerate
    ///
    /// Each prints its table, `spell` or `art`, `learnt` where it is new to the spells page, and
    /// its shortcut's slot; what is still to run runs down in steps of the world's tick, about
    /// 0.1 s, as the original's.
    ///
    /// In the remote protocol's format `json` (docs/10 §8) an object of `made` (the line of what
    /// `make` made, or null), `arts` and `selected` (the art selected, or null); `arts` each of
    /// `table` (spell or art), `art`, `level`, `bonus`, `learnt`, `slot` (or null), `time`,
    /// `factor` and `to_run`, its seconds, unrounded.
    Arts {
        #[command(subcommand)]
        action: Option<ArtsAction>,
    },
    /// The hero's skills, as the original's driver lists them: each slot's skill, base and the
    /// items' bonus, the skill points and the skills to learn
    ///
    /// In the remote protocol's format `json` (docs/10 §8) an object of `skills`, each slot that
    /// holds one of `slot` (from 0), `skill`, `base` and `bonus`, then `points` and `to_learn`.
    Skills {
        #[command(subcommand)]
        action: Option<SkillsAction>,
    },
    /// The hero's four combos: the combo that runs, its step and the mark of its uses, then each
    /// one's steps, its time, its speed, what of it has regenerated, and the time its tooltip
    /// gives, its time over its speed
    ///
    /// In the remote protocol's format `json` (docs/10 §8) an object of `run` (`running`, the
    /// combo 1 to 4 that runs, and its `step`, or nulls, and `mark`) and `combos`, each of
    /// `combo` (1 to 4), `id`, `steps` (each an art and its level), `time`, `speed`,
    /// `regenerated` and `shown`, the tooltip's time, unrounded.
    Combos {
        #[command(subcommand)]
        action: Option<CombosAction>,
    },
    /// In a script: wait before the next command
    Wait {
        #[command(subcommand)]
        until: Wait,
    },
    /// Run a script: a command a line, # before a comment
    Exec { file: PathBuf },
}

/// What `arts` does before it lists the hero's arts.
#[derive(Subcommand, Debug, Clone, Copy, PartialEq, Eq)]
enum ArtsAction {
    /// The hero learns ART, below 1000 a spell, or rises in it by LEVELS (1), as that many runes
    /// teach it, whatever its class
    Learn {
        art: u16,
        #[arg(value_parser = clap::value_parser!(u8).range(1..))]
        levels: Option<u8>,
    },
    /// Every art of the hero ready at once
    Ready,
    /// Clear all learned arts and spells on the hero
    Clear,
    /// A use of ART, as the hero's making it starts the regeneration: every art of its kind
    /// takes its time to run
    Use { art: u16 },
    /// The art that the right button makes
    Select { art: u16 },
    /// The hero makes ART, the selected by default, on the hostile creature nearest it (or the
    /// target given by `--on` / `--at`), as a right click on it does: it comes on, plays the art's
    /// clip and strikes; an art not ready is refused, where a right click walks the hero to the
    /// creature
    Make {
        art: Option<u16>,
        /// Target mode override: `self`, `corpse` or `hostile`
        #[arg(long, value_enum, conflicts_with = "at")]
        on: Option<ArtTarget>,
        /// Target ground cell X,Y or +DX,+DY from the hero
        #[arg(long, value_parser = parse_at, value_name = "X,Y", allow_hyphen_values = true, conflicts_with = "on")]
        at: Option<At>,
    },
}

/// What `tooltip` inspects.
#[derive(Subcommand, Debug, Clone, Copy, PartialEq, Eq)]
enum TooltipAction {
    /// Generate or read an item of type ITEM and print its tooltip lines
    Item {
        item: u32,
        #[arg(long)]
        level: Option<u32>,
        #[arg(long, default_value_t = 16)]
        key: u8,
        #[arg(long)]
        plain: bool,
        /// Format price as bought from a merchant rather than sold
        #[arg(long)]
        buying: bool,
    },
    /// Print the tooltip lines of the item worn in equipment SLOT (0..=18)
    Worn { slot: u8 },
    /// Print the tooltip lines of combat art or combo ART
    Art {
        art: u16,
        /// Include the spells-page next-level block when held
        #[arg(long)]
        next: bool,
    },
    /// Print the statistics window's description and level effects of SKILL
    Skill {
        skill: u8,
        /// Evaluate the skill at LEVEL instead of the hero's current total level
        #[arg(long)]
        level: Option<u32>,
    },
    /// Print the worn item-sets tooltip list
    Sets,
}

/// Explicit target override for `arts make --on`.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
enum ArtTarget {
    /// Target the hero itself.
    #[value(name = "self")]
    SelfHero,
    /// Target the nearest corpse.
    Corpse,
    /// Target the nearest living hostile creature.
    Hostile,
}

/// What `pack` does before listing the backpack.
#[derive(Subcommand, Debug, Clone, Copy, PartialEq, Eq)]
enum PackAction {
    /// Empty the backpack grid and cursor item while keeping worn equipment, gold and quest items
    Clear,
    /// Place a generated or plain item directly into the backpack grid
    Give {
        /// Item type in `items.ron`
        item: u32,
        /// Level passed to the item maker (hero level by default)
        #[arg(long)]
        level: Option<u32>,
        /// Quality key for the item maker, 0 to 17 (16 plain roll by default)
        #[arg(long, default_value_t = 16, value_parser = clap::value_parser!(u8).range(0..=17))]
        key: u8,
        /// Use the plain table record without item maker rolls
        #[arg(long)]
        plain: bool,
    },
}

/// What `skills` does before it lists the hero's skills.
#[derive(Subcommand, Debug, Clone, Copy, PartialEq, Eq)]
enum SkillsAction {
    /// The hero learns SKILL into the first empty slot unless it holds it, and its base rises to
    /// BASE (1), whatever its points and level, as the original's driver gives it; its values are
    /// made anew
    Learn {
        #[arg(value_parser = clap::value_parser!(u8).range(1..=33))]
        skill: u8,
        #[arg(value_parser = clap::value_parser!(u8).range(1..))]
        base: Option<u8>,
    },
    /// Clear all learned skill slots on the hero and recompute values
    Clear,
}

/// What `exports` does before it lists the heroes of the heroes' folder.
#[derive(Subcommand, Debug, Clone, PartialEq, Eq)]
enum ExportsAction {
    /// Write the installation's heroes, the Dwarf and the Daemon, into their slots 6 and 7 where
    /// those hold no hero
    Restore,
}

/// What the stand of the animations does.
#[derive(Subcommand, Debug, Clone, PartialEq)]
enum StageAction {
    /// The clips of the creature type TYPE's model, with no game played: each one's name, its
    /// motion slots, its length in seconds and its motion's own factor of speed where it is not 1,
    /// by their lowest slot; without a TYPE, the creature types that have a model, each with its
    /// model's file
    ///
    /// In the remote protocol's format `json` (docs/10 §8) an object of `creature`, `model` (its
    /// file in the assets) and `clips`, each of `name`, `slots`, `length` and `factor`, unrounded;
    /// without a TYPE, an object of `creatures`, each of `creature` and `model`. `stage list hero
    /// CLASS` lists the class's hero's clips by its weapon sets.
    #[command(args_conflicts_with_subcommands = true)]
    List {
        #[arg(value_name = "TYPE")]
        creature: Option<u32>,
        #[command(subcommand)]
        of: Option<StageListed>,
    },
    /// The class CLASS's hero alone on the stand, a creature of its type, holding the weapons of
    /// its weapon set N and playing the clip CLIP, the set's standing clip without one
    ///
    /// The weapon sets are the classes of what a hero holds, by which its model picks its clips:
    /// 0 bare hands, 8 a one-handed weapon in each hand, another a weapon of that kind. The stand
    /// puts in its hands the first weapon of the set's kind that it can show, as `stage list hero
    /// CLASS` lists them, and refuses a set that no such weapon holds, taking down what it showed.
    /// The set's standing clip is the one that the game's hero stands in, its own cases among
    /// them. A clip that its model has not goes to the events' channel as `clip missing`, and the
    /// stand shows nothing; `stage sheet` and `stage poses` take the hero as they take a creature.
    Hero {
        #[arg(value_name = "CLASS")]
        class: crate::game::Class,
        /// The weapon set
        #[arg(
            long,
            value_name = "N",
            default_value_t = 0,
            value_parser = clap::value_parser!(u8).range(0..=i64::from(crate::stage::LAST_SET))
        )]
        set: u8,
        /// The clip, by its name in the model as `stage list TYPE` gives it, case aside
        #[arg(long)]
        clip: Option<String>,
        /// The heading that the hero faces, in degrees on the screen: 0 to the right, 90 down
        #[arg(long, default_value_t = 0.0, allow_hyphen_values = true)]
        heading: f32,
    },
    /// N frames of the stand's clip at equal times from its start, drawn into one PNG at FILE
    /// in rows, each cropped to the creature's box over them all
    ///
    /// The frames are posed and captured one at a time once the creature is drawn, whatever the
    /// clock and the pause, so that two sheets of one creature and clip are the same bytes on
    /// one machine. The rows hold as many frames as the fewest that make a square. A script
    /// waits until the sheet is written, as it waits for a screenshot, and `wait staged` waits
    /// for it too; the log tells its end (`stage: the sheet FILE written`).
    Sheet {
        file: PathBuf,
        /// The frames, the first at the clip's start
        #[arg(long, value_name = "N")]
        frames: u32,
    },
    /// The poses of the stand's clip at N equal times from its start to its end, both of them:
    /// each node of the creature's model that its animation moves, and each item that it holds,
    /// placed in its model
    ///
    /// Each pose is set and read at once, whatever the clock and the pause, once the creature is
    /// drawn with what it holds, which `wait staged` waits for; until then the command is
    /// refused. A place leaves the creature's own placement out: it is the product of the
    /// transforms from the model's root, in the model's units. The lines give the clip's length,
    /// then a line a pose of its time and the place of each item held. In the remote protocol's
    /// format `json` (docs/10 §8) an object of `creature`, `clip`, `length` (in seconds, as its
    /// animation gives it) and `poses`, each of `time` (in seconds from the clip's start), `bones`,
    /// each of `name`, `translation` (`x`, `y`, `z`) and `rotation` (a quaternion's `x`, `y`, `z`,
    /// `w`), and `held`, each of `item` (its type), `on` (`left`, `right` or `back`), `bone` (the
    /// creature's node that it hangs from), `translation` and `rotation` (its model's root's),
    /// unrounded; `tools/game/clips.py` checks the clips by them.
    Poses {
        /// The poses, the first at the clip's start and the last at its end
        #[arg(long, value_name = "N")]
        frames: u32,
    },
    /// End the stand's bare game, to the main menu
    Off,
}

/// What `stage list` lists besides a creature type's clips.
#[derive(Subcommand, Debug, Clone, PartialEq, Eq)]
enum StageListed {
    /// The clips of the class CLASS's hero by its weapon sets, with no game played: for each set,
    /// the weapons that the stand puts in its hands (`stage hero --set N`), and its standing
    /// clip, its fight stance's, its walk's, its run's, its attacks' and its defending clip, as
    /// the game's hero picks them, `none` for one that its model has not
    ///
    /// In the remote protocol's format `json` (docs/10 §8) an object of `class`, `creature`,
    /// `model` and `sets`, each of `set`, `items` (null where no weapon is of its kind), `stand`,
    /// `stance`, `walk`, `run`, `attacks` and `defend`, null for a clip that its model has not.
    Hero {
        #[arg(value_name = "CLASS")]
        class: crate::game::Class,
    },
}

/// What `combos` does before it lists the hero's combos.
#[derive(Subcommand, Debug, Clone, PartialEq, Eq)]
enum CombosAction {
    /// Make the combo COMBO (1 to 4) of STEPS, each ART:LEVEL, at most four, none emptying it,
    /// as the combat master makes it, its gold not taken: its regeneration starts from 0
    Set {
        #[arg(value_parser = clap::value_parser!(u8).range(1..=4))]
        combo: u8,
        steps: Vec<String>,
    },
    /// Every combo regenerated at once
    Ready,
    /// Put the combo COMBO (1 to 4) on the right button, into the selected art slot
    Select {
        #[arg(value_parser = clap::value_parser!(u8).range(1..=4))]
        combo: u8,
    },
    /// Run the combo COMBO (1 to 4), the selected by default, on the hostile creature nearest
    /// the hero, as a right click on it does: where none runs and it is ready
    Make {
        #[arg(value_parser = clap::value_parser!(u8).range(1..=4))]
        combo: Option<u8>,
    },
}

/// What a script waits for.
#[derive(Subcommand, Debug, Clone, Copy, PartialEq)]
pub enum Wait {
    /// A game played, its hero animating and every sector near it in place
    Ready,
    /// The hero where it was sent
    Arrived,
    /// N frames
    Frames { n: u32 },
    /// S seconds of the real time
    Seconds { s: f32 },
    /// N steps: frames on which the game's time ran, as a paused game's do not, nor under
    /// --fixed-step those that wait for what loads
    Steps { n: u32 },
    /// The stand's subject drawn, its clip's pose on a frame shown, what it holds attached and the
    /// models about it drawn, and its sheet written, or nothing left to show (`stage TYPE`)
    Staged,
}

/// The seconds that `hold` holds a creature by default: no hold lasts longer than these and a
/// period, the creatures' update putting a count set back further to 0 (`0x537F45`–`0x537F58`;
/// docs/re/ai.md, "Its timer's count").
const HOLD_SECONDS: f32 = 150.0;

/// What the command `ui` does besides listing.
#[derive(Subcommand, Debug, Clone, PartialEq, Eq)]
enum UiAction {
    /// A click in the middle of the control CONTROL shown within the window or control WINDOW,
    /// as the player's, the last such where several are
    Press {
        window: String,
        control: String,
        #[arg(long, value_enum, default_value_t = Pressed::Left)]
        button: Pressed,
    },
    /// Every node shown, a JSON object a line, in the tree's order: its name and its window's
    /// (null where it has none), the nodes above it, what it draws, its rectangle in physical
    /// pixels, its place in the order of drawing, its clip and the area where a click picks it,
    /// its text's font size and laid-out size in physical pixels
    Dump,
}

/// The mouse button of `ui press`.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
enum Pressed {
    Left,
    Right,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
enum Switch {
    On,
    Off,
}

/// A spawned creature's rank (`fight::Rank`).
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
enum RankArg {
    Champion,
    Boss,
}

/// A quest's transition (`opensacred_rules::quests::Transition`).
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
enum QuestAction {
    SetUp,
    Trigger,
    Exit,
    Lose,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
enum GaitArg {
    Walk,
    Run,
}

/// Where `go` sends the hero: a global cell, or an offset in cells.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Goal {
    Cell(u32, u32),
    By(f32, f32),
}

/// `X,Y` of a cell, or `+DX,+DY` of an offset: a sign makes it an offset.
fn parse_goal(text: &str) -> Result<Goal, String> {
    let (x, y) = text.split_once(',').ok_or("expected X,Y or +DX,+DY")?;
    if text.contains(['+', '-']) {
        let number = |s: &str| s.trim().parse::<f32>().map_err(|e| format!("{s}: {e}"));
        Ok(Goal::By(number(x)?, number(y)?))
    } else {
        let number = |s: &str| s.trim().parse::<u32>().map_err(|e| format!("{s}: {e}"));
        Ok(Goal::Cell(number(x)?, number(y)?))
    }
}

/// A cell that a command names: a global cell, or an offset in cells from the hero's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum At {
    Cell(u32, u32),
    By(i32, i32),
}

/// `X,Y` of a cell, or `+DX,+DY` of an offset from the hero's: a sign makes it an offset.
fn parse_at(text: &str) -> Result<At, String> {
    let (x, y) = text.split_once(',').ok_or("expected X,Y or +DX,+DY")?;
    if text.contains(['+', '-']) {
        let number = |s: &str| s.trim().parse::<i32>().map_err(|e| format!("{s}: {e}"));
        Ok(At::By(number(x)?, number(y)?))
    } else {
        let number = |s: &str| s.trim().parse::<u32>().map_err(|e| format!("{s}: {e}"));
        Ok(At::Cell(number(x)?, number(y)?))
    }
}

/// `x,y` of a grid position.
fn parse_position(text: &str) -> Result<(u32, u32), String> {
    let (x, y) = text.split_once(',').ok_or("expected X,Y")?;
    let number = |s: &str| s.trim().parse::<u32>().map_err(|e| format!("{s}: {e}"));
    Ok((number(x)?, number(y)?))
}

/// What a command gave: its lines, for `wait` what a script waits for, and for a command whose
/// output is data its JSON value too, which remote control's `"format": "json"` gives.
#[derive(Debug, Default, PartialEq)]
pub struct Outcome {
    pub lines: Vec<String>,
    pub wait: Option<Wait>,
    /// The output as one JSON value, made of the structure that its lines are made of, so that
    /// the two cannot part; none for a command whose output is its lines alone.
    pub json: Option<serde_json::Value>,
}

impl Outcome {
    fn say(line: impl Into<String>) -> Self {
        Self::of(vec![line.into()])
    }

    /// Its lines `lines` alone.
    fn of(lines: Vec<String>) -> Self {
        Self {
            lines,
            wait: None,
            json: None,
        }
    }

    /// The lines `lines` and the JSON value `json`, both of one structure.
    fn made(lines: Vec<String>, json: serde_json::Value) -> Self {
        Self {
            lines,
            wait: None,
            json: Some(json),
        }
    }
}

/// Splits `line` into its words: blanks part them, a pair of single or double quotes keeps
/// blanks within a word, and a backslash is a plain character, so that a Windows path keeps its
/// separators (#368); `None` when a quote is left open.
fn words(line: &str) -> Option<Vec<String>> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut quote = None;
    for c in line.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => word.get_or_insert_default().push(c),
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                word.get_or_insert_default();
            }
            None if c.is_whitespace() => words.extend(word.take()),
            None => word.get_or_insert_default().push(c),
        }
    }
    if quote.is_some() {
        return None;
    }
    words.extend(word);
    Some(words)
}

/// Runs `line`: a command and its options. `help` and `--help` are output, not errors.
pub fn run(world: &mut World, line: &str) -> Result<Outcome, String> {
    let words = words(line).ok_or("unbalanced quotes")?;
    if words.is_empty() {
        return Ok(Outcome::default());
    }
    match Line::try_parse_from(&words) {
        Ok(parsed) => execute(world, parsed.command),
        Err(e) if matches!(e.kind(), ErrorKind::DisplayHelp | ErrorKind::DisplayVersion) => {
            Ok(Outcome::of(
                e.render()
                    .to_string()
                    .trim_end()
                    .lines()
                    .map(Into::into)
                    .collect(),
            ))
        }
        Err(e) => Err(e.render().to_string().trim_end().to_owned()),
    }
}

/// Records in the events' channel, where it takes the kind `command`, the line `line` run and
/// what it gave: `ran` with its `output`, the command's JSON where it made one, else its lines;
/// or `failed` with its `error`.
pub fn record(world: &mut World, line: &str, result: &Result<Outcome, String>) {
    let time = world
        .get_resource::<Time<Virtual>>()
        .map_or(0.0, Time::elapsed_secs_f64);
    let Some(mut events) = world.get_resource_mut::<Events>() else {
        return;
    };
    if !events.takes(Kind::Command) {
        return;
    }
    match result {
        Ok(outcome) => {
            let output = outcome
                .json
                .clone()
                .unwrap_or_else(|| serde_json::json!(outcome.lines));
            events.push(
                Kind::Command,
                "ran",
                time,
                serde_json::json!({ "line": line, "output": output }),
            );
        }
        Err(error) => events.push(
            Kind::Command,
            "failed",
            time,
            serde_json::json!({ "line": line, "error": error }),
        ),
    }
}

/// Fails unless a game is played.
fn in_game(world: &World) -> Result<(), String> {
    match world.get_resource::<State<AppState>>().map(State::get) {
        Some(AppState::InGame) => Ok(()),
        _ => Err("no game is played".into()),
    }
}

/// The console's `setrain`, `setfog`, `setsnow` (`0x614230`) and `setquake`: the weather takes
/// the event of their kind and value, at most 100 (`setdungeon` is omitted:
/// docs/decisions/weather.md, "No setdungeon console command").
fn set_weather(world: &mut World, event: Event) -> Result<Outcome, String> {
    in_game(world)?;
    let mut weather = world
        .get_resource_mut::<crate::weather::Weather>()
        .ok_or("no weather in this game")?;
    weather.set(event);
    Ok(Outcome::say(format!("the weather takes {event:?}")))
}

fn set_state(world: &mut World, state: AppState) {
    world.resource_mut::<NextState<AppState>>().set(state);
}

/// What the stand shows of `subject`, as `stage` tells it: its type, its clip and what it holds.
fn shown_on_stand(subject: &crate::stage::Subject) -> String {
    let crate::stage::Subject::Creature {
        creature,
        clip,
        items,
        ..
    } = subject;
    let held: Vec<String> = items.iter().map(u32::to_string).collect();
    format!(
        "creature {creature} playing {}{}",
        clip.as_deref().unwrap_or("its standing clip"),
        if held.is_empty() {
            String::new()
        } else {
            format!(", holding {}", held.join(", "))
        }
    )
}

/// Asks the stand to show `subject` next, told as `shown`: on the stand up, in the place of the
/// one shown, else as the stand's bare game loads.
fn stage_show(world: &mut World, subject: crate::stage::Subject, shown: String) -> Outcome {
    world.insert_resource(crate::stage::Next(subject));
    if world.contains_resource::<crate::stage::Stand>() {
        return Outcome::say(format!("the stand shows {shown}"));
    }
    world.insert_resource(Request(crate::stage::bare_game()));
    set_state(world, AppState::Loading);
    Outcome::say(format!("the stand loads, to show {shown}"))
}

/// Puts the hero at world point `position`: it lands on the cell there as `arrival` says once
/// the sectors about it are in (`hero::land`).
pub(crate) fn teleport(
    world: &mut World,
    mut position: Vec3,
    arrival: Arrival,
) -> Result<(), String> {
    in_game(world)?;
    if let Some(y) = world
        .get_resource::<Heights>()
        .and_then(|heights| heights.standing(position.x, position.z, None))
    {
        position.y = y;
    }
    let mut bodies = world.query::<(&mut Transform, &mut Body)>();
    let (mut transform, mut body) = bodies
        .iter_mut(world)
        .next()
        .ok_or("the hero is not in the world yet")?;
    body.put(&mut transform, position, arrival);
    if body.take_finale_shaddar() {
        crate::npcs::ensure_finale_shaddar(world);
    }
    Ok(())
}

/// Sets the hero's experience to `points`, or adds them to it where `add`, its level and points
/// as its kills would give them (`Experience::add`), then applies [`fight::level_up`] at once so
/// consecutive commands in one frame (`stats`, `skills`, `arts`) read the new level and derived
/// values. A rise adds the difference, so that the points spent stay spent (#1522); a fall
/// starts again from none, the skills it holds kept (`Experience::restarted`). A line of what it
/// has.
fn experience(world: &mut World, points: u64, add: bool) -> Result<String, String> {
    let rules = world
        .get_resource::<fight::Rules>()
        .ok_or("no fight is played")?
        .clone();
    let base = world
        .query_filtered::<&fight::Base, With<Body>>()
        .iter(world)
        .next()
        .map(|base| base.0);
    let summary = {
        let mut experience = world
            .get_resource_mut::<fight::Experience>()
            .ok_or("no fight is played")?;
        let points = match points.checked_sub(experience.points) {
            _ if add => points,
            Some(more) => more,
            None => {
                *experience = fight::Experience(match &base {
                    Some(base) => {
                        opensacred_rules::fight::Experience::restarted(rules.skills(), base)
                    }
                    None => opensacred_rules::fight::Experience::starting(rules.skills()),
                });
                points
            }
        };
        experience.add(points, &rules);
        format!(
            "the hero is level {} with {} experience, {} attribute and {} skill points",
            experience.level,
            experience.points,
            experience.attribute_points,
            experience.skill_points
        )
    };
    let _ = world.run_system_cached(fight::level_up);
    Ok(summary)
}

/// The hero makes `art` on the hostile creature nearest it (`making::Making`), or a boon on
/// itself, its attack ending; which creature, as a line.
fn make_art(
    world: &mut World,
    art: u16,
    on: Option<ArtTarget>,
    at_cell: Option<At>,
) -> Result<String, String> {
    let mut heroes =
        world.query_filtered::<(Entity, &Transform), (With<Body>, Without<npcs::Dies>)>();
    let (hero, at) = heroes
        .iter(world)
        .next()
        .map(|(hero, transform)| (hero, transform.translation))
        .ok_or("the hero is not in the world yet")?;
    // An art under way keeps its order, as the right button leaves it (`making::aim`).
    if world.get::<crate::making::Playing>(hero).is_some() {
        return Err("the hero is still making an art".into());
    }
    if let Some(cell) = at_cell {
        let (x, y) = cell_at(world, Some(cell))?;
        let mut point = iso::ground(x as f32 + 0.5, y as f32 + 0.5);
        let hero_level = world.get::<Body>(hero).and_then(Body::level);
        if let Some(height) = heights(world)?.standing(point.x, point.z, hero_level) {
            point.y = height;
        }
        world
            .entity_mut(hero)
            .remove::<(crate::attack::Attack, crate::attack::Striking)>()
            .insert(crate::making::Making {
                art,
                target: hero,
                point: Some(point),
                level: None,
            });
        return Ok(format!("the hero makes {art} at cell {x},{y}"));
    }
    // A boon is made on the hero, as is an art on a friend without one (the launch type 2), a
    // spell on itself (5) and the changeling where no hostile creature is about.
    let launch = crate::making::launch(world.resource::<crate::arts::HeroArts>(), art);
    let changeling =
        opensacred_rules::arts::style(art) == Some(opensacred_rules::arts::Style::Changeling);
    let mut creatures = world.query_filtered::<
        (Entity, &GlobalTransform, &ai::Mind, &fight::Health),
        Without<npcs::Dies>,
    >();
    let nearest = creatures
        .iter(world)
        .filter(|(_, _, mind, health)| mind.hostile() && health.current > 0)
        .map(|(entity, place, ..)| (entity, (place.translation() - at).xz().length()))
        .min_by(|a, b| a.1.total_cmp(&b.1));
    let on_self = match on {
        Some(ArtTarget::SelfHero) => true,
        Some(ArtTarget::Corpse | ArtTarget::Hostile) => false,
        None => {
            matches!(
                opensacred_rules::arts::style(art),
                Some(
                    opensacred_rules::arts::Style::Boon
                        | opensacred_rules::arts::Style::Frenzy
                        | opensacred_rules::arts::Style::Bolts
                        | opensacred_rules::arts::Style::Glance
                )
            ) || matches!(launch, Some(2 | 5))
                || (changeling && nearest.is_none())
        }
    };
    if on_self {
        world
            .entity_mut(hero)
            .remove::<(crate::attack::Attack, crate::attack::Striking)>()
            .insert(crate::making::Making {
                art,
                target: hero,
                point: None,
                level: None,
            });
        return Ok(format!("the hero makes {art} on itself"));
    }
    // An art of the launch type 4 (or `--on corpse`) is made on the nearest dead creature.
    if on == Some(ArtTarget::Corpse) || (on.is_none() && launch == Some(4)) {
        let mut corpses = world.query_filtered::<(Entity, &GlobalTransform), With<npcs::Corpse>>();
        let (corpse, distance) = corpses
            .iter(world)
            .map(|(entity, place)| (entity, (place.translation() - at).xz().length()))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .ok_or("no dead creature is about")?;
        world
            .entity_mut(hero)
            .remove::<(crate::attack::Attack, crate::attack::Striking)>()
            .insert(crate::making::Making {
                art,
                target: corpse,
                point: None,
                level: None,
            });
        return Ok(format!(
            "the hero makes {art} on the dead {corpse} at {distance:.0}"
        ));
    }
    // The changeling, of the launch type 0, keeps the creature for its target and turns her
    // to it (`0x51D840`, `0x5131C7`, #4124).
    let (target, distance) = nearest.ok_or("no hostile creature is about")?;
    // The stone, the cage, 19, 36 and the master's bite 1031 are refused at a creature above
    // their bound of levels (`0x51D840` at `0x51D90D`, #3239), as the right button's.
    if launch == Some(1) {
        let hero_level = world
            .get_resource::<fight::Experience>()
            .map_or(1, |experience| experience.level);
        let boss = world
            .get::<fight::Ranked>(target)
            .is_some_and(|rank| rank.0 == fight::Rank::Boss);
        let arts = world.resource::<crate::arts::HeroArts>();
        let level = arts.arts.level_in_play(
            art,
            opensacred_rules::arts::Creature {
                kind: arts.kind,
                level: hero_level,
                player: true,
            },
        );
        if let (Some(mind), Some(level)) = (world.get::<ai::Mind>(target), level)
            && !opensacred_rules::spells::level_admits(art, (mind.level, boss), (hero_level, level))
        {
            return Err(format!("{art} is refused at {target}, of a level too high"));
        }
    }
    // A target on another level than the hero's is refused, as the right button's
    // (`opensacred_rules::arts::launch_refused`, #3857): the creature's place is the point of one
    // at a point, a corpse's level where it lies.
    let hero_level = world
        .get::<crate::hero::Body>(hero)
        .and_then(crate::hero::Body::level);
    let target_level = (target != hero)
        .then(|| {
            crate::npcs::level_of(
                world.get::<crate::crowd::InTheWay>(target),
                world.get::<crate::riding::Ridden>(target),
                world.get::<crate::npcs::Corpse>(target),
            )
        })
        .flatten();
    if launch.is_some_and(|launch| {
        opensacred_rules::arts::launch_refused(launch, hero_level, target_level)
    }) {
        return Err(format!("{art} is refused at {target}, on another level"));
    }
    // An art aimed at a point takes the creature's place (the launch type 3, and the dash).
    let aimed = launch == Some(3)
        || opensacred_rules::arts::style(art) == Some(opensacred_rules::arts::Style::Dash);
    let point = aimed.then(|| {
        let mut places = world.query::<&GlobalTransform>();
        places
            .get(world, target)
            .map_or(at, GlobalTransform::translation)
    });
    world
        .entity_mut(hero)
        .remove::<(crate::attack::Attack, crate::attack::Striking)>()
        .insert(crate::making::Making {
            art,
            target,
            point,
            level: None,
        });
    Ok(format!("the hero makes {art} on {target} at {distance:.0}"))
}

/// The hero's attack on the hostile creature `id`, or the nearest alive, as a left click on it
/// orders it (`attack::Attack::ordered`); refused while the hero is [`crate::hero::Deaf`]
/// (`0x52FB88`, matching `attack::aim`).
fn attack(world: &mut World, id: Option<Entity>) -> Result<String, String> {
    let mut heroes = world.query_filtered::<
        (Entity, &Transform, Has<crate::hero::Deaf>),
        (With<Body>, Without<npcs::Dies>),
    >();
    let (hero, at, deaf) = heroes
        .iter(world)
        .next()
        .map(|(hero, transform, deaf)| (hero, transform.translation, deaf))
        .ok_or("the hero is not in the world yet")?;
    if deaf {
        return Err("the hero is deaf to attacks right now".to_owned());
    }
    let mut creatures = world.query_filtered::<
        (Entity, &GlobalTransform, &ai::Mind, &fight::Health),
        Without<npcs::Dies>,
    >();
    let (target, distance) = creatures
        .iter(world)
        .filter(|&(entity, _, mind, health)| {
            mind.hostile() && health.current > 0 && id.is_none_or(|id| id == entity)
        })
        .map(|(entity, place, ..)| (entity, (place.translation() - at).xz().length()))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .ok_or("no hostile creature alive to attack")?;
    // An art under way keeps its order, the attack waiting for its end, as the click leaves it
    // (`attack::aim`, #1215).
    let playing = world.get::<crate::making::Playing>(hero).is_some();
    let mut entity = world.entity_mut(hero);
    if !playing {
        entity
            .remove::<crate::making::Making>()
            .insert(crate::making::Cut);
    }
    entity
        .remove::<crate::attack::Striking>()
        .insert(crate::attack::Attack::ordered(target));
    Ok(format!("the hero attacks {target} at {distance:.0}"))
}

/// Gives the hero a marker `M` (`fight::Immortal`, `hero::Flies`) or takes it away, as `on`
/// says or else the other way round; whether it has it now.
fn hero_switch<M: Component + Default>(
    world: &mut World,
    on: Option<Switch>,
) -> Result<bool, String> {
    let mut heroes = world.query_filtered::<(Entity, Has<M>), With<Body>>();
    let (hero, has) = heroes
        .iter(world)
        .next()
        .ok_or("the hero is not in the world yet")?;
    let on = match on {
        Some(Switch::On) => true,
        Some(Switch::Off) => false,
        None => !has,
    };
    if on {
        world.entity_mut(hero).insert(M::default());
    } else {
        world.entity_mut(hero).remove::<M>();
    }
    Ok(on)
}

/// The hero's global cell.
fn hero_cell(world: &mut World) -> Result<(i32, i32), String> {
    let mut bodies = world.query_filtered::<&Transform, With<Body>>();
    let transform = bodies
        .iter(world)
        .next()
        .ok_or("the hero is not in the world yet")?;
    Ok(paths::cell_of(
        transform.translation.x,
        transform.translation.z,
    ))
}

/// The global cell that `at` names, the hero's when none.
fn cell_at(world: &mut World, at: Option<At>) -> Result<(i32, i32), String> {
    let cell = match at {
        Some(At::Cell(x, y)) => (
            i32::try_from(x).map_err(|e| e.to_string())?,
            i32::try_from(y).map_err(|e| e.to_string())?,
        ),
        Some(At::By(dx, dy)) => {
            let (x, y) = hero_cell(world)?;
            (x + dx, y + dy)
        }
        None => hero_cell(world)?,
    };
    if cell.0 < 0 || cell.1 < 0 {
        return Err(format!("{},{} lies off the world", cell.0, cell.1));
    }
    Ok(cell)
}

/// The loaded sectors' heights, or why there are none.
fn heights(world: &World) -> Result<&Heights, String> {
    world
        .get_resource::<Heights>()
        .ok_or_else(|| "no world is loaded".into())
}

/// Why a command cannot read cell `(x, y)`: it lies outside the loaded sectors.
fn not_loaded((x, y): (i32, i32)) -> String {
    format!("{x},{y} lies outside the loaded sectors, the 3 x 3 about the hero")
}

/// The building at its anchor, as the lines name it.
/// The line of `saves` of the save `file` of the header `header`.
fn save_line(file: &str, header: &crate::saves::Header) -> String {
    // A slot's file holds a name of its own (#1989).
    let named = if header.name == file {
        String::new()
    } else {
        format!(" \"{}\"", header.name)
    };
    format!(
        "{file}{named}: {} the {}, level {}, {:?}",
        header.hero,
        header.class.name(),
        header.level,
        header.difficulty
    )
}

/// The line of `spawn` of the creatures `made` of the type `creature` about the cell `centre`.
fn spawn_line(made: &[Entity], creature: u32, centre: (i32, i32)) -> String {
    let ids: Vec<String> = made.iter().map(ToString::to_string).collect();
    format!(
        "{} creatures of type {creature} about {},{}: {}",
        made.len(),
        centre.0,
        centre.1,
        ids.join(" ")
    )
}

/// The JSON object of `spawn`, of the values of its line ([`spawn_line`]) and the creatures'
/// `levels`, in the order of `made`.
fn spawn_json(
    made: &[Entity],
    creature: u32,
    centre: (i32, i32),
    levels: &[Option<u32>],
) -> serde_json::Value {
    let ids: Vec<String> = made.iter().map(ToString::to_string).collect();
    serde_json::json!({
        "made": ids,
        "type": creature,
        "cell": [centre.0, centre.1],
        "levels": levels,
    })
}

/// The JSON object of `saves` of the save `file` of the header `header`, of the values of its
/// line ([`save_line`]).
fn save_json(file: &str, header: &crate::saves::Header) -> serde_json::Value {
    serde_json::json!({
        "file": file,
        "name": header.name,
        "hero": header.hero,
        "class": header.class.name(),
        "level": header.level,
        "difficulty": format!("{:?}", header.difficulty),
    })
}

fn building((x, y): crate::buildings::Anchor) -> String {
    format!("the building at {x},{y}")
}

/// What `cell-info` tells of a cell of the loaded sectors.
#[derive(Clone, Debug, PartialEq)]
struct CellInfo {
    /// The cell.
    cell: (i32, i32),
    /// What it is.
    about: About,
    /// The places reached from it where it is a pocket, else none.
    pocket: Option<usize>,
    /// What stands in it, in the order of their lines.
    occupants: Vec<Occupant>,
}

impl CellInfo {
    /// Its lines: the cell and its sector, its ground, its heights, its building, a line each of the
    /// inside layers' cells over it, its pocket and what stands in it.
    fn lines(&self) -> Vec<String> {
        let (x, y) = self.cell;
        let (about, pocket) = (&self.about, self.pocket);
        let side = i32::try_from(opensacred_data::world::SIDE).unwrap_or(64);
        let mut lines = vec![format!(
            "cell {x},{y}  sector {},{}  cell {},{} of it",
            x / side,
            y / side,
            x % side,
            y % side
        )];
        let corners = |values: [f32; 4]| {
            values
                .iter()
                .map(|v| format!("{v:.0}"))
                .collect::<Vec<_>>()
                .join(" ")
        };
        let mut ground = vec![
            format!(
                "ground {} (0x{:02X}, flags 0x{:02X})",
                NATURES[usize::from(about.ground >> 4)],
                about.ground,
                about.flags
            ),
            if about.walkable {
                "walkable"
            } else {
                "not walkable"
            }
            .to_owned(),
        ];
        for (holds, what) in [
            (about.flown_over, "flown over"),
            (about.entrance, "an entrance"),
            (about.bridged, "a bridge"),
            (about.closed, "closed by a trigger"),
        ] {
            if holds {
                ground.push(what.to_owned());
            }
        }
        lines.push(ground.join(", "));
        lines.push(format!(
            "heights {}  standing {}",
            corners(about.heights),
            corners(about.standing)
        ));
        lines.push(match about.building {
            Some(anchor) => format!("of {}", building(anchor)),
            None => "of no building".into(),
        });
        for inside in &about.inside {
            let mut line = vec![format!(
                "{}{}",
                crate::overlay::place(Some(inside.level)),
                match inside.floor {
                    Some((anchor, floor)) => format!(", floor {floor} of {}", building(anchor)),
                    None => String::new(),
                }
            )];
            line.push(
                if inside.walkable {
                    "walkable"
                } else {
                    "not walkable"
                }
                .to_owned(),
            );
            if inside.room {
                line.push("a room".into());
            }
            if inside.exit {
                line.push("an exit".into());
            }
            if let Some((floors, [dx, dy])) = inside.stair {
                let way = if floors > 0 { "up" } else { "down" };
                line.push(format!("a stair {way} {} by {dx:+},{dy:+}", floors.abs()));
            }
            if inside.flown_over {
                line.push("flown over".into());
            }
            if inside.closed {
                line.push("closed by a trigger".into());
            }
            lines.push(line.join(", "));
        }
        lines.push(match pocket {
            Some(places) => format!("a pocket: {places} places reached from it"),
            None => "no pocket: the hero walks on from it".into(),
        });
        if self.occupants.is_empty() {
            lines.push("nothing stands in it".into());
        } else {
            lines.extend(
                self.occupants
                    .iter()
                    .map(|occupant| format!("in it: {}", occupant.line())),
            );
        }
        lines
    }

    /// Its JSON, of the values of its lines ([`Self::lines`]).
    fn json(&self) -> serde_json::Value {
        let side = i32::try_from(opensacred_data::world::SIDE).unwrap_or(64);
        let (x, y) = self.cell;
        let about = &self.about;
        let inside: Vec<serde_json::Value> = about
            .inside
            .iter()
            .map(|inside| {
                serde_json::json!({
                    "layer": [inside.level.0, inside.level.1, inside.level.2],
                    "floor": inside.floor.map(|((bx, by), floor)| {
                        serde_json::json!({ "building": [bx, by], "floor": floor })
                    }),
                    "walkable": inside.walkable,
                    "room": inside.room,
                    "exit": inside.exit,
                    "stair": inside.stair.map(|(floors, [dx, dy])| {
                        serde_json::json!({ "floors": floors, "by": [dx, dy] })
                    }),
                    "flown_over": inside.flown_over,
                    "closed": inside.closed,
                })
            })
            .collect();
        serde_json::json!({
            "cell": [x, y],
            "sector": [x / side, y / side],
            "in_sector": [x % side, y % side],
            "ground": NATURES[usize::from(about.ground >> 4)],
            "ground_byte": about.ground,
            "flags": about.flags,
            "walkable": about.walkable,
            "flown_over": about.flown_over,
            "entrance": about.entrance,
            "bridged": about.bridged,
            "closed": about.closed,
            "heights": about.heights,
            "standing": about.standing,
            "building": about.building.map(|(bx, by)| [bx, by]),
            "inside": inside,
            "pocket": self.pocket,
            "occupants": self.occupants.iter().map(Occupant::json).collect::<Vec<_>>(),
        })
    }
}

/// The hero, a creature or an object standing in a cell, as `cell-info` tells it.
#[derive(Clone, Debug, PartialEq)]
struct Occupant {
    /// Its id, none for the hero.
    id: Option<Entity>,
    /// A creature's type, level and whether it is hostile.
    creature: Option<(u32, u32, bool)>,
    /// Whether it is an object.
    object: bool,
    /// Its health and its most.
    health: Option<(u32, u32)>,
    /// A door's: whether it is open.
    door: Option<bool>,
    /// The inside layer where it stands in the way, by its name.
    place: Option<String>,
    /// Its model's file's stem.
    model: Option<String>,
}

impl Occupant {
    /// Its line: the hero or its id, then what it is.
    fn line(&self) -> String {
        let mut line = vec![match self.id {
            Some(id) => id.to_string(),
            None => "the hero".to_owned(),
        }];
        if let Some((creature, level, hostile)) = self.creature {
            line.push(format!("type {creature} level {level}"));
            line.push(if hostile { "hostile" } else { "peaceful" }.to_owned());
        } else if self.object {
            line.push("an object".into());
        }
        if let Some((current, most)) = self.health {
            line.push(format!("health {current}/{most}"));
        }
        if let Some(open) = self.door {
            line.push(
                if open {
                    "an open door"
                } else {
                    "a closed door"
                }
                .to_owned(),
            );
        }
        line.extend(self.place.iter().cloned());
        line.extend(self.model.iter().cloned());
        line.join("  ")
    }

    /// Its JSON, of the values of its line ([`Self::line`]).
    fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id.map(|id| id.to_string()),
            "hero": self.id.is_none(),
            "type": self.creature.map(|(creature, _, _)| creature),
            "level": self.creature.map(|(_, level, _)| level),
            "hostile": self.creature.map(|(_, _, hostile)| hostile),
            "object": self.object,
            "health": self.health.map(|(current, most)| [current, most]),
            "door": self.door.map(|open| if open { "open" } else { "closed" }),
            "place": self.place,
            "model": self.model,
        })
    }
}

/// What stands in `cell`: the hero, the creatures and the objects there, in the order of their
/// lines.
fn occupants(world: &mut World, cell: (i32, i32)) -> Vec<Occupant> {
    let server = world.get_resource::<AssetServer>().cloned();
    let mut found = world.query::<(
        Entity,
        &Transform,
        Has<Body>,
        Option<&ai::Mind>,
        Option<&fight::Health>,
        Option<&npcs::Object>,
        Option<&npcs::Door>,
        Option<&crowd::InTheWay>,
        Option<&WorldAssetRoot>,
    )>();
    let mut listed = Vec::new();
    for (entity, transform, hero, mind, health, object, door, way, root) in found.iter(world) {
        let at = object.map_or(transform.translation, |object| object.at);
        if paths::cell_of(at.x, at.z) != cell || !(hero || mind.is_some() || object.is_some()) {
            continue;
        }
        let model = root
            .zip(server.as_ref())
            .and_then(|(root, server)| server.get_path(root.0.id()))
            .and_then(|path| {
                path.path()
                    .file_stem()
                    .map(|stem| stem.to_string_lossy().into_owned())
            });
        listed.push(Occupant {
            id: (!hero).then_some(entity),
            creature: mind.map(|mind| (mind.creature, mind.level, mind.hostile())),
            object: object.is_some(),
            health: health.map(|health| (health.current, health.most)),
            door: door.map(|door| door.open),
            place: way
                .filter(|way| way.level.is_some())
                .map(|way| crate::overlay::place(way.level)),
            model,
        });
    }
    listed.sort_by_key(Occupant::line);
    listed
}

/// Saves `keys` of the settings, as they are now.
fn save(world: &mut World, keys: &[&str]) -> Result<(), String> {
    let settings = world.resource::<Settings>().clone();
    world
        .resource_mut::<SettingsFile>()
        .save(&settings, keys)
        .map_err(|e| format!("{e:#}"))
}

/// Sets a debug panel's setting, or toggles it, and keeps it.
fn panel(world: &mut World, on: Option<Switch>, key: &str, log: bool) -> Result<Outcome, String> {
    let mut settings = world.resource_mut::<Settings>();
    let shown = if log {
        &mut settings.debug.log
    } else {
        &mut settings.debug.overlay
    };
    *shown = match on {
        Some(Switch::On) => true,
        Some(Switch::Off) => false,
        None => !*shown,
    };
    let shown = *shown;
    save(world, &[key])?;
    Ok(Outcome::say(if shown { "shown" } else { "hidden" }))
}

/// Does `command`.
fn execute(world: &mut World, command: Command) -> Result<Outcome, String> {
    let side = opensacred_data::world::SIDE as f32;
    match command {
        Command::NewGame(game) => {
            // The first windows closed as the original's driver closes them, unless left open.
            if game.leave_open {
                world.remove_resource::<crate::talk::CloseFirst>();
            } else {
                world.insert_resource(crate::talk::CloseFirst);
            }
            let game = world
                .get_resource::<Shows>()
                .copied()
                .unwrap_or_default()
                .fill(game);
            world.insert_resource(Request(game));
            set_state(world, AppState::Loading);
            Ok(Outcome::say("a new game loads"))
        }
        Command::Menu => {
            set_state(world, AppState::Menu);
            Ok(Outcome::say("to the main menu"))
        }
        Command::Save { name } => {
            in_game(world)?;
            let path = crate::saves::save(world, &name).map_err(|e| format!("{e:#}"))?;
            Ok(Outcome::say(format!(
                "{} saves in {} once its picture is taken",
                name.trim(),
                path.display()
            )))
        }
        Command::Load { name } => {
            let header = crate::saves::load_named(world, &name).map_err(|e| format!("{e:#}"))?;
            Ok(Outcome::say(format!(
                "{} loads: {} the {}, level {}",
                header.name,
                header.hero,
                header.class.name(),
                header.level
            )))
        }
        Command::Saves => {
            let saves = crate::saves::saves(world);
            let mut lines: Vec<String> = saves
                .iter()
                .map(|(file, header)| save_line(file, header))
                .collect();
            if lines.is_empty() {
                lines.push("no saves".into());
            }
            let listed: Vec<serde_json::Value> = saves
                .iter()
                .map(|(file, header)| save_json(file, header))
                .collect();
            Ok(Outcome::made(lines, serde_json::json!({ "saves": listed })))
        }
        Command::Quit => {
            crate::coverage::keep(world);
            world.write_message(AppExit::Success);
            Ok(Outcome::say("quitting"))
        }
        Command::Sector { at: (x, y) } => {
            teleport(
                world,
                iso::ground((x as f32 + 0.5) * side, (y as f32 + 0.5) * side),
                Arrival::Nearest,
            )?;
            Ok(Outcome::say("the hero lands there once its sectors are in"))
        }
        Command::Cell { at, floor } => {
            in_game(world)?;
            let (x, y) = cell_at(world, Some(at))?;
            // A floor that no building has at a cell of the loaded sectors; farther, `hero::land`
            // tells it once the sectors are in.
            if let (Some(floor @ 1..), Ok(heights)) = (floor, heights(world))
                && heights.about((x, y)).is_some()
                && heights.on_floor((x, y), usize::from(floor)).is_none()
            {
                return Err(format!("no building's floor {floor} holds {x},{y}"));
            }
            teleport(
                world,
                iso::ground(x as f32 + 0.5, y as f32 + 0.5),
                Arrival::On(floor),
            )?;
            let on = match floor {
                None => String::new(),
                Some(0) => " on the ground".into(),
                Some(floor) => format!(" on floor {floor}"),
            };
            Ok(Outcome::say(format!(
                "the hero stands on {x},{y}{on} once its sectors are in"
            )))
        }
        Command::CellInfo { at } => {
            in_game(world)?;
            let cell = cell_at(world, at)?;
            let heights = heights(world)?;
            let about = heights.about(cell).ok_or_else(|| not_loaded(cell))?;
            let level = if about.walkable {
                None
            } else {
                heights.level_of(cell)
            };
            let pocket = heights.pocket(cell, level);
            let info = CellInfo {
                cell,
                about,
                pocket,
                occupants: occupants(world, cell),
            };
            Ok(Outcome::made(info.lines(), info.json()))
        }
        Command::Nearest { at } => {
            in_game(world)?;
            let (x, y) = cell_at(world, at)?;
            let heights = heights(world)?;
            if heights.about((x, y)).is_none() {
                return Err(not_loaded((x, y)));
            }
            Ok(Outcome::say(match heights.landing((x, y)) {
                Some(Landing::On(None)) => format!("{x},{y} itself, on the ground"),
                Some(Landing::On(level)) => match heights.floor(level) {
                    Some((anchor, floor)) => {
                        format!(
                            "{x},{y} itself, in a room of floor {floor} of {}",
                            building(anchor)
                        )
                    }
                    None => format!("{x},{y} itself, {}", crate::overlay::place(level)),
                },
                Some(Landing::Near((nx, ny))) => format!(
                    "{nx},{ny} on the ground, {:+},{:+} from {x},{y}",
                    nx - x,
                    ny - y
                ),
                None => format!("no cell within {LANDING_REACH} of {x},{y} can be walked on from"),
            }))
        }
        Command::Go { to } => {
            in_game(world)?;
            let mut bodies = world.query::<(&Transform, &mut Body)>();
            let (transform, mut body) = bodies
                .iter_mut(world)
                .next()
                .ok_or("the hero is not in the world yet")?;
            let target = match to {
                Goal::Cell(x, y) => iso::ground(x as f32 + 0.5, y as f32 + 0.5),
                Goal::By(dx, dy) => transform.translation + iso::ground(dx, dy),
            };
            body.send(target);
            Ok(Outcome::say("the hero goes"))
        }
        Command::Gait { gait } => {
            in_game(world)?;
            let mut hero = world.get_resource_mut::<Hero>().ok_or("no hero")?;
            hero.walking = matches!(gait, GaitArg::Walk);
            hero.gait = if hero.walking { Gait::Walk } else { Gait::Run };
            Ok(Outcome::say(format!("{gait:?}").to_lowercase()))
        }
        Command::Zoom { zoom } => {
            let zoom = zoom.clamp(*iso::ZOOM.start(), *iso::ZOOM.end());
            let mut cameras =
                world.query_filtered::<&mut Projection, (With<Camera3d>, Without<iso::Apart>)>();
            for mut projection in cameras.iter_mut(world) {
                if let Projection::Orthographic(ortho) = &mut *projection {
                    ortho.scale = zoom;
                }
            }
            Ok(Outcome::say(format!("zoom {zoom:.2}")))
        }
        Command::Time { time } => {
            in_game(world)?;
            world.insert_resource(time);
            Ok(Outcome::say("the clock is set"))
        }
        Command::Setrain { value } => set_weather(world, Event::Rain(value)),
        Command::Setfog { value } => set_weather(world, Event::Fog(value)),
        Command::Setsnow { value } => set_weather(world, Event::Snow(value)),
        Command::Setquake { value } => set_weather(world, Event::Quake(value)),
        Command::Music { on } => {
            in_game(world)?;
            match on {
                Switch::On if world.contains_resource::<music::Music>() => {
                    Ok(Outcome::say("the music is on"))
                }
                Switch::On => {
                    let shared = world.resource::<Data>().0.clone();
                    let sound = world.resource::<crate::sound::Index>().clone();
                    let music = music::Music::new(&shared.world, &sound.0);
                    let atmosphere = atmosphere::Atmosphere::default();
                    world.insert_resource(music);
                    world.insert_resource(atmosphere);
                    Ok(Outcome::say("the music is on"))
                }
                Switch::Off => {
                    world
                        .run_system_cached(music::leave)
                        .map_err(|e| e.to_string())?;
                    world
                        .run_system_cached(atmosphere::leave)
                        .map_err(|e| e.to_string())?;
                    world.remove_resource::<music::Music>();
                    world.remove_resource::<atmosphere::Atmosphere>();
                    Ok(Outcome::say("the music is off"))
                }
            }
        }
        Command::Movie { names } => {
            if let Some(name) = names.iter().find(|name| !crate::movies::exists(name)) {
                return Err(format!("no movie {name}"));
            }
            let plays = if names.len() == 1 {
                "the movie plays"
            } else {
                "the movies play"
            };
            world.write_message(crate::movies::Show::of(names));
            Ok(Outcome::say(plays))
        }
        Command::Movies { on } => {
            let on = on == Switch::On;
            world.insert_resource(crate::movies::Automatic(on));
            Ok(Outcome::say(if on {
                "the movies play"
            } else {
                "the movies are off"
            }))
        }
        Command::Pause { on } => {
            in_game(world)?;
            let play = match on {
                Switch::On => {
                    world.resource_mut::<Still>().0 = true;
                    Play::Paused
                }
                Switch::Off => Play::Running,
            };
            world.resource_mut::<NextState<Play>>().set(play);
            Ok(Outcome::say(format!("{play:?}").to_lowercase()))
        }
        Command::Step { n } => {
            in_game(world)?;
            let pausing = world.get_resource::<NextState<Play>>().is_some_and(|next| {
                matches!(
                    *next,
                    NextState::Pending(Play::Paused) | NextState::PendingIfDifferent(Play::Paused)
                )
            });
            let paused = world
                .get_resource::<State<Play>>()
                .is_some_and(|play| *play.get() == Play::Paused);
            if !paused && !pausing {
                return Err("the game is not paused: pause on first".into());
            }
            world.resource_mut::<Stepping>().add(n);
            Ok(Outcome {
                lines: vec![format!("{n} steps")],
                wait: Some(Wait::Steps { n }),
                json: None,
            })
        }
        Command::Screenshot { file } => {
            screenshot::save(world, file.clone());
            Ok(Outcome::say(format!("saving {}", file.display())))
        }
        Command::Record { dir, frames } => {
            let made = crate::screenshot::recording_dir(&dir);
            std::fs::create_dir_all(made)
                .map_err(|e| format!("creating {}: {e}", made.display()))?;
            let line = format!("recording {frames} frames to {}", dir.display());
            // In a game from the moment its scene is ready, in a menu from the next frame (#2491).
            let recording = Recording::new(dir, 0, frames, false);
            world.insert_resource(if in_game(world).is_ok() {
                recording
            } else {
                recording.now()
            });
            Ok(Outcome::say(line))
        }
        Command::Benchmark { seconds } => {
            in_game(world)?;
            world.insert_resource(Benchmark::new(seconds, false));
            Ok(Outcome::say(format!("measuring for {seconds} s")))
        }
        Command::Window {
            mode,
            width,
            height,
        } => {
            let mut keys = vec!["display.mode"];
            let mut settings = world.resource_mut::<Settings>();
            settings.display.mode = mode;
            if let Some(width) = width {
                settings.display.width = width;
                keys.push("display.width");
            }
            if let Some(height) = height {
                settings.display.height = height;
                keys.push("display.height");
            }
            save(world, &keys)?;
            Ok(Outcome::say(format!("{mode:?}").to_lowercase()))
        }
        Command::Overlay { on } => panel(world, on, "debug.overlay", false),
        Command::Log { on } => panel(world, on, "debug.log", true),
        Command::Events { on, kinds } => {
            let mut events = world
                .get_resource_mut::<crate::events::Events>()
                .ok_or("no channel of events")?;
            events.turn(&kinds, on == Switch::On);
            let taken: Vec<&str> = events.taken().map(crate::events::Kind::name).collect();
            Ok(Outcome::say(if taken.is_empty() {
                "no events taken".to_owned()
            } else {
                format!("taking {}", taken.join(", "))
            }))
        }
        Command::Coverage { on } => {
            let report = crate::coverage::command(world, on.map(|on| on == Switch::On))?;
            Ok(Outcome::made(report.lines(), report.json()))
        }
        Command::Stage {
            creature: None,
            action: None,
            ..
        } => {
            world.remove_resource::<crate::stage::Next>();
            world.insert_resource(Request(crate::stage::bare_game()));
            set_state(world, AppState::Loading);
            Ok(Outcome::say("the stand loads"))
        }
        Command::Stage {
            creature: Some(creature),
            clip,
            heading,
            weapons,
            action: None,
        } => {
            let data = world
                .get_resource::<crate::game::Data>()
                .ok_or("the assets are not read yet")?;
            let listing = crate::stage::list(&data.0, creature)?;
            if let Some(item) = crate::stage::unheld(&data.0, &weapons)? {
                return Err(format!("item {item} is neither a weapon nor a shield"));
            }
            let clip = match clip {
                None => None,
                Some(asked) => match listing.clip(&asked) {
                    Some(name) => Some(name.to_owned()),
                    None => {
                        crate::stage::missing(world, creature, &asked);
                        return Err(format!("creature {creature} has no clip {asked}"));
                    }
                },
            };
            let subject = crate::stage::Subject::Creature {
                creature,
                clip,
                heading,
                items: weapons,
            };
            let shown = shown_on_stand(&subject);
            Ok(stage_show(world, subject, shown))
        }
        Command::Stage {
            action:
                Some(StageAction::Hero {
                    class,
                    set,
                    clip,
                    heading,
                }),
            ..
        } => {
            let data = world
                .get_resource::<crate::game::Data>()
                .ok_or("the assets are not read yet")?;
            let subject = match crate::stage::hero(&data.0, class, set, clip.as_deref(), heading) {
                Ok(subject) => subject,
                Err(crate::stage::Unshown::Missing(clip)) => {
                    let creature = class.creature();
                    crate::stage::missing(world, creature, &clip);
                    return Err(if clip.is_empty() {
                        format!("creature {creature} has no standing clip in the set {set}")
                    } else {
                        format!("creature {creature} has no clip {clip}")
                    });
                }
                Err(crate::stage::Unshown::Refused(why)) => {
                    crate::stage::clear(world);
                    return Err(why);
                }
            };
            let shown = format!(
                "the {} in its weapon set {set}: {}",
                class.name(),
                shown_on_stand(&subject)
            );
            Ok(stage_show(world, subject, shown))
        }
        Command::Stage {
            action: Some(StageAction::Sheet { file, frames }),
            ..
        } => Ok(Outcome::say(crate::stage::sheet(world, file, frames)?)),
        Command::Stage {
            action: Some(StageAction::Poses { frames }),
            ..
        } => {
            let poses = crate::stage::poses(world, frames)?;
            Ok(Outcome::made(poses.lines(), poses.json()))
        }
        Command::Stage {
            action: Some(StageAction::Off),
            ..
        } => {
            if !world.contains_resource::<crate::stage::Stand>() {
                return Err("no stand stands".into());
            }
            set_state(world, AppState::Menu);
            Ok(Outcome::say("to the main menu"))
        }
        Command::Stage {
            action:
                Some(StageAction::List {
                    of: Some(StageListed::Hero { class }),
                    ..
                }),
            ..
        } => {
            let data = world
                .get_resource::<crate::game::Data>()
                .ok_or("the assets are not read yet")?;
            let listing = crate::stage::list_hero(&data.0, class)?;
            Ok(Outcome::made(listing.lines(), listing.json()))
        }
        Command::Stage {
            action: Some(StageAction::List { creature, of: None }),
            ..
        } => {
            let data = world
                .get_resource::<crate::game::Data>()
                .ok_or("the assets are not read yet")?;
            let Some(creature) = creature else {
                let types = crate::stage::types(&data.0)?;
                let lines = types
                    .iter()
                    .map(|(creature, model)| format!("creature {creature}: {model}"))
                    .collect();
                let json = serde_json::json!({
                    "creatures": types
                        .iter()
                        .map(|(creature, model)| serde_json::json!({
                            "creature": creature,
                            "model": model,
                        }))
                        .collect::<Vec<_>>(),
                });
                return Ok(Outcome::made(lines, json));
            };
            let listing = crate::stage::list(&data.0, creature)?;
            Ok(Outcome::made(listing.lines(), listing.json()))
        }
        Command::Ui { action } => Ok(match action {
            None => Outcome::of(crate::ui_tree::list(world)),
            Some(UiAction::Press {
                window,
                control,
                button,
            }) => {
                let button = match button {
                    Pressed::Left => MouseButton::Left,
                    Pressed::Right => MouseButton::Right,
                };
                Outcome::say(crate::ui_tree::press(world, &window, &control, button)?)
            }
            Some(UiAction::Dump) => Outcome::of(crate::ui_tree::dump(world)),
        }),
        Command::Keys { on } => {
            let mut help = world.get_resource_mut::<Help>().ok_or("no help")?;
            help.shown = match on {
                Some(Switch::On) => true,
                Some(Switch::Off) => false,
                None => !help.shown,
            };
            Ok(Outcome::say(if help.shown { "shown" } else { "hidden" }))
        }
        Command::Console { on } => {
            let mut console = world.get_resource_mut::<Console>().ok_or("no console")?;
            let open = match on {
                Some(Switch::On) => true,
                Some(Switch::Off) => false,
                None => !console.is_open(),
            };
            console.set_open(open);
            Ok(Outcome::say(if open { "open" } else { "closed" }))
        }
        Command::Creatures { radius } => {
            in_game(world)?;
            let creatures = debug::creatures(world, radius.unwrap_or(20))?;
            Ok(Outcome::made(creatures.lines(), creatures.json()))
        }
        Command::Doings { radius } => {
            in_game(world)?;
            let listed = crate::doings::dump(world, radius.unwrap_or(20));
            let lines = listed.iter().map(crate::doings::Listed::line).collect();
            let creatures = listed
                .iter()
                .map(crate::doings::Listed::json)
                .collect::<Result<Vec<_>, _>>()?;
            Ok(Outcome::made(
                lines,
                serde_json::json!({ "creatures": creatures }),
            ))
        }
        Command::Unsaved { radius } => {
            in_game(world)?;
            let radius = radius.unwrap_or(20);
            let listed = crate::doings::unsaved_list(world, radius);
            let lines = listed
                .iter()
                .map(crate::doings::UnsavedListed::line)
                .collect();
            let creatures: Vec<serde_json::Value> = listed
                .iter()
                .map(crate::doings::UnsavedListed::json)
                .collect::<Result<_, _>>()?;
            Ok(Outcome::made(
                lines,
                serde_json::json!({ "radius": radius, "creatures": creatures }),
            ))
        }
        Command::Stashes { radius } => {
            in_game(world)?;
            let near = crate::stashes::near(world, radius.unwrap_or(20))?;
            Ok(Outcome::made(near.lines(), near.json()))
        }
        Command::Stats { id } => {
            in_game(world)?;
            let id = id.map(|id| debug::creature(world, &id)).transpose()?;
            let stats = debug::stats(world, id)?;
            Ok(Outcome::made(stats.lines(), stats.json()))
        }
        Command::Spawn {
            creature,
            at,
            count,
            level,
            rank,
            hostile,
            peaceful,
            immortal,
        } => {
            in_game(world)?;
            let centre = cell_at(world, at)?;
            let hero = hero_cell(world)?;
            // About the hero, on its floor; at a cell it names, on the ground.
            let on = match at {
                None | Some(At::By(..)) => world
                    .query::<&Body>()
                    .iter(world)
                    .next()
                    .and_then(Body::level),
                Some(At::Cell(..)) => None,
            };
            let heights = heights(world)?;
            let floor = heights.floor(on).map_or(0, |(_, floor)| i32::from(floor));
            let cells: Vec<(u32, u32)> = debug::rings(centre, count, hero)
                .into_iter()
                .filter_map(|(x, y)| Some((u32::try_from(x).ok()?, u32::try_from(y).ok()?)))
                .collect();
            let request = npcs::Spawn {
                creature,
                cells,
                floor,
                level,
                rank: match rank {
                    None => fight::Rank::Common,
                    Some(RankArg::Champion) => fight::Rank::Champion,
                    Some(RankArg::Boss) => fight::Rank::Boss,
                },
                hostile: match (hostile, peaceful) {
                    (true, _) => Some(true),
                    (_, true) => Some(false),
                    _ => None,
                },
                immortal,
                roams: false,
                heading: None,
                items: Vec::new(),
            };
            let made = world
                .run_system_cached_with(npcs::spawn_creatures, request)
                .map_err(|e| e.to_string())??;
            // Each one's level as `creatures` gives it: a cell's sector levels its own.
            let levels: Vec<Option<u32>> = made
                .iter()
                .map(|&id| {
                    let entity = world.get_entity(id).ok()?;
                    entity
                        .get::<fight::Health>()
                        .map(|health| health.level)
                        .or_else(|| entity.get::<crate::ai::Mind>().map(|mind| mind.level))
                })
                .collect();
            Ok(Outcome::made(
                vec![spawn_line(&made, creature, centre)],
                spawn_json(&made, creature, centre, &levels),
            ))
        }
        Command::Kill { radius } => {
            in_game(world)?;
            hero_cell(world)?;
            let lines = world
                .run_system_cached_with(fight::kill, radius.unwrap_or(5))
                .map_err(|e| e.to_string())??;
            Ok(Outcome::of(lines))
        }
        Command::Item {
            item,
            at,
            level,
            key,
            amount,
            plain,
        } => {
            in_game(world)?;
            let (x, y) = cell_at(world, at)?;
            // About the hero, on its floor; at a cell it names, on the ground.
            let on = match at {
                None | Some(At::By(..)) => world
                    .query::<&Body>()
                    .iter(world)
                    .next()
                    .and_then(Body::level),
                Some(At::Cell(..)) => None,
            };
            let mut point = iso::ground(x as f32 + 0.5, y as f32 + 0.5);
            if let Some(height) = heights(world)?.standing(point.x, point.z, on) {
                point.y = height;
            }
            let throw = crate::drops::Throw {
                item,
                at: (point, on),
                level,
                key,
                amount,
                plain,
            };
            let line = world
                .run_system_cached_with(crate::drops::throw_item, throw)
                .map_err(|e| e.to_string())??;
            Ok(Outcome::say(line))
        }
        Command::Wear {
            item,
            slot,
            off,
            discard,
        } => {
            in_game(world)?;
            let dress = match (item, off) {
                (Some(item), _) => crate::equipment::Dress::On {
                    item,
                    slot,
                    discard,
                },
                (None, Some(slot)) => crate::equipment::Dress::Off { slot, discard },
                (None, None) => crate::equipment::Dress::List,
            };
            let wear = world
                .run_system_cached_with(crate::equipment::dress_by_command, dress)
                .map_err(|e| e.to_string())??;
            let stats = if dress == crate::equipment::Dress::List {
                None
            } else {
                crate::equipment::refit_now(world)?;
                Some(debug::stats(world, None)?)
            };
            let mut lines = wear.lines();
            lines.extend(stats.iter().flat_map(debug::Stats::lines));
            let mut json = wear.json();
            json["stats"] = stats
                .as_ref()
                .map_or(serde_json::Value::Null, debug::Stats::json);
            Ok(Outcome::made(lines, json))
        }
        Command::Pack { action } => {
            in_game(world)?;
            let op = match action {
                None => sweep::PackOp::List,
                Some(PackAction::Clear) => sweep::PackOp::Clear,
                Some(PackAction::Give {
                    item,
                    level,
                    key,
                    plain,
                }) => sweep::PackOp::Give {
                    item,
                    level,
                    key,
                    plain,
                },
            };
            let (lines, json) = sweep::pack_command(world, op)?;
            Ok(Outcome::made(lines, json))
        }
        Command::Socket {
            slot,
            item,
            pack,
            level,
            key,
            plain,
            tier,
            clear,
        } => {
            in_game(world)?;
            let (lines, json) = sweep::socket_command(
                world,
                sweep::SocketRequest {
                    slot,
                    pack_key: pack,
                    item,
                    level,
                    key,
                    plain,
                    tier,
                    clear,
                },
            )?;
            Ok(Outcome::made(lines, json))
        }
        Command::UseItem {
            item,
            key,
            follower,
        } => {
            in_game(world)?;
            let (lines, json) = sweep::use_command(world, item, key, follower)?;
            Ok(Outcome::made(lines, json))
        }
        Command::Export { slot } => {
            in_game(world)?;
            let path = crate::exports::export(world, slot).map_err(|e| format!("{e:#}"))?;
            Ok(Outcome::say(format!(
                "the hero is exported to the slot {slot}: {}",
                path.display()
            )))
        }
        Command::Exports { action } => {
            let dir = crate::exports::directory(world)
                .ok_or_else(|| "no directory for the heroes".to_owned())?;
            let mut lines = Vec::new();
            if action == Some(ExportsAction::Restore) {
                let shipped = crate::exports::shipped(world);
                if shipped.is_empty() {
                    return Err("no installation's heroes to write".to_owned());
                }
                let written =
                    crate::exports::restore(&dir, &shipped).map_err(|e| format!("{e:#}"))?;
                lines.push(format!("{written} of the installation's heroes written"));
            }
            let listed = crate::exports::list(&dir);
            lines.push(format!("{} heroes in {}", listed.len(), dir.display()));
            for (slot, character) in listed {
                lines.push(format!(
                    "{slot}: {} the {:?}, level {}, experience {}, wins {:?}",
                    character.name,
                    character.class,
                    character.level(),
                    character.experience.points,
                    character.wins.0
                ));
            }
            Ok(Outcome::of(lines))
        }
        Command::Win => {
            // Marks only the current difficulty won (docs/decisions/interface.md, "Console
            // commands replace the original's cheats").
            in_game(world)?;
            let difficulty = world
                .get_resource::<crate::game::Difficulty>()
                .map_or_else(Default::default, |difficulty| difficulty.0);
            let mut wins = world.get_resource_or_insert_with(crate::statistics::Wins::default);
            wins.win(difficulty);
            Ok(Outcome::say(format!(
                "the hero wins on {difficulty:?}; wins by the difficulty {:?}",
                wins.0.0
            )))
        }
        Command::Level { level } => {
            in_game(world)?;
            let start = match level {
                0 | 1 => 0,
                level => opensacred_rules::fight::level_end(level - 1),
            };
            Ok(Outcome::say(experience(world, start, false)?))
        }
        Command::Experience { points } => {
            in_game(world)?;
            let (add, number) = match points.strip_prefix('+') {
                Some(number) => (true, number),
                None => (false, points.as_str()),
            };
            let number: u64 = number
                .parse()
                .map_err(|e| format!("{points}: {e} (N or +N)"))?;
            Ok(Outcome::say(experience(world, number, add)?))
        }
        Command::Attack { id } => {
            in_game(world)?;
            let id = id.map(|id| debug::creature(world, &id)).transpose()?;
            Ok(Outcome::say(attack(world, id)?))
        }
        Command::Take => {
            in_game(world)?;
            Ok(Outcome::say(crate::pickup::take_nearest(world)?))
        }
        Command::Ride { id } => {
            in_game(world)?;
            let id = id.map(|id| debug::creature(world, &id)).transpose()?;
            Ok(Outcome::say(crate::riding::ride(world, id)?))
        }
        Command::Collect => {
            in_game(world)?;
            Ok(Outcome::say(crate::pickup::start_collecting(world)?))
        }
        Command::Talk { id } => {
            in_game(world)?;
            let id = id.map(|id| debug::creature(world, &id)).transpose()?;
            Ok(Outcome::say(crate::talk::talk_to(world, id)?))
        }
        Command::Answer { button } => {
            in_game(world)?;
            let out = crate::talk::answer_json(world, button)?;
            Ok(Outcome::made(out.lines, out.json))
        }
        Command::Hire { id } => {
            in_game(world)?;
            let id = debug::creature(world, &id)?;
            Ok(Outcome::say(debug::hire(world, id)?))
        }
        Command::Heal { id, to } => {
            in_game(world)?;
            let id = id.map(|id| debug::creature(world, &id)).transpose()?;
            Ok(Outcome::say(debug::heal(world, id, to)?))
        }
        Command::Effect {
            effect,
            value,
            clear,
            whole,
            seconds,
            art,
            level,
            id,
        } => {
            in_game(world)?;
            let id = id.map(|id| debug::creature(world, &id)).transpose()?;
            if clear {
                return Ok(Outcome::say(debug::clear_effects(world, id)?));
            }
            let (Some(effect), Some(value)) = (effect, value) else {
                return Err("give EFFECT and VALUE, or --clear".into());
            };
            let effect = opensacred_rules::fight::Effect {
                id: effect,
                whole,
                value,
                art,
                level,
            };
            Ok(Outcome::say(debug::effect(world, id, effect, seconds)?))
        }
        Command::Hold { id, on, seconds } => {
            in_game(world)?;
            let id = debug::creature(world, &id)?;
            Ok(Outcome::say(debug::hold(
                world,
                id,
                on != Some(Switch::Off),
                seconds,
            )?))
        }
        Command::God { on } => {
            in_game(world)?;
            let on = hero_switch::<fight::Immortal>(world, on)?;
            Ok(Outcome::say(if on {
                "the hero takes no damage"
            } else {
                "the hero takes damage"
            }))
        }
        Command::Fly { on } => {
            in_game(world)?;
            let on = hero_switch::<Flies>(world, on)?;
            Ok(Outcome::say(if on {
                "the hero flies"
            } else {
                "the hero walks"
            }))
        }
        Command::RevealMap => {
            in_game(world)?;
            let shared = world.get_resource::<Data>().ok_or("no world")?.0.clone();
            world.init_resource::<crate::explored::Land>();
            world.init_resource::<crate::explored::MapSectors>();
            let count = world.resource_scope(|world, mut land: Mut<crate::explored::Land>| {
                let mut sectors = world.resource_mut::<crate::explored::MapSectors>();
                crate::explored::reveal_all(&shared.world, &mut land, &mut sectors)
            });
            Ok(Outcome::say(format!("revealed {count} sectors")))
        }
        Command::Drop { times } => {
            in_game(world)?;
            let line = crate::drops::drop_nearest(world, times.unwrap_or(1))?;
            Ok(Outcome::say(line))
        }
        Command::Script { function } => {
            in_game(world)?;
            let out = crate::scripts::run_function_json(world, &function)?;
            Ok(Outcome::made(out.lines, out.json))
        }
        Command::Quest { action, quest } => {
            in_game(world)?;
            let transition = match action {
                QuestAction::SetUp => opensacred_rules::quests::Transition::SetUp,
                QuestAction::Trigger => opensacred_rules::quests::Transition::Trigger,
                QuestAction::Exit => opensacred_rules::quests::Transition::Exit,
                QuestAction::Lose => opensacred_rules::quests::Transition::Lose,
            };
            let out = crate::scripts::run_transition_json(world, transition, quest)?;
            Ok(Outcome::made(out.lines, out.json))
        }
        Command::Quests => {
            in_game(world)?;
            let out = crate::scripts::quests_command(world)?;
            Ok(Outcome::made(out.lines, out.json))
        }
        Command::Vars { name } => {
            in_game(world)?;
            let out = crate::scripts::vars_command(world, name.as_deref())?;
            Ok(Outcome::made(out.lines, out.json))
        }
        Command::Tooltip { target } => {
            in_game(world)?;
            let query = match target {
                TooltipAction::Item {
                    item,
                    level,
                    key,
                    plain,
                    buying,
                } => inspect::TooltipQuery::Item {
                    item,
                    level,
                    key,
                    plain,
                    buying,
                },
                TooltipAction::Worn { slot } => inspect::TooltipQuery::Worn { slot },
                TooltipAction::Art { art, next } => inspect::TooltipQuery::Art { art, next },
                TooltipAction::Skill { skill, level } => {
                    inspect::TooltipQuery::Skill { skill, level }
                }
                TooltipAction::Sets => inspect::TooltipQuery::Sets,
            };
            let (lines, json) = inspect::tooltip_command(world, query)?;
            Ok(Outcome::made(lines, json))
        }
        Command::BonusList => {
            in_game(world)?;
            let (lines, json) = inspect::bonus_list_command(world)?;
            Ok(Outcome::made(lines, json))
        }
        Command::Arts { action } => {
            in_game(world)?;
            let mut made = None;
            {
                let mut arts = world
                    .get_resource_mut::<crate::arts::HeroArts>()
                    .ok_or("no game is played")?;
                match action {
                    Some(ArtsAction::Learn { art, levels }) => {
                        arts.learn(art, levels.unwrap_or(1))?;
                    }
                    Some(ArtsAction::Ready) => arts.ready(),
                    Some(ArtsAction::Clear) => arts.clear(),
                    Some(ArtsAction::Use { art }) => arts.start(art),
                    Some(ArtsAction::Select { .. } | ArtsAction::Make { .. }) | None => {}
                }
            }
            if matches!(action, Some(ArtsAction::Clear)) {
                let mut selected = world.resource_mut::<crate::making::Selected>();
                if selected.0.is_some_and(|id| !crate::combos::is_combo(id)) {
                    selected.0 = None;
                }
            }
            match action {
                Some(ArtsAction::Select { art }) => {
                    let arts = world.resource::<crate::arts::HeroArts>();
                    if arts.arts.get(art).is_none() || opensacred_rules::arts::style(art).is_none()
                    {
                        return Err(format!("the hero holds no art {art} whose action is read"));
                    }
                    world.resource_mut::<crate::making::Selected>().0 = Some(art);
                }
                Some(ArtsAction::Make { art, on, at }) => {
                    let art = art
                        .or(world.resource::<crate::making::Selected>().0)
                        .ok_or("no art is selected")?;
                    let mut heroes = world.query_filtered::<(
                        Option<&crate::effects::Effects>,
                        Option<&crate::riding::Seat>,
                        Option<&crate::fight::Holding>,
                        &Transform,
                        &Body,
                    ), With<Body>>();
                    let heights = world.get_resource::<Heights>();
                    let (effects, riding, class, standing) = heroes
                        .iter(world)
                        .next()
                        .map(|(effects, seat, holding, transform, body)| {
                            (
                                effects.cloned(),
                                crate::riding::riding_with(seat, holding),
                                holding.map_or(0, |holding| holding.class),
                                heights.map(|heights| {
                                    crate::making::standing(
                                        heights,
                                        transform.translation,
                                        body.level(),
                                    )
                                }),
                            )
                        })
                        .unwrap_or_default();
                    // The art of the hero's form for the one asked, as the right button takes it
                    // (`0x552370`).
                    let kind = world.resource::<crate::arts::HeroArts>().kind;
                    let art = opensacred_rules::arts::right_button(art, kind, |key| {
                        effects
                            .as_ref()
                            .is_some_and(|effects| effects.holds_any(&[key]))
                    });
                    // From the saddle an art that may not be made on horseback starts the
                    // horse's trample (`trample`).
                    let arts = world.resource::<crate::arts::HeroArts>();
                    let tramples = riding.is_some_and(|bow| {
                        arts.arts.get(art).is_some() && !arts.on_horseback(art, bow)
                    });
                    if tramples {
                        world.write_message(crate::trample::Start);
                        made = Some(format!("{art} reaches the horse, whose trample it starts"));
                    } else {
                        // The hero's own effects for the lock too: the target is chosen by
                        // `make_art` after the test.
                        crate::making::may_make(
                            world.resource::<crate::arts::HeroArts>(),
                            art,
                            (
                                effects.as_ref(),
                                effects.as_ref(),
                                (world.get_resource::<crate::pickup::Pack>(), class),
                                riding,
                            ),
                            standing,
                        )?;
                        made = Some(make_art(world, art, on, at)?);
                    }
                }
                _ => {}
            }
            let mut lines: Vec<String> = made.iter().cloned().collect();
            let arts = world.resource::<crate::arts::HeroArts>();
            lines.extend(arts.lines());
            let listed = arts.json();
            let selected = world.resource::<crate::making::Selected>().0;
            if let Some(art) = selected {
                lines.push(format!("selected {art}"));
            }
            let json = serde_json::json!({ "made": made, "arts": listed, "selected": selected });
            Ok(Outcome::made(lines, json))
        }
        Command::Skills { action } => {
            in_game(world)?;
            let change = action.map(|action| match action {
                SkillsAction::Learn { skill, base } => {
                    crate::statistics::SkillsChange::Learn(skill, base.unwrap_or(1))
                }
                SkillsAction::Clear => crate::statistics::SkillsChange::Clear,
            });
            let skills = crate::statistics::skills_command(world, change)?;
            Ok(Outcome::made(skills.lines(), skills.json()))
        }
        Command::Combos { action } => {
            in_game(world)?;
            match action {
                Some(CombosAction::Set { combo, steps }) => {
                    let steps = crate::combos::parse_steps(&steps)?;
                    let tables = world
                        .get_resource::<crate::arts::HeroArts>()
                        .ok_or("no game is played")?
                        .tables
                        .clone();
                    let mut combos = world.resource_mut::<crate::combos::HeroCombos>();
                    let index = usize::from(combo - 1);
                    combos.0[index].set(steps, &tables);
                }
                Some(CombosAction::Ready) => {
                    for combo in &mut world.resource_mut::<crate::combos::HeroCombos>().0 {
                        combo.regenerated = combo.time;
                    }
                }
                Some(CombosAction::Select { combo }) => {
                    let id = opensacred_rules::combos::FIRST + u16::from(combo - 1);
                    world.resource_mut::<crate::making::Selected>().0 = Some(id);
                }
                Some(CombosAction::Make { combo }) => {
                    let id = match combo {
                        Some(combo) => opensacred_rules::combos::FIRST + u16::from(combo - 1),
                        None => world
                            .resource::<crate::making::Selected>()
                            .0
                            .filter(|&id| crate::combos::is_combo(id))
                            .ok_or("no combo is selected")?,
                    };
                    crate::combos::make(world, id)?;
                }
                None => {}
            }
            let run = world.resource::<crate::combos::ComboRun>();
            let combos = world.resource::<crate::combos::HeroCombos>();
            let mut lines = vec![run.line()];
            lines.extend(combos.lines());
            let json = serde_json::json!({ "run": run.json(), "combos": combos.json() });
            Ok(Outcome::made(lines, json))
        }
        Command::State => {
            let snapshot = world
                .run_system_cached(|probe: Probe| probe.snapshot())
                .map_err(|e| e.to_string())?;
            let json = serde_json::to_value(&snapshot).map_err(|e| e.to_string())?;
            Ok(Outcome::made(snapshot.lines(), json))
        }
        Command::Seed => {
            let game = world.get_resource::<crate::seed::Game>().copied();
            Ok(Outcome::say(match game {
                Some(game) => format!(
                    "the run's seed {}, the game's {}",
                    crate::seed::run(),
                    game.0
                ),
                None => format!("the run's seed {}, no game yet", crate::seed::run()),
            }))
        }
        Command::Wait { until } => Ok(Outcome {
            wait: Some(until),
            ..Outcome::default()
        }),
        Command::Exec { file } => {
            let text = std::fs::read_to_string(&file)
                .map_err(|e| format!("reading {}: {e}", file.display()))?;
            let lines = script_lines(&text);
            let count = lines.len();
            let mut script = world.resource_mut::<Script>();
            for line in lines.into_iter().rev() {
                script.lines.push_front(line);
            }
            Ok(Outcome::say(format!(
                "running {}: {count} commands",
                file.display()
            )))
        }
    }
}

/// What the last word of `input` may become: the commands' names for the first word, then the
/// command's `--options`, or the values its arguments take (the classes, on and off, …).
pub fn complete(input: &str) -> Vec<String> {
    let line = Line::command();
    let words: Vec<&str> = input.split_whitespace().collect();
    let last = if input.ends_with(char::is_whitespace) {
        ""
    } else {
        words.last().copied().unwrap_or_default()
    };
    let mut found: Vec<String> = if words.len() <= 1 && !input.ends_with(char::is_whitespace) {
        line.get_subcommands()
            .map(|command| command.get_name().to_owned())
            .filter(|name| name.starts_with(last))
            .collect()
    } else {
        let Some(command) = words.first().and_then(|name| line.find_subcommand(name)) else {
            return Vec::new();
        };
        if last.starts_with('-') {
            command
                .get_arguments()
                .filter_map(|arg| arg.get_long())
                .map(|long| format!("--{long}"))
                .filter(|long| long.starts_with(last))
                .collect()
        } else {
            let wanted = words
                .iter()
                .rev()
                .nth(usize::from(!last.is_empty()))
                .copied()
                .unwrap_or_default();
            // The values of the option before the word, or of any argument of the command.
            let values = |arg: &clap::Arg| -> Vec<String> {
                arg.get_possible_values()
                    .iter()
                    .map(|value| value.get_name().to_owned())
                    .collect()
            };
            let option = wanted.strip_prefix("--").and_then(|long| {
                command
                    .get_arguments()
                    .find(|arg| arg.get_long() == Some(long))
            });
            match option {
                Some(arg) => values(arg),
                None => command
                    .get_arguments()
                    .filter(|arg| arg.is_positional())
                    .flat_map(values)
                    .collect(),
            }
            .into_iter()
            .filter(|value| value.starts_with(last))
            .collect()
        }
    };
    found.sort();
    found.dedup();
    found
}

/// The commands of a script's text: a line each, without comments and blank lines.
pub fn script_lines(text: &str) -> Vec<String> {
    text.lines()
        .map(|line| line.split('#').next().unwrap_or_default().trim())
        .filter(|line| !line.is_empty())
        .map(Into::into)
        .collect()
}

/// The commands of `--exec`: between semicolons.
pub fn exec_lines(text: &str) -> Vec<String> {
    text.split(';')
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(Into::into)
        .collect()
}

/// What a script waits for now.
enum Waiting {
    Ready,
    Arrived,
    /// Until the stand has drawn what it was asked to show ([`crate::stage::staged`]).
    Staged,
    Frames(u32),
    /// Until the real time is this far on.
    Until(Duration),
    /// Until the game's time has run on this many frames since the start ([`Steps::ran`]).
    Steps(u64),
}

/// The script running: the lines still to run, and what the next waits for.
#[derive(Resource, Default)]
pub struct Script {
    lines: VecDeque<String>,
    waiting: Option<Waiting>,
}

impl Script {
    /// Adds `lines` at the end.
    pub fn push(&mut self, lines: impl IntoIterator<Item = String>) {
        self.lines.extend(lines);
    }
}

/// Whether what the script waits for has come; it counts a frame of a wait for frames. A script
/// also waits for the screenshots it asked for to be written, so that a `quit` or a teleport
/// after a `screenshot` cannot come before its frame (#202), for a save that waits for its
/// picture to be written (#4019), and for the stand's sheet (`stage sheet`).
fn waited(world: &mut World) -> bool {
    if world
        .get_resource::<screenshot::Saving>()
        .is_some_and(screenshot::Saving::pending)
        || crate::saves::saving(world)
        || world.contains_resource::<crate::stage::Sheet>()
    {
        return false;
    }
    let done = match &world.resource::<Script>().waiting {
        None => return true,
        Some(Waiting::Ready) => {
            // A hero that a command put somewhere has landed there (`hero::land`).
            let hero = world
                .query::<(&Transform, &Body)>()
                .iter(world)
                .next()
                .filter(|(_, body)| !body.landing())
                .map(|(transform, _)| transform.translation);
            in_game(world).is_ok()
                && world.get_resource::<Ready>().is_some_and(|ready| ready.0)
                && hero
                    .zip(world.get_resource::<Streamer>())
                    .is_some_and(|(hero, streamer)| streamer.settled(hero))
                // And the models about it drawn (#3909).
                && world
                    .get_resource::<crate::drawn::Drawn>()
                    .is_some_and(crate::drawn::Drawn::ready)
        }
        Some(Waiting::Arrived) => {
            let mut bodies = world.query::<&Body>();
            bodies.iter(world).next().is_some_and(|body| {
                body.target().is_none() && !body.ordered() && body.moving().is_none()
            })
        }
        Some(Waiting::Staged) => crate::stage::staged(world),
        Some(Waiting::Frames(n)) => *n == 0,
        Some(Waiting::Until(at)) => world.resource::<Time<Real>>().elapsed() >= *at,
        Some(Waiting::Steps(at)) => world.get_resource::<Steps>().map_or(0, Steps::ran) >= *at,
    };
    let mut script = world.resource_mut::<Script>();
    if done {
        script.waiting = None;
    } else if let Some(Waiting::Frames(n)) = &mut script.waiting {
        *n -= 1;
    }
    done
}

/// Runs the script's lines until one waits, at most a few hundred a frame, so that a script that
/// runs itself cannot hang the game.
fn script(world: &mut World) {
    for _ in 0..256 {
        if !waited(world) {
            return;
        }
        let Some(line) = world.resource_mut::<Script>().lines.pop_front() else {
            return;
        };
        info!("> {line}");
        let result = run(world, &line);
        record(world, &line, &result);
        match result {
            Ok(outcome) => {
                for line in &outcome.lines {
                    info!("{line}");
                }
                let Some(wait) = outcome.wait else {
                    continue;
                };
                let elapsed = world.resource::<Time<Real>>().elapsed();
                let ran = world.get_resource::<Steps>().map_or(0, Steps::ran);
                world.resource_mut::<Script>().waiting = Some(match wait {
                    Wait::Ready => Waiting::Ready,
                    Wait::Arrived => Waiting::Arrived,
                    Wait::Frames { n } => Waiting::Frames(n),
                    Wait::Seconds { s } => {
                        Waiting::Until(elapsed + Duration::from_secs_f32(s.max(0.0)))
                    }
                    Wait::Steps { n } => Waiting::Steps(ran + u64::from(n)),
                    Wait::Staged => Waiting::Staged,
                });
                // The wait starts with the next frame: `wait frames 3` lets three render.
                return;
            }
            Err(e) => error!("{line}: {e}"),
        }
    }
}

/// The scripts.
pub struct CommandPlugin;

impl Plugin for CommandPlugin {
    fn build(&self, app: &mut App) {
        // Under --fixed-step on the steps alone, so that its lines and waits fall on the same steps
        // of every run (`fixed_step`).
        app.init_resource::<Script>()
            .add_systems(Update, script.run_if(on_step));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Class;

    fn parse(line: &str) -> Result<Command, clap::Error> {
        Line::try_parse_from(words(line).unwrap()).map(|line| line.command)
    }

    #[test]
    fn the_stand_takes_a_type_its_clip_and_its_heading_or_an_action_alone() {
        let staged = |line| match parse(line) {
            Ok(Command::Stage {
                creature,
                clip,
                heading,
                weapons,
                action,
            }) => (creature, clip, heading, weapons, action),
            other => panic!("not stage: {other:?}"),
        };
        assert_eq!(staged("stage"), (None, None, 0.0, Vec::new(), None));
        assert_eq!(
            staged("stage 76 --clip GBWR_IDLE_1H --heading -45"),
            (
                Some(76),
                Some("GBWR_IDLE_1H".to_owned()),
                -45.0,
                Vec::new(),
                None
            )
        );
        // A weapon each time, in their order.
        assert_eq!(
            staged("stage 76 --weapon 1729 --weapon 1200"),
            (Some(76), None, 0.0, vec![1729, 1200], None)
        );
        assert_eq!(
            staged("stage list 76"),
            (
                None,
                None,
                0.0,
                Vec::new(),
                Some(StageAction::List {
                    creature: Some(76),
                    of: None
                })
            )
        );
        assert_eq!(
            staged("stage list").4,
            Some(StageAction::List {
                creature: None,
                of: None
            })
        );
        assert_eq!(
            staged("stage poses --frames 9").4,
            Some(StageAction::Poses { frames: 9 })
        );
        // The poses name their count.
        assert!(parse("stage poses").is_err());
        assert_eq!(
            staged("stage off"),
            (None, None, 0.0, Vec::new(), Some(StageAction::Off))
        );
        assert_eq!(
            staged("stage sheet C:/sheets/76.png --frames 12").4,
            Some(StageAction::Sheet {
                file: PathBuf::from("C:/sheets/76.png"),
                frames: 12
            })
        );
        // A sheet names its frames.
        assert!(parse("stage sheet C:/sheets/76.png").is_err());
        // A type goes with no action, and an action takes no clip.
        assert!(parse("stage 76 off").is_err());
        assert!(parse("stage list 76 --clip GBWR_IDLE_1H").is_err());
    }

    #[test]
    fn the_stand_takes_a_hero_by_its_class_its_weapon_set_and_its_clip() {
        let action = |line| match parse(line) {
            Ok(Command::Stage { action, .. }) => action,
            other => panic!("not stage: {other:?}"),
        };
        assert_eq!(
            action("stage hero dwarf"),
            Some(StageAction::Hero {
                class: Class::Dwarf,
                set: 0,
                clip: None,
                heading: 0.0
            })
        );
        assert_eq!(
            action("stage hero wood-elf --set 7 --clip WELF_IDLE_BOGEN --heading -90"),
            Some(StageAction::Hero {
                class: Class::WoodElf,
                set: 7,
                clip: Some("WELF_IDLE_BOGEN".to_owned()),
                heading: -90.0
            })
        );
        assert_eq!(
            action("stage hero daemon --set 13"),
            Some(StageAction::Hero {
                class: Class::Daemon,
                set: crate::stage::LAST_SET,
                clip: None,
                heading: 0.0
            })
        );
        // The sets end at the last, and a hero needs its class.
        assert!(parse("stage hero dwarf --set 14").is_err());
        assert!(parse("stage hero").is_err());
        assert!(parse("stage hero gnome").is_err());
        // The listing of a hero's sets, beside a type's.
        assert_eq!(
            action("stage list hero vampiress"),
            Some(StageAction::List {
                creature: None,
                of: Some(StageListed::Hero {
                    class: Class::Vampiress
                })
            })
        );
        assert!(parse("stage list 76 hero dwarf").is_err());
        assert!(parse("stage list hero").is_err());
    }

    #[test]
    fn the_commands_take_the_command_lines_options() {
        let Ok(Command::NewGame(game)) =
            parse("new-game --class wood-elf --sector 50,39 --time 20:00 --walking")
        else {
            panic!("not new-game");
        };
        assert_eq!(game.class, Some(Class::WoodElf));
        assert_eq!(game.sector, Some((50, 39)));
        assert!(game.walking);
        assert!(matches!(
            parse("go 3236,2510"),
            Ok(Command::Go {
                to: Goal::Cell(3236, 2510)
            })
        ));
        assert!(matches!(
            parse("go +10,-4"),
            Ok(Command::Go {
                to: Goal::By(10.0, -4.0)
            })
        ));
        assert!(matches!(
            parse("go -3,4"),
            Ok(Command::Go {
                to: Goal::By(-3.0, 4.0)
            })
        ));
        assert!(matches!(
            parse("sector 50,39"),
            Ok(Command::Sector { at: (50, 39) })
        ));
        // One movie, or several as one request plays them (#2416); none is an error.
        let Ok(Command::Movie { names }) = parse("movie ascaron oem") else {
            panic!("not movie");
        };
        assert_eq!(names, ["ascaron", "oem"]);
        assert!(parse("movie").is_err());
        assert!(matches!(
            parse("gait walk"),
            Ok(Command::Gait {
                gait: GaitArg::Walk
            })
        ));
        assert!(matches!(
            parse("window windowed 1280 720"),
            Ok(Command::Window {
                mode: Mode::Windowed,
                width: Some(1280),
                height: Some(720)
            })
        ));
        assert!(matches!(
            parse("overlay"),
            Ok(Command::Overlay { on: None })
        ));
        assert!(matches!(
            parse("wait frames 3"),
            Ok(Command::Wait {
                until: Wait::Frames { n: 3 }
            })
        ));
        assert!(matches!(
            parse("wait steps 5"),
            Ok(Command::Wait {
                until: Wait::Steps { n: 5 }
            })
        ));
        assert!(matches!(
            parse("wait staged"),
            Ok(Command::Wait {
                until: Wait::Staged
            })
        ));
        assert!(matches!(parse("step 3"), Ok(Command::Step { n: 3 })));
        assert!(parse("step 0").is_err());
        assert!(matches!(
            parse("screenshot 'a b.png'"),
            Ok(Command::Screenshot { file }) if file == std::path::Path::new("a b.png")
        ));
        assert!(parse("time 25:00").is_err());
        assert!(parse("teleport 1,2").is_err());
    }

    #[test]
    fn a_windows_path_keeps_its_backslashes() {
        assert!(matches!(
            parse(r"screenshot C:\Temp\shot.png"),
            Ok(Command::Screenshot { file }) if file == std::path::Path::new(r"C:\Temp\shot.png")
        ));
        assert_eq!(
            words(r#"record "C:\My shots" 10"#).unwrap(),
            ["record", r"C:\My shots", "10"]
        );
        assert_eq!(words("a  '' \"b c\"").unwrap(), ["a", "", "b c"]);
        assert_eq!(words("  ").unwrap(), Vec::<String>::new());
        assert_eq!(words("say 'open"), None);
    }

    #[test]
    fn tab_completes_the_commands_their_options_and_values() {
        assert_eq!(complete("ze"), Vec::<String>::new());
        assert_eq!(complete("zo"), ["zoom"]);
        assert_eq!(
            complete("s"),
            [
                "save",
                "saves",
                "screenshot",
                "script",
                "sector",
                "seed",
                "setfog",
                "setquake",
                "setrain",
                "setsnow",
                "skills",
                "socket",
                "spawn",
                "stage",
                "stashes",
                "state",
                "stats",
                "step"
            ]
        );
        assert_eq!(complete("gait "), ["run", "walk"]);
        assert_eq!(complete("music o"), ["off", "on"]);
        assert_eq!(complete("events on f"), ["fight"]);
        assert_eq!(complete("new-game --cl"), ["--class"]);
        assert_eq!(complete("new-game --class wo"), ["wood-elf"]);
        assert_eq!(complete("window b"), ["borderless"]);
        assert!(complete("nothing ").is_empty());
    }

    #[test]
    fn a_cell_is_named_or_an_offset_from_the_heros() {
        assert_eq!(parse_at("3253,2868"), Ok(At::Cell(3253, 2868)));
        assert_eq!(parse_at("+3,-2"), Ok(At::By(3, -2)));
        assert_eq!(parse_at("-1,0"), Ok(At::By(-1, 0)));
        assert!(parse_at("3253").is_err());
        let Line {
            command: Command::Cell { at, floor },
        } = Line::try_parse_from(["cell", "-4,+1", "2"]).unwrap()
        else {
            panic!("not a cell");
        };
        assert_eq!((at, floor), (At::By(-4, 1), Some(2)));
    }

    #[test]
    fn a_cell_tells_its_ground_floors_pocket_and_occupants() {
        let about = About {
            ground: 0x41,
            flags: 0x03,
            heights: [10.0, 12.4, 11.0, 9.0],
            standing: [0.0; 4],
            walkable: false,
            flown_over: false,
            entrance: false,
            bridged: false,
            building: Some((3250, 2860)),
            closed: false,
            inside: vec![crate::terrain::Inside {
                level: (50, 44, 2),
                floor: Some(((3250, 2860), 1)),
                walkable: true,
                flown_over: false,
                exit: false,
                stair: Some((1, [2, -1])),
                closed: true,
                room: true,
            }],
        };
        let hero = Occupant {
            id: None,
            creature: None,
            object: false,
            health: Some((50, 60)),
            door: None,
            place: Some("inside 50,44:2".into()),
            model: Some("hero".into()),
        };
        let info = CellInfo {
            cell: (3253, 2867),
            about: about.clone(),
            pocket: Some(37),
            occupants: vec![hero.clone()],
        };
        assert_eq!(
            info.lines(),
            [
                "cell 3253,2867  sector 50,44  cell 53,51 of it",
                "ground GRASS (0x41, flags 0x03), not walkable",
                "heights 10 12 11 9  standing 0 0 0 0",
                "of the building at 3250,2860",
                "inside 50,44:2, floor 1 of the building at 3250,2860, walkable, a room, a stair up \
                 1 by +2,-1, closed by a trigger",
                "a pocket: 37 places reached from it",
                "in it: the hero  health 50/60  inside 50,44:2  hero",
            ]
        );
        let json = info.json();
        assert_eq!(json["cell"], serde_json::json!([3253, 2867]));
        assert_eq!(json["sector"], serde_json::json!([50, 44]));
        assert_eq!(json["in_sector"], serde_json::json!([53, 51]));
        assert_eq!(json["ground"], "GRASS");
        assert_eq!(json["ground_byte"], 0x41);
        assert_eq!(json["flags"], 0x03);
        assert_eq!(json["walkable"], false);
        assert_eq!(
            json["heights"],
            serde_json::json!([10.0, 12.399999618530273, 11.0, 9.0])
        );
        assert_eq!(json["building"], serde_json::json!([3250, 2860]));
        assert_eq!(
            json["inside"],
            serde_json::json!([{
                "layer": [50, 44, 2],
                "floor": { "building": [3250, 2860], "floor": 1 },
                "walkable": true, "room": true, "exit": false,
                "stair": { "floors": 1, "by": [2, -1] },
                "flown_over": false, "closed": true,
            }])
        );
        assert_eq!(json["pocket"], 37);
        assert_eq!(
            json["occupants"],
            serde_json::json!([{
                "id": null, "hero": true, "type": null, "level": null, "hostile": null,
                "object": false, "health": [50, 60], "door": null, "place": "inside 50,44:2",
                "model": "hero",
            }])
        );
        let entity = Entity::from_raw_u32(464).unwrap();
        let goblin = Occupant {
            id: Some(entity),
            creature: Some((76, 4, true)),
            door: Some(false),
            place: None,
            model: None,
            ..hero
        };
        assert_eq!(
            goblin.line(),
            format!("{entity}  type 76 level 4  hostile  health 50/60  a closed door")
        );
        assert_eq!(goblin.json()["door"], "closed");
        assert_eq!(goblin.json()["id"], entity.to_string());
        let open = CellInfo {
            cell: (1, 1),
            about: About {
                inside: Vec::new(),
                building: None,
                ..about
            },
            pocket: None,
            occupants: Vec::new(),
        };
        assert_eq!(open.json()["building"], serde_json::Value::Null);
        assert_eq!(open.json()["pocket"], serde_json::Value::Null);
        let open = open.lines();
        assert_eq!(open[3], "of no building");
        assert_eq!(
            open[4..],
            [
                "no pocket: the hero walks on from it",
                "nothing stands in it"
            ]
        );
    }

    #[test]
    fn a_spawn_prints_its_line_and_gives_the_same_ids_as_json_with_their_levels() {
        let made = [
            Entity::from_raw_u32(7).unwrap(),
            Entity::from_raw_u32(9).unwrap(),
        ];
        assert_eq!(
            spawn_line(&made, 76, (3470, -2)),
            format!(
                "2 creatures of type 76 about 3470,-2: {} {}",
                made[0], made[1]
            )
        );
        assert_eq!(
            spawn_json(&made, 76, (3470, -2), &[Some(5), None]),
            serde_json::json!({
                "made": [made[0].to_string(), made[1].to_string()],
                "type": 76, "cell": [3470, -2], "levels": [5, null],
            })
        );
    }

    #[test]
    fn a_save_prints_its_line_and_gives_the_same_values_as_json() {
        let header = crate::saves::tests::header("Autumn", 1);
        assert_eq!(
            save_line("slot-1", &header),
            "slot-1 \"Autumn\": Dwarf the Dwarf, level 7, Silver"
        );
        assert_eq!(
            save_line("Autumn", &header),
            "Autumn: Dwarf the Dwarf, level 7, Silver"
        );
        assert_eq!(
            save_json("slot-1", &header),
            serde_json::json!({
                "file": "slot-1", "name": "Autumn", "hero": "Dwarf", "class": "Dwarf",
                "level": 7, "difficulty": "Silver",
            })
        );
    }

    #[test]
    fn scripts_split_into_commands() {
        assert_eq!(
            exec_lines("zoom 2;  wait frames 3 ;; zoom 0.5"),
            ["zoom 2", "wait frames 3", "zoom 0.5"]
        );
        assert_eq!(
            script_lines("# a script\nzoom 2\n\n  state # and a comment\n"),
            ["zoom 2", "state"]
        );
    }

    /// An app of the commands, its settings in a directory of the test's `name` and the
    /// process's id, emptied first: an earlier run whose process had the same id left its
    /// settings there (#484).
    fn app(name: &str) -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            CommandPlugin,
            crate::overlay::OverlayPlugin,
        ))
        .insert_state(AppState::InGame)
        .add_plugins(crate::pause::PausePlugin)
        .init_resource::<ButtonInput<KeyCode>>();
        let dir = std::env::temp_dir().join(format!(
            "opensacred-game-command-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let (file, settings) = SettingsFile::read(Some(dir.join("settings.toml")));
        app.insert_resource(file).insert_resource(settings);
        app.world_mut().spawn((
            Camera3d::default(),
            Projection::Orthographic(OrthographicProjection::default_3d()),
        ));
        app.insert_resource(Clock::default());
        app.update();
        app
    }

    fn zoom(app: &mut App) -> f32 {
        let mut cameras = app.world_mut().query::<&Projection>();
        match cameras.iter(app.world()).next() {
            Some(Projection::Orthographic(ortho)) => ortho.scale,
            _ => 0.0,
        }
    }

    #[test]
    fn commands_change_the_game_and_say_so() {
        let mut app = app("say");
        let world = app.world_mut();
        assert_eq!(run(world, "zoom 1.5").unwrap(), Outcome::say("zoom 1.50"));
        assert_eq!(run(world, "zoom 9").unwrap(), Outcome::say("zoom 2.00"));
        assert_eq!(
            run(world, "time 20:30").unwrap(),
            Outcome::say("the clock is set")
        );
        assert!((world.resource::<Clock>().minutes() - (20.0 * 60.0 + 30.0)).abs() < 1e-6);
        assert_eq!(run(world, "log on").unwrap(), Outcome::say("shown"));
        assert!(world.resource::<Settings>().debug.log);
        assert_eq!(run(world, "overlay").unwrap(), Outcome::say("shown"));
        assert!(
            run(world, "go 1,2")
                .unwrap_err()
                .contains("not in the world")
        );
        for line in [
            "cell 1,2",
            "cell +1,+2 0",
            "cell-info",
            "nearest",
            "spawn 76 --count 2",
            "kill",
            "item 1712",
            "heal",
            "effect 1 0.2",
            "god",
            "fly on",
        ] {
            assert!(
                run(world, line).unwrap_err().contains("not in the world"),
                "{line}"
            );
        }
        assert!(
            run(world, "hold 1v1")
                .unwrap_err()
                .contains("is no creature")
        );
        assert!(run(world, "nearest 5,5").unwrap_err().contains("no world"));
        assert!(
            run(world, "script StartCode")
                .unwrap_err()
                .contains("scripts do not run")
        );
        let help = run(world, "help").unwrap();
        assert!(help.lines.iter().any(|line| line.contains("new-game")));
        let state = run(world, "state").unwrap();
        assert!(state.lines[1].ends_with(" game"), "{state:?}");
        let error = run(world, "zoom twice").unwrap_err();
        assert!(error.contains("twice"), "{error}");
        assert_eq!(zoom(&mut app), 2.0);
    }

    #[test]
    fn a_new_game_keeps_how_the_command_line_shows_it() {
        let mut app = app("shows");
        let world = app.world_mut();
        let Ok(Command::NewGame(line)) = parse("new-game --zoom 1.5") else {
            panic!("not new-game");
        };
        world.insert_resource(Shows::of(&line));
        run(world, "new-game --class mage").unwrap();
        let game = &world.resource::<Request>().0;
        assert_eq!(game.class, Some(Class::Mage));
        assert_eq!(game.zoom, Some(1.5));
        run(world, "new-game --zoom 2").unwrap();
        assert_eq!(world.resource::<Request>().0.zoom, Some(2.0));
    }

    #[test]
    fn the_heros_level_and_experience_are_set_as_its_kills_would() {
        use opensacred_rules::fight::level_end;
        let mut app = app("experience");
        let world = app.world_mut();
        assert!(run(world, "level 5").unwrap_err().contains("no fight"));
        world.insert_resource(fight::Rules::default());
        world.insert_resource(fight::Experience::default());
        run(world, "level 5").unwrap();
        let experience = *world.resource::<fight::Experience>();
        assert_eq!((experience.level, experience.points), (5, level_end(4)));
        assert_eq!(experience.attribute_points, 4);
        // Down again, from the start: the points that level 5 gave are gone.
        run(world, "level 2").unwrap();
        let experience = *world.resource::<fight::Experience>();
        assert_eq!((experience.level, experience.attribute_points), (2, 1));
        // Added to, a level's end crossed; set again.
        run(
            world,
            &format!("experience +{}", level_end(2) - level_end(1)),
        )
        .unwrap();
        assert_eq!(world.resource::<fight::Experience>().level, 3);
        // A rise keeps the points spent spent (#1522).
        world.resource_mut::<fight::Experience>().attribute_points = 0;
        run(world, &format!("experience {}", level_end(3))).unwrap();
        let experience = *world.resource::<fight::Experience>();
        assert_eq!((experience.level, experience.attribute_points), (4, 1));
        let line = run(world, "experience 0").unwrap();
        assert_eq!(world.resource::<fight::Experience>().level, 1);
        assert!(line.lines[0].starts_with("the hero is level 1 with 0 experience"));
        assert!(run(world, "experience -5").is_err());
    }

    #[test]
    fn stats_reads_the_new_level_and_values_right_after_level_in_one_frame() {
        let mut app = app("level-stats");
        let world = app.world_mut();
        let rules = fight::Rules::default();
        let base = fight::Base(opensacred_rules::fight::Base {
            id: 8,
            attributes: [20, 20, 20, 20, 20, 20],
            ..Default::default()
        });
        let health = fight::Health {
            current: 100,
            most: 100,
            level: 1,
        };
        let combat = fight::Combat(opensacred_rules::fight::combat_with(
            &base,
            1,
            opensacred_rules::fight::Holds::default(),
            &[],
            &[],
            &rules,
        ));
        let attack_at_1 = combat.attack;
        world.insert_resource(rules);
        world.insert_resource(fight::Experience::default());
        world.insert_resource(crate::arts::HeroArts::new_game(
            &crate::tables::Tables::new(std::path::Path::new("no assets")),
            8,
            &[],
            Vec::new(),
            None,
        ));
        world.spawn((
            Body::standing(),
            base,
            health,
            combat,
            fight::Regenerates::new(0.0),
        ));

        // Consecutive commands in the same frame see the new level and recomputed values at once.
        run(world, "level 10").unwrap();
        let stats = run(world, "stats").unwrap().json.unwrap();
        assert_eq!(stats["level"], 10);
        assert!(
            stats["health"][1].as_u64().unwrap() > 100,
            "most health rises with level: {stats}"
        );
        assert!(
            stats["combat"]["attack"].as_f64().unwrap() > f64::from(attack_at_1),
            "attack rises with level: {stats}"
        );
        let skills = run(world, "skills").unwrap().json.unwrap();
        let expected_skill_points = world.resource::<fight::Experience>().skill_points;
        assert!(expected_skill_points > 0);
        assert_eq!(skills["points"], expected_skill_points);
    }

    #[test]
    fn the_masters_bite_is_refused_at_a_creature_above_its_bound_of_levels() {
        // docs/re/arts.md, "The spells' lock and their objects' tables": 1031, of the launch
        // type 1, is refused at its target above `0.4·l + 5·L`, 14 at the Vampiress's level 10
        // and the art's 2.
        use opensacred_rules::arts as rules;
        let bite = opensacred_data::tables::WeaponArt {
            id: 1031,
            name: 0,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            value_3c: 0,
            regeneration: [4.0, 0.5],
            distance: 0,
            launch: 1,
            factor: [0.0, 0.0],
            value_58: [12.0, 3.0],
            value_60: [0, 0],
            value_68: [0, 0],
            classes: 0,
            flags: 0,
        };
        let mut app = app("bite");
        let world = app.world_mut();
        world.insert_resource(crate::arts::HeroArts {
            arts: rules::Arts {
                entries: vec![rules::Entry {
                    table: rules::Table::WeaponArts,
                    art: 1031,
                    level: 2,
                    bonus: 0,
                    flags: 0,
                    time: 0.0,
                    factor: 1.0,
                    remaining: 0.0,
                }],
            },
            tables: std::sync::Arc::new(opensacred_data::tables::Arts {
                spells: Vec::new(),
                weapon_arts: vec![bite],
            }),
            ..default()
        });
        world.insert_resource(fight::Experience::default());
        world.resource_mut::<fight::Experience>().level = 10;
        let hero = world.spawn((Transform::default(), Body::standing())).id();
        let creature = |level| {
            let mut mind = ai::Mind::new(
                Vec3::ZERO,
                0x1,
                (false, true),
                None,
                [70.0, 180.0],
                (567, 2),
            );
            (mind.side, mind.level) = (2, level);
            (
                GlobalTransform::from_translation(Vec3::new(20.0, 0.0, 0.0)),
                mind,
                fight::Health {
                    current: 50,
                    most: 50,
                    level,
                },
            )
        };
        let high = world.spawn(creature(15)).id();
        let refused = make_art(world, 1031, None, None).unwrap_err();
        assert!(refused.contains("of a level too high"), "{refused}");
        assert!(world.get::<crate::making::Making>(hero).is_none());
        world.entity_mut(high).despawn();
        let low = world.spawn(creature(14)).id();
        make_art(world, 1031, None, None).unwrap();
        assert_eq!(
            world
                .get::<crate::making::Making>(hero)
                .map(|making| making.target),
            Some(low)
        );
    }

    #[test]
    fn a_script_waits_between_its_commands() {
        let mut app = app("script");
        app.world_mut()
            .resource_mut::<Script>()
            .push(exec_lines("zoom 2; wait frames 3; zoom 0.5"));
        app.update();
        assert_eq!(zoom(&mut app), 2.0);
        for _ in 0..3 {
            app.update();
            assert_eq!(zoom(&mut app), 2.0);
        }
        app.update();
        assert_eq!(zoom(&mut app), 0.5);
    }

    #[test]
    fn a_scripts_commands_go_to_the_events_channel_with_their_output_once_it_takes_them() {
        let mut app = app("record");
        app.init_resource::<Events>();
        app.world_mut().resource_mut::<Script>().push(exec_lines(
            "zoom 2; events on command; zoom 0.5; nonsense; state",
        ));
        app.update();
        let events = app.world().resource::<Events>();
        let records: Vec<_> = events.since(1, &[Kind::Command]).collect();
        let named: Vec<(&str, &str)> = records
            .iter()
            .map(|event| (event.name, event.fields["line"].as_str().unwrap()))
            .collect();
        // The zoom before the kind was taken is not recorded; the turning on itself is.
        assert_eq!(
            named,
            [
                ("ran", "events on command"),
                ("ran", "zoom 0.5"),
                ("failed", "nonsense"),
                ("ran", "state"),
            ]
        );
        assert!(records[1].fields["output"].is_array());
        assert!(records[2].fields["error"].as_str().is_some());
        // The state's output is its JSON, the object opensacred/state gives.
        assert!(records[3].fields["output"]["version"].is_string());
    }

    #[test]
    fn attack_is_refused_while_the_hero_is_deaf() {
        // docs/re/arts.md, "A click during the cast" (#5489): console `attack` drops the order
        // while the hero is `hero::Deaf`, matching `attack::aim`.
        let mut world = World::new();
        let hero = world
            .spawn((Transform::default(), Body::standing(), crate::hero::Deaf))
            .id();
        let mut mind = ai::Mind::new(Vec3::ZERO, 0x1, (false, true), None, [70.0, 180.0], (76, 2));
        mind.side = 2;
        let goblin = world
            .spawn((
                GlobalTransform::from_translation(Vec3::X * 50.0),
                mind,
                fight::Health {
                    current: 50,
                    most: 50,
                    level: 1,
                },
            ))
            .id();
        assert!(attack(&mut world, None).is_err());
        assert!(world.get::<crate::attack::Attack>(hero).is_none());
        world.entity_mut(hero).remove::<crate::hero::Deaf>();
        assert!(attack(&mut world, None).is_ok());
        assert_eq!(
            world
                .get::<crate::attack::Attack>(hero)
                .and_then(|ordered| ordered.target()),
            Some(goblin)
        );
    }

    #[test]
    fn reveal_map_marks_every_world_sector_explored_and_entered() {
        let mut menu_world = World::new();
        assert!(
            run(&mut menu_world, "reveal-map")
                .unwrap_err()
                .contains("no game is played")
        );

        let mut app = app("reveal-map");
        assert!(
            run(app.world_mut(), "reveal-map")
                .unwrap_err()
                .contains("no world")
        );

        let entry = |x: u32, y: u32, dungeon: bool| opensacred_data::world::SectorEntry {
            x,
            y,
            id: y * 100 + x,
            file: String::new(),
            music: 0,
            area: 1,
            dungeon,
            weather: Vec::new(),
            nature: 0,
            reach: None,
        };
        let world = opensacred_data::world::World {
            sectors: vec![
                entry(33, 39, false),
                entry(50, 39, false),
                entry(51, 39, false),
                entry(92, 16, true),
            ],
            sheets: Vec::new(),
            atlases: Vec::new(),
            assembled_from: Vec::new(),
        };
        app.insert_resource(Data(std::sync::Arc::new(crate::sectors::Shared {
            assets: std::path::PathBuf::new(),
            world,
            sprites: opensacred_data::world::Sprites {
                sprites: Vec::new(),
            },
            tables: crate::tables::Tables::new(std::path::Path::new("")),
            shadows: None,
        })));

        let out = run(app.world_mut(), "reveal-map").unwrap();
        assert_eq!(out, Outcome::say("revealed 4 sectors"));

        let land = app.world().resource::<crate::explored::Land>();
        let sectors = app.world().resource::<crate::explored::MapSectors>();
        for sector @ (x, y) in [(33, 39), (50, 39), (51, 39), (92, 16)] {
            assert!(land.0.holds(sector));
            assert!(land.0.explored((i32::from(x) * 64, i32::from(y) * 64)));
            assert!(
                land.0
                    .explored((i32::from(x) * 64 + 63, i32::from(y) * 64 + 63))
            );
            assert!(sectors.0.entered(sector));
            assert!(sectors.0.visited(sector));
            assert!(sectors.0.seen(sector));
        }
        assert_eq!(sectors.0.entered_count(), 4);
        assert!(
            sectors
                .0
                .frontier_filtered(
                    |s| s == (92, 16),
                    |s| [(33, 39), (50, 39), (51, 39), (92, 16)].contains(&s),
                )
                .is_empty()
        );
    }
}
