# The evidence of docs/re/menus.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## The difficulty's list: the modes and the levels offered

**Seen** 2026-12-08 for #4474 under the driver (docs/03 §3.8), its agent reading the choice of the hero (`cUI_Character`, the manager's field `+0x134`): its mode `+0x390`, its figure chosen `+0x1D6`, and its difficulty's combo box `+0x300`, the box's flags `+0x10`, its items of 40 bytes between `+0x78` and `+0x7C` and its level chosen `+0x84`.
In four starts of the original, the Ancaria campaign entered from the main menu by a click at 512,287 and a figure chosen by a click on it:

- Before a figure's click: the mode 0, the figure −1, the box hidden (its flags' bit 0 clear) and holding one level, bronze, chosen.
- After the click on the Dwarf's figure: the mode 1, the figure 3, the box shown with two levels, bronze and silver, bronze chosen.
- After the click on the Seraphim's figure, in another start: the mode 1, the figure 1, the box the same.
- Two new Seraphims, each from a fresh start, whose list the driver opened by the bar's right button and whose Silver it chose (the cursor on Silver's row until the box read it there, then a press) began their games on silver, the game's difficulty `0x182EE44` reading 1 (`state`); a new Seraphim left on bronze began on bronze.

The claims it bears: docs/re/fight.md, "What opens the levels".

## The difficulty's list: where its rows answer the cursor

**Seen** 2026-12-08 for #4474 under the driver (docs/03 §3.8): a new Seraphim chosen on the Ancaria campaign's choice, the list opened by a click at 594,624 on the bar's right button, then the cursor moved by the driver's `move` and the box's row under the cursor (`+0x144`) read 0.25 s after each move.

- Down the column 512: no row from 630 to 633, bronze (0) from 634 to 654, none at 655, silver (1) from 656 to 676, none from 677 to 698.
- Along the row 645: none to the column 447, bronze from 448 to 576, none from 577 to 581.
- Along the row 668, every 6 columns from 420: none to 444, silver from 450 to 576, none from 582 to 606.
- With the cursor at 512,668, Silver's word was pure yellow on a frame.

The claims it bears: docs/re/menus.md, "The choice of the hero".

## The difficulty's list: a press on Back takes the row found before it

**Seen** 2026-12-08 for #4474 under the driver (docs/03 §3.8), its agent reading the combo box as above:

- A new Dwarf chosen, the list opened by a click at 594,624, the cursor moved to 512,668, where the box read the row 1 and Silver's word was yellow; then a click on Back at 415,716, the driver's `click` posting the cursor's move there and the press at once.
  The list closed with silver chosen (`+0x84` 1), the bar showing Silver, and the choice stayed on the screen with Back lit under the cursor; a second click on Back, the list closed, went to the main menu.
- In another start, a new Seraphim chosen and the list open, the cursor moved to 100,100 and left there 0.5 s, the box reading no row (−1); a click there closed the list with bronze still chosen.

The claims it bears: docs/re/menus.md, "The choice of the hero".

## The choice's own controls listed and pressed

**Seen** 2026-12-08 for #4613 under the driver (docs/03 §3.8), its agent reading each control's name, class, flags and rectangle (`ui`) from the choice of the hero's fields and vector `+0x90` and its pedestals `+0x1B4 + 4 · slot`, the menu over a game's vector `+0x158`, and the busy dialog's buttons `+0x238` and `+0x17C`; the driver's clicks in the controls' middles.

- The Ancaria campaign's choice opened in the mode 0, the figure −1; a click in the middle of the pedestal 1 chose the figure 1, the Seraphim, and in another start of the pedestal 3 the figure 3, the Dwarf, the mode 1 each time.
- Import (`+0x3A0`), pressed at (512, 664), turned the mode to 7, the pedestals holding `save/`'s heroes: the slot 0 an exported hero where one was written, the slots 6 and 7 the installation's Dwarf and Daemon of level 29, the others of the level 0.
  A click in the middle of the pedestal 6 chose the figure 6, its box offering bronze and silver; Back (`+0x39C`) from there went to the mode 0, the figure still 6 and the box still shown with bronze and silver, bronze chosen; Back again went to the main menu.
  In another start a click in the middle of the pedestal 0, which held an exported hero, chose the figure 0.
- The menu over a game listed its five items from `+0x158`, each 264 × 32 from (380, 292), 36 rows apart; a press in the middle of `UI_ESC_EXPORT` showed the game's choice (the manager's `+0xD0`) in the mode 5, the figure −1 and Export (`+0x398`) without its flag 4.
- A click at (95, 480), the middle of the pedestal 0, which held a hero, chose it and set Export's flag 4; Export turned the mode to 6 and showed the busy dialog with its two buttons, both named `DEFAULT_BUTTON`, the first (`+0x238`) at (384, 424) and the second (`+0x17C`) at (564, 424), 76 × 37 each.
  Under the question the flags 1 of Import (`+0x3A0`) and of the name fields (`+0x3B8`, `+0x3BC`) were set while the frame showed none of them.
  A press in the first button's middle wrote `save/Hero00.pax` anew and turned the mode back to 5.
- The menu's Quit, then the first button of its question, left the game for the main menu.
- The rectangles listed are those of docs/re/menus.md's tables of the panel's controls and of the pedestals.

The claims it bears: docs/re/menus.md, "The choice's controls", "The menu over a game (Esc)" and "The busy dialog (`DEFAULT_BUSYDLG`)".

## An exported hero's wins and its import on niobium and on gold

**Seen** 2026-12-08 for #4614 under the driver (docs/03 §3.8): in a new game of the Ancaria campaign on bronze the driver added wins to the player's statistics record through the original's own `0x424CF0` (`0xAA5598`, its bytes `+0x5704 + d`), exported the hero through the menu over the game into the slot 0, went back to the main menu through the menu's Quit, and started a new game of the Ancaria campaign with Import and the slot 0's pedestal.

- A level-1 Seraphim, the record's platinum count 1: the export wrote `save/Hero00.pax`, whose summary's six bytes from `0xED` read 0, 0, 0, 1, 0, 0, and the pedestal 0 showed the same wins.
  Import's choice of it offered five levels, bronze to niobium; niobium chosen, the game began on niobium (the difficulty `0x182EE44` read 4), the hero of level 1 on the cell (3236, 2511), where a new Seraphim's game begins, under the first window of a new game with its OK and Skip Tutorial.
- In another start, a level-1 Dwarf, each of the five counts 1, exported over the slot 0 through the question's OK: the summary's bytes 1, 1, 1, 1, 1, 0.
  Import offered the same five levels; gold chosen, the game began on gold, and its first window's OK and the tutorial's first tip's No more Tips closed as a new game's do.

The claims it bears: docs/re/fight.md, "What opens the levels"; docs/re/underworld.md, "Import and Delete".

## The export's choice: the clock, Back and Esc

**Seen** 2026-12-08 for #4614 under the driver (docs/03 §3.8): a new Seraphim's game on bronze, the day's rate 30 (`day-speed 30`), the clock read by `state` and the game's timer's pause by the driver's screen (`paused` while it is set).

- Under the menu over the game the clock stood at 08:06 for 20 s, the timer paused.
- The menu's Export: the menu hidden, the choice in the mode 5, the timer not paused, the clock from 08:32 to 12:37 in about 20 s.
- Back (`+0x39C`), no pedestal chosen: the choice hidden, no window over the game, the timer not paused; Back after an export's write had done the same in an earlier start.
- Export again, then Esc: the menu over the game shown again, the timer paused.

The claims it bears: docs/re/underworld.md, "When the original writes one"; docs/re/menus.md, "The menu over a game (Esc)".

## The import's Back: the figure left lit and Start Game inert

**Seen** 2026-12-08 for #4727 under the driver (docs/03 §3.8), its agent reading the choice's mode, figure and controls with their flags (`call original/choice`) and taking frames of 1024 × 768.

- The Ancaria campaign's choice opened in the mode 0, the figure −1, every class's figure dark.
- Import (`+0x3A0`) turned the mode to 7, the slots 6 and 7 holding the installation's Dwarf and Daemon of level 29; a press in the middle of the pedestal 6 chose the figure 6, Start Game's flag 4 set, the box's flag 1 set with bronze and silver.
- Back (`+0x39C`) turned the mode to 0 with the figure 6: the pedestals held the classes again, the slot 6 the Dark Elf; Start Game's flag 4 clear; the box's flag 1 still set with its two levels, but the frame drew no box, the panel showing Import alone over Back and the greyed Start Game.
  Against the frame before the Import, the Dark Elf's figure stood lit, its colours shown, while the other seven stayed dark.
- The cursor on the Dark Elf's figure (805, 330): no description in the panel, Import still shown.
- A press in Start Game's middle (608, 716): the screen stayed the menu, the mode 0 and the figure 6, no game loading.
- A press in the middle of the pedestal 6: the mode 1, the figure 6, Start Game's flag 4 set; the frame showed the name's field with the class's name, the box on bronze, Import and Start Game lit.
- Back went to the main menu.

The claims it bears: docs/re/menus.md, "The choice of the hero"; docs/re/underworld.md, "Import and Delete".

## The choice's rule in the modes 0, 1, 5 and 7

**Seen** 2026-12-08 for #4729 under the driver (docs/03 §3.8), in the same start as "The import's Back: the figure left lit and Start Game inert" and in a game after it, its agent listing the choice's controls with their flags.

- `UI_FRAME_SEP` (`+0x3A8`) read as a `cUI_Frame` at (300, 683), 424 × 128, its flag 1 clear and its flag 4 set, in the modes 0, 1, 7 and 5 alike.
- The frames of the mode 0 (before and after the Import), the mode 1 (the Dark Elf chosen), the mode 7 (the Dwarf chosen) and the mode 5 (the menu over a game's Export, no pedestal chosen) each showed the rule across the panel over Back and Start Game, from the column 300 to 723, on the rows 683 to some 699.

The claims it bears: docs/re/menus.md, "The choice's controls".

## The choice's screen whole from its first frame

**Seen** 2026-12-13 for #5119 under the driver (docs/03 §3.8), the original at its main menu at 30 frames a second.

- The game's log, read from its start, told the choice of the hero (`cUI_Character`) made twice and its figures' heroes loaded at 5.07 s, as the program started and before the main menu showed.
- A script of the driver's calls pressed the left button at 512,287, the Ancaria campaign's entry, then asked for eight frames in a row.
- The log told the click handled at 61.762 s; the first frame asked for, the frame 1697, was taken at 61.876 s, 0.11 s later, and the others every 11 or 12 frames up to the frame 1779.
- Each of the eight frames showed the choice whole: its picture, the eight figures on their pedestals and the panel with its controls; none showed the main menu or a part of the choice missing.

The claims it bears: docs/re/menus.md, "The choice of the hero".

## The interface's lists of the main menu and the choice

**Seen** 2026-12-15 for #5322 under the driver (docs/03 §3.8), in its window of 1024 × 768.
The driver's `ui` gave each screen's shown windows and controls; in later starts a copy of its agent, kept outside the repository, also listed a shown window's hidden children and the controls it holds in its own object: each four bytes of the object read as a control's own table (a control embedded there) or as a pointer to a control (a field), and the main menu's vectors `+0x90`, `+0x158`, `+0x164` and `+0x170`.

- The main menu, nothing open: `ui` listed `UI_MAINMENU` (the manager's `+0x130`) at (0, 0) 1023 × 767 and its children alone, `UI_STATIC_SKY` at (0, 0) 1024 × 256 and twelve `UI_STATIC` of 256 × 256, four to a row from the top left.
- The copy found the fifteen labels in the page vectors, each a `cUI_StaticText64FX` of 256 × 30 from the column 384 with the flags `0x80605` and the window for its parent, the vector `+0x90` holding no other:
  - `+0x158`: `UI_LABEL_NEWGAME`, `_NEWADDON`, `_MULTIPLAYER`, `_OPTIONS`, `_LOADGAME`, `_EXTRAS` and `_QUIT`, their tops 270, 302, 334, 366, 398, 430 and 494;
  - `+0x164`: `UI_LABEL_MP_LAN`, `_MP_INET_CLOSED`, `_MP_INET_OPEN` and `_MP_BACK` at 302, 334, 366 and 430;
  - `+0x170`: `UI_LABEL_XTR_CREDITS`, `_XTR_INTRO`, `_XTR_INTRO_UW` and `_XTR_BACK` at 270, 302, 334 and 398, the installation's `Settings.cfg` setting neither extro.
- It found, embedded at `+0x18C`, a `cUI_Button2` named `DEFAULT_BUTTON` at (844, 704) 76 × 37, of the flags 5 and with no parent, and no other control in the object's first `0x400` bytes.
- The Ancaria campaign's choice, entered by a click at 512,287, the cursor then at 1000,20: `ui` listed `UI_CHARACTER` (the manager's `+0x134`) at (0, 0) 1024 × 768 and no main menu, in the mode 0 with the figure −1.
  Its controls came in this order: `UI_FRAME_TRANSITION`, `UI_FRAME_DESCRIPTION`, `UI_BTN_ACCEPT` greyed, `UI_BTN_BACK`, `UI_BTN_TOGGLE`, `UI_EDIT_NAME`, `UI_EDIT_NAME_RO`, `UI_BTN_HARDCORE`, `DEFAULT_BUTTON` (`UI_CHAR_RENAME`), the pedestals 0 to 7, then `UI_STATIC_00` to `_03`, `_10` to `_13` and `_20` to `_23`, 256 × 256 each from (0, 0), the rectangles of the rest as docs/re/menus.md's tables have them.
- The copy, in another start, listed in the vector's order also `UI_FRAME_SEP` (the flags 4) after `UI_FRAME_DESCRIPTION`, `UI_COMBOBOX_DIFFICULTY` (`0x404`) after `UI_EDIT_NAME_RO` and `UI_CHAR_ERASE_TOOLTIP` (4) after `UI_BTN_HARDCORE`, all three hidden; `UI_EDIT_NAME_RO` had the flags `0x800005`.
  It found two `cUI_Static2` named `STATIC` embedded at `+0x1E0` (the flags 5) and `+0x25C` (1), 0 × 0 at (0, 0) with no parent.
- `ui press UI_CHARACTER pedestal1` chose the Seraphim, the mode 1 and the figure 1; `ui` then listed the combo box at (448, 606) 128 × 37 (`+0x300`) after `UI_EDIT_NAME_RO`, and Start Game no longer greyed.

The claims it bears: docs/re/menus.md, "The main menu's controls" and "The choice's controls".

## The driver's list of the main menu's pages

**Seen** 2026-12-15 for #5327 under the driver (docs/03 §3.8), in its window of 1024 × 768, its `ui` reading the main menu's page `+0x154` and that page's vector.

- The main page: `ui` listed under `UI_MAINMENU` the seven labels of `+0x158`, `UI_LABEL_NEWGAME` to `UI_LABEL_QUIT`, 256 × 30 from the column 384 at the tops 270, 302, 334, 366, 398, 430 and 494, then `UI_STATIC_SKY` and the twelve `UI_STATIC`; no Cancel.
- `ui press UI_MAINMENU UI_LABEL_MULTIPLAYER`, a click at 512,349, showed the Multiplayer's page in the frame; `ui` then listed the four labels of `+0x164` at the tops 302, 334, 366 and 430, then the children, and none of the main page's labels.
- `UI_LABEL_MP_BACK` (512,445) brought the main page's list back, and `UI_LABEL_EXTRAS` (512,445) the Extras' page, whose list was the four labels of `+0x170` at 270, 302, 334 and 398.
- `UI_LABEL_XTR_CREDITS` (512,285) started the credits; `ui` listed of the window's own the Cancel alone, `DEFAULT_BUTTON` as `cancel` at `+0x18C`, (844, 704) 76 × 37, then the children.
- `ui press UI_MAINMENU cancel` (882,722) brought the Extras' list back, and their `UI_LABEL_XTR_BACK` (512,413) the main page's.
- `ui press UI_MAINMENU UI_LABEL_NEWGAME` (512,285) showed the choice of the hero: `ui` listed `UI_CHARACTER` (`+0x134`) in the mode 0 with the figure −1, and no main menu.

The claims it bears: docs/re/menus.md, "The main menu's controls".

## The portal dialog in Ancaria and the Underworld

**Seen** 2026-12-25 for #6362 under the driver (`--mute`, docs/03 §3.8) in a 1024 × 768 window, in the Ancaria Seraphim and Underworld Dwarf runs of `docs/re/evidence/netscript.md`, "Quick-travel portals in Ancaria and the Underworld", with `playSFX` (`0x693510`) traced.

- Stepping onto Bellevue's trigger `(3355, 2457)` with only bit 0 unlocked opened `DEFAULT_BUSYDLG` (mode 5) over the fullscreen dim backdrop: `UI_PORTAL_TITLE` in light yellow above a horizontal `UI_STATIC_TEXTBAR` rule, row 0 in white, rows 1–12 in dim grey, and a single centred Cancel button at the bottom.
- Behind the dim backdrop the world kept running unpaused (the clock advanced from 08:09:39 while the dialog stayed open, and NPCs animated).
- Pressing Enter left the dialog open; pressing Escape closed it cleanly; clicking Cancel played `7000` (`UI_CLICK01`) and closed it.
- With bits 0 and 1 unlocked in mode 5, hovering row 0 at `(512, 205)` lit row 0 yellow (`0xFFFFFF80`) while row 1 stayed white and rows 2–12 stayed dim grey; clicking `(512, 188)` did nothing (above row 0's `y = 190..216` band), whereas clicking `(512, 205)` and `(512, 232)` fired `EE_USEPORTAL` for ids 0 and 1 with zero `7000` click sound.
- In Underworld mode 6 with bits 14 and 15 unlocked, the same 320 × 504 panel showed `UI_PORTAL_TITLE`, rows 0–6 (row 0 lit yellow under hover at `(512, 205)`, row 1 white, rows 2–6 dim grey), then six empty rows of dark fill above Cancel.

The claims it bears: docs/re/menus.md, "Portal selection (modes 5 and 6)".

## Escape on the main menu asks to quit

**Seen** 2026-11-22 for #3418: Escape on the main menu showed the darkened screen, the dialog's box with a question in white and OK and Cancel under it; Cancel hid it and left the menu as it was, and Escape again asked again.

The claims it bears: docs/re/menus.md, "The main menu".

## The difficulty's list: Import dimmed beneath the box

Import is drawn whole beneath the list, its button and its word dimmed by the box as its blend gives: the word's white (255) shows at 101 and its yellow under the cursor (255, 255, 128) at (101, 101, 61), the button's middle within 3 levels of the blend, while the list's own words stand at their full colour over the box (**seen** 2026-11-30, the pixels measured against the frame with the list closed).

The claims it bears: docs/re/menus.md, "The choice of the hero".

## The difficulty's list: clicks over Import and Back close the list alone

So a click on the row of Silver over Import chooses Silver and does not press Import; a click on Import's foot under the box (the row 682), which presses Import while the list is closed, only closes the list; a click on Back only closes it (**seen** 2026-11-30).

The claims it bears: docs/re/menus.md, "The choice of the hero".

## The menus' water drops and screens

Read 2026-10-26 in the code (#1127) and seen with the driver of #448: 109 drops traced, the frames of the three screens.

The claims it bears: docs/re/menus.md, "The water".

## The menus' sounds and drops over five minutes

Read 2026-10-26 in the code (#1128) and in the original's traces of `playSFX` (`0x693510`) and the drops, about five minutes over the three screens.

The claims it bears: docs/re/menus.md, "The sound".

## The menu over a game at the Seraphim's start

Seen 2026-10-29 with the driver of #448 (#1410: the Seraphim's new game, its window's controls listed by `ui`, the cursor moved over each item) and read in the code where marked.

The claims it bears: docs/re/menus.md, "The menu over a game (Esc)".

## The busy dialog at the Seraphim's smith of 50,44

Read 2026-11-01 (#1687), **confirmed** by code unless marked otherwise, and **seen** with the driver of #448 at the Seraphim's smith of 50,44.

The claims it bears: docs/re/menus.md, "The busy dialog (`DEFAULT_BUSYDLG`)".

## The pause dialog on P

**Seen**: P shows the screen darkened, the box and frame of the quit's question, the line in white about the row 367 and an OK alone under it, centred at x 512 about the row 440; Esc does nothing under it; the OK and P again go on.

The claims it bears: docs/re/menus.md, "The busy dialog (`DEFAULT_BUSYDLG`)".

## The saves' window from the main menu and in a game

Read 2026-11-04 for #1990 in the code (**confirmed** unless marked) and seen with the driver of #448: the main menu's Load Game, the menu over a game's Save Game and the key S, saves made, overwritten, loaded and erased through it (docs/re/saves.md for the files and the picture).

The claims it bears: docs/re/menus.md, "The saves' window (`UI_WND_SAVEGAME`)".

## The saves' list skips GAME00.PAK

**Seen**: with `GAME00.PAK` (the quick save) and `GAME01.PAK` to `GAME46.PAK` in `save/`, the row 13 of the list counted from 0 loaded the slot 14 and the row 12 the slot 13.

The claims it bears: docs/re/menus.md, "The saves' window (`UI_WND_SAVEGAME`)".

## The options window opened from the main menu

Read 2026-11-08 for #1096 in the code, with a frame of the running original's window (opened from the main menu) to check places by sight.

The claims it bears: docs/re/menus.md, "The options window (`UI_WND_OPTIONS`, `cUI_Options`)".

## Holding the plus button on an options slider

**seen**: a trace of `0x752A60` while "+" was held gave the four sliders a press at each of the frames that the button stayed down, one after the input's own, and a click held for one frame moved the volume two positions, for two frames three;

The claims it bears: docs/re/menus.md, "How the controls work".

## Options OK and Cancel button words measured on a frame

**Measured** 2026-11-29 (#3987): the frame's top line on the row 646 and its foot's lines on 671 and 673; the words' capitals from the row 654 (an antialiased row, the first full one 655) and their feet on 667, Cancel over the columns 626 to 675 and OK over 839 to 864, each centred on its button within half a pixel.

The claims it bears: docs/re/menus.md, "The panels, the background and the buttons' looks".

## The buttons' words measured in the saves' and options windows

Read 2026-11-29 for #3987 in the code (**confirmed**) and measured on the original's frames at 1,024 × 768 under the driver of #448: the main menu's Load Game (the saves' window, its first save selected) and its Options.

The claims it bears: docs/re/menus.md, "The buttons' words (`cUI_Button2`)".

## The saves' window buttons' words measured on a frame

**Measured**: Load (y 288) its `d` from the row 294, its `L` from 295, its `o` and `a` from 300, its feet on 308; Delete (416) its `D` and `l` from 423, its lower case from 428, its feet on 436; Back (672) its `k` from 678, its `B` from 679, its lower case from 684, its feet on 692.

The claims it bears: docs/re/menus.md, "The buttons' words (`cUI_Button2`)".

## Statue power-up kneel with PICKUPANIM off

**Seen** 2026-11-22 for #3418: with `PICKUPANIM` turned off by the options window's tick and OK, the Seraphim's statue's dialogue `Powerup0` and its link `statue_ok` pressed played her slot 172 at once, its blend 0.25, once, at the rate 2.772, under the power-up's glow.

The claims it bears: docs/re/menus.md, "What the settings change in play".

## Credits' Cancel plays UI_CLICK01 on page 3 and off-page

**Seen** 2026-12-27 for #6870 under the driver (`--mute`, docs/03 §3.8) in a 1024 × 768 window on the main menu, with `playSFX` (`0x693510`, `thiscall`, 9 args) traced.

- Clicking `UI_LABEL_EXTRAS` at `(512, 445)` switched to Extras (page 2) with zero `7000` calls (only background ambience `16122` and water drop `7016` on the audio thread).
- Clicking the undrawn Cancel rectangle `(882, 722)` while on Extras (page 2) logged `playSFX(7000)` on the UI thread at frame 1632 while staying on page 2.
- Clicking `UI_LABEL_XTR_CREDITS` at `(512, 285)` opened Credits (page 3) with zero `7000` calls; `ui` listed `DEFAULT_BUTTON (cancel)` at `844,704 76x37 +0x18c`.
- Clicking `cancel` at `(882, 722)` on page 3 logged `playSFX(7000)` on the UI thread at frame 1681 and returned `UI_MAINMENU` to Extras (page 2).

The claims it bears: docs/re/menus.md, "The main menu's controls", "The credits", "The sound"; docs/re/sound.md, "The interface".

## UI_EDIT_NAME focus loss, 63-character cap, and class re-click/double-click

**Seen** 2026-12-27 for #6870 under the driver (`--mute`, docs/03 §3.8) in a 1024 × 768 window on Ancaria's choice screen (`UI_CHARACTER`, mode 0 → 1).

- Clicking `pedestal0` (Gladiator, `(95, 480)`) entered mode 1 and focused `UI_EDIT_NAME`; typing `XYZ` appended to the default name (`GladiatorXYZ`, Bronze).
- Opening `UI_COMBOBOX_DIFFICULTY` at `(590, 624)`, moving to Silver at `(512, 666)`, and clicking chose Silver and closed the list; the `_` caret disappeared and typing `QQQ` left `GladiatorXYZ` unchanged.
- Clicking inside `UI_EDIT_NAME` at `(512, 586)` restored focus, and typing `Z` produced `GladiatorXYZZ`.
- Clearing the field with 25 Backspaces and typing the 70-character string `A123456789B123456789C123456789D123456789E123456789F123456789G123456789` scrolled the box horizontally and stored exactly 63 characters (the visible right tail read `56789E123456789F123456789G12`, dropping characters 64–70); 62 Backspaces then left the single character `A_`.
- Clearing the field, typing `CustomOne` (with Silver chosen), and single-clicking the already-chosen `pedestal0` reset the name field to `Gladiator_` (restoring the caret) and reset the difficulty bar to `Bronze`.
- Clicking `(512, 586)`, clearing, typing `CustomTwo`, selecting `Silver` again, and double-clicking `pedestal0` (`click 95 480 --double`, sending `WM_LBUTTONDBLCLK`) launched an Ancaria Gladiator game on `bronze` (`state` reported `difficulty bronze`).
  Its character statistics header (`UI_WND_STATS_CHAR` after closing the opening tooltips and pressing `C`) showed `Gladiator` rather than `CustomTwo`.

The claims it bears: docs/re/menus.md, "The choice of the hero", "The choice's controls".

## Portal row boundaries confirm font 3 height 25 and pitch 29

**Seen** 2026-12-27 for #6870 under the driver (`--mute`, docs/03 §3.8) in a 1024 × 768 window, in an Ancaria Gladiator new game (`god on`) after unlocking Bellevue (`(3355, 2457)`, bit 0) and stepping onto Porto Vallum's trigger (`(2642, 3057)`, bit 1) to open `DEFAULT_BUSYDLG` in mode 5 with rows 0 and 1 unlocked.

- Sweeping hover at `x = 620` across `y = 187..190, 213..220, 242..246` and counting lit yellow vs white pixels in rows 0 and 1 gave:
  - row 0 unlit white at `y = 187, 188`, lit yellow (`307`–`308` yellow px, `0` white) at `y = 189, 190, 213, 214`, and unlit white again at `y = 215, 216, 217`;
  - row 1 unlit white at `y = 215, 216, 217`, lit yellow (`440`–`441` yellow px, `0` white) at `y = 218, 219, 220, 242, 243`, and unlit white again at `y = 244, 245, 246`.
- Clicking the inter-row gap `(620, 215)` left `DEFAULT_BUSYDLG` open.
- Clicking row 0's top edge `(620, 189)` closed `DEFAULT_BUSYDLG` and teleported the hero to Bellevue `(3357, 2459)`.
- Both boundaries (`160 + (H + 4) = 189`, `189 + H = 214`, `218 − 189 = H + 4 = 29`) uniquely confirm `H = 25`.

The claims it bears: docs/re/menus.md, "Portal selection (modes 5 and 6)".

## cUI_Button2 hover rectangle is shifted downward relative to click hit-test

**Seen** 2026-12-27 for #6870 under the driver (`--mute`, docs/03 §3.8) in a 1024 × 768 window on `UI_WND_OPTIONS` (opened from the main menu) and `UI_CHARACTER` (Ancaria New Game), with `playSFX` (`0x693510`) traced.

- On Options' Cancel (`(604, 644) 95 × 37`, `dy = −3`, font 1 `H = 20`, giving `T = 649` and hover `[649, 686]`):
  - moving to `(650, y)` showed unlit white text at `y = 643, 644, 646, 648`, lit yellow text (`(201, 201, 109)`) at `y = 649, 650, 681, 682, 684, 686`, and unlit white text again at `y = 687`;
  - clicking `(650, 684)` (lit yellow, below click bottom `681`) kept `UI_WND_OPTIONS` open with zero `playSFX(7000)`;
  - clicking `(650, 646)` (unlit white, inside click `[644, 681]`) logged `playSFX(7000)` at frame 2030 and closed `UI_WND_OPTIONS`.
- On Ancaria choice's `UI_BTN_BACK` (`(368, 698) 96 × 37`, `dy = −4`, giving `T = 702` and hover `[702, 739]`):
  - moving to `(460, y)` showed unlit white text (`147` white px, `0` yellow) at `y = 697, 698, 701`, lit yellow text (`148` yellow px, `0` white) at `y = 702, 735, 736, 738, 739`, and unlit white text (`147` white px, `0` yellow) at `y = 740`;
  - clicking `(460, 738)` (lit yellow, below click bottom `735`) kept `UI_CHARACTER` open.

The claims it bears: docs/re/menus.md, "The buttons' words (`cUI_Button2`)"; docs/re/window.md, "A press within a window".
