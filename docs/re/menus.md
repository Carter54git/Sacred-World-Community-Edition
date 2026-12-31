# The menus: the main menu, its submenus and the choice of the hero

Status: **confirmed** by code or **seen** where marked per section, in the GOG `Sacred.exe` 2.28 1024 × 768 window; **hypothesis** and **estimate** as marked.
Implemented in `opensacred-game` (`busy_dialog`, `choice`, `credits`, `esc_menu`, `follow_foe`, `menu`, `menu_sound`, `options`, `portals`, `ripples`, `saves_window`) and `opensacred-rules` (`portals`) (generated from the code's citations of this note).

All places are pixels of the 1024 × 768 window.
The interface's classes are `cUI_MainMenu` (the main menu and its submenus), `cUI_Character` (the choice of the hero) and `cUI_Manager`, which loads their textures (the names of their RTTI and logs).
Each screen's textures come in two sets, the Underworld's (`gui_uw_*`, `ui_uw_*`) and the first game's (`gui_*`, `ui_*`), which `cUI_Manager` names in pairs; the GOG release, with the Underworld, shows the Underworld's set, and `texture.pak` lacks the first game's main menu (`gui_option1` to `12`).

## The main menu

The background is a picture of 1024 × 768 made of 12 textures of 256 × 256, `gui_uw_option1` to `gui_uw_option12`, four to a row from the top left: a stone portal in a mossy cave over water, its round doorway dark red with a red emblem.
The water at the bottom moves: drops fall into it and rings spread over its bed and the portal's reflection ("The water" below).
The version, `2.28 ASE`, stands small at the bottom right corner.

The items are a column of 256 × 30 control labels centred on the column 512 (`x = 384`, `top = 238 + 32 · row`, `0x713670`, "The main menu's controls" below), their rows 32 pixels apart.
The table's ink centres are the rendered letters' visual ink centres, 2 pixels below the control centres (285 to 509):

| Ink centre (control top) | Item | Text | Its label ("The main menu's controls" below) |
|---|---|---|---|
| 287 (270) | Ancaria Campaign | `UI_MAINMENU_CAMPAIGN_SACRED` | `UI_LABEL_NEWGAME` |
| 319 (302) | Underworld Campaign | `UI_MAINMENU_CAMPAIGN_ADDON` | `UI_LABEL_NEWADDON` |
| 351 (334) | Multiplayer | `res:1042` | `UI_LABEL_MULTIPLAYER` |
| 383 (366) | Options | `res:1043` | `UI_LABEL_OPTIONS` |
| 415 (398) | Load Game | `res:1045` | `UI_LABEL_LOADGAME` |
| 447 (430) | Extras | `res:1044` | `UI_LABEL_EXTRAS` |
| 511 (494) | Quit | `res:1046` | `UI_LABEL_QUIT` |

The row of ink centre 479 (control top 462) stays empty.
The text keys are the names whose hash is the string's id in `global.res` (docs/02 §8); `res:N` is the number's hash.

The items are written in Carolingia (`font/CAROLING.TTF`) about 29 pixels high: "Ancaria Campaign" spans the columns 395 to 628, as the font draws it at 29 pixels within a pixel.
Their letters are gold, light yellow at their tops (`(245, 192, 71)`) darkening to brown at their feet (`(138, 98, 30)`), with a dark outline.
The item under the cursor is lit: its letters near white (`(255, 255, 255)` to `(255, 247, 197)`), and a soft pale glow, a rectangle blurred at its edges, stands behind the word.
As a menu replaces another, its items fade in over a fraction of a second (two frames a second apart differ in the items alone after a change).

What each item does:

- Ancaria Campaign: the choice of the hero (below).
- Underworld Campaign: the Underworld's choice of the hero (below).
- Multiplayer: a submenu of Local Network (`UI_MAIN_LAN2`), Closed Internet (`UI_MAIN_INET_CLOSED`), Open Internet (`UI_NET_OPENNET`) and, after an empty row, Back, their control tops at 302, 334, 366 and 430 ("The main menu's controls" below; letter ink tops at 309, 341, 372 and 437).
- Options: the options window ("The options window" below).
- Load Game: the list of the saves ("The saves' window" below).
- Extras: a submenu of Credits (`UI_MAIN_CREDITS`), Intro (`UI_MAIN_INTRO`), Underworld Intro (`UI_MAIN_INTRO_UW`) and, after an empty row, Back, their control tops at 270, 302, 334 and 398 ("The main menu's controls" below; letter ink tops at 276, 309, 340 and 405).
  The keys `UI_MAIN_EXTRO` and `UI_MAIN_EXTRO_UW` name the two campaigns' last movies, which this installation's Extras did not show: the menu adds each where `Settings.cfg`'s `SHOWEXTRO` or `SHOWEXTRO_UW` is set, which the extro's own play sets, each after its campaign's intro (docs/re/movies.md).
  Each movie's row plays it.
- Quit: the game closes at once, asking nothing (**seen**: `cCommand_exitGame()::execute() WM_CLOSE` runs within the click's frame and the game ends).

Escape on the main menu asks instead (`cUI_MainMenu`'s handler `0x712410`, the 14th entry of its table `0x897004`; **confirmed** by code, **seen** in docs/re/evidence/menus.md, "Escape on the main menu asks to quit"):

- With the menu's page `+0x154` at 3 it goes back to 2 with the sound event `(14, 1)`, and at 2 back to the main menu, 0 (**confirmed**).
  `0x712410` calls the movie player's `0x6A1FB0` (`0x17E9FC8 +4`, incremented by `playVideo` `0x6A0EA0` at `0x6A146E`–`0x6A1479` whenever a movie is skipped early) and returns early while `+4` stays non-zero after `WindowProc` (`0x812F9A`) and `0x712410` (`0x71243E`) each decrement it by 1 (**confirmed**).
- On the main menu the busy dialog asks one of eight questions at random, `UI_BUSY_REALLY_QUIT1` to `8` (`⌊rand()/32767 · 7 + 1⌋`, the 8 for the largest roll alone, `0x71248D`), in its mode 3, OK closing the window (the reaction 5) and Cancel doing nothing (the reaction 0).
- **Seen**: docs/re/evidence/menus.md, "Escape on the main menu asks to quit".

`cUI_MainMenu` has no initial click-ignore delay or fade-in block (`0x7125B0`, `0x754D30`): `cUI_Manager_receiveEvent` (`0x757840`, `0x75785E`) drops all UI events only for the first two rendered frames of the process while `u16 [0x9EC530]` (initialized to `2`) counts down to `0` in `cUI_Manager_render` (`0x758EF1`–`0x758EFA`) (**confirmed**).

### The main menu's controls

The status of this part: **confirmed** by code (the layout `0x713670`, the input `0x7125B0`) and **seen**, its rectangles and flags read in the running original (docs/re/evidence/menus.md, "The interface's lists of the main menu and the choice").

- The main menu is the window `UI_MAINMENU` (`cUI_MainMenu`), the manager's `+0x130`, at (0, 0) 1023 × 767.
- Its children (`+0x78`) are its picture's alone: `UI_STATIC_SKY` at (0, 0) 1024 × 256, then twelve `UI_STATIC` of 256 × 256, four to a row from the top left.
- The items are labels (`cUI_StaticText64FX`), none of them a child: the layout puts each into the window's vector `+0x90` and into its page's vector, which the window keeps apart from its children.
- The window's input hands a press first to its children, then to the credits' Cancel, then to the labels of its page (`+0x154`): the page 0's vector at `+0x158`, the page 1's (Multiplayer) at `+0x164`, the page 2's (Extras) at `+0x170`.
- Every label keeps its flag 1, shown, on every page: all fifteen read the flags `0x80605` on the main page, so the flag does not tell which page shows.
- A label is 256 × 30 from the column 384, its top at `238 + 32 · row`; 188 in place of 238 where `0x81F5E0` answers yes, which also takes the first game's water textures (`0x711EE0`; that answer not read).
- The input sets the Underworld campaign's flag `0x182EE48` to 1 before it hands the press to `UI_LABEL_NEWADDON` and to 0 before `UI_LABEL_NEWGAME`, so the label that takes the press leaves the campaign chosen.
- The credits' Cancel is a `cUI_Button2` embedded in the window at `+0x18C` (`0x711A65`–`0x711A70`, constructed by `0x72A8F0` with click sound `UI_CLICK01` `7000` at `+0x18`), named `DEFAULT_BUTTON`, at (844, 704) 76 × 37 with no parent and text offset `(0, −3)` (`0x715DFA`–`0x715EDB`, `0x715ED3` passes 0 for `dx`) (**confirmed**).
  It stays flagged 5 (shown and takes input) on every page, and `cUI_MainMenu`'s input (`0x7125B0`, at `0x712705`–`0x71275F`) dispatches every event to `+0x18C`'s virtual input slot (`+0x10`, `cUI_Button2::0x72B560`) unconditionally before testing `+0x154 == 3` (**confirmed**).
  A left press inside `(844..=920, 704..=741)` therefore plays `UI_CLICK01` (`7000`) on every main-menu page, while closing the credits (posting `(14, 1, 0)` and switching `+0x154` to 2) on page 3 alone (**confirmed**; **seen**, docs/re/evidence/menus.md, "Credits' Cancel plays UI_CLICK01 on page 3 and off-page").
- **Seen**: page 0 holds its seven labels, Multiplayer its four, Extras its four and Credits the Cancel button; a press at the middle of `UI_LABEL_NEWGAME` showed the choice of the hero, and one at Cancel brought Extras back (docs/re/evidence/menus.md, "The driver's list of the main menu's pages").
- No control holds the version's text: none of the window's children, vectors or embedded controls is it.

| Page | Label | Row | Top |
|---|---|---|---|
| 0 | `UI_LABEL_NEWGAME` to `UI_LABEL_EXTRAS`, the six of the table above | 1 to 6 | 270 to 430 |
| 0 | `UI_LABEL_QUIT` | 8 | 494 |
| 1 | `UI_LABEL_MP_LAN` | 2 | 302 |
| 1 | `UI_LABEL_MP_INET_CLOSED` | 3 | 334 |
| 1 | `UI_LABEL_MP_INET_OPEN` | 4 | 366 |
| 1 | `UI_LABEL_MP_BACK` | 6 | 430 |
| 2 | `UI_LABEL_XTR_CREDITS` | 1 | 270 |
| 2 | `UI_LABEL_XTR_INTRO` | 2 | 302 |
| 2 | `UI_LABEL_XTR_EXTRO`, where `0x81A970` answers yes (`SHOWEXTRO`) | the next | none seen |
| 2 | `UI_LABEL_XTR_INTRO_UW` | the next | 334 seen |
| 2 | `UI_LABEL_XTR_EXTRO_UW`, where `0x81ABC0` answers yes (`SHOWEXTRO_UW`) | the next | none seen |
| 2 | `UI_LABEL_XTR_BACK` | two after the last | 398 seen |

## The credits

Status: **confirmed** by code, **seen** where marked.
The Extras' Credits put the main menu into its state 3 (`cUI_MainMenu +0x154`, `0x7125B0`, `0x711DA0`): its picture and water stay, its items are not drawn, and the lines of `credits2.txt` climb over the picture from the screen's foot.
- The file (`0x715F10`): its words read in turn, `//` taking the rest of its line away (the file's comments, and the notes after some keys); `TYPE = KEY` makes a heading of the text `KEY` names, `SUB = KEY` a name, `NEWLINE` an empty line, and any other word is passed over.
  The file's keys name the game's texts (`global.res`, docs/02 §8): 497 lines, four of whose keys have no text, which their lines show empty (the text's lookup answers none, `0x7128D0`).
- The lines (`0x7128D0`): in the font 3, each centred across the screen, a heading white (-1) and a name `0xFFFFFF80`, one under the other at the font's height of `A`, 25 pixels.
  Their top starts at 768 as the screen shows (`+0x17C`) and climbs by the frame's seconds times 50, 50 pixels a second (seen: the title's line from 612 to 232 in about seven seconds and a half).
  The lines are drawn over the picture and its water.
- The end: once the top is above minus the lines' height and four lines' more, 25 times the count and 4, the menu goes back to the Extras (its state 2), about 266 seconds after the start.
- The Cancel button at the bottom right (`+0x18C`, made at `0x715DFA`): the images 280 to 282, its middle's corner at (844, 704), image 281's width twice wide and its height high, its word `UI_CANCEL` white, `0xFFFFFF80` under the cursor; a click brings the Extras back at once, as Esc does (seen, the Credits then the first of the Extras' items).
- The sound: the show posts the sound event `(14, 1, 1)` and each end `(14, 1, 0)`, which the sound manager's handler passes over (`0x67A7A0`: its kind 14 acts on the sub-kind 2 alone), so the menus' music plays on and no music of the credits is in the manifest (**confirmed**).
  Clicking the credits' Cancel plays `UI_CLICK01` (`7000`) through `cUI_Button2`'s input (`0x712705`, `0x72B560`), whereas closing by Esc or the scroll's end plays no click (**confirmed**; **seen**, docs/re/evidence/menus.md, "Credits' Cancel plays UI_CLICK01 on page 3 and off-page").

## The choice of the hero

The Ancaria Campaign shows a picture of 1024 × 768 of 12 textures, `gui_uw_char_01` to `gui_uw_char_12`, four to a row: a canyon with a waterfall at its far end, light falling from the top left, mist over water, and eight stone pedestals in it.
Its water is the first game's `ui_char_center` and `ui_char_ref` ("The water" below): no code names `ui_uw_char_center` or `ui_uw_char_ref`, and the latter is transparent throughout (**confirmed**).
The mist is painted into the picture, half transparent over the moving water.
The screen shows whole, its picture, figures and items together, from its first frame: the choice (`cUI_Character`) and its figures' heroes are made at the game's start, before the main menu shows, so that the campaign's entry loads nothing.
**Seen**: the first frame taken after the click's handling, 0.11 s after it, showed the choice whole, as did the seven after it (docs/re/evidence/menus.md, "The choice's screen whole from its first frame").

On the pedestals stand the eight classes, as 3D figures that move as they idle, left to right (with a point on each figure):

| Class | Point |
|---|---|
| Gladiator | 95, 480 |
| Seraphim | 215, 380 |
| Daemon | 365, 380 |
| Dwarf | 530, 430 |
| Wood Elf | 620, 330 |
| Battle Mage | 735, 400 |
| Dark Elf | 805, 330 |
| Vampiress | 890, 480 |

The figures stand dark, all but shapes; the one under the cursor and the one chosen are lit in their colours.
They stand where a table compiled into the client puts them, under a camera of their own, and wear its showcase, not their templates' items: the Daemon a sword and shield of her own, the Seraphim her wings, armour and hair, among them (docs/re/equipment.md, "The choice of the hero's figures").
A figure is lit while the cursor is in its window of that table, and chosen by a click.

Under the figures, a panel's ink spans the columns 285 to 738 and the rows 541 to 752: a dark fill and a silver frame of the interface's images, each drawn a texel to a pixel unless stretched (**confirmed** in the code and against the frames).
- The fill is black at an alpha of 159 (`0x9F`) over the columns 300 to 723 and the rows 563 to 730.
- The frame stands about the box of the columns 320 to 703 and the rows 583 to 710, outside it, drawn in this order: the halves of a crest at the middle of its top and of its foot (the interface's images 314 to 317), its corners (318 to 321), twelve edges along its top (311) and its foot (313, from 12 rows under the box), and four sides down each side, the left ones (310) as wide as the corners, the right ones (312) from 15 columns out of the box.
  The edges are drawn over the crest.
- A rule crosses the panel over the buttons, on the rows 683 to 699 from the column 300: its left end (296), twelve middles (294) and its right end (297) last, over the last middle.
- The interface's table keeps an image's corners as floats, and one whose right stands left of its left, or whose bottom above its top, draws its texels turned about: eight of the frame's images are, the right side, the foot's edge, three of the crest's halves and three corners.
- A button is the image 281 stretched over its rectangle, 37 rows tall, with its ends outside it, 280 at its left (45 columns) and 282 at its right (46): Back over the columns 368 to 463 and Start Game over 560 to 655 from the row 698, Import over 448 to 575 from the row 646.
- The name's field is the image 333 of `gui_main_13` stretched over the columns 380 to 643 and the rows 575 to 598, an emblem at its left (331, 31 columns) and its end at its right (334) as wide as the middle, both squeezed into its 24 rows (the edit control at `0x7382F0`).
- The difficulty's bar is a button's middle (281) over the columns 448 to 575 and the rows 606 to 642, its two round buttons whose arrows point down at its ends, two images, 324 at the left and 325 at the right, neither turned.
- The panel's words are of AntiquaSSK (`antqs__.ttf`), the font table's size 13, which GDI makes 17 pixels to the em, hinted and smoothed, their alpha cut to 16 levels; a line is 20 pixels, the letters' foot 18 rows (`T + 18`) under a line's top (`0x64E1D0`; "The buttons' words (`cUI_Button2`)" below).
  Each letter's cell is the font's hinted advance at 17 pixels (`hdmx`) and 2 more, a word's letters a pixel closer, which leaves them a pixel further apart than the font's own advances (`cFontTTF2` never populates its kerning vector, so no `kern` pair applies; docs/re/interface.md, "The fonts' pen and the kerning (`cFontTTF2`)"); a space is 5 pixels, and spaces in a row are one.
- Back's and Start Game's words stand on the row 720 and Import's on 668 (their letters' last row), centred on their middles, white, (255, 255, 128) under the cursor and (127, 127, 127) greyed out; the name from the column 385 on the row 591, its caret an underscore shown 0.3 s and hidden 0.3 s; the difficulty centred on the column 512 on the row 627.

At the panel's foot are Back and Start Game (`res:1029`), the latter greyed until a hero is chosen.
Above them the panel holds, before a choice, Import alone (`UI_IMPORT`).
After a choice, it also holds the hero's name in its field, starting as the class's own name with the cursor after it (`UI_DEFAULT_SERAPHIM`, `UI_DEFAULT_GLADIATOR`, `UI_DEFAULT_KAMPFMAGIER`, `UI_DEFAULT_DUNKELELF`, `UI_DEFAULT_WALDELFIN`, `UI_DEFAULT_VAMPIRIN`, `UI_DEFAULT_ZWERG`, `UI_DEFAULT_DAEMONIN`).
It also holds the difficulty on its bar, Bronze first (`UI_DIFFICULTY_BRONZE`, `_SILVER`, `_GOLD`, `_PLATINUM`, `_NIOB`), offering only the opened levels, bronze and silver to a new hero.
The difficulty is a drop-down list: a click on either of the bar's buttons opens the list under the bar, the difficulties offered one under another, centred on the column 512, their words on the rows 652, 674 and on, 22 apart, over a box of (31, 31, 31) at an alpha of 175 from the column 440 to 583, from the row 634 down 8 rows and 20 more for each difficulty (**confirmed**).
The difficulty under the cursor turns pure yellow, a click on it chooses it and closes the list, and a click elsewhere closes it (**seen**).
The open list finds a row under the cursor over the bar's columns, 448 to 576, and over 21 rows a difficulty, 22 apart from the row 634: bronze from 634 to 654 and silver from 656 to 676, the rows between them none's (**seen**, docs/re/evidence/menus.md, "The difficulty's list: where its rows answer the cursor").
A press on the bar's middle opens the list too: the combo box (`cUI_Combobox`) opens on a left press on its bar or within the 36 columns at either side of it, its buttons (`0x730280`; **confirmed**, the middle **seen**).
The list is open while the combo box holds the interface's focus (its flag `0x8000`, set and cleared by `0x732630`), and the combo box draws it in its own turn (`0x72FCD0`): the bar, then the box, then each difficulty's word over the box at its full colour (**confirmed**).
The choice's window draws its controls by field in its own draw (`0x70F760`), the combo box after Import, so the list lies over Import (**confirmed**; **seen**, docs/re/evidence/menus.md, "The difficulty's list: Import dimmed beneath the box").
Import is drawn whole beneath the list, its button and word dimmed by the box's blend while the list's own words stand at full colour over the box (**seen**, docs/re/evidence/menus.md, "The difficulty's list: Import dimmed beneath the box").
Import's ends, outside the box's columns, show as they are.
The controls beneath the list still light under the cursor: with the cursor on the row of Silver, over Import, Import's word turns yellow beneath it, and Back lights as the cursor passes over it (**seen**).
While the list is open, the combo box takes every left press, wherever it falls: a press chooses the row that the list's last drawing found under the cursor (the combo box's `+0x144`, which each drawing sets anew, −1 where it finds none, `0x72FCD0`), and nothing where that drawing found none; the list closes either way, and the combo box answers the press as taken (`0x730280`; **confirmed**).
So a press that comes with the cursor's move onto it, before a drawing has found the cursor there, takes the row the cursor left: the cursor on Silver's row and then a click on Back, its move and press at once, chose Silver and closed the list, the choice staying on the screen (**seen**, docs/re/evidence/menus.md, "The difficulty's list: a press on Back takes the row found before it").
A press with the cursor left 0.5 s outside the list chose nothing (**seen**, docs/re/evidence/menus.md, "The difficulty's list: a press on Back takes the row found before it").
The choice's window handles a press on its buttons (Back, Start Game, Import, the erase button) and its figures only when none of its controls took it (`cUI_Character`'s `0x70EE60`), so the press that closes the list does nothing else (**confirmed**).
**Seen**: docs/re/evidence/menus.md, "The difficulty's list: clicks over Import and Back close the list alone".
Opening the difficulty list (`cUI_Combobox::0x730280` → `0x732630(1)`) broadcasts UI event `0x10` (`FOCUS`), which `cUI_Character::0x70EE60` (`0x70F2B7`) forwards to `UI_EDIT_NAME` (`cUI_EditControl::0x737AC0` → `0x731CE0`), clearing `UI_EDIT_NAME`'s focus bit `0x8000`; closing the list clears only the combo box's own `0x8000` without returning focus (**confirmed**).
Until `UI_EDIT_NAME` is clicked (calling `0x732630(1)`) or a pedestal is clicked again, the name field hides its caret (`0x7382F0`) and ignores all typed characters and Backspace (`0x737AC0`) (**confirmed**; **seen**, docs/re/evidence/menus.md, "UI_EDIT_NAME focus loss, 63-character cap, and class re-click/double-click").
While the cursor is on a figure, the panel's upper part shows that class's description in place of these, a few lines of white serif text: `res:1060` the Gladiator's, 1061 the Seraphim's, 1062 the Dark Elf's, 1063 the Wood Elf's, 1064 the Battle Mage's, 1065 the Vampiress's, 1066 the Daemon's and 1067 the Dwarf's (the Dwarf's seen; the Daemon's and the Dwarf's are also `UI_DEFAULT_DAEMONIN_INFO` and `UI_DEFAULT_ZWERG_INFO`, the Dwarf's the same string).
The descriptions mark words to stand out with `<colorw=FFFFFF80>`, the colour of the next word.
A description stands in a box of 390 × 150 pixels from the column 316 and the row 562, in the panel's letters, its first line's foot on the row 580 and a line every 20 pixels, of the colour (198, 202, 187), its marked words (255, 255, 128), the tag's `FFFF80` (**seen**).
The tag's first byte is alpha (**confirmed** at `0x673AD0`, `0x64E9C0`; docs/re/interface.md, "The bar's and the column's tooltips").
A word stays on its line while it ends short of the box's width, and each line but a paragraph's last spreads its gaps evenly to the width, the last keeping spaces of 5 pixels (**confirmed**).
The chosen hero's own figure shows no description under the cursor; the others' do (**seen**).
The draw lights the figure of the pedestal chosen (`+0x1D6`) in every mode (`0x70F760`), and the description (`0x70F5C0`) shows for a figure under the cursor other than that one (**confirmed**).
Start Game starts a game of the chosen class, name and difficulty (`cUI_Character::executeAction(SINGLE_GO) difficulty[%d] hardcore=%d`), through the loading screen; it opens no template of `Templates/` (docs/02 §9), whose one reader is the network's new hero (docs/re/saves.md, "The hero's quest bits"), and makes its hero as docs/re/saves.md, "A new game's hero" tells.
In the mode 0 Start Game starts nothing: its press reaches the accept (`0x70EC50`) whatever its flag 4, and the accept's action 1 (`SINGLE_GO`) returns at once outside the mode 1 (**confirmed**; **seen**, docs/re/evidence/menus.md, "The import's Back: the figure left lit and Start Game inert").
Back returns to the main menu.

The Underworld Campaign shows the same picture with no class's figures: on the pedestals stand the heroes saved in `save/` (`hero*.pax`, docs/02 §9), each labelled with its name and its level, and the free pedestals are labelled `<empty>`, a click on one doing nothing; the labels are in docs/re/underworld.md, "The pedestals".
The GOG installation ships two of them, a Dwarf and a Daemon of level 29 (`save/hero06.pax`, `hero07.pax`, docs/02 §13), which stand on the two right pedestals.
Start Game is greyed until a hero of level 25 or more is chosen; what a chosen hero's game starts with, the export that writes a hero and the deletion are in docs/re/underworld.md.

### The choice's controls

- The choice is the window `cUI_Character`, made by `0x70C1D0`, whose layout `0x710270` makes its controls (**confirmed**).
- The interface keeps two: the menus' at the manager's `+0x134` (`0x75A575`), and the game's at `+0xD0` (`cUI_Manager_createGameWindows`, `0x75A159`), which the menu over a game's Export shows (**confirmed**; **seen**, docs/re/evidence/menus.md, "The choice's own controls listed and pressed").
- Its mode is the word `+0x390`: 0 and 1 the classes, 2 to 4 the network's ("The network's modes" below), 5 the export, 6 the export's question over a taken pedestal, 7 the saved heroes of the Ancaria campaign's Import and of the Underworld campaign (docs/re/underworld.md) (**confirmed**; each but 2 to 4 **seen**, docs/re/evidence/menus.md, "The choice's own controls listed and pressed").
- The mode 0's setup (`0x70CD50(0)`, `0x70CE70`–`0x70CF17`) clears Start Game's flag 4, labels the second button Import, enables it where `save/` holds a hero, and asks the next draw to put the classes back on the pedestals (`+0x3C4`, `0x70C710`); it keeps the pedestal chosen (**confirmed**).
- In the modes 0 and 1 the draw shows Import, the difficulty's box only while Start Game's flag 4 is set, and the name's field (`+0x3B8`) only in the mode 1 (**confirmed**).
- The pedestal chosen is the byte `+0x1D6`, its slot, or −1 for none (**confirmed**; **seen**, docs/re/evidence/menus.md, "The choice's own controls listed and pressed").
- Neither the panel's controls nor the pedestals are among the window's children (`+0x78`), which `cUI_Window2`'s draw (`0x7277B0`) and input (`0x726FF0`) walk (**confirmed**).
- The layout puts each of the panel's controls into a field of its own and into a second vector of the window, `+0x90` (its begin and end), which neither walks (**confirmed**).
- The window's own draw (`0x70F760`) and press (`0x70EE60`) take each control by its field, as the mode asks (**confirmed**).
- So a control's flag 1, shown, does not tell whether the screen shows it: under the export's question Import's and the two name fields' flags stayed set, the screen showing none of them (**seen**, docs/re/evidence/menus.md, "The choice's own controls listed and pressed").
- The window is `UI_CHARACTER`, at (0, 0) 1024 × 768; its children are its picture's twelve statics alone, `UI_STATIC_00` to `UI_STATIC_23` by their row and column, 256 × 256 each, and the main menu's window is hidden under it (**seen**, docs/re/evidence/menus.md, "The interface's lists of the main menu and the choice").
- The vector `+0x90` holds the panel's controls in this order (**seen**, docs/re/evidence/menus.md, "The interface's lists of the main menu and the choice"):
  `UI_FRAME_TRANSITION`, `UI_FRAME_DESCRIPTION`, `UI_FRAME_SEP`, `UI_BTN_ACCEPT`, `UI_BTN_BACK`, `UI_BTN_TOGGLE`, `UI_EDIT_NAME`, `UI_EDIT_NAME_RO`, `UI_COMBOBOX_DIFFICULTY`, `UI_BTN_HARDCORE`, `UI_CHAR_ERASE_TOOLTIP` and the rename button `+0x3C0`.
- Their flags in the modes 0 and 1 (**seen**, docs/re/evidence/menus.md, "The interface's lists of the main menu and the choice"):
  - in the mode 0, before a figure is chosen, `UI_FRAME_SEP` (flags 4), `UI_COMBOBOX_DIFFICULTY` (`0x404`) and `UI_CHAR_ERASE_TOOLTIP` (4) have flag 1 clear, and `UI_BTN_ACCEPT` (Start Game) has flags 1 (flag 4 clear, greyed);
  - in the mode 1, a class chosen, `UI_COMBOBOX_DIFFICULTY` has flag 1 set and `UI_BTN_ACCEPT` has flag 4 set (takes a press);
  - in both modes, `UI_EDIT_NAME`, `UI_EDIT_NAME_RO`, `UI_BTN_HARDCORE` and the rename button keep flag 1 set while `0x70F760` draws none of them in the mode 0 and only `UI_EDIT_NAME` in the mode 1.
- Two `cUI_Static2` named `STATIC` lie embedded in the window at `+0x1E0` and `+0x25C`, 0 × 0 at its corner, the first of the flags 5 and the second of 1 (**seen**, docs/re/evidence/menus.md, "The interface's lists of the main menu and the choice"; what they are for not read).

The panel's controls by their fields and rectangles on the 1024 × 768 screen (**seen**, docs/re/evidence/menus.md, "The choice's own controls listed and pressed"; the names **confirmed**):

| Field | Name | Class | Rectangle |
|---|---|---|---|
| `+0x300` | `UI_COMBOBOX_DIFFICULTY` | `cUI_Combobox` | (448, 606) 128 × 37 |
| `+0x398` | `UI_BTN_ACCEPT`: Start Game, and the export's Export | `cUI_Button2` | (560, 698) 96 × 37 |
| `+0x39C` | `UI_BTN_BACK` | `cUI_Button2` | (368, 698) 96 × 37 |
| `+0x3A0` | `UI_BTN_TOGGLE`: Import, and back to the classes | `cUI_Button2` | (448, 646) 128 × 37 |
| `+0x3A4` | `UI_FRAME_DESCRIPTION` | `cUI_Frame` | (320, 583) 384 × 128 |
| `+0x3A8` | `UI_FRAME_SEP` (made by `0x73A7A0`): the rule over the buttons | `cUI_Frame` | (300, 683) 424 × 128 |
| `+0x3AC` | `UI_FRAME_TRANSITION` | `cUI_Static2` | (300, 563) 424 × 168 |
| `+0x3B0` | `UI_BTN_HARDCORE` | `cUI_Button2` | (680, 570) 35 × 36 |
| `+0x3B4` | `UI_CHAR_ERASE_TOOLTIP`: the erase button | `cUI_Button2` | (680, 578) 16 × 16 |
| `+0x3B8` | `UI_EDIT_NAME` | `cUI_EditControl` | (380, 575) 264 × 24 |
| `+0x3BC` | `UI_EDIT_NAME_RO` | `cUI_EditControl` | (380, 575) 264 × 24 |
| `+0x3C0` | the buttons' default name, `DEFAULT_BUTTON` (`0x72A8F0`), its tooltip `UI_CHAR_RENAME` | `cUI_Button2` | (320, 578) 16 × 16 |

- `UI_EDIT_NAME` (`+0x3B8`) sets its `cUI_EditControl` max-length byte `+0x484` to `63` (`0x3F`, `0x710D78`, scrolling horizontally across its 264 px width) (**confirmed**; **seen**, docs/re/evidence/menus.md, "UI_EDIT_NAME focus loss, 63-character cap, and class re-click/double-click").
  `cUI_EditControl`'s constructor (`0x736E00`) defaults `+0x484` to `255` (`0xFF`), and `UI_EDIT_NAME_RO` (`+0x3BC`) keeps that default with read-only bit `0x800000` (`0x710E45`) (**confirmed**).
- A button's flag 4 takes a press: the export's Export has it clear until a pedestal is chosen, as Start Game until a hero is (**seen**, docs/re/evidence/menus.md, "The choice's own controls listed and pressed").
- `UI_FRAME_SEP` is a frame of the style 2 that the layout places with its flag 4 alone, its flag 1 clear (`0x710784`); it is the rule across the panel over the buttons ("The choice of the hero" above) (**confirmed**; its rectangle and flags **seen**, docs/re/evidence/menus.md, "The choice's rule in the modes 0, 1, 5 and 7").
- The choice's draw renders it every frame in every mode (`0x70FA40`), the field's one reader besides the layout (**confirmed**: `0x7107A5` stores it, `0x7107F1` pushes it to `+0x90`); the rule showed in the modes 0, 1, 5 and 7 (**seen**, docs/re/evidence/menus.md, "The choice's rule in the modes 0, 1, 5 and 7").
- A press on a pedestal (`0x70EE60`, the loop `0x70F216` to `0x70F259` over the pedestals whose window takes the point) chooses it (`0x70CA30`) and, where the event's byte `+0x12` is set, runs the accept (`0x70EC50`) as Start Game's press does (**confirmed** by code); a pedestal whose byte `0x17EA3D0 + slot` is set takes no press (not read further).
  - The byte is a double click's (**confirmed** by code): the program's window class takes double clicks (its style `0xB`, `CS_DBLCLKS` among it, `0x813BB7`; its procedure `0x812BF0`).
    Its `WM_LBUTTONDOWN` posts the mouse's down event `cEvent_mouseButton` (`0x71BD10`, the virtual table `0x89704C`) with the byte 0 (`0x812358` to `0x812369`), its `WM_LBUTTONDBLCLK` the same event with the byte 1 (`0x8124F7` to `0x812508`).
  - So a double click's first press chooses the pedestal, and its second, the `WM_LBUTTONDBLCLK`, calls `0x70CA30` again and then accepts (`0x70EC50`), as Start Game would (**confirmed**; **seen** for a class figure, docs/re/evidence/menus.md, "UI_EDIT_NAME focus loss, 63-character cap, and class re-click/double-click").
  - On a class's figure in mode 0 or 1, every click — including a re-click or a double click's second press on the already-chosen figure — runs `0x70CD50(1)` and `0x710190(1)`, overwriting `UI_EDIT_NAME` with `UI_DEFAULT_<CLASS>` and resetting `UI_COMBOBOX_DIFFICULTY` to Bronze (`0`, `0x7309B0(0)`) (**confirmed**).
    `SINGLE_GO` then runs where the pedestal chosen holds its `+0x2F8` (`0x70EC60`–`0x70EC85`), so double-clicking a class figure always starts with the class's default name on Bronze (**confirmed**; **seen**, docs/re/evidence/menus.md, "UI_EDIT_NAME focus loss, 63-character cap, and class re-click/double-click").
  - On a saved hero of the Import (the mode 7) the accept runs the action that the pedestal holds at `+0x2F8` with its slot (`0x70ED89` to `0x70EDB4`), as Start Game does.
  - In the Underworld campaign (`0x182EE48` 1) the choice refuses a hero below the level 25 and keeps the pedestal chosen before (`0x70CA63` to `0x70CA83`), and the press accepts all the same: a double click on such a hero, another chosen, starts the game of the one chosen.
- The eight pedestals are windows of their own, `cUI_NetGranny` named `UI_WND_GRANNY`, at `+0x1B4 + 4 · slot` (**confirmed**).
- A pedestal keeps its hero's summary from `+0x2FC`: the level, the class at `+0x300`, and the wins of six difficulties a byte each from `+0x3E9` (docs/re/underworld.md, "The eight slots"; **confirmed**).
- In the modes 0 and 1 the pedestals hold the classes, their summaries from the table compiled at `0x9E3248` and no template file (`0x70C710`; docs/re/equipment.md, "The choice of the hero's figures"), in the modes 5 to 7 the heroes of `save/`, `HeroNN.pax` on the slot N, a free one of the level 0 (**seen**, docs/re/evidence/menus.md, "The choice's own controls listed and pressed").
- Their rectangles, a click in whose middle chose the slot's figure (**seen** for the slots 0, 1 and 3, the Seraphim's and the Dwarf's among them, docs/re/evidence/menus.md, "The choice's own controls listed and pressed"); the classes' points of the table above fall one in each, in its order:

| Slot | Rectangle | Its class in the modes 0 and 1 |
|---|---|---|
| 0 | (35, 320) 120 × 320 | Gladiator |
| 1 | (170, 220) 100 × 290 | Seraphim |
| 2 | (300, 230) 120 × 290 | Daemon |
| 3 | (465, 330) 125 × 200 | Dwarf |
| 4 | (605, 240) 65 × 230 | Wood Elf |
| 5 | (680, 280) 75 × 260 | Battle Mage |
| 6 | (760, 250) 90 × 220 | Dark Elf |
| 7 | (860, 345) 90 × 310 | Vampiress |

### The network's modes

The modes 2 to 4 are the network game's choice, none reachable offline (**confirmed** by code unless marked; none seen).

- The network's window (`cUI_Network`, `UI_WND_NETWORK`) keeps a choice of its own at `+0x170`, made by `0x70BF10` in the mode 4, which its page 5 (`+0x158`) shows.
- The window's kind `+0x154` comes with the interface's event (5, `0x36`, 2, kind): the main menu's LAN sends 3 (`0x71492A`), the closed internet 4 (`0x714B38`) and the open internet 6 (`0x714D3E`); connected, they become 1, 2 and 5.
- When shown (`0x70E8A0`), `cUI_Character` clears its selection (`0x70CA30(-1)`), calls `0x6F10F0(0)`, and normalizes its previous mode `+0x390` (`1 → 0`, `7 → 0`, `2 → 4`) (**confirmed**).
  It then overrides `+0x390` to mode `5` while a game runs (`0xAD6EF8 != 0`), else to mode `7` in a single-player Underworld campaign (`0x182EBEC == 0` and `0x182EE48 == 1`), else keeps the normalized mode (`0` in single-player Ancaria, `4` in `cUI_Network`).
  Finally it enables water reflection (`UI_CHAR_REF.TGA`) for modes `0`–`2` alone and records `+0x394 = +0x390`.
- **The mode 4**, the network's heroes (`0x70D2A9`): Back reads `UI_NET_LOGOUT` and the second button `UI_NET_PLAYER_NEW`.
  - On the closed internet it posts the profile's event (`0x7F06F0`), labels Start Game `UI_NET_LOBBY`, empties the pedestals (`0x70C6A0(1)`) and takes the heroes from the interface's events of the kind `0xB` (`0x70C7E0`).
  - On a LAN or the open internet it labels Start Game `UI_NET_LOBBY_LAN` and reads `save/` (`0x70C6A0(5)`); on the open internet it also calls `0x7DC240` and `0x7F3020`.
  - It draws the second button and a name's field: the editable `+0x3B8` where the rename button `+0x3C0` is shown and pressed in (its flag `0x10`), else the read-only `+0x3BC`; with a pedestal chosen, the rename button with its tooltip and the erase button.
  - Start Game runs the action 11 on the open internet, 5 on the closed (the hardcore flag from the summary's `+0x3EF` and `+0x3F5`), and 8 on a LAN.
  - The second button runs the action 10: the slot `+0x1D7` takes the pedestal chosen, and the mode turns to 3 where that pedestal holds a hero, else to 2.
  - Back runs the action 0, which asks whether to log out (the busy dialog) and calls `0x7F0520`.
- **The mode 3** asks the busy dialog's `UI_MSG_OVERWRITE_CHAR`: its OK (the answer 2) turns the mode to 2, the other answer back to the mode before (`+0x394`), with the profile's event on the closed internet.
- **The mode 2**, a new network hero on the slot `+0x1D7` (`0x70D391`), clears the choice, asks the next draw for the classes (`+0x3C4`), focuses the name's field and sets both fields to the profile's name (`0x6F0790`).
  - Back reads `UI_NET_LOGOUT`, Start Game `UI_NET_OK` and the second button `UI_NET_BACK`; the water shows its reflection, as in the modes 0 and 1.
  - It draws the second button, the name's field and the hardcore button `+0x3B0` with its tooltip, which takes a press in the mode 2 alone; the name takes keys in the modes 1 and 2.
  - Start Game runs the action 3, which makes the hero through `0x7F1A50` with the slot + 1 and the class, 8 more for a hardcore hero, copies its files on a LAN or the open internet, and turns to the mode 4; the second button returns to the mode 4 with the profile's event.
- Outside a network game (`0x182EBEC` clear) the draw, in any mode but 0, 1 and 7, posts the interface's events that show `UI_MAINMENU` (`0x11`) and hide `UI_WND_NETWORK` (`0x12`) (`0x70FDF2`).
  The export's modes 5 and 6 drew no main menu over a game (**seen**, docs/re/evidence/menus.md, "The choice's own controls listed and pressed"): no window is named `UI_MAINMENU` in a game (**confirmed**, `0x75A480` alone creates it; "The window, its openings and closings" below).

### Open

- A double click on a saved hero (mode 7) or export pedestal (mode 5), which the code reads as Start Game's or Export's press ("The choice's controls" above), not seen.
- What the two empty statics embedded in the choice at `+0x1E0` and `+0x25C` are for ("The choice's controls" above).

## The water

**Seen**: docs/re/evidence/menus.md, "The menus' water drops and screens".
The menus' water is one effect, `cConsoleFX` (built at `0x75E6E0`), which each screen gives its textures and its camera and then updates (`0x75EF40`) and draws (`0x75ED40`) every frame before its picture, which covers it but where the picture is clear (**confirmed**).

| Screen | Bed | Reflection | Cave | Camera (A, B, C, D) |
|---|---|---|---|---|
| Main menu | `ui_uw_main_center` | `ui_uw_main_ref`, at its first showing `ui_main_ref` | no | 45, 1.43, 77.5, 14.4 |
| Ancaria Campaign's choice of the hero | `ui_char_center` | `ui_char_ref` | yes | 69.7, 1.63, 47.9, 12.4 |
| Underworld Campaign's choice | `ui_char_center` | none | yes | 69.7, 1.63, 47.9, 12.4 |

- The menus' start (`0x7598E0`) sets the main menu's reflection to the first game's `ui_main_ref` after the menu has set its own, so its first showing reflects the first game's pale portal; the menu's showing again (`0x711EE0`) sets `ui_uw_main_ref`, the red emblem's, back (**confirmed**, **seen**).
- The water is a grid of 64 × 64 points, x and z from −32 to 32 in steps of 64/63, its row 0 the far edge, with a height y each.
  Its world turns it about X by B radians and moves it D along z; the camera looks from (0, −C, 0) at the origin, Z down the screen, with a horizontal angle of A degrees and a vertical one of 0.75 A, its near plane at 10 and its far one at 200, over the whole screen (**confirmed**).
  So the main menu's grid spans the rows from 499 down, its middle at the row 619, and the picture leaves it clear from about the row 650: the visible water is z from about 5 to 20, the bed's carved name at the rows 735 to 765 (**seen**).
- Only the points within a disc move, (column − 32)² + (row − 32)² below 825; the others keep a height and a speed of 0.
- Each update steps the heights once, every frame of the menus, which run at 30 a second (**seen**): each point's speed falls by a hundredth while it is above 0.003, then gains a quarter of the difference between its neighbours' mean, the four beside it a sixth each and the four across a twelfth each, and its height; then each height gains its speed less the mean of the heights and speeds over the grid (**confirmed**).
  A ring spreads about 0.29 points a step.
- A drop falls when a timer of real time runs out, first at the first update, then 1.5 + 2.5 r seconds later, r even from 0 to 1 (**confirmed**; **seen** 1.53 to 3.98 seconds apart, 2.80 on the mean).
  It falls on the row 57 and the column 64 (0.3 + 0.4 r) cut to a whole number (19 to 44), and takes 0.15 from the speed of its point, 0.075 from the four beside it and 0.0325 from the four across (`0x75F7D0`).
  The row 57 lies below the screen on the main menu (the row 824) and at its edge on the choice of the hero, so a drop's point is not seen: its rings come up into sight from the bottom.
- The draw has no depth test and no lighting and blends by the source's alpha, in three passes over the grid (**confirmed**):
  1. The bed: the grid at its heights, its texture at (x + 20 Tx) / 64 + 0.5, (z + 20 Tz) / 64 + 0.5, where T = −0.7502 (V + 0.8817 N), V the unit vector from the point to (0, −60, 0) and N the point's normal, (gx, 1, gz) normalized, gx and gz the sums of three height differences across it, its row's and the two diagonals' (the sign of the differences is not read, **hypothesis**: the downhill side's).
     The client builds a table of the refraction by Snell's law at 1/1.333 whose lookup always lands on its first entry, which gives those two numbers.
  2. The reflection, where the screen has one: the grid flat (`y = 0`), its texture over it whole, colour and alpha the texture's, each vertex moved to `(x + Rx·t, 0, z + Rz·t)` (`0x75F010` at `0x75F5A2`–`0x75F6F5`, **confirmed**).
     With unnormalized `R = −0.7502 · (0.8817 · N + (0, 1, 0))`, `P' = (x, height − 20, z)`, and `c = |P'|² − 1225` (sphere of radius 35 about `(0, 20, 0)`), `t = 0` whenever `c >= 0`, and otherwise `t = (sqrt(b² − 4c) − b) / 2` with `b = 2 · dot(R, P')` (omitting `|R|²` from the quadratic).
     So the reflection wobbles inside the disc `x² + z² < 825` and stays fixed at the rim.
  3. The highlights: the moved grid again, untextured and added, each point grey of 196 / (k + 1) of 255, k four times the square of the area of its moved cell cut to a whole number, 0 from k = 16: a still surface takes 39, a pale veil; a ring brightens where it squeezes the reflection and darkens where it stretches it.
- The detail of the settings (`DETAILLEVEL`, 2 in the installation) takes the steps, the drops and the highlights away at 0, and the reflection below 2.
- A second timer of 30 to 60 seconds is read by nothing.

## The sound

**Seen**: docs/re/evidence/menus.md, "The menus' sounds and drops over five minutes".

- The menus' first start plays `SOUND_FX_MENU_ADDON` (6700, `mp3/MENU_ADDON.mp3`) as music, looping, after it closes every stream (the sound event (12, 2, 0), `0x67A7A0`); it plays on through the submenus and the choices of the hero, and no other music plays (**confirmed**, **seen**).
  `MUSIC_MENU` (6506) is played by no code.
- Each drop plays its sound in the same call (the sound event (9, 0x85, cave)): `SOUND_FX_WATERDRIPPLE01` or `02` (7015, 7016) on the main menu, `SOUND_FX_WATERDRIPPLE_CAVE01` or `02` (7017, 7018) on the choices, one or the other at even odds, at the effects' volume, panned 0.1 to 0.9 at random apart from the drop's column, at a rate of 0.8 to 1.2 at random (**confirmed**, **seen**: all 109 drops).
  The drop's point lies below the screen, so its sound comes a little before its ring is seen.
- While the menus show, every half a second one chance in five plays an idle sound: on the main menu one in four `SOUND_FX_IDLEFX_WOOD01` to `20` (16160 to 16179), else `SOUND_FX_IDLEFX_GLOBAL01` to `10` (16120 to 16129); on the choices one in three `SOUND_FX_IDLEFX_DUNGEON01` to `16` (16220 to 16235), else the global ones; panned 0.3 to 0.7 and at a rate of 0.8 to 1.2 at random, at the effects' volume (`0x69B770`; **confirmed**, **seen**: 122 in five minutes, 2.44 seconds apart on the mean).
  There is no loop of ambience.
- On the choice of the hero, the cursor resting on a figure for half a second plays its class's introduction, stopped as it leaves the figures or the screen: `SOUND_FX_1060` (17000) the Gladiator's, `1061` (18120) the Seraphim's, `1062` (16600) the Dark Elf's, `1063` (17370) the Wood Elf's, `1064` (17750) the Battle Mage's, `1065` (18510) the Vampiress's, `SOUND_FX_STARTUP_DEMON` (21219) and `SOUND_FX_STARTUP_DWARF` (21545), at the middle and the sample's rate (**confirmed**; **seen** for the Gladiator).
- The main menu's labels (`cUI_StaticText64FX`) make no sound under the cursor or when clicked (**seen**, docs/re/evidence/sound.md, "Button clicks in game and in the menus").
  The credits' Cancel button (`+0x18C`) plays `SOUND_FX_UI_CLICK01` (`7000`) on left press (`0x712705`, `0x72B560`; **confirmed**; **seen**, docs/re/evidence/menus.md, "Credits' Cancel plays UI_CLICK01 on page 3 and off-page").
  The hero choice's buttons hold `7000` at `+0x18` without playing it because `cUI_Character` tests their rectangles directly without calling `0x72B560` (`0x70EE60`; **confirmed**).

## The menu over a game (Esc)

**Seen**: docs/re/evidence/menus.md, "The menu over a game at the Seraphim's start"; **confirmed** by code where marked.

- In a game of one player, Esc and the taskbar's Options button (`UI_TB_OPTIONS`) open the window `UI_WND_ESCMENU` (`cUI_EscMenu`) over the world, and Esc again closes it; under it the game's time stands.
  Esc opens it wherever the cursor is, over the taskbar too (**seen**: cursor at (607, 714) under `UI_WND_TASKBAR`), and through a talk (docs/re/netscript.md, "The talk's own end, and the world meanwhile").
- The window is the rectangle (380, 284)–(644, 484), 264 × 200, dark and translucent, with the frame of the choice of the hero's panel about the box (400, 304)–(624, 464): the crest's halves at the middle of its top and its foot, the corners, the edges along the top and the foot (the foot's 12 below the box) and the sides (the right's 15 out of the box), the same pieces at the same sizes (`UI_STATIC_FRAME`, its 36 controls listed).
- Its five items are texts of the class `cUI_StaticText64`, not buttons: `UI_ESC_OPTIONS`, `UI_ESC_SAVE`, `UI_ESC_EXPORT`, `UI_ESC_QUIT` and `UI_ESC_CONTINUE`, each 32 high and the window's width, at the rows 8, 44, 80, 116 and 152 of the window, their words centred (`0x6BBBD0`, **confirmed**); their words are the texts 1050, 1051, 1049, 1052 and 1053 of `global.res` (the hashes of those numbers find them in the order the window shows them).
  The window keeps them in a vector of its own, `+0x158`, not among its children (`+0x78`) (**confirmed**; **seen**: each 264 × 32 from (380, 292), 36 rows apart, docs/re/evidence/menus.md, "The choice's own controls listed and pressed").
  They stand in a golden letter, the one under the cursor lit, as the main menu's.
  Save Game stands red while the interface allows no save (`0x75ADB0`; **seen** under the first window of a new game: its letters (255, 51, 51) on the frame, the other items' (230, 214, 170)).
- Options opens `UI_WND_OPTIONS`, Save Game `UI_WND_SAVEGAME` (both through the window's events, `0x6BBBD0`; the options' window below), Export the game's choice of the hero in its export mode, the menu hidden (docs/re/underworld.md, "When the original writes one"), Continue closes the menu, and Quit asks first in `DEFAULT_BUSYDLG` (`cUI_BusyDlg`, the text `UI_BUSY_2MAINMENU`).
  Opening the window plays `UI_CLICK01` (7000) once (`0x6BB70D`), while closing by Esc or clicking any of its five `cUI_StaticText64` entries (`0x754390`) plays no `7000` click (**confirmed**; **seen**, docs/re/evidence/sound.md, "All five Esc menu entries play no click").
- That dialog darkens the whole screen (`UI_STATIC_BG`, 1024 × 768), lays its dark box (288, 288)–(736, 480) with the same frame about (320, 320)–(704, 448), its question in white in the middle, and two buttons of the choice of the hero's kind under it, OK (`UI_NET_OK`) and Cancel (`UI_NET_CANCEL`).
  OK leaves the game for the main menu, and Cancel closes the dialog alone, the menu staying (**seen**, docs/re/evidence/menus.md, "The choice's own controls listed and pressed").

## The busy dialog (`DEFAULT_BUSYDLG`)

**Confirmed** by code unless marked otherwise; **seen**: docs/re/evidence/menus.md, "The busy dialog at the Seraphim's smith of 50,44".

- `cUI_BusyDlg` (its vtable `0x897134`, its input `0x721380`) takes the UI event `0x39`, whose kind 2 sets its mode (`0x7208F0`, at `+0x154`), its line (a text of the game by its number or name) and the reactions of its two buttons (`+0x2F8` the first's, `+0x2F4` the second's), and shows it; the mode 4 hides it.
- The modes lay the buttons out against the window's rectangle `(x, y, w, h)` (`0x7208F0`), at the row `y + h − 24`: 1 and 7 the first button (`+0x238`) alone, centred along the window; 2, 5 and 6 the second (`+0x17C`) alone, centred; 3 and 8 the first from `x + 64` and the second ending at `x + w − 64`.
- Before it lays the buttons out, `0x7208F0` makes the dialog's layout anew (`0x722500`), of a kind by the mode: 2 for the modes 5 and 6, 3 for 7, 8 and 9, 1 for the others.
  The kinds 1 and 3 set both buttons' flags 5 (shown, and bit 2), the kind 2 the second's alone, clearing the first's.
  `0x722500` labels `+0x238` (OK) with `UI_NET_OK` (`0x9E35AC`, at `0x722BEE`–`0x722BFB`) in kinds `1` and `3`, and `+0x17C` (Cancel) with `UI_NET_CANCEL` (`0x9E4D10`, at `0x7228AD`–`0x7228BA`, `0x722B08`–`0x722B15`) in kinds `1`, `2`, and `3`, never `1024` or `1025` (**confirmed**).
  So in the modes 1, 2 and 7 the button that the mode does not lay out stays flagged shown where the layout put it: the kind 1 the second at `(512 − b, 400)` and the first at `(384 − b, 400)`, `b` half a button's width, the kind 3 both 64 lower; the input offers it no press (docs/re/window.md, "The windows' own controls").
- The mode 9 is kept as 8, after the kind 3's layout, with `+0x640` set and the controls at `+0x30C` and `+0x3BC` flagged 5 (**hypothesis**: a list box and its scroll bar, by the layout's log `lbxScroll`); any other mode clears `+0x640` and their 5.
- The dialog's draw (`0x721B10`) turns the mode 1 into 7 where the height that its font's measure of the line gives (`0x721DC2`) is above 1 (`0x721DD9`; **hypothesis**: the measured rectangle's height); the mode 7 lays out nothing anew, its buttons the mode 1's.
  **seen**: the pause's dialog read the mode 7 at its presses, its first button at (474, 424) and its second flagged shown at (474, 400) under it, 76 × 37 each, the second not drawn (docs/re/evidence/window.md, "The busy dialog's buttons by its mode").
- The two buttons are members of the dialog's object, not among its children (`+0x78`), and both keep the buttons' default name `DEFAULT_BUTTON` (**seen**, docs/re/evidence/menus.md, "The choice's own controls listed and pressed").
  Both buttons (`+0x17C` Cancel and `+0x238` OK) are `cUI_Button2` instances constructed via `0x72A8F0` (`0x7205A8`, `0x7205B8`, `0x72072A`, `0x72073A`) and drawn by `0x721B10` (`0x721E8F`, `0x721EC2`) (**confirmed** by code).
  `0x722500` gives them image 281 (`0x9F2B0C`–`0x9F2B1C`) and side caps `(280, 282)` (`0x7228A2`, `0x722AFD`, `0x722BE3`) identically for pressed and unpressed states, flags 5 (no hover glow `0x8000000`), font 1 and offset `(0, −4)`.
  It explicitly sets their label colours via `0x72B490(0xFFFFFFFF, 0xFFFFFF80)` (`0x7228CA`–`0x7228D0`, `0x722B25`–`0x722B2B`, `0x722C0B`–`0x722C11`), matching `cUI_Button2`'s defaults (`0x72A98A`, `0x72A994`).
  In `cUI_Button2::draw` (`0x72B700`), that draws white `0xFFFFFFFF` normal (`0x72C24D`), pale yellow `0xFFFFFF80` hover (`0x72C241`), mid-grey `0xFF7F7F7F` disabled (`0x72C257`), and no pressed colour or pressed sprite change.
- Under the export's question over a taken pedestal they stood at (384, 424) and (564, 424), 76 × 37 each, which puts the window's rectangle at the frame's box, (320, 320) 384 × 128 (**seen**, docs/re/evidence/menus.md, "The choice's own controls listed and pressed"; the rectangle reckoned from them).
- A click on the first button hides the dialog and runs its reaction, on the second the second's (`0x7210E0`, the reactions `0x720A80`): 1 the main menu, 2 the game goes on (`0x6413E0(0)`, `0x641720(0)`), 3 leaves the game, 4 sends the engine its event `0x16`, 5 closes the window (`WM_CLOSE`), and the others the network's.
- The key P outside a network game (`cEngine_receiveEvent`, `0x618090`) pauses a running game (`0x6413E0`, `0x641720`) and shows the dialog in the mode 1 with the line `UI_BUSY_PAUSE` and the reaction 2; over a paused game it hides it in the mode 4.
  While the first button's reaction is 2, the dialog takes P itself (`0x50` or `0x70`): it hides, logs `busydialog: UNPAUSE` and goes on (`0x721380`).
- **Seen**: docs/re/evidence/menus.md, "The pause dialog on P".
  P pauses wherever the cursor is, over the taskbar too, and through a talk (**seen**).
- Its other modes and reactions serve the network's and the loading's waits; of its senders in a game of one, those but the pause, the portals, the menus' questions and the saves' are not read.

### Portal selection (modes 5 and 6)

**Confirmed** by code unless marked otherwise.

- **Window and class.**
  Quick-travel portal selection uses `DEFAULT_BUSYDLG` (`cUI_BusyDlg`, vtable `0x897134`, `cUI_Manager + 0x144`, constructed by `0x756CAC` → `0x720540`) in mode 5 (Ancaria) or mode 6 (Underworld), never `UI_WND_MEGAMAP`.
  `cUI_MasterPortal` (vtable `0x896880`, methods `0x6D6070`–`0x6D60C0`) is an unused empty stub.
- **Bitmask filtering.**
  `Teleporter` (`0x4AE040`, docs/re/netscript.md, "Quick-travel portals (`Teleporter`, `EE_USEPORTAL`)") sends event `0x39` kind 2 with mode 5 or 6 and the hero's `+0x578` bitmask (`param[4]`).
  `0x721380` (`0x721761`–`0x721782`) masks the stored bitmask by `&= 0x77FFDFFF` in single-player (`0x182EBEC == 0`, clearing bits 13, 27, and 31) and by `|= 0x88002000` in multiplayer (`0x182EBEC != 0`, forcing bits 13, 27, and 31 unlocked).
  The dialog opens even when 0 or 1 portals are unlocked, listing all rows with unlocked entries selectable and locked entries dimmed (**seen** with 1 and 2 unlocked, docs/re/evidence/menus.md, "The portal dialog in Ancaria and the Underworld").
- **Layout (`0x722500` kind 2, `0x7208F0`).**
  A fullscreen `UI_STATIC_BG` `(0, 0)` 1024 × 768 in `0xAF000000` dims the world behind an inner `UI_STATIC_BG` (`0xAF000000`) at `(352, 132)`, 320 × 504 in single-player or 320 × 536 in multiplayer.
  The content box (`+0x158`..`+0x162`) is `(384, 164)`, 256 × 440 in single-player or 256 × 472 in multiplayer (`+32` px), surrounded by a style-1 `UI_STATIC_FRAME` (`0x725870`).
  A horizontal `UI_STATIC_TEXTBAR` rule (`0x725870` style 2, images 296, 294, and 297 at `0x9F3EE8`, `0x9F3F3C`, `0x9F3F90`) spans `(364, 174)`, 296 × 17.
  Only the Cancel button (`+0x17C`, `UI_NET_CANCEL`, images 280–282 at `0x9F2B0C`–`0x9F2B34`, 76 × 37) is shown and active, placed at `(474, 580)` in single-player or `(474, 612)` in multiplayer (`x = 512 − w/2`, `y = inner_y + inner_h − 24`); OK (`+0x238`) is hidden.
- **Typography, rows, and colours (`0x721B10`, `0x721380`).**
  Text uses font 3 (`getCharHeight('A') = 25` px, `tmHeight` at `+0x200C6` via `0x64DCB0`/`0x651780`, row stride `char_h + 4 = 29` px; **confirmed**; **seen**, docs/re/evidence/menus.md, "Portal row boundaries confirm font 3 height 25 and pitch 29").
  The title `UI_PORTAL_TITLE` is centred in `(384, 144, 256, 25)` in `0xFFFFFF80` (**confirmed**).
  Starting at `y = 160` and advancing `y += char_h + 4` (`+29`) before each row, rows `i = 0..12` (single-player, 13 rows) or `0..13` (multiplayer, 14 rows) occupy `x ∈ [384, 640]`, `y ∈ [189 + 29·i, 214 + 29·i]` (inclusive, 26 pixel rows with a 3-pixel gap between rows).
  Both hover (`0x722023`–`0x722101`) and click (`0x72193A`–`0x721A14`) use those bounds (**confirmed**; **seen**, docs/re/evidence/menus.md, "Portal row boundaries confirm font 3 height 25 and pitch 29").
  Locked entries draw in `0xFF3F3F3F`, unlocked entries in `0xFFFFFFFF`, and the hovered unlocked entry in `0xFFFFFF80` (**seen**, docs/re/evidence/menus.md, "The portal dialog in Ancaria and the Underworld").
- **Text keys and Underworld mode-6 layout.**
  Mode 5 caches its 14 keys at `0x17EA420`–`0x17EA454` (guard `0x17EA418` bit 0): `UI_PORTAL_SCHOENBLICK`, `UI_PORTAL_KERNLAND`, `UI_PORTAL_NGRENZEN`, `UI_PORTAL_LINDWURM`, `UI_PORTAL_WWALDER`, `UI_PORTAL_WKERNLAND`, and `UI_PORTAL_CAPITAL_ORC` for ids 0–6.
  Ids 7–12 use `UI_PORTAL_CAPITAL_KING`, `UI_PORTAL_SERAKLOSTER`, `UI_PORTAL_OKERNLAND`, `UI_PORTAL_OMOOR`, `UI_PORTAL_MAGIERENKLAVE`, and `UI_PORTAL_SHADDARNUR`, and multiplayer row 13 uses `UI_PORTAL_ISLE`.
  Mode 6 caches 14 keys at `0x17EA458`–`0x17EA48C` (guard `0x17EA418` bit 1): `UI_PORTAL_UW_01`–`UI_PORTAL_UW_13` (`0x9E4B9C`–`0x9E4ADC`) and `UI_PORTAL_ISLE` (`0x9E4BBC`).
  Its draw switch (`0x722356`–`0x72236F`, table `0x722490`) switches on `i + 14` and draws only ids `14..20` (`i = 0..6`) and `27` (`i = 13`, MP), skipping `21..26` while still stepping `y`, which leaves six blank rows above Cancel (or above `UI_PORTAL_ISLE` in MP) (**seen**, docs/re/evidence/menus.md, "The portal dialog in Ancaria and the Underworld").
  Its click switch (`0x721A28`–`0x721A45`, table `0x721A9C`) computes `portal_id = i + 14` for mode 6 yet switches on `i` (`0..13`), accepting every index; if bits `21..26` were set in `+0x578`, clicking blank rows `7..12` in mode 6 would still post `EE_USEPORTAL` for `21..26`.
- **Input, pause, and sounds.**
  Neither `0x4AE040` nor `cUI_BusyDlg` calls `0x641720` (`cTimer::setPaused`), so the world runs unpaused behind the dim backdrop (**seen**, docs/re/evidence/menus.md, "The portal dialog in Ancaria and the Underworld").
  While visible (`+0x10` bit 0), `cUI_Manager_receiveEvent` (`0x757840`) dispatches to `+0x144` first and swallows all mouse and keyboard events (types 1–4).
  `cUI_Window2::receiveEvent` (`0x726FF0`) sends `VK_ESCAPE` (`0x1B`) to virtual `+0x34` (`cUI_BusyDlg::0x721320`), which closes modes 5 and 6 alone via `0x7208F0(4, 0, 0)`, while Enter (`+0x38`, `0x724B50`) returns 0 and does nothing (**seen**, docs/re/evidence/menus.md, "The portal dialog in Ancaria and the Underworld").
  Clicking Cancel plays `UI_CLICK01` (7000) via `cUI_Button2` and calls `0x7210E0(0)` (hiding the dialog and posting UI event `0x3A` kind 1).
  Clicking an unlocked portal row calls `0x720A80(4, portal_id)` — posting `cEvent_engine` (`0x16`, `EE_USEPORTAL`, `param_2[2] = portal_id`) to target 2 — and hides via `0x7210E0(0)` with no UI click sound (**seen**, docs/re/evidence/menus.md, "The portal dialog in Ancaria and the Underworld").

## The saves' window (`UI_WND_SAVEGAME`)

**Confirmed** by code unless marked otherwise (docs/re/saves.md for the files and the picture); **seen**: docs/re/evidence/menus.md, "The saves' window from the main menu and in a game".

- **The class**: `cUI_Savegame`, a `cUI_Window2` (its vtable `0x8970E4`; its constructor `0x71BD40`, its layout `0x71EFE0`, its input `0x71D8A0`, its draw `0x71E4F0`, its show and hide `0x71D720`, Escape's action 12 at `0x71D880`, Enter's action 11 at `0x71D890`). Its scroll bar, four buttons and fields are not its children: it draws and tests them itself.
- **Two windows**: the game's (`cUI_Manager_createGameWindows`, the manager's `+0xAC`) and the menus' own (`0x75A480`, `+0x13C`), each the whole screen, each keeping its list's place between its openings (seen).
- **Its show**: from the menus (no UI manager, or the manager in its menus' mode) it is for loading (its mode 2), Save not enabled; in a game for saving and loading (mode 1); outside a network game the time stands; the list is read anew and its first row selected.
- **Its openings**: the menu over a game's Save Game (`0x6BBBD0`) shows it and hides the menu, which took the save's picture as it opened; the key S in a game (`cUI_Manager_receiveEvent`, `0x757E95`) opens it at once, its picture first, where no window blocks it and the interface allows a save (`0x75ADB0`); the main menu's Load Game opens the menus' window.
- **Its layout** (`0x71EFE0`), on the 1024 × 768 screen:
  - the background, twelve tiles of 256 × 256, `UW_option_01.tga` to `UW_option_12.tga`, four to a row;
  - two fills `0x9F000000`, (44, 44) 680 × 136 and (44, 300) 680 × 392, and the choice of the hero's frame with its crest about the quick save's box (64, 64) 640 × 96 and the list's (64, 320) 640 × 352;
  - two separators `UI_STATIC_TEXTBAR` across the list (the images 296, 294 and 297, 32 × 17) at the rows 419 and 555, from x 44, 680 wide;
  - two labels on bars of the images 342 to 344 at (64, 32) and (64, 288), 137 wide: `UI_SAVE_QUICKSAVE` and `UI_SAVE_SAVEGAMES` in the font 7, white, centred;
  - four groups, each a rectangle that a click selects and a picture of 128 × 96: the quick save's (48, 48) 672 × 128, its picture at (72, 64), and the list's three rows (48, 304), (48, 439) and (48, 575), 672 × 112, their pictures at (72, 312), (72, 447) and (72, 583);
  - in each group three fields of 384 × 26 from x 264, at its picture's top, 34 and 68 below it: the save's name, its file's name and its date, in the font 1 from 4 right of and 1 below the field's corner, white, the selected group's `0xFFFFFF80`; a field's left end stands against its left edge, its middle stretched over it and its right end at its right edge, as wide as the middle (`0x7382F0`); the read-only fields take the images 332, 333 and 334, the name's field of a list's row in a game 331 (an emblem), 333 and 334;
  - the scroll bar (`0x752670`) from (720, 336), 336 high: its up arrow 287 at the top, its down arrow 289 at (720, 635), its track 288 between them and its thumb 286, which runs from the row 357 down to above the down arrow (seen);
  - the buttons Load (`UI_SAVE_LOAD`), Save (`UI_SAVE_SAVE`), Delete (`UI_SAVE_ERASE`) and Back (`UI_NET_BACK`) at x 820 and the rows 288, 352, 416 and 672, 92 × 32: the image 281 stretched over the rectangle, 280 left of it and 282 right of it, all three as high as the rectangle, their 37 rows squeezed into 32 (**seen**: the ends' gems 18 rows high, from the row 293 to 311 of the button at 288).
    Their frame's top line stands on the button's row and 2 and its foot's line on its row and 25 (**measured**).
    Their words in the font 1 (`0x72B4D0` with 1), centred across the button, their rectangle raised 4 rows (`0x72B4B0(0, −4)`, at `0x71F751`, `0x71F81F`, `0x71F8EF` and `0x71F9BA`), so that the letters' feet stand on the button's row and 20, the capitals from its row and 7 and the ascenders from its row and 6 ("The buttons' words (`cUI_Button2`)" below; **confirmed** by code and **measured**); white, `0xFFFFFF80` under the cursor and `0xFF7F7F7F` not enabled; no picture of their own for a press;
  - without a quick save, the plate of the images 1511, 1512 and 1513 side by side from (48, 48) in place of the quick save's group.
- **The list** (`0x71EAA0`): the files `GAMEnn.PAK` of `SAVE\` whose header holds the game's network flag, sorted by their names as text, the slot 0 apart as the quick save's; a save's date line is `UI_DATE_DATE`, the computer's date of the save in the user's short form (`GetDateFormatA`), ` - `, `UI_DATE_TIME` and `hh:mm` (`0x71E600`).
  The test of a file (`0x71E950`, which logs `isSaveType`) compares its header's network flag (`+0x2C`) with the window's; the sort compares the names from the entries' `+4` (`0x71EFC0`); an entry whose name's two characters after `GAME` are digits is the quick save where its number reads 0 and a row of the list otherwise, so `GAME00.PAK` never takes a row (**confirmed** by code).
  **Seen**: docs/re/evidence/menus.md, "The saves' list skips GAME00.PAK".
  Three rows show, the first held at most at the list's length less 2 in a game and less 3 from the menus (`0x71C2B0`), so that a game's list ends with one empty row, its fields `UI_SAVE_EMPTY` and its picture a translucent grey, and the menus' ends on the last save.
  The arrows and the wheel over the list scroll a row an event; the bar's place runs to the list's length less 1 while the view stops short of it, so that at the end one or two rows up change nothing (seen); after a scroll the selection stays on its place on the screen.
- **The selection** (`0x71C360`): its group's words `0xFFFFFF80` and four corners of 32 × 32 in its rectangle's corners (the images 278, 276, 279 and 277); Load and Delete only where it holds a save, Save in a game for the list's rows alone; in a game the selected row's name's field takes the keys.
- **The name's field** (`0x737AC0`): each character from `0x20` up is added at its end while below the control's `+0x484` cap (`0xFF` by default in `0x736E00`, set to `40` by `cUI_Savegame::0x71EFE0` on its four fields), Backspace takes the last, Enter confirms in save mode, Esc returns to the caller, with no cursor moving and an underscore blinking 0.3 s (**confirmed**).
  It holds the row's name, or `UI_SAVE_EMPTY`, until typed into, so that the typing goes after what it showed (**seen**, docs/re/evidence/menus.md, "The saves' window from the main menu and in a game"), and a new save never typed into is named by the placeholder.
- **Its actions** (`0x71CC90`): Save over a save asks `UI_BUSY_SAVE_OVERWRITE` and into the empty row saves at once, into the first free slot from 1 (`0x619B80`), named by the field; Load asks `UI_BUSY_LOAD_SURE`; Delete asks `UI_BUSY_SAVE_ERASE`, erases the file and reads the list anew; the questions are the busy dialog's mode 3, OK and Cancel; Enter saves a row whose name was typed and else loads; a double press on a save loads, asking; Back and Escape close the window, which from the menus shows the main menu and in a game goes on with no menu over it.
  A save hides the window and saves behind `PAK\SAVEGAME.BMP`, the game going on; a load hides it for the loading screen.
  The load, after its OK, runs `cCommand_armaPlay::execute` (`0x7561E0`, from `0x71D41D`) with its mode 1 and the slot, which logs `cCommand_armaPlay::execute() load [N]` and posts the message `0x8002` that makes the engine anew (**confirmed** by code).
  From the main menu the save is read within the engine's constructor (its log's `cEngine::cEngine() opening 'load-screen'!`, then `---LOADING SAVEGAME.PAK`), and the engine's loading flag (`+0x54` bit `0x10000` of `0xAD6EF8`) never showed in polls through such a load of about 0.7 s (**seen**); that the engine's pointer is still 0 while its constructor runs is a **hypothesis**.
  A save of another version asks nothing and shows `UI_BUSY_SAVEGAME_VER` with a Cancel alone.
- **Its sounds**: none (seen, `playSFX` traced): its buttons hold `UI_CLICK01`, which their own input plays, but the window never gives them its events.

## The options window (`UI_WND_OPTIONS`, `cUI_Options`)

**Seen**: docs/re/evidence/menus.md, "The options window opened from the main menu".
Status: **confirmed** means read in code; **hypothesis** and **estimate** as marked.
All places are pixels of the 1024 × 768 screen; "image N" is the entry N of the interface's images' table at `0x9ECEB0` (docs/02 §11), its atlas and texel rectangle given where it first appears.
The fonts are the font table's entries counted from 1 (`0xA1CDB4`, entries of `0x44` bytes): font 1 is AntiquaSSK 13, font 3 AntiquaSSK 16, font 7 AntiquaSSK 8 (**confirmed** by the table's bytes; their sizes in pixels, 17, 21 and 11 to the em, and the font 1's `tmHeight` of 20, in docs/re/interface.md, "The wrapped texts' lines (`cFontTTF2`)").

### The window, its openings and closings

- The class is `cUI_Options` (RTTI `.?AVcUI_Options@@`), a `cUI_Window2`, its vtable `0x897078` (**confirmed**):
  the constructor `0x716D30` (an object of `0x1B8` bytes), which calls the layout `0x718CA0` and hides the window (its flags 5 cleared);
  the input `0x7172F0` (slot 4); the show and hide `0x717040` (slot 9); Escape's action `0x717180` (slot 13); Enter's the base window's `0x724B50` (slot 14, returns 0 and does nothing; "Portal selection (modes 5 and 6)" above);
  the draw `0x716E00` (slot 17, called by the base window's draw); the settings read into the controls `0x718660` (at every show); the settings written `0x717C20` (at OK).
- Its rectangle is the whole screen, (0, 0)–(1023, 767), 1024 × 768 (`0x6A57C0` with 0, 0, `0x3FF`, `0x2FF`; **confirmed**).
- Two windows are made, each with the same constructor (**confirmed**):
  the game's, by `cUI_Manager_createGameWindows` (the call at `0x75A014`), kept at the manager's `+0xBC`;
  the menus' own, by `0x75A480` (the call at `0x75A5CE`), kept at `+0x138`.
- The UI events that show and hide a window by its name are the kinds `0x11` (show) and `0x12` (hide), sent through the kernel as `cEvent` with the name, then `cEventUI2` kind 5 (**confirmed** by their uses below: the key O shows the window with `0x11` and, while it shows, hides it with `0x12`).
- The openings (**confirmed**):
  - the main menu's Options item (its label `UI_LABEL_OPTIONS`, made by the main menu's layout `0x713670` at `0x7141C1`) carries two events: hide `UI_MAINMENU` (`0x71404F`) and show `UI_WND_OPTIONS` (`0x7140D4`), which reach the menus' window;
  - the menu over a game's Options (`0x6BBBD0`) carries three: show `UI_WND_OPTIONS`, the event `0x12` of the taskbar's `UI_TB_OPTIONS` (**hypothesis**: the button let up) and hide `UI_WND_ESCMENU`;
  - the key O in a game: `cUI_Manager_receiveEvent`'s key switch (`0x757E46`: the key upper-cased less `'C'`, its bytes at `0x758DAC`, its jumps at `0x758D80`) sends O to `0x758024`, which shows the game's window where it was made.
    The switch is reached only while neither the saves' window (`+0xAC`) nor the options (`+0xBC`) shows and `cUI_NetworkInfo`'s network flag `0x17EA344` is 0 (what sets it is unread; docs/re/interface.md, "Its toggle and its end");
  - the key O again while the window shows hides it (`0x758798`: the window at `+0xBC` shown and the upper-cased key `0x4F`), writing nothing, as Cancel.
- Its show (`0x717040` with 1, **confirmed**): `0x718660` sets every control from the settings ("What each control reads and writes" below); outside a network game (the byte `0x182EBEC`) the game's time stands (`0x6413E0(1)`, `0x641720(1)`, as the busy dialog's pause, docs/re/menus.md); where the dword `0xAD6EF8` is set, the engine event `0x12` with the value 0 is sent (not traced).
  Its hide (`0x717040` with 0): the time goes on (`0x6413E0(0)`, `0x641720(0)`) and the engine event `0x12` with 1.
  Setting or clearing a control's flag 1 calls its show and hide (`0x732550`, `0x7325C0`), so every way of hiding the window unpauses the game.
- The closings (**confirmed**):
  - OK (`UI_BTN_OK`): `0x717C20` writes the settings ("What each control reads and writes" below), then the window sends show `UI_MAINMENU` and hide `UI_WND_OPTIONS` (`0x717713`–`0x717965`);
  - Cancel (`UI_BTN_CANCEL`): the same two events, nothing written (`0x71796C`–`0x717BC1`);
  - Escape (`0x717180`): the window clears its own flags 5 (hides) and, the byte `+0x154` being 0, sends show `UI_MAINMENU`; nothing is written.
    The constructor sets `+0x154` to 0 and no code writes it again (a scan of the byte stores at `+0x154`), unlike the saves' window, whose game instance gets 1.
  - Out of a game the main menu comes back.
    In a game no window is named `UI_MAINMENU` (only `0x75A480`, the menus' manager, makes one), so the game goes on with no menu over it (**seen**: OK, Cancel, Escape and the key O again each left the game going on with no menu, whether opened by the key O or by the menu over a game's Options).

### The controls

#### How the controls work

- A control's flags (`+0x10`, **confirmed**): 1 shown, 4 takes input, `0x10` checked or pressed, `0x8000000` the hover glow (below); a static text's `0x80000` centres its words, `0x100000` puts them against the right edge, neither against the left (`0x754140` turns them into the font's draw flags 1 and 4).
- The labels are `cUI_StaticText64` (vtable `0x897700`, draw `0x754140`), made by the window's `0x7254C0` with a name, a rectangle, a text of `global.res` by its key, a font, flags and a colour; every label of this window is white (`0xFFFFFFFF`) and has no colour of its own under the cursor (its flag `0x400` unset); the words start at the rectangle's top row and are not clipped (**hypothesis** for the clipping: the detail's label is 64 wide and its words run past it in the frame).
- The ticks and the round choices are `cUI_Button2` (the constructor `0x72A8F0`, vtable `0x897308`, the input `0x72B560`, the draw `0x72B700`), made with the flags `0x8000005`, each the size of image 323, 35 × 36:
  - drawn as image 323 (`GUI_main_12.TGA` (220, 58)–(254, 93), an orb with a yellow tick) while its flag `0x10` is set, and as image 272 (`GUI_main_12.TGA` (1, 77)–(35, 112), a plain blue orb) while it is clear (the draw takes the texture `+0x80` and the coordinates `+0x54`–`+0x60` for a set flag, `+0x84` and `+0x64`–`+0x70` for a clear one; the layout puts image 323's in the first pair and image 272's in the second; **confirmed**, and the frame's ticked orbs, the third detail's and the sound's among them, agree with the installation's `DETAILLEVEL` 2 and `SOUND` 1);
  - a left press inside it plays its sound (`+0x18`, `UI_CLICK01` 7000, docs/re/sound.md) and turns its flag `0x10` over (`0x72B560`);
  - the hover glow (`0x731F00`, `0x732220`, flag `0x8000000`): while the cursor is over it, the control is drawn again 49 times, moved −6 to 6 in steps of 2 along each axis, at alpha ⌊0.3 · 12.75⌋ = 3, with state `0x10` on (`DESTBLEND ONE`; docs/re/interface.md, "The buttons (`cUI_Button2`, `0x72B700` draw, `0x72B560` input)"); on < 32-bit displays alpha is 16 and steps 4 (**confirmed**).
- The window's input (`0x7172F0`, **confirmed**) gives the event to the four sliders first, then to the choices; each control's own input turns its tick over, and for the four groups of round choices the window then sets the pressed one's flag `0x10` and clears the others', so one of a group always holds (a press on the ticked one leaves it ticked).
  The order: the base window's own input (`0x726FF0`), the four sliders (the first that takes the event stops the others), the detail's, the quality's, the collect's and the data flow's groups; then, only where neither the base window nor a slider took the event, the ticks of the atmospheric animation, sound on, follow, fog of war and autosave; then OK and Cancel; FSAA and violence (this one only while it takes input, its flag 4) last, again only where nothing took it before.
- The sliders are `cUI_Scrollbar` (the constructor `0x752210`, vtable `0x897664`, the input `0x752A60`, the draw `0x752EE0` not read; **confirmed** unless marked):
  - `0x752670` lays a horizontal slider (wider than high) out of four images: image 263 (`GUI_main_12.TGA` (1, 1)–(37, 37), a round "−" button) at its left edge, 37 × 37; image 265 ((80, 1)–(119, 37), a round "+" button) against its right edge, 40 × 37; image 264 ((40, 1)–(77, 37), the bar) over (x + 37, y), (w − 77) × 37 (kept at `+0x1B0`; **hypothesis** that the draw stretches it over that); image 262 ((121, 1)–(150, 37), the knob), 30 × 37, its top at y + h/2 − 18;
  - the knob runs over the inner track from x + 52, w − 107 wide (the bar less the knob's width, its half at each end);
  - `0x753070` sets the number of positions `n` (126 for the volumes, 255 for the transparency); the place is a fraction `f` from 0 to 0.9999 (`+0x8C`), the position `⌊f · n⌋` held below `n` (`0x753430`), set as `p / n` (`0x7533B0`);
  - a left press on "−" takes one position off (none below 0), on "+" adds one (up to 0.9999); a press anywhere else on the slider puts the knob at the point, `f = (x − inner x) / inner width` held to 0 … 0.9999 (`0x7530C0`);
  - the wheel over it moves one position, its direction by the bit `0x80` of the event's byte `+0x11` (which way raises it not read); the keys Page Up and Page Down move 5, Home to 0 and End to the last;
  - while the left mouse button is held (`0x655920`, bit 8 / `0x100` of the mouse's state; **confirmed**), the window's draw `0x716E00` sends each of the four sliders a press at the cursor every drawn frame, so a held "−" or "+" moves one position a frame and a held press on the bar drags the knob after the cursor;
    **Seen**: docs/re/evidence/menus.md, "Holding the plus button on an options slider".
  - the sliders play no sound (no call of `playSFX` in `0x752A60`).

#### The panels' controls

Every rectangle is (x, y) w × h; "right-aligned" and "centred" are the label flags above; the labels' font is 3 unless marked.

**Graphic settings** (the box (64, 64) 384 × 128):

| Control (name) | Class | Rectangle | Look, text |
|---|---|---|---|
| `UI_LABEL_GFXDETAIL` | label | (64, 116) 64 × 16, left | `UI_CFG_GFX_DETAIL` |
| `UI_BTN_DETAILSETTING_1` (`+0x160`) | round choice | (416, 56) 35 × 36 | images 323 / 272 |
| `UI_LABEL_DETAILLOW` | label | (272, 60) 128 × 16, right-aligned | `UI_CFG_LOW` |
| `UI_BTN_DETAILSETTING_2` (`+0x164`) | round choice | (416, 93) | |
| `UI_LABEL_DETAILMID` | label | (272, 97) 128 × 16, right-aligned | `UI_CFG_MEDIUM` |
| `UI_BTN_DETAILSETTING_3` (`+0x168`) | round choice | (416, 130) | |
| `UI_LABEL_DETAILHIGH` | label | (272, 134) 128 × 16, right-aligned | `UI_CFG_HIGH` |
| `UI_SLIDER_TRANSPARENCY` (`+0x1B4`) | slider, 255 positions | (260, 167) 192 × 32 | images 263, 265, 264, 262 |
| `UI_LABEL_MAPTRANS` | label | (66, 167) 192 × 32, left | `UI_CFG_MAPTRANS` |

**Sound volume** (the box (544, 64) 384 × 128); the three sliders have no name of their own, their labels are named after them:

| Control | Class | Rectangle | Look, text |
|---|---|---|---|
| SFX (`+0x1A8`) | slider, 126 positions | (648, 64) 288 × 32 | images 263, 265, 264, 262 |
| `UI_SLIDER_SFX` | label | (504, 68) 128 × 16, right-aligned | `UI_CFG_SFX` |
| speech (`+0x1AC`) | slider, 126 positions | (648, 112) 288 × 32 | |
| `UI_SLIDER_VOICE` | label | (504, 116) 128 × 16, right-aligned | `UI_CFG_SPEECH` |
| music (`+0x1B0`) | slider, 126 positions | (648, 160) 288 × 32 | |
| `UI_SLIDER_MUSIC` | label | (504, 164) 128 × 16, right-aligned | `UI_CFG_SOUND` |

**Auto-collect** (the box (64, 288) 384 × 128; its separator at the row 310):

| Control | Class | Rectangle | Look, text |
|---|---|---|---|
| `UI_LABEL_ANIM` | label | (80, 278) 320 × 16, left | `UI_CFG_ANIM` |
| `UI_BTN_COLLECTANIM` (`+0x178`) | tick | (416, 276) 35 × 36 | images 323 / 272 |
| `UI_LABEL_COLLECT` | label | (80, 368) 320 × 16, left | `UI_CFG_COLLECT` |
| `UI_BTN_COLLECT1` (`+0x16C`) | round choice | (416, 330) | |
| `UI_LABEL_COLLECT1` | label | (272, 334) 128 × 16, right-aligned | `UI_CFG_AUTO_ALL` |
| `UI_BTN_COLLECT2` (`+0x170`) | round choice | (416, 367) | |
| `UI_LABEL_COLLECT2` | label | (272, 371) 128 × 16, right-aligned | `UI_CFG_AUTO_UNIQUE` |
| `UI_BTN_COLLECT3` (`+0x174`) | round choice | (416, 404) | |
| `UI_LABEL_COLLECT3` | label | (272, 408) 128 × 16, right-aligned | `UI_CFG_AUTO_GOLD` |

**Sound options** (the box (544, 288) 384 × 128; its separator at the row 310):

| Control | Class | Rectangle | Look, text |
|---|---|---|---|
| `UI_LABEL_SNDPLAYBACK` | label | (560, 278) 320 × 16, left | `UI_CFG_SOUNDPLAYBACK` |
| `UI_BTN_SOUNDONOFF` (`+0x18C`) | tick | (896, 276) | images 323 / 272 |
| `UI_LABEL_SNDQUALITY` | label | (560, 368) 320 × 16, left | `UI_CFG_SOUND_QUALITY` |
| `UI_BTN_SNDQ_LOW` (`+0x190`) | round choice | (896, 330) | |
| `UI_LABEL_SNDQ_LOW` | label | (752, 334) 128 × 16, right-aligned | the text `UI_BTN_SNDQ_LOW` |
| `UI_BTN_SNDQ_MID` (`+0x194`) | round choice | (896, 367) | |
| `UI_LABEL_SNDQ_MID` | label | (752, 371) 128 × 16, right-aligned | the text `UI_BTN_SNDQ_MID` |
| `UI_BTN_SNDQ_HIGH` (`+0x198`) | round choice | (896, 404) | shown only where `0x692B60` answers yes |
| `UI_LABEL_SNDQ_HIGH` or `UI_LABEL_SNDQ_NO3D` | label | (752, 408) 128 × 16, right-aligned | the text `UI_BTN_SNDQ_HIGH`, or, where `0x692B60` answers no, `UI_LABEL_SNDQ_NO3D` and the choice hidden (its flags `0x8000005` cleared) |

`0x692B60` is not read (**hypothesis**: whether the sound library found a 3D provider; the frame, with no 3D card, shows the line `UI_LABEL_SNDQ_NO3D` and no orb).

**Other options** (the box (64, 512) 384 × 160):

| Control | Class | Rectangle | Look, text |
|---|---|---|---|
| `UI_BTN_FOLLOW` (`+0x184`) | tick | (416, 507) | images 323 / 272 |
| `UI_LABEL_FOLLOW` | label | (80, 511) 320 × 16, left | `UI_CFG_AUTOFOLLOW` |
| `UI_BTN_AUTOSAVE` (`+0x1A0`) | tick | (416, 544) | |
| `UI_LABEL_AUTOSAVE` | label | (80, 548) 320 × 16, left | `UI_CFG_AUTOSAVE` |
| `UI_BTN_EXPLOREMAP` (`+0x19C`) | tick | (416, 581) | |
| `UI_LABEL_EXPLORE` | label | (80, 585) 320 × 16, left | `UI_CFG_EXPLORE` |
| `UI_BTN_VIOLENCE` (`+0x188`) | tick | (416, 618) | hidden (flags 5 cleared) where `VIOLENCE` is 2 |
| `UI_LABEL_VIOLENCE` | label | (80, 622) 320 × 16, left | `UI_CFG_VIOLENCE`, made only where `VIOLENCE` is present and not 2 (`0x81A180`, which, where the key is missing, writes 0 and answers no, so a file without the key hides the option for the window's life) |
| `UI_BTN_FSAAFILTER` (`+0x1A4`) | tick | (416, 655) | |
| `UI_LABEL_FSAAFILTER` | label | (80, 659) 320 × 16, left | `UI_CFG_FSAA_FILTER` |

**Multiplayer** (the box (544, 512) 384 × 64):

| Control | Class | Rectangle | Look, text |
|---|---|---|---|
| `UI_LABEL_LANSPEED` | label | (560, 535) 320 × 16, left | `UI_CFG_LANSPEED` |
| `UI_BTN_NETSPEED_LOW` (`+0x17C`) | round choice | (896, 512) | images 323 / 272 |
| `UI_LABEL_NETSPEED_LOW` | label | (752, 516) 128 × 16, right-aligned | `UI_CFG_AB_DSL` |
| `UI_BTN_NETSPEED_HIGH` (`+0x180`) | round choice | (896, 549) | |
| `UI_LABEL_NETSPEED_HIGH` | label | (752, 553) 128 × 16, right-aligned | `UI_CFG_AB_ISDN` |

**The foot**: `UI_BTN_CANCEL` (`+0x158`) at (604, 644) and `UI_BTN_OK` (`+0x15C`) at (804, 644), each `cUI_Button2` of the flags 5 (no glow), 95 × 37 (image 281's width 38 times 2.5, its height 37), their words `UI_CANCEL` and `UI_OK` ("The panels, the background and the buttons' looks" below).

Every place above is **confirmed** in `0x718CA0` and agrees with the frame (the ticks' orbs, the right-aligned words ending at the columns 400 and 880, the sliders' "−" and "+").

### What each control reads and writes

- The settings are `Settings.cfg`'s keys in a store in memory (the object `0x182EE78`, its store at `0x182EE88`): each getter (those named below, `0x819C00` to `0x81F0D0`) reads its key from the store every call (`0x662F60`) and, where the key is missing, writes its default (`0x662DF0`) and answers it (**confirmed**).
- At OK, `0x717C20` writes each key into the store (`0x662DF0`) and then writes the whole file at once (`0x662AD0`: one line `KEY : value` a key; **confirmed**).
- At every show, `0x718660` sets the controls from the store; so whatever was not confirmed by OK is gone at the next opening (**confirmed**).

| Control | `Settings.cfg` key (getter, default where missing) | Values | Written at OK | When it takes effect |
|---|---|---|---|---|
| detail low / medium / high | `DETAILLEVEL` (the byte `0x182EE78`, statically 2 at `0x8185F0`, overridden if present by `loadSettings` `0x814152`, clamping `>= 3` to `2`) | 0, 1, 2 | the key and the byte (`0x717DB3`–`0x717EF9`) | at OK: every reader reads the byte when it runs ("What the settings change in play" below) |
| map transparency | `MINIMAP_ALPHA` (`0x81B8A0`, 127) | 0–254 | the slider's position (`0x81BA50`) | at OK: the overview map's render reads it every frame (`0x6C6CF2` in `0x6C6C50`), its show too (`0x6C7330`) |
| SFX, speech, music | `SFXVOLUME`, `VOICEVOLUME`, `MUSICVOLUME` (`0x81AEC0`, `0x81ACE0`, `0x81B0A0`, 64) | 0–125 | the sliders' positions | at once while dragged: `0x716E00` gives the sound system `p / 126` (`0x677A60` the effects', `0x677FB0` the speech's, `0x677750` the music's) at every step; at the start `initApp` gives it the key's value times 1/128 (`0x8906F8`), 0.5 where missing |
| atmospheric animation | `PICKUPANIM` (`0x81A690`, 1) | 0, 1 | the tick | at OK |
| collect everything / gold and uniques / gold | `PICKUPAUTO` (`0x81A4E0`, 0) | 0, 1, 2 | the choice | at OK |
| sound | `SOUND` (`0x819C00`, 1; it first passes the key `SOUND3D` to `0x6634C0`, **hypothesis**: dropping an old key) | 0, 1 | the tick | at once at the click: the window gives the sound system `0x6902F0(not on)`, `0x678180(on)` and `0x6781A0(on)` (`0x717696`); at the start `initApp` gives `0x6902F0(not SOUND)` |
| sound quality low / all effects / 3D | `SOUNDQUALITY` (`0x819E20`, 2) | 0, 1, 2 | the choice | at OK, where it changed: `0x6780C0(quality)` (`0x7182A7`); at the start `initApp` (`0x81727B`) |
| follow opponents | `AUTOTRACKENEMY` (`loadSettings` `0x813CB0` writes 1 when missing; getter `0x81A330`'s missing-key fallback 0 is unreachable after `loadSettings`) | 0, 1 | the tick | at OK |
| autosave | `AUTOSAVE` (`0x81B6F0`, 0; it answers yes the once it writes the default, docs/re/saves.md) | 0, 1 | the tick | at OK |
| fog of war on the map | `EXPLOREMAP` (`0x81B540`, 1) | 0, 1 | the tick | at OK |
| violence | `VIOLENCE` (`0x819FD0`, 0) | 0, 1; 2 hides the option | the tick, only where `VIOLENCE` is not 2 (`0x81A180`) | at OK |
| FSAA filter | `FSAA_FILTER` (`0x81C870`, 0) | 0, 1 | the tick, then `0x81C870` refreshes the settings object's cached byte `+2` | at OK |
| data flow DSL / modem | `NETWORK_SPEEDSETTINGS` (`0x81F0D0`, 2) | 2 DSL (`+0x17C`), 1 modem (`+0x180`); another value ticks neither | the choice and `setNetSpeedMode` with the same number | at OK |

- The radio groups are set at the show from the values 0, 1 and 2 in order (detail, collect, quality); the transparency's and the volumes' positions from their numbers (`0x7533B0`), the volumes' read as text and turned to numbers (`0x84B24A`) (**confirmed**).
- What Cancel (and Escape, and O) restores: the store and the file keep their values, and the next show sets the controls from them.
  The volumes dragged and the sound's tick act on the sound system at once, and neither Cancel, Escape, O nor the hide sets them back, so the running game keeps the dragged volumes and the sound's state until the next start, when the file's old values are loaded anew (**confirmed** by the absence of any call in those paths; **hypothesis** that the difference is heard).
- The volume's scale differs between the two paths: the window gives `p / 126`, the start `p / 128`, so the loudest position, 125, is 0.992 while the window is open and 0.977 after a restart (**confirmed**).
- No control writes `SCREEN_QUAKE`, `SHOW_ENEMYINFO`, `WARNING_LEVEL` or the other keys of the file: `0x717C20` writes the fifteen above alone (**confirmed**).
- `DEFAULT_SKILLS` (`0x81F5F0`, 1) is one of those keys, read as a game starts from the main menu alone; at 0 a new hero starts with no skill and two to learn (docs/re/character.md, "The setting `DEFAULT_SKILLS`").
- The window's own sounds: every `cUI_Button2` (the ticks, the choices, OK and Cancel) plays `UI_CLICK01` as pressed; (**seen**: a sample started at a tick's press and at Cancel's, none at a slider's);
  The sound quality's choices play a second `UI_CLICK01` from the window (`0x7172F0`, at `0x717466`, `0x7174D7` and `0x717547`): low and medium where the sound manager's 3D-active byte `+0x80` (updated on OK by `0x717C20` → `0x6780C0` → `0x6928B0`) is 1, and 3D where it is 0 (**confirmed**).
  **Seen**: in 2D mode (`+0x80` 0), clicking low and all-effects quality each played `7000` once (docs/re/evidence/sound.md, "Options sound quality clicks in 2D mode").

### What the settings change in play

- **`DETAILLEVEL`**: the byte `0x182EE78` is read 118 times in the code (**confirmed** by code):
  - liquids' animation at 1 or more (`0x62E138`), clear waters' second layer at 2 (`0x62DD56`; docs/re/liquids.md), and non-zero water ambient-loop updates through `0x690690` at 2 alone (`0x62DD00`, with count 0 still sent whenever no liquid cell is drawn; docs/re/sound.md, "Ambience");
  - statics' shadow list at 1 or more (`0x62BA03`), models' shadows at 1 or more else shadow dots (`0x407960`), arrow (`0x5BAF79`, `0x5BAF00`) and chest (`0x5C97B0`) shadows above 0 with no dots, flagged items' `cGranny::renderComplex` while not 0 (`0x44A8C0`), and orthographic item draw (`0x40E9C0`) flagged-type effects (`0x40F270`) above 0 (`0x40EA06`; docs/re/drawing.md);
  - weather (`0x4190D0`) draws rain, fog and snow above 0 (`0x4191CB`, `0x419325`, `0x419690`; docs/re/weather.md);
  - 30 farm and wild animal types left out of sectors at 0 (types 513 to 516, 520 to 528, 530 to 533, 540, 541, 544, 560 to 563, 565, 566, 589, 590, 592 and 593 by the byte table from 513 at `0x47F774`, removed unless the record has `08` in single-player; docs/re/spawning.md);
  - `CreateNPC` during an `Enter` spawns unnamed non-hostile creatures only while `0x182EE78` is non-zero (`0x482DF0`; docs/re/netscript.md, "Spawns and markers");
  - corpses vanish after 20, 5 or 2 s at 2, 1 or 0 (`0x53FB9A`), a nearby soulcatcher shifts the death stamp back 18, 3 or 1 s (`0x53E889`–`0x53E8F0`), and hidden corpses are destroyed after 25, 10 or 7 s (`0x553DC0`; docs/re/fight.md, "The bodies' end");
  - effects' readers in `0x76B896`–`0x7C71C0` scale emission intervals by 1.0, 1.5 or 2.2 at 2, 1 or 0 (with exceptions in docs/re/effects.md, "The emission").
    Other readers in that range gate non-interval effects such as the three spike classes' shadows at 2 alone (`0x7C03A3`, `0x7C0BB3`, `0x7C46C8`, `0x7C46FD`; docs/re/effects.md, "The effects' models' shadows") and `cParticleSystem_smallfire` variant 2 particles at 2 alone (`0x79F7D0`; docs/re/effects.md);
  - items' glitter (`sdk_GLOW`, `0x408B70` at `0x408E06`; docs/re/items.md) and event sparks (`0x409D00` at `0x409F96`; docs/re/containers.md) count 8 sparks at 2, 5 at 1 and 3 at 0;
  - the menus' water's steps, drops and highlights stop at 0 and its reflection stops below 2 ("The water" above).
- **`MINIMAP_ALPHA`** (the map's transparency): the overview map (Tab) reads it at its show (`0x6C7330`, keeping 255 − the value at `+0x15C`) and in its render (`0x6C6C50`, the call at `0x6C6CF2`), which draws the sectors at the alpha 255 − the value, the lens raising an alpha below 96 to 96 (docs/re/maps.md); so the slider's left end is opaque and its right end the most transparent (**confirmed**).
- **`PICKUPAUTO`** (the collect modes): the Collect's filter `0x4EC330`: 0 every item, 1 gold, runes, certain potions and the items above a bar of quality by the hero's level, 2 gold alone (docs/re/items.md).
- **`PICKUPANIM`** (the atmospheric animation): the hero's pick-up clip (`0x4EC560`, `0x53A170`, `0x5368E6`…; without it the items are taken at once, docs/re/items.md) and the mount's and the dismount's clips (docs/re/horses.md).
  The setting's getter (`0x81A690`, which looks the name up) has 14 callers, in `0x4EC560`, `0x53A170`, `0x5368E6` to `0x536967` and the options' `0x718660`, and none in the scripts' records (**confirmed** by code).
  The statues' power-up (`Partikel`'s form of two numbers, `0x4A9502`) stops the hero and orders its clip 172 itself (`0x4A9555`–`0x4A9573`, unless it rides, `+0x14` bit 2), so the hero kneels at a statue with the setting off too (**confirmed**; **seen**, docs/re/evidence/menus.md, "Statue power-up kneel with PICKUPANIM off").
- **`AUTOTRACKENEMY`** (follow opponents with the mouse): `cEngine_scrollViewAndWarpCursor` (`0x6105B0`) reads it as the view scrolls by the hero (**confirmed**).
  With it on, none of the three blocking windows open, and the local hero (`0x603E30`) walking (action `+0x150` 1) toward a target (`+0x104` in AI states 4 melee or 8 ranged, `+0x158` in states 6 spell or 11 combat art; docs/re/ai.md), it moves the system cursor by the view's scroll (`GetCursorPos`, `SetCursorPos`) so the cursor stays on the foe.
  The three windows tested by `0x75A8B0`, `0x75A8D0` and `0x75A890` are the manager's `+0xAC` (saves), `+0xBC` (options) and `+0x94` (`cUI_Megamap`, the world map; docs/re/window.md, "A press's way through the windows").
- **`EXPLOREMAP`** (the minimap's fog of war): `0x638F30`; the overview's unexplored ground opaque black with 1, half black with 0 (docs/re/maps.md).
- **`FSAA_FILTER`**: cached at the settings object's `+2` (`0x81C870`, read by `0x81CA30`), read by two draws of the client (`0x62E410` at `0x62EC75`, `0x62FF60` at `0x6308AD`); when on, they move a quad's texture coordinates in by 1/256 at each edge (`0x89208C`) (**confirmed**; **hypothesis**: the ground's tiles, against the seams that the anti-aliasing shows, docs/09-ecosystem.md).
- **`SOUND`**: read at the start (`loadSettings` `0x81520B`, `initApp` `0x817285`) and given to the sound system as a mute (`0x6902F0`); the tick acts at once ("What each control reads and writes" above).
- **`SOUNDQUALITY`**: given to the sound system at the start and at OK (`0x6780C0`) and read by its start (`0x676200`, which logs it); 2 with the DirectSound3D hardware provider places the samples in 3D (docs/re/sound.md).
  At 0 it silences creatures' voices and idle noises, footsteps, objects' opening and closing, fires' and water's loops, the quake's rumble, hero's breath, fight comments, foes' flight comment (`0x68D571`) and refused-quest line (docs/re/sound.md, "The quality (`SOUNDQUALITY`)"; **confirmed** by code).
  It also silences the critical hit cry (`0x6852B0`) and hero death (`MUSIC_DEATH`, `ENEMYKILLME`, fight-music end and peace-stream turn at `0x6852E2`), all of which play at 1.
- **`NETWORK_SPEEDSETTINGS`**: read by the network's `0x7EDEA0`, set by `setNetSpeedMode` at OK (not traced).
- **`AUTOSAVE`** and **`VIOLENCE`**: docs/re/saves.md and docs/re/effects.md, "The blood fountain".

### The panels, the background and the buttons' looks

- **The background** (**confirmed**): twelve statics `UI_STATIC_BG` of 256 × 256, the textures `UW_option_1_01.tga` to `UW_option_1_12.tga` (`texture.pak`'s `uw_option_1_01` …) whole, four to a row from (0, 0), rows 256 apart, each a static of the mode 5; the window covers the whole screen, so in a game the world is hidden under it (**seen**: the key O's window in a game).
- **The fills** (`0x725640`, **confirmed**): six rectangles of black at the alpha 159 (`0x9F000000`), each its box grown by 20 on every side: (44, 44) 424 × 168, (524, 44) 424 × 168, (44, 268) 424 × 168, (524, 268) 424 × 168, (44, 492) 424 × 200 and (524, 492) 424 × 104.
- **The panels' frames** (`cUI_Frame`, the constructor `0x73A7A0` with a name, a kind, a rectangle and flags; the images chosen by `0x73D860`, laid out by `0x73ADC0`):
  - the six boxes, kind 1 with the flags 1, `UI_FRAME_GFXSETTINGS` (64, 64) 384 × 128, `UI_FRAME_SNDVOLUME` (544, 64) 384 × 128, `UI_FRAME_AUTOCOLLECT` (64, 288) 384 × 128, `UI_FRAME_3DSOUND` (544, 288) 384 × 128, `UI_FRAME_GENERALSETTINGS` (64, 512) 384 × 160 and `UI_FRAME_INTERNET` (544, 512) 384 × 64.
    They use images 310 to 321 of `GUI_main_12.TGA`, the frame with its crest of the choice of the hero's panel, the menu over a game and the saves' window, drawn outside the box (**confirmed** the images; the pieces' places in `0x73ADC0`'s kind 1 are unread, **hypothesis** that they are the same code's);
  - the six titles' bars, kind 2 with the flags 1, `UI_FRAME_LABEL_GFXSETTINGS` (152, 32), `UI_FRAME_LABEL_SNDVOLUME` (632, 32), `UI_FRAME_LABEL_AUTOCOLLECT` (152, 256), `UI_FRAME_LABEL_3DSOUND` (632, 256), `UI_FRAME_LABEL_GENERAL` (152, 480) and `UI_FRAME_LABEL_INTERNET` (632, 480), each 200 wide (their box's x + 88 and y − 32, so centred over the crest): image 342 (`GUI_main_13.TGA` (165, 63)–(196, 94)) at the left, image 343 ((66, 63)–(97, 94)) repeated from x + 32 every 32 columns ⌊(w − 64)/32⌋ + 1 times (5 for 200), image 344 ((198, 63)–(229, 94)) last against the right end, each 32 × 32 at its own size (**confirmed**);
  - the two separators, kind 2 with the flags 4, `UI_FRAME_SEP_AUTOCOLLECT` (44, 310) and `UI_FRAME_SEP_SNDQUALITY` (524, 310), 424 wide: image 296 (`GUI_main_12.TGA` (152, 19)–(183, 35)), twelve of image 294 ((173, 1)–(204, 17)) and image 297 ((185, 19)–(216, 35)), 32 × 17 each, the pieces of `UI_STATIC_TEXTBAR` (**confirmed**);
  - the kind 2's other flags take 345, 343, 346 (flags 2) and 290, 291, 292 (flags 8), unused here.
- **The titles** (`0x7254C0`, **confirmed**): `UI_LABEL_GFX` (`UI_CFG_GFX_SETTINGS`), `UI_LABEL_VOLUME` (`UI_CFG_SOUND_VOLUME`), `UI_LABEL_PICKUP` (`UI_CFG_AUTOPICKUP`), `UI_LABEL_SND_Q` (`UI_CFG_SOUND_QUALITY_TITLE`), `UI_LABEL_VARIOUS` (`UI_CFG_VARIOUS`) and `UI_LABEL_WAN` (`UI_CFG_WAN`), each in its bar's rectangle (200 wide, as high as its box, its words from the bar's top row), font 7, white, centred.
- **OK and Cancel** (**confirmed**): image 281 (`GUI_main_12.TGA` (47, 39)–(84, 75)) stretched over the rectangle, image 280 ((1, 39)–(45, 75), 45 wide) left of it and image 282 ((88, 39)–(133, 75), 46 wide) right of it, the same three for the pressed state (`0x72B460(280, 282, 280, 282)`, both textures image 281's), so there is no pressed look; the words in the font 1, centred along the button, their rectangle's top 3 rows above the button's middle less half the font's `tmHeight` (`0x72B4B0(0, −3)`; "The buttons' words (`cUI_Button2`)" below), white (`+0xA8`), `0xFFFFFF80` under the cursor (`+0xAC`), `0xFF7F7F7F` when not enabled; no glow (the flags 5).
  So Cancel's ends span the columns 559 to 744 and OK's 759 to 944, the rows 644 to 680, as the frame shows.
  **Seen**: docs/re/evidence/menus.md, "Options OK and Cancel button words measured on a frame".
- The ticks' and the choices' looks: images 323 and 272 and the hover glow ("How the controls work" above).

### Open

- The kind 1 frame's pieces' places in `0x73ADC0` (taken from the choice of the hero's panel; unread).
- The slider's draw (`0x752EE0`): where exactly the knob is drawn for a fraction (**estimate**: its middle at the inner track's x + f · width, which the frame's knobs at the volumes 0 agree with to a few pixels).
- What the engine event `0x12` sent at the show and hide where `0xAD6EF8` is set does.
- What sets `cUI_NetworkInfo`'s network flag `0x17EA344`, which keeps the key O (and the others of the switch) from the manager (docs/re/interface.md, "Its toggle and its end").
- `0x692B60`'s test for the 3D choice.
- `NETWORK_SPEEDSETTINGS`' reader `0x7EDEA0` and `setNetSpeedMode`.
- Whether the live volume kept after Cancel is heard in the running original (docs/re/sound.md, "The volumes").
- Whether the pristine GOG 2.28 installer's shipped `Settings.cfg` sets `SOUNDQUALITY : 1` or omits it (leaving `0x819E20`'s default `2`), since `goggame-1207658688.hashdb` does not hash `Settings.cfg` and `Config.exe` does not write `SOUNDQUALITY`.

## The buttons' words (`cUI_Button2`)

**Confirmed** by code unless marked otherwise; **seen**: docs/re/evidence/menus.md, "The buttons' words measured in the saves' and options windows".

- A `cUI_Button2` keeps its word's text (`+0xA4`) and font (`+0xA0`), which `0x72B4D0` sets, its word's offset in columns (`+0xB0`) and rows (`+0xB2`), which `0x72B4B0` sets, and its word's colours, plain (`+0xA8`) and under the cursor (`+0xAC`), which `0x72B490` sets.
- Its draw (`0x72B700`, the word at `0x72C16F`–`0x72C2A4`) takes the button's rectangle (x, y, w, h) (`0x732350`), moves it by the offset (dx, dy), and puts the word's rectangle's top at T = y + dy + ⌊h/2⌋ − ⌊H/2⌋, where H is the font's virtual `+0x28` asked with `A`, which answers the font's `tmHeight` whatever the character (`0x651780`): 20 for the font 1 (docs/re/interface.md, "The wrapped texts' lines (`cFontTTF2`)").
  The word's rectangle keeps the button's width and height, and the font's pen (its virtual `+0x18`, `0x64E9C0`) writes the word centred across it (the flag 1), its glyphs' cells from the rectangle's top row.
  The cursor's test for the lit colour (`0x72C1C1`–`0x72C241`) uses that word-draw rectangle `[x + dx, x + dx + w] × [T, T + h]` (inclusive, 2–5 px below `[y, y + h]` for font 1), while click hit-testing (`0x72B560`, `0x732420`; docs/re/window.md, "A press within a window") tests the unshifted `[x, x + w] × [y, y + h]` (inclusive).
  The top 2–5 px of a button therefore click without lighting, and the 2–5 px below it light without clicking (**confirmed**; **seen**, docs/re/evidence/menus.md, "cUI_Button2 hover rectangle is shifted downward relative to click hit-test").
  A button that takes no input (its flag 4 clear) draws its word `0xFF7F7F7F` (**confirmed**).
- The offsets the windows give (the calls of `0x72B4B0`): `(0, −4)` the saves' window's four buttons (`0x71EFE0`, at `0x71F751`, `0x71F81F`, `0x71F8EF` and `0x71F9BA`), the choice of the hero's buttons (`cUI_Character`'s layout `0x710270`, at `0x710954`, `0x710ADC` and `0x710C4F`), and the busy dialog's (`0x722500`, at `0x7228C5`, `0x722B20` and `0x722C06`).
  `(0, −3)` is given to the options window's OK and Cancel (`0x718CA0`, at `0x7198A6` and `0x719A23`) and to the credits' Cancel (`0x715ED3`–`0x715ED6`).
  The network's windows (`cUI_NetAccount`, `cUI_NetLan`, `cUI_NetLobby`, `cUI_NetLogin`, `cUI_NetPassword`) give rises of 3 and 4, not traced further.
- **Measured** on the frames, the font 1's letters stand alike under T in both windows: the ascenders' tops (`d`, `k`) on T + 4, the capitals' on T + 5, each of them an antialiased row before the first full one, the lower-case letters' tops on T + 10, and the feet of the letters without descenders on T + 18, the last full row, a faint antialiased row under it on T + 19.
  So the baseline lies between the rows T + 18 and T + 19, the feet 18 rows under the word's rectangle's top, as the choice of the hero's description's first line's foot stands 18 rows under its box's top ("The choice of the hero").
  The glyphs stand larger than 17 pixels an em (capitals 13 to 14 rows, lower case 9, about 18.4 pixels an em) and their baseline lies two rows lower than 17-pixel ascent alone would put it.
  This comes from `0x64E1D0` insetting `v0` by `+0.5/256` (`0x8906F0`) and `v1` by `−2.0/256` (`0x8906F8`), stretching 19.5 texels across the 22-pixel quad (`22/19.5 ≈ 1.128×`) and mapping GDI's 12 px capitals (`y = 5..16`) onto `T + 5` through `T + 18` (**confirmed**; **seen**, docs/re/evidence/interface.md, "Font glyph UV insets and overhead label height"; docs/re/interface.md, "The info lines (`cUI_TextLines`)").
- So a button's word has its feet on the row y + dy + ⌊h/2⌋ + 8 and its capitals from y + dy + ⌊h/2⌋ − 5:
  - the saves' window (h 32, dy −4): the feet on y + 20, the capitals from y + 7, the ascenders from y + 6, the lower case from y + 12.
    **Seen**: docs/re/evidence/menus.md, "The saves' window buttons' words measured on a frame".
    The button's frame has its top line on y + 2 and its foot's line on y + 25, so the ascenders' first row stands 4 rows under the top line and the feet 5 rows over the foot's line, no letter reaching either line.
  - the options window (h 37, dy −3): the feet on y + 23 and the capitals from y + 10, **measured** on Cancel and OK (y 644: from the row 654, the feet on 667); the frame's top line on y + 2 and its foot's lines on y + 27 and y + 29.
  - the choice of the hero (h 37, dy −4): the feet on y + 22, which the rows 720 of Back and Start Game (y 698) and 668 of Import (y 646) agree with ("The choice of the hero").
- The words stand centred on their buttons within half a pixel (**measured**): Load over the columns 848 to 883, Delete 844 to 888 and Back 849 to 881, about the buttons' middle column 866; Cancel 626 to 675 about 651.5 and OK 839 to 864 about 851.5.
- Not measured: the busy dialog's buttons (the rule above, from the code alone), and a word with a descender on these buttons (none of the words measured has one; the face's descenders, about 0.2 em, would take one some 4 rows under the baseline, to about the row y + 24 in the saves' window, a row over its foot's line: **estimate**).
