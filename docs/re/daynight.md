# Day and night: the clock, the phases and the light

Recovered from the GOG `Sacred.exe` 2.28 with Ghidra 12.1.4 on 2026-10-18.
Status: **confirmed** on the code unless marked otherwise.
Implemented in `opensacred-data` (`world`), `opensacred-formats` (`world`), `opensacred-game` (`atmosphere`, `daynight`, `light.wesl`, `night.wesl`, `statics`, `tooltip`) and `opensacred-rules` (`fight/items`) (generated from the code's citations of this note).

## The clock

The game's clock is an object of its own (`0x417560` makes it once, and keeps a pointer to it at `0xAA4540`, docs/re/objects.md).
Its time of day is three words, hours, minutes and seconds (`+0x20`, `+0x22`, `+0x24`), with the fraction of a second in a float (`+0x28`); a date of three more (`+0x18` 1370, `+0x1C` 2, `+0x1E` 14; hypothesis: the year, the month and the day).
A new clock reads **08:00**.

The renderer's update of a frame (`0x41A4F0`) advances it by the frame's time (the clock's second virtual function, `0x4176C0`): the time times 24.0 (`+0x0C`) times a speed of the day or of the night (`+0x10` from 07:00 to 19:59, `+0x14` otherwise, both 1.0) is added in seconds (`0x416F00`), carried into minutes, hours and days, and a day carries into the date (`0x416DA0`).
**Hypothesis**: the frame's time is in seconds, so a day of the game lasts an hour; the driver's reading agrees (docs/re/objects.md, "The clock": 08:31:06 a minute and a half into a new game).
In a save, `cEngine::load` (`0x61B6F0`) reads the calendar and time of day from part `0x8B` (docs/re/saves.md, "The file").

Read 2026-11-23 for #3492 (**confirmed** by code, and **seen** in the running original where marked):

- The clock's virtual table is `0x8908E8`: its destructor `0x417A40`, the advance `0x4176C0` and an empty slot; the renderer's update calls the advance through it (`0x41A675`), the minutes' carry `0x416F00` has no caller but the advance, and the advance scales its time by a rate, so a rate of 0 holds the clock.
- Each engine makes the clock anew: the engine's destructor (`0x60D540`, at `0x60D63F`) destroys it through `0x417610`, and the engine's constructor makes it again (`0x417560` at `0x60B06B`) with both rates 1.0 before it sets the date and the time (`0x417A00`); so a load and a new game start their clock at the rates 1.0.
  **Seen**: the rates that the driver had set to 0 were 1.0 again after an in-game load, the same clock's address reused.
- The rates have two setters, `0x417640` for the day's (`+0x10`) and `0x417680` for the night's (`+0x14`), each of which makes a rate below 0.2 or above 5.0 1.0.
  The stats' recomputation (`0x5796A0`) of the local player's hero calls both with 1.0 (`0x579C58` to `0x579C6D`, the 1.0 loaded into `EBX` at `0x579935`), and then, in its switch over the items' effects 801 to 869 (`0x57A5AC`, the byte table `0x57D5F4`), the effect 850 (`0x57AB65`) takes a tenth of its value (the float `0x890D9C`) off the night's rate and the effect 851 (`0x57ABC4`) a tenth off the day's, each through its setter.
  So in play the rates lie from 0.2 to 5.0, both 1.0 without the effects 850 and 851, and every recomputation of the hero's stats sets them anew; only a write past the setters, as the driver's, makes one 0.
  **Seen**: an effect given to the hero and its end each reached `0x579C58`, and the rates that the driver held at 0 were 1.0 at that frame; between two such recomputations the rates 0 held the clock (12:11 for 40 s, 08:06:20 for minutes).
- The scripts' timers count the clock's minutes and nothing else: `0x416F00` runs them only when its seconds carry into a minute ("`SetTimer`'s minutes and the calendar" of docs/re/netscript.md), so a clock that stands runs no timer.

## The phases

The renderer holds four times in minutes of the day, which its set-up writes (`0x417F00`): 200 (03:20), 320 (05:20), 1220 (20:20) and 1340 (22:20).
With `t` the minutes of the clock (hours × 60 + minutes):

| Phase | `t` | The night's level `N` | The sound manager's phase |
|---|---|---|---|
| Day | 320 < `t` < 1220 | 0 | 0 (event subtype 1) |
| Dusk | 1220 ≤ `t` ≤ 1340 | (`t` − 1220) · 2.125 | 1 (subtype 2) |
| Night | `t` < 200 or `t` > 1340 | 255 | 2 (subtype 3) |
| Dawn | 200 ≤ `t` ≤ 320 | (320 − `t`) · 2.125 | 3 (subtype 4) |

`0x41C2D0` sets the level `N` (`+0x12E54` of the renderer, 0–255) and the renderer's flag `0x20` (set but in the day); `0x41BA60`, `0x41BAB0`, `0x41BB00` and `0x41BB50` test for the day, the night, the dawn and the dusk.
When the phase changes, the renderer posts the engine's event of type 3 with the phase's subtype; the sound manager keeps it at `+0xA34` (docs/re/sound.md: the night's ambient loops at 1 and 2, no music at 2).
At the change into the dusk and into the dawn the renderer also sends every object of a certain type (`0x4286E0`) a message `0x115` (hypothesis: the lamps light and go out).
A script can set the level itself (the renderer's command 8, `0x419A70`).

## The light

The colour that a point of the world takes (`0x41B510`, which the world's passes call with a point of the screen, `0x62DD00` among them; **hypothesis**: the colour of the vertices, by which the art is multiplied) comes from the lights around it and from `N`:

- **The light's level** at the point starts at 32; every light source of the world (a table of `{x, y, radius}` that a grid by position finds) whose radius reaches the point adds its radius less its distance, at most 223 each, and the sum stops at 255.
  The distance is taken on the screen, both axes alike: `√(dx² + dy²)` of the integer differences, by the fast inverse square root (`0x5F3759DF` and one step of Newton's) and its reciprocal, truncated (confirmed by code 2026-10-18); in a dungeon `0x41D860` takes it the same way, and the level picks the grey ramp, with no `255 − N` added.
  The table is filled anew every frame, as the draw lists are drawn (`0x418FB0` swaps it in), up to 1,024 sources of a radius above 10, at their positions on the screen (`0x41B170`, or `0x41B200` from the world): an object of the draw lists whose type has the flag `0x20000` (`items.pak +0x00`) at its position, of its type's radius (`items.pak +0x32`: the invisible `SimpleLightTiny`, `Small`, `Medium` and `Big` statics of radii 220, 300, 450 and 600, some miniatures, fires and spells, docs/02 §6.1), and a creature (type flag `0x2`) of the radius `0x54A7B0` gives: 0 but for the players' heroes, the creatures of the flags `0x104` (`+0x1F4`, which a hire sets `0x100` in, `0x54D0A2`) whose master (`+0x251`) is the local player, lit as heroes of their own items and type (`0x54A7DE`; read 2026-11-04), and the creatures one of them owns (`+0x200` bit 8, the owner at `+0x1EC`, an id of 1 to 16), which take the owner's; for a hero, in a dungeon (the renderer's `+0x9E0C`, below) 200 at any hour, or 300 with a torch (`TORCH_SMALL_ON` or `TORCH_LARGE_ON`, the types `0x1600` and `0x1601`, among the 19 objects from the creature's `+0x1A4`); elsewhere 700 by day whatever it holds, and from the dusk to the dawn (the phase's flag `0x20`) 1000 − `N`·700/255 (in integers), doubled for the classes 5 and 7 (the Wood Elf and the Vampiress in her night's form, the creature's `+0x10`, docs/02 §6.1), and then half as much again with a torch (`0x54A9B9`, the half rounded down).
  The items' effect of the light, 865 (`0x361`, the text 1133, through `0x570ED0` with no opponent), then grows the radius by its value in per cent (`0x54A9C3`, read 2026-11-07): `r + r·v·0.01` truncated, the radius as it was at a value of 0; a creature without it that is owned takes its owner's value.
  At the render thread's 53 bits (#589) the float 0.01 makes a whole per cent fall just short: 1,000 at 15 % is 1,149.
  The owned creatures are the mounts: a creature of the horses' class (`0x4266F0`) with a rider at `+0x1EC` sets its own `+0x200` bit 8 and its rider's bit 4 as the rider mounts it (`0x5559E0`), so a ridden horse lights as its rider.
- **By night** (flag `0x20`) the colour is a ramp of that level, built at the set-up from the setting `NIGHT_DARKNESS` (`Settings.cfg`, 50; `0x81D7A0` reads it as a fraction, 0.5, a value above 1 taken as 0): red and green `64 + 64·d + level/4`, blue `64 + 64·d + level/3`, with `d` the fraction.
  With 50 the dark far from any light is (104, 104, 107) and the brightest (160, 160, 181), a grey turning blue near a light.
- **Between**, each channel of that ramp has `255 − N` added, up to 255: so the day (`N` 0) is white, the night (`N` 255) the ramp, and the dusk and the dawn pass between them in two hours.
- **In a dungeon** (the renderer's `+0x9E0C`), at any hour, the colour is a second ramp, grey, `(blue ramp) · 0.75 + 64`.
  The flag is set (`0x625290`) when `0x63D180` finds the hero's sector a dungeon, by `0x622E20`: the sector's record at `+0x17C` of its object (the one whose `+0xEF` and `+0xD7` give the region's music and area, docs/re/sound.md) has a bit mask at `+4` and four entries of 28 bytes from `+5`, and the sector is a dungeon when an entry whose bit is set starts with the word 4 (the answer is cached in bit `0x8000` of the object's `+0x30`).
  On `sectors.keyx`, with the record taken from the keyx record's `+0x1E9`, that is the mask at `+0x1ED` and the entries from `+0x1EE` (docs/02 §5.1): 2,428 sectors, 541 of the 562 of the dungeons' music among them (**hypothesis**: the record's place, which holds for its third field).

**The glows.**
By night (the renderer's flag `0x20`) or in a dungeon, the pass that draws a miniature (`0x62FF60` the draw lists', `0x62E410` those of the liquid cells, docs/re/drawing.md) draws over one whose type has the flag `0x20000` (the lamps `MiniObjTex20`, `21` and `22`, 2,440, 60 and 135 placed, dozens of them around the start) a glow: right after the miniature, the texture `PARTICLE_GLOW01` (16 × 16, white, its alpha up to 153) on a quad whose every corner is the miniature's moved out by the miniature's size, three times its size across and down about it, the whole texture over it; in the miniature's states, blended by its alpha (`SRCALPHA`, `INVSRCALPHA`), without the depth test, filtered linearly (`0x643470`: the state `0x800` is the linear filter, `8` and `0x10` make either blend factor `ONE`).
Its vertices' colour is (255, 236, 149) with an alpha of `N`/2 (`N << 23 | 0xFFEC95`), and in a dungeon (255, 218, 43) at 64.
The two passes draw a miniature and its glow with the same code, and take a sprite or a miniature of that flag as a light (`0x41B170`, above; confirmed by code 2026-10-18).
A hero's radius of 700 (`0x54A7B0`, its light's, "The light's level" above) becomes 1000 − `N`·700/255 while the flag `0x20` is set.

## In `opensacred-game`

`daynight` keeps the clock (08:00 at the start, `--time HH:MM` for another hour), advances it by 24 seconds a second of the frames' time, and takes its phase and the night's level as above.
Since #3496 the hero's items' effects 850 and 851 slow the night's and the day's rates as each recomputation of its stats sets them (`daynight::Rates`, `opensacred_rules::fight::clock_rates`), the day's from 07:00 to 19:59 and the night's the rest ("The clock" above).
The colour by the night is laid over the frame drawn, a fullscreen pass that multiplies each pixel's 8-bit values by it (`night.wesl`; the interface is drawn after it), rather than over each vertex: the same for the art, which the original multiplies by its vertices' colour, but not for what the original blends (docs/decisions/drawing.md, "Night as a pass over the frame").
Since #3693 a lit model takes the colour at its place on the ground into its light before the clamp, as the original's fixed function does, and the pass leaves its pixels by the frame's alpha (`daynight::Night::colour_at`, `models::Anchors::colour`; docs/re/drawing.md, "The models' light").
The light sources are the static objects of the light types in the loaded sectors, at their positions on the ground at height 0 (the original's are flat positions on the screen), the world's fires (`fx`, #1189), and the hero, of the radii above; the 32 nearest the screen's centre that reach the view light it, the distance taken on the screen in the original's pixels, both ways alike, as the original's.
The Wood Elf's light is doubled by night, and the Vampiress's while she wears her night's form (`forms`).
In a sector that `world.ron` marks a dungeon (above), the hero's, at any hour the colour is the grey ramp and the hero's light of radius 200.
A lit torch in a hand of the hero's selected weapon set makes its light 300 in a dungeon and half as much again by night elsewhere (#61), as the original's rule above, in floats.
Each of the hero's followers lights as a hero of its own (#61): of the radius above at its place, never doubled (a creature's type is no hero's class), half as much again by night with a lit torch in its hand.
The lamps' glows (`statics`, `daynight::glow`) are quads of `PARTICLE_GLOW01` about the light sources' miniatures, a little in front of them, of the colour and alpha above, under the night pass, which darkens them as it does the rest (docs/decisions/drawing.md, "Night as a pass over the frame").
They are drawn in a layer after every sprite (`blended::Layer::Glows`), and since #3889 the faded sprites before a glow dim it by what they let through (`blended::Veiled`, `veil`; docs/decisions/drawing.md, "Effects dimmed by the faded sprites before them"), as the original draws those sprites after the glow over it by their alpha.
**Seen** 2026-11-27 in the game before it, the dungeon of 59,1 with the Daemon at 3799,98 at zoom 0.67: a lamp's glow behind a column that faded about the hero lay whole over the column's faded part, which showed as a lighter rectangle cut at the fade's box where the column turned opaque.
In the running original the same day (#3907, the Daemon at 3799,97 and 3799,98, the detail 2, zooms 1 and 2) no lamp's glow could be made out by the barrels, the columns about her fading as she stood among them, so the original's look of that place is not seen; there the top of a faded column before her own staff's glow 776 lay over the glow and dimmed it, as the original draws a sprite after an effect over it.
**Seen** 2026-11-27 for #3918 in the running original by night outdoors (the detail 2, zooms 1 and 0.5; at each place a frame by night and one by day with the hero where he stood, compared texel by texel for the glow's yellow, which the night's frame alone holds; the lamps and the fading sprites before them found by a scratch scan of `Static.PAK`'s chains and `mixed.pak`'s sprites):
- at 3181,2808 of 49,43 the glow's yellow lay on the ground about the lantern and on the hero, who stood behind the lamp and so was drawn before it, and stopped at the edge of the crown of the tree `CW_Tree 05(B)` of 3181,2811, drawn after the lamp and faded about the hero;
- at 3370,2537 of 52,39 the lantern `LATERN03A`, next after the lamp's miniature in its cell's chain, showed none of the yellow that lay on the column `RUIN026` behind them;
- at 2377,2189 of 37,34, whose glow's middle lies under the dense crown of the tree `Tree1` of 2383,2195, drawn after it, the hero stood behind the crown at 2375,2189 and 2377,2188 and it faded about him: no yellow showed through the crown, whole or faded, but at the top of the glow's quad, which the crown does not reach.
So a sprite drawn after a lamp lies over its glow, the whole texels hiding it and the faded ones letting it through by what they let through, as `blended::Veiled` has it; near those lamps the crowns stood at the outer alpha of their fade (214 of 255, docs/re/drawing.md, "The trees about the heroes") and let through too little to be made out, and at none of the three could the hero stand close enough to the lamp for its glow to lie in the deep hole about his point.
The hero's items' effect of the light grows its radius as the original's rule above (#61, `opensacred_rules::fight::lit_radius`); its followers' items carry no values in the game, and their light grows by none.
The spells', the arts' and the traps' lights came with their effects (#1092): an effect's entity carries its radius (`daynight::Light`) and is a light source as the statics are (docs/re/effects.md, "Lights"), on the ground at the height 0 under its place, that of an entity carried by another too (since #2909, a trampling horse's floops among them).
A ridden horse, which `0x54A7B0` gives its rider's radius, needs no light of its own: **seen** 2026-11-19 (#2909) in the running original by night (a Seraphim of level 1 at 23:30 by her start, on a horse 551 and then off it at the same place), the light about her was the same, the mean brightness in rings 40 to 300 pixels about her feet within 3 of 255 of each other, the horse's light at its rider's place adding nothing that shows; the game's hero's light, at the place where its horse is carried, is so the original's.
The ambient loops of the night play in the dusk and by night (`atmosphere`), and no music starts by night (`music`).
