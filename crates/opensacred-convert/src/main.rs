//! `opensacred-convert`: offline converter of the player's own Sacred Gold 2.28 installation,
//! GOG's or Steam's, into open formats, in two stages (PLAN.md §7, ADR-05). It checks the
//! installation against the SHA-256 manifests, extracts the textures, the models, the world, the
//! sound, the texts, the cutscenes, the interface's screens and fonts, the scripts, the tables
//! and the heroes into masters (stage A), and builds the game's assets from them (`build`,
//! stage B); `install` is the player's run of it all.

mod animation;
mod boss_drops;
mod build;
mod coverage;
mod dead;
mod embedded;
mod ffmpeg;
mod flow;
mod font_repairs;
mod gltf;
mod heroes;
mod idle_noises;
mod install;
mod item_names;
mod item_patches;
mod ktx;
mod locate;
mod lock;
mod luau;
mod manifest;
mod model_repairs;
mod model_scales;
mod models;
mod netscript;
mod portraits;
mod releases;
mod script_repairs;
mod sound;
mod tables;
mod text;
mod text_repairs;
mod textures;
mod ui;
mod utf8;
mod verify;
mod video;
mod voices;
mod world;

#[cfg(test)]
mod testing;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    version = env!("OPENSACRED_VERSION"),
    about = "Convert a GOG or Steam Sacred Gold 2.28 installation into open formats"
)]
struct Cli {
    /// Terminate active FFmpeg child processes and exit when stdin reaches EOF (used by
    /// opensacred-game's first-start window)
    #[arg(long, global = true, hide = true)]
    abort_on_stdin_eof: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run every extraction in order (textures, models, world, sound, text, video, ui, netscript,
    /// tables, heroes) into <ASSETS_SRC>, skipping those whose manifest under
    /// <ASSETS_SRC>/manifest/ still holds, then build the game's assets into `<OUT>`
    All {
        /// Game installation directory
        #[arg(long, default_value = "OriginalGame")]
        game_dir: PathBuf,
        /// The masters' directory (stage A)
        #[arg(long = "assets-src", default_value = "assets-src")]
        assets_src: PathBuf,
        /// The game's assets' directory (stage B)
        #[arg(long, default_value = "assets")]
        out: PathBuf,
        /// Run every extraction and build every master even if its outputs are up to date
        #[arg(long)]
        force: bool,
    },
    /// Build the game's assets in `<OUT>` from the masters in <ASSETS_SRC> (stage B), only those
    /// whose masters changed
    Build {
        /// The masters' directory (stage A)
        #[arg(long = "assets-src", default_value = "assets-src")]
        assets_src: PathBuf,
        /// The game's assets' directory (stage B)
        #[arg(long, default_value = "assets")]
        out: PathBuf,
        /// Build every master even if its output is up to date
        #[arg(long)]
        force: bool,
    },
    /// Show what becomes of every file of the reference installation
    Coverage,
    /// Convert the player's installation into the game's assets in one run, for the game's
    /// first start: the installation found as `locate` finds it unless named, checked, the
    /// masters made beside the assets and removed after, the assets written whole or not at all
    Install {
        /// Game installation directory; found by `locate` when not given
        #[arg(long)]
        game_dir: Option<PathBuf>,
        /// The assets' directory; assets in the user's data directory (%LOCALAPPDATA%\OpenSacred
        /// on Windows) when not given
        #[arg(long)]
        out: Option<PathBuf>,
        /// Print the progress as JSON lines, for the game
        #[arg(long)]
        json: bool,
    },
    /// Find the player's installation of Sacred Gold 2.28, GOG's by the registry, Steam's by its
    /// libraries, and check each place against the manifests: the first that passes is the
    /// installation
    Locate {
        /// Print what was found as JSON, for the game
        #[arg(long)]
        json: bool,
    },
    /// Check the installation against the embedded SHA-256 manifests, the GOG release's and the
    /// Steam release's of the files in which it differs
    Verify {
        /// Game installation directory
        #[arg(long, default_value = "OriginalGame")]
        game_dir: PathBuf,
    },
    /// Convert TEX textures (PAK/texture*.pak) into RGBA PNG under <ASSETS_SRC>/textures/
    Textures {
        /// Game installation directory
        #[arg(long, default_value = "OriginalGame")]
        game_dir: PathBuf,
        /// The masters' directory (stage A)
        #[arg(
            long = "assets-src",
            value_name = "ASSETS_SRC",
            default_value = "assets-src"
        )]
        out: PathBuf,
    },
    /// Convert the GRN models and motions of PAK/models*.pak into glTF binaries under
    /// <ASSETS_SRC>/models/; a model's file carries the motions of its slots as animations, and its
    /// textures are the PNGs of `textures` in the same <ASSETS_SRC>
    Models {
        /// Game installation directory
        #[arg(long, default_value = "OriginalGame")]
        game_dir: PathBuf,
        /// The masters' directory (stage A)
        #[arg(
            long = "assets-src",
            value_name = "ASSETS_SRC",
            default_value = "assets-src"
        )]
        out: PathBuf,
        /// Convert only the record with this name, such as SERAPHIM.GRN (repeatable)
        #[arg(long = "model", value_name = "NAME")]
        only: Vec<String>,
    },
    /// Convert the world (World/sectors.*, Static.PAK, Floor.PAK, PAK/tiles.pak) into
    /// <ASSETS_SRC>/world/world.ron, one sector file per sector, sprites.bin and the sprites'
    /// images assembled from PAK/mixed.pak's pieces of PAK/texture.pak's atlases; tile sheets are
    /// the PNGs of `textures` in the same <ASSETS_SRC>
    World {
        /// Game installation directory
        #[arg(long, default_value = "OriginalGame")]
        game_dir: PathBuf,
        /// The masters' directory (stage A)
        #[arg(
            long = "assets-src",
            value_name = "ASSETS_SRC",
            default_value = "assets-src"
        )]
        out: PathBuf,
        /// Convert only the sector at this grid position, such as 50,39
        #[arg(long, value_name = "X,Y", value_parser = parse_position)]
        sector: Option<(u32, u32)>,
    },
    /// Convert the samples of PAK/sound.pak (WAV and MP3 to FLAC with FFmpeg), the profiles of
    /// PAK/sndProfiles.pak and the music of mp3/ (to FLAC too) into <ASSETS_SRC>/sound/
    Sound {
        /// Game installation directory
        #[arg(long, default_value = "OriginalGame")]
        game_dir: PathBuf,
        /// The masters' directory (stage A)
        #[arg(
            long = "assets-src",
            value_name = "ASSETS_SRC",
            default_value = "assets-src"
        )]
        out: PathBuf,
        /// Convert only the sample with this id (repeatable)
        #[arg(long = "sample", value_name = "ID")]
        only: Vec<usize>,
    },
    /// Convert the strings of scripts/us/global.res into the Fluent file <ASSETS_SRC>/text/en-US/global.ftl
    Text {
        /// Game installation directory
        #[arg(long, default_value = "OriginalGame")]
        game_dir: PathBuf,
        /// The masters' directory (stage A)
        #[arg(
            long = "assets-src",
            value_name = "ASSETS_SRC",
            default_value = "assets-src"
        )]
        out: PathBuf,
    },
    /// Convert the loading and save screens (BMP to PNG), the menus' pictures, the three pictures
    /// of Sacred.exe, the fonts and the credits into <ASSETS_SRC>/ui/
    Ui {
        /// Game installation directory
        #[arg(long, default_value = "OriginalGame")]
        game_dir: PathBuf,
        /// The masters' directory (stage A)
        #[arg(
            long = "assets-src",
            value_name = "ASSETS_SRC",
            default_value = "assets-src"
        )]
        out: PathBuf,
    },
    /// Convert the NetScript bytecode of the 20 trees of bin/ into one tree file each under
    /// <ASSETS_SRC>/netscript/, with each tree's Luau sources in a directory of its own
    Netscript {
        /// Game installation directory
        #[arg(long, default_value = "OriginalGame")]
        game_dir: PathBuf,
        /// The masters' directory (stage A)
        #[arg(
            long = "assets-src",
            value_name = "ASSETS_SRC",
            default_value = "assets-src"
        )]
        out: PathBuf,
        /// Also write a readable listing of each tree (`<tree>.txt`) and of its functions'
        /// structured flow (`<tree>.flow.txt`), about 130 MB each in all
        #[arg(long)]
        listing: bool,
    },
    /// Convert the creature, weapon, item, motion and trigger tables, the data tables of bin/, and
    /// the combat arts, the creatures' voices, idle noises and portraits, the bosses' drops, the
    /// drops' runes, the weather's rolls, the figures of the choice of the hero, the interface's
    /// images and the types' names of Sacred.exe into RON files under <ASSETS_SRC>/tables/
    Tables {
        /// Game installation directory
        #[arg(long, default_value = "OriginalGame")]
        game_dir: PathBuf,
        /// The masters' directory (stage A)
        #[arg(
            long = "assets-src",
            value_name = "ASSETS_SRC",
            default_value = "assets-src"
        )]
        out: PathBuf,
    },
    /// Convert the hero templates of Templates/, and the two heroes that the installation ships
    /// in save/ for the Underworld campaign, into hero files under <ASSETS_SRC>/heroes/ with their
    /// index heroes.ron
    Heroes {
        /// Game installation directory
        #[arg(long, default_value = "OriginalGame")]
        game_dir: PathBuf,
        /// The masters' directory (stage A)
        #[arg(
            long = "assets-src",
            value_name = "ASSETS_SRC",
            default_value = "assets-src"
        )]
        out: PathBuf,
    },
    /// Convert the WMV cutscenes of movie/ into lossless masters under <ASSETS_SRC>/video/ with
    /// FFmpeg: FFV1 and FLAC in Matroska, which build encodes into AV1 and Opus WebM
    Video {
        /// Game installation directory
        #[arg(long, default_value = "OriginalGame")]
        game_dir: PathBuf,
        /// The masters' directory (stage A)
        #[arg(
            long = "assets-src",
            value_name = "ASSETS_SRC",
            default_value = "assets-src"
        )]
        out: PathBuf,
        /// Convert only the cutscene with this name, such as intro (repeatable)
        #[arg(long = "movie", value_name = "NAME")]
        only: Vec<String>,
    },
}

/// The extractions' names, in the order that `all` and `install` run them.
const EXTRACTIONS: [&str; 10] = [
    "textures",
    "models",
    "world",
    "sound",
    "text",
    "video",
    "ui",
    "netscript",
    "tables",
    "heroes",
];

/// The extractions of the installation `game_dir` into the masters' directory `src`, whole, in
/// [`EXTRACTIONS`]' order.
fn extractions(game_dir: &Path, src: &Path) -> [Command; 10] {
    let (game_dir, out) = (game_dir.to_path_buf(), src.to_path_buf());
    [
        Command::Textures {
            game_dir: game_dir.clone(),
            out: out.clone(),
        },
        Command::Models {
            game_dir: game_dir.clone(),
            out: out.clone(),
            only: Vec::new(),
        },
        Command::World {
            game_dir: game_dir.clone(),
            out: out.clone(),
            sector: None,
        },
        Command::Sound {
            game_dir: game_dir.clone(),
            out: out.clone(),
            only: Vec::new(),
        },
        Command::Text {
            game_dir: game_dir.clone(),
            out: out.clone(),
        },
        Command::Video {
            game_dir: game_dir.clone(),
            out: out.clone(),
            only: Vec::new(),
        },
        Command::Ui {
            game_dir: game_dir.clone(),
            out: out.clone(),
        },
        Command::Netscript {
            game_dir: game_dir.clone(),
            out: out.clone(),
            listing: false,
        },
        Command::Tables {
            game_dir: game_dir.clone(),
            out: out.clone(),
        },
        Command::Heroes { game_dir, out },
    ]
}

/// `x,y` of a grid position.
fn parse_position(text: &str) -> Result<(u32, u32), String> {
    let (x, y) = text.split_once(',').ok_or("expected X,Y")?;
    let number = |s: &str| s.trim().parse::<u32>().map_err(|e| format!("{s}: {e}"));
    Ok((number(x)?, number(y)?))
}

impl Command {
    /// The installation directory of a command that reads one.
    fn game_dir_mut(&mut self) -> Option<&mut PathBuf> {
        match self {
            Command::All { game_dir, .. }
            | Command::Verify { game_dir }
            | Command::Textures { game_dir, .. }
            | Command::Models { game_dir, .. }
            | Command::World { game_dir, .. }
            | Command::Sound { game_dir, .. }
            | Command::Text { game_dir, .. }
            | Command::Video { game_dir, .. }
            | Command::Ui { game_dir, .. }
            | Command::Netscript { game_dir, .. }
            | Command::Tables { game_dir, .. }
            | Command::Heroes { game_dir, .. } => Some(game_dir),
            Command::Build { .. }
            | Command::Coverage
            | Command::Install { .. }
            | Command::Locate { .. } => None,
        }
    }

    /// The command's short name, recorded in the assets writer lock.
    fn name(&self) -> &'static str {
        match self {
            Command::All { .. } => "all",
            Command::Build { .. } => "build",
            Command::Coverage => "coverage",
            Command::Install { .. } => "install",
            Command::Locate { .. } => "locate",
            Command::Verify { .. } => "verify",
            Command::Textures { .. } => "textures",
            Command::Models { .. } => "models",
            Command::World { .. } => "world",
            Command::Sound { .. } => "sound",
            Command::Text { .. } => "text",
            Command::Ui { .. } => "ui",
            Command::Netscript { .. } => "netscript",
            Command::Tables { .. } => "tables",
            Command::Heroes { .. } => "heroes",
            Command::Video { .. } => "video",
        }
    }

    /// Output directories this command writes, each covered by the exclusive assets lock.
    fn write_targets(&self) -> Vec<PathBuf> {
        match self {
            Command::All {
                assets_src, out, ..
            }
            | Command::Build {
                assets_src, out, ..
            } => vec![assets_src.clone(), out.clone()],
            Command::Textures { out, .. }
            | Command::Models { out, .. }
            | Command::World { out, .. }
            | Command::Sound { out, .. }
            | Command::Text { out, .. }
            | Command::Ui { out, .. }
            | Command::Netscript { out, .. }
            | Command::Tables { out, .. }
            | Command::Heroes { out, .. }
            | Command::Video { out, .. } => vec![out.clone()],
            Command::Install { out, .. } => out
                .clone()
                .or_else(opensacred_data::converted::assets_dir)
                .into_iter()
                .collect(),
            Command::Coverage | Command::Locate { .. } | Command::Verify { .. } => Vec::new(),
        }
    }

    /// The manifest a run records: the installation, the output directory, the command's name,
    /// and whether the run writes all of its outputs.
    fn manifest(&self) -> Option<(&PathBuf, &PathBuf, &'static str, bool)> {
        Some(match self {
            Command::Textures { game_dir, out } => (game_dir, out, "textures", true),
            Command::Models {
                game_dir,
                out,
                only,
            } => (game_dir, out, "models", only.is_empty()),
            Command::World {
                game_dir,
                out,
                sector,
            } => (game_dir, out, "world", sector.is_none()),
            Command::Sound {
                game_dir,
                out,
                only,
            } => (game_dir, out, "sound", only.is_empty()),
            Command::Text { game_dir, out } => (game_dir, out, "text", true),
            Command::Video {
                game_dir,
                out,
                only,
            } => (game_dir, out, "video", only.is_empty()),
            Command::Ui { game_dir, out } => (game_dir, out, "ui", true),
            Command::Netscript { game_dir, out, .. } => (game_dir, out, "netscript", true),
            Command::Tables { game_dir, out } => (game_dir, out, "tables", true),
            Command::Heroes { game_dir, out } => (game_dir, out, "heroes", true),
            Command::All { .. }
            | Command::Build { .. }
            | Command::Coverage
            | Command::Install { .. }
            | Command::Locate { .. }
            | Command::Verify { .. } => return None,
        })
    }
}

fn main() -> Result<ExitCode> {
    let cli = Cli::parse();
    if cli.abort_on_stdin_eof {
        ffmpeg::watch_stdin_eof();
    }
    let mut command = cli.command;
    // Without `--game-dir` and `OriginalGame/`, the player's installation (#1496).
    if let Some(game_dir) = command.game_dir_mut() {
        let (dir, found) = locate::resolve(std::mem::take(game_dir));
        if let Some(place) = found {
            println!(
                "the {} installation in {}",
                place.release.name(),
                dir.display()
            );
        }
        *game_dir = dir;
    }
    let _assets_lock = lock::acquire_many(&command.write_targets(), command.name())?;
    match command {
        Command::All {
            game_dir,
            assets_src,
            out,
            force,
        } => {
            let start = Instant::now();
            let src = assets_src;
            let converter = manifest::converter()?;
            for command in extractions(&game_dir, &src) {
                if let Some((game_dir, out, name, _)) = command.manifest()
                    && !force
                    && manifest::up_to_date(game_dir, out, name, &converter)?
                {
                    println!("{name}: up to date");
                    continue;
                }
                if let Some(code) = step(command)? {
                    return Ok(code);
                }
            }
            if let Some(code) = step(Command::Build {
                assets_src: src,
                out,
                force,
            })? {
                return Ok(code);
            }
            println!("all done in {:.1} s", start.elapsed().as_secs_f64());
            Ok(ExitCode::SUCCESS)
        }
        command => run(command),
    }
}

/// Runs a step of `all` or `install`: its code where it did not succeed, for the chain to stop
/// with, else none.
fn step(command: Command) -> Result<Option<ExitCode>> {
    let code = run(command)?;
    Ok((code != ExitCode::SUCCESS).then_some(code))
}

/// Runs a command, then records its manifest, or forgets it after a run that wrote only some of
/// the outputs.
fn run(command: Command) -> Result<ExitCode> {
    let target = command
        .manifest()
        .map(|(game_dir, out, name, full)| (game_dir.clone(), out.clone(), name, full));
    let code = execute(command)?;
    if let Some((game_dir, out, name, full)) = target {
        if full {
            let recorded = manifest::record(&game_dir, &out, name)?;
            println!(
                "{name}: {} outputs recorded in {}",
                recorded.outputs.len(),
                out.join(manifest::DIR).display()
            );
        } else {
            manifest::forget(&out, name)?;
        }
    }
    Ok(code)
}

fn execute(command: Command) -> Result<ExitCode> {
    match command {
        Command::All { .. } => unreachable!("`all` runs the other commands"),
        Command::Build {
            assets_src,
            out,
            force,
        } => {
            let start = Instant::now();
            let summary = build::build(&assets_src, &out, force)?;
            println!(
                "build: {} masters, {} built, {} up to date, {} left out (what the game never reads), {} removed -> {} archives in {} in {:.1} s",
                summary.masters,
                summary.built,
                summary.kept,
                summary.left_out,
                summary.removed,
                summary.archives,
                out.display(),
                start.elapsed().as_secs_f64()
            );
            Ok(ExitCode::SUCCESS)
        }
        Command::Coverage => {
            let coverage = coverage::coverage()?;
            println!(
                "{} files converted, {} in part, {} used in development, {} not yet; the \
                 converter reads {} of them",
                coverage.converted,
                coverage.partial.len(),
                coverage.development,
                coverage.pending.len(),
                coverage.read,
            );
            for (path, missing) in &coverage.partial {
                println!("  in part: {path} (missing: {missing})");
            }
            let mut pending: Vec<(&str, usize)> = Vec::new();
            for (_, what) in &coverage.pending {
                match pending.iter_mut().find(|(w, _)| w == what) {
                    Some((_, n)) => *n += 1,
                    None => pending.push((what, 1)),
                }
            }
            for (what, n) in pending {
                println!("  not yet: {what} ({n} files)");
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Install {
            game_dir,
            out,
            json,
        } => install_command(game_dir, out, json),
        Command::Locate { json } => locate_command(json),
        Command::Verify { game_dir } => {
            let manifest = verify::parse_manifest(verify::GOG_MANIFEST)?;
            let steam = verify::parse_manifest(verify::STEAM_MANIFEST)?;
            let report = verify::verify(&game_dir, &manifest, &steam)?;
            const SHOWN: usize = 20;
            for (path, problem) in report.problems.iter().take(SHOWN) {
                eprintln!("{path}: {problem}");
            }
            if report.problems.len() > SHOWN {
                eprintln!("... and {} more", report.problems.len() - SHOWN);
            }
            // The release: the GOG one, or the Steam one where any of its own files is found.
            let release = if report.variants.is_empty() {
                "the GOG 2.28 manifest".to_owned()
            } else {
                format!(
                    "the 2.28 manifests, {} of them the Steam release's own",
                    report.variants.len()
                )
            };
            println!(
                "{} of {} files match {release} ({:.2} GiB read)",
                manifest.len() - report.problems.len(),
                manifest.len(),
                report.bytes as f64 / f64::from(1 << 30),
            );
            Ok(if report.problems.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            })
        }
        Command::Textures { game_dir, out } => {
            let start = Instant::now();
            for (pak, dir_name) in textures::PAKS {
                let dst = textures::output_dir(&out, dir_name);
                let summary = textures::convert_pak(&game_dir.join(pak), &dst)?;
                println!(
                    "{pak}: {} textures ({} ARGB4444, {} BGRA8888), {} empty -> {}",
                    summary.argb4444 + summary.bgra8888,
                    summary.argb4444,
                    summary.bgra8888,
                    summary.empty,
                    dst.display(),
                );
                if summary.repaired_textures > 0 {
                    println!(
                        "  repaired: {} texels in {} textures (the lavas' frames, a menu's tile, the blacksmith's apron)",
                        summary.repaired_texels, summary.repaired_textures,
                    );
                }
            }
            println!("done in {:.1} s", start.elapsed().as_secs_f64());
            Ok(ExitCode::SUCCESS)
        }
        Command::Models {
            game_dir,
            out,
            only,
        } => {
            let start = Instant::now();
            let textures = models::TextureIndex::read(&game_dir)?;
            for (pak, dir_name) in models::PAKS {
                let dst = models::output_dir(&out, dir_name);
                let summary = models::convert_pak(&game_dir.join(pak), &dst, &textures, &only)?;
                let s = summary.stats;
                println!(
                    "{pak}: {} models, {} motions -> {}\n  {} meshes ({} helper meshes left out), \
                     {} primitives, {} vertices ({} of Granny's rendering states, {} of them \
                     positions no corner uses), {} triangles\n  replaced: {} zero normals; \
                     reduced to 4 influences: {} vertices; outer scale/shear nodes: {} bones, \
                     sampled for shear: {} tracks\n  embedded textures: {} written into the file, {} \
                     bound to texture.pak by name; texture materials without image: {} not in \
                     texture.pak\n  {} animations, {} tracks, {} keyframes; left out: {} tracks of \
                     bones the model lacks, {} second tracks of a bone; held in the bind pose: {} \
                     bones; {} keys where a rotation curve jumps",
                    summary.models,
                    summary.motions,
                    dst.display(),
                    s.meshes,
                    s.helper_meshes,
                    s.primitives,
                    s.vertices,
                    s.state_vertices,
                    s.unused_positions,
                    s.triangles,
                    s.zero_normals,
                    s.reduced_vertices,
                    s.sheared_bones,
                    s.sheared_tracks,
                    s.embedded_textures,
                    s.twinned_textures,
                    s.unnamed_textures,
                    s.animations,
                    s.tracks,
                    s.keyframes,
                    s.unbound_tracks,
                    s.duplicate_tracks,
                    s.rest_tracks,
                    s.rotation_jumps,
                );
                if summary.repaired_models > 0 {
                    println!(
                        "  repaired: {} positions in {} models (the dwarf's earth amulet, a cannon's \
                         strap, the dragons' tails, the claws' sockets)",
                        summary.repaired_positions, summary.repaired_models,
                    );
                }
                for warning in &summary.warnings {
                    eprintln!("warning: {warning}");
                }
            }
            println!("done in {:.1} s", start.elapsed().as_secs_f64());
            Ok(ExitCode::SUCCESS)
        }
        Command::World {
            game_dir,
            out,
            sector,
        } => {
            let start = Instant::now();
            let summary = world::convert(&game_dir, &out, sector)?;
            println!(
                "world: {} sectors ({:.1} MB), {} floor overlays, {} static objects ({} with a \
                 sprite, {} miniatures) -> {}\n  {} sprites assembled from {} atlases, {} atlases \
                 of the miniatures; {} tile sheets without an image",
                summary.sectors,
                summary.bytes as f64 / 1e6,
                summary.overlays,
                summary.statics,
                summary.sprite_statics,
                summary.miniatures,
                world::output_dir(&out).display(),
                summary.sprites,
                summary.assembled_from,
                summary.atlases,
                summary.missing_sheets,
            );
            println!("done in {:.1} s", start.elapsed().as_secs_f64());
            Ok(ExitCode::SUCCESS)
        }
        Command::Sound {
            game_dir,
            out,
            only,
        } => {
            let start = Instant::now();
            let summary = sound::convert(&game_dir, &out, &only)?;
            println!(
                "sound: {} samples from WAV and {} from MP3 as FLAC, {} profiles, {} music files as FLAC ({} from their first frame; {:.1} MB) -> {}",
                summary.flac,
                summary.mp3,
                summary.profiles,
                summary.music,
                summary.music_trimmed,
                summary.bytes as f64 / 1e6,
                sound::output_dir(&out).display(),
            );
            println!("done in {:.1} s", start.elapsed().as_secs_f64());
            Ok(ExitCode::SUCCESS)
        }
        Command::Video {
            game_dir,
            out,
            only,
        } => {
            let start = Instant::now();
            let summary = video::convert(&game_dir, &out, &only)?;
            println!(
                "video: {} cutscenes ({:.1} MB) -> {}",
                summary.movies,
                summary.bytes as f64 / 1e6,
                video::output_dir(&out).display(),
            );
            println!("done in {:.1} s", start.elapsed().as_secs_f64());
            Ok(ExitCode::SUCCESS)
        }
        Command::Ui { game_dir, out } => {
            let summary = ui::convert(&game_dir, &out)?;
            println!(
                "ui: {} screens, {} fonts, {} texts -> {}",
                summary.screens,
                summary.fonts,
                summary.texts,
                ui::output_dir(&out).display(),
            );
            Ok(ExitCode::SUCCESS)
        }
        Command::Netscript {
            game_dir,
            out,
            listing,
        } => {
            let start = Instant::now();
            let summary = netscript::convert(&game_dir, &out, listing)?;
            println!(
                "netscript: {} trees, {} records in {} functions and the start scripts ({:.1} MB) -> {}",
                summary.trees,
                summary.records,
                summary.functions,
                summary.bytes as f64 / 1e6,
                netscript::output_dir(&out).display(),
            );
            if summary.repaired_cells > 0 {
                println!(
                    "  repaired: {} cells in {} trees (a chest's cell)",
                    summary.repaired_cells, summary.repaired_trees,
                );
            }
            for (what, trees) in &summary.repairs {
                println!("  repaired: {what} in {trees} trees");
            }
            if summary.renewed_potions > 0 {
                println!(
                    "  repaired: {} old potions made the new ones",
                    summary.renewed_potions
                );
            }
            if summary.renamed_sounds > 0 {
                println!(
                    "  repaired: {} sounds that the records named wrongly named right",
                    summary.renamed_sounds
                );
            }
            if summary.companion_waits > 0 {
                println!(
                    "  repaired: {} companions' lines waited for before the hero's",
                    summary.companion_waits
                );
            }
            for warning in &summary.warnings {
                eprintln!("warning: {warning}");
            }
            println!("done in {:.1} s", start.elapsed().as_secs_f64());
            Ok(ExitCode::SUCCESS)
        }
        Command::Tables { game_dir, out } => {
            let summary = tables::convert(&game_dir, &out)?;
            println!(
                "tables: {} creatures, {} weapons, {} items, {} motions, {} triggers, {} files of bin/, {} spells, {} weapon arts, {} voices, {} and {} idle noises, {} portraits, {} figures, {} runes, {} images of the interface, {} types' names -> {}",
                summary.creatures,
                summary.weapons,
                summary.items,
                summary.motions,
                summary.triggers,
                summary.bin_tables,
                summary.spells,
                summary.weapon_arts,
                summary.voices,
                summary.idle_noises.0,
                summary.idle_noises.1,
                summary.portraits,
                summary.figures,
                summary.runes,
                summary.ui_images,
                summary.type_names,
                tables::output_dir(&out).display(),
            );
            Ok(ExitCode::SUCCESS)
        }
        Command::Heroes { game_dir, out } => {
            let templates = heroes::convert(&game_dir, &out)?;
            println!(
                "heroes: {templates} templates -> {}",
                heroes::output_dir(&out).display(),
            );
            Ok(ExitCode::SUCCESS)
        }
        Command::Text { game_dir, out } => {
            let summary = text::convert(&game_dir, &out)?;
            println!(
                "text: {} strings ({:.1} MB of Fluent) -> {}",
                summary.strings,
                summary.bytes as f64 / 1e6,
                text::output_dir(&out).display(),
            );
            if summary.repaired_strings + summary.added_strings > 0 {
                println!(
                    "  repaired: {} words in {} strings; added: {} strings (docs/02 §8)",
                    summary.repaired_words, summary.repaired_strings, summary.added_strings,
                );
            }
            for warning in &summary.warnings {
                eprintln!("warning: {warning}");
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}

/// What `locate` found at a place: the release, the directory, and the files that do not match
/// the manifests, none for a place not checked.
#[derive(serde::Serialize)]
struct Located {
    release: locate::Release,
    dir: PathBuf,
    checked: bool,
    problems: Vec<String>,
}

/// `locate`: each place found checked against the manifests until one passes, which is the
/// installation; with `json`, `{"installation": dir or null, "places": [...]}` on stdout.
fn locate_command(json: bool) -> Result<ExitCode> {
    let manifest = verify::parse_manifest(verify::GOG_MANIFEST)?;
    let steam = verify::parse_manifest(verify::STEAM_MANIFEST)?;
    let mut found = None;
    let mut located = Vec::new();
    for place in locate::places() {
        let checked = found.is_none();
        let problems = if checked {
            verify::verify(&place.dir, &manifest, &steam)?
                .problems
                .iter()
                .map(|(path, problem)| format!("{path}: {problem}"))
                .collect()
        } else {
            Vec::new()
        };
        if checked && problems.is_empty() {
            found = Some(place.dir.clone());
        }
        located.push(Located {
            release: place.release,
            dir: place.dir,
            checked,
            problems,
        });
    }
    if json {
        let report = serde_json::json!({ "installation": found, "places": located });
        println!("{report}");
    } else {
        for place in &located {
            let state = match (place.checked, place.problems.len()) {
                (false, _) => "not checked".to_owned(),
                (true, 0) => "matches the manifests".to_owned(),
                (true, n) => format!(
                    "{n} files missing or changed, such as {}",
                    place.problems[0]
                ),
            };
            println!("{} {}: {state}", place.release.name(), place.dir.display());
        }
        match &found {
            Some(dir) => println!("installation: {}", dir.display()),
            None => println!("no installation of Sacred Gold 2.28 found"),
        }
    }
    Ok(if found.is_some() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

/// `install`: the run, its error told as a line of the progress too.
fn install_command(
    game_dir: Option<PathBuf>,
    out: Option<PathBuf>,
    json: bool,
) -> Result<ExitCode> {
    let progress = install::Progress { json };
    let result = install_run(game_dir, out, progress);
    if let Err(e) = &result {
        progress.tell(&install::Line::Error {
            message: format!("{e:#}"),
        });
    }
    result
}

fn install_run(
    game_dir: Option<PathBuf>,
    out: Option<PathBuf>,
    progress: install::Progress,
) -> Result<ExitCode> {
    let start = Instant::now();
    progress.stage("verify");
    let (game_dir, release) = install::installation(game_dir)?;
    println!(
        "the {} installation in {}",
        release.name(),
        game_dir.display()
    );
    let out = match out {
        Some(out) => out,
        None => install::default_out()?,
    };
    let work = install::Work::start(&out, install::NEEDED_BYTES)?;
    for (command, name) in extractions(&game_dir, &work.masters())
        .into_iter()
        .zip(EXTRACTIONS)
    {
        progress.stage(name);
        if let Some(code) = step(command)? {
            return Ok(code);
        }
    }
    progress.stage("build");
    if let Some(code) = step(Command::Build {
        assets_src: work.masters(),
        out: work.assets(),
        force: true,
    })? {
        return Ok(code);
    }
    work.finish(&opensacred_data::converted::Converted {
        asset_format: opensacred_data::converted::ASSET_FORMAT_VERSION,
        version: env!("OPENSACRED_VERSION").to_owned(),
        release: match release {
            locate::Release::Gog => "gog",
            locate::Release::Steam => "steam",
        }
        .to_owned(),
    })?;
    progress.tell(&install::Line::Done { assets: &out });
    println!("install done in {:.1} s", start.elapsed().as_secs_f64());
    Ok(ExitCode::SUCCESS)
}
