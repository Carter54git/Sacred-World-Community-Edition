//! The saves (#1095; docs/re/saves.md): a game kept in a file of its own and given back, as the
//! original's `cEngine::save` keeps its game in `SAVE/GAMEnn.PAK`, in the game's own format
//! (PLAN.md ADR-08). A save is a ZIP of RON parts (#4095): its [`Header`] and its picture's PNG
//! (`save_picture`, #1991), which the saves' lists read alone, then its hero's [`Character`]
//! (#4192), its [`Hero`] in its game, its [`Scripts`], its [`World`] and what [`Live`]s, each a
//! text that a player can read and edit;
//! written into a file beside it and renamed over it once whole ([`write_parts`]). A load
//! refuses a save only where a part does not read, naming the file, the part and RON's error,
//! not for its version ([`VERSION`]); a save or exported hero written by a layout newer than
//! [`VERSION`] is named in a confirmation dialog before loading (`saves_window::pressed`,
//! `choice::start`). The saves lie in `saves/` beside the settings' file.
//!
//! The saves of an older layout keep loading (#4097): a field added to a saved structure is an
//! `Option`, or takes `#[serde(default)]` where its type's default is the state that an older save
//! stands for, else `#[serde(default = "…")]`; a renamed field or variant keeps its old name by
//! `#[serde(alias = "…")]`; a removed field is passed over by the read. A removed variant, a
//! changed type, or a new field with no right state for older saves is a deliberate break, made
//! only where keeping them costs more than it is worth: it removes the recorded layouts that it
//! cannot read, and its pull request names it. Each layout since the RON saves is recorded in
//! `saves-layouts/` beside the crate's manifest, and a test reads sample saves of every one with
//! today's types (`layouts`).
//!
//! A part lists what differs from nothing of it (#4100; docs/10 §10): a field whose absence is
//! plainly harmless takes a default, the state that the game is in where there is nothing of it
//! (an empty list, `false`, a counter at 0, the zoom and the shots' chain at 1), so that a save
//! can be written or trimmed by hand; what anchors a save (the header, the hero's place, the seed,
//! the scripts' state), the references and what a new game makes of the class stay required, as
//! a save refused with its field named is better than one loaded wrong. A game writes every field
//! whatever its value, so that a later change of a default does not change what a save meant.
//!
//! The first part (#1957) keeps the hero: its character apart since #4192, its class, name,
//! values, items, arts, combos and statistics, which an export keeps alone (`exports`); then the
//! state of its game, its place, health and effects, and the calendar. A load starts a game of
//! the save's character as a new game starts, then puts the saved values back once the hero
//! stands, after the resets of a game's start (`OnEnter(InGame)`), the hero where it stood.
//!
//! The second (#1958) keeps the scripts: the game's seed, their state, the functions done and
//! their `rand()`, and what their play changed of the placements. A load's start runs of the
//! save's seed, making the saved game's tree and placements again, and takes the save's scripts
//! in place of its run's, none of its windows shown again ([`crate::scripts::Started::resume`]),
//! and the play's records of the world placed again ([`crate::npcs::Npcs::resume`]).
//!
//! The third (#1959) keeps the world: the creatures that the sectors keep, those of the sectors in
//! the world gone as their sectors keep them going, which a load's sectors put back as they come
//! in ([`crate::npcs::Npcs::remember`]); the hero's followers, put back beside it; its own horse,
//! put back where it stood, with its bridle (#2301, #2316); the drops; the town stash; the
//! merchants' stock; the land explored and the map's pin; the weather; the buildings' states
//! (#2888); the scripts' traps as they stand, the fields of pills and the fences of lightning
//! (#3450); and the scripts' gold arrows (#3456).
//!
//! The quick save: F9 and Control+Z both save the game as `QUICKSAVE` in the slot 0's file
//! `GAME00` where the interface allows a save ([`allowed`]; docs/decisions/interface.md, "Quick
//! save named alike by both keys"), F8 and Control+X load it. The scripts' autosave: an `AutoSave`
//! saves the game into the first free slot, named by its number's text, where `[gameplay]
//! autosave` is on ([`autosave`]). The console's `save NAME` saves as the window does (#4019):
//! into the slot whose save is named NAME, else the first free one ([`save`]), and its `load NAME`
//! loads that slot ([`load_named`]). Each takes the save's picture first and waits for it
//! ([`waited`]).
//!
//! The saves' window (#1990, `saves_window`) lists the slots' files with their pictures
//! ([`slots`]) and erases one ([`erase`]). The character of a hero of the heroes' folder is put
//! on the hero of a new game once it stands, at full health ([`Chosen`], #2552, #4192, #4193).

#[cfg(target_arch = "wasm32")]
use opensacred_data::archive::web as fs;
use std::collections::VecDeque;
#[cfg(not(target_arch = "wasm32"))]
use std::fs;

fn present(path: &Path) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        fs::exists(path)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        path.exists()
    }
}
use std::path::{Path, PathBuf};
use web_time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, ensure};
use bevy::ecs::entity::MapEntities;
use bevy::prelude::{
    App, Commands, Entity, IntoScheduleConfigs, NextState, OnEnter, OnExit, Plugin, PostUpdate,
    Projection, Query, Real, Res, ResMut, Resource, Time, Transform, Update, Vec2, Vec3, With,
    in_state, info, not, resource_exists, warn,
};
use opensacred_data::archive::{Archive, Writer};
use opensacred_rules::arts::Arts;
use opensacred_rules::drops::Difficulty;
use opensacred_rules::explored::{Explored, Sectors};
use opensacred_rules::fight::Experience;
use opensacred_rules::quests::QuestBits;
use opensacred_rules::trade::stock::Stock;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::art_slots::ArtSlots;
use crate::combos::HeroCombos;
use crate::daynight::Clock;
use crate::effects::Effects;
use crate::explored::{Land, MapSectors};
use crate::fight::Health;
use crate::frame::Step;
use crate::game::{AppState, Class, NewGame};
use crate::hero::{Arrival, Body};
use crate::merchant::Wares;
use crate::names::{Loading, Names, Refs, Saving};
use crate::pickup::{self, Pack};
use crate::save_picture::Picture;
use crate::scripts::{HeroHome, Teleport};
use crate::sets::WeaponSets;
use crate::settings::SettingsFile;
use crate::statistics::{History, Kills, Tally, Wins};
use crate::terrain::Heights;
use crate::town_stash::Chest;
use crate::world_map::Map;
use crate::{arts, drops, making};

/// The saves' version, the layout that wrote a save, which its header keeps and a report can
/// name: raised at each change of a saved structure's layout, which a test traces from the types
/// and compares with the layout recorded for the version in `saves-layouts/` (#2306, #4097). A
/// save is a ZIP of RON parts read by field name, and a load refuses one only where a part does
/// not read, never for its version alone (docs/decisions/saves.md, "A save of any version
/// loaded").
pub const VERSION: u32 = 152;

/// Whether a save or exported hero written by layout `version` is newer than this game's
/// ([`VERSION`]; docs/decisions/saves.md, "A save of any version loaded").
pub fn is_newer_layout(version: u32) -> bool {
    version > VERSION
}
/// The first version whose character keeps the hero's quest bits ([`Character::quest_bits`]).
const QUEST_BITS_KEPT: u32 = 99;
/// The saves' directory beside the settings' file, and their extension.
const DIRECTORY: &str = "saves";
const EXTENSION: &str = "sav";
/// A save's entries (#4095): its header, its picture's PNG, where it has one, and its parts.
const HEADER: &str = "header.ron";
const PICTURE: &str = "picture.png";
const CHARACTER: &str = "character.ron";
const HERO: &str = "hero.ron";
const SCRIPTS: &str = "scripts.ron";
const WORLD: &str = "world.ron";
const LIVE: &str = "live.ron";

/// What the saves' list shows of a save, read alone: the version, its name, the hero's class,
/// name, difficulty and level, the game's calendar and the computer's time of the save, as the
/// original's header holds them (`0x619BF0`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Header {
    pub version: u32,
    pub name: String,
    pub class: Class,
    pub hero: String,
    pub difficulty: Difficulty,
    pub level: u32,
    /// The game's time of day, in seconds (docs/decisions/saves.md, "Calendar date omitted from
    /// clock and saves").
    pub clock: f64,
    /// The computer's time of the save, in seconds since 1970.
    pub saved: u64,
    /// The game's script tree where it is not its class's in Ancaria (`NewGame::tree`): an
    /// Underworld game's (`Class::underworld_tree`), which its load runs again (#2472).
    pub tree: Option<String>,
}

/// The hero's character (#4102, #4192): what it carries from game to game, which a save keeps in
/// a part of its own and an export alone (`exports`), and which [`put_character`] puts on a hero
/// of its class once it stands: its name and class, its base values (its attributes and skills),
/// experience and points, combat arts, art slots and selected art, combos, pack (the gold, the
/// backpack, the items worn, the quests' items, the books read), weapon sets, statistics, wins,
/// runes given, quests' counts, survival counter and quest bits. Its health is the game's ([`Hero`]): a hero
/// carried into a new game stands at full health, as the original's loader makes it (`0x6058A0`).
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Character {
    /// The layout version that wrote this character ([`VERSION`]; 0 for older exports without it).
    #[serde(default)]
    pub version: u32,
    pub name: String,
    pub class: Class,
    pub experience: Experience,
    pub base: opensacred_rules::fight::Base,
    pub arts: Arts,
    pub slots: ArtSlots,
    pub selected: Option<u16>,
    #[serde(default)]
    pub combos: HeroCombos,
    pub pack: pickup::Kept,
    pub sets: WeaponSets,
    #[serde(default)]
    pub tally: Tally,
    /// The hero's latest foes and kills by type, which a load puts back and an import does not
    /// ([`put_character`]).
    #[serde(default)]
    pub kills: Kills,
    /// The records of the levels the hero passed, which a load puts back and an import does not.
    #[serde(default)]
    pub history: History,
    /// The hero's wins of each difficulty (#2464).
    #[serde(default)]
    pub wins: Wins,
    /// The runes of its class that the quests gave it (`rewards::RunesGiven`, #2799).
    #[serde(default)]
    pub runes_given: u32,
    /// Its counts of its quests' rewards and of those since its last set's piece
    /// (`rewards::QuestCounts`, #2886).
    #[serde(default)]
    pub quests: opensacred_rules::rewards::QuestCounts,
    /// The survival counter's seconds (`drops::Survival`), which the original's save keeps as
    /// whole seconds in its header's `+0x44` (#3785).
    #[serde(default)]
    pub survival: f32,
    /// Its quest bits of each difficulty, which the scripts set and test
    /// (`quests::Scripts::quest_bits`), as the original's hero file keeps them in its section
    /// `0xCE` and its save in its stats part (`0x6054B2`, `0x424F13`).
    #[serde(default)]
    pub quest_bits: QuestBits,
    /// Unlocked quick-travel waypoint portals bitmask (`cCreature +0x578`, `0x54B3D0`, `0x604690`,
    /// `0x6058A0`; docs/re/netscript.md, "Quick-travel portals (`Teleporter`, `EE_USEPORTAL`)").
    #[serde(default)]
    pub portals: u32,
}

impl Character {
    /// The character of a save of the version 92 or older, whose `hero.ron` held it with the
    /// game's state (#4192): `hero`'s text read as a character, its name and class the header's,
    /// the game's state's fields passed over.
    pub(crate) fn older(hero: &str, (name, class): (&str, Class)) -> Result<Self> {
        let open = hero.find('(').context("no structure in hero.ron")?;
        let text = format!(
            "{}(name: {}, class: {}, {}",
            &hero[..open],
            ron::to_string(name)?,
            ron::to_string(&class)?,
            &hero[open + 1..]
        );
        Ok(ron::from_str(&text)?)
    }

    /// The hero's level, its experience's.
    pub fn level(&self) -> u32 {
        self.experience.level
    }

    /// The items in its equipment's slots by the slots, as a hero's summary keeps them (`+0x8C`,
    /// docs/02 §9), what its figure on a pedestal wears (`0x6F4E60`): those its pack wears, and
    /// in the hands' slots, 12 the left's and 13 the right's, the halves of its selected weapon
    /// set, which the pack does not hold.
    pub fn equipment(&self) -> Vec<(u8, u32)> {
        let mut equipment = self.pack.equipment();
        if let Some(halves) = self.sets.halves.get(self.sets.selected) {
            for (slot, half) in HANDS.into_iter().zip(halves) {
                if let Some(half) = half
                    && !equipment.iter().any(|&(at, _)| at == slot)
                {
                    equipment.push((slot, half.item));
                }
            }
        }
        equipment.sort_unstable_by_key(|&(slot, _)| slot);
        equipment
    }
}

/// The equipment's slots of the hands, the left's and the right's, whose items are the selected
/// weapon set's halves (#1271).
pub(crate) const HANDS: [u8; 2] = [12, 13];

/// The hero as a save keeps it beside its [`Character`]: the state of its game.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Hero {
    /// Where it stands, in world units over the ground's plane, and its floor, 0 the ground.
    pub at: (f32, f32),
    pub floor: u8,
    /// The heading it faces, in a placement's degrees (`npcs::degrees`), as the original's
    /// creature's record keeps its direction `+0x70` (`0x44FC50`, #3744).
    pub heading: f32,
    pub health: u32,
    #[serde(default)]
    pub effects: Effects,
    pub home: Option<Teleport>,
    /// The time of day (docs/decisions/saves.md, "Calendar date omitted from clock and saves").
    pub clock: Clock,
    /// The steps of its queue under the scripts' anim mode, a `Teleport`'s among them (#2890;
    /// docs/decisions/saves.md, "Queued script waits rebased and begun steps restarted at a load").
    #[serde(default)]
    pub queue: crate::npcs::SavedQueue,
    /// Its shots' chain (`attack::ShotChain`), which the original's creature's stream keeps
    /// (`0x54B761`, #3568).
    #[serde(default = "one")]
    pub chain: f32,
    /// Its knock-downs' marks (`fight::KnockMarks`), the creature's `+0x2B7` word that the stream
    /// keeps whole (`0x54B856`, #3673).
    #[serde(default)]
    pub marks: u8,
    /// The camera's zoom, which the original's save keeps as its current view's `+0xB60` in its
    /// views' part `0x82` and its load gives back (`0x6288F0`, #3740).
    #[serde(default = "one")]
    pub zoom: f32,
    /// Where it was going, which it goes on to after the load (#3742).
    pub walk: Option<Walk>,
    /// The windows that showed, which show again after the load (#3741).
    #[serde(default)]
    pub windows: Windows,
    /// Its blood fountains' part and the bone that one spurted from (#5098).
    pub blood: Option<crate::blood_fountains::SavedBlood>,
    /// Whether its next step is tested as a placement's first (`hero::Body::just_placed`), as
    /// the original's creature's record keeps the walker's flag among its `+0x14` (`0x449AA0`).
    #[serde(default)]
    pub just_placed: bool,
}

/// 1, the camera's zoom and the hero's shots' chain where nothing gives one, which [`gather`]
/// takes so and a save without them reads (#4100).
fn one() -> f32 {
    1.0
}

/// Whether the quest book and the inventory's windows show, as the original's save keeps them in
/// its interface's part `0x9C` (the interface manager's `+0xA8` and `+0x84`, `0x75A970`,
/// `0x75A990`) and its load shows or hides each to match (#3741).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Windows {
    pub book: bool,
    pub inventory: bool,
}

/// Where the hero was going as a save keeps it: its target's point and, where a click chose the
/// level it lies on, that level's floor, 0 the ground; as the original's creature's record keeps
/// its moving action with its point and floor (`+0x150` to `+0x1A3`, `0x54B3D0`), so that a load
/// walks on to the same target. Its way is found anew from where it stands
/// (docs/decisions/movement.md, "Way found anew at a load", "Loads drop backwards gait and NPC
/// placement marks").
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Walk {
    pub to: (f32, f32, f32),
    pub floor: Option<u8>,
}

impl Walk {
    /// The hero's walk under way: its target and the level a click chose of it, `heights`
    /// telling the level's floor.
    fn of(target: Vec3, onto: Option<crate::terrain::Level>, heights: Option<&Heights>) -> Self {
        let floor = onto.map(|level| {
            heights
                .and_then(|heights| heights.floor(level))
                .map_or(0, |(_, floor)| floor)
        });
        Self {
            to: (target.x, target.y, target.z),
            floor,
        }
    }

    /// Its target and the level to send the hero onto there ([`Body::send_to`]): the floor's
    /// level of the building that holds the target's cell on it, the ground's for the floor 0, and
    /// whatever level the way reaches where no building's floor holds the cell.
    fn order(&self, heights: &Heights) -> (Vec3, Option<crate::terrain::Level>) {
        let to = Vec3::new(self.to.0, self.to.1, self.to.2);
        let cell = crate::paths::cell_of(to.x, to.z);
        let level = match self.floor {
            None => None,
            Some(0) => Some(None),
            Some(floor) => heights
                .building_on_floor(cell, usize::from(floor))
                .and_then(|building| heights.floor_level(building, usize::from(floor)))
                .map(Some),
        };
        (to, level)
    }
}

/// A loaded hero's walk to give it once it has landed where the save put it back (#3742).
#[derive(Resource)]
struct WalkOn(Walk);

/// A loaded hero's own horse that it rode at the save, which it mounts again once it has landed,
/// and its health then, which the horse under it raises the most of (`riding::Saddle`, #3743).
#[derive(Resource)]
struct RideOn {
    horse: Entity,
    health: u32,
}

/// The scripts as a save keeps them (#1958; the original's quests, `sdk_SAVELOAD_SERIAL`): the
/// game's seed (`seed::Game`), whose start makes the saved game's tree and placements again, the
/// scripts' state, functions done and `rand()`, and what their play changed of the placements.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
// Named apart from another saved type of its name, which the saves' layout test traces by
// name (#2306); RON writes no struct names.
#[serde(rename = "SavedScripts")]
pub struct Scripts {
    pub seed: u64,
    pub scripts: crate::scripts::Saved,
    pub npcs: crate::npcs::Saved,
}

/// The world as a save keeps it (#1959; the original's object manager, its weather and its map,
/// docs/re/saves.md): the creatures that the sectors keep, those of the sectors in the world gone
/// as their sectors keep them going (`npcs::Creatures`), the hero's followers, the drops lying
/// and flying, the town stash, the merchants' stock, the land explored and the sectors entered,
/// the world map's pin, the weather, its timers of real time from the save's, the buildings'
/// states, the scripts' traps as they stand and their gold arrows.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct World {
    pub creatures: crate::npcs::Creatures,
    pub followers: Vec<crate::npcs::Following>,
    /// The hero's own horse (#2301), the item of its slot 0, its bridle (#2316), and whether the
    /// hero rides it, mounted again once the load's hero has landed (#3743).
    pub horse: Option<crate::npcs::Following>,
    pub bridle: Option<opensacred_rules::drops::Dropped>,
    pub ridden: bool,
    pub drops: Vec<drops::Laid>,
    pub stash: Chest,
    pub wares: Stock,
    pub land: Explored,
    pub sectors: Sectors,
    pub pin: Option<(Vec2, Vec2)>,
    pub weather: Option<opensacred_rules::weather::Weather>,
    /// The stables' stalls that purchases emptied, until their traders fill them (#2907).
    pub stalls: Vec<crate::stables::SavedStall>,
    /// The buildings' states, which the hero's steps and the scripts gave (#2888).
    pub buildings: crate::buildings::SavedBuildings,
    /// The scripts' fields of pills and ghosts laid, their pills eaten among them, and their
    /// fences of lightning, the makers' timers and the segments flying (#3450).
    pub fields: Vec<opensacred_rules::script_traps::Field>,
    pub fences: crate::laser_fences::Saved,
    /// The scripts' gold arrows standing, each one's place and colour (`beacons`, #3456).
    pub arrows: Vec<(Vec3, u32)>,
}

/// What lives in the world as a save keeps it (#3756, the epic #3753), read after the world: the
/// names that the save's references point at (`names::Refs`, #3755) and the creatures' doings
/// (`doings`), which a load gives back once its scene is whole ([`resume`]).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Live {
    pub refs: Refs,
    #[serde(default)]
    pub doings: crate::doings::Doings,
    #[serde(default)]
    pub things: Things,
    /// The dead creatures' bodies, lying and dying (#3762).
    #[serde(default)]
    pub bodies: Vec<crate::npcs::SavedBody>,
    /// The changelings' animals, which no sector keeps (#3767).
    #[serde(default)]
    pub animals: Vec<crate::npcs::SavedAnimal>,
    /// The scripts' special objects (#3768).
    #[serde(default)]
    pub specials: Specials,
    /// The looks (#3773).
    #[serde(default)]
    pub looks: Looks,
}

/// The looks as a save keeps them (#3773, the epic #3753; docs/decisions/drawing.md, "Effects in
/// flight kept through a load"): the bursts, of which the hits' sparks, the changelings' sparks,
/// the poison rings', the lightnings' and the scripts' smokes and the level-ups' sparks are made
/// (`puffs`).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Looks {
    pub puffs: Vec<crate::puffs::SavedPuff>,
    /// The bolts' and the guns' looks (#3774): the grenades' impacts, the hard rays' steps, the
    /// chain bolts and their impacts, and the trails that outlive their bolts (a flying bolt's
    /// goes with it, `bolts::SavedBolt`).
    pub impacts: Vec<crate::grenade_impacts::SavedImpact>,
    pub rays: Vec<crate::hard_rays::SavedRay>,
    pub chain_bolts: (
        Vec<crate::chain_bolts::SavedChainBolt>,
        Vec<crate::chain_bolts::SavedChainImpact>,
    ),
    pub trails: Vec<crate::bolt_trails::SavedTrail>,
    /// The guns' flashes, the beams' segments, the club arrows' rings and the arts' streaks.
    pub flashes: Vec<crate::gun_fires::SavedFlash>,
    pub beams: Vec<crate::beams::SavedSegment>,
    pub rings: Vec<crate::arrow_sights::SavedRing>,
    pub streaks: Vec<crate::weapon_streaks::SavedStreaks>,
    /// The Seraphim's and the Mage's looks (#3775): the explosions, the meteors, the light
    /// strikes, the Seraphim's sights, the gusts, the ice splinters that outlive their bolts and
    /// the horses' floops; the auras' own looks go with their auras (`spells::SavedSpellObject`).
    pub blasts: Vec<crate::explosions::SavedBlast>,
    pub meteors: Vec<crate::meteors::SavedMeteor>,
    pub light_strikes: Vec<crate::light_strikes::SavedLightStrike>,
    pub sera_sights: Vec<crate::sera_sights::SavedSight>,
    pub gusts: Vec<crate::twisters::SavedGust>,
    pub splinters: Vec<crate::ice_splinters::SavedSplinters>,
    pub floops: Vec<crate::floops::SavedFloops>,
    /// The Wood Elf's, the Dark Elf's and the Vampiress's looks (#3776): the multiple shots'
    /// sights and the round strikes' rings, the plant cages, the nature's healings, the dark wards
    /// and the dark helices; the spells' objects' own looks go with their objects
    /// (`spells::SpellLook`), and the spikes with their flames (`creature_casts::SavedCastObject`).
    pub elf_sights: (
        Vec<crate::elf_sights::SavedElfSight>,
        Vec<crate::elf_sights::SavedElfRing>,
    ),
    pub cages: Vec<crate::plant_cages::SavedCage>,
    pub healings: Vec<crate::plant_healings::SavedHealing>,
    pub wards: Vec<crate::dark_wards::SavedWard>,
    pub helices: Vec<crate::dark_helices::SavedHelix>,
    /// The Dwarf's, the Daemon's and the Gladiator's looks (#3777): the armours, the berserks, the
    /// burrowings, the greeds, the war cries' signs, the guns' sights, the forces of hell, the
    /// demons' deaths, the forms, the Gladiator's sight and the war cries; the spells' objects'
    /// own looks go with their objects (`spells::SpellLook`).
    pub armours: Vec<crate::dwarf_armours::SavedSight>,
    pub berserks: Vec<crate::dwarf_berserks::SavedSight>,
    pub burrows: Vec<crate::dwarf_burrows::SavedSight>,
    pub greeds: Vec<crate::dwarf_greeds::SavedSight>,
    pub cry_signs: Vec<crate::war_cry_signs::SavedSight>,
    pub gun_sights: Vec<crate::dwarf_fires::SavedSight>,
    pub forces: Vec<crate::hell_forces::SavedForce>,
    pub deaths: Vec<crate::demon_deaths::SavedDeath>,
    pub forms: Vec<crate::demon_forms::SavedForm>,
    pub glad_sight: Option<opensacred_rules::particles::GladSight>,
    pub cries: Vec<crate::war_cries::SavedCry>,
    /// The fight's and the bodies' looks (#3778): the knockouts, the doom signs, the teleports,
    /// the stones, the reanimations, the burning bones, the goblins' impacts, the banishing's runes
    /// and the battle fogs.
    pub knockouts: Vec<crate::knockouts::SavedLook>,
    pub doom_signs: Vec<crate::doom_signs::SavedLook>,
    pub teleports: Vec<crate::teleports::SavedLook>,
    pub stones: Vec<crate::stones::SavedLook>,
    pub reanimations: Vec<crate::reanimations::SavedLook>,
    pub burning_bones: Vec<crate::burning_bones::SavedLook>,
    pub goblin_impacts: Vec<crate::goblin_impacts::SavedLook>,
    pub runes: Vec<crate::banishing_runes::SavedLook>,
    pub battle_fogs: Vec<crate::battle_fogs::SavedLook>,
    /// The bearers' looks and the casts' glows (#3779): the healings', the speeds' and the
    /// holdings' sights, and the looks that outlive their objects of the traps' balls and
    /// landings, the homing fires and the flying skulls.
    pub healing_sights: Vec<crate::healings::SavedLook>,
    pub speed_sights: Vec<crate::speed_sights::SavedLook>,
    pub holding_sights: Vec<crate::holding_sights::SavedLook>,
    pub trap_balls: Vec<crate::trap_balls::SavedLook>,
    pub trap_landings: Vec<crate::trap_landings::SavedLook>,
    pub homing_fires: Vec<crate::homing_fires::SavedLook>,
    pub flying_skulls: Vec<crate::flying_skulls::SavedLook>,
    /// The shields', the casts' sights and the scripts' objects' looks (#3814): the shields and
    /// the regenerations, the casts' sights, the bubbles that outlive their bolts and their sonar
    /// rings, the bubble prisons, the magic prisons and the stargates.
    pub shields: Vec<crate::shields::SavedLook>,
    pub cast_sights: Vec<crate::cast_sights::SavedLook>,
    pub bubbles: Vec<crate::bubble_traps::SavedLook>,
    pub sonars: Vec<crate::bubble_traps::SavedSonar>,
    pub bubble_prisons: Vec<crate::bubble_prisons::SavedLook>,
    pub prisons: Vec<crate::prisons::SavedLook>,
    pub stargates: Vec<crate::stargates::SavedLook>,
    /// The Vampiress's and the souls' looks (#3809): the domination's rings and the raising's
    /// pentagrams, the bites' sights, her casts' sights, the souls' sparks that outlive their
    /// souls, and the soulcatchers with their objects.
    pub vamp_sights: Vec<crate::vamp_sights::SavedLook>,
    pub bite_sights: Vec<crate::bite_sights::SavedLook>,
    pub vamp_casts: crate::vamp_casts::SavedSights,
    pub soul_sparks: Vec<crate::soul_sparks::SavedLook>,
    pub soulcatchers: Vec<crate::soulcatchers::SavedCatcher>,
    /// The marks', the blood's and the strikes' looks (#3812): the marks, the blood fountains,
    /// the body parts, the blows' sights, the summonings' sights, the big demon's summonings,
    /// the lightnings, the poison rings and the hit sparks' lights.
    pub marks: Vec<crate::marks::SavedMark>,
    pub fountains: Vec<crate::blood_fountains::SavedFountain>,
    pub body_parts: Vec<crate::body_parts::SavedPart>,
    pub blows: Vec<crate::blow_sights::Kept>,
    pub summon_looks: Vec<crate::summon_looks::SavedLook>,
    pub summonings: Vec<crate::summonings::SavedLook>,
    pub lightnings: Vec<crate::lightning_strikes::SavedStrike>,
    pub poison_rings: Vec<crate::poison_rings::SavedRing>,
    pub spark_lamps: Vec<crate::hit_sparks::SavedLamp>,
    /// The changeling's rings' objects (#4056).
    pub changeling_rings: Vec<crate::changeling_rings::SavedLook>,
    /// The Gladiator's rings under the bearers of his heroic courage and his dagger stare (#4074).
    pub glad_rings: Vec<crate::glad_rings::SavedRings>,
    /// Per-vertex blood spatter on wounded creature models (part `0x94`, `0x403EA0`).
    pub blood_stains: Vec<crate::blood_stains::SavedStains>,
}

impl MapEntities for Looks {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.puffs.map_entities(mapper);
        self.flashes.map_entities(mapper);
        self.streaks.map_entities(mapper);
        self.light_strikes.map_entities(mapper);
        self.sera_sights.map_entities(mapper);
        self.gusts.map_entities(mapper);
        self.floops.map_entities(mapper);
        self.elf_sights.0.map_entities(mapper);
        self.elf_sights.1.map_entities(mapper);
        self.cages.map_entities(mapper);
        self.healings.map_entities(mapper);
        self.wards.map_entities(mapper);
        self.glad_rings.map_entities(mapper);
        self.helices.map_entities(mapper);
        self.armours.map_entities(mapper);
        self.berserks.map_entities(mapper);
        self.burrows.map_entities(mapper);
        self.greeds.map_entities(mapper);
        self.cry_signs.map_entities(mapper);
        self.gun_sights.map_entities(mapper);
        self.forces.map_entities(mapper);
        self.forms.map_entities(mapper);
        self.cries.map_entities(mapper);
        self.knockouts.map_entities(mapper);
        self.teleports.map_entities(mapper);
        self.stones.map_entities(mapper);
        self.burning_bones.map_entities(mapper);
        self.healing_sights.map_entities(mapper);
        self.speed_sights.map_entities(mapper);
        self.holding_sights.map_entities(mapper);
        self.shields.map_entities(mapper);
        self.cast_sights.map_entities(mapper);
        self.bubble_prisons.map_entities(mapper);
        self.prisons.map_entities(mapper);
        self.stargates.map_entities(mapper);
        self.vamp_sights.map_entities(mapper);
        self.bite_sights.map_entities(mapper);
        self.vamp_casts.map_entities(mapper);
        self.soulcatchers.map_entities(mapper);
        self.fountains.map_entities(mapper);
        self.meteors.map_entities(mapper);
        self.blows.map_entities(mapper);
        self.summonings.map_entities(mapper);
        self.lightnings.map_entities(mapper);
        self.blood_stains.map_entities(mapper);
    }
}

/// The scripts' special objects as a save keeps them (#3768, the epic #3753): Shaddar's slaves
/// and the big demon's illusion, which their sectors place no more and a load makes again of
/// their placements, and the zhadums' guards, whose sector's `Enter` makes them again.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Specials {
    pub slaves: Vec<crate::shaddar_slaves::SavedSlave>,
    pub illusions: Vec<crate::demon_illusions::SavedIllusion>,
    pub zhadums: Vec<crate::zhadums::SavedZhadum>,
}

impl MapEntities for Specials {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.slaves.map_entities(mapper);
    }
}

/// The things in flight as a save keeps them (#3760, the epic #3753; docs/decisions/drawing.md,
/// "Effects in flight kept through a load"): the arrows flying and stuck (`arrows`) and the bolts
/// (`bolts`), each with its references by their names.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Things {
    pub arrows: Vec<crate::arrows::SavedArrow>,
    pub stuck: Vec<crate::arrows::SavedStuck>,
    pub bolts: Vec<crate::bolts::SavedBolt>,
    /// The blasts spreading (#3765).
    pub blasts: Vec<crate::blast::SavedBlasting>,
    /// The things thrown and shot (#3769): the mortar's shells, the hero's hurled weapon, the
    /// spits, the creatures' daggers, the creatures' casts' objects, the summonings and the
    /// skulls.
    pub shells: Vec<crate::guns::Shell>,
    pub hurled: Vec<crate::hurled::SavedHurled>,
    pub spits: Vec<crate::spits::SavedSpit>,
    pub daggers: Vec<crate::creature_arts::SavedDagger>,
    pub casts: Vec<crate::creature_casts::SavedCastObject>,
    pub summonings: Vec<crate::followers::SavedSummoning>,
    pub skulls: Vec<crate::spells::SavedSkull>,
    /// The spells' objects (#3770).
    pub spells: Vec<crate::spells::SavedSpellObject>,
    /// The Daemon's breaths and the dragons' fires (#3772).
    pub breaths: crate::breath::SavedBreaths,
    pub dragon_fires: Vec<crate::dragon_fires::SavedDragonFire>,
    /// The Dark Elf's souls on their way and fading (#3809).
    pub souls: Vec<crate::souls::SavedSoul>,
    pub fading_souls: Vec<crate::souls::SavedFading>,
}

impl MapEntities for Things {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.arrows.map_entities(mapper);
        self.stuck.map_entities(mapper);
        self.bolts.map_entities(mapper);
        self.blasts.map_entities(mapper);
        self.shells.map_entities(mapper);
        self.hurled.map_entities(mapper);
        self.spits.map_entities(mapper);
        self.daggers.map_entities(mapper);
        self.casts.map_entities(mapper);
        self.summonings.map_entities(mapper);
        self.skulls.map_entities(mapper);
        self.spells.map_entities(mapper);
        self.breaths.map_entities(mapper);
        self.dragon_fires.map_entities(mapper);
        self.souls.map_entities(mapper);
        self.fading_souls.map_entities(mapper);
    }
}

/// The things in flight of `world`, their references kept by their names in `refs`.
fn things_of(world: &mut bevy::prelude::World, refs: &mut Refs) -> Things {
    let (arrows, stuck) = crate::arrows::saved(world);
    let bolts = crate::bolts::saved(world);
    let blasts = crate::blast::saved(world);
    let (souls, fading_souls) = crate::souls::saved(world);
    crate::names::mapped(
        Things {
            arrows,
            stuck,
            bolts,
            blasts,
            shells: crate::guns::saved(world),
            hurled: crate::hurled::saved(world),
            spits: crate::spits::saved(world),
            daggers: crate::creature_arts::saved_daggers(world),
            casts: crate::creature_casts::saved_objects(world),
            summonings: crate::followers::saved_summonings(world),
            skulls: crate::spells::saved_skulls(world),
            spells: crate::spells::saved_objects(world),
            breaths: crate::breath::saved(world),
            dragon_fires: crate::dragon_fires::saved(world),
            souls,
            fading_souls,
        },
        &mut Saving { world, refs },
    )
}

/// The saves' directory: `saves/` beside the settings' file, else in the configuration
/// directory.
pub(crate) fn directory(settings: Option<&SettingsFile>) -> Option<PathBuf> {
    settings
        .and_then(SettingsFile::path)
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .or_else(crate::settings::config_dir)
        .or_else(|| cfg!(target_arch = "wasm32").then(|| PathBuf::from("profile")))
        .map(|dir| dir.join(DIRECTORY))
}

/// The file of the save `name`: a name of letters, digits, blanks, `-` and `_`.
fn file(dir: &Path, name: &str) -> Result<PathBuf> {
    let name = name.trim();
    ensure!(
        !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_')),
        "{name:?}: a save's name is letters, digits, blanks, - and _"
    );
    Ok(dir.join(format!("{name}.{EXTENSION}")))
}

/// The text of a part of a save or of a hero of the heroes' folder (#4095): pretty RON, UTF-8,
/// its lines ending in `\n` alone, the fields' names written and the structures' not.
pub(crate) fn text_of<T: Serialize>(value: &T) -> Result<String> {
    let config = ron::ser::PrettyConfig::default().new_line("\n");
    Ok(ron::ser::to_string_pretty(value, config)?)
}

/// The part `name` of `archive` read from its RON (#4095), an error naming the part and RON's
/// place and message where it does not read.
pub(crate) fn part_of<T: DeserializeOwned>(archive: &Archive, name: &str) -> Result<T> {
    let bytes = archive
        .read(name)
        .with_context(|| format!("no {name}"))?
        .with_context(|| format!("reading {name}"))?;
    ron::de::from_bytes(&bytes).with_context(|| format!("reading {name}"))
}

/// Writes the ZIP of `entries` at `path` (#4095), each a name and its bytes, deflated but a PNG:
/// into a file beside it first, renamed over it once whole, so that a write that fails leaves
/// what `path` held as it was.
pub(crate) fn write_parts(path: &Path, entries: &[(&str, &[u8])]) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
    }
    let mut partial = path.as_os_str().to_owned();
    partial.push(".partial");
    let partial = PathBuf::from(partial);
    let zip = || -> std::io::Result<()> {
        let mut writer = Writer::create(&partial)?;
        for (name, data) in entries {
            writer.add(name, data, !name.ends_with(".png"))?;
        }
        writer.finish()?;
        fs::rename(&partial, path)
    };
    let written = zip();
    if written.is_err() {
        // What was written of the file beside it goes; where that fails too, the next
        // save's write takes the file over.
        fs::remove_file(&partial).ok();
    }
    written.with_context(|| format!("writing {}", path.display()))
}

/// Writes a save of `header`, its `picture`, `character`, `hero`, `scripts`, `world` and `live`
/// at `path` (#4095): the header first, then the picture, which the saves' list reads with it,
/// then the parts.
pub fn write(
    path: &Path,
    (header, picture): (&Header, Option<&Picture>),
    (character, hero): (&Character, &Hero),
    (scripts, world, live): (&Scripts, &World, &Live),
) -> Result<()> {
    let header = text_of(header).context("writing the header")?;
    let parts = [
        (
            CHARACTER,
            text_of(character).context("writing the character")?,
        ),
        (HERO, text_of(hero).context("writing the hero")?),
        (SCRIPTS, text_of(scripts).context("writing the scripts")?),
        (WORLD, text_of(world).context("writing the world")?),
        (LIVE, text_of(live).context("writing what lives")?),
    ];
    let mut entries = vec![(HEADER, header.as_bytes())];
    entries.extend(picture.map(|picture| (PICTURE, picture.0.as_slice())));
    entries.extend(parts.iter().map(|(name, text)| (*name, text.as_bytes())));
    write_parts(path, &entries)
}

/// The header of the save at `path` and its picture, read alone (#4095).
fn header(path: &Path) -> Result<(Header, Option<Picture>)> {
    let archive = Archive::open(path).with_context(|| format!("reading {}", path.display()))?;
    let header = part_of(&archive, HEADER).with_context(|| path.display().to_string())?;
    let picture = archive
        .read(PICTURE)
        .transpose()
        .with_context(|| format!("{}: reading {PICTURE}", path.display()))?;
    Ok((header, picture.map(Picture)))
}

/// A save's parts as [`read`] gives them.
#[derive(Debug)]
pub struct Parts {
    pub header: Header,
    pub character: Character,
    pub hero: Hero,
    pub scripts: Scripts,
    pub world: World,
    pub live: Live,
}

/// Reads the save at `path` (#4095), whatever version wrote it (where the original's `0x61B6F0`
/// admits only versions 21 to 27 unless `0x182EE38` bit `0x4000000` is set;
/// docs/decisions/saves.md, "A save of any version loaded"): refused where a part does not read,
/// the error naming the file, the part and RON's place and message. A save of the version 92 or
/// older, which has no character's part, takes its character from its hero's
/// ([`Character::older`], #4192).
pub fn read(path: &Path) -> Result<Parts> {
    let archive = Archive::open(path).with_context(|| format!("reading {}", path.display()))?;
    let parts = || -> Result<_> {
        let header: Header = part_of(&archive, HEADER)?;
        let character = if archive.contains(CHARACTER) {
            part_of(&archive, CHARACTER)?
        } else {
            let bytes = archive
                .read(HERO)
                .with_context(|| format!("no {HERO}"))?
                .with_context(|| format!("reading {HERO}"))?;
            let text = String::from_utf8(bytes).with_context(|| format!("reading {HERO}"))?;
            Character::older(&text, (&header.hero, header.class))
                .with_context(|| format!("reading the character of {HERO}"))?
        };
        let mut parts = Parts {
            header,
            character,
            hero: part_of(&archive, HERO)?,
            scripts: part_of(&archive, SCRIPTS)?,
            world: part_of(&archive, WORLD)?,
            live: part_of(&archive, LIVE)?,
        };
        if parts.header.version < QUEST_BITS_KEPT {
            parts.character.quest_bits = older_quest_bits(&parts.scripts.scripts.state);
        }
        Ok(parts)
    };
    parts().with_context(|| path.display().to_string())
}

/// The hero's quest bits of a save older than [`QUEST_BITS_KEPT`], whose scripts' variable
/// `HeroQBit` kept the bits 0 to 31 of the difficulty played, a bit past 31 on the bit of its
/// number modulo 32.
fn older_quest_bits(scripts: &opensacred_rules::quests::Scripts) -> QuestBits {
    let word = scripts.variables.value(crate::scripts::QUEST_BITS);
    QuestBits::of_word(scripts.difficulty, u32::from_ne_bytes(word.to_ne_bytes()))
}

/// The saves in `dir`, each its file's name and its header, the newest first; a file that does
/// not read is left out.
pub fn list(dir: &Path) -> Vec<(String, Header)> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut saves: Vec<(String, Header)> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == EXTENSION))
        .filter_map(|path| {
            let (header, _) = header(&path).ok()?;
            let stem = path.file_stem()?.to_string_lossy().into_owned();
            Some((stem, header))
        })
        .collect();
    saves.sort_by(|a, b| b.1.saved.cmp(&a.1.saved).then_with(|| a.0.cmp(&b.0)));
    saves
}

/// A slot's save as the saves' window lists it (#1990): its file's name, its header and its
/// picture, and whether it does not read, a postcard save of before #4095 or one whose header
/// does not read ([`unread_header`]), which the window lists and does not load (#3171).
#[derive(Clone, Debug)]
pub struct Slot {
    pub stem: String,
    pub header: Header,
    pub picture: Option<Picture>,
    pub stale: bool,
}

/// The header that the saves' window lists a save at `path` by where its own does not read
/// (#3171, #4095): a postcard save's of before #4095 where it reads as the last postcard
/// layout's, else one of the version that its bytes begin with, named by its file's `stem` and
/// dated by the file's time; one of no version so named for a ZIP whose header does not read,
/// `error` in the log; none for a file of neither, an empty one among them.
fn unread_header(path: &Path, stem: &str, error: &anyhow::Error) -> Option<Header> {
    let version = if Archive::open(path).is_ok() {
        warn!("saves: {error:#}");
        0
    } else {
        let bytes = fs::read(path).ok()?;
        if let Ok((header, _)) = postcard::take_from_bytes::<Header>(&bytes) {
            return Some(header);
        }
        postcard::take_from_bytes::<u32>(&bytes).ok()?.0
    };
    #[cfg(target_arch = "wasm32")]
    let saved = 0;
    #[cfg(not(target_arch = "wasm32"))]
    let saved = fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_secs());
    Some(Header {
        version,
        name: stem.to_owned(),
        class: Class::default(),
        hero: String::new(),
        difficulty: Difficulty::default(),
        level: 0,
        clock: 0.0,
        saved,
        tree: None,
    })
}

/// Whether `stem` names a slot's file: `GAME` and digits as its fifth and sixth characters
/// (`0x71EAA0`), the slot 0 the quick save's.
fn slot_of(stem: &str) -> Option<u32> {
    let rest = stem.strip_prefix("GAME")?;
    let digits = rest.get(..2)?;
    digits
        .bytes()
        .all(|byte| byte.is_ascii_digit())
        .then(|| rest.parse().ok())
        .flatten()
}

/// The slots' saves in `dir` (`0x71EAA0`): the quick save of the slot 0 apart, the others by
/// their files' names as text, as the original sorts them; a save that does not read among them
/// ([`unread_header`], #3171, #4095), a file of no save at all left out.
pub fn slots(dir: &Path) -> (Option<Slot>, Vec<Slot>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return (None, Vec::new());
    };
    let mut slots: Vec<(u32, Slot)> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == EXTENSION))
        .filter_map(|path| {
            let stem = path.file_stem()?.to_string_lossy().into_owned();
            let slot = slot_of(&stem)?;
            let (header, picture, stale) = match header(&path) {
                Ok((header, picture)) => (header, picture, false),
                Err(e) => (unread_header(&path, &stem, &e)?, None, true),
            };
            Some((
                slot,
                Slot {
                    stem,
                    header,
                    picture,
                    stale,
                },
            ))
        })
        .collect();
    slots.sort_by(|a, b| a.1.stem.cmp(&b.1.stem));
    let quick = slots
        .iter()
        .position(|(slot, _)| *slot == 0)
        .map(|at| slots.remove(at).1);
    (quick, slots.into_iter().map(|(_, slot)| slot).collect())
}

/// The saves' directory of this run.
pub fn saves_directory(world: &bevy::prelude::World) -> Option<PathBuf> {
    directory(world.get_resource::<SettingsFile>())
}

/// Erases the save `stem` of `dir` (the saves' window's Delete, `0x71CC90`'s action 8).
pub fn erase(dir: &Path, stem: &str) -> Result<()> {
    let path = file(dir, stem)?;
    fs::remove_file(&path).with_context(|| format!("erasing {}", path.display()))?;
    info!("saves: {} erased", path.display());
    Ok(())
}

/// The hash-ordered sets and maps of a save written sorted (#4095), through
/// `#[serde(serialize_with)]`: a hash set or map writes its items in another order at each
/// write, so that the same game saved twice would differ in its text and two saves would not
/// compare line by line. They read back as they are.
pub(crate) mod sorted {
    use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
    use std::hash::BuildHasher;

    use serde::{Serialize, Serializer};

    /// `set`'s items in their order.
    pub fn set<T: Ord + Serialize, H: BuildHasher, S: Serializer>(
        set: &HashSet<T, H>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(set.iter().collect::<BTreeSet<_>>())
    }

    /// `map`'s entries in their keys' order.
    pub fn map<K: Ord + Serialize, V: Serialize, H: BuildHasher, S: Serializer>(
        map: &HashMap<K, V, H>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.collect_map(map.iter().collect::<BTreeMap<_, _>>())
    }
}

/// The hero and the game as they stand, to save as `name`: the save's header, the hero's
/// character and its game's state.
pub(crate) fn gather(
    world: &mut bevy::prelude::World,
    name: &str,
    refs: &mut Refs,
) -> Result<(Header, Character, Hero)> {
    let request = world
        .get_resource::<crate::game::Request>()
        .map(|request| request.0.clone())
        .unwrap_or_default();
    let mut heroes = world.query_filtered::<(
        Entity,
        &Transform,
        &Body,
        &crate::fight::Base,
        &Health,
        (
            Option<&Effects>,
            Option<&crate::npcs::ScriptQueue>,
            Option<&crate::attack::ShotChain>,
            Option<&crate::fight::KnockMarks>,
        ),
    ), With<Body>>();
    let (entity, transform, body, base, health, (effects, queue, chain, marks)) =
        heroes.iter(world).next().context("no hero to save")?;
    let blood = crate::blood_fountains::blood_of(world, entity);
    let chain = chain.map_or_else(one, |chain| chain.0);
    let marks = marks.map_or(0, |marks| marks.0);
    // A dead hero, which rises at its home, is not saved: its save would load it dead
    // (docs/decisions/saves.md, "Dead hero not saved").
    ensure!(health.current > 0, "the hero is dead");
    let floor = world
        .get_resource::<Heights>()
        .and_then(|heights| heights.floor(body.level()))
        .map_or(0, |(_, floor)| floor);
    let now = world
        .get_resource::<Time<Real>>()
        .map_or(0.0, Time::<Real>::elapsed_secs_f64);
    let heading = crate::npcs::heading_of(transform.rotation);
    let just_placed = body.just_placed();
    // Its walk under way, but one its scripts' queue gives it, which the queue gives again.
    let walk = body
        .target()
        .filter(|_| queue.is_none_or(crate::npcs::ScriptQueue::is_empty))
        .map(|target| Walk::of(target, body.onto(), world.get_resource::<Heights>()));
    let (at, base, health, effects, queue) = (
        (transform.translation.x, transform.translation.z),
        base.0,
        health.current,
        crate::names::mapped(
            effects.cloned().unwrap_or_default(),
            &mut Saving { world, refs },
        ),
        queue.map(|queue| queue.saved(now)).unwrap_or_default(),
    );
    let resource = |what: &str| format!("no {what} to save");
    let experience = *world
        .get_resource::<crate::fight::Experience>()
        .with_context(|| resource("experience"))?;
    let difficulty = world
        .get_resource::<crate::game::Difficulty>()
        .map(|d| d.0)
        .unwrap_or_default();
    let clock = world
        .get_resource::<Clock>()
        .cloned()
        .with_context(|| resource("clock"))?;
    let zoom = world
        .query_filtered::<&Projection, crate::iso::Eye>()
        .iter(world)
        .find_map(|projection| match projection {
            Projection::Orthographic(ortho) => Some(ortho.scale),
            _ => None,
        })
        .unwrap_or_else(one);
    let class = request.class.unwrap_or_default();
    let hero_name = request
        .name
        .clone()
        .unwrap_or_else(|| class.name().to_owned());
    let character = Character {
        version: VERSION,
        name: hero_name.clone(),
        class,
        experience: experience.0,
        base,
        arts: world
            .get_resource::<arts::HeroArts>()
            .map(|arts| arts.arts.clone())
            .with_context(|| resource("arts"))?,
        slots: world
            .get_resource::<ArtSlots>()
            .cloned()
            .unwrap_or_default(),
        selected: world.get_resource::<making::Selected>().and_then(|s| s.0),
        combos: world
            .get_resource::<HeroCombos>()
            .cloned()
            .unwrap_or_default(),
        pack: world
            .get_resource::<Pack>()
            .map(Pack::kept)
            .with_context(|| resource("pack"))?,
        sets: world
            .get_resource::<WeaponSets>()
            .cloned()
            .unwrap_or_default(),
        tally: world.get_resource::<Tally>().copied().unwrap_or_default(),
        kills: world.get_resource::<Kills>().cloned().unwrap_or_default(),
        history: world.get_resource::<History>().cloned().unwrap_or_default(),
        wins: world.get_resource::<Wins>().copied().unwrap_or_default(),
        runes_given: world
            .get_resource::<crate::rewards::RunesGiven>()
            .map_or(0, |given| given.0),
        quests: world
            .get_resource::<crate::rewards::QuestCounts>()
            .map(|counts| counts.0)
            .unwrap_or_default(),
        survival: world
            .get_resource::<drops::Survival>()
            .map_or(0.0, drops::Survival::seconds),
        quest_bits: world
            .get_non_send::<crate::scripts::Live>()
            .map(crate::scripts::Live::quest_bits)
            .unwrap_or_default(),
        portals: world
            .get_resource::<crate::portals::Unlocked>()
            .map_or(0, |portals| portals.0),
    };
    let hero = Hero {
        at,
        floor,
        heading,
        health,
        effects,
        home: world.get_resource::<HeroHome>().and_then(|home| home.0),
        clock: clock.clone(),
        queue,
        chain,
        marks,
        zoom,
        walk,
        blood,
        just_placed,
        windows: Windows {
            book: world
                .get_resource::<crate::quest_book::Book>()
                .is_some_and(|book| book.shown),
            inventory: world
                .get_resource::<crate::inventory::Shown>()
                .is_some_and(|shown| shown.0),
        },
    };
    let header = Header {
        version: VERSION,
        name: name.trim().to_owned(),
        class,
        hero: hero_name,
        difficulty,
        level: experience.0.level,
        clock: clock.minutes() * 60.0,
        saved: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs()),
        tree: request.tree.clone(),
    };
    Ok((header, character, hero))
}

/// The scripts as they stand, to save.
fn scripts(world: &bevy::prelude::World) -> Result<Scripts> {
    let seed = world
        .get_resource::<crate::seed::Game>()
        .context("no game's seed to save")?;
    let live = world
        .get_non_send::<crate::scripts::Live>()
        .context("the scripts do not run")?;
    let npcs = world
        .get_resource::<crate::npcs::Npcs>()
        .context("no NPCs to save")?;
    Ok(Scripts {
        seed: seed.0,
        scripts: live.saved(),
        npcs: npcs.saved(),
    })
}

/// The world as it stands, to save.
fn world_of(world: &mut bevy::prelude::World, refs: &mut Refs) -> Result<World> {
    let creatures = crate::npcs::creatures(world).context("no NPCs to save")?;
    // The followers' and the horse's effects' sources by their names (#3755).
    let followers = crate::npcs::following(world);
    let horse = crate::npcs::mount_of(world);
    let (followers, horse) = {
        let mut saving = Saving { world, refs };
        (
            crate::names::mapped(followers, &mut saving),
            horse.map(|horse| crate::names::mapped(horse, &mut saving)),
        )
    };
    let bridle = crate::riding::bridle_of(world);
    let ridden = horse.is_some() && crate::riding::rides_own(world);
    let drops = drops::laid(world);
    // The weather's timers from the save's time of real time, which a load's run starts anew
    // (docs/decisions/saves.md, "Weather and flier timers kept and rebased through a save").
    let now = world
        .get_resource::<Time<Real>>()
        .map_or(0.0, |time| time.elapsed_secs_f64() * 1_000.0);
    let weather = world
        .get_resource::<crate::weather::Weather>()
        .map(|weather| {
            let mut state = weather.state.clone();
            state.rebase(-now);
            state
        });
    Ok(World {
        creatures,
        followers,
        horse,
        bridle,
        ridden,
        drops,
        stash: world.get_resource::<Chest>().cloned().unwrap_or_default(),
        wares: world
            .get_resource::<Wares>()
            .map(|wares| wares.0.clone())
            .unwrap_or_default(),
        land: world
            .get_resource::<Land>()
            .map(|land| land.0.clone())
            .unwrap_or_default(),
        sectors: world
            .get_resource::<MapSectors>()
            .map(|sectors| sectors.0.clone())
            .unwrap_or_default(),
        pin: world.get_resource::<Map>().and_then(Map::pinned),
        weather,
        stalls: crate::stables::saved_stalls(world),
        buildings: world
            .get_resource::<crate::buildings::Buildings>()
            .map(crate::buildings::Buildings::saved)
            .unwrap_or_default(),
        fields: crate::pill_fields::saved(world),
        fences: crate::laser_fences::saved(world),
        arrows: crate::beacons::saved(world),
    })
}

/// Saves the game as `name`, as the saves' window saves it (#4019): into the slot whose save is
/// named so ([`slot_named`]), else the first free slot ([`free_slot`]), once its picture is taken
/// ([`picture_first`]); the file it goes to.
pub fn save(world: &mut bevy::prelude::World, name: &str) -> Result<PathBuf> {
    let name = name.trim();
    ensure!(!name.is_empty(), "a save's name is not empty");
    ensure!(!saving(world), "another save waits for its picture");
    let dir = directory(world.get_resource::<SettingsFile>()).context("no directory for saves")?;
    let stem = slot_named(&dir, name).unwrap_or_else(|| free_slot(&dir));
    let path = file(&dir, &stem)?;
    picture_first(
        world,
        Waits::Named {
            stem,
            name: name.to_owned(),
        },
    );
    Ok(path)
}

/// The file of the slot whose save is named `name` (#4019): the first by the files' names, the
/// quick save's first; none where no slot's save of this version is so named.
fn slot_named(dir: &Path, name: &str) -> Option<String> {
    let (quick, saves) = slots(dir);
    quick
        .into_iter()
        .chain(saves)
        .find(|slot| !slot.stale && slot.header.name == name)
        .map(|slot| slot.stem)
}

/// Whether a save waits for its picture, which a script waits for in turn.
pub fn saving(world: &bevy::prelude::World) -> bool {
    world.get_resource::<Waiting>().is_some_and(Waiting::waits)
}

/// Saves the game as `name` in the file `stem` of the saves' directory, as the original's save
/// keeps its name inside its slot's file (`GAME%.2d.PAK`, docs/re/saves.md), the hero's values
/// as they stand (docs/decisions/saves.md, "Cheater check left out").
pub(crate) fn save_in(world: &mut bevy::prelude::World, stem: &str, name: &str) -> Result<PathBuf> {
    let dir = directory(world.get_resource::<SettingsFile>()).context("no directory for saves")?;
    let path = file(&dir, stem)?;
    let mut refs = Refs::default();
    let (header, character, hero) = gather(world, name, &mut refs)?;
    let scripts = scripts(world)?;
    let kept = world_of(world, &mut refs)?;
    let doings = crate::doings::gather(world, &mut refs);
    let things = things_of(world, &mut refs);
    let bodies = crate::npcs::bodies(world);
    let animals = crate::npcs::animals(world);
    let specials = Specials {
        slaves: crate::shaddar_slaves::saved(world),
        illusions: crate::demon_illusions::saved(world),
        zhadums: crate::zhadums::saved(world),
    };
    let specials = crate::names::mapped(
        specials,
        &mut Saving {
            world,
            refs: &mut refs,
        },
    );
    let looks = Looks {
        puffs: crate::puffs::saved(world),
        impacts: crate::grenade_impacts::saved(world),
        rays: crate::hard_rays::saved(world),
        chain_bolts: crate::chain_bolts::saved(world),
        trails: crate::bolt_trails::saved(world).1,
        flashes: crate::gun_fires::saved(world),
        beams: crate::beams::saved(world),
        rings: crate::arrow_sights::saved(world),
        streaks: crate::weapon_streaks::saved(world),
        blasts: crate::explosions::saved(world),
        meteors: crate::meteors::saved(world),
        light_strikes: crate::light_strikes::saved(world),
        sera_sights: crate::sera_sights::saved(world),
        gusts: crate::twisters::saved(world),
        splinters: crate::ice_splinters::saved(world).1,
        floops: crate::floops::saved(world),
        elf_sights: crate::elf_sights::saved(world),
        cages: crate::plant_cages::saved(world),
        healings: crate::plant_healings::saved(world),
        wards: crate::dark_wards::saved(world),
        helices: crate::dark_helices::saved(world),
        armours: crate::dwarf_armours::saved(world),
        berserks: crate::dwarf_berserks::saved(world),
        burrows: crate::dwarf_burrows::saved(world),
        greeds: crate::dwarf_greeds::saved(world),
        cry_signs: crate::war_cry_signs::saved(world),
        gun_sights: crate::dwarf_fires::saved(world),
        forces: crate::hell_forces::saved(world),
        deaths: crate::demon_deaths::saved(world),
        forms: crate::demon_forms::saved(world),
        glad_sight: crate::glad_sights::saved(world),
        cries: crate::war_cries::saved(world),
        knockouts: crate::knockouts::saved(world),
        doom_signs: crate::doom_signs::saved(world),
        teleports: crate::teleports::saved(world),
        stones: crate::stones::saved(world),
        reanimations: crate::reanimations::saved(world),
        burning_bones: crate::burning_bones::saved(world),
        goblin_impacts: crate::goblin_impacts::saved(world),
        runes: crate::banishing_runes::saved(world),
        battle_fogs: crate::battle_fogs::saved(world),
        healing_sights: crate::healings::saved(world),
        speed_sights: crate::speed_sights::saved(world),
        holding_sights: crate::holding_sights::saved(world),
        trap_balls: crate::trap_balls::saved(world),
        trap_landings: crate::trap_landings::saved(world),
        homing_fires: crate::homing_fires::saved(world),
        flying_skulls: crate::flying_skulls::saved(world),
        shields: crate::shields::saved(world),
        cast_sights: crate::cast_sights::saved(world),
        bubbles: crate::bubble_traps::saved(world).0,
        sonars: crate::bubble_traps::saved(world).1,
        bubble_prisons: crate::bubble_prisons::saved(world),
        prisons: crate::prisons::saved(world),
        stargates: crate::stargates::saved(world),
        vamp_sights: crate::vamp_sights::saved(world),
        bite_sights: crate::bite_sights::saved(world),
        vamp_casts: crate::vamp_casts::saved(world),
        soul_sparks: crate::soul_sparks::saved(world),
        soulcatchers: crate::soulcatchers::saved(world),
        marks: crate::marks::saved(world),
        fountains: crate::blood_fountains::saved(world),
        body_parts: crate::body_parts::saved(world),
        blows: crate::blow_sights::saved(world),
        summon_looks: crate::summon_looks::saved(world),
        summonings: crate::summonings::saved(world),
        lightnings: crate::lightning_strikes::saved(world),
        poison_rings: crate::poison_rings::saved(world),
        spark_lamps: crate::hit_sparks::saved(world),
        changeling_rings: crate::changeling_rings::saved(world),
        glad_rings: crate::glad_rings::saved(world),
        blood_stains: crate::blood_stains::saved(world),
    };
    let looks = crate::names::mapped(
        looks,
        &mut Saving {
            world,
            refs: &mut refs,
        },
    );
    let live = Live {
        refs,
        doings,
        things,
        bodies,
        animals,
        specials,
        looks,
    };
    // The picture last taken (`save_picture`), as the original's save keeps its last capture.
    let picture = world
        .get_resource::<crate::save_picture::Taken>()
        .and_then(|taken| taken.picture.clone());
    write(
        &path,
        (&header, picture.as_ref()),
        (&character, &hero),
        (&scripts, &kept, &live),
    )?;
    info!("saves: {} saved in {}", header.name, path.display());
    Ok(path)
}

/// The saves of this run's directory.
pub fn saves(world: &bevy::prelude::World) -> Vec<(String, Header)> {
    directory(world.get_resource::<SettingsFile>())
        .map(|dir| list(&dir))
        .unwrap_or_default()
}

/// A saved hero, its character and its game's state, and world to put back once the loaded
/// game's hero stands.
#[derive(Resource)]
pub struct Restore(pub Box<(Character, Hero)>, pub Box<World>, pub Box<Live>);

/// A loaded save's scripts and what its sectors kept of their creatures, which its game's load
/// takes ([`crate::game`]'s `begin`).
#[derive(Resource)]
pub struct Resume(pub Scripts, pub crate::npcs::Creatures);

/// Loads the save named `name` (#4019): the slot's whose save is so named ([`slot_named`]), else
/// the save of the file `name`.
pub fn load_named(world: &mut bevy::prelude::World, name: &str) -> Result<Header> {
    let dir = directory(world.get_resource::<SettingsFile>()).context("no directory for saves")?;
    let name = name.trim();
    let stem = slot_named(&dir, name).unwrap_or_else(|| name.to_owned());
    load(world, &stem)
}

/// Loads the save of the file `stem`: a game of its hero starts of its scripts and its sectors'
/// creatures, whose hero and world [`restore`] puts back; logs a warning when a newer layout
/// wrote the save (docs/decisions/saves.md, "A save of any version loaded").
pub fn load(world: &mut bevy::prelude::World, stem: &str) -> Result<Header> {
    let dir = directory(world.get_resource::<SettingsFile>()).context("no directory for saves")?;
    let Parts {
        header,
        character,
        hero,
        scripts,
        world: mut kept,
        live,
    } = read(&file(&dir, stem)?)?;
    if is_newer_layout(header.version) {
        warn!(
            "saves: {stem} was written by a newer layout ({} > {VERSION})",
            header.version
        );
    }
    let shows = world
        .get_resource::<crate::game::Shows>()
        .copied()
        .unwrap_or_default();
    let game = game_of((&header, &character), &hero, shows);
    // Its start shows no window, and the saved game's are left to the player.
    world.remove_resource::<crate::talk::CloseFirst>();
    world.insert_resource(crate::game::Request(game));
    let creatures = std::mem::take(&mut kept.creatures);
    // The hero of a game that the load leaves is not the save's: [`restore`] waits for the load's
    // own, which `hero::leave` would mark only a frame later, as the state changes.
    if let Some(mut ready) = world.get_resource_mut::<crate::hero::Ready>() {
        ready.0 = false;
    }
    world.insert_resource(Restore(
        Box::new((character, hero)),
        Box::new(kept),
        Box::new(live),
    ));
    world.insert_resource(Resume(scripts, creatures));
    world
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Loading);
    info!("saves: loading {}", header.name);
    Ok(header)
}

/// The game that a load of the save of `header`, `character` and `hero` starts: its character's
/// class and name, in the hero's sector, which [`restore`] puts it back in, at the save's zoom
/// where the run's `--zoom` (`shows`) names none (#3740).
fn game_of(
    (header, character): (&Header, &Character),
    hero: &Hero,
    shows: crate::game::Shows,
) -> NewGame {
    let cell = crate::paths::cell_of(hero.at.0, hero.at.1);
    let side = i32::try_from(opensacred_data::world::SIDE).unwrap_or(64);
    let sector = |c: i32| u32::try_from(c.div_euclid(side)).unwrap_or(0);
    let mut game = shows.fill(NewGame {
        class: Some(character.class),
        name: Some(character.name.clone()),
        difficulty: Some(header.difficulty),
        sector: Some((sector(cell.0), sector(cell.1))),
        tree: header.tree.clone(),
        ..NewGame::default()
    });
    game.zoom = game.zoom.or(Some(hero.zoom));
    game
}

/// Takes every drowning (effect 55) off a loaded hero's effects where its Daemon form (effect 50)
/// still holds for more than 1 s (`0x605C1C`).
fn clean_loaded_effects(effects: &mut Effects) {
    if effects
        .timed()
        .iter()
        .any(|timed| timed.effect.id == opensacred_rules::arts::FORMED && timed.left > 1.0)
    {
        effects.remove(opensacred_rules::arts::DROWNS);
    }
}

/// Puts a loaded save's hero back, once its hero stands in place and animates (`hero::Ready`),
/// its values made at its spawn: its values, items, arts, combos, statistics and the calendar,
/// after the resets of a game's start, and the hero where it stood; then its world
/// ([`restore_world`]).
fn restore(world: &mut bevy::prelude::World) {
    let mut heroes = world.query_filtered::<Entity, With<Body>>();
    let Some(entity) = heroes.iter(world).next() else {
        return;
    };
    let Some(Restore(saved, kept, live)) = world.remove_resource::<Restore>() else {
        return;
    };
    let (character, hero) = *saved;
    // Keep the raw hero effects for [`resume`] so NPC-sourced timed effects resolve once sectors
    // spawn their NPCs into [`Names`] (#3755); insert a preliminary cleaned copy now with any
    // unresolved entity sources stripped so [`put_character`]'s [`refit`] computes buffed max
    // health without storing placeholder entities.
    let hero_effects = hero.effects;
    let (mut preliminary, _) = loaded(world, &live.refs, hero_effects.clone());
    preliminary.forget_lost();
    clean_loaded_effects(&mut preliminary);
    if let Ok(mut entity) = world.get_entity_mut(entity) {
        entity.insert((preliminary, crate::attack::ShotChain(hero.chain)));
        if hero.marks == 0 {
            entity.remove::<crate::fight::KnockMarks>();
        } else {
            entity.insert(crate::fight::KnockMarks(hero.marks));
        }
        crate::blood_fountains::blood_again(&mut entity, hero.blood);
    }
    put_character(world, entity, &character, Some(hero.health));
    world.insert_resource(HeroHome(hero.home));
    world.insert_resource(hero.clock);
    // The scripts' timers count on from the clock put back, not the minutes across its change.
    if let Some(mut live) = world.get_non_send_mut::<crate::scripts::Live>() {
        live.clock_set();
    }
    let position = Vec3::new(hero.at.0, 0.0, hero.at.1);
    if let Err(e) = crate::command::teleport(world, position, Arrival::On(Some(hero.floor))) {
        warn!("saves: putting the hero back: {e}");
    }
    // Its next step tested as it was saved, not as after the command's put.
    if let Some(mut body) = world.get_mut::<crate::hero::Body>(entity) {
        body.set_just_placed(hero.just_placed);
    }
    // Facing as it faced (#3744).
    if let Some(mut transform) = world.get_mut::<Transform>(entity) {
        transform.rotation = crate::hero::facing(crate::npcs::heading(hero.heading));
    }
    // The steps of its queue that the save kept (#2890).
    hero.queue.clone().give_now(world, entity);
    // The walk under way, once it has landed (#3742).
    if let Some(walk) = hero.walk {
        world.insert_resource(WalkOn(walk));
    }
    // The windows that showed (#3741).
    if hero.windows.book
        && let Some(mut book) = world.get_resource_mut::<crate::quest_book::Book>()
    {
        book.show_again();
    }
    if hero.windows.inventory {
        world.insert_resource(crate::inventory::Shown(true));
    }
    info!("saves: the hero is back");
    restore_world(world, *kept, (hero.health, &live.refs));
    // What lives, once the loaded scene is whole ([`resume`]).
    world.insert_resource(Resuming {
        live: *live,
        hero_effects,
        frames: 0,
    });
}

/// Sends a loaded hero on to where it was going ([`Walk`]; docs/decisions/movement.md, "Way found
/// anew at a load"), once it has landed where the load put it back.
fn walk_on(
    mut commands: Commands,
    walk: Res<WalkOn>,
    heights: Option<Res<Heights>>,
    mut bodies: Query<&mut Body>,
) {
    let (Some(heights), Ok(mut body)) = (heights, bodies.single_mut()) else {
        return;
    };
    if body.landing() {
        return;
    }
    let (to, level) = walk.0.order(&heights);
    body.send_to(to, level);
    commands.remove_resource::<WalkOn>();
    info!("saves: the hero walks on to {to}");
}

/// Mounts a loaded hero on the own horse it rode at the save ([`RideOn`], #3743), once it has
/// landed where the load put it back, and once it rides gives it back its health as saved, which
/// the horse under it raises the most of.
fn ride_on(world: &mut bevy::prelude::World) {
    let Some(&RideOn { horse, health }) = world.get_resource::<RideOn>() else {
        return;
    };
    let mut heroes = world.query_filtered::<(
        Entity,
        &Body,
        Option<&crate::riding::Seat>,
        bevy::prelude::Has<crate::riding::Saddle>,
    ), With<Body>>();
    let Some((me, body, seat, saddled)) = heroes.iter(world).next() else {
        return;
    };
    if body.landing() {
        return;
    }
    match seat.copied() {
        None if world.get_entity(horse).is_ok() => crate::riding::seat_again(world, me, horse),
        Some(seat) if seat.ridden() == Some(horse) && saddled => {
            if let Some(mut now) = world.get_mut::<Health>(me) {
                now.current = health.min(now.most);
            }
            world.remove_resource::<RideOn>();
        }
        Some(crate::riding::Seat::Mounting { .. }) => {}
        _ => {
            world.remove_resource::<RideOn>();
        }
    }
}

/// A loaded save's living part to give back once the loaded scene is whole ([`resume`]), and the
/// frames waited for it.
#[derive(Resource)]
pub struct Resuming {
    live: Live,
    hero_effects: Effects,
    frames: u32,
}

/// Whether the game's time stands for a load (#3756), which [`resume`] lets run again.
#[derive(Resource, Default)]
struct Held(bool);

/// The frames that [`resume`] waits at most for the creatures of the saved doings to come in.
const RESUME_WAIT: u32 = 300;

/// Stands the game's time from a load's first frame in the game until [`resume`], without the
/// pause's menu (`pause::Still`), so that nothing thinks or moves before what lives is back: the
/// creatures of the hero's sectors would otherwise act from where the start made them. The pause
/// stands the time only from the frame after the next, its state changed at the next frame's
/// transition after that frame's time is taken, so the world's tick stands here from the first
/// frame on: a long first frame would otherwise tick, and give the hero a health ring whose look
/// the load's own ring then replaced (#3833).
fn hold(
    mut held: ResMut<Held>,
    mut world: ResMut<crate::frame::WorldTick>,
    play: Option<Res<bevy::prelude::State<crate::pause::Play>>>,
    mut next: ResMut<NextState<crate::pause::Play>>,
    mut still: ResMut<crate::pause::Still>,
) {
    world.stand();
    let running = play.is_some_and(|play| *play.get() == crate::pause::Play::Running);
    if held.0 || !running {
        return;
    }
    held.0 = true;
    still.0 = true;
    next.set(crate::pause::Play::Paused);
}

/// Gives a loaded save's creatures their doings back once the hero is back and the sectors about
/// it are in, and every creature of a doing has come in or [`RESUME_WAIT`] frames have passed
/// (#3756), then lets the game's time run that [`hold`] stood.
fn resume(world: &mut bevy::prelude::World) {
    let Some(mut resuming) = world.get_resource_mut::<Resuming>() else {
        return;
    };
    resuming.frames += 1;
    let frames = resuming.frames;
    let mut heroes = world.query_filtered::<&Transform, With<Body>>();
    let Some(hero) = heroes.iter(world).next().map(|at| at.translation) else {
        return;
    };
    let settled = world
        .get_resource::<crate::sectors::Streamer>()
        .is_none_or(|streamer| streamer.settled(hero));
    // The changelings' animals, once the hero's sectors are in, under the names that the doings
    // wait for (#3767).
    if settled || frames >= RESUME_WAIT {
        let animals = world
            .get_resource_mut::<Resuming>()
            .map(|mut resuming| std::mem::take(&mut resuming.live.animals))
            .unwrap_or_default();
        if !animals.is_empty() {
            crate::npcs::animals_again(world, animals);
        }
    }
    let empty = Names::default();
    let names = world.get_resource::<Names>().unwrap_or(&empty);
    let Some(resuming) = world.get_resource::<Resuming>() else {
        return;
    };
    let come = resuming
        .live
        .doings
        .owners()
        .all(|id| names.get(id).is_some());
    if !(settled && come) && frames < RESUME_WAIT {
        return;
    }
    let Some(Resuming {
        live, hero_effects, ..
    }) = world.remove_resource::<Resuming>()
    else {
        return;
    };
    // The bodies first, which the things' arrows may stick in.
    crate::npcs::lay_again(world, live.bodies);
    // Resolve the hero's effects' sources now that loaded sectors' NPCs are in [`Names`] (#3755),
    // and strip drowning 55 when Daemon form 50 holds > 1 s (`0x605C1C`) before `forms::wear_again`.
    let (mut effects, lost_hero) = loaded(world, &live.refs, hero_effects);
    effects.forget_lost();
    clean_loaded_effects(&mut effects);
    if lost_hero > 0 {
        info!("saves: {lost_hero} of the hero's effects' sources are not in the world");
    }
    bevy::log::debug!(
        "saves: the hero's effects' sources {:?}",
        effects
            .timed()
            .iter()
            .filter_map(|timed| timed.source)
            .collect::<Vec<_>>()
    );
    let hero_entity = world
        .query_filtered::<Entity, With<Body>>()
        .iter(world)
        .next();
    if let Some(hero_entity) = hero_entity
        && let Ok(mut entity) = world.get_entity_mut(hero_entity)
    {
        entity.insert(effects);
    }
    let (doings, lost_doings) = loaded(world, &live.refs, live.doings);
    let lost = lost_hero + lost_doings;
    let (given, missing) = crate::doings::give(world, doings);
    // The Vampiress's night's form, which her effects kept (#3768).
    crate::forms::wear_again(world);
    // The things in flight, once the creatures they refer to are back.
    let (things, lost_things) = loaded(world, &live.refs, live.things);
    let lost = lost + lost_things;
    crate::arrows::again(world, (things.arrows, things.stuck));
    crate::bolts::again(world, things.bolts);
    crate::blast::again(world, things.blasts);
    crate::guns::again(world, things.shells);
    crate::hurled::again(world, things.hurled);
    crate::spits::again(world, things.spits);
    crate::creature_arts::daggers_again(world, things.daggers);
    crate::creature_casts::objects_again(world, things.casts);
    crate::followers::summonings_again(world, things.summonings);
    crate::spells::skulls_again(world, things.skulls);
    crate::spells::objects_again(world, things.spells);
    crate::breath::again(world, things.breaths);
    crate::dragon_fires::again(world, things.dragon_fires);
    crate::souls::again(world, (things.souls, things.fading_souls));
    // The looks, last, once what they are drawn at is back (#3773).
    let (looks, lost_looks) = loaded(world, &live.refs, live.looks);
    let lost = lost + lost_looks;
    crate::puffs::again(world, looks.puffs);
    crate::grenade_impacts::again(world, looks.impacts);
    crate::hard_rays::again(world, looks.rays);
    crate::chain_bolts::again(world, looks.chain_bolts);
    crate::bolt_trails::again(world, looks.trails);
    crate::gun_fires::again(world, looks.flashes);
    crate::beams::again(world, looks.beams);
    crate::arrow_sights::again(world, looks.rings);
    crate::weapon_streaks::again(world, looks.streaks);
    crate::explosions::again(world, looks.blasts);
    crate::meteors::again(world, looks.meteors);
    crate::light_strikes::again(world, looks.light_strikes);
    crate::sera_sights::again(world, looks.sera_sights);
    crate::twisters::again(world, looks.gusts);
    crate::ice_splinters::again(world, looks.splinters);
    crate::floops::again(world, looks.floops);
    crate::elf_sights::again(world, looks.elf_sights);
    crate::plant_cages::again(world, looks.cages);
    crate::plant_healings::again(world, looks.healings);
    crate::dark_wards::again(world, looks.wards);
    crate::dark_helices::again(world, looks.helices);
    crate::dwarf_armours::again(world, looks.armours);
    crate::dwarf_berserks::again(world, looks.berserks);
    crate::dwarf_burrows::again(world, looks.burrows);
    crate::dwarf_greeds::again(world, looks.greeds);
    crate::war_cry_signs::again(world, looks.cry_signs);
    crate::dwarf_fires::again(world, looks.gun_sights);
    crate::hell_forces::again(world, looks.forces);
    crate::demon_deaths::again(world, looks.deaths);
    crate::demon_forms::again(world, looks.forms);
    crate::glad_sights::again(world, looks.glad_sight);
    crate::war_cries::again(world, looks.cries);
    crate::knockouts::again(world, looks.knockouts);
    crate::doom_signs::again(world, looks.doom_signs);
    crate::teleports::again(world, looks.teleports);
    crate::stones::again(world, looks.stones);
    crate::reanimations::again(world, looks.reanimations);
    crate::burning_bones::again(world, looks.burning_bones);
    crate::goblin_impacts::again(world, looks.goblin_impacts);
    crate::banishing_runes::again(world, looks.runes);
    crate::battle_fogs::again(world, looks.battle_fogs);
    crate::healings::again(world, looks.healing_sights);
    crate::speed_sights::again(world, looks.speed_sights);
    crate::holding_sights::again(world, looks.holding_sights);
    crate::trap_balls::again(world, looks.trap_balls);
    crate::trap_landings::again(world, looks.trap_landings);
    crate::homing_fires::again(world, looks.homing_fires);
    crate::flying_skulls::again(world, looks.flying_skulls);
    crate::shields::again(world, looks.shields);
    crate::cast_sights::again(world, looks.cast_sights);
    crate::bubble_traps::again(world, looks.bubbles, looks.sonars);
    crate::bubble_prisons::again(world, looks.bubble_prisons);
    crate::prisons::again(world, looks.prisons);
    crate::stargates::again(world, looks.stargates);
    crate::vamp_sights::again(world, looks.vamp_sights);
    crate::bite_sights::again(world, looks.bite_sights);
    crate::vamp_casts::again(world, looks.vamp_casts);
    crate::soul_sparks::again(world, looks.soul_sparks);
    crate::soulcatchers::again(world, looks.soulcatchers);
    crate::marks::again(world, looks.marks);
    crate::blood_fountains::again(world, looks.fountains);
    crate::body_parts::again(world, looks.body_parts);
    crate::blow_sights::again(world, looks.blows);
    crate::summon_looks::again(world, looks.summon_looks);
    crate::summonings::again(world, looks.summonings);
    crate::lightning_strikes::again(world, looks.lightnings);
    crate::poison_rings::again(world, looks.poison_rings);
    crate::hit_sparks::again(world, looks.spark_lamps);
    crate::changeling_rings::again(world, looks.changeling_rings);
    crate::glad_rings::again(world, looks.glad_rings);
    crate::blood_stains::again(world, looks.blood_stains);
    // The scripts' special objects, once the creatures they hunt are back (#3768).
    let (specials, lost_specials) = loaded(world, &live.refs, live.specials);
    let lost = lost + lost_specials;
    crate::shaddar_slaves::again(world, specials.slaves);
    crate::demon_illusions::again(world, specials.illusions);
    crate::zhadums::again(world, specials.zhadums);
    info!(
        "saves: what lives is back after {frames} frames: {given} doings, {missing} creatures \
         missing, {lost} references lost"
    );
    if world.get_resource::<Held>().is_some_and(|held| held.0) {
        world.insert_resource(Held(false));
        world
            .resource_mut::<NextState<crate::pause::Play>>()
            .set(crate::pause::Play::Running);
    }
    // The fixed systems that the sectors made anew run on at the first frame played (#3805).
    if let Some(mut preroll) = world.get_resource_mut::<crate::fx::Preroll>() {
        preroll.0 = true;
    }
}

/// Puts `character` on the hero `entity` (#1095, #2552, #4192): its values at its level, its
/// experience and points, combat arts and their slots, combos, pack and weapon sets, its
/// statistics' counters and wins, the survival counter and the quest bits, which the scripts
/// take, its values made anew with them, and its health,
/// a save's as saved (`health`), else full once its items' values are in it, as the original's
/// loader gives a hero of its file (`0x6058A0`, [`Filling`]); not where it stands, its home, its
/// effects or the clock, which a save puts back and an import does not, nor at an import its
/// kills by type and its levels' records, which a save's load puts back.
fn put_character(
    world: &mut bevy::prelude::World,
    entity: Entity,
    hero: &Character,
    health: Option<u32>,
) {
    // Hydrate every static `Creature.pak` field from the freshly spawned hero's active-table
    // `Base` (docs/13-mods.md, §4) while keeping the saved hero's mutable progression (`skills`,
    // `extras`, `levels`, and `night` on a full-save load). On import (`health.is_none()`), a
    // night-form Vampiress reverts to day form (`0x6058A0` at `0x605B04`; docs/re/underworld.md,
    // "What the hero's file carries").
    let keep_night = health.is_some();
    let mut base_in = match world.get::<crate::fight::Base>(entity) {
        Some(active) => active.0.with_saved_progress(&hero.base, keep_night),
        None => {
            let mut base = hero.base;
            if !keep_night {
                base.night = false;
            }
            base
        }
    };
    if let Some(forms) = world.get_resource::<crate::forms::Forms>() {
        if keep_night && base_in.night {
            base_in.attributes = forms.night_attributes();
        } else if !keep_night {
            forms.normalize_day(&mut base_in);
        }
    }
    if let Ok(mut entity) = world.get_entity_mut(entity) {
        if let Some(mut base) = entity.get_mut::<crate::fight::Base>() {
            base.0 = base_in;
        }
        // Its health at its level, so that no level-up fills it (`fight::level_up`).
        if let Some(mut now) = entity.get_mut::<Health>() {
            now.current = health.unwrap_or(u32::MAX);
            now.level = hero.experience.level;
        }
    }
    // The taskbar's "+" as the hero's points left it (`0x585260`, #1992).
    world.insert_resource(crate::points::Plus::loaded(&hero.experience));
    // Its skill slots counted from its base, which no save keeps apart from it.
    world.insert_resource(crate::fight::Experience(hero.experience.holding(&base_in)));
    // Put back, not gained: no line of it over the hero.
    world.insert_resource(crate::rewards::Unearned(true));
    if let Some(mut arts) = world.get_resource_mut::<arts::HeroArts>() {
        arts.arts = hero.arts.clone();
    }
    // The day's bank of the art slots, as the hero's form loads (`0x6058A0` at `0x60618E`).
    let mut slots = hero.slots.clone();
    slots.turn(false);
    world.insert_resource(slots);
    world.insert_resource(making::Selected(hero.selected));
    world.insert_resource(hero.combos.clone());
    if let Some(mut pack) = world.get_resource_mut::<Pack>() {
        let mut kept = hero.pack.clone();
        if health.is_none() {
            // An imported hero carries no item on the cursor (`crate::exports::export`).
            kept.clear_held();
        }
        pack.restore(kept);
    }
    // The sets as saved: a musket beside a shield, which a save made before the muskets were held
    // in both hands holds, stays until the player changes the set (the maintainer's choice, #5801;
    // docs/decisions/items.md, "Muskets held in both hands").
    world.insert_resource(hero.sets.clone());
    world.insert_resource(hero.tally);
    // An import's game keeps no kills by type and no levels' records: the original's new game
    // clears its statistics record, and its hero's file carries neither (docs/re/underworld.md,
    // "What the hero's file carries").
    let (kills, history) = match health {
        Some(_) => (hero.kills.clone(), hero.history.clone()),
        None => (Kills::default(), History::default()),
    };
    world.insert_resource(kills);
    world.insert_resource(history);
    world.insert_resource(hero.wins);
    world.insert_resource(crate::rewards::RunesGiven(hero.runes_given));
    world.insert_resource(crate::rewards::QuestCounts(hero.quests));
    world.insert_resource(drops::Survival::of(hero.survival));
    if let Some(mut live) = world.get_non_send_mut::<crate::scripts::Live>() {
        live.put_quest_bits(hero.quest_bits);
    }
    world.insert_resource(crate::portals::Unlocked(hero.portals));
    if let Err(e) = world.run_system_cached(refit) {
        warn!("saves: making the hero's values anew: {e}");
    }
    if health.is_none() {
        world.insert_resource(Filling::new());
    }
}

/// How many frames a hero carried into a game is held at its most health after its character is
/// put on it, while its items' values come into its most (`equipment`, `sets`,
/// `fight::keep_health`).
const FILLING: u8 = 8;

/// A hero carried into a game held at its most health for a few more frames ([`FILLING`]).
#[derive(Resource)]
pub(crate) struct Filling(pub(crate) u8);

impl Filling {
    /// A hold of [`FILLING`] frames.
    pub(crate) fn new() -> Self {
        Self(FILLING)
    }
}

/// Holds the carried hero's health at its most while its items' values come into it.
fn fill(
    mut commands: Commands,
    mut filling: ResMut<Filling>,
    mut heroes: Query<&mut Health, With<Body>>,
) {
    for mut health in &mut heroes {
        health.current = health.most;
    }
    filling.0 = filling.0.saturating_sub(1);
    if filling.0 == 0 {
        commands.remove_resource::<Filling>();
    }
}

/// The slot of the heroes' folder whose hero's character the game's hero takes once it stands
/// ([`import`], `--chosen`, the choice of a saved hero; #2552, #4193).
#[derive(Resource)]
pub struct Chosen(pub u8);

/// Puts the chosen hero's character on the game's hero once it stands (`IMPORT_DO`'s hero's file
/// over the hero of its class, `0x70DC20`; docs/re/underworld.md), where the game's start placed
/// it, its clock the game's own; read from its slot's file once the folder is checked
/// (`exports::Checked`), so that the installation's heroes are in it; refused where it does not
/// read or is not of the game's hero's class.
fn import(world: &mut bevy::prelude::World) {
    let mut heroes = world.query_filtered::<Entity, With<Body>>();
    let Some(entity) = heroes.iter(world).next() else {
        return;
    };
    let Some(Chosen(slot)) = world.remove_resource::<Chosen>() else {
        return;
    };
    let read = crate::exports::directory(world)
        .context("no directory for the heroes")
        .and_then(|dir| crate::exports::read(&crate::exports::file(&dir, slot)));
    let hero = match read {
        Ok(hero) => hero,
        Err(e) => {
            warn!("saves: no hero of the slot {slot}: {e:#}");
            return;
        }
    };
    let kind = world
        .get_resource::<crate::hero::Hero>()
        .map(|hero| hero.creature);
    if kind != Some(hero.class.creature()) {
        warn!(
            "saves: the hero of the slot {slot}, a {}, is not of the game's hero's class",
            hero.class.name()
        );
        return;
    }
    put_character(world, entity, &hero, None);
    info!(
        "saves: {} of the slot {slot} stands, of level {}",
        hero.name,
        hero.level()
    );
}

/// `value` with the references that a save keeps by their names in `refs` mapped to the entities
/// of `world` that bear those names, and the count of those that none bears (`names::Loading`).
pub(crate) fn loaded<T: MapEntities>(
    world: &bevy::prelude::World,
    refs: &Refs,
    value: T,
) -> (T, usize) {
    let empty = Names::default();
    let names = world.get_resource::<Names>().unwrap_or(&empty);
    let mut loading = Loading {
        refs,
        names,
        lost: 0,
    };
    let value = crate::names::mapped(value, &mut loading);
    (value, loading.lost)
}

/// Puts a loaded save's world back after the resets of a game's start, its sectors' creatures put
/// back as they come in (`npcs::Npcs::remember`): the town stash, the merchants' stock, the land
/// explored, the map's pin and the weather, its timers on this run's real time; the drops, laid
/// once the tables are read (`drops::Again`); the hero's followers beside it; its own horse
/// where it stood, with its bridle (`npcs::mount_again`, `riding::bridle_again`); and the scripts'
/// traps, put back onto those of their points (`pill_fields::Again`, `laser_fences::Again`); and
/// their gold arrows, in place of those that the load's start made (`beacons::again`).
fn restore_world(world: &mut bevy::prelude::World, kept: World, (health, refs): (u32, &Refs)) {
    let World {
        creatures: _,
        followers,
        horse,
        bridle,
        ridden,
        drops: laid,
        stash,
        wares,
        land,
        sectors,
        pin,
        weather,
        stalls,
        buildings,
        fields,
        fences,
        arrows,
    } = kept;
    // The followers' and the horse's effects' sources, the creatures that bear their names now.
    let (mut followers, lost) = loaded(world, refs, followers);
    let (mut horse, lost_too) = loaded(world, refs, horse);
    followers
        .iter_mut()
        .chain(horse.iter_mut())
        .for_each(crate::npcs::Following::forget_lost);
    if lost + lost_too > 0 {
        info!(
            "saves: {} of the followers' effects' sources are not in the world",
            lost + lost_too
        );
    }
    world.insert_resource(stash);
    world.insert_resource(Wares(wares));
    world.insert_resource(Land(land));
    world.insert_resource(MapSectors(sectors));
    if let Some(mut map) = world.get_resource_mut::<Map>() {
        map.pin_again(pin);
    }
    // docs/decisions/saves.md, "Weather and flier timers kept and rebased through a save".
    let now = world
        .get_resource::<Time<Real>>()
        .map_or(0.0, |time| time.elapsed_secs_f64() * 1_000.0);
    if let (Some(mut state), Some(mut weather)) =
        (weather, world.get_resource_mut::<crate::weather::Weather>())
    {
        state.rebase(now);
        weather.state = state;
    }
    world.insert_resource(drops::Again(laid));
    crate::npcs::follow_again(world, followers);
    if let Some(horse) = horse {
        let made = crate::npcs::mount_again(world, horse);
        crate::riding::bridle_again(world, bridle);
        // A hero that rode it mounts it again once it has landed, its health as saved.
        if let (Some(horse), true) = (made, ridden) {
            world.insert_resource(RideOn { horse, health });
        }
    }
    crate::stables::stalls_again(world, stalls);
    if let Some(mut states) = world.get_resource_mut::<crate::buildings::Buildings>() {
        states.again(buildings);
    }
    world.insert_resource(crate::pill_fields::Again(fields));
    world.insert_resource(crate::laser_fences::Again(fences));
    crate::beacons::again(world, arrows);
    info!("saves: the world is back");
}

/// The loaded hero's values made anew at its level with its effects, as a point spent makes them
/// (`statistics::refit`): its attack, defence, damage, resistances, regeneration, most health
/// and its arts' skills.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn refit(
    experience: Res<crate::fight::Experience>,
    rules: Res<crate::fight::Rules>,
    mut heroes: Query<
        (
            &crate::fight::Base,
            Option<&crate::fight::Holding>,
            Option<&Effects>,
            &mut crate::fight::Combat,
            &mut crate::fight::Regenerates,
            &mut Health,
            Option<&crate::riding::Saddle>,
        ),
        With<Body>,
    >,
    (mut arts, mut hero): (
        Option<ResMut<arts::HeroArts>>,
        Option<ResMut<crate::hero::Hero>>,
    ),
) {
    for (base, holding, effects, mut combat, mut regenerates, mut health, saddle) in &mut heroes {
        crate::statistics::refit(
            experience.level,
            &rules,
            (base, holding, effects, saddle),
            (&mut combat, &mut regenerates, &mut health),
            (arts.as_deref_mut(), hero.as_deref_mut()),
        );
    }
}

/// The quick save's name and its file, the slot 0 (`cEngine_receiveEvent`, `0x618E3A`;
/// docs/decisions/interface.md, "Quick save named alike by both keys"), which F8 loads.
pub const QUICK_SAVE: &str = "QUICKSAVE";
const QUICK_FILE: &str = "GAME00";

/// The file of the first slot from 1 that no save holds (`0x619B80`: `GAME01` and on, the slot
/// 511 where every one to 509 is taken), which an autosave takes.
pub(crate) fn free_slot(dir: &Path) -> String {
    (1..0x1FE_u16)
        .map(|slot| format!("GAME{slot:02}"))
        .find(|stem| !present(&dir.join(format!("{stem}.{EXTENSION}"))))
        .unwrap_or_else(|| "GAME511".to_owned())
}

/// The numbers of the scripts' `AutoSave`s run (`scripts`; 121, `0x4AC740`; #1989), which
/// [`autosave`] saves the game by.
#[derive(Resource, Default)]
pub struct AutoSaves(pub Vec<u32>);

/// Saves the game where the scripts ran an `AutoSave` and the autosave is on (`[gameplay]
/// autosave`, the original's `AUTOSAVE`, `0x81B6F0`; docs/decisions/interface.md, "Autosave off
/// from the first test"): into the first free slot, named by the text of its number
/// (`cEngine::save`, `0x619BF0`), whatever windows show, as the record asks the engine without the
/// autosave's test of the interface (`0x618FA0`).
fn autosave(world: &mut bevy::prelude::World) {
    let numbers = std::mem::take(&mut world.resource_mut::<AutoSaves>().0);
    let Some(&number) = numbers.last() else {
        return;
    };
    let on = world
        .get_resource::<crate::settings::Settings>()
        .is_some_and(|settings| settings.gameplay.autosave);
    if !on {
        info!("saves: the scripts' autosave {number} left, the autosave being off");
        return;
    }
    // Its picture first, as the record's `(0xF, 3)` comes before its save (`0x4AC740`).
    picture_first(world, Waits::Auto(number));
}

/// The autosave of `number`, its picture taken.
fn autosave_now(world: &mut bevy::prelude::World, number: u32) {
    let name = world
        .get_resource::<crate::lines::Texts>()
        .and_then(|texts| texts.named(&number.to_string()))
        .map_or_else(|| number.to_string(), str::to_owned);
    let Some(dir) = directory(world.get_resource::<SettingsFile>()) else {
        warn!("saves: no directory for the autosave {number}");
        return;
    };
    if let Err(e) = save_in(world, &free_slot(&dir), &name) {
        warn!("saves: the autosave {number}: {e:#}");
    }
}

/// The windows whose showing refuses a save (`0x75ADB0`): the merchant's, the smith's, the combat
/// master's and the town stash's (the players' trade, its fifth, the game has not), and a
/// dialogue's, one of the tooltips' windows of the manager's list `+0x124`, any of which shown
/// refuses it too (#2878; seen: the quick save writes no file while a talk's window shows).
pub type Refusing<'w> = (
    Option<Res<'w, crate::merchant::Merchant>>,
    Option<Res<'w, crate::blacksmith::Blacksmith>>,
    Option<Res<'w, crate::master::Master>>,
    Option<Res<'w, crate::town_stash::Opened>>,
    Option<Res<'w, crate::talk::Shown>>,
);

/// Whether the interface allows a save: none of the `refusing` windows shows (`0x75ADB0`).
pub fn allowed((merchant, smith, master, stash, dialogue): &Refusing) -> bool {
    merchant.is_none()
        && smith.is_none()
        && master.is_none()
        && stash.as_ref().is_none_or(|stash| stash.0.is_none())
        && dialogue.is_none()
}

/// A quick save or its load.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Quick {
    Save,
    Load,
}

/// The quick save or load that its key asked for this frame, which [`quick`] carries out, as the
/// original's key sets the engine's request that its loop carries out (`+0x54` bit `0x40`).
#[derive(Resource, Default)]
struct Asked(Option<Quick>);

/// F9 and Control+Z ask for the quick save where the interface allows one, F8 and Control+X for
/// its load (`cEngine_receiveEvent`, `0x618090`; docs/re/saves.md, "When it saves";
/// docs/decisions/saves.md, "Quick save and load held back by pause and modal windows").
fn quick_keys(mut keys: crate::controls::KeysMut, refusing: Refusing, mut asked: ResMut<Asked>) {
    if keys.take(crate::controls::Action::QuickSave) {
        if allowed(&refusing) {
            asked.0 = Some(Quick::Save);
        } else {
            info!("saves: no quick save while a trader's, a stash's or a dialogue's window shows");
        }
    } else if keys.take(crate::controls::Action::QuickLoad) {
        asked.0 = Some(Quick::Load);
    }
}

/// Carries out the quick save or load asked for, as the console's `save` and `load` do, the save
/// once its picture is taken, as F9 takes it right before (`0x618E3A`).
fn quick(world: &mut bevy::prelude::World) {
    let Some(asked) = world.resource_mut::<Asked>().0.take() else {
        return;
    };
    match asked {
        Quick::Save => picture_first(world, Waits::Quick),
        Quick::Load => {
            if let Err(e) = load(world, QUICK_FILE) {
                warn!("saves: the quick load: {e:#}");
            }
        }
    }
}

/// A save that waits for its picture (#1991): the quick save, an autosave of its number, or the
/// console's save into its slot's file `stem` as `name` (#4019).
#[derive(Clone, Debug, PartialEq, Eq)]
enum Waits {
    Quick,
    Auto(u32),
    Named { stem: String, name: String },
}

/// One save queued behind a screenshot capture ([`Waiting`]).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Pending {
    save: Waits,
    target: u32,
    frames: u32,
}

/// Saves waiting for their pictures, in the order they were requested ([`picture_first`],
/// [`wait_for_picture`]).
#[derive(Resource, Default)]
pub(crate) struct Waiting(VecDeque<Pending>);

impl Waiting {
    /// Whether any save waits for its picture, which the console stands aside for (#4019).
    pub(crate) fn waits(&self) -> bool {
        !self.0.is_empty()
    }
}

/// The frames a save waits for its picture at most, after which it saves with the last taken.
const PICTURE_WAIT: u32 = 30;

/// Takes a fresh picture and queues `save` behind it ([`waited`]).
fn picture_first(world: &mut bevy::prelude::World, save: Waits) {
    let target = crate::save_picture::take_in(world);
    world.init_resource::<Waiting>();
    world.resource_mut::<Waiting>().0.push_back(Pending {
        save,
        target,
        frames: 0,
    });
}

/// Queues a saves-window save behind an already in-flight capture (from Esc or S) without spawning
/// a second screenshot over the open saves window ([`waited`]).
pub(crate) fn wait_for_picture(world: &mut bevy::prelude::World, stem: String, name: String) {
    let target = world
        .get_resource::<crate::save_picture::Taken>()
        .map_or(0, |taken| taken.requested);
    world.init_resource::<Waiting>();
    world.resource_mut::<Waiting>().0.push_back(Pending {
        save: Waits::Named { stem, name },
        target,
        frames: 0,
    });
}

/// Saves each queued save whose picture has arrived or waited long enough, in order.
fn waited(world: &mut bevy::prelude::World) {
    let taken = world
        .get_resource::<crate::save_picture::Taken>()
        .map_or(0, |taken| taken.count);
    let mut ready = Vec::new();
    {
        let mut waiting = world.resource_mut::<Waiting>();
        while let Some(front) = waiting.0.front() {
            if taken >= front.target || front.frames >= PICTURE_WAIT {
                if let Some(pending) = waiting.0.pop_front() {
                    ready.push(pending.save);
                }
            } else {
                break;
            }
        }
        for pending in &mut waiting.0 {
            pending.frames += 1;
        }
    }
    for save in ready {
        match save {
            Waits::Quick => {
                if let Err(e) = save_in(world, QUICK_FILE, QUICK_SAVE) {
                    warn!("saves: the quick save: {e:#}");
                }
            }
            Waits::Auto(number) => autosave_now(world, number),
            Waits::Named { stem, name } => {
                if let Err(e) = save_in(world, &stem, &name) {
                    warn!("saves: {name}: {e:#}");
                }
            }
        }
    }
}

/// Drops pending saves, queued script autosaves, and unconsumed quick save/load requests as the
/// game is left (a load, the main menu), matching the original clearing `+0x54` bits `0x3C0` on
/// load (`0x61B6F0`; docs/re/saves.md, "What a load puts back").
fn leave(
    mut waiting: ResMut<Waiting>,
    mut auto_saves: ResMut<AutoSaves>,
    mut asked: ResMut<Asked>,
) {
    for pending in waiting.0.drain(..) {
        warn!(
            "saves: {:?} left unsaved, its game left before its picture came",
            pending.save
        );
    }
    auto_saves.0.clear();
    asked.0 = None;
}

/// Forgets a load that did not get as far as its game (the menu again before its hero stood),
/// along with any queued script autosaves or quick save/load requests, so that no later game
/// takes them.
fn forget(mut commands: Commands, mut auto_saves: ResMut<AutoSaves>, mut asked: ResMut<Asked>) {
    commands.remove_resource::<Restore>();
    commands.remove_resource::<Resuming>();
    commands.insert_resource(Held(false));
    commands.remove_resource::<WalkOn>();
    commands.remove_resource::<RideOn>();
    commands.remove_resource::<Resume>();
    commands.remove_resource::<drops::Again>();
    commands.remove_resource::<Filling>();
    auto_saves.0.clear();
    asked.0 = None;
}

/// The saves: a loaded game's hero and world put back, a chosen hero's import, the quick save
/// and load and the scripts' autosave.
pub struct SavesPlugin;

impl Plugin for SavesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Asked>()
            .init_resource::<Held>()
            .init_resource::<AutoSaves>()
            .init_resource::<Waiting>()
            .add_systems(OnEnter(AppState::Menu), forget)
            .add_systems(OnExit(AppState::InGame), leave)
            .add_systems(
                Update,
                restore
                    .after(Step::HeroSpawn)
                    .run_if(in_state(AppState::InGame))
                    .run_if(resource_exists::<Restore>)
                    .run_if(|ready: Option<Res<crate::hero::Ready>>| ready.is_some_and(|r| r.0)),
            )
            .add_systems(
                Update,
                hold.after(Step::Tick)
                    .before(Step::HeroSpawn)
                    .run_if(in_state(AppState::InGame))
                    .run_if(
                        |restore: Option<Res<Restore>>, resuming: Option<Res<Resuming>>| {
                            restore.is_some() || resuming.is_some()
                        },
                    ),
            )
            .add_systems(
                Update,
                resume
                    .after(restore)
                    .run_if(in_state(AppState::InGame))
                    .run_if(resource_exists::<Resuming>),
            )
            .add_systems(
                Update,
                walk_on
                    .after(restore)
                    .run_if(in_state(AppState::InGame))
                    .run_if(resource_exists::<WalkOn>),
            )
            .add_systems(
                Update,
                ride_on
                    .after(restore)
                    .run_if(in_state(AppState::InGame))
                    .run_if(resource_exists::<RideOn>),
            )
            .add_systems(
                PostUpdate,
                fill.run_if(in_state(AppState::InGame))
                    .run_if(resource_exists::<Filling>),
            )
            .add_systems(
                Update,
                import
                    .after(Step::HeroSpawn)
                    .run_if(in_state(AppState::InGame))
                    .run_if(resource_exists::<Chosen>)
                    .run_if(resource_exists::<crate::exports::Checked>)
                    .run_if(|ready: Option<Res<crate::hero::Ready>>| ready.is_some_and(|r| r.0)),
            )
            // Not while a load puts its game back, whose hero a save would not hold yet.
            .add_systems(
                Update,
                quick_keys
                    .before(quick)
                    .in_set(crate::frame::Menus)
                    .run_if(in_state(crate::pause::Play::Running))
                    .run_if(not(resource_exists::<Restore>))
                    .run_if(not(resource_exists::<Resuming>)),
            )
            .add_systems(
                Update,
                (quick, autosave, waited)
                    .chain()
                    .run_if(in_state(AppState::InGame))
                    .run_if(not(resource_exists::<Restore>))
                    .run_if(not(resource_exists::<Resuming>)),
            );
    }
}

#[cfg(test)]
mod layouts;

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn the_quick_keys_ask_for_a_save_but_under_a_stash_and_for_its_load() {
        use bevy::input::ButtonState;
        use bevy::input::keyboard::{Key, KeyCode, KeyboardInput};
        let mut app = App::new();
        app.add_plugins((bevy::MinimalPlugins, bevy::input::InputPlugin))
            .init_resource::<Asked>()
            .add_systems(Update, quick_keys);
        app.update();
        let press = |app: &mut App, keys: &[KeyCode]| {
            for state in [ButtonState::Pressed, ButtonState::Released] {
                for &key in keys {
                    app.world_mut().write_message(KeyboardInput {
                        key_code: key,
                        logical_key: Key::F9,
                        state,
                        text: None,
                        repeat: false,
                        window: Entity::PLACEHOLDER,
                    });
                }
                app.update();
            }
            app.world_mut().resource_mut::<Asked>().0.take()
        };
        assert_eq!(press(&mut app, &[KeyCode::F9]), Some(Quick::Save));
        assert_eq!(
            press(&mut app, &[KeyCode::ControlLeft, KeyCode::KeyZ]),
            Some(Quick::Save)
        );
        assert_eq!(press(&mut app, &[KeyCode::F8]), Some(Quick::Load));
        assert_eq!(
            press(&mut app, &[KeyCode::ControlRight, KeyCode::KeyX]),
            Some(Quick::Load)
        );
        // The town stash's window refuses the save, not the load.
        app.insert_resource(crate::town_stash::Opened(Some(Entity::PLACEHOLDER)));
        assert_eq!(press(&mut app, &[KeyCode::F9]), None);
        assert_eq!(press(&mut app, &[KeyCode::F8]), Some(Quick::Load));
        app.insert_resource(crate::town_stash::Opened(None));
        assert_eq!(press(&mut app, &[KeyCode::F9]), Some(Quick::Save));
        // A dialogue's window refuses it too (#2878), and its close allows it again.
        app.insert_resource(crate::talk::Shown::of(Entity::PLACEHOLDER));
        assert_eq!(press(&mut app, &[KeyCode::F9]), None);
        assert_eq!(press(&mut app, &[KeyCode::F8]), Some(Quick::Load));
        app.world_mut().remove_resource::<crate::talk::Shown>();
        assert_eq!(press(&mut app, &[KeyCode::F9]), Some(Quick::Save));
    }

    #[test]
    fn quick_keys_are_held_back_while_paused_or_under_modal_windows_while_waited_still_runs() {
        use crate::frame::HoldsControl;
        use bevy::input::ButtonState;
        use bevy::input::keyboard::{Key, KeyCode, KeyboardInput};
        use bevy::state::app::AppExtStates;

        #[derive(Resource)]
        struct ModalOpen(bool);

        let mut app = App::new();
        app.add_plugins((
            bevy::MinimalPlugins,
            bevy::input::InputPlugin,
            bevy::state::app::StatesPlugin,
        ))
        .init_state::<AppState>()
        .add_sub_state::<crate::pause::Play>()
        .insert_resource(ModalOpen(false));
        crate::frame::held_back(&mut app);
        app.hold_control(|modal: Res<ModalOpen>| !modal.0)
            .add_plugins(SavesPlugin);
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::InGame);
        app.update();
        app.update();

        let press = |app: &mut App, keys: &[KeyCode]| {
            for state in [ButtonState::Pressed, ButtonState::Released] {
                for &key in keys {
                    app.world_mut().write_message(KeyboardInput {
                        key_code: key,
                        logical_key: Key::F9,
                        state,
                        text: None,
                        repeat: false,
                        window: Entity::PLACEHOLDER,
                    });
                }
                app.update();
            }
        };

        // Paused (Esc menu, Options, P pause dialog): F9, Ctrl+Z, F8, Ctrl+X do not fire.
        app.world_mut()
            .resource_mut::<NextState<crate::pause::Play>>()
            .set(crate::pause::Play::Paused);
        app.update();
        press(&mut app, &[KeyCode::F9]);
        press(&mut app, &[KeyCode::ControlLeft, KeyCode::KeyZ]);
        assert!(!app.world().resource::<Waiting>().waits());
        press(&mut app, &[KeyCode::F8]);
        press(&mut app, &[KeyCode::ControlLeft, KeyCode::KeyX]);
        assert!(app.world().resource::<Asked>().0.is_none());

        // Running, but modal holds control (Export screen, horse purchase, world map, cinema):
        // quick keys stay blocked while console/script waited saves still advance.
        app.world_mut()
            .resource_mut::<NextState<crate::pause::Play>>()
            .set(crate::pause::Play::Running);
        app.world_mut().resource_mut::<ModalOpen>().0 = true;
        app.update();
        press(&mut app, &[KeyCode::F9]);
        press(&mut app, &[KeyCode::ControlLeft, KeyCode::KeyZ]);
        assert!(!app.world().resource::<Waiting>().waits());
        press(&mut app, &[KeyCode::F8]);
        press(&mut app, &[KeyCode::ControlLeft, KeyCode::KeyX]);
        assert!(app.world().resource::<Asked>().0.is_none());

        // Pending waited save still drains while modal holds control.
        app.insert_resource(crate::save_picture::Taken::for_test(2, None));
        app.world_mut()
            .resource_mut::<Waiting>()
            .0
            .push_back(Pending {
                save: Waits::Auto(30000),
                target: 2,
                frames: 0,
            });
        app.update();
        assert!(!app.world().resource::<Waiting>().waits());

        // Running with no modal: F9 starts a waiting quick save.
        app.world_mut().resource_mut::<ModalOpen>().0 = false;
        app.update();
        press(&mut app, &[KeyCode::F9]);
        assert!(app.world().resource::<Waiting>().waits());
    }

    /// Builds a minimal saveable `World` backed by a temporary `SettingsFile` directory, returning
    /// its `saves/` directory.
    pub(crate) fn saveable_world(dir: &Path) -> (bevy::prelude::World, PathBuf) {
        let (settings_file, _) =
            crate::settings::SettingsFile::read(Some(dir.join("settings.toml")));
        let saves_dir = directory(Some(&settings_file)).unwrap();
        let mut world = bevy::prelude::World::new();
        world.insert_resource(settings_file);
        world.insert_resource(crate::save_picture::Taken::default());
        world.insert_resource(Waiting::default());
        world.insert_resource(crate::fight::Experience::default());
        world.insert_resource(Clock::default());
        world.insert_resource(arts::HeroArts::default());
        world.insert_resource(Pack::default());
        world.insert_resource(crate::seed::Game(0));
        world.insert_resource(crate::npcs::Npcs::bare(&[]));
        world.insert_non_send(crate::scripts::Live::for_test_quests(
            opensacred_rules::quests::Quests::default(),
        ));
        world.spawn((
            Body::standing(),
            Transform::default(),
            crate::fight::Base(opensacred_rules::fight::Base::default()),
            Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ));
        (world, saves_dir)
    }

    /// Runs `waited` once on `world`, for tests outside `saves`.
    pub(crate) fn flush_waited(world: &mut bevy::prelude::World) {
        waited(world);
    }

    #[test]
    fn leave_and_forget_each_clear_queued_autosaves_and_asked() {
        use bevy::ecs::system::RunSystemOnce;

        // Test `leave` independently of `forget`.
        let mut leave_world = bevy::prelude::World::new();
        leave_world.insert_resource(Waiting::default());
        leave_world.insert_resource(AutoSaves(vec![30001]));
        leave_world.insert_resource(Asked(Some(Quick::Save)));
        leave_world.run_system_once(leave).unwrap();
        assert!(leave_world.resource::<AutoSaves>().0.is_empty());
        assert!(leave_world.resource::<Asked>().0.is_none());

        // Test `forget` independently of `leave`.
        let mut forget_world = bevy::prelude::World::new();
        forget_world.insert_resource(AutoSaves(vec![30002]));
        forget_world.insert_resource(Asked(Some(Quick::Load)));
        forget_world.run_system_once(forget).unwrap();
        assert!(forget_world.resource::<AutoSaves>().0.is_empty());
        assert!(forget_world.resource::<Asked>().0.is_none());
    }

    #[test]
    fn picture_first_queues_overlapping_saves_and_dispatches_both_when_captures_arrive() {
        let dir = scratch("overlapping-waits");
        let (mut world, saves_dir) = saveable_world(&dir);

        picture_first(&mut world, Waits::Quick);
        picture_first(&mut world, Waits::Auto(30000));
        assert_eq!(world.resource::<Waiting>().0.len(), 2);

        // First capture arrives: Quick writes GAME00.zip while Auto(30000) stays queued.
        world.resource_mut::<crate::save_picture::Taken>().count = 1;
        waited(&mut world);
        assert!(
            saves_dir
                .join(format!("{QUICK_FILE}.{EXTENSION}"))
                .is_file()
        );
        assert!(!saves_dir.join(format!("GAME01.{EXTENSION}")).is_file());
        assert_eq!(world.resource::<Waiting>().0.len(), 1);

        // Second capture arrives: Auto(30000) writes GAME01.zip and queue drains.
        world.resource_mut::<crate::save_picture::Taken>().count = 2;
        waited(&mut world);
        assert!(saves_dir.join(format!("GAME01.{EXTENSION}")).is_file());
        assert!(!world.resource::<Waiting>().waits());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_autosave_takes_the_first_slot_from_1_that_no_save_holds() {
        let dir = scratch("slots");
        assert_eq!(free_slot(&dir), "GAME01");
        for stem in ["GAME00", "GAME01", "GAME03"] {
            fs::write(dir.join(format!("{stem}.{EXTENSION}")), b"").unwrap();
        }
        assert_eq!(free_slot(&dir), "GAME02");
        fs::write(dir.join(format!("GAME02.{EXTENSION}")), b"").unwrap();
        assert_eq!(free_slot(&dir), "GAME04");
        fs::remove_dir_all(&dir).unwrap();
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "opensacred-game-saves-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    pub(crate) fn header(name: &str, saved: u64) -> Header {
        Header {
            version: VERSION,
            name: name.to_owned(),
            class: Class::Dwarf,
            hero: "Dwarf".to_owned(),
            difficulty: Difficulty::Silver,
            level: 7,
            clock: 8.0 * 3600.0,
            saved,
            tree: Some("addon-type_npc_zwerg".to_owned()),
        }
    }

    pub(crate) fn character() -> Character {
        Character {
            version: VERSION,
            name: "Elda".to_owned(),
            class: Class::Seraphim,
            experience: Experience::default(),
            base: opensacred_rules::fight::Base::default(),
            arts: Arts::default(),
            slots: ArtSlots::default(),
            selected: Some(1078),
            combos: HeroCombos::default(),
            pack: Pack::default().kept(),
            sets: WeaponSets::default(),
            tally: Tally::default(),
            kills: Kills::default(),
            history: History::default(),
            wins: Wins([0, 1, 0, 0, 0]),
            runes_given: 3,
            quests: opensacred_rules::rewards::QuestCounts {
                quests: 12,
                since_piece: 5,
            },
            survival: 125.0,
            quest_bits: QuestBits::of_word(1, 0b100_0001),
            portals: 0b1_0000_0000_0001,
        }
    }

    /// The `hero.ron` of a save of the version 92 or older (#4192): the fields of `character`
    /// but its name and class, and those of [`hero`]'s game's state, in one structure.
    pub(crate) fn older_hero_text(character: &Character) -> String {
        let fields = |text: String| {
            text.trim_end()
                .trim_start_matches('(')
                .trim_end_matches(')')
                .to_owned()
        };
        let character = without(&text_of(character).unwrap(), &["name", "class"]);
        format!(
            "({}{})\n",
            fields(character),
            fields(text_of(&hero()).unwrap())
        )
    }

    pub(crate) fn hero() -> Hero {
        Hero {
            at: (1234.5, 6789.0),
            floor: 1,
            heading: 135.0,
            health: 99,
            effects: Effects::default(),
            home: Some(Teleport {
                cell: (3236, 2511),
                layer: 1,
                heading: None,
            }),
            clock: Clock::at(21, 30),
            queue: crate::npcs::SavedQueue::default(),
            chain: 1.5,
            marks: crate::fight::KnockMarks::SECOND,
            zoom: 1.5,
            walk: Some(Walk {
                to: (1300.0, 0.0, 6800.0),
                floor: Some(0),
            }),
            windows: Windows {
                book: false,
                inventory: true,
            },
            blood: Some(crate::blood_fountains::SavedBlood {
                part: Some(0),
                bled: Some(0),
            }),
            just_placed: true,
        }
    }

    #[test]
    fn a_load_keeps_a_musket_beside_a_shield_in_a_set() {
        // A save made before the muskets were held in both hands: the shield 3096 in the left half
        // and the musket 1853, of the kind 14, in the right, both kept (#5801).
        use opensacred_rules::drops::{Dropped, Kind};
        let item = |kind, item, key| Dropped {
            kind,
            item,
            level: 1,
            key,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        };
        let mut sets = WeaponSets::default();
        sets.halves[0] = [
            Some(item(Kind::Armour, 3096, 1)),
            Some(item(Kind::Weapon, 1853, 2)),
        ];
        let saved = Character {
            sets,
            ..character()
        };
        let mut world = bevy::prelude::World::new();
        let entity = world.spawn_empty().id();
        put_character(&mut world, entity, &saved, Some(99));
        let loaded = world.resource::<WeaponSets>();
        let held = loaded.halves[loaded.selected]
            .each_ref()
            .map(|half| half.as_ref().map(|dropped| dropped.item));
        assert_eq!(held, [Some(3096), Some(1853)]);
    }

    #[test]
    fn a_load_gives_back_the_day_bank_of_the_art_slots() {
        let mut night = ArtSlots::carried(
            [Some(1022), None, None, None, None],
            [None, Some(1023), None, None, None],
            1,
        );
        night.turn(true);
        let saved = Character {
            slots: night,
            ..character()
        };
        let mut world = bevy::prelude::World::new();
        let entity = world.spawn_empty().id();
        put_character(&mut world, entity, &saved, Some(99));
        let slots = world.resource::<ArtSlots>();
        assert_eq!(
            (slots.arts, slots.selected),
            ([Some(1022), None, None, None, None], 1)
        );
    }

    #[test]
    fn a_load_counts_the_heros_skill_slots_from_its_base() {
        // A Dwarf of level 29 holding five skills, one to learn, as an older save read him: its
        // count of the skills learnt passed over.
        let mut base = opensacred_rules::fight::Base::default();
        base.skills[..5].copy_from_slice(&[2, 10, 11, 5, 29]);
        let text = ron::to_string(&Experience::carried((1_800_000, 29), (0, 9, 1), 5))
            .unwrap()
            .replace("to_learn:1)", "to_learn:1,learnt:3)");
        let read: Experience = ron::from_str(&text).unwrap();
        let saved = Character {
            experience: read,
            base,
            ..character()
        };
        let mut world = bevy::prelude::World::new();
        let entity = world.spawn_empty().id();
        put_character(&mut world, entity, &saved, Some(99));
        let rules = opensacred_rules::fight::Rules::default();
        let mut loaded = world.resource::<crate::fight::Experience>().0;
        let mut carried = Experience::carried((1_800_000, 29), (0, 9, 1), 5);
        let to_30 = opensacred_rules::fight::level_end(29) - 1_800_000;
        assert!(loaded.add(to_30, &rules) && carried.add(to_30, &rules));
        // Level 30 counts his five slots, the one to learn and the one it opens.
        assert_eq!((loaded.skill_points, carried.skill_points), (13, 13));
    }

    #[test]
    fn an_import_starts_with_no_kills_by_type_and_no_levels_records_which_a_load_puts_back() {
        let mut kills = Kills::default();
        kills.record(
            crate::statistics::Foe {
                creature: 76,
                level: 3,
                ..Default::default()
            },
            (80, 20),
        );
        let mut history = History::default();
        history.rise(1, 4, crate::statistics::LevelRecord::default());
        let saved = Character {
            kills: kills.clone(),
            history: history.clone(),
            ..character()
        };
        let put = |health| {
            let mut world = bevy::prelude::World::new();
            let entity = world.spawn_empty().id();
            put_character(&mut world, entity, &saved, health);
            (
                world.resource::<Kills>().clone(),
                world.resource::<History>().clone(),
            )
        };
        assert_eq!(put(Some(99)), (kills.clone(), history));
        assert_eq!(put(None), (Kills::default(), History::default()));
        // Loading a character with no kills replaces a prior character's kills and last foe.
        let mut world = bevy::prelude::World::new();
        world.insert_resource(kills);
        assert!(world.resource::<Kills>().last_foe().is_some());
        let entity = world.spawn_empty().id();
        put_character(&mut world, entity, &character(), Some(99));
        assert_eq!(world.resource::<Kills>().last_foe(), None);
    }

    #[test]
    fn a_walk_goes_on_to_its_target_on_the_level_a_click_chose() {
        let heights = Heights::default();
        let target = Vec3::new(1300.0, 2.0, 6800.0);
        // No level chosen: whatever level the way reaches.
        let walk = Walk::of(target, None, Some(&heights));
        assert_eq!(walk.floor, None);
        assert_eq!(walk.order(&heights), (target, None));
        // The ground chosen: the ground's.
        let walk = Walk::of(target, Some(None), Some(&heights));
        assert_eq!(walk.floor, Some(0));
        assert_eq!(walk.order(&heights), (target, Some(None)));
        // A floor that no building holds at the target any more: whatever level the way reaches.
        let walk = Walk {
            floor: Some(2),
            ..walk
        };
        assert_eq!(walk.order(&heights), (target, None));
    }

    #[test]
    fn a_load_starts_at_the_saves_zoom_but_where_the_run_names_one() {
        let (header, character, hero) = (header("zoomed", 10), character(), hero());
        let game = game_of((&header, &character), &hero, crate::game::Shows::default());
        assert_eq!(game.zoom, Some(1.5));
        // The character's class and name, not the header's, which the saves' list shows.
        assert_eq!(
            (game.class, game.name.as_deref()),
            (Some(Class::Seraphim), Some("Elda"))
        );
        // The hero's sector, of its cell.
        let cell = crate::paths::cell_of(hero.at.0, hero.at.1);
        let side = i32::try_from(opensacred_data::world::SIDE).unwrap();
        let sector = |c: i32| u32::try_from(c.div_euclid(side)).unwrap();
        assert_eq!(game.sector, Some((sector(cell.0), sector(cell.1))));
        assert_eq!(game.tree.as_deref(), Some("addon-type_npc_zwerg"));
        // The run's `--zoom` holds over the save's.
        let shows = crate::game::Shows::of(&NewGame {
            zoom: Some(0.5),
            ..NewGame::default()
        });
        assert_eq!(game_of((&header, &character), &hero, shows).zoom, Some(0.5));
    }

    /// The scripts of a game in the middle of its quests: a variable, a quest set up, a timer, a
    /// function done, the `rand()` on, two batches of the play's records of the world, a trigger
    /// opened and a quest's item taken.
    fn saved_scripts() -> Scripts {
        use opensacred_data::netscript::{Body, Operand, Record, Value};
        let mut state = opensacred_rules::quests::Scripts::default();
        state.variables.set("played", 3);
        state.quests.set_up(1202, &mut |_| true);
        state.timers.set(7, "zeit1202", 4320);
        // A cave's entrance that the lens draws (#2932).
        state.map_places.0.push(opensacred_rules::quests::MapPlace {
            cell: (3249, 2509),
            kind: 2,
        });
        let record = |kind, name: &str| Record {
            kind,
            body: Body::Operands(vec![Operand {
                tag: 0x01,
                value: Value::Str(name.to_owned()),
            }]),
        };
        Scripts {
            seed: 0x5EED,
            scripts: crate::scripts::Saved {
                state,
                done: vec![("start.luau".to_owned(), "Region3Init".to_owned())],
                rng: opensacred_rules::spawning::Rng::of(1, 2, 3),
                mode: crate::scripts::Mode {
                    anim: true,
                    cinema: false,
                },
            },
            npcs: crate::npcs::Saved {
                records: vec![
                    vec![record(1, "res:giver"), record(3, "chest")],
                    vec![record(5, "res:giver")],
                ],
                opened: ["gate".to_owned()].into(),
                taken: [12].into(),
                ..crate::npcs::Saved::default()
            },
        }
    }

    /// The world of a game played a while: gold in the town stash, the land about a cell explored
    /// and its sector entered, the map's pin and the weather (the creatures', the followers' and
    /// the drops' parts are `npcs`' and `drops`' tests').
    fn saved_world() -> World {
        let mut world = World::default();
        let gold = opensacred_rules::drops::gold_pile(250);
        world.stash.items.push((1, gold));
        let stamp = opensacred_rules::explored::Stamp::at(600, false);
        world.land.stamp((3200, 2500), stamp);
        world.sectors.enter((50, 39));
        world.pin = Some((Vec2::new(10.0, 20.0), Vec2::new(3200.0, 2500.0)));
        world.weather = Some(opensacred_rules::weather::Weather::default());
        world
    }

    #[test]
    fn a_save_reads_back_as_written_and_lists_the_newest_first() {
        let dir = scratch("round");
        let live = Live::default();
        let people = (&character(), &hero());
        let parts = (&saved_scripts(), &saved_world(), &live);
        let picture = Picture::sample(&[90; 1024 * 768 * 4], 1024, 768).unwrap();
        write(
            &file(&dir, "first").unwrap(),
            (&header("first", 10), Some(&picture)),
            people,
            parts,
        )
        .unwrap();
        write(
            &file(&dir, "second one").unwrap(),
            (&header("second one", 20), None),
            people,
            parts,
        )
        .unwrap();
        // The picture read with the header alone.
        assert_eq!(
            super::header(&file(&dir, "first").unwrap()).unwrap().1,
            Some(picture.clone())
        );
        let Parts {
            header: read_header,
            character: read_character,
            hero: read_hero,
            scripts: read_scripts,
            world: read_world,
            live: read_live,
        } = read(&file(&dir, "first").unwrap()).unwrap();
        assert_eq!(read_live, Live::default());
        assert_eq!(read_header, header("first", 10));
        assert_eq!(
            text_of(&read_character).unwrap(),
            text_of(&character()).unwrap()
        );
        assert_eq!(read_hero.at, (1234.5, 6789.0));
        assert_eq!(read_hero.heading, 135.0);
        assert_eq!((read_hero.floor, read_hero.health), (1, 99));
        assert_eq!(read_character.selected, Some(1078));
        assert_eq!(read_character.runes_given, 3);
        assert_eq!(read_hero.chain, 1.5);
        assert_eq!(read_hero.marks, crate::fight::KnockMarks::SECOND);
        assert_eq!(read_hero.zoom, 1.5);
        assert_eq!(read_hero.walk, hero().walk);
        assert_eq!(read_hero.windows, hero().windows);
        assert_eq!(read_hero.blood, hero().blood);
        assert_eq!(read_character.quests.quests, 12);
        assert_eq!(read_character.quests.since_piece, 5);
        assert_eq!(read_hero.home.map(|home| home.cell), Some((3236, 2511)));
        assert!((read_hero.clock.minutes() - (21.0 * 60.0 + 30.0)).abs() < 1e-6);
        // The scripts whole: their state, the functions done, the `rand()` and the placements'.
        assert_eq!(read_scripts, saved_scripts());
        // The world whole: the stash's gold, the land and the sectors, the pin, the weather.
        assert_eq!(read_world, saved_world());
        assert!(read_world.land.explored((3200, 2500)));
        assert!(read_world.sectors.entered((50, 39)));
        let names: Vec<String> = list(&dir).into_iter().map(|(name, _)| name).collect();
        assert_eq!(names, ["second one", "first"]);
        // Written again from what it read, the same bytes.
        let again = dir.join("again.sav");
        write(
            &again,
            (&read_header, Some(&picture)),
            (&read_character, &read_hero),
            (&read_scripts, &read_world, &read_live),
        )
        .unwrap();
        assert_eq!(
            fs::read(&again).unwrap(),
            fs::read(file(&dir, "first").unwrap()).unwrap()
        );
        // The write leaves no file beside it.
        let files = fs::read_dir(&dir).unwrap().count();
        assert_eq!(files, 3);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_save_writes_its_hash_ordered_sets_and_maps_sorted() {
        let names: Vec<String> = (0..64).map(|n| format!("trigger{n:02}")).collect();
        let laid: Vec<(usize, u32)> = (0..64_u32)
            .map(|n| (usize::try_from(n).unwrap(), n * 3))
            .collect();
        let forward = crate::npcs::Saved {
            opened: names.iter().cloned().collect(),
            laid: laid.iter().copied().collect(),
            ..Default::default()
        };
        let backward = crate::npcs::Saved {
            opened: names.iter().rev().cloned().collect(),
            laid: laid.iter().rev().copied().collect(),
            ..Default::default()
        };
        let text = text_of(&forward).unwrap();
        assert_eq!(text, text_of(&backward).unwrap());
        let at = |item: &str| text.find(item).unwrap();
        assert!(at("\"trigger00\"") < at("\"trigger01\""));
        assert!(at("\"trigger62\"") < at("\"trigger63\""));
        assert!(at("62: 186") < at("63: 189"));
        let back: crate::npcs::Saved = ron::from_str(&text).unwrap();
        assert_eq!(back, forward);
    }

    #[test]
    fn a_save_that_does_not_read_stands_in_the_slots_and_is_not_loaded() {
        let dir = scratch("stale");
        let live = Live::default();
        let people = (&character(), &hero());
        let parts = (&saved_scripts(), &World::default(), &live);
        write(
            &file(&dir, "GAME01").unwrap(),
            (&header("now", 2), None),
            people,
            parts,
        )
        .unwrap();
        // A postcard save of before #4095 whose header reads as the last postcard layout's, and
        // one of whose bytes only the version reads.
        let mut before = postcard::to_allocvec(&Header {
            version: 91,
            ..header("old", 1)
        })
        .unwrap();
        before.extend([0xFF; 3]);
        fs::write(file(&dir, "GAME02").unwrap(), before).unwrap();
        let mut bytes = postcard::to_allocvec(&86_u32).unwrap();
        bytes.extend([0xFF; 3]);
        fs::write(file(&dir, "GAME03").unwrap(), bytes).unwrap();
        fs::write(file(&dir, "GAME04").unwrap(), []).unwrap();
        // A save whose header does not read.
        write_parts(&file(&dir, "GAME05").unwrap(), &[(HEADER, b"(version: ")]).unwrap();
        let (_, listed) = slots(&dir);
        let shown: Vec<(&str, &str, bool)> = listed
            .iter()
            .map(|slot| (slot.stem.as_str(), slot.header.name.as_str(), slot.stale))
            .collect();
        assert_eq!(
            shown,
            [
                ("GAME01", "now", false),
                ("GAME02", "old", true),
                ("GAME03", "GAME03", true),
                ("GAME05", "GAME05", true)
            ]
        );
        assert!(listed[1].picture.is_none() && listed[2].header.saved > 0);
        assert_eq!(
            (listed[2].header.version, listed[3].header.version),
            (86, 0)
        );
        assert!(read(&file(&dir, "GAME02").unwrap()).is_err());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_name_finds_the_first_slot_that_reads_whose_save_bears_it() {
        let dir = scratch("named");
        let live = Live::default();
        let people = (&character(), &hero());
        let parts = (&saved_scripts(), &World::default(), &live);
        // A postcard save of before #4095.
        let before = postcard::to_allocvec(&header("old", 1)).unwrap();
        fs::write(file(&dir, "GAME01").unwrap(), before).unwrap();
        for (stem, header) in [
            ("GAME00", header(QUICK_SAVE, 1)),
            ("GAME02", header("mage", 2)),
            ("GAME04", header("old", 3)),
            ("GAME05", header("mage", 4)),
            ("mage", header("mage", 5)),
        ] {
            write(&file(&dir, stem).unwrap(), (&header, None), people, parts).unwrap();
        }
        assert_eq!(slot_named(&dir, QUICK_SAVE).as_deref(), Some("GAME00"));
        // The first slot by its file's name, the console's own files left out.
        assert_eq!(slot_named(&dir, "mage").as_deref(), Some("GAME02"));
        // A slot that does not read is passed over.
        assert_eq!(slot_named(&dir, "old").as_deref(), Some("GAME04"));
        // A name that no slot bears: the console's save takes the first free slot.
        assert_eq!(slot_named(&dir, "dwarf"), None);
        assert_eq!(free_slot(&dir), "GAME03");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_save_of_another_version_reads_and_one_whose_part_does_not_is_refused() {
        let dir = scratch("version");
        let live = Live::default();
        let people = (&character(), &hero());
        let parts = (&saved_scripts(), &World::default(), &live);
        for version in [VERSION - 1, VERSION + 1] {
            let other = Header {
                version,
                ..header("other", 1)
            };
            write(&file(&dir, "other").unwrap(), (&other, None), people, parts).unwrap();
            assert_eq!(read(&file(&dir, "other").unwrap()).unwrap().header, other);
            assert_eq!(list(&dir), [("other".to_owned(), other)]);
        }
        // A header edited: a field missing reads where it is an `Option`, an unknown one is
        // passed over, and a field missing that is neither refuses it, by its file and part.
        let path = file(&dir, "edited").unwrap();
        let texts = [
            text_of(&character()).unwrap(),
            text_of(&hero()).unwrap(),
            text_of(&saved_scripts()).unwrap(),
            text_of(&World::default()).unwrap(),
            text_of(&live).unwrap(),
        ];
        let with_header = |header: &str| {
            let entries = [
                (HEADER, header.as_bytes()),
                (CHARACTER, texts[0].as_bytes()),
                (HERO, texts[1].as_bytes()),
                (SCRIPTS, texts[2].as_bytes()),
                (WORLD, texts[3].as_bytes()),
                (LIVE, texts[4].as_bytes()),
            ];
            write_parts(&path, &entries).unwrap();
            read(&path).map(|parts| parts.header)
        };
        let text = text_of(&header("edited", 2)).unwrap();
        let edited = |field: &str, with: &str| {
            let lines = text.lines().map(|line| {
                if line.trim_start().starts_with(field) {
                    with
                } else {
                    line
                }
            });
            lines.collect::<Vec<_>>().join("\n")
        };
        assert_eq!(
            with_header(&edited("tree:", "    gone: 3,")).unwrap(),
            Header {
                tree: None,
                ..header("edited", 2)
            }
        );
        let error = format!("{:#}", with_header(&edited("level:", "")).unwrap_err());
        assert!(
            error.contains("edited.sav") && error.contains(HEADER) && error.contains("level"),
            "{error}"
        );
        // A part that does not parse is refused by its file and part.
        let error = format!("{:#}", with_header("(version: 92,").unwrap_err());
        assert!(
            error.contains("edited.sav") && error.contains(HEADER),
            "{error}"
        );
        // And a part that is not there.
        write_parts(&path, &[(HEADER, text.as_bytes())]).unwrap();
        let error = format!("{:#}", read(&path).unwrap_err());
        assert!(error.contains("no hero.ron"), "{error}");
        // A field of a default missing reads as its default, the reading of every part.
        #[derive(Deserialize, Debug, PartialEq)]
        struct Part {
            name: String,
            #[serde(default)]
            count: u32,
        }
        write_parts(&path, &[(HERO, b"(name: \"Elda\")")]).unwrap();
        let archive = Archive::open(&path).unwrap();
        let part: Part = part_of(&archive, HERO).unwrap();
        assert_eq!(
            part,
            Part {
                name: "Elda".to_owned(),
                count: 0
            }
        );
        drop(archive);
        for bad in ["", "../up", "a/b", "a.sav"] {
            assert!(file(&dir, bad).is_err(), "{bad}");
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    /// A part's text without its top-level fields `fields`, as a player trims it by hand.
    fn without(text: &str, fields: &[&str]) -> String {
        let mut dropping = false;
        let mut kept = Vec::new();
        for line in text.lines() {
            let field = line
                .strip_prefix("    ")
                .and_then(|rest| rest.split_once(':'))
                .map(|(name, _)| name)
                .filter(|name| name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'));
            match field {
                Some(name) if !name.is_empty() => dropping = fields.contains(&name),
                _ if !line.starts_with(' ') => dropping = false,
                _ => {}
            }
            if !dropping {
                kept.push(line);
            }
        }
        kept.join("\n")
    }

    #[test]
    fn a_save_of_its_required_fields_alone_reads_the_rest_at_their_defaults() {
        // The character's and the hero's fields of a default left out, their required ones kept.
        let defaulted = [
            "selected",
            "combos",
            "tally",
            "kills",
            "history",
            "wins",
            "runes_given",
            "quests",
            "survival",
            "quest_bits",
            "portals",
        ];
        let trimmed = without(&text_of(&character()).unwrap(), &defaulted);
        for field in defaulted {
            assert!(!trimmed.contains(&format!("\n    {field}:")), "{field}");
        }
        let read: Character = ron::from_str(&trimmed).unwrap();
        let nothing = Character {
            selected: None,
            combos: HeroCombos::default(),
            tally: Tally::default(),
            kills: Kills::default(),
            history: History::default(),
            wins: Wins::default(),
            runes_given: 0,
            quests: opensacred_rules::rewards::QuestCounts::default(),
            survival: 0.0,
            quest_bits: QuestBits::default(),
            portals: 0,
            ..character()
        };
        assert_eq!(text_of(&read).unwrap(), text_of(&nothing).unwrap());
        let defaulted = [
            "effects",
            "home",
            "queue",
            "chain",
            "marks",
            "zoom",
            "walk",
            "windows",
            "blood",
            "just_placed",
        ];
        let trimmed = without(&text_of(&hero()).unwrap(), &defaulted);
        for field in defaulted {
            assert!(!trimmed.contains(&format!("\n    {field}:")), "{field}");
        }
        let read: Hero = ron::from_str(&trimmed).unwrap();
        let nothing = Hero {
            effects: Effects::default(),
            home: None,
            queue: crate::npcs::SavedQueue::default(),
            chain: 1.0,
            marks: 0,
            zoom: 1.0,
            walk: None,
            windows: Windows::default(),
            blood: None,
            just_placed: false,
            ..hero()
        };
        assert_eq!(text_of(&read).unwrap(), text_of(&nothing).unwrap());
        // The world and what lives, written by hand: nothing of it but the names' table.
        let world: World = ron::from_str("()").unwrap();
        assert_eq!(world, World::default());
        let live: Live = ron::from_str("(refs: ([]))").unwrap();
        assert_eq!(live, Live::default());
        // A structure of counters gives what it lists, and nothing of the rest.
        let tally: Tally = ron::from_str("(kills: 3)").unwrap();
        assert_eq!(
            tally,
            Tally {
                kills: 3,
                ..Tally::default()
            }
        );
        let world: World = ron::from_str("(ridden: true, arrows: [((1.0, 2.0, 3.0), 4)])").unwrap();
        assert_eq!(
            world,
            World {
                ridden: true,
                arrows: vec![(Vec3::new(1.0, 2.0, 3.0), 4)],
                ..World::default()
            }
        );
        // An item without its amount and sockets is one item with none.
        let item: opensacred_rules::drops::Dropped = ron::from_str(
            "(kind: Gold, item: 1712, level: 0, key: 16, quality: 0, values: None, named: None)",
        )
        .unwrap();
        assert_eq!((item.amount, item.socketed.len()), (1, 0));
    }

    #[test]
    fn a_save_without_a_required_field_is_refused_by_its_name() {
        let refused = |text: String, field: &str| {
            assert!(!text.contains(&format!("\n    {field}:")), "{field}");
            text
        };
        let error = ron::from_str::<Hero>(&refused(
            without(&text_of(&hero()).unwrap(), &["health"]),
            "health",
        ))
        .unwrap_err();
        assert!(error.to_string().contains("`health`"), "{error}");
        for field in ["name", "class", "pack"] {
            let error = ron::from_str::<Character>(&refused(
                without(&text_of(&character()).unwrap(), &[field]),
                field,
            ))
            .unwrap_err();
            assert!(error.to_string().contains(&format!("`{field}`")), "{error}");
        }
        let error = ron::from_str::<Header>(&refused(
            without(&text_of(&header("hand", 1)).unwrap(), &["class"]),
            "class",
        ))
        .unwrap_err();
        assert!(error.to_string().contains("`class`"), "{error}");
        let error = ron::from_str::<Scripts>(&refused(
            without(&text_of(&saved_scripts()).unwrap(), &["seed"]),
            "seed",
        ))
        .unwrap_err();
        assert!(error.to_string().contains("`seed`"), "{error}");
        let error = ron::from_str::<Live>("()").unwrap_err();
        assert!(error.to_string().contains("`refs`"), "{error}");
        let error = ron::from_str::<opensacred_rules::drops::Dropped>(
            "(kind: Gold, level: 0, key: 16, quality: 0)",
        )
        .unwrap_err();
        assert!(error.to_string().contains("`item`"), "{error}");
    }

    #[test]
    fn a_characters_skill_slots_are_written_to_the_last_held_and_read_from_the_originals_eight() {
        let mut character = character();
        character.base.skills[..3].copy_from_slice(&[12, 25, 4]);
        character.base.levels[..3].copy_from_slice(&[3, 0, 1]);
        let text = ron::to_string(&character).unwrap();
        assert!(text.contains("skills:(12,25,4)"), "{text}");
        assert_eq!(
            ron::from_str::<Character>(&text).unwrap().base,
            character.base
        );
        // A slot past the original's eight reads back.
        let mut more = character.clone();
        more.base.skills[14] = 9;
        more.base.levels[14] = 2;
        let text = ron::to_string(&more).unwrap();
        assert_eq!(ron::from_str::<Character>(&text).unwrap().base, more.base);
        // The version 136's character, its eight slots each.
        let older = ron::to_string(&character)
            .unwrap()
            .replace("skills:(12,25,4)", "skills:(12,25,4,0,0,0,0,7)")
            .replace("levels:(3,0,1)", "levels:(3,0,1,0,0,0,0,0)");
        let read = ron::from_str::<Character>(&older).unwrap();
        assert_eq!(read.base.skills[..8], [12, 25, 4, 0, 0, 0, 0, 7]);
        assert_eq!(read.base.levels, character.base.levels);
    }

    #[test]
    fn a_save_of_the_version_92_reads_its_character_from_its_hero() {
        let dir = scratch("older");
        let path = file(&dir, "older").unwrap();
        let header = Header {
            version: 92,
            class: Class::Seraphim,
            hero: "Elda".to_owned(),
            ..header("older", 1)
        };
        let texts = [
            text_of(&header).unwrap(),
            older_hero_text(&character()),
            text_of(&older_scripts()).unwrap(),
            text_of(&World::default()).unwrap(),
            text_of(&Live::default()).unwrap(),
        ];
        let entries = [HEADER, HERO, SCRIPTS, WORLD, LIVE]
            .into_iter()
            .zip(&texts)
            .map(|(name, text)| (name, text.as_bytes()))
            .collect::<Vec<_>>();
        write_parts(&path, &entries).unwrap();
        let parts = read(&path).unwrap();
        assert_eq!(
            text_of(&parts.character).unwrap(),
            text_of(&character()).unwrap()
        );
        assert_eq!(text_of(&parts.hero).unwrap(), text_of(&hero()).unwrap());
        // Written again, it holds its character apart.
        let again = file(&dir, "again").unwrap();
        write(
            &again,
            (&parts.header, None),
            (&parts.character, &parts.hero),
            (&parts.scripts, &parts.world, &parts.live),
        )
        .unwrap();
        let archive = Archive::open(&again).unwrap();
        let character: Character = part_of(&archive, CHARACTER).unwrap();
        assert_eq!(character.name, "Elda");
        drop(archive);
        fs::remove_dir_all(&dir).unwrap();
    }

    /// The scripts of a save older than [`QUEST_BITS_KEPT`] whose variable `HeroQBit` holds the
    /// quest bits of [`character`], on silver.
    fn older_scripts() -> Scripts {
        let mut scripts = saved_scripts();
        let state = &mut scripts.scripts.state;
        state.difficulty = 1;
        state.variables.set(crate::scripts::QUEST_BITS, 0b100_0001);
        scripts
    }

    #[test]
    fn a_save_of_the_version_98_takes_its_quest_bits_from_its_scripts_variable_and_a_later_not() {
        let dir = scratch("quest-bits");
        let none = Character {
            quest_bits: QuestBits::default(),
            ..character()
        };
        let cases = [
            (98, without(&text_of(&none).unwrap(), &["quest_bits"])),
            (VERSION, text_of(&none).unwrap()),
        ];
        for (version, character_text) in cases {
            let path = file(&dir, &format!("v{version}")).unwrap();
            let header = Header {
                version,
                ..header("quest bits", 1)
            };
            let texts = [
                text_of(&header).unwrap(),
                character_text,
                text_of(&hero()).unwrap(),
                text_of(&older_scripts()).unwrap(),
                text_of(&World::default()).unwrap(),
                text_of(&Live::default()).unwrap(),
            ];
            let entries = [HEADER, CHARACTER, HERO, SCRIPTS, WORLD, LIVE]
                .into_iter()
                .zip(&texts)
                .map(|(name, text)| (name, text.as_bytes()))
                .collect::<Vec<_>>();
            write_parts(&path, &entries).unwrap();
            let bits = read(&path).unwrap().character.quest_bits;
            let wanted = if version < QUEST_BITS_KEPT {
                character().quest_bits
            } else {
                QuestBits::default()
            };
            assert_eq!(bits, wanted, "{version}");
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_hero_loaded_with_over_a_second_of_form_50_loses_every_drowning_55() {
        use opensacred_rules::arts::{DROWNS, FORMED};
        use opensacred_rules::fight::Effect;
        let mut effects = Effects::default();
        effects.add(Effect::new(FORMED, 0.0), 2.0);
        effects.add(Effect::new(DROWNS, 1.0), 5.0);
        effects.add(Effect::new(DROWNS, 2.0), 4.0);
        clean_loaded_effects(&mut effects);
        assert!(effects.holds(FORMED));
        assert!(!effects.holds(DROWNS));
        // With 1 s or less of effect 50 left, drowning stays.
        let mut ending = Effects::default();
        ending.add(Effect::new(FORMED, 0.0), 1.0);
        ending.add(Effect::new(DROWNS, 1.0), 5.0);
        clean_loaded_effects(&mut ending);
        assert!(ending.holds(DROWNS));
    }

    #[test]
    fn restore_and_resume_preserve_cleaned_hero_effects_knock_marks_and_npc_sources() {
        use bevy::ecs::system::RunSystemOnce;
        use opensacred_rules::arts::{DROWNS, FORMED};
        use opensacred_rules::fight::{Effect, Poison};

        let run_case = |populate_hero_doing: bool| {
            // Prepare a saved hero with Daemon form 50 (> 1 s), drowning 55, and an NPC-sourced
            // poison effect mapped into `refs`.
            let mut source_app = App::new();
            source_app.add_plugins(crate::names::NamesPlugin);
            let source_npc = source_app
                .world_mut()
                .spawn(crate::names::Named(crate::names::Id::Born(4)))
                .id();
            let mut raw_effects = Effects::default();
            raw_effects.add(Effect::new(FORMED, 0.0), 2.0);
            raw_effects.add(Effect::new(DROWNS, 1.0), 5.0);
            raw_effects.poison(
                Poison {
                    whole: 4,
                    value: 0.4,
                    seconds: 12.0,
                    gathered: 3,
                },
                source_npc,
            );
            let mut refs = Refs::default();
            let saved_effects = crate::names::mapped(
                raw_effects.clone(),
                &mut Saving {
                    world: source_app.world(),
                    refs: &mut refs,
                },
            );

            let mut saved_hero = hero();
            saved_hero.effects = saved_effects.clone();
            saved_hero.marks = crate::fight::KnockMarks::FIRST;

            let hero_doing = if populate_hero_doing {
                // Simulate an older save's `live.ron` holding an uncleaned hero `effects` copy
                // and `marks: None`.
                crate::doings::Doing::with_effects_and_marks(Some(saved_effects), None)
            } else {
                crate::doings::Doing::default()
            };
            let live = Live {
                refs,
                doings: crate::doings::Doings(vec![(crate::names::Id::Hero, hero_doing)]),
                ..Live::default()
            };

            let mut app = App::new();
            app.add_plugins((
                bevy::MinimalPlugins,
                bevy::asset::AssetPlugin::default(),
                crate::names::NamesPlugin,
            ));
            let hero_entity = app
                .world_mut()
                .spawn((
                    crate::names::Named(crate::names::Id::Hero),
                    Body::standing(),
                    Transform::default(),
                    crate::fight::Base(opensacred_rules::fight::Base::default()),
                    Health {
                        current: 100,
                        most: 100,
                        level: 1,
                    },
                ))
                .id();
            app.insert_resource(Restore(
                Box::new((character(), saved_hero)),
                Box::default(),
                Box::new(live),
            ));

            // `restore` runs before sectors spawn NPCs (`Id::Born(4)` is not in `Names` yet).
            app.world_mut().run_system_once(restore).unwrap();
            assert!(app.world().contains_resource::<Resuming>());

            // Sectors spawn the NPC before `resume` completes.
            let loaded_npc = app
                .world_mut()
                .spawn(crate::names::Named(crate::names::Id::Born(4)))
                .id();
            app.world_mut().run_system_once(resume).unwrap();
            assert!(!app.world().contains_resource::<Resuming>());

            let effects = app.world().get::<Effects>(hero_entity).unwrap();
            assert!(effects.holds(FORMED));
            assert!(
                !effects.holds(DROWNS),
                "drowning 55 must stay removed after resume (populate_hero_doing={populate_hero_doing})"
            );
            let poison_sources: Vec<Entity> = effects
                .timed()
                .iter()
                .filter_map(|timed| timed.source)
                .collect();
            assert_eq!(
                poison_sources,
                vec![loaded_npc],
                "NPC effect source must resolve at resume rather than be lost in restore"
            );
            assert_eq!(
                app.world()
                    .get::<crate::fight::KnockMarks>(hero_entity)
                    .map(|marks| marks.0),
                Some(crate::fight::KnockMarks::FIRST),
                "hero KnockMarks must survive resume (populate_hero_doing={populate_hero_doing})"
            );
        };

        run_case(true);
        run_case(false);
    }

    #[test]
    fn put_character_on_import_normalizes_night_vampiress_base_to_day_form() {
        let day_attrs = [18, 22, 14, 16, 12, 10];
        let night_attrs = [34, 28, 20, 24, 16, 12];

        for with_forms in [true, false] {
            let mut world = bevy::prelude::World::new();
            if with_forms {
                world.insert_resource(crate::forms::Forms::for_test_bases(
                    false,
                    day_attrs,
                    night_attrs,
                ));
            }
            let day_base = opensacred_rules::fight::Base {
                attributes: day_attrs,
                night: false,
                ..opensacred_rules::fight::Base::default()
            };
            let hero_entity = world
                .spawn((
                    Body::standing(),
                    crate::fight::Base(day_base),
                    Health {
                        current: 100,
                        most: 100,
                        level: 1,
                    },
                ))
                .id();
            let mut night_character = character();
            night_character.class = Class::Vampiress;
            night_character.base.attributes = night_attrs;
            night_character.base.night = true;

            put_character(&mut world, hero_entity, &night_character, None);
            let loaded = world.get::<crate::fight::Base>(hero_entity).unwrap().0;
            assert_eq!(
                loaded.attributes, day_attrs,
                "with_forms={with_forms}: imported Vampiress must keep day base attributes"
            );
            assert!(
                !loaded.night,
                "with_forms={with_forms}: imported Vampiress must start with night == false"
            );
        }
    }

    #[test]
    fn put_character_hydrates_static_base_fields_from_active_tables_and_reads_full_or_slim_ron() {
        let active_base = opensacred_rules::fight::Base {
            id: 1,
            attributes: [25, 21, 19, 17, 15, 13],
            bonus: [[1, 2], [3, 4], [5, 6], [7, 8], [9, 10], [11, 12]],
            bonus_value: [5, 10, 15, 20, 25, 30],
            bonus_class: [1, 0, 2, 0, 3, 0],
            damping: [
                [10, 20, 30, 40, 50],
                [11, 21, 31, 41, 51],
                [12, 22, 32, 42, 52],
                [13, 23, 33, 43, 53],
            ],
            experience: [120, 240],
            learnable: [2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30, 32],
            ..opensacred_rules::fight::Base::default()
        };
        let mut stale_saved = character();
        stale_saved.base = opensacred_rules::fight::Base {
            id: 77,
            attributes: [1, 2, 3, 4, 5, 6],
            bonus: [[9, 9]; 6],
            bonus_value: [88; 6],
            bonus_class: [7; 6],
            damping: [[99; 5]; 4],
            experience: [900, 901],
            skills: [12, 25, 4, 0, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0],
            extras: [3, 4, 5, 6, 7, 8],
            levels: [2, 1, 3, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0],
            learnable: [99; 16],
            night: false,
            vision: false,
            hardened: opensacred_rules::fight::Hardened::Platinum,
        };

        for health in [Some(99), None] {
            let mut world = bevy::prelude::World::new();
            let hero_entity = world
                .spawn((
                    Body::standing(),
                    crate::fight::Base(active_base),
                    Health {
                        current: 100,
                        most: 100,
                        level: 1,
                    },
                ))
                .id();
            put_character(&mut world, hero_entity, &stale_saved, health);
            let loaded = world.get::<crate::fight::Base>(hero_entity).unwrap().0;
            assert_eq!(loaded.id, active_base.id);
            assert_eq!(loaded.attributes, active_base.attributes);
            assert_eq!(loaded.bonus, active_base.bonus);
            assert_eq!(loaded.bonus_value, active_base.bonus_value);
            assert_eq!(loaded.bonus_class, active_base.bonus_class);
            assert_eq!(loaded.damping, active_base.damping);
            assert_eq!(loaded.experience, active_base.experience);
            assert_eq!(loaded.learnable, active_base.learnable);
            assert_eq!(loaded.hardened, active_base.hardened);
            assert_eq!(loaded.skills, stale_saved.base.skills);
            assert_eq!(loaded.extras, stale_saved.base.extras);
            assert_eq!(loaded.levels, stale_saved.base.levels);
        }

        // Full RON `Character` (as written by existing saves/exports) round-trips cleanly.
        let full_text = text_of(&stale_saved).unwrap();
        let read_full: Character = ron::from_str(&full_text).unwrap();
        assert_eq!(read_full.base, stale_saved.base);

        // Slim RON `Base` (omitting static table fields) also deserializes cleanly.
        let slim_base = "(skills: (12, 25, 4, 0, 0, 0, 0, 7), extras: (3, 4, 5, 6, 7, 8), levels: (2, 1, 3, 0, 0, 0, 0, 5))";
        let read_slim: opensacred_rules::fight::Base = ron::from_str(slim_base).unwrap();
        assert_eq!(read_slim.skills[..8], [12, 25, 4, 0, 0, 0, 0, 7]);
        assert_eq!(read_slim.extras, [3, 4, 5, 6, 7, 8]);
        assert_eq!(read_slim.levels[..8], [2, 1, 3, 0, 0, 0, 0, 5]);
    }

    #[test]
    fn put_character_clears_held_item_on_import_and_preserves_it_on_load() {
        let held = crate::pickup::Held {
            key: 9,
            dropped: opensacred_rules::drops::Dropped {
                kind: opensacred_rules::drops::Kind::Weapon,
                item: 1853,
                level: 1,
                key: 9,
                quality: 0,
                amount: 1,
                values: None,
                named: None,
                socketed: Vec::new(),
                name_key: 0,
                script: None,
            },
            size: (1, 2),
        };
        let mut source_pack = Pack::default();
        source_pack.held = Some(held.clone());
        let hero_with_held = Character {
            pack: source_pack.kept(),
            ..character()
        };

        // Import (`health == None`) clears any cursor item even if a hero file carried one.
        let mut import_world = bevy::prelude::World::new();
        import_world.insert_resource(Pack::default());
        let import_hero = import_world
            .spawn((
                Body::standing(),
                crate::fight::Base(opensacred_rules::fight::Base::default()),
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
            ))
            .id();
        put_character(&mut import_world, import_hero, &hero_with_held, None);
        assert_eq!(import_world.resource::<Pack>().held, None);

        // Full-save load (`health == Some(_)`) preserves the saved cursor item (#2822).
        let mut load_world = bevy::prelude::World::new();
        load_world.insert_resource(Pack::default());
        let load_hero = load_world
            .spawn((
                Body::standing(),
                crate::fight::Base(opensacred_rules::fight::Base::default()),
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
            ))
            .id();
        put_character(&mut load_world, load_hero, &hero_with_held, Some(99));
        assert_eq!(load_world.resource::<Pack>().held, Some(held));
    }

    #[test]
    fn put_character_restores_unlocked_portals_on_both_load_and_import() {
        let mask = (1 << 0) | (1 << 12) | (1 << 14);
        let saved = Character {
            portals: mask,
            ..character()
        };
        for health in [Some(100), None] {
            let mut world = bevy::prelude::World::new();
            let hero_entity = world
                .spawn((
                    Body::standing(),
                    crate::fight::Base(opensacred_rules::fight::Base::default()),
                    Health {
                        current: 100,
                        most: 100,
                        level: 1,
                    },
                ))
                .id();
            put_character(&mut world, hero_entity, &saved, health);
            assert_eq!(world.resource::<crate::portals::Unlocked>().0, mask);
        }
    }
}
