# The interface over the world: the bar and the portraits' column

Read from the GOG `Sacred.exe` 2.28 (the taskbar `cUI_Taskbar2`, the portraits' column `cUI_Mercenary`, their buttons and statics, and the interface's images' table) and measured on frames of the running original at 1024 × 768.
Status: **confirmed** on the code unless marked otherwise; "measured" means a composite of the atlases at the places below was compared pixel by pixel with a frame.
Implemented in `opensacred-convert` (`luau`, `tables`), `opensacred-data` (`luau`), `opensacred-formats` (`portraits`), `opensacred-game` (`art_burn`, `art_slots`, `bar`, `bar_tips`, `belt`, `blacksmith`, `bonus_list`, `compass`, `control_glow`, `followers`, `help_boxes`, `info_lines`, `kerning`, `labels`, `low_health`, `place_names`, `points`, `sets`, `sparkles`, `statistics`, `tables`, `tooltip`, `tooltip/art`) and `opensacred-rules` (`explored`, `minds/idle`, `mouths`, `quests`) (generated from the code's citations of this note).

All places are pixels of the 1024 × 768 screen.
`cUI_Manager_createGameWindows` (`0x759AF0`) makes `UI_WND_TASKBAR` at (0, 676, 1024, 92) and `UI_WND_MERC` at (932, 0, 92, 676); a control made with its window as the parent is placed relative to the window's corner, and the potions' belt, the clips and the taskbar's "+" are written in screen coordinates directly (both **measured**).
"Image N" is the entry N of the interface's images' table at `0x9ECEB0` (docs/02 §6.7).
In a game the manager's `+0xCC` holds a shown window more, a `cUI_NetPortrait`, 0 × 0 at (0, 0) (**seen**, docs/re/evidence/interface.md, "The interface's lists of a new Seraphim's bar and column"; what it draws not read).
Nothing writes its name, whose bytes are the heap's (docs/re/window.md, "The interface's controls").

## The images' table at run time

`0x761580` prepares all 1,887 entries (`0..=1886`, `0x9ECEB0` to `0xA139DC`, stride `0x54`) once after the textures load, walking fixed end addresses (`0xA13A14`, `0xA13A08`) without checking `+0x00` (**confirmed**):

- It adds 1 to the right and bottom edges (so they become exclusive), loads the TGA named in `char[32]` at `+0x08` to `+0x27` (`0x761592`), and keeps its 4-byte runtime texture handle at `+0x28` (`0x7615AF`, read at `0x65015D`).
- `+0x4C` and `+0x50` become the width and height, `right − left + 1` and `bottom − top + 1` of the table's numbers.
- The rectangle becomes texture coordinates over a 256-pixel atlas: left/256, top/256, (right + 1)/256 + 1/512, (bottom + 1)/256 + 1/512.
- `+0x3C`, `+0x40`, `+0x44`, `+0x48` are two anchor points in atlas pixels; each value not 0 is made relative to the rectangle's left or top.
  An entry whose `+0x04` is 9 gets both anchors at its centre (width/2, height/2) instead; the buttons and icons are of this kind.
  The bar's pieces use the first anchor's y as the piece's distance from its top to the bar's line (below).

Controls (`cUI_Static2`, `cUI_Button2`) keep their picture as a texture handle and four texture coordinates in the order left, right, top, bottom (`+0x54`, `+0x58`, `+0x5C`, `+0x60`), a button a second set at `+0x64` to `+0x70`.

## The bar (`cUI_Taskbar2`)

Built by `0x6DF590` with `0x6E4DF0` (the controls) and `0x6E0070` → `0x6E01F0` (the slots and the rail).
`n` below is the number of slots a side, 1 to 5, by the hero's level (`+0x3FE`) through the table at `0x95703C` (`0x57F890`): 1 below level 2, 2 from level 2, 3 from 8, 4 from 16, 5 from 30.
The bar checks the level whenever the mouse is tested against it (`0x6DFD60`) and rebuilds the slots and the rail when `n` changes.

### Elements

| Element | Rectangle (screen) | Images by state | What it does |
|---|---|---|---|
| Disc of day and night | an ellipse of 110 × 55 centred on (513, 710.5) | `GUI_daynightdisc.TGA` turned by the clock, `GUI_daynightalpha.TGA` over it unturned (below) | the time of day; hidden `UI_TB_DAYNIGHT` at (477, 680, 76 × 20) names tooltip 9915, which never shows |
| Disc's housing (`UI_STATIC`) | (397, 680), 231 × 87 | image 11, `GUI_main_03` (0, 169)–(230, 255) | the oval frame about the disc and the bar's centre, drawn over the disc (**measured**) |
| Rail, left end | (362 − 66n, 747), 103 × 20 | image 5, `GUI_main_03` (0, 56)–(102, 75) | decoration (**measured** for n = 1: x 296) |
| Rail, left middle | from the end's right edge to x 397, one piece after another | image 6 (0, 76)–(99, 93) at y 749 or image 7 (0, 94)–(99, 110) at y 750, each piece chosen by `rand() & 1` | decoration; none for n = 1 |
| Rail, right end | (570 + 64n, 747), 105 × 20 | image 8, `GUI_main_03` (0, 111)–(104, 130) | decoration (**measured** for n = 1: x 634) |
| Rail, right middle | from x 570 + 64n − 64 leftwards while x > 532, each piece at x then x −= its width | image 9 (0, 131)–(99, 149) or 10 (0, 150)–(99, 168) at y 748, by `rand() & 1` | decoration; one piece at x 570 for n = 1 (the frames' match is poor, **hypothesis** that it is image 9) |
| Weapon slots (left), i < n | (394 + 66(i − n), 691), 64 × 64 | orb 515 selected / 635 not, ring 103 / 102, drag halves 531–532 / 549–550 (below) | two hands' 3D models; click selects; item tooltip (9906 never shows); **measured** at (328, 691) |
| Weapon set's damage icons | from (slot x + 4, slot y + 57), 16–17 × 16, stepped width − 4 right (`0x6E299E`) | plain 205–208 (`GUI_main_06` (192, 240)–(255, 255): physical, fire, magic, poison); framed 209–212 ((192, 204)–(255, 219)) | set's damage kinds while `TASKBAR_ICONS` ≠ 0 (below); **measured** 205 at (332, 748) |
| Art slots (right), i < n | (640 + 66i, 691), 64 × 64 | art's three images (below), else 479 / 635, drag 533, Vampiress night 569; ring 103 / 102 | right-button combat art or combo; click selects; art description (9912 never shows); **measured** 620 at (640, 691) |
| Inventory (`UI_TB_INVENTORY`) | (399, 705), 34 × 34 | image 87 (`GUI_main_01` (102, 0)–(135, 33)), down 88 ((102, 34)–(135, 67)) | toggles the inventory (`cCommand_onInvOpen`/`onInvClose`); tooltip 9907; **measured** |
| Options (`UI_TB_OPTIONS`) | (434, 729), 34 × 34 | 89 ((136, 0), a gear), down 90 ((136, 34)) | toggles `UI_WND_ESCMENU`; tooltip 9908; **measured** |
| Map (`UI_TB_MAP`) | (558, 729), 34 × 34 | 91 ((170, 0), a grid), down 92 ((170, 34)) | toggles `UI_WND_MEGAMAP`; tooltip 9910; **measured** |
| Book (`UI_TB_BOOK`) | (594, 705), 34 × 34 | 93 ((204, 0), a book), down 94 ((204, 34)) | toggles `UI_WND_QUESTBOOK`; tooltip 9911; **measured** |
| Collect (`UI_TB_COLLECT`), single player | (496, 743), 36 × 26 | 134 (`GUI_main_01` (184, 230)–(219, 255)), down 135 ((220, 230)–(255, 255)) | sends hero creature event `0x113` (AI state 12, docs/re/items.md, "The automatic pick-up"); tooltip 9909; **measured** |
| Net info (`UI_TB_NETINFO`), network game | (496, 743), 34 × 25 | 140 ((185, 203)–(218, 227)), down 141 ((149, 230)–(182, 254)) | toggles `UI_WND_NETINFO`; tooltip 9917 |
| Potions' belt, 5 buttons | (435, 667), (465, 653), (497, 649), (530, 653), (560, 667), 32 × 32 | filled 176, 179, 177, 178, 180 (`GUI_main_05`), empty 175 (below) | click sends engine event `0x17`; tooltip `POTION_*_HINT` (`0x94C880`); shown while `SHOWPOTIONS` ≠ 0; **measured** (slot 1 red, 2–5 empty) |
| Belt's clips | (424, 690) 16 × 18, (586, 690) 18 × 18 | images 39 and 40 (`GUI_main_03` (240, 201), (238, 183)) | fully transparent in this `GUI_main_03` (**measured**): they draw nothing |
| Compass needle | the 18 × 58 sword turned about (512, 710) | image 101 (`GUI_main_01` (0, 169)–(17, 226)) | points at marker 0 (below); hidden `UI_TB_COMPASS` at (477, 700, 76 × 35) names tooltip 9916, which never shows |
| Compass pins | 17 × 16, on ellipses about (512, 710) | image 136 ((133, 137)–(149, 152), white arrowhead, blue dot), image 137 ((133, 121)–(149, 136), red dot) | the markers 1 to 3 (below) |
| Points "+" | (898, 10), 34 × 34 | image 81 (`GUI_main_01` (0, 0)–(33, 33)) in both states | shown with a pulsing glow while the hero has points to spend; a click opens `UI_WND_INVENTORY`; hidden at a new game (**seen**, docs/re/evidence/interface.md, "The bar in the original's frames of #1087") |

Slot and belt image details:
- Weapon slot backgrounds are 515 (`GUI_spell03` (192, 192)–(255, 255), pink orb) selected and 635 (`GUI_spell10` (192, 192)–(255, 255), beige orb) unselected; rings are 103 (`GUI_main_01` (83, 169)–(146, 232), gold) selected and 102 ((19, 169)–(82, 232), dark iron) unselected.
  While the cursor holds an item in edit mode, halves 531 and 532 (`GUI_spell04` (192–223 and 224–255, 192–255), green) show when selected or 549 and 550 (`GUI_spell05`, pale green) when unselected for every accepting hand, wherever the pointer is (`0x6E29E0`, `0x6E09C0`).
- Weapon set damage icons draw plain images (`0x6E2918`, last argument 0; direction flag 1 at `0x6E299E`), each white at alpha equal to the sum of the two items' bytes for that kind, wrapping past 255 (`0x6E338A`); a kind of 0 is omitted and takes no space.
  An item's byte is its kind's integer least plus most (`i16` bounds at `+0x134`–`+0x142`) over all four kinds' sum, times `255.0f` (`0x890908`) and truncated, or 0 for all where the total does not exceed `FLT_EPSILON` (`0x890C9C`, `0x5C8D70`).
  They draw only while `Settings.cfg`'s `TASKBAR_ICONS` is not 0 (`0x81F7A0`, which writes 1 when missing and answers no on that call; the installation holds 1, and no options control writes it).
- Art slots without an art draw 479 (`GUI_spell01` (192, 192)–(255, 255), pale blue) selected or 635 unselected, and 533 (`GUI_spell04`, green) while the cursor holds a spell or a weapon art in edit mode wherever it is (`0x6E3430`; **seen**, docs/re/evidence/interface.md, "The art slots and the weapon sets").
  For the Vampiress at night (`+0x14` bit `0x2000`, tested last), they draw 569 (`GUI_spell06`, purple).
- Belt slots 1 to 5 draw filled images 176 (`GUI_main_05` (129, 65)–(160, 96), red), 179 ((129, 164), purple), 177 ((129, 98), blue), 178 ((129, 131), green) and 180 ((129, 197), yellow) while `0x5DA8C0(slot, 0)` is non-zero, else empty grey flask 175 ((195, 65)–(226, 96)).
  A click sends engine event `0x17` with the slot (1–5) and which button, the left drinking its potion.

The bar shows no text of its own: no level, no numbers, no font; the only words are `cUI_Manager` tooltips (styles `0x209`, `0xB`, `0x8B`).
There is no health or mana orb: Sacred has no mana, and the health is the ring of the portrait (below).
The left orb is the weapon set (the left button's attack), the right orb the selected combat art (the right button).

### The bar's controls

The status of this part: **confirmed** (`0x6E4DF0`) and **seen**, the names, rectangles and flags read in a new Seraphim's game (docs/re/evidence/interface.md, "The interface's lists of a new Seraphim's bar and column").

- The bar is the window `UI_WND_TASKBAR`, the manager's `+0x80`, an object of `0xD98` bytes (`0x759B1A`).
- Its children (`+0x78`), in their order: the disc's housing `UI_STATIC`, the hidden `UI_TB_COMPASS` and `UI_TB_DAYNIGHT` ("The bar's and the column's tooltips" below), then `UI_TB_INVENTORY`, `UI_TB_OPTIONS`, `UI_TB_MAP`, `UI_TB_BOOK`, and `UI_TB_COLLECT` or, in a network game, `UI_TB_NETINFO`.
- The bar keeps its other controls apart from its children, in its fields or embedded in its object, and draws and presses them by its own code:

| Field | Name | Class | Rectangle | What it is |
|---|---|---|---|---|
| `+0x164 + 4i`, i < 5 | `UI_TB_SKILL1`, all five | `cUI_Static2` | 64 × 64; the first at (328, 691) at `n` 1 | the weapon slot i, hidden (the flags `0x4000`) where i ≥ `n`, else `0x4005` |
| `+0x178 + 4i`, i < 5 | `UI_TB_SPELL1`, all five | `cUI_Static2` | (640 + 66i, 691) 64 × 64 | the art slot i, hidden alike |
| `+0x18C`, embedded | `DEFAULT_BUTTON` | `cUI_Button2` | (898, 10) 34 × 34 | the points' "+", hidden at a new game |
| `+0x258 + 0xBC · i`, embedded, i < 5 | `DEFAULT_BUTTON` | `cUI_Button2` | the belt's slot i, 32 × 32 | the potion of the slot, the flags `0x8000005` |
| `+0x604 + 0xBC · i`, embedded, i < 5 | `DEFAULT_BUTTON` | `cUI_Button2` | the same | the slot's empty flask, the image 175, the flags 5 |
| `+0x9B0`, embedded | `STATIC` | `cUI_Static2` | (424, 690) 16 × 18 | the belt's left clip |
| `+0xA2C`, embedded | `STATIC` | `cUI_Static2` | (586, 690) 18 × 18 | the belt's right clip |

- The embedded controls have no parent, their places the screen's; the slots' parent is the bar.
- Both buttons of a belt's slot keep their flag 1 whichever the slot draws: all ten read shown with the first slot's potion and four empty flasks drawn (**seen**, docs/re/evidence/interface.md, "The driver's list of the bar and the column").
  They and the clips stay flagged shown with the inventory open (**seen**, docs/re/evidence/interface.md, "The driver's list of the belt's clips") and with the belt hidden (**seen**, docs/re/evidence/window.md, "The belt hidden by its setting").
- At the level 2 (`n` 2) the slots 0 and 1 of each side read shown, the weapon slots at (262, 691) and (328, 691) and the art slots at (640, 691) and (706, 691), and the points' "+" shown (**seen**, docs/re/evidence/interface.md, "The driver's list of the bar and the column").

### The disc of day and night (`0x6E3E00`)

- The clock's minutes `t` (hours × 60 + minutes of `cCalendar`, `+0x20` and `+0x22`) give the angle θ = t · 0.004363323 radians (a turn a day, 0.25° a minute).
- One quad, corners (±27.5, ±27.5) with texture coordinates 0 to 1 over the whole 128 × 128 texture; a corner (x, y) is turned by θ and then drawn at (513 + 2(x cos θ − y sin θ), 710.5 + (y cos θ + x sin θ)): an ellipse of 110 × 55 whose picture turns clockwise on the screen as the day goes.
- `GUI_daynightdisc.TGA` (a ring of night sky with the moon at its top and day sky with the sun at its bottom) is drawn turned; then `GUI_daynightalpha.TGA` (a bronze ring of red runes open at the top) over it on the same ellipse unturned, so only the top of the turning sky shows through the opening.
- At 12:00 the sun stands at the top (**measured**: the three frames fit the clock's angle within 2° at 12:16, 12:24 and 14:32, the fog frame 331 s after the rain frame at 24 game seconds a second).
- Both are drawn with the filter linear (`0x643430(0x800, 1)`: magnification and minification `D3DTFG_LINEAR` on stages 0 and 1) and blended by their alpha (**hypothesis** for the blend, the default 2D state).
- `GUI_daynightglow.TGA` is loaded into `+0xAB0` and never read by the taskbar's code (a byte scan of `0x6DF590`–`0x6E6700`).

### The compass (`0x6E3F70`)

- Each frame it asks four map markers, `sdk_MARKER_RESOLVE(k, &x, &y, &colour)` for k = 0 to 3, each giving the direction from the hero to the marker, and takes `φ = atan2(y, x) + π/2`.
- The colours named below are those the resolver gives the markers, not the pins' own: image 136 has a blue dot and image 137 a red one (the table above).
- Marker 0 (the resolver's red): the sword (image 101) turned by φ about its middle at (512, 710).
- Marker 1 (the resolver's green): the pin 136 turned by φ at (512 + 30 sin φ, 710 − 15 cos φ), on an inner ellipse of 30 × 15.
- Marker 2 (the resolver's blue): the pin 137 turned by φ at (512 + 58 sin φ, 710 − 29 cos φ), on the outer ellipse of 58 × 29.
- Marker 3 (the resolver's white): blinks every 300 ms of real time between outer pin 137 and inner pin 136 (**confirmed**; **seen**, docs/re/evidence/interface.md, "The compass's pins under side quest 154").
  With real time `t` in milliseconds (`0x6413E0` count `+0x10` × 1,000 / frequency `+0x20`), even `⌊t/300⌋` draws pin 137 at (512 + 58 sin φ, 710 − 29 cos φ) in marker 2's quad, and odd draws pin 136 at (512 + 30 sin φ, 710 − 15 cos φ) in marker 1's quad.
  It is drawn after the needle and before markers 1 and 2, whose pins lie over it where they meet.
- The resolver's colours are dropped: each lands in an unread stack slot, the marker word taking a fixed colour with bit 0 as the shown flag (`0x6E3F96`–`0x6E411B`), and pin quads keep the layout colours.
  So no pin fades on the compass, including the inner pin within its quest radius ("The markers" below; **seen**, docs/re/evidence/interface.md, "The compass's pins under side quest 154").
- All in the texture of image 136 (`GUI_main_01`), filter linear, vertex colour white.
- A marker newly set (the taskbar's message `0x34` with its number k) starts a "sonar" ring: `FX_SONAREFFECT.TGA` tinted `0xDDCCAA` at (512, 711), from radius r = 10 out to r + 40, r growing 600 pixels a second until 500, its alpha falling (**hypothesis** for the alpha's formula), with the sound event (9, `0x46`); four can run at once.

### The markers (`sdk_MARKER_RESOLVE`, `0x4A5980`)

- The quest manager's log is a vector of entries of 0x174 bytes (`+0x424`, `+0x428`): `+0x0` the kind (3 a main quest, 4 a side quest), `+0x4` a state (2 as the quest is entered), `+0x8` the quest's number, `+0x10` and `+0x14` the compass's target, `+0x20` its radius.
  A quest's entry (`0x46C160`) appends one and makes it the player's newest main quest (`+0x3A4` by the player, a number from 1 to 99) or newest side quest (`+0x3A8`).
- The target: `0xEEEEEEEE` and a name's hash, an object not yet found, which the next call looks up by name and turns into `−1` and the object's id; `−1` and an object's id, the object's place each frame; else the cell `(+0x10, +0x14)` (`sdk_BUILD_POS`); `0, 0` none.
  For markers 0 and 1, resolve writes an object's cell into `+0x18` and `+0x1C` on name lookup (`0x4A5DDD`) and every call after (`0x4A5E4D`), before any hidden-sector way replaces it (`0x4A61A1`); a cell target is written only for that way (**confirmed**).
  The taskbar's compass calls it at each frame the taskbar draws (`0x6E3F70` from `0x6E3D10`), so the entry's cell read by map icons, book picture and `APPROACHQLOC` (`0x497540`; docs/re/sound.md, "The hero's comments") follows a moving object; an unresolved entry keeps its last cell.
- Marker 0, the needle: the newest main quest's target, none for a number above 100 or a state from 100 (100 won, 101 lost; `0x46CBE0`).
- Marker 1, the inner pin: the newest side quest's target, none for a number below 100, from 9000 to 9499 or a state from 100.
  Within the entry's radius `r`, the resolver gives the pin's colour alpha `d + 255 − r` at distance `d` (integer root of squares, 32,000 if either axis exceeds it), nothing nearer than `r − 255`, which the compass drops ("The compass" above).
- Marker 2, the outer pin: the player's map marker stored by `cUI_Megamap` (`0x6C8140`) at `+0x7674` via `0x4A63B0` (docs/re/maps.md); `0x4A63E0` reads it.
- Marker 3, the blinking pin: a creature stored by `GroupIsDead` (24, `0x48C860`) at `+0x7704` when finding the group's nearest living member within 25,000 world units, for 60 s; a dead group clears it.
  The 60 s use real time, not the game clock (`0x48CA63`–`0x48CA8B`: performance counter milliseconds from `0x6413E0` at `+0x7718` and 60,000 at `+0x771C`, cleared by `0x4A5980` past their sum; **seen**, docs/re/evidence/interface.md, "The compass's pins under side quest 154").
  It stands at the creature's place each frame (id at `+0x7708` with `−1` at `+0x7704`, as quest targets keep theirs).
- The direction is the target's place less the hero's, turned by 45° (`fcos`, `fsin` of π/4), the screen's axes of the isometric view (**seen**, docs/re/evidence/interface.md, "The compass's needle at the Seraphim's start").
  Where the hero and the target lie on different sides of a dungeon's mouth (`0x634840`, `0x6238C0`), it points at the way between them instead; quest 61 takes a fixed place (below).
  - A sector is hidden (`0x6238C0`) where `+0x2E` bit 2 is set (`sectors.keyx +0x1CC`, docs/02 §5.1), except two blocks: columns 2–11 of rows 26–33 and columns 40–47 of rows 1–8.
    The bit marks the 2,428 dungeon-flag sectors and no other, leaving 2,359 hidden sectors outside the two blocks (areas 59 and 56, hell and dryads' music; **hypothesis** for why those two blocks are exempt).
  - The hero's sector is named by its position (`+0x18`, `0x4A5FB2`), the target's by `sdk_SECTOR_RESOLVE` (`0x635C40`, at `0x4A5F97`); a missing hero sector counts as shown, and a missing target sector gives the straight way.
  - The target's sector hidden and the hero's not, or missing (`0x4A5420`): the nearest sector to the target's cell holding a trigger whose function begins with `Teleport` (46) gives that record's destination (its last such trigger's), where an exit teleport sets one down outside the mouth.
    The target's cell is its world point over 53.66563, each axis truncated (`0x4A54A1`–`0x4A54C6`), and the way starts as that cell.
    Sectors are walked by number from 0 to the world's count (`0x634AE0`, `+0x8284`, vector entries at `+0x240`, `0x634840`), skipping empty entries; the number is `sectors.keyx +0x24` (`0x638160`, docs/02 §5.1), running by rows of y from 0 and within a row by x.
    Sector distance runs from that cell to its first cell (`+0x44`, `+0x48`: 64× sector coordinates, bounds plus 25 over 53.66563 at load, `0x63832C`), clamped within ±32,000 per axis, rounded Euclidean root (`0x4B2710`).
    A sector is tried only below 25,000 and below the best distance so far (100,000 initially, `0x4A5568`–`0x4A557B`), so every sector of the 100 × 100 world is eligible, the nearest wins, and ties go to the first in numbering.
    Its triggers are tried in list order (below), and each whose function begins with word 46 sets the way to its destination and updates best distance (`0x4A570E`–`0x4A57BC`), so the sector's last such trigger wins.
    The destination is read by the script operand reader (`0x472BC0`, from byte 4), taking the last tag that yields one (jump table `0x4A5938`, bytes `0x4A5944`): `0x04`/`0x0C`/`0x0D` resolved cell or `DefPos` x, y (docs/re/netscript.md, "`DefPos` as a record's cell", third number dropped); `0x20` world point over 53.66563 + 0.5 truncated (`0x4A576A`, `0x890670`); other tags none.
    A `Teleport` that gives no cell leaves the way as it was and still sets the best.
    Across the 20 trees no non-zero `QuestKompassPos` lands in a missing sector, and none of the 7,790 functions beginning with `Teleport` lacks a destination operand (`0x04`, `0x0C`, `0x0D` or `0x20`).
    In the Seraphim's data (`StartCode.bin`, `FunkCode.bin`, `Vectoren.bin`), target (4313, 76) resolves to (1783, 1883), the destination of trigger `tpraus11b.1` in sector 67,1 (28 cells from the target), matching the original (**confirmed**; **seen**, docs/re/evidence/interface.md, "The way into the dungeon of quest 1111").
  - The hero's sector hidden and the target's shown and not hidden (`0x4A4E20`): walks sectors by number as `0x4A5420` does, using distance from the hero's cell (world point over 53.66563 truncated, `0x4A4EDA`–`0x4A4EFD`) under the same bounds, starting the way as the target's cell.
    Each trigger in list order whose function begins with word 46 is taken when the current way cell lies in no dungeon sector (`0x63D1C0`, dungeon flag of `0x622E20`, including the two blocks): the way becomes the box's lower corner (`+0`, `+2`) and best distance becomes the sector's (`0x4A514E`–`0x4A5195`).
    It reads nothing of `Teleport` beyond word 46: the dungeon test runs on the way before the trigger (the target's cell first, then the taken trigger's own cell).
    Thus the first matching trigger in sector numbering wins wherever the hero stands, and since an exit box lies inside a dungeon sector no later trigger passes; if the target lies in a dungeon sector of the two blocks, none passes and the way stays the target's cell.
    In the 8 campaign trees and `NetScriptCamp`, that first trigger is the one-cell box `tpraus17.3` at (3463, 71) in sector 54,1 (number 58); in Underworld and multiplayer trees it is `tp_KEY_DUNGEON_01_raus` at (3260, 92) in 50,1 (number 55).
    **Hypothesis** for intended logic: `0x4A5420`'s walk with destination reading dropped and the test left on the destination variable, aiming for the nearest sector whose trigger teleports outside a dungeon (a defect of the original).
    By that measure a hero at (3295, 610) would get `tpraus16.2` at (3788, 588) in sector 59,9 (482 cells by first cell, 493 by trigger, leading to (3219, 2244)), followed by `tpraus17.3` (569) and `tprausHQVL.2` in sector 58,1 (687), both measures ranking the six nearest alike.
    It returns that way only on the call that finds none cached for the hero's sector; every later call there finds it cached and returns the target's cell (`0x4A53EC`, packed at `0x4A4EAA`), whereas `0x4A5420` returns its cached way (`0x4A5919`, `0x4C48E0`; **seen**, docs/re/evidence/interface.md, "The way out of the dungeon of 51,9").
    So inside a dungeon the needle points straight at an outside target, except on the first frame in each dungeon sector when it points at sector 54,1's box wherever the dungeon lies.
  - Both hidden, or neither, the needle points straight at the target.
  - Each way is cached by sector — target's for `0x4A5420` (`0xAB7848`) and hero's for `0x4A4E20` (`0xAACF68`) — initialized once at first call (`0xAB7842`, `0xAB7894`) and never cleared across new games or loads.
    The hero's cached way is never returned (above), and the way into a sector is whichever target first asked for it, shared by later targets in that sector.
  - A way's cell becomes its corner world point, each axis `cell × 53.66563` truncated, not its centre (`0x4A6079`, `0x4A61AE`), and direction is taken from it as above.
  - Neither way reads a layer: not the box's, not the destination's third number, nor the hero's or target's floor.
  - All four markers and all callers of `0x4A5980` pass through the ways: the compass's four (`0x6E3FE7`–`0x6E40E6`), the overview's edge arrows for markers 0–2 (`0x6CFB49`, colours `0x9E124C`–`0x9E1258`; docs/re/maps.md, "The overview map (`UI_WND_OVERVIEWMAP`, `cUI_OverviewMap`)"), the world map's marker 3 (`0x6CA1ED`, `0x6C855F`), and debug teleport (`0x6157B2`, `0x6157D4`).
    Quest icons on the world map and overview and the book's picture take no direction: they read the entry's cell, which the way in writes (below) and the way out does not.
    Every marker resolves only while its entry index (0 for markers 2 and 3) is below the log's count (`0x4A5B21`–`0x4A5B42`), so with an empty log the map pin and blinking pin resolve to nothing (the pin's exemption at `0x4A59EE` passes only a log of > 9,999 entries; **hypothesis** for play).
  - The way into a hidden sector is written into the log entry's cell (`+0x18`, `+0x1C`, at `0x4A61A1`), read by map icons and book picture (`0x497540`), while the way out is not.
    For markers 2 and 3, whose entry index stays 0 (`0x4A610D`), a map pin or blinking pin in a hidden sector with the hero outside overwrites the first quest's icon and picture cell (**hypothesis** for play; a defect).
    So the way in is cached and returned at every call, pointing the pin, map icon and book picture at the dungeon's outside mouth (e.g. `(1783, 1883)`, near quest 1111's outdoor `(1780, 1883)` and `(1794, 1885)`; **seen**, docs/re/evidence/interface.md, "The way into the dungeon of quest 1111").
  - For quest 61, when the hero's main quest items hold the air and fire elements (6105 and 6108, `0x5D8490`) and not earth (6106), the way into the dungeon is replaced by cell (3174, 1145) (**hypothesis**: the earth element's place).
    Tested on the way in alone at every call after cache lookup (`0x4A610D`–`0x4A6183`) on the marker's entry quest (log entry 0 for markers 2 and 3), the fixed cell replaces the cached way without being cached and writes into the entry's cell.
  - A sector's triggers are its names (`+0x204`, entries of `0x4C` bytes, name at `+0xC`), looked up in the script manager's base-trigger function map (`+0x752C`, docs/re/netscript.md), with function code at table `+0x40` (`0xAAB708`, entries of `0x54` bytes).
    An entry (`0x622E80`) holds lower corner x, y (`+0`, `+2`), layer (`+4`), upper corner x, y (`+6`, `+8`), all `u16`, and a 64-byte name (`+0xC`).
    `SetBaseTrigger` orders corners and splits boxes along sector edges (`0x63C970`), appending each part to its sector's list with its own lower corner (skipping parts whose lower corner has no sector); `DelBaseTrigger` swap-removes from the end (docs/re/netscript.md, "Base triggers"), and both ways walk a copy in list order (`0x4C0EB0`).
    So the way out's cell is the lower corner of the box's part in the sector tried, the cell itself for one-cell exit boxes.
    The name (copied into a cleared 128-byte buffer) is looked up case-insensitively (`_stricmp`, `0x859690`) in map `0xAB44AC` (`0x4C5DB0`), filled by `StartCode` type 39 records; missing names are skipped, and of multiple functions per entry the first is read (e.g. `rg24g3_start`).
    Function code is read from `FunkCode.bin` (`+4`, `0xAACF84`) at `Vectoren.bin` offset `+0x40` for size `+0x44` into a 256-byte buffer, restoring file position after (`0x4A50CE`–`0x4A51A4`, `0x4A569D`–`0x4A57C7`).
    Functions over 256 bytes are not read, leaving the buffer with the prior trigger's code (or stack leftovers on the first), a defect: in each campaign tree 5 start-box functions begin with `Teleport` (`OMO-1tpraus23.2a`, `OMO-1tpraus23.2b`, `OMO-1tpreinHQ_5.6.2a`, `OMO-1tpreinHQ_6.4a`, `OMO-1tprausHQ_6.4a`, 330 to 406 bytes) and are judged by the prior trigger.
    In the Seraphim's tree, start code makes 614 boxes in 469 sectors, 319 naming a function beginning with a hero `Teleport` whose destination uses `0x04` alone (`DefPos` or cell; 156 with heading `0x03`, none a world point or radius; other campaign trees within three boxes).
    Scripts' `SetBaseTrigger`, `DelBaseTrigger` and `MoveOver` modify lists and map at run time (docs/re/netscript.md, "Base triggers"), and the ways read them live.
- With its last argument set it teleports the hero to the marker instead (`sdk_ENGINE_TP`, its debug use from `0x615550`).

`QuestKompassPos` (63, `0x49A4B0`) and `QuestKompassObj` (64, `0x49AC80`) set a quest's compass:

- A name `rad:N` is the radius, 1,200 world units without one.
- `QuestKompassPos`: a name is a `DefPos` (`+0x334`, entries of 100 bytes) and a second one a variable whose value is the quest's number; its numbers are the cell's x and y where no name gave them, then the quest's number; raw coordinates (`0x20`) the cell; a cell of a negative coordinate is refused.
  A cell of `(0, 0)` is accepted by `0x49A4B0`, leaves `+0x18` and `+0x1C` unchanged in `0x4A6450`, and clears the marker in `0x4A5980` (`0x4A5B5F`, `0x4A5CF0`, `0x4A5B06`, `0x4A5AA6`), as 55 release records pass `(0, 0)` directly (`sam1_ok`–`sam3_ok`, `od_11104`, `Ziel202`).
- `QuestKompassObj`: its name is the object's, and its quest the number.
- Without a quest's number, either takes the running function's quest (the manager's `+0x18`, read at `0x49A4D8` and `0x49ACA7`).
- On a quest in the log, the entry takes the compass, and where the quest is a main one, or the player's newest main or side quest, and its target changed, the taskbar gets the message `0x34`, the sonar.
  `QuestKompassPos` calls `sdk_KOMPASS_RESOLVE` (`0x4A6450`) before and after writing the target (`0x49A4B0`; **seen**, docs/re/evidence/interface.md, "The quest 9's cell of no quest's number").
  It writes a cell target into `+0x18`/`+0x1C` (`0x4A6541`) or an object target's cell (`0x4A64FA`, `0x4A6534`, resolving name hash to id first), so map icons and book picture see it at once (docs/re/questbook.md, "The right page").
  `QuestKompassObj` calls it on the entry likewise, before and after it writes the target (`0x49AE15`, `0x49AFA4`), and a quest's entry once on the compass that waited for it (`0x46C47B`); nothing else calls it (**confirmed**), the markers' resolve writing the entry's cell as "The target" above tells.
- On a quest not in the log, or none (a record outside a quest's functions), the compass waits (`0xAB782C`) for the next quest entered, which takes it with the message `0x34` for a main quest; an entry clears it at its end, whether it entered a quest or not.
- In the Seraphim's tree: 3,330 such records, 2,083 positions (1,153 a `DefPos` and a quest, the rest numbers, some without the quest's, as quest 9's `OnEnter`) and 1,247 objects (1,112 with a quest, 135 of the running function's); no `rad:` name.

### The slots' drawing (`0x6E3430` right, `0x6E29E0` left, `0x6DFBF0` rings)

- A selected slot's ring is image 103 (gold), the others 102 (dark), on both sides; the left's selection is `0x5D9BA0(0)`, the right's `0x5D9BA0(1)`.
- An art or a combo in a right slot is drawn from its three images (the art record's `+0x30`, `+0x34`, `+0x38`, docs/re/arts.md; a combo's `0x4D2B30` record `+0x24` to `+0x2C`): `+0x30` grey (not ready), `+0x34` pale (ready), `+0x38` vivid (ready and selected); Attacke's are 618, 619, 620 (`GUI_spell10` (0, 128), (0, 64), (0, 0)).
- Ready and selected: the vivid image whole.
- Otherwise the icon is split across a line: the top `g = ⌊(1 − s)·64⌋` rows from the grey image, the rest from the pale one, `s` the share regenerated (`0x580D90`; a combo's regenerated time over its time, held at 1, `0x581A20`); so the pale picture fills up from the bottom as the art regenerates, and a ready art not selected is all pale.
- Riding (`0x54FC20`) with an art that may not be used on horseback, or with a combo whatever its steps (`0x6E3584`), the slot shows the horse's images in place of the art's: 630 grey, 631 pale and 632 vivid (`GUI_spell10` (128, 192), (64, 192), (0, 192): grey, brown, orange).
  `s` is `1 − [+0x4E8]/[+0x4EC]` of the hero, the trample's regeneration timer set on horse and rider alike (docs/re/horses.md).
- Each right slot then gets the burn (below), then its ring.
- A weapon slot draws its background, its ring, the two items' models (offset ±8 pixels when both hands hold one of `0x427A40`'s kind), then the damage icons.
  No sockets' icons draw on the slot (**seen**, docs/re/inventory.md, "Drawing it": an axe 1711 of one socket shows its icon on backpack and smith grids, none on the slot).
  Each model goes through the grid's draw (`0x40E9C0`, scale 1.0, its type's backpack turn) at the slot's corner plus its type's offsets (`0x434480`): `Weapon.pak` `+0x1C`/`+0x1D` (cells across/down) × 16 less signed bytes `+0x14`/`+0x15`, plus 2 and 5.
  `0x427A40` holds for category 5 (`items.pak +0x2E`), weapons: left hand 8 pixels right, right hand 8 left.
  The left hand draws first and the right hand over it (e.g. Vampiress's sword over shield), and a long weapon overhangs its orb (Seraphim's sword from 690 to 755).
  The selected set's slot keeps the set synced to the hands at each draw (`0x6E29E0`) unless sets are locked (`0x5D8FD0`): with both hands empty (slots 12 and 13, `0x556F50`) it empties the set's halves (`0x5D8970(0, 0)`), else writes hands into differing halves (`0x5D8730`).
  `0x5D8970` writes the entry's two halves and nothing of the creature, so the draw never puts a set's item into an empty hand (**seen**, docs/re/inventory.md §5).

### The burn (`FX_BUTTONBURN.TGA`, `0x6E4CA0`)

- The taskbar's message `0x35` starts it (`+0xAB8` set, start time kept).
  Its one sender is the Vampiress's form change (`0x557040`): setting type 6 (day) or 7 (night) and rebuilding clips, values and arts' regenerations, it posts `0x35` for the local player's hero; callers are creature event handler (`0x53079C`, `0x5307AA`) and `0x55D608`.
- 16 frames at 16 a second from the 4 × 4 grid of the 256 × 256 texture, frame f at (f mod 4, f div 4) · 64; after the 16th it stops.
- It is drawn over every visible art slot at once, after the icon and before the ring, blended by alpha (`0x643430(8, 0)` and `(0x10, 0)`: `SRCBLEND` `SRCALPHA`, `DESTBLEND` `INVSRCALPHA`).

### The buttons (`cUI_Button2`, `0x72B700` draw, `0x72B560` input)

- The taskbar's buttons are toggles: a left click inside plays the button's sound (its `+0x18`), sets the flag `0x10` and runs its first command (show the window, the UI event `0x11`), or clears it and runs the second (hide, `0x12`).
  The points' "+" (`+0x18C`, built by `0x72A8F0` at `0x6DF5E4`) keeps `UI_CLICK01` (7000) at its `+0x18`, which `0x6E1BC0` plays through `cUI_Button2::input` (`0x6E1ECE`, `0x72B560`), then posts `UI_WND_INVENTORY` event `0x11` and clears its glow bit `0x400000` (`0x6E1FA1`–`0x6E1FB3`).
- Without `0x10` the button draws its `+0x64` image (first row of `GUI_main_01`, lit); with it the `+0x54` image (second row, darker, pressed in), so a button stays down while its window is open (**seen**, docs/re/evidence/interface.md, "The bar's buttons pressed").
- No hover image; hover shows the tooltip, and controls with flag `0x8000000` glow while the pointer is over them: `cUI_Button2` (`0x72C446`) and `cUI_Static2` (`0x753A4B`) end their draws with `0x731F00`, which calls `0x732220(0.3)` (each copy at `⌊12.75 · 0.3⌋/255`) while the hit test holds the cursor.
  Controls taking flag `0x8000000` at their makers:
  - the taskbar (`0x6E4DF0`): its six buttons, Inventory, Options, Map, Book, Collect and Net info (`0x6E521A`–`0x6E5F69`, flags `0x8000005`), and the belt's five slots (`0x6E6249`, loop of five);
  - the inventory's sort button (`0x6C69B7`, in its layout `0x6C6490`);
  - the statistics window (`0x6AC470`, docs/re/character.md, "The window"): close button `UI_STAT_BTN_BASE` (`0x6AC810`), header bar (`+0x154`, toggling skills and attributes, `0x6AC927`), and its eight "+" buttons (`0x6AC87A`, loop of eight, drawn by list draws `0x6A96C3`, `0x6A9F08`).
    Whether the controls' own draw (which glows) runs beside the lists' draws of the eight "+" is not read (**hypothesis**: it does not, and they never glow).
  - the quest book (`0x6AF440`, docs/re/questbook.md, "The window"): close button (`0x6AF81D`, image `0x167`) and four main tabs (`0x6AFAA7`, loop of four);
  - the world map (`0x6CB530`): pin button and close button (`0x6CB699`, `0x6CB75B`);
  - the combat master's exchange page (`cUI_MasterLotto`, `0x6D5B80`, docs/re/arts.md, "The combat master's exchange"): its two arrows, images 358 and 357 (`0x6D5D2D`, `0x6D5DB9`);
  - the portraits' column (`0x6D8250`), in each of its five entries: the bonuses' "+" (`0x6D83D5`, flags `0x8000001`) and the horse's button (`0x6D840D`), which the hero's entry alone shows;
  - the players' trade window (`UI_WND_TRADE`, `0x6EB3E0`, network game): four controls (`0x6EB9BD`, `0x6EBA5A`, `0x6EBA9B`, `0x6EBB33`, flags `0x8000001`);
  - the options window (`0x718CA0`, docs/re/menus.md): twenty of its controls (`0x719EED`–`0x71BA92`).
  The constant stands elsewhere in the interface's code only where the interface's state is read back (`0x745D1F`, below).
  **Seen**: docs/re/evidence/interface.md, "Hover glow measured on the inventory button and belt".
- Flags `0x20000` (1 s) and `0x20000000` (4 s) draw a sparkle: a glow of radius `30 cos(πt/2)` and 20 random sparks; potions' buttons get `0x20000` from message `0x10` sent on potion use (`0x5CAA60`, docs/re/inventory.md, §7), and an emptied slot passes it to its empty flask.
  A sender names its control and sends UI message `0x11` of the flag (`cEventUI2`): `cUI_Control2_receiveEvent` (`0x731CE0`) sets `0x11` flags in `+0x10`, clears `0x12`, and toggles `0x13` when the control has flag 4 or message `0x11` holds 4; a tab sheet page hands the flag to its tab, which flashes (docs/re/inventory.md, §2).
  Sparkle timer `t` (`+0xB8`) grows by frame time, clearing the flag and resetting `t` to 0 at 1 s (4 s for `0x20000000`).
  Nothing sets `0x20000000` in play: sparkle senders send `0x20000` alone, and `0x20000000` appears only in interface-state save/restore (`0x745910` from `0x743F71`, `0x745B20` from `0x742D34`), so the 4 s sparkle never shows.
  Each frame `0x40B980` draws at the button's centre a square of `PARTICLE_SPARK04.TGA` (half side `30 cos(πt/2)`, rotated `2(1 − t)` rad clockwise, tinted `0xBB9360`) and over it `PARTICLE_SPARK07.TGA` (half that side, tinted `0xBBBBBB`), both additive (`SRCBLEND` and `DESTBLEND` `ONE`, flags 8 and `0x10` of `0x643430`).
  Then it draws 20 sparks the same way, half side `9 sin(πt)` rotated a right angle, each at a random point (`rand()`) of the button's rectangle every frame.
  The two textures are `cGranny`'s (`0x401030`, its `+0xBC` and `+0xC0`); the grid's sparkles are drawn the same way (docs/re/inventory.md, §7).
- The glow `0x732220(a)` (the "+" and the portrait's ring) draws the control again 49 times shifted by −6 to +6 pixels in steps of 2, added onto the screen (`DESTBLEND` `ONE`) at an alpha of ⌊12.75 a⌋/255 (16 times at alpha 16/255 on a display below 32 bits).

### Draw order (`0x6E3D10`)

1. The disc and its alpha ring.
2. The rail's pieces (`+0x248` list), in the order `0x6E01F0` makes them: the left end, the left middle pieces, the right end, the right middle pieces, so that the first right middle piece lies over the right end where it overlaps it by 36 pixels.
   The `rand()` that chooses each middle piece is the C runtime's, seeded with the time at the start (`initApp`, `cEngine`'s constructor), so the rail differs from game to game.
   Every arrangement meets whole: at each joint every piece's tube lies on the rows −2 to 7 about its first anchor's y, which is the bar's line at 756 (measured on the atlas).
3. The right slots (icons, burn, rings).
4. The left slots (backgrounds, rings, item models, damage icons).
5. A control at `+0x160` (not read; **seen**: the field held none in a new Seraphim's game, docs/re/evidence/interface.md, "The interface's lists of a new Seraphim's bar and column").
6. The children: the disc's housing (image 11), then the buttons.
7. The compass's needle, pins and sonar rings.
8. The belt and its clips, while the belt shows (`0x81B280`, "Input" below) and a hero exists with its inventory's entry (`0x6E3C30`).
9. The tooltips of the belt and the slots (`0x6E4560`).
10. The points' "+" (`+0x18C`) and, while its flag `0x400000` is set, its glow at a = (sin 6T + 1) · 0.3, T the real time in seconds.

### Input (`0x6E1BC0`, `0x6DFD60`)

- The bar takes the mouse over x 384 − 80n to 640 + 80n, y 676 to 768, so a click there does not reach the world.
- A click on a right slot selects it (`0x6E1A20`); in edit mode (message 2, sent with 1 on inventory show and 0 on hide), clicking drops the cursor's art, spell or combo into the slot, selects it and empties the cursor without a sound, while clicking with an empty cursor clears an empty or selected slot (`0x5D96C0`) and selects it.
  The slots are inventory entry records at `+0xC90` (docs/re/inventory.md, §1), selection at `+0xD58`; `0x6E1A20` updates rings (102 old, 103 new) and `0x5D9860` sends the engine the kind and id for the right button (`cEngine +0x58`, `+0x5A`, `0x619286`).
  Right-clicking always selects, left-clicking also selects outside edit mode; nothing returns from a slot to the cursor, and hiding the inventory drops any art on the cursor (**seen**, docs/re/evidence/interface.md, "The art slots and the weapon sets").
- A click on a left slot selects that weapon set (`0x6E1690`); in edit mode it puts the dragged item into the clicked half (`0x6E14C0`).
  Unshown or missing slots choose nothing; otherwise the old slot takes plain orb/ring and the new takes selected, and creature event `0x114` (set and halves) is sent to the hero, where `0x52E590` routes it (`0x536CF0`, `0x536CCC`) to the no-op end `0x536C4F`.
  Unless sets are locked, hands are unequipped (`0x556A30` on slots 12 and 13), the set is selected (`0x5D9860`), half 0 equips into slot 12 and half 1 into slot 13 (`sdk_EQUIP`), and if the held weapon class changes (`0x546F80`), the hero stops (`0x54E6D0(1, 0)`) (**seen**, docs/re/evidence/interface.md, "The art slots and the weapon sets").
- A press on a belt's slot: where the points' "+" does not hold the point, and while the belt shows, every potion's button (`+0x258`, `0xBC` apart) whose point test holds sends the engine its event `0x17` with the slot (1 to 5) and whether the button was the left or the right, and the press is taken (from `0x6E1FBD`); no flag of the button is tested.
- The belt shows while `SHOWPOTIONS` is not 0: `0x81B280` (a method of `0x182EE78`, which it ignores) looks up the key in settings (`0x182EE88`, `0x662F60`), answering no if absent, else `value != 0` (`0x84B24A`) (**seen**, docs/re/evidence/window.md, "The belt hidden by its setting").
  `loadSettings` gives the setting 1 where `Settings.cfg` holds no line of it (`0x813E75`–`0x813ECB`).
  The key's text (`0xA1D324`) is read by `0x81B280`, `loadSettings` and the setter `0x81B3A0` alone, and the setter has no caller, so the belt's showing is `Settings.cfg`'s as the game started.
- Keys `1` to `5` select weapon sets 1–5 and, while `COMBINE_SLOTS` is on, also art slots 1–5; keys `6`–`9` and `0` select art slots 1–5.
  Taskbar input checks `COMBINE_SLOTS` on every press of `1`–`5` (`0x81CF80` at `0x6E21CF`–`0x6E228F`), answering `value != 0` or, when missing (as in the shipped `Settings.cfg`), writing 0 and answering yes.
  So the first press of `1`–`5` chooses the art slot too, every later press chooses the weapon set alone, and 0 is saved into `Settings.cfg`; no options control or `global.res` text names it.
  `SHOW_HEROINFO` is written alike, its 0 after a yes (`0x81D282`), where the other settings of the kind write the value they answer.
- Taskbar messages (UI event 5, kind `0x2B`): 1 sets `n`; 2 sets edit mode; 3, 4 and 6 put a spell, weapon art or combo into the selected art slot; 5 equips a weapon (sounds (9, 3), (9, 4), (9, 7) or (8, 3)); 7 with 1 hides "+" and with 2 stops its glow (`0x580E90`, `0x581120`, `0x5824A0`, docs/re/character.md); 8 shows "+".
  Message 9 toggles `0x5D8FB0` (inventory entry `+0x1162` bit 0 set on 0, cleared otherwise, refusing puts into weapon sets, docs/re/inventory.md, §5); `0x10` triggers a belt slot sparkle; kind `0x34` starts a compass sonar; kind `0x35` starts the burn.
- The windows' own keys (I, M, Esc …) are not the taskbar's: not read here.

## The portraits' column (`cUI_Mercenary`)

Built by `0x6D6430` and `0x6D8250`: five entries of `0x194` bytes, the hero first and up to four followers (the hero's list `+0x39C`, those with a master `+0x251` or the bits 4 or `0x100` of `+0x1F4`, "The followers' entries" below), entry k at y0 = 16 + 132k.

| Element | Rectangle (screen) | Images | What it does |
|---|---|---|---|
| Ring, health | (932, y0), 96 × 108 | grey 42 (`GUI_main_02` (96, 0)–(191, 107)) over top `g` rows, red 41 ((0, 0)–(95, 107)) below | `f = +0x4D8/+0x4D4` clamped ≥ 0; `g = ⌊(108 − 11)(1 − f) + 11⌋` (11-row clasp stays grey); **measured** for hero |
| Low health | the red part | glow `0x732220` of red part at `a = (sin 4T + 1) · 0.5` (`T` real seconds) | while `f < 0.25`, drawn after `+0x250` and under portrait (`0x6D73D0`; **seen**, docs/re/evidence/interface.md, "The low health's glow and the alarm") |
| Hero's alarm | ring about (975, 70) | `FX_SONAREFFECT.TGA` tinted `0xFF0000`, alpha `⌊(1 − r/500)·255⌋`, `r` to `r + 40` (`0x75FC70`) | fires once as hero `f` drops below `WARNING_LEVEL × 0.01` (below; **seen**, docs/re/evidence/interface.md, "The low health's glow and the alarm") |
| Portrait | (941, y0 + 18), 64 × 74 | by creature type (`0x435D30`, 373 types, below; docs/02 §6.7) | 64 × 71 stretched to 64 × 74 (**measured**); hover shows 9960 and `<notify>` `0x2D` to `UI_WND_MERCENARY`; right-click hero calls `0x6D60E0` (not read) |
| Bonuses "+" (hero only) | (1000, 34), 16 × 16 | image 110 (`GUI_main_01` (240, 0)–(255, 15)) | hover: a tooltip at (16, 16) listing the hero's bonuses (`0x55E5E0`, the list at `0xAD4218`); **measured** |
| Experience bar (hero only) | frame (940, y0 + 106) 73 × 10; fill (940, y0 + 108) | frame 66 (`GUI_main_02` (74, 123)–(146, 132), dim green beads); fill 67 ((0, 119)–(73, 125), bright green) | fill width `⌊73 · e⌋` (`0x57F7B0`, `0x57F6E0`, docs/re/fight.md); hover 9961; flash on `(5, 0x29, 2)` (below); **measured** |
| Mount's bar | frame (940, y0 + 117) 72 × 15; fill the same | image 77 ((75, 160)–(146, 174), blue horseshoes), fill 78 ((75, 145)–(146, 159), gold horseshoes) | while creature has a horse (`0x55C630`): horse health share; hover horse description (`0x55C9F0`; **hypothesis** that 77 is frame) |
| Horse's button | (986, y0 + 70), 34 × 34 | image 365 (`GUI_main_15` (33, 216)–(66, 249), a horseshoe) | while hero owns a horse (`0x6D7A5C`–`0x6D7AE0`): left mounts/calls, right takes slot 0 item, hover tooltip `0x20B` (below) |

Column element details:
- Hero's alarm (`0x75FC70`, `0x6D70F0`, `0x6D73D0`): 90 straight pieces of 4°, `u = 0` outer and `1` inner, `v = 0`, alpha-blended; `r` starts at 10, drawn then grown by 600/s until passing 500.
  It triggers once as the hero's `f` drops below `WARNING_LEVEL × 0.01` from at or above it on the previous frame (`+0x938`; default 0.25 when absent, `0x81D2E0`, shipped 25).
- Hero portraits (`0x435D30`): 1 Seraphim 1255, 2 Gladiator 1257, 3 Mage 1256, 4 Dark Elf 1260, 5 Wood Elf 1261, 6 and 7 Vampiress 1259 (`GUI_PORTRAIT00` (0, 0), (128, 0), (64, 0), (64, 71), (128, 71), (0, 71), 64 × 71, 1261 65 wide), 8 Dwarf 1438 and 9 Daemon 1437 (`GUI_PORTRAIT15` (192, 0), (128, 0)).
- Experience bar: `e` is experience into the level over level span, texture cut to match so it grows from the left; empty at level 1; message `(5, 0x29, 2)` for a creature flashes it with the glow from 1 fading over 1 s.
- Horse's button (`0x6D7A5C`–`0x6D7AE0`): left click mounts within 250 (creature event 7) or calls the horse (`0x116`), and right click takes the horse's slot 0 item into the backpack.
  Hover shows its own text in style `0x20B` (`0x6D7AB4`) with top-left call point `(button.x + 200, button.y + 24)`, which overflows `1024 − 16` so style bit `8` clamps the borderless panel's right edge to `x = 992` (`0x6E7AF0`, **confirmed**).
- The ring draws before the portrait: its middle is grey 204 at alpha 85, which over the portrait would pale the face by about a third toward grey (182, 170, 158), whereas frames show the portrait's own mean face colour (172, 155, 137; **measured**).
- The portrait is alpha-blended (background black at alpha 0 to 0.47), so the world shows through about the head (**seen**, docs/re/evidence/interface.md, "The bar in the original's frames of #1087").

The other images of `GUI_main_02` beside them (yellow beads 65, red frame 68 and beads 69) are not used by these functions.

The column's controls (**seen**, docs/re/evidence/interface.md, "The interface's lists of a new Seraphim's bar and column"):

- The column is the window `UI_WND_MERC`, the manager's `+0x9C`, at (932, 0) 92 × 676, an object of `0x944` bytes (`0x759D3B`).
- It has no children: the entries' controls lie in its own object, the entry k's at the entry 0's fields plus `0x194 · k`.

| Field of the entry 0 | Name | Class | The element of the table above |
|---|---|---|---|
| `+0x158`, embedded | `STATIC` | `cUI_Static2` | the portrait; in an entry of no creature hidden, 0 × 0 at (0, 0), with no parent |
| `+0x1D4`, embedded | `STATIC` | `cUI_Static2` | the horse's button, hidden (the flags `0x8000000`) while no horse is owned |
| `+0x250` | `UI_STATIC` | `cUI_Static2` | the ring's red part, 96 × 108 |
| `+0x254` | `UI_STATIC` | `cUI_Static2` | the ring's grey part, 96 × 11 at whole health |
| `+0x258`, `+0x25C` | `UI_STATIC` | `cUI_Static2` | the experience bar's frame and fill, the fill 0 wide at the level 1; the hero's entry alone holds them |
| `+0x260`, `+0x264` | `UI_STATIC` | `cUI_Static2` | the mount's bar's frame and fill, both 72 × 15 |
| `+0x26C`, embedded | `STATIC` | `cUI_Static2` | the bonuses' "+", the flags `0x8000001` |

- The four followers' entries, empty, keep their controls at their places, each flagged shown but the portrait and the horse's button; the screen showed the hero's entry alone.
- The hero's mount's bar keeps its flag 1 while no horse is owned, and is not drawn (**seen**, docs/re/evidence/interface.md, "The driver's list of the bar and the column").

**The followers' entries** (**confirmed**, and **seen** where marked).

- Column draw (`0x6D70F0`) fills the four followers' entries anew each frame from the hero's list (`+0x39C`, 9-byte entries: `+0` id, `+4` word, `+8` byte; skipped if count ≥ 100), in list order.
  An entry with non-zero id and byte `+8` whose creature has a master (`+0x251 > 0`) or `+0x1F4` bit 4 or `0x100` takes the next column slot; one with byte `+8` lacking all three is dismissed (`0x54D380(creature, 1)`), and one with byte 0 is skipped.
  The entries are not bounded: a fifth such follower's id goes past the fourth entry, onto the column's `+0x938` (a quirk; whether the play ever gives the hero five is not read).
- The list's order: `sdk_HIRE` (`0x54CF70`) appends its creature at the end unless already listed (`0x54B200`), and a follower leaving (`0x54D380`: deaths `0x53E7C0`/`0x53ECA0`, column dismissal, etc.) moves the last entry into its place.
  So entries stand in hiring order, with the last follower replacing one that dies or leaves (**seen**, docs/re/evidence/interface.md, "The followers' entries of the Vampiress").
- Byte `+8` is `sdk_HIRE`'s third argument: 1 for script hires (`sdk_DIALOG_APPLY` `0x462A40`, `0x462A63`, `0x462A94`; `sdk_CREATENPC` `0x4847AB`), the saved byte for saved party (`cEngine_ctor`, `0x60BB3C`), and 0 for summoned (`0x5B4680`: Wood Elf's unicorn, Vampiress's wolf), Vampiress's art hires (`0x50E6C0`'s four) and raised dead (`0x52F545`, `0x534DD9`).
  So summoned and raised followers have no column entry (**confirmed**; **seen**, docs/re/evidence/interface.md, "The followers' entries of the Vampiress").
- A follower owns a horse (`+0x570`, `0x55C630`, showing its mount bar) only while riding one (`sdk_EQUIP(18)`, `0x555E00` via `0x55C640`) or via script `SetOwner` (docs/re/horses.md, "The stables and the horse traders").
  The moving action has a follower-horse branch (docs/re/horses.md, "The control and the gait"), yet no tree record mounts an NPC (no `ActObj` names a mount, docs/re/netscript.md, "The other kinds, the waits and the cinema") and stables' `SetOwner` names traders and the hero alone (**hypothesis** from the Seraphim's tree): no follower mount bar shows in play.

## The tooltip (`cUI_Tooltip`)

Item lines are in docs/re/inventory.md, §9.

- The manager's tooltip (`UI_WND_TOOLTIP`) is shown by `0x75B390(x, y, text, item, style, raise)`: it sets style bits (`0x6E8860`), corner `(x, y)` (`+0x24`, `+0x28`), text (`0x6E6EA0`) and item id (`0x6E81C0`, `+0x21D0`), whose sockets draw under the text (`0x5C0A70`).
  `0x75B430` is its twin by text key (`0x6E6FB0`, kept at `+0x2178`), taking font 3 rather than 7 with style bit `0x8000` (the quest book's latest foes, docs/re/questbook.md, "The statistics' book (type 3, `cUI_StatsTab`)").
- Style bits (`+0x154`): bit 1 makes the tooltip last the frame it was shown in (show stamps frame counter `0xCD7A50` at `+0x21D4`, `0x6E8876`; draw `0x6E76C0` hides it undrawn if the count moved on, else draws and hides it so callers re-show each frame).
  Bit 2 sets `(x, y)` as top left (else centre); bit 8 keeps it 16 pixels within `1024 × 768` (`x = 992 − w` or `y = 736 − h` on overflow); bit `0x20` places it at screen centre; bit `0x200` draws the panel without a border (skipping `0x727B30`); grid items take style `0xB` (`0x6C1480`).
- Layout (`0x6E7AF0`): width is text width in its font (`+0x158`) + 8; height is lines × font height of `A` + 4; with sockets, +40 height and at least 40/socket + 16 width; an own image (`+0x21DC`) adds its width + 16.
- Draw (`0x6E76C0`): window panel and border (`cUI_Window2_render`, `0x7277B0`), then text from 4 pixels in.
- Font and colour: `0x75B390` clears style bits, sets the new ones and sets font (`+0x158`, `0x6E69E0`) to interface font 1, or 7 with style bit `0x8000`.
  Draw writes via font virtual `+0x10` (`cFontTTF2` `0x650E60` -> `0x64E9C0`) in white (`0xFFFFFFFF`), flags `0x400`, plus `1` for style `0x10` (inert because `0x400` bypasses bit `1` at `0x64F0B6`), `0x100` for `0x100`, and `0x10` for `0x4000` (**confirmed**).
  Under flag `0x10` the font ignores `\c` and `\w` while keeping `\d`, so a `0x408B` text keeps its `\d` colour throughout.
- Lines (`0x64E9C0` called by layout with flags `0x200`, or `0x300` with style `0x100`): width is the widest line (`0x650F70`); without `0x100`, line count is one per line break plus one unless ending with a break (empty text = 1 line).
  Thus a trailing break adds no height, and two consecutive breaks make a blank line.
- Style bit `0x80` breaks long lines when set (`0x6E69F0`): a line breaks at its first space from character 46 on (counting from line start including colour codes, byte distance < `0x5B`), dropping the space; a break resets the count.
  Arts' tooltips (`0x8B`, `0x408B`) use it while items' (`0xB`) do not (**seen**, docs/re/evidence/interface.md, "The tooltips at the Seraphim's start").
- An item's sockets (`0x5C0A70`), drawn last when present: a row starting 8 pixels in (plus own-image width + 16) and 40 up from bottom, one 32 × 32 square per non-zero socket kind spaced 40 apart (**seen**, docs/re/evidence/interface.md, "The tooltips at the Seraphim's start").
  Each square draws twice over the same rectangle: untextured in its kind colour at alpha `0x8F`, then image 171 (`gui_main_05` (96, 64), 32 × 32) tinted at alpha `0x5F` (kinds 1–4: `0xB14910`, `0xA1A1A1`, `0xD8AB30`, `0x009F00`, else white).
  A filled socket's item model draws at its square's centre via `0x40E9C0`, as on the grid.
- Its panel is black at alpha 0.5 (**measured** on original frames with/without tooltip, `with ≈ 0.5 · without` per channel).
- Its border is eight `UI_STATIC_BORDER`s made once (`0x727B30`), for a window of `W × H`:
  - image 21 (`gui_main_03` (224, 0), 32 × 6) along top from `(4, −4)` unflipped and bottom from `(4, H − 3)` flipped vertically (`+0x5C = 0x9ED5CC`, `+0x60 = 0x9ED5C4`), `W − 4` long;
  - image 34 (`gui_main_03` (120, 112), 6 × 32) down left at −4 and right at `W`, `H` long;
  - image 55 (`gui_main_02` (114, 180), 38 × 18) at corners: top-right `(W − 24, −11)` as stored, top-left `(−13, −11)` flipped horizontally, bottom-right `(W − 24, H − 8)` flipped vertically, bottom-left `(−13, H − 8)` both.
- **Measured** on a potion's tooltip at 1024 × 768: lines 20 pixels apart, name letters 165 wide and 16 high from 4 pixels in.

### The bar's and the column's tooltips

- Taskbar step 9 (`0x6E4560`) shows the tooltip of the hovered control whose pointer rest expired (`0x727AC0` over bar controls, `0x7327B0`: 1/3 s, `0x9E52AC`), covering bar buttons and both controls of each belt slot: text centred on `(x + w/2, y − 20)`, style `0x209` (**seen**, docs/re/evidence/interface.md, "The tooltips at the Seraphim's start").
  A belt slot's text is its kind's `POTION_RED_HINT`, `POTION_BLACK_HINT`, `POTION_BLUE_HINT`, `POTION_GREEN_HINT` or `POTION_YELLOW_HINT` (names at `0x94C880`), naming its potion and key.
- Else a hovered weapon set slot shows its item's tooltip (flags `0x5F`) in style `0xB` at `(x + w/2 − 64, y − 128)`, half chosen by the pointer's side of the slot (**seen**, docs/re/evidence/interface.md, "A weapon set's tooltip").
  A hovered art slot shows its description (`0x5893B0` for arts, `0x581550` for combos), style `0x8B`, at `(x − 92, y − 92)`.
  While riding with an art unusable on horseback, it shows the horse's text (`0x55C9F0`) in style `0xB`, or text `0x26C4` in style `0x8B` if empty (docs/re/arts.md, "The parameters and the callers").
  A combo slot shows its steps and time in white with nothing around them, and while riding shows the horse's text or `0x26C4` in style `0x8B` for every combo (docs/re/arts.md, "A hero's combos").
- Portraits' column (`0x6D7B80`, per entry): over bonuses' "+", hero bonuses list at `(16, 16)`, style 9 (`0x8009` beyond 700 chars); over mount bar, horse description at `(x − 92, y − 32)`, style `0x209` (**seen**, docs/re/evidence/interface.md, "The mount's bar's description").
  Over the hero's experience bar, text `0x26E9` (9961) via `"%s: %6d/%6d"` (`0x9E1638`) with experience into level and span, centred on `(x − 24, y)`.
  Over an entry's portrait or ring, text `0x26E8` (9960) via `"%s: %4d/%4d"` (`0x9E1620`) with current and max health, centred on `(x − 64, y)` of the ring, plus `<notify>` `0x2D` to `UI_WND_MERCENARY`.
- Bonuses list: stats recomputation (`0x5796A0` at `0x57A42D`) collects hero item bonus slots into `0xAD4218` (12-byte entries: condition, effect word, float value), summing matching `(condition, effect)` pairs (stripping bits 13 and 14 from conditions of effects 801–804).
  `0x55E5E0` skips effect 0, sorts the rest (key +1800 below 600, then +800 below 800: 800–999, then arts ≥ 1000, 600–799, arts < 200), and writes one coloured line per entry with class/opponent (`0x5C4450`) and truncated signed value (**seen**, docs/re/evidence/interface.md, "The tooltips at the Seraphim's start"):
  - `%s: %+d`: texts 1100, 1098, 1148, 1149, 1090, 1092, 1091, 1093, 1094, 1095 for 811–820; 1138, 1137, 1136, 1130 for 844, 845, 849, 853; art name for < 200 and ≥ 1000 (54 as 1089); text `e + 8800` for 600–798.
  - `%s: %+d%%`: texts 1125, 1127, 1128, 1238, 1139, 1140, 1141, 1142, 1150, 1143, 1151, 1133, 1134, 1135 for 841–843, 846–848, 850, 851, 855–857, 865–867; `UI_RARE_SCHADEN` for 860; kinds' lines as on items for 801–810.
  - `840`: `%s: %+d (%+d%%)` with value and its hundredfold; `864`: text 1144 alone.
  - `858`, `859`, `861`, `862`, `863`, `868`: `%s: %+d (%+d%%)` with share `(1 − a/(b + v))·100 + 0.5` clamped to `0..c` from `Balance.bin`'s tail (`0x5F23A0`; default 100, 100, 90), using `UI_RARE_MAGIEABWEHR`, text 1132, `UI_RARE_STONEWALL`, `_SCHOCK`, `_EXORZIST`, `_ALCHEMIE`.
  - `852` (`0x55F0FB`–`0x55F1F5`): `SCHRECKEN_NEU` with three `%d` values: rounded `SchreckenBase/D` (`D` = difficulty set factor), value `v`, and max affected level `⌊p·0.01·L + 0.5⌋` clamped to `0..100` for `p = ⌊v + SchreckenBase/D + 0.5⌋` and hero level `L`; other effects none.
- Style `0x209`'s point is the tooltip's centre (no bit 2), kept 16 pixels within the screen (bit 8): health sits along top y = 16, experience along the right edge.
- Colour tags (in `global.res`; `0x673AD0`, `0x64E9C0`): `<color=AARRGGBB>` (`\d`) sets base colour (`[esp+0x74]`) across line breaks until another `<color=…>` or `\r`, `<colorl=…>` (`\c`) paints until the next line break, `<colorw=…>` (`\w`) paints the following word and restores `[esp+0x74]`, and `<n>` breaks the line.
  The inventory button's name draws in `0xFFFFFF80` and its key in white (**seen**, docs/re/evidence/interface.md, "The tooltips at the Seraphim's start").
- Consecutive spaces in a padded number draw as one gap while the panel keeps the full uncollapsed width (5 px per space in font 1, `tmHeight >> 2`, "The wrapped texts' lines (`cFontTTF2`)" below; e.g. `"0/ 300"` from `%6d/%6d`).
  Item bonus lines for effects 809 and 810 behave alike: `+%d%% %s%s %s %s` (`0x95714C`, `0x5C4450`) inserts a space (`0x957170`) and attribute name (or two empty strings) before texts 1110 and 1074 or 1075, collapsing consecutive spaces to one gap (**seen**, docs/re/evidence/interface.md, "The upgrade's line in the smith's window").
- The disc's and compass's texts (9915, 9916) never show: `UI_TB_DAYNIGHT` and `UI_TB_COMPASS` (`0x6E5123`, `0x6E5196`) are made hidden (flags 0), and a control's pointer rest (`+0x74`, tested by `0x7327B0`) only starts inside `cUI_Control2_render` (`0x731F60` at `0x732197`), which returns at once when hidden.
  Slot texts 9906 and 9912 (`0x6E4FC0`, `0x6E5083`) never show either: slot controls are not bar children (no `cUI_Window2_addChild`), and step 9 checks only bar children (`0x727AC0`) and belt controls, while slots show item and art tooltips (**seen**, docs/re/evidence/interface.md, "The disc and the compass without tooltips").

## The help screen (`cUI_Manager_showHelp`, `0x75B4F0`)

### Its texts

Help texts are `global.res` strings 9900 to 9976, looked up by the hash of their decimal number (`0x672C90`, docs/02 §8).
Numbers shown by help modes: 9900, 9901, 9904, 9920–9923, 9925–9928, 9930–9934, 9940–9943, 9945–9947, 9950–9954, 9971, 9972 and 9976; the unshown startup hints are 9913 and 9914.
Numbers between them are other texts: 9902 and 9903 placeholders; 9906–9912 and 9915–9917 bar controls (9907–9911 show, 9906/9912/9915/9916 never, 9917 network button); 9924 mounted art slot.
9935–9939, 9944, 9948, 9949 and 9973–9975 belong to smith and master controls (**hypothesis** by wording; 9937 is COMBO page's, docs/re/arts.md); 9905 and 9918 are named by no code (**hypothesis** unused).

### Its toggle and its end

- H toggles bit `0x200` of interface manager flags (`+0x8`) in `cUI_Manager_receiveEvent` (`0x757840`, `xor` at `0x75878C`), either case (`0x84BCE6`), once game windows exist (flag 4) and nothing earlier (busy dialog or console) took the key.
  With Esc menu (`+0xB0`), saves (`+0xAC`), options (`+0xBC`) showing, or network flag `0x17EA344` set (written by `cUI_NetworkInfo`, unread), H does nothing; with world map (`+0x94`) showing, H still toggles help and M closes the map (**seen**, docs/re/evidence/interface.md, "The help in a new game").
  With `cUI_Purchase` (`+0xB4`) or `cUI_Horse` (`+0xC4`) showing, H still toggles bit `0x200` directly (`0x757DDE`–`0x75878C`), while `cUI_Purchase::onShow` (`0x6DD450`) sets bit `0x100` via `0x75B4D0(0)` so `0x758DC0` draws no tooltips or help boxes until `cUI_Purchase` hides.
  By contrast, `cUI_Horse::onShow` (`0x6BE330`) leaves bit `0x100` clear so mode-1 help boxes draw over `cUI_Horse` (**confirmed** and **seen**, docs/re/evidence/window.md, "H, Escape, I and P under UI_WND_PURCHASE and UI_WND_HORSE").
- Help ends on H again, on Esc (consumed directly by `cUI_Manager::handleEsc`, `0x7572C0`, even while `cUI_Purchase` or `cUI_Horse` shows), on event `(0x10, 7)` (`0x757A13`, sent when inventory hides at `0x6C6157` or combat master COMBO page hides in `0x6D24A0` at `0x6D2680`), and when game windows rebuild for a new game/load (`(0x10, 4)` clears `0x300`).
  With help off, Esc under `cUI_Purchase` sends a recursive hide event for `UI_WND_INVENTORY` that `0x758A22` swallows, so purchase, merchant and inventory stay open without opening `cUI_EscMenu`.
  With help off, Esc under `cUI_Horse` opens `UI_WND_ESCMENU` over it via `+0xB0` at `0x758A65` (**confirmed** and **seen**, docs/re/evidence/window.md, "H, Escape, I and P under UI_WND_PURCHASE and UI_WND_HORSE").
  Nothing else ends it: no timer, click, or other window (**seen**, docs/re/evidence/interface.md, "The help in a new game").
- The game runs underneath: toggling sets no pause, and help boxes are non-interactive tooltips, so clicks pass through to the world and windows beneath (**seen**, docs/re/evidence/interface.md, "The help in a new game").
- While the help is shown, windows open and close as usual, and the mode follows the screen frame by frame (below).

### Its boxes

- The boxes are 16 manager tooltips (`UI_WND_TOOLTIP`, `cUI_Tooltip`), created in `cUI_Manager_ctor` (`0x756A90`) via `0x75AF90` with font 1 and style `0x200`, their indices in tooltip list `+0x124` kept at `+0x56`.
- Each game frame `cUI_Manager_render` (`0x758ED0`) calls `0x75B4F0` with a mode; while bit `0x200` holds, it reads that mode's layout table (`0x17EE9D8`–`0x17EEBB8`) and text-number list (`0x9EC534`–`0x9EC5C8`), showing each entry in style `0x201` (`0x6E8860`: single-frame, `+0x24`, `+0x28`, `+0x2C`, `0x6E6EA0`), drawn by `0x758DC0`.
- The mode (`0x758ED0`), in priority order: none while saves, options, hero export (`+0xD0`, `cUI_Character`; docs/re/menus.md, "The choice of the hero", docs/re/window.md, "The windows") or Esc menu shows (`0x758DC0` draws no tooltip).
  Else 6 for world map; 4 for combat master (`+0xB8`) COMBO page (`0x6D1440`, page 0); 7 for exchange page (`0x6D1420`, page 1); 5 for merchant (`+0x90`); 3 for smith (`+0x8C`); 2 for inventory (`+0x84`, any of its three pages); else 1 (world, quest book, overview map, other windows).
  Merchant, smith and master open the inventory beside them, and their own modes win (**seen**, docs/re/evidence/interface.md, "The help in a new game"); hero class, bar state and network games do not change the boxes.
- Each box draws as a borderless black panel at ~0.38 background brightness (**measured** at text-free edges), at table `(x, y)` and width, height `20 × lines + 4` regardless of table height (**seen**, docs/re/evidence/interface.md, "The help in a new game").
  Text draws white from 4 pixels in, wrapped and justified except each paragraph's last line, with `<colorw=FFFFFF80>` words and text after `<color=FFFFFF80>` pale yellow ("The bar's and the column's tooltips" above).
  Boxes crossing the screen edge are clamped 16 pixels from the left and 32 from the right and bottom (**seen**, docs/re/evidence/interface.md, "The help in a new game").
- The boxes of each mode, by `(x, y, width)` and meaning; every mode's first box is 9900 (H opens help, all pale yellow):
  - 1, the world (`0x17EEB38`, numbers `0x9EC534`), three boxes (**seen** at start, over quest book and overview map, docs/re/evidence/interface.md, "The help in a new game"):
    - 9900 at (300, 100, 310), at the top;
    - 9904 at (10, 270, 270), at the left: Tab shows a map of the local area; Alt shows the names; Shift changes the gait between walking and running; Ctrl attacks from the place where the hero stands;
    - 9901 at (700, 270, 270), at the right: the mouse's cursor lights up when the combat art of the right action slot is ready; the right button makes that art; the zoom changes with the wheel or the keys - and +.
  - 2, the inventory (`0x17EEA20`, `0x9EC540`), nine boxes, same on backpack, combat arts and combos pages (**seen**, docs/re/evidence/interface.md, "The help in a new game"):
    - 9900 at (20, 80, 180), at the top left;
    - 9920 at (215, 20, 430), beside the statistics window: it shows the character's skills and attributes, and after a level-up the points to share among them;
    - 9921 at (215, 135, 430): the windows are active, and the pointer over their areas shows more about them;
    - 9923 at (215, 220, 430): the health and the experience the next level needs; the combat values, the current ones and the hit chance against the last foe; the damage values and the resistances, whose symbols are the kinds poison, magic and fire;
    - 9922 at (140, 450, 440), over the grid: the backpack holds every object and item found or bought; the combat arts' page shows every magic and combat art learnt; the combos' page the combos made at a master;
    - 9925 at (40, 625, 170), by the sort button: it sorts the inventory;
    - 9926 at (670, 450, 230), over the equipment: the place for armour and jewellery;
    - 9927 at (60, 730, 250), over the bar's left slots: weapons and shields go in this slot;
    - 9928 at (720, 730, 250), over the bar's right slots: combat arts or combos go in this slot.
  - 3, the smith (`0x17EEAC0`, `0x9EC568`), four boxes (**seen**, docs/re/evidence/interface.md, "The help in a new game"):
    - 9900 at (300, 600, 310);
    - 9945 at (150, 60, 300): the weapon goes onto the smith's field, and the switches at the left show the smith's arts that can be used on it;
    - 9946 at (150, 200, 300): rings, amulets and special objects are put in or taken out with the mounts;
    - 9947 at (460, 250, 280): the icons at the right are the smith's arts, dragged onto the object's free mounts.
  - 4, the combat master's COMBO page (`0x17EEB70`, `0x9EC578`), six boxes (**seen**, docs/re/evidence/interface.md, "The help in a new game"):
    - 9900 at (300, 600, 310);
    - 9930 at (80, 50, 210): every art used here can be taken out here;
    - 9932 at (80, 130, 420): up to four combat arts go into the slots to make a new combo, a left click takes an art out, and a combo used makes its arts in turn;
    - 9931 at (350, 300, 250): every combo used can be taken out here;
    - 9933 at (100, 420, 510): the last step, a combo made opens the combos' page, where it goes into a free combo slot and from there onto the bar's right slots like an art;
    - 9934 at (100, 520, 510): on the combat arts' page the arts are dragged with the mouse into the master's slots.
  - 5, the merchant (`0x17EEAF8`, `0x9EC590`), five boxes (**seen**, docs/re/evidence/interface.md, "The help in a new game"):
    - 9900 at (300, 600, 310);
    - 9940 at (150, 45, 220), under the tabs: the tabs of the item groups;
    - 9941 at (200, 150, 250): on the merchant's goods a left click on an item asks about its purchase, a right click buys it at once;
    - 9942 at (200, 420, 250): an item of the backpack laid onto the merchant's goods is sold, or sold at once by Shift and a left click;
    - 9943 at (750, 380, 300): the hero's wealth.
  - 6, the world map (`0x17EE9D8`, `0x9EC5A4`), six boxes (**seen**, docs/re/evidence/interface.md, "The help in a new game"):
    - 9900 at (250, 100, 310);
    - 9951 at (50, 200, 250): the books mark the quests' places, a lit one the latest entry, an open one a quest under way and a closed one a quest solved;
    - 9950 at (350, 200, 300): the map scrolls as the mouse moves with the right button held, and the left button held shows the overview map at the pointer;
    - 9952 at (700, 200, 250): the light areas are the regions travelled through;
    - 9953 at (100, 600, 300): a left click on the waypoint's marker takes it onto the pointer, a left click on the map marks a waypoint, and the compass's arrow then points at it;
    - 9954 at (600, 680, 200): M leaves the world map.
  - 7, the combat master's exchange page (`0x17EEA90`, `0x9EC5BC`), four boxes (**seen**, docs/re/evidence/interface.md, "The help in a new game"):
    - 9900 at (300, 600, 310);
    - 9971 at (30, 100, 350): the upgrade slots take two to four runes for an exchange, two giving a random rune, three a random one of the hero's own, four one of the hero's own freely chosen;
    - 9976 at (30, 270, 350): the exchanged rune is made here, learnt at once by a right click or put into the backpack, and with the ratio 4:1 arrows choose the combat art's rune;
    - 9972 at (430, 280, 250), by the button: a click makes the exchange.
- The other branch (`0x200` clear, `0x400` set) shows 9913 at `(425, 100, 210)` (H toggles help) and with `0x800` also 9914 at `(425, 170, 210)` (Tab shows overview map), `0x758DC0` drawing help tooltips alone.
  The handler clears both bits on the first key or mouse event (kinds 4 and 2), and the help branch clears them; `cUI_Manager_createGameWindows` sets `0x800`, but no code sets `0x400`, so the hint never shows (**hypothesis**; **seen**, docs/re/evidence/interface.md, "The help in a new game").

### What its texts tell beside the keys

- Of keys, world boxes tell H, Tab, Alt, Shift, Ctrl, wheel, - and +; inventory tells only H; merchant tells Shift + left click; world map tells M; the others tell left and right mouse buttons alone.
- Against code: Tab holds overview map (docs/re/maps.md, "The overview map"); Alt holds labels ("The labels on Alt" below); Shift holds walk, no toggle (docs/re/window.md, "The input"); Ctrl + click attacks in place (docs/re/fight.md, "The hero's attack"); zoom -/+ are keypad keys (docs/re/window.md, "The input").
- Non-key facts: cursor glow when right-button art is ready and accepts the target (docs/re/cursor.md, "The point, the size, the tint and the buttons"); window tooltips on hover; post-level-up statistics points; hit chance against last foe; resistance symbols.
  Also window areas (equipment, bar slots, smith field and mounts, master slots, merchant tabs, hero gold), world map books/explored areas/waypoint/compass arrow, and rune exchange rules.

## What changes with the hero's state

- Level: the slots a side (1, 2, 3, 4, 5 at 1, 2, 8, 16, 30) and with them the rail's length and the bar's mouse area.
- Health: the ring's red share, the glow below a quarter, the red alarm once below the warning level.
- Experience: the bar under the portrait.
- The clock: the disc's angle.
- Markers: the needle and the pins; a new marker's sonar.
- Arts: each art slot's split by its regeneration, the vivid picture for the selected ready art, the burn on the message `0x35`.
- Riding, the Vampiress's night form, points to spend, potions on the belt, the selected weapon set and art.

## Open questions

- The right rail's middle piece in the frames matches neither image 9 nor 10 well at x 570 (its chain's knot at 641–660 fits image 9; the wavy line left of it does not show).
- `0x6D60E0`; the control at `+0x160`.
- How the bar scales at the original's other resolutions (the windows' rectangles are fixed at 1024 × 768 here).
- Whether the compass's sonars fade with the radius as the hero's alarm does, ⌊(1 − r/500) · 255⌋.

## The labels on Alt (`cWorldView_drawOverheadLabels`, `0x627180`)

Functions: `0x627180`–`0x6280E5`, `0x6620B0`–`0x66232C`, `0x44CF20`–`0x44D4AC`, `0x62FA80`–`0x62FF40`, `0x631700`–`0x631D40`.

- The world view's render calls it once a frame after the objects are drawn; it reads `GetAsyncKeyState(VK_MENU)` itself into the view's flag `+0x10` bit `0x4000`.
  With Alt held it lays out and draws one list for every kind, the items' labels (docs/re/items.md, "On the ground") among them; without it, only a network game's name tags (below).
- **The list** (`+0x96B30`, entries of 28 bytes: the object's id, its box on the 1024 × 768 screen, and the label's place) is filled by the objects' draw in their order.
  It holds every `cObject3D` whose model is loaded and whose box reaches into the screen with a margin of 200 pixels, but the arrows (category 27).
  It also holds the stargates 802 and 1180 and the `cObjectFRZ` with boxes of 100 × 200, and the scripts' mouse-over spots (their id with the bit `0x80000000`), which the labels skip.
- **Which take a label** (`0x627264`–`0x6272C2`): an object whose type lacks the items table's bit 26 (`0x43F5F0`) and whose query 10 answers 0, or a mount (`Creature.pak` class 4).
  The query 10 is 0 for a creature, an item and a special; a container answers its emptied bit (`+0x14` bit `0x4000`), so an emptied container has none.
  There is no test of distance, of sight, of life or of the screen beyond the margin.
  So the hero, NPCs, hostile creatures, unemptied containers and specials take labels; the 46 creature types with bit 26 (crabs, fishes, crows, bats, rabbits, pigs, cows, deer, bulls, sheep, horses, chickens), the 119 doors, arrows and chests 1338–1341 never do (**derived** from the tables).
- **The link** (`0x627303`, `0x6276D9`): where the object's query `0x43` (`0x55D260` at `0x55D9ED`) names an object, that object gives the text and the colour, and the label is drawn only where its type lacks the bit 26.
  For a creature, query `0x43` returns equipment slot 18 (`+0x1EC`, a rider's mount or a mount's rider, docs/re/horses.md, "The types and the links"), not a follower's master (`+0x251`).
  Thus a ridden horse shows its rider's name, and a follower on foot takes its own text and colour (**seen**, docs/re/evidence/interface.md, "The labels of a rider and a horse" and "The label of a hired follower").
  A mounted rider (hero or NPC) is out of the world (`+0x14` bit 2 via `0x5FC8B0`), absent from every cell chain (`0x62AE90`), and drawn recursively by its mount's `cCreature_render` (`0x599910`, `0x59A341`), which never calls `0x44CF20` or appends to `[view + 0x96B30]`.
  Thus only the mount enters `[view + 0x96B30]`, and only unmounted horses holding bit 26 (550–558, admitted by `0x4266F0` at `0x6272BB` with query `0x43` answering 0) insert invisible rectangles into `cLabelLayout` (`0x627610`) that can displace nearby labels before Loop 2 (`0x62771E`) skips drawing them.
  Mounts lacking bit 26 — saddled blood-terror 201, black rider's horse 261 (class 4), and boat 1879 (class 3, not matched by `0x4266F0`) — pass the first gate directly at `0x6272AF` with query 10 answering 0.
  When ridden, their query `0x43` swaps to the rider; when unmounted, 201 and 261 draw their own labels from `global.res`, while an unnamed 1879 (absent from `global.res`) draws an empty 6 × 20 panel like stargate 1180.
- **The text** (`0x44A250`, `0x44A200`): the text of the object's key `+0x3C` (the hero's player name, an NPC's script name, an item's made name), else of its type number; gold `"%d %s"`, its amount and its name; nothing more.
- **The colour** (its query 2, `0x627964`): a creature `0xFFA0A0A0` dead, `0xFFFFA0A0` hostile either way to the local player, else `0xFFFFFFFF`; an item, a container or a special its item's colour (`0x5C13C0`; `0xFFEFEFEF` for the container 1335, **derived**); under the cursor `0xFFFFFF80`, where its point lies within the text's rectangle, edges included.
- **The box** (`0x44CF20`): a living creature takes its type's `W`, `H` and lift `c` (`0x428850`; 20, 170 and 0 by default, heroes included) about its point, spanning `x ± W` across and `[y − (H + c), y + H/6 − c]` along the ground (docs/re/cursor.md, "The chooser's tests, in order").
  Any other object uses its model's bounds; each side is at least 35 about its middle, and a ridden mount's box is halved.
  The label wants its place 3 left and 1 above the box's top left, as wide as its text and 6, as high as the font's `A`.
  Sizes `W`, `H` and lift `c` by creature type (`0x428850`; `c = 0` unless noted):
  - `60, 110`: flight lizard and types 56–59; `25, 180`: orc champion, 41–43, 67; `30, 195`: clothed ogre, 40, Anducar, demon prince and fire variant, 187, 189, 251, 252; `25, 190`: gargoyle, 60–62, 68.
  - `30, 230`: troll, 51, giant; `100, 280`: dragons (52, 74, 88, 100–103), slime worm queen, hornet queen, larva queen (336 with lift 60); `30, 430`: big demons (53, 94) and Anducar's demon; `40, 230` (lift 80): flying demon (54) and 167.
  - `75, 280`: giant spider; `30, 70`: scorpion, insect larva, 195; `20, 20`: small spider, crows (513–516), chickens (560–563, 565, 566), birds and bats (589, 590, 594–596).
  - `60, 160`: unicorn, black rider's horse, cows, bears, bulls and horses (523–528, 530–533, 536–538, 540, 541, 550–558); `40, 40`: medium spider; `60, 70` (lift 40): hornet (190).
  - `50, 80`: giant fly (335 with lift 60), hornet hunter, wolves (512, 567–570), pigs (520–522), wild boars (543–545); `15, 50`: dummy (1249); every other `20, 170`.
  Wolf 512 (`50, 80`) gives 91 left and 71 up vs default 38 and 150 (**seen**, docs/re/evidence/interface.md, "The labels at the smith of 50,44" and "The labels at the Seraphim's start").
- **The layout** (`cLabelLayout`, `0x6620F0`): in the list's order, up to 128 tries of the wanted place moved by table `0x963A2C` (`(−4, 0)`, `(4, 0)`, `(0, −2)`, `(0, 2)`) at try `k mod 4` times `⌊k/2⌋`: 2 up, 2 down, 8 left, 8 right, 6 up and on.
  A place touching a laid label is not free, a label with no free place is not drawn, and there is no screen clamp.
  Five labels at one place with font 1's height of 20 (`0x651780`) so stack at 0, 22 up, 22 down, 46 up and 46 down, left edges aligned (`0x6620F0`, where ±42 touches ±22 under `<=`; **seen**, docs/re/evidence/interface.md, "Font glyph UV insets and overhead label height").
- **The panel** is the laid rectangle in `0xCF303030`, the text at its top left moved 2 right and 2 up, for every kind.
- **The pick**: each laid label's place is written into its entry's second rectangle, which the mouse's pick reads where no object's own rectangle is picked and Alt is held (`0x6270A0`, docs/re/cursor.md, "The chooser's tests, in order"), so that a labelled item, creature or container is picked by its label.
- **A foe's values**: when the local hero holds `+0x4F0` bit `0x80000000` (set 3 at 4 pieces, `UI_KNOW_ENEMY`, docs/re/sets.md), the label of a picked hostile creature (`0x549000`, `cMouse +0x6C`) uses format `0x95FBA4` for layout width (`0x62737F`) and draw (`0x6279E8`).
  It shows the name and three lines of two-letter tags and whole numbers (`__ftol`): health (`0x549460`), attack and defence (`0x56AA10`, `0x56AA90`: × difficulty `ProzAW` for non-heroes), and each resistance × factor (`+0x66`–`+0x72` × `+0xD6`–`+0xE2`).
  Each kind's mean damage is `(l·F + m·F)·0.5` (`+0x96`, `+0xA6`, `0x563FD0`, `0x564070`, `0x564110`, `0x5641B0`, halved for weapon class 8 or 0 with a right-hand item; docs/re/character.md, "The window"; **seen**, docs/re/evidence/interface.md, "The labels at the smith of 50,44").
- **Not drawn here**: the townsfolk's activity icons, which `cCreature_render` draws under Alt itself (`0x599F4D`, the table `0x959830` by `+0x261`); and in a network game with `SHOW_HEROINFO`, without Alt, the players' heroes' names centred 35 above their boxes in their classes' colours (`0x627D30`).
- **The doings' icons**: `cCreature_render` (`0x599F4D`–`0x599FC9`) reads `GetAsyncKeyState(VK_MENU)` for each creature showing no dialogue icon, with flags matching `0x1006DCF8` (`+0x1F4`: townsfolk 8, `0x400`, `0x8000`; guards `0x4000`; standers `0x800`, `0x1000`; jugglers `0x10000000`; animal bits) and class ≠ 6 (`Creature.pak`).
  Where doing `+0x261` maps via `0x959830` to `1..=0x5A`, it draws the icon via `0x4090D0` (same square, pulse and phase as dialogue icons), untinted (`0xFFFFFFFF`) for `0x40`–`0x5A` and tinted yellow (`0xFFFFFF00`) for doing 37 (`0x21`); later label panels cover it.
  The table's 38 entries: 0 none, 1 `sim_follow`, 2 `sim_talk`, 3 `sim_listen`, 4 `sim_fight`, 5 `sim_guard`, 6 `sim_quest`, 7 `sim_sleep`, 8 `sim_panic`, 9 `sim_door_where`, 10 `sim_door_panic`, 11, 12, 14, 22–25 and 27 `sim_walk`, 13 `sim_nervous`, 15 `sim_romance`.
  Entries 16–37: 16 `sim_animal_where`, 17 and 26 `sim_visit`, 18 `sim_going_home`, 19 `sim_bbq`, 20 `sim_door_locked`, 21 `sim_door_wrong`, 28 and 29 `sim_farm`, 30–36 talk topics (`0x41`–`0x47`), 37 trader icon `0x21`.
  Townsfolk behaviour (`0x4EF150`) and meetings (`0x4FC490`) write `+0x261` as a creature takes one up, cleared only by the next: 0 when roll stops (`0x4F31E5`) or meeting starts; 1 following partner (`0x4EF188`); talker 2 (or `30 + rand() % 7` at even odds) and partner 3 (`0x4FC618`–`0x4FC650`); slapper 35 and slapped 30 (`0x4FC75E`, docs/re/ai.md, "Partners").
  Guards write 5, or 4 with a foe within 500 (`0x4EFB03`, `0x4EFB31`); standers 6 (`0x4F46C9`); evening way 7 (8 in danger, `0x4F0F72`), outdoors to door 9 (10 in danger, `0x4F1037`), indoors 13 (`0x4F1AAB`), without door 11 (12 in danger, `0x4F2FEB`, `0x4F1875`; docs/re/ai.md, "Danger and the Daemon"); leaving house by day 14 (`0x4F1B49`).
  By day's roll: 15 partner, 16 animal, 18 home, 26 house, 37 trader (`0x4F237A`–`0x4F29D4`; 17 is immediately overwritten by 18); child's play 11.
  Other stores to `+0x261` in `0x4EF150`:
  - 19 when a townsperson that walked to an animal (roll 1) and stayed 0–2 runs ends the stay and re-decides (sub-state 4, `0x4F3634`; **hypothesis**: shows for a tick at most);
  - 20 when one stopped short of a door finds no path to the nearest door > 150 away, and 21 walking to it (sub-state 5, `0x4F3798`, `0x4F37E4`);
  - 22 when a farm animal (`0x10`, `0x20`) steps away from a creature (`0x4F092A`) and 23 strolling about home (`0x4F0A5C`); 24 when a wild animal (`0x40`, `0x80`) flees (`0x4F0457`), 25 walking home or strolling (`0x4F054C`), 0 otherwise (`0x4F058F`);
  - 27 when a townsperson whose roll stops (10–25) within 24 of a door walks off within 250 (`0x4F332F`), in trader-visit sub-state 12, then plays `*_TALK_A` and enters a house with doing 37 (`0x4F3E25`, `0x4F3E57`; docs/re/ai.md, "The roll");
  - 28 (`0x4F28B1`) and 29 (`0x4F3CFD`, `0x4F3DE4`) only after finding a field, which never succeeds (docs/re/ai.md, "The roll").
  Thus animal doings 22–25 show only for non-class-6 types holding farm or wild flags: cows 524, 526, 528 (class 5) and horses 550–558 (class 4) have farm flags, while every listed wild animal is class 6 (**seen**, docs/re/evidence/interface.md, "A cow and a horse in the starting chapel").
  **Seen**: docs/re/evidence/interface.md, "Townsfolk doings 19, 20, 21 and 27 probed at the Seraphim's start".
- **The box of a model**: a creature takes its type's `W` and `H` only while `+0xB0` bit 2 is clear (`0x44D08A`), or for dummy 1249; bit 2 marks dying/dead (set in death action `0x53ECA0` at `0x53FB4C` every tick while lying and four other kill sites, cleared only at standing action start `0x544890`), so a killed creature's label follows its body's bounds.
  Every other object (dead creatures and containers included) uses model bounds (`+0xD8`–`+0xEC`), reset and grown during draw (`0x44B230`) from posed mesh vertices (`0x405C90`, `0x40C790`): every vertex for < 12, every 2nd for < 23, every 3rd for < 33, else every `⌊n/11⌋`-th.
  Bounds wider than 1,500 across, or with both ends of a ground axis > 400 from the object's point to one side, are replaced by a box of 10 about the point (`0x44D19x`); corners `(min x, max y, min z)` and `(max x, min y, max z)` project via device matrices (`0x623B60`, **derived**: screen extremes).
- **The specials** (`cSpecial3D`, categories 7, 15 and `0x1D`–`0x1F`): signposts 4993–4999 (category 15) lack bit 26 and take a label of their key or type in item colour (`0xFFEFEFEF`) about their model's box, with no distance/sight test beyond drawing with model loaded (`+0x14` bit `0x4000000`).
  Of FX objects only stargates 802 and 1180 are listed, with 100 × 200 boxes (`0x5B6680`: top left 50 left and 200 above gate's screen point, place scaled, size unscaled); 802 has bit 26 and takes no label.
  Stargate 1180 (`FX_STARGATE_UW`) lacks bit 26 and answers query 10 with 0 (`0x5A61A0`), taking an empty label: its text falls from `+0x3C` to type name (`0x428830`) to id 0 (`0x44A200`), and add-on scripts create 1180 unnamed or with `NON_UNIQUE` (cleared by `CreateObj` at `0x4869ED`; `OMO_Wegpunkte_*`, quest 21, `enable_pong_sports`), yielding empty default text (`0x672BA0`, `0x672C90`).
  Its panel is 6 pixels wide (`0 + 6`, `0x6275F8`) by one font line high, placed 3 left and 1 above box top left, drawn untested in `0xCF303030` (`0x627726`).
  So under Alt a dark 6-pixel sliver stands about 53 pixels left of and 201 above the foot of each add-on gate (**seen**, docs/re/evidence/interface.md, "The Underworld's gate under Alt").
- Not read: the order of the objects' draw lists (the layout's priority), what sets the view's flag `0x8000` (the creatures' boxes doubled), and why the hero's look kills at `0x547668`.

## The info lines (`cUI_TextLines`)

- `InfoPlayer` modes 0–2 post engine event class 6, kind `0x20` (`+4` `0xB`, `+8` `0x10`, `+0xC` 3, `+0x10` text id; `0x4AE490`–`0x4AE4FF`); `cEngine_receiveEvent` (`0x618090` case `0xB`) resolves the string (`0x6725E0`, `0x672C90`) and passes it via `0x75A770` (kind `0x10`, 3, string, colour) to `UI_WND_TEXTLINES` (`+0x14C`, `cUI_TextLines`, vtable `0x897180`, made `0x722D80`, 1024 × 768).
  An `InfoPlayer` of mode 3 plays `UI_CLICK01` (7000) and, where it carries a text, posts kind 1 with font 3 (`0x4AE350`), appending white (`0xFFFFFFFF`) lines to the top-left log list (`+0x15C`, `0x7237D0`).
  `0x723020` draws those lines at (10, 10) over `0x7F3F3F3F` up to `CHAT_LINES` (`0x81BE40`, default 8, max 32) in single player too; across the 20 trees only `QIS_OnEnter7618` (`res:NQ_7618_INFOPLAYER`, 11 trees) uses mode 3.
  `cUI_TextLines::add` (`0x7237D0`) has only three callers (`0x75A770`, `0x75A7A0` and `0x75C790`), serving multiplayer trade (`0x6E9590`, `0x6EC130`, `0x6EC3D0`, `0x75C790`), chat (`0x6EE6D0`, `0x6F8930`, `0x7ED4A0`) and `cEngine_receiveEvent` case `0xB` from `InfoPlayer` (`0x4AE350`), `SetOnCollect` (`0x4AAAE0`), `SetOnKill` (`0x4AA630`) and region pacification (`0x423CB0`).
  Picking up a non-quest item (`0x558080`, `0x4EC560`) never pushes to `UI_WND_TEXTLINES` (docs/re/items.md, "Picking up").
- Add (`0x7237D0`): font 3 (AntiquaSSK 16), text wrapped at width 1024, each line appended as a `0x1C`-byte entry to `+0x168` (font, alpha `a = 1`, age `p = 0`, unread colour, string); kind `0x10` ignores caller colour; kinds 1–4 are top-left chat/log lines (`+0x15C`); no cap.
- Update (`0x723550`), called from `0x758ED0` each frame using real clock (`0x641520`, runs through pause): `p` grows by frame time, past `T` `a` falls by it until removal at 0; `T` is `CHAT_DELAY` from `Settings.cfg` (`0x81C1B0`, `0x9E4D30`), 8 when absent.
- Draw (`0x723020`, second loop `0x7232E7`–`0x723535`): each line in 1024 × 32 at y 170 (stepped down by font virtual `+0x28`, 25 for font 3), horizontally centred (flag 1), top-aligned.
  Plain line draws while `p > π/6` (0.5236 s) in `⌊255·a⌋ << 24 | ARGBInfoText & 0xFFFFFF` (balance `+0x95C`, hex `0xFFFF8000`, orange; docs/02 §6.3).
  After it, while `p < π/3` (1.0472 s), its glow draws 64 times at offsets `−7, −5, −3, −1, 1, 3, 5, 7` on both axes (none at 0) in `(255, ⌊212·s⌋, ⌊30·s⌋, ⌊60·s⌋)` for `s = sin(3p)` (`0x8971C4`, `0x890F18`, `0x890DC8`), flags `0x1001` (`0x1000` additive `SRCALPHA`, `ONE`).
  At peak (0.524 s) the copies saturate white in the middle, pink around it and crimson at the 7-pixel band edges, gone at 1.047 s (**seen**, docs/re/evidence/interface.md, "The info line of the Seraphim's act").
  Textures `fx_multiTexBase06` (`+0x17C`) and `fx_multiTexGlow02` (`+0x180`) load unused (flag `0x800` never set).
- So a line glows for 1 s, shows plain orange from 0.5 s, holds to 8 s and fades by 9 s.
  Lines hide while world map (`UI_WND_MEGAMAP`, `+0x94`), saves (`+0xAC`), options (`+0xBC`) or hero export (`+0xD0`, `cUI_Character`, made `0x70C1D0`; docs/re/menus.md, "The choice of the hero") shows, their clocks running on.
- Font heights: each table font is created by GDI (`0x64DCB0`, `CreateFontIndirectA`) at `−MulDiv(size, 96, 72)`, weight 400, antialiased with `FONTAA`, and virtual `+0x28` (`0x651780`) returns `tmHeight` (`+0x200C6`), also used by the overview (`0x6C6E8D`).
  Font 3 (AntiquaSSK 16) is 21 pixels an em and its line 25 (25.05 from 953 ascent + 240 descent of 1,000 units in `font/ANTQS__.TTF`, **estimate** for GDI rounding; overview lines **measured** 25 apart, docs/re/maps.md, "The overview map (`UI_WND_OVERVIEWMAP`, `cUI_OverviewMap`)").
  Each glyph is uploaded (`0x64E1D0`, `0x64E4D8`–`0x64E794`) into a `(cx + 2) × (cy + 2)` cell with texture coordinates inset by `+0.5/256` at left and top (`0x8906F0`), `−0.5/256` at right, and `−2.0/256` (`0x8906F8`) at bottom, then drawn across a full `(cx + 2) × (cy + 2)` quad with bilinear filtering (`0x650449`–`0x6504DC`, `0x64F8C7`).
  That stretches `(cx + 1) × (cy − 0.5)` texels over `(cx + 2) × (cy + 2)` pixels: vertically `(cy + 2)/(cy − 0.5)` (`22/19.5 ≈ 1.128×` for font 1, `27/24.5 ≈ 1.102×` for font 3) and horizontally `(cx + 2)/(cx + 1)` (`1.07–1.12×` for typical widths).
  This UV stretch accounts for the ~23 px apparent em size, 16–17 px capitals and 1.09–1.12 scale at 25 px line stepping (**seen**, docs/re/evidence/interface.md, "Info lines' pitch and font 3 scale measured on frames" and "Font glyph UV insets and overhead label height").

## The fonts' pen and the kerning (`cFontTTF2`)

- Font 0 is bitmap `FONT_SYSTEM.TGA` (`cFsFont`, `0x648CD0`); fonts 1–7 of table `0xA1CDB4` (`0x44`-byte entries: face name, size, `AA`, `FF`) are created by `0x8152D0` as `cFontTTF2` (`0x64D9B0`) when its flag is set, else `cFontTTF` (`0x64B120`, unread).
  The running original makes `cFontTTF2`s: AntiquaSSK 13, Carolingia 12, AntiquaSSK 16, Carolingia 20, 16 and 18, and AntiquaSSK 8, each `AA1 FF1` (**seen**, docs/re/evidence/interface.md, "The fonts that the running original makes").
- When a `cFontTTF2` initializes (`0x64DCB0`), it queries `GetKerningPairsW` (Unicode thunk `0x8310CE`) into a buffer at `+0x200F4`, sorts the vector `+0x200F8`..`+0x200FC` (8-byte entries: packed pair word and kerning amount), and frees the buffer (`0x64E1A9`).
  Nothing ever copies pairs into the vector: the constructor leaves it empty (`0x64DA49`) and no other code writes it.
- Pen (`0x64E9C0` at `0x650860`–`0x650945`), text width (`cFontTTF2_textWidth`, `0x650F70`) and word width (`0x651300`) look up each pair in that empty vector and take −1.
  So a glyph followed by another glyph steps its cell width (`+8`) less 1 pixel, while a glyph before space, line break or end steps its full cell width, and a space steps `+0x200CA`.
  The cell is whole-pixel text extent plus 2 (1 px margin each side; docs/re/maps.md, "The places, the people, the portals, the frontier and the pacified areas"; **seen**, docs/re/evidence/interface.md, "The wrapped lines of the quest book and a dialogue"), so glyphs in a word stand 1 px wider than their advances, and a word's last glyph 2 px.
  Under languages 7 and 8 (`0x17E7D4C`; **hypothesis**: Asian languages) the step is the advance alone.
- Thus the original applies no kerning pairs: letters step by cell width minus 1 (1 px wider than whole advances).
  The dialogues' window (`UI_WND_TOOLTIP`) and the items' and bar's tooltips (fonts 1, 3 or 7; "The tooltip (`cUI_Tooltip`)" above) draw through this same pen (**seen**, docs/re/evidence/interface.md, "The pen's lookups in the quest book and a dialogue").

## The wrapped texts' lines (`cFontTTF2`)

- Pen (`0x64E9C0`, `thiscall`: rectangle with word width `+8` and height `+0xA`, text, text, flags) wraps with flag `0x100` and justifies with `0x400`; flag `0x200` only measures, writing line count and max width into the rectangle.
  Flag `0x80` vertically centres text by shifting `y` by `(h − lines·tmHeight)·0.5 − tmHeight` (**confirmed**).
  It lays out the text first (`0x64EBE3`–`0x64F4E7`), one line at a time, into 16-byte line records (`+0xAC`..`+0xB0`: space count, words' width, space step, ended-by-break flag), then draws it.
- **The word's measure** (`0x651300`): from first char to next space, line break (10) or end, summing each glyph's cell width (`+8`) minus 1 whenever anything other than space or end follows (line breaks and tags included); image tag `\g` adds its image width.
  So a word measures as the pen draws it, except before a line break, where the pen draws its last glyph 1 px wider (whole cell).
- **The cell** is whole-pixel text extent (`GetTextExtentPoint32W`, `0x64E1D0`) plus 2 (1 px margin each side; **seen**, docs/re/evidence/interface.md, "The wrapped lines of the quest book and a dialogue"; docs/02 §11).
  Pixel em size is `MulDiv(size, 96, 72)` negated (`0x64DD30`): 17 for font 1 (AntiquaSSK 13), 16 for font 2 (Carolingia 12), 21 for fonts 3 and 5 (AntiquaSSK/Carolingia 16), 27 for font 4 (Carolingia 20), 24 for font 6 (Carolingia 18), and 11 for font 7 (AntiquaSSK 8).
- **The space** is `tmHeight >> 2`: setup queries `GetTextMetricsA` (`0x64DDBE`), stores `tmHeight` at `+0x200C4` (virtual `+0x40`) and `+0x200C6` and `tmMaxCharWidth` at `+0x200C8`, and writes `tmHeight >> 2` into `+0x200CA` via `+0x44` (`0x64DEF5`–`0x64DF05`, sole writer `0x651810`).
  Measured spaces: 5 for font 1 (`tmHeight` 20), 6 for font 3 (25) and 7 for font 6 (28), vs face own spaces 4.66, 5.75 and 4.80 (**seen**, docs/re/evidence/interface.md, "The wrapped lines of the quest book and a dialogue").
  **Confirmed** by `GetTextMetricsA` on `ANTQS__.TTF` at `lfHeight = −11` (font 7, AntiquaSSK 8, `0x64DD1C`–`0x64DD38`): `tmHeight` 13 (`OS/2` ascent 10 plus descent 3) and space 3 (`13 >> 2`).
- **The layout's test** (`0x64EC14`–`0x64EC8D`): skips leading spaces, line breaks and carriage returns, then accepts the next word while line width + word < rectangle width (`CMP`/`JGE` at `0x64EC80`, strictly below width).
  Each accepted word appends itself and a space, trailing spaces are skipped, and a line break ends the paragraph; a word that fails starts the next line.
  A first word wider than the rectangle takes its own line and widens the working width to word + space (`0x64F03A`), unless flag `8` breaks mid-word.
- **The drawing's breaks** (`0x64FC32`–`0x64FEE0`): at each inter-word space the pen measures the next word; multi-line justified text breaks by its layout records (space count), while other wrapped text breaks only when pen + next word > width (`FCOMPP` at `0x64FED7`), keeping a word that reaches width exactly.
- **Justified**, wrapped lines distribute free room evenly across spaces (`(width − words_width) / spaces`, `FIDIV` at `0x64F0ED`, float pen `+0x1C`); a paragraph's last line and break-ended lines step by the font's space.
- Quest book right page (font 1, width 300, flags `0x2500`, space 5; 96 words: its 4-word task line and three body paragraphs of 92 words) matches these rules (**seen**, docs/re/evidence/interface.md, "The wrapped lines of the quest book and a dialogue").
  Book list (width 284, fonts 1/5, `0x100`/`0x300`), title (width 316, font 6, `0x101`/`0x301`), and dialogue/statue window (font 3, width 624, flags `0x500`, space 6) match likewise.

The faces' `hdmx` tables hold the whole advances at 9 to 24 pixels, the sizes of every font but the font 4, and the `tmHeight` comes from their Windows ascent and descent (docs/02 §11); the font 4's 27 pixels have no record (**hypothesis**: GDI hints the advances there).
