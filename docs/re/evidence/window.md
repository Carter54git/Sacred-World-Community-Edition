# The evidence of docs/re/window.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## The net portrait's name bytes

**Seen** 2026-12-15 for #5335 under the driver (docs/03 §3.8): two new games of the Seraphim on bronze in one run of the original, the second made from the main menu after the first; in each, nothing open, a probe at `0x6D9020`, a method of `cUI_NetPortrait`'s table alone (`0x896918`), read the eight words from its `ECX` plus `0x30` for a second.

- The first game: the object at `0x1D6721D0`, its 32 bytes from `+0x30` `42 55 54 54 4F 4E` (the text `BUTTON`), 24 zeros, then `3C 3E` at `+0x4E` and `+0x4F`; the driver's `ui` named the window of the manager's `+0xCC` `BUTTON`.
- The second game: the object at `0x1D8DB778`, its bytes from `+0x30` the text `UI_WND_NETACCOUNT` (17 bytes), 14 zeros, then `43` at `+0x4F`; `ui` named the window `UI_WND_NETACCOUNT`.
- Both were 0 × 0 at (0, 0) and listed shown.

The claims it bears: docs/re/window.md, "The interface's controls".

## A press at the bar, the combos' page and the equipment

**Seen** 2026-12-15 for #5338 under the driver (docs/03 §3.8): a new game of the Seraphim on bronze, at its start; probes set only around each click: `0x7270E5` (`cUI_Window2`'s input as it offers a child the event: the event's table, its button and point, the window's and the child's names, the child's table and flags), `0x72B5F4` (a `cUI_Button2` that holds the press: its name and the event's point), `0x6E1BC0` (the bar's input and its answer), `0x6BF47F` and `0x6BF4BA` (the combos' page holding the press, its slot), `0x6B6807` and `0x6B6B3F` (the equipment's point, its slot) and `0x758CEB` (the manager's event taken).

- Nothing open, the driver's `under` at (416, 722) named the bar's housing, a `cUI_Static2` at (397, 680), 231 × 87, which its list holds before `UI_TB_INVENTORY` (`cUI_Button2`, (399, 705), 34 × 34).
- A left click there: the press went to the hidden busy dialog's 42 children, a hidden tooltip's window's 8, the hidden trade's 41, then the bar's 8 in their vector's order: the housing, the compass and the day's clock (statics of the flags 0), `UI_TB_INVENTORY`, which the button's probe saw hold the press at (416, 722), and the four buttons after it.
- The bar's input answered 1, the manager took the event, and the inventory, the equipment and the statistics window showed; the release went the same way, the statistics window's 30 children offered it after the tooltip's window's, and the bar took it.
- The combos' page selected by `ui press` on its tab, `under` at (64, 452) named the tab sheet, the page and its first slot.
- A left click there: the press went to the busy dialog, the tooltip's window, the statistics window, the trade, the bar (not taken) and the inventory's 29 children; the page's probe saw it at (64, 452), the slot's probe the slot 0, and the manager took it; none of the page's backgrounds was offered it; the cursor then held the kind 4 and the id 512.
- The release, taken by none, went on after the inventory to the equipment's 16 children, then to the hidden overview map's 8, blacksmith's 71, cube's 41, master's 52, world map's 104 and stash's 40; every child of these windows offered it was a `cUI_Static2` of the flags 5.
- A second left click on the slot emptied the cursor.
- `under` at (704, 516) and at (784, 426) named the statistics window's background static at (656, 306), 256 × 256, over the equipment at (656, 388), 256 × 256; the statistics window's own rectangle was (656, 0), 256 × 388.
- A left click at (784, 426), on the helmet's slot (752, 394, 64 × 64): the press went to the busy dialog, the tooltip's window, the statistics window (not taken), the trade, the bar, the inventory and the equipment's 16 children; the equipment's probe saw (784, 426), the slot's probe the slot 0, and the manager took it.
- `wear` before the click: the slot 0 held the item 17 of the type 4007; after it the item 1370 of the same type, the cursor empty, and the slot showed its empty frame and its own tooltip.

The claims it bears: docs/re/window.md, "The interface's controls", "A press's way through the windows", "A press within a window" and "The windows' own controls".

## A press beside the menu over a game

**Seen** 2026-12-15 for #5338 under the driver (docs/03 §3.8): a new game of the Seraphim on bronze, the inventory opened and closed, then the menu over a game opened by Esc, its rectangle (380, 284), 264 × 200; a call's trace of `0x6BBA80` (the menu's input, its return) and a probe at `0x6BBB2E` (its left press's branch: the event's point and button) set only around one click.

- A left click at (100, 100): the probe saw (100, 100) and the button 0, and the menu's input returned 1 for the press and for the release, its only two calls.
- The menu stayed open.

The claims it bears: docs/re/window.md, "The windows' own controls".

## The busy dialog's buttons by its mode

**Seen** 2026-12-16 for #5340 under the driver (docs/03 §3.8): two runs of a new game of the Seraphim on bronze, the belt hidden ("The belt hidden by its setting" below); a probe at `0x721380` (the dialog's input: its `+0x154` and its flags `+0x10`), then one at `0x7210E0` (its buttons' click), each set only around its clicks; the driver's `under` read at each point.

- P showed the pause's dialog; `ui` listed its first button at (474, 424) and its second at (474, 400), both 76 × 37 and shown; the frame drew the line and the OK alone, centred, under it.
- At its presses the dialog's `+0x154` read 7 and its flags 5.
- A left click at (512, 410), inside the second button's place alone: `0x7210E0` was not reached and the game stayed paused; `under` named the dialog alone.
- A left click at (512, 440), on the first button: `0x7210E0` was reached and the game ran again; `under` named the dialog and its first button.
- Under the pause, `under` at (416, 722) named the dialog alone, and a left click there on the bar's `UI_TB_INVENTORY` opened no inventory.
- The menu over a game's Quit showed the dialog with its first button at (384, 424) and its second at (564, 424), 76 × 37 each; at its presses `+0x154` read 3.
- Under it `under` named the first button at (422, 442), the second at (602, 442), and the dialog alone at (512, 442), over the menu's Continue, and at (512, 300).
- A left click on the second button hid the dialog, its flags then 4, and the menu stayed.

The claims it bears: docs/re/window.md, "A press's way through the windows" and "The windows' own controls"; docs/re/menus.md, "The busy dialog".

## A hidden equipment slot

**Seen** 2026-12-16 for #5340 under the driver (docs/03 §3.8): a new game of the Seraphim on bronze, the inventory opened by `ui press` on `UI_TB_INVENTORY`; the flag 1 of the helmet's slot (the equipment's `+0x15C`) cleared by a second Frida session's write of its `+0x10`, from `0x4005` to `0x4004`, and set again after; a probe at `0x6B6B3F` (the equipment's slot that acts, `EDI`) set around one click.

- The frame drew nothing of the helmet's slot at (752, 394), the background there, and the other slots' frames; `ui` listed the equipment's other slots and not this one.
- `under` at (784, 426) named the equipment and the helmet's slot.
- `wear` before the click: the slot 0 held the item 17 of the type 4007.
- A left click at (784, 426): the probe saw the slot 0; after it the slot 0 held the item 1364 of the same type and the cursor was empty, as after a click on the slot shown ("A press at the bar, the combos' page and the equipment" above).

The claims it bears: docs/re/window.md, "The windows' own controls".

## The belt hidden by its setting

**Seen** 2026-12-16 for #5340 under the driver (docs/03 §3.8): two runs of a new game of the Seraphim on bronze, the first with the line `SHOWPOTIONS : 0` written into `Settings.cfg` before the start, the second with it back at 1; a probe at `0x6E1FC7` (the bar's input after its call of `0x81B280`, `EAX`) and one at `0x612FA0` (the engine's event `0x17`) set around one left click at (451, 683), on the first slot's potion (435, 667, 32 × 32).

- `SHOWPOTIONS : 0`: the frame drew neither the belt nor its clips; `ui` listed the ten buttons of the belt and its two clips as shown, at their places of the bar's table; at the click `AL` read 0 and `0x612FA0` was not reached.
- `SHOWPOTIONS : 1`: the frame drew the belt; at the click `AL` read 1 and `0x612FA0` was reached.

The claims it bears: docs/re/window.md, "The windows' own controls"; docs/re/interface.md, "Input (`0x6E1BC0`, `0x6DFD60`)".
