# Saves

What the original's save holds, and when it saves and loads (**confirmed** by code unless marked otherwise).
The saves' window is in docs/re/menus.md, "The saves' window"; the driver's view of it and the keys are in docs/re/window.md ("The menus that the driver clicks", the keys of `cEngine_receiveEvent`).
The exported heroes `save/hero*.pax` are not saves (docs/02 §9, docs/re/menus.md).
Implemented in `opensacred-game` (`ai`, `arrows`, `attack`, `blood_fountains`, `blood_stains`, `bolts`, `doings`, `names`, `npcs/saves`, `npcs/striking`, `npcs/walking`, `puffs`, `riding`, `save_notice`, `save_picture`, `saves`, `scripts`, `shaddar_slaves`, `shipped_heroes`, `spells/saves`) and `opensacred-rules` (`arts`, `inventory/pack`, `minds`, `quests`) (generated from the code's citations of this note).

## The file

`cEngine::save` (`0x619BF0`) writes one file, `./SAVE/GAME%.2d.PAK` by the save's slot (the strings also name `GAMEF%d.PAK` and `SAVE02.PAK`, not read), into `.\Save`, which it makes where it is missing.
It builds the whole file in memory (a `cFile_ram` of 8 MiB) and writes it at once; a save that cannot have the memory logs `---SAVING FAILED` and writes nothing.
While it saves, the game's timer stands (`0x6413E0`), and a loading screen shows `PAK\SAVEGAME.BMP` with a line for each part as it is written.

Before it saves, it compares a few of the hero's values (three numbers at its `+0x3B4`, `+0x3EE` and `+0x3FE`, its attributes' bases and bonuses, its skills' levels) with a copy kept in a write-protected page, and where they differ it marks the hero a cheater and takes those values away (`Cheater detected`).

The file begins with a header of 256 bytes, then a table of its parts, 64 entries of 12 bytes (the part's id, its offset and its size; the header's `+4` holds 64), then the parts:

- **the header**: the letters `AMS`, the version 27 (`---SAVING (%c%c%c) v%d #%d`), the hero's type (`+0x14`, 1 the Seraphim) and a colour of it (`+0x18`, `0x43C250`), the campaign (`+0x24`), whether the game is a network one (`+0x2C`, `0x182EBEC`), the difficulty (`0x182EE44`) and the hero's level reached on each of the five difficulties.
  The campaign at `+0x24` is written as 2 when `0x182EE48` is 0 (Ancaria), 3 when 1 (the Underworld), else 0 (`0x61A525`–`0x61A54E`); load sets `0x182EE48` to 1 for 3 and 0 otherwise (`0x61BA4F`–`0x61BA79`).
  At `+0x44` it holds the whole seconds of the statistics' survival counter `+0x570C` (`0x424650` at `0x61A5E1`, which the load gives back times 1,000, `0x424670` at `0x61BB3D`; **seen**: docs/re/questbook.md, "The statistics' book").
  After that lie the game's calendar (its day, hour and minute), the computer's date and time (`+0x5C` to `+0x78`, a `SYSTEMTIME` as words of four bytes), `0xBAADF00D` at `+0x7C`, and the sums of the bytes after it.
- **a descriptor** (`0x95`, 256 bytes of UTF-16): the line `Date[dd/mm/yyyy] Time[hh.mm]` of the game's calendar and a line feed, which the saves' list shows where the header holds no computer's date.
- the save's **name** (`0x83`, 64 bytes), which the saves' window, the quick save (`QUICKSAVE`) and the autosave (its number's text) give.
- **the engine** (`0x80`): its flags word `+0x54` (docs/re/drawing.md, "The view's point"), three words, `+0x5C` (not read) and the right button's art and its kind (`+0x5A`, `+0x58`; docs/re/arts.md), and `+0x13C`, the object that the player's clicks move, the hero or the horse it rides (docs/re/horses.md, "The control and the gait").
- **the mouse** (`0x98`): written only while an item is on the cursor (`cMouse +0x68`, `0x655550`), 32 bytes that hold its record of 20, two words and four longs.
  **Seen**: a save made with an item on the cursor puts it back on the cursor as it loads, in a new run of the game too, the backpack without it (docs/re/evidence/saves.md, "An item on the cursor through a save and load").
- **the triggers** (`0x81`): the world's sectors (`0x63B580`, the same function loads them: `cWorld::load() sectors: #world[%d] #saved[%d]`, the sectors of the world and those it keeps a state of), each written by `0x623240` (below), followed by the 64 footprint slots (`0x41EF70`, docs/re/drawing.md, "The footprints").
- **the calendar** (`0x8B`): the day and the time.
- **the blood** (`0x94`, `0x403EA0`), so named by its line on the loading screen: the renderer's (`cGranny`, `0x401660`) 32 per-vertex blood-spatter slots (`0xA23FC0`, `0x80100` bytes) and the 32-bit allocation mask (`0xAA42C0`), bracketed by `0xDEADC0DE`.
  Each slot is `0x4008` bytes: a 4-byte sub-mesh rendering-state index (`+0x00`), a 4-byte vertex count (`+0x04`) and 4,096 32-bit ARGB vertex colours (`+0x08`).
  When a creature takes damage of at least `⌊max_health / 50⌋` (the same gate as the blood fountain `0x304`, `0x5325FB`–`0x532711`), it calls `0x402560` unconditionally on `cGranny` with its slot bitmask (`cObject3D +0x5C`, saved and loaded by `0x44FC50` at `0x44FCCB` and `0x44FF06`).
  That call checks neither `VIOLENCE` (`0x819FD0`), gib set, blood colour nor whether the target survives the blow.
  `0x402560` returns the mask unchanged if `0xAA42C0` is full (`0xFFFFFFFF`).
  Otherwise it locks the Granny sequence, picks a random rendering state with fewer than 4,096 vertices and reuses a matching slot in the mask or claims the lowest free bit in `0xAA42C0`, initialised to white (`0xFFFFFFFF`).
  It then always paints one random triangle's three vertices red (`0xFFrr0000` with `rr = 200 + (rand() % 56)`) regardless of creature type or blood colour and returns the updated mask.
  `cGranny::render` (`0x405C90` at `0x40610D`–`0x40618E`) matches any set bit in `+0x5C` whose slot matches the rendering-state index and vertex count, binding `+0x08` as per-vertex diffuse colours (`FVF 0x152` in place of `0x112`).
  `0x402490(mask, step)` sets every stained vertex's green and blue channels to `step & 0xFF` (clamped to `0xFF` from `0xF0` up) and clears `mask` from `0xAA42C0` once none stays below `0xF0`.
  Its only two callers both pass `0xFF`, washing all blood off and freeing the slots at once: creature event 6 (`0x52EC85`, epilogue `0x52EE43`–`0x52EE58`), whose every sub-kind (`1`–`10` and default) calls it regardless of whether health reaches full, and `cCreature::update` (`0x5375C0` at `0x53959C`–`0x5395FE`, test at `0x5395D7`).
  In `cCreature::update` the call runs only while the creature is not dead or dying (`+0xFC != 9`) and passive regeneration (`0x562730`) crosses health from below maximum to equal maximum.
  `0x402470(mask)` clears `mask` in `0xAA42C0` directly on object destruction (`0x44A498`), hero respawn (`0x53E577`), the Vampiress's form change (`0x557AE8`) and effect 20 (`0x14`, changeling) start (`0x582D50` at `0x5848B3`) and end (`0x586D80` at `0x588039`).
- **the regions** (`0x99`, `0x61D450`, `0x61DE30`): the areas' table whole, its 256 entries of 24 bytes (docs/re/inventory.md, docs/re/sound.md), the mark of an area pacified (`+2`) and of a region run (`+8`, docs/re/spawning.md) among them.
- **the sides** (`0x9A`, `0x422820`, `0x423960`): the sides' table, 256 bytes that tell whether each of 16 sides is hostile to each (`sdk_SCRAMBLED_MATRIX`, copied at start from the built-in one, `0x4227C0`, and changed only by the horse theft's effect for 25 s, `0x423430`; docs/re/horses.md, "The horse window"), and the 16 players' team words, 64 bytes.
  The explored land lies in the world's sectors' part `0x81`, each sector's bitmap at its `+0x180` (docs/re/maps.md).
- **the items** (`0x8E`): every object of the object manager (`0x602300`; `cObjectManager::save() Ref[%3d] Fam[%2d] wp[%d,%d,%d]`, each with its family and its place in the world), the creatures among them (`cCreature::save`), so the world's creatures, alive and dead, and the items lying on the ground.
- **the inventory** (`0x8D`): the 32 inventory grids (`0x1180` bytes each) plus one trailing byte, written by `0x5DEFA0` on the `ItemDataMgr` singleton (`0x5DEBC0`); it stores neither `wpos` nor portals.
  The hero's unlocked quick-travel portal bitmask (`cCreature + 0x578`) is stored in part `0x8E` inside `cCreature::save` (`0x54B3D0`, written at `0x54B4EB`–`0x54B4F6`, read at `0x54B918`) (**seen**, docs/re/evidence/saves.md, "Portal bitmask through full save and hero export").
- **the particles** (`0x96`): the particle systems that live, the spells' and the arts' objects among them (`0x7CC3B0`; docs/re/effects.md, "Through a save").
  Each entry holds the system's slot, type and particles' count, then its class's own record, which writes its own fields and then the base's, its place, its points, its particles and its flags; the load makes each anew in its slot and reads its record back.
- **the views** (`0x82`): the engine's world views: the index of the current one (`+0x48`), then for each of the 16 slots at `+0x08` a byte whether a view is there and that view's own record (`cWorldView0`'s virtual `+0x1C`, `0x632BB0`, through `0x6288F0`).
  Each view's record holds its flags `+0x10`, its current point `+0x14` and `+0x18`, the point asked `+0x1C` and `+0x20`, its offset `+0x24` and `+0x28`, `+0x2C`, and its zoom `+0xB60` (docs/re/drawing.md, "The view's point").
- **the weather** (`0x92`, `0x41BBA0`): the renderer's (`cWeather`, `0x417E70`) live state, ending with `0xDEADC0DE`.
  It holds flags (`+0x10`), rain drops current and wanted (`+0x1C`, `+0x20`), fog alpha wanted and current (`+0x178`, `+0x17C`) and scroll UVs (`+0x180`–`+0x18C`), snow flakes wanted (`+0x9158`; load zeroes current `+0x9154`), lightning countdown in relative seconds (`+0x428`) and flash count (`+0x430`).
  It also holds the sun/slant vector (`+0x68`–`+0x74`), quake and jolt amplitudes (`+0x9DB8`, `+0x9DBC`), dawn/dusk/night thresholds (`+0x12E4A`–`+0x12E50`) and particle arrays (`+0x9E10`, `+0xCE14`, `+0x210`, `+0x2E0`).
  It holds no real-clock or game-clock timestamps and does not save `0x625290`'s static sector-choice or flier timers (`0xAD77AC`–`0xAD77C0`, `0x95F930`).
- **the quests** (`0x91`): the scripts' state (`sdk_SAVELOAD_SERIAL`: the quests, their flags, the variables, the timers, the running dialogue `+0xA458` and the mode word `+0xA45C`, `0x465DAD`, `0x465DBE`; docs/re/netscript.md, "The other kinds, the waits and the cinema").
- **the picture** (`0x93`): the frame shown in the saves' window ("The picture", below), listed 0x6000 bytes long in the table but written 0x8000 long and followed by `0xDEADC0DE`.
- **the stats** (`0x9B`, `0x424E10`): the player's statistics object (`0x425290`, at `0xAA5598`; docs/re/questbook.md, "The statistics' book"): its 768 records by type, the ten types of the most kills, the 16 latest kills, the levels' records and their count, the sectors visited, the kills, the resurrections, and the hours, minutes and milliseconds played (`+0x56F8` to `+0x5700`).
  It also holds the wins of each of six difficulties (`+0x5704`, a byte each, `0x424CF0`), a word `+0x570A` (not read), the runes of the class that the quests gave (`+0x5710`, `0x424690`; docs/re/netscript.md), and the hero's quest bits of each of five difficulties after the marker `0xF00DF00D` (`+0x5724`, 160 bits each, `HeroQBit`, `0x424DA0`; "The hero's quest bits" below).
  It omits `+0x570C`, the survival counter, whose whole seconds the header keeps instead (above), the marks of the last two minutes' event (`+0x5714` to `+0x571C`, `0x424A60`), and the regions' counts, which lie after the object (from `0xAAAD58`; docs/re/maps.md).
- **the interface** (`0x9C`): whether the quest book (the interface manager's `+0xA8`, `0x75A970`) and the inventory (`+0x84`, `0x75A990`) show, a byte each in 64; and `0x9D`, 1 KiB of zeros (**seen**: docs/re/evidence/saves.md, "What a load puts back").
- **the hero** (`0xC3`, 556 bytes): the hero's name and the values that the saves' list and the choice of a campaign's hero show (`0x604300`).

The load (`0x61B6F0`, `---LOADING SAVEGAME.PAK`) refuses a save of another version (`savegame v%d incompatible (need version %d)`) and logs the save's language beside the game's.
The version test admits the versions 21 to 27, the current one, unless a flag of `0x182EE38` (`0x4000000`) admits any.

So the original's save keeps the whole world as it stands: every creature and item of the object manager where it is and as it acts, the sectors' states, the models' blood stains, the particle systems, the weather, the calendar and the scripts' state, beside the hero, the camera's views and two of the interface's windows ("What a load puts back" below).
Which objects the object manager keeps and whether a creature killed far away stays dead after a load are in "A creature killed far away" below.
The object manager writes every object of its table by its own virtual save (`0x602300`), those destroyed among them with their mark `+0x14` bit `0x10`, which its load puts back out of the world (`0x602D10`).
The world writes every sector's record (`0x63B580`, `0x623240`): its flags word `+0x30`, 128 bytes at `+0x180`, `+0x200`, its list of 76-byte entries at `+0x204`, and the kept creatures of its fills with the time since they were kept, where that is below a bound, followed by the 64 footprint slots (`0x41EF70`, docs/re/drawing.md, "The footprints").
The flags word's bit `0x800`, a sector whose `Enter` has run since it came into the 3 × 3, comes back with it, and the walk of the 3 × 3 runs a sector's `Enter` only where the bit is clear (`0x6261A0`).
So a load runs no `Enter` of the sectors that were about the hero at the save: their `Enter`s' creatures and objects come back from the save as they stood, the scripts' traps among them (docs/re/effects.md, "The scripts' traps").
**Seen**: a save and load in the trap cave kept three eaten pills eaten while rebuilding the 221 others, its ghosts and the field, and a save and load by quest 30 brought its two gold arrows back where they stood (docs/re/evidence/effects.md, "The scripts' traps through a save" and "The gold arrows through a save").

## What a load puts back

The load reads the parts in the table's order, each by the function that wrote it, and then sets the hero up again:

- **The engine** (`0x80`): it keeps the running flags word `+0x54`, the save's read and dropped, and clears its bits `0x3C0`, the requests to save and to load among them; outside a network game it takes back `+0x5C`, the right button's art (`+0x5A`, `+0x58`) and the controlled object (`+0x13C`).
- **The views** (`0x82`): it sets the current view's index to none (16), makes a view in each slot that the save holds and that lacks one (`0x6100D0`) and has it read its record, destroys the view of a slot that the save holds none of (`0x610180`), and then makes the saved index current (`0x610210`).
  A view's record puts back its points, its offset and its zoom (`0x6288F0`), sets the device's projection by the zoom as the zoom's setter does, `ortho(±267·z, ±200·z, −600, 2500)`, and posts the interface the zoom's message (9, `0x15`, the zoom times 100), as `cWorldView_setZoom` (`0x628130`) does.
  It holds the zoom read within 0.5 and 2 and then writes the value read back over it (`0x628B4B`–`0x628B8E`), so the bounds hold nothing; as the setters keep the zoom within them, no save holds one outside them.
  The change of the current view carries over the offset of the view current before it, and there is none, so a loaded game's view has the offset (0, 0) whatever the save held, as docs/re/drawing.md, "The view's point" saw, until the inventory's show sets it again (below).
  A new game's engine makes its first view at the zoom 1 (`0x6100D0` with 1.0, from `cEngine_ctor` through `0x60DB60` at `0x60DC03`, and at `0x60B133` in a network game), and no key of `Settings.cfg` holds a zoom (no string of `Sacred.exe` names one): so a loaded game's zoom is its save's, and a new game's is 1.
- **The objects** (`0x8E`): each reads its own record, each creature by the one below, so that each comes back as it stood and as it acted.
- **The mouse** (`0x98`): the record goes back onto the cursor (`0x655580`); after a save without the part, what the cursor held is dropped (`0x6556F0`).
- **The interface** (`0x9C`): the quest book (`UI_WND_QUESTBOOK`) and the inventory (`UI_WND_INVENTORY`) are each shown (the window's event `0x11`) or hidden (`0x12`) through the kernel as the save had them, and the manager is sent the event `0x3F` of `UI_TAB_MR_LOTTO` with 1 (not read).
- **The hero**, after the parts: the interface is sent the hero's type and id (its event `0xC` with 3), the hero takes its own events `0x16` and `0x17` (not read), each of its 19 slots whose item is gone is emptied (`0x556A30`), and each item kept loses the mark of a destroyed object (`+0x14` bit `0x10`).
  A hero of the type 7 takes one more event (not read), the statistics' marks of the two minutes' event are set to the time played (`0x423FD0`), and the copy of the hero's values that the save's test of cheats compares is made anew.

**Seen**: quick loads (including across runs) and loads from the main menu put back the save's zoom (2 and 0.5), clock, place, facing, running walk and gait, inventory and quest book visibility, right-button art (1071, kind 1), and horse ride (horse 551 as controlled object, slot 18 the hero) (docs/re/evidence/saves.md, "What a load puts back").
**Seen**: the Escape menu preserves a walk under way, whereas clicks in the saves' window stop the hero before the save (docs/re/evidence/saves.md, "The hero's walk through Escape and the saves' window").

### A creature's record

`cCreature`'s virtual `+0x1C` (`0x54B3D0`), which the hero's file's creature `0xC7` holds too (docs/02 §9), writes and reads:

- the object's base (`cObject`, `0x449AA0`): its id, type, flags `+0x14`, sector, place (`+0x1C`, `+0x20`) and floor among its first 64 bytes;
- its model's (`cObject3D`, `0x44FC50`): its fields from `+0x5C` to `+0xF3`, its direction `+0x70` among them, the vector by which its model turns (docs/re/drawing.md), the slot in play `+0x64`, and its clip's speed, loops and start on Granny's clock (Granny's parameters 2, 3 and 0 of the control `+0x48`, the start less the renderer's clock, which answers 0, `0x401700`).
  The load clears the control first, so that it sets the three on no control, and then plays the slot in play anew ("What a load gives back of the doings" below; **seen**: docs/re/evidence/saves.md, "Doings through a quick load").
- the AI's state and sub-state (`+0xFC`, `+0xFE`) with its order's block to `+0x14F`, and the action and its sub-state (`+0x150`, `+0x152`) with the action's block to `+0x1A3`, its point (`+0x158`, `+0x15C`), floor, distance to stop and target among it (docs/re/ai.md, "Two states");
- its 19 equipment slots (`+0x1A4`), a slot whose object's type has the bit 25 of its first word (`0x5FE790`, `0x426550`; the classes' defaults, docs/re/equipment.md) written 0, the slot 18 (`+0x1EC`) the link of a rider and its horse (docs/re/horses.md, "Mounting");
- 253 bytes from `+0x1F0`, its side, its flags word `+0x1F4`, its gait `+0x1F8`, `+0x200`, its group, its master, its shots' chain and its knock-downs' marks among them (docs/re/fight.md);
- 173 bytes from `+0x2ED`, its way: the points, the segment walked (`+0x36D`), their count (`+0x371`), the speed (`+0x375`) and the search's target (`+0x391`, `+0x395`) (docs/re/movement.md, "The way's points and the walk along them");
- `+0x570`, a horse's owner, `+0x574` (2 bytes), and `+0x578`, the `u32` unlocked quick-travel portal bitmask (docs/re/netscript.md, "Quick-travel portals (`Teleporter`, `EE_USEPORTAL`)"); its stats (`0x585260`, docs/re/character.md); its followers' list (`+0x39C`, records of 9 bytes); and its scripts' queue (`+0x588`, records of `0x44` bytes, read back as written, docs/re/netscript.md).
  Where its `+0x200` has the bit `0x40` (the heroes'), it also writes and reads the hero's list of hostiles (`0xAD3CE0`, 55 records of 8 bytes, and their count `0xAD3BC8`; docs/re/arts.md, "A combo's run").
  Its stats' load (`0x585260`, its reading branch) tells the taskbar its "+" as the points leave it: the message 8, shown and glowing, where attribute or skill points or skills to learn wait, else 7 with 1, hidden (docs/re/character.md).

So a creature, the hero among them, comes back facing as it faced, in the same AI's state and action with their targets and points, on the same way at the same gait, its links to its master, its followers, its horse or its rider as they were.
The model's part comes first: the slot's replay runs before the record's later parts are read, on the creature as its constructor left it (its AI's state and action 0, its clips' factor `+0x2C9` 1.0, `0x52DFBC`), so that a dead creature's replay is not held back (below).

## What a load gives back of the doings

**The clips.**
The model's part of a creature's record (`0x44FC50`) clears its control `+0x48` before it reads the clip's speed, loops and start, so that it sets them on no control.
Where the slot in play `+0x64` is not 0 and the model is made (its virtual `+0x28` with 1), it then plays that slot anew through its virtual `+0x2C` (the creature's `0x5930B0`, which calls `0x44A6C0`) with the loops read and the speed read as the rate.
So no clip goes on from its point: each starts again from its beginning at the load's moment on Granny's clock, which no save holds.
`0x44A6C0` gives the rate to `0x413610`, which multiplies it by `GameSpeed` (1.25) and the slot's own factor as for any clip (docs/re/motions.md), while the speed read already holds them: a clip in play at a save plays again `GameSpeed` times the own factor faster after the load, until the creature asks for its next clip.
**Seen**: a quick load replayed the hero's strike slot 84 at rate 1.925 (playing at 2.41) and a corpse's dying slot 228 at rate 1.25 (docs/re/evidence/saves.md, "Doings through a quick load").
The replay comes before the record's AI's and action's blocks are read (above, "A creature's record"), so the test of `0x5930B0` that keeps a dead or dying creature (the AI's state 9 or the action 6) from any slot but its dying ones finds the constructor's 0: a corpse plays its dying clip again from its start and lies again at its end.
**Seen**: a dead goblin rose and fell again after a quick load before lying as before (docs/re/evidence/saves.md, "Doings through a quick load").
A blend under way at a save (`+0x22D` to `+0x244`, the new control's handle among them) is read back with the 253 bytes from `+0x1F0` after the replay, a handle of the run that saved (**hypothesis**: rare, a blend lasting at most 0.2 s, and not seen).

**A strike or a cast under way.**
The action's block (`+0x150` to `+0x1A3`) comes back whole: its sub-state, its target, its ending flag `+0x16C`, which an art sets once it has acted (docs/re/arts.md, "The special weapon arts"), the shot's counter `+0x178` and the arts' counts of their hit points.
The action reads the clip in play anew at each tick (docs/re/fight.md, "The archers"), so a strike or a shot saved before its hit point hits once, at that point of the replayed clip, and one saved after it does not hit again.
A cast saved before it acted acts once, at its share of the replayed clip, and one saved after it ends at its next run (**hypothesis** for the casts, by the same reading; not seen).
**Seen**: a strike saved before landing hit once after F8 with no click, followed by her stance's clip (docs/re/evidence/saves.md, "Doings through a quick load").

**Arrows and bolts in flight.**
An arrow (`cArrow3D`, its save `0x5BDAF0`) keeps its base object, its flags `+0x1E4`, its direction `+0x1E8`, its point `+0x1F4`, seven more of its fields from `+0x200` to `+0x24C` (`+0x200`, `+0x204`, `+0x208`, `+0x20C`, 32 bytes from `+0x214`, `+0x234`, `+0x24C`) and a stamp of the game's clock `+0x23C`, which the load sets to the load's clock (`0xCD7A60`).
An FX object (`cObjectFX`, `0x5B6A50`) keeps its fields from `+0x44`: its kind, flags, caster, target, followed object and bone, the index of its particle system `+0x6E`, its direction `+0x78`, its turn, its offset, its timers `+0xA8` to `+0xB4`, its points, its array `+0xE4`, its cooldown `+0x11C` and its children's list `+0xD0`.
It also keeps its stamp `+0xA4`, set to the load's clock too; its particle system comes back in the same slot by the particles' part (`0x96`; docs/re/effects.md, "The bolts").
It keeps the ids of its caster `+0x54`, its target `+0x60` and the object it follows `+0x68`, but not the stamps of those objects that it holds beside them (`+0x58`, `+0x64`, `+0x6C`; docs/re/objects.md, "The stamp"), which its constructor clears and the load leaves so.
So a bolt or an arrow flies on from where it was, its first step after the load of no more than a frame's time, but an FX object that checks one of those stamps ends at the load's first frame ("The effects of a fight" below).
**Seen**: a mid-flight arrow flew on and struck after F8 with no new launch at `0x5BD41B` (docs/re/evidence/saves.md, "Doings through a quick load").
`0x5BD41B` lies in `cArrow3D`'s event handler (its virtual `+0x18`, `0x5BD2D0`, of table `0x891AB4` beside save `+0x1C`) in the launch case, an event whose virtual `+0x04` answers 9 and whose kind `+0x0C` is 1, after taking start, direction, speed and shooter and before setting `+0x1E4` and element effects.
Saving through the saves' window lets time run for one frame before writing: the window's Save hides the window, which unpauses time (`0x641720` with 0), and the save pauses it again (`0x641720` with 1) at the engine's next turn (**seen**: docs/re/evidence/saves.md, "Unpause frame before a save through the saves' window").

**The combo's step.**
`+0x2B4` holds the running combo's index (and the 1 that marks it running) and `+0x2B3` its step, both in the 253 bytes from `+0x1F0`; the mark `+0x401` is the stats' `+0x59`, which the stats keep (docs/re/arts.md, "A combo's run").
So a combo comes back at its step: the runner (`0x4FE870`) gives the next step once less than 0.3 of the step's art's clip is left, which the load has replayed from its start, so the step runs whole again before the next.
The creature and point of the order, which the first step takes (`0xAD3EA8` to `0xAD3EB4`, written at `0x530256` and read at `0x542BBE` alone), are globals of no part: a combo saved after its order and before its first step gives that step to what they hold, nothing in a new run (**hypothesis**: a tick's window, not seen).

**The creatures outside the 3 × 3.**
The object manager writes every object of its table (`0x602300`), so its save holds every creature and thing that the sectors' `Init`s and the start script made, wherever they stand, beside those of the 3 × 3's `Enter`s and fills, the items lying and the effects.
The `Enter`s' creatures of the sectors that left the 3 × 3 are not in it, their exits having destroyed them (docs/re/spawning.md, "The sectors' functions").
The load makes each object anew and reads its record (`0x602D10`), then sends each creature the event `0x10F`, which empties a hero's slots that name no item and makes its models again (`0x530609`).
A creature's update in a sector without the bit `0x800`, the 3 × 3's, takes it off the timer and out of its cell (`0x5379A0` to `0x537A64`, `Creature unregistered in Sector(%d,%d)`), unless it stands within 6,900 of the hero or follows a player, and goes on with that one update.
So a far creature updates once after a load, as one that wandered out of the 3 × 3 does, and stands until its sector comes in (**hypothesis**: that the objects the load makes are on the timer, as new objects are).
Awake, every creature farther than 1,500 from the hero goes dormant at its update (docs/re/ai.md, "Dormant and awake"), so none of them pursues or casts.

**The waters' fish.**
The crabs and fish that an `Enter` put in the waters (docs/re/spawning.md, "The waters' crabs and fish") are objects of the object manager as any creature, and its save skips no family or category (`0x602300`), so they are written and made again by the load (`0x602D10`).
The sectors' records keep their flags word, its bit `0x800` among them, so the load runs no `Enter` again for the sectors about the hero and makes no fish anew.
**Seen**: three fish of a pond, two 164s and a 165, stood after a save, the main menu and a load with the same ids, types and cells (docs/re/evidence/saves.md, "The pond's fish through a save and a load").

**A creature's awake timer.**
The timer's accumulator `+0x208` and its period `+0x204` are among the 253 bytes from `+0x1F0` and come back as they were, with the AI's state and its sub-state, dormant or awake (`+0xFC`, `+0xFE`): the next firing comes after the rest of the period, as without the save.

**`rand()`.**
No part of the save writes the generator's seed, the C runtime's per thread (its data's `+0x14`, `0x849B33`); the engine's making seeds it with the computer's time (`srand(time(0))` at `0x60ACA9` in `cEngine_ctor`), which a new game and a load from the main menu make, and a quick load leaves it as it runs.

**Sounds at a load.**
The load makes each particle system anew (`0x7CC3B0`, `0x7C7CB0`) and reads its record by its class's virtual `+0x18`.
Each class's loop is started by its start (`+0x10`), the one place that writes its handle `+0xB0` (24 starts, no read), and the constructor sets it to none (`0x7619CC`), so no effect's loop sounds after a load.
No FX event is sent at a load, so no start's sound plays (`0x6770E0` with 6 in the event's handler, docs/re/effects.md, "The FX event").
The clips replayed at a load play no sound of their own beyond what their frames give as they play (**hypothesis**: the steps' and the strikes' sounds as at any clip).

**The dying and the dead.**
A corpse comes back with its object, its AI's state 9 and its action 6 and their sub-states, so that it lies where it fell and its end goes on (docs/re/fight.md, "The bodies' end"), its dying clip played again first (above, "The clips").
A dying creature takes its death's steps up again at its sub-state, its clip from its start; a destroyed corpse comes back out of the world with its mark `+0x14` bit `0x10` (`0x602D10`).

**The clocks.**
The game's clock (`m_SimSec`, the double at `0xCD7A60`, which runs while the time is not standing) is held by no part: the engine's making sets it to 0 (`0x60AF4D`, logged `cEngine: m_SimSec`), so a load from the main menu starts it at 0, and a quick load (the render thread, `0x60E5ED`) leaves it as it runs.
The records stamped with it, the arrows' `+0x23C` and the FX objects' `+0xA4`, take the load's clock as they are read.
The real clock (the performance counter's count `0x6413E0 +0x10` times 1,000 over its frequency `+0x20`, milliseconds), which runs since the computer's start, is held by no part either.
A sector's fills' time (`+0x59C`) is saved as its age and set again from the load's clock (`0x623240`, docs/re/spawning.md, "The sectors' functions").
A script's queued wait of the condition `0x5F` (docs/re/netscript.md) is read back as written, so that after a load it has passed by the time since the save, or lies in the future after a new start of the computer.
A caster's deadline (`+0x24D`) counts the whole seconds of that clock since the specials' first decision in the run of the game (`0xAB80B4`), held by no part, and is read back as written, so that loaded in another run of the game it lies ahead by the seconds that the saving run had gone at the save, less those of the loading run (docs/re/ai.md, "The casters' deadline").
Neither a save nor a load holds the render's frame time back: the first frame after either takes its time, so that the time played and the survival counter take the load's time in (**seen**: 2.2 s at a quick load, docs/re/questbook.md, "The statistics' book"), and the world's tick follows at once (docs/re/ai.md, "The world's tick").
The weather choice's real-clock deadlines (`0xAD77B0`, `0xAD77B4`, `0xAD77B8`), armed mask (`0xAD77AC`), rolls index (`0xAD77C0`), last sector (`0x95F930`) and the flier timer on `m_SimSec` (`0xAD77BC`) live only in static globals of `0x625290` and are held by no part, so they re-arm in a new run and persist untouched across a quick load in the same run.

**A passing sight.**
A level-up's sparks are a system 856 of the variant 2 with its FX object (docs/re/effects.md, "The level-up's sparks"): the particles' part keeps it with every particle, and the load makes it again in its slot, so the sparks come back where they were and live out their life.
**Seen**: level-up sparks 856 came back over the hero after F9 and F8 (docs/re/evidence/saves.md, "Doings through a quick load").
The FX event `0x50` that makes them keeps the event's object at `+0x68` with the bone 0 (`0x5A48BE`), and the system's only flag of a followed object is `0x40`, which the draw takes once, placing the system at the bone and clearing the flag (`0x5A9C50`, the clear at `0x5A9D52`).
So a system drawn once checks no stamp after it and any load gives it back whole ("The effects of a fight" below).
**Seen**: no generic system 856 failed a stamp check after a quick load or a load through the saves' window (docs/re/evidence/saves.md, "Stamp checks on loaded effects and a lit torch").
One saved before its first draw would end at the load's first frame (**hypothesis**, by the same check; not seen).

**The effects of a fight.**
**Seen**: after a menu save and load in a fight, creatures and seven arrows in flight stood at their cells while ground poison 792, ball 867, burning bone 788, glows 796 and 808, bleed 772, parade 773 and poison sight 856 were gone, and craters 823 and blood puddles 903 stood (docs/re/evidence/saves.md, "Fight effects through a menu save and load").
The poison's sight 856 is the generic system's glows, which live half a second, and no load ends one that has been drawn ("A passing sight" above), so it was gone by its own end (**hypothesis**).

**Why the load drops them.**
The object manager's load makes each object of its type (`0x451300`), has it read its record and puts it in its slot itself (`0x602D10`), not through the maker that gives a new object a new stamp, so that every object keeps the stamp `+0x38` that its base's record holds (`0x449AA0`), the hero's and the creatures' among them.
An FX object's constructor (`0x5A0A10`) clears the stamps that it keeps of its caster, its target and the object it follows (`+0x58`, `+0x64`, `+0x6C`, at `0x5A0B08` to `0x5A0B14`), its record does not hold them ("Arrows and bolts in flight" above), and nothing sets them again.
No FX event comes at a load, and the event `0x53` that the load sends every object after (`0x6033F9`) is nothing to an FX object (`0x5A61A0`).
So after a load each check of one of those stamps finds a creature's own stamp against 0 and takes the creature for gone, as for one destroyed: it ends the system (its word `+0x74` 1, `0x7CBA10`), and the object's next tick, finding its system ended, destroys both (`0x5A6210`).
The checks of the followed object are the draw's at each frame for the system's flags `0x200`, `0x400000` and `0x1000` and once for `0x40` and `0x100` (`0x5A9C50`), and the bone's point (`0x5B6730`).
The checks of its caster are the hits of the flag `0x400` (`0x5AB490`, `0x5ABD80`), the way of `0x20` and the actions that the system asks (`0x5B2600`); those of its target are the homing of `0x4000` and `0x10000` (`0x5A6680`).
A stamp is a byte that each object made raises by one, wrapping through 0 (docs/re/objects.md, "The stamp"), so an effect whose creature's stamp happens to be 0 stays, one in 256; an effect of the world, whose caster and followed object are the id 0, an empty slot of the stamp 0, stays too.
By their classes' flags (docs/re/effects.md, "The catalogue", an **estimate** for those not seen), the bleed 772 and parade 773 (`0x200`), burning bone 788 (`0x1200`), glows 796 and 808 (`0x1204`), torch flame 787 (`0x204`) and ground poison 792 (`0x400`) end at the load's first frame.
The craters 823 and the blood's puddles 903, which follow nothing and check no caster, stand, and the generic system 856, the level-up's sparks and the poison's glows, stands once it has been drawn ("A passing sight" above).
The ball 867 takes its bone once (`0x108`) and flies by its arc, which checks no stamp (**hypothesis**: it flies on after a load and ends at its impact without acting, the action's check of its caster at `0x5B2744` failing; not seen).
**Seen**: both F9/F8 and a load through the saves' window ended bleed 772, ground poison 792 and a lit small torch's (5632) flame 787 at the load's first frame while craters and puddles stood (docs/re/evidence/saves.md, "Stamp checks on loaded effects and a lit torch").

**A defect.**
The drop is a defect of the original, not a design: its save writes every FX object and its system with every particle, and its load reads them back into their slots and sets the objects' clock stamps `+0xA4` to the load's, so that they go on.
What ends some of them is the check that takes a creature for gone, which the stamps that the record leaves out fail while the creatures stand; the effects dropped are those whose classes' flags happen to check a stamp, a bleed and a lit torch's flame among them, not a crater or level-up sparks (**hypothesis** as to the makers' intent).

**Four scenes.**
**Seen**: in a town walkers walked on while a night torchbearer (704) lost her flame 787, in a follower's (322) fight a strike under way landed, and a quick save kept a horse ride moving while a menu save stopped it (docs/re/evidence/saves.md, "Four scenes through a save and load" and "The hero's walk through Escape and the saves' window").
**Seen**: in a place loaded for the first time, the first frame after the load drew no model and all stood 0.5 s later (**hypothesis**: the models are made over the first frames; docs/re/evidence/saves.md, "Four scenes through a save and load").

**The hero's walk and the menu.**
**Seen**: opening and closing the menu over a game by Escape preserves a walk under way while time stands, whereas saving through the saves' window leaves the hero standing short of the target (docs/re/evidence/saves.md, "The hero's walk through Escape and the saves' window").
So the stop comes of the saves' window's clicks, not of the menu (**hypothesis**: a click of the window reaching the world, its event 4 of the point 0, docs/re/ai.md, "Dormant and awake").

## A creature killed far away

- The object manager's table holds every object made and not yet taken again, wherever it stands: the creatures and things of the sectors' `Init`s and of the start script, which stay as their sectors leave, and the corpses.
  A killed creature's object is a corpse until its body's end destroys it, and a destroyed one is written with its mark `+0x14` bit `0x10` and read back out of the world (`0x602300`, `0x602D10`).
  So a creature of an `Init` or of the start script stays dead through a save and a load, however far the hero stood and however long ago it died.
- A sector's `Enter` creatures, its `CreateNPC`s' and its fills', are destroyed as it leaves the 3 × 3, and its next `Enter` makes them again, the `CreateNPC`s' anew and the fills' from the sector's list of the living ones that its exit kept, or anew where it kept none (docs/re/spawning.md, "The sectors' functions").
- The world's save (`0x623240`, each sector's record) writes a sector's list with its age, the time since its exit by the real clock, only where the list is not empty, holds fewer than 5,000 records and is younger than the balance's `Respawn` (300 s, `0xAD4C30`, the same bound for a dungeon, whose `DungeonRespawn` the save does not read).
  Otherwise it writes neither and empties the list and clears the time in the running game too, so that the sector fills anew at its next `Enter`, a save made or not; the load sets the time again from its age (`0x623240`'s reading branch).
- **Seen**: a creature killed far away stays dead by its object, while a fill's sector keeps the rest of its living fills through a save only within `Respawn` of its exit and is rolled anew after it (docs/re/evidence/saves.md, "A creature killed far away through a save and load").

## The hero's quest bits

The scripts' quest bits of the hero (`HeroQBit` and the `IF` tags `0x9B` and `0x9C`, docs/re/fight.md, "The difficulty") lie in the player's statistics object (`0x425290`, at `0xAA5598`), not on the hero's creature.

- They are its 100 bytes from `+0x5724`: five sets of 160 bits, a set a difficulty from bronze, so that the bit `b` of the difficulty `d` is the bit `b mod 32` of the dword `5·d + ⌊b/32⌋` (`0x424D6B`–`0x424D7D`).
- The reader `0x424D50(d, b)` answers false, and the writer `0x424DA0(d, b, set)` does nothing, for a `b` of 160 or more or a `d` of 5 or more.
- `HeroQBit`'s set (`0x49B840`, at `0x49BA7E`) and clear (`0x49C160`, at `0x49C3B3`) and the `IF`'s tests (`0x4987B0`, at `0x498BA8` and `0x498BE5`) take the game's difficulty `0x182EE44` for `d`.
  So a hero that plays another difficulty meets that difficulty's set, which its games on the others never touched.
- Those two are the scripts' `set_var_bit` and `unset_var_bit` of a variable named `HeroQBit`, its case aside (`_stricmp`, `0x859690`, against `0x94F504`), which set and clear the quest bit in place of a variable's (`0x49BA47`–`0x49BA8A`, `0x49C380`–`0x49C3BF`).
- The scripts of the trees set the bits 0 to 4, 6 to 9, 11 and 101 to 106 and clear none, and their `IF`s test the bits 0 to 4, 6 to 9, 11 and 101 to 106 (a scan of the converter's scripts); the quests 11101 to 11105 set 101 to 105 in turn, each testing the one before.
- A save keeps the 100 bytes in its stats part `0x9B` after the marker `0xF00DF00D` (`0x424F13`–`0x424F2B`).
  Its load reads them where that marker follows the part's earlier fields, and else goes back the four bytes and leaves the bits as they were (`0x425023`–`0x425053`).
- The hero's file keeps them as its section `0xCE` (docs/02 §9): its save copies them from the statistics (`0x6054B2`–`0x6054E8`), and its load copies the section whole into them where the loader's player is the local client's (`0x606AE9`–`0x606B4C`).
- The Ancaria campaign's import loads its hero's file from the engine's constructor through the loader `0x61D0F0` with the player 1 (`0x60BE8C`), which the test at `0x606AF8` finds the local client's, so that the copy runs (**seen**: docs/re/evidence/saves.md, "The quest bits: new games after another, and an import").
- So a hero carried by its file into a game, by the Underworld's or the Ancaria campaign's import (docs/re/underworld.md, "The engine's start"), brings its five sets over the statistics' cleared ones (below); the shipped heroes' and the templates' sets are zeros.
- A new game of a class (`SINGLE_GO`) loads no hero's file: the engine's constructor calls the file's loader `0x61D0F0` only for a command's slot other than 0 (`0x60BE52`).
  It runs the hero's loader on the profile's stream (`0x60B97C` to `0x60B9C0`) only where the profile's `+0x49` is set, which only the network's two loads set (`0x7DFDE8`, a hero received from the server; `0x7F0997`, a hero of `Save\Hero%02d.pax`).
  - Nor does it open its class's template: the name `Templates\Hero%.2d.ptx` (`0x9E37B0`) has one reader, the choice's action 3 (`0x70DF36` to `0x70E002`), the network's new hero on a LAN or the open internet (docs/re/menus.md, "The network's modes"); what it makes the hero of is "A new game's hero" below.
    That action copies the template into `Save\Hero%.2d.pax` of its slot and writes the name and the hardcore flag into the copy (`0x605640`); the program's bytes hold the name in no other spelling.
  - So a template's sections come into play only as a network hero's file, and a new game of a class reads none of its `0xC4` (docs/02 §9, "The statistics"): the Wood Elf's 91 s of survival and her minute played never count.
    **Seen** for the Gladiator and the Dwarf: their templates hold 18 and 27 seconds played (which the loader reads into `+0x5700` as milliseconds), and their games' first ticks read 0 (docs/re/evidence/saves.md, "The quest bits: new games after another, and an import").
- The statistics are made anew for each game: the engine's destructor (`0x60D540`) destroys their manager (`0x4252F0` at `0x60D605`), which clears its marker (`0xAAAD20`), and the next engine's first access (`0x425290`) makes it again and clears the statistics whole (`0x423E60` at `0x4252DD`).
  The program's start clears them too (`0x423C75`).
- So a new game of a class starts with no quest bits and the time played (`+0x56F8` hours, `+0x56FC` minutes, `+0x5700` milliseconds) 0, whatever the game before it in the same run set (**seen**: docs/re/evidence/saves.md, "The quest bits: new games after another, and an import").
- An import's game starts from the cleared statistics too, and its file's sections set them: `0xCE` the quest bits, `0xC4` the time played, the survival counter and the other fields of docs/re/underworld.md, "What the hero's file carries".
  **Seen**: the shipped Dwarf's import started with the bits 0, the time played 46 minutes and the survival counter 2 s (docs/re/evidence/saves.md, "The quest bits: new games after another, and an import").
- The other stores to `+0x5724` are those above and the copy of a whole statistics message of `0x26D4` bytes (`0x425080`; **hypothesis**: a network client's of the server's), by a scan of the code for the field's offset.

## A new game's hero

A new game of a class (`SINGLE_GO`) makes its hero of four things, none of them a file of the hero: the class's `Creature.pak` record, a table of arts in the code, the class's default items, and two rows of the balance's image.
`initGame` (`0x60DB60`) makes it outside a network game (`0x182EBEC` clear) for a class of 1 to 12: `0x60D9F0` makes the creature of the class's type at the start's place (`sdk_CREATE`), and then the class's rows are made and put on it.

- **The stats**: the stats' constructor (`0x55E1B0` at `0x52DEB3`, the stats at the creature's `+0x3A8`) clears their `+0x08` to `+0xF5` and `+0x128` to `+0x13F`, so that the hero starts with no experience, no gold, no attribute or skill points and no skill to learn (docs/02 §9, "The creature").
- Their set-up by the type (`0x586C00` at `0x55E2A7`) takes the type's record (`0x43AD80`; docs/02 §6.2): its `base` (`+0x0C` to `+0x11`) for the six base attributes (`+0x4A` to `+0x54`), and its two `skills` (`+0x14`, `+0x15`) into the first two slots, each at the base 1.
  - A type of no hero's class (`0x426650` false) takes the first six of its `skills_extra` into the slots 2 to 7 too; a hero holds no skill but the two.
  - Where `Settings.cfg`'s `DEFAULT_SKILLS` is 0, the engine's constructor then empties the hero's two slots and gives it two skills to learn (docs/re/character.md, "The setting `DEFAULT_SKILLS`").
  - The level is 1 (`0x564D60(1, 0, 0)`, and `+0x56` set to 1 where it is 0), and the experience of the level 1 is 0 (`0x564D60` sets `+0x0C` only from the level 2).
- **The arts** (`0x55FE20` at `0x586D48`): the list is emptied, then the type's art is added at the level 1 through `0x580750`, by the jump table at `0x560090`:

  | Type | Art |
  |---|---|
  | 1 the Seraphim | 1071 |
  | 2 the Gladiator | 1059 |
  | 3 the Battle Mage | the spell 5 |
  | 4 the Dark Elf | 1066 |
  | 5 the Wood Elf | 1062 |
  | 6 and 7 the Vampiress | 1022, then 1023 |
  | 8 the Dwarf | 1080 |
  | 9 the Daemon | 1097 |

  - `0x580750` adds with an art its counterpart (docs/re/arts.md, "A creature's arts"): the Daemon's 1092 with her 1097 (`0x552370`, the table at `0x891154`), and the Vampiress's 1023 with her 1022, so that her second add finds it held and does nothing.
  - **Seen**: the Seraphim had 1071 alone, the Gladiator 1059 alone, the Daemon 1097 and 1092 and the Vampiress 1022 and 1023, each at the level 1 (docs/re/evidence/arts.md, "The heroes' starting arts").
  - `0x580750` marks each art it adds new to the spells page (`+0x08` bit 0), which the page's hide clears (`0x5809B0`; docs/re/arts.md, "The spells page").
    The Seraphim's 1071 is **seen** without the mark in play (docs/re/arts.md, "A creature's arts"; **seen**: the page's hide at the next frame clears it, docs/re/arts.md, "The spells page").
- **The bar**: once the creature is made, `0x55FC00(0, −1)` (at `0x60DB2E`) puts the list's first art into the bar's first art slot, of the kind 2 for a spell and 3 for a weapon art (`0x5D94C0`), and selects that slot (`0x5D9860`; docs/re/inventory.md, "The entry").
- **The class's defaults**: the creature's constructor (`0x52DE40`) empties each of a hero's 19 slots (`0x556A30`), which puts in each the class's default item where it has one (`0x426580`; docs/re/equipment.md, "Worn items and the classes' defaults").
  Each is made of its type's record (`sdk_OBJ_CREATE_NPOS`): the Seraphim's 4007, the Gladiator's 4054, the Battle Mage's 3219, the Vampiress's 4028 and the Dwarf's 3018.
- **The equipment's row**: of the balance's image at `0xAD47B0` (`+0x320`, docs/02 §6.3), 20 words a class, the first 19 by the slots (`0x60DC5E` to `0x60DC8A`).
  - Each type not 0 is made without the item maker and put into its slot (`0x611560`, `cEngine::creature_equipItem`: `sdk_OBJ_CREATE_NPOS`, `sdk_EQUIP`).
  - A hero's item of the slot 13 goes into the weapon set 0's half 1 and one of the slot 12 into its half 0 (`0x5D8730`; docs/re/inventory.md, §5).
- **The inventory's row**: of the image at `0xAD4A30` (`+0x5A0`), 8 words a class (`0x60DC8F` to `0x60DCF0`).
  - Each type not 0 goes into the backpack at the first place where it fits, column by column from the left, each from the top (`0x549260`, `cCreature::inventory_putItem`; `0x5DABA0` in its mode 0, docs/re/inventory.md, "Finding, testing and placing").
- A class takes the rows of the index class − 1, class − 2 for 8 and 9; the type 7, the Vampiress's night, would take the Dwarf's (the index 6), which no new game asks.
- The rows in `Balance.bin` (**confirmed** on the file):

  | Class | Equipment's row: slot and type | Inventory's row |
  |---|---|---|
  | the Seraphim (1) | 13: 7901 | 5171, 5171, 5171, 5633 |
  | the Gladiator (2) | 13: 7900 | the same |
  | the Battle Mage (3) | 13: 7904 | the same |
  | the Dark Elf (4) | 13: 7903 | the same |
  | the Wood Elf (5) | 12: 7902 | the same |
  | the Vampiress (6) | 12: 7905, 13: 7906 | the same |
  | the Dwarf (8) | 13: 7909 | the same |
  | the Daemon (9) | 13: 7908 | the same |

  So every hero starts with three healing potions 5171 in the backpack's first column's cells 0 to 2 and the large torch 5633 of 1 × 2 below them from the row 3.

### What a template holds beside it

- Each of the 8 templates (docs/02 §9) holds what a new game of its class makes: the same weapon in the same slot and half of the set 0, the same default item, the same four items in the same cells, its type's attributes, its two skills at the base 1, the level 1, no experience and its first art in the bar's first slot (**confirmed** on the files against the code and `Balance.bin` above).
- Its arts that a new game makes too are those whose `+0x08` bit 0 is clear (docs/re/arts.md, "The heroes' starting arts"), at the level 1 and the times that the stats' recomputation gives them.
- It holds more than a new game gives, none of which a new game reads:
  - 5,000 gold, where the new game's hero has none;
  - an art more, the Vampiress's two more, each marked new to the spells page (docs/re/arts.md, "The heroes' starting arts");
  - its statistics `0xC4`: a few seconds played, and the Wood Elf's survival counter of 91 s and her minute played (docs/02 §9, "The statistics");
  - the Gladiator's belt 4054 of a record that differs from its type's (the level 27, docs/02 §9), where the new game makes the default of its type's record; the default counts for nothing worn and the equipment window shows it not (docs/re/items.md), so that the difference does not show.
- In a network game `initGame` makes no hero (the test of `0x182EBEC`), which comes from its file, a new one's the template that the choice's action 3 copied ("The hero's quest bits" above), so that a new network hero starts with its template's gold, arts and statistics (**hypothesis**: the network's way from the copy to the game is unread).

## When it saves

- **Save Game** in the menu over a game opens the saves' list (`UI_WND_SAVEGAME`), which saves into the row chosen, its name typed into the row (docs/re/window.md); it asks before it overwrites a save.
- **The quick save** (F9, and Control+Z): allowed only where the interface allows it (`0x75ADB0`, docs/re/blacksmith.md, "The Dwarf's smithing"; **seen**: docs/re/netscript.md, "The talk's own end, and the world meanwhile").
  `0x75ADB0` (`0x75AE80`–`0x75AEB9`) returns false while a merchant's, a smith's, a combat master's, a stash's or a trade window shows, or while any slot of `+0x124` has visibility bit `0` (`+0x10`) set.
  Single-frame tooltips (`+0x154` bit `0` set, including the 16 `H` help boxes `0x201` and hover tooltips) clear `+0x10` bit `0` in `cUI_Tooltip::render` (`0x6E76C0`) after `cKernel::update` (`0x809170`) dispatches events, so only persistent tooltips (style `0x20`, dialogues `0x52AB70`) stay visible across frames to block saves.
  When allowed, `cEngine_receiveEvent` (`0x618090`) takes the frame for the save's picture (`cEngine_captureInternal`), names the save, sets its slot 0 (`+0x68`) and sets the engine's request to save (`+0x54` bit `0x40`), which the render loop (`0x60E350`) carries out.
  F9 (the game's key code `0x117`) names it `QUICKSAVE` (`0x618E3A`), Control+Z (its character `0x1A`) by the text `UI_QUICKSAVE`.
  F8 (`0x116`) and Control+X (`0x18`) set the slot 0 and the request to load (`+0x54` bit `0x200`) outside a network game: the quick save is the slot 0's file, `GAME00.PAK`, which both load.
  On key release (`flags` bit `0` clear), `cEngine_receiveEvent` ignores `cUI_Manager_receiveEvent`'s (`0x757840`) return value, so F9 and F8 bypass `cUI_EscMenu` (`+0xB0`), `cUI_BusyDlg` (`+0x144`), `cUI_Savegame` (`+0xAC`) and `cUI_Options` (`+0xBC`).
  Control+Z, Control+X and `S` run on the character branch (`flags` bit `0` set) and are blocked while those modal windows show.
  Neither `cEngine::save` (`0x619BF0`), `cEngine_receiveEvent` (`0x618090`), `cEngine_renderThreadRun` (`0x60E350`) nor `0x75ADB0` forbids saving while the hero is dead (`+0x4D8 == 0`, AI state `9`, action `6`): a save during the 5 s death wait before `0x53E460` writes and reloads the hero dead.
- **The autosave**: the engine's event `(0xF, 2)` takes the save's slot (`+0x0C`), a number (`+0x10`), whether to take the picture's frame (`+0x14`), whether the interface must allow it (`+0x18`) and a name (`+0x20`) (`0x618FA0`).
  With the test asked and the interface not allowing a save it is refused with `AUTOSAVE [not allowed now!]`; a name given replaces the save's, and the number goes to the engine's `+0xAC` before the request to save.
  The slot −1 takes the first free slot (`0x619B80`: the first `SAVE/GAME%.2d.PAK` from 1 that does not open, the slot 511 where 1 to 509 are all taken); `(0xF, 3)` takes the picture's frame alone, and `(0xF, 1)` asks to load the slot.
  The options hold an autosave's switch (`UI_CFG_AUTOSAVE`, `UI_BTN_AUTOSAVE`, `AUTOSAVE` of `Settings.cfg`, which `0x81B6F0` reads): where the file lacks it, the function writes it 0 (`%d` of 0, `0x662DF0`) and answers yes that once, so that a fresh installation's first test autosaves and every later one, the setting 0, does not; the reference installation's file holds 0.
  The scripts post it, not a timer: the record `AutoSave` (121, `0x4AC740`) takes its number (a field of its tags `0x16`, `0x1D` or `0x1E`, the last read) and, where the number is not 0, outside a network game (`0x182EBEC`) and with `AUTOSAVE` set, posts the engine `(0xF, 3)` for the picture's frame.
  It then posts `(0xF, 2)` with the slot −1, the number, no picture, no test of the interface and no name, 100 later (**hypothesis**: milliseconds).
  `cEngine::save` (`0x619BF0`) names a save whose number is not 0 by the number's text (the game's texts by their numbers, made narrow, 63 characters at most) and clears the number, which the header keeps too: each autosave goes into a slot of its own, named by its quest's text.
  The numbers are 30000 to 30027 (texts of `global.res`); the Seraphim's tree holds 26 records, in the sections of its quests' exits (`QIS_OnExit11`, `QIS_OnExit22`, `QIS_OnExit41`, …) and a few functions of the quests 9, 11, 22, 41 to 45, 50 to 59, 61, 65, 71 to 74, 81 and 670, so that the original autosaves as the main quests are done.
  `AUTOSAVEDELAY` is no key of this release's (no string of `Sacred.exe` names it).

## The picture

**Seen**: three saves' decoded pictures matched pre-save frames to a mean difference of 0.03 to 0.1 of 255 (docs/re/evidence/saves.md, "Save pictures compared against pre-save frames").

- `cEngine_captureInternal` (`0x613670`) locks the 1024 × 768 back buffer, copies it to the engine's `+0x1A0`, makes it ARGB4444 of alpha 15 in place (from 32 bits each channel's top four bits, `0x6609A0`; from 16 bits through 555, `0x660940`, `0x660A60`) and scales it to 128 × 96 into `+0x1A4` (`0x660AD0`, its filter on), 0x8000 bytes.
- The scale: the pixel (x, y) is each channel's whole mean of the four bits of the screen's pixels at (8x − 8, 8y − 8), (8x, 8y − 8), (8x − 8, 8y) and (8x, 8y), those left of or above the screen left out: a sparse sample rather than a box, about a picture's pixel right of and below a centred one, of the whole screen, the interface with it.
- When: the engine's `(0x13, 5, 1)` (`0x613370`), which the menu over a game sends as it opens (`0x6BB6C0`, at `0x6BB795`) and the key S before it opens the saves' window; F9 and Control+Z before the quick save; an autosave's `(0xF, 3)` before its save.
  A save through the saves' window takes none, so it keeps the frame from before Escape or S.
- In the file: little-endian ARGB4444 words, rows from the top, 256 bytes a row.
- The saves' window draws it through one texture of 128 × 128 (`ui_sl_rendertarget.tga`), filled before each row, as a 128 × 96 quad at a texel a pixel (`0x71DE70`, `0x71DFA0`); an empty row's is filled with `0x5555`, a translucent grey.
