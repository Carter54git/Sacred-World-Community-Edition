# The evidence of docs/re/movement.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## The Dwarf's cave mouth

**Seen** 2026-12-12 for #5060 under the driver of #448, in one run of the program: the Dwarf's new game on bronze, the god mode, the zoom 2, the hostile creatures within 10 cells killed by the driver's `kill`, the hero put by the driver's `cell`.
The cave mouth is the trigger `tpreinHQ_HE_3_3_1`'s, its box the one cell 3436,2733 of the ground; `bin/treppe.bin` sends 3436,2731, 3436,2732 and 3436,2733 of the ground to 3436,2731.

The cells by `cell-info`:

| Cells | Ground byte | Flags | `0x636C10`, `0x4EBCA0` for the hero |
|---|---|---|---|
| 3436,2731, 3436,2732 | `0xB1`, a mass | 0 | neither |
| 3436,2733, 3436,2734 | `0xB0` | 0 | both |
| 3435 to 3437,2730, 3435,2731, 3437,2731, 3435,2732, 3435,2733 | `0xB1`, a mass | 0 | neither |
| 3437,2732, 3437,2733, 3435,2734, 3437,2734 | `0xC1`, a mass | 0 | neither |
| 3436,2735, 3437,2735, 3436,2736 | `0x40` | 0 | both |
| 3447,2736 | `0xD2`, a wall | 0 | neither |
| 3446,2736 | `0x31`, a mass | 0 | neither |
| 3447,2737 | `0x40` | 0 | both |

No cell of these has the flag bit 2, so no trigger of the scripts' tree bears on them.

Traced: the cell that the order's search finds before the table (`0x6170DB`: x, y, floor), the event that `0x617030` sends on (`0x617250`: the type `+4`, the point `+0x18`, `+0x1C`, the floor `+0x24`), `0x4F7710` (the walker, the place of four words and the last argument, and its answer), `0x4F8AF0` (its answer), the branch with no way (`0x4FB44A`), each cell of its line (`0x4FB64B`) and its search's way found to the last cell that passed (`0x4FB6A7`).

- The cursor over the pixel of 3436,2733 showed the hand; over those of 3436,2732 and 3436,2731 and over the cave's dark mouth, the arrow.
- Each click on the hand found 3436,2733 of the ground and sent the order to the point 184421,146587, the centre of 3436,2731.
- From 3448,2737, four clicks: each time `0x4F8AF0` answered 0, the line with no way tested 3447,2736 alone, the search to the hero's own cell answered 0, and `0x4F7710` answered 0; the hero stood at 3448,2737.
- From 3433,2745, one click: the same, the line's one cell 3433,2744; the hero stood.
- From 3438,2742: `0x4F7710` answered 1 at the order with no search; at 3437,2739 its search again answered 0, the line with no way ended at 3436,2733 against the target 3436,2731, the search to it answered 1 and `0x4F7710` −1; its next searches, toward 184421,146695 (the centre of 3436,2733), answered 1; on 3436,2733 `OMO-1tpreinHQ_HE_3_3_1` ran and the teleport put the hero at 5863,3886, 1.7 s after the click.
- From 3436,2738: `0x4F7710` answered 1 at the order with no search; at 3436,2735 the same as from 3438,2742, and the teleport 0.8 s after the click.
- From 3448,2737, a click on 3436,2734, which the table lacks: the order's point 184424,146750, in 3436,2734, `0x4F8AF0` answered 1 and `0x4F7710` −1, its next searches toward the cell's centre; the hero ran by 3444,2737, 3440,2738, 3438,2736 and 3436,2735 to 3436,2734 in about 2 s and stood there.

The claims it bears: docs/re/movement.md, "The cursor's point".

## Creatures of an idle sector

**Seen** 2026-12-14 for #5270 under the driver of #448, in one run of the program: the Seraphim's new game, the god mode, the hero at 3236,2511 in the sector 50,39.
Watched: the thieves 703 (the type 313, level 2) at about 3246,2494 in 50,38 and 705 (313, level 1) at about 3250,2512 in 50,39, the start's creatures, which wander about their cells.
Traced: their updates `0x5375C0` (the creature and the time handed), their taking off the timer `0x640620` and their putting on it `0x640640`.
The hero was sent to 3232,2656 in 50,41 by the driver's `sector`, so that both sectors left the 3 × 3, and brought back to 3236,2511 by its `cell`.

- While the hero stood by them, each thief's update came every 6 or 7 frames, with 0.100 or 0.117 s, and 703 moved a cell or two in some seconds.
- At the first leave, `0x640620` ran for 703 and then for 705 in the same frame; neither had an update for the 37.7 s away.
- At the return, `0x640640` ran for 703; the first update of both took 0.065 s, the next ones 0.117 and 0.100 s.
  703 stood at 3246,2495 and 705 at 3250,2512, the cells of their last updates before the leave.
- The driver's `effect 1 0.5 --seconds 30` on 703 raised its `A`'s factor to 1.5, read by the driver's `stats`; the hero left some 0.5 s later, again taking both off the timer in one frame.
  Through the 38.8 s away no update ran, and the factor stayed 1.5; at the return 703 stood on 3247,2493 and 705 on 3248,2515, as they had left, and their first update took 0.081 s.
  The factor fell back to 1 29.6 s after the return, 68.9 s after the effect was given.

The claims it bears: docs/re/movement.md, "The active sectors"; docs/re/spawning.md, "The sectors' functions".

## A scripted walk into an idle sector

**Seen** 2026-12-15 for #5315 under the driver of #448, in one run of the program: the Seraphim's new game, the god mode, the hero put by the driver's `cell`.
The walkers: the start script's creatures 500 (the type 687, made at 2164,3521 in 33,55) and 501 (the type 260, made at 2166,3500 in 33,54).
The function `rg5g1_ende` of the Seraphim's tree, run by the driver's `script`, queues under the anim mode two walks of each, 500's to 2165,3506 and 2068,3510 and 501's to 2166,3509 and 2068,3512, the second crossing from 33,54 into 32,54 at the column 2112.
The hero stood first at 2150,3508 in 33,54, which ran the `Init` and the `Enter` of 32,54 and read its cells, the hostile creatures within 27 cells killed by the driver's `kill` there and at 2184,3514; then at 2184,3514 in 34,54, so that the 3 × 3 was 33,53 to 35,55 and 32,54 idle.
Probed: `0x44BA12` (the objects' update taking a model away: the object's id, its place, its `+0x14`), `0x4F731A` (the moving action's stop: the id, the place, `+0x14`, the AI's state and the action), `0x59A9C8` (the queue's walk past its fifth order: the id, the place, the place noted, the count) and `0x640620` (taken off the timer); the driver's `creatures` polled 2 to 4 times a second.

- At the script's run 501, at 2166,3500, was stopped by the walk's first order: `0x4F731A` with its `+0x14` `0x480000`, the model's bit `0x4000000` clear, the AI's state 2 and the action 1; it walked from the next tick on, and 500 from the first order.
- Both walked their first walks and then west along the rows 3508 to 3511 at their walk, about 2 cells a second.
- 501 came onto 2111,3508, the first column of 32,54, some 73 cells from the hero; at its next update the objects' update took its model away (its `+0x14` from `0x4088048` to `0x88048`) and the moving action stopped it.
- From then at each tick, about every 0.1 s: the model there again as the update began (`0x4088248`), taken away, the queue's order, the stop.
  The fifth order after the stop reached `0x59A9C8` with the count 6 and the place noted 116266,188339 (in 2166,3509, the second walk's start) against its own 113320,188285; the eleventh, 1.2 s after the stop, with the place noted its own, and the walk was dropped.
  From then the moving action ran no more, and the model stayed away (`0x88248`).
- 500 did the same on 2111,3509: stopped, counted anew at the fifth order away from 116212,188178 (in 2165,3506), dropped at the eleventh, 1.2 s after the stop.
- Neither was taken off the timer (no `0x640620` for either); their updates came every 0.1 s through the watch.
- The hero then put at 2150,3508, so that 32,54 came into the 3 × 3: both stood on 2111 for the 4 s watched, the AI's state 0 and the action 0, their walks to the column 2068 gone.

The claims it bears: docs/re/movement.md, "The active sectors" and "The way's reach and its sectors"; docs/re/netscript.md, "The anim mode and the creatures' queues".

## The Mage's long bow and kite shield by their slots

**Seen** 2026-12-16 for #5421 under the driver (docs/03 §3.8): the save `all-arts-mage`, his slot 13 holding 7904; the driver's `wear` with its slots read, and a trace of `0x593320` at a shot on an immortal goblin warrior held beside him.
`wear 1733` put the long bow into the slot 12, the left hand; `wear 1200` then put the kite shield into the slot 12 too, in the bow's place; `wear 1733 --slot 13` put the bow into the right hand, the shield staying in the left.
So held, his shot asked the slot 114 at the rate 1.15, his attack speed 115: the class 7's.

The claims it bears: docs/re/movement.md, "The speed"; docs/re/equipment.md, the hands' rule.
