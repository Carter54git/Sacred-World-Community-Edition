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
