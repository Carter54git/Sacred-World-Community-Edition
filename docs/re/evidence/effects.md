# The evidence of docs/re/effects.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## The ring of poison: the Daemon's start by night

**Seen** 2026-11-04 for #1092 under the driver of #448: the Daemon's new game at 352,1722 by night, her form 1099 and its ring 1101 made among three goblins, frames taken.
The frames showed green twirls shrinking at her feet, a white fountain of sparks over her, and a green ring spreading past the twirls.

The claims it bears: docs/re/effects.md, "The ring of poison".

## The ring of poison: its start timed after the order

**Seen** 2026-12-04 for #4105 in the running original (the driver of #448; `load all-arts-daemon` at 4133,2657 at 12:00 under the god mode, her 1099 made on herself 4 s before, a goblin warrior 76 of level 1 spawned hostile at −2,+2 and held by `hold`, `arts make 1101` on it; the order's call `0x617030`, the clips' player `0x593320`, the objects' making `0x5FBA82`, the ring's start `0x7AF840` and the strikes traced; frames by the wall clock): her clip 155 began at the blend 0.5 0.07 s after the order, and the ring, the object 1008, was made at her place and started at 1.47 s, 1.40 s into the clip, some 0.07 s past its 0.7 at `GameSpeed` (as 1018's act, docs/re/arts.md, "Her lift and the staff raised"); the goblin took 26 at 1.57 s and 26 more at 2.60 s.
Its frames show her hands' green sparks alone at 1.3 and 1.4 s, a bright green disk about her some 220 pixels across at 1.5 s, wider and reaching the goblin at 1.6 and 1.7 s, widest and fading at 1.8 to 2.0 s, some 390 pixels across, and none at 2.2 s.
`tools/game/arts.py capture` of the original the same day (#4119's time base, the goblin held, 1099 made 4 s before): its frames show her hands' sparks alone at 1.4 s, the ring about the goblin at 1.7 s, and the ring widest and faint at 2.0 s.

The claims it bears: docs/re/effects.md, "The ring of poison".

## The level-up's sparks: the Dwarf's frames beside the game's

**Seen** in the frames of #4094, filed 2026-12-03: the original under the driver of #448 beside `opensacred-game`, the Dwarf's level-up at 4133,2657 at the zoom 1, frames from 0.2 s to 0.9 s after it.
The original's sparks were a pale see-through shell about the figure, rounder and some 10 to 20 pixels larger than its outline, its rim brightest, the Dwarf's own colours showing through its middle; the game's were an opaque, saturated yellow over the whole figure, hugging its outline.
Measured on the issue's frame at 0.2 s over the figure: of the yellow pixels, 58 were near white (red 250 and green 240 or more) in the original against 5,053 in the game, their mean (190, 181, 84) against (239, 222, 82).

The claims it bears: docs/re/effects.md, "The level-up's sparks".

## The level-up's sparks in three facings

**Seen** 2026-12-04 for #4094 in the running original under the driver of #448: `load all-arts-dwarf` at 4133,2657 at 12:00, the zoom 1; in each of three facings in turn (`go +3,-3`, `go -3,+3` and `go +3,+3`, each followed by 3 s standing) the console's `level 2`, frames at 0.1, 0.2, 0.3 and 0.5 s after it.
In each facing the yellow shell followed his outline as that facing showed it, its rim brightest and a little outside the figure, fainter at 0.5 s with his colours through it.
So the sparks' figure turns with him: their points are not an unturned figure of the model's own frame.

The claims it bears: docs/re/effects.md, "The emission at a figure"; docs/re/effects.md, "The level-up's sparks".

## The models' states' world transforms

**Seen** 2026-12-04 for #4160 in the running original under the driver of #448: the Dwarf at the arena with a goblin beside him; probes in the model's draw `0x405C90` at `0x405ECA` and `0x405EFA` over a frame.
At `0x405ECA` each of the frame's eight rendering states had its matrix's flag 1, and at `0x405EFA` the matrix handed to `SetTransform` was the identity for all eight; the product's branch (`0x405EE6`) was never reached.
The eight states: the goblin's of 1,408, 1,006 and 130 vertices; the Dwarf's of 1,017, 584 and 110; his goggles' of 204; and one of 85, his warhammer by its count (its mesh in the converter's master has 94 vertices, 85 distinct).

The claims it bears: docs/re/drawing.md, "The models"; docs/re/effects.md, "The emission at a figure".

## The level-up's sparks' points on the Dwarf

**Seen** 2026-12-04 for #4094 in the running original under the driver of #448: `load all-arts-dwarf`, the console's `level 3`; a probe after the rendering state's lock in `0x767FB0`, at `0x768094`, and one at each spark's place as it is written, at `0x7680E8`.
The Dwarf's model gave three rendering states of 1,017, 584 and 110 vertices, each vertex three floats (the state's stride, its `+0x34`, 3, the same that the model's draw `0x405C90` reads at `0x405F09`), so `V` 1,711, `N` 500 and the step 3.
The sparks took every third vertex of the first state, 339, then of the second's first 483 vertices, 161, and none of the third.
The 500 places lay within 28 units across, 39 deep and from 0 to 54 over the ground about the hero, the first state's from his feet to 47 up and the second's from 13 to 54: his body, then his head and beard, in the world and turned with him.
The spark of the body's vertex 720, the second of its two position slots that no corner uses, lay half a unit under the ground at his feet.
His goggles' state of 204 vertices, a worn item drawn after him, was not among them.

The claims it bears: docs/re/effects.md, "The emission at a figure"; docs/re/effects.md, "The level-up's sparks"; docs/re/fight.md, "The hero's levels"; docs/02 §4.5.

## A Granny rendering state's streams read whole

**Seen** 2026-12-04 for #4167 in the running original under the driver of #448: `load all-arts-dwarf`, the console's `level 2`; a second Frida session at `0x768094` reading whole the six streams of each of the Dwarf's three states: the posed positions, the two sources, the posed normals and the indices.
The texture coordinates of all 1,017, 584 and 110 vertices were those of the render mesh's rule (docs/02 §4.5), vertex for vertex in its order, and the triangles were the passes' rows in order, each with its first two corners swapped: 4,152, 2,472 and 408 indices.

The claims it bears: docs/02 §4.5; docs/re/effects.md, "The emission at a figure".

## The level-up's sparks' light facing the camera

**Seen** 2026-12-04 for #4094 in the running original under the driver of #448 beside `opensacred-game` with #4148, both at 1024 × 768: the Dwarf walked by `go +1,+1` and stood 2.5 s before the console's `level 2`, facing the camera in both; frames at 0.1, 0.3, 0.5, 0.9, 1.3 and 2.6 s after the order.
The light was each frame's rise in red, green and blue over the frame at 2.6 s, the sparks gone, in a box of 200 × 220 pixels about him, his figure the pixels of that last frame unlike the grass.
- Over his figure the original's sparks added 1.10, 0.99, 0.84, 0.46 and 0.18 million at 0.1 to 1.3 s, and about it 1.36, 1.14, 0.89, 0.43 and 0.16 million; the game's, each quad then laid 2 world units before its vertex, 1.55, 1.40, 1.21, 0.72 and 0.29 million over it and 1.65, 1.33, 1.05, 0.52 and 0.17 million about it.
- The pixels near white over his figure (each channel 235 or more) were 261, 181, 124, 47 and 29 in the original against 819, 600, 441, 134 and 22 in the game.
- In the original the round of his tunic over his left shoulder and arm, the screen's right of his figure, stayed its own pale colour at 0.1 to 0.5 s, a little yellowed, inside a bright rim along its outline, and gained sparks over it only as they shrank, by 0.9 s; the game's was yellow-white over the whole figure from the first frame.
- The game again, its quads at their vertices' own depths, the same setup: 1.38, 1.23, 1.06, 0.63 and 0.26 million over his figure and 1.59, 1.25, 1.01, 0.50 and 0.15 million about it; near white over it 570, 399, 262, 53 and 6; his goggles, face and beard showing through the sparks.
- Measured again for #4160 on those frames, the light taken per pixel of each game's figure (9,978 pixels of the box in the game, 9,355 in the original, of the mean colours (99, 87, 57) and (100, 88, 54)): the game's sparks added 1.17, 1.17, 1.19, 1.30 and 1.31 times the original's per pixel over the figure at 0.1 to 1.3 s, and 1.17, 1.10, 1.13, 1.16 and 0.94 times about it (**estimate**).

The claims it bears: docs/re/effects.md, "The level-up's sparks".

## The level-up's sparks' light at matched ages

**Seen** 2026-12-04 for #4167 in the running original under the driver of #448 beside `opensacred-game` at #4160's merge, both at 1024 × 768: the Dwarf walked by `go +1,+1` and stood 2.5 s before the console's `level 2`.
The original's frames were aged from the burst `0x767FB0` by the traced draw `0x7969CB` of each frame, the game's by the world's times of the frames its `record` wrote, each pair within 8 ms, at 0.12, 0.23, 0.32, 0.53, 0.72, 0.93, 1.13 and 1.33 s.
The light was each frame's rise in red, green and blue over a frame of its own game at 3.5 s, in a box of 200 × 175 pixels about him less the original's mouse cursor.
- All the light that the game's sparks added was 1.08, 1.06, 1.04, 1.00, 0.94, 0.89, 0.83 and 0.76 times the original's.
- Over each game's own figure (the base's pixels unlike the grass, 7,115 in the original and 6,434 in the game, whose figure stood a few pixels lower in the box) 0.96, 0.95, 0.93, 0.89, 0.84, 0.79, 0.74 and 0.71 times, and about it 1.20, 1.18, 1.17, 1.14, 1.09, 1.04, 0.97 and 0.86 times.
- The original's light fell to 0.66, 0.33 and 0.12 of its first at 0.53, 0.93 and 1.33 s, the sparks' sizes' sum to 0.67, 0.36 and 0.13; the game's to 0.61, 0.27 and 0.08, toward the fall of their areas' sum (0.49, 0.18 and 0.04).
- The bases stood at another pose than the measured frames, so that these falls are not the sparks' alone ("The level-up's sparks held at known ages").

The claims it bears: none; "The level-up's sparks held at known ages" measures the falls again.

## The level-up's sparks' sizes and life

**Seen** 2026-12-04 for #4167 in the running original under the driver of #448, the setup of "The level-up's sparks' light at matched ages"; a second Frida session on the burst `0x767FB0`, the update `0x7640C0` and the draw `0x7969CB` of the burst's system.
The burst laid 500 sparks of sizes from 4.0 to 9.96, spread evenly (their mean 6.99), each shrinking by 5 times the update's time, which was the frame's real time (2.017 s of it over 2.0 s of the clock); the system was updated before each draw from the burst's own frame on, and its last spark was gone 2.0 s after the burst.

The claims it bears: docs/re/effects.md, "The level-up's sparks".

## The level-up's sparks held at known ages

**Seen** 2026-12-04 for #4172 in the running original under the driver of #448 beside `opensacred-game`, both at 1024 × 768, the setup of "The level-up's sparks' light at matched ages": the Dwarf at 4134,2658, a step `go +1,+1` from the save's 4133,2657.
In the original a second Frida session summed the times that the update `0x7640C0` of the burst's system was handed from the burst `0x767FB0` on, and handed it, at the update that would pass the age, the time left and then 0, so that its sparks stood at that age; the driver's `pause on` stood the hero.
In the game the world paused at about the age after the order.
In each, a frame, the sparks' sizes read (from the system's particles in the original, from the burst's particles in a save in the game), and the base: a frame with the sparks put out in the original and with the effects' meshes hidden over Bevy's remote protocol in the game.
Two runs, at 0.12, 0.53, 0.93, 1.33 and 1.6 s and at 0.12, 0.53, 0.93, 1.13 and 1.33 s, the two games' sums of their sparks' squared sizes within a sixth of each other at each age.
- All the light that the game's sparks added, in the box of 200 × 175 pixels about him or in one of 280 × 218 alike, was 1.00 and 1.06 times the original's at 0.12 s, 0.98 and 0.97 at 0.53 s, 1.15 and 1.08 at 0.93 s, 1.26 at 1.13 s, 1.48 and 1.25 at 1.33 s and 1.04 at 1.6 s.
- Each game's light fell from its first to 0.61 to 0.64, 0.27 to 0.30, 0.16 and 0.07 to 0.08 in the original and to 0.58 to 0.59, 0.31, 0.19 and 0.10 in the game at 0.53, 0.93, 1.13 and 1.33 s, in both between the fall of the sparks' sizes' sum (0.65 to 0.71, 0.36 to 0.39, 0.24 to 0.25 and 0.14 to 0.16) and that of their squares' (0.46 to 0.53, 0.19 to 0.20, 0.10 and 0.05).
- Per square unit of the sparks' sizes the game's light was 1.01 and 1.03 times the original's at 0.12 s, 0.99 and 1.08 at 0.53 s, 1.22 and 1.08 at 0.93 s, 1.31 at 1.13 s, 1.27 and 1.22 at 1.33 s and 0.98 at 1.6 s; at 0.12 s 0.91 to 0.96 times over the figure and 1.10 to 1.16 times about it.
- The pixels near white in the box (each channel 235 or more) were 324 and 285 in the original against 549 and 578 in the game at 0.12 s, 109 and 120 against 297 and 249 at 0.53 s, 22 and 24 against 7 and 11 at 1.33 s, and 19 against none at 1.6 s.
- The game's frames before the burst in the recording of "The level-up's sparks' light at matched ages" rose 93,000 to 102,000 over that entry's base, half the sparks' light at 1.33 s (**estimate**): its bases' pose made its faster fall.

The claims it bears: docs/re/effects.md, "The level-up's sparks".

## The level-up's sparks held under the crown

**Seen** 2026-12-04 for #4183 in the running original under the driver of #448 beside `opensacred-game` at #4171's merge, the setup of "The level-up's sparks held at known ages" (the Dwarf at 4134,2658, the light in the box of 200 × 175 pixels); three runs held at 0.12, 0.53, 0.93, 1.13, 1.33 and 1.6 s, the two games' sums of their sparks' squared sizes within a seventh of each other at each age.
- All the light that the game's sparks added was 0.98 to 1.06 times the original's at 0.12 s, 1.00 to 1.10 at 0.53 s, 1.02 to 1.37 at 0.93 s, 1.10 to 1.23 at 1.13 s, 1.13 to 1.37 at 1.33 s and 1.03 to 1.40 at 1.6 s.
- Per square unit of the sparks' sizes, 0.98, 0.99 and 0.95 times at 0.12 s, 1.05, 1.00 and 1.03 at 0.53 s, 1.19, 1.15 and 1.17 at 0.93 s, 1.21, 1.13 and 1.16 at 1.13 s, 1.21, 1.16 and 1.26 at 1.33 s and 1.22, 1.52 and 1.18 at 1.6 s.
- The pixels near white were 308, 281 and 304 in the original against 490, 547 and 549 in the game at 0.12 s, 24, 26 and 30 against 16, 6 and 12 at 1.33 s, and 16, 19 and 21 against 3, 1 and 1 at 1.6 s.
  Of the original's late ones 14 to 19 were its base's own, near white with the sparks put out, at his head (497 to 517 pixels across and 296 to 327 down; his goggles and the top of his beard by their place, **estimate**), where the game's base held 2 or fewer.
  So the sparks themselves turned 5, 9 and 11 pixels white in the original against 15, 5 and 11 in the game at 1.33 s, and 1, 5 and 2 against 3, 1 and 0 at 1.6 s.
- In the third run the held sparks were also lifted 80 units over him, clear of his body, some 137 pixels up the screen, and moved toward the viewer along the line of sight, 300 units in the original and 500 of the game's world, before him and on the same pixels, each frame against its base.
  Lifted, the game's added 1.00, 1.04, 1.10, 1.04, 1.03 and 1.02 times the original's light per square unit at the six ages, in a box of 200 × 190 pixels over him.
  In place the original's showed 0.58, 0.45, 0.31, 0.27, 0.22 and 0.20 of their lifted light and the game's 0.54, 0.44, 0.32, 0.31, 0.27 and 0.23.
  Moved toward the viewer the original's added 0.73 to 0.82 of their lifted light per square unit at every age and the game's 0.94 to 0.98: something dimmed the original's before him as well as behind.

The claims it bears: docs/re/effects.md, "The level-up's sparks".

## The level-up's sparks moved before the Dwarf

**Seen** 2026-12-04 for #4183 in the running original alone, the setup of "The level-up's sparks held under the crown"; the second Frida session moved, laid or put out the held sparks of the burst `0x767FB0`, their update `0x7640C0` handed 0.
- At 1.33 s, moved toward the viewer along the line of sight, they added 0.60 of their light in place at 1 unit back, 1.41 at 1 unit forward, 2.55 at 10 and 3.05 from 30 units on to 300: past 30 units his body hid nothing, and what dimmed them further did not hang on their depth, neither the body's depth test nor the camera's near plane.
- Held so over four later poses of his idle, their light in place stayed within 0.92 to 0.99 of the first.
- 300 units toward the viewer and moved 70 units to the screen's right they added 0.38 of their light there unmoved, and moved 70 to the left 1.29; each spark's light there against the same spark's moved to the left was 0.99 on the cloud's left half and 0.64 on its right half.
- At 1.13 s, 256 sparks of the size 2 laid 300 units toward the viewer on a grid of 18 pixels about him, the rest put out: those left of some 520 pixels across added each the same light (1.00 to 1.04 of the median), and those right of it, but for some in gaps of the leaves, 0.52 within 20 pixels of the point at 514,323, then 0.61, 0.56, 0.50, 0.45, 0.34, 0.24, 0.16 and 0.09 by 20 pixels out to 180.
  The crown faded about his point with `k` 0 lets through `1 − (50 + 205·d/190)/255` at `d` pixels (docs/re/drawing.md, "The trees about the heroes"), 0.67, 0.59, 0.52, 0.43, 0.33, 0.25, 0.18 and 0.09 at those distances, and more within 20 pixels, where the original fades the corners of its pieces and not the point: within 0.06 from 20 pixels on.
  That his point lay at 514,323, where the probes of the crown's fade at 4134,2656 found it (docs/re/drawing.md, "The trees about the heroes"), is an **estimate**.
- So his late sparks lost some quarter of their light to the crown of the tree of a later row on his right, which `0x62FF60` fades about his point and draws after his cell's effects.

The claims it bears: docs/re/drawing.md, "The effects under a faded tree"; docs/re/effects.md, "The level-up's sparks".

## The level-up's sparks with no crown over the Dwarf

**Seen** 2026-12-04 for #4183 in the running original under the driver of #448 beside `opensacred-game` at #4171's merge: the Dwarf at 4133,2660, a step `go +1,+1` from 4132,2659, the rest as in "The level-up's sparks held under the crown"; three runs, the first at the six ages and the two others at 0.93 to 1.6 s, the two games' sums of the squared sizes within an eighth of each other.
- Per square unit of the sizes the game's light was 0.99 times the original's at 0.12 s, 0.93 at 0.53 s, 0.97, 0.96 and 1.05 at 0.93 s, 0.99, 1.08 and 1.00 at 1.13 s, 1.15, 1.05 and 0.99 at 1.33 s and 0.78, 1.16 and 0.88 at 1.6 s, their means 0.99, 1.02, 1.06 and 0.94 at the last four ages; all the light 0.98, 0.93, 0.99 to 1.19, 0.98 to 1.13, 0.97 to 1.17 and 0.87 to 1.19 times at the six.
- The sparks' own pixels near white, white in the frame and not in its base, were 664 in the original against 748 in the game at 0.12 s, 232 against 227 at 0.53 s, 49, 30 and 48 against 57, 45 and 67 at 0.93 s, 18, 24 and 16 against 24, 19 and 16 at 1.13 s, 9, 16 and 2 against 8, 15 and 10 at 1.33 s, and 3, 1 and 1 against 2, 1 and 3 at 1.6 s.
- Lifted, the game's added 0.93 to 1.03 times the original's light per square unit.
  In place the original's showed 0.69, 0.60, 0.44, 0.38, 0.31 and 0.28 of their lifted light and the game's 0.73, 0.55, 0.44, 0.38, 0.34 and 0.22 in the first run, the two games' shares within 0.06 of each other at every age of the three runs.
  Moved toward the viewer they kept 0.95 to 0.99 of it in the original and 0.93 to 0.97 in the game.
- The crown of that tree lies over the Dwarf at 4134,2656 and 4134,2658 and over the Seraphim's whole figure at 4133,2657 (docs/re/effects.md, "The puffs and the crown, measured"), and over neither at 4133,2660.

The claims it bears: docs/re/effects.md, "The level-up's sparks".

## The braziers of 50,39 by noon and by night

**Seen** 2026-10-27 for #1159, #1092 and #1191 in the running original under the driver of #448, `opensacred-game` beside it for the last two: the four braziers about the cell (3239, 2532) of 50,39 at the zoom 1, by noon and by night.
- By noon each bowl bears a small flame of about 20 pixels, a yellow core and an orange top under a faint grey smoke.
- Measured by noon: 239 of a flame's pixels of red above 200 and green above 150, its brightest (255, 255, 157); the game's then 247 and (255, 255, 165), its extent within two or three pixels of the original's.
- By night the flame keeps its yellow and orange while the scene darkens, its smoke lighter than the ground about it.

The claims it bears: docs/re/effects.md, "The fires and smokes: `cParticleSystem_smoke`".

## The butterflies of 54,42 by noon and by night

**Seen** 2026-10-27 for #1159 in the running original: the sector 54,42 by noon and at 23:30, at the zoom 1.
- Four swarms drawn at once, of 3, 5, 6 and 6 butterflies, each moving some 0.3 units a frame, about 20 a second.
- By noon small coloured specks; by night clusters of three to six yellow-green glowing dots.

The claims it bears: docs/re/effects.md, "The butterflies: `cParticleSystem_butterfly`".

## The magic skeleton's drain beam

**Seen** 2026-10-28 for #1263 in the running original, `opensacred-game` beside it: a Daemon of the level 1 killing a magic skeleton of the level 3, `createLaserbeam` (`0x604030`) traced, frames about every third of a second from the skeleton's fall.
- The trace ran as the skeleton fell, and a beam lay between the Daemon and it, its light showing as a glow.

The claims it bears: docs/re/effects.md, "The laser beams".

## The BFG and the braziers beside the game's by day

**Seen** 2026-11-04 for #2017 in the running original beside `opensacred-game`, both at the zoom 1 by day.
- The Seraphim's BFG at 3262,2560, measured against the hero's height: the starburst's bright core 0.54 of it wide in the original against 0.24 in the game then, the ground glow 1.2 against 0.6.
- The braziers of 50,39 by noon: the original's flames orange, where the game's were then pale and their smoke white.

The claims it bears: docs/re/effects.md, "The BFG (875)".

## The red smoke at a grave by noon and by night

**Seen** 2026-11-03 for #1846 in the running original under its driver: the hero at 1509,1216, `script OMO10251GrabTriggerArea_10251` run by noon and by night.
- A bright red puff over the grave by noon, a dark red one by night.

The claims it bears: docs/re/effects.md, "The generic system's flashes".

## The variant 5's one maker probed

**Seen** 2026-11-03 for #1888 in the running original under its driver: the zombie 33 named `res:R2_special_Zombie` that `grab_special_ok` makes, killed, its death function `special_R2_OD` making two objects at `CPOS:res:R2_special_Zombie` and a `Partikel` of the variant 5 at `cpos:res:R2_special_Zombie`; probes at `0x4A915F`, `0x4A918F` and `0x796E50`.
- The `Partikel`'s name gave the key −1 at the lookup (`0x464BD0`), the creature found was 0 and its cell −1, and no 856 started between the death function's start and its popup.

The claims it bears: docs/re/effects.md, "The generic system's flashes".

## The gold arrows of the Gladiator's quest 30

**Seen** 2026-11-03 for #1846 in the running original under its driver: a Gladiator's new game, `script extquest1`, `extquest2` and `trigger2_2` run.
- A gold arrow pointing down over the stairs, turning, with a thin gold ring climbing about its lower half.

The claims it bears: docs/re/effects.md, "The generic system's flashes".

## The gold arrows through a save

**Seen** 2026-11-22 for #3443 in the running original under the driver of #448: the Gladiator's game of `extquest1`, `extquest2` and `trigger2_2`, the hero by the stairs at 3787,337; a save, then its load through the saves' window.
- After the load the gold arrow stood over the stairs as before, and the load's log rebuilt two systems of the type 856, the two arrows, among the others of the particles' part.

The claims it bears: docs/re/effects.md, "The generic system's flashes" and "Through a save".

## The gold arrow's light by noon

**Seen** 2026-11-23 for #3169 and #3601 in the running original under the driver of #448: the Gladiator's new game, `extquest1`, `extquest2` and `trigger2_2` run, the hero at 3787,337 at 12:00, three frames.
- The arrow a saturated yellow gold: the face turned toward the light an even bright yellow, its edges and the facets toward the upper left a lighter, near-white yellow, the faces turned away a deeper ochre; the thin gold ring about it.

The claims it bears: docs/re/effects.md, "The generic system's flashes".

## The gold arrow's turn probed

**Seen** 2026-12-14 for #5134 in the running original under the driver of #448: the Gladiator's new game, `extquest1`, `extquest2` and `trigger2_2` run, the hero at 3782,335 under the god mode at 12:00 with the clock stopped, the zoom 0.5, the arrow over 3784,335 standing clear of the figures before the stairs.
The turn `+0x2558` was probed at the draw's case 3 (`0x796837`, the system in `EBX`) with the system's place, at every draw while the frames were taken.
- The two arrows' turns were equal and grew by 2.000 radians a second over 28.2 s; the arrow's frame place was (86332.9, 115156.8), the other's (86683.2, 115157.3).
- Twelve frames were taken as the world ran, 31 to 40 frames apart, and twelve more each in a pause of the world's time (`pause on`, then `off`), 0.20 to 0.43 radians apart, each frame's turn read at its frame number.
- The arrow stood face-on, at its whole width, at the turn 0.01 modulo π, and edge-on at 1.56, 1.56 and 1.64.
- From the turn 0.18 through 0.41, 0.74 and 1.14 to 1.44 modulo π it narrowed, its right side rising above its left as that side went away from the viewer; from 1.92 through 2.35 and 2.59 to 2.95 it widened, its left side above its right.
- Its outline, the frame's largest patch of the arrow's gold, was fitted with the converter's model mirrored in `y`, turned by `0x653790` of the turn or of its negative and taken through the camera's rows, its scale and place fitted.
- In the 12 frames whose turn lay 0.35 or more from face-on and edge-on and whose outline was found whole, the intersection over union was 0.62 to 0.93 for the turn against 0.50 to 0.75 for its negative, higher in each.
- The four other such frames' outlines were not found whole, the shaded part of the arrow out of the colours' bounds (both fits under 0.40); at face-on and edge-on the two fits came within 0.01.

The claims it bears: docs/re/effects.md, "The generic system's flashes" and "The turns about the upright and the quads' sides".

## The steps' small fire behind the Seraphim

**Seen** 2026-11-02 for #1808 in the running original, `opensacred-game` beside it: the Seraphim's start with the six statues of set 23 carried, after a few steps.
- A trail of flames over glowing cracks behind her in both, the game's flames a little brighter at their cores.

The claims it bears: docs/re/effects.md, "The steps' small fire".

## The big demons' fire's small fire traced

**Seen** 2026-11-19 for #2898 in the running original: a spawned big demon 94 casting its spell 50, the maker of its 878 (`0x527669`) traced.
- The maker ran as the demon 94 cast, and a small fire burned at its feet.

The claims it bears: docs/re/effects.md, "The steps' small fire".

## The Big Demon's steps' fire at 50,39

**Seen** 2026-11-21 for #3028 in the running original under the driver of #448, `opensacred-game` beside it: the Seraphim at 50,39, a Big Demon of the level 2 closing on her; probes of its fire's strikes at `0x5AE5B8` (the sides' predicate's answer) and `0x5AE5F2` (the event's target and caster).
- In both games a small fire at the demon's steps as it closed on her.
- The predicate held for the hero, and the fire sent her its event from the demon once a second.

The claims it bears: docs/re/effects.md, "The steps' small fire".

## The braziers of 50,39 in the renderer's wind

**Seen** 2026-11-24 for #3154 in the running original under the driver of #448: a Wood Elf's new game, the hero at 3232,2528, the clock set to 00:00, 6:00, 12:00 and 18:00 in turn and held by `day-speed 0`, six frames at the zoom 1 from 8 to 10 s after each, the two braziers above the statue on the screen measured; for #3661 the same frames beside `opensacred-game`'s at 1024 × 768.
- At 00:00 each flame lies over toward the screen's left as a slanted tongue roughly 30° above the horizontal, its grey smoke trailing on up and to the left as far as about 35 pixels from the bowl's middle.
- Its bright part (red above 200) then reaches about 21 pixels left of the bowl's middle, where it reaches 9 at the other three times, and its middle lies about 7 pixels left of where it stands at 6:00 and 18:00.
- At 12:00 the flame stands upright, its middle about a pixel to the right; at 6:00 it stands taller, its top about 5 pixels above noon's; at 18:00 it is squat, its top about 5 pixels below noon's and its smoke spread low over the bowl.
- The two braziers' bright pixels a frame: 255 and 226 at 00:00, their middles 6.9 and 6.7 pixels left of their bowls' and reaching 20.9 and 20.1; 197 and 208 at 18:00.
- The game's beside them, its flames and smoke drawn as one mesh in their slots' order: 262 and 238, 8.0 and 6.2, reaching 19.7 and 18.1, and 204 and 177; drawn as two meshes, 162 and 134, 3.7 and 2.3, and 133 and 153; at 6:00 and 12:00 as many as the original's.

The claims it bears: docs/re/effects.md, "The renderer's wind".

## The breath's fires with no burnt ground

**Seen** 2026-12-05 for #4221 in the running original under the driver of #448, `opensacred-game` beside it: the Daemon's 1102 at 4133,2657.
- From 2.8 to 6.0 s after the order the breath's fires burned on the grass with no cracks on the ground about her; the game's then laid yellow glowing cracks of `FX_GROUNDSTEP` about her feet.

The claims it bears: docs/re/effects.md, "The steps' small fire".

## The Seraphim's puffs probed

**Seen** 2026-12-04 for #4185 in the running original under the driver of #448: `load all-arts-seraphim` at 4133,2657 at 12:00, a goblin of the type 76 held two cells off, the art made, the world paused at a time after the order; a second Frida session at the start `0x7773D0`, the draw `0x776CA0`, the billboards `0x761B00` and the device's `DrawPrimitive`; `opensacred-game` beside it, its sights read from its save and its base frame with the two sights' meshes hidden alone.
- Her 21 at 6.0 s: two sights of the style 8, one at each hand, their clocks 7.06 to 7.08 at the rate 1.2, of 45 to 49 particles each; the block's colour `0x505080` and its spread `0x101030`, its buoyancy −30 ± 10, its size 6 ± 2 and its interval 0.025 s, the layer's life −1 and size −6 a second.
- Each particle's red and green bytes lay within 64 to 95 and its blue within 80 to 174, each at random.
- At the sights' draw the device held `PARTICLE_GLOW03` as a 64 × 64 surface of A4R4G4B4, texel for texel the converter's master of it (the surface read under a lock); its states the depth tested and not written, `ONE` and `ONE`, the stage's `MODULATE` of the texture and the vertices' colour, linear filtering and no mipmaps, no fog.
- Each live particle was one quad of the half side its size, square to the view: its corners at ±1 across and ±(0, −0.447, 0.894) up, times its size, from its place (the vertices read); every live particle of a sight drawn in one call.
- Like particles of the colour (32, 32, 32) and the size 8 stacked at one place over her head added 32 each at the quad's middle until white, and 19,725 each over the frame in the three channels, as a quad of 30.6 pixels a side at the zoom 1 gives (1.915 pixels a unit).
- The same particles lifted 80 units over her body added 623,000 over the frame against 415,000 in place, the three channels summed, and turned 640 pixels white against 10.
- A depth test set off through the device at `0x776CA0` changed the frame by some 6% alone.
- Her 18 at 2.0, 2.4 and 2.8 s: one sight of the style 7 at her right hand, its block's colour `0x505050` and spread `0x303030`, its size 10 ± 5 and interval 0.1 s, the layer's size −6 a second; 4, 9 and 13 particles, each channel of each within 32 to 127: cyan (35, 119, 120), green (72, 113, 46), pink (127, 57, 90) and olive (102, 125, 34) among them.
- The game's 21 at the same moment: the same counts, sizes, colours and places within the rolls' spread, its light over the same pixels, each cluster's spread on the screen within a pixel of the original's, but 444,000 at her hands against the original's 285,000 and 21% less above them, and 479 pixels white against 8.

The claims it bears: docs/re/effects.md, "The casts' sights".

## The Seraphim's energy bolts' start probed

**Seen** 2026-12-04 for #4185 in the running original under the driver of #448: `load all-arts-seraphim` at 4133,2657 at 12:00, her 1019 made on herself with a goblin held two cells off, a second Frida session at the starts `0x796E10`, `0x790CE0` and `0x7773D0`, timed from the order; four casts; `opensacred-game` beside it.
- At 1.38, 1.41, 1.42 and 1.48 s after the order one 856 of the variant 2 in `0xFF8080FF` (500 slots, at her sword, the one item in her hands) and the two 844s (200 slots each) started in the same frame, and no cast's sight (791) at all.
- Frames at 1.3, 1.5, 1.7 and 2.0 s: the sword still in her hand at 1.3 s; at 1.5 and 1.7 s a pale grey-white puff at each hand and a smaller one by her foot at the sword's tip; at 2.0 s the bolts' arcs about her hands, the puffs fading.
- The game's act came at 1.31, 1.33, 1.35 and 1.36 s after the order in four casts (one at 1.81 s, after a slow start of the art), the sword's sparks and the bursts with it.

The claims it bears: docs/re/effects.md, "The Seraphim's casts".

## The Seraphim's puffs and the crown

**Seen** 2026-12-04 for #4188 in the running original under the driver of #448 and in `opensacred-game` at `a460e255`, both at 1024 × 768 and the zoom 1: `load all-arts-seraphim` at 12:00, a goblin 76 of level 1 held two cells off, her 21 made on herself, at 4133,2657 and at 4133,2660 (`cell 4132,2659` and `go +1,+1`), the world paused 6.0 s after the order.
In the original a second Frida session at the start `0x7773D0` read and moved every live particle of the two sights; in the game the sights' meshes were moved over Bevy's remote protocol and their particles read from a save.
Frames with the sights in place, moved 300 units toward the viewer along the line of sight (500 of the game's world), lifted 80 units, and put out or hidden for the base; the light each frame's rise in red, green and blue over its base in a box of 160 × 290 pixels about her and the lift, per unit of the particles' sizes squared times their three colour bytes; four runs at 4133,2660 and two at 4133,2657 in each game.
- In both games she faced as at the load and stood alike at 6.0 s: in the original her facing `(1.12, 1.12, 0)` before and after, `0x44DBF0` not called for her.
- At 4133,2660: moved toward the viewer the original's sights kept 1.00 of their lifted light and the game's 0.99; in place the original's shed 1.54 per unit (1.52 to 1.57) and turned 545 pixels white (464 to 650), the game's 1.49 (1.37 to 1.58) and 507 (457 to 569); in place 0.93 and 0.92 of their light moved before her in the two games.
- The original's puffs at 4133,2660 were bright white cores in pale blue-violet halos, as the game's.
- At 4133,2657 the crown of the tree on her right lay over her whole figure in the original, its veil dimming her own colours: moved toward the viewer the original's sights kept 0.69 of their lifted light and the game's 0.96; in place the original's shed 1.11 per unit and turned 12 pixels white, the game's 1.46 and 425; lifted 80 units, some 137 pixels up the screen, 1.73 per unit against 1.75.
- Her 1019's two 844 bursts held 1.55 s after the order, their sparks alone moved or put out and their comets' glows kept in the base, the game's Seraphim turned to the original's facing first, the ages by the sparks' life: at 4133,2660 at 0.18 to 0.22 s, lifted, the original's added 882,000 and 911,000 in the box against the game's 887,000 and 925,000; in place they turned 736 and 754 pixels white against 756 and 784, and kept 0.90 and 0.96 of their light moved toward the viewer against 0.91 and 0.92; two runs of the original's and three of the game's near those ages.
- At 4133,2657 the original's bursts turned 40 pixels white against the game's 524.

The claims it bears: docs/re/effects.md, "The casts' sights" and "The Seraphim's casts"; docs/re/drawing.md, "The effects under a faded tree".

## The Seraphim's bursts over her figure

**Seen** 2026-12-04 for #4196 in the running original under the driver of #448 and in `opensacred-game` of #4188's build, both at 1024 × 768 and the zoom 1: `load all-arts-seraphim` at 12:00, `cell 4132,2659` and `go +1,+1` to 4133,2660, where no crown lies over her, a goblin 76 of level 1 held two cells off, her 1019 made on herself, the game's Seraphim turned to the original's facing first; the world paused so that the 844s' sparks were 0.13 to 0.33 s old in twelve runs of the original's and 0.07 to 0.25 s old in fifteen of the game's.
In the original a second Frida session at the starts `0x790CE0` and `0x796E10` read and moved every live particle of the two 844s and of the 856 apart, and logged at each run of `0x790680` each 844's place and its sparks' mean place; in the game the sights' meshes were hidden or moved over Bevy's remote protocol and their particles read from a save.
Frames with all in place, with the 856 put out, with the 844s' sparks then moved toward the viewer or lifted 80 units, with both put out for the base, with the 856 back alone, and with it moved toward the viewer, alone and under the 844s' sparks; the light each frame's rise over its base in #4188's box, in thousands.
- With the 856 put out the 844s' sparks added in place 706 to 783 in the original at 0.18 to 0.22 s against 661 to 757 in the game at 0.185 to 0.202 s, moved toward the viewer 752 to 818 against 704 to 801, lifted 899 to 964 against 863 to 932; at 0.166 s in each, 647, 693 and 867 against 653, 693 and 859.
- Over the 856 in place they kept 0.61 to 0.67 of that light in the original and 0.68 to 0.74 in the game, 455 to 520 against 469 to 546; over the 856 moved toward the viewer 0.58 in the original (one run at 0.2 s) and 0.56 to 0.60 in the game (four runs).
- Under their footprint the original's 856 held 1,907 to 2,196 pixels' channels at 250 or more and the game's 1,398 to 1,805.
- The 856's own light in place was 683 to 740 in the original and 569 to 666 in the game; per square unit of its sparks' sizes 0.20 to 0.25 in the original (six runs, 0.2 to 0.33 s) and 0.16 to 0.20 in the game (nine runs); moved toward the viewer 0.222 in the original at 0.2 s and 0.212 to 0.229 in the game.
- In place the original's 856 kept 0.90 to 0.99 of its light moved toward the viewer (six runs) and the game's 0.75 to 0.79 (four runs).
- The original's glare at her right hip spread over her hip and thigh, where the game's stopped at her body's outline, and the game's glare at her foot was cut on the side of her leg.
- In the original's twelve runs her hands stayed within 3 units of the burst's place until 0.25 to 0.3 s after it and then moved 16 to 18 units by 0.45 to 0.5 s, while the sparks' mean place moved 2 to 5 units, 13 to 15 behind the hand.

The claims it bears: docs/re/effects.md, "The Seraphim's casts".

## The Daemon's 66, 65 and 64 at two cells

**Seen** 2026-12-05 for #4221 by `tools/game/arts.py capture` in the running original and in `opensacred-game`: `load all-arts-daemon` at 12:00, a goblin warrior 76 of level 1 held two cells off, the spell at the level 1 on it, frames from 0.2 to 6.0 s after the order; at 4133,2657, and at 4133,2660 by `cell 4132,2659` and `go +1,+1`.
- At 4133,2657 the original's Daemon faced left after the load where the game's faced the camera, and the crown of the tree on her right lay over her in the original alone; the game's black puffs of 66 at her hands covered 1.5 to 2 times the original's dark pixels, and its fire trails of 65 and 64 looked a third of the original's one wide arc.
- At 4133,2660, under no crown, both facing the camera: the puffs of 66 darkened 3.8, 8.9, 10.2 and 7.7 thousand pixels anew in the original at 0.5, 0.9, 1.4 and 2.0 s against 4.2, 9.4, 10.6 and 8.7 thousand in the game, their summed darkening within 3%; 65's and 64's trails were the same two curls and upright column of flame in both, of one size and time.

The claims it bears: docs/re/effects.md, "The casts' sights".

## The crown over the Dwarf in the greed's frames

**Seen** in the original's frames of the greed's runs of 2026-12-04 (the driver of #448; `load all-arts-dwarf` at 12:00, 1024 × 768, the zoom 1, `arts make 55` on himself), read for #4623.
- The first run's frames at 4133,2657, the save's cell, at 2.0, 2.8 and 4.0 s after the order: the faded leaves of the crown of the tree on his right lie over his whole figure and over the ring on the ground about him.
- The frames of #4160, each facing from a fresh load and a step before the order (`go +1,+1` to 4134,2658, `go -1,+1` to 4132,2658, `go +1,-1` to 4134,2656), eight frames with the billboards' depth test and eight of the same cast without it.
  The stars' light is each pixel's rise of red, green and blue over the eight frames' per-pixel median, summed where it is 60 or more, in a box from 70 pixels left of x = 514 to 70 right of it and from 250 to 419 down; x = 514 is where his point lay at 4134,2656 (docs/re/drawing.md, "The trees about the heroes").

| Cell, his facing | The light right of x = 514 over the light left of it, the test on and off | The pixels of 250 or more in every channel a frame, left and right, the test on | The same, the test off |
|---|---|---|---|
| 4134,2658, the camera | 0.48, 0.52 | 26.2, 0.4 | 48.6, 0.4 |
| 4132,2658, the screen's left | 0.67, 0.78 | 38.9, 15.5 | 72.5, 28.1 |
| 4134,2656, the screen's right | 1.75, 1.27 | 0.6, 2.1 | 0.0, 2.0 |

- At 4134,2658 the crown's faded leaves lie by eye over his screen-right arm and shoulder and over the right of the ring, his left side and the ring's left clear of them; at 4132,2658 nothing lies over him or the ring.

The claims it bears: docs/re/effects.md, "The Dwarf's greed".

## The light manager's slots probed

**Seen** 2026-11-08 for #2282 in the running original under the driver of #448: a probe of `0x642B90` while the Wood Elf's thorns' plants (848) made their lights.
- The manager's `+0x04`, its count of the device's lights, was 8.

The claims it bears: docs/re/effects.md, "The systems' Direct3D lights".

## The casts' sights beside the game's

**Seen** 2026-11-05 for #1092 in the running original under the driver of #448 and in `opensacred-game` beside it: the Mage's fireball and the Daemon's fire form cast in each.
- The original's Mage: small orange glows at his left hand as he cast, as in the game.
- The original's Daemon in her fire form: tongues of flame about her raised hands, where the game showed orange sparks at her hands.

The claims it bears: docs/re/effects.md, "The casts' sights".

## Anducar's demon's cast sights probed

**Seen** 2026-11-05 for #1092 in the running original under the driver of #448: Anducar's demon casting his fire bolt, a probe of the sights' draw `0x776CA0`.
- His sights were drawn of the style 13, their system's `+0xA9` 2.

The claims it bears: docs/re/effects.md, "The casts' sights".

## The style 22's twirls by day and by night

**Seen** 2026-12-04 for #4090 in the running original under the driver of #448: `load all-arts-daemon` at 4133,2657 under the god mode, a goblin warrior 76 of level 1 held two cells off, her 60 at the level 1 made on it; a probe at the twirl's quad `0x777185` reading the system's clock `+0x20A4`; frames by `tools/game/arts.py capture` at 12:00 and at 22:30, `opensacred-game` beside it at 22:30.
- The twirls were drawn at every frame from 1.535 s after the order, their clock then 1.82, to the probe's end at 6.0 s, their clock 7.16 to 7.18.
- By day the frames do not show them.
- At 22:30 a warm orange-brown brightening of the ground at her feet showed from 1.6 s, wide, smaller at 4.0 s with faint red rays, faint at 6.0 s and gone by 9.0 s; the hell disk's light lay over her from 3.2 s.
- At 2.0 and 2.8 s a dark-brown ring with a star in it lay on the ground some 1.5 cells from her toward the goblin, beside the goblin while the hell disk circled its head.
- The game's frames at 22:30 showed a warm brightening at her feet at 4.0 and 6.0 s, gone by 9.0 s; at 1.4 s a pale grey star on the ground at her feet, white by night, its hell disk drawn white in its rest pose in its first frame, where the original's showed the disk at her shins over a faint dark-brown star.

The claims it bears: docs/re/effects.md, "The casts' sights".

## The greed's stars in the first frames beside the game's

**Seen** 2026-12-03 for #4084 in the running original under the driver of #448 and in `opensacred-game` beside it: the Dwarf of level 1 making his 55 on himself.
- The original's frames: 10 to 40 gold pixels about his upper body.
- The game's: 130 to 250, its stars larger and down to his legs.

The claims it bears: docs/re/effects.md, "The Dwarf's greed".

## The greed's sparks probed

**Seen** 2026-12-04 for #4084 in the running original under the driver of #448: `load all-arts-dwarf` at 4133,2657 at 12:00 under the god mode, a goblin warrior beside him, `arts make 55` on himself; frames at 2.0, 2.8 and 4.0 s after the order at the zoom 1.
A second Frida session read after the particles' update `0x7BB660` the dead slots' count `+0x2080`, the vector `+0x68`, the clock, the position and the origin, and each particle that the billboards draw at `0x761F87`.
- The object 1155 came 1.17 s after the order; its vector held 100 slots, of which 12, 26, 41 and 45 lived at its clock's 0.12, 0.22, 0.32 and 0.43 s, and 45 or 46 from then on.
- Its position and its origin were one point, the neck, 37 to 42 units over the ground, the cell's height 0.
- Each particle's place relative to it: its `y` within −18 and +18 and its `z` within −35 and +5, from about 3 to 47 units over the ground; the sizes 1.1 to 5.3, the mean 3.0; each drawn twice, the gold at its size and the white at 0.4 of it, some 92 quads a frame.
- The frames: some 8 to 12 small four-pointed gold stars at once, each a bright core of 2 or 3 pixels in a star some 7 pixels across, from his head and shoulders down to his belt, none over his legs.

The claims it bears: docs/re/effects.md, "The Dwarf's greed".

## The greed's stars beside the game's

**Seen** 2026-12-04 for #4084 by `tools/game/arts.py capture` in the running original and in `opensacred-game` (its build of the same day): `load all-arts-dwarf` at 4133,2657 at 12:00, the zoom 1, `arts make 55` on himself, frames at 1.5, 2.0, 2.8 and 4.0 s after the order.
- The original's Dwarf stood turned from the camera, the game's toward it.
- Stars at once: 10, 9, 6 and 7 in the original against 12, 8, 9 and 10 in the game.
- The original's cores peaked near (236, 242, 197), the game's at 255 in every channel; the original's bright blobs covered 10 to 20 pixels, the game's 20 to 47, its large bright stars 2.5 to 3 times as many.
- The original's stars showed at his outline about his head and shoulders, the game's over his face, beard and chest.

The claims it bears: docs/re/effects.md, "The Dwarf's greed".

## The greed's stars in three facings

**Seen** 2026-12-04 for #4084 by `tools/game/arts.py capture --setup` in the running original and in `opensacred-game` of #4148, both at 1024 × 768 and the zoom 1, the game at the detail 2: `load all-arts-dwarf` at 12:00, a step of one cell, 2.5 s standing, then `arts make 55` on himself; frames at 1.5 to 4.3 s after the order.
A white core is a blob whose red and green are 235 or more and whose blue rose 70 or more over the frames' median.

| Step, cell, facing | The original | The game |
|---|---|---|
| `go +1,+1`, 4134,2658, the camera (eight frames each) | 16.6 white cores a frame, of 88 pixels; 278 gold pixels, some 65 his own lit colours; some 7 stars at once to the eye; the cores' places' standard deviation 11 pixels across, 27 up and down | 18.2, of 87 pixels; 308 gold pixels, some 65 his own; some 9 stars; 23 across, 23 up and down |
| `go +1,-1`, 4134,2656, the screen's right (eight frames) | 2.2; the stars about as many to the eye, dim gold with no white core | 18.5, bright |
| `go -1,+1`, 4132,2658, the screen's left | 29.4 | 23.0 |

The claims it bears: docs/re/effects.md, "The Dwarf's greed".

## The greed's draw probed in three facings

**Seen** 2026-12-04 for #4160 in the running original under the driver of #448, the setup of "The greed's stars in three facings", each facing from a fresh load; a second Frida session.
- `0x405C90`, `0x7BB830` and `0x761B00` traced over some 15 frames, turned right and turned left: in each frame five models were drawn before the greed's draw and its two passes of `0x761B00`, turned left a sixth after them.
- At each billboard's colour's write (`0x7622BD`: its colour, its particle's size and life, its ramp and two corners, some 50 quads a frame), turned right and turned left: the gold pass's colours averaged (173, 119, 13) and the white's (197, 197, 197), the sizes 3.1 and 3.3, the white quad's half side 0.4 of the gold's, the quads facing the camera alike.
- The level-up's 500 places (`0x7680E8`) and the greed's position (`0x7BB620`) in each facing: the neck 38 to 41 units over his feet; the box's centre, 15 below it, within 1.5 units across and 1.5 along the line of sight of the centroid of his figure's places in all three facings; his head's and beard's places 6.5 units before the neck whichever way he faced.
- The billboards' depth test turned off by turning `0x761B00`'s `0x643430(1, 1)`, at its return `0x761B5B`, into `(1, 0)`, eight frames of the same cast before and eight after: the white cores a frame 2.4 with the test and 1.6 without it turned right, 23.9 and 32.8 turned left, 13.5 and 15.1 facing the camera; without the test his stars over his figure pale yellow with no white core.
- At 4134,2656 the leaves of the crown of a tree of a later row showed over his figure, faded about him, the cores under them dimmed to some 200 of 255; the pixels a frame of 250 or more in every channel about him were 2 or 3 turned right, with the test and without it, against 54 and 101 turned left.

The claims it bears: docs/re/effects.md, "The Dwarf's greed".

## The flashes of the variants 0, 6 and 8

**Seen** 2026-11-22 for #3081 in the running original under the driver of #448: the Seraphim's new game, the view at its closest, `zoom 0.5`, frames at set times after a probe's record; the probes, the items worn and the counts are in docs/re/fight.md, "The poison", "The rare effects" and "The undead that rise again".
- The variant 6 at a poison's strike, on the hero and on a goblin warrior of the size 25: at 0.03 s small bright green glints all over the figure, which swelled and climbed; a green rim about the whole outline at 0.13 s, a halo about the upper body at 0.27 and 0.37 s, near white where the glows crowded, a green cloud over the head at 0.45 s, nothing at 0.53 s.
  The body hid the glows behind it and stood dark within its halo.
  Of the 12,000 pixels that the hero's halo turned greener at 0.37 s, 7,000 held a green of 250 or more, its top climbing 93 pixels in 0.42 s; the goblin's halo covered 5,900 pixels and climbed 40.
  At 00:00 the ground was dark and the halo as bright as at 12:00, 12,900 pixels with 6,800 of them whole.
- The variant 0 in the critical hit's red, (255, 32, 32): sparks over the goblin's whole figure from 0.03 s, red at their rim and yellow-white where they crowded, staying where they were made as the goblin was knocked aside.
  A bright heap on the ground at 0.6 s, up again about the figure's middle at 0.9 and 1.4 s, smaller, a few at the feet at 2.4 s and none at 3.2 s; the objects ended 3.4 and 3.5 s after their making.
- The variant 0 in 842's red, (240, 64, 64), at an alpha of 38 and of 25 of 255: over the hero's own figure, as bright as the critical hit's of a whole alpha, the same red rim and yellow-white middle; a flash at every strike, the sparks of one still falling as the next was made.
- The stun of 862's burning light: three bursts beside the goblin's head and shoulders at 0.05, 0.22 and 0.40 s, each a white ball as it was made, which scattered into small pale blue sparks, fell, and were gone 1.2 s after the stun.
- The variant 8 at three magic skeletons 48 that died their last death in one frame: pale blue-white flames taller than a skeleton from 0.5 to 1.0 s after the death, gone at 1.6 s, a black scorch left under each and no corpse.
- Not seen: 846's white flash, the variant 9, the glows of the effects 62 and 31, and a rider's second flash at its mount.

The claims it bears: docs/re/effects.md, "The generic system's flashes" and "The burning light and the holy conversion"; docs/re/fight.md, "The rare effects".

## The type 56's dash figures

**Seen** 2026-12-04 for #4133 in the running original under the driver of #448: `load all-arts-vampiress` at 4133,2657 at 12:00 under the god mode, a type 56 of level 10 made hostile 8 cells west by the driver's `spawn`, dashing at her (docs/re/ai.md, "The other marks"); frames at the zoom 1.
- The 24 figures of a dash of four ticks made one streak, which fell and spread into a pink sheet on the ground, gone by 2.6 to 3 s.
- Its lone sparks were round, some 15 pixels across, red at their rims with a white middle.

The claims it bears: docs/re/effects.md, "The generic system's flashes".

## The Vampiress's dash figures counted

**Seen** 2026-12-04 for #4148: the original's frames of the Vampiress's 1028 of #4126 (docs/re/arts.md, "The Vampiress's": `load all-arts-vampiress` at 4133,2657 at 12:00, a goblin warrior 76 of level 1 spawned hostile at −2,+2, recorded running free at 1024 × 768) beside `opensacred-game`'s by `tools/game/arts.py capture` at 12:00 in a release build of #4148 and its frames before #4148.
The same box over her three figures at 0.35, 0.5, 0.8, 1.2 and 1.6 s after the order; a white pixel one whose every channel is 220 or more.

| Frames | White pixels | Red pixels |
|---|---|---|
| The original's | 3,209, 2,462, 1,618, 1,062, 228 | 3,793 to 1,916 |
| The game's of #4148 | 3,320, 2,794, 2,019, 1,430, 269 | 4,749 to 3,157 |
| The game's before | 918, 618, 267, 128, 25 | 6,107 to 4,032 |

- The game's figures of #4148 were as broad as the original's to the eye; its frames of the Daemon's 60 and the Dwarf's 55 so captured showed no change to the eye beside the original's.

The claims it bears: docs/re/effects.md, "The generic system's flashes".

## The thorns' light on a goblin

**Seen** 2026-11-05 for #2106 in the running original under the driver of #448: a goblin standing in the Wood Elf's thorns (848), frames beside `opensacred-game`'s of the same day.
- The goblin's legs and an arm were lit green by the plant's light, about the vine before it.

The claims it bears: docs/re/effects.md, "The systems' Direct3D lights".

## The twirls' swirl measured

**Seen** 2026-12-05 for #4281 in the running original under the driver of #448 and in `opensacred-game` beside it: both at 4133,2660 at the zoom 0.5, 37 made, frames 1.7 to 3.0 s after the order.
- The light each frame adds against its frame at 0.9 s, laid back onto the ground by the health ring's ellipse and the hero's legs left out, gave the mean of `sin 2φ`, `φ` the angle from the radius about the hero to the light's gradient, weighted by the gradient's square.
- The mean was +0.03 to +0.10 in the original's four frames and −0.01 to −0.06 in the game's.
- `PARTICLE_TWIRL02` as stored gave −0.13 and flipped top to bottom +0.13; rings of ten twirls drawn at random angles and offsets as the system draws them gave −0.05 to −0.12 and +0.06 to +0.13.
- The grown ring's twirls overlap, so the measure is an estimate.

The claims it bears: docs/re/effects.md, "The turns about the upright and the quads' sides".

## The hell disk at a goblin's neck

**Seen** 2026-11-05 for #1092 in the running original under the driver of #448, beside `opensacred-game`: the Daemon's 60 at the level 5 cast at a goblin.
- In both a whirling ring of lava at the goblin's neck in a bright orange glow, a curving trail of orange glows behind it.

The claims it bears: docs/re/effects.md, "The hell disk".

## The hell disk's shadow in #4090's frames

**Seen** 2026-12-03 for #4090 in the running original under the driver of #448: the Daemon of level 1, her 60 cast at a goblin two cells from her; frames at 2.0 and 2.8 s after the order.
- A dark-brown ring with a star in it lay on the ground some 1.5 cells from her toward the goblin: the disk's shadow, beside the goblin while the disk circled its head and under the disk on its way back.
- `opensacred-game`'s frames of the same day showed its disk striking the goblin at about 1.9 and 2.6 s after the order.

The claims it bears: docs/re/effects.md, "The hell disk".

## The hell disk's flight timed

**Seen** 2026-12-04 for #4090 in the running original under the driver of #448: `load all-arts-daemon` at 4133,2657 at 12:00 under the god mode, a goblin warrior 76 of level 1 spawned hostile at −2,+2, 124 units off, and left free, `arts make 60` on it; the objects' making `0x5FBA82`, the disk's flight `0x5A7DCD` and the strikes traced; frames by the wall clock; three runs.
- The casts' three objects 791 came at her place 0.03 to 0.05 s after the order, and the disk, the object 1005, at her place at 1.35 to 1.40 s.
- In one run the disk was 29 units from her at 1.47 s, 63 at 1.57 s, 104 at 1.68 s and at the goblin at 1.78 s, the goblin taking 27 at 1.54 s.
  It circled within some 20 units of the goblin, 21 to 40 units up, until its second strike killed it at 2.53 s, then flew back, 103 units from her at 2.64 s, 75 at 2.74, 46 at 2.85 and 16 at 2.97, and from 3.07 s stayed over her, some 111 units up from 3.19 s.
- In another run it struck at 1.59 and 2.59 s and was back over her by 3.27 s.
- The frames by day showed the disk just made at her shins at 1.4 s, a ring of lava in an orange glow over a faint dark-brown star on the ground.
  At 1.7, 2.0 and 2.4 s, while the disk circled the goblin's head, the dark-brown ring with a star in it lay on the ground beside the goblin toward her, where the goblin's own shadow falls.

The claims it bears: docs/re/effects.md, "The hell disk".

## The hell disk's ground beside the game's

**Seen** 2026-12-04 for #4090 by `tools/game/arts.py capture` of the Daemon's 60 in the running original and in `opensacred-game`: the save `all-arts-daemon` at 4133,2657 at 12:00 under the god mode, a goblin warrior 76 at −2,+2; the original's frames at 1.30 to 2.80 s after the order, the game's at 1.46 to 2.81 s at the details 2 and 1.
- In the original three things lay on the ground: the disk itself, flat at her shins as it was made and rising from there; its shadow, the three rings and the star dark and sharp to the pixel under the disk's place shifted by half its height, beside the goblin at 2.0 s and toward her at 2.8 s; and the style 22's twirls, a dim brown added that the day's frames did not show.
- In the game the same three: its disk flat at her feet in the lava's colours as it was made, rising from there, its shadow under it and the twirls.
- The game's first frame of a disk, or every frame while the game was paused then, drew its model white and in its rest pose, a pale grey star at her feet by day and a white one by night.
- At the game's highest detail its shadow was a soft dark blot wider than its rings' lines; at the medium detail it was as sharp as the original's.

The claims it bears: docs/re/effects.md, "The hell disk".

## The hell disk's speed probed

**Seen** 2026-12-05 for #4229 in the running original under the driver of #448: `load all-arts-daemon` at 4133,2657 at 12:00 under the god mode, `arts make 60` on a goblin warrior 76 held at −3,+3; `0x5A8543` probed at each of its moves.
- From its start its position went 247 to 250 frame units a second in three dimensions, and its world place 355 to 369 world units a second toward the goblin across the screen, part of its motion upward; then it circled the goblin's neck.

The claims it bears: docs/re/effects.md, "The hell disk".

## A creature's poison trap without its circle

**Seen** 2026-11-16 for #2746 in the running original under the driver of #448, beside `opensacred-game`: the Daemon's new game at the graveyard of her start (the sector about 55,38), where a creature of the type 34 throws its poison trap (1052) at the hero.
- The original's trap showed its green stain and smoke with no circle under them; the game's showed the turning circle too.

The claims it bears: docs/re/effects.md, "The traps' landings".

## The traps' landings' sizes measured

**Seen** 2026-12-03 for #4067 in the running original under the driver of #448, beside `opensacred-game`: the Dark Elf of level 1 with every art at level 1, at 4133,2657 at 12:00 under the god mode, a goblin warrior 76 of level 1 spawned hostile at −2,+2, each trap of level 1 made on it; frames at 1024 × 768 and the zoom 1 at fixed times after the order (1051 at 2.0 s, 1052 at 2.8 s).
- The pentagram's star of 1050 was 152 px across in both games.
- The confusion's circle was 232 × 114 px in the original and 367 × 193 px in the game; the poison's 188 × 100 px and 305 × 160 px: the game's about 1.6 times as wide.

The claims it bears: docs/re/effects.md, "The traps' landings".

## The traps' landings beside the game's

**Seen** 2026-11-05 for #1092 in the running original under the driver of #448, beside `opensacred-game`: the Dark Elf's traps 1050, 1051 and 1052 at the level 5 by goblins.
- In both the poison's green stain over its turning circle in green smoke, the confusion's turquoise rune circle with its small purple one, and the pentagram's bluish ring and star of sparks drawing themselves.

The claims it bears: docs/re/effects.md, "The traps' landings".

## The guard's fire's flight probed

**Seen** 2026-12-05 for #4229 in the running original under the driver of #448: `load all-arts-daemon` at 4133,2657 at 12:00 under the god mode, the Daemon taught the guard's spell 70 by `arts learn 70`, `arts make 70` on a goblin warrior 76 held some four cells off at 4129,2661; `0x5A8543` probed at each move.
- After its charge 1164's position went 4.17 frame units a frame of 16.7 ms, 250 a second in three dimensions, and its world place 6.0 to 6.4 world units a frame, about 375 a second across the screen (150 world units in 0.4 s), its height falling from 65 to 47.7 toward the goblin's neck.
- The Daemon taught 910's spell 50 made her fire, which charged at her hand, but its system stayed at the bone's place after the charge and never flew, its world place her own.

The claims it bears: docs/re/effects.md, "The homing fires".

## The Daemon's fire stopped at its charge's end

**Seen** 2026-12-08 for #4652 in the running original under the driver of #448: `load all-arts-daemon` (the Daemon at 352,1722 at 08:03) under the god mode, the spell 50 taught by `arts learn 50`, a goblin warrior 76 of level 1 spawned hostile and immortal at −4,+4 and held by the driver's `hold`, `arts make 50` on it four times, each with probes added to the last's.
- The probes: the charge's end (`0x7A6C31`), the homing flight's branch (`0x5A7DCD`, its target and flags), the target's stamp's test (`0x5A7E30`), the cell test before the step (`0x5A7DB1`), the hit (`0x5AF3AE`), the flight's two setters of the bit 2 (`0x5A8029`, `0x5A8495`), the first step's place (`0x5A848B`) and the run's stop (`0x7A6C55`).
- Each cast's charge ended and in the next frame the flight's branch ran once, its target the goblin, its flags `0x10001`, the stamp matching; it never ran again.
- The second cast: the run's stop came in that same frame, and neither the hit nor the cell test before the step was reached.
- The third: the stop's bit came from the setter after the step's cell test (`0x5A8495`), the object's `+0x48` 3; the other setter and the aim at the target (`0x5A7F25`) were not reached.
- The fourth: at the charge's end the system's origin was (−34292.9, 57997.9, 0) and its position (−30.1, −14.9, 41.0); its first step's position (−38.1, −12.5, 41.0) went to the place (−52, 28) for the cell test, and the stop came in that frame.

The claims it bears: docs/re/effects.md, "The homing fires" and "The Vampiress's casts"; docs/re/arts.md, "The creatures' own spells".

## The whirlwind and the fire bolt beside the game's

**Seen** 2026-11-05 for #1092 in the running original under the driver of #448, beside `opensacred-game`: the Mage's whirlwinds at her start; the fire bolt of the spell 52 taught to the Mage in the original, Sharifo's in the game.
- In both the whirlwinds' dark green dust about her and along their way, gone where a tree stopped them.
- The fire bolt's teal and white glow at the caster's hand and at its target, alike in size and colour.

The claims it bears: docs/re/effects.md, "The whirlwind and the fire bolt".

## The fire bolt taught to the Mage, not sent

**Seen** 2026-11-22 for #3443 in the running original under the driver of #448: the Mage taught the spell 52 by the driver at the levels 1 and 6, the spell selected and made by a right click on a goblin four cells away.
- The Mage turned to the goblin but sent no bolt, three times, where the spell 5 selected so was made at once.

The claims it bears: docs/re/effects.md, "The whirlwind and the fire bolt".

## The fire bolt stopped by the firs

**Seen** 2026-11-23 for #3492 in the running original under the driver of #448: at the Mage's start, the spell 52 taught by the driver, selected and made by a right click on a goblin with firs between them.
- The order sent the bolt: the glow at the caster's hand and the ball flying toward the firs, and the goblin struck by nothing.
- In the open the bolts struck.

The claims it bears: docs/re/effects.md, "The whirlwind and the fire bolt".

## The fire bolt's end probed

**Seen** 2026-12-08 for #4652 in the running original under the driver of #448: `load all-arts-mage` (the Mage at 3289,2503 at 08:18) under the god mode, the spell 52 taught by `arts learn 52`, a goblin warrior 76 of level 1 spawned hostile and immortal at +3,−3 in the open and held by the driver's `hold`, `arts make 52` on it; the bolt's run probed on its end's path (`0x7AAACC`, which only its word `+0x74` bit 2 reaches) and after its burst (`0x7AAB46`).
- The bolt struck the goblin, and in the frame of the strike the end's path ran once and its burst returned; neither ran again.

The claims it bears: docs/re/effects.md, "The whirlwind and the fire bolt".

## The ice splinters beside the game's

**Seen** 2026-11-05 for #1092 in the running original under the driver of #448, beside `opensacred-game`: the Mage's splinters of the level 5 cast at a goblin.
- In both a cluster of white icicles and pale rings, alike in size and colour, flying to the goblin, and their sparks at their end.

The claims it bears: docs/re/effects.md, "The ice splinters".

## The bubble beside the game's

**Seen** 2026-11-05 for #1092 in the running original under the driver of #448, beside `opensacred-game`: the Wood Elf's bubble of the level 5 cast at a goblin.
- In both an orange ball of vines and green leaves, alike in size, flying from her hand.
- The original's arrow struck the goblin before it reached the bubble; in the game her arrow burst it over a chasm, its green puff and the ring spreading on the chasm's floor.

The claims it bears: docs/re/effects.md, "The bubble".

## The bubble's shadow

**Seen** 2026-12-05 for #4220 and #4245 by `tools/game/arts.py` in the running original and in `opensacred-game`: the Wood Elf's all-arts save at 4133,2657 at 12:00 under the god mode, a goblin warrior 76 of level 1 spawned hostile and immortal at −2,+2, the art at its level 1 ordered on it, frames 0.2 to 6.0 s after the order.
- The original's bush laid its dark shadow on the ground beside it in every frame it stood.
- The game's at its highest detail showed none to be seen in any frame, its branches' shadow a faint haze; at the medium detail its branches' shadow lay sharp on the ground beside the bush.

The claims it bears: docs/re/effects.md, "The bubble".

## The soulcatcher and the souls beside the game's

**Seen** 2026-11-05 for #1092 in the running original under the driver of #448, beside `opensacred-game`: the Dark Elf's soulcatcher of the level 5, goblins killed by him under it.
- In both a gold vortex over his head, alike in its place, its colour and its spiral, the game's a little smaller.
- In both a goblin's figure in pale green sparks streaming up and to the Dark Elf, its sparks vanishing at his soulcatcher.

The claims it bears: docs/re/effects.md, "The soulcatcher" and "The souls".

## A goblin's soul traced with and without the soulcatcher

**Seen** 2026-11-05 for #1092 in the running original under the driver of #448: goblins killed by the Dark Elf, the 780's start `0x76CD50` traced.
- A goblin killed without his soulcatcher started no 780, one killed with it one.

The claims it bears: docs/re/effects.md, "The soulcatcher".

## The spikes beside the game's

**Seen** 2026-11-05 for #1092 in the running original under the driver of #448, beside `opensacred-game`: Anducar's demon casting its rings at the Mage.
- In both a field of dark red spikes with glowing tips about the Mage, the game's a little shorter and thinner.
- In the game alone, the demon prince 250's fan, its smaller spikes' tips orange, along his line to the Mage.

The claims it bears: docs/re/effects.md, "The spikes".

## The Kernland's stargate beside the game's

**Seen** 2026-11-05 for #1092 in the running original under the driver of #448, beside `opensacred-game`: the Kernland's waypoint (2642, 3057, `OMO-1Wegpunkte_Kernland`).
- In both a window of a sector's map inside the stone arch, a violet and blue whirl about it, alike in size and colour.

The claims it bears: docs/re/effects.md, "The stargates".

## The stargate's states probed

**Seen** 2026-12-08 for #4652 in the running original under the driver of #448: `load all-arts-mage`, the hero put at 2645,3060 by `cell` and walked onto the Kernland's waypoint at 2642,3057, which ran its waypoint's function and made the gate; the switch's call at the head of the gate's draw (`0x7807A5`) probed with the state object's cached bits (`[ecx+4]`).
- At each of the window's draws the cached bits were `0x3E17`, the alpha test's `0x4000` not among them.

The claims it bears: docs/re/effects.md, "The stargates".

## The dwarves' magic beside the game's

**Seen** 2026-11-05 for #1092 in the running original under the driver of #448, beside `opensacred-game`: 4510, 915 in the dark elves' cave (70,14).
- In both the blue stars twinkling over the blue crystal lamps, alike in size, colour and count.

The claims it bears: docs/re/effects.md, "The dwarves' magic".

## The flamethrower's axis probed

**Seen** 2026-12-04 for #4098 in the running original under the driver of #448: the save `all-arts-dwarf` with the cannon 1700 worn, at 4133,2657 at 12:00 under the god mode, a goblin warrior 76 of level 1 spawned at −2,+2, straight along the models' frame's −x from him, `arts make 1085` on it; the system's run `0x7B35F0` probed each frame for its clock, its position and its matrix's rows; times from the order.
- Its first run came 1.29 s after the order, its position 42 to 44 units over the ground.
- The `x` row of its matrix, the axis along which each flame is born, pointed 7° from the goblin away from the viewer then, and swung on with the muzzle's bone as his clip ran: about 0° at 1.45 s, 32° toward the viewer at 1.92 s, 0° at 2.30 s, 48° away from the viewer at 2.80 s and 53° at 2.99 s, 0° at 3.65 s and 35° toward the viewer at 4.17 s.
  Its upward part was 0.05 to 0.12: a sweep of some 85° to and fro over about 2.2 s.
- The frames: at 2.0 s the stream ran straight at the goblin, at 2.8 s it bent up and away to the screen's upper left from a white-yellow blaze on the goblin.

The claims it bears: docs/re/effects.md, "The Dwarf's guns' fires".

## The burning light and the halo beside the game's

**Seen** 2026-11-06 for #1092 in the running original under the driver of #448, beside `opensacred-game`: the Seraphim's irritation (18) and conversion (19) on a goblin.
- In both the irritation's bursts of white and pale blue sparks about the goblin, and the conversion's white halo over its head, alike, the game's halo a little bluer.

The claims it bears: docs/re/effects.md, "The burning light and the holy conversion".

## The teleport's rings

**Seen** 2026-11-22 for #3443 in the running original under the driver of #448: the Mage taught the spell 1 by the driver, selected and made by a right click on the ground four cells away; frames at 1024 × 768.
- The two rings opened as arcs, closed into rings and rose into cylinders at the Mage's feet and at the arrival, white and blue.
- The stars were a few pixels each and the rings saturated to white where they crowded, so that no star's turn could be told.

The claims it bears: docs/re/effects.md, "The teleport".

## The teleport's two pillars

**Seen** 2026-12-03 for #4079 in the running original under the driver of #448: the Mage of level 1 with every art at level 1, at 4133,2657 at 12:00 under the god mode, a goblin warrior 76 of level 1 spawned hostile at −2,+2, `arts make 1` of level 1; frames at fixed times after the order.
- Two pillars stood after its jump at about 3.17 s after the order, the old one standing until between 4 and 6 s.

The claims it bears: docs/re/effects.md, "The teleport".

## The Vampiress's casts beside the game's

**Seen** 2026-11-06 for #1092 in the running original under the driver of #448, beside `opensacred-game`: the Vampiress's change (1022).
- In both her change's ribbons alike: chains of magenta glows with bright heads rising over her head and sweeping about her, turning orange, with golden stars among them.

The claims it bears: docs/re/effects.md, "The Vampiress's casts".

## The Vampiress's change at 2.8 s

**Seen** 2026-12-05 for #4222 by `tools/game/arts.py` in the running original and in `opensacred-game`: the Vampiress's all-arts save at 4133,2657 at 12:00 under the god mode, a goblin warrior 76 of level 1 spawned hostile and immortal at −2,+2, 1022 at its level 1 ordered on it, frames 0.2 to 6.0 s after the order.
- At 2.8 s the original's ring about her held a low smoke of grey-white and orange, her figure seen through it, and the game's a bright white glow standing over her whole figure.

The claims it bears: docs/re/effects.md, "The Vampiress's casts".

## The Vampiress's change every 0.2 s

**Seen** 2026-12-05 for #4249 in the running original under the driver of #448 and in `opensacred-game`: the setup of "The Vampiress's change at 2.8 s", frames every 0.2 s from 2.0 to 3.2 s and at 4.0 s after the order.
- The game's white disc stood over her figure at 2.6 and 2.8 s alone; the frames before and after them were alike in both, the ribbons among them.

The claims it bears: docs/re/effects.md, "The Vampiress's casts".

## The offsets' frames probed

**Seen** 2026-12-05 for #4224 in the running original under the driver of #448: the Mage's all-arts save at 4133,2657 at 12:00 under the god mode, a hostile goblin warrior 76 of level 1 spawned at −2,+2 or −3,+3 and held by the driver's `hold`.
- The purgatory (23) made at her place went from (221826, 142616) to (221790, 142651) in 0.832 s toward the goblin at her lower left, 60.4 world units a second along the screen's horizontal (`0x5A79D0` probed at each frame).
- The ice splinters (34) on the goblin took the line to it as (−82.09, 0) in the frame, the goblin 124.5 world units off along the screen's horizontal, and their four directions (−0.983, 0.182), (−1, 0), (−0.983, −0.182) and (−0.934, −0.357) (`0x525A78`, `0x525B3A` and `0x525B62` probed).
- The Daemon's 1103 (in 1100's form) on the goblin took its line as (−83.03, 0, 0.19) in the frame (`0x51AF7E` probed).
- Her breath 1102 (in 1098's form) laid its wall's lines at one frame position along its way and each tick 30 to 34 farther along the frame's second axis, the first 32.8 of it, 31.5 world units along each of the world's x and y (`0x5B3E39` probed).

The claims it bears: docs/re/effects.md, "The frames of the offsets about a point".

## The flights' speeds in the frame probed

**Seen** 2026-12-05 for #4229 in the running original under the driver of #448: the all-arts saves at 4133,2657 at 12:00 under the god mode, a hostile goblin warrior 76 of level 1 held by the driver's `hold`; each object's frame position and world place probed at each of its moves, the setups in the entries of each object.
Every flight went its speed in the frame in three dimensions, and its world place followed by 1.516 world units a frame unit across the screen and 1.356 up or down it.
The speeds: the souls' 148 to 150, the hell disk's 247 to 250 (355 to 369 world units a second across the screen), the guard's fire 70's 250 (375 across), the breath's 149 at its start (226 across, 199 down) and the arrows' 600 (910 across).

The claims it bears: docs/re/effects.md, "The frames of the offsets about a point".

## The dome and the skull turned beside the game's

**Seen** 2026-12-05 for #4287 and #4288 in the running original under the driver of #448, beside `opensacred-game` through its remote control: the all-arts saves at 4133,2657 at 12:00, the zoom 1; the Dwarf's burrowing and the Vampiress's 1033 in her night form of the level 1 on a goblin held at −2,+2.
- The original's dome, its clock probed at its draw (`0x7B99D0`, `+0x20A0`) at 1.52, 1.92, 2.34, 2.77 and 3.15, showed the outline of the file's model mirrored in `y` and turned by `0x653790` of the clock, its upper edge within 1.9 to 6.4 pixels on the mean of the outline so computed and 6.1 to 9.6 of the outline turned an eighth less or not mirrored.
- The game's dome, its model's rotation read through the remote protocol at 1.46, 1.47 and 1.49, showed the outline turned an eighth less, within 6.7 to 7.5 pixels against 9.2 to 9.6 of the original's, a hexagon where the original's at 1.52 had some ten corners.
- The skull's heading, probed at its draw (`0x7A6040`, `+0x38`), went from (−0.06, 0.00, 1.00) to (−0.99, 0.00, 0.12) over its first 0.4 s and on down to (−0.95, 0.00, −0.32), so that it flew to the screen's left, its face to the left showing its eye's hollow and its jaw.
- At the same heading, its turn −1.556, the game's skull showed the thin red crescent of its crown's side, as the model turned by `skull_turn` alone shows it.

The claims it bears: docs/re/effects.md, "The turns about the upright and the quads' sides"; docs/re/effects.md, "The flying skull".

## The icebergs' turns beside the game's

**Seen** 2026-12-05 for #4294 in the running original under the driver of #448, beside `opensacred-game` at `1b02d1d8` by its remote protocol: the Mage's all-arts save at 4133,2660 at 12:00 under the god mode, the zoom 1, her ring of frost 35 made on herself and both worlds paused 4.5 s after the order; the original's eight icebergs' turns `+0x20AC` written by a second Frida session, the game's models' rotations by the remote protocol.
With every iceberg at the frame's turn 0, π/4 and π/2 in the original and the game's turned by Bevy's `k·π/8` for `k` from 0 to 15, the two front icebergs, whose silhouettes match best, matched the original's best at `k` 2, 4 and 6 for the three turns, the frame's angle and an eighth more (an intersection over union of 0.71 to 0.81), and less at `k` 0, 2 and 4 (0.57 to 0.74).
The Dwarf's mine (his 56, the same setup at the zoom 0.5, its system moved off him), a squat dome whose button lies on its upright, showed too little of its turn to tell.

The claims it bears: docs/re/effects.md, "The turns about the upright and the quads' sides".

## The Daemon's blast beside the game's

**Seen** 2026-11-05 for #1092 in the running original under the driver of #448, beside `opensacred-game`: the Daemon's charge 1091 at the level 10 in her form 1094 by a goblin.
In both a white fountain of sparks and pale twirls on the ground about the Daemon where her charge landed.

The claims it bears: docs/re/effects.md, "The Daemon's blast".

## The holy light beside the game's

**Seen** 2026-11-04 for #1092 in the running original under the driver of #448, beside `opensacred-game`'s frames: the Seraphim's new game in the chapel of 50,39, her spell 15 at the level 5 on a goblin.
In both a soft white column rising out of the frame with sparks climbing it, over a cyan glow and the turning symbol, alike in breadth, both narrowing as they faded.

The claims it bears: docs/re/effects.md, "The holy light".

## The blades of light beside the game's

**Seen** 2026-11-04 for #1092 in the running original under the driver of #448, beside `opensacred-game`'s frames: the Seraphim's new game in the chapel of 50,39, her spell 17 at the level 5.
In both the ring and the two spirals rising about her as stacked rings of blue dots, alike in size; their bright pixels' mean (163, 169, 225) in the original's frames and (139, 148, 215) in the game's.

The claims it bears: docs/re/effects.md, "The blades of light".

## The lightning beside the game's

**Seen** 2026-11-04 for #1092 in the running original under the driver of #448, beside `opensacred-game`'s frames: the Seraphim's new game in the chapel of 50,39, her spell 13 at the level 5 on a goblin.
In both three slanting blue zigzags rising out of the frame from the goblin, a white flash at their foot and a shower of blue-white sparks after.

The claims it bears: docs/re/effects.md, "The lightning".

## The lightning timed beside the game's

**Seen** 2026-12-04 for #4086 and #4118 by `tools/game/arts.py capture` (#4119's time base) in the running original and in `opensacred-game`: the Seraphim of `all-arts-seraphim` at 4133,2657 by day, a goblin warrior 76 of level 1 at −2,+2 held, `arts make 13` on it; frames at 1.4, 2.0, 2.2, 2.4, 2.6, 2.8, 3.0 and 3.4 s after the order.
The original's bolts at 2.2 s and none at 2.0 s, its action's sub-state 4 polled at 2.11 s; the game's bolts at 2.0 s.
The shower about the goblin in both from 2.4 to 3.0 s, gone in both by 3.4 s.
The original's goblin kept its health and the game's died, so that their deaths were not compared.

The claims it bears: docs/re/effects.md, "The lightning".

## The light beside the game's

**Seen** 2026-11-04 for #1092 in the running original under the driver of #448, beside `opensacred-game`'s frames: the Seraphim's new game in the chapel of 50,39, her spell 20 at the level 5 on herself.
In both a pale blue-white glow about her head and raised arms, alike in size.

The claims it bears: docs/re/effects.md, "The light".

## The fire skin beside the game's

**Seen** 2026-11-04 for #1092 in the running original under the driver of #448, beside `opensacred-game`'s frames: the Mage's new game, her spell 24 at the level 5 on herself.
In both flames rising about her feet over an orange glow, alike in size.

The claims it bears: docs/re/effects.md, "The fire skin".

## The skin of lava beside the game's

**Seen** 2026-11-05 for #2042 in the running original under the driver of #448, beside `opensacred-game`: the Mage's start, her spell 24 at the level 10.
In both the Mage orange all over under her flames, her hood with her; her staff not told apart under the flames in front of it.

The claims it bears: docs/re/effects.md, "The fire skin".

## The overlays on the Mage's staff

**Seen** 2026-12-03 for #4078 in the running original under the driver of #448, beside `opensacred-game`: the comparison of every combat art, the Mage of level 1 by day.
The original's staff orange-red under the fire skin 24, blue-silver under the quickening 27, and under the water form 4 gone with the body but for its shadow and a faint tip; the game's staff black under 24.
The game's lava looked the brighter of the two, its pulse of the same grey (not measured apart from the flames in front of it).

The claims it bears: docs/re/effects.md, "The fire skin"; docs/re/effects.md, "The light strikes".

## The gust at the Mage's start

**Seen** 2026-11-04 for #1092 in the running original under the driver of #448, beside `opensacred-game`'s frames: the Mage's new game, her spell 28 on herself at the start, on grass; a probe at `0x788D9B`.
The colour handed to the start was `0xFF304010`.
In both a dark green swirl of dust widening and rising about her.

The claims it bears: docs/re/effects.md, "The gust".

## The battle fog at the Dark Elf's start

**Seen** 2026-11-04 for #1092 in the running original under the driver of #448, beside `opensacred-game`'s frames: the Dark Elf's new game, her trap 1053 at the level 5 on a goblin; a probe at `0x770A02`.
Four starts at the trap's landing, each of the variant (`+0x3C`) 0, the level 5 and the factor 1.
In both grey fog billowing up over the trap's cells, alike in size and colour.

The claims it bears: docs/re/effects.md, "The battle fog".

## The banishing circle's runes beside the game's

**Seen** 2026-11-04 for #1092 in the running original under the driver of #448, beside `opensacred-game`'s frames: the Mage's new game, her spell 16 at the level 5.
In both glowing red runes on the ground about her with an orange bar of light rising from each, alike in place and size.

The claims it bears: docs/re/effects.md, "The banishing circle's runes".

## The fire spiral reaching a goblin

**Seen** 2026-12-05 for #4217 in the running original under the driver of #448, beside `opensacred-game`'s frames: the Mage at 4133,2657 by noon, a goblin held at −2,+2, the fire spiral made.
At 1.2 and 1.5 s after the order the original's fire spread to the goblin on her left, which it struck at 1.06 s; the game's stayed a round blob about her, not reaching the goblin.

The claims it bears: docs/re/effects.md, "The fire spiral".

## The fire spiral beside the game's

**Seen** 2026-11-04 for #1092 in the running original under the driver of #448, beside `opensacred-game`'s frames: the Mage's new game, her spell 11 at the level 5.
In both the five flames' fires merged into a white-hot blob about her at first, then a ring of fire about her as they spread, alike in size.

The claims it bears: docs/re/effects.md, "The fire spiral".

## The purgatory beside the game's

**Seen** 2026-11-04 for #1092 in the running original under the driver of #448, beside `opensacred-game`'s frames: the Mage's new game, her spell 23 at the level 5 at a goblin.
In both a golden column of light rising out of the frame from a fire, alike in breadth and place, as it went from the goblin to the Mage.
In the original the Mage showed inside the fire where it stood on her, as if drawn over its flames; in the game its flames in front of her covered her.

The claims it bears: docs/re/effects.md, "The purgatory".

## The hail of meteors beside the game's

**Seen** 2026-11-04 for #1092 in the running original under the driver of #448, beside `opensacred-game`'s frames: the Mage's new game, her spell 26 at the level 5 at a goblin, by day.
In both streaks of fire falling from the upper left onto the goblin, alike in slant and length, and dark craters left on the ground.
The original's smoke lay over the place as a light grey haze; the game's showed darker.

The claims it bears: docs/re/effects.md, "The hail of meteors".

## The meteors' heads timed beside the game's

**Seen** 2026-12-05 for #4217 in the running original under the driver of #448 and in `opensacred-game`: the Mage at 4133,2657 by noon, the spell of level 1 at a goblin, three meteors; frames every 0.1 s from 1.3 to 2.8 s after the order.
The rock's red head at the foot of the fire's streak as a meteor fell in both, the original's at 1.90 to 2.20 s and the game's at 1.91 and 2.40 s; the meteors' waits of up to 0.8 s are rolled in each game (**estimate**).
The original's falling streaks showed in these frames as strings of separate puffs, the game's as one even streak.

The claims it bears: docs/re/effects.md, "The hail of meteors".

## The ring of frost beside the game's

**Seen** 2026-11-04 for #1092 in the running original under the driver of #448, beside `opensacred-game`'s frames: the Mage's new game, her spell 35 at the level 5, by day.
In both white strikes of light flickering down at the objects' places, then white icebergs standing there over a glow, alike in size and place.

The claims it bears: docs/re/effects.md, "The ring of frost".

## The ring of frost's icebergs lit

**Seen** 2026-11-23 for #3169 and #3601 in the running original under the driver of #448: the Mage of level 1 at her start, 3292,2508, at 12:00, 35 of the level 1 by `arts make` on herself, six frames 0.5 s apart.
Four icebergs about her, tall white spires lit near white on their faces toward the upper left and pale blue-grey in their folds, with white sparks about their feet.

The claims it bears: docs/re/effects.md, "The ring of frost".

## The chain lightning beside the game's

**Seen** 2026-11-04 for #1092 in the running original under the driver of #448, beside `opensacred-game`'s frames: the Mage's new game, her spell 33 at the level 5 at two goblins on open ground, by day.
In both a thin bright bolt from her hand to the goblin between a glow at her hand and a bright glow and sparks at the goblin, alike in place and size.

The claims it bears: docs/re/effects.md, "The chain lightning".

## The lost souls beside the game's

**Seen** 2026-11-04 for #1092 in the running original under the driver of #448, beside `opensacred-game`'s frames: the Wood Elf's new game, her spell 41 at the level 5 by two goblins, by day.
In both green balls of light trailing green dots, alike in colour and size, rising from her in a fan and curving about as their headings turned.

The claims it bears: docs/re/effects.md, "The lost souls".

## The lost souls' flight probed

**Seen** 2026-12-05 for #4229 in the running original under the driver of #448: `load all-arts-wood-elf` at 4133,2657 at 12:00 under the god mode, `arts make 41` on herself, once with a goblin warrior 76 held at −3,+3 and once with none; `0x5A8543` probed, after the homing's `0x5AA330`, at each move of each soul.
- Each soul's position went 148.4 to 149.9 frame units a second in three dimensions, and a soul near the ground about 143 a second in the frame's plane, 205 to 218 world units a second.
- With none to home on, the aims of a soul's runs spread over 98.8 along the frame's first axis and 100.7 along its second, their height fixed at 58.82, her neck's.

The claims it bears: docs/re/effects.md, "The lost souls".

## The choir at the Daemon's start

**Seen** 2026-11-04 for #1092 in the running original under the driver of #448, beside `opensacred-game`'s frames: the Daemon's new game, her spell 66 at the level 5 on two goblins, by day.
The original's frames showed its strikes on the goblins, 37 a second, but its dark look hard to tell among the lilac lights behind them (#2063); the game's showed the shadow under each goblin.

The claims it bears: docs/re/effects.md, "The choir".

## The choir's disc beside the game's

**Seen** 2026-12-05 for #4221 by `tools/game/arts.py capture` in the running original and in `opensacred-game`: `load all-arts-daemon` at 12:00, the spell 66 at the level 1 on a goblin warrior held two cells off, frames from 0.2 to 6.0 s; at 4133,2657 and at 4133,2660, by `cell 4132,2659` and `go +1,+1`.
The dark disc under the goblin showed in part by 1.4 s and whole by 2.0 s in both games, alike in size and darkness, its summed darkening within a few per cent.

The claims it bears: docs/re/effects.md, "The choir".

## The magic bars at the Daemon's start

**Seen** 2026-11-04 for #1964 and #2063 in the running original under the driver of #448, beside `opensacred-game`'s frames: the Daemon's new game by day, `cell-info` about her cell 352,1722.
The row of lilac lights along the south-west edge of her starting platform was eleven objects 854, one a cell from 344,1727 to 354,1727.
The game's frames showed the same row, alike in place, height and colour.

The claims it bears: docs/re/effects.md, "The magic prison".

## The bubble prison at the Daemon's captive

**Seen** 2026-11-16 for #2750 in the running original under the driver of #448, beside `opensacred-game`'s frames: the Daemon's new game, the captive Seraphim of quest 209 about 3782,99 in the sector 58,1.
Her tree made the object 853 at its start about her; the death of her guard `res:17435` removed it.
In both the violet column about her, its glow on the ground, and its last ring rising out of it and starting again.

The claims it bears: docs/re/effects.md, "The bubble prison".

## The fear beside the game's

**Seen** 2026-11-04 for #1092 in the running original under the driver of #448, beside `opensacred-game`'s frames: the Daemon's new game, her spell 67 at the level 5 by two goblins, by day.
In both five tall golden columns of light about her, each over an orange glow, with golden rings spreading from their feet over and over, alike in place, size and colour.

The claims it bears: docs/re/effects.md, "The fear".

## The scripts' Pong at its court

**Seen** 2026-11-04 for #2008 in the running original under the driver of #448: the Daemon's new game, the hero at (5398, 5147) and (5406, 5165); the experience traced at `0x549520`.
The two bats showed as lilac boxes about four cells long across the court's ends and the ball as a blue-white glow between them, the court's walls about it.
With the hero standing still behind her bat, it returned five balls in 150 s, each of 100 experience, the others passing it.

The claims it bears: docs/re/effects.md, "The scripts' Pong".

## The big demon's summoning at its lair

**Seen** 2026-11-04 for #2006 in the running original under the driver of #448, beside `opensacred-game`'s frames at the same cell and times: the Daemon's new game, the hero at (6063, 2513), the lair's script run.
A circle and a five-pointed star of orange glows on the ground about the lair's middle, each moving end white-hot, the circle drawn clockwise on the screen, all gone about 10 s after the script; the star's point toward the viewer and a side across the screen below its middle.
The game's alike in size, colours, the circle's way and time and the moving ends.

The claims it bears: docs/re/effects.md, "The big demon's summoning".

## The emerging glow of quest 74's demon

**Seen** 2026-11-22 for #3074 in the running original under the driver of #448: the Seraphim's new game, `god on`, the hero at 6059,2509, the fill's undead about it killed until none rose, `script HornTot74`, which made the big demon 53 at 6063,2514; probes at `0x44ADA7` of the object, its `+0x68` and its `+0x6C`, and at `0x44ADD7`; frames at about 0.1, 0.5, 1.5, 2.5, 3.2, 3.5, 4.5, 6, 7.5 and 8.5 s; three runs, two with the clock set to 12:00 and one to 00:00.
- The level was stepped at the object's updates, one every 0.100 s or 0.117 s (77 steps in 499 draws), up by 0.030 or 0.035 and down by 0.020 or 0.0233; the phase became 1 at 3.37 s and at 3.43 s after the first draw, and the last draw came at 8.41 s and at 8.43 s.
- The model's pass (`0x44ADD7`) was reached in no frame of the phase 0 and once in every frame of the phase 1.
- In the phase 0 the figure was a flat grey through which the ground showed, brighter in steps where its parts overlapped: at a level of 0.44 the most pixels brighter than the frame before by 112 in each channel (3,634), a second group by 224 (466); at 0.96 one white silhouette.
- In the phase 1 the white silhouette at 1.0 gave way to the body in its own colours under a pale wash at 0.49 and nearly its own colours at 0.19.
- Paused (`pause on`) at levels of 0.59 and 0.60, the level stood for 2.2 s while the draws went on.
- The ground there was as dark at 12:00 as at 00:00 (a patch's mean (13.4, 13.1, 11.5)).

The claims it bears: docs/re/effects.md, "The emerging glow".

## The blood fountain at the wolves' deaths

**Seen** 2026-11-04 for #1964 in the running original under the driver of #448: the Daemon's game, its options' "Display of violence" ticked for the check and unticked after it; wolves 588 killed by the driver, the maker `0x4E87E0` and the system's start traced.
The wolves made the 908 at a few of their deaths.
The option also left blood on the ground under the dead and the struck: the dead's puddle 907 and scattered drops, which the frames' clutter of corpses kept from comparing with the fountain's drops.

The claims it bears: docs/re/effects.md, "The blood fountain".

## The big demon's death at 3250,2500

**Seen** 2026-11-11 for #2537 in the running original under the driver of #448, beside `opensacred-game`'s frames of the same death: a big demon 53 killed by `kill` at 3250,2500.
A white glow at its body and orange writhing rays rising from it one after another; the game's alike in the glow and the rays.

The claims it bears: docs/re/effects.md, "The big demons' death".

## The butterflies of a barrel

**Seen** 2026-11-21 for #3023 in the running original under the driver of #448: the Seraphim, `script Fass_gesoffen2203` run, frames every 0.6 s.
Blue butterflies by her head, gone between 74.6 and 75.7 s after the call.
They had been seen for #2889 on 2026-11-19 as well.

The claims it bears: docs/re/effects.md, "The butterflies over a head".

## The blood splashes about the struck

**Seen** 2026-11-17 for #2773 and #2776: a frame of the original sent by the maintainer, and a run of the original under its driver beside `opensacred-game`: the Seraphim's start, a goblin of the type 76 beside her, the zoom 1; `0x76B060` and `0x7A5C30` traced.
- The maintainer's frame showed small red blobs scattered on the floor about a wounded soldier.
- Each blow that bled started its splashes 0.43 s after it, a miss none; they fell about the struck one's feet, the hero's own too.
- Flat red blobs, their pixels' mean colour (157, 8, 6) on the grey floor, a blob 7 pixels wide and 3 high at the median, a system's blobs within about ± 45 by ± 20 pixels.
- The game's blobs as flat, their mean (155, 9, 7), 6 pixels wide at the median, falling as soon after the blow (its bleed's 0.425 s), under the hero as under the goblin; their width to their height 1.59 against the original's 1.86 over a frame.

The claims it bears: docs/re/effects.md, "The blood splashes".

## The lava dragon's fire at 12,74

**Seen** 2026-11-05 for #1964 in the running original under the driver of #448: the Daemon's game at the sector 12,74.
Its lava dragon breathed at the Daemon beside its mouth, a white-hot jet from the mouth along its heading and white flames standing under it, as the game's did.
The dragon 52 by the start had kept its AI's state 0 by the Daemon, struck too, and walked off.

The claims it bears: docs/re/effects.md, "The dragons' fire".

## The spit's landings probed

**Seen** 2026-12-05 for #4229 in the running original under the driver of #448: `load all-arts-seraphim` at 4133,2657 at 12:00 under the god mode, a giant spider 55 of level 10 spawned hostile at +5,−5; `0x4E5C24` probed at each spit's making and `0x5A7145` at each move of its arc.
Six spits, their facings world vectors toward her such as (−269, 268) and (−262, 17), their ends 302.8 to 398.1 frame units off.
Each landed within 1 to 2 % of its end put on the ground through the frame and within 0.1° of its angle, the arc's share ending at 1.007 to 1.016.
One landed 476.3 world units off at 173.25°, where the frame puts its end at 470.8 and 173.15°, and a way laid in the world's frame at 492.8 and 176.29°.

The claims it bears: docs/re/effects.md, "The creatures' spit".

## The lava bursts at 12,74

**Seen** 2026-11-05 for #1964 in the running original under the driver of #448, beside `opensacred-game`: the Daemon's game at the sector 12,74; the bursts traced at `0x79F160`.
Bursts every few seconds, and small flames standing on the lava and on the rock about it.
The game's rocks of lava arced out of the pool with their glows and trails about once a second, small fires on the lava where they left and on the rock where they landed.

The claims it bears: docs/re/effects.md, "The lava bursts".

## The dryad ghosts' dummies at 16,79

**Seen** 2026-11-22 for #3161 and #3443 in the running original under the driver of #448: the Seraphim at the level 12 at the sector 16,79 among the dryads' ghosts; the dummies' cells read, a strike trace, a probe at `0x5A9B87`.
- The dummies 1537 and 1547 left their cells 1076,5093 and 1076,5098 and went round the hero's cell 1071,5095 within 2 s, cell by cell as their ghosts circled her.
- The dummy 1515, its ghost hunting the hero, went from 1081,5126 in the sector 16,80 to 1081,5114 in 16,79 as she was put across that border, and circled her there.
- The dummies stood at the AI's state 0 with the hero beside them.
- The pointer some 30 to 60 pixels above a ghost's dummy's place showed the attack's sword, at its place and 90 above the arrow; clicks there sent the hero's strikes at the dummies, one at 1537 of no damage and one at 1547 of 18, whose health then came back by its regeneration.
- Struck, the dummies took the flags word's bit 1 and the AI's state 4 with the hero their target (`0x9000001`, where `0x9000000` before).
- The dummies' strikes reached her about once a second each, one of 63 against her at the level 12 from a dummy of the level 42, the god mode off for 4 s.
- The driver's `kill` killed the dummies 1537 and 1547: the probe at `0x5A9B87` was reached for each in the frame after their deaths, their ghosts' glows were gone within 0.5 s, the dummies were hidden (the sub-mode 3) without a body, and each gave the hero some 420 to 500 experience.

The claims it bears: docs/re/effects.md, "The dryad ghost".

## The dryad ghosts beside the game's

**Seen** 2026-11-05 for #1964 in the running original under the driver of #448, beside `opensacred-game`: the Seraphim's game at the sector 16,79.
The dummies of neither game showing or stirring; in both a green glow trailing blue dots that rose and flew at the Seraphim within some six cells and circled about her head, striking her.

The claims it bears: docs/re/effects.md, "The dryad ghost".

## The Dwarf's mines beside the game's

**Seen** 2026-11-05 for #1092 in the running original under the driver of #448, beside `opensacred-game`: the Dwarf's new game, his spell 56 at the level 5.
- The mines going off after their 30 s: in both a white and orange fireball over each mine, and a dark round scorch left on the ground where it lay.
- The Dwarf laying his mines as he walked: in both a small dark dome with a red button lying where each was laid, and in the game blue tongues spread about his feet.

The claims it bears: docs/re/effects.md, "The Dwarf's mines".

## The mines' sign measured beside the game's

**Seen** 2026-12-05 for #4218 in the running original under the driver of #448, beside `opensacred-game`: the all-arts Dwarf at the arena by noon, a goblin held, 56 at the level 1, the world paused 3, 4.5 and 6 s after the order; the original's sign read and hidden by a second Frida session that stood in for its draw `0x7BA830`, the game's read from a save of the paused world and its tongues' mesh hidden over BRP; the frame with the sign less the frame without it taken as the light it adds.
- The tongues the same in both: 205 to 206 living, one mine laid at once and none after, as he stood within 50 of it; on the circle of 25 about the origin at the height 0, along the arc from 0 to 288° from the screen's right toward the viewer, their tips pointing out within ±0.1; their sizes from 2 to 16, some 9 on the mean, their lives across the ramp's 256.
- The ring's centre fitted to the light it adds lay within 1.2 pixels of each other in the two games.
- The light it adds, the three channels summed: about the hero 165 to 206 thousand in the original against 204 to 212 thousand in the game; with the sign moved off him by (−40, 110) of the models' frame in both, some 411 thousand against 480 thousand.
- By sectors of 30° from the screen's right toward the viewer, the light about him in thousands, the original's then the game's: 18.2 and 22.0, 25.4 and 31.2, 19.9 and 43.6, 19.0 and 23.9, 20.0 and 17.9, 30.2 and 34.6, 33.3 and 5.1, 17.8 and 27.5, 0.8 and 1.5, 0 and 0.2, 0 and 0, 0.7 and 0.7.
- The original's all-arts Dwarf faced the screen's right after the save's load and cast without turning, his body over the arc behind him; the game's faced the viewer, his mace held out at his left over the arc there.

The claims it bears: docs/re/effects.md, "The Dwarf's mines".

## The flying skull beside the game's

**Seen** 2026-11-05 for #1092 in the running original under the driver of #448, beside `opensacred-game`: the Vampiress in her night form, her 1033 at the level 5 on a goblin.
In both a small red skull at the head of a trail of orange glows flying from the Vampiress at the goblin; the game's trail shorter and wider.

The claims it bears: docs/re/effects.md, "The flying skull".

## The flying skull's first glow probed

**Seen** 2026-12-05 for #4270 in the running original under the driver of #448: the Vampiress's all-arts save at 4133,2657 by noon under her 1022, 1033 at the level 1 on a held goblin; a second Frida session on the start `0x7A6370` and the run `0x7A5F40`, reading the system's clock `+0x20A0`, its moment of the last emission `+0x2084` and its glows.
- At the start, the detail 2 (`0x182EE78`), the interval 0.05 s, the layer's life −300 and size −15 a second, the moment 0.
- At the first run, its clock 0.0144 s, one glow of the life 255 at the skull, and the moment set to 0.0144.
- No other until the run of the clock 0.0952, which emitted one glow and set the moment to 0.0644.

The claims it bears: docs/re/effects.md, "The flying skull".

## The flying skull's trail beside the game's

**Seen** 2026-12-05 for #4270 by `tools/game/arts.py` in the running original and in `opensacred-game`: the same setup as "The flying skull's first glow probed", frames 0.1 s apart laid side by side at about equal ages of the skull.
In the first frame the original's skull had a glow at its head where the game's had none, in the second the original's glow was the wider and brighter, and from the third the two trails looked alike.
In the same frames the original's skull showed its face as it rose from her and the game's its side, a red crescent.

The claims it bears: docs/re/effects.md, "The flying skull".

## The thorns' plants beside the game's

**Seen** 2026-11-05 for #1092 in the running original under the driver of #448, beside `opensacred-game`: the Wood Elf's 39 at the level 5 on a goblin.
In both a green vine of white-hot dots with its spurs over a green glow on the ground.

The claims it bears: docs/re/effects.md, "The thorns' plants".

## The tentacles beside the game's

**Seen** 2026-11-05 for #1092 in the running original under the driver of #448, beside `opensacred-game`: the Daemon's 65 at the level 5, a goblin killed under it.
In both a ring of black runes about the Daemon's feet, and at the burst goblin's place five black tendrils over their runes.

The claims it bears: docs/re/effects.md, "The tentacles".

## The thrown balls beside the game's

**Seen** 2026-11-05 for #1092 in the running original under the driver of #448, beside `opensacred-game`: the Dark Elf's poison trap 1052 at the level 5 on a goblin.
In both a green streak thick at its head and dotted at its tail arcing from the Dark Elf's hand over her head to the goblin.

The claims it bears: docs/re/effects.md, "The thrown balls".

## The demon fire beside the game's

**Seen** 2026-11-05 for #1092 in the running original under the driver of #448, beside `opensacred-game`: the Daemon's 64 at the level 5 by a goblin.
In both an orange lava ball in a starburst of thin rays over the point.

The claims it bears: docs/re/effects.md, "The demon fire".

## The water's element stone beside the game's

**Seen** 2026-11-19 for #2915 in the running original under the driver of #448, beside `opensacred-game`: the water's stone (827) at the cell 204,3303.
In both the floating veined element, the zigzags of its signs, the flickering beam and spark and the pale glow about it.

The claims it bears: docs/re/effects.md, "The element stones".

## The scripts' traps in the cave

**Seen** 2026-11-19 for #2916 in the running original under the driver of #448, beside `opensacred-game`: the Seraphim's new game, the god mode on, in the cave of the pill field and at the fences' door.
- Some 230 balls and twelve faces on the corridors of the cave, the balls beating in step.
- The hero's experience 30 to 40 at a step onto a pill, and a strike from nobody every second or so while a ghost touched her, the god mode sparing her; after the strikes she glowed green, poisoned.
- A pill taken, the sector left and come back to: the pill there again.
- A fence crossing the hero at the door, its glows at both ends, another sweeping farther along the corridor; 296 and smaller numbers over her at each pass; the creatures that wandered into the fences killed.
- The game's field on the same points of the cave's corridors, its faces gliding along them, its balls eaten for 10 experience each, the faces' strikes; its fences crossing the hero at the door and striking her.

The claims it bears: docs/re/effects.md, "The scripts' traps".

## The scripts' traps through a save

**Seen** 2026-11-22 for #3175 and #3443 in the running original under the driver of #448: the Seraphim in the cave of the pill field, and the Vampiress at the fences' door.
- Three pills eaten (the experience 0 to 30), a save, and its load through the saves' window, whose log rebuilt 221 pills 892, 12 ghosts 893 and the field 891 among the particle systems.
- The hero put again on the cells of the eaten pills gained nothing (30 stayed 30), and only after she had gone to another region and come back did a pill there give 10 again (40).
- At the fences' door a save and its load brought the maker 894 and a flying segment 895 back among the object manager's objects, and the fences swept the corridor across the hero again within seconds of the load; their timers' values were not read.
- A first such load in another game ended the original's process some 7 s after it (the host's heartbeat lost amid the fences' strikes), which the second did not repeat.

The claims it bears: docs/re/effects.md, "The scripts' traps".

## The gate down's pool in frames

**Seen** 2026-11-28 for #3958 in the running original under the driver of #448: the Underworld campaign's start with the shipped Dwarf (`hero06.pax`), Vilya's dialogue and its button run as a player runs them, so that `tor_beschworen2` made the gate down at 6258,3871; some 20 frames in two runs, four of them 1 to 1.5 s apart while the world ran, the others between short pauses of the driver's `pause` over some 12 s.
In every frame a dense red pool, its red of many small rings of dots, with small yellow and orange specks scattered evenly through it, and its middle dark, where the smallest rings end black; never all yellow nor all red, and no frame unlike the others; the stones of the gate's statics in front of it hid its near edge.

The claims it bears: docs/re/effects.md, "The hell gates".

## The hell gate's head at 12,79

**Seen** 2026-11-19 for #2917 in the running original under the driver of #448: the hero at 789,5088 before the head of 12,79.
Two red glows at the stone head's eyes and a pale red cloud before its mouth.

The claims it bears: docs/re/effects.md, "The hell gates".

## Shaddar's slaves in the finale's hall

**Seen** 2026-11-20 for #2919 in the running original under the driver of #448: the Seraphim in the finale's hall among Shaddar's slaves.
The Seraphim touched by a slave wore the spinning cyan emblem over her head, and her strikes then harmed Shaddar, who took none before.

The claims it bears: docs/re/effects.md, "Shaddar's slaves".

## The zhadum's beams at the sword

**Seen** 2026-11-20 for #2920 in the running original under the driver of #448, beside `opensacred-game`: the Seraphim put about the zhadum by the sword, four of its beams' ends traced.
- Teleported 13 cells south of it, she was struck by a purple streaming beam from its point through her chest and some 2,800 units on, its end `wp(315508,124461)`; west of it, north of it and south-east of it the ends lay 2,859, 2,846 and 2,713 away along her directions.
- The driver's `god` did not save her: she fell and rose at her home.
- The creatures made beside it out of the view died alike, their three beams aimed at the world's origin.
- A beam from the shape's eye eastward to the cave's wall; the game's beam through the hero by the sword ended within 4 units of the original's.

The claims it bears: docs/re/effects.md, "The zhadum".

## The terror sprinters' aura beside the game's

**Seen** 2026-11-20 for #2921 in the running original under the driver of #448, beside `opensacred-game`: a terror sprinter mage 212 of the level 10 made by the driver beside three sprinters 211.
The mage's purple circle with its band of black runes about its feet, its legs lit purple; the sprinters' smaller circles showed in the game alone, the original's hidden under their models in its frames.

The claims it bears: docs/re/effects.md, "The terror sprinters' aura".

## The big demon's illusion taken nine times

**Seen** 2026-11-21 for #3059 in the running original under the driver of #448: nine new games of a Seraphim, `take402` run by the driver's `script` in eight and by a click as a player's in one, with probes at the object's making (`0x489050`), at its system's constructor, start, run and draw (`0x7A8826` the matrix, `0x7A8842` the grey), at the objects' draw (`0x5A9C50`) and at `sdk_DESTROY`, and frames at the zooms 1 and 2, by day and by night.
What each probe and frame showed is told on the note's **seen** lines of "The big demon's illusion": the click's path to the bush, `T`, the bytes at `+0x20A8` and which takings lived, the poses by the clock, the world light by night, the clock under the pause, the matrix and the grey, and the look by day and by night.

The claims it bears: docs/re/effects.md, "The big demon's illusion".

## The big demon's illusion's device probed

**Seen** 2026-11-21 for #3318 in the running original under the driver of #448: three takings at the zoom 2 by day, the hero at 2146,2930, `take402` run by the driver's `script`, with a second Frida session's probe of the Direct3D 7 device at the model's draw (`0x40D517` in `0x40D310`, counted within `0x7A87B0`), which in two of them also set the byte `+0x20A8` at the system's start.
The device's states, stages, transforms and textures, asked at the frames 1, 2, 60, 300, 540, 541 and 800 of two lives, gave the same answers at each of the fourteen, as the note's "The device at its draw" tells them.
The first taking, in a new game, had no run and no draw of its system in the 40 s probed; in the other two the four bytes at `+0x20A8` read 0 at the start, and each lived its 17.93 s once the probe set the first to 1.

The claims it bears: docs/re/effects.md, "The big demon's illusion".

## The big demon's illusion beside the game's

**Seen** 2026-11-21 for #3059 and #3318 in the running original under the driver of #448, beside `opensacred-game` at the same place and clocks: the zoom 2 by day, the hero at 2146,2930, the game's frame of 1920 by 1080 showing the same ground 1.41 times as large.
- The same place (the middles of the still net of its hooves 1.3 of the original's pixels apart across and 2.6 up), the same size, parts, turn and poses, the game's frames at 3, 9 and 16 s overlapping the original's at 3.0, 9.0 and 16.0 s most.
- In a box of 65 by 34 of the original's pixels on the upper part of the still net of the hooves, clear of the quest's line of text, at 9.2 s: the original added (15.9, 8.6, 2.2) on the mean and (69, 34, 11) at the ninth decile, 1.9 in 100 of the box full in red.
- The game, its model's one mesh drawn three times in the illusion's material, added (33.0, 24.2, 7.5), (140, 113, 33) and 15.0; with its two copies despawned over the remote protocol (18.5, 9.9, 2.5), (79, 39, 11) and 2.6, its veins the original's thin orange lines.

The claims it bears: docs/re/effects.md, "The big demon's illusion".

## The big demon's illusion beside the game's, its mesh drawn once

**Seen** 2026-12-09 for #4713 in the running original under the driver of #448, beside `opensacred-game` built from `main` at 1bfba6af, which draws the illusion's mesh once: in each the hero at 2146,2930 at the zoom 2 at 12:00, `take402` run by the driver's or the game's `script`, and frames asked 3, 6, 9.2, 12, 16, 21 and 24 s after it.
- The original: the Seraphim of a loaded save, the day's clock stopped (`day-speed 0`); its system's four bytes at `+0x20A8` read 0 at its start (`0x7A8A40`), where a second Frida session set the first to 1, and it lived.
- The game: a Seraphim's new game; its frame of 1920 by 1080 holds the original's of 1024 by 768 at 1.40625 times, 240 pixels in from its left and none from its top, where the two illusions' added light correlates best (0.91).
- The light added is a frame less the frame at 24 s, after the illusion's end; the ground of every run was the same from 9.2 s on, and in the original's and the first game's also in a frame before `take402`.
- The box of 65 by 34 of the original's pixels from 455 to 520 across and from 146 to 180 down, on the upper part of the still net of the hooves, and the same ground of the game's (880 to 971 across, 205 to 253 down), at 9.2 s:

| | Mean | Ninth decile | Full in red |
|---|---|---|---|
| The original | (25.0, 13.4, 3.7) | (97, 48, 16) | 2.7 in 100 |
| The game | (28.5, 15.2, 4.0) | (105, 54, 16) | 3.3 in 100 |
| The game to the original | 1.14, 1.14, 1.07 | 1.08, 1.12, 1.00 | |

- At 16 s the game's mean was 1.16, 1.17 and 1.10 times the original's in the box; the frames at 3 and 6 s held the quest's line of text across the box's lowest rows in both.
- Over the whole net (445 to 535 across, 140 to 210 down) the game's mean was 1.07, 1.07 and 1.02 times the original's at 9.2 s; by bands of 6 rows, the game's frame brought to the original's pixels by area, 0.97 to 1.03 times in red over the hooves (182 to 200 down) and 1.11 to 1.30 times over the rows above them (146 to 182).
- The game's log named one mesh under the illusion's model at each second of its life, in the illusion's material; the texture it samples, in BC7, is the converter's master within 0.05 of 255 on the mean of each channel.
- A scratch build of the game, never committed, each run a new game set up alike, gave at 9.2 s:

| The scratch build's illusion | Mean in the box | To the original's | Whole net to the original's |
|---|---|---|---|
| As `main` draws it | (28.5, 15.2, 4.0) | 1.14, 1.14, 1.07 | 1.07, 1.07, 1.02 |
| Its texture filtered by its stored values, decoded after the filter | (25.4, 13.6, 3.8) | 1.02, 1.02, 1.03 | 1.00, 1.00, 0.99 |
| Its texture taken at the nearest texel | (23.8, 13.3, 3.8) | 0.95, 0.99, 1.01 | 0.87, 0.92, 0.97 |
| The faces turned to the viewer culled in place of the others | (33.3, 17.8, 5.1) | 1.33, 1.33, 1.36 | 0.92, 0.93, 0.94 |
| No face culled | (52.2, 32.4, 9.1) | 2.09, 2.43, 2.43 | 1.67, 1.97, 1.97 |

- Its texture filtered by its stored values gave the ninth decile (95, 49, 15) in the box, 0.98, 1.02 and 0.94 times the original's, and 0.94 to 1.10 times the original's in red by the bands from 146 to 200 down.

The claims it bears: docs/re/effects.md, "The big demon's illusion"; docs/re/drawing.md, "Blending".

## The Daemon's crest probed

**Seen** 2026-11-30 for #3164 in the running original under the driver of #448: the Daemon of a new game in the Underworld under the god mode, her physical form 1097 cast; a probe at `0x7B23A7`; frames from behind, from the side running and standing.
`T`'s rows were of length 1, the first some 6° off the models' `z`, up; as she stood facing the screen's left, the second (0.98, 0.19, 0.10), toward the screen's right, behind her head, and the third (−0.18, 0.98, −0.03), toward the viewer.
The crest showed from behind as a narrow upright spike, and from the side as a wide burst over and behind her head, none before her face.

The claims it bears: docs/re/effects.md, "The Daemon's forms".

## The Daemon's forms beside the game's

**Seen** 2026-11-05 for #1092 in the running original under the driver of #448, beside `opensacred-game`: the Daemon's fire and energy forms.
In both the comets whirling in their colour about her head and chest, her crest of rays over her head.
The tongues of flame about her hands in the original's frames were her form's casts' sights.

The claims it bears: docs/re/effects.md, "The Daemon's forms".

## The light strikes beside the game's

**Seen** 2026-11-06 for #1092 in the running original under the driver of #448, beside `opensacred-game`: the Mage's and the Seraphim's starts, their stone skin, quickening and water form, by day and at 22:00.
- The stone skin's and the quickening's bolts and their glows, white and violet, alike in both.
- The stone skin's pale glow over the Mage, alike in both; the quickening's blue skin brighter in the game.
- The water form at the Mage's start at 22:00: a faint translucent figure of light outlines, her head and limbs edged, her staff not told apart, alike in both.

The claims it bears: docs/re/effects.md, "The light strikes".

## The skins' pulse beside the game's

**Seen** 2026-11-06 for #2169 in the running original under the driver of #448, beside `opensacred-game`: the Mage's start at 22:00 and the zoom 2, the quickening made, frames about half a second apart over the pulse; the Seraphim's crusader's strength.
The quickening's blue streaks over the Mage's own colours rose and fell in both, the bluish pixels' mean from (43, 55, 74) to (82, 101, 135) in the original and from (66, 74, 101) to (93, 109, 151) in the game.
The crusader's crosses on the Seraphim were faint in both.

The claims it bears: docs/re/effects.md, "The light strikes".

## The shields beside the game's

**Seen** 2026-11-06 for #1092 in the running original under the driver of #448, beside `opensacred-game`: the Seraphim's and the Mage's starts at 22:00 and the zoom 2.
In both the holy shield's pale blue band sweeping about her over its arc on the ground, the shield wall's red walls over their bright ring of glows, and the mana's spring's blue symbol over its glow.

The claims it bears: docs/re/effects.md, "The holy shield, the shield wall, the mana's spring and the regeneration".

## The regeneration's ring measured beside the game's

**Seen** 2026-12-05 for #4217 in the running original under the driver of #448 and in `opensacred-game`: the Mage's regeneration 32 of level 1 on herself by noon, frames from 1.4 to 4.0 s after the order, the light that its ring adds over a frame before it measured in boxes of a 1,024 × 768 frame about her feet.
- At 4131,2659, under no crown: in the box of 170 × 85 pixels about her at 3.4 s the original's ring added (96.9, 53.8, 54.2) and the game's (100.6, 57.2, 57.9), 4 to 6 per cent more, the two alike in the frames.
- At 4133,2657, under the faded crown of the tree before her: the game's added 18 per cent more than the original's on her left and 35 per cent more on her right, toward the trunk, the crown's veil dimming the original's where the game's hole about her let it through whole.

The claims it bears: docs/re/effects.md, "The holy shield, the shield wall, the mana's spring and the regeneration".

## The Dark Elf's ward in the maintainer's frame

**Seen** 2026-12-02 for #4036 in a frame of the running original sent by the maintainer: a ward about the Dark Elf standing, the arrowproof by its magenta rings (**estimate**).
A magenta band crossing behind his legs, at its full strength on either side of them and absent over them; the cyan arc just below it added over his legs; and the band across his waist added over his body.

The claims it bears: docs/re/effects.md, "The Dark Elf's wards".

## The Dark Elf's streaks

**Seen** 2026-12-04 for #4070 in the running original under the driver of #448, in the issue's comparison: the Dark Elf's 1065, 1066 and 1067 made with his blade, frames and the game's log.
A pale yellow-green ribbon along his blade, its pixels at about 255 in red and green and 120 to 165 in blue over the ground, through 1066 from 0.2 s to 0.9 s after the order, 1065 from 0.2 s to 1.4 s and 1067 at its kick and its hand's blows.
The log wrote `cWeapon3D::forceVisuals` for each, its `fxRef` the new object's id.

The claims it bears: docs/re/effects.md, "The arts' streaks".

## The Gladiator's streak

**Seen** 2026-11-22 for #3170 and #3443 in the running original under the driver of #448: a Gladiator at the level 1 making 1003 with his sword on a goblin, frames 0.1 s apart.
A pale blue ribbon swept behind the blade through the art's leap and stroke, over some 0.6 s, each stretch fading behind the blade; nothing of it stood after the clip.

The claims it bears: docs/re/effects.md, "The arts' streaks".

## The arts' streaks by hero

**Seen** 2026-11-23 for #3454 in the running original under the driver of #448: each hero of level 1 under the god mode beside an immortal goblin warrior 76, the arts made by `arts make`, the game's log of `forceVisuals`, frames 0.2 s apart.
- The Seraphim with her sword 7901 in her right hand and nothing in her left: her 1071 made one object, a pale blue ribbon swept behind the blade; with a second sword 7901 put into her slot 12, her 1071 and then her 1069 each made two objects in the same millisecond, one on each blade, and two ribbons showed; her kick 1072 made none.
- The Dwarf with his hammer 7909 (its model with both bones): his 1080 made one object and a pale blue ribbon followed the hammer's head; with the hammer 1711 (its model with neither) in his hand, his 1080 made the object and no ribbon showed in eight frames over 1.5 s.
- Tuktuk 363 of level 5 made hostile beside the Seraphim: each throw of its volleys made an object on the dagger it threw, 0.7 to 0.9 s apart, in the action 8; the frames did not tell a ribbon apart from the hits' flashes on her.

The claims it bears: docs/re/effects.md, "The arts' streaks".

## The dome at the Dwarf's start

**Seen** 2026-11-23 for #3169 and #3601 in the running original under the driver of #448: the Dwarf of level 1 at his start, 3470,2779, the clock held at 12:00, 57 of the level 1 by `arts make` on himself, six frames 0.7 s apart.
A pale blue translucent dome of large flat facets about him, turning, its facets toward the upper left bright, near white at their brightest, the others grey-blue and nearly clear, so that the highlights moved from facet to facet as it turned.
`opensacred-game` at the Dwarf's start by noon at 1024 × 768, beside those frames on 2026-11-24, showed its facets toward the upper left brighter and whiter than before #3169.

The claims it bears: docs/re/effects.md, "The Dwarf's burrowing".

## The dome's draws and device probed

**Seen** 2026-12-05 for #4218 in the running original under the driver of #448: the all-arts Dwarf at the arena by noon, 57 at the level 1; a second Frida session hooked on the Direct3D device's setters and draws over the dome's draw `0x7B99D0`.
- 119 draws of the dome in 119 frames, each with one indexed draw of the lit pass, the FVF `0x152`, and one of the added pass, `0x142`, in that order after the two glows.
- At the lit pass's draw: the lighting on, the specular off, the blending `SRCALPHA`, `INVSRCALPHA`, the culling `CCW`, the depth write off; the stage 0's alpha the texture's times the diffuse's, its texture transform of two coordinates, the stage 1 off; the world's light the directional white of the direction (0.302, −0.302, −0.905) and the ambient 0.8.
- At the added pass's draw: the lighting off, the blending `ONE`, `ONE`, the rest as the lit pass's.

The claims it bears: docs/re/effects.md, "The Dwarf's burrowing".

## The dome's passes measured beside the game's

**Seen** 2026-12-05 for #4218, #4226 and #4232 in the running original under the driver of #448, beside `opensacred-game` at one clock: the all-arts Dwarf at the arena by noon, a goblin held, 57 at the level 1, the world paused 2 and 3 s after the order; a second Frida session at the original's draw `0x7B99D0` wrote the game's clock of the dome at the pause, 1.668 and 2.652 s, the brightness `b` 0.443 and 0.802, into the original's, and left out its glows', lit pass's or added pass's calls in turn by popping their arguments in place of the calls; the game's glow, lit meshes and added copies hidden in turn over BRP.
The light that each added against the frame without the dome, in thousands over 220 by 200 pixels about him, red, green and blue, at the two clocks:

| Pass | Original | Game |
|---|---|---|
| The glows alone | (153, 167, 428), (266, 300, 741) | (188, 200, 512), (337, 358, 873) |
| The lit pass alone | (−167, −225, 602), (−202, −334, 1227) | (−144, −166, 347), (−199, −222, 390) |
| The added pass alone | (592, 1142, 1141), (1006, 1900, 1930) | (389, 925, 925), (833, 1619, 1624) |
| The whole dome | (551, 1050, 2077), (984, 1789, 3491) | (167, 415, 1190), (426, 886, 2010) |

- The original's added pass's light in the whole, the whole less the frame without the added pass, was 0.93 to 1.02 of its light alone; the game's whole 0.39 to 0.70 of the sum of its passes.
- The lit pass's coverage, by a regression of the frame with it on the frame without the dome: 0.38 to 0.44 in the original at `b` 0.802 and 0.41 to 0.44 in the game at 0.847, 0.64 to 0.65 in both in the top band of rows.
- The lit pass's source colour, the frame's change over the alpha: the mean (69, 52, 159) in the original and (49, 36, 115) in the game, against the texture's mean (78, 62, 177).
- The game with its sun given the layers 0 and `iso::UNTINTED` over BRP, at 2.717 s: its lit pass (−130, −247, 1098), its source colour's mean (78, 62, 148), its whole dome (711, 1326, 2950).
- The single passes' frames showed the original's facets toward the upper left bright by the lit pass's diffuse light and the added pass over it, with no specular highlight.

The claims it bears: docs/re/effects.md, "The Dwarf's burrowing".

## The war cry timed

**Seen** 2026-12-03 and 2026-12-04 for #4085 in the running original under the driver of #448: the save `all-arts-dwarf`, a Dwarf of level 1 with every art at 1, at 4133,2657 at 12:00 under the god mode, a goblin warrior 76 of level 1 spawned at −2,+2; `arts make 1089` on himself and, from a fresh load, on the goblin; the order's call of `0x617030`, `0x518ABA`, the start `0x7B8300`, the run `0x7B7F10` and the clip player `0x593320` probed; times from the order.
- The issue's frames of 2026-12-03 showed its column at its brightest about 2.0 s after the order and its glow at 0.9 s small and soft, unburst.
- The object was made and started at the first world tick after the order, 0.050 s after it on himself and 0.017 s after it on the goblin, in the tick that started his clip 154 at the blend 0.5 and the rate 1.0, with no turn or walk before it.
- Its run read the rate 1.2 and the frame's real time (1/60 s, once 1/30), its clock (on the goblin) 0.18 at 0.17 s after the order, 1.0 at 0.85 s and 2.0 at 1.69 s; it burst 0.94 s after the order on the goblin and 0.97 s on himself.
- The frames at 0.9 s showed the soft glow at his feet and the first ghost over his head, unburst, and those at 2.0 s the ghosts faint and high over him.

The claims it bears: docs/re/effects.md, "The Dwarf's war cry".

## The changeling's ring at 3440,2703

**Seen** 2026-12-03 for #4056 in the running original under the driver of #448: a Wood Elf of the level 1 with the spell 36 at the level 5 at 3440,2703 in the sector 53,42, three goblins of the level 1 beside her; frames at 0.24, 0.52, 0.8, 1.1, 1.37, 1.75, 2.23 and 2.93 s after the objects were made.
- 11 of the 16 objects were made, those on the cliffs' edges left out, so that the ring stood open at its left and right ends.
- At 0.24 s a band of green glow lay on the ground about her with a bright column at each object, and so at 0.52 and 0.8 s; at 1.1 s the band was fading.
- At 1.37 s the band was gone and the columns stood as the goblins changed, 1.333 s after the ring was made; at 1.75 s the columns were thinner, at 2.23 s a few specks were left and at 2.93 s none.

The claims it bears: docs/re/effects.md, "The Wood Elf's sights".

## The speed's ramps probed

**Seen** 2026-12-05 for #4247 in the running original under the driver of #448: `load all-arts-wood-elf` at 4133,2657 at 12:00 under the god mode, 37 made by `arts make`; the ramp's read `0x762277` traced over some 600 billboards of about two frames.
Each of the 194 twirls (the half side 40 ± 1) held the colour of the twirls' ramp at its life, and each of the 76 dots (the half sides 30 and 26) the dots' ramp's, within 1 of 255 on each channel of the ramps that `opensacred_rules::particles::SpeedSight` builds.

The claims it bears: docs/re/effects.md, "The Wood Elf's sights".

## The healing's butterflies probed

**Seen** 2026-12-05 for #4246 in the running original under the driver of #448: `load all-arts-wood-elf` at 4133,2657 at 12:00 under the god mode, 42 made by `arts make`; `0x762338` traced over one frame of the healing's draw.
Each of the 398 particles drawn held a colour word whose alpha byte was `0xFF`, whatever its life, from 60 to 255.

The claims it bears: docs/re/effects.md, "The Wood Elf's sights".

## The speed's ring at the Wood Elf's start

**Seen** 2026-11-06 for #1092 in the running original under the driver of #448, beside `opensacred-game`: the Wood Elf at her start, 37 made on herself.
A flat ring of green, yellow, cyan, blue and white swirls about her feet, growing over its first second, alike in both.

The claims it bears: docs/re/effects.md, "The Wood Elf's sights".

## The Wood Elf's arts beside the game's at 4133,2657

**Seen** 2026-12-05 for #4220 in the running original under the driver of #448 and in `opensacred-game`, by `tools/game/arts.py` in both: the Wood Elf's all-arts save at 4133,2657 at 12:00 under the god mode, a goblin warrior 76 of level 1 spawned hostile and immortal at −2,+2, each art at its level 1 ordered on it; frames 0.2 to 6.0 s after the order, for 37 every 0.15 s from 0.8 to 2.6 s and for 1006 every 0.15 s from 0.5 to 2.4 s too.
- 37: both rings showed from the same frame and grew alike; the original's paler and whiter about a yellow edge, the game's greener and more saturated.
- 1005: both flashes at her left hand alike in their first frame, whitish green; at 0.5 s the game's burst still lingered green to the left of her hand where the original's was gone.
- 42: the original's butterflies brighter and more of them, rising about her to her chest by 2.0 s; the game's dimmer and fewer, below her knees from 2.8 s.
- 1006: the smoke peaked 1.25 to 1.4 s after the order and was gone by 2.0 s in both, the game's about 0.9 as bright; its arrow stood in the goblin after its hit in the original and was gone at once in the game.
- 1063: the stuck arrow stood out of the goblin's neck towards her in both, the original's about 5° off the screen's horizontal, the game's about 20° (an estimate from the frames).

The claims it bears: docs/re/effects.md, "The Wood Elf's sights", "The Wood Elf's arrows' sights" and "The arrows' elements".

## The healing's butterflies beside the game's

**Seen** 2026-12-05 for #4246 in the running original under the driver of #448 and in `opensacred-game`, the setup of "The Wood Elf's arts beside the game's at 4133,2657", 42 ordered, frames 0.9 to 4.0 s after the order.
From 1.4 to 4.0 s the original's butterflies stood about her up to her chest as opaque specks of every colour; the game's, each then drawn at the alpha of its life, rose as far as a pale whitish haze of faint specks, their colours washed out under the added glows.

The claims it bears: docs/re/effects.md, "The Wood Elf's sights".

## The speed's onset beside the game's

**Seen** 2026-12-05 for #4247 and #4250 in the running original under the driver of #448 and in `opensacred-game`, the setup of "The Wood Elf's arts beside the game's at 4133,2657", 37 ordered, frames every 0.1 s from 1.0 to 1.8 s after the order; the original's cast's start `0x51E110` and the system's start `0x79AB70` traced, the game's log read.
- The game's ring lagged the original's by about 0.1 to 0.2 s at its onset, its swirls at 1.5 to 1.6 s as the original's at 1.4 s, its particles younger at one time after the order and its ring greener; from about 2 s the two agreed in their colours.
- From the order to the cast's start 0.02 s in the original and 0.105 s in the game; from the cast's start to the system's 0.767 to 0.800 s in the original and 0.788 s in the game.
- The game takes an order at the world's next tick; eight of its orders of 1033 took 0.012 to 0.114 s, the original's driver's mostly the next frame, so a capture's lag is that spread of a tick.

The claims it bears: docs/re/effects.md, "The Wood Elf's sights".

## The speed's ring once grown, measured beside the game's

**Seen** 2026-12-05 for #4271 and #4281 in the running original under the driver of #448 and in `opensacred-game`, both at 1024 × 768 and the zoom 1.
- #4271 measured the frames of "The Wood Elf's arts beside the game's at 4133,2657" and "The speed's onset beside the game's": one capture of each game for each issue, the frames at 2.8, 4.0 and 6.0 s and at 3.0, 4.0 and 6.0 s after the order, each against its own game's frame at 0.5 s, before the ring starts.
  - Her centre, that of her orange health ring, lay at 509.5,383.5 in the original and 509.5,382.5 in the game, the health ring 135 pixels across in both and 61 and 69 deep.
  - The outer edge, the last pixel out from her centre along its row where the added light is 15 % of its peak, lay 69 to 79 pixels right of her in the original (72.3 on the mean; 68 to 71 left of her in #4247's capture) and 69 to 76 in the game (72.7).
  - Down the screen in front of her the original's reached 30 to 35 pixels (32.3) and the game's 35 to 40 (37.2), 1.15 times.
  - Over a box of 200 × 110 pixels about her centre, her legs' column and the game's companion's side left out, the original's ring added on the mean (7.9, 19.5, 21.5) of red, green and blue a pixel and the game's (14.8, 27.2, 28.0); per pixel inside each game's own ellipse of the ring, the game's green 1.13 to 1.31 times and blue 1.10 to 1.24 times the original's.
  - The original's red a pixel fell from 18 to 7 between 2.8 and 6.0 s of #4220's capture while its green and blue held; the game's red stood 1.2 to 1.9 times the original's in the other frames.
  - At 2.0 s in #4247's capture the game's ring reached 55 pixels right of her against the original's 63 and added 0.96 to 1.04 times its light.
  - At 4133,2657 the original's ring lay grey under the leaves of the tree on her right and her legs were veiled; the game's ring and legs were whole.
- #4281 took one capture of each game at 4133,2660, under no crown, by `tools/game/arts.py`, the frames at 2.8, 3.0 and 4.0 s after the order against each game's frame at 0.5 s; the health ring's centre at 511.5,386.4 in the original and 509.0,385.1 in the game, 140 and 137 pixels across and 60 and 65 deep; a pixel that any channel darkened by more than 12 left out.
  - Inside its own ellipse the game's ring added (54.0, 101.0, 102.8) a pixel against the original's (40.6, 87.4, 86.6), and over the box (26.2, 46.4, 45.1) against (15.9, 33.7, 33.0).
  - In the game's frame at 0.5 s its companion stood at her right over that side of her health ring and had walked off by the later frames; in the original's frame at 3.0 s a creature stood on the ring behind her and blood lay in it.

The claims it bears: docs/re/effects.md, "The Wood Elf's sights".

## The speed's ring held still beside the game's

**Seen** 2026-12-05 for #4297 in the running original under the driver of #448 and in `opensacred-game` at `1b02d1d8`, both at 1024 × 768 and the zoom 1: the Wood Elf's all-arts save at 4133,2660 under the god mode, no goblin, 37 made on herself, both worlds paused 3.0 s after the order, at 00:00 and at 12:00.
A second Frida session read the original's two systems 846 at their draw `0x79A8F0` and emptied them, or all but one twirl, by their particles' vector `+0x68` and `+0x6C`; the game saved, its particles read from the save, and its two meshes hidden by its remote protocol.
- Each of the original's two systems held a vector of 250 particles, the dead zeroed; 10 twirls lived, their lives 25.5 apart, and 4 dots, 63.75 apart; the particles' own colour `+0x34` was 0. The game's systems held as many, their lives as far apart.
- The original's frame of the ten twirls less the frame without them was, to the unit, the sum of the frames of each twirl alone, each less that frame, clipped at 255.
- A lone twirl added, in green and blue, 0.95 of its ramp's colour times `PARTICLE_TWIRL02`'s mean value (16.75 of 255) times its quad's area of `(2s)²` square units at 1.9176 pixels a unit across and 0.447 of it deep, and in red 0.77 to 0.91.
- Drawn from their particles so, the original's texture filtered bilinearly in its values and the game's in linear light, its quads 0.5 deep, each game's twirls fit its frame within 1.4 to 2.5 of 255 a pixel on the mean, their light 0.93 to 0.95 of the drawing's in the original and 0.87 to 0.93 in the game.
- Over a disc of 45 units about her root, the game's ring added a pixel 0.94 (12:00) and 1.03 (00:00) times the original's in green and blue, and in red 0.98 and 1.17; over #4281's ellipses 0.96 to 1.01 at 12:00 in two runs and 1.00 to 1.05 at 00:00.

The claims it bears: docs/re/effects.md, "The Wood Elf's sights".

## The mortar's impact beside the game's

**Seen** 2026-11-06 for #2160 in the running original beside `opensacred-game`: the Dwarf's mortar shell fired at a goblin.
The shell's flaming ring, its dark cloud and its crater at the goblin, alike in both.

The claims it bears: docs/re/effects.md, "The mortar's impact".

## The healing beside the game's

**Seen** 2026-11-06 for #2149 in the running original beside `opensacred-game`: the Mage's heal.
A white disk at his feet rising into a pink column and its sparks, alike in both.

The claims it bears: docs/re/effects.md, "The healing".

## The summoning beside the game's

**Seen** 2026-11-06 for #1092 in the running original beside `opensacred-game`: the Wood Elf's unicorn summoned.
A green flare, its rays fanning out over the ground and its green rings of runes under it, alike in both.

The claims it bears: docs/re/effects.md, "The summoning".

## The plant cages beside the game's

**Seen** 2026-11-06 for #1092 in the running original beside `opensacred-game`: the Wood Elf's cages cast on a goblin.
Green vines from its neck to their glowing bases on the ground, alike in both.

The claims it bears: docs/re/effects.md, "The plant cage".

## The plant cages traced at 4133,2657

**Seen** 2026-12-04 for #4088 in the running original under the driver of #448: `load all-arts-wood-elf` at 4133,2657 at 12:00 under the god mode, a goblin warrior 76 of level 1 spawned hostile at −2,+2 with `--immortal` and held by `hold`, `arts make 40` on it; the vine's start `0x79A6BC`, its event's point `+0x20` to `+0x28` and its base `+0x20B0` to `+0x20B8`, and the objects' making `0x5FBA82` traced.
- One cast made its three cages, the objects 849, together, 0.88 s after its 791, each event's point the goblin's place on the ground (36859.1, 189813.6 in the models' frame, the height 0.28), and their bases (+34.4, −39.5), (+41.9, −29.0) and (−6.6, −28.4) from it, each within 50 along each axis.
- `tools/game/arts.py capture` of both games the same day, the goblin held, the save's follower, a creature of the type 319, fighting it in both and killing it in the game: long vines in both, the original's cast's bases 70 to 95 pixels to the goblin's left, away from her, the game's 60 to 110 pixels to its right, toward her.
- In `opensacred-game` alone, two casts by day: three cages a cast, their bases within about 50 of the goblin's place along each axis, about 100 pixels across in one cast and some 280 in the next, the second's vines long and nearly level at the goblin's waist.

The claims it bears: docs/re/effects.md, "The plant cage".

## The flesh to stone beside the game's

**Seen** 2026-11-06 for #1092 in the running original beside `opensacred-game`: the Mage's flesh to stone cast on a goblin.
The goblin stood grey-olive in stone on its block, alike in both.

The claims it bears: docs/re/effects.md, "The flesh to stone".

## The raised dead's kills by night

**Seen** 2026-11-22 for #3443 in the running original under the driver of #448, by night: one of `change1_vampsq`'s creatures of the bit `0x2000000` hired by the driver, its word `0x2000100` after the hire, of the level 3; the kill's roll probed at `0x534DCA`.
- It killed ten goblins in turn, the raised among them killing too; each kill went through the resolution's path (`0x534D71`), and its roll of `0x443B20(0, 1)` gave 0, 0, 1, 0, 1, 1, 0, 1, 0, 1.
- The five of 1 rose at once as the hero's followers at the killer's level less 1, the word `0x2000100`, the side 3, each in a red pentagram in its ring of runes, its body overlaid with red lines that stayed on it after; the five of 0 lay as bodies.
- The 1034 itself was not made: three of the driver's right clicks on a body raised nothing.

The claims it bears: docs/re/effects.md, "The Vampiress's domination and raising".

## The goblin mages' ball beside the game's

**Seen** 2026-11-06 for #2147 in the running original beside `opensacred-game`: a goblin mage's ball landing on no creature, and on the hero.
The miss's column of blue streaks alike in size in both, brighter at its right edge and its foot; in the game the hit's cracks radiating from the hero's feet.

The claims it bears: docs/re/effects.md, "The goblin mages' ball".

## Arrows stuck in the wolves

**Seen** 2026-11-29 for #3978 in the running original under the driver of #448: the Wood Elf of a new game at 3440,2703 by day under the god mode with her starting bow; immortal hostile wolves 568 of the level 1 made two to six cells off, which ran at her, each shot by a click, four times; probes at `0x5BAB40`, `0x5BACBC`, `0x5BACDC`, `0x5BAEB9`, `0x5BB110` and `0x5BB306`.
- The arrow's point at its hit lay 44 to 60 before the hit its ray found, along its unit direction.
- The point kept lay 8.5 back from the hit, 10.4 to 23.2 from the wolf's neck.
- The neck's turn was a rotation, its rows of length 1, and the point and the direction kept, turned back by it, gave again the point and the direction at the hit.
- In the steps after, the arrow's point moved with the neck, its offset from it turning as the wolf moved.
- In the two frames where the wolf showed, the arrow stood in its neck, its feathers out towards the Wood Elf and its point hidden in the wolf.

The claims it bears: docs/re/effects.md, "The arrows' elements".

## A burning arrow stuck in a wolf

**Seen** 2026-11-28 for #3974 in the running original under the driver of #448: the Wood Elf of a new game raised to the level 25 under the god mode at 3440,2703, the bow 1789 put into her left hand by the driver's `wear`, of the record's 42 to 53 physical and 32 to 45 fire; an immortal wolf 568 of the level 10 made hostile six cells east and shot by a click, four times, by day and by the clock set to 23:30; probes of the arrow's start `0x5BD2D0`, of `0x5BAB40` and of `0x5BD940`; frames between short pauses of the driver's `pause`.
- Each arrow turned its fire on, the client's log giving the intensity 0.4245, and stuck in the wolf's back, its shaft standing out of it with an orange glow along it in every frame of its 5 s, the burning bone 788 at the wolf's head in the first.
- `toggleVisuals` was never called, and the client's log held no line of an element turned off.
- The arrow and its object 796 lay in the wolf's cell 3446,2704 while it was stuck, and were gone from it two seconds after its 5 s.

The claims it bears: docs/re/effects.md, "The arrows' elements".

## The stuck arrow's slope probed

**Seen** 2026-12-05 for #4248 in the running original under the driver of #448 and in `opensacred-game`, the setup of "The Wood Elf's arts beside the game's at 4133,2657", 1063 ordered on the goblin; `0x5BAB40` probed in the original; `tools/game/arts.py` captures of both games, frames 1.0 to 2.5 s after the order.
- The direction kept at the hit was (−0.887, −0.174, −0.427), its upward part −0.427, some 25° downward from her left hand to the goblin's neck.
- The original's arrow stood 17° to 40° off the screen's horizontal in two captures and 2° to 5° in a third, the goblin turning as it fought.
- The game's stood 35° to 50° off the horizontal at the hit, the goblin 89 from her, and upright where the goblin faced the viewer.
- The captures compared goblins at other distances and in other poses, the game's `spawn --at` landing it 117 to 136 off for the same cells (#4243), so they set no like-for-like frame of the two games.

The claims it bears: docs/re/effects.md, "The arrows' elements".

## The weapons' elements and glows beside the game's

**Seen** 2026-11-05 for #2089 and #2091 in the running original beside `opensacred-game`.
- At 3440,2703, the Wood Elf at the level 25 with the bow 1789 of 42 to 53 physical and 32 to 45 fire, the share 0.41: she held it across her shoulders at rest in both games, an orange line of glows along it of about the same length and width, the original's upright with the bow in another phase of her idle.
- The Seraphim at her start by night: the long sword 1742 with a blue glow at its hilt, the wings 3111 with a white glitter at each of their roots, the staff 3809 with a broad lavender glow along it and the lightsaber 3072 with its bright core and faint halo, alike in both.

The claims it bears: docs/re/effects.md, "The arrows' elements".

## The effect 33's auras on the Seraphim

**Seen** 2026-11-17 for #2767 in the running original under the driver of #448, and beside `opensacred-game`: the Seraphim.
- After `script Powerup2` and `script statue_ok`, a green aura about her head and shoulders for the power-up's 60 s, gone after, the frame's green raised by up to 96.
- The driver's `effect 33 0.5 --whole 5`: an orange ring of rays about her head, about 95 pixels across at 1,024 × 768, its middle saturated.
- Beside the game at 1,080 lines: the statue's green aura and the blue potion's orange one about her head in both, the orange about 140 pixels across in the game against the original's 134.

The claims it bears: docs/re/effects.md, "The effect 33's auras".

## The Gladiator's 842 measured beside the game's

**Seen** 2026-12-04 for #4205 in the running original under the driver of #448, beside `opensacred-game`, both at 1024 × 768 and the zoom 1.
- The setup: `load all-arts-gladiator` at 4133,2657 at 12:00 under the god mode, a goblin warrior 76 of level 1 spawned hostile two cells off and held by `hold`, immortal where the ages were matched, `arts make` of 1057 to 1060 on it.
- In the original a second Frida session at the start `0x78F180` and at each ageing `0x7640C0` of a hit's 842 held the first burst at each age asked, read its particles, and put their sizes to 0 for the base.
- In the game the world paused at the burst's ages counted from its `hit_sparks` record, the bursts' meshes hidden over Bevy's remote protocol for the base, and the particles read from a save.
- What was measured: the green that the sparks add over the base in a box about the goblin, in thousands; the frames stayed in the scratchpad.
- The original's burst: 600 sparks live, their mean life 195 at 0.3 s, 112 at 0.7 s and 15 at 1.2 s, their summed squared sizes 14,135, 6,195 and 1,081, their mean height above the system's place falling from 45 to −18 and the lowest to −95 by 1.2 s; the game's save at 0.69 s held the mean life 117.8 and the summed squared sizes about 6,470.
- The green of 1058 at 0.3, 0.7, 1.0 and 1.2 s: 1,105 to 1,137, 1,174 to 1,193, 256 to 259 and 28 in the original (two runs), against 878, 1,120 to 1,161, 297 to 316 and 49 to 66 in the game at the sparks' ages 0.29, 0.69, 0.95 to 0.97 and 1.14 to 1.16 s (two runs).
- The green of 1060's kick at the same ages: 1,090, 1,183, 234 and 25 in the original against 1,032, 1,272, 293 and 48 in the game (one run each).
- In the original's frames the white core lay over the goblin's head and chest at 0.3 s, and the green sparks over its figure as well as about it at 0.7 s, where the game's goblin then stood whole before the cloud, its light at 0.3 s some 0.78 of the original's.
- The game measured again the same day with its sparks depth tested over the struck creature (two runs of 1058 at the ages 0.29 to 0.31, 0.70, 0.99 and 1.19 to 1.20 s): the green 964 to 1,130, 1,239 to 1,249, 312 to 338 and 60 to 70, the core and the sparks over the goblin's figure as in the original's frames.
- The goblin stood in none of these runs where it is drawn after the striker in the order.
- On a goblin that could die, the original's 1059 struck at 0.78, 1.31, 1.88 and 2.32 s after the order and the game's at 0.61 and 1.25 s, its goblin killed by the second; 1060's kick at 0.70 against 0.86 s, 1057 at 0.68 against 0.71 s and 1058 at 0.77 to 0.83 against 0.83 to 0.92 s.
- A plain strike: the original's left click struck the immortal goblin for 35 with no start at `0x78F180`, and the game's `attack` logged no `hit_sparks`.

The claims it bears: docs/re/effects.md, "The hit sparks: `cParticleSystem_*_sm_hit`".

## The breath of fire beside the game's by night

**Seen** 2026-11-04 for #1092 in the running original under the driver of #448, beside `opensacred-game`.
- The setup: the Daemon's new game at 352,1722 by night, her form 1098 and its breath 1102 toward a point 174 off, frames of both games at the zoom 1.
- The breath an orange plume with a dark smoke where it stops; the wall a row of tall flames that run together into a white and yellow sheet; alike in size in both games.
- The original's smoke drifted and spread more than the game's.

The claims it bears: docs/re/effects.md, "The breath of fire".

## The Wood Elf's hard ray beside the game's

**Seen** 2026-12-05 for #4220 in the running original under the driver of #448, beside `opensacred-game`, both through `tools/game/arts.py`.
- The setup: the Wood Elf's all-arts save at 4133,2657 at 12:00 under the god mode, a goblin warrior 76 of level 1 spawned hostile and immortal at −2,+2, the art at its level 1 ordered on it, frames every 0.1 s from 0.5 s to 2.2 s after the order.
- The green helix faded alike in both games and was gone by about 2.2 s in each, the game's at most 0.2 s ahead, within the spread of the two games' starts.
- The game's helix was about 1.4 times as bright at its brightest.

The claims it bears: docs/re/effects.md, "The `Hardhit`'s ray".

## The breath's hop on a hill probed

**Seen** 2026-12-08 for #4717 in the running original under the driver of #448.
- The setup: `load all-arts-daemon` under the god mode at 12:00, the clock stopped, her form 1098, 1102 made by `arts make` on held goblins and by the right button on the ground.
- First on open grass at the ground's height 0, then on a hill at 3726,2196, whose ground stands 47.5 high (its cells' second corner heights read from the sector's data).
- Probed: the maker's event `0x51AD15`, the handler `0x5A5641` and `0x5A5689`, the start's reach `0x7AE5C2` and the hop's step `0x5A701C`.
- On open grass the Daemon's frame position stood at the height 0, `H` 80, `+0xB4` 0, and the first step 79.76 over the ground.
- On the hill her frame position stood at 47.5, `H` 127.5 and `+0xB4` 47.5 in each of six makings.
- Toward a point 8 cells off along the hill: the reach 338.15; the first step 174.6 in the frame's height, the peaks 161.7 at 1.05 s and 148.4 at 2.08 s, the lows 48.8 to 50.0 at 0.52 and 1.57 s, `+0xB4` 47.5 throughout, while the ground under the way fell to some 30; the breath stopped at 2.60 s, 339 units off in the frame's plane, 52.5 high.
- Toward goblins held beside her: the reach 0, a first step 127 straight up over the start, and no step after it; the wall's six pairs of fires rose on the ground there within 0.9 s.

The claims it bears: docs/re/effects.md, "The breath (1006)".

## The lightning timed again beside the game's

**Seen** 2026-12-08 for #4722 by `tools/game/arts.py capture` (`--from-order`) in the running original under the driver of #448 and in `opensacred-game`, the game's window at 1024 × 768.
- The setup of "The lightning timed beside the game's", frames at 1.9, 2.0, 2.1, 2.2, 2.3, 2.4, 2.6 and 2.8 s after the order in one run and every 0.1 s from 1.6 to 2.3 s in another.
- The original's bolts: at 1.92, 2.00 and 2.10 s, gone at 2.20 s, its cast's sub-state 4 polled first at 1.92 s, its last poll before at 1.78 s; then at 1.93 and 2.01 s, none at 1.82 s and gone at 2.10 s.
- The game's bolts at 2.0 and 2.1 s, none at 1.9 s and gone at 2.2 s, in the second run's times.
- The shower about the goblin after the bolts in both, alike in place and size.

The claims it bears: docs/re/effects.md, "The lightning".

## The purgatory on a goblin and on the Mage beside the game's

**Seen** 2026-12-08 for #4722 by `tools/game/arts.py capture` (`--from-order`) in the running original under the driver of #448 and in `opensacred-game`, the game's window at 1024 × 768.
- The setup: `all-arts-mage` at 4133,2657 at 12:00 under the god mode, a goblin warrior 76 of level 1 held at −2,+2, the purgatory 23 made on it; frames from 1.0 to 4.0 s after the order in one run and from 4.0 to 7.5 s in another.
- In both games the fire stood on the goblin until its death, the goblin's body drawn over its flames and tinted yellow, the white foot of the flames over its feet; the fire then went on to the Mage and stood on her from about 5 s, her body over its flames as the goblin's.
- In both games, with the fire on her, a pale grey wash lay over her right side and her feet, the grass dim through it; the original's flames rose on her left alone at 5, 6 and 7 s, the game's on both sides at 6 s.

The claims it bears: docs/re/effects.md, "The purgatory".

## The emperor's flare beside the game's

**Seen** 2026-12-08 for #4722 by `tools/game/arts.py capture` (`--from-order`) in the running original under the driver of #448 and in `opensacred-game`, the game's window at 1024 × 768.
- The setup of docs/re/evidence/arts.md, "The emperor's bolts beside the game's", 1100 made on herself first (`--setup`), frames at 3.5, 3.6, 3.7, 3.8, 3.9, 4.0, 4.1 and 4.3 s after the order; the pixels counted in the box from (200, 220) to (450, 500) of the frames, about the struck goblin and left of the Daemon.
- The original's flare on the goblin standing: its near-white pixels (each channel above 170) 3,662 to 5,372 to 4.0 s, of the mean (239, 243, 231) at 3.5 s, its pale ones (the least channel 121 to 170, the channels within 90 of each other) of the mean (166, 177, 145); 598 near-white at 4.1 s and 103 at 4.3 s.
- The game's flare on the goblin's corpse, the goblin killed by the two hits: 4,379 to 4,656 near-white to 3.8 s, of the mean (238, 246, 230), the pale of the mean (167, 184, 144); 2,613 at 3.9 s and 105 at 4.0 s.
- The rays' look alike in both, forked white bolts with a faint tint; the game's flare ended some 0.2 s before the original's in this pair.

The claims it bears: docs/re/effects.md, "The emperor (1159)".

## The multi-shot's burst probed and paced

**Seen** 2026-12-09 for #4714 in the running original under the driver of #448, with a second Frida session, and in `opensacred-game`: the Wood Elf's all-arts save at 4133,2657 at 12:00, a goblin warrior 76 of level 1 spawned hostile at −2,+2, the art 1005 at its level 1 ordered on it, she standing.
- A probe at the run `0x795140` and the draw `0x7952C0` of the art 1005's system read at each frame its clock, its place and its sparks: 200 at its first draw at her hand, of the life 255 and the half side 2.5, one life for all of them at every frame.
- Their mean distance from its place was about 7.4 at the clock 0.27 to 0.30 (the farthest about 17) and about 3.6 at 0.58; the last was drawn at 0.616 at the life 15, none at 0.655; its place was the same at every frame, its clock keeping the wall's time.
- `tools/game/arts.py`'s frames of the original, its world running, 0.065 to 1.01 s after the order: no flash at 0.065 s and the flash at 0.112 s.
- In them the green light added in a box of 120 by 100 pixels about her hand was at its most at 0.32 to 0.35 s, some three fifths of that at 0.50 s and two fifths at 0.60 s; a compact blob at 0.50 s, a small star at 0.60 s, the comets alone at 0.70 s.
- The game recorded at every frame from the same order (`record` into an MKV with its frames' times): its burst's first frame 0.11 s after the order.
- Each of the game's frames 0.04 to 0.73 s after that was alike to the original's at the same time after its flash's first frame, in the cloud's size and shape and its fading, the blob at 0.5 s and the star at 0.6 s in both.
- The game's frames taken by `tools/game/arts.py`, which pauses it between frames, showed the burst later than its running recording, still there at 0.95 s of its virtual time against 0.65 s running.

The claims it bears: docs/re/effects.md, "The Wood Elf's sights".

## The hail of meteors' smoke probed

**Seen** 2026-12-09 for #4719 in the running original under the driver of #448, with a second Frida session, and in `opensacred-game`: the Mage's all-arts save at 4133,2657 at 12:00, a goblin warrior 76 spawned hostile at −2,+2, the hail of meteors at its level 1 ordered on it, frames 1.3 to 8.0 s after the order by `tools/game/arts.py`, and again at its level 5, frames 1.5 to 9.0 s.
- A probe at the billboards `0x761B00` of the type 823 read each frame's particles by layer with their lives and sizes and the byte `+0xA8` (2).
- A probe at the device's `DrawPrimitive` read its render and stage states and the vertices' diffuse and specular: the fire `SRCALPHA` to `ONE`, the smoke `SRCALPHA` to `INVSRCALPHA`, the stage 0 `MODULATE` of the texture and the diffuse for the colour and the alpha, the stage 1 off.
- There specular, fog, alpha test and lighting were off, the depth tested and not written, the filters linear and no mip filter, the specular 0.
- The smoke's diffuse was (68, 71, 71) at the alpha 254 just after a birth, (107, 113, 113) at 243, (62, 62, 62) at 204, (49, 49, 49) at 168; the draws of one system alternated between the two blends.
- Some 400 fire and 100 smoke particles lived per meteor as it fell; at its landing fire of half sides up to about 19; its smoke lived some 1.7 s after the landing, its half sides growing from about 10 to 19.
- The frames at both levels: dark grey columns of smoke along the streaks, gone by some 4.5 s; no light grey haze at any time.
- Across a column over the stone path the darkest run of 15 pixels of a row came to 0.71 to 0.73 of the same with no smoke at the level 1 (3.1 and 3.5 s) and 0.87 at the level 5 (3.5 s).
- The game's frames at the same times: grey columns alike along its streaks, its meteors at other places of their roll, the same measure 0.80 to 0.86 at the level 1 and 0.76 at the level 5.

The claims it bears: docs/re/effects.md, "The hail of meteors".

## The variant 9's smoke at the Vampiress's burn

**Seen** 2026-12-11 for #4634 in the running original under the driver of #448, in the run of docs/re/evidence/arts.md, "Her night form under the sun probed": her night form at 12:00 on the grass at 4126,2660, at the zoom 1.
- Frames asked as the probe of `0x560CD9` came to the log, at three marks: the frames 2 or 3, 11, 18 to 20, 25 to 28, 35 or 36 and 51 or 52 after the frame of the making, some 0.02, 0.17, 0.3, 0.45, 0.6 and 0.9 s after it.
- Against the frame at 0.9 s, those up to 0.45 s held a darker halo about her whole figure from her head to her feet, within some 10 pixels of her outline; it thinned at 0.6 s.
- The grass beside her waist, in boxes of 10 × 30 pixels against her outline, came to 0.96 to 0.99 of its brightness at 0.02 s, 0.92 to 0.96 at 0.3 s and 1.0 at 0.6 s; nothing darkened farther off.
- No puff showed apart from the halo, and no rise of it.

The claims it bears: docs/re/effects.md, "The generic system's flashes".

## The fire 886 over the stairs of the Daemon's first crypt

**Seen** in the maintainer's frames: the fire 886 that sector 58,1's function makes at 3723,114 with the height 120, over the stairs of the Daemon's first crypt, burns in its wall torch's bowl.

The claims it bears: docs/re/effects.md, "Who makes them".

## The black mage's sight on the chapel's floor 1

**Seen** 2026-11-26 under the driver of #448: a black mage (267) on the chapel's floor 1 at 3236,2515 cast at the Seraphim beside it, and the sight 1389 that it made lay in the chain of the floor 1's cell beside the mage, not in the ground's (`cell-info`, the world paused at the object's making).

The claims it bears: docs/re/effects.md, "Where in the frame".

## The billboards' light measured on a grid of the level-up's sparks

**Seen** 2026-12-04 for #4172 in the running original (the driver of #448, `load all-arts-dwarf` at the zoom 1, the Dwarf walked by `go +1,+1` before the console's `level 2`; a second Frida session laid the first 63 sparks of the level-up's burst, `0x767FB0`, on a grid about the hero, 34 units apart across, 46 deep and 25 up, a size to each of nine columns, 0.5, 1, 2, 3, 4, 5, 6, 8 and 10, seven sparks of each, put the rest out, and handed the update `0x7640C0` of that system a time of 0, so that they stood; frames in the hero's gold and in the greys 48, 16 and 128 written into its corners' colour, `+0x20A8`, each against a frame of the sparks put out; frames in the scratchpad only).
A lone spark adds, channel by channel, its quad's area in pixels times the texture's mean value (`PARTICLE_SPARK06`'s, 0.1264) times the colour's value: for the sizes 1 to 8, quads of 3.8 to 31 pixels a side, the light divided by the area and the mean gives 204 to 211, 162 to 167 and 39 to 40 for the gold's 208, 165 and 39, and 47.1 to 47.4, 15.1 to 15.7 and 128 to 130 for the greys' 48, 16 and 128, each the median of the seven sparks of a size (three of the size 8, whose others lay under a tree and a house); the gold's three channels together 756 to 778 a square unit of the size, where quads of 1.9176 pixels a unit would give 766 (**confirmed**; the size 10's two spots 4 to 6 % less).

The claims it bears: docs/re/effects.md, "The billboards (`0x761B00`)".

## The billboards' colours probed at their join

**Seen** 2026-12-05 in the running original (the driver of #448, the all-arts saves at 4133,2657 under the god mode, a goblin warrior 76 of level 1 spawned hostile at −2,+2 and held; the billboards' join `0x762352` probed with the system's type `+0x04`, the first vertices' diffuse words `+0xD0`, `+0xF0` and `+0x110`, the particle's own colour `+0x34` and life `+0x2C`, and the tint `+0xA0`):
- the Daemon's choir 66 at 12:00: 274 quads of the type 1011 drawn `0xFF000000` at each corner, the tint white;
- the Dark Elf's poison trap 1052 at 12:00: 113 quads of the type 867 drawn `0xFF20FF20`;
- the Mage's whirlwind 29 at 23:00: 168 quads of the type 831, each drawn as its life truncated in the top byte over its own colour, `0x5E3E3D03` for the colour `0x3E3D03` at the life 94.98 and `0x063A3801` for `0x3A3801` at 6.96, while the tint was `0x9F9FB5` (47 quads) and `0x68686A` (121): untinted;
- the Seraphim's foe, a giant spider 55 of level 10 spawned hostile at +5,−5, at 23:00: 575 quads of its spit 880, each drawn as its own colour with the alpha `0xFF` at every life from 255 down to 0.58, `0xFF5C8D00` and `0xFF289700` among them, while the tint was `0x68686A` to `0x9393A4`: opaque and untinted.

The claims it bears: docs/re/effects.md, "The billboards (`0x761B00`)", "The choir", "The whirlwind and the fire bolt", "The thrown balls" and "The creatures' spit".

## The fires at the Daemon's cemetery gate

**Seen** 2026-11-10 at the Daemon's cemetery gate (3556,2480, the 813s at 3551,2481 and 3554,2481 of `Sector55038Enter`): the Daemon of level 1 (her resistances 2.170 and 1.584) took 17 a second (16.85), 15 hits and no miss, dead in 9 s, rising at the gate; of level 20, 13 (12.60); a peaceful goblin 76 of level 1 spawned in it 12 a second, burnt to death, nobody's kill; at 3556,2480, 120 from the point, she was never struck, at 3555,2481, about 54, every second.

The claims it bears: docs/re/effects.md, "The fires and smokes: `cParticleSystem_smoke`".

## The braziers about the altar of 97,60

**Seen** 2026-11-04 at 97,60 (the braziers about the altar of `Sector97060Enter`, heights 26 and 28): a bright pink and white ball on each bowl, blue and teal wisps rising above it.

The claims it bears: docs/re/effects.md, "The fires and smokes: `cParticleSystem_smoke`".

## The Seraphim's torches by night

**Seen** 2026-10-27: with `TORCH_SMALL_ON` in the Seraphim's left hand by night, a bright yellow-white ball of flame at the torch's head, with the scene lit about the hero.
**Seen** 2026-11-04 with `TORCH_LARGE_ON` in her right hand: as she runs, the flame stays a ball at the torch with a short streak down her arm, no trail behind her.

The claims it bears: docs/re/effects.md, "The torches' flames: `cParticleSystem_torchsmoke`".

## The garrison guard's torch at 52,39 by night

**Seen** 2026-11-04 beside the original at 52,39 by night: the garrison's guard of the type 295 with the torch in its left hand that it takes by night (docs/re/ai.md, "The torches by night"), its flame of the same size at the torch's head.

The claims it bears: docs/re/effects.md, "The torches' flames: `cParticleSystem_torchsmoke`".

## The Gladiator's 1015 probed and framed

The frames of #4074 show a large disc under the Gladiator from about 1.4 s after the order to 6 s and on, white, blue, pink and violet; the pink and the violet are in no entry of the ramp, and are not its (below).
**Seen** 2026-12-04 in the running original (the driver of #448; the save `all-arts-gladiator`, a Gladiator of level 1 with every art at 1, at 4133,2657 at 12:00 under the god mode, a goblin warrior 76 of level 1 spawned hostile at −2,+2 striking at him, `arts make 1015` on himself; the order's call of `0x617030`, the clip player `0x593320`, the maker `0x5FBA40` and 842's start past its entry, `0x78F192`, probed; frames every 0.1 s from 0.5 to 3.5 s after the order; times from it): the slot 151 started 0.02 s after the order, with an 803 made at once, and the 842 1.00 s after it, its event's `+0x2C` 40 (the seconds 39.5 + 0.5·L), `+0x3C` 1015, `+0x08` the hero and `+0x30` 0; no second 842 started within the 4.3 s logged.
The frames show the disc from 1.0 s, some 260 by 120 pixels at the zoom 1, pale blue and white, its rings pulsing outward.
The pink band in it is the hero's own orange health ring (docs/re/fight.md, "The health rings"), orange at 0.9 s before the disc and pink under its added blue from 1.0 s, no longer told apart from 2.0 s on, when the disc's middle turns whitish; the violet patches are his shadow and the dark ground under the trees with the disc's blue added over them: neither is the ramp's.

The claims it bears: docs/re/effects.md, "The hit sparks: `cParticleSystem_*_sm_hit`".

## The Gladiator's 1016 probed and framed

The frames of #4074 show a bright yellow burst of rays flat about him 1.4 and 2.8 s after the order and none at 2.0, 4.0 and 6.0 s, as a pulse of one second begun some 1.1 s after the order shows.
**Seen** 2026-12-04 in the running original (the setup of 1015's above, `arts make 1016` on himself from a fresh load): the slot 150 started 0.10 s after the order and the 842 1.03 s after it, its event's `+0x2C` 40, `+0x3C` 1016, `+0x08` the hero and `+0x30` 0; no second 842 started within the 4.5 s logged.
In the frames every 0.1 s the burst of yellow rays shows from 1.1 to 1.9 s, from 2.1 to 3.0 s and from 3.2 s on, widest at 1.4 to 1.6 s, 2.4 to 2.7 s and 3.4 to 3.5 s, a pulse of about one second from the making at 1.03 s, as the code gives; brighter toward the screen's left, the goblin's side, where its right half lies under the trees' sprites; the hero's orange health ring lies at his feet throughout.

The claims it bears: docs/re/effects.md, "The hit sparks: `cParticleSystem_*_sm_hit`".

## The skull's curse's drops probed on a soldier and a goblin

**Seen** 2026-11-21 for #3062 in the running original under the driver of #448: the Vampiress's new game, her night's form by 1022, the three arts at the level 5 by the right button on a soldier 280 and a goblin warrior 76 that the driver made at the level 1, with probes at every 862's start (`0x7938E3`), at the three modes' runs (`0x792FE0`, `0x793111`, `0x7931F4`), at each living particle of the billboards' draw (`0x761F87`) and at `sdk_DESTROY`.
The skull's curse 1033: the event's direction is (50, 5, 0) for the soldier, whose type's size is 0, and (25, 5, 0) for the goblin warrior; the soldier's block holds the buoyancy 85 ± 10, the size 20 ± 5, the velocity's spreads 15, 15 and 3, the height 40 with 5 about it, the interval 0.008 and the timer 1.5, and its layer the life −150 and the size's rate 45.
In each of thirteen frames probed 208 to 212 drops live, their sizes 16 to 100 and `20.5 + 44.5·age` by a fit, their heights from 98 over the object's place at their birth, 40 over the neck, to 18 under that place at their death on the mean, and their spread across 8 about the neck at their birth and 29 at their death (the ninth decile).

The claims it bears: docs/re/effects.md, "The hit sparks: `cParticleSystem_*_sm_hit`".

## The skull's curse's drops in the frames

**Seen** 2026-11-21 for #3062 in the running original, in the run of "The skull's curse's drops probed on a soldier and a goblin".
With `VIOLENCE` 1 a column of dark red dots, each a few pixels, stands from some 70 pixels over the creature's head down to its feet at zoom 1: 110 to 170 across and 200 tall for the soldier, 13,000 to 15,000 red pixels, and 100 across and 125 tall for the goblin, 4,000; it is densest over the head, where the drops are born, the head and the shoulders veiled by the drops before them (0.8 to 0.9 of a box about them red, 0.7 about the chest) and the legs showing through; the drops fall, none rises.
It starts as a ball of dots some 85 across over the head (0.5 s), reaches the knees by 1.6 s and the feet by 2 s, thins from its top once its 5 s are over and is gone 6.7 s after its start, its last run at its clock's 6.70.
Its red is the ramp's darkened by the light at the object: (145, 14, 8) on the mean at noon and (100, 9, 5) at 23:30.
It asks its splash 1.52, 3.17, 4.89 and 6.45 s after its start (the log's line of its action): small red marks on the ground about the creature's feet, which stay as it ends.
With `VIOLENCE` 0 (the options' tick taken off for the check and put back after it) no drop and no mark shows, though the splashes are asked as before: a soft round red glow stands about the neck, the same about the soldier and about the goblin, adding (133, 29, 30) of 255 at its middle, 84 of red at 24 pixels from it, 45 at 40 and nothing past 56, the same in every frame from its start to its end 6.7 s later; so its half side of 30 is the quad's too.

The claims it bears: docs/re/effects.md, "The hit sparks: `cParticleSystem_*_sm_hit`".

## The blood bite's stars on a soldier

**Seen** 2026-11-21 for #3062 in the running original, in the run of "The skull's curse's drops probed on a soldier and a goblin".
The blood bite 1030, on the soldier beside her, by night: two starts in one frame, the first following herself and the second the soldier, each at the bone 24 with her as the event's `+0x0C` and no direction, their places 51 and 48 over the ground; both end 4.42 s later, two `sdk_DESTROY` in one frame, their light still on the ground about them at 4.22 s and gone at 4.73 s.
Each adds a many-pointed pale orange star about the chest, the same from its first second to its last: it reaches 45 pixels from its middle at zoom 1 and adds (53 to 65, 37 to 45, 30 to 37) of 255 at 28 pixels, (28 to 33, 19 to 22, 15 to 18) at 34 and (17 to 19, 12 to 13, 10 to 11) at 40, the colour's own shares, 1 to 0.70 to 0.57; the creature's own body stands before its middle, so that its points show about the body's outline.

The claims it bears: docs/re/effects.md, "The hit sparks: `cParticleSystem_*_sm_hit`".

## The master's bite's ghosts on a soldier and a goblin

**Seen** 2026-11-21 for #3062 in the running original, in the run of "The skull's curse's drops probed on a soldier and a goblin".
The master's bite 1031, on the soldier and on the goblin warrior, by night: three starts in one frame, alike, the event's direction (50, 27, 0) for the soldier and (25, 27, 0) for the goblin; the scales 0.91, 0.89 and 0.79 for the soldier and 0.41, 0.40 and 0.43 for the goblin, the turns from 0.48 to 5.54 and the tilts from −0.44 to 0.43, each ghost its own; the system at the creature's root at the height 0 and its first point at the head, 61 to 63 over the ground for the soldier and 41 for the goblin; the fade the clock's own through the first second and 0.17 at the clock's 27.83, the last run probed, 28 s in all.
Three bright ribbons of magenta with white marks along them sweep about the creature's head, each on a tilted round of its own: for the soldier within 110 to 127 pixels either side of him and from 36 to 189 over his feet at zoom 1, their middle 100 to 140 over his feet, his head's height, 6,000 to 10,000 pixels in all; for the goblin within 56 either side and from 31 to 102 over its feet, 1,200 to 1,600 pixels.
They are thin lines 0.1 s after their start, at their full width by a second, 10 to 20 pixels for the soldier's and 5 to 12 for the goblin's as they lie to the view (35 and 16 flat to it, 20 times the scale), and thin away over the last second; their pixels are (215, 112, 190) on the mean and (255, 180, 255) at the ninth decile by night, adding (150, 50, 130), as bright there as a draw that takes no tint leaves them.
Which end leads is not seen.

The claims it bears: docs/re/effects.md, "The hit sparks: `cParticleSystem_*_sm_hit`".

## The Seraphim's Attacke at her start

**Seen** 2026-11-04 with the driver of #448 at the Seraphim's start: her `Attacke` (1071) on a goblin bursts a white glow of sparks at the strike, which scatter violet-blue and fall within about a second.

The claims it bears: docs/re/effects.md, "The hit sparks: `cParticleSystem_*_sm_hit`".

## The Vampiress's bats' strikes framed by night

**Seen** in the frames of #4104 (2026-12-03, the Vampiress by night, her bats sent at a goblin warrior 76): at the first strike of her blood bat 594, which killed the goblin, a white flash over the goblin's figure and a cloud of green sparks about it the next half second, and the issue tells the same burst at the strike of her distracting bat 595.

The claims it bears: docs/re/effects.md, "The hit sparks: `cParticleSystem_*_sm_hit`".

## The blood bat's 842 probed

**Seen** 2026-12-04 in the running original (the driver of #448; the save `all-arts-vampiress` at 4133,2657 at 12:00, her night form by 1022, the god mode off and her health 60, a goblin warrior 76 of level 1 spawned hostile at −2,+2, `arts make 1035` on herself; the pass's call of 842 `0x4E28A4`, 842's start past its entry `0x78F192` and the maker `0x5FBA40` probed): the bat 594, its mark `0x100`, took the swoop's sub-state 7 as the goblin struck her and struck it 1.180 s after the order, killing it; at that strike the pass made the 842 with the goblin for its target (ESI) and the bat for the striker (EBP), its event's `+0x3C` 1002 and `+0x08` the goblin, its `+0x2C` a place's coordinate (36,866) rather than a time; the objects 772 at the strike and 903 and 907 later are the goblin's blood.

The claims it bears: docs/re/effects.md, "The hit sparks: `cParticleSystem_*_sm_hit`".

## The railgun's flight probed

**Seen** 2026-11-04 (#2018, a probe at `0x5A67E9`): the railgun of 400 went 570 world units a second along the world's x, its direction (0.667, 0.745) in its frame, and as fast along the world's y, its direction (−0.667, 0.745).

The claims it bears: docs/re/effects.md, "Their flight".

## The magic skeletons' fireball probed

**Seen** 2026-11-21 in the running original (#2902, a probe at `0x76BEA2`): the magic skeletons 48 and 80 of level 10 cast it at `L` 3, the event's variant 0 and `+0xA9` 2, so at 154 a second.

The claims it bears: docs/re/effects.md, "The fireball (778)".

## The emperor's flare's time probed

**Seen** 2026-12-05 for #4221 in the running original (the Daemon's 1103 at the level 1 in 1100's form on a goblin warrior held two cells off, two makings; the hit's block `0x5B097E` and the run `0x7BDA50` at its flare `0x7BDADA` and its end `0x7BDA9F`): each of the two bolts that struck reached the hit's block once and flared once, its clock then 0.08 to 0.10 s, its end of rays moved from 1.14 to 2.1 of its clock, and it ended at its clock 2.32, 2.23 s of the real time after the hit, its last rays living out; the third flew on and ended at its clock 1.39 with no flare (**confirmed** by the probes).

The claims it bears: docs/re/effects.md, "The emperor (1159)".

## The staff 1715's glow style probed

**Seen** 2026-11-27 for #3907 in the running original (the driver of #448; probes at `0x5CEAC2`, each slot's effect below 200 as the table is asked, and at `0x5CDD69`, the answer and the style written): a staff 1715 that the driver's `wear` made, as a drop forced to its type makes it, held its record's slots (813 and 807 passed over, then 34), and took the style 4 by its effect 34 in each of eleven makings, the table's above, where the reading of 2026-11-20 gave the effect 34 the style 3.

The claims it bears: docs/re/effects.md, "776, a weapon's glow".

## The staffs' glows in hand and at the Gladiator's death

**Seen** 2026-11-27 for #3907 (the probes above, `0x5CDD5D` the switch's making branch and `0x555300` the attach traced): the Daemon's, the Gladiator's and the Vampiress's staffs of the style 4 glowed in hand, standing, walking and fighting; the Vampiress, by night still in her day's form glowing, made 1022 and in her night form (her type 7) showed her claws, neither the staff nor its glow, the attach reached nine times and the making branch not once.
At the Gladiator's own death (the god mode off, a dragon's breath) the unequipping `0x556A30` was not reached and the making branch was reached again 18 ms after the death's first run (`0x53E7C0`); he rose at his home 5 s later still glowing.

The claims it bears: docs/re/effects.md, "776, a weapon's glow".

## The weapons' glows at their bearers' deaths

**Seen** 2026-11-27 for #3918 in the running original (the driver of #448 with a scratch probe that answered the style 1 for every weapon whose bonus gives none, at `0x5CEA50`'s return, so that every weapon of the bone glowed; the Dwarf under the god mode at 3778,99 of the dungeon of 59,1, the detail 2; the death, the switch's two branches, the reset, the vanishing, the destruction and `sdk_DESTROY` traced): the driver's `kill` took the priest 312 with his staff 1715 and two of his cultists, 293 with the sword 1724 and 284 with the two-handed 1726.
At each death the reset ended the three glows in one frame and the switch made three new ones in the next, 17 ms later; the bodies lay with their weapons glowing, vanished 20.02 s after the deaths, and from then on the three glows hung alone over the blood where the weapons had lain, until the destruction 25.10 s after the deaths, in whose frame each body's weapon was destroyed, the reset and the switch's off branch reached for it, the body destroyed, and the three glows after the three bodies.

The claims it bears: docs/re/effects.md, "776, a weapon's glow".

## The priest's staff in two new games

**Seen** 2026-11-27 for #3907 in the running original: in two new games, the Daemon's and the Gladiator's, the priest's staff glowed not; in the Gladiator's the switch met it with no style (`0x5CDD69`, the answer 0) and no slot of an effect below 200 (`0x5CEAC2` not reached for it), as the roll's 807 or 806 leaves it, and of the 61 weapons that the switch met as the dungeon and eight sectors of the main land came in about him, none had a style.
A hero's staff of the style 4 showed the flare as on that frame, a lilac sphere with a white core at the staff's head; its blue sparks did not stand out from the flare at zoom 1.

The claims it bears: docs/re/effects.md, "776, a weapon's glow".

## The wings worn without a glow

In the running original (the driver of #448, the Seraphim at 3283,2533, the driver's `wear` of 4010, 4018 and 4092 into the slot 17): a probe after the style's call (`0x5CDD69`) and the glow's start (`0x76B5F0`) were never reached, and the streaks' start (`0x788120`) ran seven times for 4010 and for 4092 and not for 4018 (`SeraWings04`, which has no streak bones); the frames show the blue streaks of the wings 2 and none on the wings 4.

The claims it bears: docs/re/effects.md, "The unique weapons' effects".

## The breath's event probed

**Seen** 2026-11-04 (a probe at `0x7AE5B9`): `+0x48` 10 and `+0x4C` 173.6, the distance to the point.

The claims it bears: docs/re/effects.md, "The breath (1006)".

## The breath's reach probed across and down the screen

**Seen** 2026-12-05 for #4229 in the running original (the driver of #448; `load all-arts-daemon` at 4133,2657 at 12:00 under the god mode in 1098's form, `arts make 1102` on a goblin warrior 76 held far across the screen at +16,−16 and on one down it at about +11,+12; `0x5A701C` probed after the hop's `0x5AA330`):
- across the screen, the point 801 frame units off, it went 149 frame units a second at its start, 226 world units a second, and stopped 650.5 along the frame's first axis, 652.6 in three dimensions with its height, 987 world units from her (698 along x, −698 along y);
- down the screen, the point some 643 frame units off, it stopped at the point, 628 frame units off in the frame's plane and 631 in three dimensions, 854 world units off (575 and 631), its start 149 a second, 199 world units a second;
- its hop began 79.76 over the ground in the frame's height.

The claims it bears: docs/re/effects.md, "The breath (1006)".

## The fire spiral's flames in columns

The original's frames under the driver show the flames gathered in tall columns at a few places at times, a hitch's step of the object between two frames by **hypothesis**, as the screenshots stall it.

The claims it bears: docs/re/effects.md, "The fire spiral".

## The emerging glow's steps and looks

**Seen** (docs/re/evidence/effects.md, "The emerging glow of quest 74's demon"):
- The clock: the level is stepped at the object's updates, one every 0.100 s or 0.117 s, about nine a second, and not at every frame (77 steps in 499 draws): up by 0.030 or 0.035, down by 0.020 or 0.0233, the update's time at 0.3 and at 0.2 a second.
  The phase became 1 at 3.37 s and at 3.43 s after the first draw, the level 1.0 there for one update's time, and the last draw came at 8.41 s and at 8.43 s with a level of 0.013 and of 0.017: 498 and 499 draws of the state.
  So the rise and the fall each last an update or two longer than 10/3 s and 5 s, the level passing its bound at an update.
- The two draws: the model's pass (`0x44ADD7`) was reached in no frame of the phase 0 and once in every frame of the phase 1 (299 of 299 and 297 of 297 draws).
- The phase 0's look: at 0.11 s, a grey of 7, the demon's shadow lay whole on the ground and nothing of the figure showed.
  From then the figure is a flat, unshaded grey through which the ground, the pentagram's streaks and the hero behind it show, brighter in steps where its parts overlap, the wings' ribs and the limbs before the body: at a level of 0.44 the pixels brighter than the frame before by exactly 112, `⌊255·0.44⌋`, in each of red, green and blue were the most (3,634), with a second group at 224 (466); at 0.145 the groups were 36, 72 and 108.
  At 0.74 the single layer is a pale grey and the overlaps are white; at 0.96, a grey of 244, the whole figure is one white silhouette with nothing inside it.
- The phase 1's look: at the level 1.0 the same white silhouette, the model under it not to be told; at 0.80 the body's shapes show faintly in the white; at 0.49 the body in its own colours under a pale wash, its lava's veins brightest; at 0.19 nearly its own colours; after the last draw the demon as ever.
  The demon plays its clip through both phases, the figure moving with it.
- The pause: with the world's time stopped (`pause on`) at a level of 0.59 in the phase 0 and of 0.60 in the phase 1, the level stood for the 2.2 s between two frames while the draws went on, and the two frames of the phase 0 were alike in every pixel of the figure but where an item's glitter played on the ground.
- Unlit: the ground at that place is as dark at 12:00 as at 00:00 (a patch's mean (13.4, 13.1, 11.5) of 255 at both, the clock running), so the night's part could not be told there; the figure's grey in that dark was the level's own at every frame measured.
- Not seen: the add-on's type 185, whose campaign the driver does not start, and so the default path of `renderComplex` under the glow.

The claims it bears: docs/re/effects.md, "The emerging glow".

## The Hardhit's ray on a goblin

**Seen** 2026-11-08 in the original: the ray from the Wood Elf's hand to a goblin 9 cells off shone as a green helix along it for about a second and a half, the goblin struck for 49.

The claims it bears: docs/re/effects.md, "The `Hardhit`'s ray".

## The big demon's illusion's taking and its place

**Seen** (docs/re/evidence/effects.md, "The big demon's illusion taken nine times"): a click on the bush with sparkles over it at that cell sends the hero to it, and the function runs as she gets there, a second later from three cells off; the object made is of the type 917 with the flags `0x10000000` (`+0x14`) and the script's point at `+0x1C` and `+0x20`, and the kind 7's case and the start take the place (−19656.75, 141461.98, 0), which is that point through the view (docs/re/drawing.md, "The models' shadows").

The claims it bears: docs/re/effects.md, "The big demon's illusion".

## The big demon's illusion's start bytes and its lives

**Seen** (docs/re/evidence/effects.md, "The big demon's illusion taken nine times"): at the start the four bytes at `+0x20A8` read `0x19AA0000` in the taking by a click at the zoom 1, whose object `sdk_DESTROY` ended 2.5 ms later in the same frame with no run and no draw of its system, and `0xFFFCFFFC` in a taking at the zoom 2 that lived its 17.93 s; in another at the zoom 1 the object's draw was entered once and `sdk_DESTROY` took its id 0.1 ms later.
Of the nine takings the four made at the zoom 2 lived (the hero at 2146,2930 thrice and at 2133,2922 once) and the five made at the zoom 1, a new game's own, did not (at 2133,2922 four times, by the click from 2145,2930 once); one made at the zoom 2 stayed drawn as the zoom went to 1 and the hero to 2133,2922 within its life, so nothing after its making ends it.
Why the block's leftovers fell so with the zoom is not read (**hypothesis**: what was freed last differs with what the frames draw).
The zoom alone does not decide it: of three takings at the zoom 2 (docs/re/evidence/effects.md, "The big demon's illusion's device probed"), each with a second Frida session attached to the process, none lived by itself.
The first, in a new game, had no run and no draw of its system in the 40 s probed; in the other two, in a loaded save of the Seraphim's start, the four bytes at `+0x20A8` read 0 at the start (`0x7A8A40`), where the probe then set the first to 1, and each lived its 17.93 s as the four before had.

The claims it bears: docs/re/effects.md, "The big demon's illusion".

## The big demon's illusion's poses by its clock

**Seen** (docs/re/evidence/effects.md, "The big demon's illusion taken nine times"): its pose is its clock's alone, the lit pixels of two lives' frames at one clock overlapping by 0.79 to 0.96 of their union and those of one life's frames a second or two apart by 0.33 to 0.64, from its second second to its last; so the cast moves slowly through the whole life and no pose is held before the ghost has faded.

The claims it bears: docs/re/effects.md, "The big demon's illusion".

## The big demon's illusion's world light by night

**Seen** by night (00:00, the zoom 2; docs/re/evidence/effects.md, "The big demon's illusion taken nine times"): the ground is brighter in a round patch on the screen of some 95 pixels about its place (**estimate**: the radius of 200 in the pixels of the zoom 1, halved there), from 27 to 37 of 255 at its middle and by nothing at its rim, the same within two of 255 at its first second and at its clock's 17.0, where its grey is down to 122, and gone in the frame 0.6 s after its end.

The claims it bears: docs/re/effects.md, "The big demon's illusion".

## The big demon's illusion's clock under the pause

**Seen** (docs/re/evidence/effects.md, "The big demon's illusion taken nine times"): its clock keeps the wall's time (1.05 at the frame a second after its making, 9.05 at nine), and it is drawn last at 17.88 to 17.92.
Under the driver's pause, which sets the first byte of the game's clock, its clock stood at 10.0005 for the pause's 4 s while its draw went on at every frame, and its pose stood with it (two frames 3 s apart overlapping by 0.99); then both went on in step, its poses at 11.02 and 15.02 those of an unpaused life at 11.03 and 15.07, and its life ended 21.93 s after its making.

The claims it bears: docs/re/effects.md, "The big demon's illusion".

## The big demon's illusion's matrix, grey and turn

**Seen** (docs/re/evidence/effects.md, "The big demon's illusion taken nine times"): the matrix handed on holds the rows (−0.7071066, 0.7071069, 0, 0), (−0.7071069, −0.7071066, 0, 0) and (0, 0, 1, 0) and the place in its fourth, the same at every frame, a row vector's matrix as its place lies in its last row; and the grey is the formula's within 1 at each of the 3,775 frames probed in four lives: 144 at 1.08 s, 255 from 1.95 s to 15.98 s, 247 at 16.05 s, 115 at 17.07 s, 35 at 17.67 s.
The frames bear the turn out: the net of its hooves stands at its place, its hands, once it has spread them, reach to the screen's upper left and lower right, across that front, and its wings' veins lie behind it, up and to the right, as the wings of a big demon 53 do that faces the hero at its lower left along the grid's `y`; the other sense of the turn would put its front to the upper left and its hands to the lower left and the upper right.

The claims it bears: docs/re/effects.md, "The big demon's illusion".

## The big demon's illusion's look by day and by night

**Seen** (docs/re/evidence/effects.md, "The big demon's illusion taken nine times"), what it looks like: only the bright veins of the texture add anything, the rest of it being black: the nets of its two clawed hands and of its hooves and the veins of its wings, as thin orange lines through which the ground shows, yellow only where they cross; no body, no outline.
It stands between the altar and the pond, before the right end of a ruined wall with a window, eight cells up the screen from a hero at 2146,2930, at the size of the big demon itself: its topmost veins some 390 pixels over its hooves at the zoom 1, three times the Seraphim's height, and some 480 across with its hands spread.
Its hands are raised high for its first six seconds, come down before it by its ninth, where they are brightest as they cross, part by the twelfth and stay spread, one far out to the upper left, while its hooves' net never moves.
At the zoom 2 by day the still net of its hooves adds (36, 19, 5) of 255 to the ground under it on the mean of its box of 65 by 55 pixels and (121, 62, 17) at the ninth decile, 5 in 100 of the box full in red; of a whole frame's lit pixels 13 to 17 in 100 are full in red and 1 to 3 in green, and the brightest adds (252, 213, 86).
By night the same net adds (51, 33, 20) on the mean and (137, 77, 36) at the ninth decile, its world light's lift of the ground among it, as orange over the darkened ground as by day: the night does not dim it.
At 9.2 s, in a box of 65 by 34 pixels on the upper part of the still net of its hooves at the zoom 2 by day, it adds (25.0, 13.4, 3.7) on the mean and (97, 48, 16) at the ninth decile, 2.7 in 100 of the box full in red (docs/re/evidence/effects.md, "The big demon's illusion beside the game's, its mesh drawn once").
The box spans 455 to 520 across and 146 to 180 down of the frame of 1024 by 768 about a hero at 2146,2930.

The claims it bears: docs/re/effects.md, "The big demon's illusion".

## The start's butterflies ended in a sector no Enter marked

**Seen** 2026-12-12 for #5017 in the running original under the driver of #448: a new game of the Seraphim on bronze, her start at 3236,2511 (the sector 50,39); the tick's call of the log line of an effect ending itself in a sector no `Enter` marked traced (`0x5A6313`, with the effect's name, its id and its sector), and the other branch's log (`0x5A639F`); then the god mode on and the hero put by the driver's `cell` into 2144,3168 (the sector 33,49).
- A first new game's own log lost 464 records to the agent's limit of 2,000 a second as the start's scripts ran, so the game was left to the main menu and the new game made again with the traces set.
- At the start and in the two minutes after it neither traced line was reached.
- As the hero stood in 33,49 the start's butterflies (873, the id 1048) of the sector 32,51 ended at once, logged so; nothing else was logged so while he stood there, and the other branch was never reached.

The claims it bears: docs/re/effects.md, "The set-up: one system per type".

## The camera's matrix read at the billboards

**Seen** 2026-12-12 for #5017 in the running original under the driver of #448: the Seraphim's new game of "The start's butterflies ended in a sector no Enter marked", the hero at 2144,3168 at the zoom 1 under the god mode, a goblin warrior 76 of level 1 spawned hostile and immortal at +2,+2 and her 1071 made on it; the billboards' entry (`0x761B00`) probed for the 16 floats on the stack after the device, for some 950 calls in 3 s; the display's matrix at `sdk_DXDISPLAY + 0x250` read by a second Frida session with the hero put by the driver's `cell` on 2144,3168, 2150,3168, 2151,3168, 2151,3169 and 2160,3180.
- The calls took two matrices: 836 the identity, and 114 the rows (1, 0, 0, 0), (0, −0.4472136, 0.8944272, 0), (0, −0.8944272, −0.4472136, 0) and (−25,632, 149,701.8, 600, 1), float for float the display's.
- At the five cells the first three rows stayed, and the fourth followed the hero: about 25.0 along its first value and 27.95 along its second a cell along the world's x, −24 to −25 and 27.95 a cell along the world's y, its third 600 at each.
- So at 2144,3168, the frame's x of the cell's middle `25.03·(x − y)` and its y `27.95·(x + y + 1)` (the frame a linear map of the world's units, docs/re/drawing.md), the fourth row stood within 2 units of that place plus (0, 1,200, 600).

The claims it bears: docs/re/effects.md, "The billboards (`0x761B00`)".

## The models' second texture's call never reached

**Seen** 2026-12-12 for #5017 in the running original under the driver of #448: the call of `0x426320` in `0x44A8C0` (`0x44A8E5`) probed for the object's type, its `+0xB0` and its id through four scenes of some 12 minutes in all: `load all-arts-seraphim` with a bow 1733, a second bow, a sword 7901 and a torch 5633 put into her hands by the driver's `wear` and three items dropped by a goblin onto the ground before her; `load all-arts-daemon` in her four forms; `load all-arts-vampiress` by night, in her night form and out of it.
- The probe was never reached.

The claims it bears: docs/re/effects.md, "The light strikes" (`0x44A8C0`'s second texture).

## The Daemon's held item in her four forms

**Seen** 2026-12-12 for #5017 in the running original under the driver of #448: `load all-arts-daemon` (352,1722, 08:04, the zoom 1), the god mode on, her item 7908 in her slot 13; her forms 1098, 1099, 1097 and 1100 made on herself by `arts make`, 36 s apart; the held items' query probed after its answer (`0x44B852`, the answer and the holder's type) and the state 15's case (`0x44AEC9`, the answer it switches on); a frame 6 s after each order, and one before the first.
- The query answered 1 through 1098, 2 through 1099, 3 through 1097 and 4 through 1100, the holder's type 9 at each, and the state 15's case was reached at each draw with the same answer.
- The frames showed the item she held along her thigh, a dark stick with a pale tip before the forms, drawn as thin bright lines in her form's colour: orange in 1098, green in 1099, grey-white in 1097 and blue in 1100, as her form's own glows about her hands.

The claims it bears: docs/re/effects.md, "The light strikes" (the states 12 and 15).

## Her held items in her night form probed

**Seen** 2026-12-12 for #5017 in the running original under the driver of #448: `load all-arts-vampiress` (3500,2477, inside, 22:34), the god mode on, her items 7905 in her slot 12 and 7906 in her slot 13, the clock set to 23:00, her 1022 made on herself and some two minutes later her 1023; the object's draw's held items' path probed at its test of the holder (`0x44B834`), at its test of the type 7 (`0x44B859`), at the state 12's push (`0x44B872`) and at the state 12's case (`0x44ADA0`).
- In her night form (the type 7 by the driver's `stats`) none of the four was reached.
- After her 1023 (the type 6) `0x44B834` and `0x44B859` were reached 596 times within 5 s, and `0x44B872` and `0x44ADA0` never.

The claims it bears: docs/re/effects.md, "The light strikes" (the states 12 and 15); docs/re/arts.md, "The Vampiress's".

## The Seraphim's 1020 and 1054 with bows in her hands

**Seen** 2026-12-12 for #5017 in the running original under the driver of #448: `load all-arts-seraphim` (3236,2511, 08:08, the zoom 1), the god mode on, her sword 7901 in her slot 13 and the bow 1733 put into her slot 12 by the driver's `wear`, a goblin warrior 76 of level 1 spawned hostile and immortal at +2,+2; `cWeapon3D::forceVisuals` (`0x5CDA50`) probed for its stack's arguments; her 1020 made on the goblin from a stand twice and once right after a walk of three cells that ended at a stop, then with a second bow 1733 put into her slot 13 in place of the sword, her 1020 and her 1054.
- Each order struck the goblin (its health fell by 26 a strike) and made two 797s in one frame, one on each item in her hands, both bows included.
- The streak's seconds handed on (the sixth word on the stack) were 6,863 ms for each 1020, from the stand and after the walk alike, and 3,289 ms for the 1054; its colour word `0x8080FF` each time.

The claims it bears: docs/re/effects.md, "The arts' streaks".

## A torch's streak's unset point probed

**Seen** 2026-12-12 for #5017 in the running original under the driver of #448, after "The Seraphim's 1020 and 1054 with bows in her hands" in the same game: the sword 7901 put into her slot 13 and the torch 5633 into her slot 12 by the driver's `wear`; her 1071 made on the goblin; each 797's start traced (`0x77CCB0`, its `this`) and its draw (`0x77CA90`) probed for the system's points 0, 1 and 2 (`this + 0x38` to `+0x58`); six frames through the strike, 0.2 to 0.3 s apart.
- The 1071 made two 797s in one frame, the sword's and the torch's.
- Through the strike the sword's points 0 and 1 moved with its blade, 36.7 units apart at every draw; the torch's point 0 moved with its tip over some 50 units across, 35 deep and 70 up and down, and its point 1 stood at one place for all 78 draws logged, 27 over the ground near her and 25 to 94 units from the tip; its point 2 moved between them.
- The frames showed the sword's pale ribbon swept before her; at the zoom 1 nothing of a ribbon of the torch's was told apart from her body and the torch's flame.

The claims it bears: docs/re/effects.md, "The arts' streaks".

## The Wood Elf's 1061 with empty hands probed

**Seen** 2026-12-12 for #5017 in the running original under the driver of #448: `load all-arts-wood-elf` (3439,2699, 08:19, the zoom 1), the god mode on, her bow 7902 in her slot 12; both her hands' slots (12 and 13) then written 0 by a second Frida session, the driver's `wear` listing nothing worn after it; a goblin warrior 76 of level 1 spawned hostile and immortal at +2,+2; her 1061 made on it three times, some 7 s apart; the 861's start traced (`0x795880`) and its branch of 1061 probed (`0x7958E5`) for the event's vector at `+0x20` to `+0x28`; six frames after each order.
- Each order made one 861, and its event's vector held the same three floats each time, about 4·10⁻¹⁶, 3·10⁻²⁹ and 7·10⁻³⁹: the frame's origin, to every purpose.
- She kicked the goblin each time (14 to 29 a strike); no ring showed about her or the goblin in the 18 frames.

The claims it bears: docs/re/effects.md, "The arts' streaks".

## The meteors' landings with the caster's stamp changed probed

**Seen** 2026-12-14 for #5236 in the running original under the driver of #448, with a second Frida session: `load all-arts-mage`, the Mage onto 4133,2657 at 12:00, the clock stopped, the god mode on, the zoom 1; a goblin warrior 76 of level 1 spawned hostile and immortal at −2,+2 and held.
- The hail of meteors at its level 1 made on the goblin nine times, then six times more with the second session raising by 1 the stamp that each meteor's object kept of its caster (`+0x58`) as each of its gatherings began (`0x5AB490`), so that the gathering found its caster's stamp another, as where the caster is gone.
- Logged with the count of frames (`0xCD7A50`): the meteors' runs (`0x7866C0`) where their phase changed, their draws (`0x786AC0`) counted by phase, their gatherings with the targets found and the system's word `+0x74` after, their hits (`0x5ABD80`), the ends of their systems (`0x7CB960`) and the weather's events of the kind 7 (`0x419A70`).
- Each gathering's and hit's caller, the tick or the draw, told from the stack; the driver's preset `strike`; a frame 3 s after the first order of each kind.
- With the caster's stamp kept, 27 meteors: each one's phase went from 1 to 2 in a draw's update, in the frame of its quake of 30; it drew 36 to 38 frames of its fall, then the phase 2 from that same frame on, 100 to 103 frames.
- 23 of them gathered once, in the next frame's draw's update; 4 gathered twice, in a world's tick's update at the clock of the landing's frame and then in the next frame's draw's.
- 10 found the goblin in their reach: 8 hit it once, and the 2 that gathered twice with it in reach hit it twice, each hit a strike of 36 in the preset's log, 12 strikes in all.
- With the stamp changed, 18 meteors: each drew its fall's 38 frames, sent its quake of 30 and drew the phase 2 in its landing's frame alone, one draw.
- Its next update, the draw's in 16 and a tick's in 2, found no target and left the word `+0x74` 1; its system was destroyed in the frame after, by the draw (`0x5AA2B6`) in 15 and by the tick (`0x5A63DC`) in 3; nothing hit, and the preset logged no strike.
- The frames 3 s after the order: with the stamp kept three craters and the smoke's columns about the goblin and its strike's number over it; with it changed nothing of the meteors on the ground.

The claims it bears: docs/re/effects.md, "Each frame" and "The hail of meteors"; docs/re/arts.md, "The objects' systems".

## The BFG's strikes once a second probed

**Seen** 2026-12-14 for #5271 in the running original under the driver of #448, at 60 frames a second: `load all-arts-seraphim`, the Seraphim onto 4131,2653 at 12:00, the god mode on, the zoom 2, the staff 3809 in her hand and her 1018 given by the driver's `effect 16 0 --whole 1 --seconds 900 --art 1018`.
- Four goblin warriors 76 of level 1, of the size 25 and so of the reach 75 against the BFG's 50, spawned hostile and immortal and held on her row 4, 6, 10 and 15 cells east of her; her left click on the third.
- Probed: the flight's hand-off of a gathering (`0x5A6A3C`, with the object's place `+0x1C`, `+0x20`), the hits' entry (`0x5ABE34`, with the cooldown `+0x11C`), the BFG's strike (`0x5AC4B1`) and its sends (`0x5AC555`, each target), its run (`0x77F1C0`, its clock `+0x20A4`, its word `+0x74`, its flags `+0x7C`); the driver's preset `strike`.
- One bolt, its flags `0x10`, flew some 285 world units a second along the world's x for its 3 s.
- It struck the first goblin at its clock 0.27 s.
- Its gatherings found the second goblin from 0.63 to 1.13 s, under the cooldown 0.63 down to 0.15, and handed it to the hits, which struck nothing.
- Its cooldown came to 0 at 1.28 s with nothing in its reach; it met the third goblin at 1.38 s and struck it in that update, 1.12 s after its first strike.
- It met the fourth at 2.32 s, under the cooldown 0.03, and struck it at 2.38 s, 1.00 s after its strike before.
- Then the Seraphim onto 4131,2665, a giant spider 55 of level 1 (the size 130, the reach 180) held 6 cells east of her, and her click on it: the bolt's gatherings found the spider in 75 updates in a row, 1.25 s, and it struck it at the first, at 0.23 s, and again at 1.25 s, 1.02 s later.
- A frame of the first shot showed the white starburst among the far goblins and a strike's number over two of them.

The claims it bears: docs/re/effects.md, "The BFG (875)"; docs/re/arts.md, "The Seraphim's bolts" and "The objects' hits".

## The whirlwind past its 2 s probed

**Seen** 2026-12-14 for #5272 in the running original under the driver of #448, at 60 frames a second: `load all-arts-mage`, the Mage onto 4131,2665 at 12:00, the god mode on, a goblin warrior 76 of level 1 spawned hostile and immortal 13 cells east of her and held, and her 29 of the level 1 made on it by `arts make 29`: seven objects 831.
- Probed: the flight's hand-off of a gathering (`0x5A6A3C`, with the object's place), the hits' entry (`0x5ABE34`), the whirlwind's strike (`0x5AD3D2`) and its run (`0x789EA0`, its clock `+0x20A8`, its puffs' stop `+0x20A0`, its life `+0x20A4`, its word and its flags); the driver's preset `strike`.
- The log keeps at most 200 calls a second of a probe, so that some of the updates from 1.45 to 1.92 s are missing; none of those that follow is.
- The two bolts nearest the line to the goblin flew past 2 s; the five others ended before it, one at least at a cell's word 2.
- The nearer flew some 284 world units a second along the world's x; the run of its clock 2.0 s wrote its puffs' stop 1 and kept its flags `0x10`, 569 world units from where it left.
- At 2.20 s, 626 units out, its gathering found the goblin and it struck it, with its knock.
- Its last 11 updates came up with the knocked goblin, whose gatherings found it under the cooldown, and struck nothing.
- Both flew and gathered at every update to the run of their clocks 2.617 to 2.633 s, the nearer then 744 units out, 175 beyond its place at 2 s; that run ended their lives, and neither updated again.

The claims it bears: docs/re/effects.md, "Their flight" and "The whirlwind and the fire bolt"; docs/re/arts.md, "The Mage's other spells".

## The emperor past its 1.14 s probed

**Seen** 2026-12-14 for #5272 in the running original under the driver of #448, at 60 frames a second: `load all-arts-daemon`, the Daemon onto 4131,2659 at 12:00, the god mode on, her 1100's form made on herself 4 s before (`arts make 1100 1`, `arts ready`), and her 1103 of the level 1 made by `arts make 1103` on a creature spawned hostile and immortal on her row and held: three bolts 1159 each time.
- Probed: the bolts' run (`0x7BDA50`, its clock `+0x20A0`, its rays' time `+0x20A8`, its life's byte `+0x20A4`, its word, its flags `+0x7C` and its speed `+0x98`), their hit (`0x5B097E`) and the flight's hand-off of a gathering (`0x5A6A3C`); the driver's preset `strike`.
- First at a goblin warrior 76 of level 1, 14 cells east, beyond where the bolts went: their speed went 500, 495, 491, 487 and on, down by 4 or 5 at each update, some 256 a second, to 150 at their last.
- Their flags were `0x13` at every run, the `0x40` gone at their first draw.
- The middle bolt was 575 world units out at its clock 1.150, the first update past its 1.14 s; it flew on and gathered at every update, 54 units more, to its run of the clock 1.367 s, which ended its life.
- No bolt made a ray past its 1.14 s, and none struck.
- Then at a skeleton warrior 32 of level 1 (the size 50, the reach 100) 13 cells east: the middle bolt's gathering found it at the bolt's clock 1.250, and the bolt struck it; the next bolt struck it at 1.267.
- The run of each one's strike wrote its flags `0x202` and its rays' time 3.267 and 3.283, its clock after that run and 2; the third bolt flew on past the skeleton, its last gathering at about 1.37 s.

The claims it bears: docs/re/effects.md, "Their flight" and "The emperor (1159)"; docs/re/arts.md, "The Daemon's".

## The ice splinters' update past their 3 s probed

**Seen** 2026-12-14 for #5272 in the running original under the driver of #448, at 60 frames a second: `load all-arts-mage`, the Mage onto 4131,2659 at 12:00, the god mode on, a giant spider 55 of level 1 (the size 130, the reach 170 against the splinters' 40) spawned hostile and immortal 13 cells east of her and held, and her 34 of the level 1 made on it by `arts make 34`: four objects 839.
- Probed: the splinters' run (`0x78CD10`, its clock `+0x20A0`, its burst's mark `+0x24B8`, its flags `+0x7C`, its word), their strike (`0x5AC37B`), the flight's hand-off of a gathering (`0x5A6A3C`) and the hits' entry (`0x5ABE34`, with the cooldown).
- They flew some 214 world units a second along the world's x, and each struck the spider once, in four updates at their clocks of about 2.23 to 2.28 s.
- The run that brought their clocks to 3.000 s wrote their marks 1 and kept their flags `0x10`.
- The next update flew each 3 to 4 units on, gathered the spider and handed it to the hits under the cooldown 0.22 to 0.27, which struck nothing; its run, finding the mark 1, wrote the mark 2 and the flags 0.
- The update after flew and gathered no more, and their runs went on with the mark 2, the sparks'.

The claims it bears: docs/re/effects.md, "Their flight" and "The ice splinters"; docs/re/arts.md, "The Mage's other spells".

## The bubble stopped by a cell probed

**Seen** 2026-12-14 for #5273 in the running original under the driver of #448, at 60 frames a second: `load all-arts-wood-elf`, the Wood Elf onto 4131,2663 at 12:00, the god mode on, a giant spider 55 of level 1 (the size 130, the reach 155 against the bubble's 25) spawned hostile and immortal 8 cells east of her and held.
- A tree's cells that may not be walked on lay at 4141 to 4143 on her row beyond the spider; her 38 made on the spider by `arts make 38`: one object 847, its seconds 7.35.
- Probed: the bubble's run (`0x797D80`, its clock `+0x20A0`, its seconds `+0x20A4`, its share `+0x20AC`, its life and state `+0x20B0`, `+0x20B1`, its word, its speed `+0x98`, its flags), its strike (`0x5AC164`) and the flight's hand-off of a gathering (`0x5A6A3C`, with the object's place).
- It flew some 144 world units a second along the world's x and struck the spider at every 29 or 30 frames, 0.5 s, from its clock of about 1.6 s.
- At its clock 3.23 s its update brought it into the cell 4141 (its `x` 222,230, the cell's edge 222,229), and that update's run found its word 2 and wrote its speed 0 and its state 2.
- From then it stood at that place, its gathering finding the spider at every update, and it struck it once more 0.37 s after its stop, 0.5 s after its strike before.
- Its share fell from 1 by 2 a second, and its run 0.50 s after its stop, its share 0.03 at its start, ended its life.

The claims it bears: docs/re/effects.md, "Their flight" and "The bubble"; docs/re/arts.md, "The objects' hits" and "The Wood Elf's spells".

## The bubble burst by an arrow probed

**Seen** 2026-12-14 for #5273 in the running original under the driver of #448, at 60 frames a second, in the game of "The bubble stopped by a cell probed": the Wood Elf onto 4131,2652, a giant spider 55 of level 1 spawned hostile and immortal 9 cells east of her and held, her 38 made on it by `arts make 38`, and 1.3 s later her left click on the spider, which shot her bow.
- Probed besides that entry's: the arrows' start (`0x5BD2D0`) and the signals to an object (`0x5B6620`, the object and the signal).
- The bubble struck the spider in its flight at its clock of about 2.05 s.
- The arrows' start was reached twice at the bubble's 1.85 s, and at its 2.17 s the arrow sent the bubble the signal 8; that update's run wrote its speed 0 and its state 3, the burst.
- From then it stood at its place, some 138 world units short of the spider, its gathering finding the spider at every update, and it struck it 0.38, 0.88 and 1.38 s after its burst, every 0.5 s from its strike in flight.
- Its run 1.73 s after its burst found no glow alive and ended its life.
- The object 906 of the burst struck the spider and another held 7 rows off, 49 each.
- Her follower, a dark elf 319, struck the spider through the run, and no arrow's start came before its strikes.
- Before, with the spider 6 cells off and the click 1.0 s after the order, her arrow struck the spider and sent the bubble no signal, the bubble striking the spider by then every 0.5 s.

The claims it bears: docs/re/effects.md, "The bubble"; docs/re/arts.md, "The Wood Elf's spells".

## The arrows at a burst bubble probed

**Seen** 2026-12-15 for #5294 in the running original under the driver of #448, at 60 frames a second, in two games of `load all-arts-wood-elf` with the god mode on at 12:00.
- Probed: the arrow's found bubble (`0x5BD158`: the arrow's id, its type, its shooter, the object found and its type), the bubble's run at its signal (`0x797E78`, its bytes `+0x20B0` and `+0x20B1`, alive and stage) and at its burst (`0x797E8F`), its start (`0x798380`), the arrows' start (`0x5BD2D0`) and the strikes.
- The first: the Wood Elf onto 4128,2652, the zoom 2, a giant spider 55 of level 1 spawned hostile and immortal at 4140,2652, 12 cells east of her, and held; her 38 made on it by `arts make 38`, then her bow shot at it by left clicks.
  - The bubble started at the game's 136.008 s; her first arrow (3070, its shooter 1, her) found it at 137.411 s at its stage 1, flying, and that frame's run burst it and made its 906, which struck the spider for 49 in the next frame.
  - Her second arrow found the same bubble at 138.761 s, 1.35 s after the burst, at its stage 3: the run cleared the signal without a burst, no 906 was made, and the arrow struck nothing.
  - Her third, shot at 139.574 s, after the bubble's end, struck the spider at 140.078 s.
  - Her follower, a dark elf 319, struck the spider through the run.
- The second: the Wood Elf onto 3095,2448, a hostile archer of the fill there, a 307 of level 25 (1644) at 3083,2452 shooting at her from 12 cells, and a hostile 279 (1648) beside her at 3093,2448; her 38 made on the archer by `arts make 38 1644`, under the same probes.
  - The bubble started at 282.357 s and struck the 279 as it flew past it, for 31, her the attacker.
  - The archer's arrow (3070, its shooter 1644) found the flying bubble at 283.877 s at its stage 1, and that frame's run burst it; its 906 struck the 279 for 62, her the attacker.
  - The archer's next arrow found the burst bubble at 284.961 s, 1.08 s after the burst, at its stage 3, and ended there unburst.
  - The archer's strikes on her came at 282.861 s and next at 286.544 s: neither arrow that found the bubble struck her.

The claims it bears: docs/re/effects.md, "The bubble"; docs/re/fight.md, "The archers"; docs/re/arts.md, "The Wood Elf's spells".
