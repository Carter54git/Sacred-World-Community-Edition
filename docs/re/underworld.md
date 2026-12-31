# The Underworld campaign's start and its heroes

Status: **confirmed** by code in GOG `Sacred.exe` 2.28 unless marked otherwise; texts are named by their keys.
The choice of the hero's screen itself is in docs/re/menus.md, "The choice of the hero"; the heroes' file format in docs/02-data-formats.md §9.
Implemented in `opensacred-convert` (`heroes`), `opensacred-data` (`heroes`), `opensacred-formats` (`amh`), `opensacred-game` (`choice`, `exports`, `forms`, `game`, `npcs`, `npcs/placing`, `pause`, `saves`, `scripts`, `shipped_heroes`) and `opensacred-rules` (`explored`, `quests/eval`) (generated from the code's citations of this note).

## The heroes of `save/hero*.pax`

### The eight slots

- The choice's screen (`cUI_Character`, one object for both campaigns) reads eight slots, `SAVE\HERO%.2d.PAX` for 0 to 7 (`0x70C4A0`, format `%s%s%.2d.%s` at `0x9E357C`), each through the hero loader in summary mode (`0x61D0F0` without a whole load) (**confirmed**).
  It puts each hero found on its pedestal (`0x70C7E0`), clears the others (`0x6F4E20`), and returns how many it found (**confirmed**).
- A fresh GOG installation ships only `save/hero06.pax` (Dwarf) and `save/hero07.pax` (Daemon) as Underworld heroes (**confirmed** on the files).
- A pedestal keeps the file's 556-byte summary, section `0xC3` (`0x6F4E60` copies `0x8B` words to `+0x2FC`): its first word is the level, and its second is the class, the hero's creature type (1 Seraphim, 2 Gladiator, 3 Battle Mage, 4 Dark Elf, 5 Wood Elf, 6 Vampiress, 8 Dwarf, 9 Daemon) (**confirmed**).
- Each pedestal is labelled with the hero's name and level, or `UI_SAVE_EMPTY` when free (**seen**, docs/re/evidence/underworld.md, "Export, delete and Underworld choice on pedestals"; below, "The pedestals").
  All eight pedestal slots 0 to 7 map to the pedestal windows tabled in docs/re/menus.md, "The choice's controls" (**confirmed**).
  Slot 0 is the front left pedestal, slot 1 the one behind it, slot 6 the middle right (the shipped Dwarf's), and slot 7 the front right (the shipped Daemon's) (**seen**, docs/re/evidence/underworld.md, "Export, delete and Underworld choice on pedestals").

### The pedestals

- A saved hero stands on the pedestal of its slot at the place and turn of the figures' table's entry of that index (`0x70C7E0` passes `0x9E326C + 0x50 · slot`, the entry's `+0x24`…`+0x30`, docs/re/equipment.md, "The choice of the hero's figures") (**confirmed**).
  Slot 0 therefore stands where the Ancaria campaign's Gladiator does, and slots 6 and 7 stand where its Dark Elf and Vampiress do (**seen**, docs/re/evidence/underworld.md, "Export, delete and Underworld choice on pedestals").
- Its figure wears the items of its summary's equipment (docs/02 §9), and its class's default in slot 0 or 2 where that is empty (`0x6F4E60`, `0x426580`) (**confirmed**).
  It stands dark until the cursor is in its table entry's window or it is chosen, as the Ancaria campaign's figures do (**seen**, docs/re/evidence/underworld.md, "Export, delete and Underworld choice on pedestals").
- A free pedestal's word (`UI_SAVE_EMPTY`, `0x6F15A0` at `0x6F1691`–`0x6F16C8`) draws in font 3 (`AntiquaSSK 16`, 27 px glyph cell) with `flags = 1` (horizontally centred, top-aligned without bit `0x80` in `0x64E9C0`) into `(window_x, window_y + window_h / 2, window_w, window_h)`.
  That puts its glyph cell's top at the window's vertical middle and its visible midline about 17 pixels below it (**confirmed**; **seen**, docs/re/evidence/underworld.md, "Underworld choice free labels and erase tooltip").
  It draws white, and `0xFFFFFF80` while the cursor is in the window or the pedestal is chosen (**confirmed**; **seen**: a deleted hero's pedestal stays chosen and yellow, docs/re/evidence/underworld.md, "Export, delete and Underworld choice on pedestals").
- A saved hero's label (`0x6F15A0`) is a box as wide as its window, from two lines above the window's foot to 5 pixels below it, black at alpha `0x9F`, or `0x7F000068` (dark blue) while the hero is chosen (**confirmed**).
  Inside it, in font 2 (Carolingia 12) at 19 pixels per line (the font's height of `A`), the first line centres the hero's name, and the second centres `"%s: %d "` of `1070`'s word ("Level") and the level followed by an inline image (`\gFFFFFFFF%08x`) for the highest difficulty won.
  The medal uses interface images 414 to 418 of `GUI_main_icons.TGA` (bronze through niobium, 16 × 16 at (137, 18) and 17 apart), taking bronze's for a hero that won nothing and none past niobium's.
  Both lines draw in the class's colour (`0x43C250`: Dwarf `0x00FFFF`, Daemon `0xFF6C00`, Seraphim `0x87CEFA`).
  A third line, `UI_DIFFICULTY_HARDCORE` in red, follows for a hardcore hero (the summary's byte `0xF3`) whenever the pedestal's own `cUI_NetGranny +0x53D` is non-zero (`0x6F15A0`); in a network game the level line has no medal.
  `cUI_NetGranny`'s constructor (`0x6F0A30`) clears `+0x53D`, and `cUI_Character`'s layout (`0x710270` at `0x7114D6`–`0x711530`) unconditionally sets it to 1 on all eight pedestals (**confirmed**).

### When the original writes one

- **Export**, the menu over a game's item (`0x6BBBD0` posts the window `UI_CHARACTER`), opens the choice's screen in its export mode (**confirmed**).
  Its show (`0x70E8A0`) normalizes its previous mode (`1 → 0`, `7 → 0`, `2 → 4`), then sets mode `5` while a game runs (`0xAD6EF8` not 0), else mode `7` in a single player's Underworld campaign (`0x182EBEC` 0 and `0x182EE48` 1), else keeps the normalized mode (`0`, the classes, in single-player Ancaria, or `4` in network play) (**confirmed**).
  The export screen shows the pedestals with the saved heroes and the free ones, a title naming local export, Back, and Export (`UI_EXPORT`, on Start Game's button `+0x398`), greyed until a pedestal is chosen; any pedestal may be chosen (**seen**, docs/re/evidence/underworld.md, "Export, delete and Underworld choice on pedestals").
  The title is `UI_CHAR_EXPORT_LOKAL` (`0x70F450` in modes 5 and 6), where the Underworld campaign's level title stands, in `0xFFFFFF80` (**confirmed**).
  A chosen pedestal shows neither the name field nor the difficulty bar, and its water has no reflection; the figures idle on, and a free pedestal's word chooses it as its window does (**seen**, docs/re/evidence/underworld.md, "Export, delete and Underworld choice on pedestals").
  The menu over the game is hidden under it, and the game's time goes on: the clock runs and the game's timer stays unpaused (**seen**, docs/re/evidence/menus.md, "The export's choice: the clock, Back and Esc").
- Export (`0x70EC50` in mode 5) on a free pedestal runs action 6 (`0x70E502`): it formats `Save\Hero%.2d.pax` (`0x95E4D4`) with the slot, writes the hero there (`0x61CD00`) and shows mode 5 again with the new hero on its pedestal (**confirmed**; **seen**, docs/re/evidence/underworld.md, "Export, delete and Underworld choice on pedestals").
  The file holds the shipped heroes' eight sections (`0xC7`, `0xCA`, `0xCB`, `0xC8`, `0xC3`, `0xC4`, `0xCD` of 822,824 bytes, `0xCE`) (**confirmed**).
  Its filename is written in mixed case (`Hero00.pax`), where the shipped files are lowercase (`hero06.pax`) (**seen**, docs/re/evidence/underworld.md, "Export, delete and Underworld choice on pedestals").
  `0x604690` returns 0 without serializing the hero while `+0x14` bit `0x10` is set (`0x6047A2`–`0x6047DF`, check at `0x6047A8`) or while `query(0x26, 0)` (`cCreature +0x200` bit `0x10`, `0x55D260`) is non-zero (`0x6047E4`–`0x604806`, check at `0x6047EE`) (**confirmed**).
  Neither `cUI_EscMenu` (`0x6BB6C0`), `cUI_Character::show` (`0x70E8A0`), nor `cUI_Character` action 6 (`0x70D6E0`) tests `+0x200` bit `0x10` (**confirmed**).
  Hiding `cUI_EscMenu` calls `cTimer::setPause(0)` (`0x6BBA3A`) while `0x70E8A0` only disables 3D world rendering via engine event `0x18` (`0x619798`, `0x642F60`) (**confirmed**).
  The world therefore runs unpaused behind mode 5, so an ongoing mount clip or combat art keeps bit `0x10` set into Export (**confirmed**; **seen**, docs/re/evidence/underworld.md, "Single-player Export while mounting refuses silently").
  When `0x604690` returns 0, `0x61CD00` skips opening or creating the file (`0x65B270`) and returns 0, leaving an empty slot absent and a taken slot untouched on disk even after `UI_MSG_OVERWRITE_CHAR` is confirmed (**confirmed**; **seen**, docs/re/evidence/underworld.md, "Single-player Export while mounting refuses silently").
  `0x70E502` ignores `0x61CD00`'s return value and immediately calls `0x70CD50(5)` to reload the pedestals in mode 5, showing no dialog or message (**confirmed**; **seen**, docs/re/evidence/underworld.md, "Single-player Export while mounting refuses silently").
  It never reads `cMouse` (`0x655550`), so any item held on `cMouse +0x68` is omitted from the file and stays on the cursor in the running game (**confirmed**).
  It writes a Vampiress in night form verbatim (type 7 and night stats) without reverting her (**confirmed**).
- On a taken pedestal action 9 (`0x70D71E`) sets mode 6, the question `UI_MSG_OVERWRITE_CHAR` with OK and Cancel; OK (answer 2, `0x70EE60`) runs action 6, and Cancel returns to the previous mode (`+0x394`), writing nothing (**confirmed**; **seen**, docs/re/evidence/underworld.md, "Export, delete and Underworld choice on pedestals").
- Back in mode 5 hides the choice alone (`0x70D6E0`'s action 0, `0x7325C0`), so that the game goes on with no window over it, before a write or after one (**confirmed**; **seen**, docs/re/evidence/menus.md, "The export's choice: the clock, Back and Esc").
- Esc brings the menu over the game back, pausing the game's time again (**seen**, docs/re/evidence/menus.md, "The export's choice: the clock, Back and Esc").
- No other path of a single player's game writes a hero file: the writer `0x61CD00` has two callers, export action 6 and `0x7F38E0`, which runs only in a network game (`0x182EBEC`) and writes the network hero into its profile slot (**confirmed**).
  The end of a campaign therefore exports nothing: `UI_CHARACTER` is posted only by the main menu's two campaigns (`0x713670`), the menu over a game, and the screen's own Back (`0x70D6E0`), and no script record opens it (**confirmed**).
- The cheat console's `loadplayer [N]` (`0x614230`, outside a network game) recreates object 2 and loads `Save\Hero%.2d.pax` for `N`, or 6 when `N` is omitted (**confirmed**).

### Import and Delete

- The Underworld choice has no Import: mode 7 relabels the choice's second button (`+0x3A0`) to `UI_NET_PLAYER_NEW` (`0x70D25C`), and clicking it does nothing while the campaign (`0x182EE48`) is the Underworld's (`0x70F0DE`) (**confirmed**; **seen**: no such button shows, docs/re/evidence/underworld.md, "Export, delete and Underworld choice on pedestals").
- **Import** belongs to the Ancaria campaign: its button (`UI_IMPORT`) is enabled only while `save/` holds a hero (`0x70CEF6`, from `0x70C4A0`'s count) (**confirmed**).
  Clicking it switches the choice to mode 7, showing saved heroes on the pedestals with the button relabelled to return to the classes (**confirmed**; **seen**, docs/re/evidence/underworld.md, "Export, delete and Underworld choice on pedestals").
  There any saved hero of any level may be chosen, and Start Game runs the same `IMPORT_DO` as in the Underworld campaign (**confirmed**); Back from mode 7 returns to the classes (**seen**, docs/re/evidence/underworld.md, "Export, delete and Underworld choice on pedestals").
  Back keeps the pedestal chosen among the saved heroes (`0x70CD50(0)` at `0x70D7C7`), leaving the class on that slot lit as chosen in mode 0 (docs/re/menus.md, "The choice of the hero") (**confirmed**).
  In that state the lit figure shows no hover description, the difficulty box keeps flag 1 set without drawing, and Start Game stays greyed and inert until a figure is clicked (**seen**, docs/re/evidence/menus.md, "The import's Back: the figure left lit and Start Game inert").
  An imported hero's Ancaria game starts as a new game of the Ancaria campaign on the chosen difficulty, with the first window, the tutorial's first tip, and the class's start cell (**seen**, docs/re/evidence/menus.md, "An exported hero's wins and its import on niobium and on gold").
- **Delete**: the erase button (`+0x3B4`, interface image 129, a 16 × 16 red cross at the name field's right end) shows in modes 4 and 7 while a pedestal is chosen (`0x70CA30`) (**confirmed**).
  Clicking it asks `UI_CHAR_ERASE_CONFIRM` with OK and Cancel (`0x70EE60`), and OK (`0x720FDC`) calls `0x7F0CB0` with slot + 1 to format `Save\Hero%02d.pax`, clear its attributes to normal, delete the file, and post the profile event that refills the pedestals (**confirmed**).
  In a network game with a server, the server is asked instead (**confirmed**).
- The erase button (`+0x3B4`) stands at (680, 578), 16 × 16, 168 right of the middle of the panel's framed box (320, 583, 384 × 128) and 5 above its top (`0x710270` at `0x711170`–`0x7111D1`), with tooltip key `UI_CHAR_ERASE_TOOLTIP` stored at `+0x20` by `0x7327A0` (`0x7111AB`) (**confirmed**).
  While the erase button is visible (`flags & 1`), `cUI_Control2::render` (`0x731F60`) timestamps hover start at `+0x74`, and `0x7327B0` fires once the pointer has rested over it strictly longer than `1/3` s (`0x9E52AC`, `0x3EAAAAAB`) (**confirmed**).
  `cUI_Character::draw` (`0x70F760` at `0x70FD95`–`0x70FDE2`) then calls `cUI_Manager::showTooltipByKey` (`0x75B430`) at `(712, 546)` (`button.x + 32, button.y - 32`) with style `0x0B` (bordered panel, top-left anchored, clamped 16 px inside `1024 × 768`) and `raise = 1` (**confirmed**; **seen**, docs/re/evidence/underworld.md, "Underworld choice free labels and erase tooltip").
  The hardcore (`+0x3B0`) and rename (`+0x3C0`) buttons use the same `+32, -32` offset and style `0x0B` (`0x70FD04`–`0x70FD90`) (**confirmed**).
- After a deletion the pedestal shows itself free, but the panel keeps the deleted hero's name, its difficulty, and Start Game lit until another pedestal is chosen (**seen**, docs/re/evidence/underworld.md, "Export, delete and Underworld choice on pedestals").

## Start Game in the Underworld campaign

### The choice

- The main menu's Underworld campaign sets `0x182EE48` to 1 (`UI_LABEL_NEWADDON`) and the Ancaria campaign to 0 (`UI_LABEL_NEWGAME`) (`0x7127B7`, `0x7127DE`) (**confirmed**).
  `cEngine::save` writes header `+0x24` as 2 when `0x182EE48` is 0, 3 when 1, else 0 (`0x61A525`–`0x61A54E`), and `cEngine::load` sets `0x182EE48` to 1 for 3 and 0 otherwise (`0x61BA4F`–`0x61BA79`; docs/re/saves.md, "The file") (**confirmed**).
- The screen opens in mode 7 (`0x70E8A0`), its water without a reflection (`UI_CHAR_REF.TGA` draws in modes 0 to 2 alone), with the pedestals filled from `save/` (`0x70C6A0` with 5) (**confirmed**).
- **A hero below level 25 is not chosen**: in mode 7 of a single player's Underworld campaign a pedestal click chooses it only when its level is above 24 (`0x70CA30`, comparing the pedestal's `+0x2FC` word against `0x18`) (**confirmed**).
  Clicking a lower-level hero shows a red level-25 warning title and chooses nothing with Start Game greyed, and clicking a free pedestal does nothing (**seen**, docs/re/evidence/underworld.md, "Export, delete and Underworld choice on pedestals").
  The warning title is `UI_ADDON_MINREQ` (`0x70F450`), drawn while the hovered pedestal (`+0x1D8`, set on hover at `0x70F9E5`) holds a saved hero below level 25 in single-player Underworld mode 7: across the screen's width from row 92, 16 high, centred, in font 3, red (`0xFFFF0000`) (**confirmed**).
  The Ancaria campaign's Import has no such level bound (**confirmed**; **seen**, docs/re/evidence/underworld.md, "Export, delete and Underworld choice on pedestals").
- A chosen hero shows its name in the name field (from the summary), the erase button, and the difficulty bar from bronze up to one past the highest difficulty the hero won (**confirmed**).
  `0x6F4F20` scans the summary's win counts at bytes `0xED` to `0xF2` (pedestal `+0x3E9` to `+0x3EE`), treating any count above 0 as a win (docs/re/fight.md, "What opens the levels") (**confirmed**).
  The shipped Dwarf's and Daemon's six bytes are 0 (**confirmed** on the files), so each is offered bronze and silver, as is an exported level-25 hero with no wins (**seen**, docs/re/evidence/underworld.md, "Export, delete and Underworld choice on pedestals").

### `IMPORT_DO` (`0x70DC20`)

In this order (**confirmed**):

1. It reads the name field (`+0x3BC`), which is `UI_EDIT_NAME_RO` (read-only), since only modes 1 and 2 accept keyboard input in the name field (docs/re/menus.md, "The choice's controls" and "The network's modes") (**confirmed**).
2. It sets the profile's class (`0x7D84A0`, `0x7D8550`) to the pedestal's and its `+0x14` to 1.
3. It sets the difficulty `0x182EE44` from the bar (`0x730960`) and leaves the hardcore flags `0x182EE50` and `0x182EE51` alone, which a new game's `SINGLE_GO` clears; the hero loader sets `0x182EE50` from the summary (`0x6058A0`) (**hypothesis**: the hardcore mode comes with the hero).
4. It posts UI event `0x28` with the class, hides the screen, and posts `cCommand_armaPlay` (`0x896FF4`) with word 1 and long `0x80000000 | (slot + 1) << 16` (`SINGLE_GO` posts 0 and 0) (**seen**: `0x80070000` for slot 6, the shipped Dwarf, docs/re/evidence/underworld.md, "Shipped Dwarf start in the Underworld campaign").

### The engine's start

- `initGame` (`0x60DB60`) runs as for a new game: outside a network game with a class of 1 to 12 it creates the hero and equips the items from the class's rows of the balance image (`0xAD47B0` and `0xAD4A30`, index class − 1, or class − 2 for 8 and 9; docs/re/saves.md, "A new game's hero") (**confirmed**).
  The shipped Dwarf's start follows this path (**seen**, docs/re/evidence/underworld.md, "Shipped Dwarf start in the Underworld campaign").
- Then, with the command's slot + 1 non-zero, it formats `Save\Hero%.2d.pax` with the slot (`0x60BE76`) and loads the whole file over that hero (`0x61D0F0` → `0x6058A0`) (**confirmed**; **seen**: every item kept its id, docs/re/evidence/underworld.md, "Shipped Dwarf start in the Underworld campaign").
- The script tree loads after the hero (`0x46F9B0`): in campaign 1 outside a network game it loads `bin\Addon\%s` of the hero type's name (`0x43CED0`, type 7 taken as 6), such as `bin\Addon\TYPE_NPC_ZWERG` for the Dwarf, and in a network game `Bin\Addon\NetScript` (**confirmed**).
  The nine Underworld trees are alike (docs/02 §7.2), so the class changes nothing but the start script's own tests of the class.

### What the start script sets

- **The place**: `StartCode.bin` sets one `StartPosition`, cell (6265, 3864) with no floor (**confirmed**).
  The hero's saved position is not used, and the shipped Dwarf starts on (6265, 3864) in sector (97, 60) on the ground with his home there (**seen**, docs/re/evidence/underworld.md, "Shipped Dwarf start in the Underworld campaign").
- **The quests**: `StartCode.bin` sets up quests 9511, 9512, 9514, 9518, 9520, 7601, 7612, 7613, 7614, 7616, 7617, 7618, 7623, 7630 and 9900 and runs `QIS_Trigger11101` (**confirmed**).
  By hero type it sets up 7609 and 7625 for the Dwarf, the Wood Elf, the Seraphim, the Battle Mage and the Gladiator, and 7605, 7624 and 7626 for the Dark Elf, the Vampiress and the Daemon, plus 9513 for the Daemon (**confirmed**; **seen** for the Dwarf in that order, docs/re/evidence/underworld.md, "Shipped Dwarf start in the Underworld campaign").
  The log book is empty at the start: the quests are set up and none is taken (**seen**, docs/re/evidence/underworld.md, "Shipped Dwarf start in the Underworld campaign").
- Three cells west of the start stands a peaceful creature of type 224 (dialogue 618, with a new-quest icon above it) with a type 271 beside it (**seen**, docs/re/evidence/underworld.md, "Shipped Dwarf start in the Underworld campaign").
- The clock starts at 08:02, and neither the first window nor the tutorial opens (**seen**, docs/re/evidence/underworld.md, "Shipped Dwarf start in the Underworld campaign").

### What the hero's file carries

The loader `0x6058A0` reads every section onto the hero that `initGame` created of its class (**confirmed**), and the shipped Dwarf's start matches `save/hero06.pax` (**seen**, docs/re/evidence/underworld.md, "Shipped Dwarf start in the Underworld campaign"):

- **The creature `0xC7`**, through the hero's own load (vtable `+0x1C`, `0x54B3D0`; layout in docs/02 §9, "The creature"): carries level, experience, gold, attributes and their bases, skills, skill points and skills to learn, combat arts and spells with their levels, bonuses and times, combos, and equipment slots by item ids (**confirmed**).
  `0x6058A0` sets the imported hero to full health once its items' values apply (**confirmed**).
  The shipped Dwarf starts at level 29 with 1,800,000 experience, 977,384 gold, full health, attack 240 and defence 179, matching `save/hero06.pax` (**seen**, docs/re/evidence/underworld.md, "Shipped Dwarf start in the Underworld campaign").
  Both shipped heroes (`save/hero06.pax`, `save/hero07.pax`) hold empty combos (**confirmed** on the files).
  It also holds the hero's unlocked quick-travel portal bitmask (`cCreature + 0x578`, byte 943 of `0xC7`), written by `ItemDataMgr::saveHero` (`0x604690`, logging `portals[%x]`) (**confirmed**).
  `0x6058A0` (`loadHero`, logging `portals[%x]` via `query(0x41)`) loads it without clearing, so exported heroes carry unlocked portals across imports, campaigns, and difficulties (**seen**, docs/re/evidence/saves.md, "Portal bitmask through full save and hero export").
  Where the loaded hero's type (`+0x10`) is 7 (a Vampiress exported in night form), `0x6058A0` (`0x605B04`–`0x605B12`) calls `query(0x15, 0)` (`0x55D260` → `0x557040(0, 1)`) (**confirmed**).
  `0x557040`'s second argument (`1`, pushed by all three callers `0x55D608`, `0x53079C`, `0x5307AA`) is unused; its day-revert branch (`arg1 == 0`, `0x5575A4`–`0x55795F`) reverts her to day form (type 6), reloads type 6's base attributes (`0x43AD80`), strips effect 22, resets art slots to the day bank (`0x5D9240(0)` at `0x60618E`), and recomputes stats (`0x5796A0`) (**confirmed**).
  That branch also unconditionally sets remaining regeneration (`+0x12`) of all eight day arts (`1022`, `1024`, `1026`, `1028`, `1073` to `1076`) to their full regeneration times (`0x582850`), leaving night-art waits unchanged (**confirmed**; **seen**, docs/re/evidence/underworld.md, "Active timed effects and night-form day-art cooldowns through export and import").
  `0x54B3D0` / `0x585260` (`0x585601`) writes and reads all active timed effects of `stats +0x11A` in `0xC7`, and `0x6058A0` keeps them running in the imported game after stripping only specific ids (**confirmed**; **seen**, docs/re/evidence/underworld.md, "Active timed effects and night-form day-art cooldowns through export and import"):
  - effect 22 (`0x16`, Vampiress night form) when type is 7, via `query(0x15, 0)` (`0x605B04`–`0x605B11`);
  - effect 33 (`0x21`, shrine aura) unconditionally via `query(0x40, 0x21)` (`0x605BFF`–`0x605C07`);
  - effect 40 (`0x28`, set 32/43 spring) unconditionally via `query(0x40, 0x28)` (`0x605C0A`–`0x605C12`), which also clears `cCreature +0x1FC` bit `0x08` (`0x55D8B9`);
  - effect 55 (`0x37`, drowning) where `query(0x54, 0)` (effect 50's value) exceeds 1, via `query(0x40, 0x37)` (`0x605C15`–`0x605C2C`);
  - all remaining durations only when the file header's version byte is 4 (`query(0x1A, 0)`; Gold 2.28 writes `0x1B`).
  Immediately after those removals, `0x6058A0` calls `query(0x4C, 1)` (`0x605C2F`–`0x605C37`), running `0x5796A0(0, 0)` so stats reflect the surviving effects (**confirmed**).
- **The inventory `0xC8` and containers `0xCA`, `0xCB`**: the weapon sets of `0xCA` carry the hero's sets (**confirmed** on the files, docs/02-data-formats.md §9, "The weapon sets' halves").
  The shipped Dwarf starts with all 52 items keeping their ids (15 worn, 33 in the backpack grid, a healing potion in the belt), and the weapon from the class's balance row is gone (**seen**, docs/re/evidence/underworld.md, "Shipped Dwarf start in the Underworld campaign"; **hypothesis**: the load replaces it).
- **The summary `0xC3`**: sets the hero's difficulty wins into the player's statistics (`0x425290`, `0x424D30`; docs/re/fight.md, "What opens the levels") and carries the hardcore flag (**confirmed**).
- **`0xC4`** (64 bytes) is read only for the profile's own hero into the player's statistics (`0xAA5598`) by their setters, laid out as in docs/02 §9, "The statistics" (**confirmed**; a new game of a class reads no template's, docs/re/saves.md, "The hero's quest bits"):
  - resurrections `+0x56F4` (`0x424C50` at `0x60684A`), which only `0x4246D0` raises as it zeros the survival counter (docs/re/questbook.md, "The statistics' book"), and kills `+0x56F0` (`0x424C40` at `0x60685D`);
  - the survival counter `+0x570C` in whole seconds, stored as milliseconds (`0x424670` at `0x6066E8`), and the class's runes given, word `+0x5710` (`0x4246C0` at `0x6066F7`);
  - time played in hours, minutes, and milliseconds (`+0x56F8`, `+0x56FC`, `+0x5700`, with copies at `+0x5714` to `+0x571C`, `0x424C60` at `0x60689F`): the file holds whole seconds where milliseconds go, so an imported hero starts with the seconds of its time played lost, a defect of the original;
  - the hero's first save date at bytes `+0x5720` to `+0x5722` (year less 1980, month, day; `0x423F20` at `0x6068D6`), read only by `0x423F50` for the summary and `0xC4` writers (`0x60466B`, `0x6052E7`).
- The flag `0x182EE52`, which would have the loader zero resurrections instead and send an event, is only ever written 0 (`0x606716`, `0x712318`) (**confirmed**).
- The shipped heroes' `0xC4` holds 0 resurrections, 0 kills, survival counter 2 s, 0 runes, and 46 minutes 37 seconds played for the Dwarf, and 0, 0, 0 s, 0, and 1 hour 20 minutes 38 seconds for the Daemon, both dated 7 March 2005 (**confirmed** on the files).
  The shipped Dwarf's import starts with 46 minutes played and survival counter 2 s (**seen**, docs/re/evidence/saves.md, "The quest bits: new games after another, and an import").
- **`0xCD`**, 822,824 bytes uncompressed (written under tag `0xCC` and upgraded to `0xCD` when zlib-compressed behind `0x607520`'s 32-byte `0xBAADC0DE` prefix), holds the world's explored fog-of-war bitmaps (`0x604690` at `0x605418`, `0x6058A0` at `0x606A80`) (**confirmed** on code and files).
  It begins with a 16-byte header (`0xB00BB00B`, `cWorld::sectorCount` from `0x634AE0` at `world +0x8284` = 6,051, two zero `u32`s) followed by `count` entries `[index: u32, flag: u32]`.
  Where `cWorld::sector(index)` (`0x634840`) is null (index 0 in Gold 2.28), `flag` is `0xDEADB00B` with no payload (8 bytes).
  Where non-null (indices 1 to 6,050), `flag` is 0 followed by `0x80` (128) bytes from `sector +0x180` (`0x622B80`, the 32 × 32 explored bitmap, 1 bit per 2 × 2 cells; `16 + 8 + 6,050 × 136 = 822,824` bytes) (**confirmed** on code and files).
  On load (version above `0x19` with the world allocated by `cWorld` before `0x61D0F0`), `0x6058A0` applies each present entry via `0x622BA0` (`0x606A80`), copying the 128 bytes into `sector +0x180`.
  Where any of those 32 `u32` words is non-zero, `0x622BA0` sets `sector +0x30` bit `0x1000` (visited) and, if previously clear, calls `0x4249C0` to increment `stats +0x56EC` (visited-sector count, docs/re/questbook.md, "The statistics' book") (**confirmed**; **seen**, docs/re/evidence/underworld.md, "Explored fog-of-war and visited sectors carried through import").
  If index 0 were present, the writer stamps `0x20202020` in its first four payload bytes as a version sentinel, and the reader remaps pre-Underworld sector indices through `world +0x24C`/`world +0x284` only when index 0 is present without `0x18181818` or `0x20202020` (**confirmed**).
  In the shipped files, `hero06.pax` (Dwarf) holds 5 non-zero Ancaria sectors totalling 205 non-zero bitmap bytes (`2582` at `(53, 39)`, `2656` at `(53, 40)`, `2852` at `(54, 43)`, `3180` at `(41, 48)`, `3255` at `(41, 49)`).
  `hero07.pax` (Daemon) holds 8 non-zero Ancaria sectors totalling 217 non-zero bytes (`1594` at `(5, 26)`, `1665` at `(5, 27)`, `2582`, `2656`, `3180`, `3181` at `(42, 48)`, `3255`, `3256` at `(42, 49)`), and `Templates/Hero00.ptx`–`Hero07.ptx` each hold 1 to 3 non-zero sectors (30 to 35 non-zero bytes) (**confirmed** on the files).
- **`0xCE`** (100 bytes), the hero's quest bits for the five difficulties, replaces the statistics' `+0x5724` whole when the hero is the local player's (`0x606AE9`–`0x606B4C`; docs/re/saves.md, "The hero's quest bits") (**confirmed**; **seen** for player 1 on import, docs/re/evidence/saves.md, "The quest bits: new games after another, and an import").

Not carried by the file (**confirmed**): the difficulty (set from the bar), the position and home (set by the start script), the quests, log book and script state (started anew by the Underworld tree), and the campaign (Underworld regardless of what the hero played before).

## The choice without a saved hero

- When `save/` holds no hero files, `0x70C4A0` returns 0 and every pedestal is free; clicking a free pedestal chooses none (its level 0 is below 25), so Start Game stays greyed and Back (`0x70D6E0`'s action 0 in campaign 1) returns to the main menu (**confirmed**).
  The only way to populate the pedestals is to export a hero from a game of either campaign.
- In the Ancaria campaign's choice, Import is disabled when `save/` holds no hero (flag 4 cleared at `0x70CF12`) and drawn greyed (`cUI_Button2::draw` at `0x72C257`, `0xFF7F7F7F`; docs/re/menus.md, "The busy dialog (`DEFAULT_BUSYDLG`)") (**confirmed**).

## Open

- The choice screens with no hero file at all in `save/` (with shipped `hero06.pax` and `hero07.pax` removed) have not been observed running.
- What pressing Start Game does immediately after deleting the chosen hero while the panel still shows the deleted hero's name, difficulty, and lit Start Game.
- What sets the Underworld campaign's starting clock to 08:02.
- Whether `0x6058A0` directly replaces the class's default balance-row weapon.
