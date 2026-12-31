# The quest book (`UI_WND_QUESTBOOK`, `cUI_Diary`)

Status: **confirmed** by code in GOG `Sacred.exe` 2.28 unless marked otherwise.
"Measured" means compared against frames of the running original at 1024 × 768.
All places are pixels of the 1024 × 768 screen; "image N" is the entry N of the interface's images' table at `0x9ECEB0` (docs/02 §11, docs/re/interface.md).
Implemented in `opensacred-game` (`drops`, `minimap`, `quest_book`) and `opensacred-rules` (`drops`, `explored`, `fight`, `quests`, `statistics`) (generated from the code's citations of this note).

## The window

- `cUI_Manager_createGameWindows` makes the diary (`0x6AE880`, made at `0x759E98`) at (64, 64), 832 × 576; a control's place adds its parents' (`0x732350`).
- Its methods (vtable `0x8963E4`): events `0x6AED40`, the test of a point `0x6AF1B0`, show and hide `0x6AEAC0`, the draw `0x6AEEC0`; the init `0x6AF440`, the main tabs' layout `0x6AF250`, a main tab's selection `0x6AF0E0`.
- The picture of the book is six statics of 256 × 256 (`GUI_BOOK_BASE1` to `6`) from (128, 128), three across and two down: 768 × 512 from (128, 128) to (896, 640).
- A point is the window's from x 128 to 896 and y 64 to 640, or on any visible bookmark of the selected tab's book (`0x6B35F0`, looping all 7 chapters `0..=6`), which stick out left of x 128 (chapters 0 to 4) and right of x 896 (chapters 5 and 6) (**confirmed**).
- The close button (image `0x167`, `GUI_main_15`, 34 × 34) stands at (861, 129).
- Each page's parchment is four statics over the picture: for the left page from x 128 and the right one from x 512, (0, 0) and (0, 256) of 256 × 256 and (256, 0) and (256, 256) of 128 × 256 of the page, from y 128.
  Each page takes a set of four images (`0x9E05D4`, the four sets `0x5A7` to `0x5B6`, `GUI_BOOK_SHEET1A` …, the C picture split in two halves), rolled apart once as the window is made (`0x6AF440`) as `⌊(rand() · (1.0f / 32767.0f)) · 3.0f⌋` (`0x890718`, `0x890768`, `__ftol` at `0x84A1F4`).
  The roll runs on the main thread's 24-bit x87 precision (`WinMain`, `0x817B30`; **confirmed** and **seen**, docs/re/evidence/questbook.md, "Main-tab tooltip, class page, tab sounds and Silver statistics"), where `rand() == 32767` rounds `1 − 2^-30` up to `1.0f` and reaches the fourth set (`0x5B3`–`0x5B6`, index 3) with probability 1/32,768.
- The draw (`0x6AEEC0`) draws the six pieces, the main tabs, the selected book's bookmarks (`0x6B2B10`, pass 1), the parchment, the close button, then the selected book's pages and arrows (pass 0); so the tabs and the bookmarks show only where they stand out of the parchment.
  The hovered main tab shows its tooltip via `0x75B430` in style `0x20B` (borderless, one-frame, top-left at `(tab.x + 32, tab.y)`, kept 16 pixels within `1024 × 768`; **confirmed** and **seen**, docs/re/evidence/questbook.md, "Main-tab tooltip, class page, tab sounds and Silver statistics").

## The main tabs

- Four tabs of 64 × 102 (`GUI_BOOK_TABS`, `GUI_BOOK_TABS2`) at x 164 + 72 · i, at y 96, the selected one at y 72 (`0x6AF0E0`): the quests' (image `0x5BD`), the hero's, the information's (`0x5BC`) and the statistics' (`0x5BF`), their tooltips `UI_TOOLTIP_QBOOK_QUESTS`, `_HERO`, `_INFO` and `_STATS`.
- The hero's tab's image by the hero's type (`0x603E30`'s `+0x10`): 1 `0x5B7`, 2 `0x5B8`, 3 `0x5BB`, 4 `0x5BE`, 5 `0x5B9`, 6 and 7 `0x5BA`, 8 `0x5C1`, 9 `0x5C0`, any other `0x5B7`; the draw lays the tabs out again whenever the type changes.
- The selected tab is kept as the book hides and shows, the quests' as the game begins.
- Clicking a tab calls `0x6AF0E0(tab)` (which plays `(14, 2, 9)`, `7106`, only when the tab changes) and then calls `0x6B1990` for every tab 0 to 3 (including the statistics tab), playing `(14, 2, 10)` (`7106`).
  Switching to another tab therefore plays two `7106`, while clicking the already-selected tab plays one `7106` (**confirmed** and **seen**, docs/re/evidence/questbook.md, "Main-tab tooltip, class page, tab sounds and Silver statistics").

## The books

- Each tab has its book (`cUI_Book`, `0x6AFD50`, its type the tab): seven chapters, each a list of pages and a list of items, a page its rows (`+0` flags, `+4` the title's text, `+8` the item, `+0xC` the log's index, `+0x10` the icon's image) and its selected row, an item its title, up to ten lines, and a picture.
- A book is built again (`0x6B1990`) as the book shows, as its tab is selected, and as a side quest is tracked: the list's page and its selected row kept where they still stand, the chapter selected again with the sound event `(14, 2, 10)`, the other pages' selections lost.
  So the book shows the log as it stood at its build: an entry made while it shows comes at the next show.
- The fonts (the table `0xA1CDB4`, entries of `0x44` bytes, the face's name then its size): 1 AntiquaSSK 13, 5 Carolingia 16, 6 Carolingia 18, 7 AntiquaSSK 8; the titles and the counts in 6, a main quest's row in 5, a side quest's row and every text in 1, the statistics' legend in 7.
  **Measured** and **confirmed** (`0x6B1FF0`, `0x64E9C0` at `0x650A4C`): the text's lines are 20 apart, a line of the title is 28 high, and an empty title measures as 1 line (`T = 28`).
  Both an empty title and a one-line title therefore start the right page's picture and text at `y = 204`, 28 further for each additional title line (**seen**, docs/re/evidence/questbook.md, "Main-tab tooltip, class page, tab sounds and Silver statistics").

## The quests' book (type 0)

### Its chapters and their bookmarks

- Its builder (`sdk_JOURNAL_BUILD`, `0x6B07E0`) goes through the quest log in its order (`0xAAD3A4`, entries of `0x174` bytes) and takes the entries with a title (`+0x24`): an entry of the chapter c + 1 (`+0x16C`) into the chapter c, the chapter 0 into the first.
- The chapters' titles (`0x9E07CC`): the texts 9000 to 9004, none for the last two.
- The bookmarks (`0x6B3F90`, made once on the main thread) stand at `(86 − j, 184 + 80 · c)` for chapters 0 to 4 and `(866 − j, 184 + 80 · (c − 5))` for chapters 5 and 6, `64 × 64`, each `j` rolled as `⌊(rand() · (1.0f / 32767.0f)) · 4.0f⌋` (`0x890718`, `0x89098C`, `0x84A1F4`).
  Under the main thread's 24-bit x87 precision (**confirmed** and **seen**, docs/re/evidence/questbook.md, "Main-tab tooltip, class page, tab sounds and Silver statistics"), this gives 0 to 3 and, at `rand() == 32767`, 4.
  Their images and lit images (`0x9E075C`): `0x49D`/`0x4A2`, `0x49E`/`0x4A3`, `0x49F`/`0x4A4`, `0x4A1`/`0x4A6`, `0x4A0`/`0x4A5`, `0x4CD`/`0x4D1`, `0x4CE`/`0x4D2`.
- A bookmark shows while its chapter holds an entry; the selected one is lit, and one under the pointer for the frame.
- A click on one selects its chapter (`0x6B1880`): the list's first page where the chapter changed, the right page's first page, the sound event `(14, 2, 10)`.

### The left page

- The chapter's title in red (`0xFF990000`), centred in (152, 160) 300 wide.
- Page rectangles come from `0x6B0240` (`side == 0`: `(160, 160)` `284 × 448`; `side != 0`: `(548, 160)` `300 × 448`, **confirmed**); inset by `+36` in `y` and `−96` in height, the list runs from `(160, 196)`, 284 wide, row texts from `x = 184` (a side quest's 16 further), wrapped in 284, each row taking its height and 1 more.
- An ornament row (`GUI_main_08`, images `0xEE` and `0xEF` side by side, 25 high) is first on every page, pushed as the page takes its first entry, and comes before a main quest whose log entry follows one of another kind; a chapter without entries has no row at all, its page empty under the title (**seen** at the Underworld campaign's start).
- A page ends before an entry once its rows reach 334 below the list's top (`0x6B1D90`), a row of text measured as its lines at its font's line height.
- An entry's row: its icon (16 × 16, `GUI_book_x3`) at (160, top + 2); a main quest's running `0x496`, lost `0x497`, won `0x498`; a side quest's running `0x49A`, tracked `0x499`, lost `0x49B`, won `0x49C`.
  Its colour, each rule over the one before: `0xFF000033`; ended `0xFF3F3F3F`; entered since the game began (`+0xC` bit 0, which no save keeps) `0xFF660000`; the page's selected row `0xFF000066`; under the pointer `0xFF000099`, or `0xFFFFFF80` for one entered since the game began.
- The page's count, "page/pages", centred in (160, 576) 284 wide in `0xFF000066`.
- A row is under the pointer within its first line, across the list (`0x6B3640`).
  A left click beside its icon (from x 176) selects it; on a side quest that runs it also makes it the one the compass's inner pin follows (`0x49DAB0`, the manager's `+0x3A8` by the player) and builds the book again; a click on the icon, or another button's, only tracks, and selects the row where it does.
- An `ExitQuest` or a `LoseQuest` of the tracked side quest clears `+0x3A8` to `log.len()` (`0x46CBE0`, `0x46CD96`–`0x46CDD2`), dropping it; `+0x3A4` (newest main quest) is never cleared (**confirmed**).

### The right page

- The item shown is the selected row's, else, while the page's ornament is selected as at its first show, the chapter's first.
- An entry's item: its title, its first line, then its other lines without repeats among them; only nine lines show.
- The title in red, centred and wrapped in (540, 160) 316 wide.
- The text's rectangle starts at `x = 548`, 300 wide, from `y = 196 + T − 20` to `548` (`0x6B1FF0`, `0x6B0240`), where `T = 28 · max(lines, 1)` because `0x64E9C0` reports 1 line for an empty string (`0x650A4C`), giving `y = 204` for zero or one title lines (**confirmed**).
- The picture on the text's first page, for an entry whose compass has a place (`0x497540`: its `+0x18` and `+0x1C`, the cell the compass resolved, **seen**: the novice's cell): the lens's ground (below) in a view of 256 × 256 at (556, the text's top), the text 264 lower.
  The cell is written by the markers' resolve (`0x4A5980`, **confirmed**): for the newest main and side quests' entries as the compass, overview or map asks them, an object target writes its object's cell at each resolve (`0x4A5DDD`, `0x4A5E4D`).
  A target in a hidden sector with the hero outside writes the way's cell (`0x4A61A1`; docs/re/interface.md, "The markers (`sdk_MARKER_RESOLVE`, `0x4A5980`)").
  A new entry copies the waiting compass's cell, which its writers set to 0 alone (`0x46C475`; `0x46CBBB`, `0x48F82C`).
  It is written too by `sdk_KOMPASS_RESOLVE` (`0x4A6450`), which `QuestKompassPos`, `QuestKompassObj` (`0x49AE15`, `0x49AFA4`) and quest entry (`0x46C47B`) call on the entry: a cell's target gets its cell and an object's gets its object's cell (**confirmed**; docs/re/interface.md, "The markers (`sdk_MARKER_RESOLVE`, `0x4A5980`)").
  So a cell target keeps the cell written on set or entry, an object target's cell updates at each resolve, and an unresolved entry keeps its last cell (**confirmed**; docs/re/interface.md, "The markers (`sdk_MARKER_RESOLVE`, `0x4A5980`)").
  **Seen**: quest 9 showed its river-bank picture at cell (3201, 2473) and quest 1111 showed the dungeon's mouth outside (docs/re/evidence/questbook.md, "Quest 9 and quest 1111 compass pictures").
  Its point (`0x6B0C33`): the cell's middle on the iso plane (`0x622620`), less 2,248 across and plus 420 down (the floats at `0x89647C` and `0x896478`), truncated; the lens shows it at the screen's middle, so that the place stands about the picture's middle (**measured**).
- The text: its lines with a blank line between (`0x9E086C`), in `0xFF000066`, justified, a paragraph's last line set left (the flags `0x2500`, **seen**), poured page after page, each page under the title; the pages counted by pouring them unseen until one takes nothing.
- The page's count centred in (548, 576) 300 wide.
- The arrows, 32 × 32: the list's back and on at (156, 581) and (444, 581), the text's at (540, 581) and (828, 581); back `0x493` and on `0x495`, dark green, lit `0x492` and `0x494`, yellow, under the pointer (**seen**: the on arrow dark green with the pointer away).
  Back shows above the first page, on below the last; their clicks play `UI_QUESTBOOK_TURN01` (`7106`) with no button click (`7000`) (**seen**, docs/re/evidence/sound.md, "Button clicks in game and in the menus").

## The lens's ground (`0x6CCBD0`)

The world map's lens draws the minimap about a point of the iso plane; the quest book (`0x6B1FF0` at `0x6B26E6`) calls it with all seven boolean flags `0` (including `param_13 = 0`, so `0x6CEAB9` skips creatures, party and `0x49A230` places/portals) and alpha `0xFF`, leaving fog, icons, creatures, places and pin off (**confirmed**).

- The scale: a twelfth of the iso plane (`0x891070`), a cell 4 × 2 pixels; the point stands at the screen's middle (512, 384), whatever view the call clips to (**measured**: the book's picture matches the pictures laid so, to the pixel).
- The ground: the 25 sectors within three steps (|dx| + |dy| ≤ 3) of the point's sector, each its picture `MINIMAP<x><y>` (`texture.pak`, three digits each), 256 × 256, its corner at ((x − y) · 256 − 256, (x + y) · 128) of the lens's plane (**measured**); a sector without its picture black.
- The sectors' looks (**confirmed** by code; the pictures' fades **seen**, docs/re/evidence/questbook.md, "Lens fades on island 20 to 22, 94 to 96 and switch outcodes"): the 25 sectors are found by the cells 64 apart about the point's sector (`0x634970`), through the grid-place table that `cWorld::precalcSectorLookup` (`0x638730`) fills as the world loads.
  They are drawn one column of constant `x − y` at a time, from the point's `x − y` less 3 to its `x − y` plus 3, each column from the top down, each sector by one of two ways.
  - Every record of `sectors.keyx` becomes a sector as the world loads (`0x638160`), and they are kept until a game's load makes them all again (`0x63B580`), whatever the sector cache reads of their cells (docs/02 §5.1); so the lookup finds no sector only at a place of the grid that no record takes, or off the grid.
  - A place without a sector (including off-grid coordinates with `sx < 0` or `sy < 0`, for which `0x634970` returns `NULL`), or a hidden sector (`0x6238C0`, docs/re/interface.md, "The markers (`sdk_MARKER_RESOLVE`, `0x4A5980`)") where the call's flag is set, is drawn black with no texture (`0x6CDADA`) at the call's alpha (last argument, 255 for map and book, raised to 96 where lower).
    It draws first the square of its picture, then the diamond of its own place, from the square's left middle through its top right and bottom right corners to the point 256 right of its right middle.
    The next column's pictures are drawn after it, over that diamond's right half.
    **Seen**: at the overview's alpha (128 of 255), a void place shows the world at a quarter of its light where two black primitives overlap (its square and its own diamond, or its diamond's right half under the next column's black square) and at a half under one (docs/re/evidence/questbook.md, "Lens fades on island 20 to 22, 94 to 96 and switch outcodes").
    A hidden sector is struck from the list before it is drawn, so the fog after the ground and the quests' icons of the listed sectors (`0x497620`, receiving the 25-sector list in `(x − y, x + y)` ascending column order: the log's entries whose compass's cell lies in one of them) leave it out too.
    The world map's lens sets that flag (`0x6CA81A`); the quest book's picture (`0x6B26E6`) and the overview (`0x6C6D04`, a register that its draw clears at `0x6C6C91`) do not, so only the world map's lens shows the hidden sectors, the dungeons' but those of the two blocks, black, the book's picture and the overview their pictures.
  - A sector is its picture (`0x622DA0`: `MINIMAP` with its x and y in three digits each, loaded at its first draw and kept at its `+0x178`, its `+0x30` bit `0x4000` set where there is none) drawn as one triangle strip of six vertices (`0x6CD6B5`).
    The strip orders top left, top right, left middle, right middle, bottom left and bottom right, each at the same point of the texture, splitting the upper half from top right to left middle and the lower half from right middle to bottom left (**seen**, docs/re/evidence/questbook.md, "Lens fades on island 20 to 22, 94 to 96 and switch outcodes").
    Each vertex is white at the call's alpha, or black at it where the links and the switch say ("Per vertex" below); the colours blend linearly across each of the strip's four triangles, Gouraud's shading, with unchanged alpha, darkening toward each black vertex (**seen**, docs/re/evidence/questbook.md, "Lens fades on island 20 to 22, 94 to 96 and switch outcodes").

**The picture's square and its sector.**
A picture's square is not its sector's diamond (**confirmed** on the pictures): the sector's diamond of 512 × 256 has its left corner at the square's left middle, its top and bottom corners at the square's top right and bottom right corners and its middle at the square's right middle, where the lens lays the fog's diamond; so the square shows the sector's left half, above it the lower right quarter of the sector (x − 1, y), whose middle is the square's top left, and below it the upper right quarter of (x, y + 1), whose middle is the square's bottom left.
On the masters' 6,046 pictures, the top left triangle is black (its mean below 8 of 255) in 757 of the 818 pictures whose (x − 1, y) has no sector and the bottom left one in all 827 whose (x, y + 1) has none, against a mean of 63 where those sectors are.
So the six vertices lie on these sectors: the top left is the middle of (x − 1, y); the top right the corner of (x, y), (x − 1, y), (x − 1, y − 1) and (x, y − 1); the left middle the corner of (x, y), (x − 1, y), (x − 1, y + 1) and (x, y + 1); the right middle the middle of (x, y); the bottom left the middle of (x, y + 1); the bottom right the corner of (x, y), (x, y + 1), (x + 1, y + 1) and (x + 1, y).

**The links.**
A sector's `+0x04` to `+0x20` are its eight neighbours' sector ids, the eight `u16` from its record's `+0x2C` (docs/02 §5.1), which the loaders copy (`0x638160`, and `0x637D30` for a `sectors.key`) and nothing else writes (the constructor `0x623720` clears them; a sector's part of a save, `0x623240`, holds none of them).
On the file each names the neighbour of the table below and is 0 exactly where the grid has no sector there (**confirmed** on all 8 × 6,050 words); so a link is empty only toward a place of the grid without a sector, never toward a sector, read into memory or not, a dungeon's or not.
The lens reads seven of them (`0x6CD327`–`0x6CD3C2`), each empty one setting a bit of the sector's outcode (as the client's debug line names it) and turning black the vertices that lie on the missing sector:

| Link | Neighbour | Its square by the sector's | Bit | Black |
|---|---|---|---|---|
| `+0x04` | (x − 1, y − 1) | above | `0x01` | top right |
| `+0x08` | (x, y − 1) | the next column right, half up | `0x40` | top right |
| `+0x0C` | (x + 1, y − 1) | two columns right | — | not read: its diamond touches no vertex of the square |
| `+0x10` | (x + 1, y) | the next column right, half down | `0x20` | bottom right |
| `+0x14` | (x + 1, y + 1) | below | `0x10` | bottom right |
| `+0x18` | (x, y + 1) | the next column left, half down | `0x08` | left middle, bottom left, bottom right |
| `+0x1C` | (x − 1, y + 1) | two columns left | `0x04` | left middle |
| `+0x20` | (x − 1, y) | the next column left, half up | `0x02` | top left, top right, left middle |

**The outcode's switch.**
Then a switch over the whole outcode (`0x6CD3E1`: its index table at `0x6CFEF0`, its jump table at `0x6CFEC4`) turns more vertices black for 18 of its values; any other value adds nothing.

| Outcode | Its missing neighbours | Black beyond the links' | All black |
|---|---|---|---|
| `0x01` | above | top left | top left, top right |
| `0x07` | above, up left, two left | none | top left, top right, left middle |
| `0x10` | below | bottom left | bottom left, bottom right |
| `0x20` | down right | right middle | right middle, bottom right |
| `0x21` | above, down right | top left, right middle | top left, top right, right middle, bottom right |
| `0x30` | below, down right | right middle, bottom left | right middle, bottom left, bottom right |
| `0x38` | down left, below, down right | right middle | the lower four |
| `0x3C` | two left, down left, below, down right | right middle | the lower four |
| `0x40` | up right | right middle | top right, right middle |
| `0x41` | above, up right | top left, right middle | top left, top right, right middle |
| `0x43` | above, up left, up right | right middle | the upper four |
| `0x47` | above, up left, two left, up right | right middle | the upper four |
| `0x60` | down right, up right | right middle | top right, right middle, bottom right |
| `0x61` | above, down right, up right | top left, right middle | top left, top right, right middle, bottom right |
| `0x63` | above, up left, down right, up right | right middle | all but the bottom left |
| `0x70` | below, down right, up right | right middle, bottom left | top right, right middle, bottom left, bottom right |
| `0x71` | above, below, down right, up right | top left, right middle, bottom left | all but the left middle |
| `0x73` | above, up left, below, down right, up right | right middle, bottom left | all six |

The upper four are the top left, the top right, the left middle and the right middle, the lower four the left middle, the right middle, the bottom left and the bottom right; "up left" is (x − 1, y), "down left" (x, y + 1), "up right" (x, y − 1), "down right" (x + 1, y) and "two left" (x − 1, y + 1).
So the right middle, the sector's own middle, turns black only by the switch, and stays white in another combination with a missing neighbour on the right (16 values of 33 sectors on the file, such as `0x2C` and `0x7F`); a picture with no empty link is white all over.
On the file 2,546 sectors have an empty link among the seven, in 53 values of the outcode, 1,814 of them in the 17 of the switch's values that occur (`0x73` does not).

**Per vertex.**
The links and the switch together black each vertex of a sector's square so (**confirmed** by code; **seen**, docs/re/evidence/questbook.md, "Lens fades on island 20 to 22, 94 to 96 and switch outcodes"):
- the top left, the middle of (x − 1, y): where (x − 1, y) has no sector (`0x02`), or where the outcode is `0x01`, `0x21`, `0x41`, `0x61` or `0x71`;
- the top right, the sector's top corner: where any of (x − 1, y − 1), (x, y − 1) and (x − 1, y) has none (`0x01`, `0x40`, `0x02`);
- the left middle, its left corner: where any of (x, y + 1), (x − 1, y + 1) and (x − 1, y) has none (`0x08`, `0x04`, `0x02`);
- the right middle, the sector's own middle: by the switch alone, for each of its 18 values but `0x01`, `0x07` and `0x10`;
- the bottom left, the middle of (x, y + 1): where (x, y + 1) has none (`0x08`), or where the outcode is `0x10`, `0x30`, `0x70`, `0x71` or `0x73`;
- the bottom right, its bottom corner: where any of (x + 1, y), (x + 1, y + 1) and (x, y + 1) has none (`0x20`, `0x10`, `0x08`).

The outcode is the seven bits of the links' table above, the link to (x + 1, y − 1) left out; a white vertex is (255, 255, 255) and a black one (0, 0, 0), both at the call's alpha.
A pixel of the square is its picture's texel times the colour interpolated across its triangle of the strip, (top left, top right, left middle), (top right, left middle, right middle), (left middle, right middle, bottom left) or (right middle, bottom left, bottom right), on the texel's stored value, with no gamma.
**Seen**: the frames fit a linear blend in stored values to rounding, where a blend in linear light would leave a black vertex's midpoint at about 0.73 of the texel rather than 0.5 (docs/re/evidence/questbook.md, "Lens fades on island 20 to 22, 94 to 96 and switch outcodes").
So a black vertex darkens every triangle of the strip that holds it, from black at the vertex to none at the triangle's opposite edge: a ramp 256 pixels across and 128 down at the lens's one scale, in the overview, the world map's lens and the book's picture alike.

**The fades in play.**
The links follow the grid, not what the sector cache reads, so the pictures fade only where the grid lacks a neighbour (**confirmed** on the file; **seen**, docs/re/evidence/questbook.md, "Lens fades on island 20 to 22, 94 to 96 and switch outcodes").
This covers the outer ring of the continent and small non-dungeon islands (691 of 3,622 sectors), the four interior holes (49 places within x 11 to 18 and y 30 to 43, 35 within x 55 to 66 and y 37 to 46, 15 within x 46 to 52 and y 47 to 51, and (54, 46)), and every dungeon island (1,855 of 2,428 dungeon sectors).
The places beyond them are black, as are the hidden sectors' places in the world map's lens, toward which their neighbours do not fade, their links being whole (**confirmed** by code; not seen, the 43 shown sectors beside a hidden one lying on dungeons' islands and on the island of the sectors 0 to 3, 96 to 99).
**Seen**: on the Upper Underworld dungeon island (sectors 92 to 94, 16 to 19), the overview shows explored ground while the world map's lens is black all over (docs/re/evidence/questbook.md, "Dwarf overview at sector 56,39 and Upper Underworld dungeon island").
About the start (50, 39) no picture of the 25 fades, the nearest sector with an empty link being (56, 39), six steps away at the hole east of it; the lens about 1,913 of the 3,622 sectors that are no dungeon's shows a faded picture, and about 1,430 of them a black place.
So in a game the overview fades the pictures within about four sectors of the coast, of the holes or, inside a dungeon, of its island's edge, the quest book's pictures likewise about their places, and the world map's lens likewise about the pointer, with the dungeons black.
**Seen**: on the nine-sector island 20 to 22, 94 to 96 and across switch outcodes `0x01`, `0x10`, `0x20`, `0x38`, `0x40`, `0x43`, `0x61`, `0x63` and `0x70`, vertex colours follow "Per vertex" above, unexplored neighbours do not fade, and the lens keeps its twelfth scale across zooms 0.5, 1 and 2 (docs/re/evidence/questbook.md, "Lens fades on island 20 to 22, 94 to 96 and switch outcodes").
**Seen**: the overview follows the engine's world view point rather than the hero near the grid's rim (docs/re/evidence/questbook.md, "Lens fades on island 20 to 22, 94 to 96 and switch outcodes"; docs/re/drawing.md, "The view's point").

## Sounds and keys

- Every show and hide plays `UI_QUESTBOOK_CLOSE01` (`(14, 2, 8)`, 7104); a tab switch plays `(14, 2, 9)` (`0x6AF0E0`) and a chapter select or rebuild (`0x6B1990` / `0x6B1880`) plays `(14, 2, 10)` (both `UI_QUESTBOOK_TURN01`, 7106).
  A show on any tab 0 to 3 plays `7104` and two `7106` (`(8, 1)` and `(10, 0)` twice, one from `0x6AEAC0` and one from `0x6AED40`), while a hide plays `7104` alone (**confirmed** and **seen**, docs/re/evidence/sound.md, "Interface window and taskbar sounds at the Seraphim's start"; docs/re/evidence/questbook.md, "Main-tab tooltip, class page, tab sounds and Silver statistics").
  Clicking a different tab 0 to 3 plays two `7106`, and clicking the already-selected tab plays one `7106` (**confirmed** and **seen**, docs/re/evidence/questbook.md, "Main-tab tooltip, class page, tab sounds and Silver statistics").
  Page arrows play `UI_QUESTBOOK_TURN01` (`7106`) with no button click (`7000`) of their own (**seen**, docs/re/evidence/sound.md, "Button clicks in game and in the menus").
- L (`0x757840`) shows and hides it, unless the world map or another of the manager's windows shows; the taskbar's `UI_TB_BOOK` (594, 705) too.
- Esc closes the help (`cUI_Manager_showHelp`, `0x75B4F0`) first, else the world map, else the book, else the inventory, else the other windows, else opens the menu over the game (`0x7572C0`; docs/re/interface.md, "Its toggle and its end").
- The book's show hides the inventory; the inventory's show hides the book (docs/re/inventory.md).

## The other books

### What the hero's and the information's books share

- Their rows have the flags `0x11`: drawn in font 1 as a side quest's row without its indent and icon, `0xFF000033`, the selected row `0xFF000066`, the one under the pointer `0xFF000099`; a left click from x 176 selects one (`0x6B3940`), and the quests' book's tracking does nothing (the handler returns before it for a type other than 0).
- A new page starts once the rows already on the current page reach 334 pixels below the list's top (`0x6B1D90`, as in type 0), except the hero's skills, which all go on chapter 1's first page (at most eight) (**confirmed**).
- The left page's title is the chapter's for every page of it; the right page shows the selected row's item, the first row's until another is clicked.
- A page may have a text of its own (`+8`, a "non-list" page), drawn in the list's rectangle `(160, 196)` `284 × 352` in font 1, `0xFF000066`, wrapped and justified (flags `0x500`, `0x6B2DD5`–`0x6B2E01`; **confirmed** and **seen**, docs/re/evidence/questbook.md, "Main-tab tooltip, class page, tab sounds and Silver statistics"), in one piece.
  Its right page shows the item whose index is the right page's current page number (`book + 0x160`, `0x6B2E3A`; a quirk, 0 while the right page is not turned).
- The bookmarks stand as the quests' book's, each shown while its chapter holds something.
- The chapters' titles (`0x9E07CC`, seven `u16` per type): the hero's chapter 0 starts at `0` in `.data` (`0x9E07DA`) and is overwritten by `0x6AF250` with the hero's class title id (`1 -> 9010`, `2 -> 9011`, `3 -> 9012`, `4 -> 9013`, `5 -> 9014`, `6 | 7 -> 9015`, `8 -> 9017`, `9 | default -> 9016`).
  The hero's other chapters take 9030, 9031, 9032, and 9033 written by its builder (`0x6B15E1`) for chapter 4; the information's take 9021, 9020, 9022, 9023, 9024, and the statistics' none (**confirmed** and **seen**, docs/re/evidence/questbook.md, "Main-tab tooltip, class page, tab sounds and Silver statistics").
- The bookmarks' images (`0x9E075C`, a pair of the image and its lit look per chapter): the hero's `0x4BD`/`0x4C1` (replaced by the class's below), `0x4B6`/`0x4BB`, `0x4C8`/`0x4CC`, `0x4C0`/`0x4C4`, `0x4BC`/`0x4AC`; the information's `0x4B2`/`0x4B7`, `0x4B3`/`0x4B8`, `0x4B4`/`0x4B9`, `0x4B5`/`0x4BA`, `0x4AB`/`0x4B1`; 64 × 64 cells of `gui_book_x4` to `gui_book_x7`.
- The class's bookmark (`0x6B3E20`, the hero's book alone): the chapter 0's pair by the hero's type, 1 `0x4BD`/`0x4C1`, 2 `0x4BF`/`0x4C3`, 3 `0x4BE`/`0x4C2`, 4 `0x4C6`/`0x4CA`, 5 `0x4C7`/`0x4CB`, 6 and 7 `0x4C5`/`0x4C9`, 8 `0x4D0`/`0x4D4`, 9 `0x4CF`/`0x4D3`, any other `0x4BD`/`0x4C1`.
  It runs at every draw of the hero's book (`0x6B2B10`), comparing the exact `hero->type` against the remembered value (`0x17EA060`, including Vampiress `6 ↔ 7`), and on a mismatch updates the bookmark and calls `0x6B1990` (rebuilding the book and playing `(14, 2, 10)`, `7106`), so a change of class or Vampiress form shows at once.

### The hero's book (type 1, `0x6B0E00`)

- Chapter 0, the class (made only for a hero's type, `0x426650`: the type's `Creature.pak` byte `+4` equal to 1): one non-list page, its text the class's description and its item the class's picture, by the type: 1 the text 1061 and the image `0x5C7`, 2 1060 and `0x5C8`, 3 1064 and `0x5CB`, 4 1062 and `0x5C9`, 5 1063 and `0x5CA`, 8 1067 and `0x5CE`, 9 1066 and `0x5CD`, any other (the Vampiress's 6 and 7) 1065 and `0x5CC` (`gui_qbp_*`).
  Chapter 0 copies `[0x9E07DA]` into both the chapter's left-page title and its single item's right-page title (`0x6B0E71`, `0x6B0F0F`), with no lines on the item.
  The right page shows the title and the 256 × 256 class picture from `x = 556` (centred on `684`), starting at `y = 204` under the one-line title (**confirmed** and **seen**, docs/re/evidence/questbook.md, "Main-tab tooltip, class page, tab sounds and Silver statistics").
- Chapter 1, the skills: for each of the stats' eight skill slots in order (`0x5823C0`, the byte `stats + 0x24 + i`), a skill `v` not 0 makes a row titled with the text 9399 + `v` (its name) and an item of that title whose line is the text 9449 + `v` (its long description; the statistics window takes 9499 + `v`, the short one, docs/re/character.md); no picture, no level.
- Chapters 2 and 3, the combat arts and the magic: two passes over the stats' arts list (docs/re/arts.md), first the weapon arts (kind 2, `0x581CE0`), then the spells (kind 1, `0x581C30`), each in the list's order.
  The weapon arts' pass leaves out the Vampiress's night arts (`0x4D1CC0`: 1023, 1025, 1027, 1029, 1038 to 1041), so each pair of hers shows once, by its day art.
  The chapter (`0x4D2AE0`): the magic for the spells but 51 and 55 to 59 and for the weapon art 1019; the combat arts for the others.
  An art's item: its record's name as the title, its long description as the line, its first sprite (a 64 × 64 `gui_spell*` icon) as the picture; its level is not shown.
  The icon is drawn on the text's first page at its own size, centred on x 684, its top at the text's top, the text 8 below it (`0x6B23BF…0x6B2480`).
- Chapter 4, the main quest's items: the inventory entry's list of pairs `{item type, key}` (`cInventoryEntry::addMainQuestItem`, `0x5D8280`), a row and an item each in the list's order: the title the key, else, where the key is 0 or −1, the type's name with its description as the line; the item shows its type turning in the circle.
  So an entry with a key shows its key alone, with no text.
- The circle (`0x6B1FF0`), on the item's first text page: `GUI_BOOK_CIRCLE.TGA` stretched to 290 × 290, white, from (556, 246), whatever the title; the type's model centred at (701, 391), scaled 2.5 at the depth −100, rocking `0.2·sin(1.03541·t)` radians about x and `0.2·sin(0.9142·t)` about z, `t` the seconds the book has been drawn; the text from `32·h + 16` below the text's top, `h` the item's height in the backpack's cells (docs/re/inventory.md).
  The model's draw (**confirmed** by code, `0x6B2586` to `0x6B2632` and the item draw `0x40E9C0`; not seen):
  - It is the backpack's own orthographic item draw (`0x40E9C0`, docs/re/inventory.md, "Drawing it"), called with the type and the centre `(556 + 145, 196 + 195) = (701, 391)` (from the right page's unshifted picture corner `(556, 196)` at `0x6B25A6`, `0x6B2612`).
    It passes scale `2.5` where the grid passes `1.0`, depth value `−100` where the grid passes `0`, flags `0` where the grid passes `+0xB0` bits 20 to 23, and the matrix `R = Rz(0.2 · sin(0.9142 · t)) · Rx(0.2 · sin(1.03541 · t))` (`0x653790`, `0x653910`, `0x653B30`, row vectors: `Rz` first, then `Rx`; `0x896480`, `0x896484`, `0x8907D8`), where the grid passes none.
  - The pose: with flags bit 1 clear, `0x434270(type, M, 2.5)` leaves `M` as the unscaled identity `1.0` when the `Weapon.pak` record has `scale == 0.0`, and scales identity by `2.5` when no record exists.
    Otherwise it builds `S(scale) · Rx · Ry · Rz`, adds `(offsets[0], 0, offsets[1])` to the translation row, and post-multiplies the whole 4 × 4 matrix by `S(2.5)`, scaling both linear scale and offsets by `2.5`.
    The draw then multiplies `M · R` (`0x653B30`, row vectors), so the item rocks about `z` (`0x653790`, clockwise) then `x` (`0x653910`) after its pose; flags bit 2 (a mirror) is clear, and a shield (`0x427CD0`) takes `30` in place of `−100` (or the grid's `0`) when flags bits 1 and 4 are clear (`0x40EC06`).
  - The projection and the units: orthographic over the `1,024 × 768` screen (`0x642570(−512, 512, −384, 384, −400, 2000)`), with eye at `(512 − x, v, y − 384)` looking along `(0, −10, 0)` normalised (`0x404AA0`) and `up = (0, 0, 1)` (`xaxis = (1, 0, 0)`, `yaxis = (0, 0, 1)`, `0x40ECE9`–`0x40EE0C`).
    This maps D3D `(x_d, y_d, z_d)` to screen `(x + x_d, y − z_d)` with depth closer toward `+y_d`, one model unit being `2.5 · s` pixels for type scale `s`; `v` (`−100` here) shifts depth along the view axis within `[−400, 2,000]` (**hypothesis** as to its purpose: room before the near plane for the 2.5× larger model).
  - The light: none; the draw turns the lighting on (`0x643430(0x20, …)`) only for flags other than 4 that are not 0, so that the book's model, of the flags 0, is drawn unlit, as the backpack's of no shine, with no second texture (the shine's, by the flags' bits 20 to 23, `0x426320`); the depth's test and write, the culling, the blending by the alpha (`SRCALPHA`, `INVSRCALPHA`) and the linear filter are on; at a detail other than 0 a type of the effects' flag goes by `0x40F270` instead (docs/re/drawing.md), as in the backpack.
  - `t` grows by the frame's time after each draw (`0x6413E0`'s `+0xC`, at `0x6B2652`), so it stands while the book is not drawn.

### The information's book (type 2, `0x6B04B0`)

- The books and scrolls the hero has read (the inventory entry's list at `+0xC`, each once in the order read), each an item of its `items.pak` record (`0x43AEB0`): the text `+0x1C` as the title, `+0x1C` + 1 as the line, the byte `+0x62` as the chapter; a type whose `+0x1C` is 0 is logged and passed over.
- Then, chapter by chapter, a row per item; no picture: the right page shows the title and the text.
- On the data (`items.pak` with client patches, docs/02 §6.1): 139 types of the category 16 have the book `+0x61` 2 and a title; by `+0x62`: 0 62 types from 4100 to 4639, 1 13 from 4125 to 4137, 2 13 from 4150 to 4162, 3 8 from 4250 to 4257, 4 43 from 4175 to 4243.
- The diary passes a UI event (`0x10`, message `0x20`) to the book `items.pak +0x61` of a type (`0x6AED40`), which builds the book again; the build starts again from the hero's list, so it matters only where the list holds the type; its sender was not found.

### The statistics' book (type 3, `cUI_StatsTab`)

- No pages, bookmarks or arrows: each draw (`0x6B2B10`, under and over the parchment) makes a `cUI_StatsTab` (`0x6DDB00`, `UI_TAB_STATS`) on the stack, calls its four panels with places of the screen and destroys it; every label and value takes its colour `0xFF000033`.
- The player's statistics object (`0x425290`) holds 768 records of 16 bytes by creature type (`0x424250`: the type, its kills, the highest level killed, the two hit chances at that kill) and at `+0x3000` the ten types of the most kills (`0x424560`, the earlier type first among equals).
  At `+0x30A4` lie the 16 latest kills, records of `0x24` bytes, the newest last (the type, its name's text, the two hit chances, its level, its health, damage, resistances' sum, attack and defence), and at `+0x32E4` a record per level from 1 with `+0x56E8` their count, kept at each level-up (`0x424CA0`: the gold, each damage kind's value, each resistance times its factor).
  At `+0x56EC` sits the count of sectors visited (incremented by `0x4249C0` from `0x622AE0`, `0x622BA0`, `0x622C10` and `0x623240` as a sector first takes its flag `0x1000`), followed by `+0x56F0` the kills, `+0x56F4` the resurrections and `+0x56F8…+0x5700` the hours, minutes and milliseconds played.
- **The survival counter** `+0x570C` (**confirmed** by code and **seen** where marked): the milliseconds that the local hero has stood in its fight stance since its last death, which the survival bonus reads in whole minutes (below); no line of the book shows it, and the statistics window shows its curve (docs/re/character.md, "The window").
  - Its tick (`0x424A60`, called by the render thread `cEngine_renderThreadRun` at `0x60E692` once a frame): while the game's time runs (the first byte of the timer `0x6413E0` clear) and the local hero exists, the time played's milliseconds (`+0x5700`, carried into the minutes `+0x56FC` and the hours `+0x56F8`) take the frame's time times 1,000, and the counter takes the same where the hero's `+0x200` has the bit `0x8000`, its fight stance, which its look sets while a hostile is within 350, or 1,000 with a bow (docs/re/motions.md, "The fight stance"); the counter stays below 2,147,483,646.
    Each frame's sum is truncated to a whole millisecond, so that both lose the fraction of a millisecond of every frame, about 4 % at 60 frames a second; the frame's time is the real time between two of the render thread's frames (`0xCD7A58`), 1/24 s where `0x66EAF0` holds (not read), so that the time of a save or of a load leaks into the first frame after it.
  - Its clear (`0x4246D0`): sets the counter to 0 and increments resurrections `+0x56F4` by one, which nothing else raises.
    Its twelve callers are the death of a player's hero (id up to 16) in the creatures' events handler (`0x5335F1`, the block that moves `MULTI_START_WP`, docs/re/arts.md, "The effects"), the end of drowning effect 55 bursting the local hero (`0x588813` in `0x586D80`, after `0x4E8DA0(1, 2)`), and ten cheat-check sites (`Cheater detected`, docs/re/saves.md, "The file").
    The ten cheat-check callers are `0x465B93`, `0x538FA8`, `0x56518F`, `0x57E62D`, `0x57FE02`, `0x580192`, `0x5804C2`, `0x586195`, `0x61A0A3` (in the save) and `0x61CDD1`, each killing the altered hero.
    So the counter starts again at the hero's death, and at no rise, load, teleport or level; the stats manager's making clears it with the rest of the object (`0x423E60`).
  - A save's header keeps its whole seconds at `+0x44` (`0x424650` at `0x61A5E1`), and the load sets the counter to them times 1,000 (`0x424670` at `0x61BB3D`); a hero's file keeps them so (`0x605280` in its save, `0x6066E8` in its load `0x6058A0`).
  - Its readers, each of its whole seconds (`0x424650`): the creatures' levels (`sdk_CREATENPC` at `0x484635`, `FillSector` at `0x47D277`, the bosses' and champions' first fight at `0x5510E2`; docs/re/spawning.md, "`CreateNPC`'s level"), a kill's drop bonus (`0x5345B6`, docs/re/items.md, "How many drops, and the bonus"), the item maker of the contents (`0x5D5AF8`, docs/re/containers.md), the hero's damages (`0x56A53A`, `0x56C1DA`, docs/re/character.md), the statistics window (`0x6A7D03`, `0x6A837C`, `0x6AA075`) and the creatures' update (`0x537471`, which drops it, docs/re/sets.md, M12).
  - **Seen**: time played rose 961 to 965 ms per real second, the survival counter rose at the same rate beside a hostile and stood at 0 away from hostiles, and both stopped while paused (docs/re/evidence/questbook.md, "Survival counter and time played probed at 0x424A60").
    **Seen**: hero death zeroed the counter (34,106 to 0) and raised resurrections (0 to 1) in the frame of death, while quick load and menu load restored whole seconds (`× 1,000`) and leaked load time into the first frame after load (docs/re/evidence/questbook.md, "Survival counter and time played probed at 0x424A60").
- `0x6DDCC0`, the latest foes: title `UI_STATS_GEGNER_TITLE` in font 6 red at (550, 167); headers `LOG_1070`, `LOG_1073`, `LOG_1078_2HIT`, `LOG_1076`, `LOG_1077` in font 1 drawn single-line centred without wrapping (flags `1`, no `0x100` wrap, `0x64E9C0`) in `80 × 16` at `y = 191`, `x = 575, 630, 690, 740, 790`.
  Ten rows from the newest stand at `y = 210 + 24k`, stopping at the first empty slot (`creature == 0`, `0x6DDF8D`; callers of `0x424250` pass nonzero creature type `+0x10`): level, health, the two chances `%2d/%2d`, damage and resistances (flags 4: values right-aligned in their columns with headers centred over them, **measured** on the original's frame).
  Each row draws the type's portrait in `(550, y − 2)` `24 × 24` and shows its name's tooltip at `(598, y + 6)` while hovered.
  The tooltip (**confirmed** by code; **seen**, docs/re/evidence/questbook.md, "Latest foes portrait tooltip hover hitbox"): while the pointer stands within x 550 to 574 and y − 2 to y + 14 inclusive (the portrait's upper 16 rows alone, `0x6DE1F4`–`0x6DE21A`), the panel shows the manager's tooltip by text key (`0x75B430`, key twin of `0x75B390`, reading text via `0x6E6FB0`).
  It displays the record's name key (`+4`, `sdk_REFKEY` at `0x44A1C0`: the creature's custom `+0x3C` name key if nonzero, else its type's name `0x428830`) at `(598, y + 6)` of the row, in style `0x1B` and shown at once (**confirmed**).
  The style `0x1B` (docs/re/interface.md, "The tooltip (`cUI_Tooltip`)"): bit 1 makes the tooltip last the frame it was shown in (standing while each draw of the book shows it again and hiding at the first draw that does not); bit 2 makes `(598, y + 6)` its top left; bit 8 keeps it 16 pixels within the screen.
  Bit `0x10` ORs font flag `1` onto `cUI_Tooltip`'s base flags `0x400` (`0x6E77D1` -> `0x401`), but `0x64E9C0` checks `0x400` before bit `1` (`0x64F0B6`) and skips horizontal centring (`0x64F344`), leaving `0x401` left-aligned like `0x400` (**confirmed** and **seen**, docs/re/evidence/questbook.md, "Main-tab tooltip, class page, tab sounds and Silver statistics").
  Without `0x8000` it uses font 1 (with `0x8000`, `0x75B430` takes font 3), white, on the tooltips' black panel and border.
  The most frequent foes' panel (`0x6DE2B0`) shows no tooltip.
  **Seen**: for row 0 (`y = 210`), the tooltip showed within x 550 to 574 and y 208 to 224 inclusive (none at x 549 or 575, y 207 or 225) with its bordered panel at (585, 212)–(738, 242), 13 left of and 4 above `(598, 216)` (docs/re/evidence/questbook.md, "Latest foes portrait tooltip hover hitbox").
  **Seen**: the second row's portrait behaved the same way, and the most frequent foes' portraits showed no tooltip (docs/re/evidence/questbook.md, "Latest foes portrait tooltip hover hitbox").
- `0x6DE2B0`, the most frequent foes: the title `UI_STATS_GEGNER2_TITLE` at `(550, 452)`; the heads `UI_STATS_MAX_LEVEL`, `LOG_1078_2HIT` and `UI_STATS_COUNT` drawn single-line centred without wrapping (flags `1`, `0x64E9C0`) in `50 × 16` at `y = 476`, `x = 600, 690, 780` (centres `625, 715, 805`, overhanging the 50 px box rather than wrapping).
  All three headers render on one centred line (**confirmed** and **seen**, docs/re/evidence/questbook.md, "Main-tab tooltip, class page, tab sounds and Silver statistics"); the first four of the ten stand at `y = 500 + 24k`: the highest level killed, the chances at that kill, the kills and the portrait.
- The record of a kill (`0x424250`) is made where the killer is the local player's hero or its master is (`0x5348BA`).
  It takes the foe's `A` and `D` from their getters (`0x56AA10`, `0x56AA90`: times `ProzAW` for creature id above 16, 0.65 on bronze; times `0xAD4D60` and `0xAD4D58` for `+0x1F4` bit `0x80000`, or `0xAD4D64` and `0xAD4D5C` for stats bit `0x400`, via `AWFakBoss`/`VWFakBoss` and `AWFakChamp`/`VWFakChamp`, docs/re/fight.md, "Bosses and champions"), cut to words.
  It also stores the foe's level on bronze's scale (`0x5522D0`; **seen**, docs/re/evidence/questbook.md, "Main-tab tooltip, class page, tab sounds and Silver statistics"), max health, damage (`0x564800`), resistances' sum (`0x553A00`), the kinds' shares, and its name key from `sdk_REFKEY` (`0x44A1C0`).
  The hero's two hit chances use unweighed hero `A` and `D` (`0x56AA10`, `0x56AA90`) via `0x43EEE0` with `1.0` and `0.5` (`A/(A + D)`), times 100, at most 100.
- The latest foes' chances are made again with the hero as it is at each draw (`0x424700`); a type's count keeps those of its first kill at its highest level (**seen**: 66/32 among the latest, 62/36 among the most frequent, the hero risen two levels since).
- The game's history (`0x6DE710`): as the hero rises (`0x57E160`), before `0x564D60` updates `+0x56` and recomputes stats (`0x5796A0` at `0x57F4D3`), a pre-level-up record is snapshotted (`0x57F150`–`0x57F3AF`) for each level passed from the old level up to `min(new_level, 256) − 1` (`0x424CA0`, guarding `0 < level < 256`, slots `0..=254` for levels 1 to 255).
  Each record holds the gold, each damage kind's mean `⌊(round(least·(m + b)) + round(most·(m + b)))/2⌋` (halved where the class of what the hero holds is 8 or 0 with an item in its right hand, docs/re/character.md, "The window") and each resistance times its multiplier, truncated.
  `0x424870` reads slot `i` (level `i + 1`) for `i < 256` (slot 255 stays zeroed) and the live values for `i >= 256`.
  The title `UI_STATS_HISTORY_TITLE` stands at (174, 318), with white axes from (180, 350) to (180, 580) and from (170, 570) to (430, 570).
  For each point `i` from 0 to the highest level kept `L` (records 1 to `L`, then live values), a segment runs from `max(i − 1, 0)` at x `180 + i·s` to `i` at `180 + (i + 1)·s`, where `s = ⌊250/(L + 1)⌋`.
  Where its maximum is non-zero, each polyline plots gold in yellow (`0xFFFFFF00`) at `570 − 200·v/most`, damages' sum in red (`0xFFFF0000`) at `570 − ⌊200·v/most⌋`, and resistances' sum in blue (`0xFF0000FF`) at `570 − ⌊220·v/most⌋`.
  The maxima draw at x 400 (blue y 350, red 370, gold 390) and `L` in white at (400, 577) in the system font (`0x182EE2C`, below); the legend `UI_STATS_GRAPH_BLUELINE`, `_REDLINE`, `_GOLDLINE` draws in each text's colour tag, right-aligned in 250 from x 174 in font 7, 13 apart from y 521.
- The system font (`0x182EE2C`, **confirmed** by code and by the data): the font manager's entry 0 (`0x8152D0`), a `cFsFont` (`0x648CD0`) of `FONT_SYSTEM.TGA` (`texture.pak`'s texture 19, 256 × 256), a bitmap font of the 256 characters of code page 437 in cells of 8 × 10, 32 to a row, white with their coverage in the alpha.
  **Seen**: the graph's three maxima at x 400 and the level count at (400, 577) render in unsmoothed 8-pixel-spaced bitmap glyphs (docs/re/evidence/questbook.md, "Level-4 history graph system font glyphs").
  Each character takes its byte's cell, its quad 8 × 10 at the pen, the pen 8 further; a line's break goes 10 lower (its virtual `+0x28`, `0x64B0B0`); the colour codes are the other fonts'.
- `0x6DEE60`, the statistics: the title `UI_STATS_STATS_TITLE` at `(170, 168)` and lines 24 apart from `y = 192`, `250 × 24` at `x = 170` in font 1, the label left and its value right.
  In order: `UI_STATS_CHARACTER` and the class's name (while the local hero exists, else the others move up), `UI_STATS_PLAYTIME` and `%d:%.2d:%.2d`, then `UI_STATS_WELT` and `%.2f` of `100` times `0x4249D0` (sectors visited over `0x634AE0`, the world's `+0x8284`, clamped to `[0, 1]`, `0` when total is `0`) with `%` at `x = 420`.
  Last come `UI_STATS_VICTORY` and the kills, and `UI_STATS_RESPAWN` and the resurrections.

## Open questions

- What clears an entry's `+0xC` bit 0 within a game, if anything.
- Where an ornament falls where a page break and a main quest after another kind meet.
- What plays `UI_QUESTBOOK_CLOSE02`.
- The sender of the UI message `0x20` that adds an information item to a shown book.
- The exact terms of the levels' damage values; whether the world's sectors' count (`+0x8284`) counts the empty slots of the sectors' array (**hypothesis**: it is the sectors the world loads, 6,050, by which three sectors visited make the original's 0.05 %).
