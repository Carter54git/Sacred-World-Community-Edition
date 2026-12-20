# The evidence of docs/re/drawing.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## The fish under the pond of 50,39

**Seen** 2026-10-25 under the driver of #448, the Seraphim's start: in 50,39's pond, over a bed of −10, the waters' shoals and three more made with the driver's `spawn` showed as pale, water-tinted shapes under the surface, the 164's leaping fish too, in an average of 16 frames against 16 without them; in a single frame they were faint slivers that the water's animation nearly hid.

The claims it bears: docs/re/drawing.md, "The liquid cells".

## The drained basin of 55,20

**Seen** 2026-11-21 for #3021 under the driver of #448: a Vampiress's new game, main quest 65's `SwitchPump65` run by the driver's `script`, the world paused for each pair of frames, the hero put on the cells by the driver's `cell`, the step's sound traced at `0x68EB90`.
- With the hero in sector 54,38 the driver's `cell-info`, which refuses a cell of a sector not in memory, refused (3563, 1336); once the hero stood in sector 29,72, whose pools the walk had drawn, it answered it.
- The patch's cell (3566, 1335) was a door of the trigger 4213 of the state `0x8000`, closed and not to be walked on, before the function ran, and of `0x0001`, open, after.
- Before, the basin was full: the surface over all of it, the gate's roof and the heads of its two towers above the water, the stair's head ending at the water's edge.
- In the very next frame after, the basin had no water: its bed showed as ground, and the building's parts of the mask 2 stood in it, the gate whole down to its foot with its arch and door, the towers' shafts, the pit's walls and the stair down along them; the water outside the basin was as before.
- The hero on the stair's cell (3565, 1330), where she stood at −117.6 units, was drawn at the same place of the screen in both states: in the state 1 whole over the surface with her shadow on it, in the state 2 on the stair's steps, its parapet in front of her legs.
- An item of the type 7906 made at her feet there lay on the step with its glitter in the state 2 and did not show in the state 1, under a surface that the bed of −10 to −20 makes nearly opaque.
- In sector 29,72 the pool about (1890, 4664) was a patch of blue water on the dungeon's floor in the state 1 and the floor's dry stones in the state 2, the hero on the same cell in both.
- The hero's step on (3565, 1330) asked the nature `0xA0` in the state 1 and `0x70` in the state 2.

The claims it bears: docs/re/drawing.md, "The liquid cells".

## Black mages about the monastery's floor

**Seen** 2026-11-26 for #3843 under the driver of #448, the Seraphim's start: black mages 267 made by the driver, their floors read by its `creatures` and the cells by its `cell-info`.
- Three made at 3236,2503 and about it, the Seraphim on the monastery's floor 1, stood on the ground; the cell 3236,2503's first static in the ground's chain was a wall's cell of the ground, walkable on the floor 1's grid.
- With the Seraphim outside on the chapel's steps at 3237,2522 (the state 1), one made a boss at 3237,2518 inside the south door stood there on the ground, the cell walkable on the ground and on the floor 1, and showed in the doorway with its boss's red symbol, while quest 1's novice on the floor 1 at 3238,2518 beside it did not; stepping onto the entrance at 3238,2519, the mage went onto the floor 1.
- Three made on the chapel's floor 1 (3235 to 3241, 2513 to 2515), she outside on the steps, did not show in the doorway and stood in the AI's state 0 for 60 s with no cast; one that searched its way went out by the door onto the ground.

The claims it bears: docs/re/drawing.md, "Buildings: masks and layers".

## A tree faded about a wolf at the statue of 50,39

**Seen** 2026-11-21 for #3309 under the driver of #448, the Seraphim's start: the crown of the tree west of the statue at 3236,2532 of 50,39 faded about a wolf hired and standing behind it, and with the wolf at 3230,2536 behind the Seraphim, the bush in front of it faded about it.

The claims it bears: docs/re/drawing.md, "The trees about the heroes".

## The spruces of 3476,2784 under the first probes

**Seen** 2026-11-23 for #3292 under the driver of #448: the Dwarf of level 1 in the spruces south-east of his start, at 3476,2784 and 3476,2786, the clock at 12:00.
The frames showed the hero among several overlapping spruces whose crowns faded about him.
Probes at the two places where `k` is held to 0.8 (`0x6309B5` and `0x62ED85`, after the counters' raises, reading the points' list at `+0x96B3C`) were never reached in those frames, so `k` itself was not read.

The claims it bears: docs/re/drawing.md, "The trees about the heroes".

## The Dwarf under the spruce before him

**Seen** 2026-12-04 for #4166 under the driver of #448 (`load all-arts-dwarf`, the driver's `cell 3476,2784`, the clock at 12:00, 1024 × 768), with a second Frida session over one frame of `0x62FF60`: in that frame and those about it the Dwarf stood under the branches of the spruce before him, the second spruce of a fading type after his point, which faded its corners about him with `k` 0.32.

The claims it bears: docs/re/drawing.md, "The trees about the heroes".

## The Mage's fire spiral under a crown

**Seen** 2026-12-04 for #4080 under the driver of #448: the Mage's fire spiral at 4133,2657, a tree's crown before her; the ring of flames was grey and dim under the crown's leaves, its bright pixels only through their gaps, and the Mage whole within it.

The claims it bears: docs/re/drawing.md, "The trees about the heroes".

## The Mage's fire skin at her start

**Seen** 2026-11-06 for #2047 under the driver of #448: the Mage's fire skin (24) at her start; her legs and her body, lava-skinned, lay over the flames at her feet, only the flames about her outline showing.
In #2047's frames of 2026-11-04 the purgatory's fire about her, its object at her cell, did likewise.

The claims it bears: docs/re/drawing.md, "The models".

## The level-up's sparks over the Seraphim

**Seen** 2026-11-16 for #2762 under the driver of #448: the Seraphim standing at her start, raised a level by the console's `level`, was washed yellow all over by the sparks.

The claims it bears: docs/re/drawing.md, "The models".

## The holy shield over the Seraphim

**Seen** 2026-11-22 for #3443 under the driver of #448: the Seraphim's holy shield (22) at her start at the zoom 2; as the cylinder's lit band passed before her, its wavy blue light lay over her legs and body, lighting them.

The claims it bears: docs/re/drawing.md, "The models".

## The arts 15, 23 and 33 on a goblin warrior

**Seen** 2026-12-04 for #4081 under the driver of #448: the arts 15, 23 and 33 on a goblin warrior at 4133,2657; the holy light's column lay over the goblin's arm and side, white over them; the purgatory's flames over half its body, which showed dark between them; the chain lightning's impact glow blue over its head and body.

The claims it bears: docs/re/drawing.md, "The models".

## The holy light's column on a goblin held still

**Seen** 2026-12-04 for #4081 under the driver of #448: `load all-arts-seraphim` at 4133,2657 at 12:00 under the god mode, a goblin warrior 76 of level 1 spawned hostile at −2,+2 with `--immortal` and held still by `hold`, `arts make 15` on it; the objects' making `0x5FBA82` and the strikes traced, frames by the wall clock.
- The column, the object 804, was made at the goblin's place with the first strike 1.30 s after the order, the second strike at 2.30 s.
- In the frames at 1.4 and 2.0 s the goblin's torso within the column's width was washed white, while its arm swung out and its head, at the column's edge, were drawn in their own brown over the column, the goblin standing on the column's point, its pose turned by its hit clips under the hold.

The claims it bears: docs/re/drawing.md, "The models".

## The wolves' puddles at the statue of 50,39

**Seen** 2026-11-21 for #3289 under the driver of #448, the violence on: the puddles of eight wolves killed about the statue at 3236,2532 of 50,39 lay under the bushes' sprites about its foot.

The claims it bears: docs/re/drawing.md, "The models".

## The braziers of 24,86

**Seen** 2026-11-21 for #3290 under the driver of #448, at the braziers of 24,86: the plume of the brazier at 1556,5536 lay whole over the ledges of the rows nearer it, and the Seraphim, standing a row in front of it, with her head and hair over its foot.

The claims it bears: docs/re/drawing.md, "The models".

## The hornets beside the Gladiator

**Seen** 2026-11-11 for #2578 in the running original, beside the Gladiator at the zoom 1, against her height: the hornet queen 1.40 of it, the hunter about 1.0.

The claims it bears: docs/re/drawing.md, "The models' scale".

## The gold arrow and the icebergs

**Seen** on the original's frames of #3601, measured 2026-11-24: the gold arrow, in the dungeons' grey of the Gladiator's start (sector 59,5), was a saturated gold over all its faces, its broad face turned toward the viewer (176, 139, 29), 0.80 of its texel (221, 178, 38), its pixels' mean (164 to 193, 139 to 158, 32 to 41) in three frames; the icebergs were near white on their faces toward the left and pale blue-grey in their folds.

The claims it bears: docs/re/drawing.md, "The models' light".

## The Seraphim's legs by noon

**Seen** 2026-11-25 for #3694 on the original's frame at 1024 × 768 by noon, the Seraphim at 3333,2559 at the zoom 0.5: her legs dark below the knees and lit on the thighs' tops, her boots grey.

The claims it bears: docs/re/drawing.md, "The models' light".

## The interface's items' device states

**Seen** 2026-11-25 for #3713 under the driver of #448, a second Frida session beside it asking the device for its states, lights and material at the item draw's `0x40F12E`: the Seraphim's new game at noon with the inventory open.
At every sampled draw of `0x40E9C0` over 2 s (the backpack's, the equipment's and the taskbar's, some 1,750 draws) the device answered the lighting off, the alpha test off, the blending on with `SRCALPHA` and `INVSRCALPHA`, the depth test and write on and the first stage the texture times the diffuse, while the world's light stood enabled, white with the ambient 0.3.
The backpack's potions and torch showed flat, in their textures' colours.

The claims it bears: docs/re/drawing.md, "The models' light".

## The held sunglasses over two grounds

**Seen** 2026-12-14 for #5234 under the driver of #448: the Seraphim's new game at bronze, 08:00 by day, zoom 1.
- The driver's `wear 3208` put her sunglasses (`Sonnenbrille_Seraphim.grn`, their texture 7800, whose texels are of the alphas 119 to 255) into her helmet's slot; the inventory was opened, and a click on the slot took them onto the cursor.
- Frames with the cursor at (445, 290), over the white tablecloth of the room, and at (200, 240), over its grey floor, and a third with the cursor at (600, 100), away from both places.
- Outside the item's pixels the frames at each place differed by 0 on the mean: the world stood still.
- The item covered 243 pixels at either place; of the 224 where the two grounds differed by more than 40 levels, 76 kept their colour at both places, and 148 differed by 3 to 54 % of the grounds' difference: 52 by 3 to 20 %, 69 by 20 to 40 %, 27 by 40 to 54 %.
- By eye, the lenses showed lighter over the cloth than over the floor.

The claims it bears: docs/re/drawing.md, "The models' light".

## The lights of the hero's figures on the choice

**Seen** 2026-11-25 for #3713 under the driver of #448, a second Frida session beside it asking the device for its states, lights and material at `0x4061A4` in `cGranny::render`: every sampled draw of `0x405C90` on the choice of the hero for 14 s, the cursor first off the figures and then on the Seraphim's.
- The lights 0 and 1 alone were enabled: the first of the colour (0.6, 0.9, 1.0) with 0.1 of it for its ambient, along `(−1, 1, −2)/√6`; the second of (0.65, 0.8, 1.0) with no ambient, along `(0, −1, −1)/√2`, black at every figure but the Seraphim's under the cursor.
- The lighting was on, the device's ambient 0, the specular off, `COLORVERTEX` and `LOCALVIEWER` on, `NORMALIZENORMALS` off, the material the light manager's default; the view the figures' camera's, its eye 100 from the origin on the `+y` side.
- The frames: the figures dark but for pale blue tops and edges, the Gladiator and the Dwarf, nearest the camera and of light textures, the most visible; the Seraphim under the cursor lit in her texture's colours.

The claims it bears: docs/re/drawing.md, "The models' light".

## The fight's ring under the hero

**Seen** 2026-11-17 for #2776 in the running original: the ring under the hero in a fight was 140 × 62 pixels.

The claims it bears: docs/re/drawing.md, "The models' shadows".

## The bubble prison over the captive's shadow

**Seen** 2026-11-27 for #3907 under the driver of #448: the Daemon's new game, the driver's `cell 3778,99`, the detail 2, zoom 1; the violet cylinder of quest 209's bubble prison about its captive Seraphim in the dungeon of 59,1 stood whole while the priest lived, unbroken over the floor where her shadow lay.

The claims it bears: docs/re/drawing.md, "The models' shadows".

## The crows' shadows on the grass of 51,40

**Seen** 2026-11-27 for #3907 under the driver of #448: the hero under the god mode on the grass of 51,40 at 3283,2560, zoom 1; two crows 513 that the driver made three cells off took off as the hero walked at them.
- At the detail 2 each crow aloft cast its shadow, its wings spread as the bird's, on the grass some 120 pixels right of it and 155 below.
- At the detail 0 a crow just taken off showed a soft dark patch on the grass straight under it, some 65 pixels below, and another patch lay on the ground with its bird out of the frame above.

The claims it bears: docs/re/drawing.md, "The models' shadows" and "The shadow dots".

## The fliers over the camera in 51,51

**Seen** 2026-11-27 for #3907 under the driver of #448: the fliers over the camera in 51,51 at noon at the detail 2, `0x41F400` traced for each one's making; each one's shadow crossed the sand far from its bird, and at zoom 2 a crow showed 118 pixels left of its shadow and 158 above it.

The claims it bears: docs/re/drawing.md, "The models' shadows".

## The fliers over the camera at the detail 0

**Seen** 2026-11-27 for #3918 under the driver of #448: `DETAILLEVEL : 0` in `Settings.cfg` for the run, the Seraphim under the god mode in 51,51 at noon, zoom 1; `0x41F400`, the shadow's call `0x41F889`, the fake shadow's call `0x407039` and the dots `0x407960` traced.
- The first flier came 107 s after the hero; the call at `0x41F889` was reached at each frame of its 19.5 s and the fake's never, and the dots only for the creatures of the world.
- The frames showed a crow over the rocks and its shadow, its wings spread as the bird's, on the sand some 240 pixels right of it and 320 below, as at the detail 2, while the hero stood on her dots.

The claims it bears: docs/re/drawing.md, "The models' shadows".

## The low detail at the Seraphim's start

**Seen** 2026-11-09 for #2377 and #2352 in the running original at the detail 0: the Seraphim and a zombie 33 at her start each stood over a soft dark patch about its feet, and the zombie was drawn in its texture alone, without the blue effect.

The claims it bears: docs/re/drawing.md, "The shadow dots" and "The models' effects".

## The wings' band by night

**Seen** 2026-11-25 for #3713 under the driver of #448: the Seraphim at her start wearing the wings 3111 (the driver's `wear`) at the zoom 0.5, at 12:00 and at 23:30; the band and the glow at the wings' join had their brightest pixels white at both hours, while the floor beside her fell from about (105, 99, 89) to (72, 68, 68).

The claims it bears: docs/re/drawing.md, "The models' effects".

## The models' effects at the Seraphim's start

**Seen** 2026-11-02 and 2026-11-03 for #1849 in the running original, the Seraphim's start.
- A zombie 34 made at her start showed the blue effect through its texture's holes.
- Her figure showed the blue effect on her wings 4006, gloves and belt; the wings 3111 on the ground ran their band along dark tubes; the wings 4006 in the backpack showed their effect, those 3111 in the equipment's slot lay still in their texture.
- The hologram made by `spawn 135` beside her at 3221,2536 was a translucent blue figure that flickered.

The claims it bears: docs/re/drawing.md, "The models' effects".

## The big demon by day and by night

**Seen** 2026-11-06 for #2172 in the running original: a big demon 53 made beside the Seraphim at her start, frames about a quarter and half a second apart; at noon its lava-coloured pixels' mean was about (205–235, 140–185, 72–118), 13 to 35 % of them near white; at 22:00 as bright, a mean of (199–219, 126–150, 54–65), 9 to 22 % near white.

The claims it bears: docs/re/drawing.md, "The models' effects".

## The Daemon's vision at the cemetery gate

**Seen** 2026-11-10 for #2519 in the running original at the Daemon's cemetery gate, its quest giver 707's object read and its draw traced: the vision's `+0x14` was `0x4288000` and the modes' bit `0x8` set at its draw; the figure was golden-yellow and translucent with bright cells' lines, the background through its dark parts, the "?!" over her, her brightness changing between frames while the world was paused.

The claims it bears: docs/re/drawing.md, "The visions".

## The view's follow and offset in a new game

**Seen** 2026-11-25 for #3730 under the driver of #448: a Seraphim's new game in god mode, probes of `0x610449`, `0x624FC0` and `0x62A5C0`.
- The view closed half the distance at each drawn frame and stood within a pixel of its goal once the hero stood: its x 34,811, 34,815, 34,820, 34,824 behind a hero walking about 5 pixels a frame; on a cell where the hero stood at the height 10.5, its point lay 18.6 pixels above its flat place.
- The offset was (0, 0) in a new game, the view on the hero; with the inventory shown, the view stood 200 right of the hero and 80 below it, the hero drawn left of and above the screen's middle, clear of the windows; after the hide, the view stood 60 above the hero until the game was loaded, the hero's feet 60 pixels below the screen's middle (at zoom 2, 118 of the plane's pixels); after a load of a save, the offset was (0, 0) again.

The claims it bears: docs/re/drawing.md, "The view's point".

## The view through the Dark Elf's leap

**Seen** 2026-12-05 for #4219 under the driver of #448: `load all-arts-dark-elf` at 4133,2657 at 12:00, the Dark Elf's 1043 on a goblin warrior two cells off, frames from 0.2 to 6.0 s; through the leap the screen's background moved across with him (76 pixels by 0.9 s) and not up or down (0 pixels).

The claims it bears: docs/re/drawing.md, "The view's point".

## The rim's stop about 21,95

**Seen** 2026-11-25 for #3730 under the driver of #448 at zoom 1, on the island of the sectors 20 to 22, 94 to 96, whose outer sides all bear the rim's bits.
- A teleport from the middle sector 21,95 to the middle of 22,95 (`0x20`) left the view 561 left of the sector's middle and of the hero, which stood beyond the screen's right edge, its ring cut there; to 20,95 (`0x80`), 561 right of the middle.
- To the middle of 20,94 (`0x90`, its whole upper side), the view stood 537 below the sector's middle, 513 below the hero, which stood above the screen's top, and the overview there showed the hero's dot 43 pixels above its cross.
- Walking 10 cells down from there and 7 back up, the view followed the hero down and halted on the way back with its top edge 2 pixels below the line, 410 below the sector's middle.
- At 22,95 the zoom 2 let the view go to the hero, its right edge then 463 beyond the line, and back at zoom 1 it stayed on the hero.

The claims it bears: docs/re/drawing.md, "The view's point".
