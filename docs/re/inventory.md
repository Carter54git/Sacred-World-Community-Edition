# The inventory: its windows, grid, slots, cursor's item, belt and tooltip

The inventory, equipment and statistics windows, backpack grid, equipment slots, weapon sets, cursor item, potions belt and item tooltips of Sacred Gold 2.28.
Status: **confirmed** by code unless marked otherwise; places are pixels of the 1024 × 768 screen, as in docs/re/interface.md.
"Image N" is the entry N of the interface's images' table at `0x9ECEB0`, its anchors relative as docs/re/interface.md has them.
Implemented in `opensacred-game` (`backpack`, `belt`, `drops`, `equipment`, `held`, `inventory`, `npcs/holding`, `npcs/objects`, `runes`, `script_particles`, `set_icon`, `sets`, `sparkles`, `tooltip`, `tooltip/lines`) and `opensacred-rules` (`drops/tables`, `equipment`, `inventory`, `inventory/pack`, `potions`, `set_bonuses`, `sets`, `trade`); tested in `crates/opensacred-rules/tests/grid_properties.rs` (generated from the code's citations of this note).

## Summary

- The inventory's key and button open three windows together: the inventory itself (a backpack's grid of 20 × 8 cells under three tabs), the equipment beside it and the character's statistics above that.
- The items lie in the grid as their 3D models, each over its rectangle of cells, the sizes from `Weapon.pak` or by the category.
- The equipment's slots lie differently for each class; the hands are not among them: the weapons and the shields go into the taskbar's five weapon sets.
- A click takes an item onto the cursor, puts it down, swaps it, equips it or uses it; a click on the world drops it beside the hero.
- The belt has no slots of its own: it shows the first potion of each of five kinds found in the grid.
- The tooltip lists the item's name, its set, its price, its values and its requirements, those not met in red.

**Seen**: docs/re/evidence/inventory.md, "Opening the inventory and clicking a potion at the Seraphim's start".

## 1. Three windows open together

- `cUI_Manager_createGameWindows` (`0x759AF0`) makes `UI_WND_INVENTORY` as a `cUI_Inventory3` (`0x6C5930`), `UI_WND_EQUIPMENT` as a `cUI_Equipment` (`0x6B6410`) and `UI_WND_STATS_CHAR` as a `cUI_StatisticsChar` (`0x6A5D70`); each constructor then sets its own rectangle.
- The inventory window lies at (0, 388), 640 × 256 (`+0x24`/`+0x28` its x and y, `+0x2C`/`+0x2E` its width and height); the equipment window at (656, 388), 256 × 256; the statistics window at (656, 0), 256 × 388.
- Showing the inventory (`0x6C5A50`, its virtual 9) presses `UI_TB_INVENTORY`, hides `UI_WND_QUESTBOOK`, selects page 0 (`0x729940(0)`; docs/re/arts.md, "The spells page"), and shows `UI_WND_STATS_CHAR` and `UI_WND_EQUIPMENT`.
- Hiding it releases `UI_TB_INVENTORY`, hides the merchant's, the blacksmith's, the purchase's, the master's, the chest's, the trade's, the statistics' and the equipment's windows, and posts `(0x10, 7)` at `0x6C6157` to hide Help (docs/re/interface.md, "Its toggle and its end").
  A cursor that holds an art, a spell or a combo (the cursor's kinds 2 to 4) is emptied, while an item on it stays.
- Esc hides these windows, the town stash's and the combat master's with them, once the world map and the quest book have not taken it and before it opens the pause's menu (`cUI_Manager::handleEsc`, `0x7572C0`, docs/re/questbook.md, "Sounds and keys").
  The other windows of its order are the manager's smith's (`+0x8C`), merchant's (`+0x90`), saves' (`+0xAC`), master's (`+0xB8`), options' (`+0xBC`), town stash's (`+0xC0`) and players' trade's (`+0xD8`); the dialogue's window takes no Esc.
- The equipment window sends the engine's event `0xD` with (100, 40) as it shows and (0, −30) as it hides (`0x6B6690`, its input, as it finds its shown bit changed): the world view's offset, which the camera's follow doubles (docs/re/drawing.md, "The view's point").
  **Seen**: with the inventory shown, the view stands 200 right of the hero and 80 below it, keeping the hero left of and above the screen's middle; after the hide, the view stands 60 above the hero (the hero's feet 60 pixels below the screen's middle) until a save load sets the offset back to (0, 0) (docs/re/evidence/drawing.md, "The view's follow and offset in a new game").

## 2. The inventory window (`cUI_Inventory3`)

Its layout (`0x6C6490`), from the window's corner:

- A tab sheet (`cUI_TabSheet`, `0x729640`) of 640 × 256 with three pages: the items (`cUI_InventoryTab`, `0x6BFFE0`, `UI_TABPAGE_ITEMS`, the text 1155), the spells (`cUI_SpellTab`, `0x6C1720`, `UI_TABPAGE_SPELLS`, 1156) and the combos (`cUI_ComboTab`, `0x6BEFB0`, `UI_TABPAGE_COMBOS`, 1157), the items selected at first.
- Each tab's control is a `UI_STATIC` (`entry + 0x10`) initialised with image 108 (`GUI_main_01` (0, 126)–(94, 168), 95 × 43) by `0x728E50` and sized by `0x729980` to `(x, −20 − h, max(text_w + 24, 128), h)` where `h` is the height of font 2, with 16 pixels between tabs.
  **Seen**: the tabs at (0, 349) 128 × 19, (144, 349) 167 × 19 and (327, 349) 128 × 19 (docs/re/evidence/inventory.md, "The interface's lists of the inventory's windows").
- `cUI_TabControl`'s draw (`0x728800`) does not draw image 108; from each tab's `getAbsoluteRect` `(x, y, w, h)` it draws three `GUI_main_01` pieces at their native 43 px height so the clasps extend 4 px over the window top.
  It places left cap image 105 (`0x9EF124`, 42 × 43) at `(x, y)`, tiles image 107 (`0x9EF1CC`, 11 × 43) while remaining width `w − 84 > 0`, and places right cap image 106 (`0x9EF178`, 42 × 43) after the last tile.
- `cUI_TabControl`'s draw (`0x728D2A`–`0x728DF0`) draws each tab's label twice: first a black shadow at alpha 128 (`0x80000000`) at `(x + 2, y + 4)`, then foreground at `(x, y + 1)` in white (`0xFFFFFFFF`) on the selected tab (`+0x84`), `0xFFF6E6BA` while the pointer lies in `[x, x + w] × [y + 1, y + 1 + h]`, and `0xFFE6D6AA` otherwise.
- `cUI_TabControl`'s input (`0x728350`, `0x7285F9`–`0x72868F`) accepts a left or right mouse press inside `[x, x + w] × [y + 4, y + 4 + h]`, selects that tab's page via `0x729260`, and consumes the press (docs/re/window.md, "The windows' own controls").
  The tab sheets of the combat master's window and of the merchant's are the same control (docs/re/arts.md, "The combat master"; docs/re/trade.md).
- A tab flashes: the tab sheet passes the interface's messages to its tab control (`cUI_TabSheet`'s `0x729770`, while its own flag 4 holds).
  The tab control's receive (`0x728350`) takes message `0x11` naming a page (the page's name at `+0x30`) and sets its flags on that page's tab (entry `+0x10`; 24-byte entries from `+0x78`, page at `+0x14`), with message `0x12` clearing them.
  The control's draw (`0x728800`) flashes a tab carrying flag `0x20000`: from the first frame that finds one, its clock (`+0x90`, a double of the game's seconds `0xCD7A58`) drives step `k = ⌊25·t⌋` over 32 steps (1.28 s), then clears the flag and resets the clock to 0; selecting the page clears it at once (`0x729260`).
  Each step draws over the tab, from 2 to 34 below its top and across its width, row `f` of the 16 rows of `FX_GUI_MAIN_01.TGA` (`+0x8C`, `0x728060`; `f = k` for the first 16 steps, then `31 − k`, texture `v` from `f/16` to `(f + 1)/16`, full width) tinted `0xBB9360`, added onto the screen (`0x643430` with 8 and `0x10`).
  It then draws the buttons' sparkle (docs/re/interface.md, "The buttons") at the tab's centre at `s = k/32`: the glow of half side `30 cos(πs/2)` turned `2(1 − s)` radians and 20 sparks of half side `9 sin(πs)` at random points of the tab each frame.
  Its one sender is a rune read (§7), which flashes the spells page's tab (no other code names a page by `UI_TABPAGE_*` outside the pages' makers); the clock is the control's, shared by all its tabs.
  **Seen**: docs/re/evidence/inventory.md, "Reading runes flashes the spells page's tab".
- The UI event 5 of the sub-kind `0x11` with 1 to 3 selects the page 0 to 2 (`0x6C61C0`; **hypothesis**: keys).
- The frame of `UI_STATIC` children, all of `GUI_main_03`: ten steps along, each a top-edge piece at its step raised by its first anchor's y so it stands on the window's top (first image 5, last 12, others `rand() / 32767 · 5 + 22`) and a bottom-edge piece at its step and 256 less its first anchor's y (first 3, last 13, others `· 5 + 15`), each step as wide as its bottom piece.
  Then nine pieces of the right edge from height 4 down at 641 less their second anchor's x, each as high as it is (first 32, last 33, others `· 3 + 28`).
- The sort's button (`cUI_Button2` at `+0x158`) lies at (−2, 254), 34 × 34, with image 71 (`GUI_main_02` (188, 124), two arrows right) when its state is clear and image 73 ((222, 124), an arrow down) when set, and tooltip `UI_TOOLTIP_AUTOSORT` (`0x6C6490`; **seen**: image 71 at a game's start, docs/re/evidence/inventory.md, "The sort button's state, icon and presses").
  Its picture and tooltip are drawn on the items' page alone (`0x6C63C0`).
  It stands below the window except for its top two rows, and `cUI_Inventory3`'s input (`0x6C61C0`) consumes any left press inside its rectangle on every page (`0x6C627B`).
  On the items' page while shown (`0x729960` is 0 and `+0x10` bit 0 is set), `0x6C61C0` passes that left press to `cUI_Button2` (`0x72B560`, playing `UI_CLICK01` and toggling bit 4) and calls `cInventoryEntry::autoSortItems` (`0x5DB6B0`).
  On the spells' and combos' pages it skips both and consumes the left press silently, while right presses are not taken on any page.
- Its tooltip: the window's layout (`0x6C6490` at `0x6C6A1D`) gives the button the text `UI_TOOLTIP_AUTOSORT`, and the window's draw (`0x6C63C0`), with the button shown and rested on a third of a second (`0x7327B0`), shows it (`0x75B390`) in style `0xB`, its top left at the button's corner plus (60, 24), with the border.
  **Seen**: the tooltip stands right of the button, its border 48 pixels right of the button's left (docs/re/evidence/inventory.md, "The sort button's tooltip in a frame").
- Its click runs `cInventoryEntry::autoSortItems` (`0x5DB6B0`) in the mode of the window's `+0x168` bit 4, which is the button's own flags (`+0x10` of the button embedded at `+0x158`, set to `0x8000005` as the window is made, `0x732550`).
  The window's input `0x6C61C0` first hands the press to the button, whose handler toggles bit 4, and then reads it (**hypothesis**: the state persists across games as the window does).
  **Seen**: the state starts clear, each left press toggles it so sorts alternate by rows and by columns (rows first), and a right press leaves it (docs/re/evidence/inventory.md, "The sort button's state, icon and presses").
  The window `0x6DAC40` sorts its entry in mode 0 with event `(14, 2, 0x1F)`; in a network game a second click within 2 s waits 5 s.
- The sort takes every item out in first-cell row order, groups them by category, sorts each group by area (`w · h`), and places the groups in category order 28, 30, 31, 8, 20, 9, 15, 14, 16, 5, 17, 18, 19, 6, 13, 21, 22, 23, 24, 25, 29, 33, 0, 10, 11, 12, 27, 1, 26, 7, 2, 3, 4 by the fit search in the given mode.
  When an item finds no place it restores the grid and tries `0x5DB280`.
  A group's sort compares each item with every other, swapping the two when the first's area is smaller, which leaves areas from smallest to largest.
  The category order table has 35 entries, repeating category 0 in its last two slots (no backpack item has category 0); the mode is `0x5DABA0`'s flag, first fit by columns (as on pick-up) when clear and by rows when set.
  The fallback (`0x5DB280`) takes every item out alike, sorts them all ungrouped by the same comparison, and puts them back by the same search; if one still finds no place it restores the grid and sends each item its virtual call `+0x24` with `0xB` and the inventory's owner (query `0xB` telling the item its container, §3 "Finding, testing and placing").

The window's controls (**confirmed** by code, the layout `0x6C6490`, the tab sheet `0x729640` and its tabs `0x728E50`, `0x729980`; **seen**, the names, rectangles and flags in a new Seraphim's game, docs/re/evidence/inventory.md, "The interface's lists of the inventory's windows"):

- The window is `UI_WND_INVENTORY`, the manager's `+0x84`, an object of `0x218` bytes (`0x759B67`).
- Its children (`+0x78`) are its frame's 29 `UI_STATIC` alone, in the layout's order: a top and a bottom piece for each of the ten steps, then the nine of the right edge; their sizes follow the pieces that `rand()` chose.
- It keeps the rest apart from its children: the tab sheet `UI_TABSHEET_INVENTORY` (`cUI_TabSheet`) at the field `+0x154`, (0, 388) 640 × 256, and the sort button, a `cUI_Button2` embedded at `+0x158` and named `DEFAULT_BUTTON`, (−2, 642) 34 × 34, the flags `0x8000005`.
- The sort button keeps its flag 1 on the other pages, where it is not drawn (**seen**, docs/re/evidence/inventory.md, "The driver's list of the inventory's windows").
- The tab sheet is a control, not a window (its making `0x729640` calls `cUI_Control2`'s `0x731B00`): its tab control (`cUI_TabControl`, named `TABPAGE`, 0 × 0 at the sheet's corner) is an object of `0x98` bytes that the making allocates (`0x7296A3`) and points to from the sheet's `+0x78` (`0x7296C9`).
- The tab control's entries are 24 bytes from its `+0x78` to its `+0x7C`: `+0x00` the tab's text, `+0x04` and `+0x08` its place against the sheet, `+0x0C` and `+0x0E` its width and height, `+0x10` the tab's picture, a `UI_STATIC`, and `+0x14` the page.
- The tab control's `+0x84` is the selected entry's index, a `u16`; `+0x86` and `+0x88` are the largest width and height of its pages, each `u16`, which adding a tab (`0x728E50`) raises to its page's.
  **Seen**: `+0x84` 0 with the items' page shown, `+0x86` 640 and `+0x88` 256 (docs/re/evidence/inventory.md, "The driver's list of the inventory's selected page").
- The selection of a page (`0x729260`, a `__thiscall` on the tab control, the index on the stack) refuses an index past the entries, calls the selected page's virtual `+0x24` with 0, writes the index at `+0x84`, and calls the new page's with 1.

| Entry | Text | Tab (`UI_STATIC`) | Page | Its class |
|---|---|---|---|---|
| 0 | 1155 | (0, 349) 128 × 19 | `UI_TABPAGE_ITEMS` | `cUI_InventoryTab` |
| 1 | 1156 | (144, 349) 167 × 19 | `UI_TABPAGE_SPELLS` | `cUI_SpellTab` |
| 2 | 1157 | (327, 349) 128 × 19 | `UI_TABPAGE_COMBOS` | `cUI_ComboTab` |

- The three pages lie at (0, 388) 640 × 256, all three flagged shown whichever is selected, while the selected page alone is drawn (**seen**, docs/re/evidence/inventory.md, "The driver's list of the inventory's windows").
- The items' page holds no control; the spells' holds three embedded `STATIC`, 256 × 256 at (0, 388) and (256, 388) and 129 × 256 at (512, 388), at its `+0x158`, `+0x1D4` and `+0x250`.
- The combos' page has three children `UI_STATIC_BG`, 256 × 256 from (0, 388) on, and at its fields `+0x154` to `+0x160` the combos' four slots `UI_IV_COMBO0` to `UI_IV_COMBO3`, 64 × 64 at (32, 420), (320, 420), (32, 528) and (320, 528).
- A press at the middle of a tab selects its page: the spells' tab showed the spells' page, the combos' tab the combos' (**seen**, docs/re/evidence/inventory.md, "The driver's list of the inventory's windows").

## 3. The backpack's grid (`cInventoryEntry`)

### The entry

- 32 entries of `0x1180` bytes at `0xAD4448` (`0x5DEBC0` makes them, `0x5DEC90` gives the entry of an index below 32); `+0x1160` is the entry's index, the creature's id for a hero.
- `+0x18`: up to 256 cells of 12 bytes: `+0` the item's id (on its top left cell alone), `+4` flags (bit 0 taken; the marks `0x20` and `0x40` below), `+5` and `+6` the item's width and height on its top left cell, the top left cell's column and row on its other cells (`0x5D9BE0`), `+8` the item's type, tested against the item at each draw.
- `+0xC18`: ten 12-byte records for the five weapon sets' halves (§5; docs/02 §9's five 24-byte records; `0x5D8700`, `0x5D8730`).
- `+0xC90`: ten 20-byte records (docs/02 §9's 200 bytes) for the bar's five art slots in two banks, slot `s` of bank `b` at `+0xC90 + 20·(2s + b)`, with kind (0, 2 spell, 3 weapon art, 4 combo) at `+0`, id at `+4` and the cursor record's rest from `+8` (`0x5D94C0` writes, `0x5D9460` and `0x5D9420` read id and kind, `0x5D96C0` clears).
  The active bank is bit 1 of `+0x1162`: the Vampiress's form change sets it in her night form and clears it in her human form (`0x557040` calls `0x5D9240` with her night flag), and the hero's load clears it for her types (`0x6058A0` at `0x60618E`).
  **Seen**: her night arts stand in the second bank and her day arts in the first, each kept across the change (docs/re/evidence/inventory.md, "The Vampiress's art-slot banks across form changes").
- `+0xD58`: two `u16` selections, the selected weapon set (`0x5D9BA0(0)`) and the selected art slot (`0x5D9BA0(1)`, re-selected on the Vampiress's form change at `0x5D9281`; saved values in docs/02 §9).
- `+0xD5C` is the category-14 keys' list; `+0x115C` and `+0x115E` are the width and height in cells; `+0x1162` holds flags; `+0x1164` and `+0x1166` are the grid's top left on the screen; `+0x116C` to `+0x1174` hold a list of 20-byte sparkles; `+0x117C` is set by a click.
- `+0x1162` bit 3 marks the items' page shown: the page's show (`0x6C00F0`) calls `0x5D8FE0`, which sets it on show and clears it (and the sparkles) on hide, and `0x5D9060` reads it (docs/re/items.md, "What becomes of the item").
  On show, the page posts `(14, 2, 1)` with value 0, which plays `UI_INV_CLOSE01` (no code posts value 1 of `UI_INV_OPEN01`; docs/re/sound.md, "The interface").
- `+0x1162` bit 4 is set at each place (**hypothesis**: changed since saved; docs/02 §9 finds 16 in every saved backpack).

### Its size

- Every entry is made 20 × 8 (`0x5DF570`, `0x5D7A50`), a load takes 20 × 8 before it reads the saved size (`0x5DDBA4`), docs/02 §9 finds 20 × 8 in every template and save, and no code gives a hero another: every class has 20 columns by 8 rows of cells of 32 pixels, 160 cells.
- The other entries: 18 is 3 × 5 at (16, 64), and 20 to 23 are 20 × 8 (`0x5DF0C0`).
  The trade windows set their own: the merchant 16 × 9 (docs/re/trade.md), the town stash 20 × 10 (docs/re/containers.md, "The town stash (5200)"), the players' trade 7 × 5 (network games only), and the blacksmith (docs/re/blacksmith.md) and the cube (entry 25, unreachable in play; "The clicks on the items' page" below) 3 × 5.
- The items' page puts the hero's grid at (0, 392) at every draw (`0x6C1480`; the saves hold 392 too): the grid covers x 0 to 640 and y 392 to 648, 4 pixels under the window's top.
- A point lies in the grid where x0 < x < x0 + 32 · W and y0 < y < y0 + 32 · H, its cell the row · W + the column (`0x5D9D60`).

### An item's size in cells (`0x428D60`)

- The type 4007 (the Seraphim's hair of her template) is 2 × 2.
- Else the bytes `+0x1C` (the width) and `+0x1D` (the height) of the type's `Weapon.pak` record, through the items table's `+0x18`, where both are above 0 (docs/02 §6.2 has them as `u8 +0x1C (1..4)`, `+0x1D (1..5)`).
- Else by the category (`items.pak +0x2E`): 5 the weapons 1 × 3, but 1 × 4 for the types 1715 to 1717, 1736, 1763 and 1766; 6 the armour 2 × 3; 13 the shields 2 × 3; 16 the books 1 × 2; 17 the helmets, 18 the boots, 21 the shoulders, 22 the arms and 23 the greaves 2 × 2; 19 the belts and 24 the gloves 2 × 1; 7, 9, 14, 20 and any other 1 × 1.

### Finding, testing and placing

- An item fits at a cell (`0x5DACB0`) where its rectangle from the cell lies in the grid and covers no taken cell.
- The search for a fit (`0x5DABA0`): in the mode 0 column by column from the left, each from the top (the pick-up and the inventory's message `0x2C`); in the mode 1 cell by cell in the rows' order.
- The swap's test (`0x5DB0D0`): the rectangle in the grid covers no item (a free place) or exactly one (a swap, which it gives back); two or more refuse (`0x5DC100` gathers them).
- The place (`0x5D9F00`) refuses with the log `inventory slot %d wxh …` when the item does not fit.
  Otherwise it tells the item its container (query `0xB` with `+0x1160`), takes it out of the world (`0x5FC8B0`) unless its `+0x14` bit 2 is already set, clears its position, and writes the cells.
  It marks those cells `0x20` for an item with `+0x14` bit `0x800` (a quest item, docs/re/netscript.md, "The log's quest items") or `0x40` for one that had bit `0x40000` (cleared on placement), the mark of a script-placed item that disappears when moved (**seen**, docs/re/evidence/inventory.md, "Script-placed runes tinted pale olive until moved").
  Bit `0x40000` has one store: `CreateObj`'s tag `0x3F`, which puts its item straight into the local hero's backpack (`0x48871E`, just before placement), used by `charmakerxxl`'s eight runes, `take2412`'s item and three items of quests 152 and 9522 (twelve records in the Seraphim's tree and twelve in the Vampiress's).
  On `CreateObj` tag `0x3F` (`0x48862D` to `0x48873E`), after creating the object in the world, an object already out of the world (`+0x14` bit 2) is left alone; otherwise the item's cell size (`0x428D60`) is sought in the local hero's backpack (`0x603E30`, `0x5DEBC0`, `0x5DEC90`) by column-first mode 0 (`0x5DABA0`).
  Without room the path ends (`0x48869B`): the item stays in the world unmarked (no bit `0x40000`), as without the tag, and no quest is told, while the rest of the record (group, `+0x14` bit `0x80000000`, network event) runs normally.
  With room, the item's `+0x14` bit `0x20` is cleared, the quests' hook runs (`0x471790(hero, item, 2, 0)`, docs/re/ai.md, "Followers", **hypothesis** as to what it does for an item), and the item leaves the world (`0x5FC8B0`).
  A key (category 14, `0x428170`) then enters the keys' list (`0x5DB030`) and its object is destroyed (docs/re/containers.md, "The triggers' keys"), while any other item takes bit `0x40000` and is placed at the fit found (`0x5D9F00`).
- For an entry below 18 that is the local hero's the place computes the hero's stats again (`0x5796A0`); in a game of the network it sends the event `0x13F`.
- The removal (`0x5DA630` by the item's id, `0x5DA3D0` by the cell) clears its cells.

### Drawing it (`cInventoryEntry_render`, `0x5DC430`)

- Each cell's ground is the image 165 (`GUI_main_04` (64, 192)–(95, 223), 32 × 32) at (x0 + 32 · c, y0 + 32 · r); grids of 1 × 1, 3 × 5 and 3 × 2 and two other modes draw one picture instead (171, 169, 172, 352, 353).
- Each cell accumulates tint flags in `0x5DC430` and draws one tint at alpha `0x40` in ascending override order: bit `0x01` green (`0x3D9140`), `0x02` blue (`0x3D59AB`), `0x04` red (`0xFF0000`), `0x08` yellow (`0xFFF000`), `0x10` pale yellow (`0xFFFF80`), `(bits & 3) == 3` purple (`0x91219E`), and `0x20` shop yellow (`0xFFFF00`).
  Occupied cells receive `0x02`, plus `0x04` where the hero cannot use the item (`0x54ABE0`), `0x08` on cells marked `0x20`, and `0x10` on cells marked `0x40`.
  In shops' entries 20 to 23, usable items whose buy price (`0x5BECF0`, gated on `0x5DEE30` and matching `0x5DEE60(item, 1)` via `0x43C350`) exceeds the hero's gold also receive `0x20`.
  With a held item whose offset point `(mouse.x − ox, mouse.y − oy)` lies strictly inside `(x0, x0 + 32·W) × (y0, y0 + 32·H)` and whose `w × h` footprint lies inside the grid (`col + w <= W`, `row + h <= H`), `0x5DC430` ORs `0x01` onto the footprint when `0x5DB0D0` allows a fit or swap.
  Free footprint cells thus turn green and the swapped item's overlapping cells turn purple; when refused (two or more items, or smith query `0xE == 0`), `0x5DC430` ORs `0x04` onto the footprint alone, while overhanging placements for `w <= W` and `h <= H` set no bit.
  When the held item is larger than the grid (`w > W` or `h > H`) and `(mouse.x − 2·ox, mouse.y − 2·oy)` lies in `[x0, x0 + 32·W] × [y0, y0 + 32·H]`, `0x5DC430` ORs `0x04` onto all `W × H` cells.
  **Seen**: docs/re/evidence/inventory.md, "Unusable gloves red beside a blue heavy crossbow in the grid".
  **Seen**: docs/re/evidence/inventory.md, "Script-placed runes tinted pale olive until moved".
  So the `0x40` tint shows on an item that a script put into the pack until it is moved; the `0x20` tint's items never reach the grid (docs/re/netscript.md, "The log's quest items (10260)").
- Each item is its 3D model, not an icon: `0x40E9C0` draws the type's model under an orthographic projection of the screen, centred in its `w × h` cell rectangle at scale 1.0, turned by the `Weapon.pak` inventory transform (`0x434270`: `+0x00` scale, `+0x04`, `+0x08` and `+0x0C` three turns, `+0x10` and `+0x18` offsets).
  A shield's eye moves 30 along the view's axis, which changes nothing visually (below); a second texture is chosen by the object's `+0xB0` bits 20 to 23 (`0x426320`; **hypothesis**: the quality's shine).
- The transform, in D3D's rows (`0x434270`): the scale, then `D3DXMatrixRotationX` of `+0x04`, `D3DXMatrixRotationY` of `+0x08` and the rotation about z of `−(+0x0C)` (`0x653790`), then `+0x10` added to the translation's x and `+0x18` to its z; a record whose scale is 0 leaves the model as it is.
  The turns are radians (the torch 5633: 1.65, −1.52, 0.25, 0; the potions: 2.5 and no turn).
- The game's frame of the models mirrors the files' y (`0x411F50`; docs/re/effects.md, "The turns about the upright and the quads' sides"; docs/re/drawing.md, "The models' turn"), so the turns about x and z run the other way against the models' files (**seen**: docs/re/evidence/inventory.md, "Grid model orientations of torch 5633, arms 1218, staff 2666 and shield 1200").
  The 30 passed for a shield (`0x427CD0`, where the flags' bits 1 and 4 are clear) is not a turn but the eye's place `v` along the view's axis (`0x40EBBA` to `0x40EDF9`), where the grid passes 0 and the quest book −100.
  The eye stands at `(512 − x, v, y − 384)` and looks along `−y` under an orthographic projection (docs/re/questbook.md, "The hero's book"), so `v` moves the model's depth within the near and far planes alone and changes nothing of what is seen.
- The model's texels are blended by their alpha with no alpha test, as every window's item is (`0x40E9C0`; docs/re/drawing.md, "The models' light"): a texel of alpha 0 leaves the cell's ground as it is, one of the alpha `a` lays `a` of itself over `1 − a` of the ground.
- The smith's upgrades' token (`verbessern.grn`, texture 7915, 64 × 64) shows round by that blend alone: its texels beyond 0.93 of its half side from its middle (1,112 of 4,096) have alpha 0, with a partial-alpha rim within 0.93 to 0.98 (**confirmed** on the texture).
  **Seen**: round in its window's sockets (docs/re/evidence/inventory.md, "The smith's upgrades' token round in its sockets").
- The item textures' alphas (**confirmed** on the textures): the 2,100 types of the items' categories (5, 6, 8, 9, 13, 15 to 29 and 33; docs/02 §6.1) bind 1,038 textures, each type its `items.pak +0x08` where it has one, else its model's own.
  - 207 of the textures hold texels of alpha 0 and 171 texels of a partial alpha, all of them the 4-bit steps of 17 (docs/02 §3.1).
  - Each of the 171 holds alphas of 68 to 238, which the models' alpha test would pass (docs/re/drawing.md, "Blending"), 109 of them alphas of 68 to 221; 80 hold alphas of 17 to 51 too, which it would drop.
  - 69 of them hold 1 % of their texels or more at 68 to 238, and 37 at 17 to 51; 435 types bind a texture of alphas of 68 to 238, and 325 one of 17 to 51.
  - The most translucent: the quest item 6026 (all its texels 85 to 221), the bubbles 6091 and 6092 (all at 204 or less, 44 % at 17 to 51), the crystal bars 5123 to 5125 (70 % at 102 to 238), the locks of hair 6018 to 6020 (30 %), the sunglasses 3208 to 3210 (their lenses, 24 % at 119 to 238) and the potion 3999 (20 %).
  - Among the common items: the potions' bottles 5056 to 5064 and 3904 (7 % of their texels at 68 to 238, 3 % at 17 to 51), the 141 books and scrolls 4097 to 4639 of one texture (6 % and 3 %), the gold piles 3903 and 5132 to 5135 (3 % and 2 %) and the smith's upgrades' token (2 % and 0.5 %, its rim).
- The sockets: up to four icons of 8 × 8 along the bottom of the item's rectangle from its left, 2 pixels over its bottom edge, the images 393 to 395 (`GUI_main_icons`) for an empty socket of the kinds 1 to 3 and 396 to 398 for a filled one (`0x5BE9C0` the count, `0x5BE9E0` the kind, `0x5BEAE0` filled), drawn after the item's model.
  `0x5BE9E0` takes kind 4 as 3, so its icon is the gold one; the `n`-th icon stands `n` of its image's widths from the left, matching the `n`-th socket's kind at `+0x124…`.
  **Seen**: docs/re/evidence/inventory.md, "Daggers' two silver socket icons at the Seraphim's start".
  **Seen**: docs/re/evidence/inventory.md, "Socket icons in the smith's grid, equipment slot and weapon set".
- An item whose cell's type disagrees, or that another holds (`+0x30`), is logged and left out of the grid.

### The clicks on the items' page (`0x6C0150`)

- The cell is the one under the cursor less the held item's offset (§6); a click outside the grid does nothing.
- The left button with the cursor empty: the cell's item leaves the grid (`0x5DA3D0`) onto the cursor, with no sound.
- The left button without Shift with something other than an item on the cursor (kinds 2 to 5: spell, art, combo or smith upgrade): `(9, 2)`, `UI_INV_PUTFAILED01` (7004).
- The left button with an item: where it fits, its top left goes to the cell, the cursor is emptied and `(9, 1, its category)` plays `UI_INV_PUT*`; else, over exactly one item, that item leaves the grid, the held one is placed and the other goes onto the cursor (a swap); else nothing, with no sound.
- The right button: an item whose name begins with `Use:` runs that function of the scripts (`0x4A71F0`, `0x46BF40`), as `Take:` does as it is picked up; else the page sends `UI_WND_EQUIPMENT` the UI event `0x2C` of the sub-kind 1 (equip it, §4); a type for which `0x43F710` holds shows or hides `UI_WND_CUBE` (below).
  The name is the script manager's entry of the item's id with prefix `Use:`, added by `CreateObj`'s tag `0x83` (`0x486263`, docs/re/netscript.md); the function runs with the item as its object, the click counts as taken (the cube test `0x43F710` still runs), and the item leaves the grid (`0x5DA630`) with no sparkle and no sound.
  A quest's item never reaches the grid, so that its `Use:` never runs (docs/re/netscript.md, "The log's quest items (10260)").
- The cube: `0x43F710` holds for type 5199 alone, a `chest.grn` of category 15 beside the town stash 5200, which no record of the 20 trees makes, no static places and no drop's pool holds, so it never reaches a backpack.
  The right button on it sends `UI_WND_CUBE` the UI event `0x13` with flag 1, toggling its visibility (`0x731CE0`), and the click counts as taken (`0x6C0C65`–`0x6C0D81`).
  `cUI_Cube` (`0x6E89D0`, vtable `0x896B88`, manager's `+0xD4`, 640 × 320) has a backdrop and forty frame statics (`0x6E8C50`, ten chosen at random along its foot) with inventory entry 25's 3 × 5 grid at (336, 80) (`0x6E8C00`).
  Its input is the window's own (`0x726FF0`), and nothing outside that draw and an unreferenced getter (`0x6E8AD0`) names or fills entry 25.
  An unreferenced function beside them (`0x6E8AF0`) reads three items' magic records, counts them and answers 0 (**hypothesis**: the start of a combining that the release left out), leaving the cube an unfinished window unreachable in play.
- Where neither took it: a bridle (29) goes onto slot 0 of the hero's horse, returning the old bridle to the cell; weapons (5) and shields (13) go to the taskbar as message 5 (into the selected weapon set, §5).
  Any other category sends the hero object event `0x10` with the item (its use; **hypothesis** that the item's handler removes it); an item taken by equip, set or script leaves the grid.
- Shift and the left button runs before `0x6C0150` inspects the cursor (`0x655550`), so it acts regardless of cursor kind (0 to 5) and never plays `UI_INV_PUTFAILED01` (7004).
  With a shop open to the merchant (`0x75A9B0`), the item leaves the grid, the merchant receives UI event `0x2E` 7, and its price (`0x5DEE60`) is added to gold (`0x57FD80`).
  With the town stash shown (`0x75AA10`: manager's `+0xC0`, `UI_WND_CHEST`) it moves to store reference `0x11` where it fits (`0x5DEBC0`, `0x5DECC0`), and with players' trade shown (`0x75AA30`: `+0xD8`, `UI_WND_TRADE`) while its `+0xBB4` is 0 (`0x6EBC40`; **hypothesis**: not yet accepted), to trade reference `0x1A`.
- Shift and the left button with none of those windows: where the hero answers its query `0x51`, the item is destroyed for its value in gold; else the engine's event `0x14` is sent with the item and the hero, and the engine drops the item at the hero's place (`cEngine_receiveEvent`, `0x618090`: `cEngine::dropItem`, `0x611620`, with the hero's `+0x18`).
  The query `0x51` (`cCreature`'s `0x55D260`) answers 1 for a player's hero (`0x426650`) whose count of `+0x4F8` at 53 passes 6: seven pieces of the set 53 worn (the counts by set, docs/re/sets.md §1 and M19).
  On that path (`0x6C0477`–`0x6C04D3`), the item leaves the grid first (`0x5DA630`); when the hero answers 1, the item object (`0x5FE000`) is asked query 3 (`cItemBase`'s `0x5C70C0`: its record's price, `0x5BEB30(−1) + 8`), destroyed (`0x5FBDB0(id, 1, 0, 0)`), and the price added to the hero's gold (`0x57FD80` on its stats).
  With Shift the press takes no item onto the cursor, whichever way it goes.
- Shift and the right button on a potion (category 9): of the followers in the hero's list `+0x39C` below 99 % of their health, the one of the lowest most health drinks it.
- The UI event `0x2C` of the sub-kind 2 (from the equipment window) puts the item at the first fit by columns; of the sub-kind 3 (a swap from it) it puts the old item into the cell that the new one left.
- In hardcore mode (`0x182EE50 != 0`) once the hero's death count in `cStatsManager` (`0x4246F0`, `+0x56F4`) is non-zero, `0x6C0150` (`0x6C01E7`) returns 1 immediately and ignores every click on the items' page.
  The same guard blocks equipment clicks (`0x6B6B4D`), gold-line drops (`0x6A629E`), weapon-set clicks (`0x6E1E0C`), and starting player trade (`0x617871`).

## 4. The equipment window (`cUI_Equipment`)

- Its ground is the image 376, `GUI_main_ornament.TGA` 256 × 256 at (0, 0), drawn at an alpha of `0x9F` (`0x6BAC80`).
- Its frame (`0x6BAC80`) lays eight right-edge pieces from y = 10 down at `256 − anchor[2]`, each stepping by its height: image 34 where `⌊rand() · f32(1/32767) · 100⌋ > 40` (59 of 100 values `0..=99`, via `[0x890718]` and `[0x890998]`), else `⌊rand() · f32(1/32767) · 2 + 34⌋` (34 or 35 equally, in the remaining 41 of 100).
  It also lays four horizontal steps from x = −1, each advancing by its bottom piece's width: top pieces at `−anchor[1]` (50, 7, 7, and 51 shifted +3 right) and bottom pieces at `256 − anchor[1]` (60, two of `⌊rand() · f32(1/32767) · 5 + 15⌋`, and 61 shifted −3 left).
- At each draw it makes its slots again where the hero's type has changed (`0x6B7700`): the type 1 by `0x6B97D0`, 2 by `0x6B8290`, 3 and 5 by `0x6B88E0`, 4, 6 and 7 by `0x6B9050`, 8 by `0x6B9DA0`, 9 by `0x6BA510`.
- Each slot is a `cUI_Static2` at the field `+0x15C + 4 · i`, `i` the creature's slot of equipment (docs/re/equipment.md), with the category it takes at `+0x326 + 20 · i`; the slots 12 and 13 (the hands) and 18 (the horse) have none.
- The window has 32 such fields, to `+0x1D8`: as the hero's type changes, its draw deletes the control of each and sets it 0 before the type's maker fills its own (`0x6B7700`).
  The makers fill the fields of the slots 0 to 17 alone: no code of the window (`0x6B6410` to `0x6BB300`) stores into `+0x1A4` to `+0x1D8`.
  The window's code clears no slot's flag 1, only its `0x20000` as the draw tints it (`0x6B78C4`), so its slots show while it shows (**hypothesis** for code outside the window).
- The Seraphim's slots 0, 1, 2, 3, 5, 6, 8, 9, 15 and 17 are named `UI_EQ_HELMET`, `UI_EQ_ARMOR`, `UI_EQ_BELT`, `UI_EQ_BOOTS`, `UI_EQ_ARMS`, `UI_EQ_AMULET1`, `UI_EQ_RING1`, `UI_EQ_RING2`, `UI_EQ_SHOULDERR` and `UI_EQ_WINGS` (**seen**, docs/re/evidence/inventory.md, "The interface's lists of the inventory's windows").
  Each stands at its frame's place of the table below, of the flags `0x4005`, and her other fields hold none (**seen**, docs/re/evidence/inventory.md, "The interface's lists of the inventory's windows").
  The makers name the others `UI_EQ_GLOVE`, `UI_EQ_AMULET2`, `UI_EQ_RING3`, `UI_EQ_RING4` and `UI_EQ_GREAVES`, and the Dwarf's (`0x6B9DA0`) its shoulder `UI_EQ_SHOULDER_R` and its cannon `UI_EQ_CANON` (the slot of each of the first five a **hypothesis** by its name).
- The window is `UI_WND_EQUIPMENT`, the manager's `+0x88`, an object of `0x594` bytes (`0x759BC3`); its children are its frame's 16 `UI_STATIC` alone (**seen**, docs/re/evidence/inventory.md, "The interface's lists of the inventory's windows").
- It keeps apart the slots, a `STATIC` embedded at `+0x1DC`, 256 × 256 at its corner (**hypothesis**: its ground), and the Dwarf's button, a `DEFAULT_BUTTON` embedded at `+0x258`, (846, 493) 32 × 31, flagged shown for the Seraphim too (**seen**, docs/re/evidence/inventory.md, "The interface's lists of the inventory's windows").
- The Dwarf's button of the skill 33 at (190, 105), the images 1607 and 1608, or 1609 and 1610, which shows the smith's window with him as the smith (docs/re/blacksmith.md, "The Dwarf's smithing").
- Their frames, of `GUI_main_04` unless named: helmet 146 (64 × 64), armour 147 (64 × 96), boots 150, arms 152, shoulder 162 and greaves 163 (64 × 64 each), belt 148 (64 × 64, Seraphim and Gladiator) or 149 (64 × 32).
  Gloves are 151 (64 × 32), amulets 153 and 154 and rings 155 to 158 (32 × 32), wings 164 (96 × 96), and the Dwarf's cannon 1611 (`GUI_main_17`, 64 × 96).

The slots' places in the window, (x, y) of their frames' corners:

| Slot (category) | Seraphim | Gladiator | Mage, Wood Elf | Dark Elf, Vampiress, Daemon | Dwarf |
|---|---|---|---|---|---|
| 0 helmet (17) | 96, 6 | 96, 6 | 96, 6 | 96, 6 | 96, 6 |
| 1 armour (6) | 16, 80 | 96, 80 | 96, 80 | 96, 80 | 96, 80 |
| 2 belt (19) | 176, 186 | 176, 186 | 176, 218 | 176, 218 | 96, 186 |
| 3 boots (18) | 96, 186 | 16, 186 | 16, 186 | 16, 186 | 16, 186 |
| 4 gloves (24) | – | 16, 146 | 16, 146 | 16, 146 | 16, 146 |
| 5 arms (22) | 16, 186 | 16, 76 | 16, 76 | 16, 76 | – |
| 6, 7 amulets (20) | 208, 74 | 192, 82 | 176, 82; 208, 82 | 192, 82 | 176, 138; 208, 138 |
| 8–11 rings (8) | 208, 112; 208, 148 | 176, 120; 208, 120 | 176, 120; 208, 120; 176, 158; 208, 158 | as the Mage's | 176, 172; 208, 172; 176, 206; 208, 206 |
| 14 cannon (33) | – | – | – | – | 176, 6 |
| 15 shoulder (21) | 176, 6 | 176, 6 | – | 176, 6 | 16, 76 |
| 16 greaves (23) | – | 96, 186 | 96, 186 | 96, 186 | – |
| 17 wings (25) | 96, 80 | – | – | – | – |

- The slot's test (`0x43EFC0`): slot 0 takes category 17, 1 takes 6, 2 takes 19, 3 takes 18, 4 takes 24, 5 takes 22, 6 and 7 take 20, 8 to 11 take 8, 14 takes 33, 15 takes 21, 16 takes 23, and 17 takes 25 (for 1, 5, 14, 16 and 17 also `0x4263A0`, not read).
  Slot 12 takes a shield (where `0x4263A0` holds), a bow or a pistol (`0x427E30`: its `Weapon.pak` kind 7 or 13) and a crossbow or a musket (`0x427E80`: 12 or 14), and is the torches' (5632, 5633) only slot; slot 13 takes any other weapon (where `0x4263A0` holds).
- A slot glows green (`0xAF00FF00`) while the cursor holds an item of its category that the hero may use, red (`0xAFFF0000`) for one it may not or one the slot does not take, and white (`0xAFFFFFFF`) only while the cursor is empty.
  **Seen**: with a healing potion on the cursor every slot glows red (docs/re/evidence/inventory.md, "Equipment slots glow red with a healing potion on the cursor").
- A worn item is its 3D model centred in its slot (`0x6B75A0` keeps a slot's record), with its sockets' icons as in the grid (**seen**: a worn helmet of one socket shows its icon at the slot's bottom left, docs/re/evidence/inventory.md, "Socket icons in the smith's grid, equipment slot and weapon set").
- A slot hovered shows its item's description in the manager's tooltip (`0x75B1E0`) at its right edge and 8, at its top; an empty slot shows its own text (style `0x209`).
  For a worn item it requests flags `0x5F` in style `0xA` (top left kept 16 pixels inside the screen, kept across control changes) with its sockets' row.
  An empty slot's text is the tooltip its class's builder assigns to its control (`0x7327A0`), centred on the slot's top left after the manager's rest, on controls named `UI_EQ_*`.
  Its keys are `UI_SLOT_HELMET`, `_ARMOR`, `_BELT`, `_BOOTS`, `_GLOVES`, `_BRACERS` (arms), `_AMULETT` (both amulets), `_RING` (every ring), `_CANON`, `_SHOULDER` (Dwarf `UI_EQ_SHOULDER_R`, others `UI_EQ_SHOULDERR`), `_GREAVES` and `_WINGS`.
  **Seen**: docs/re/evidence/inventory.md, "Empty and worn equipment slot tooltips on the Seraphim".
- While the hero holds any counted piece of a set or reaches a dominance bonus (`+0x1F4` bit 31; docs/re/sets.md §1), the window shows the image 167 (168 hovered; `GUI_main_04`, 45 × 45) at the screen's (678, 400), whose hover lists the set's bonuses (`0x5711F0`) at (512, 256).

### Who may use an item (`0x54ABE0`, `0x5BF810`)

- First its classes (the item's virtual `0x38`, `0x5BF810`): the record's bits (`+0x04` bits 0 to 5, 22 and 23; item `+0x11C`) map hero types 1 to 9 to bit 0 Seraphim, 1 Gladiator, 2 Mage, 3 Dark Elf, 4 Wood Elf, 5 Vampiress (types 6 and 7), 22 Dwarf, 23 Daemon.
  No bit, or all of them, allows any class; bit 6 allows none; a class variant (`0x43CA20`) writes the taker's class bit.
  **Confirmed** on the data: in `Weapon.pak` `+0x04`, each class-specific starter item carries its class's bit alone (Seraphim 4007 bit 0, Gladiator 4054 bit 1, Mage 3219 and 7904 bit 2, Dark Elf 7903 bit 3, Vampiress 4028 bit 5, Dwarf 3018 bit 22), while the shared starter weapons and shields (7900, 7901, 7902, 7905, 7906, 7908, 7909) carry all eight hero class bits (`0x00C0003F`).
- The weapons' kinds (`Weapon.pak +0x1E`): the Dwarf may not use the kinds 4, 7 and 12, the Daemon not 7, and the kind 3 is the Gladiator's and the Dwarf's alone; the Dwarf may not use the bridles (29), and the types 1800 to 1804 are for no hero.
- The classes' variants (`0x43CA20`), for an item of some classes but not all: loader `0x42FAB0` reads `scripts/Rustungenswitch.txt`, else `bin/Rust.bin`, into groups of pairs of a creature's key and a variant's type (85 groups of 13 pairs at most).
  With flag `0x949908` set (1), it stores on each variant type's record at `+0x74` (which `items.pak` leaves 0) the index of the last group listing it.
  The test walks a fixed item (types 2000 to 2999 and 6500 to 7999) up its parents' chain to its root, six parents at most; a ring or an amulet (categories 8 and 20) or a group index of 0 has no group.
  The creature's key is its type but for a few: the Vampiress's night form 7 her 6, the types 105, 108 and 141 the Wood Elf's 5, 133, 140, 146, 319 to 321, 326, 327 and 693 the Dark Elf's 4, and others keys of their kinds (40 and 77 key 39, 85, 86 and 130 key 38, 118, 127 to 129, 142 and 143 key 76, 304 to 306 key 314, 307 and 308 key 313, 322, 689 and 690 key 315, 699 key 316).
  A group that lists no pair of the key, or an index past the groups, answers `0x7E60`, which refuses the item; a listed key below 32, a hero's, answers 0 and the classes' bits decide; a listed key of 32 and above answers its variant's type, and the item takes the taker's class (its classes' bits cleared and the taker's set), allowed.
  The groups list the keys 1 to 6, 38, 39, 76 and 313 to 316, never the Dwarf's 8 nor the Daemon's 9.
  **Seen**: docs/re/evidence/inventory.md, "Armour 3080 and helmet 3084 refused by 0x43CA20 on the Seraphim".
- Then the requirements of the item's record (`0x5BEB30`): byte `+0x14` at most the hero's level (`+0x3FE`); `+0x15` strength (stats `+0x10`, creature `+0x3B8`), `+0x16` dexterity (`+0x3BC`), `+0x17` charisma (`+0x3C2`) and `+0x18` endurance (`+0x3BA`) at most the hero's.
  Skill `+0x1A` must be at least level `+0x1B` (`0x582450`); the tooltip names them by keys `INVENTAR_MIN_*`.
- The test reads the item's own record at `+0x118` (`0x5BEB30` with −1), so a made item's classes and skill are those its maker wrote (docs/re/items.md), and the tooltip's class line and colour read the same record (`0x5C12F0`, `0x5C14C0`).
  With its second argument set the test stops after classes and kinds: `0x6B6690` calls it so a second time to choose `NOTMYITEMLVL` over `NOTMYITEM`, and the sets' window likewise; pick-up (`0x558080`), grid tint (`0x5DC5C0`), slot glow (`0x6B7700`), sets, runes (`0x5CD100`) and followers' hands (`0x6D6760`) test the whole.
- No record of `Weapon.pak` asks an attribute, and 131 ask a skill.
- `+0x14` is the level an item asks of its holder and `+0x19` is the item's own level (**seen**: docs/re/evidence/inventory.md, "Dagger 1712 level requirement on the Daemon at levels 21 and 22").

### The clicks on the equipment window (`0x6B6690`)

- Each needs the hero alive and acting (`0x549080`: not in the AI's state 9, not the action 6, its health above 0).
- The left button with the cursor empty: the slot's item is taken off (`0x556A30`) onto the cursor, with no sound.
- With an item the hero may not use: `(9, 6)`, `NOTMYITEM`, where the class refuses it, else `(9, 8)`, `NOTMYITEMLVL`; nothing moves.
- With an item it may use that the slot takes: the old item is taken off, the new one put on (`sdk_EQUIP`) with `(9, 5, its category)`, and the old one goes onto the cursor; an item that the slot does not take does nothing.
- The right button on a worn item: the inventory is asked (the event `0x2C` of the sub-kind 2) to put it at its first fit, and then it is taken off.
- An item sent from the grid (the event `0x2C` of the sub-kind 1) goes into the first slot 0 to 18 of the window that takes it and is empty, else the first that takes it, the old item back into the cell that the new one left (the sub-kind 3); the refusals are as above.

## 5. The weapon sets (the taskbar's left slots)

- The weapons and the shields are worn in five weapon sets of two halves (0 the left hand, 1 the right), kept in the inventory's entry (`0x5D8700` reads, `0x5D8730` writes): set `s`'s half `h` is the 12-byte entry at index `258 + 2s + h` (from `+0xC18`).
  Its `+0` is the item's id and its `+4` and `+8` hold the model the taskbar draws in the slot, loaded when put there by the type's model and texture (`0x426250`, `0x4262B0`); a half above 1 is clamped to 1, and in a network game the write sends event 299.
- The hands draw any type of a `Weapon.pak` record (**seen**: the Seraphim's heavy crossbow 2563 in her left hand, docs/re/evidence/inventory.md, "Heavy crossbow 2563 in the Seraphim's left hand").
- **The selected set follows the hands** (docs/re/interface.md, "The slots' drawing"): the taskbar's draw (`0x6E3D10`, while its `+0x10` bit 0 is set; **hypothesis**: while the bar is shown) draws the sets' slots (`0x6E29E0`).
  At the selected set's slot (`0x5D9BA0(0)`), unless the sets are locked (`0x5D8FD0`), it compares the set's two halves with the hands' items (`0x556F50` of 12 and 13: the slot's item, none for a cosmetic default item):
  - both hands empty and a half holding an item, it empties both halves (`0x5D8970` with 0 and 0, at `0x6E2F36`);
  - else, where either half differs from its hand, it writes the left hand's item into the half 0 and the right hand's into the half 1 (`0x5D8730` at `0x6E308C` and `0x6E30F6`).
  It never puts a set's item into a hand, which the set's change (`0x6E1690`) does.
  So whatever puts an item into a hand or takes one out, a pick-up, the throw of 1013 or the equipment's clicks, changes the selected set within its frame, and the other sets keep theirs.
  **Seen**: docs/re/evidence/inventory.md, "Selected weapon set following the Gladiator's hands".
- `0x5D8730` and `0x5D8970` load a half's model (`+4`, `+8`) only for an item and keep the old one when writing 0, but the slot draws a half only while its id names an object (`0x6E29E0`: `0x5D8700`, `0x5FE000`, then `0x5D8D40`), so an emptied half draws nothing (**seen**: docs/re/evidence/inventory.md, "Emptied weapon-set half drawing nothing after a sword throw").
- An item that a set named while it lay in the world would be taken from the ground by the set's change, as `sdk_EQUIP` takes an item out of the world wherever it lies (`0x5FC8B0` where its `+0x14` bit 2 is clear), and by the hero's save (`0x604690`, docs/re/arts.md, "The Gladiator's", 1013); the draw above leaves no frame in play where a set names one (**hypothesis**: a bar not drawn would).
- The held item dropped on a set (`0x6E14C0`) tries the half under the cursor first, then the other: success plays `(9, 3)` and selects the set (`0x6E1690`).
  `0x6E0E30` returns 0 immediately when weapon sets are locked (`0x5D8FD0() != 0`, blocking both take-out and put-in) or when the hero is not alive and acting (`0x549080() == 0`).
  When both halves fail in `0x6E14C0`, an empty cursor is silent and returns 0, while a non-empty cursor plays `(9, 7)` (`NOTMYITEMLVL`) when `0x54ABE0(id, 0) == 0` and `0x54ABE0(id, 1) != 0`.
  In every other non-empty-cursor failure (class/kind refusal, locked sets, hero dead or unacting, non-weapon/shield, or structural refusal) `0x6E14C0` plays `(9, 4)` (`NOTMYITEM`), after which `0x6E1BC0` (`0x6E1E94`) still calls `0x6E1690` without `(9, 3)`.
  The slot's left half is half 1, the right hand's, as its model is drawn there (docs/re/interface.md, "The slots' drawing"); the click takes this path only in the bar's edit mode (while the inventory window is open), else it only selects the set.
  With the cursor empty (`0x6E0E30`), the item of the half under the click, else of the other, goes onto the cursor, the left hand's weapon moving into the right hand where the right's goes, the set chosen again, with `(9, 3)`; a set of nothing chooses the set alone.
  With an item held, the item that the put replaces goes onto the cursor; with an item sent from the grid (the taskbar's message 5, below) it goes back into the grid at its first fit (the UI event `0x2C` of the sub-kind 2).
  The message 5 tries the selected set's half 0, then its half 1, with `(9, 3)`; refused, `(8, 3)` where the hero may use the item (`CANTCARRYMORE`), else `(9, 7)` or `(9, 4)`.
  **Seen**: docs/re/evidence/inventory.md, "Taking and returning the Seraphim's sword on a weapon-set slot".
- The rules (`0x6E09C0`): the hero must be able to use the item; a shield goes into half 0 alone and replaces a two-handed weapon; a two-handed weapon (`0x5CECD0`) takes the set alone, refused when the set holds two items and swapped when it holds one.
  A one-handed weapon goes by its hands (`0x5CEC00`: 1 left, 2 right, 3 either), half 0 requiring a hands-3 weapon in half 1 and the hero's Dual Wielding skill 6 (`0x582450`, docs/re/fight.md); any replaced item goes onto the cursor or back into the grid.
- A weapon's hands (`0x5CEC00`) and whether it takes both (`0x5CECD0`) go by the weapon kind of its type's record (`Weapon.pak +0x1E` through `0x434030`, docs/02 §6.2), but for the fist weapons 4067 to 4072, which these name by the record's parent (`+0x24`) where it has one, else by the type.
  The rule gives a shield (`0x427CD0`, the category 13) the hands 1.

  | Kinds | Hands | Two-handed |
  |---|---|---|
  | 0 (bare hands), 1 (swords and axes), 5 (daggers), 6 (throwing weapons), 10 (the dark elves' blades) | 3, either | no |
  | 2 (two-handed), 4 (staves and polearms) | 2, the right | yes |
  | 3 (the two-handed axe), 7 (bows), 12 (crossbows) | 1, the left | yes |
  | 13 (pistols), 14 (muskets) and any other | 2, the right | no |
  | the fist weapons 4067 to 4072, whatever their kind | 2, the right | yes |

- So a pistol or a musket is a weapon of one hand, the right's: a set takes it into its half 1 alone, and a shield into its half 0 beside it, whichever comes first.
  No other test of the drop (`0x6E14C0`, `0x6E0E30`), the set's change (`0x6E1690`) or `sdk_EQUIP` (`0x555E00`) refuses a shield beside a gun, and a gun's description has no line of two hands (`0x5CF066`, by `0x5CECD0`).
  **Seen**: a Dwarf's sets took the shield 1204 and the musket 1853, and the shield 2804 and the pistol 1855, the shield first or the gun first, and he held each pair, the shield in the slot 12 and the gun in the slot 13 (docs/re/evidence/inventory.md, "A Dwarf's gun beside a shield in a weapon set").
  **Seen** in the same run (docs/re/evidence/inventory.md, "A Dwarf's gun beside a shield in a weapon set"): the bar's slot drew both items of the set; he shot the musket from his shoulder, the shield on his left forearm; neither gun's description had the line of two hands that a hammer of the kind 3 shows.
  The musket's clips of the stance, the run and the shot hold its barrel in the left hand, so that a shield beside it lies across the barrel, where the pistol's hold the gun by its butt in both hands, the shield behind it (**seen**, and **confirmed** on the clips: docs/re/motions.md, "The Dwarf's guns in his hands").
- The guns are the Dwarf's alone (**confirmed** on the data): each record of the kinds 13 and 14 carries, of the heroes' class bits ("Who may use an item" above), his bit 22 alone.
  The muskets 1849, 1853 and 1854 take 2 × 4 cells, and 7819, 7820 and 7821 derive from them in that order; the pistols 1855, 1856 and 1857 take 2 × 2, 7816, 7817 and 7818 derive from them in that order, and 7724 from 1856; no record of another kind derives from a gun.
  So no follower takes one (docs/re/ai.md, "A hireling's hands"), and no creature of the campaigns holds one (docs/re/fight.md, "A gun's shot").
- Of the sets of items (`sets.bin`), the set 52 holds the pistol 7724 among its six pieces and the set 53 the Dwarf's shield 7735 among its seven, so that the set 53's bonus of seven pieces (docs/re/sets.md §3) asks that shield worn; no set holds a musket (**confirmed** on the data).
- The rule answers 0 (refused), 1 (put into an empty place), 2 (put, replacing the returned item) or 4 (put by trying the other half).
  It refuses everything while `0x5D8FD0` holds (inventory entry `+0x1162` bit 0, set by taskbar message 9 when its value is 0 and cleared otherwise via `0x5D8FB0` at `0x6E26D7`; **hypothesis**: the weapon sets' lock), any item outside categories 5 and 13, and any item the hero may not use (`0x54ABE0`).
  A shield, into the half 0 alone: beside a one-handed weapon or none it takes the half 0's place, the old shield replaced; beside a two-handed weapon in the half 1 it replaces that weapon where the half 0 is empty, else it is refused.
  A one-handed weapon into half 1 needs hands 2 or 3 and replaces a two-handed weapon of either half, else half 1's item.
  Into half 0 it needs hands 3, a hands-3 item in half 1 and the hero's skill 6, replacing a two-handed weapon of either half or half 0's item; an empty set therefore takes a hands-3 weapon into half 1 alone, and the drop's second try puts it there.
  A two-handed weapon dropped on a half other than the one its hands name (the half 0 for the hands 1, the half 1 for the hands 2) is tried on the named half, the rule answering 4 where that takes it; on the named half it takes the set alone: into an empty set, or in place of its one item, refused where both halves hold one.
- A weapon put into the half 0 of an empty set moves to the half 1 unless its hands are 1; the half 1's weapon taken, the half 0's moves to the half 1.

## 6. The cursor's item

- `cMouse +0x68` holds a record of 20 bytes: `+0` the kind (1 an item, 2 to 4 others), `+2` the item's category, `+4` its id, `+8` its type, `+0x10` its picture (the items table's `+0x04`).
- `0x655580` sets it with the offsets (−32, −32); with no picture (`+0x04` 0, as for the weapon 1724 in `Items.pak`; **hypothesis** for every item) the cursor draws the item's 3D model at the cursor (`0x6546E0` with the flag 2, `0x6548A0`) rather than a quad of 64 × 64 at (−32, −32).
- For the model the offset is 8 · w for an even width and 16 · w − 16 for an odd one, the height likewise; the cell of a click or a highlight is the one under the cursor less that offset (`0x655810`, `0x655870`): the item's top left cell.
- While held, the item is drawn centred on the cursor, the system's arrow is hidden, and the grid's highlight follows the interface's own cursor (**seen**: docs/re/evidence/inventory.md, "Held healing potion on the cursor and grid highlight").
- An item picked up while the items' page shows and the cursor is empty goes onto the cursor (docs/re/items.md, "What becomes of the item", its branch 6, **confirmed**).
- A click on the world's ground with an item held calls `0x611E20`, `cEngine::dropItem` (`0x611620`, **confirmed**): the item drops beside the hero, not at the clicked point, searching from the hero's cell toward the point along the 8-direction table at `0x95DCB0` for a walkable neighbour (`0x636C10`), alternating outward up to 8 directions.
  It enters the world there 60 units over the ground and flies (`0x44DED0`) with velocity (`rand() % 21 − 10`, `rand() % 21 − 10`, 50) and spin `rand() % 13 − 6` about each axis; in a network game event `0x140` is sent.
  The item keeps its id, and so the script manager's entry of its `Use:` function.
  **Seen**: a whisky barrel that a script made with its `Use:` function, dropped from the cursor and picked up again, kept its id, and its use from the backpack ran that function with the barrel's id and took the barrel from the grid (docs/re/evidence/inventory.md, "A whisky barrel dropped, taken again and used").

## 7. The potions and the belt

- The belt has no slots of its own: its slot k shows the first potion of the belt's kind k in the grid, row by row (`cInventoryEntry::getPotionRef`, `0x5DA8C0`).
- The belt's kinds by type (`0x43F760`, the category 9): 1 (red) 3999, 5056 to 5058, 5140, 5145 and 5171; 2 (purple) 5137, 5142 and 5168; 3 (blue) 5059 to 5061, 5138, 5143 and 5169; 4 (green) 5139, 5144 and 5170; 5 (yellow) 5062 to 5064, 5141, 5146 and 5172.
  The old potions among them, 3999 and 5056 to 5064, are never objects, as the object maker makes them the new ones (docs/re/netscript.md).
- The kind 1 chooses: with `m` the share in per cent of the health missing, each of 5171, 5145, 5140 and 3999 has a threshold, a balance's value (`0xAD5680`, `0xAD5688`, `0xAD5684`) over the difficulty's divisor (`0xAD568C`), at most 100, and the potion of the smallest threshold above `m` is drunk.
- A click on a belt's slot (the engine's event `0x17`, `0x612FA0`): the left button drinks the potion (`0x54AA80`), which leaves the grid; the right button, for the kinds 1, 2 and 4, gives it to the follower of the lowest most health among those below 99 % of their health; a key calls it with the kind 6, the kind 1, or 5 with Shift (Space, as the slot's tooltip names it).
- The keys (`cEngine_receiveEvent`, `0x618090`), on character events that a key press posts and repeats while held once no interface window takes them: Space drinks kind 6 (healing, or yellow with Shift) once per press, latching at engine `+0x1C8` until key release; Q drinks kind 2, W 3, E 4 and R 5 on every repeat; B gives kind 1 to a follower as the right button does.
  The right button's potion uses the slot's choice by the hero's own missing-health share, as the left button does; followers weighed are creatures in the hero's list (`+0x39C`, 9-byte entries, at most 100) whose health over most is below 0.99, choosing the lowest most health from 99,999 down (first on ties), drinking nothing if none qualifies.
- A use (`0x54AA80`): a living hero sends a potion (9), a book (16) or a rune (28) the object's event `0x10`.
  A rune's handler (`cItemUpgrade`, `0x5CD100`) takes its art from `items.pak +0x6A` (`0x43AF10`) and does nothing where that is 0 or the hero may not use the rune (`0x54ABE0`).
  It takes its art of the weapon arts' table where that holds it for the hero's class, else of the spells' where that holds it for the class (`0x4D1AF0` with `0x4D1B20`, `0x4D2310` with `0x4D24C0`; docs/re/arts.md, "The runes"), and else posts the event (7, 2) and reads nothing.
  It teaches a taken art or raises it (`0x580750`, `0x581D40`, `0x581F80`), the rune used up where that holds.
  An item that then has `+0x14` bit `0x8000000` leaves the grid and is destroyed; the potion's handler (`0x5CAA60`) plays its sounds (docs/re/sound.md).
  When a rune is used up (`+0x14` bit `0x8000000`, `0x5CD2F6`), its handler sends `UI_TABPAGE_SPELLS` interface message `0x11` with flag `0x20000` (a `cEventUI2` through `sdk_SACRED_KERNEL_RECV`), like the book's message below, before removing the rune from the grid (`0x5DEBC0`, `0x5DEC90`, `0x5D8000`); a refused rune sends none.
  The tab control takes the message for the page's tab, which flashes 1.28 s by it (§2, the tabs' flash); the page takes nothing of it, its art flashing by its entry's bit 0 alone (docs/re/arts.md, "The spells page").
  A book's handler (class `0x5CBF80`, vtable `0x891CA0`, handler `0x5CBFC0`; category 16 books and scrolls) takes the hero's event `0x10` (kinds 6 and `0x22`): its type joins the hero's inventory entry's read-books list at `+0xC` when not yet listed (`0x5DD5D0`, sending network event `0x144` first for entries below 17).
  A book new to that list sends `UI_TB_BOOK` flag `0x20000` (1 s button sparkle, docs/re/interface.md, "The buttons"; **seen**, docs/re/evidence/inventory.md, "First scroll 4097 sparkles the bar's book button") and sound event `(9, 0x11)`, which plays nothing (`0x67A7A0`'s group 9 handles sub-events 1 to 16 and 21 alone).
  Either way the book takes `+0x14` bit `0x8000000` and is used up (`0x5D8000`).
  **Seen**: docs/re/evidence/inventory.md, "Two scrolls 4097 read in the grid with cell sparkles".
  **Seen**: docs/re/evidence/inventory.md, "First scroll 4097 sparkles the bar's book button".
- The choice of a slot's potion (`0x5DA8C0`) walks the grid row by row, taking the first potion of the kind for the slot; the belt's display passes no health (`m` 100), so a slot shows the first potion of its kind.
  For kind 1, a drink weighs missing-health share `m` (100 less whole per cent left, clamped to 0–100) against each healing potion's share and takes the smallest share above `m` (first on ties, else first of kind).
  Type 5171 uses the small potions' share, 5145 the large ones' and 5140 and 3999 the medium ones' (medium and large crossed against what they heal); 5056 to 5058 are taken only as first of kind.
- The potion's handler (`0x5CAA60`) plays one of its three drinking sounds at every use, whatever follows; the drinker's remaining-health share is its health over its most.
  A healing potion (`0x5CA9E0`: 5056 and 5171 small, 5057 and 5145 medium, 5058, 5140 and 3999 large) gives `HealingPotion` (120, 200, 300) over the difficulty's `PotionDiv` (1 on bronze to 5 on niobium), capped at 100, only while health is below most; at full health nothing is used up.
  When drunk, it sends creature event 5 with that share to the drinker and is used up, also sending the same event to any object whose `+0x1EC` is the drinker's id (its horse, whose slot 18 names its rider; docs/re/horses.md, "Health, harm and death").
  The other potions are used up at once: green potions send creature event 8 with 100, 50 or 25 (5139, 5144, 5170), and yellow potions send event 10 with 100, 50 or 25 (5141, 5146, 5172).
  Purple potions send event 6 and blue potions send event 7 (5137, 5142, 5168; 5138, 5143, 5169) with their duration in whole seconds from the difficulty column of `BlackPotion…Dur` and `BluePotion…Dur` (`Large` 5137/5138, `Medium` 5142/5143, `Small` 5168/5169; both kinds share 90 s on bronze and 40, 60 and 75 s on niobium).
  Types 6081 and 6094 give the drinker effect 31 of value 0 for 10 s with art 400 to 1000 (`0x582D50(31, 0, 0.0, 10.0, rand() % 601 + 400)` at `0x5CB8A4`), whose butterflies last 60 to 150 s (docs/re/effects.md, "The butterflies over a head").
- These are creature event 6 (`+4`), with kind at `+0x14` and value `v` at `+0x18`, handled in `0x52E590` case 6: 1 sets health to `v` (`0x549480`); 2 sets it to most (`0x549460`); 3 adds `v` (`0x5494A0`) and gives effect 30 of value 100; 4 sets health to `v` per cent of most; 5 and 9 add `v` per cent of most (healing potions).
  Kind 6 adds effect 33 via `0x582D50` with whole value 4, `PotionOfUndeadDeathPercent` (0.8) and `v` as both seconds and art, and kind 7 adds effect 33 with whole value 5, `PotionOfMentorPercent` (0.5) and `v` (setting `+0xB0` bits `0x80000` and `0x1000000`, docs/re/arts.md; **seen**: docs/re/evidence/inventory.md, "Adder trace of a large purple potion").
  Kind 8 gives effect 30 of whole value 0, value 0, 1 s and art `v` (like kind 3 with art 100), curing effect 30 by `v` per cent (docs/re/arts.md, effect 30).
  Kind 10 calls `0x562470` with time `−40·v` and kind 3, refilling combo regeneration via the balance's cocktails, which fill all combos (docs/re/arts.md, "A combo's run").
  The arguments' order of `0x582D50` here is the effect, the whole value, a float, the value as a float and as a whole, 1 and 0 (**hypothesis** of their meanings past the docs' `effect`).
  An item used up sends the taskbar its message `0x10` with the potion's belt kind (the slot's sparkle), leaves the grid (`0x5DA630`, through `ItemDataMgr` setup/lookup `0x5DEBC0`), and `0x5D8000` adds a sparkle at its cell to the list at `+0x1170` and plays `UI_INV_USEITEM01` (7006).
  `0x5D8000` adds the sparkle only while the items' page shows (`+0x1162` bit 3): a 20-byte entry holding the item's centre in grid pixels (top-left cell times 32 plus cell size times 16), its half width and half height (cell size times 16) and time 0.
  `cInventoryEntry_render` draws each as the buttons' sparkle (docs/re/interface.md, "The buttons") about the grid's corner (`+0x1164`, `+0x1166`) plus its centre, sparks within its half sizes, and marks it ended once its time passes 1.
- **Seen**: docs/re/evidence/inventory.md, "Drinking the Seraphim's starting healing potions from the belt".
- What the effects do:
  - the purple potion's effect 33 of whole value 4 sets `+0xB0` bit `0x80000`, giving undead killed by its bearer chance 0 to rise (`0x532C48`, docs/re/fight.md, "The undead that rise again"); recomputation case 33 handles whole values 0 to 3 alone (`0x57C3E9`).
    Its value 0.8 is read by the attack record alone, which against an undead adds it to its bearer's damage multipliers and resistances' factors and divides an undead's by it against the bearer (`0x569A29`–`0x569D72`, docs/re/items.md, "The slots against a class of opponents (`0x568D70`)");
  - the blue potion's effect 33 of the whole value 5 sets `+0xB0` bit `0x1000000`, under which the kill's experience (`0x57D860` at `0x57DC62`) adds, for each effect 33 of the whole value 5 in its bearer's list, the kill's base experience times the effect's value to the bonuses that it then adds to the base (docs/re/fight.md); one alone holds, so half the base more;
  - a second effect 33 of a whole value held only gives the first the longer of the two times (`0x584328`), so that a second potion of a kind lengthens the first's time rather than doubling it;
  - the adder's effect 33 (`0x5841D1`) sets `+0xB0` bits `0x8000`, `0x10000`, `0x20000`, `0x40000`, `0x80000` and `0x1000000` for whole values 0 to 5; recomputation adds the value of whole values 0 to 3 to the four damage-kind factors (`+0x96` to `+0xA2`, `0x57C3FD`).
    Whole value 0 (statue power-ups) first heals its bearer whole (`0x549480` of `0x549460`), takes 1,000 s off both arts' regeneration (`0x562470`), adds an effect 30 for a second, and then takes value 0.5.
    **Seen**: docs/re/evidence/inventory.md, "Statue power-up damage factors on the Seraphim".
    That effect 30 is the adder's of the whole value 0, the value 0.0, 1.0 s and the art 0 (`0x584210`–`0x584225`, between the two calls of `0x562470`), sent to the network's peers (its network's flag 1).
    So it is a cure of 0 per cent: each poison held keeps its value and its seconds, the art being below 90, and no effect 30 is added (the green potion's cure below; `0x582D50`'s case 30).
    What it leaves is that of every effect 30 given: its bearer's `+0x1F4` bit `0x4000000` set and its stats made anew (`0x5796A0`; docs/re/arts.md, "The effects", row 30).
  - the green potion's cure (`0x583F1B`): each effect 30 of the list loses `v·value/100` of its value (`v` its art, the float 0.01), and from `v` of 90 its value becomes 0 and its seconds 0.001; then the stats are made anew and nothing is added; effect 30 is what a strike gives (`0x56E082`), the poison (docs/re/fight.md, "The poison").
- **Seen**: docs/re/evidence/inventory.md, "Purple and blue potion effects on skeletons and goblins".

## 8. The gold

- The inventory window draws no gold: the gold, the stats' `+0x46` (the creature's `+0x3EE`), is the statistics window's (its last line, docs/re/character.md).
- In that window's input (`0x6A6110`), a press within the window past its controls and skills' rows at x 723 to 1567 and y 368 to 753 of the original's screen (the same test takes the skills' button at 680 to 780 by 50 to 70), so on its last row from x 723 (the gold line), drops gold unless players' trade shows (`0x75AA30`).
  Of the hero's gold `g`, it drops none below 10, all of it below 1,000, else `⌊g/10⌋`, taken by `0x57FD80`.
- The gold is laid by `0x4AEBD0` with the type `0x7E60`: a pile by the amount, 5132 below 50, 5133 below 350, 5134 below 1,000, else 5135, its amount set (`0x5C7D10`) and thrown from the hero (`0x44DED0`) to a point `20 + rand() % 31` off along each axis of the ground, each to a side at random.

## 9. The item's tooltip (the item's virtual `+0x44`, `0x5C5360`)

The tooltip window itself is in docs/re/interface.md, "The tooltip".

- The grid's hover asks for it with the flags `0x5F` and shows it in the manager's tooltip, the style `0xB`, at the item's right edge and 16 and its top and 16 (`0x6C1480`, `0x75B390`); the tooltip's window adds the item's sockets at its bottom left (`0x5C0A70`).
  The smith's window asks the flags `0x5F` of its items and `0x11` of what waits for the sockets, and its view of an item (`cBsItem3D`, `0x5C95C0`) writes its name plain and clears the flag 4 (docs/re/blacksmith.md).
- The virtual `+0x44` takes the text to append to, a record or none, and flags: 1 name colour and class line, 2 name line, 4 price and damage/protection lines, 8 hint of use, `0x10` set and quest lines, details and sockets.
  Flag `0x20` omits set, quest, speed and level lines and sockets; `0x40` enables the quest line; `0x80` omits the price line; `0x100` colours the level red.
- The text's codes (`0x64E9C0`): `\c` and eight hexadecimal digits a colour to the line's end, `\w` one to the next space, `\d` one that becomes the default, `\r` back to the draw's colour, and `\g` with a colour and an image's index an image of the interface's table tinted by the colour with its alpha, the line advancing by its width.
- With `0x10` and without `0x20` the record shown is the item's with its sockets' merged in (`0x5C4220`): the highest requirements, and the bonuses of the same condition and effect summed, of six slots.
  It works on copies of the item's record and its socketed items' records: each requirement `+0x14…+0x19` (level asked, four attributes, item level) takes the highest of the sockets', whose requirements `+0x14…+0x1B` and values `+0x1C…+0x38` are then cleared.
  Each socket's first six bonus slots add into any matching slot (same condition and effect words) among the host's first six and are cleared; then each socket's first six slots, from the first socket on, absorb and clear later matching slots on themselves and later sockets.
  The item's damage, protection and other values are its own record's, to which the sockets' items' were added as they went in (docs/re/blacksmith.md).

The name's lines are the item's class's own, written before `0x5C5360` runs:

- a potion's (`0x5CBA30`) its name plain, white, and it adds the flag 4, so that a potion always shows its price;
- a weapon's, an armour's and a shield's (`0x5CED90`, `0x5BA5F0`, `0x5CC3C0`) start with a difficulty icon (image 414, or 415 to 418 for record bits 24 to 27 of 2 to 5, `0x5C8C20`), a space, and the name in its colour.
  When socketed, a space and `"(%d/%d)"` follow (`0x5BE990` filled over `0x5BE9C0` total, in the name's colour; **seen**: docs/re/evidence/inventory.md, "Socket count after a dagger's name in its tooltip").
  For a single-class record, the class name follows on its own line in its colour; a weapon then adds its lore name (text `9399 +` skill of its family and kind, `0x578ED0`, white) and `EWX_TWOHANDED` for kinds 2, 3, 4, 7 and 12 and fist weapons 4067 to 4072 (`0x5CECD0`, §5);
- a ring's (`0x5CBC20`) the same with no space after the icon, and (**hypothesis** of `0x5CC780`) an amulet's and a rune's the name in its colour, the sockets after it, and the class's line, with no icon;
- the name's colour (`0x5C13C0`): `0xFF15FF25` for a set item; else (except runes) by quality (record bits 16 to 19: 0–4 `0xFFEFEFEF`, 5–11 `0xFFA0A0FF`, 12–14 `0xFFF0E040`, 15 `0xFFC19A33`) when setting `UNIQUE_COLOR` holds (**hypothesis**: it holds without the setting).
  Otherwise by class: `0xFFEFEFEF` when all classes, else the last class bit's colour (`0x43C250`; bits 0–5, 22 and 23 map to classes 1–6, 8 and 9, the index also naming its text): `0xFF87CEFA`, `0xFFE38217`, `0xFF6C4CE5`, `0xFFA020F0`, `0xFF228B22`, `0xFFB75555`, `0xFF00FFFF` and `0xFFFF6C00`.

The weapon's name's line ends, after its sockets, with the text of the item's `+0xFC` and a line's break where that is not 0 (`0x5CED90`, its format `%s%s %s %s %s%s%s`), and two other classes read it alike (`0x5CC56B`, `0x5CCFA1`).
No item ever carries it: `cItemBase`'s constructor writes it 0 (`0x5BE16B`, with `+0x100` and `+0x104`), and nothing in the items' code (`0x5B0000` to `0x5E0000`) writes it or takes its address.
Every other store to `+0xFC` in `Sacred.exe` is a creature's AI state (docs/re/ai.md), a window's field or the scripts' compiler's own records, and the getter of `+0xFC` (`0x5B7B30`) serves creature AI and network creature messages, so the text shows in no tooltip.

Then `0x5C5360`'s lines in order, each in the default colour (white) unless named:

1. with `0x10` and without `0x20` the set's name, `SetName<n>` of the type's `Weapon.pak +0x23`, in `0xFFFFD070` (**seen**: docs/re/evidence/inventory.md, "Set name and green colour on arm protectors 4050");
2. with `0x10` and `0x40` and without `0x20`, for an item of `+0x14` bit `0x800`, `UI_TT_QUESTITEM` in `0xFFFFFF80`, which no grid's item shows, a quest's item never reaching the grid (docs/re/netscript.md, "The log's quest items (10260)");
3. `UI_ITEM_CANTUSE` in `0xFFFF0000` for an item of no class or of the bit `0x40`, or of several classes that refuse the hero; one of a class alone only of the bit `0x40` or of a class's variant (`0x43CA20`, §4), so that one class's item is named rather than refused (**seen**: docs/re/evidence/inventory.md, "Item tooltips by kind at the Seraphim's start");
4. with `0x04` the price (below), then, unless of category 26, the damage and protection lines: icons 205 to 208 for kinds whose share of the greatest (`⌊255·v/m⌋`) passes 5, tinted white at that alpha, then in `0xFF30FF30` text 1176 with `Σ ⌊least·F⌋-Σ ⌊most·F⌋` (`F` = hero stats' `+0x96` + `+0xA6`, `0x5C5A4E`).
   Protection prints text 1177 with `Σ ⌊resistance·R⌋`, `R` the stats' `+0xD6` (`0x5C5DA7`; each sum truncated as each kind is added from the record's words; **seen**: docs/re/evidence/inventory.md, "Seraphim set helmet protection sums at levels 1 and 14");
5. without `0x20`, the slowing (`0x5C8B00`): for a weapon (category 5 alone via `0x427A40`, omitting category 27), its holder's attack factor `y = ((S + v + 9)/(R + 9))²` cast to `f32` when the item's level `R` passes the hero's `v` plus its lore's level `S`, else 1 (`0x579140`).
   For an armour or a Dwarf's cannon (`0x427AA0`: categories 6, 17–19, 21–25 and 33) or a shield (`0x427CD0`, category 13), its armour-lore pace factor `x = 1 − (1 − y)·t/100` stored as `f32` with skill 11 and template scale `t` of 1 to 999 (`0x579470`).
   Each prints `name: - %5.2f%` (100 less 100 times the factor, texts 1169 and 1168) when the factor is neither about 0 nor 1;
6. without `0x20` and where the record's own level `+0x19` is not 0, the text 1070 with it, red with `0x100`;
   **Seen**: docs/re/evidence/inventory.md, "Item levels in tooltips of arm protectors 4050 and dagger 1712".
7. with `0x10`: `A` (1074) and `D` (1075) when non-zero; each damage kind with a non-zero max—physical (1078) in `0xFFFFFFA0`, fire (1079) in `0xFFFFA0A0`, magic (1080) in `0xFFA0A0FF`, poison (1081) in `0xFFA0FFA0`—printed as `least-most` or max alone.
   Each damage kind is followed by its bonuses' lines (effects 801 and 805 for physical under any condition; 802 to 804 and 806 to 808 for the others only under condition 0 or bit `0x4000`).
   Then non-zero requirements (`INVENTAR_MIN_LEVEL` at `+0x14`, `_FORCE`, `_DEX`, `_CHARISMA`, `_END`), white when met and `0xFFFF0000` when not, and any skill requirement (text 1108 and the skill's name) at its level.
   Then the resistances' line (text 1195 in `0xFF007700`), each non-zero resistance after its icon 209 to 212 in its kind's colour and their sum in brackets, followed by each kind's resistance bonuses (condition bit `0x8000`) and every other bonus in slot order;
8. with `0x08` the hint of the use in `0xFFAFAFAF`: for category 9, `0x43F860(type, share)` (with `share` from virtual query `0x42`) formats `POTION_GENERIC_RED_USE` as `"%s: %d%%"` for healing types 3999, 5056 to 5058, 5140, 5145 and 5171, followed by text 1012;
   for non-healing potions `0x43F860` returns `POTION_<L|M|S>_<BLACK|BLUE|GREEN|YELLOW>_USE` for 5137/5142/5168, 5138/5143/5169, 5139/5144/5170 and 5141/5146/5172, and 0 for other category-9 types, still followed by text 1012;
   a rune takes 1010 except with bit `0x40`, a book takes 1011, and a bridle takes `UI_HORSE_BRIDDLE_USE`;
9. then each socketed item's own lines of the flags `0x30` (its refusal and the bonuses not merged in), after the hint: of the copies that `0x5C4220` merged, so that with its values and requirements cleared its lines are its refusal of the hero's class and its bonus slots that took no other.

**The price** (`0x43C350`): the item's own price `+0x120`, else `0x5D3AB0`'s (its worth times `PricePromille` 1.0, or record `+0x08` without a worth), divided by the place's factor (the product of three floats of the region's entry, `0x61DB50`), gives `B`.
With cut `k = 1 − (1 + t)^−e` (`t` = 1 over trading skill 21, or 10 without it; `e = −ln 0.9/ln 1.5`), a purchase is `⌊(1 + k)·B⌋`; a sale (`0x59FE80`, as of an item carried or worn) caps `S = ⌊(1 − k)·B⌋` under `M = 0.6·(10·C/(L + 9))·L²/15 + 15·L·(s + 20)` (`GoldX2Lev`, `GoldXLev`; `C` charisma, `L` level, `s` trading level) as `⌊S·M/(S + M)⌋`.
The line is the text 1055 with it, and with the trading the record's price in brackets.
The place's factor is 1.0 in single-player games: the areas' table (`0x61D450`, 256 entries of 24 bytes) initialises its three floats to 1.0 (`0x61D60E`), and its setter `0x61D540(area, kind, value, …)` writes kind 1 to byte `+2` (clamped to −127..127) and kinds 2, 3 and 4 to floats `+0xC`, `+0x10` and `+0x14`, forwarding them in network games (messages `0x187`, `0x188`).
Script records (`0x475CDA`, `0x4AC8FC`) set only kind 1 (to 100, pacifying the area), and the setter's only other caller (`0x7DF219`) applies received network message `0x187`.
**Seen**: docs/re/evidence/inventory.md, "Sale prices in tooltips at the Seraphim's start".

The bonuses' lines (`0x5C4450`): first the class name in its colour when condition bits 8 to 11 name one (15 is text 1183, white), then in the effect's colour (the damage kind's for 801 to 808, `0xFFD8AB30` for 840 to 868 except 854, else `0xFF449BEA`) the opponent prefix (`"%s %s "` of text 1161 and the opponent name for condition low byte `c`).
For `c` below 16, the text comes from `0x8EB79C + 0x28·c` (`0x43D0E0`), the `+0x24` field of entry `c` in the 17-entry creatures' classes table `{u32 index, char name[32], u32 text_id}` starting at `0x8EB778`.
Classes 1 to 12 (`CL_HERO` to `CL_ELF`) map to texts 1184, 1187, 1178, 1196, 1180, 1179, 1185, 1186, 1182, 1181, 1188 and 1189, with none for 0, 13 (`CL_ALLENEMY`) or text 0 (`CL_HUMAN`, `CL_DRYADE`).
Above 15, `0x80` maps to `RES_GEG_FERNK` and `0x81` to `RES_GEG_REITER` (**seen**: docs/re/evidence/inventory.md, "Opponent-class bonuses on set piece 4040 and dagger 1712").
Then by effect `e`, with signed value `v` and attribute name by byte 2 (1090, 1092, 1091, 1093, 1094, 1095 for 1 to 6):

- below 200 and from 1000 the combat art's name (the spells', then the weapon arts'), `name: +v`;
- 600 to 798 the text `e + 8800`, `name: +v`; 200 to 599 and 799 nothing;
- 801 to 804 without the bit 15 the text 1154 and the kind's, `+v` and the attribute's per cent and name where it has one; with it `INVENTAR_RES_<kind>: +v%` and the attribute's name;
- 805 to 808 with the bit 15 `INVENTAR_RES_<kind>: +v%`, without it the kind's text and 1087 (bit 14), 1088 (bit 13) or 1076, `+v%`;
- 809 and 810 `+v%` and the attribute's name, the text 1110 and 1074 or 1075;
- `name: +v` of the texts 1100, 1098, 1090, 1092, 1091, 1093, 1094 and 1095 for 811, 812 and 815 to 820, 1124, 1138, 1137, 1136, 1130, 1132 and 1133 for 840, 844, 845, 849, 853, 859 and 865, and the keys `UI_RARE_MAGIEABWEHR`, `_STONEWALL`, `_SCHOCK`, `_EXORZIST` and `_ALCHEMIE` for 858, 861, 862, 863 and 868;
- `name: +v%` of 1148, 1149, 1125, 1127, 1128, 1238, 1139, 1140, 1141, 1142, 1129, 1150, 1143, 1151, 1134 and 1135 for 813, 814, 841 to 843, 846 to 848, 850 to 852, 855 to 857, 866 and 867, and `UI_RARE_SCHADEN` for 860;
- 864 the text 1144 alone; 800, 821 to 839, 854 and 869 to 999 produce no text.

**Seen**: docs/re/evidence/inventory.md, "Item tooltips by kind at the Seraphim's start".

## Open questions

- The sender of the taskbar's message 9, the weapon sets' lock; `0x4263A0` of the slot's test.
- Whether the reference `0x11`'s fit refuses any item.
- Whether the grid's swap plays a sound; what the sort does with the mark `0x40`.
- The tooltip's classes of `0x5CC1F0`, `0x5CC780` and `0x5CCC40`, and `UNIQUE_COLOR`'s default.
