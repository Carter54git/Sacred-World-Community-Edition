# The evidence of docs/re/inventory.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## A whisky barrel dropped, taken again and used

**Seen** 2026-12-13 for #5119 under the driver (docs/03 §3.8), in a Gladiator's new game of the Ancaria campaign on bronze.

- The hero teleported to 4232,2076, beside the whisky supplier (the id 485, of the type 656, at 4235,2074); the driver's `script` ran the supplier's function `Whiskeylieferant`, which made a barrel on the ground beside him.
- A click on the barrel picked it up: the game's log told the item 1080, of the type 6081, taken by the hero; the inventory showed it in the backpack's first column at 15,585.
- A click on it there took it onto the cursor and a click on the ground at 560,200 dropped it: the log told the item 1080 dropped at 4235,2073.
- A click on the barrel on the ground (the driver's `point` at 559,419) picked it up again, the log telling the item 1080 taken.
- A right click on it in the backpack ran its `Use:` function with the item 1080, by the log, and the barrel left the grid.

The claims it bears: docs/re/inventory.md, "6. The cursor's item".

## The interface's lists of the inventory's windows

**Seen** 2026-12-15 for #5322 under the driver (docs/03 §3.8): in two new games of the Seraphim on bronze, the first windows closed, the driver's `ui press UI_WND_TASKBAR UI_TB_INVENTORY`, the cursor then at 700,100.
The driver's `ui` gave the first game's lists; in the second the copy of its agent of docs/re/evidence/interface.md, "The interface's lists of a new Seraphim's bar and column", which also read the tab control's entries (`+0x78` to `+0x7C`, 24 bytes each).

- `ui` listed the bar as with nothing open, `UI_WND_INVENTORY` (`+0x84`) at (0, 388) 640 × 256 with 29 `UI_STATIC`, `UI_WND_EQUIPMENT` (`+0x88`) at (656, 388) 256 × 256 with 16 `UI_STATIC`, `UI_WND_MERC`, `UI_WND_STATS_CHAR` (`+0xA0`) at (656, 0) 256 × 388 with 30 `UI_STATIC`, and the window of `+0xCC`.
  The inventory's statics came a top piece at the rows 379 to 385 and a bottom piece at 636 to 644 in turn, from the column 0 to 576, then nine from (640, 392) down the right; their sizes were not the same in the two games.
- The copy found the inventory's `+0x154` a `cUI_TabSheet` named `UI_TABSHEET_INVENTORY` at (0, 388) 640 × 256, the window its parent, and its `+0x78` a `cUI_TabControl` named `TABPAGE`, 0 × 0 at (0, 388).
- The tab control's three entries: the texts `0x483`, `0x484` and `0x485`; their places (0, −39), (144, −39) and (327, −39), 128 × 19, 167 × 19 and 128 × 19; their tabs `UI_STATIC` at (0, 349), (144, 349) and (327, 349) of those sizes.
- Their pages `UI_TABPAGE_ITEMS` (`cUI_InventoryTab`), `UI_TABPAGE_SPELLS` (`cUI_SpellTab`) and `UI_TABPAGE_COMBOS` (`cUI_ComboTab`), each at (0, 388) 640 × 256 of the flags 5, the sheet their parent.
- The spells' page held three `STATIC` embedded at `+0x158`, `+0x1D4` and `+0x250`, at (0, 388) and (256, 388) 256 × 256 and (512, 388) 129 × 256, of the flags 1; the combos' page three children `UI_STATIC_BG` of 256 × 256 at (0, 388), (256, 388) and (512, 388), and `UI_IV_COMBO0` to `3` at its `+0x154` to `+0x160`, 64 × 64 at (32, 420), (320, 420), (32, 528) and (320, 528); the items' page none.
- The sort button: a `cUI_Button2` named `DEFAULT_BUTTON` embedded at the inventory's `+0x158`, (−2, 642) 34 × 34, of the flags `0x8000005`; the frame showed the items' page, the three tabs above the grid's left.
- The equipment's slots, each a `cUI_Static2` of the flags `0x4005`, the window its parent; the other fields of the slots held none:

| Field | Name | Rectangle |
|---|---|---|
| `+0x15C` | `UI_EQ_HELMET` | (752, 394) 64 × 64 |
| `+0x160` | `UI_EQ_ARMOR` | (672, 468) 64 × 96 |
| `+0x164` | `UI_EQ_BELT` | (832, 574) 64 × 64 |
| `+0x168` | `UI_EQ_BOOTS` | (752, 574) 64 × 64 |
| `+0x170` | `UI_EQ_ARMS` | (672, 574) 64 × 64 |
| `+0x174` | `UI_EQ_AMULET1` | (864, 462) 32 × 32 |
| `+0x17C` | `UI_EQ_RING1` | (864, 500) 32 × 32 |
| `+0x180` | `UI_EQ_RING2` | (864, 536) 32 × 32 |
| `+0x198` | `UI_EQ_SHOULDERR` | (832, 394) 64 × 64 |
| `+0x1A0` | `UI_EQ_WINGS` | (752, 468) 96 × 96 |

- Embedded in the equipment: `STATIC` at `+0x1DC`, (656, 388) 256 × 256, of the flags 1, and `DEFAULT_BUTTON` at `+0x258`, (846, 493) 32 × 31, of the flags 5.

The claims it bears: docs/re/inventory.md, "2. The inventory window (`cUI_Inventory3`)" and "4. The equipment window (`cUI_Equipment`)".

## The driver's list of the inventory's windows

**Seen** 2026-12-15 for #5327 under the driver (docs/03 §3.8): two new games of the Seraphim on bronze, the first windows closed, `ui press UI_WND_TASKBAR UI_TB_INVENTORY`, the cursor then at 700,100 or 300,150.

- Under `UI_WND_INVENTORY`, `ui` listed `UI_TABSHEET_INVENTORY` (`+0x154`) at (0, 388) 640 × 256; under it `UI_TABPAGE_ITEMS` as `page0`, its tab's `UI_STATIC` at (0, 349) 128 × 19, `UI_TABPAGE_SPELLS` as `page1`, its tab at (144, 349) 167 × 19, `UI_TABPAGE_COMBOS` as `page2` with its three `UI_STATIC_BG`, and its tab at (327, 349) 128 × 19, each tab with its page's name for its second name.
- Then `DEFAULT_BUTTON` as `sort` (`+0x158`) at (−2, 642) 34 × 34, then the 29 statics.
- `ui press UI_WND_INVENTORY UI_TABPAGE_SPELLS` clicked the spells' tab at 227,358 and the frame showed the spells' page; `ui` then listed the same controls, the sort button among them, which that frame did not draw.
- In the second game the agent took the tab control by the sheet's pointer at `+0x78` and listed the same; `ui press UI_WND_INVENTORY UI_TABPAGE_COMBOS` clicked its tab at 391,358 and the frame showed the combos' page with its four slots.
- Under `UI_WND_EQUIPMENT`: the slots as `slot0`, `slot1`, `slot2`, `slot3`, `slot5`, `slot6`, `slot8`, `slot9`, `slot15` and `slot17`, named and placed as docs/re/evidence/inventory.md, "The interface's lists of the inventory's windows" has them; `STATIC` (`+0x1DC`) at (656, 388) 256 × 256; `DEFAULT_BUTTON` as `smith` (`+0x258`) at (846, 493) 32 × 31; then the 16 statics.

The claims it bears: docs/re/inventory.md, "2. The inventory window (`cUI_Inventory3`)" and "4. The equipment window (`cUI_Equipment`)".

## The driver's list of the inventory's pages

**Seen** 2026-12-15 for #5334 under the driver (docs/03 §3.8): a new game of the Seraphim on bronze, the first windows closed, `ui press UI_WND_TASKBAR UI_TB_INVENTORY`, the items' page shown.

- Under `UI_TABPAGE_SPELLS` (`page1`), `ui` listed `STATIC` as `ground0` (`+0x158`) at (0, 388) 256 × 256, as `ground1` (`+0x1D4`) at (256, 388) 256 × 256 and as `ground2` (`+0x250`) at (512, 388) 129 × 256.
- Under `UI_TABPAGE_COMBOS` (`page2`): `UI_IV_COMBO0` as `combo0` (`+0x154`) at (32, 420), `UI_IV_COMBO1` as `combo1` (`+0x158`) at (320, 420), `UI_IV_COMBO2` as `combo2` (`+0x15C`) at (32, 528) and `UI_IV_COMBO3` as `combo3` (`+0x160`) at (320, 528), 64 × 64 each; then its three `UI_STATIC_BG`, 256 × 256 at (0, 388), (256, 388) and (512, 388).
- The items' page listed nothing under it.

The claims it bears: docs/re/inventory.md, "2. The inventory window (`cUI_Inventory3`)".

## The driver's list of the inventory's selected page

**Seen** 2026-12-15 for #5334 under the driver (docs/03 §3.8): two new games of the Seraphim on bronze, the first windows closed, `ui press UI_WND_TASKBAR UI_TB_INVENTORY`, the items' page shown; the cursor at 700,100 for each `ui`, `move` to each point before `state`.

- In the first game the agent read the tab control's `+0x84` as 32 bits, and `ui` listed under `UI_TABSHEET_INVENTORY` the three tabs and no page.
- A second Frida session read there the inventory's tab control (the manager's `+0x84`, its `+0x154`, the sheet's `+0x78`): `+0x84` 41943040 as 32 bits, 0 as 16 bits, `+0x86` 640 and `+0x88` 256.
- In the second game the agent read `+0x84` as 16 bits; under the sheet `ui` listed `UI_TABPAGE_ITEMS` as `page0`, nothing under it, and the three tabs; `state` named under 100,450 `UI_WND_INVENTORY`, `UI_TABSHEET_INVENTORY`, `UI_TABPAGE_ITEMS`.
- `ui press UI_WND_INVENTORY UI_TABPAGE_SPELLS` clicked its tab at 227,358; `ui` listed `UI_TABPAGE_SPELLS` as `page1` with `ground0` to `ground2`, and the three tabs; `state` named under 300,500 the spells' page's `STATIC`.
- `ui press UI_WND_INVENTORY UI_TABPAGE_COMBOS` clicked its tab at 391,358; `ui` listed `UI_TABPAGE_COMBOS` as `page2` with `combo0` to `combo3` and its three `UI_STATIC_BG`, and the three tabs.
- With the combos' page shown, `state` named under 64,452 `UI_IV_COMBO0`, under 352,560 `UI_IV_COMBO3` and under 200,600 a `UI_STATIC_BG`, each under `UI_TABPAGE_COMBOS`.
- `ui press UI_WND_INVENTORY UI_IV_COMBO0` clicked at 64,452: the cursor then held the kind 4 and the id `0x200`; the next press left it empty, the one after took it again.
- `ui press UI_WND_INVENTORY UI_TABPAGE_ITEMS` clicked its tab at 64,358; `ui` listed `page0` alone again, and the second session read `+0x84` 0 as 16 bits, `+0x86` 640.

The claims it bears: docs/re/inventory.md, "2. The inventory window (`cUI_Inventory3`)".

## A Dwarf's gun beside a shield in a weapon set

**Seen** 2026-12-20 for #5794 under the driver (docs/03 §3.8), in a Dwarf's new game of the Ancaria campaign on bronze.

- The driver's `level 30` raised the hero, which gave the bar five weapon sets and met the items' least level of 22; its `item` made the musket 1853, the shields 1204 and 2804 and the pistol 1855 at his place, and clicks on them took them into the backpack.
- Traced: the sets' write `0x5D8730`, the rule `0x6E09C0`, the put `0x6E0E30`, the drop `0x6E14C0` and `sdk_EQUIP` (`0x555E00`); `wear` read the hands.
- The inventory open, each item was taken onto the cursor by a click on its cells and dropped by a click on a half of a set's slot in the bar, the right half trying the set's half 0 first and the left half its half 1.
- The set 1, the shield first: the shield 1204 dropped on the right half went into the half 0; the musket dropped on the left half went into the half 1, the rule answering 1; the set's change equipped the shield into the slot 12 and the musket into the slot 13.
- The set 2, the musket first: the musket, taken back from the set 1 by a click with the cursor empty and dropped on the right half, was refused by the half 0 and went into the half 1; the shield 1204, dropped on the left half, was refused by the half 1 (the put answering 0) and went into the half 0 (1); the hero held both.
- The set 3, the shield 2804 first and the pistol after, and the set 4, the pistol first and the shield after, went the same way: the pistol in the half 1, the shield in the half 0, and the hero holding both, the shield in the slot 12 and the pistol in the slot 13.
- The bar's slots of the sets 2 and 4 drew both of their items; the hero stood with the shield on his left forearm and the gun in his right hand, the musket's barrel down at his side, the pistol raised.
- With the set 2 chosen by the key 3, he shot an immortal hostile creature of the type 76, held still, with the musket, raising it to his shoulder, the shield on his left forearm.
- The descriptions of the musket and the pistol in the backpack had no line of two hands under their lore's line; that of the heavy hammer 1848 (the kind 3) had one.

The claims it bears: docs/re/inventory.md, "5. The weapon sets (the taskbar's left slots)".

## Opening the inventory and clicking a potion at the Seraphim's start

**Seen** 2026-10-28 for #1251 under the driver of #448, the Seraphim's new game:

- The key `I` opened the three windows at once: the statistics at the top right (the name, the level, the skills, the health, the experience, the attack and defence, the weapon's and the arts' damage, the resistances and the gold), the equipment at the bottom right on its ornament, and the backpack's grid at the bottom left, translucent over the world, its cells' lines drawn over the scene, the tabs of the backpack, the combat arts and the combos above its left.
- The Seraphim's frames lay where the table of §4 puts them: the helmet at the top's middle, the shoulder at the top right, the armour at the left, the wings in the middle, the amulet and two rings at the right, the arms, the boots and the belt along the bottom.
- A new game's three healing potions lay in the grid's first column (docs/re/saves.md, "A new game's hero").
- A potion hovered showed its tooltip to its right: its name in white on the first line, then its price, a grey line of its effect and a grey hint of its use.
- A click of the driver on a potion did not take it onto the cursor at first: the page tests the mouse's point before the press, which a single move of the driver left elsewhere (docs/re/window.md, "The mouse's two points"; #1340).
  Seen 2026-10-28 with the maintainer's own clicks and then the driver's: the left button took a potion onto the cursor and a second press put it down; the right button on a healing potion sent the equipment window the event `0x2C` of the sub-kind 1 and drank it at 40 of 119 health (119 after), and left it at full health.

The claims it bears: docs/re/inventory.md, "Summary".

## Reading runes flashes the spells page's tab

**Seen** 2026-11-23 in the running original (#3525, the driver of #448, the Seraphim at her start, the items' page shown, a burst of frames 0.08 s apart): the rune 5570 read by the right button, which taught her 1070, and then the rune 5569, which raised her 1071 to the level 2, each flashed the spells page's tab: a glow and sparks over it, its mean brightness from 100 up to 151 at about 0.7 s and back to 101 by 1.3 s; the Gladiator's rune 5553, refused, left it as it was (101 in every frame).

The claims it bears: docs/re/inventory.md, "2. The inventory window (`cUI_Inventory3`)".

## Unusable gloves red beside a blue heavy crossbow in the grid

**Seen** 2026-10-29: the Seraphim's gloves 1221 lay red beside her heavy crossbow 2563, blue.

The claims it bears: docs/re/inventory.md, "Drawing it (`cInventoryEntry_render`, `0x5DC430`)".

## Script-placed runes tinted pale olive until moved

**Seen** 2026-11-23 in the running original (#3525, the driver's `script charmakerxxl` for the Vampiress): its eight runes, of other classes, lay in her backpack's cells tinted a pale olive yellow, which no other item of the grid showed; one taken up and put back in its place took the red of an item she cannot use, as the runes of other classes do, its mark gone with the bit.

The claims it bears: docs/re/inventory.md, "Drawing it (`cInventoryEntry_render`, `0x5DC430`)".

## Daggers' two silver socket icons at the Seraphim's start

**Seen** at the Seraphim's start: daggers of two silver sockets, two grey icons at the bottom left of each.

The claims it bears: docs/re/inventory.md, "Drawing it (`cInventoryEntry_render`, `0x5DC430`)".

## Socket icons in the smith's grid, equipment slot and weapon set

**Seen** again 2026-11-23 (#3525, the Seraphim at her start and at the smith of 50,44, items of the driver's `item` and `wear`): an axe 1711 of one socket in the smith's grid showed its socket's icon at its bottom left as in the backpack, and a helmet 3005 of one socket worn showed its icon at its slot's bottom left; the bar's weapon set holding that axe showed none (docs/re/interface.md, "The slots' drawing").

The claims it bears: docs/re/inventory.md, "Drawing it (`cInventoryEntry_render`, `0x5DC430`)".

## Equipment slots glow red with a healing potion on the cursor

**Seen** (#1288): with a healing potion on the cursor every slot glows red, so an item that a slot does not take makes it red too, and the white is only that of a cursor that holds nothing.

The claims it bears: docs/re/inventory.md, "4. The equipment window (`cUI_Equipment`)".

## Empty and worn equipment slot tooltips on the Seraphim

**Seen**: the Seraphim's empty helmet's, cuirass's and shoulder's names centred on their frames' corners, and her worn set's helmet's and gloves' tooltips at the screen's right, moved back by its margin.

The claims it bears: docs/re/inventory.md, "4. The equipment window (`cUI_Equipment`)".

## Armour 3080 and helmet 3084 refused by 0x43CA20 on the Seraphim

**Seen** 2026-11-02 in the original (the driver's `item`, a trace of `0x43CA20`): the Seraphim's armour 3080 and helmet 3084, of her class's bit but of groups without her key, answered `0x7E60` and lay red in her grid.

The claims it bears: docs/re/inventory.md, "Who may use an item (`0x54ABE0`, `0x5BF810`)".

## Dagger 1712 level requirement on the Daemon at levels 21 and 22

`+0x14` is the level an item asks of its holder and `+0x19` the item's own level, **confirmed** in the original (#1303): a dagger 1712 made by the driver's `item` showed the item's level 30 and a least level of 22 in red in its tooltip (`⌊(30 + 9)·0.8 − 8.5⌋`, docs/re/items.md), and its cells in the grid stayed red for the Daemon up to her level 21 and turned blue at 22.

The claims it bears: docs/re/inventory.md, "Who may use an item (`0x54ABE0`, `0x5BF810`)".

## Selected weapon set following the Gladiator's hands

**Seen** under the driver of #448 (the Gladiator's new game, probes of `0x5D8730`, `0x5D8970` and of the entry's halves at `0x5D9BA0`): his sword thrown by 1013 emptied the set 0 in the throw's frame, and taken up it was in the set's half 1 again in the take's frame; a shield and a bow put into his left hand by `wear` went into the half 0 in their frames; a bow taken up with the set 1 selected went into the set 1.

The claims it bears: docs/re/inventory.md, "5. The weapon sets (the taskbar's left slots)".

## Taking and returning the Seraphim's sword on a weapon-set slot

**Seen** with the driver: the inventory open, a click on the right half of the Seraphim's slot took her sword onto the cursor and emptied her hand, and a click on its left half put it back.

The claims it bears: docs/re/inventory.md, "5. The weapon sets (the taskbar's left slots)".

## Held healing potion on the cursor and grid highlight

**Seen** 2026-10-28 (#1269): a healing potion taken onto the cursor by a click on its cell is drawn centred on the cursor, and the system's arrow is not drawn; the cell it was taken from showed the green of a free cell under it while the driver's cursor (which moves `cMouse` alone) stood elsewhere, so the grid's highlight follows the interface's own cursor.

The claims it bears: docs/re/inventory.md, "6. The cursor's item".

## Two scrolls 4097 read in the grid with cell sparkles

**Seen** 2026-10-28 (#1358) in the running original: two scrolls of the type 4097 made by the driver's `item`, taken and read by the right button in the grid, each used up with a sparkle at its cell, the second read before.

The claims it bears: docs/re/inventory.md, "7. The potions and the belt".

## First scroll 4097 sparkles the bar's book button

**Seen** again 2026-11-23 (#3525, a burst of frames 0.08 s apart): the first scroll 4097 of a new game read in the grid sparkled the bar's book button, a glow and sparks over it, its mean brightness from 68 up to 175 at about 0.5 s and back to 77 at 1.1 s; a second scroll 4097 read after it left the button as it was (68 in every frame).

The claims it bears: docs/re/inventory.md, "7. The potions and the belt".

## Drinking the Seraphim's starting healing potions from the belt

**Seen** 2026-10-28 (#1311): the Seraphim's small healing potion drunk from the belt's first slot at 40 of 119 brought her health to 119 on bronze; a click at full health used none; the three potions of her start used up, the slot showed the empty flask with a sparkle; the slot's tooltip names Space as its key.

The claims it bears: docs/re/inventory.md, "7. The potions and the belt".

## Statue power-up damage factors on the Seraphim

**Seen** with the driver: `script Powerup2` and `script statue_ok` on the Seraphim gave her damage factors 1, 1, 1.5 and 1.

The claims it bears: docs/re/inventory.md, "7. The potions and the belt".

## Purple and blue potion effects on skeletons and goblins

**Seen** 2026-10-28 (#1353) in the running original (the driver of #448, the Seraphim's new game on bronze, the potions made by `item` and drunk from the belt): five magic skeletons of the level 1 killed, four rose again; under a large purple potion five others died for good, 50 experience each; a goblin warrior of the level 2 gave 45 experience, and under a large blue potion another gave 67.

The claims it bears: docs/re/inventory.md, "7. The potions and the belt".

## Item levels in tooltips of arm protectors 4050 and dagger 1712

**seen** of the driver's `item`: the set 1's arm protectors 4050 at the level 9, asking 5; the dagger 1712 at the hero's level 14 at the level 30, its record holding 10, asking 22 in red, its attack 51;

The claims it bears: docs/re/inventory.md, "9. The item's tooltip (the item's virtual `+0x44`, `0x5C5360`)".

## Sale prices in tooltips at the Seraphim's start

**Seen** 2026-10-30 at the Seraphim's start: the small healing potion of 400 at 125, the sword 7901 of 1120 at 200, the scroll 4097 of 600 at 155, the rune 5375 of 6 at 2.

The claims it bears: docs/re/inventory.md, "9. The item's tooltip (the item's virtual `+0x44`, `0x5C5360`)".

## Item tooltips by kind at the Seraphim's start

**Seen** 2026-10-30 in the running original at the Seraphim's start: a potion's name, price, effect and right button in white, white, grey and grey; a sword's icon and name, its lore, its price, its damage's line in green, its level, `A`, `D`, its physical damage, the level it asks and its blue bonuses; a Daemon's gloves' class in orange, the protection's line in green with its icons, the pace's slowing, their resistances' line; a Battle Mage's rune's name and class in purple, its art's bonus and its regeneration's in blue; a scroll's name, price, the level it asks and its hint, with no level of its own.

The claims it bears: docs/re/inventory.md, "9. The item's tooltip (the item's virtual `+0x44`, `0x5C5360`)".

## The sort button's state, icon and presses

**Seen** 2026-11-02 for #1669 in the running original (a probe at `0x6C62FA`): at a game's start the sort button showed image 71 with its state clear; each left press turned its state so the sorts went by rows, by columns and so on in turn (the first by rows), and a right press left it unchanged.

The claims it bears: docs/re/inventory.md, "2. The inventory window (`cUI_Inventory3`)".

## The sort button's tooltip in a frame

**Seen** for #2772 in the maintainer's frame: the sort button's tooltip stood right of the button, its border 48 pixels right of the button's left.

The claims it bears: docs/re/inventory.md, "2. The inventory window (`cUI_Inventory3`)".

## The Vampiress's art-slot banks across form changes

**Seen** 2026-11-21 for #2928 in the running original: the Vampiress's night arts stood in the second bank and her day arts in the first, each kept across her change of form.

The claims it bears: docs/re/inventory.md, "The entry".

## Grid model orientations of torch 5633, arms 1218, staff 2666 and shield 1200

**Seen** in the original's frames: the large torch 5633, the Daemonia's arms 1218 and the staff 2666 in the grid matched the models' files through a mirror of the files' y about the transform; the kite shield 1200 matched its frame with no 30° rotation.

The claims it bears: docs/re/inventory.md, "Drawing it (`cInventoryEntry_render`, `0x5DC430`)".

## The smith's upgrades' token round in its sockets

**Seen** in the running original: the smith's upgrades' token (`verbessern.grn`, texture 7915) showed round in its window's sockets.

The claims it bears: docs/re/inventory.md, "Drawing it (`cInventoryEntry_render`, `0x5DC430`)".

## Heavy crossbow 2563 in the Seraphim's left hand

**Seen** 2026-10-29 in the running original: the Seraphim held the heavy crossbow 2563 in her left hand, with its cells blue in her backpack.

The claims it bears: docs/re/inventory.md, "5. The weapon sets (the taskbar's left slots)".

## Emptied weapon-set half drawing nothing after a sword throw

**Seen** 2026-12-01 for #4029 under the driver of #448 (in the Gladiator's sword-throw run): the bar's slot drew empty after the throw while the old model's words stayed in the entry.

The claims it bears: docs/re/inventory.md, "5. The weapon sets (the taskbar's left slots)".

## Adder trace of a large purple potion

**Seen** 2026-10-28 for #1353 by a trace of the adder `0x582D50` in the running original: a large purple potion gave the effect 33 of the whole value 4, the value 0.8, 90 s and the art 90.

The claims it bears: docs/re/inventory.md, "7. The potions and the belt".

## Socket count after a dagger's name in its tooltip

**Seen** in the running original: a dagger's tooltip showed `"(0/2)"` after its name.

The claims it bears: docs/re/inventory.md, "9. The item's tooltip (the item's virtual `+0x44`, `0x5C5360`)".

## Set name and green colour on arm protectors 4050

**Seen** in the running original: set 1's arm protectors 4050 showed its set's name in its tooltip and its own name in the sets' green.

The claims it bears: docs/re/inventory.md, "9. The item's tooltip (the item's virtual `+0x44`, `0x5C5360`)".

## Seraphim set helmet protection sums at levels 1 and 14

**Seen** 2026-11-01 in the running original: the Seraphim's set helmet's resistances 27 and 18 showed as 53 at her level 1 (`R` 1.2027 and 1.1774) and as 56 at her level 14.

The claims it bears: docs/re/inventory.md, "9. The item's tooltip (the item's virtual `+0x44`, `0x5C5360`)".

## Opponent-class bonuses on set piece 4040 and dagger 1712

**Seen** 2026-11-01 in the running original: the set piece 4040 showed its bonuses against the dragons and the dagger 1712 its bonuses against the monsters.

The claims it bears: docs/re/inventory.md, "9. The item's tooltip (the item's virtual `+0x44`, `0x5C5360`)".
