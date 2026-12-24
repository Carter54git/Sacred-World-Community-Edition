# The evidence of docs/re/interface.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## The art slots and the weapon sets

**Seen** 2026-10-30 for #1090 (#1529) in the running original, the Seraphim's start.
- The art slots took a green ring, the image 533, while the cursor held a spell.
- The right button on a slot selected it; in the edit mode, with the inventory shown, an art on the cursor went into the slot, which was selected, the cursor emptied.
- With the Seraphim at the level 2, the key 2 chose the empty second weapon set and her slot 13 emptied, her sword gone from her hand; the key 1 put it back.

The claims it bears: docs/re/interface.md, "Elements" and "Input (`0x6E1BC0`, `0x6DFD60`)".

## The bar in the original's frames of #1087

**Seen** 2026-10-27 for #1087 on the original's frames of the bar at a new game: no points' button showed, and in a frame in the rain the world showed through the hero's portrait about the head.

The claims it bears: docs/re/interface.md, "Elements" and "The portraits' column (`cUI_Mercenary`)".

## The compass's pins under side quest 154

**Seen** 2026-11-23 for #3104 and #3525 under the driver of #448: the Seraphim's start, side quest 154 entered by the driver's `script trigger154`, its ambush of five at 3281,2526 laid, then its `tot154` run, whose `GroupIsDead` found them alive; frames 50 ms apart; the resolver's distance and radius probed at `0x4A5F5A`.
- The hero at 3330,2500, the pin pointed left at the group: the pin 137 with its red dot on the outer ellipse for about 0.3 s and then the pin 136 with its blue dot on the inner ellipse for as long, in turn, the side quest's own inner pin standing still below at the bride that the quest's compass names.
- That inner pin at the bride (3425, 2591), its radius 1,200, was drawn alike with the hero 2,147, 1,127, 1,020, 859 and 679 world units from her, where the resolver's alpha was 255, 182, 75, 0 and 0.
- The blinking pin went on under the driver's pause, the world's time standing, and was gone about 65 s of real time after the test, the world still standing.

The claims it bears: docs/re/interface.md, "The compass (`0x6E3F70`)" and "The markers (`sdk_MARKER_RESOLVE`, `0x4A5980`)".

## The compass's needle at the Seraphim's start

**Seen** 2026-11-21 for #3244 in the running original at the Seraphim's start: the compass's needle stood about 29° left of straight down, at the novice.

The claims it bears: docs/re/interface.md, "The markers (`sdk_MARKER_RESOLVE`, `0x4A5980`)".

## The way out of the dungeon of 51,9

**Seen** 2026-11-22 for #3418 under the driver of #448: the Seraphim's first quest, its target the novice at (3238, 2518), the hero put into the dungeon's sector 51,9 at (3295, 610), `0x4A4E20` traced with its return; the first call returned (3463, 71), a cell of the sector 54,1, and the next 679, one a frame, the novice's own cell.

The claims it bears: docs/re/interface.md, "The markers (`sdk_MARKER_RESOLVE`, `0x4A5980`)".

## The way into the dungeon of quest 1111

**Seen** 2026-11-23 for #3480 under the driver of #448: the Seraphim of a new game put into the region 111 at (1700, 2020), whose `Region111Init` set the quest 1111 up; the driver's `script SelfTriggerQuest1111` entered it and `script lose2_1111` set its compass to the cell (4313, 76) of the dungeon's sector 67,1; `0x4A5420` traced with its return and `0x4A61A1` probed.
- From that frame on, `0x4A5420` returned (1783, 1883) at each call, one a frame, 856 in some 14 s, and each was written into the entry's cell.
- The world map showed the quest's side icon there by the forest's cliff west of the hero; the book's picture showed the cliff and a cave's mouth in it; the inner pin pointed right and a little up from the hero, toward that cell and not the dungeon's.

The claims it bears: docs/re/interface.md, "The markers (`sdk_MARKER_RESOLVE`, `0x4A5980`)".

## The quest 9's cell of no quest's number

**Seen** 2026-11-23 for #3480 under the driver of #448: the driver's `script SelfTriggerQuest9` on the Seraphim's new game, the quest 9's `OnEnter` setting the cell (3201, 2473) with no quest's number; the world map showed the quest's main icon at that cell, its title under the pointer, and the book its picture of the river bank there.

The claims it bears: docs/re/interface.md, "The markers (`sdk_MARKER_RESOLVE`, `0x4A5980`)".

## The bar's buttons pressed

**Seen** 2026-11-21 (#3268) in the running original: the inventory's button stood pressed as `I` opened the inventory and lit again at Esc, and the book's as `L` opened the book.

The claims it bears: docs/re/interface.md, "The buttons (`cUI_Button2`, `0x72B700` draw, `0x72B560` input)".

## The low health's glow and the alarm

**Seen** 2026-10-29 for #1463 in the running original: the hero's portrait's red part glowing under a quarter of its health, and the alarm's ring about the portrait as the hero's health fell below the warning level.
**Seen** 2026-11-23 for #3525 under the driver of #448: a hired follower at 20 of its 83, the mean brightness of its ring's lower half rising and falling between 53 and 84 over about 1.5 s, a follower of whole health below it steady at 59.

The claims it bears: docs/re/interface.md, "The portraits' column (`cUI_Mercenary`)".

## The mount's bar's description

**Seen** 2026-11-08 for #2301 in the running original: the pointer on the mount's bar showed the horse's description at the bar's corner, and on the horse's button the button's own text.

The claims it bears: docs/re/interface.md, "The portraits' column (`cUI_Mercenary`)" and "The bar's and the column's tooltips".

## The followers' entries of the Vampiress

**Seen** 2026-11-23 for #3102 and #3525 under the driver of #448: the Vampiress of the save `res-vamp-start`, the driver's `spawn` and `hire`, which hires as `SetNPCState`'s `0x4B` with the byte 1.
- Three creatures hired in the order of their ids stood in that order under her entry; later two more hired in the reverse of their ids' order stood after the one left, in the order of hiring, not of their ids.
- A fight that killed the first and the third of three hired and the summoned wolf left the one entry that both readings of a leaver's place give.
- Her wolf of 1027 called, a creature of the type 588 with her as its master and the flags `0x101`, followed her, and her entry stood alone in the column.

The claims it bears: docs/re/interface.md, "The portraits' column (`cUI_Mercenary`)".

## The tooltips at the Seraphim's start

**Seen** 2026-11-01 for #1681, #1691, #1696 and #1699 on the original's frames at the Seraphim's start.
- The inventory's button's text stood centred over its button whichever corner of it the pointer stood on, its name pale yellow and its key white.
- The list of her bonuses under the column's bonuses' button stood at the screen's top left, bordered, its two lines in blue.
- A dagger of two empty silver sockets showed two grey squares at the bottom left of its tooltip.
- On the spells page an art's short description of more than 46 characters stood in two lines.

The claims it bears: docs/re/interface.md, "The tooltip (`cUI_Tooltip`)" and "The bar's and the column's tooltips".

## A weapon set's tooltip

**Seen** 2026-10-30 for #1516 in a frame of the original: a weapon set's item's tooltip over the bar, its lines about 21 pixels apart, where the grid's tooltip's stand 20.

The claims it bears: docs/re/interface.md, "The bar's and the column's tooltips".

## The upgrade's line in the smith's window

**Seen** 2026-11-03 for #1821 and #1909 in the running original: the upgrade 8000's line in the smith's window showed one gap after its per cent, where its format puts two spaces.

The claims it bears: docs/re/interface.md, "The bar's and the column's tooltips".

## The disc and the compass without tooltips

**Seen** 2026-11-22 for #3110 and #3418 in the running original at the Seraphim's start: none of the four showed under the pointer; the pointer held 2 s on the disc at (513, 712) and on the compass at (470, 700) showed no text, where the map's button beside them showed its tooltip.

The claims it bears: docs/re/interface.md, "The bar's and the column's tooltips".

## The help in a new game

**Seen** 2026-11-30 for #4003 under the driver of #448: the Seraphim's new game at level 1, at her start, at the merchant of 50,40, at the smith and at the combat master of 50,44; the event 7 traced.
- H with the inventory open and with the world map open turned the help on; H with the options open left it as it was.
- Esc over the merchant's window with the help shown took the help away and left the window open, and a second Esc closed it; the help went as the inventory closed by I and as the combat master's window turned from its COMBO page to its exchange page (the event 7's handler returning to `0x6C6159` and `0x6D2682`); it stayed as the quest book, the world map and the options opened and closed, through a click on the ground, and as the exchange page turned back to the COMBO page.
- With the help shown the clock ran from 08:19 to 08:22 and the hero walked to a click on the ground.
- The merchant's, the smith's and the master's windows opened the inventory beside them, and the help took their own tables.
- Every box was a black panel without a border at about 0.38 of the brightness under it, measured at its text-free edges, its corner at its table's place, as wide as its table's width and as high as its text's lines of 20 pixels and 4; the text white from 4 pixels in, wrapped and justified but for a paragraph's last line, its marked words pale yellow.
- A box that would cross the screen's edge stood moved within it: the world's box at x 10 drawn from 16, the merchant's box of the gold at x 750 and 300 wide drawn from 692 to 991, the bar's slots' boxes at y 730 from about 692.
- The boxes of the seven tables showed at the start, over the quest book and over the overview map held on Tab (the world's), on the inventory's backpack's, combat arts' and combos' pages, at the smith, on the combat master's two pages, at the merchant and over the world map.
- The help's flags read `0x4C`, without the bits `0x400` and `0x800`, all through the play.

The claims it bears: docs/re/interface.md, "The help screen (`cUI_Manager_showHelp`, `0x75B4F0`)".

## The labels of a rider and a horse

**Seen** 2026-11-21 for #2927 in the running original, Alt held: riding, the Seraphim's one label stood on her horse's back, and a horse standing by her, listed as a mount but of the bit 26, showed none.

The claims it bears: docs/re/interface.md, "The labels on Alt (`cWorldView_drawOverheadLabels`, `0x627180`)".

## The labels at the smith of 50,44

**Seen** 2026-11-03 for #1425 in the running original, at the smith of 50,44 on bronze, Alt held, a silver wolf (512) spawned by the console.
- The wolf's label stood about 96 left of its feet and 70 above them.
- The Seraphim wearing four pieces of set 3 (4066, 4062, 4060, 4061), a hostile silver wolf of level 4 told 57, 10 and 13, the damages 5, 0, 0, 0 and the resistances 5, 1, 0, 0, the panel four lines high from the name's place and in the colour of a label under the cursor.
- With the cursor on the wolf's body rather than its label, the mouse picked it for one frame alone, the driver's move, so that the values showed with the label under the cursor.

The claims it bears: docs/re/interface.md, "The labels on Alt (`cWorldView_drawOverheadLabels`, `0x627180`)".

## The labels at the Seraphim's start

**Seen** 2026-11-02 in the running original at the Seraphim's start, Alt held: her label's panel 38 left of her feet and 150 above them, the novice's 37 and 127, the chest's 35 left and 57 above its point.

The claims it bears: docs/re/interface.md, "The labels on Alt (`cWorldView_drawOverheadLabels`, `0x627180`)".

## A cow and a horse in the starting chapel

**Seen** 2026-11-22 for #3418 under the driver of #448: a cow 524 and a horse 551 made peaceful beside the Seraphim in the starting chapel, the stores at `0x4F092A` and `0x4F0A5C` probed; the cow, its flags `0x10`, wrote 22 every 0.3 to 0.35 s for 20 s, standing where it was with the hero and the horse a few cells off, and under Alt bore the walk's boot over its back; the horse, its flags 0, bore none.

The claims it bears: docs/re/interface.md, "The labels on Alt (`cWorldView_drawOverheadLabels`, `0x627180`)".

## The Underworld's gate under Alt

**Seen** 2026-11-22 for #3443 in the running original: the Underworld campaign started from the main menu with a hero of the installation's, its menu offering no new one; `enable_pong_sports` run to make its gate 1180 of `NON_UNIQUE` at 2027,358 and the hero beside it, Alt held; among the barrels' and the hero's labels, a flat dark grey panel 6 pixels wide and 20 high, no text in it, its top left 53 pixels left of and 193 above the pixel of the gate's cell (the driver's `point`), which the frame without Alt lacked.

The claims it bears: docs/re/interface.md, "The labels on Alt (`cWorldView_drawOverheadLabels`, `0x627180`)".

## The info line of the Seraphim's act

**Seen** 2026-11-10 for #2499 in the original under its driver, the Seraphim's `QIS_OnEnter9` run: the act's title came in a crimson band, then a white one edged with crimson, then the orange text alone.

The claims it bears: docs/re/interface.md, "The info lines (`cUI_TextLines`)".

## The fonts that the running original makes

**Seen** 2026-11-26 for #3837 in the running original's log: it made the `cFontTTF2`s AntiquaSSK 13, Carolingia 12, AntiquaSSK 16, Carolingia 20, 16 and 18, and AntiquaSSK 8, each `AA1 FF1`.

The claims it bears: docs/re/interface.md, "The fonts' pen and the kerning (`cFontTTF2`)".

## The pen's lookups in the quest book and a dialogue

**Seen** 2026-11-26 for #3837 under the driver of #448: probes at the pen's lookup (`0x6508A6`, `0x6508EC`), the Seraphim's quest 154 set up and its log's lines written (`setupquest154`, `trigger154`, `talkedbride154`, `schmied154`).
- On the quest book's second page of the quest, 5,000 lookups over three fonts in a second each found the vector empty (its begin and end 0) and took −1, among them the pairs `0x270068` and `0x730027` of a word with an apostrophe after an h in the line of `R01NQ04_LOG_QOFFEN1`.
- That word showed each glyph apart, none over another.
- The dialogues' window, the statue of 50,39's that the scripts' `F_Stein_0010` opens by a `Popup`, drew through the same pen, its 779 lookups in a second −1 too.

The claims it bears: docs/re/interface.md, "The fonts' pen and the kerning (`cFontTTF2`)".

## The wrapped lines of the quest book and a dialogue

**Seen** 2026-11-26 for #3859 under the driver of #448: probes of the layout's test at `0x64EC80` reading the line, the width, the word, the space, the `tmHeight` and the flags; the Seraphim's quest 154 set up and its log written (`setupquest154`, `trigger154`, `talkedbride154`, `schmied154`), the quest book open on its row, and the dialogue of the first novice at her start.
- Each of 92 words of the quest book's page and 47 of the dialogue measured the face's `hdmx` widths at the font's size and 2 a glyph, less 1 a pair.
- The spaces were 5 for the font 1 (`tmHeight` 20), 6 for the font 3 (25) and 7 for the font 6 (28).
- The right page's text took the font 1, the width 300 and the flags `0x2500`; its first paragraph's first line held 8 words, 283 wide, the ninth (16) bringing it to 304, so that it broke there.
- The book's list took the width 284 (the flags `0x100` and `0x300`, the fonts 1 and 5) and its title 316 (the font 6, `0x101` and `0x301`).
- The dialogue's window took the font 3, the width 624 and the flags `0x500` for its name and its text; its first line's words came to 551 and the next word (67) to 624, the width itself, and it broke before that word; the statue's window of 50,39 took the same font, width and flags.

The claims it bears: docs/re/interface.md, "The fonts' pen and the kerning (`cFontTTF2`)" and "The wrapped texts' lines (`cFontTTF2`)".

## The interface's lists of a new Seraphim's bar and column

**Seen** 2026-12-15 for #5322 under the driver (docs/03 §3.8): two new games of the Seraphim on bronze, the first windows closed, the cursor at 700,300 and nothing open.
The driver's `ui` gave the first game's lists; in the second a copy of its agent kept outside the repository also listed a shown window's hidden children and the controls it holds in its own object.
The copy read each four bytes of the object, over the size that `0x759AF0` allocates, as a control's own table (a control embedded there) or as a pointer to a control (a field).

- `ui` listed `UI_WND_TASKBAR` (the manager's `+0x80`) at (0, 676) 1024 × 92 with `UI_STATIC` at (397, 680) 231 × 87, `UI_TB_INVENTORY` (399, 705), `UI_TB_OPTIONS` (434, 729), `UI_TB_MAP` (558, 729) and `UI_TB_BOOK` (594, 705), 34 × 34 each, and `UI_TB_COLLECT` (496, 743) 36 × 26; `UI_WND_MERC` (`+0x9C`) at (932, 0) 92 × 676 with no child; and a `cUI_NetPortrait` of no name, 0 × 0 at (0, 0), at `+0xCC`.
- The copy listed `UI_TB_COMPASS` at (477, 700) 76 × 35 and `UI_TB_DAYNIGHT` at (477, 680) 76 × 20, hidden children of the flags 0, between the housing and the buttons, the buttons of the flags `0x8000005`.
- In the bar's fields: `UI_TB_SKILL1` at `+0x164` to `+0x174` and `UI_TB_SPELL1` at `+0x178` to `+0x188`, all ten 64 × 64 with the bar for their parent; the first of each at (328, 691) and (640, 691) with the flags `0x4005`, the others hidden (`0x4000`), the hidden art slots at (706, 691) to (904, 691) 66 apart, the hidden weapon slots' places off the bar and not the same in the two games.
- Embedded in the bar, with no parent: `DEFAULT_BUTTON` at `+0x18C`, (898, 10) 34 × 34, hidden; five `DEFAULT_BUTTON` from `+0x258`, `0xBC` apart, at (435, 667), (465, 653), (497, 649), (530, 653) and (560, 667), 32 × 32, of the flags `0x8000005`.
- Five more from `+0x604` at the same places, of the flags 5; `STATIC` at `+0x9B0`, (424, 690) 16 × 18, and at `+0xA2C`, (586, 690) 18 × 18, of the flags 5; no control at `+0x160`.
- In the column's object, the hero's entry: `STATIC` embedded at `+0x158`, (941, 34) 64 × 74, of the flags 1; `STATIC` embedded at `+0x1D4`, (986, 86) 34 × 34, hidden (`0x8000000`); `STATIC` embedded at `+0x26C`, (1000, 34) 16 × 16, of the flags `0x8000001`.
- Its fields: `UI_STATIC` at `+0x250` (932, 16) 96 × 108, `+0x254` (932, 16) 96 × 11, `+0x258` (940, 122) 73 × 10, `+0x25C` (940, 124) 0 × 7, `+0x260` and `+0x264` (940, 133) 72 × 15.
- The four other entries, `0x194` apart: the portrait's `STATIC` hidden, 0 × 0 at (0, 0) with no parent; the horse's button hidden at (986, y0 + 70); both ring's statics 96 × 108 at (932, y0); the mount's bar's two; the "+" at (1000, y0 + 18) of the flags `0x8000001`; no control at the experience bar's fields; y0 = 16 + 132k.
- The frame showed the hero's entry alone in the column.

The claims it bears: docs/re/interface.md, its head, "The bar's controls", "Draw order (`0x6E3D10`)" and "The portraits' column (`cUI_Mercenary`)".

## The driver's list of the bar and the column

**Seen** 2026-12-15 for #5327 under the driver (docs/03 §3.8): a new game of the Seraphim on bronze, the first windows closed, the cursor at 700,300 and nothing open; then the driver's `level 2` with the inventory's windows open, which its `ui press UI_WND_STATS_CHAR close` closed.

- Under `UI_WND_TASKBAR`, `ui` listed `UI_TB_SKILL1` as `weapon0` (`+0x164`) at (328, 691) and `UI_TB_SPELL1` as `art0` (`+0x178`) at (640, 691), 64 × 64, and neither the other slots nor the points' "+".
- Then the belt's ten `DEFAULT_BUTTON`, a potion's (`+0x258` on, `0xBC` apart) and a flask's (`+0x604` on) at each slot's place, (435, 667), (465, 653), (497, 649), (530, 653) and (560, 667), 32 × 32; then the housing and the five buttons.
- The frame showed the first slot's red potion and four grey flasks.
- Under `UI_WND_MERC`, of the hero's entry: `STATIC` as `portrait0` (`+0x158`) at (941, 34) 64 × 74; `STATIC` as `bonuses0` (`+0x26C`) at (1000, 34) 16 × 16; `UI_STATIC` as `ring0` and `ring-grey0` at (932, 16) 96 × 108 and 96 × 11; `experience-frame0` at (940, 122) 73 × 10; `experience0` at (940, 124) 0 × 7; `mount-frame0` and `mount0` at (940, 133) 72 × 15; no horse's button.
- Of the entries 1 to 4, at the entry 0's fields plus `0x194 · k`: the bonuses' "+" at (1000, y0 + 18) 16 × 16, both ring's statics at (932, y0) 96 × 108 and the mount's bar's two at (940, y0 + 117) 72 × 15, y0 = 16 + 132k; no portrait, horse's button or experience bar.
- The frame showed the hero's ring, portrait, "+" and experience bar, and no mount's bar.
- After `level 2`: `weapon0` at (262, 691), `weapon1` (`+0x168`) at (328, 691), `art1` (`+0x17C`) at (706, 691), and `DEFAULT_BUTTON` as `points` (`+0x18C`) at (898, 10) 34 × 34; `ui press UI_WND_TASKBAR points` (915,27) showed the inventory's windows.

The claims it bears: docs/re/interface.md, "The bar's controls" and "The portraits' column (`cUI_Mercenary`)".

## The driver's list of the belt's clips

**Seen** 2026-12-15 for #5334 under the driver (docs/03 §3.8): a new game of the Seraphim on bronze, the first windows closed and nothing open; then `ui press UI_WND_TASKBAR UI_TB_INVENTORY`.

- Under `UI_WND_TASKBAR`, after the belt's ten buttons, `ui` listed `STATIC` as `left-clip` (`+0x9B0`) at (424, 690) 16 × 18 and `STATIC` as `right-clip` (`+0xA2C`) at (586, 690) 18 × 18, then the housing and the five buttons.
- With the inventory's windows shown it listed the same, the belt's ten buttons and the two clips among them.

The claims it bears: docs/re/interface.md, "The bar's controls".

## The label of a hired follower

**Seen** 2026-12-23 for #6103 under the driver (docs/03 §3.8): a new game of the Seraphim on bronze at her start, the nearby novice (id 694, type 679, at cell 3238,2518 floor 1) hired with `hire 694`, the cursor moved to (200, 200) and Alt held.
- After hiring, `creatures 15` listed id 694 with `flags 0x100` and `master 1`, and `ui` listed `portrait1` at (941, 166) 64 × 74 under `UI_WND_MERC`.
- In the frame with Alt held, the novice's portrait appeared in the followers' column below the hero's, and the label above the novice showed the novice's own name in white on a dark panel rather than the hero's name.

The claims it bears: docs/re/interface.md, "The labels on Alt (`cWorldView_drawOverheadLabels`, `0x627180`)".

## Hover glow measured on the inventory button and belt

**Measured** 2026-11-01 in the original's frames, the pointer over the Inventory button: its mean red 41 → 72; over the belt's first slot 63 → 98 (the cursor's hand within both).

The claims it bears: docs/re/interface.md, "The buttons (`cUI_Button2`, `0x72B700` draw, `0x72B560` input)".

## Townsfolk doings 19, 20, 21 and 27 probed at the Seraphim's start

The townsfolk's 19, 20, 21 and 27 were not reached in some ten minutes at the Seraphim's start and in the forest east of it (the stores at `0x4F3634`, `0x4F3798`, `0x4F37E4` and `0x4F332F` probed).

The claims it bears: docs/re/interface.md, "The labels on Alt (`cWorldView_drawOverheadLabels`, `0x627180`)".

## Info lines' pitch and font 3 scale measured on frames

**Measured** 2026-11-22 for #3418 on the original's frames: two info lines 25 pixels apart, their capitals' tops on the rows 177 and 202; the capitals 16 pixels high, 17 with their antialiased top row, where GDI's own at 21 pixels an em stand 15.
Against GDI's rendering of the face, the overview's difficulty's name and the first words of its region's line fit the 21-pixel glyphs scaled by 1.09 to 1.12 (a correlation of 0.97), and no unscaled size from 21 to 24 pixels as well (0.86 at most); so the glyphs show at about 23 pixels an em, the line stepping 25 (**hypothesis** for where the scale comes from: not read).

The claims it bears: docs/re/interface.md, "The info lines (`cUI_TextLines`)".

## Font glyph UV insets and overhead label height

**Seen** 2026-12-24 for #6313 under the driver (docs/03 §3.8): a new game of the Seraphim on bronze at her start (3236,2511) with five items of type 1711 made at her feet (`item 1711`).
Alt was held (`key Alt --hold 60`) with a trace at `0x6622D2` (`int@esi,int@edi,hex@ebp,int@esp+0x1c,int@esp+0x20`), followed by `script QIS_OnEnter9` with a trace at `0x650472` (`u16@edi+8,u16@edi+10,float@edi+12,float@edi+16,float@edi+20,float@edi+24`) and screenshots of both.

- At `0x650472`, font 1 glyph records of size `(10, 22)` carried exact UVs `(0.001953125, 0.001953125, 0.037109375, 0.078125)` = `(0.5, 0.5, 9.5, 20.0) / 256`, confirming the `+0.5`, `-0.5`, and `-2.0` texel insets of `0x64E1D0` (`19.5` texels mapped over `22` vertical pixels).
- On the plain orange info line frame of `QIS_OnEnter9` (`y = 170`, font 3), capitals spanned rows `176` (antialiased) through `192` (`16` full rows, `17` with top AA row) and descenders reached `196`.
- At `0x6622D2`, every laid overhead label (chest, all five items, Seraphim, novice) passed height `0x14` (`20` pixels).
- On the Alt screenshot, the Seraphim's `0xCF303030` panel (`y = 237`) covered exactly 20 rows (`237`–`256`), her font 1 capital spanned rows `240`–`253` (14 rows), and overlapping item labels displaced to `y = 316` (`-46` from `362`) and `y = 415` (`+50` from `365`, skipping `+46 = 411` where `391 + 20 = 411` touched under `<=`).

The claims it bears: docs/re/interface.md, "The labels on Alt (`cWorldView_drawOverheadLabels`, `0x627180`)" and "The info lines (`cUI_TextLines`)"; docs/re/menus.md, "The buttons' words (`cUI_Button2`)"; docs/re/items.md, "On the ground".
