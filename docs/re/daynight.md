# Day and night: the clock, the phases and the light

Behaviour of GOG `Sacred.exe` 2.28.
Status: **confirmed** on the code unless marked otherwise.
Implemented in `opensacred-data` (`world`), `opensacred-formats` (`world`), `opensacred-game` (`atmosphere`, `daynight`, `light.wesl`, `night.wesl`, `statics`, `tooltip`) and `opensacred-rules` (`daynight`, `fight/items`) (generated from the code's citations of this note).

## The clock

The game's clock is an object of its own whose pointer is kept at `0xAA4540` (docs/re/objects.md), destroyed by `0x417610` and created anew by `0x417560` for each engine.
Its time of day is three words, hours, minutes and seconds (`+0x20`, `+0x22`, `+0x24`), with the fraction of a second in a float (`+0x28`).
Its calendar date is the year (`+0x18`, default 1370), the month (`+0x1C`, default 2) and the day (`+0x1E`, default 14) (docs/re/netscript.md, "`SetTimer`'s minutes and the calendar"; docs/re/saves.md, "The file").
A new clock reads **08:00**.

The renderer's frame update (`0x41A4F0`) is called by `cEngine_renderThreadRun` (`0x60E75D`) with the frame's `dt` in seconds from `QueryPerformanceCounter` via `0x641520` and `0x60E611`–`0x60E644` (or `1/24` s during video capture `0x66EAF0`).
At entry (`0x41A511`–`0x41A51C`), `0x41A4F0` returns immediately while `cTimer`'s pause byte (`0x6413E0` at `0xCD7A4C` `+0x00`, toggled by `0x641720` on pause, world map, menus, `GameActive 0` and saves/loads) is non-zero.
When unpaused, `0x41A4F0` advances the clock through its second virtual function `0x4176C0` (vtable `+4` at `0x41A675`): `dt` in seconds times `24.0` (`+0x0C`) times the hour's rate (`+0x10` from 07:00 to 19:59, `+0x14` otherwise, both 1.0) is added in game seconds (`0x416F00`).
`0x416F00` carries whole seconds into minutes, hours and days, and a day carries into the date (`0x416DA0`), so a full game day lasts 1 hour of unpaused play at rate 1.0.
In a save, `cEngine::load` (`0x61B6F0`) reads the calendar and time of day from part `0x8B` (docs/re/saves.md, "The file").

- The clock's virtual table is `0x8908E8`: its destructor `0x417A40`, the advance `0x4176C0` and an empty slot; the renderer's update calls the advance through it (`0x41A675`), the minutes' carry `0x416F00` has no caller but the advance, and the advance scales its time by a rate, so a rate of 0 holds the clock.
- Each engine makes the clock anew: the engine's destructor (`0x60D540`, at `0x60D63F`) destroys it through `0x417610`, and the engine's constructor makes it again (`0x417560` at `0x60B06B`) with both rates 1.0 before it sets the date and the time (`0x417A00`); so a load and a new game start their clock at the rates 1.0.
  **Seen**: docs/re/evidence/daynight.md, "Clock rates reset on in-game load".
- The rates have two setters, `0x417640` for the day's (`+0x10`) and `0x417680` for the night's (`+0x14`), each of which makes a rate below 0.2 or above 5.0 1.0.
  The stats' recomputation (`0x5796A0`) of the local player's hero calls both setters with 1.0 (`0x579C58` to `0x579C6D`, the 1.0 loaded into `EBX` at `0x579935`).
  Then, in its switch over the items' effects 801 to 869 (`0x57A5AC`, the byte table `0x57D5F4`), the effect 850 (`0x57AB65`) takes a tenth of its value (the float `0x890D9C`) off the night's rate and the effect 851 (`0x57ABC4`) a tenth off the day's, each through its setter.
  So in play the rates lie from 0.2 to 5.0, both 1.0 without the effects 850 and 851, and every recomputation of the hero's stats sets them anew; only a write past the setters, as the driver's, makes one 0.
  **Seen**: docs/re/evidence/daynight.md, "Clock rates reset at stat recomputation and held at 0".
- The scripts' timers count the clock's minutes and nothing else: `0x416F00` runs them only when its seconds carry into a minute (docs/re/netscript.md, "`SetTimer`'s minutes and the calendar"), so a clock that stands runs no timer.

## The phases

The renderer holds four times in minutes of the day, which its set-up writes (`0x417F00`): 200 (03:20, `+0x12E4A`), 320 (05:20, `+0x12E4C`), 1220 (20:20, `+0x12E4E`) and 1340 (22:20, `+0x12E50`).
With `t` the minutes of the clock (hours × 60 + minutes):

| Phase | `t` | The night's level `N` | The sound manager's phase |
|---|---|---|---|
| Day | 320 < `t` < 1220 | 0 | 0 (event subtype 1) |
| Dusk | 1220 ≤ `t` ≤ 1340 | (`t` − 1220) · 2.125 | 1 (subtype 2) |
| Night | `t` < 200 or `t` > 1340 | 255 | 2 (subtype 3) |
| Dawn | 200 ≤ `t` ≤ 320 | (320 − `t`) · 2.125 | 3 (subtype 4) |

`0x41C2D0` sets the level `N` (`+0x12E54` of the renderer, 0–255, using the float factor `2.125` at `0x8909AC`, truncated) and the renderer's flag `0x20` (set outside Day), using the same strict and inclusive minute bounds as the table.
`0x41BA60` (Day, `320 < t < 1220`), `0x41BAB0` (Night, `t < 200` or `t > 1340`), `0x41BB00` (Dawn, `200 <= t <= 320`) and `0x41BB50` (Dusk, `1220 <= t <= 1340`) test the four phases; minute 200 (03:20) is Dawn and minute 1340 (22:20) is Dusk, not Night.
When the phase changes, `0x41A4F0` posts the engine's event of type 3 with the new phase's subtype (the sound manager keeps it at `+0xA34`; docs/re/sound.md: the night's ambient loops at 1 and 2, no music at 2), except on Dawn to Day when `renderer + 0x10` is 0 after `0x41C2D0` clears flag `0x20` (`0x41A6D8`–`0x41A6DD`).
On the Day to Dusk (1 to 2) and Night to Dawn (3 to 4) transitions alone (`0x41AD64`–`0x41AF30`), `0x41A4F0` sends every Vampiress (`0x4286E0`, types 6 and 7) creature event `0x115` with `+0x1C` = 1 (`+0x14` = 1 at dusk, 0 at dawn; `+0x18` = 1), which calls `0x5796A0(0, 1)` without making a ring or changing form (`0x53066C`–`0x530686`; docs/re/arts.md, "The Vampiress's").
Because neither `0x5796A0` nor any of its callees reads the clock phase or night level when computing stats, that dusk/dawn broadcast is a no-op in 2.28.
The weather handler `0x419A70` has a dead `case 8` (a non-zero value writes `+0x12E54` unclamped and sets flag `0x20`; zero clears flag `0x20` and mistakenly zeroes `+0x9DBC` instead of `+0x12E54`), which no caller in `Sacred.exe` (neither `0x41C2D0`, nor any script, nor the console) ever constructs or sends (docs/re/weather.md, "`cEventWeather` and its kinds").

## The light

The colour that a point of the world takes (`0x41B510`, which the world's passes call with a point of the screen, `0x62DD00` among them) supplies the vertex colours of sprites, miniatures and liquids and the directional light `g` of models, multiplied into the art via `MODULATE` (docs/re/drawing.md, "The models' light"; docs/re/liquids.md, "The surfaces").
That colour comes from the lights around the point and from `N`:

- **The light's level** at the point starts at 32; every light source of the world (a table of `{x, y, radius}` in unzoomed screen pixels at zoom 1, centred at `(512, 384)` on camera `[renderer + 4, +8]`, found through a spatial grid) whose radius reaches the point adds its radius less its distance, at most 223 each, and the sum stops at 255.
  The distance is taken in those unzoomed (zoom 1) screen pixels, both axes alike: `√(dx² + dy²)` of the integer differences, by the fast inverse square root (`0x5F3759DF` and one step of Newton's) and its reciprocal, truncated (`0x41B510`).
  In a dungeon `0x41D860` takes the distance in the same unzoomed screen pixels, and the level picks the grey ramp, with no `255 − N` added.
  All world-geometry callers (ground `0x62B311`, liquids `0x62E220`, sprites `0x63054E`, miniatures `0x630EB0`, models `0x41B3C0`/`0x41B4A0` and footprints `0x41EC20`) pass unzoomed zoom-1 screen coordinates to `0x41B510`, so a light covers `radius / zoom` pixels on the zoomed screen and stays locked to the world (only screen-space rain and snow in `0x4190D0` pass raw screen coordinates).
  The table is filled anew every frame as the draw lists are drawn (`0x418FB0` swaps it in), holding up to 1,024 sources whose unzoomed integer radius is above 10 (`0x41B170` from zoom-1 isometric pixels, or `0x41B200` from world coordinates at ground height 0).
  Static objects of the draw lists whose type carries flag `0x20000` (`items.pak +0x00`) register their type's radius (`items.pak +0x32`: the invisible `SimpleLightTiny`, `Small`, `Medium` and `Big` statics of radii 220, 300, 450 and 600, and light miniatures, docs/02 §6.1).
  A static object enters the draw lists only while `Static.PAK +0x08 & 0x290` is 0 (and its building mask shows when bit `0x8` is set, `0x62AE90`).
  The 1,188 `SimpleLightTiny`, `Small`, `Medium` and `Big` statics (flags `0x0` or `0x8`, `sprite` 0) queue as kind-1 sprites because `0x62AE90` does not test `sprite != 0`, and `0x62FF60` (`0x630260`–`0x630290`) and `0x62E410` (`0x62E646`–`0x62E672`) register `0x41B170` before seeing `sprite == 0`.
  The 31 FX-type statics placed in `Static.PAK` cell chains across 20 sectors (`778` `FX_FIRESTRIKE`, `799` `FX_FREEZE`, `897`–`899` `FX_TRAP04_FIRE2..4`) all carry bit `0x10` (`0x10` or `0x410`) and are skipped by `0x62AE90`'s `0x290` gate, so they give no static light (**confirmed** on `Static.PAK` and `Items.pak`).
  Light miniatures (`0x20000`) register their light at `(trunc(static.x + cell_w / 2), trunc(static.y + cell_h / 2))` (`s / 2` for still miniatures; `0x630C6D`–`0x630CA5`, docs/re/drawing.md, "The miniatures").
  FX objects register lights through `0x5A9C50` → `0x41B200` using their particle system's radius at `+0x9C` rather than `items.pak +0x32` (docs/re/effects.md, "Lights").
  Both object-draw passes (`0x62FF60` at `0x631358`–`0x63138B` and `0x62E410` at `0x62F713`–`0x62F748`) register a creature's light (type flag `0x2`) through `0x41B200(x, y, r)` at ground height 0 (`z = 0.0` at `0x41B24E`), only when the creature is drawn.
  A creature on a building floor hidden by its building's state is skipped (`0x62AE90`, `0x631300`–`0x631345`, `0x62F6E0`–`0x62F700`) and gives no light.
  The radius comes from `0x54A7B0`, which returns 0 except for a player's hero (`+0x200` bit `0x40`), a local-player follower (`+0x1F4` flags `0x104`, a hire setting `0x100` at `0x54D0A2`, whose master `+0x251` is the local player; `0x54A7DE`), or an owned creature (`+0x200` bit `0x8`, owner id 1 to 16 at `+0x1EC`).
  For an owned creature, `0x54A7B0` resolves to the owner creature first and then runs the same calculation.
  For every creature that passes that gate (hero, follower or resolved owner), the base radius in a dungeon (the renderer's `+0x9E0C`, below) is 200 at any hour, or 300 with a lit torch (`TORCH_SMALL_ON` `0x1600` or `TORCH_LARGE_ON` `0x1601` among the 19 slots from `+0x1A4`).
  Outdoors it is 700 by day, and while phase flag `0x20` is set `1000 − (N · 700) / 255` in unsigned integers, doubled for creature type (`+0x10`, docs/02 §6.1) 5 (Wood Elf) or 7 (Vampiress night form), then increased by `r >> 1` (half, rounded down) with a lit torch (`0x54A9B9`).
  Both dungeon and outdoor paths then query item effect 865 (`0x361`, text 1133) via `0x570ED0(0x361, 0)` at `0x54A9C3`, returning `trunc(r + r · v · 0.01)` (`0x890CB0` = `0.01f`) when non-zero; if zero and the resolved creature itself has `+0x200` bit `0x8` with `+0x1EC` in 1 to 16, it queries the owner's effect 865.
  At the render thread's 53-bit precision, the float `0.01` makes whole percentages fall slightly short: 1,000 at 15 % is 1,149.
  The owned creatures are the mounts: when a rider mounts a horse (`0x4266F0`, `0x5559E0`), the horse gets `+0x200` bit `0x8` with the rider's id at `+0x1EC`, the rider gets `+0x200` bit `0x4`, and `0x5FC8B0` unlinks the rider from the world's cell object list while `0x555300` attaches the rider to the horse's slot `0x12`.
  Only the horse enters the draw lists, so `0x54A7B0` runs once (resolving from the horse to the rider) and registers a single light circle (**seen**: mean brightness across rings 40 to 300 pixels matches the rider on foot within 3 of 255; docs/re/evidence/daynight.md, "Ridden horse light beside the rider on foot").
- **By night** (flag `0x20`) the colour is a ramp of that level, built at the set-up from the setting `NIGHT_DARKNESS` (`Settings.cfg`, 50; `0x81D7A0` reads it as a fraction, 0.5, a value above 1 taken as 0): red and green `64 + 64·d + level/4`, blue `64 + 64·d + level/3`, with `d` the fraction.
  With 50 the dark far from any light is (104, 104, 107) and the brightest (160, 160, 181), a grey turning blue near a light.
- **Between**, each channel of that ramp has `255 − N` added, up to 255: so the day (`N` 0) is white, the night (`N` 255) the ramp, and the dusk and the dawn pass between them in two hours.
- **In a dungeon** (the renderer's `+0x9E0C`), at any hour, the colour is a second ramp, grey, `(blue ramp) · 0.75 + 64`.
  The flag is set (`0x625290`) when `0x63D180` finds the hero's sector a dungeon by `0x622E20`, whose answer is cached in bit `0x8000` of the sector object's `+0x30`.
  The sector's record at `+0x17C` of its object (whose `+0xEF` and `+0xD7` give the region's music and area, docs/re/sound.md) has a bit mask at `+4` and four 28-byte entries from `+5`, and the sector is a dungeon when an entry whose bit is set starts with word 4.
  That record is copied from `sectors.keyx +0x1E9`, putting the mask at `+0x1ED` and the entries from `+0x1EE` (docs/02-data-formats.md §5.1; docs/re/weather.md, "How the weather is chosen"): 2,428 sectors, including 541 of the 562 sectors with dungeon music.

**The glows.**
By night (the renderer's flag `0x20`) or in a dungeon, the passes that draw miniatures (`0x62FF60` for the draw lists, `0x62E410` for liquid cells, docs/re/drawing.md) draw a glow right after every miniature of type flag `0x20000` (the lamps `MiniObjTex20`, `21` and `22`, with 2,440, 60 and 135 placed).
The glow uses `PARTICLE_GLOW01` (16 × 16, white, alpha up to 153) over a quad whose corners move out by the miniature's size, three times its size across and down about it.
It draws in the miniature's states, alpha-blended (`SRCALPHA`, `INVSRCALPHA`), without the depth test and filtered linearly (`0x643470`: state `0x800` is the linear filter; `8` and `0x10` make either blend factor `ONE`).
Its vertices' colour is (255, 236, 149) with an alpha of `N`/2 (`N << 23 | 0xFFEC95`), and in a dungeon (255, 218, 43) at 64.
A sprite drawn after a lamp lies over its glow, opaque texels hiding it and faded texels letting it through by their transparency (**seen**: docs/re/evidence/daynight.md, "Lamp glows behind sprites and faded crowns").
The two passes draw a miniature and its glow with the same code, and take a sprite or a miniature of that flag as a light (`0x41B170`, above).
A hero's radius of 700 (`0x54A7B0`, its light's, "The light's level" above) becomes 1000 − `N`·700/255 while the flag `0x20` is set.
