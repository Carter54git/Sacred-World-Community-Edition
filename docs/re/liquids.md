# Liquids: water, lava and sulphur

The cells' natures and the material table are in [docs/02 §5.2](../02-data-formats.md#52-a-sector-in-sectorswldx-the-32-b-floor-cell).
Status: **confirmed** on the code unless marked otherwise.
Implemented in `opensacred-game` (`liquids`) (generated from the code's citations of this note).

## Materials

The client loads 14 liquid materials at `0x4189DF` (in `0x417F00`, singleton `0x417E70`) into records of `0xD8` B from `this + 0x91E8`: the handles of up to 50 frames, `+0xC8` the frame count, `+0xCC` a byte (1 for the clear waters), `+0xD0` an int, and `+0xD4` a byte (1 for the five lavas and the sulphur, 0 for the waters; unread in 2.28).
The table of series and values is in docs/02 §5.2.

## Which material a cell takes

Both loops of `0x62DD00` (the second layer at `0x62DDD7` and the surfaces at `0x62E0E2`) resolve each liquid-cell entry's 3 × 3 sector slot (`+0x14`) through `view + 0x970B0` and dereference `*(sector + 0x17C)` to reach the 256-byte sector information record (copied from `sectors.keyx +0x1E9`, docs/02 §5.1).
By the cell's nature (`+0x1F & 0xF0`), `0x90` takes the material index at `+0xF7` of that record (`sectors.keyx +0x2E0`) and `0xA0` the one at `+0xF8` (`+0x2E1`); any other nature draws no liquid.

## Frames over time

If the animation is on (the byte at `0x182EE78`, the first field of the settings object, which the `DETAILLEVEL` handlers at `0x717E08`…`0x717EF9` set to 0, 1 or 2, is 1 or more; the GOG `Settings.cfg` has 2), `0x62DD00` (`0x62E138`–`0x62E1AF`) computes the frame from the render timer (`0x6413E0`, updated by `0x641520`):

```
ms    = counter · 1000 / frequency          (0x6413E0's timer, _allmul and _alldiv)
phase = (ms >> 1) & 0x3FF                    (0 … 1,023)
frame = (int)(phase · frames · (1 / 1024))   (the float at 0x890710)
```

Because `phase · frames` (at most 51,150) is exact in float and `0x890710` is exact `2^-10`, truncation toward zero (`0x84A1F4`) matches integer `(((ms >> 1) & 0x3FF) · frames) / 1024` bit-for-bit.
Every material runs through its frames once in 2,048 ms, whatever their count: 24.4 frames a second for the 50-frame series, 9.8 for the 20-frame ones.
With the animation off (`DETAILLEVEL` 0) the frame is 0.

## Mapping

The vertices of a liquid cell come from a template at `+0x80E40` of the view built in `0x624A00` (`0x624BB2`–`0x624C92`): 4 × 4 sub-cells of 4 vertices of 32 B (XYZRHW, diffuse `0xFFFFFFFF`, UV), the UV stepping by 0.25 (the float at `0x8907C4`) along each axis.
A cell takes sub-cell `(cx & 3) + (cy & 3) · 4` (`0x62E1AF`–`0x62E1DF`), where `cx` is the sector column (`+0x0C` of the liquid-cell entry) and `cy` the sector row (`+0x10`), so a frame spans 4 × 4 cells with `cx` mapping to `u` and `cy` to `v`.
For sub-cell `(i, j)`, the four vertices carry UVs `(i · 0.25, (j + 1) · 0.25)` at left, `(i · 0.25, j · 0.25)` at top, `((i + 1) · 0.25, (j + 1) · 0.25)` at bottom and `((i + 1) · 0.25, j · 0.25)` at right, placing `(0, 0)` at the top corner of cell `(0, 0)`.

A second template at `+0x81640` of the view (`0x624CA2`–`0x624D7E`) has 2 × 2 sub-cells with the same corner orientation, UV stepping by 0.5 (the float at `0x890670`) and diffuse `0x00AAAAAA`; the pass at `0x62DDD7` fills it only for materials with `+0xCC` set (the clear waters) using sub-cell `(cx & 1) + (cy & 1) · 2` (`0x62DE3B`–`0x62DE5C`): the second layer below.

## The surfaces

In `0x62DD00`, a cell's surface is a strip of four vertices, left, top, bottom and right, at the cell's position on the screen plus the four offsets of a diamond at `+0xA90` of the view: no height is added, so the surface lies flat at height 0 while the bed lies at its heights (`+0x10`…`+0x13`, docs/02 §5.3).
Each corner's alpha is its own corner's bed height times the material's int at `+0xD0` (docs/02 §5.2), held to 0…255: under the waters of −12, clear over a bed at 0 or above, 60 at −5, 120 at −10, 180 at −15 and opaque from −22 down (from −11 for `F_WATER`, −24); the liquids of −255 (the lavas, the sulphur, `E_WATER`) are opaque over any bed below 0 and clear at 0.
So a pond is clear at its shore, where the bed comes up to 0, and as deep as its bed is opaque.
Its colour is white, or while the renderer's flag `0x20` (the night) or the dungeons' `+0x9E0C` is set, the light at the corner's point of the screen (`0x41B510`, docs/re/daynight.md).
It is blended by its alpha (`SRCALPHA`, `INVSRCALPHA`), filtered linearly, with the frame of the moment bound per cell (`0x628F90`).

At `DETAILLEVEL` 2 (`0x62DD56`), before the surfaces, the clear waters (`+0xCC`) have a second layer: the cell's own ground quad, on the bed, each corner moved 0.2 pixels inward over the zoom, with the 2 × 2 template's coordinates, added to the frame (`ONE`, `ONE`), its grey at each corner `clamp(−8 · h, 0, 255) · (255 − N) >> 8` for the bed's height `h` and the night's level `N`.
The pass binds no texture of its own for it: its quads and the surfaces' go into one batcher (`+0x818C0` of the view), which draws its quads with the texture that `0x628F90` last gave it, and only the surfaces call `0x628F90`, with the frame of the moment of their cell's material.
The second layer's quads are flushed (`0x62E0A3`) before the surfaces' first call, so they take the frame that the batcher kept from the frame before: the frame of the moment then of the material of the last liquid cell drawn (none at the very first frame).
So the second layer shows the water's own frames, mapped a frame over 2 × 2 cells, a frame of the clock behind the surfaces.
The view's constructor (`0x624A00`) also loads 32 textures `CAUST00` to `CAUST31` into handles at `+0x81840` that nothing else names: loaded and never bound.
When no liquid cells are drawn (`+0x80E3C` is 0), `0x62DD00` exits early before testing `DETAILLEVEL` (`0x62DD50` → `0x62E3FD`) and passes count 0 and the view's isometric position (`+0x14`, `+0x18`) to `0x690690` on the sound-manager singleton `0x6770E0()`.
When liquid cells are drawn at `DETAILLEVEL` 0 or 1 (`0x62DD5E`–`0x62DD60`), `0x62DD00` skips `0x690690` altogether so the sound manager keeps its previous count until all liquid cells leave the view.
At `DETAILLEVEL` 2, at the end of the second-layer loop before its flush (`0x62E009`–`0x62E093`), `0x62DD00` passes count 0 and `(0, 0)` to `0x690690` if no clear-water cell (`+0xCC`) was drawn.
Otherwise it passes the total drawn liquid cell count (`+0x80E3C`) and a unit-mixed sum over clear-water cells divided by that total count and projected via `0x622620` (docs/re/sound.md, "Ambience").
The pass draws the cells of the view's table of liquid cells and no others (`+0x3FF2C`, counted at `+0x80E3C`), which the row walk fills as it meets each liquid cell (docs/re/drawing.md, "The liquid cells").
It leaves out a cell of the material 13 while the building at the global cell (3563, 1336) has the state 2, so the drained basin of sector 55,20 and the pools of 29,72 and 30,72 have no surface then and count for nothing in the loops' place (**confirmed** by code; **seen**: docs/re/evidence/drawing.md, "The drained basin of 55,20").
