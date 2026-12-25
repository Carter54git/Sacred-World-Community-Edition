# The blacksmith: his window, the sockets he fills and empties, and his price

Recovered from the GOG `Sacred.exe` 2.28 with Ghidra on 2026-11-01 (#1067).
Status: **confirmed** by code unless marked otherwise; the window **seen** the same day in the running original (the driver of #448) at the smith of 50,44 (the creature 464, type 688, level 4), the Seraphim at level 1: at (0, 0), 640 × 352, its grid at the left, the smith's portrait and the three round buttons at the right, the sockets and the work's button not shown while the grid is empty.
Implemented in `opensacred-game` (`blacksmith`, `forge`) and `opensacred-rules` (`smith`) (generated from the code's citations of this note).

The items' sockets are docs/re/items.md: a record's `+0x0C…+0x13` hold eight sockets' kinds (0 none, 1 bronze, 2 silver, 3 gold), the item maker rolls them ("The sockets"), and the worth counts their kinds (`RareSlotBronze`, `RareSlotSilber`, `RareSlotGold`) and their items (`0x5D3AB0`).
The talk that opens the traders' windows is docs/re/trade.md and docs/re/arts.md, "The combat master" (`0x52AB70`).

## Who opens it

- A creature of `+0x200` bit `0x1000` (the tag `0x23`, docs/re/ai.md; the cursor's hammer, docs/re/cursor.md) that the hero talks to and that has no dialogue of its own shows the inventory (the UI event `0x11` of `UI_WND_INVENTORY`) and `UI_WND_BLACKSMITH`, and sends the window the UI event `0x30` of the sub-kind 8 with its level (`+0x3FE`) and its id (`0x52AB70`), as the merchants' `0x2000` and the masters' `0x4000` do with theirs.
- The script's `PlayAnim` of the name `schmiede` opens it too (docs/re/netscript.md).
- The Dwarf's skill 33 has a button of the equipment window that opens the same window with the hero as the smith (below, "The Dwarf's smithing"): the window tells the two apart by its smith's id, a hero's below 17, and its smith's class (`+0x10`), 8 the Dwarf.
- Its show (`0x6A41F0`) sends the event `0x32` of `UI_TABSHEET_INVENTORY`, plays the smith's window's sound (`0x67A7A0(0xE, 2, 0x1E, …)` on singleton `0x6770E0()`, docs/re/sound.md: the window 30, `7108`) and passes the smith and the hero to the inventory entries (`0x5DEBC0`, `0x5DEE10`), as the merchant's does.
- Its hide (`0x6A3080`) puts the items of its grid back into the hero's backpack (the inventory entry 18), then those that wait for the sockets, an upgrade among them lost, each that finds no room dropped at the smith's feet (`0x5FCCB0`), and empties a cursor that holds an upgrade (the cursor's kind 5, below).
- The inventory's hide hides it (docs/re/inventory.md, §2).

## The window (`cUI_Blacksmith`)

- Its constructor `0x6A1FD0`: at (0, 0), 640 × 352, the window `UI_WND_BLACKSMITH`; an inventory entry of its own (`0x5DEC90`) of 3 × 5 cells at (16, 64), the grid of the item it works on; a 3D view of an item (`cBsItem3D`, `0x5C9510`) for the tooltips; its layout `0x6A4F30`, its draw `0x6A33A0`, its input `0x6A4380`, its show `0x6A41F0`.
- Its layout: a panel `UI_STATIC_BG` from y 16 to 28 above the window's bottom, tinted `0x9F000000`, with pieces of a frame; the smith's portrait at (524, 42) by his type (`0x4345C0`, the table of 84 bytes at `0x9ECED8`, as the merchant's), else the default (the interface's image 839); three buttons at (512, 192), (576, 192) and (544, 256); the button that does the work at (432, 232); four sockets' cells from x 16, 88 apart, at y 232, and an arrow from x 88, 88 apart, at y 256 (**hypothesis** for the cells' order: the sockets 0 to 3 from left to right).
  Its images, by the entries of the interface's table that its code names by their rectangles (`+0x28` of an entry of 84 bytes; re-read 2026-11-01, #1662): the buttons 259, 260 and 261, the work's button 258, the sockets' cells 202 and the arrows 251; the frame ten pieces of 34 down the divider at x 502 and the piece's third anchor from y 22, twenty along the top 32 apart, the first 54, the last 55 and the rest 21, each at its second anchor above y 18, twenty of 14 along the bottom at y 340, and ten down each side from y 20, 34 and the last 56 on the left, 34 and the last 57 on the right.
- The event `0x30` 8 keeps the smith's id (`+0x158`) and works out his tier (`+0x15C`, `0x6A2230`, below); a smith of class 8 takes another picture for the third button (`0xA0DDA8`, the image 1606, instead of `0x9F2454`, 261), as the Dwarf's gives his own upgrades.
- Its draw: the text `UI_BLACKSMITH_MAKE` in the rectangle (16, 32), 256 × 16, in the font 1 (**seen**: its letters from y 37 to 53); the three buttons with the pictures of the upgrades they give, and under the pointer the upgrade's tooltip (the 3D view's, 48 right of and 16 below its button's corner); the item's sockets, up to four, each drawn as an empty one's frame (`0x9F208C`, the image 249) or a filled one's (`0x9F20E0`, 250), the arrow after each but the last, the item in it (a socket's item, or what waits for it) drawn as its type's model (`0x426250`) at the cell's centre, an upgrade's 1.9 times its size; under the pointer an empty socket's hint (the text `0x26DD`, 48 right of and 80 below its corner), a filled one's its item's tooltip; with an item in the grid, the work's button lit (`0x9F22B0`, the image 256) where the item has a socket, something waits to go in and the hero can pay, else dark (`0x9F2358`, 258), and its hint (`0x26D8`, 32 right of and 80 below its corner) under the pointer, and while something waits, beside the grid from (124, 64), the lines of what waits (the item's text of the flags `0x11`, in two columns 180 apart beyond eight lines); the price (below) centred in the rectangle (429, 296), 64 × 24, in `0xFFFFFF80`, or in `0xFFFF0020` where the hero cannot pay it; over the empty grid the hint `0x26DC`, 256 right of and 92 below the grid's corner.
  The places of the title and the price are the draw's rectangles as their fields lie (`x`, `y` and two words of the width and the height), which a reading as a pointer's steps had put at (16, 16) and (429, 148).
- **Seen** 2026-11-01 (#448's driver, the smith of 50,44 of the tier 0, the Seraphim at level 1): the window as above, its grid's picture the image 169 of 96 × 160 (**hypothesis** by its size; the inventory entry `0x5DEC90` is not read); a dagger of two sockets in the grid, its sockets' frames and the arrow between them, the work's button dark; the button 0's upgrade into the first socket, the button lit and the price 2,744 under it, which the work took from the gold exactly; the socket then filled, the button dark again.
  An upgrade on the cursor (the cursor's kind 5) shows as its button's picture, centred on the pointer, and a press on the backpack's grid leaves it on the cursor.

## The work

The grid takes one item, through the inventory's rules of a fit (`0x5DB0D0`):

- of the categories 5, 6, 13, 17, 18, 19, 21, 22, 23, 24, 25 or 33 (the weapons, the shields and the armour's pieces), for which the item's query `0xE` (its virtual `+0x24`, `cItemBase`'s `0x5C70C0`, which the weapons' class passes it on to, `0x5CED50`, and the armour's, the shields', the rings' and the amulets' classes take as theirs) answers other than 0: the count of its sockets' kinds other than 0 among its eight (`+0x124`), so an item with a socket (read 2026-11-03 for #1821, **confirmed** by code and **seen**: below);
- an item put in goes to the cell under the pointer where it fits there (`0x5DB0D0`) and takes the place of the one there, which goes onto the cursor; a press on the grid with nothing on the cursor takes the item onto it; either way what waits for the sockets goes back as the window's hide sends it (`0x6A3080`, below).
- The buttons put their upgrade onto a cursor that holds nothing or another upgrade (the old one let go first); a press on the window off its controls lets an upgrade on the cursor go.

Its sockets, the first four at most (`0x5BE9C0` counts those of a kind other than 0), each either filled already (the item's list of its sockets' items, `0x5BEAE0`) or empty:

- A press on an empty socket with an item on the cursor puts it there to wait (the cursor emptied, the socket keeping its id, its type and its picture), where the item may go into a socket (`0x428780`): the rings (category 8), the amulets (20), the blacksmith's upgrades (26), the runes (28), and six quest items (the dragon orbs 6075 and 6076, the dragon scale 6089, the sacred symbols 6112 and 6113, a skeleton warrior's head 5100); what waited there before goes onto the cursor in its place, and a press with the cursor empty takes a waiting item back onto it.
  An upgrade is made an object of its type as it goes to wait (`sdk_OBJ_CREATE_NPOS`), and that object destroyed as it goes back onto the cursor as its type alone.
- A press on a filled socket with the cursor empty takes its item out (`0x6A27B0`), for nothing, and empties every other socket with it (`0x5C0430`, below): the pressed socket's item, of another category than 26, is made anew of its record and put onto the cursor, an upgrade is lost, and so are the items of the other sockets; the sockets' kinds keep; whatever else waited for the sockets is dropped.
  The record whose mark (`+0x04` bit 31) it then clears and whose worth it works out again (`0x5D3AB0`) is the pressed socket's, already out of the list, so the item's own worth stays what its last filling made it (re-read 2026-11-01, #1661; **confirmed** by code).

The three buttons, with the cursor empty, put onto it an upgrade of the smith's tier `t` (0 to 5), not an object yet but its type alone (the cursor's kind 5), made only as it goes into a socket:

| Button | Types | Name |
|---|---|---|
| 0 | 8000 + `t` | `SCHLEIFEN` (grinding) |
| 1 | 8020 + `t` | `HAERTEN` (hardening) |
| 2 | 8030 + `t`, the Dwarf's 8042 + `t` | `VEREDELN` (refining), the Dwarf's `VEREDELN_R` |

The types 8010 to 8015 (`KERBEN`, notching) and 8036 to 8041 (`HAERTEN_R`) are of the category 26 too, but no button gives them.

The work's button, where something waits and the hero has the price (the hero's gold, `+0x3EE`), takes the price from it (`0x57FD80`) and puts every waiting item into its socket in order (`0x5BFF60`, below, with the smith's tier), plays the smith's sound again, and shows the item's sockets as they now are (`0x6A2470`).
The Dwarf as the smith may work only an item and socket items that his check allows (below, "The Dwarf's smithing"), else the work's button does nothing and the item's tooltip shows its level red.

## The smith's tier (`0x6A2230`)

- A creature as the smith: the difficulty (`0x182EE44`, 0 bronze to 4 niobium), one more for the smith of the type 367 (`TYPE_NPC_NEOPHYSTIS`); at most 5.
- The Dwarf as the smith: `⌊min(0.025·s + 0.5, 5)⌋` of his skill 33's value `s` (`0x582450(0x21)`), so 1 from 20, 2 from 60, 3 from 100, 4 from 140 and 5 from 180.

## The price (`0x6A2B20`)

`⌊(0.05·P + 0.1·S + 500) · n · f⌋`, in single floats:

- `P` the item's worth (its record's `+0x08`);
- `S` the sum of what waits for its empty sockets: a rune 2,000, any other item its record's worth, an upgrade its type's record's worth (`0x4340B0`); a socket filled already counts nothing;
- `n` the item's sockets (all eight counted), at least 1;
- `f` 1, or `100 / (s + 79)` for the Dwarf as the smith of skill 33's value `s`: 1.27 at 0, 1 at 21, 0.5 at 121.

The products by the hundredths are of whole numbers (`5·P` and `10·S` as 64-bit integers, times the single float 0.01, a little below a hundredth), then added to 500 and multiplied by `n` and `f`.
At the x87 unit's 53 bits a price that comes to a whole number in real numbers falls just below it and is one less: an item worth 1,000 with a socket costs 549, where 24 bits would give 550.
  **Confirmed** 2026-11-21 in the running original (#2844): the window's draw (`0x6A33A0`, each frame) and its input (`0x6A4380`, at a click into it), the price's callers, run on the frame's thread, whose x87 control word is `0x027F`, 53 bits (`exec fpu`).

## A socket filled (`0x5BFF60`)

- Refused where every socket of the item is filled, or the item may not go into a socket (`0x428780`, above), the item to go in left as it is (what its caller makes of it is not read); else, at the end, the item put in is destroyed (`sdk_DESTROY`), its record kept in the list (below).
- The first item put into the item keeps the item's requirements as they were (`+0x192…+0x197`, the record's level `+0x14`, its `+0x15…+0x17`, `+0x18`, `+0x1A` and `+0x1B`), to take them back when its sockets empty; then each requirement of the item is raised to the socket's item's where that is higher (the level, the three bytes after it and `+0x18`; the skill `+0x1A` with its level `+0x1B` where the level is higher).
- The socket's item's record (130 bytes) joins the item's list of its sockets' items (the object's `+0x100` to `+0x104`), the next socket in order filled, the smith's tier kept in its last byte (`+0x81`, written as the item's object's `+0x199`, its record being at `+0x118`).
- Its values are added to the item's record (`0x5BFB60`), each times `1 + (k + t)/100` and truncated, `k` 1, 3 or 9 by the socket's kind (bronze, silver, gold; the kind 4 as gold, 0 none) and `t` the smith's tier: the four kinds' least and most damage (`+0x1C…+0x2A`), the four resistances (`+0x32…+0x38`), `A` (`+0x2C`), `D` (`+0x2E`) and `+0x30`.
  The hundredth is the float 0.01 again, so at 53 bits a product that comes to a whole number falls just below it: `A` 100 in a gold socket by a smith of tier 2 adds 110, not 111 (the work's press runs on the frame's thread at 53 bits, as the price's input).
  The `n`-th item in the list goes with the `n`-th socket's kind (`+0x0C + n`), as the item maker writes the kinds from the first on.
- The item's values are worked out again (`0x5C0810`): its record's price becomes the worth of its values with its sockets' (`0x5D3AB0` with the item's object, docs/re/items.md, "The worth of an item"), and in a network game the change is sent (the event `0x16C`).
- Taking an item out (`0x5C0430`, re-read 2026-11-01, #1661): every socket's item's values come off the item, the last first, each by its socket's kind and its own record's tier (`+0x81`), each value held at 0 or more; the item's requirements are taken back from `+0x192…`, its level `⌊(+0x192 + 9)/0.8 − 8.5⌋`; the whole list is cleared (`0x5C9480` copying nothing over its start); and the record of the socket asked for is given back.
  It works no worth out again, so the item keeps the price that its last filling gave it.

## The Dwarf's smithing

Read 2026-11-03 for #1820, **confirmed** by code and **seen** in the original under its driver, a Dwarf at level 1 given the skill 33 at 5 (`skills learn 33 5`, #1925).

- The button: the equipment window's layout (`cUI_Equipment`, `0x6BAC80`) makes a control at (190, 105) of the window, its pictures the interface's images 1607 and 1608 (`GUI_main_11`, 31 × 30 at (224, 191) and (224, 224)), and 1609 and 1610 greyed (at (191, 74) and (224, 74)); its tooltip `UI_TOOLTIP_SCHMIEDEN`.
- Its draw (`0x6B7700`, from `0x6B7F8A`): only for a hero of class 8 (`+0x10`) whose skill 33's value (`0x582450(0x21)`) is not 0; the pictures 1607 and 1608 where the smith's window shows and its smith is of class 8 (`0x75AA50`, `0x75AA70`: the interface manager's `+0x8C`, `UI_WND_BLACKSMITH`, shown, its `+0x158` a creature of class 8, `0x6A21F0`), or where none of the windows of `0x75ADB0` shows, else 1609 and 1610; its flag `0x10` cleared where the smith's window shows (`0x7325C0`) and set else (`0x732550`), so the first picture of the two with the window hidden and the second with it shown (**seen**: the button darker as the window shows).
- `0x75ADB0(0)`: whether none of the interface manager's `+0x90` (`UI_WND_MERCHANT`, made by `0x6DB9B0`), `+0x8C` (the smith's, `0x6A1FD0`), `+0xB8` (`UI_WND_MASTER`, `0x6D1070`), `+0xC0` (`UI_WND_CHEST`, the town stash) and `+0xD8` (`UI_WND_TRADE`, the players' trade) shows, nor any window of its list at `+0x124`.
  That list holds the tooltips' windows (`cUI_Tooltip`, `UI_WND_TOOLTIP`), the dialogues' and the tutorial's tips among them: the manager's maker of one (`0x75AF90`, which logs `cUI_Manager::tooltipCreate`) puts it into the list's first empty place from 1, else at its end (read 2026-11-18, #2878, **confirmed** by code).
  So no save is made, and the Dwarf's button is greyed, while a dialogue's window shows (the save **seen**, docs/re/netscript.md, "The talk's own end, and the world meanwhile").
  `0x75ADB0` (`0x75AE80`–`0x75AEB9`) checks only visibility (`+0x10` bit `0`) on every slot of `+0x124`, not style (`+0x154`) (**confirmed** by code).
  Single-frame tooltips (`+0x154` bit `0` set, including `H` help boxes `0x201` and hover tooltips) clear visibility in `cUI_Tooltip::render` (`0x6E76C0`) during `cUI_Manager_render` (`0x758ED0`), after `cKernel::update` (`0x809170`) dispatches key and UI events, so only persistent tooltips (dialogues `0x52AB70`, style `0x20`) stay visible across frames to trigger `0x75ADB0`.
- Its tooltip, the control rested on (`0x7327B0`): `%s\n%s: %d\n%s: %d\n%s: %5.2f%%` (`0x9574C0`) of `UI_TOOLTIP_SCHMIEDEN`, `_ITEM` with `⌊0.25·s + L⌋` (`L` the hero's level), `_NEXT` with `40·⌊min(0.025·s + 1.5, 5)⌋ − 20` and `_COST` with `100/(s + 79)`, the skill's panel's lines (docs/re/character.md), of the style `0x209` centred 48 along and 16 above the control's corner (**seen**: the lines 2, 20 and 1.19 at the skill 5, the panel's middle there).
- Its press (the input `0x6B6690`, from `0x6B6890`): a left press in it, the hero of class 8 holding the skill 33; where none of the windows of `0x75ADB0` shows, `UI_WND_BLACKSMITH` takes the UI event `0x11` (shown) and `0x30` of the sub-kind 8 with the hero's id, the hero the smith (its show's sounds as a creature's); else, where the smith's window shows as the Dwarf's (`0x6B6E71`: `0x75AA70` and `0x75AA50`), it takes the event `0x12` (hidden), its hide sending its items back as above, the inventory staying; else nothing.
  **Seen**: the window shown with the Dwarf's own portrait and his third button's picture 1606, and hidden by the second press, the inventory open.
- His check (`0x6A2DF0`, whether anything waits, which the price, the work's button's light and the work ask): with a smith of class 8, the grid's item and each object waiting for a socket must pass the items' virtual `+0x3C` (`0x5C8E90`, of every item class's table) with the smith's level (`+0x3FE`) and his skill 33's value `s`: the item's level (`+0x131`, its record's `+0x19`) at most `L + ⌊s/4⌋`, the `_ITEM` of the tooltip; else nothing waits, so no price, the work's button dark and the work refused, and the grid's item's tooltip shows its level red (`0x15F`).
  An upgrade's object passes where its level is 0 (**hypothesis**: the object made of its type, `sdk_OBJ_CREATE_NPOS`, holds its record's level, not read).

## Not read

- What the upgrades' records give an item (their values and bonuses, read with the items' table, docs/02 §6.1).
- The window's pictures, fonts and hints' texts by their numbers, measured against the running original.

## In `opensacred-game`

Since #1661 an item carries the items in its sockets (`opensacred_rules::drops::Dropped::socketed`), each with its values as it went in and its smith's tier (`opensacred_rules::smith::Socketed`), which `smith::fill` puts in (refused where the sockets are all filled or the item goes into none) and `smith::take_out` takes out, every socket emptied and the pressed one's item given back.
The item's values are its own with what its sockets' items add (`smith::with_sockets`), which its wearer's fight, the weapon sets and the tooltip take (`drops::Tables::values`); its level is at least its sockets' items' and asks so (`Tables::sockets_level`, `Tables::asks`), its skill asked raised to theirs (`Tables::record_of`); its price is the worth of its values with theirs and their own prices (`Tables::trade_price`); and the hero's values count the bonus slots of the items in the sockets of what it wears and holds after the items' own (`smith::bonuses`, `equipment`, `sets`).
An emptied item is priced by its own values again (docs/decisions/items.md, "Emptied sockets priced anew").
Since #1662 the smith's window (`blacksmith`): a creature of the bit `0x1000` without a dialogue opens it with the inventory as the hero speaks to it, before the merchant's and the master's bits; its frame, its grid over the image 169, the portrait, the buttons, the sockets with their items' models, the work's button and the price as above, the title and the price at their rectangles; its presses as above, the price by `smith::price` of the item's worth (`drops::Tables::worth`) and of what waits, the work by `smith::fill` at the smith's tier, a filled socket's press by `smith::take_out`; an upgrade on the cursor as its button's picture, which no grid takes and the ground does not; the inventory's hide sending the grid's item and what waits back into the backpack, those without room dropped at the smith's feet.
**Seen** in the game at the smith of 50,44: a helmet of two sockets, a ring and an upgrade waiting for them at 1,296, the work taking it from the gold and filling both, and a press on the first giving the ring back, both sockets emptied.
The right button (read 2026-11-03 for #1821, **confirmed** by code): the input (`0x6A4380`) takes a press of the left button (`+0x04` 0) for everything above, and of the right one (`+0x04` 2, `0x6A4D76`) only on the work's button, where the work may be done (`0x6A2DF0`) and the hero's gold pays its price (`0x6A2B20`), doing the work as the left one does (`0x6A2660`); a right press elsewhere does nothing.
Since #1821 the game does so (`blacksmith::press`).
The window's sounds (read 2026-11-03 for #1821, **confirmed** by code and **seen** in the original under its driver, muted, `playSFX` traced, the Seraphim at the smith of 50,44): the window's code posts sound events at two places alone, its show (`0x6A42FC`) and the work (`0x6A2789`), both (14, 2, `0x1E`), 7108 (a scan of its calls of `0x67A7A0` on `0x6770E0()`, `0x6A2000` to `0x6A5400`).
- The show, by a click on the smith: the inventory's four (7112, 7000, 7000, 7112), then the smith's show's event `0x32` selecting the items page, its 7112, then the smith's 7108, all in one frame; three times alike.
- The work, of an upgrade waiting for the one socket of a sword: the gold's 7100 (`0x57FD80`, docs/re/sound.md) and the smith's 7108.
- Silent: an item into the grid and out of it onto the cursor, an upgrade's button, a second button with an upgrade held, a press on the window's ground that drops it, an upgrade into an empty socket, a press on the filled socket.
- The grid refused the Seraphim a bow (1732) and her wings (2149), the grid and the equipment's slots tinted red as she held them, and took her sword (7901): the query `0xE`, its sockets, as above: the bow and the wings have none, the sword one.
Since #1821 the game plays them so (`blacksmith::open`, `blacksmith::work`).
The tooltips and the lines of what waits (read 2026-11-03 for #1821 in the draw `0x6A33A0`, **confirmed** by code, and **seen** in the original at the smith of 50,44, the Seraphim at level 1, a sword of one socket in the grid and the button 0's upgrade waiting for it):
- A button under the pointer shows the tooltip of its upgrade of the smith's tier: the window's view of an item (`cBsItem3D`, the global at `0x17E9FCC`) takes the upgrade's type and works its values out again (`0x5C0A40`), and its text of the flags `0x5F` goes to the manager's tooltip of the style `0xB` at the button's corner and 48 along, 16 down, with no item's id, so no row of sockets.
- The view's class (`0x5C95C0`, the upgrades' objects' class too) writes, with the flag 2, the text of its key or of its type's number (`0x44A250`) plain on a line of its own, then `0x5C5360`'s lines without the flag 4: no price, no damage's or protection's line.
  **Seen**: the upgrade 8000's tooltip an empty first line, then its level, its `A`, the level it asks and its two bonuses; the text of its type's number is empty (none in `global.res`), and the name of another item in a socket is a **hypothesis** by the same rule.
- A socket under the pointer with an item: a filled one's the view's tooltip of its type with that socket's record (`0x5BEB30`), a waiting one's the waiting object's own of the flags `0x5F` (an upgrade's of the view's class); each at the socket's corner and 48 along, 16 down, with no row of sockets; an empty one with nothing waiting its hint, as above.
- The grid's item under the pointer: its own tooltip of the flags `0x5F` (`0x15F`, the level red, where the Dwarf's check refuses it), with its id, so with its row of sockets, at the corner of the grid's cell under the pointer (`0x5D9D60`, `0x5DD570`) and 48 along, 16 down; **seen** at (96, 144) with the pointer in the cell (1, 2).
- The lines of what waits: each waiting object's text of the flags `0x11` (no name's lines, no price, no damage's or protection's line, no hint) in the sockets' order, one text; measured in the font 7, up to seven lines drawn in the font 1 from (124, 58) of the window (the rectangle 160 high), more in the font 7, as many as the rectangle holds there and the rest 180 along; **seen**: the waiting upgrade's five lines, 20 apart, their letters from 66.
Since #1821 the game shows them so (`blacksmith::hovered`, `blacksmith::waiting`, the tooltips' `Source::Smith` and `Weighing::waiting_lines`; `tooltip::lines` takes the flags 2, 4 and 8); the font 7's line and size are 13.
Since #1821 the game's grid takes only an item with a socket (`smith::worked` with `drops::Tables::sockets`).
Since #1820 the Dwarf's smithing as above (`forge`): the button drawn in the equipment window while the Dwarf holds the skill 33, its pictures by the windows of the merchant, the combat master, the town stash and the smith, its tooltip of the skill's lines (`opensacred_rules::fight::skill_effects`, the cost as the panel's repair tells it, docs/decisions/interface.md), its press showing the smith's window with the hero as the smith (`blacksmith::open_own`, `opensacred_rules::smith::Smith::Dwarf`: his tier, his price's factor, his third button 1606 and its upgrades 8042 and on) or hiding it; his check of the grid's item and of the items that wait (`Smith::allows`, each item's level by `drops::Tables::item_level`, the tooltip's), the grid's item's level red where it refuses it.
**Seen** in the game beside the original, a Dwarf at level 1 with the skill 33 at 5: the button, its tooltip's lines (the cost 119.05 %), the window with his portrait and his third button, hidden by the second press; an axe of the level 10 with a socket in his grid, its level red.
