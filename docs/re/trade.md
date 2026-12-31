# The trade: the merchant's window, its stock, buying and selling

Status: **confirmed** by code in GOG `Sacred.exe` 2.28 unless marked otherwise.
Implemented in `opensacred-data` (`tables`), `opensacred-formats` (`bin_tables`), `opensacred-game` (`merchant`, `npcs`, `purchase`, `trade_frame`) and `opensacred-rules` (`drops`, `drops/sockets`, `drops/tables`, `trade/stock`) (generated from the code's citations of this note).

The prices are docs/re/inventory.md, §9 "The item's tooltip" (the price, `0x43C350`).
The talk that opens the traders' windows is docs/re/arts.md, "The combat master" (`0x52AB70`): a creature of `+0x200` bit `0x2000` without a dialogue opens the inventory and `UI_WND_MERCHANT` and sends the window the UI event `0x2E` of the sub-kind 8 with its level (`+0x3FE`) and its id.

## The merchant's window (`cUI_Merchant`)

- Its constructor `0x6DB9B0`: at (0, 0), 640 × 336, the window `UI_WND_MERCHANT`; its layout `0x6DC010`, its draw `0x6DBAC0`, its input `0x6DBF50`, its show `0x6DBB70`.
- A panel `UI_STATIC_BG` at (512, 16), 128 wide and 12 less than the window high, tinted `0x9F000000`, with pieces of a frame along its edges and the window's top.
  The layout (`0x6DC010`) places the frame's pieces by each image's anchors `x0`, `y0`, `x1`, `y1` (**confirmed** by code, and **seen**, docs/re/evidence/trade.md, "Purchase window buttons and sound trace at 50,40").
  Down the panel's left stand ten of image 34 at `510 + x1` from 22 down, and down its right nine more at `640 − x1` from 20 down followed by corner 57 at (607, 308), each lower by the right piece's height.
  Along the panel's top from 511 stand images 54, 21, 21 and 55 at `18 − y0`.
  Along the window's foot from 0 stand ten images of 15 to 19 at `340 − y0`, each `15 + ⌊5·r⌋` rolled as the window is made, once a run.
  Over the tabs from 0 stand sixteen of image 21 at `48 − y0`, 47.
  The combat master's window lays the same pieces (`0x6D1460`).
- The merchant's portrait (`+0x158`) stands at the panel's top, by its type's portrait (`0x4345C0`, indexing the 84-byte (`0x54`) interface images' table at `0x9ECEB0`, whose `+0x28` runtime texture handle starts at `0x9ECED8`; docs/re/interface.md, "The images' table at run time"; docs/02 §6.7), else the default.
  Below it stands the text 1197 in font 1 in `0xFF0050FF` (**seen** at (540, 212), docs/re/evidence/trade.md, "Merchant and purchase windows at 50,40 for a level 1 Seraphim").
- The tab sheet `UI_TABSHEET_MERCHANT` at (0, 52), 640 × 256, holds three pages (`cUI_Merchandise`, below): `UI_TABPAGE_WEAPONS`, `UI_TABPAGE_ARMORS` and `UI_TABPAGE_VARIOUS`, with tab texts 1057, 1058 and 1059 (**seen** in a row at the window's top, docs/re/evidence/trade.md, "Merchant and purchase windows at 50,40 for a level 1 Seraphim").
- Its input: a press within it goes to the tab sheet; the event `0x2E` 8 of another merchant than its own (`+0x1D8`) keeps the merchant's id and level (`+0x1D8`, `+0x1D4`), takes its portrait and sends the tab sheet the event 8 again with the fifth word 1 (`0x6DBD20`); any other event goes to the tab sheet as it is.
- Its show passes the merchant and the hero to the inventory entries (`0x5DEBC0`, `0x5DEE10`; **hypothesis**: who trades, for the prices); its hide sends the UI event 7 and clears them.
- The inventory's hide hides it (docs/re/inventory.md, §2).

## The pages (`cUI_Merchandise`)

- Each page (`0x6D9580`) is 640 × 288 at the sheet's (0, 0), an inventory entry of its own (`0x5DEC90` of the entries 20, 21 and 22), its grid 16 × 9 cells of 32 pixels from the page's top left (`0x6DB850`: the entry's `+0x115C` 16 and `+0x115E` 9); the statics of 20 × 8 cells that it also makes are the cells' backgrounds.
- Each page holds a list of up to 16 categories, each with a weight from the table of `0x43B060` (`0x890B60`, the same as the drops' random category's, docs/re/items.md):
  - the weapons: 5;
  - the armour: 6, 13, 17, 19, 21, 25, 23, 18, 22, 24, 29 and 33;
  - the rest: 8, 16, 28, 20, 9, 9, 9, 8 and 30 (the potions three times and the rings twice, each with its weight).
- Its draw (`0x6DAA70`) draws the grid via `cInventoryEntry_render` (`0x5DC430`, docs/re/inventory.md §3: blue on usable items, red on unusable ones, and `0xFFFF00` on usable items whose buy price from `0x5BECF0` exceeds the hero's gold) and the hovered item's tooltip via `0x5C5360` with flags `0x5F` and the buy price (`0x43C350`, matching `0x5DEE60(item, 1)`) at the cell's right.
  **Seen**: docs/re/evidence/trade.md, "Item tints by gold on the merchant pages".
- A page's show (`cUI_Merchandise::onShow`, `0x6DAC40`) is called by `cUI_TabControl::setActivePage` (`0x729260`) on every tab click—old page with 0 then clicked page with 1, including re-clicking the active tab—and not by `cUI_Merchant::onShow` (`0x6DBB70`) when opening or closing the window.
  `0x6DAC40` posts sound event (14, 2, `0x1F`) at `0x6DAC77` on both hide and show, and `0x68490A` ignores the flag, so each tab click plays 7109 twice while opening plays only the inventory's four sounds and closing plays none (**seen**, docs/re/evidence/trade.md, "Merchant open, tab clicks, sound 7109 and page auto-sort at 50,40").
  On show (`flag != 0`), `0x6DAC40` runs `cInventoryEntry::autoSortItems(0)` (`0x5DB6B0(0)`, docs/re/inventory.md, §2) and switches each item to the local hero's class's variant of its type (`0x5C7370`, docs/re/items.md, "A pass: making the item"; **seen**, docs/re/evidence/trade.md, "Merchant open, tab clicks, sound 7109 and page auto-sort at 50,40").
  `0x43CA20` gives no variant for a hero's type (docs/re/inventory.md, "Who may use an item"), so the switch changes nothing for the local hero.

## The stock

One stock serves every merchant: the pages' items are the last merchant's, and a merchant spoken to again finds them as they were left, or thinned and refilled.
A page receives the event `0x2E` 8 (`0x6DAD90`) with the merchant's level `ℓ` (kept at `+0x3E4`) and its id:

- another merchant than the page's last (`+0x3E8`): the page is emptied (`0x6D9B90(1)`), any script-given items for the merchant are added (`0x6DA1A0`), it is filled (`0x6DA320(0)`), and its potions are topped up.
  `0x6DA1A0` reads the types paired with the merchant's id in the interpreter's list `+0x7650` (kept by `EquipNPC` for a merchant creature as it runs, `0x4A67A0`), placing each where the page has room and making it through `0x6D9DE0` as the fill does.
- the same merchant: in one case of two (`rand() & 1`), up to `⌊5·r⌋` cells are emptied at random (`0x6D9B90(0)`: each a column `⌊r·16⌋` and a row `⌊r·9⌋`, the item over it destroyed), and where `k` items left, the page is filled with `R(1, 2k)` tries; then its potions are topped up.

Here `r` is `rand()` times the float `0x890718`, a little below 1/32767, and `R(a, b)` the game's roll between two bounds.

No merchant gets items of its own from the scripts (**confirmed** on the trees and by code):

- Of the 20 trees' `EquipNPC`s one alone names a creature that a record makes a merchant: quest 2502's `change2502`, the button of the dialogue `ziel2502`, names `res:17298`, which `Region25Init` makes a merchant (`CreateNPC`'s tag `0x24`).
- The quest's entry alone gives that dialogue: `QIS_OnEnter2502` takes the region's merchant away (`DelNPC`) and makes `res:17298` anew, of the same type and with the dialogue, without the tag.
- So that `EquipNPC` meets no merchant: it makes the staff 1877 for the type 270 that the `Morph` before it made of the creature (docs/re/motions.md, "Where the model lacks the slot"), and the list `+0x7650` stays empty.
- Run on the region's merchant itself, which no play does, it would put the pair of the merchant's id and 1877 into the list, the `Morph` keeping the tag (`0x464170`), and no page would show it: `change2502` makes the 270 hostile and takes its dialogue away, and the hero attacks a hostile creature of no talk rather than speak to it (`0x53A170`; docs/re/netscript.md, "The talk's start").
  **Seen** so run: the item maker never ran (docs/re/evidence/motions.md, "Quest 2502's merchant morphed: no weapon made").

### A fill (`0x6DA320`)

1. The tries: `⌊10 + r·(⌊10 + 10·r'⌋ + 10·t)⌋`, `t = min(⌊ℓ/20⌋, 5)`, 10 to 28 below the merchant's level 20 and up to 78 from its level 100; both rolls made where a count is given too.
2. The hero's level `L`, the top level `⌊L/3⌋ + 6 + L`, and the quality keys by its trading skill `s` (21, effective value from `0x582450(21, 0)`, base plus worn item and set bonuses): `x = 10.5·s/(L + 1)`, the least key `⌊(x + 2)/4⌋` and the most `⌊min(x, 10) + 2⌋`, the least one below the most where it would reach it.
   Untrained this gives 0 to 2, and at the first level of trading at the hero's level 1 from 1 to 7.
3. A category by the page's weights (summed by `0x6D9710`, then `⌊r·W⌋` against the weights in the list's order, none where it reaches `W`): for the weapons, one weapon of the hero's best weapon skill (below).
4. Each try, while fewer than five items were not made:
   - a category by the weights; the runes (28) make nothing;
   - a key `R(least, most)`, the hero's class in one case of two (`rand() & 1` of 0), else any, and the level `⌊L + r·(⌊L/3⌋ + 6)⌋`;
   - the type of the drops' choice (`0x5C7FA0(category, level, 2L + 100, 15, class, 0, 1, key)`, docs/re/items.md, "Drops"): its third argument is not read, the sixth 0 tests the records' levels (with skill requirements via `0x54ABE0` and `0x582450`), and the key is the quality that the templates' word 40 must not pass;
   - gold (`0x43AF50`) and a type the page holds already (`0x5DA780`) are passed over;
   - the item is added (below); one that was not made counts: no type, no room, or one of the kinds placed as they are.

The best weapon skill's weapon uses the balance's lists of weapon skills' types (the sixth table of the tail of `Balance.bin`, `0xAD57EC`, docs/02-data-formats.md: skills 3, 4, 5, 7, 13 and 24 with 6 to 8 types each).
In those skills' order, it picks the skill of the hero's highest effective level among them (`0x582450(skill, 0)`, base plus worn item and set bonuses), a tied skill replacing the current one in one case of two (so with every skill at 0, the last that wins its roll, or none where none wins).
From that skill's list it picks a type at random with key `R(least, most)`; for the Dwarf (type 8) and skill 7 the type must be a gun (`Weapon.pak +0x1E` 13 or 14, `0x428000`), skipping non-guns in turn.

### An item added (`0x6D9DE0`)

- None for no type; its size in cells (`0x428D60`) looked for at its first fit column by column (`0x5DABA0`'s mode 0), none where it fits nowhere.
- The object is made (`0x5FB530`) and placed; gold, a potion (`0x428110`) and the categories 28, 26, 30 and 31 stay as they are, and the add answers that it made nothing.
- Another item is made by the item maker (`0x5D5080`, docs/re/items.md) with the raw key of the maker (not `16 − k` as a drop's) at level `R(⌊0.98·L⌋, ⌊1.1·L⌋)` in one case of two, else `L` (by floats a little above 0.98 and 1.1, rolled again unless the first roll is below 1, taking 1 then).
  Before the level, the maker's fourth argument is rolled (0 in three cases of four, else 1, 3 or 2), which it does not read.
- While it is made, the balance's `SlotFeasibility` is raised by `SlotProbBonusMerchant` (`0xAD56F0`, 0), the first socket's chance of the quality pass `0x5D2E40` (**confirmed** by code; docs/re/items.md, "The sockets").
- Adding an item to a page sends `cItemBase` query `0x13` (`0x5C70C0`), setting bits `0x200000` and `0x40000000` on its magic record `+0x04`; `0x6D9DE0` is the sole caller of query `0x13`.

### The potions

A page whose list holds the potions and that holds fewer than 8 of them (`0x5DA810`) takes `⌊4 + 12·r⌋` more, each the drops' potion (`0x43B1A0(difficulty, 1, −1)`): a healing one in 601 cases of 1,000, else of the rows 2 to 4 (`R(2, 4)` for its second argument 1, where a drop's is `R(0, 4)`), its size by the difficulty.

**Seen**: docs/re/evidence/trade.md, "Merchant stock counts at 50,40 for a level 1 Seraphim".

## Buying and selling

The page's input (`0x6DAD90`):

- A press on an item with nothing on the cursor (cursor kind 0, `0x655550() == NULL`): where it does not fit into the hero's backpack (`0x5DADB0`), the purchase window of the kind 4; where the hero cannot pay its price as bought or it has no room (`0x6D9840(…, 0)`), the kind 2.
  Otherwise, the left button opens kind 1 with the price and keeps the item (`+0x3DC`), while the right button buys it at once.
- With an item on the cursor (kind 1): a left press keeps the item (`+0x3E0`), empties the cursor, and asks the purchase window of the kind 3 with the price as sold (`0x5DEE60(item, 0)`).
  With cursor kinds 2 to 5 (spell, art, combo or smith upgrade), a press on the page does nothing silently (`0x6DAD90`), while `cUI_Merchant::receiveEvent` (`0x6DBF50`) still consumes the click inside its rectangle.
- The answer (the event `0x2E` of the window's kind with 1 or 0): to the kind 1, Yes buys the kept item; to the kind 3, No puts the item back onto the cursor, Yes adds its price to the hero's gold (`0x57FD80`) and sends the merchant the event `0x2E` 7 with it.
- The event 7: the item goes onto the page of its category (the rings' page also takes the runes and the categories 7 and 15), at its first fit, and is destroyed where it fits nowhere (the log `cUI_Merchandise::receive_event …`); so a sold item can be bought back, at its price as bought.
- Shift with the left button on a backpack item runs before `0x6C0150` inspects the cursor, so it sells the item at once regardless of cursor kind (0 to 5) and never plays `UI_INV_PUTFAILED01` (7004) (docs/re/inventory.md, §3).

The purchase (`0x6D9840`): with the hero's gold at least the price as bought and a fit in its backpack, the item leaves the page, the price leaves the gold, the item's magic record clears its bit `0x200000`, and it is placed into the backpack at the fit.
The sole reader of magic-record `+0x04` bit `0x200000` is the multiplayer `ITEM_DROP_FLY` handler (`0x7E5950`), which refuses drops of unbought merchant stock; bit `0x40000000` is never cleared and has no reader on item records.

### The purchase window (`cUI_Purchase`)

- `UI_WND_PURCHASE` (`0x6DCDD0`, vtable `0x896A08`) is shown by the UI event `0x11` with its owner's kind (1 the merchant, 2 the blacksmith, 3 the master), its own kind and a price; its `onShow` (`0x6DD450`, vtable `+0x24`) sets or clears manager flag `0x100` (`0x75B4D0`).
  While it shows, `cUI_Manager_receiveEvent` (`0x758A22`) routes input to `cUI_Purchase` and the hidden `cUI_EscMenu` alone and swallows every event.
  Escape (vtable `+0x34` = `0x724B60`) does nothing, P does not pause, and Enter (vtable `+0x38` = `0x6DD960` -> `0x6DD4A0`) confirms button 1, answering Yes on kinds 1 and 3 and dismissing OK on kinds 2 and 4 (**seen**, docs/re/evidence/trade.md, "Purchase window Escape, P and Enter keys at 50,40").
- The merchant's page alone shows it: its name (`0x9E0EE8`) is read by its constructor and four times by the page's input (`0x6DAD90`, the kinds 1 to 4 above), and by no other code, so that the blacksmith and the master never ask through it and its kinds 5 and 6 are never asked (**confirmed** by code).
- Its draw (`0x6DCED0`) shows for kinds 1, 3, 5 and 6 two lines (text 1000, 1001, 1003 or 1005, then text 1055, the price and text 1004 as `%s\n%s: %d %s`) with buttons 1034 and 1035 (Yes, No) at left and right, and for kinds 2 and 4 text 1002 or 1190 alone with button 1028 in the middle.
  It sits at screen `(320 − w/2, 114)`, wide as text `w` plus 32 and 92 high, with a frame of `UI_STATIC_BORDER` pieces (**seen**: 147 × 92 at (263, 114) for a price of 810, docs/re/evidence/trade.md, "Merchant and purchase windows at 50,40 for a level 1 Seraphim").
- Its input (`cUI_Purchase::receiveEvent`, `0x6DD970`, vtable `+0x10`) passes a press on the first button to `0x6DD4A0` (answering 1) and on the second (or the single OK button) to `0x6DD700` (answering 0) to the owner's window; `0x7325C0(5)` clears the control's flags and plays nothing.
- The buttons are their words alone, white, and yellow (`0xFFFFFF00`) under the pointer, and pressing them plays no interface sound (docs/re/sound.md, "The interface"; **seen**, docs/re/evidence/trade.md, "Purchase window buttons and sound trace at 50,40").
