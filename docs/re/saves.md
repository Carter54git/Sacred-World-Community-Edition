# Saves

What the original's save holds, and when it saves and loads (read 2026-11-03 for #1956, a part of #1095; **confirmed** by code unless marked otherwise).
The saves' window is in docs/re/menus.md, "The saves' window"; the driver's view of it and the keys are in docs/re/window.md ("The menus that the driver clicks", the keys of `cEngine_receiveEvent`); the exported heroes `save/hero*.pax` are not saves (docs/02 §9, docs/re/menus.md).
Implemented in `opensacred-game` (`ai`, `arrows`, `attack`, `blood_fountains`, `bolts`, `doings`, `names`, `npcs/saves`, `npcs/striking`, `npcs/walking`, `pickup`, `puffs`, `riding`, `save_picture`, `saves`, `scripts`, `shaddar_slaves`, `shipped_heroes`, `spells/saves`) and `opensacred-rules` (`arts`, `minds`, `quests`) (generated from the code's citations of this note).

## The file

`cEngine::save` (`0x619BF0`) writes one file, `./SAVE/GAME%.2d.PAK` by the save's slot (the strings also name `GAMEF%d.PAK` and `SAVE02.PAK`, not read), into `.\Save`, which it makes where it is missing.
It builds the whole file in memory (a `cFile_ram` of 8 MiB) and writes it at once; a save that cannot have the memory logs `---SAVING FAILED` and writes nothing.
While it saves, the game's timer stands (`0x6413E0`), and a loading screen shows `PAK\SAVEGAME.BMP` with a line for each part as it is written.

Before it saves, it compares a few of the hero's values (three numbers at its `+0x3B4`, `+0x3EE` and `+0x3FE`, its attributes' bases and bonuses, its skills' levels) with a copy kept in a write-protected page, and where they differ it marks the hero a cheater and takes those values away (`Cheater detected`).

The file begins with a header of 256 bytes, then a table of its parts, 64 entries of 12 bytes (the part's id, its offset and its size; the header's `+4` holds 64), then the parts (corrected 2026-11-04 for #1990 and #1991, **confirmed** by code and seen in the original's files):

- **the header**: the letters `AMS`, the version 27 (`---SAVING (%c%c%c) v%d #%d`), the hero's type (`+0x14`, 1 the Seraphim) and a colour of it (`+0x18`, `0x43C250`), the campaign (`+0x24`: 2 Ancaria, 3 the Underworld, `0x182EE48`), whether the game is a network one (`+0x2C`, `0x182EBEC`), the difficulty (`0x182EE44`), the hero's level reached on each of the five difficulties, at `+0x44` the whole seconds of the statistics' survival counter `+0x570C` (`0x424650` at `0x61A5E1`, which the load gives back times 1,000, `0x424670` at `0x61BB3D`; docs/re/questbook.md, "The statistics' book"; read 2026-11-25 for #3749, **confirmed** by code and **seen**), the game's calendar (its day, hour and minute), the computer's date and time (`+0x5C` to `+0x78`, a `SYSTEMTIME` as words of four bytes), `0xBAADF00D` at `+0x7C`, and the sums of the bytes after it;
- **a descriptor** (`0x95`, 256 bytes of UTF-16): the line `Date[dd/mm/yyyy] Time[hh.mm]` of the game's calendar and a line feed, which the saves' list shows where the header holds no computer's date;
- the save's **name** (`0x83`, 64 bytes), which the saves' window, the quick save (`QUICKSAVE`) and the autosave (its number's text) give;
- **the engine** (`0x80`): its flags word `+0x54` (docs/re/drawing.md, "The view's point"), three words, `+0x5C` (not read) and the right button's art and its kind (`+0x5A`, `+0x58`; docs/re/arts.md), and `+0x13C`, the object that the player's clicks move, the hero or the horse it rides (docs/re/horses.md, "The control and the gait") (read 2026-11-25 for #3739, **confirmed** by code);
- **the mouse** (`0x98`): written only while an item is on the cursor (`cMouse +0x68`, `0x655550`), 32 bytes that hold its record of 20, two words and four longs (read 2026-11-25 for #3739, **confirmed** by code); a save made with an item on the cursor puts it back on the cursor as it loads, in a new run of the game too, the backpack without it (**seen** 2026-11-18, #2822);
- **the triggers** (`0x81`): the world's sectors (`0x63B580`, the same function loads them: `cWorld::load() sectors: #world[%d] #saved[%d]`, the sectors of the world and those it keeps a state of; each sector's record not read);
- **the calendar** (`0x8B`): the day and the time;
- **the blood** (`0x94`, `0x403EA0`), so named by its line on the loading screen: the renderer's (`cGranny`, `0x401660`) 32 slots of vertex colours, each a count and up to 4,097 colours (`0xA23FC0`, `0x80100` bytes), and the mask of the slots in use (`0xAA42C0`), which the creatures' update fades toward white (`0x402490` from `0x5375C0`) and the effects' end, the rise and the Vampiress's change of form free (`0x402470`) (read 2026-11-25 for #3739, **confirmed** by code; **hypothesis**: the tints that the creatures' effects give their models, not the blood's stains on the ground);
- **the regions** (`0x99`, `0x61D450`, `0x61DE30`): the areas' table whole, its 256 entries of 24 bytes (docs/re/inventory.md, docs/re/sound.md), the mark of an area pacified (`+2`) and of a region run (`+8`, docs/re/spawning.md) among them;
- **the sides** (`0x9A`, `0x422820`, `0x423960`): the sides' table, 256 bytes that tell whether each of 16 sides is hostile to each (`sdk_SCRAMBLED_MATRIX`, which the engine's start copies from the built-in one, `0x4227C0`, and which only the horse theft's effect changes, for its 25 s, `0x423430`; docs/re/horses.md, "The horse window"), and the 16 players' team words, 64 bytes (read 2026-11-25 for #3739, **confirmed** by code; the explored land, its hypothesis before, is in the world's sectors' part `0x81`, each sector's bitmap at its `+0x180`, docs/re/maps.md);
- **the items** (`0x8E`): every object of the object manager (`0x602300`; `cObjectManager::save() Ref[%3d] Fam[%2d] wp[%d,%d,%d]`, each with its family and its place in the world), the creatures among them (`cCreature::save`), so the world's creatures, alive and dead, and the items lying on the ground;
- **the inventory** (`0x8D`): the hero's items (`0x5DEBC0` with the hero; `ItemDataMgr::saveHero`, each slot's item and the hero's place `wpos` and portals);
- **the particles** (`0x96`): the particle systems that live, the spells' and the arts' objects among them (`0x7CC3B0`, read 2026-11-22 for #3170, **confirmed** by code: each system's slot, type and particles' count, then its class's own record, which writes its own fields and then the base's, its place, its points, its particles and its flags; the load makes each anew in its slot and reads its record back; docs/re/effects.md, "Through a save");
- **the views** (`0x82`): the engine's world views, not its players, as this note read before: the index of the current one (`+0x48`), then for each of the 16 slots at `+0x08` a byte whether a view is there and that view's own record (`cWorldView0`'s virtual `+0x1C`, `0x632BB0`, through `0x6288F0`): its flags `+0x10`, its current point `+0x14` and `+0x18`, the point asked `+0x1C` and `+0x20`, its offset `+0x24` and `+0x28`, `+0x2C`, and its zoom `+0xB60` (docs/re/drawing.md, "The view's point"; read 2026-11-25 for #3739, **confirmed** by code);
- **the weather** (`0x92`, `0x41BBA0`);
- **the quests** (`0x91`): the scripts' state (`sdk_SAVELOAD_SERIAL`: the quests, their flags, the variables, the timers, the running dialogue `+0xA458` and the mode word `+0xA45C`, `0x465DAD`, `0x465DBE`; docs/re/netscript.md, "The other kinds, the waits and the cinema");
- **the picture** (`0x93`): the frame shown in the saves' window ("The picture", below), listed 0x6000 bytes long in the table but written 0x8000 long and followed by `0xDEADC0DE`;
- **the stats** (`0x9B`, `0x424E10`): the player's statistics object (`0x425290`, at `0xAA5598`; docs/re/questbook.md, "The statistics' book"): its 768 records by type, the ten types of the most kills, the 16 latest kills, the levels' records and their count, the sectors visited, the kills, the resurrections, the hours, minutes and milliseconds played (`+0x56F8` to `+0x5700`), the wins of each of six difficulties (`+0x5704`, a byte each, `0x424CF0`), a word `+0x570A` (not read), the runes of the class that the quests gave (`+0x5710`, `0x424690`; docs/re/netscript.md), and the hero's quest bits of each of five difficulties after the marker `0xF00DF00D` (`+0x5724`, 160 bits each, `HeroQBit`, `0x424DA0`; "The hero's quest bits" below); not `+0x570C`, the survival counter, whose whole seconds the header keeps instead (above), nor the marks of the last two minutes' event (`+0x5714` to `+0x571C`, `0x424A60`), and not the regions' counts, which lie after the object (from `0xAAAD58`; docs/re/maps.md) (read 2026-11-25 for #3739, **confirmed** by code);
- **the interface** (`0x9C`): whether the quest book (the interface manager's `+0xA8`, `0x75A970`) and the inventory (`+0x84`, `0x75A990`) show, a byte each in 64; and `0x9D`, 1 KiB of zeros (read 2026-11-25 for #3739, **confirmed** by code and **seen**, "What a load puts back" below);
- **the hero** (`0xC3`, 556 bytes): the hero's name and the values that the saves' list and the choice of a campaign's hero show (`0x604300`).

The load (`0x61B6F0`, `---LOADING SAVEGAME.PAK`) refuses a save of another version (`savegame v%d incompatible (need version %d)`) and logs the save's language beside the game's; the test admits the versions 21 to 27, the current one, unless a flag of `0x182EE38` (`0x4000000`) admits any (read 2026-11-25 for #3739, **confirmed** by code).

So the original's save keeps the whole world as it stands: every creature and item of the object manager where it is and as it acts, the sectors' states, the models' tints, the particle systems, the weather, the calendar and the scripts' state, beside the hero, the camera's views and two of the interface's windows ("What a load puts back" below).
Which objects the object manager keeps and whether a creature killed far away stays dead after a load: below, "A creature killed far away" (read and **seen** 2026-11-25 for #3750).
Read 2026-11-22 for #3175 (**confirmed** by code): the object manager writes every object of its table by its own virtual save (`0x602300`), those destroyed among them with their mark `+0x14` bit `0x10`, which its load puts back out of the world (`0x602D10`); the world writes every sector's record (`0x63B580`, `0x623240`): its flags word `+0x30`, 128 bytes at `+0x180`, `+0x200`, its list of 76-byte entries at `+0x204`, and the kept creatures of its fills with the time since they were kept, where that is below a bound.
The flags word's bit `0x800`, a sector whose `Enter` has run since it came into the 3 × 3, comes back with it, and the walk of the 3 × 3 runs a sector's `Enter` only where the bit is clear (`0x6261A0`), so a load runs no `Enter` of the sectors that were about the hero at the save: their `Enter`s' creatures and objects come back from the save as they stood, the scripts' traps among them (docs/re/effects.md, "The scripts' traps").
**Seen** 2026-11-22 in the running original (#3443): a save in the trap cave and its load kept three eaten pills eaten, the load's log rebuilding the field's 221 others, its ghosts and the field among the particle systems, and a save and a load by the Gladiator's quest 30 brought its two gold arrows back where they stood (docs/re/effects.md, "The scripts' traps", "The generic system's flashes").

## What a load puts back

Read 2026-11-25 for #3739 (**confirmed** by code unless marked otherwise) and **seen** the same day in the running original (the driver of #448; a Seraphim's new game at the start; a probe of the view's follow at `0x6103D2`, where `EDI` holds the controlled object and `ESI` the engine; three runs of the game, their frames kept in the scratchpad).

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
- **The hero**, after the parts: the interface is sent the hero's type and id (its event `0xC` with 3), the hero takes its own events `0x16` and `0x17` (not read), each of its 19 slots whose item is gone is emptied (`0x556A30`), each item kept loses the mark of a destroyed object (`+0x14` bit `0x10`), a hero of the type 7 takes one more event (not read), the statistics' marks of the two minutes' event are set to the time played (`0x423FD0`), and the copy of the hero's values that the save's test of cheats compares is made anew.

### A creature's record

`cCreature`'s virtual `+0x1C` (`0x54B3D0`), which the hero's file's creature `0xC7` holds too (docs/02 §9), writes and reads:

- the object's base (`cObject`, `0x449AA0`): its id, type, flags `+0x14`, sector, place (`+0x1C`, `+0x20`) and floor among its first 64 bytes;
- its model's (`cObject3D`, `0x44FC50`): its fields from `+0x5C` to `+0xF3`, its direction `+0x70` among them, the vector by which its model turns (docs/re/drawing.md), the slot in play `+0x64`, and its clip's speed, loops and start on Granny's clock (Granny's parameters 2, 3 and 0 of the control `+0x48`, the start less the renderer's clock, which answers 0, `0x401700`); the load clears the control first, so that it sets the three on no control, and then plays the slot in play anew ("What a load gives back of the doings" below, read 2026-11-25 for #3754, **confirmed** by code and **seen**);
- the AI's state and sub-state (`+0xFC`, `+0xFE`) with its order's block to `+0x14F`, and the action and its sub-state (`+0x150`, `+0x152`) with the action's block to `+0x1A3`, its point (`+0x158`, `+0x15C`), floor, distance to stop and target among it (docs/re/ai.md, "Two states");
- its 19 equipment slots (`+0x1A4`), a slot whose object's type has the bit 25 of its first word (`0x5FE790`, `0x426550`; the classes' defaults, docs/re/equipment.md) written 0, the slot 18 (`+0x1EC`) the link of a rider and its horse (docs/re/horses.md, "Mounting");
- 253 bytes from `+0x1F0`, its side, its flags word `+0x1F4`, its gait `+0x1F8`, `+0x200`, its group, its master, its shots' chain and its knock-downs' marks among them (docs/re/fight.md);
- 173 bytes from `+0x2ED`, its way: the points, the segment walked (`+0x36D`), their count (`+0x371`), the speed (`+0x375`) and the search's target (`+0x391`, `+0x395`) (docs/re/movement.md, "The way's points and the walk along them");
- `+0x570`, a horse's owner, and the values at `+0x574` and `+0x578`; its stats (`0x585260`, docs/re/character.md); its followers' list (`+0x39C`, records of 9 bytes); its scripts' queue (`+0x588`, records of `0x44` bytes, read back as written, docs/re/netscript.md); and, where its `+0x200` has the bit `0x40` (the heroes'), the hero's list of hostiles (`0xAD3CE0`, 55 records of 8 bytes, and their count `0xAD3BC8`; docs/re/arts.md, "A combo's run"), which the scripts' data was taken for before (read 2026-11-25 for #3754, **confirmed** by code).
  Its stats' load (`0x585260`, its reading branch) tells the taskbar its "+" as the points leave it: the message 8, shown and glowing, where attribute or skill points or skills to learn wait, else 7 with 1, hidden (docs/re/character.md).

So a creature, the hero among them, comes back facing as it faced, in the same AI's state and action with their targets and points, on the same way at the same gait, its links to its master, its followers, its horse or its rider as they were.
The model's part comes first: the slot's replay runs before the record's later parts are read, on the creature as its constructor left it (its AI's state and action 0, its clips' factor `+0x2C9` 1.0, `0x52DFBC`), so that a dead creature's replay is not held back (below).

### Seen

- A quick save (F9) of the hero running across the start's meadow at the zoom 2, then a walk elsewhere and the zoom 1, then F8: the hero back where the save took her, with the place, the direction (0.990, 0.139), the action 1 (moving) toward 174166,136763 and the gait 2 (a run) that the probe had read right after the save, running on to that target; the zoom 2 again, the clock the save's.
- A quick save of the hero running at the zoom 2, loaded by F8 in a new run of the game after a load of another save at the zoom 0.5: the zoom 2, and the run going on along the same way to the same target as before the save.
- A save through the menu over a game at the zoom 0.5, the hero facing (−0.937, 0.352), loaded from the main menu of a new run: the zoom 0.5 and the save's direction.
  The walk that the driver had ordered just before stood at its action's sub-state 100 at the save, which a walk ordered to the point 0 sets (docs/re/ai.md, "Dormant and awake"), and the hero stood after the save and after the load (**hypothesis**: the menu's opening, or the driver's clicks on it, stop the hero; a quick save keeps a walk under way).
- The inventory shown at a quick save and hidden before F8: the load showed it again; the quest book shown at a quick save and the inventory shown before F8: the load hid the inventory and showed the quest book.
- A quick save and a save through the menu of the hero riding a horse 551 that the driver made: F8 after a ride elsewhere, and the menu's save loaded from the main menu of a new run, each put her back riding at the save's place, the controlled object the horse (981), its slot 18 her id 1 (docs/re/horses.md, "Saves, loads and teleports").
- The right button's art, 1071 of the kind 1, the same through every load.

## What a load gives back of the doings

Read 2026-11-25 for #3754 (**confirmed** by code unless marked otherwise) and **seen** where marked the same day in the running original (the driver of #448, a Seraphim's new game at the start, the god mode, goblin warriors 76 made by the driver beside her, traces of `0x5930B0` and of the strikes, the probe of the arrows' start `0x5BD41B`, frames in the scratchpad).

**The clips.**
The model's part of a creature's record (`0x44FC50`) clears its control `+0x48` before it reads the clip's speed, loops and start, so that it sets them on no control, and then, where the slot in play `+0x64` is not 0 and the model is made (its virtual `+0x28` with 1), plays that slot anew through its virtual `+0x2C` (the creature's `0x5930B0`, which calls `0x44A6C0`) with the loops read and the speed read as the rate.
So no clip goes on from its point: each starts again from its beginning at the load's moment on Granny's clock, which no save holds.
`0x44A6C0` gives the rate to `0x413610`, which multiplies it by `GameSpeed` (1.25) and the slot's own factor as for any clip (docs/re/motions.md), while the speed read already holds them: a clip in play at a save plays again `GameSpeed` times the own factor faster after the load, until the creature asks for its next clip.
**Seen**: at a quick load the hero's replay was asked for her strike's slot 84 with the loops 1 and the rate 1.925, her strike's speed of 1.25 · 1.54 (docs/re/fight.md, "The archers"), so played at 2.41; a goblin's corpse's for its dying slot 228 with the loops 1 and the rate 1.25.
The replay comes before the record's AI's and action's blocks are read (above, "A creature's record"), so the test of `0x5930B0` that keeps a dead or dying creature (the AI's state 9 or the action 6) from any slot but its dying ones finds the constructor's 0: a corpse plays its dying clip again from its start and lies again at its end.
**Seen**: a goblin lying dead on the bridge at the start was up and falling 0.5 s after a quick load and lay as before 1.1 s after it.
A blend under way at a save (`+0x22D` to `+0x244`, the new control's handle among them) is read back with the 253 bytes from `+0x1F0` after the replay, a handle of the run that saved (**hypothesis**: rare, a blend lasting at most 0.2 s, and not seen).

**A strike or a cast under way.**
The action's block (`+0x150` to `+0x1A3`) comes back whole: its sub-state, its target, its ending flag `+0x16C`, which an art sets once it has acted (docs/re/arts.md, "The special weapon arts"), the shot's counter `+0x178` and the arts' counts of their hit points.
The action reads the clip in play anew at each tick (docs/re/fight.md, "The archers"), so a strike or a shot saved before its hit point hits once, at that point of the replayed clip, and one saved after it does not hit again; a cast saved before it acted acts once, at its share of the replayed clip, and one saved after it ends at its next run (**hypothesis** for the casts, by the same reading; not seen).
**Seen**: a quick save 0.35 s after a click on a goblin, the hero's strike not landed yet; at F8 the strike landed 0.37 s after the load's end, once, with no click, and her stance's clip followed.

**Arrows and bolts in flight.**
An arrow (`cArrow3D`, its save `0x5BDAF0`) keeps its base object, its flags `+0x1E4`, its direction `+0x1E8`, its point `+0x1F4`, seven more of its fields from `+0x200` to `+0x24C` (`+0x200`, `+0x204`, `+0x208`, `+0x20C`, 32 bytes from `+0x214`, `+0x234`, `+0x24C`) and a stamp of the game's clock `+0x23C`, which the load sets to the load's clock (`0xCD7A60`).
An FX object (`cObjectFX`, `0x5B6A50`) keeps its fields from `+0x44`: its kind, flags, caster, target, followed object and bone, the index of its particle system `+0x6E`, its direction `+0x78`, its turn, its offset, its timers `+0xA8` to `+0xB4`, its points, its array `+0xE4`, its cooldown `+0x11C` and its children's list `+0xD0`, and its stamp `+0xA4`, set to the load's clock too; its particle system comes back in the same slot by the particles' part (`0x96`; docs/re/effects.md, "The bolts").
It keeps the ids of its caster `+0x54`, its target `+0x60` and the object it follows `+0x68`, but not the stamps of those objects that it holds beside them (`+0x58`, `+0x64`, `+0x6C`; docs/re/objects.md, "The stamp"), which its constructor clears and the load leaves so (read 2026-11-26 for #3824, **confirmed** by code).
So a bolt or an arrow flies on from where it was, its first step after the load of no more than a frame's time, but an FX object that checks one of those stamps ends at the load's first frame ("The effects of a fight" below).
The arrows were **seen** to fly on, and the effects that follow a creature or check their caster were seen to end ("The effects of a fight").
**Seen**: a quick save 29 ms after the hero's arrow left her bow (the probe of `0x5BD41B`), aimed at the ground by a Ctrl click; at F8 no arrow was made anew (no reach of `0x5BD41B`) and 0.57 s after the load's end an arrow of the hero's struck the creature beside her, the save's arrow come back.
The probe `0x5BD41B` lies in `cArrow3D`'s handler of events (its virtual `+0x18`, `0x5BD2D0`, of the table `0x891AB4` beside its save `+0x1C`), in the case of the launch, an event whose class (its virtual `+0x04`) answers 9 and whose kind `+0x0C` is 1: after the arrow has taken the event's start, direction, speed and shooter, and before it sets its flags `+0x1E4` and makes its elements' effects by its shooter's damages (read 2026-11-26 for #3824, **confirmed** by code); so each reach is an arrow's launch.
Its reach 30 ms before `---SAVING` while the saves' window stood (#3780) is a launch in the frame that a save through the window lets the time run: the window's Save hides the window, which lets the time go on (`0x641720` with 0), and the save stands it again (`0x641720` with 1) at the engine's next turn, before it writes (**seen** 2026-11-26: the time let run at the frame 17814 and stood at 17815, `---SAVING` 17 ms later; no arrow was launched in that frame of that run).

**The combo's step.**
`+0x2B4` holds the running combo's index (and the 1 that marks it running) and `+0x2B3` its step, both in the 253 bytes from `+0x1F0`; the mark `+0x401` is the stats' `+0x59`, which the stats keep (docs/re/arts.md, "A combo's run").
So a combo comes back at its step: the runner (`0x4FE870`) gives the next step once less than 0.3 of the step's art's clip is left, which the load has replayed from its start, so the step runs whole again before the next.
The creature and point of the order, which the first step takes (`0xAD3EA8` to `0xAD3EB4`, written at `0x530256` and read at `0x542BBE` alone), are globals of no part: a combo saved after its order and before its first step gives that step to what they hold, nothing in a new run (**hypothesis**: a tick's window, not seen).

**The creatures outside the 3 × 3.**
The object manager writes every object of its table (`0x602300`), so its save holds every creature and thing that the sectors' `Init`s and the start script made, wherever they stand, beside those of the 3 × 3's `Enter`s and fills, the items lying and the effects; the `Enter`s' creatures of the sectors that left the 3 × 3 are not in it, their exits having destroyed them (docs/re/spawning.md, "The sectors' functions").
The load makes each object anew and reads its record (`0x602D10`), then sends each creature the event `0x10F`, which empties a hero's slots that name no item and makes its models again (`0x530609`).
A creature's update in a sector without the bit `0x800`, the 3 × 3's, takes it off the timer and out of its cell (`0x5379A0` to `0x537A64`, `Creature unregistered in Sector(%d,%d)`), unless it stands within 6,900 of the hero or follows a player, and goes on with that one update; so a far creature updates once after a load, as one that wandered out of the 3 × 3 does, and stands until its sector comes in (**hypothesis**: that the objects the load makes are on the timer, as new objects are).
Awake, every creature farther than 1,500 from the hero goes dormant at its update (docs/re/ai.md, "Dormant and awake"), so none of them pursues or casts.

**The waters' fish.**
The crabs and fish that an `Enter` put in the waters (docs/re/spawning.md, "The waters' crabs and fish") are objects of the object manager as any creature, and its save skips no family or category (`0x602300`), so they are written and made again by the load (`0x602D10`) (**confirmed**).
The sectors' records keep their flags word, its bit `0x800` among them, so the load runs no `Enter` again for the sectors about the hero and makes no fish anew (**confirmed**).
**Seen**: three fish of a pond, two 164s and a 165, stood after a save, the main menu and a load with the same ids, types and cells (docs/re/evidence/saves.md, "The pond's fish through a save and a load").

**A creature's awake timer.**
The timer's accumulator `+0x208` and its period `+0x204` are among the 253 bytes from `+0x1F0` and come back as they were, with the AI's state and its sub-state, dormant or awake (`+0xFC`, `+0xFE`): the next firing comes after the rest of the period, as without the save.

**`rand()`.**
No part of the save writes the generator's seed, the C runtime's per thread (its data's `+0x14`, `0x849B33`); the engine's making seeds it with the computer's time (`srand(time(0))` at `0x60ACA9` in `cEngine_ctor`), which a new game and a load from the main menu make, and a quick load leaves it as it runs.

**Sounds at a load.**
The load makes each particle system anew (`0x7CC3B0`, `0x7C7CB0`) and reads its record by its class's virtual `+0x18`; each class's loop is started by its start (`+0x10`), the one place that writes its handle `+0xB0` (a scan of the code: 24 starts, no read), and the constructor sets it to none (`0x7619CC`), so no effect's loop sounds after a load; and no FX event is sent at a load, so no start's sound plays (`0x6770E0` with 6 in the event's handler, docs/re/effects.md, "The FX event").
The clips replayed at a load play no sound of their own beyond what their frames give as they play (**hypothesis**: the steps' and the strikes' sounds as at any clip).

**The dying and the dead.**
A corpse comes back with its object, its AI's state 9 and its action 6 and their sub-states, so that it lies where it fell and its end goes on (docs/re/fight.md, "The bodies' end"), its dying clip played again first (above, "The clips"); a dying creature takes its death's steps up again at its sub-state, its clip from its start; a destroyed corpse comes back out of the world with its mark `+0x14` bit `0x10` (`0x602D10`).

**The clocks.**
The game's clock (`m_SimSec`, the double at `0xCD7A60`, which runs while the time is not standing) is held by no part: the engine's making sets it to 0 (`0x60AF4D`, logged `cEngine: m_SimSec`), so a load from the main menu starts it at 0, and a quick load (the render thread, `0x60E5ED`) leaves it as it runs; the records stamped with it, the arrows' `+0x23C` and the FX objects' `+0xA4`, take the load's clock as they are read.
The real clock (the performance counter's count `0x6413E0 +0x10` times 1,000 over its frequency `+0x20`, milliseconds), which runs since the computer's start, is held by no part either: a sector's fills' time (`+0x59C`) is saved as its age and set again from the load's clock (`0x623240`, docs/re/spawning.md, "The sectors' functions"); a script's queued wait of the condition `0x5F` (docs/re/netscript.md) is read back as written, so that after a load it has passed by the time since the save, or lies in the future after a new start of the computer.
A caster's deadline (`+0x24D`) counts the whole seconds of that clock since the specials' first decision in the run of the game (`0xAB80B4`), held by no part, and is read back as written, so that loaded in another run of the game it lies ahead by the seconds that the saving run had gone at the save, less those of the loading run (docs/re/ai.md, "The casters' deadline").
Neither a save nor a load holds the render's frame time back: the first frame after either takes its time, so that the time played and the survival counter take the load's time in (**seen**: 2.2 s at a quick load, docs/re/questbook.md, "The statistics' book"), and the world's tick follows at once (docs/re/ai.md, "The world's tick").

**A passing sight.**
A level-up's sparks are a system 856 of the variant 2 with its FX object (docs/re/effects.md, "The level-up's sparks"): the particles' part keeps it with every particle, and the load makes it again in its slot, so the sparks come back where they were and live out their life.
**Seen**: a level-up and an F9 at once, the sparks gone 4 s later; at F8 the load logged the system (`cParticleSystemManager::load() psRef[21] psType[856] anz[500]`) and the frame after the load's end showed the gold sparks over the hero.
The quick load is not what brought them back (read 2026-11-26 for #3824, **confirmed** by code): the FX event `0x50` that makes them keeps the event's object at `+0x68` with the bone 0 (`0x5A48BE`), and the system's only flag of a followed object is `0x40`, which the draw takes once, placing the system at the bone and clearing the flag (`0x5A9C50`, the clear at `0x5A9D52`), so that a system drawn once checks no stamp after it and any load gives it back whole ("The effects of a fight" below).
**Seen** 2026-11-26: no generic system 856 failed a check of a stamp after a quick load or a load through the saves' window, though each save held one made in the fight, the second at the hero's place ("The effects of a fight" below).
One saved before its first draw would end at the load's first frame (**hypothesis**, by the same check; not seen).

**The effects of a fight.**
**Seen** 2026-11-26 for #3780, three times: a Seraphim under the god mode at the cell 3100,2448 among the fill's archers (types 307, 279 and 260 of the level 25), three orc shamans 67 and a lich 34 made by the driver, saved through the menu and loaded.
The save wrote the arrows (the object manager's family 27) and the effect objects (its family 12), by its own log, and the load named some of these again (types 856 and 772).
At the load's end every creature stood at its cell with its health, its AI's and its action's states and its target, and the seven arrows in flight stood in their cells with their ids.
None of the effect objects about the hero stood: the lich's ground poison 792 and its ball 867, a burning bone 788, the glows 796 and 808, the hits' bleed 772 and parade 773 and a poison's sight 856 were gone, so that the poison's flare and the ball left the screen, while the meteors' craters 823 and the blood's puddles 903 stood.
In the next 2 s the fight went on with no order, its new casts and hits making new effects.
The poison's sight 856 is the generic system's glows, which live half a second, and no load ends one that has been drawn ("A passing sight" above), so it was gone by its own end (**hypothesis**).

**Why the load drops them** (read 2026-11-26 for #3824, **confirmed** by code and **seen** the same day).
The object manager's load makes each object of its type (`0x451300`), has it read its record and puts it in its slot itself (`0x602D10`), not through the maker that gives a new object a new stamp, so that every object keeps the stamp `+0x38` that its base's record holds (`0x449AA0`), the hero's and the creatures' among them.
An FX object's constructor (`0x5A0A10`) clears the stamps that it keeps of its caster, its target and the object it follows (`+0x58`, `+0x64`, `+0x6C`, at `0x5A0B08` to `0x5A0B14`), its record does not hold them ("Arrows and bolts in flight" above), and nothing sets them again: no FX event comes, and the event `0x53` that the load sends every object after (`0x6033F9`) is nothing to an FX object (`0x5A61A0`).
So after a load each check of one of those stamps finds a creature's own stamp against 0 and takes the creature for gone, as for one destroyed: it ends the system (its word `+0x74` 1, `0x7CBA10`), and the object's next tick, finding its system ended, destroys both (`0x5A6210`).
The checks are those of the object that it follows, the draw's at each frame for the system's flags `0x200`, `0x400000` and `0x1000` and once for `0x40` and `0x100` (`0x5A9C50`), and the bone's point (`0x5B6730`); those of its caster, the hits of the flag `0x400` (`0x5AB490`, `0x5ABD80`), the way of `0x20` and the actions that the system asks (`0x5B2600`); and those of its target, the homing of `0x4000` and `0x10000` (`0x5A6680`).
A stamp is a byte that each object made raises by one, wrapping through 0 (docs/re/objects.md, "The stamp"), so an effect whose creature's stamp happens to be 0 stays, one in 256; an effect of the world, whose caster and followed object are the id 0, an empty slot of the stamp 0, stays too.
So, by their classes' flags (docs/re/effects.md, "The catalogue", an **estimate** for those not seen): the bleed 772 and the parade 773 (`0x200`), the burning bone 788 (`0x1200`), the glows 796 and 808 (`0x1204`), the torch's flame 787 (`0x204`) and the ground poison 792 (`0x400`) end at the load's first frame; the craters 823 and the blood's puddles 903, which follow nothing and check no caster, stand; and the generic system 856, the level-up's sparks and the poison's glows, stands once it has been drawn ("A passing sight" above).
The ball 867 takes its bone once (`0x108`) and flies by its arc, which checks no stamp (**hypothesis**: it flies on after a load and ends at its impact without acting, the action's check of its caster at `0x5B2744` failing; not seen).
**Seen** 2026-11-26 (the driver of #448, the Seraphim's new game, the god mode, three orc shamans 67 and a lich 34 made beside her at 3100,2448 among the fill's archers; a probe on each check's failing branch): no check failed in the fight's 20 s before the saves; after a quick save and F8 the bleed 772 that followed the hero (its stamp 0 against the hero's 2) and the lich's ground poison 792 (0 against the lich's `0x34`) ended at the first frame after the load's end; after a save through the menu and its load through the saves' window three bleeds 772 on the hero and two ground poisons 792 of the lich ended so; the quick save's craters and puddles stood after its load, and the ground poison's flare that stood on the hero at the second save was gone after its load.
At 23:00 the hero held a lit small torch (5632) in her hand, its flame 787 burning; after F9 and F8 the flame ended at the load's first frame (its stamp 0 against the torch's `0xCB`), and the torch stayed unlit, ten minutes of the game's clock later still.
So the quick load and the load through the saves' window drop the same effects by the same checks.

**A defect.**
The drop is a defect of the original, not a design: its save writes every FX object and its system with every particle, and its load reads them back into their slots and sets the objects' clock stamps `+0xA4` to the load's, so that they go on; what ends some of them is the check that takes a creature for gone, which the stamps that the record leaves out fail while the creatures stand; and the effects it drops are those that their classes' flags happen to make check a stamp, a bleed and a lit torch's flame among them, but not a crater or a level-up's sparks (the mechanism **confirmed** by code and **seen**; that its makers did not mean it is the code's reading, a **hypothesis** as to their intent).

**Four scenes.**
**Seen** 2026-11-26 for #3780, each saved and loaded, with frames at the load's end, 0.5 s after it and 2 s after it.
In a town (the sector 53,40 by day), everyone stood at their cells in their states and the walkers walked on; at night a girl of the type 704 came back carrying her torch with no flame for 0.5 s at least, its flame 787 ended by the load as a fight's effects are ("The effects of a fight" above).
In a follower's fight (a type 322 hired by the driver, three goblin warriors 76 of the level 8), all stood in their states and the follower's strike under way landed at once.
On a horse, a save through the menu held a standing rider, the menu stopping the horse, and its load gave her back seated on it; a quick save during the ride gave the horse back moving, and the ride went on to its target.
In a place loaded for the first time, the first frame after the load drew no model, the hero's and the horse's among them, and 0.5 s later all stood (**hypothesis**: the models are made over the first frames).

**The hero's walk and the menu.**
**Seen**: a walk under way stood through the menu over a game opened by Escape and went on to its target once Escape closed it, the time standing meanwhile; the driver's save through the menu and the saves' window during a walk left the hero standing short of the target, as "Seen" above found, so the stop comes of the saves' window's clicks, not of the menu (**hypothesis**: a click of the window reaching the world, its event 4 of the point 0, docs/re/ai.md, "Dormant and awake").

## A creature killed far away

Read 2026-11-25 for #3750 (**confirmed** by code unless marked otherwise).

- The object manager's table holds every object made and not yet taken again, wherever it stands: the creatures and things of the sectors' `Init`s and of the start script, which stay as their sectors leave, and the corpses; a killed creature's object is a corpse until its body's end destroys it, and a destroyed one is written with its mark `+0x14` bit `0x10` and read back out of the world (`0x602300`, `0x602D10`).
  So a creature of an `Init` or of the start script stays dead through a save and a load, however far the hero stood and however long ago it died.
- A sector's `Enter` creatures, its `CreateNPC`s' and its fills', are destroyed as it leaves the 3 × 3, and its next `Enter` makes them again, the `CreateNPC`s' anew and the fills' from the sector's list of the living ones that its exit kept, or anew where it kept none (docs/re/spawning.md, "The sectors' functions").
- The world's save (`0x623240`, each sector's record) writes a sector's list with its age, the time since its exit by the real clock, only where the list is not empty, holds fewer than 5,000 records and is younger than the balance's `Respawn` (300 s, `0xAD4C30`, the same bound for a dungeon, whose `DungeonRespawn` the save does not read); else it writes neither and empties the list and clears the time in the running game too, so that the sector fills anew at its next `Enter`, a save made or not.
  The load sets the time again from its age (`0x623240`'s reading branch).
- **Seen** 2026-11-25 (the driver of #448, the Seraphim's new game at the start, the god mode): in the sector 50,38 the driver's `kill` killed a creature 313 of the start script (703, no mark of an `Enter`), another of the start script (701, a 308) died by her arrows, and a fill's 592 (1408) died of the driver's effect 55; the hero was teleported to 53,38, so that 50,38 left the 3 × 3, and two saves were made through the menu, 50 s and 389 s after its exit; each was loaded from the main menu of a new run of the game and the hero teleported back:
  - after either load 703 and 701 were gone and 1408 lay dead where it had fallen (its health 0, the AI's state 9, the action 6);
  - after the first, the sector's living fills came back on the cells where they had stood at its exit, as new objects (1405 as 1479 on 3224,2465, 1402 as 1477 on 3233,2456, 1407 as 1481 on 3259,2449, and the rest so);
  - after the second, the sector was filled anew: ten creatures on other cells, four of them of the type 593, of which its first fill had made none.
  So a creature killed far away stays dead, by its object; a fill's sector keeps the rest of its fills through a save only within `Respawn` of its exit, and is rolled anew after it.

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
- A new game of a class (`SINGLE_GO`) loads no hero's file (**confirmed** by code): the engine's constructor calls the file's loader `0x61D0F0` only for a command's slot other than 0 (`0x60BE52`).
  It runs the hero's loader on the profile's stream (`0x60B97C` to `0x60B9C0`) only where the profile's `+0x49` is set, which only the network's two loads set (`0x7DFDE8`, a hero received from the server; `0x7F0997`, a hero of `Save\Hero%02d.pax`).
  - Nor does it open its class's template: the name `Templates\Hero%.2d.ptx` (`0x9E37B0`) has one reader, the choice's action 3 (`0x70DF36` to `0x70E002`), the network's new hero on a LAN or the open internet (docs/re/menus.md, "The network's modes"); what it makes the hero of is "A new game's hero" below.
    That action copies the template into `Save\Hero%.2d.pax` of its slot and writes the name and the hardcore flag into the copy (`0x605640`); the program's bytes hold the name in no other spelling (**confirmed**).
  - So a template's sections come into play only as a network hero's file, and a new game of a class reads none of its `0xC4` (docs/02 §9, "The statistics"): the Wood Elf's 91 s of survival and her minute played never count (**confirmed** by code).
    **seen** for the Gladiator and the Dwarf: their templates hold 18 and 27 ms played, and their games' first ticks read 0 (docs/re/evidence/saves.md, "The quest bits: new games after another, and an import").
- The statistics are made anew for each game: the engine's destructor (`0x60D540`) destroys their manager (`0x4252F0` at `0x60D605`), which clears its marker (`0xAAAD20`), and the next engine's first access (`0x425290`) makes it again and clears the statistics whole (`0x423E60` at `0x4252DD`).
  The program's start clears them too (`0x423C75`).
- So a new game of a class starts with no quest bits and the time played (`+0x56F8` hours, `+0x56FC` minutes, `+0x5700` milliseconds) 0, whatever the game before it in the same run set (**seen**: docs/re/evidence/saves.md, "The quest bits: new games after another, and an import").
- An import's game starts from the cleared statistics too, and its file's sections set them: `0xCE` the quest bits, `0xC4` the time played, the survival counter and the other fields of docs/re/underworld.md, "What the hero's file carries".
  **Seen**: the shipped Dwarf's import started with the bits 0, the time played 46 minutes and the survival counter 2 s (docs/re/evidence/saves.md, "The quest bits: new games after another, and an import").
- The other stores to `+0x5724` are those above and the copy of a whole statistics message of `0x26D4` bytes (`0x425080`; **hypothesis**: a network client's of the server's), by a scan of the code for the field's offset.

## A new game's hero

A new game of a class (`SINGLE_GO`) makes its hero of four things, none of them a file of the hero: the class's `Creature.pak` record, a table of arts in the code, the class's default items, and two rows of the balance's image (**confirmed** by code).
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
  - `0x580750` marks each art it adds new to the spells page (`+0x08` bit 0), which the page's hide clears (`0x5809B0`; docs/re/arts.md, "The spells page"); the Seraphim's 1071 is **seen** without the mark in play (docs/re/arts.md, "A creature's arts"; **seen**: the page's hide at the next frame clears it, docs/re/arts.md, "The spells page").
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
- It holds more than a new game gives, none of which a new game reads (**confirmed**):
  - 5,000 gold, where the new game's hero has none;
  - an art more, the Vampiress's two more, each marked new to the spells page (docs/re/arts.md, "The heroes' starting arts");
  - its statistics `0xC4`: a few seconds played, and the Wood Elf's survival counter of 91 s and her minute played (docs/02 §9, "The statistics");
  - the Gladiator's belt 4054 of a record that differs from its type's (the level 27, docs/02 §9), where the new game makes the default of its type's record; the default counts for nothing worn and the equipment window shows it not (docs/re/items.md), so that the difference does not show.
- In a network game `initGame` makes no hero (the test of `0x182EBEC`), which comes from its file, a new one's the template that the choice's action 3 copied ("The hero's quest bits" above), so that a new network hero starts with its template's gold, arts and statistics (**hypothesis**: the network's way from the copy to the game is unread).

## When it saves

- **Save Game** in the menu over a game opens the saves' list (`UI_WND_SAVEGAME`), which saves into the row chosen, its name typed into the row (docs/re/window.md); it asks before it overwrites a save.
- **The quick save** (F9, and Control+Z): where the interface allows it (`0x75ADB0`, false while a merchant's, a smith's, a combat master's or a stash's window is open, and while a tooltip's window shows, a dialogue's among them: docs/re/blacksmith.md, "The Dwarf's smithing"; **seen** 2026-11-18, docs/re/netscript.md, "The talk's own end, and the world meanwhile"), `cEngine_receiveEvent` takes the frame for the save's picture (`cEngine_captureInternal`), names the save, sets its slot 0 (`+0x68`) and the engine's request to save (its `+0x54` bit `0x40`), which the engine's loop carries out (read 2026-11-04, #1988).
  F9 (the game's key code `0x117`) names it `QUICKSAVE` (`0x618E3A`), Control+Z (its character `0x1A`) by the text `UI_QUICKSAVE`.
  F8 (`0x116`) and Control+X (`0x18`) set the slot 0 and the request to load (`+0x54` bit `0x200`) outside a network game: the quick save is the slot 0's file, `GAME00.PAK`, which both load.
- **The autosave**: the engine's event `(0xF, 2)` with the save's slot (`+0x0C`), a number (`+0x10`), whether to take the picture's frame (`+0x14`), whether the interface must allow it (`+0x18`) and a name (`+0x20`) (`0x618FA0`): with the test asked and the interface not allowing a save it is refused with `AUTOSAVE [not allowed now!]`; a name given replaces the save's, the slot −1 takes the first free slot (`0x619B80`: the first `SAVE/GAME%.2d.PAK` from 1 that does not open, the slot 511 where 1 to 509 are all taken), and the number goes to the engine's `+0xAC` before the request to save; `(0xF, 3)` takes the picture's frame alone, and `(0xF, 1)` asks to load the slot.
  The options hold an autosave's switch (`UI_CFG_AUTOSAVE`, `UI_BTN_AUTOSAVE`, `AUTOSAVE` of `Settings.cfg`, which `0x81B6F0` reads): where the file lacks it, the function writes it 0 (`%d` of 0, `0x662DF0`) and answers yes that once, so that a fresh installation's first test autosaves and every later one, the setting 0, does not; the reference installation's file holds 0.
  The scripts post it, not a timer (#1961): the record `AutoSave` (121, `0x4AC740`) takes its number (a field of its tags `0x16`, `0x1D` or `0x1E`, the last read) and, where the number is not 0, outside a network game (`0x182EBEC`) and with `AUTOSAVE` set, posts the engine `(0xF, 3)`, the picture's frame, and then `(0xF, 2)` with the slot −1, the number, no picture, no test of the interface and no name, the second 100 later (**hypothesis**: milliseconds) (read 2026-11-04, #1989).
  `cEngine::save` (`0x619BF0`) names a save whose number is not 0 by the number's text (the game's texts by their numbers, made narrow, 63 characters at most) and clears the number, which the header keeps too: each autosave goes into a slot of its own, named by its quest's text.
  The numbers are 30000 to 30027 (texts of `global.res`); the Seraphim's tree holds 26 records, in the sections of its quests' exits (`QIS_OnExit11`, `QIS_OnExit22`, `QIS_OnExit41`, …) and a few functions of the quests 9, 11, 22, 41 to 45, 50 to 59, 61, 65, 71 to 74, 81 and 670, so that the original autosaves as the main quests are done.
  `AUTOSAVEDELAY` is no key of this release's (no string of `Sacred.exe` names it).

## The picture

Read 2026-11-04 for #1991 (**confirmed** by code; the pictures of three saves decoded and compared with the frames taken just before them in the running original, a mean difference of 0.03 to 0.1 of 255).

- `cEngine_captureInternal` (`0x613670`) locks the 1024 × 768 back buffer, copies it to the engine's `+0x1A0`, makes it ARGB4444 of alpha 15 in place (from 32 bits each channel's top four bits, `0x6609A0`; from 16 bits through 555, `0x660940`, `0x660A60`) and scales it to 128 × 96 into `+0x1A4` (`0x660AD0`, its filter on), 0x8000 bytes.
- The scale: the pixel (x, y) is each channel's whole mean of the four bits of the screen's pixels at (8x − 8, 8y − 8), (8x, 8y − 8), (8x − 8, 8y) and (8x, 8y), those left of or above the screen left out: a sparse sample rather than a box, about a picture's pixel right of and below a centred one, of the whole screen, the interface with it.
- When: the engine's `(0x13, 5, 1)` (`0x613370`), which the menu over a game sends as it opens (`0x6BB6C0`, at `0x6BB795`) and the key S before it opens the saves' window; F9 and Control+Z before the quick save; an autosave's `(0xF, 3)` before its save. A save through the saves' window takes none, so it keeps the frame from before Escape or S.
- In the file: little-endian ARGB4444 words, rows from the top, 256 bytes a row.
- The saves' window draws it through one texture of 128 × 128 (`ui_sl_rendertarget.tga`), filled before each row, as a 128 × 96 quad at a texel a pixel (`0x71DE70`, `0x71DFA0`); an empty row's is filled with `0x5555`, a translucent grey.
