# The game's command line, commands and keys

Generated from the code's registries by the test `reference::the_reference_is_current` of `opensacred-game`; `UPDATE_GAME_REFERENCE=1 cargo nextest run -p opensacred-game -E 'test(reference)'` writes it again, and nothing else does.
What no registry holds, why and how the parts fit, is in `docs/10-game-tools.md`.

## 1. The command line

`opensacred-game [OPTIONS]`, its options:

| Option | What it does |
|---|---|
| `--assets ASSETS` | Directory of the converted assets (opensacred-convert all): assets (falling back to the main checkout's assets/ when run from a Git worktree), or in the packaged build assets in the user's data directory (%LOCALAPPDATA%\OpenSacred on Windows) |
| `--reconvert` | Force reconverting the player's assets from the Sacred Gold installation (packaged builds) |
| `--settings FILE` | The settings file, instead of settings.toml in the user's configuration directory (%APPDATA%\OpenSacred on Windows) |
| `--log-file FILE` | The log file, instead of logs\opensacred.log in the user's state directory (%LOCALAPPDATA%\OpenSacred on Windows); the two before it are kept with a number before the extension (opensacred.1.log, opensacred.2.log) |
| `--windowed` | A window for this run, whatever the settings say (F11 switches) |
| `--borderless` | Borderless full screen for this run, whatever the settings say (F11 switches) |
| `--width WIDTH` | The window's width in physical pixels for this run; the settings' by default |
| `--height HEIGHT` | The window's height in physical pixels for this run; the settings' by default |
| `--gpu NAME` | Preferred GPU adapter name (case-insensitive substring) for this run, overriding settings.toml's graphics.gpu (WGPU_ADAPTER_NAME takes precedence when set) |
| `--class seraphim\|gladiator\|mage\|wood-elf\|dark-elf\|daemon\|dwarf\|vampiress` | The hero: its model, clips and footsteps, which the options below override (the Seraphim by default) |
| `--sector X,Y` | The sector to start in, as X,Y on the 100 x 100 grid, at its centre; by default the hero's start in its start script |
| `--zoom ZOOM` | The camera's zoom at the start, 0.5 to 2 as in the original: 2 shows twice the world (1 by default, a loaded save's own; the mouse wheel changes it) |
| `--hero HERO` | The hero model, relative to the asset directory |
| `--idle IDLE` | The hero's clip when standing |
| `--walk WALK` | The hero's clip when walking |
| `--run RUN` | The hero's clip when running |
| `--walking` | Walk rather than run, as though Shift were held (the console's `gait run` lets it go) |
| `--creature CREATURE` | The hero's creature record in Creature.pak, for its speeds (by default the class's own) |
| `--tree TREE` | The script tree (`netscript/<tree>/`) whose start script places the hero and whose scripts the NPCs and the objects; by default the class's |
| `--footsteps FOOTSTEPS` | The hero's footstep sound profile |
| `--leave-open` | Leave the new game's first window and the tutorial's tips open, which the command `new-game` and a game that the command line names otherwise close by OK and No more Tips, as the original's driver does (#1343); the menu's game leaves them open |
| `--target X,Y` | Send the hero this many cells along X,Y (screen right-down, left-down) at the start |
| `--time HH:MM` | The time of day at the start, as HH:MM (08:00, as in the original) |
| `--name NAME` | The hero's name (by default the class's own, as the choice of the hero gives it) |
| `--difficulty DIFFICULTY` | The difficulty: bronze (by default), silver, gold, platinum or niobium |
| `--chosen CHOSEN` | A hero of the heroes' folder, by its slot of the choice's pedestals, 0 to 7 (`exports`: those the player exported, and the installation's, the Dwarf of 6 and the Daemon of 7, as the game makes the folder), whose whole character, its values, skills, combat arts, items, gold and statistics, the hero of its class takes as it stands (#2552, #4193) |
| `--screenshot SCREENSHOT` | Save one frame to this PNG, or raw PPM where it ends in .ppm, once the scene is ready, then exit |
| `--frames FRAMES` | Frames to render between the scene being ready and the screenshot or the recording; 30 by default |
| `--record DIR\|FILE.mkv` | Save that many frames to DIR/frame-NNNN.png once the scene is ready, then exit; into one FILE.mkv instead, losslessly in FFV1 with each frame's times, when the path ends in .mkv (FFmpeg encodes it) |
| `--record-frames RECORD_FRAMES` | Frames to save with --record; 90 by default |
| `--benchmark SECONDS` | Render as fast as the machine does, without vsync and without the focus too, for this many seconds, print the frame rate and exit |
| `--exec COMMANDS` | Run these commands, between semicolons, from the start (`help` lists them), for example "new-game --class mage; wait ready; screenshot a.png; quit" |
| `--script FILE` | Run the commands of this file from the start, a line each, after those of --exec |
| `--coverage FILE` | Count the content run from the start, as `coverage on` does, the counts kept in this file across runs: `coverage` reports those it held with the run's, and the run's are merged into it as the game ends; a category that this game does not know is kept as it is |
| `--remote [PORT]` | Listen for remote control on this port of 127.0.0.1 (Bevy's Remote Protocol): given none, inside a Git checkout a port of this worktree's own recorded for tools/game/remote.py, else 15702; the window then opens without taking the focus |
| `--hidden` | Keep the window hidden, a window as with --windowed, for a run driven from afar: it is on no screen, taskbar or Alt-Tab, draws on and takes its screenshots, and takes the size --width and --height ask, larger than the monitor too |
| `--mute` | No sound for this run, whatever the settings say: the effects, the speech, the music, the ambient loops and the movies all silent from the start, for a game driven in the background (a recording's sound track silent too) |
| `--seed SEED` | The seed of the run's rolls, which the log tells of every run, to play one again; the clock's by default, as the original seeds its rolls with the time |
| `--fixed-step MS` | Advance the game's time by MS milliseconds every frame, whatever the wall clock, and stand it while what loads is not in, so that one script with one --seed renders the same frames at any window size, the sectors about the hero coming in at once whatever the window shows; the script, the screenshots and the recordings run on the frames that advance it, which come as fast as the machine makes them, without vsync and without the focus too |

## 2. The commands

A command runs from the console, `--exec`, `--script`, the command `exec` and remote control alike (docs/10 §6); `help [COMMAND]` prints its help in the game.

| Command | What it does |
|---|---|
| `new-game` | End the game, if any, and start a new one, with the command line's options of a game (the command line's `--class seraphim\|gladiator\|mage\|wood-elf\|dark-elf\|daemon\|dwarf\|vampiress`, `--sector X,Y`, `--zoom ZOOM`, `--hero HERO`, `--idle IDLE`, `--walk WALK`, `--run RUN`, `--walking`, `--creature CREATURE`, `--tree TREE`, `--footsteps FOOTSTEPS`, `--leave-open`, `--target X,Y`, `--time HH:MM`, `--name NAME`, `--difficulty DIFFICULTY`, `--chosen CHOSEN`, §1) |
| `menu` | Back to the main menu |
| `save NAME` | Save the game as NAME, as the saves' window does: over the slot's save of that name, else into the first free slot, its picture taken first (#1957, #4019). A script waits until the save is written; a remote client waits for the log's `saved in`. |
| `load NAME` | Load the save NAME, a slot's by its name or a file's: a game of its hero starts, the hero where it was saved. Its scripts and its world stand as they were saved: the creatures, the followers, the drops, the town stash, the merchants' stock, the map and the weather. |
| `saves` | The saves, the newest first: each its name, its hero, class, level and difficulty. In the remote protocol's format `json` (docs/10 §8) an object of `saves`, each of `file`, `name`, `hero`, `class`, `level` and `difficulty`. |
| `quit` | End the process |
| `sector X,Y` | Put the hero at the centre of sector X,Y of the 100 x 100 grid, on the ground or in a room of a building there, or on the ground nearest it where it cannot stand and walk there; the sectors stream around it |
| `cell X,Y [FLOOR]` | Put the hero on global cell X,Y, or +DX,+DY cells from its own, whatever the cell: on the ground, or on floor FLOOR of a building there, 0 the ground even within its walls |
| `cell-info [X,Y]` | What a cell of the loaded sectors is, the hero's by default (X,Y or +DX,+DY): its ground, the floors over it, what stands in it, and whether it is a pocket. In the remote protocol's format `json` (docs/10 §8) an object of `cell`, `sector` and `in_sector` (each [x, y]), `ground` (its nature), `ground_byte`, `flags`, `walkable`, `flown_over`, `entrance`, `bridged`, `closed`, `heights` and `standing` (each the four corners), `building` ([x, y], or null), `inside` (each of `layer`, `floor` (`building` and `floor`, or null), `walkable`, `room`, `exit`, `stair` (`floors` and `by`, or null), `flown_over` and `closed`), `pocket` (its places, or null) and `occupants` (each of `id` (null for the hero), `hero`, `type`, `level` and `hostile` (or nulls), `object`, `health` ([current, most], or null), `door` (open, closed or null), `place` and `model`). |
| `nearest [X,Y]` | Where `sector` would land the hero for a cell, the hero's by default (X,Y or +DX,+DY): the cell itself, a room of a building's floor, or the nearest cell of the ground that it can walk on from |
| `go X,Y` | Send the hero to cell X,Y, or by +DX,+DY cells along X,Y (screen right-down, left-down), as a click does |
| `gait walk\|run` | Walk as though Shift were held, or run |
| `zoom ZOOM` | The camera's zoom, 0.5 to 2 as in the original: 2 shows twice the world |
| `time HH:MM` | Set the clock, as HH:MM |
| `setrain N` | Start the rain of intensity N, 1 to 100, or stop it with 0, as the original's `setrain` |
| `setfog N` | Start the fog of intensity N, 1 to 100, or stop it with 0, as `setfog` |
| `setsnow N` | Start the snow of intensity N, 1 to 100, or stop it with 0, as `setsnow` |
| `setquake N` | Shake the screen by a third of N pixels, 1 to 100, falling by 10 a second, as `setquake` |
| `music on\|off` | The music and the ambient loops |
| `movie NAME…` | Play the movie NAME (intro, extro, introuw, extrouw, act1 to act4, ascaron, oem) as the original's player does: Escape, Space or either mouse button stops it; more NAMEs one after another, as one request plays them (the start's logos: ascaron oem). The movie plays over everything, the game standing, until it ends or is stopped; `state` names it while it plays. |
| `movies on\|off` | The movies that play by themselves (the start's logos, the scripts', GameEnd's) for this run, as the settings' `[movies] show` says, which a driven run leaves off |
| `pause on\|off` | Pause the game without the pause's menu, for a still frame, or go on |
| `step N` | In a paused game, run the game's time for N steps, each rendered, as N frames of a game that goes on would: the player's keys and clicks and the sounds' starts stand with the pause. A script waits for them |
| `screenshot FILE` | Save the next frame to FILE, a PNG, or a raw PPM where FILE ends in .ppm, and go on |
| `record DIR\|FILE.mkv N` | Save N frames to DIR/frame-NNNN.png, or into FILE.mkv (FFV1 with the frames' times, through FFmpeg), and go on, in a menu too. In a game the frames start once its scene is ready, in a menu with the next frame. FILE.mkv holds each frame at its time to the microsecond, the times in a text track, the game's sound in FLAC and the run's tags; the game's end finishes it with the frames it has, and a change of the window's size ends it with the frames before. |
| `benchmark SECONDS` | Measure the frame rate for SECONDS, print it and go on |
| `events on\|off [fight\|quest\|clip\|streaming\|command\|art\|effect\|item\|window\|script\|sound\|skill…]` | Take the game's events of each KIND, all by default, into the channel that remote control's `opensacred/events` reads, or stop taking them, and name the kinds taken; remote control takes fight, quest and streaming as it starts |
| `coverage [on\|off]` | The coverage of the content run: turn its counting on or off, then report each category's ids run of all the assets' tables name, those excluded, and those not run (#5756). The counting reads the events' channel, whose kinds fight, streaming, art, effect, item, window, script, clip, quest and sound it takes as it turns on; the categories are the creature types killed, the sectors spawned, the arts and the spells made, the effects given, of the ids that the original's content gives, the items' kinds picked up, worn or used, the equipment's slots worn, the interface's windows shown, the scripts' functions run, those of the tree played, the clips that each creature type began, of its model's (as `stage list TYPE` lists them), the stages that the quests of the tree played reached, set up, triggered and won, and lost where a quest has its `OnLose`, and the sounds' files played, of the sound index's samples and music that the assets hold. A content that cannot be reached is excluded with its reason in `coverage-exclusions.ron`. Under `--coverage FILE` the counting is on from the start and the ids run are those that FILE held as the game started with the run's, which the game merges into FILE as it ends. In the remote protocol's format `json` (docs/10 §8) an object of `on` and `categories`, each of `category`, `run` (its ids), `all` (their count), `not_run` (its ids) and `excluded` (each of `id` and `reason`). |
| `stage [TYPE] [ACTION]` | The stand of the animations (#5748): end the game played, if any, and start a bare one, with no script, sector, music or interface, held still on a backdrop of its own, the hero hidden at its centre; with a TYPE, a creature of that type on it, playing a clip and holding the weapons asked; or what an action does. The creature stands at the stand's centre, peaceful and common, turned to the heading, and plays the clip CLIP looping, its standing clip without one, by the real time, the game's speed and its motion's own factor; on a stand already up it takes the place of the one shown, with no load. Each `--weapon` puts a weapon or a shield in its hands, in their order, as a script's `CreateNPC` gives a creature its items: its clips then those of what it holds. A clip that `stage list TYPE` does not list goes to the events' channel as `clip missing` (its `creature` and `clip`), and the stand shows nothing; `wait staged` waits until the creature is drawn. (`--clip CLIP`: The clip, by its name in the model as `stage list` gives it, case aside; `--heading HEADING`: The heading that the creature faces, in degrees on the screen: 0 to the right, 90 down; 0 by default; `--weapon ITEM`: A weapon or a shield that the creature holds, by its item type; again for another) |
| `stage list [TYPE] [ACTION]` | The clips of the creature type TYPE's model, with no game played: each one's name, its motion slots, its length in seconds and its motion's own factor of speed where it is not 1, by their lowest slot; without a TYPE, the creature types that have a model, each with its model's file. In the remote protocol's format `json` (docs/10 §8) an object of `creature`, `model` (its file in the assets) and `clips`, each of `name`, `slots`, `length` and `factor`, unrounded; without a TYPE, an object of `creatures`, each of `creature` and `model`. `stage list hero CLASS` lists the class's hero's clips by its weapon sets. |
| `stage list hero seraphim\|gladiator\|mage\|wood-elf\|dark-elf\|daemon\|dwarf\|vampiress` | The clips of the class CLASS's hero by its weapon sets, with no game played: for each set, the weapons that the stand puts in its hands (`stage hero --set N`), and its standing clip, its fight stance's, its walk's, its run's, its attacks' and its defending clip, as the game's hero picks them, `none` for one that its model has not. In the remote protocol's format `json` (docs/10 §8) an object of `class`, `creature`, `model` and `sets`, each of `set`, `items` (null where no weapon is of its kind), `stand`, `stance`, `walk`, `run`, `attacks` and `defend`, null for a clip that its model has not. |
| `stage hero seraphim\|gladiator\|mage\|wood-elf\|dark-elf\|daemon\|dwarf\|vampiress` | The class CLASS's hero alone on the stand, a creature of its type, holding the weapons of its weapon set N and playing the clip CLIP, the set's standing clip without one. The weapon sets are the classes of what a hero holds, by which its model picks its clips: 0 bare hands, 8 a one-handed weapon in each hand, another a weapon of that kind. The stand puts in its hands the first weapon of the set's kind that it can show, as `stage list hero CLASS` lists them, and refuses a set that no such weapon holds, taking down what it showed. The set's standing clip is the one that the game's hero stands in, its own cases among them. A clip that its model has not goes to the events' channel as `clip missing`, and the stand shows nothing; `stage sheet` and `stage poses` take the hero as they take a creature. (`--set N`: The weapon set; 0 by default; `--clip CLIP`: The clip, by its name in the model as `stage list TYPE` gives it, case aside; `--heading HEADING`: The heading that the hero faces, in degrees on the screen: 0 to the right, 90 down; 0 by default) |
| `stage sheet FILE` | N frames of the stand's clip at equal times from its start, drawn into one PNG at FILE in rows, each cropped to the creature's box over them all. The frames are posed and captured one at a time once the creature is drawn, whatever the clock and the pause, so that two sheets of one creature and clip are the same bytes on one machine. The rows hold as many frames as the fewest that make a square. A script waits until the sheet is written, as it waits for a screenshot, and `wait staged` waits for it too; the log tells its end (`stage: the sheet FILE written`). (`--frames N`: The frames, the first at the clip's start) |
| `stage poses` | The poses of the stand's clip at N equal times from its start to its end, both of them: each node of the creature's model that its animation moves, and each item that it holds, placed in its model. Each pose is set and read at once, whatever the clock and the pause, once the creature is drawn with what it holds, which `wait staged` waits for; until then the command is refused. A place leaves the creature's own placement out: it is the product of the transforms from the model's root, in the model's units. The lines give the clip's length, then a line a pose of its time and the place of each item held. In the remote protocol's format `json` (docs/10 §8) an object of `creature`, `clip`, `length` (in seconds, as its animation gives it) and `poses`, each of `time` (in seconds from the clip's start), `bones`, each of `name`, `translation` (`x`, `y`, `z`) and `rotation` (a quaternion's `x`, `y`, `z`, `w`), and `held`, each of `item` (its type), `on` (`left`, `right` or `back`), `bone` (the creature's node that it hangs from), `translation` and `rotation` (its model's root's), unrounded; `tools/game/clips.py` checks the clips by them. (`--frames N`: The poses, the first at the clip's start and the last at its end) |
| `stage off` | End the stand's bare game, to the main menu |
| `window borderless\|windowed [WIDTH] [HEIGHT]` | Borderless full screen, or a window of WIDTH x HEIGHT; kept in the settings |
| `overlay [on\|off]` | Show or hide the debug overlay (F7), toggled without a switch; kept in the settings |
| `log [on\|off]` | Show or hide the log's panel (F12), toggled without a switch; kept in the settings |
| `console [on\|off]` | Open or close the console (the key under Esc), toggled without a switch |
| `keys [on\|off]` | Show or hide the keys' help (H), toggled without a switch |
| `ui [ACTION]` | The interface's windows and controls shown, as the original's driver lists the original's: each named as it names the original's where it has a name, under the one it stands within, with what it draws and its rectangle in the original's screen's pixels |
| `ui press WINDOW CONTROL` | A click in the middle of the control CONTROL shown within the window or control WINDOW, as the player's, the last such where several are (`--button left\|right`: left by default) |
| `ui dump` | Every node shown, a JSON object a line, in the tree's order: its name and its window's (null where it has none), the nodes above it, what it draws, its rectangle in physical pixels, its place in the order of drawing, its clip and the area where a click picks it, its text's font size and laid-out size in physical pixels |
| `state` | The state of the process, the game, the hero, the clock and the frames, the drops nearest the hero and the compass's targets: the overlay's values. In the remote protocol's format `json` (docs/10 §8) the object that `opensacred/state` gives. |
| `seed` | The seed of the run's rolls, which --seed gives again, and the game's |
| `creatures [RADIUS]` | The creatures within RADIUS cells of the hero (20 by default), the nearest first, as the original's driver lists them: each one's id, type, cell (and floor inside), health and level, and whether it is hostile or peaceful, awake, fighting, a champion or a boss, dying, or of a dialogue. In the remote protocol's format `json` (docs/10 §8) an object of `radius` and `creatures`, the nearest first, each of `id` (as the lines print it), `type`, `cell` ([x, y]), `inside` (the floor or the inside layer, or null), `health` ([current, most], or null), `level`, `hostile`, `awake`, `fighting`, `rank` (common, champion, boss or levelled), `dying`, `dialogue` and `target` (an id, or null). |
| `doings [RADIUS]` | The named creatures within RADIUS cells of the hero (20 by default), the nearest first, each with its id, the name a save refers to it by, its distance in cells and what it is doing as a save keeps it (#3756). In the remote protocol's format `json` (docs/10 §8) an object of `creatures`, the nearest first, each of `id` (as the lines print it), `name` (`"Hero"`, or `{"Placed": N}`, `{"Born": N}`), `cells` and `doing` (null, or its fields as a save writes them, its entities as their bits). |
| `unsaved [RADIUS]` | The named creatures within RADIUS cells of the hero (20 by default), the nearest first, each with the components of the game that neither a save keeps nor a load makes again (#3756). In the remote protocol's format `json` (docs/10 §8) an object of `radius` and `creatures`, each of `id`, `name` and `components`. |
| `stashes [RADIUS]` | The hidden stashes and the scripts' mouse events within RADIUS cells of the hero (20 by default), the nearest first: each its cell, its function, its text's name, its uses and its look, and their count in all. In the remote protocol's format `json` (docs/10 §8) an object of `radius`, `total` and `stashes`, the nearest first, each of `cell` ([x, y]), `function`, `text`, `uses`, `endless` and `look` (blink, sparks or hidden). |
| `stats [ID]` | A creature's fight values, the hero's by default; ID as `creatures` prints it, or its index. Its type, level and health, the hero's base attributes, its attack and defence values, each kind's least and most damage, its resistances and its attack speed, each already multiplied where the original's driver prints them raw with their multipliers. In the remote protocol's format `json` (docs/10 §8) an object of `id` (null for the hero), `type`, `level`, `health` ([current, most]), `rank` (as `creatures` gives it), `attributes` (the six base ones, or null), `combat` (null where it has no fight values: else `attack`, `defence`, `damage` (each kind's [least, most]), `resistances`, `multipliers` (`damage`, `resistances` and `spells`, each kind's) and `speed`) and `effects` (each of `id`, `value`, `whole`, `art` and `left`, its seconds), the values unrounded and the kinds in the lines' order. |
| `spawn TYPE` | Make COUNT creatures of type TYPE (as `creatures` prints it) on a cell and the rings about it, whatever the cells are but the hero's, as the original's driver makes them, the hero's cell by default, at their sector's level for the hero's or at LEVEL; hostile or peaceful by their class unless told. They stand on the hero's floor, row by row, made as `CreateNPC` makes them, awake when hostile; their sectors keep them as a fill's creatures. In the remote protocol's format `json` (docs/10 §8) an object of `made` (their ids, as the line prints them and `creatures` lists them), `type`, `cell` (the middle's [x, y]) and `levels` (each one's, in the order of `made`). (`--at X,Y`: The cell, X,Y or +DX,+DY from the hero's; `--count COUNT`: 1 by default; `--level LEVEL`; `--rank champion\|boss`; `--hostile`; `--peaceful`; `--immortal`: They take no damage: a target for measuring the hero's hits) |
| `kill [RADIUS]` | Fell the hostile creatures within RADIUS cells of the hero (5 by default), as if it killed them: they drop and give it their experience |
| `item ITEM` | Throw an item of type ITEM (an `items.pak` slot) about a cell, the hero's by default, as a death's drop is thrown. Gold comes as a pile, a potion as it is, a weapon, an armour or a jewel from the item maker; a type of no drop's kind (a book, a quest's item, an upgrade) as it is; a type that the items' table does not hold is refused. (`--at X,Y`: The cell, X,Y or +DX,+DY from the hero's; `--level LEVEL`: The level the item maker makes it at, the hero's by default; `--key KEY`: The pass's quality key, 0 to 17 (docs/re/items.md): 16 a plain item, 2 to 15 one of the maker's key 16 - KEY, 0 its 14; 16 by default; `--amount AMOUNT`: Gold's pieces, a pile's by the level by default; `--plain`: As its type's record holds it, made by no item maker, as a script's item or the original's driver's `wear` makes one) |
| `wear [ITEM]` | What the hero holds and wears by the original's slots 0 to 18, as the original's driver's `wear` prints them; with ITEM, an item of that type as `item --plain` makes it put on in its slot, or in SLOT, as a click in the inventory puts it on, what the slot held put into the backpack; with --off SLOT, the item of SLOT put into the backpack; after either, the hero's `stats` (#4110). A slot prints as `slot N: KEY type T`, the key the pack's, and the hands, 12 the left and 13 the right, as the selected weapon set's `held type T`. A slot the class has not, or one that takes no such item, is refused, as the class's and the level's refusals are; the hero's fight is made anew. A weapon or a shield given SLOT 12 or 13 goes into the selected weapon set, that hand tried first, else the other, as a drop on the bar's slot puts it, what it replaced put into the backpack, and the hero holds it from the next frame; --off 12 or 13 takes a hand's item out of the set (#5063). In the remote protocol's format `json` (docs/10 §8) an object of `did` (the lines of what it did), `worn` (each of `slot`, `key` (null for a weapon set's half held), `held` and `type`) and `stats` (the hero's `stats` after a change, or null). (`--slot SLOT`: The slot, 0 to 18, that the item goes into; `--off SLOT`: The slot, 0 to 18, whose item goes into the backpack; `--discard`: Discard any replaced or removed item instead of placing it into the backpack) |
| `pack [ACTION]` | The hero's backpack items, gold, books and quest items; `pack clear` empties the backpack grid and cursor, and `pack give ITEM` adds an item directly to the backpack. In the remote protocol's format `json` (docs/10 §8) an object of `did`, `gold`, `held`, `items` (each of `key`, `type`, `level`, `amount`, `sockets`, `at` and `size`), `books` and `quest`. |
| `pack clear` | Empty the backpack grid and cursor item while keeping worn equipment, gold and quest items |
| `pack give ITEM` | Place a generated or plain item directly into the backpack grid (`ITEM`: Item type in `items.ron`; `--level LEVEL`: Level passed to the item maker (hero level by default); `--key KEY`: Quality key for the item maker, 0 to 17 (16 plain roll by default); 16 by default; `--plain`: Use the plain table record without item maker rolls) |
| `socket [SLOT] [ITEM]` | Insert a socketable item into a worn slot (0..18) or backpack item (`--pack KEY`), or empty all sockets with `--clear`, recomputing hero combat stats when worn. In the remote protocol's format `json` (docs/10 §8) an object of `did`, `slot`, `pack_key`, `item`, `sockets_filled`, `sockets_total` and `stats`. (`[SLOT]`: Worn slot (0 to 18, hands 12 and 13); `[ITEM]`: Socketable item type to insert (ring, amulet, rune, smith upgrade); `--pack KEY`: Target an item in the backpack by its key instead of a worn slot; `--level LEVEL`: Level passed to the item maker (hero level by default); `--key KEY`: Quality key for the item maker, 0 to 17 (16 plain roll by default); 16 by default; `--plain`: Use the plain table record for the socketable item; `--tier TIER`: Blacksmith tier, 0 to 5; 0 by default; `--clear`: Empty all sockets on the target item instead of inserting) |
| `use [ITEM]` | Use a potion, rune, book or scripted `Use:` item by type or backpack key (`--key KEY`), optionally giving a potion to the weakest hurt follower (`--follower`). In the remote protocol's format `json` (docs/10 §8) an object of `item`, `kind`, `consumed` and `detail`. (`[ITEM]`: Item type in `items.ron`; `--key KEY`: Backpack item key to use instead of spawning a plain item by type; `--follower`: Give a potion to the weakest hurt follower instead of the hero) |
| `level LEVEL` | The hero's level, its experience at the level's start: its health, values and points follow as at a level-up. A rise adds the points of the difference, so that those spent stay spent; a fall starts them again from none. Its health is refilled. |
| `win` | A win of the game's difficulty for the hero, as the original's console's `win` and the scripts' `InfoPlayer` 27 count one (#2464) |
| `export SLOT` | Export the hero to the slot SLOT of the choice's pedestals, 0 to 7, over what it held (#2551) |
| `exports [ACTION]` | The heroes of the heroes' folder, each slot's: its name, class, level, experience and wins of each difficulty (#2551); `restore` first writes the installation's two heroes into their slots again where those are free (#4193) |
| `exports restore` | Write the installation's heroes, the Dwarf and the Daemon, into their slots 6 and 7 where those hold no hero |
| `experience N\|+N` | Set the hero's experience to N, or add N to it with +N: its level follows as its kills raise it, and its points, health and values as `level` makes them |
| `attack [ID]` | The hero attacks the hostile creature ID, or the nearest, as a left click on it does: it comes into its band and strikes once, or shoots with a bow or a crossbow; ID as `creatures` prints it |
| `take` | The hero goes to take the item lying nearest it, as a left click on it does, and takes it once it stands within its reach. It plays its pick-up and takes the item at the clip's half: gold into its purse, which `state` shows, the rest into its pack. |
| `ride [ID]` | The hero goes to mount the horse ID, or the nearest, as a left click on it does, and gets off where it rides; ID as `creatures` prints it |
| `collect` | The hero collects the items lying about it, as the bar's Collect button sends it: it walks to each that it may carry within 19 cells and picks up those on the 3 x 3 cells about it, until none is left |
| `talk [ID]` | The hero goes to speak to the creature ID, or to the nearest of a dialogue or a combat master, as a left click on it does; ID as `creatures` prints it. Within its reach the creature's dialogue runs and its window shows, or a combat master without one shows its window beside the inventory. |
| `answer [N]` | The dialogue's window shown: its button N (from 1) chosen, as a click on it does, which closes it and runs the button's function; without N, its name, texts and buttons. In the remote protocol's format `json` (docs/10 §8) an object of `text`, `buttons` (each of `index`, `label` and `function`) and `chosen` (null, or `index` and `function`). |
| `hire ID` | Hire the creature ID as the hero's follower, its entry in the portraits' column, as a script's `0x4B` hires it (`sdk_HIRE`); ID as `creatures` prints it |
| `heal [ID]` | A creature's health to its most, or to N (1 to its most), the hero's by default; ID as `creatures` prints it (`--to N`) |
| `effect [EFFECT] [VALUE]` | Give a creature, the hero by default, the effect EFFECT of the value VALUE for SECONDS (60), as the combat arts and the spells give them (`0x582D50`), or clear all active effects with `--clear`: its fight values follow from the next frame (`stats`); ID as `creatures` prints it (`--clear`: Clear every active timed effect on the creature; `--whole WHOLE`: Its whole value; 0 by default; `--seconds SECONDS`: 60 by default; `--art ART`: The art it is keyed by; 0 by default; `--level LEVEL`: The level it carries (the arrowproof's, which its deflection reads); 0 by default; `--id ID`) |
| `hold ID [on\|off]` | Hold the creature ID still as a knock-back holds it, for SECONDS (150, the most a hold lasts), or let it go at its next frame: out of its fight, no step and no strike of its own until its timer fires, as the original's driver's `hold` holds one (#4116); ID as `creatures` prints it. A hold takes off its walk and its strikes and plays no hit clip; `off` puts its timer's count to its period. (`--seconds SECONDS`: 150 by default) |
| `god [on\|off]` | The hero takes no damage, or takes it again; without a switch, toggles. A hit still lands and shows; the health stays. |
| `fly [on\|off]` | The hero goes straight where it is sent, through walls and over water, on the ground's level, through no door and up no stair, or walks again; without a switch, toggles |
| `reveal-map` | Reveal the fog of war and every world-map layer across all sectors of the world, bringing the statistics' explored share to 100 % without unlocking portals or changing scripts |
| `drop [TIMES]` | Make the hostile creature nearest the hero drop, as if the hero killed it, TIMES times, and list what fell |
| `script FUNCTION` | Run the function FUNCTION of the hero's tree as the scripts run one, a function of a quest only while the quest is set up, the hero put where it teleports it; then list the scripts' timers. Each timer prints its id, its function and its minutes still to run; a function that waits for its quest says so. In the remote protocol's format `json` (docs/10 §8) an object of `function`, `ran`, `waiting_quest`, `result`, `world` and `timers`. |
| `quest set-up\|trigger\|exit\|lose QUEST` | Set the quest QUEST up, trigger it, entering it where its trigger runs through, or exit or lose a quest entered and not finished, as the scripts' `SetUpQuest`, `TriggerQuest`, `ExitQuest` and `LoseQuest` do, its sections run in turn and the hero put where they teleport it; then list the quest's flags and the scripts' timers. In the remote protocol's format `json` (docs/10 §8) an object of `quest`, `flags`, `in_log`, `result`, `world` and `timers`. |
| `quests` | List every quest of the active script tree with its flags, log state and active timers. In the remote protocol's format `json` (docs/10 §8) an object of `tree`, `minutes`, `quests` (each of `quest`, `flags`, `set_up`, `active`, `done`, `lost`, `in_log` and `losable`) and `timers`. |
| `vars [NAME]` | List all script variables set in the active game, or query one variable by NAME. In the remote protocol's format `json` (docs/10 §8) either `{"variables": {…}}` or `{"name": …, "set": …, "value": …}`. |
| `tooltip ACTION` | Inspect the formatted tooltip lines for an item, worn slot, combat art, skill or worn item sets without hovering the cursor. In the remote protocol's format `json` (docs/10 §8) an object of `kind`, `lines` (each of `text` and coloured `pieces`) and `plain`. |
| `tooltip item ITEM` | Generate or read an item of type ITEM and print its tooltip lines (`--level LEVEL`; `--key KEY`: 16 by default; `--plain`; `--buying`: Format price as bought from a merchant rather than sold) |
| `tooltip worn SLOT` | Print the tooltip lines of the item worn in equipment SLOT (0..=18) |
| `tooltip art ART` | Print the tooltip lines of combat art or combo ART (`--next`: Include the spells-page next-level block when held) |
| `tooltip skill SKILL` | Print the statistics window's description and level effects of SKILL (`--level LEVEL`: Evaluate the skill at LEVEL instead of the hero's current total level) |
| `tooltip sets` | Print the worn item-sets tooltip list |
| `bonus-list` | Inspect the hero's formatted `+` bonuses list directly. In the remote protocol's format `json` (docs/10 §8) an object of `raw`, `entries` (each of `text` and `colour`) and `plain`. |
| `arts [ACTION]` | The hero's combat arts, as the original's driver lists them: each one's table, id, level and bonus, whether it is new to the spells page, its time, its factor and what is still to run, which runs down as they regenerate. Each prints its table, `spell` or `art`, `learnt` where it is new to the spells page, and its shortcut's slot; what is still to run runs down in steps of the world's tick, about 0.1 s, as the original's. In the remote protocol's format `json` (docs/10 §8) an object of `made` (the line of what `make` made, or null), `arts` and `selected` (the art selected, or null); `arts` each of `table` (spell or art), `art`, `level`, `bonus`, `learnt`, `slot` (or null), `time`, `factor` and `to_run`, its seconds, unrounded. |
| `arts learn ART [LEVELS]` | The hero learns ART, below 1000 a spell, or rises in it by LEVELS (1), as that many runes teach it, whatever its class |
| `arts ready` | Every art of the hero ready at once |
| `arts clear` | Clear all learned arts and spells on the hero |
| `arts use ART` | A use of ART, as the hero's making it starts the regeneration: every art of its kind takes its time to run |
| `arts select ART` | The art that the right button makes |
| `arts make [ART]` | The hero makes ART, the selected by default, on the hostile creature nearest it (or the target given by `--on` / `--at`), as a right click on it does: it comes on, plays the art's clip and strikes; an art not ready is refused, where a right click walks the hero to the creature (`--on self\|corpse\|hostile`: Target mode override: `self`, `corpse` or `hostile`; `--at X,Y`: Target ground cell X,Y or +DX,+DY from the hero) |
| `skills [ACTION]` | The hero's skills, as the original's driver lists them: each slot's skill, base and the items' bonus, the skill points and the skills to learn. In the remote protocol's format `json` (docs/10 §8) an object of `skills`, each slot that holds one of `slot` (from 0), `skill`, `base` and `bonus`, then `points` and `to_learn`. |
| `skills learn SKILL [BASE]` | The hero learns SKILL into the first empty slot unless it holds it, and its base rises to BASE (1), whatever its points and level, as the original's driver gives it; its values are made anew |
| `skills clear` | Clear all learned skill slots on the hero and recompute values |
| `combos [ACTION]` | The hero's four combos: the combo that runs, its step and the mark of its uses, then each one's steps, its time, its speed, what of it has regenerated, and the time its tooltip gives, its time over its speed. In the remote protocol's format `json` (docs/10 §8) an object of `run` (`running`, the combo 1 to 4 that runs, and its `step`, or nulls, and `mark`) and `combos`, each of `combo` (1 to 4), `id`, `steps` (each an art and its level), `time`, `speed`, `regenerated` and `shown`, the tooltip's time, unrounded. |
| `combos set COMBO [STEPS…]` | Make the combo COMBO (1 to 4) of STEPS, each ART:LEVEL, at most four, none emptying it, as the combat master makes it, its gold not taken: its regeneration starts from 0 |
| `combos ready` | Every combo regenerated at once |
| `combos select COMBO` | Put the combo COMBO (1 to 4) on the right button, into the selected art slot |
| `combos make [COMBO]` | Run the combo COMBO (1 to 4), the selected by default, on the hostile creature nearest the hero, as a right click on it does: where none runs and it is ready |
| `wait ACTION` | In a script: wait before the next command |
| `wait ready` | A game played, its hero animating and every sector near it in place |
| `wait arrived` | The hero where it was sent |
| `wait frames N` | N frames |
| `wait seconds S` | S seconds of the real time |
| `wait steps N` | N steps: frames on which the game's time ran, as a paused game's do not, nor under --fixed-step those that wait for what loads |
| `wait staged` | The stand's subject drawn, its clip's pose on a frame shown, what it holds attached and the models about it drawn, and its sheet written, or nothing left to show (`stage TYPE`) |
| `exec FILE` | Run a script: a command a line, # before a comment |
| `help [COMMAND]` | Print this message or the help of the given subcommand(s) |

## 3. The keys

The defaults of `controls.toml`, each action under its section, its keys named by their place on a US layout (docs/10 §9).

| Section | Action | Keys | What it does |
|---|---|---|---|
| `[world]` | `walk` | `Shift` | held, walk rather than run |
| `[world]` | `strike_at_once` | `Control` | held with the left button, stop and strike |
| `[world]` | `labels` | `Alt` | held, the items' names |
| `[world]` | `inventory` | `I` | the inventory |
| `[world]` | `quest_book` | `L` | the quest book |
| `[world]` | `world_map` | `M` | the world map |
| `[world]` | `overview_map` | `Tab` | held, the overview map |
| `[world]` | `combat_arts` | `F` | the inventory's combat arts' page |
| `[world]` | `combos` | `C` | the inventory's combos' page |
| `[world]` | `zoom_in` | `NumpadAdd` | held without Shift, the world closer |
| `[world]` | `zoom_out` | `NumpadSubtract` | held without Shift, the world farther |
| `[world]` | `zoom_back` | `NumpadMultiply` | the zoom back to 1 |
| `[world]` | `weapon_set_1` | `1` | the first weapon set |
| `[world]` | `weapon_set_2` | `2` | the second weapon set |
| `[world]` | `weapon_set_3` | `3` | the third weapon set |
| `[world]` | `weapon_set_4` | `4` | the fourth weapon set |
| `[world]` | `weapon_set_5` | `5` | the fifth weapon set |
| `[world]` | `art_slot_1` | `6` | the first art slot |
| `[world]` | `art_slot_2` | `7` | the second art slot |
| `[world]` | `art_slot_3` | `8` | the third art slot |
| `[world]` | `art_slot_4` | `9` | the fourth art slot |
| `[world]` | `art_slot_5` | `0` | the fifth art slot |
| `[world]` | `art_key_1` | `F1` | the art bound to it into the selected slot; over an art of the spells page, bind it |
| `[world]` | `art_key_2` | `F2` | as art_key_1 |
| `[world]` | `art_key_3` | `F3` | as art_key_1 |
| `[world]` | `art_key_4` | `F4` | as art_key_1 |
| `[world]` | `art_key_5` | `F5` | as art_key_1 |
| `[world]` | `art_key_6` | `F6` | as art_key_1 |
| `[world]` | `belt_potion` | `Space` | a healing potion, with Shift the yellow one, once a press |
| `[world]` | `purple_potion` | `Q` | a purple potion, again while held |
| `[world]` | `blue_potion` | `W` | a blue potion, again while held |
| `[world]` | `green_potion` | `E` | a green potion, again while held |
| `[world]` | `yellow_potion` | `R` | a yellow potion, again while held |
| `[world]` | `follower_potion` | `B` | a healing potion for the weakest follower |
| `[world]` | `collect` | `A` | collect the items about the hero, as the bar's Collect button |
| `[world]` | `pause` | `P` | pause the game under the pause's window, and again go on |
| `[world]` | `quick_save` | `F9`, `Control+Z` | save the game as the quick save, where no trader's or stash's window shows |
| `[world]` | `quick_load` | `F8`, `Control+X` | load the quick save |
| `[world]` | `saves` | `S` | the saves' window, where no trader's or stash's window shows |
| `[world]` | `options` | `O` | the options window, and again close it |
| `[world]` | `screenshot` | `Control+B` | take a screenshot in the game |
| `[interface]` | `back` | `Escape` | close a window or go back; in the game, the pause menu |
| `[interface]` | `confirm` | `Enter`, `NumpadEnter` | do the menu's choice; end a dialogue's line |
| `[interface]` | `next` | `ArrowDown`, `ArrowRight` | the menu's next item |
| `[interface]` | `previous` | `ArrowUp`, `ArrowLeft` | the menu's item before |
| `[interface]` | `page_up` | `PageUp` | a list or slider back by five |
| `[interface]` | `page_down` | `PageDown` | a list or slider on by five |
| `[interface]` | `scroll_start` | `Home` | a list or slider to its start |
| `[interface]` | `scroll_end` | `End` | a list or slider to its end |
| `[interface]` | `send_item` | `Shift` | held with a click on an item: move between backpack and stash, quick-sell, quick-drop (or turn to gold), or give a potion to a follower |
| `[interface]` | `screenshot` | `PrintScreen` | take a screenshot in the menus |
| `[world]` | `help` | `H` | the keys' help |
| `[tools]` | `overlay` | `F7` | the debug overlay |
| `[tools]` | `log` | `F12` | the log |
| `[tools]` | `window` | `F11` | borderless full screen or a window |
| `[tools]` | `console` | `Backquote` | the console (the key under Esc) |
| `[movie]` | `skip` | `Escape`, `Space` | held, stop the movie, as either mouse button does (the original's player, 0x6A0EA0) |
