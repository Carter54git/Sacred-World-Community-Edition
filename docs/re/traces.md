# Trace observations of the original

Original Sacred Gold 2.28 behaviours observed in function traces; the runs themselves are recorded in `docs/re/evidence/traces.md`.
Status: **seen** where marked; other claims follow the notes they cite.
Implemented in no module (generated from the code's citations of this note).

## What the traces showed (observed)

- `0x68A731`, four bytes after `0x68A72D`, is the target of a jump from `0x68B7B5` on the voice-line path (docs/re/sound.md, "The fight's sounds").
  **seen**: a five-byte inline hook at `0x68A72D` ended the game with access violations seconds later (**hypothesis**: the jump from `0x68B7B5` to `0x68A731` landing inside the overwritten bytes; docs/re/evidence/traces.md, "Probe at 0x68A72D overlapping jump target 0x68A731").
- **seen**: clicking a closed door (`50,40`, type 5672, trigger 4220) reaches `0x44BCD0` with event `0x21` from id 1, as a creature's walk to a door does (docs/re/fight.md, "Doors in the way"; docs/re/evidence/traces.md, "The preset door on the hero's click on a door").
  The call sets trigger 4220's bit 0 (`0x415F00`, state 0 to 1) and raises word `+0x04` from `0x81` to `0x2081` (mark bit `0x2000`) before `0x44BCD0` returns.
- **seen**: a level-1 goblin warrior (type 76) against a level-1 Seraphim struck every 1.27 to 1.60 s (1.49 s mean, 22 of 77 hits for 6 to 11 of 119 health), and six kills each called `0x559BF0` once and gave 27 experience (docs/re/evidence/traces.md, "Fight, drop, and sound traces in a Seraphim new game").
- **seen**: sound effects load from memory via `AIL_set_named_sample_file` with the name `.MP3` after `0x4261D0` picks a sound id (docs/re/evidence/traces.md, "Fight, drop, and sound traces in a Seraphim new game").
  Music and ambient loops open as Miles streams via `AIL_open_stream` in `0x694510` and `0x694FE0` (docs/re/sound.md, "A music played once" and "The peace stream's alternation"; docs/re/evidence/sound.md, "Hero death music on the once-stream").
