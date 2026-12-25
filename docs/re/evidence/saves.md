# The evidence of docs/re/saves.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## The quest bits: new games after another, and an import

**Seen** 2026-12-08 for #4592 under the driver of #448, in one run of the program.
The games, each left by the menu over the game to the main menu:
1. the Seraphim's new game on bronze, the scripts' function `malorka_belohnung`, which sets the quest bit 6, run by the driver's `script`;
2. the Gladiator's new game on bronze, the same function run again;
3. the Dwarf's new game on bronze;
4. the Ancaria campaign's import of the shipped Dwarf, `save/hero06.pax`, by the choice's Import, on bronze.

Traced: the statistics' tick (`0x424A60`, the statistics `0xAA5598`) with their first two dwords of the quest bits (`+0x5724`, `+0x5738`), the time played (`+0x56F8`, `+0x56FC`, `+0x5700`) and the survival counter (`+0x570C`); their clear (`0x423E60`); the hero file's loader (`0x61D0F0`); the local client's test (`0x606AF8`) and the copy of the section `0xCE` past it (`0x606B11`).

- The Seraphim's game: the bits 0 at its start, `0x40` once the function ran, the time played 2 minutes and 17.8 s at its last tick traced.
- The game's log told the statistics' manager destroyed as each game was left, and made again as each next game started, before its engine.
- The Gladiator's game: its first tick read the bits 0 and the time played 0, 0 and 0; the function set `0x40` again.
- The Dwarf's game: the clear ran as it started, before its engine; its first tick read the bits 0 and the time played 0.
- The import: the clear ran as it started; the engine's constructor called the loader with `Save\Hero06.pax` and the player 1 (its return `0x60BE91`); the test compared 1 with 1 and the copy ran.
  Its first tick read the bits 0, the time played 0 hours, 46 minutes and 37 ms, and the survival counter 2,000 ms.

The claims it bears: docs/re/saves.md, "The hero's quest bits"; docs/re/underworld.md, "What the hero's file carries".

## The pond's fish through a save and a load

**Seen** 2026-12-13 for #5104 under the driver (docs/03 §3.8), in a Gladiator's new game of the Ancaria campaign on bronze.

- The hero teleported to the cell 3191,2519, beside a pond; the driver's `creatures` listed the fish about him: the 164 of the id 1360 at 3216,2538, the 164 of 1361 at 3227,2548 and the 165 of 1362 at 3221,2552.
- The driver's save through the menu, then the main menu, then the save's load from it.
- After the load `creatures` listed the same three: the ids 1360, 1361 and 1362, of the same types, on the same cells.

The claims it bears: docs/re/saves.md, "The waters' fish".

## An item on the cursor through a save and load

**Seen** 2026-11-18 for #2822 in the running original under its driver: a save made with an item on the cursor, then loaded in a new run of the game too.
- The load put the item back on the cursor, the backpack without it.

The claims it bears: docs/re/saves.md, "The file".

## What a load puts back

**Seen** 2026-11-25 for #3739 in the running original under the driver of #448: a Seraphim's new game at the start, a probe of the view's follow at `0x6103D2` (where `EDI` holds the controlled object and `ESI` the engine), three runs of the game, their frames kept in the scratchpad.

- A quick save (F9) of the hero running across the start's meadow at the zoom 2, then a walk elsewhere and the zoom 1, then F8: the hero back where the save took her, with the place, the direction (0.990, 0.139), the action 1 (moving) toward 174166,136763 and the gait 2 (a run) that the probe had read right after the save, running on to that target; the zoom 2 again, the clock the save's.
- A quick save of the hero running at the zoom 2, loaded by F8 in a new run of the game after a load of another save at the zoom 0.5: the zoom 2, and the run going on along the same way to the same target as before the save.
- A save through the menu over a game at the zoom 0.5, the hero facing (−0.937, 0.352), loaded from the main menu of a new run: the zoom 0.5 and the save's direction.
  The walk that the driver had ordered just before stood at its action's sub-state 100 at the save, which a walk ordered to the point 0 sets (docs/re/ai.md, "Dormant and awake"), and the hero stood after the save and after the load (**hypothesis**: the menu's opening, or the driver's clicks on it, stop the hero; a quick save keeps a walk under way).
- The inventory shown at a quick save and hidden before F8: the load showed it again; the quest book shown at a quick save and the inventory shown before F8: the load hid the inventory and showed the quest book.
- A quick save and a save through the menu of the hero riding a horse 551 that the driver made: F8 after a ride elsewhere, and the menu's save loaded from the main menu of a new run, each put her back riding at the save's place, the controlled object the horse (981), its slot 18 her id 1 (docs/re/horses.md, "Saves, loads and teleports").
- The right button's art, 1071 of the kind 1, the same through every load.

The claims it bears: docs/re/saves.md, "What a load puts back".

## Doings through a quick load

**Seen** 2026-11-25 for #3754 in the running original under the driver of #448: a Seraphim's new game at the start, the god mode, goblin warriors 76 made by the driver beside her, traces of `0x5930B0` and of the strikes, the probe of the arrows' start `0x5BD41B`, frames in the scratchpad.

- At a quick load the hero's replay was asked for her strike's slot 84 with the loops 1 and the rate 1.925, her strike's speed of 1.25 · 1.54 (docs/re/fight.md, "The archers"), so played at 2.41; a goblin's corpse's for its dying slot 228 with the loops 1 and the rate 1.25.
- A goblin lying dead on the bridge at the start was up and falling 0.5 s after a quick load and lay as before 1.1 s after it.
- A quick save 0.35 s after a click on a goblin, the hero's strike not landed yet; at F8 the strike landed 0.37 s after the load's end, once, with no click, and her stance's clip followed.
- A quick save 29 ms after the hero's arrow left her bow (the probe of `0x5BD41B`), aimed at the ground by a Ctrl click; at F8 no arrow was made anew (no reach of `0x5BD41B`) and 0.57 s after the load's end an arrow of the hero's struck the creature beside her, the save's arrow come back.
- A level-up and an F9 at once, the sparks gone 4 s later; at F8 the load logged the system (`cParticleSystemManager::load() psRef[21] psType[856] anz[500]`) and the frame after the load's end showed the gold sparks over the hero.

The claims it bears: docs/re/saves.md, "What a load gives back of the doings" and "A passing sight".

## Unpause frame before a save through the saves' window

**Seen** 2026-11-26 for #3780 in the running original under the driver of #448: the probe `0x5BD41B` reached 30 ms before `---SAVING` while the saves' window stood; in a follow-up run, the time let run at the frame 17814 and stood at 17815, `---SAVING` 17 ms later, with no arrow launched in that frame.

The claims it bears: docs/re/saves.md, "What a load gives back of the doings".

## Fight effects through a menu save and load

**Seen** 2026-11-26 for #3780, three times: a Seraphim under the god mode at the cell 3100,2448 among the fill's archers (types 307, 279 and 260 of the level 25), three orc shamans 67 and a lich 34 made by the driver, saved through the menu and loaded.
- The save wrote the arrows (the object manager's family 27) and the effect objects (its family 12), by its own log, and the load named some of these again (types 856 and 772).
- At the load's end every creature stood at its cell with its health, its AI's and its action's states and its target, and the seven arrows in flight stood in their cells with their ids.
- None of the effect objects about the hero stood: the lich's ground poison 792 and its ball 867, a burning bone 788, the glows 796 and 808, the hits' bleed 772 and parade 773 and a poison's sight 856 were gone, so that the poison's flare and the ball left the screen, while the meteors' craters 823 and the blood's puddles 903 stood.
- In the next 2 s the fight went on with no order, its new casts and hits making new effects.

The claims it bears: docs/re/saves.md, "The effects of a fight".

## Stamp checks on loaded effects and a lit torch

**Seen** 2026-11-26 for #3824 in the running original under the driver of #448: the Seraphim's new game, the god mode, three orc shamans 67 and a lich 34 made beside her at 3100,2448 among the fill's archers; a probe on each check's failing branch.

- No check failed in the fight's 20 s before the saves; after a quick save and F8 the bleed 772 that followed the hero (its stamp 0 against the hero's 2) and the lich's ground poison 792 (0 against the lich's `0x34`) ended at the first frame after the load's end; after a save through the menu and its load through the saves' window three bleeds 772 on the hero and two ground poisons 792 of the lich ended so; the quick save's craters and puddles stood after its load, and the ground poison's flare that stood on the hero at the second save was gone after its load.
- No generic system 856 failed a check of a stamp after a quick load or a load through the saves' window, though each save held one made in the fight, the second at the hero's place.
- At 23:00 the hero held a lit small torch (5632) in her hand, its flame 787 burning; after F9 and F8 the flame ended at the load's first frame (its stamp 0 against the torch's `0xCB`), and the torch stayed unlit, ten minutes of the game's clock later still.

The claims it bears: docs/re/saves.md, "A passing sight" and "Why the load drops them".

## Four scenes through a save and load

**Seen** 2026-11-26 for #3780, each saved and loaded, with frames at the load's end, 0.5 s after it and 2 s after it.
- In a town (the sector 53,40 by day), everyone stood at their cells in their states and the walkers walked on; at night a girl of the type 704 came back carrying her torch with no flame for 0.5 s at least, its flame 787 ended by the load as a fight's effects are (docs/re/saves.md, "The effects of a fight").
- In a follower's fight (a type 322 hired by the driver, three goblin warriors 76 of the level 8), all stood in their states and the follower's strike under way landed at once.
- On a horse, a save through the menu held a standing rider, the menu stopping the horse, and its load gave her back seated on it; a quick save during the ride gave the horse back moving, and the ride went on to its target.
- In a place loaded for the first time, the first frame after the load drew no model, the hero's and the horse's among them, and 0.5 s later all stood (**hypothesis**: the models are made over the first frames).

The claims it bears: docs/re/saves.md, "What a load gives back of the doings".

## The hero's walk through Escape and the saves' window

**Seen** 2026-11-26 for #3780 in the running original under the driver of #448: a walk under way stood through the menu over a game opened by Escape and went on to its target once Escape closed it, the time standing meanwhile; the driver's save through the menu and the saves' window during a walk left the hero standing short of the target, as "What a load puts back" above found, so the stop comes of the saves' window's clicks, not of the menu (**hypothesis**: a click of the window reaching the world, its event 4 of the point 0, docs/re/ai.md, "Dormant and awake").

The claims it bears: docs/re/saves.md, "What a load puts back" and "What a load gives back of the doings".

## A creature killed far away through a save and load

**Seen** 2026-11-25 for #3750 (the driver of #448, the Seraphim's new game at the start, the god mode): in the sector 50,38 the driver's `kill` killed a creature 313 of the start script (703, no mark of an `Enter`), another of the start script (701, a 308) died by her arrows, and a fill's 592 (1408) died of the driver's effect 55; the hero was teleported to 53,38, so that 50,38 left the 3 × 3, and two saves were made through the menu, 50 s and 389 s after its exit; each was loaded from the main menu of a new run of the game and the hero teleported back:
- after either load 703 and 701 were gone and 1408 lay dead where it had fallen (its health 0, the AI's state 9, the action 6);
- after the first, the sector's living fills came back on the cells where they had stood at its exit, as new objects (1405 as 1479 on 3224,2465, 1402 as 1477 on 3233,2456, 1407 as 1481 on 3259,2449, and the rest so);
- after the second, the sector was filled anew: ten creatures on other cells, four of them of the type 593, of which its first fill had made none.

The claims it bears: docs/re/saves.md, "A creature killed far away".

## Save pictures compared against pre-save frames

**Seen** 2026-11-04 for #1991 in the running original under its driver: the pictures of three saves decoded and compared with the frames taken just before them in the running original, a mean difference of 0.03 to 0.1 of 255.

The claims it bears: docs/re/saves.md, "The picture".

## Portal bitmask through full save and hero export

**Seen** 2026-12-25 for #6362 under the driver (`--mute`, docs/03 §3.8): a Seraphim in the Ancaria campaign on bronze unlocked portals 0 (`hex=1`) and 1 (`hex=2`), saved a full game through the menu (`GAME24.PAK`), exported slot 0 (`save/Hero00.pax`), and later loaded both.

- Exporting logged `ItemDataMgr::saveHero (ref1) wpos[2205,167892,119432,0] portals[3]`, and inflating `Hero00.pax` section `0xC7` read `u32 0x00000003` at byte 943 (18 bytes before `0xDEADBEEF` at byte 961).
- Importing `Hero00.pax` into a brand-new Ancaria campaign on silver logged `cObjectManager::loadHero (ref=1) portals[3]`; stepping onto Bellevue's trigger `(3355, 2457)` opened mode 5 with both portal 0 and portal 1 already unlocked.
- Loading the full save `GAME24.PAK` preserved both unlocked portals (`0x00000003`) in Bellevue's mode-5 dialog.

The claims it bears: docs/re/saves.md, "The file"; docs/re/saves.md, "A creature's record"; docs/re/underworld.md, "What the hero's file carries".
