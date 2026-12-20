# OpenSacred

[![Claude Code usage](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fzarcsis%2FOpenSacred%2Fbadges%2Fusage.json)](docs/usage.md)

An open-source engine for **Sacred Gold** (Sacred and its expansion Underworld, the GOG or Steam release 2.28), written in Rust on [Bevy](https://bevyengine.org/). The goal is to play Sacred and Underworld comfortably on modern hardware: Windows 11 x64 at 4K first, later Linux, macOS on Apple silicon and Android. Native builds from source already run, unofficially, on Linux x86-64 ([Playing on Linux](#playing-on-linux)) and on a Mac with Apple silicon ([Playing on macOS](#playing-on-macos)).

OpenSacred contains none of the game's files. You need your own copy of Sacred Gold from GOG or Steam:

- an offline converter reads your installation once and turns its assets into open formats in two stages: the masters (PNG, glTF, FLAC, FFV1 video, RON and postcard, Fluent, the scripts translated into Luau), then the game's assets made from them (KTX2, Ogg Opus, AV1/Opus WebM, Luau bytecode) and packed into ZIP archives;
- the engine reads only the game's assets;
- the game's rules are reimplemented from documented behavior ([docs/re/](docs/re/)); deliberate deviations from the original are recorded in [docs/decisions/](docs/decisions/).

Multiplayer comes after version 1.0; until then there is no networking. Original save files are not loaded. The full rationale is in [PLAN.md](PLAN.md).

## Status

| Milestone | State |
|---|---|
| M0 Foundation: Cargo workspace, CI, the SHA-256 manifest of the reference installation | done |
| M1 Converter: textures, Granny models and animations → glTF, world sectors, sound, texts, videos, interface, tables, hero templates, scripts | done |
| M2 Vertical slice: streamed sectors with ground, water and objects, the hero walking and running, the start script's NPCs, footsteps, music and ambience, day and night, the buildings' insides, the original's cursor; menus, settings, a console and remote control | done |
| M3 Rules: the Ghidra project and an emulator that runs the original's own formulas to check ours against; the converter's two stages and the game's packed assets; the world's creatures spawned and living as in the original, the followers and the summonings; the fight of the creatures and the hero (health, death, experience and levels, the combat arts and the spells); what the killed drop, and picking it up | done |
| M4 Quests and world: the scripts translated into Luau and run through the play (the quests, the triggers, the timers, the teleports, the world's changes), the dialogues and the icons over the creatures, the townsfolk's day, the weather's choice | done |
| M5 UI and effects: the original's main menu and choice of the hero, the difficulty levels, the interface over the world, the inventory, the character's sheet, the trade and the blacksmith, the quest log and the maps, the effects, the weather drawn, the sound by the profiles, the movies, the saves | done |
| M6 Version 1.0 for Windows 11: the settings' menu, 4K and HiDPI, polish, the Underworld campaign's script forms, the difficulty's chances in the creatures' minds, the campaigns played through | its issues done; every subsystem's audit, a review of the architecture and the maintainer's play-through before version 1.0 |
| M7 HD assets and mods: upscaling and the HD packs, built by the converter's second stage; mods that the player turns on, the game's own among them | research begun; after version 1.0 |
| M8 Platforms: Linux, macOS on Apple silicon, Android, the gamepad | after version 1.0; native builds from source run already on Linux and macOS, unofficially |
| M9 Multiplayer: the campaigns played together over the network | after version 1.0 |

The game has the saves, the trade, the smith and the character's sheet; whether both campaigns play through to their ends is what the maintainer's play-through before version 1.0 checks. What is still missing is in the [issues](https://github.com/zarcsis/OpenSacred/issues), and where the game departs from the original on purpose, in [docs/decisions/](docs/decisions/). The plan and the queue are in [PLAN.md](PLAN.md), §9–§10, and in the [milestones](https://github.com/zarcsis/OpenSacred/milestones).

## Playing a release

Each release on the [Releases](https://github.com/zarcsis/OpenSacred/releases) page carries `OpenSacred-vX.Y.Z-windows-x64.7z`: unpack it into a folder of its own and run `opensacred-game.exe`. At its first start the game finds your GOG or Steam installation of Sacred Gold 2.28 (English), or asks for its folder, and makes its assets from it once, which takes some minutes and 11 GB of free disk space for its time; they stay in `%LOCALAPPDATA%\OpenSacred\assets`. The archive holds no file of the game; its `README.txt` says the rest.

Before you play:

- it is a version before 1.0: both campaigns play through to their ends in driven runs, the maintainer's own play-through is still ahead, and you will meet bugs; [report them](CONTRIBUTING.md);
- it takes Sacred Gold 2.28 in English, GOG's or Steam's: the converter refuses other languages and versions;
- the release archive runs on Windows 11 x64; on Linux x86-64 and on a Mac with Apple silicon a native build from source runs too, unofficially until M8 ([Playing on Linux](#playing-on-linux), [Playing on macOS](#playing-on-macos)); the gamepad comes after version 1.0;
- the original's saves are not loaded, and there is no multiplayer before version 1.0;
- where it departs from the original on purpose is listed in [docs/decisions/](docs/decisions/).

## Requirements

- **The game:** your own copy of Sacred Gold 2.28 (English) from GOG or Steam. The converter checks it against the embedded SHA-256 manifests ([docs/manifest-gog-2.28.txt](docs/manifest-gog-2.28.txt), and [docs/manifest-steam-2.28.txt](docs/manifest-steam-2.28.txt) for the four files in which the Steam release differs); other builds are not supported. The development tools (the oracle, the original's driver) take the GOG release alone.
- **Rust:** [rustup](https://rustup.rs/); the exact toolchain is pinned in [rust-toolchain.toml](rust-toolchain.toml) and installs automatically.
- **Windows:** Visual Studio Build Tools 2026 with the "Desktop development with C++" workload and the Windows SDK. The workspace links with `rust-lld` ([.cargo/config.toml](.cargo/config.toml)).
- **CMake** in `PATH`: the game's build compiles libopus with it.
- **FFmpeg** in `PATH`: the converter runs it for the sound, the videos and a few textures.
- **Cargo tools** for development: `cargo install cargo-nextest cargo-deny`, and `cargo-mutants` for mutation testing ([docs/03-toolchain.md](docs/03-toolchain.md), §3.4).
- **[uv](https://docs.astral.sh/uv/)** for the Python tools in [tools/](tools/README.md), the Claude Code hooks and the tests that cross-check against the research scripts: it installs Python 3.15 and the packages of [pyproject.toml](pyproject.toml) for the project alone, never into the system's Python; `uv run python -I <script>`.

The full tool list is in [docs/03-toolchain.md](docs/03-toolchain.md).

## Getting started

### Playing on Linux

Linux is unofficial until M8 brings it: the releases carry the Windows build alone, and CI builds and tests the game on Linux but nobody plays it there before version 1.0, so [reports](CONTRIBUTING.md) are welcome.

Use an X11 or XWayland desktop and a Vulkan driver for your GPU. Building requires a C/C++ toolchain, CMake, pkg-config and the ALSA and libudev development files. Install FFmpeg with the SVT-AV1 and Opus encoders for the conversion. On CachyOS and Arch these build and media dependencies are available as `base-devel cmake pkgconf alsa-lib systemd ffmpeg`.

From the repository root, build both programs into the same directory and start the native game:

```sh
cargo build --locked --release -p opensacred-convert -p opensacred-game --features opensacred-game/packaged
./target/release/opensacred-game
```

At first launch, OpenSacred checks Steam's libraries, the native, Flatpak and Snap ones. For a GOG copy or a moved installation, choose the folder containing `Sacred.exe` in the desktop folder picker. To prepare the assets from a terminal before opening the game, run `./target/release/opensacred-convert install --game-dir "/path/to/Sacred Gold"`. Both paths use the same assets under `$XDG_DATA_HOME/OpenSacred/assets` (default `~/.local/share/OpenSacred/assets`). Allow 11 GiB free there for conversion.

### Playing on macOS

macOS on Apple silicon is unofficial until M8 brings it: the releases carry no Mac build and CI builds none, but a player's build from source played natively on an Apple M1 Max under macOS 27.0 ([#3937](https://github.com/zarcsis/OpenSacred/discussions/3937)), so [reports](CONTRIBUTING.md) are welcome. Intel Macs are not a target.

Building requires Apple's command line tools (`xcode-select --install`) and CMake; install FFmpeg with the SVT-AV1 and Opus encoders for the conversion. Build both programs with the same `cargo build` command as on Linux. The game's first start does not yet find an installation on a Mac or ask for its folder ([#3953](https://github.com/zarcsis/OpenSacred/issues/3953), [#3955](https://github.com/zarcsis/OpenSacred/issues/3955)), so make the assets from a terminal first, then start the game:

```sh
./target/release/opensacred-convert install --game-dir "/path/to/Sacred Gold"
./target/release/opensacred-game
```

The assets go to `~/.local/share/OpenSacred/assets` until the system's directories under `~/Library` come ([#3954](https://github.com/zarcsis/OpenSacred/issues/3954)); allow 11 GiB free there for conversion.

### Development build

```bash
git clone https://github.com/zarcsis/OpenSacred.git
cd OpenSacred
# The converter finds your GOG or Steam installation by the registry; a copy or link of it
# in OriginalGame/ (ignored by Git) or --game-dir <path> overrides that.
cargo run --release -p opensacred-convert -- verify   # check the installation against the manifest
cargo run --release -p opensacred-convert -- all      # extract everything into assets-src/, then build the game's assets/ (both ignored by Git)
cargo run --release -p opensacred-game                # the game, from its menu
```

In the game the left button moves, speaks to a creature that has something to say and attacks a hostile one (with Ctrl it strikes at once), the right button makes the selected combat art, Shift held walks rather than runs, I opens the inventory, L the quest book, M the world map, Tab held the overview map, Space drinks a healing potion from the belt (Shift the yellow one) and Q, W, E and R the other potions, B gives a healing potion to a follower, 1 to 5 choose the weapon set and 6 to 0 the art slot, F1 to F6 the arts bound to them on the spells page, the wheel zooms, Esc pauses with the pause menu and P under the pause's window, H lists the keys, F7 shows the debug overlay, F12 the log, F11 switches between borderless full screen and a window, and the key under Esc opens the console; `controls.toml` beside the settings moves any of them.

The converter works in two stages. The extractions `textures`, `models`, `world`, `sound`, `text`, `video`, `ui`, `tables`, `heroes` and `netscript` write the masters into `assets-src/`; `build` makes the game's `assets/` from them, packed into ZIP archives by kind, and remakes only those whose masters changed. `all` runs every extraction in order, skipping those whose output is up to date (`--force` runs them all), then `build`; `install` is the player's run, which the game starts at its first start: the installation found and checked, the extractions and `build` into a working directory, and the assets put in place whole (`%LOCALAPPDATA%\OpenSacred\assets` by default). `locate` names the GOG or Steam installation it finds, `verify` checks it and `coverage` tells what becomes of each of its files. `--help` describes each. The game takes `--class` (a game at once, skipping the menu), `--sector X,Y`, `--zoom`, `--time HH:MM`, `--windowed`/`--borderless`, `--width`/`--height`, `--mute`, `--settings`, `--log-file`, `--screenshot`, `--benchmark`, `--exec` and `--remote`; its `--help` lists the rest.

The converted assets are made from your copy of the game. Keep them for yourself: do not publish or share them (see [docs/08-risks-legal.md](docs/08-risks-legal.md)).

## Repository layout

| Path | Contents |
|---|---|
| `crates/opensacred-formats` | readers of the original formats (PAK, TEX, GRN, sectors, NetScript, `global.res`, AMH); parsing only |
| `crates/opensacred-rules` | the game's rules with no engine: spawning, the fight's formulas, the ways, the creatures' minds and casts, the arrows, the horses, the drops and the containers, the combat arts, the runes' exchange, the combos and the spells, the quests' state and rewards, the regions' kills, the land explored, the backpack, the equipment and the item sets' bonuses, the potions and the weapon sets, the trade and the smith, the weather, the music, the particles, the undead and the scripts' Pong |
| `crates/opensacred-scripts` | the runtime of the scripts translated into Luau, sandboxed |
| `crates/opensacred-data` | open-format types shared by the converter and the game, the game's ZIP archives and KTX2 textures |
| `crates/opensacred-convert` | the converter CLI |
| `crates/opensacred-game` | the game on Bevy |
| `crates/opensacred-locate` | finding the installation: the player's GOG or Steam one for the converter, the developer's GOG one for the development tools and the tests |
| `crates/opensacred-oracle` | development only: the developer's own `Sacred.exe` in the Unicorn emulator, running the original's fight formulas to record the vectors the rules' tests compare with |
| `crates/opensacred-docs` | development only: the map of the code ([docs/11-code-map.md](docs/11-code-map.md)) and the tests that keep the documents and the comments in line with the tree |
| `docs/` | design documents, format descriptions, recovered behavior, decisions |
| `release/` | the release archive's own files: its read-me, the configuration and template of the crates' licenses, the Fira Mono font's license |
| `tools/` | research scripts (the reference prototypes for the Rust readers), the Ghidra project's scripts, the game's remote-control client, the original's driver under Frida, the release's FFmpeg build, and the process scripts (taking an issue, usage, stacked pull requests, the daily dependency update) |
| `.claude/skills/` | the project skills of Claude Code: running and driving the game and the original |

## Tests

```bash
cargo nextest run --workspace                       # without the game files, as in CI
cargo nextest run --workspace --run-ignored all     # plus the tests on OriginalGame/, the Python prototypes and the GPU
cargo run --release -p opensacred-oracle --features emulator                  # record the original's fight formulas (docs/03 §3.4)
cargo nextest run -p opensacred-rules --run-ignored only -E 'binary(oracle)'   # the rules' formulas against them
uv run python -I tools/mutants/in_diff.py origin/main --out <diff>   # a change's diff for the mutants, its lines moved unchanged left out
cargo mutants --in-diff <diff> -p opensacred-rules -p opensacred-data -p opensacred-formats --test-package opensacred-rules,opensacred-data,opensacred-formats   # the mutants of a change's lines, as CI's Mutants check (docs/03 §3.4)
cargo clippy --workspace --all-targets -- -D warnings
cargo deny check                                    # licenses, advisories, sources
```

Tests that need the game files are marked `#[ignore]`: CI does not have them. Cross-check tests run the research scripts through `uv run python -I`.

## Documentation

| Document | Contents |
|---|---|
| [PLAN.md](PLAN.md) | the main plan: goals, decisions, architecture, milestones, risks |
| [docs/02-data-formats.md](docs/02-data-formats.md) | the original data formats and their conversion targets |
| [docs/03-toolchain.md](docs/03-toolchain.md) | tools, workstation setup, CI, the workflow with Claude Code |
| [docs/re/](docs/re/) | the original's behavior, recovered and described by subsystem |
| [docs/decisions/](docs/decisions/) | the deliberate deviations from the original, a table per subsystem |
| [docs/08-risks-legal.md](docs/08-risks-legal.md) | the legal policy: what the project publishes and what it never does |
| [docs/10-game-tools.md](docs/10-game-tools.md) | the game's commands, scripts and remote control |
| [docs/11-code-map.md](docs/11-code-map.md) | the map of the code: a line per source file of `crates/`, generated from the file's own header |
| [docs/12-game-reference.md](docs/12-game-reference.md) | the game's command line, commands and keys, generated from the code |
| [docs/usage.md](docs/usage.md) | how the Claude Code usage of each pull request is counted |
| [tools/README.md](tools/README.md) | the research scripts and how to run them |
| [CLAUDE.md](CLAUDE.md) | conventions for development with Claude Code |

The full index is in [PLAN.md](PLAN.md), §14.

## Contributing

Before version 1.0, reports of what goes wrong in play help most; questions and ideas go to [Discussions](https://github.com/zarcsis/OpenSacred/discussions). [CONTRIBUTING.md](CONTRIBUTING.md) tells how to report a problem, what the project cannot accept, and how a pull request is made and merged; everyone follows the [Code of Conduct](CODE_OF_CONDUCT.md). The maintainer's own process, in which Claude Code sessions work through the issues, is described in [docs/03-toolchain.md](docs/03-toolchain.md), §3.6.

## License

The code is licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option. Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions. Notices of the community projects whose facts the readers follow are in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

## Legal

OpenSacred is not affiliated with, endorsed by or sponsored by THQ Nordic, Ascaron Entertainment or GOG. "Sacred" and "Sacred Gold" are trademarks of their owner. The repository contains no files of the game and does not quote its texts; it records facts about the formats and the game's behavior. Do not attach game files or converted assets to issues or pull requests; of a screenshot, only the part that shows a problem, cropped to it. Details: [docs/08-risks-legal.md](docs/08-risks-legal.md).
