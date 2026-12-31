# Tools

## Summary

* This directory holds the Python scripts used to research the binary and data of Sacred Gold 2.28 (GOG), the Ghidra project's scripts (`ghidra/`), the process tools (`stack/`, `deps/`, `mutants/`), the guards and the Git hooks that run them (`guards/`, `githooks/`), the build of the release's FFmpeg (`ffmpeg/`), the game's remote-control client and its conformance tools (`game/`) and the original's driver (`original/`).
  The research scripts are an archive and a reference for porting the parsing logic to Rust: the product does not use Python (PLAN.md, ADR-03).
* The research scripts only read files in `OriginalGame/` and write nothing to the repository; outputs go to a path that is passed explicitly.
  The process tools work on Git and GitHub, as their rows say: `stack/stack.py` commits and pushes branches, `stack/claim.py` assigns an issue and pushes its branch, `stack/issues.py set` and `default` write issues' priorities, `deps/daily.py` pushes the update's branch and opens its pull request and the `Deps` issues.
* The scanners read the GOG executables as is.
  Only the GOG build 2.28 is supported; the network protocol is out of scope.
* The Rust converter `opensacred-convert` does the conversion; the format-parsing scripts are kept as the reference the Rust readers are cross-checked against: the tests of `opensacred-formats` that need the game files run the prototypes and compare their output record by record.

## How to run

* [uv](https://docs.astral.sh/uv/) brings the Python of the repository's own (docs/03 §2): Python 3.15 (tested on 3.15.1), uv's interpreter rather than the system's, and the packages of `pyproject.toml` at their versions in `uv.lock`, in `.venv/` at the root.
  `uv run` makes the environment on its first run and keeps it at `uv.lock`; nothing is installed by hand.
* Run from the repository root with `uv run python -I` (isolated mode): game files are untrusted data, and the interpreter must not pick up modules from data directories.
* The scripts read your own copy of the GOG installation: `OriginalGame/` by default (ignored by Git), else the GOG installation that the registry names (`common/installation.py`, #1556), or the directory given with `--game-dir`.
  Output files go to the `--out` path outside the repository.

```bash
uv run python -I tools/triage/pe_triage.py OriginalGame/Sacred.exe
uv run python -I tools/analysis/pe/fn_context.py OriginalGame/Sacred.exe --str "cEngine::simThread" --max 1
uv run python -I tools/analysis/pe/pe_deep.py OriginalGame/Sacred.exe --no-disasm --out /tmp/analysis/rtti.json
```

## The Ghidra project's scripts

`tools/ghidra/` holds the Ghidra scripts (Java, compiled by Ghidra as it runs them) that build up the local project of docs/03 §4.1, the merger of the community's names, the tool that rebuilds the project with them, and the bridge through which any MCP client reaches the pyghidra-mcp server, starting it when it is down (docs/03 §3.2).
The scripts run on the project with the server stopped and `pyghidra-mcp.paused` in the project's directory, so that no session starts it again meanwhile, and their outputs stay in the project, never in the repository.
`project.py build` runs them all, in docs/03 §4.1's order, on a project that it makes from the installation; `project.py dump` and `compare` check one project's markup against another's (#3870).

```powershell
uv run python -I tools/ghidra/project.py build --project-dir C:\Temp\GhidraNew --dump-dir C:\Temp\dumps   # a new project beside the server's
uv run python -I tools/ghidra/project.py dump --out C:\Temp\dumps --tag orig   # the server's project, from a copy (save it through MCP first)
uv run python -I tools/ghidra/project.py compare C:\Temp\dumps\Sacred.exe.orig.dump C:\Temp\dumps\Sacred.exe.rebuilt.dump
uv run python -I tools/ghidra/project.py build --replace   # in place of the server's project, the server stopped; the old one moved aside
```

One script of them on the server's project, the server stopped:

```powershell
$g = "$env:LOCALAPPDATA\Programs\Ghidra\ghidra_12.2_PUBLIC\support\analyzeHeadless.bat"
& $g "$env:USERPROFILE\GhidraProjects" OpenSacred -process Sacred.exe-d98109 -noanalysis -scriptPath tools\ghidra `
  -postScript ProjectStatsScript.java
```

| Script | What it does |
|---|---|
| `ghidra/RttiClassesScript.java` | classes from the MSVC RTTI type descriptors: the locators, the vftables, a class for each, its virtual functions and constructors moved into it |
| `ghidra/RttiStatsScript.java` | the RTTI structures and vftables the analyzers marked, the analysis options of RTTI and Function ID |
| `ghidra/community_names.py` | merges sacred-bild's named entry points and sacred-sdk's addresses into an `address<TAB>name` file outside the repository |
| `ghidra/ImportNamesScript.java` | names the functions and labels the data of such a file |
| `ghidra/MarkLibraryScript.java` | tags the functions of address ranges (`TAG:start-end`) and of the `_STL` classes |
| `ghidra/CarryNamesScript.java` | carries names and classes from another program of the project over the functions matched by their normalized bytes |
| `ghidra/ProjectStatsScript.java` | the counts: functions by the source of their names, library, in classes; classes; vftables |
| `ghidra/RenameProgramScript.java` | renames a closed program of the project |
| `ghidra/DumpMarkupScript.java` | writes a program's markup as sorted text lines: the functions with their signatures, frames, tags and variables, the comments, symbols, defined data, equates, bookmarks, data types, the references' counts |
| `ghidra/project.py` | `build`: the project rebuilt from the installation (docs/03 §4.1), its binaries (`Sacred.exe`, `GameServer.exe`, `granny.dll`) checked against the manifest, named as pyghidra-mcp named them, the community's sources fetched at pinned commits into a temporary directory; `dump`: each program's markup from a copy of a project; `compare`: two dumps' differences by kind and the functions' fields; the standard library alone, its tests `test_project.py` without Ghidra |
| `ghidra/mcp_bridge.py` | stdio MCP bridge to the shared pyghidra-mcp server: starts pyghidra-mcp when nothing answers (inside the repository or any linked worktree, or with `--auto-start`), answers `initialize` immediately during a cold start, and passes messages over Streamable HTTP; `--start` starts it alone; the standard library alone, its tests `test_mcp_bridge.py` on a fake server |

## The release's FFmpeg

`tools/ffmpeg/build.sh OUT` cross-builds on Linux with MinGW-w64 the static `ffmpeg.exe` that the release archive carries for the converter (#1499): FFmpeg under the LGPL with libopus and SVT-AV1, from the sources that `tools/ffmpeg/versions.toml` pins by their SHA-256, with only what the converter runs; `.github/workflows/ffmpeg.yml` runs it, keeps the result in the cache by the hash of `tools/ffmpeg/`, and tests the program on Windows.
`tools/ffmpeg/outdated.py` prints each source's pin and newest release, and exits with 1 when one is behind: the daily dependency update (`tools/deps/daily.py`) runs it (`AGENTS.md`, "Work order"); tests: `uv run --no-project python -I -m unittest discover -s tools/ffmpeg -p "test_*.py"`.
A new version is its pin's `version`, `url` and `sha256` changed together (`sha256sum` of the archive downloaded), then the workflow's run on the pull request.

## The game's remote control

`tools/game/remote.py` drives an `opensacred-game` started with `--remote` (docs/10 §8, docs/03 §3.7): it runs the game's commands, reads its state and log, sends the player's keys, text and clicks, and takes screenshots, through the game's Remote Protocol on `127.0.0.1`; the standard library alone.
Without `--port` it calls the game of the current worktree (or `--worktree` / `OPENSACRED_WORKTREE`), which `--remote` without a port records with its pid under `%LOCALAPPDATA%\OpenSacred\remote\` (#1397, #5873), else 15702; tests: `uv run python -I -m unittest discover -s tools/game -p "test_*.py"`.

```bash
uv run python -I tools/game/remote.py wait-state menu
uv run python -I tools/game/remote.py exec "new-game --class dwarf"
uv run python -I tools/game/remote.py wait-ready
uv run python -I tools/game/remote.py click 900 520
uv run python -I tools/game/remote.py screenshot <scratch>/shot.png
uv run python -I tools/game/remote.py wait-log "sectors" --after 0
```

`tools/game/sizes.py --out <scratch>/sizes [--scenes …] [--relations …]` runs scenes of the game at several window sizes and checks their frames by relations that need no reference frame (docs/10 §8, #5324): PASS or FAIL each, with the line that runs it again.
Its relation 7 compares each size's first frame with its local reference (`tools/game/references.py`, #5477), which `--approve` makes of the runs under `--out`; `report.html` under `--out` shows each frame beside its reference.
Its frames, dumps, logs and references stay on the machine (docs/08 §3).

`tools/game/scenario.py run FILE --out <scratch>/scenarios [--case CASE] [--twice] [--approve]` runs each case of a scenario in the game, hidden, and checks it (docs/10 §8, #5474): its run's directory holds the manifest, the events, the log and the frames, and a failed case prints the line that runs it again.
`scenario.py check RUN [--against NAME=DIR] [--approve]` checks a run of a scenario against its expectations again: PASS, FAIL or NONE each, written into the run's `findings.json`.
A frame that `matches = "reference"` is compared with its case's local reference (`--store`, #5770), which `--approve` makes of the run's frames; the run's `report.html` shows each beside its reference, and both stay on the machine (docs/08 §3).
A scenario is a TOML file of the game's script lines and of expectations on the events' channel and the commands' JSON; `scenario.py lint FILE…` reads scenarios and prints their cases' scripts.

`tools/game/clips.py --out <scratch>/clips [--types …] [--frames N]` shows every clip of every creature type on the stand and checks it by its bones' poses (docs/10 §8, #5750): that it plays, that its length is its listing's, that a looping clip closes and that an item held stays in its hand; a failure prints the line that checks its type again.
Its poses and the game's log stay on the machine (docs/08 §3).
`sizes.py`, `scenario.py`, `clips.py`, `conformance.py`, `arts.py`, `campaign.py` and `sweep.py` each accept `--coverage FILE` to merge content coverage into one RON file (`opensacred-game --coverage`) and audit the game's logs for `ERROR` and `WARN` records via `remote.py` (#7216, #7217, #7218), failing with a non-zero exit status on unexpected `ERROR` records.

`tools/game/campaign.py` (`inspect`, `prologues`, `main`, `side-quests`) parses converted quest metadata from `assets-src/netscript/` locally, drives Ancaria, Underworld, all 8 class prologues and side quests through `opensacred-game --hidden --remote`, verifies mid-quest `save`/`load` and `unsaved == []`, and writes a report classifying every quest as `PASS`, `FAIL` or `NEEDS_MANUAL` (#7218); its tests live in `tools/game/test_campaign.py` and its opening scenarios in `tools/game/scenarios/`.

`tools/game/sweep.py` (`items`, `sets`, `skills`, `arts`, `creatures`, `sectors`, `quests`, `saves`) drives composable hidden `opensacred-game --remote` sweeps across items, item sets, skills, combat arts, creatures, world sectors, quest scripts and save/load state checks from `assets-src/` tables, writing reports under `--out` (#7217); its tests live in `tools/game/test_sweep.py`.

With the original running beside the game under its driver, three more compare them (docs/03 §3.7):
- `tools/game/compare.py X,Y …` puts both heroes onto each cell and compares their creatures, and `compare.py stats --types T,… --levels L,…` makes each type at each level in both and compares their fight values (#574, #587), the game's side read from the JSON of `creatures` and `stats` (#5743);
- `tools/game/conformance.py [--suites …]` runs the suites of checks against the original, PASS or FAIL each, the experience, the hero, the stats, the drops, the places, the regeneration, the strikes, the arts and the movement (#600); `strikes` is the scenario `tools/game/scenarios/strikes.toml`, run in a game of its own (`--game`, `--game-assets`) into `--out` and replayed on the original (#5775);
- `tools/game/arts.py capture [--original] --root R --set S --classes C,…` makes each art of a class's save in one game from one start and takes its frames at fixed times after the art's clip's start (#4272) and its numbers, `numbers` and `sheets` list the two games' differences and lay their frames side by side, `pair` crops chosen frames for an issue, `levels` and `compare-levels` do the same for the hero's values by level and the arts' raises, `saves` makes the game's saves with the arts of the original's, and `hits` counts the share of an art's strikes that land in the game (#4107; the comparison of every art, #4065 to #4106).

## The original's driver

`tools/original/host.py` starts the developer's own `Sacred.exe` in the background under Frida, with `tools/original/agent.js` loaded into it, and serves the same methods on `127.0.0.1:15703`, so that `tools/game/remote.py --port 15703` drives the original as it drives the game (docs/03 §3.8, #448; the skill `original`).
The hero's combos are the command `combos`: `combos set INDEX ART:LEVEL…` makes one through the original's own `0x5813D0`, `combos select INDEX` puts it on the right button and `combos ready` fills them, and `combos` alone prints the combo that runs, its step and the mark of its uses (#1531).
One original runs on the machine: the host records its branch, worktree, pid and optional `--holder` label while it runs, and a host started meanwhile refuses, naming it (#1398); tests: `uv run python -I -m unittest discover -s tools/original -p "test_*.py"`.
The agent guards the maintainer's desktop (no low-level hooks, no focus, no topmost window, no display mode, no cursor), keeps the game drawing without the focus, counts its frames and takes its screenshots, takes the player's input as its own messages, reads the world and runs commands on the render thread, and traces the original's functions (`.agents/skills/original/references/traces.md`); the host keeps the game in a job object that ends with it and clicks through the original's menus (a new game, the saves).
It needs `frida` and Pillow (`pyproject.toml`) and the installation in `OriginalGame/`, else the GOG one that the registry names (#1556), and writes only the keys of `Settings.cfg` it needs; the game writes its own files there.

```bash
uv run python -I tools/original/host.py --log-file <scratch>/original.log   # in the background
uv run python -I tools/game/remote.py --port 15703 state
uv run python -I tools/game/remote.py --port 15703 screenshot <scratch>/menu.png
uv run python -I tools/game/remote.py --port 15703 exec quit
```

## Scripts

| Script | Area | What it does |
|---|---|---|
| `triage/pe_triage.py` | PE | headers, sections with entropy, imports and exports, version, RTTI names |
| `common/installation.py` | shared module | the developer's installation: `OriginalGame/`, else the GOG one that the registry names (#1556); the standard library alone, its tests `test_installation.py` (`uv run --no-project python -I -m unittest discover -s tools/common -p "test_*.py"`) |
| `analysis/common/sacred_pe.py` | shared module | in-memory PE image loader, disassembler, operand annotations |
| `analysis/pe/pe_deep.py` | PE | functions, calling conventions, import call sites, RTTI, vtables, EH |
| `analysis/pe/class_compare.py` | PE | classes shared by the client and the server, from RTTI |
| `analysis/pe/fn_census.py`, `thunk_check.py` | PE | normalization of the client's function database: own code, library, EH thunks (docs/01 §4.1–4.2) |
| `analysis/pe/fn_match.py`, `fn_census2.py`, `analysis/common/fn_match_lib.py` | PE | client functions byte-identical to `GameServer.exe` functions, by module (docs/01 §5.1) |
| `analysis/pe/fn_context.py` | PE | function context: API calls, strings, GUIDs; search by string or import |
| `analysis/pe/detail_scan.py` | PE | targeted code reports: threads, functions by string, ranges |
| `analysis/pe/fpu_scan.py` | PE | FPU control instructions, RNG calls, `VirtualProtect` |
| `analysis/pe/srand_scan.py`, `control87_callers.py` | PE | `srand` seeds and `_control87` calls with context |
| `analysis/pe/balance_keys.py` | PE, `bin/Balance.bin` | the balance text's keys, the variables they name in the balance image and their kinds, and `GoldProLevel`'s second value (docs/02 §6.3, #71, #413) |
| `analysis/pe/granny_args.py` | PE | Granny call arguments by call site |
| `analysis/pe/rsrc_dump.py` | PE | resource section: types, sizes, dialogs, large resources |
| `analysis/pe/sacred_strings.py` | PE | symbol strings and configuration keys from the data sections |
| `analysis/render/d3d7scan.py` | render | `IDirect3DDevice7` calls with recovered arguments (render states, stages) |
| `analysis/world/world_dump.py` | world | `sectors.keyx`, every sector of `sectors.wldx`, `tiles.pak`, `Static.PAK` and `Floor.PAK`: layout checks on every record, the static and floor chains of the cells; a per-sector table with cell, tail and chain fingerprints for the Rust reader |
| `analysis/world/sector_stats.py` | world | statistics of sector floor cells: heights, light, surface types (reads the cells from `+0x120`, eight cells late; docs/02 §5.2) |
| `analysis/world/static_stats.py` | world | fields of the `Static.PAK` static objects |
| `analysis/world/uv_table.py` | world | UV table of the 18 diamonds on a tile sheet |
| `analysis/formats/tex_decode.py` | formats | decoding of format 4 textures and comparison of pixel-format hypotheses |
| `analysis/formats/tex_fmt6.py` | formats | format 6 textures: sizes, alpha position, menu screens assembled from tiles in BGRA and RGBA order |
| `analysis/formats/snd_ls.py` | formats | `sound.pak` directory: WAV (PCM, IMA ADPCM) and MP3, durations, cross-check with `sndProfiles.pak` |
| `analysis/formats/global_res_dump.py` | formats | `global.res` string table: layout checks on every record (23,123 strings), a per-record table for the Rust reader |
| `analysis/formats/global_res_hash.py` | formats | resource name hash and its check against `global.res` |
| `analysis/formats/amh_dump.py` | formats | AMH hero templates (and saves with `--saves`): checks on every section, per-section rows for the Rust reader; the items of the inventory (`--items`), the items of the backpack at their cells (`--backpack`, #1285), the combat arts of the creature section (`--arts`, #506), the summaries' equipment and won difficulties (`--summaries`), the creatures' stats and equipment (`--stats`), the weapon sets (`--sets`), the socketed items (`--sockets`) and the bar's art slots (`--art-slots`) |
| `analysis/formats/mhp_probe.py`, `mhp_vs_mdt.py` | formats | `MOTIONS.PAK` fields and cross-check with `Models.tmp`, a file outside the manifest (docs/02 §13) |
| `analysis/formats/bow_holds.py` | formats | the bows' and the crossbows' shots' clips, from the converter's masters (`--assets-src`): where the drawn bow's hold ends against the clip's first fraction, and how far the bow's hand has turned aside by it; the measure behind the converter's `releases` (#3983) |
| `analysis/formats/grn_dump.py` | formats | MDL containers `models*.pak` and the GRN container of every record: layout checks, chunk tag census; the object section's string table, data extensions, transform channels and the skeleton with bone names; meshes, weights, the form's mesh bindings, textures, materials and render passes; animation tracks (split and interleaved); a per-record table with tree, skeleton, mesh, material and animation fingerprints for the Rust readers |
| `analysis/formats/spf_names.py` | formats | `sndProfiles.pak` sound profiles |
| `analysis/formats/sound_dump.py` | formats | `sound.pak` samples (WAV chunks and formats, MP3 frames), `sndProfiles.pak` profiles (10 zeros and 8 groups of 8 ids, variants repeated in turn) and the table of sound names in `Sacred.exe`: checks on every record, per-record tables for the Rust reader |
| `analysis/formats/mixed_dump.py` | formats | `items.pak` (types, sprites, names) and `mixed.pak` (the sprites of the statics as pieces of atlases): layout checks on every record, per-record tables for the Rust readers; `--alpha` checks the sprites' texels against their size; `--assembled DIR` assembles every sprite and compares it with the converter's images (#838) |
| `analysis/formats/bin_tables_dump.py` | formats | the data tables of `bin/`, with the tables after the balance image (the drops' weights, the quality pass's values, the effects' chance parameters; #413; the items' lists and the regions, #1574): layouts checked to the last byte, a fingerprint per file for the Rust reader |
| `analysis/formats/arts_dump.py` | formats | the combat arts' two tables compiled into `Sacred.exe`, the spells and the weapon arts (#505): the executable checked against the manifest, checks on every record, per-record rows with every field for the Rust reader |
| `analysis/formats/exe_bitmaps.py` | formats | the bitmaps of `Sacred.exe`'s resources: each one's number, language, size, header and the CRC-32 of its pixels decoded by Pillow, for the Rust readers `pe::Image::resource` and `bmp::decode_dib` (#2891); `--out` writes them as PNG |
| `analysis/formats/tables_dump.py` | formats | the fixed-record tables `Creature.pak`, `Weapon.pak`, `MOTIONS.PAK`, `Triggers.PAK` and the overlay `Items03.pak`: checks on every record, per-record rows for the Rust readers |
| `analysis/scripts/netscript_census.py` | scripts | census of NetScript record types across all directories |
| `analysis/scripts/kwtab.py` | scripts | keyword tables of the script compiler in the client's `.data` |
| `analysis/scripts/netscript_flow.py` | scripts | the census of the NetScript control flow over the 20 trees by the walker's semantics (#722): the `IF` chains by their ending, the `ELSE` branches by their record, the `IF`s within a branch, the blocks of 41 and 42, the guards |
| `analysis/scripts/netscript_dump.py` | scripts | NetScript operands of every record with the tag table of the client's operand reader (checked against its dispatch tables), record type names from the compiler's keyword resolvers; per-file tables for the Rust reader; the operand tag sequences of each record type (`--signatures`) |
| `deps/daily.py` | process | the daily dependency update, which the Dependencies workflow runs as its GitHub App (#1550): `cargo update` and `uv lock --upgrade` with the holds of `deps/holds.toml` put back, a pull request `Dependencies: cargo update` that merges itself, a `Deps` issue for each newer incompatible release unless one is open, and the previous day's update still open closed with an issue of what kept it; `--dry-run` updates the lock files of the checkout and prints the rest; tests: `uv run --no-project python -I -m unittest discover -s tools/deps -p "test_*.py"` |
| `guards/merge_guard.py` | process | the merge guard (#5871, #5874), which the workflow Merge guard runs on each event of a pull request into `main`, as a check that the ruleset requires: it fails while the pull request carries the label `needs-maintainer`, puts that label on one that touches the guardrails or that an account other than the maintainer's or the daily update's app opened, fails while the merge would close an issue in passing (#4016), fails while `Cargo.lock` or `uv.lock` changes without the `deps` label, and fails while a repository branch does not match `<type>/<N>-<slug>` or `deps/cargo-update-<YYYY-MM-DD>`; `message <file>` refuses a closing keyword in passing for the Git hook `githooks/commit-msg`; the standard library and `gh`; tests: `uv run --no-project python -I -m unittest discover -s tools/guards -p "test_*.py"` |
| `guards/rust_checks.py` | process | the local checks of the Git hooks (#5871, #5874): `precommit` refuses staged prohibited game/media/dump files, disallowed agent configs, UTF-8 BOM or CR/CRLF line ends, a modified `CLAUDE.md` other than `@AGENTS.md`, and unformatted Rust (`githooks/pre-commit`); `fmt` checks `cargo fmt --all -- --check` alone; `push` runs `check` when a push carries the commit checked out (`githooks/pre-push`); `check` runs clippy and nextest of the crates that the branch changed since `origin/main` or that hold uncommitted changes, and of the crates that depend on them, and remembers a passing state in `target/guards/`; tests: with those of `guards/merge_guard.py` |
| `mutants/in_diff.py` | process | the diff whose lines cargo-mutants' `--in-diff` tests (#5070): `git diff` of its revisions over the three crates whose mutants are tested, the added lines that Git's `--color-moved=blocks` finds moved unchanged within them made context, so that code only moved is not tested again; the Mutants workflow and `AGENTS.md`'s step 5 of "Before finishing a task" run it; the standard library alone; tests: `uv run --no-project python -I -m unittest discover -s tools/mutants -p "test_*.py"` |
| `stack/claim.py` | process | takes an issue into work (#1401): refuses one that a session holds (assigned; a branch `*/<N>-*`, local or on origin; an open pull request that closes it), one that an open issue blocks and one without a type of the forms', else assigns it, makes its branch `<type>/<N>-<slug>` (the issue type in lower case) from `origin/main` (`--base`) in the worktree `worktrees/<N>-<slug>` of the main checkout and pushes it at once, points the repository's Git hooks at `githooks/` (`core.hooksPath`, #5871) and prints what `stack/rules.py` tells; `--dry-run` only checks; tests: `uv run python -I -m unittest discover -s tools/stack -p "test_*.py"` |
| `stack/issues.py` | process | the queue of work (#4463): the open issues of the sessions' account and of the daily update's app in `AGENTS.md`'s order (milestone, priority, type, number), the held and the blocked left out (`--all` lists them with why, `--limit` the first so many); `set <N> <priority>` writes an issue's field Priority, which `gh` cannot, and `default [<N> ...]` writes `Medium` on the open issues given, or all, that have none (the workflow Priority, #5064); after the queue it prints what `stack/rules.py` tells; tests: with those of `stack/claim.py` |
| `stack/rules.py` | process | tells a session that the rules changed on `main` since its checkout took them (#1400: the diffs of `AGENTS.md`, docs/03, the skill `pr` and the decisions' README from where the checkout's branch left `origin/main`) and that CI is red there (#5155); `stack/claim.py` and `stack/issues.py` print it, and run alone it fetches first; tests: with those of `stack/claim.py` |
| `stack/stack.py` | process | stacked pull requests: `after <PR>` brings the pull requests stacked on a squash-merged one up to `main` (merging `main` in with the newest of their base's commits as the merge base) and pushes them; `integrate` merges every open pull request into a local branch `integration`, a stacked one after its base, and prints the conflicts (`--check`: fmt, clippy and the tests on it); a merge it makes names the co-authors of the branch's newest commit that names any; tests: `uv run python -I -m unittest discover -s tools/stack -p "test_*.py"` |

## Check on the GOG client (2026-10-16, Python 3.15.0)

| Check | Result |
|---|---|
| `pe_deep.py --no-disasm` | 389 imports, 417 RTTI types, 410 vtables, 3,224 slots, 2,539 EH frames (docs/01, §4) |
| `fn_context.py --str "cEngine::simThread"` | function 0x60f060 found |
| `fpu_scan.py --game-end 0x7F1000 --no-vp` | 5 `fldcw` in game code (jump-table artifacts) |
| `tex_fmt6.py` | 227 format 6 textures, bytes B, G, R, A, uncompressed; the directory `size` excludes the 80-byte header (docs/02, §3.1) |
| `snd_ls.py` | `SND` v1, 6,598 of 50,000 slots: 3,194 WAV and 3,404 MP3; directory has no gaps (docs/02, §10.2) |
| `grn_dump.py` | `models.pak` 1,572 models + 3,421 motions, `models03.pak` 2 + 2; all 4,993 non-empty GRN files pass the container checks, CRC-32 included, the skeleton checks (70,242 + 258,760 bones, bone 0 `__Root`) and the model checks: 2,555 + 207 meshes, 2,891 + 302 render passes, 258,562 animation tracks (docs/02, §4.1–4.2) |
| `bow_holds.py` | 93 clips, their holds ending 0 to 0.145 of the clip before their first fractions, the bow's hand turned aside by 0 to 19.8 units by them; 9 clips by more than 10, the converter's `releases` (docs/02, §4.1) |
| `sound_dump.py` | 6,598 samples (1,825 PCM, 1,369 IMA ADPCM, 3,404 MP3), 175 profiles; 102 profile ids have no sample (docs/02, §10); 6,869 sound names, every sample and profile id named |
| `mixed_dump.py` | `items.pak` 17,408 used slots of 32,768; `mixed.pak` 16,255 sprites with 209,956 pieces, each as large in its atlas as in the sprite; with `--alpha`, no texel of any alpha past a sprite's size from its pieces' smallest corner, 2,122 sprites with texels past it from their origin (docs/02, §3.3, §6.1) |
| `world_dump.py` | 6,050 sectors, 90,132 tiles, 1,038,014 statics, 6,713,136 floor overlays; every check passes; the cells' chains reach every overlay and every static but 2; the statics' mask (`+0x2B`) is 0 or one bit, 1 in 542,635 (docs/02, §5) |
| `amh_dump.py` | 8 templates, 64 sections: 40 compressed, 24 stored; with `--saves` on a clean installation 10 files, 80 sections; 46 items, 32 of them in the backpacks, 19 combat arts; every check passes (docs/02, §9) |
| `bin_tables_dump.py` | 12 files of `bin/` read to the last byte (docs/02, §6.3) |
| `arts_dump.py` | 70 spells and 94 weapon arts, every check passes (docs/02, §6.5) |
| `exe_bitmaps.py` | 7 bitmaps: 102, 103, 112, 113 of 813 × 35 and 24 bits, 124 to 126 of 1024 × 768 and 8 bits (docs/02, §11) |
| `tables_dump.py` | 474 creatures (flags within six bits), 4,883 weapons, 3,423 motion parameter blocks, 1,246 of 2,268 triggers, one overlay item (slot 3999); every check passes (docs/02, §5.5, §6) |
| `netscript_dump.py` | 2,203,278 records in 51 non-empty files; every record consumes its body exactly with the 40-handler tag table, but the 11 type-50 records whose last tag 0x2A has no payload; 135 record types named (docs/02, §7) |

## Sources

* `docs/02-data-formats.md`: descriptions of the formats that the parsing scripts implement.
* `docs/01-binary-analysis.md`: the results of the PE scanners.
