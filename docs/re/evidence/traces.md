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
