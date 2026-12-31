# The evidence of docs/re/traces.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## The preset door on the hero's click on a door

**Seen** 2026-12-07 for #4430 under the driver (docs/03 §3.8): the save `all-arts-seraphim`, the Seraphim of level 1, under the god mode at 12:00, put at 3257,2582 before the merchant's house of the sector 50,40, its door at 3256,2578 closed (its trigger 4220, state 0).
The group `doors` was traced (`door-search`, `door`, `trigger-set`, `trigger-reset`), then a left click given 30 pixels above the door cell's pixel.
The hero walked to 3255,2579 and the door opened (its state 1, walkable).
Two records came, at one frame and on one thread, in this order: `trigger-set` of the trigger 4220 of the object 1170, the bits 1, its state 0 to 1; then `door` of the object 1170 (type 5672, at 3257,2578), the event `0x21` from the id 1, the trigger 4220, its word `+0x04` from `0x81` to `0x2081` and its state from 0 to 1.
No record of `door-search` came, and the agent logged no error.
A second click above the open door, the hero at 3255,2579, walked her in onto the house's floor 1 at 3255,2577 with no record of `door`, the door staying open; its records were of the building 759398's trigger 2035, all its bits reset (its state 1 to 0) and then its bit 2 set (0 to 2).

The claims it bears: docs/re/traces.md, "What the traces showed (observed)".

## Probe at 0x68A72D overlapping jump target 0x68A731

**Seen** 2026-11-22 (#3087): the game ended with access violations some seconds after a probe was set at `0x68A72D`, whose next instruction `0x68A731` is the target of a jump from `0x68B7B5`, on the way of every line of a voice (**hypothesis** as to the cause: that jump landing in the hook's bytes; three other probes were set with it).

The claims it bears: docs/re/traces.md, "What the traces showed (observed)".

## Fight, drop, and sound traces in a Seraphim new game

**Seen** 2026-10-21 for #452, original `Sacred.exe` (GOG 2.28) under the driver (docs/03 §3.8): a new game of the Seraphim, tracing fight, drops, and sounds.

- A goblin warrior of 51,39 (type 76, level 1) at the Seraphim of level 1: 77 strikes, 1.27 to 1.60 s apart (1.49 s on average); 22 of them landed (29 %), for 6 to 11 of her 119 health; its attack against her defence 12.02 against 26.4, a share of 0.313 at the hit's roll; her four resistances against its damage 2.24, 1.77, 1.52 and 1.75.
- The Seraphim at the goblin: attack 28.5 against its defence 13.39, a share of 0.680; a hit took 26 of its 52 health.
- Six kills of that goblin: each called the drop once (type 0, bonus 0, value 0, the killer 1, read again by #561) and gave 27 experience; two dropped an item (the types 2022 and 3639), four nothing.
- The sounds play as samples loaded from memory (`AIL_set_named_sample_file` with the name `.MP3`), each after a pick of its sound id (the profile 104's group 1, the ids 1201 and 1202, while the hero stood); the music and the ambient loops are named by the game's own log (`cMSS::playMusic (…)`) rather than by `AIL_open_stream`, which opened nothing in those minutes.
- `sound-event` (`0x67A7A0`): about 1,500 calls a second, mostly of the types 6 and 4.

The claims it bears: docs/re/traces.md, "What the traces showed (observed)"; docs/re/sound.md, "The play functions and their callers".
