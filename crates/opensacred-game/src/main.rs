//! `opensacred-game`: the game on Bevy (PLAN.md §6.2), reading only the converted assets of
//! `assets/`. This file keeps the command line, the window, the resources read from the assets
//! and one line a module's plugin: each module registers its own systems, resources and observers
//! in a plugin of its own, and the steps of `frame::Step` order the systems across modules.

// The packaged Windows build opens no console window (#1495).
#![cfg_attr(all(windows, feature = "packaged"), windows_subsystem = "windows")]

mod ai;
mod ambience;
mod arrow_elements;
mod arrow_sights;
mod arrows;
mod arsenal;
mod art_burn;
mod art_slots;
mod art_sounds;
mod arts;
mod atmosphere;
mod attack;
mod backbreaker;
mod backpack;
mod banishing_runes;
mod bar;
mod bar_tips;
mod battle_fogs;
mod beacons;
mod beams;
mod belt;
mod benchmark;
mod bite_sights;
mod blacksmith;
mod blast;
mod blended;
mod blood_fountains;
mod blood_stains;
mod blow_sights;
mod bodies;
mod body_parts;
mod bolt_hands;
mod bolt_looks;
mod bolt_trails;
mod bolts;
mod bonus_list;
mod breath;
mod bubble_prisons;
mod bubble_traps;
mod buildings;
mod burning_bones;
mod burns;
mod busy_dialog;
mod butterflies;
mod carried;
mod cast_sights;
mod chain_bolts;
mod change_sparks;
mod changeling_rings;
mod choice;
mod choirs;
mod cinema;
mod combos;
mod combos_page;
mod command;
mod compass;
mod console;
mod containers;
mod control_glow;
mod controls;
mod coverage;
mod creature_arts;
mod creature_casts;
mod credits;
mod crowd;
mod cursors;
mod daemon;
mod dark_helices;
mod dark_sights;
mod dark_wards;
mod daynight;
mod debug;
mod demon_deaths;
mod demon_fires;
mod demon_forms;
mod demon_illusions;
mod doings;
mod doom_signs;
mod doors;
mod dragon_fires;
mod drawn;
mod drops;
mod dryad_ghosts;
mod dwarf_armours;
mod dwarf_berserks;
mod dwarf_burrows;
mod dwarf_fires;
mod dwarf_greeds;
mod dwarf_magics;
mod effects;
mod element_stones;
mod elf_sights;
mod equipment;
mod esc_menu;
mod events;
mod explored;
mod explosions;
mod exports;
mod fade_points;
mod fades;
mod fight;
mod files;
mod fire_skins;
mod first_start;
mod fixed_step;
mod fliers;
mod flight;
mod floops;
mod flying_skulls;
mod foe_panel;
mod follow_foe;
mod followers;
mod footprints;
mod forge;
mod forge_elements;
mod forms;
mod frame;
mod fx;
mod fx_lights;
mod fx_loops;
mod game;
mod glad_rings;
mod glad_sights;
mod glance;
mod glitter;
mod goblin_impacts;
mod gpu;
mod grenade_impacts;
mod group_looks;
mod groups;
mod gun_fires;
mod guns;
mod hard_rays;
mod healings;
mod health_rings;
mod held;
mod hell_disks;
mod hell_forces;
mod hell_gates;
mod hell_screams;
mod help;
mod help_boxes;
mod hero;
mod hero_defence;
mod hero_held;
mod hit_clips;
mod hit_sparks;
mod holding_sights;
mod holy_lights;
mod homing_fires;
mod hover;
mod hud;
mod hums;
mod hurled;
mod ice_splinters;
mod icebergs;
mod icons;
mod info_lines;
mod inventory;
mod iso;
mod item_glows;
mod item_pictures;
mod journal;
mod kerning;
mod killer_plants;
mod knock_down;
mod knockouts;
mod labels;
mod laser_fences;
mod laser_impacts;
mod lava_bursts;
mod lens_creatures;
mod level_sparks;
mod light_blades;
mod light_strikes;
mod lightning_strikes;
mod lines;
mod liquids;
mod lost_souls;
mod low_health;
mod magic_lights;
mod making;
mod marks;
mod master;
mod menu;
mod menu_sound;
mod mercenaries;
mod merchant;
mod meteors;
mod mines;
mod minimap;
mod mkv;
mod model_effects;
mod models;
mod motions;
mod movies;
mod music;
mod names;
mod npc_time;
mod npcs;
mod options;
mod opus;
mod overlay;
mod overview;
mod own_texts;
mod parallel;
mod paths;
mod pause;
mod pick;
mod pickup;
mod pictures;
mod pill_fields;
mod place_names;
mod plant_cages;
mod plant_healings;
mod points;
mod poison_rings;
mod pong;
mod portals;
mod power_auras;
mod prisons;
mod puffs;
mod purchase;
mod purgatories;
mod quest_book;
mod rank_symbols;
mod reanimations;
#[cfg(test)]
mod reference;
mod regions;
mod remarks;
#[cfg(not(target_arch = "wasm32"))]
mod remote;
mod rewards;
mod riding;
mod ripples;
mod runes;
mod save_notice;
mod save_picture;
mod saves;
mod saves_window;
mod scale;
#[cfg(test)]
mod scene_tests;
mod screenshot;
mod script_attacks;
mod script_particles;
mod scripts;
mod sectors;
mod seed;
mod sent_input;
mod sera_sights;
mod set_icon;
mod sets;
mod settings;
mod sfx;
mod shaddar_slaves;
mod shaders;
mod shadow_dots;
mod shadows;
mod sheet_pool;
mod shields;
mod shipped_heroes;
mod signposts;
mod skies;
mod skins;
mod slots;
mod soul_sparks;
mod soulcatchers;
mod souls;
mod sound;
mod sound_tap;
mod sounding;
mod sparkles;
mod speed_sights;
mod spells;
mod spells_page;
mod spider_leaps;
mod spikes;
mod spits;
mod splits;
mod srgb;
mod stables;
mod stage;
mod stargates;
mod stashes;
mod statics;
mod statistics;
mod steps;
mod stones;
mod summon_looks;
mod summonings;
mod tables;
mod talk;
mod teleports;
mod tentacles;
mod terrain;
mod terror_sprinters;
mod tooltip;
mod torches;
mod town_stash;
mod trade_frame;
mod trample;
mod trap_balls;
mod trap_landings;
mod twisters;
mod ui_layers;
mod ui_tree;
mod undead;
mod under_cursor;
mod underworld_glyphs;
mod vamp_casts;
mod vamp_sights;
mod veil;
mod vertices;
mod voices;
mod volumes;
mod war_cries;
mod war_cry_signs;
mod waterfalls;
mod weapon_effects;
mod weapon_streaks;
mod weather;
#[cfg(not(feature = "packaged"))]
mod worktree;
mod world_map;
mod zhadums;

use std::fs::OpenOptions;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::Result;
use bevy::log::{DEFAULT_FILTER, LogPlugin};
use bevy::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use bevy::window::MonitorSelection;
use bevy::window::{PresentMode, WindowResolution};
use clap::Parser;
// The fills' rolls live in the rules' crate (#359); `crate::spawning` names them still.
use opensacred_rules::spawning;

#[derive(Parser)]
#[command(
    version = env!("OPENSACRED_VERSION"),
    about = "OpenSacred: the game on the converted assets"
)]
struct Cli {
    /// Directory of the converted assets (opensacred-convert all): assets (falling back to the
    /// main checkout's assets/ when run from a Git worktree), or in the packaged build assets in
    /// the user's data directory (%LOCALAPPDATA%\OpenSacred on Windows)
    #[arg(long)]
    assets: Option<PathBuf>,
    /// Force reconverting the player's assets from the Sacred Gold installation (packaged builds)
    #[arg(long)]
    reconvert: bool,
    /// The settings file, instead of settings.toml in the user's configuration directory
    /// (%APPDATA%\OpenSacred on Windows)
    #[arg(long, value_name = "FILE")]
    settings: Option<PathBuf>,
    /// The log file, instead of logs\opensacred.log in the user's state directory
    /// (%LOCALAPPDATA%\OpenSacred on Windows); the two before it are kept with a number before the
    /// extension (opensacred.1.log, opensacred.2.log)
    #[arg(long, value_name = "FILE")]
    log_file: Option<PathBuf>,
    /// A window for this run, whatever the settings say (F11 switches)
    #[arg(long, conflicts_with = "borderless")]
    windowed: bool,
    /// Borderless full screen for this run, whatever the settings say (F11 switches)
    #[arg(long)]
    borderless: bool,
    /// The window's width in physical pixels for this run; the settings' by default
    #[arg(long)]
    width: Option<u32>,
    /// The window's height in physical pixels for this run; the settings' by default
    #[arg(long)]
    height: Option<u32>,
    /// Preferred GPU adapter name (case-insensitive substring) for this run, overriding
    /// settings.toml's graphics.gpu (WGPU_ADAPTER_NAME takes precedence when set)
    #[arg(long, value_name = "NAME")]
    gpu: Option<String>,
    #[command(flatten)]
    game: game::NewGame,
    /// Save one frame to this PNG, or raw PPM where it ends in .ppm, once the scene is ready, then
    /// exit
    #[arg(long)]
    screenshot: Option<PathBuf>,
    /// Frames to render between the scene being ready and the screenshot or the recording
    #[arg(long, default_value_t = 30)]
    frames: u32,
    /// Save that many frames to DIR/frame-NNNN.png once the scene is ready, then exit; into one
    /// FILE.mkv instead, losslessly in FFV1 with each frame's times, when the path ends in .mkv
    /// (FFmpeg encodes it)
    #[arg(long, value_name = "DIR|FILE.mkv")]
    record: Option<PathBuf>,
    /// Frames to save with --record
    #[arg(long, default_value_t = 90)]
    record_frames: u32,
    /// Render as fast as the machine does, without vsync and without the focus too, for this many
    /// seconds, print the frame rate and exit
    #[arg(long, value_name = "SECONDS")]
    benchmark: Option<f32>,
    /// Run these commands, between semicolons, from the start (`help` lists them), for example
    /// "new-game --class mage; wait ready; screenshot a.png; quit"
    #[arg(long, value_name = "COMMANDS")]
    exec: Option<String>,
    /// Run the commands of this file from the start, a line each, after those of --exec
    #[arg(long, value_name = "FILE")]
    script: Option<PathBuf>,
    /// Count the content run from the start, as `coverage on` does, the counts kept in this file
    /// across runs: `coverage` reports those it held with the run's, and the run's are merged into
    /// it as the game ends; a category that this game does not know is kept as it is
    #[arg(long, value_name = "FILE")]
    coverage: Option<PathBuf>,
    /// Listen for remote control on this port of 127.0.0.1 (Bevy's Remote Protocol): given none,
    /// inside a Git checkout a port of this worktree's own recorded for tools/game/remote.py, else
    /// 15702; the window then opens without taking the focus
    #[arg(long, value_name = "PORT", num_args = 0..=1)]
    remote: Option<Option<u16>>,
    /// Keep the window hidden, a window as with --windowed, for a run driven from afar: it is on no
    /// screen, taskbar or Alt-Tab, draws on and takes its screenshots, and takes the size --width
    /// and --height ask, larger than the monitor too
    #[arg(long, conflicts_with = "borderless")]
    hidden: bool,
    /// No sound for this run, whatever the settings say: the effects, the speech, the music, the
    /// ambient loops and the movies all silent from the start, for a game driven in the
    /// background (a recording's sound track silent too)
    #[arg(long)]
    mute: bool,
    /// The seed of the run's rolls, which the log tells of every run, to play one again; the
    /// clock's by default, as the original seeds its rolls with the time
    #[arg(long)]
    seed: Option<u64>,
    /// Advance the game's time by MS milliseconds every frame, whatever the wall clock, and stand it
    /// while what loads is not in, so that one script with one --seed renders the same frames at
    /// any window size, the sectors about the hero coming in at once whatever the window shows;
    /// the script, the screenshots and the recordings run on the frames that advance it, which come
    /// as fast as the machine makes them, without vsync and without the focus too
    #[arg(long, value_name = "MS", value_parser = clap::value_parser!(u16).range(1..=250))]
    fixed_step: Option<u16>,
}

/// Whether the frames come as fast as the machine makes them: for a benchmark, which measures
/// their rate, and under --fixed-step, whose frames step the game's time whatever the wall clock,
/// so that a scripted run takes as long as the machine needs. Such a run presents without vsync
/// and updates continuously without the focus too; other automated runs (`--remote`, `--screenshot`,
/// `--record`, `--exec`, `--script`, `--hidden`) keep `WinitSettings::game`, while an interactive
/// run pauses simulation and audio on focus loss and drops unfocused updates to 100 ms low-power
/// wait (`0x60E350`).
fn unpaced(cli: &Cli) -> bool {
    cli.benchmark.is_some() || cli.fixed_step.is_some()
}

/// Whether the command line drives the game automatically (screenshot, recording, benchmark,
/// remote control, `--exec`, or `--script`), suppressing interactive prompts and dialogs.
fn is_driven(cli: &Cli) -> bool {
    cli.screenshot.is_some()
        || cli.record.is_some()
        || cli.benchmark.is_some()
        || cli.remote.is_some()
        || cli.exec.is_some()
        || cli.script.is_some()
}

/// Threads of Bevy's compute pool, which runs the systems in parallel. Bevy gives it every
/// logical core that its I/O and async pools leave, 24 of 32 on a development machine; with the
/// main and render threads, the audio's and the rest of the system's there were more threads
/// ready to run than cores, and a thread that lost its core waited for the scheduler's next tick
/// (15.6 ms on Windows): a few frames a run took 30-130 ms, every thread of the process stalled
/// with them and the sound crackled (#2). With four, none does, and the frames come faster.
const COMPUTE_THREADS: usize = 4;

/// Bevy's task pools, the compute pool limited to [`COMPUTE_THREADS`].
fn task_pools() -> TaskPoolOptions {
    let mut options = TaskPoolOptions::default();
    options.compute.max_threads = COMPUTE_THREADS;
    options
}

/// The assets' directory when `--assets` names none: `assets` in the working directory (falling
/// back to the main checkout's `assets/` when run from a linked Git worktree), or in the packaged
/// build `assets` in the user's data directory, where the converter writes them for the player
/// (#1495).
fn default_assets() -> PathBuf {
    if cfg!(feature = "packaged")
        && let Some(dir) = opensacred_data::converted::assets_dir()
    {
        return dir;
    }
    let local = PathBuf::from("assets");
    if local.is_dir() {
        return local;
    }
    #[cfg(not(feature = "packaged"))]
    if let Some(found) = std::env::current_dir()
        .ok()
        .and_then(|dir| worktree::main_assets(&dir))
    {
        return found;
    }
    local
}

fn run(cli: Cli) -> Result<AppExit> {
    // No single-instance mutex (docs/re/window.md; docs/decisions/interface.md, "Multiple
    // instances allowed").
    let unpaced = unpaced(&cli);
    let driven = is_driven(&cli);
    let given = cli.assets.clone().unwrap_or_else(default_assets);
    #[cfg(target_arch = "wasm32")]
    let assets = given;
    #[cfg(not(target_arch = "wasm32"))]
    let assets = std::path::absolute(&given)
        .map_err(|e| anyhow::anyhow!("resolving {}: {e}", given.display()))?;
    // The assets' layers: the loose files, then the archives (#699).
    files::init(&assets).map_err(|e| anyhow::anyhow!("opening {}: {e}", assets.display()))?;
    let world = terrain::read_world(&assets)?;
    let dungeons = daynight::Dungeons::of(&world);
    // A converted texture of `texture.pak`, relative to the asset directory.
    let texture = |name: &str| {
        hud::find_texture(&assets, name).and_then(|path| {
            path.strip_prefix(&assets)
                .ok()
                .map(|p| p.to_string_lossy().replace('\\', "/"))
        })
    };
    // The lamps' glow, `PARTICLE_GLOW01`, and the statics' shadows, `SHADOW_TREE00`.
    let glow = texture("particle_glow01").unwrap_or_default();
    let shadows = texture("shadow_tree00");
    let shared = Arc::new(sectors::Shared {
        world,
        sprites: statics::read_sprites(&assets)?,
        tables: tables::Tables::new(&assets),
        assets: assets.clone(),
        shadows: shadows.clone(),
    });
    let sound_index = sound::Index::read(&shared.tables)?;
    // The game's texts from the start, which the menus' windows take as a game's do: the saves'
    // window and its questions (#2345); a game's loading reads them again.
    let texts = lines::Texts::read(&assets);
    let (settings_file, mut settings) = settings::SettingsFile::read(cli.settings);
    // The keys, `controls.toml` beside the settings (#1553).
    let (controls, control_warnings) = controls::Controls::read(settings_file.path());
    // A screenshot, a recording and a benchmark run in a window of the given size, so that their
    // frames do not depend on the monitor.
    let fixed = cli.screenshot.is_some() || cli.record.is_some() || cli.benchmark.is_some();
    // A run driven by a script, from afar or for a frame plays no movie by itself (#1946).
    let movies = movies::Automatic(settings.movies.show && !driven);
    if cli.windowed || cli.hidden || fixed {
        settings.display.mode = settings::Mode::Windowed;
    }
    if cli.borderless {
        settings.display.mode = settings::Mode::Borderless;
    }
    settings.display.width = cli.width.unwrap_or(settings.display.width);
    settings.display.height = cli.height.unwrap_or(settings.display.height);
    let log_file = cli
        .log_file
        .or_else(|| settings::state_dir().map(|dir| dir.join("logs").join("opensacred.log")));
    // The run's seed, before the plugins make their generators (#1644).
    seed::init(cli.seed);
    if cli.fixed_step.is_some() {
        fixed_step::track_loads();
    }
    let mut app = App::new();
    // Before Bevy's plugins, whose `LogPlugin` takes the log's layer from it.
    app.insert_resource(journal::Journal::new(log_file));
    // Before the volumes' plugin, whose tracks then start silent (#3412).
    if cli.mute {
        app.insert_resource(volumes::Mute);
    }
    // The asset server reads the assets' layers (#699); before `AssetPlugin`.
    let root = assets.clone();
    app.register_asset_source(
        bevy::asset::io::AssetSourceId::Default,
        bevy::asset::io::AssetSourceBuilder::new(move || Box::new(files::AssetFiles::new(&root))),
    );
    let minimaps = minimap::Minimaps::read(&assets, &shared.world);
    app.add_plugins(
        DefaultPlugins
            .set(LogPlugin {
                // gilrs warns at every start about a device it has no mapping for, such as a
                // keyboard's game-controller collection; the game reads no gamepad yet (#440).
                // `RUST_LOG=gilrs::gamepad=warn` shows it again. Bevy's stepping tells at info of
                // each held frame of the fixed step (`fixed_step::Builds`).
                filter: format!(
                    "{DEFAULT_FILTER},gilrs::gamepad=error,bevy_ecs::schedule::stepping=warn"
                ),
                custom_layer: journal::layer,
                ..default()
            })
            .set(WindowPlugin {
                // Borderless fullscreen or physical-pixel window (docs/re/window.md;
                // docs/decisions/interface.md, "Borderless fullscreen and resizable physical-pixel
                // window"). Interactive windows pause simulation/audio on focus loss (`pause`) and
                // confine the cursor in borderless fullscreen (`settings`).
                primary_window: Some(Window {
                    title: "OpenSacred".into(),
                    // The size in physical pixels, whatever the desktop's scaling.
                    resolution: WindowResolution::new(
                        settings.display.width,
                        settings.display.height,
                    )
                    .with_scale_factor_override(1.0),
                    #[cfg(not(target_arch = "wasm32"))]
                    mode: settings.display.window_mode(MonitorSelection::Primary),
                    #[cfg(target_arch = "wasm32")]
                    canvas: Some("#opensacred".into()),
                    #[cfg(target_arch = "wasm32")]
                    fit_canvas_to_parent: true,
                    present_mode: if unpaced {
                        PresentMode::AutoNoVsync
                    } else {
                        PresentMode::AutoVsync
                    },
                    // Driven from afar, it leaves the focus to whoever works on the desktop; lets
                    // the OS manage focus without spinning (docs/decisions/interface.md, "No
                    // foreground-stealing spin loop at start").
                    focused: cli.remote.is_none(),
                    // Hidden, it renders all the same, on a locked desktop too; the game hangs when a
                    // hidden window is shown again (Bevy 0.20, #556), so it stays hidden.
                    visible: !cli.hidden,
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                file_path: assets.to_string_lossy().into_owned(),
                ..default()
            })
            .set(bevy::render::RenderPlugin {
                render_creation: bevy::render::settings::RenderCreation::Automatic(Box::new(
                    gpu::wgpu_settings(cli.gpu.as_deref(), &settings.graphics.gpu),
                )),
                ..default()
            })
            .set(TaskPoolPlugin {
                task_pool_options: task_pools(),
            }),
    )
    // Each module's plugin registers its own systems, resources and observers; one line a
    // module, in alphabetical order.
    // Bevy takes 15 plugins at a time.
    .add_plugins((
        ai::AiPlugin,
        ambience::AmbiencePlugin,
        arrow_elements::ArrowElementsPlugin,
        arrow_sights::ArrowSightsPlugin,
        arrows::ArrowsPlugin,
        arsenal::ArsenalPlugin,
        art_burn::ArtBurnPlugin,
        art_slots::ArtSlotsPlugin,
        art_sounds::ArtSoundsPlugin,
        arts::ArtsPlugin,
    ))
    .add_plugins((
        atmosphere::AtmospherePlugin,
        attack::AttackPlugin,
        backbreaker::BackbreakerPlugin,
        backpack::BackpackPlugin,
        banishing_runes::BanishingRunesPlugin,
        bar::BarPlugin,
        bar_tips::BarTipsPlugin,
        battle_fogs::BattleFogsPlugin,
        beacons::BeaconsPlugin,
        beams::BeamsPlugin,
        belt::BeltPlugin,
        benchmark::BenchmarkPlugin,
        bevy_kira_audio::AudioPlugin,
        bite_sights::BiteSightsPlugin,
    ))
    .add_plugins((
        blacksmith::BlacksmithPlugin,
        blast::BlastPlugin,
        blended::BlendedPlugin,
        blood_fountains::BloodFountainsPlugin,
        blood_stains::BloodStainsPlugin,
        blow_sights::BlowSightsPlugin,
        bodies::BodiesPlugin,
        body_parts::BodyPartsPlugin,
    ))
    .add_plugins((
        bolt_hands::BoltHandsPlugin,
        bolt_looks::BoltLooksPlugin,
        bolt_trails::BoltTrailsPlugin,
        bolts::BoltsPlugin,
        breath::BreathPlugin,
        bubble_prisons::BubblePrisonsPlugin,
        bubble_traps::BubbleTrapsPlugin,
        buildings::BuildingsPlugin,
    ))
    .add_plugins((
        burning_bones::BurningBonesPlugin,
        burns::BurnsPlugin,
        busy_dialog::BusyDialogPlugin,
        butterflies::ButterfliesPlugin,
        carried::CarriedPlugin,
        cast_sights::CastSightsPlugin,
        chain_bolts::ChainBoltsPlugin,
        change_sparks::ChangeSparksPlugin,
        changeling_rings::ChangelingRingsPlugin,
    ))
    .add_plugins((
        choice::ChoicePlugin,
        choirs::ChoirsPlugin,
        cinema::CinemaPlugin,
        combos::CombosPlugin,
        combos_page::CombosPagePlugin,
        command::CommandPlugin,
        compass::CompassPlugin,
        console::ConsolePlugin,
        containers::ContainersPlugin,
        control_glow::ControlGlowPlugin,
        controls::ControlsPlugin,
        coverage::CoveragePlugin,
        creature_arts::CreatureArtsPlugin,
        creature_casts::CreatureCastsPlugin,
        credits::CreditsPlugin,
    ))
    .add_plugins((
        crowd::CrowdPlugin,
        cursors::CursorsPlugin,
        daemon::DaemonPlugin,
        dark_helices::DarkHelicesPlugin,
        dark_sights::DarkSightsPlugin,
        dark_wards::DarkWardsPlugin,
        daynight::DayNightPlugin,
        demon_deaths::DemonDeathsPlugin,
        demon_fires::DemonFiresPlugin,
        demon_forms::DemonFormsPlugin,
        demon_illusions::DemonIllusionsPlugin,
        doom_signs::DoomSignsPlugin,
        doors::DoorsPlugin,
        dragon_fires::DragonFiresPlugin,
        drawn::DrawnPlugin,
    ))
    .add_plugins((
        drops::DropsPlugin,
        dryad_ghosts::DryadGhostsPlugin,
        dwarf_armours::DwarfArmoursPlugin,
        dwarf_berserks::DwarfBerserksPlugin,
        dwarf_burrows::DwarfBurrowsPlugin,
        dwarf_fires::DwarfFiresPlugin,
        dwarf_greeds::DwarfGreedsPlugin,
        dwarf_magics::DwarfMagicsPlugin,
        effects::EffectsPlugin,
        element_stones::ElementStonesPlugin,
        elf_sights::ElfSightsPlugin,
        equipment::EquipmentPlugin,
        esc_menu::EscMenuPlugin,
        events::EventsPlugin,
        explored::ExploredPlugin,
    ))
    .add_plugins(explosions::ExplosionsPlugin)
    .add_plugins(exports::ExportsPlugin)
    .add_plugins(fade_points::FadePointsPlugin)
    .add_plugins((
        fades::FadesPlugin,
        fight::FightPlugin,
        fire_skins::FireSkinsPlugin,
        fixed_step::FixedStepPlugin,
        fliers::FliersPlugin,
        flight::FlightPlugin,
        floops::FloopsPlugin,
        flying_skulls::FlyingSkullsPlugin,
        foe_panel::FoePanelPlugin,
        follow_foe::FollowFoePlugin,
        followers::FollowersPlugin,
        footprints::FootprintsPlugin,
        forge::ForgePlugin,
        forge_elements::ForgeElementsPlugin,
        forms::FormsPlugin,
    ))
    .add_plugins((
        frame::FramePlugin,
        fx::FxPlugin,
        fx_lights::FxLightsPlugin,
        fx_loops::FxLoopsPlugin,
        game::GamePlugin,
        glad_rings::GladRingsPlugin,
        glad_sights::GladSightsPlugin,
        glance::GlancePlugin,
        glitter::GlitterPlugin,
        goblin_impacts::GoblinImpactsPlugin,
        gpu::GpuPlugin,
        grenade_impacts::GrenadeImpactsPlugin,
    ))
    .add_plugins((
        group_looks::GroupLooksPlugin,
        groups::GroupsPlugin,
        gun_fires::GunFiresPlugin,
        guns::GunsPlugin,
        hard_rays::HardRaysPlugin,
        healings::HealingsPlugin,
        health_rings::HealthRingsPlugin,
        held::HeldPlugin,
        hell_disks::HellDisksPlugin,
        hell_forces::HellForcesPlugin,
        hell_gates::HellGatesPlugin,
        hell_screams::HellScreamsPlugin,
        help::HelpPlugin,
        help_boxes::HelpBoxesPlugin,
        hero::HeroPlugin,
    ))
    .add_plugins((
        hero_defence::HeroDefencePlugin,
        hero_held::HeroHeldPlugin,
        hit_clips::HitClipsPlugin,
        hit_sparks::HitSparksPlugin,
        holding_sights::HoldingSightsPlugin,
        holy_lights::HolyLightsPlugin,
        homing_fires::HomingFiresPlugin,
        hover::HoverPlugin,
        hud::HudPlugin,
        hums::HumsPlugin,
        hurled::HurledPlugin,
    ))
    .add_plugins((
        ice_splinters::IceSplintersPlugin,
        icebergs::IcebergsPlugin,
        icons::IconsPlugin,
        info_lines::InfoLinesPlugin,
        inventory::InventoryPlugin,
        iso::IsoPlugin,
        item_glows::ItemGlowsPlugin,
        item_pictures::ItemPicturesPlugin,
        journal::JournalPlugin,
        kerning::KerningPlugin,
        killer_plants::KillerPlantsPlugin,
        knock_down::KnockDownPlugin,
    ))
    .add_plugins(knockouts::KnockoutsPlugin)
    .add_plugins((
        labels::LabelsPlugin,
        laser_fences::LaserFencesPlugin,
        laser_impacts::LaserImpactsPlugin,
        lava_bursts::LavaBurstsPlugin,
        level_sparks::LevelSparksPlugin,
        light_blades::LightBladesPlugin,
    ))
    .add_plugins((
        light_strikes::LightStrikesPlugin,
        lightning_strikes::LightningStrikesPlugin,
        lines::LinesPlugin,
        liquids::LiquidsPlugin,
        lost_souls::LostSoulsPlugin,
        low_health::LowHealthPlugin,
        magic_lights::MagicLightsPlugin,
        making::MakingPlugin,
        marks::MarksPlugin,
    ))
    .add_plugins((
        master::MasterPlugin,
        menu::MenuPlugin,
        menu_sound::MenuSoundPlugin,
        mercenaries::MercenariesPlugin,
        merchant::MerchantPlugin,
        meteors::MeteorsPlugin,
        mines::MinesPlugin,
    ))
    .add_plugins((
        minimap::MinimapPlugin,
        model_effects::ModelEffectsPlugin,
        models::ModelsPlugin,
        motions::MotionsPlugin,
        movies::MoviesPlugin,
        music::MusicPlugin,
        names::NamesPlugin,
        npc_time::NpcTimePlugin,
        npcs::NpcsPlugin,
        options::OptionsPlugin,
        opus::OpusPlugin,
    ))
    .add_plugins((
        overlay::OverlayPlugin,
        overview::OverviewPlugin,
        pause::PausePlugin,
        pickup::PickupPlugin,
        pictures::PicturesPlugin,
        pill_fields::PillFieldsPlugin,
        plant_cages::PlantCagesPlugin,
        plant_healings::PlantHealingsPlugin,
    ))
    .add_plugins((
        points::PointsPlugin,
        poison_rings::PoisonRingsPlugin,
        pong::PongPlugin,
        portals::PortalsPlugin,
        power_auras::PowerAurasPlugin,
        prisons::PrisonsPlugin,
        puffs::PuffsPlugin,
        purchase::PurchasePlugin,
        purgatories::PurgatoriesPlugin,
        quest_book::QuestBookPlugin,
    ))
    .add_plugins((
        rank_symbols::RankSymbolsPlugin,
        reanimations::ReanimationsPlugin,
        regions::RegionsPlugin,
        remarks::RemarksPlugin,
        rewards::RewardsPlugin,
        riding::RidingPlugin,
    ))
    .add_plugins((
        ripples::RipplesPlugin,
        runes::RunesPlugin,
        save_notice::SaveNoticePlugin,
        save_picture::SavePicturePlugin,
        saves::SavesPlugin,
        saves_window::SavesWindowPlugin,
        scale::ScalePlugin,
        screenshot::ScreenshotPlugin,
        script_attacks::ScriptAttacksPlugin,
    ))
    .add_plugins((
        script_particles::ScriptParticlesPlugin,
        scripts::ScriptsPlugin,
        sectors::SectorsPlugin,
        seed::SeedPlugin,
        sent_input::SentInputPlugin,
        sera_sights::SeraSightsPlugin,
        set_icon::SetIconPlugin,
        sets::SetsPlugin,
    ))
    .add_plugins(settings::SettingsPlugin)
    .add_plugins((
        sfx::SfxPlugin,
        shaddar_slaves::ShaddarSlavesPlugin,
        shaders::ShaderLibrary,
        shadow_dots::ShadowDotsPlugin,
        shadows::ShadowsPlugin,
        shields::ShieldsPlugin,
        signposts::SignpostsPlugin,
        skies::SkiesPlugin,
        skins::SkinsPlugin,
    ))
    .add_plugins((
        soul_sparks::SoulSparksPlugin,
        soulcatchers::SoulcatchersPlugin,
        souls::SoulsPlugin,
        sound::SoundPlugin,
        sounding::SoundingPlugin,
        sparkles::SparklesPlugin,
        speed_sights::SpeedSightsPlugin,
    ))
    .add_plugins((
        spells::SpellsPlugin,
        spells_page::SpellsPagePlugin,
        spider_leaps::SpiderLeapsPlugin,
        spikes::SpikesPlugin,
        spits::SpitsPlugin,
        srgb::SrgbPlugin,
        stables::StablesPlugin,
        stage::StagePlugin,
    ))
    .add_plugins((
        stargates::StargatesPlugin,
        stashes::StashesPlugin,
        statics::StaticsPlugin,
        statistics::StatisticsPlugin,
        steps::StepsPlugin,
        stones::StonesPlugin,
        summon_looks::SummonLooksPlugin,
        summonings::SummoningsPlugin,
        talk::TalkPlugin,
        teleports::TeleportsPlugin,
        tentacles::TentaclesPlugin,
        terrain::GroundPlugin,
        terror_sprinters::TerrorSprintersPlugin,
    ))
    .add_plugins((
        tooltip::TooltipPlugin,
        torches::TorchesPlugin,
        town_stash::TownStashPlugin,
        trade_frame::TradeFramePlugin,
        trample::TramplePlugin,
        trap_balls::TrapBallsPlugin,
        trap_landings::TrapLandingsPlugin,
        twisters::TwistersPlugin,
        ui_layers::UiLayersPlugin,
    ))
    .add_plugins((
        undead::UndeadPlugin,
        under_cursor::UnderCursorPlugin,
        underworld_glyphs::UnderworldGlyphsPlugin,
        vamp_casts::VampCastsPlugin,
        vamp_sights::VampSightsPlugin,
    ))
    .add_plugins(veil::VeilPlugin)
    .add_plugins((
        voices::VoicesPlugin,
        volumes::VolumesPlugin,
        war_cries::WarCriesPlugin,
        war_cry_signs::WarCrySignsPlugin,
        waterfalls::WaterfallsPlugin,
        weapon_effects::WeaponEffectsPlugin,
        weapon_streaks::WeaponStreaksPlugin,
        weather::WeatherPlugin,
        world_map::WorldMapPlugin,
        zhadums::ZhadumsPlugin,
    ))
    .insert_resource(console::Console::new(console::history_file(&settings_file)))
    .insert_resource(settings)
    .insert_resource(settings_file)
    .insert_resource(controls)
    .insert_resource(controls::Warnings(control_warnings))
    .insert_resource(daynight::LightTypes::read(&shared.tables)?)
    .insert_resource(waterfalls::Types::read(&shared.tables)?)
    .insert_resource(dungeons)
    .insert_resource(hero::GameSpeed::read(&shared.tables)?)
    .insert_resource(statics::TreeFade::read(&shared.tables)?)
    .insert_resource(talk::Portraits::read(&shared.tables, &assets)?)
    .insert_resource(voices::Voices::read(&shared.tables)?)
    .insert_resource(bar::UiImages::read(&shared.tables, &assets)?)
    .insert_resource(weather::Rolls::read(&shared.tables)?)
    .insert_resource(game::Data(shared))
    .insert_resource(daynight::GlowTexture(glow))
    .insert_resource(ClearColor(Color::BLACK))
    .insert_resource(liquids::Liquids::read(&assets)?)
    .insert_resource(minimaps)
    .insert_resource(icons::Files::find(&assets))
    .insert_resource(sfx::Sfx::new(&sound_index.0))
    .insert_resource(sound_index)
    .insert_resource(hud::Hud {
        cursors: hud::cursor_files(&assets),
    })
    .insert_resource(menu::Images::find(&assets))
    .insert_resource(menu::Words::read(&texts))
    .insert_resource(texts)
    .insert_resource(choice::Images::find(&assets))
    .insert_resource(saves_window::Images::find(&assets))
    .insert_resource(options::Images::find(&assets))
    .insert_resource(game::LoadingScreen::find(&assets));
    if let Some(shadows) = shadows {
        app.insert_resource(statics::ShadowAtlas(shadows));
    }
    // A game that the command line names starts at once, as if chosen in the menu; one whose run
    // has nothing else to do (a screenshot, a benchmark) ends the process when it does not load.
    let named = cli.game.named() || fixed;
    // Its first windows closed as `new-game` closes them, unless left open (#1343).
    if named && !cli.game.leave_open {
        app.insert_resource(talk::CloseFirst);
    }
    app.insert_resource(game::Shows::of(&cli.game));
    app.insert_resource(game::Launch(cli.game.clone()));
    app.insert_resource(game::Request(cli.game));
    app.insert_resource(movies);
    if named {
        app.insert_state(game::AppState::Loading);
    } else {
        // The start's logos before the main menu (#1946).
        app.insert_resource(movies::Logos);
    }
    if fixed {
        app.insert_resource(game::QuitOnFailure);
    }
    if let Some(seconds) = cli.benchmark {
        app.insert_resource(benchmark::Benchmark::new(seconds, true));
    }
    if let Some(dir) = cli.record {
        let made = screenshot::recording_dir(&dir);
        std::fs::create_dir_all(made)
            .map_err(|e| anyhow::anyhow!("creating {}: {e}", made.display()))?;
        app.insert_resource(screenshot::Recording::new(
            dir,
            cli.frames,
            cli.record_frames,
            true,
        ));
    }
    if let Some(path) = cli.screenshot {
        app.insert_resource(screenshot::Request::new(path, cli.frames));
    }
    if let Some(path) = cli.coverage {
        app.insert_resource(coverage::Kept::read(path).map_err(anyhow::Error::msg)?);
    }
    let mut script = command::Script::default();
    if let Some(exec) = &cli.exec {
        script.push(command::exec_lines(exec));
    }
    if let Some(path) = &cli.script {
        let text = std::fs::read_to_string(path)
            .map_err(|e| anyhow::anyhow!("reading {}: {e}", path.display()))?;
        script.push(command::script_lines(&text));
    }
    app.insert_resource(script);
    let automated = unpaced || driven || cli.hidden;
    if unpaced {
        app.insert_resource(bevy::winit::WinitSettings::continuous());
    } else if !automated {
        // Interactive windows pause world time, audio, and rendering when unfocused (`0x812BF0`,
        // `0x60E350`, `0x757060`; docs/re/window.md, "The window procedure and the focus").
        app.insert_resource(pause::FocusPause::interactive());
        app.insert_resource(bevy::winit::WinitSettings {
            focused_mode: bevy::winit::UpdateMode::Continuous,
            unfocused_mode: bevy::winit::UpdateMode::reactive_low_power(
                std::time::Duration::from_millis(100),
            ),
        });
    }
    if let Some(ms) = cli.fixed_step {
        app.insert_resource(fixed_step::Fixed(std::time::Duration::from_millis(
            u64::from(ms),
        )));
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(port) = cli.remote {
        app.add_plugins(remote::RemoteControlPlugin::new(port)?);
    }
    Ok(app.run())
}

/// Whether fatal errors and panics should display a native dialog (set for packaged interactive
/// runs without `--hidden` or automation flags).
static SHOW_DIALOG: AtomicBool = AtomicBool::new(false);
/// Ensures at most one fatal dialog is shown per process even if multiple threads panic.
static DIALOG_SHOWN: AtomicBool = AtomicBool::new(false);

fn main() -> ExitCode {
    install_panic_hook();
    #[cfg(target_arch = "wasm32")]
    let parsed = Cli::try_parse_from(["opensacred-game", "--assets", "assets"]);
    #[cfg(not(target_arch = "wasm32"))]
    let parsed = Cli::try_parse();
    let cli = match parsed {
        Ok(cli) => cli,
        Err(e) => {
            // Its usage, its help or its version too, which a packaged build may have no console
            // to show.
            write_failure(&e.render().to_string());
            e.exit()
        }
    };
    let interactive_packaged = cfg!(feature = "packaged") && !cli.hidden && !is_driven(&cli);
    SHOW_DIALOG.store(interactive_packaged, Ordering::Release);
    // The packaged game's assets made first, made again after an asset-format bump, or forced via
    // `--reconvert` (#1498, #7071).
    if cfg!(feature = "packaged")
        && cli.assets.is_none()
        && let Some(assets) = opensacred_data::converted::assets_dir()
    {
        let need = if cli.reconvert {
            first_start::Need::Reconvert
        } else {
            first_start::need(&assets, opensacred_data::converted::ASSET_FORMAT_VERSION)
        };
        if need != first_start::Need::Nothing {
            let log_file = cli.log_file.clone().or_else(|| {
                settings::state_dir().map(|dir| dir.join("logs").join("opensacred.log"))
            });
            let (_, settings) = settings::SettingsFile::read(cli.settings.clone());
            return first_start::run(
                (need, assets),
                cli.hidden,
                log_file,
                cli.screenshot.clone(),
                (cli.gpu.as_deref(), &settings.graphics.gpu),
            );
        }
    }
    let ended = run(cli);
    // A recording still running finished with the frames it has (#2667).
    mkv::finish_running();
    match ended {
        Ok(AppExit::Success) => ExitCode::SUCCESS,
        Ok(AppExit::Error(code)) => ExitCode::from(code.get()),
        Err(e) => {
            let message = format!("{e:#}");
            eprintln!("error: {message}");
            let log = write_failure(&format_error(env!("OPENSACRED_VERSION"), &message));
            if SHOW_DIALOG.load(Ordering::Acquire) {
                show_error_dialog(&message, log.as_deref());
            }
            ExitCode::FAILURE
        }
    }
}

/// Installs a panic hook that logs panics via `tracing` (into `opensacred.log` when initialized),
/// appends the version, payload and source location to `opensacred-error.log` in packaged builds,
/// and shows a native error dialog on packaged interactive runs (#7049).
fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        previous(info);
        let payload = info
            .payload()
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| info.payload().downcast_ref::<String>().map(String::as_str))
            .unwrap_or("non-string panic payload");
        let location = info
            .location()
            .map(|loc| (loc.file(), loc.line(), loc.column()));
        let entry = format_panic(env!("OPENSACRED_VERSION"), payload, location);
        bevy::log::error!("{}", entry.trim_end());
        let log = write_failure(&entry);
        if SHOW_DIALOG.load(Ordering::Acquire) {
            let summary = match location {
                Some((file, line, col)) => format!("panic at {file}:{line}:{col}: {payload}"),
                None => format!("panic: {payload}"),
            };
            show_error_dialog(&summary, log.as_deref());
        }
    }));
}

/// Formats one panic record for `opensacred-error.log` and `opensacred.log`.
fn format_panic(version: &str, payload: &str, location: Option<(&str, u32, u32)>) -> String {
    match location {
        Some((file, line, col)) => {
            format!("OpenSacred {version}: panic at {file}:{line}:{col}: {payload}\n")
        }
        None => format!("OpenSacred {version}: panic: {payload}\n"),
    }
}

/// Formats one fatal startup error record for `opensacred-error.log`.
fn format_error(version: &str, message: &str) -> String {
    format!("OpenSacred {version}: error: {message}\n")
}

/// Builds the native error dialog body naming the failure and, when available, the error log path.
fn dialog_description(message: &str, log: Option<&Path>) -> String {
    match log {
        Some(path) => format!(
            "OpenSacred encountered a fatal error and had to close:\n\n{message}\n\nDetails were written to:\n{}",
            path.display()
        ),
        None => format!("OpenSacred encountered a fatal error and had to close:\n\n{message}"),
    }
}

/// Appends `text` to `path`, creating its parent directory if needed.
fn append_error_log(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    file.write_all(text.as_bytes())
}

/// The packaged build, which may have no console (Windows' never has one, and a Linux one
/// started from a desktop's launcher shows none), appends the error or panic it ends with into
/// `logs/opensacred-error.log` in the user's state directory, beside the log (#1495, #3876, #7049).
fn write_failure(text: &str) -> Option<PathBuf> {
    if !cfg!(feature = "packaged") {
        return None;
    }
    let path = settings::state_dir().map(|dir| dir.join("logs").join("opensacred-error.log"))?;
    // Nothing more can be told of a failure to write it.
    append_error_log(&path, text).ok().map(|()| path)
}

/// Shows a native error dialog once per process on platforms with `rfd`.
#[cfg(any(windows, target_os = "linux"))]
fn show_error_dialog(message: &str, log: Option<&Path>) {
    if DIALOG_SHOWN.swap(true, Ordering::AcqRel) {
        return;
    }
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("OpenSacred")
        .set_description(dialog_description(message, log))
        .show();
}

#[cfg(not(any(windows, target_os = "linux")))]
fn show_error_dialog(_message: &str, _log: Option<&Path>) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_benchmark_and_a_fixed_step_go_unpaced() {
        let unpaced = |args: &[&str]| {
            unpaced(&Cli::try_parse_from(["opensacred-game"].iter().chain(args)).unwrap())
        };
        assert!(!unpaced(&[]));
        assert!(!unpaced(&["--remote"]));
        assert!(unpaced(&["--fixed-step", "16"]));
        assert!(unpaced(&["--benchmark", "5"]));
    }

    #[test]
    fn driven_detects_all_automated_cli_modes() {
        let driven = |args: &[&str]| {
            is_driven(&Cli::try_parse_from(["opensacred-game"].iter().chain(args)).unwrap())
        };
        assert!(!driven(&[]));
        assert!(!driven(&["--hidden"]));
        assert!(driven(&["--remote"]));
        assert!(driven(&["--exec", "quit"]));
        assert!(driven(&["--screenshot", "out.png"]));
        assert!(driven(&["--record", "out.mkv"]));
        assert!(driven(&["--benchmark", "2"]));
        assert!(driven(&["--script", "run.txt"]));
    }

    #[test]
    fn panic_and_error_logs_format_append_and_describe_dialog() {
        assert_eq!(
            format_panic("0.1.0", "gpu lost", Some(("src/main.rs", 42, 9))),
            "OpenSacred 0.1.0: panic at src/main.rs:42:9: gpu lost\n"
        );
        assert_eq!(
            format_panic("0.1.0", "boom", None),
            "OpenSacred 0.1.0: panic: boom\n"
        );
        assert_eq!(
            format_error("0.1.0", "missing assets"),
            "OpenSacred 0.1.0: error: missing assets\n"
        );

        let dir =
            std::env::temp_dir().join(format!("opensacred-game-error-log-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let log = dir.join("logs").join("opensacred-error.log");
        append_error_log(&log, &format_error("0.1.0", "first")).unwrap();
        append_error_log(&log, &format_panic("0.1.0", "second", Some(("a.rs", 1, 2)))).unwrap();
        let content = std::fs::read_to_string(&log).unwrap();
        assert_eq!(
            content,
            "OpenSacred 0.1.0: error: first\nOpenSacred 0.1.0: panic at a.rs:1:2: second\n"
        );
        let with_log = dialog_description("gpu lost", Some(&log));
        assert!(with_log.contains("gpu lost"));
        assert!(with_log.contains(&log.display().to_string()));
        let without_log = dialog_description("gpu lost", None);
        assert!(without_log.contains("gpu lost"));
        assert!(!without_log.contains("Details were written to:"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn plugins_are_registered_in_alphabetical_order() {
        let src = include_str!("main.rs");
        let start = src
            .find("// Bevy takes 15 plugins at a time.")
            .expect("plugin registration section");
        let end = src[start..]
            .find("zhadums::ZhadumsPlugin")
            .expect("last registered plugin");
        let section = &src[start..start + end + "zhadums::ZhadumsPlugin".len()];
        let plugins: Vec<&str> = section
            .lines()
            .flat_map(|line| {
                let trimmed = line.trim();
                let stripped = trimmed.strip_prefix(".add_plugins(").unwrap_or(trimmed);
                stripped.split(',')
            })
            .filter_map(|piece| {
                let candidate = piece.trim().trim_matches(|c| c == '(' || c == ')').trim();
                (candidate.contains("::")
                    && !candidate.starts_with("//")
                    && !candidate.starts_with(".add_plugins"))
                .then_some(candidate)
            })
            .collect();
        assert!(
            plugins.len() > 200,
            "expected full plugin list, got {}",
            plugins.len()
        );
        for pair in plugins.windows(2) {
            assert!(
                pair[0] < pair[1],
                "main.rs plugins out of alphabetical order: {} must come after {}",
                pair[0],
                pair[1]
            );
        }
    }
}
