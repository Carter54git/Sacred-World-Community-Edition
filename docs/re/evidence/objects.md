# The evidence of docs/re/objects.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## Objects and creatures at the Seraphim's start

**Seen** 2026-10-21 for #448 and #451 in the running original under its driver (docs/03 §3.8), at the Seraphim's start of a new game on bronze:

- 1,554 objects in the object manager, 661 of them creatures; within 15 cells of the hero, one creature, the novice of quest 1 (type 679, `(3238, 2518)`, 48 health, level 1).
- The local player's object (`0x603E30`): id 1, type 1 (Seraphim), flags `+0x14` `0x44008000`, vtable `0x891184` (`cCreature`, not `cCreatureHero`'s `0x891250`), position `(173688, 134781)` on cell `(3236, 2511)` of the chapel's floor 1.
- The new Seraphim's gait `+0x1F8` stood at 0 until she first moved, then 2; her health `+0x4D8` and most health `+0x4D4` stood at 119 and 119, as her character's panel shows them, and 112 of 119 after a goblin's hits.
- Goblins fighting the hero held her id 1 in `+0x104` (otherwise a number of no object).

The claims it bears: docs/re/objects.md, "The objects' table".

## Teleporting the hero with sdk_ENGINE_TP

**Seen** 2026-10-21 for #451 in the running original under its driver (docs/03 §3.8), at the Seraphim's start of a new game on bronze:

- Calling `sdk_ENGINE_TP` (`0x54D9D0`) with `(3296, 2528)` was refused and `(3295, 2529)` was taken; the hero stood there at once, the sectors about it came in, and the creatures counted rose from 661 to 709.
- Calling it with floor 0 at `(3226, 2500)` within the chapel's walls placed the hero on the ground's grid outside the chapel's floor, where an outlaw reached her.

The claims it bears: docs/re/objects.md, "Placing the hero".

## Adding experience to a new Seraphim

**Seen** 2026-10-22 for #558 in the running original under its driver (docs/03 §3.8), on a new Seraphim on bronze:

- Adding 49,500 experience points through `0x549520` (`addExperience`, `0x57E160`) took a new Seraphim to level 10 and raised her health from 119 to 317; 50,500 more took her to level 12.

The claims it bears: docs/re/objects.md, "The hero's level, experience and health".

## Level setter globals read on bronze

**Seen** 2026-10-22 for #559 in the running original under its driver (docs/03 §3.8), on bronze:

- In memory on bronze: the lowest's additions (`0xAD4C18`) stood at 0, 35, 70, 128, 0 and 0, the highest's (`0xAD4E1C`) at 50, 120, 190, 250, 250 and 0, `0xAB4680` at 0, and the boss's and champion's (`0xAD4D48`, `0xAD4D4C`) at 2 and 2.

The claims it bears: docs/re/objects.md, "Making creatures, kills and drops".

## Goblin warrior level capped in 51,39 and kept with b 1

**Seen** 2026-10-22 for #559 in the running original under its driver (docs/03 §3.8), on bronze in sector 51,39:

- A goblin warrior made in 51,39 at level 20 through `0x549500` (`a` 1, `b` 0) took level 4, and with `b` 1 took level 20.

The claims it bears: docs/re/objects.md, "Making creatures, kills and drops".

## Unarmed strike killing goblins in 51,39

**Seen** 2026-10-22 for #559 in the running original under its driver (docs/03 §3.8), on bronze in sector 51,39:

- Sending the hero's unarmed strike event 5 (`0x4EA3F0`) to goblins of 51,39 whose health stood at 1 killed them as the hero's kills: each called the drop (`0x559BF0`) once with killer 1, and the hero took 27 and 45 experience.

The claims it bears: docs/re/objects.md, "Making creatures, kills and drops".

## Return value of 0x559BF0 over 30 drops

**Seen** 2026-10-23 for #594 in the running original under its driver (docs/03 §3.8):

- 30 calls of `0x559BF0` returned one potion (0 for gold and most items) while `sdk_CREATE` (`0x5FBA40`) made 3 gold piles and 4 items more.

The claims it bears: docs/re/objects.md, "Making creatures, kills and drops".

## Goblins hitting a level-12 Seraphim with lord set

**Seen** 2026-10-22 for #558 in the running original under its driver (docs/03 §3.8), with `0x182EE3C` bit 1 (`lord`) set on bronze in sector 51,39:

- With bit 1 set, the goblins of 51,39 took 5 to 10 of a level-12 Seraphim's health a hit as before, so `lord` is no god mode for hit damage.

The claims it bears: docs/re/objects.md, "The console's cheats".

## Clock fields and writes on the render thread

**Seen** 2026-10-21 for #451 in the running original under its driver (docs/03 §3.8), a minute and a half into a Seraphim's new game on bronze:

- The clock object at `0xAA4540` held vtable `0x8908E8`, `+0x0C` 24.0, rates `+0x10` and `+0x14` 1.0, date `+0x18` 1370, `+0x1C` 2 and `+0x1E` 14, and time `08:31:06` at `+0x20`, `+0x22`, `+0x24`.
- Writing the time and rates on the render thread took effect at once: `20:20` gave the dusk, and rates 0 stopped the clock.

The claims it bears: docs/re/objects.md, "The clock".

## Setting zoom to 2 on the render thread

**Seen** 2026-10-21 for #451 in the running original under its driver (docs/03 §3.8):

- Setting zoom 2 through `cWorldView_setZoom` (`0x628130`) on the render thread held at 2.

The claims it bears: docs/re/objects.md, "The view and the zoom".

## Screen-to-world click test

**Seen** 2026-10-21 for #451 in the running original under its driver (docs/03 §3.8), at the Seraphim's start of a new game on bronze:

- A cell 2 and 4 cells off the hero stood at `(418, 530)` of the window; a click there walked the hero onto it.

The claims it bears: docs/re/objects.md, "The view and the zoom".
