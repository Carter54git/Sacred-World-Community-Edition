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

## The Dwarf's musket and pistol beside a shield

**Seen** 2026-12-20 for #5801 under the driver (docs/03 §3.8), in a Dwarf's new game of the Ancaria campaign on bronze, the hero of the level 1 at 3470,2779 under the god mode.

- The driver's `wear 1853` and `wear 1204` put the musket 1853 into his slot 13 and the round shield 1204 into his slot 12; later `wear 1855` put the pistol 1855 into the slot 13 in the musket's place, the shield kept.
- Five immortal hostile goblins of the type 76 and the level 1 were made by the driver's `spawn` a few cells from him and held still by its `hold`; the camera's zoom was 0.5.
- Traced: `0x593320` for the hero (`--ids 1`), its second argument the slot asked.
- His arts 1078 and 1079 were learnt by the driver's `arts learn` and made on a goblin by its `arts make`; his plain shots and his runs came by clicks on a goblin and on the ground.
- Frames were taken every 0.07 to 0.15 s through each motion.
- With the musket the trace gave the slots 52 (the run), 26 (the stance), 248 (`Rundum`) and 148 (`Hardhit`); with the pistol 236 (the stance), 241 (the shot) and 247 (`Hardhit`).
- With the musket at rest he held it in his right hand, its barrel down, the shield on his left forearm and his left hand free.
- In the stance and through the shot the musket lay at his shoulder and his left arm reached forward to hold the barrel, the shield on that forearm over the barrel's middle: the barrel passed behind the shield, the muzzle out past its one edge and the stock past the other to his shoulder.
- The shot flashed at the muzzle beyond the shield and struck the goblin for 10, while the driver's `stats` gave his weapon's damage as 0.
- In the `Hardhit` (148) he fired the musket upward held in both hands, the shield behind the barrel at his left hand.
- In the `Rundum` (248) he swung the musket in his right hand alone, his left arm and its shield held out to his side.
- With the pistol, in the stance, the shot and the `Hardhit`, both his hands met at its grip and the pistol pointed past the shield's edge, the shield beside the gun and not over it.

The claims it bears: docs/re/motions.md, "The Dwarf's guns in his hands"; docs/re/inventory.md §5.

## A rabbit's run wrapped by Granny's clock

**Seen** 2026-12-20 for #5810 under the driver (docs/03 §3.8), in a Seraphim's new game of the Ancaria campaign on bronze, the hero of the level 1 under the god mode.

- The driver's `spawn` made a hostile, immortal goblin of the type 76 and the level 1 two cells from the hero at 3236,2511, held still by its `hold` for 150 s.
- Traced: `granny.dll`'s control step at `0x100017B8`, after its wrap, reading the control, its clip time, its clip's length, its start, its speed, its loops and Granny's clock.
- The first probe ran there, 5,891 steps of 21 controls, of the lengths 1.18 s (13 of them), 1.02 (3), 1.78 (2), 3.58, 3.18 and 0.98.
- The hero went by the driver's `cell 3224,2496` and `go 3222,2494` to a rabbit of the type 516 (the id 1246), and the second probe ran there, 6,830 steps of 26 controls, with the lengths 0.38, 1.58, 0.78, 0.74, 0.9 and 1.86 besides.
- At every step of both the clip time was `fmod((clock − start)·speed, length)` to the last digit; 88 and 105 wraps were seen.
- The lengths were those of clips of the creatures about: the idles of the novices and the thieves (1.18), of the goblin (3.18), of a chicken (3.58) and of the rabbit (1.58), walks (1.02, 0.98), runs (0.74, 0.78; the Seraphim's 0.9) and strikes and hits (1.78).
- The control of 0.38 s, the length of no clip of the types about but the rabbits' `RABT_RUN_BH`, ran at the speed 1.625 with 10,000 loops, 175 steps in the frames 7,208 to 7,382 (the clock 130.479 to 133.445 s).
- It wrapped 12 times, every 0.234 s of the clock, each time between two frames in a row: the clip time before a wrap lay at 0.367 to 0.376 s, the one after it at 0.014 to 0.075 s.
- The original was ended by the driver's `exec quit`.

The claims it bears: docs/re/motions.md, "A looping clip's wrap".
