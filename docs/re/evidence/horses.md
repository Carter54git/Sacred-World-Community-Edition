# The evidence of docs/re/horses.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## A second horse taken bareheaded and helmeted

**Seen** 2026-12-13 for #5091 under the driver (docs/03 §3.8), in a Gladiator's new game of the Ancaria campaign on bronze, the hero at its start's cell 3790,349 with nothing in his slot 0.

- Traced: `0x55C6CC` in the horse link's setter, reading the new owner (`esi`), the horse he let go (`edi`) and the owner's slot 0 (`eax`); and `0x55C6D6`, the old horse's throw of its slot 0.
- The driver made two horses 551 of the level 1, peaceful: the ids 1257 at 3793,349 and 1258 at 3796,349.
- A click on 1257 (the driver's `point`) mounted it, no probe reached; the horse button at 1002,102 set the hero down.
- A click on 1258 mounted it: `0x55C6CC` read the hero, the old horse 1257 at 3792,350 and the slot 0 empty, and `0x55C6D6` was not reached.
- The horse button set him down; the driver put a helmet 1270 into his slot 0 (the id 1259, `wear --slot 0`) and made a bridle 3197 on the ground beside him (the id 1260), which a click picked up and a right click on it in the backpack used.
- A click on 1257 mounted it: `0x55C6CC` read the hero, the old horse 1258 at 3796,349 and the slot 0 holding 1259, and `0x55C6D6` was reached in the same frame.
- The frame after showed 1258 standing bare and the bridle lying on the ground beside it.

The claims it bears: docs/re/horses.md, "The types and the links".

## A horse left 2,250 cells away, saved, loaded and called

**Seen** 2026-12-13 for #5089 under the driver (docs/03 §3.8), in the game of "A second horse taken bareheaded and helmeted", after it.

- The hero got off his horse 1257 at 3792,350 by the horse button and was teleported by the driver to 3191,2519, some 2,250 cells off, beside a pond.
- Traced from then on: `0x537A62`, the unregistering of a creature beyond 6,900 from the hero.
- The driver's save through the menu; then the horse button: within 4 s the horse stood at 3208,2510, 19 cells from where the hero had stood, and the hero had run to it and mounted it at 3207,2509.
- The main menu, then the save's load: the hero stood on the ground at 3191,2519; the horse button again brought the horse, which stood at 3207,2510 walking to the hero 6 s later, the hero at 3209,2510.
- The probe was not reached from the teleport through the save, the load and both calls.
- Later in the same game, the horse last seen walking to the hero at 3207,2510 and the hero teleported to 4235,2074, some 1,130 cells away, the probe traced again: a second save through the menu, the main menu and its load; teleported back to 3205,2512, the hero found the horse at 3196,2514, and the probe had not been reached.

The claims it bears: docs/re/horses.md, "The horse's button, the call and the horse left alone".
