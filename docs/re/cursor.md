# The cursor's looks

Recovered from the GOG `Sacred.exe` 2.28 with Ghidra and in the running original under the driver of #448 on 2026-10-27 (#1147, a subagent of the session).
Status: **confirmed** by code unless marked otherwise; **seen** where the running original showed it (probes of the chooser and screenshots, which include the cursor; the frames stay in the scratchpad).
Implemented in `opensacred-game` (`attack`, `cursors`, `foe_panel`, `hover`, `hud`, `portals`, `terrain`, `under_cursor`) and `opensacred-rules` (`pick`) (generated from the code's citations of this note).

## Where the cursor comes from

- `cMouse` (the singleton `0x654F60`) keeps the cursor's position (`+0x04`, `+0x08`, the client's pixel of the 1024 × 768 screen), a stack of cursors (a deque at `+0x3C` to `+0x58`, its top at `+0x64`; the debug line's `MOUSESTACK`), the item carried on the cursor (`+0x68`) and the id of the object under the cursor (`+0x6C`, which the chooser writes at each frame and the labels over the objects read).
- An entry of the stack (`0x6546E0`, 0x2C bytes) holds flags (bit 0 the glow, bit 1 an item's image), an offset of the drawing (`+0x02`, `+0x04`), a width and a height where given (`+0x06`, `+0x08`), the texture (`+0x0C`) and its rectangle of texture coordinates (0, 0, 1, 1); `0x655060` pushes one, `0x655180` pops one.
- `initApp` (`0x8173FE`) pushes `MOUSE_MAIN.TGA` with no offset: the bottom of the stack, the cursor of the menus and the world's default.
  The interface's thread (`cUI_Manager_runThread`, `0x757227`) draws the top of the stack while no world is drawn.
- In the world the render thread (`cEngine_renderThreadRun`, `0x60E9C7` and `0x60EA01`) calls `cEngine::updateWorldCursor` (`0x611E70`) twice a frame: first without drawing (it picks the object, sets the hover's flags and posts the enemy's panel), then at the frame's end with drawing (the item's label and the cursor); **seen**: a probe of the chooser fired twice each frame.
- A look is a texture found by its name in `texture.pak` (`0x6569C0`, `0x657360`); the chooser pushes it with no offset for the frame, draws (`cMouse_renderCursor`, `0x655450`) and pops it, and without one draws the stack's top.

## The chooser's tests, in order (`0x611E70`)

1. It clears `cMouse +0x6C`; over an interface's window (`cUI_Manager_isCursorOverUi`, `0x75AA90`) or without the local hero (`0x603E30`) it does nothing more, so the stack's top shows (**seen**: over the bottom panel nothing was chosen).
2. The view turns the cursor into a point of the world (its virtual `+0x18`, `0x629F30`: the pixel's offset from the window's centre times the zoom, plus the view's origin `+0x14`, `+0x18`, taken back through the isometric plane by `0x622660`; a point on the ground's plane at the height 0, docs/re/objects.md, "The view and the zoom").
3. While the cursor carries an item (`0x655560(1)`) it does nothing more: the item's image, which `0x655580` pushed with the flag 2, stays the cursor.
4. **The pick** (`0x626C50`): every object drawn in the last frame left its screen rectangle in a list of the view (`+0x96B24`, entries of 28 bytes: the id, the rectangle and a second one for its label; filled as `cObject3D`s and `cObjectFX`s are drawn, `0x62E410`, and swapped in at the frame's end, `0x62FF60`).
   The rectangles under the cursor are sorted into four classes by the object's query 1 (its virtual `+0x24`): 0 a living creature hostile to the local player (`cCreature`, `0x55D3F2`, by `0x549000`), 2 an item (`cItemBase`, `0x5C70E0`) and every entry whose id has bit 31, 3 the rest (`cObject3D`'s default `0x450930`: the peaceful and the dead creatures, the chests, the doors).
   The first class that is not empty in the order 0, 1, 2, 3 (the table `0x95F934`), or 2, 1, 0, 3 while Alt is held (`0x95F944`), wins, and in it the rectangle whose centre is nearest the cursor; more than 1,000 rectangles pick nothing.
   Read again 2026-11-19 for #2873 (**confirmed** by code): a rectangle holds the cursor with its edges in; the centre is the corner plus half the size, whole, and the distance its squared one; the nearest is taken only where that is below 9,999, so that an object whose centre lies 100 pixels or more from the cursor is not picked and the next class is not tried; the id that the call leaves out is 0 for the cursor (`0x611F64`), so the hero's own rectangle is picked as any other's.
   With nothing picked and Alt held, the labels' rectangles, the entries' second ones, are tried (`0x6270A0`), and the last in the list under the cursor names what is picked, an item, a creature or a container, so that the labels that Alt shows (`cWorldView_drawOverheadLabels`, `0x627180`) can be clicked.
   **A creature's rectangle** (`0x44CF20`, read 2026-11-19 for #2873, **confirmed** by code and **seen**): a living creature, of the categories 2, 3 or `0x20` and of `+0xB0` bit 2 clear (or the dummy 1249), takes the box `x ± w` across and from `y + h/6 − c` to `y − h − c` along the ground at its height (`+0x7C` to `+0x84`), where `0x428850` gives its type's `w`, `h` and `c` (`opensacred_rules::pick::creature_size`; 20, 170 and 0 for most); its two corners go to the screen by the device's view and projection (`0x623B60`), which the running original holds at the rows (1, 0, 0), (0, −0.447, −0.894) and (0, 0.894, −0.447) and the projection's 534 by 400 units at the zoom 1, so that a unit across is 1,024/534 pixels and a unit of the ground's depth 0.447·768/400 pixels upright: the rectangle stands about the creature's feet, `1.918·w` to each side, from `0.859·(h + c)` above them to `0.859·(h/6 − c)` below.
   Each side shorter than 35 is widened to 35 about its middle (`0x44D3BB`), and a horse ridden (`+0x14` bit `0x80`) halves both its sides about its middle (`0x44D3FF`).
   At the zoom 2 the projection's units double and every side halves but the least of 35.
   **Seen** with the Seraphim at 50,40 and the item maker's pick list probed (`0x63145B`): her own rectangle 77 × 170 about her feet, a warrior 32 the same, a small spider 71 of 20 and 20 77 × 35, a big demon 94 of 30 and 430 115 × 430, the type 52 of 100 and 280 384 × 280, the type 54 of 40, 230 and the lift 80 153 × 230 from 266 above its feet to 36 above them; at the zoom 2 the Seraphim's 39 × 85 and the spider's 39 × 35.
   So the big demon's head, 200 pixels above its rectangle's middle, picks nothing, and a small creature is picked within 35 pixels of its feet.
5. A picked id with bit 31: **the hand** (`mouse_action.tga`) at once: the scripts' mouse events with a box, which the world view lays into the pick's list at their statics' points (`0x62CF20`, docs/re/containers.md, "The mouse events", #1586).
6. An object: its id goes to `cMouse +0x6C`, then:
   - **A horse** (its creature record's `+0x04` is 4, `0x4266F0`) that the hero does not take for a foe: the horses' looks, below.
   - **A creature** (the category 2, 3 or `0x20`, `0x426610`), considered only where the hero stands on the ground or the first floor (its byte `+0x24` below 2) or on the creature's floor; where the local player's object is a horse with a rider (`+0x1EC`), the rider stands for the hero in these tests (**hypothesis** for the meaning).
     - In a network game (`0x182EBEC`) with Shift held over another player's hero (`+0x200` bit `0x40`) hostile neither way (`0x548FB0`): the hover's highlight alone.
     - **A living foe** (the hero takes it for one, `0x548F60`: its AI's state not 9, its action not 6, its health not 0, the sides hostile; and alive, `0x549080`): a horse whose rider (`+0x1EC`) is not the hero gives way to its rider; the enemy's panel goes to the interface (`0x75C760`) while `Settings.cfg`'s `SHOW_ENEMYINFO` is on (`0x81CDD0`; "The foe's panel" below); its float `+0x20C` is raised to at least 1.0 (**hypothesis**: its health's bar shown); it takes the hover's highlight; then the look by the hero's weapons in its two hands (`+0x1D4`, `+0x1D8`):
       a weapon of the kind 13 or 14 (`Weapon.pak +0x1E`; 13 the pistols, 14 the muskets, docs/02 §6.2) in either hand (`0x54A340`, `0x428000`) **`MOUSE_GUN.TGA`** (a pistol);
       else a weapon of the kind 7, 12, 13 or 14 (the bows and the crossbows) in either hand (`0x54A2A0`), the hero not in the Vampiress's night's form (`+0x14` bit `0x2000`), **`MOUSE_ATTACKA.TGA`** (a bow);
       else **`MOUSE_ATTACK.TGA`** (a sword).
       `MOUSE_MAGIC.TGA` is looked up while the engine's art of the right button (`+0x5A`) is below 14, but its handle is dropped (`0x6125BA` to `0x6125C6`): it never shows (**seen**: no lookup with the Seraphim's 1071 selected).
     - **Any other creature** (peaceful, dead, or no hero), by its `+0x200`, with no highlight: bit `0x2000` (the merchants) **`MOUSE_TRADER.TGA`** (a bag of money); `0x4000` (the combat masters) **`MOUSE_COMBO.TGA`**; `0x1000` (the smiths) **`MOUSE_BLACKSMITH.TGA`** (a hammer); `0x4000000` (the horse trader, `CreateNPC`'s `0x64`) **`MOUSE_HORSETRADER.TGA`**; else **`MOUSE_DIALOG04.TGA`** (a speech bubble) where `0x549920` answers above 0, the creature is in no talk (`+0x200` bit `0x10`), has no `+0x1F4` bit `0x40000` and its id is above 16 (no player's hero); else the default.
       `0x549920` answers the creature's dialogue (`+0x245`) where it has one; for a townsperson without one (the sides 3, 7, 8, 12, 14 and 15, a mode of `0x1006DCF8`, alive, hostile neither way) the dialogue of the scripts' table by its region and type (`0xAB44E8`), or in the regions 50 to 69 of its sector (`0x602290`, the region of its area by `0x95CBFC`) a generic line (`NPCUWR_*`, the answer `0xD431`; docs/re/netscript.md, "Dialogues").
   - **An item that can be picked up** (`0x427920`: the categories 5 to 9, 13 to 25, 28, 29 and 33, the type's word without bit 22): as it draws, the item's name beside the cursor, 24 pixels right and 16 down, the text of the object's query 2 (`cItemBase`'s `0x5C70C0`, `0x5C13C0`) in the font 1 (`0x649BE0(1)`), its name's colour as the tooltip's first line (**seen** 2026-11-02, #1777: a set's piece green, a helm's name of 21 characters 162 pixels wide), and **the hand**.
     An item that is a `cObject3D` (`0x612728`) goes by `0x44A250`: the text of its key (`+0x3C`), which a script's text name or the item maker's name sets (docs/re/items.md, "The made item's name"), where it has a key, else its type's name (`items.pak`'s key at `+0x20`, `0x428830`), in the colour of its query 2 (`cItemBase`'s `0x5C70C0` → `0x5C13C0`, the item's colour, #1273).
     Another goes by its type's name, white, red for an object of `+0x14` bit `0x20`.
     No item takes that bit (read 2026-11-21 for #2937, **confirmed** by code): a scan of `Sacred.exe` for the stores that set the bit `0x20` of an object's `+0x14`, directly or through a register loaded from it, finds one, `DelNPC`'s (55, `0x497F80` at `0x4981F2`), which marks a creature in an art's action (`+0xFC` 10) vanishing as it stops it instead of destroying it (docs/re/netscript.md, "`SetGroupState`, `DelNPC`, `SetOnKill` and `SetOnCollect`"); a creature never reaches this branch, so the red name never shows.
     The scripts' field reader keys a name of the prefix `res:` alone (`0x4737CA`): the text's key for a name, the number for one of digits, 0 for any other name; `CreateObj`'s object keeps its first `0x01`'s key, so that an item laid by a `res:` name goes by that name's text, empty where the texts lack it (`0x672C90`), and one of another name, `NON_UNIQUE` among them, by its type's (**confirmed** by code 2026-10-28, #1360).
   - **An object of a type whose first byte has bit 5** (`0x4263C0`; the items table's kind 34, the `.grn` objects: the chests, the barrels, the doors, the shrines): **the hand** and the hover's highlight, but not for a chest (the category 4, `0x428440`) whose object has `+0x14` bit `0x4000`, emptied (**confirmed**, docs/re/containers.md; a town stash's too while its window shows).
   - Any other object: the default.
7. Nothing picked: the cell of the step 2's point, on the ground's plane at the height 0 (`0x6224E0`), on the hero's layer (`0x634C50` with `0x449930`), the hero's floor byte (`+0x24`) taken as the point's floor:
   - a cell of `+0x1E` bit `0x80`, the mark of a scripts' mouse event's cell (set as the game runs by `0x4AB160` and the records, a hidden stash of `MachVersteck` or a `MouseEvent` record, docs/re/containers.md, "The mark of an event's cell"; read again 2026-11-23 for #3089, **confirmed** by code), is looked up by the cell and the hero's floor in the script manager's table (`0xAACF80`, `0x4A6770`, records of 0x58 bytes at `0xAB45B8`), the events with a box left out: its text (`+0x10`) is drawn beside the cursor in the font 3 on a quad of `0x7F7F7F7F` (`0x612973`–`0x612A6C`) and, where its function's name (`+0x18`, a string in the entry; docs/re/containers.md, "The mouse events") is not empty, **the hand** (`0x612A6F`–`0x612A88`; read again 2026-11-21 for #2844);
     so an event on a floor shows only to a hero on that floor, one on the ground only to a hero on the ground, each over its cell's rhombus at the height 0 (**seen** 2026-11-23, #3525: a stash on a slope a few pixels below its drawn ground, quest 61's events of the floor 2 some 192 pixels below the floor's drawn cells, and nothing from the floor 1; the same section); `TRIGGER_INSERT_MOUSEOVER` is the network packet that carries an event, not a name of the mark (the same section);
   - else the walkable cell under the cursor (`0x616AD0`, docs/re/movement.md) of the low nibble 3 (a teleport) or 5 to 8 (the stairs), or one that the map `0xAB4498` holds: **the hand**;
   - else the default.
8. **The glow**, whatever was chosen: the engine's art of the right button (`+0x5A`, `0x51D830`) and its launch type (a spell's record `0x4D2310 +0x3C`, a weapon art's `0x4D1AF0 +0x4C`); the target is the interface's chosen object (`0x75B360`) if any, else the cell under the cursor and the creature picked; where the art is ready (`0x580DF0` on the hero's stats `+0x3A8`), `0x51D840` with the target and the launch type sets the glow.
   **Seen** with the Seraphim's 1071 (a weapon art on an enemy): no glow over a goblin on the ground while the hero stood on the monastery's first floor, the glow over the goblins outside on the hero's level, none once `arts use 1071` started its regeneration.

### The horses' looks

**Confirmed** by code (read again 2026-11-21 for #2936, `0x611E70`'s horse branch) and **seen** under the driver: a horse of no owner made beside the Seraphim showed the ride and its description, beside the Dwarf the horseshoe crossed and the same description.
For a horse that the hero does not take for a foe, its owner the creature of the id `+0x570`:

- It may be ridden (`0x4267D0`) unless the hero is the Dwarf (the type 8), where the hero's skill 22, the riding (`0x582450`; docs/re/horses.md, "The price and the horse data"), reaches what the horse's query `0xD` asks and the horse's `+0x1F4` has none of the bits `0xF0`.
- Where the owner is none or no player's hero (`0x426650`) and the horse is alive (its query 5, `0x549080`), its description (`0x55C9F0`: its class, its price, its level, its pace, its trample's values, its health bonus, its resistances and the riding needed, docs/re/horses.md) is drawn 32 pixels above the cursor.
- The description's place (**measured** in the frames): its panel's left side 24 pixels right of the cursor, as the items' names beside it, its middle by the call's point 32 above it (the style `0x20B`).
- Not to be ridden: **`MOUSE_STEALHORSEFAIL.TGA`** where it has an owner and that owner is no horse trader (`+0x200` bit `0x4000000` clear) in a game of one player, else **`MOUSE_CANTRIDE.TGA`**.
- To be ridden: the horse trader's horse **`MOUSE_HORSETRADER.TGA`**; another's horse (an owner other than the local player) **`MOUSE_STEALHORSE.TGA`** (the Dwarf `MOUSE_CANTRIDE.TGA`); a horse of no owner or the hero's own **`MOUSE_RIDE.TGA`** where its query 5 is not 0, but while the hero rides (`0x54FC20`: `+0x14` bit 2 and a mount) only with Shift held; else the default.
- A horse that the hero takes for a foe is a creature as any other.

Since #2936 `opensacred-game` follows them (`cursors::horse_look`, `riding::HorseOwners`, `cursors::describe_horse`): the owner the hero's own (`riding::Owned`), a stable's trader of the horse trader's trade (`stables::Stabled`), another NPC of a stable without it, or none; whether the hero may ride by `opensacred_rules::horses::rides`; Shift the walk's key; the description `riding::HorseSheet`'s, as the mount's bar shows it.
Each horse of a stable keeps its trader in the game (docs/decisions/interface.md, "Horse window of its own state"), so each shows the horse trader's look, where the original's other horses of a stable, of no owner, show the ride.
**Seen** beside the original's frames: the ride and the horseshoe crossed over a horse of no owner beside the Seraphim and the Dwarf, the description beside the cursor.

### The stargates (`FX_STARGATE`, `FX_STARGATE_UW`)

**Confirmed** by code and data unless marked otherwise.

- **Picking (`0x5B6680`, `0x5A61A0`).**
  `cObjectFX::0x5B6680` returns 1 only for types `802` (`FX_STARGATE`) and `1180` (`FX_STARGATE_UW`) and 0 for every other FX type.
  It projects `(+0x1C, +0x20, 0)` through `0x622620` to isometric `(sx, sy)` and builds `x = floor(floor(sx − 50) · zoom)`, `y = floor(floor(sy − 200) · zoom)`, and unscaled `w = 100`, `h = 200`; callers `0x62FCD3` and `0x631936` pass view zoom `+0xB60`, add `(512 − view_x, 384 − view_y)`, and append to `[view + 0x96B30]`.
  `cObjectFX::query(1)` (`0x5A61A0`) returns 0, placing stargates in pick bucket 0 (highest priority when Alt is not held).
- **Hover cursor and `bin/treppe.bin` (`0xAB4498`).**
  In `PAK/items.pak`, both `802` and `1180` have category `+0x2E = 12` and `dw0 = 0x00000002` (bit 5 clear), so picking an active stargate in step 4 falls through step 6 to the default cursor `MOUSE_MAIN.TGA` with no tooltip or label (**seen**, docs/re/evidence/cursor.md, "Stargate hover and click on foot and mounted").
  None of the 20 portal cells has `+0x1F` low nibble 3 in `sectors.wldx`, and none of the 7 Underworld portals (`14..20`) appears in `bin/treppe.bin`.
  All 13 Ancaria portals (`0..12`) map their 2 × 2 ground square `{(tx, ty), (tx + 1, ty), (tx, ty + 1), (tx + 1, ty + 1)}` onto their `Wegpunkte_*` base trigger cell `(tx, ty, 0)` in `bin/treppe.bin` (BST `0xAB4498`).
  Hovering a dormant Ancaria arch (no `802` object yet) or the portion of that 2 × 2 square outside an active stargate's 100 × 200 pick box hits step 7 (`0xAB4498`) and shows `mouse_action.tga` (the open hand) with no tooltip (**seen**, docs/re/evidence/cursor.md, "Stargate hover and click on foot and mounted").
  Clicking on foot there sends ground event 4 through `0x617030`, which redirects the walk target onto `(tx, ty, 0)`, firing `OMO-1Wegpunkte_*`.
- **Clicking an active stargate (`0x6172C0`, `0x53A170`).**
  A left click inside an active stargate's 100 × 200 pick box posts creature event 7 (`KiInteract`, `0x53A170`) rather than ground event 4, bypassing `0x617030`'s `treppe.bin` redirect.
  Category 12 reaches `0x53A170`'s `default:` branch, which never opens the portal dialog directly and instead issues Action 1 (walk).
  On foot, `0x6172C0` supplies the ground click point `(click_x, click_y)`, so `0x53A170` walks to `(click_x, click_y, hero_floor)` (stopping immediately if `|dx| < 25` and `|dy| < 25`), missing `(tx, ty)` and not opening the dialog when clicking the upper vortex (**seen**, docs/re/evidence/cursor.md, "Stargate hover and click on foot and mounted").
  While mounted on a horse or boat, `0x6172C0` passes `(0, 0)` as the click point; `0x53A170` then walks the mount to the stargate object's own `(x, y, floor)`, stepping onto the `Wegpunkte_*` base trigger and opening the portal dialog (**seen**, docs/re/evidence/cursor.md, "Stargate hover and click on foot and mounted").

## The textures

All are 64 × 64 RGBA in `texture.pak`, the picture in the top left with its point at (0, 0), but for the map's.

| Texture | Picture | Shown |
|---|---|---|
| `MOUSE_MAIN` | the ornate arrow, its tip at (0, 0), within 32 × 32 | the default, the menus |
| `mouse_action` | an open hand, the fingertips at the top left | the items, the chests, the doors, the other objects of the kind 34, the teleports, the stairs, the scripts' spots |
| `MOUSE_ATTACK` | a sword, its tip at (0, 0) | a foe, in melee |
| `MOUSE_ATTACKA` | a bow and an arrow | a foe, a bow or a crossbow in hand |
| `MOUSE_GUN` | a flintlock pistol, its muzzle at the top left | a foe, a pistol or a musket in hand |
| `MOUSE_MAGIC` | a casting hand | never (its handle dropped) |
| `MOUSE_DIALOG04` | a speech bubble | a creature of a dialogue or of chatter |
| `MOUSE_TRADER` | a bag of money | the merchants (`0x2000`) |
| `MOUSE_BLACKSMITH` | a hammer | the smiths (`0x1000`) |
| `MOUSE_COMBO` | a figure | the combat masters (`0x4000`) |
| `MOUSE_HORSETRADER` | a horseshoe and a bag | the horse trader and his horses |
| `MOUSE_RIDE`, `MOUSE_STEALHORSE`, `MOUSE_CANTRIDE`, `MOUSE_STEALHORSEFAIL` | a horseshoe, with a hand, crossed, or both | the horses |
| `MOUSE_DIRN` to `MOUSE_DIRNW` | the arrow pointing eight ways, up to 43 × 43 | the world map's edges |
| `MOUSE_PUSHPIN` | a blue pushpin | the world map's marker |

No string or format of the executable names `mouse_dialog01` to `03`, `mouse_sell`, `mouse_stairs`, `mouse_stair_1`, `mouse_stair_2`, `mouse_windows` or `mouse_dwarf_no_ride`.
`GUI_SPELL_MOUSE.TGA` is no cursor but the icon of the changeling's mouse's form (docs/re/arts.md, the effect 36).
`MOUSE_TRADER`, `MOUSE_BLACKSMITH`, `MOUSE_COMBO` and `mouse_horsetrader` are also the world map's icons of those creatures (`0x6C8A40`, `0x6CCBD0`).

## The point, the size, the tint and the buttons

- **The point** is the texture's top left pixel for every look of the world and for `MOUSE_MAIN` (pushed with the offset 0, 0; `0x6548A0` draws the quad from the cursor plus the offset); **seen**: the arrow's tip, the sword's tip and the hand's and the bubble's top left corners at the probed pixel, within a pixel.
  The map's cursors carry offsets (`cUI_Megamap`, `0x6C7540`) so that each arrow's point is the cursor: `DIRNW` (0, 0), `DIRN` (−16, 0), `DIRNE` (−32, 0), `DIRW` (0, −16), `DIRE` (−40, −16), `DIRSW` (0, −32), `DIRS` (−16, −40), `DIRSE` (−32, −32), `PUSHPIN` (−16, −16).
- **The size**: a quad of 64 × 64 at 1:1 on the 1024 × 768 screen (`cMouse_renderCursor` passes 64, 64), the pictures in its top left 32 × 32 or less.
- **No animation**: the chooser and the drawing read no clock, and every look is one texture.
- **No tint** (`0xFFFFFFFF`) but for the glow: with the entry's bit 0 (the selected art of the right button ready and admitting what lies under the cursor, nothing carried) the picture is drawn 49 times more at the offsets −6 to +6 by 2 on both axes, white at the alpha 8/255 and added (the destination's blend `ONE`, `0x643470`'s state `0x10`): a soft white halo of about 6 pixels (**seen**).
  The bit is the right button's art's (read 2026-10-29, #1461, `0x612DE3`): the hero's selected art (`+0x5A`) of the form it holds, a weapon art's or a spell's record, which the hero may make now (`0x580DF0`) and whose launch type admits what lies under the cursor (`0x51D840`, as the right button's order takes it, docs/re/arts.md); the cursor's push takes it (`0x655450`).
- **The buttons**: the chooser reads none; **seen**: a left button held over a foe left the cursor's pixels as they were.
  Shift matters only for a horse while riding and for another player's hero; Alt changes the pick's order (the items first) and shows the items' labels.
- **The hover's highlight**: a foe, a ridden foe's horse and an object of the hand take `+0x14` bit `0x20000000`, which the world's drawing reads (`0x62FE03`); the peaceful creatures and the items take none.
  Read 2026-10-29 (#1460), **confirmed** by code and on the original's frames: as the drawing lights a model, it gives its light (`0x642FD0`, the device's `SetLight`) an ambient colour of a share of the light's colour, 0.8 (0.3 for a type whose items table's byte `+0x2E` is 3), and for a model of the bit the share `|0.8 − (t mod 400)·0.004| + 0.2` at the timer's milliseconds `t`, from 1.0 down to 0.2 and back every 0.4 s.
  The light's diffuse term held at 1 with it, the side of the model away from the light pulses the most: the chest by the chapel at the Seraphim's start, under the hand, took 0.64, 0.92 and 0.91 of its plain values on its shaded side in three frames.
- **The world map**: `cUI_Megamap` (`0x6C7920`) pushes the arrow of the screen's edge that the cursor touches (x at 0 or 1023, y at 0 or 767, the corners the diagonals), and the map scrolls that way; its pin's button (`0x6C8140`) pushes `MOUSE_PUSHPIN` until a marker is placed (**seen**).

## The foe's panel

Read 2026-10-29 (#1459), **confirmed** by code and on the original's frames of a goblin warrior of level 5, its champion and its boss (the driver of #448).
Over a living foe `cEngine_updateWorldCursor` fills a record of 13 words and hands it to the interface's manager (`0x75C760`, its `+0xDC`), which draws it (`0x75C310`) while its time `+0x108` is above 0:

- the name: the creature's key's text, else its type's, the string of its number (`sdk_REFKEY`, `0x44A1C0`: the goblin warrior's of `"76"`);
- its level on bronze's scale (`0x5522D0`);
- its rank, the property `0x1C`: 1 a champion, 2 a boss;
- its class, `Creature.pak +0x04` of its type (`0x43ADC0`);
- each kind's damage (`0x564470`, not drawn) and resistance (`0x564740`, below);
- the time, 0.1 s, which every frame over the foe sets again and the drawing counts down, so that the panel stays 0.1 s past the cursor's leaving;
- its health's share, its health over its most and 1.

The drawing, on the original's screen:

- The text is `[level] name - class`, or `[level] name` for a class of no name, in the interface's font 1 (AntiquaSSK, at 19.5 of Bevy's its words are the original's width), white, a champion's light blue `0x87CEFA`, a boss's yellow `0xF2FA6C`.
  A class's name is the game's text of the string of a number in the client's table `0x8EB79C` (16 entries of 0x28 bytes, the number first): the classes 1 to 13 Heroes, Monsters, NPC, Horses, Undead, Animals, Hirelings, Goblins, Demons, Dragon, Energy Beings, Elves and All, of the numbers 1184, 1187, 1178, 1196, 1180, 1179, 1185, 1186, 1182, 1181, 1188, 1189 and 1183; the classes 0, 14 and 15 have none.
- The text's room `w` is its width and 2, a half wider (`×1.5`, truncated) where narrower than 100 or for the class 10.
  With `n` the kinds of an icon, the panel is `16n + w` wide and its left `x0 = 512 − (16n + w)/2`.
- Its ground black at 159/255 from `(x0 − 2, 620)` to the panel's right and 2 and to 646; the health's bar from `(x0, 620)`, `w` times the health's share wide, to 644, shaded from `(64, 16, 16)` at its left to `(64 + 119f, 16 + 69f, 16 + 69f)` at its right for the share `f`; the text over it from `x0`, its letters' tops at 625.
- The kinds' icons after the text's room, from `x0 + w + 2` on, each the interface's image 209 to 212 (physical, fire, magic, poison, `gui_main_06`'s 17 × 16 at y 204, the table `0x9EC5CC`), a step of its width less 2, at 624, white at an alpha that is the kind's resistance's share of the strongest, times 255 and truncated (`0x564740`); a kind of no resistance has none.
  The resistances are the stats' four by their multipliers, and the strongest is found from the first on, a stronger one taken half a point stronger (`0x563F20`): the goblin warrior's 9.41, 9.12, 0 and 1.66 give 255, 247, none and 44.
- Grey lines at 111/255 of one pixel: across at 619 and 645 from `x0 − 1` to the panel's right and 1, and down at `x0 − 1`, after the text's room and at the panel's right.
- Nothing is drawn while the inventory (the manager's `+0x84`) or the window of its `+0xC8` (not read) shows.

## Seen in the running original

A Seraphim's new game, `god on`, the chooser probed (2026-10-27):

| Under the cursor | Look |
|---|---|
| the main menu, the floor | `MOUSE_MAIN`, its tip at the pixel |
| the novice of a dialogue | `MOUSE_DIALOG04` |
| a bow dropped with `item 1732` | `mouse_action`, the name beside it |
| a goblin warrior made hostile | `MOUSE_ATTACK`, the enemy's panel |
| the merchant of 50,40 (`+0x200` `0x2000`) | `MOUSE_TRADER` |
| a goblin, a bow worn (`wear 1732`) | `MOUSE_ATTACKA` |
| a goblin, a musket worn too (`wear 1849`) | `MOUSE_GUN` |
| a chest, the merchant's open door | `mouse_action` |
| the bottom panel | nothing chosen |
| the world map's top edge, its pin | `MOUSE_DIRN`, `MOUSE_PUSHPIN` |

## In `opensacred-game`

`cursors` chooses the look at each frame of a game (#1147), and `hud` puts its picture on the window as the system's cursor, the top left 32 × 32 of its texture scaled by the display's scale exactly, 48 × 48 at 150 % (#2436; its texels repeated at a whole scale and resampled bilinearly between), its point at the corner.
What lies under the cursor is taken once a frame, as the clicks take it (`under_cursor`, `opensacred_rules::pick`; since #2873 as the original's pick, step 4 above): the rectangles of the objects shown and in view, the living creatures' of their types' sizes, a ridden horse's halved, the dead's, the containers', the doors' and the specials' of their models' bounds (`vertices::ModelPoints::bounds_points`), the items' the least square, the events' their boxes; of them the first class that holds the cursor, in it the nearest middle within 100 pixels; with nothing picked and Alt held, the last label under the cursor.
The look tells what a click does: a living foe of no dialogue the sword, the bow or the pistol by the hero's hands (`fight::Holds::ranged` and `gun`, the Vampiress's night's form the sword); a creature of a dialogue or a trader its sign by its trades, else the bubble; an item lying on the ground the hand; a door the hand; with nothing picked the stairs of the cell that a click sends the hero to (`pick`, `0x616AD0`) the hand; else the arrow, and the arrow outside a game, while a dialogue's window shows and over the interface.
Before #2873 each module took the creature, the item or the door nearest the cursor's line of sight within 45 units, up to 110 over its feet, in its own order (a creature of a dialogue before an item).
**Seen** 2026-11-19 beside the original, the Seraphim at 50,40 with a hostile big demon 94 and a hostile small spider 71 spawned about her, paused: in both the cursor over the demon's head and over its feet picked nothing (the original's pick 0, the game's arrow) and over its middle picked it (the sword), and the spider was picked 35 of the original's pixels beside its feet and not 45 beside them; over the Seraphim herself the original picked her own id.
The overlay and `state` tell the look (`cursor`).
Beside the hand over an item, its name of the game's texts by its type shows 24 of the original's pixels right of the cursor and 16 down, in the game's font at the tooltips' size and, since #1777, in its name's colour, as its tooltip's first line takes it (`tooltip::name_colour`).
An item that a `CreateObj` of a `res:` name laid goes by that name's text instead, and by none where the texts lack it (`npcs::TextName`, #1360), as the Seraphim's quest 15001's plant does.

The hand shows over a container that opens, not over one emptied (#1380, docs/re/containers.md).
Since #1518 the hand and its text show over a hidden stash, and since #1586 over a mouse event of a box within its box alone (`stashes`, docs/re/containers.md).
Since #1459 the foe that the cursor picks (`cursors::Foe`) shows its panel at the bottom (`foe_panel`), as "The foe's panel" above, while `settings.toml`'s `[interface] enemy_info` is on and the inventory hides; its text is laid out unseen first and the panel about it at the next frame, once its width is known; a foe of no `Combat` shows no icons.
Since #1460 the foe under the cursor, or the container under the hand, pulses as the hover's highlight above (`cursors::Highlit`, `hover`): its model's slot of the anchors takes the share by the game's time, which since #3692 is the share `s` of the fixed function's sum that the models' fragment stage takes, as the original's light does (`standard.wesl`; docs/re/drawing.md, "The models' light").
Since #3108 the plain share is the model's own, 0.3 for a creature of a type of the category 3 (`drops::Tables::category`), else 0.8, as `0x62FDE9` gives it, and since #3692 the hero's 0.3 (**seen**: the drawing's read at `0x631C24` gave it the Seraphim at noon).
Since #1461 the cursor glows so (`cursors::Glow`, `hud`) while the selected art may be made (`making::may_make`) and its launch type admits what lies under the cursor: a foe for an art on an enemy, anything for one on the ground, on its maker or of any target, nothing on the cursor and the cursor over the world; the system's cursor blends rather than adds, so its picture is made with the 49 copies' light as a colour of its own alpha, 6 pixels wider each side, its point as far in; the overlay and `state` tell it (`cursor sword glowing`).
Since #3123 the Dwarf's mortar glows only over a point on his floor that, in a dungeon, a straight way reaches, and since #3204 an art made at a point (the launch type 3) only over the ground's point on the hero's floor that a straight way reaches and that he may stand on (`making::mortar_reaches`, `making::point_reached`; docs/re/arts.md, "The special weapon arts").
Since #2508 the hand shows over a cell of the ground of the low nibble 3, a teleport's, as over the stairs' of 5 to 8, and over a cell that `bin/treppe.bin` holds on its floor (`opensacred_game::tables::Tables::stair_to`, docs/re/movement.md): **seen** 2026-11-10, the Dark Elf's cave mouth at 3431,2697 shows it over its two cells alone, as the original's.
Since #2933 the map's arrows too (`cursors::Look::Edge`, `world_map`): at an edge or a corner of the screen off the buttons' bar, outside the pin's mode, the cursor is that edge's arrow, its point the arrow's tip by `0x6C7540`'s offsets, the arrow's texture's top left 48 × 48 shown, as the render (`0x6CA0C4`) pushes it; a button held, which drags the map, leaves it as it was (`0x655930`); the pin shows since #1569 (docs/re/maps.md, "The pin").
**Seen** beside the original's frames: the north's, the east's, the south east's and the west's arrows, their tips at the pointer.
