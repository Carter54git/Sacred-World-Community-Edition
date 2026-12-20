# The evidence of docs/re/motions.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## Quest 2502's merchant morphed: no weapon made

**Seen** 2026-12-13 for #5119 under the driver (docs/03 §3.8), in a Gladiator's new game of the Ancaria campaign on bronze, the hero of the level 1.

- The hero teleported to 2190,3966; quest 2502's merchant (`res:17298`) stood at 2194,3968 as the id 1249, of the type 692 and the level 21, peaceful, beside three creatures of the type 576 of the level 21.
- Traced: the item maker (`0x5D5080`, the driver's preset `item`).
- The quest's change function, which holds the `Morph` into 270 and the `EquipNPC` of 1877, run by the driver's `script`, to its end.
- The merchant became the type 270 of the level 21, hostile, a boss, its health 1,393 of 1,393, the hero its target.
- The item maker was not called from the change to the trace's end, two and a half minutes later; the game's log told the 270's first blows dealt without a weapon.

The claims it bears: docs/re/motions.md, "Where the model lacks the slot".
