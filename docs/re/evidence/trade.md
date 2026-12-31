# The evidence of docs/re/trade.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## Merchant and purchase windows at 50,40 for a level 1 Seraphim

**Seen** 2026-10-31 for #1066 and #1617 in the running original under the driver (docs/03 §3.8, #448), with a level 1 Seraphim at the merchant of 50,40 (creature 1165, type 692, level 2).

- The merchant's window, its three pages and the purchase window opened and displayed.
- Text 1197 below the merchant's portrait stood at (540, 212).
- The three tabs (texts 1057, 1058 and 1059) stood in a row at the window's top.
- The purchase window drew 147 × 92 at (263, 114) for a price of 810.

The claims it bears: docs/re/trade.md, "The merchant's window (`cUI_Merchant`)" and "The purchase window (`cUI_Purchase`)".

## Item tints by gold on the merchant pages

**Seen** 2026-10-31 for #1066 and #1617 in the running original under the driver (docs/03 §3.8, #448), in the same level 1 Seraphim run at the merchant of 50,40 (creature 1165, type 692, level 2).

- With no gold, every item on the merchant pages was tinted yellow except the unusable red ones.
- With 5,000 gold, the items were tinted blue except a few armours priced above 5,000 gold.

The claims it bears: docs/re/trade.md, "The pages (`cUI_Merchandise`)".

## Merchant stock counts at 50,40 for a level 1 Seraphim

**Seen** 2026-10-31 for #1066 and #1617 in the running original under the driver (docs/03 §3.8, #448), at the merchant of 50,40 (creature 1165, type 692, level 2) for the Seraphim at level 1.

- The pages held about thirty weapons, eight armours and shields, and on the third page one jewel and seven potions.
- Most of the third page's tries found no ring, book or amulet of that level, and five such tries ended the fill.

The claims it bears: docs/re/trade.md, "The potions".

## Purchase window buttons and sound trace at 50,40

**Seen** 2026-11-21 for #2940 in the running original under the driver (docs/03 §3.8), at the merchant of 50,40.

- The merchant window's frame pieces (panel sides, top ornaments, foot bar and bars over the tabs) stood in the places computed by `0x6DC010`.
- The purchase window's buttons (Yes, No and Continue) drew as white words alone and lit yellow (`0xFFFFFF00`) under the pointer.
- A trace of the sounds while each button was pressed found no sound of the interface (docs/re/sound.md, "The interface"), only the world's.

The claims it bears: docs/re/trade.md, "The merchant's window (`cUI_Merchant`)" and "The purchase window (`cUI_Purchase`)".

## Merchant open, tab clicks, sound 7109 and page auto-sort at 50,40

**Seen** 2026-12-27 for #6979 in the running original under its driver (docs/03 §3.8, `--mute`).

- Setup: new Bronze game as a level 1 Seraphim teleported beside merchant 1297 (type 692, level 2) at 3255,2573 floor 1 (sector 50,40), with `gold 50000`.
  Traced `0x693510` (`playSFX`, `thiscall`, `ptr,int`), `0x6DAC40` (`cUI_Merchandise::onShow`, `thiscall`, `ptr,int`), `0x6DBB70` (`cUI_Merchant::onShow`, `thiscall`, `ptr,int`) and `0x5DB6B0` (`cInventoryEntry::autoSortItems`, `thiscall`, `ptr,int`).
- Clicking merchant 1297 to open `UI_WND_MERCHANT` (frame 10519) called `0x6DBB70(1)` once and played only the inventory's `[7112, 7000, 7000, 7112]`; neither `0x6DAC40`, `0x5DB6B0` nor sound 7109 ran.
- Clicking the Armors tab (208, 32, frame 10596), the Various tab (352, 32, frame 10654) and re-clicking the already-active Various tab (352, 32, frame 10713) each called `0x6DAC40(old, 0)` then `0x6DAC40(new, 1)`, called `0x5DB6B0(0)` on the shown page and played 7109 twice (`[7109, 7109]`).
- Right-clicking the top-left weapon on the Weapons page (16, 68) bought it and left an empty gap at column 0.
  Switching to Armors and back to Weapons called `0x5DB6B0(0)` and visibly compacted and re-sorted the Weapons grid.
- Closing the merchant window with key `I` (frame 10772) called `0x6DBB70(0)` alone, with no `0x6DAC40` call and no 7109.

The claims it bears: docs/re/trade.md, "The pages (`cUI_Merchandise`)".

## Purchase window Escape, P and Enter keys at 50,40

**Seen** 2026-12-27 for #6979 in the running original under its driver (docs/03 §3.8, `--mute`).

- Setup: same level 1 Seraphim beside merchant 1297 at 3255,2573 floor 1 (sector 50,40) with `UI_WND_MERCHANT` open.
- Kind 1 (Yes/No): at 4,048 gold, left-clicking the top-left weapon (16, 68) opened `UI_WND_PURCHASE` (kind 1).
  Pressing Escape left `UI_WND_PURCHASE`, `UI_WND_MERCHANT` and `UI_WND_INVENTORY` open, did not open `cUI_EscMenu`, and left state `game` (unpaused).
  Pressing P left state `game` (unpaused) and did not open `DEFAULT_BUSYDLG`.
  Pressing Enter confirmed Yes, closed `UI_WND_PURCHASE` and bought the item (4,048 to 2,264 gold, price 1,784).
- Kind 2 (Poor / OK-only): after `gold 0`, left-clicking a weapon (80, 68) opened `UI_WND_PURCHASE` (kind 2).
  Pressing Escape and P each did nothing (`UI_WND_PURCHASE` stayed open and state stayed `game`).
  Pressing Enter closed `UI_WND_PURCHASE`.

The claims it bears: docs/re/trade.md, "The purchase window (`cUI_Purchase`)".
