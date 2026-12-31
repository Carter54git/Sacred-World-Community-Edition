# The evidence of docs/re/items.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## Bounty board 4998 hover and click beside Richford

**Seen** 2026-12-28 for #7126 under the driver (docs/03 §3.8) in a Seraphim's new game of the Ancaria campaign on bronze, teleported (`god on`, `cell 1628,2706`) beside Richford (id 552, type 323, cell 1627,2706) in sector 25,42.

- `cell-info 1630,2705` showed ground cell `IND-STONE` (`0xD0`, flags `0x01`, building 313911 anchor `+3, −2`) holding object 553 of type 4998 (`TYPE_OBJECT_SCHWARZES_BRETT`) on the ground (floor 0), visible outdoors outside the building wall.
- Moving the cursor onto the board at `(643, 355)` showed `mouse_action.tga` (the open hand) and the hover highlight on the model, with no item-name label beside the cursor.
- Left-clicking `(643, 355)` walked the Seraphim on the ground to `(1630, 2706)` and opened `UI_WND_TOOLTIP` (`192,280`, `640×208`) carrying the link `goodies_ok` (function 4470).

The claims it bears: docs/re/items.md, "The walk"; docs/re/cursor.md, "The chooser's tests, in order (`0x611E70`)".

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

The claims it bears: docs/re/items.md, "The levels every reader sees" and "The dagger 1712 raised".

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

## Socket rolls in 360 boss drops

**Seen** 2026-11-01 in the original (#448's driver, a boss's 360 drops traced at `0x5D2FA6`, `0x5D2FD6` and `0x5D3027`): 42 rolls of sockets in 147 passes, 31 of one socket, 5 of two and 6 of three, and the 17 families met took those maxima.

The claims it bears: docs/re/items.md, "The sockets".

## Starting weapons' bonus slots in new games

Seen in the original's new games (#448's driver, the stats read): the Seraphim's attack speed 154, 140 and her weapon's 811 of 14, her `+0x40` 132; the Gladiator's physical ends 25.63 and 31.63, his sword's 22 and 28 and its 801 of 11 times his `a0` of 33 over 100.
**Seen** 2026-11-22 (#3372, the record probed at `0x56ACE9`): his sword 7900's record holds the ends 22 and 28 and, in its slot 0, the condition `0x4000`, the effect 801 with the attribute's byte 1 and the value 11, as its type's record of `Weapon.pak` does, whatever his level; at the level 8, his `a0` 56, his stats' physical ends were 28.16 and 34.16.

The claims it bears: docs/re/items.md, "The bonus slots in the values (`0x5796A0`)".

## Opponent-class bonuses and the purple potion in combat

**Seen** 2026-11-23 for #3480 (the driver of #448, the Seraphim of level 1 under the god mode, `a0` 22; the attacker's record read after its call at `0x56B96A`, `[esp + 0xD4]`, and the struck one's at `0x56B6D1`, `[esp + 0x144]`; the creatures made immortal by the driver):
- The attacker's: with the sword 1756 in her hand, whose slot 1 is an 801 of the condition 8 and the attribute's byte 1 of the value 18, her stats' physical ends 22 and 24 times the two multipliers' sum 1.4187; her rolled physical damage against a goblin warrior 76 (the side 8) lay from 37.25 to 39.58 in six strikes and against a wolf 512 (the side 2) from 31.54 to 33.60 in ten, the ends `(22 + 3.96)·1.4187` and `(24 + 3.96)·1.4187` against the one, `22·1.4187` and `24·1.4187` against the other, the 801 grown by her `a0` (`18·22·0.01`) added to both ends before the multipliers; her `A` 26.5 against both.
- The struck one's: with the shield 1200 in her other hand, whose slot 0 is an 810 of the condition `0x80` of the value 30, her `D` 28.4 against goblin warriors, thieves 304 and a skeleton warrior striking her in melee, and 36 against a goblin mage 127 (the mark 8, the side 8), `⌊28.4·1.3⌋`; no archer of the driver's shot at her (the dryads 218 and the thieves came to melee), so the ranged weapon's case was not staged.
- The purple potion, its effect 33 of the whole value 4 and the value 0.8 given her for 300 s by the driver's `effect` (through `0x582D50`, as the potion's use gives it; the potion itself not drunk): her record against a skeleton warrior 32 (the class 5) held the first damage multiplier's copy 1.8 against 1.0 against a goblin, her rolled physical 50.99 and 52.69 within `22·2.2187` and `24·2.2187`; her struck record against it held each resistance times `(f + 0.8)/f` of its factor `f` (her physical 15.75 against 9.46, `1.2027 + 0.8` over 1.2027) and the copy 1.8; the skeleton's record against her held its multiplier's copy 1.25 against 1.0 against a goblin, and its struck record against her each resistance times 1.25 (its physical 51.97 against 41.58), its `D` 17 either way.
  So the undead's strikes at the bearer were the stronger by a quarter of their multipliers, and its resistances to her strikes the higher by a quarter, as the code reads.

The claims it bears: docs/re/items.md, "The slots against a class of opponents (`0x568D70`)".

## A CreateObj gold pile 5135 worth 600

So a `CreateObj`'s pile, of its record, is worth 600, its amount as the pick-up adds it to the purse: **seen** in the original 2026-11-20, quest 1301's `exit1301` laid a 5135 of the gold 600 (the driver's `cell-info`), and taking it raised the purse from 0 to 600.

The claims it bears: docs/re/items.md, "The worth of an item (`0x5D3AB0`)".

## Made item names of gloves 1221 and 40 boss drops

**Seen** 2026-10-29 in the original (#448's driver, `trace` of `0x44A1B0` and the record at `0x5C3130`): three gloves 1221 made by `item 1221` took `EWT_Handschuhe`, then `Gen_st_gi_Handschuhe`, `Gen_st_gi_Handschuhe1` and `Gen_st_gi_Handschuhe`; a boss's 40 drops took the names of their records' families and qualities, as `Gen_kl_fe_Guertel1` of a belt of the quality 5, `Gen_gr_ph_Ring1` of a ring of 14 and `Gen_st_ph_Dolch3` of a dagger with bonuses.

The claims it bears: docs/re/items.md, "The made item's name (`0x5C3130`)".

## Mage's staffs named by number at levels 1 and 25

**Seen** 2026-11-23 in the running original (#3525, the driver of #448, its `item` at the hero's levels 1 and 25, probes of `0x5C38CC` for the root, `0x5C2E6D` for the values' quality word `+0x04` and their first slots from `+0x4A`, `0x5C3976` for the buffer after `0x5C2E50`, `0x5C39B2` for the key set and `0x5C39ED` for the type's own key), some 30 staffs of the roots 1715, 1850, 1876 and 1878 through the staff's branch and 17 that missed it:
- every one that reached the staff's branch had the quality 0 in its values' bits 16 to 19, so the band 0 alone was seen;
- the root 1876 (the types 1876 and 2662, seven staffs) kept its type's own key at `0x5C39ED`, never the number;
- the roots 1715, 1850 and 1878 wrote the number of their first slot's group: the spell 28 or 1 (the group of the offset 8) gave 2658 three times, the spell 16 or 25 (the offset 4) 2654 three times, the spell 11 (the offset 12) 2662 once, the spell 30 or 32 (the offset 16) 2666 three times, each with one slot of the ten effects, so `c` 1 and no step; a first slot of the effects 806, 807, 808 or 813, of none of the groups, gave `EWT_MAGIERSTAB`, as all those made at the hero's level 1 did;
- the key set was the hash of the number's text (`0x845774E5` for 2658, `0x845774E1` for 2654, `0x84577550` for 2662, `0x84577554` for 2666), and on Alt the staff of 2658 showed the text of the type 2658's name, the generic staffs beside it the generic name;
- the types 1715 (six staffs) and 2014 (eleven), both of the quality 15 in their records, never reached the staff's branch, and the labels and the hand's name of 2014's showed its type's own name: the maker leaves them as they are (**hypothesis**: by the quality 15 of their records, not read in the maker).

The claims it bears: docs/re/items.md, "The made item's name (`0x5C3130`)".

## A hired follower's kills calling the drop

**Seen** 2026-11-18 (#2804): a creature hired by the driver's `hire` killed two hostile goblins beside the hero, and each death called the drop with the follower as its killer, the second making a gold pile.

The claims it bears: docs/re/items.md, "Who drops".

## One jewel in 1,000 drops of one goblin warrior

The same holds over its deaths: the driver's `drop --id`, which makes one creature drop again and again, made one jewel in 1,000 drops of a goblin warrior of level 10 and the dagger 24 times (2026-10-23, #610).

The claims it bears: docs/re/items.md, "A pass: what it makes".

## Drop flights starting at height 0 on low and high ground

**Seen** 2026-12-04 in the running original (the driver of #448; `load all-arts-gladiator` at 4133,2657 at 12:00 under the god mode, where the ground stands at 0; three rounds of six goblin warriors 76 of level 1 spawned hostile at +3,+0 and killed by the driver's `kill`; the flight's step `0x44DFE0` probed at its entry for the object's flags `+0x14`, its height `+0xD4` and its vertical velocity `+0xBC`, and the death's maker `0x559BF0` traced): eight drops each took their first step 4 to 6 ms after the maker's call, at the height 0 and the vertical velocity 190, the gravity −290.81, their flags `0x100000` at that step and `0x4100000`, the model loaded, from the next.
Each rose to 63.6 or 63.7 at 0.653 to 0.672 s after its first step and took its last step in the air at the height 2.2 to 3.4 at 1.303 to 1.321 s, after 78 to 80 steps of 0.0165 to 0.017 s, its velocity along the ground turning back at every step.
On ground higher than its neighbours (the hero at 3270,2543, five rounds of three goblins spawned at +0,+3 and killed there, their bodies on cells whose ground stands at 10.0 to 12.5): eight drops, gold among them, each took one step, at the height 0 and the vertical velocity 190, and lay on the ground from it.

The claims it bears: docs/re/items.md, "On the ground".

## Walkability checks on death drops and thrown skeleton heads

**Seen** 2026-11-03 (#1932, the test's answer probed after its call at `0x44EC14`): it answered 0 at every frame of a death's drops (5132, 5170, 7903) and 1 at those of a skeleton warrior's heads thrown off (5100, `0x550580`), whose code puts the object at its bone's point on the ground (`0x5FCCB0`, `0x44D520`) before its flight, as a drop's does not; so a part thrown off flies on and spreads, as the hypothesis above has it.

The claims it bears: docs/re/items.md, "On the ground".

## Dropped items persisting across sector exit and 25 minutes

**Seen** 2026-11-21 in the running original (#2871): a healing potion and a weapon thrown at the Seraphim's start by the driver's `item` lay on, the same objects, as she went to 53,39, three sectors off, so that their sector left the 3 × 3, and came back, and 25 minutes after in place, and another pair 25 minutes in place with no trip, no creature taking them; a first pair, of a Seraphim of level 1, was gone after some 15 minutes while thieves and bandits of the start fought her over them, which was not traced (docs/re/items.md, "Open").

The claims it bears: docs/re/items.md, "On the ground".

## Picking and labelling gold piles in mid-air

**Seen** 2026-10-31 in the running original (#1647; the Seraphim's start, gold piles thrown at her feet by the driver's `item`): with Alt held, a pile's label stood about 100 pixels over her feet 0.8 s after the throw and on the ground at 3.2 s; with the world's time stood 0.3 s after a throw, the cursor over the pile in the air, 80 pixels above its point on the ground, showed the hand and the pile's name, and a click there sent her to it and took it (`cCreature::pickupItem` with that pile).

The claims it bears: docs/re/items.md, "The click".

## The pick-up clip's blend, rate and take time

**Seen** 2026-10-27 in the running original (the Seraphim's new game, quest 15001's plant picked up, a trace of `0x593320`): the slot 172 played at the blend 0.25, one loop and the rate 2.772, her attack speed 154 times 1.8, and the item was taken 0.40 s after the clip began.

The claims it bears: docs/re/items.md, "The take".

## A refused pick-up jumping four times in one clip

**Seen** 2026-11-23 in the running original (#3525, the driver of #448, the Seraphim's start, her backpack filled by 44 staffs 2014 that the bar's Collect took, `0x558080` and `0x5592B0` traced, a burst of frames 33 to 50 ms apart): a staff thrown by the driver's `item` and clicked, the hero walked to it, played the pick-up's clip, and the staff rose from the ground upright, turned as it rose and fell back for about 1.3 s, landing within a cell of where it lay, its name and the hand over it again.
The take ran four times in one clip (`0x558080` from `0x53CEB5`, about 0.1 s apart, the log's `pickupItem` each time), each refused for room and each starting the jump anew (`0x5592B0` reached four times), at three clicks alike: the standing action calls the take again and again from the clip's half while the item is still in the world (**hypothesis** from the four calls, 4 or 5 frames apart, `0x53CE84`–`0x53CEB5` not read further), so the item jumps anew until the clip ends.

The claims it bears: docs/re/items.md, "Without room (`0x5592B0`)".
