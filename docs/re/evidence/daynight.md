# The evidence of docs/re/daynight.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## Clock rates reset on in-game load

**Seen** 2026-11-23 for #3492 in the running original under the driver: the rates that the driver had set to 0 were 1.0 again after an in-game load, the same clock's address reused.

The claims it bears: docs/re/daynight.md, "The clock".

## Clock rates reset at stat recomputation and held at 0

**Seen** 2026-11-23 for #3492 in the running original under the driver: an effect given to the hero and its end each reached `0x579C58`, and the rates that the driver held at 0 were 1.0 at that frame; between two such recomputations the rates 0 held the clock (12:11 for 40 s, 08:06:20 for minutes).

The claims it bears: docs/re/daynight.md, "The clock".

## Lamp glows behind sprites and faded crowns

In the running original on 2026-11-27 (#3907, the Daemon at 3799,97 and 3799,98, the detail 2, zooms 1 and 2) no lamp's glow could be made out by the barrels, the columns about her fading as she stood among them, so the original's look of that place is not seen; there the top of a faded column before her own staff's glow 776 lay over the glow and dimmed it, as the original draws a sprite after an effect over it.
**Seen** 2026-11-27 for #3918 in the running original by night outdoors (the detail 2, zooms 1 and 0.5; at each place a frame by night and one by day with the hero where he stood, compared texel by texel for the glow's yellow, which the night's frame alone holds; the lamps and the fading sprites before them found by a scratch scan of `Static.PAK`'s chains and `mixed.pak`'s sprites):
- at 3181,2808 of 49,43 the glow's yellow lay on the ground about the lantern and on the hero, who stood behind the lamp and so was drawn before it, and stopped at the edge of the crown of the tree `CW_Tree 05(B)` of 3181,2811, drawn after the lamp and faded about the hero;
- at 3370,2537 of 52,39 the lantern `LATERN03A`, next after the lamp's miniature in its cell's chain, showed none of the yellow that lay on the column `RUIN026` behind them;
- at 2377,2189 of 37,34, whose glow's middle lies under the dense crown of the tree `Tree1` of 2383,2195, drawn after it, the hero stood behind the crown at 2375,2189 and 2377,2188 and it faded about him: no yellow showed through the crown, whole or faded, but at the top of the glow's quad, which the crown does not reach.
So a sprite drawn after a lamp lies over its glow, the whole texels hiding it and the faded ones letting it through by what they let through; near those lamps the crowns stood at the outer alpha of their fade (214 of 255, docs/re/drawing.md, "The trees about the heroes") and let through too little to be made out, and at none of the three could the hero stand close enough to the lamp for its glow to lie in the deep hole about his point.

The claims it bears: docs/re/daynight.md, "The glows".

## Ridden horse light beside the rider on foot

**Seen** 2026-11-19 for #2909 in the running original by night (a Seraphim of level 1 at 23:30 by her start, on a horse 551 and then off it at the same place): although `0x54A7B0` gives a ridden horse its rider's radius, the light about her was the same, the mean brightness in rings 40 to 300 pixels about her feet within 3 of 255 of each other.

The claims it bears: docs/re/daynight.md, "The light".
