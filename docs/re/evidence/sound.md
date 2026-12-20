# The evidence of docs/re/sound.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## A click on a 361, alone and under a goblin

**Seen** 2026-12-13 for #5107 under the driver (docs/03 §3.8), in a Gladiator's new game of the Ancaria campaign on bronze, the hero by a pond at 3209,2510.

- Traced: `0x617500`, after the mouse handler's pick, with the object it picked (`eax`); `0x617536`, the post of (9, `0x5C`); and `0x67E645`, the event's case in the sound manager.
- The driver made a creature of the type 361 of the level 5, peaceful and with no dialogue (the id 1060) at 3212,2513; `point` gave it the screen point 539,539, and a press of the left button there picked 1060, and the post and the case were reached in the same frame.
- The hero teleported to 3182,2527 and the world paused by the driver, a 361 (1239) and a hostile goblin warrior 76 of the level 1 (1241) stood on the one cell 3184,2529, `point` giving both 512,477.
  Presses of the left button at 512,440 and at 512,400 each picked 1241, the goblin, and reached the post and the case.
- A press at 600,560, on the pond's water, picked nothing (0) and reached neither the post nor the case.

The claims it bears: docs/re/sound.md, "The hero's comments".
