//! The game's states (docs/10 §4): the menu, a game loading for a chosen hero, and the game,
//! which start and end inside the process. What every game shares (the world's index, the
//! sprites, in `main`; the tables, when first asked for, `tables`) is read once; what a game
//! starts from ([`NewGame`]) is loaded
//! on Bevy's async compute pool behind a loading screen, and each module takes back what it made
//! when the game is left (`OnExit(AppState::InGame)`). The camera and the light stay for every
//! game: the interface of the menus draws through the same camera.

use std::path::Path;
use std::sync::Arc;

use anyhow::{Result, anyhow};
use bevy::prelude::*;
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use bevy::text::FontSize;
use clap::{Args, ValueEnum};

use crate::files;
use crate::fixed_step::HoldsSteps;
use crate::fixed_step::LoadTracked as _;
use crate::tables::Tables;
use crate::{
    ai, arsenal, arts, atmosphere, daynight, fight, forms, hero, iso, lines, making, motions,
    music, npcs, scripts, sectors, sound, terrain,
};

/// Where the process is.
#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AppState {
    /// The main menu, before a game and after one.
    #[default]
    Menu,
    /// A game loading.
    Loading,
    /// A game.
    InGame,
}

/// The heroes whose models have their own clips: the model, the clips of standing, walking and
/// running and the footstep profile of each.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum, serde::Serialize, serde::Deserialize,
)]
pub enum Class {
    #[default]
    Seraphim,
    Gladiator,
    Mage,
    WoodElf,
    DarkElf,
    Daemon,
    Dwarf,
    Vampiress,
}

/// The colour of the creature type `kind` (`0x43C250`), as ARGB: the hero classes 1 to 9 (the
/// Vampiress by day 6 and by night 7 sharing hers), opaque black for 0 and any other.
pub(crate) fn class_colour(kind: u32) -> u32 {
    match kind {
        1 => 0xFF87_CEFA,
        2 => 0xFFE3_8217,
        3 => 0xFF6C_4CE5,
        4 => 0xFFA0_20F0,
        5 => 0xFF22_8B22,
        6 | 7 => 0xFFB7_5555,
        8 => 0xFF00_FFFF,
        9 => 0xFFFF_6C00,
        _ => 0xFF00_0000,
    }
}

impl Class {
    /// The class's name in the menus.
    pub fn name(self) -> &'static str {
        match self {
            Class::Seraphim => "Seraphim",
            Class::Gladiator => "Gladiator",
            Class::Mage => "Mage",
            Class::WoodElf => "Wood Elf",
            Class::DarkElf => "Dark Elf",
            Class::Daemon => "Daemon",
            Class::Dwarf => "Dwarf",
            Class::Vampiress => "Vampiress",
        }
    }

    /// The hero's script tree (`netscript/<tree>/`), whose start script places the hero and
    /// whose scripts the NPCs and the objects (`npcs`).
    fn tree(self) -> &'static str {
        match self {
            Class::Seraphim => "type_npc_seraphim",
            Class::Gladiator => "type_npc_gladiator",
            Class::Mage => "type_npc_magician",
            Class::WoodElf => "type_npc_elve",
            Class::DarkElf => "type_npc_darkelve",
            Class::Daemon => "type_npc_daemonin",
            Class::Dwarf => "type_npc_zwerg",
            Class::Vampiress => "type_npc_vampirelady",
        }
    }

    /// The hero's script tree of the Underworld campaign, the add-on's of its type
    /// (`bin\Addon\%s`, `0x43CED0`; docs/re/underworld.md, "The engine's start"), as
    /// `opensacred-convert netscript` names it.
    pub fn underworld_tree(self) -> String {
        format!("addon-{}", self.tree())
    }

    /// The hero's type: its `Creature.pak` record, whose id is also the `items.pak` slot of the
    /// class's own model (1 `SERAPHIM.GRN` … 9 `Daemonia.grn`), and the type of the class's
    /// template (`heroes.ron`; docs/02 §6.2): the Vampiress's by day, 6, her night's form 7 the
    /// art 1022's (#758).
    pub fn creature(self) -> u32 {
        match self {
            Class::Seraphim => 1,
            Class::Gladiator => 2,
            Class::Mage => 3,
            Class::DarkElf => 4,
            Class::WoodElf => 5,
            Class::Vampiress => 6,
            Class::Dwarf => 8,
            Class::Daemon => 9,
        }
    }

    /// The class whose hero is of the creature type `creature` ([`Self::creature`]), none where
    /// no class's is.
    pub fn of_creature(creature: u32) -> Option<Self> {
        Self::value_variants()
            .iter()
            .copied()
            .find(|class| class.creature() == creature)
    }

    /// The class's colour ([`class_colour`]), as ARGB: a saved hero's label's on its pedestal.
    pub fn colour(self) -> u32 {
        class_colour(self.creature())
    }

    /// The item that the class has in a slot of its own whenever that slot is empty, and the slot
    /// (`0x426580`; docs/re/equipment.md, "Worn items and the classes' defaults"): the
    /// Seraphim's hair, the Gladiator's belt, the Battle Mage's hood, the Vampiress's hair and
    /// the Dwarf's goggles.
    pub fn default_item(self) -> Option<(u8, u32)> {
        match self {
            Class::Seraphim => Some((0, 4007)),
            Class::Gladiator => Some((2, 4054)),
            Class::Mage => Some((0, 3219)),
            Class::Vampiress => Some((0, 4028)),
            Class::Dwarf => Some((0, 3018)),
            Class::WoodElf | Class::DarkElf | Class::Daemon => None,
        }
    }

    /// The model's `.GRN` name, the idle, walk and run clips and the footstep profile.
    pub fn preset(self) -> (&'static str, [&'static str; 3], &'static str) {
        const FEMALE: &str = "footsteps_hero_female";
        const MALE: &str = "footsteps_hero_male";
        match self {
            Class::Seraphim => (
                "SERAPHIM.GRN",
                ["SERA_IDLE_BH", "SERA_WALK_1H", "SERA_RUN_1H"],
                FEMALE,
            ),
            Class::Gladiator => (
                "GLADIATOR.GRN",
                ["GLAD_IDLE_BH", "GLAD_WALK_BH", "GLAD_RUN_1H"],
                MALE,
            ),
            Class::Mage => (
                "MAGICIAN.GRN",
                ["MAGE_IDLE_BH", "MAGE_WALK_BH", "MAGE_RUN_1H"],
                MALE,
            ),
            // Wood Elf uses female footsteps (docs/decisions/sound.md, "Wood Elf uses female
            // footsteps").
            Class::WoodElf => (
                "ELVE_SORCERESS.GRN",
                ["ELFF_IDLE_BH", "ELFF_WALK_1H", "ELFF_RUN_1H"],
                FEMALE,
            ),
            Class::DarkElf => (
                "DARKELVE.GRN",
                ["DELV_IDLE_1H", "DELV_WALK_BH", "DELV_RUN_BH"],
                MALE,
            ),
            Class::Daemon => (
                "DAEMONIA.GRN",
                ["DAEM_IDLE_BH", "DAEM_WALK_BH", "DAEM_RUN_BH"],
                FEMALE,
            ),
            Class::Dwarf => (
                "DWARF.GRN",
                ["DWAR_IDLE_BH", "DWAR_WALK_1H", "DWAR_RUN_1H"],
                MALE,
            ),
            Class::Vampiress => (
                "VLADY_D.GRN",
                ["VMPD_IDLE_BH", "VMPD_WALK_1H", "VMPD_RUN_1H"],
                FEMALE,
            ),
        }
    }
}

/// What a game starts from: the hero's class and the options that belong to a game, on the
/// command line and in the command `new-game`.
#[derive(Args, Clone, Debug, Default)]
pub struct NewGame {
    /// The hero: its model, clips and footsteps, which the options below override (the
    /// Seraphim by default)
    #[arg(long, value_enum)]
    pub class: Option<Class>,
    /// The sector to start in, as X,Y on the 100 x 100 grid, at its centre; by default the
    /// hero's start in its start script
    #[arg(long, value_parser = parse_position, value_name = "X,Y")]
    pub sector: Option<(u32, u32)>,
    /// The camera's zoom at the start, 0.5 to 2 as in the original: 2 shows twice the world (1
    /// by default, a loaded save's own; the mouse wheel changes it)
    #[arg(long)]
    pub zoom: Option<f32>,
    /// The hero model, relative to the asset directory
    #[arg(long)]
    pub hero: Option<String>,
    /// The hero's clip when standing
    #[arg(long)]
    pub idle: Option<String>,
    /// The hero's clip when walking
    #[arg(long)]
    pub walk: Option<String>,
    /// The hero's clip when running
    #[arg(long)]
    pub run: Option<String>,
    /// Walk rather than run, as though Shift were held (the console's `gait run` lets it go)
    #[arg(long)]
    pub walking: bool,
    /// The hero's creature record in Creature.pak, for its speeds (by default the class's own)
    #[arg(long)]
    pub creature: Option<u32>,
    /// The script tree (`netscript/<tree>/`) whose start script places the hero and whose
    /// scripts the NPCs and the objects; by default the class's
    #[arg(long)]
    pub tree: Option<String>,
    /// The hero's footstep sound profile
    #[arg(long)]
    pub footsteps: Option<String>,
    /// Leave the new game's first window and the tutorial's tips open, which the command
    /// `new-game` and a game that the command line names otherwise close by OK and No more Tips,
    /// as the original's driver does (#1343); the menu's game leaves them open
    #[arg(long)]
    pub leave_open: bool,
    /// Send the hero this many cells along X,Y (screen right-down, left-down) at the start
    #[arg(long, value_parser = parse_offset, value_name = "X,Y", allow_hyphen_values = true)]
    pub target: Option<(f32, f32)>,
    /// The time of day at the start, as HH:MM (08:00, as in the original)
    #[arg(long, value_parser = daynight::parse_time, value_name = "HH:MM")]
    pub time: Option<daynight::Clock>,
    /// The hero's name (by default the class's own, as the choice of the hero gives it)
    #[arg(long)]
    pub name: Option<String>,
    /// The difficulty: bronze (by default), silver, gold, platinum or niobium
    #[arg(long, value_parser = parse_difficulty)]
    pub difficulty: Option<opensacred_rules::drops::Difficulty>,
    /// A hero of the heroes' folder, by its slot of the choice's pedestals, 0 to 7 (`exports`:
    /// those the player exported, and the installation's, the Dwarf of 6 and the Daemon of 7, as
    /// the game makes the folder), whose whole character, its values, skills, combat arts, items,
    /// gold and statistics, the hero of its class takes as it stands (#2552, #4193)
    #[arg(long)]
    pub chosen: Option<u8>,
    /// A bare game, the stand's (`stage`, #5763): no script, no sector and no music, the hero at
    /// a place of the grid that no sector stands near (`sectors::free_place`); the command
    /// `stage` alone sets it
    #[arg(skip)]
    pub bare: bool,
}

/// The game's difficulty (`0x182EE44`, docs/re/fight.md, "The difficulty"), which its rules take
/// (#1086): bronze unless the game started on another.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Difficulty(pub opensacred_rules::drops::Difficulty);

/// The names of the difficulties on the command line, bronze's first.
pub const DIFFICULTIES: [&str; 5] = ["bronze", "silver", "gold", "platinum", "niobium"];

/// The index of `game`'s difficulty, 0 bronze to 4 niobium, as the scripts test it.
fn difficulty_index(game: &NewGame) -> u8 {
    u8::try_from(game.difficulty.unwrap_or_default().index()).unwrap_or(0)
}

/// A difficulty by its name.
fn parse_difficulty(text: &str) -> Result<opensacred_rules::drops::Difficulty, String> {
    DIFFICULTIES
        .iter()
        .position(|name| name.eq_ignore_ascii_case(text.trim()))
        .map(|index| opensacred_rules::drops::Difficulty::ALL[index])
        .ok_or_else(|| format!("{text}: not one of {}", DIFFICULTIES.join(", ")))
}

impl NewGame {
    /// Whether these options name a game rather than leave it to the menu: any but the zoom,
    /// which is about how it shows, the first windows left open, and the name, the difficulty and
    /// a chosen hero's slot, which a game of the menus takes from the choice of the
    /// hero (`choice`).
    pub fn named(&self) -> bool {
        self.class.is_some()
            || self.sector.is_some()
            || self.hero.is_some()
            || self.idle.is_some()
            || self.walk.is_some()
            || self.run.is_some()
            || self.walking
            || self.creature.is_some()
            || self.tree.is_some()
            || self.footsteps.is_some()
            || self.target.is_some()
            || self.time.is_some()
    }
}

/// `x,y` of an offset in cells.
fn parse_offset(text: &str) -> Result<(f32, f32), String> {
    let (x, y) = text.split_once(',').ok_or("expected X,Y")?;
    let number = |s: &str| s.trim().parse::<f32>().map_err(|e| format!("{s}: {e}"));
    Ok((number(x)?, number(y)?))
}

/// `x,y` of a grid position.
fn parse_position(text: &str) -> Result<(u32, u32), String> {
    let (x, y) = text.split_once(',').ok_or("expected X,Y")?;
    let number = |s: &str| s.trim().parse::<u32>().map_err(|e| format!("{s}: {e}"));
    Ok((number(x)?, number(y)?))
}

/// What every game reads: the asset directory, the world's index, the sprites and the shadow
/// atlas, read once at the start.
#[derive(Resource, Clone)]
pub struct Data(pub Arc<sectors::Shared>);

/// The game to load when `AppState::Loading` comes.
#[derive(Resource, Clone, Default)]
pub struct Request(pub NewGame);

/// The game that the command line asked for, which every game that the menus start begins from
/// (`choice`): a load leaves its own game in the [`Request`], its hero's sector among it, and a
/// new game chosen after it started where the loaded hero had stood (#2712).
#[derive(Resource, Clone, Default)]
pub struct Launch(pub NewGame);

/// The command line's option about how a game shows (`--zoom`), which holds for every game of the
/// run that a `new-game` starts, unless its own line sets it (#831).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Shows {
    zoom: Option<f32>,
}

impl Shows {
    /// How `game` says its games show.
    pub fn of(game: &NewGame) -> Self {
        Self { zoom: game.zoom }
    }

    /// `game` with what it leaves unset taken from these.
    pub fn fill(self, mut game: NewGame) -> NewGame {
        game.zoom = game.zoom.or(self.zoom);
        game
    }
}

/// The process ends, failing, when its game does not load: a game that the command line named,
/// for a run that has nothing else to do (a screenshot, a benchmark).
#[derive(Resource)]
pub struct QuitOnFailure;

/// The camera's zoom at a game's start.
#[derive(Resource)]
struct Zoom(f32);

/// A game as loaded off the main thread.
struct Loaded {
    tree: String,
    at: (u32, u32),
    /// The first sector built, none in a bare game.
    first: Option<sectors::Built>,
    heights: terrain::Heights,
    hero: hero::Hero,
    footsteps: sound::Footsteps,
    npcs: npcs::Npcs,
    scripts: scripts::Started,
    clock: daynight::Clock,
    hero_light: daynight::HeroLight,
    daemon: ai::Daemon,
    texts: lines::Texts,
    difficulty: Difficulty,
    rules: fight::Rules,
    arts: arts::HeroArts,
    forms: Option<forms::Forms>,
    arsenal: Option<arsenal::Arsenal>,
    zoom: f32,
    music: music::Music,
    backpack: crate::pickup::Starting,
    sets: crate::sets::Starting,
    maker: arsenal::Maker,
}

/// The record of creature `id` in `Creature.pak`: the hero's speeds (see `hero::Hero`) and the
/// values of its fight.
pub fn record(tables: &Tables, id: u32) -> Result<opensacred_data::tables::Creature> {
    tables
        .creatures()?
        .iter()
        .find(|c| c.id == id)
        .cloned()
        .ok_or_else(|| {
            anyhow!(
                "no creature {id} in {}",
                tables.path(opensacred_data::tables::CREATURES).display()
            )
        })
}

/// The types of the creatures, the `items.pak` slots of the categories 2, 3 and 32 (`0x426610`).
fn creature_types(tables: &Tables) -> Result<std::collections::HashSet<u32>> {
    Ok(tables
        .items()?
        .iter()
        .filter(|item| matches!(item.category(), 2 | 3 | 32))
        .map(|item| item.slot)
        .collect())
}

/// The template of the hero of `class` (`heroes.ron`, docs/02 §9): the items it wears and holds
/// at the start and its combat arts; none where the index or the class's template is lacking
/// (docs/decisions/interface.md, "A new game's hero of its class's template").
fn template(tables: &Tables, class: Class) -> Option<opensacred_data::heroes::HeroEntry> {
    tables
        .heroes()
        .ok()?
        .heroes
        .iter()
        .find(|hero| hero.class == class.creature())
        .cloned()
}

/// Loads the game `game` would start, of the seed `seed`: the hero at its start, the first sector
/// built, the start script's NPCs and objects, the footsteps, the music; of a loaded save, its
/// scripts and what their play placed in place of the start's (`resume`, #1958), and what its
/// sectors kept of their creatures (#1959); of a bare game ([`NewGame::bare`]), no script, no
/// sector and no music, the hero at the middle cell of a place clear of the sectors.
fn load(
    shared: &sectors::Shared,
    sound: &opensacred_data::sound::Sound,
    (game, seed): (&NewGame, crate::seed::Game),
    speed: f32,
    resume: Option<(crate::saves::Scripts, npcs::Creatures)>,
    quest_bits: Option<opensacred_rules::quests::QuestBits>,
) -> Result<Loaded> {
    let assets = &shared.assets;
    let tables = &shared.tables;
    let class = game.class.unwrap_or_default();
    let tree = game.tree.clone().unwrap_or_else(|| class.tree().into());
    // The tree's start script and its sectors' and regions' functions, run in Luau (#726, #585),
    // each region's by the areas of the world's sectors.
    let areas: std::collections::HashMap<(u32, u32), u8> = shared
        .world
        .sectors
        .iter()
        .map(|entry| ((entry.x, entry.y), entry.area))
        .collect();
    let ran = if game.bare {
        scripts::bare(
            assets,
            (&tree, difficulty_index(game)),
            creature_types(tables)?,
            seed,
        )
    } else {
        scripts::run(
            assets,
            (&tree, difficulty_index(game)),
            |at| areas.get(&at).copied(),
            creature_types(tables)?,
            seed,
            quest_bits,
        )?
    };
    let scripts::Ran {
        tree: scripts,
        mut started,
    } = ran;
    // A loaded save's start, of its seed, made the saved game's tree and placements again; its
    // scripts take the save's state, and its placements the play's changes (`Npcs::resume`) and
    // its sectors' creatures (`Npcs::remember`).
    let (resume, creatures) = resume.unzip();
    let (resumed, played) = resume.map(|resume| (resume.scripts, resume.npcs)).unzip();
    if let Some(saved) = resumed {
        started.resume(saved);
    }
    let side = u32::try_from(opensacred_data::world::SIDE)?;
    // A bare game's middle cell of a place clear of the sectors, else the sector given, at its
    // centre, or the start script's start cell.
    let start = if game.bare {
        let (x, y) = sectors::free_place(&shared.world)
            .ok_or_else(|| anyhow!("no place of the grid stands clear of the sectors"))?;
        Ok((x * side + side / 2, y * side + side / 2))
    } else {
        match game.sector {
            Some(sector) => Err(sector),
            None => match npcs::start_position(&scripts) {
                Some((cell, _)) => Ok(cell),
                None => Err((50, 39)),
            },
        }
    };
    // The start's floor, where the start script's `StartPosition` names one (#1017).
    let floor = game
        .sector
        .is_none()
        .then(|| npcs::start_position(&scripts).and_then(|(_, floor)| floor))
        .flatten();
    let at = match start {
        Ok((x, y)) => (x / side, y / side),
        Err(sector) => sector,
    };
    let first = if game.bare {
        None
    } else {
        Some(
            sectors::build(
                shared,
                at,
                crate::parallel::Spread::Wide,
                &terrain::Decoded::default(),
            )?
            .ok_or_else(|| anyhow!("no sector at {},{}", at.0, at.1))?,
        )
    };
    let mut heights = terrain::Heights::default();
    if let Some(first) = &first {
        heights.add(&first.sector);
    }
    let center = match start {
        Ok((x, y)) => {
            let mut position = iso::ground(x as f32 + 0.5, y as f32 + 0.5);
            position.y = heights
                .standing(position.x, position.z, None)
                .unwrap_or(0.0);
            position
        }
        // A sector given, which a bare game never is, was built above.
        Err(_) => first
            .as_ref()
            .map_or(Vec3::ZERO, |first| terrain::start(&first.sector)),
    };
    // The hero's template's items (#486): their values in its fight, the class of those in its
    // hands, by which it picks its clips, and their models (#488).
    let template = template(tables, class);
    let backpack = crate::pickup::Starting(
        template
            .as_ref()
            .map(|hero| hero.backpack.clone())
            .unwrap_or_default(),
    );
    let worn = template
        .as_ref()
        .map(|hero| hero.worn.clone())
        .unwrap_or_default();
    // The Seraphim's 1018 puts an item of its own in her hand (#754).
    let seraphim = class == Class::Seraphim && game.hero.is_none();
    let items: Vec<u32> = worn
        .iter()
        .map(|worn| worn.item)
        .chain(seraphim.then_some(opensacred_rules::arts::BFG_ITEM))
        .collect();
    let difficulty = game.difficulty.unwrap_or_default();
    let texts = lines::Texts::read(assets);
    let mut npcs = npcs::Npcs::read(
        shared,
        (&scripts, &started.loaded_places(), started.index()),
        &items,
        (difficulty, seed, &texts),
    )?;
    if let Some(saved) = played {
        npcs.resume(saved, |at| areas.get(&at).copied());
    }
    if let Some(creatures) = creatures {
        npcs.remember(creatures);
    }
    let holding = fight::Holding(npcs.hero_holds(&worn));
    // Its first weapon set, the template's items in its hands (#1347).
    let sets = crate::sets::Starting(
        npcs.hero_hands(&worn)
            .map(|item| item.and_then(|item| worn.iter().find(|worn| worn.item == item).cloned())),
    );
    let (held_class, held) = npcs.hero_gear(&worn);
    bevy::log::debug!("game: the hero holds {held:?}, of the class {held_class}");
    let (grn, presets, footsteps) = class.preset();
    let [idle, walk, run] = presets;
    let model = match &game.hero {
        Some(model) => model.clone(),
        None => npcs::model_files(assets)?
            .remove(grn)
            .ok_or_else(|| anyhow!("no model {grn} in {}", assets.display()))?,
    };
    let profile = game.footsteps.clone().unwrap_or_else(|| footsteps.into());
    let hits = npcs::hit_fractions(tables);
    let points = npcs::hit_points(tables);
    let mut clips = clips_of(
        assets,
        &model,
        [idle, walk, run],
        (class.creature(), held_class, holding.0.gun),
        &hits,
        &points,
    );
    for (clip, chosen) in clips
        .moving
        .iter_mut()
        .zip([&game.idle, &game.walk, &game.run])
    {
        if let Some(chosen) = chosen {
            clip.clone_from(chosen);
        }
    }
    let [idle, walk, run] = clips.moving.clone();
    let footsteps = sound::Footsteps::read(tables, [&walk, &run], &profile, sound)?;
    // The balance's values of the fight under the hero's table, and the hero's own by its type's
    // record and its template's items (#486).
    let balance = tables.balance().ok();
    let rules = fight::Rules::at(balance, tables.hero()?, difficulty);
    let record = record(tables, game.creature.unwrap_or(class.creature()))?;
    // The Vampiress's other form, her night's (#758).
    let forms = (class == Class::Vampiress && game.hero.is_none())
        .then(|| {
            let base = fight::Base::of(&record);
            let night = forms::Form::night(shared, &hits, &points, &base)?;
            let steps = sound::Footsteps::read(
                tables,
                [&night.clips.moving[1], &night.clips.moving[2]],
                &profile,
                sound,
            )?;
            let day = forms::Form {
                creature: class.creature(),
                model: model.clone(),
                clips: clips.clone(),
                base,
                speeds: record.speed,
                size: opensacred_rules::minds::size(class.creature(), held_class != 0),
                armed: true,
            };
            anyhow::Ok(forms::Forms::new(day, night, steps))
        })
        .transpose()?;
    // The arms that the heroes' arts change (`arsenal`).
    let kind = class.creature();
    let arms = |worn: &[opensacred_data::heroes::Worn], clips| {
        let (held_class, held) = npcs.hero_gear(worn);
        arsenal::Arms {
            form: forms::Form {
                creature: kind,
                model: model.clone(),
                clips,
                base: fight::Base::of(&record),
                speeds: record.speed,
                size: opensacred_rules::minds::size(kind, held_class != 0),
                armed: true,
            },
            held,
            holds: npcs.hero_holds(worn),
            armed: npcs.hero_armed(worn),
            blade: npcs.hero_blade(worn),
        }
    };
    // The Seraphim's own arms and those of her 1018's effect: her template's items but those in
    // her hands, and the item 3809 in her right hand, a fixed item of its record's values (#754).
    let bfg = seraphim
        .then(|| {
            let words = tables
                .weapons()?
                .iter()
                .find(|weapon| weapon.id == opensacred_rules::arts::BFG_ITEM)
                .map(|weapon| weapon.words_84.clone())
                .ok_or_else(|| anyhow!("no weapon {}", opensacred_rules::arts::BFG_ITEM))?;
            let mut bearing = npcs.hero_put_away(&worn);
            bearing.push(opensacred_data::heroes::Worn {
                id: 0,
                item: opensacred_rules::arts::BFG_ITEM,
                words,
                socketed: Vec::new(),
                name: 0,
                half: None,
            });
            let (class_borne, _) = npcs.hero_gear(&bearing);
            let gun = npcs.hero_holds(&bearing).gun;
            let borne = clips_of(
                assets,
                &model,
                presets,
                (kind, class_borne, gun),
                &hits,
                &points,
            );
            anyhow::Ok(arms(&bearing, borne))
        })
        .transpose()?;
    // Her arms of empty hands, those of her 1019's effect: her template's items but those in her
    // hands (#2211).
    let bolts = seraphim.then(|| {
        let bare = npcs.hero_put_away(&worn);
        let (class_bare, _) = npcs.hero_gear(&bare);
        let gun = npcs.hero_holds(&bare).gun;
        let clips = clips_of(
            assets,
            &model,
            presets,
            (kind, class_bare, gun),
            &hits,
            &points,
        );
        arms(&bare, clips)
    });
    let arsenal = (bfg.is_some() || bolts.is_some()).then(|| {
        let mut arsenal = arsenal::Arsenal::new(arms(&worn, clips.clone()));
        if let Some(bfg) = bfg {
            arsenal = arsenal.with_bfg(bfg);
        }
        if let Some(bolts) = bolts {
            arsenal = arsenal.with_bolts(bolts);
        }
        arsenal
    });
    // What makes its arms anew as its hands' items change, a weapon set chosen (#1348).
    let maker = arsenal::Maker {
        assets: assets.to_path_buf(),
        model: model.clone(),
        presets,
        kind,
        record: record.clone(),
        hits: hits.clone(),
        points: points.clone(),
        worn: npcs.hero_put_away(&worn),
        words: tables
            .weapons()?
            .iter()
            .map(|weapon| (weapon.id, weapon.words_84.clone()))
            .collect(),
    };
    let mut hero = hero::Hero::new(model, [idle, walk, run], center);
    // Initial facing from the hero type's `items.pak +0x57` (`0x5FB530`, `0x5FB726`;
    // docs/re/drawing.md, "The models' turn").
    hero.heading = tables
        .items()?
        .iter()
        .find(|item| item.slot == record.id)
        .map_or(90.0, opensacred_data::tables::Item::angle);
    hero.floor = floor;
    hero.stance = clips.stance;
    hero.attacks = clips.attacks;
    hero.attacks_stand_in = clips.attacks_stand_in;
    hero.bolts = clips.bolts;
    hero.arts = clips.arts;
    hero.size = opensacred_rules::minds::size(class.creature(), held_class != 0);
    hero.creature = class.creature();
    hero.armed = npcs.hero_armed(&worn);
    hero.blade = npcs.hero_blade(&worn);
    hero.held = held;
    let base = fight::Base::hero(&record, rules.skills());
    let skills = fight::hero_skills(&base, fight::HERO_LEVEL, &holding.0);
    // Its template's combat arts not marked new to the spells page, with their records' times
    // shortened by its skills (#506, #507).
    let arts = arts::HeroArts::new_game(
        tables,
        class.creature(),
        template.as_ref().map_or(&[][..], |hero| &hero.arts),
        skills.clone(),
        balance,
    );
    bevy::log::debug!("game: the hero's arts {:?}", arts.lines());
    let values = fight::combat(&base, fight::HERO_LEVEL, holding.0.clone(), &skills, &rules);
    bevy::log::debug!(
        "game: the hero holds and wears {} items: attack {:.2}, defence {:.2}, damage {:?}, \
         resistances {:?}, attack speed {}",
        worn.len(),
        values.attack,
        values.defence,
        values.damage,
        values.resistance,
        values.speed
    );
    // Its walk and run, and their clips' rate, by its pace (`0x4F75F0`, #599; kept as floats,
    // docs/decisions/movement.md, "Walk and run speeds kept as floats").
    hero.set_gait_fallbacks(clips.gait_fallbacks);
    hero.set_speeds(
        record.speed,
        speed,
        values.pace_factor_for(base.id, &[], &rules),
    );
    hero.combat = Some(fight::Combat(values));
    // Full, with its items' bonuses to the attributes (#1365), as a new creature starts.
    let most = fight::hero_health_held(&base, fight::HERO_LEVEL, &holding.0, &skills, &rules);
    hero.vitals = Some((
        fight::Health {
            current: most,
            most,
            level: fight::HERO_LEVEL,
        },
        fight::Regenerates::new(fight::regeneration(
            &base,
            fight::HERO_LEVEL,
            &skills,
            &rules,
        )),
        base,
        holding,
    ));
    hero.dying = clips.dying;
    hero.pickup = clips.pickup;
    hero.riding = clips.riding;
    hero.riding_attack = clips.riding_attack;
    hero.knocked = clips.knocked;
    hero.defend = clips.defend;
    hero.hit = clips.hit;
    hero.talk = clips.talk;
    hero.soaring = clips.soaring;
    if game.walking {
        hero.walking = true;
        hero.gait = hero::Gait::Walk;
    }
    hero.target = game.target.map(|(dx, dy)| center + iso::ground(dx, dy));
    let music = if game.bare {
        music::Music::silent()
    } else {
        music::Music::new(&shared.world, sound)
    };
    Ok(Loaded {
        npcs,
        scripts: started,
        tree,
        at,
        first,
        heights,
        hero,
        footsteps,
        clock: game.time.clone().unwrap_or_default(),
        hero_light: daynight::HeroLight {
            doubled: class == Class::WoodElf,
        },
        daemon: ai::Daemon(class == Class::Daemon),
        texts,
        difficulty: Difficulty(difficulty),
        rules,
        arts,
        forms,
        arsenal,
        zoom: game.zoom.unwrap_or(1.0),
        music,
        backpack,
        sets,
        maker,
    })
}

/// The clips of the model `model` of a hero of type `kind` holding what is of `class`, a gun in
/// its hand or not (`gun`): its idle, walk and run by the model's slots (`0x5467A0`), the
/// `presets` where the slots cannot be read; its fight stance and its attacks, with the fractions
/// of each at which they hit (`hits`); its dying clips, the slots 173 and 174, and 168 on
/// horseback; the clips of its arts' actions with their hit points (`points`, #509), by the class
/// that the Dwarf's executor reads, a musket's kept
/// (`opensacred_rules::arts::executors_class`, #3961); and its pick-up, the slot 172 (#1219).
pub fn clips_of(
    assets: &Path,
    model: &str,
    presets: [&str; 3],
    (kind, class, gun): (u32, u8, bool),
    hits: &std::collections::HashMap<String, [f32; 2]>,
    points: &std::collections::HashMap<String, Vec<f32>>,
) -> forms::Clips {
    let slots = motions::Slots::read(&assets.join(model)).ok();
    clips_of_slots(slots.as_ref(), presets, (kind, class, gun), hits, points)
}

/// Pure helper backing [`clips_of`]: builds [`forms::Clips`] (including `0x5467A0` walk/run gait
/// fallbacks) directly from parsed `slots`.
pub(crate) fn clips_of_slots(
    slots: Option<&motions::Slots>,
    presets: [&str; 3],
    (kind, class, gun): (u32, u8, bool),
    hits: &std::collections::HashMap<String, [f32; 2]>,
    points: &std::collections::HashMap<String, Vec<f32>>,
) -> forms::Clips {
    let gait_fallbacks = slots.map_or([false; 2], |slots| {
        [
            slots
                .clip(motions::Action::Walk, class)
                .is_some_and(|(_, gait)| gait == motions::Action::Run),
            slots
                .clip(motions::Action::Run, class)
                .is_some_and(|(_, gait)| gait == motions::Action::Walk),
        ]
    });
    let moving = [
        motions::Action::Stand,
        motions::Action::Walk,
        motions::Action::Run,
    ]
    .into_iter()
    .zip(presets)
    .map(|(action, preset)| {
        slots
            .and_then(|slots| slots.clip(action, class))
            .map_or_else(|| preset.to_owned(), |(name, _)| name.to_owned())
    })
    .collect::<Vec<_>>();
    let mut stance = slots.and_then(|slots| slots.stance(class).map(str::to_owned));
    let mut moving = moving;
    // The heroes' own standing cases, where the model has their clips (`0x5467A0` from
    // `0x546971`, #3891, #3892): the Gladiator's stance with the class 2, the Vampiress's day's
    // idle with the classes 1 and 2 and her bare hands' stance.
    if let Some(slots) = slots {
        match motions::own_stance(kind, class) {
            Some(motions::OwnStance::Slot(slot)) => {
                if let Some(name) = slots.slot(slot) {
                    stance = Some(name.to_owned());
                }
            }
            Some(motions::OwnStance::Stand) => {
                stance = None;
            }
            None => {}
        }
        match motions::own_idle(kind, class) {
            Some(motions::OwnIdle::Stance) => {
                if let Some(name) = &stance {
                    moving[0].clone_from(name);
                }
            }
            Some(motions::OwnIdle::Slot(slot)) => {
                if let Some(name) = slots.slot(slot) {
                    name.clone_into(&mut moving[0]);
                }
            }
            None => {}
        }
    }
    let arts = making::clips(
        kind,
        opensacred_rules::arts::executors_class(class, gun),
        slots,
        points,
    );
    // The dying clips, and the death on horseback where the model has it (docs/re/horses.md,
    // "Getting off and being thrown off").
    let dying = slots
        .map(|slots| {
            let mut dying = crate::npcs::dying_names(slots);
            let death = opensacred_rules::horses::DEATH;
            dying.extend(slots.slot(death).map(|name| (death, name.to_owned())));
            dying
        })
        .unwrap_or_default();
    let pickup = slots.and_then(|slots| slots.pickup().map(str::to_owned));
    // The rider's mount, ride and dismount (`opensacred_rules::horses`, #2299).
    let riding = slots
        .map(|slots| {
            use opensacred_rules::horses;
            let named =
                |slot: Option<u16>| slot.and_then(|slot| slots.slot(slot)).map(str::to_owned);
            [
                named(Some(horses::MOUNT)),
                named(horses::ride_slot(|slot| slots.slot(slot).is_some())),
                named(Some(horses::DISMOUNT)),
            ]
        })
        .unwrap_or_default();
    let with_fractions = |name: String| {
        let fractions = hits
            .get(&name.to_ascii_uppercase())
            .copied()
            .unwrap_or_default();
        (name, fractions)
    };
    // The shots of the bolts on foot (`0x4DCB80`; mounted 169, which no rider reaches, her
    // bolts' effects ending as she mounts, `riding::unbolt`).
    let bolts = BOLTS.map(|bolt| {
        slots
            .and_then(|slots| slots.slot(bolt.slot()))
            .map(|name| with_fractions(name.to_owned()))
    });
    // The rider's strike from the saddle (#2302).
    let riding_attack = slots
        .and_then(|slots| slots.riding_attack(class))
        .map(|name| with_fractions(name.to_owned()));
    // The fall of a hero knocked down (#2311).
    let knocked = slots
        .and_then(|slots| slots.slot(opensacred_rules::fight::KNOCKED_DOWN_SLOT))
        .map(str::to_owned);
    // The defending clip under Shift (`0x5467A0(5)`, #3392; docs/decisions/fight.md, "Hero Shift
    // defence requires a defending slot (53–65)").
    let defend = slots.and_then(|slots| {
        slots
            .defend_slot(class)
            .and_then(|slot| slots.slot(slot))
            .map(str::to_owned)
    });
    // The hit clip laid over the clip in play (#3637).
    let hit = slots
        .and_then(|slots| slots.slot(opensacred_rules::arts::HIT_CLIP))
        .map(str::to_owned);
    // The talk clip, slot 177 (`*_TALK_A`, `0x52AB70`).
    let talk = slots.and_then(|slots| slots.talk().map(str::to_owned));
    // The Daemon's clips in the form of 1094, the hero's of the type 9, where the model has all
    // three (#3887).
    let soaring = slots
        .filter(|_| kind == Class::Daemon.creature())
        .and_then(|slots| {
            let formed = opensacred_rules::arts::formed_slots(class);
            let named = |slot: u16| slots.slot(slot).map(str::to_owned);
            Some(forms::Soaring {
                stand: named(formed.stand)?,
                moving: named(formed.moving)?,
                strike: with_fractions(named(formed.strike)?),
            })
        });
    // A stand-in for a slot that the model lacks strikes at the fractions of the motions' record
    // 0, as the original times it (#3921).
    let attacks = slots
        .map(|slots| slots.hero_attacks(class))
        .unwrap_or_default();
    let stand_in = attacks.stand_in;
    let attacks = attacks
        .clips
        .into_iter()
        .map(|name| {
            if stand_in {
                let lacking = with_fractions(motions::LACKING.to_owned()).1;
                (name, lacking)
            } else {
                with_fractions(name)
            }
        })
        .collect();
    forms::Clips {
        moving: [moving[0].clone(), moving[1].clone(), moving[2].clone()],
        gait_fallbacks,
        stance,
        attacks,
        attacks_stand_in: stand_in,
        bolts,
        arts,
        dying,
        pickup,
        riding,
        riding_attack,
        knocked,
        defend,
        hit,
        talk,
        soaring,
    }
}

/// The bolts whose shots' clips on foot the hero's clips hold, the railgun's and the BFG's
/// (`0x4DCB80`).
const BOLTS: [opensacred_rules::arts::Bolt; 2] = [
    opensacred_rules::arts::Bolt::Railgun,
    opensacred_rules::arts::Bolt::Bfg,
];

/// The game loading.
#[derive(Resource)]
struct Pending(Task<Result<Loaded>>);

/// The original's interface font (`opensacred-convert ui`).
pub const FONT: &str = "ui/fonts/antqs__.ttf";
/// The interface's gold, in the frame's sRGB values (`hud`).
pub const GOLD: Color = Color::linear_rgb(0.86, 0.74, 0.45);

/// The original's loading screen (`opensacred-convert ui`), 1024 × 768, relative to the asset
/// directory, if it was converted.
#[derive(Resource)]
pub struct LoadingScreen(pub Option<String>);

impl LoadingScreen {
    /// The first of the original's two loading screens of Ancaria (`loading0`, `loading1`).
    pub fn find(assets: &Path) -> Self {
        let file = "ui/screens/loading0.ktx2";
        Self(files::exists(assets.join(file)).then(|| file.into()))
    }
}

/// Starts loading the requested game, behind the original's loading screen, or a word where
/// there is none; the game's seed the run's, the count of its games before it mixed in
/// (`seed::Game`), a loaded save's its own, with its scripts (`saves::Resume`, #1958).
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system takes its resources as arguments"
)]
fn begin(
    mut commands: Commands,
    request: Res<Request>,
    resume: Option<Res<crate::saves::Resume>>,
    settings: Option<Res<crate::settings::SettingsFile>>,
    data: Res<Data>,
    index: Res<sound::Index>,
    speed: Res<hero::GameSpeed>,
    screen: Res<LoadingScreen>,
    assets: Res<AssetServer>,
    mut games: Local<u64>,
) {
    let (shared, sound) = (Arc::clone(&data.0), Arc::clone(&index.0));
    // The hero of the heroes' folder of the slot `NewGame::chosen`, whose character the game's
    // hero takes as it stands (`saves::Chosen`, #2552, #4193).
    match request.0.chosen {
        Some(slot) => commands.insert_resource(crate::saves::Chosen(slot)),
        None => commands.remove_resource::<crate::saves::Chosen>(),
    }
    let (game, speed) = (request.0.clone(), speed.0);
    // Pre-read an imported hero's quest bits when its file is already on disk so `StartCode`
    // sees them (`0x60DB60` → `0x6058A0` before `0x46F9B0`; docs/re/underworld.md, "The engine's
    // start").
    let quest_bits = game.chosen.and_then(|slot| {
        let dir = crate::exports::directory_of(settings.as_deref())?;
        let hero = crate::exports::read(&crate::exports::file(&dir, slot)).ok()?;
        let class = game.class.unwrap_or_default();
        (hero.class == class).then_some(hero.quest_bits)
    });
    let resume = resume.map(|resume| (resume.0.clone(), resume.1.clone()));
    commands.remove_resource::<crate::saves::Resume>();
    let seed = resume.as_ref().map_or_else(
        || crate::seed::Game::of(*games),
        |(scripts, _)| crate::seed::Game(scripts.seed),
    );
    *games += 1;
    commands.insert_resource(seed);
    let task = AsyncComputeTaskPool::get()
        .spawn(async move { load(&shared, &sound, (&game, seed), speed, resume, quest_bits) });
    commands.insert_resource(Pending(task));
    let mut root = commands.spawn((
        DespawnOnExit(AppState::Loading),
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
    ));
    match &screen.0 {
        // The original's screen, as high as the window (`hud`).
        Some(file) => root.with_child((
            ImageNode::new(crate::hud::image(&assets, file.clone())),
            Node {
                width: Val::Px(1024.0),
                height: Val::Px(768.0),
                ..default()
            },
        )),
        None => root.with_child((
            Text::new("Loading"),
            TextFont {
                font: assets.load_tracked(FONT).into(),
                font_size: FontSize::Px(32.0),
                ..default()
            },
            TextColor(GOLD),
        )),
    };
}

/// Puts the loaded game in place and plays it, or logs why it did not load.
fn finish(
    mut commands: Commands,
    pending: Option<ResMut<Pending>>,
    data: Res<Data>,
    quit: Option<Res<QuitOnFailure>>,
    mut next: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(mut pending) = pending else {
        return;
    };
    let Some(result) = check_ready(&mut pending.0) else {
        return;
    };
    commands.remove_resource::<Pending>();
    let loaded = match result {
        Ok(loaded) => loaded,
        Err(e) => {
            error!("the game did not load: {e:#}");
            if quit.is_some() {
                exit.write(AppExit::error());
            } else {
                next.set(AppState::Menu);
            }
            return;
        }
    };
    let (npcs, objects, closed) = loaded.npcs.counts();
    info!(
        "{}: {npcs} NPCs and {objects} objects at the start, {closed} cells of closed triggers",
        loaded.tree
    );
    commands.insert_resource(match loaded.first {
        Some(first) => sectors::Streamer::new(Arc::clone(&data.0), loaded.at, first),
        None => sectors::Streamer::empty(Arc::clone(&data.0)),
    });
    commands.insert_resource(loaded.heights);
    commands.insert_resource(loaded.hero);
    commands.insert_resource(loaded.footsteps);
    commands.insert_resource(loaded.npcs);
    commands.insert_resource(loaded.scripts);
    commands.insert_resource(loaded.clock);
    commands.insert_resource(loaded.hero_light);
    commands.insert_resource(loaded.daemon);
    commands.insert_resource(loaded.texts);
    commands.insert_resource(loaded.difficulty);
    commands.insert_resource(loaded.rules);
    commands.insert_resource(loaded.arts);
    match loaded.forms {
        Some(forms) => commands.insert_resource(forms),
        None => commands.remove_resource::<forms::Forms>(),
    }
    match loaded.arsenal {
        Some(arsenal) => commands.insert_resource(arsenal),
        None => commands.remove_resource::<arsenal::Arsenal>(),
    }
    commands.insert_resource(Zoom(loaded.zoom));
    commands.insert_resource(loaded.backpack);
    commands.insert_resource(loaded.sets);
    commands.insert_resource(loaded.maker);
    commands.insert_resource(loaded.music);
    commands.insert_resource(atmosphere::Atmosphere::default());
    next.set(AppState::InGame);
}

/// The interface fonts kept alive for the run so Bevy's asset server never drops and re-parses
/// them when the last text node holding a handle despawns.
#[derive(Resource)]
struct KeptFonts {
    /// Strong handles to the converted interface fonts that exist in the assets.
    _handles: Vec<Handle<Font>>,
}

/// Loads the interface fonts that `exists` finds so [`KeptFonts`] holds a strong handle to each
/// for the process's run.
fn keep_fonts(assets: &AssetServer, exists: impl Fn(&str) -> bool) -> KeptFonts {
    KeptFonts {
        _handles: [FONT, crate::menu::MENU_FONT]
            .into_iter()
            .filter(|path| exists(path))
            .map(|path| assets.load_tracked::<Font>(path))
            .collect(),
    }
}

/// The camera that every game and menu draws through, the light, and the kept interface fonts.
fn setup(mut commands: Commands, assets: Option<Res<AssetServer>>) {
    if let Some(assets) = assets {
        commands.insert_resource(keep_fonts(&assets, |path| files::exists(files::path(path))));
    }
    commands
        .spawn((iso::camera(Vec3::ZERO, 1.0), daynight::Night::default()))
        .with_child(iso::untinted());
    commands.insert_resource(GlobalAmbientLight {
        brightness: 600.0,
        ..default()
    });
    // On the world's layer and the untinted cameras' too: a view takes only the lights of its
    // layers, and the burrowing dome's lit pass, which those cameras draw, takes the world's
    // light as the original's does (#4232; docs/re/drawing.md, "The models' light").
    commands.spawn((
        DirectionalLight {
            illuminance: 4_000.0,
            ..default()
        },
        Transform::IDENTITY.looking_to(world_light(), Vec3::Y),
        bevy::camera::visibility::RenderLayers::from_layers(&[0, iso::UNTINTED]),
    ));
}

/// The way the world's light travels (`cWorldView_ctor`, `0x624825`; docs/re/drawing.md, "The
/// models' light"): the original's `(1, −1, −3)/√11` in its models' frame, a unit right on the
/// screen, back from the viewer along the ground and three down, so that it comes from the left,
/// from the viewer's side and from above. The screen's right is `(1, 0, −1)/√2` in the game's
/// world and the way toward the viewer along the ground `(1, 0, 1)/√2` (`iso::forward`), so it
/// travels along `(0, −3, −√2)`.
fn world_light() -> Vec3 {
    let right = Vec3::new(1.0, 0.0, -1.0) * std::f32::consts::FRAC_1_SQRT_2;
    let toward = Vec3::new(1.0, 0.0, 1.0) * std::f32::consts::FRAC_1_SQRT_2;
    (right - toward - 3.0 * Vec3::Y).normalize()
}

/// Looks at the hero at the game's zoom.
fn place_camera(
    hero: Res<hero::Hero>,
    zoom: Res<Zoom>,
    camera: Single<(&mut Transform, &mut Projection), crate::iso::Eye>,
) {
    let (mut transform, mut projection) = camera.into_inner();
    *transform = iso::view_of(hero.position);
    if let Projection::Orthographic(ortho) = &mut *projection {
        ortho.scale = zoom.0.clamp(*iso::ZOOM.start(), *iso::ZOOM.end());
    }
}

/// Takes back the resources of the game left; the modules despawn what they spawned.
fn leave(mut commands: Commands) {
    commands.remove_resource::<sectors::Streamer>();
    commands.remove_resource::<terrain::Heights>();
    commands.remove_resource::<hero::Hero>();
    commands.remove_resource::<sound::Footsteps>();
    commands.remove_resource::<npcs::Npcs>();
    commands.remove_resource::<daynight::Clock>();
    commands.remove_resource::<daynight::HeroLight>();
    commands.remove_resource::<Zoom>();
    commands.remove_resource::<music::Music>();
    commands.remove_resource::<atmosphere::Atmosphere>();
}

/// What is placed in the world but the camera and the light, which stay for every game.
type Placed = (
    With<GlobalTransform>,
    Without<Camera>,
    Without<DirectionalLight>,
);

/// Warns of what a game left behind.
fn leftovers(placed: Query<(), Placed>) {
    let count = placed.iter().count();
    if count > 0 {
        warn!("the game left {count} entities in the world");
    }
}

/// The states, the loading of a game, the camera and the light.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>()
            .init_resource::<Request>()
            .init_resource::<Launch>()
            .init_resource::<Shows>()
            .add_systems(Startup, setup)
            .add_systems(OnEnter(AppState::Loading), (leftovers, begin))
            .add_systems(
                Update,
                finish
                    .run_if(in_state(AppState::Loading))
                    .in_set(crate::fixed_step::Builds),
            )
            .add_systems(OnEnter(AppState::InGame), place_camera)
            .add_systems(OnExit(AppState::InGame), leave.after(sectors::leave))
            .add_systems(OnEnter(AppState::Menu), leftovers)
            .hold_steps("a game loading", in_state(AppState::Loading));
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::*;

    #[derive(Parser)]
    struct Line {
        #[command(flatten)]
        game: NewGame,
    }

    #[test]
    fn the_worlds_light_comes_from_the_left_the_viewers_side_and_above() {
        let light = world_light();
        assert!(
            (light - Vec3::new(0.0, -3.0, -std::f32::consts::SQRT_2).normalize()).length() < 1e-6
        );
        // Toward it: 0.30 to the screen's left, 0.30 toward the viewer along the ground, 0.90 up.
        let from = -light;
        let forward = crate::iso::forward();
        let right = forward.cross(Vec3::Y).normalize();
        let toward = -Vec3::new(forward.x, 0.0, forward.z).normalize();
        let eleven = 11.0_f32.sqrt();
        assert!((from.dot(right) + 1.0 / eleven).abs() < 1e-5);
        assert!((from.dot(toward) - 1.0 / eleven).abs() < 1e-5);
        assert!((from.y - 3.0 / eleven).abs() < 1e-5);
        // On the screen it comes out of it, toward the camera.
        assert!(from.dot(-forward) > 0.6);
    }

    #[test]
    fn a_games_options_parse_and_leave_the_defaults_unset() {
        let parse = |args: &[&str]| Line::parse_from(["game"].iter().chain(args)).game;
        let none = parse(&[]);
        assert_eq!(
            (none.class, none.zoom, none.creature, none.time.is_none()),
            (None, None, None, true)
        );
        let game = parse(&[
            "--class",
            "wood-elf",
            "--walking",
            "--creature",
            "7",
            "--target",
            "-3,4",
            "--sector",
            "50,39",
        ]);
        assert_eq!(game.class, Some(Class::WoodElf));
        assert!(game.walking);
        assert_eq!(game.creature, Some(7));
        assert_eq!(game.target, Some((-3.0, 4.0)));
        assert_eq!(game.sector, Some((50, 39)));
    }

    #[test]
    fn each_class_is_a_heroes_type_of_its_own() {
        use clap::ValueEnum;
        let types: Vec<u32> = Class::value_variants()
            .iter()
            .map(|c| c.creature())
            .collect();
        // The templates' types (docs/02 §6.2).
        assert!(types.iter().all(|t| [1, 2, 3, 4, 5, 6, 8, 9].contains(t)));
        let mut unique = types.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), types.len());
        assert_eq!(Class::Daemon.creature(), 9);
    }

    #[test]
    fn a_game_is_named_by_its_options_but_how_it_shows_and_what_the_choice_of_the_hero_takes() {
        let parse = |args: &[&str]| Line::parse_from(["game"].iter().chain(args)).game;
        assert!(!parse(&[]).named());
        assert!(!parse(&["--zoom", "1.5"]).named());
        // The name, the difficulty and a chosen hero's slot alone lead to the menu, whose
        // choice of the hero sets them again.
        assert!(!parse(&["--name", "Ann", "--difficulty", "gold"]).named());
        assert!(!parse(&["--chosen", "6"]).named());
        assert!(parse(&["--class", "dwarf"]).named());
        assert!(parse(&["--sector", "50,39"]).named());
        assert!(parse(&["--time", "20:00"]).named());
        assert!(parse(&["--walking"]).named());
    }

    #[test]
    fn a_games_line_keeps_how_it_shows_unless_it_sets_it() {
        let parse = |args: &[&str]| Line::parse_from(["game"].iter().chain(args)).game;
        let shows = Shows::of(&parse(&["--zoom", "1.5"]));
        let game = shows.fill(parse(&["--class", "mage"]));
        assert_eq!(game.zoom, Some(1.5));
        assert_eq!(game.class, Some(Class::Mage));
        assert_eq!(shows.fill(parse(&["--zoom", "0.5"])).zoom, Some(0.5));
        let game = Shows::default().fill(parse(&["--class", "mage"]));
        assert_eq!(game.zoom, None);
    }

    #[test]
    fn a_games_systems_run_only_while_it_is_played() {
        #[derive(Resource, Default)]
        struct Runs(u32);
        let mut app = App::new();
        app.add_plugins(bevy::state::app::StatesPlugin)
            .init_state::<AppState>()
            .init_resource::<Time>()
            .add_plugins(crate::frame::FramePlugin)
            .init_resource::<Runs>()
            .add_systems(
                Update,
                (|mut runs: ResMut<Runs>| runs.0 += 1).in_set(crate::frame::Step::HeroMove),
            );
        app.update();
        assert_eq!(app.world().resource::<Runs>().0, 0);
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::InGame);
        app.update();
        app.update();
        assert_eq!(app.world().resource::<Runs>().0, 2);
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Menu);
        app.update();
        app.update();
        assert_eq!(app.world().resource::<Runs>().0, 2);
    }

    #[test]
    fn kept_fonts_hold_the_interface_font_alive_when_texts_despawn() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Font>();
        let kept = keep_fonts(app.world().resource::<AssetServer>(), |path| path == FONT);
        assert_eq!(kept._handles.len(), 1);
        let id = kept._handles[0].id();
        app.insert_resource(kept);
        let floating = app
            .world()
            .resource::<AssetServer>()
            .load_tracked::<Font>(FONT);
        assert_eq!(floating.id(), id);
        drop(floating);
        // The resource's handle still keeps the font strong after the transient handle drops.
        assert_eq!(app.world().resource::<KeptFonts>()._handles[0].id(), id);
    }

    #[test]
    fn sectors_leave_runs_before_game_leave_removes_streamer() {
        #[derive(Resource, Default)]
        struct SawStreamer(bool);

        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::state::app::StatesPlugin,
        ))
        .insert_state(AppState::InGame)
        .init_resource::<SawStreamer>()
        .add_systems(
            OnExit(AppState::InGame),
            (
                sectors::leave,
                (|streamer: Option<Res<sectors::Streamer>>, mut saw: ResMut<SawStreamer>| {
                    saw.0 = streamer.is_some();
                })
                .after(sectors::leave)
                .before(leave),
                leave.after(sectors::leave),
            ),
        );
        let shared = Arc::new(sectors::Shared {
            assets: std::path::PathBuf::new(),
            world: opensacred_data::world::World {
                sectors: Vec::new(),
                sheets: Vec::new(),
                atlases: Vec::new(),
                assembled_from: Vec::new(),
            },
            sprites: opensacred_data::world::Sprites {
                sprites: Vec::new(),
            },
            tables: crate::tables::Tables::new(std::path::Path::new("")),
            shadows: None,
        });
        app.insert_resource(sectors::Streamer::empty(shared));
        app.update();
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Menu);
        app.update();
        assert!(app.world().resource::<SawStreamer>().0);
        assert!(!app.world().contains_resource::<sectors::Streamer>());
    }
}
