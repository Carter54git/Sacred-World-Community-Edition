# Tools to test and drive the game

## Summary

* **Why:** before this work everything the game could be told was a command line option, read before Bevy started; the hero's class was fixed for the process, and a change meant a restart.
  The tools let the maintainer test the game as a game, and let agent sessions drive a running game by themselves.
* **Settings:** `settings.toml` in the user's directory; borderless full screen by default, F11 for a window, both kept.
* **Menu:** a main menu and the choice of the hero, the original's since #1118 and #1119, which need the game to start and end inside one process: states, and a loading in the background.
  Esc in the game, or the taskbar's Options button, pauses it under the original's Esc menu (#1410).
* **On the screen:** the first HUD's portrait, health bar and gait went (#168), the original's bar and portrait in their place since #1087; F7 shows a debug overlay (the frame rate and times, the hero's place), F12 the log, which a file keeps too.
* **Commands:** one set of commands, which the command line's scripts, the console on `~` and the remote protocol run alike; the command line's options become commands.
* **Remote control:** Bevy's Remote Protocol (JSON-RPC over HTTP, loopback only, off by default) with the game's own methods: run a command, read the state, send the player's input, take a screenshot, read the log; a client in `tools/game/` and the project skill `game` for agent sessions, no MCP server.
* **Saves by hand:** a save is a ZIP of RON parts, which a player can edit and trim: the fields whose absence is plainly harmless read as nothing of them (§10, #4100).
* **Work:** the issue #165 and its sub-issues #166–#181 and #189, in M2, then #196, #198 and #202; done 2026-10-19 and 2026-10-20.

## 1. Goals

1. The maintainer starts the game as a player would: full screen, a menu, a hero to choose.
2. The maintainer sees what the game is doing without a debugger: the frame rate and times, the hero's place, the log.
3. What the command line can set now, the console can change while the game runs, without a restart.
4. Agent sessions start the game, play it as a player does (the menu, the clicks, the keys), read its state and log, take screenshots, and repeat a run from a script, without the maintainer.

None of this changes the game's rules or look; the first menu and HUD were stopgaps until the interface of M5, whose menus (#1118, #1119) and bar (#1087) took their place.

## 2. The parts

```text
command line ── --exec, --script ─┐
console (~) ──────────────────────┼──► commands (clap) ──► the game: states, resources, messages
remote protocol: opensacred/exec ─┘                            ▲
remote protocol: opensacred/input ──► keyboard and mouse ──────┘
settings.toml ◄──► settings: the display mode, the window's size, the overlays (F11, F7, F12)
tracing ──► the log's ring ──► F12, the console, opensacred/logs, the log file
```

Each part is a module of `opensacred-game` with its own plugin (AGENTS.md, "Code conventions").
The commands are the one way in: the console, the scripts and the remote protocol add no behavior of their own.

## 3. Settings (#167)

* The file is `settings.toml` in the user's configuration directory: `%APPDATA%\OpenSacred\` on Windows, `$XDG_CONFIG_HOME/OpenSacred/` on Linux, taken from the environment (docs/06 §6, ADR-08).
  Done 2026-10-19 (#167).
* The first section is the display:

  ```toml
  [display]
  mode = "borderless"   # or "windowed"
  width = 1920          # the window's size in physical pixels, for "windowed" only
  height = 1080
  ```

* Borderless full screen is the default, on the monitor the window opens on, at its resolution; the size applies only to the window.
* F11 switches between borderless and the window and writes the mode at once.
* No file means the defaults, and the file is written the first time a setting changes.
  A file that does not parse is reported and left alone, never overwritten; an unknown key is reported.
* Writing changes only the keys it sets and keeps the user's comments (`toml_edit`).
* The command line overrides the file for one run without writing it: `--settings FILE` (another file, for the tests and agent runs), `--windowed` or `--borderless`, `--width` and `--height`, and `--hidden`, a window that is never shown, for the runs driven from afar (#556).
* `--mute` silences the run whatever the settings' sound says (#3412): every channel's track at no volume from the start, the movies' too, so that a game driven in the background is not heard; the game plays on as a player's does, its music chosen, its sounds started and its volumes kept, and a recording's sound track is silent.
* `--screenshot`, `--record` and `--benchmark` run in a window of the given size, as now, so that their frames do not depend on the monitor.
* The hidden window takes the size that `--width` and `--height` ask, larger than the monitor too, so that its frames, its screenshots and its recordings are of any size and shape, the interface and the visible area laid out by it as by any window (#5323).
  Seen on Windows 11 with a monitor of 3,840 × 2,160: one scene's `--screenshot` at 1,024 × 768, 1,280 × 720, 1,366 × 768, 1,920 × 1,080, 2,560 × 1,440, 3,440 × 1,440, 3,840 × 2,160, 5,120 × 1,440 and 7,680 × 4,320 came of that size, and remote control's screenshots alike.
  The game renders into no image of its own for them: on another platform (M8) whether a hidden window may outgrow the monitor is that platform's to check.
* The overlays add `[debug] overlay` and `[debug] log` (§5); the keys are in `controls.toml` beside the settings (§9, #1553); the sound and the gameplay of docs/06 §6 are the options window's keys (below).
* `[interface] enemy_info` (on by default, as the installation's `SHOW_ENEMYINFO`) shows the foe's panel at the bottom while the cursor is over a foe (#1459).
* `[interface] warning_level` (25 by default, as the installation's `WARNING_LEVEL`) is the percentage of the most health below which the hero's falling health raises the red alarm about its portrait (#1463).
* `[movies] show` (on by default, as the original's `SHOWMOVIE`) plays the movies that play by themselves: the start's logos, the scripts' and `GameEnd`'s; `[movies] extro` and `extro_underworld`, the original's `SHOWEXTRO` and `SHOWEXTRO_UW`, are written as a campaign's extro plays, and the Extras offer it from then on (#1946).
  A run with `--remote`, `--exec`, `--script`, `--screenshot`, `--record` or `--benchmark` plays none by itself whatever `show` says, as a logo or the intro would stand in its way; `movies on|off` sets it for the run.
* `[gameplay] autosave` (off by default, as the original writes its `AUTOSAVE`) lets the scripts' autosaves save the game as the main quests are done, each into a slot of its own, `saves/GAME01.sav` and on (#1989).
* `[graphics] screen_quake` (on by default, as the installation's `SCREEN_QUAKE`) lets the screen quake and jolt, with the earthquake's sound; the options window has no control of it, as the original's has none (#1096).
* `[graphics] gpu` (empty by default for automatic selection) names a preferred GPU adapter substring (`--gpu NAME` overrides it for one run, and `WGPU_ADAPTER_NAME` takes precedence over both).
  On multi-GPU Windows systems automatic selection prefers the primary display GPU, and startup logs every enumerated adapter alongside the chosen one.
* `[gameplay] violence` (off by default, as the installation's `VIOLENCE`) lets the creatures bleed as they die: the blood fountains of docs/re/effects.md (#1964) and the puddles under their bodies (#2516).
* The options window (#2340, docs/re/menus.md) writes its fifteen keys at its OK, each the original's key of `Settings.cfg`, its default the GOG installation's: `[graphics] detail` (`DETAILLEVEL`, 0 low to 2 high, 2) and `fsaa_filter` (`FSAA_FILTER`, off); `[interface] map_alpha` (`MINIMAP_ALPHA`, the overview map's transparency, 0 to 254, 127), `explore_map` (`EXPLOREMAP`, on) and `follow_foe` (`AUTOTRACKENEMY`, on); `[sound] on` (`SOUND`, on), `quality` (`SOUNDQUALITY`, 0 to 2, 1), `effects`, `speech` and `music` (`SFXVOLUME`, `VOICEVOLUME`, `MUSICVOLUME`, 0 to 125, 64); `[gameplay] autosave`, `violence`, `pickup_animation` (`PICKUPANIM`, on) and `collect` (`PICKUPAUTO`: `"all"`, `"valuables"` or `"gold"`, `"all"`); `[network] speed` (`NETWORK_SPEEDSETTINGS`: `"fast"` or `"slow"`, `"fast"`).
  The volumes and the sound's switch act since #2341 (docs/re/sound.md, "The volumes"), the detail since #2342, and the map's transparency, the explored map, the pick-up's clip, the collect modes and the cursor that follows the foe since #2343 (docs/re/menus.md); the FSAA filter and the data flow change nothing (docs/decisions/interface.md).

## 4. States, the menus and the choice of the hero (#171, #172, #178)

* Before #171, `main.rs` read the world, the hero, the start script and the first sector before Bevy started.
  For a menu, the game must start and end inside one process.
* States `AppState { Menu, Loading, InGame }`.
  A resource `Request` holds a `NewGame`, what a game starts from: the class and the command line's options that belong to a game (`--sector`, `--hero`, the clips, `--creature`, `--tree`, `--footsteps`, `--walking`, `--target`, `--time`, `--zoom`, `--leave-open`, the hero's `--name` and the `--difficulty`, #1086, and the slot of a hero of the heroes' folder, `--chosen`, #2552, #4193), as a `clap::Args` struct that the command `new-game` reuses (§6).
  The command line's `--zoom`, which says how a game shows, holds for every game of the run: a `new-game` of a script, the console or remote control takes it from a resource `Shows` unless its own line sets it (#831), and a load takes it over its save's zoom (#3740).
* What every game shares (the world's index, the sprites, the tables) is read once; the tables that the start and the loads read (`items`, `weapons`, `creatures`, `motions`, `balance`, `stairs`) are parsed when first asked for and kept in `sectors::Shared` (`tables`, #830).
  `Loading` does the rest on Bevy's async compute pool behind a loading screen, and an error goes to the log and back to the menu.
* The modules' systems run only in `InGame`: the steps of `frame::Step` take the condition once, and the plugins' `Startup` systems move to `OnEnter(InGame)`.
  Leaving `InGame` despawns the game's entities (`DespawnOnExit`) and removes its resources.
* Done 2026-10-19 (#171), in a module `game`: the systems of a game are in a set `frame::Playing`, which runs only in `InGame`; the camera and the light are spawned once and stay, so that the menus draw through the same camera and its sRGB frame; each module takes back what it made on `OnExit(InGame)`, the sectors with what they adopted, the hero, the building it was in, the music and the night, and `game` the resources it loaded, and warns of anything left in the world when the menu comes.
  Until the menu (#172), the process went straight into the game that the command line gave and ended, failing, when it did not load.
* The first menu, which the original's replaced (below): New Game and Quit, in the original's interface font.
  New Game shows the eight classes of `--class` with their portraits (`gui_qbp_*`) and names; a choice starts the game (the Vampiress since #790).
  The mouse, or the arrows, Enter and Esc.
  Done 2026-10-19 (#172), in a module `menu` (docs/decisions/interface.md, "Menus' scale and keys"): the game's logo over the items, a sub-state `Screen { Main, Heroes }`, the items chosen by pointing (the picking of the interface's nodes, a feature of Bevy's now) or the arrows, and a hero starting a game with the command line's other options; while a game loads, the original's first loading screen shows (`ui/screens/loading0.ktx2`, a PNG until #700).
  A game that the command line names starts at once, and a screenshot's, a recording's or a benchmark's ends the process when it does not load; any other goes back to the menu.
* The original's main menu (#1118, docs/re/menus.md): its picture of 12 tiles with the water at its foot, the column of its items in Carolingia, gold, lit under the cursor with a glow and fading in, and the Multiplayer and Extras submenus, a sub-state `Screen { Main, Multiplayer, Extras, Heroes }`; the items' words come from the game's texts (`menu::Words`), and those whose screens the game does not have yet stand greyed and are passed over by the arrows.
  The Extras' Credits roll the credits over the menu's picture, `Screen::Credits` (#2929): Cancel, Esc and their end go back to the Extras.
  The picture keeps the original's 1024 × 768, scaled to the window's height, black at its sides in a wider window.
* The original's choice of the hero (#1119, docs/re/menus.md), a module `choice`: the eight classes as idling 3D figures on the pedestals, in a scene of their own that their camera draws into a texture between the picture and the panel (`figures.wesl`), dark until pointed at or chosen; the panel of the name, the difficulty, Import, Back and Start Game, and a class's description while the cursor is on its figure; the saved heroes, the installation's and those the player exported, on their pedestals for the Underworld campaign and for the Ancaria campaign's Import, an exported one erased by its button (#1676, #2552).
  The arrows choose a figure, the keys type the hero's name, Enter starts the game with the class and the name (`--name` of `new-game`).
  The Underworld campaign's choice (#1129), a sub-state `Screen::Underworld`: the same picture, the saved heroes on the pedestals of their slots, each labelled with its name and level, the other pedestals labelled free, Back, and Start Game greyed until a hero is chosen (#1676, #2362).
  The menu's other screens are sub-states too: `Screen::Load`, the saves' window (#1990), `Screen::Options`, the options window (#2340), and `Screen::Import`, the Ancaria campaign's import of a saved hero (#2552).
* The pause menu (#178): Esc in the game pauses it under a menu over the frame dimmed, at first Continue, Main menu and Quit, since #1410 the original's (below); Continue or Esc again goes on.
  The pause is a state `Paused` under `InGame` with Bevy's virtual time paused, so that the hero, the NPCs, their animations, the clock and the liquids stop and the world takes no input.
  The sound pauses too, the music, the ambient loops and the footsteps fading out and, on Continue, in again from where they stopped: paused rather than muted, so that a track does not run on unheard.
  With the console open, Esc closes the console instead.
  Done 2026-10-19 (#178): a module `pause` with a sub-state `Play { Running, Paused }` of `InGame`, Bevy's virtual time paused, the three channels of the sound paused and resumed with a fade of 0.2 s, and a set `frame::Unpaused` of what stops with the pause, the hero's keys and clicks, the zoom, and the systems that start a sound; the menu is the third screen of `menu`.
  Since #1410 the menu is the original's Esc menu (`esc_menu`, docs/re/menus.md): its framed window, Options and Save Game opening their windows, Export the choice of the hero in its export mode (#2554), Quit asking first in the original's dialog, OK leaving for the main menu, and Continue; the taskbar's Options button opens it too.
  The rest of a game's systems go on, standing still on the paused time, so that a model that comes in while the game is paused still takes its materials.
* A game named on the command line (`--class` or another of the game's options but `--zoom`, which only says how it shows, or `--screenshot`, `--record`, `--benchmark`, which need a scene) starts as if `new-game` with those options ran at the start (§6), not by a mechanism of its own.
  The remote protocol can drive the menu too (§8), but a one-shot run, such as a screenshot, a benchmark or a comparison with an older build, then needs no server, client or waiting.
* Where the menus still depart from the original's screens (the picture's scale, the keyboard's arrows, Enter and Esc, the text) is two decisions: docs/decisions/interface.md, "Menus' scale and keys" and docs/decisions/interface.md, "The choice of the hero's text".

## 5. The HUD, the overlay and the log (#168, #170, #169)

* The first HUD's portrait, health bar and Walk/Run label went (#168): the health was always full until M3, and the gait is the overlay's now.
  Since #292 the overlay shows the hero's health too; the original's bar and the hero's portrait came back in #1087 (`bar`).
  The cursor and the interface's scale stay; docs/decisions/interface.md, "Bar, portrait and cursor scaled" changes with it.
  Done 2026-10-19.
* **The overlay (F7)**, in the upper left, refreshed four times a second in a monospaced font.
  One function gathers its values, which the remote protocol returns too (§8):
  * the frames a second, the mean and slowest frame time of the last second;
  * the hero's cell, sector, level, target and gait;
  * the clock and its phase, the game's difficulty (#4612), the zoom, the cursor's look (#1147);
  * the sectors spawned and being built, the NPCs and objects placed, the entities;
  * the health of the creature nearest the hero, its most and its level (#278);
  * the hero's level, its health and its most (#292) and its experience (#283);
  * the hero's gold, its combat arts still regenerating, the weather's levels and the drops nearest it;
  * where the bar's compass points (#2403): the main quest's target and the side quest's, each its quest, its cell and the creature's name in the scripts where the target is one;
  * the version, the GPU adapter and backend, the window's size and mode;
  * the run's seed of its rolls, and the game's where it differs (a later game of the run, a loaded save), so that a screenshot of a problem carries what `--seed` needs to play the run again (#2590).

  Done 2026-10-19 (#170), in a module `overlay`: the frame times are those of the last second by the real time, kept by the module itself rather than Bevy's diagnostics; a `Snapshot` holds the values, which the command `state` and the remote protocol give too; whether the overlay shows is the setting `[debug] overlay`.
  At 3840 × 2160, running across sectors, the overlay shown took 2.3 % of the frame rate (580 frames a second without it, 566 with it, about 0.04 ms a frame).
* **The log (F12)**: a `tracing` layer keeps the last 1,000 records in a ring with sequence numbers; F12 shows the last 15 at the lower left, warnings yellow and errors red.
  The same records go to `%LOCALAPPDATA%\OpenSacred\logs\opensacred.log` (`$XDG_STATE_HOME` on Linux), a new file each start with the two before kept, so that a crash's log can be read after it; `--log-file` writes another one.
  Done 2026-10-19 (#169): the records are those that Bevy's filter lets through (INFO and above), each line of the file `seconds-since-the-start LEVEL target: message`; the panel takes one line a record, its targets in the game without `opensacred_game::`, and whether it shows is the setting `[debug] log`.
* **The run's seed**: the rolls that stand for the original's `rand()` take one seed of the run, the clock's as the original's `srand(time())` (docs/re/items.md), which the log's first records tell (`seed: the run's seed is N`), the overlay's first line too (#2590), and `--seed N` gives again, so that a run that showed a problem can be played again with the same rolls; each generator mixes it into its own constant, and a game's own rolls (the scripts', the quest book's) the count of the run's games before it too (#1644).
  The rolls seeded on purpose keep their seeds: the sectors' fills by their sector, `CreateNPC`'s levels by their cell with the game's own seed mixed in, so that a game and the loads of its saves keep them (#3875; docs/decisions/spawning.md), and the containers' (docs/re/containers.md).
  The tests set no seed, which leaves each generator its constant alone.
* **The fixed step** (#5320, `fixed_step`): `--fixed-step MS` advances the clocks, the real one and the game's, by MS every frame whatever the wall clock, so that one script with one `--seed` renders the same frames on one machine.
  A frame that ends with something made in the background not in yet holds the next, its clocks standing: a sector building or waiting to spawn, a model not drawn, an asset loading and two frames after its load, a render pipeline compiling, a game or the drops' tables loading.
  A hold that lasts 10 s by the wall clock is given up, the log naming what held it.
  A held frame is the background's alone (#5778): of `Update` only the world's building runs (`fixed_step::Builds`, through Bevy's stepping), which takes in, or makes drawable, what the background made, so that what holds the steps, and for how many frames, changes nothing of the play; the script, sent input, screenshots and recordings wait for a step.
  A system joins the building only if it changes nothing on a frame that brings it nothing, draws no dice that the play draws and reads no clock; a hold's test is true only while the building's systems alone can make it false.
  The player's own keys and clicks in a held frame are lost to the play.
  A line that the play waits on (a voice, an idle noise, a breath, a remark, a voice-over) ends by the game's clock under the flag, its sample's length over its rate after it began (`sounding`, #5784); the loops, the music and the footsteps still end by the audio thread's, which steers nothing of the play.
  With `RUST_LOG=info,opensacred_game::fixed_step=debug` the log names each hold and the step it follows.
  The world takes the background's work in one order whichever thread ends first: the sectors built are taken together once the last ends, by their places, and the asset server hands over what loaded only while no load and no sector is under way.
  Every schedule of the world runs its systems one at a time, in one order: those that the schedules leave unordered would run in whichever order the threads take them, and two runs part ways (#5343).
  Three runs of one script, two of them side by side, gave the same 13 frames to the byte over 600 steps of a walk across a sector's border.
  The script's lines and waits, `--screenshot`'s frames and a recording's run on the steps alone, so `wait frames` counts steps; a recording has no sound under it, its frames' times no longer the mix's.
  Remote control's calls come when they come, so a repeatable run is a script's.
  Its frames come as fast as the machine makes them, as a benchmark's do (`unpaced` in `main.rs`, #5769): without vsync, and without the focus too, which remote control opens the window without and Bevy otherwise paces at 60 Hz.
  2,500 steps of a fight, hidden at 1,920 × 1,080, took 12.8 s by the wall clock unpaced, and 43 s at 60 Hz.
  `step N` runs a paused game's time for N steps, each rendered, and `wait steps N` waits for N frames on which the game's time ran.

## 6. Commands and scripts (#173)

Each command gives lines of output or an error.
They are parsed by clap, as a REPL (`multicall`), so that a command takes the same options as the command line and has `help`, and they run between frames with exclusive access to the world.
The line is split at blanks, single or double quotes keeping blanks within a word; a backslash is a plain character, so a Windows path may be written with either separator (#368).

Every command, its arguments and what it does: `docs/12-game-reference.md` §2, made from the commands' help, which `help [COMMAND]` prints in the game.
The command line's options, the commands' among them: §1 there.

* `--exec "CMD; CMD"` and `--script FILE` run commands from the start, for example `--class mage --exec "wait ready; go +10,+4; wait arrived; screenshot a.png; quit"`.
  `--screenshot`, `--record`, `--benchmark` and `--target` stay as shortcuts.
* `--assets` and `--settings` stay the command line's alone.
* The build that the releases ship is the feature `packaged` (#1495, #1494): on Windows it opens no console window (the Windows subsystem `windows`), and its `--assets` is `assets` in the user's data directory, `%LOCALAPPDATA%\OpenSacred\assets` (`$XDG_DATA_HOME/OpenSacred/assets` elsewhere), where the converter writes the player's assets, not `assets` in the working directory.
  A native Linux build from source takes the same feature (docs/14 §4; #3854).
  The error it ends with, the command line's too (its usage, its help, its version), goes to `logs/opensacred-error.log` beside the log, as it may have no console to print it: Windows' never has one, and a Linux one started from a desktop's launcher shows none.
* Its first start makes those assets (`first_start`, #1498, #7071): when they have no mark `converted.ron`, a mark whose `asset_format` differs from `ASSET_FORMAT_VERSION`, or `--reconvert` is passed, a window of its own runs the converter beside the game, `locate --json` and then `install --json` (docs/03 §1), and shows its stages, a bar that moves on within a stage by the run's pace (the development machine's before a fifth of the run is behind) and the time left; with no installation found, or one refused, a button opens a folder dialog for the player to pick it (`rfd`: the Windows shell's, modal; the desktop portal's on Linux, on a thread of its own so that the window keeps answering, #3854, #3876); a failure says what failed, Quit or Esc ends it and stops the converter.
  The assets made, the game starts again with the same arguments (minus `--reconvert`), as one process makes one window's event loop alone.
  With `--screenshot FILE`, it saves a frame of that window as `<FILE's stem>-first-start.png` after four seconds, for the checks.
* `sector` and `cell` jump: the streamer drops the sectors beyond two of the new place and builds the 3 × 3 around it, and the hero lands once they are in (`hero::land`, `terrain::Heights::landing`, #458), and `wait ready` waits for it.
  After `sector` it lands in the room of a building's floor 1 where the cell is one, a cell that a hero who comes in by the building's entrances reaches, whatever doors are closed; else on the cell of the ground nearest it, the cell itself first, within a sector's side, that a hero may step into and walk on from, reaching 1,024 places through the doors and the floors (an estimate: by the building of 4,37 at (268, 2378) the nearest walkable cell is a pocket of one cell amid the masses), and the log says where when it is not the cell.
  The original has no such command: a hero that starts on a building's mass goes onto floor 1 wherever the floor's grid holds the cell walkable, and so do the empty cells of the grid about its rooms, behind its walls, where a hero put there by the command used to stand stranded.
* `cell` puts the hero on the cell itself since #522: the commands are debugging tools, and a check must reach what the play cannot, a pocket of the ground or a building's mass (the blacksmith's plateau of (3253, 2867) is a pocket of 707 places in the game's data, where #458's landing put the hero 21 cells away).
  Without a floor it stands on the ground, where the original's rule for a hero on a building's mass then takes it onto floor 1; with one it keeps that level while it stays on the cell, whatever the cell's mass, entrance or exit would make of it, and a stair it stands on takes it nowhere until it steps off.
  A floor that no building has at a cell of the loaded sectors is an error; farther, the log says so once the sectors are in, and the hero stands on the ground.
  `cell-info` and `nearest` answer what the landing decided: whether the hero can walk on from a cell (a pocket is fewer than 1,024 places reached through the doors and floors, whatever triggers are closed), and where `sector` would put it.
  `cell`, `cell-info` and `nearest` take `+DX,+DY` from the hero's cell, as the original's driver does.
* Done 2026-10-19 (#173), in a module `command`: `run` parses a line and does it with the whole world at hand, giving an `Outcome` of lines (and for `wait` what a script waits for) or an error; a script runs up to 256 lines a frame, logs each line and its output, and starts a wait with the next frame, so that `wait frames 3` lets three frames render.
  `screenshot FILE` saves the next frame; a script waits the frames it wants before it, instead of `--frames`.
  A jumping hero stands on the ground as soon as its sector's ground is in; the streamer needed nothing more.
  `--exec` splits at every semicolon, so a command in it cannot hold one.
* Fixed 2026-10-20 (#202): a script goes on after a `screenshot` only once its file is written, a frame or two later, so that a `quit` or a jump right after it cannot come first (the last frame of a script was lost, and a frame asked for before a jump showed the new place before its sectors); and `wait ready` (and the state's `ready`) holds only once the sectors around the hero's place of now are in, not merely when the streamer has nothing to build, which it had right after a jump.
* Fixed 2026-10-22 (#538): a hero whose model has nothing to play, a `--hero` model without animations or without the hero's clips, is ready once its scene has spawned (`hero::still`), where it waited for an animation player that Bevy's glTF loader gives no such scene, so that `wait ready`, `--screenshot` and `--benchmark` never ended.
* Fixed 2026-11-27 (#3909): the scene is ready once the models about the hero are drawn too (`drawn`): every model within 1,600 units of the hero has its scene spawned and its model materials, but a creature whose model failed to load, and no render pipeline is still compiling, for three frames running; a model that never comes is given up on after 10 s and named in the log. Before, `wait ready`, `--screenshot`, `--record` and the client's `wait-ready` could end with the ground drawn and no hero or creature yet.

## 7. The console (#174)

* The key under Esc opens and closes it, by its place rather than its character (`KeyCode::Backquote`: `~` in an English layout, `Ё` in a Russian one); Esc closes it too.
* The top half of the screen: one scrolling view of the log and the commands' output, and a line of input of its own (no `bevy_egui`).
* Enter runs the line; Up and Down walk the history, kept between runs; Tab completes the commands' names and the options' values; Ctrl+V pastes; PageUp and PageDown scroll the view.
* While it is open the game takes no keys or clicks (no walking, no potions, the wheel scrolls the console); F7, F11 and F12 still work, and the game goes on under it.
* Done 2026-10-19 (#174), in a module `console`, with a line of input of its own rather than Bevy's `TextInput`: a console needs a line, a cursor and the history, which take a few dozen lines.
  The view is the log itself: the commands' lines and their output are logged under the target `console`, so F12 and the log file have them too.
  A set `frame::Control` holds the player's mouse on the world and the keys that go with it, and a set `frame::Menus` the keys of the pause and the menus; the open console holds both back, where the pointer over the bar or a window and a dialogue's window hold back the first alone (#2877); the console reads the keys right after Bevy does and takes Esc and its own key from the game, so that Esc closes it without pausing the game.
  The history lies beside the settings file (`history.txt`), so that a run with `--settings` keeps its own; the command `console on|off` opens and closes it from a script.
  Ctrl+V did not paste at first: Bevy reads the system's clipboard through `arboard`, whose Windows backend `clipboard-win` (and its `error-code`) is under BSL-1.0, which `deny.toml` did not allow.
  On 2026-10-19 the maintainer allowed BSL-1.0 (#189): permissive like MIT, it asks nothing of compiled code, only that copies of the sources keep their notice, and the repository copies none.
  Ctrl+V, by its place, pastes the clipboard's text at the cursor, its lines as one; Ctrl+C copies the line; the remote protocol sends them as `Control+V` and `Control+C`.

## 8. Remote control (#175, #176)

* `--remote [PORT]` turns on Bevy's Remote Protocol: JSON-RPC 2.0 over HTTP on `127.0.0.1`, off by default and never from the settings.
  Without a port, `--remote` picks a free loopback port, records it with the game's pid and worktree root under `%LOCALAPPDATA%\OpenSacred\remote\`, and the client finds it for that worktree (docs/03 §3.7, #1397, #5873); an explicit port listens on that port directly.
  The build that the releases ship keeps the protocol, off unless `--remote` is on its command line: its feature `packaged` (§6) leaves `bevy_remote` in, and a Cargo feature of its own could leave it out of a player's build.
* The game's own methods:

  | Method | What it does |
  |---|---|
  | `opensacred/exec {line, format}` | runs a command (§6) and returns its output or its error: its lines, or with the format `json` its JSON |
  | `opensacred/exec-batch {lines, format, stop_on_error}` | runs a sequence of commands in one round-trip and returns each command's `ok`, `output` or `error` |
  | `opensacred/state` | the overlay's values (§5) and whether the scene is ready |
  | `opensacred/input {…}` | a key, text typed, the cursor's move to a pixel, a mouse button or the wheel, sent into the window as if from the system, so that the menu, the clicks on the ground and the keys run through their own code |
  | `opensacred/screenshot {path}` | schedules a capture; the client waits for the file |
  | `opensacred/logs {after}` | the log's records numbered `after` and later |
  | `opensacred/events {after, kinds, limit}` | the number of the last event, and the events numbered `after` and later of the kinds named, all by default, at most `limit`, the oldest first |

* `opensacred/exec` with the format `json` (#5743) answers a command's output as one JSON value, whose fields the command's help names (docs/12 §2), made from the structure its lines are made from, so that the two cannot part.
  A command without a JSON output of its own answers its lines there, as an array of strings, so that no call fails for the format alone; a format other than `text` and `json` is refused.
  `creatures`, `stats`, `arts`, `skills`, `combos`, `wear`, `pack`, `socket`, `use`, `cell-info`, `saves`, `doings`, `unsaved`, `stashes`, `answer`, `script`, `quest`, `quests`, `vars`, `tooltip` and `bonus-list` have their JSON (#5744 to #5746, #7214, #7215); `tools/game/compare.py`, `conformance.py` and `arts.py` read the game's side of `creatures` and `stats` from it.
* `opensacred/events` reads the channel of the game's events (`events`, #5321): the last 10,000, each numbered from 1, at the game's time in seconds, of a kind and a name with its fields.
  Its kinds, and the names of their events; each system's doc in `events` gives its fields, `stage::missing` the stand's:
  - `fight`: `hit`, `strike`, `death`, `experience`, named as the original's driver's traces of its group `fight` (docs/03 §3.8);
  - `quest`: `set-up`, `triggered`, `won`, `lost`, `finished`; a new game that the kind saw begin tells those of its load too (#5761);
  - `clip`: `begun`, with the type of the creature that plays it, none for the hero and the objects (#5760), `ended`, and the stand's `missing`, a clip that `stage TYPE --clip` or `stage hero` asked and the model has not (#5764, #5751);
  - `streaming`: `spawned`, `dropped`;
  - `command`: `ran`, `failed`;
  - `art`: `made`; `effect`: `given`; `item`: `picked`, `worn`, `used`, `set` (#5758, #7215);
  - `skill`: `held`, each hero skill held or raised (#7215);
  - `window`: `shown`, `hidden`, a window by its name in `ui` (#5759);
  - `script`: `loaded`, the functions that the load ran, in one record, and `ran`, each function of the play by its name as it begins (#5759);
  - `sound`: `played`, a sample by its file under the assets (`sound/samples/…`, `sound/music/…`), whichever channel plays it, each play noted as it is made (`events::Played`, #5820).
  A `command` event is a line that a script or remote control's `exec` ran (`command::record`): `ran` with its `line` and its `output`, the command's JSON where it makes one, else its lines; or `failed` with its `line` and its `error`.
  Remote control takes `fight`, `quest` and `streaming` as it starts, the others on the command `events on` alone; a kind tells of what changes after it is turned on, and nothing of it runs while it is off.
* The command `coverage` (`coverage`, #5756) counts the content run: `coverage on` takes the channel's kinds `fight`, `streaming`, `art`, `effect`, `item`, `window`, `script`, `clip`, `quest`, `sound` and `skill` and from then on reads its events, and `coverage` reports each category's ids run of all that the assets' tables name and the ids not run.
  Its categories, and what each counts of what:
  - `creatures`: the creature types killed, of `tables/creatures.ron`;
  - `sectors`: the sectors spawned, of the world's index;
  - `arts`: the arts and the spells made, of `tables/arts.ron`;
  - `effects`: the effects given to the creatures, of the ids that the original's content gives (`opensacred_rules::fight::effects::GIVEN`, docs/re/arts.md, "Who gives each effect"; #5818);
  - `kinds`: the items' kinds that the hero picked up, wore or used, of the categories of the items' table's equipment and upgrades (`coverage::ITEM_TYPES`, #5758);
  - `slots`: the equipment's slots worn (#5758);
  - `windows`: the windows shown, of `ui_tree::WINDOWS`, the windows that the interface names (#5759);
  - `functions`: the scripts' functions run, of the tree played, but those the runner refuses (#5759);
  - `clips`: the clips that each creature type began, `TYPE,CLIP`, of its model's, as `stage list TYPE` lists them, read at the first report (#5760);
  - `quests`: the quests' stages reached, `QUEST,STAGE`, of the tree played: each quest whose file `quests/<n>.luau` holds its trigger set up, triggered and won, and lost where it has its `OnLose` (#5761);
  - `sounds`: the sounds' files played, of the sound index's samples and music (`sound/sound.ron`) that the assets hold, the dead ones left out by `build` (#2649, #5820);
  - `skills`: the hero skills held or raised, of the hero classes' records in `tables/creatures.ron` (#7215);
  - `sets`: the item sets activated with at least two worn pieces, of `tables/item_sets.ron` (#7215);
  - `items`: the specific item types picked up, worn or used, of `tables/weapons.ron` and `tables/runes.ron` (#7215).

  A content that cannot be reached is excluded with its reason in `crates/opensacred-game/coverage-exclusions.ron`, which the report counts apart, as `.cargo/mutants.toml` excludes a mutant.
  `--coverage FILE` (`coverage::Kept`, #5757) keeps the counts across runs: the counting is on from the start, `coverage` reports the ids that FILE held with the run's, and the run's are merged into FILE as the game ends, a union by category, the categories this game does not know kept as they are.
* The command `ui` (`ui_tree`, #5322) lists the interface's windows and controls shown, as the original's driver's `ui` lists the original's (docs/03 §3.8): each under the one it stands within, with what it draws and its rectangle in the original's screen's pixels, named as the original's control is where it has a name, so that the two lists compare line by line.
  The driver's list holds too the controls that a window of the original keeps apart from its children (the main menu's items, the inventory's tabs and its selected page alone, the equipment's slots; docs/re/window.md, "The interface's controls"), which the game's list holds under the original's names.
  `ui press WINDOW CONTROL` clicks the middle of a control through the same queue as `opensacred/input`, from a script too.
  `ui dump` gives every node shown, a JSON object a line: its name and its window's, its level (the nodes above it), what it draws, its rectangle in physical pixels, its place in the order of drawing, its clip, the area where a click picks it, and its text's font size and laid-out size.
  What a node draws is a `text`, an `image`, a `material`, a `picture` of `ui_layers`' bands, a `fill` of a colour or a border, or nothing of its own, a plain `node`.
  The mirrors of `ui_layers`, laid out under cameras of their own at the original's pixels, are left out of both.
* Bevy's layout (Taffy's rounding) rounds a node's place within its parent to a whole pixel and its size by its edges, so that an edge stands within half a pixel a level, and a pixel more for a far edge, of where the unrounded layout puts it.
  The rectangles of two window sizes, the second k times the first, so agree within `(level + 3) / 2 · (1 + k)` pixels, not to a pixel: 4 at most at 1,920 × 1,080 and 3,840 × 2,160 on the main menu, the choice, the bar and the inventory, whose fonts are k times to a hundredth.
  A text's rectangle is its glyphs' measure at the window's pixels, within 3 pixels there; a text that wraps may break its lines elsewhere.
* `tools/game/sizes.py` (#5324) checks the frames across window sizes by relations that need no reference frame, so that 4K, wide and narrow screens are checked without a person.
  Its relations: a scene run twice gives the same frames and dump; a paused game's two frames in a row agree; the frame at twice the height, halved, shows the same world; a wider and a narrower one keep its centre; the camera moved by whole cells moves the still world by their pixels; the dump at twice the height is the first's times two within the rounding above.
  Each run is hidden, under the fixed step and one seed, its scene reached by a script within the game (`--script`); its frames are raw PPM (`screenshot FILE.ppm`), which Python reads with its standard library.
  Under the fixed step the streamer brings in the whole 3 × 3 about the hero at once, whatever the window shows (`sectors::Streamer::at_once`, #5331), so that one script with one seed walks the creatures alike at any width.
  The rules of the play that read the screen themselves stay with the window, as the original's do, and the relation of a wider and a narrower width holds only where none acts: only the lava's vents in view roll (`lava_bursts::vent`).
  The world's comparisons use the screenshot test's blocks and tolerance and leave out what the dump says the interface draws, and the hero's place in a shift.
  The screenshot test of the synthetic world (`scene_tests`) checks the relations of twice the height and of a wider and a narrower width as well, at every run of CI.
* Its relation 7 (#5477) compares the first frame of each size with its reference, interface and all, by the same blocks and tolerance; a frame that differs is written beside it with its blocks that differ marked, with the lines that run it again and that approve it.
  The references lie in a store outside the repository, `references/sizes` in the game's data directory by default (`--store`), a frame a file under the assets' mark, the scene and the size (`tools/game/references.py`).
  The mark is the hash of every archive's entries, their names, CRC-32s and sizes, read from the archives' central directories: the developer's assets carry no `converted.ron`, which only `install` writes, and a conversion that writes the same files again keeps the mark.
  A reference is approved only by `--approve`, which makes the first frames of the runs under `--out` the scenes' references, the game not started; a run under a mark with no references compares nothing and says so, and the references of another mark are set aside, never compared.
  `report.html` under `--out` shows each frame beside its reference and, where `--original` holds `<scene>.png`, the original's frame of the scene, for the review alone: the original draws at 1,024 × 768 (docs/05 §1, "Resolution").
  The full matrix runs by hand; the store and the report are pictures of the converted assets and stay on the machine (docs/08 §3).
* `tools/game/scenario.py` (#5474) reads scenarios: TOML files, or JSON for generators, of the game's script lines and of expectations, in the format its header gives.
  A scenario's steps run as one script within the game, under the fixed step and one seed, so that a run repeats; the n-th `command` event of the run is the n-th line of the script, which a step's label names.
  `run` starts the game hidden for each case, on a free port of remote control, with the case's seed, step, size and a settings' directory of its own, reads the events' channel until the script's last line, ends the game and checks the run.
  A run's directory, `<out>/<case>`, holds its `manifest.json` (the commit and whether the tree was clean, the version, the assets' mark, the seeds, the GPU and its driver, the size, the times), the case, the script, the events, the game's log and its frames.
  `--twice` runs each case again: its frames must agree to the byte and its events, the commands' own aside, to the field, which the fixed step promises.
  A failed case prints the line that runs it again.
  `check` reads a run's directory after the run (`scenario.json`, `events.jsonl`) and writes its `findings.json`, PASS, FAIL or NONE a check.
  Its expectations bear on the channel's events, on the labelled steps' JSON, on the run's frames (one the same as or other than another by the share of `sizes.py`'s blocks that differ), and on another run's same measure within a tolerance: an absolute value, a share of the value expected, or the two sides' spread.
  A frame that `matches = "reference"` is compared with its case's reference by the same blocks (#5770): a store of its own, `references/scenarios` in the game's data directory by default (`--store`), holds a frame a file under the run's assets' mark, the case, the size and the frame's name (`tools/game/references.py`).
  Only `--approve` makes a run's frames its case's references, in place of its earlier ones; a frame with no reference under the run's mark is NONE, and one that differs is written beside it with its blocks that differ marked.
  The run's `report.html` shows each such frame beside its reference; the store and the report stay on the machine (docs/08 §3).
  `scenario.replay` plays a case's script live on a game that remote control drives without a script of its own, the original's driver, into a run's directory that `check` reads alike: the waits slept, the outputs and events made the game's by an adapter, each record stamped with the adapter's clock.
  The scenarios written by hand live in `tools/game/scenarios/`, which the runner's tests read and compile; `strikes.toml` is `conformance.py strikes`, the original's side replayed (#5775).
* `tools/game/clips.py` (#5750) checks every creature type's clips by their structure, with no frame: it lists the types (`stage list`), shows each clip of each type's listing on the stand and reads its poses (`stage poses --frames N`), a pose a time from the clip's start to its end.
  Its rules: the clip plays on the stand; its animation's length is the listing's; a clip of a looping slot (standing, the fight stance, walking, running) ends in the pose it began with; an item held keeps one distance from the bone of the hand or the back that holds it.
  A bone closes within twice its largest step between two poses in a row: most converted loops end about a step's motion from their start.
  Where the original's `PAK/models*.pak` is available (`--game-dir`), a bone whose original GRN first and last keys jump at the wrap passes while our clip's wrap stays within tolerance of the original's own wrap.
  A pose is set and applied within the command (Bevy's `animate_targets`), so that it needs no frame and no clock, and it places each node in the creature's model, its own placement left out.
  A type whose model and items held are an earlier type's is checked as that one; a failure prints its type, its clip and its rule with the line that checks the type again.
* `tools/game/sweep.py` (#7217) provides eight independent, composable sweep subcommands (`items`, `sets`, `skills`, `arts`, `creatures`, `sectors`, `quests` and `saves`) that drive a hidden, muted `opensacred-game --remote` instance from `assets-src/` tables, merge into `--coverage FILE`, audit `ERROR` and `WARN` logs via `remote.py`, and write reports under `--out`.
* Bevy's own methods (`rpc.discover`, `world.query`, `world.get_resources`, `world.mutate_resources`, …) see what is registered for reflection, which is none of the game's types yet.
* `world.mutate_components` of `bevy_remote` 0.20 panics on an entity that is gone (`bevy_ecs::world::World::entity_mut`), so that a call on an object of a sector that has unloaded ended the game (#456, 2026-10-21).
  The game registers its own method under that name after Bevy's, which takes its place: it looks the entity up and answers `ENTITY_NOT_FOUND` (-23401) for one that is gone, as Bevy's other methods on an entity do, and hands the rest to Bevy's.
  Bevy fixed it in bevyengine/bevy#26438, which 0.20.1 does not carry; a test of `remote` fails once the Bevy in use does, and the game's method goes then (#4843).
* The client, `tools/game/remote.py`, uses the standard library alone: `exec "zoom 1.5"`, `state`, `wait-state`, `wait-ready`, `key F11`, `type`, `click X Y`, `move`, `wheel`, `screenshot FILE`, `logs`, `wait-log PATTERN`, `events`, `wait-event KIND NAME [FIELD=VALUE…]`, `call METHOD`, `shell`, and `--port`; `state --json` gives the state as the method returns it, `exec --json` the command's JSON.
  `shell` (#550) reads lines until `:quit`, for driving a game by hand: a line is a command of the game, one starting with `:` a call of the client with the same arguments (`:state`, `:key Escape`, `:screenshot FILE`), and `:logs` goes on from the last record shown; `:follow on` prints the new records after each line, `:json on` the commands' JSON.
* Agent sessions run the game so that it neither covers the maintainer's screen nor touches the maintainer's settings: `--remote --hidden --mute --settings <scratch>/settings.toml --log-file <scratch>/game.log`, the window hidden (#556).
* Screenshots and logs taken this way are pictures of the converted assets: they stay local, but for the frames and recordings of a problem, which its issue or pull request carries as attachments (`gh … --attach`; docs/08 §3, #1222, #3654).
* Done 2026-10-19 (#175), in a module `remote`, with the client `tools/game/remote.py` and the recipe in docs/03 §3.7.
  The input waits in a queue that sends each message in its frame before Bevy reads the input: a key's release `hold` frames after its press (1 by default, #1409), a click's press a frame after the cursor's move and its release `hold` frames later (2 by default), so that the game's systems see the key and the button held.
  The cursor the game steers by is now the one its input saw last (`hud::Pointer`), the system's moves and the protocol's alike, so that a click sent from afar moves the hero and the system's cursor stays where it is.
  Bevy's own methods see no type of the game for reflection yet: `opensacred/state` and the commands cover what the plan named.
* Done 2026-10-19 (#176): the project skill `game` (`.agents/skills/game/SKILL.md`), which says when to take a script and when the remote protocol, how to start the game without covering the desktop or touching the maintainer's settings, what the client does, the commands and the keys, and the rules for screenshots; AGENTS.md's commands name it.
  No MCP server: the skill and `remote.py` need nothing installed, where the MCP server `bevy_brp_mcp` (0.23 for Bevy 0.20), whose tools are discoverable but generic, has to be installed and to follow Bevy's releases; it stays the option if the skill falls short.
* `bevy_brp_extras` 0.23 has ready methods for screenshots and keys; the game's own methods are a few small systems that do not wait for its releases after Bevy's.

## 9. Keys

The keys of `controls.toml` and their defaults: `docs/12-game-reference.md` §3, made from the module `controls`.
The mouse is not in that file:

| Button | Where | What it does |
|---|---|---|
| Left | the game | the hero runs to the cursor; on a foe, attack it, and held, strike on; with Ctrl, strike at once |
| Right, on a foe | the game | make the selected combat art |
| Middle | the game | held, the overview map |
| Wheel | the game | zoom |
| Either | a movie | held, stop it, as the original's player |

Esc in the game closes the world map, else the quest book, else the inventory's windows, else opens the pause menu, and in the menus goes back a screen.

The game's keys are the original's (#1536): its F1 to F6 bind the combat arts, F8 and F9 load and save the quick save, and Shift held walks, so the game's own tools take the keys it leaves free, F7, F11 and F12, and the key under Esc, which opens the original's console too.
The keys' help takes the original's H for its help screen (#4001), in a game alone: a letter of the hero's or a save's name, or of the console's line, is typed, not taken.
Every key is in a file of its own, `controls.toml` beside `settings.toml` (#1553, the module `controls`), and `docs/12-game-reference.md` §3 gives the defaults:

* An action of the game to the list of its keys, in a section for each place they work: `[world]`, `[interface]`, `[tools]` and `[movie]`.
  A key by its place on the keyboard, named as on a US layout, so that `I` is `I` on any layout, whatever letter another layout shows on it (docs/decisions/interface.md, "Keys by their place on any layout"): a letter, a digit, `F1` to `F24`, `Space`, `Escape`, `Enter`, `Backquote`, the arrows, the keypad's (`NumpadEnter`, `NumpadAdd`, …), `Shift`, `Control`, `Alt`, and the modifiers held with a key before it (`Shift+Space`).
  A key asks for its modifiers and lets the others be held too (Q drinks while Shift walks), but a key of more modifiers that are held wins over it in its section.
* The game writes the file with the defaults, each action under a comment of what it does, where there is none: beside the file `--settings` names, else in the configuration directory.
  An action the file lacks takes its default (deleting the file brings back them all); an unknown section, action or key's name is a warning in the log, the default kept; two actions of one section on one key are a warning.
* Not in it: the editing of a line of text (the console's and the hero's name's: Enter, the arrows, Tab, Ctrl+V and Ctrl+C), and the mouse's buttons.
* The keys' help (H) names the keys as the file has them, and so do the bar's buttons' and the belt's tooltips and the spells page's keys over the arts (#1980).
  The scripts' tips name a key that they quote by the original's name for it (`'H' key`, `'TAB' or 'M' key`) as the file binds its action, where it binds it otherwise than by default (`Controls::quoted`, #4001).

H shows these keys in the game, with the console's, by where the keys work (a module `help`, 2026-10-19, #196); the command `keys on|off` shows and hides it.
In the world it stands for the original's three boxes (docs/decisions/interface.md, "Help in the world lists every key").
Over the inventory, the smith's, the merchant's or the combat master's window or the world map, H shows in the list's stead the original's boxes that tell that window's parts, at their places (`help_boxes`, #4003; docs/re/interface.md, "The help screen"), and the help ends as the inventory hides, as the original's.
Its words are Fluent messages of `crates/opensacred-game/text/en-US/help.ftl`, embedded in the game, the game's own texts beside the original's converted `global.ftl` (`own_texts`, #1986).

## 10. Saves by hand (#4100)

A save is `saves/GAMEnn.sav` beside the settings' file (`%APPDATA%\OpenSacred\saves\` by default), a ZIP that 7-Zip opens, of text parts in RON, each read by its fields' names (the header of `saves`):

| Entry | What it holds |
|---|---|
| `header.ron` | what the saves' window lists: the version of the layout that wrote it, the save's name, the hero's class, name, difficulty and level, the game's time of day, the computer's time of the save, and the script tree of an Underworld game |
| `picture.png` | the save's picture, which a save may lack |
| `character.ron` | the hero's character, what it carries from game to game (#4192): its name and class, its experience, attributes and skills (`base`), arts, art slots and selected art, combos, pack (the gold, the backpack, the items worn, the quests' items, the books read), weapon sets, statistics, wins and counters; copied as `heroes/heroNN.ron` beside the saves, it stands on the choice's pedestal NN |
| `hero.ron` | the state of its game: its place, floor and heading, health, effects, home, the calendar, the scripts' queue, the shots' chain, the knock-downs' marks, the camera's zoom, its walk under way and the windows shown |
| `scripts.ron` | the game's seed, the scripts' state and what their play changed of the placements |
| `world.ron` | the creatures that the sectors keep, the followers, the hero's own horse, the drops, the town stash, the merchants' stock, the land explored, the weather, the buildings' states, the scripts' traps and gold arrows |
| `live.ron` | the names that the save's references point at (`refs`), the creatures' doings, the things in flight, the bodies, the changelings' animals, the scripts' special objects and the looks |

A value changed in a part is what the game loads: the gold in `character.ron`'s `pack`, a skill's base in its `base`.

A field may be left out where its absence is plainly harmless: it reads as the state that the game is in when there is nothing of it (`saves.rs`):
- in `character.ron`, the selected art, its combos, the statistics (`tally`, `kills`, `history`, `wins`), the runes given, the quests' counts and the survival counter;
- in `hero.ron`, its effects, its home, the scripts' queue, the shots' chain (1), the knock-downs' marks, the camera's zoom (1), the walk under way and the windows shown;
- `world.ron` whole: no creature kept, no follower, no horse, nothing dropped, an empty town stash, the merchants' stock not made yet, nothing explored, no weather, the buildings as they stand at first, no trap and no arrow;
- in `live.ron`, everything but `refs`;
- in an item, its amount (1) and its sockets;
- anywhere, a field that is an `Option`, which reads as `None`.

Every other field is required, and a save without one is refused, the log naming its file, its part and the field:
- the header's every field but its script tree;
- the character's name, class, experience, attributes and skills (`base`), arts, art slots, pack and weapon sets;
- the hero's place, floor and heading, health and calendar;
- the scripts' part whole, and the names' table `refs`;
- an item's kind, type, level, key and quality, and a creature's type.
A part whose text is no longer RON is refused the same way, and a save whose header does not read stands in the saves' window as a row that does not load.
A game writes every field of every part, whatever its value.
