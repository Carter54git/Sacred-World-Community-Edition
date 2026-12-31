# The cursor's looks

Status: **confirmed** by code in GOG `Sacred.exe` 2.28 unless marked otherwise; **seen** where marked.
Implemented in `opensacred-game` (`attack`, `cursors`, `foe_panel`, `hover`, `hud`, `making/aiming`, `portals`, `signposts`, `terrain`, `under_cursor`) and `opensacred-rules` (`pick`) (generated from the code's citations of this note).

## Where the cursor comes from

- `cMouse` (the singleton `0x654F60`) keeps the cursor's position (`+0x04`, `+0x08`, the client's pixel of the 1024 × 768 screen) and a stack of cursors (a deque at `+0x3C` to `+0x58`, its top at `+0x64`; the debug line's `MOUSESTACK`).
  It also holds the item carried on the cursor (`+0x68`) and the id of the object under the cursor (`+0x6C`, which the chooser writes each frame and the labels over objects read).
- An entry of the stack (`0x6546E0`, `0x2C` bytes) holds flags (bit 0 the glow, bit 1 an item's image), a drawing offset (`+0x02`, `+0x04`), a width and a height where given (`+0x06`, `+0x08`), the texture (`+0x0C`) and its texture-coordinate rectangle `(0, 0, 1, 1)`.
  `0x655060` pushes an entry and `0x655180` pops one.
- `initApp` (`0x8173FE`) pushes `MOUSE_MAIN.TGA` with no offset: the bottom of the stack, the cursor of the menus and the world's default.
  The interface's thread (`cUI_Manager_runThread`, `0x757227`) draws the top of the stack while no world is drawn.
- In the world the render thread (`cEngine_renderThreadRun`, `0x60E9C7` and `0x60EA01`) calls `cEngine::updateWorldCursor` (`0x611E70`) twice a frame: first without drawing (picking the object, setting the hover's flags and posting the foe's panel), then at the frame's end with drawing (the item's label and the cursor).
  **Seen**: a probe of the chooser fired twice each frame (docs/re/evidence/cursor.md, "Chooser looks in Seraphim's new game").
- A look is a texture found by its name in `texture.pak` (`0x6569C0`, `0x657360`).
  The chooser pushes it with no offset for the frame, draws (`cMouse_renderCursor`, `0x655450`) and pops it, and without one draws the stack's top.

## The chooser's tests, in order (`0x611E70`)

1. It clears `cMouse +0x6C`; over an interface window (`cUI_Manager_isCursorOverUi`, `0x75AA90`) or without the local hero (`0x603E30`) it does nothing more, so the stack's top shows (**seen**: over the bottom panel nothing was chosen, docs/re/evidence/cursor.md, "Chooser looks in Seraphim's new game").
   When `0x75AA90` returns non-zero it skips steps 2 to 8 including the glow, while omitting `+0xCC` `cUI_NetPortrait`, `+0x9C` `cUI_Mercenary` and `+0x98` `cUI_OverviewMap`.
2. The view turns the cursor into a point of the world (its virtual `+0x18`, `0x629F30`: the pixel's offset from the window's centre times the zoom, plus the view's origin `+0x14`, `+0x18`, taken back through the isometric plane by `0x622660`; a point on the ground's plane at height 0, docs/re/objects.md, "The view and the zoom").
3. While the cursor carries an item (`0x655560(1)`) it does nothing more: the item's image, which `0x655580` pushed with flag 2, stays the cursor.
4. **The pick** (`0x626C50`): every object drawn in the last frame left its screen rectangle in a list of the view (`+0x96B24`, entries of 28 bytes: the id, the rectangle and a second one for its label; filled as `cObject3D`s and `cObjectFX`s are drawn, `0x62E410`, and swapped in at the frame's end, `0x62FF60`).
   The rectangles under the cursor are sorted into four classes by the object's query 1 (its virtual `+0x24`): 0 a living creature hostile to the local player (`cCreature`, `0x55D3F2`, by `0x549000`), 2 an item (`cItemBase`, `0x5C70C0` at `0x5C70E0`) and every entry whose id has bit 31, and 3 the rest (`cObject3D`'s default `0x450930`: peaceful and dead creatures, chests, doors).
   Category 15 specials (`cSpecial3D`, including signposts 4993–4999) inherit `cItemBase::0x5C70C0` and likewise answer 2.
   The first non-empty class in the order 0, 1, 2, 3 (table `0x95F934`), or 2, 1, 0, 3 while Alt is held (`0x95F944`), wins, and within it the rectangle whose centre is nearest the cursor; more than 1,000 rectangles pick nothing.
   A rectangle holds the cursor with its edges included; the centre is the corner plus half the size (integer), and the distance is squared.
   The nearest is taken only where the squared distance is below 9,999, so an object whose centre lies 100 pixels or more from the cursor is not picked and the next class is not tried.
   The id excluded by the call is 0 for the cursor (`0x611F64`), so the hero's own rectangle is picked as any other's (**seen**: docs/re/evidence/cursor.md, "Creature pick rectangles at 50,40").
   With nothing picked and Alt held, the labels' rectangles (the entries' second ones) are tried (`0x6270A0`), and the last in the list under the cursor names what is picked — an item, a creature or a container — so the labels Alt shows (`cWorldView_drawOverheadLabels`, `0x627180`) can be clicked.
   **A creature's rectangle** (`0x44CF20`): a living creature of category 2, 3 or `0x20` with `+0xB0` bit 2 clear (or dummy 1249) takes the box `x ± w` across and `y + h/6 − c` to `y − h − c` along the ground at its height (`+0x7C` to `+0x84`), where `0x428850` gives its type's `w`, `h` and `c` (20, 170 and 0 for most).
   Its two corners project to the screen via the device's view and projection (`0x623B60`), which hold rows `(1, 0, 0)`, `(0, −0.447, −0.894)` and `(0, 0.894, −0.447)` and 534 by 400 projection units at zoom 1, giving `1,024/534` pixels per unit across and `0.447·768/400` pixels upright per unit of ground depth.
   The rectangle thus stands about the creature's feet, `1.918·w` to each side, from `0.859·(h + c)` above them to `0.859·(h/6 − c)` below.
   Each side shorter than 35 is widened to 35 about its middle (`0x44D3BB`), and a ridden horse (`+0x14` bit `0x80`) halves both sides about its middle (`0x44D3FF`).
   At zoom 2 the projection's units double and every side halves down to the minimum of 35.
   So the big demon's head, 200 pixels above its rectangle's middle, picks nothing, and a small creature is picked within 35 pixels of its feet (**seen**: docs/re/evidence/cursor.md, "Creature pick rectangles at 50,40").
5. A picked id with bit 31 (`0x611FB8` → `0x612CBC`): **the hand** (`mouse_action.tga`) at once, without writing `cMouse +0x6C`, drawing `+0x10` text or testing `+0x18` (**seen**, docs/re/evidence/cursor.md, "Boxed mouse event shows hand without text").
   These are the scripts' mouse events with a box, which the world view lays into the pick list at their statics' points (`0x62CF20`, docs/re/containers.md, "The mouse events").
6. An object: its id goes to `cMouse +0x6C`, then:
   - **A horse** (its creature record's `+0x04` is 4, `0x4266F0`) that the hero does not take for a foe (`0x548F60`): "The horses' looks" below, without testing the hero's floor (`0x61200D`; **seen**, docs/re/evidence/cursor.md, "Floor-2+ creature gate and mounted hero lookup").
   - **A creature** (category 2, 3 or `0x20`, `0x426610`, including hostile horses and corpses), whose id is stored for step 8's glow (`0x61227F`) before testing the raw unsigned floor byte `+0x24` (`0x612289`–`0x612293`).
     It proceeds only where `hero.+0x24 < 2 || hero.+0x24 == target.+0x24`, else it jumps to step 8 with the default cursor (**seen**, docs/re/evidence/cursor.md, "Floor-2+ creature gate and mounted hero lookup").
     A defensive check (`0x612299`–`0x6122DC`) substitutes the rider (`+0x1EC`) if the local hero object is a horse (`0x4266F0`), though `0x603E30` always returns the local hero from `sdk_CTX + 0x14` even while mounted (**seen**, docs/re/evidence/cursor.md, "Floor-2+ creature gate and mounted hero lookup").
     - In a network game (`0x182EBEC`) with Shift held over another player's hero (`+0x200` bit `0x40`) hostile neither way (`0x548FB0`): the hover's highlight alone.
     - **A living foe** (the hero takes it for one, `0x548F60`: AI state not 9, action not 6, health not 0, sides hostile; and alive, `0x549080`): a horse whose rider (`+0x1EC`) is not the hero gives way to its rider.
       The enemy's panel goes to the interface (`0x75C760`) while `Settings.cfg`'s `SHOW_ENEMYINFO` is on (`0x81CDD0`; "The foe's panel" below).
       Its ground health-ring timer `+0x20C` is raised to at least `1.0` s (docs/re/fight.md, "The health rings"), and it takes the hover's highlight.
       The look then follows the hero's weapons in its two hands (`+0x1D4`, `+0x1D8`):
       a weapon of kind 13 or 14 (`Weapon.pak +0x1E`; 13 pistols, 14 muskets, docs/02 §6.2) in either hand (`0x54A340`, `0x428000`) shows **`MOUSE_GUN.TGA`** (a pistol);
       else a weapon of kind 7, 12, 13 or 14 (bows and crossbows) in either hand (`0x54A2A0`), with the hero not in the Vampiress's night form (`+0x14` bit `0x2000`), shows **`MOUSE_ATTACKA.TGA`** (a bow);
       else **`MOUSE_ATTACK.TGA`** (a sword).
       `MOUSE_MAGIC.TGA` is looked up while the engine's art of the right button (`+0x5A`) is below 14, but its handle is dropped (`0x6125BA` to `0x6125C6`): it never shows (**seen**: docs/re/evidence/cursor.md, "Cursor glow with Seraphim's 1071").
       Neither `0x611E70` nor right-click art aiming (`0x52FE40`, `0x51D840` case 1) checks `0x549920` on a living foe, so a living hostile with a dialogue still takes the foe cursor, panel, highlight and art glow even though a left click enters talk (`0x53A170`, docs/re/netscript.md, "The talk's start").
     - **Any other creature** (peaceful, dead, or no hero), by its `+0x200`, with no highlight: bit `0x2000` (merchants) **`MOUSE_TRADER.TGA`** (a bag of money); `0x4000` (combat masters) **`MOUSE_COMBO.TGA`**; `0x1000` (smiths) **`MOUSE_BLACKSMITH.TGA`** (a hammer); `0x4000000` (horse trader, `CreateNPC`'s `0x64`) **`MOUSE_HORSETRADER.TGA`**.
       Else **`MOUSE_DIALOG04.TGA`** (a speech bubble) where `0x549920` answers above 0, the creature is in no talk (`+0x200` bit `0x10`), has no `+0x1F4` bit `0x40000` and its id is above 16 (no player's hero); else the default.
       `0x549920` answers the creature's dialogue (`+0x245`) where it has one.
       For a townsperson without one (sides 3, 7, 8, 12, 14 and 15, a mode of `0x1006DCF8`, alive, hostile neither way), it answers the scripts' table dialogue by region and type (`0xAB44E8`), or in regions 50 to 69 of its sector (`0x602290`, region of its area by `0x95CBFC`) a generic line (`NPCUWR_*`, `0xD431`; docs/re/netscript.md, "Dialogues").
   - **An item that can be picked up** (`0x427920`: categories 5 to 9, 13 to 25, 28, 29 and 33, the type's word without bit 22): **the hand** shows, and on draw the item's name appears 24 pixels right and 16 down of the cursor.
     The label uses query 2 (`cItemBase`'s `0x5C70C0`, `0x5C13C0`) in font 1 (`0x649BE0(1)`), in its name's colour as the tooltip's first line (**seen**: docs/re/evidence/cursor.md, "Ground item name label colour and width").
     An item that is a `cObject3D` (`0x612728`) goes by `0x44A250`: the text of its key (`+0x3C`), set by a script's text name or the item maker's name (docs/re/items.md, "The made item's name"), else its type's name (`items.pak`'s key at `+0x20`, `0x428830`), in the colour of its query 2 (`cItemBase`'s `0x5C70C0` → `0x5C13C0`).
     Any other object goes by its type's name, white, or red for an object with `+0x14` bit `0x20`.
     No item takes bit `0x20` of `+0x14`: the only store setting it is `DelNPC` (55, `0x497F80` at `0x4981F2`), which marks a creature in an art's action (`+0xFC` 10) vanishing as it stops it instead of destroying it (docs/re/netscript.md, "`SetGroupState`, `DelNPC`, `SetOnKill` and `SetOnCollect`").
     A creature never reaches this branch, so the red name never shows.
     The scripts' field reader keys a name with the prefix `res:` alone (`0x4737CA`): the text's key for a name, the number for digits, and 0 for any other name.
     `CreateObj`'s object keeps its first `0x01`'s key, so an item laid with a `res:` name goes by that name's text (empty where the texts lack it, `0x672C90`), and one with another name (`NON_UNIQUE` among them) goes by its type's name.
   - **An object of a type whose first byte has bit 5** (`0x4263C0`; `items.pak` kind 34, `.grn` objects: chests, barrels, doors, shrines, signposts 4993–4999): **the hand** and the hover's highlight, but not for a chest (category 4, `0x428440`) whose object has `+0x14` bit `0x4000`, emptied (docs/re/containers.md; a town stash's too while its window shows).
     Signposts 4993–4999 set both bit 5 and bit 22 of `dw0` (`0x08400122`), so `0x427920` skips the pickable-item branch and they show the hand and hover highlight with no hover name label (**seen**: docs/re/evidence/items.md, "Bounty board 4998 hover and click beside Richford").
   - Any other object: the default.
7. Nothing picked: the cell of step 2's point on the ground's plane at height 0 (`0x6224E0`), on the hero's layer (`0x634C50` with `0x449930`), taking the hero's floor byte (`+0x24`) as the point's floor:
   - A cell with `+0x1E` bit `0x80`, the mark of a scripts' mouse event's cell (set by `0x4AB160` and the records — a hidden stash of `MachVersteck` or a `MouseEvent` record, docs/re/containers.md, "The mark of an event's cell"), is looked up by cell and hero floor in the script manager's table (`0xAACF80`, `0x4A6770`, records of `0x58` bytes at `0xAB45B8`), skipping events with a box.
     On the draw pass (`0x612973`–`0x612A6C`, gated at `0x6129B1`), its text (`+0x10`) is measured in interface font 3 (`0x649BE0(3)`, width `w` via `0x650F70`, height `h` of `'A'` = 25 px via `0x651780`).
     An untextured alpha-blended `0x7F7F7F7F` quad (`0x612A4E` → `0x646580`) is drawn from `(cx + 38, cy − 2)` to `(cx + 42 + w, cy + h + 2)`, followed by the text at `(cx + 40, cy)` in white (`0xFFFFFFFF`, `flags = 0`, no wrapping or screen clamping; `0x612A6C` → `0x64E9C0`; **seen**, docs/re/evidence/cursor.md, "Unboxed mouse-event label geometry and alpha quad").
     Where its function's name (`+0x18`, a string in the entry; docs/re/containers.md, "The mouse events") is not empty, it also shows **the hand** (`0x612A6F`–`0x612A88`).
     An event on a floor therefore shows only to a hero on that floor, and one on the ground only to a hero on the ground, each over its cell's rhombus at height 0 (**seen**: docs/re/evidence/containers.md, "Cursor hand edges on sloped ground and upper floors").
     `TRIGGER_INSERT_MOUSEOVER` is the network packet that carries an event, not a name of the mark (docs/re/containers.md, "The mark of an event's cell").
   - Else the walkable cell under the cursor (`0x616AD0`, docs/re/movement.md) of low nibble 3 (a teleport) or 5 to 8 (stairs), or one held in the map `0xAB4498` (`bin/treppe.bin`): **the hand** (**seen**: docs/re/evidence/cursor.md, "Dark Elf cave mouth treppe.bin cursor").
   - Else the default.
8. **The glow**, whatever was chosen: the engine's art of the right button (`+0x5A`, `0x51D830`) and its launch type (a spell's record `0x4D2310 +0x3C`, a weapon art's `0x4D1AF0 +0x4C`).
   In a network game (`0x182EBEC`), `cUI_Manager::0x75B360` queries `cUI_NetPortrait::0x6D90E0` (`+0xCC`, omitted from `0x75AA90`) for a hovered party member's portrait and, if any, uses that creature's id and coordinates (`+0x18..+0x24`) as the target (`0x612D41`).
   In single player `0x75B360` always returns 0, never reading `+0x9C` (`cUI_Mercenary`), so the target is the cell under the cursor and the creature picked (`0x61227F`).
   Where the art is ready (`0x580DF0` on the hero's stats `+0x3A8`), `0x51D840` with the target and the launch type sets the glow (**seen**: docs/re/evidence/cursor.md, "Cursor glow with Seraphim's 1071").

### The horses' looks

For a horse that the hero does not take for a foe, its owner is the creature of id `+0x570` (**seen**: docs/re/evidence/cursor.md, "Unowned horse cursor for Seraphim and Dwarf"):

- It may be ridden (`0x4267D0`) unless the hero is the Dwarf (type 8), where the hero's skill 22, riding (`0x582450`; docs/re/horses.md, "The price and the horse data"), reaches what the horse's query `0xD` asks and the horse's `+0x1F4` has none of the bits `0xF0`.
- Where the owner is none or no player's hero (`0x426650`) and the horse is alive (its query 5, `0x549080`), its description (`0x55C9F0`: class, price, level, pace, trample values, health bonus, resistances and riding needed, docs/re/horses.md) is shown via `0x75B390` in style `0x20B` (`0x61212B`–`0x612165`).
- The description's panel is borderless, top-left at `(⌊pick_rect.x + 0.75 · pick_rect.w⌋, pick_rect.y − 32)` (`0.75` at `0x89090C`), where `pick_rect` is the horse's screen pick rectangle from `0x626C50`, kept 16 pixels within the screen (docs/re/interface.md, "The tooltip (`cUI_Tooltip`)"; **seen**, docs/re/evidence/cursor.md, "Horse description anchored to pick rectangle").
  Because the anchor uses `pick_rect` rather than `cMouse`, the panel stays fixed as the cursor moves across the horse's pick box; on an Alt-label pick (`0x6270A0`, leaving the zeroed out-rectangle untouched), `(0, −32)` clamps to `(16, 16)`.
- Not to be ridden: **`MOUSE_STEALHORSEFAIL.TGA`** where it has an owner and that owner is no horse trader (`+0x200` bit `0x4000000` clear) in a single-player game, else **`MOUSE_CANTRIDE.TGA`**.
- To be ridden: the horse trader's horse shows **`MOUSE_HORSETRADER.TGA`**; another's horse (an owner other than the local player) shows **`MOUSE_STEALHORSE.TGA`**.
  A horse of no owner or the hero's own shows **`MOUSE_RIDE.TGA`** where its query 5 is not 0, but while the hero rides (`0x54FC20`: `+0x14` bit 2 and a mount) only with Shift held; else the default.
  In a stable, only the last horse keeps its link to the trader (docs/re/horses.md, "The stables and the horse traders"), so the stable's other horses have no owner and show **`MOUSE_RIDE.TGA`**.
  A Dwarf check for `MOUSE_CANTRIDE.TGA` (`0x6121DF`) sits inside this branch and is unreachable because `0x4267D0` already sends the Dwarf to the branch above.
- A slain horse still enters the horse branch while its corpse lasts, because only the description (`0x6120CA`) and `MOUSE_RIDE.TGA` (`0x612234`) test query 5.
  It shows no description and `MOUSE_MAIN.TGA` when unowned and ridable, but still shows `MOUSE_CANTRIDE.TGA`, `MOUSE_STEALHORSEFAIL.TGA`, `MOUSE_HORSETRADER.TGA` or `MOUSE_STEALHORSE.TGA` in the other arms (`0x612189`–`0x6121F8`; **seen**, docs/re/evidence/cursor.md, "Dead horse cursor for Seraphim and Dwarf").
- A horse that the hero takes for a foe is a creature as any other.

### The stargates (`FX_STARGATE`, `FX_STARGATE_UW`)

- **Picking (`0x5B6680`, `0x5A61A0`).**
  `cObjectFX::0x5B6680` returns 1 only for types `802` (`FX_STARGATE`) and `1180` (`FX_STARGATE_UW`) and 0 for every other FX type.
  It projects `(+0x1C, +0x20, 0)` through `0x622620` to isometric `(sx, sy)` and builds `x = floor(floor(sx − 50) · zoom)`, `y = floor(floor(sy − 200) · zoom)`, and unscaled `w = 100`, `h = 200`.
  Callers `0x62FCD3` and `0x631936` pass view zoom `+0xB60`, add `(512 − view_x, 384 − view_y)`, and append to `[view + 0x96B30]`.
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

All are 64 × 64 RGBA in `texture.pak`, the picture in the top left with its point at `(0, 0)`, except for the map's.

| Texture | Picture | Shown |
|---|---|---|
| `MOUSE_MAIN` | the ornate arrow, its tip at (0, 0), within 32 × 32 | the default, the menus |
| `mouse_action` | an open hand, the fingertips at the top left | the items, the chests, the doors, the other objects of kind 34, the teleports, the stairs, the scripts' spots |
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
`GUI_SPELL_MOUSE.TGA` is no cursor but the icon of the changeling's mouse form (docs/re/arts.md, effect 36).
`MOUSE_TRADER`, `MOUSE_BLACKSMITH`, `MOUSE_COMBO` and `mouse_horsetrader` are also the world map's icons of those creatures (`0x6C8A40`, `0x6CCBD0`).

## The point, the size, the tint and the buttons

- **The point** is the texture's top-left pixel for every look of the world and for `MOUSE_MAIN` (pushed with offset `0, 0`; `0x6548A0` draws the quad from the cursor plus the offset; **seen**: docs/re/evidence/cursor.md, "Chooser looks in Seraphim's new game").
  The map's cursors carry offsets (`cUI_Megamap`, `0x6C7540`) so that each arrow's point is the cursor (**seen**: docs/re/evidence/cursor.md, "World map edge arrow tip alignment"): `DIRNW` `(0, 0)`, `DIRN` `(−16, 0)`, `DIRNE` `(−32, 0)`, `DIRW` `(0, −16)`, `DIRE` `(−40, −16)`, `DIRSW` `(0, −32)`, `DIRS` `(−16, −40)`, `DIRSE` `(−32, −32)`, `PUSHPIN` `(−16, −16)`.
- **The size**: a quad of 64 × 64 at 1:1 on the 1024 × 768 screen (`cMouse_renderCursor` passes 64, 64), the pictures in its top-left 32 × 32 or less.
- **No animation**: the chooser and the drawing read no clock, and every look is one texture.
- **No tint** (`0xFFFFFFFF`) except for the glow: with the entry's bit 0 set (the right-button art ready and admitting the target, nothing carried), the picture is drawn 49 times more at offsets `−6` to `+6` by 2 on both axes, white at alpha `8/255` and added (destination blend `ONE`, `0x643470` state `0x10`).
  This gives a soft white halo of about 6 pixels (**seen**: docs/re/evidence/cursor.md, "Cursor glow with Seraphim's 1071").
  Bit 0 is set by `0x612DE3` from the hero's selected art (`+0x5A`), a weapon art's or spell's record, when the hero may make it now (`0x580DF0`) and its launch type admits what lies under the cursor (`0x51D840`, docs/re/arts.md); the cursor push (`0x655450`) takes it.
- **The buttons**: the chooser reads none (**seen**: docs/re/evidence/cursor.md, "Chooser looks in Seraphim's new game").
  Shift matters only for a horse while riding and for another player's hero; Alt changes the pick order (items first) and shows overhead labels.
- **The hover's highlight**: a foe, a ridden foe's horse and an object of the hand take `+0x14` bit `0x20000000`, which the world's drawing reads (`0x62FE03`); peaceful creatures and items take none.
  As the drawing lights a model (`0x62FDE9`, `0x631C24`), it gives its light (`0x642FD0`, `SetLight`) an ambient share of the light's colour: `0.8`, or `0.3` for a type whose `items.pak` byte `+0x2E` is 3 (including the heroes; **seen**: docs/re/evidence/cursor.md, "Hover highlight pulse and ambient share").
  For a model with bit `0x20000000`, the ambient share is `|0.8 − (t mod 400)·0.004| + 0.2` at the timer's milliseconds `t`, cycling from `1.0` down to `0.2` and back every `0.4` s.
  With the diffuse term held at 1, the side away from the light pulses the most (**seen**: docs/re/evidence/cursor.md, "Hover highlight pulse and ambient share").
- **The world map**: outside pin mode and off the buttons' bar, `cUI_Megamap`'s render (`0x6CA0C4`) and `0x6C7920` push the arrow of the screen edge the cursor touches (`x` at 0 or 1023, `y` at 0 or 767, corners the diagonals) and scroll the map that way (**seen**: docs/re/evidence/cursor.md, "Chooser looks in Seraphim's new game" and "World map edge arrow tip alignment").
  A mouse button held (dragging the map) leaves the cursor as it was (`0x655930`).
  Its pin button (`0x6C8140`) pushes `MOUSE_PUSHPIN` until a marker is placed (**seen**: docs/re/evidence/cursor.md, "Chooser looks in Seraphim's new game").

## The foe's panel

Over a living foe, `cEngine_updateWorldCursor` fills a record of 13 words and hands it to the interface's manager (`0x75C760`, its `+0xDC`), which draws it (`0x75C310`) while its time `+0x108` is above 0 (**seen**: docs/re/evidence/cursor.md, "Foe panel frames for goblin warrior, champion and boss"):

- the name: the creature's key's text, else its type's, the string of its number (`sdk_REFKEY`, `0x44A1C0`: the goblin warrior's `"76"`);
- its level on bronze's scale (`0x5522D0`);
- its rank, property `0x1C`: 1 a champion, 2 a boss;
- its class, `Creature.pak +0x04` of its type (`0x43ADC0`);
- each kind's damage (`0x564470`, not drawn) and resistance (`0x564740`, below);
- the time, `0.1` s, refreshed every frame over the foe and counted down on draw, so the panel stays `0.1` s past the cursor's leaving;
- its health share, its health over its most plus 1.

The drawing, on the original's 1024 × 768 screen:

- The text is `[level] name - class`, or `[level] name` for a class of no name, in the interface's font 1 (`AntiquaSSK`), white, a champion's light blue `0x87CEFA`, a boss's yellow `0xF2FA6C`.
  A class's name comes from `0x43D0E0(c)`, which for `c < 16` reads the `+0x24` `text_id` field (`0x8EB79C + 0x28·c`) of entry `c` in the 17-entry creatures' classes table `{u32 index, char name[32], u32 text_id}` starting at `0x8EB778`.
  Classes 1 to 13 map to texts 1184, 1187, 1178, 1196, 1180, 1179, 1185, 1186, 1182, 1181, 1188, 1189 and 1183 (`CL_HERO` through `CL_ALLENEMY`), while classes 0, 14 and 15 hold 0.
- The text's room `w` is its width plus 2, a half wider (`×1.5`, truncated) where narrower than 100 or for class 10.
  With `n` kinds having an icon, the panel is `16n + w` wide and its left is `x0 = 512 − (16n + w)/2`.
- Its ground is black at `159/255` from `(x0 − 2, 620)` to `(panel right + 2, 646)`.
  The health bar runs from `(x0, 620)`, `w` times the health share wide, to 644, shaded from `(64, 16, 16)` at its left to `(64 + 119f, 16 + 69f, 16 + 69f)` at its right for share `f`.
  The text stands over it from `x0`, with its letters' tops at 625.
- The resistance icons follow the text's room from `x0 + w + 2`, using interface images 209 to 212 (physical, fire, magic, poison; `gui_main_06`'s 17 × 16 at y 204, table `0x9EC5CC`), stepped by their width minus 2, at y 624, white at alpha `⌊255 · r / strongest⌋` (`0x564740`); a kind with no resistance has no icon.
  The resistances are the stats' four times their multipliers, and the strongest is found from the first on, a stronger one taken half a point stronger (`0x563F20`): the goblin warrior's `9.41`, `9.12`, `0` and `1.66` give `255`, `247`, none and `44`.
- Grey 1-pixel lines at `111/255`: horizontally at 619 and 645 from `x0 − 1` to `panel right + 1`, and vertically at `x0 − 1`, after the text's room and at the panel's right.
- Nothing is drawn while the inventory (manager's `+0x84`) or `cUI_NetworkInfo` (`+0xC8`, docs/re/window.md) shows.
