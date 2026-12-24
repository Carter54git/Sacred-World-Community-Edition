---
name: game
description: Run opensacred-game and drive it yourself - start it hidden with --remote and play it through tools/game/remote.py (its commands, its state, keys, text, clicks, screenshots, the log), or run a one-shot script with --exec. Use to see a change working in the game, to reproduce a bug, to take a screenshot of a scene, or to measure the frame rate.
---

# Running and driving the game

The game is `opensacred-game` (docs/10). It reads the converted assets of `assets/`; in a worktree, point it at the main checkout's with `--assets ../../../assets` (or link `assets` there with a junction).

## Choose the way

- **One shot, nothing to wait on** (a screenshot, a benchmark, a scripted tour): a script on the command line, no server.

  ```bash
  cargo run --release -p opensacred-game -- --assets <assets> --hidden --mute \
    --settings <scratch>/settings.toml --log-file <scratch>/game.log \
    --exec "new-game --class mage; wait ready; go +6,+2; wait arrived; screenshot <scratch>/shot.png; quit"
  ```

  `--script FILE` takes the same commands from a file, a line each, `#` for comments. The process ends with `quit`; read the log file for each command's output (`> line`, then its lines, `ERROR` for a failure). A path inside a command (`screenshot`, `record`, `exec`) reaches the game as written, so give it in Windows' form (`C:/…` or `C:\…`): Git Bash's `/c/…` there lands in `C:\c\…`.
- **Interactive** (look, decide, act again): start the game with `--remote` in the background, then call `tools/game/remote.py` as often as needed.

  ```bash
  cargo run --release -p opensacred-game -- --assets <assets> --remote --hidden --mute \
    --settings <scratch>/settings.toml --log-file <scratch>/game.log      # run_in_background
  uv run python -I tools/game/remote.py wait-state menu        # up, on its main menu
  uv run python -I tools/game/remote.py exec "new-game --class dwarf"
  uv run python -I tools/game/remote.py wait-ready             # loaded, the hero animating, the sectors in place, the models about it drawn
  ```

Always pass `--hidden`, for a one-shot script too, `--mute`, and a `--settings` and `--log-file` in the scratchpad: the default is borderless full screen over the maintainer's desktop, every sound heard, with the maintainer's settings (F11's mode), keys (`controls.toml`, beside the settings), console history and log. `--hidden` keeps the window off the screen, the taskbar and Alt-Tab, while the game draws on and its screenshots are whole, also while the computer is locked (#556); it cannot be shown again, as the game hangs when it is. With `--remote` the window opens without taking the focus.

## What the client does

| Call | What it does |
|---|---|
| `exec "LINE"` | a command of the game; `exec help` lists them, `exec "help go"` explains one; `wait` is for scripts: from the client, use `wait-ready` or `wait-state` |
| `state` (`--json`) | the overlay's values: the state (menu, loading, game, paused), frames, the hero's cell, sector, gait, target, the clock, the difficulty, the zoom, the sectors, the NPCs, objects and entities, the nearest creature's health and level, the hero's level, health and experience, the drops nearest the hero, the compass's targets (each quest, its cell, the creature's name), the version, GPU and window, the run's seed and the game's, whether the scene is ready (`--json` has them all; `exec state` prints the game's own lines) |
| `wait-state menu\|loading\|game\|paused`, `wait-ready` | poll until then, through the game's start too (`--timeout`, 120 s) |
| `key NAME` (`--hold N`) | press and release a key by its place, held N frames (Alt over a screenshot of the items' labels): `Escape`, `Enter`, `F1`…`F6` (the arts' keys), `F7`, `H`, `F11`, `F12`, `Q`, `Backquote` (the console), `ArrowUp`, …, or keys held together: `Control+V` (the console pastes the system's clipboard; it is the maintainer's: keep what it held and put it back) |
| `type "TEXT"` | type text, as into the console |
| `click X Y` (`--button`, `--hold`) | click a pixel of the window: a menu's item, or the ground for the hero to walk there |
| `exec ui`, `exec "ui press WINDOW CONTROL"` (`--button right`), `exec "ui dump"` | the windows and controls shown, by the names the original's driver's `ui` gives the original's (`UI_MAINMENU`, `UI_CHARACTER`, `UI_WND_TASKBAR`, `UI_WND_INVENTORY`, …), in the original's 1024 × 768 pixels; a click in the middle of a control of that name or second name within that window, as a player clicks it (`ui press UI_MAINMENU UI_LABEL_NEWGAME`, `ui press UI_CHARACTER pedestal0`); every node shown, a JSON line each, in physical pixels (docs/10 §8). Prefer it to `click` on the interface |
| `move X Y`, `wheel N` | the cursor, the wheel (the zoom) |
| `screenshot FILE` | the next frame, waiting until the PNG is written, or a raw PPM where FILE ends in `.ppm`; look at a PNG with Read; a frame of any size, larger than the monitor too, from a game started `--hidden --width W --height H`; `tools/game/sizes.py` checks scenes' frames across sizes (docs/10 §8) |
| `logs --after N` | the log's records from number N on |
| `wait-log PATTERN` (`--after N`, `--timeout S`) | wait for a record whose `target: message` matches the regular expression, and print it |
| `events` (`--after N`, `--kinds fight,quest,clip,streaming`) | the game's events from number N on (docs/10 §8): the strikes with their attacker, damage by kind and health after, the deaths, the experience, the quests' steps, the sectors spawned and dropped, and with `exec "events on clip"` the clips begun and ended; no `RUST_LOG` needed |
| `wait-event KIND NAME [FIELD=VALUE…]` (`--after N`, `--timeout S`) | wait for the next event of that kind and name whose fields are those given (`wait-event fight death type=76`), and print it |
| `call METHOD [JSON]` | any method of the protocol, Bevy's too, with JSON parameters |
| `tools/game/compare.py X,Y …` | with the original running beside it under its driver (the skill `original`), both heroes onto each cell and their creatures compared: the pairs of a type whose level, most health, hostility or rank differ, and the creatures of one game alone (docs/03 §3.7, #574); `compare.py stats --types T,… --levels L,…` makes each type at each level in both and compares their fight values (#587); `tools/game/conformance.py` runs the suites `experience`, `hero`, `stats`, `drops`, `places`, `regeneration`, `strikes`, `arts` and `movement` with PASS or FAIL each (#600) |
| `shell` | the maintainer's, by hand in a terminal (#550): a line a command of the game, `:CALL` one of these (`:state`, `:screenshot FILE`, `:logs` from the last shown, `:follow on`, `:help`), `:quit`; lines piped in run as a script, each echoed as `> line` |

`--port N` before the call talks to a game on another port. Without it the client calls this session's game: under a Claude Code session, `--remote` without a port listens on a port of the session's own, which the game records under the session and its working directory and the client finds there (#1397); outside a session, and for a game given its port, 15702.

Every command, its arguments and what it does: `docs/12-game-reference.md` §2, generated from the commands' help (`exec "help COMMAND"` prints one). Prefer a command to a click where one exists: `go` names a cell, a click a pixel. A recording of `record DIR|FILE.mkv N` comes apart with FFmpeg: `ffmpeg -i rec.mkv -fps_mode passthrough frame-%04d.png` takes its frames out, `ffmpeg -i rec.mkv -map 0:s -f srt -` prints their times, `ffmpeg -i rec.mkv -map 0:a -f f32le sound.raw` the sound's samples; a recording of a problem goes to its issue or pull request as an MP4 under 10 MB, cut and cropped to it, its width and height even: `ffmpeg -ss S -t T -i rec.mkv -map 0:v -map 0:a? -vf crop=W:H:X:Y -c:v libx264 -crf 23 -pix_fmt yuv420p -c:a aac problem.mp4`.

## Keys of the game

The keys and their defaults: `docs/12-game-reference.md` §3; the mouse: docs/10 §9. Shift held walks rather than runs (`--hold` it, or `gait walk`); H shows the keys' help in a game, and a frame of it lists them all.

## Rules

- Screenshots, recordings and logs show the converted assets: keep them in the scratchpad, look at them, never commit them, and describe what they show in words. The way out is a frame of a problem, cropped to it, or a recording of it, as short as it needs, attached to its issue or pull request with `gh … --attach` (before and after for a pull request; CLAUDE.md, "Issues and pull requests"; docs/08 §3); never a log, nor a whole screen of the assets for its own sake.
- End the game you started (`exec quit`), or it keeps its port and its record. Two games of one session started in one directory share the record, the later's: start the second from another directory, or give it a port (`--remote 15704`, `--port 15704`); 15703 is the original's driver's. A game ended by force leaves its record, and the client then reports that no game listens on the port it names.
- A click posted to the window from outside (`PostMessage`, `SendKeys`) does not walk the hero: the system reports the cursor leaving a window it is not over. Use the client.
