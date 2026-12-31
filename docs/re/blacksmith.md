# The blacksmith: his window, the sockets he fills and empties, and his price

The blacksmith window, socket filling and emptying, price calculation, and the Dwarf's smithing skill in Sacred Gold 2.28.
Status: **confirmed** by code unless marked otherwise.
Implemented in `opensacred-game` (`blacksmith`, `equipment`, `forge`, `sets`, `tooltip`) and `opensacred-rules` (`smith`) (generated from the code's citations of this note).

The items' sockets are docs/re/items.md: a record's `+0x0C…+0x13` hold eight sockets' kinds (0 none, 1 bronze, 2 silver, 3 gold), the item maker rolls them ("The sockets"), and the worth counts their kinds (`RareSlotBronze`, `RareSlotSilber`, `RareSlotGold`) and their items (`0x5D3AB0`).
The talk that opens the traders' windows is docs/re/trade.md and docs/re/arts.md, "The combat master" (`0x52AB70`).

## Who opens it

- A creature of `+0x200` bit `0x1000` (the tag `0x23`, docs/re/ai.md; the cursor's hammer, docs/re/cursor.md) that the hero talks to and that has no dialogue of its own shows the inventory (UI event `0x11` of `UI_WND_INVENTORY`) and `UI_WND_BLACKSMITH`.
  It then sends the window UI event `0x30` of sub-kind 8 with its level (`+0x3FE`) and its id (`0x52AB70`), checked before the merchants' `0x2000` and the masters' `0x4000` bits, which do the same with theirs.
- The script's `PlayAnim` of the name `schmiede` opens it too (docs/re/netscript.md).
- The Dwarf's skill 33 has a button of the equipment window that opens the same window with the hero as the smith (below, "The Dwarf's smithing"): the window tells the two apart by its smith's id, a hero's below 17, and its smith's class (`+0x10`), 8 the Dwarf.
- Its show (`0x6A41F0`) sends event `0x32` of `UI_TABSHEET_INVENTORY`, plays the smith's window's sound (`0x67A7A0(0xE, 2, 0x1E, …)` on singleton `0x6770E0()` at `0x6A42FC`, docs/re/sound.md: window 30, 7108) and passes the smith and the hero to the inventory entries (`0x5DEBC0`, `0x5DEE10`), as the merchant's does.
  A scan of calls to `0x67A7A0` on `0x6770E0()` across `0x6A2000` to `0x6A5400` finds sound events posted at only two places in the window's code: its show (`0x6A42FC`) and the work (`0x6A2789`), both `(14, 2, 0x1E)`, sound 7108.
  **Seen**: clicking the smith plays the inventory's 7112, 7000, 7000, 7112, then event `0x32`'s 7112 for the items page, then the smith's 7108, all in one frame (docs/re/evidence/blacksmith.md, "Blacksmith window sounds and grid refusal at 50,44").
- Its hide (`0x6A3080`) puts the items of its grid back into the hero's backpack (inventory entry 18), then those that wait for the sockets, an upgrade among them lost, each that finds no room dropped at the smith's feet (`0x5FCCB0`), and empties a cursor that holds an upgrade (cursor kind 5, below).
- The inventory's hide hides it (docs/re/inventory.md, §2).

## The window (`cUI_Blacksmith`)

- Its constructor `0x6A1FD0`: at (0, 0), 640 × 352, the window `UI_WND_BLACKSMITH`; an inventory entry of its own (`0x5DEC90`) of 3 × 5 cells at (16, 64), the grid of the item it works on; a 3D view of an item (`cBsItem3D`, `0x5C9510`) for the tooltips; its layout `0x6A4F30`, its draw `0x6A33A0`, its input `0x6A4380`, its show `0x6A41F0`.
  Its 3 × 5 grid draws image 169 of 96 × 160 (docs/re/inventory.md, "Drawing it (`cInventoryEntry_render`, `0x5DC430`)").
- Its layout (`0x6A4F30`): a panel `UI_STATIC_BG` at (0, 16), 640 wide and `352 − 28 = 324` high (`y = 16..340`, `0x6A57C0`), tinted `0x9F000000`, with pieces of a frame.
  The smith's portrait sits at (524, 42) by his type (`0x4345C0`, indexing the 84-byte (`0x54`) interface images table at `0x9ECEB0` at its `+0x28` handle at `0x9ECED8`; docs/re/interface.md, "The images' table at run time", docs/02 §6.7), else the default (image 839).
  Three upgrade buttons sit at (512, 192), (576, 192) and (544, 256), and the work's button sits at (432, 232).
  Four sockets' cells run from x 16, 88 apart, at y 232, with an arrow from x 88, 88 apart, at y 256 (**hypothesis** for the cells' order: sockets 0 to 3 from left to right).
  Its images, named in code by `+0x28` of each 84-byte entry of the interface's table: buttons 259, 260 and 261, the work's button 258, the sockets' cells 202 and the arrows 251.
  The frame lays ten pieces of 34 down the divider at x 502 and the piece's third anchor from y 22, twenty along the top 32 apart (the first 54, the last 55 and the rest 21, each at its second anchor above y 18), and ten down each side from y 20 (34 and the last 56 on the left, 34 and the last 57 on the right).
  Along the bottom it lays twenty pieces of 14 at y `340` minus its second anchor (`0x9ED388`, `+0x40` of entry 14 at `0x9ED374`, 0 in the stock table, so y 340; `0x6A51F7`–`0x6A520B`).
- Event `0x30` 8 keeps the smith's id (`+0x158`) and caches his tier (`+0x15C`, `0x6A2230`, its sole caller, capped at 5; below).
  Raising or lowering skill 33 while the Dwarf's window stays open leaves `+0x15C` and the upgrade buttons' tier unchanged until the window reopens (**seen**, docs/re/evidence/blacksmith.md, "Dwarf smithing live skill 33 updates, waiting upgrade check and filled-socket tooltips").
  A smith of class 8 takes another picture for the third button (`0xA0DDA8`, image 1606, instead of `0x9F2454`, 261), as the Dwarf gives his own upgrades.
- Its draw (`0x6A33A0`): the text `UI_BLACKSMITH_MAKE` draws in the rectangle (16, 32), 256 × 16, in font 1 (**seen**: its letters from y 37 to 53, docs/re/evidence/blacksmith.md, "The smith's window and socket work at 50,44").
  The three buttons show the pictures of the upgrades they give, and under the pointer show the upgrade's tooltip (the 3D view's, 48 right of and 16 below its button's corner).
  With an item in the grid, up to four of its sockets draw as an empty socket's frame (`0x9F208C`, image 249) or a filled one's (`0x9F20E0`, 250), with an arrow after each but the last.
  The item in a socket (a socketed item or a waiting item) draws as its type's model (`0x426250`) at the cell's centre, an upgrade at 1.9 times its size.
  Under the pointer, an empty socket shows its hint (text `0x26DD`, 48 right of and 80 below its corner), and a filled socket shows its item's tooltip.
  With an item in the grid, the work's button draws lit (`0x9F22B0`, image 256) where the item has a socket, something waits to go in and the hero can pay, else dark (`0x9F2358`, 258), with its hint (`0x26D8`, 32 right of and 80 below its corner) under the pointer.
  While something waits, the lines of what waits (the item's text of flags `0x11`) draw beside the grid from (124, 58) in a rectangle 160 high: up to seven lines in font 1, and eight or more in font 7 in two columns 180 apart (`0x6A33A0`, `0x6A3D21`–`0x6A3DEF`).
  The price (below) draws centred in the rectangle (429, 296), 64 × 24, in `0xFFFFFF80`, or in `0xFFFF0020` where the hero cannot pay it.
  Over the empty grid, the hint `0x26DC` draws 256 right of and 92 below the grid's corner.
  **Seen**: the window at (0, 0), 640 × 352, hides the sockets and work button while the grid is empty, shows two sockets and a dark work button for a two-socket dagger, lights the button at price 2,744 with upgrade 0 waiting, and fills the socket (docs/re/evidence/blacksmith.md, "The smith's window and socket work at 50,44").
- Tooltips and waiting lines (`0x6A33A0`):
  - A button under the pointer shows the tooltip of its upgrade of the smith's tier: the window's item view (`cBsItem3D`, the global at `0x17E9FCC`) takes the upgrade's type and computes its values anew (`0x5C0A40`).
    Its text of flags `0x5F` goes to `0x75B390` with style `0xB` at 48 right and 16 down from the button's corner, passing item id 0 (`0x6A39B2`) and therefore drawing no row of sockets.
  - The view's class (`0x5C95C0`, the upgrades' objects' class too) writes, with flag 2, the text of `0x44A250` plain on line 1 (with no quality square or colour prefix), then `0x5C5360`'s lines without flag 4 (no price, no damage's or protection's line).
    Because the shared view at `0x17E9FCC` keeps `+0x3C` at 0, `0x44A250` looks up `items.pak +0x20` (`0x428830`) and passes that key to `0x672C90`.
    That key is 0 for all 36 category-26 upgrades (8000 to 8047), leaving line 1 blank even though those numbers exist in `global.res`.
    **Seen**: upgrade 8000 and filled upgrade 8001 showed a blank line 1 before level, `A`, asked level and two bonuses (docs/re/evidence/blacksmith.md, "Blacksmith tooltips and waiting lines at 50,44" and "Dwarf smithing live skill 33 updates, waiting upgrade check and filled-socket tooltips").
    For every ring (91), amulet (156), rune (123) and quest socketable (6), `items.pak +0x20` is non-zero with bit 31 clear (its slot id, except 4872 to 4871 and 5100 to 5095), printing its plain white base-type name (**seen** on filled ring 4864, docs/re/evidence/blacksmith.md, "Dwarf smithing live skill 33 updates, waiting upgrade check and filled-socket tooltips").
  - A socket under the pointer with an item: a filled one shows the view's tooltip of its type with that socket's record (`0x5BEB30`), and a waiting one shows the waiting object's own tooltip of flags `0x5F` (an upgrade's of the view's class).
    Each stands 48 right and 16 down from the socket's corner, and `0x6A33A0` passes item id 0 to `0x75B390` for filled sockets (`0x6A3B9B`) and waiting sockets (`0x6A3C26`) alike (as for upgrade buttons at `0x6A39B2`), so none draws a row of sockets.
    An empty socket with nothing waiting shows its hint, as above.
  - The grid's item under the pointer shows its own tooltip of flags `0x5F` (`0x15F`, level red, where the Dwarf's check refuses it), with its id and its row of sockets, 48 right and 16 down from the corner of the grid's cell under the pointer (`0x5D9D60`, `0x5DD570`).
    **Seen**: hovering cell (1, 2) places the tooltip at (96, 144) (docs/re/evidence/blacksmith.md, "Blacksmith tooltips and waiting lines at 50,44").
  - The lines of what waits join each waiting object's text of flags `0x11` (no name's lines, no price, no damage's or protection's line, no hint) in sockets' order into one text.
    Measured in font 7, up to seven lines draw in font 1 from (124, 58) of the window in a rectangle 160 high, and eight or more draw in font 7 across that height with the rest 180 along (`0x6A3D21`–`0x6A3DEF`; **seen**: the waiting upgrade's five lines 20 apart, letters from y 66, docs/re/evidence/blacksmith.md, "Blacksmith tooltips and waiting lines at 50,44").
    **Seen**: adding a ring alongside a waiting upgrade for 11 lines total switched the waiting lines from font 1 to font 7 (docs/re/evidence/blacksmith.md, "Dwarf smithing live skill 33 updates, waiting upgrade check and filled-socket tooltips").
- An upgrade on the cursor (cursor kind 5) shows as its button's picture, centred on the pointer, and a press on the backpack's grid leaves it on the cursor.
  While cursor kind 5 is held, `cUI_Equipment::render` (`0x6B7700`) tints every equipment slot red (`0xAFFF0000`), and `cUI_Equipment::receiveEvent` (`0x6B6690`) ignores a left press on an equipment slot silently without unequipping or voicing a refusal, whereas a right press still unequips to the backpack.
  A left press on a taskbar weapon set (`cUI_Taskbar2::receiveEvent`, `0x6E1BC0` to `0x6E14C0` to `0x6E0E30`) treats cursor kind 5 as no incoming item.
  An occupied weapon set lifts its weapon onto the cursor (dropping the held upgrade), plays `(9, 3)` (sound 7005) and selects the set, whereas an empty set keeps kind 5 on the cursor, posts `(9, 4)` (`NOTMYITEM`, via `0x54ABE0(0)`) and selects the empty set.
  **Seen**: holding upgrade 8000 tinted equipment slots red, left-clicking an occupied helmet slot stayed silent, clicking an occupied weapon set lifted its weapon with 7005, and clicking an empty weapon set kept kind 5 and played `NOTMYITEM` (docs/re/evidence/blacksmith.md, "Equipment slots and weapon sets while holding a smith upgrade").

## The work

The grid takes one item, through the inventory's rules of a fit (`0x5DB0D0`):

- It accepts categories 5, 6, 13, 17, 18, 19, 21, 22, 23, 24, 25 or 33 (the weapons, the shields and the armour's pieces) for which the item's query `0xE` answers other than 0.
  Query `0xE` is virtual `+0x24` (`cItemBase`'s `0x5C70C0`, forwarded by the weapons' class `0x5CED50` and inherited by the armour's, shields', rings' and amulets' classes) and returns the count of non-zero socket kinds among its eight (`+0x124`), so an item with a socket.
  **Seen**: the grid refused a bow (1732) and wings (2149) with no sockets, tinting the grid and equipment slots red, and accepted a one-socket sword (7901) (docs/re/evidence/blacksmith.md, "Blacksmith window sounds and grid refusal at 50,44").
- An item put in goes to the cell under the pointer where it fits there (`0x5DB0D0`) and swaps with any item already there, which goes onto the cursor.
  A press on the grid with nothing on the cursor takes the item onto it; either way, whatever waits for the sockets goes back as the window's hide sends it (`0x6A3080`).
- The buttons put their upgrade onto a cursor that holds nothing or another upgrade (the old one let go first); a press on the window off its controls lets an upgrade on the cursor go.

Its sockets, the first four at most (`0x5BE9C0` counts those of a kind other than 0), each either filled already (the item's list of its sockets' items, `0x5BEAE0`) or empty:

- A press on an empty socket with an item on the cursor puts it there to wait (the cursor emptied, the socket keeping its id, its type and its picture) where the item may go into a socket (`0x428780`).
  Allowed items are rings (category 8), amulets (20), blacksmith's upgrades (26), runes (28), and six quest items (dragon orbs 6075 and 6076, dragon scale 6089, sacred symbols 6112 and 6113, and skeleton warrior's head 5100).
  What waited there before goes onto the cursor in its place, and a press with the cursor empty takes a waiting item back onto it.
  An upgrade is made an object of its type as it goes to wait (`sdk_OBJ_CREATE_NPOS`), and that object is destroyed as it goes back onto the cursor as its type alone.
- A press on a filled socket with the cursor empty takes its item out (`0x6A27B0`), for nothing, and empties every other socket with it (`0x5C0430`, below).
  The pressed socket's item, of a category other than 26, is made anew from its record and put onto the cursor, while an upgrade is lost, the items of the other sockets are lost, the sockets' kinds remain, and whatever else waited for the sockets is dropped.
  The record whose mark (`+0x04` bit 31) it then clears and whose worth it works out again (`0x5D3AB0`) is the pressed socket's, already out of the list, so the item's own worth stays what its last filling made it.

The three buttons, with the cursor empty, put onto it an upgrade of the smith's tier `t` (0 to 5), not an object yet but its type alone (cursor kind 5), made only as it goes into a socket.
Both `0x6A33A0` and `0x6A4380` read their upgrade types from two static `u32` tables: 3 × 6 entries at `0x9E00D0` (`8000..=8005`, `8020..=8025`, `8030..=8035`) and 6 entries at `0x9E0118` (`8042..=8047`) for button 2 when the smith's id is below 17:

| Button | Types | Name |
|---|---|---|
| 0 | 8000 + `t` | `SCHLEIFEN` (grinding) |
| 1 | 8020 + `t` | `HAERTEN` (hardening) |
| 2 | 8030 + `t`, the Dwarf's 8042 + `t` | `VEREDELN` (refining), the Dwarf's `VEREDELN_R` |

The types 8010 to 8015 (`KERBEN`, notching) and 8036 to 8041 (`HAERTEN_R`) are of category 26 too, but no button gives them.

The work's button, where something waits and the hero has the price (the hero's gold, `+0x3EE`), takes the price from it (`0x57FD80`), puts every waiting item into its socket in order (`0x5BFF60`, below, with the smith's tier), plays the smith's sound again (`0x6A2789`: event `(14, 2, 0x1E)`, 7108), and shows the item's sockets as they now are (`0x6A2470`).
The input (`0x6A4380`) takes a press of the left button (`+0x04` 0) for every control above, and of the right button (`+0x04` 2, `0x6A4D76`) only on the work's button, where the work may be done (`0x6A2DF0`) and the hero's gold pays its price (`0x6A2B20`), doing the work as the left button does (`0x6A2660`); a right press elsewhere does nothing.
**Seen**: doing the work plays gold sound 7100 (`0x57FD80`, docs/re/sound.md) and smith sound 7108, while grid clicks, upgrade buttons, dropping a held upgrade, and socket clicks are silent (docs/re/evidence/blacksmith.md, "Blacksmith window sounds and grid refusal at 50,44").
The Dwarf as the smith may work only an item and socket items that his check allows (below, "The Dwarf's smithing"), else the work's button does nothing and the item's tooltip shows its level red.

## The smith's tier (`0x6A2230`)

- A creature as the smith: the difficulty (`0x182EE44`, 0 bronze to 4 niobium), one more for the smith of type 367 (`TYPE_NPC_NEOPHYSTIS`); at most 5.
- The Dwarf as the smith: `⌊min(0.025·s + 0.5, 5)⌋` of his skill 33's value `s` (`0x582450(0x21)`), so 1 from 20, 2 from 60, 3 from 100, 4 from 140 and 5 from 180.

## The price (`0x6A2B20`)

`⌊(0.05·P + 0.1·S + 500) · n · f⌋`, evaluated at x87 53-bit precision with single-float `0.01` and `f`:

- `P` the item's worth (its record's `+0x08`);
- `S` the sum of what waits for its empty sockets: a rune 2,000, any other item its record's worth, an upgrade its type's record's worth (`0x4340B0`); a socket filled already counts nothing;
- `n` the item's sockets (all eight counted), at least 1;
- `f` 1, or `100 / (s + 79)` for the Dwarf as the smith of skill 33's value `s`: 1.27 at 0, 1 at 21, 0.5 at 121.

The products by the hundredths are of whole numbers (`5·P` and `10·S` as 64-bit integers, times the single float 0.01, a little below a hundredth), then added to 500 and multiplied by `n` and `f`.
At the x87 unit's 53 bits a price that comes to a whole number in real numbers falls just below it and is one less: an item worth 1,000 with a socket costs 549, where 24 bits would give 550.
**Seen**: the window's draw (`0x6A33A0`) and input (`0x6A4380`), the price's callers, run on the frame's thread with x87 control word `0x027F`, 53 bits (docs/re/evidence/blacksmith.md, "Frame thread x87 control word for blacksmith price").

## A socket filled (`0x5BFF60`)

- Refused where every socket of the item is filled, or the item may not go into a socket (`0x428780`, above), the item to go in left as it is (what its caller makes of it is not read); else, at the end, the item put in is destroyed (`sdk_DESTROY`), its record kept in the list (below).
- The first item put into the item keeps the item's requirements as they were (`+0x192…+0x197`, the record's level `+0x14`, its `+0x15…+0x17`, `+0x18`, `+0x1A` and `+0x1B`), to take them back when its sockets empty.
  Then each requirement of the item is raised to the socket's item's where that is higher (the level, the three bytes after it and `+0x18`; the skill `+0x1A` with its level `+0x1B` where the level is higher).
- The socket's item's record (130 bytes) joins the item's list of its sockets' items (the object's `+0x100` to `+0x104`), the next socket in order filled, the smith's tier kept in its last byte (`+0x81`, written as the item's object's `+0x199`, its record being at `+0x118`).
- Its values are added to the item's record (`0x5BFB60`), each times `1 + (k + t)/100` and truncated, `k` 1, 3 or 9 by the socket's kind (bronze, silver, gold; kind 4 as gold, 0 none) and `t` the smith's tier: the four kinds' least and most damage (`+0x1C…+0x2A`), the four resistances (`+0x32…+0x38`), `A` (`+0x2C`), `D` (`+0x2E`) and `+0x30`.
  The hundredth is the float 0.01 again, so at 53 bits a product that comes to a whole number falls just below it: `A` 100 in a gold socket by a smith of tier 2 adds 110, not 111 (the work's press runs on the frame's thread at 53 bits, as the price's input).
  The `n`-th item in the list goes with the `n`-th socket's kind (`+0x0C + n`), as the item maker writes the kinds from the first on.
  The wearer's hero stats also count the bonus slots of each socketed item's record after the item's own (docs/re/items.md).
- The item's values are worked out again (`0x5C0810`): its record's price becomes the worth of its values with its sockets' (`0x5D3AB0` with the item's object, docs/re/items.md, "The worth of an item"), and in a network game the change is sent (event `0x16C`).
- Taking an item out (`0x5C0430`): every socket's item's values come off the item, the last first, each by its socket's kind and its own record's tier (`+0x81`), each value held at 0 or more.
  The item's requirements are taken back from `+0x192…`, its level `⌊(+0x192 + 9)/0.8 − 8.5⌋`, the whole list is cleared (`0x5C9480` copying nothing over its start), and the record of the socket asked for is given back.
  It works no worth out again, so the item keeps the price that its last filling gave it.

## The Dwarf's smithing

- The button: the equipment window's layout (`cUI_Equipment`, `0x6BAC80`) makes a control at (190, 105) of the window, its pictures the interface's images 1607 and 1608 (`GUI_main_11`, 31 × 30 at (224, 191) and (224, 224)), and 1609 and 1610 greyed (at (191, 74) and (224, 74)); its tooltip `UI_TOOLTIP_SCHMIEDEN`.
- Its draw (`0x6B7700`, from `0x6B7F8A`): only for a hero of class 8 (`+0x10`) whose skill 33's value (`0x582450(0x21)`) is not 0.
  It uses images 1607 and 1608 where the smith's window shows and its smith is of class 8 (`0x75AA50`, `0x75AA70`: the interface manager's `+0x8C`, `UI_WND_BLACKSMITH`, shown, its `+0x158` a creature of class 8, `0x6A21F0`), or where none of the windows of `0x75ADB0` shows, else 1609 and 1610.
  Its flag `0x10` is cleared where the smith's window shows (`0x7325C0`) and set else (`0x732550`), so the first picture of the two draws with the window hidden and the second with it shown (**seen**: the button darker while the window shows, docs/re/evidence/blacksmith.md, "Dwarf smithing button, tooltip and window at level 1 with skill 33 at 5").
- `0x75ADB0(0)`: whether none of the interface manager's `+0x90` (`UI_WND_MERCHANT`, made by `0x6DB9B0`), `+0x8C` (the smith's, `0x6A1FD0`), `+0xB8` (`UI_WND_MASTER`, `0x6D1070`), `+0xC0` (`UI_WND_CHEST`, the town stash) and `+0xD8` (`UI_WND_TRADE`, the players' trade) shows, nor any window of its list at `+0x124`.
  That list holds the tooltips' windows (`cUI_Tooltip`, `UI_WND_TOOLTIP`), the dialogues' and the tutorial's tips among them: the manager's maker of one (`0x75AF90`, which logs `cUI_Manager::tooltipCreate`) puts it into the list's first empty place from 1, else at its end.
  So no save is made, and the Dwarf's button is greyed, while a dialogue's window shows (the save **seen**, docs/re/netscript.md, "The talk's own end, and the world meanwhile").
  `0x75ADB0` (`0x75AE80`–`0x75AEB9`) checks only visibility (`+0x10` bit `0`) on every slot of `+0x124`, not style (`+0x154`).
  Single-frame tooltips (`+0x154` bit `0` set, including `H` help boxes `0x201` and hover tooltips) clear visibility in `cUI_Tooltip::render` (`0x6E76C0`) during `cUI_Manager_render` (`0x758ED0`), after `cKernel::update` (`0x809170`) dispatches key and UI events, so only persistent tooltips (dialogues `0x52AB70`, style `0x20`) stay visible across frames to trigger `0x75ADB0`.
- Its tooltip, when rested on (`0x7327B0`): `%s\n%s: %d\n%s: %d\n%s: %5.2f%%` (`0x9574C0`) of `UI_TOOLTIP_SCHMIEDEN`, `_ITEM` with `⌊0.25·s + L⌋` (`L` the hero's level), `_NEXT` with `40·⌊min(0.025·s + 1.5, 5)⌋ − 20` and `_COST` with `100/(s + 79)`, the skill's panel's lines (docs/re/character.md), of style `0x209` centred 48 along and 16 above the control's corner.
  **Seen**: lines 2, 20 and 1.19 at skill 5, the panel's middle there (docs/re/evidence/blacksmith.md, "Dwarf smithing button, tooltip and window at level 1 with skill 33 at 5").
- Its press (the input `0x6B6690`, from `0x6B6890`): a left press in it, the hero of class 8 holding skill 33.
  Where none of the windows of `0x75ADB0` shows, `UI_WND_BLACKSMITH` takes UI event `0x11` (shown) and `0x30` of sub-kind 8 with the hero's id, the hero the smith (its show's sounds as a creature's).
  Else, where the smith's window shows as the Dwarf's (`0x6B6E71`: `0x75AA70` and `0x75AA50`), it takes event `0x12` (hidden), its hide sending its items back as above, the inventory staying; else nothing.
  **Seen**: the window shown with the Dwarf's own portrait and his third button's picture 1606, and hidden by the second press with the inventory open (docs/re/evidence/blacksmith.md, "Dwarf smithing button, tooltip and window at level 1 with skill 33 at 5").
- His check (`0x6A2DF0`, whether anything waits, which the price, the work's button's light and the work ask): with a smith of class 8, the grid's item and each object waiting for a socket must pass the items' virtual `+0x3C` (`0x5C8E90`, of every item class's table) with the smith's level (`+0x3FE`) and his skill 33's value `s`.
  Each item's level (`+0x131`, its record's `+0x19`) must be at most `L + ⌊s/4⌋`, the `_ITEM` of the tooltip; else nothing waits, so no price, the work's button dark and the work refused, and the grid's item's tooltip shows its level red (`0x15F`).
  `0x6A2B20` (price factor), `0x6A2DF0` (work check) and `0x6A33A0` (red level `0x15F`) read the Dwarf's live level (`+0x3FE`) and live effective skill 33 (`0x582450(0x21, 0)`, base plus worn item and set bonuses) on every draw and click.
  **Seen**: raising skill 33 while the window stayed open updated the cap, tooltip colour and price live while the cached tier `+0x15C` stayed fixed until reopen (docs/re/evidence/blacksmith.md, "Dwarf smithing live skill 33 updates, waiting upgrade check and filled-socket tooltips").
  If skill 33 drops to 0 while the window stays open, the window remains usable with live `s = 0` (cap `L`, price factor `100 / 79`, and the cached tier `+0x15C`), while `cUI_Equipment` (`0x6B7700`, `0x6B6690`) hides and ignores the Dwarf's forge button.
  Waiting upgrade objects (`cBsItem3D`, `0x5C9510`, vtable `0x891B60`, `+0x3C = 0x5C8E90`) undergo the same check on their loaded `+0x19` level (`+0x131`), which is 1 for all 36 stock category-26 upgrades (8000 to 8047, total at most 8, below `SpawnWeaponMin` 25 after `0x5D3AB0`).
  Every stock upgrade therefore passes at hero level 1 and above, whereas a higher-level category-26 upgrade is refused (**seen**: `0x5C8E90` called on waiting upgrade 8001, docs/re/evidence/blacksmith.md, "Dwarf smithing live skill 33 updates, waiting upgrade check and filled-socket tooltips").

## Not read

- What the upgrades' records give an item (their values and bonuses, read with the items' table, docs/02 §6.1).
- The window's pictures, fonts and hints' texts by their numbers, measured against the running original.
