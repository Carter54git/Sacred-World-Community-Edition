# The evidence of docs/re/items.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## The Collect button's pressed image

**Seen** 2026-12-09 for #4763 under the driver of #448 (a Seraphim's new game on bronze at the start, 50,39):
- the probes: the button's press `0x72B61D` with its flags `+0x10`; the hero's test `0x530C9F` with its AI's state and action, and its sending of the message `0x530D20`; the kernel's queueing `0x8094B7` with the due time and the delay; its update's tests `0x80925F` and deliveries `0x80926F` with the due time and the clock;
  the controls' receive `0x731D2C` with the message's kind and flag and the control's flags; the world's tick `0x60F130`; the engine's sender `0x618BA1`;
- the clicks by the driver at the button's middle, (514, 756), some followed by a frame asked at each of the next 6 to 14 flips, the button's 36 × 26 pixels cropped from each and compared;
- four presses that the hero did not refuse, idle or striking in the AI's state 0: each set the flag `0x10` of the flags `0x8000005` among a tick's deliveries, and the hero queued the message in the same tick, due 0.150000 s after the frame's clock;
- the message reached the button 266, 233, 233 and 199 ms after the press, at the second tick after it where the ticks were traced (100 to 133 ms apart), and found the flags `0x8000015`;
- the frames showed the image 135 from the frame after the press's tick to the frame of the message's tick and 134 at the next, 8 and 7 frames under the frames' capture, which held the game near 30 frames a second;
- a press while the hero walked to strike a goblin (the AI's state 4, its action 0): the hero sent nothing, and the button stayed down 3.1 s and 174 frames, until the next press found the flags `0x8000015`, cleared the flag and sent nothing; the press after it, the hero still in the state 4, left it down again;
- the key A three times: the engine's sender and the hero's message each time, no press of the button; the messages came 217, 233 and about 216 ms later, the first finding the button that the refused press had left down and letting it up (135 to 134 in the frames), the others finding it up (`0x8000005`), the frames unchanged.

The claims it bears: docs/re/items.md, "The automatic pick-up (the AI's state 12)".

## The sword 1712 raised by a forced drop

**Seen** 2026-12-13 for #5117 under the driver of #448 (a Seraphim's new game on bronze at the start, 50,39).
- The setup: the hero raised to the level 14 by the driver's `level`, then the driver's `item 1712`, the hero's own drop of the type (`0x559BF0` with the hero as the creature and the killer); then the level 40 and `item 1712` again.
- The probes: `0x55B9A4`, the forced unique's raise, with `ECX` (its `ℓ`) and the stack's `+0x1C` (`lo`); `0x55BA03`, the call of `0x5C29A0`, with the level and the difficulty pushed;
  `0x5C2268` in `0x5C2210`, after the level is held, with `EDI` (the level), the object's record's word `+0x18` (its byte `+0x19` the high one), its `A` (`+0x2C`), its physical and magic least and most; `0x5C25B3`, after `A` is written, with the same values.
- At the level 14: `ℓ` 30 and `lo` 14; the level 30 and the difficulty 0 pushed; in the raise the level 30, `+0x19` 30, `A` 50, the physical 23 to 35 and the magic 16 to 25; after it `A` 51 and the damages unchanged.
- The sword taken up and hovered in the backpack: its tooltip showed the level 30, the least level 22 in red, `A` 51, the physical 23 to 35, the magic 16 to 25, its two sockets empty and the price 2947.
- At the level 40: `ℓ` 30 and `lo` 40; the level 45 pushed; in the raise the level 45 and the same values before; after it `A` 69, the physical 32 to 49 and the magic 22 to 35.

The claims it bears: docs/re/items.md, "The levels every reader sees" and "The sword 1712 raised".

## A drop in flight as its sector left

**Seen** 2026-12-14 for #5003 under the driver of #448 (a Seraphim's new game on bronze, `god on`, at 3440,2600 in 53,40).
- The setup: a goblin warrior 76 spawned hostile and immortal two cells east of her (id 1012), the driver's `drop 3 --id 1012`, which threw two drops (1163, of the type 5171, and 1187, gold 40), and the hero at once to 53,43, back to 53,40 8 s later.
- The probes: the flight's step `0x44DFE0` with the item's id `+0xC`, its height `+0xD4` and its upward speed `+0xBC`; the exit's call of `sdk_DESTROY` `0x495E7B`.
- The gold's last step before the exit at the log's 634.375 s, 0.27 s into its flight, at the height 40.97 and the speed 112.47; the exit of 53,40 at 634.442, which destroyed neither drop.
- No step of either drop while 53,40 stood idle; the sector came in again at 642.756, and the gold's next step at 642.757 found the height 42.84 and the speed 107.6, one frame's step on from where it stood.
- The gold landed about 1.0 s later, at about 643.78.

The claims it bears: docs/re/items.md, "On the ground".

## Six muskets 1853 made at the level 1

**Seen** 2026-12-20 for #5802 under the driver (docs/03 §3.8), in a Dwarf's new game on bronze, the hero of the level 1.
- The driver's `item 1853` six times, the hero's own drop forced to the type; the preset `item` and a probe at `0x5D5702` (the worth in `EAX`, the made record at `ESI`: its flags `+0x04`, its levels `+0x14` and `+0x18`, its damages `+0x1C` to `+0x2A`, `A` and `D`).
- Each call of the maker: the level 1, the key 0 and the type 1853.
- Each record: the flags `0x91401F00`, the level asked 1 and the level 1 (`+0x19`), `D` 0.

  | Worth | The physical | The fire | `A` |
  |---|---|---|---|
  | 679 | 18 to 21 | 0 | 6 |
  | 687 | 18 to 21 | 0 | 0 |
  | 799 | 14 to 17 | 3 to 4 | 0 |
  | 719 | 18 to 21 | 0 | 6 |
  | 832 | 18 to 21 | 0 | 10 |
  | 647 | 18 to 21 | 0 | 0 |

The claims it bears: docs/re/items.md, "Example: a base musket".
